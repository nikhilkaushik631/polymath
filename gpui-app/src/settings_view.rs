use super::*;
impl Shell {
    pub(super) fn set_theme(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.preferences.dark = dark;
        for view in self.source_views.values() {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        for view in self.image_views.values() {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        for view in self.pdf_views.values() {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        for view in self.password_views.values() {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        for view in self.archive_views.values() {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        for (_, view) in &self.editors {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(view) = &self.image_workspace {
            view.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(view) = &self.combine {
            view.update(cx, |view, cx| view.set_dark(dark, cx));
        }
        if let Some(v) = &self.compress {
            v.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(v) = &self.video {
            v.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(v) = &self.whiteboard {
            v.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(v) = &self.services {
            v.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(v) = &self.clipboard {
            v.update(cx, |v, cx| v.set_dark(dark, cx));
        }
        if let Some(view) = &self.clipboard_shortcuts {
            view.update(cx, |view, cx| view.set_dark(dark, cx));
        }
        self.library_search.update(cx, |v, cx| v.set_dark(dark, cx));
        self.save_preferences();
        cx.notify();
    }
    pub(super) fn render_settings(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let p = Palette::new(self.preferences.dark, WorkspaceAccent::Reader);
        let width = (f32::from(window.viewport_size().width) - 48.0).min(1075.0);
        let height =
            (f32::from(window.viewport_size().height) - 48.0).min(if self.settings_page == 0 {
                625.0
            } else {
                775.0
            });
        let narrow = width < 760.0;
        let mut nav = ui::column()
            .w(scaled(if narrow { 135.0 } else { 184.0 }))
            .h_full()
            .flex_shrink_0()
            .p(scaled(15.0))
            .gap(scaled(5.0))
            .bg(p.surface)
            .child(
                div()
                    .text_size(scaled(12.0))
                    .text_color(p.muted)
                    .font_weight(FontWeight::SEMIBOLD)
                    .mb(scaled(16.0))
                    .child("Preferences"),
            );
        for (index, (name, icon)) in [
            ("Appearance", "palette"),
            ("Voice", "mic"),
            ("Clipboard", "copy"),
            ("Shortcuts", "sliders-horizontal"),
            ("Files & privacy", "folder"),
            ("Info & defaults", "info"),
        ]
        .into_iter()
        .enumerate()
        {
            nav = nav.child(
                ui::button(("settings-page", index), "", p, ButtonVariant::Ghost)
                    .w_full()
                    .justify_start()
                    .h(scaled(40.0))
                    .px(scaled(8.0))
                    .when(self.settings_page == index, |v| {
                        v.bg(p.accent.opacity(0.12))
                    })
                    .child(ui::icon(
                        icon,
                        if self.settings_page == index {
                            p.accent
                        } else {
                            p.ink
                        },
                        16.0,
                    ))
                    .child(name)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_page = index;
                        if index == 1 {
                            let old = this.utility;
                            let home = this.home;
                            this.show_services(cx);
                            this.utility = old;
                            this.home = home;
                        }
                        if index == 2 || index == 3 {
                            this.ensure_clipboard(cx);
                        }
                        cx.notify();
                    })),
            );
        }
        nav = nav
            .child(div().flex_1())
            .child(ui::caption("Polymath · GPUI", p));
        let mut page = ui::column()
            .gap(scaled(12.0))
            .p(scaled(if narrow { 16.0 } else { 24.0 }));
        match self.settings_page {
            0 => {
                page = page.child(ui::title("Appearance", p)).child(ui::caption(
                    "Choose a theme and control interface motion.",
                    p,
                ));
                let mut themes = ui::row().flex_wrap().gap(scaled(10.0));
                for (dark, label, icon) in [(false, "Light", "sun"), (true, "Dark", "moon")] {
                    themes = themes.child(
                        ui::button(label, "", p, ButtonVariant::Secondary)
                            .w(scaled(if narrow { 106.0 } else { 145.0 }))
                            .h(scaled(44.0))
                            .when(self.preferences.dark == dark, |v| {
                                v.bg(p.accent.opacity(0.12)).border_color(p.accent)
                            })
                            .child(ui::icon(
                                icon,
                                if self.preferences.dark == dark {
                                    p.accent
                                } else {
                                    p.ink
                                },
                                19.0,
                            ))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| this.set_theme(dark, cx))),
                    );
                }
                page = page.child(
                    ui::surface(p)
                        .gap(scaled(10.0))
                        .mt(scaled(6.0))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(scaled(15.0))
                                .child("Theme"),
                        )
                        .child(ui::caption(
                            "Applies to menus and tools. Document colors stay as authored.",
                            p,
                        ))
                        .child(themes),
                );
                let on = self.preferences.reduce_motion;
                page = page.child(
                    ui::surface(p)
                        .gap(scaled(10.0))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(scaled(15.0))
                                .child("Motion"),
                        )
                        .child(
                            ui::row()
                                .child(
                                    div()
                                        .id("reduce-motion")
                                        .tab_index(0)
                                        .w(scaled(36.0))
                                        .h(scaled(22.0))
                                        .rounded_full()
                                        .p(scaled(3.0))
                                        .bg(if on { p.accent } else { p.line })
                                        .flex()
                                        .when(on, |v| v.justify_end())
                                        .cursor_pointer()
                                        .child(
                                            div()
                                                .size(scaled(16.0))
                                                .rounded_full()
                                                .bg(gpui::white()),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.preferences.reduce_motion =
                                                !this.preferences.reduce_motion;
                                            this.save_preferences();
                                            cx.notify();
                                        })),
                                )
                                .child("Reduce motion"),
                        )
                        .child(ui::caption(
                            "Turns off card transitions and animated focus scrolling.",
                            p,
                        )),
                );
            }
            1 => {
                page = page.child(ui::title("Voice", p));
                if let Some(view) = &self.services {
                    page = page.child(view.clone());
                }
            }
            2 => {
                page = page
                    .child(ui::title("Clipboard History", p))
                    .child(ui::caption(
                        "Your pinned clips and recent copies, ready in any app.",
                        p,
                    ));
                if let Some(view) = &self.clipboard {
                    let enabled = view.read(cx).capture_enabled();
                    let status = view.read(cx).capture_status().to_owned();
                    page=page.child(ui::surface(p).mt(scaled(18.0))
                        .child(ui::row().child(ui::icon("copy",p.accent,21.0)).child(ui::section_header("Capture copies",p)).child(div().flex_1())
                            .child(ui::button("clipboard-capture",if enabled{"On"}else{"Off"},p,if enabled{ButtonVariant::Primary}else{ButtonVariant::Secondary})
                                .on_click(cx.listener(move|this,_,_,cx|{
                                    if let Some(view)=&this.clipboard{view.update(cx,|v,cx|v.set_capture_enabled(!enabled,cx));}
                                    cx.notify();
                                }))))
                        .child(ui::caption("Text, images and file links are saved locally. Pinned clips stay above recent copies.",p))
                        .child(ui::caption(status,p)))
                        .child(ui::surface(p).mt(scaled(12.0))
                            .child(ui::section_header("Open your clips",p))
                            .child(ui::button("clipboard-open-history","Open Clipboard History",p,ButtonVariant::Primary)
                                .on_click(cx.listener(|this,_,_,cx|{
                                    if let Some(view)=&this.clipboard{view.update(cx,|v,cx|v.show_popup(cx));}
                                })))
                            .child(ui::caption("The panel has search, type filters, preview, Pin, Copy, Paste and Clear recents. Password-manager clips marked concealed are skipped.",p)));
                }
            }
            3 => {
                page = page
                    .child(ui::title("Shortcuts", p))
                    .child(ui::caption("Keyboard actions for your workspace.", p));
                if let Some(view) = &self.clipboard_shortcuts {
                    page = page.child(view.clone());
                }
                for (name, key) in [
                    ("Open a file", "⌘O"),
                    ("Home", "⌘0"),
                    ("Settings", "⌘,"),
                    ("Save", "⌘S"),
                    ("Undo", "⌘Z"),
                    ("Redo", "⇧⌘Z"),
                    ("Close tab", "⌘W"),
                    ("Quit", "⌘Q"),
                ] {
                    page = page.child(
                        ui::row()
                            .justify_between()
                            .py(scaled(8.0))
                            .border_b_1()
                            .border_color(p.line)
                            .child(name)
                            .child(ui::badge(key, p)),
                    );
                }
            }
            4 => {
                page = page
                    .child(ui::title("Files & privacy", p))
                    .child(ui::caption(
                        "Only folders you choose appear in your library.",
                        p,
                    ));
                for (index, path) in self.preferences.folders.iter().enumerate() {
                    let remove = path.clone();
                    page = page.child(
                        ui::row()
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .child(path.to_string_lossy().into_owned()),
                            )
                            .child(
                                ui::button(
                                    ("remove-folder", index),
                                    "Remove",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.preferences.folders.retain(|p| p != &remove);
                                        if this.selected_folder.as_ref() == Some(&remove) {
                                            this.selected_folder = None;
                                            this.library.clear();
                                        }
                                        this.save_preferences();
                                        cx.notify();
                                    },
                                )),
                            ),
                    );
                }
                page=page.child(ui::button("settings-folder","Add folder",p,ButtonVariant::Secondary).on_click(cx.listener(|this,_,_,cx|this.choose_folder(cx))))
                    .child(ui::surface(p).child(ui::section_header("On your Mac",p)).child(ui::caption("Documents, speech and image processing stay local. Normal launches do not start an agent server.",p)));
            }
            _ => {
                page=page.child(ui::title("Polymath",p)).child(ui::caption("Documents, images and media in one local workspace.",p)).child(ui::surface(p).child(ui::section_header("Supported files",p)).child("PDF · DOCX · Markdown · XLSX · PPTX · images · audio · video · archives"));
            }
        }
        let header = ui::row()
            .h(scaled(56.0))
            .flex_shrink_0()
            .px(scaled(20.0))
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(ui::icon("settings", p.accent, 19.0))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(scaled(18.0))
                    .child("Settings"),
            )
            .child(div().flex_1())
            .child(
                ui::button("settings-close", "", p, ButtonVariant::Ghost)
                    .w(scaled(36.0))
                    .px_0()
                    .child(ui::icon("x", p.muted, 17.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings = false;
                        cx.notify();
                    })),
            );
        div()
            .id("settings-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(if p.dark { 0.59 } else { 0.33 }))
            .occlude()
            .child(
                div()
                    .id("settings-dialog")
                    .tab_group()
                    .w(px(width))
                    .h(px(height))
                    .flex()
                    .flex_col()
                    .rounded(scaled(12.0))
                    .overflow_hidden()
                    .border_1()
                    .border_color(p.line)
                    .bg(p.canvas)
                    .text_color(p.ink)
                    .child(header)
                    .child(
                        div().flex().flex_1().min_h_0().child(nav).child(
                            div()
                                .id("settings-content")
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .overflow_y_scroll()
                                .child(page),
                        ),
                    ),
            )
            .into_any_element()
    }
}
