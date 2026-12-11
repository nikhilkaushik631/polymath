//! Original native code workspace. The host owns drafts, jobs and exports.
use super::{code_export, form_style};
use egui::{RichText, vec2};
use polymath_local_tools::{Parameters, Tool, parameter};

pub(super) fn color_control(
    ui: &mut egui::Ui,
    tool_id: &str,
    field: &polymath_local_tools::Field,
    label_id: egui::Id,
    buffer: &mut super::BoundedText<'_>,
    mobile: bool,
) -> bool {
    let mut changed = false;
    let dark = ui.visuals().dark_mode;
    let chrome = crate::ui_kit::chrome(dark);
    ui.horizontal(|ui| {
        let size = if mobile { 48.0 } else { 36.0 };
        let hex = buffer.text.trim().trim_start_matches('#');
        let color = (hex.len() == 6)
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten()
            .map(|rgb| egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
            .unwrap_or(egui::Color32::GRAY);
        let (rect, swatch) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
        swatch.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ColorWell, ui.is_enabled(), field.label)
        });
        let swatch = swatch
            .labelled_by(label_id)
            .on_hover_text(format!("Choose {}", field.label.to_lowercase()));
        ui.painter().rect_filled(rect.shrink(3.0), 6, color);
        super::input_outline(ui, &swatch, dark);
        let picker_width = (ui.ctx().content_rect().width() - 48.0).clamp(140.0, 220.0);
        let geometry_id = egui::Id::unique(("utility-code-color-popup", tool_id, field.key));
        ui.ctx().data_mut(|data| {
            data.remove::<egui::Rect>(geometry_id);
        });
        let popup = egui::Popup::menu(&swatch)
            .id(ui.make_persistent_id(("utility-code-color-menu", tool_id, field.key)))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(picker_width)
            .frame(crate::ui_kit::modal_frame(dark).inner_margin(egui::Margin::same(10)))
            .show(|ui| {
                ui.set_width(picker_width);
                ui.spacing_mut().slider_width = picker_width;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(field.label).strong());
                    if ui.button("Done").clicked() {
                        ui.close();
                    }
                });
                ui.add_space(6.0);
                let mut chosen = color;
                if egui::color_picker::color_picker_color32(
                    ui,
                    &mut chosen,
                    egui::color_picker::Alpha::Opaque,
                ) {
                    *buffer.text =
                        format!("#{:02x}{:02x}{:02x}", chosen.r(), chosen.g(), chosen.b());
                    changed = true;
                }
            });
        if let Some(popup) = popup {
            ui.ctx()
                .data_mut(|data| data.insert_temp(geometry_id, popup.response.rect));
        }
        let response = ui.add_sized(
            [ui.available_width(), size],
            egui::TextEdit::singleline(&mut *buffer)
                .id_salt((tool_id, field.key))
                .margin(vec2(10.0, 8.0))
                .hint_text("#RRGGBB")
                .background_color(chrome.surface)
                .desired_width(ui.available_width()),
        );
        super::input_outline(ui, &response, dark);
        changed |= response.changed();
        response.labelled_by(label_id);
    });
    changed
}

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "qr-generator"
            | "wifi-qr"
            | "vcard-qr"
            | "barcode-generator"
            | "ean-barcode"
            | "upc-barcode"
    )
}

pub(super) fn is_qr(id: &str) -> bool {
    matches!(id, "qr-generator" | "wifi-qr" | "vcard-qr")
}

pub(super) fn mode<'a>(id: &str, parameters: &'a Parameters) -> &'a str {
    parameter(
        parameters,
        "mode",
        match id {
            "wifi-qr" => "WiFi",
            "vcard-qr" => "Contact",
            _ => "Link",
        },
    )
}

pub(super) fn selector(id: &str) -> &'static str {
    if is_qr(id) { "mode" } else { "format" }
}

pub(super) fn input_label<'a>(tool: &'a Tool, parameters: &Parameters) -> &'a str {
    if !supports(tool.id) {
        return tool.input_label;
    }
    if !is_qr(tool.id) {
        return "Barcode value";
    }
    match mode(tool.id, parameters) {
        "Link" => "Website address",
        "Text" => "Text to encode",
        "WiFi" => "Network name (SSID)",
        "Email" => "Recipient email",
        "Phone" | "SMS" => "Phone number",
        "Contact" => "First name",
        "Location" => "Latitude",
        _ => tool.input_label,
    }
}

pub(super) fn input_hint<'a>(tool: &'a Tool, parameters: &Parameters) -> &'a str {
    if !supports(tool.id) {
        return tool.input_hint;
    }
    if !is_qr(tool.id) {
        return "Enter the value to encode";
    }
    match mode(tool.id, parameters) {
        "Link" => "https://example.com",
        "Text" => "Enter your text",
        "WiFi" => "Enter the network name",
        "Email" => "name@example.com",
        "Phone" | "SMS" => "+1 202 555 0100",
        "Contact" => "Enter the contact's first name",
        "Location" => "−90 to 90",
        _ => tool.input_hint,
    }
}

pub(super) fn multiline(id: &str, parameters: &Parameters) -> bool {
    is_qr(id) && mode(id, parameters) == "Text"
}

