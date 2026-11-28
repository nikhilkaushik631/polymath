// Original gradient presets, directions and stop controls from ui-egui/fillui.rs.
fn slide_gradient_strip(g: &Gradient, scheme: &deckcraft_color::ColorScheme) -> AnyElement {
    let mut stops = g
        .stops
        .iter()
        .map(|s| (s.pos, s.color.resolve(scheme, None)))
        .collect::<Vec<_>>();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            for index in 0..80 {
                let pos = (index as f64 + 0.5) / 80.;
                let Some(first) = stops.first() else {
                    continue;
                };
                let left = stops.iter().rev().find(|s| s.0 <= pos).unwrap_or(first);
                let right = stops
                    .iter()
                    .find(|s| s.0 >= pos)
                    .unwrap_or_else(|| stops.last().unwrap_or(first));
                let t = if right.0 - left.0 > 0.00001 {
                    ((pos - left.0) / (right.0 - left.0)).clamp(0., 1.)
                } else {
                    0.
                };
                let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
                let rgba = deckcraft_color::Rgba::rgba(
                    mix(left.1.r, right.1.r),
                    mix(left.1.g, right.1.g),
                    mix(left.1.b, right.1.b),
                    mix(left.1.a, right.1.a),
                );
                let x = bounds.left() + bounds.size.width * (index as f32 / 80.);
                window.paint_quad(fill(
                    Bounds::new(
                        point(x, bounds.top()),
                        size(bounds.size.width / 80. + px(1.), bounds.size.height),
                    ),
                    color(rgba),
                ));
            }
        },
    )
    .size_full()
    .into_any_element()
}
impl EditorView {
    fn slides_gradient_editor(
        &mut self,
        command: &'static str,
        g: &Gradient,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let scheme = self.slides_format_scheme();
        let params = json!({"gradient":slides_fill::gradient_json(g)});
        let base = g
            .stops
            .first()
            .map(|s| s.color.clone())
            .unwrap_or(ColorRef::scheme(SchemeSlot::Accent1));
        let mut presets = ui::row().flex_wrap().gap(scaled(3.));
        for (index, variant) in slides_fill::preset_gradients(base).into_iter().enumerate() {
            let next = json!({"gradient":slides_fill::gradient_json(&variant)});
            presets = presets.child(
                button(("gradient-preset", index), "", p, ButtonVariant::Ghost)
                    .w(scaled(34.))
                    .h(scaled(22.))
                    .p(scaled(2.))
                    .border_1()
                    .border_color(p.line)
                    .child(slide_gradient_strip(&variant, &scheme))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.command(command, next.clone(), cx)),
                    ),
            );
        }
        let mut content = ui::column()
            .gap(scaled(5.))
            .child(ui::caption("Preset gradients", p))
            .child(presets);
        let kind = match &g.shape {
            GradientShape::Linear { .. } => "Linear",
            GradientShape::Path { path, .. } if path == "rect" => "Rectangular",
            GradientShape::Path { path, .. } if path == "shape" => "Path",
            _ => "Radial",
        };
        let choices: Vec<(String, &'static str, Value)> = [
            ("Linear", "linear"),
            ("Radial", "radial"),
            ("Rectangular", "rectangular"),
            ("Path", "path"),
        ]
        .into_iter()
        .map(|(label, k)| {
            let mut next = params.clone();
            next["gradient"]["kind"] = json!(k);
            if k == "linear" {
                next["gradient"]["angle"] = json!(90.);
            } else if next["gradient"].get("focus").is_none() {
                next["gradient"]["focus"] = json!([0.5, 0.5, 0.5, 0.5]);
            }
            (label.into(), command, next)
        })
        .collect();
        content = content.child(
            ui::row()
                .justify_between()
                .child(ui::caption("Type", p))
                .child(
                    button(
                        "gradient-type",
                        format!("{kind} ▾"),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .h(scaled(24.))
                    .py_0()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slides_ui.menu = Some(SlideMenu {
                            title: "Type",
                            choices: choices.clone(),
                        });
                        cx.notify();
                    })),
                ),
        );
        let mut directions = ui::row()
            .flex_wrap()
            .gap(scaled(1.))
            .child(ui::caption("Direction", p));
        match &g.shape {
            GradientShape::Linear { angle, .. } => {
                for (index, (label, a)) in [
                    ("→", 0.),
                    ("↘", 45.),
                    ("↓", 90.),
                    ("↙", 135.),
                    ("←", 180.),
                    ("↖", 225.),
                    ("↑", 270.),
                    ("↗", 315.),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut next = params.clone();
                    next["gradient"]["angle"] = json!(a);
                    directions = directions.child(self.slides_format_choice(
                        ("gradient-dir", index),
                        label,
                        (angle - a).abs() < 0.5,
                        command,
                        next,
                        p,
                        cx,
                    ));
                }
                content = content.child(directions).child(self.slides_format_number(
                    "gradient-angle",
                    "Angle (°)",
                    *angle,
                    15.,
                    0.,
                    360.,
                    1.,
                    self.slides_format_action(command, params.clone(), "/gradient/angle"),
                    p,
                    window,
                    cx,
                ));
            }
            GradientShape::Path { focus, .. } => {
                for (index, (label, f)) in [
                    ("center", [0.5; 4]),
                    ("top left", [0., 0., 1., 1.]),
                    ("top right", [1., 0., 0., 1.]),
                    ("bottom left", [0., 1., 1., 0.]),
                    ("bottom right", [1., 1., 0., 0.]),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut next = params.clone();
                    next["gradient"]["focus"] = json!(f);
                    directions = directions.child(self.slides_format_choice(
                        ("gradient-dir", index),
                        label,
                        *focus == f,
                        command,
                        next,
                        p,
                        cx,
                    ));
                }
                content = content.child(directions);
            }
        }
        let selected = self
            .slides_ui
            .format
            .stop
            .min(g.stops.len().saturating_sub(1));
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let bar_bounds = bounds.clone();
        let click_bounds = bounds.clone();
        let gradient = g.clone();
        content = content.child(ui::caption("Gradient stops", p)).child(
            div()
                .id("gradient-stop-bar")
                .w_full()
                .h(scaled(18.))
                .relative()
                .border_1()
                .border_color(p.line)
                .child(
                    canvas(
                        move |b, _, _| {
                            bar_bounds.set(b);
                        },
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(slide_gradient_strip(g, &scheme))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        if gradient.stops.len() >= 10 {
                            return;
                        }
                        let b = click_bounds.get();
                        let pos = ((f32::from(e.position.x - b.left())
                            / f32::from(b.size.width).max(1.))
                        .clamp(0., 1.) as f64
                            * 1000.)
                            .round()
                            / 1000.;
                        let near = gradient
                            .stops
                            .iter()
                            .min_by(|a, b| (a.pos - pos).abs().total_cmp(&(b.pos - pos).abs()))
                            .map(|s| s.color.clone())
                            .unwrap_or(ColorRef::scheme(SchemeSlot::Accent1));
                        let mut next = gradient.clone();
                        next.stops.push(GradientStop { pos, color: near });
                        next.stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
                        this.slides_ui.format.stop =
                            next.stops.iter().position(|s| s.pos == pos).unwrap_or(0);
                        this.command(
                            command,
                            json!({"gradient":slides_fill::gradient_json(&next)}),
                            cx,
                        );
                        cx.stop_propagation();
                    }),
                ),
        );
        let mut markers = div().relative().w_full().h(scaled(14.));
        for (index, stop) in g.stops.iter().enumerate() {
            let action = self.slides_format_action(
                command,
                params.clone(),
                &format!("/gradient/stops/{index}/0"),
            );
            let bounds = bounds.clone();
            let position = self
                .slides_ui
                .format
                .drag
                .as_ref()
                .filter(|d| d.id == "gradient-stop" && selected == index)
                .map(|d| d.value)
                .unwrap_or(stop.pos);
            let original = stop.pos;
            markers = markers.child(
                div()
                    .id(("gradient-stop", index))
                    .absolute()
                    .left(relative(position as f32))
                    .ml(-scaled(5.))
                    .w(scaled(10.))
                    .h(scaled(12.))
                    .border_1()
                    .border_color(if index == selected { p.accent } else { p.line })
                    .bg(color(stop.color.resolve(&scheme, None)))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.slides_ui.format.stop = index;
                            this.slides_ui.format.drag = Some(SlideFormatDrag {
                                id: "gradient-stop",
                                action: action.clone(),
                                bounds: bounds.get(),
                                min: 0.,
                                max: 1.,
                                value: original,
                            });
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    ),
            );
        }
        content = content.child(markers);
        if let Some(stop) = g.stops.get(selected) {
            let mut color_action = self.slides_format_action(
                command,
                params.clone(),
                &format!("/gradient/stops/{selected}/1"),
            );
            color_action.color_alpha = Some(slides_fill::alpha_of(&stop.color));
            content = content.child(self.slides_color_button(
                "gradient-stop-color",
                "Color",
                color_action,
                None,
                p,
                cx,
            ));
            let mut next = g.clone();
            if next.stops.len() > 2 {
                next.stops.remove(selected);
            }
            content = content.child(
                button(
                    "gradient-stop-remove",
                    "Remove stop",
                    p,
                    ButtonVariant::Ghost,
                )
                .h(scaled(25.))
                .py_0()
                .opacity(if g.stops.len() > 2 { 1. } else { 0.4 })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if next.stops.len() >= 2
                        && next.stops.len() < g_stop_count(&this.slides_current_fill(command))
                    {
                        this.slides_ui.format.stop = selected.saturating_sub(1);
                        this.command(
                            command,
                            json!({"gradient":slides_fill::gradient_json(&next)}),
                            cx,
                        );
                    }
                })),
            );
            content = content.child(self.slides_format_number(
                "gradient-position",
                "Position (%)",
                stop.pos * 100.,
                5.,
                0.,
                100.,
                0.01,
                self.slides_format_action(
                    command,
                    params.clone(),
                    &format!("/gradient/stops/{selected}/0"),
                ),
                p,
                window,
                cx,
            ));
            let mut transparent = params.clone();
            transparent["gradient"]["stops"][selected][1] =
                slides_fill::cref_param(&slides_fill::with_alpha(stop.color.clone(), 0.));
            let mut action = self.slides_format_action(
                command,
                transparent,
                &format!("/gradient/stops/{selected}/1/alpha"),
            );
            action.scale = -1000.;
            action.offset = 100000.;
            content = content.child(self.slides_format_slider(
                "gradient-transparency",
                "Transparency (%)",
                (1. - slides_fill::alpha_of(&stop.color)) * 100.,
                0.,
                100.,
                action,
                p,
                cx,
            ));
        }
        if command == "shape.fill" {
            let mut next = params;
            next["gradient"]["rotateWithShape"] = json!(!g.rotate_with_shape);
            content = content.child(self.slides_format_choice(
                "gradient-rotate",
                format!(
                    "{} Rotate with shape",
                    if g.rotate_with_shape { "✓" } else { "□" }
                ),
                g.rotate_with_shape,
                command,
                next,
                p,
                cx,
            ));
        }
        content
    }
}
fn g_stop_count(fill: &Option<Fill>) -> usize {
    if let Some(Fill::Gradient(g)) = fill {
        g.stops.len()
    } else {
        0
    }
}
