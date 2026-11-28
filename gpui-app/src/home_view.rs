//! Layout port of src/home_view.rs. Geometry stays in legacy logical units.
use super::*;
use gpui::{relative, rgb, svg};
fn icon(name: &'static str, color: gpui::Hsla, edge: f32) -> gpui::Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(scaled(edge))
        .text_color(color)
}
impl Shell {
    pub(super) fn render_home(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let p = self.palette();
        let logical = f32::from(window.viewport_size().width) / 1.25;
        let padding = if logical < 620.0 { 18.0 } else { 30.0 };
        let width = logical - padding * 2.0;
        let compact = width < 560.0;
        let surface = gpui::Hsla::from(rgb(if p.dark { 0x232323 } else { 0xededed }));
        let mut content = ui::column().w_full().gap_0().p(scaled(padding));
        let hero = div()
            .relative()
            .w(scaled(width))
            .h(scaled(if compact { 174.0 } else { 158.0 }))
            .flex_shrink_0()
            .rounded(scaled(14.0))
            .border_1()
            .border_color(rgb(0x4a6f82))
            .bg(rgb(if p.dark { 0x1c3240 } else { 0x224050 }))
            .child(
                div()
                    .absolute()
                    .left(scaled(5.0))
                    .top(scaled(23.0))
                    .bottom(scaled(23.0))
                    .w(scaled(3.0))
                    .bg(rgb(0x87bcda)),
            )
            .child(
                div()
                    .absolute()
                    .left(scaled(30.0))
                    .right(scaled(30.0))
                    .top(scaled(22.0))
                    .text_size(scaled(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0x9acde4))
                    .child("OPEN YOUR WORK"),
            )
            .child(
                div()
                    .absolute()
                    .left(scaled(30.0))
                    .right(scaled(30.0))
                    .top(scaled(43.0))
                    .text_size(scaled(if compact { 23.0 } else { 30.0 }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child(if compact {
                        "Open your work."
                    } else {
                        "Everything starts with a file."
                    }),
            )
            .child(
                div()
                    .absolute()
                    .left(scaled(30.0))
                    .right(scaled(30.0))
                    .top(scaled(if compact { 79.0 } else { 81.0 }))
                    .text_size(scaled(13.0))
                    .text_color(rgb(0xcedfe7))
                    .child(if compact {
                        "Recent files and tools are below."
                    } else {
                        "Pick up recent work or choose a tool below."
                    }),
            )
            .child(
                div()
                    .absolute()
                    .left(scaled(30.0))
                    .bottom(scaled(12.0))
                    .flex()
                    .items_center()
                    .gap(scaled(18.0))
                    .child(
                        div()
                            .id("home-open")
                            .tab_index(0)
                            .flex()
                            .items_center()
                            .w(scaled(208.0))
                            .h(scaled(42.0))
                            .rounded(scaled(10.0))
                            .border_1()
                            .border_color(rgb(0xd0ebf5))
                            .bg(rgb(0xf0f9fc))
                            .text_color(rgb(0x183441))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xdef2fa)))
                            .focus(|s| s.border_2().border_color(gpui::white()))
                            .child(div().ml(scaled(16.0)).child(icon(
                                "reader",
                                rgb(0x25576f).into(),
                                18.0,
                            )))
                            .child(
                                div()
                                    .ml(scaled(12.0))
                                    .flex_1()
                                    .text_size(scaled(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Open a file"),
                            )
                            .child(
                                div()
                                    .h(scaled(24.0))
                                    .w(scaled(52.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .border_l_1()
                                    .border_color(rgb(0xb5cfdc))
                                    .text_size(scaled(11.0))
                                    .child("⌘O"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_file(&OpenFile, window, cx)
                            })),
                    )
                    .when(!compact, |v| {
                        v.child(
                            div()
                                .text_size(scaled(11.5))
                                .text_color(rgb(0xb2cad6))
                                .child("or drop a file here"),
                        )
                    }),
            );
        content = content.child(hero);
        if !self.preferences.recents.is_empty() {
            content = content.child(
                ui::row()
                    .mt(scaled(20.0))
                    .mb(scaled(10.0))
                    .child(ui::section_header("Continue working", p))
                    .child(ui::caption(
                        format!("{} recent files", self.preferences.recents.len()),
                        p,
                    )),
            );
            let mut recents = div()
                .w_full()
                .rounded(scaled(10.0))
                .bg(surface)
                .border_1()
                .border_color(p.line)
                .overflow_hidden();
            for (index, path) in self.preferences.recents.iter().take(3).enumerate() {
                let path = (*path).clone();
                let name = path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned();
                let parent = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let ext = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_uppercase();
                recents = recents.child(
                    div()
                        .id(("home-recent", index))
                        .tab_index(0)
                        .flex()
                        .items_center()
                        .h(scaled(59.0))
                        .px(scaled(18.0))
                        .gap(scaled(12.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .focus(move |s| s.border_1().border_color(p.accent))
                        .when(width >= 510.0, |v| {
                            v.child(ui::caption(format!("{:02}", index + 1), p))
                        })
                        .child(
                            div()
                                .size(scaled(32.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(scaled(7.0))
                                .bg(p.accent.opacity(0.11))
                                .child(icon("reader", p.accent, 18.0)),
                        )
                        .child(
                            ui::column()
                                .gap(scaled(4.0))
                                .flex_1()
                                .overflow_hidden()
                                .child(div().text_size(scaled(13.5)).child(name))
                                .child(ui::caption(parent, p)),
                        )
                        .when(width >= 510.0, |v| v.child(ui::badge(ext, p)))
                        .child(ui::caption("↗", p))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_paths(vec![path.clone()], cx)
                        })),
                );
            }
            content = content.child(recents);
        }
        content = content.child(
            ui::row()
                .mt(scaled(24.0))
                .mb(scaled(12.0))
                .child(ui::section_header("Your tools", p))
                .child(ui::caption("Choose where to work", p)),
        );
        let choices = [
            (
                "Reader",
                "Preview any file",
                "reader",
                WorkspaceAccent::Reader,
            ),
            (
                "Writer",
                "Documents & notes",
                "writer",
                WorkspaceAccent::Writer,
            ),
            ("Sheets", "Tables & data", "sheets", WorkspaceAccent::Sheets),
            ("Slides", "Presentations", "slides", WorkspaceAccent::Slides),
            (
                "PDF Tools",
                "Edit, sign & convert",
                "tools",
                WorkspaceAccent::Tools,
            ),
            (
                "Images",
                "Photos & graphics",
                "images",
                WorkspaceAccent::Images,
            ),
            ("Video", "Trim & assemble", "video", WorkspaceAccent::Video),
            (
                "Compress",
                "Make files smaller",
                "compress",
                WorkspaceAccent::Compress,
            ),
            (
                "Whiteboard",
                "Draw, arrange & write",
                "whiteboard",
                WorkspaceAccent::Whiteboard,
            ),
            (
                "Music",
                "Listen to local audio",
                "music",
                WorkspaceAccent::Sheets,
            ),
            (
                "Archives",
                "Browse & extract",
                "archive",
                WorkspaceAccent::Images,
            ),
        ];
        let columns = if width >= 900.0 {
            4
        } else if width >= 710.0 {
            3
        } else if width >= 430.0 {
            2
        } else {
            1
        };
        let tile_width = (width - 10.0 * (columns - 1) as f32) / columns as f32;
        for group in choices.chunks(columns) {
            let mut row = ui::row().gap(scaled(10.0)).mb(scaled(10.0));
            for &(label, detail, name, tone) in group {
                let accent = Palette::new(p.dark, tone).accent;
                let tile = div()
                    .id(label)
                    .tab_index(0)
                    .relative()
                    .flex()
                    .items_center()
                    .w(scaled(tile_width))
                    .h(scaled(78.0))
                    .flex_shrink_0()
                    .rounded(scaled(9.0))
                    .border_1()
                    .border_color(p.line)
                    .bg(surface)
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .focus(move |s| s.border_2().border_color(accent))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(scaled(15.0))
                            .w(scaled(2.0))
                            .h(scaled(48.0))
                            .bg(accent.opacity(0.75)),
                    )
                    .child(
                        div()
                            .ml(scaled(15.0))
                            .size(scaled(42.0))
                            .rounded(scaled(8.0))
                            .bg(accent.opacity(if p.dark { 0.17 } else { 0.11 }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(name, accent, 22.0)),
                    )
                    .child(
                        div()
                            .ml(scaled(12.0))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(scaled(8.0))
                            .child(
                                div()
                                    .text_size(scaled(15.0))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(scaled(11.5))
                                    .text_color(p.muted)
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .child(detail),
                            ),
                    )
                    .child(
                        div()
                            .w(scaled(34.0))
                            .text_center()
                            .text_size(scaled(20.0))
                            .text_color(p.muted)
                            .child("›"),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.enter_home_tool(name, window, cx)
                    }));
                row = row.child(tile);
            }
            content = content.child(row);
        }
        let title = self
            .selected_folder
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Library".into());
        content = content.child(
            div()
                .mt(scaled(16.0))
                .mb(scaled(12.0))
                .child(ui::section_header(title, p)),
        );
        let mut sources = ui::row().flex_wrap().gap(scaled(8.0)).child(
            ui::button("recent-source", "Recent files", p, ButtonVariant::Secondary)
                .h(scaled(30.0))
                .rounded_full()
                .text_size(scaled(11.5))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.selected_folder = None;
                    this.library_limit = 100;
                    cx.notify();
                })),
        );
        for (index, path) in self.preferences.folders.iter().enumerate() {
            let path = path.clone();
            let label = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            sources = sources.child(
                ui::button(("folder", index), label, p, ButtonVariant::Secondary)
                    .h(scaled(30.0))
                    .rounded_full()
                    .text_size(scaled(11.5))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.scan_folder(path.clone(), cx)),
                    ),
            );
        }
        sources = sources.child(
            ui::button("add-folder", "+ Add folder", p, ButtonVariant::Secondary)
                .h(scaled(30.0))
                .rounded_full()
                .text_size(scaled(11.5))
                .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
        );
        content = content.child(sources);
        if self.preferences.recents.is_empty() && self.selected_folder.is_none() {
            let mut welcome = ui::row()
                .items_start()
                .mt(scaled(22.0))
                .p(scaled(22.0))
                .rounded(scaled(14.0))
                .border_1()
                .border_color(if p.dark { p.line } else { rgb(0xb4cfdb).into() })
                .bg(rgb(if p.dark { 0x202b31 } else { 0xebf5f9 }));
            welcome = welcome.child(
                ui::column()
                    .w(relative(if width > 680.0 { 0.64 } else { 1.0 }))
                    .gap(scaled(10.0))
                    .child(
                        div()
                            .text_size(scaled(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Keep your work within reach."),
                    )
                    .child(div().text_size(scaled(13.0)).text_color(p.muted).child(
                        "Choose a folder to browse your files here.\nEverything stays on your Mac.",
                    ))
                    .child(
                        ui::button(
                            "choose-folder",
                            "Choose folder…",
                            Palette::new(p.dark, WorkspaceAccent::Reader),
                            ButtonVariant::Primary,
                        )
                        .mt(scaled(4.0))
                        .w(scaled(143.0))
                        .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
                    ),
            );
            if width > 680.0 {
                welcome = welcome.child(
                    ui::column()
                        .flex_1()
                        .border_l_1()
                        .border_color(p.line)
                        .pl(scaled(26.0))
                        .gap(scaled(10.0))
                        .child(
                            div()
                                .text_size(scaled(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child("Already have a file?"),
                        )
                        .child(ui::caption("Drop it anywhere in Polymath.", p))
                        .child(
                            div()
                                .mt(scaled(14.0))
                                .child(ui::caption("PDF   DOCX   XLSX   PPTX\nMD   CSV", p)),
                        ),
                );
            }
            content = content.child(welcome).child(
                ui::row()
                    .justify_between()
                    .mt(scaled(8.0))
                    .child(ui::caption("Or drag a file into this window", p))
                    .child(ui::caption("⌘O  Open file", p)),
            );
        } else {
            content = content.child(
                div()
                    .mt(scaled(12.0))
                    .mb(scaled(10.0))
                    .child(self.library_search.clone()),
            );
            let query = self.library_search.read(cx).text().to_lowercase();
            let mut filters = ui::row().flex_wrap().gap(scaled(6.0));
            for (index, (label, kind)) in [
                ("All", None),
                ("PDF", Some(FileKind::Pdf)),
                ("Documents", Some(FileKind::Writer)),
                ("Sheets", Some(FileKind::Sheets)),
                ("Slides", Some(FileKind::Slides)),
                ("Images", Some(FileKind::Image)),
                ("Audio", Some(FileKind::Audio)),
                ("Video", Some(FileKind::Video)),
                ("Source", Some(FileKind::Text)),
                ("Archives", Some(FileKind::Archive)),
            ]
            .into_iter()
            .enumerate()
            {
                filters = filters.child(
                    ui::button(
                        ("library-kind", index),
                        label,
                        p,
                        if self.library_kind == kind {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .h(scaled(28.0))
                    .text_size(scaled(11.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.library_kind = kind;
                        this.library_limit = 100;
                        cx.notify();
                    })),
                );
            }
            content = content.child(filters.mb(scaled(10.0)));
            let paths = if self.selected_folder.is_some() {
                self.library
                    .iter()
                    .map(|e| e.path.clone())
                    .collect::<Vec<_>>()
            } else {
                self.preferences.recents.clone()
            };
            let mut files = ui::column()
                .gap_0()
                .bg(surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(10.0));
            let filtered = paths
                .iter()
                .filter(|path| {
                    let kind = FileKind::for_path(path);
                    let matches_kind = self.library_kind.is_none_or(|wanted| {
                        wanted == kind
                            || (wanted == FileKind::Writer && kind == FileKind::Markdown)
                            || (wanted == FileKind::Sheets && kind == FileKind::Table)
                    });
                    matches_kind
                        && path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&query)
                })
                .collect::<Vec<_>>();
            if self.library_loading && self.selected_folder.is_some() {
                content = content.child(ui::caption("Loading files…", p));
            } else if filtered.is_empty() {
                content = content.child(ui::caption("No files match this view.", p));
            }
            for (index, path) in filtered.iter().take(self.library_limit).enumerate() {
                let path = (*path).clone();
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let format = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_uppercase();
                files = files.child(
                    ui::button(("library-file", index), name, p, ButtonVariant::Ghost)
                        .w_full()
                        .h(scaled(46.0))
                        .justify_start()
                        .overflow_hidden()
                        .child(div().flex_1())
                        .child(ui::badge(format, p))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_paths(vec![path.clone()], cx)
                        })),
                );
            }
            content = content.child(files);
            if filtered.len() > self.library_limit {
                content = content.child(
                    ui::button(
                        "library-more",
                        format!("Show more · {} files", filtered.len()),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .mt(scaled(10.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.library_limit += 100;
                        cx.notify();
                    })),
                );
            }
        }
        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(content)
            .into_any_element()
    }
    fn enter_home_tool(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(name, "writer" | "sheets" | "slides") {
            if let Some(index) = self
                .editors
                .iter()
                .rposition(|(_, view)| view.read(cx).inspect()["workspace"].as_str() == Some(name))
            {
                self.active_editor = Some(index);
                self.images_active = false;
                self.utility = None;
                self.home = false;
                cx.notify();
                return;
            }
        }
        if name == "images" {
            self.show_images(cx);
            return;
        }
        self.tools_mode = name == "tools";
        self.utility = None;
        self.active_editor = None;
        self.images_active = false;
        self.home = false;
        match name {
            "writer" => self.open_editor(crate::editors::view::EditorKind::Writer, None, cx),
            "sheets" => self.open_editor(crate::editors::view::EditorKind::Sheets, None, cx),
            "slides" => self.open_editor(crate::editors::view::EditorKind::Slides, None, cx),
            "video" => self.show_video(None, cx),
            "whiteboard" => self.show_whiteboard(cx),
            "compress" => {
                if self.compress.is_none() {
                    self.compress = Some(
                        cx.new(|_| crate::utilities::CompressView::new(self.preferences.dark)),
                    );
                }
                self.utility = Some(Utility::Compress);
            }
            "images" | "music" | "archive" => self.open_file(&OpenFile, window, cx),
            _ => {}
        }
        cx.notify();
    }
}
