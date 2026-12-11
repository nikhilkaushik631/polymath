//! Local GIF workflows. Format metadata follows GIF89a; application timing,
//! budgets and controls are original Polymath policy, not reference-site parity.
use super::{MediaInfo, MediaStream, Report, WorkDir, cancelled, destination, publish};
use image::{ImageEncoder, RgbaImage};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
#[path = "animation_gif.rs"]
mod gif;
#[path = "animation_images.rs"]
mod images;
#[path = "animation_video.rs"]
mod video;

const MAX_GIF_INPUT: u64 = 128 * 1024 * 1024;
const MAX_OUTPUT: u64 = 512 * 1024 * 1024;
const MAX_WORK_PIXELS: u64 = 1_000_000_000;
const MAX_PREVIEW_BYTES: u64 = 32 * 1024 * 1024;
const MAX_PREVIEW_FRAMES: usize = 120;
const TIME_LIMIT: Duration = Duration::from_secs(120);
pub const MAX_ANIMATION_SOURCES: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GifFit {
    Fit,
    Fill,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GifQuality {
    Best,
    Balanced,
    Fast,
}
impl GifQuality {
    fn speed(self) -> i32 {
        match self {
            Self::Best => 1,
            Self::Balanced => 10,
            Self::Fast => 30,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GifExtractMode {
    Current { index: usize },
    All,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GifMakeOptions {
    pub width: u32,
    pub height: u32,
    pub fit: GifFit,
    pub background: [u8; 3],
    pub delay_ms: u32,
    pub loop_forever: bool,
    pub quality: GifQuality,
}
impl Default for GifMakeOptions {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            fit: GifFit::Fit,
            background: [255; 3],
            delay_ms: 100,
            loop_forever: true,
            quality: GifQuality::Balanced,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VideoGifOptions {
    pub start: f64,
    pub end: Option<f64>,
    pub width: u32,
    pub fps: u32,
    pub loop_forever: bool,
    pub quality: GifQuality,
}
impl Default for VideoGifOptions {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: None,
            width: 0,
            fps: 10,
            loop_forever: true,
            quality: GifQuality::Balanced,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum AnimationOperation {
    Extract { mode: GifExtractMode },
    Images { options: GifMakeOptions },
    Video { options: VideoGifOptions },
}
impl AnimationOperation {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Extract {
                mode: GifExtractMode::Current { .. },
            } => "png",
            Self::Extract {
                mode: GifExtractMode::All,
            } => "zip",
            _ => "gif",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationRequest {
    pub sources: Vec<PathBuf>,
    pub operation: AnimationOperation,
}
#[derive(Clone, Debug, Serialize)]
pub struct GifFrameInfo {
    pub index: usize,
    pub delay_cs: u16,
    pub timestamp_cs: u64,
    pub left: u16,
    pub top: u16,
    pub width: u16,
    pub height: u16,
    pub disposal: u8,
}
#[derive(Clone, Debug, Serialize)]
pub struct GifInfo {
    pub width: u32,
    pub height: u32,
    pub frame_count: usize,
    pub duration_cs: u64,
    pub loop_count: Option<u16>,
    pub frames: Vec<GifFrameInfo>,
}
#[derive(Clone, Debug, Serialize)]
pub struct AnimationSummary {
    pub width: u32,
    pub height: u32,
    pub frame_count: usize,
    pub duration_cs: u64,
    pub loop_forever: bool,
    pub source_count: usize,
}
#[derive(Clone, Debug)]
pub struct AnimationPreviewFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub delay_cs: u16,
    pub index: usize,
}
#[derive(Clone, Debug)]
pub struct AnimationPreview {
    pub summary: AnimationSummary,
    pub frames: Vec<AnimationPreviewFrame>,
    pub truncated: bool,
}

struct Guard<'a> {
    started: Instant,
    cancel: &'a AtomicBool,
    output_limit: u64,
}
impl<'a> Guard<'a> {
    fn new(cancel: &'a AtomicBool) -> Self {
        Self {
            started: Instant::now(),
            cancel,
            output_limit: MAX_OUTPUT,
        }
    }
    fn check(&self) -> Result<(), String> {
        cancelled(self.cancel)?;
        if self.started.elapsed() >= TIME_LIMIT {
            Err("Animation processing exceeded two minutes; no output was published.".into())
        } else {
            Ok(())
        }
    }
    fn remaining(&self) -> Result<Duration, String> {
        self.check()?;
        TIME_LIMIT
            .checked_sub(self.started.elapsed())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| "Animation processing timed out.".into())
    }
}
fn validate(request: &AnimationRequest) -> Result<(), String> {
    if request.sources.is_empty()
        || request.sources.len() > MAX_ANIMATION_SOURCES
        || request.sources.iter().any(|p| !p.is_absolute())
    {
        return Err("Choose 1–1000 absolute local source paths.".into());
    }
    match &request.operation {
        AnimationOperation::Extract { .. } if request.sources.len() != 1 => {
            Err("Choose one GIF to extract.".into())
        }
        AnimationOperation::Video { .. } if request.sources.len() != 1 => {
            Err("Choose one video to animate.".into())
        }
        AnimationOperation::Images { options: o } => {
            if !(20..=10_000).contains(&o.delay_ms) || o.delay_ms % 10 != 0 {
                return Err("Frame delay must be 20–10,000 ms in 10 ms steps.".into());
            }
            if (o.width == 0) != (o.height == 0) {
                return Err("Set both canvas dimensions or use automatic size.".into());
            }
            if o.width != 0 {
                canvas(o.width, o.height)?;
            }
            Ok(())
        }
        AnimationOperation::Video { options: o } => {
            if !o.start.is_finite()
                || o.start < 0.0
                || o.end.is_some_and(|v| !v.is_finite() || v <= o.start)
                || !(1..=30).contains(&o.fps)
                || o.width > 4096
            {
                return Err("Use a finite video interval, width up to 4096, and 1–30 fps.".into());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
fn canvas(w: u32, h: u32) -> Result<(), String> {
    if w == 0 || h == 0 || w > 4096 || h > 4096 || u64::from(w) * u64::from(h) > 4_000_000 {
        Err("Animation canvas must be 1–4096 pixels per edge and at most 4 million pixels.".into())
    } else {
        Ok(())
    }
}
fn work_budget(w: u32, h: u32, n: usize) -> Result<(), String> {
    if u64::from(w)
        .checked_mul(u64::from(h))
        .and_then(|v| v.checked_mul(n as u64))
        .is_none_or(|v| v > MAX_WORK_PIXELS)
    {
        Err("Animation exceeds one billion decoded/output pixels; reduce dimensions or frame count.".into())
    } else {
        Ok(())
    }
}
fn read_local(path: &Path, limit: u64, g: &Guard<'_>) -> Result<Vec<u8>, String> {
    g.check()?;
    if !path.is_absolute() {
        return Err("Choose an absolute local source path.".into());
    }
    let before = fs::metadata(path).map_err(|e| format!("Cannot inspect source: {e}"))?;
    if !before.is_file() {
        return Err("Choose a regular local file, not a device or pipe.".into());
    }
    let mut file = File::open(path).map_err(|e| format!("Cannot open source: {e}"))?;
    let m = file.metadata().map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() == 0 || m.len() > limit {
        return Err(format!(
            "Choose a regular, nonempty file no larger than {} MiB.",
            limit / 1024 / 1024
        ));
    }
    let mut out = Vec::with_capacity(m.len() as usize);
    let mut chunk = [0; 65536];
    loop {
        g.check()?;
        let n = file.read(&mut chunk).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if out.len() as u64 + n as u64 > limit {
            return Err("Source grew beyond its input limit.".into());
        }
        out.extend_from_slice(&chunk[..n]);
    }
    Ok(out)
}
fn private_file(path: &Path) -> Result<File, String> {
    let mut o = OpenOptions::new();
    o.write(true).read(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
        .map_err(|e| format!("Cannot create private animation output: {e}"))
}
/// Bound position before writes, including encoder trailers and ZIP headers.
struct LimitedFile<'a, 'g> {
    file: File,
    position: u64,
    g: &'a Guard<'g>,
}
impl<'a, 'g> LimitedFile<'a, 'g> {
    fn new(path: &Path, g: &'a Guard<'g>) -> Result<Self, String> {
        Ok(Self {
            file: private_file(path)?,
            position: 0,
            g,
        })
    }
}
impl Write for LimitedFile<'_, '_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.g.check().map_err(io::Error::other)?;
        if self
            .position
            .checked_add(b.len() as u64)
            .is_none_or(|p| p > self.g.output_limit)
        {
            return Err(io::Error::other(format!(
                "Animation output exceeds its {} MiB budget; reduce frame count or dimensions.",
                self.g.output_limit / 1024 / 1024
            )));
        }
        let n = self.file.write(b)?;
        self.position += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.g.check().map_err(io::Error::other)?;
        self.file.flush()
    }
}
impl Seek for LimitedFile<'_, '_> {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        self.g.check().map_err(io::Error::other)?;
        let position = self.file.seek(p)?;
        if position > self.g.output_limit {
            return Err(io::Error::other("Animation seek exceeds output budget."));
        }
        self.position = position;
        Ok(position)
    }
}
fn write_png(mut output: impl Write, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    image::codecs::png::PngEncoder::new(&mut output)
        .write_image(rgba, w, h, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("Cannot encode frame PNG: {e}"))
}

pub fn gif_probe(path: &Path, cancel: &AtomicBool) -> Result<GifInfo, String> {
    let g = Guard::new(cancel);
    let bytes = read_local(path, MAX_GIF_INPUT, &g)?;
    gif::inspect(&bytes, &g)
}
pub fn animation_summary(
    request: &AnimationRequest,
    cancel: &AtomicBool,
) -> Result<AnimationSummary, String> {
    let g = Guard::new(cancel);
    summarize(request, &g)
}
fn summarize(request: &AnimationRequest, g: &Guard<'_>) -> Result<AnimationSummary, String> {
    validate(request)?;
    g.check()?;
    match &request.operation {
        AnimationOperation::Extract { mode } => {
            let bytes = read_local(&request.sources[0], MAX_GIF_INPUT, g)?;
            let info = gif::inspect(&bytes, g)?;
            gif::summary(&info, *mode)
        }
        AnimationOperation::Images { options } => images::summary(&request.sources, options, g),
        AnimationOperation::Video { options } => {
            video::summary(&request.sources[0], options, g).map(|p| p.summary)
        }
    }
}
fn preview_dimensions(s: &AnimationSummary, count: usize) -> (u32, u32) {
    let scale = (640.0 / f64::from(s.width.max(s.height))).min(1.0).min(
        (MAX_PREVIEW_BYTES as f64 / (4.0 * s.width as f64 * s.height as f64 * count.max(1) as f64))
            .sqrt(),
    );
    (
        (s.width as f64 * scale).floor().max(1.0) as u32,
        (s.height as f64 * scale).floor().max(1.0) as u32,
    )
}
fn preview_frame(
    s: &AnimationSummary,
    count: usize,
    index: usize,
    delay_cs: u16,
    rgba: Vec<u8>,
    g: &Guard<'_>,
) -> Result<AnimationPreviewFrame, String> {
    g.check()?;
    let (w, h) = preview_dimensions(s, count);
    let source = RgbaImage::from_raw(s.width, s.height, rgba)
        .ok_or("Decoded frame dimensions are inconsistent.")?;
    let image = if (w, h) == (s.width, s.height) {
        source
    } else {
        image::imageops::resize(&source, w, h, image::imageops::FilterType::Triangle)
    };
    g.check()?;
    Ok(AnimationPreviewFrame {
        width: w,
        height: h,
        rgba: image.into_raw(),
        delay_cs,
        index,
    })
}

pub fn animation_preview(
    request: &AnimationRequest,
    cancel: &AtomicBool,
) -> Result<AnimationPreview, String> {
    let mut g = Guard::new(cancel);
    g.output_limit = MAX_GIF_INPUT;
    validate(request)?;
    g.check()?;
    if let AnimationOperation::Extract { mode } = request.operation {
        return gif::preview_extract(&request.sources[0], mode, &g);
    }
    let summary = summarize(request, &g)?;
    let count = summary.frame_count.min(MAX_PREVIEW_FRAMES);
    let work = WorkDir::create(&std::env::temp_dir())?;
    let path = work.0.join("preview.gif");
    encode(request, &summary, count, &path, &g)?;
    let bytes = read_local(&path, MAX_GIF_INPUT, &g)?;
    // Decode the actual quantized prefix, then make bounded display thumbnails.
    let mut limits = gif::decode_limits(&summary, count);
    limits.max_bytes = MAX_WORK_PIXELS * 4;
    let mut frames = Vec::with_capacity(count);
    craft_gif::frames::visit_frames(
        &bytes,
        &limits,
        || g.check().map_err(gif::error),
        |i, f| {
            let delay = (f.delay_ms / 10) as u16;
            let frame = preview_frame(&summary, count, i, delay, f.rgba, &g).map_err(gif::error)?;
            frames.push(frame);
            Ok(())
        },
    )
    .map_err(|e| e.to_string())?;
    g.check()?;
    Ok(AnimationPreview {
        truncated: count < summary.frame_count,
        summary,
        frames,
    })
}
fn encode(
    request: &AnimationRequest,
    s: &AnimationSummary,
    count: usize,
    path: &Path,
    g: &Guard<'_>,
) -> Result<(), String> {
    match &request.operation {
        AnimationOperation::Images { options } => {
            images::encode(&request.sources, options, s, count, path, g)
        }
        AnimationOperation::Video { options } => {
            video::encode(&request.sources[0], options, s, count, path, g)
        }
        _ => Err("Extraction does not create an animation.".into()),
    }
}
pub fn export_animation(
    request: &AnimationRequest,
    output: &Path,
    cancel: &AtomicBool,
) -> Result<Report, String> {
    let g = Guard::new(cancel);
    validate(request)?;
    g.check()?;
    let extension = request.operation.extension();
    if !output.is_absolute()
        || !output
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.eq_ignore_ascii_case(extension))
    {
        return Err(format!("Choose an absolute new .{extension} output path."));
    }
    let output = destination(output)?;
    let work = WorkDir::create(output.parent().ok_or("Choose an output folder.")?)?;
    let staged = work.0.join(format!("result.{extension}"));
    let summary = if let AnimationOperation::Extract { mode } = request.operation {
        gif::extract(&request.sources[0], mode, &staged, &g)?
    } else {
        let s = summarize(request, &g)?;
        encode(request, &s, s.frame_count, &staged, &g)?;
        s
    };
    g.check()?;
    let size = fs::metadata(&staged).map_err(|e| e.to_string())?.len();
    if size == 0 || size > MAX_OUTPUT {
        return Err("Animation output is empty or exceeds 512 MiB.".into());
    }
    let report = output_report(output.clone(), size, extension, &summary);
    g.check()?;
    publish(&staged, &output, cancel)?;
    Ok(report)
}
fn output_report(output: PathBuf, size: u64, extension: &str, s: &AnimationSummary) -> Report {
    let duration = s.duration_cs as f64 / 100.0;
    let tags = BTreeMap::from([
        ("frame_count".into(), s.frame_count.to_string()),
        ("loop_forever".into(), s.loop_forever.to_string()),
        ("duration_cs".into(), s.duration_cs.to_string()),
    ]);
    let streams = if extension == "zip" {
        Vec::new()
    } else {
        vec![MediaStream {
            index: 0,
            kind: "video".into(),
            codec: extension.into(),
            width: Some(s.width),
            height: Some(s.height),
            display_width: Some(s.width),
            display_height: Some(s.height),
            rotation: None,
            fps: None,
            sample_rate: None,
            channels: None,
            channel_layout: None,
            bit_rate: None,
            duration: Some(duration),
            start_time: Some(0.0),
            sample_format: None,
            bits_per_sample: None,
            bits_per_raw_sample: None,
            tags: BTreeMap::new(),
        }]
    };
    Report {
        output: output.clone(),
        info: MediaInfo {
            path: output,
            size_bytes: size,
            duration,
            container: extension.into(),
            bit_rate: None,
            streams,
            tags,
            metadata_truncated: false,
        },
        source_count: s.source_count,
        warnings: if extension == "gif" {
            vec!["GIF uses palette colors and centisecond timing; generated frames are opaque. Source metadata and audio are omitted.".into()]
        } else {
            Vec::new()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animation_input_validation_precedes_access_and_preview_budget_covers_extreme_aspect() {
        let request = AnimationRequest {
            sources: vec![PathBuf::from("/not-present.png")],
            operation: AnimationOperation::Images {
                options: GifMakeOptions {
                    width: 4096,
                    height: 4096,
                    ..Default::default()
                },
            },
        };
        assert!(
            animation_summary(&request, &AtomicBool::new(false))
                .unwrap_err()
                .contains("canvas")
        );
        let request = AnimationRequest {
            sources: vec![PathBuf::from("/not-present.gif")],
            operation: AnimationOperation::Extract {
                mode: GifExtractMode::All,
            },
        };
        assert!(
            animation_preview(&request, &AtomicBool::new(true))
                .unwrap_err()
                .to_lowercase()
                .contains("cancel")
        );
        for (w, h) in [(4000, 4000), (16000, 1), (1, 16000)] {
            let s = AnimationSummary {
                width: w,
                height: h,
                frame_count: 1000,
                duration_cs: 1000,
                loop_forever: true,
                source_count: 1,
            };
            let (pw, ph) = preview_dimensions(&s, 120);
            assert!(pw > 0 && ph > 0 && pw.max(ph) <= 640);
            assert!(u64::from(pw) * u64::from(ph) * 4 * 120 <= MAX_PREVIEW_BYTES);
        }
    }
    #[test]
    fn animation_output_guard_refuses_budget_crossing_without_writing_or_replacing() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let cancel = AtomicBool::new(false);
        let mut g = Guard::new(&cancel);
        g.output_limit = 4;
        let path = work.0.join("bounded.bin");
        let mut file = LimitedFile::new(&path, &g).unwrap();
        file.write_all(b"1234").unwrap();
        assert!(file.write_all(b"5").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"1234");
        assert!(LimitedFile::new(&path, &g).is_err());
    }
    /// Explicit full-path resource benchmark. All fixtures are synthetic and
    /// owned by the scoped private directory; no source from the user is read.
    #[test]
    #[ignore = "bounded maximum GIF workflow benchmark; root runs explicitly"]
    fn animation_maximum_workflow_benchmark() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let cancel = AtomicBool::new(false);
        let still = work.0.join("tiny.png");
        write_png(
            File::create(&still).unwrap(),
            2,
            2,
            &[230, 10, 30, 255].repeat(4),
        )
        .unwrap();
        let images = AnimationRequest {
            sources: vec![still; 1000],
            operation: AnimationOperation::Images {
                options: GifMakeOptions::default(),
            },
        };
        let animation = work.0.join("thousand.gif");
        let report = export_animation(&images, &animation, &cancel).unwrap();
        assert_eq!(report.info.tags["frame_count"], "1000");
        let extract = AnimationRequest {
            sources: vec![animation],
            operation: AnimationOperation::Extract {
                mode: GifExtractMode::All,
            },
        };
        export_animation(&extract, &work.0.join("thousand.zip"), &cancel).unwrap();
        let large = work.0.join("four-million.png");
        write_png(
            File::create(&large).unwrap(),
            2000,
            2000,
            &[23, 80, 180, 255].repeat(4_000_000),
        )
        .unwrap();
        let large_request = AnimationRequest {
            sources: vec![large],
            operation: AnimationOperation::Images {
                options: GifMakeOptions::default(),
            },
        };
        let result = export_animation(&large_request, &work.0.join("large.gif"), &cancel).unwrap();
        assert_eq!(result.info.streams[0].width, Some(2000));
        let source = work.0.join("minute.mp4");
        let mut cmd = super::super::command("ffmpeg").unwrap();
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "color=c=red:s=32x24:r=30:d=60",
            "-an",
            "-threads",
            "1",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-n",
        ])
        .arg(&source);
        super::super::process::run(&mut cmd, &cancel, Duration::from_secs(60), Some(&source))
            .unwrap();
        let video = AnimationRequest {
            sources: vec![source],
            operation: AnimationOperation::Video {
                options: VideoGifOptions {
                    end: Some(60.0),
                    fps: 30,
                    ..Default::default()
                },
            },
        };
        let output = work.0.join("minute.gif");
        let result = export_animation(&video, &output, &cancel).unwrap();
        assert_eq!(result.info.tags["frame_count"], "1800");
        assert_eq!(result.info.duration, 60.0);
    }
}
