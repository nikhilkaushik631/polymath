//! Explicit, local video exports through an installed FFmpeg CLI.
//! Paths are passed as process arguments; no shell, server, or network is used.

use serde_json::Value;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

static WORK_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Clip {
    pub path: PathBuf,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Debug)]
pub struct AudioTrack {
    pub path: PathBuf,
    /// Placement in the output timeline, in seconds.
    pub start: f64,
    /// Selected interval within the source file, in seconds.
    pub source_start: f64,
    pub source_end: f64,
    pub gain: f32,
    pub original: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransitionKind {
    #[default]
    Cut,
    Dissolve,
    FadeBlack,
    WipeLeft,
    WipeRight,
    SlideLeft,
    SlideRight,
}

impl TransitionKind {
    pub const ALL: [Self; 7] = [
        Self::Cut,
        Self::Dissolve,
        Self::FadeBlack,
        Self::WipeLeft,
        Self::WipeRight,
        Self::SlideLeft,
        Self::SlideRight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cut => "Cut",
            Self::Dissolve => "Dissolve",
            Self::FadeBlack => "Fade through black",
            Self::WipeLeft => "Wipe left",
            Self::WipeRight => "Wipe right",
            Self::SlideLeft => "Slide left",
            Self::SlideRight => "Slide right",
        }
    }

    fn ffmpeg_name(self) -> &'static str {
        match self {
            Self::Cut => "",
            Self::Dissolve => "fade",
            Self::FadeBlack => "fadeblack",
            Self::WipeLeft => "wipeleft",
            Self::WipeRight => "wiperight",
            Self::SlideLeft => "slideleft",
            Self::SlideRight => "slideright",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TransitionSpec {
    pub kind: TransitionKind,
    pub duration: f64,
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self {
            kind: TransitionKind::Cut,
            duration: 0.6,
        }
    }
}

impl TransitionSpec {
    pub fn overlap(self) -> f64 {
        if self.kind == TransitionKind::Cut {
            0.0
        } else {
            self.duration
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextPlacement {
    Top,
    #[default]
    Center,
    Bottom,
}

impl TextPlacement {
    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Center => "Center",
            Self::Bottom => "Bottom",
        }
    }
    fn ffmpeg_y(self) -> &'static str {
        match self {
            Self::Top => "h*0.10",
            Self::Center => "(h-text_h)/2",
            Self::Bottom => "h-text_h-h*0.10",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TextOverlay {
    pub text: String,
    pub start: f64,
    pub end: f64,
    pub placement: TextPlacement,
    pub size: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    Original,
    High,
    #[default]
    Balanced,
    Small,
    /// Temporary, low-resolution playback media; never offered as an export preset.
    Preview,
}

impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "Original size",
            Self::High => "High quality",
            Self::Balanced => "Balanced",
            Self::Small => "Small file",
            Self::Preview => "Preview",
        }
    }

    fn crf(self) -> u8 {
        match self {
            Self::Original => 18,
            Self::High => 21,
            Self::Balanced => 24,
            Self::Small => 29,
            Self::Preview => 30,
        }
    }

