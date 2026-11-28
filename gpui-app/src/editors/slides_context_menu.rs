// Original canvas context menu, ui-egui/canvas.rs. MIT OR Apache-2.0.
// Preserves the original selected-object and empty-slide action groups.
#[derive(Clone)]
struct SlideContextItem {
    label: String,
    command: &'static str,
    params: Value,
    children: Vec<SlideContextItem>,
}
impl SlideContextItem {
    fn action(label: &str, command: &'static str) -> Self {
        Self {
            label: label.into(),
            command,
            params: json!({}),
            children: vec![],
        }
    }
    fn submenu(label: &str, choices: &[(&str, &'static str)]) -> Self {
        Self {
            label: label.into(),
            command: "",
            params: Value::Null,
            children: choices
                .iter()
                .map(|(label, command)| Self::action(label, command))
                .collect(),
        }
    }
}
struct SlideContextMenu {
    position: Point<Pixels>,
    items: Vec<SlideContextItem>,
    submenu: Option<(usize, Point<Pixels>)>,
}
impl EditorView {
    fn open_slides_context_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Engine::Slides(editor) = &self.engine else {
            return;
        };
        let Some(state) = editor.session.active() else {
            return;
        };
        let mut items = vec![
            SlideContextItem::action("Cut", "edit.cut"),
            SlideContextItem::action("Copy", "edit.copy"),
            SlideContextItem::action("Paste", "edit.paste"),
            SlideContextItem::action("", ""),
        ];
        if !state.selection.shapes.is_empty() {
            items.extend([
                SlideContextItem::action("Edit Text", "text.edit"),
                SlideContextItem::submenu(
                    "Bring to Front",
                    &[
                        ("Bring to Front", "arrange.bringToFront"),
                        ("Bring Forward", "arrange.bringForward"),
                    ],
                ),
                SlideContextItem::submenu(
                    "Send to Back",
                    &[
                        ("Send to Back", "arrange.sendToBack"),
                        ("Send Backward", "arrange.sendBackward"),
                    ],
                ),
                SlideContextItem::submenu(
                    "Group",
                    &[("Group", "arrange.group"), ("Ungroup", "arrange.ungroup")],
                ),
                SlideContextItem::action("Link…", "context.link"),
                SlideContextItem::action("Edit Alt Text…", "context.altText"),
                SlideContextItem::action("Set as Default Shape", "shape.setDefault"),
                SlideContextItem::action("Format Shape…", "context.format"),
            ]);
        } else {
            let layouts = state
                .doc
                .masters
                .first()
                .map(|master| {
                    master
                        .layouts
                        .iter()
                        .map(|layout| SlideContextItem {
                            label: layout.name.clone(),
                            command: "slide.layout",
                            params: json!({"layout":layout.id}),
                            children: vec![],
                        })
                        .collect()
                })
                .unwrap_or_default();
            items.extend([
                SlideContextItem {
                    label: "Layout".into(),
                    command: "",
                    params: Value::Null,
                    children: layouts,
                },
                SlideContextItem::action("Reset Slide", "slide.reset"),
                SlideContextItem::action("Format Background…", "context.background"),
                SlideContextItem::action("New Comment", "context.comment"),
            ]);
        }
        self.slides_ui.context_menu = Some(SlideContextMenu {
            position,
            items,
            submenu: None,
        });
        cx.notify();
    }

    fn run_slides_context_item(
        &mut self,
        item: &SlideContextItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.slides_ui.context_menu = None;
        window.focus(&self.writer_focus);
        match item.command {
            "context.renameSection" => {
                let index = item.params["index"].as_u64().unwrap_or(0) as usize;
                let name = match &self.engine {
                    Engine::Slides(editor) => editor
                        .session
                        .active()
                        .and_then(|s| s.doc.sections.get(index))
                        .map(|s| s.name.clone()),
                    _ => None,
                };
                if let Some(name) = name {
                    self.open_slide_dialog(SlideDialogKind::RenameSection, window, cx);
                    if let Some(dialog) = &mut self.slides_ui.dialog {
                        dialog.options = json!({"index":index});
                        dialog
                            .name
                            .update(cx, |input, cx| input.set_text(&name, cx));
                    }
                }
            }
            "context.link" => self.open_slide_dialog(SlideDialogKind::Hyperlink, window, cx),
            "context.altText" => self.open_slide_dialog(SlideDialogKind::AltText, window, cx),
            "context.comment" => self.open_slide_dialog(SlideDialogKind::Comment, window, cx),
            "context.format" => self.open_slides_shape_format(cx),
            "context.background" => self.open_slides_background(cx),
            command => self.slide_action(command, item.params.clone(), cx),
        }
        cx.notify();
    }

    fn slides_context_items(
        &self,
        items: &[SlideContextItem],
        child: bool,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut content = ui::column()
            .gap_0()
            .p(scaled(4.))
            .w(scaled(210.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .rounded(scaled(5.))
            .shadow_md();
        for (index, item) in items.iter().cloned().enumerate() {
            if item.label.is_empty() {
                content = content.child(div().h(px(1.)).my(scaled(4.)).bg(p.line));
                continue;
            }
            let submenu = !item.children.is_empty();
            let enabled = submenu
                || item.command.starts_with("context.")
                || self.slide_home_enabled(item.command);
            let hover_bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
            let paint_bounds = hover_bounds.clone();
            let click_bounds = hover_bounds.clone();
            let action = item.clone();
            content = content.child(
                button(
                    (
                        if child {
                            "slide-submenu"
                        } else {
                            "slide-context"
                        },
                        index,
                    ),
                    "",
                    p,
                    ButtonVariant::Ghost,
                )
                .relative()
                .w_full()
                .h(scaled(25.))
                .py_0()
                .px(scaled(7.))
                .justify_start()
                .opacity(if enabled { 1. } else { 0.4 })
                .child(div().flex_1().child(item.label))
                .when(submenu, |b| {
                    b.child(slides_icon("chevron-right", p.muted, 12.))
                })
                .child(
                    canvas(
                        move |bounds, _, _| paint_bounds.set(bounds),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .on_hover(cx.listener(move |this, hovered, window, cx| {
                    if *hovered && !child {
                        if let Some(menu) = &mut this.slides_ui.context_menu {
                            let bounds = hover_bounds.get();
                            menu.submenu =
                                submenu.then_some((index, slides_submenu_position(bounds, window)));
                            cx.notify();
                        }
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !enabled {
                        return;
                    }
                    if submenu {
                        if let Some(menu) = &mut this.slides_ui.context_menu {
                            let bounds = click_bounds.get();
                            menu.submenu = Some((index, slides_submenu_position(bounds, window)));
                            cx.notify();
                        }
                    } else {
                        this.run_slides_context_item(&action, window, cx);
                    }
                })),
            );
        }
        div()
            .id(if child {
                "slide-context-child-scroll"
            } else {
                "slide-context-scroll"
            })
            .max_h((window.viewport_size().height - scaled(16.)).max(scaled(80.)))
            .overflow_y_scroll()
            .child(content)
    }

    fn slides_context_menu(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let menu = self.slides_ui.context_menu.as_ref()?;
        let mut overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.slides_ui.context_menu = None;
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    this.slides_ui.context_menu = None;
                    cx.notify();
                }),
            )
            .child(
                anchored()
                    .position(menu.position)
                    .snap_to_window_with_margin(scaled(8.))
                    .child(
                        div()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(self.slides_context_items(&menu.items, false, p, window, cx)),
                    ),
            );
        if let Some((index, position)) = menu.submenu {
            if let Some(item) = menu.items.get(index) {
                overlay = overlay.child(
                    anchored()
                        .position(position)
                        .snap_to_window_with_margin(scaled(8.))
                        .child(
                            div()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(self.slides_context_items(
                                    &item.children,
                                    true,
                                    p,
                                    window,
                                    cx,
                                )),
                        ),
                );
            }
        }
        Some(overlay.into_any_element())
    }
}

fn slides_submenu_position(bounds: Bounds<Pixels>, window: &Window) -> Point<Pixels> {
    let width = scaled(210.);
    let x = if bounds.right() + width > window.viewport_size().width - scaled(8.) {
        (bounds.left() - width).max(scaled(8.))
    } else {
        bounds.right()
    };
    point(x, bounds.top())
}
