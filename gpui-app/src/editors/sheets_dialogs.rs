//! Native forms used by the original Sheets ribbon and sheet-tab menu.
use super::*;

pub(super) enum FieldKind {
    Text,
    Number,
    Password,
    Toggle,
}
pub(super) struct SheetField {
    label: String,
    key: String,
    input: Option<Entity<TextInput>>,
    value: bool,
    kind: FieldKind,
    required: bool,
}
pub(super) struct SheetDialog {
    title: String,
    command: String,
    fields: Vec<SheetField>,
    params: Value,
    lines: Vec<String>,
    message: String,
    _subscriptions: Vec<Subscription>,
}
impl SheetDialog {
    pub(super) fn focus(&self, window: &mut Window, cx: &App) {
        if let Some(input) = self.fields.iter().find_map(|field| field.input.as_ref()) {
            window.focus(&input.focus_handle(cx));
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<EditorView>) {
        for field in &self.fields {
            if let Some(input) = &field.input {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
    }
}
impl EditorView {
    pub(super) fn sheet_open_dialog(&mut self, command: &str, cx: &mut Context<Self>) {
        let mut defaults = json!({});
        if let Engine::Sheets(editor) = &self.engine {
            if let Some(doc) = editor.session.active() {
                if let Some(sheet) = doc.wb.active() {
                    defaults["range"] = json!(doc.selection.a1());
                    if let Some((kind, id)) = &self.sheet_ui.selected_object {
                        if kind == "chart" {
                            if let Some(chart) = sheet.charts.iter().find(|chart| chart.id == *id) {
                                defaults["title"] = json!(chart.title.as_deref().unwrap_or(""));
                                defaults["xTitle"] = json!(chart.x_title.as_deref().unwrap_or(""));
                                defaults["yTitle"] = json!(chart.y_title.as_deref().unwrap_or(""));
                                defaults["range"] =
                                    json!(chart.source.as_deref().unwrap_or(&self.cell));
                                defaults["byRows"] = json!(chart.by_rows.to_string());
                            }
                        } else if let Some(shape) =
                            sheet.shapes.iter().find(|shape| shape.id == *id)
                        {
                            defaults["text"] = json!(shape.text);
                        }
                    }
                }
            }
        }
        let mut params = json!({});
        let mut fields = Vec::new();
        let mut add = |label: &str, key: &str, value: &str, kind: FieldKind, required: bool| {
            let input = if matches!(kind, FieldKind::Toggle) {
                None
            } else {
                Some(cx.new(|cx| {
                    let mut input = TextInput::new(value, self.dark, cx);
                    if matches!(kind, FieldKind::Password) {
                        input.set_masked(true, cx);
                    }
                    input
                }))
            };
            fields.push(SheetField {
                label: label.into(),
                key: key.into(),
                input,
                value: value == "true",
                kind,
                required,
            });
        };
        let title = match command {
            "edit.find" => {
                add("Find what", "what", "", FieldKind::Text, true);
                add("Match case", "matchCase", "false", FieldKind::Toggle, false);
                add(
                    "Match entire cell",
                    "wholeCell",
                    "false",
                    FieldKind::Toggle,
                    false,
                );
                "Find"
            }
            "edit.replace" => {
                add("Find what", "what", "", FieldKind::Text, true);
                add("Replace with", "with", "", FieldKind::Text, false);
                add("Match case", "matchCase", "false", FieldKind::Toggle, false);
                add(
                    "Match entire cell",
                    "wholeCell",
                    "false",
                    FieldKind::Toggle,
                    false,
                );
                add("Replace all", "all", "true", FieldKind::Toggle, false);
                "Replace"
            }
            "edit.goTo" => {
                add(
                    "Cell, range or defined name",
                    "reference",
                    &self.cell,
                    FieldKind::Text,
                    true,
                );
                "Go To"
            }
            "sheet.rename" => {
                let name = match &self.engine {
                    Engine::Sheets(editor) => editor
                        .session
                        .active()
                        .and_then(|doc| doc.wb.active())
                        .map(|sheet| sheet.name.as_str())
                        .unwrap_or("Sheet"),
                    _ => "Sheet",
                };
                add("Sheet name", "name", name, FieldKind::Text, true);
                "Rename Sheet"
            }
            "sheet.move" => {
                add(
                    "Destination position (starting at 1)",
                    "to",
                    "1",
                    FieldKind::Number,
                    true,
                );
                add("Create a copy", "copy", "false", FieldKind::Toggle, false);
                "Move or Copy Sheet"
            }
            "home.rowHeight" => {
                add("Row height", "height", "20", FieldKind::Number, true);
                "Row Height"
            }
            "home.columnWidth" => {
                add("Column width", "width", "64", FieldKind::Number, true);
                "Column Width"
            }
            "review.newComment" | "review.newNote" | "review.replyComment" => {
                add("Text", "text", "", FieldKind::Text, true);
                add("Author", "author", "", FieldKind::Text, false);
                if command == "review.newNote" {
                    "New Note"
                } else if command == "review.replyComment" {
                    "Reply"
                } else {
                    "New Comment"
                }
            }
            "review.protectSheet" => {
                add(
                    "Password (optional)",
                    "password",
                    "",
                    FieldKind::Password,
                    false,
                );
                for (label, key) in [
                    ("Format cells", "formatCells"),
                    ("Format columns", "formatColumns"),
                    ("Format rows", "formatRows"),
                    ("Insert rows", "insertRows"),
                    ("Insert columns", "insertColumns"),
                    ("Delete rows", "deleteRows"),
                    ("Delete columns", "deleteColumns"),
                    ("Sort", "sort"),
                    ("Use AutoFilter", "autofilter"),
                ] {
                    add(label, key, "false", FieldKind::Toggle, false);
                }
                "Protect Sheet"
            }
            "review.unprotectSheet" => {
                add("Password", "password", "", FieldKind::Password, false);
                "Unprotect Sheet"
            }
            "insert.link" => {
                add(
                    "Address or cell reference",
                    "target",
                    "",
                    FieldKind::Text,
                    true,
                );
                add(
                    "Text to display (optional)",
                    "text",
                    "",
                    FieldKind::Text,
                    false,
                );
                add(
                    "Screen tip (optional)",
                    "tooltip",
                    "",
                    FieldKind::Text,
                    false,
                );
                "Insert Link"
            }
            "formulas.defineName" => {
                add("Name", "name", "", FieldKind::Text, true);
                add(
                    "Refers to (optional)",
                    "refersTo",
                    "",
                    FieldKind::Text,
                    false,
                );
                add("Scope", "scope", "Workbook", FieldKind::Text, true);
                "Define Name"
            }
            "formulas.insertFunction" => {
                add("Function name", "name", "SUM", FieldKind::Text, true);
                "Insert Function"
            }
            "chart.selectData" => {
                add(
                    "Source range",
                    "range",
                    defaults["range"].as_str().unwrap_or(&self.cell),
                    FieldKind::Text,
                    true,
                );
                add(
                    "Series in rows",
                    "byRows",
                    defaults["byRows"].as_str().unwrap_or("false"),
                    FieldKind::Toggle,
                    false,
                );
                "Select Chart Data"
            }
            "chart.set" => {
                add(
                    "Chart title",
                    "title",
                    defaults["title"].as_str().unwrap_or(""),
                    FieldKind::Text,
                    false,
                );
                add(
                    "Horizontal axis title",
                    "xTitle",
                    defaults["xTitle"].as_str().unwrap_or(""),
                    FieldKind::Text,
                    false,
                );
                add(
                    "Vertical axis title",
                    "yTitle",
                    defaults["yTitle"].as_str().unwrap_or(""),
                    FieldKind::Text,
                    false,
                );
                "Chart Titles"
            }
            "shape.setText" => {
                add(
                    "Text",
                    "text",
                    defaults["text"].as_str().unwrap_or(""),
                    FieldKind::Text,
                    false,
                );
                "Edit Shape Text"
            }
            "table.rename" => {
                add("Table name", "name", "", FieldKind::Text, true);
                "Rename Table"
            }
            "automate.runScript" => {
                add("Script name", "name", "", FieldKind::Text, true);
                "Run Script"
            }
            "automate.recordActions" => {
                add(
                    "Save recording as",
                    "name",
                    "Recorded Actions",
                    FieldKind::Text,
                    true,
                );
                params["stop"] = json!(true);
                "Stop Recording"
            }
            _ => {
                self.status = "This action requires a supported Sheets form".into();
                cx.notify();
                return;
            }
        };
        if let Some((kind, id)) = &self.sheet_ui.selected_object {
            if command.starts_with("chart.") && kind == "chart" {
                params["chart"] = json!(id);
            }
            if command == "shape.setText" && kind == "shape" {
                params["id"] = json!(id);
            }
        }
        let subscriptions = fields
            .iter()
            .filter_map(|field| field.input.as_ref())
            .map(|input| {
                cx.subscribe(input, |view, _, _: &Submitted, cx| {
                    view.sheet_dialog_submit(cx)
                })
            })
            .collect();
        self.sheet_ui.menu = None;
        self.sheet_ui.dialog_focus = true;
        self.sheet_ui.dialog = Some(SheetDialog {
            _subscriptions: subscriptions,
            title: title.into(),
            command: command.into(),
            fields,
            params,
            lines: Vec::new(),
            message: String::new(),
        });
        cx.notify();
    }
    pub(super) fn sheet_dialog_submit(&mut self, cx: &mut Context<Self>) {
        let Some(mut dialog) = self.sheet_ui.dialog.take() else {
            return;
        };
        let mut params = dialog.params.clone();
        for field in &dialog.fields {
            let value = match field.kind {
                FieldKind::Toggle => json!(field.value),
                _ => {
                    let text = field
                        .input
                        .as_ref()
                        .map(|input| input.read(cx).text().to_owned())
                        .unwrap_or_default();
                    if field.required && text.trim().is_empty() {
                        dialog.message = format!("Enter {}", field.label.to_lowercase());
                        self.sheet_ui.dialog = Some(dialog);
                        cx.notify();
                        return;
                    }
                    if !field.required
                        && text.is_empty()
                        && field.key != "with"
                        && field.key != "title"
                        && field.key != "xTitle"
                        && field.key != "yTitle"
                        && field.key != "text"
                    {
                        continue;
                    }
                    if matches!(field.kind, FieldKind::Number) {
                        let Ok(number) = text.trim().parse::<f64>() else {
                            dialog.message =
                                format!("Enter a number for {}", field.label.to_lowercase());
                            self.sheet_ui.dialog = Some(dialog);
                            cx.notify();
                            return;
                        };
                        if !number.is_finite() {
                            dialog.message = "Enter a finite number".into();
                            self.sheet_ui.dialog = Some(dialog);
                            cx.notify();
                            return;
                        }
                        if dialog.command == "sheet.move" {
                            json!(number.max(1.) as u64 - 1)
                        } else {
                            json!(number)
                        }
                    } else {
                        json!(text)
                    }
                }
            };
            params[&field.key] = value;
        }
        if !self.sheet_commit_draft(cx) {
            dialog.message = self.status.clone();
            self.sheet_ui.dialog = Some(dialog);
            return;
        }
        match self.execute(&dialog.command, params, cx) {
            Ok(result) => {
                if dialog.command == "edit.find" || dialog.command == "edit.replace" {
                    dialog.message = if dialog.command == "edit.replace" {
                        format!(
                            "Replaced {} matches",
                            result["replaced"].as_u64().unwrap_or(0)
                        )
                    } else if result["found"].as_bool() == Some(false) {
                        "No matching cells".into()
                    } else {
                        "Selection moved to the matching cell".into()
                    };
                    self.sheet_ui.dialog = Some(dialog);
                } else {
                    self.sheet_ui.focus_grid = true;
                }
            }
            Err(error) => {
                dialog.message = error;
                self.sheet_ui.dialog = Some(dialog);
            }
        }
        cx.notify();
    }
    pub(super) fn sheet_info_dialog(&mut self, command: &str, cx: &mut Context<Self>) {
        let result = self.execute(command, json!({}), cx);
        let (title, lines) = match result {
            Err(error) => ("Sheets".to_string(), vec![error]),
            Ok(value) => match command {
                "review.workbookStatistics" => (
                    "Workbook Statistics".into(),
                    vec![
                        format!("Sheets: {}", value["workbook"]["sheets"]),
                        format!("Cells with data: {}", value["workbook"]["cellsWithData"]),
                        format!("Tables: {}", value["workbook"]["tables"]),
                        format!("Charts: {}", value["workbook"]["charts"]),
                        format!("Formulas on this sheet: {}", value["sheet"]["formulas"]),
                        format!("Comments on this sheet: {}", value["sheet"]["comments"]),
                    ],
                ),
                "review.checkAccessibility" => (
                    "Accessibility".into(),
                    value
                        .as_array()
                        .map(|issues| {
                            if issues.is_empty() {
                                vec!["No issues found".into()]
                            } else {
                                issues
                                    .iter()
                                    .map(|issue| {
                                        format!(
                                            "{}: {}",
                                            issue["sheet"].as_str().unwrap_or("Sheet"),
                                            issue["issue"].as_str().unwrap_or("Review this item")
                                        )
                                    })
                                    .collect()
                            }
                        })
                        .unwrap_or_default(),
                ),
                "formulas.nameManager" => (
                    "Name Manager".into(),
                    value
                        .as_array()
                        .map(|names| {
                            names
                                .iter()
                                .map(|name| {
                                    format!(
                                        "{} — {}",
                                        name["name"].as_str().unwrap_or(""),
                                        name["refersTo"].as_str().unwrap_or("")
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                ),
                "automate.allScripts" => (
                    "All Scripts".into(),
                    value
                        .as_array()
                        .map(|scripts| {
                            scripts
                                .iter()
                                .map(|script| {
                                    format!(
                                        "{} — {} actions",
                                        script["name"].as_str().unwrap_or(""),
                                        script["steps"]
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                ),
                _ => ("Sheets".into(), vec!["Completed".into()]),
            },
        };
        self.sheet_ui.dialog = Some(SheetDialog {
            title,
            _subscriptions: Vec::new(),
            command: String::new(),
            fields: Vec::new(),
            params: json!({}),
            lines,
            message: String::new(),
        });
        cx.notify();
    }
    pub(super) fn render_sheet_dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(dialog) = &self.sheet_ui.dialog else {
            return div().into_any_element();
        };
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let mut fields = div()
            .id("sheet-dialog-fields")
            .flex()
            .flex_col()
            .gap(scaled(9.))
            .min_h_0()
            .overflow_y_scroll();
        for (index, field) in dialog.fields.iter().enumerate() {
            if matches!(field.kind, FieldKind::Toggle) {
                fields = fields.child(
                    div()
                        .id(("sheet-dialog-toggle", index))
                        .flex()
                        .items_center()
                        .gap(scaled(8.))
                        .py(scaled(3.))
                        .cursor_pointer()
                        .child(
                            div()
                                .size(scaled(16.))
                                .border_1()
                                .border_color(p.line)
                                .bg(if field.value { p.accent } else { p.surface })
                                .when(field.value, |d| d.child("✓").text_color(p.accent_ink)),
                        )
                        .child(field.label.clone())
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if let Some(dialog) = &mut view.sheet_ui.dialog {
                                if let Some(field) = dialog.fields.get_mut(index) {
                                    field.value = !field.value;
                                }
                            }
                            cx.notify();
                        })),
                );
            } else if let Some(input) = &field.input {
                fields = fields.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(scaled(4.))
                        .child(
                            div()
                                .text_size(scaled(11.))
                                .text_color(p.muted)
                                .child(field.label.clone()),
                        )
                        .child(
                            div()
                                .border_1()
                                .border_color(p.line)
                                .rounded(scaled(4.))
                                .child(input.clone()),
                        ),
                );
            }
        }
        for line in &dialog.lines {
            fields = fields.child(div().text_size(scaled(12.)).child(line.clone()));
        }
        let mut actions = div().flex().justify_end().gap(scaled(8.)).child(
            button(
                "sheet-dialog-cancel",
                if dialog.command.is_empty() {
                    "Close"
                } else {
                    "Cancel"
                },
                p,
                ButtonVariant::Ghost,
            )
            .on_click(cx.listener(|view, _, window, cx| {
                view.sheet_ui.dialog = None;
                window.focus(&view.sheet_ui.focus);
                cx.notify();
            })),
        );
        if !dialog.command.is_empty() {
            actions = actions.child(
                button(
                    "sheet-dialog-apply",
                    if dialog.command == "edit.find" {
                        "Find Next"
                    } else {
                        "Apply"
                    },
                    p,
                    ButtonVariant::Primary,
                )
                .on_click(cx.listener(|view, _, _, cx| view.sheet_dialog_submit(cx))),
            );
        }
        div()
            .id("sheet-dialog-backdrop")
            .occlude()
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    view.sheet_ui.dialog = None;
                    window.focus(&view.sheet_ui.focus);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(black().opacity(0.25))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(scaled(440.))
                    .max_w_full()
                    .max_h_full()
                    .min_h_0()
                    .gap(scaled(14.))
                    .p(scaled(18.))
                    .rounded(scaled(9.))
                    .border_1()
                    .border_color(p.line)
                    .bg(p.surface)
                    .shadow_lg()
                    .child(
                        div()
                            .text_size(scaled(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(dialog.title.clone()),
                    )
                    .child(fields)
                    .when(!dialog.message.is_empty(), |container| {
                        container.child(
                            div()
                                .text_size(scaled(12.))
                                .text_color(p.danger)
                                .child(dialog.message.clone()),
                        )
                    })
                    .child(actions),
            )
            .into_any_element()
    }
}