    fn max_edge(self) -> u32 {
        match self {
            Self::Original => 3840,
            Self::High => 1920,
            Self::Balanced => 1280,
            Self::Small => 854,
            Self::Preview => 640,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExportRequest {
    pub clips: Vec<Clip>,
    pub audio: Vec<AudioTrack>,
    pub transitions: Vec<TransitionSpec>,
    pub texts: Vec<TextOverlay>,
    pub mute_original: bool,
    pub output: PathBuf,
    pub quality: Quality,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Probe {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: Option<f64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportPhase {
    Validating,
    Encoding {
        clip_index: usize,
        clip_count: usize,
    },
    Joining,
    AddingAudio,
    Publishing,
    Done,
    Failed,
    Cancelled,
}

impl ExportPhase {
    pub fn label(&self) -> String {
        match self {
            Self::Validating => "Checking clips".into(),
            Self::Encoding {
                clip_index,
                clip_count,
            } => {
                format!("Processing clip {} of {}", clip_index + 1, clip_count)
            }
            Self::Joining => "Joining clips".into(),
            Self::AddingAudio => "Adding audio".into(),
            Self::Publishing => "Saving video".into(),
            Self::Done => "Export complete".into(),
            Self::Failed => "Export failed".into(),
            Self::Cancelled => "Export cancelled".into(),
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Cancelled)
    }
}

#[derive(Clone, Debug)]
pub struct ExportStatus {
    pub phase: ExportPhase,
    pub fraction: f32,
    pub output: Option<PathBuf>,
    pub error: Option<String>,
}

impl ExportStatus {
    fn new(phase: ExportPhase, fraction: f32) -> Self {
        Self {
            phase,
            fraction: fraction.clamp(0.0, 1.0),
            output: None,
            error: None,
        }
    }
}

pub struct ExportJob {
    updates: mpsc::Receiver<ExportStatus>,
    cancel_flag: Arc<AtomicBool>,
    status: ExportStatus,
}

impl ExportJob {
    /// Starts processing only after the user explicitly requests an export.
    pub fn spawn(request: ExportRequest) -> Result<Self, String> {
        if request.clips.is_empty() && request.audio.is_empty() {
            return Err("Add a video or audio segment before exporting".into());
        }
        let (tx, updates) = mpsc::channel();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel_flag);
        thread::Builder::new()
            .name("polymath-video-export".into())
            .spawn(move || {
                let result = export(&request, &tx, &worker_cancel);
                let status = match result {
                    Ok(()) => ExportStatus {
                        phase: ExportPhase::Done,
                        fraction: 1.0,
                        output: Some(request.output),
                        error: None,
                    },
                    Err(PipelineError::Cancelled) => ExportStatus::new(ExportPhase::Cancelled, 0.0),
                    Err(PipelineError::Message(error)) => ExportStatus {
                        phase: ExportPhase::Failed,
                        fraction: 0.0,
                        output: None,
                        error: Some(error),
                    },
                };
                let _ = tx.send(status);
            })
            .map_err(|error| format!("Could not start video export: {error}"))?;
        Ok(Self {
            updates,
            cancel_flag,
            status: ExportStatus::new(ExportPhase::Validating, 0.0),
        })
    }

    /// Nonblocking; drain updates once per UI frame.
    pub fn poll(&mut self) -> ExportStatus {
        while let Ok(update) = self.updates.try_recv() {
            self.status = update;
        }
        self.status.clone()
    }

    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }
}

enum PipelineError {
    Cancelled,
    Message(String),
}

impl From<String> for PipelineError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}

fn fail(error: impl std::fmt::Display) -> PipelineError {
    PipelineError::Message(error.to_string())
}

fn tool_path(name: &str) -> Result<PathBuf, String> {
    for prefix in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        let path = Path::new(prefix).join(name);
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
    Err(format!(
        "{name} is required for video editing. Install FFmpeg locally, then try again."
    ))
}

/// Inspects a local media file on demand. No persistent process is started.
#[cfg(not(target_os = "android"))]
pub fn probe(path: &Path) -> Result<Probe, String> {
    let path = local_file(path)?;
    let ffprobe = tool_path("ffprobe")?;
    let output = Command::new(ffprobe)
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file,pipe,fd",
            "-show_entries",
            "format=duration:stream=codec_type,codec_name,width,height,avg_frame_rate,duration",
            "-of",
            "json",
            "-i",
        ])
        .arg(path)
        .output()
        .map_err(|error| format!("Cannot inspect media: {error}"))?;
    if !output.status.success() {
        return Err(format!("Cannot inspect media: {}", brief(&output.stderr)));
    }
    let value: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Cannot read media information: {error}"))?;
    let streams = value["streams"]
        .as_array()
        .ok_or("Media contains no readable streams")?;
    let video = streams.iter().find(|s| s["codec_type"] == "video");
    let audio = streams.iter().find(|s| s["codec_type"] == "audio");
    let duration = number(&value["format"]["duration"])
        .or_else(|| {
            streams
                .iter()
                .filter_map(|s| number(&s["duration"]))
                .reduce(f64::max)
        })
        .ok_or("Media duration is unavailable")?;
    if !duration.is_finite() || duration <= 0.0 {
        return Err("Media duration is invalid".into());
    }
    let fps = video
        .and_then(|s| s["avg_frame_rate"].as_str())
        .and_then(parse_rate);
    Ok(Probe {
        duration,
        width: video
            .and_then(|s| s["width"].as_u64())
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        height: video
            .and_then(|s| s["height"].as_u64())
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        fps,
        has_video: video.is_some(),
        has_audio: audio.is_some(),
        video_codec: video
            .and_then(|s| s["codec_name"].as_str())
            .map(str::to_owned),
        audio_codec: audio
            .and_then(|s| s["codec_name"].as_str())
            .map(str::to_owned),
    })
}

/// Returns an encoded PNG thumbnail for the editor timeline.
#[cfg(not(target_os = "android"))]
pub fn thumbnail(path: &Path, seconds: f64, max_width: u32) -> Result<Vec<u8>, String> {
    let path = local_file(path)?;
    let info = probe(&path)?;
    if !info.has_video {
        return Err("This file has no video frames".into());
    }
    if !seconds.is_finite() || seconds < 0.0 {
        return Err("Invalid thumbnail time".into());
    }
    let ffmpeg = tool_path("ffmpeg")?;
    let width = max_width.clamp(80, 1024);
    let time = seconds.min((info.duration - 0.05).max(0.0));
    let output = Command::new(ffmpeg)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-protocol_whitelist",
            "file,pipe,fd",
            "-ss",
        ])
        .arg(format!("{time:.3}"))
        .arg("-i")
        .arg(path)
        .args(["-frames:v", "1", "-vf"])
        .arg(format!("scale={width}:-2"))
        .args(["-f", "image2pipe", "-vcodec", "png", "pipe:1"])
        .output()
        .map_err(|error| format!("Cannot make thumbnail: {error}"))?;
    if !output.status.success() || output.stdout.is_empty() {
        return Err(format!("Cannot make thumbnail: {}", brief(&output.stderr)));
    }
    Ok(output.stdout)
}

#[cfg(target_os = "android")]
pub fn probe(path: &Path) -> Result<Probe, String> {
    let path = local_file(path)?;
    let value = polymath_android_platform::video::probe(&path)?;
    serde_json::from_value(value)
        .map_err(|error| format!("Cannot read Android media details: {error}"))
}

