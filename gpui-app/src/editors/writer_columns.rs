//! Original Columns draft/normalization from Writer ui-egui/dialogs_insert.rs (MIT OR Apache-2.0).
//! Retained GPUI controls preserve the original presets, geometry and section targets.
use serde::Serialize;
use serde_json::{Value, json};

/// Narrowest column, points (the engine refuses narrower ones).
const MIN_COL_PT: f32 = 18.0;

/// The Columns dialog's fields. Lengths are in the interface unit (inches, matching the original default).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnsForm {
    pub count: u32,
    pub equal: bool,
    /// Width and the spacing after it, per column (the last column's spacing is unused).
    pub cols: Vec<(f32, f32)>,
    /// Line between columns.
    pub separator: bool,
    /// `section`, `document` or `forward` (this point forward).
    pub apply: String,
    /// The section's text width, in the interface unit.
    pub text_width: f32,
    /// The document has more than one section (offer "This section").
    pub sections: bool,
}

impl ColumnsForm {
    fn k() -> f32 {
        72.0 // Original interface default: inches.
    }

    pub fn read(session: &wordcraft_engine::Session) -> ColumnsForm {
        let k = Self::k();
        let sp = wordcraft_engine::cmd::page::sect(session);
        let c = &sp.columns;
        let count = c.count.clamp(1, 12);
        let sections = session.doc.sections().len() > 1;
        let mut f = ColumnsForm {
            count,
            equal: true,
            cols: Vec::new(),
            separator: c.separator,
            apply: if sections { "section" } else { "document" }.into(),
            text_width: sp.text_width() / k,
            sections,
        };
        if c.widths.len() == count as usize && count > 1 {
            f.equal = false;
            f.cols = c.widths.iter().map(|(w, s)| (w / k, s / k)).collect();
        } else {
            f.cols = vec![(0.0, c.space.max(0.0) / k); count as usize];
            f.even_out();
        }
        f
    }

    fn min_w() -> f32 {
        MIN_COL_PT / Self::k()
    }

    /// Spacing the first column has (or the default 0.5").
    fn spacing(&self) -> f32 {
        self.cols.first().map(|c| c.1).unwrap_or(36.0 / Self::k())
    }

    /// Equal widths for `count` columns sharing the first column's spacing.
    fn even_out(&mut self) {
        let n = self.count.clamp(1, 12) as usize;
        let room = (self.text_width - Self::min_w() * n as f32).max(0.0);
        let sp = if n > 1 {
            self.spacing().clamp(0.0, room / (n - 1) as f32)
        } else {
            self.spacing()
        };
        let w = (self.text_width - sp * (n as f32 - 1.0)) / n as f32;
        self.cols = (0..n)
            .map(|i| (w, if i + 1 < n { sp } else { 0.0 }))
            .collect();
        if n == 1
            && let Some(c) = self.cols.first_mut()
        {
            c.1 = sp;
        }
    }

    pub fn set_count(&mut self, n: u32) {
        self.count = n.clamp(1, 12);
        self.even_out();
    }

    /// One, Two, Three, Left or Right.
    pub fn preset(&mut self, p: &str) {
        let k = Self::k();
        let sp = 36.0 / k;
        match p {
            "left" | "right" => {
                self.count = 2;
                self.equal = false;
                let narrow = (self.text_width - sp) / 3.0;
                let wide = (self.text_width - sp) * 2.0 / 3.0;
                self.cols = if p == "left" {
                    vec![(narrow, sp), (wide, 0.0)]
                } else {
                    vec![(wide, sp), (narrow, 0.0)]
                };
            }
            _ => {
                self.count = match p {
                    "two" => 2,
                    "three" => 3,
                    _ => 1,
                };
                self.equal = true;
                if let Some(c) = self.cols.first_mut() {
                    c.1 = sp;
                }
                self.even_out();
            }
        }
    }

