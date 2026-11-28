//! Original comment Properties tabs: Appearance, General and Review History.
use super::*;
use pdfcraft_engine::{LineEnding, Rgb};
const SWATCHES: [(&str, Rgb); 10] = [
    ("Yellow", [1., 0.94, 0.]),
    ("Orange", [1., 0.54, 0.]),
    ("Red", [0.89, 0.13, 0.13]),
    ("Pink", [1., 0.37, 0.64]),
    ("Purple", [0.54, 0.25, 0.82]),
    ("Blue", [0., 0.47, 0.84]),
    ("Light blue", [0.36, 0.75, 0.98]),
    ("Green", [0.18, 0.62, 0.36]),
    ("Gray", [0.5, 0.5, 0.5]),
    ("Black", [0., 0., 0.]),
];
impl PdfView {
    fn comment_property_input(&self, key: &'static str, label: &str) -> AnyElement {
        let mut field = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(scaled(4.))
            .flex_shrink_0()
            .child(ui::caption(label.to_owned(), self.palette()));
        if let Some(input) = self
            .comments
            .properties
            .as_ref()
            .and_then(|p| p.inputs.get(key))
        {
            field = field.child(input.clone());
        }
        field.into_any_element()
    }
    fn change_comment_property(
        &mut self,
        change: impl FnOnce(&mut PropsDraft),
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        if let Some(props) = &mut self.comments.properties {
            change(&mut props.draft);
            props.dirty = true;
            props.error = None;
        }
        self.refresh_comment_dirty(cx);
    }
    pub(in crate::pdf_view) fn comment_properties_panel(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(props) = &self.comments.properties else {
            return div().into_any_element();
        };
        let p = self.palette();
        let draft = &props.draft;
        let edited = &draft.edited;
        let mut tabs = div().flex().flex_wrap().gap(scaled(4.));
        for (tab, label) in [
            (PropsTab::Appearance, "Appearance"),
            (PropsTab::General, "General"),
            (PropsTab::ReviewHistory, "Review History"),
        ] {
            tabs = tabs.child(
                ui::button(
                    SharedString::from(format!("comment-props-tab-{label}")),
                    label,
                    p,
                    if draft.tab == tab {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(props) = &mut this.comments.properties {
                        props.draft.tab = tab;
                    }
                    cx.notify();
                })),
            );
        }
        let mut body = div()
            .id("comment-props-body")
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .w_full()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll();
        if self.busy {
            body = body.child(ui::caption("Applying comment properties…", p));
        } else if draft.original.locked && edited.locked && draft.tab != PropsTab::ReviewHistory {
            body = body.child(ui::caption(
                "Unlock this comment to change its properties.",
                p,
            ));
        } else {
            match draft.tab {
                PropsTab::Appearance => {
                    if !edited.restylable {
                        body = body.child(ui::caption(
                            "This comment's appearance can't be changed yet.",
                            p,
                        ));
                    } else {
                        if let Some(icon) = edited.icon {
                            let mut choices = div().flex().flex_wrap().gap(scaled(4.));
                            for value in [
                                NoteIcon::Comment,
                                NoteIcon::Note,
                                NoteIcon::Help,
                                NoteIcon::Insert,
                                NoteIcon::Key,
                                NoteIcon::NewParagraph,
                                NoteIcon::Paragraph,
                            ] {
                                choices = choices.child(
                                    ui::button(
                                        SharedString::from(format!(
                                            "comment-note-icon-{}",
                                            value.name()
                                        )),
                                        value.name(),
                                        p,
                                        if value == icon {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.change_comment_property(
                                                |draft| draft.edited.icon = Some(value),
                                                cx,
                                            )
                                        },
                                    )),
                                );
                            }
                            body = body.child(ui::caption("Icon", p)).child(choices);
                        }
                        let mut colors = div().flex().flex_wrap().gap(scaled(6.));
                        for (index, (label, color)) in SWATCHES.into_iter().enumerate() {
                            let channel = |value: f64| (value.clamp(0., 1.) * 255.).round() as u32;
                            let rgb = channel(color[0]) << 16
                                | channel(color[1]) << 8
                                | channel(color[2]);
                            colors = colors.child(
                                div()
                                    .id(("comment-color", index))
                                    .tab_index(0)
                                    .size(scaled(24.))
                                    .flex_shrink_0()
                                    .rounded(scaled(4.))
                                    .bg(gpui::rgb(rgb))
                                    .border_2()
                                    .border_color(if edited.color == Some(color) {
                                        p.accent
                                    } else {
                                        p.line
                                    })
                                    .cursor_pointer()
                                    .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_comment_property(
                                            |draft| draft.edited.color = Some(color),
                                            cx,
                                        )
                                    })),
                            );
                        }
                        body = body
                            .child(ui::caption("Colour", p))
                            .child(colors)
                            .child(self.comment_property_input("opacity", "Opacity (%)"));
                        if edited.width.is_some() {
                            body =
                                body.child(self.comment_property_input("width", "Thickness (pt)"));
                        }
                        if let Some(endings) = &edited.endings {
                            for (index, current) in endings.iter().enumerate() {
                                let mut choices = div().flex().flex_wrap().gap(scaled(4.));
                                for value in LineEnding::ALL {
                                    choices = choices.child(
                                        ui::button(
                                            SharedString::from(format!(
                                                "comment-ending-{index}-{}",
                                                value.name()
                                            )),
                                            ending_label(value),
                                            p,
                                            if value == *current {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.change_comment_property(
                                                    |draft| {
                                                        if let Some(ending) =
                                                            draft.edited.endings.as_mut().and_then(
                                                                |ends| ends.get_mut(index),
                                                            )
                                                        {
                                                            *ending = value;
                                                        }
                                                    },
                                                    cx,
                                                )
                                            }),
                                        ),
                                    );
                                }
                                body = body
                                    .child(ui::caption(format!("Line ending {}", index + 1), p))
                                    .child(choices);
                            }
                        }
                    }
                }
                PropsTab::General => {
                    body = body
                        .child(self.comment_property_input("author", "Author"))
                        .child(self.comment_property_input("subject", "Subject"))
                        .child(ui::caption("Modified", p))
                        .child(
                            edited
                                .modified
                                .as_deref()
                                .map(pdfcraft_render::pretty_date)
                                .unwrap_or_else(|| "—".into()),
                        );
                }
                PropsTab::ReviewHistory => {
                    let name = self
                        .info
                        .annotations
                        .iter()
                        .find(|a| a.page == draft.page && a.index == draft.index)
                        .and_then(|a| a.name.as_deref());
                    let history = self
                        .info
                        .annotations
                        .iter()
                        .filter(|a| {
                            name.is_some() && a.in_reply_to.as_deref() == name && a.state.is_some()
                        })
                        .collect::<Vec<_>>();
                    if history.is_empty() {
                        body = body.child(ui::caption("No status has been set.", p));
                    }
                    for entry in history {
                        body = body.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(scaled(3.))
                                .pb(scaled(6.))
                                .border_b_1()
                                .border_color(p.line)
                                .child(format!(
                                    "{} — {}",
                                    entry.state.clone().unwrap_or_default(),
                                    entry.author.clone().unwrap_or_default()
                                ))
                                .child(ui::caption(
                                    entry
                                        .modified
                                        .as_deref()
                                        .map(pdfcraft_render::pretty_date)
                                        .unwrap_or_default(),
                                    p,
                                )),
                        );
                    }
                }
            }
        }
        let mut card = div()
            .flex()
            .flex_col()
            .w(scaled(540.))
            .max_w_full()
            .max_h_full()
            .min_h_0()
            .p(scaled(18.))
            .gap(scaled(12.))
            .rounded(scaled(8.))
            .border_1()
            .border_color(p.line)
            .bg(p.surface)
            .shadow_lg()
            .child(
                div()
                    .text_size(scaled(18.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .flex_shrink_0()
                    .child(format!(
                        "{} Properties",
                        match edited.subtype.as_str() {
                            "Text" => "Note",
                            "FreeText" => "Text Box",
                            "Square" => "Rectangle",
                            "Circle" => "Oval",
                            "Ink" => "Drawing",
                            other => other,
                        }
                    )),
            )
            .child(tabs)
            .child(body)
            .child(
                ui::button(
                    "comment-props-locked",
                    format!("{} Locked", if edited.locked { "☑" } else { "☐" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .justify_start()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.change_comment_property(
                        |draft| draft.edited.locked = !draft.edited.locked,
                        cx,
                    )
                })),
            );
        if let Some(error) = &props.error {
            card = card.child(ui::caption(error.clone(), p));
        }
        card = card.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .flex_shrink_0()
                .child(
                    ui::button(
                        "comment-props-cancel",
                        "Cancel",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.busy {
                            this.comments.properties = None;
                            window.focus(&this.focus);
                            this.refresh_comment_dirty(cx);
                        }
                    })),
                )
                .child(
                    ui::button("comment-props-apply", "OK", p, ButtonVariant::Primary)
                        .opacity(if self.busy { 0.4 } else { 1. })
                        .on_click(cx.listener(|this, _, _, cx| this.apply_comment_properties(cx))),
                ),
        );
        div()
            .id("comment-props-backdrop")
            .key_context("PdfCommentProperties")
            .track_focus(&props.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(gpui::black().opacity(0.25))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.busy {
                    this.comments.properties = None;
                    window.focus(&this.focus);
                    this.refresh_comment_dirty(cx);
                    cx.stop_propagation();
                }
            }))
            .child(card)
            .into_any_element()
    }
}
fn ending_label(value: LineEnding) -> &'static str {
    match value {
        LineEnding::None => "None",
        LineEnding::Square => "Square",
        LineEnding::Circle => "Circle",
        LineEnding::Diamond => "Diamond",
        LineEnding::OpenArrow => "Open arrow",
        LineEnding::ClosedArrow => "Closed arrow",
        LineEnding::Butt => "Butt",
        LineEnding::ROpenArrow => "Reverse open arrow",
        LineEnding::RClosedArrow => "Reverse closed arrow",
        LineEnding::Slash => "Slash",
    }
}
