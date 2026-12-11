//! Independent small-driver checks against freshly compiled actual media sources.
use deckcraft_media::{AudioOut, ClipParams, PlayState, Player, Source, VideoDecoder, VoiceSpec};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[path = "../src/media_queue.rs"]
mod media_queue;

type Fill = Box<dyn FnMut(&mut [f32], usize, u32) + Send>;
#[derive(Clone, Default)]
struct Output(Arc<Mutex<Option<Fill>>>);
impl AudioOut for Output {
    fn start(&mut self, fill: Fill) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(fill);
        Ok(())
    }
    fn stop(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}
impl Output {
    fn pull(&self) -> Vec<f32> {
        self.pull_frames(256, 2, 8000)
    }
    fn pull_frames(&self, frames: usize, channels: usize, rate: u32) -> Vec<f32> {
        let mut values = vec![0.0; frames * channels];
        if let Some(fill) = self.0.lock().unwrap().as_mut() {
            fill(&mut values, channels, rate);
        }
        values
    }
}
fn ready(player: &mut Player, key: u64) {
    assert!(
        player.wait_loaded(key, Duration::from_secs(5)),
        "Audio worker did not become ready"
    );
    if let Some(error) = player.status(key).and_then(|s| s.error) {
        panic!("Audio worker failed: {error}");
    }
}
fn check_samples(values: &[f32], left: f32, right: f32) {
    for pair in values.chunks_exact(2) {
        assert!(pair.iter().all(|v| v.is_finite()));
        assert!(
            (pair[0] - left).abs() < 0.0002,
            "Left sample {} != {left}",
            pair[0]
        );
        assert!(
            (pair[1] - right).abs() < 0.0002,
            "Right sample {} != {right}",
            pair[1]
        );
    }
}
struct CountedCaf(Arc<std::sync::atomic::AtomicUsize>);
impl craft_audio::ByteSource for CountedCaf {
    fn len(&self) -> u64 {
        128 * 1024
    }
    fn read_at(&self, offset: u64, bytes: &mut [u8]) -> std::io::Result<()> {
        if offset
            .checked_add(bytes.len() as u64)
            .is_none_or(|end| end > self.len())
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "outside counted fixture",
            ));
        }
        self.0
            .fetch_max(bytes.len(), std::sync::atomic::Ordering::Relaxed);
        bytes.fill(0);
        let header = b"caff\0\x01\0\0";
        for (index, byte) in bytes.iter_mut().enumerate() {
            if let Some(value) = usize::try_from(offset)
                .ok()
                .and_then(|at| at.checked_add(index))
                .and_then(|at| header.get(at))
            {
                *byte = *value;
            }
        }
        Ok(())
    }
}
fn force_native_probe_stays_bounded() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let largest = Arc::new(AtomicUsize::new(0));
    let result = craft_audio::Decoder::open_native(
        CountedCaf(largest.clone()),
        Some("caf"),
        &craft_audio::DecodeOptions::default(),
    );
    assert!(
        matches!(result, Err(craft_audio::AudioError::Unsupported(_))),
        "CAF must use caller's streaming fallback, never whole-file adapter"
    );
    let read_bytes = largest.load(Ordering::Relaxed);
    assert!(
        (1..=65536).contains(&read_bytes),
        "Explicit native probe requested {read_bytes} bytes"
    );
    read_bytes
}

fn compressed_seek_cases(directory: &Path) {
    let mut failures = Vec::new();
    for (filename, codec) in [
        ("tone.aac", "adts"),
        ("tone.ogg", "vorbis"),
        ("tone.opus", "opus"),
    ] {
        let path = directory.join(filename);
        let bytes = Arc::new(std::fs::read(&path).unwrap());
        assert!(bytes.len() < 1024 * 1024);
        let reference = deckcraft_media::audio::decode(&bytes).unwrap();
        assert_eq!(reference.rate, 48000);
        assert_eq!(reference.channels, 1);
        assert!(reference.duration() >= 5.9);
        for start in [0.0_f64, 0.25, 3.25] {
            let source = Source::file(&path).unwrap();
            let output = Output::default();
            let mut player = Player::new(Some(Box::new(output.clone())));
            player.play_source(
                1,
                source.identity(),
                &source,
                VoiceSpec {
                    clip: ClipParams::default(),
                    looping: false,
                    duration: reference.duration(),
                    audio: true,
                },
                Some(start),
            );
            ready(&mut player, 1);
            let actual = output.pull_frames(4096, 1, reference.rate);
            let offset = (start * f64::from(reference.rate)).round() as usize;
            let skip = if start == 0.0 { 0 } else { 2048 };
            let limit = if start == 0.0 { 0.0001_f32 } else { 0.005_f32 };
            let maximum = actual
                .iter()
                .enumerate()
                .skip(skip)
                .map(|(i, v)| (v - reference.samples[offset + i]).abs())
                .fold(0.0_f32, f32::max);
            let finite = actual.iter().all(|v| v.is_finite());
            let mut best_shift = 0;
            let mut best_rms = f64::INFINITY;
            if !finite || maximum > limit {
                for shift in -4096_i64..=4096 {
                    let reference_start = offset as i64 + skip as i64 + shift;
                    if reference_start < 0
                        || reference_start as usize + actual.len() - skip > reference.samples.len()
                    {
                        continue;
                    }
                    let mse = actual[skip..]
                        .iter()
                        .zip(reference.samples[reference_start as usize..].iter())
                        .map(|(a, b)| f64::from(*a - *b).powi(2))
                        .sum::<f64>()
                        / (actual.len() - skip) as f64;
                    if mse < best_rms {
                        best_rms = mse;
                        best_shift = shift;
                    }
                }
                failures.push(format!(
                    "{codec} start{start}: max{maximum} >{limit}, best_shift{best_shift}, rms{}",
                    best_rms.sqrt()
                ));
            } else {
                best_rms = 0.0;
            }
            println!(
                "{{\"codec\":\"{codec}\",\"start_seconds\":{start},\"frames\":4096,\"settled_skip_frames\":{skip},\"max_error\":{maximum},\"limit\":{limit},\"best_shift_on_failure\":{best_shift},\"best_rms_on_failure\":{},\"finite\":{finite}}}",
                best_rms.sqrt()
            );
            player.stop_all();
        }
    }
    assert!(
        failures.is_empty(),
        "Compressed streaming seek mismatches: {}",
        failures.join("; ")
    );
}

