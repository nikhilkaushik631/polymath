// Original Animation Pane and preview controls (Slides ui-egui/panes.rs and ribbon.rs).
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
impl EditorView {
    fn slides_pane_resize_handle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("slides-pane-resize")
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(scaled(5.))
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.slides_ui.pane_drag =
                        Some((f32::from(event.position.x), this.slides_ui.pane_width));
                    cx.stop_propagation();
                }),
            )
    }

    fn preview_slide_animation(
        &mut self,
        autoplay: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.start_slides_show(true, true, window, cx);
        if let Some(show) = &self.slides_ui.show {
            show.update(cx, |show, cx| show.preview(autoplay, cx));
        }
    }
    fn slide_preview_button(
        &self,
        autoplay: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.show_start_button("slides-animation-preview", "Preview", "preview", p)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.preview_slide_animation(autoplay, window, cx)
            }))
    }
    fn slides_animation_pane(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        use deckcraft_engine::model::{AnimClass, AnimStart};
        let (animations, names, selected) = match &self.engine {
            Engine::Slides(editor) => match editor.session.active() {
                Some(doc) => (
                    doc.current_slide()
                        .map(|s| s.animations.clone())
                        .unwrap_or_default(),
                    doc.shapes()
                        .iter()
                        .map(|s| (s.id, s.name.clone()))
                        .collect::<HashMap<_, _>>(),
                    doc.selection.shapes.clone(),
                ),
                None => return div().into_any_element(),
            },
            _ => return div().into_any_element(),
        };
        let count = animations.len();
        if self.slides_ui.animation_list.item_count() != count {
            self.slides_ui.animation_list.reset(count);
        }
        let mut click = 0;
        let clicks = animations
            .iter()
            .map(|a| {
                if a.start == AnimStart::OnClick {
                    click += 1;
                    Some(click)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let rows = list(
            self.slides_ui.animation_list.clone(),
            cx.processor(move |_this, index: usize, _, cx| {
                let Some(animation) = animations.get(index) else {
                    return div().into_any_element();
                };
                let id = animation.shape;
                let name = names
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| format!("Shape {id}"));
                let (icon, color) = match animation.class {
                    AnimClass::Entrance => ("anim-entrance", rgb(0x2ea36f)),
                    AnimClass::Emphasis => ("anim-emphasis", rgb(0xe3b21c)),
                    AnimClass::Exit => ("anim-exit", rgb(0xd83f6b)),
                    _ => ("anim-path", rgb(0x2e6fd8)),
                };
                let delay = (animation.delay_ms as f32 / 1000. * 20.).min(40.);
                let duration = (animation.duration_ms as f32 / 1000. * 20.).clamp(4., 70.);
                ui::row()
                    .id(("slides-animation-item", index))
                    .w_full()
                    .h(scaled(30.))
                    .gap(scaled(5.))
                    .px(scaled(6.))
                    .rounded(scaled(4.))
                    .when(selected.contains(&id), |row| row.bg(p.accent.opacity(0.12)))
                    .hover(|style| style.bg(p.hover))
                    .child(
                        div()
                            .w(scaled(14.))
                            .text_color(p.muted)
                            .child(clicks[index].map(|n| n.to_string()).unwrap_or_default()),
                    )
                    .child(slides_icon(icon, p.ink, 18.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(scaled(12.5))
                            .child(name),
                    )
                    .child(
                        div()
                            .relative()
                            .w(scaled(80.))
                            .h(scaled(12.))
                            .overflow_hidden()
                            .child(
                                div()
                                    .absolute()
                                    .left(scaled(delay))
                                    .top(scaled(2.))
                                    .w(scaled(duration))
                                    .h(scaled(8.))
                                    .rounded(scaled(2.))
                                    .bg(color),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("edit.select", json!({"ids":[id.0]}), cx)
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, _, cx| {
                            this.slides_ui.menu = Some(SlideMenu {
                                title: "Animation",
                                choices: vec![
                                    (
                                        "Start On Click".into(),
                                        "animation.timing",
                                        json!({"index":index,"start":"onClick"}),
                                    ),
                                    (
                                        "Start With Previous".into(),
                                        "animation.timing",
                                        json!({"index":index,"start":"withPrevious"}),
                                    ),
                                    (
                                        "Start After Previous".into(),
                                        "animation.timing",
                                        json!({"index":index,"start":"afterPrevious"}),
                                    ),
                                    (
                                        "Move Up".into(),
                                        "animation.move",
                                        json!({"index":index,"to":index.saturating_sub(1)}),
                                    ),
                                    (
                                        "Move Down".into(),
                                        "animation.move",
                                        json!({"index":index,"to":index+1}),
                                    ),
                                    ("Remove".into(), "animation.remove", json!({"index":index})),
                                ],
                            });
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .into_any_element()
            }),
        )
        .flex_1()
        .min_h_0();
        ui::column()
            .relative()
            .w(scaled(self.slides_ui.pane_width))
            .max_w(relative(0.6))
            .h_full()
            .flex_shrink_0()
            .min_h_0()
            .p(scaled(10.))
            .gap(scaled(6.))
            .border_l_1()
            .border_color(p.line)
            .bg(p.surface)
            .child(
                ui::row()
                    .child(
                        div()
                            .flex_1()
                            .text_size(scaled(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Animation Pane"),
                    )
                    .child(
                        button("slides-animation-close", "", p, ButtonVariant::Ghost)
                            .size(scaled(20.))
                            .p_0()
                            .child(ui::icon("x", p.ink, 16.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_ui.show_animation = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                button(
                    "slides-animation-play-all",
                    "▶ Play All",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(
                    cx.listener(|this, _, window, cx| {
                        this.preview_slide_animation(true, window, cx)
                    }),
                ),
            )
            .child(div().h(px(1.)).bg(p.line))
            .when(count == 0, |pane| {
                pane.child(ui::caption(
                    "Select an object on the slide and add an animation from the Animations tab.",
                    p,
                ))
            })
            .child(rows)
            .child(self.slides_pane_resize_handle(cx))
            .into_any_element()
    }
    fn slides_animation_advanced(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let (has_animation, painter, triggers) = match &self.engine {
            Engine::Slides(editor) => {
                let doc = editor.session.active();
                let has = doc.is_some_and(|d| {
                    d.current_slide().is_some_and(|s| {
                        s.animations
                            .iter()
                            .any(|a| d.selection.shapes.contains(&a.shape))
                    })
                });
                let mut choices = vec![(
                    "On Click of… (none)".into(),
                    "animation.timing",
                    json!({"trigger":null}),
                )];
                if let Some(doc) = doc {
                    choices.extend(doc.shapes().iter().map(|s| {
                        (
                            format!("On Click of {}", s.name),
                            "animation.timing",
                            json!({"trigger":s.id.0}),
                        )
                    }));
                }
                (has, editor.session.anim_painter.is_some(), choices)
            }
            _ => (false, false, Vec::new()),
        };
        let painter_enabled = self.slide_home_enabled("animation.painter");
        ui::row()
            .gap(scaled(4.))
            .child(
                self.show_start_button(
                    "slides-animation-pane",
                    "Animation Pane",
                    "animation-pane",
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.slides_ui.show_animation = !this.slides_ui.show_animation;
                    if this.slides_ui.show_animation {
                        this.slides_ui.format.pane = None;
                        this.slides_ui.show_comments = false;
                        this.slides_ui.show_selection = false;
                    }
                    cx.notify();
                })),
            )
            .child(if has_animation {
                self.slides_menu_button("Trigger", "trigger", triggers, p, cx)
                    .into_any_element()
            } else {
                self.disabled_slide_button("Trigger", "trigger", p)
                    .into_any_element()
            })
            .child(
                self.show_start_button(
                    "slides-animation-painter",
                    "Animation Painter",
                    "animation-painter",
                    p,
                )
                .opacity(if painter_enabled { 1. } else { 0.4 })
                .when(painter, |b| b.bg(p.accent.opacity(0.12)))
                .tooltip(move |_, cx| {
                    ui::tooltip("Animation Painter (double-click to keep it on)", p, cx)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        if !painter_enabled {
                            return;
                        }
                        if event.click_count > 1 {
                            this.command("animation.painter", json!({"sticky":true}), cx);
                        } else if painter {
                            if let Engine::Slides(editor) = &mut this.engine {
                                editor.session.anim_painter = None;
                            }
                            cx.notify();
                        } else {
                            this.command("animation.painter", json!({}), cx);
                        }
                    }),
                ),
            )
    }
}
