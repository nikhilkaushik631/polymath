//! Native form/comment data pickers and original supported export formats.
use super::*;
use pdfcraft_engine::DataFormat;

pub(super) struct DataExport {
    comments: bool,
    format: DataFormat,
    focus: FocusHandle,
    pub(super) focus_pending: bool,
    error: Option<String>,
}
impl DataExport {
    pub(super) fn focus(&self, window: &mut Window) {
        window.focus(&self.focus);
    }
}
impl PdfView {
    pub(crate) fn route_form_data(&mut self, command: &str, cx: &mut Context<Self>) -> bool {
        if !matches!(
            command,
            "form.import_data"
                | "form.export_data"
                | "form.merge_data"
                | "comment.import"
                | "comment.export"
        ) {
            return false;
        }
        if self.busy || self.field_dirty || self.form_editor.has_properties() {
            self.notice = Some("Finish the current operation and apply field changes first".into());
            cx.notify();
            return true;
        }
        match command {
            "form.export_data" | "comment.export" => {
                self.form_editor.data_export = Some(DataExport {
                    comments: command == "comment.export",
                    format: DataFormat::Xfdf,
                    focus: cx.focus_handle(),
                    focus_pending: true,
                    error: None,
                });
            }
            "form.merge_data" => self.merge_data_picker(cx),
            _ => self.import_data_picker(cx),
        }
        cx.notify();
        true
    }
    fn import_data_picker(&mut self, cx: &mut Context<Self>) {
        if !self.editable {
            self.notice = Some("Open the original PDF to import data".into());
            return;
        }
        let prompt = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Import XFDF, FDF, XML, CSV or text data".into()),
        });
        self.busy = true;
        cx.emit(Changed);
        cx.spawn(async move |this, cx| {
            let result = prompt.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                cx.emit(Changed);
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            this.form_operation(
                                move |doc| {
                                    doc.import_data_path(&path)?;
                                    Ok(Some(format!("Imported data from {}", path.display())))
                                },
                                false,
                                cx,
                            );
                        }
                    }
                    Ok(Err(error)) => this.notice = Some(error.to_string()),
                    _ => {}
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn export_data_picker(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(dialog) = &self.form_editor.data_export else {
            return;
        };
        let comments = dialog.comments;
        let extension = format_extension(dialog.format);
        let suggested = format!(
            "{}.{}",
            if comments { "Comments" } else { "Form data" },
            extension
        );
        let directory = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let prompt = cx.prompt_for_new_path(&directory, Some(&suggested));
        let session = self.session.clone();
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = match prompt.await {
                Ok(Ok(Some(path))) => {
                    cx.background_executor()
                        .spawn(async move {
                            session
                                .lock()
                                .map_err(|_| "The PDF session could not be accessed".to_owned())?
                                .export_data_copy(&path, comments)?;
                            Ok(Some(path))
                        })
                        .await
                }
                Ok(Err(error)) => Err(error.to_string()),
                _ => Ok(None),
            };
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(Some(path)) => {
                        this.form_editor.data_export = None;
                        this.notice = Some(format!("Exported to {}", path.display()));
                        this.advanced_focus = true;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        if let Some(dialog) = &mut this.form_editor.data_export {
                            dialog.error = Some(error)
                        }
                    }
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn merge_data_picker(&mut self, cx: &mut Context<Self>) {
        let prompt = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select FDF, XFDF or PDF forms to merge".into()),
        });
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = match prompt.await {
                Ok(Ok(Some(paths))) => {
                    cx.background_executor()
                        .spawn(async move {
                            PdfDocument::merge_form_data(&paths)
                                .map(|bytes| Some((bytes, paths.len())))
                        })
                        .await
                }
                Ok(Err(error)) => Err(error.to_string()),
                _ => Ok(None),
            };
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                cx.emit(Changed);
                match result {
                    Ok(Some((bytes, count))) => this.save_merged_data(Arc::new(bytes), count, cx),
                    Ok(None) => {}
                    Err(error) => this.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn save_merged_data(&mut self, bytes: Arc<Vec<u8>>, count: usize, cx: &mut Context<Self>) {
        let directory = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let prompt = cx.prompt_for_new_path(&directory, Some("report.csv"));
        self.busy = true;
        cx.emit(Changed);
        cx.spawn(async move |this, cx| {
            let result = match prompt.await {
                Ok(Ok(Some(path))) => {
                    cx.background_executor()
                        .spawn(async move {
                            PdfDocument::save_form_data(&path, &bytes)?;
                            Ok(Some(path))
                        })
                        .await
                }
                Ok(Err(error)) => Err(error.to_string()),
                _ => Ok(None),
            };
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(Some(path)) => {
                        this.notice = Some(format!("Merged {count} files into {}", path.display()))
                    }
                    Ok(None) => {}
                    Err(error) => this.notice = Some(error),
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    pub(crate) fn form_data_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(dialog) = &self.form_editor.data_export else {
            return div().into_any_element();
        };
        let p = self.palette();
        let mut body = div().flex().flex_col().gap(scaled(10.));
        let mut choices = div().flex().flex_wrap().gap(scaled(5.));
        for (index, (format, label)) in [
            (DataFormat::Xfdf, "XFDF"),
            (DataFormat::Fdf, "FDF"),
            (DataFormat::Xml, "XML"),
            (DataFormat::Csv, "CSV"),
            (DataFormat::Txt, "Text"),
        ]
        .into_iter()
        .enumerate()
        {
            if dialog.comments && !matches!(format, DataFormat::Xfdf | DataFormat::Fdf) {
                continue;
            }
            choices = choices.child(
                ui::button(
                    ("pdf-data-format", index),
                    label,
                    p,
                    if dialog.format == format {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.busy {
                        if let Some(dialog) = &mut this.form_editor.data_export {
                            dialog.format = format;
                        }
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(ui::caption("File format", p)).child(choices);
        if let Some(error) = &dialog.error {
            body = body.child(div().text_color(p.danger).child(error.clone()));
        }
        let mut actions = div().flex().justify_end().gap(scaled(8.));
        if self.busy {
            actions = actions.child(ui::caption("Exporting…", p));
        } else {
            actions = actions
                .child(
                    ui::button("pdf-data-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.form_editor.data_export = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    ui::button("pdf-data-export", "Export…", p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.export_data_picker(cx))),
                );
        }
        div()
            .id("pdf-data-backdrop")
            .key_context("PdfFieldProperties")
            .track_focus(&dialog.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(gpui::black().opacity(0.25))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.busy {
                    this.form_editor.data_export = None;
                    window.focus(&this.focus);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(scaled(14.))
                    .w(scaled(460.))
                    .max_w_full()
                    .max_h_full()
                    .p(scaled(18.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(8.))
                    .shadow_lg()
                    .child(
                        div()
                            .text_size(scaled(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(if dialog.comments {
                                "Export comments"
                            } else {
                                "Export form data"
                            }),
                    )
                    .child(body)
                    .child(actions),
            )
            .into_any_element()
    }
}
fn format_extension(format: DataFormat) -> &'static str {
    match format {
        DataFormat::Xfdf => "xfdf",
        DataFormat::Fdf => "fdf",
        DataFormat::Xml => "xml",
        DataFormat::Csv => "csv",
        DataFormat::Txt => "txt",
    }
}
