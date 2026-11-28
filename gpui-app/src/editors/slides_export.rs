// Original Export presentation dialog from Slides ui-egui/dialogs.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
struct SlideExportDraft {
    format: &'static str,
    layout: &'static str,
    layout_open: bool,
    hidden: bool,
    focus: FocusHandle,
}
impl EditorView {
    fn slides_file_action(
        &mut self,
        command: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match command {
            "app.newPresentation" => cx.emit(EditorRequested::New(EditorKind::Slides)),
            "app.openPresentation" => cx.emit(EditorRequested::Open),
            "app.closePresentation" => window.dispatch_action(Box::new(crate::shell::CloseTab), cx),
            "app.savePresentation" => self.save(cx),
            "app.savePresentationAs" => self.save_as(cx),
            "app.exportPresentation" => {
                if self.saving || !self.flush_slides_view(cx) || !self.flush_slides_notes(cx) {
                    return true;
                }
                let focus = cx.focus_handle();
                window.focus(&focus);
                self.slides_ui.export = Some(SlideExportDraft {
                    format: "pdf",
                    layout: "slides",
                    layout_open: false,
                    hidden: false,
                    focus,
                });
                cx.notify();
            }
            _ => return false,
        }
        true
    }
    fn slides_file_button(&self, p: Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        button("slides-file", "File", p, ButtonVariant::Ghost).on_click(cx.listener(
            |this, _, _, cx| {
                this.slides_ui.menu = Some(SlideMenu {
                    title: "File",
                    choices: vec![
                        ("New Presentation".into(), "app.newPresentation", json!({})),
                        ("Open…".into(), "app.openPresentation", json!({})),
                        ("Close".into(), "app.closePresentation", json!({})),
                        ("Save".into(), "app.savePresentation", json!({})),
                        ("Save As…".into(), "app.savePresentationAs", json!({})),
                        ("Export…".into(), "app.exportPresentation", json!({})),
                        ("Properties".into(), "file.properties", json!({})),
                    ],
                });
                cx.notify();
            },
        ))
    }
    fn slides_export_dialog(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let draft = self.slides_ui.export.as_ref()?;
        let mut content = ui::column()
            .gap(scaled(5.))
            .child("Export the presentation as:");
        for (label, format) in [
            ("PDF document (.pdf)", "pdf"),
            ("PNG images (current slide)", "png"),
            ("PNG images (all slides)", "pngAll"),
            ("JPEG image (current slide)", "jpeg"),
            ("PowerPoint Presentation (.pptx)", "pptx"),
            ("Outline (.txt)", "outline"),
        ] {
            content = content.child(
                button(format, "", p, ButtonVariant::Ghost)
                    .h(scaled(23.))
                    .px(scaled(3.))
                    .text_size(scaled(12.5))
                    .font_weight(FontWeight::NORMAL)
                    .justify_start()
                    .child(ui::icon(
                        if draft.format == format {
                            "circle-dot"
                        } else {
                            "circle"
                        },
                        p.ink,
                        16.,
                    ))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(d) = &mut this.slides_ui.export {
                            d.format = format;
                        }
                        cx.notify();
                    })),
            );
        }
        if draft.format == "pdf" {
            content = content.child(ui::caption("Print layout:", p));
            let choices = [
                ("slides", "Full Page Slides"),
                ("notes", "Notes Pages"),
                ("h1", "Handouts (1 slide per page)"),
                ("h2", "Handouts (2 slides per page)"),
                ("h3", "Handouts (3 slides per page)"),
                ("h4", "Handouts (4 slides per page)"),
                ("h6", "Handouts (6 slides per page)"),
                ("h9", "Handouts (9 slides per page)"),
            ];
            let label = choices
                .iter()
                .find(|(value, _)| *value == draft.layout)
                .map(|(_, label)| *label)
                .unwrap_or("Full Page Slides");
            let mut layouts = ui::column().gap(scaled(2.)).child(
                button(
                    "slides-export-layout",
                    format!("{label} ▾"),
                    p,
                    ButtonVariant::Secondary,
                )
                .justify_start()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(d) = &mut this.slides_ui.export {
                        d.layout_open = !d.layout_open;
                    }
                    cx.notify();
                })),
            );
            if draft.layout_open {
                let mut options = ui::column().gap_0();
                for (value, label) in choices {
                    options = options.child(
                        button(
                            value,
                            label,
                            p,
                            if draft.layout == value {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(d) = &mut this.slides_ui.export {
                                d.layout = value;
                                d.layout_open = false;
                            }
                            cx.notify();
                        })),
                    );
                }
                layouts = layouts.child(
                    div()
                        .id("slides-pdf-layout-list")
                        .max_h(scaled(180.))
                        .overflow_y_scroll()
                        .child(options),
                );
            }
            content = content.child(layouts).child(
                button("slides-export-hidden", "", p, ButtonVariant::Ghost)
                    .h(scaled(23.))
                    .px(scaled(3.))
                    .text_size(scaled(12.5))
                    .font_weight(FontWeight::NORMAL)
                    .justify_start()
                    .child(ui::icon(
                        if draft.hidden { "check" } else { "square" },
                        p.ink,
                        16.,
                    ))
                    .child("Include hidden slides")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(d) = &mut this.slides_ui.export {
                            d.hidden = !d.hidden;
                        }
                        cx.notify();
                    })),
            );
        }
        let width = (f32::from(window.viewport_size().width) - 32.).clamp(240., 575.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .p(scaled(16.))
                .bg(gpui::black().opacity(0.2))
                .track_focus(&draft.focus)
                .tab_group()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "escape" {
                        this.slides_ui.export = None;
                        window.focus(&this.writer_focus);
                        cx.notify();
                    } else if e.keystroke.key == "enter" {
                        this.submit_slides_export(window, cx);
                    } else {
                        return;
                    }
                    cx.stop_propagation();
                }))
                .child(
                    ui::column()
                        .w(px(width))
                        .max_w_full()
                        .max_h_full()
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_lg()
                        .child(ui::section_header("Export", p))
                        .child(
                            div()
                                .id("slides-export-options")
                                .w_full()
                                .min_w_0()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(content.w_full()),
                        )
                        .child(
                            ui::row()
                                .justify_end()
                                .child(
                                    button(
                                        "slides-export-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| {
                                            this.slides_ui.export = None;
                                            window.focus(&this.writer_focus);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        "slides-export-submit",
                                        "Export",
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.submit_slides_export(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
    fn submit_slides_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let Some(draft) = self.slides_ui.export.take() else {
            return;
        };
        let Engine::Slides(editor) = &self.engine else {
            return;
        };
        let Some(active) = editor.session.active() else {
            return;
        };
        let (doc, slide) = (active.doc.clone(), active.selection.slide);
        let extension = match draft.format {
            "pngAll" => "png",
            "jpeg" => "jpg",
            "outline" => "txt",
            format => format,
        };
        let picker =
            cx.prompt_for_new_path(Path::new("."), Some(&format!("Presentation.{extension}")));
        let params = json!({"layout":if draft.layout.starts_with('h') {"handouts"} else {draft.layout},"perPage":draft.layout.strip_prefix('h').and_then(|v|v.parse::<usize>().ok()).unwrap_or(0),"includeHidden":draft.hidden});
        self.saving = true;
        window.focus(&self.writer_focus);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = picker.await else {
                let _ = this.update(cx, |this, cx| {
                    this.saving = false;
                    cx.notify();
                });
                return;
            };
            let task = cx.background_executor().spawn(async move {
                export_slides_copy(&doc, slide, draft.format, &params, &path)
            });
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.saving = false;
                this.status = match result {
                    Ok(paths) => format!(
                        "Exported {} file{}",
                        paths.len(),
                        if paths.len() == 1 { "" } else { "s" }
                    ),
                    Err(error) => error,
                };
                cx.notify();
            });
        })
        .detach();
    }
}
fn export_slides_copy(
    doc: &deckcraft_engine::model::Presentation,
    slide: usize,
    format: &str,
    params: &Value,
    path: &Path,
) -> Result<Vec<PathBuf>, String> {
    let images = matches!(format, "png" | "pngAll" | "jpeg");
    let indexes = if format == "pngAll" {
        (0..doc.slides.len()).collect::<Vec<_>>()
    } else {
        vec![slide]
    };
    if images
        && (indexes.iter().any(|i| *i >= doc.slides.len())
            || doc.slide_size.width * doc.slide_size.height * 4. > 32_000_000.
            || doc.slide_size.width * 2. > 32768.
            || doc.slide_size.height * 2. > 32768.)
    {
        return Err("Slide image exceeds the 32 megapixel export limit.".into());
    }
    let paths = if format == "pngAll" && indexes.len() > 1 {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        indexes
            .iter()
            .enumerate()
            .map(|(i, _)| path.with_file_name(format!("{stem}{}.{extension}", i + 1)))
            .collect::<Vec<_>>()
    } else {
        vec![path.to_owned()]
    };
    for path in &paths {
        if path.try_exists().map_err(|e| e.to_string())? {
            return Err(format!(
                "{} already exists. Choose a new export name.",
                path.display()
            ));
        }
    }
    for (i, target) in paths.iter().enumerate() {
        let bytes = if images {
            let image = deckcraft_engine::render::render_slide(
                doc,
                indexes[i],
                &deckcraft_engine::render::RenderOpts {
                    scale: 2.,
                    ..Default::default()
                },
            );
            if format == "jpeg" {
                image.to_jpeg(92)
            } else {
                image.to_png()
            }
        } else if format == "pdf" {
            deckcraft_engine::cmd::file::pdf_bytes(doc, params).map_err(|e| e.to_string())?
        } else {
            deckcraft_engine::cmd::file::save_bytes(doc, format).map_err(|e| e.to_string())?
        };
        if bytes.is_empty() {
            return Err("The presentation renderer returned no export data.".into());
        }
        if let Err(error) = crate::editors::write_copy(target, &bytes) {
            return Err(format!("Export stopped after {i} completed files: {error}"));
        }
    }
    Ok(paths)
}

