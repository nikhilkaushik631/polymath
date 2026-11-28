// Original Selection task pane from Slides ui-egui/panes.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
impl EditorView {
    fn slides_selection_action(
        &mut self,
        command: &str,
        params: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match command {
            "app.slideSize" => self.open_slide_dialog(SlideDialogKind::SlideSize, window, cx),
            "app.pictureWhiteFrame" => {
                self.command("shape.line", json!({"color":"#FFFFFF","width":6}), cx);
                self.command("shape.effects", json!({"shadow":"outer"}), cx);
            }
            "app.pictureReflected" => {
                self.command("shape.change", json!({"preset":"roundRect"}), cx);
                self.command("shape.effects", json!({"reflection":"half"}), cx);
            }
            "app.arrangeAlign" => {
                let mut choices = [
                    ("Align Left", "left"),
                    ("Align Center", "center"),
                    ("Align Right", "right"),
                    ("Align Top", "top"),
                    ("Align Middle", "middle"),
                    ("Align Bottom", "bottom"),
                ]
                .into_iter()
                .map(|(label, edge)| (label.into(), "arrange.align", json!({"edge":edge})))
                .collect::<Vec<_>>();
                choices.extend([
                    (
                        "Distribute Horizontally".into(),
                        "arrange.distribute",
                        json!({"dir":"horizontal"}),
                    ),
                    (
                        "Distribute Vertically".into(),
                        "arrange.distribute",
                        json!({"dir":"vertical"}),
                    ),
                ]);
                self.slides_ui.menu = Some(SlideMenu {
                    title: "Align",
                    choices,
                });
                cx.notify();
            }
            "app.arrangeRotate" => {
                self.slides_ui.menu = Some(SlideMenu {
                    title: "Rotate",
                    choices: [
                        ("Rotate Right 90°", "arrange.rotateRight"),
                        ("Rotate Left 90°", "arrange.rotateLeft"),
                        ("Flip Vertical", "arrange.flipVertical"),
                        ("Flip Horizontal", "arrange.flipHorizontal"),
                    ]
                    .into_iter()
                    .map(|(label, command)| (label.into(), command, json!({})))
                    .collect(),
                });
                cx.notify();
            }
            "app.selectionPane" => {
                self.slides_ui.format.pane = None;
                self.slides_ui.show_selection = true;
                self.slides_ui.show_animation = false;
                self.slides_ui.show_comments = false;
                cx.notify();
            }
            "app.renameShape" => {
                self.open_slide_dialog(SlideDialogKind::RenameShape, window, cx);
                if let Some(dialog) = &mut self.slides_ui.dialog {
                    dialog.options = params.clone();
                    let name = params["name"].as_str().unwrap_or("");
                    dialog.name.update(cx, |input, cx| input.set_text(name, cx));
                }
            }
            _ => return false,
        }
        true
    }

    fn slides_arrange_button(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        self.slides_menu_button(
            "Arrange",
            "arrange",
            [
                ("Bring to Front", "arrange.bringToFront"),
                ("Send to Back", "arrange.sendToBack"),
                ("Bring Forward", "arrange.bringForward"),
                ("Send Backward", "arrange.sendBackward"),
                ("Group", "arrange.group"),
                ("Ungroup", "arrange.ungroup"),
                ("Regroup", "arrange.regroup"),
                ("Align ▸", "app.arrangeAlign"),
                ("Rotate ▸", "app.arrangeRotate"),
                ("Selection Pane…", "app.selectionPane"),
            ]
            .into_iter()
            .map(|(label, command)| (label.into(), command, json!({})))
            .collect(),
            p,
            cx,
        )
    }

    fn slides_selection_pane(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let (shapes, selected) = match &self.engine {
            Engine::Slides(editor) => match editor.session.active() {
                Some(state) => (
                    state
                        .shapes()
                        .iter()
                        .rev()
                        .map(|shape| {
                            (
                                shape.id.0,
                                shape.name.clone(),
                                shape.hidden,
                                shape.kind_name(),
                            )
                        })
                        .collect::<Vec<_>>(),
                    state
                        .selection
                        .shapes
                        .iter()
                        .map(|id| id.0)
                        .collect::<Vec<_>>(),
                ),
                None => return div().into_any_element(),
            },
            _ => return div().into_any_element(),
        };
        if self.slides_ui.selection_list.item_count() != shapes.len() {
            self.slides_ui.selection_list.reset(shapes.len());
        }
        let ids = shapes.iter().map(|shape| shape.0).collect::<Vec<_>>();
        let mut controls = ui::row().gap(scaled(4.));
        for (label, visible) in [("Show All", true), ("Hide All", false)] {
            let ids = ids.clone();
            controls = controls.child(button(label, label, p, ButtonVariant::Ghost).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.command("shape.visible", json!({"ids":ids,"visible":visible}), cx);
                }),
            ));
        }
        let rows = list(self.slides_ui.selection_list.clone(), cx.processor(move |_, index: usize, _, cx| {
            let Some((id, name, hidden, kind)) = shapes.get(index).cloned() else {
                return div().into_any_element();
            };
            let rename = json!({"id":id,"name":name});
            let context_name = name.clone();
            let tooltip_name = name.clone();
            ui::row().id(("slides-selection-row", index)).w_full().h(scaled(26.))
                .px(scaled(8.)).gap(scaled(5.)).rounded(scaled(4.))
                .when(selected.contains(&id), |row| row.bg(p.accent.opacity(0.12)))
                .hover(|style| style.bg(p.hover))
                .tooltip(move |_,cx|ui::tooltip(tooltip_name.clone(),p,cx))
                .child(div().flex_1().min_w_0().truncate().text_size(scaled(12.5))
                    .text_color(if hidden {p.muted} else {p.ink}).child(name))
                .child(div().text_size(scaled(10.5)).text_color(p.muted).child(kind))
                .child(button(("slides-selection-eye", index), "", p, ButtonVariant::Ghost)
                    .size(scaled(20.)).p_0().child(ui::icon(if hidden {"eye-off"} else {"eye"}, p.muted, 16.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .tooltip(move |_, cx| ui::tooltip(if hidden {"Show object"} else {"Hide object"}, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("shape.visible", json!({"id":id,"visible":hidden}), cx);
                        cx.stop_propagation();
                    })))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.command("edit.select", json!({"ids":[id],"toggle":event.modifiers.platform || event.modifiers.shift}), cx);
                    if event.click_count == 2 {
                        this.slides_selection_action("app.renameShape", &rename, window, cx);
                    }
                    cx.stop_propagation();
                }))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, _, cx| {
                    this.slides_ui.menu = Some(SlideMenu { title: "Selection", choices: vec![
                        ("Bring Forward".into(), "arrange.bringForward", json!({"ids":[id]})),
                        ("Send Backward".into(), "arrange.sendBackward", json!({"ids":[id]})),
                        ("Rename…".into(), "app.renameShape", json!({"id":id,"name":context_name})),
                        ("Format Shape…".into(), "app.formatShape", json!({})),
                    ]});
                    cx.stop_propagation();
                    cx.notify();
                })).into_any_element()
        })).flex_1().min_h_0();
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
                            .child("Selection"),
                    )
                    .child(
                        button("slides-selection-close", "", p, ButtonVariant::Ghost)
                            .size(scaled(20.))
                            .p_0()
                            .child(ui::icon("x", p.ink, 16.))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_ui.show_selection = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(controls)
            .child(div().h(px(1.)).bg(p.line))
            .child(rows)
            .child(self.slides_pane_resize_handle(cx))
            .into_any_element()
    }
}
