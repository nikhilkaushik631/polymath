//! Contributor-original sparse container extension around the repository's own short video.
//! The logical file crosses the former host limit; only its small header/tail occupy disk.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use deckcraft_media::{Source, VideoDecoder, VideoFeed, poster_frame_source, probe_source};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn scratch() -> Scratch {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path =
        std::env::temp_dir().join(format!("polymath-media-file-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir(&path).expect("new isolated scratch folder");
    Scratch(path)
}
fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)).expect("owned fixture")
}

#[test]
fn sparse_video_above_512_mib_probes_decodes_and_seeks_without_loading_its_padding() {
    let scratch = scratch();
    let original = fixture("clip-h264.mp4");
    let path = scratch.0.join("large.mp4");
    let mut file = std::fs::OpenOptions::new().create_new(true).read(true).write(true).open(&path).expect("create sparse file");
    file.write_all(&original).expect("write original tiny video");
    let length = 513 * 1024 * 1024u64;
    let free_size = length - original.len() as u64;
    file.write_all(&1u32.to_be_bytes()).expect("extended free box size");
    file.write_all(b"free").expect("free box type");
    file.write_all(&free_size.to_be_bytes()).expect("64-bit free box size");
    file.set_len(length).expect("sparse padding");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert!(file.metadata().expect("metadata").blocks() * 512 < 1024 * 1024, "fixture occupies less than 1 MiB");
    }
    let source = Source::file(&path).expect("open file-backed source");
    assert!(source.len() > 512 * 1024 * 1024);
    assert_eq!(source.clone().identity(), source.identity());
    let expected = Source::bytes(Arc::new(original.clone()));
    assert_eq!(probe_source(&source).expect("large probe"), probe_source(&expected).expect("small probe"));
    let mut file_decoder = VideoDecoder::open_source(source.clone()).expect("large decoder");
    let mut byte_decoder = VideoDecoder::open_source(expected.clone()).expect("small decoder");
    let mut count = 0;
    loop {
        let actual = file_decoder.next_frame().expect("large frame");
        let expected = byte_decoder.next_frame().expect("small frame");
        assert_eq!(actual, expected);
        if actual.is_none() {
            break;
        }
        count += 1;
    }
    assert!(count > 1, "the whole short clip decoded");
    for seconds in [0.0, 0.3, 0.1] {
        assert_eq!(poster_frame_source(&source, seconds).expect("file seek"), poster_frame_source(&expected, seconds).expect("bytes seek"));
    }
    let mut feed = VideoFeed::from_source(source).expect("file-backed feed");
    assert!(feed.frame_at_blocking(0.0, Duration::from_secs(5)).is_some());
    feed.seek(0.3);
    assert!(feed.frame_at_blocking(0.3, Duration::from_secs(5)).is_some());
    assert_eq!(file.metadata().expect("unchanged metadata").len(), length);
    file.seek(SeekFrom::Start(0)).expect("rewind fixture");
    let mut prefix = vec![0; original.len()];
    file.read_exact(&mut prefix).expect("read original prefix");
    assert_eq!(prefix, original, "playback preserves source bytes");
}

#[test]
fn file_source_keeps_open_identity_and_rejects_nonfiles_or_empty_inputs() {
    let scratch = scratch();
    assert!(Source::file(&scratch.0).is_err());
    let path = scratch.0.join("clip.mp4");
    std::fs::write(&path, []).expect("empty file");
    assert!(Source::file(&path).is_err());
    std::fs::write(&path, fixture("clip-h264.mp4")).expect("video fixture");
    let source = Source::file(&path).expect("source");
    let before = poster_frame_source(&source, 0.0).expect("original poster");
    let retained = scratch.0.join("retained.mp4");
    std::fs::rename(&path, &retained).expect("move retained inode");
    std::fs::write(&path, b"different unrelated file").expect("replacement pathname");
    assert_eq!(poster_frame_source(&source, 0.0).expect("retained source still decodes"), before);
    assert!(probe_source(&Source::file(&path).expect("new source")).is_err());
}

#[test]
fn file_backed_container_probes_match_embedded_sources_and_keep_damaged_tables_rejected() {
    let scratch = scratch();
    for name in ["clip-h264.mp4", "clip-hevc.mp4", "clip-av1.mkv", "clip-vp9.webm", "tone.m4a", "tone.mp3", "tone.flac", "tone.ogg", "tone.opus"] {
        let bytes = fixture(name);
        let path = scratch.0.join(name);
        std::fs::write(&path, &bytes).expect("write owned fixture");
        let source = Source::file(&path).expect("source");
        let embedded = Source::bytes(Arc::new(bytes));
        assert_eq!(probe_source(&source).expect(name), probe_source(&embedded).expect(name), "{name}");
    }
    for name in ["stsc-count.m4a", "stsz-size.m4a"] {
        let path = scratch.0.join(name);
        std::fs::write(&path, fixture(&format!("damaged/{name}"))).expect("owned malformed fixture");
        assert!(probe_source(&Source::file(&path).expect("source")).is_err(), "{name} must be rejected before decoder allocation");
    }
}
