//! Original preset create, rename and new-group forms.
use super::presets_state::{PresetAction, PresetDialog};
use super::*;
use lightcraft_engine::develop::SettingsGroup;

fn group_key(group: SettingsGroup) -> String {
    serde_json::to_value(group)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}
impl ImagesView {
    pub(super) fn open_preset_dialog(&mut self, action: PresetAction, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        let (name, group) = match &action {
            PresetAction::Create => {
                if self.editor.session.active().is_none() {
                    return;
                }
                (String::new(), "User Presets".to_owned())
            }
            PresetAction::Rename(id) | PresetAction::Move(id) => {
                let Some(preset) = self
                    .editor
                    .session
                    .presets
                    .iter()
                    .find(|p| &p.id == id && !p.builtin)
                else {
                    return;
                };
                (preset.name.clone(), preset.group.clone())
            }
        };
        self.presets.context = None;
        self.menu = None;
        self.presets.dialog = Some(PresetDialog {
            action,
            name: cx.new(|cx| TextInput::new(&name, self.dark, cx)),
            group: cx.new(|cx| TextInput::new(&group, self.dark, cx)),
            groups: SettingsGroup::default_copy()
                .into_iter()
                .map(group_key)
                .collect(),
            focus: cx.focus_handle(),
            needs_focus: true,
            subscriptions: vec![],
            error: String::new(),
        });
        cx.notify();
    }
    fn submit_preset_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        let Some(dialog) = &self.presets.dialog else {
            return;
        };
        let name = dialog.name.read(cx).text().trim().to_owned();
        let group = dialog.group.read(cx).text().trim().to_owned();
        let (command, params) = match &dialog.action {
            PresetAction::Create => (
                "preset.create",
                json!({"name":if name.is_empty() {"My Preset"} else {&name}, "group":if group.is_empty() {"User Presets"} else {&group}, "groups":dialog.groups}),
            ),
            PresetAction::Rename(id) => ("preset.rename", json!({"id":id,"name":name})),
            PresetAction::Move(id) => ("preset.move", json!({"id":id,"group":group})),
        };
        match self.editor.command(command, params) {
            Ok(_) => {
                self.presets.dialog = None;
                self.presets.open = true;
                self.status.clear();
                window.focus(&self.focus);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.presets.dialog {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn preset_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.presets.dialog.as_mut()?;
        let creating = matches!(dialog.action, PresetAction::Create);
        let moving = matches!(dialog.action, PresetAction::Move(_));
        if dialog.needs_focus {
            dialog.needs_focus = false;
            let input = if moving { &dialog.group } else { &dialog.name };
            window.focus(&input.read(cx).focus_handle(cx));
            for input in [&dialog.name, &dialog.group] {
                dialog.subscriptions.push(cx.subscribe_in(
                    input,
                    window,
                    |this, _, _: &crate::editors::input::Submitted, window, cx| {
                        this.submit_preset_dialog(window, cx)
                    },
                ));
            }
        }
        let focus = dialog.focus.clone();
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let title = if creating {
            "Create Preset"
        } else if moving {
            "New Group"
        } else {
            "Rename Preset"
        };
        let mut body = components::column().gap(scaled(8.));
        if !moving {
            body = body.child("Preset name").child(dialog.name.clone());
        }
        if creating || moving {
            body = body.child("Group").child(dialog.group.clone());
        }
        if creating {
            body = body.child(div().text_color(p.muted).child("Settings to include"));
            body = body.child(components::row().gap(scaled(8.)).children(
                [(true, "All"), (false, "None")].map(|(all, label)| {
                    button(
                        (ElementId::from("image-preset-groups"), label),
                        label,
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.presets.dialog {
                            dialog.groups = if all {
                                SettingsGroup::ALL.into_iter().map(group_key).collect()
                            } else {
                                BTreeSet::new()
                            };
                        }
                        cx.notify();
                    }))
                }),
            ));
            for (row, pair) in SettingsGroup::ALL.chunks(2).enumerate() {
                let mut line = components::row().gap(scaled(8.));
                for (column, group) in pair.iter().enumerate() {
                    let key = group_key(*group);
                    let checked = dialog.groups.contains(&key);
                    line = line.child(
                        button(
                            ("image-preset-include", row * 2 + column),
                            format!("{} {}", if checked { "☑" } else { "☐" }, group.label()),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .flex_1()
                        .min_w_0()
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(dialog) = &mut this.presets.dialog {
                                if !dialog.groups.remove(&key) {
                                    dialog.groups.insert(key.clone());
                                }
                            }
                            cx.notify();
                        })),
                    );
                }
                body = body.child(line);
            }
        }
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.danger).child(dialog.error.clone()));
        }
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(240., f32::from(scaled(460.)));
        let height = (f32::from(window.viewport_size().height) - 100.).max(160.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(black().opacity(0.2))
                .key_context("ImagesPresetDialog")
                .tab_group()
                .track_focus(&focus)
                .on_action(cx.listener(|this, _: &ImageCancelPreset, window, cx| {
                    this.presets.dialog = None;
                    window.focus(&this.focus);
                    cx.notify();
                }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            this.presets.dialog = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }
                        "enter" => this.submit_preset_dialog(window, cx),
                        _ => return,
                    }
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
                                .id("image-preset-form")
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
                                        "image-preset-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| {
                                            this.presets.dialog = None;
                                            window.focus(&this.focus);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        "image-preset-submit",
                                        if creating { "Create" } else { "Save" },
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.submit_preset_dialog(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
