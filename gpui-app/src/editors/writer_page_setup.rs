//! Original Writer Page Setup dialog (ui-egui/dialogs.rs, MIT OR Apache-2.0).
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use wordcraft_engine::doc::section::SectionProps;

pub(super) struct PageSetupDialog {
    fields: [Entity<TextInput>; 4],
    landscape: bool,
    error: String,
}
fn page_setup_params(
    mut section: SectionProps,
    values: [&str; 4],
    landscape: bool,
) -> Result<Value, String> {
    let mut margins = [0.; 4];
    for (index, value) in values.into_iter().enumerate() {
        margins[index] = value
            .trim()
            .trim_end_matches('"')
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite() && *value >= 0.)
            .ok_or("Enter nonnegative margins in inches.")?
            * 72.;
    }
    section.set_landscape(landscape);
    let [top, bottom, left, right] = margins;
    if top + bottom > section.page_h - 36. || left + right + section.gutter > section.page_w - 36. {
        return Err("Margins must leave at least half an inch for text.".into());
    }
    section.margin_top = top;
    section.margin_bottom = bottom;
    section.margin_left = left;
    section.margin_right = right;
    Ok(json!({"section":section}))
}
impl PageSetupDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.fields {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_page_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let section = wordcraft_engine::cmd::page::sect(&editor.session);
        let landscape = section.landscape;
        let fields = [
            section.margin_top,
            section.margin_bottom,
            section.margin_left,
            section.margin_right,
        ]
        .map(|value| cx.new(|cx| TextInput::new(&format!("{:.2}", value / 72.), self.dark, cx)));
        self.writer_form_subscriptions.clear();
        for field in &fields {
            self.writer_form_subscriptions
                .push(cx.subscribe(field, |this, _, _: &Changed, cx| {
                    if let Some(WriterPopup::PageSetup(form)) = this.writer_popup.as_mut() {
                        form.error.clear();
                    }
                    cx.notify();
                }));
            self.writer_form_subscriptions.push(
                cx.subscribe(field, |this, _, _: &Submitted, cx| {
                    this.writer_apply_page_setup(cx)
                }),
            );
        }
        window.focus(&fields[0].focus_handle(cx));
        self.writer_popup = Some(WriterPopup::PageSetup(PageSetupDialog {
            fields,
            landscape,
            error: String::new(),
        }));
        cx.notify();
    }
    fn writer_apply_page_setup(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::PageSetup(form)) = self.writer_popup.as_ref() else {
            return;
        };
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let values = form
            .fields
            .each_ref()
            .map(|field| field.read(cx).text().to_owned());
        let result = page_setup_params(
            wordcraft_engine::cmd::page::sect(&editor.session).clone(),
            values.each_ref().map(String::as_str),
            form.landscape,
        )
        .and_then(|params| self.execute("layout.pageSetup", params, cx).map(|_| ()));
        if let Err(error) = result {
            if let Some(WriterPopup::PageSetup(form)) = self.writer_popup.as_mut() {
                form.error = error;
            }
        } else {
            self.writer_popup = None;
            self.writer_popup_refocus = true;
            self.writer_form_subscriptions.clear();
        }
        cx.notify();
    }
    pub(super) fn writer_page_setup_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::PageSetup(form)) = self.writer_popup.as_ref() else {
            return div().into_any_element();
        };
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(12.))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Margins"));
        for row in 0..2 {
            let mut line = div().w_full().flex().gap(scaled(10.));
            for index in row * 2..row * 2 + 2 {
                line = line.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(scaled(6.))
                        .child(
                            div()
                                .w(scaled(54.))
                                .flex_shrink_0()
                                .child(["Top:", "Bottom:", "Left:", "Right:"][index]),
                        )
                        .child(div().flex_1().min_w_0().child(form.fields[index].clone()))
                        .child("\""),
                );
            }
            body = body.child(line);
        }
        let mut orientations = div().flex().gap(scaled(8.));
        for (landscape, label) in [(false, "Portrait"), (true, "Landscape")] {
            orientations = orientations.child(
                button(
                    ("page-orientation", usize::from(landscape)),
                    format!(
                        "{} {label}",
                        if form.landscape == landscape {
                            "◉"
                        } else {
                            "○"
                        }
                    ),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::PageSetup(form)) = this.writer_popup.as_mut() {
                        form.landscape = landscape;
                        form.error.clear();
                    }
                    cx.notify();
                })),
            );
        }
        body = body
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Orientation"))
            .child(orientations);
        if !form.error.is_empty() {
            body = body.child(div().text_color(rgb(0xc74737)).child(form.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("page-setup-ok", "OK", p, ButtonVariant::Primary).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_apply_page_setup(cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        },
                    )),
                )
                .child(
                    button("page-setup-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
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
    use super::page_setup_params;
    #[test]
    fn page_setup_preserves_other_section_properties_and_undoes_as_one_change() {
        let mut editor = crate::editors::writer::WriterEditor::new_document();
        editor
            .command(
                "layout.columns",
                serde_json::json!({"count":2,"separator":true}),
            )
            .unwrap();
        let before = wordcraft_engine::cmd::page::sect(&editor.session).clone();
        let params = page_setup_params(before.clone(), ["0.5", "0.75", "1.25", "1"], true).unwrap();
        editor.command("layout.pageSetup", params).unwrap();
        let after = wordcraft_engine::cmd::page::sect(&editor.session);
        assert!(after.landscape);
        assert_eq!(after.margin_left, 90.);
        assert_eq!(after.columns, before.columns);
        editor.undo().unwrap();
        assert_eq!(wordcraft_engine::cmd::page::sect(&editor.session), before);
        assert!(page_setup_params(before.clone(), ["NaN", "0", "0", "0"], false).is_err());
        assert!(page_setup_params(before, ["9", "9", "0", "0"], false).is_err());
    }
}
