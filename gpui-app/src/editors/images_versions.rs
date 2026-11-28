//! Original Named/Auto versions, look thumbnails, hover preview and context actions.
use super::*;
use lightcraft_engine::catalog::PhotoId;

#[derive(Default)]
pub(super) struct VersionsUi {
    auto: bool,
    context: Option<(PhotoId, usize)>,
    pub rename: Option<VersionRename>,
}
pub(super) struct VersionRename {
    photo: PhotoId,
    index: usize,
    original: String,
    created: String,
    pub input: Entity<TextInput>,
    focus: FocusHandle,
    needs_focus: bool,
    subscription: Option<Subscription>,
    error: String,
}
fn short_time(iso: &str) -> String {
    let long = lightcraft_engine::catalog::dates::display_time(iso);
    let (date, time) = long
        .split_once(" at ")
        .map_or((long.as_str(), None), |(d, t)| (d, Some(t)));
    let date = date.split_once(' ').map_or_else(
        || date.to_owned(),
        |(month, rest)| format!("{} {rest}", month.chars().take(3).collect::<String>()),
    );
    match time.and_then(|value| value.rsplit_once(' ')) {
        Some((hms, ampm)) => format!(
            "{date}, {} {ampm}",
            hms.rsplit_once(':').map_or(hms, |value| value.0)
        ),
        None => date,
    }
}
impl ImagesView {
    fn open_version_rename(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        let Some(photo) = self.editor.session.active() else {
            return;
        };
        let Some(version) = self
            .editor
            .session
            .catalog
            .photo(photo)
            .and_then(|photo| photo.versions.get(index))
        else {
            return;
        };
        let input = cx.new(|cx| TextInput::new(&version.name, self.dark, cx));
        self.versions.rename = Some(VersionRename {
            photo,
            index,
            original: version.name.clone(),
            created: version.created.clone(),
            input,
            focus: cx.focus_handle(),
            needs_focus: true,
            subscription: None,
            error: String::new(),
        });
        self.versions.context = None;
        self.variants.hover = None;
        self.refresh(cx);
        cx.notify();
    }
    fn submit_version_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        let Some(dialog) = &self.versions.rename else {
            return;
        };
        let valid = self.editor.session.active() == Some(dialog.photo)
            && self
                .editor
                .session
                .catalog
                .photo(dialog.photo)
                .and_then(|photo| photo.versions.get(dialog.index))
                .is_some_and(|version| {
                    version.name == dialog.original && version.created == dialog.created
                });
        let result = if valid {
            self.editor.command(
                "version.rename",
                json!({"index":dialog.index,"name":dialog.input.read(cx).text().trim()}),
            )
        } else {
            Err("The version changed while this dialog was open. Close it and choose the version again.".into())
        };
        match result {
            Ok(_) => {
                self.versions.rename = None;
                window.focus(&self.focus);
                self.status.clear();
            }
            Err(error) => {
                if let Some(dialog) = &mut self.versions.rename {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn versions_panel(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let Some(id) = self.editor.session.active() else {
            return components::column();
        };
        let Some(photo) = self.editor.session.catalog.photo(id).cloned() else {
            return components::column();
        };
        let named = photo
            .versions
            .iter()
            .filter(|version| !version.auto)
            .count();
        let mut body = components::column()
            .h_full()
            .min_h_0()
            .p(scaled(16.))
            .gap(scaled(8.))
            .child(components::section_header("Versions", p))
            .child(
                button(
                    "image-version-new",
                    "Create Version",
                    p,
                    ButtonVariant::Ghost,
                )
                .justify_start()
                .on_click(
                    cx.listener(|this, _, _, cx| this.command("version.create", json!({}), cx)),
                ),
            )
            .child(
                components::row().gap(scaled(2.)).children(
                    [
                        (false, format!("Named ({named})")),
                        (true, format!("Auto ({})", photo.versions.len() - named)),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (auto, label))| {
                        button(
                            ("image-versions-tab", index),
                            label,
                            p,
                            if self.versions.auto == auto {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .flex_1()
                        .min_w_0()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.versions.auto = auto;
                            this.versions.context = None;
                            cx.notify();
                        }))
                    }),
                ),
            );
        let shown: Vec<_> = photo
            .versions
            .iter()
            .enumerate()
            .filter(|(_, version)| version.auto == self.versions.auto)
            .rev()
            .map(|(index, version)| (index, version.clone()))
            .collect();
        if shown.is_empty() {
            body = body.child(components::caption(
                if self.versions.auto {
                    "No automatic versions."
                } else {
                    "No versions yet. Create one to keep this look."
                },
                p,
            ));
        }
        let current = photo.develop.clone();
        body = body.child(
            uniform_list(
                "image-version-list",
                shown.len(),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    range
                        .filter_map(|row| shown.get(row))
                        .map(|(index, version)| {
                            this.version_row(
                                id,
                                *index,
                                version,
                                version.settings == current,
                                p,
                                cx,
                            )
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h_0(),
        );
        if let Some((owner, index)) = self.versions.context
            && owner == id
            && let Some(version) = photo.versions.get(index)
        {
            let name = version.name.clone();
            let mut menu = components::column()
                .p(scaled(6.))
                .gap(scaled(2.))
                .border_1()
                .border_color(p.line)
                .rounded(scaled(4.));
            for (i, (label, command)) in [
                ("Restore", "version.restore"),
                ("Update with Current Settings", "version.update"),
                ("Rename…", "rename"),
                ("Set as Before", "beforeAfter.setBefore"),
                ("Delete", "version.delete"),
            ]
            .into_iter()
            .enumerate()
            {
                let name = name.clone();
                menu = menu.child(
                    button(("image-version-context", i), label, p, ButtonVariant::Ghost)
                        .justify_start()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.versions.context = None;
                            if command == "rename" {
                                this.open_version_rename(index, cx);
                            } else {
                                let params = if command == "beforeAfter.setBefore" {
                                    json!({"source":"version","name":name})
                                } else {
                                    json!({"index":index})
                                };
                                this.command(command, params, cx);
                                // The clicked menu button is removed with the menu.
                                // Keep shortcuts (notably Undo) in the editor context.
                                window.focus(&this.focus);
                            }
                        })),
                );
            }
            menu = menu.child(
                button(
                    "image-version-context-close",
                    "Close",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.versions.context = None;
                    window.focus(&this.focus);
                    cx.notify();
                })),
            );
            body = body.child(menu);
        }
        body
    }
    fn version_row(
        &mut self,
        id: PhotoId,
        index: usize,
        version: &lightcraft_engine::catalog::Version,
        current: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let image = self.variant_thumbnail(version.settings.clone(), cx);
        let hover = version.settings.clone();
        let label = format!("Version: {}", version.name);
        let key = format!("version:{}:{index}", id.0);
        let row = button(("image-version", index), "", p, ButtonVariant::Ghost)
            .w_full()
            .h(scaled(58.))
            .px(scaled(4.))
            .py(scaled(5.))
            .gap(scaled(10.))
            .justify_start()
            .child(
                div()
                    .w(scaled(72.))
                    .h(scaled(48.))
                    .flex_shrink_0()
                    .bg(p.canvas)
                    .rounded(scaled(2.))
                    .overflow_hidden()
                    .children(
                        image.map(|image| img(image).size_full().object_fit(ObjectFit::Cover)),
                    ),
            )
            .child(
                components::column()
                    .flex_1()
                    .min_w_0()
                    .gap(scaled(4.))
                    .child(
                        div()
                            .truncate()
                            .text_size(scaled(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(version.name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(scaled(11.))
                            .text_color(p.muted)
                            .child(short_time(&version.created)),
                    ),
            )
            .when(current, |row| {
                row.child(components::icon("check", p.accent, 14.))
            })
            .tooltip(move |_, cx| {
                components::tooltip(
                    if current {
                        "The photo has these settings"
                    } else {
                        "Click to restore · double-click to rename"
                    },
                    p,
                    cx,
                )
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    this.open_version_rename(index, cx);
                } else if !current {
                    this.command("version.restore", json!({"index":index}), cx);
                }
            }))
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if !current {
                    this.hover_look(key.clone(), label.clone(), hover.clone(), *over, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.versions.context = Some((id, index));
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        row.into_any_element()
    }
    pub(super) fn version_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.versions.rename.as_mut()?;
        if dialog.needs_focus {
            dialog.needs_focus = false;
            window.focus(&dialog.input.read(cx).focus_handle(cx));
            dialog.subscription = Some(cx.subscribe_in(
                &dialog.input,
                window,
                |this, _, _: &crate::editors::input::Submitted, window, cx| {
                    this.submit_version_rename(window, cx)
                },
            ));
        }
        let focus = dialog.focus.clone();
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(240., f32::from(scaled(420.)));
        let body = components::column()
            .w(px(width))
            .p(scaled(16.))
            .gap(scaled(12.))
            .bg(p.surface)
            .rounded(scaled(6.))
            .border_1()
            .border_color(p.line)
            .shadow_lg()
            .child(div().text_size(scaled(18.)).child("Rename Version"))
            .child("Version name")
            .child(dialog.input.clone())
            .when(!dialog.error.is_empty(), |body| {
                body.child(div().text_color(p.danger).child(dialog.error.clone()))
            })
            .child(
                components::row()
                    .justify_end()
                    .gap(scaled(8.))
                    .child(
                        button(
                            "image-version-rename-cancel",
                            "Cancel",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.versions.rename = None;
                            window.focus(&this.focus);
                            cx.notify();
                        })),
                    )
                    .child(
                        button(
                            "image-version-rename-save",
                            "Save",
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(
                            cx.listener(|this, _, window, cx| {
                                this.submit_version_rename(window, cx)
                            }),
                        ),
                    ),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(black().opacity(0.2))
                .key_context("ImagesVersionDialog")
                .tab_group()
                .track_focus(&focus)
                .on_action(
                    cx.listener(|this, _: &ImageCancelVersionRename, window, cx| {
                        this.versions.rename = None;
                        window.focus(&this.focus);
                        cx.notify();
                    }),
                )
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            this.versions.rename = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }
                        "enter" => this.submit_version_rename(window, cx),
                        _ => return,
                    };
                    cx.stop_propagation();
                }))
                .child(body)
                .into_any_element(),
        )
    }
}
