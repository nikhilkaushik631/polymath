//! Explicit, local, non-destructive compression. Every result is a new file.
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

static NEXT_WORK: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    High,
    #[default]
    Balanced,
    Small,
}
impl Preset {
    pub const ALL: [Self; 3] = [Self::High, Self::Balanced, Self::Small];
    pub fn label(self) -> &'static str {
        match self {
            Self::High => "High quality",
            Self::Balanced => "Balanced",
            Self::Small => "Small file",
        }
    }
    fn max_edge(self) -> u32 {
        match self {
            Self::High => 2560,
            Self::Balanced => 1920,
            Self::Small => 1280,
        }
    }
    fn jpeg_q(self) -> &'static str {
        match self {
            Self::High => "3",
            Self::Balanced => "5",
            Self::Small => "8",
        }
    }
    fn webp_quality(self) -> &'static str {
        match self {
            Self::High => "88",
            Self::Balanced => "76",
            Self::Small => "60",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pdf,
    Document,
    Spreadsheet,
    Presentation,
    Image,
    Audio,
    Video,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Document => "Document",
            Self::Spreadsheet => "Spreadsheet",
            Self::Presentation => "Presentation",
            Self::Image => "Image",
            Self::Audio => "Audio",
            Self::Video => "Video",
        }
    }
}

pub const EXTENSIONS: &[&str] = &[
    "pdf", "docx", "xlsx", "pptx", "ppsx", "potx", "jpg", "jpeg", "png", "webp", "bmp", "tif",
    "tiff", "mp3", "m4a", "aac", "wav", "aiff", "aif", "caf", "flac", "ogg", "opus", "mp4", "m4v",
    "mov", "webm", "mkv",
];

pub fn kind(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "pdf" => Kind::Pdf,
        "docx" => Kind::Document,
        "xlsx" => Kind::Spreadsheet,
        "pptx" | "ppsx" | "potx" => Kind::Presentation,
        "jpg" | "jpeg" | "png" | "webp" | "bmp" | "tif" | "tiff" => Kind::Image,
        "mp3" | "m4a" | "aac" | "wav" | "aiff" | "aif" | "caf" | "flac" | "ogg" | "opus" => {
            Kind::Audio
        }
        "mp4" | "m4v" | "mov" | "webm" | "mkv" => Kind::Video,
        _ => return None,
    })
}

pub struct ResultFile {
    pub path: PathBuf,
    pub before: u64,
    pub after: u64,
}

fn output_extension(path: &Path, file_kind: Kind) -> &'static str {
    match file_kind {
        Kind::Audio => "m4a",
        Kind::Video => "mp4",
        Kind::Image => match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => "png",
            "webp" => "webp",
            _ => "jpg",
        },
        Kind::Pdf => "pdf",
        Kind::Document => "docx",
        Kind::Spreadsheet => "xlsx",
        Kind::Presentation => match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "ppsx" => "ppsx",
            "potx" => "potx",
            _ => "pptx",
        },
    }
}

fn destination(source: &Path, folder: Option<&Path>, file_kind: Kind) -> Result<PathBuf, String> {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("File name is not valid UTF-8")?;
    let parent = match folder {
        Some(dir) => dir,
        None => source.parent().ok_or("File has no parent folder")?,
    };
    if !parent.is_dir() {
        return Err(format!(
            "Output folder is unavailable: {}",
            parent.display()
        ));
    }
    let ext = output_extension(source, file_kind);
    for suffix in 1..=999 {
        let name = if suffix == 1 {
            format!("{stem}-compressed.{ext}")
        } else {
            format!("{stem}-compressed-{suffix}.{ext}")
        };
        let path = parent.join(name);
        if fs::symlink_metadata(&path).is_err() {
            return Ok(path);
        }
    }
    Err("Could not find a free output name".into())
}

fn tool(name: &str) -> Result<PathBuf, String> {
    for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        let path = Path::new(dir).join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let path = dir.join(name);
            if path.is_file() {
                return Ok(path);
            }
        }
    }
    Err(format!("Install {name} locally to compress this format"))
}

