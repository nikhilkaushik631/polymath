//! Original Masking inspector controls, backed by Lightcraft mask commands.
use super::*;
use lightcraft_engine::develop::{ControlSpec, DevelopSettings, Section, Track};
use lightcraft_engine::pipeline::MaskView;

pub(super) fn control(
    id: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    default: f64,
) -> ControlSpec {
    ControlSpec {
        id,
        label,
        section: Section::Light,
        min,
        max,
        default,
        step: 1.,
        decimals: 0,
        track: Track::Plain,
    }
}
const KINDS: &[(&str, &str, &str)] = &[
    ("object", "Object", "user-round"),
    ("prompt", "Describe", "type"),
    ("subject", "Subject", "user-round"),
    ("sky", "Sky", "sun"),
    ("background", "Background", "image"),
    ("brush", "Brush", "brush"),
    ("linear", "Linear", "minus"),
    ("radial", "Radial", "circle"),
    ("luminanceRange", "Luminance", "sliders-horizontal"),
    ("colorRange", "Color", "pipette"),
];
// Original masking grid policy: measure labels before selecting three/four columns.
fn tile_layout(width: f32, label: impl Fn(f32) -> f32) -> (f32, f32) {
    let room = |columns: usize| ((width - (columns as f32 - 1.) * 6.) / columns as f32).floor();
    for columns in [4, 3, 2] {
        let width = room(columns);
        if columns == 4 && width < 48. {
            continue;
        }
        for size in [10.5, 9.5] {
            let need = (label(size) + 6.).ceil();
            if need <= width {
                return (width.min(52.0f32.max(need)), size);
            }
        }
    }
    (room(2).max(24.), 9.5)
}

