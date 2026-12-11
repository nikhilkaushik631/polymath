//! Focused local Media tools, independent of the Video editor session.
//! Sources are read-only. All outputs stage beside the destination and publish
//! by no-clobber hard link only after validation and a final cancellation check.
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

#[path = "media_tools_core/process.rs"]
mod process;

pub const MAX_INPUT_BYTES: u64 = 8 * 1024 * 1024 * 1024;
pub const MAX_OUTPUT_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MAX_DURATION: f64 = 6.0 * 60.0 * 60.0;
pub const MAX_SOURCES: usize = 32;
const MAX_TOTAL_INPUT: u64 = 16 * 1024 * 1024 * 1024;
const PROBE_TIMEOUT: Duration = Duration::from_secs(30);
const RENDER_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const FORMATS: &str =
    "aac,ac3,aiff,amr,ape,asf,au,avi,caf,eac3,flac,matroska,webm,mov,mp3,mpeg,mpegts,ogg,wav";
static WORK_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioFormat {
    Wav,
    M4a,
}
impl AudioFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::M4a => "m4a",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioChannels {
    Mono,
    Stereo,
}
impl AudioChannels {
    fn count(self) -> u32 {
        match self {
            Self::Mono => 1,
            Self::Stereo => 2,
        }
    }
    fn layout(self) -> &'static str {
        match self {
            Self::Mono => "mono",
            Self::Stereo => "stereo",
        }
    }
}

#[derive(Clone, Debug)]
pub enum Operation {
    VideoTrim {
        start: f64,
        end: f64,
    },
    MuteVideo,
    ExtractAudio {
        stream_index: Option<u32>,
        format: AudioFormat,
    },
    AudioTrim {
        start: f64,
        end: f64,
        stream_index: Option<u32>,
        format: AudioFormat,
    },
    AudioJoin {
        format: AudioFormat,
    },
    AudioVolume {
        gain: f64,
        stream_index: Option<u32>,
        format: AudioFormat,
    },
    Inspect,
}

