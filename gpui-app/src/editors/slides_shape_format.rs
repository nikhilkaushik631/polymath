// Original Format Shape tabs and controls, ui-egui/panes.rs.
impl EditorView {
    fn open_slides_shape_format(&mut self, cx: &mut Context<Self>) {
        self.slides_ui.format.pane = Some("shape");
        self.slides_ui.show_selection = false;
        self.slides_ui.show_animation = false;
        self.slides_ui.show_comments = false;
        cx.notify();
    }
    fn slides_current_fill(&self, command: &str) -> Option<Fill> {
        if command == "design.background" {
            return self.slides_background_fill();
        }
        match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|s| s.selected_shapes().first().and_then(|s| s.fill.clone())),
            _ => None,
        }
    }
    fn slides_shape_content(&mut self, p: Palette, window: &Window, cx: &mut Context<Self>) -> Div {
        let shape = match &self.engine {
            Engine::Slides(e) => e.session.active().and_then(|s| {
                s.selected_shapes().first().map(|sh| {
                    (
                        (*sh).clone(),
                        deckcraft_engine::cmd::xfrm_of(&s.doc, &s.selection, sh),
                    )
                })
            }),
            _ => None,
        };
        let Some((sh, x)) = shape else {
            return ui::column().child(ui::caption("Select a shape to format it.", p));
        };
        let picture = matches!(sh.kind, deckcraft_engine::model::ShapeKind::Picture { .. });
        let mut tabs = ui::row().gap(scaled(3.));
        for (index, (label, icon)) in [
            ("Fill & Line", "shape-fill"),
            ("Effects", "shape-effects"),
            ("Size & Properties", "slide-size"),
            ("Text Options", "text-box"),
            ("Picture", "picture"),
        ]
        .into_iter()
        .enumerate()
        {
            if index == 4 && !picture {
                continue;
            }
            tabs = tabs.child(
                button(("format-tab", index), "", p, ButtonVariant::Ghost)
                    .size(scaled(30.))
                    .p_0()
                    .when(self.slides_ui.format.tab == index, |b| {
                        b.bg(p.accent.opacity(0.12))
                    })
                    .child(slides_icon(icon, p.ink, 20.))
                    .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slides_ui.format.tab = index;
                        cx.notify();
                    })),
            );
        }
        let mut content = ui::column()
            .gap(scaled(6.))
            .child(tabs)
            .child(div().h(px(1.)).bg(p.line));
        match self.slides_ui.format.tab {
            1 => {
                for (label, key, choices) in [
                    (
                        "Shadow",
                        "shadow",
                        vec![
                            ("None", "none"),
                            ("Outer", "outer"),
                            ("Bottom", "bottom"),
                            ("Center", "center"),
                            ("Inner", "inner"),
                            ("Perspective", "perspective"),
                        ],
                    ),
                    (
                        "Reflection",
                        "reflection",
                        vec![
                            ("None", "none"),
                            ("Tight", "tight"),
                            ("Half", "half"),
                            ("Full", "full"),
                        ],
                    ),
                ] {
                    let mut row = ui::row().flex_wrap();
                    for (name, value) in choices {
                        row = row.child(self.slides_format_choice(
                            SharedString::from(format!("{key}-{value}")),
                            name,
                            false,
                            "shape.effects",
                            json!({key:value}),
                            p,
                            cx,
                        ));
                    }
                    content = content.child(ui::section_header(label, p)).child(row);
                }
                let glow = sh
                    .effects
                    .as_ref()
                    .and_then(|e| e.glow.as_ref())
                    .map(|g| g.radius)
                    .unwrap_or(0.);
                let soft = sh.effects.as_ref().and_then(|e| e.soft_edge).unwrap_or(0.);
                content = content
                    .child(self.slides_format_slider(
                        "shape-glow",
                        "Glow size (pt)",
                        glow,
                        0.,
                        40.,
                        self.slides_format_action("shape.effects", json!({"glow":0.}), "/glow"),
                        p,
                        cx,
                    ))
                    .child(self.slides_format_slider(
                        "shape-soft-edge",
                        "Soft Edges size (pt)",
                        soft,
                        0.,
                        50.,
                        self.slides_format_action(
                            "shape.effects",
                            json!({"softEdges":0.}),
                            "/softEdges",
                        ),
                        p,
                        cx,
                    ))
                    .child(self.slides_format_choice(
                        "shape-reset-effects",
                        "Reset Effects",
                        false,
                        "shape.effects",
                        json!({"reset":true}),
                        p,
                        cx,
                    ));
            }
            2 => {
                content = content.child(ui::section_header("Size", p));
                for (id, label, value, key, command, unit, min, max) in [
                    (
                        "shape-height",
                        "Height (in)",
                        x.h,
                        "h",
                        "shape.resize",
                        72.,
                        0.01,
                        10000.,
                    ),
                    (
                        "shape-width",
                        "Width (in)",
                        x.w,
                        "w",
                        "shape.resize",
                        72.,
                        0.01,
                        10000.,
                    ),
                    (
                        "shape-rotation",
                        "Rotation (°)",
                        x.rot,
                        "deg",
                        "shape.rotate",
                        1.,
                        -36000.,
                        36000.,
                    ),
                    (
                        "shape-left",
                        "Horizontal (in)",
                        x.x,
                        "x",
                        "shape.move",
                        72.,
                        -10000.,
                        10000.,
                    ),
                    (
                        "shape-top",
                        "Vertical (in)",
                        x.y,
                        "y",
                        "shape.move",
                        72.,
                        -10000.,
                        10000.,
                    ),
                ] {
                    if key == "x" {
                        content = content.child(ui::section_header("Position", p));
                    }
                    let action =
                        self.slides_format_action(command, json!({key:0.}), &format!("/{key}"));
                    content = content.child(self.slides_format_number(
                        id,
                        label,
                        value / unit,
                        0.1,
                        min,
                        max,
                        unit,
                        action,
                        p,
                        window,
                        cx,
                    ));
                }
                content = content
                    .child(ui::section_header("Alt Text", p))
                    .child(self.slides_alt_text(sh.descr.clone(), p, window, cx));
            }
            3 => {
                content = content
                    .child(ui::section_header("Text Box", p))
                    .child(ui::caption("Vertical alignment", p));
                let mut row = ui::row();
                for (label, anchor) in [("Top", "top"), ("Middle", "middle"), ("Bottom", "bottom")]
                {
                    row = row.child(self.slides_format_choice(
                        label,
                        label,
                        false,
                        "format.anchor",
                        json!({"anchor":anchor}),
                        p,
                        cx,
                    ));
                }
                content = content.child(row);
                for (label, mode) in [
                    ("Do not Autofit", "none"),
                    ("Shrink text on overflow", "shrink"),
                    ("Resize shape to fit text", "resize"),
                ] {
                    content = content.child(self.slides_format_choice(
                        mode,
                        label,
                        false,
                        "format.autofit",
                        json!({"mode":mode}),
                        p,
                        cx,
                    ));
                }
                let body = sh.text.as_ref().map(|t| t.body.clone()).unwrap_or_default();
                let wrap = body.wrap.unwrap_or(true);
                content = content
                    .child(self.slides_format_choice(
                        "shape-wrap",
                        format!("{} Wrap text in shape", if wrap { "✓" } else { "□" }),
                        wrap,
                        "format.wrap",
                        json!({"on":!wrap}),
                        p,
                        cx,
                    ))
                    .child(ui::caption("Margins (pt)", p));
                for (id, label, key, value) in [
                    ("margin-left", "Left", "left", body.inset_l.unwrap_or(7.2)),
                    (
                        "margin-right",
                        "Right",
                        "right",
                        body.inset_r.unwrap_or(7.2),
                    ),
                    ("margin-top", "Top", "top", body.inset_t.unwrap_or(3.6)),
                    (
                        "margin-bottom",
                        "Bottom",
                        "bottom",
                        body.inset_b.unwrap_or(3.6),
                    ),
                ] {
                    let action = self.slides_format_action(
                        "format.margins",
                        json!({key:0.}),
                        &format!("/{key}"),
                    );
                    content = content.child(self.slides_format_number(
                        id, label, value, 1., 0., 10000., 1., action, p, window, cx,
                    ));
                }
                let mut cols = ui::row().child(ui::caption("Columns", p));
                for n in 1usize..=3 {
                    cols = cols.child(self.slides_format_choice(
                        ("text-columns", n),
                        n.to_string(),
                        false,
                        "format.columns",
                        json!({"count":n,"spacing":18}),
                        p,
                        cx,
                    ));
                }
                content = content.child(cols);
            }
            4 if picture => {
                if let deckcraft_engine::model::ShapeKind::Picture { fill } = &sh.kind {
                    for (id, label, key, value, min, max) in [
                        (
                            "picture-brightness",
                            "Brightness",
                            "brightness",
                            fill.adjust.brightness,
                            -1.,
                            1.,
                        ),
                        (
                            "picture-contrast",
                            "Contrast",
                            "contrast",
                            fill.adjust.contrast,
                            -1.,
                            1.,
                        ),
                        (
                            "picture-saturation",
                            "Saturation",
                            "saturation",
                            fill.adjust.saturation.unwrap_or(1.),
                            0.,
                            4.,
                        ),
                        (
                            "picture-transparency",
                            "Transparency",
                            "transparency",
                            1. - fill.alpha.unwrap_or(1.),
                            0.,
                            1.,
                        ),
                    ] {
                        content = content.child(self.slides_format_slider(
                            id,
                            label,
                            value,
                            min,
                            max,
                            self.slides_format_action(
                                "picture.adjust",
                                json!({key:0.}),
                                &format!("/{key}"),
                            ),
                            p,
                            cx,
                        ));
                    }
                }
                content = content.child(self.slides_format_choice(
                    "picture-reset",
                    "Reset Picture",
                    false,
                    "picture.reset",
                    json!({}),
                    p,
                    cx,
                ));
            }
            _ => {
                content = content.child(ui::section_header("Fill", p));
                let kind = match &sh.fill {
                    None => "auto",
                    Some(Fill::None) => "none",
                    Some(Fill::Solid { .. }) => "solid",
                    Some(Fill::Gradient(_)) => "gradient",
                    Some(Fill::Pattern(_)) => "pattern",
                    _ => "auto",
                };
                for (label, k, params) in [
                    ("No fill", "none", json!({"none":true})),
                    ("Solid fill", "solid", json!({"color":"accent1"})),
                    (
                        "Gradient fill",
                        "gradient",
                        json!({"gradient":{"stops":[[0,"accent1"],[1,{"scheme":"accent1","lumMod":50000}]],"angle":90}}),
                    ),
                    (
                        "Pattern fill",
                        "pattern",
                        json!({"pattern":{"preset":"pct25","fg":"accent1","bg":"bg1"}}),
                    ),
                    ("Automatic", "auto", json!({"reset":true})),
                ] {
                    content = content.child(self.slides_format_choice(
                        k,
                        format!("{} {label}", if kind == k { "◉" } else { "○" }),
                        kind == k,
                        "shape.fill",
                        params,
                        p,
                        cx,
                    ));
                }
                content = content.child(self.slides_color_button(
                    "shape-fill-color",
                    "Color",
                    self.slides_format_action("shape.fill", json!({"color":"accent1"}), "/color"),
                    Some("No Fill"),
                    p,
                    cx,
                ));
                let transparency = if let Some(Fill::Solid { color }) = &sh.fill {
                    1. - color.alpha()
                } else {
                    0.
                };
                let mut action = self.slides_format_action(
                    "shape.fill",
                    json!({"transparency":0.}),
                    "/transparency",
                );
                action.scale = 0.01;
                content = content.child(self.slides_format_slider(
                    "shape-transparency",
                    "Transparency (%)",
                    transparency * 100.,
                    0.,
                    100.,
                    action,
                    p,
                    cx,
                ));
                if let Some(Fill::Gradient(g)) = &sh.fill {
                    content =
                        content.child(self.slides_gradient_editor("shape.fill", g, p, window, cx));
                }
                content = content.child(ui::section_header("Line", p));
                let none = matches!(
                    sh.line.as_ref().and_then(|l| l.fill.as_ref()),
                    Some(Fill::None)
                );
                for (label, on, params) in [
                    ("No line", none, json!({"none":true})),
                    (
                        "Solid line",
                        !none && sh.line.is_some(),
                        json!({"color":"tx1","width":1}),
                    ),
                    ("Automatic", sh.line.is_none(), json!({"reset":true})),
                ] {
                    content = content.child(self.slides_format_choice(
                        SharedString::from(format!("line-{label}")),
                        format!("{} {label}", if on { "◉" } else { "○" }),
                        on,
                        "shape.line",
                        params,
                        p,
                        cx,
                    ));
                }
                content = content.child(self.slides_color_button(
                    "shape-line-color",
                    "Color",
                    self.slides_format_action("shape.line", json!({"color":"tx1"}), "/color"),
                    Some("No Outline"),
                    p,
                    cx,
                ));
                let width = sh.line.as_ref().and_then(|l| l.width).unwrap_or(0.75);
                content = content.child(self.slides_format_number(
                    "shape-line-width",
                    "Width (pt)",
                    width,
                    0.25,
                    0.,
                    10000.,
                    1.,
                    self.slides_format_action("shape.line", json!({"width":0.}), "/width"),
                    p,
                    window,
                    cx,
                ));
                let mut dash = ui::row().flex_wrap().child(ui::caption("Dash", p));
                for (label, d) in [
                    ("—", "solid"),
                    ("···", "sysDot"),
                    ("- -", "dash"),
                    ("-·-", "dashDot"),
                    ("— —", "lgDash"),
                ] {
                    dash = dash.child(self.slides_format_choice(
                        d,
                        label,
                        false,
                        "shape.line",
                        json!({"dash":d}),
                        p,
                        cx,
                    ));
                }
                content = content.child(dash);
            }
        }
        content
    }
    fn slides_alt_text(
        &mut self,
        text: String,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.slides_ui.format.alt.is_none() {
            let input = cx.new(|cx| {
                let mut i = TextInput::new(&text, p.dark, cx);
                i.set_multiline(true, cx);
                i
            });
            let sub = cx.subscribe(&input, |this, _, _: &crate::editors::input::Blurred, cx| {
                if let Some((input, action, _)) = &this.slides_ui.format.alt {
                    let text = input.read(cx).text();
                    if action.params["text"].as_str() != Some(text) {
                        let (action, text) = (action.clone(), text.to_owned());
                        this.apply_slides_format(&action, json!(text), cx);
                    }
                }
            });
            let action = self.slides_format_action("shape.altText", json!({"text":text}), "/text");
            self.slides_ui.format.alt = Some((input, action, sub));
        }
        let action = self.slides_format_action("shape.altText", json!({"text":text}), "/text");
        let Some((input, current, _)) = &mut self.slides_ui.format.alt else {
            return div();
        };
        if !input.focus_handle(cx).is_focused(window) {
            input.update(cx, |i, cx| i.set_text(&text, cx));
            *current = action;
        }
        div().w_full().h(scaled(70.)).child(input.clone())
    }
}