struct TempFile(PathBuf);
impl TempFile {
    fn new(output: &Path) -> Result<Self, String> {
        let id = NEXT_WORK.fetch_add(1, Ordering::Relaxed);
        let name = output
            .file_name()
            .ok_or("Output has no file name")?
            .to_string_lossy();
        let path = output.with_file_name(format!(".{name}.polymath-{id}.tmp"));
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        Ok(Self(path))
    }
}
impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn compress(
    source: &Path,
    folder: Option<&Path>,
    preset: Preset,
    cancel: &AtomicBool,
) -> Result<ResultFile, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    let metadata = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
    if !metadata.file_type().is_file() {
        return Err("Choose a regular local file".into());
    }
    let file_kind = kind(source).ok_or("This file type is not supported by Compress")?;
    let output = destination(source, folder, file_kind)?;
    let temporary = TempFile::new(&output)?;
    match file_kind {
        Kind::Pdf => compress_pdf(source, &temporary.0, preset, cancel)?,
        Kind::Document | Kind::Spreadsheet | Kind::Presentation => {
            compress_office(source, &temporary.0, preset, cancel, file_kind)?
        }
        Kind::Image | Kind::Audio | Kind::Video => {
            compress_ffmpeg(source, &temporary.0, file_kind, preset, cancel)?
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    let after = fs::metadata(&temporary.0).map_err(|e| e.to_string())?.len();
    if after >= metadata.len() {
        return Err("No smaller copy was produced. The original may already be optimized; try another preset.".into());
    }
    // Android denies hard links in app storage. Reserve a new destination instead,
    // and remove only that newly created file if copying fails.
    #[cfg(target_os = "android")]
    {
        let mut destination = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&output)
            .map_err(|e| format!("Could not save {}: {e}", output.display()))?;
        let copied = File::open(&temporary.0)
            .and_then(|mut source| std::io::copy(&mut source, &mut destination))
            .and_then(|_| destination.sync_all());
        if let Err(error) = copied {
            drop(destination);
            let _ = fs::remove_file(&output);
            return Err(format!("Could not save {}: {error}", output.display()));
        }
    }
    // Hard-linking publishes without replacing a file created by another process in the meantime.
    #[cfg(not(target_os = "android"))]
    fs::hard_link(&temporary.0, &output)
        .map_err(|e| format!("Could not save {}: {e}", output.display()))?;
    Ok(ResultFile {
        path: output,
        before: metadata.len(),
        after,
    })
}

fn compress_pdf(
    source: &Path,
    output: &Path,
    preset: Preset,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let bytes = fs::read(source).map_err(|e| e.to_string())?;
    let mut session = pdfcraft_engine::Session::new();
    let id = session
        .open(
            source.file_name().unwrap_or_default().to_string_lossy(),
            Some(source.to_string_lossy().into_owned()),
            Arc::new(bytes),
            None,
        )
        .map_err(|e| e.to_string())?;
    let mut settings = pdfcraft_engine::optimize::Settings::default();
    let (ppi, quality) = match preset {
        Preset::High => (220.0, 80),
        Preset::Balanced => (150.0, 60),
        Preset::Small => (96.0, 45),
    };
    settings.color.target_ppi = ppi;
    settings.gray.target_ppi = ppi;
    settings.color.above_ppi = ppi * 1.5;
    settings.gray.above_ppi = ppi * 1.5;
    settings.color.compression = pdfcraft_engine::optimize::Compression::Jpeg(quality);
    settings.gray.compression = pdfcraft_engine::optimize::Compression::Jpeg(quality);
    let job = session
        .optimize_job(id, &settings, &[])
        .map_err(|e| e.to_string())?;
    let (optimized, _) = job
        .run(|_| !cancel.load(Ordering::Relaxed))
        .map_err(|e| e.to_string())?;
    File::create(output)
        .and_then(|mut file| file.write_all(&optimized))
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
fn compress_ffmpeg(
    source: &Path,
    output: &Path,
    file_kind: Kind,
    preset: Preset,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let program = tool("ffmpeg")?;
    let mut command = Command::new(program);
    command
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-y",
            "-protocol_whitelist",
            "file,pipe,fd",
            "-i",
        ])
        .arg(source);
    match file_kind {
        Kind::Image => {
            command
                .args(["-map", "0:v:0", "-frames:v", "1", "-vf"])
                .arg(format!(
                    "scale={}:{}:force_original_aspect_ratio=decrease",
                    preset.max_edge(),
                    preset.max_edge()
                ));
            match output_extension(source, file_kind) {
                "png" => {
                    command.args(["-c:v", "png", "-compression_level", "9", "-f", "image2"]);
                }
                "webp" => {
                    command.args([
                        "-c:v",
                        "libwebp",
                        "-quality",
                        preset.webp_quality(),
                        "-f",
                        "image2",
                    ]);
                }
                _ => {
                    command.args(["-c:v", "mjpeg", "-q:v", preset.jpeg_q(), "-f", "image2"]);
                }
            }
        }
        Kind::Audio => {
            let bitrate = match preset {
                Preset::High => "256k",
                Preset::Balanced => "160k",
                Preset::Small => "96k",
            };
            command.args([
                "-map", "0:a:0", "-vn", "-c:a", "aac", "-b:a", bitrate, "-f", "ipod",
            ]);
        }
        Kind::Video => {
            let crf = match preset {
                Preset::High => "20",
                Preset::Balanced => "24",
                Preset::Small => "29",
            };
            command
                .args(["-map", "0:v:0", "-map", "0:a:0?", "-vf"])
                .arg(format!(
                    "scale={}:{}:force_original_aspect_ratio=decrease:force_divisible_by=2",
                    preset.max_edge(),
                    preset.max_edge()
                ))
                .args([
                    "-c:v",
                    "libx264",
                    "-preset",
                    "medium",
                    "-crf",
                    crf,
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "160k",
                    "-movflags",
                    "+faststart",
                    "-f",
                    "mp4",
                ]);
        }
        _ => return Err("Not an FFmpeg format".into()),
    }
    command
        .arg(output)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Cancelled".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                return Err(format!(
                    "FFmpeg could not compress this file (exit status {status})"
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[cfg(target_os = "android")]
fn compress_ffmpeg(
    source: &Path,
    output: &Path,
    kind: Kind,
    preset: Preset,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if kind == Kind::Image {
        compress_android_image(source, output, preset, cancel)
    } else {
        Err("Audio and video compression are not available in this Android build.".into())
    }
}

