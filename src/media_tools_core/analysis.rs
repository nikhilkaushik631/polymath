//! Original sample-peak normalization and bounded, sampled spectrograms.
use super::*;
use image::{DynamicImage, Rgb, RgbImage};
use std::f64::consts::PI;
use std::io::{BufWriter, Cursor};

#[derive(Clone, Debug)]
pub struct NormalizeRequest {
    pub source: PathBuf,
    pub output: PathBuf,
    pub stream_index: Option<u32>,
    pub target_dbfs: f64,
    pub wav_encoding: WavEncoding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FrequencyAxis {
    Logarithmic,
    Linear,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SpectrogramQuality {
    Fast,
    Balanced,
    Fine,
}
impl SpectrogramQuality {
    pub fn fft_size(self) -> usize {
        match self {
            Self::Fast => 1024,
            Self::Balanced => 2048,
            Self::Fine => 4096,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SpectrogramOptions {
    pub axis: FrequencyAxis,
    pub quality: SpectrogramQuality,
    pub noise_floor_db: f64,
}
impl Default for SpectrogramOptions {
    fn default() -> Self {
        Self {
            axis: FrequencyAxis::Logarithmic,
            quality: SpectrogramQuality::Balanced,
            noise_floor_db: -90.0,
        }
    }
}
#[derive(Clone, Debug)]
pub struct SpectrogramRequest {
    pub source: PathBuf,
    pub output: PathBuf,
    pub stream_index: Option<u32>,
    pub options: SpectrogramOptions,
}

fn output_path(path: &Path, extension: &str) -> Result<(), String> {
    if !path.is_absolute()
        || !path
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.eq_ignore_ascii_case(extension))
    {
        return Err(format!("Choose an absolute new .{extension} output path."));
    }
    Ok(())
}
pub fn validate_normalize(r: &NormalizeRequest) -> Result<(), String> {
    output_path(&r.output, "wav")?;
    if !r.target_dbfs.is_finite()
        || !(-12.0..=0.0).contains(&r.target_dbfs)
        || (r.target_dbfs * 2.0 - (r.target_dbfs * 2.0).round()).abs() > 1e-9
    {
        return Err("Target peak must be −12 to 0 dBFS in half-decibel steps.".into());
    }
    Ok(())
}
pub fn validate_spectrogram(r: &SpectrogramRequest) -> Result<(), String> {
    output_path(&r.output, "png")?;
    validate_spectrum_options(&r.options)
}
fn validate_spectrum_options(options: &SpectrogramOptions) -> Result<(), String> {
    let f = options.noise_floor_db;
    if !f.is_finite() || !(-140.0..=-30.0).contains(&f) || (f - f.round()).abs() > 1e-9 {
        return Err("Spectrogram noise floor must be −140 to −30 dBFS in whole decibels.".into());
    }
    Ok(())
}

struct AudioSource {
    info: MediaInfo,
    stream: u32,
    rate: u32,
    channels: u32,
}
impl AudioSource {
    fn read(path: &Path, stream: Option<u32>, cancel: &AtomicBool) -> Result<Self, String> {
        let info = probe(path, cancel)?;
        let stream = selected_audio(&info, stream)?;
        let track = info
            .streams
            .iter()
            .find(|s| s.index == stream)
            .ok_or("Audio stream unavailable.")?;
        let rate = track
            .sample_rate
            .filter(|r| (8000..=192000).contains(r))
            .ok_or("Audio analysis supports 8–192 kHz sample rates.")?;
        let channels = track
            .channels
            .filter(|c| (1..=8).contains(c))
            .ok_or("Audio analysis supports 1–8 channels.")?;
        Ok(Self {
            info,
            stream,
            rate,
            channels,
        })
    }
    fn decode(
        &self,
        cancel: &AtomicBool,
        max_samples: u64,
        consume: impl FnMut(&[f32]) -> Result<(), String> + Send,
    ) -> Result<(), String> {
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
        input(&mut cmd, &self.info.path);
        cmd.arg("-map").arg(format!("0:{}", self.stream)).args([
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
        process::stream_pcm(&mut cmd, cancel, RENDER_TIMEOUT, max_samples, consume)
    }
    fn sample_budget(&self) -> u64 {
        (MAX_DURATION * f64::from(self.rate)) as u64 * u64::from(self.channels)
    }
    fn measure(&self, cancel: &AtomicBool, max_samples: u64) -> Result<Measurement, String> {
        let mut result = Measurement {
            samples: 0,
            peak: 0.0,
        };
        self.decode(cancel, max_samples, |samples| {
            result.samples += samples.len() as u64;
            for s in samples {
                result.peak = result.peak.max(f64::from(s.abs()));
            }
            Ok(())
        })?;
        if result.samples == 0 || result.samples % u64::from(self.channels) != 0 {
            return Err("Audio contains no complete sample frames.".into());
        }
        Ok(result)
    }
}
struct Measurement {
    samples: u64,
    peak: f64,
}

pub fn normalize(r: &NormalizeRequest, cancel: &AtomicBool) -> Result<Report, String> {
    normalize_impl(r, cancel, false)
}
pub fn normalize_preview(r: &NormalizeRequest, cancel: &AtomicBool) -> Result<Report, String> {
    normalize_impl(r, cancel, true)
}
fn normalize_impl(
    r: &NormalizeRequest,
    cancel: &AtomicBool,
    preview: bool,
) -> Result<Report, String> {
    cancelled(cancel)?;
    validate_normalize(r)?;
    let output = destination(&r.output)?;
    let source = AudioSource::read(&r.source, r.stream_index, cancel)?;
    let sample_bytes = u64::from(r.wav_encoding.bytes_per_sample());
    let budget = source
        .sample_budget()
        .min((MAX_OUTPUT_BYTES - 128) / sample_bytes);
    let measured = source.measure(cancel, budget)?;
    let frames = measured.samples / u64::from(source.channels);
    let output_frames = if preview {
        frames.min(u64::from(source.rate) * 30)
    } else {
        frames
    };
    let output_samples = output_frames * u64::from(source.channels);
    let gain = if measured.peak == 0.0 {
        1.0
    } else {
        10f64.powf(r.target_dbfs / 20.0) / measured.peak
    };
    let work = WorkDir::create(output.parent().ok_or("Choose an output folder.")?)?;
    let staged = work.0.join("normalized.wav");
    let mut file = BufWriter::new(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)
            .map_err(|e| e.to_string())?,
    );
    wav_header(
        &mut file,
        source.rate,
        source.channels as u16,
        output_frames,
        r.wav_encoding,
    )?;
    let mut seen = 0u64;
    source.decode(cancel, budget, |samples| {
        for &sample in samples {
            if f64::from(sample.abs()) > measured.peak + measured.peak * 1e-6 + 1e-20 {
                return Err("Source audio changed during normalization; retry the task.".into());
            }
            if seen < output_samples {
                let v = f64::from(sample) * gain;
                match r.wav_encoding {
                    WavEncoding::Pcm16 => file.write_all(
                        &(v.mul_add(32768.0, 0.0).round().clamp(-32768.0, 32767.0) as i16)
                            .to_le_bytes(),
                    ),
                    WavEncoding::Pcm24 => file.write_all(
                        &(v.mul_add(8388608.0, 0.0)
                            .round()
                            .clamp(-8388608.0, 8388607.0) as i32)
                            .to_le_bytes()[..3],
                    ),
                    WavEncoding::Float32 => file.write_all(&(v as f32).to_le_bytes()),
                }
                .map_err(|e| format!("Cannot write normalized audio: {e}"))?;
            }
            seen += 1;
        }
        Ok(())
    })?;
    if seen != measured.samples {
        return Err("Source duration changed during normalization; retry the task.".into());
    }
    if output_samples * sample_bytes % 2 != 0 {
        file.write_all(&[0]).map_err(|e| e.to_string())?;
    }
    file.flush().map_err(|e| e.to_string())?;
    file.get_ref().sync_all().map_err(|e| e.to_string())?;
    drop(file);
    let mut info = probe(&staged, cancel)?;
    info.path = output.clone();
    info.tags.insert(
        "normalization_target_dbfs".into(),
        r.target_dbfs.to_string(),
    );
    info.tags
        .insert("normalization_gain".into(), gain.to_string());
    info.tags.insert(
        "source_peak_dbfs".into(),
        if measured.peak == 0.0 {
            "silence".into()
        } else {
            (20.0 * measured.peak.log10()).to_string()
        },
    );
    publish(&staged, &output, cancel)?;
    Ok(Report {
        output,
        info,
        source_count: 1,
        warnings: vec![if measured.peak == 0.0 {
            "Silent source preserved; no gain applied.".into()
        } else {
            "Sample-peak normalization uses one gain for every channel; inter-sample peaks are not measured.".into()
        }],
    })
}

fn wav_header(
    w: &mut impl Write,
    rate: u32,
    channels: u16,
    frames: u64,
    encoding: WavEncoding,
) -> Result<(), String> {
    let bytes = encoding.bytes_per_sample();
    let data = frames
        .checked_mul(u64::from(channels) * u64::from(bytes))
        .and_then(|v| u32::try_from(v).ok())
        .ok_or("WAV data exceeds RIFF limits.")?;
    let float = encoding == WavEncoding::Float32;
    let overhead = if float { 48 } else { 36 };
    let riff = data
        .checked_add(overhead + data % 2)
        .ok_or("WAV size overflow.")?;
    let mut header = Vec::with_capacity(56);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&riff.to_le_bytes());
    header.extend_from_slice(b"WAVEfmt ");
    header.extend_from_slice(&16u32.to_le_bytes());
    header.extend_from_slice(&(if float { 3u16 } else { 1u16 }).to_le_bytes());
    header.extend_from_slice(&channels.to_le_bytes());
    header.extend_from_slice(&rate.to_le_bytes());
    header.extend_from_slice(&(rate * u32::from(channels) * bytes).to_le_bytes());
    header.extend_from_slice(&(channels * bytes as u16).to_le_bytes());
    header.extend_from_slice(&((bytes * 8) as u16).to_le_bytes());
    if float {
        header.extend_from_slice(b"fact");
        header.extend_from_slice(&4u32.to_le_bytes());
        header.extend_from_slice(&(frames as u32).to_le_bytes());
    }
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data.to_le_bytes());
    w.write_all(&header)
        .map_err(|e| format!("Cannot write WAV header: {e}"))
}

const WIDTH: u32 = 1536;
const HEIGHT: u32 = 768;
const LEFT: u32 = 80;
const TOP: u32 = 24;
const PLOT_WIDTH: usize = 1424;
const PLOT_HEIGHT: usize = 680;

pub fn spectrogram(r: &SpectrogramRequest, cancel: &AtomicBool) -> Result<Report, String> {
    cancelled(cancel)?;
    validate_spectrogram(r)?;
    let output = destination(&r.output)?;
    let (bytes, mut info, warnings) = render_spectrogram(r, cancel)?;
    let work = WorkDir::create(output.parent().ok_or("Choose an output folder.")?)?;
    let staged = work.0.join("spectrogram.png");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged)
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    publish(&staged, &output, cancel)?;
    info.path = output.clone();
    Ok(Report {
        output,
        info,
        source_count: 1,
        warnings,
    })
}
pub fn spectrogram_preview(r: &SpectrogramRequest, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
    Ok(spectrogram_analysis(r, cancel)?.0)
}
/// Preview pixels and measured metadata; does not create or publish an output.
pub fn spectrogram_analysis(
    r: &SpectrogramRequest,
    cancel: &AtomicBool,
) -> Result<(Vec<u8>, MediaInfo, Vec<String>), String> {
    cancelled(cancel)?;
    validate_spectrum_options(&r.options)?;
    render_spectrogram(r, cancel)
}

fn render_spectrogram(
    r: &SpectrogramRequest,
    cancel: &AtomicBool,
) -> Result<(Vec<u8>, MediaInfo, Vec<String>), String> {
    let source = AudioSource::read(&r.source, r.stream_index, cancel)?;
    let measurement = source.measure(cancel, source.sample_budget())?;
    let frames = measurement.samples / u64::from(source.channels);
    let n = r.options.quality.fft_size();
    let starts = window_starts(frames, n);
    let duration = frames as f64 / f64::from(source.rate);
    let channels = source.channels as usize;
    let mut ring = vec![0f64; n * channels];
    let mut sample_index = 0u64;
    let mut next = 0usize;
    let mut powers = Vec::with_capacity(starts.len());
    let window: Vec<f64> = (0..n)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (n - 1) as f64).cos())
        .collect();
    let window_sum: f64 = window.iter().sum();
    source.decode(cancel, source.sample_budget(), |samples| {
        for &sample in samples {
            ring[(sample_index % (n * channels) as u64) as usize] = f64::from(sample);
            sample_index += 1;
            if sample_index % channels as u64 == 0 && next < starts.len() {
                let frame = sample_index / channels as u64;
                if frame == starts[next] + n as u64 {
                    cancelled(cancel)?;
                    powers.push(spectrum(
                        &ring,
                        (frame % n as u64) as usize,
                        channels,
                        &window,
                        window_sum,
                    ));
                    next += 1;
                }
            }
        }
        Ok(())
    })?;
    if sample_index != measurement.samples {
        return Err("Source duration changed during analysis; retry the task.".into());
    }
    if frames < n as u64 {
        powers.push(spectrum(&ring, 0, channels, &window, window_sum));
    }
    if powers.len() != starts.len() {
        return Err("Spectrogram analysis windows are incomplete.".into());
    }
    let mut total = vec![0.0; n / 2 + 1];
    for row in &powers {
        for (sum, value) in total.iter_mut().zip(row) {
            *sum += value;
        }
    }
    let strongest = total
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|a, b| a.1.total_cmp(b.1))
        .filter(|(_, p)| **p > 0.0)
        .map(|(bin, _)| bin as f64 * f64::from(source.rate) / n as f64);
    let mut image = RgbImage::from_pixel(WIDTH, HEIGHT, Rgb([244, 246, 248]));
    let nyquist = f64::from(source.rate) / 2.0;
    for x in 0..PLOT_WIDTH {
        if x % 32 == 0 {
            cancelled(cancel)?;
        }
        let column = (x * powers.len() / PLOT_WIDTH).min(powers.len() - 1);
        for y in 0..PLOT_HEIGHT {
            let high = row_frequency(y as f64 / PLOT_HEIGHT as f64, nyquist, r.options.axis);
            let low = row_frequency((y + 1) as f64 / PLOT_HEIGHT as f64, nyquist, r.options.axis);
            let minimum = usize::from(r.options.axis == FrequencyAxis::Logarithmic);
            let mut start =
                ((low * n as f64 / f64::from(source.rate)).ceil() as usize).clamp(minimum, n / 2);
            let mut end =
                ((high * n as f64 / f64::from(source.rate)).floor() as usize).clamp(minimum, n / 2);
            if start > end {
                start = (((low + high) * 0.5 * n as f64 / f64::from(source.rate)).round() as usize)
                    .clamp(minimum, n / 2);
                end = start;
            }
            let power = powers[column][start..=end]
                .iter()
                .copied()
                .fold(0.0, f64::max);
            let db = if power > 0.0 {
                10.0 * power.log10()
            } else {
                r.options.noise_floor_db
            };
            image.put_pixel(
                LEFT + x as u32,
                TOP + y as u32,
                Rgb(palette(
                    ((db - r.options.noise_floor_db) / -r.options.noise_floor_db).clamp(0.0, 1.0),
                )),
            );
        }
    }
    axes(
        &mut image,
        duration,
        nyquist,
        r.options.axis,
        r.options.noise_floor_db,
    );
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let bytes = bytes.into_inner();
    let mut tags = BTreeMap::new();
    for (key, value) in [
        ("source_sample_rate", source.rate.to_string()),
        ("source_channels", source.channels.to_string()),
        ("source_duration_seconds", duration.to_string()),
        ("fft_size", n.to_string()),
        ("analysis_windows", starts.len().to_string()),
        (
            "frequency_axis",
            format!("{:?}", r.options.axis).to_lowercase(),
        ),
        ("noise_floor_db", r.options.noise_floor_db.to_string()),
    ] {
        tags.insert(key.into(), value);
    }
    if let Some(f) = strongest {
        tags.insert("strongest_frequency_hz".into(), f.to_string());
    }
    let info = MediaInfo {
        path: r.output.clone(),
        size_bytes: bytes.len() as u64,
        duration: 0.0,
        container: "png".into(),
        bit_rate: None,
        streams: vec![MediaStream {
            index: 0,
            kind: "video".into(),
            codec: "png".into(),
            width: Some(WIDTH),
            height: Some(HEIGHT),
            display_width: Some(WIDTH),
            display_height: Some(HEIGHT),
            rotation: None,
            fps: None,
            sample_rate: None,
            channels: None,
            channel_layout: None,
            bit_rate: None,
            duration: None,
            start_time: None,
            sample_format: None,
            bits_per_sample: Some(8),
            bits_per_raw_sample: None,
            tags: BTreeMap::new(),
        }],
        tags,
        metadata_truncated: false,
    };
    let mut warnings = vec!["Hann-window sample spectra; channels use mean power. Colors show coherent-amplitude dBFS, not power per Hz.".into()];
    if starts.windows(2).any(|p| p[1] - p[0] > n as u64) {
        warnings.push(format!("Time-sampled view: {} evenly spaced windows cover the source; short events between windows may be missed.",starts.len()));
    }
    if measurement.peak == 0.0 {
        warnings.push("Silent source: no strongest frequency.".into());
    }
    Ok((bytes, info, warnings))
}
fn window_starts(frames: u64, n: usize) -> Vec<u64> {
    if frames <= n as u64 {
        return vec![0];
    }
    let span = frames - n as u64;
    let count = (1 + span.div_ceil((n / 2) as u64)).min(PLOT_WIDTH as u64) as usize;
    (0..count)
        .map(|i| ((i as u64) * span + (count as u64 - 1) / 2) / (count as u64 - 1))
        .collect()
}
fn row_frequency(position: f64, nyquist: f64, axis: FrequencyAxis) -> f64 {
    match axis {
        FrequencyAxis::Linear => (1.0 - position) * nyquist,
        FrequencyAxis::Logarithmic => 20.0 * (nyquist / 20.0).powf(1.0 - position),
    }
}
fn spectrum(ring: &[f64], oldest: usize, channels: usize, window: &[f64], sum: f64) -> Vec<f64> {
    let n = window.len();
    let mut power = vec![0.0; n / 2 + 1];
    for channel in 0..channels {
        let mut re: Vec<f64> = (0..n)
            .map(|i| ring[((oldest + i) % n) * channels + channel] * window[i])
            .collect();
        let mut im = vec![0.0; n];
        fft(&mut re, &mut im);
        for k in 0..power.len() {
            let scale = if k == 0 || k == n / 2 { 1.0 } else { 2.0 };
            power[k] +=
                (re[k] * re[k] + im[k] * im[k]) * scale * scale / (sum * sum * channels as f64);
        }
    }
    power
}
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut length = 2;
    while length <= n {
        let angle = -2.0 * PI / length as f64;
        let (sin, cos) = angle.sin_cos();
        for start in (0..n).step_by(length) {
            let (mut wr, mut wi) = (1.0, 0.0);
            for k in 0..length / 2 {
                let a = start + k;
                let b = a + length / 2;
                let tr = wr * re[b] - wi * im[b];
                let ti = wr * im[b] + wi * re[b];
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let next = wr * cos - wi * sin;
                wi = wr * sin + wi * cos;
                wr = next;
            }
        }
        length *= 2;
    }
}
fn palette(t: f64) -> [u8; 3] {
    let stops = [
        [12.0, 18.0, 32.0],
        [23.0, 65.0, 108.0],
        [21.0, 139.0, 148.0],
        [124.0, 204.0, 134.0],
        [255.0, 231.0, 128.0],
    ];
    let x = t.clamp(0.0, 1.0) * 4.0;
    let i = (x.floor() as usize).min(3);
    let f = x - i as f64;
    std::array::from_fn(|c| (stops[i][c] * (1.0 - f) + stops[i + 1][c] * f).round() as u8)
}
fn axes(image: &mut RgbImage, duration: f64, nyquist: f64, axis: FrequencyAxis, floor: f64) {
    let ink = Rgb([40, 52, 66]);
    for x in LEFT..LEFT + PLOT_WIDTH as u32 {
        image.put_pixel(x, TOP + PLOT_HEIGHT as u32, ink);
    }
    for y in TOP..TOP + PLOT_HEIGHT as u32 {
        image.put_pixel(LEFT - 1, y, ink);
    }
    for i in 0..=4 {
        let x = LEFT + i * (PLOT_WIDTH as u32 - 1) / 4;
        for y in TOP + PLOT_HEIGHT as u32..TOP + PLOT_HEIGHT as u32 + 5 {
            image.put_pixel(x, y, ink);
        }
        draw_text(
            image,
            x.saturating_sub(20).min(WIDTH - 100),
            TOP + PLOT_HEIGHT as u32 + 12,
            &format!("{:.1}s", duration * f64::from(i) / 4.0),
        );
        let y = TOP + i * (PLOT_HEIGHT as u32 - 1) / 4;
        let frequency = row_frequency(f64::from(i) / 4.0, nyquist, axis);
        let label = if frequency >= 1000.0 {
            format!("{:.0}kHz", frequency / 1000.0)
        } else {
            format!("{:.0}Hz", frequency)
        };
        draw_text(image, 4, y.saturating_sub(5), &label);
    }
    draw_text(
        image,
        LEFT,
        HEIGHT - 20,
        if axis == FrequencyAxis::Logarithmic {
            "LOG Hz / TIME s"
        } else {
            "LINEAR Hz / TIME s"
        },
    );
    for x in 0..340 {
        for y in 738..746 {
            image.put_pixel(1110 + x, y, Rgb(palette(f64::from(x) / 339.0)));
        }
    }
    draw_text(image, 1030, 750, "dBFS");
    draw_text(image, 1110, 750, &format!("{floor:.0}"));
    draw_text(image, 1438, 750, "0");
}
fn draw_text(image: &mut RgbImage, x: u32, y: u32, text: &str) {
    // Original small bitmap labels: stable exports without platform fonts.
    for (i, c) in text.chars().enumerate() {
        let rows: [u8; 7] = match c {
            '0' => [14, 17, 19, 21, 25, 17, 14],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 1, 30],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            '.' => [0, 0, 0, 0, 0, 6, 6],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            'H' => [17, 17, 17, 31, 17, 17, 17],
            'z' => [0, 0, 31, 2, 4, 8, 31],
            's' => [0, 0, 15, 16, 14, 1, 30],
            'k' => [16, 16, 18, 20, 24, 20, 18],
            'd' => [1, 1, 15, 17, 17, 17, 15],
            'B' => [30, 17, 17, 30, 17, 17, 30],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'O' => [14, 17, 17, 17, 17, 17, 14],
            'G' => [14, 17, 16, 23, 17, 17, 14],
            'I' => [14, 4, 4, 4, 4, 4, 14],
            'N' => [17, 25, 25, 21, 19, 19, 17],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            '/' => [1, 2, 2, 4, 8, 8, 16],
            _ => [0; 7],
        };
        for (dy, row) in rows.iter().enumerate() {
            for dx in 0..5 {
                if row & (1 << (4 - dx)) != 0 {
                    for sy in 0..2 {
                        for sx in 0..2 {
                            let px = x + i as u32 * 12 + dx * 2 + sx;
                            let py = y + dy as u32 * 2 + sy;
                            if px < image.width() && py < image.height() {
                                image.put_pixel(px, py, Rgb([40, 52, 66]));
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampled_windows_cover_both_ends_and_stay_bounded() {
        for frames in [1, 1024, 4096, 48000, 1_000_000_000] {
            for n in [1024, 2048, 4096] {
                let s = window_starts(frames, n);
                assert!(s.len() <= PLOT_WIDTH);
                assert_eq!(s[0], 0);
                assert_eq!(s.last().copied(), Some(frames.saturating_sub(n as u64)));
                assert!(s.windows(2).all(|p| p[0] < p[1]));
            }
        }
    }
    #[test]
    fn power_average_keeps_antiphase_channels() {
        let n = 1024;
        let samples: Vec<f64> = (0..n)
            .flat_map(|i| {
                let s = (2.0 * PI * 32.0 * i as f64 / n as f64).sin();
                [s, -s]
            })
            .collect();
        let w = vec![1.0; n];
        let p = spectrum(&samples, 0, 2, &w, n as f64);
        assert!((p[32] - 1.0).abs() < 1e-9);
        assert!(p[8] < 1e-20);
    }
    #[test]
    fn output_validation_rejects_nonfinite_or_unaligned_parameters() {
        let mut r = NormalizeRequest {
            source: PathBuf::from("/source.wav"),
            output: PathBuf::from("/new.wav"),
            stream_index: None,
            target_dbfs: -1.0,
            wav_encoding: WavEncoding::Pcm16,
        };
        assert!(validate_normalize(&r).is_ok());
        for x in [f64::NAN, f64::INFINITY, -13.0, 0.1, -1.25] {
            r.target_dbfs = x;
            assert!(validate_normalize(&r).is_err());
        }
    }
}
