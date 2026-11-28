//! Original Writer Field window and its instruction builder.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde::Serialize;
use serde_json::{Value, json};
/// What a field's options are about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Date,
    Number,
    Bookmark,
    Sequence,
    Merge,
    Toc,
    Plain,
}

/// The fields Polymath Writer computes, by category: (name, category, description).
pub const FIELDS: &[(&str, &str, &str)] = &[
    (
        "CREATEDATE",
        "Date and Time",
        "When this document was first created",
    ),
    ("DATE", "Date and Time", "The date it is today"),
    (
        "PRINTDATE",
        "Date and Time",
        "When this document was most recently printed",
    ),
    (
        "SAVEDATE",
        "Date and Time",
        "When this document was most recently saved",
    ),
    ("TIME", "Date and Time", "The time right now"),
    (
        "AUTHOR",
        "Document Information",
        "Who the document properties name as author",
    ),
    (
        "FILENAME",
        "Document Information",
        "Name of the file this document is saved as",
    ),
    (
        "NUMPAGES",
        "Document Information",
        "How many pages the whole document has",
    ),
    (
        "NUMWORDS",
        "Document Information",
        "How many words the document holds",
    ),
    (
        "TITLE",
        "Document Information",
        "Title from the document properties",
    ),
    ("PAGE", "Numbering", "Number of the page the field sits on"),
    (
        "SECTION",
        "Numbering",
        "Number of the section the field sits in",
    ),
    (
        "SECTIONPAGES",
        "Numbering",
        "How many pages this section has",
    ),
    ("SEQ", "Numbering", "A numbered sequence (figures, tables…)"),
    (
        "PAGEREF",
        "Links and References",
        "Page on which a bookmarked passage falls",
    ),
    (
        "REF",
        "Links and References",
        "Copy of the text a bookmark marks",
    ),
    ("TOC", "Index and Tables", "A table of contents"),
    ("MERGEFIELD", "Mail Merge", "A mail merge field"),
];

/// The categories, in list order ("(All)" first).
pub const FIELD_CATEGORIES: &[&str] = &[
    "(All)",
    "Date and Time",
    "Document Information",
    "Links and References",
    "Index and Tables",
    "Mail Merge",
    "Numbering",
];

/// Date and time pictures for the `\@` switch.
pub const DATE_FORMATS: &[&str] = &[
    "M/d/yyyy",
    "dddd, MMMM d, yyyy",
    "MMMM d, yyyy",
    "M/d/yy",
    "yyyy-MM-dd",
    "d-MMM-yy",
    "M.d.yyyy",
    "d MMMM yyyy",
    "MMMM yy",
    "MMM-yy",
    "M/d/yyyy h:mm am/pm",
    "M/d/yyyy h:mm:ss am/pm",
    "h:mm am/pm",
    "h:mm:ss am/pm",
    "HH:mm",
    "HH:mm:ss",
];

/// Number formats for the `\*` switch: (switch value, example).
pub const NUMBER_FORMATS: &[(&str, &str)] = &[
    ("", "(none)"),
    ("Arabic", "1, 2, 3, …"),
    ("alphabetic", "a, b, c, …"),
    ("ALPHABETIC", "A, B, C, …"),
    ("roman", "i, ii, iii, …"),
    ("ROMAN", "I, II, III, …"),
    ("Ordinal", "1st, 2nd, 3rd, …"),
    ("CardText", "One, Two, Three, …"),
    ("OrdText", "First, Second, Third, …"),
];

pub fn field_kind(name: &str) -> FieldKind {
    match name {
        "DATE" | "TIME" | "CREATEDATE" | "SAVEDATE" | "PRINTDATE" => FieldKind::Date,
        "PAGE" | "NUMPAGES" | "SECTION" | "SECTIONPAGES" | "NUMWORDS" => FieldKind::Number,
        "REF" | "PAGEREF" => FieldKind::Bookmark,
        "SEQ" => FieldKind::Sequence,
        "MERGEFIELD" => FieldKind::Merge,
        "TOC" => FieldKind::Toc,
        _ => FieldKind::Plain,
    }
}

