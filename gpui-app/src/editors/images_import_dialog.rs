//! Original Import candidate review and transfer/options form.
use super::*;
fn choices(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(value, label)| (value.to_string(), label.to_string()))
        .collect()
}
impl ImagesView {
    fn import_options_form(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let Some(dialog) = &self.import_dialog else {
            return div();
        };
        let review = dialog.review.clone();
        let mut body = components::column().gap(scaled(8.));
        if !review.sources.is_empty() {
            body = body
                .child(
                    components::row()
                        .items_start()
                        .child(div().w(scaled(100.)).flex_shrink_0().child("Source"))
                        .child(div().flex_1().min_w_0().child(review.sources.join("\n"))),
                )
                .child(components::caption(
                    "Importing scans the source for photos; it doesn't add the folder to Local.",
                    p,
                ));
        }
        let mode = if !review.copy {
            "add"
        } else if review.move_files {
            "move"
        } else {
            "copy"
        };
        let mut transfer = components::row()
            .flex_wrap()
            .child(div().w(scaled(100.)).flex_shrink_0().child("Transfer"));
        for (index, (key, label)) in [("add", "Add in place"), ("copy", "Copy"), ("move", "Move")]
            .into_iter()
            .enumerate()
        {
            transfer = transfer.child(
                button(
                    ("images-import-transfer", index),
                    label,
                    p,
                    if key == mode {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(dialog) = &mut this.import_dialog {
                        dialog.review.copy = key != "add";
                        dialog.review.move_files = key == "move";
                        dialog.error.clear();
                    }
                    cx.notify();
                })),
            );
        }
        body=body.child(transfer).child(components::caption(match mode {
            "copy"=>"Copy: the library uses the copies; originals remain where they are.",
            "move"=>"Move: each original and XMP sidecar is removed only after its copy is verified and catalogued. Duplicates and failed files remain at the source.",
            _=>"Add in place: the library references the files where they are; nothing is copied or moved.",
        },p));
        if review.copy {
            let destination = if review.destination.is_empty() {
                "Library Originals".into()
            } else {
                review.destination.clone()
            };
            body = body.child(
                components::row()
                    .flex_wrap()
                    .gap(scaled(6.))
                    .child(
                        div()
                            .w(scaled(100.))
                            .flex_shrink_0()
                            .child(if review.move_files {
                                "Move to"
                            } else {
                                "Copy to"
                            }),
                    )
                    .child(div().flex_1().min_w(scaled(120.)).child(destination))
                    .child(
                        button(
                            "images-import-destination",
                            "Choose…",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.choose_import_destination(cx))),
                    )
                    .when(!review.destination.is_empty(), |row| {
                        row.child(
                            button("images-import-library", "Library", p, ButtonVariant::Ghost)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(dialog) = &mut this.import_dialog {
                                        dialog.review.destination.clear();
                                    }
                                    cx.notify();
                                })),
                        )
                    }),
            );
            body = body.child(self.import_choice(
                "organize",
                "Folders",
                choices(&[
                    ("date", "By day (YYYY/YYYY-MM-DD)"),
                    ("month", "By month (YYYY/YYYY-MM)"),
                    ("flat", "Into one folder"),
                    ("custom", "Custom template…"),
                ]),
                if review.organize.is_empty() {
                    "date".into()
                } else {
                    review.organize.clone()
                },
                p,
                cx,
            ));
            if review.organize == "custom" {
                body=body.child(self.import_field("folderTemplate","Template"))
                    .child(components::caption("Each / starts a folder level. Tags are filled in per photo; missing metadata becomes unknown.",p));
            }
            if !review.move_files {
                body = body.child(
                    button(
                        "images-import-dng",
                        format!("{} Copy as DNG", if review.dng { "☑" } else { "☐" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(dialog) = &mut this.import_dialog {
                            dialog.review.dng = !dialog.review.dng;
                        }
                        cx.notify();
                    })),
                );
            }
            body=body.child(self.import_field("rename","Rename"))
                .child(components::caption("Tags: {name}, {date}, {date:%Y}, {seq:3}. Folders and date tags use capture time, or today's date when absent.",p));
        }
        if review.trashed.iter().any(|value| *value) {
            body = body
                .child(self.import_choice(
                    "deleted",
                    "In Recently Deleted",
                    choices(&[
                        ("restore", "Restore them"),
                        ("fresh", "Import as new"),
                        ("", "Leave them"),
                    ]),
                    review.on_deleted.clone(),
                    p,
                    cx,
                ))
                .child(components::caption(
                    "Restore keeps their edits; Import as new deletes the old record first.",
                    p,
                ));
        }
        let mut albums = choices(&[("", "None"), ("new", "New album…")]);
        let mut existing = self
            .editor
            .session
            .catalog
            .albums()
            .filter(|album| !album.folder && !album.is_smart())
            .map(|album| (album.id.0.to_string(), album.name.clone()))
            .collect::<Vec<_>>();
        existing.sort_by_key(|(_, name)| name.to_lowercase());
        albums.extend(existing);
        let selected = review.album.map(|id| id.to_string()).unwrap_or_else(|| {
            if review.new_album.is_empty() {
                String::new()
            } else {
                "new".into()
            }
        });
        body = body.child(self.import_choice("album", "Album", albums, selected, p, cx));
        if review.album.is_none() && !review.new_album.is_empty() {
            body = body.child(self.import_field("albumName", "Name"));
        }
        let mut presets = choices(&[("", "None")]);
        presets.extend(
            self.editor
                .session
                .presets
                .iter()
                .map(|preset| (preset.id.clone(), preset.name.clone())),
        );
        body = body.child(self.import_choice(
            "preset",
            "Preset",
            presets,
            review.preset.clone(),
            p,
            cx,
        ));
        if !self.editor.session.metadata_presets.is_empty() {
            let mut metadata = choices(&[("", "None")]);
            metadata.extend(
                self.editor
                    .session
                    .metadata_presets
                    .iter()
                    .map(|preset| (preset.name.clone(), preset.name.clone())),
            );
            body = body.child(self.import_choice(
                "metadata",
                "Metadata",
                metadata,
                review.metadata_preset.clone(),
                p,
                cx,
            ));
        }
        body.child(self.import_field("keywords", "Keywords"))
    }
    pub(super) fn import_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.import_dialog.as_mut()?;
        if dialog.needs_focus {
            dialog.needs_focus = false;
            window.focus(&dialog.focus);
        }
        let focus = dialog.focus.clone();
        let count = dialog.review.candidates.len();
        let selected = dialog.review.selected_paths().len();
        let verb = if dialog.review.copy && dialog.review.move_files {
            "Move"
        } else {
            "Import"
        };
        let submit_label = format!(
            "{verb} {selected} Photo{}",
            if selected == 1 { "" } else { "s" }
        );
        let types = dialog.review.file_types();
        let error = dialog.error.clone();
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(280., f32::from(scaled(960.)));
        let height =
            (f32::from(window.viewport_size().height) - 48.).clamp(280., f32::from(scaled(720.)));
        let mut top = components::row()
            .flex_wrap()
            .gap(scaled(8.))
            .child(format!("{selected} of {count} selected"))
            .child(div().flex_1())
            .child(
                button("images-import-none", "Uncheck All", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        if let Some(dialog) = &mut this.import_dialog {
                            dialog.review.checked.fill(false);
                        }
                        cx.notify();
                    }),
                ),
            )
            .child(
                button("images-import-all", "Check All", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        if let Some(dialog) = &mut this.import_dialog {
                            for index in 0..dialog.review.checked.len() {
                                dialog.review.checked[index] =
                                    dialog.review.checked_by_default(index);
                            }
                        }
                        cx.notify();
                    }),
                ),
            );
        if types.len() > 1 {
            for (index, (kind, count)) in types.into_iter().enumerate() {
                let on = self
                    .import_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.review.type_checked(&kind));
                top = top.child(
                    button(
                        ("images-import-kind", index),
                        format!("{kind} · {count}"),
                        p,
                        if on {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.import_dialog {
                            dialog.review.check_type(&kind, !on);
                        }
                        cx.notify();
                    })),
                );
            }
        }
        let grid_height = (height * 0.28).clamp(f32::from(scaled(80.)), f32::from(scaled(180.)));
        let grid = self.import_grid(width - f32::from(scaled(32.)), grid_height, p, cx);
        let form = self.import_options_form(p, cx);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.2))
                .key_context("ImagesImportDialog")
                .track_focus(&focus)
                .tab_group()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.cancel_import_review(window, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(
                    components::column()
                        .w(px(width))
                        .h(px(height))
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(8.))
                        .bg(p.surface)
                        .rounded(scaled(6.))
                        .border_1()
                        .border_color(p.line)
                        .shadow_lg()
                        .child(div().text_size(scaled(18.)).child("Import Photos"))
                        .child(top)
                        .child(grid)
                        .child(
                            div()
                                .id("images-import-options")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(form),
                        )
                        .when(!error.is_empty(), |body| {
                            body.child(div().text_color(p.danger).child(error))
                        })
                        .child(
                            components::row()
                                .flex_shrink_0()
                                .justify_end()
                                .gap(scaled(8.))
                                .child(
                                    button(
                                        "images-import-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| {
                                            this.cancel_import_review(window, cx);
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        "images-import-submit",
                                        submit_label,
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .when(selected == 0, |button| {
                                        button.opacity(0.45).cursor_default()
                                    })
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.submit_import_review(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
