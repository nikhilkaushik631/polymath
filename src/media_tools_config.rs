//! Typed, atomic configuration for native media forms and authenticated automation.
use super::*;
#[derive(serde::Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Configuration {
    start_seconds: Option<f64>,
    end_seconds: Option<f64>,
    trim_enabled: Option<bool>,
    stream_index: Option<u32>,
    format: Option<String>,
    gain_percent: Option<u16>,
    gain_db: Option<f64>,
    speed_factor: Option<f64>,
    tempo_factor: Option<f64>,
    pitch_semitones: Option<f64>,
    output_sample_rate: Option<u32>,
    wav_encoding: Option<String>,
    channel_mode: Option<String>,
    waveform_width: Option<u32>,
    waveform_height: Option<u32>,
    waveform_foreground: Option<[u8; 3]>,
    waveform_background: Option<[u8; 3]>,
    inspector_export: Option<String>,
    channels: Option<u8>,
    fade_in: Option<f64>,
    fade_out: Option<f64>,
    join_gap: Option<f64>,
    join_crossfade: Option<f64>,
    preview_seconds: Option<f64>,
    active_index: Option<usize>,
    source_order: Option<Vec<usize>>,
}
impl MediaTools {
    pub fn configure(&mut self, value: serde_json::Value) -> Result<(), String> {
        self.ensure_idle()?;
        if !value.is_object() || serde_json::to_vec(&value).map_err(|e| e.to_string())?.len() > 8192
        {
            return Err("Media options must be a JSON object of at most 8 KiB.".into());
        }
        let stream_set = value.get("stream_index").is_some();
        let rate_set = value.get("output_sample_rate").is_some();
        let c: Configuration =
            serde_json::from_value(value).map_err(|e| format!("Invalid media option: {e}"))?;
        for (name, value, max) in [
            ("start_seconds", c.start_seconds, 21600.0),
            ("end_seconds", c.end_seconds, 21600.0),
            ("fade_in", c.fade_in, 21600.0),
            ("fade_out", c.fade_out, 21600.0),
            ("join_gap", c.join_gap, 60.0),
            ("join_crossfade", c.join_crossfade, 30.0),
            ("preview_seconds", c.preview_seconds, 21600.0),
        ] {
            if value.is_some_and(|v| !v.is_finite() || v < 0.0 || v > max) {
                return Err(format!("{name} must be finite and between 0 and {max}."));
            }
        }
        for (name, value, min, max, step) in [
            ("speed_factor", c.speed_factor, 0.25, 4.0, 0.05),
            ("tempo_factor", c.tempo_factor, 0.25, 4.0, 0.05),
            ("pitch_semitones", c.pitch_semitones, -12.0, 12.0, 0.5),
            ("gain_db", c.gain_db, -24.0, 12.0, 0.5),
        ] {
            if value.is_some_and(|v| {
                !v.is_finite() || v < min || v > max || ((v / step).round() * step - v).abs() > 1e-8
            }) {
                return Err(format!(
                    "{name} must be {min} to {max}, in steps of {step}."
                ));
            }
        }
        if c.output_sample_rate
            .is_some_and(|rate| !matches!(rate, 16000 | 22050 | 32000 | 44100 | 48000 | 96000))
        {
            return Err("output_sample_rate must be null (source), 16000, 22050, 32000, 44100, 48000 or 96000.".into());
        }
        let wav_encoding = match c.wav_encoding.as_deref() {
            None => None,
            Some("pcm16") => Some(core::WavEncoding::Pcm16),
            Some("pcm24") => Some(core::WavEncoding::Pcm24),
            Some("float32") => Some(core::WavEncoding::Float32),
            _ => return Err("wav_encoding must be pcm16, pcm24 or float32.".into()),
        };
        if c.channel_mode.as_deref().is_some_and(|mode| {
            !matches!(
                mode,
                "mono_mix" | "mono_to_stereo" | "swap_stereo" | "left" | "right"
            )
        }) {
            return Err(
                "channel_mode must be mono_mix, mono_to_stereo, swap_stereo, left or right.".into(),
            );
        }
        if c.waveform_width.is_some_and(|v| !(320..=4096).contains(&v))
            || c.waveform_height
                .is_some_and(|v| !(128..=1024).contains(&v))
        {
            return Err("Waveform dimensions must be 320–4096 by 128–1024 pixels.".into());
        }
        if c.inspector_export
            .as_deref()
            .is_some_and(|v| !matches!(v, "json" | "png"))
        {
            return Err("inspector_export must be json or png.".into());
        }
        let start = c.start_seconds.unwrap_or(self.start_seconds);
        let end = c.end_seconds.unwrap_or(self.end_seconds);
        if end - start < 0.25 {
            return Err("End must be at least 0.25 seconds after Start.".into());
        }
        if c.gain_percent.is_some_and(|v| v > 400) {
            return Err("gain_percent must be between 0 and 400.".into());
        }
        if c.channels.is_some_and(|v| !matches!(v, 1 | 2)) {
            return Err("channels must be 1 (mono) or 2 (stereo).".into());
        }
        if c.join_gap.unwrap_or(self.join_gap) > 0.0
            && c.join_crossfade.unwrap_or(self.join_crossfade) > 0.0
        {
            return Err("Choose a gap or a crossfade, not both.".into());
        }
        if let Some(active) = c.active_index {
            if active >= self.sources.len() {
                return Err("active_index is outside the source queue.".into());
            }
        }
        if let Some(order) = &c.source_order {
            if self.kind() != Some(Kind::Join) {
                return Err("source_order is available for Join audio.".into());
            }
            let mut sorted = order.clone();
            sorted.sort_unstable();
            if sorted != (0..self.sources.len()).collect::<Vec<_>>() {
                return Err("source_order must contain each queue index exactly once.".into());
            }
        }
        let format = match c.format.as_deref() {
            None => None,
            Some("wav" | "WAV") => Some(core::AudioFormat::Wav),
            Some("m4a" | "M4A") => Some(core::AudioFormat::M4a),
            _ => return Err("format must be wav or m4a.".into()),
        };
        // No mutation before all fields have been validated.
        if let Some(order) = c.source_order {
            let next_active = order
                .iter()
                .position(|&index| index == self.active)
                .unwrap_or(0);
            let old = std::mem::take(&mut self.sources);
            let mut indexed: std::collections::BTreeMap<_, _> =
                old.into_iter().enumerate().collect();
            self.sources = order
                .into_iter()
                .filter_map(|i| indexed.remove(&i))
                .collect();
            self.active = next_active;
        }
        if c.start_seconds.is_some() || c.end_seconds.is_some() {
            self.range_touched = true;
        }
        macro_rules! apply{($($field:ident),*)=>{$(if let Some(value)=c.$field{self.$field=value;})*};}
        apply!(
            start_seconds,
            end_seconds,
            trim_enabled,
            gain_percent,
            gain_db,
            speed_factor,
            tempo_factor,
            pitch_semitones,
            waveform_width,
            waveform_height,
            waveform_foreground,
            waveform_background,
            inspector_export,
            channels,
            fade_in,
            fade_out,
            join_gap,
            join_crossfade,
            preview_seconds
        );
        if let Some(active) = c.active_index {
            if active != self.active {
                self.range_touched = false;
            }
            self.active = active;
            self.use_source_duration();
        }
        if stream_set {
            self.stream_index = c.stream_index;
            if c.start_seconds.is_none() && c.end_seconds.is_none() {
                self.range_touched = false;
            }
            self.use_source_duration();
        }
        if rate_set {
            self.output_sample_rate = c.output_sample_rate;
        }
        if let Some(encoding) = wav_encoding {
            self.wav_encoding = encoding;
        }
        if let Some(mode) = c.channel_mode {
            if self.kind() == Some(Kind::Channels) {
                self.channels = if mode == "mono_to_stereo" || mode == "swap_stereo" {
                    2
                } else {
                    1
                };
            }
            self.channel_mode = mode;
        }
        if let Some(format) = format {
            self.format = format;
        }
        self.foreground_hex = presentation::color_hex(self.waveform_foreground);
        self.background_hex = presentation::color_hex(self.waveform_background);
        self.invalidate();
        Ok(())
    }
    pub(super) fn use_source_duration(&mut self) {
        if !self.range_touched {
            if let Some(duration) = self.selected_duration() {
                if duration >= 0.25 {
                    self.start_seconds = 0.0;
                    self.end_seconds = duration.min(21600.0);
                }
            }
        }
    }
    pub(super) fn move_source(&mut self, index: usize, delta: isize) {
        if self.is_busy() {
            return;
        }
        let target = index.checked_add_signed(delta);
        if let Some(target) = target.filter(|&i| i < self.sources.len()) {
            self.sources.swap(index, target);
            if self.active == index {
                self.active = target;
            } else if self.active == target {
                self.active = index;
            }
            self.invalidate();
        }
    }
    pub(super) fn remove_source(&mut self, index: usize) {
        if self.is_busy() || index >= self.sources.len() {
            return;
        }
        self.sources.remove(index);
        self.active = self.active.min(self.sources.len().saturating_sub(1));
        self.range_touched = false;
        self.use_source_duration();
        self.invalidate();
    }
}
