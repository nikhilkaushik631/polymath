//! Read-only local image viewing; editing is an explicit handoff to Lightcraft.
use egui::{Color32, ColorImage, Rect, Sense, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use std::{
    path::Path,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

const MAX_IMAGE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_PREVIEW_EDGE: u32 = 2400;

struct DecodedImage {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    original_width: u32,
    original_height: u32,
}

struct ReadyImage {
    texture: TextureHandle,
    width: usize,
    height: usize,
    original_width: u32,
    original_height: u32,
}

enum State {
    Loading(Receiver<Result<DecodedImage, String>>),
    Ready(ReadyImage),
    Error(String),
}

pub struct ImageView {
    pub path: String,
    pub fullscreen: bool,
    state: State,
    zoom: f32,
    pan: Vec2,
    phone_view_open: bool,
}

impl ImageView {
    pub fn open(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path).map_err(|e| format!("Could not open image: {e}"))?;
        if !metadata.is_file() {
            return Err("Choose an image file.".into());
        }
        if metadata.len() > MAX_IMAGE_BYTES {
            return Err(
                "This image is over the 256 MB viewer limit. Open it in Images to edit.".into(),
            );
        }
        let file = path.to_path_buf();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("polymath-image-preview".into()).spawn(move || {
            let result = std::fs::read(&file).map_err(|e| format!("Could not read image: {e}"))
                .and_then(|bytes| {
                    let preview = if lightcraft_codecs::sniff(&bytes).is_some_and(|f| f.is_raw()) {
                        Some(lightcraft_raw::embedded_preview_covering(&bytes, MAX_PREVIEW_EDGE)
                            .ok_or_else(|| "This camera RAW has no embedded preview. Open it in Images to edit.".to_owned())?)
                    } else { None };
                    let image_bytes = preview.as_deref().unwrap_or(&bytes);
                    let decoded = lightcraft_codecs::decode_thumbnail(image_bytes, MAX_PREVIEW_EDGE)
                        .map_err(|e| format!("Could not display image: {e}"))?;
                    let orientation = lightcraft_geom::Orientation::from_exif(decoded.orientation);
                    let (original_width, original_height) = if orientation.swaps_axes() {
                        (decoded.source_height, decoded.source_width)
                    } else { (decoded.source_width, decoded.source_height) };
                    let upright = decoded.image.into_oriented(orientation);
                    let rgba = upright.data.into_iter().flat_map(|pixel| pixel.into_iter()).collect();
                    Ok(DecodedImage { rgba, width: upright.width, height: upright.height, original_width, original_height })
                });
            let _ = tx.send(result);
        }).map_err(|e| format!("Could not start image viewer: {e}"))?;
        Ok(Self {
            path: path.to_string_lossy().into_owned(),
            fullscreen: false,
            state: State::Loading(rx),
            zoom: 1.0,
            pan: Vec2::ZERO,
            phone_view_open: false,
        })
    }

    pub fn inspect(&self) -> serde_json::Value {
        match &self.state {
            State::Loading(_) => {
                serde_json::json!({"kind":"imagePreview","path":self.path,"state":"loading","readOnly":true,"fullscreen":self.fullscreen})
            }
            State::Error(error) => {
                serde_json::json!({"kind":"imagePreview","path":self.path,"state":"error","error":error,"readOnly":true,"fullscreen":self.fullscreen})
            }
            State::Ready(image) => {
                serde_json::json!({"kind":"imagePreview","path":self.path,"state":"ready","width":image.original_width,"height":image.original_height,"readOnly":true,"fullscreen":self.fullscreen})
            }
        }
    }

    pub fn set_fullscreen(&mut self, ctx: &egui::Context, enabled: bool) {
        self.fullscreen = enabled;
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(enabled));
        ctx.request_repaint();
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        if let State::Loading(rx) = &self.state {
            match rx.try_recv() {
                Ok(Ok(image)) => {
                    let pixels = ColorImage::from_rgba_unmultiplied(
                        [image.width, image.height],
                        &image.rgba,
                    );
                    let texture =
                        ctx.load_texture("polymath-image-view", pixels, TextureOptions::LINEAR);
                    self.state = State::Ready(ReadyImage {
                        texture,
                        width: image.width,
                        height: image.height,
                        original_width: image.original_width,
                        original_height: image.original_height,
                    });
                }
                Ok(Err(error)) => self.state = State::Error(error),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.state = State::Error("Image viewer stopped unexpectedly.".into())
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(60))
                }
            }
        }
    }

    /// Returns true when the viewer's Edit action is chosen.
    pub fn show(&mut self, ui: &mut egui::Ui, dark: bool) -> bool {
        let fullscreen = self.fullscreen;
        let phone = crate::mobile::enabled(ui.ctx());
        let mut toggle_fullscreen = false;
        let mut edit_requested = false;
        let escape_owner = egui::Id::new("image-preview-fullscreen-escape");
        let escape = craft::keymap::Chord::plain(craft::keymap::Key::Escape);
        if fullscreen && !self.phone_view_open && preview_keys_allowed(ui) {
            toggle_fullscreen =
                craft::ui::runtime::keys::take_claimed(ui.ctx(), escape_owner, escape)
                    || ui.ctx().input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    });
        }
        let canvas = if fullscreen {
            Color32::from_rgb(13, 15, 18)
        } else if dark {
            Color32::from_rgb(22, 24, 27)
        } else {
            Color32::from_rgb(250, 250, 250)
        };
        let ink = if dark {
            Color32::from_rgb(239, 244, 246)
        } else {
            Color32::from_rgb(25, 27, 30)
        };
        let muted = if dark {
            Color32::from_rgb(178, 190, 196)
        } else {
            Color32::from_rgb(102, 108, 115)
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(canvas).inner_margin(if fullscreen {
                egui::Margin::same(0)
            } else if phone {
                egui::Margin::symmetric(8, 8)
            } else {
                egui::Margin::symmetric(24, 16)
            }))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color =
                    Some(if fullscreen { Color32::WHITE } else { ink });
                match &self.state {
                    State::Loading(_) => {
                        ui.centered_and_justified(|ui| {
                            ui.spinner();
                            ui.label("Opening image…");
                        });
                    }
                    State::Error(error) => {
                        ui.colored_label(
                            if dark {
                                Color32::from_rgb(255, 186, 169)
                            } else {
                                Color32::from_rgb(151, 49, 38)
                            },
                            error,
                        );
                    }
                    State::Ready(image) => {
                        // Full screen gives every available pixel to the image. Its
                        // controls float over the canvas only near the top edge.
                        let controls_height = if fullscreen {
                            0.0
                        } else if phone {
                            60.0
                        } else if ui.available_width() < 560.0 {
                            102.0
                        } else {
                            56.0
                        };
                        let viewport = vec2(
                            ui.available_width(),
                            (ui.available_height() - controls_height).max(80.0),
                        );
                        let (rect, response) =
                            ui.allocate_exact_size(viewport, Sense::click_and_drag());
                        let painter = ui.painter().with_clip_rect(rect);
                        painter.rect_filled(
                            rect,
                            if fullscreen { 0.0 } else { 12.0 },
                            if fullscreen {
                                Color32::BLACK
                            } else if dark {
                                Color32::from_rgb(13, 16, 19)
                            } else {
                                Color32::from_rgb(235, 237, 239)
                            },
                        );
                        if response.double_clicked() {
                            toggle_fullscreen = true;
                        }
                        let size = vec2(image.width.max(1) as f32, image.height.max(1) as f32);
                        let inset = if fullscreen {
                            0.0
                        } else if phone {
                            8.0
                        } else {
                            28.0
                        };
                        let fit = ((rect.width() - inset).max(1.0) / size.x)
                            .min((rect.height() - inset).max(1.0) / size.y);
                        let (pinch, pointer, scroll) = ui.input(|input| {
                            (
                                input.zoom_delta(),
                                input.pointer.hover_pos(),
                                input.smooth_scroll_delta,
                            )
                        });
                        if let Some(pointer) = pointer.filter(|point| rect.contains(*point)) {
                            if (pinch - 1.0).abs() > 0.001 {
                                let next_zoom = (self.zoom * pinch).clamp(1.0, 8.0);
                                let scale = next_zoom / self.zoom;
                                let anchor = pointer - rect.center();
                                self.pan = anchor - (anchor - self.pan) * scale;
                                self.zoom = next_zoom;
                            } else if self.zoom > 1.0 {
                                self.pan += scroll;
                            }
                        }
                        let display = size * fit * self.zoom;
                        let limit = vec2(
                            ((display.x - rect.width()) * 0.5).max(0.0),
                            ((display.y - rect.height()) * 0.5).max(0.0),
                        );
                        if response.dragged() && self.zoom > 1.0 {
                            self.pan += response.drag_delta();
                        }
                        self.pan.x = self.pan.x.clamp(-limit.x, limit.x);
                        self.pan.y = self.pan.y.clamp(-limit.y, limit.y);
                        let fitted = Rect::from_center_size(rect.center() + self.pan, display);
                        painter.image(
                            image.texture.id(),
                            fitted,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        if fullscreen {
                            return;
                        }
                        ui.add_space(9.0);
                        if phone {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_sized([64.0, 48.0], egui::Button::new("Fit"))
                                    .clicked()
                                {
                                    self.zoom = 1.0;
                                    self.pan = Vec2::ZERO;
                                }
                                if ui
                                    .add_sized([48.0, 48.0], egui::Button::new("−"))
                                    .on_hover_text("Zoom out")
                                    .clicked()
                                {
                                    self.zoom = (self.zoom / 1.25).max(1.0);
                                }
                                if ui
                                    .add_sized([48.0, 48.0], egui::Button::new("+"))
                                    .on_hover_text("Zoom in")
                                    .clicked()
                                {
                                    self.zoom = (self.zoom * 1.25).min(8.0);
                                }
                                if ui
                                    .add_sized([76.0, 48.0], egui::Button::new("View"))
                                    .clicked()
                                {
                                    self.phone_view_open = true;
                                }
                            });
                            return;
                        }
                        let strip = if dark {
                            Color32::from_rgb(35, 38, 42)
                        } else {
                            Color32::from_rgb(242, 244, 246)
                        };
                        let toolbar_width = ui.available_width().min(680.0);
                        ui.horizontal(|ui| {
                            ui.add_space(((ui.available_width() - toolbar_width) * 0.5).max(0.0));
                            egui::Frame::new()
                                .fill(strip)
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::symmetric(12, 6))
                                .show(ui, |ui| {
                                    ui.set_width((toolbar_width - 24.0).max(0.0));
                                    let mut controls = |ui: &mut egui::Ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} × {}",
                                                image.original_width, image.original_height
                                            ))
                                            .size(11.0)
                                            .color(muted),
                                        );
                                        ui.add_space(8.0);
                                        if crate::theme_button::icon(
                                            ui,
                                            "scan",
                                            "Fit image to window",
                                            dark,
                                            false,
                                            ink,
                                        )
                                        .clicked()
                                        {
                                            self.zoom = 1.0;
                                            self.pan = Vec2::ZERO;
                                        }
                                        if crate::theme_button::icon(
                                            ui, "minus", "Zoom out", dark, false, ink,
                                        )
                                        .clicked()
                                        {
                                            self.zoom = (self.zoom / 1.25).max(1.0);
                                        }
                                        ui.label(
                                            egui::RichText::new(format!("{:.2}×", self.zoom))
                                                .monospace()
                                                .color(muted),
                                        )
                                        .on_hover_text("Zoom relative to Fit to window");
                                        if crate::theme_button::icon(
                                            ui, "plus", "Zoom in", dark, false, ink,
                                        )
                                        .clicked()
                                        {
                                            self.zoom = (self.zoom * 1.25).min(8.0);
                                        }
                                        if crate::theme_button::icon(
                                            ui,
                                            "maximize",
                                            "View full screen · double-click image",
                                            dark,
                                            false,
                                            ink,
                                        )
                                        .clicked()
                                        {
                                            toggle_fullscreen = true;
                                        }
                                        ui.add_space(12.0);
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new("Edit image").color(
                                                        if dark {
                                                            Color32::BLACK
                                                        } else {
                                                            Color32::WHITE
                                                        },
                                                    ),
                                                )
                                                .fill(crate::Workspace::Images.accent(dark))
                                                .corner_radius(7),
                                            )
                                            .on_hover_text("Open the original in Images")
                                            .clicked()
                                        {
                                            edit_requested = true;
                                        }
                                    };
                                    if toolbar_width < 620.0 {
                                        ui.horizontal_wrapped(&mut controls);
                                    } else {
                                        ui.horizontal_centered(&mut controls);
                                    }
                                });
                        });
                    }
                }
            });
        if fullscreen {
            let pointer_near_top = ui
                .ctx()
                .input(|input| input.pointer.hover_pos().is_some_and(|p| p.y < 76.0));
            if pointer_near_top || phone {
                egui::Area::new(egui::Id::new("image-fullscreen-actions"))
                    .anchor(egui::Align2::RIGHT_TOP, vec2(-18.0, 16.0))
                    .show(ui.ctx(), |ui| {
                        if phone {
                            if ui
                                .add_sized([76.0, 48.0], egui::Button::new("View"))
                                .clicked()
                            {
                                self.phone_view_open = true;
                            }
                            return;
                        }
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(24, 27, 31, 220))
                            .corner_radius(9)
                            .inner_margin(egui::Margin::symmetric(5, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if crate::theme_button::icon(
                                        ui,
                                        "scan",
                                        "Fit image to window",
                                        true,
                                        false,
                                        Color32::WHITE,
                                    )
                                    .clicked()
                                    {
                                        self.zoom = 1.0;
                                        self.pan = Vec2::ZERO;
                                    }
                                    if crate::theme_button::icon(
                                        ui,
                                        "minus",
                                        "Zoom out",
                                        true,
                                        false,
                                        Color32::WHITE,
                                    )
                                    .clicked()
                                    {
                                        self.zoom = (self.zoom / 1.25).max(1.0);
                                    }
                                    if crate::theme_button::icon(
                                        ui,
                                        "plus",
                                        "Zoom in",
                                        true,
                                        false,
                                        Color32::WHITE,
                                    )
                                    .clicked()
                                    {
                                        self.zoom = (self.zoom * 1.25).min(8.0);
                                    }
                                    if crate::theme_button::icon(
                                        ui,
                                        "minimize",
                                        "Exit full screen · Esc",
                                        true,
                                        false,
                                        Color32::WHITE,
                                    )
                                    .clicked()
                                    {
                                        toggle_fullscreen = true;
                                    }
                                });
                            });
                    });
            }
        }
        if phone && self.phone_view_open {
            let closed = crate::ui_kit::mobile_action_sheet(
                ui.ctx(),
                egui::Id::new("image-phone-view"),
                "Image view",
                None,
                dark,
                |ui| {
                    polymath_mobile_ui::apply_control_style(ui);
                    ui.label(format!("Zoom · {:.0}%", self.zoom * 100.0));
                    ui.add(egui::Slider::new(&mut self.zoom, 1.0..=8.0));
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        "Fit image",
                        "scan",
                        Some("Show the entire image"),
                        false,
                        dark,
                    )
                    .clicked()
                    {
                        self.zoom = 1.0;
                        self.pan = Vec2::ZERO;
                    }
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        if fullscreen {
                            "Exit fullscreen"
                        } else {
                            "Fullscreen"
                        },
                        "maximize",
                        None,
                        fullscreen,
                        dark,
                    )
                    .clicked()
                    {
                        toggle_fullscreen = true;
                    }
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        "Edit image",
                        "pencil",
                        Some("Open the original in Images"),
                        false,
                        dark,
                    )
                    .clicked()
                    {
                        edit_requested = true;
                    }
                },
            );
            if closed || toggle_fullscreen || edit_requested {
                self.phone_view_open = false;
            }
        }
        if toggle_fullscreen {
            self.set_fullscreen(ui.ctx(), !fullscreen);
        }
        if self.fullscreen && !self.phone_view_open && preview_keys_allowed(ui) {
            craft::ui::runtime::keys::capture(ui.ctx(), escape_owner, escape);
        }
        edit_requested
    }
}

