//! Original Comments task pane, with visible rows measured by GPUI's list.
use super::*;

impl EditorView {
    pub(super) fn sheet_comments_pane(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let keys: Vec<CellRef> = match &self.engine {
            Engine::Sheets(editor) => editor
                .session
                .active()
                .and_then(|doc| doc.wb.active())
                .map(|sheet| sheet.comments.keys().copied().collect())
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        if self.sheet_ui.comments_list.item_count() != keys.len() {
            self.sheet_ui.comments_list.reset(keys.len());
        }
        let count = keys.len();
        let rows = list(
            self.sheet_ui.comments_list.clone(),
            cx.processor(move |view, index: usize, _, cx| {
                let Some(cell) = keys.get(index).copied() else {
                    return div().into_any_element();
                };
                let comment = match &view.engine {
                    Engine::Sheets(editor) => editor
                        .session
                        .active()
                        .and_then(|doc| doc.wb.active())
                        .and_then(|sheet| sheet.comments.get(&cell))
                        .cloned(),
                    _ => None,
                };
                let Some(comment) = comment else {
                    return div().into_any_element();
                };
                let address = cell.a1();
                let mut body = div()
                    .id(("sheet-comment", index))
                    .flex()
                    .flex_col()
                    .gap(scaled(6.))
                    .p(scaled(8.))
                    .mb(scaled(6.))
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(6.))
                    .bg(p.surface)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(scaled(6.))
                            .child(
                                div()
                                    .id(("sheet-comment-cell", index))
                                    .cursor_pointer()
                                    .text_color(p.accent)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(address.clone())
                                    .on_click(cx.listener(move |view, _, window, cx| {
                                        view.sheet_select(cell, false, cx);
                                        view.sheet_move(0, 0, false, cx);
                                        window.focus(&view.sheet_ui.focus);
                                    })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_ellipsis()
                                    .text_color(p.muted)
                                    .child(comment.author.clone()),
                            ),
                    )
                    .when(comment.resolved, |body| {
                        body.child(div().text_color(p.accent).child("Resolved"))
                    })
                    .child(comment.text.clone());
                for (author, text) in &comment.replies {
                    body = body.child(
                        div()
                            .text_color(p.muted)
                            .child(format!("↳ {author}: {text}")),
                    );
                }
                body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(
                            button(
                                SharedString::from(format!("sheet-comment-reply-{index}")),
                                "Reply",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |view, _, _, cx| {
                                    view.sheet_select(cell, false, cx);
                                    if !view.draft {
                                        view.sheet_run("dialog:review.replyComment", json!({}), cx);
                                    }
                                },
                            )),
                        )
                        .child(view.sheet_button(
                            if comment.resolved {
                                "Reopen"
                            } else {
                                "Resolve"
                            },
                            "review.resolveComment",
                            json!({"cell":address,"resolved":!comment.resolved}),
                            cx,
                        ))
                        .child(view.sheet_button(
                            "Delete",
                            "review.deleteComment",
                            json!({"cell":address}),
                            cx,
                        )),
                )
                .into_any_element()
            }),
        )
        .flex_1()
        .min_h_0();
        div()
            .id("sheet-comments-pane")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(scaled(220.))
            .max_w(relative(0.45))
            .min_h_0()
            .border_l_1()
            .border_color(p.line)
            .bg(p.canvas)
            .p(scaled(10.))
            .gap(scaled(8.))
            .text_size(scaled(11.5))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(scaled(15.))
                            .child("Comments"),
                    )
                    .child(
                        div()
                            .id("sheet-comments-close")
                            .cursor_pointer()
                            .child(sheet_icons::element(sheet_icons::Icon::Close, p.muted, 16.))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.sheet_ui.comments = false;
                                cx.notify();
                            })),
                    ),
            )
            .when(count == 0, |pane| {
                pane.child("No comments on this sheet yet. Select a cell and choose New Comment.")
            })
            .child(rows)
            .into_any_element()
    }
}
