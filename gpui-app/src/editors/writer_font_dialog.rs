//! Original Writer Font window: fields, effects and a native live text sample.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use wordcraft_engine::doc::props::{Rgb, TextColor};

pub(super) struct FontDialog {
    fields: [Entity<TextInput>; 4],
    effects: [bool; 9],
    error: String,
}
fn font_params(values: [&str; 4], effects: [bool; 9]) -> Result<Value, String> {
    let [family, size, color, spacing] = values;
    let mut props = json!({"bold":effects[0],"italic":effects[1],"underline":if effects[2]{"single"}else{"none"},"strike":effects[3],
        "vertAlign":if effects[4]{"superscript"}else if effects[5]{"subscript"}else{"baseline"},
        "smallCaps":effects[6],"caps":effects[7],"hidden":effects[8]});
    if !family.trim().is_empty() {
        props["font"] = json!(family.trim());
    }
    if !size.trim().is_empty() {
        let size = size
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && (1.0..=1638.0).contains(v))
            .ok_or("Enter a font size between 1 and 1638 points.")?;
        props["size"] = json!(size);
    }
    if !color.trim().is_empty() {
        let color = if color.trim().eq_ignore_ascii_case("auto") {
            TextColor::Auto
        } else {
            TextColor::Rgb(Rgb::parse(color).ok_or("Enter a hex color such as #276FAB, or auto.")?)
        };
        props["color"] = serde_json::to_value(color).map_err(|error| error.to_string())?;
    }
    let spacing = spacing
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && (-20.0..=20.0).contains(v))
        .ok_or("Enter character spacing between −20 and 20 points.")?;
    props["spacing"] = json!(spacing);
    Ok(json!({"props":props}))
}
impl FontDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}

