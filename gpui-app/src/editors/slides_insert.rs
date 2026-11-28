// Original 10×8 hover table picker from Slides ui-egui/ribbon.rs.
impl EditorView {
    fn slides_table_picker(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.slides_ui.table_picker {
            return None;
        }
        let (rows, cols) = self.slides_ui.table_hover;
        let mut grid = ui::column().gap(scaled(2.));
        for row in 0..8 {
            let mut line = ui::row().gap(scaled(2.));
            for col in 0..10 {
                let selected = row < rows && col < cols;
                line = line.child(
                    div()
                        .id(("slide-table-cell", row * 10 + col))
                        .size(scaled(16.))
                        .flex_shrink_0()
                        .border_1()
                        .border_color(if selected { p.accent } else { p.line })
                        .bg(if selected {
                            p.accent.opacity(0.3)
                        } else {
                            p.surface
                        })
                        .cursor_pointer()
                        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                            if *over {
                                this.slides_ui.table_hover = (row + 1, col + 1);
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.slides_ui.table_picker = false;
                            window.focus(&this.writer_focus);
                            this.command("insert.table", json!({"rows":row+1,"cols":col+1}), cx);
                        })),
                );
            }
            grid = grid.child(line);
        }
        let width = scaled(206.);
        let left =
            (f32::from(window.viewport_size().width) - f32::from(width) - 16.).clamp(16., 237.5);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.slides_ui.table_picker = false;
                        window.focus(&this.writer_focus);
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .child(
                    ui::column()
                        .id("slides-table-popup")
                        .absolute()
                        .max_h(px((f32::from(window.viewport_size().height)
                            - f32::from(scaled(262.))
                            - 16.)
                            .max(96.)))
                        .overflow_y_scroll()
                        .top(scaled(152.))
                        .left(px(left))
                        .w(width)
                        .gap(scaled(8.))
                        .p(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_md()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(ui::section_header(
                            if rows > 0 {
                                format!("{cols}x{rows} Table")
                            } else {
                                "Insert Table".into()
                            },
                            p,
                        ))
                        .child(grid)
                        .child(
                            button(
                                "slides-table-dialog",
                                "Insert Table…",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.open_slide_dialog(SlideDialogKind::Table, window, cx)
                                },
                            )),
                        ),
                )
                .into_any_element(),
        )
    }
}
fn table_params(columns: &str, rows: &str) -> Result<Value, String> {
    let count = |value: &str| {
        value
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|v| (1..=75).contains(v))
    };
    match (count(columns), count(rows)) {
        (Some(cols), Some(rows)) => Ok(json!({"cols":cols,"rows":rows})),
        _ => Err("Enter whole numbers from 1 to 75 for columns and rows.".into()),
    }
}

