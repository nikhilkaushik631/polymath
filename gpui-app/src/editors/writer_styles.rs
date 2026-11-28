//! Original Writer Manage, Create and Modify Style windows.
use super::{EditorView, Engine, writer_controls::WriterPopup, writer_style_preview::StylePreview};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use wordcraft_engine::{
    Session,
    doc::{CharProps, ParaProps, Rgb, StyleKind, TextColor},
};

struct StyleForm {
    id: String,
    values: [String; 6], // name, font, size, color, paragraph space before/after
    bold: bool,
    italic: bool,
}
impl StyleForm {
    fn read(session: &Session, id: &str) -> Option<Self> {
        let style = session.doc.styles.get(id)?;
        let character = session.doc.styles.resolve_char(
            if style.kind == StyleKind::Paragraph {
                Some(id)
            } else {
                None
            },
            &CharProps {
                style: if style.kind == StyleKind::Character {
                    Some(id.into())
                } else {
                    None
                },
                ..Default::default()
            },
        );
        let paragraph = session.doc.styles.resolve_para(&ParaProps {
            style: Some(id.into()),
            ..Default::default()
        });
        Some(Self {
            id: id.into(),
            values: [
                style.name.clone(),
                character.font,
                character.size.to_string(),
                match character.color {
                    TextColor::Auto => "auto".into(),
                    TextColor::Rgb(color) => color.hex(),
                },
                paragraph.space_before.to_string(),
                paragraph.space_after.to_string(),
            ],
            bold: character.bold,
            italic: character.italic,
        })
    }
    fn params(&self) -> Result<Value, String> {
        let [name, font, size, color, before, after] = self.values.each_ref().map(String::as_str);
        if name.trim().is_empty() {
            return Err("Enter a style name.".into());
        }
        let number = |value: &str, min: f32, max: f32, label: &str| {
            value
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|number| number.is_finite() && (min..=max).contains(number))
                .ok_or_else(|| format!("Enter {label} between {min} and {max} points."))
        };
        let size = number(size, 1., 1638., "a font size")?;
        let before = number(before, 0., 1584., "space before")?;
        let after = number(after, 0., 1584., "space after")?;
        let color = if color.trim().eq_ignore_ascii_case("auto") {
            TextColor::Auto
        } else {
            TextColor::Rgb(Rgb::parse(color).ok_or("Enter a hex color or auto.")?)
        };
        Ok(
            json!({"style":self.id,"name":name.trim(),"chr":{"font":font,"size":size,"bold":self.bold,"italic":self.italic,"color":color},"para":{"spaceBefore":before,"spaceAfter":after}}),
        )
    }
}