/// The Field dialog: a field by category, its options, and the field code it makes (or the code
/// typed directly with Field Codes on).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldForm {
    pub category: String,
    pub name: String,
    /// `\@` picture for date fields.
    pub date_format: String,
    /// `\*` value for number fields (empty = none).
    pub number_format: String,
    /// Bookmark (REF, PAGEREF), sequence name (SEQ) or merge field (MERGEFIELD).
    pub target: String,
    /// Keep the formatting applied to the result when it updates (`\* MERGEFORMAT`).
    pub preserve: bool,
    /// Field Codes: type the code directly.
    pub codes: bool,
    pub code: String,
    #[serde(skip)]
    bookmarks: Vec<String>,
    #[serde(skip)]
    merge_fields: Vec<String>,
}

impl FieldForm {
    pub fn new(session: &wordcraft_engine::Session) -> FieldForm {
        let mut bookmarks: Vec<String> = session
            .doc
            .bookmarks()
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| !n.starts_with('_'))
            .collect();
        bookmarks.sort();
        bookmarks.dedup();
        let mut f = FieldForm {
            category: FIELD_CATEGORIES
                .first()
                .copied()
                .unwrap_or("(All)")
                .to_string(),
            name: "DATE".into(),
            date_format: DATE_FORMATS
                .first()
                .copied()
                .unwrap_or("M/d/yyyy")
                .to_string(),
            number_format: String::new(),
            target: String::new(),
            preserve: true,
            codes: false,
            code: String::new(),
            bookmarks,
            merge_fields: session.merge.headers.clone(),
        };
        f.select("DATE");
        f
    }

    /// Choose a field: its options start from sensible defaults.
    pub fn select(&mut self, name: &str) {
        self.name = name.to_string();
        self.number_format.clear();
        self.target = match field_kind(name) {
            FieldKind::Bookmark => self.bookmarks.first().cloned().unwrap_or_default(),
            FieldKind::Sequence => "Figure".into(),
            FieldKind::Merge => self.merge_fields.first().cloned().unwrap_or_default(),
            _ => String::new(),
        };
        if field_kind(name) == FieldKind::Date {
            self.date_format = if name == "TIME" {
                "h:mm am/pm"
            } else {
                "M/d/yyyy"
            }
            .into();
        }
        self.code = self.instruction();
    }

    /// The field code the options make.
    pub fn instruction(&self) -> String {
        let mut s = self.name.clone();
        let target = self.target.trim();
        match field_kind(&self.name) {
            FieldKind::Date if !self.date_format.trim().is_empty() => s.push_str(&format!(
                " \\@ \"{}\"",
                self.date_format.trim().replace('"', "")
            )),
            FieldKind::Bookmark if !target.is_empty() => s.push_str(&format!(
                " {} \\h",
                target.split_whitespace().collect::<Vec<_>>().join("_")
            )),
            FieldKind::Sequence => s.push_str(&format!(
                " {}",
                if target.is_empty() {
                    "Figure".to_string()
                } else {
                    target.split_whitespace().collect::<Vec<_>>().join("_")
                }
            )),
            FieldKind::Merge if !target.is_empty() => {
                if target.contains(char::is_whitespace) {
                    s.push_str(&format!(" \"{}\"", target.replace('"', "")));
                } else {
                    s.push_str(&format!(" {target}"));
                }
            }
            FieldKind::Toc => s.push_str(" \\o \"1-3\" \\h \\z \\u"),
            _ => {}
        }
        if matches!(
            field_kind(&self.name),
            FieldKind::Number | FieldKind::Sequence
        ) && !self.number_format.is_empty()
        {
            s.push_str(&format!(" \\* {}", self.number_format));
        }
        if self.preserve && field_kind(&self.name) != FieldKind::Toc {
            s.push_str(" \\* MERGEFORMAT");
        }
        s
    }

    /// The code to insert: typed (Field Codes) or built from the options.
    pub fn final_code(&self) -> String {
        if self.codes {
            self.code.trim().to_string()
        } else {
            self.instruction()
        }
    }

    /// The `insert.field` parameters (a merge field shows «name» until merged).
    pub fn params(&self) -> Option<Value> {
        let code = self.final_code();
        if code.is_empty() || code.len() > 4096 {
            return None;
        }
        let name = wordcraft_engine::layout::fields::field_name(&code);
        Some(if name == "MERGEFIELD" {
            json!({"instr": code, "result": format!("«{}»", merge_field_name(&code))})
        } else {
            json!({"instr": code})
        })
    }
}

