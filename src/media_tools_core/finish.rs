//! File-backed audio finishing with original, explicit sample-clock semantics.
//! Reverse operates on sample frames, never individual interleaved channels.
//! Silence detection uses the maximum absolute channel value per frame; quiet
//! means strictly below the threshold. No gain, fades or hidden crossfades.
use super::{
    MediaInfo, MediaStream, Report, WavEncoding, WorkDir, cancelled, command, destination, input,
    probe, process, publish, selected_audio,
};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const MAX_SPOOL_BYTES: u64 = 256 * 1024 * 1024;
const MAX_OUTPUT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_REGIONS: usize = 1_000_000;
const BLOCK_FRAMES: u64 = 4096;
const TIME_LIMIT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FinishKind {
    Reverse,
    RemoveSilence,
}

#[derive(Clone, Debug, Serialize)]
pub struct SilenceOptions {
    pub threshold_dbfs: f64,
    pub minimum_ms: u32,
    pub padding_ms: u32,
}

impl Default for SilenceOptions {
    fn default() -> Self {
        Self {
            threshold_dbfs: -40.0,
            minimum_ms: 250,
            padding_ms: 50,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FinishRequest {
    pub kind: FinishKind,
    pub source: PathBuf,
    pub output: PathBuf,
    pub stream_index: Option<u32>,
    pub wav_encoding: WavEncoding,
    pub silence: SilenceOptions,
}

pub fn validate_finish(request: &FinishRequest) -> Result<(), String> {
    if !request.source.is_absolute() {
        return Err("Choose an absolute source file path.".into());
    }
    if !request.output.is_absolute()
        || !request
            .output
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.eq_ignore_ascii_case("wav"))
    {
        return Err("Choose an absolute new .wav output path.".into());
    }
    if request.kind == FinishKind::RemoveSilence {
        let options = &request.silence;
        if !options.threshold_dbfs.is_finite()
            || !(-80.0..=-10.0).contains(&options.threshold_dbfs)
            || options.threshold_dbfs.fract() != 0.0
            || !(10..=10_000).contains(&options.minimum_ms)
            || options.padding_ms > 1000
        {
            return Err("Use an integer threshold from −80 to −10 dBFS, a minimum pause of 10–10,000 ms, and padding of 0–1,000 ms.".into());
        }
    }
    Ok(())
}

fn checkpoint(started: Instant, cancel: &AtomicBool) -> Result<(), String> {
    cancelled(cancel)?;
    if started.elapsed() >= TIME_LIMIT {
        return Err("Audio finishing exceeded two minutes; no output was published.".into());
    }
    Ok(())
}

fn remaining(started: Instant, cancel: &AtomicBool) -> Result<Duration, String> {
    checkpoint(started, cancel)?;
    TIME_LIMIT
        .checked_sub(started.elapsed())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| "Audio finishing exceeded two minutes.".into())
}

fn private_file(path: &Path) -> Result<File, String> {
    let mut open = OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    open.open(path)
        .map_err(|e| format!("Cannot create private audio staging: {e}"))
}

fn milliseconds_frames(rate: u32, milliseconds: u32) -> Result<u64, String> {
    u64::from(rate)
        .checked_mul(u64::from(milliseconds))
        .map(|product| product.div_ceil(1000))
        .ok_or_else(|| "Audio timing overflowed.".into())
}

struct Detector {
    threshold: f64,
    minimum: u64,
    padding: u64,
    frames: u64,
    quiet_start: Option<u64>,
    any_activity: bool,
    removals: Vec<Range<u64>>,
}

impl Detector {
    fn new(rate: u32, options: &SilenceOptions) -> Result<Self, String> {
        Ok(Self {
            threshold: 10.0_f64.powf(options.threshold_dbfs / 20.0),
            minimum: milliseconds_frames(rate, options.minimum_ms)?,
            padding: milliseconds_frames(rate, options.padding_ms)?,
            frames: 0,
            quiet_start: None,
            any_activity: false,
            removals: Vec::new(),
        })
    }

