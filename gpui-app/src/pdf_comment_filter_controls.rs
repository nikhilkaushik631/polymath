//! Original Comments More options and independent filter categories.
use super::*;
impl PdfView {
    pub(in crate::pdf_view::comments_view) fn comment_filter_controls(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        let mut menu = div()
            .id("comment-filter-menu")
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .max_h(scaled(350.))
            .overflow_y_scroll()
            .gap(scaled(3.))
            .p(scaled(7.))
            .border_1()
            .border_color(p.line)
            .rounded(scaled(5.))
            .bg(p.surface);
        if self.comments.options_menu {
            menu = menu.child(ui::caption("Sort by", p));
            for (sort, label) in [
                (SortBy::Page, "Page"),
                (SortBy::Author, "Author"),
                (SortBy::Date, "Date"),
                (SortBy::Type, "Type"),
                (SortBy::Color, "Colour"),
            ] {
                menu = menu.child(
                    ui::button(
                        SharedString::from(format!("comment-sort-{label}")),
                        format!(
                            "{} {label}",
                            if self.comments.filters.sort == sort {
                                "●"
                            } else {
                                "○"
                            }
                        ),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .flex_shrink_0()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.comments.filters.sort = sort;
                        this.comments.visible_count = 100;
                        this.comments.options_menu = false;
                        cx.notify();
                    })),
                );
            }
            menu = menu
                .child(
                    ui::button(
                        "comment-hide-all",
                        if self.comments.hidden {
                            "Show all comments"
                        } else {
                            "Hide all comments"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .flex_shrink_0()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_comment_visibility(cx))),
                )
                .child(
                    ui::button("comment-summary", "", p, ButtonVariant::Ghost)
                        .w_full()
                        .min_w_0()
                        .h_auto()
                        .min_h(scaled(30.))
                        .py(scaled(5.))
                        .whitespace_normal()
                        .justify_start()
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_normal()
                                .child("Create PDF comment summary…"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.open_comment_summary(cx))),
                );
            for (command, label) in [
                ("comment.export", "Export all to data file…"),
                ("comment.import", "Import comments…"),
            ] {
                menu = menu.child(
                    ui::button(
                        SharedString::from(format!("comment-data-{command}")),
                        label,
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .flex_shrink_0()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.comments.options_menu = false;
                        this.run_tool(command, window, cx);
                    })),
                );
            }
        } else {
            for (category, label) in [
                (Category::Type, "Type"),
                (Category::Author, "Author"),
                (Category::Status, "Status"),
                (Category::Color, "Colour"),
                (Category::Checkmark, "Checkmark"),
            ] {
                menu = menu.child(ui::caption(label, p).flex_shrink_0());
                for (index, value) in self
                    .comments
                    .filters
                    .options(category, &self.info.annotations)
                    .into_iter()
                    .enumerate()
                {
                    let shown = self.comments.filters.shown(category, &value);
                    let label = match category {
                        Category::Author if value.is_empty() => "Unknown author".into(),
                        Category::Color if value.is_empty() => "No colour".into(),
                        Category::Color => format!("#{value}"),
                        _ => value.clone(),
                    };
                    let mut control = ui::button(
                        SharedString::from(format!("comment-filter-{}-{index}", category as u8)),
                        format!("{} {label}", if shown { "☑" } else { "☐" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .flex_shrink_0();
                    if category == Category::Color {
                        if let Ok(color) = u32::from_str_radix(&value, 16) {
                            control = control.child(
                                div()
                                    .size(scaled(12.))
                                    .flex_shrink_0()
                                    .bg(gpui::rgb(color))
                                    .border_1()
                                    .border_color(p.line),
                            );
                        }
                    }
                    menu = menu.child(control.on_click(cx.listener(move |this, _, _, cx| {
                        this.comments.filters.toggle(category, value.clone());
                        this.comments.visible_count = 100;
                        cx.notify();
                    })));
                }
            }
            if self.comments.filters.active() {
                menu = menu.child(
                    ui::button(
                        "comment-filter-reset",
                        "Show all",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .flex_shrink_0()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.comments.filters.clear();
                        this.comments.visible_count = 100;
                        cx.notify();
                    })),
                );
            }
        }
        menu.into_any_element()
    }
}