impl EditorView {
    fn slides_insert_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let group = |content: Div| {
            content
                .flex_shrink_0()
                .pr(scaled(10.))
                .border_r_1()
                .border_color(p.line)
        };
        let mut ribbon = ui::row().gap(scaled(8.));
        ribbon = ribbon
            .child(group(ui::row().child(self.slide_new_split(p, cx))))
            .child(group(
                ui::row().child(
                    self.show_start_button("slides-insert-table", "Table", "table", p)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.slides_ui.table_picker = true;
                            this.slides_ui.table_hover = (0, 0);
                            cx.notify();
                        })),
                ),
            ));
        let mut pictures = ui::row();
        pictures = pictures
            .child(
                self.show_start_button("slides-insert-picture", "Pictures", "picture", p)
                    .on_click(
                        cx.listener(|this, _, _, cx| this.slides_insert_file("insert.picture", cx)),
                    ),
            )
            .child(self.disabled_slide_button("Screenshot", "screenshot", p));
        ribbon = ribbon.child(group(pictures));
        let charts = deckcraft_engine::model::chart::ChartType::MAIN
            .into_iter()
            .map(|kind| {
                (
                    kind.label().into(),
                    "insert.chart",
                    json!({"type":format!("{kind:?}")}),
                )
            })
            .collect();
        ribbon = ribbon.child(group(
            ui::row()
                .child(self.slides_gallery_button(false, p, cx))
                .child(self.slides_gallery_button(true, p, cx))
                .child(self.slide_dialog_button(
                    "SmartArt",
                    "smart-art",
                    SlideDialogKind::SmartArt,
                    p,
                    cx,
                ))
                .child(self.slides_menu_button("Chart", "chart", charts, p, cx)),
        ));
        let actions = [
            "back",
            "forward",
            "beginning",
            "end",
            "home",
            "information",
            "return",
            "movie",
            "document",
            "sound",
            "help",
            "custom",
        ]
        .into_iter()
        .map(|kind| {
            (
                format!("Action Button: {kind}"),
                "insert.actionButton",
                json!({"kind":kind}),
            )
        })
        .collect();
        ribbon = ribbon
            .child(group(
                ui::row()
                    .child(self.slide_dialog_button(
                        "Link",
                        "link",
                        SlideDialogKind::Hyperlink,
                        p,
                        cx,
                    ))
                    .child(self.slides_menu_button("Action", "action", actions, p, cx)),
            ))
            .child(group(ui::row().child(self.slide_dialog_button(
                "Comment",
                "comment",
                SlideDialogKind::Comment,
                p,
                cx,
            ))));
        let word_art = (0..6)
            .map(|i| {
                (
                    format!("WordArt style {}", i + 1),
                    "insert.wordArt",
                    json!({"style":i}),
                )
            })
            .collect();
        ribbon = ribbon
            .child(group(
                ui::row()
                    .child(self.slide_button(
                        "insert.textBox",
                        "Text Box",
                        "text-box",
                        json!({}),
                        p,
                        cx,
                    ))
                    .child(self.slide_dialog_button(
                        "Header & Footer",
                        "header-footer",
                        SlideDialogKind::HeaderFooter,
                        p,
                        cx,
                    ))
                    .child(self.slides_menu_button("WordArt", "word-art", word_art, p, cx))
                    .child(self.slide_button(
                        "insert.dateTime",
                        "Date & Time",
                        "date-time",
                        json!({}),
                        p,
                        cx,
                    ))
                    .child(self.slide_button(
                        "insert.slideNumber",
                        "Slide Number",
                        "slide-number",
                        json!({}),
                        p,
                        cx,
                    )),
            ))
            .child(group(
                ui::row()
                    .child(self.slide_dialog_button(
                        "Equation",
                        "equation",
                        SlideDialogKind::Equation,
                        p,
                        cx,
                    ))
                    .child(self.slide_dialog_button(
                        "Symbol",
                        "symbol",
                        SlideDialogKind::Symbol,
                        p,
                        cx,
                    )),
            ));
        let mut media = ui::row();
        for (command, label, icon) in [
            ("insert.video", "Video", "video"),
            ("insert.audio", "Audio", "audio"),
        ] {
            media =
                media.child(self.show_start_button(command, label, icon, p).on_click(
                    cx.listener(move |this, _, _, cx| this.slides_insert_file(command, cx)),
                ));
        }
        ribbon.child(group(media))
    }
    fn slide_dialog_button(
        &self,
        label: &'static str,
        icon: &'static str,
        kind: SlideDialogKind,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.show_start_button(label, label, icon, p).on_click(
            cx.listener(move |this, _, window, cx| this.open_slide_dialog(kind, window, cx)),
        )
    }
    fn slides_insert_file(&mut self, command: &'static str, cx: &mut Context<Self>) {
        let anchor = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .map(|s| (s.uid, s.revision, s.selection.slide)),
            _ => None,
        };
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Insert".into()),
        });
        cx.spawn(async move |this,cx| {
            let Ok(Ok(Some(paths))) = picker.await else {return;};
            let Some(path) = paths.into_iter().next() else {return;};
            let read = cx.background_executor().spawn(async move {
                use base64::Engine as _;
                let bytes = crate::editors::read_document(&path)?;
                let name = path.file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default();
                Ok::<_,String>(json!({"name":name,"data":base64::engine::general_purpose::STANDARD.encode(bytes)}))
            }).await;
            let _ = this.update(cx,|this,cx| {
                let current = match &this.engine {
                    Engine::Slides(e) => e.session.active().map(|s| (s.uid, s.revision, s.selection.slide)),
                    _ => None,
                };
                match read {
                    Ok(params) if current == anchor => this.command(command,params,cx),
                    Ok(_) => this.status="The insertion slide changed. Choose Insert again on the intended slide.".into(),
                    Err(error) => this.status=error,
                }
                cx.notify();
            });
        }).detach();
    }
}
