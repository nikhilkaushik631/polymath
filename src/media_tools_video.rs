//! Focused native Video forms; rendering and export share the core option types.
use super::presentation::{checkbox, dropdown_layer, duration, fit, info_ui, row, scalar, seconds};
use super::*;

impl MediaTools {
    pub(super) fn is_video_transform(&self) -> bool {
        matches!(
            self.kind(),
            Some(
                Kind::VideoResize
                    | Kind::VideoCrop
                    | Kind::VideoRotate
                    | Kind::VideoSpeed
                    | Kind::VideoConvert
                    | Kind::VideoCompress
            )
        )
    }
    pub(super) fn is_frame_tool(&self) -> bool {
        matches!(self.kind(), Some(Kind::VideoFrames | Kind::VideoThumbnails))
    }
    pub(super) fn active_source_matches(&self, path: &Path) -> bool {
        self.sources
            .get(self.active)
            .is_some_and(|s| s.path == path)
    }
    pub(super) fn reset_video_preset(&mut self, kind: Kind) {
        if self.is_video_transform() {
            self.video_options = core::VideoOptions::default();
            match kind {
                Kind::VideoResize | Kind::VideoCompress => {
                    self.video_options.scale_percent = 50;
                    self.video_options.quality = core::VideoQuality::Medium;
                }
                Kind::VideoCrop => self.video_options.crop = core::VideoCrop::Square,
                Kind::VideoRotate => self.video_options.rotation = 90,
                Kind::VideoSpeed => self.video_options.speed = 2.0,
                _ => {}
            }
        }
        if self.is_frame_tool() {
            self.frames_mode = if kind == Kind::VideoThumbnails {
                "sheet"
            } else {
                "current"
            }
            .into();
            self.frames_count = 12;
            self.frames_columns = 4;
            self.frames_seconds = 0.0;
            self.frames_format = core::FrameFormat::Jpeg;
        }
    }
    pub(super) fn frame_options(&self) -> core::FrameOptions {
        core::FrameOptions {
            mode: match self.frames_mode.as_str() {
                "many" => core::FrameMode::Many {
                    count: self.frames_count,
                },
                "sheet" => core::FrameMode::Sheet {
                    count: self.frames_count,
                    columns: self.frames_columns,
                },
                _ => core::FrameMode::Current {
                    seconds: self.frames_seconds,
                },
            },
            format: self.frames_format,
        }
    }
    pub(super) fn video_parameters(&self) -> serde_json::Value {
        let v = &self.video_options;
        serde_json::json!({"video_start":v.start,"video_end":v.end,"video_crop":crop_name(v.crop),"video_crop_x":v.crop_x,"video_crop_y":v.crop_y,"video_rotation":v.rotation,"video_flip_horizontal":v.flip_horizontal,"video_flip_vertical":v.flip_vertical,"video_scale_percent":v.scale_percent,"video_speed":v.speed,"video_quality":quality_name(v.quality),"video_fps":v.fps,"video_remove_audio":v.remove_audio,"video_format":format_name(v.format),"frames_mode":self.frames_mode,"frames_seconds":self.frames_seconds,"frames_count":self.frames_count,"frames_columns":self.frames_columns,"frames_format":frame_format_name(self.frames_format)})
    }
    pub(super) fn video_key(&self) -> String {
        format!(
            "{}:{}:{}",
            self.selected.map(|i| TOOLS[i].id).unwrap_or(""),
            self.preview_seconds,
            self.video_parameters()
        )
    }
    pub(super) fn video_summary_value(&self) -> serde_json::Value {
        if !self.is_video_transform() {
            return serde_json::Value::Null;
        }
        self.sources
            .get(self.active)
            .and_then(|s| s.info.as_ref())
            .and_then(|info| core::video_summary(info, &self.video_options).ok())
            .and_then(|summary| serde_json::to_value(summary).ok())
            .unwrap_or(serde_json::Value::Null)
    }
    pub(super) fn start_video_preview(&mut self, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let path = self
            .sources
            .get(self.active)
            .ok_or("Choose a video first.")?
            .path
            .clone();
        let options = self.video_options.clone();
        let frame_options = self.frame_options();
        let frames = self.is_frame_tool();
        let seconds = if frames {
            self.frames_seconds
        } else {
            self.preview_seconds
        };
        let key = self.video_key();
        self.spawn(ctx, "Preparing video preview…", move |tx, cancel| {
            let original = decode_frame(core::thumbnail(&path, seconds, &cancel)?)?;
            if cancel.load(Ordering::Relaxed) {
                return Err("Video preview cancelled.".into());
            }
            let result = decode_frame(if frames {
                core::frames_thumbnail(&path, &frame_options, &cancel)?
            } else {
                core::transformed_thumbnail(&path, &options, seconds, &cancel)?
            })?;
            if cancel.load(Ordering::Relaxed) {
                return Err("Video preview cancelled.".into());
            }
            let _ = tx.send(Event::VideoPreview(path, key, seconds, original, result));
            Ok(())
        })
    }
    pub(super) fn video_controls_ui(&mut self, ui: &mut egui::Ui, kind: Kind, dark: bool) {
        if self.is_frame_tool() {
            self.frames_controls_ui(ui);
            return;
        }
        match kind {
            Kind::VideoResize => self.video_scale_ui(ui),
            Kind::VideoCrop => self.video_crop_ui(ui),
            Kind::VideoRotate => self.video_rotation_ui(ui),
            Kind::VideoSpeed => self.video_speed_ui(ui),
            Kind::VideoConvert => self.video_format_ui(ui),
            Kind::VideoCompress => {
                self.video_quality_ui(ui);
                self.video_scale_ui(ui);
                ui.label(RichText::new("Smaller dimensions and lower quality usually reduce file size. Results vary by source.").small());
            }
            _ => {}
        }
        self.video_prediction_ui(ui);
        ui.add_space(8.0);
        ui.collapsing("More video settings", |ui| {
            if !matches!(kind, Kind::VideoResize | Kind::VideoCompress) {
                self.video_scale_ui(ui);
            }
            if kind != Kind::VideoCrop {
                self.video_crop_ui(ui);
            }
            if kind != Kind::VideoRotate {
                self.video_rotation_ui(ui);
            }
            if kind != Kind::VideoSpeed {
                self.video_speed_ui(ui);
            }
            if kind != Kind::VideoCompress {
                self.video_quality_ui(ui);
            }
            if kind != Kind::VideoConvert {
                self.video_format_ui(ui);
            }
            let label = ui.label("Frame rate");
            egui::ComboBox::from_id_salt("media-video-fps")
                .selected_text(format!("{} fps", self.video_options.fps))
                .show_ui(ui, |ui| {
                    for fps in [24, 30, 60] {
                        ui.selectable_value(&mut self.video_options.fps, fps, format!("{fps} fps"));
                    }
                    dropdown_layer(ui, "Frame rate");
                })
                .response
                .labelled_by(label.id);
            checkbox(ui, &mut self.video_options.remove_audio, "Remove audio");
            let mut trim = self.video_options.start.is_some() || self.video_options.end.is_some();
            if checkbox(ui, &mut trim, "Trim video range").changed() {
                if trim {
                    self.video_options.start = Some(0.0);
                    self.video_options.end = self.selected_duration();
                } else {
                    self.video_options.start = None;
                    self.video_options.end = None;
                }
            }
            if trim {
                let limit = self.selected_duration().unwrap_or(21600.0).min(21600.0);
                let mut start = self.video_options.start.unwrap_or(0.0);
                let mut end = self.video_options.end.unwrap_or(limit);
                seconds(ui, "Video start (mm:ss)", &mut start, 0.0..=limit);
                seconds(ui, "Video end (mm:ss)", &mut end, 0.0..=limit);
                self.video_options.start = Some(start);
                self.video_options.end = Some(end);
            }
        });
        let mut adjustments = Vec::new();
        if self.video_options.crop != core::VideoCrop::Original {
            adjustments.push(format!("Crop {}", crop_label(self.video_options.crop)));
        }
        if self.video_options.rotation != 0 {
            adjustments.push(format!("{}° turn", self.video_options.rotation));
        }
        if self.video_options.flip_horizontal {
            adjustments.push("Horizontal flip".into());
        }
        if self.video_options.flip_vertical {
            adjustments.push("Vertical flip".into());
        }
        if (self.video_options.speed - 1.0).abs() > f64::EPSILON {
            adjustments.push(format!("{}× speed", self.video_options.speed));
        }
        if self.video_options.start.is_some() || self.video_options.end.is_some() {
            adjustments.push("Trimmed range".into());
        }
        if self.video_options.remove_audio {
            adjustments.push("No audio".into());
        }
        if !adjustments.is_empty() {
            ui.label(
                RichText::new(adjustments.join(" · "))
                    .small()
                    .color(ui_kit::chrome(dark).muted),
            );
        }
    }
    fn video_preview_controls_ui(&mut self, ui: &mut egui::Ui) {
        let start = self.video_options.start.unwrap_or(0.0);
        let end = self
            .video_options
            .end
            .or(self.selected_duration())
            .unwrap_or(21600.0)
            .max(start);
        let busy = self.is_busy();
        let mut update = false;
        ui.add_enabled_ui(!busy, |ui| {
            let controls = |ui: &mut egui::Ui, seconds_value: &mut f64| {
                seconds(ui, "Preview time (mm:ss)", seconds_value,
                    start..=(end - 0.001).max(start));
            };
            if ui.available_width() >= 350.0 {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(vec2(170.0, 0.0),
                        egui::Layout::top_down(egui::Align::Min), |ui| {
                            controls(ui, &mut self.preview_seconds);
                        });
                    update = ui.add_enabled(!self.sources.is_empty(),
                        egui::Button::new("Update preview"))
                        .on_hover_text("Preview uses the selected source time. Saving processes the whole selected range.")
                        .clicked();
                });
            } else {
                controls(ui, &mut self.preview_seconds);
                update = ui.add_enabled(!self.sources.is_empty(),
                    egui::Button::new("Update preview"))
                    .on_hover_text("Preview uses the selected source time. Saving processes the whole selected range.")
                    .clicked();
            }
        });
        if update {
            if let Err(error) = self.start_video_preview(ui.ctx()) {
                self.notice = Some(error);
            }
        }
    }
    fn frames_controls_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Frame output");
        egui::ComboBox::from_id_salt("media-frame-mode")
            .selected_text(match self.frames_mode.as_str() {
                "many" => "Many frames · ZIP",
                "sheet" => "Thumbnail sheet",
                _ => "Current frame",
            })
            .show_ui(ui, |ui| {
                for (key, label) in [
                    ("current", "Current frame"),
                    ("many", "Many frames · ZIP"),
                    ("sheet", "Thumbnail sheet"),
                ] {
                    ui.selectable_value(&mut self.frames_mode, key.into(), label);
                }
                dropdown_layer(ui, "Frame output");
            })
            .response
            .labelled_by(label.id);
        let limit = (self.selected_duration().unwrap_or(21600.0).min(21600.0) - 0.001).max(0.0);
        seconds(
            ui,
            if self.frames_mode == "current" {
                "Frame time (mm:ss)"
            } else {
                "Original preview time (mm:ss)"
            },
            &mut self.frames_seconds,
            0.0..=limit,
        );
        let label = ui.label(if self.frames_mode == "current" {
            "Seek video"
        } else {
            "Seek original preview"
        });
        ui.add(
            egui::Slider::new(&mut self.frames_seconds, 0.0..=limit)
                .step_by(0.05)
                .show_value(false),
        )
        .labelled_by(label.id);
        if self.frames_mode != "current" {
            let label = ui.label("Frame count");
            ui.add(egui::DragValue::new(&mut self.frames_count).range(2..=300))
                .labelled_by(label.id);
            if self.frames_mode == "sheet" {
                let label = ui.label("Sheet columns");
                ui.add(egui::DragValue::new(&mut self.frames_columns).range(1..=10))
                    .labelled_by(label.id);
            }
            ui.label(RichText::new("Export samples the full video evenly; this time only changes the original preview.").small());
        }
        let label = ui.label("Image format");
        egui::ComboBox::from_id_salt("media-frame-format")
            .selected_text(frame_format_name(self.frames_format).to_uppercase())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.frames_format, core::FrameFormat::Jpeg, "JPEG");
                ui.selectable_value(&mut self.frames_format, core::FrameFormat::Png, "PNG");
                dropdown_layer(ui, "Image format");
            })
            .response
            .labelled_by(label.id);
        if self.frames_mode == "many" {
            ui.label(
                RichText::new(format!(
                    "Saves one ZIP containing {} images.",
                    self.frames_count
                ))
                .small(),
            );
        }
        if ui
            .add_enabled(
                !self.sources.is_empty(),
                egui::Button::new("Update preview"),
            )
            .clicked()
        {
            if let Err(e) = self.start_video_preview(ui.ctx()) {
                self.notice = Some(e);
            }
        }
    }
    fn video_scale_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Video size (%)");
        ui.add(egui::Slider::new(&mut self.video_options.scale_percent, 20..=100).step_by(5.0))
            .labelled_by(label.id);
    }
    fn video_crop_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Crop ratio");
        egui::ComboBox::from_id_salt("media-video-crop")
            .selected_text(crop_label(self.video_options.crop))
            .show_ui(ui, |ui| {
                for crop in [
                    core::VideoCrop::Original,
                    core::VideoCrop::Square,
                    core::VideoCrop::Portrait9x16,
                    core::VideoCrop::Portrait4x5,
                    core::VideoCrop::Landscape16x9,
                    core::VideoCrop::Landscape4x3,
                ] {
                    ui.selectable_value(&mut self.video_options.crop, crop, crop_label(crop));
                }
                dropdown_layer(ui, "Crop ratio");
            })
            .response
            .labelled_by(label.id);
        if self.video_options.crop != core::VideoCrop::Original {
            for (name, value) in [
                ("Horizontal position (%)", &mut self.video_options.crop_x),
                ("Vertical position (%)", &mut self.video_options.crop_y),
            ] {
                let label = ui.label(name);
                ui.add(egui::Slider::new(value, 0..=100))
                    .labelled_by(label.id);
            }
        }
    }
    fn video_rotation_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Clockwise rotation");
        egui::ComboBox::from_id_salt("media-video-rotation")
            .selected_text(format!("{}°", self.video_options.rotation))
            .show_ui(ui, |ui| {
                for degrees in [0, 90, 180, 270] {
                    ui.selectable_value(
                        &mut self.video_options.rotation,
                        degrees,
                        format!("{degrees}°"),
                    );
                }
                dropdown_layer(ui, "Clockwise rotation");
            })
            .response
            .labelled_by(label.id);
        checkbox(
            ui,
            &mut self.video_options.flip_horizontal,
            "Flip horizontal",
        );
        checkbox(ui, &mut self.video_options.flip_vertical, "Flip vertical");
    }
    fn video_speed_ui(&mut self, ui: &mut egui::Ui) {
        scalar(
            ui,
            "Video speed multiplier",
            &mut self.video_options.speed,
            0.25..=4.0,
            0.25,
            "×",
        );
        ui.label(RichText::new("Audio pitch is preserved. The result duration changes.").small());
    }
    fn video_quality_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Video quality");
        egui::ComboBox::from_id_salt("media-video-quality")
            .selected_text(quality_label(self.video_options.quality))
            .show_ui(ui, |ui| {
                for q in [
                    core::VideoQuality::High,
                    core::VideoQuality::Medium,
                    core::VideoQuality::Small,
                ] {
                    ui.selectable_value(&mut self.video_options.quality, q, quality_label(q));
                }
                dropdown_layer(ui, "Video quality");
            })
            .response
            .labelled_by(label.id);
    }
    fn video_format_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Video format");
        egui::ComboBox::from_id_salt("media-video-format")
            .selected_text(match self.video_options.format {
                core::VideoFormat::Mp4 => "MP4",
                core::VideoFormat::WebM => "WebM",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.video_options.format,
                    core::VideoFormat::Mp4,
                    "MP4",
                );
                ui.selectable_value(
                    &mut self.video_options.format,
                    core::VideoFormat::WebM,
                    "WebM",
                );
                dropdown_layer(ui, "Video format");
            })
            .response
            .labelled_by(label.id);
    }
    fn video_prediction_ui(&self, ui: &mut egui::Ui) {
        if let Some(info) = self.sources.get(self.active).and_then(|s| s.info.as_ref()) {
            match core::video_summary(info, &self.video_options) {
                Ok(summary) => {
                    row(
                        ui,
                        "Result size",
                        format!("{} × {} pixels", summary.width, summary.height),
                    );
                    row(ui, "Result duration", duration(summary.output_duration));
                }
                Err(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
            }
        } else {
            ui.label(
                RichText::new("Inspect the source for output dimensions and duration.").small(),
            );
        }
    }
    pub(super) fn video_result_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.label(RichText::new("Frame preview").strong());
        if self.is_video_transform() {
            self.video_preview_controls_ui(ui);
        }
        if let Some(preview) = self
            .video_preview
            .as_ref()
            .filter(|p| self.active_source_matches(&p.path))
        {
            ui.label(RichText::new(format!("Source time {}", duration(preview.seconds))).small());
            if self.is_frame_tool() && self.frames_mode != "current" {
                ui.label(
                    RichText::new(if self.frames_count > 12 {
                        "Contact preview samples 12 frames. Export includes the full chosen count."
                    } else {
                        "Contact preview shows the chosen frames across the source."
                    })
                    .small(),
                );
            }
            let current = preview.key == self.video_key();
            let original = |ui: &mut egui::Ui| {
                ui.label("Original frame");
                ui.add(
                    egui::Image::new(&preview.original)
                        .alt_text("Original video frame")
                        .fit_to_exact_size(fit(
                            preview.original.size_vec2(),
                            vec2(ui.available_width(), 150.0),
                        )),
                );
            };
            let result = |ui: &mut egui::Ui| {
                ui.label(if self.is_frame_tool() {
                    "Frame output preview"
                } else {
                    "Result frame"
                });
                if let Some(texture) = preview.result.as_ref().filter(|_| current) {
                    ui.add(
                        egui::Image::new(texture)
                            .alt_text("Processed video preview")
                            .fit_to_exact_size(fit(
                                texture.size_vec2(),
                                vec2(ui.available_width(), 180.0),
                            )),
                    );
                } else {
                    ui.label(
                        RichText::new("Settings changed. Update preview to see the result.")
                            .small()
                            .color(ui_kit::chrome(dark).muted),
                    );
                }
            };
            if ui.available_width() >= 350.0 {
                ui.columns(2, |columns| {
                    original(&mut columns[0]);
                    result(&mut columns[1]);
                });
            } else {
                original(ui);
                ui.add_space(8.0);
                result(ui);
            }
        } else {
            ui.label("Update preview to compare the source and result.");
        }
        if let Some(result) = &self.result {
            ui.add_space(10.0);
            ui.separator();
            ui.label(RichText::new("Saved result").strong());
            ui.label(file_name(&result.output));
            if ui.button("Open result").clicked() {
                self.open_result = Some(result.output.clone());
            }
            for warning in &result.warnings {
                ui.label(warning);
            }
            let is_frames = self.is_frame_tool();
            if is_frames {
                ui.label(
                    RichText::new(
                        if result
                            .output
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
                        {
                            "Frame collection saved · ZIP"
                        } else {
                            "Frame image saved"
                        },
                    )
                    .small(),
                );
            }
            ui.collapsing("Output details", |ui| info_ui(ui, &result.info, dark, None));
        } else if let Some(info) = self.sources.get(self.active).and_then(|s| s.info.as_ref()) {
            ui.add_space(10.0);
            ui.collapsing("Source media", |ui| info_ui(ui, info, dark, None));
        }
    }
}
fn decode_frame(bytes: Vec<u8>) -> Result<FramePixels, String> {
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|e| format!("Could not decode video preview: {e}"))?
        .to_rgba8();
    let (width, height) = image.dimensions();
    if width > 640 || height > 640 {
        return Err("Video preview exceeded its bounded dimensions.".into());
    }
    Ok(FramePixels {
        width: width as usize,
        height: height as usize,
        rgba: image.into_raw(),
    })
}
pub(super) fn crop_name(c: core::VideoCrop) -> &'static str {
    match c {
        core::VideoCrop::Original => "original",
        core::VideoCrop::Square => "square",
        core::VideoCrop::Portrait9x16 => "portrait_9_16",
        core::VideoCrop::Portrait4x5 => "portrait_4_5",
        core::VideoCrop::Landscape16x9 => "landscape_16_9",
        core::VideoCrop::Landscape4x3 => "landscape_4_3",
    }
}
fn crop_label(c: core::VideoCrop) -> &'static str {
    match c {
        core::VideoCrop::Original => "Original",
        core::VideoCrop::Square => "1:1 · Square",
        core::VideoCrop::Portrait9x16 => "9:16 · Portrait",
        core::VideoCrop::Portrait4x5 => "4:5 · Portrait",
        core::VideoCrop::Landscape16x9 => "16:9 · Landscape",
        core::VideoCrop::Landscape4x3 => "4:3 · Landscape",
    }
}
pub(super) fn parse_crop(s: &str) -> Result<core::VideoCrop, String> {
    Ok(match s {
        "original" => core::VideoCrop::Original,
        "square" => core::VideoCrop::Square,
        "portrait_9_16" => core::VideoCrop::Portrait9x16,
        "portrait_4_5" => core::VideoCrop::Portrait4x5,
        "landscape_16_9" => core::VideoCrop::Landscape16x9,
        "landscape_4_3" => core::VideoCrop::Landscape4x3,
        _ => return Err("Unknown video_crop ratio.".into()),
    })
}
pub(super) fn quality_name(q: core::VideoQuality) -> &'static str {
    match q {
        core::VideoQuality::High => "high",
        core::VideoQuality::Medium => "medium",
        core::VideoQuality::Small => "small",
    }
}
fn quality_label(q: core::VideoQuality) -> &'static str {
    match q {
        core::VideoQuality::High => "High",
        core::VideoQuality::Medium => "Medium",
        core::VideoQuality::Small => "Small file",
    }
}
pub(super) fn parse_quality(s: &str) -> Result<core::VideoQuality, String> {
    Ok(match s {
        "high" => core::VideoQuality::High,
        "medium" => core::VideoQuality::Medium,
        "small" => core::VideoQuality::Small,
        _ => return Err("video_quality must be high, medium or small.".into()),
    })
}
pub(super) fn format_name(f: core::VideoFormat) -> &'static str {
    match f {
        core::VideoFormat::Mp4 => "mp4",
        core::VideoFormat::WebM => "webm",
    }
}
pub(super) fn parse_format(s: &str) -> Result<core::VideoFormat, String> {
    Ok(match s {
        "mp4" => core::VideoFormat::Mp4,
        "webm" => core::VideoFormat::WebM,
        _ => return Err("video_format must be mp4 or webm.".into()),
    })
}
pub(super) fn frame_format_name(f: core::FrameFormat) -> &'static str {
    match f {
        core::FrameFormat::Jpeg => "jpeg",
        core::FrameFormat::Png => "png",
    }
}
pub(super) fn validate_options(o: &core::VideoOptions) -> Result<(), String> {
    if o.start
        .is_some_and(|n| !n.is_finite() || !(0.0..=21600.0).contains(&n))
        || o.end
            .is_some_and(|n| !n.is_finite() || !(0.0..=21600.0).contains(&n))
    {
        return Err("Video start/end must be finite and between 0 and 21600 seconds.".into());
    }
    if o.end.is_some_and(|end| end - o.start.unwrap_or(0.0) < 0.05) {
        return Err("Video end must be at least 0.05 seconds after start.".into());
    }
    if o.crop_x > 100 || o.crop_y > 100 {
        return Err("Video crop position must be 0 to 100 percent.".into());
    }
    if !matches!(o.rotation, 0 | 90 | 180 | 270) {
        return Err("Video rotation must be 0, 90, 180 or 270.".into());
    }
    if !(20..=100).contains(&o.scale_percent) || o.scale_percent % 5 != 0 {
        return Err("Video scale must be 20 to 100 percent in steps of 5.".into());
    }
    if !o.speed.is_finite()
        || !(0.25..=4.0).contains(&o.speed)
        || (o.speed * 4.0 - (o.speed * 4.0).round()).abs() > 1e-9
    {
        return Err("Video speed must be 0.25 to 4 in steps of 0.25.".into());
    }
    if !matches!(o.fps, 24 | 30 | 60) {
        return Err("Video frame rate must be 24, 30 or 60.".into());
    }
    Ok(())
}