fn main() {
    let force_native_probe_bytes = force_native_probe_stays_bounded();
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(
        args.len(),
        4,
        "Expected large WAV, MP4 and compressed-fixture directory"
    );
    let wav = Path::new(&args[1]);
    let video = Path::new(&args[2]);
    let audio = Source::file(wav).unwrap();
    assert!(audio.len() > 512 * 1024 * 1024);
    assert_eq!(audio.identity(), audio.clone().identity());
    let info = deckcraft_media::probe_source(&audio).unwrap();
    let audio_info = info.audio.as_ref().unwrap();
    assert_eq!((audio_info.sample_rate, audio_info.channels), (8000, 2));
    assert!((info.duration() - 4.0).abs() < 0.001);
    let output = Output::default();
    let mut player = Player::new(Some(Box::new(output.clone())));
    assert!(!player.any_playing());
    assert!(player.status(1).is_none());
    player.play_source(
        1,
        audio.identity(),
        &audio,
        VoiceSpec {
            clip: ClipParams::default(),
            looping: false,
            duration: info.duration(),
            audio: true,
        },
        None,
    );
    ready(&mut player, 1);
    check_samples(&output.pull(), 0.125, -0.25);
    player.seek(1, 3.0);
    ready(&mut player, 1);
    check_samples(&output.pull(), 0.375, -0.5);
    let position = player.status(1).unwrap().position;
    assert!((3.0..3.1).contains(&position), "Seek position {position}");
    player.pause(1);
    assert_eq!(player.status(1).unwrap().state, PlayState::Paused);
    assert!(output.pull().iter().all(|v| *v == 0.0));
    player.stop_all();
    assert!(!player.any_playing());
    drop(player);

    let source = Source::file(video).unwrap();
    assert!(source.len() > 512 * 1024 * 1024);
    let info = deckcraft_media::probe_source(&source).unwrap();
    let geometry = info.video.as_ref().unwrap();
    assert_eq!((geometry.width, geometry.height), (64, 48));
    let mut decoder = VideoDecoder::open_source(source.clone()).unwrap();
    let mut frame_count = 0;
    while let Some(frame) = decoder.next_frame().unwrap() {
        assert_eq!(
            (frame.width, frame.height, frame.rgba.len()),
            (64, 48, 64 * 48 * 4)
        );
        assert!(frame.rgba.chunks_exact(4).all(|p| p[3] == 255));
        frame_count += 1;
        assert!(frame_count <= 16);
    }
    assert_eq!(frame_count, 8);
    decoder.seek(0.5);
    let seek_frame = decoder.next_frame().unwrap().unwrap();
    assert!((seek_frame.time - 0.5).abs() < 0.126);
    let poster = deckcraft_media::poster_frame_source(&source, 0.5).unwrap();
    assert_eq!((poster.width, poster.height), (64, 48));

    let mut queue = media_queue::Queue::new(video);
    let deadline = Instant::now() + Duration::from_secs(3);
    while !queue.ready && Instant::now() < deadline {
        queue.poll(video);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(queue.ready);
    assert!(queue.items.iter().any(|item| item.path == video));
    assert!(
        !queue
            .items
            .iter()
            .any(|item| item.path.file_name().unwrap() == "empty.mp4")
    );
    assert!(
        !queue
            .items
            .iter()
            .any(|item| item.path.file_name().unwrap() == "directory.mp4")
    );
    compressed_seek_cases(Path::new(&args[3]));
    println!(
        "{{\"passed\":true,\"wav_bytes\":{},\"video_bytes\":{},\"decoded_frames\":{},\"sample_assertions\":1024,\"seek_position\":{},\"queue_items\":{},\"audio_output\":\"synthetic callback; no device\",\"force_native_largest_read_bytes\":{}}}",
        audio.len(),
        source.len(),
        frame_count,
        position,
        queue.items.len(),
        force_native_probe_bytes
    );
}
