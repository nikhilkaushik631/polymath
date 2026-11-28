//! Original Mailings recipient-list, field, rule and report windows.
use serde_json::{Value, json};

pub(super) const ADDRESS_PARTS: [(&str, &str); 9] = [
    ("Courtesy Title", "title"),
    ("First Name", "firstName"),
    ("Last Name", "lastName"),
    ("Company", "company"),
    ("Address", "address"),
    ("City", "city"),
    ("State", "state"),
    ("Postal Code", "postal"),
    ("Country", "country"),
];
pub(super) const NEW_LIST_FIELDS: [&str; 5] =
    ["First Name", "Last Name", "Address", "City", "Postal Code"];

/// Match the original typed-list validation before handing data to the engine.
fn recipient_table(fields: &[String], rows: &[Vec<String>]) -> Result<Value, String> {
    let fields: Vec<&str> = fields.iter().map(|field| field.trim()).collect();
    if fields.is_empty() {
        return Err("Add at least one field.".into());
    }
    if fields.iter().any(|field| field.is_empty()) {
        return Err("Every field needs a name.".into());
    }
    for (index, field) in fields.iter().enumerate() {
        if fields
            .iter()
            .skip(index + 1)
            .any(|other| other.eq_ignore_ascii_case(field))
        {
            return Err("Field names must be different.".into());
        }
    }
    let rows: Vec<_> = rows
        .iter()
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .collect();
    if rows.is_empty() {
        return Err("Type at least one recipient.".into());
    }
    Ok(json!({"fields":fields,"rows":rows}))
}

fn rule_params(
    skip: bool,
    field: &str,
    value: &str,
    then: &str,
    otherwise: &str,
) -> Result<Value, String> {
    let field = field.trim();
    if field.is_empty() {
        return Err("Choose or enter a recipient field.".into());
    }
    Ok(if skip {
        json!({"rule":"SKIPIF","field":field,"value":value})
    } else {
        json!({"rule":"IF","field":field,"value":value,"then":then,"else":otherwise})
    })
}

#[cfg(test)]
mod tests {
    use super::{recipient_table, rule_params};
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn recipient_table_retains_column_order_and_drops_only_wholly_blank_rows() {
        let fields = vec![" Last Name ".into(), "First Name".into()];
        let rows = vec![
            vec!["Lovelace".into(), "Ada".into()],
            vec![" ".into(), "".into()],
        ];
        let params = recipient_table(&fields, &rows).unwrap();
        assert_eq!(
            params,
            json!({"fields":["Last Name","First Name"],"rows":[["Lovelace","Ada"]]})
        );
        let mut session = Session::new(Document::from_text("Dear "));
        session.run("mailings.recipients", &params).unwrap();
        assert_eq!(session.merge.headers, vec!["Last Name", "First Name"]);
        assert_eq!(session.merge.rows[0], vec!["Lovelace", "Ada"]);
        assert!(recipient_table(&["Name".into(), " name ".into()], &rows).is_err());
        assert!(recipient_table(&fields, &[vec!["".into(), "".into()]]).is_err());
    }
    #[test]
    fn conditional_merge_field_is_one_undo_step_and_preserves_original_document() {
        let mut session = Session::new(Document::from_text("Dear "));
        let before = serde_json::to_value(&session.doc).unwrap();
        let depth = session.undo_depth();
        let params = rule_params(false, " First Name ", "Ada", "Hello Ada", "Hello").unwrap();
        assert_eq!(params["field"], "First Name");
        session.run("mailings.rules", &params).unwrap();
        assert_eq!(session.undo_depth(), depth + 1);
        session.run("edit.undo", &json!({})).unwrap();
        assert_eq!(serde_json::to_value(&session.doc).unwrap(), before);
        assert_eq!(
            rule_params(true, "Flag", "yes", "", "").unwrap()["rule"],
            "SKIPIF"
        );
        assert!(rule_params(false, " ", "", "", "").is_err());
    }
}

use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};