#[cfg(target_os = "android")]
pub fn thumbnail(path: &Path, seconds: f64, max_width: u32) -> Result<Vec<u8>, String> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err("Choose a valid video position".into());
    }
    polymath_android_platform::video::thumbnail(&local_file(path)?, seconds, max_width)
}

fn local_file(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err("Choose a local file".into());
    }
    let canonical = path
        .canonicalize()
        .map_err(|error| format!("Cannot access file: {error}"))?;
    if !canonical.is_file() {
        return Err("Choose a regular local file".into());
    }
    Ok(canonical)
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok())
}

fn parse_rate(rate: &str) -> Option<f64> {
    let (numerator, denominator) = rate.split_once('/')?;
    let numerator: f64 = numerator.parse().ok()?;
    let denominator: f64 = denominator.parse().ok()?;
    let fps = numerator / denominator;
    (fps.is_finite() && fps > 0.0).then_some(fps)
}

fn brief(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim();
    let start = text.len().saturating_sub(600);
    text.get(start..).unwrap_or(text).to_owned()
}

struct ValidatedClip {
    path: PathBuf,
    start: f64,
    duration: f64,
}

struct ValidatedExport {
    clips: Vec<ValidatedClip>,
    audio: Vec<AudioTrack>,
    output: PathBuf,
    total_duration: f64,
    width: u32,
    height: u32,
    fps: u32,
}

fn validate(request: &ExportRequest) -> Result<ValidatedExport, PipelineError> {
    if request.clips.len() > 100 || request.audio.len() > 100 {
        return Err(fail(
            "This cut supports up to 100 video and 100 audio segments",
        ));
    }
    if request.clips.is_empty() && request.audio.is_empty() {
        return Err(fail("Add a video or audio segment before exporting"));
    }
    let extension = if request.clips.is_empty() {
        "m4a"
    } else {
        "mp4"
    };
    if !request.output.is_absolute()
        || !request
            .output
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
    {
        return Err(fail(format!("Choose an absolute .{extension} output path")));
    }
    let parent = request
        .output
        .parent()
        .ok_or_else(|| fail("Choose an output folder"))?;
    let parent = parent
        .canonicalize()
        .map_err(|error| fail(format!("Cannot access output folder: {error}")))?;
    if !parent.is_dir() {
        return Err(fail("Output folder is not a directory"));
    }
    let filename = request
        .output
        .file_name()
        .ok_or_else(|| fail("Choose an output file name"))?;
    let output = parent.join(filename);
    if fs::symlink_metadata(&output).is_ok() {
        return Err(fail("Output file already exists. Choose a new name."));
    }

    let mut clips = Vec::with_capacity(request.clips.len());
    let mut first = None;
    let mut total_duration = 0.0;
    for (index, clip) in request.clips.iter().enumerate() {
        let path = local_file(&clip.path).map_err(fail)?;
        if path == output {
            return Err(fail("Output cannot replace a source clip"));
        }
        if !clip.start.is_finite()
            || !clip.end.is_finite()
            || clip.start < 0.0
            || clip.end - clip.start < 0.1
        {
            return Err(fail(format!("Clip {} has invalid trim points", index + 1)));
        }
        let info = probe(&path).map_err(fail)?;
        if !info.has_video || info.width == 0 || info.height == 0 {
            return Err(fail(format!("Clip {} has no readable video", index + 1)));
        }
        if clip.end > info.duration + 0.05 {
            return Err(fail(format!(
                "Clip {} ends after the source video",
                index + 1
            )));
        }
        first.get_or_insert_with(|| info.clone());
        let duration = clip.end - clip.start;
        total_duration += duration;
        clips.push(ValidatedClip {
            path,
            start: clip.start,
            duration,
        });
    }
    if request.transitions.len() != clips.len().saturating_sub(1) {
        return Err(fail("Transition count does not match the video cut"));
    }
    for (index, transition) in request.transitions.iter().enumerate() {
        if transition.kind != TransitionKind::Cut {
            let maximum = clips[index].duration.min(clips[index + 1].duration) * 0.5;
            if !transition.duration.is_finite()
                || transition.duration < 0.1
                || transition.duration > maximum
                || transition.duration > 2.0
            {
                return Err(fail(format!(
                    "Transition {} is too long for its clips",
                    index + 1
                )));
            }
            total_duration -= transition.duration;
        }
    }
    if request.texts.len() > 32 || (clips.is_empty() && !request.texts.is_empty()) {
        return Err(fail(
            "Text overlays require video and support up to 32 titles",
        ));
    }
    for (index, overlay) in request.texts.iter().enumerate() {
        if overlay.text.trim().is_empty()
            || overlay.text.len() > 500
            || overlay.text.contains('\0')
            || !overlay.start.is_finite()
            || !overlay.end.is_finite()
            || overlay.start < 0.0
            || overlay.end <= overlay.start
            || overlay.end > total_duration + 0.05
            || !(16..=96).contains(&overlay.size)
        {
            return Err(fail(format!(
                "Text overlay {} is outside the video",
                index + 1
            )));
        }
    }
    let mut audio = Vec::with_capacity(request.audio.len());
    for track in &request.audio {
        if track.original && request.mute_original {
            continue;
        }
        let path = local_file(&track.path).map_err(fail)?;
        if path == output {
            return Err(fail("Output cannot replace a source audio file"));
        }
        let info = probe(&path).map_err(fail)?;
        if !info.has_audio {
            return Err(fail("Selected source has no audio"));
        }
        if !track.start.is_finite() || track.start < 0.0 {
            return Err(fail("Audio start is outside the timeline"));
        }
        if !track.source_start.is_finite()
            || !track.source_end.is_finite()
            || track.source_start < 0.0
            || track.source_end - track.source_start < 0.1
            || track.source_end > info.duration + 0.05
        {
            return Err(fail("Audio trim points are outside the source"));
        }
        if !track.gain.is_finite() || !(0.0..=2.0).contains(&track.gain) {
            return Err(fail("Audio level must be between 0% and 200%"));
        }
        if request.clips.is_empty() {
            total_duration =
                total_duration.max(track.start + track.source_end - track.source_start);
        } else if track.start >= total_duration {
            continue;
        }
        audio.push(AudioTrack {
            path,
            ..track.clone()
        });
    }
    if total_duration > 24.0 * 60.0 * 60.0 {
        return Err(fail("Export is limited to 24 hours"));
    }
    if request.clips.is_empty() && audio.is_empty() {
        return Err(fail("No audible segments remain to export"));
    }

    let (width, height, fps) = if let Some(first) = first {
        let (width, height) = output_size(first.width, first.height, request.quality.max_edge());
        let fps = if request.quality == Quality::Original || request.quality == Quality::High {
            first.fps.unwrap_or(30.0).round().clamp(24.0, 60.0) as u32
        } else if request.quality == Quality::Preview {
            24
        } else {
            30
        };
        (width, height, fps)
    } else {
        (0, 0, 0)
    };
    Ok(ValidatedExport {
        clips,
        audio,
        output,
        total_duration,
        width,
        height,
        fps,
    })
}