    fn frame(&mut self, peak: f64) -> Result<(), String> {
        if peak < self.threshold {
            if self.quiet_start.is_none() {
                self.quiet_start = Some(self.frames);
            }
        } else {
            self.any_activity = true;
            if let Some(start) = self.quiet_start.take() {
                self.close_run(start, self.frames, false)?;
            }
        }
        self.frames = self
            .frames
            .checked_add(1)
            .ok_or("Frame count overflowed.")?;
        Ok(())
    }

    fn close_run(&mut self, start: u64, end: u64, trailing: bool) -> Result<(), String> {
        if end.saturating_sub(start) < self.minimum {
            return Ok(());
        }
        let from = if start == 0 {
            0
        } else {
            start.saturating_add(self.padding).min(end)
        };
        let to = if trailing {
            end
        } else {
            end.saturating_sub(self.padding).max(start)
        };
        if from < to {
            if self.removals.len() >= MAX_REGIONS {
                return Err("Audio contains too many silence regions.".into());
            }
            self.removals.push(from..to);
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<Range<u64>>, String> {
        if !self.any_activity {
            return Err(
                "No audio remains: the entire stream is below the silence threshold.".into(),
            );
        }
        if let Some(start) = self.quiet_start.take() {
            self.close_run(start, self.frames, true)?;
        }
        Ok(self.removals)
    }
}

struct Spool {
    path: PathBuf,
    frames: u64,
    rate: u32,
    channels: u32,
    removals: Vec<Range<u64>>,
    source_stream: MediaStream,
}

fn decode_spool(
    request: &FinishRequest,
    work: &WorkDir,
    started: Instant,
    cancel: &AtomicBool,
) -> Result<Spool, String> {
    checkpoint(started, cancel)?;
    let info = probe(&request.source, cancel)?;
    checkpoint(started, cancel)?;
    let index = selected_audio(&info, request.stream_index)?;
    let stream = info
        .streams
        .iter()
        .find(|stream| stream.index == index)
        .ok_or("The selected audio stream is unavailable.")?
        .clone();
    let rate = stream
        .sample_rate
        .filter(|rate| (8000..=192_000).contains(rate))
        .ok_or("Audio finishing supports sample rates from 8 to 192 kHz.")?;
    let channels = stream
        .channels
        .filter(|channels| (1..=8).contains(channels))
        .ok_or("Audio finishing supports 1–8 channels.")?;
    let mut detector = if request.kind == FinishKind::RemoveSilence {
        Some(Detector::new(rate, &request.silence)?)
    } else {
        None
    };
    let path = work.0.join("decoded.f32le");
    let mut writer = BufWriter::with_capacity(32 * 1024, private_file(&path)?);
    let mut samples_seen = 0_u64;
    let mut frame_peak = 0.0_f64;
    let mut frame_channel = 0_u32;
    let mut cmd = command("ffmpeg")?;
    cmd.args([
        "-nostdin",
        "-v",
        "error",
        "-threads",
        "1",
        "-filter_threads",
        "1",
    ]);
    input(&mut cmd, &info.path);
    cmd.arg("-map").arg(format!("0:{index}")).args([
        "-vn",
        "-sn",
        "-dn",
        "-c:a",
        "pcm_f32le",
        "-threads",
        "1",
        "-f",
        "f32le",
        "pipe:1",
    ]);
    process::stream_pcm(
        &mut cmd,
        cancel,
        remaining(started, cancel)?,
        MAX_SPOOL_BYTES / 4,
        |samples| {
            checkpoint(started, cancel)?;
            let new_count = samples_seen
                .checked_add(samples.len() as u64)
                .ok_or("Decoded sample count overflowed.")?;
            if new_count > MAX_SPOOL_BYTES / 4 {
                return Err("Decoded audio exceeds the 256 MiB finishing limit.".into());
            }
            for &sample in samples {
                if !sample.is_finite() {
                    return Err("Audio contains nonfinite samples.".into());
                }
                writer
                    .write_all(&sample.to_le_bytes())
                    .map_err(|e| format!("Cannot spool decoded audio: {e}"))?;
                frame_peak = frame_peak.max(f64::from(sample.abs()));
                frame_channel += 1;
                if frame_channel == channels {
                    if let Some(detector) = &mut detector {
                        detector.frame(frame_peak)?;
                    }
                    frame_channel = 0;
                    frame_peak = 0.0;
                }
            }
            samples_seen = new_count;
            Ok(())
        },
    )?;
    checkpoint(started, cancel)?;
    if samples_seen == 0 || frame_channel != 0 {
        return Err("Audio contains no complete sample frames or ends in a partial frame.".into());
    }
    writer
        .flush()
        .map_err(|e| format!("Cannot finish audio spool: {e}"))?;
    drop(writer);
    if fs::metadata(&path).map_err(|e| e.to_string())?.len() != samples_seen * 4 {
        return Err("Decoded audio spool is incomplete.".into());
    }
    let removals = match detector {
        Some(detector) => detector.finish()?,
        None => Vec::new(),
    };
    Ok(Spool {
        path,
        frames: samples_seen / u64::from(channels),
        rate,
        channels,
        removals,
        source_stream: stream,
    })
}

fn output_size(frames: u64, channels: u32, encoding: WavEncoding) -> Result<u64, String> {
    let data = frames
        .checked_mul(u64::from(channels))
        .and_then(|samples| samples.checked_mul(u64::from(encoding.bytes_per_sample())))
        .ok_or("Finished audio size overflowed.")?;
    let header = if encoding == WavEncoding::Float32 {
        56
    } else {
        44
    };
    let size = data
        .checked_add(header + data % 2)
        .ok_or("Finished WAV size overflowed.")?;
    if frames == 0 || size > MAX_OUTPUT_BYTES {
        return Err("Finished audio must be nonempty and at most 256 MiB.".into());
    }
    Ok(size)
}

fn write_header(
    writer: &mut impl Write,
    frames: u64,
    rate: u32,
    channels: u32,
    encoding: WavEncoding,
) -> Result<(), String> {
    let size = output_size(frames, channels, encoding)?;
    let width = encoding.bytes_per_sample();
    let data = u32::try_from(frames * u64::from(channels) * u64::from(width))
        .map_err(|_| "WAV data exceeds RIFF bounds.")?;
    let float = encoding == WavEncoding::Float32;
    let mut header = Vec::with_capacity(56);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(
        &u32::try_from(size - 8)
            .map_err(|_| "RIFF size overflow.")?
            .to_le_bytes(),
    );
    header.extend_from_slice(b"WAVEfmt ");
    header.extend_from_slice(&16_u32.to_le_bytes());
    header.extend_from_slice(&(if float { 3_u16 } else { 1_u16 }).to_le_bytes());
    header.extend_from_slice(&(channels as u16).to_le_bytes());
    header.extend_from_slice(&rate.to_le_bytes());
    header.extend_from_slice(&(rate * channels * width).to_le_bytes());
    header.extend_from_slice(&((channels * width) as u16).to_le_bytes());
    header.extend_from_slice(&((width * 8) as u16).to_le_bytes());
    if float {
        header.extend_from_slice(b"fact");
        header.extend_from_slice(&4_u32.to_le_bytes());
        header.extend_from_slice(
            &u32::try_from(frames)
                .map_err(|_| "WAV frame count overflow.")?
                .to_le_bytes(),
        );
    }
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data.to_le_bytes());
    writer
        .write_all(&header)
        .map_err(|e| format!("Cannot write WAV header: {e}"))
}

fn encode_frame(
    frame: &[u8],
    encoding: WavEncoding,
    writer: &mut impl Write,
) -> Result<(), String> {
    if frame.len() % 4 != 0 {
        return Err("Private audio spool contains a partial sample.".into());
    }
    for bytes in frame.chunks_exact(4) {
        let sample = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if !sample.is_finite() {
            return Err("Private audio spool contains nonfinite samples.".into());
        }
        let value = f64::from(sample);
        match encoding {
            WavEncoding::Pcm16 => writer.write_all(
                &(value.mul_add(32768.0, 0.0).round().clamp(-32768.0, 32767.0) as i16)
                    .to_le_bytes(),
            ),
            WavEncoding::Pcm24 => writer.write_all(
                &(value
                    .mul_add(8388608.0, 0.0)
                    .round()
                    .clamp(-8388608.0, 8388607.0) as i32)
                    .to_le_bytes()[..3],
            ),
            WavEncoding::Float32 => writer.write_all(bytes),
        }
        .map_err(|e| format!("Cannot write finished samples: {e}"))?;
    }
    Ok(())
}

struct Copier<'a> {
    reader: File,
    writer: &'a mut BufWriter<File>,
    frame_bytes: u64,
    encoding: WavEncoding,
    started: Instant,
    cancel: &'a AtomicBool,
    buffer: Vec<u8>,
}

impl Copier<'_> {
    fn range(&mut self, range: Range<u64>, reverse: bool) -> Result<(), String> {
        if range.start > range.end {
            return Err("Invalid retained audio interval.".into());
        }
        let mut left = range.start;
        let mut right = range.end;
        while left < right {
            checkpoint(self.started, self.cancel)?;
            let count = (right - left).min(BLOCK_FRAMES);
            let from = if reverse { right - count } else { left };
            let offset = from
                .checked_mul(self.frame_bytes)
                .ok_or("Spool offset overflowed.")?;
            self.reader
                .seek(SeekFrom::Start(offset))
                .map_err(|e| format!("Cannot seek audio spool: {e}"))?;
            self.buffer.resize((count * self.frame_bytes) as usize, 0);
            self.reader
                .read_exact(&mut self.buffer)
                .map_err(|e| format!("Cannot read audio spool: {e}"))?;
            let chunks = self.buffer.chunks_exact(self.frame_bytes as usize);
            if reverse {
                for frame in chunks.rev() {
                    encode_frame(frame, self.encoding, self.writer)?;
                }
                right = from;
            } else {
                for frame in chunks {
                    encode_frame(frame, self.encoding, self.writer)?;
                }
                left += count;
            }
        }
        Ok(())
    }
}

