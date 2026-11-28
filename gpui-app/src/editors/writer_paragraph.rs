//! Original Writer Paragraph window (ui-egui/dialogs.rs), using retained native fields.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use wordcraft_engine::doc::props::{Align, LineSpacing};

pub(super) struct ParagraphDialog {
    tab: usize,
    rtl: bool,
    align: Align,
    fields: [Entity<TextInput>; 6],
    flags: [bool; 4],
    asian: [bool; 6],
    asian_was: [bool; 6],
    error: String,
}

/// Visible left/right indents are physical; the document stores start/end indents.
fn paragraph_params(
    rtl: bool,
    align: Align,
    values: [&str; 6],
    flags: [bool; 4],
    asian: [bool; 6],
    asian_was: [bool; 6],
) -> Result<Value, String> {
    let mut numbers = [0.0_f32; 6];
    for (index, value) in values.iter().enumerate() {
        numbers[index] = value
            .trim()
            .trim_end_matches('"')
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or("Enter a finite number in every paragraph field.")?;
    }
    if numbers[..3].iter().any(|n| !(-22.0..=22.0).contains(n)) {
        return Err("Enter indentation between −22 and 22 inches.".into());
    }
    if numbers[3..5].iter().any(|n| !(0.0..=1584.0).contains(n)) {
        return Err("Enter paragraph spacing between 0 and 1584 points.".into());
    }
    if !(0.5..=5.0).contains(&numbers[5]) {
        return Err("Enter line spacing between 0.5 and 5.".into());
    }
    let [left, right, first, before, after, line] = numbers;
    let (start, end) = if rtl { (right, left) } else { (left, right) };
    let mut props = json!({
        "bidi":rtl, "align":align.visual(rtl),
        "indentLeft":start*72.0, "indentRight":end*72.0, "indentFirst":first*72.0,
        "spaceBefore":before, "spaceAfter":after,
        "lineSpacing":{"rule":"multiple","value":line},
        "keepNext":flags[0], "keepLines":flags[1],
        "pageBreakBefore":flags[2], "widowControl":flags[3]
    });
    for (index, key) in [
        "kinsoku",
        "wordWrap",
        "overflowPunct",
        "topLinePunct",
        "autoSpaceDE",
        "autoSpaceDN",
    ]
    .iter()
    .enumerate()
    {
        if asian[index] != asian_was[index] {
            props[*key] = json!(asian[index]);
        }
    }
    Ok(json!({"props":props}))
}

impl ParagraphDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}

