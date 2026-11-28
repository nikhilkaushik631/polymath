// Original category/shape catalog and 24-icon library from ui-egui/ribbon.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
fn slide_preset_icon(name: &'static str, ink: Hsla, filled: bool, edge: f32) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            use deckcraft_engine::geom::{PathEl, preset, preset_flatten};
            let Some(geometry) = preset::build(
                name,
                f32::from(bounds.size.width) as f64,
                f32::from(bounds.size.height) as f64,
                &[],
            ) else {
                return;
            };
            for shape in geometry.paths {
                for fill in [true, false] {
                    if (fill && (!filled || shape.fill == preset::FillMode::None))
                        || (!fill && !shape.stroke)
                    {
                        continue;
                    }
                    let mut path = if fill {
                        PathBuilder::fill()
                    } else {
                        PathBuilder::stroke(scaled(1.))
                    };
                    preset_flatten(&shape.path, &mut |element| match element {
                        PathEl::MoveTo(p) => {
                            path.move_to(bounds.origin + point(px(p.x as f32), px(p.y as f32)))
                        }
                        PathEl::LineTo(p) => {
                            path.line_to(bounds.origin + point(px(p.x as f32), px(p.y as f32)))
                        }
                        PathEl::ClosePath => path.close(),
                        _ => {}
                    });
                    if let Ok(path) = path.build() {
                        window.paint_path(path, ink);
                    }
                }
            }
        },
    )
    .size(scaled(edge))
    .into_any_element()
}
fn slide_freeform_icon(name: &'static str, ink: Hsla) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let coords: Vec<(f32, f32)> = match name {
                "curve" => (0..=24)
                    .map(|i| i as f32 / 24.)
                    .map(|u| (u, 0.5 - 0.38 * (u * std::f32::consts::TAU).sin()))
                    .collect(),
                "freeform" => vec![
                    (0., 0.85),
                    (0.15, 0.2),
                    (0.55, 0.45),
                    (0.8, 0.05),
                    (1., 0.75),
                    (0.45, 1.),
                    (0., 0.85),
                ],
                _ => (0..=40)
                    .map(|i| i as f32 / 40.)
                    .map(|u| (u, 0.5 + 0.35 * (u * 19.).sin() * (1. - u * 0.4)))
                    .collect(),
            };
            let mut path = PathBuilder::stroke(scaled(1.3));
            for (i, (x, y)) in coords.into_iter().enumerate() {
                let p = bounds.origin + point(bounds.size.width * x, bounds.size.height * y);
                if i == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .size(scaled(16.))
    .into_any_element()
}
impl EditorView {
    fn slides_gallery_button(
        &self,
        icons: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.show_start_button(
            if icons {
                "slide-icon-gallery"
            } else {
                "slide-shape-gallery"
            },
            if icons { "Icons" } else { "Shapes" },
            if icons { "icons" } else { "shapes" },
            p,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.slides_ui.gallery = Some(icons);
            this.slides_ui.gallery_change = false;
            this.slides_ui.gallery_crop = false;
            this.slides_ui.menu = None;
            cx.notify();
        }))
    }
    fn slides_gallery(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        use deckcraft_engine::geom::preset::{CATALOG, Category};
        let icons = self.slides_ui.gallery?;
        let mut contents = ui::column().gap(scaled(4.));
        if self.slides_ui.gallery_change {
            contents = contents.child(ui::section_header(
                if self.slides_ui.gallery_crop {
                    "Crop to Shape"
                } else {
                    "Change Shape"
                },
                p,
            ));
        }
        if self.slides_ui.gallery_crop {
            for (label, value) in [
                ("Crop 10% each side", 0.1),
                ("Crop 20% each side", 0.2),
                ("Reset Crop", 0.),
            ] {
                contents = contents.child(button(label, label, p, ButtonVariant::Ghost).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.command(
                            "picture.crop",
                            json!({"left":value,"top":value,"right":value,"bottom":value}),
                            cx,
                        );
                        this.slides_ui.gallery = None;
                        window.focus(&this.writer_focus);
                        cx.notify();
                    }),
                ));
            }
        }
        if icons {
            let mut row = ui::row().flex_wrap().gap(scaled(1.));
            for (preset, label) in [
                ("star5", "Star"),
                ("heart", "Heart"),
                ("lightningBolt", "Lightning"),
                ("sun", "Sun"),
                ("moon", "Moon"),
                ("cloud", "Cloud"),
                ("smileyFace", "Smile"),
                ("noSmoking", "Not allowed"),
                ("mathPlus", "Plus"),
                ("mathMultiply", "Multiply"),
                ("mathEqual", "Equals"),
                ("chevron", "Chevron"),
                ("rightArrow", "Arrow"),
                ("quadArrow", "Move"),
                ("uturnArrow", "Return"),
                ("flowChartDecision", "Decision"),
                ("flowChartMagneticDisk", "Database"),
                ("flowChartDocument", "Document"),
                ("wedgeRoundRectCallout", "Speech"),
                ("cloudCallout", "Thought"),
                ("teardrop", "Pin"),
                ("donut", "Ring"),
                ("irregularSeal1", "Burst"),
                ("ribbon2", "Banner"),
            ] {
                row=row.child(button(preset,"",p,ButtonVariant::Ghost).size(scaled(36.)).p_0()
                    .child(slide_preset_icon(preset,p.ink,true,24.))
                    .tooltip(move |_,cx|ui::tooltip(label,p,cx))
                    .on_click(cx.listener(move |this,_,window,cx| {
                        let size=match &this.engine {Engine::Slides(e)=>e.session.active().map(|s|s.doc.slide_size),_=>None};
                        if let Some(size)=size {
                            for (command,params) in [
                                ("shape.insert",json!({"preset":preset,"rect":[size.width/2.-48.,size.height/2.-48.,96,96]})),
                                ("shape.fill",json!({"color":"tx1"})),("shape.line",json!({"none":true}))
                            ] {this.command(command,params,cx);}
                        }
                        this.slides_ui.gallery=None;
                        window.focus(&this.writer_focus);
                        cx.notify();
                    })));
            }
            contents = contents.child(row);
        } else {
            for category in Category::ALL {
                contents = contents.child(ui::section_header(category.label(), p));
                let mut row = ui::row().flex_wrap().gap(scaled(1.));
                for preset in CATALOG.iter().filter(|preset| preset.category == category) {
                    let name = preset.name;
                    let label = preset.label;
                    row = row.child(
                        button(name, "", p, ButtonVariant::Ghost)
                            .size(scaled(26.))
                            .p_0()
                            .child(slide_preset_icon(name, p.ink, false, 18.))
                            .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.slides_ui.gallery_change {
                                    this.command("shape.change", json!({"preset":name}), cx);
                                } else if let Engine::Slides(e) = &mut this.engine {
                                    e.session.set_tool(ToolKind::Shape {
                                        preset: name.into(),
                                    });
                                }
                                this.slides_ui.gallery = None;
                                window.focus(&this.writer_focus);
                                cx.notify();
                            })),
                    );
                }
                if category == Category::Lines && !self.slides_ui.gallery_change {
                    for (name, label) in deckcraft_engine::tools::FREEFORM_TOOLS {
                        row = row.child(
                            button(name, "", p, ButtonVariant::Ghost)
                                .size(scaled(26.))
                                .p_0()
                                .child(slide_freeform_icon(name, p.ink))
                                .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Engine::Slides(e) = &mut this.engine {
                                        e.session.set_tool(ToolKind::Shape {
                                            preset: name.into(),
                                        });
                                    }
                                    this.slides_ui.gallery = None;
                                    window.focus(&this.writer_focus);
                                    cx.notify();
                                })),
                        );
                    }
                }
                contents = contents.child(row);
            }
        }
        let width = (f32::from(window.viewport_size().width) - 32.)
            .clamp(160., if icons { 325. } else { 412.5 });
        let height = (f32::from(window.viewport_size().height) - 220.).clamp(100., 525.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.slides_ui.gallery = None;
                        window.focus(&this.writer_focus);
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(scaled(152.))
                        .left(px(16.))
                        .w(px(width))
                        .max_h(px(height))
                        .p(scaled(8.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_md()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .id("slides-gallery-scroll")
                                .max_h(px(height) - scaled(16.))
                                .overflow_y_scroll()
                                .child(contents),
                        ),
                )
                .into_any_element(),
        )
    }
}
