//! A virtualized, read-only page report; the selected page exposes raw coordinates separately.

use craft::theme::Variant;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _};
use craft::ui::display::{Divider, Elide, Text};
use craft::ui::patterns::form_dialogs::{Param, ParamKind, PropertyRow};
use craft::ui::style::TypeRole;
use craft::ui::text::SelectableText;
use pdfcraft_engine::{Document, PageGeometry};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Unit {
    Points,
    Millimetres,
    Inches,
}

impl Unit {
    fn from_id(id: Option<&str>) -> Self {
        match id {
            Some("mm") => Self::Millimetres,
            Some("in") => Self::Inches,
            _ => Self::Points,
        }
    }

    fn factor(self) -> f64 {
        match self {
            Self::Points => 1.0,
            Self::Millimetres => 25.4 / 72.0,
            Self::Inches => 1.0 / 72.0,
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Points => "pt",
            Self::Millimetres => "mm",
            Self::Inches => "in",
        }
    }

    fn size(self, size: Option<[f64; 2]>) -> String {
        match size {
            Some([w, h]) => format!("{} × {} {}", number(w * self.factor()), number(h * self.factor()), self.suffix()),
            None => tl!("Unavailable").to_string(),
        }
    }
}

fn number(n: f64) -> String {
    if n != 0.0 && !(0.01..1.0e7).contains(&n.abs()) { format!("{n:.4e}") } else { format!("{n:.2}") }
}

fn coordinates(rect: Option<[f64; 4]>) -> String {
    rect.map(|r| format!("[{}, {}, {}, {}]", number(r[0]), number(r[1]), number(r[2]), number(r[3])))
        .unwrap_or_else(|| tl!("Unavailable").to_string())
}

/// Bounds text shaping without changing the full label in the engine's report.
fn preview_label(label: &str) -> String {
    let mut chars = label.chars();
    let mut preview: String = chars.by_ref().take(80).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if chars.next().is_some() {
        preview.push('…');
    }
    preview
}

fn line(ui: &mut egui::Ui, text: String) {
    Text::new(text).elide(Elide::End).show(ui);
}

fn detail(ui: &mut egui::Ui, label: &str, text: String) {
    let label = tl!(label).to_string();
    Text::new(label.clone()).role(TypeRole::BodyStrong).show(ui);
    SelectableText::new(label, &text).multiline().show(ui);
}

pub(super) fn rows(doc: &Document) -> Vec<PropertyRow> {
    let pages = Arc::new(doc.page_geometry());
    let units = Param::new(
        "geometry.units",
        tl!("Dimensions in").to_string(),
        ParamKind::choice(
            [("pt", "Points (pt)"), ("mm", "Millimetres (mm)"), ("in", "Inches (in)")]
                .map(|(id, name)| (id.to_owned(), tl!(name).to_string().into()))
                .to_vec(),
            Some("pt".into()),
        ),
    );
    let report = Param::custom("geometry.report", tl!("Page dimensions").to_string(), move |ui, fields, _| {
        let unit = Unit::from_id(fields.text("geometry.units"));
        let mut selected = fields.int("geometry.selected").and_then(|n| usize::try_from(n).ok()).filter(|n| *n < pages.len()).unwrap_or(0);
        let response = ui
            .vertical(|ui| {
                // The host's egui visuals may differ from this dialog's resolved RootEnv.
                // Semantic controls keep text, selection and focus in the form's own theme.
                Text::new(
                    tl!("Effective paper and visible crop sizes include UserUnit and rotation. Select a page for its box coordinates.").to_string(),
                )
                .show(ui);
                if pages.is_empty() {
                    Text::new(tl!("No pages are available for inspection.").to_string()).show(ui);
                    return;
                }
                let line_height = ui.text_style_height(&egui::TextStyle::Body);
                let button_height = if ui.ctx().content_rect().width() < 600.0 { 48.0 } else { ui.spacing().interact_size.y };
                let row_height = button_height + 3.0 * line_height + 5.0 * ui.spacing().item_spacing.y;
                let viewport = (ui.ctx().content_rect().height() * 0.4).clamp(120.0, 360.0);
                egui::ScrollArea::vertical()
                    .id_salt("properties-page-dimensions")
                    .min_scrolled_height(120.0)
                    .max_height(viewport)
                    .auto_shrink([false, false])
                    .show_rows(ui, row_height, pages.len(), |ui, range| {
                        for index in range {
                            let Some(page) = pages.get(index) else { continue };
                            ui.push_id(index, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(ui.available_width(), row_height),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        let title = format!("{} {} · {}", tl!("Page"), page.physical_page, preview_label(&page.label));
                                        let (_, button_rect) = ui.allocate_space(egui::vec2(ui.available_width(), button_height));
                                        let is_selected = selected == index;
                                        if Button::new(title)
                                            .variant(if is_selected { Variant::PRIMARY } else { Variant::SECONDARY })
                                            .selected(is_selected)
                                            .show_at(ui, button_rect)
                                            .clicked()
                                        {
                                            selected = index;
                                        }
                                        line(ui, format!("{}: {}", tl!("Paper"), unit.size(page.paper_points)));
                                        line(ui, format!("{}: {}", tl!("Visible"), unit.size(page.visible_points)));
                                        line(ui, format!("{}: {}", tl!("Rotation"), rotation(page)));
                                    },
                                );
                            });
                        }
                    });
                if let Some(page) = pages.get(selected) {
                    Divider::horizontal().show(ui);
                    Text::new(format!("{} {}", tl!("Page"), page.physical_page)).role(TypeRole::BodyStrong).show(ui);
                    detail(ui, "Page label", preview_label(&page.label));
                    detail(ui, "Paper dimensions", unit.size(page.paper_points));
                    detail(ui, "Visible crop dimensions", unit.size(page.visible_points));
                    if let Some(reason) = page.unavailable_reason {
                        Text::new(tl!(reason).to_string()).show(ui);
                    }
                    detail(ui, "UserUnit (points per user-space unit)", page.user_unit.map(number).unwrap_or_else(|| tl!("Unavailable").to_string()));
                    Text::new(
                        tl!("Box coordinates below are unrotated user-space values [x0, y0, x1, y1], independent of the units selected above.")
                            .to_string(),
                    )
                    .show(ui);
                    detail(ui, "Effective MediaBox", coordinates(page.media_box));
                    detail(ui, "Effective CropBox", coordinates(page.crop_box));
                    detail(ui, "Declared MediaBox (resolved, may be inherited)", coordinates(page.raw_media_box));
                    detail(
                        ui,
                        "Declared CropBox (resolved, may be inherited)",
                        if page.crop_defaulted { tl!("Not declared; defaults to MediaBox.").to_string() } else { coordinates(page.raw_crop_box) },
                    );
                }
            })
            .response;
        fields.set("geometry.selected", selected as i64);
        response
    })
    .companions(["geometry.selected"])
    .full_width();
    vec![PropertyRow::field(units), PropertyRow::field(report)]
}

