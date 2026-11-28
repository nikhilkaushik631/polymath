//! Reader landing elements ported from src/home.rs.
use super::*;
impl Shell {
    pub(super) fn render_reader_home(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let p = Palette::new(self.preferences.dark, WorkspaceAccent::Reader);
        let narrow = f32::from(window.viewport_size().width) / 1.25 < 760.0;
        let mut content = ui::column()
            .p(scaled(if narrow { 20.0 } else { 30.0 }))
            .gap(scaled(18.0));
        let mut heading = ui::row().items_start().justify_between().child(
            ui::column()
                .gap(scaled(6.0))
                .child(
                    div()
                        .text_size(scaled(27.0))
                        .font_weight(FontWeight::BOLD)
                        .child("Reader"),
                )
                .child(ui::caption("A quiet place for everything you open.", p)),
        );
        let open = |id| {
            ui::button(id, "Open a file…", p, ButtonVariant::Primary)
                .h(scaled(38.0))
                .on_click(cx.listener(|this, _, window, cx| this.open_file(&OpenFile, window, cx)))
        };
        if !self.preferences.recents.is_empty() || !self.preferences.favorites.is_empty() {
            heading = heading.child(open("reader-heading-open"));
        }
        content = content.child(heading);
        if self.preferences.recents.is_empty() && self.preferences.favorites.is_empty() {
            let text=ui::column().flex_1().gap(scaled(12.0))
                .child(div().text_size(scaled(10.0)).text_color(p.accent).child("OPEN IN READER"))
                .child(div().text_size(scaled(20.0)).font_weight(FontWeight::SEMIBOLD).child("Read the file. Keep the original."))
                .child(ui::caption("PDFs, documents, code, images, audio and video. Drop a file anywhere in this window.",p));
            content = content.child(
                ui::surface(p)
                    .p(scaled(24.0))
                    .rounded(scaled(14.0))
                    .bg(p.accent.opacity(if p.dark { 0.11 } else { 0.06 }))
                    .child(
                        ui::row()
                            .when(narrow, |v| v.flex_col().items_start())
                            .gap(scaled(22.0))
                            .child(text)
                            .child(open("reader-empty-open")),
                    ),
            );
        } else {
            for (section, icon, paths, favorites) in [
                ("Favorites", "star", &self.preferences.favorites, true),
                ("Recent files", "clock", &self.preferences.recents, false),
            ] {
                if paths.is_empty() {
                    continue;
                }
                content = content.child(
                    ui::row()
                        .gap(scaled(8.0))
                        .child(ui::icon(icon, p.muted, 17.0))
                        .child(ui::section_header(section, p))
                        .child(ui::caption(paths.len().to_string(), p)),
                );
                let mut rows = ui::column()
                    .gap_0()
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(10.0));
                for (index, path) in paths.iter().enumerate() {
                    let path = path.clone();
                    let remove = path.clone();
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let kind = FileKind::for_path(&path);
                    let format = path
                        .extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_uppercase();
                    let details = self
                        .preferences
                        .reading_positions
                        .get(&path)
                        .map(|position| format!("{} · Page {}", format, position.page + 1))
                        .unwrap_or(format);
                    let file_icon = match kind {
                        FileKind::Image => "image",
                        FileKind::Audio => "music",
                        FileKind::Video => "video",
                        FileKind::Archive => "archive",
                        _ => "file-text",
                    };
                    let mut row = ui::row()
                        .h(scaled(62.0))
                        .gap_0()
                        .border_b_1()
                        .border_color(p.line)
                        .child(
                            ui::button(
                                (
                                    if favorites {
                                        "favorite-open"
                                    } else {
                                        "recent-open"
                                    },
                                    index,
                                ),
                                "",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .justify_start()
                            .gap(scaled(14.0))
                            .overflow_hidden()
                            .child(ui::icon(file_icon, p.accent, 22.0))
                            .child(
                                ui::column()
                                    .flex_1()
                                    .gap(scaled(3.0))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .text_size(scaled(13.0))
                                            .whitespace_nowrap()
                                            .child(name),
                                    )
                                    .child(ui::caption(
                                        path.parent()
                                            .map(|p| p.to_string_lossy().into_owned())
                                            .unwrap_or_default(),
                                        p,
                                    )),
                            )
                            .when(!narrow, |v| v.child(ui::caption(details, p)))
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.open_paths(vec![path.clone()], cx),
                            )),
                        );
                    if favorites {
                        row = row.child(
                            ui::button(("unfavorite", index), "", p, ButtonVariant::Ghost)
                                .w(scaled(38.0))
                                .px_0()
                                .child(ui::icon("star", p.accent, 17.0))
                                .tooltip(move |_, cx| ui::tooltip("Remove from Favorites", p, cx))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.preferences.favorites.retain(|p| p != &remove);
                                    this.save_preferences();
                                    cx.notify();
                                })),
                        );
                    }
                    rows = rows.child(row);
                }
                content = content.child(
                    div()
                        .id(if favorites {
                            "reader-favorites"
                        } else {
                            "reader-recents"
                        })
                        .when(favorites, |v| v.max_h(scaled(264.0)).overflow_y_scroll())
                        .child(rows),
                );
            }
        }
        div()
            .id("reader-landing")
            .size_full()
            .overflow_y_scroll()
            .child(content)
            .into_any_element()
    }
}
