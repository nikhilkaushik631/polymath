//! Original, source-free signal synthesis. No subprocess or audio device access.
//!
//! Output is 48 kHz PCM16, mono except binaural stereo. Non-sine tones use a
//! finite Fourier series with Fejer weights: H=min(64,ceil(Nyquist/f)-1),
//! coefficient k multiplied by 1-k/(H+1). This is a bounded, band-limited
//! approximation, not a claim of matching another generator's oscillator.
//! Synthesis works in 4096-frame chunks and publishes only a completed new file.
use super::{MediaInfo, MediaStream, Report, WorkDir, cancelled, destination, publish};
use serde::Serialize;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

#[path = "noise.rs"]
mod noise;
pub use noise::NoiseColor;
use noise::NoiseSignal;

pub const GENERATOR_SAMPLE_RATE: u32 = 48_000;
const CHUNK_FRAMES: u64 = 4096;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RENDER_TIME: Duration = Duration::from_secs(120);
const RAMP_FRAMES: f64 = 240.0;
const DTMF_TONE_FRAMES: u64 = 5760;
const DTMF_SLOT_FRAMES: u64 = 8640;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GeneratorKind {
    Tone,
    Binaural,
    Dtmf,
    Sweep,
    Metronome,
    Noise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GeneratorWaveform {
    Sine,
    Square,
    Sawtooth,
    Triangle,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneratorOptions {
    pub frequency_hz: f64,
    pub waveform: GeneratorWaveform,
    pub beat_hz: f64,
    pub sweep_start_hz: f64,
    pub sweep_end_hz: f64,
    pub bpm: u16,
    pub beats_per_bar: u8,
    pub digits: String,
    pub duration_seconds: f64,
    pub volume_percent: u8,
    pub noise_color: NoiseColor,
    pub noise_seed: u64,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            frequency_hz: 440.0,
            waveform: GeneratorWaveform::Sine,
            beat_hz: 10.0,
            sweep_start_hz: 20.0,
            sweep_end_hz: 20_000.0,
            bpm: 120,
            beats_per_bar: 4,
            digits: "555-0123".into(),
            duration_seconds: 10.0,
            volume_percent: 30,
            noise_color: NoiseColor::White,
            noise_seed: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GenerateRequest {
    pub kind: GeneratorKind,
    pub output: PathBuf,
    pub options: GeneratorOptions,
    /// A prefix cap, not a change to the signal's full-duration timing/envelope.
    /// None exports the whole signal; Some must be positive and at most 30 s.
    pub preview_seconds: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GeneratorSummary {
    pub duration_seconds: f64,
    pub frames: u64,
    pub sample_rate: u32,
    pub channels: u32,
    pub output_bytes: u64,
}

fn frequency(value: f64) -> Result<(), String> {
    if !value.is_finite() || !(1.0..=22_000.0).contains(&value) {
        return Err("Frequency must be between 1 and 22,000 Hz.".into());
    }
    Ok(())
}

fn summary(frames: u64, channels: u32) -> Result<GeneratorSummary, String> {
    let bytes = frames
        .checked_mul(u64::from(channels))
        .and_then(|n| n.checked_mul(2))
        .and_then(|n| n.checked_add(44))
        .ok_or("Generated audio size overflowed.")?;
    if frames == 0 || !(1..=2).contains(&channels) || bytes > MAX_BYTES {
        return Err("Generated audio must be nonempty and at most 64 MiB.".into());
    }
    Ok(GeneratorSummary {
        duration_seconds: frames as f64 / f64::from(GENERATOR_SAMPLE_RATE),
        frames,
        sample_rate: GENERATOR_SAMPLE_RATE,
        channels,
        output_bytes: bytes,
    })
}

/// Validate the applicable controls and describe the complete signal.
/// Unused controls are deliberately ignored when switching between tools.
pub fn generator_summary(
    kind: GeneratorKind,
    options: &GeneratorOptions,
) -> Result<GeneratorSummary, String> {
    if !(1..=100).contains(&options.volume_percent) {
        return Err("Volume must be between 1% and 100%.".into());
    }
    match kind {
        GeneratorKind::Tone => frequency(options.frequency_hz)?,
        GeneratorKind::Binaural => {
            frequency(options.frequency_hz)?;
            if !options.beat_hz.is_finite()
                || !(1.0..=40.0).contains(&options.beat_hz)
                || (options.beat_hz * 2.0 - (options.beat_hz * 2.0).round()).abs() > 1e-9
            {
                return Err("Beat offset must be 1–40 Hz in half-Hz steps.".into());
            }
            if options.frequency_hz + options.beat_hz >= f64::from(GENERATOR_SAMPLE_RATE) / 2.0 {
                return Err("Both ear frequencies must stay below 24,000 Hz.".into());
            }
        }
        GeneratorKind::Sweep => {
            frequency(options.sweep_start_hz)?;
            frequency(options.sweep_end_hz)?;
        }
        GeneratorKind::Metronome => {
            if !(30..=260).contains(&options.bpm) || !(2..=7).contains(&options.beats_per_bar) {
                return Err("Tempo must be 30–260 BPM with 2–7 beats per bar.".into());
            }
        }
        GeneratorKind::Noise => {}
        GeneratorKind::Dtmf => {
            if options.digits.is_empty()
                || options.digits.len() > 1024
                || !options.digits.is_ascii()
            {
                return Err(
                    "Enter 1–1024 ASCII characters; other characters are not supported.".into(),
                );
            }
            // Each key has 120 ms of tone and 60 ms of silence, including the
            // final key. Non-key ASCII is an entire 180 ms silent slot.
            let frames = (options.digits.len() as u64)
                .checked_mul(DTMF_SLOT_FRAMES)
                .ok_or("DTMF duration overflowed.")?;
            return summary(frames, 1);
        }
    }
    if !options.duration_seconds.is_finite() || !(1.0..=300.0).contains(&options.duration_seconds) {
        return Err("Saved duration must be between 1 and 300 seconds.".into());
    }
    let frames = (options.duration_seconds * f64::from(GENERATOR_SAMPLE_RATE)).round() as u64;
    summary(
        frames,
        if kind == GeneratorKind::Binaural {
            2
        } else {
            1
        },
    )
}

/// Validate without touching the filesystem. The returned summary describes
/// actual output, including a preview prefix when requested.
pub fn validate_generate(request: &GenerateRequest) -> Result<GeneratorSummary, String> {
    let full = generator_summary(request.kind, &request.options)?;
    if !request.output.is_absolute()
        || !request
            .output
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.eq_ignore_ascii_case("wav"))
    {
        return Err("Choose an absolute new .wav output path.".into());
    }
    if let Some(seconds) = request.preview_seconds {
        if !seconds.is_finite() || seconds <= 0.0 || seconds > 30.0 {
            return Err("Preview duration must be positive and at most 30 seconds.".into());
        }
        let frames = (seconds * f64::from(GENERATOR_SAMPLE_RATE)).round() as u64;
        return summary(full.frames.min(frames), full.channels);
    }
    Ok(full)
}

fn envelope(frame: u64, full_frames: u64) -> f64 {
    (frame as f64 / RAMP_FRAMES)
        .min(full_frames.saturating_sub(frame.saturating_add(1)) as f64 / RAMP_FRAMES)
        .clamp(0.0, 1.0)
}

fn pcm16(value: f64) -> i16 {
    (value.clamp(-1.0, 1.0) * f64::from(i16::MAX)).round() as i16
}

struct Partial {
    harmonic: u32,
    coefficient: f64,
    sine: f64,
    cosine: f64,
    step_sine: f64,
    step_cosine: f64,
}

/// One bounded period of the Fejer-limited series. Linear interpolation makes
/// per-frame work constant rather than proportional to the harmonic count.
/// At most 64 harmonics and 65536 points bound interpolation error below one
/// PCM16 quantization step; this approximates the series, not an ideal edge.
struct Oscillator {
    frequency: f64,
    table: Vec<f64>,
}

impl Oscillator {
    const TABLE_LEN: usize = 65_536;

    fn new(frequency: f64, shape: GeneratorWaveform, cancel: &AtomicBool) -> Result<Self, String> {
        cancelled(cancel)?;
        if shape == GeneratorWaveform::Sine {
            return Ok(Self {
                frequency,
                table: Vec::new(),
            });
        }
        let maximum = ((f64::from(GENERATOR_SAMPLE_RATE) / (2.0 * frequency)).ceil() as u32)
            .saturating_sub(1)
            .min(64);
        let mut partials = Vec::with_capacity(maximum as usize);
        for harmonic in 1..=maximum {
            let k = f64::from(harmonic);
            let weight = 1.0 - k / f64::from(maximum + 1);
            let coefficient = match shape {
                GeneratorWaveform::Sine => continue,
                GeneratorWaveform::Square if harmonic % 2 == 1 => 4.0 / (PI * k) * weight,
                GeneratorWaveform::Square => continue,
                GeneratorWaveform::Sawtooth => -2.0 / (PI * k) * weight,
                GeneratorWaveform::Triangle if harmonic % 2 == 1 => {
                    -8.0 / (PI * PI * k * k) * weight
                }
                GeneratorWaveform::Triangle => continue,
            };
            let (step_sine, step_cosine) = (TAU * k / Self::TABLE_LEN as f64).sin_cos();
            partials.push(Partial {
                harmonic,
                coefficient,
                sine: 0.0,
                cosine: 1.0,
                step_sine,
                step_cosine,
            });
        }
        let cosine_signal = shape == GeneratorWaveform::Triangle;
        let mut table = Vec::with_capacity(Self::TABLE_LEN);
        for point in 0..Self::TABLE_LEN {
            if point % CHUNK_FRAMES as usize == 0 {
                cancelled(cancel)?;
                // Reset recurrence drift periodically while building the table.
                for part in &mut partials {
                    let phase =
                        TAU * point as f64 * f64::from(part.harmonic) / Self::TABLE_LEN as f64;
                    (part.sine, part.cosine) = phase.sin_cos();
                }
            }
            let mut value = 0.0;
            for part in &mut partials {
                value += part.coefficient
                    * if cosine_signal {
                        part.cosine
                    } else {
                        part.sine
                    };
                let sine = part.sine * part.step_cosine + part.cosine * part.step_sine;
                part.cosine = part.cosine * part.step_cosine - part.sine * part.step_sine;
                part.sine = sine;
            }
            table.push(value);
        }
        Ok(Self { frequency, table })
    }

    fn sample(&self, frame: u64) -> f64 {
        let phase = (frame as f64 * self.frequency / f64::from(GENERATOR_SAMPLE_RATE)).fract();
        if self.table.is_empty() {
            return (TAU * phase).sin();
        }
        let position = phase * Self::TABLE_LEN as f64;
        let index = position as usize;
        let fraction = position - index as f64;
        let first = self.table[index];
        let next = self.table[(index + 1) % Self::TABLE_LEN];
        first + (next - first) * fraction
    }
}

fn dtmf_pair(key: u8) -> Option<(f64, f64)> {
    let key = key.to_ascii_uppercase();
    let keys = [*b"123A", *b"456B", *b"789C", *b"*0#D"];
    for (row, keys) in keys.iter().enumerate() {
        if let Some(column) = keys.iter().position(|&candidate| candidate == key) {
            return Some((
                [697.0, 770.0, 852.0, 941.0][row],
                [1209.0, 1336.0, 1477.0, 1633.0][column],
            ));
        }
    }
    None
}

fn dtmf_sample(frame: u64, digits: &[u8]) -> f64 {
    let slot = (frame / DTMF_SLOT_FRAMES) as usize;
    let local = frame % DTMF_SLOT_FRAMES;
    if local >= DTMF_TONE_FRAMES {
        return 0.0;
    }
    let Some((low, high)) = digits.get(slot).and_then(|&key| dtmf_pair(key)) else {
        return 0.0;
    };
    let t = local as f64 / f64::from(GENERATOR_SAMPLE_RATE);
    0.5 * ((TAU * low * t).sin() + (TAU * high * t).sin()) * envelope(local, DTMF_TONE_FRAMES)
}

fn metronome_sample(frame: u64, bpm: u16, beats_per_bar: u8) -> f64 {
    let period = 60.0 * f64::from(GENERATOR_SAMPLE_RATE) / f64::from(bpm);
    // A beat rounded down by <0.5 sample may start just before floor(n/period)
    // advances. Looking at the next rounded onset makes that case exact.
    let mut beat = (frame as f64 / period).floor() as u64;
    if (((beat + 1) as f64 * period).round() as u64) <= frame {
        beat += 1;
    }
    let onset = (beat as f64 * period).round() as u64;
    let local = frame.saturating_sub(onset);
    if local >= 1440 {
        return 0.0;
    }
    let accented = beat % u64::from(beats_per_bar) == 0;
    let frequency = if accented { 1500.0 } else { 1000.0 };
    let gain = if accented { 1.0 } else { 0.6 };
    let t = local as f64 / f64::from(GENERATOR_SAMPLE_RATE);
    gain * (TAU * frequency * t).sin() * (t / 0.001).min(1.0) * (-t / 0.006).exp()
}

fn wav_header(summary: &GeneratorSummary) -> Result<[u8; 44], String> {
    let data_bytes = u32::try_from(summary.output_bytes.saturating_sub(44))
        .map_err(|_| "Generated WAV data exceeds RIFF bounds.")?;
    let riff_bytes = data_bytes.checked_add(36).ok_or("RIFF size overflowed.")?;
    let channels = u16::try_from(summary.channels).map_err(|_| "Invalid channel count.")?;
    let alignment = channels
        .checked_mul(2)
        .ok_or("Block alignment overflowed.")?;
    let byte_rate = GENERATOR_SAMPLE_RATE
        .checked_mul(u32::from(alignment))
        .ok_or("Byte rate overflowed.")?;
    let mut header = [0_u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&riff_bytes.to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16_u32.to_le_bytes());
    header[20..22].copy_from_slice(&1_u16.to_le_bytes());
    header[22..24].copy_from_slice(&channels.to_le_bytes());
    header[24..28].copy_from_slice(&GENERATOR_SAMPLE_RATE.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&alignment.to_le_bytes());
    header[34..36].copy_from_slice(&16_u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    Ok(header)
}

pub fn generate(request: &GenerateRequest, cancel: &AtomicBool) -> Result<Report, String> {
    let actual = validate_generate(request)?;
    let full = generator_summary(request.kind, &request.options)?;
    cancelled(cancel)?;
    let output = destination(&request.output)?;
    let work = WorkDir::create(output.parent().ok_or("Choose an output folder.")?)?;
    let staged = work.0.join("generated.wav");
    let mut open = OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    let file = open
        .open(&staged)
        .map_err(|e| format!("Cannot stage audio: {e}"))?;
    let mut writer = BufWriter::with_capacity(32 * 1024, file);
    writer
        .write_all(&wav_header(&actual)?)
        .map_err(|e| format!("Cannot write WAV header: {e}"))?;
    let options = &request.options;
    let level = f64::from(options.volume_percent) / 100.0;
    let started = Instant::now();
    let tone = if request.kind == GeneratorKind::Tone {
        Some(Oscillator::new(
            options.frequency_hz,
            options.waveform,
            cancel,
        )?)
    } else {
        None
    };
    let mut noise = if request.kind == GeneratorKind::Noise {
        Some(NoiseSignal::new(
            options.noise_color,
            options.noise_seed,
            cancel,
        )?)
    } else {
        None
    };
    let mut buffer = Vec::with_capacity(CHUNK_FRAMES as usize * actual.channels as usize * 2);
    let mut start = 0;
    while start < actual.frames {
        cancelled(cancel)?;
        if started.elapsed() > MAX_RENDER_TIME {
            return Err("Audio generation exceeded two minutes; no file was published.".into());
        }
        buffer.clear();
        let end = (start + CHUNK_FRAMES).min(actual.frames);
        for frame in start..end {
            let t = frame as f64 / f64::from(GENERATOR_SAMPLE_RATE);
            let ramp = envelope(frame, full.frames);
            let (left, right) = match request.kind {
                GeneratorKind::Tone => {
                    let sample = tone
                        .as_ref()
                        .map_or(0.0, |oscillator| oscillator.sample(frame))
                        * ramp;
                    (sample, sample)
                }
                GeneratorKind::Binaural => (
                    (TAU * options.frequency_hz * t).sin() * ramp,
                    (TAU * (options.frequency_hz + options.beat_hz) * t).sin() * ramp,
                ),
                GeneratorKind::Sweep => {
                    let cycles = options.sweep_start_hz * t
                        + (options.sweep_end_hz - options.sweep_start_hz) * t * t
                            / (2.0 * full.duration_seconds);
                    let sample = (TAU * cycles).sin() * ramp;
                    (sample, sample)
                }
                GeneratorKind::Dtmf => {
                    let sample = dtmf_sample(frame, options.digits.as_bytes());
                    (sample, sample)
                }
                GeneratorKind::Noise => {
                    let sample = noise.as_mut().map_or(0.0, NoiseSignal::sample) * ramp;
                    (sample, sample)
                }
                GeneratorKind::Metronome => {
                    let sample = metronome_sample(frame, options.bpm, options.beats_per_bar);
                    (sample, sample)
                }
            };
            buffer.extend_from_slice(&pcm16(left * level).to_le_bytes());
            if actual.channels == 2 {
                buffer.extend_from_slice(&pcm16(right * level).to_le_bytes());
            }
        }
        writer
            .write_all(&buffer)
            .map_err(|e| format!("Cannot write generated audio: {e}"))?;
        start = end;
    }
    writer
        .flush()
        .map_err(|e| format!("Cannot finish generated audio: {e}"))?;
    drop(writer);
    if fs::metadata(&staged).map_err(|e| e.to_string())?.len() != actual.output_bytes {
        return Err("Generated WAV length is inconsistent; no file was published.".into());
    }
    cancelled(cancel)?;
    publish(&staged, &output, cancel)?;
    let bit_rate = u64::from(GENERATOR_SAMPLE_RATE) * u64::from(actual.channels) * 16;
    let mut tags = BTreeMap::new();
    if request.kind == GeneratorKind::Noise {
        tags.insert("noise_color".into(), format!("{:?}", options.noise_color));
        tags.insert("noise_seed".into(), options.noise_seed.to_string());
        tags.insert("nominal_rms_at_full_volume".into(), "0.16".into());
    }
    let info = MediaInfo {
        path: output.clone(),
        size_bytes: actual.output_bytes,
        duration: actual.duration_seconds,
        container: "wav".into(),
        bit_rate: Some(bit_rate),
        streams: vec![MediaStream {
            index: 0,
            kind: "audio".into(),
            codec: "pcm_s16le".into(),
            width: None,
            height: None,
            display_width: None,
            display_height: None,
            rotation: None,
            fps: None,
            sample_rate: Some(GENERATOR_SAMPLE_RATE),
            channels: Some(actual.channels),
            channel_layout: Some(
                if actual.channels == 2 {
                    "stereo"
                } else {
                    "mono"
                }
                .into(),
            ),
            bit_rate: Some(bit_rate),
            duration: Some(actual.duration_seconds),
            start_time: Some(0.0),
            sample_format: Some("s16".into()),
            bits_per_sample: Some(16),
            bits_per_raw_sample: Some(16),
            tags: BTreeMap::new(),
        }],
        tags,
        metadata_truncated: false,
    };
    Ok(Report {
        output,
        info,
        source_count: 0,
        warnings: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opt-in: writes and removes a real 28.8 MB, 300-second file. Keep this out
    /// of routine tests; the serialized QA owner runs it to verify the actual
    /// maximum-duration path rather than accepting a summary-only calculation.
    #[test]
    #[ignore = "bounded maximum-duration generator benchmark; run explicitly"]
    fn generator_max_duration_square_benchmark() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let request = GenerateRequest {
            kind: GeneratorKind::Tone,
            output: work.0.join("maximum-square.wav"),
            options: GeneratorOptions {
                frequency_hz: 1.0,
                waveform: GeneratorWaveform::Square,
                duration_seconds: 300.0,
                ..Default::default()
            },
            preview_seconds: None,
        };
        let started = Instant::now();
        let report = generate(&request, &AtomicBool::new(false)).unwrap();
        assert_eq!(report.info.duration, 300.0);
        assert_eq!(report.info.size_bytes, 28_800_044);
        assert_eq!(fs::metadata(&report.output).unwrap().len(), 28_800_044);
        assert!(started.elapsed() < MAX_RENDER_TIME);
        eprintln!(
            "300-second 1 Hz square generated in {:?}",
            started.elapsed()
        );
    }

    #[test]
    #[ignore = "bounded maximum-duration noise benchmark; run explicitly"]
    fn generator_max_duration_noise_benchmark() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let request = GenerateRequest {
            kind: GeneratorKind::Noise,
            output: work.0.join("maximum-pink.wav"),
            options: GeneratorOptions {
                noise_color: NoiseColor::Pink,
                duration_seconds: 300.0,
                ..Default::default()
            },
            preview_seconds: None,
        };
        let started = Instant::now();
        let report = generate(&request, &AtomicBool::new(false)).unwrap();
        assert_eq!(report.info.duration, 300.0);
        assert_eq!(report.info.size_bytes, 28_800_044);
        assert_eq!(fs::metadata(&report.output).unwrap().len(), 28_800_044);
        assert!(started.elapsed() < MAX_RENDER_TIME);
        eprintln!("300-second pink noise generated in {:?}", started.elapsed());
    }

    #[test]
    fn generator_summary_rejects_nonfinite_out_of_range_and_overflow() {
        let mut options = GeneratorOptions::default();
        for bad in [f64::NAN, f64::INFINITY, 0.0, 300.1] {
            options.duration_seconds = bad;
            assert!(generator_summary(GeneratorKind::Tone, &options).is_err());
        }
        options.duration_seconds = 1.0;
        options.frequency_hz = f64::NEG_INFINITY;
        assert!(generator_summary(GeneratorKind::Tone, &options).is_err());
        assert!(summary(u64::MAX, 2).is_err());
        assert!(summary(0, 1).is_err());
        assert!(summary(48_000, 3).is_err());
    }

    #[test]
    fn dtmf_timing_case_pauses_and_ascii_limit_are_explicit() {
        let options = GeneratorOptions {
            digits: "a-#".into(),
            ..Default::default()
        };
        assert_eq!(
            generator_summary(GeneratorKind::Dtmf, &options)
                .unwrap()
                .frames,
            25_920
        );
        assert_eq!(dtmf_pair(b'a'), dtmf_pair(b'A'));
        assert_eq!(dtmf_pair(b' '), None);
        assert_eq!(dtmf_sample(DTMF_TONE_FRAMES, b"1"), 0.0);
        assert_eq!(dtmf_sample(DTMF_SLOT_FRAMES + 500, b"1-"), 0.0);
        for text in ["".to_string(), "1".repeat(1025), "é".into()] {
            assert!(
                generator_summary(
                    GeneratorKind::Dtmf,
                    &GeneratorOptions {
                        digits: text,
                        ..Default::default()
                    }
                )
                .is_err()
            );
        }
        assert!(
            generator_summary(
                GeneratorKind::Dtmf,
                &GeneratorOptions {
                    digits: " ".repeat(1024),
                    ..Default::default()
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn preview_summary_caps_output_without_changing_full_duration() {
        let request = GenerateRequest {
            kind: GeneratorKind::Sweep,
            output: PathBuf::from("/tmp/generator-summary.wav"),
            options: GeneratorOptions {
                duration_seconds: 120.0,
                ..Default::default()
            },
            preview_seconds: Some(30.0),
        };
        assert_eq!(
            generator_summary(request.kind, &request.options)
                .unwrap()
                .duration_seconds,
            120.0
        );
        assert_eq!(validate_generate(&request).unwrap().duration_seconds, 30.0);
        for bad in [f64::NAN, 0.0, -1.0, 30.1] {
            let mut bad_request = request.clone();
            bad_request.preview_seconds = Some(bad);
            assert!(validate_generate(&bad_request).is_err());
        }
    }

    #[test]
    fn wave_header_is_bounded_pcm_and_cancel_prevents_destination_access() {
        let summary = summary(48_000, 2).unwrap();
        let header = wav_header(&summary).unwrap();
        assert_eq!(&header[0..4], b"RIFF");
        assert_eq!(&header[22..24], &2_u16.to_le_bytes());
        assert_eq!(&header[40..44], &192_000_u32.to_le_bytes());
        let request = GenerateRequest {
            kind: GeneratorKind::Tone,
            output: PathBuf::from("/folder-that-does-not-exist/generator.wav"),
            options: GeneratorOptions::default(),
            preview_seconds: None,
        };
        let error = generate(&request, &AtomicBool::new(true)).unwrap_err();
        assert!(error.to_lowercase().contains("cancel"), "{error}");
    }

    #[test]
    fn oscillator_is_sample_addressable_and_envelopes_cover_endpoints() {
        let oscillator =
            Oscillator::new(261.63, GeneratorWaveform::Square, &AtomicBool::new(false)).unwrap();
        let first = oscillator.sample(4096);
        assert_eq!(first, oscillator.sample(4096));
        assert_eq!(oscillator.table.len(), Oscillator::TABLE_LEN);
        assert!(Oscillator::new(1.0, GeneratorWaveform::Sawtooth, &AtomicBool::new(true)).is_err());
        assert_eq!(envelope(0, 48_000), 0.0);
        assert_eq!(envelope(47_999, 48_000), 0.0);
        assert_eq!(envelope(240, 48_000), 1.0);
        assert_eq!(metronome_sample(1439 + 1, 120, 4), 0.0);
        assert_eq!(metronome_sample(24_000, 120, 4), 0.0);
    }
}