#[cfg(target_os = "android")]
fn compress_android_image(
    source: &Path,
    output: &Path,
    preset: Preset,
    cancel: &AtomicBool,
) -> Result<(), String> {
    use image::ImageDecoder;
    let mut reader = image::ImageReader::open(source)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(128 * 1024 * 1024);
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    picture.apply_orientation(orientation);
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    let picture = if picture.width().max(picture.height()) > preset.max_edge() {
        picture.thumbnail(preset.max_edge(), preset.max_edge())
    } else {
        picture
    };
    let mut file = File::create(output).map_err(|e| e.to_string())?;
    match output_extension(source, Kind::Image) {
        "png" => picture
            .write_to(&mut file, image::ImageFormat::Png)
            .map_err(|e| e.to_string()),
        "webp" => picture
            .write_to(&mut file, image::ImageFormat::WebP)
            .map_err(|e| e.to_string()),
        _ => {
            let quality = match preset {
                Preset::High => 90,
                Preset::Balanced => 78,
                Preset::Small => 62,
            };
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, quality)
                .encode_image(&picture.to_rgb8())
                .map_err(|e| e.to_string())
        }
    }
}

fn compress_office(
    source: &Path,
    output: &Path,
    preset: Preset,
    cancel: &AtomicBool,
    file_kind: Kind,
) -> Result<(), String> {
    let input = File::open(source).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(input).map_err(|e| format!("Invalid Office file: {e}"))?;
    if archive.by_name("[Content_Types].xml").is_err() {
        return Err("This file is not a valid Office file".into());
    }
    if archive
        .file_names()
        .any(|name| name.starts_with("_xmlsignatures/"))
    {
        return Err(
            "Signed Office files cannot be compressed without invalidating the signature".into(),
        );
    }
    let file = File::create(output).map_err(|e| e.to_string())?;
    let mut writer = zip::ZipWriter::new(file);
    let scratch = ScratchDir::new(output)?;
    let media_prefix = match file_kind {
        Kind::Document => "word/media/",
        Kind::Spreadsheet => "xl/media/",
        Kind::Presentation => "ppt/media/",
        _ => return Err("Not an Office file".into()),
    };
    for index in 0..archive.len() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled".into());
        }
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let name = entry.name().to_owned();
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(match preset {
                Preset::High => 6,
                Preset::Balanced => 8,
                Preset::Small => 9,
            }));
        if entry.is_dir() {
            writer
                .add_directory(name, options)
                .map_err(|e| e.to_string())?;
        } else {
            writer
                .start_file(name, options)
                .map_err(|e| e.to_string())?;
            let ext = Path::new(entry.name())
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let optimize_image = entry.name().starts_with(media_prefix)
                && matches!(ext.as_str(), "png" | "jpg" | "jpeg")
                && entry.size() <= 64 * 1024 * 1024;
            if optimize_image {
                let mut original = Vec::with_capacity(entry.size() as usize);
                entry
                    .read_to_end(&mut original)
                    .map_err(|e| e.to_string())?;
                let input = scratch.0.join(format!("input.{ext}"));
                let candidate = scratch.0.join(format!("candidate.{ext}"));
                fs::write(&input, &original).map_err(|e| e.to_string())?;
                let optimized = compress_ffmpeg(&input, &candidate, Kind::Image, preset, cancel)
                    .ok()
                    .and_then(|_| fs::read(&candidate).ok());
                if let Some(bytes) = optimized.filter(|bytes| bytes.len() < original.len()) {
                    writer.write_all(&bytes).map_err(|e| e.to_string())?;
                } else {
                    writer.write_all(&original).map_err(|e| e.to_string())?;
                }
            } else {
                std::io::copy(&mut entry, &mut writer).map_err(|e| e.to_string())?;
            }
        }
    }
    writer.finish().map_err(|e| e.to_string())?;
    Ok(())
}

