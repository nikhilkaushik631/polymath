//! No-document PDF Tools workspace, matching the original host_tools_empty view.
use super::*;
impl Shell {
    pub(super) fn select_empty_tool(&mut self, group: &'static str, cx: &mut Context<Self>) {
        self.pending_tool_group = Some(group.into());
        if group == "combine" {
            self.show_combine(cx);
        } else {
            cx.notify();
        }
    }
    pub(super) fn render_tools_landing(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let p = Palette::new(self.preferences.dark, WorkspaceAccent::Tools);
        let selected = self
            .pending_tool_group
            .as_deref()
            .and_then(|id| pdfcraft_engine::catalog::group(id));
        let mut sidebar = ui::column()
            .gap_0()
            .id("tools-empty-catalog")
            .w(scaled(208.))
            .h_full()
            .min_h_0()
            .flex_shrink_0()
            .overflow_y_scroll()
            .pl(scaled(14.))
            .pr(scaled(10.))
            .pt(scaled(12.))
            .pb(scaled(10.))
            .bg(p.surface)
            .border_r_1()
            .border_color(p.line)
            .child(
                ui::row()
                    .h(scaled(26.))
                    .when(selected.is_some(), |row| {
                        row.child(
                            ui::button("tools-catalog-back", "", p, ButtonVariant::Ghost)
                                .p_0()
                                .w(scaled(26.))
                                .child(ui::icon("chevron-left", p.ink, 16.))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.pending_tool_group = None;
                                    this.utility = None;
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .text_size(scaled(15.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(selected.map_or("Tool catalog", |g| g.label)),
                    ),
            );
        if let Some(group) = selected {
            for section in group.sections {
                sidebar = sidebar.child(ui::caption(section.title, p));
                for item in section.items {
                    let command = item.command;
                    let availability = item.availability;
                    let (chip, tip) = match availability {
                        pdfcraft_engine::catalog::Availability::Ready => {
                            ("Ready", "Available".to_owned())
                        }
                        pdfcraft_engine::catalog::Availability::Planned(milestone) => {
                            (milestone, format!("Planned for milestone {milestone}"))
                        }
                        pdfcraft_engine::catalog::Availability::Provider => {
                            ("AI", "Needs a configured provider".to_owned())
                        }
                    };
                    sidebar = sidebar.child(
                        ui::button(
                            SharedString::from(format!("empty-{command}")),
                            "",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .w_full()
                        .h(scaled(34.))
                        .px(scaled(6.))
                        .justify_start()
                        .font_weight(FontWeight::NORMAL)
                        .child(ui::icon(item.icon, p.ink, 17.))
                        .child(
                            div()
                                .flex_1()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_size(scaled(13.))
                                .child(item.label),
                        )
                        .child(ui::badge(chip, p).text_size(scaled(9.5)))
                        .tooltip(move |_, cx| ui::tooltip(tip.clone(), p, cx))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                if let pdfcraft_engine::catalog::Availability::Planned(milestone) =
                                    availability
                                {
                                    this.notice = Some(format!(
                                        "This tool is planned for milestone {milestone}."
                                    ));
                                    cx.notify();
                                    return;
                                }
                                if availability == pdfcraft_engine::catalog::Availability::Provider
                                {
                                    this.notice =
                                        Some("This tool needs a configured provider.".into());
                                    cx.notify();
                                    return;
                                }
                                if command == "page.combine" {
                                    this.show_combine(cx);
                                    if let Some(view) = &this.combine {
                                        view.update(cx, |view, cx| view.add_files(cx));
                                    }
                                } else {
                                    this.open_file(&OpenFile, window, cx);
                                }
                            },
                        )),
                    );
                }
            }
        } else {
            for (title, ids) in [
                ("PDF TOOLS", pdfcraft_engine::catalog::PDF_TOOL_IDS),
                (
                    "EDITING & REVIEW",
                    pdfcraft_engine::catalog::DOCUMENT_TOOL_IDS,
                ),
            ] {
                sidebar = sidebar.child(div().mt(scaled(12.)).child(ui::caption(title, p)));
                for id in ids {
                    if let Some(group) = pdfcraft_engine::catalog::group(id) {
                        let id = group.id;
                        sidebar = sidebar.child(
                            ui::button(
                                SharedString::from(format!("empty-group-{id}")),
                                "",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .w_full()
                            .h(scaled(34.))
                            .px(scaled(6.))
                            .justify_start()
                            .font_weight(FontWeight::NORMAL)
                            .child(ui::icon(group.icon, p.ink, 19.))
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_size(scaled(13.5))
                                    .child(group.label),
                            )
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.select_empty_tool(id, cx)),
                            ),
                        );
                    }
                }
            }
        }
        if self.utility == Some(Utility::PdfCombine) {
            return ui::row()
                .size_full()
                .gap_0()
                .items_start()
                .child(sidebar)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .children(self.combine.clone()),
                )
                .into_any_element();
        }
        let width = (f32::from(window.viewport_size().width) / 1.25 - 208. - 56.).clamp(1., 1030.);
        let wide = width >= 750.;
        let card_width = if wide { (width - 28.) / 3. } else { width };
        let mut cards = ui::row()
            .items_start()
            .gap(scaled(if wide { 14. } else { 12. }))
            .when(!wide, |row| row.flex_col());
        for (index, title, description, action, group) in [
            (
                "01",
                "Edit a PDF",
                "Change text, add marks or sign a document.",
                "Choose a PDF…",
                "edit",
            ),
            (
                "02",
                "Combine files",
                "Bring several files together in one PDF.",
                "Open combine  →",
                "combine",
            ),
            (
                "03",
                "Compress a PDF",
                "Make a smaller copy and keep the original.",
                "Open compress  →",
                "compress",
            ),
        ] {
            cards = cards.child(
                ui::column()
                    .w(scaled(card_width))
                    .min_h(scaled(186.))
                    .flex_shrink_0()
                    .p(scaled(18.))
                    .gap_0()
                    .rounded(scaled(11.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .text_size(scaled(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.accent)
                            .child(index),
                    )
                    .child(
                        div()
                            .mt(scaled(11.))
                            .text_size(scaled(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(scaled(5.))
                            .text_size(scaled(12.))
                            .text_color(p.muted)
                            .child(description),
                    )
                    .child(
                        ui::button(
                            SharedString::from(format!("tools-card-{index}")),
                            action,
                            p,
                            ButtonVariant::Ghost,
                        )
                        .mt(scaled(16.))
                        .px_0()
                        .justify_start()
                        .text_size(scaled(12.))
                        .text_color(p.accent)
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.select_empty_tool(group, cx);
                                if group == "edit" {
                                    this.open_file(&OpenFile, window, cx);
                                }
                            },
                        )),
                    ),
            );
        }
        let mut more = ui::row()
            .flex_wrap()
            .items_start()
            .content_start()
            .flex_shrink_0()
            .mt(scaled(8.));
        for (id, label) in [
            ("organize", "Organize pages"),
            ("scan", "Scan & OCR"),
            ("protect", "Protect"),
            ("redact", "Redact"),
            ("export", "Export"),
        ] {
            more = more.child(
                ui::button(id, label, p, ButtonVariant::Secondary)
                    .on_click(cx.listener(move |this, _, _, cx| this.select_empty_tool(id, cx))),
            );
        }
        let body = ui::column()
            .max_w(scaled(1086.))
            .px(scaled(28.))
            .pt(scaled(30.))
            .pb(scaled(28.))
            .gap_0()
            .child(
                div()
                    .text_size(scaled(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.accent)
                    .child("DOCUMENT WORKSPACE"),
            )
            .child(
                div()
                    .mt(scaled(8.))
                    .text_size(scaled(30.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Work with PDFs"),
            )
            .child(
                div()
                    .mt(scaled(7.))
                    .text_size(scaled(13.))
                    .text_color(p.muted)
                    .child("Edit, arrange, combine and compress files on this Mac."),
            )
            .child(div().mt(scaled(27.)).child(cards))
            .child(
                div()
                    .mt(scaled(18.))
                    .text_size(scaled(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.muted)
                    .child("MORE TOOLS"),
            )
            .child(more);
        ui::row()
            .size_full()
            .gap_0()
            .items_start()
            .bg(p.canvas)
            .text_color(p.ink)
            .child(sidebar)
            .child(
                div()
                    .id("empty-tools-scroll")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .child(body),
            )
            .into_any_element()
    }
}
