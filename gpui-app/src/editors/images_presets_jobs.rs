//! Explicit native file pickers and bounded preset/profile worker jobs.
use super::*;
impl ImagesView {
    pub(super) fn import_presets(&mut self, cx: &mut Context<Self>) {
        if self.importing || self.processing || self.presets.picking {
            return;
        }
        self.presets.picking = true;
        self.presets.context = None;
        let generation = self.write_generation;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: true,
            prompt: Some("Import Profiles & Presets".into()),
        });
        cx.spawn(async move |this, cx| {
            let paths = match picker.await {
                Ok(Ok(Some(paths))) => paths,
                _ => {
                    let _ = this.update(cx, |this, cx| {
                        this.presets.picking = false;
                        cx.notify();
                    });
                    return;
                }
            };
            let prepared = this.update(cx, |this, cx| {
                this.presets.picking = false;
                if this.write_generation != generation || this.importing || this.processing {
                    return None;
                }
                let cancel = Arc::new(AtomicBool::new(false));
                this.presets.job = Some(cancel.clone());
                this.processing = true;
                this.status = "Importing profiles and presets…".into();
                cx.notify();
                Some((this.editor.preset_state(), cancel))
            });
            let Ok(Some((state, cancel))) = prepared else {
                return;
            };
            let result = ImagesEditor::work(move || {
                ImagesEditor::prepare_preset_import(state, paths, &cancel)
            })
            .await;
            let _ = this.update(cx, |this, cx| {
                this.presets.job = None;
                this.processing = false;
                if this.write_generation != generation {
                    cx.notify();
                    return;
                }
                match result {
                    Ok(result) => {
                        let report = this.editor.apply_preset_import(result);
                        let count = report["imported"].as_array().map_or(0, Vec::len);
                        let profiles = report["profiles"].as_array().map_or(0, Vec::len);
                        let skipped = report["skipped"].as_u64().unwrap_or(0);
                        let failed = report["failed"].as_array().cloned().unwrap_or_default();
                        this.status = format!("Imported {count} presets and {profiles} profiles");
                        if skipped > 0 {
                            this.status
                                .push_str(&format!(" · {skipped} duplicates skipped"));
                        }
                        if !failed.is_empty() {
                            this.status.push_str(&format!(
                                "; {} files could not be imported: {}",
                                failed.len(),
                                failed
                                    .iter()
                                    .map(|row| row.to_string())
                                    .collect::<Vec<_>>()
                                    .join("; ")
                            ));
                        }
                        this.presets.open = true;
                    }
                    Err(error) => this.status = error,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn export_presets(&mut self, group: Option<String>, cx: &mut Context<Self>) {
        if self.importing || self.processing || self.presets.picking {
            return;
        }
        let presets = match self.editor.export_preset_data(group.as_deref()) {
            Ok(value) => value,
            Err(error) => {
                self.status = error;
                cx.notify();
                return;
            }
        };
        let sources = self.editor.preset_protected_paths();
        let name = format!(
            "{}.lcpreset",
            group.as_deref().unwrap_or("LightCraft Presets")
        );
        self.presets.picking = true;
        self.presets.context = None;
        let generation = self.write_generation;
        let picker = cx.prompt_for_new_path(std::path::Path::new("."), Some(&name));
        cx.spawn(async move |this, cx| {
            let path = match picker.await {
                Ok(Ok(Some(path))) => path,
                _ => {
                    let _ = this.update(cx, |this, cx| {
                        this.presets.picking = false;
                        cx.notify();
                    });
                    return;
                }
            };
            let prepared = this.update(cx, |this, cx| {
                this.presets.picking = false;
                if this.write_generation != generation || this.importing || this.processing {
                    return None;
                }
                let cancel = Arc::new(AtomicBool::new(false));
                this.presets.job = Some(cancel.clone());
                this.processing = true;
                this.status = "Exporting presets…".into();
                cx.notify();
                Some(cancel)
            });
            let Ok(Some(cancel)) = prepared else {
                return;
            };
            let count = presets.len();
            let result = ImagesEditor::work(move || {
                ImagesEditor::write_preset_export(path, presets, sources, &cancel)
            })
            .await;
            let _ = this.update(cx, |this, cx| {
                this.presets.job = None;
                this.processing = false;
                this.status = match result {
                    Ok(path) => format!("Exported {count} presets to {}", path.display()),
                    Err(error) => error,
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
