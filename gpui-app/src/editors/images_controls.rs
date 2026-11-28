//! Lightcraft control specifications and original inspector commands.
use super::*;
use lightcraft_engine::develop::{self, ControlSpec, Section, Track};

impl ImagesView {
    fn begin_numeric(
        &mut self,
        spec: ControlSpec,
        value: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = cx.new(|cx| TextInput::new(&spec.format(value), self.dark, cx));
        cx.subscribe_in(
            &input,
            window,
            move |this, input, _: &crate::editors::input::Submitted, window, cx| {
                let text = input.read(cx).text().trim().to_owned();
                match text.parse::<f64>() {
                    Ok(value) if value.is_finite() => {
                        this.set_control(spec, value, cx);
                        this.numeric_edit = None;
                        window.focus(&this.focus);
                    }
                    _ => this.status = format!("Enter a number for {}.", spec.label),
                }
                cx.notify();
            },
        )
        .detach();
        window.focus(&input.focus_handle(cx));
        self.numeric_edit = Some((spec, input));
        cx.notify();
    }
    fn set_control(&mut self, spec: ControlSpec, value: f64, cx: &mut Context<Self>) {
        let value = spec.clamp(value);
        if self.preset_control(spec.id, value, cx)
            || self.masking_control(spec.id, value, cx)
            || self.retouch_control(spec.id, value, cx)
        {
            return;
        }
        if spec.id == "crop.angle" {
            self.command("crop.set", json!({"angle":value}), cx);
        } else if let Some(field) = spec.id.strip_prefix("mask.") {
            let mut values = serde_json::Map::new();
            values.insert(field.into(), json!(value));
            self.command("mask.adjust", json!({"values":values}), cx);
        } else {
            let (control, value) = match spec.id {
                "wb.tempRel" => ("wb.temp", 1e6 / (1e6 / 6500.0 - value * 0.8)),
                "wb.tintRel" => ("wb.tint", value),
                _ => (spec.id, value),
            };
            self.command("develop.set", json!({"control":control,"value":value}), cx);
        }
    }
    pub(super) fn move_slider(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some(spec) = self.dragging else { return };
        let Some(bounds) = self
            .slider_bounds
            .get(spec.id)
            .and_then(|bounds| bounds.get())
            .filter(|b| b.size.width > px(0.0))
        else {
            return;
        };
        let ratio = f64::from(((x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0));
        let value = (spec.value_at(ratio) / spec.step).round() * spec.step;
        self.set_control(spec, value, cx);
    }
    pub(super) fn end_slider(&mut self, cx: &mut Context<Self>) {
        if let Some(spec) = self.dragging.take() {
            if spec.id == "presetAmount" {
                cx.notify();
                return;
            }
            self.status = self
                .editor
                .command("develop.endInteraction", json!({}))
                .err()
                .unwrap_or_default();
            cx.notify();
        }
    }
    pub(super) fn slider(
        &mut self,
        spec: ControlSpec,
        value: f64,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let bounds = self.slider_bounds.entry(spec.id).or_default().clone();
        let ratio = spec.position(value) as f32;
        let track = spec.track;
        let entry = if let Some((editing, input)) = &self.numeric_edit
            && editing.id == spec.id
        {
            div()
                .w(scaled(70.0))
                .child(input.clone())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.numeric_edit = None;
                        window.focus(&this.focus);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .into_any_element()
        } else {
            button(
                (ElementId::from("image-control-value"), spec.id),
                spec.format(value),
                p,
                ButtonVariant::Ghost,
            )
            .h(scaled(22.0))
            .px(scaled(4.0))
            .text_size(scaled(11.0))
            .on_click(
                cx.listener(move |this, _, window, cx| this.begin_numeric(spec, value, window, cx)),
            )
            .into_any_element()
        };
        components::column()
            .gap(scaled(2.0))
            .px(scaled(18.0))
            .py(scaled(4.0))
            .child(
                components::row()
                    .justify_between()
                    .child(
                        div()
                            .id((ElementId::from("image-control-label"), spec.id))
                            .text_size(scaled(12.0))
                            .child(spec.label)
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                if event.click_count() == 2 {
                                    this.set_control(spec, spec.default, cx);
                                }
                            })),
                    )
                    .child(entry),
            )
            .child(
                div()
                    .id((ElementId::from("image-control"), spec.id))
                    .tab_index(0)
                    .w_full()
                    .h(scaled(22.0))
                    .cursor_pointer()
                    .focus(move |style| style.border_1().border_color(p.accent))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            if this.importing || this.processing {
                                return;
                            }
                            this.end_slider(cx);
                            if spec.id != "presetAmount" {
                                this.status = this
                                    .editor
                                    .command(
                                        "develop.beginInteraction",
                                        json!({"label":spec.label}),
                                    )
                                    .err()
                                    .unwrap_or_default();
                            }
                            this.dragging = Some(spec);
                            this.move_slider(event.position.x, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                        let delta = match event.keystroke.key.as_str() {
                            "left" | "down" => -spec.step,
                            "right" | "up" => spec.step,
                            _ => return,
                        };
                        this.set_control(spec, value + delta, cx);
                        cx.stop_propagation();
                    }))
                    .child(
                        canvas(
                            move |value, _, _| bounds.set(Some(value)),
                            move |bounds, (), window, _| {
                                let bar = Bounds::new(
                                    point(bounds.origin.x, bounds.center().y - scaled(1.5)),
                                    size(bounds.size.width, scaled(3.0)),
                                );
                                window.paint_quad(fill(bar, p.line));
                                let endpoints = match track {
                                    Track::Temp => Some((0x4a8fdf, 0xf1c94b)),
                                    Track::Tint => Some((0x4fb277, 0xc569ca)),
                                    _ => None,
                                };
                                if let Some((from, to)) = endpoints {
                                    for step in 0..32 {
                                        let t = step as f32 / 31.0;
                                        let blend = |shift| {
                                            ((((from >> shift) & 255) as f32 * (1.0 - t)
                                                + ((to >> shift) & 255) as f32 * t)
                                                as u32)
                                                << shift
                                        };
                                        window.paint_quad(fill(
                                            Bounds::new(
                                                point(
                                                    bar.origin.x
                                                        + bar.size.width * (step as f32 / 32.0),
                                                    bar.origin.y,
                                                ),
                                                size(
                                                    bar.size.width / 32.0 + px(1.0),
                                                    bar.size.height,
                                                ),
                                            ),
                                            rgb(blend(16) | blend(8) | blend(0)),
                                        ));
                                    }
                                }
                                let mut thumb = fill(
                                    Bounds::new(
                                        point(
                                            bounds.origin.x + bounds.size.width * ratio
                                                - scaled(4.0),
                                            bounds.center().y - scaled(4.0),
                                        ),
                                        size(scaled(8.0), scaled(8.0)),
                                    ),
                                    p.ink,
                                );
                                thumb.corner_radii = scaled(4.0).into();
                                window.paint_quad(thumb);
                            },
                        )
                        .size_full(),
                    ),
            )
    }
    pub(super) fn inspector(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(id) = self.editor.session.active() else {
            return components::empty_state("No photo selected", "Select a photo to edit", p)
                .into_any_element();
        };
        let settings = self.editor.session.develop_of(id).unwrap_or_default();
        let mut body = components::column().gap(scaled(0.0)).w_full();
        match self.right.unwrap_or(ImagePanel::Edit) {
            ImagePanel::Remove => body = self.remove_inspector(p, cx),
            ImagePanel::RedEye => body = self.eye_inspector(p, cx),
            ImagePanel::History => body = self.history_inspector(p, cx),
            ImagePanel::Edit => {
                if let Some(histogram) = self.histogram.clone() {
                    body = body.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let maximum = histogram
                                    .iter()
                                    .flat_map(|channel| channel.iter())
                                    .copied()
                                    .max()
                                    .unwrap_or(1)
                                    .max(1) as f32;
                                for (channel, color) in histogram.iter().zip([
                                    rgba(0xd4666680),
                                    rgba(0x78ba7280),
                                    rgba(0x659bd380),
                                ]) {
                                    for (index, count) in channel.iter().enumerate() {
                                        let height =
                                            bounds.size.height * (*count as f32 / maximum).sqrt();
                                        window.paint_quad(fill(
                                            Bounds::new(
                                                point(
                                                    bounds.origin.x
                                                        + bounds.size.width
                                                            * (index as f32 / 128.0),
                                                    bounds.bottom() - height,
                                                ),
                                                size(bounds.size.width / 128.0 + px(1.0), height),
                                            ),
                                            color,
                                        ));
                                    }
                                }
                            },
                        )
                        .w_full()
                        .h(scaled(90.0)),
                    );
                }
                body = body.child(
                    components::row()
                        .flex_wrap()
                        .px(scaled(12.0))
                        .py(scaled(8.0))
                        .child(
                            button("image-auto", "Auto", p, ButtonVariant::Secondary).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.command("develop.auto", json!({}), cx)
                                }),
                            ),
                        )
                        .child(button("image-bw", "B&W", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.command("develop.treatment", json!({}), cx)
                            }),
                        ))
                        .child(
                            button("image-reset", "Reset", p, ButtonVariant::Ghost).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.command("develop.reset", json!({}), cx)
                                }),
                            ),
                        ),
                );
                let current_profile = lightcraft_engine::presets::PROFILES
                    .iter()
                    .find(|profile| profile.id == settings.profile.id)
                    .map(|profile| profile.name.to_owned())
                    .or_else(|| {
                        self.editor
                            .session
                            .lut_profiles
                            .iter()
                            .find(|profile| profile.id == settings.profile.id)
                            .map(|profile| profile.name.clone())
                    })
                    .unwrap_or_else(|| "Custom".into());
                body = body.child(
                    components::row().px(scaled(18.0)).child("Profile").child(
                        button(
                            "image-profile-chooser",
                            format!("{current_profile} ▾"),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.profiles_open = !this.profiles_open;
                            cx.notify();
                        })),
                    ),
                );
                if self.profiles_open {
                    body = body.child(
                        components::column()
                            .id("image-profile-list")
                            .max_h(scaled(220.0))
                            .overflow_y_scroll()
                            .px(scaled(18.0))
                            .gap(scaled(2.0))
                            .children(lightcraft_engine::presets::PROFILES.iter().enumerate().map(
                                |(index, profile)| {
                                    let id = profile.id;
                                    button(
                                        ("image-profile", index),
                                        profile.name,
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .h(scaled(25.0))
                                    .justify_start()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.profiles_open = false;
                                            this.command("develop.profile", json!({"id":id}), cx);
                                        },
                                    ))
                                },
                            ))
                            .children(self.editor.session.lut_profiles.iter().enumerate().map(
                                |(index, profile)| {
                                    let id = profile.id.clone();
                                    button(
                                        ("image-imported-profile", index),
                                        profile.name.clone(),
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .h(scaled(25.))
                                    .justify_start()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.profiles_open = false;
                                            this.command("develop.profile", json!({"id":id}), cx);
                                        },
                                    ))
                                },
                            )),
                    );
                }
                for section in [
                    Section::Light,
                    Section::Curve,
                    Section::Color,
                    Section::Mixer,
                    Section::BwMix,
                    Section::Grading,
                    Section::Effects,
                    Section::Vignette,
                    Section::Grain,
                    Section::Detail,
                    Section::Optics,
                    Section::Geometry,
                    Section::Calibration,
                ] {
                    let label = section.label();
                    let open = self.expanded.contains(label);
                    body = body.child(
                        button(
                            (ElementId::from("image-section"), label),
                            format!("{} {label}", if open { "▾" } else { "▸" }),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .w_full()
                        .justify_start()
                        .rounded(scaled(0.0))
                        .border_t_1()
                        .border_color(p.line)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.expanded.remove(label) {
                                this.expanded.insert(label);
                            }
                            cx.notify();
                        })),
                    );
                    if open {
                        if section == Section::Color {
                            body = body.child(
                                components::row()
                                    .px(scaled(18.0))
                                    .flex_wrap()
                                    .child("White Balance")
                                    .children(
                                        develop::WbMode::ALL
                                            .into_iter()
                                            .filter(|mode| *mode != develop::WbMode::Custom)
                                            .enumerate()
                                            .map(|(index, mode)| {
                                                button(
                                                    ("image-wb", index),
                                                    mode.label(),
                                                    p,
                                                    ButtonVariant::Ghost,
                                                )
                                                .h(scaled(25.0))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.command(
                                                        "develop.wb",
                                                        json!({"mode":mode}),
                                                        cx,
                                                    )
                                                }))
                                            }),
                                    ),
                            );
                        }
                        if section == Section::Curve {
                            body = body.child(self.curve_editor(&settings, p, cx));
                        }
                        for original in develop::controls::in_section(section) {
                            if section == Section::Curve
                                && self.curve.channel != "parametric"
                                && original.id != "curve.refineSaturation"
                            {
                                continue;
                            }
                            let mut spec = *original;
                            let mut value =
                                develop::controls::get(&settings, spec.id).unwrap_or(spec.default);
                            let relative =
                                self.editor.session.catalog.photo(id).is_some_and(|photo| {
                                    !photo.develops_raw() || photo.relative_wb()
                                });
                            if relative && spec.id == "wb.temp" {
                                spec.id = "wb.tempRel";
                                spec.min = -100.0;
                                spec.max = 100.0;
                                spec.default = 0.0;
                                spec.step = 1.0;
                                value = ((1e6 / 6500.0 - 1e6 / settings.wb.temp) / 0.8)
                                    .clamp(-100.0, 100.0);
                            }
                            if relative && spec.id == "wb.tint" {
                                spec.id = "wb.tintRel";
                                spec.min = -100.0;
                                spec.max = 100.0;
                            }
                            body = body.child(self.slider(spec, value, p, cx));
                        }
                    }
                }
            }
            ImagePanel::Crop => {
                body = body
                    .p(scaled(16.0))
                    .gap(scaled(10.0))
                    .child(components::section_header("Crop", p));
                body = body.child(
                    components::row().flex_wrap().children(
                        [
                            ("Free", "free"),
                            ("Original", "original"),
                            ("1 × 1", "1x1"),
                            ("4 × 3", "4x3"),
                            ("3 × 2", "3x2"),
                            ("16 × 9", "16x9"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (label, aspect))| {
                            button(("image-aspect", index), label, p, ButtonVariant::Secondary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.command("crop.aspect", json!({"aspect":aspect}), cx)
                                }))
                        }),
                    ),
                );
                let angle = serde_json::to_value(&settings.crop.geometry)
                    .ok()
                    .and_then(|value| value["angle"].as_f64())
                    .unwrap_or(0.0);
                body = body.child(self.slider(
                    ControlSpec {
                        id: "crop.angle",
                        label: "Straighten",
                        section: Section::Geometry,
                        min: -45.0,
                        max: 45.0,
                        default: 0.0,
                        step: 0.1,
                        decimals: 1,
                        track: Track::Centered,
                    },
                    angle,
                    p,
                    cx,
                ));
                for (index, (label, command)) in [
                    ("Rotate left", "photo.rotateLeft"),
                    ("Rotate right", "photo.rotateRight"),
                    ("Flip horizontal", "photo.flipHorizontal"),
                    ("Flip vertical", "photo.flipVertical"),
                    ("Reset crop", "crop.reset"),
                ]
                .into_iter()
                .enumerate()
                {
                    body = body.child(
                        button(
                            ("image-crop-action", index),
                            label,
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.command(command, json!({}), cx)),
                        ),
                    );
                }
                body = body.child(
                    button("image-crop-draw", "Draw crop", p, ButtonVariant::Primary).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.tool = Some("crop");
                            this.library = false;
                            cx.notify();
                        }),
                    ),
                );
            }
            ImagePanel::Presets => return self.preset_panel(p, cx),
            ImagePanel::Versions => return self.versions_panel(p, cx).into_any_element(),
            ImagePanel::Keywords => {
                body = body
                    .p(scaled(16.0))
                    .gap(scaled(8.0))
                    .child(components::section_header("Keywords", p))
                    .child(components::caption("Separate keywords with commas.", p))
                    .child(self.edit_text.clone())
                    .child(
                        button(
                            "image-keyword-add",
                            "Add keywords",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let keywords: Vec<String> = this
                                .edit_text
                                .read(cx)
                                .text()
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned)
                                .collect();
                            if !keywords.is_empty() {
                                this.command("photo.setMeta", json!({"addKeywords":keywords}), cx);
                            }
                        })),
                    );
                if let Some(photo) = self.editor.session.catalog.photo(id) {
                    for (index, keyword) in photo.meta.keywords.iter().enumerate() {
                        let keyword = keyword.clone();
                        body = body.child(
                            components::row()
                                .justify_between()
                                .child(keyword.clone())
                                .child(
                                    button(
                                        ("image-keyword-remove", index),
                                        "×",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.command(
                                                "photo.setMeta",
                                                json!({"removeKeywords":[keyword]}),
                                                cx,
                                            )
                                        },
                                    )),
                                ),
                        );
                    }
                }
            }
            ImagePanel::Info => {
                body = body
                    .p(scaled(16.0))
                    .gap(scaled(10.0))
                    .child(components::section_header("Info", p));
                if let Some(photo) = self.editor.session.catalog.photo(id) {
                    body = body.child(photo.file_name.clone()).child(format!(
                        "{} × {} · {}",
                        photo.width, photo.height, photo.format
                    ));
                    let meta = serde_json::to_value(&photo.meta).unwrap_or_default();
                    if let Some(fields) = meta.as_object() {
                        for (key, value) in fields {
                            if !value.is_null() && value != &json!("") && value != &json!([]) {
                                body = body.child(
                                    components::column()
                                        .gap(scaled(2.0))
                                        .child(components::caption(key.clone(), p))
                                        .child(
                                            value
                                                .as_str()
                                                .map(str::to_owned)
                                                .unwrap_or_else(|| value.to_string()),
                                        ),
                                );
                            }
                        }
                    }
                }
            }
            ImagePanel::Masking => {
                body = self.masking_panel(&settings, p, window, cx);
            }
        }
        div()
            .id((
                "images-inspector",
                self.right.unwrap_or(ImagePanel::Edit) as usize,
            ))
            .size_full()
            .overflow_y_scroll()
            .bg(p.surface)
            .child(body)
            .into_any_element()
    }
}
