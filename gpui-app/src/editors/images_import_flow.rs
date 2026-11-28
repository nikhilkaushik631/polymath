//! Explicit review scanning, durable import handoff, and recovery/cancellation lifecycle.
use super::*;
use lightcraft_engine::import::{ScanInput, ScanProgress, scan_with};

impl ImagesView {
    pub(super) fn begin_import_review(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if self.importing
            || self.saving
            || self.processing
            || self.import_dialog.is_some()
            || paths.is_empty()
        {
            return;
        }
        if let Some(error) = &self.library_load_error {
            self.status = error.clone();
            cx.notify();
            return;
        }
        self.end_slider(cx);
        self.end_mask_drag(cx);
        let sources = paths
            .into_iter()
            .map(|path| path.to_string_lossy().to_string())
            .collect::<Vec<_>>();
        let (input, paths) = ScanInput::new(&mut self.editor.session, &sources);
        let progress = Arc::new(ScanProgress::default());
        self.import_cancel = Some(progress.cancel.clone());
        self.import_scan = Some(progress.clone());
        self.importing = true;
        self.import_generation = self.import_generation.wrapping_add(1);
        let generation = self.import_generation;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(150)).await;
                let active = this.update(cx, |this, cx| {
                    let active = this.import_scan.is_some() && this.import_generation == generation;
                    if active {
                        cx.notify();
                    }
                    active
                });
                if !matches!(active, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        let work_progress = progress.clone();
        let task = ImagesEditor::work(move || Ok(scan_with(input, &paths, &work_progress)));
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.import_cancel = None;
                this.import_scan = None;
                this.importing = false;
                if progress.cancel.load(Ordering::Relaxed) {
                    this.status = "Import scan cancelled".into();
                } else {
                    match result {
                        Ok(output) if !output.candidates.is_empty() => {
                            this.editor.session.import_probes = output.probes;
                            let mut review = import_options::ImportReview::new(output.candidates);
                            review.set_trashed(
                                review
                                    .candidates
                                    .iter()
                                    .map(|candidate| {
                                        candidate.duplicate.is_some()
                                            && candidate.existing.is_some_and(|id| {
                                                this.editor
                                                    .session
                                                    .catalog
                                                    .photo(lightcraft_engine::catalog::PhotoId(id))
                                                    .is_some_and(|photo| photo.deleted)
                                            })
                                    })
                                    .collect(),
                            );
                            review.sources = sources;
                            this.import_dialog = Some(import_state::ImportDialog::new(
                                review, generation, this.dark, cx,
                            ));
                            this.status.clear();
                        }
                        Ok(_) => this.status = "No photos found".into(),
                        Err(error) => this.status = error,
                    }
                }
                if this.import_dialog.is_none() {
                    this.process_pending_open(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn cancel_import_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.import_dialog = None;
        window.focus(&self.focus);
        self.process_pending_open(cx);
        cx.notify();
    }
    pub(super) fn submit_import_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.importing || self.saving || self.processing {
            return;
        }
        let Some(dialog) = &self.import_dialog else {
            return;
        };
        if dialog.review.selected_paths().is_empty() {
            return;
        }
        let (_, params) = match dialog.selected(cx) {
            Ok(selected) => selected,
            Err(error) => {
                if let Some(dialog) = &mut self.import_dialog {
                    dialog.error = error;
                }
                cx.notify();
                return;
            }
        };
        let catalog_path = match ImagesEditor::catalog_path() {
            Ok(path) => path,
            Err(error) => {
                if let Some(dialog) = &mut self.import_dialog {
                    dialog.error = error;
                }
                cx.notify();
                return;
            }
        };
        if catalog_path.is_none() && params["mode"].as_str() != Some("add") {
            if let Some(dialog) = &mut self.import_dialog {
                dialog.error = "Copy and Move require a persistent Images library.".into();
            }
            cx.notify();
            return;
        }
        self.end_slider(cx);
        self.end_mask_drag(cx);
        self.pause_autosave();
        let baseline = self.editor.saved_snapshot();
        let configuration = self.editor.import_configuration();
        let recoverable = catalog_path.is_some();
        let cancel = Arc::new(AtomicBool::new(false));
        self.import_cancel = Some(cancel.clone());
        self.importing = true;
        self.import_dialog = None;
        window.focus(&self.focus);
        let task = ImagesEditor::work(move || {
            ImagesEditor::reviewed_import(baseline, configuration, params, catalog_path, &cancel)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.import_cancel = None;
                this.importing = false;
                match result {
                    Ok(result) => {
                        let report = this.editor.apply_reviewed_import(result);
                        let count = |key: &str| report[key].as_array().map_or(0, Vec::len);
                        this.status = format!(
                            "Imported {} · Restored {} · Duplicates {} · Failed {}",
                            count("imported"),
                            count("restored"),
                            count("duplicates"),
                            count("failed")
                        );
                        if count("kept") > 0 {
                            this.status
                                .push_str(&format!(" · {} originals kept", count("kept")));
                        }
                        this.library = true;
                        this.import_recovery = None;
                        this.thumbnails.clear();
                        this.thumbnail_failed.clear();
                        this.source_for_active();
                        this.refresh(cx);
                    }
                    Err(error) => {
                        this.status = error.clone();
                        if recoverable {
                            this.import_recovery = Some(error);
                            this.importing = true;
                        }
                    }
                }
                if this.import_recovery.is_none() {
                    this.process_pending_open(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn retry_import_recovery(&mut self, cx: &mut Context<Self>) {
        if self.import_cancel.is_some() {
            return;
        }
        self.importing = true;
        self.import_cancel = Some(Arc::new(AtomicBool::new(false)));
        let task = ImagesEditor::work(ImagesEditor::recover_import);
        cx.spawn(async move|this,cx| {
            let result=task.await;
            let _=this.update(cx,|this,cx| {
                this.import_cancel=None;
                match result {
                    Ok(saved)=> {
                        if let Some(saved)=saved {this.editor.apply_recovered_import(&saved);}
                        this.import_recovery=None;this.library_load_error=None;this.importing=false;
                        this.status="Pending import checked; original files and library records were preserved.".into();
                        this.source_for_active();this.thumbnails.clear();this.thumbnail_failed.clear();this.refresh(cx);this.process_pending_open(cx);
                    }
                    Err(error)=>{this.import_recovery=Some(error.clone());this.status=error;this.importing=true;}
                }
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
    pub(super) fn import_status(&self) -> String {
        if let Some(error) = &self.import_recovery {
            return format!("Import recovery required: {error}");
        }
        if let Some(progress) = &self.import_scan {
            let total = progress.total.load(Ordering::Relaxed);
            let done = progress.done.load(Ordering::Relaxed);
            if total == 0 {
                "Looking for photos…".into()
            } else {
                format!("Scanning photos… {done} / {total}")
            }
        } else {
            "Importing photos…".into()
        }
    }
}