fn output_size(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let largest = width.max(height).max(1);
    let scale = f64::from(max_edge) / f64::from(largest);
    let scale = scale.min(1.0);
    let even = |value: u32| (value.max(2) / 2) * 2;
    (
        even((f64::from(width) * scale).round() as u32),
        even((f64::from(height) * scale).round() as u32),
    )
}

struct WorkDir(PathBuf);

impl WorkDir {
    fn create(output: &Path) -> Result<Self, PipelineError> {
        let parent = output
            .parent()
            .ok_or_else(|| fail("Output folder is unavailable"))?;
        for _ in 0..16 {
            let id = WORK_ID.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".polymath-video-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(fail(format!("Cannot prepare export folder: {error}"))),
            }
        }
        Err(fail("Could not create an export workspace"))
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Android currently exports the edit operations that its phone controls expose.
/// Reject unsupported imported/automated effects explicitly; never silently omit them.
#[cfg(any(target_os = "android", test))]
pub(crate) fn validate_android_edits(request: &ExportRequest) -> Result<(), String> {
    if request.clips.is_empty() {
        return Err("Add a video clip to export on this device".into());
    }
    if request.clips.len() > 64 {
        return Err("A device video cut supports up to 64 clips.".into());
    }
    if request
        .transitions
        .iter()
        .any(|t| t.kind != TransitionKind::Cut)
        || !request.texts.is_empty()
        || request.audio.iter().any(|track| {
            !track.original || !track.gain.is_finite() || (track.gain - 1.0).abs() > f32::EPSILON
        })
    {
        return Err("This device exports trimmed clips, cuts and original audio. Remove titles, transitions or additional audio tracks before exporting.".into());
    }
    let mut matched = std::collections::HashSet::new();
    for track in &request.audio {
        let mut position = 0.0;
        let index = request.clips.iter().position(|clip| {
            let matches = clip.path == track.path
                && (track.start - position).abs() < 0.001
                && (track.source_start - clip.start).abs() < 0.001
                && (track.source_end - clip.end).abs() < 0.001;
            position += clip.end - clip.start;
            matches
        });
        if !index.is_some_and(|index| matched.insert(index)) {
            return Err(
                "Keep original audio aligned with its clip when exporting on this device.".into(),
            );
        }
    }
    Ok(())
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn android_clip_arguments(request: &ExportRequest) -> Result<Value, String> {
    validate_android_edits(request)?;
    let mut position = 0.0;
    let clips: Vec<_> = request.clips.iter().map(|clip| {
        let audio = !request.mute_original && request.audio.iter().any(|track| {
            track.path == clip.path && (track.start - position).abs() < 0.001
        });
        position += clip.end - clip.start;
        serde_json::json!({"path": clip.path, "start": clip.start, "end": clip.end, "audio": audio})
    }).collect();
    Ok(Value::Array(clips))
}

#[cfg(target_os = "android")]
fn export(
    request: &ExportRequest,
    updates: &mpsc::Sender<ExportStatus>,
    cancel: &AtomicBool,
) -> Result<(), PipelineError> {
    check_cancel(cancel)?;
    validate_android_edits(request).map_err(fail)?;
    let validated = validate(request)?;
    let work = WorkDir::create(&validated.output)?;
    let clips = android_clip_arguments(request).map_err(fail)?;
    polymath_android_platform::video::begin_export(serde_json::json!({
        "clips": clips, "mute": request.mute_original,
        "width": validated.width, "height": validated.height, "workDir": work.0,
    }))
    .map_err(fail)?;
    let status_file = work.0.join("status.json");
    let started = std::time::Instant::now();
    let mut cancellation = None;
    loop {
        let status_stale = fs::metadata(&status_file)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .unwrap_or_else(|| started.elapsed())
            > Duration::from_secs(60);
        if cancellation.is_none()
            && (cancel.load(Ordering::Relaxed)
                || status_stale
                || started.elapsed() > Duration::from_secs(7200))
        {
            fs::write(work.0.join("cancel"), []).map_err(fail)?;
            cancellation = Some(std::time::Instant::now());
        }
        let status = fs::metadata(&status_file)
            .ok()
            .filter(|m| m.len() <= 4096)
            .and_then(|_| fs::read(&status_file).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        if let Some(status) = status {
            match status["state"].as_str() {
                Some("done") => {
                    check_cancel(cancel)?;
                    let rendered = work.0.join("render.mp4");
                    if !fs::metadata(&rendered)
                        .is_ok_and(|m| m.len() > 0 && m.len() <= 512 * 1024 * 1024)
                    {
                        return Err(fail("Android returned an empty or oversized video"));
                    }
                    let _ = updates.send(ExportStatus::new(ExportPhase::Publishing, 0.99));
                    publish(&rendered, &validated.output)?;
                    return Ok(());
                }
                Some("error" | "cancelled") => {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(PipelineError::Cancelled);
                    }
                    return Err(fail(
                        status["error"]
                            .as_str()
                            .unwrap_or("Android video export stopped"),
                    ));
                }
                _ => {
                    let fraction = status["progress"].as_f64().unwrap_or(0.0) as f32;
                    let _ = updates.send(ExportStatus::new(
                        ExportPhase::Encoding {
                            clip_index: 0,
                            clip_count: 1,
                        },
                        fraction,
                    ));
                }
            }
        }
        if cancellation.is_some_and(|time| time.elapsed() > Duration::from_secs(10)) {
            // Do not remove a workspace while a stalled native encoder may still own it.
            // It contains only this task's partial output and cancellation marker.
            std::mem::forget(work);
            return Err(fail(
                "Android did not finish cancelling the export. Reopen Polymath before retrying.",
            ));
        }
        thread::sleep(Duration::from_millis(160));
    }
}

#[cfg(not(target_os = "android"))]
fn export(
    request: &ExportRequest,
    updates: &mpsc::Sender<ExportStatus>,
    cancel: &AtomicBool,
) -> Result<(), PipelineError> {
    check_cancel(cancel)?;
    let _ = updates.send(ExportStatus::new(ExportPhase::Validating, 0.0));
    let validated = validate(request)?;
    let ffmpeg = tool_path("ffmpeg").map_err(fail)?;
    let work = WorkDir::create(&validated.output)?;
    let count = validated.clips.len();

    if count == 0 {
        let finished = render_audio(&ffmpeg, &work, &validated, None, updates, cancel)?;
        check_cancel(cancel)?;
        let _ = updates.send(ExportStatus::new(ExportPhase::Publishing, 0.99));
        publish(&finished, &validated.output)?;
        return Ok(());
    }

    for (index, clip) in validated.clips.iter().enumerate() {
        check_cancel(cancel)?;
        let segment = work.0.join(format!("segment-{index:04}.mp4"));
        let phase = ExportPhase::Encoding {
            clip_index: index,
            clip_count: count,
        };
        let base = 0.02 + 0.80 * index as f32 / count as f32;
        let span = 0.80 / count as f32;
        let mut cmd = Command::new(&ffmpeg);
        cmd.args([
            "-nostdin",
            "-v",
            "error",
            "-stats_period",
            "0.2",
            "-protocol_whitelist",
            "file,pipe,fd",
            "-ss",
        ])
        .arg(format!("{:.6}", clip.start))
        .arg("-i")
        .arg(&clip.path);
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "anullsrc=channel_layout=stereo:sample_rate=48000",
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
        ]);
        cmd.arg("-vf").arg(format!(
            "scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={},format=yuv420p",
            validated.width, validated.height, validated.width, validated.height, validated.fps
        ));
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            if request.quality == Quality::Preview {
                "ultrafast"
            } else {
                "veryfast"
            },
            "-crf",
        ])
        .arg(request.quality.crf().to_string())
        .args([
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-ac", "2", "-af", "apad", "-t",
        ])
        .arg(format!("{:.6}", clip.duration))
        .args(["-movflags", "+faststart", "-progress", "pipe:1", "-n"])
        .arg(segment);
        run_ffmpeg(
            &mut cmd,
            &work.0,
            updates,
            cancel,
            phase,
            base,
            span,
            clip.duration,
        )?;
    }

    check_cancel(cancel)?;
    let _ = updates.send(ExportStatus::new(ExportPhase::Joining, 0.83));
    let joined = if request
        .transitions
        .iter()
        .any(|transition| transition.kind != TransitionKind::Cut)
        || !request.texts.is_empty()
    {
        render_effects(&ffmpeg, &work, request, &validated, updates, cancel)?
    } else if count == 1 {
        work.0.join("segment-0000.mp4")
    } else {
        let manifest = work.0.join("concat.ffconcat");
        let mut file = File::create(&manifest)
            .map_err(|error| fail(format!("Cannot create clip list: {error}")))?;
        writeln!(file, "ffconcat version 1.0").map_err(|error| fail(error))?;
        for index in 0..count {
            writeln!(file, "file 'segment-{index:04}.mp4'").map_err(|error| fail(error))?;
        }
        let joined = work.0.join("joined.mp4");
        let mut cmd = Command::new(&ffmpeg);
        cmd.current_dir(&work.0)
            .args([
                "-nostdin",
                "-v",
                "error",
                "-protocol_whitelist",
                "file,pipe,fd",
                "-f",
                "concat",
                "-safe",
                "1",
                "-i",
            ])
            .arg(&manifest)
            .args([
                "-c",
                "copy",
                "-movflags",
                "+faststart",
                "-progress",
                "pipe:1",
                "-n",
            ])
            .arg(&joined);
        run_ffmpeg(
            &mut cmd,
            &work.0,
            updates,
            cancel,
            ExportPhase::Joining,
            0.83,
            0.07,
            validated.total_duration,
        )?;
        joined
    };

    let finished = if validated.audio.is_empty() {
        joined
    } else {
        render_audio(&ffmpeg, &work, &validated, Some(&joined), updates, cancel)?
    };

    check_cancel(cancel)?;
    let _ = updates.send(ExportStatus::new(ExportPhase::Publishing, 0.99));
    publish(&finished, &validated.output)?;
    Ok(())
}

