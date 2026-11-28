//! Original Remove, Red Eye and History inspectors, backed by Lightcraft commands.
use super::*;
use lightcraft_engine::develop::{ControlSpec, Section, Track};

pub(super) struct RetouchState {
    pub mode: &'static str,
    pub size: f64,
    pub feather: f64,
    pub opacity: f64,
    pub visualize: bool,
    pub threshold: f64,
    pub pet: bool,
    pub eye: usize,
    pub history_context: Option<usize>,
    pub spot_drag: Option<(usize, bool, [f64; 2])>,
}
impl Default for RetouchState {
    fn default() -> Self {
        Self {
            mode: "remove",
            size: 0.02,
            feather: 50.0,
            opacity: 100.0,
            visualize: false,
            threshold: 50.0,
            pet: false,
            eye: 0,
            history_context: None,
            spot_drag: None,
        }
    }
}
fn control(id: &'static str, label: &'static str, min: f64, max: f64, default: f64) -> ControlSpec {
    ControlSpec {
        id,
        label,
        section: Section::Detail,
        min,
        max,
        default,
        step: 1.0,
        decimals: 0,
        track: Track::Plain,
    }
}

impl ImagesView {
    pub(super) fn preview_overlay(&self) -> lightcraft_engine::pipeline::Overlay {
        if self.right == Some(ImagePanel::Remove) && self.retouch.visualize {
            lightcraft_engine::pipeline::Overlay::Spots(
                self.retouch.threshold.clamp(0.0, 100.0).round() as u8,
            )
        } else if self.right == Some(ImagePanel::Masking) {
            self.masking.overlay(self.editor.session.active_mask)
        } else {
            lightcraft_engine::pipeline::Overlay::None
        }
    }
    pub(super) fn retouch_control(&mut self, id: &str, value: f64, cx: &mut Context<Self>) -> bool {
        if self.importing || self.processing {
            return true;
        }
        let field = match id {
            "ui.removeSize" => {
                self.retouch.size = value / 1000.0;
                Some(("size", self.retouch.size))
            }
            "ui.removeFeather" => {
                self.retouch.feather = value;
                Some(("feather", value))
            }
            "ui.removeOpacity" => {
                self.retouch.opacity = value;
                Some(("opacity", value))
            }
            "ui.spotsThreshold" => {
                self.retouch.threshold = value;
                if self.retouch.visualize {
                    self.refresh(cx);
                }
                cx.notify();
                return true;
            }
            "redEye.pupilSize" | "redEye.darken" => {
                let field = id
                    .split_once('.')
                    .map(|(_, field)| field)
                    .unwrap_or_default();
                self.command(
                    "develop.set",
                    json!({"control":format!("redEye.{}.{field}", self.retouch.eye),"value":value}),
                    cx,
                );
                return true;
            }
            _ => return false,
        };
        if let Some((field, value)) = field {
            if self.editor.session.active_spot.is_some() {
                self.command("spot.update", json!({field:value}), cx);
            }
        }
        cx.notify();
        true
    }