impl EditorView {
    pub(super) fn writer_open_paragraph(
        &mut self,
        asian_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(para) = editor.session.doc.para_at(&editor.session.sel.focus) else {
            return;
        };
        let rp = editor.session.doc.styles.resolve_para(&para.props);
        let (left, right) = rp.visual_indents();
        let line = match rp.line_spacing {
            LineSpacing::Multiple(value) => value,
            _ => 1.0,
        };
        let values = [
            left / 72.0,
            right / 72.0,
            rp.indent_first / 72.0,
            rp.space_before,
            rp.space_after,
            line,
        ];
        let fields =
            values.map(|value| cx.new(|cx| TextInput::new(&value.to_string(), self.dark, cx)));
        let asian = [
            rp.kinsoku,
            rp.word_wrap,
            rp.overflow_punct,
            rp.top_line_punct,
            rp.auto_space_de,
            rp.auto_space_dn,
        ];
        self.writer_form_subscriptions.clear();
        for input in &fields {
            self.writer_form_subscriptions
                .push(cx.subscribe(input, |this, _, _: &Changed, cx| {
                    if let Some(WriterPopup::Paragraph(form)) = &mut this.writer_popup {
                        form.error.clear();
                    }
                    cx.notify();
                }));
            self.writer_form_subscriptions.push(cx.subscribe(
                input,
                |this, _, _: &Submitted, cx| {
                    this.writer_apply_paragraph(false, cx);
                },
            ));
        }
        window.focus(&fields[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Paragraph(ParagraphDialog {
            tab: if asian_tab { 2 } else { 0 },
            rtl: rp.bidi,
            align: rp.align.visual(rp.bidi),
            fields,
            flags: [
                rp.keep_next,
                rp.keep_lines,
                rp.page_break_before,
                rp.widow_control,
            ],
            asian,
            asian_was: asian,
            error: String::new(),
        }));
        cx.notify();
    }

    fn writer_apply_paragraph(&mut self, tabs: bool, cx: &mut Context<Self>) {
        let Some(WriterPopup::Paragraph(form)) = self.writer_popup.as_ref() else {
            return;
        };
        let texts: [String; 6] = std::array::from_fn(|i| form.fields[i].read(cx).text().to_owned());
        let result = paragraph_params(
            form.rtl,
            form.align,
            texts.each_ref().map(String::as_str),
            form.flags,
            form.asian,
            form.asian_was,
        )
        .and_then(|params| self.execute("para.set", params, cx).map(|_| ()));
        if let Err(error) = result {
            if let Some(WriterPopup::Paragraph(form)) = self.writer_popup.as_mut() {
                form.error = error;
            }
        } else {
            self.writer_popup = None;
            self.writer_popup_refocus = !tabs;
            self.writer_form_subscriptions.clear();
            if tabs {
                self.writer_open_tabs(cx);
            }
        }
        cx.notify();
    }

    pub(super) fn writer_paragraph_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Paragraph(form)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let mut tabs = div().flex().flex_wrap().gap(scaled(3.));
        for (index, title) in [
            "Indents and Spacing",
            "Line and Page Breaks",
            "Asian Typography",
        ]
        .into_iter()
        .enumerate()
        {
            tabs = tabs.child(
                button(
                    ("paragraph-tab", index),
                    title,
                    p,
                    if form.tab == index {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Paragraph(form)) = &mut this.writer_popup {
                        form.tab = index;
                    }
                    cx.notify();
                })),
            );
        }
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.)).child(tabs);
        if form.tab == 0 {
            body = body.child(div().font_weight(FontWeight::SEMIBOLD).child("General"));
            let mut direction = div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(scaled(4.))
                .child("Direction:");
            for (rtl, label) in [(true, "Right-to-left"), (false, "Left-to-right")] {
                direction = direction.child(
                    button(
                        ("paragraph-direction", rtl as usize),
                        format!("{} {label}", if form.rtl == rtl { "◉" } else { "○" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Paragraph(form)) = &mut this.writer_popup {
                            form.rtl = rtl;
                        }
                        cx.notify();
                    })),
                );
            }
            body = body.child(direction);
            let mut alignment = div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(scaled(4.))
                .child("Alignment:");
            for (index, (align, label)) in [
                (Align::Left, "Left"),
                (Align::Center, "Center"),
                (Align::Right, "Right"),
                (Align::Justify, "Justify"),
            ]
            .into_iter()
            .enumerate()
            {
                alignment = alignment.child(
                    button(
                        ("paragraph-align", index),
                        label,
                        p,
                        if form.align == align {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Paragraph(form)) = &mut this.writer_popup {
                            form.align = align;
                        }
                        cx.notify();
                    })),
                );
            }
            body = body
                .child(alignment)
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Indentation"));
            for (index, label) in [
                "Left (inches)",
                "Right (inches)",
                "First line (inches)",
                "Before (pt)",
                "After (pt)",
                "Line spacing",
            ]
            .into_iter()
            .enumerate()
            {
                if index == 3 {
                    body = body.child(div().font_weight(FontWeight::SEMIBOLD).child("Spacing"));
                }
                body = body.child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(scaled(12.))
                        .child(div().w(scaled(150.)).flex_shrink_0().child(label))
                        .child(div().flex_1().min_w_0().child(form.fields[index].clone())),
                );
            }
        } else {
            let labels: &[&str] = if form.tab == 1 {
                &[
                    "Keep with next",
                    "Keep lines together",
                    "Page break before",
                    "Widow/Orphan control",
                ]
            } else {
                &[
                    "Apply Asian line-breaking rules (kinsoku)",
                    "Allow Latin text to wrap in the middle of a word",
                    "Allow hanging punctuation",
                    "Compress punctuation at the start of a line",
                    "Add space between Asian and Latin text",
                    "Add space between Asian text and numbers",
                ]
            };
            let asian_tab = form.tab == 2;
            for (index, label) in labels.iter().enumerate() {
                let on = if asian_tab {
                    if index == 1 {
                        !form.asian[index]
                    } else {
                        form.asian[index]
                    }
                } else {
                    form.flags[index]
                };
                body = body.child(
                    button(
                        ("paragraph-flag", index),
                        format!("{} {label}", if on { "☑" } else { "☐" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .w_full()
                    .justify_start()
                    .whitespace_normal()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Paragraph(form)) = &mut this.writer_popup {
                            if asian_tab {
                                form.asian[index] = !form.asian[index];
                            } else {
                                form.flags[index] = !form.flags[index];
                            }
                        }
                        cx.notify();
                    })),
                );
            }
        }
        if !form.error.is_empty() {
            body = body.child(div().text_color(p.accent).child(form.error.clone()));
        }
        body.child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .gap(scaled(8.))
                .child(
                    button("paragraph-tabs", "Tabs…", p, ButtonVariant::Secondary).on_click(
                        cx.listener(|this, _, _, cx| this.writer_apply_paragraph(true, cx)),
                    ),
                )
                .child(
                    button("paragraph-ok", "OK", p, ButtonVariant::Primary).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_apply_paragraph(false, cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        },
                    )),
                )
                .child(
                    button("paragraph-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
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
    use super::{Align, paragraph_params};
    #[test]
    fn paragraph_preserves_visual_rtl_indents_and_untouched_asian_styles() {
        let data = paragraph_params(
            true,
            Align::Right,
            ["1.25", "0.5", "-0.25", "6", "12", "1.5"],
            [true, false, false, true],
            [true; 6],
            [true; 6],
        )
        .unwrap();
        let props = &data["props"];
        assert_eq!(props["align"], "left");
        assert_eq!(props["indentLeft"], 36.0);
        assert_eq!(props["indentRight"], 90.0);
        assert_eq!(props["indentFirst"], -18.0);
        assert!(props.get("kinsoku").is_none());
        let parsed: wordcraft_engine::doc::props::ParaProps =
            serde_json::from_value(props.clone()).unwrap();
        assert_eq!(parsed.bidi, Some(true));
    }
    #[test]
    fn paragraph_dialog_changes_and_undo_cover_direction_spacing_and_pagination() {
        let mut editor = crate::editors::writer::WriterEditor::new_document();
        editor.insert("Paragraph proof").unwrap();
        let before = editor
            .session
            .doc
            .para_at(&editor.session.sel.focus)
            .unwrap()
            .props
            .clone();
        let params = paragraph_params(
            true,
            Align::Right,
            ["1.25", "0.5", "-0.25", "6", "12", "1.5"],
            [true, true, true, false],
            [false; 6],
            [false; 6],
        )
        .unwrap();
        editor.command("para.set", params).unwrap();
        let para = editor
            .session
            .doc
            .para_at(&editor.session.sel.focus)
            .unwrap();
        let resolved = editor.session.doc.styles.resolve_para(&para.props);
        assert_eq!(resolved.visual_indents(), (90.0, 36.0));
        assert_eq!(resolved.align.visual(resolved.bidi), Align::Right);
        assert!(resolved.keep_next && resolved.keep_lines && resolved.page_break_before);
        assert_eq!(resolved.space_before, 6.0);
        editor.undo().unwrap();
        assert_eq!(
            editor
                .session
                .doc
                .para_at(&editor.session.sel.focus)
                .unwrap()
                .props,
            before
        );
    }

    #[test]
    fn paragraph_rejects_invalid_fields_and_only_changes_edited_asian_flags() {
        assert!(
            paragraph_params(
                false,
                Align::Left,
                ["NaN", "0", "0", "0", "0", "1"],
                [false; 4],
                [false; 6],
                [false; 6]
            )
            .is_err()
        );
        assert!(
            paragraph_params(
                false,
                Align::Left,
                ["0", "0", "0", "0", "0", "0"],
                [false; 4],
                [false; 6],
                [false; 6]
            )
            .is_err()
        );
        let data = paragraph_params(
            false,
            Align::Left,
            ["0", "0", "0", "0", "0", "1"],
            [false; 4],
            [true, false, false, false, false, false],
            [false; 6],
        )
        .unwrap();
        assert_eq!(data["props"]["kinsoku"], true);
        assert!(data["props"].get("wordWrap").is_none());
    }
}
