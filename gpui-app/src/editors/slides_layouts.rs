// Original four-column slide layout gallery, rendered by the retained engine.
struct SlideLayouts {
    command: &'static str,
    doc: Arc<deckcraft_engine::model::Presentation>,
    images: HashMap<usize, Arc<RenderImage>>,
    visible: std::ops::Range<usize>,
    failed: std::collections::HashSet<usize>,
}
impl EditorView {
    fn open_slide_layouts(&mut self, command: &'static str, cx: &mut Context<Self>) {
        let Engine::Slides(e) = &self.engine else {
            return;
        };
        let Some(active) = e.session.active() else {
            return;
        };
        self.slides_ui.layouts = Some(SlideLayouts {
            command,
            doc: active.doc.clone(),
            images: HashMap::new(),
            visible: 0..12,
            failed: Default::default(),
        });
        self.slides_ui.menu = None;
        self.refresh_slide_layouts(cx);
        cx.notify();
    }
    fn refresh_slide_layouts(&mut self, cx: &mut Context<Self>) {
        let Some(layouts) = &mut self.slides_ui.layouts else {
            return;
        };
        if self.slides_ui.layout_busy {
            return;
        }
        let count = layouts.doc.masters.first().map_or(0, |m| m.layouts.len());
        let range = layouts.visible.start.min(count)..layouts.visible.end.min(count);
        layouts.images.retain(|index, _| range.contains(index));
        layouts.failed.retain(|index| range.contains(index));
        let missing = range
            .filter(|index| !layouts.images.contains_key(index) && !layouts.failed.contains(index))
            .take(16)
            .collect::<Vec<_>>();
        if missing.is_empty() {
            return;
        }
        self.slides_ui.layout_busy = true;
        let doc = layouts.doc.clone();
        let identity = doc.clone();
        let task = cx.background_executor().spawn(async move {
            missing
                .into_iter()
                .map(|index| {
                    let opts = deckcraft_engine::render::RenderOpts {
                        scale: 192. / doc.slide_size.width.max(1.),
                        edit: true,
                        size: Some((192, 108)),
                        ..Default::default()
                    };
                    let rendered =
                        deckcraft_engine::render::render_layout(&doc, 0, Some(index), &opts);
                    let mut pixels = rendered.to_straight();
                    for pixel in pixels.chunks_exact_mut(4) {
                        pixel.swap(0, 2);
                    }
                    (
                        index,
                        image::RgbaImage::from_raw(rendered.width, rendered.height, pixels).map(
                            |pixels| Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                        ),
                    )
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let images = task.await;
            let _ = this.update(cx, |this, cx| {
                this.slides_ui.layout_busy = false;
                if let Some(layouts) = &mut this.slides_ui.layouts {
                    if Arc::ptr_eq(&identity, &layouts.doc) {
                        for (index, image) in images {
                            if let Some(image) = image {
                                layouts.images.insert(index, image);
                            } else {
                                layouts.failed.insert(index);
                            }
                        }
                    }
                    this.refresh_slide_layouts(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn slide_new_split(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        ui::column()
            .gap_0()
            .flex_shrink_0()
            .child(
                self.show_start_button("slides-new-slide", "New Slide", "new-slide", p)
                    .h(scaled(50.))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.command("slide.new", json!({}), cx)),
                    ),
            )
            .child(
                button("slides-new-layouts", "▾", p, ButtonVariant::Ghost)
                    .w(scaled(86.))
                    .h(scaled(12.))
                    .p_0()
                    .tooltip(move |_, cx| ui::tooltip("Choose a slide layout", p, cx))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.open_slide_layouts("slide.new", cx)),
                    ),
            )
    }
    fn slides_home_group(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        ui::row()
            .flex_shrink_0()
            .pr(scaled(12.))
            .border_r_1()
            .border_color(p.line)
            .child(self.slide_new_split(p, cx))
            .child(
                ui::column()
                    .gap_0()
                    .child(
                        button("slides-layout", "Layout ▾", p, ButtonVariant::Ghost)
                            .h(scaled(21.))
                            .justify_start()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_slide_layouts("slide.layout", cx)
                            })),
                    )
                    .child(
                        button("slides-reset", "Reset", p, ButtonVariant::Ghost)
                            .h(scaled(21.))
                            .justify_start()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.command("slide.reset", json!({}), cx)
                            })),
                    )
                    .child(
                        button("slides-section", "Section ▾", p, ButtonVariant::Ghost)
                            .h(scaled(21.))
                            .justify_start()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_ui.menu = Some(SlideMenu {
                                    title: "Section",
                                    choices: vec![
                                        ("Add Section".into(), "section.add", json!({})),
                                        (
                                            "Remove All Sections".into(),
                                            "section.removeAll",
                                            json!({}),
                                        ),
                                    ],
                                });
                                cx.notify();
                            })),
                    ),
            )
    }
    fn slides_layout_picker(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let layouts = self.slides_ui.layouts.as_ref()?;
        let choices = layouts
            .doc
            .masters
            .first()
            .map(|m| {
                m.layouts
                    .iter()
                    .map(|l| (l.name.clone(), l.id))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let command = layouts.command;
        let images = layouts.images.clone();
        let owner = cx.weak_entity();
        let width = (f32::from(window.viewport_size().width) - 32.).clamp(160., 525.);
        let columns = if width < 400. { 2 } else { 4 };
        let row_count = choices.len().div_ceil(columns);
        let height = (f32::from(window.viewport_size().height) - 300.).clamp(90., 360.);
        let rows = uniform_list(
            "slide-layout-grid",
            row_count,
            move |range: std::ops::Range<usize>, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if let Some(layouts) = &mut this.slides_ui.layouts {
                        let visible = range.start * columns..range.end * columns;
                        if layouts.visible != visible {
                            layouts.visible = visible;
                            this.refresh_slide_layouts(cx);
                        }
                    }
                });
                range
                    .map(|row| {
                        let mut line = ui::row().gap(scaled(6.)).h(scaled(76.));
                        for index in row * columns..((row + 1) * columns).min(choices.len()) {
                            let (name, id) = &choices[index];
                            let id = *id;
                            let owner = owner.clone();
                            let image = images.get(&index).cloned();
                            line = line.child(
                                button(("slide-layout-choice", index), "", p, ButtonVariant::Ghost)
                                    .w(scaled(96.))
                                    .h(scaled(72.))
                                    .p_0()
                                    .flex_col()
                                    .gap(scaled(2.))
                                    .child(
                                        div()
                                            .w(scaled(96.))
                                            .h(scaled(54.))
                                            .border_1()
                                            .border_color(p.line)
                                            .child(
                                                canvas(
                                                    |_, _, _| (),
                                                    move |bounds, _, window, _| {
                                                        if let Some(image) = image {
                                                            let fit = ObjectFit::Contain
                                                                .get_bounds(bounds, image.size(0));
                                                            let _ = window.paint_image(
                                                                fit,
                                                                Default::default(),
                                                                image,
                                                                0,
                                                                false,
                                                            );
                                                        }
                                                    },
                                                )
                                                .size_full(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .text_size(scaled(10.5))
                                            .truncate()
                                            .child(name.clone()),
                                    )
                                    .on_click(move |_, window, cx| {
                                        let _ = owner.update(cx, |this, cx| {
                                            this.slides_ui.layouts = None;
                                            window.focus(&this.writer_focus);
                                            this.command(command, json!({"layout":id.0}), cx);
                                        });
                                    }),
                            );
                        }
                        line
                    })
                    .collect::<Vec<_>>()
            },
        )
        .w_full()
        .h(px((row_count as f32 * f32::from(scaled(76.))).min(height)));
        let mut content = ui::column().gap(scaled(6.)).child(rows);
        if command == "slide.new" {
            content = content
                .child(
                    button(
                        "slides-duplicate-selected",
                        "Duplicate Selected Slides",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.layouts = None;
                        this.command("slide.duplicate", json!({}), cx);
                    })),
                )
                .child(
                    button(
                        "slides-from-outline",
                        "Slides from Outline…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.slides_ui.layouts = None;
                        this.open_slide_dialog(SlideDialogKind::Outline, window, cx);
                    })),
                )
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.slides_ui.layouts = None;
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
                        .p(scaled(8.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_md()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(content),
                )
                .into_any_element(),
        )
    }
}