fn render_effects(
    ffmpeg: &Path,
    work: &WorkDir,
    request: &ExportRequest,
    validated: &ValidatedExport,
    updates: &mpsc::Sender<ExportStatus>,
    cancel: &AtomicBool,
) -> Result<PathBuf, PipelineError> {
    let mut cmd = Command::new(ffmpeg);
    cmd.current_dir(&work.0)
        .args(["-nostdin", "-v", "error", "-stats_period", "0.2"]);
    for index in 0..validated.clips.len() {
        cmd.args(["-i", &format!("segment-{index:04}.mp4")]);
    }
    let mut filters = Vec::new();
    for index in 0..validated.clips.len() {
        filters.push(format!(
            "[{index}:v]settb=AVTB,setpts=PTS-STARTPTS[v{index}]"
        ));
    }
    let mut current = "v0".to_owned();
    let mut elapsed = validated.clips[0].duration;
    for (index, transition) in request.transitions.iter().enumerate() {
        let next = format!("v{}", index + 1);
        let output = format!("joined{index}");
        if transition.kind == TransitionKind::Cut {
            filters.push(format!("[{current}][{next}]concat=n=2:v=1:a=0[{output}]"));
            elapsed += validated.clips[index + 1].duration;
        } else {
            let offset = (elapsed - transition.duration).max(0.0);
            filters.push(format!(
                "[{current}][{next}]xfade=transition={}:duration={:.6}:offset={offset:.6}[{output}]",
                transition.kind.ffmpeg_name(), transition.duration,
            ));
            elapsed += validated.clips[index + 1].duration - transition.duration;
        }
        current = output;
    }
    for (index, overlay) in request.texts.iter().enumerate() {
        let filename = format!("overlay-{index}.txt");
        fs::write(work.0.join(&filename), &overlay.text)
            .map_err(|error| fail(format!("Cannot prepare title text: {error}")))?;
        let output = format!("title{index}");
        filters.push(format!(
            "[{current}]drawtext=textfile={filename}:expansion=none:fontsize={}:fontcolor=white:box=1:boxcolor=black@0.58:boxborderw=12:x=(w-text_w)/2:y={}:enable='between(t,{:.6},{:.6})'[{output}]",
            overlay.size, overlay.placement.ffmpeg_y(), overlay.start, overlay.end,
        ));
        current = output;
    }
    let output = work.0.join("effects.mp4");
    cmd.arg("-filter_complex")
        .arg(filters.join(";"))
        .args([
            "-map",
            &format!("[{current}]"),
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            if request.quality == Quality::Preview {
                "ultrafast"
            } else {
                "veryfast"
            },
            "-crf",
        ])
        .arg(request.quality.crf().to_string())
        .args([
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-n",
        ])
        .arg(&output);
    run_ffmpeg(
        &mut cmd,
        &work.0,
        updates,
        cancel,
        ExportPhase::Joining,
        0.83,
        0.07,
        validated.total_duration,
    )?;
    Ok(output)
}