#[derive(Clone, Debug)]
pub struct Request {
    pub operation: Operation,
    pub sources: Vec<PathBuf>,
    pub output: PathBuf,
    /// Optional source interval for extraction/volume; AudioTrim has its own range.
    pub audio_start: Option<f64>,
    pub audio_end: Option<f64>,
    pub fade_in: f64,
    pub fade_out: f64,
    pub join_gap: f64,
    pub join_crossfade: f64,
    pub audio_gain: f64,
    pub channels: AudioChannels,
}
impl Request {
    pub fn new(operation: Operation, sources: Vec<PathBuf>, output: PathBuf) -> Self {
        Self {
            operation,
            sources,
            output,
            audio_start: None,
            audio_end: None,
            fade_in: 0.0,
            fade_out: 0.0,
            join_gap: 0.0,
            join_crossfade: 0.0,
            audio_gain: 1.0,
            channels: AudioChannels::Stereo,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct MediaStream {
    pub index: u32,
    pub kind: String,
    pub codec: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub display_width: Option<u32>,
    pub display_height: Option<u32>,
    pub rotation: Option<f64>,
    pub fps: Option<f64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub channel_layout: Option<String>,
    pub bit_rate: Option<u64>,
    pub duration: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MediaInfo {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub duration: f64,
    pub container: String,
    pub bit_rate: Option<u64>,
    pub streams: Vec<MediaStream>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub output: PathBuf,
    /// Exported-media information, or source information for Inspect JSON.
    pub info: MediaInfo,
    pub source_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Waveform {
    pub duration: f64,
    /// Linear float-PCM peak amplitude, 0–1, across at most 512 time buckets.
    /// Signed 16-bit input converts with divisor 32768, not integer astats' 32767.
    pub peaks: Vec<f32>,
}

/// Measure peaks over every decoded sample without retaining a PCM waveform.
/// Fixed 1024-sample frames keep FFmpeg's individual allocations bounded; astats
/// accumulates consecutive frames and reports only the end of each time bucket.
pub fn waveform(
    path: &Path,
    stream_index: Option<u32>,
    cancel: &AtomicBool,
) -> Result<Waveform, String> {
    let info = probe(path, cancel)?;
    let stream = selected_audio(&info, stream_index)?;
    let duration = stream_duration(&info, stream);
    if duration > MAX_DURATION {
        return Err("Waveform inspection is limited to 6 hours.".into());
    }
    let rate = info
        .streams
        .iter()
        .find(|s| s.index == stream)
        .and_then(|s| s.sample_rate)
        .filter(|r| (8000..=192000).contains(r))
        .ok_or("Waveform requires an 8000–192000 Hz audio stream.")?;
    let samples = (duration * f64::from(rate)).ceil() as u64;
    let quantum = samples.div_ceil(512).clamp(1, 1024);
    let frames = samples.div_ceil(quantum);
    let per_bin = frames.div_ceil(512).max(1);
    let bucket_samples = per_bin * quantum;
    let bin_count = samples.div_ceil(bucket_samples);
    let padded_samples = bucket_samples * bin_count;
    let filter = format!(
        "[0:{stream}]asetpts=PTS-STARTPTS,atrim=end={duration:.9},apad=whole_len={padded_samples},asetnsamples=n={quantum}:p=1,aformat=sample_fmts=fltp,astats=metadata=1:reset={per_bin}:measure_perchannel=none:measure_overall=Peak_level,aselect='eq(mod(n+1,{per_bin}),0)',ametadata=mode=print:key=lavfi.astats.Overall.Peak_level:file=-[wave]"
    );
    let mut cmd = command("ffmpeg")?;
    cmd.args(["-nostdin", "-threads", "1", "-filter_complex_threads", "1"]);
    input(&mut cmd, &info.path);
    cmd.arg("-filter_complex")
        .arg(filter)
        .args(["-map", "[wave]", "-vn", "-sn", "-dn", "-f", "null", "-"]);
    let bytes = process::run(&mut cmd, cancel, Duration::from_secs(90), None)?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| "Waveform metadata is not readable text.")?;
    let mut peaks = Vec::new();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("lavfi.astats.Overall.Peak_level=") {
            if peaks.len() == 512 {
                return Err("Waveform exceeded its 512-bin limit.".into());
            }
            let db = value
                .parse::<f64>()
                .map_err(|_| "Waveform peak is invalid.")?;
            let peak = if db == f64::NEG_INFINITY {
                0.0
            } else if db.is_finite() {
                10.0_f64.powf(db / 20.0).clamp(0.0, 1.0) as f32
            } else {
                return Err("Waveform peak is nonfinite.".into());
            };
            peaks.push(peak);
        }
    }
    cancelled(cancel)?;
    if peaks.is_empty() {
        return Err("The local media worker returned no waveform peaks.".into());
    }
    // The padded last bucket can extend past the source. Report actual source
    // duration; normalized bucket positions are a compact selection aid.
    Ok(Waveform { duration, peaks })
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("Media operation cancelled.".into())
    } else {
        Ok(())
    }
}

fn local_source(path: &Path) -> Result<(PathBuf, u64), String> {
    if !path.is_absolute() {
        return Err("Choose an absolute local media path.".into());
    }
    let path = fs::canonicalize(path).map_err(|e| format!("Cannot access media: {e}"))?;
    let metadata = fs::metadata(&path).map_err(|e| format!("Cannot inspect media file: {e}"))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_INPUT_BYTES {
        return Err("Choose a regular media file between 1 byte and 8 GiB.".into());
    }
    Ok((path, metadata.len()))
}

fn tool(name: &str) -> Result<PathBuf, String> {
    crate::external_tools::find(name)
        .ok_or_else(|| format!("{name} is unavailable. Install FFmpeg locally to use Media tools."))
}

fn command(name: &str) -> Result<Command, String> {
    let mut command = crate::external_tools::command(tool(name)?);
    command.args(["-v", "error", "-max_alloc", "134217728"]);
    if name == "ffmpeg" {
        command.args(["-filter_threads", "1", "-filter_complex_threads", "1"]);
    }
    Ok(command)
}

fn input(command: &mut Command, path: &Path) {
    command
        .args([
            "-threads",
            "1",
            "-protocol_whitelist",
            "file,pipe",
            "-format_whitelist",
            FORMATS,
            "-i",
        ])
        .arg(path);
}

fn number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|v| v.is_finite())
}
fn unsigned(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}
fn text(value: &Value) -> Option<String> {
    value.as_str().map(|s| s.chars().take(128).collect())
}

