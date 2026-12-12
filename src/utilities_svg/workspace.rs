//! Original restrained native SVG workbench. Paint emits intentions only.
use super::model::*;
use egui::{Align, Color32, FontId, RichText, Ui, vec2};
use polymath_svg_tools as svg_core;
use svg_core::{Precision, PreviewBackground};
pub struct Theme {
    pub surface: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub error: Color32,
    pub body: FontId,
    pub heading: FontId,
    pub mono: FontId,
}
pub struct Frame {
    pub narrow: bool,
    pub external_busy: bool,
}
// Track only this workspace's text editors. Clipboard guards must never consume
// keyboard events belonging to Settings, another panel or a native modal.
fn clipboard_editors_id() -> egui::Id {
    egui::Id::unique("svg-workspace-clipboard-editors")
}
pub(super) fn begin_clipboard_frame(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(clipboard_editors_id(), Vec::<egui::Id>::new()));
}
pub(super) fn register_clipboard_editor(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| {
        let editors = d.get_temp_mut_or_default::<Vec<egui::Id>>(clipboard_editors_id());
        if !editors.contains(&id) && editors.len() < 4 {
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
    ui.add(egui::Label::new(RichText::new(text).font(t.heading.clone()).color(t.ink)).wrap());
}
fn button(ui: &mut Ui, text: &str, primary: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).font(t.body.clone()).color(if primary {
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
fn choice(ui: &mut Ui, text: &str, selected: bool, t: &Theme, f: &Frame) -> bool {
    ui.add(
        egui::Button::new(RichText::new(text).font(t.body.clone()).color(t.ink))
            .fill(t.surface)
            .stroke(egui::Stroke::new(
                if selected { 2.0 } else { 1.0 },
                if selected { t.accent } else { t.outline },
            ))
            .min_size(vec2(0.0, if f.narrow { 44.0 } else { 36.0 }))
            .wrap(),
    )
    .clicked()
}
struct Limited<'a>(&'a mut String, &'a mut bool);
impl egui::TextBuffer for Limited<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Limited<'static>>()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.0
    }
    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        if self.0.len().saturating_add(text.len()) > svg_core::MAX_SOURCE_BYTES {
            *self.1 = true;
            0
        } else {
            egui::TextBuffer::insert_text(self.0, text, index)
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.0, range)
    }
}
fn status(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, a: &mut Vec<Intent>) {
    if s.job.is_some() {
        ui.horizontal_wrapped(|ui| {
            prose(
                ui,
                if s.cancelling {
                    "Cancelling…"
                } else if s.job.is_some_and(|j| j.kind == Kind::Export) {
                    "Saving…"
                } else if s.job.is_some_and(|j| j.kind == Kind::Import) {
                    "Opening SVG…"
                } else if s.job.is_some_and(|j| j.kind == Kind::Copy) {
                    "Copying…"
                } else {
                    "Updating SVG…"
                },
                t,
            );
            if button(ui, "Cancel", false, !s.cancelling, t, f) {
                if let Some(i) = s.cancel() {
                    a.push(i);
                }
            }
        });
    }
    if let Some(error) = &s.error {
        ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(&error.message)
                        .color(t.error)
                        .font(t.body.clone()),
                )
                .wrap(),
            );
            if let Some(line) = error.line {
                prose(
                    ui,
                    &format!(
                        "Line {line}{}",
                        error
                            .column
                            .map(|c| format!(", column {c}"))
                            .unwrap_or_default()
                    ),
                    t,
                );
            }
        });
    }
    if let Some(notice) = &s.notice {
        prose(ui, notice, t);
    }
}
fn top(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, a: &mut Vec<Intent>) {
    ui.horizontal_wrapped(|ui| {
        let idle = s.job.is_none() && !f.external_busy;
        if button(ui, "Open", false, idle, t, f) {
            a.push(Intent::Open {
                confirm_replacement: s.dirty,
            });
        }
        if button(ui, "Paste SVG", false, idle, t, f) {
            a.push(Intent::Paste {
                confirm_replacement: s.dirty,
            });
        }
        if button(
            ui,
            "Update result",
            true,
            idle && !s.source.trim().is_empty(),
            t,
            f,
        ) {
            if let Some(i) = s.request() {
                a.push(i);
            }
        }
        if button(ui, "Clear", false, idle && !s.source.is_empty(), t, f) {
            s.confirm_clear = true;
        }
    });
    if s.source.is_empty() {
        prose(
            ui,
            "Open a local SVG or paste its source. Editing never changes the original file.",
            t,
        );
    }
    status(ui, s, t, f, a);
}
fn editor(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> egui::Rect {
    ui.horizontal_wrapped(|ui| {
        heading(ui, "Original SVG", t);
        if button(
            ui,
            "Close SVG",
            false,
            !s.source.is_empty() && s.job.is_none() && !f.external_busy,
            t,
            f,
        ) {
            s.confirm_clear = true;
        }
    });
    prose(
        ui,
        &format!("{} bytes · editable source", s.source.len()),
        t,
    );
    let edge = if f.narrow { 180.0 } else { 300.0 };
    let source_id = ui.make_persistent_id("svg-original-source");
    let reveal = ui.input(|input| {
        input.has_accesskit_action_request(source_id, egui::accesskit::Action::ScrollIntoView)
    });
    let mut rejected = false;
    let mut buffer = Limited(&mut s.source, &mut rejected);
    let inner = egui::ScrollArea::vertical()
        .id_salt("svg-input-scroll")
        .min_scrolled_height(edge)
        .max_height(edge)
        .show(ui, |ui| {
            egui::Frame::new()
                .stroke(egui::Stroke::new(1.0, t.outline))
                .inner_margin(8.0)
                .corner_radius(8)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut buffer)
                            .id(source_id)
                            .font(t.mono.clone())
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .desired_rows(10)
                            .hint_text("<svg xmlns=\"http://www.w3.org/2000/svg\" …>"),
                    )
                })
                .inner
        });
    register_clipboard_editor(ui.ctx(), inner.inner.id);
    inner.inner.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::accesskit::Role::MultilineTextInput,
            true,
            "Original SVG source",
        )
    });
    if inner.inner.changed() {
        s.changed();
    }
    if rejected {
        s.notice = Some("That edit exceeds the 1 MiB SVG source limit.".into());
    }
    if reveal {
        ui.scroll_to_rect(inner.inner_rect, Some(Align::Center));
    }
    #[cfg(test)]
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::unique("svg-source-viewport"), inner.inner_rect));
    inner.inner_rect
}
fn optimization(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    egui::CollapsingHeader::new("Optimization settings").default_open(!f.narrow&&s.route==Route::Optimizer).show(ui,|ui|{
        let mut changed=false;
        ui.scope(|ui|{
            ui.spacing_mut().interact_size.y=if f.narrow{44.0}else{36.0};
            ui.visuals_mut().widgets.inactive.bg_stroke=egui::Stroke::new(1.0,t.outline); ui.visuals_mut().widgets.hovered.bg_stroke=egui::Stroke::new(1.0,t.outline);
            changed|=ui.checkbox(&mut s.options.remove_comments,"Remove comments").changed();
            changed|=ui.checkbox(&mut s.options.remove_metadata,"Remove metadata").changed();
            changed|=ui.checkbox(&mut s.options.remove_title_desc,"Remove title and description").changed();
            changed|=ui.checkbox(&mut s.options.remove_editor_data,"Remove editor data").changed();
            changed|=ui.checkbox(&mut s.options.remove_empty_groups,"Remove empty groups").changed();
            changed|=ui.checkbox(&mut s.options.collapse_whitespace,"Compact structural whitespace").changed();
            changed|=ui.checkbox(&mut s.options.remove_dimensions,"Remove root width and height").changed();
        });
        prose(ui,"Meaningful text spacing and local references are preserved. Title and description can supply accessible names.",t);
        ui.label("Numeric precision");
        ui.horizontal_wrapped(|ui|{for (label,p) in [("Off",Precision::Off),("1",Precision::One),("2",Precision::Two),("3",Precision::Three),("5",Precision::Five)]{if choice(ui,label,s.options.precision==p,t,f){changed|=s.options.precision!=p;s.options.precision=p;}}});
        if changed{s.changed();}
    });
}
fn png_settings(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    egui::CollapsingHeader::new("PNG size").default_open(s.route == Route::Png).show(ui, |ui| {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for scale in [1, 2, 3, 4, 8] {
                if choice(ui, &format!("{scale}×"), !s.custom_width_enabled && s.options.scale == scale, t, f) {
                    changed |= s.custom_width_enabled || s.options.scale != scale;
                    s.custom_width_enabled = false;
                    s.options.scale = scale;
                }
            }
        });
        let mut reveal_width = false;
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = if f.narrow {44.0} else {36.0};
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
            let toggle = ui.checkbox(&mut s.custom_width_enabled, "Custom width");
            changed |= toggle.changed();
            reveal_width = toggle.changed() && s.custom_width_enabled;
        });
        if s.custom_width_enabled {
            ui.label("Width (px)");
            let width_id = ui.make_persistent_id("svg-custom-width");
            let requested = ui.input(|input| input.has_accesskit_action_request(width_id, egui::accesskit::Action::ScrollIntoView));
            let response = ui.add(egui::TextEdit::singleline(&mut s.custom_width)
                .id(width_id).desired_width(ui.available_width())
                .min_size(vec2(0.0, if f.narrow {44.0} else {36.0}))
                .hint_text("1–16384").char_limit(8));
            register_clipboard_editor(ui.ctx(), response.id);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::TextInput, true, "PNG width (px)"));
            changed |= response.changed();
            if reveal_width {response.request_focus();}
            if reveal_width || requested {ui.scroll_to_rect(response.rect, Some(Align::Center));}
            #[cfg(test)] ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("svg-width-viewport"), response.rect));
        }
        prose(ui, "Aspect ratio stays fixed. Maximum edge 16,384 px; maximum image area 16 million pixels.", t);
        if changed {s.changed();}
    });
}
fn result_preview(ui: &mut Ui, s: &State, t: &Theme, f: &Frame) {
    let height = if f.narrow { 160.0 } else { 280.0 };
    let width = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let has_image = s.result.is_some();
    let dark_surface = t.surface.r() < 128;
    let fill = if !has_image {
        t.surface
    } else {
        match s.background {
            PreviewBackground::Light => Color32::from_gray(250),
            PreviewBackground::Dark => Color32::from_gray(22),
            PreviewBackground::Transparent => {
                Color32::from_gray(if dark_surface { 35 } else { 250 })
            }
        }
    };
    let checker = has_image && s.background == PreviewBackground::Transparent;
    ui.painter().rect_filled(rect, 8, fill);
    #[cfg(test)]
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            egui::Id::unique("svg-preview-paint"),
            (rect, fill, t.ink, checker),
        )
    });
    if checker {
        let cell = 12.0;
        for y in 0..(height / cell).ceil() as i32 {
            for x in 0..(width / cell).ceil() as i32 {
                if (x + y) % 2 == 0 {
                    let tile = egui::Rect::from_min_size(
                        rect.min + vec2(x as f32 * cell, y as f32 * cell),
                        vec2(cell, cell),
                    )
                    .intersect(rect);
                    ui.painter().rect_filled(
                        tile,
                        0,
                        Color32::from_gray(if dark_surface { 45 } else { 235 }),
                    );
                }
            }
        }
    }
    if let Some(r) = &s.result {
        let size = vec2(r.data.width as f32, r.data.height as f32);
        let scale = (width / size.x).min(height / size.y);
        let fit = egui::Rect::from_center_size(rect.center(), size * scale);
        ui.painter().image(
            r.texture.id(),
            fit,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if s.cancelling {
                "Cancelling preview…"
            } else if s.job.is_some() {
                "Preparing preview…"
            } else {
                "Your SVG preview appears here"
            },
            t.body.clone(),
            t.ink,
        );
    }
    ui.painter().rect_stroke(
        rect,
        8,
        egui::Stroke::new(1.0, t.outline),
        egui::StrokeKind::Inside,
    );
}
fn readonly(ui: &mut Ui, text: &str, t: &Theme, f: &Frame) {
    let mut shown = bounded_text(text);
    let height = if f.narrow { 160.0 } else { 280.0 };
    egui::ScrollArea::vertical()
        .id_salt("svg-result-source-scroll")
        .min_scrolled_height(height)
        .max_height(height)
        .show(ui, |ui| {
            egui::Frame::new()
                .stroke(egui::Stroke::new(1.0, t.outline))
                .inner_margin(8.0)
                .corner_radius(8)
                .show(ui, |ui| {
                    let response = ui.add(
                        egui::TextEdit::multiline(&mut shown)
                            .font(t.mono.clone())
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .desired_rows(10),
                    );
                    register_clipboard_editor(ui.ctx(), response.id);
                });
        });
    if text.len() > CODE_PREVIEW_BYTES {
        prose(
            ui,
            "Showing the first 16 KiB. Copy SVG and Save SVG use the complete result.",
            t,
        );
    }
}
fn inspection(ui: &mut Ui, s: &State, t: &Theme) {
    egui::CollapsingHeader::new("Inspection")
        .default_open(s.route == Route::Inspector)
        .show(ui, |ui| {
            let Some(r) = &s.result else {
                prose(ui, "Update the result to inspect this SVG.", t);
                return;
            };
            let i = &r.data.inspection;
            for (label, value) in [
                ("Source bytes", i.source_bytes),
                ("Result bytes", i.optimized_bytes),
                ("Original elements", i.original_elements),
                ("Result elements", i.optimized_elements),
                ("Path operations", i.path_operations),
                ("Embedded image bytes", i.embedded_image_bytes),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(label);
                    ui.label(RichText::new(value.to_string()).strong());
                });
            }

            egui::ScrollArea::vertical()
                .id_salt("svg-element-counts")
                .max_height(140.0)
                .show_rows(ui, 24.0, i.element_counts.len(), |ui, range| {
                    for (name, count) in i.element_counts.iter().skip(range.start).take(range.len())
                    {
                        ui.horizontal(|ui| {
                            ui.label(name);
                            ui.label(count.to_string());
                        });
                    }
                });
        });
    if let Some(r) = &s.result {
        egui::CollapsingHeader::new(format!("Processing notes ({})", r.data.diagnostics.len()))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("svg-diagnostics")
                    .max_height(180.0)
                    .show(ui, |ui| {
                        for note in r.data.diagnostics.iter().take(200) {
                            prose(ui, note, t);
                        }
                        if r.data.diagnostics.len() > 200 {
                            prose(ui, "Showing the first 200 processing notes.", t);
                        }
                    });
            });
    }
}
fn result(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame, a: &mut Vec<Intent>) {
    ui.horizontal_wrapped(|ui| {
        if choice(ui, "Preview", s.view == View::Preview, t, f) {
            s.view = View::Preview;
        }
        if choice(ui, "Code", s.view == View::Code, t, f) {
            s.view = View::Code;
        }
    });
    if s.result.is_some() && !s.current() {
        prose(
            ui,
            "Previous result — update after changing the source or options.",
            t,
        );
    }
    if let Some(r) = &s.result {
        prose(
            ui,
            &format!(
                "{} → {} bytes · PNG {} × {} px",
                r.data.inspection.source_bytes,
                r.data.inspection.optimized_bytes,
                r.data.dimensions.png_width,
                r.data.dimensions.png_height
            ),
            t,
        );
    }
    match s.view {
        View::Preview => result_preview(ui, s, t, f),
        View::Code => {
            if let Some(r) = &s.result {
                readonly(ui, &r.data.svg, t, f)
            } else {
                readonly(ui, "", t, f)
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        let enabled = s.export_enabled() && !f.external_busy;
        if button(ui, "Copy SVG", false, enabled, t, f) {
            if let Some(i) = s.copy() {
                a.push(i);
            }
        }
        if button(ui, "Save SVG", s.route == Route::Optimizer, enabled, t, f) {
            if let Some(i) = s.save(Format::Svg) {
                a.push(i);
            }
        }
        if button(ui, "Save PNG", s.route != Route::Optimizer, enabled, t, f) {
            if let Some(i) = s.save(Format::Png) {
                a.push(i);
            }
        }
    });
    if s.view == View::Preview {
        ui.horizontal_wrapped(|ui| {
            for (label, bg) in [
                ("Transparent", PreviewBackground::Transparent),
                ("Light", PreviewBackground::Light),
                ("Dark", PreviewBackground::Dark),
            ] {
                if choice(ui, label, s.background == bg, t, f) {
                    s.background = bg;
                }
            }
        });
        prose(
            ui,
            "Canvas background only; exported PNG keeps transparency.",
            t,
        );
    }
    inspection(ui, s, t);
}
pub fn show(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    let mut actions = Vec::new();
    if s.confirm_clear {
        heading(ui, "Clear this SVG?", t);
        prose(
            ui,
            "The source, result and processing notes will be removed from this workspace. The original file stays unchanged.",
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Keep SVG", false, true, t, f) {
                s.confirm_clear = false;
            }
            if button(ui, "Clear SVG", true, s.job.is_none(), t, f) {
                s.clear();
            }
        });
    }
    let frozen = s.confirm_clear;
    ui.add_enabled_ui(!frozen, |ui| {
        top(ui, s, t, f, &mut actions);
        if ui.available_width() >= 740.0 {
            ui.columns(2, |columns| {
                columns[0].with_layout(egui::Layout::top_down(Align::Min), |ui| {
                    editor(ui, s, t, f);
                    optimization(ui, s, t, f);
                    png_settings(ui, s, t, f);
                });
                columns[1].with_layout(egui::Layout::top_down(Align::Min), |ui| {
                    result(ui, s, t, f, &mut actions);
                });
            });
        } else {
            result(ui, s, t, f, &mut actions);
            let reveal_id = ui.make_persistent_id("svg-disclosure-reveal");
            let response = egui::CollapsingHeader::new("Original SVG source")
                .default_open(s.source.is_empty() || s.route == Route::Optimizer)
                .show(ui, |ui| editor(ui, s, t, f));
            if response.header_response.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(reveal_id, true));
            }
            let reveal = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(reveal_id).unwrap_or(false));
            if reveal && response.fully_open() {
                if let Some(rect) = response.body_returned {
                    ui.scroll_to_rect(rect, Some(Align::Center));
                }
                ui.ctx().data_mut(|d| d.remove::<bool>(reveal_id));
            } else if reveal && response.fully_closed() && !response.header_response.clicked() {
                ui.ctx().data_mut(|d| d.remove::<bool>(reveal_id));
            }
            optimization(ui, s, t, f);
            png_settings(ui, s, t, f);
        }
    });
    actions
}
