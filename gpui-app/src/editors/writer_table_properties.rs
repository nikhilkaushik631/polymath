//! Original Table Properties draft from Writer ui-egui/dialogs.rs (MIT OR Apache-2.0).
//! Native controls preserve the original table/row/column/cell form and inherited settings.
use serde::Serialize;
use serde_json::{Value, json};

/// The Table Properties dialog's fields. Lengths are in the interface unit
/// (inches, matching the original default).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableForm {
    pub width_on: bool,
    pub width: f32,
    /// `left`, `center` or `right`.
    pub align: String,
    pub indent: f32,
    pub row_height_on: bool,
    pub row_height: f32,
    pub row_exact: bool,
    pub allow_break: bool,
    pub header_row: bool,
    pub column_width: f32,
    pub cell_width_on: bool,
    pub cell_width: f32,
    /// `top`, `center` or `bottom`.
    pub valign: String,
}

impl TableForm {
    /// The caret's table, row, column and cell as the dialog shows them.
    pub fn read(s: &wordcraft_engine::Session) -> Option<TableForm> {
        use wordcraft_engine::doc::props::{Align, HeightRule, VAlign};
        let (tp, r, c) = s.sel.focus.path.cell()?;
        let t = s.doc.table(s.sel.focus.story, &tp)?;
        let k = 72.0;
        let row = t.rows.get(r).map(|x| x.props.clone()).unwrap_or_default();
        let cell = t
            .rows
            .get(r)
            .and_then(|x| x.cells.get(c))
            .map(|x| x.props.clone())
            .unwrap_or_default();
        let tw = wordcraft_engine::cmd::page::sect(s).text_width();
        let width = t
            .props
            .width_pct
            .filter(|p| *p > 0.0)
            .map(|p| tw * p.min(100.0) / 100.0)
            .or(t.props.width.filter(|w| *w > 0.0));
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        Some(TableForm {
            width_on: width.is_some(),
            width: fin(width.unwrap_or(tw)) / k,
            align: match t.props.align {
                Some(Align::Center) => "center",
                Some(Align::Right) => "right",
                _ => "left",
            }
            .into(),
            indent: fin(t.props.indent.unwrap_or(0.0)) / k,
            row_height_on: row.height.is_some() && row.height_rule != HeightRule::Auto,
            row_height: fin(row.height.unwrap_or(18.0)) / k,
            row_exact: row.height_rule == HeightRule::Exact,
            allow_break: !row.cant_split,
            header_row: row.header,
            column_width: fin(t.grid.get(t.grid_col(r, c)).copied().unwrap_or(72.0)) / k,
            cell_width_on: cell.width.is_some(),
            cell_width: fin(cell.width.unwrap_or(72.0)) / k,
            valign: match cell.valign {
                VAlign::Center => "center",
                VAlign::Bottom => "bottom",
                _ => "top",
            }
            .into(),
        })
    }

    /// `table.properties` parameters for what differs from `basis` (empty when nothing does).
    pub fn changes(&self, basis: &TableForm) -> Value {
        let k = 72.0;
        let moved = |a: f32, b: f32| (a - b).abs() > 1e-4;
        let mut v = serde_json::Map::new();
        if self.width_on != basis.width_on || (self.width_on && moved(self.width, basis.width)) {
            v.insert(
                "width".into(),
                if self.width_on {
                    json!(self.width * k)
                } else {
                    Value::Null
                },
            );
        }
        if self.align != basis.align {
            v.insert("align".into(), json!(self.align));
        }
        if moved(self.indent, basis.indent) {
            v.insert("indent".into(), json!(self.indent * k));
        }
        if self.row_height_on != basis.row_height_on
            || (self.row_height_on
                && (moved(self.row_height, basis.row_height) || self.row_exact != basis.row_exact))
        {
            v.insert(
                "rowHeight".into(),
                if self.row_height_on {
                    json!(self.row_height * k)
                } else {
                    Value::Null
                },
            );
            v.insert(
                "rowHeightRule".into(),
                json!(if self.row_exact { "exact" } else { "atLeast" }),
            );
        }
        if self.allow_break != basis.allow_break {
            v.insert("allowBreak".into(), json!(self.allow_break));
        }
        if self.header_row != basis.header_row {
            v.insert("headerRow".into(), json!(self.header_row));
        }
        if moved(self.column_width, basis.column_width) {
            v.insert("columnWidth".into(), json!(self.column_width * k));
        }
        if self.cell_width_on != basis.cell_width_on
            || (self.cell_width_on && moved(self.cell_width, basis.cell_width))
        {
            v.insert(
                "cellWidth".into(),
                if self.cell_width_on {
                    json!(self.cell_width * k)
                } else {
                    Value::Null
                },
            );
        }
        if self.valign != basis.valign {
            v.insert("valign".into(), json!(self.valign));
        }
        Value::Object(v)
    }
}

