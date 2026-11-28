// Original Review ribbon and Comments pane (Slides ui-egui/ribbon.rs, panes.rs).
struct SlideReply {
    identity: String,
    input: Entity<TextInput>,
    _subscription: Subscription,
}
impl EditorView {
    fn slides_review_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut row = ui::row().gap(scaled(8.));
        for (id, label, icon, kind) in [
            (
                "slides-spelling",
                "Spelling",
                "spelling",
                SlideDialogKind::Spelling,
            ),
            (
                "slides-accessibility",
                "Check Accessibility",
                "accessibility",
                SlideDialogKind::Accessibility,
            ),
            (
                "slides-language",
                "Language",
                "language",
                SlideDialogKind::Language,
            ),
            (
                "slides-new-comment",
                "New Comment",
                "new-comment",
                SlideDialogKind::Comment,
            ),
        ] {
            if kind == SlideDialogKind::Accessibility {
                row = row.child(self.disabled_slide_button("Thesaurus", "thesaurus", p));
            }
            if kind == SlideDialogKind::Language {
                row = row.child(self.disabled_slide_button("Translate", "translate", p));
            }
            row = row.child(self.show_start_button(id, label, icon, p).on_click(
                cx.listener(move |this, _, window, cx| this.open_slide_dialog(kind, window, cx)),
            ));
        }
        row.child(
            self.show_start_button("slides-delete-comment", "Delete", "delete-comment", p)
                .on_click(
                    cx.listener(|this, _, _, cx| this.command("comment.delete", json!({}), cx)),
                ),
        )
        .child(
            self.show_start_button("slides-show-comments", "Show Comments", "show-comments", p)
                .when(self.slides_ui.show_comments, |button| {
                    button.bg(p.accent.opacity(0.12))
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.slides_ui.show_comments = !this.slides_ui.show_comments;
                    if this.slides_ui.show_comments {
                        this.slides_ui.format.pane = None;
                        this.slides_ui.show_animation = false;
                        this.slides_ui.show_selection = false;
                    }
                    cx.notify();
                })),
        )
    }
    fn slides_comments(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let (slide, comments) = match &self.engine {
            Engine::Slides(editor) => {
                match editor.session.active().and_then(|doc| doc.current_slide()) {
                    Some(slide) => (slide.id, slide.comments.clone()),
                    None => return div().into_any_element(),
                }
            }
            _ => return div().into_any_element(),
        };
        if self.slides_ui.comments_list.item_count() != comments.len() {
            self.slides_ui.comments_list.reset(comments.len());
        }
        let count = comments.len();
        let rows = list(
            self.slides_ui.comments_list.clone(),
            cx.processor(move |this, index: usize, _, cx| {
                let Some(comment) = comments.get(index) else {
                    return div().into_any_element();
                };
                let identity = format!("{}\n{}\n{}", comment.author, comment.date, comment.text);
                let key = (slide, index);
                if this
                    .slides_ui
                    .replies
                    .get(&key)
                    .is_none_or(|draft| draft.identity != identity)
                {
                    let input = cx.new(|cx| {
                        let mut input = TextInput::new("", p.dark, cx);
                        input.set_placeholder("Reply…", cx);
                        input
                    });
                    let expected = identity.clone();
                    let subscription =
                        cx.subscribe(&input, move |this, input, _: &Submitted, cx| {
                            let text = input.read(cx).text().trim().to_owned();
                            if text.is_empty() {
                                return;
                            }
                            let matches = match &this.engine {
                                Engine::Slides(editor) => editor
                                    .session
                                    .active()
                                    .and_then(|doc| doc.current_slide())
                                    .filter(|current| current.id == slide)
                                    .and_then(|current| current.comments.get(index))
                                    .is_some_and(|comment| {
                                        format!(
                                            "{}\n{}\n{}",
                                            comment.author, comment.date, comment.text
                                        ) == expected
                                    }),
                                _ => false,
                            };
                            if !matches {
                                this.status =
                                    "The comment changed. Review the thread before replying."
                                        .into();
                                cx.notify();
                                return;
                            }
                            match this.execute(
                                "comment.reply",
                                json!({"index":index,"text":text}),
                                cx,
                            ) {
                                Ok(_) => input.update(cx, |input, cx| {
                                    input.set_text("", cx);
                                    input.clear_history();
                                }),
                                Err(error) => this.status = error,
                            }
                            cx.notify();
                        });
                    this.slides_ui.replies.insert(
                        key,
                        SlideReply {
                            identity,
                            input,
                            _subscription: subscription,
                        },
                    );
                }
                let mut body = ui::column()
                    .w_full()
                    .gap(scaled(6.))
                    .p(scaled(8.))
                    .mb(scaled(6.))
                    .bg(p.surface)
                    .rounded(scaled(8.))
                    .child(
                        ui::row()
                            .child(
                                div()
                                    .size(scaled(24.))
                                    .rounded_full()
                                    .bg(p.accent)
                                    .text_color(p.accent_ink)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(scaled(11.))
                                    .child(comment.initials.clone()),
                            )
                            .child(
                                ui::column()
                                    .gap_0()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(scaled(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(comment.author.clone()),
                                    )
                                    .child(ui::caption(
                                        comment
                                            .date
                                            .replace('T', " ")
                                            .trim_end_matches('Z')
                                            .to_owned(),
                                        p,
                                    )),
                            ),
                    )
                    .child(comment.text.clone());
                for reply in &comment.replies {
                    body = body.child(
                        div()
                            .text_color(p.muted)
                            .child(format!("↳ {}: {}", reply.author, reply.text)),
                    );
                }
                if let Some(draft) = this.slides_ui.replies.get(&key) {
                    body = body.child(div().w_full().min_h(scaled(30.)).child(draft.input.clone()));
                }
                let resolved = comment.resolved;
                body.child(
                    ui::row()
                        .flex_wrap()
                        .child(
                            button(
                                ("slide-comment-resolve", index),
                                if resolved { "Reopen" } else { "Resolve" },
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.command(
                                        "comment.resolve",
                                        json!({"index":index,"resolved":!resolved}),
                                        cx,
                                    )
                                },
                            )),
                        )
                        .child(
                            button(("slide-comment-delete", index), "", p, ButtonVariant::Ghost)
                                .child(slides_icon("delete-comment", p.ink, 16.))
                                .tooltip(move |_, cx| ui::tooltip("Delete", p, cx))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.slides_ui.replies.remove(&key);
                                    this.command("comment.delete", json!({"index":index}), cx);
                                })),
                        ),
                )
                .into_any_element()
            }),
        )
        .flex_1()
        .min_h_0();
        ui::column()
            .relative()
            .w(scaled(self.slides_ui.pane_width))
            .max_w(relative(0.45))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .p(scaled(10.))
            .gap(scaled(8.))
            .bg(p.canvas)
            .border_l_1()
            .border_color(p.line)
            .child(
                ui::row()
                    .child(ui::section_header("Comments", p))
                    .child(div().flex_1())
                    .child(
                        button("slide-comments-close", "×", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.slides_ui.show_comments = false;
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                button(
                    "slide-pane-new-comment",
                    "+ New Comment",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_slide_dialog(SlideDialogKind::Comment, window, cx)
                })),
            )
            .when(count == 0, |pane| {
                pane.child(ui::caption("No comments on this slide.", p))
            })
            .child(rows)
            .child(self.slides_pane_resize_handle(cx))
            .into_any_element()
    }
}
