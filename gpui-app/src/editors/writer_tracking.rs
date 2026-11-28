//! Original Writer Track Changes Options (ui-egui/dialogs_lists.rs).
//! Kept unmounted until the current Mailings checkpoint has passed integration.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};

pub(super) struct TrackingDialog {
    form: TrackForm,
    menu: Option<(usize, bool)>,
    error: String,
}

impl EditorView {
    pub(super) fn writer_open_tracking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        self.writer_popup = Some(WriterPopup::Tracking(TrackingDialog {
            form: TrackForm::read(&editor.session.prefs),
            menu: None,
            error: String::new(),
        }));
        window.focus(&self.writer_focus);
        cx.notify();
    }
    fn writer_apply_tracking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(WriterPopup::Tracking(dialog)) = &self.writer_popup else {
            return;
        };
        let params = dialog.form.params();
        match self.execute("review.trackingOptions", params, cx) {
            Ok(_) => {
                self.writer_popup = None;
                window.focus(&self.writer_focus);
            }
            Err(error) => {
                if let Some(WriterPopup::Tracking(dialog)) = &mut self.writer_popup {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    fn writer_tracking_flag(
        &self,
        index: usize,
        label: &'static str,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let checked = matches!(&self.writer_popup,Some(WriterPopup::Tracking(dialog)) if dialog.form.flags[index]);
        button(
            ("tracking-flag", index),
            format!("{} {label}", if checked { "☑" } else { "☐" }),
            p,
            ButtonVariant::Ghost,
        )
        .justify_start()
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(WriterPopup::Tracking(dialog)) = &mut this.writer_popup {
                dialog.form.flags[index] = !dialog.form.flags[index];
            }
            cx.notify();
        }))
        .into_any_element()
    }
    pub(super) fn writer_tracking_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Tracking(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(7.))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Show"));
        for labels in [
            [(0, "Comments"), (1, "Ink")],
            [(2, "Insertions and Deletions"), (3, "Formatting")],
        ] {
            body = body.child(div().w_full().flex().flex_wrap().gap(scaled(16.)).children(
                labels.map(|(index, label)| {
                    div()
                        .min_w(scaled(210.))
                        .child(self.writer_tracking_flag(index, label, p, cx))
                }),
            ));
        }
        body = body.child(div().font_weight(FontWeight::SEMIBOLD).child("Balloons"));
        for (index, (value, label)) in BALLOONS.iter().copied().enumerate() {
            body = body.child(
                button(
                    ("tracking-balloon", index),
                    format!(
                        "{} {label}",
                        if dialog.form.balloons == value {
                            "◉"
                        } else {
                            "○"
                        }
                    ),
                    p,
                    ButtonVariant::Ghost,
                )
                .justify_start()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Tracking(dialog)) = &mut this.writer_popup {
                        dialog.form.balloons = value.into();
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(div().font_weight(FontWeight::SEMIBOLD).child("Advanced"));
        for (slot, label) in ["Insertions:", "Deletions:", "Changed lines:"]
            .into_iter()
            .enumerate()
        {
            let mark = MARKS[slot]
                .iter()
                .find(|(value, _)| *value == dialog.form.marks[slot])
                .map(|(_, label)| *label)
                .unwrap_or_default();
            let color = if dialog.form.colors[slot].is_empty() {
                if slot == 2 { "Automatic" } else { "By author" }
            } else {
                &dialog.form.colors[slot]
            };
            let mut row = div()
                .w_full()
                .flex()
                .items_start()
                .flex_wrap()
                .gap(scaled(8.))
                .child(div().w(scaled(100.)).pt(scaled(6.)).child(label));
            for (is_color, text) in [(false, mark), (true, color)] {
                let mut control = div()
                    .w(scaled(if is_color { 205. } else { 150. }))
                    .max_w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(scaled(3.));
                control = control.child(
                    button(
                        ("tracking-menu", slot * 2 + usize::from(is_color)),
                        format!("{text} ▾"),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Tracking(dialog)) = &mut this.writer_popup {
                            let key = (slot, is_color);
                            dialog.menu = if dialog.menu == Some(key) {
                                None
                            } else {
                                Some(key)
                            };
                        }
                        cx.notify();
                    })),
                );
                if dialog.menu == Some((slot, is_color)) {
                    if is_color {
                        control = control.child(self.writer_tracking_colors(slot, p, cx));
                    } else {
                        for (index, (value, label)) in MARKS[slot].iter().copied().enumerate() {
                            control = control.child(
                                button(
                                    ("tracking-mark", slot * 16 + index),
                                    label,
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .w_full()
                                .justify_start()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(WriterPopup::Tracking(dialog)) =
                                            &mut this.writer_popup
                                        {
                                            dialog.form.marks[slot] = value.into();
                                            dialog.menu = None;
                                        }
                                        cx.notify();
                                    },
                                )),
                            );
                        }
                    }
                }
                row = row.child(control);
            }
            body = body.child(row);
        }
        body = body.child(self.writer_tracking_flag(4, "Track formatting", p, cx));
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.accent).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("tracking-ok", "OK", p, ButtonVariant::Primary).on_click(
                        cx.listener(|this, _, window, cx| this.writer_apply_tracking(window, cx)),
                    ),
                )
                .child(
                    button("tracking-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.writer_popup = None;
                            window.focus(&this.writer_focus);
                            cx.notify();
                        }),
                    ),
                ),
        )
        .into_any_element()
    }
    fn writer_tracking_colors(
        &self,
        slot: usize,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use wordcraft_engine::doc::Rgb;
        let theme = match &self.engine {
            Engine::Writer(editor) => editor.session.doc.settings.theme_colors.as_slice(),
            _ => &[],
        };
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(3.))
            .child(
                button(
                    ("tracking-auto", slot),
                    if slot == 2 { "Automatic" } else { "By author" },
                    p,
                    ButtonVariant::Ghost,
                )
                .justify_start()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Tracking(dialog)) = &mut this.writer_popup {
                        dialog.form.colors[slot].clear();
                        dialog.menu = None;
                    }
                    cx.notify();
                })),
            )
            .child(
                div()
                    .text_size(scaled(11.))
                    .text_color(p.muted)
                    .child("Theme Colors"),
            );
        let mut rows = Vec::new();
        for tint in [0.0_f32, 0.8, 0.6, 0.4, -0.25, -0.5] {
            rows.push(
                [1usize, 0, 3, 2, 4, 5, 6, 7, 8, 9]
                    .into_iter()
                    .filter_map(|index| theme.get(index).copied())
                    .map(|color| {
                        let channel = |v: u8| {
                            if tint >= 0. {
                                (v as f32 + (255. - v as f32) * tint) as u8
                            } else {
                                (v as f32 * (1. + tint)) as u8
                            }
                        };
                        Rgb(channel(color.0), channel(color.1), channel(color.2))
                    })
                    .collect::<Vec<_>>(),
            );
        }
        rows.push(
            [
                "C00000", "FF0000", "FFC000", "FFFF00", "92D050", "00B050", "00B0F0", "0070C0",
                "002060", "7030A0",
            ]
            .into_iter()
            .filter_map(Rgb::parse)
            .collect(),
        );
        for (row_index, colors) in rows.into_iter().enumerate() {
            if row_index == 6 {
                body = body.child(
                    div()
                        .text_size(scaled(11.))
                        .text_color(p.muted)
                        .child("Standard Colors"),
                );
            }
            let mut row = div().flex().gap(scaled(3.));
            for (index, color) in colors.into_iter().enumerate() {
                let hex = color.hex();
                let tooltip = hex.clone();
                row = row.child(
                    button(
                        ("tracking-color", slot * 100 + row_index * 10 + index),
                        "",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .p_0()
                    .w(scaled(15.))
                    .h(scaled(15.))
                    .border_1()
                    .border_color(p.line)
                    .bg(gpui::rgb(
                        (u32::from(color.0) << 16) | (u32::from(color.1) << 8) | u32::from(color.2),
                    ))
                    .tooltip(move |_, cx| crate::components::tooltip(tooltip.clone(), p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Tracking(dialog)) = &mut this.writer_popup {
                            dialog.form.colors[slot] = hex.clone();
                            dialog.menu = None;
                        }
                        cx.notify();
                    })),
                );
            }
            body = body.child(row);
        }
        body.into_any_element()
    }
}

