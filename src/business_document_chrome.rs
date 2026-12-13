//! Original document-workbench chrome, using the shared native tool vocabulary.
use crate::{Workspace, home_fonts, icons, ui_kit};
use egui::{FontId, Rect, RichText, Role, Sense, Stroke, StrokeKind, WidgetInfo, vec2};
use polymath_local_tools::documents::DocumentKind;
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct HeaderActions {
    pub back: bool,
    pub types: bool,
    pub open: bool,
}

pub(crate) fn header(
    ui: &mut egui::Ui,
    selected: Option<DocumentKind>,
    busy: bool,
    dark: bool,
) -> HeaderActions {
    let colors = ui_kit::chrome(dark);
    let mut actions = HeaderActions::default();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        actions.back = ui
            .add(
                egui::Button::image_and_text(
                    icons::image("chevron-left", 16.0, colors.muted),
                    RichText::new("All utilities").font(medium(ui, 13.0)),
                )
                .frame(false)
                .min_size(vec2(0.0, 34.0)),
            )
            .clicked();
        if selected.is_some() {
            actions.types = ui
                .add(
                    egui::Button::image_and_text(
                        icons::image("layout-grid", 16.0, colors.muted),
                        RichText::new("Document types").font(medium(ui, 13.0)),
                    )
                    .frame(false)
                    .min_size(vec2(0.0, 34.0)),
                )
                .clicked();
        }
        actions.open = ui
            .add_enabled(
                !busy,
                egui::Button::image_and_text(
                    icons::image("folder-open", 16.0, colors.muted),
                    RichText::new("Open draft").font(medium(ui, 13.0)),
                )
                .fill(colors.surface)
                .stroke(Stroke::new(1.0, colors.line))
                .min_size(vec2(0.0, 34.0)),
            )
            .clicked();
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add(icons::image(
            selected.map_or("files", document_icon),
            24.0,
            Workspace::Utilities.accent(dark),
        ));
        heading(
            ui,
            selected.map_or("Business documents", DocumentKind::title),
            22.0,
            dark,
        );
    });
    ui.label(
        RichText::new(selected.map_or(
            "Choose a document to create, or continue an open draft.",
            purpose,
        ))
        .size(13.0)
        .color(colors.muted),
    );
    actions
}

pub(crate) fn heading(ui: &mut egui::Ui, text: &str, size: f32, dark: bool) -> egui::Response {
    ui.label(
        RichText::new(text)
            .font(semibold(ui, size))
            .color(ui_kit::chrome(dark).ink),
    )
}

/// Apply only inside the field scope; document paper retains its own colors.
pub(crate) fn apply_field_style(ui: &mut egui::Ui, dark: bool) {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Utilities.accent(dark);
    let visuals = ui.visuals_mut();
    visuals.extreme_bg_color = colors.surface;
    visuals.widgets.inactive.bg_fill = colors.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, colors.line);
    visuals.widgets.hovered.bg_fill = colors.surface;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, accent);
    visuals.widgets.active.bg_fill = colors.surface;
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, accent);
    visuals.selection.stroke = Stroke::new(1.0, accent);
}

/// The caller supplies scrolling and owns all draft state.
pub(crate) fn library(
    ui: &mut egui::Ui,
    dark: bool,
    is_dirty: impl Fn(DocumentKind) -> bool,
) -> Option<DocumentKind> {
    let mut selected = None;
    let columns = if ui.available_width() >= 660.0 { 2 } else { 1 };
    for group in [
        "Sales",
        "Payments & corrections",
        "Purchasing & delivery",
        "Time & expenses",
    ] {
        let kinds: Vec<_> = DocumentKind::ALL
            .into_iter()
            .filter(|kind| {
                kind.group() == group && polymath_local_tools::tool_scope::is_enabled(kind.id())
            })
            .collect();
        if kinds.is_empty() {
            continue;
        }
        ui.add_space(16.0);
        heading(ui, group, 16.0, dark);
        ui.add_space(6.0);
        for row in kinds.chunks(columns) {
            ui.columns(columns, |columns| {
                let layouts: Vec<_> = columns
                    .iter()
                    .zip(row)
                    .map(|(ui, kind)| card_layout(ui, *kind, is_dirty(*kind), dark))
                    .collect();
                let row_height = layouts
                    .iter()
                    .fold(0.0_f32, |h, layout| h.max(layout.height));
                for ((ui, kind), layout) in columns.iter_mut().zip(row).zip(layouts) {
                    ui.push_id(kind.id(), |ui| {
                        if card(ui, *kind, layout, row_height, dark).clicked() {
                            selected = Some(*kind);
                        }
                    });
                }
            });
            ui.add_space(6.0);
        }
    }
    selected
}

