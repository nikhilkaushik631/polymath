// Original Slides View ribbon, sorter, outline and notes-page controls.
// Source: slides/crates/ui-egui/src/{ribbon,sorter,canvas}.rs (MIT OR Apache-2.0).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum SlidesViewMode {
    #[default]
    Normal,
    Outline,
    Sorter,
    NotesPage,
}
struct OutlineDraft {
    input: Entity<TextInput>,
    dirty: bool,
    original: String,
    _subscriptions: Vec<Subscription>,
}
pub(super) struct SlidesViewState {
    mode: SlidesViewMode,
    ruler: bool,
    grid: bool,
    guides: bool,
    pub(super) grayscale: bool,
    zoom: Option<f32>,
    zoom_menu: bool,
    sorter_zoom: f32,
    sorter_drag: Option<(usize, Point<Pixels>)>,
    sorter_drop: Option<usize>,
    sorter_rects: HashMap<usize, Bounds<Pixels>>,
    outline: HashMap<(u32, u32), OutlineDraft>,
    outline_width: f32,
    outline_drag: Option<(f32, f32)>,
    master_images: HashMap<usize, Arc<RenderImage>>,
    master_snapshot: Option<Arc<deckcraft_engine::model::Presentation>>,
    master_visible: std::ops::Range<usize>,
    master_busy: bool,
}
impl Default for SlidesViewState {
    fn default() -> Self {
        Self {
            mode: SlidesViewMode::Normal,
            ruler: false,
            grid: false,
            guides: false,
            grayscale: false,
            zoom: None,
            zoom_menu: false,
            sorter_zoom: 1.0,
            sorter_drag: None,
            sorter_drop: None,
            sorter_rects: HashMap::new(),
            outline: HashMap::new(),
            outline_width: 240.,
            outline_drag: None,
            master_images: HashMap::new(),
            master_snapshot: None,
            master_visible: 0..8,
            master_busy: false,
        }
    }
}
impl SlidesViewState {
    pub(super) fn dirty(&self) -> bool {
        self.outline.values().any(|draft| draft.dirty)
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<EditorView>) {
        for draft in self.outline.values() {
            draft.input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}
impl EditorView {
    fn set_slides_view(&mut self, mode: SlidesViewMode, cx: &mut Context<Self>) {
        if !self.flush_slides_view(cx) || !self.flush_slides_notes(cx) {
            return;
        }
        if let Engine::Slides(editor) = &self.engine {
            if editor
                .session
                .active()
                .is_some_and(|state| state.selection.target != deckcraft_engine::Target::Slides)
            {
                self.command("view.closeMaster", json!({}), cx);
                self.slides_tab = 9;
            }
        }
        self.slides_ui.notes.update(cx, |input, cx| {
            input.set_dark(self.dark && mode != SlidesViewMode::NotesPage, cx)
        });
        self.slides_ui.view.mode = mode;
        self.slides_ui.view.sorter_drag = None;
        self.slides_ui.view.sorter_drop = None;
        self.slides_ui.view.zoom_menu = false;
        cx.notify();
    }
    fn slides_view_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut row = ui::row().gap(scaled(8.));
        for (id, label, icon, mode) in [
            (
                "view-normal",
                "Normal",
                "view-normal",
                SlidesViewMode::Normal,
            ),
            (
                "view-outline",
                "Outline View",
                "view-outline",
                SlidesViewMode::Outline,
            ),
            (
                "view-sorter",
                "Slide Sorter",
                "view-sorter",
                SlidesViewMode::Sorter,
            ),
            (
                "view-notes-page",
                "Notes Page",
                "view-notes-page",
                SlidesViewMode::NotesPage,
            ),
        ] {
            row = row.child(
                self.show_start_button(id, label, icon, p)
                    .when(self.slides_ui.view.mode == mode, |b| {
                        b.bg(p.accent.opacity(0.12))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.set_slides_view(mode, cx))),
            );
        }
        row = row.child(
            self.show_start_button("slides-reading-view", "Reading View", "view-reading", p)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_slides_show(true, true, window, cx)
                })),
        );
        let master = matches!(&self.engine,Engine::Slides(e) if e.session.active().is_some_and(|s|s.selection.target!=deckcraft_engine::Target::Slides));
        row = row.child(
            ui::row()
                .border_l_1()
                .border_color(p.line)
                .pl(scaled(8.))
                .child(
                    self.show_start_button(
                        "view-slide-master",
                        if master {
                            "Close Master View"
                        } else {
                            "Slide Master"
                        },
                        "slide-master",
                        p,
                    )
                    .when(master, |b| b.bg(p.accent.opacity(0.12)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.flush_slides_view(cx) && this.flush_slides_notes(cx) {
                            this.slides_ui.view.mode = SlidesViewMode::Normal;
                            this.command(
                                if master {
                                    "view.closeMaster"
                                } else {
                                    "view.slideMaster"
                                },
                                json!({}),
                                cx,
                            );
                            this.slides_tab = if master { 9 } else { 10 };
                        }
                    })),
                )
                .child(self.disabled_slide_button("Handout Master", "handout-master", p))
                .child(self.disabled_slide_button("Notes Master", "notes-master", p)),
        );
        let mut toggles = ui::column().gap(scaled(1.));
        for (id, label, on) in [
            ("ruler", "Ruler", self.slides_ui.view.ruler),
            ("grid", "Gridlines", self.slides_ui.view.grid),
            ("guides", "Guides", self.slides_ui.view.guides),
        ] {
            toggles = toggles.child(
                button(id, "", p, ButtonVariant::Ghost)
                    .h(scaled(23.))
                    .justify_start()
                    .child(slides_icon(if on { "check" } else { "square" }, p.ink, 13.))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match id {
                            "ruler" => this.slides_ui.view.ruler = !on,
                            "grid" => this.slides_ui.view.grid = !on,
                            _ => this.slides_ui.view.guides = !on,
                        };
                        cx.notify();
                    })),
            );
        }
        row = row
            .child(toggles)
            .child(
                self.show_start_button("view-notes", "Notes", "notes", p)
                    .when(self.slides_ui.show_notes, |b| b.bg(p.accent.opacity(0.12)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.show_notes = !this.slides_ui.show_notes;
                        cx.notify();
                    })),
            )
            .child(
                self.show_start_button("view-zoom", "Zoom", "zoom-glass", p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.view.zoom_menu = !this.slides_ui.view.zoom_menu;
                        cx.notify();
                    })),
            )
            .child(
                self.show_start_button("view-fit", "Fit to Window", "fit-to-window", p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.view.zoom = None;
                        cx.notify();
                    })),
            )
            .child(
                self.show_start_button("view-grayscale", "Grayscale", "grayscale", p)
                    .when(self.slides_ui.view.grayscale, |b| {
                        b.bg(p.accent.opacity(0.12))
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.view.grayscale = !this.slides_ui.view.grayscale;
                        this.render_document(cx);
                        cx.notify();
                    })),
            )
            .child(
                self.show_start_button("view-dark", "Dark Mode", "palette", p)
                    .when(self.dark, |b| b.bg(p.accent.opacity(0.12)))
                    .on_click(cx.listener(|this, _, _, cx| this.set_dark(!this.dark, cx))),
            );
        row
    }
    fn slides_zoom_popup(&self, p: Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.slides_ui.view.zoom_menu {
            return None;
        }
        let mut menu = ui::column()
            .absolute()
            .top(scaled(150.))
            .right(scaled(16.))
            .w(scaled(160.))
            .p(scaled(6.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .shadow_md()
            .occlude();
        for pct in [400, 200, 150, 100, 75, 66, 50, 33] {
            menu = menu.child(
                button(
                    ("slide-zoom-percent", pct as usize),
                    format!("{pct}%"),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.slides_ui.view.zoom = Some(pct as f32 / 100.);
                    this.slides_ui.view.zoom_menu = false;
                    cx.notify();
                })),
            );
        }
        Some(menu.into_any_element())
    }
    pub(super) fn flush_slides_view(&mut self, cx: &mut Context<Self>) -> bool {
        let keys = self
            .slides_ui
            .view
            .outline
            .iter()
            .filter_map(|(key, value)| value.dirty.then_some(*key))
            .collect::<Vec<_>>();
        for key in keys {
            if !self.commit_slide_outline(key, cx) {
                return false;
            }
        }
        true
    }
    fn commit_slide_outline(&mut self, key: (u32, u32), cx: &mut Context<Self>) -> bool {
        let Some(draft) = self.slides_ui.view.outline.get(&key) else {
            return true;
        };
        if !draft.dirty {
            return true;
        }
        let text = draft.input.read(cx).text().to_owned();
        let Engine::Slides(editor) = &mut self.engine else {
            return false;
        };
        let Some(index) = editor
            .session
            .active()
            .and_then(|s| s.doc.slides.iter().position(|slide| slide.id.0 == key.0))
        else {
            self.status =
                "The outline's slide no longer exists; copy its text before closing.".into();
            cx.notify();
            return false;
        };
        let result = editor
            .command("slide.go", json!({"index":index}))
            .and_then(|_| editor.command("text.set", json!({"id":key.1,"text":text})));
        match result {
            Ok(_) => {
                if let Some(draft) = self.slides_ui.view.outline.get_mut(&key) {
                    draft.dirty = false;
                    draft.original = text;
                }
                self.render_document(cx);
                cx.notify();
                true
            }
            Err(error) => {
                self.status = error.to_string();
                cx.notify();
                false
            }
        }
    }
}
impl EditorView {
    fn slide_outline_input(
        &mut self,
        key: (u32, u32),
        text: String,
        multiline: bool,
        cx: &mut Context<Self>,
    ) -> Entity<TextInput> {
        if let Some(draft) = self.slides_ui.view.outline.get_mut(&key) {
            if !draft.dirty && draft.original != text {
                draft.original = text.clone();
                draft.input.update(cx, |input, cx| {
                    input.clear_history();
                    input.set_text(&text, cx);
                });
            }
            return draft.input.clone();
        }
        let dark = self.dark;
        let input = cx.new(|cx| {
            let mut input = TextInput::new(&text, dark, cx);
            input.set_multiline(multiline, cx);
            input
        });
        let subscriptions = vec![
            cx.subscribe(
                &input,
                move |this, _, _: &crate::editors::input::Changed, cx| {
                    if let Some(draft) = this.slides_ui.view.outline.get_mut(&key) {
                        draft.dirty = true;
                    }
                    cx.notify();
                },
            ),
            cx.subscribe(
                &input,
                move |this, _, _: &crate::editors::input::Blurred, cx| {
                    this.commit_slide_outline(key, cx);
                },
            ),
            cx.subscribe(&input, move |this, _, _: &Submitted, cx| {
                this.commit_slide_outline(key, cx);
            }),
        ];
        self.slides_ui.view.outline.insert(
            key,
            OutlineDraft {
                input: input.clone(),
                dirty: false,
                original: text,
                _subscriptions: subscriptions,
            },
        );
        input
    }
    fn slides_outline_pane(
        &mut self,
        doc: &deckcraft_engine::model::Presentation,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.slides_ui.view.mode != SlidesViewMode::Outline {
            return None;
        }
        let current = match &self.engine {
            Engine::Slides(editor) => editor.session.active().map(|state| state.selection.slide),
            _ => None,
        };
        let mut pane = ui::column()
            .id("slides-outline")
            .w_full()
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .p(scaled(10.))
            .bg(p.surface)
            .border_r_1()
            .border_color(p.line);
        for (index, slide) in doc.slides.iter().enumerate() {
            let mut group = ui::column()
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .gap(scaled(4.))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    let changed = matches!(&this.engine, Engine::Slides(editor) if editor.session.active().is_some_and(|state| state.selection.slide != index));
                    if changed && this.flush_slides_view(cx) && this.flush_slides_notes(cx) {
                        this.command("slide.go", json!({"index":index}), cx);
                    }
                }));
            if let Some(shape) = slide
                .shapes
                .iter()
                .find(|shape| shape.ph_type().is_some_and(|kind| kind.is_title()))
            {
                let input =
                    self.slide_outline_input((slide.id.0, shape.id.0), slide.title(), false, cx);
                group = group.child(
                    ui::row()
                        .w_full()
                        .min_w_0()
                        .child(ui::caption((index + 1).to_string(), p).flex_shrink_0())
                        .child(
                            div()
                                .w(scaled(14.))
                                .h(scaled(10.))
                                .mx(scaled(5.))
                                .flex_shrink_0()
                                .border_1()
                                .rounded(px(1.))
                                .border_color(if current == Some(index) {
                                    p.accent
                                } else {
                                    p.muted
                                }),
                        )
                        .child(div().min_w_0().flex_1().child(input)),
                );
            } else {
                group = group.child(
                    button(
                        ("outline-slide", index),
                        format!("{}  {}", index + 1, slide.title()),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("slide.go", json!({"index":index}), cx)
                    })),
                );
            }
            for shape in slide
                .shapes
                .iter()
                .filter(|shape| !shape.ph_type().is_some_and(|kind| kind.is_title()))
            {
                let Some(body) = shape.text.as_ref().filter(|body| !body.is_empty()) else {
                    continue;
                };
                let text = body
                    .paragraphs
                    .iter()
                    .map(|para| format!("{}{}", "\t".repeat(para.level as usize), para.text()))
                    .collect::<Vec<_>>()
                    .join("\n");
                let input = self.slide_outline_input((slide.id.0, shape.id.0), text, true, cx);
                group = group.child(
                    div()
                        .pl(scaled(24.))
                        .w_full()
                        .min_w_0()
                        .h(px(
                            (body.paragraphs.len().max(1) as f32 * 30. + 8.).clamp(60., 188.)
                        ))
                        .child(input),
                );
            }
            pane = pane.child(group);
        }
        let owner = cx.weak_entity();
        Some(
            div()
                .relative()
                .w(scaled(self.slides_ui.view.outline_width))
                .h_full()
                .flex_shrink_0()
                .child(pane)
                .child(
                    div()
                        .id("outline-divider")
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .w(scaled(5.))
                        .cursor_col_resize()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                this.slides_ui.view.outline_drag = Some((
                                    f32::from(event.position.x),
                                    this.slides_ui.view.outline_width,
                                ));
                                cx.stop_propagation();
                            }),
                        ),
                )
                .child(
                    canvas(
                        |_, _, _| (),
                        move |_, (), window, _| {
                            let moved = owner.clone();
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                                if phase != DispatchPhase::Capture {
                                    return;
                                }
                                let _ = moved.update(cx, |this, cx| {
                                    if let Some((start, width)) = this.slides_ui.view.outline_drag {
                                        this.slides_ui.view.outline_width = (width
                                            + (f32::from(event.position.x) - start)
                                                / f32::from(scaled(1.)))
                                        .clamp(160., 520.);
                                        cx.notify();
                                    }
                                });
                            });
                            let released = owner.clone();
                            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                if phase != DispatchPhase::Capture
                                    || event.button != MouseButton::Left
                                {
                                    return;
                                }
                                let _ = released.update(cx, |this, cx| {
                                    if this.slides_ui.view.outline_drag.take().is_some() {
                                        cx.notify();
                                    }
                                });
                            });
                        },
                    )
                    .absolute()
                    .size_full(),
                )
                .into_any_element(),
        )
    }
    fn slides_special_body(
        &mut self,
        doc: &deckcraft_engine::model::Presentation,
        current: usize,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        match self.slides_ui.view.mode {
            SlidesViewMode::Sorter => Some(self.slides_sorter(doc, current, p, window, cx)),
            SlidesViewMode::NotesPage => {
                self.slides_ui
                    .notes
                    .update(cx, |input, cx| input.set_dark(false, cx));
                let height =
                    (f32::from(window.viewport_size().height) - f32::from(scaled(250.))).max(240.);
                let width = height * 8.5 / 11.;
                let image = self.slides_ui.thumbnails.get(&current).cloned();
                self.slides_ui.visible_thumbnails = current..current + 1;
                Some(
                    div()
                        .flex_1()
                        .min_h_0()
                        .h_full()
                        .bg(p.canvas)
                        .flex()
                        .justify_center()
                        .items_center()
                        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                            let command = match event.keystroke.key.as_str() {
                                "pagedown" => "slide.next",
                                "pageup" => "slide.previous",
                                _ => return,
                            };
                            if this.flush_slides_notes(cx) {
                                this.command(command, json!({}), cx);
                            }
                            cx.stop_propagation();
                        }))
                        .child(
                            ui::column()
                                .w(px(width))
                                .h(px(height))
                                .p(px(width * 0.11))
                                .gap(scaled(20.))
                                .bg(white())
                                .shadow_md()
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(width * 0.78 * doc.slide_size.height as f32
                                            / doc.slide_size.width.max(1.) as f32))
                                        .flex_shrink_0()
                                        .border_1()
                                        .border_color(p.line)
                                        .child(
                                            canvas(
                                                |_, _, _| (),
                                                move |bounds, (), window, _| {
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
                                        .min_w_0()
                                        .flex_1()
                                        .min_h_0()
                                        .child(self.slides_ui.notes.clone()),
                                ),
                        )
                        .into_any_element(),
                )
            }
            _ => None,
        }
    }
    fn slides_sorter(
        &mut self,
        doc: &deckcraft_engine::model::Presentation,
        current: usize,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let zoom = self.slides_ui.view.sorter_zoom.clamp(0.5, 3.);
        let tile = scaled(200. * zoom);
        let gap = scaled(36.);
        let columns = ((f32::from(window.viewport_size().width) - 220.) / f32::from(tile + gap))
            .floor()
            .max(1.) as usize;
        let rows = doc.slides.len().div_ceil(columns);
        let height = tile * (doc.slide_size.height / doc.slide_size.width.max(1.)) as f32;
        let slides = doc.slides.clone();
        let multi = match &self.engine {
            Engine::Slides(editor) => editor
                .session
                .active()
                .map(|state| state.selection.slides.clone())
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let thumbnails = self.slides_ui.thumbnails.clone();
        let owner = cx.weak_entity();
        let list = uniform_list(
            "slides-sorter",
            rows,
            move |range: std::ops::Range<usize>, _, cx| {
                let visible = range.start * columns..(range.end * columns).min(slides.len());
                let _ = owner.update(cx, |this, cx| {
                    this.slides_ui.view.sorter_rects.clear();
                    if this.slides_ui.visible_thumbnails != visible {
                        this.slides_ui.visible_thumbnails = visible;
                        cx.notify();
                    }
                });
                range
                    .map(|row| {
                        let mut line = ui::row()
                            .h(height + gap)
                            .gap(gap)
                            .px(scaled(24.))
                            .py(scaled(8.));
                        for index in row * columns..((row + 1) * columns).min(slides.len()) {
                            let image = thumbnails.get(&index).cloned();
                            let down = owner.clone();
                            let measured = owner.clone();
                            let menu_owner = owner.clone();
                            let slide_id = slides[index].id.0;
                            let transition = slides[index]
                                .transition
                                .as_ref()
                                .filter(|t| t.kind != "none")
                                .map(|t| format!("★ {}", t.kind))
                                .unwrap_or_default();
                            line = line.child(
                                ui::column()
                                    .id(("sorter-slide", index))
                                    .w(tile)
                                    .flex_shrink_0()
                                    .gap(scaled(4.))
                                    .cursor_pointer()
                                    .child(
                                        div()
                                            .w(tile)
                                            .h(height)
                                            .border_2()
                                            .border_color(
                                                if index == current
                                                    || multi.contains(&slides[index].id)
                                                {
                                                    p.accent
                                                } else {
                                                    p.line
                                                },
                                            )
                                            .bg(white())
                                            .child(
                                                canvas(
                                                    move |bounds, _, cx| {
                                                        let _ = measured.update(cx, |this, _| {
                                                            this.slides_ui
                                                                .view
                                                                .sorter_rects
                                                                .insert(index, bounds);
                                                        });
                                                    },
                                                    move |bounds, (), window, _| {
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
                                        ui::row()
                                            .justify_between()
                                            .child(ui::caption((index + 1).to_string(), p))
                                            .child(ui::caption(transition, p)),
                                    )
                                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                        let _ = down.update(cx, |this, cx| {
                                            if !this.flush_slides_view(cx)
                                                || !this.flush_slides_notes(cx)
                                            {
                                                return;
                                            }
                                            window.focus(&this.writer_focus);
                                            this.slides_ui.view.sorter_drag =
                                                Some((index, event.position));
                                            this.slides_ui.view.sorter_drop = None;
                                            if event.modifiers.platform || event.modifiers.control {
                                                this.command(
                                                    "slide.selectSlides",
                                                    json!({"ids":[slide_id],"add":true}),
                                                    cx,
                                                );
                                            } else {
                                                this.command(
                                                    "slide.go",
                                                    json!({"index":index}),
                                                    cx,
                                                );
                                            }
                                            if event.click_count >= 2 {
                                                this.set_slides_view(SlidesViewMode::Normal, cx);
                                            }
                                        });
                                    })
                                    .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                                        let _ = menu_owner.update(cx, |this, cx| {
                                            this.slide_sorter_menu(index, cx)
                                        });
                                        cx.stop_propagation();
                                    }),
                            );
                        }
                        line
                    })
                    .collect::<Vec<_>>()
            },
        )
        .flex_1()
        .h_full()
        .min_h_0()
        .w_full()
        .bg(p.canvas)
        .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
            if event.modifiers.platform || event.modifiers.control {
                let delta = f32::from(event.delta.pixel_delta(px(20.)).y);
                this.slides_ui.view.sorter_zoom =
                    (this.slides_ui.view.sorter_zoom * (delta * 0.005).exp()).clamp(0.5, 3.);
                cx.stop_propagation();
                cx.notify();
            }
        }));
        let owner = cx.weak_entity();
        let count = doc.slides.len();
        div()
            .relative()
            .flex_1()
            .h_full()
            .min_h_0()
            .w_full()
            .child(list)
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, cx| {
                        let _ = owner.update(cx, |this, _| {
                            if let Some(to) = this.slides_ui.view.sorter_drop {
                                let rect =
                                    this.slides_ui.view.sorter_rects.get(&to).or_else(|| {
                                        this.slides_ui
                                            .view
                                            .sorter_rects
                                            .get(&count.saturating_sub(1))
                                    });
                                if let Some(rect) = rect {
                                    let x = if to >= count {
                                        rect.right() + scaled(8.)
                                    } else {
                                        rect.left() - scaled(8.)
                                    };
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(x, rect.top()),
                                            size(scaled(3.), rect.size.height),
                                        ),
                                        p.accent,
                                    ));
                                }
                            }
                        });
                        let moved = owner.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            let _ = moved.update(cx, |this, cx| {
                                let Some((_, start)) = this.slides_ui.view.sorter_drag else {
                                    return;
                                };
                                if (event.position.x - start.x).abs()
                                    + (event.position.y - start.y).abs()
                                    < scaled(3.)
                                {
                                    return;
                                }
                                let to = this
                                    .slides_ui
                                    .view
                                    .sorter_rects
                                    .iter()
                                    .find(|(_, bounds)| bounds.contains(&event.position))
                                    .map(|(index, bounds)| {
                                        index + usize::from(event.position.x > bounds.center().x)
                                    })
                                    .unwrap_or(count);
                                if this.slides_ui.view.sorter_drop != Some(to) {
                                    this.slides_ui.view.sorter_drop = Some(to);
                                    cx.notify();
                                }
                            });
                        });
                        let released = owner.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture || event.button != MouseButton::Left
                            {
                                return;
                            }
                            let _ = released.update(cx, |this, cx| {
                                let drag = this.slides_ui.view.sorter_drag.take();
                                let edge = this.slides_ui.view.sorter_drop.take();
                                if let (Some((from, _)), Some(edge)) = (drag, edge) {
                                    if let Some(to) = sorter_destination(from, edge) {
                                        this.command(
                                            "slide.move",
                                            json!({"from":from,"to":to}),
                                            cx,
                                        );
                                    }
                                    cx.notify();
                                }
                            });
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}
fn sorter_destination(from: usize, edge: usize) -> Option<usize> {
    if edge == from || edge == from + 1 {
        None
    } else {
        Some(if edge > from { edge - 1 } else { edge })
    }
}
#[derive(Clone, Copy)]
struct SlidesGuideOptions {
    ruler: bool,
    grid: bool,
    guides: bool,
}
impl EditorView {
    fn slides_guide_options(&self) -> SlidesGuideOptions {
        let v = &self.slides_ui.view;
        SlidesGuideOptions {
            ruler: v.ruler,
            grid: v.grid,
            guides: v.guides,
        }
    }
    fn step_slides_zoom(&mut self, up: bool, cx: &mut Context<Self>) {
        let current = if self.slides_ui.view.mode == SlidesViewMode::Sorter {
            self.slides_ui.view.sorter_zoom
        } else {
            self.slides_ui.view.zoom.unwrap_or(self.slides_zoom)
        };
        let steps = [0.1, 0.25, 0.33, 0.5, 0.66, 0.75, 1., 1.25, 1.5, 2., 3., 4.];
        let zoom = if up {
            steps
                .into_iter()
                .find(|z| *z > current + 0.01)
                .unwrap_or(4.)
        } else {
            steps
                .into_iter()
                .rev()
                .find(|z| *z < current - 0.01)
                .unwrap_or(0.1)
        };
        if self.slides_ui.view.mode == SlidesViewMode::Sorter {
            self.slides_ui.view.sorter_zoom = zoom.clamp(0.5, 3.);
        } else {
            self.slides_ui.view.zoom = Some(zoom);
        }
        cx.notify();
    }
    fn slides_view_scale(&self) -> Option<f32> {
        self.slides_ui.view.zoom
    }
    fn slides_view_hide_thumbnails(&self) -> bool {
        self.slides_ui.view.mode != SlidesViewMode::Normal
    }
}
fn slides_fit(
    bounds: Bounds<Pixels>,
    image_size: gpui::Size<gpui::DevicePixels>,
    width: f64,
    height: f64,
    zoom: Option<f32>,
) -> Bounds<Pixels> {
    let Some(zoom) = zoom else {
        return ObjectFit::Contain.get_bounds(bounds, image_size);
    };
    let size = size(scaled(width as f32 * zoom), scaled(height as f32 * zoom));
    Bounds::new(
        bounds.center() - point(size.width / 2., size.height / 2.),
        size,
    )
}
fn slides_paint_guides(
    options: SlidesGuideOptions,
    fit: Bounds<Pixels>,
    available: Bounds<Pixels>,
    slide_width: f32,
    p: Palette,
    window: &mut Window,
    cx: &mut App,
) {
    let scale = f32::from(fit.size.width) / slide_width.max(1.);
    let line = |a, b, color, window: &mut Window| {
        let mut path = PathBuilder::stroke(px(0.7));
        path.move_to(a);
        path.line_to(b);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    if options.grid {
        let step = 36. * scale;
        if step > 1. {
            for index in 1..((f32::from(fit.size.width) / step).ceil() as usize).min(2000) {
                let x = fit.left() + px(index as f32 * step);
                line(
                    point(x, fit.top()),
                    point(x, fit.bottom()),
                    gpui::black().opacity(0.16),
                    window,
                );
            }
            for index in 1..((f32::from(fit.size.height) / step).ceil() as usize).min(2000) {
                let y = fit.top() + px(index as f32 * step);
                line(
                    point(fit.left(), y),
                    point(fit.right(), y),
                    gpui::black().opacity(0.16),
                    window,
                );
            }
        }
    }
    if options.guides {
        line(
            point(fit.center().x, fit.top()),
            point(fit.center().x, fit.bottom()),
            rgb(0x787878).into(),
            window,
        );
        line(
            point(fit.left(), fit.center().y),
            point(fit.right(), fit.center().y),
            rgb(0x787878).into(),
            window,
        );
    }
    if options.ruler {
        let top = Bounds::new(
            point(available.left(), available.top() - scaled(18.)),
            size(available.size.width, scaled(16.)),
        );
        let left = Bounds::new(
            point(available.left() - scaled(18.), available.top()),
            size(scaled(16.), available.size.height),
        );
        window.paint_quad(fill(top, p.surface));
        window.paint_quad(fill(left, p.surface));
        let step = 18. * scale;
        if step <= 1. {
            return;
        }
        for horizontal in [true, false] {
            let extent = if horizontal {
                f32::from(fit.size.width)
            } else {
                f32::from(fit.size.height)
            };
            for tick in 0..((extent / step).ceil() as usize).min(2000) {
                let coordinate = if horizontal {
                    fit.left() + px(tick as f32 * step)
                } else {
                    fit.top() + px(tick as f32 * step)
                };
                let len = scaled(if tick % 4 == 0 {
                    8.
                } else if tick % 2 == 0 {
                    5.
                } else {
                    3.
                });
                let (a, b) = if horizontal {
                    (
                        point(coordinate, top.bottom() - len),
                        point(coordinate, top.bottom()),
                    )
                } else {
                    (
                        point(left.right() - len, coordinate),
                        point(left.right(), coordinate),
                    )
                };
                line(a, b, p.muted, window);
                if tick % 4 == 0 {
                    let text = (tick / 4).to_string();
                    let run = TextRun {
                        len: text.len(),
                        font: font("Inter"),
                        color: p.muted,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped =
                        window
                            .text_system()
                            .shape_line(text.into(), scaled(8.), &[run], None);
                    let at = if horizontal {
                        point(coordinate + px(2.), top.top())
                    } else {
                        point(left.left() + px(1.), coordinate + px(2.))
                    };
                    let _ = shaped.paint(at, scaled(11.), window, cx);
                }
            }
        }
    }
}
impl EditorView {
    fn request_master_thumbnails(
        &mut self,
        doc: Arc<deckcraft_engine::model::Presentation>,
        targets: Vec<(usize, Option<usize>)>,
        cx: &mut Context<Self>,
    ) {
        if self.slides_ui.view.master_busy {
            return;
        }
        let same = self
            .slides_ui
            .view
            .master_snapshot
            .as_ref()
            .is_some_and(|snapshot| Arc::ptr_eq(snapshot, &doc));
        if !same {
            self.slides_ui.view.master_images.clear();
        }
        let range = self.slides_ui.view.master_visible.clone();
        let wanted = (range.start..range.end.min(targets.len()))
            .filter(|index| !self.slides_ui.view.master_images.contains_key(index))
            .take(8)
            .collect::<Vec<_>>();
        if wanted.is_empty() {
            return;
        }
        self.slides_ui.view.master_busy = true;
        let snapshot = doc.clone();
        let task = cx.background_executor().spawn(async move {
            let mut images = HashMap::new();
            for index in wanted {
                let (master, layout) = targets[index];
                let image = deckcraft_engine::render::render_layout(
                    &doc,
                    master,
                    layout,
                    &deckcraft_engine::render::RenderOpts {
                        scale: 240. / doc.slide_size.width.max(1.),
                        edit: true,
                        ..Default::default()
                    },
                );
                if let Some(mut pixels) =
                    image::RgbaImage::from_raw(image.width, image.height, image.to_straight())
                {
                    for pixel in pixels.pixels_mut() {
                        pixel.0.swap(0, 2);
                    }
                    images.insert(
                        index,
                        Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                    );
                }
            }
            images
        });
        cx.spawn(async move |this,cx| {
            let images=task.await;
            let _=this.update(cx,|this,cx| {
                this.slides_ui.view.master_busy=false;
                if matches!(&this.engine,Engine::Slides(e) if e.session.active().is_some_and(|state|Arc::ptr_eq(&state.doc,&snapshot))) {
                    this.slides_ui.view.master_snapshot=Some(snapshot);
                    this.slides_ui.view.master_images.extend(images);
                    let visible=this.slides_ui.view.master_visible.clone();
                    this.slides_ui.view.master_images.retain(|index,_|*index>=visible.start.saturating_sub(8)&&*index<visible.end.saturating_add(8));
                }
                cx.notify();
            });
        }).detach();
    }
    fn slides_master_pane(&mut self, p: Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Engine::Slides(editor) = &self.engine else {
            return None;
        };
        let state = editor.session.active()?;
        if state.selection.target == deckcraft_engine::Target::Slides {
            return None;
        }
        let current = state.selection.target;
        let doc = state.doc.clone();
        let targets = doc
            .masters
            .iter()
            .enumerate()
            .flat_map(|(master, m)| {
                std::iter::once((master, None))
                    .chain((0..m.layouts.len()).map(move |layout| (master, Some(layout))))
            })
            .collect::<Vec<_>>();
        self.request_master_thumbnails(doc.clone(), targets.clone(), cx);
        let images = self.slides_ui.view.master_images.clone();
        let owner = cx.weak_entity();
        Some(
            uniform_list(
                "slides-master-list",
                targets.len(),
                move |range: std::ops::Range<usize>, _, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        if this.slides_ui.view.master_visible != range {
                            this.slides_ui.view.master_visible = range.clone();
                            cx.notify();
                        }
                    });
                    range
                        .map(|index| {
                            let (master, layout) = targets[index];
                            let image = images.get(&index).cloned();
                            let target = match layout {
                                Some(layout) => deckcraft_engine::Target::Layout { master, layout },
                                None => deckcraft_engine::Target::Master { master },
                            };
                            let label = match layout {
                                Some(layout) => doc.masters[master].layouts[layout].name.clone(),
                                None => format!("{} Slide Master", doc.masters[master].name),
                            };
                            let owner = owner.clone();
                            ui::column()
                                .id(("master-thumb", index))
                                .h(scaled(125.))
                                .w_full()
                                .pl(scaled(if layout.is_some() { 30. } else { 14. }))
                                .pr(scaled(14.))
                                .py(scaled(6.))
                                .gap(scaled(3.))
                                .child(
                                    div()
                                        .w_full()
                                        .h(scaled(85.))
                                        .border_2()
                                        .border_color(if current == target {
                                            p.accent
                                        } else {
                                            p.line
                                        })
                                        .bg(white())
                                        .child(
                                            canvas(
                                                |_, _, _| (),
                                                move |bounds, (), window, _| {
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
                                .child(div().text_size(scaled(10.)).truncate().child(label))
                                .on_click(move |_, _, cx| {
                                    let _ = owner.update(cx, |this, cx| {
                                        if let Engine::Slides(editor) = &mut this.engine {
                                            if let Err(error) =
                                                editor.session.select(|_, selection| {
                                                    selection.target = target;
                                                    selection.shapes.clear();
                                                    selection.text = None;
                                                })
                                            {
                                                this.status = error.to_string();
                                            }
                                        }
                                        this.refresh_input(cx);
                                        this.render_document(cx);
                                        cx.notify();
                                    });
                                })
                        })
                        .collect::<Vec<_>>()
                },
            )
            .w(scaled(180.))
            .flex_shrink_0()
            .h_full()
            .bg(p.surface)
            .into_any_element(),
        )
    }
}
pub(super) fn render_slides_view_snapshot(
    doc: &deckcraft_engine::model::Presentation,
    index: usize,
    target: deckcraft_engine::Target,
    grayscale: bool,
    gif_times: &[(deckcraft_engine::model::ShapeId, f64)],
) -> Vec<u8> {
    let options = deckcraft_engine::render::RenderOpts {
        scale: (1800. / doc.slide_size.width.max(doc.slide_size.height)).clamp(0.05, 1.5),
        edit: true,
        gif_times: if target == deckcraft_engine::Target::Slides {
            gif_times
        } else {
            &[]
        },
        ..Default::default()
    };
    let mut image = match target {
        deckcraft_engine::Target::Slides => {
            deckcraft_engine::render::render_slide(doc, index, &options)
        }
        deckcraft_engine::Target::Master { master } => {
            deckcraft_engine::render::render_layout(doc, master, None, &options)
        }
        deckcraft_engine::Target::Layout { master, layout } => {
            deckcraft_engine::render::render_layout(doc, master, Some(layout), &options)
        }
    };
    if grayscale && target == deckcraft_engine::Target::Slides {
        for pixel in image.pixels.chunks_exact_mut(4) {
            let gray =
                ((pixel[0] as u32 * 77 + pixel[1] as u32 * 150 + pixel[2] as u32 * 29) >> 8) as u8;
            pixel[0] = gray;
            pixel[1] = gray;
            pixel[2] = gray;
        }
    }
    image.to_png()
}
impl EditorView {
    fn slides_view_key(
        &mut self,
        event: &KeyDownEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.slides_ui.view.mode != SlidesViewMode::Sorter
            || !self.writer_focus.is_focused(window)
        {
            return false;
        }
        let Engine::Slides(editor) = &self.engine else {
            return false;
        };
        let Some(state) = editor.session.active() else {
            return false;
        };
        let count = state.doc.slides.len();
        let current = state.selection.slide;
        let columns = ((f32::from(window.viewport_size().width) - 220.)
            / f32::from(scaled(200. * self.slides_ui.view.sorter_zoom + 36.)))
        .floor()
        .max(1.) as usize;
        let key = event.keystroke.key.as_str();
        let command = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
        if command && matches!(key, "c" | "x" | "v") {
            self.slide_action(
                match key {
                    "c" => "edit.copy",
                    "x" => "edit.cut",
                    _ => "edit.paste",
                },
                json!({"scope":"slides"}),
                cx,
            );
            return true;
        }
        if matches!(key, "backspace" | "delete") {
            let ids = state
                .selection
                .slides
                .iter()
                .map(|id| id.0)
                .collect::<Vec<_>>();
            self.command(
                "slide.delete",
                if ids.is_empty() {
                    json!({"index":current})
                } else {
                    json!({"ids":ids})
                },
                cx,
            );
            return true;
        }
        let next = match key {
            "left" => current.saturating_sub(1),
            "right" => current.saturating_add(1),
            "up" => current.saturating_sub(columns),
            "down" => current.saturating_add(columns),
            "home" => 0,
            "end" => count.saturating_sub(1),
            _ => return false,
        };
        self.command(
            "slide.go",
            json!({"index":next.min(count.saturating_sub(1))}),
            cx,
        );
        true
    }
    fn slide_sorter_menu(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.flush_slides_notes(cx) || !self.flush_slides_view(cx) {
            return;
        }
        self.command("slide.go", json!({"index":index}), cx);
        let hidden = matches!(&self.engine,Engine::Slides(e)if e.session.active().and_then(|s|s.doc.slides.get(index)).is_some_and(|s|s.hidden));
        let mut choices = vec![
            ("Cut".into(), "edit.cut", json!({"scope":"slides"})),
            ("Copy".into(), "edit.copy", json!({"scope":"slides"})),
            ("Paste".into(), "edit.paste", json!({"scope":"slides"})),
            ("New Slide".into(), "slide.new", json!({})),
            ("Duplicate Slide".into(), "slide.duplicate", json!({})),
            ("Delete Slide".into(), "slide.delete", json!({})),
            ("Add Section".into(), "section.add", json!({"at":index})),
            ("Reset Slide".into(), "slide.reset", json!({})),
            (
                if hidden { "Show Slide" } else { "Hide Slide" }.into(),
                "slide.hide",
                json!({"index":index}),
            ),
        ];
        if let Engine::Slides(editor) = &self.engine {
            if let Some(master) = editor.session.active().and_then(|s| s.doc.masters.first()) {
                choices.extend(master.layouts.iter().map(|layout| {
                    (
                        format!("Layout: {}", layout.name),
                        "slide.layout",
                        json!({"layout":layout.id.0}),
                    )
                }));
            }
        }
        self.slides_ui.menu = Some(SlideMenu {
            title: "Slide",
            choices,
        });
        cx.notify();
    }
}
impl EditorView {
    fn slides_view_status(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        ui::row()
            .gap_0()
            .child(
                button("status-normal", "", p, ButtonVariant::Ghost)
                    .h(scaled(24.))
                    .w(scaled(28.))
                    .p_0()
                    .child(slides_icon("view-normal-small", p.ink, 16.))
                    .tooltip(move |_, cx| ui::tooltip("Normal view", p, cx))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_slides_view(SlidesViewMode::Normal, cx)
                    })),
            )
            .child(
                button("status-sorter", "", p, ButtonVariant::Ghost)
                    .h(scaled(24.))
                    .w(scaled(28.))
                    .p_0()
                    .child(slides_icon("view-sorter-small", p.ink, 16.))
                    .tooltip(move |_, cx| ui::tooltip("Slide Sorter", p, cx))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_slides_view(SlidesViewMode::Sorter, cx)
                    })),
            )
            .child(
                button("status-reading", "", p, ButtonVariant::Ghost)
                    .h(scaled(24.))
                    .w(scaled(28.))
                    .p_0()
                    .child(slides_icon("view-reading", p.ink, 16.))
                    .tooltip(move |_, cx| ui::tooltip("Reading view", p, cx))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_slides_show(true, true, window, cx)
                    })),
            )
    }
    pub(super) fn slides_view_inspect(&self) -> Value {
        let view = &self.slides_ui.view;
        json!({"mode":match view.mode{SlidesViewMode::Normal=>"normal",SlidesViewMode::Outline=>"outline",SlidesViewMode::Sorter=>"sorter",SlidesViewMode::NotesPage=>"notesPage"},"ruler":view.ruler,"gridlines":view.grid,"guides":view.guides,"grayscale":view.grayscale,"zoom":view.zoom,"outlineDirty":view.dirty(),"outlineWidth":view.outline_width,"sorterZoom":view.sorter_zoom,"thumbnails":self.slides_thumbnail_inspect()})
    }
}
