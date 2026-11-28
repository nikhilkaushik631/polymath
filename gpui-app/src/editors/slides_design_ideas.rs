// Original on-device Design Ideas task pane from Slides ui-egui/panes.rs.
#[derive(Default)]
struct SlideDesignIdeas {
    key: Option<(u64, u64, usize, u32)>,
    busy: bool,
    images: Vec<(String, Arc<RenderImage>)>,
}
impl EditorView {
    fn open_slides_design_ideas(&mut self, cx: &mut Context<Self>) {
        self.slides_ui.format.pane = Some("designer");
        self.slides_ui.show_selection = false;
        self.slides_ui.show_animation = false;
        self.slides_ui.show_comments = false;
        cx.notify();
    }
    fn slides_design_ideas_button(&self, p: Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        self.show_start_button("slides-design-ideas", "Design Ideas", "design-ideas", p)
            .on_click(cx.listener(|this, _, _, cx| this.open_slides_design_ideas(cx)))
    }
    fn slides_design_ideas_content(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut content = ui::column().gap(scaled(8.)).child(ui::caption(
            "Pick a look for your slides. Ideas are generated on your device.",
            p,
        ));
        let Engine::Slides(editor) = &self.engine else {
            return content;
        };
        let Some(state) = editor.session.active() else {
            return content;
        };
        let width = (f32::from(scaled(self.slides_ui.pane_width - 28.)) * window.scale_factor())
            .round()
            .clamp(64., 1024.) as u32;
        let key = (state.uid, state.revision, state.selection.slide, width);
        if self.slides_ui.design_ideas.key != Some(key) {
            self.slides_ui.design_ideas.key = Some(key);
            self.slides_ui.design_ideas.images.clear();
        }
        if self.slides_ui.design_ideas.images.is_empty() && !self.slides_ui.design_ideas.busy {
            self.slides_ui.design_ideas.busy = true;
            let doc = state.doc.clone();
            let index = state.selection.slide;
            let task = cx.background_executor().spawn(async move {
                let mut images = vec![];
                for theme in deckcraft_engine::model::theme::builtin_themes() {
                    let mut candidate = (*doc).clone();
                    if let Some(master) = candidate.masters.first_mut() {
                        Arc::make_mut(master).theme = theme.clone();
                    }
                    let height = (width as f64 * candidate.slide_size.height
                        / candidate.slide_size.width.max(1.))
                    .round()
                    .clamp(1., 1024.) as u32;
                    let image = deckcraft_engine::render::render_slide(
                        &candidate,
                        index,
                        &deckcraft_engine::render::RenderOpts {
                            scale: width as f64 / candidate.slide_size.width.max(1.),
                            size: Some((width, height)),
                            ..Default::default()
                        },
                    );
                    let mut pixels = image.to_straight();
                    for pixel in pixels.chunks_exact_mut(4) {
                        pixel.swap(0, 2);
                    }
                    if let Some(image) =
                        image::RgbaImage::from_raw(image.width, image.height, pixels)
                    {
                        images.push((
                            theme.name,
                            Arc::new(RenderImage::new(vec![image::Frame::new(image)])),
                        ));
                    }
                }
                images
            });
            cx.spawn(async move |this, cx| {
                let images = task.await;
                let _ = this.update(cx, |this, cx| {
                    this.slides_ui.design_ideas.busy = false;
                    if this.slides_ui.design_ideas.key == Some(key) {
                        this.slides_ui.design_ideas.images = images;
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        if self.slides_ui.design_ideas.images.is_empty() {
            return content.child(ui::caption("Rendering previews…", p));
        }
        for (index, (name, image)) in self.slides_ui.design_ideas.images.iter().enumerate() {
            let name = name.clone();
            let tooltip = name.clone();
            let image = image.clone();
            let height = (self.slides_ui.pane_width - 28.) * state.doc.slide_size.height as f32
                / state.doc.slide_size.width.max(1.) as f32;
            content = content.child(
                div()
                    .id(("design-idea", index))
                    .tab_index(0)
                    .cursor_pointer()
                    .flex_shrink_0()
                    .flex()
                    .focus(|style| style.border_color(p.accent))
                    .w_full()
                    .h(scaled(height.clamp(30., 800.)))
                    .p_0()
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(2.))
                    .hover(|button| button.border_color(p.accent))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let fit = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                                let _ = window.paint_image(
                                    fit,
                                    Default::default(),
                                    image.clone(),
                                    0,
                                    false,
                                );
                            },
                        )
                        .size_full(),
                    )
                    .tooltip(move |_, cx| ui::tooltip(tooltip.clone(), p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("design.theme", json!({"name":name}), cx)
                    })),
            );
        }
        content
    }
}
