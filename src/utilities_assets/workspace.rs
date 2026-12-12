//! Original native asset workbench. Rendering, color grammar and publication are host capabilities.
use super::model::*;
use egui::{Align, Color32, FontId, RichText, Ui, vec2};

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
    pub multiline_approved: bool,
    pub resolve_color: fn(Route, &str) -> Option<[u8; 4]>,
}
struct Limited<'a> {
    text: &'a mut String,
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
        self.text
    }
    fn insert_text(&mut self, value: &str, index: egui::text::CharIndex) -> usize {
        if self.text.len().saturating_add(value.len()) > self.limit {
            0
        } else {
            egui::TextBuffer::insert_text(self.text, value, index)
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.text, range)
    }
}
fn prose(ui: &mut Ui, text: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.body.clone()).color(t.muted)).wrap());
    });
}
fn heading(ui: &mut Ui, text: &str, t: &Theme) {
    ui.add(egui::Label::new(RichText::new(text).font(t.heading.clone()).color(t.ink)).wrap());
}
fn action(ui: &mut Ui, label: &str, primary: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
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
fn choice(ui: &mut Ui, label: &str, selected: bool, t: &Theme, f: &Frame) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(t.ink))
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
fn text_field(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    value: &mut String,
    limit: usize,
    t: &Theme,
    f: &Frame,
) -> bool {
    let l = ui.label(RichText::new(label).color(t.ink));
    let mut buffer = Limited { text: value, limit };
    let r = ui
        .add_sized(
            [ui.available_width(), if f.narrow { 44.0 } else { 36.0 }],
            egui::TextEdit::singleline(&mut buffer)
                .id_salt(id)
                .font(t.body.clone())
                .margin(vec2(9.0, 8.0)),
        )
        .labelled_by(l.id);
    ui.painter().rect_stroke(
        r.rect,
        5,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    r.changed()
}
fn scalar<T: egui::emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    suffix: &str,
    t: &Theme,
) -> bool {
    let label = ui.label(RichText::new(label).color(t.ink));
    ui.add(
        egui::Slider::new(value, range)
            .suffix(suffix)
            .clamping(egui::SliderClamping::Always),
    )
    .labelled_by(label.id)
    .changed()
}
fn checker(ui: &Ui, rect: egui::Rect) {
    let cell = 10.0;
    let rows = (rect.height() / cell).ceil() as usize;
    let cols = (rect.width() / cell).ceil() as usize;
    for y in 0..rows.min(150) {
        for x in 0..cols.min(150) {
            let piece = egui::Rect::from_min_size(
                rect.min + vec2(x as f32 * cell, y as f32 * cell),
                vec2(cell, cell),
            )
            .intersect(rect);
            ui.painter().rect_filled(
                piece,
                0,
                Color32::from_gray(if (x + y) % 2 == 0 { 220 } else { 240 }),
            );
        }
    }
}
fn color_field(
    ui: &mut Ui,
    route: Route,
    label: &str,
    value: &mut String,
    t: &Theme,
    f: &Frame,
) -> bool {
    let l = ui.label(RichText::new(label).color(t.ink));
    let rgba = (f.resolve_color)(route, value);
    let mut changed = false;
    ui.horizontal(|ui| {
        let side = if f.narrow { 44.0 } else { 36.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(side, side), egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ColorWell, ui.is_enabled(), label)
        });
        let response = response
            .labelled_by(l.id)
            .on_hover_text(format!("Choose {}", label.to_lowercase()));
        checker(ui, rect.shrink(3.0));
        if let Some([r, g, b, a]) = rgba {
            ui.painter().rect_filled(
                rect.shrink(3.0),
                3,
                Color32::from_rgba_unmultiplied(r, g, b, a),
            );
        } else {
            ui.painter().line_segment(
                [
                    rect.left_bottom() + vec2(5.0, -5.0),
                    rect.right_top() + vec2(-5.0, 5.0),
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
            .id(ui.make_persistent_id((label, "asset-color-popup")))
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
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
                let mut color = Color32::from_rgba_unmultiplied(r, g, b, a);
                if egui::color_picker::color_picker_color32(
                    ui,
                    &mut color,
                    egui::color_picker::Alpha::OnlyBlend,
                ) {
                    let [r, g, b, a] = color.to_srgba_unmultiplied();
                    *value = if a == 255 {
                        format!("#{r:02X}{g:02X}{b:02X}")
                    } else {
                        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
                    };
                    changed = true;
                }
            });
        let mut buffer = Limited {
            text: value,
            limit: 128,
        };
        let r = ui
            .add_sized(
                [ui.available_width(), side],
                egui::TextEdit::singleline(&mut buffer)
                    .id_salt((label, "value"))
                    .font(t.body.clone())
                    .margin(vec2(8.0, 8.0)),
            )
            .labelled_by(l.id);
        ui.painter().rect_stroke(
            r.rect,
            5,
            egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
            egui::StrokeKind::Inside,
        );
        changed |= r.changed();
    });
    if rgba.is_none() {
        ui.add(
            egui::Label::new(
                RichText::new("Enter a supported color; the previous preview is kept.")
                    .color(t.error),
            )
            .wrap(),
        );
    }
    changed
}
// ComboBox::height controls the popup. The closed control and menu rows use
// interact_size, scoped here so unrelated compact sliders retain their sizing.
fn select_control<R>(ui: &mut Ui, f: &Frame, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = if f.narrow { 44.0 } else { 36.0 };
        add(ui)
    })
    .inner
}
fn sizes(
    ui: &mut Ui,
    width: &mut String,
    height: &mut String,
    presets: &[(&str, u32, u32)],
    t: &Theme,
    f: &Frame,
) -> bool {
    let selected = presets
        .iter()
        .find(|(_, w, h)| width == &w.to_string() && height == &h.to_string())
        .map(|(name, _, _)| *name)
        .unwrap_or("Custom");
    let label = ui.label(RichText::new("Size preset").color(t.ink));
    let mut changed = false;
    let combo = select_control(ui, f, |ui| {
        egui::ComboBox::from_id_salt("asset-size-preset")
            .selected_text(selected)
            .width(ui.available_width().min(280.0))
            .show_ui(ui, |ui| {
                for &(name, w, h) in presets {
                    if ui
                        .selectable_label(selected == name, format!("{name} · {w} × {h}"))
                        .clicked()
                    {
                        *width = w.to_string();
                        *height = h.to_string();
                        changed = true;
                    }
                }
                ui.label("Custom values remain editable below.");
            })
    });
    combo.response.labelled_by(label.id);
    ui.columns(2, |columns| {
        changed |= text_field(&mut columns[0], "asset-width", "Width (px)", width, 8, t, f);
        changed |= text_field(
            &mut columns[1],
            "asset-height",
            "Height (px)",
            height,
            8,
            t,
            f,
        );
    });
    changed
}
fn primary_settings(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> bool {
    let mut changed = false;
    match &mut s.draft {
        Draft::CssGrain(_) => prose(ui, "Create a reusable grain background and its CSS.", t),
        Draft::Background(d) => {
            let label = ui.label(RichText::new("Style").color(t.ink));
            let combo = select_control(ui, f, |ui| {
                egui::ComboBox::from_id_salt("asset-style")
                    .selected_text(d.style.label())
                    .width(ui.available_width().min(300.0))
                    .height(310.0)
                    .show_ui(ui, |ui| {
                        for (i, style) in STYLES.iter().enumerate() {
                            if i == 0 {
                                ui.label("Flat & gradients");
                            } else if i == 4 {
                                ui.separator();
                                ui.label("Texture");
                            } else if i == 5 {
                                ui.separator();
                                ui.label("Patterns");
                            }
                            changed |= ui
                                .selectable_value(&mut d.style, *style, style.label())
                                .changed();
                        }
                    })
            });
            combo.response.labelled_by(label.id);
            changed |= sizes(ui, &mut d.width, &mut d.height, &BACKGROUND_SIZES, t, f);
        }
        Draft::Placeholder(d) => {
            changed |= sizes(ui, &mut d.width, &mut d.height, &PLACEHOLDER_SIZES, t, f);
        }
    }
    changed
}
fn appearance(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) -> bool {
    let instance = s.instance();
    let revision = s.revision();
    let mut changed = false;
    match &mut s.draft {
        Draft::CssGrain(d) => {
            heading(ui, "Color", t);
            changed |= color_field(ui, Route::CssGrain, "Base color", &mut d.color, t, f);
            ui.add_space(8.0);
            heading(ui, "Texture", t);
            changed |= scalar(ui, "Grain frequency", &mut d.grain, 20..=200, "", t);
            prose(ui, "Higher values create finer grain.", t);
            changed |= scalar(ui, "Detail", &mut d.detail, 1..=6, "", t);
            changed |= scalar(ui, "Strength", &mut d.strength, 5..=100, "%", t);
        }
        Draft::Background(d) => {
            if d.style.scale() || d.style.weight() || d.style.angle() {
                heading(ui, "Pattern", t);
            }
            if d.style.scale() {
                changed |= scalar(ui, "Scale", &mut d.scale, 8..=200, " px", t);
            }
            if d.style.weight() {
                ui.add_enabled_ui(d.style.weight_active(), |ui| {
                    changed |= scalar(ui, "Weight", &mut d.weight, 5..=100, "%", t);
                });
                if !d.style.weight_active() {
                    prose(
                        ui,
                        "Weight is retained for other styles; this style does not use it.",
                        t,
                    );
                }
            }
            if d.style.angle() {
                changed |= scalar(ui, "Angle", &mut d.angle, 0..=360, "°", t);
            }
            if d.style.shuffle()
                && action(
                    ui,
                    "Shuffle",
                    false,
                    !f.external_busy && s.job.is_none(),
                    t,
                    f,
                )
            {
                a.push(Intent::Shuffle { instance, revision });
            }
            ui.add_space(8.0);
            heading(ui, "Palette", t);
            ui.horizontal_wrapped(|ui| {
                for (index, palette) in PALETTES.iter().enumerate() {
                    let label = format!("Palette {}", index + 1);
                    let r = ui.add(
                        egui::Button::new(&label)
                            .min_size(vec2(112.0, 52.0))
                            .fill(t.surface)
                            .stroke(egui::Stroke::new(1.0, t.outline)),
                    );
                    let width = (r.rect.width() - 16.0) / 4.0;
                    for (i, color) in palette.iter().enumerate() {
                        if let Some([red, g, b, alpha]) =
                            (f.resolve_color)(Route::Background, color)
                        {
                            let p = r.rect.left_bottom() + vec2(8.0 + i as f32 * width, -10.0);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(p, vec2(width - 2.0, 6.0)),
                                1,
                                Color32::from_rgba_unmultiplied(red, g, b, alpha),
                            );
                        }
                    }
                    if r.clicked() {
                        d.colors = palette.iter().map(|s| (*s).into()).collect();
                        changed = true;
                    }
                }
            });
            let used = d.style.colors_used(d.colors.len());
            let removable = d.colors.len() > 2;
            let mut remove = None;
            for (index, color) in d.colors.iter_mut().enumerate() {
                let label = if index == 0 {
                    "Background".into()
                } else {
                    format!("Color {}", index + 1)
                };
                ui.push_id(index, |ui| {
                    changed |= color_field(ui, Route::Background, &label, color, t, f);
                    ui.horizontal_wrapped(|ui| {
                        if index >= used {
                            prose(ui, "Retained for other styles", t);
                        }
                        if action(
                            ui,
                            &format!("Remove {}", label.to_lowercase()),
                            false,
                            removable,
                            t,
                            f,
                        ) {
                            remove = Some(index);
                        }
                    });
                });
            }
            if let Some(i) = remove {
                d.colors.remove(i);
                changed = true;
            }
            if action(ui, "Add color", false, d.colors.len() < 6, t, f) {
                d.colors.push("#FFFFFF".into());
                changed = true;
            }
            prose(
                ui,
                "Keep 2–6 ordered colors. Palette presets replace colors only.",
                t,
            );
        }
        Draft::Placeholder(d) => {
            heading(ui, "Content", t);
            if f.multiline_approved {
                let l = ui.label(RichText::new("Text").color(t.ink));
                let id = ui.make_persistent_id("placeholder-text");
                let reveal = ui.input(|i| {
                    i.has_accesskit_action_request(id, egui::accesskit::Action::ScrollIntoView)
                });
                let mut buffer = Limited {
                    text: &mut d.text,
                    limit: MAX_TEXT_BYTES,
                };
                let scroll = egui::ScrollArea::vertical()
                    .id_salt("placeholder-text-scroll")
                    .max_height(140.0)
                    .min_scrolled_height(96.0)
                    .show(ui, |ui| {
                        let r = ui
                            .add(
                                egui::TextEdit::multiline(&mut buffer)
                                    .id(id)
                                    .desired_rows(4)
                                    .desired_width(f32::INFINITY)
                                    .font(t.body.clone()),
                            )
                            .labelled_by(l.id);
                        changed |= r.changed();
                        ui.painter().rect_stroke(
                            r.rect,
                            5,
                            egui::Stroke::new(
                                1.0,
                                if r.has_focus() { t.accent } else { t.outline },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        r.rect
                    });
                if reveal {
                    ui.scroll_to_rect(
                        scroll.inner.intersect(scroll.inner_rect),
                        Some(Align::Center),
                    );
                }
            } else {
                changed |= text_field(
                    ui,
                    "placeholder-text",
                    "Text",
                    &mut d.text,
                    MAX_TEXT_BYTES,
                    t,
                    f,
                );
            }
            prose(ui, "Leave empty to use dimensions. Spaces are kept.", t);
            ui.add_space(8.0);
            heading(ui, "Appearance", t);
            changed |= color_field(
                ui,
                Route::Placeholder,
                "Background",
                &mut d.background,
                t,
                f,
            );
            changed |= color_field(
                ui,
                Route::Placeholder,
                "Text color",
                &mut d.foreground,
                t,
                f,
            );
            ui.label(RichText::new("Pattern").color(t.ink));
            ui.horizontal_wrapped(|ui| {
                for pattern in [Pattern::None, Pattern::Cross, Pattern::Grid] {
                    if choice(ui, pattern.label(), d.pattern == pattern, t, f) {
                        d.pattern = pattern;
                        changed = true;
                    }
                }
            });
        }
    }
    changed
}
fn output_height(ui: &Ui, s: &State, t: &Theme, f: &Frame) -> f32 {
    let labels: &[&str] = match &s.draft {
        Draft::CssGrain(_) => &["Copy CSS", "Reset settings"],
        Draft::Background(d) if d.style.css() => &["Save PNG", "Save JPG", "Copy CSS"],
        Draft::Background(_) => &["Save PNG", "Save JPG"],
        Draft::Placeholder(_) => &["Save image", "Copy SVG", "Copy SVG data URI"],
    };
    let height = if f.narrow { 44.0 } else { 36.0 };
    let spacing = ui.spacing();
    let mut rows = 1;
    let mut used = 0.0;
    for label in labels {
        let width = ui
            .fonts_mut(|fonts| fonts.layout_no_wrap((*label).to_owned(), t.body.clone(), t.ink))
            .size()
            .x
            + spacing.button_padding.x * 2.0;
        if used > 0.0 && used + spacing.item_spacing.x + width > ui.available_width() {
            rows += 1;
            used = width;
        } else {
            used += if used > 0.0 {
                spacing.item_spacing.x
            } else {
                0.0
            } + width;
        }
    }
    let format = if matches!(s.draft, Draft::Placeholder(_)) {
        ui.text_style_height(&egui::TextStyle::Body) + height + spacing.item_spacing.y * 2.0
    } else {
        0.0
    };
    format + rows as f32 * height + rows as f32 * spacing.item_spacing.y
}
fn preview(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    heading(ui, "Preview", t);
    if let Some(error) = &s.error {
        ui.add(egui::Label::new(RichText::new(error).color(t.error)).wrap());
    }
    if let Some(error) = &s.export_error {
        ui.add(egui::Label::new(RichText::new(error).color(t.error)).wrap());
    }
    if let Some(notice) = &s.notice {
        prose(ui, notice, t);
    }
    if !s.current()
        && s.job.is_none()
        && !s.needs_preview
        && action(ui, "Update preview", true, !f.external_busy, t, f)
    {
        s.needs_preview = true;
    }
    if s.draft.route() == Route::Background {
        ui.horizontal_wrapped(|ui| {
            if choice(ui, "PNG preview", !s.background_jpg_preview, t, f) {
                s.set_background_jpg_preview(false);
            }
            if choice(ui, "JPG matte preview", s.background_jpg_preview, t, f) {
                s.set_background_jpg_preview(true);
            }
        });
    }
    if let Some(result) = &s.result {
        if !s.current() {
            prose(
                ui,
                if s.job.is_some() {
                    "Previous preview — updating"
                } else {
                    "Previous preview — settings changed"
                },
                t,
            );
        }
        prose(
            ui,
            &format!(
                "{} × {} px · fitted preview",
                result.asset.width, result.asset.height
            ),
            t,
        );
        // Reserve the complete wrapped action strip before sizing the canvas.
        // Relative layout offset stays stable while the outer viewport scrolls.
        let consumed = (ui.cursor().top() - ui.min_rect().top()).max(0.0);
        let remaining = ui.clip_rect().height() - consumed - output_height(ui, s, t, f) - 16.0;
        let available = vec2(
            ui.available_width(),
            remaining.clamp(64.0, if f.narrow { 220.0 } else { 470.0 }),
        );
        let (stage, _) = ui.allocate_exact_size(available, egui::Sense::hover());
        ui.painter().rect_filled(stage, 8, t.surface);
        let ratio = result.asset.width as f32 / result.asset.height.max(1) as f32;
        let width = stage.width().min(stage.height() * ratio);
        let height = width / ratio;
        let rect = egui::Rect::from_center_size(stage.center(), vec2(width, height));
        let texture = if s.draft.route() == Route::Background && s.background_jpg_preview {
            result.jpeg_texture.as_ref().unwrap_or(&result.texture)
        } else {
            &result.texture
        };
        checker(ui, rect);
        ui.painter().image(
            texture.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        ui.painter().rect_stroke(
            rect,
            0,
            egui::Stroke::new(1.0, t.outline),
            egui::StrokeKind::Inside,
        );
    } else {
        let height = if f.narrow { 140.0 } else { 260.0 };
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::hover());
        ui.painter().rect_filled(rect, 8, t.surface);
        ui.painter().rect_stroke(
            rect,
            8,
            egui::Stroke::new(1.0, t.outline),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if s.job.is_some() {
                "Preparing preview…"
            } else {
                "Preview will appear here"
            },
            t.body.clone(),
            t.muted,
        );
    }
}
fn result_notes(ui: &mut Ui, s: &State, t: &Theme) {
    if let Some(result) = &s.result {
        for note in &result.asset.notes {
            prose(ui, note, t);
        }
        if let Some(bytes) = result.asset.encoded_bytes {
            prose(ui, &format!("Encoded output: {bytes} bytes"), t);
        }
        if let Some(matte) = &result.asset.jpeg_matte {
            prose(ui, matte, t);
        }
    }
}
fn source(ui: &mut Ui, s: &State, t: &Theme) {
    let Some(result) = &s.result else {
        return;
    };
    let (label, text) = match s.draft.route() {
        Route::Placeholder => ("SVG source", result.asset.svg.as_deref()),
        _ => ("CSS source", result.asset.css.as_deref()),
    };
    let Some(text) = text else {
        return;
    };
    let reveal_id = ui.make_persistent_id(("asset-source-reveal", label));
    let response = egui::CollapsingHeader::new(label).show(ui, |ui| {
        let mut end = text.len().min(SOURCE_PREVIEW_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let mut shown = &text[..end];
        let source_scroll = egui::ScrollArea::vertical()
            .id_salt("asset-source-scroll")
            .min_scrolled_height(140.0)
            .max_height(180.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut shown)
                        .font(t.mono.clone())
                        .desired_width(f32::INFINITY)
                        .desired_rows(5),
                );
            });
        #[cfg(test)]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::new("asset-source-viewport"),
                source_scroll.inner_rect,
            )
        });
        #[cfg(not(test))]
        let _ = source_scroll;
        if end < text.len() {
            prose(
                ui,
                "Showing the first 16 KiB. Copy uses the complete source.",
                t,
            );
        }
    });
    if response.header_response.clicked() {
        ui.ctx().data_mut(|data| data.insert_temp(reveal_id, true));
    }
    let reveal = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(reveal_id).unwrap_or(false));
    if reveal && response.fully_open() {
        if let Some(body) = &response.body_response {
            ui.scroll_to_rect(body.rect, Some(Align::Center));
        }
        ui.ctx().data_mut(|data| data.remove::<bool>(reveal_id));
    } else if reveal && response.fully_closed() && !response.header_response.clicked() {
        ui.ctx().data_mut(|data| data.remove::<bool>(reveal_id));
    }
    #[cfg(test)]
    if let Some(body) = &response.body_response {
        ui.ctx()
            .data_mut(|data| data.insert_temp(egui::Id::new("asset-source-body"), body.rect));
    }
}
fn outputs(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) {
    let enabled = s.current() && s.job.is_none() && !f.external_busy;
    match &s.draft {
        Draft::CssGrain(_) => {
            ui.horizontal_wrapped(|ui| {
                if action(ui, "Copy CSS", true, enabled, t, f) {
                    if let Some(i) = s.copy(CopyKind::Css) {
                        a.push(i);
                    }
                }
                if action(ui, "Reset settings", false, s.job.is_none(), t, f) {
                    s.confirm_reset = true;
                }
            });
        }
        Draft::Background(d) => {
            let css = d.style.css();
            ui.horizontal_wrapped(|ui| {
                if action(ui, "Save PNG", true, enabled, t, f) {
                    if let Some(i) = s.save(Format::Png) {
                        a.push(i);
                    }
                }
                if action(ui, "Save JPG", false, enabled, t, f) {
                    if let Some(i) = s.save(Format::Jpg) {
                        a.push(i);
                    }
                }
                if css && action(ui, "Copy CSS", false, enabled, t, f) {
                    if let Some(i) = s.copy(CopyKind::Css) {
                        a.push(i);
                    }
                }
            });
        }
        Draft::Placeholder(d) => {
            let mut selected = d.format;
            let l = ui.label(RichText::new("Save format").color(t.ink));
            let combo = select_control(ui, f, |ui| {
                egui::ComboBox::from_id_salt("placeholder-format")
                    .selected_text(selected.label())
                    .show_ui(ui, |ui| {
                        for format in [Format::Png, Format::Jpg, Format::Webp, Format::Svg] {
                            ui.selectable_value(&mut selected, format, format.label());
                        }
                    })
            });
            combo.response.labelled_by(l.id);
            if selected != d.format {
                if let Draft::Placeholder(d) = &mut s.draft {
                    d.format = selected;
                }
                s.changed();
            }
            ui.horizontal_wrapped(|ui| {
                if action(
                    ui,
                    "Save image",
                    true,
                    s.current() && s.job.is_none() && !f.external_busy,
                    t,
                    f,
                ) {
                    if let Some(i) = s.save(selected) {
                        a.push(i);
                    }
                }
                if action(
                    ui,
                    "Copy SVG",
                    false,
                    s.can_copy(CopyKind::Svg) && !f.external_busy,
                    t,
                    f,
                ) {
                    if let Some(i) = s.copy(CopyKind::Svg) {
                        a.push(i);
                    }
                }
                if action(
                    ui,
                    "Copy SVG data URI",
                    false,
                    s.can_copy(CopyKind::SvgDataUri) && !f.external_busy,
                    t,
                    f,
                ) {
                    if let Some(i) = s.copy(CopyKind::SvgDataUri) {
                        a.push(i);
                    }
                }
            });
        }
    }
}
/// The host supplies one outer scroller; no clock/random/file/clipboard/network calls occur here.
pub fn show(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    if s.confirm_reset {
        prose(
            ui,
            "Restore the four CSS grain defaults? Your previous preview remains until the new one is ready.",
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Keep settings", false, true, t, f) {
                s.confirm_reset = false;
            }
            if action(ui, "Restore defaults", true, s.job.is_none(), t, f) {
                s.reset();
            }
        });
        ui.separator();
    }
    ui.add_enabled_ui(!s.confirm_reset, |ui| show_workbench(ui, s, t, f))
        .inner
}
fn show_workbench(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    let mut actions = Vec::new();
    if s.job.is_some() {
        ui.horizontal_wrapped(|ui| {
            prose(
                ui,
                if s.cancelling {
                    "Cancelling…"
                } else if s.job.is_some_and(|j| j.kind == JobKind::Export) {
                    "Preparing output…"
                } else {
                    "Updating preview…"
                },
                t,
            );
            if action(ui, "Cancel", false, !s.cancelling, t, f) {
                if let Some(i) = s.cancel() {
                    actions.push(i);
                }
            }
        });
        if let Some(progress) = &s.progress {
            if progress.total > 0 && progress.completed <= progress.total {
                ui.add(
                    egui::ProgressBar::new(progress.completed as f32 / progress.total as f32)
                        .text(&progress.label),
                );
            }
        }
    }
    let split = !f.narrow && ui.available_width() >= 740.0;
    if split {
        let width = ui.available_width();
        let settings = (width * 0.38).clamp(270.0, 310.0);
        let height = ui.clip_rect().height().max(200.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(settings, height),
                egui::Layout::top_down(Align::Min),
                |ui| {
                    let mut changed = false;
                    egui::ScrollArea::vertical()
                        .id_salt("asset-settings")
                        .max_height(height)
                        .show(ui, |ui| {
                            changed |= primary_settings(ui, s, t, f);
                            ui.separator();
                            changed |= appearance(ui, s, &mut actions, t, f);
                        });
                    if changed {
                        s.changed();
                    }
                },
            );
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                preview(ui, s, t, f);
                outputs(ui, s, &mut actions, t, f);
                result_notes(ui, s, t);
                source(ui, s, t);
            });
        });
    } else {
        if primary_settings(ui, s, t, f) {
            s.changed();
        }
        ui.add_space(8.0);
        preview(ui, s, t, f);
        outputs(ui, s, &mut actions, t, f);
        ui.separator();
        if appearance(ui, s, &mut actions, t, f) {
            s.changed();
        }
        ui.separator();
        result_notes(ui, s, t);
        source(ui, s, t);
    }
    if s.needs_preview && s.job.is_none() && !f.external_busy && !s.confirm_reset {
        if let Some(i) = s.preview() {
            actions.push(i);
        }
    }
    actions
}
