//! Original Crop, Aspect Ratio, Straighten, Overlay and Geometry inspector.
//! Prepared with the original engine commands; mounted with the uncropped canvas slice.
use super::crop_guides::CropOverlay;
use super::*;
use lightcraft_engine::develop::{self, DevelopSettings, Section, Upright};

const ASPECT_PRESETS: [(&str, &str); 10] = [
    ("Free", "free"),
    ("Original", "original"),
    ("1 × 1", "1x1"),
    ("4 × 5 / 8 × 10", "4x5"),
    ("8.5 × 11", "8.5x11"),
    ("5 × 7", "5x7"),
    ("2 × 3 / 4 × 6", "2x3"),
    ("4 × 3", "4x3"),
    ("16 × 9", "16x9"),
    ("16 × 10", "16x10"),
];
fn aspect_label(aspect: Option<(u32, u32)>, original: f64) -> String {
    let Some((w, h)) = aspect else {
        return "Free".into();
    };
    if w == 0 || h == 0 {
        return "Free".into();
    }
    let r = w as f64 / h as f64;
    let matches = |q: f64| {
        q.is_finite() && q > 0. && ((r - q).abs() / q < 0.004 || (1. / r - q).abs() / q < 0.004)
    };
    if matches(original) {
        return "Original".into();
    }
    for (label, key) in ASPECT_PRESETS {
        if let Some((x, y)) = key.split_once('x')
            && let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>())
            && matches(x / y)
        {
            return label.into();
        }
    }
    format!("{:.2} : 1", r.max(1. / r))
}
impl ImagesView {
    fn apply_custom_aspect(&mut self, cx: &mut Context<Self>) {
        let Some(inputs) = &self.crop.custom else {
            return;
        };
        let number = |i: usize| {
            inputs[i]
                .read(cx)
                .text()
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite() && *value > 0. && *value <= 1000.)
        };
        if let (Some(w), Some(h)) = (number(0), number(1))
            && (1. / lightcraft_geom::MAX_RATIO..=lightcraft_geom::MAX_RATIO).contains(&(w / h))
        {
            self.command("crop.aspect", json!({"aspect":[w,h]}), cx);
            self.crop.aspect_open = false;
        } else {
            self.status = "Enter a valid positive crop ratio.".into();
        }
        cx.notify();
    }
    pub(super) fn crop_panel(
        &mut self,
        settings: &DevelopSettings,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let original = self
            .editor
            .session
            .active()
            .and_then(|id| self.editor.session.catalog.photo(id))
            .map(|photo| {
                if settings.orientation.swaps_axes() {
                    photo.height.max(1) as f64 / photo.width.max(1) as f64
                } else {
                    photo.width.max(1) as f64 / photo.height.max(1) as f64
                }
            })
            .unwrap_or(1.);
        let locked = settings.crop.aspect.is_some();
        let mut body = components::column().gap(scaled(6.)).child(
            div()
                .h(scaled(46.))
                .px(scaled(24.))
                .flex()
                .items_center()
                .text_size(scaled(15.))
                .child("Crop"),
        );
        let mut options = components::column().px(scaled(18.)).gap(scaled(6.)).child(
            components::row()
                .flex_wrap()
                .gap(scaled(4.))
                .child("Aspect Ratio")
                .child(
                    button(
                        "image-crop-aspect",
                        format!("{} ▾", aspect_label(settings.crop.aspect, original)),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.crop.aspect_open = !this.crop.aspect_open;
                        cx.notify();
                    })),
                )
                .child(
                    button(
                        "image-crop-lock",
                        if locked { "Locked" } else { "Lock" },
                        p,
                        if locked {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.command("crop.aspect", json!({"aspect":"toggle"}), cx)
                    })),
                ),
        );
        if self.crop.aspect_open {
            let mut menu = components::column().gap(scaled(2.));
            for (index, (label, value)) in ASPECT_PRESETS.into_iter().enumerate() {
                menu = menu.child(
                    button(("image-crop-ratio", index), label, p, ButtonVariant::Ghost)
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.crop.aspect_open = false;
                            this.command("crop.aspect", json!({"aspect":value}), cx);
                        })),
                );
            }
            if self.crop.custom.is_none() {
                self.crop.custom = Some([
                    cx.new(|cx| TextInput::new("3", self.dark, cx)),
                    cx.new(|cx| TextInput::new("2", self.dark, cx)),
                ]);
            }
            if let Some(inputs) = &self.crop.custom {
                menu = menu.child(
                    components::row()
                        .gap(scaled(4.))
                        .child("Custom")
                        .child(div().w(scaled(40.)).child(inputs[0].clone()))
                        .child("×")
                        .child(div().w(scaled(40.)).child(inputs[1].clone()))
                        .child(
                            button("image-crop-custom-apply", "Apply", p, ButtonVariant::Ghost)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.apply_custom_aspect(cx)),
                                ),
                        ),
                );
            }
            options = options.child(
                div()
                    .id("image-crop-aspect-menu")
                    .max_h(scaled(280.))
                    .overflow_y_scroll()
                    .border_1()
                    .border_color(p.line)
                    .child(menu),
            );
        }
        for (row, items) in [
            [
                ("Rotate Left", "photo.rotateLeft"),
                ("Rotate Right", "photo.rotateRight"),
            ],
            [
                ("Flip H", "photo.flipHorizontal"),
                ("Flip V", "photo.flipVertical"),
            ],
            [
                ("Swap Aspect (X)", "crop.rotateAspect"),
                ("Reset", "crop.reset"),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            options = options.child(components::row().flex_wrap().gap(scaled(4.)).children(
                items.into_iter().enumerate().map(|(i, (label, command))| {
                    let active = match command {
                        "photo.flipHorizontal" => settings.crop.flip_h,
                        "photo.flipVertical" => settings.crop.flip_v,
                        _ => false,
                    };
                    button(
                        ("image-crop-transform", row * 2 + i),
                        label,
                        p,
                        if active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.command(command, json!({}), cx)),
                    )
                }),
            ));
        }
        body = body.child(options);
        if let Some(spec) = develop::controls::find("crop.angle").copied() {
            body = body.child(self.slider(spec, settings.crop.geometry.angle, p, cx));
        }
        let straighten = self.tool == Some("straighten");
        body = body.child(
            components::column()
                .px(scaled(18.))
                .gap(scaled(6.))
                .child(
                    components::row()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(
                            button(
                                "image-straighten-tool",
                                "Straighten Tool",
                                p,
                                if straighten {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .tooltip(move |_, cx| {
                                components::tooltip(
                                    "Drag along the horizon; double-click for Auto",
                                    p,
                                    cx,
                                )
                            })
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.tool = if straighten { None } else { Some("straighten") };
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            button("image-straighten-auto", "Auto", p, ButtonVariant::Ghost)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.background_command("crop.autoStraighten", json!({}), cx)
                                })),
                        ),
                )
                .child("Overlay"),
        );
        let overlays = [
            (CropOverlay::Thirds, "Thirds"),
            (CropOverlay::Grid, "Grid"),
            (CropOverlay::Golden, "Golden"),
            (CropOverlay::Diagonal, "Diagonal"),
            (CropOverlay::Triangle, "Triangle"),
            (CropOverlay::Spiral, "Spiral"),
            (CropOverlay::None, "None"),
        ];
        for (row, items) in overlays.chunks(4).enumerate() {
            body = body.child(components::row().px(scaled(18.)).gap(scaled(2.)).children(
                items.iter().enumerate().map(|(i, (overlay, label))| {
                    let overlay = *overlay;
                    button(
                        ("image-crop-overlay", row * 4 + i),
                        *label,
                        p,
                        if self.crop.overlay == overlay {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .flex_1()
                    .min_w_0()
                    .px(scaled(3.))
                    .text_size(scaled(11.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.crop.overlay = overlay;
                        cx.notify();
                    }))
                }),
            ));
        }
        if matches!(
            self.crop.overlay,
            CropOverlay::Triangle | CropOverlay::Spiral
        ) {
            body = body.child(
                button(
                    "image-crop-overlay-orientation",
                    "Flip Overlay (⇧O)",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.crop.orient = (this.crop.orient + 1) % 4;
                    cx.notify();
                })),
            );
        }
        body = body
            .child(div().h(px(1.)).mx(scaled(18.)).bg(p.line))
            .child(
                div()
                    .h(scaled(46.))
                    .px(scaled(24.))
                    .flex()
                    .items_center()
                    .text_size(scaled(15.))
                    .child("Geometry"),
            );
        let mut geometry = components::column()
            .px(scaled(18.))
            .gap(scaled(6.))
            .child("Upright");
        let modes = [
            ("Off", Upright::Off, "off"),
            ("Auto", Upright::Auto, "auto"),
            ("Guided", Upright::Guided, "guided"),
            ("Level", Upright::Level, "level"),
            ("Vertical", Upright::Vertical, "vertical"),
            ("Full", Upright::Full, "full"),
        ];
        for (row, items) in modes.chunks(3).enumerate() {
            geometry = geometry.child(components::row().gap(scaled(2.)).children(
                items.iter().enumerate().map(|(i, (label, mode, key))| {
                    let key = *key;
                    let guided = *mode == Upright::Guided;
                    button(
                        ("image-upright", row * 3 + i),
                        *label,
                        p,
                        if settings.geometry.upright == *mode {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .flex_1()
                    .min_w_0()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tool = if guided { Some("guidedUpright") } else { None };
                        this.background_command("geometry.upright", json!({"mode":key}), cx);
                    }))
                }),
            ));
        }
        if settings.geometry.upright == Upright::Guided {
            let drawing = self.tool == Some("guidedUpright");
            geometry = geometry
                .child(
                    components::row()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(
                            button(
                                "image-upright-draw",
                                "Draw Guides",
                                p,
                                if drawing {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.tool = if drawing { None } else { Some("guidedUpright") };
                                    cx.notify();
                                },
                            )),
                        )
                        .when(!settings.geometry.guides.is_empty(), |row| {
                            row.child(
                                button(
                                    "image-upright-clear",
                                    "Clear Guides",
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.command("geometry.guides", json!({"guides":[]}), cx)
                                    },
                                )),
                            )
                        }),
                )
                .child(components::caption(
                    format!(
                        "{} of 4 guides — drag along lines that should be vertical or horizontal.",
                        settings.geometry.guides.len()
                    ),
                    p,
                ));
        } else if settings.geometry.upright != Upright::Off {
            let mode = serde_json::to_value(settings.geometry.upright).unwrap_or_default();
            geometry = geometry.child(
                button("image-upright-update", "Update", p, ButtonVariant::Ghost).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.background_command("geometry.upright", json!({"mode":mode}), cx)
                    }),
                ),
            );
        }
        let constrain = settings.geometry.constrain_crop;
        geometry=geometry.child(button("image-constrain-crop",format!("{} Constrain Crop",if constrain {"☑"}else{"☐"}),p,ButtonVariant::Ghost).justify_start().on_click(cx.listener(move|this,_,_,cx|this.command("develop.merge",json!({"settings":{"geometry":{"constrain_crop":!constrain}},"label":"Constrain Crop"}),cx))));
        body = body.child(geometry);
        for spec in
            develop::controls::in_section(Section::Geometry).filter(|spec| spec.id != "crop.angle")
        {
            let value = develop::controls::get(settings, spec.id).unwrap_or(spec.default);
            body = body.child(self.slider(*spec, value, p, cx));
        }
        body
    }
}
