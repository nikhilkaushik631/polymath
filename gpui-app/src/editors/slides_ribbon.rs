// Original Slides drawing tools and theme galleries.
use deckcraft_engine::{
    ToolKind,
    model::{Rgba, SchemeSlot},
};

#[derive(Clone)]
struct SlideMenu {
    title: &'static str,
    choices: Vec<(String, &'static str, Value)>,
}
fn color(c: Rgba) -> Hsla {
    gpui::rgba(u32::from_be_bytes([c.r, c.g, c.b, c.a])).into()
}
impl EditorView {
    fn slides_draw_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let current = match &self.engine {
            Engine::Slides(e) => e.session.tool.kind.clone(),
            _ => ToolKind::Select,
        };
        let tools = [
            ("Select", "mouse-pointer-2", ToolKind::Select, Rgba::BLACK),
            (
                "Eraser",
                "eraser",
                ToolKind::Ink {
                    mode: "eraser".into(),
                    color: Rgba::BLACK,
                    width: 2.0,
                },
                Rgba::BLACK,
            ),
            (
                "Black Pen",
                "pen-tool",
                ToolKind::Ink {
                    mode: "pen".into(),
                    color: Rgba::rgb(20, 20, 20),
                    width: 1.5,
                },
                Rgba::rgb(20, 20, 20),
            ),
            (
                "Red Pen",
                "pen-tool",
                ToolKind::Ink {
                    mode: "pen".into(),
                    color: Rgba::rgb(0xd8, 0x3f, 0x3f),
                    width: 1.5,
                },
                Rgba::rgb(0xd8, 0x3f, 0x3f),
            ),
            (
                "Blue Pen",
                "pen-tool",
                ToolKind::Ink {
                    mode: "pen".into(),
                    color: Rgba::rgb(0x2e, 0x6f, 0xd8),
                    width: 1.5,
                },
                Rgba::rgb(0x2e, 0x6f, 0xd8),
            ),
            (
                "Pencil",
                "pencil",
                ToolKind::Ink {
                    mode: "pen".into(),
                    color: Rgba::rgb(90, 90, 90),
                    width: 1.0,
                },
                Rgba::rgb(90, 90, 90),
            ),
            (
                "Highlighter",
                "highlighter",
                ToolKind::Ink {
                    mode: "highlighter".into(),
                    color: Rgba::rgb(255, 230, 0),
                    width: 10.0,
                },
                Rgba::rgb(255, 230, 0),
            ),
        ];
        let mut row = ui::row().gap(scaled(3.0));
        for (index, (label, icon, tool, ink)) in tools.into_iter().enumerate() {
            row = row.child(
                button(
                    ("slide-pen", index),
                    "",
                    p,
                    if current == tool {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .h(scaled(62.0))
                .px(scaled(9.0))
                .flex_col()
                .gap(scaled(5.0))
                .child(slides_icon(
                    icon,
                    if index < 2 { p.ink } else { color(ink) },
                    23.0,
                ))
                .child(div().text_size(scaled(10.5)).child(label))
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Engine::Slides(e) = &mut v.engine {
                        e.session.set_tool(tool.clone());
                    }
                    cx.notify();
                })),
            );
        }
        row.child(
            ui::row()
                .pl(scaled(12.0))
                .border_l_1()
                .border_color(p.line)
                .child(ui::disabled_button("Ink to Shape", p))
                .child(ui::disabled_button("Ink to Text", p))
                .child(ui::disabled_button("Ink to Math", p)),
        )
    }
    fn slides_menu_button(
        &self,
        label: &'static str,
        icon: &'static str,
        choices: Vec<(String, &'static str, Value)>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        button(label, "", p, ButtonVariant::Ghost)
            .h(scaled(62.0))
            .px(scaled(10.0))
            .flex_col()
            .gap(scaled(5.0))
            .child(slides_icon(icon, p.ink, 22.0))
            .child(div().text_size(scaled(10.5)).child(format!("{label} ▾")))
            .on_click(cx.listener(move |v, _, _, cx| {
                v.slides_ui.menu = Some(SlideMenu {
                    title: label,
                    choices: choices.clone(),
                });
                cx.notify();
            }))
    }
    fn slides_design_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        use deckcraft_engine::model::theme;
        let active = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|d| d.doc.masters.first())
                .map(|m| m.theme.name.as_str())
                .unwrap_or(""),
            _ => "",
        };
        let mut gallery = ui::row().gap(scaled(4.0));
        for (index, theme) in theme::builtin_themes().into_iter().enumerate() {
            let name = theme.name.clone();
            let mut swatches = ui::row().gap(scaled(1.5));
            for c in theme.colors.colors.iter().skip(4).take(6) {
                swatches = swatches.child(div().w(scaled(9.0)).h(scaled(5.0)).bg(color(*c)));
            }
            gallery = gallery.child(
                button(("slides-theme", index), "", p, ButtonVariant::Ghost)
                    .w(scaled(84.0))
                    .h(scaled(62.0))
                    .p(scaled(4.0))
                    .border_1()
                    .border_color(if active == name { p.accent } else { p.line })
                    .child(
                        ui::column()
                            .size_full()
                            .gap(scaled(4.0))
                            .p(scaled(6.0))
                            .bg(color(theme.colors.get(SchemeSlot::Lt1)))
                            .child(
                                div()
                                    .text_size(scaled(21.0))
                                    .text_color(color(theme.colors.get(SchemeSlot::Dk1)))
                                    .child("Aa"),
                            )
                            .child(swatches),
                    )
                    .tooltip(move |_, cx| ui::tooltip(name.clone(), p, cx))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.command("design.theme", json!({"name":theme.name}), cx)
                    })),
            );
        }
        let palettes = theme::builtin_color_schemes()
            .into_iter()
            .map(|s| (s.name.clone(), "design.colors", json!({"name":s.name})))
            .collect();
        let fonts = theme::builtin_font_schemes()
            .into_iter()
            .map(|s| {
                (
                    format!("{} — {} / {}", s.name, s.major.latin, s.minor.latin),
                    "design.fonts",
                    json!({"name":s.name}),
                )
            })
            .collect();
        let mut backgrounds = (1..=12)
            .map(|i| {
                (
                    format!("Style {i}"),
                    "design.background",
                    json!({"style":i,"all":true}),
                )
            })
            .collect::<Vec<_>>();
        backgrounds.push((
            "Reset Slide Background".into(),
            "design.background",
            json!({"reset":true}),
        ));
        ui::row()
            .gap(scaled(8.0))
            .child(
                div()
                    .id("slides-theme-gallery")
                    .w(scaled(460.0))
                    .overflow_x_scroll()
                    .child(gallery),
            )
            .child(self.slides_menu_button("Colors", "palette", palettes, p, cx))
            .child(self.slides_menu_button("Fonts", "type", fonts, p, cx))
            .child(self.slides_menu_button("Background Styles", "paint-bucket", backgrounds, p, cx))
            .child(
                self.show_start_button(
                    "slides-format-background",
                    "Format Background",
                    "format-background",
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_slides_background(cx))),
            )
            .child(self.slides_menu_button(
                "Slide Size",
                "maximize",
                vec![
                    ("Page Setup…".into(), "app.slideSize", json!({})),
                    (
                        "Standard (4:3)".into(),
                        "design.slideSize",
                        json!({"preset":"standard"}),
                    ),
                    (
                        "Widescreen (16:9)".into(),
                        "design.slideSize",
                        json!({"preset":"widescreen"}),
                    ),
                ],
                p,
                cx,
            ))
            .child(self.slides_design_ideas_button(p, cx))
    }
    fn slides_menu(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let menu = self.slides_ui.menu.clone()?;
        let viewport = window.viewport_size();
        let width = (f32::from(viewport.width) - 32.0).min(425.0).max(160.0);
        let left = (f32::from(viewport.width) - width - 16.0).clamp(16.0, 237.5);
        let height = (f32::from(viewport.height) - 220.0).max(100.0).min(462.5);
        let mut content = ui::column().gap(scaled(2.0));
        for (i, (label, command, params)) in menu.choices.into_iter().enumerate() {
            content = content.child(
                button(("slide-menu-choice", i), label, p, ButtonVariant::Ghost)
                    .w_full()
                    .h(scaled(26.))
                    .py_0()
                    .text_size(scaled(12.5))
                    .justify_start()
                    .on_click(cx.listener(move |v, _, window, cx| {
                        v.slides_ui.menu = None;
                        window.focus(&v.writer_focus);
                        if command == "app.formatShape" {
                            v.open_slides_shape_format(cx);
                            return;
                        }
                        if command == "app.formatBackground" {
                            v.open_slides_background(cx);
                            return;
                        }
                        let effect = match command {
                            "app.effectShadow" => Some("Shadow"),
                            "app.effectReflection" => Some("Reflection"),
                            "app.effectGlow" => Some("Glow"),
                            "app.effectSoft" => Some("Soft Edges"),
                            "app.effectBevel" => Some("Bevel"),
                            _ => None,
                        };
                        if let Some(effect) = effect {
                            v.slides_effect_menu(effect, cx);
                            return;
                        }
                        if !v.slides_home_action(command, window, cx)
                            && !v.slides_file_action(command, window, cx)
                            && !v.slides_selection_action(command, &params, window, cx)
                        {
                            v.slide_action(command, params.clone(), cx);
                        }
                    })),
            );
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|v, _, window, cx| {
                        v.slides_ui.menu = None;
                        window.focus(&v.writer_focus);
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(scaled(152.0))
                        .left(px(left))
                        .w(px(width))
                        .max_h(px(height))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.0))
                        .shadow_md()
                        .p(scaled(8.0))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            ui::row()
                                .child(ui::section_header(menu.title, p))
                                .child(div().flex_1())
                                .child(
                                    button("slides-close-menu", "×", p, ButtonVariant::Ghost)
                                        .on_click(cx.listener(|v, _, window, cx| {
                                            v.slides_ui.menu = None;
                                            window.focus(&v.writer_focus);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .id("slides-menu-scroll")
                                .max_h(px((height - 64.0).max(50.0)))
                                .overflow_y_scroll()
                                .child(content),
                        ),
                )
                .into_any_element(),
        )
    }
}