/// The merge field a `MERGEFIELD` code names (quoted names may hold spaces).
fn merge_field_name(code: &str) -> String {
    let rest = code
        .trim_start()
        .split_once(char::is_whitespace)
        .map(|x| x.1.trim_start())
        .unwrap_or("");
    match rest.strip_prefix('"') {
        Some(q) => q.split('"').next().unwrap_or("").to_string(),
        None => rest.split_whitespace().next().unwrap_or("").to_string(),
    }
}

pub(super) struct FieldDialog {
    form: FieldForm,
    inputs: [Entity<TextInput>; 3], // date picture, target, raw field code
    menu: Option<u8>,               // category, number format, bookmark
    error: String,
}
impl FieldDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for input in &self.inputs {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    fn refresh(&mut self, cx: &mut App) {
        for (input, value) in
            self.inputs
                .iter()
                .zip([&self.form.date_format, &self.form.target, &self.form.code])
        {
            input.update(cx, |input, cx| {
                input.set_text(value, cx);
                input.clear_history();
            });
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let form = FieldForm::new(&editor.session);
        let inputs = [&form.date_format, &form.target, &form.code]
            .map(|value| cx.new(|cx| TextInput::new(value, self.dark, cx)));
        inputs[2].update(cx, |input, cx| input.set_multiline(true, cx));
        self.writer_form_subscriptions.clear();
        for (index, input) in inputs.iter().enumerate() {
            self.writer_form_subscriptions.push(cx.subscribe(
                input,
                move |this, input, _: &Changed, cx| {
                    let text = input.read(cx).text().to_owned();
                    if let Some(WriterPopup::Field(dialog)) = &mut this.writer_popup {
                        match index {
                            0 => dialog.form.date_format = text,
                            1 => dialog.form.target = text,
                            _ => dialog.form.code = text,
                        };
                        dialog.error.clear();
                    }
                    cx.notify();
                },
            ));
            self.writer_form_subscriptions.push(
                cx.subscribe(input, |this, _, _: &Submitted, cx| {
                    this.writer_apply_field(cx)
                }),
            );
        }
        window.focus(&inputs[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Field(FieldDialog {
            form,
            inputs,
            menu: None,
            error: String::new(),
        }));
        cx.notify();
    }
    fn writer_apply_field(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Field(dialog)) = &self.writer_popup else {
            return;
        };
        let result = dialog
            .form
            .params()
            .ok_or_else(|| "Enter a field code between 1 and 4096 characters.".to_string())
            .and_then(|params| self.execute("insert.field", params, cx));
        match result {
            Ok(_) => {
                self.writer_popup = None;
                self.writer_form_subscriptions.clear();
                self.writer_popup_refocus = true;
            }
            Err(error) => {
                if let Some(WriterPopup::Field(dialog)) = &mut self.writer_popup {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    fn writer_field_choice(&mut self, kind: u8, value: &str, cx: &mut Context<Self>) {
        if let Some(WriterPopup::Field(dialog)) = &mut self.writer_popup {
            match kind {
                0 => dialog.form.category = value.into(),
                1 => dialog.form.number_format = value.into(),
                2 => dialog.form.target = value.into(),
                3 => dialog.form.select(value),
                _ => dialog.form.date_format = value.into(),
            };
            dialog.menu = None;
            dialog.error.clear();
            dialog.refresh(cx);
        }
        cx.notify();
    }
    fn writer_field_menu(
        &self,
        id: &'static str,
        label: String,
        kind: u8,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        button(id, format!("{label} ▾"), p, ButtonVariant::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(WriterPopup::Field(dialog)) = &mut this.writer_popup {
                    dialog.menu = if dialog.menu == Some(kind) {
                        None
                    } else {
                        Some(kind)
                    };
                }
                cx.notify();
            }))
            .into_any_element()
    }
    pub(super) fn writer_field_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Field(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let form = &dialog.form;
        let mut left = div()
            .w(scaled(200.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(scaled(5.))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Pick a field from the list"),
            )
            .child("Categories:")
            .child(self.writer_field_menu("field-category", form.category.clone(), 0, p, cx));
        if dialog.menu == Some(0) {
            let mut choices = div()
                .id("field-categories")
                .w_full()
                .max_h(scaled(150.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .border_1()
                .border_color(p.line);
            for (index, category) in FIELD_CATEGORIES.iter().enumerate() {
                choices =
                    choices.child(
                        button(
                            ("field-category-choice", index),
                            *category,
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.writer_field_choice(0, category, cx)
                        })),
                    );
            }
            left = left.child(choices);
        }
        let mut names = div()
            .id("field-names")
            .w_full()
            .h(scaled(230.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .border_1()
            .border_color(p.line);
        for (index, (name, category, _)) in FIELDS.iter().enumerate() {
            if form.category == "(All)" || form.category == *category {
                names = names.child(
                    button(
                        ("field-name", index),
                        *name,
                        p,
                        if form.name == *name {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.writer_field_choice(3, name, cx)),
                    ),
                );
            }
        }
        left = left.child("Field names:").child(names);
        let mut right = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(scaled(6.))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Field properties"),
            );
        if let Some((_, _, description)) = FIELDS.iter().find(|(name, _, _)| *name == form.name) {
            right = right.child(
                div()
                    .text_color(p.muted)
                    .child(format!("Description: {description}")),
            );
        }
        if form.codes {
            right =
                right
                    .child("Field codes:")
                    .child(
                        div()
                            .w_full()
                            .h(scaled(100.))
                            .child(dialog.inputs[2].clone()),
                    )
                    .child(div().text_color(p.muted).child(
                        "Type the field's name and its switches, for example PAGE \\* roman.",
                    ));
        } else {
            match field_kind(&form.name) {
                FieldKind::Date => {
                    right = right.child("Date formats:").child(dialog.inputs[0].clone());
                    let mut list = div()
                        .id("field-date-formats")
                        .w_full()
                        .h(scaled(170.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .border_1()
                        .border_color(p.line);
                    for (index, picture) in DATE_FORMATS.iter().enumerate() {
                        list = list.child(
                            button(
                                ("field-date", index),
                                wordcraft_engine::cmd::insert::format_date(picture),
                                p,
                                if form.date_format == *picture {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.writer_field_choice(4, picture, cx),
                            )),
                        );
                    }
                    right = right.child(list);
                }
                FieldKind::Number | FieldKind::Sequence => {
                    if field_kind(&form.name) == FieldKind::Sequence {
                        right = right
                            .child("Sequence name:")
                            .child(dialog.inputs[1].clone());
                    }
                    let shown = NUMBER_FORMATS
                        .iter()
                        .find(|(value, _)| *value == form.number_format)
                        .map(|(_, label)| *label)
                        .unwrap_or("(none)");
                    right = right.child("Format:").child(self.writer_field_menu(
                        "field-number-format",
                        shown.into(),
                        1,
                        p,
                        cx,
                    ));
                    if dialog.menu == Some(1) {
                        let mut list = div()
                            .id("field-number-formats")
                            .w_full()
                            .max_h(scaled(200.))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col();
                        for (index, (value, label)) in NUMBER_FORMATS.iter().enumerate() {
                            list = list.child(
                                button(("field-number", index), *label, p, ButtonVariant::Ghost)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.writer_field_choice(1, value, cx)
                                    })),
                            );
                        }
                        right = right.child(list);
                    }
                }
                FieldKind::Bookmark => {
                    right = right.child("Bookmark name:");
                    if form.bookmarks.is_empty() {
                        right = right.child(dialog.inputs[1].clone()).child(
                            div()
                                .text_color(p.muted)
                                .child("The document has no bookmarks yet."),
                        );
                    } else {
                        right = right.child(self.writer_field_menu(
                            "field-bookmark",
                            form.target.clone(),
                            2,
                            p,
                            cx,
                        ));
                        if dialog.menu == Some(2) {
                            let mut list = div()
                                .id("field-bookmarks")
                                .w_full()
                                .max_h(scaled(200.))
                                .overflow_y_scroll()
                                .flex()
                                .flex_col();
                            for (index, name) in form.bookmarks.iter().enumerate() {
                                let name = name.clone();
                                list = list.child(
                                    button(
                                        ("field-bookmark-choice", index),
                                        name.clone(),
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.writer_field_choice(2, &name, cx)
                                        },
                                    )),
                                );
                            }
                            right = right.child(list);
                        }
                    }
                }
                FieldKind::Merge => {
                    right = right.child("Field name:").child(dialog.inputs[1].clone());
                    let mut choices = div().w_full().flex().flex_wrap().gap(scaled(4.));
                    for (index, name) in form.merge_fields.iter().enumerate() {
                        let name = name.clone();
                        choices = choices.child(
                            button(
                                ("field-merge-name", index),
                                name.clone(),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.writer_field_choice(2, &name, cx),
                            )),
                        );
                    }
                    right = right.child(choices);
                }
                FieldKind::Toc | FieldKind::Plain => {
                    right = right.child(
                        div()
                            .text_color(p.muted)
                            .child("This field has no options."),
                    )
                }
            }
            right = right.child(
                button(
                    "field-preserve",
                    format!(
                        "{} Preserve formatting during updates",
                        if form.preserve { "☑" } else { "☐" }
                    ),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(WriterPopup::Field(dialog)) = &mut this.writer_popup {
                        dialog.form.preserve = !dialog.form.preserve;
                    }
                    cx.notify();
                })),
            );
        }
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap(scaled(14.))
                    .child(left)
                    .child(right),
            )
            .child(
                div()
                    .w_full()
                    .child(format!("Field code: {}", form.final_code())),
            )
            .child(
                button(
                    "field-code-toggle",
                    if form.codes {
                        "Hide Codes"
                    } else {
                        "Field Codes"
                    },
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(WriterPopup::Field(dialog)) = &mut this.writer_popup {
                        if !dialog.form.codes {
                            dialog.form.code = dialog.form.instruction();
                        }
                        dialog.form.codes = !dialog.form.codes;
                        dialog.refresh(cx);
                        if dialog.form.codes {
                            window.focus(&dialog.inputs[2].focus_handle(cx));
                        }
                    }
                    cx.notify();
                })),
            );
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.danger).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("field-ok", "OK", p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.writer_apply_field(cx))),
                )
                .child(
                    button("field-cancel", "Cancel", p, ButtonVariant::Secondary).on_click(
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
    use super::FieldForm;
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn original_field_options_build_instructions_and_raw_codes_override_them() {
        let session = Session::new(Document::from_text("one"));
        let mut form = FieldForm::new(&session);
        assert_eq!(form.instruction(), r#"DATE \@ "M/d/yyyy" \* MERGEFORMAT"#);
        form.date_format = "yyyy-MM-dd".into();
        form.preserve = false;
        assert_eq!(form.instruction(), r#"DATE \@ "yyyy-MM-dd""#);
        form.select("PAGE");
        form.number_format = "roman".into();
        assert_eq!(form.final_code(), r"PAGE \* roman");
        form.select("REF");
        form.target = "chapter intro".into();
        assert_eq!(form.final_code(), r"REF chapter_intro \h");
        form.select("MERGEFIELD");
        form.target = "First Name".into();
        assert_eq!(
            form.params().unwrap(),
            serde_json::json!({"instr":r#"MERGEFIELD "First Name""#,"result":"«First Name»"})
        );
        form.codes = true;
        form.code = r"NUMPAGES \* Arabic".into();
        assert_eq!(form.final_code(), r"NUMPAGES \* Arabic");
        form.code = " ".into();
        assert!(form.params().is_none());
        form.code = "X".repeat(4097);
        assert!(form.params().is_none());
    }
    #[test]
    fn field_insert_and_undo_are_a_single_engine_transaction() {
        let mut session = Session::new(Document::from_text("one"));
        let before = serde_json::to_value(&session.doc).unwrap();
        let mut form = FieldForm::new(&session);
        form.select("PAGE");
        form.number_format = "roman".into();
        let depth = session.undo_depth();
        session
            .run("insert.field", &form.params().unwrap())
            .unwrap();
        assert_eq!(session.undo_depth(), depth + 1);
        assert_ne!(serde_json::to_value(&session.doc).unwrap(), before);
        session.run("edit.undo", &serde_json::json!({})).unwrap();
        assert_eq!(serde_json::to_value(&session.doc).unwrap(), before);
    }
}