use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};

pub(super) struct TablePropertiesDialog {
    form: TableForm,
    basis: TableForm,
    fields: [Entity<TextInput>; 5],
    rule_menu: bool,
    error: String,
}
impl TablePropertiesDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    fn params(&self, cx: &App) -> Result<Value, String> {
        let mut form = self.form.clone();
        let active = [
            form.width_on,
            form.align == "left",
            form.row_height_on,
            true,
            form.cell_width_on,
        ];
        let lower = [0.1, -11., 0.02, 0.1, 0.1];
        for index in 0..5 {
            if !active[index] {
                continue;
            }
            let value = self.fields[index]
                .read(cx)
                .text()
                .trim()
                .trim_end_matches('"')
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite() && (lower[index]..=22.).contains(value))
                .ok_or_else(|| format!("Enter a value from {} to 22 inches.", lower[index]))?;
            match index {
                0 => form.width = value,
                1 => form.indent = value,
                2 => form.row_height = value,
                3 => form.column_width = value,
                _ => form.cell_width = value,
            }
        }
        Ok(form.changes(&self.basis))
    }
}
impl EditorView {
    pub(super) fn writer_open_table_properties(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(form) = TableForm::read(&editor.session) else {
            self.status = "Place the caret in a table first.".into();
            cx.notify();
            return;
        };
        let fields = [
            form.width,
            form.indent,
            form.row_height,
            form.column_width,
            form.cell_width,
        ]
        .map(|value| cx.new(|cx| TextInput::new(&format!("{value:.2}"), self.dark, cx)));
        self.writer_form_subscriptions.clear();
        for field in &fields {
            self.writer_form_subscriptions
                .push(cx.subscribe(field, |this, _, _: &Changed, cx| {
                    if let Some(WriterPopup::TableProperties(dialog)) = this.writer_popup.as_mut() {
                        dialog.error.clear();
                    }
                    cx.notify();
                }));
            self.writer_form_subscriptions.push(
                cx.subscribe(field, |this, _, _: &Submitted, cx| {
                    this.writer_apply_table_properties(cx)
                }),
            );
        }
        window.focus(&fields[3].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::TableProperties(TablePropertiesDialog {
            basis: form.clone(),
            form,
            fields,
            rule_menu: false,
            error: String::new(),
        }));
        cx.notify();
    }
    fn writer_apply_table_properties(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::TableProperties(dialog)) = self.writer_popup.as_ref() else {
            return;
        };
        let result = dialog.params(cx).and_then(|params| {
            if params.as_object().is_some_and(|fields| fields.is_empty()) {
                Ok(())
            } else {
                self.execute("table.properties", params, cx).map(|_| ())
            }
        });
        if let Err(error) = result {
            if let Some(WriterPopup::TableProperties(dialog)) = self.writer_popup.as_mut() {
                dialog.error = error;
            }
        } else {
            self.writer_popup = None;
            self.writer_popup_refocus = true;
            self.writer_form_subscriptions.clear();
        }
        cx.notify();
    }
    pub(super) fn writer_table_properties_body(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(WriterPopup::TableProperties(dialog)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let f = &dialog.form;
        let heading = |name: &'static str| {
            div()
                .mt(scaled(6.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name)
        };
        let field = |index: usize, on: bool, cx: &App| {
            if on {
                div()
                    .w(scaled(110.))
                    .flex_shrink_0()
                    .child(dialog.fields[index].clone())
            } else {
                div()
                    .w(scaled(110.))
                    .h(px(38.))
                    .flex()
                    .items_center()
                    .text_color(p.muted)
                    .child(dialog.fields[index].read(cx).text().to_owned())
            }
        };
        let toggle = |index: usize, label: &'static str, on: bool, cx: &mut Context<Self>| {
            button(
                ("table-props-toggle", index),
                format!("{} {label}", if on { "☑" } else { "☐" }),
                p,
                ButtonVariant::Ghost,
            )
            .justify_start()
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(WriterPopup::TableProperties(dialog)) = this.writer_popup.as_mut() {
                    match index {
                        0 => dialog.form.width_on = !dialog.form.width_on,
                        1 => dialog.form.row_height_on = !dialog.form.row_height_on,
                        2 => dialog.form.allow_break = !dialog.form.allow_break,
                        3 => dialog.form.header_row = !dialog.form.header_row,
                        _ => dialog.form.cell_width_on = !dialog.form.cell_width_on,
                    };
                }
                cx.notify();
            }))
        };
        let mut align = div()
            .flex()
            .gap(scaled(4.))
            .items_center()
            .child(div().w(scaled(140.)).child("Alignment:"));
        for (index, (value, label)) in [("left", "Left"), ("center", "Center"), ("right", "Right")]
            .into_iter()
            .enumerate()
        {
            align = align.child(
                button(
                    ("table-props-align", index),
                    format!("{} {label}", if f.align == value { "◉" } else { "○" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::TableProperties(dialog)) = this.writer_popup.as_mut() {
                        dialog.form.align = value.into();
                    }
                    cx.notify();
                })),
            );
        }
        let mut row_height = div()
            .w_full()
            .flex()
            .items_center()
            .gap(scaled(8.))
            .child(toggle(1, "Specify height:", f.row_height_on, cx).w(scaled(180.)))
            .child(field(2, f.row_height_on, cx))
            .child("\"");
        if f.row_height_on {
            row_height = row_height.child(
                button(
                    "table-props-rule",
                    if f.row_exact {
                        "Exactly ▾"
                    } else {
                        "At least ▾"
                    },
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(WriterPopup::TableProperties(dialog)) = this.writer_popup.as_mut() {
                        dialog.rule_menu = !dialog.rule_menu;
                    }
                    cx.notify();
                })),
            );
        }
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(6.))
            .child(heading("Table"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.))
                    .child(toggle(0, "Preferred width:", f.width_on, cx).w(scaled(180.)))
                    .child(field(0, f.width_on, cx))
                    .child("\""),
            )
            .child(align)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.))
                    .child(div().w(scaled(180.)).child("Indent from left:"))
                    .child(field(1, f.align == "left", cx))
                    .child("\""),
            )
            .child(heading("Row"))
            .child(row_height);
        if dialog.rule_menu && f.row_height_on {
            for (index, (exact, label)) in [(false, "At least"), (true, "Exactly")]
                .into_iter()
                .enumerate()
            {
                body = body.child(
                    button(
                        ("table-props-rule-choice", index),
                        label,
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::TableProperties(dialog)) =
                            this.writer_popup.as_mut()
                        {
                            dialog.form.row_exact = exact;
                            dialog.rule_menu = false;
                        }
                        cx.notify();
                    })),
                );
            }
        }
        body = body
            .child(toggle(
                2,
                "Allow row to break across pages",
                f.allow_break,
                cx,
            ))
            .child(toggle(
                3,
                "Repeat as header row on each page",
                f.header_row,
                cx,
            ))
            .child(heading("Column"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.))
                    .child(div().w(scaled(180.)).child("Preferred width:"))
                    .child(field(3, true, cx))
                    .child("\""),
            )
            .child(heading("Cell"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.))
                    .child(toggle(4, "Preferred width:", f.cell_width_on, cx).w(scaled(180.)))
                    .child(field(4, f.cell_width_on, cx))
                    .child("\""),
            );
        let mut valign = div()
            .flex()
            .items_center()
            .gap(scaled(4.))
            .child(div().w(scaled(140.)).child("Vertical alignment:"));
        for (index, (value, label)) in [("top", "Top"), ("center", "Center"), ("bottom", "Bottom")]
            .into_iter()
            .enumerate()
        {
            valign = valign.child(
                button(
                    ("table-props-valign", index),
                    format!("{} {label}", if f.valign == value { "◉" } else { "○" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::TableProperties(dialog)) = this.writer_popup.as_mut() {
                        dialog.form.valign = value.into();
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(valign);
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(rgb(0xc74737)).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("table-props-ok", "OK", p, ButtonVariant::Primary).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.writer_apply_table_properties(cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        }),
                    ),
                )
                .child(
                    button("table-props-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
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
    use super::TableForm;
    #[test]
    fn original_table_properties_preserve_unchanged_fields_and_group_undo() {
        let mut editor = crate::editors::writer::WriterEditor::new_document();
        editor
            .command("insert.table", serde_json::json!({"rows":2,"cols":2}))
            .unwrap();
        let before = serde_json::to_value(&editor.session.doc).unwrap();
        let basis = TableForm::read(&editor.session).unwrap();
        assert_eq!(basis.changes(&basis), serde_json::json!({}));
        let mut form = basis.clone();
        form.width_on = true;
        form.width = 5.;
        form.align = "center".into();
        form.row_height_on = true;
        form.row_height = 0.4;
        form.row_exact = true;
        form.allow_break = false;
        form.header_row = true;
        form.valign = "bottom".into();
        let params = form.changes(&basis);
        assert!(params.get("columnWidth").is_none());
        assert!(params.get("cellWidth").is_none());
        editor.command("table.properties", params).unwrap();
        let after = TableForm::read(&editor.session).unwrap();
        assert_eq!(after.align, "center");
        assert!(after.header_row && after.row_exact);
        assert!(!after.allow_break);
        assert_eq!(after.valign, "bottom");
        editor.undo().unwrap();
        assert_eq!(serde_json::to_value(&editor.session.doc).unwrap(), before);
    }
}