impl EditorView {
    fn slide_small_action(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let enabled = match &self.engine {
            Engine::Slides(e) => {
                deckcraft_engine::find_command(id).is_some_and(|c| (c.enabled)(&e.session).is_ok())
            }
            _ => false,
        };
        button(id, "", p, ButtonVariant::Ghost)
            .w(scaled(25.0))
            .h(scaled(25.0))
            .p_0()
            .rounded(scaled(3.0))
            .opacity(if enabled { 1.0 } else { 0.4 })
            .child(match icon {
                "a-arrow-up" | "a-arrow-down" | "remove-formatting" | "superscript"
                | "subscript" => crate::editors::vector_icons::writer_icon(
                    match icon {
                        "a-arrow-up" => "grow",
                        "a-arrow-down" => "shrink",
                        "remove-formatting" => "clear",
                        _ => icon,
                    },
                    p.ink,
                    p.accent,
                    15.0,
                ),
                _ => slides_icon(icon, p.ink, 15.0).into_any_element(),
            })
            .tooltip(move |_, cx| ui::tooltip(label, p, cx))
            .on_click(cx.listener(move |v, _, _, cx| {
                if enabled {
                    v.slide_action(id, json!({}), cx)
                }
            }))
    }
    fn slide_dropdown(
        &self,
        id: &'static str,
        title: &'static str,
        label: String,
        width: f32,
        choices: Vec<(String, &'static str, Value)>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        button(id, "", p, ButtonVariant::Secondary)
            .w(scaled(width))
            .h(scaled(25.0))
            .px(scaled(5.0))
            .rounded(scaled(3.0))
            .border_1()
            .text_size(scaled(11.0))
            .child(div().flex_1().overflow_hidden().child(label))
            .child(slides_icon("chevron-down", p.muted, 10.0))
            .tooltip(move |_, cx| ui::tooltip(title, p, cx))
            .on_click(cx.listener(move |v, _, _, cx| {
                v.slides_ui.menu = Some(SlideMenu {
                    title,
                    choices: choices.clone(),
                });
                cx.notify();
            }))
    }
    fn slides_font_menu_icon(
        &self,
        id: &'static str,
        title: &'static str,
        icon: &'static str,
        choices: Vec<(String, &'static str, Value)>,
        enabled: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(id, "", p, ButtonVariant::Ghost)
            .w(scaled(25.))
            .h(scaled(25.))
            .p_0()
            .opacity(if enabled { 1. } else { 0.4 })
            .child(slides_icon(icon, p.ink, 15.))
            .tooltip(move |_, cx| ui::tooltip(title, p, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if enabled {
                    this.slides_ui.menu = Some(SlideMenu {
                        title,
                        choices: choices.clone(),
                    });
                    cx.notify();
                }
            }))
    }
    fn slides_font_color_split(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        command: &'static str,
        default: &'static str,
        none: Option<&'static str>,
        enabled: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let action = self.slides_format_action(command, json!({"color":default}), "/color");
        ui::row()
            .gap_0()
            .opacity(if enabled { 1. } else { 0.4 })
            .child(
                button(id, "", p, ButtonVariant::Ghost)
                    .w(scaled(25.))
                    .h(scaled(25.))
                    .p_0()
                    .child(slides_icon(icon, p.ink, 15.))
                    .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if enabled {
                            this.command(command, json!({"color":default}), cx);
                        }
                    })),
            )
            .child(
                button(
                    SharedString::from(format!("{id}-palette")),
                    "▾",
                    p,
                    ButtonVariant::Ghost,
                )
                .w(scaled(16.))
                .h(scaled(25.))
                .p_0()
                .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if enabled {
                        this.open_slides_color(action.clone(), none, cx);
                    }
                })),
            )
    }
    fn slides_font_group(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let state = match &mut self.engine {
            Engine::Slides(e) => e.command("format.state", json!({})).unwrap_or(Value::Null),
            _ => Value::Null,
        };
        let mut families = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|d| d.doc.masters.first())
                .map(|m| {
                    vec![
                        m.theme.fonts.major.latin.clone(),
                        m.theme.fonts.minor.latin.clone(),
                    ]
                })
                .unwrap_or_default(),
            _ => vec![],
        };
        families.extend(cx.text_system().all_font_names());
        let mut seen = std::collections::HashSet::new();
        families.retain(|s| seen.insert(s.clone()));
        let fonts = families
            .into_iter()
            .enumerate()
            .map(|(index, family)| {
                let label = match index {
                    0 => format!("{family} (Headings)"),
                    1 => format!("{family} (Body)"),
                    _ => family.clone(),
                };
                (label, "format.font", json!({"family":family}))
            })
            .collect();
        let sizes = deckcraft_engine::cmd::format::SIZES
            .iter()
            .chain([72.0, 80.0, 88.0, 96.0].iter())
            .map(|size| (size.to_string(), "format.size", json!({"size":size})))
            .collect();
        let top = ui::row()
            .gap(scaled(3.0))
            .child(self.slide_dropdown(
                "slides-font",
                "Font",
                state["font"].as_str().unwrap_or("").to_owned(),
                150.0,
                fonts,
                p,
                cx,
            ))
            .child(
                self.slide_dropdown(
                    "slides-font-size",
                    "Font Size",
                    state["size"]
                        .as_f64()
                        .map(|s| s.to_string())
                        .unwrap_or_default(),
                    52.0,
                    sizes,
                    p,
                    cx,
                ),
            )
            .child(self.slide_small_action(
                "format.grow",
                "Increase Font Size",
                "a-arrow-up",
                p,
                cx,
            ))
            .child(self.slide_small_action(
                "format.shrink",
                "Decrease Font Size",
                "a-arrow-down",
                p,
                cx,
            ))
            .child(self.slide_small_action(
                "format.clear",
                "Clear All Formatting",
                "remove-formatting",
                p,
                cx,
            ));
        let mut bottom = ui::row().gap(scaled(1.0));
        let enabled = self.slide_home_enabled("format.bold");
        for (id, label, icon, key) in [
            ("format.bold", "Bold", "bold", "bold"),
            ("format.italic", "Italic", "italic", "italic"),
            ("format.underline", "Underline", "underline", "underline"),
            (
                "format.strikethrough",
                "Strikethrough",
                "strikethrough",
                "strike",
            ),
            (
                "format.superscript",
                "Superscript",
                "superscript",
                "superscript",
            ),
            ("format.subscript", "Subscript", "subscript", "subscript"),
        ] {
            bottom = bottom.child(
                button(
                    id,
                    "",
                    p,
                    if state[key].as_bool().unwrap_or(false) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .w(scaled(25.))
                .h(scaled(25.))
                .p_0()
                .rounded(scaled(3.))
                .opacity(if enabled { 1. } else { 0.4 })
                .child(slides_icon(icon, p.ink, 15.))
                .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if enabled {
                        this.command(id, json!({}), cx);
                    }
                })),
            );
        }
        let spacing = [
            ("Very Tight", -3.),
            ("Tight", -1.5),
            ("Normal", 0.),
            ("Loose", 3.),
            ("Very Loose", 6.),
        ]
        .map(|(label, pt)| (label.into(), "format.spacing", json!({"pt":pt})))
        .to_vec();
        bottom = bottom.child(self.slides_font_menu_icon(
            "slides-char-spacing",
            "Character Spacing",
            "char-spacing",
            spacing,
            enabled,
            p,
            cx,
        ));
        let cases = [
            ("Sentence case.", "sentence"),
            ("lowercase", "lower"),
            ("UPPERCASE", "upper"),
            ("Capitalize Each Word", "title"),
            ("tOGGLE cASE", "toggle"),
        ]
        .map(|(label, mode)| (label.into(), "format.case", json!({"mode":mode})))
        .to_vec();
        bottom = bottom
            .child(self.slides_font_menu_icon(
                "slides-case",
                "Change Case",
                "change-case",
                cases,
                enabled,
                p,
                cx,
            ))
            .child(self.slides_font_color_split(
                "slides-highlight",
                "Text Highlight Color",
                "highlight",
                "format.highlight",
                "#FFFF00",
                Some("No Color"),
                enabled,
                p,
                cx,
            ))
            .child(self.slides_font_color_split(
                "slides-text-color",
                "Font Color",
                "font-color",
                "format.color",
                "#C00000",
                None,
                enabled,
                p,
                cx,
            ));
        ui::column()
            .gap(scaled(5.0))
            .pr(scaled(10.0))
            .border_r_1()
            .border_color(p.line)
            .child(top)
            .child(bottom)
            .child(div().text_center().child(ui::caption("Font", p)))
    }
}

