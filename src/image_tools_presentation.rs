//! Native task cards and readable metadata. No image work or export side effects.
use super::*;
use egui::{FontId, Rect, Sense, Stroke, StrokeKind, WidgetInfo, WidgetType};

const GROUPS: &[(&str, &str)] = &[
    ("Convert", "arrow-left-right"),
    ("Transform", "crop"),
    ("Effects", "palette"),
    ("Inspect & privacy", "shield-check"),
];

impl ImageTools {
    pub(super) fn library_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        let colors = ui_kit::chrome(dark);
        egui::ScrollArea::vertical().id_salt("image-tools-library").auto_shrink([false,false]).show(ui,|ui|{
            ui.label(RichText::new("Image tools").size(26.0).strong());
            ui.label(RichText::new(format!("{} local tasks · originals stay unchanged",enabled_presets().count())).size(13.0).color(colors.muted));
            ui.add_space(14.0);
            let label=ui.label(RichText::new("Search image tools").strong());
            let search=ui.add_sized([ui.available_width(),44.0],egui::TextEdit::singleline(&mut self.query).hint_text("Name, format or task").margin(vec2(12.0,10.0)).char_limit(100)).labelled_by(label.id);
            focus(ui,&search,dark);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui|{
                for group in std::iter::once("All tools").chain(GROUPS.iter().map(|g|g.0).filter(|group|enabled_presets().any(|preset|preset.group==*group))){
                    let selected=if group=="All tools"{self.library_group.is_empty()}else{self.library_group==group};
                    let button=ui.add(egui::Button::new(group).selected(selected).min_size(vec2(0.0,44.0)).corner_radius(8).stroke(Stroke::new(1.0,if selected{crate::Workspace::Images.accent(dark)}else{colors.line})));
                    focus(ui,&button,dark);
                    if button.clicked(){self.library_group=if group=="All tools"{String::new()}else{group.into()};}
                }
                if !self.query.is_empty()||!self.library_group.is_empty(){
                    if ui.add(egui::Button::new("Clear filters").min_size(vec2(0.0,44.0))).clicked(){self.query.clear();self.library_group.clear();}
                }
            });
            let query=self.query.to_lowercase();let words:Vec<_>=query.split_whitespace().collect();let mut total=0;
            for (group,_) in GROUPS {
                if !self.library_group.is_empty()&&self.library_group!=*group{continue;}
                let tools:Vec<_>=enabled_presets().filter(|p|p.group==*group&&{
                    let text=format!("{} {} {} {}",p.id,p.name,p.description,p.group).to_lowercase();words.iter().all(|word|text.contains(word))
                }).collect();
                if tools.is_empty(){continue;}total+=tools.len();
                ui.add_space(20.0);
                ui.horizontal(|ui|{ui.label(RichText::new(*group).size(18.0).strong());ui.label(RichText::new(format!("{} tasks",tools.len())).small().color(colors.muted));});
                ui.add_space(8.0);
                let columns=if ui.available_width()>=660.0{2}else{1};
                ui.scope(|ui|{
                    ui.spacing_mut().item_spacing.x=12.0;
                    for pair in tools.chunks(columns){
                        ui.columns(columns,|uis|{
                            let layouts:Vec<_>=uis.iter().zip(pair).map(|(ui,p)|card_layout(ui,p,dark)).collect();
                            let height=layouts.iter().map(|l|l.height).fold(0.0,f32::max);
                            for ((ui,preset),layout) in uis.iter_mut().zip(pair).zip(layouts){
                                if card(ui,preset,layout,height,dark).clicked(){let _=self.select(preset.id);}
                            }
                        });ui.add_space(8.0);
                    }
                });
            }
            if total==0{ui.add_space(24.0);ui.label(RichText::new("No image tools found").size(18.0).strong());ui.label("Try a format such as PNG, or clear your filters.");}
            ui.add_space(16.0);
            ui.label(RichText::new("For photographic adjustments, switch to Photo editor. Your image-tool queue stays here.").size(12.0).color(colors.muted));
        });
    }
}
struct CardLayout {
    name: Arc<egui::Galley>,
    detail: Arc<egui::Galley>,
    heading: f32,
    detail_y: f32,
    height: f32,
}
fn card_layout(ui: &egui::Ui, preset: &Preset, dark: bool) -> CardLayout {
    let colors = ui_kit::chrome(dark);
    let width = ui.available_width();
    let name = ui.painter().layout(
        preset.name.into(),
        FontId::proportional(15.0),
        colors.ink,
        (width - 84.0).max(1.0),
    );
    let detail = ui.painter().layout(
        preset.description.into(),
        FontId::proportional(12.0),
        colors.muted,
        (width - 28.0).max(1.0),
    );
    let heading = name.size().y.max(28.0);
    let detail_y = 14.0 + heading + 9.0;
    let height = detail_y + detail.size().y + 14.0;
    CardLayout {
        name,
        detail,
        heading,
        detail_y,
        height,
    }
}
fn card(
    ui: &mut egui::Ui,
    preset: &Preset,
    layout: CardLayout,
    height: f32,
    dark: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = crate::Workspace::Images.accent(dark);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), height.max(layout.height)),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), preset.name));
    let active = response.hovered() || response.is_pointer_button_down_on();
    ui.painter()
        .rect_filled(rect, 10, if active { colors.hover } else { colors.surface });
    ui.painter().rect_stroke(
        rect,
        10,
        Stroke::new(1.0, if active { accent } else { colors.line }),
        StrokeKind::Inside,
    );
    let badge = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(28.0, 28.0));
    ui.painter().rect_filled(
        badge,
        7,
        accent.gamma_multiply(if dark { 0.14 } else { 0.08 }),
    );
    let icon = match preset.kind {
        Kind::Convert => "arrow-left-right",
        Kind::Resize => "maximize",
        Kind::Crop => "crop",
        Kind::Rotate => "rotate-cw",
        Kind::Flip => "flip-horizontal-2",
        Kind::Watermark => "type",
        Kind::Metadata => "info",
        Kind::Dimensions => "ruler",
        Kind::RemoveMetadata => "shield-check",
        Kind::Grayscale | Kind::Threshold => "contrast",
        Kind::Invert | Kind::Solarize => "blend",
        Kind::Posterize => "layers",
        Kind::Blur => "droplet",
        Kind::EdgeDetection => "scan",
        Kind::Emboss => "layers",
        Kind::Pixelate => "grid-3x3",
        Kind::Sharpen => "sparkles",
        Kind::Sepia | Kind::Colorize => "palette",
        Kind::Duotone => "blend",
        Kind::Gamma => "sun",
        Kind::HueShift => "sliders-horizontal",
        Kind::Vignette => "circle",
        Kind::FilmGrain => "sparkles",
        Kind::PencilSketch => "pencil",
        Kind::Halftone => "circle-dot",
    };
    crate::icons::paint(ui, badge, icon, 17.0, accent);
    ui.painter().galley(
        rect.min + vec2(52.0, 14.0 + (layout.heading - layout.name.size().y) * 0.5),
        layout.name,
        colors.ink,
    );
    ui.painter().galley(
        rect.min + vec2(14.0, layout.detail_y),
        layout.detail,
        colors.muted,
    );
    crate::icons::paint(
        ui,
        Rect::from_center_size(rect.right_top() + vec2(-20.0, 28.0), vec2(14.0, 14.0)),
        "chevron-right",
        14.0,
        colors.muted,
    );
    focus(ui, &response, dark);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn focus(ui: &egui::Ui, response: &egui::Response, dark: bool) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            8,
            Stroke::new(2.0, crate::Workspace::Images.accent(dark)),
            StrokeKind::Inside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(Some(egui::Align::Center));
    }
}

