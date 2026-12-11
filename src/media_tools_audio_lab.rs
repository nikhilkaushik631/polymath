//! Original source-free sound forms and source-based signal analysis.
use super::*;
#[derive(Clone)]
pub(super) struct LabSettings {
    pub generator: core::GeneratorOptions,
    pub normalize_target_dbfs: f64,
    pub spectrogram: core::SpectrogramOptions,
    pub silence: core::SilenceOptions,
    pub noise_seed_draft: String,
}
impl Default for LabSettings {
    fn default() -> Self {
        Self {
            generator: core::GeneratorOptions::default(),
            normalize_target_dbfs: -1.0,
            spectrogram: core::SpectrogramOptions::default(),
            silence: core::SilenceOptions::default(),
            noise_seed_draft: "1".into(),
        }
    }
}
pub(super) fn generator_kind(kind: Kind) -> Option<core::GeneratorKind> {
    Some(match kind {
        Kind::Tone => core::GeneratorKind::Tone,
        Kind::Binaural => core::GeneratorKind::Binaural,
        Kind::Dtmf => core::GeneratorKind::Dtmf,
        Kind::Sweep => core::GeneratorKind::Sweep,
        Kind::Metronome => core::GeneratorKind::Metronome,
        Kind::Noise => core::GeneratorKind::Noise,
        _ => return None,
    })
}
impl LabSettings {
    pub fn parameters(&self) -> serde_json::Map<String, serde_json::Value> {
        let g = &self.generator;
        serde_json::json!({"silence_threshold_dbfs":self.silence.threshold_dbfs,"silence_minimum_ms":self.silence.minimum_ms,"silence_padding_ms":self.silence.padding_ms,"generator_noise_color":match g.noise_color {core::NoiseColor::White=>"white",core::NoiseColor::Pink=>"pink",core::NoiseColor::Brown=>"brown"},"generator_noise_seed":g.noise_seed,"normalize_target_dbfs":self.normalize_target_dbfs,"spectrogram_axis":match self.spectrogram.axis {core::FrequencyAxis::Logarithmic=>"logarithmic",core::FrequencyAxis::Linear=>"linear"},"spectrogram_quality":match self.spectrogram.quality {core::SpectrogramQuality::Fast=>"fast",core::SpectrogramQuality::Balanced=>"balanced",core::SpectrogramQuality::Fine=>"fine"},"spectrogram_noise_floor_db":self.spectrogram.noise_floor_db,"generator_frequency_hz":g.frequency_hz,"generator_waveform":match g.waveform {core::GeneratorWaveform::Sine=>"sine",core::GeneratorWaveform::Square=>"square",core::GeneratorWaveform::Sawtooth=>"sawtooth",core::GeneratorWaveform::Triangle=>"triangle"},"generator_beat_hz":g.beat_hz,"generator_sweep_start_hz":g.sweep_start_hz,"generator_sweep_end_hz":g.sweep_end_hz,"generator_bpm":g.bpm,"generator_beats_per_bar":g.beats_per_bar,"generator_digits":g.digits,"generator_duration_seconds":g.duration_seconds,"generator_volume_percent":g.volume_percent}).as_object().cloned().unwrap_or_default()
    }
    pub fn configure(
        &self,
        mut value: serde_json::Value,
    ) -> Result<(Self, serde_json::Value), String> {
        let mut next = self.clone();
        let object = value.as_object_mut().ok_or("Options must be an object.")?;
        macro_rules! number {
            ($name:literal,$target:expr,$min:expr,$max:expr) => {
                if let Some(v) = object.remove($name) {
                    let n = v
                        .as_f64()
                        .filter(|n| n.is_finite() && *n >= $min && *n <= $max)
                        .ok_or(concat!("Invalid ", $name, "."))?;
                    $target = n;
                }
            };
        }
        number!(
            "normalize_target_dbfs",
            next.normalize_target_dbfs,
            -12.0,
            0.0
        );
        if (next.normalize_target_dbfs * 2.0).fract().abs() > 1e-8 {
            return Err("Target peak uses half-decibel steps.".into());
        }
        number!(
            "spectrogram_noise_floor_db",
            next.spectrogram.noise_floor_db,
            -140.0,
            -30.0
        );
        number!(
            "generator_frequency_hz",
            next.generator.frequency_hz,
            1.0,
            22000.0
        );
        number!("generator_beat_hz", next.generator.beat_hz, 1.0, 40.0);
        number!(
            "generator_sweep_start_hz",
            next.generator.sweep_start_hz,
            1.0,
            22000.0
        );
        number!(
            "generator_sweep_end_hz",
            next.generator.sweep_end_hz,
            1.0,
            22000.0
        );
        number!(
            "generator_duration_seconds",
            next.generator.duration_seconds,
            1.0,
            300.0
        );
        macro_rules! integer {
            ($name:literal,$target:expr,$min:expr,$max:expr) => {
                if let Some(v) = object.remove($name) {
                    let n = v
                        .as_u64()
                        .filter(|n| *n >= $min && *n <= $max)
                        .ok_or(concat!("Invalid ", $name, "."))?;
                    $target = n as _;
                }
            };
        }
        number!(
            "silence_threshold_dbfs",
            next.silence.threshold_dbfs,
            -80.0,
            -10.0
        );
        if next.silence.threshold_dbfs.fract() != 0.0 {
            return Err("Quiet threshold uses whole-decibel steps.".into());
        }
        integer!("silence_minimum_ms", next.silence.minimum_ms, 10, 10000);
        integer!("silence_padding_ms", next.silence.padding_ms, 0, 1000);
        if let Some(v) = object.remove("generator_noise_seed") {
            next.generator.noise_seed = v
                .as_u64()
                .ok_or("Noise seed must be an unsigned 64-bit integer.")?;
            next.noise_seed_draft = next.generator.noise_seed.to_string();
        }
        if let Some(v) = object.remove("generator_noise_color") {
            next.generator.noise_color = match v.as_str() {
                Some("white") => core::NoiseColor::White,
                Some("pink") => core::NoiseColor::Pink,
                Some("brown") => core::NoiseColor::Brown,
                _ => return Err("Choose white, pink or brown noise.".into()),
            };
        }
        integer!("generator_bpm", next.generator.bpm, 30, 260);
        integer!(
            "generator_beats_per_bar",
            next.generator.beats_per_bar,
            2,
            7
        );
        integer!(
            "generator_volume_percent",
            next.generator.volume_percent,
            1,
            100
        );
        let digits_changed = object.contains_key("generator_digits");
        if let Some(v) = object.remove("generator_digits") {
            next.generator.digits = v
                .as_str()
                .ok_or("generator_digits must be text.")?
                .to_owned();
        }
        if digits_changed
            && (!next.generator.digits.is_ascii()
                || next.generator.digits.is_empty()
                || next.generator.digits.len() > 1024)
        {
            return Err("Use 1–1024 ASCII characters for the keypad sequence.".into());
        }
        if let Some(v) = object.remove("generator_waveform") {
            next.generator.waveform = match v.as_str() {
                Some("sine") => core::GeneratorWaveform::Sine,
                Some("square") => core::GeneratorWaveform::Square,
                Some("sawtooth") => core::GeneratorWaveform::Sawtooth,
                Some("triangle") => core::GeneratorWaveform::Triangle,
                _ => return Err("Choose sine, square, sawtooth or triangle.".into()),
            };
        }
        if let Some(v) = object.remove("spectrogram_axis") {
            next.spectrogram.axis = match v.as_str() {
                Some("logarithmic") => core::FrequencyAxis::Logarithmic,
                Some("linear") => core::FrequencyAxis::Linear,
                _ => return Err("Choose logarithmic or linear frequency spacing.".into()),
            };
        }
        if let Some(v) = object.remove("spectrogram_quality") {
            next.spectrogram.quality = match v.as_str() {
                Some("fast") => core::SpectrogramQuality::Fast,
                Some("balanced") => core::SpectrogramQuality::Balanced,
                Some("fine") => core::SpectrogramQuality::Fine,
                _ => return Err("Choose fast, balanced or fine analysis.".into()),
            };
        }
        if (next.generator.beat_hz * 2.0).fract().abs() > 1e-8 {
            return Err("Beat offset uses half-Hz steps.".into());
        }
        if next.spectrogram.noise_floor_db.fract().abs() > 1e-8 {
            return Err("Noise floor uses whole-decibel steps.".into());
        }
        Ok((next, value))
    }
}
pub(super) enum ExportRequest {
    Animation(core::AnimationRequest, PathBuf),
    Existing(core::Request),
    Normalize(core::NormalizeRequest),
    Spectrogram(core::SpectrogramRequest),
    Generate(core::GenerateRequest),
    Finish(core::FinishRequest),
}
impl ExportRequest {
    pub fn execute(&self, cancel: &AtomicBool) -> Result<core::Report, String> {
        match self {
            Self::Animation(r, output) => core::export_animation(r, output, cancel),
            Self::Existing(r) => core::execute(r, cancel),
            Self::Normalize(r) => core::normalize(r, cancel),
            Self::Spectrogram(r) => core::spectrogram(r, cancel),
            Self::Generate(r) => core::generate(r, cancel),
            Self::Finish(r) => core::finish(r, cancel),
        }
    }
    pub fn set_output(&mut self, path: PathBuf) {
        match self {
            Self::Animation(_, output) => *output = path,
            Self::Existing(r) => r.output = path,
            Self::Normalize(r) => r.output = path,
            Self::Spectrogram(r) => r.output = path,
            Self::Generate(r) => r.output = path,
            Self::Finish(r) => r.output = path,
        }
    }
}
impl MediaTools {
    pub(super) fn is_generator(&self) -> bool {
        self.kind().and_then(generator_kind).is_some()
    }
    pub(super) fn is_finish(&self) -> bool {
        matches!(self.kind(), Some(Kind::Reverse | Kind::RemoveSilence))
    }
    pub(super) fn is_lab(&self) -> bool {
        self.is_generator()
            || self.is_finish()
            || matches!(self.kind(), Some(Kind::Normalize | Kind::Spectrogram))
    }
    pub(super) fn lab_key(&self) -> String {
        serde_json::Value::Object(self.lab.parameters()).to_string()
            + &format!("{:?}", self.stream_index)
            + if self.kind() == Some(Kind::Noise) {
                &self.lab.noise_seed_draft
            } else {
                ""
            }
    }
    pub(super) fn generator_summary_value(&self) -> serde_json::Value {
        if self.kind() == Some(Kind::Noise) && self.lab.noise_seed_draft.parse::<u64>().is_err() {
            return serde_json::Value::Null;
        }
        self.kind()
            .and_then(generator_kind)
            .and_then(|kind| core::generator_summary(kind, &self.lab.generator).ok())
            .and_then(|summary| serde_json::to_value(summary).ok())
            .unwrap_or(serde_json::Value::Null)
    }
    pub(super) fn generate_request(
        &self,
        output: PathBuf,
    ) -> Result<core::GenerateRequest, String> {
        if self.kind() == Some(Kind::Noise) {
            self.lab
                .noise_seed_draft
                .parse::<u64>()
                .map_err(|_| "Enter a whole seed from 0 to 18446744073709551615.")?;
        }
        let request = core::GenerateRequest {
            kind: self
                .kind()
                .and_then(generator_kind)
                .ok_or("Choose a generator.")?,
            output,
            options: self.lab.generator.clone(),
            preview_seconds: None,
        };
        core::generator_summary(request.kind, &request.options)?;
        if !request.output.as_os_str().is_empty() {
            core::validate_generate(&request)?;
        }
        Ok(request)
    }
    pub(super) fn normalize_request(
        &self,
        output: PathBuf,
    ) -> Result<core::NormalizeRequest, String> {
        let request = core::NormalizeRequest {
            source: self.paths()?.remove(0),
            output,
            stream_index: self.stream_index,
            target_dbfs: self.lab.normalize_target_dbfs,
            wav_encoding: self.wav_encoding,
        };
        if !request.output.as_os_str().is_empty() {
            core::validate_normalize(&request)?;
        }
        Ok(request)
    }
    pub(super) fn finish_request(&self, output: PathBuf) -> Result<core::FinishRequest, String> {
        let request = core::FinishRequest {
            kind: match self.kind() {
                Some(Kind::Reverse) => core::FinishKind::Reverse,
                Some(Kind::RemoveSilence) => core::FinishKind::RemoveSilence,
                _ => return Err("Choose Reverse audio or Remove silence.".into()),
            },
            source: self.paths()?.remove(0),
            output,
            stream_index: self.stream_index,
            wav_encoding: self.wav_encoding,
            silence: self.lab.silence.clone(),
        };
        if !request.output.as_os_str().is_empty() {
            core::validate_finish(&request)?;
        }
        Ok(request)
    }
    pub(super) fn spectrogram_request(
        &self,
        output: PathBuf,
    ) -> Result<core::SpectrogramRequest, String> {
        let request = core::SpectrogramRequest {
            source: self.paths()?.remove(0),
            output,
            stream_index: self.stream_index,
            options: self.lab.spectrogram.clone(),
        };
        if !request.output.as_os_str().is_empty() {
            core::validate_spectrogram(&request)?;
        }
        Ok(request)
    }
    pub(super) fn export_request(&self, output: PathBuf) -> Result<ExportRequest, String> {
        Ok(if self.is_animation() {
            ExportRequest::Animation(self.animation_request()?, output)
        } else if self.is_generator() {
            ExportRequest::Generate(self.generate_request(output)?)
        } else {
            match self.kind() {
                Some(Kind::Normalize) => ExportRequest::Normalize(self.normalize_request(output)?),
                Some(Kind::Reverse | Kind::RemoveSilence) => {
                    ExportRequest::Finish(self.finish_request(output)?)
                }
                Some(Kind::Spectrogram) => {
                    ExportRequest::Spectrogram(self.spectrogram_request(output)?)
                }
                _ => ExportRequest::Existing(self.request(output)?),
            }
        })
    }
    pub(super) fn start_spectrogram(&mut self, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let request = self.spectrogram_request(PathBuf::new())?;
        let key = self.lab_key();
        self.spawn(ctx, "Analyzing frequency energy…", move |tx, cancel| {
            let (bytes, info, warnings) = core::spectrogram_analysis(&request, &cancel)?;
            let image = image::load_from_memory(&bytes)
                .map_err(|e| format!("Cannot decode spectrogram: {e}"))?
                .to_rgba8();
            let pixels = FramePixels {
                width: image.width() as usize,
                height: image.height() as usize,
                rgba: image.into_raw(),
            };
            if cancel.load(Ordering::Relaxed) {
                return Err("Spectrogram cancelled.".into());
            }
            let _ = tx.send(Event::Spectrogram(
                request.source,
                key,
                pixels,
                info,
                warnings,
            ));
            Ok(())
        })
    }
    pub(super) fn lab_controls_ui(&mut self, ui: &mut egui::Ui) {
        if self.is_finish() {
            self.finish_controls_ui(ui);
            return;
        }
        if self.kind() == Some(Kind::Normalize) {
            slider(
                ui,
                "Target peak (dBFS)",
                &mut self.lab.normalize_target_dbfs,
                -12.0..=0.0,
                0.5,
            );
            ui.label("One shared gain preserves channel balance. Silence stays silent.");
            self.stream_ui(ui);
            let label = ui.label("WAV precision");
            egui::ComboBox::from_id_salt("normalize-precision")
                .selected_text(match self.wav_encoding {
                    core::WavEncoding::Pcm16 => "16-bit PCM",
                    core::WavEncoding::Pcm24 => "24-bit PCM",
                    core::WavEncoding::Float32 => "32-bit float",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Pcm16,
                        "16-bit PCM",
                    );
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Pcm24,
                        "24-bit PCM",
                    );
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Float32,
                        "32-bit float",
                    );
                    presentation::dropdown_layer(ui, "WAV precision");
                })
                .response
                .labelled_by(label.id);
            ui.small("Source sample rate and channel count are preserved.");
            if let Some(info) = self.sources.get(self.active).and_then(|s| s.info.as_ref()) {
                if let Some(stream) = info
                    .streams
                    .iter()
                    .find(|s| s.kind == "audio" && self.stream_index.is_none_or(|i| s.index == i))
                {
                    let duration = stream.duration.unwrap_or(info.duration);
                    ui.label(format!(
                        "Original / result duration: {}",
                        presentation::duration(duration)
                    ));
                    if let (Some(rate), Some(channels)) = (stream.sample_rate, stream.channels) {
                        let sample_bytes = match self.wav_encoding {
                            core::WavEncoding::Pcm16 => 2.0,
                            core::WavEncoding::Pcm24 => 3.0,
                            core::WavEncoding::Float32 => 4.0,
                        };
                        ui.label(format!("{rate} Hz · {channels} channel(s)"));
                        ui.small(format!(
                            "Estimated WAV {:.2} MiB",
                            (duration * rate as f64 * channels as f64 * sample_bytes + 44.0)
                                / 1048576.0
                        ));
                    }
                }
            }
            return;
        }
        if self.kind() == Some(Kind::Spectrogram) {
            self.stream_ui(ui);
            let label = ui.label("Frequency axis");
            egui::ComboBox::from_id_salt("spectrogram-axis")
                .selected_text(match self.lab.spectrogram.axis {
                    core::FrequencyAxis::Logarithmic => "Logarithmic",
                    core::FrequencyAxis::Linear => "Linear",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.lab.spectrogram.axis,
                        core::FrequencyAxis::Logarithmic,
                        "Logarithmic",
                    );
                    ui.selectable_value(
                        &mut self.lab.spectrogram.axis,
                        core::FrequencyAxis::Linear,
                        "Linear",
                    );
                    presentation::dropdown_layer(ui, "Frequency axis");
                })
                .response
                .labelled_by(label.id);
            let label = ui.label("Analysis quality");
            egui::ComboBox::from_id_salt("spectrogram-quality")
                .selected_text(match self.lab.spectrogram.quality {
                    core::SpectrogramQuality::Fast => "Fast",
                    core::SpectrogramQuality::Balanced => "Balanced",
                    core::SpectrogramQuality::Fine => "Fine",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.lab.spectrogram.quality,
                        core::SpectrogramQuality::Fast,
                        "Fast",
                    );
                    ui.selectable_value(
                        &mut self.lab.spectrogram.quality,
                        core::SpectrogramQuality::Balanced,
                        "Balanced",
                    );
                    ui.selectable_value(
                        &mut self.lab.spectrogram.quality,
                        core::SpectrogramQuality::Fine,
                        "Fine",
                    );
                    presentation::dropdown_layer(ui, "Analysis quality");
                })
                .response
                .labelled_by(label.id);
            slider(
                ui,
                "Noise floor (dB)",
                &mut self.lab.spectrogram.noise_floor_db,
                -140.0..=-30.0,
                1.0,
            );
            if ui
                .add_enabled(
                    !self.sources.is_empty(),
                    egui::Button::new("Update spectrogram"),
                )
                .clicked()
            {
                if let Err(e) = self.start_spectrogram(ui.ctx()) {
                    self.notice = Some(e);
                }
            }
            ui.small("Labeled PNG · 1536 × 768 pixels");
            return;
        }
        let kind = self.kind();
        let g = &mut self.lab.generator;
        match kind {
            Some(Kind::Tone | Kind::Binaural) => {
                slider(
                    ui,
                    "Frequency (Hz)",
                    &mut g.frequency_hz,
                    1.0..=22000.0,
                    0.01,
                );
                ui.horizontal_wrapped(|ui| {
                    for (label, hz) in [
                        ("A4", 440.0),
                        ("C4", 261.63),
                        ("50 Hz", 50.0),
                        ("60 Hz", 60.0),
                        ("1 kHz", 1000.0),
                        ("17 kHz", 17000.0),
                    ] {
                        if ui.button(label).clicked() {
                            g.frequency_hz = hz;
                        }
                    }
                });
                if kind == Some(Kind::Tone) {
                    let label = ui.label("Waveform");
                    egui::ComboBox::from_id_salt("generator-waveform")
                        .selected_text(match g.waveform {
                            core::GeneratorWaveform::Sine => "Sine",
                            core::GeneratorWaveform::Square => "Square",
                            core::GeneratorWaveform::Sawtooth => "Sawtooth",
                            core::GeneratorWaveform::Triangle => "Triangle",
                        })
                        .show_ui(ui, |ui| {
                            for (v, label) in [
                                (core::GeneratorWaveform::Sine, "Sine"),
                                (core::GeneratorWaveform::Square, "Square"),
                                (core::GeneratorWaveform::Sawtooth, "Sawtooth"),
                                (core::GeneratorWaveform::Triangle, "Triangle"),
                            ] {
                                ui.selectable_value(&mut g.waveform, v, label);
                            }
                            presentation::dropdown_layer(ui, "Waveform");
                        })
                        .response
                        .labelled_by(label.id);
                } else {
                    slider(
                        ui,
                        "Right-channel offset (Hz)",
                        &mut g.beat_hz,
                        1.0..=40.0,
                        0.5,
                    );
                    ui.label(format!(
                        "Left {:.2} Hz · Right {:.2} Hz",
                        g.frequency_hz,
                        g.frequency_hz + g.beat_hz
                    ));
                    ui.small("Use headphones to hear the separate channels.");
                }
            }
            Some(Kind::Sweep) => {
                slider(
                    ui,
                    "Start frequency (Hz)",
                    &mut g.sweep_start_hz,
                    1.0..=22000.0,
                    0.01,
                );
                slider(
                    ui,
                    "End frequency (Hz)",
                    &mut g.sweep_end_hz,
                    1.0..=22000.0,
                    0.01,
                );
                ui.small("Linear frequency sweep. Descending and equal endpoints are supported.");
            }
            Some(Kind::Dtmf) => {
                let label = ui.label("Keypad sequence");
                ui.scope(|ui| {
                    let shade = if ui.visuals().dark_mode { 160 } else { 96 };
                    ui.visuals_mut().widgets.inactive.bg_stroke =
                        egui::Stroke::new(1.0, egui::Color32::from_gray(shade));
                    ui.add(
                        egui::TextEdit::singleline(&mut g.digits)
                            .char_limit(1024)
                            .desired_width(ui.available_width()),
                    )
                    .labelled_by(label.id);
                });
                ui.small("0–9, *, # and A–D produce tones; other ASCII characters are pauses.");
                ui.small("120 ms tone + 60 ms gap; pauses take 180 ms. Maximum 1024 characters.");
            }
            Some(Kind::Noise) => {
                let label = ui.label("Noise color");
                egui::ComboBox::from_id_salt("generator-noise-color")
                    .selected_text(match g.noise_color {
                        core::NoiseColor::White => "White",
                        core::NoiseColor::Pink => "Pink",
                        core::NoiseColor::Brown => "Brown",
                    })
                    .show_ui(ui, |ui| {
                        for (value, name) in [
                            (core::NoiseColor::White, "White"),
                            (core::NoiseColor::Pink, "Pink"),
                            (core::NoiseColor::Brown, "Brown"),
                        ] {
                            ui.selectable_value(&mut g.noise_color, value, name);
                        }
                        presentation::dropdown_layer(ui, "Noise color");
                    })
                    .response
                    .labelled_by(label.id);
                ui.small(match g.noise_color {
                    core::NoiseColor::White => {
                        "Even energy across frequencies; a bright, steady hiss."
                    }
                    core::NoiseColor::Pink => {
                        "Less high-frequency energy; a softer, balanced sound."
                    }
                    core::NoiseColor::Brown => "More low-frequency energy; a deeper rumble.",
                });
                ui.collapsing("Advanced", |ui| {
                    let label = ui.label("Seed");
                    ui.scope(|ui| {
                        let shade = if ui.visuals().dark_mode { 160 } else { 96 };
                        ui.visuals_mut().widgets.inactive.bg_stroke =
                            egui::Stroke::new(1.0, egui::Color32::from_gray(shade));
                        let response = ui
                            .add(
                                egui::TextEdit::singleline(&mut self.lab.noise_seed_draft)
                                    .char_limit(20)
                                    .desired_width(ui.available_width()),
                            )
                            .labelled_by(label.id);
                        if response.changed() {
                            if let Ok(seed) = self.lab.noise_seed_draft.parse::<u64>() {
                                g.noise_seed = seed;
                            }
                        }
                    });
                    ui.small("The same seed and settings reproduce the same sound.");
                });
                if self.lab.noise_seed_draft.parse::<u64>().is_err() {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        "Enter a whole seed from 0 to 18446744073709551615.",
                    );
                }
            }
            Some(Kind::Metronome) => {
                let label = ui.label("Tempo (BPM)");
                ui.add(egui::Slider::new(&mut g.bpm, 30..=260))
                    .labelled_by(label.id);
                let label = ui.label("Beats per bar");
                egui::ComboBox::from_id_salt("generator-meter")
                    .selected_text(format!("{}/4", g.beats_per_bar))
                    .show_ui(ui, |ui| {
                        for n in 2..=7 {
                            ui.selectable_value(&mut g.beats_per_bar, n, format!("{n}/4"));
                        }
                        presentation::dropdown_layer(ui, "Beats per bar");
                    })
                    .response
                    .labelled_by(label.id);
                ui.small("The first beat of each bar is accented.");
            }
            _ => {}
        }
        let label = ui.label("Volume (%)");
        ui.add(egui::Slider::new(&mut g.volume_percent, 1..=100))
            .labelled_by(label.id);
        if kind != Some(Kind::Dtmf) {
            presentation::seconds(
                ui,
                "Saved duration (mm:ss)",
                &mut g.duration_seconds,
                1.0..=300.0,
            );
        }
        ui.small("Start quietly. Playback begins only when you press Play.");
    }
    fn finish_controls_ui(&mut self, ui: &mut egui::Ui) {
        if self.kind() == Some(Kind::RemoveSilence) {
            finish_control(ui, "Quiet threshold (dBFS)", |ui| {
                ui.add(
                    egui::Slider::new(&mut self.lab.silence.threshold_dbfs, -80.0..=-10.0)
                        .step_by(1.0),
                )
            });
            finish_control(ui, "Minimum quiet time (ms)", |ui| {
                ui.add(egui::Slider::new(
                    &mut self.lab.silence.minimum_ms,
                    10..=10000,
                ))
            });
            finish_control(ui, "Padding (ms)", |ui| {
                ui.add(egui::Slider::new(
                    &mut self.lab.silence.padding_ms,
                    0..=1000,
                ))
            });
            ui.small("Remove quiet runs that meet the minimum; keep padding beside sound.");
        } else {
            ui.label("Reverse the whole selected track, including any silence.");
        }
        self.stream_ui(ui);
        let label = ui.label("WAV precision");
        egui::ComboBox::from_id_salt("finish-precision")
            .selected_text(match self.wav_encoding {
                core::WavEncoding::Pcm16 => "16-bit PCM",
                core::WavEncoding::Pcm24 => "24-bit PCM",
                core::WavEncoding::Float32 => "32-bit float",
            })
            .show_ui(ui, |ui| {
                for (value, name) in [
                    (core::WavEncoding::Pcm16, "16-bit PCM"),
                    (core::WavEncoding::Pcm24, "24-bit PCM"),
                    (core::WavEncoding::Float32, "32-bit float"),
                ] {
                    ui.selectable_value(&mut self.wav_encoding, value, name);
                }
                presentation::dropdown_layer(ui, "WAV precision");
            })
            .response
            .labelled_by(label.id);
        ui.small("Source sample rate and channels are preserved. No fades are added.");
        if let Some(duration) = self.selected_duration() {
            ui.label(format!(
                "Source duration: {}",
                presentation::duration(duration)
            ));
            if self.kind() == Some(Kind::Reverse) {
                ui.small("Result duration is unchanged. Preview starts at the original ending.");
            } else {
                ui.small("Result duration is measured after quiet gaps are removed.");
            }
        }
        ui.small("For large files, use Trim audio first. Up to 256 MiB of decoded audio can be processed.");
    }
    pub(super) fn lab_result_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.strong(if self.result.is_some() {
            "Saved result"
        } else if self.is_generator() {
            "Sound summary"
        } else {
            "Spectrogram"
        });
        if self.is_generator() {
            match self.kind().and_then(generator_kind).map(|k| {
                if self.kind() == Some(Kind::Noise)
                    && self.lab.noise_seed_draft.parse::<u64>().is_err()
                {
                    Err("Enter a valid seed to calculate and save this sound.".into())
                } else {
                    core::generator_summary(k, &self.lab.generator)
                }
            }) {
                Some(Ok(summary)) => {
                    ui.label(format!("Duration {:.2} seconds", summary.duration_seconds));
                    ui.label(format!(
                        "{} Hz · {} channel(s) · 16-bit PCM",
                        summary.sample_rate, summary.channels
                    ));
                    ui.label(format!(
                        "Estimated WAV {:.2} MiB",
                        summary.output_bytes as f64 / 1048576.0
                    ));
                    if self.kind() == Some(Kind::Tone) {
                        let midi = 69.0 + 12.0 * (self.lab.generator.frequency_hz / 440.0).log2();
                        let rounded = midi.round() as i32;
                        let names = [
                            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                        ];
                        ui.label(format!(
                            "Nearest note {}{}",
                            names[rounded.rem_euclid(12) as usize],
                            rounded.div_euclid(12) - 1
                        ));
                    }
                }
                Some(Err(error)) => {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                None => {}
            }
        }
        if self.kind() == Some(Kind::Spectrogram) {
            if let Some((_, _, texture, info, warnings)) = self
                .spectrogram_preview
                .as_ref()
                .filter(|(p, k, _, _, _)| self.active_source_matches(p) && *k == self.lab_key())
            {
                spectrogram_metadata(ui, info, warnings);
                ui.add(
                    egui::Image::new(texture)
                        .alt_text("Audio spectrogram preview")
                        .fit_to_exact_size(presentation::fit(
                            texture.size_vec2(),
                            vec2(ui.available_width(), 300.0),
                        )),
                );
            } else {
                ui.label("Update the spectrogram to view frequency energy over time.");
            }
        }
        if let Some(result) = &self.result {
            ui.separator();
            ui.label(file_name(&result.output));
            if ui.button("Open result").clicked() {
                self.open_result = Some(result.output.clone());
            }
            for warning in &result.warnings {
                ui.label(warning);
            }
            if self.kind() == Some(Kind::Spectrogram) {
                ui.label("Spectrogram image saved · PNG");
                if self.spectrogram_preview.is_none() {
                    spectrogram_metadata(ui, &result.info, &[]);
                }
            } else {
                presentation::info_ui_with_caption(
                    ui,
                    &result.info,
                    dark,
                    None,
                    "Generated locally · new WAV file",
                );
            }
        }
    }
}
fn finish_control(
    ui: &mut egui::Ui,
    label: &str,
    control: impl FnOnce(&mut egui::Ui) -> egui::Response,
) {
    if ui.available_width() >= 360.0 {
        ui.horizontal(|ui| {
            let label = ui.add_sized(
                [160.0, ui.spacing().interact_size.y],
                egui::Label::new(label).wrap(),
            );
            control(ui).labelled_by(label.id);
        });
    } else {
        let label = ui.label(label);
        control(ui).labelled_by(label.id);
    }
}
fn slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
) {
    let label = ui.label(label);
    ui.add(egui::Slider::new(value, range).step_by(step))
        .labelled_by(label.id);
}

fn spectrogram_metadata(ui: &mut egui::Ui, info: &core::MediaInfo, warnings: &[String]) {
    if let Some(duration) = info
        .tags
        .get("source_duration_seconds")
        .and_then(|s| s.parse::<f64>().ok())
    {
        ui.label(format!(
            "Source duration {}",
            presentation::duration(duration)
        ));
    }
    if let Some(rate) = info.tags.get("source_sample_rate") {
        ui.label(format!("Source sample rate {rate} Hz"));
    }
    ui.label(
        match info
            .tags
            .get("strongest_frequency_hz")
            .and_then(|s| s.parse::<f64>().ok())
        {
            Some(hz) => format!("Approximate strongest frequency {hz:.1} Hz"),
            None => "No strongest frequency · silence".into(),
        },
    );
    for warning in warnings {
        if warning.starts_with("Time-sampled") {
            ui.label(warning);
        } else {
            ui.small(warning);
        }
    }
}
