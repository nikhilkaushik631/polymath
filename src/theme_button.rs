//! Icon controls shared by the native shell.
use egui::{Color32, Sense, Stroke, StrokeKind, vec2};

/// The shell's compact icon control. Keep hover, selected, focus and labels
/// consistent even when a sibling editor changes egui's global widget style.
pub fn icon(
    ui: &mut egui::Ui,
    name: &str,
    label: &str,
    dark: bool,
    selected: bool,
    accent: Color32,
) -> egui::Response {
    let size = if crate::mobile::enabled(ui.ctx()) {
        48.0
    } else {
        30.0
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    let chrome = crate::ui_kit::chrome(dark);
    let enabled = ui.is_enabled();
    let background = if !enabled {
        Color32::TRANSPARENT
    } else if selected {
        chrome
            .surface
            .lerp_to_gamma(accent, if dark { 0.24 } else { 0.12 })
    } else if response.hovered() || response.has_focus() {
        chrome.hover
    } else {
        Color32::TRANSPARENT
    };
    if background != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 8, background);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            9,
            Stroke::new(1.5, accent),
            StrokeKind::Outside,
        );
    }
    let ink = if !enabled {
        chrome.muted
    } else if selected {
        accent
    } else {
        chrome.ink
    };
    crate::icons::paint(
        ui,
        rect,
        name,
        if crate::mobile::enabled(ui.ctx()) {
            18.0
        } else {
            16.0
        },
        ink,
    );
    response
        .on_hover_cursor(if enabled {
            egui::CursorIcon::PointingHand
        } else {
            egui::CursorIcon::Default
        })
        .on_hover_text(label)
}
