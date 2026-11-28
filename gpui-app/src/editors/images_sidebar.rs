//! Virtualized original My Photos navigation and album context commands.
use super::organization::{LibraryRow, LibraryTarget};
use super::*;

impl ImagesView {
    pub(super) fn choose_library_target(&mut self, target: LibraryTarget, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        self.editor.session.filter.text = self.query.read(cx).text().to_owned();
        if let Err(error) = target.apply(&mut self.editor.session) {
            self.status = error;
            cx.notify();
            return;
        }
        self.organization.target = target;
        self.organization.context = None;
        self.library = true;
        if self.editor.session.active().is_some() {
            self.refresh(cx);
        }
        cx.notify();
    }
    pub(super) fn library_sidebar(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let rows = self
            .organization
            .rows(&self.editor.session.catalog)
            .to_vec();
        let mut sidebar = components::column()
            .w(scaled(200.))
            .h_full()
            .min_h_0()
            .flex_shrink_0()
            .bg(p.surface)
            .child(
                components::row()
                    .px(scaled(12.))
                    .h(scaled(36.))
                    .flex_shrink_0()
                    .child(div().flex_1().child("My Photos"))
                    .child(
                        button("image-new-album-menu", "+", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.organization.context = Some("albums".into());
                                cx.notify();
                            }),
                        ),
                    ),
            );
        sidebar = sidebar.child(
            uniform_list(
                "image-library-sources",
                rows.len(),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    range
                        .map(|index| this.library_source_row(index, &rows[index], p, cx))
                        .collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h_0(),
        );
        if let Some(key) = &self.organization.context {
            let album = key
                .strip_prefix("album:")
                .and_then(|id| id.parse::<u64>().ok());
            let mut actions = components::column()
                .p(scaled(6.))
                .gap(scaled(2.))
                .flex_shrink_0()
                .border_t_1()
                .border_color(p.line);
            for (action, label) in [
                ("new", "New Album…"),
                ("folder", "New Folder…"),
                ("smart-rules", "New Smart Album…"),
                ("smart", "New Smart Album from Filter…"),
            ] {
                actions = actions.child(
                    button(action, label, p, ButtonVariant::Ghost)
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_album_dialog(action, album, cx)
                        })),
                );
            }
            if let Some(id) = album {
                let folder = self
                    .editor
                    .session
                    .catalog
                    .album(lightcraft_engine::catalog::AlbumId(id))
                    .is_some_and(|album| album.folder);
                for (action, label) in [
                    ("rename", "Rename…"),
                    ("move", "Move to Folder…"),
                    ("delete", "Delete…"),
                ] {
                    actions = actions.child(
                        button(action, label, p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_album_dialog(action, Some(id), cx)
                            })),
                    );
                }
                let smart = self
                    .editor
                    .session
                    .catalog
                    .album(lightcraft_engine::catalog::AlbumId(id))
                    .is_some_and(|album| album.is_smart());
                if smart {
                    actions = actions.child(
                        button("edit-smart", "Edit Smart Album…", p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_smart_dialog(Some(id), None, cx)
                            })),
                    );
                }
                if !folder && !smart {
                    for (command, label) in [
                        ("album.addPhotos", "Add Selected Photos"),
                        ("album.removePhotos", "Remove Selected Photos"),
                    ] {
                        actions = actions.child(
                            button(command, label, p, ButtonVariant::Ghost)
                                .justify_start()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.command(command, json!({"id":id}), cx);
                                    this.organization.context = None;
                                })),
                        );
                    }
                }
            }
            actions = actions.child(
                button("image-library-menu-close", "Close", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.organization.context = None;
                        cx.notify();
                    }),
                ),
            );
            sidebar = sidebar.child(actions);
        }
        sidebar
    }
    fn library_source_row(
        &mut self,
        index: usize,
        row: &LibraryRow,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let selected = row.target.as_ref() == Some(&self.organization.target);
        let key = row.key.clone();
        let click_key = key.clone();
        let target = row.target.clone();
        let is_folder = matches!(target,Some(LibraryTarget::Album(id)) if self.editor.session.catalog.album(lightcraft_engine::catalog::AlbumId(id)).is_some_and(|album|album.folder));
        let mut inner = components::row().gap(scaled(6.)).h_full().min_w_0();
        if row.expandable {
            let collapsed = self.organization.collapsed.contains(&key);
            inner = inner.child(
                button(
                    ("image-source-expand", index),
                    if collapsed { "›" } else { "⌄" },
                    p,
                    ButtonVariant::Ghost,
                )
                .w(scaled(18.))
                .px_0()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.organization.toggle(key.clone());
                    cx.stop_propagation();
                    cx.notify();
                })),
            );
        } else {
            inner = inner.child(div().w(scaled(18.)).flex_shrink_0());
        }
        if !row.icon.is_empty() {
            inner = inner.child(icons::library_icon(row.icon, p.muted));
        }
        inner = inner.child(div().flex_1().min_w_0().truncate().child(row.label.clone()));
        if let Some(count) = row.count {
            inner = inner.child(
                div()
                    .text_size(scaled(11.))
                    .text_color(p.muted)
                    .child(count.to_string()),
            );
        }
        let context_key = row.key.clone();
        div().h(scaled(29.)).px(scaled(8.)).child(
            div()
                .id(("image-library-source", index))
                .h_full()
                .rounded(scaled(4.))
                .pl(scaled(4. + row.depth as f32 * 12.))
                .pr(scaled(8.))
                .bg(if selected { p.canvas } else { p.surface })
                .cursor_pointer()
                .text_size(scaled(if row.heading { 12. } else { 13. }))
                .child(inner)
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.organization.context = Some(context_key.clone());
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_folder || target.is_none() {
                        this.organization.toggle(click_key.clone());
                        cx.notify();
                    } else if let Some(target) = target.clone() {
                        this.choose_library_target(target, cx);
                    }
                })),
        )
    }
}