struct CardLayout {
    title: Arc<egui::Galley>,
    detail: Arc<egui::Galley>,
    status: Option<Arc<egui::Galley>>,
    detail_y: f32,
    height: f32,
}

fn card_layout(ui: &egui::Ui, kind: DocumentKind, dirty: bool, dark: bool) -> CardLayout {
    let colors = ui_kit::chrome(dark);
    let width = ui.available_width();
    let title = ui.painter().layout(
        kind.title().into(),
        semibold(ui, 14.0),
        colors.ink,
        (width - 96.0).max(1.0),
    );
    let detail = ui.painter().layout(
        purpose(kind).into(),
        FontId::proportional(12.0),
        colors.muted,
        (width - 66.0).max(1.0),
    );
    let status = dirty.then(|| {
        ui.painter().layout(
            "Unsaved draft".into(),
            medium(ui, 11.0),
            Workspace::Utilities.accent(dark),
            (width - 66.0).max(1.0),
        )
    });
    let detail_y = 12.0 + title.size().y.max(28.0) + 4.0;
    let height = detail_y
        + detail.size().y
        + status.as_ref().map_or(0.0, |galley| galley.size().y + 6.0)
        + 12.0;
    CardLayout {
        title,
        detail,
        status,
        detail_y,
        height,
    }
}

fn card(
    ui: &mut egui::Ui,
    kind: DocumentKind,
    layout: CardLayout,
    row_height: f32,
    dark: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Utilities.accent(dark);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), row_height.max(layout.height)),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), kind.title()));
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();
    let fill = if pressed {
        colors.hover.lerp_to_gamma(accent, 0.12)
    } else if hovered {
        colors.hover
    } else {
        colors.surface
    };
    ui.painter().rect_filled(rect, 9, fill);
    ui.painter().rect_stroke(
        rect,
        9,
        Stroke::new(
            1.0,
            if hovered || pressed {
                accent
            } else {
                colors.line
            },
        ),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_size(rect.min + vec2(14.0, 12.0), vec2(28.0, 28.0));
    ui.painter().rect_filled(
        icon_rect,
        7,
        accent.gamma_multiply(if dark { 0.14 } else { 0.08 }),
    );
    icons::paint(ui, icon_rect, document_icon(kind), 17.0, accent);
    let heading_height = layout.title.size().y.max(28.0);
    ui.painter().galley(
        rect.min + vec2(52.0, 12.0 + (heading_height - layout.title.size().y) * 0.5),
        layout.title,
        colors.ink,
    );
    let status_y = layout.detail_y + layout.detail.size().y + 6.0;
    ui.painter().galley(
        rect.min + vec2(52.0, layout.detail_y),
        layout.detail,
        colors.muted,
    );
    if let Some(status) = layout.status {
        ui.painter()
            .galley(rect.min + vec2(52.0, status_y), status, accent);
    }
    icons::paint(
        ui,
        Rect::from_center_size(rect.right_top() + vec2(-24.0, 26.0), vec2(20.0, 20.0)),
        "chevron-right",
        16.0,
        colors.muted,
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            8,
            Stroke::new(2.0, accent),
            StrokeKind::Inside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(Some(egui::Align::Center));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn semibold(ui: &egui::Ui, size: f32) -> FontId {
    if home_fonts::ready(ui.ctx()) {
        home_fonts::heading(size)
    } else {
        FontId::proportional(size)
    }
}

fn medium(ui: &egui::Ui, size: f32) -> FontId {
    if home_fonts::ready(ui.ctx()) {
        home_fonts::medium(size)
    } else {
        FontId::proportional(size)
    }
}

fn document_icon(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Receipt => "file-check",
        DocumentKind::Quote => "message-square-quote",
        DocumentKind::ExpenseReport => "file-spreadsheet",
        DocumentKind::PackingSlip => "list-checks",
        DocumentKind::InvoiceHours => "clock",
        DocumentKind::PurchaseOrder => "file-input",
        DocumentKind::ProformaInvoice => "file-pen-line",
        DocumentKind::CreditNote => "file-minus",
        DocumentKind::Invoice | DocumentKind::Bill => "file-text",
    }
}

pub(crate) fn purpose(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Invoice => "Itemized charges, discounts and tax",
        DocumentKind::Receipt => "Record a payment and its reference",
        DocumentKind::Quote => "Propose prices with a validity date",
        DocumentKind::Bill => "A compact customer bill",
        DocumentKind::ExpenseReport => "Dated expenses and reimbursement",
        DocumentKind::PackingSlip => "Shipment contents without prices",
        DocumentKind::InvoiceHours => "Minutes worked at an hourly rate",
        DocumentKind::PurchaseOrder => "Order items from a supplier",
        DocumentKind::ProformaInvoice => "A preliminary statement of value",
        DocumentKind::CreditNote => "Credit items against an original invoice",
    }
}
