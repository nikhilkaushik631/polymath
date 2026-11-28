// Original Home Drawing group menus, ui-egui/ribbon.rs.
impl EditorView {
    fn slides_drawing_controls(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        self.slides_drawing_controls_named("Quick Styles", p, cx)
    }
    fn slides_drawing_controls_named(
        &self,
        label: &'static str,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let enabled = self.slide_home_enabled("shape.fill");
        let mut tools = ui::column().gap_0();
        for (id, label, icon, command, params, none) in [
            (
                "drawing-fill",
                "Shape Fill",
                "shape-fill",
                "shape.fill",
                json!({"color":"accent1"}),
                Some("No Fill"),
            ),
            (
                "drawing-line",
                "Shape Outline",
                "shape-outline",
                "shape.line",
                json!({"color":"tx1","width":1}),
                Some("No Outline"),
            ),
        ] {
            let action = self.slides_format_action(command, json!({"color":"accent1"}), "/color");
            tools = tools.child(
                ui::row()
                    .gap_0()
                    .opacity(if enabled { 1. } else { 0.4 })
                    .child(
                        button(id, "", p, ButtonVariant::Ghost)
                            .h(scaled(21.))
                            .py_0()
                            .px(scaled(3.))
                            .gap(scaled(4.))
                            .justify_start()
                            .child(slides_icon(icon, p.ink, 15.))
                            .child(div().text_size(scaled(11.)).child(label))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if enabled {
                                    this.command(command, params.clone(), cx);
                                }
                            })),
                    )
                    .child(
                        button(
                            SharedString::from(format!("{id}-popup")),
                            "▾",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .w(scaled(18.))
                        .h(scaled(21.))
                        .p_0()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if enabled {
                                this.open_slides_color(action.clone(), none, cx);
                            }
                        })),
                    ),
            );
        }
        tools = tools.child(
            button("drawing-effects", "", p, ButtonVariant::Ghost)
                .h(scaled(21.))
                .py_0()
                .px(scaled(3.))
                .gap(scaled(4.))
                .justify_start()
                .opacity(if enabled { 1. } else { 0.4 })
                .child(slides_icon("shape-effects", p.ink, 15.))
                .child(div().text_size(scaled(11.)).child("Shape Effects ▾"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if enabled {
                        this.slides_effect_menu("Shape Effects", cx);
                    }
                })),
        );
        ui::row()
            .gap(scaled(3.))
            .child(
                self.show_start_button("drawing-quick-style", label, "quick-styles", p)
                    .opacity(if enabled { 1. } else { 0.4 })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if enabled {
                            this.slides_ui.format.quick_styles = true;
                            cx.notify();
                        }
                    })),
            )
            .child(tools)
    }
    fn slides_effect_menu(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        let choices = match kind {
            "Shadow" => [
                ("No Shadow", "none"),
                ("Outer", "outer"),
                ("Bottom", "bottom"),
                ("Centered", "center"),
                ("Inner", "inner"),
                ("Perspective", "perspective"),
            ]
            .into_iter()
            .map(|(l, v)| (l.into(), "shape.effects", json!({"shadow":v})))
            .collect(),
            "Reflection" => [
                ("No Reflection", "none"),
                ("Tight", "tight"),
                ("Half", "half"),
                ("Full", "full"),
            ]
            .into_iter()
            .map(|(l, v)| (l.into(), "shape.effects", json!({"reflection":v})))
            .collect(),
            "Glow" => std::iter::once(("No Glow".into(), "shape.effects", json!({"glow":null})))
                .chain(
                    [5., 8., 11., 18.]
                        .into_iter()
                        .map(|v| (format!("{v} pt glow"), "shape.effects", json!({"glow":v}))),
                )
                .collect(),
            "Soft Edges" => [0., 1., 2.5, 5., 10., 25.]
                .into_iter()
                .map(|v| {
                    (
                        if v == 0. {
                            "No Soft Edges".into()
                        } else {
                            format!("{v} pt")
                        },
                        "shape.effects",
                        json!({"softEdges":v}),
                    )
                })
                .collect(),
            "Bevel" => [
                "none",
                "circle",
                "relaxedInset",
                "cross",
                "coolSlant",
                "angle",
                "softRound",
                "convex",
                "slope",
                "divot",
                "riblet",
                "hardEdge",
                "artDeco",
            ]
            .into_iter()
            .map(|v| (v.into(), "shape.effects", json!({"bevel":v})))
            .collect(),
            "Weight" => [0.25, 0.5, 0.75, 1., 1.5, 2.25, 3., 4.5, 6.]
                .into_iter()
                .map(|v| (format!("{v} pt"), "shape.line", json!({"width":v})))
                .collect(),
            "Dashes" => [
                ("Solid", "solid"),
                ("Round Dot", "sysDot"),
                ("Square Dot", "sysDash"),
                ("Dash", "dash"),
                ("Dash Dot", "dashDot"),
                ("Long Dash", "lgDash"),
                ("Long Dash Dot", "lgDashDot"),
            ]
            .into_iter()
            .map(|(l, v)| (l.into(), "shape.line", json!({"dash":v})))
            .collect(),
            "Arrows" => [
                ("None", "none", "none"),
                ("Arrow at end", "none", "triangle"),
                ("Arrow at start", "triangle", "none"),
                ("Arrows at both ends", "triangle", "triangle"),
                ("Stealth end", "none", "stealth"),
                ("Oval ends", "oval", "oval"),
            ]
            .into_iter()
            .map(|(l, h, t)| (l.into(), "shape.line", json!({"head":h,"tail":t})))
            .collect(),
            _ => vec![
                ("Shadow".into(), "app.effectShadow", json!({})),
                ("Reflection".into(), "app.effectReflection", json!({})),
                ("Glow".into(), "app.effectGlow", json!({})),
                ("Soft Edges".into(), "app.effectSoft", json!({})),
                ("Bevel".into(), "app.effectBevel", json!({})),
                ("Format Shape…".into(), "app.formatShape", json!({"tab":1})),
            ],
        };
        self.slides_ui.menu = Some(SlideMenu {
            title: kind,
            choices,
        });
        cx.notify();
    }
    fn slides_quick_styles(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.slides_ui.format.quick_styles {
            return None;
        }
        let scheme = self.slides_format_scheme();
        let slots = [
            SchemeSlot::Dk1,
            SchemeSlot::Accent1,
            SchemeSlot::Accent2,
            SchemeSlot::Accent3,
            SchemeSlot::Accent4,
            SchemeSlot::Accent5,
            SchemeSlot::Accent6,
        ];
        let mut grid = ui::column().gap(scaled(4.));
        for row in 0..6 {
            let mut line = ui::row().gap(scaled(4.));
            for (index, slot) in slots.into_iter().enumerate() {
                let c = scheme.get(slot);
                let mix = |fraction: f64, target: u8| {
                    deckcraft_color::Rgba::rgb(
                        (c.r as f64 * (1. - fraction) + target as f64 * fraction).round() as u8,
                        (c.g as f64 * (1. - fraction) + target as f64 * fraction).round() as u8,
                        (c.b as f64 * (1. - fraction) + target as f64 * fraction).round() as u8,
                    )
                };
                let (fill_color, stroke, ink) = match row {
                    0 => (
                        deckcraft_color::Rgba::WHITE,
                        c,
                        deckcraft_color::Rgba::BLACK,
                    ),
                    2 => (mix(0.6, 255), deckcraft_color::Rgba::TRANSPARENT, c),
                    5 => (
                        mix(0.25, 0),
                        deckcraft_color::Rgba::WHITE,
                        deckcraft_color::Rgba::WHITE,
                    ),
                    _ => (c, mix(0.3, 0), deckcraft_color::Rgba::WHITE),
                };
                line = line.child(
                    button(
                        ("slide-quick-style", row * 7 + index),
                        "Abc",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .w(scaled(40.))
                    .h(scaled(26.))
                    .p_0()
                    .text_size(scaled(11.))
                    .rounded(scaled(3.))
                    .border_1()
                    .border_color(color(stroke))
                    .bg(color(fill_color))
                    .text_color(color(ink))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slides_ui.format.quick_styles = false;
                        this.command("shape.quickStyle", json!({"index":row*7+index}), cx);
                    })),
                );
            }
            grid = grid.child(line);
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.slides_ui.format.quick_styles = false;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(
                    grid.id("slide-quick-styles")
                        .absolute()
                        .top(scaled(150.))
                        .right(px(16.))
                        .w(scaled(328.))
                        .max_h(px((f32::from(window.viewport_size().height)
                            - f32::from(scaled(150.))
                            - 16.)
                            .max(96.)))
                        .overflow_y_scroll()
                        .p(scaled(12.))
                        .border_1()
                        .border_color(p.line)
                        .bg(p.surface)
                        .shadow_md()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
}