pub(super) fn field_visible(id: &str, key: &str, parameters: &Parameters) -> bool {
    if !supports(id) {
        return true;
    }
    if key == selector(id) {
        return false;
    } // Selector appears before the content.
    if !is_qr(id) {
        return true;
    }
    match key {
        "auth" | "hidden" => mode(id, parameters) == "WiFi",
        "password" => {
            mode(id, parameters) == "WiFi" && parameter(parameters, "auth", "WPA") != "Open"
        }
        "subject" => mode(id, parameters) == "Email",
        "message" => matches!(mode(id, parameters), "Email" | "SMS"),
        "last_name" | "organization" | "title" | "phone" | "email" | "website" | "address"
        | "notes" => mode(id, parameters) == "Contact",
        "longitude" => mode(id, parameters) == "Location",
        _ => true,
    }
}

pub(super) fn appearance_field(key: &str) -> bool {
    matches!(
        key,
        "ecc"
            | "scale"
            | "quiet_zone"
            | "foreground"
            | "background"
            | "shape"
            | "bar_width"
            | "bar_height"
            | "show_text"
    )
}

pub(super) fn field_group(id: &str, key: &str) -> Option<&'static str> {
    if !supports(id) {
        return None;
    }
    match key {
        "ecc" | "bar_width" => Some("Appearance & size"),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Export {
    Png,
    Svg,
}
impl Export {
    pub(super) fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
        }
    }
    #[cfg(target_os = "android")]
    pub(super) fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Svg => "image/svg+xml",
        }
    }
    pub(super) fn bytes(self, source: &str) -> Result<Vec<u8>, String> {
        match self {
            Self::Png => code_export::png_bytes(source),
            Self::Svg => code_export::svg_bytes(source),
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    source: String,
    preview: Option<Result<Preview, String>>,
}

struct Preview {
    artifact: code_export::Artifact,
    texture: egui::TextureHandle,
}

#[derive(Default)]
pub(super) struct Action {
    pub export: Option<Export>,
    pub copy: Option<String>,
}

impl State {
    fn prepare(&mut self, ctx: &egui::Context, source: &str) {
        if self.source == source && self.preview.is_some() {
            return;
        }
        self.source = source.into();
        self.preview = Some((|| {
            let artifact = code_export::Artifact::parse(source)?;
            let pixels = artifact.preview(640)?;
            let image = egui::ColorImage::from_rgba_premultiplied(
                [pixels.width() as usize, pixels.height() as usize],
                pixels.data(),
            );
            let texture = ctx.load_texture(
                "utility-generated-code",
                image,
                egui::TextureOptions::NEAREST,
            );
            Ok(Preview { artifact, texture })
        })());
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        output: Option<&str>,
        dark: bool,
        mobile: bool,
        busy: bool,
        stage_height: f32,
    ) -> Action {
        let mut action = Action::default();
        let colors = crate::ui_kit::chrome(dark);
        ui.label(form_style::weighted(ui, "Code preview", 14.0, true).color(colors.ink));
        ui.add_space(6.0);
        let Some(output) = output else {
            self.preview = None;
            self.source.clear();
            ui.add(egui::Label::new(RichText::new(if busy { "Generating your code…" } else { "Enter the content and choose Generate code. The preview and image exports will appear here." }).size(12.0).color(colors.muted)).wrap());
            return action;
        };
        self.prepare(ui.ctx(), output);
        let Some(result) = &self.preview else {
            return action;
        };
        let preview = match result {
            Ok(preview) => preview,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error);
                return action;
            }
        };
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                if form_style::secondary_button(ui, "Save PNG", dark, mobile).clicked() {
                    action.export = Some(Export::Png);
                }
                if form_style::secondary_button(ui, "Save SVG", dark, mobile).clicked() {
                    action.export = Some(Export::Svg);
                }
            });
        });
        ui.add_space(10.0);
        let available_width = (ui.available_width() - 24.0).max(24.0);
        let ratio = preview.artifact.width as f32 / preview.artifact.height as f32;
        let max_height = if preview.artifact.kind == "qr" {
            stage_height.clamp(96.0, 300.0)
        } else {
            stage_height.clamp(64.0, 200.0)
        };
        let width = available_width.min(max_height * ratio);
        let height = width / ratio;
        egui::Frame::new()
            .fill(colors.surface)
            .inner_margin(12)
            .corner_radius(8)
            .show(ui, |ui| {
                ui.set_width((ui.available_width()).max(width));
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - width) * 0.5).max(0.0));
                    ui.add(
                        egui::Image::new((preview.texture.id(), vec2(width, height)))
                            .alt_text(format!("{} code preview", preview.artifact.symbology)),
                    );
                });
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} × {} px · {}",
                preview.artifact.width, preview.artifact.height, preview.artifact.symbology
            ))
            .size(12.0)
            .color(colors.muted),
        );
        if let (Some(version), Some(modules)) =
            (preview.artifact.qr_version, preview.artifact.modules)
        {
            ui.label(
                RichText::new(format!(
                    "Version {version} · {modules} × {modules} modules · {} bytes",
                    preview.artifact.payload.len()
                ))
                .size(11.0)
                .color(colors.muted),
            );
        }
        for note in &preview.artifact.notes {
            ui.add(egui::Label::new(RichText::new(note).size(12.0).color(colors.muted)).wrap());
        }
        ui.add_space(6.0);
        ui.collapsing("Encoded content", |ui| {
            ui.add_enabled_ui(!busy, |ui| {
                if form_style::secondary_button(ui, "Copy content", dark, mobile).clicked() {
                    action.copy = Some(preview.artifact.payload.clone());
                }
            });
            let mut payload = preview.artifact.payload.as_str();
            ui.add(
                egui::TextEdit::multiline(&mut payload)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3),
            );
        });
        action
    }
}