impl ImagesView {
    pub(super) fn select_mask_component(&mut self, mid: u32, index: usize, cx: &mut Context<Self>) {
        self.masking.component = index;
        self.command("mask.select", json!({"id":mid}), cx);
        self.tool = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.develop_of(id))
            .and_then(|settings| {
                settings
                    .masks
                    .iter()
                    .find(|mask| mask.id == mid)
                    .and_then(|mask| mask.components.get(index))
                    .and_then(|component| masking::tool(&component.shape))
            });
    }
    fn rename_mask(
        &mut self,
        mid: u32,
        component: Option<usize>,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.masking.renaming = Some((mid, component));
        self.masking.describe = None;
        self.edit_text
            .update(cx, |input, cx| input.set_text(name, cx));
        window.focus(&self.edit_text.focus_handle(cx));
        cx.notify();
    }
    pub(super) fn masking_control(&mut self, id: &str, value: f64, cx: &mut Context<Self>) -> bool {
        if self.mask_shape_control(id, value, cx) {
            return true;
        }
        match id {
            "ui.brushSize" => self.masking.brush_size = value / 400.,
            "ui.brushFeather" => self.masking.brush_feather = value,
            "ui.brushFlow" => self.masking.brush_flow = value,
            "ui.maskOverlayOpacity" => {
                self.masking.opacity = value.round() as u8;
                self.refresh(cx);
            }
            "ui.maskRefine" => self.command("mask.refine", json!({"value":value}), cx),
            _ => return false,
        }
        cx.notify();
        true
    }
    fn create_mask(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        if self.processing || self.importing {
            return;
        }
        let op = self.masking.adding.take();
        if kind == "brush" && op == Some("intersect") {
            self.status = "Choose a gradient or range to intersect a mask".into();
            cx.notify();
            return;
        }
        if kind == "brush" && op == Some("subtract") {
            self.tool = Some("brush");
            self.masking.brush_erase = true;
            self.library = false;
            cx.notify();
            return;
        }
        if kind == "prompt" {
            self.masking.describe = Some(op.unwrap_or("new"));
            self.edit_text
                .update(cx, |input, cx| input.set_text("", cx));
            cx.notify();
            return;
        }
        let (command, params) = if let Some(op) = op {
            ("mask.addComponent", json!({"kind":kind,"op":op}))
        } else {
            ("mask.add", json!({"kind":kind}))
        };
        // AI commands execute on the same bounded workers; an unavailable model stays a visible error.
        if matches!(kind, "object" | "prompt") {
            self.background_command(command, params, cx);
        } else {
            self.command(command, params, cx);
            if !self.status.is_empty() {
                return;
            }
        }
        self.masking.component = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.develop_of(id))
            .and_then(|settings| {
                settings
                    .masks
                    .iter()
                    .find(|mask| Some(mask.id) == self.editor.session.active_mask)
                    .map(|mask| mask.components.len().saturating_sub(1))
            })
            .unwrap_or(0);
        self.tool = match kind {
            "brush" | "linear" | "radial" | "colorRange" | "object" => Some(kind),
            _ => None,
        };
        self.masking.brush_erase = op == Some("subtract") && kind == "brush";
        self.library = false;
        cx.notify();
    }
    pub(super) fn masking_panel(
        &mut self,
        settings: &DevelopSettings,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // This inspector is 250 logical points with the original 24-point insets.
        let (tile, label_size) = tile_layout(250. - 48., |size| {
            KINDS
                .iter()
                .map(|(_, label, _)| {
                    let run = TextRun {
                        len: label.len(),
                        font: font("Inter"),
                        color: p.muted,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    window
                        .text_system()
                        .shape_line((*label).into(), scaled(size), &[run], None)
                        .width
                        / scaled(1.)
                })
                .fold(0., f32::max)
        });
        let mut body = components::column()
            .gap(scaled(8.))
            .pb(scaled(30.))
            .child(components::section_header("Masking", p))
            .child(
                div()
                    .px(scaled(24.))
                    .text_color(p.muted)
                    .child("Create New Mask"),
            )
            .child(
                components::row()
                    .px(scaled(24.))
                    .gap(scaled(6.))
                    .flex_wrap()
                    .children(
                        KINDS
                            .iter()
                            .enumerate()
                            .map(|(index, &(kind, label, icon))| {
                                button(
                                    ("image-mask-create", index),
                                    "",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .w(scaled(tile))
                                .h(scaled(52.))
                                .p(scaled(3.))
                                .flex_col()
                                .gap(scaled(3.))
                                .child(components::icon(icon, p.ink, 20.))
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_size(scaled(label_size))
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .child(label),
                                )
                                .tooltip(move |_, cx| components::tooltip(label, p, cx))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.create_mask(kind, cx)),
                                )
                            }),
                    ),
            );
        if let Some(op) = self.masking.describe {
            body = body.child(
                components::column()
                    .px(scaled(18.))
                    .gap(scaled(6.))
                    .child(self.edit_text.clone())
                    .child(
                        button("image-mask-describe", "Select", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let text = this.edit_text.read(cx).text().trim().to_owned();
                                if text.is_empty() {
                                    this.status = "Describe what to select".into();
                                    cx.notify();
                                    return;
                                }
                                let command = if op == "new" {
                                    "mask.add"
                                } else {
                                    "mask.addComponent"
                                };
                                this.background_command(
                                    command,
                                    json!({"kind":"prompt","text":text,"op":op}),
                                    cx,
                                );
                            })),
                    ),
            );
        }
        body = body
            .child(
                button(
                    "image-mask-show-pins",
                    if self.masking.pins {
                        "☑ Show Pins"
                    } else {
                        "☐ Show Pins"
                    },
                    p,
                    ButtonVariant::Ghost,
                )
                .mx(scaled(18.))
                .justify_start()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.masking.pins = !this.masking.pins;
                    cx.notify();
                })),
            )
            .child(
                components::row().px(scaled(18.)).flex_wrap().child(
                    button(
                        "image-mask-overlay",
                        if self.masking.overlay {
                            "☑ Show Overlay (O)"
                        } else {
                            "☐ Show Overlay (O)"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.masking.overlay = !this.masking.overlay;
                        this.refresh(cx);
                    })),
                ),
            )
            .child(
                components::row().px(scaled(18.)).flex_wrap().child(
                    button(
                        "image-mask-overlay-all",
                        if self.masking.all {
                            "☑ All Masks"
                        } else {
                            "☐ All Masks"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.masking.all = !this.masking.all;
                        this.refresh(cx);
                    })),
                ),
            )
            .child(components::row().px(scaled(18.)).flex_wrap().children(
                MaskView::ALL.into_iter().enumerate().map(|(index, mode)| {
                    button(
                        ("image-mask-overlay-mode", index),
                        mode.label(),
                        p,
                        if self.masking.view == mode {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .text_size(scaled(10.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.masking.view = mode;
                        this.refresh(cx);
                    }))
                }),
            ));
        if matches!(self.masking.view, MaskView::Color | MaskView::ColorOnBw) {
            body = body.child(
                components::row().px(scaled(18.)).children(
                    [
                        [230, 30, 40],
                        [40, 200, 70],
                        [40, 110, 240],
                        [250, 210, 30],
                        [255, 255, 255],
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, color)| {
                        button(("image-mask-color", index), "", p, ButtonVariant::Ghost)
                            .w(scaled(22.))
                            .h(scaled(22.))
                            .p(scaled(3.))
                            .child(div().size(scaled(14.)).rounded(scaled(3.)).bg(rgb((color[0]
                                as u32)
                                << 16
                                | (color[1] as u32) << 8
                                | color[2] as u32)))
                            .when(color == self.masking.color, |b| {
                                b.border_1().border_color(p.ink)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.masking.color = color;
                                this.refresh(cx);
                            }))
                    }),
                ),
            );
            body = body.child(self.slider(
                control("ui.maskOverlayOpacity", "Opacity", 0., 100., 50.),
                self.masking.opacity as f64,
                p,
                cx,
            ));
        }
        for (index, mask) in settings.masks.iter().enumerate() {
            let mid = mask.id;
            body = body.child(
                button(
                    ("image-mask", mid as usize),
                    mask.name.clone(),
                    p,
                    if self.editor.session.active_mask == Some(mid) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .mx(scaled(18.))
                .justify_start()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_mask_component(mid, 0, cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.masking.context = Some(mid);
                        cx.notify();
                    }),
                ),
            );
            if self.masking.context == Some(mid) {
                let name = mask.name.clone();
                body = body.child(
                    button(
                        ("image-mask-rename", index),
                        "Rename…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.rename_mask(mid, None, &name, window, cx)
                    })),
                );
                let actions: Vec<(&str, &'static str, Value)> = vec![
                    ("Duplicate Mask", "mask.duplicate", json!({"id":mid})),
                    (
                        "Duplicate and Invert Mask",
                        "mask.duplicate",
                        json!({"id":mid,"invert":true}),
                    ),
                    ("Invert Mask", "mask.invert", json!({"id":mid})),
                    (
                        if mask.visible {
                            "Hide Mask"
                        } else {
                            "Show Mask"
                        },
                        "mask.visible",
                        json!({"id":mid}),
                    ),
                    ("Move Up", "mask.move", json!({"id":mid,"delta":-1})),
                    ("Move Down", "mask.move", json!({"id":mid,"delta":1})),
                    ("Delete Mask", "mask.delete", json!({"id":mid})),
                ];
                body = body.child(
                    components::column().px(scaled(24.)).children(
                        actions
                            .into_iter()
                            .enumerate()
                            .map(|(item, (label, command, params))| {
                                button(
                                    ("image-mask-context", index * 10 + item),
                                    label,
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .justify_start()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.masking.context = None;
                                        this.command(command, params.clone(), cx);
                                    },
                                ))
                            }),
                    ),
                );
            }
        }
        if let Some((mid, component)) = self.masking.renaming {
            body = body.child(components::column().px(scaled(18.)).child(self.edit_text.clone())
                .child(button("image-mask-rename-save", "Save name", p, ButtonVariant::Secondary)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let name = this.edit_text.read(cx).text().trim().to_owned();
                        if let Some(index) = component {
                            this.command("mask.component", json!({"id":mid,"component":index,"action":"rename","name":name}), cx);
                        } else {
                            this.command("mask.rename", json!({"id":mid,"name":name}), cx);
                        }
                        this.masking.renaming = None;
                        this.masking.context = None;
                        window.focus(&this.focus);
                        cx.notify();
                    }))));
        }
        let Some(mask) = settings
            .masks
            .iter()
            .find(|mask| Some(mask.id) == self.editor.session.active_mask)
        else {
            return body;
        };
        let mid = mask.id;
        for (index, component) in mask.components.iter().enumerate() {
            let label = component
                .name
                .clone()
                .unwrap_or_else(|| masking::kind_label(&component.shape).into());
            body = body.child(
                button(
                    ("image-mask-component", index),
                    label,
                    p,
                    if self.masking.component == index {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .mx(scaled(30.))
                .justify_start()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_mask_component(mid, index, cx);
                })),
            );
            if self.masking.component == index {
                body = body.child(self.mask_shape_panel(&component.shape, p, cx));
                if index > 0 {
                    use lightcraft_engine::develop::MaskOp;
                    let modes = [
                        ("Add", "add", MaskOp::Add),
                        ("Subtract", "subtract", MaskOp::Subtract),
                        ("Intersect", "intersect", MaskOp::Intersect),
                    ];
                    let mut row = components::row().px(scaled(18.)).flex_wrap().child("Mode");
                    for (choice, (label, op, value)) in modes.into_iter().enumerate() {
                        let variant = if component.op == value {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        };
                        row = row.child(
                            button(("image-mask-component-mode", choice), label, p, variant)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let params = json!({
                                        "id": mid, "component": index, "action": "op", "op": op
                                    });
                                    this.command("mask.component", params, cx);
                                })),
                        );
                    }
                    body = body.child(row);
                }
                let name = component.name.clone().unwrap_or_default();
                body = body.child(
                    button(
                        ("image-component-rename", index),
                        "Rename…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.rename_mask(mid, Some(index), &name, window, cx)
                    })),
                );
                body = body.child(
                    components::row().px(scaled(30.)).flex_wrap().children(
                        [
                            ("Invert", "invert"),
                            ("Duplicate", "duplicate"),
                            ("Delete", "delete"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(action_index, (label, action))| {
                            button(
                                ("image-component-action", action_index),
                                label,
                                p,
                                ButtonVariant::Ghost,
                            )
                            .text_size(scaled(10.))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.command(
                                        "mask.component",
                                        json!({"id":mid,"component":index,"action":action}),
                                        cx,
                                    )
                                },
                            ))
                        }),
                    ),
                );
            }
        }
        body = body.child(
            components::row().px(scaled(18.)).flex_wrap().children(
                [
                    ("Add", "add"),
                    ("Subtract", "subtract"),
                    ("Intersect", "intersect"),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, (label, op))| {
                    button(
                        ("image-mask-op", index),
                        label,
                        p,
                        if self.masking.adding == Some(op) {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.masking.adding = Some(op);
                        this.status = format!("Choose a selection to {}", op);
                        cx.notify();
                    }))
                }),
            ),
        );
        if self.tool == Some("brush") {
            body = body
                .child(components::section_header("Brush", p))
                .child(
                    components::row()
                        .px(scaled(18.))
                        .child(
                            button(
                                "image-brush-add",
                                "Add",
                                p,
                                if !self.masking.brush_erase {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.masking.brush_erase = false;
                                cx.notify();
                            })),
                        )
                        .child(
                            button(
                                "image-brush-erase",
                                "Erase",
                                p,
                                if self.masking.brush_erase {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.masking.brush_erase = true;
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    button(
                        "image-brush-auto",
                        if self.masking.auto_mask {
                            "☑ Auto Mask"
                        } else {
                            "☐ Auto Mask"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.masking.auto_mask = !this.masking.auto_mask;
                        cx.notify();
                    })),
                );
            for (spec, value) in [
                (
                    control("ui.brushSize", "Size", 1., 100., 1.),
                    self.masking.brush_size * 400.,
                ),
                (
                    control("ui.brushFeather", "Feather", 0., 100., 0.),
                    self.masking.brush_feather,
                ),
                (
                    control("ui.brushFlow", "Flow", 1., 100., 1.),
                    self.masking.brush_flow,
                ),
            ] {
                body = body.child(self.slider(spec, value, p, cx));
            }
        }
        for spec in masking::LOCAL {
            body = body.child(self.slider(*spec, masking::local_get(&mask.adjust, spec.id), p, cx));
        }
        body.child(self.slider(
            control("mask.amount", "Amount", 0., 200., 100.),
            mask.adjust.amount,
            p,
            cx,
        ))
        .child(self.slider(
            control("ui.maskRefine", "Refine Edges", 0., 100., 0.),
            mask.refine,
            p,
            cx,
        ))
    }
}