fn publish(finished: &Path, output: &Path) -> Result<(), PipelineError> {
    // Both paths are on the destination filesystem. Android's app policy forbids
    // hard links; a no-replace rename still publishes the complete file atomically
    // and refuses an existing destination, including a symlink. Never fall back
    // to a check-then-rename or a visible partial copy.
    #[cfg(target_os = "android")]
    let result = rustix::fs::renameat_with(
        rustix::fs::CWD,
        finished,
        rustix::fs::CWD,
        output,
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .map_err(std::io::Error::from);
    #[cfg(not(target_os = "android"))]
    let result = fs::hard_link(finished, output);
    result.map_err(|error| {
        if fs::symlink_metadata(output).is_ok() {
            fail("Output file already exists. Choose a new name.")
        } else {
            fail(format!("Cannot save export: {error}"))
        }
    })?;
    Ok(())
}

fn audio_filter(tracks: &[AudioTrack], first_input: usize, total: f64) -> String {
    let mut parts = Vec::with_capacity(tracks.len() + 1);
    for (index, track) in tracks.iter().enumerate() {
        let delay_ms = (track.start * 1_000.0).round() as u64;
        parts.push(format!(
            "[{}:a:0]atrim=start={:.6}:end={:.6},asetpts=PTS-STARTPTS,volume={:.3},adelay={delay_ms}:all=1[a{index}]",
            first_input + index,
            track.source_start,
            track.source_end,
            track.gain,
        ));
    }
    let inputs = (0..tracks.len())
        .map(|index| format!("[a{index}]"))
        .collect::<String>();
    if tracks.len() == 1 {
        parts.push(format!("{inputs}apad,atrim=duration={total:.6},aresample=48000,asettb=1/48000,asetpts=N/SR/TB[a]"));
    } else {
        parts.push(format!(
            "{inputs}amix=inputs={}:duration=longest:dropout_transition=0,apad,atrim=duration={total:.6},aresample=48000,asettb=1/48000,asetpts=N/SR/TB[a]",
            tracks.len()
        ));
    }
    parts.join(";")
}

fn render_audio(
    ffmpeg: &Path,
    work: &WorkDir,
    validated: &ValidatedExport,
    joined: Option<&Path>,
    updates: &mpsc::Sender<ExportStatus>,
    cancel: &AtomicBool,
) -> Result<PathBuf, PipelineError> {
    check_cancel(cancel)?;
    let audio_only = joined.is_none();
    let output = work
        .0
        .join(if audio_only { "audio.m4a" } else { "mixed.mp4" });
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-nostdin", "-v", "error", "-stats_period", "0.2"]);
    if let Some(video) = joined {
        cmd.args(["-protocol_whitelist", "file,pipe,fd", "-i"])
            .arg(video);
    }
    for track in &validated.audio {
        cmd.args(["-protocol_whitelist", "file,pipe,fd", "-i"])
            .arg(&track.path);
    }
    cmd.arg("-filter_complex").arg(audio_filter(
        &validated.audio,
        usize::from(joined.is_some()),
        validated.total_duration,
    ));
    if !audio_only {
        cmd.args(["-map", "0:v:0", "-c:v", "copy"]);
    }
    cmd.args(["-map", "[a]", "-c:a", "aac", "-b:a", "192k", "-t"])
        .arg(format!("{:.6}", validated.total_duration))
        .args(["-movflags", "+faststart", "-progress", "pipe:1", "-n"])
        .arg(&output);
    run_ffmpeg(
        &mut cmd,
        &work.0,
        updates,
        cancel,
        ExportPhase::AddingAudio,
        if audio_only { 0.05 } else { 0.90 },
        if audio_only { 0.93 } else { 0.08 },
        validated.total_duration,
    )?;
    Ok(output)
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), PipelineError> {
    if cancel.load(Ordering::Relaxed) {
        Err(PipelineError::Cancelled)
    } else {
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn run_ffmpeg(
    cmd: &mut Command,
    work: &Path,
    updates: &mpsc::Sender<ExportStatus>,
    cancel: &AtomicBool,
    phase: ExportPhase,
    base: f32,
    span: f32,
    duration: f64,
) -> Result<(), PipelineError> {
    let log_path = work.join("ffmpeg.log");
    let log = File::create(&log_path)
        .map_err(|error| fail(format!("Cannot write export log: {error}")))?;
    let _ = updates.send(ExportStatus::new(phase.clone(), base));
    let mut child: Child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::from(log))
        .spawn()
        .map_err(|error| fail(format!("Could not start FFmpeg: {error}")))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| fail("FFmpeg progress is unavailable"))?;
    let progress_tx = updates.clone();
    let progress_phase = phase.clone();
    let progress_reader = thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(seconds) = parse_progress(&line) {
                let fraction = base + span * (seconds / duration).clamp(0.0, 1.0) as f32;
                let _ = progress_tx.send(ExportStatus::new(progress_phase.clone(), fraction));
            }
        }
    });
    let result = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            break Err(PipelineError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break Ok(()),
            Ok(Some(_)) => {
                let mut bytes = Vec::new();
                if let Ok(mut file) = File::open(&log_path) {
                    let _ = file.read_to_end(&mut bytes);
                }
                let detail = brief(&bytes);
                break Err(fail(if detail.is_empty() {
                    "FFmpeg could not process this file".into()
                } else {
                    format!("FFmpeg could not process this file: {detail}")
                }));
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(error) => break Err(fail(format!("Could not monitor FFmpeg: {error}"))),
        }
    };
    let _ = progress_reader.join();
    if result.is_ok() {
        let _ = updates.send(ExportStatus::new(phase, base + span));
    }
    result
}