    /// The preset the current settings match, if any.
    pub fn current_preset(&self) -> Option<&'static str> {
        let near = |a: f32, b: f32| (a - b).abs() < 0.02;
        if self.equal || self.count == 1 {
            return match self.count {
                1 => Some("one"),
                2 => Some("two"),
                3 => Some("three"),
                _ => None,
            };
        }
        let (a, b) = (self.cols.first()?.0, self.cols.get(1)?.0);
        if self.count == 2 && near(a * 2.0, b) {
            Some("left")
        } else if self.count == 2 && near(b * 2.0, a) {
            Some("right")
        } else {
            None
        }
    }

    /// After column `i`'s width or spacing changed: the next column (the one before, for the
    /// last) takes up the difference so the columns fill the text width.
    pub fn rebalance(&mut self, i: usize) {
        let n = self.cols.len();
        if self.equal {
            if let (Some(&(w, sp)), true) = (self.cols.get(i), n > 1) {
                // Equal columns: a changed width sets the spacing, a changed spacing the width.
                let sp = if i == 0 && (w - self.cols.get(1).map(|c| c.0).unwrap_or(w)).abs() > 1e-4
                {
                    (self.text_width - w * n as f32) / (n - 1) as f32
                } else {
                    sp
                };
                if let Some(c) = self.cols.first_mut() {
                    c.1 = sp.max(0.0);
                }
            }
            self.even_out();
            return;
        }
        if n < 2 {
            return;
        }
        if let Some(last) = self.cols.last_mut() {
            last.1 = 0.0;
        }
        let j = if i + 1 < n {
            i + 1
        } else {
            i.saturating_sub(1)
        };
        let total: f32 = self.cols.iter().map(|(w, s)| w + s).sum();
        let excess = total - self.text_width;
        let min = Self::min_w();
        let short = match self.cols.get_mut(j) {
            Some(c) => {
                c.0 -= excess;
                let short = (min - c.0).max(0.0);
                c.0 = c.0.max(min);
                short
            }
            None => 0.0,
        };
        // The neighbour can't shrink further: take the rest back from the edited column.
        if short > 0.0
            && let Some(c) = self.cols.get_mut(i)
        {
            let from_w = short.min((c.0 - min).max(0.0));
            c.0 -= from_w;
            c.1 = (c.1 - (short - from_w)).max(0.0);
        }
    }

    /// The `layout.columns` parameters.
    pub fn params(&self) -> Value {
        let k = Self::k();
        let r = |x: f32| (x * k * 100.0).round() / 100.0;
        if self.equal || self.count <= 1 {
            json!({"count": self.count, "space": r(self.spacing()), "separator": self.separator, "apply": self.apply})
        } else {
            let widths: Vec<[f32; 2]> = self.cols.iter().map(|(w, s)| [r(*w), r(*s)]).collect();
            json!({"widths": widths, "separator": self.separator, "apply": self.apply})
        }
    }
}

use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};

