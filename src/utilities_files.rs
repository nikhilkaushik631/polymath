//! Native file workspaces: one bounded family worker, explicit selections only.
//! The UI receives opaque identities. Paths never enter the inline tool API.
use super::{clipboard, form_style};
use crate::{Workspace, ui_kit};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "utilities_files/backend.rs"]
mod backend;
#[path = "utilities_files/io.rs"]
pub(super) mod file_io;
#[path = "utilities_files/model.rs"]
pub(super) mod model;
#[path = "utilities_files/worker.rs"]
mod worker;
#[path = "utilities_files/workspace.rs"]
mod workspace;

use model::{FileId, Intent, Operation, ResultSet, Route, SelectionTarget, State, Ticket};
use worker::{Context, Outcome, Worker};

const HANDLE_BUDGET: usize = 256;
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
type Live = BTreeMap<u64, BTreeSet<FileId>>;

pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}
fn route(id: &str) -> Option<Route> {
    Some(match id {
        "file-hash" => Route::Hash,
        "file-compare" => Route::Compare,
        "file-size-analyzer" => Route::Size,
        "folder-inspector" => Route::Folder,
        "hex-viewer" => Route::Hex,
        "zip-create" => Route::Zip,
        _ => return None,
    })
}
fn selected_ids(state: &State) -> BTreeSet<FileId> {
    state
        .files
        .iter()
        .chain(state.compare_a.iter())
        .chain(state.compare_b.iter())
        .chain(state.hex_file.iter())
        .chain(state.archive_file.iter())
        .map(|file| file.id)
        .collect()
}
#[derive(Default)]
struct Family {
    stores: BTreeMap<u64, backend::Backend>,
}
impl Family {
    fn reconcile(&mut self, live: &Live) {
        self.stores
            .retain(|instance, _| live.contains_key(instance));
        for (instance, keep) in live {
            if let Some(store) = self.stores.get_mut(instance) {
                store.prune_authority(keep);
            }
        }
    }
    fn store(&mut self, ticket: Ticket) -> &mut backend::Backend {
        self.stores
            .entry(ticket.instance)
            .or_insert_with(|| backend::Backend::new(ticket.instance))
    }
    fn handles(&self) -> usize {
        self.stores
            .values()
            .map(backend::Backend::authority_handle_count)
            .sum()
    }
}
enum Reply {
    Selection {
        target: SelectionTarget,
        rows: Vec<model::SelectedFile>,
        append: bool,
    },
    Result(ResultSet),
    Filter(model::FilterRequest, Vec<usize>),
    Copied,
    Dismissed,
    Reconciled,
}
enum ActiveKind {
    Read,
    Preserve,
    Filter(model::FilterRequest),
    Reconcile,
}
#[derive(Default)]
pub(super) struct Service {
    states: BTreeMap<&'static str, State>,
    worker: Option<Worker<Family, Reply>>,
    filters: BTreeMap<u64, model::FilterRequest>,
    reconcile: bool,
    active: Option<ActiveKind>,
}
impl Service {
    pub fn prepare(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if !self.states.contains_key(route.id()) {
            let instance = NEXT_INSTANCE
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
                .map_err(|_| "File workspace identifiers exhausted; restart Polymath.")?;
            self.states.insert(route.id(), State::new(route, instance));
        }
        if self.worker.is_none() {
            self.worker = Some(Worker::new(Family::default()).map_err(|error| error.to_string())?);
        }
        Ok(())
    }
    pub fn busy(&self) -> bool {
        self.worker.as_ref().is_some_and(|worker| {
            worker.busy() || (worker.available() && (self.reconcile || !self.filters.is_empty()))
        })
    }
    pub fn has_work(&self, id: &str) -> bool {
        self.states
            .get(id)
            .is_some_and(|state| state.dirty || state.busy())
    }
    pub fn has_any_work(&self) -> bool {
        self.busy() || self.states.values().any(|state| state.dirty)
    }
    pub fn release(&mut self, id: &str) {
        if let Some(state) = self.states.remove(id) {
            if let Some((ticket, _)) = state.job {
                if let Some(worker) = &self.worker {
                    let _ = worker.cancel(ticket);
                }
            }
            self.filters.remove(&state.instance);
            self.reconcile = true;
        }
    }
    fn live(&self) -> Live {
        self.states
            .values()
            .map(|state| (state.instance, selected_ids(state)))
            .collect()
    }
    fn submit(
        &mut self,
        ticket: Ticket,
        task: impl FnOnce(&mut Family, &mut Context) -> Result<Reply, String> + Send + 'static,
    ) -> Result<(), String> {
        let live = self.live();
        self.worker
            .as_mut()
            .ok_or("File worker is unavailable.")?
            .submit(ticket, move |family, context| {
                family.reconcile(&live);
                task(family, context)
            })?;
        self.active = Some(ActiveKind::Read);
        Ok(())
    }
    fn submit_preserving(
        &mut self,
        ticket: Ticket,
        task: impl FnOnce(&mut Family, &mut Context) -> Result<Reply, String> + Send + 'static,
    ) -> Result<(), String> {
        let result = self.submit(ticket, task);
        if result.is_ok() {
            self.active = Some(ActiveKind::Preserve);
        }
        result
    }
    fn preserve_failure(&mut self, ticket: Ticket, error: String) {
        if let Some(state) = self.finish_non_result(ticket) {
            state.error = Some(error);
        }
    }
    fn state_for(&mut self, ticket: Ticket) -> Option<&mut State> {
        self.states
            .values_mut()
            .find(|state| state.instance == ticket.instance)
    }
    fn fail(&mut self, ticket: Ticket, error: String) {
        if let Some(state) = self.state_for(ticket) {
            state.accept(ticket, Err(error));
        }
    }
    fn begin(&mut self, id: &str) -> Result<Ticket, String> {
        if self.busy() {
            return Err("Finish or cancel the current file operation first.".into());
        }
        let state = self.states.get_mut(id).ok_or("Open a file tool first.")?;
        if state.confirmation.is_some() {
            return Err("Keep or clear the current work before selecting files.".into());
        }
        state.begin()
    }
    fn finish_non_result(&mut self, ticket: Ticket) -> Option<&mut State> {
        let state = self.state_for(ticket)?;
        if state
            .job
            .as_ref()
            .is_none_or(|(active, _)| *active != ticket)
        {
            return None;
        }
        state.job = None;
        (state.current_ticket() == ticket).then_some(state)
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        let progress = self
            .worker
            .as_ref()
            .and_then(|worker| worker.take_progress().ok().flatten());
        if let Some((ticket, progress)) = progress {
            if let Some(state) = self.state_for(ticket) {
                state.update_progress(ticket, progress);
            }
        }
        let event = self.worker.as_mut().and_then(Worker::poll);
        if let Some(event) = event {
            let kind = self.active.take();
            match event.outcome {
                Outcome::Complete(Reply::Reconciled) => {}
                Outcome::Complete(Reply::Filter(request, indices)) => {
                    if let Some(state) = self.state_for(event.ticket) {
                        state.accept_filter(&request, indices);
                    }
                }
                Outcome::Complete(reply) => {
                    self.reconcile = true;
                    match reply {
                        Reply::Result(result) => {
                            if let Some(state) = self.state_for(event.ticket) {
                                state.accept(event.ticket, Ok(result));
                            }
                        }
                        Reply::Selection {
                            target,
                            rows,
                            append,
                        } => {
                            if let Some(state) = self.finish_non_result(event.ticket) {
                                if let Err(error) = state.accept_selection(target, rows, append) {
                                    state.error = Some(error);
                                }
                            }
                        }
                        Reply::Copied => {
                            if let Some(state) = self.finish_non_result(event.ticket) {
                                state.notice = Some("Copied.".into());
                            }
                        }
                        Reply::Dismissed => {
                            self.finish_non_result(event.ticket);
                        }
                        Reply::Filter(..) | Reply::Reconciled => {}
                    }
                }
                Outcome::Cancelled => {
                    self.reconcile = true;
                    if let Some(state) = self.state_for(event.ticket) {
                        state.cancelled(event.ticket);
                    }
                }
                Outcome::Failed(error) => {
                    self.reconcile = true;
                    match kind {
                        Some(ActiveKind::Filter(request)) => {
                            if let Some(state) = self.state_for(event.ticket) {
                                state.accept_filter_error(&request, error);
                            }
                        }
                        Some(ActiveKind::Preserve) => self.preserve_failure(event.ticket, error),
                        Some(ActiveKind::Reconcile) => {}
                        _ => self.fail(event.ticket, error),
                    }
                }
            }
            ctx.request_repaint();
        }
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.available() && !worker.busy())
        {
            if self.reconcile {
                self.reconcile = false;
                let ticket = self
                    .states
                    .values()
                    .next()
                    .map(State::current_ticket)
                    .unwrap_or(Ticket {
                        instance: 0,
                        revision: 0,
                        generation: 0,
                    });
                if self.submit(ticket, |_, _| Ok(Reply::Reconciled)).is_err() {
                    self.reconcile = true;
                } else {
                    self.active = Some(ActiveKind::Reconcile);
                }
            } else if let Some((_, request)) = self.filters.pop_first() {
                let ticket = request.source;
                let failure_request = request.clone();
                let result = self.submit(ticket, move |family, context| {
                    let indices = family.store(ticket).filter(request.clone(), context)?;
                    Ok(Reply::Filter(request, indices))
                });
                match result {
                    Ok(()) => self.active = Some(ActiveKind::Filter(failure_request)),
                    Err(error) => {
                        if let Some(state) = self.state_for(ticket) {
                            state.accept_filter_error(&failure_request, error);
                        }
                    }
                }
            }
        }
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
    pub fn inspect(&self, id: &str) -> Option<serde_json::Value> {
        let state = self.states.get(id)?;
        let kind = state.result.as_ref().map(|result| match result {
            ResultSet::Hashes(_) => "hashes",
            ResultSet::TextHash(_) => "text-hash",
            ResultSet::Compare(_) => "comparison",
            ResultSet::Metadata(_) => "metadata",
            ResultSet::Hex(_) => "hex",
            ResultSet::Archive(_) => "archive",
            ResultSet::Published(_) => "published",
        });
        let row_count = state.result.as_ref().map(|result| match result {
            ResultSet::Hashes(rows) => rows.len(),
            ResultSet::Archive(rows) => rows.len(),
            ResultSet::Metadata(report) => report.summary.largest_files.len(),
            _ => 1,
        });
        let filter_kind = match state.route {
            Route::Size | Route::Folder => Some(model::FilterKind::Metadata(state.summary)),
            Route::Zip if state.zip.mode == model::ZipMode::Extract => {
                Some(model::FilterKind::Archive)
            }
            _ => None,
        };
        let filter = filter_kind.map(|kind| serde_json::json!({
            "ready":state.filtered_ready(kind), "failed":state.filter_error_for(kind).is_some(),
            "visible_count": if state.filtered_ready(kind) { Some(match kind { model::FilterKind::Archive => state.filtered_archive.len(), _ => state.filtered_metadata.len() }) } else { None },
        }));
        let hex = match &state.result {
            Some(ResultSet::Hex(report)) => Some(
                serde_json::json!({"offset":report.window.offset.to_string(),"window_bytes":report.window.bytes.len().to_string()}),
            ),
            _ => None,
        };
        // No paths, selected filenames, text/HMAC input or secret in inspection.
        Some(
            serde_json::json!({"tool": id, "selected_count": selected_ids(state).len(), "running":state.busy(), "has_result":state.result.is_some(), "has_error":state.error.is_some(), "output_created":state.publication.is_some(),
                "result_kind":kind,"result_rows":row_count,"filter":filter,"hex":hex,
                "result_source":state.result_source.map(|source| serde_json::json!({"instance":source.instance,"revision":source.revision,"generation":source.generation})),
                "publication":state.publication.as_ref().map(|p| serde_json::json!({"complete":p.complete,"failed":p.failed,"skipped":p.skipped,"bytes":p.bytes.to_string(),"warning":p.warning.is_some()})),
            }),
        )
    }
    pub fn accept_drop(&mut self, id: &str, paths: Vec<PathBuf>) -> Result<(), String> {
        let state = self.states.get(id).ok_or("Open a file tool first.")?;
        let target = match state.route {
            Route::Hex => SelectionTarget::Hex,
            Route::Compare if state.compare_a.is_none() => SelectionTarget::CompareA,
            Route::Compare => SelectionTarget::CompareB,
            Route::Zip if state.zip.mode == model::ZipMode::Extract => SelectionTarget::Archive,
            _ => SelectionTarget::Batch,
        };
        let ticket = self.begin(id)?;
        let result = self.submit_preserving(ticket, move |family, context| {
            admit(family, context, paths, target, true)
        });
        if let Err(error) = &result {
            self.preserve_failure(ticket, error.clone());
        }
        result
    }
    fn dispatch(
        &mut self,
        id: &'static str,
        intent: Intent,
        frame: &eframe::Frame,
    ) -> Result<(), String> {
        match intent {
            Intent::Cancel(ticket) => {
                let worker = self.worker.as_ref().ok_or("File worker unavailable.")?;
                if !worker.cancel(ticket).map_err(|error| error.to_string())? {
                    if let Some(state) = self.state_for(ticket) {
                        if let Some((_, progress)) = &mut state.job {
                            progress.phase = "Finishing output".into();
                            progress.cancelling = false;
                        }
                    }
                }
            }
            Intent::Remove(file) => {
                self.states
                    .get_mut(id)
                    .ok_or("Missing file workspace.")?
                    .remove_file(file)?;
                self.reconcile = true;
            }
            Intent::Clear(what) => {
                self.states
                    .get_mut(id)
                    .ok_or("Missing file workspace.")?
                    .clear_confirmed(what)?;
                self.reconcile = true;
            }
            Intent::FilterArchive(request) | Intent::FilterMetadata(request) => {
                self.filters.insert(request.source.instance, request);
            }
            Intent::Copy(text) => {
                let state = self.states.get(id).ok_or("Missing file workspace.")?;
                let source = state.result_source;
                let publication_destination = state
                    .publication
                    .as_ref()
                    .is_some_and(|receipt| receipt.destination == text);
                let ticket = self.begin(id)?;
                if let Err(error) = self.submit_preserving(ticket, move |family, context| {
                    context.check().map_err(|error| error.to_string())?;
                    if !publication_destination {
                        family.store(ticket).validate_snapshot(source, context)?;
                    }
                    context
                        .gate()
                        .begin_commit()
                        .map_err(|error| error.to_string())?;
                    if let Err(error) = clipboard::copy_sensitive(text) {
                        let _ = context.gate().mark_failed();
                        return Err(error);
                    }
                    context
                        .gate()
                        .mark_published()
                        .map_err(|error| error.to_string())?;
                    Ok(Reply::Copied)
                }) {
                    self.preserve_failure(ticket, error);
                }
            }
            Intent::Pick {
                target,
                folder,
                append,
            } => {
                let ticket = self.begin(id)?;
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(frame)
                    .set_title(if folder {
                        "Choose a folder to inspect"
                    } else {
                        "Choose source files"
                    });
                if let Err(error) = self.submit_preserving(ticket, move |family, context| {
                    let paths = if folder {
                        pollster::block_on(dialog.pick_folder())
                            .map(|file| vec![file.path().to_path_buf()])
                    } else if target == SelectionTarget::Batch {
                        pollster::block_on(dialog.pick_files()).map(|files| {
                            files
                                .into_iter()
                                .map(|file| file.path().to_path_buf())
                                .collect()
                        })
                    } else {
                        pollster::block_on(dialog.pick_file())
                            .map(|file| vec![file.path().to_path_buf()])
                    };
                    match paths {
                        Some(paths) => admit(family, context, paths, target, append),
                        None => Ok(Reply::Dismissed),
                    }
                }) {
                    self.preserve_failure(ticket, error);
                }
            }
            Intent::PasteFiles { target } => {
                let ticket = self.begin(id)?;
                if let Err(error) = self.submit_preserving(ticket, move |family, context| {
                    let paths = arboard::Clipboard::new()
                        .map_err(|error| error.to_string())?
                        .get()
                        .file_list()
                        .map_err(|_| {
                            "Copy files in Finder first, then choose Paste files.".to_string()
                        })?;
                    admit(family, context, paths, target, true)
                }) {
                    self.preserve_failure(ticket, error);
                }
            }
            Intent::Start { ticket, operation } => {
                let name = match &operation {
                    Operation::CreateZip { name, .. } => {
                        Some(format!("{}.zip", name.trim_end_matches(".zip")))
                    }
                    Operation::Extract {
                        output: model::ExtractionOutput::Zip,
                        ..
                    } => Some("selected-files.zip".into()),
                    Operation::Extract { .. } => Some("extracted-files".into()),
                    _ => None,
                };
                let dialog = name.map(|name| {
                    rfd::AsyncFileDialog::new()
                        .set_parent(frame)
                        .set_title("Choose a new output destination")
                        .set_file_name(name)
                });
                if let Err(error) = self.submit(ticket, move |family, context| {
                    let store = family.store(ticket);
                    let destination = if let Some(dialog) = dialog {
                        let Some(file) = pollster::block_on(dialog.save_file()) else {
                            return Ok(Reply::Dismissed);
                        };
                        Some(store.authorize_native_destination(file.path().to_path_buf())?)
                    } else {
                        None
                    };
                    store
                        .run(operation, destination, context)
                        .map(Reply::Result)
                }) {
                    self.fail(ticket, error);
                }
            }
            Intent::Save(export) => {
                let name = match &export {
                    model::Export::Checksums => "SHA256SUMS",
                    model::Export::CompareReport => "comparison.json",
                    model::Export::MetadataReport => "file-report.json",
                    model::Export::HexDump { .. } => "hex-dump.txt",
                };
                let source = self.states.get(id).and_then(|state| state.result_source);
                let ticket = self.begin(id)?;
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(frame)
                    .set_title("Save a new report")
                    .set_file_name(name);
                if let Err(error) = self.submit_preserving(ticket, move |family, context| {
                    let Some(file) = pollster::block_on(dialog.save_file()) else {
                        return Ok(Reply::Dismissed);
                    };
                    let store = family.store(ticket);
                    let destination =
                        store.authorize_native_destination(file.path().to_path_buf())?;
                    store
                        .export_snapshot(export, source, destination, context)
                        .map(Reply::Result)
                }) {
                    self.preserve_failure(ticket, error);
                }
            }
        }
        Ok(())
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        id: &'static str,
        dark: bool,
        exports_busy: bool,
        shortcuts: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        let palette = ui_kit::theme(dark, Workspace::Utilities).palette;
        let theme = workspace::Theme {
            surface: colors.surface,
            ink: colors.ink,
            muted: colors.muted,
            outline: egui::Color32::from_gray(if dark { 140 } else { 128 }),
            accent: palette.primary,
            on_accent: palette.primary_foreground,
            error: palette.destructive,
            body: egui::TextStyle::Body.resolve(ui.style()),
            heading: egui::FontId::proportional(15.0),
            mono: egui::FontId::monospace(12.0),
        };
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| !worker.available())
        {
            ui.colored_label(palette.destructive, "File worker stopped. Restart file tools, then select your files again. Text drafts are kept.");
            if form_style::secondary_button(ui, "Restart file tools", dark, false).clicked() {
                match Worker::new(Family::default()) {
                    Ok(worker) => {
                        self.worker = Some(worker);
                        self.filters.clear();
                        self.reconcile = false;
                        self.active = None;
                        for state in self.states.values_mut() {
                            state.files.clear();
                            state.compare_a = None;
                            state.compare_b = None;
                            state.hex_file = None;
                            state.archive_file = None;
                            state.file_index.clear();
                            state.job = None;
                            state.hash_inactive_result = None;
                            state.zip_inactive_result = None;
                            state.hash_inactive_source = None;
                            state.zip_inactive_source = None;
                            state.zip.selected.clear();
                            let _ = state.changed();
                        }
                    }
                    Err(error) => {
                        ui.colored_label(palette.destructive, error.to_string());
                    }
                }
            }
            return;
        }
        let other_job = self.busy() && self.states.get(id).is_none_or(|state| !state.busy());
        let Some(state) = self.states.get_mut(id) else {
            return;
        };
        if other_job {
            ui.label("Another file operation is running. Your draft is kept.");
        }
        let narrow = ui.available_width() < 720.0;
        let intents = egui::ScrollArea::vertical()
            .id_salt((id, "file-workspace"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .fill(colors.surface)
                    .inner_margin(egui::Margin::same(14))
                    .corner_radius(10)
                    .show(ui, |ui| {
                        ui.add_enabled_ui(!other_job && !exports_busy, |ui| {
                            workspace::show(
                                ui,
                                state,
                                &workspace::Frame {
                                    narrow,
                                    exports_busy: exports_busy || other_job,
                                    allow_paste_shortcut: shortcuts && !exports_busy && !other_job,
                                },
                                &theme,
                            )
                        })
                        .inner
                    })
                    .inner
            })
            .inner;
        for intent in intents {
            if let Err(error) = self.dispatch(id, intent, frame) {
                if let Some(state) = self.states.get_mut(id) {
                    state.error = Some(error);
                }
            }
        }
    }
}
fn admit(
    family: &mut Family,
    context: &mut Context,
    paths: Vec<PathBuf>,
    target: SelectionTarget,
    append: bool,
) -> Result<Reply, String> {
    if paths.is_empty() {
        return Err("No files were selected.".into());
    }
    if paths.len() > 64 || (target != SelectionTarget::Batch && paths.len() != 1) {
        return Err("Choose at most 64 files per action, or one file for this slot.".into());
    }
    let ticket = context.ticket();
    let mut rows = Vec::new();
    for path in paths {
        context.check().map_err(|error| error.to_string())?;
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        let needed = if metadata.is_dir() { 1 } else { 2 };
        if family.handles().saturating_add(needed) > HANDLE_BUDGET {
            return Err(
                "File workspaces reached their 256-handle budget. Remove a selection and retry."
                    .into(),
            );
        }
        let basename = selection_basename(&path)?;
        let token = file_io::ExplicitSelection::from_native_selection(path)
            .map_err(|error| error.to_string())?;
        let store = family.store(ticket);
        if metadata.is_dir() {
            if target != SelectionTarget::Batch {
                return Err("Choose a regular file for this slot.".into());
            }
            rows.extend(store.accept_folder(token, basename, context)?);
        } else {
            rows.push(store.accept_file(token, basename, context)?);
        }
        if family.handles() > HANDLE_BUDGET {
            return Err(
                "File workspaces reached their 256-handle budget. Remove a selection and retry."
                    .into(),
            );
        }
        let metadata_bytes: usize = family
            .stores
            .values()
            .map(backend::Backend::authority_metadata_bytes)
            .sum();
        if metadata_bytes > polymath_file_tools::MAX_METADATA_BYTES {
            return Err("File workspaces reached their shared 32 MiB selection metadata budget. Remove a selection and retry.".into());
        }
    }
    Ok(Reply::Selection {
        target,
        rows,
        append,
    })
}
fn selection_basename(path: &std::path::Path) -> Result<String, String> {
    path.file_name().ok_or("Choose a named file or folder.")?
        .to_str().map(str::to_owned)
        .ok_or_else(|| "This filename is not valid UTF-8. Choose a supported filename; the original is unchanged.".into())
}

#[cfg(test)]
#[path = "utilities_files/component_tests.rs"]
mod component_tests;
#[cfg(test)]
#[path = "utilities_files/service_tests.rs"]
mod service_tests;

// Test-only bridge: real retained selections and backend work, without OS panels.
#[cfg(test)]
impl Service {
    pub(super) fn test_state(&self, id: &str) -> Option<&model::State> {
        self.states.get(id)
    }
    pub(super) fn test_run(&mut self, id: &str, operation: model::Operation) -> Result<(), String> {
        let ticket = self.begin(id)?;
        let result = self.submit(ticket, move |family, context| {
            family
                .store(ticket)
                .run(operation, None, context)
                .map(Reply::Result)
        });
        if let Err(error) = &result {
            self.fail(ticket, error.clone());
        }
        result
    }
}