#[derive(Clone, Debug)]
pub(super) struct TrackForm {
    flags: [bool; 5],
    balloons: String,
    marks: [String; 3],
    colors: [String; 3],
}

const FLAG_KEYS: [&str; 5] = [
    "comments",
    "ink",
    "insertionsDeletions",
    "formatting",
    "trackFormatting",
];
const MARK_KEYS: [&str; 3] = ["insertMark", "deleteMark", "changedLines"];
const COLOR_KEYS: [&str; 3] = ["insertColor", "deleteColor", "changedLinesColor"];
const BALLOONS: &[(&str, &str)] = &[
    ("revisions", "Show revisions in balloons"),
    ("inline", "Show all revisions inline"),
    (
        "commentsAndFormatting",
        "Show only comments and formatting in balloons",
    ),
];
const MARKS: [&[(&str, &str)]; 3] = [
    &[
        ("underline", "Underline"),
        ("doubleUnderline", "Double Underline"),
        ("bold", "Bold"),
        ("italic", "Italic"),
        ("strikethrough", "Strikethrough"),
        ("colorOnly", "Color only"),
        ("none", "None"),
    ],
    &[
        ("strikethrough", "Strikethrough"),
        ("doubleStrikethrough", "Double Strikethrough"),
        ("hidden", "Hidden"),
        ("caret", "^"),
        ("hash", "#"),
        ("underline", "Underline"),
        ("colorOnly", "Color only"),
    ],
    &[
        ("outside", "Outside border"),
        ("left", "Left border"),
        ("right", "Right border"),
        ("none", "None"),
    ],
];