impl EditorView {
    fn slide_timing_stepper(
        &self,
        id: &'static str,
        label: &'static str,
        command: &'static str,
        key: &'static str,
        value: u32,
        step: u32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        ui::row()
            .gap(scaled(3.0))
            .child(div().w(scaled(60.0)).text_size(scaled(11.0)).child(label))
            .child(
                button((id, 0_usize), "−", p, ButtonVariant::Ghost)
                    .size(scaled(20.0))
                    .p_0()
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.command(command, json!({key:value.saturating_sub(step)}), cx)
                    })),
            )
            .child(
                div()
                    .w(scaled(38.0))
                    .text_center()
                    .text_size(scaled(11.0))
                    .child(format!("{:.2}", value as f32 / 1000.0)),
            )
            .child(
                button((id, 1_usize), "+", p, ButtonVariant::Ghost)
                    .size(scaled(20.0))
                    .p_0()
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.command(
                            command,
                            json!({key:value.saturating_add(step).min(59000)}),
                            cx,
                        )
                    })),
            )
    }
    fn slides_transitions_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        use deckcraft_engine::model::anim::TRANSITIONS;
        let current = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|d| d.current_slide())
                .and_then(|s| s.transition.clone()),
            _ => None,
        };
        let kind = current.as_ref().map(|t| t.kind.as_str()).unwrap_or("none");
        let mut gallery = ui::row().gap(scaled(3.0));
        for (i, (id, label, _, _, _)) in TRANSITIONS.iter().take(12).enumerate() {
            gallery = gallery.child(
                button(
                    ("slides-transition", i),
                    "",
                    p,
                    if kind == *id {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .w(scaled(54.0))
                .h(scaled(56.0))
                .p(scaled(3.0))
                .rounded(scaled(3.0))
                .flex_col()
                .child(slide_transition_tile(id))
                .child(div().text_size(scaled(10.0)).child(*label))
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.command("transition.set", json!({"kind":id}), cx)
                })),
            );
        }
        let more = TRANSITIONS
            .iter()
            .map(|(id, label, category, _, _)| {
                (
                    format!("{category} · {label}"),
                    "transition.set",
                    json!({"kind":id}),
                )
            })
            .collect();
        let options = TRANSITIONS
            .iter()
            .find(|t| t.0 == kind)
            .map(|t| t.4)
            .unwrap_or(&[])
            .iter()
            .map(|option| {
                (
                    match *option {
                        "l" => "From Left",
                        "r" => "From Right",
                        "u" => "From Top",
                        "d" => "From Bottom",
                        "horz" => "Horizontal",
                        "vert" => "Vertical",
                        other => other,
                    }
                    .into(),
                    "transition.options",
                    json!({"option":option}),
                )
            })
            .collect();
        let click = current.as_ref().is_none_or(|t| t.advance_on_click);
        let after = current.as_ref().and_then(|t| t.advance_after_ms);
        let timing = ui::column()
            .gap(scaled(1.0))
            .child(self.slide_timing_stepper(
                "slides-duration",
                "Duration:",
                "transition.timing",
                "duration",
                current.as_ref().map(|t| t.duration_ms).unwrap_or(1000),
                250,
                p,
                cx,
            ))
            .child(
                button(
                    "slides-on-click",
                    format!("{} On Mouse Click", if click { "☑" } else { "☐" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .h(scaled(20.0))
                .px_0()
                .justify_start()
                .text_size(scaled(11.0))
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.command("transition.timing", json!({"onClick":!click}), cx)
                })),
            )
            .child(
                ui::row()
                    .gap_0()
                    .child(
                        button(
                            "slides-after",
                            if after.is_some() { "☑" } else { "☐" },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .size(scaled(20.0))
                        .p_0()
                        .on_click(cx.listener(move |v, _, _, cx| {
                            v.command(
                                "transition.timing",
                                json!({"after":if after.is_some(){Value::Null}else{json!(0)}}),
                                cx,
                            )
                        })),
                    )
                    .child(self.slide_timing_stepper(
                        "slides-after-time",
                        "After:",
                        "transition.timing",
                        "after",
                        after.unwrap_or(0),
                        1000,
                        p,
                        cx,
                    )),
            );
        ui::row()
            .gap(scaled(6.0))
            .child(self.slide_preview_button(false, p, cx))
            .child(
                div()
                    .id("slides-transitions-gallery")
                    .w(scaled(440.0))
                    .overflow_x_scroll()
                    .child(gallery),
            )
            .child(self.slides_menu_button("More Transitions", "chevron-down", more, p, cx))
            .child(self.slides_menu_button("Effect Options", "sliders-horizontal", options, p, cx))
            .child(timing)
            .child(self.slide_button(
                "transition.applyAll",
                "Apply To All",
                "layers",
                json!({}),
                p,
                cx,
            ))
    }
    fn slides_animations_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        use deckcraft_engine::model::anim::ANIMATIONS;
        let current = match &self.engine {
            Engine::Slides(e) => e.session.active().and_then(|d| {
                let id = d.selection.shapes.first()?;
                d.current_slide()?
                    .animations
                    .iter()
                    .find(|a| a.shape == *id)
                    .cloned()
            }),
            _ => None,
        };
        let enabled = matches!(&self.engine,Engine::Slides(e) if e.session.active().is_some_and(|d|!d.selection.shapes.is_empty()));
        let mut gallery = ui::row().gap(scaled(3.0));
        for (i, (effect, label, class, _, _, _)) in ANIMATIONS
            .iter()
            .filter(|a| {
                matches!(
                    a.0,
                    "appear"
                        | "fade"
                        | "fly"
                        | "float"
                        | "split"
                        | "wipe"
                        | "zoom"
                        | "pulse"
                        | "spin"
                        | "growShrink"
                        | "fadeOut"
                        | "flyOut"
                        | "lines"
                )
            })
            .enumerate()
        {
            gallery = gallery.child(
                button(
                    ("slides-animation", i),
                    "",
                    p,
                    if current.as_ref().is_some_and(|a| a.effect == *effect) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .w(scaled(52.0))
                .h(scaled(56.0))
                .p(scaled(3.0))
                .rounded(scaled(3.0))
                .flex_col()
                .opacity(if enabled { 1.0 } else { 0.4 })
                .child(slides_icon(
                    match class {
                        deckcraft_engine::model::AnimClass::Entrance => "anim-entrance",
                        deckcraft_engine::model::AnimClass::Emphasis => "anim-emphasis",
                        deckcraft_engine::model::AnimClass::Exit => "anim-exit",
                        _ => "anim-path",
                    },
                    p.ink,
                    28.0,
                ))
                .child(div().text_size(scaled(10.0)).child(*label))
                .on_click(cx.listener(move |v, _, _, cx| {
                    if enabled {
                        v.command(
                            "animation.set",
                            json!({"effect":effect,"class":class.xml()}),
                            cx,
                        )
                    }
                })),
            );
        }
        let choices = |command| {
            ANIMATIONS
                .iter()
                .map(|(effect, label, class, ..)| {
                    (
                        format!("{} · {label}", class.xml()),
                        command,
                        json!({"effect":effect,"class":class.xml()}),
                    )
                })
                .collect()
        };
        let mut options: Vec<_> = current
            .as_ref()
            .and_then(|a| deckcraft_engine::model::anim::animation_info(&a.effect, a.class))
            .map(|a| a.5)
            .unwrap_or(&[])
            .iter()
            .map(|o| ((*o).into(), "animation.options", json!({"option":o})))
            .collect();
        if current.is_some() {
            options.extend([
                (
                    "As One Object".into(),
                    "animation.options",
                    json!({"textBuild":"asOne"}),
                ),
                (
                    "By Paragraph".into(),
                    "animation.options",
                    json!({"textBuild":"byParagraph"}),
                ),
            ]);
        }
        ui::row()
            .gap(scaled(6.0))
            .child(self.slide_preview_button(true, p, cx))
            .child(
                div()
                    .id("slides-animations-gallery")
                    .w(scaled(390.0))
                    .overflow_x_scroll()
                    .child(gallery),
            )
            .child(self.slides_menu_button(
                "More Animations",
                "chevron-down",
                choices("animation.set"),
                p,
                cx,
            ))
            .child(self.slides_menu_button("Effect Options", "sliders-horizontal", options, p, cx))
            .child(self.slides_menu_button(
                "Add Animation",
                "star",
                choices("animation.add"),
                p,
                cx,
            ))
            .child(self.slides_animation_advanced(p, cx))
            .child(
                ui::column()
                    .gap(scaled(2.0))
                    .child(
                        self.slide_dropdown(
                            "slides-anim-start",
                            "Start",
                            current
                                .as_ref()
                                .map(|a| match a.start {
                                    deckcraft_engine::model::AnimStart::OnClick => "On Click",
                                    deckcraft_engine::model::AnimStart::WithPrevious => {
                                        "With Previous"
                                    }
                                    deckcraft_engine::model::AnimStart::AfterPrevious => {
                                        "After Previous"
                                    }
                                })
                                .unwrap_or("On Click")
                                .into(),
                            150.0,
                            [
                                ("On Click", "onClick"),
                                ("With Previous", "withPrevious"),
                                ("After Previous", "afterPrevious"),
                            ]
                            .map(|(label, start)| {
                                (label.into(), "animation.timing", json!({"start":start}))
                            })
                            .to_vec(),
                            p,
                            cx,
                        ),
                    )
                    .child(self.slide_timing_stepper(
                        "slides-anim-duration",
                        "Duration:",
                        "animation.timing",
                        "duration",
                        current.as_ref().map(|a| a.duration_ms).unwrap_or(500),
                        250,
                        p,
                        cx,
                    ))
                    .child(self.slide_timing_stepper(
                        "slides-anim-delay",
                        "Delay:",
                        "animation.timing",
                        "delay",
                        current.as_ref().map(|a| a.delay_ms).unwrap_or(0),
                        250,
                        p,
                        cx,
                    )),
            )
    }
}
