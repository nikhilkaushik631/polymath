// Original Format Background task pane (Slides ui-egui/panes.rs).
impl EditorView {
    fn open_slides_background(&mut self, cx: &mut Context<Self>) {
        self.slides_ui.format.pane = Some("background");
        self.slides_ui.show_selection = false;
        self.slides_ui.show_animation = false;
        self.slides_ui.show_comments = false;
        self.slides_ui.format.stop = 0;
        cx.notify();
    }
    fn slides_background_fill(&self) -> Option<Fill> {
        let Engine::Slides(e) = &self.engine else {
            return None;
        };
        let st = e.session.active()?;
        let bg = match st.selection.target {
            deckcraft_engine::Target::Master { master } => {
                st.doc.masters.get(master)?.background.as_ref()
            }
            deckcraft_engine::Target::Layout { master, layout } => st
                .doc
                .masters
                .get(master)?
                .layouts
                .get(layout)?
                .background
                .as_ref(),
            deckcraft_engine::Target::Slides => st.current_slide()?.background.as_ref(),
        };
        match bg {
            Some(deckcraft_engine::model::Background::Fill { fill }) => Some(fill.clone()),
            _ => None,
        }
    }
    fn slides_background_content(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let fill = self.slides_background_fill();
        let kind = match &fill {
            Some(Fill::Solid { .. }) => "solid",
            Some(Fill::Gradient(_)) => "gradient",
            Some(Fill::Picture(_)) => "picture",
            Some(Fill::Pattern(_)) => "pattern",
            _ => "auto",
        };
        let mut content = ui::column()
            .gap(scaled(4.))
            .child(ui::section_header("Fill", p));
        for (label, k, params) in [
            ("Solid fill", "solid", json!({"color":"bg1"})),
            (
                "Gradient fill",
                "gradient",
                json!({"gradient":slides_fill::gradient_json(&slides_fill::default_gradient(ColorRef::scheme(SchemeSlot::Bg2),90.))}),
            ),
            ("Picture or texture fill", "picture", json!({})),
            (
                "Pattern fill",
                "pattern",
                json!({"pattern":{"preset":"pct20","fg":"accent1","bg":"bg1"}}),
            ),
            ("Follow the layout", "auto", json!({"reset":true})),
        ] {
            content = content.child(
                button(k, "", p, ButtonVariant::Ghost)
                    .h(scaled(25.))
                    .py_0()
                    .px(scaled(2.))
                    .justify_start()
                    .child(slides_icon(
                        if kind == k { "circle-dot" } else { "circle" },
                        p.ink,
                        14.,
                    ))
                    .child(div().text_size(scaled(12.)).child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if k == "picture" {
                            this.slides_background_picture(cx);
                        } else {
                            this.command("design.background", params.clone(), cx);
                        }
                    })),
            );
        }
        let mut current = None;
        match &fill {
            Some(Fill::Solid { color }) => {
                let params = json!({"color":slides_fill::cref_param(color)});
                current = Some(params.clone());
                content = content.child(self.slides_color_button(
                    "background-color",
                    "Color",
                    self.slides_format_action("design.background", params, "/color"),
                    None,
                    p,
                    cx,
                ));
            }
            Some(Fill::Gradient(g)) => {
                current = Some(json!({"gradient":slides_fill::gradient_json(g)}));
                content = content.child(self.slides_gradient_editor(
                    "design.background",
                    g,
                    p,
                    window,
                    cx,
                ));
            }
            Some(Fill::Pattern(pt)) => {
                let params = json!({"pattern":{"preset":pt.preset,"fg":slides_fill::cref_param(&pt.fg),"bg":slides_fill::cref_param(&pt.bg)}});
                current = Some(params.clone());
                let mut row = ui::row().flex_wrap().gap(scaled(2.));
                for preset in [
                    "pct5", "pct20", "pct50", "ltHorz", "ltVert", "smGrid", "dkDnDiag", "wave",
                    "dotGrid", "weave",
                ] {
                    let mut next = params.clone();
                    next["pattern"]["preset"] = json!(preset);
                    row = row.child(self.slides_format_choice(
                        preset,
                        preset,
                        pt.preset == preset,
                        "design.background",
                        next,
                        p,
                        cx,
                    ));
                }
                content = content
                    .child(row)
                    .child(self.slides_color_button(
                        "pattern-fg",
                        "Foreground",
                        self.slides_format_action(
                            "design.background",
                            params.clone(),
                            "/pattern/fg",
                        ),
                        None,
                        p,
                        cx,
                    ))
                    .child(self.slides_color_button(
                        "pattern-bg",
                        "Background",
                        self.slides_format_action("design.background", params, "/pattern/bg"),
                        None,
                        p,
                        cx,
                    ));
            }
            Some(Fill::Picture(_)) => {
                content = content.child(
                    button(
                        "background-picture-file",
                        "Insert picture from file…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.slides_background_picture(cx))),
                );
            }
            _ => {}
        }
        let hide = matches!(&self.engine,Engine::Slides(e)if e.session.active().and_then(|s|s.current_slide()).is_some_and(|s|!s.show_master_shapes));
        content = content.child(
            button("background-graphics", "", p, ButtonVariant::Ghost)
                .px_0()
                .justify_start()
                .child(slides_icon(
                    if hide { "check" } else { "square" },
                    p.ink,
                    14.,
                ))
                .child(
                    div()
                        .text_size(scaled(12.))
                        .child("Hide background graphics"),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.command("design.hideBackgroundGraphics", json!({"hide":!hide}), cx)
                })),
        );
        content.child(
            ui::row()
                .flex_wrap()
                .child(
                    button("background-all", "Apply to All", p, ButtonVariant::Ghost)
                        .opacity(if current.is_some() { 1. } else { 0.4 })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(mut params) = current.clone() {
                                params["all"] = json!(true);
                                this.command("design.background", params, cx);
                            }
                        })),
                )
                .child(self.slides_format_choice(
                    "background-reset",
                    "Reset Background",
                    false,
                    "design.background",
                    json!({"reset":true}),
                    p,
                    cx,
                )),
        )
    }
    fn slides_background_picture(&mut self, cx: &mut Context<Self>) {
        let anchor = self.slides_format_anchor();
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Insert".into()),
        });
        cx.spawn(async move|this,cx|{
            let Ok(Ok(Some(paths)))=picker.await else{return;};let Some(path)=paths.into_iter().next()else{return;};
            let read=cx.background_executor().spawn(async move{
                use base64::Engine as _;
                let bytes=crate::editors::read_document(&path)?;
                let name=path.file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default();
                Ok::<_,String>(json!({"name":name,"picture":base64::engine::general_purpose::STANDARD.encode(bytes)}))
            }).await;
            let _=this.update(cx,|this,cx|{match read{
                Ok(params)if anchor==this.slides_format_anchor()=>this.command("design.background",params,cx),
                Ok(_)=>this.status="The slide changed. Choose the background picture again.".into(),
                Err(error)=>this.status=error,
            }cx.notify();});
        }).detach();
    }
    fn slides_format_pane(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let background = self.slides_ui.format.pane == Some("background");
        let designer = self.slides_ui.format.pane == Some("designer");
        let content = if designer {
            self.slides_design_ideas_content(p, window, cx)
        } else if background {
            self.slides_background_content(p, window, cx)
        } else {
            self.slides_shape_content(p, window, cx)
        };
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
                            .child(if designer {
                                "Design Ideas"
                            } else if background {
                                "Format Background"
                            } else {
                                "Format Shape"
                            }),
                    )
                    .child(
                        button("slides-format-close", "", p, ButtonVariant::Ghost)
                            .size(scaled(20.))
                            .p_0()
                            .child(ui::icon("x", p.ink, 16.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_ui.format.pane = None;
                                this.slides_ui.format.drag = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("slides-format-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .child(content),
            )
            .child(self.slides_pane_resize_handle(cx))
            .into_any_element()
    }
}