    pub(super) fn remove_inspector(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let settings = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.develop_of(id))
            .unwrap_or_default();
        if let Some(spot) = self
            .editor
            .session
            .active_spot
            .and_then(|index| settings.spots.get(index))
        {
            self.retouch.size = spot.size;
            self.retouch.feather = spot.feather;
            self.retouch.opacity = spot.opacity;
        }
        let mut body = components::column()
            .p(scaled(16.0))
            .gap(scaled(8.0))
            .child(components::section_header("Remove", p))
            .child(
                components::row().flex_wrap().children(
                    [
                        ("Remove", "remove"),
                        ("Content-Aware", "fill"),
                        ("Heal", "heal"),
                        ("Clone", "clone"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (label, mode))| {
                        button(
                            ("image-remove-mode", index),
                            label,
                            p,
                            if self.retouch.mode == mode {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.retouch.mode = mode;
                            this.tool = Some(mode);
                            this.library = false;
                            cx.notify();
                        }))
                    }),
                ),
            )
            .child(format!("{} spot(s) on this photo", settings.spots.len()))
            .child(
                button(
                    "image-find-dust",
                    "Find Dust Spots",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.background_command("spot.findDust", json!({}), cx)
                })),
            )
            .child(components::caption(
                "Paint over a distraction on the photo to remove it.",
                p,
            ));
        for (spec, value) in [
            (
                control("ui.removeSize", "Size", 1.0, 250.0, 20.0),
                self.retouch.size * 1000.0,
            ),
            (
                control("ui.removeFeather", "Feather", 0.0, 100.0, 50.0),
                self.retouch.feather,
            ),
            (
                control("ui.removeOpacity", "Opacity", 0.0, 100.0, 100.0),
                self.retouch.opacity,
            ),
        ] {
            body = body.child(self.slider(spec, value, p, cx));
        }
        if self.editor.session.active_spot.is_some() {
            body = body.child(
                components::row()
                    .flex_wrap()
                    .child(
                        button(
                            "image-spot-refresh",
                            "Refresh Source (/)",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.background_command("spot.refreshSource", json!({}), cx)
                        })),
                    )
                    .child(
                        button("image-spot-delete", "Delete (⌫)", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.command("spot.delete", json!({}), cx)
                            })),
                    ),
            );
        }
        body = body
            .child(
                button(
                    "image-visualize-spots",
                    format!(
                        "{} Visualize Spots (A)",
                        if self.retouch.visualize { "☑" } else { "☐" }
                    ),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.retouch.visualize = !this.retouch.visualize;
                    this.refresh(cx);
                    cx.notify();
                })),
            )
            .child(self.slider(
                control("ui.spotsThreshold", "Threshold", 0.0, 100.0, 50.0),
                self.retouch.threshold,
                p,
                cx,
            ));
        for (index, spot) in settings.spots.iter().enumerate() {
            let mode = match spot.mode {
                lightcraft_engine::develop::SpotMode::Remove => "Remove",
                lightcraft_engine::develop::SpotMode::Heal => "Heal",
                lightcraft_engine::develop::SpotMode::Clone => "Clone",
                lightcraft_engine::develop::SpotMode::Fill => "Content-Aware",
            };
            body = body.child(
                button(
                    ("image-spot-select", index),
                    format!("{mode} spot {}", index + 1),
                    p,
                    if self.editor.session.active_spot == Some(index) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .justify_start()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.command("spot.select", json!({"index":index}), cx);
                })),
            )
        }
        if !settings.spots.is_empty() {
            body = body.child(
                button(
                    "image-remove-clear",
                    "Delete all spots",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(settings) = this
                        .editor
                        .session
                        .active()
                        .and_then(|id| this.editor.session.develop_of(id))
                    {
                        for index in (0..settings.spots.len()).rev() {
                            this.command("spot.delete", json!({"index":index}), cx);
                        }
                    }
                })),
            );
        }
        body
    }

    pub(super) fn eye_inspector(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let settings = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.develop_of(id))
            .unwrap_or_default();
        let mut body = components::column()
            .p(scaled(16.0))
            .gap(scaled(8.0))
            .child(components::section_header("Red Eye", p))
            .child(
                components::row().flex_wrap().children(
                    [("Red Eye", false), ("Pet Eye", true)]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (label, pet))| {
                            button(
                                ("image-eye-mode", index),
                                label,
                                p,
                                if self.retouch.pet == pet {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.retouch.pet = pet;
                                    this.tool = Some("redeye");
                                    this.library = false;
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            )
            .child(components::caption(
                "Drag over an eye on the photo; the pupil inside is found automatically.",
                p,
            ));
        self.retouch.eye = self
            .retouch
            .eye
            .min(settings.red_eye.len().saturating_sub(1));
        if let Some(eye) = settings.red_eye.get(self.retouch.eye) {
            let index = self.retouch.eye;
            body = body.child(format!(
                "{} {} of {}",
                if eye.pet { "Pet Eye" } else { "Red Eye" },
                index + 1,
                settings.red_eye.len()
            ));
            for (field, value) in [("pupilSize", eye.pupil_size), ("darken", eye.darken)] {
                if let Some(spec) =
                    lightcraft_engine::develop::controls::find(&format!("redEye.{index}.{field}"))
                {
                    body = body.child(self.slider(*spec, value, p, cx));
                }
            }
            if eye.pet {
                let on = eye.catchlight.is_some();
                body = body.child(
                    button(
                        "image-eye-catchlight",
                        format!("{} Add Catchlight", if on { "☑" } else { "☐" }),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("redeye.catchlight", json!({"index":index,"on":!on}), cx)
                    })),
                );
            }
            body = body.child(
                button("image-eye-delete", "Delete", p, ButtonVariant::Ghost).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.command("redeye.delete", json!({"index":index}), cx)
                    }),
                ),
            );
            for (index, eye) in settings.red_eye.iter().enumerate() {
                body = body.child(
                    button(
                        ("image-eye-select", index),
                        format!(
                            "{} {}",
                            if eye.pet { "Pet Eye" } else { "Red Eye" },
                            index + 1
                        ),
                        p,
                        if self.retouch.eye == index {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.retouch.eye = index;
                        cx.notify();
                    })),
                );
            }
            if settings.red_eye.len() > 1 {
                body = body.child(
                    button("image-eyes-clear", "Delete all", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, _, cx| {
                            if let Some(settings) = this
                                .editor
                                .session
                                .active()
                                .and_then(|id| this.editor.session.develop_of(id))
                            {
                                for index in (0..settings.red_eye.len()).rev() {
                                    this.command("redeye.delete", json!({"index":index}), cx);
                                }
                            }
                        }),
                    ),
                );
            }
        }
        body
    }

    pub(super) fn history_inspector(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut body = components::column()
            .p(scaled(16.0))
            .gap(scaled(4.0))
            .child(components::section_header("History", p));
        let Some(photo) = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.catalog.photo(id))
            .cloned()
        else {
            return body;
        };
        if photo.history.is_empty() {
            return body.child(components::caption("No edits yet.", p));
        }
        let cursor = photo.history_index();
        for (index, step) in photo.history.iter().enumerate().rev() {
            let name = step.label.clone();
            body = body.child(
                button(
                    ("image-history", index),
                    name.clone(),
                    p,
                    if cursor == Some(index) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .justify_start()
                .text_color(if cursor.is_some_and(|cursor| index > cursor) {
                    p.muted
                } else {
                    p.ink
                })
                .child(components::icon("clock", p.muted, 14.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.command("history.restore", json!({"index":index}), cx)
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.retouch.history_context = Some(index);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                ),
            );
            if self.retouch.history_context == Some(index) {
                body = body.child(
                    components::column()
                        .p(scaled(6.0))
                        .gap(scaled(2.0))
                        .border_1()
                        .border_color(p.line)
                        .child(
                            button(
                                ("image-history-before", index),
                                "Copy History Step Settings to Before",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.retouch.history_context = None;
                                    this.command(
                                        "beforeAfter.setBefore",
                                        json!({"source":"history","index":index}),
                                        cx,
                                    );
                                },
                            )),
                        )
                        .child(
                            button(
                                ("image-history-version", index),
                                "Create Version from Step",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.retouch.history_context = None;
                                    this.command("history.restore", json!({"index":index}), cx);
                                    this.command("version.create", json!({"name":name}), cx);
                                },
                            )),
                        )
                        .child(
                            button(
                                ("image-history-dismiss", index),
                                "Close",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.retouch.history_context = None;
                                cx.notify();
                            })),
                        ),
                );
            }
        }
        body.child(
            button(
                "image-history-clear",
                "Clear History",
                p,
                ButtonVariant::Ghost,
            )
            .on_click(cx.listener(|this, _, _, cx| this.command("history.clear", json!({}), cx))),
        )
    }
}