#[cfg(test)]
mod slides_export_tests {
    use super::export_slides_copy;
    use serde_json::json;
    #[test]
    fn all_slide_image_export_preflights_collisions_and_keeps_original_numbering() {
        let mut editor = crate::editors::slides::SlidesEditor::new_document().unwrap();
        editor
            .command("slide.new", json!({"title":"Second export slide"}))
            .unwrap();
        let doc = editor.session.active().unwrap().doc.clone();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let folder = std::env::temp_dir().join(format!(
            "polymath-slide-export-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir(&folder).unwrap();
        let target = folder.join("Slide.png");
        let collision = folder.join("Slide2.png");
        std::fs::write(&collision, b"preserve existing destination").unwrap();
        assert!(export_slides_copy(&doc, 0, "pngAll", &json!({}), &target).is_err());
        assert!(!folder.join("Slide1.png").exists());
        assert_eq!(
            std::fs::read(&collision).unwrap(),
            b"preserve existing destination"
        );
        std::fs::remove_file(&collision).unwrap();
        let paths = export_slides_copy(&doc, 0, "pngAll", &json!({}), &target).unwrap();
        assert_eq!(
            paths,
            vec![folder.join("Slide1.png"), folder.join("Slide2.png")]
        );
        for path in paths {
            assert_eq!(
                image::image_dimensions(path).unwrap(),
                (
                    (doc.slide_size.width * 2.) as u32,
                    (doc.slide_size.height * 2.) as u32
                )
            );
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
