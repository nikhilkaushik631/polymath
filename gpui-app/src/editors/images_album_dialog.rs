//! Original album/folder create, rename, move and delete actions.
use super::*;
use lightcraft_engine::catalog::AlbumId;

pub(super) struct AlbumDialog {
    pub action: &'static str,
    pub id: Option<u64>,
    pub parent: Option<u64>,
    pub name: Entity<TextInput>,
    pub add_selected: bool,
    pub error: String,
    pub focus: FocusHandle,
    pub needs_focus: bool,
    pub subscription: Option<Subscription>,
}
impl ImagesView {
    pub(super) fn open_album_dialog(
        &mut self,
        action: &'static str,
        id: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.processing {
            return;
        }
        if action == "edit-smart" {
            self.open_smart_dialog(id, None, cx);
            return;
        }
        if action == "smart-rules" {
            let parent = id.filter(|id| {
                self.editor
                    .session
                    .catalog
                    .album(AlbumId(*id))
                    .is_some_and(|album| album.folder)
            });
            self.open_smart_dialog(None, parent, cx);
            return;
        }
        let album = id.and_then(|id| self.editor.session.catalog.album(AlbumId(id)));
        let name = if action == "rename" {
            album.map(|album| album.name.as_str()).unwrap_or_default()
        } else {
            match action {
                "folder" => "Untitled Folder",
                "smart" => "Smart Album",
                _ => "Untitled Album",
            }
        };
        let parent = if matches!(action, "new" | "folder" | "smart") {
            album.filter(|album| album.folder).map(|album| album.id.0)
        } else {
            album.and_then(|album| album.parent).map(|id| id.0)
        };
        let name = cx.new(|cx| TextInput::new(name, self.dark, cx));
        self.album_dialog = Some(AlbumDialog {
            action,
            id,
            parent,
            name,
            add_selected: false,
            error: String::new(),
            focus: cx.focus_handle(),
            needs_focus: true,
            subscription: None,
        });
        self.organization.context = None;
        cx.notify();
    }
    fn submit_album_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = &self.album_dialog else {
            return;
        };
        let name = dialog.name.read(cx).text().trim().to_owned();
        let (command, params) = match dialog.action {
            "new" | "folder" => (
                "album.create",
                json!({"name":name,"parent":dialog.parent,"folder":dialog.action=="folder","addSelected":dialog.add_selected}),
            ),
            "smart" => (
                "album.createSmart",
                json!({"name":name,"parent":dialog.parent}),
            ),
            "rename" => ("album.rename", json!({"id":dialog.id,"name":name})),
            "move" => ("album.move", json!({"id":dialog.id,"parent":dialog.parent})),
            "delete" => ("album.delete", json!({"id":dialog.id})),
            _ => return,
        };
        if command != "album.move" && command != "album.delete" && name.is_empty() {
            if let Some(dialog) = &mut self.album_dialog {
                dialog.error = "Enter an album or folder name.".into();
            }
            cx.notify();
            return;
        }
        match self.editor.command(command, params) {
            Ok(result) => {
                self.album_dialog = None;
                self.organization.cache_revision = None;
                if let Some(id) = result.get("id").and_then(Value::as_u64) {
                    if self
                        .editor
                        .session
                        .catalog
                        .album(AlbumId(id))
                        .is_some_and(|album| !album.folder)
                    {
                        self.choose_library_target(organization::LibraryTarget::Album(id), cx);
                    }
                } else if command == "album.delete" {
                    self.choose_library_target(organization::LibraryTarget::All, cx);
                }
                self.status = if result.get("skipped").and_then(Value::as_u64).unwrap_or(0) > 0 {
                    "Local photos were skipped; import them to add them to an album.".into()
                } else {
                    String::new()
                };
                window.focus(&self.focus);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.album_dialog {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn album_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.album_dialog.as_mut()?;
        if dialog.needs_focus {
            dialog.needs_focus = false;
            if matches!(dialog.action, "move" | "delete") {
                window.focus(&dialog.focus);
            } else {
                window.focus(&dialog.name.read(cx).focus_handle(cx));
            }
            dialog.subscription = Some(cx.subscribe_in(
                &dialog.name,
                window,
                |this, _, _: &crate::editors::input::Submitted, window, cx| {
                    this.submit_album_dialog(window, cx)
                },
            ));
        }
        let action = dialog.action;
        let id = dialog.id;
        let focus = dialog.focus.clone();
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let title = match action {
            "new" => "New Album",
            "folder" => "New Folder",
            "smart" => "New Smart Album",
            "rename" => "Rename",
            "move" => "Move to Folder",
            "delete" => "Delete Album",
            _ => "Album",
        };
        let mut body = components::column().gap(scaled(10.));
        if action == "delete" {
            body = body.child("Delete this album or folder? Photos remain in the library.");
        } else if action == "move" {
            let parent = dialog.parent;
            let mut folders = vec![(None, "Albums".to_owned())];
            folders.extend(
                self.editor
                    .session
                    .catalog
                    .albums()
                    .filter(|album| album.folder && Some(album.id.0) != id)
                    .map(|album| (Some(album.id.0), album.name.clone())),
            );
            for (index, (folder, label)) in folders.into_iter().enumerate() {
                body = body.child(
                    button(
                        ("image-album-parent", index),
                        label,
                        p,
                        if parent == folder {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.album_dialog {
                            dialog.parent = folder;
                        }
                        cx.notify();
                    })),
                );
            }
        } else {
            body = body.child(div().child("Name")).child(dialog.name.clone());
            if action == "new" {
                let checked = dialog.add_selected;
                body = body.child(
                    button(
                        "image-album-add-selected",
                        format!(
                            "{} Include selected photos",
                            if checked { "☑" } else { "☐" }
                        ),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.album_dialog {
                            dialog.add_selected = !checked;
                        }
                        cx.notify();
                    })),
                );
            }
            if action == "smart" {
                body = body.child("Save the current library filters as a Smart Album.");
            }
        }
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.danger).child(dialog.error.clone()));
        }
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(240., scaled(420.).into());
        let height = (f32::from(window.viewport_size().height) - 160.).max(160.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.2))
                .key_context("ImagesAlbumDialog")
                .tab_group()
                .track_focus(&focus)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            this.album_dialog = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }
                        "enter" => this.submit_album_dialog(window, cx),
                        _ => return,
                    };
                    cx.stop_propagation();
                }))
                .child(
                    components::column()
                        .w(px(width))
                        .max_h(px(height))
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .rounded(scaled(6.))
                        .border_1()
                        .border_color(p.line)
                        .shadow_lg()
                        .child(div().text_size(scaled(18.)).child(title))
                        .child(
                            div()
                                .id("image-album-form")
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(body),
                        )
                        .child(
                            components::row()
                                .flex_shrink_0()
                                .justify_end()
                                .gap(scaled(8.))
                                .child(
                                    button(
                                        "image-album-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| {
                                            this.album_dialog = None;
                                            window.focus(&this.focus);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        "image-album-submit",
                                        if action == "delete" {
                                            "Delete"
                                        } else if action == "move" {
                                            "Move"
                                        } else {
                                            "Save"
                                        },
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.submit_album_dialog(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