pub(super) struct ColumnsDialog {
    form: ColumnsForm,
    count: Entity<TextInput>,
    fields: Vec<[Entity<TextInput>; 2]>,
    error: String,
    apply_menu: bool,
}
impl ColumnsDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        self.count.update(cx, |input, cx| input.set_dark(dark, cx));
        for field in self.fields.iter().flatten() {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    fn refresh(&mut self, except: Option<(usize, usize)>, cx: &mut App) {
        self.count.update(cx, |input, cx| {
            input.set_text(&self.form.count.to_string(), cx)
        });
        for (index, &(width, spacing)) in self.form.cols.iter().enumerate() {
            for (component, value) in [width, spacing].into_iter().enumerate() {
                if except != Some((index, component)) {
                    self.fields[index][component]
                        .update(cx, |input, cx| input.set_text(&format!("{value:.2}"), cx));
                }
            }
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_columns(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let form = ColumnsForm::read(&editor.session);
        let count = cx.new(|cx| TextInput::new(&form.count.to_string(), self.dark, cx));
        let fields = (0..12)
            .map(|_| std::array::from_fn(|_| cx.new(|cx| TextInput::new("", self.dark, cx))))
            .collect::<Vec<[Entity<TextInput>; 2]>>();
        self.writer_form_subscriptions.clear();
        self.writer_form_subscriptions
            .push(cx.subscribe(&count, |this, _, _: &Changed, cx| {
                if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                    let count = dialog.count.read(cx).text().trim().parse::<u32>();
                    if let Ok(count @ 1..=12) = count {
                        if count != dialog.form.count {
                            dialog.form.set_count(count);
                            dialog.refresh(None, cx);
                        }
                        dialog.error.clear();
                    } else {
                        dialog.error = "Enter a column count from 1 to 12.".into();
                    }
                }
                cx.notify();
            }));
        self.writer_form_subscriptions
            .push(cx.subscribe(&count, |this, _, _: &Submitted, cx| {
                this.writer_apply_columns(cx)
            }));
        for (index, row) in fields.iter().enumerate() {
            for (component, field) in row.iter().enumerate() {
                self.writer_form_subscriptions.push(cx.subscribe(
                    field,
                    move |this, _, _: &Changed, cx| {
                        if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                            if index >= dialog.form.cols.len() {
                                return;
                            }
                            let value = dialog.fields[index][component]
                                .read(cx)
                                .text()
                                .trim()
                                .parse::<f32>()
                                .ok();
                            if let Some(value) = value.filter(|v| {
                                v.is_finite()
                                    && *v
                                        >= if component == 0 {
                                            ColumnsForm::min_w()
                                        } else {
                                            0.
                                        }
                                    && *v <= dialog.form.text_width
                            }) {
                                if component == 0 {
                                    dialog.form.cols[index].0 = value;
                                } else {
                                    dialog.form.cols[index].1 = value;
                                }
                                dialog.form.rebalance(index);
                                dialog.refresh(Some((index, component)), cx);
                                dialog.error.clear();
                            } else {
                                dialog.error =
                                    "Enter a valid column width or spacing in inches.".into();
                            }
                        }
                        cx.notify();
                    },
                ));
                self.writer_form_subscriptions.push(
                    cx.subscribe(field, |this, _, _: &Submitted, cx| {
                        this.writer_apply_columns(cx)
                    }),
                );
            }
        }
        let mut dialog = ColumnsDialog {
            form,
            count,
            fields,
            error: String::new(),
            apply_menu: false,
        };
        dialog.refresh(None, cx);
        window.focus(&dialog.count.focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Columns(dialog));
        cx.notify();
    }
    fn writer_apply_columns(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Columns(dialog)) = self.writer_popup.as_ref() else {
            return;
        };
        let valid_count = dialog
            .count
            .read(cx)
            .text()
            .trim()
            .parse::<u32>()
            .ok()
            .is_some_and(|count| (1..=12).contains(&count));
        let valid_fields = dialog.form.cols.iter().enumerate().all(|(index, _)| {
            if index > 0 && dialog.form.equal {
                return true;
            }
            (0..2).all(|component| {
                if component == 1 && index + 1 == dialog.form.cols.len() {
                    return true;
                }
                dialog.fields[index][component]
                    .read(cx)
                    .text()
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .is_some_and(|value| {
                        value.is_finite()
                            && value
                                >= if component == 0 {
                                    ColumnsForm::min_w()
                                } else {
                                    0.
                                }
                            && value <= dialog.form.text_width
                    })
            })
        });
        if !valid_count || !valid_fields {
            if let Some(WriterPopup::Columns(dialog)) = self.writer_popup.as_mut() {
                dialog.error =
                    "Correct the column count, widths and spacing before applying.".into();
            }
            cx.notify();
            return;
        }
        let result = self.execute("layout.columns", dialog.form.params(), cx);
        match result {
            Ok(_) => {
                self.writer_popup = None;
                self.writer_popup_refocus = true;
                self.writer_form_subscriptions.clear();
            }
            Err(error) => {
                if let Some(WriterPopup::Columns(dialog)) = self.writer_popup.as_mut() {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn writer_columns_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Columns(dialog)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let mut presets = div().w_full().flex().gap(scaled(6.));
        for (index, (key, label, widths)) in [
            ("one", "One", vec![1.]),
            ("two", "Two", vec![1., 1.]),
            ("three", "Three", vec![1., 1., 1.]),
            ("left", "Left", vec![1., 2.]),
            ("right", "Right", vec![2., 1.]),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = dialog.form.current_preset() == Some(key);
            presets = presets.child(
                div()
                    .id(("columns-preset", index))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(scaled(4.))
                    .p(scaled(4.))
                    .cursor_pointer()
                    .border_1()
                    .border_color(if selected { p.accent } else { p.line })
                    .bg(if selected { p.hover } else { p.surface })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let total: f32 = widths.iter().sum();
                                let gap = scaled(3.);
                                let available = bounds.size.width
                                    - gap * (widths.len().saturating_sub(1) as f32);
                                let mut x = bounds.left();
                                for width in &widths {
                                    let width = available * (*width / total);
                                    let mut y = bounds.top();
                                    while y < bounds.bottom() {
                                        window.paint_quad(fill(
                                            Bounds::new(point(x, y), size(width, scaled(1.))),
                                            p.muted,
                                        ));
                                        y += scaled(4.);
                                    }
                                    x += width + gap;
                                }
                            },
                        )
                        .w(scaled(44.))
                        .h(scaled(45.)),
                    )
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                            dialog.form.preset(key);
                            dialog.refresh(None, cx);
                            dialog.error.clear();
                        }
                        cx.notify();
                    })),
            );
        }
        let form = &dialog.form;
        let mut rows = div()
            .id("columns-widths")
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .max_h(scaled(150.))
            .overflow_y_scroll();
        rows = rows.child(
            div()
                .flex()
                .gap(scaled(8.))
                .child(div().w(scaled(45.)).child("Col #:"))
                .child(div().w(scaled(90.)).child("Width:"))
                .child(div().w(scaled(90.)).child("Spacing:")),
        );
        for index in 0..form.cols.len() {
            let editable = index == 0 || !form.equal;
            let mut row = div()
                .flex()
                .items_center()
                .gap(scaled(8.))
                .child(div().w(scaled(45.)).child(format!("{}:", index + 1)));
            for component in 0..2 {
                let value = if component == 0 {
                    form.cols[index].0
                } else {
                    form.cols[index].1
                };
                let field = div().w(scaled(90.)).flex_shrink_0();
                row = row.child(if component == 1 && index + 1 == form.cols.len() {
                    field
                } else if editable {
                    field.child(dialog.fields[index][component].clone())
                } else {
                    field.text_color(p.muted).child(format!("{value:.2}\""))
                });
            }
            rows = rows.child(row);
        }
        let preview = form.clone();
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Presets"))
            .child(presets)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.))
                    .child("Number of columns:")
                    .child(div().w(scaled(75.)).child(dialog.count.clone()))
                    .child(
                        button(
                            "columns-separator",
                            format!("{} Line between", if form.separator { "☑" } else { "☐" }),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                                dialog.form.separator = !dialog.form.separator;
                            }
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Width and spacing"),
            )
            .child(
                div().w_full().flex().gap(scaled(12.)).child(rows).child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap(scaled(5.))
                        .child("Preview")
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, (), window, _| {
                                    window.paint_quad(fill(bounds, white()));
                                    let inner = Bounds::new(
                                        bounds.origin + point(scaled(10.), scaled(10.)),
                                        bounds.size - size(scaled(20.), scaled(20.)),
                                    );
                                    let factor = inner.size.width / preview.text_width.max(0.1);
                                    let mut x = inner.left();
                                    for (index, &(width, gap)) in preview.cols.iter().enumerate() {
                                        let mut y = inner.top();
                                        while y < inner.bottom() {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(x, y),
                                                    size(factor * width, scaled(1.)),
                                                ),
                                                rgb(0x888888),
                                            ));
                                            y += scaled(4.);
                                        }
                                        x += factor * width;
                                        if index + 1 < preview.cols.len() && preview.separator {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(x + factor * gap / 2., inner.top()),
                                                    size(px(1.), inner.size.height),
                                                ),
                                                rgb(0x333333),
                                            ));
                                        }
                                        x += factor * gap;
                                    }
                                },
                            )
                            .w(scaled(110.))
                            .h(scaled(130.)),
                        ),
                ),
            )
            .child(
                button(
                    "columns-equal",
                    format!("{} Equal column width", if form.equal { "☑" } else { "☐" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                        if dialog.form.count > 1 {
                            dialog.form.equal = !dialog.form.equal;
                            if dialog.form.equal {
                                dialog.form.even_out();
                            }
                            dialog.refresh(None, cx);
                        }
                    }
                    cx.notify();
                })),
            );
        let options = [
            ("section", "This section"),
            ("document", "Whole document"),
            ("forward", "This point forward"),
        ];
        let current = options
            .iter()
            .find(|(key, _)| *key == form.apply)
            .map(|(_, label)| *label)
            .unwrap_or("This section");
        let mut apply = div().w_full().flex().flex_col().gap(scaled(4.)).child(
            div()
                .flex()
                .items_center()
                .gap(scaled(8.))
                .child("Apply to:")
                .child(
                    button(
                        "columns-apply-menu",
                        format!("{current} ▾"),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                            dialog.apply_menu = !dialog.apply_menu;
                        }
                        cx.notify();
                    })),
                ),
        );
        if dialog.apply_menu {
            for (index, (key, label)) in options.into_iter().enumerate() {
                if key == "section" && !form.sections {
                    continue;
                }
                apply = apply.child(
                    button(("columns-apply", index), label, p, ButtonVariant::Ghost).on_click(
                        cx.listener(move |this, _, _, cx| {
                            if let Some(WriterPopup::Columns(dialog)) = this.writer_popup.as_mut() {
                                dialog.form.apply = key.into();
                                dialog.apply_menu = false;
                            }
                            cx.notify();
                        }),
                    ),
                );
            }
        }
        body = body.child(apply);
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(rgb(0xc74737)).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("columns-ok", "OK", p, ButtonVariant::Primary).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_apply_columns(cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        },
                    )),
                )
                .child(
                    button("columns-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.writer_popup = None;
                            this.writer_form_subscriptions.clear();
                            window.focus(&this.writer_focus);
                            cx.notify();
                        }),
                    ),
                ),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::ColumnsForm;
    #[test]
    fn original_columns_rebalance_and_apply_unequal_geometry_as_one_undo() {
        let mut editor = crate::editors::writer::WriterEditor::new_document();
        let before = wordcraft_engine::cmd::page::sect(&editor.session).clone();
        let mut form = ColumnsForm::read(&editor.session);
        form.preset("left");
        form.separator = true;
        form.cols[0] = (1.75, 0.4);
        form.rebalance(0);
        let total: f32 = form.cols.iter().map(|(width, gap)| width + gap).sum();
        assert!((total - form.text_width).abs() < 0.001);
        editor.command("layout.columns", form.params()).unwrap();
        let after = wordcraft_engine::cmd::page::sect(&editor.session);
        assert_eq!(after.columns.count, 2);
        assert!(after.columns.separator);
        assert!((after.columns.widths[0].0 - 126.).abs() < 0.01);
        assert!((after.columns.widths[0].1 - 28.8).abs() < 0.01);
        editor.undo().unwrap();
        assert_eq!(wordcraft_engine::cmd::page::sect(&editor.session), before);
    }
}
