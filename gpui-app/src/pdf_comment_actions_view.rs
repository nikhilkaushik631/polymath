//! Original Comments-only summary dialog and visibility action.
//! Uses the existing generated-document host and retained PDF render generation.
use super::*;
use pdfcraft_engine::SummarySort;

pub(super) struct SummaryDialog {
    sort: SummarySort,
    choices: bool,
    focus: FocusHandle,
    pending_focus: bool,
}
impl SummaryDialog {
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        if self.pending_focus {
            window.focus(&self.focus);
            self.pending_focus = false;
        }
    }
}
impl PdfView {
    pub(in crate::pdf_view) fn open_comment_summary(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.notice = Some("Wait for the current PDF operation to finish".into());
            cx.notify();
            return;
        }
        if self.comments.has_draft() {
            self.notice =
                Some("Post, apply, or cancel comment drafts before creating a summary".into());
            cx.notify();
            return;
        }
        self.comments.options_menu = false;
        self.notice = None;
        self.comments.summary = Some(SummaryDialog {
            sort: self.comments.summary_sort,
            choices: false,
            focus: cx.focus_handle(),
            pending_focus: true,
        });
        cx.notify();
    }
    fn create_comment_summary(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &self.comments.summary else {
            return;
        };
        if self.busy {
            return;
        }
        let sort = dialog.sort;
        self.comments.summary_sort = sort;
        let session = self.session.clone();
        self.busy = true;
        self.notice = None;
        cx.notify();
        let task = cx.background_executor().spawn(async move {
            session
                .lock()
                .map_err(|_| "Could not access PDF".to_owned())?
                .create_comment_summary(sort)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok((name, document)) => {
                        this.comments.summary = None;
                        this.advanced_focus = true;
                        cx.emit(Created {
                            name,
                            document: Arc::new(Mutex::new(document)),
                        });
                    }
                    Err(error) => this.notice = Some(error),
                }
                if this.pending {
                    this.pending = false;
                    this.load_page(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(in crate::pdf_view) fn toggle_comment_visibility(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let hidden = !self.comments.hidden;
        let session = self.session.clone();
        self.busy = true;
        self.comments.options_menu = false;
        let task = cx.background_executor().spawn(async move {
            let mut document = session
                .lock()
                .map_err(|_| "Could not access PDF".to_owned())?;
            document.set_comments_hidden(hidden)?;
            Ok::<_, String>(Snapshot::read(&document))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(snapshot) => {
                        this.apply_snapshot(snapshot);
                        this.pending = false;
                        this.comments.hidden = hidden;
                        this.load_page(cx);
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(in crate::pdf_view) fn comment_summary_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(dialog) = &self.comments.summary else {
            return div().into_any_element();
        };
        let p = self.palette();
        let mut card = div()
            .flex()
            .flex_col()
            .w(scaled(500.))
            .max_w_full()
            .max_h_full()
            .min_h_0()
            .min_w_0()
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
                    .child("Summarize Options"),
            )
            .child(ui::caption("Choose a layout:", p))
            .child(div().child("● Comments only"))
            .child(ui::caption("Sort comments by:", p))
            .child(
                ui::button(
                    "comment-summary-sort",
                    format!("{} ▾", dialog.sort.name()),
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.busy {
                        if let Some(dialog) = &mut this.comments.summary {
                            dialog.choices = !dialog.choices;
                        }
                        cx.notify();
                    }
                })),
            );
        if dialog.choices {
            for sort in SummarySort::ALL {
                card = card.child(
                    ui::button(
                        SharedString::from(format!("comment-summary-sort-{}", sort.name())),
                        sort.name(),
                        p,
                        if dialog.sort == sort {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.comments.summary {
                            dialog.sort = sort;
                            dialog.choices = false;
                        }
                        cx.notify();
                    })),
                );
            }
        }
        if self.busy {
            card = card.child(ui::caption("Creating PDF comment summary…", p));
        }
        if let Some(error) = &self.notice {
            card = card.child(ui::caption(error.clone(), p));
        }
        card = card.child(
            div()
                .flex()
                .justify_end()
                .flex_wrap()
                .gap(scaled(8.))
                .child(
                    ui::button(
                        "comment-summary-cancel",
                        "Cancel",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.busy {
                            this.comments.summary = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }
                    })),
                )
                .child(
                    ui::button(
                        "comment-summary-create",
                        "Create PDF Comment Summary",
                        p,
                        ButtonVariant::Primary,
                    )
                    .opacity(if self.busy { 0.4 } else { 1. })
                    .on_click(cx.listener(|this, _, _, cx| this.create_comment_summary(cx))),
                ),
        );
        div()
            .id("comment-summary-backdrop")
            .key_context("PdfCommentSummary")
            .track_focus(&dialog.focus)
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
                    this.comments.summary = None;
                    window.focus(&this.focus);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(card)
            .into_any_element()
    }
}
