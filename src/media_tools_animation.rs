//! Original animation forms, ordered still-image queue and explicit local preview.
use super::*;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub(super) struct AnimationOptions {
    pub extract_all: bool,
    pub frame_index: usize,
    pub make: core::GifMakeOptions,
    pub video: core::VideoGifOptions,
    pub background_hex: String,
}
impl Default for AnimationOptions {
    fn default() -> Self {
        Self {
            extract_all: false,
            frame_index: 0,
            make: core::GifMakeOptions::default(),
            video: core::VideoGifOptions::default(),
            background_hex: "#FFFFFF".into(),
        }
    }
}
pub(super) struct AnimationFrame {
    pub texture: egui::TextureHandle,
    pub delay_cs: u16,
    pub index: usize,
}
pub(super) struct AnimationPreview {
    pub key: String,
    pub frames: Vec<AnimationFrame>,
    pub truncated: bool,
}
#[derive(Default)]
pub(super) struct AnimationState {
    pub options: AnimationOptions,
    pub images: Vec<PathBuf>,
    pub active_image: usize,
    pub summary: Option<core::AnimationSummary>,
    pub info: Option<core::GifInfo>,
    pub preview: Option<AnimationPreview>,
    pub playing: bool,
    pub current_frame: usize,
    pub next_frame: Option<Instant>,
}
pub(super) struct AnimationEdits {
    pub options: AnimationOptions,
    pub order: Option<Vec<usize>>,
    pub active: Option<usize>,
}
fn quality_name(value: core::GifQuality) -> &'static str {
    match value {
        core::GifQuality::Best => "best",
        core::GifQuality::Balanced => "balanced",
        core::GifQuality::Fast => "fast",
    }
}
impl AnimationOptions {
    pub fn parameters(&self) -> serde_json::Map<String, serde_json::Value> {
        serde_json::json!({
            "gif_extract_mode":if self.extract_all {"all"} else {"current"},
            "gif_frame_index":self.frame_index,"gif_width":self.make.width,
            "gif_height":self.make.height,"gif_fit":if self.make.fit==core::GifFit::Fit {"fit"}else{"fill"},
            "gif_background":self.make.background,"gif_delay_ms":self.make.delay_ms,
            "gif_loop_forever":self.make.loop_forever,"gif_quality":quality_name(self.make.quality),
            "gif_video_start":self.video.start,"gif_video_end":self.video.end,
            "gif_video_width":self.video.width,"gif_video_fps":self.video.fps
        }).as_object().cloned().unwrap_or_default()
    }
    fn validate(&self) -> Result<(), String> {
        let (w, h) = (self.make.width, self.make.height);
        if (w == 0) != (h == 0) || w > 4096 || h > 4096 || u64::from(w) * u64::from(h) > 4_000_000 {
            return Err(
                "Use automatic size or a canvas up to 4096 pixels per side and 4 million pixels."
                    .into(),
            );
        }
        if !(20..=10000).contains(&self.make.delay_ms) || self.make.delay_ms % 10 != 0 {
            return Err("Frame delay must be 20–10000 ms in 10 ms steps.".into());
        }
        if self.frame_index >= 1000 {
            return Err("Frame index must be below 1000.".into());
        }
        if !self.video.start.is_finite() || self.video.start < 0.0 || self.video.start > 21600.0 {
            return Err("Video start must be between 0 and 21600 seconds.".into());
        }
        if self.video.end.is_some_and(|end| {
            !end.is_finite() || end <= self.video.start || end - self.video.start > 60.0
        }) {
            return Err("Choose a video interval longer than zero and at most 60 seconds.".into());
        }
        if self.video.width > 4096 || !(1..=30).contains(&self.video.fps) {
            return Err(
                "Use automatic width or up to 4096 pixels, and 1–30 frames per second.".into(),
            );
        }
        Ok(())
    }
}
impl MediaTools {
    pub(super) fn is_animation(&self) -> bool {
        matches!(
            self.kind(),
            Some(Kind::GifFrames | Kind::GifMaker | Kind::VideoGif)
        )
    }
    pub(super) fn animation_paths(&self) -> Result<Vec<PathBuf>, String> {
        if self.kind() == Some(Kind::GifMaker) {
            if self.animation.images.is_empty() {
                return Err("Add at least one still image.".into());
            }
            Ok(self.animation.images.clone())
        } else {
            self.paths()
        }
    }
    pub(super) fn animation_request(&self) -> Result<core::AnimationRequest, String> {
        let o = &self.animation.options;
        o.validate()?;
        let operation = match self.kind() {
            Some(Kind::GifFrames) => core::AnimationOperation::Extract {
                mode: if o.extract_all {
                    core::GifExtractMode::All
                } else {
                    core::GifExtractMode::Current {
                        index: o.frame_index,
                    }
                },
            },
            Some(Kind::GifMaker) => core::AnimationOperation::Images {
                options: o.make.clone(),
            },
            Some(Kind::VideoGif) => {
                let mut options = o.video.clone();
                options.loop_forever = o.make.loop_forever;
                options.quality = o.make.quality;
                core::AnimationOperation::Video { options }
            }
            _ => return Err("Choose an animation tool.".into()),
        };
        Ok(core::AnimationRequest {
            sources: self.animation_paths()?,
            operation,
        })
    }
    pub(super) fn animation_key(&self) -> String {
        let mut values = self.animation.options.parameters();
        if self.kind() == Some(Kind::GifFrames) {
            values.remove("gif_extract_mode");
            values.remove("gif_frame_index");
        }
        format!(
            "{}:{:?}:{}",
            self.selected.map(|i| TOOLS[i].id).unwrap_or(""),
            self.animation_paths().unwrap_or_default(),
            serde_json::Value::Object(values)
        )
    }
    pub(super) fn invalidate_animation(&mut self) {
        self.animation.playing = false;
        self.animation.next_frame = None;
        let key = self.animation_key();
        if self.animation.preview.as_ref().is_none_or(|p| p.key != key) {
            self.animation.preview = None;
            self.animation.summary = None;
            self.animation.info = None;
            self.animation.current_frame = 0;
        }
    }
    pub(super) fn animation_inspect_value(&self) -> serde_json::Value {
        serde_json::json!({"ready":self.animation.preview.as_ref().is_some_and(|p|p.key==self.animation_key()),"playing":self.animation.playing,"current_frame":self.animation.current_frame,"preview_frames":self.animation.preview.as_ref().map_or(0,|p|p.frames.len()),"truncated":self.animation.preview.as_ref().is_some_and(|p|p.truncated),"summary":self.animation.summary,"gif_info":self.animation.info})
    }
    pub(super) fn animation_configure(
        &self,
        mut value: serde_json::Value,
    ) -> Result<(AnimationEdits, serde_json::Value), String> {
        let mut o = self.animation.options.clone();
        let map = value.as_object_mut().ok_or("Options must be an object.")?;
        macro_rules! take {
            ($key:literal,$target:expr,$typ:ty) => {
                if let Some(v) = map.remove($key) {
                    $target = serde_json::from_value::<$typ>(v)
                        .map_err(|_| concat!("Invalid ", $key, "."))?;
                }
            };
        }
        take!("gif_width", o.make.width, u32);
        take!("gif_height", o.make.height, u32);
        take!("gif_frame_index", o.frame_index, usize);
        take!("gif_delay_ms", o.make.delay_ms, u32);
        take!("gif_background", o.make.background, [u8; 3]);
        take!("gif_loop_forever", o.make.loop_forever, bool);
        take!("gif_video_start", o.video.start, f64);
        take!("gif_video_end", o.video.end, Option<f64>);
        take!("gif_video_width", o.video.width, u32);
        take!("gif_video_fps", o.video.fps, u32);
        if let Some(v) = map.remove("gif_extract_mode") {
            o.extract_all = match v.as_str() {
                Some("all") => true,
                Some("current") => false,
                _ => return Err("Choose current or all GIF frames.".into()),
            };
        }
        if let Some(v) = map.remove("gif_fit") {
            o.make.fit = match v.as_str() {
                Some("fit") => core::GifFit::Fit,
                Some("fill") => core::GifFit::Fill,
                _ => return Err("Choose fit or fill.".into()),
            };
        }
        if let Some(v) = map.remove("gif_quality") {
            o.make.quality = match v.as_str() {
                Some("best") => core::GifQuality::Best,
                Some("balanced") => core::GifQuality::Balanced,
                Some("fast") => core::GifQuality::Fast,
                _ => return Err("Choose best, balanced or fast palette quality.".into()),
            };
        }
        let order = map
            .remove("gif_source_order")
            .map(serde_json::from_value::<Vec<usize>>)
            .transpose()
            .map_err(|_| "Invalid GIF image order.")?;
        let active = map
            .remove("gif_active_index")
            .map(serde_json::from_value::<usize>)
            .transpose()
            .map_err(|_| "Invalid GIF active image.")?;
        if order.is_some() || active.is_some() {
            if self.kind() != Some(Kind::GifMaker) {
                return Err("GIF image order applies to Images to GIF.".into());
            }
        }
        if let Some(order) = &order {
            let mut sorted = order.clone();
            sorted.sort_unstable();
            if sorted != (0..self.animation.images.len()).collect::<Vec<_>>() {
                return Err("GIF image order must contain every queue index exactly once.".into());
            }
        }
        if active.is_some_and(|i| i >= self.animation.images.len()) {
            return Err("GIF active image is outside the queue.".into());
        }
        o.validate()?;
        o.background_hex = presentation::color_hex(o.make.background);
        Ok((
            AnimationEdits {
                options: o,
                order,
                active,
            },
            value,
        ))
    }
    pub(super) fn apply_animation_edits(&mut self, edits: AnimationEdits) {
        self.animation.options = edits.options;
        if let Some(order) = edits.order {
            let previous = self.animation.images.clone();
            self.animation.images = order.iter().map(|&i| previous[i].clone()).collect();
            self.animation.active_image = order
                .iter()
                .position(|&i| i == self.animation.active_image)
                .unwrap_or(0);
        }
        if let Some(active) = edits.active {
            self.animation.active_image = active;
        }
    }
    pub(super) fn start_animation_preview(&mut self, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let mut request = self.animation_request()?;
        if self.kind() == Some(Kind::GifFrames) {
            request.operation = core::AnimationOperation::Extract {
                mode: core::GifExtractMode::All,
            };
        }
        let key = self.animation_key();
        self.animation.playing = false;
        self.spawn(ctx, "Preparing animation preview…", move |tx, cancel| {
            let info = if matches!(&request.operation, core::AnimationOperation::Extract { .. }) {
                Some(core::gif_probe(&request.sources[0], &cancel)?)
            } else {
                None
            };
            let preview = core::animation_preview(&request, &cancel)?;
            let _ = tx.send(Event::Animation(key, preview, info));
            Ok(())
        })
    }
    pub(super) fn receive_animation(
        &mut self,
        key: String,
        preview: core::AnimationPreview,
        info: Option<core::GifInfo>,
        ctx: &egui::Context,
    ) {
        if key != self.animation_key() {
            return;
        }
        let frames = preview
            .frames
            .into_iter()
            .map(|frame| AnimationFrame {
                texture: ctx.load_texture(
                    format!("animation-frame-{}", frame.index),
                    egui::ColorImage::from_rgba_unmultiplied(
                        [frame.width as usize, frame.height as usize],
                        &frame.rgba,
                    ),
                    egui::TextureOptions::LINEAR,
                ),
                delay_cs: frame.delay_cs,
                index: frame.index,
            })
            .collect();
        self.animation.summary = Some(preview.summary);
        self.animation.info = info;
        self.animation.preview = Some(AnimationPreview {
            key,
            frames,
            truncated: preview.truncated,
        });
        self.animation.playing = false;
        self.animation.current_frame = 0;
        self.animation.next_frame = None;
        self.status = "Animation preview ready".into();
    }
    pub(super) fn tick_animation(&mut self, ctx: &egui::Context) {
        if !self.animation.playing || !self.is_animation() {
            return;
        }
        let Some(preview) = &self.animation.preview else {
            return;
        };
        if preview.frames.is_empty() {
            self.animation.playing = false;
            return;
        }
        let now = Instant::now();
        if self
            .animation
            .next_frame
            .is_some_and(|deadline| now >= deadline)
        {
            if self.animation.current_frame + 1 >= preview.frames.len() {
                if self.kind() != Some(Kind::GifFrames) && !self.animation.options.make.loop_forever
                {
                    self.animation.playing = false;
                    return;
                }
                self.animation.current_frame = 0;
            } else {
                self.animation.current_frame += 1;
            }
            self.animation.next_frame = None;
        }
        let frame = &preview.frames[self.animation.current_frame.min(preview.frames.len() - 1)];
        let deadline = *self
            .animation
            .next_frame
            .get_or_insert(now + Duration::from_millis((u64::from(frame.delay_cs) * 10).max(20)));
        ctx.request_repaint_after(deadline.saturating_duration_since(now));
    }
    pub(super) fn animation_sources_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        dark: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        let busy = self.is_busy();
        egui::Frame::new()
            .fill(colors.surface)
            .stroke(egui::Stroke::new(1.0, colors.line))
            .corner_radius(11)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("Image order · {}", self.animation.images.len()));
                    if ui
                        .add_enabled(!busy, egui::Button::new("Add images…"))
                        .clicked()
                    {
                        if let Err(e) = self.pick_files(frame, ui.ctx()) {
                            self.notice = Some(e);
                        }
                    }
                    if ui
                        .add_enabled(
                            !busy && !self.animation.images.is_empty(),
                            egui::Button::new("Clear images"),
                        )
                        .clicked()
                    {
                        let _ = self.clear_queue();
                    }
                });
                if self.animation.images.is_empty() {
                    ui.label(
                        "Add PNG, JPEG or WebP stills. Repeated images stay in the chosen order.",
                    );
                    return;
                }
                let mut movement = None;
                let mut remove = None;
                let mut select = None;
                let mut open = None;
                let height = if ui.available_width() < 520.0 {
                    ui.spacing().interact_size.y * 3.0 + 18.0
                } else {
                    ui.spacing().interact_size.y * 2.0 + 12.0
                };
                egui::ScrollArea::vertical()
                    .id_salt("gif-images")
                    .max_height(208.0)
                    .show_rows(ui, height, self.animation.images.len(), |ui, range| {
                        for index in range {
                            ui.push_id(index, |ui| {
                                let path = &self.animation.images[index];
                                if ui
                                    .add_enabled(
                                        !busy,
                                        egui::Button::new(format!(
                                            "{}. {}",
                                            index + 1,
                                            file_name(path)
                                        ))
                                        .selected(index == self.animation.active_image)
                                        .truncate()
                                        .min_size(vec2(
                                            ui.available_width(),
                                            ui.spacing().interact_size.y,
                                        )),
                                    )
                                    .on_hover_text(path.display().to_string())
                                    .clicked()
                                {
                                    select = Some(index);
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .add_enabled(!busy, egui::Button::new("Open source"))
                                        .clicked()
                                    {
                                        open = Some(path.clone());
                                    }
                                    if ui
                                        .add_enabled(
                                            !busy && index > 0,
                                            egui::Button::new("Move up"),
                                        )
                                        .clicked()
                                    {
                                        movement = Some((index, index - 1));
                                    }
                                    if ui
                                        .add_enabled(
                                            !busy && index + 1 < self.animation.images.len(),
                                            egui::Button::new("Move down"),
                                        )
                                        .clicked()
                                    {
                                        movement = Some((index, index + 1));
                                    }
                                    if ui.add_enabled(!busy, egui::Button::new("Remove")).clicked()
                                    {
                                        remove = Some(index);
                                    }
                                });
                            });
                        }
                    });
                if let Some(path) = open {
                    self.open_result = Some(path);
                }
                if let Some(index) = select {
                    self.animation.active_image = index;
                }
                if let Some((a, b)) = movement {
                    self.animation.images.swap(a, b);
                    self.animation.active_image = b;
                    self.invalidate();
                }
                if let Some(index) = remove {
                    self.animation.images.remove(index);
                    self.animation.active_image = self
                        .animation
                        .active_image
                        .min(self.animation.images.len().saturating_sub(1));
                    self.invalidate();
                }
            });
    }
    pub(super) fn animation_controls_ui(&mut self, ui: &mut egui::Ui, _dark: bool) {
        let kind = self.kind();
        let info_count = self.animation.info.as_ref().map(|i| i.frame_count);
        let o = &mut self.animation.options;
        if kind == Some(Kind::GifFrames) {
            let label = ui.label("Save frames");
            egui::ComboBox::from_id_salt("gif-extract-mode")
                .selected_text(if o.extract_all {
                    "All frames · ZIP"
                } else {
                    "Selected frame · PNG"
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut o.extract_all, false, "Selected frame · PNG");
                    ui.selectable_value(&mut o.extract_all, true, "All frames · ZIP");
                    presentation::dropdown_layer(ui, "Save frames");
                })
                .response
                .labelled_by(label.id);
            if !o.extract_all {
                let label = ui.label("Frame to save");
                let mut shown = o.frame_index + 1;
                if ui
                    .add(
                        egui::DragValue::new(&mut shown)
                            .range(1..=info_count.unwrap_or(1000).max(1)),
                    )
                    .labelled_by(label.id)
                    .changed()
                {
                    o.frame_index = shown.saturating_sub(1);
                }
            }
            ui.small("Save full composited frames at source resolution. ZIP includes original timing and frame metadata.");
        } else {
            if kind == Some(Kind::GifMaker) {
                let mut automatic = o.make.width == 0;
                if presentation::checkbox(ui, &mut automatic, "Use first image size").changed() {
                    if automatic {
                        o.make.width = 0;
                        o.make.height = 0;
                    } else {
                        o.make.width = 640;
                        o.make.height = 480;
                    }
                }
                if !automatic {
                    dimension(ui, "Canvas width (px)", &mut o.make.width);
                    dimension(ui, "Canvas height (px)", &mut o.make.height);
                }
                let label = ui.label("Image placement");
                egui::ComboBox::from_id_salt("gif-fit")
                    .selected_text(if o.make.fit == core::GifFit::Fit {
                        "Fit · show whole image"
                    } else {
                        "Fill · crop edges"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut o.make.fit,
                            core::GifFit::Fit,
                            "Fit · show whole image",
                        );
                        ui.selectable_value(
                            &mut o.make.fit,
                            core::GifFit::Fill,
                            "Fill · crop edges",
                        );
                        presentation::dropdown_layer(ui, "Image placement");
                    })
                    .response
                    .labelled_by(label.id);
                presentation::color_option(
                    ui,
                    "Background",
                    "Background hex",
                    &mut o.make.background,
                    &mut o.background_hex,
                );
                let label = ui.label("Frame delay (ms)");
                ui.add(egui::Slider::new(&mut o.make.delay_ms, 20..=10000).step_by(10.0))
                    .labelled_by(label.id);
                ui.small("Transparent pixels use the background. Large automatic canvases fit within 4096 px and 4 million pixels.");
            } else {
                presentation::seconds(ui, "Start (mm:ss)", &mut o.video.start, 0.0..=21600.0);
                let mut automatic = o.video.end.is_none();
                if presentation::checkbox(ui, &mut automatic, "Use first five seconds from start")
                    .changed()
                {
                    o.video.end = if automatic {
                        None
                    } else {
                        Some(o.video.start + 5.0)
                    };
                }
                if let Some(end) = &mut o.video.end {
                    presentation::seconds(ui, "End (mm:ss)", end, 0.0..=21660.0);
                }
                let mut automatic_width = o.video.width == 0;
                if presentation::checkbox(
                    ui,
                    &mut automatic_width,
                    "Automatic width · up to 640 px",
                )
                .changed()
                {
                    o.video.width = if automatic_width { 0 } else { 640 };
                }
                if !automatic_width {
                    dimension(ui, "Output width (px)", &mut o.video.width);
                }
                let label = ui.label("Frame rate (fps)");
                ui.add(egui::Slider::new(&mut o.video.fps, 1..=30))
                    .labelled_by(label.id);
                ui.small("Height follows the video proportions. GIF has no audio. Choose up to 60 seconds.");
            }
            let label = ui.label("Playback loop");
            egui::ComboBox::from_id_salt("gif-loop")
                .selected_text(if o.make.loop_forever {
                    "Forever"
                } else {
                    "Once"
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut o.make.loop_forever, true, "Forever");
                    ui.selectable_value(&mut o.make.loop_forever, false, "Once");
                    presentation::dropdown_layer(ui, "Playback loop");
                })
                .response
                .labelled_by(label.id);
            let label = ui.label("Palette quality");
            egui::ComboBox::from_id_salt("gif-quality")
                .selected_text(match o.make.quality {
                    core::GifQuality::Best => "Best",
                    core::GifQuality::Balanced => "Balanced",
                    core::GifQuality::Fast => "Fast",
                })
                .show_ui(ui, |ui| {
                    for (value, name) in [
                        (core::GifQuality::Balanced, "Balanced"),
                        (core::GifQuality::Best, "Best"),
                        (core::GifQuality::Fast, "Fast"),
                    ] {
                        ui.selectable_value(&mut o.make.quality, value, name);
                    }
                    presentation::dropdown_layer(ui, "Palette quality");
                })
                .response
                .labelled_by(label.id);
        }
        if let Err(error) = o.validate() {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }
    pub(super) fn animation_result_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.strong("Animation preview");
        if ui
            .add_enabled(
                !self.is_busy() && self.animation_request().is_ok(),
                egui::Button::new("Update animation preview"),
            )
            .clicked()
        {
            if let Err(e) = self.start_animation_preview(ui.ctx()) {
                self.notice = Some(e);
            }
        }
        if let Some(summary) = &self.animation.summary {
            ui.label(format!(
                "{} × {} px · {} frames · {:.2} seconds",
                summary.width,
                summary.height,
                summary.frame_count,
                summary.duration_cs as f64 / 100.0
            ));
        }
        let busy = self.is_busy();
        if let Some(preview) = &self.animation.preview {
            if !preview.frames.is_empty() {
                ui.add_enabled_ui(!busy, |ui| {
                    let compact = ui.available_width() < 400.0;
                    let mut shown_frame = self.animation.current_frame + 1;
                    let mut changed = false;
                    let mut label_id = None;
                    ui.horizontal(|ui| {
                        if ui
                            .button(if self.animation.playing {
                                "Pause"
                            } else {
                                "Play"
                            })
                            .clicked()
                        {
                            self.animation.playing = !self.animation.playing;
                            self.animation.next_frame = None;
                            ui.ctx().request_repaint();
                        }
                        let label = ui.label("Preview frame");
                        label_id = Some(label.id);
                        if !compact {
                            ui.spacing_mut().slider_width = ui
                                .spacing()
                                .slider_width
                                .min((ui.available_width() - 64.0).max(40.0));
                            changed = ui
                                .add(egui::Slider::new(
                                    &mut shown_frame,
                                    1..=preview.frames.len(),
                                ))
                                .labelled_by(label.id)
                                .changed();
                        }
                    });
                    if compact {
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width =
                                (ui.available_width() - 64.0).clamp(40.0, 180.0);
                            let response = ui.add(egui::Slider::new(
                                &mut shown_frame,
                                1..=preview.frames.len(),
                            ));
                            changed = if let Some(label) = label_id {
                                response.labelled_by(label).changed()
                            } else {
                                response.changed()
                            };
                        });
                    }
                    if changed {
                        self.animation.current_frame = shown_frame - 1;
                        self.animation.playing = false;
                        self.animation.next_frame = None;
                    }
                });
                let frame =
                    &preview.frames[self.animation.current_frame.min(preview.frames.len() - 1)];
                ui.add(
                    egui::Image::new(&frame.texture)
                        .alt_text("Animation preview frame")
                        .fit_to_exact_size(presentation::fit(
                            frame.texture.size_vec2(),
                            vec2(ui.available_width(), 260.0),
                        )),
                );
                ui.small(format!(
                    "Source frame {} · stored delay {} ms",
                    frame.index + 1,
                    u32::from(frame.delay_cs) * 10
                ));
                if preview.truncated {
                    ui.small(
                        "Preview shows a bounded subset; export keeps the complete animation.",
                    );
                }
                if preview.frames.iter().any(|f| f.delay_cs < 2) {
                    ui.small("Preview holds very short frames for 20 ms; exported timing stays unchanged.");
                }
            }
        } else {
            ui.label("Update the preview, then press Play. Nothing plays automatically.");
        }
        if let Some(info) = &self.animation.info {
            ui.small("Preview repeats for inspection; saved loop metadata stays unchanged.");
            ui.small(format!(
                "Stored GIF loop count: {}",
                info.loop_count.map_or_else(
                    || "not specified".into(),
                    |n| if n == 0 {
                        "forever".into()
                    } else {
                        n.to_string()
                    }
                )
            ));
        }
        if let Some(result) = &self.result {
            ui.separator();
            ui.strong("Saved result");
            ui.label(file_name(&result.output));
            if ui.button("Open result").clicked() {
                self.open_result = Some(result.output.clone());
            }
            for warning in &result.warnings {
                ui.label(warning);
            }
            presentation::info_ui_with_caption(
                ui,
                &result.info,
                dark,
                None,
                "Created locally · source files kept",
            );
        }
    }
}
fn dimension(ui: &mut egui::Ui, name: &str, value: &mut u32) {
    let label = ui.label(name);
    ui.add(egui::DragValue::new(value).range(1..=4096))
        .labelled_by(label.id);
}
