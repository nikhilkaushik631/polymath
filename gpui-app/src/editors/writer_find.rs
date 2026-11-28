//! Original Writer Find/Replace window and retained search options.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::json;

pub(super) struct FindDialog {
    fields: [Entity<TextInput>; 2],
    flags: [bool; 3],
    replace_mode: bool,
    message: String,
    error: bool,
}
impl FindDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_find(
        &mut self,
        replace: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let selected = editor.session.selected_text();
        let find = &editor.session.find;
        let values = [
            if selected.is_empty() {
                find.query.clone()
            } else {
                selected
            },
            find.replace.clone(),
        ];
        let flags = [find.match_case, find.whole_word, find.regex];
        let fields = values.map(|value| cx.new(|cx| TextInput::new(&value, self.dark, cx)));
        self.writer_form_subscriptions.clear();
        for field in &fields {
            self.writer_form_subscriptions.push(
                cx.subscribe(field, |this, _, _: &Submitted, cx| {
                    this.writer_find_action("next", cx)
                }),
            );
        }
        window.focus(&fields[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Find(FindDialog {
            fields,
            flags,
            replace_mode: replace,
            message: String::new(),
            error: false,
        }));
        cx.notify();
    }
    fn writer_find_action(&mut self, action: &'static str, cx: &mut Context<Self>) {
        let Some(WriterPopup::Find(form)) = self.writer_popup.as_ref() else {
            return;
        };
        let mut params = json!({"text":form.fields[0].read(cx).text(), "with":form.fields[1].read(cx).text(), "matchCase":form.flags[0], "wholeWord":form.flags[1], "regex":form.flags[2]});
        let highlight =
            matches!(&self.engine, Engine::Writer(editor) if editor.session.find.highlight);
        let result = match action {
            "highlight" => {
                params["highlight"] = json!(!highlight);
                self.execute("edit.advancedFind", params, cx).map(|result| {
                    if highlight {
                        String::new()
                    } else {
                        format!("{} items highlighted", result["count"])
                    }
                })
            }
            "all" => self
                .execute("edit.replaceAll", params, cx)
                .map(|result| format!("All done. We made {} replacements.", result["replaced"])),
            "replace" => self
                .execute("edit.replace", params, cx)
                .map(|_| String::new()),
            _ => self
                .execute("edit.find", params, cx)
                .and_then(|_| self.execute("edit.findNext", json!({}), cx))
                .map(|result| {
                    format!(
                        "Match {} of {}",
                        result["index"].as_u64().unwrap_or(0) + 1,
                        result["count"]
                    )
                }),
        };
        if let Some(WriterPopup::Find(form)) = self.writer_popup.as_mut() {
            form.error = result.is_err();
            form.message = result.unwrap_or_else(|error| error);
        }
        cx.notify();
    }
    pub(super) fn writer_find_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Find(form)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let mut body = div().w_full().flex().flex_col().gap(scaled(12.));
        let mut tabs = div().flex().gap(scaled(4.));
        for (replace, label) in [(false, "Find"), (true, "Replace")] {
            tabs = tabs.child(
                button(
                    ("find-mode", usize::from(replace)),
                    label,
                    p,
                    if replace == form.replace_mode {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Find(form)) = &mut this.writer_popup {
                        form.replace_mode = replace;
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(tabs);
        for (index, label) in ["Find what:", "Replace with:"]
            .into_iter()
            .enumerate()
            .take(if form.replace_mode { 2 } else { 1 })
        {
            body = body.child(
                div()
                    .w_full()
                    .flex()
                    .gap(scaled(10.))
                    .items_center()
                    .child(div().w(scaled(100.)).flex_shrink_0().child(label))
                    .child(div().flex_1().min_w_0().child(form.fields[index].clone())),
            );
        }
        let mut flags = div().flex().flex_wrap().gap(scaled(6.));
        for (index, label) in ["Match case", "Whole words", "Wildcards (regex)"]
            .into_iter()
            .enumerate()
        {
            flags = flags.child(
                button(
                    ("find-option", index),
                    format!("{} {label}", if form.flags[index] { "☑" } else { "☐" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Find(form)) = &mut this.writer_popup {
                        form.flags[index] = !form.flags[index];
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(flags);
        if !form.replace_mode {
            let lit =
                matches!(&self.engine, Engine::Writer(editor) if editor.session.find.highlight);
            body = body.child(
                button(
                    "find-highlight",
                    "Reading Highlight",
                    p,
                    if lit {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| this.writer_find_action("highlight", cx))),
            );
        }
        if !form.message.is_empty() {
            body = body.child(
                div()
                    .w_full()
                    .text_color(if form.error {
                        rgb(0xc74737).into()
                    } else {
                        p.muted
                    })
                    .child(form.message.clone()),
            );
        }
        let mut actions = div().flex().flex_wrap().justify_end().gap(scaled(6.));
        for (index, (command, label)) in [
            ("all", "Replace All"),
            ("replace", "Replace"),
            ("next", "Find Next"),
        ]
        .into_iter()
        .enumerate()
        {
            if !form.replace_mode && command != "next" {
                continue;
            }
            actions = actions.child(
                button(
                    ("find-action", index),
                    label,
                    p,
                    if command == "next" {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| this.writer_find_action(command, cx))),
            );
        }
        body.child(actions).into_any_element()
    }
}