struct ScratchDir(PathBuf);
impl ScratchDir {
    fn new(output: &Path) -> Result<Self, String> {
        let id = NEXT_WORK.fetch_add(1, Ordering::Relaxed);
        let path = output.with_file_name(format!(
            ".polymath-presentation-{}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).map_err(|e| e.to_string())?;
        Ok(Self(path))
    }
}
impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_map_to_safe_output_types() {
        assert_eq!(kind(Path::new("a.pdf")), Some(Kind::Pdf));
        assert_eq!(kind(Path::new("a.pptx")), Some(Kind::Presentation));
        assert_eq!(kind(Path::new("a.svg")), None);
        assert_eq!(output_extension(Path::new("x.wav"), Kind::Audio), "m4a");
        assert_eq!(output_extension(Path::new("x.mov"), Kind::Video), "mp4");
        assert_eq!(
            output_extension(Path::new("x.ppsx"), Kind::Presentation),
            "ppsx"
        );
    }

    #[test]
    fn presentation_compression_keeps_source_and_office_parts()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_dir()?;
        let source = dir.0.join("slides.pptx");
        let mut writer = zip::ZipWriter::new(File::create(&source)?);
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer.start_file("[Content_Types].xml", stored)?;
        writer.write_all(b"<Types/>")?;
        writer.start_file("ppt/slides/slide1.xml", stored)?;
        writer.write_all("<slide>hello</slide>".repeat(20_000).as_bytes())?;
        writer.finish()?;
        let original = fs::read(&source)?;
        let result = compress(&source, None, Preset::Small, &AtomicBool::new(false))?;
        assert!(result.after < result.before);
        assert_eq!(fs::read(&source)?, original);
        let mut output = zip::ZipArchive::new(File::open(&result.path)?)?;
        let mut xml = String::new();
        output
            .by_name("ppt/slides/slide1.xml")?
            .read_to_string(&mut xml)?;
        assert_eq!(xml, "<slide>hello</slide>".repeat(20_000));
        let second = compress(&source, None, Preset::Small, &AtomicBool::new(false))?;
        assert_ne!(second.path, result.path);
        assert!(second.path.is_file());
        Ok(())
    }

    #[test]
    fn image_compression_writes_a_new_smaller_copy() -> Result<(), Box<dyn std::error::Error>> {
        let Ok(ffmpeg) = tool("ffmpeg") else {
            return Ok(());
        };
        let dir = test_dir()?;
        let source = dir.0.join("image.bmp");
        let status = Command::new(ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=red:s=640x480",
                "-frames:v",
                "1",
                "-y",
            ])
            .arg(&source)
            .status()?;
        assert!(status.success());
        let original = fs::read(&source)?;
        let result = compress(&source, None, Preset::Balanced, &AtomicBool::new(false))?;
        assert!(result.after < result.before);
        assert_eq!(
            result.path.extension().and_then(|s| s.to_str()),
            Some("jpg")
        );
        assert_eq!(fs::read(&source)?, original);
        assert!(result.path.is_file());
        Ok(())
    }

    #[test]
    fn audio_and_video_compression_keep_sources() -> Result<(), Box<dyn std::error::Error>> {
        let Ok(ffmpeg) = tool("ffmpeg") else {
            return Ok(());
        };
        let dir = test_dir()?;
        let audio = dir.0.join("tone.wav");
        let status = Command::new(&ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-y",
            ])
            .arg(&audio)
            .status()?;
        assert!(status.success());
        let audio_before = fs::read(&audio)?;
        let audio_result = compress(&audio, None, Preset::Balanced, &AtomicBool::new(false))?;
        assert!(audio_result.after < audio_result.before);
        assert_eq!(fs::read(&audio)?, audio_before);
        let video = dir.0.join("clip.mkv");
        let status = Command::new(ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=2:size=640x360:rate=30",
                "-c:v",
                "ffv1",
                "-y",
            ])
            .arg(&video)
            .status()?;
        assert!(status.success());
        let video_before = fs::read(&video)?;
        let video_result = compress(&video, None, Preset::Small, &AtomicBool::new(false))?;
        assert!(video_result.after < video_result.before);
        assert_eq!(fs::read(&video)?, video_before);
        assert_eq!(
            video_result.path.extension().and_then(|s| s.to_str()),
            Some("mp4")
        );
        Ok(())
    }

    struct TestDir(PathBuf);
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn test_dir() -> Result<TestDir, Box<dyn std::error::Error>> {
        let id = NEXT_WORK.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "polymath-compress-test-{}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path)?;
        Ok(TestDir(path))
    }
}