fn rotation(page: &PageGeometry) -> String {
    page.rotation.map(|n| format!("{n}°")).unwrap_or_else(|| tl!("Unavailable").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_units_and_coordinate_labels_stay_distinct() {
        assert_eq!(Unit::Points.size(Some([720.0, 576.0])), "720.00 × 576.00 pt");
        assert_eq!(Unit::Millimetres.size(Some([720.0, 576.0])), "254.00 × 203.20 mm");
        assert_eq!(Unit::Inches.size(Some([720.0, 576.0])), "10.00 × 8.00 in");
        assert_eq!(coordinates(Some([-18.0, 36.0, 594.0, 756.0])), "[-18.00, 36.00, 594.00, 756.00]");
    }

    #[test]
    fn long_unicode_labels_and_extreme_numbers_have_bounded_previews() {
        let label = "漢字\n".repeat(1000);
        let preview = preview_label(&label);
        assert_eq!(preview.chars().count(), 81);
        assert!(!preview.contains('\n'));
        assert_eq!(number(1.0e30), "1.0000e30");
        assert_eq!(Unit::from_id(Some("unknown")).suffix(), "pt");
    }

    #[test]
    fn inspection_refresh_keeps_units_and_never_commits_a_document_edit() {
        use crate::dialogs::properties::{PropsTab, properties_id};
        use pdfcraft_engine::Edit;
        use serde_json::json;

        let mut app = crate::PdfCraftApp::for_unit_tests();
        let ctx = egui::Context::default();
        let bytes = app.session.create_blank(200.0, 300.0, 1).unwrap();
        app.open_bytes(&ctx, "geometry.pdf", None, bytes.as_ref().clone()).unwrap();
        let id = app.active_ids().unwrap().1;
        let doc = app.session.get(id).unwrap();
        let original = (doc.bytes.clone(), doc.edit_generation(), doc.dirty);
        app.open_properties(&ctx, PropsTab::PageDimensions);
        app.dialogs.set_json_field(&ctx, properties_id(), "geometry.units", json!("mm")).unwrap();
        app.dialogs.set_json_field(&ctx, properties_id(), "geometry.selected", json!(0)).unwrap();
        assert!(app.prepare_properties(&ctx));
        let doc = app.session.get(id).unwrap();
        assert_eq!((doc.bytes.clone(), doc.edit_generation(), doc.dirty), original);
        app.session.apply(id, Edit::RotatePages { pages: vec![0], degrees: 90 }).unwrap();
        assert!(app.prepare_properties(&ctx));
        let (fields, tab) = app.properties_fields().unwrap();
        assert_eq!(tab, PropsTab::PageDimensions);
        assert_eq!(fields.text("geometry.units"), Some("mm"));
        assert_eq!(app.session.get(id).unwrap().page_geometry()[0].paper_points, Some([300.0, 200.0]));
        app.session.undo(id).unwrap();
        assert!(app.prepare_properties(&ctx));
        assert_eq!(app.session.get(id).unwrap().page_geometry()[0].paper_points, Some([200.0, 300.0]));
        let doc = app.session.get(id).unwrap();
        let before_ok = (doc.bytes.clone(), doc.edit_generation(), doc.dirty);
        assert!(app.finish_properties(&ctx));
        let doc = app.session.get(id).unwrap();
        assert_eq!((doc.bytes.clone(), doc.edit_generation(), doc.dirty), before_ok);
    }
}