pub fn finish(request: &FinishRequest, cancel: &AtomicBool) -> Result<Report, String> {
    finish_impl(request, cancel, false)
}

pub fn finish_preview(request: &FinishRequest, cancel: &AtomicBool) -> Result<Report, String> {
    finish_impl(request, cancel, true)
}

fn finish_impl(
    request: &FinishRequest,
    cancel: &AtomicBool,
    preview: bool,
) -> Result<Report, String> {
    let started = Instant::now();
    validate_finish(request)?;
    checkpoint(started, cancel)?;
    let output = destination(&request.output)?;
    let work = WorkDir::create(output.parent().ok_or("Choose an output folder.")?)?;
    let spool = decode_spool(request, &work, started, cancel)?;
    let removed = spool.removals.iter().try_fold(0_u64, |total, range| {
        total
            .checked_add(range.end - range.start)
            .ok_or("Removed duration overflowed.")
    })?;
    let full_frames = spool
        .frames
        .checked_sub(removed)
        .ok_or("Invalid removed duration.")?;
    let frames = if preview {
        full_frames.min(u64::from(spool.rate) * 30)
    } else {
        full_frames
    };
    let size = output_size(frames, spool.channels, request.wav_encoding)?;
    let staged = work.0.join("finished.wav");
    let mut writer = BufWriter::with_capacity(32 * 1024, private_file(&staged)?);
    write_header(
        &mut writer,
        frames,
        spool.rate,
        spool.channels,
        request.wav_encoding,
    )?;
    {
        let mut copier = Copier {
            reader: File::open(&spool.path).map_err(|e| format!("Cannot open audio spool: {e}"))?,
            writer: &mut writer,
            frame_bytes: u64::from(spool.channels) * 4,
            encoding: request.wav_encoding,
            started,
            cancel,
            buffer: Vec::with_capacity(BLOCK_FRAMES as usize * spool.channels as usize * 4),
        };
        if request.kind == FinishKind::Reverse {
            copier.range(spool.frames - frames..spool.frames, true)?;
        } else {
            let mut source_start = 0;
            let mut still_needed = frames;
            for cut in &spool.removals {
                checkpoint(started, cancel)?;
                let count = (cut.start - source_start).min(still_needed);
                copier.range(source_start..source_start + count, false)?;
                still_needed -= count;
                source_start = cut.end;
                if still_needed == 0 {
                    break;
                }
            }
            if still_needed != 0 {
                let end = source_start
                    .checked_add(still_needed)
                    .ok_or("Retained range overflowed.")?;
                if end > spool.frames {
                    return Err("Retained audio is incomplete.".into());
                }
                copier.range(source_start..end, false)?;
            }
        }
    }
    let data_bytes =
        frames * u64::from(spool.channels) * u64::from(request.wav_encoding.bytes_per_sample());
    if data_bytes % 2 != 0 {
        writer.write_all(&[0]).map_err(|e| e.to_string())?;
    }
    checkpoint(started, cancel)?;
    writer
        .flush()
        .map_err(|e| format!("Cannot finish WAV output: {e}"))?;
    drop(writer);
    if fs::metadata(&staged).map_err(|e| e.to_string())?.len() != size {
        return Err("Finished WAV length is inconsistent; no output was published.".into());
    }
    let duration = frames as f64 / f64::from(spool.rate);
    let mut stream = spool.source_stream;
    stream.index = 0;
    stream.kind = "audio".into();
    stream.codec = match request.wav_encoding {
        WavEncoding::Pcm16 => "pcm_s16le",
        WavEncoding::Pcm24 => "pcm_s24le",
        WavEncoding::Float32 => "pcm_f32le",
    }
    .into();
    stream.duration = Some(duration);
    stream.start_time = Some(0.0);
    stream.sample_format = Some(
        match request.wav_encoding {
            WavEncoding::Pcm16 => "s16",
            WavEncoding::Pcm24 => "s32",
            WavEncoding::Float32 => "flt",
        }
        .into(),
    );
    stream.bits_per_sample = Some(request.wav_encoding.bytes_per_sample() * 8);
    stream.bits_per_raw_sample = stream.bits_per_sample;
    let bit_rate = u64::from(spool.rate)
        * u64::from(spool.channels)
        * u64::from(request.wav_encoding.bytes_per_sample())
        * 8;
    stream.bit_rate = Some(bit_rate);
    // Output has no copied source metadata or image properties.
    stream.tags.clear();
    stream.width = None;
    stream.height = None;
    stream.display_width = None;
    stream.display_height = None;
    stream.rotation = None;
    stream.fps = None;
    stream.channel_layout = match spool.channels {
        1 => Some("mono".into()),
        2 => Some("stereo".into()),
        // This simple WAV header preserves channel order/count, not a speaker
        // mask. Do not report source-only multichannel layout metadata as if
        // it had been encoded into the new file.
        _ => None,
    };
    let tags = BTreeMap::from([
        (
            "original_duration_seconds".into(),
            (spool.frames as f64 / f64::from(spool.rate)).to_string(),
        ),
        ("output_duration_seconds".into(), duration.to_string()),
        (
            "full_output_duration_seconds".into(),
            (full_frames as f64 / f64::from(spool.rate)).to_string(),
        ),
        (
            "removed_seconds".into(),
            (removed as f64 / f64::from(spool.rate)).to_string(),
        ),
        ("removed_regions".into(), spool.removals.len().to_string()),
    ]);
    let info = MediaInfo {
        path: output.clone(),
        size_bytes: size,
        duration,
        container: "wav".into(),
        bit_rate: Some(bit_rate),
        streams: vec![stream],
        tags,
        metadata_truncated: false,
    };
    checkpoint(started, cancel)?;
    publish(&staged, &output, cancel)?;
    let mut warnings =
        vec!["Finishing uses a private decoded-audio spool limited to 256 MiB.".into()];
    if request.kind == FinishKind::RemoveSilence {
        warnings.push("Exact cuts preserve retained samples; abrupt boundaries may click. No fades or gain are applied.".into());
    }
    Ok(Report {
        output,
        info,
        source_count: 1,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_copies_complete_stereo_frames_and_tail_prefix() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let source = work.0.join("source.f32le");
        let output = work.0.join("output.f32le");
        let values = [1.0_f32, 10.0, 2.0, 20.0, 3.0, 30.0, 4.0, 40.0, 5.0, 50.0];
        let source_bytes: Vec<u8> = values.into_iter().flat_map(f32::to_le_bytes).collect();
        fs::write(&source, &source_bytes).unwrap();
        let mut writer = BufWriter::new(private_file(&output).unwrap());
        let cancel = AtomicBool::new(false);
        {
            let mut copier = Copier {
                reader: File::open(&source).unwrap(),
                writer: &mut writer,
                frame_bytes: 8,
                encoding: WavEncoding::Float32,
                started: Instant::now(),
                cancel: &cancel,
                buffer: Vec::new(),
            };
            copier.range(2..5, true).unwrap();
        }
        writer.flush().unwrap();
        assert_eq!(
            fs::read(&output).unwrap(),
            [5.0_f32, 50.0, 4.0, 40.0, 3.0, 30.0]
                .into_iter()
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>()
        );
        assert_eq!(fs::read(&source).unwrap(), source_bytes);
    }

    #[test]
    fn silence_padding_and_minimum_follow_sample_clock() {
        assert_eq!(milliseconds_frames(44_100, 1).unwrap(), 45);
        let mut detector = Detector {
            threshold: 0.5,
            minimum: 3,
            padding: 1,
            frames: 0,
            quiet_start: None,
            any_activity: false,
            removals: Vec::new(),
        };
        for peak in [0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.8, 0.0, 0.0, 0.0] {
            detector.frame(peak).unwrap();
        }
        assert_eq!(detector.finish().unwrap(), vec![0..2, 5..7, 10..12]);
    }

    #[test]
    fn silence_short_runs_and_overlapping_padding_keep_samples() {
        let mut detector = Detector {
            threshold: 0.5,
            minimum: 3,
            padding: 2,
            frames: 0,
            quiet_start: None,
            any_activity: false,
            removals: Vec::new(),
        };
        for peak in [0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0] {
            detector.frame(peak).unwrap();
        }
        assert!(detector.finish().unwrap().is_empty());
        let mut quiet = Detector::new(48_000, &SilenceOptions::default()).unwrap();
        quiet.frame(0.0).unwrap();
        assert!(quiet.finish().unwrap_err().contains("No audio remains"));
    }

    #[test]
    fn finish_float_headroom_and_integer_quantization_are_explicit() {
        let frame: Vec<u8> = [1.25_f32, -1.5, 0.25]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let mut bytes = Vec::new();
        encode_frame(&frame, WavEncoding::Float32, &mut bytes).unwrap();
        assert_eq!(bytes, frame);
        bytes.clear();
        encode_frame(&frame, WavEncoding::Pcm16, &mut bytes).unwrap();
        assert_eq!(
            bytes,
            [32767_i16, -32768, 8192]
                .into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>()
        );
        assert!(
            encode_frame(
                &f32::NAN.to_le_bytes(),
                WavEncoding::Float32,
                &mut Vec::new()
            )
            .is_err()
        );
        assert!(encode_frame(&[1, 2, 3], WavEncoding::Pcm16, &mut Vec::new()).is_err());
    }

    #[test]
    fn finish_headers_include_float_fact_and_odd_pcm_padding() {
        let mut bytes = Vec::new();
        write_header(&mut bytes, 3, 44_100, 1, WavEncoding::Float32).unwrap();
        assert_eq!(bytes.len(), 56);
        assert_eq!(&bytes[36..40], b"fact");
        assert_eq!(&bytes[44..48], &3_u32.to_le_bytes());
        assert_eq!(output_size(1, 1, WavEncoding::Pcm24).unwrap(), 48);
        assert!(output_size(u64::MAX, 8, WavEncoding::Float32).is_err());
    }

    #[test]
    fn finish_validation_and_cancellation_precede_file_access() {
        let mut request = FinishRequest {
            kind: FinishKind::RemoveSilence,
            source: PathBuf::from("/no-source.wav"),
            output: PathBuf::from("/no-folder/result.wav"),
            stream_index: None,
            wav_encoding: WavEncoding::Pcm16,
            silence: SilenceOptions::default(),
        };
        for value in [f64::NAN, -80.1, -40.5, -9.0] {
            request.silence.threshold_dbfs = value;
            assert!(validate_finish(&request).is_err());
        }
        request.silence = SilenceOptions::default();
        assert!(
            finish(&request, &AtomicBool::new(true))
                .unwrap_err()
                .to_lowercase()
                .contains("cancel")
        );
        assert!(checkpoint(Instant::now() - TIME_LIMIT, &AtomicBool::new(false)).is_err());
    }
}