fn parse_info(path: PathBuf, size_bytes: u64, bytes: &[u8]) -> Result<MediaInfo, String> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("Cannot read media information: {e}"))?;
    let rows = value["streams"]
        .as_array()
        .ok_or("Media contains no readable streams.")?;
    if rows.is_empty() || rows.len() > 64 {
        return Err("Media must contain between 1 and 64 streams.".into());
    }
    let mut streams = Vec::with_capacity(rows.len());
    for row in rows {
        let index = unsigned(&row["index"])
            .and_then(|v| u32::try_from(v).ok())
            .ok_or("Media stream index is invalid.")?;
        let width = unsigned(&row["width"]).and_then(|v| u32::try_from(v).ok());
        let height = unsigned(&row["height"]).and_then(|v| u32::try_from(v).ok());
        if width.is_some_and(|v| v > 8192)
            || height.is_some_and(|v| v > 8192)
            || width
                .zip(height)
                .is_some_and(|(w, h)| u64::from(w) * u64::from(h) > 33_554_432)
        {
            return Err("Video is limited to 8192 pixels per edge and 32 megapixels.".into());
        }
        let rotation = row["side_data_list"]
            .as_array()
            .and_then(|items| items.iter().find_map(|v| number(&v["rotation"])))
            .or_else(|| number(&row["tags"]["rotate"]));
        let swapped = rotation.is_some_and(|r| (r.abs().rem_euclid(180.0) - 90.0).abs() < 0.01);
        let fps = row["avg_frame_rate"].as_str().and_then(|rate| {
            let (n, d) = rate.split_once('/')?;
            let n: f64 = n.parse().ok()?;
            let d: f64 = d.parse().ok()?;
            let rate = n / d;
            (rate.is_finite() && rate > 0.0 && rate <= 1000.0).then_some(rate)
        });
        streams.push(MediaStream {
            index,
            kind: text(&row["codec_type"]).unwrap_or_else(|| "unknown".into()),
            codec: text(&row["codec_name"]).unwrap_or_else(|| "unknown".into()),
            width,
            height,
            display_width: if swapped { height } else { width },
            display_height: if swapped { width } else { height },
            rotation,
            fps,
            sample_rate: unsigned(&row["sample_rate"]).and_then(|v| u32::try_from(v).ok()),
            channels: unsigned(&row["channels"]).and_then(|v| u32::try_from(v).ok()),
            channel_layout: text(&row["channel_layout"]),
            bit_rate: unsigned(&row["bit_rate"]),
            duration: number(&row["duration"]).filter(|v| *v > 0.0),
        });
    }
    let duration = number(&value["format"]["duration"])
        .filter(|v| *v > 0.0)
        .or_else(|| streams.iter().filter_map(|s| s.duration).reduce(f64::max))
        .ok_or("Media duration is unavailable or invalid.")?;
    Ok(MediaInfo {
        path,
        size_bytes,
        duration,
        container: text(&value["format"]["format_name"]).unwrap_or_else(|| "unknown".into()),
        bit_rate: unsigned(&value["format"]["bit_rate"]),
        streams,
    })
}

pub fn probe(path: &Path, cancel: &AtomicBool) -> Result<MediaInfo, String> {
    cancelled(cancel)?;
    let (path, size) = local_source(path)?;
    let mut command = command("ffprobe")?;
    command.args(["-show_entries", "format=format_name,duration,bit_rate:stream=index,codec_type,codec_name,width,height,avg_frame_rate,duration,sample_rate,channels,channel_layout,bit_rate:stream_tags=rotate:stream_side_data=rotation", "-of", "json"]);
    input(&mut command, &path);
    let bytes = process::run(&mut command, cancel, PROBE_TIMEOUT, None)?;
    parse_info(path, size, &bytes)
}