impl ImagesView {
    pub(super) fn source_for_photo(&mut self, id: u64) {
        let target = self
            .editor
            .session
            .catalog
            .photo(lightcraft_engine::catalog::PhotoId(id))
            .and_then(|photo| {
                if !photo.local {
                    return Some(LibraryTarget::All);
                }
                match &photo.source {
                    lightcraft_engine::catalog::Source::File { path } => std::path::Path::new(path)
                        .parent()
                        .map(|parent| LibraryTarget::Local(parent.to_string_lossy().into_owned())),
                    _ => None,
                }
            })
            .unwrap_or_default();
        if target.apply(&mut self.editor.session).is_ok() {
            self.organization.target = target;
        }
    }
    pub(super) fn source_for_active(&mut self) {
        if let Some(id) = self.editor.session.active() {
            self.source_for_photo(id.0);
        }
    }
    pub(super) fn click_photo(
        &mut self,
        id: u64,
        detail: bool,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.processing {
            return;
        }
        let mut selection = self.editor.session.selection.clone();
        let photo = lightcraft_engine::catalog::PhotoId(id);
        if modifiers.shift {
            let order = self.editor.session.visible_cloned();
            selection.extend_to(photo, &order);
        } else if modifiers.platform || modifiers.control {
            selection.toggle(photo);
        } else {
            self.select_photo(id, detail, cx);
            return;
        }
        self.command(
            "library.select",
            json!({"ids":selection.ids,"active":selection.active}),
            cx,
        );
        self.library = !detail;
        cx.notify();
    }
    pub(super) fn select_all_photos(&mut self, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        self.editor.session.filter.text = self.query.read(cx).text().to_owned();
        let ids = self.editor.session.visible_cloned();
        let active = self
            .editor
            .session
            .active()
            .filter(|id| ids.contains(id))
            .or_else(|| ids.first().copied());
        self.command("library.select", json!({"ids":ids,"active":active}), cx);
    }
}