pub(super) fn metadata_sections(
    value: &serde_json::Value,
) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    let scalar = |value: &serde_json::Value| match value {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(if *b { "Yes" } else { "No" }.into()),
        _ => None,
    };
    let mut dimensions = Vec::new();
    for (label, w, h) in [
        ("Source dimensions", "source_width", "source_height"),
        ("Oriented dimensions", "oriented_width", "oriented_height"),
    ] {
        if let (Some(w), Some(h)) = (value[w].as_u64(), value[h].as_u64()) {
            dimensions.push((label, format!("{w} × {h} px")));
        }
    }
    for (label, key) in [
        ("Format", "format"),
        ("Aspect ratio", "aspect_ratio"),
        ("Megapixels", "megapixels"),
    ] {
        if let Some(v) = scalar(&value[key]) {
            dimensions.push((label, v));
        }
    }
    let mut file = Vec::new();
    for (label, key, suffix) in [
        ("File size", "file_bytes", " bytes"),
        ("Bit depth", "bit_depth", " bits"),
        ("Transparency", "has_alpha", ""),
        ("EXIF orientation", "orientation", ""),
    ] {
        if let Some(v) = scalar(&value[key]) {
            file.push((label, format!("{v}{suffix}")));
        }
    }
    for (label, key) in [
        ("EXIF block", "exif_bytes"),
        ("XMP block", "xmp_bytes"),
        ("ICC profile", "icc_bytes"),
    ] {
        if let Some(bytes) = value[key].as_u64() {
            file.push((
                label,
                if bytes == 0 {
                    "Not present".into()
                } else {
                    format!("{bytes} bytes")
                },
            ));
        }
    }
    let detail = &value["details"];
    let mut capture = Vec::new();
    for (label, key, suffix) in [
        ("Camera make", "make", ""),
        ("Camera model", "model", ""),
        ("Lens", "lens_model", ""),
        ("ISO", "iso", ""),
        ("Exposure", "exposure_time", " s"),
        ("Aperture", "f_number", ""),
        ("Focal length", "focal_length", " mm"),
        ("Exposure compensation", "exposure_bias", " EV"),
    ] {
        if let Some(v) = scalar(&detail[key]) {
            if !v.is_empty() {
                capture.push((label, format!("{v}{suffix}")));
            }
        }
    }
    if let Ok(time) =
        serde_json::from_value::<lightcraft_meta::DateTime>(detail["capture_time"].clone())
    {
        capture.push(("Captured", time.to_iso()));
    }
    let mut location = Vec::new();
    for (label, key, suffix) in [
        ("Latitude", "latitude", "°"),
        ("Longitude", "longitude", "°"),
        ("Altitude", "altitude", " m"),
    ] {
        if let Some(v) = scalar(&detail["gps"][key]) {
            location.push((label, format!("{v}{suffix}")));
        }
    }
    for (label, key) in [("City", "city"), ("State", "state"), ("Country", "country")] {
        if let Some(v) = scalar(&detail[key]) {
            if !v.is_empty() {
                location.push((label, v));
            }
        }
    }
    let mut description = Vec::new();
    for (label, key) in [
        ("Title", "title"),
        ("Caption", "caption"),
        ("Artist", "artist"),
        ("Copyright", "copyright"),
        ("Software", "software"),
    ] {
        if let Some(v) = scalar(&detail[key]) {
            if !v.is_empty() {
                description.push((label, v));
            }
        }
    }
    vec![
        ("Dimensions", dimensions),
        ("File properties", file),
        ("Capture", capture),
        ("Location", location),
        ("Description", description),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .collect()
}