fn parse_progress(line: &str) -> Option<f64> {
    if let Some(value) = line
        .strip_prefix("out_time_us=")
        .or_else(|| line.strip_prefix("out_time_ms="))
    {
        return value.parse::<f64>().ok().map(|v| v / 1_000_000.0);
    }
    let value = line.strip_prefix("out_time=")?;
    let mut pieces = value.split(':');
    let hours: f64 = pieces.next()?.parse().ok()?;
    let minutes: f64 = pieces.next()?.parse().ok()?;
    let seconds: f64 = pieces.next()?.parse().ok()?;
    (pieces.next().is_none()).then_some(hours * 3600.0 + minutes * 60.0 + seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_export_preserves_cuts_and_rejects_unsupported_effects() {
        let mut request = ExportRequest {
            clips: vec![Clip {
                path: PathBuf::from("/private/clip.mp4"),
                start: 1.0,
                end: 4.0,
            }],
            audio: vec![],
            transitions: vec![],
            texts: vec![],
            mute_original: false,
            output: PathBuf::from("/private/export.mp4"),
            quality: Quality::Balanced,
        };
        assert!(validate_android_edits(&request).is_ok());
        request.mute_original = true;
        assert!(validate_android_edits(&request).is_ok());
        request.transitions.push(TransitionSpec {
            kind: TransitionKind::Dissolve,
            duration: 0.5,
        });
        assert!(validate_android_edits(&request).is_err());
        request.transitions.clear();
        request.texts.push(TextOverlay {
            text: "Title".into(),
            start: 0.0,
            end: 1.0,
            placement: TextPlacement::Center,
            size: 24,
        });
        assert!(validate_android_edits(&request).is_err());
        request.texts.clear();
        request.audio.push(AudioTrack {
            path: PathBuf::from("/private/music.m4a"),
            start: 0.0,
            source_start: 0.0,
            source_end: 3.0,
            gain: 1.0,
            original: false,
        });
        assert!(validate_android_edits(&request).is_err());
    }

    #[test]
    fn android_cut_arguments_preserve_trim_order_and_removed_original_audio() {
        let first = PathBuf::from("/private/first.mp4");
        let second = PathBuf::from("/private/second.mp4");
        let mut request = ExportRequest {
            clips: vec![
                Clip {
                    path: second.clone(),
                    start: 2.0,
                    end: 5.0,
                },
                Clip {
                    path: first.clone(),
                    start: 1.0,
                    end: 3.0,
                },
            ],
            audio: vec![AudioTrack {
                path: first,
                start: 3.0,
                source_start: 1.0,
                source_end: 3.0,
                gain: 1.0,
                original: true,
            }],
            transitions: vec![TransitionSpec::default()],
            texts: vec![],
            output: PathBuf::from("/private/cut.mp4"),
            quality: Quality::Balanced,
            mute_original: false,
        };
        let clips = android_clip_arguments(&request).unwrap();
        assert_eq!(clips[0]["path"], serde_json::json!(second));
        assert_eq!(clips[0]["start"], 2.0);
        assert_eq!(clips[0]["end"], 5.0);
        assert_eq!(clips[0]["audio"], false);
        assert_eq!(clips[1]["audio"], true);
        request.mute_original = true;
        assert_eq!(android_clip_arguments(&request).unwrap()[1]["audio"], false);
        request.audio[0].start = 0.0;
        assert!(android_clip_arguments(&request).is_err());
        request.audio[0].start = 3.0;
        request.audio[0].gain = 0.5;
        assert!(android_clip_arguments(&request).is_err());
        request.audio[0].gain = f32::NAN;
        assert!(android_clip_arguments(&request).is_err());
    }

    #[test]
    fn dimensions_are_even_and_do_not_upscale() {
        assert_eq!(output_size(1920, 1080, 1280), (1280, 720));
        assert_eq!(output_size(319, 201, 3840), (318, 200));
        assert_eq!(output_size(1080, 1920, 854), (480, 854));
    }

    #[test]
    fn progress_lines_use_seconds() {
        assert_eq!(parse_progress("out_time_us=1500000"), Some(1.5));
        assert_eq!(parse_progress("out_time=00:01:02.500000"), Some(62.5));
        assert_eq!(parse_progress("progress=continue"), None);
    }

    #[test]
    fn terminal_statuses_are_clear() {
        assert!(ExportPhase::Done.is_terminal());
        assert!(ExportPhase::Failed.is_terminal());
        assert!(ExportPhase::Cancelled.is_terminal());
        assert!(!ExportPhase::Joining.is_terminal());
    }

    #[test]
    fn separated_audio_uses_its_trim_and_timeline_start() {
        let audio = AudioTrack {
            path: PathBuf::from("/tmp/music.mp3"),
            start: 1.5,
            source_start: 0.25,
            source_end: 1.25,
            gain: 0.75,
            original: false,
        };
        assert_eq!(
            audio_filter(&[audio], 1, 3.0),
            "[1:a:0]atrim=start=0.250000:end=1.250000,asetpts=PTS-STARTPTS,volume=0.750,adelay=1500:all=1[a0];[a0]apad,atrim=duration=3.000000,aresample=48000,asettb=1/48000,asetpts=N/SR/TB[a]"
        );
    }
}
