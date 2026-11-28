//! Original grouped Presets column and context commands, with variable-height virtualization.
use super::presets_state::{AppliedPreset, PresetAction, PresetContext, PresetRow};
use super::*;
use lightcraft_engine::develop::{ControlSpec, Section, Track};

impl ImagesView {
    fn hover_preset(&mut self, id: String, over: bool, cx: &mut Context<Self>) {
        let key = format!("preset:{id}");
        if !over {
            if self
                .variants
                .hover
                .as_ref()
                .is_some_and(|look| look.key == key)
            {
                self.variants.hover = None;
                self.refresh(cx);
                cx.notify();
            }
            return;
        }
        let Some(current) = self
            .editor
            .session
            .active()
            .and_then(|photo| self.editor.session.develop_of(photo))
        else {
            return;
        };
        let Some(preset) = self
            .editor
            .session
            .presets
            .iter()
            .find(|preset| preset.id == id)
        else {
            return;
        };
        let label = format!("Preset: {}", preset.name);
        let settings = Arc::new(preset.apply(&current, 1.));
        self.hover_look(key, label, settings, true, cx);
    }
    pub(super) fn run_preset(&mut self, command: &str, params: Value, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        self.presets.context = None;
        self.status = self
            .editor
            .command(command, params)
            .err()
            .unwrap_or_default();
        cx.notify();
    }
    fn apply_preset(&mut self, id: String, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        self.end_slider(cx);
        self.variants.hover = None;
        match self
            .editor
            .command("preset.apply", json!({"id":id,"amount":100}))
        {
            Ok(_) => {
                self.presets.applied = Some(AppliedPreset::new(&self.editor.session, id, 100.));
                self.status.clear();
                self.thumbnails.clear();
                self.refresh(cx);
            }
            Err(error) => self.status = error,
        }
        cx.notify();
    }
    pub(super) fn preset_control(&mut self, id: &str, value: f64, cx: &mut Context<Self>) -> bool {
        if id != "presetAmount" {
            return false;
        }
        let Some(last) = self
            .presets
            .applied
            .clone()
            .filter(|last| last.current(&self.editor.session))
        else {
            self.presets.applied = None;
            cx.notify();
            return true;
        };
        if let Err(error) = self.editor.undo() {
            self.status = error;
            cx.notify();
            return true;
        }
        match self
            .editor
            .command("preset.apply", json!({"id":last.id,"amount":value}))
        {
            Ok(_) => {
                self.presets.applied =
                    Some(AppliedPreset::new(&self.editor.session, last.id, value));
                self.status.clear();
                self.thumbnails.clear();
                self.refresh(cx);
            }
            Err(error) => {
                let _ = self.editor.redo();
                self.presets.applied = None;
                self.status = error;
            }
        }
        cx.notify();
        true
    }
    pub(super) fn preset_panel(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        if self
            .presets
            .applied
            .as_ref()
            .is_some_and(|last| !last.current(&self.editor.session))
        {
            self.presets.applied = None;
        }
        let mut body = components::column()
            .h_full()
            .min_h_0()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line)
            .child(
                components::row()
                    .h(scaled(46.))
                    .px(scaled(18.))
                    .flex_shrink_0()
                    .child(div().flex_1().text_size(scaled(15.)).child("Presets"))
                    .child(
                        button("image-preset-more", "⋯", p, ButtonVariant::Ghost)
                            .w(scaled(28.))
                            .px_0()
                            .tooltip(move |_, cx| components::tooltip("More preset options", p, cx))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.presets.context = Some(PresetContext::More);
                                cx.notify();
                            })),
                    )
                    .child(
                        button("image-preset-create", "+", p, ButtonVariant::Ghost)
                            .w(scaled(28.))
                            .px_0()
                            .when(self.editor.session.active().is_none(), |button| {
                                button.opacity(0.45)
                            })
                            .tooltip(move |_, cx| components::tooltip("Create Preset…", p, cx))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_preset_dialog(PresetAction::Create, cx)
                            })),
                    ),
            );
        if let Some(last) = &self.presets.applied {
            let spec = ControlSpec {
                id: "presetAmount",
                label: "Amount",
                section: Section::Profile,
                min: 0.,
                max: 200.,
                default: 100.,
                step: 1.,
                decimals: 0,
                track: Track::Plain,
            };
            body = body.child(self.slider(spec, last.amount, p, cx));
        }
        let rows = self.presets.rows(&self.editor.session);
        body = body.child(
            list(
                self.presets.list.clone(),
                cx.processor(move |this, index: usize, _, cx| {
                    rows.get(index)
                        .map(|row| this.preset_row(row.clone(), index, p, cx))
                        .unwrap_or_else(|| div().into_any_element())
                }),
            )
            .flex_1()
            .min_h_0(),
        );
        if let Some(context) = self.presets.context.clone() {
            body = body.child(self.preset_context(context, p, cx));
        }
        body.into_any_element()
    }
    fn preset_row(
        &mut self,
        row: PresetRow,
        index: usize,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match row {
            PresetRow::Group(name) => {
                let closed = self.presets.collapsed.contains(&name);
                let menu = name.clone();
                button(
                    ("image-preset-group", index),
                    format!("{} {name}", if closed { "›" } else { "⌄" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .w_full()
                .h(scaled(32.))
                .px(scaled(18.))
                .justify_start()
                .text_size(scaled(13.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.presets.collapsed.remove(&name) {
                        this.presets.collapsed.insert(name.clone());
                    }
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.presets.context = Some(PresetContext::Group(menu.clone()));
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
            PresetRow::Preset { id, name, favorite } => {
                let menu = id.clone();
                let hover = id.clone();
                let thumbs = self.presets.thumbs && self.editor.session.active().is_some();
                let look = if thumbs {
                    self.editor
                        .session
                        .active()
                        .and_then(|photo| self.editor.session.develop_of(photo))
                        .and_then(|settings| {
                            self.editor
                                .session
                                .presets
                                .iter()
                                .find(|preset| preset.id == id)
                                .map(|preset| Arc::new(preset.apply(&settings, 1.)))
                        })
                } else {
                    None
                };
                let image = look.and_then(|settings| self.variant_thumbnail(settings, cx));
                let active = self
                    .presets
                    .applied
                    .as_ref()
                    .is_some_and(|last| last.id == id);
                button(
                    ("image-preset-row", index),
                    "",
                    p,
                    if active {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .w_full()
                .h(scaled(if thumbs { 54. } else { 26. }))
                .pl(scaled(if thumbs { 36. } else { 40. }))
                .pr(scaled(18.))
                .py_0()
                .justify_start()
                .text_size(scaled(13.))
                .gap(scaled(10.))
                .when(thumbs, |row| {
                    row.child(
                        div()
                            .w(scaled(66.))
                            .h(scaled(44.))
                            .flex_shrink_0()
                            .bg(p.canvas)
                            .rounded(scaled(2.))
                            .overflow_hidden()
                            .children(
                                image.map(|image| {
                                    img(image).size_full().object_fit(ObjectFit::Cover)
                                }),
                            ),
                    )
                })
                .child(div().flex_1().min_w_0().truncate().child(name))
                .when(favorite, |button| {
                    button.child(components::icon("star", p.accent, 12.))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.apply_preset(id.clone(), cx)))
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    this.hover_preset(hover.clone(), *over, cx)
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.presets.context = Some(PresetContext::Preset(menu.clone()));
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .into_any_element()
            }
        }
    }
    fn preset_context(&self, context: PresetContext, p: Palette, cx: &Context<Self>) -> AnyElement {
        let mut menu = components::column().gap(scaled(2.));
        match context {
            PresetContext::More => {
                let thumbs = self.presets.thumbs;
                menu = menu.child(
                    button(
                        "presets-show-thumbnails",
                        format!("{} Show Thumbnails", if thumbs { "☑" } else { "☐" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.presets.thumbs = !thumbs;
                        cx.notify();
                    })),
                );
                menu = menu.child(
                    button(
                        "presets-import",
                        "Import Profiles & Presets…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(|this, _, _, cx| this.import_presets(cx))),
                );
                let available = self
                    .editor
                    .session
                    .presets
                    .iter()
                    .any(|preset| !preset.builtin);
                menu = menu.child(
                    button(
                        "presets-export",
                        "Export User Presets…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .when(!available, |button| button.opacity(0.45))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if available {
                            this.export_presets(None, cx);
                        }
                    })),
                );
            }
            PresetContext::Group(group) => {
                menu = menu.child(
                    button(
                        "presets-export-group",
                        "Export Group…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.export_presets(Some(group.clone()), cx)
                    })),
                )
            }
            PresetContext::Preset(id) => {
                if let Some(preset) = self
                    .editor
                    .session
                    .presets
                    .iter()
                    .find(|preset| preset.id == id)
                {
                    let value = id.clone();
                    menu = menu.child(
                        button(
                            "preset-favorite",
                            if preset.favorite {
                                "Remove from Favorites"
                            } else {
                                "Add to Favorites"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_preset("preset.favorite", json!({"id":value}), cx)
                        })),
                    );
                    if !preset.builtin {
                        let value = id.clone();
                        menu = menu.child(
                            button(
                                "preset-update",
                                "Update with Current Settings",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .justify_start()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.run_preset("preset.update", json!({"id":value}), cx)
                                },
                            )),
                        );
                        let value = id.clone();
                        menu = menu.child(
                            button("preset-rename", "Rename…", p, ButtonVariant::Ghost)
                                .justify_start()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_preset_dialog(PresetAction::Rename(value.clone()), cx)
                                })),
                        );
                        let value = id.clone();
                        menu = menu.child(
                            button("preset-move", "Move to Group", p, ButtonVariant::Ghost)
                                .justify_start()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.presets.context = Some(PresetContext::Move(value.clone()));
                                    cx.notify();
                                })),
                        );
                        menu = menu.child(
                            button("preset-delete", "Delete Preset", p, ButtonVariant::Ghost)
                                .justify_start()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.run_preset("preset.delete", json!({"id":id}), cx)
                                })),
                        );
                    }
                }
            }
            PresetContext::Move(id) => {
                let current = self
                    .editor
                    .session
                    .presets
                    .iter()
                    .find(|preset| preset.id == id)
                    .map(|preset| preset.group.as_str());
                let groups: BTreeSet<_> = self
                    .editor
                    .session
                    .presets
                    .iter()
                    .filter(|preset| !preset.builtin && Some(preset.group.as_str()) != current)
                    .map(|preset| preset.group.clone())
                    .collect();
                for (index, group) in groups.into_iter().enumerate() {
                    let value = id.clone();
                    menu = menu.child(
                        button(
                            ("preset-move-group", index),
                            group.clone(),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_preset("preset.move", json!({"id":value,"group":group}), cx)
                        })),
                    );
                }
                menu = menu.child(
                    button("preset-new-group", "New Group…", p, ButtonVariant::Ghost)
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_preset_dialog(PresetAction::Move(id.clone()), cx)
                        })),
                );
            }
        }
        menu = menu.child(
            button("preset-close-menu", "Close", p, ButtonVariant::Ghost).on_click(cx.listener(
                |this, _, _, cx| {
                    this.presets.context = None;
                    cx.notify();
                },
            )),
        );
        div()
            .id("preset-context-menu")
            .flex_shrink_0()
            .max_h(scaled(220.))
            .overflow_y_scroll()
            .p(scaled(6.))
            .border_t_1()
            .border_color(p.line)
            .child(menu)
            .into_any_element()
    }
}