impl TrackForm {
    fn read(preferences: &wordcraft_engine::Prefs) -> Self {
        let value = wordcraft_engine::cmd::review::tracking_json(&preferences.markup);
        let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        Self {
            flags: FLAG_KEYS.map(|key| value[key].as_bool().unwrap_or(true)),
            balloons: text("balloons"),
            marks: MARK_KEYS.map(text),
            colors: COLOR_KEYS.map(|key| {
                wordcraft_engine::doc::Rgb::parse(&text(key))
                    .map(|color| color.hex())
                    .unwrap_or_default()
            }),
        }
    }
    fn params(&self) -> Value {
        let mut value = json!({"balloons":self.balloons});
        for (index, key) in FLAG_KEYS.into_iter().enumerate() {
            value[key] = json!(self.flags[index]);
        }
        for index in 0..3 {
            value[MARK_KEYS[index]] = json!(self.marks[index]);
            value[COLOR_KEYS[index]] = json!(if self.colors[index].is_empty() {
                if index == 2 { "auto" } else { "byAuthor" }
            } else {
                &self.colors[index]
            });
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::TrackForm;
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};

    #[::core::prelude::v1::test]
    fn tracking_form_preserves_original_preferences_without_changing_document_or_history() {
        let mut session = Session::new(Document::from_text("Template stays intact"));
        let before = serde_json::to_value(&session.doc).unwrap();
        let revision = session.rev();
        let history = session.undo_depth();
        let original = session.prefs.clone();
        let mut draft = TrackForm::read(&session.prefs);
        draft.flags[0] = false;
        draft.flags[4] = false;
        draft.marks[1] = "hidden".into();
        draft.colors[0] = "276FAB".into();
        assert_eq!(
            session.prefs, original,
            "a dialog draft cannot change preferences"
        );
        let params = draft.params();
        assert_eq!(params["deleteColor"], "byAuthor");
        assert_eq!(params["changedLinesColor"], "auto");
        session.run("review.trackingOptions", &params).unwrap();
        assert_eq!(TrackForm::read(&session.prefs).params(), params);
        assert!(!session.prefs.markup.comments);
        assert!(session.prefs.markup.hides_deletions());
        assert_eq!(serde_json::to_value(&session.doc).unwrap(), before);
        assert_eq!(session.rev(), revision);
        assert_eq!(session.undo_depth(), history);
        let applied = session.prefs.clone();
        assert!(
            session
                .run("review.trackingOptions", &json!({"deleteMark":"invalid"}))
                .is_err()
        );
        assert_eq!(session.prefs, applied);
    }
}