pub fn thumbnail(path: &Path, seconds: f64, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err("Choose a nonnegative frame time.".into());
    }
    let info = probe(path, cancel)?;
    let video = info
        .streams
        .iter()
        .find(|s| s.kind == "video")
        .ok_or("Choose a file containing video.")?;
    if seconds >= stream_duration(&info, video.index) {
        return Err("Choose a frame time inside a file containing video.".into());
    }
    let mut command = command("ffmpeg")?;
    command
        .args(["-nostdin", "-threads", "1", "-ss"])
        .arg(format!("{seconds:.6}"));
    input(&mut command, &info.path);
    command.args([
        "-map",
        "0:v:0",
        "-an",
        "-sn",
        "-dn",
        "-frames:v",
        "1",
        "-vf",
        "scale=w='min(640,iw)':h='min(640,ih)':force_original_aspect_ratio=decrease",
        "-threads",
        "1",
        "-f",
        "image2pipe",
        "-c:v",
        "png",
        "pipe:1",
    ]);
    let bytes = process::run(&mut command, cancel, PROBE_TIMEOUT, None)?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Media worker returned no PNG frame.".into());
    }
    Ok(bytes)
}

fn audio_format(operation: &Operation) -> Option<AudioFormat> {
    match operation {
        Operation::ExtractAudio { format, .. }
        | Operation::AudioTrim { format, .. }
        | Operation::AudioJoin { format }
        | Operation::AudioVolume { format, .. } => Some(*format),
        _ => None,
    }
}

fn validate_request(request: &Request) -> Result<(), String> {
    let join = matches!(request.operation, Operation::AudioJoin { .. });
    if request.sources.is_empty()
        || request.sources.len() > MAX_SOURCES
        || (!join && request.sources.len() != 1)
    {
        return Err("Choose one source, or 1–32 ordered files for Audio Joiner.".into());
    }
    if let Operation::VideoTrim { start, end } | Operation::AudioTrim { start, end, .. } =
        request.operation
    {
        if !start.is_finite() || !end.is_finite() || start < 0.0 || end - start < 0.25 {
            return Err("Trim must keep at least 0.25 seconds inside the source.".into());
        }
    }
    if let Operation::AudioVolume { gain, .. } = request.operation {
        if !gain.is_finite() || !(0.0..=4.0).contains(&gain) {
            return Err("Audio gain must be between 0% and 400%.".into());
        }
        if request.audio_gain != 1.0 && request.audio_gain != gain {
            return Err(
                "Volume gain and shared audio gain disagree; supply one matching value.".into(),
            );
        }
    }
    if !request.audio_gain.is_finite() || !(0.0..=4.0).contains(&request.audio_gain) {
        return Err("Audio gain must be between 0% and 400%.".into());
    }
    if audio_format(&request.operation).is_none()
        && (request.audio_gain != 1.0 || request.channels != AudioChannels::Stereo)
    {
        return Err("Audio gain and channel conversion apply only to audio output tools.".into());
    }
    for value in [
        request.fade_in,
        request.fade_out,
        request.join_gap,
        request.join_crossfade,
    ] {
        if !value.is_finite() || value < 0.0 {
            return Err("Fade and join times must be finite and nonnegative.".into());
        }
    }
    if (request.fade_in > 0.0 || request.fade_out > 0.0)
        && audio_format(&request.operation).is_none()
    {
        return Err("Fades apply only to audio output tools.".into());
    }
    if request.join_gap > 60.0
        || request.join_crossfade > 30.0
        || (request.join_gap > 0.0 && request.join_crossfade > 0.0)
        || (!join && (request.join_gap > 0.0 || request.join_crossfade > 0.0))
    {
        return Err(
            "Join supports a gap up to 60 seconds or a crossfade up to 30 seconds, not both."
                .into(),
        );
    }
    if (request.audio_start.is_some() || request.audio_end.is_some())
        && !matches!(
            request.operation,
            Operation::ExtractAudio { .. } | Operation::AudioVolume { .. }
        )
    {
        return Err(
            "Optional audio intervals apply only to Extract Audio and Audio Volume.".into(),
        );
    }
    if request
        .audio_start
        .into_iter()
        .chain(request.audio_end)
        .any(|v| !v.is_finite() || v < 0.0)
    {
        return Err("Audio interval values must be finite and nonnegative.".into());
    }
    let extension = if matches!(request.operation, Operation::Inspect) {
        "json"
    } else {
        audio_format(&request.operation).map_or("mp4", AudioFormat::extension)
    };
    if !request.output.is_absolute()
        || !request
            .output
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.eq_ignore_ascii_case(extension))
    {
        return Err(format!("Choose an absolute new .{extension} output path."));
    }
    Ok(())
}