#[derive(Clone, Copy)]
pub(super) enum MailingsKind {
    Recipients { fresh: bool },
    Insert,
    Find,
    Rule { skip: bool, menu: bool },
    Match,
    Errors,
}
pub(super) struct MailingsDialog {
    kind: MailingsKind,
    fields: Vec<String>,
    inputs: Vec<Entity<TextInput>>,
    report: Value,
    error: String,
    recipients: Option<RecipientEditor>,
}
impl MailingsDialog {
    pub(super) fn title(&self) -> &'static str {
        match self.kind {
            MailingsKind::Recipients { .. } => "Recipient List",
            MailingsKind::Insert => "Insert Merge Field",
            MailingsKind::Find => "Find Recipient",
            MailingsKind::Rule { skip: true, .. } => "Skip Record If",
            MailingsKind::Rule { .. } => "If…Then…Else",
            MailingsKind::Match => "Match Fields",
            MailingsKind::Errors => "Check for Errors",
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        if let Some(table) = &mut self.recipients {
            table.set_dark(dark, cx);
        }
        for input in &self.inputs {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_mailings(
        &mut self,
        kind: MailingsKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let fields = editor.session.merge.headers.clone();
        let recipients = if matches!(kind, MailingsKind::Recipients { .. }) {
            let (headers, rows) =
                if fields.is_empty() || matches!(kind, MailingsKind::Recipients { fresh: true }) {
                    let headers = NEW_LIST_FIELDS
                        .iter()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>();
                    let rows = vec![vec![String::new(); headers.len()]];
                    (headers, rows)
                } else {
                    (fields.clone(), editor.session.merge.rows.clone())
                };
            Some(RecipientEditor::new(headers, rows, self.dark, cx))
        } else {
            None
        };
        let mut values: Vec<String> = match kind {
            MailingsKind::Insert => vec![fields.first().cloned().unwrap_or_default()],
            MailingsKind::Find => vec![String::new()],
            MailingsKind::Rule { .. } => vec![
                fields.first().cloned().unwrap_or_default(),
                String::new(),
                String::new(),
                String::new(),
            ],
            _ => Vec::new(),
        };
        let report_command = match kind {
            MailingsKind::Match => Some("mailings.matchFields"),
            MailingsKind::Errors => Some("mailings.checkErrors"),
            _ => None,
        };
        let report = if let Some(command) = report_command {
            match self.execute(command, json!({}), cx) {
                Ok(value) => value,
                Err(error) => {
                    self.status = error;
                    cx.notify();
                    return;
                }
            }
        } else {
            Value::Null
        };
        self.writer_form_subscriptions.clear();
        let inputs: Vec<_> = values
            .drain(..)
            .map(|text| cx.new(|cx| TextInput::new(&text, self.dark, cx)))
            .collect();
        for input in &inputs {
            self.writer_form_subscriptions.push(
                cx.subscribe(input, |this, _, _: &Submitted, cx| {
                    this.writer_apply_mailings(cx)
                }),
            );
        }
        if let Some(input) = inputs
            .first()
            .or_else(|| recipients.as_ref().and_then(|table| table.headers.first()))
        {
            window.focus(&input.focus_handle(cx));
        } else {
            window.focus(&self.writer_focus);
        }
        self.writer_popup = Some(WriterPopup::Mailings(MailingsDialog {
            kind,
            fields,
            inputs,
            report,
            error: String::new(),
            recipients,
        }));
        cx.notify();
    }
    fn writer_apply_mailings(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Mailings(dialog)) = &self.writer_popup else {
            return;
        };
        let values: Vec<_> = dialog
            .inputs
            .iter()
            .map(|input| input.read(cx).text().to_owned())
            .collect();
        let command = match dialog.kind {
            MailingsKind::Recipients { .. } => "mailings.recipients",
            MailingsKind::Insert => "mailings.insertField",
            MailingsKind::Find => "mailings.findRecipient",
            MailingsKind::Rule { .. } => "mailings.rules",
            _ => {
                self.writer_popup = None;
                self.writer_popup_refocus = true;
                cx.notify();
                return;
            }
        };
        let params = match dialog.kind {
            MailingsKind::Recipients { .. } => dialog
                .recipients
                .as_ref()
                .ok_or_else(|| "Recipient table is unavailable.".to_string())
                .and_then(|table| {
                    recipient_table(
                        &table
                            .headers
                            .iter()
                            .map(|input| input.read(cx).text().to_owned())
                            .collect::<Vec<_>>(),
                        &table.rows,
                    )
                }),
            MailingsKind::Insert if !values[0].trim().is_empty() => {
                Ok(json!({"field":values[0].trim()}))
            }
            MailingsKind::Find if !values[0].trim().is_empty() => {
                Ok(json!({"text":values[0].trim()}))
            }
            MailingsKind::Rule { skip, .. } => {
                rule_params(skip, &values[0], &values[1], &values[2], &values[3])
            }
            _ => Err("Enter a value before continuing.".into()),
        };
        match params.and_then(|params| self.execute(command, params, cx)) {
            Ok(_) => {
                self.writer_popup = None;
                self.writer_form_subscriptions.clear();
                self.writer_popup_refocus = true;
            }
            Err(error) => {
                if let Some(WriterPopup::Mailings(dialog)) = &mut self.writer_popup {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn writer_mailings_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Mailings(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.));
        let mut accept = "OK";
        match &dialog.kind {
            MailingsKind::Recipients { .. } => {
                body = body.child(self.writer_recipient_body(p, cx));
            }
            MailingsKind::Insert => {
                accept = "Insert";
                if dialog.fields.is_empty() {
                    body = body.child(
                        div()
                            .text_color(p.muted)
                            .child("Select recipients first to choose from their fields."),
                    );
                } else {
                    let mut list = div()
                        .id("merge-fields")
                        .w_full()
                        .max_h(scaled(220.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col();
                    for (index, field) in dialog.fields.iter().enumerate() {
                        let field = field.clone();
                        list = list.child(
                            button(
                                ("merge-field-choice", index),
                                field.clone(),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(WriterPopup::Mailings(dialog)) =
                                        &mut this.writer_popup
                                    {
                                        dialog.inputs[0]
                                            .update(cx, |input, cx| input.set_text(&field, cx));
                                    }
                                    cx.notify();
                                },
                            )),
                        );
                    }
                    body = body.child("Fields:").child(list);
                }
                body = body.child(mailings_row("Field:", dialog.inputs[0].clone()));
            }
            MailingsKind::Find => {
                accept = "Find";
                body = body.child(mailings_row("Find:", dialog.inputs[0].clone()));
            }
            MailingsKind::Rule { skip, menu } => {
                body = body.child(if *skip {
                    "Leave a recipient out of the merge when a field has this value."
                } else {
                    "Insert one text or another, depending on a field's value."
                });
                if dialog.fields.is_empty() {
                    body = body.child(mailings_row("Field:", dialog.inputs[0].clone()));
                } else {
                    body = body.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(scaled(8.))
                            .child(div().w(scaled(140.)).child("Field:"))
                            .child(
                                button(
                                    "rule-field",
                                    format!("{} ▾", dialog.inputs[0].read(cx).text()),
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if let Some(WriterPopup::Mailings(MailingsDialog {
                                            kind: MailingsKind::Rule { menu, .. },
                                            ..
                                        })) = &mut this.writer_popup
                                        {
                                            *menu = !*menu;
                                        }
                                        cx.notify();
                                    },
                                )),
                            ),
                    );
                    if *menu {
                        let mut list = div()
                            .id("rule-fields")
                            .w_full()
                            .max_h(scaled(180.))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col();
                        for (index, field) in dialog.fields.iter().enumerate() {
                            let field = field.clone();
                            list = list.child(
                                button(
                                    ("rule-field-choice", index),
                                    field.clone(),
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(WriterPopup::Mailings(dialog)) =
                                            &mut this.writer_popup
                                        {
                                            dialog.inputs[0]
                                                .update(cx, |input, cx| input.set_text(&field, cx));
                                            if let MailingsKind::Rule { menu, .. } =
                                                &mut dialog.kind
                                            {
                                                *menu = false;
                                            }
                                        }
                                        cx.notify();
                                    },
                                )),
                            );
                        }
                        body = body.child(list);
                    }
                }
                body = body.child(mailings_row("Equals:", dialog.inputs[1].clone()));
                if !skip {
                    body = body
                        .child(mailings_row("Then insert:", dialog.inputs[2].clone()))
                        .child(mailings_row("Otherwise insert:", dialog.inputs[3].clone()));
                }
            }
            MailingsKind::Match => {
                accept = "Close";
                if dialog.fields.is_empty() {
                    body = body.child(
                        div()
                            .text_color(p.muted)
                            .child("Select recipients first to match their fields."),
                    );
                } else {
                    body=body.child("The recipient-list field that fills each part of an address block and greeting line.");
                    for (part, key) in ADDRESS_PARTS {
                        body = body.child(
                            div()
                                .w_full()
                                .flex()
                                .gap(scaled(24.))
                                .child(div().w(scaled(160.)).child(part))
                                .child(
                                    div().font_weight(FontWeight::SEMIBOLD).child(
                                        dialog.report["address"][key]
                                            .as_str()
                                            .unwrap_or("(not matched)")
                                            .to_owned(),
                                    ),
                                ),
                        );
                    }
                }
            }
            MailingsKind::Errors => {
                accept = "Close";
                let unknown = dialog.report["unknownFields"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                if unknown.is_empty() {
                    body =
                        body.child("No errors found: every merge field is in the recipient list.");
                } else {
                    let mut list = div()
                        .id("merge-errors")
                        .w_full()
                        .max_h(scaled(200.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col();
                    for field in unknown {
                        list = list.child(
                            div()
                                .text_color(p.danger)
                                .child(format!("• {}", field.as_str().unwrap_or(""))),
                        );
                    }
                    body = body
                        .child("These merge fields aren't in the recipient list:")
                        .child(list);
                }
                body = body.child(div().text_color(p.muted).child(format!(
                    "Recipients: {}",
                    dialog.report["records"].as_u64().unwrap_or(0)
                )));
            }
        }
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.danger).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("mailings-ok", accept, p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.writer_apply_mailings(cx))),
                )
                .child(
                    button("mailings-cancel", "Cancel", p, ButtonVariant::Secondary).on_click(
                        cx.listener(|this, _, w, cx| {
                            this.writer_popup = None;
                            this.writer_form_subscriptions.clear();
                            w.focus(&this.writer_focus);
                            cx.notify();
                        }),
                    ),
                ),
        )
        .into_any_element()
    }
}
fn mailings_row(label: &'static str, input: Entity<TextInput>) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(scaled(8.))
        .child(div().w(scaled(140.)).flex_shrink_0().child(label))
        .child(div().flex_1().min_w_0().child(input))
}

