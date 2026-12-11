//! Original video transforms and bounded frame exports using the local runtime.
use super::*;
use image::{DynamicImage, Rgb, RgbImage};
use std::time::Instant;
use zip::write::SimpleFileOptions;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum VideoFormat {
    Mp4,
    WebM,
}
impl VideoFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::WebM => "webm",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum VideoQuality {
    High,
    Medium,
    Small,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum VideoCrop {
    Original,
    Square,
    Portrait9x16,
    Portrait4x5,
    Landscape16x9,
    Landscape4x3,
}
impl VideoCrop {
    fn ratio(self) -> Option<(u32, u32)> {
        match self {
            Self::Original => None,
            Self::Square => Some((1, 1)),
            Self::Portrait9x16 => Some((9, 16)),
            Self::Portrait4x5 => Some((4, 5)),
            Self::Landscape16x9 => Some((16, 9)),
            Self::Landscape4x3 => Some((4, 3)),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VideoOptions {
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub crop: VideoCrop,
    pub crop_x: u8,
    pub crop_y: u8,
    pub rotation: u16,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub scale_percent: u8,
    pub speed: f64,
    pub quality: VideoQuality,
    pub fps: u32,
    pub remove_audio: bool,
    pub format: VideoFormat,
}
impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            start: None,
            end: None,
            crop: VideoCrop::Original,
            crop_x: 50,
            crop_y: 50,
            rotation: 0,
            flip_horizontal: false,
            flip_vertical: false,
            scale_percent: 100,
            speed: 1.0,
            quality: VideoQuality::High,
            fps: 30,
            remove_audio: false,
            format: VideoFormat::WebM,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FrameFormat {
    Jpeg,
    Png,
}
impl FrameFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum FrameMode {
    Current { seconds: f64 },
    Many { count: u16 },
    Sheet { count: u16, columns: u8 },
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FrameOptions {
    pub mode: FrameMode,
    pub format: FrameFormat,
}
impl Default for FrameOptions {
    fn default() -> Self {
        Self {
            mode: FrameMode::Current { seconds: 0.0 },
            format: FrameFormat::Jpeg,
        }
    }
}
impl FrameOptions {
    pub fn extension(&self) -> &'static str {
        if matches!(self.mode, FrameMode::Many { .. }) {
            "zip"
        } else {
            self.format.extension()
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct VideoSummary {
    pub start: f64,
    pub end: f64,
    pub source_duration: f64,
    pub output_duration: f64,
    pub width: u32,
    pub height: u32,
    pub has_audio: bool,
}

pub(super) fn validate_video(o: &VideoOptions) -> Result<(), String> {
    if o.start
        .into_iter()
        .chain(o.end)
        .any(|v| !v.is_finite() || v < 0.0)
        || o.start.zip(o.end).is_some_and(|(s, e)| e - s < 0.05)
    {
        return Err("Video trim must be finite and keep at least 0.05 seconds.".into());
    }
    if o.crop_x > 100 || o.crop_y > 100 || ![0, 90, 180, 270].contains(&o.rotation) {
        return Err("Crop position must be 0–100%; rotation must be a quarter turn.".into());
    }
    if !(20..=100).contains(&o.scale_percent) || o.scale_percent % 5 != 0 {
        return Err("Video size must be 20–100% in 5% steps.".into());
    }
    if !o.speed.is_finite()
        || !(0.25..=4.0).contains(&o.speed)
        || (o.speed * 4.0 - (o.speed * 4.0).round()).abs() > 1e-9
    {
        return Err("Video speed must be 0.25–4× in quarter steps.".into());
    }
    if ![24, 30, 60].contains(&o.fps) {
        return Err("Video frame rate must be 24, 30 or 60 fps.".into());
    }
    Ok(())
}
pub(super) fn validate_frames(o: &FrameOptions) -> Result<(), String> {
    match o.mode {
        FrameMode::Current { seconds } if !seconds.is_finite() || seconds < 0.0 => {
            Err("Choose a finite nonnegative frame time.".into())
        }
        FrameMode::Many { count } | FrameMode::Sheet { count, .. }
            if !(2..=300).contains(&count) =>
        {
            Err("Choose between 2 and 300 frames.".into())
        }
        FrameMode::Sheet { columns, .. } if !(1..=10).contains(&columns) => {
            Err("Choose between 1 and 10 thumbnail columns.".into())
        }
        _ => Ok(()),
    }
}
fn video_stream(info: &MediaInfo) -> Result<&MediaStream, String> {
    let stream = info
        .streams
        .iter()
        .find(|s| s.kind == "video")
        .ok_or("Choose a source containing video.")?;
    if stream
        .rotation
        .is_some_and(|r| (r / 90.0 - (r / 90.0).round()).abs() > 0.0001)
    {
        return Err("Only quarter-turn source orientation metadata is supported.".into());
    }
    Ok(stream)
}
pub(super) fn display_size(info: &MediaInfo) -> Result<(u32, u32), String> {
    let v = video_stream(info)?;
    let (w, h) = v
        .display_width
        .zip(v.display_height)
        .ok_or("Video display dimensions are unavailable.")?;
    if w < 2 || h < 2 || w > 8192 || h > 8192 || u64::from(w) * u64::from(h) > 33_554_432 {
        return Err(
            "Display dimensions must be 2–8192 pixels per edge and at most 32 megapixels.".into(),
        );
    }
    Ok((w, h))
}
fn geometry(info: &MediaInfo, o: &VideoOptions) -> Result<(String, u32, u32), String> {
    let (w, h) = display_size(info)?;
    let (mut cw, mut ch) = (w, h);
    if let Some((n, d)) = o.crop.ratio() {
        if u64::from(w) * u64::from(d) > u64::from(h) * u64::from(n) {
            cw = h * n / d;
        } else {
            ch = w * d / n;
        }
    }
    cw = cw / 2 * 2;
    ch = ch / 2 * 2;
    if cw < 2 || ch < 2 {
        return Err("The chosen crop is too small to encode.".into());
    }
    let x = (w - cw) * u32::from(o.crop_x) / 100;
    let y = (h - ch) * u32::from(o.crop_y) / 100;
    let mut filter = format!("scale={w}:{h}:flags=lanczos,setsar=1,crop={cw}:{ch}:{x}:{y}:exact=1");
    match o.rotation {
        90 => filter.push_str(",transpose=clock"),
        180 => filter.push_str(",hflip,vflip"),
        270 => filter.push_str(",transpose=cclock"),
        _ => {}
    }
    if o.flip_horizontal {
        filter.push_str(",hflip");
    }
    if o.flip_vertical {
        filter.push_str(",vflip");
    }
    if o.rotation == 90 || o.rotation == 270 {
        std::mem::swap(&mut cw, &mut ch);
    }
    let ow = cw * u32::from(o.scale_percent) / 200 * 2;
    let oh = ch * u32::from(o.scale_percent) / 200 * 2;
    if ow < 2 || oh < 2 {
        return Err("The selected scale produces a video smaller than 2 pixels.".into());
    }
    filter.push_str(&format!(",scale={ow}:{oh}:flags=lanczos,setsar=1"));
    Ok((filter, ow, oh))
}
pub fn video_summary(info: &MediaInfo, o: &VideoOptions) -> Result<VideoSummary, String> {
    validate_video(o)?;
    let v = video_stream(info)?;
    let source_duration = stream_duration(info, v.index);
    if !source_duration.is_finite() || source_duration > MAX_DURATION {
        return Err("Video sources are limited to six hours.".into());
    }
    let start = o.start.unwrap_or(0.0);
    let end = o.end.unwrap_or(source_duration);
    let minimum = if o.start.is_none() && o.end.is_none() {
        0.0
    } else {
        0.05
    };
    if start < 0.0 || end > source_duration + 0.000001 || end <= start || end - start < minimum {
        return Err("Video trim must stay inside the source and keep at least 0.05 seconds; an unchanged shorter source is allowed.".into());
    }
    let output_duration = (end - start) / o.speed;
    if output_duration > MAX_DURATION {
        return Err("Transformed video exceeds the six-hour output limit.".into());
    }
    let (_, width, height) = geometry(info, o)?;
    Ok(VideoSummary {
        start,
        end,
        source_duration,
        output_duration,
        width,
        height,
        has_audio: !o.remove_audio && info.streams.iter().any(|s| s.kind == "audio"),
    })
}
fn normalized_filter(info: &MediaInfo) -> Result<String, String> {
    let (w, h) = display_size(info)?;
    Ok(format!("scale={w}:{h}:flags=lanczos,setsar=1"))
}
fn downscale(w: u32, h: u32, max_edge: u32) -> (u32, u32) {
    if w.max(h) <= max_edge {
        (w, h)
    } else {
        let ratio = f64::from(max_edge) / f64::from(w.max(h));
        (
            (f64::from(w) * ratio).floor().max(1.0) as u32,
            (f64::from(h) * ratio).floor().max(1.0) as u32,
        )
    }
}
fn frame_command(
    info: &MediaInfo,
    seconds: f64,
    filter: &str,
    format: FrameFormat,
) -> Result<Command, String> {
    let stream = video_stream(info)?;
    if !seconds.is_finite() || seconds < 0.0 || seconds >= stream_duration(info, stream.index) {
        return Err("Frame time must be inside the source video.".into());
    }
    let mut cmd = command("ffmpeg")?;
    let (absolute, origin) = frame_seek(info, seconds)?;
    // Seek to the nearby keyframe but retain preroll and original timestamps.
    // Accurate-seek's own discard step can use an incompatible origin on
    // offset streams; the relative trim below already performs exact selection.
    cmd.args(["-copyts", "-seek_timestamp", "1", "-noaccurate_seek", "-ss"])
        .arg(format!("{absolute:.9}"));
    input(&mut cmd, &info.path);
    cmd.args([
        "-map",
        "0:v:0",
        "-an",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-frames:v",
        "1",
        "-vf",
    ])
    .arg(format!(
        "setpts=PTS-({origin:.9})/TB,trim=start={seconds:.9},{filter}"
    ))
    .args(["-threads", "1"]);
    match format {
        FrameFormat::Png => {
            cmd.args(["-c:v", "png"]);
        }
        FrameFormat::Jpeg => {
            cmd.args(["-c:v", "mjpeg", "-q:v", "2", "-pix_fmt", "yuvj444p"]);
        }
    }
    Ok(cmd)
}
fn frame_seek(info: &MediaInfo, seconds: f64) -> Result<(f64, f64), String> {
    let origin = video_stream(info)?.start_time.unwrap_or(0.0);
    let absolute = origin + seconds;
    if !origin.is_finite() || !absolute.is_finite() {
        return Err("Video source timestamp is invalid.".into());
    }
    Ok((absolute, origin))
}
pub fn transformed_thumbnail(
    path: &Path,
    o: &VideoOptions,
    seconds: f64,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    cancelled(cancel)?;
    validate_video(o)?;
    let info = probe(path, cancel)?;
    let summary = video_summary(&info, o)?;
    if seconds < summary.start || seconds >= summary.end {
        return Err("Preview time must be inside the selected video interval.".into());
    }
    let (mut filter, w, h) = geometry(&info, o)?;
    let (pw, ph) = downscale(w, h, 640);
    filter.push_str(&format!(",scale={pw}:{ph}:flags=lanczos"));
    let seconds = seconds.min(last_frame_time(&info, cancel)?);
    let mut cmd = frame_command(
        &info,
        (seconds - 0.000001).max(0.0),
        &filter,
        FrameFormat::Png,
    )?;
    cmd.args(["-f", "image2pipe", "pipe:1"]);
    let bytes = process::run(&mut cmd, cancel, PROBE_TIMEOUT, None)?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("The video preview did not return a PNG.".into());
    }
    Ok(bytes)
}

pub(super) fn execute_transform(
    info: &MediaInfo,
    o: &VideoOptions,
    staged: &Path,
    output: &Path,
    cancel: &AtomicBool,
) -> Result<Report, String> {
    let summary = video_summary(info, o)?;
    let stream = video_stream(info)?;
    let (filter, _, _) = geometry(info, o)?;
    let mut graph = format!(
        "[0:{}]setpts=PTS-STARTPTS,trim=start={:.9}:end={:.9},setpts=(PTS-STARTPTS)/{:.9},{filter},fps={},format=yuv420p[v]",
        stream.index, summary.start, summary.end, o.speed, o.fps
    );
    if summary.has_audio {
        let audio = info
            .streams
            .iter()
            .find(|s| s.kind == "audio")
            .ok_or("Audio stream is unavailable.")?;
        let offset = audio.start_time.unwrap_or(0.0) - stream.start_time.unwrap_or(0.0);
        if !offset.is_finite() || offset.abs() > MAX_DURATION {
            return Err("Audio/video start offset exceeds supported duration.".into());
        }
        graph.push_str(&format!(";[0:{}]asetpts=PTS-STARTPTS", audio.index));
        if offset < 0.0 {
            graph.push_str(&format!(",atrim=start={:.9},asetpts=PTS-STARTPTS", -offset));
        }
        if offset > 0.0 {
            graph.push_str(&format!(",adelay={:.3}:all=1", offset * 1000.0));
        }
        graph.push_str(&format!(
            ",atrim=start={:.9}:end={:.9},asetpts=PTS-STARTPTS,{}apad,atrim=duration={:.9}[a]",
            summary.start,
            summary.end,
            tempo_filter(o.speed),
            summary.output_duration
        ));
    }
    let mut cmd = command("ffmpeg")?;
    input(&mut cmd, &info.path);
    cmd.arg("-filter_complex").arg(graph).args(["-map", "[v]"]);
    if summary.has_audio {
        cmd.args(["-map", "[a]"]);
    } else {
        cmd.arg("-an");
    }
    cmd.args([
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-metadata:s:v:0",
        "rotate=0",
        "-threads",
        "1",
    ]);
    let crf = match o.quality {
        VideoQuality::High => 20,
        VideoQuality::Medium => 26,
        VideoQuality::Small => 32,
    };
    match o.format {
        VideoFormat::Mp4 => {
            cmd.args(["-c:v", "libx264", "-preset", "veryfast", "-crf"])
                .arg(crf.to_string())
                .args(["-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"]);
        }
        VideoFormat::WebM => {
            cmd.args([
                "-c:v",
                "libvpx-vp9",
                "-deadline",
                "realtime",
                "-cpu-used",
                "5",
                "-row-mt",
                "0",
                "-b:v",
                "0",
                "-crf",
            ])
            .arg((crf + 10).to_string())
            .args(["-c:a", "libopus", "-b:a", "128k"]);
        }
    }
    cmd.arg("-t")
        .arg(format!("{:.9}", summary.output_duration))
        .arg("-fs")
        .arg(MAX_OUTPUT_BYTES.to_string())
        .arg("-n")
        .arg(staged);
    process::run(&mut cmd, cancel, RENDER_TIMEOUT, Some(staged))?;
    let result = probe(staged, cancel)?;
    let video = video_stream(&result)?;
    if video.width != Some(summary.width) || video.height != Some(summary.height) {
        return Err("Encoded video dimensions differ from the requested result.".into());
    }
    if video
        .rotation
        .is_some_and(|r| r.rem_euclid(360.0).abs() > 0.001)
    {
        return Err("Encoded video retained unexpected orientation metadata.".into());
    }
    if (result.duration - summary.output_duration).abs() > (2.0 / f64::from(o.fps)).max(0.15) {
        return Err("Encoded video duration differs from the requested interval.".into());
    }
    if result.streams.iter().any(|s| s.kind == "audio") != summary.has_audio {
        return Err("Encoded audio tracks differ from the requested result.".into());
    }
    publish(staged, output, cancel)?;
    let mut warnings=vec!["Video is re-encoded; compression does not guarantee a smaller file. Only the first video and first audio track are exported.".into()];
    if o.speed != 1.0 && summary.has_audio {
        warnings.push("Audio tempo follows video speed with pitch preserved; stretching may change sound quality.".into());
    }
    Ok(Report {
        output: output.to_path_buf(),
        info: MediaInfo {
            path: output.to_path_buf(),
            ..result
        },
        source_count: 1,
        warnings,
    })
}

#[derive(Serialize)]
struct FrameRecord {
    index: u16,
    timestamp_seconds: f64,
    effective_seek_seconds: f64,
    filename: String,
    width: u32,
    height: u32,
}
/// At most two timestamp queries share a 30-second deadline. Each capture has
/// the shared runner's 2 MiB limit; its buffer is dropped before any fallback.
/// A missing stream duration never inherits the length of a longer soundtrack.
fn query_final_frame(info: &MediaInfo, cancel: &AtomicBool) -> Result<(f64, Option<f64>), String> {
    let stream = video_stream(info)?;
    let duration = stream_duration(info, stream.index);
    let origin = stream.start_time.unwrap_or(0.0);
    let end = if stream.duration.is_some() {
        origin + duration
    } else {
        duration.max(origin + duration)
    };
    let hint = stream
        .tags
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("DURATION"))
        .and_then(|(_, value)| duration_tag_seconds(value))
        .filter(|hint| *hint >= origin && *hint <= end);
    let start = if stream.duration.is_some() {
        (end - 2.0).max(origin)
    } else {
        (hint.unwrap_or(duration) - 2.0).max(origin)
    };
    let mut starts = vec![start];
    if start > origin + 0.000001 {
        starts.push(origin);
    }
    let started = Instant::now();
    for start in starts {
        cancelled(cancel)?;
        let remaining = PROBE_TIMEOUT.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err("Video timestamp inspection exceeded its 30-second limit.".into());
        }
        let mut cmd = command("ffprobe")?;
        cmd.args(["-select_streams", "v:0", "-read_intervals"])
            .arg(format!("{start:.9}%{:.9}", end + 0.001))
            .args([
                "-show_entries",
                "frame=best_effort_timestamp_time,duration_time,pkt_duration_time",
                "-of",
                "json",
            ]);
        input(&mut cmd, &info.path);
        let bytes = process::run(&mut cmd, cancel, remaining, None)?;
        let measurement = final_frame_measurement(&bytes, origin)?;
        drop(bytes);
        if let Some(measurement) = measurement {
            return Ok(measurement);
        }
    }
    Err("Video duration could not be measured within bounded timestamp inspection; the container duration was not substituted.".into())
}
fn duration_tag_seconds(value: &str) -> Option<f64> {
    let mut fields = value.split(':');
    let h = fields.next()?.parse::<u32>().ok()?;
    let m = fields.next()?.parse::<u32>().ok()?;
    let s = fields.next()?.parse::<f64>().ok()?;
    if fields.next().is_some() || m >= 60 || !s.is_finite() || !(0.0..60.0).contains(&s) {
        return None;
    }
    Some(f64::from(h) * 3600.0 + f64::from(m) * 60.0 + s)
}
fn final_frame_measurement(
    bytes: &[u8],
    origin: f64,
) -> Result<Option<(f64, Option<f64>)>, String> {
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("Cannot read final video timestamps: {e}"))?;
    let mut latest = None;
    for frame in value["frames"]
        .as_array()
        .ok_or("Final video timestamps are unavailable.")?
    {
        let Some(time) = number(&frame["best_effort_timestamp_time"])
            .map(|v| v - origin)
            .filter(|v| v.is_finite() && *v >= 0.0)
        else {
            continue;
        };
        let packet_duration = number(&frame["duration_time"])
            .or_else(|| number(&frame["pkt_duration_time"]))
            .filter(|v| *v > 0.0);
        if latest.as_ref().is_none_or(|(previous, _)| time > *previous) {
            latest = Some((time, packet_duration));
        }
    }
    Ok(latest)
}
pub(super) fn refine_video_duration(
    info: &mut MediaInfo,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let Some(index) = info.streams.iter().position(|s| s.kind == "video") else {
        return Ok(());
    };
    if info.streams[index].duration.is_some() {
        return Ok(());
    }

    let (last, packet_duration) = query_final_frame(info, cancel)?;
    let frame_duration = packet_duration
        .or_else(|| info.streams[index].fps.map(|fps| 1.0 / fps))
        .ok_or(
            "Video packet duration is unavailable; the container duration was not substituted.",
        )?;
    let duration = last + frame_duration;
    if !duration.is_finite() || duration <= 0.0 || duration > MAX_DURATION {
        return Err("Measured video duration is outside the six-hour limit.".into());
    }
    info.streams[index].duration = Some(duration);
    Ok(())
}
pub(super) fn last_frame_time(info: &MediaInfo, cancel: &AtomicBool) -> Result<f64, String> {
    let duration = stream_duration(info, video_stream(info)?.index);
    let (last, _) = query_final_frame(info, cancel)?;
    if last > duration + 0.000001 {
        return Err("Final video timestamp exceeds its reported duration.".into());
    }
    Ok(last.min((duration - 0.000001).max(0.0)))
}
fn frame_times(info: &MediaInfo, mode: FrameMode) -> Result<Vec<f64>, String> {
    let duration = stream_duration(info, video_stream(info)?.index);
    if !duration.is_finite() || duration <= 0.0 || duration > MAX_DURATION {
        return Err(
            "Frame extraction requires a positive video duration no longer than six hours.".into(),
        );
    }
    match mode {
        FrameMode::Current { seconds } => {
            if seconds < 0.0 || !seconds.is_finite() || seconds >= duration {
                return Err("Frame time must be inside the source video.".into());
            }
            Ok(vec![seconds])
        }
        FrameMode::Many { count } | FrameMode::Sheet { count, .. } => Ok((0..count)
            .map(|i| duration * f64::from(i) / f64::from(count))
            .collect()),
    }
}
fn render_frame(
    info: &MediaInfo,
    time: f64,
    w: u32,
    h: u32,
    format: FrameFormat,
    path: &Path,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let filter = format!("{},scale={w}:{h}:flags=lanczos", normalized_filter(info)?);
    let mut cmd = frame_command(info, (time - 0.000001).max(0.0), &filter, format)?;
    cmd.args(["-f", "image2", "-update", "1", "-n"]).arg(path);
    process::run(&mut cmd, cancel, PROBE_TIMEOUT, Some(path))?;
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 128 * 1024 * 1024 {
        return Err("A frame exceeded its 128 MiB encoded limit.".into());
    }
    Ok(())
}
fn sheet_geometry(
    w: u32,
    h: u32,
    count: u16,
    columns: u8,
    max_edge: u32,
) -> Result<(u32, u32, u32, u32), String> {
    let cols = u32::from(columns).min(u32::from(count));
    let rows = u32::from(count).div_ceil(cols);
    let gap = 8;
    let budget_w = max_edge
        .checked_sub((cols + 1) * gap)
        .ok_or("Thumbnail grid is too wide.")?
        / cols;
    let budget_h = max_edge
        .checked_sub((rows + 1) * gap)
        .ok_or("Thumbnail grid is too tall.")?
        / rows;
    let ratio = (320.0 / f64::from(w.max(h)))
        .min(1.0)
        .min(f64::from(budget_w) / f64::from(w))
        .min(f64::from(budget_h) / f64::from(h));
    let tw = (f64::from(w) * ratio).floor().max(1.0) as u32;
    let th = (f64::from(h) * ratio).floor().max(1.0) as u32;
    let sw = cols * tw + (cols + 1) * gap;
    let sh = rows * th + (rows + 1) * gap;
    if sw > max_edge || sh > max_edge || u64::from(sw) * u64::from(sh) > 16_777_216 {
        return Err("Thumbnail sheet exceeds its pixel budget.".into());
    }
    Ok((tw, th, sw, sh))
}
fn make_sheet(
    info: &MediaInfo,
    times: &[f64],
    columns: u8,
    work: &Path,
    max_edge: u32,
    cancel: &AtomicBool,
) -> Result<RgbImage, String> {
    let (w, h) = display_size(info)?;
    let count = u16::try_from(times.len()).map_err(|_| "Too many thumbnail frames.")?;
    let (tw, th, sw, sh) = sheet_geometry(w, h, count, columns, max_edge)?;
    let mut canvas = RgbImage::from_pixel(sw, sh, Rgb([24, 24, 24]));
    let cols = u32::from(columns).min(u32::from(count));
    let frame = work.join("tile.png");
    let started = Instant::now();
    for (i, time) in times.iter().enumerate() {
        cancelled(cancel)?;
        if started.elapsed() > RENDER_TIMEOUT {
            return Err("Thumbnail sheet timed out.".into());
        }
        render_frame(info, *time, tw, th, FrameFormat::Png, &frame, cancel)?;
        let decoded = image::open(&frame)
            .map_err(|e| format!("Cannot read generated thumbnail: {e}"))?
            .to_rgb8();
        if decoded.dimensions() != (tw, th) {
            return Err("Thumbnail dimensions differ from the requested tile.".into());
        }
        let x = 8 + (i as u32 % cols) * (tw + 8);
        let y = 8 + (i as u32 / cols) * (th + 8);
        for row in 0..th {
            cancelled(cancel)?;
            for col in 0..tw {
                canvas.put_pixel(x + col, y + row, *decoded.get_pixel(col, row));
            }
        }
        fs::remove_file(&frame).map_err(|e| format!("Cannot clear temporary thumbnail: {e}"))?;
    }
    Ok(canvas)
}
fn write_image(
    image: RgbImage,
    path: &Path,
    format: FrameFormat,
    cancel: &AtomicBool,
) -> Result<(), String> {
    cancelled(cancel)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Cannot stage image: {e}"))?;
    let output = match format {
        FrameFormat::Jpeg => image::ImageFormat::Jpeg,
        FrameFormat::Png => image::ImageFormat::Png,
    };
    DynamicImage::ImageRgb8(image)
        .write_to(&mut file, output)
        .map_err(|e| format!("Cannot encode thumbnail sheet: {e}"))?;
    file.sync_all().map_err(|e| e.to_string())?;
    cancelled(cancel)
}
pub(super) fn execute_frames(
    info: &MediaInfo,
    o: &FrameOptions,
    work: &Path,
    staged: &Path,
    output: &Path,
    cancel: &AtomicBool,
) -> Result<Report, String> {
    validate_frames(o)?;
    let times = frame_times(info, o.mode)?;
    let (w, h) = display_size(info)?;
    let last = last_frame_time(info, cancel)?;
    let effective: Vec<_> = times.iter().map(|t| t.min(last)).collect();
    let mut warnings = Vec::new();
    match o.mode {
        FrameMode::Current { .. } => {
            render_frame(info, effective[0], w, h, o.format, staged, cancel)?
        }
        FrameMode::Many { .. } => {
            let mut zip = zip::ZipWriter::new(
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(staged)
                    .map_err(|e| format!("Cannot stage frame archive: {e}"))?,
            );
            let mut records = Vec::with_capacity(times.len());
            let started = Instant::now();
            let frame = work.join(format!("frame.{}", o.format.extension()));
            for (i, time) in times.iter().enumerate() {
                cancelled(cancel)?;
                if started.elapsed() > RENDER_TIMEOUT {
                    return Err("Frame archive timed out.".into());
                }
                render_frame(info, effective[i], w, h, o.format, &frame, cancel)?;
                let filename = format!("frames/frame-{:04}.{}", i + 1, o.format.extension());
                zip.start_file(
                    &filename,
                    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
                )
                .map_err(|e| e.to_string())?;
                let mut input = File::open(&frame).map_err(|e| e.to_string())?;
                let mut buffer = [0_u8; 65536];
                loop {
                    cancelled(cancel)?;
                    let n = input.read(&mut buffer).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    zip.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
                    if fs::metadata(staged).map_err(|e| e.to_string())?.len()
                        >= MAX_OUTPUT_BYTES - 1024 * 1024
                    {
                        return Err("Frame archive exceeds the 2 GiB output budget.".into());
                    }
                }
                records.push(FrameRecord {
                    index: (i + 1) as u16,
                    timestamp_seconds: *time,
                    effective_seek_seconds: effective[i],
                    filename,
                    width: w,
                    height: h,
                });
                drop(input);
                fs::remove_file(&frame)
                    .map_err(|e| format!("Cannot clear temporary frame: {e}"))?;
            }
            let manifest = serde_json::json!({"version":1,"source":{"filename":info.path.file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_else(||"source".into()),"size_bytes":info.size_bytes,"duration":stream_duration(info,video_stream(info)?.index)},"frames":records});
            zip.start_file(
                "manifest.json",
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
            )
            .map_err(|e| e.to_string())?;
            serde_json::to_writer_pretty(&mut zip, &manifest).map_err(|e| e.to_string())?;
            zip.finish()
                .map_err(|e| e.to_string())?
                .sync_all()
                .map_err(|e| e.to_string())?;
            warnings.push("Archive frames preserve source display resolution. Manifest timestamps are requested source positions; effective seek times include end-of-video clamping.".into());
        }
        FrameMode::Sheet { columns, .. } => {
            let image = make_sheet(info, &effective, columns, work, 4096, cancel)?;
            write_image(image, staged, o.format, cancel)?;
            warnings.push("Thumbnail tiles adapt to a 4096-pixel sheet limit. Frames are ordered left to right, then top to bottom.".into());
        }
    }
    let result = frame_output_info(staged, output, o, times.len())?;
    publish(staged, output, cancel)?;
    Ok(Report {
        output: output.to_path_buf(),
        info: result,
        source_count: 1,
        warnings,
    })
}
fn frame_output_info(
    staged: &Path,
    output: &Path,
    options: &FrameOptions,
    count: usize,
) -> Result<MediaInfo, String> {
    let mut streams = Vec::new();
    let archive = matches!(options.mode, FrameMode::Many { .. });
    let container = if archive {
        "zip"
    } else {
        options.format.extension()
    };
    if !archive {
        let (width, height) = image::image_dimensions(staged)
            .map_err(|e| format!("Cannot verify exported image dimensions: {e}"))?;
        streams.push(MediaStream {
            index: 0,
            kind: "image".into(),
            codec: container.into(),
            width: Some(width),
            height: Some(height),
            display_width: Some(width),
            display_height: Some(height),
            rotation: None,
            fps: None,
            sample_rate: None,
            channels: None,
            channel_layout: None,
            bit_rate: None,
            duration: None,
            start_time: None,
            sample_format: None,
            bits_per_sample: None,
            bits_per_raw_sample: None,
            tags: BTreeMap::new(),
        });
    }
    let mut tags = BTreeMap::new();
    tags.insert("frame_count".into(), count.to_string());
    Ok(MediaInfo {
        path: output.to_path_buf(),
        size_bytes: fs::metadata(staged).map_err(|e| e.to_string())?.len(),
        duration: 0.0,
        container: container.into(),
        bit_rate: None,
        streams,
        tags,
        metadata_truncated: false,
    })
}
pub fn frames_thumbnail(
    path: &Path,
    o: &FrameOptions,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    cancelled(cancel)?;
    validate_frames(o)?;
    let info = probe(path, cancel)?;
    let times = frame_times(&info, o.mode)?;
    if let FrameMode::Current { seconds } = o.mode {
        let (w, h) = display_size(&info)?;
        let (pw, ph) = downscale(w, h, 640);
        let filter = format!(
            "{},scale={pw}:{ph}:flags=lanczos",
            normalized_filter(&info)?
        );
        let seconds = seconds.min(last_frame_time(&info, cancel)?);
        let mut cmd = frame_command(
            &info,
            (seconds - 0.000001).max(0.0),
            &filter,
            FrameFormat::Png,
        )?;
        cmd.args(["-f", "image2pipe", "pipe:1"]);
        let bytes = process::run(&mut cmd, cancel, PROBE_TIMEOUT, None)?;
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("Frame preview did not return PNG.".into());
        }
        return Ok(bytes);
    }
    let count = times.len().min(12);
    let indices: Vec<_> = (0..count)
        .map(|i| i * (times.len() - 1) / (count - 1))
        .collect();
    let last = last_frame_time(&info, cancel)?;
    let selected: Vec<_> = indices.into_iter().map(|i| times[i].min(last)).collect();
    let columns = match o.mode {
        FrameMode::Sheet { columns, .. } => columns.min(count as u8),
        _ => 6,
    };
    let work = WorkDir::create(&std::env::temp_dir())?;
    let image = make_sheet(&info, &selected, columns, &work.0, 640, cancel)?;
    let path = work.0.join("preview.png");
    write_image(image, &path, FrameFormat::Png, cancel)?;
    let bytes = fs::read(&path).map_err(|e| format!("Cannot read thumbnail preview: {e}"))?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Thumbnail preview exceeds 2 MiB.".into());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info(width: u32, height: u32, duration: f64) -> MediaInfo {
        parse_info(PathBuf::from("/synthetic/source.mp4"),1000,&serde_json::to_vec(&serde_json::json!({"format":{"format_name":"mov","duration":duration},"streams":[{"index":0,"codec_type":"video","codec_name":"h264","width":width,"height":height,"duration":duration,"start_time":"0","avg_frame_rate":"30/1"}]})).unwrap()).unwrap()
    }
    #[test]
    fn late_frame_seek_preserves_source_origin_without_decoding_from_zero() {
        let mut source = info(192, 128, 120.0);
        source.streams[0].start_time = Some(5.0);
        assert_eq!(frame_seek(&source, 119.0).unwrap(), (124.0, 5.0));
        source.streams[0].start_time = Some(-0.5);
        assert_eq!(frame_seek(&source, 119.0).unwrap(), (118.5, -0.5));
    }
    #[test]
    fn final_packet_measurement_uses_relative_pts_and_real_last_frame_hold() {
        let bytes = serde_json::to_vec(&serde_json::json!({"frames":[
            {"best_effort_timestamp_time":"5.0","duration_time":"0.2"},
            {"best_effort_timestamp_time":"5.2","duration_time":"0.6"},
            {"best_effort_timestamp_time":"5.8","duration_time":"1.2"}]}))
        .unwrap();
        let (last, hold) = final_frame_measurement(&bytes, 5.0).unwrap().unwrap();
        assert!((last - 0.8).abs() < 1e-9);
        assert_eq!(hold, Some(1.2));
        assert!((last + hold.unwrap() - 2.0).abs() < 1e-9);
        assert!(
            final_frame_measurement(br#"{"frames":[]}"#, 5.0)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn duration_tags_are_hints_and_packet_end_excludes_longer_audio() {
        assert_eq!(duration_tag_seconds("00:00:02.500000000"), Some(2.5));
        for value in ["2.5", "00:60:00", "00:00:NaN", "00:00:-1", "00:00:01:extra"] {
            assert_eq!(duration_tag_seconds(value), None);
        }
        let bytes=serde_json::to_vec(&serde_json::json!({"frames":[{"best_effort_timestamp_time":"1.966666667","duration_time":"0.033333333"}]})).unwrap();
        let (last, hold) = final_frame_measurement(&bytes, 0.0).unwrap().unwrap();
        assert!((last + hold.unwrap() - 2.0).abs() < 1e-9);
    }
    #[test]
    fn shared_video_settings_reject_invalid_values_before_source_access() {
        let mut o = VideoOptions::default();
        for speed in [f64::NAN, 0.0, 4.25, 1.1] {
            o.speed = speed;
            assert!(validate_video(&o).is_err());
        }
        o.speed = 1.0;
        o.scale_percent = 99;
        assert!(validate_video(&o).is_err());
        o.scale_percent = 100;
        o.rotation = 45;
        assert!(validate_video(&o).is_err());
        o.rotation = 0;
        o.crop_x = 101;
        assert!(validate_video(&o).is_err());
        o.crop_x = 50;
        o.fps = 25;
        assert!(validate_video(&o).is_err());
        o.fps = 30;
        o.end = Some(0.01);
        o.start = Some(0.0);
        assert!(validate_video(&o).is_err());
        assert!(
            validate_frames(&FrameOptions {
                mode: FrameMode::Many { count: 301 },
                format: FrameFormat::Png
            })
            .is_err()
        );
        assert!(
            validate_frames(&FrameOptions {
                mode: FrameMode::Sheet {
                    count: 12,
                    columns: 0
                },
                format: FrameFormat::Png
            })
            .is_err()
        );
        assert!(
            validate_frames(&FrameOptions {
                mode: FrameMode::Current {
                    seconds: f64::INFINITY
                },
                format: FrameFormat::Png
            })
            .is_err()
        );
    }
    #[test]
    fn crop_rotation_and_scaling_predict_final_geometry() {
        let source = info(192, 128, 2.0);
        let o = VideoOptions {
            crop: VideoCrop::Portrait9x16,
            crop_x: 100,
            rotation: 90,
            flip_horizontal: true,
            scale_percent: 50,
            speed: 2.0,
            ..Default::default()
        };
        let (filter, w, h) = geometry(&source, &o).unwrap();
        assert_eq!((w, h), (64, 36));
        assert!(filter.contains("crop=72:128:120:0:exact=1,transpose=clock,hflip,scale=64:36"));
        let summary = video_summary(&source, &o).unwrap();
        assert_eq!(summary.output_duration, 1.0);
        assert_eq!((summary.width, summary.height), (64, 36));
    }
    #[test]
    fn sar_normalizes_before_source_rotation_and_source_start_time_is_retained() {
        let value = serde_json::json!({"format":{"duration":"2"},"streams":[{"index":0,"codec_type":"video","width":192,"height":128,"sample_aspect_ratio":"2:1","start_time":"0.5","side_data_list":[{"rotation":90}]}]});
        let source = parse_info(
            PathBuf::from("/synthetic/rotated.mp4"),
            100,
            &serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();
        assert_eq!(display_size(&source).unwrap(), (128, 384));
        assert_eq!(source.streams[0].start_time, Some(0.5));
        let mut unsupported = source;
        unsupported.streams[0].rotation = Some(35.0);
        assert!(video_summary(&unsupported, &VideoOptions::default()).is_err());
    }
    #[test]
    fn tiny_whole_sources_are_preserved_but_explicit_ranges_have_minimum() {
        let source = info(32, 24, 0.02);
        assert_eq!(
            video_summary(&source, &VideoOptions::default())
                .unwrap()
                .output_duration,
            0.02
        );
        let selected = VideoOptions {
            start: Some(0.0),
            end: Some(0.02),
            ..Default::default()
        };
        assert!(video_summary(&source, &selected).is_err());
        assert!(
            video_summary(
                &info(32, 24, MAX_DURATION),
                &VideoOptions {
                    speed: 0.25,
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    #[test]
    fn sheet_three_hundred_frames_stays_inside_budget_for_all_column_counts() {
        for columns in 1..=10 {
            for (w, h) in [(192, 128), (32, 24), (8192, 2), (2, 8192)] {
                let (tw, th, sw, sh) = sheet_geometry(w, h, 300, columns, 4096).unwrap();
                assert!(tw >= 1 && th >= 1 && tw <= w && th <= h);
                assert!(sw <= 4096 && sh <= 4096 && u64::from(sw) * u64::from(sh) <= 16_777_216);
            }
        }
        assert_eq!(
            sheet_geometry(96, 64, 4, 2, 4096).unwrap(),
            (96, 64, 216, 152)
        );
    }
    #[test]
    fn frame_sampling_has_requested_count_excludes_eof_and_cancel_precedes_probe() {
        let source = info(32, 24, 2.0);
        let times = frame_times(&source, FrameMode::Many { count: 300 }).unwrap();
        assert_eq!(times.len(), 300);
        assert_eq!(times[0], 0.0);
        assert!(times[299] < 2.0);
        assert!((times[299] - 299.0 / 150.0).abs() < 1e-12);
        assert!(frame_times(&source, FrameMode::Current { seconds: 2.0 }).is_err());
        assert!(
            frames_thumbnail(
                Path::new("/missing/source.mp4"),
                &FrameOptions::default(),
                &AtomicBool::new(true)
            )
            .unwrap_err()
            .contains("cancelled")
        );
        assert!(
            transformed_thumbnail(
                Path::new("/missing/source.mp4"),
                &VideoOptions::default(),
                0.0,
                &AtomicBool::new(true)
            )
            .unwrap_err()
            .contains("cancelled")
        );
    }
}