fn destination(path: &Path) -> Result<PathBuf, String> {
    let parent = fs::canonicalize(path.parent().ok_or("Choose an output folder.")?)
        .map_err(|e| format!("Cannot access output folder: {e}"))?;
    if !parent.is_dir() {
        return Err("Output parent must be a folder.".into());
    }
    let output = parent.join(path.file_name().ok_or("Choose an output filename.")?);
    match fs::symlink_metadata(&output) {
        Ok(_) => return Err("Output already exists; choose a new filename.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot inspect output destination: {e}")),
    }
    Ok(output)
}

struct WorkDir(PathBuf);
impl WorkDir {
    fn create(parent: &Path) -> Result<Self, String> {
        for _ in 0..16 {
            let path = parent.join(format!(
                ".polymath-media-{}-{}",
                std::process::id(),
                WORK_SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(format!("Cannot create private media staging: {e}")),
            }
        }
        Err("Cannot reserve a private media staging directory.".into())
    }
}
impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn publish(staged: &Path, output: &Path, cancel: &AtomicBool) -> Result<(), String> {
    cancelled(cancel)?;
    let size = fs::metadata(staged)
        .map_err(|e| format!("Cannot inspect completed media: {e}"))?
        .len();
    if size == 0 || size >= MAX_OUTPUT_BYTES {
        return Err("Media output must be nonempty and below 2 GiB.".into());
    }
    File::open(staged)
        .and_then(|file| file.sync_all())
        .map_err(|e| format!("Cannot finish media output: {e}"))?;
    cancelled(cancel)?;
    fs::hard_link(staged, output)
        .map_err(|e| format!("Cannot publish new output; nothing was replaced: {e}"))
}

fn selected_audio(info: &MediaInfo, index: Option<u32>) -> Result<u32, String> {
    info.streams
        .iter()
        .find(|s| s.kind == "audio" && index.is_none_or(|i| i == s.index))
        .map(|s| s.index)
        .ok_or_else(|| "The selected source has no matching audio stream.".into())
}

fn stream_duration(info: &MediaInfo, index: u32) -> f64 {
    info.streams
        .iter()
        .find(|s| s.index == index)
        .and_then(|s| s.duration)
        .unwrap_or(info.duration)
}

fn interval(start: f64, end: f64, duration: f64) -> Result<f64, String> {
    if !start.is_finite()
        || !end.is_finite()
        || start < 0.0
        || end > duration + 0.000001
        || end - start < 0.25
    {
        return Err("Trim must stay inside the source and keep at least 0.25 seconds.".into());
    }
    Ok(end - start)
}

/// Runs one explicit export synchronously; callers should use their serial worker.
pub fn execute(request: &Request, cancel: &AtomicBool) -> Result<Report, String> {
    execute_impl(request, cancel, false)
}

/// Keep the complete selection's gain/fade graph but encode its first 30 seconds.
/// The caller owns the private output path and its playback lifetime.
pub fn execute_preview(request: &Request, cancel: &AtomicBool) -> Result<Report, String> {
    if !matches!(
        request.operation,
        Operation::ExtractAudio { .. }
            | Operation::AudioTrim { .. }
            | Operation::AudioVolume { .. }
    ) {
        return Err("Selection preview supports one extraction, trim or volume source.".into());
    }
    execute_impl(request, cancel, true)
}

fn execute_impl(request: &Request, cancel: &AtomicBool, preview: bool) -> Result<Report, String> {
    cancelled(cancel)?;
    validate_request(request)?;
    let output = destination(&request.output)?;
    let mut sources = Vec::with_capacity(request.sources.len());
    let mut total_bytes = 0_u64;
    for path in &request.sources {
        cancelled(cancel)?;
        let (canonical, size) = local_source(path)?;
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or("Media source size overflow.")?;
        if total_bytes > MAX_TOTAL_INPUT {
            return Err("Combined sources exceed the 16 GiB limit.".into());
        }
        if canonical == output {
            return Err("Output cannot replace a source file.".into());
        }
        sources.push(probe(&canonical, cancel)?);
    }
    let source = sources.first().ok_or("Choose a source file.")?;
    let parent = output.parent().ok_or("Choose an output folder.")?;
    let work = WorkDir::create(parent)?;
    let extension = output
        .extension()
        .and_then(|v| v.to_str())
        .ok_or("Choose an output extension.")?;
    let staged = work.0.join(format!("result.{extension}"));
    if matches!(request.operation, Operation::Inspect) {
        let bytes = serde_json::to_vec_pretty(source).map_err(|e| e.to_string())?;
        process::write_json(&staged, &bytes, cancel)?;
        publish(&staged, &output, cancel)?;
        return Ok(Report {
            output,
            info: source.clone(),
            source_count: 1,
            warnings: Vec::new(),
        });
    }
    let mut cmd = command("ffmpeg")?;
    cmd.args([
        "-nostdin",
        "-threads",
        "1",
        "-filter_threads",
        "1",
        "-filter_complex_threads",
        "1",
    ]);
    let mut warnings = Vec::new();
    let expected_duration;
    if let Some(format) = audio_format(&request.operation) {
        let (duration, sample_rate) = prepare_audio(&mut cmd, request, &sources)?;
        expected_duration = duration;
        let output_duration = if preview {
            duration.min(30.0)
        } else {
            duration
        };
        if format == AudioFormat::Wav
            && output_duration * f64::from(sample_rate) * f64::from(request.channels.count() * 2)
                + 4096.0
                >= MAX_OUTPUT_BYTES as f64
        {
            return Err(
                "This WAV would exceed the 2 GiB output limit. Shorten the interval or choose M4A."
                    .into(),
            );
        }
        cmd.args([
            "-map",
            "[result]",
            "-vn",
            "-sn",
            "-dn",
            "-map_metadata",
            "-1",
            "-ar",
        ])
        .arg(sample_rate.to_string())
        .arg("-ac")
        .arg(request.channels.count().to_string())
        .args(["-threads", "1"]);
        match format {
            AudioFormat::Wav => {
                cmd.args(["-c:a", "pcm_s16le"]);
            }
            AudioFormat::M4a => {
                cmd.args(["-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"]);
            }
        }
        warnings.push(format!("Audio output uses the first selected stream's {sample_rate} Hz rate and {} channels. Later join inputs are resampled as needed. WAV uses 16-bit PCM; M4A uses lossy AAC at 192 kbps.",request.channels.layout()));
        if sources.iter().any(|s| {
            s.streams
                .iter()
                .any(|stream| stream.kind == "audio" && stream.channels.is_some_and(|c| c > 2))
        }) {
            warnings.push("Multichannel sources use an equal-channel average for mono or FFmpeg's standard layout downmix for stereo.".into());
        }
        if request.audio_gain > 1.0
            || matches!(request.operation, Operation::AudioVolume { gain, .. } if gain > 1.0)
        {
            warnings.push(
                "Amplification can clip peaks; no automatic normalization is applied.".into(),
            );
        }
    } else {
        let video = source
            .streams
            .iter()
            .find(|s| s.kind == "video")
            .ok_or("The selected source has no video stream.")?;
        let video_duration = stream_duration(source, video.index);
        match request.operation {
            Operation::VideoTrim { start, end } => {
                expected_duration = interval(start, end, video_duration)?;
                cmd.arg("-ss").arg(format!("{start:.6}"));
                input(&mut cmd, &source.path);
                cmd.args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "0:a:0?",
                    "-sn",
                    "-dn",
                    "-map_metadata",
                    "-1",
                    "-vf",
                    "scale=trunc(iw/2)*2:trunc(ih/2)*2,setsar=1",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                    "-crf",
                    "20",
                    "-pix_fmt",
                    "yuv420p",
                    "-threads",
                    "1",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-t",
                ])
                .arg(format!("{expected_duration:.6}"));
                warnings.push("Video trim re-encodes H.264/AAC MP4. Odd dimensions round down to even pixels; cut timing follows frame and audio-sample boundaries.".into());
            }
            Operation::MuteVideo => {
                expected_duration = video_duration;
                input(&mut cmd, &source.path);
                cmd.args([
                    "-map",
                    "0:v:0",
                    "-an",
                    "-sn",
                    "-dn",
                    "-c:v",
                    "copy",
                    "-map_metadata",
                    "-1",
                ]);
                warnings.push("Video is copied without audio. Codecs incompatible with MP4 are rejected rather than silently converted.".into());
            }
            _ => return Err("Choose a supported media operation.".into()),
        }
        cmd.args(["-movflags", "+faststart"]);
    }
    if !expected_duration.is_finite()
        || expected_duration <= 0.0
        || expected_duration > MAX_DURATION
    {
        return Err("Media output must be no longer than 6 hours.".into());
    }
    let expected_duration = if preview {
        let duration = expected_duration.min(30.0);
        cmd.arg("-t").arg(format!("{duration:.6}"));
        warnings.push("Selection preview contains the first 30 seconds; fade positions follow the complete selected interval.".into());
        duration
    } else {
        expected_duration
    };
    cmd.arg("-fs")
        .arg(MAX_OUTPUT_BYTES.to_string())
        .arg("-n")
        .arg(&staged);
    process::run(
        &mut cmd,
        cancel,
        if preview {
            Duration::from_secs(90)
        } else {
            RENDER_TIMEOUT
        },
        Some(&staged),
    )?;
    if fs::metadata(&staged).map_err(|e| e.to_string())?.len() >= MAX_OUTPUT_BYTES {
        return Err("Media output exceeds the 2 GiB limit; no file was published.".into());
    }
    let mut info = probe(&staged, cancel)?;
    if (info.duration - expected_duration).abs() > 0.25_f64.max(expected_duration * 0.001) {
        return Err(
            "Encoded output duration differs from the requested result; no file was published."
                .into(),
        );
    }
    if matches!(request.operation, Operation::MuteVideo)
        && info.streams.iter().any(|s| s.kind == "audio")
    {
        return Err("Muted output still contains audio; no file was published.".into());
    }
    if audio_format(&request.operation).is_some()
        && (!info.streams.iter().any(|s| s.kind == "audio")
            || info.streams.iter().any(|s| s.kind == "video"))
    {
        return Err("Audio output has unexpected streams; no file was published.".into());
    }
    publish(&staged, &output, cancel)?;
    info.path = output.clone();
    Ok(Report {
        output,
        info,
        source_count: sources.len(),
        warnings,
    })
}