/// Recipient cells are retained only for the rendered row window, so opening a large list
/// does not allocate an input entity for every recipient in the engine's 100,000-row limit.
struct RecipientEditor {
    headers: Vec<Entity<TextInput>>,
    rows: Vec<Vec<String>>,
    cells: std::collections::HashMap<(usize, usize), (Entity<TextInput>, Subscription)>,
    generation: u64,
}
impl RecipientEditor {
    fn new(
        fields: Vec<String>,
        mut rows: Vec<Vec<String>>,
        dark: bool,
        cx: &mut Context<EditorView>,
    ) -> Self {
        for row in &mut rows {
            row.resize(fields.len(), String::new());
        }
        Self {
            headers: fields
                .iter()
                .map(|field| {
                    cx.new(|cx| {
                        let mut input = TextInput::new(field, dark, cx);
                        input.set_single_line_metrics(Some((scaled(24.), scaled(12.))), cx);
                        input
                    })
                })
                .collect(),
            rows,
            cells: Default::default(),
            generation: 0,
        }
    }
    fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for input in &self.headers {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        for (input, _) in self.cells.values() {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}

impl EditorView {
    fn writer_recipient_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Mailings(MailingsDialog {
            recipients: Some(table),
            ..
        })) = &self.writer_popup
        else {
            return div().into_any_element();
        };
        let columns = table.headers.len();
        let width = scaled(columns as f32 * 150. + 28.);
        let mut header = div().flex().gap(scaled(6.)).w(width).h(scaled(28.));
        for (column, input) in table.headers.iter().enumerate() {
            header = header
                .child(div().w(scaled(120.)).flex_shrink_0().child(input.clone()))
                .child(
                    button(
                        ("recipient-remove-column", column),
                        "×",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .p_0()
                    .w(scaled(18.))
                    .h(scaled(24.))
                    .opacity(if columns > 1 { 1. } else { 0.35 })
                    .tooltip(move |_, cx| crate::components::tooltip("Remove field", p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Mailings(MailingsDialog {
                            recipients: Some(table),
                            ..
                        })) = &mut this.writer_popup
                        {
                            if table.headers.len() > 1 && column < table.headers.len() {
                                table.headers.remove(column);
                                for row in &mut table.rows {
                                    if column < row.len() {
                                        row.remove(column);
                                    }
                                }
                                table.cells.clear();
                                table.generation = table.generation.wrapping_add(1);
                            }
                        }
                        cx.notify();
                    })),
                );
        }
        let owner = cx.weak_entity();
        let list = uniform_list(
            "recipient-rows",
            table.rows.len(),
            move |range: std::ops::Range<usize>, _, cx| {
                owner
                    .update(cx, |this, cx| {
                        if let Some(WriterPopup::Mailings(MailingsDialog {
                            recipients: Some(table),
                            ..
                        })) = &mut this.writer_popup
                        {
                            table.cells.retain(|(row, _), _| {
                                *row >= range.start.saturating_sub(2)
                                    && *row < range.end.saturating_add(2)
                            });
                        }
                        range
                            .map(|row| this.writer_recipient_row(row, p, cx))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            },
        )
        .h(scaled(260.))
        .w(width);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(8.))
            .child("Type the recipients, or load them from a file.")
            .child(
                button(
                    "recipients-existing",
                    "Use an Existing List…",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| this.writer_pick_recipients(cx))),
            )
            .child(
                div()
                    .id("recipient-horizontal")
                    .w_full()
                    .overflow_x_scroll()
                    .child(div().w(width).child(header).child(list)),
            )
            .child(
                div()
                    .flex()
                    .gap(scaled(8.))
                    .child(
                        button(
                            "recipient-new-row",
                            "New Entry",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(WriterPopup::Mailings(MailingsDialog {
                                recipients: Some(table),
                                ..
                            })) = &mut this.writer_popup
                            {
                                table.rows.push(vec![String::new(); table.headers.len()]);
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        button(
                            "recipient-new-column",
                            "Add Field",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let dark = this.dark;
                            if let Some(WriterPopup::Mailings(MailingsDialog {
                                recipients: Some(table),
                                ..
                            })) = &mut this.writer_popup
                            {
                                table.headers.push(cx.new(|cx| {
                                    let mut input = TextInput::new("", dark, cx);
                                    input.set_single_line_metrics(
                                        Some((scaled(24.), scaled(12.))),
                                        cx,
                                    );
                                    input
                                }));
                                for row in &mut table.rows {
                                    row.push(String::new());
                                }
                                table.generation = table.generation.wrapping_add(1);
                                table.cells.clear();
                            }
                            cx.notify();
                        })),
                    ),
            )
            .into_any_element()
    }
    fn writer_recipient_row(
        &mut self,
        row: usize,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(WriterPopup::Mailings(MailingsDialog {
            recipients: Some(table),
            ..
        })) = &mut self.writer_popup
        else {
            return div().into_any_element();
        };
        let Some(values) = table.rows.get(row).cloned() else {
            return div().into_any_element();
        };
        let generation = table.generation;
        let mut line = div()
            .h(scaled(28.))
            .flex()
            .gap(scaled(6.))
            .w(scaled(values.len() as f32 * 150. + 28.));
        for (column, value) in values.iter().enumerate() {
            let input = if let Some((input, _)) = table.cells.get(&(row, column)) {
                input.clone()
            } else {
                let input = cx.new(|cx| {
                    let mut input = TextInput::new(value, self.dark, cx);
                    input.set_single_line_metrics(Some((scaled(24.), scaled(12.))), cx);
                    input
                });
                let subscription = cx.subscribe(
                    &input,
                    move |this, input, _: &crate::editors::input::Changed, cx| {
                        if let Some(WriterPopup::Mailings(MailingsDialog {
                            recipients: Some(table),
                            ..
                        })) = &mut this.writer_popup
                        {
                            if table.generation == generation
                                && let Some(cell) =
                                    table.rows.get_mut(row).and_then(|row| row.get_mut(column))
                            {
                                *cell = input.read(cx).text().to_owned();
                            }
                        }
                    },
                );
                table
                    .cells
                    .insert((row, column), (input.clone(), subscription));
                input
            };
            line = line
                .child(div().w(scaled(120.)).flex_shrink_0().child(input))
                .child(div().w(scaled(18.)).flex_shrink_0());
        }
        line.child(
            button(("recipient-remove-row", row), "×", p, ButtonVariant::Ghost)
                .p_0()
                .w(scaled(18.))
                .h(scaled(24.))
                .tooltip(move |_, cx| crate::components::tooltip("Remove recipient", p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Mailings(MailingsDialog {
                        recipients: Some(table),
                        ..
                    })) = &mut this.writer_popup
                    {
                        if row < table.rows.len() {
                            table.rows.remove(row);
                            table.generation = table.generation.wrapping_add(1);
                            table.cells.clear();
                        }
                    }
                    cx.notify();
                })),
        )
        .into_any_element()
    }
    pub(super) fn writer_pick_recipients(&mut self, cx: &mut Context<Self>) {
        let identity = match &self.writer_popup {
            Some(WriterPopup::Mailings(MailingsDialog {
                recipients: Some(table),
                ..
            })) => table.headers.first().map(Entity::entity_id),
            _ => None,
        };
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose recipient list".into()),
        });
        cx.spawn(async move|this,cx|{
            let path=match picker.await {Ok(Ok(Some(paths)))=>paths.into_iter().next(),_=>None};let Some(path)=path else{return;};
            let result=cx.background_executor().spawn(async move{
                let bytes=crate::editors::read_document(&path)?;
                let text=wordcraft_engine::io::decode_text(&bytes);
                let mut rows=wordcraft_engine::cmd::mailings::parse_csv(&text);
                if rows.is_empty(){return Err("The recipient list is empty.".to_string());}
                let headers=rows.remove(0).into_iter().map(|v|v.trim().to_string()).collect::<Vec<_>>();
                Ok(json!({"fields":headers,"rows":rows}))
            }).await;
            let _=this.update(cx,|this,cx|{
                let active = match identity { None=>this.writer_popup.is_none(),Some(identity)=>matches!(&this.writer_popup,Some(WriterPopup::Mailings(MailingsDialog{recipients:Some(table),..})) if table.headers.first().map(Entity::entity_id)==Some(identity)) };
                if !active{return;}
                match result.and_then(|params|this.execute("mailings.recipients",params,cx)){
                    Ok(value)=>{this.status=format!("Recipients: {}",value["records"].as_u64().unwrap_or(0));this.writer_popup=None;this.writer_form_subscriptions.clear();this.writer_popup_refocus=true;}
                    Err(error)=>{if let Some(WriterPopup::Mailings(dialog))=&mut this.writer_popup{dialog.error=error;}else{this.status=error;}}
                }
                cx.notify();
            });
        }).detach();
    }
}
