// Contextual ribbons retained from Slides ui-egui/ribbon.rs.
impl EditorView {
    fn slides_contextual_tabs(&self) -> Vec<(usize, &'static str)> {
        use deckcraft_engine::model::ShapeKind;
        let Engine::Slides(e) = &self.engine else {
            return vec![];
        };
        let Some(st) = e.session.active() else {
            return vec![];
        };
        let shapes = st.selected_shapes();
        let mut tabs = vec![];
        if shapes.iter().any(|s| {
            matches!(
                s.kind,
                ShapeKind::Shape | ShapeKind::Group { .. } | ShapeKind::Connector { .. }
            )
        }) || st.selection.text.is_some()
        {
            tabs.push((11, "Shape Format"));
        }
        if shapes
            .iter()
            .any(|s| matches!(s.kind, ShapeKind::Picture { .. }))
        {
            tabs.push((12, "Picture Format"));
        }
        if shapes.iter().any(|s| matches!(s.kind, ShapeKind::Table(_)))
            || st.selection.text.as_ref().is_some_and(|t| t.cell.is_some())
        {
            tabs.extend([(13, "Table Design"), (14, "Layout")]);
        }
        if shapes.iter().any(|s| matches!(s.kind, ShapeKind::Chart(_))) {
            tabs.push((15, "Chart Design"));
        }
        if shapes.iter().any(|s| matches!(s.kind, ShapeKind::Media(_))) {
            tabs.push((16, "Playback"));
        }
        tabs
    }
    fn slides_contextual_arrange(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut row = ui::row().gap(scaled(3.));
        for (label, icon, choices) in [
            (
                "Bring Forward",
                "bring-forward",
                vec![
                    ("Bring Forward".into(), "arrange.bringForward", json!({})),
                    ("Bring to Front".into(), "arrange.bringToFront", json!({})),
                ],
            ),
            (
                "Send Backward",
                "send-backward",
                vec![
                    ("Send Backward".into(), "arrange.sendBackward", json!({})),
                    ("Send to Back".into(), "arrange.sendToBack", json!({})),
                ],
            ),
        ] {
            row = row.child(self.slides_menu_button(label, icon, choices, p, cx));
        }
        row = row
            .child(
                self.show_start_button("context-selection", "Selection Pane", "selection-pane", p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.slides_selection_action("app.selectionPane", &json!({}), window, cx);
                    })),
            )
            .child(
                self.show_start_button("context-align", "Align", "align-objects", p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.slides_selection_action("app.arrangeAlign", &json!({}), window, cx);
                    })),
            )
            .child(self.slides_menu_button(
                "Group",
                "group",
                vec![
                    ("Group".into(), "arrange.group", json!({})),
                    ("Ungroup".into(), "arrange.ungroup", json!({})),
                    ("Regroup".into(), "arrange.regroup", json!({})),
                ],
                p,
                cx,
            ))
            .child(
                self.show_start_button("context-rotate", "Rotate", "rotate", p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.slides_selection_action("app.arrangeRotate", &json!({}), window, cx);
                    })),
            );
        row
    }
    fn slides_contextual_size(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let geometry = match &self.engine {
            Engine::Slides(e) => e.session.active().and_then(|s| {
                s.selected_shapes()
                    .first()
                    .map(|shape| deckcraft_engine::cmd::xfrm_of(&s.doc, &s.selection, shape))
            }),
            _ => None,
        };
        let Some(x) = geometry else {
            return div();
        };
        let height = self.slides_format_action("shape.resize", json!({"h":x.h}), "/h");
        let width = self.slides_format_action("shape.resize", json!({"w":x.w}), "/w");
        let h = self.slides_format_number(
            "ribbon-shape-height",
            "Height (in)",
            x.h / 72.,
            0.1,
            0.01,
            10000.,
            72.,
            height,
            p,
            window,
            cx,
        );
        let w = self.slides_format_number(
            "ribbon-shape-width",
            "Width (in)",
            x.w / 72.,
            0.1,
            0.01,
            10000.,
            72.,
            width,
            p,
            window,
            cx,
        );
        ui::column()
            .w(scaled(220.))
            .gap(scaled(3.))
            .child(h)
            .child(w)
    }
    fn slides_shape_ribbon(&mut self, p: Palette, window: &Window, cx: &mut Context<Self>) -> Div {
        let merge = deckcraft_engine::cmd::merge::OPS
            .iter()
            .map(|(op, label)| (label.to_string(), "shape.merge", json!({"op":op})))
            .collect();
        let mut text = ui::column().gap_0();
        for (id, label, command, none) in [
            ("shape-text-fill", "Text Fill", "format.color", None),
            (
                "shape-text-outline",
                "Text Outline",
                "format.textOutline",
                Some("No Outline"),
            ),
        ] {
            let action = self.slides_format_action(command, json!({"color":"tx1"}), "/color");
            text = text.child(
                button(id, format!("{label} ▾"), p, ButtonVariant::Ghost)
                    .h(scaled(21.))
                    .py_0()
                    .text_size(scaled(11.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_slides_color(action.clone(), none, cx)
                    })),
            );
        }
        text = text.child(
            button(
                "shape-text-effects",
                "Text Effects ▾",
                p,
                ButtonVariant::Ghost,
            )
            .h(scaled(21.))
            .py_0()
            .text_size(scaled(11.))
            .on_click(cx.listener(|this, _, _, cx| {
                this.slides_ui.menu = Some(SlideMenu {
                    title: "Text Effects",
                    choices: vec![("Shadow".into(), "format.textShadow", json!({}))],
                });
                cx.notify();
            })),
        );
        let size = self.slides_contextual_size(p, window, cx);
        ui::row()
            .gap(scaled(8.))
            .child(self.slides_gallery_button(false, p, cx))
            .child(self.slide_button("insert.textBox", "Text Box", "text-box", json!({}), p, cx))
            .child(
                self.show_start_button("context-edit-shape", "Edit Shape", "edit-shape", p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.gallery = Some(false);
                        this.slides_ui.gallery_change = true;
                        this.slides_ui.gallery_crop = false;
                        cx.notify();
                    })),
            )
            .child(self.slides_menu_button("Merge Shapes", "merge-shapes", merge, p, cx))
            .child(self.slides_drawing_controls_named("Shape Styles", p, cx))
            .child(text)
            .child(self.slide_dialog_button(
                "Alt Text",
                "alt-text",
                SlideDialogKind::AltText,
                p,
                cx,
            ))
            .child(self.slides_contextual_arrange(p, cx))
            .child(size)
            .child(
                self.show_start_button(
                    "context-format-pane",
                    "Format Pane",
                    "format-background",
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_slides_shape_format(cx))),
            )
    }
    fn slides_picture_ribbon(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let corrections = [("Brightness", "brightness"), ("Contrast", "contrast")]
            .into_iter()
            .flat_map(|(label, key)| {
                [-0.4, -0.2, 0., 0.2, 0.4].into_iter().map(move |v| {
                    (
                        format!("{label} {:+}%", (v * 100.) as i32),
                        "picture.adjust",
                        json!({key:v}),
                    )
                })
            })
            .collect();
        let mut colors = [0., 0.33, 0.66, 1., 1.5, 2., 3.]
            .into_iter()
            .map(|v| {
                (
                    format!("Saturation {}%", (v * 100.) as i32),
                    "picture.adjust",
                    json!({"saturation":v}),
                )
            })
            .collect::<Vec<_>>();
        colors.push((
            "Grayscale".into(),
            "picture.adjust",
            json!({"grayscale":true}),
        ));
        let transparency = [0., 0.15, 0.3, 0.5, 0.65, 0.8, 0.95]
            .into_iter()
            .map(|v| {
                (
                    format!("{}%", (v * 100.) as i32),
                    "picture.adjust",
                    json!({"transparency":v}),
                )
            })
            .collect();
        let styles = vec![
            (
                "Simple Frame, White".into(),
                "app.pictureWhiteFrame",
                json!({}),
            ),
            (
                "Drop Shadow Rectangle".into(),
                "shape.effects",
                json!({"shadow":"bottom"}),
            ),
            (
                "Rounded Diagonal Corner".into(),
                "shape.change",
                json!({"preset":"round2DiagRect"}),
            ),
            (
                "Soft Edge Rectangle".into(),
                "shape.effects",
                json!({"softEdges":10}),
            ),
            (
                "Reflected Rounded Rectangle".into(),
                "app.pictureReflected",
                json!({}),
            ),
            ("Oval".into(), "shape.change", json!({"preset":"ellipse"})),
        ];
        let size = self.slides_contextual_size(p, window, cx);
        ui::row()
            .gap(scaled(8.))
            .child(self.disabled_slide_button("Remove Background", "remove-background", p))
            .child(self.slides_menu_button("Corrections", "corrections", corrections, p, cx))
            .child(self.slides_menu_button("Color", "color-adjust", colors, p, cx))
            .child(self.slides_menu_button("Transparency", "transparency", transparency, p, cx))
            .child(
                ui::column()
                    .gap_0()
                    .child(
                        button("picture-change", "Change Picture", p, ButtonVariant::Ghost)
                            .h(scaled(25.))
                            .py_0()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_insert_file("insert.picture", cx)
                            })),
                    )
                    .child(self.slides_format_choice(
                        "picture-reset-ribbon",
                        "Reset Picture",
                        false,
                        "picture.reset",
                        json!({}),
                        p,
                        cx,
                    )),
            )
            .child(self.slides_menu_button("Picture Styles", "quick-styles", styles, p, cx))
            .child(self.slide_dialog_button(
                "Alt Text",
                "alt-text",
                SlideDialogKind::AltText,
                p,
                cx,
            ))
            .child(self.slides_contextual_arrange(p, cx))
            .child(
                self.show_start_button("picture-crop", "Crop", "crop", p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.gallery = Some(false);
                        this.slides_ui.gallery_change = true;
                        this.slides_ui.gallery_crop = true;
                        cx.notify();
                    })),
            )
            .child(size)
    }
}