fn prepare_audio(
    cmd: &mut Command,
    request: &Request,
    sources: &[MediaInfo],
) -> Result<(f64, u32), String> {
    let mut filters = Vec::new();
    let mut durations = Vec::with_capacity(sources.len());
    let first = sources.first().ok_or("Choose an audio source.")?;
    let selected_index = match request.operation {
        Operation::ExtractAudio { stream_index, .. }
        | Operation::AudioTrim { stream_index, .. }
        | Operation::AudioVolume { stream_index, .. } => stream_index,
        _ => None,
    };
    let first_index = selected_audio(first, selected_index)?;
    let sample_rate = first
        .streams
        .iter()
        .find(|s| s.index == first_index)
        .and_then(|s| s.sample_rate)
        .filter(|r| (8000..=192000).contains(r))
        .ok_or("Selected audio must report a sample rate between 8000 and 192000 Hz.")?;
    for (i, source) in sources.iter().enumerate() {
        let stream = selected_audio(source, selected_index)?;
        let source_duration = stream_duration(source, stream);
        let (start, end, gain) = match request.operation {
            Operation::ExtractAudio { .. } => (
                request.audio_start.unwrap_or(0.0),
                request.audio_end.unwrap_or(source_duration),
                request.audio_gain,
            ),
            Operation::AudioTrim { start, end, .. } => (start, end, request.audio_gain),
            Operation::AudioVolume { gain, .. } => (
                request.audio_start.unwrap_or(0.0),
                request.audio_end.unwrap_or(source_duration),
                gain,
            ),
            Operation::AudioJoin { .. } => (0.0, source_duration, request.audio_gain),
            _ => return Err("Choose an audio operation.".into()),
        };
        let duration = interval(start, end, source_duration)?;
        let channels = source
            .streams
            .iter()
            .find(|s| s.index == stream)
            .and_then(|s| s.channels)
            .filter(|c| (1..=32).contains(c))
            .ok_or("Selected audio must report between 1 and 32 channels.")?;
        let channel_filter = match (channels, request.channels) {
            (1, AudioChannels::Stereo) => "pan=stereo|c0=c0|c1=c0,".to_owned(),
            (n, AudioChannels::Mono) if n > 1 => {
                let terms = (0..n)
                    .map(|c| format!("{:.12}*c{c}", 1.0 / f64::from(n)))
                    .collect::<Vec<_>>()
                    .join("+");
                format!("pan=mono|c0={terms},")
            }
            _ => String::new(),
        };
        durations.push(duration);
        input(cmd, &source.path);
        filters.push(format!("[{i}:{stream}]asetpts=PTS-STARTPTS,atrim=start={start:.6}:end={end:.6},asetpts=PTS-STARTPTS,{channel_filter}aresample={sample_rate},aformat=sample_fmts=fltp:sample_rates={sample_rate}:channel_layouts={},volume={gain:.9}[a{i}]",request.channels.layout()));
    }
    let gaps = sources.len().saturating_sub(1);
    if request.join_crossfade > 0.0 && durations.iter().any(|d| request.join_crossfade >= *d) {
        return Err("Crossfade must be shorter than every input audio segment.".into());
    }
    let total =
        durations.iter().sum::<f64>() + gaps as f64 * (request.join_gap - request.join_crossfade);
    if !total.is_finite() || total > MAX_DURATION {
        return Err("Joined audio exceeds the 6-hour limit.".into());
    }
    if request.fade_in + request.fade_out > total {
        return Err("Fade durations together cannot exceed the output duration.".into());
    }
    let joined;
    if sources.len() == 1 {
        joined = "a0".to_owned();
    } else if request.join_crossfade > 0.0 {
        let mut previous = "a0".to_owned();
        for i in 1..sources.len() {
            let next = format!("cross{i}");
            filters.push(format!(
                "[{previous}][a{i}]acrossfade=d={:.6}:c1=tri:c2=tri[{next}]",
                request.join_crossfade
            ));
            previous = next;
        }
        joined = previous;
    } else {
        let mut labels = String::new();
        for i in 0..sources.len() {
            labels.push_str(&format!("[a{i}]"));
            if request.join_gap > 0.0 && i + 1 < sources.len() {
                filters.push(format!("anullsrc=r={sample_rate}:cl={},atrim=duration={:.6},asetpts=PTS-STARTPTS[gap{i}]",request.channels.layout(),request.join_gap));
                labels.push_str(&format!("[gap{i}]"));
            }
        }
        let count = sources.len() + if request.join_gap > 0.0 { gaps } else { 0 };
        filters.push(format!("{labels}concat=n={count}:v=0:a=1[joined]"));
        joined = "joined".into();
    }
    let mut final_filter = format!("[{joined}]atrim=duration={total:.6},asetpts=PTS-STARTPTS");
    if request.fade_in > 0.0 {
        final_filter.push_str(&format!(
            ",afade=t=in:st=0:d={:.6}:curve=tri",
            request.fade_in
        ));
    }
    if request.fade_out > 0.0 {
        final_filter.push_str(&format!(
            ",afade=t=out:st={:.6}:d={:.6}:curve=tri",
            total - request.fade_out,
            request.fade_out
        ));
    }
    final_filter.push_str("[result]");
    filters.push(final_filter);
    cmd.arg("-filter_complex").arg(filters.join(";"));
    Ok((total, sample_rate))
}

#[cfg(test)]
#[path = "media_tools_core/tests.rs"]
mod tests;
