//! Original Whiteboard landing state and saved-board Open/Rename rows.
use super::*;

impl WhiteboardView {
    pub(super) fn original_board_library(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut body = div()
            .mx_auto()
            .max_w(scaled(850.0))
            .flex()
            .flex_col()
            .gap(scaled(24.0))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap(scaled(12.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(scaled(28.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Whiteboards"),
                            )
                            .child(
                                div()
                                    .text_size(scaled(13.0))
                                    .text_color(p.muted)
                                    .child("Your boards are saved on this Mac."),
                            ),
                    )
                    .child(
                        button("new-board", "New board", p, ButtonVariant::Primary)
                            .min_w(scaled(120.0))
                            .h(scaled(38.0))
                            .flex_shrink_0()
                            .opacity(if self.blocked { 0.45 } else { 1.0 })
                            .on_click(cx.listener(|v, _, window, cx| {
                                v.start_board_from_library(window, cx)
                            })),
                    ),
            );
        if !self.status.is_empty() {
            body = body.child(div().text_color(p.accent).child(self.status.clone()));
        }
        body = body.child(
            div()
                .text_size(scaled(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.muted)
                .child(if self.has_saved_boards {
                    "SAVED BOARDS"
                } else {
                    "GET STARTED"
                }),
        );
        if !self.has_saved_boards {
            body = body.child(
                div()
                    .p(scaled(20.0))
                    .rounded(scaled(12.0))
                    .border_1()
                    .border_color(p.line)
                    .bg(p.surface)
                    .child(
                        div()
                            .text_size(scaled(17.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("A fresh canvas is ready"),
                    )
                    .child(
                        div()
                            .mt(scaled(4.0))
                            .text_color(p.muted)
                            .child(if self.blocked {
                                "Resolve the saved-board error before creating another board."
                            } else {
                                "Create a board to draw, write notes and add images."
                            }),
                    ),
            );
        } else {
            let mut cards = div().flex().flex_col().gap(scaled(8.0));
            for board in &self.data.boards {
                let id = board.id;
                let count = board.objects.len();
                let detail = format!(
                    "{} {}{}",
                    count,
                    if count == 1 { "item" } else { "items" },
                    if self.data.active == id {
                        " · Last open"
                    } else {
                        ""
                    }
                );
                cards = cards.child(
                    div()
                        .id(("library-board", id))
                        .h(scaled(76.0))
                        .px(scaled(16.0))
                        .rounded(scaled(10.0))
                        .border_1()
                        .border_color(p.line)
                        .bg(p.surface)
                        .flex()
                        .items_center()
                        .gap(scaled(8.0))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(scaled(10.0))
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(scaled(15.0))
                                        .child(board.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(scaled(11.0))
                                        .text_color(p.muted)
                                        .child(detail),
                                ),
                        )
                        .child(
                            button(
                                ("library-rename", id),
                                "Rename",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .w(scaled(76.0))
                            .h(scaled(34.0))
                            .flex_shrink_0()
                            .on_click(cx.listener(
                                move |v, _, window, cx| {
                                    if !v.commit_note(cx) {
                                        return;
                                    }
                                    v.open_board(id, cx);
                                    v.renaming = false;
                                    v.rename_board(cx);
                                    v.sidebar_open = true;
                                    window.focus(&v.text.focus_handle(cx));
                                },
                            )),
                        )
                        .child(
                            button(("library-open", id), "Open", p, ButtonVariant::Primary)
                                .w(scaled(76.0))
                                .h(scaled(34.0))
                                .flex_shrink_0()
                                .on_click(cx.listener(move |v, _, _, cx| v.open_board(id, cx))),
                        ),
                );
            }
            body = body.child(cards);
        }
        div()
            .id("whiteboard-library")
            .size_full()
            .overflow_y_scroll()
            .p(scaled(26.0))
            .bg(p.canvas)
            .text_color(p.ink)
            .child(body)
            .into_any_element()
    }
    pub(super) fn start_board_from_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.loading || self.blocked || !self.commit_note(cx) {
            return;
        }
        if self.has_saved_boards {
            self.new_board(cx);
        } else {
            self.has_saved_boards = true;
            self.library_open = false;
            self.edited(cx);
        }
        self.sidebar_open = true;
        self.renaming = false;
        self.rename_board(cx);
        window.focus(&self.text.focus_handle(cx));
        cx.notify();
    }
}

impl WhiteboardView {
    fn confirm_board_delete(&mut self, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        if self.renaming {
            self.rename_board(cx);
        }
        if self.data.boards.len() == 1 {
            self.remember();
            if let Some(board) = self.data.board_mut() {
                board.objects.clear();
            }
        } else {
            let id = self.data.active;
            self.data.boards.retain(|b| b.id != id);
            if let Some(board) = self.data.boards.first() {
                self.data.active = board.id;
            }
            self.undo.clear();
            self.redo.clear();
        }
        self.delete_pending = false;
        self.show_board_actions = false;
        self.selected.clear();
        self.draft.clear();
        self.drag_start = None;
        self.handle_drag = None;
        self.marquee = None;
        self.sync_note(cx);
        self.edited(cx);
    }
    pub(super) fn board_action_popup(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.delete_pending {
            let clear = self.data.boards.len() == 1;
            return Some(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(rgba(0x00000044))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(scaled(350.0))
                            .max_w(relative(0.95))
                            .p(scaled(20.0))
                            .rounded(scaled(8.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.line)
                            .flex()
                            .flex_col()
                            .gap(scaled(12.0))
                            .child(
                                div()
                                    .text_size(scaled(18.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(if clear {
                                        "Clear this board?"
                                    } else {
                                        "Delete this board?"
                                    }),
                            )
                            .child("This removes its drawings, notes and images.")
                            .child(
                                div()
                                    .flex()
                                    .gap(scaled(8.0))
                                    .child(
                                        button(
                                            "cancel-board-delete",
                                            "Cancel",
                                            p,
                                            ButtonVariant::Secondary,
                                        )
                                        .on_click(
                                            cx.listener(|v, _, window, cx| {
                                                v.delete_pending = false;
                                                window.focus(&v.focus);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        button(
                                            "confirm-board-delete",
                                            if clear { "Clear board" } else { "Delete board" },
                                            p,
                                            ButtonVariant::Primary,
                                        )
                                        .on_click(
                                            cx.listener(|v, _, window, cx| {
                                                v.confirm_board_delete(cx);
                                                window.focus(&v.focus);
                                            }),
                                        ),
                                    ),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if !self.show_board_actions {
            return None;
        }
        Some(
            div()
                .absolute()
                .occlude()
                .left(scaled(14.0))
                .top(scaled(130.0))
                .w(scaled(185.0))
                .p(scaled(8.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(6.0))
                .flex()
                .flex_col()
                .gap(scaled(6.0))
                .child(
                    button(
                        "board-action-rename",
                        "Rename board",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(|v, _, window, cx| {
                        v.show_board_actions = false;
                        if !v.renaming {
                            v.rename_board(cx);
                        }
                        window.focus(&v.text.focus_handle(cx));
                        cx.notify();
                    })),
                )
                .child(
                    button(
                        "board-action-delete",
                        if self.data.boards.len() == 1 {
                            "Clear board…"
                        } else {
                            "Delete board…"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.show_board_actions = false;
                        v.delete_pending = true;
                        cx.notify();
                    })),
                )
                .child(
                    button("board-actions-close", "Close", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|v, _, _, cx| {
                            v.show_board_actions = false;
                            cx.notify();
                        }),
                    ),
                )
                .into_any_element(),
        )
    }
}

/// Original 80-character names also respect the persisted 200-byte schema limit.
pub(super) fn bounded_title(text: &str) -> String {
    let mut bytes = 0;
    text.chars()
        .take(80)
        .take_while(|c| {
            bytes += c.len_utf8();
            bytes <= 200
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::{BoardFile, bounded_title};
    #[test]
    fn unicode_board_rename_round_trips_the_existing_storage_schema() {
        let path = std::env::temp_dir().join(format!(
            "gpui-board-title-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut data = BoardFile::default();
        data.boards[0].title = bounded_title(&"🧪".repeat(100));
        data.save(&path).unwrap();
        let restored = BoardFile::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(restored.boards[0].title, data.boards[0].title);
        assert_eq!(restored.boards[0].title.chars().count(), 50);
    }
}