pub(super) fn metadata_rows(ui: &mut egui::Ui, value: &serde_json::Value, dark: bool) {
    let colors = ui_kit::chrome(dark);
    let sections = metadata_sections(value);
    let has_capture_or_location = sections
        .iter()
        .any(|(name, _)| matches!(*name, "Capture" | "Location"));
    for (section, rows) in sections {
        ui.add_space(10.0);
        ui.label(RichText::new(section).strong());
        egui::Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(1.0, colors.line))
            .corner_radius(8)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (label, value) in rows {
                    // Bound display work without changing the exact report/export below.
                    let display = if value.chars().count() > 256 {
                        format!("{}…", value.chars().take(256).collect::<String>())
                    } else {
                        value
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(label).size(12.0).color(colors.muted));
                        ui.add(egui::Label::new(display).wrap());
                    });
                    ui.add_space(3.0);
                }
            });
    }
    if value.get("details").is_some() && !has_capture_or_location {
        ui.label(
            RichText::new("No camera, capture-time or location fields were recorded.")
                .small()
                .color(colors.muted),
        );
    }
    ui.add_space(10.0);
    ui.collapsing("Full metadata report", |ui| {
        ui.label(
            RichText::new(
                "Exact values used by Save report. Long summaries above may be shortened.",
            )
            .small()
            .color(colors.muted),
        );
        if let Ok(text) = serde_json::to_string_pretty(value) {
            let report_id = ui.make_persistent_id("image-metadata-report-text");
            let reveal = ui.input(|input| {
                input.has_accesskit_action_request(
                    report_id,
                    egui::accesskit::Action::ScrollIntoView,
                )
            });
            let report_scroll = egui::ScrollArea::vertical()
                .id_salt("image-metadata-report")
                .min_scrolled_height(160.0)
                .max_height(260.0)
                .show(ui, |ui| {
                    let label = ui.label("Metadata report");
                    let mut text = text.as_str();
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .id(report_id)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    )
                    .labelled_by(label.id);
                });
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::unique("image-metadata-report-clip"),
                    report_scroll.inner_rect.intersect(ui.clip_rect()),
                )
            });
            if reveal {
                ui.scroll_to_rect_animation(
                    report_scroll.inner_rect,
                    Some(egui::Align::Center),
                    egui::style::ScrollAnimation::none(),
                );
            }
        }
    });
}