impl EditorView {
    pub(super) fn writer_open_font(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let state = wordcraft_engine::cmd::format::state(&editor.session);
        let text = |key: &str| state[key].as_str().unwrap_or("").to_owned();
        let values = [
            text("font"),
            state["size"]
                .as_f64()
                .map(|value| value.to_string())
                .unwrap_or_default(),
            text("color"),
            "0".into(),
        ];
        let fields = values.map(|value| cx.new(|cx| TextInput::new(&value, self.dark, cx)));
        let flag = |key: &str| state[key].as_bool().unwrap_or(false);
        self.writer_form_subscriptions.clear();
        for input in &fields {
            self.writer_form_subscriptions
                .push(cx.subscribe(input, |this, _, _: &Changed, cx| {
                    if let Some(WriterPopup::Font(form)) = &mut this.writer_popup {
                        form.error.clear();
                    }
                    cx.notify();
                }));
            self.writer_form_subscriptions.push(
                cx.subscribe(input, |this, _, _: &Submitted, cx| {
                    this.writer_apply_font(cx)
                }),
            );
        }
        window.focus(&fields[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::Font(FontDialog {
            fields,
            effects: [
                flag("bold"),
                flag("italic"),
                flag("underline"),
                flag("strike"),
                flag("superscript"),
                flag("subscript"),
                false,
                false,
                false,
            ],
            error: String::new(),
        }));
        cx.notify();
    }
    fn writer_apply_font(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Font(form)) = self.writer_popup.as_ref() else {
            return;
        };
        let values: [String; 4] =
            std::array::from_fn(|index| form.fields[index].read(cx).text().to_owned());
        let result = font_params(values.each_ref().map(String::as_str), form.effects)
            .and_then(|params| self.execute("format.set", params, cx).map(|_| ()));
        if let Err(error) = result {
            if let Some(WriterPopup::Font(form)) = &mut self.writer_popup {
                form.error = error;
            }
        } else {
            self.writer_popup = None;
            self.writer_popup_refocus = true;
            self.writer_form_subscriptions.clear();
        }
        cx.notify();
    }
    pub(super) fn writer_font_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Font(form)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.));
        for (index, label) in ["Font:", "Size:", "Font color:", "Spacing (pt):"]
            .into_iter()
            .enumerate()
        {
            body = body.child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(scaled(12.))
                    .child(div().w(scaled(110.)).flex_shrink_0().child(label))
                    .child(div().min_w_0().flex_1().child(form.fields[index].clone())),
            );
        }
        body = body.child(div().font_weight(FontWeight::SEMIBOLD).child("Effects"));
        let labels = [
            "Bold",
            "Italic",
            "Underline",
            "Strikethrough",
            "Superscript",
            "Subscript",
            "Small caps",
            "All caps",
            "Hidden",
        ];
        for row in 0..5 {
            let mut line = div().w_full().flex().gap(scaled(6.));
            for index in row * 2..(row * 2 + 2).min(labels.len()) {
                line = line.child(
                    button(
                        ("font-effect", index),
                        format!(
                            "{} {}",
                            if form.effects[index] { "☑" } else { "☐" },
                            labels[index]
                        ),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .flex_1()
                    .min_w_0()
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Font(form)) = &mut this.writer_popup {
                            form.effects[index] = !form.effects[index];
                            if index == 4 && form.effects[4] {
                                form.effects[5] = false;
                            }
                            if index == 5 && form.effects[5] {
                                form.effects[4] = false;
                            }
                        }
                        cx.notify();
                    })),
                );
            }
            body = body.child(line);
        }
        let color: Hsla = Rgb::parse(form.fields[2].read(cx).text())
            .map(|c| rgb((u32::from(c.0) << 16) | (u32::from(c.1) << 8) | u32::from(c.2)).into())
            .unwrap_or(p.ink);
        let text = if form.effects[7] {
            "AABBYYZZ"
        } else {
            "AaBbYyZz"
        };
        let size = form.fields[1]
            .read(cx)
            .text()
            .parse::<f32>()
            .unwrap_or(12.)
            .clamp(6., 72.);
        let style = HighlightStyle {
            color: Some(color),
            font_weight: form.effects[0].then_some(FontWeight::SEMIBOLD),
            font_style: form.effects[1].then_some(FontStyle::Italic),
            underline: form.effects[2].then_some(UnderlineStyle {
                thickness: px(1.),
                color: Some(color),
                wavy: false,
            }),
            strikethrough: form.effects[3].then_some(StrikethroughStyle {
                thickness: px(1.),
                color: Some(color),
            }),
            ..Default::default()
        };
        body = body
            .child(
                div()
                    .text_size(scaled(11.))
                    .text_color(p.muted)
                    .child("Preview"),
            )
            .child(
                div()
                    .w_full()
                    .min_h(scaled(50.))
                    .p(scaled(8.))
                    .border_1()
                    .border_color(p.line)
                    .font_family(form.fields[0].read(cx).text().to_owned())
                    .text_size(scaled(size))
                    .child(StyledText::new(text).with_highlights([(0..text.len(), style)])),
            );
        if !form.error.is_empty() {
            body = body.child(div().text_color(p.accent).child(form.error.clone()));
        }
        body.child(
            div()
                .flex()
                .gap(scaled(8.))
                .justify_end()
                .child(
                    button("font-ok", "OK", p, ButtonVariant::Primary).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_apply_font(cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        },
                    )),
                )
                .child(
                    button("font-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_popup = None;
                            this.writer_form_subscriptions.clear();
                            window.focus(&this.writer_focus);
                            cx.notify();
                        },
                    )),
                ),
        )
        .into_any_element()
    }
}
#[cfg(test)]
mod tests {
    use super::font_params;
    #[test]
    fn font_dialog_formatting_uses_the_native_selection_and_engine_undo() {
        let mut editor = crate::editors::writer::WriterEditor::new_document();
        editor.insert("Font proof").unwrap();
        editor.command("select.all", serde_json::json!({})).unwrap();
        let before = wordcraft_engine::cmd::format::state(&editor.session);
        let params = font_params(
            ["Aptos", "24", "#276FAB", "1.5"],
            [true, true, true, false, false, false, false, false, false],
        )
        .unwrap();
        editor.command("format.set", params).unwrap();
        let after = wordcraft_engine::cmd::format::state(&editor.session);
        assert_eq!(after["size"], 24.0);
        assert_eq!(after["bold"], true);
        assert_eq!(after["italic"], true);
        assert_eq!(editor.text(), "Font proof");
        editor.undo().unwrap();
        assert_eq!(
            wordcraft_engine::cmd::format::state(&editor.session),
            before
        );
    }

    #[test]
    fn font_dialog_serializes_actual_character_properties_and_rejects_invalid_input() {
        let params = font_params(
            ["Aptos", "18", "#276FAB", "1.5"],
            [true, true, true, false, false, true, true, false, false],
        )
        .unwrap();
        let props: wordcraft_engine::doc::props::CharProps =
            serde_json::from_value(params["props"].clone()).unwrap();
        assert_eq!(props.size, Some(18.));
        assert_eq!(props.spacing, Some(1.5));
        assert_eq!(props.small_caps, Some(true));
        assert!(font_params(["Aptos", "NaN", "auto", "0"], [false; 9]).is_err());
        assert!(font_params(["Aptos", "12", "bad-color", "0"], [false; 9]).is_err());
        assert!(font_params(["Aptos", "12", "auto", "21"], [false; 9]).is_err());
    }
}