fn style_description(style: &Value) -> String {
    let format = style.get("format").cloned().unwrap_or_default();
    let mut parts = vec![
        match style.get("type").and_then(Value::as_str) {
            Some("character") => "Character style",
            Some("linked") => "Linked style (paragraph and character)",
            Some("table") => "Table style",
            _ => "Paragraph style",
        }
        .to_string(),
    ];
    if style.get("builtIn").and_then(Value::as_bool) == Some(true) {
        parts.push("Built-in style".into());
    }
    if let Some(font) = format.get("font").and_then(Value::as_str) {
        parts.push(format!("Font: {font}"));
    }
    if let Some(size) = format.get("size").and_then(Value::as_f64) {
        parts.push(format!("{} pt", (size * 10.).round() / 10.));
    }
    for (key, label) in [("bold", "Bold"), ("italic", "Italic")] {
        if format.get(key).and_then(Value::as_bool) == Some(true) {
            parts.push(label.into());
        }
    }
    if let Some(color) = format.get("color").and_then(Value::as_str) {
        parts.push(format!("Color: #{color}"));
    }
    for (key, label) in [
        ("spaceBefore", "Space before"),
        ("spaceAfter", "Space after"),
    ] {
        if let Some(value) = format.get(key).and_then(Value::as_f64) {
            parts.push(format!("{label}: {} pt", (value * 10.).round() / 10.));
        }
    }
    if let Some(base) = style.get("basedOn").and_then(Value::as_str) {
        parts.push(format!("Based on: {base}"));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::StyleForm;
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn modify_style_form_updates_one_retained_style_and_undo_restores_definition() {
        let mut session = Session::new(Document::from_text("Styled paragraph"));
        let result = session
            .run(
                "styles.create",
                &json!({"name":"Native Style","basedOn":"Normal"}),
            )
            .unwrap();
        let id = result["id"].as_str().unwrap();
        let mut form = StyleForm::read(&session, id).unwrap();
        let before = serde_json::to_value(&session.doc.styles).unwrap();
        form.values = [
            "Modified Native Style".into(),
            "Aptos".into(),
            "18".into(),
            "#276FAB".into(),
            "6".into(),
            "12".into(),
        ];
        form.bold = true;
        let depth = session.undo_depth();
        session
            .run("styles.modify", &form.params().unwrap())
            .unwrap();
        let changed = StyleForm::read(&session, &form.id).unwrap();
        assert_eq!(changed.values[0], "Modified Native Style");
        assert_eq!(changed.values[2], "18");
        assert!(changed.bold);
        assert_eq!(session.undo_depth(), depth + 1);
        session.run("edit.undo", &json!({})).unwrap();
        assert_eq!(serde_json::to_value(&session.doc.styles).unwrap(), before);
    }
    #[test]
    fn style_form_rejects_nonfinite_sizes_and_preserves_explicit_auto_color() {
        let session = Session::new(Document::from_text(""));
        let mut form = StyleForm::read(&session, "Normal").unwrap();
        form.values[3] = "auto".into();
        assert_eq!(form.params().unwrap()["chr"]["color"], json!("Auto"));
        form.values[2] = "NaN".into();
        assert!(form.params().is_err());
        form.values[2] = "18".into();
        form.values[4] = "-1".into();
        assert!(form.params().is_err());
    }
}

pub(super) enum StylesDialog {
    Manage {
        list: Vec<Value>,
        selected: String,
        alphabetical: bool,
        sort_menu: bool,
        preview: Option<Entity<StylePreview>>,
        scroll: ScrollHandle,
        reveal: std::rc::Rc<std::cell::Cell<bool>>,
    },
    Create {
        inputs: [Entity<TextInput>; 2],
        back: bool,
        error: String,
    },
    Modify {
        id: String,
        inputs: [Entity<TextInput>; 6],
        bold: bool,
        italic: bool,
        back: bool,
        error: String,
    },
}
impl StylesDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        let fields: &[Entity<TextInput>] = match self {
            Self::Create { inputs, .. } => inputs,
            Self::Modify { inputs, .. } => inputs,
            Self::Manage { .. } => &[],
        };
        for field in fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_styles(
        &mut self,
        selected: String,
        alphabetical: bool,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let list = wordcraft_engine::cmd::para::manage_list(&editor.session, alphabetical)
            .as_array()
            .cloned()
            .unwrap_or_default();
        let selected = if list
            .iter()
            .any(|item| item["id"].as_str() == Some(&selected))
        {
            selected
        } else {
            list.first()
                .and_then(|item| item["id"].as_str())
                .unwrap_or("")
                .into()
        };
        let preview = list
            .iter()
            .find(|item| item["id"].as_str() == Some(&selected))
            .map(|item| {
                let document = editor.session.doc.clone();
                let id = selected.clone();
                let kind = item["type"].as_str().unwrap_or("paragraph").to_owned();
                cx.new(|cx| StylePreview::new(document, id, kind, false, cx))
            });
        let scroll = ScrollHandle::new();
        self.writer_form_subscriptions.clear();
        self.writer_popup_refocus = true;
        self.writer_popup = Some(WriterPopup::Styles(StylesDialog::Manage {
            list,
            selected,
            alphabetical,
            sort_menu: false,
            preview,
            scroll,
            reveal: std::rc::Rc::new(std::cell::Cell::new(true)),
        }));
        cx.notify();
    }
    pub(super) fn writer_open_new_style(
        &mut self,
        based_on: String,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let inputs = ["Style1", based_on.as_str()]
            .map(|text| cx.new(|cx| TextInput::new(text, self.dark, cx)));
        self.writer_style_subscriptions(&inputs, cx);
        window.focus(&inputs[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Styles(StylesDialog::Create {
            inputs,
            back,
            error: String::new(),
        }));
        cx.notify();
    }
    pub(super) fn writer_open_modify_style(
        &mut self,
        id: &str,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(form) = StyleForm::read(&editor.session, id) else {
            return;
        };
        let inputs = form
            .values
            .each_ref()
            .map(|text| cx.new(|cx| TextInput::new(text, self.dark, cx)));
        self.writer_style_subscriptions(&inputs, cx);
        window.focus(&inputs[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Styles(StylesDialog::Modify {
            id: form.id,
            inputs,
            bold: form.bold,
            italic: form.italic,
            back,
            error: String::new(),
        }));
        cx.notify();
    }
    fn writer_style_subscriptions(&mut self, inputs: &[Entity<TextInput>], cx: &mut Context<Self>) {
        self.writer_form_subscriptions.clear();
        for input in inputs {
            self.writer_form_subscriptions
                .push(cx.subscribe(input, |this, _, _: &Changed, cx| {
                    if let Some(WriterPopup::Styles(
                        StylesDialog::Create { error, .. } | StylesDialog::Modify { error, .. },
                    )) = &mut this.writer_popup
                    {
                        error.clear();
                    }
                    cx.notify();
                }));
            self.writer_form_subscriptions.push(
                cx.subscribe(input, |this, _, _: &Submitted, cx| {
                    this.writer_apply_style(cx)
                }),
            );
        }
    }
    fn writer_apply_style(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Styles(dialog)) = &self.writer_popup else {
            return;
        };
        let (back, old_id, command, params) = match dialog {
            StylesDialog::Create { inputs, back, .. } => {
                let name = inputs[0].read(cx).text().trim();
                let base = inputs[1].read(cx).text().trim();
                (
                    *back,
                    String::new(),
                    "styles.create",
                    if name.is_empty() {
                        Err("Enter a style name.".into())
                    } else {
                        Ok(json!({"name":name,"basedOn":base}))
                    },
                )
            }
            StylesDialog::Modify {
                id,
                inputs,
                bold,
                italic,
                back,
                ..
            } => {
                let form = StyleForm {
                    id: id.clone(),
                    values: inputs
                        .each_ref()
                        .map(|input| input.read(cx).text().to_owned()),
                    bold: *bold,
                    italic: *italic,
                };
                (*back, id.clone(), "styles.modify", form.params())
            }
            _ => return,
        };
        match params.and_then(|params| self.execute(command, params, cx)) {
            Ok(result) => {
                if back {
                    self.writer_open_styles(
                        result["id"].as_str().unwrap_or(&old_id).into(),
                        false,
                        cx,
                    );
                } else {
                    self.writer_popup = None;
                    self.writer_form_subscriptions.clear();
                    self.writer_popup_refocus = true;
                }
            }
            Err(message) => {
                if let Some(WriterPopup::Styles(
                    StylesDialog::Create { error, .. } | StylesDialog::Modify { error, .. },
                )) = &mut self.writer_popup
                {
                    *error = message;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn writer_cancel_style(&mut self, cx: &mut Context<Self>) {
        let state = match &self.writer_popup {
            Some(WriterPopup::Styles(StylesDialog::Create { back, .. })) => (*back, String::new()),
            Some(WriterPopup::Styles(StylesDialog::Modify { id, back, .. })) => (*back, id.clone()),
            _ => (false, String::new()),
        };
        if state.0 {
            self.writer_open_styles(state.1, false, cx);
        } else {
            self.writer_popup = None;
            self.writer_form_subscriptions.clear();
            self.writer_popup_refocus = true;
            cx.notify();
        }
    }
    fn writer_style_manager_command(
        &mut self,
        command: &str,
        params: Value,
        cx: &mut Context<Self>,
    ) {
        let (selected, alphabetical) = match &self.writer_popup {
            Some(WriterPopup::Styles(StylesDialog::Manage {
                selected,
                alphabetical,
                ..
            })) => (selected.clone(), *alphabetical),
            _ => return,
        };
        if self.execute(command, params, cx).is_ok() {
            self.writer_open_styles(selected, alphabetical, cx);
        }
    }
    pub(super) fn writer_styles_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Styles(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.));
        match dialog {
            StylesDialog::Create { inputs, error, .. } => {
                for (index, label) in ["Name:", "Style based on:"].iter().enumerate() {
                    body = body.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(scaled(8.))
                            .child(div().w(scaled(140.)).flex_shrink_0().child(*label))
                            .child(div().min_w_0().flex_1().child(inputs[index].clone())),
                    );
                }
                body = body.child(
                    div()
                        .text_color(p.muted)
                        .child("The new style takes the formatting of the current paragraph."),
                );
                if !error.is_empty() {
                    body = body.child(div().text_color(p.danger).child(error.clone()));
                }
            }
            StylesDialog::Modify {
                inputs,
                bold,
                italic,
                error,
                ..
            } => {
                for (index, label) in ["Name:", "Font:", "Size:", "Color:"].iter().enumerate() {
                    body = body.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(scaled(8.))
                            .child(div().w(scaled(140.)).flex_shrink_0().child(*label))
                            .child(div().min_w_0().flex_1().child(inputs[index].clone())),
                    );
                }
                body = body.child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(scaled(8.))
                        .child(
                            div()
                                .w(scaled(140.))
                                .flex_shrink_0()
                                .child("Space before/after:"),
                        )
                        .child(div().flex_1().min_w_0().child(inputs[4].clone()))
                        .child(div().flex_1().min_w_0().child(inputs[5].clone())),
                );
                let mut toggles = div().flex().gap(scaled(8.));
                for (index, label, value) in [(0, "Bold", *bold), (1, "Italic", *italic)] {
                    toggles = toggles.child(
                        button(
                            ("style-effect", index as usize),
                            format!("{} {label}", if value { "☑" } else { "☐" }),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(WriterPopup::Styles(StylesDialog::Modify {
                                bold,
                                italic,
                                ..
                            })) = &mut this.writer_popup
                            {
                                if index == 0 {
                                    *bold = !*bold;
                                } else {
                                    *italic = !*italic;
                                }
                            }
                            cx.notify();
                        })),
                    );
                }
                body = body.child(toggles);
                if !error.is_empty() {
                    body = body.child(div().text_color(p.danger).child(error.clone()));
                }
            }
            StylesDialog::Manage {
                list,
                selected,
                alphabetical,
                sort_menu,
                preview,
                scroll,
                reveal,
            } => {
                body = body.child(
                    div()
                        .flex()
                        .gap(scaled(8.))
                        .items_center()
                        .child("Sort order:")
                        .child(
                            button(
                                "style-sort",
                                if *alphabetical {
                                    "Alphabetical ▾"
                                } else {
                                    "As Recommended ▾"
                                },
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(WriterPopup::Styles(StylesDialog::Manage {
                                    sort_menu,
                                    ..
                                })) = &mut this.writer_popup
                                {
                                    *sort_menu = !*sort_menu;
                                }
                                cx.notify();
                            })),
                        ),
                );
                if *sort_menu {
                    for (index, label) in ["As Recommended", "Alphabetical"].iter().enumerate() {
                        let selected = selected.clone();
                        body = body.child(
                            button(
                                ("style-sort-choice", index),
                                *label,
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.writer_open_styles(selected.clone(), index == 1, cx)
                                },
                            )),
                        );
                    }
                }
                let selected_index = list
                    .iter()
                    .position(|item| item["id"].as_str() == Some(selected.as_str()));
                let reveal = reveal.clone();
                let reveal_scroll = scroll.clone();
                let owner = cx.weak_entity();
                let mut rows = div()
                    .on_children_prepainted(move |_, window, _| {
                        // GPUI consumes FirstVisible requests before a new handle knows its
                        // overflow/bounds. Queue exactly once after that geometry is initialized.
                        if reveal.replace(false)
                            && let Some(index) = selected_index
                        {
                            reveal_scroll.scroll_to_item(index);
                            let owner = owner.clone();
                            window.on_next_frame(move |_, cx| {
                                let _ = owner.update(cx, |_, cx| cx.notify());
                            });
                        }
                    })
                    .id("manage-style-list")
                    .w_full()
                    .h(scaled(200.))
                    .track_scroll(scroll)
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(p.line);
                for (index, item) in list.iter().enumerate() {
                    let id = item["id"].as_str().unwrap_or("").to_owned();
                    let keyboard_id = id.clone();
                    let name = item["name"].as_str().unwrap_or("");
                    let hidden = item["hidden"].as_bool().unwrap_or(false);
                    let alphabet = *alphabetical;
                    let glyph = match item["type"].as_str() {
                        Some("character") => "a",
                        Some("linked") => "¶a",
                        Some("table") => "⊞",
                        _ => "¶",
                    };
                    rows = rows.child(
                        button(
                            ("manage-style", index),
                            format!("{glyph}  {name}"),
                            p,
                            if id == *selected {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .when(hidden && id != *selected, |row| row.text_color(p.muted))
                        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                            if event.is_keyboard() {
                                this.writer_open_styles(keyboard_id.clone(), alphabet, cx);
                                this.writer_popup_refocus = false;
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                if event.click_count == 2 {
                                    this.writer_open_modify_style(&id, true, window, cx);
                                } else {
                                    this.writer_open_styles(id.clone(), alphabet, cx);
                                }
                            }),
                        ),
                    );
                }
                body = body.child(rows);
                if let Some(preview) = preview {
                    body = body.child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .border_1()
                            .border_color(p.line)
                            .child(preview.clone()),
                    );
                }
                if let Some(item) = list
                    .iter()
                    .find(|item| item["id"].as_str() == Some(selected))
                {
                    body = body.child(div().text_color(p.muted).child(style_description(item)));
                    for (key, label) in [
                        ("inGallery", "Show in the Styles gallery"),
                        ("hidden", "Hide from style lists"),
                    ] {
                        if key == "inGallery" && item["type"].as_str() == Some("table") {
                            continue;
                        }
                        let active = item[key].as_bool().unwrap_or(false);
                        let id = selected.clone();
                        body = body.child(
                            button(
                                (
                                    "style-visibility",
                                    if key == "inGallery" { 0usize } else { 1usize },
                                ),
                                format!("{} {label}", if active { "☑" } else { "☐" }),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let params = if key == "inGallery" {
                                        json!({"style":id,"gallery":!active})
                                    } else {
                                        json!({"style":id,"hidden":!active})
                                    };
                                    this.writer_style_manager_command(
                                        "styles.setVisibility",
                                        params,
                                        cx,
                                    );
                                },
                            )),
                        );
                    }
                    let id = selected.clone();
                    let base = item["name"].as_str().unwrap_or("Normal").to_owned();
                    let builtin = item["builtIn"].as_bool().unwrap_or(true);
                    let table = item["type"].as_str() == Some("table");
                    let delete_id = selected.clone();
                    body = body.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(8.))
                            .child(
                                button("style-modify", "Modify…", p, ButtonVariant::Secondary)
                                    .opacity(if table { 0.45 } else { 1. })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if !table {
                                            this.writer_open_modify_style(&id, true, window, cx);
                                        }
                                    })),
                            )
                            .child(
                                button("style-new", "New Style…", p, ButtonVariant::Secondary)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.writer_open_new_style(base.clone(), true, window, cx)
                                    })),
                            )
                            .child(
                                button("style-delete", "Delete", p, ButtonVariant::Secondary)
                                    .opacity(if builtin { 0.45 } else { 1. })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if !builtin {
                                            this.writer_style_manager_command(
                                                "styles.delete",
                                                json!({"style":delete_id}),
                                                cx,
                                            );
                                        }
                                    })),
                            ),
                    );
                }
                return body
                    .child(
                        div().flex().justify_end().child(
                            button("styles-close", "Close", p, ButtonVariant::Primary).on_click(
                                cx.listener(|this, _, _, cx| this.writer_cancel_style(cx)),
                            ),
                        ),
                    )
                    .into_any_element();
            }
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("style-ok", "OK", p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.writer_apply_style(cx))),
                )
                .child(
                    button("style-cancel", "Cancel", p, ButtonVariant::Secondary)
                        .on_click(cx.listener(|this, _, _, cx| this.writer_cancel_style(cx))),
                ),
        )
        .into_any_element()
    }
}
