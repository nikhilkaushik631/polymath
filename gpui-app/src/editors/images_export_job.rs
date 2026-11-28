//! Export dialog lifecycle, original presets and cancellable native batch work.
use super::*;
use lightcraft_engine::export::{Destination, ExportOptions};
use std::{sync::Mutex, time::Duration};

impl ImagesView {
    pub(super) fn open_export(&mut self, cx: &mut Context<Self>) {
        if self.exporting
            || self.importing
            || self.processing
            || self.editor.session.active().is_none()
        {
            return;
        }
        self.end_slider(cx);
        self.menu = None;
        let mut dialog = export_options::ExportDialog::new(self.dark, cx);
        if let Some(params) = &self.editor.session.last_export {
            if let Ok(options) = ExportOptions::from_params(params) {
                dialog.set_options(options, cx);
            }
            if let Some(folder) = params.get("dir").and_then(Value::as_str) {
                if let Some(input) = dialog.fields.get("folder") {
                    input.update(cx, |input, cx| input.set_text(folder, cx));
                }
            }
        }
        self.export_dialog = Some(dialog);
        cx.notify();
    }
    pub(super) fn close_export_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.export_dialog = None;
        window.focus(&self.focus);
        cx.notify();
    }
    pub(super) fn save_export_preset(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &self.export_dialog else {
            return;
        };
        let name = dialog.text("presetName", cx);
        let result = dialog.selected_options(cx).and_then(|options| {
            self.editor.command(
                "export.savePreset",
                json!({"name":name,"params":options.to_json()}),
            )
        });
        match result {
            Ok(_) => {
                self.editor.session.catalog.revision =
                    self.editor.session.catalog.revision.wrapping_add(1);
                self.status = "Export preset saved".into();
            }
            Err(error) => {
                if let Some(dialog) = &mut self.export_dialog {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn delete_export_preset(&mut self, name: &str, cx: &mut Context<Self>) {
        match self
            .editor
            .command("export.deletePreset", json!({"name":name}))
        {
            Ok(_) => {
                self.editor.session.catalog.revision =
                    self.editor.session.catalog.revision.wrapping_add(1);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.export_dialog {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn start_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        let Some(dialog) = &self.export_dialog else {
            return;
        };
        let folder = dialog.text("folder", cx);
        let selected = dialog.selected_options(cx).and_then(|options| {
            let path = std::path::Path::new(&folder);
            if !path.is_absolute() || !path.is_dir() {
                return Err("Choose an existing export folder.".into());
            }
            if options
                .watermark
                .as_ref()
                .is_some_and(|w| dialog.graphic && w.image.is_empty())
            {
                return Err("Choose a watermark graphic.".into());
            }
            Ok(options)
        });
        let options = match selected {
            Ok(options) => options,
            Err(error) => {
                if let Some(dialog) = &mut self.export_dialog {
                    dialog.error = error;
                }
                cx.notify();
                return;
            }
        };
        let mut params = options.to_json();
        params["dir"] = json!(folder);
        self.editor.session.last_export = Some(params);
        self.editor.session.catalog.revision = self.editor.session.catalog.revision.wrapping_add(1);
        let catalog = self.editor.session.catalog.clone();
        let selection = self.editor.session.selection.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.export_cancel = Some(cancel.clone());
        self.exporting = true;
        let progress = Arc::new(Mutex::new(export_engine::ExportProgress::default()));
        self.export_progress = Some(progress.clone());
        self.close_export_dialog(window, cx);
        self.status = "Preparing export…".into();
        let task = ImagesEditor::work(move || {
            export_engine::run(
                catalog,
                selection,
                options,
                Destination {
                    dir: folder,
                    exact: None,
                },
                cancel,
                progress,
            )
        });
        let timer = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                timer.timer(Duration::from_millis(180)).await;
                if !this
                    .update(cx, |this, cx| {
                        if this.export_progress.is_some() {
                            cx.notify();
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.exporting = false;
                this.export_cancel = None;
                this.export_progress = None;
                this.status = match result {
                    Err(error) => error,
                    Ok(result) => export_summary(&result),
                };
                this.process_pending_open(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn export_progress_text(&self) -> String {
        self.export_progress
            .as_ref()
            .and_then(|p| p.lock().ok())
            .map(|p| format!("Exporting {} of {}: {}", p.completed, p.total, p.file))
            .unwrap_or_else(|| "Exporting image…".into())
    }
}
fn export_summary(result: &export_engine::ExportResult) -> String {
    let written = result
        .files
        .iter()
        .filter(|file| file.get("path").is_some())
        .count();
    let skipped = result
        .files
        .iter()
        .filter(|file| file.get("skipped").is_some())
        .count();
    let errors: Vec<_> = result
        .files
        .iter()
        .filter_map(|file| file.get("error").and_then(Value::as_str))
        .collect();
    let mut message = format!(
        "{}: {written} exported, {skipped} skipped, {} failed",
        if result.cancelled {
            "Export cancelled"
        } else {
            "Export complete"
        },
        errors.len()
    );
    if let Some(error) = errors.first() {
        message.push_str(&format!(". {error}"));
    }
    if let Some(post) = &result.postprocess {
        if let Some(error) = post.get("error").and_then(Value::as_str) {
            message.push_str(&format!(". Apple Photos: {error}"));
        } else if let Some(imported) = post.get("imported") {
            message.push_str(&format!(". Added to Apple Photos: {imported}"));
        }
        if let Some(warning) = post.get("warning").and_then(Value::as_str) {
            message.push_str(&format!(". {warning}"));
        }
    }
    message
}