/// Preview keyboard modes yield to menus, dialogs and text editing. Register their capture
/// after painting controls so a newly opened sheet owns the next Escape.
pub(crate) fn preview_keys_allowed(ui: &egui::Ui) -> bool {
    ui.is_enabled()
        && !ui.ctx().text_edit_focused()
        && !egui::Popup::is_any_open(ui.ctx())
        && ui.ctx().memory(|memory| memory.top_modal_layer().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    #[test]
    fn fullscreen_escape_closes_view_sheet_before_leaving_image_preview() {
        let mut harness = Harness::builder()
            .with_size(vec2(360.0, 640.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
                let mut app = crate::Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app.activate(crate::Workspace::Reader, &cc.egui_ctx);
                let texture = cc.egui_ctx.load_texture(
                    "escape-image",
                    ColorImage::filled([4, 4], Color32::LIGHT_BLUE),
                    Default::default(),
                );
                app.image_preview = Some(ImageView {
                    path: "synthetic-image.png".into(),
                    fullscreen: true,
                    state: State::Ready(ReadyImage {
                        texture,
                        width: 4,
                        height: 4,
                        original_width: 4,
                        original_height: 4,
                    }),
                    zoom: 1.0,
                    pan: Vec2::ZERO,
                    phone_view_open: false,
                });
                app
            });
        harness.run_steps(4);
        harness.get_by_label("View").click();
        harness.run_steps(3);
        assert!(
            harness.query_by_label("Image view").is_some(),
            "View sheet must be visible"
        );
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        let image = harness
            .state()
            .image_preview
            .as_ref()
            .expect("image retained");
        assert!(!image.phone_view_open, "first Escape closes the sheet");
        assert!(image.fullscreen, "first Escape must keep fullscreen");
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        let image = harness
            .state()
            .image_preview
            .as_ref()
            .expect("image retained");
        assert!(
            !image.fullscreen,
            "second Escape exits the preview fullscreen mode"
        );
        assert_eq!(image.path, "synthetic-image.png");
    }
}
