//! Native icon paint emits typed intentions only. No ambient IO or generation.
use super::model::*;
use egui::{Align, Color32, FontId, RichText, Ui, vec2};
use unicode_segmentation::UnicodeSegmentation;
pub struct Theme {
    pub surface: Color32,
    pub canvas: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub error: Color32,
    pub body: FontId,
    pub heading: FontId,
    pub mono: FontId,
    pub dark: bool,
}
pub struct Frame {
    pub narrow: bool,
    pub external_busy: bool,
    pub text_renderer_ready: bool,
    pub validate: fn(&Request) -> Result<(), String>,
    pub color: fn(&str) -> Option<[u8; 4]>,
}
// Track only this workspace's text editors. Clipboard guards must never consume
// keyboard events belonging to Settings, another panel or a native modal.
fn clipboard_editors_id() -> egui::Id {
    egui::Id::unique("icon-workspace-clipboard-editors")
}
pub(super) fn begin_clipboard_frame(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(clipboard_editors_id(), Vec::<egui::Id>::new()));
}
pub(super) fn register_clipboard_editor(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| {
        let editors = d.get_temp_mut_or_default::<Vec<egui::Id>>(clipboard_editors_id());
        if !editors.contains(&id) && editors.len() < 12 {
            editors.push(id);
        }
    });
}
pub(super) fn owns_keyboard_focus(ctx: &egui::Context) -> bool {
    let Some(focused) = ctx.memory(|m| m.focused()) else {
        return false;
    };
    ctx.data(|d| {
        d.get_temp::<Vec<egui::Id>>(clipboard_editors_id())
            .is_some_and(|editors| editors.contains(&focused))
    })
}
fn prose(ui: &mut Ui, text: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.body.clone()).color(t.muted)).wrap());
    });
}
fn heading(ui: &mut Ui, text: &str, t: &Theme) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(t.heading.clone())
                .color(t.ink)
                .strong(),
        )
        .wrap(),
    );
}
fn button(ui: &mut Ui, label: &str, primary: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(if primary {
            t.on_accent
        } else {
            t.ink
        }))
        .fill(if primary { t.accent } else { t.surface })
        .stroke(egui::Stroke::new(
            1.0,
            if primary { t.accent } else { t.outline },
        ))
        .min_size(vec2(0.0, if f.narrow { 44.0 } else { 36.0 }))
        .wrap(),
    )
    .clicked()
}
fn choice(ui: &mut Ui, label: &str, active: bool, t: &Theme, f: &Frame) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(t.ink))
            .fill(t.surface)
            .stroke(egui::Stroke::new(
                if active { 2.0 } else { 1.0 },
                if active { t.accent } else { t.outline },
            ))
            .min_size(vec2(0.0, if f.narrow { 44.0 } else { 36.0 }))
            .wrap()
            .selected(active),
    )
    .clicked()
}
struct Limited<'a> {
    value: &'a mut String,
    limit: usize,
}
impl egui::TextBuffer for Limited<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Limited<'static>>()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.value
    }
    fn insert_text(&mut self, s: &str, index: egui::text::CharIndex) -> usize {
        if self.value.len().saturating_add(s.len()) > self.limit {
            0
        } else {
            egui::TextBuffer::insert_text(self.value, s, index)
        }
    }
    fn delete_char_range(&mut self, r: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.value, r)
    }
}
fn text(ui: &mut Ui, label: &str, value: &mut String, limit: usize, t: &Theme, f: &Frame) -> bool {
    let l = ui.label(RichText::new(label).color(t.ink));
    let mut b = Limited { value, limit };
    let r = ui
        .add_sized(
            [ui.available_width(), if f.narrow { 44.0 } else { 36.0 }],
            egui::TextEdit::singleline(&mut b)
                .id_salt(("icon-field", label))
                .font(t.body.clone())
                .margin(vec2(8.0, 8.0)),
        )
        .labelled_by(l.id);
    register_clipboard_editor(ui.ctx(), r.id);
    ui.painter().rect_stroke(
        r.rect,
        5,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    r.changed()
}
fn color(ui: &mut Ui, label: &str, value: &mut String, t: &Theme, f: &Frame) -> bool {
    let l = ui.label(RichText::new(label).color(t.ink));
    let rgba = (f.color)(value);
    let mut changed = false;
    ui.horizontal(|ui| {
        let side = if f.narrow { 44.0 } else { 36.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(side, side), egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::accesskit::Role::ColorWell, ui.is_enabled(), label)
        });
        let response = response
            .labelled_by(l.id)
            .on_hover_text(format!("Choose {}", label.to_lowercase()));
        if let Some([r, g, b, a]) = rgba {
            ui.painter().rect_filled(
                rect.shrink(3.0),
                3,
                Color32::from_rgba_unmultiplied(r, g, b, a),
            );
        } else {
            ui.painter().line_segment(
                [
                    rect.left_bottom() + vec2(4.0, -4.0),
                    rect.right_top() + vec2(-4.0, 4.0),
                ],
                egui::Stroke::new(2.0, t.error),
            );
        }
        ui.painter().rect_stroke(
            rect,
            5,
            egui::Stroke::new(1.0, t.outline),
            egui::StrokeKind::Inside,
        );
        let width = (ui.ctx().content_rect().width() - 56.0).clamp(140.0, 224.0);
        egui::Popup::menu(&response)
            .id(ui.make_persistent_id(("icon-color", label)))
            .width(width)
            .show(|ui| {
                ui.set_width(width);
                ui.spacing_mut().slider_width = width;
                ui.horizontal_wrapped(|ui| {
                    ui.label(label);
                    if ui.button("Done").clicked() {
                        ui.close();
                    }
                });
                let [r, g, b, a] = rgba.unwrap_or([128, 128, 128, 255]);
                let mut c = Color32::from_rgba_unmultiplied(r, g, b, a);
                if egui::color_picker::color_picker_color32(
                    ui,
                    &mut c,
                    egui::color_picker::Alpha::OnlyBlend,
                ) {
                    let [r, g, b, a] = c.to_srgba_unmultiplied();
                    *value = if a == 255 {
                        format!("#{r:02X}{g:02X}{b:02X}")
                    } else {
                        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
                    };
                    changed = true;
                }
            });
        let mut b = Limited { value, limit: 9 };
        let r = ui
            .add_sized(
                [ui.available_width(), side],
                egui::TextEdit::singleline(&mut b)
                    .id_salt(("icon-color-hex", label))
                    .font(t.body.clone())
                    .margin(vec2(8.0, 8.0)),
            )
            .labelled_by(l.id);
        register_clipboard_editor(ui.ctx(), r.id);
        ui.painter().rect_stroke(
            r.rect,
            5,
            egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
            egui::StrokeKind::Inside,
        );
        changed |= r.changed();
    });
    if (f.color)(value).is_none() {
        ui.colored_label(t.error, "Enter a valid hexadecimal color.");
    }
    changed
}
fn source(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, actions: &mut Vec<Intent>) {
    if !f.narrow {
        heading(ui, "Source", t);
    }
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [
            (SourceMode::Image, "Image"),
            (SourceMode::Text, "Letter / emoji"),
        ] {
            if choice(ui, label, s.mode == mode, t, f) {
                s.switch_source(mode);
            }
        }
    });
    match s.mode {
        SourceMode::Image => {
            if let Some(image) = &s.image {
                ui.add(egui::Label::new(RichText::new(&image.name).color(t.ink)).wrap());
                prose(
                    ui,
                    &format!("Prepared source: {} × {} px", image.width, image.height),
                    t,
                );
            } else {
                prose(
                    ui,
                    "Open or drop an image to prepare site and app icons.",
                    t,
                );
            }
            ui.horizontal_wrapped(|ui| {
                let idle = s.job.is_none() && !f.external_busy;
                if button(
                    ui,
                    if s.image.is_some() {
                        "Replace image"
                    } else {
                        "Open"
                    },
                    false,
                    idle,
                    t,
                    f,
                ) {
                    actions.push(Intent::Open {
                        instance: s.instance(),
                        revision: s.revision(),
                    });
                }
                if button(ui, "Paste image", false, idle, t, f) {
                    actions.push(Intent::Paste {
                        instance: s.instance(),
                        revision: s.revision(),
                    });
                }
            });
        }
        SourceMode::Text => {
            if text(
                ui,
                "Letter or emoji",
                &mut s.text.text,
                MAX_TEXT_BYTES,
                t,
                f,
            ) {
                s.changed();
            }
            let count = s.text.text.graphemes(true).count();
            if count > 4 {
                ui.colored_label(t.error, "Use at most four complete letters or emoji.");
            } else {
                prose(ui, &format!("{count} of 4 characters"), t);
            }
            if !f.text_renderer_ready {
                prose(
                    ui,
                    "Letter and emoji rendering is not connected in this prototype. Image artwork is available.",
                    t,
                );
            }
        }
    }
}
fn artwork(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    heading(ui, "Artwork", t);
    let mut changed = false;
    ui.label("Shape");
    ui.horizontal_wrapped(|ui| {
        for shape in [Shape::Square, Shape::Rounded, Shape::Circle] {
            if choice(ui, shape.label(), s.artwork.shape == shape, t, f) {
                changed |= s.artwork.shape != shape;
                s.artwork.shape = shape;
            }
        }
    });
    let label = ui.label("Padding");
    changed |= ui
        .add(
            egui::Slider::new(&mut s.artwork.padding, 0..=30)
                .suffix("% ")
                .integer(),
        )
        .labelled_by(label.id)
        .changed();
    if s.mode == SourceMode::Text {
        changed |= color(ui, "Text color", &mut s.text.color, t, f);
        let label = ui.label("Weight");
        changed |= ui
            .add(
                egui::Slider::new(&mut s.text.weight, 400..=900)
                    .step_by(100.0)
                    .integer(),
            )
            .labelled_by(label.id)
            .changed();
    } else {
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = if f.narrow { 44.0 } else { 36.0 };
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
            changed |= ui
                .checkbox(&mut s.artwork.fill, "Fill background")
                .changed();
        });
    }
    let active = s.mode == SourceMode::Text || s.artwork.fill || s.route != Route::Ico;
    ui.add_enabled_ui(active, |ui| {
        changed |= color(ui, "Background", &mut s.artwork.background, t, f);
    });
    if s.route.website() {
        prose(
            ui,
            "Apple and maskable icons use this opaque background.",
            t,
        );
    }
    if s.route == Route::App {
        prose(
            ui,
            "iOS icons use this opaque background. Android keeps the selected shape.",
            t,
        );
    }
    if s.route.website() {
        changed |= text(ui, "Site name", &mut s.artwork.site_name, 256, t, f);
    }
    if s.route == Route::Ico {
        heading(ui, "ICO sizes", t);
        prose(ui, "Select the frames included in favicon.ico.", t);
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = if f.narrow { 44.0 } else { 36.0 };
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
            ui.horizontal_wrapped(|ui| {
                for size in ICO_SIZES {
                    let mut selected = s.artwork.ico_sizes.contains(&size);
                    if ui.checkbox(&mut selected, format!("{size} px")).changed() {
                        s.artwork.ico_sizes.retain(|n| *n != size);
                        if selected {
                            s.artwork.ico_sizes.push(size);
                            s.artwork.ico_sizes.sort_unstable();
                        }
                        changed = true;
                    }
                }
            });
        });
        if s.artwork.ico_sizes.is_empty() {
            ui.colored_label(t.error, "Select at least one icon size.");
        }
    }
    if changed {
        s.changed();
    }
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            "Clear source",
            false,
            s.has_work() && s.job.is_none() && !f.external_busy,
            t,
            f,
        ) {
            s.confirm_clear_source = true;
        }
        if button(
            ui,
            "Reset",
            false,
            s.has_work() && s.job.is_none() && !f.external_busy,
            t,
            f,
        ) {
            s.confirm_reset = true;
        }
    });
}
fn status(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, actions: &mut Vec<Intent>) {
    if let Some(job) = s.job {
        ui.horizontal_wrapped(|ui| {
            prose(
                ui,
                if s.cancelling {
                    "Cancelling…"
                } else {
                    match job.kind {
                        Kind::Prepare => "Preparing icons…",
                        Kind::MemberPreview => "Preparing selected icon…",
                        Kind::Export => "Saving icons…",
                        Kind::Import => "Opening artwork…",
                        Kind::Copy => "Copying…",
                    }
                },
                t,
            );
            if button(ui, "Cancel", false, !s.cancelling, t, f) {
                if let Some(intent) = s.cancel() {
                    actions.push(intent);
                }
            }
        });
    }
    if let Some(error) = &s.error {
        ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
            ui.label(
                RichText::new("Could not update icons")
                    .color(t.error)
                    .strong(),
            );
            ui.add(egui::Label::new(RichText::new(error).color(t.error)).wrap());
        });
    }
    if let Some(notice) = &s.notice {
        prose(ui, notice, t);
    }
    if s.result().is_some() && !s.current() {
        prose(
            ui,
            "Artwork changed. Update the preview before copying or saving.",
            t,
        );
    }
}
fn canvas(ui: &mut Ui, s: &State, t: &Theme, f: &Frame) {
    let height = if f.narrow { 160.0 } else { 240.0 };
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.0), height),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(rect, 8, t.canvas);
    let selected = s.selected_member;
    let image = if let Some(index) = selected {
        s.member
            .as_ref()
            .filter(|m| m.target == index)
            .map(|m| (&m.texture, m.width, m.height))
    } else {
        s.result().map(|r| (&r.texture, r.width, r.height))
    };
    if let Some((texture, w, h)) = image {
        let side = rect.width().min(rect.height()) - 16.0;
        let scale = (side / w as f32).min(side / h as f32);
        let target =
            egui::Rect::from_center_size(rect.center(), vec2(w as f32 * scale, h as f32 * scale));
        let cell = 10.0;
        for y in 0..((target.height() / cell).ceil() as usize).min(64) {
            for x in 0..((target.width() / cell).ceil() as usize).min(64) {
                let tile = egui::Rect::from_min_size(
                    target.min + vec2(x as f32 * cell, y as f32 * cell),
                    vec2(cell, cell),
                )
                .intersect(target);
                ui.painter().rect_filled(
                    tile,
                    0,
                    Color32::from_gray(if t.dark {
                        if (x + y) % 2 == 0 { 35 } else { 45 }
                    } else if (x + y) % 2 == 0 {
                        235
                    } else {
                        250
                    }),
                );
            }
        }
        ui.painter().image(
            texture.id(),
            target,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if selected.is_some() {
                "Selected icon preview pending"
            } else if s.job.is_some() {
                "Preparing preview…"
            } else {
                "Your icon preview appears here"
            },
            t.body.clone(),
            t.muted,
        );
    }
    ui.painter().rect_stroke(
        rect,
        8,
        egui::Stroke::new(1.0, t.outline),
        egui::StrokeKind::Inside,
    );
    #[cfg(test)]
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::unique("icon-canvas"), rect));
}
fn outputs(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, actions: &mut Vec<Intent>) {
    heading(
        ui,
        if s.selected_member.is_some() {
            "Selected output"
        } else {
            "Artwork preview"
        },
        t,
    );
    if let Some(PreviewTarget::Entry(index)) = s.selected_member {
        if let Some(entry) = s.result().and_then(|r| r.entries.get(index)) {
            ui.add(egui::Label::new(&entry.name).wrap());
        }
    }
    if let Some(target) = s.selected_member {
        match target {
            PreviewTarget::IcoFrame(size) => {
                ui.label(format!("ICO frame {size} × {size} px"));
            }
            PreviewTarget::Appearance(size) => {
                ui.label(format!("Appearance sample {size} × {size} px"));
            }
            PreviewTarget::Entry(_) => {}
        }
    }
    canvas(ui, s, t, f);
    status(ui, s, t, f, actions);
    let idle = s.job.is_none() && !f.external_busy;
    let ready = s.export_enabled() && !f.external_busy;
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Update preview", !s.current(), idle, t, f) {
            if let Some(i) = s.request(f.text_renderer_ready, f.validate) {
                actions.push(i);
            }
        }
        if button(ui, s.route.save_label(), s.current(), ready, t, f) {
            if let Some(i) = s.save(if s.route == Route::Ico {
                Export::Ico
            } else {
                Export::Package
            }) {
                actions.push(i);
            }
        }
    });
    if s.route.website() {
        if f.narrow {
            ui.columns(2, |columns| {
                if button(
                    &mut columns[0],
                    "Copy installation HTML",
                    false,
                    ready,
                    t,
                    f,
                ) {
                    if let Some(i) = s.copy() {
                        actions.push(i);
                    }
                }
                if button(&mut columns[1], "Save manifest", false, ready, t, f) {
                    if let Some(i) = s.save(Export::Manifest) {
                        actions.push(i);
                    }
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                if button(ui, "Copy installation HTML", false, ready, t, f) {
                    if let Some(i) = s.copy() {
                        actions.push(i);
                    }
                }
                if button(ui, "Save manifest", false, ready, t, f) {
                    if let Some(i) = s.save(Export::Manifest) {
                        actions.push(i);
                    }
                }
            });
        }
    }
    if s.selected_member.is_some() {
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Show artwork", false, idle, t, f) {
                s.show_artwork();
            }
            if s.member.is_none() && button(ui, "Preview selected icon", false, ready, t, f) {
                if let Some(index) = s.selected_member {
                    if let Some(i) = s.preview_target(index) {
                        actions.push(i);
                    }
                }
            }
        });
    }
}
fn package_row(
    ui: &mut Ui,
    entry: &Entry,
    selected: bool,
    ready: bool,
    t: &Theme,
    f: &Frame,
) -> bool {
    let width = ui.available_width().max(1.0);
    let mut clicked = false;
    let metadata = if entry.kind == EntryKind::Ico {
        format!(
            "Frames: {} px",
            entry
                .frames
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    } else if let (Some(w), Some(h)) = (entry.width, entry.height) {
        format!("{w} × {h}{}", if entry.opaque { " · Opaque" } else { "" })
    } else {
        if entry.kind == EntryKind::Manifest {
            "Web manifest".into()
        } else {
            "Installation HTML".into()
        }
    };
    let mut filename = |ui: &mut Ui| {
        let response = if entry.kind == EntryKind::Png {
            ui.add_enabled(
                ready,
                egui::Button::new(RichText::new(&entry.name).font(t.body.clone()))
                    .selected(selected)
                    .wrap()
                    .min_size(vec2(
                        ui.available_width(),
                        if f.narrow { 44.0 } else { 36.0 },
                    )),
            )
        } else {
            ui.add(
                egui::Label::new(RichText::new(&entry.name).font(t.body.clone()).color(t.ink))
                    .wrap(),
            )
        };
        if entry.kind == EntryKind::Png {
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::accesskit::Role::Button,
                    ready,
                    format!("Preview {}", entry.name),
                )
            });
            clicked = response.clicked();
        }
        #[cfg(test)]
        ui.ctx().data_mut(|d| {
            let rows = d.get_temp_mut_or_default::<Vec<(String, egui::Rect)>>(egui::Id::unique(
                "icon-package-rows",
            ));
            rows.retain(|(name, _)| name != &entry.name);
            rows.push((entry.name.clone(), response.rect));
        });
    };
    if width < 420.0 {
        filename(ui);
        prose(ui, &metadata, t);
    } else {
        let meta = 140.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.allocate_ui_with_layout(
                vec2(width - meta - 12.0, 0.0),
                egui::Layout::top_down(Align::Min),
                |ui| filename(ui),
            );
            ui.allocate_ui_with_layout(vec2(meta, 0.0), egui::Layout::top_down(Align::Min), |ui| {
                prose(ui, &metadata, t)
            });
        });
    }
    clicked
}
fn details(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, actions: &mut Vec<Intent>) {
    let ready = s.export_enabled() && !f.external_busy;
    if s.current() {
        let sizes = if s.route == Route::App {
            vec![29, 40, 60, 120, 180]
        } else {
            vec![16, 32, 48, 96, 180]
        };
        egui::CollapsingHeader::new("Small-size previews").show(ui, |ui| {
            prose(
                ui,
                "Appearance samples; these do not change the exported file list.",
                t,
            );
            ui.horizontal_wrapped(|ui| {
                for size in sizes {
                    if button(ui, &format!("{size} px sample"), false, ready, t, f) {
                        if let Some(intent) = s.preview_target(PreviewTarget::Appearance(size)) {
                            actions.push(intent);
                        }
                    }
                }
            });
        });
        if s.route == Route::Ico {
            let sizes = s.artwork.ico_sizes.clone();
            ui.horizontal_wrapped(|ui| {
                for size in sizes {
                    if button(ui, &format!("Frame {size} px"), false, ready, t, f) {
                        if let Some(intent) = s.preview_target(PreviewTarget::IcoFrame(size)) {
                            actions.push(intent);
                        }
                    }
                }
            });
        }
    }
    if let Some(result) = s.result() {
        let summary = match s.route {
            Route::Ico => format!("{} selected frames", s.artwork.ico_sizes.len()),
            Route::App => "19 PNG files · iOS and Android".into(),
            _ => "8 image files + manifest + installation HTML".into(),
        };
        prose(ui, &summary, t);
        if s.route == Route::App {
            prose(
                ui,
                "Both platforms are included. Select a file to inspect its actual background.",
                t,
            );
        }
        let entries = result.entries.clone();
        let notes = result.notes.clone();
        let snippet = result.snippet.clone();
        let selected = s.selected_member;
        let mut open = None;
        egui::CollapsingHeader::new("Package files")
            .default_open(!f.narrow)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("icon-members")
                    .max_height(if f.narrow { 168.0 } else { 230.0 })
                    .min_scrolled_height(100.0)
                    .show(ui, |ui| {
                        for (index, entry) in entries.iter().enumerate() {
                            if package_row(
                                ui,
                                entry,
                                selected == Some(PreviewTarget::Entry(index)),
                                ready,
                                t,
                                f,
                            ) {
                                open = Some(index);
                            }
                            ui.add_space(6.0);
                        }
                    });
            });
        if let Some(index) = open {
            if let Some(i) = s.preview_member(index) {
                actions.push(i);
            }
        }
        if let Some(snippet) = snippet {
            let reveal = ui.make_persistent_id("icon-install-reveal");
            let response = egui::CollapsingHeader::new("Installation HTML").show(ui, |ui| {
                let mut shown = bounded_text(&snippet);
                let area = egui::ScrollArea::vertical()
                    .id_salt("icon-html")
                    .min_scrolled_height(140.0)
                    .max_height(180.0)
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, t.outline))
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                let response = ui.add(
                                    egui::TextEdit::multiline(&mut shown)
                                        .font(t.mono.clone())
                                        .frame(egui::Frame::NONE)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(7),
                                );
                                register_clipboard_editor(ui.ctx(), response.id);
                                response
                            })
                            .response
                            .rect
                    });
                area.inner_rect
            });
            if response.header_response.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(reveal, true));
            }
            if ui
                .ctx()
                .data(|d| d.get_temp::<bool>(reveal).unwrap_or(false))
                && response.fully_open()
            {
                if let Some(rect) = response.body_returned {
                    ui.scroll_to_rect(rect, Some(Align::Center));
                }
                ui.ctx().data_mut(|d| d.remove::<bool>(reveal));
            }
        }
        for note in notes {
            prose(ui, &note, t);
        }
    }
}
fn show_inner(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    let mut actions = Vec::new();
    let confirmation = s.pending.is_some() || s.confirm_reset || s.confirm_clear_source;
    let reveal_id = ui.make_persistent_id(("icon-confirmation-reveal", s.instance()));
    let was_confirming = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(reveal_id).unwrap_or(false));
    ui.ctx()
        .data_mut(|d| d.insert_temp(reveal_id, confirmation));
    let confirmation_top = ui.next_widget_position();

    if s.pending.is_some() {
        heading(ui, "Replace the source image?", t);
        prose(ui, "Your text draft and artwork options are kept.", t);
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Keep current image", false, true, t, f) {
                s.pending = None;
            }
            if button(ui, "Replace image", true, s.job.is_none(), t, f) {
                s.replace_pending();
            }
        });
    }
    if s.confirm_clear_source {
        heading(ui, "Clear the current source?", t);
        prose(
            ui,
            "The inactive source draft and artwork options are kept. Saved files are unchanged.",
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Keep source", false, true, t, f) {
                s.confirm_clear_source = false;
            }
            if button(ui, "Clear current source", true, s.job.is_none(), t, f) {
                s.clear_source();
            }
        });
    }
    if s.confirm_reset {
        heading(ui, "Clear the shared icon workspace?", t);
        prose(
            ui,
            "Source images, text edits and results in all four icon tools will be cleared. Saved files are kept.",
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Keep work", false, true, t, f) {
                s.confirm_reset = false;
            }
            if button(ui, "Clear icon workspace", true, s.job.is_none(), t, f) {
                s.reset();
            }
        });
    }
    let frozen = s.pending.is_some() || s.confirm_reset || s.confirm_clear_source;
    ui.add_enabled_ui(!frozen, |ui| {
        if ui.available_width() >= 740.0 {
            let available = ui.available_width();
            let controls = (available * 0.35).clamp(280.0, 340.0);
            let gap = 24.0;
            let result_width = (available - controls - gap).max(1.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    vec2(controls, 0.0),
                    egui::Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        source(ui, s, t, f, &mut actions);
                        ui.add_space(16.0);
                        artwork(ui, s, t, f);
                    },
                );
                ui.allocate_ui_with_layout(
                    vec2(result_width, 0.0),
                    egui::Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        outputs(ui, s, t, f, &mut actions);
                        ui.add_space(12.0);
                        details(ui, s, t, f, &mut actions);
                    },
                );
            });
        } else {
            source(ui, s, t, f, &mut actions);
            ui.add_space(12.0);
            outputs(ui, s, t, f, &mut actions);
            ui.add_space(20.0);
            artwork(ui, s, t, f);
            ui.add_space(20.0);
            details(ui, s, t, f, &mut actions);
        }
    });
    if confirmation && !was_confirming {
        ui.scroll_to_rect(
            egui::Rect::from_min_size(confirmation_top, vec2(1.0, 1.0)),
            Some(Align::Min),
        );
    }
    actions
}

/// Preserve the app's gutter and spacing rhythm without adding nested cards.
pub fn show(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    egui::Frame::NONE
        .inner_margin(egui::Margin::same(if f.narrow { 12 } else { 16 }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = vec2(12.0, 8.0);
            show_inner(ui, s, t, f)
        })
        .inner
}
