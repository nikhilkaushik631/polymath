//! Local generated assets: three drafts, one renderer, explicit clipboard/save authority.
#[cfg(not(test))]
use super::clipboard;
use super::file_tools::file_io;
use crate::{Workspace, ui_kit};
use polymath_asset_tools as asset_core;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc,
};
use std::thread::JoinHandle;

#[path = "utilities_assets/adapter.rs"]
mod adapter;
#[cfg(test)]
#[path = "utilities_assets/component_tests.rs"]
mod component_tests;
#[cfg(test)]
#[path = "utilities_assets/host_tests.rs"]
mod host_tests;
#[path = "utilities_assets/model.rs"]
mod model;
#[path = "utilities_assets/workspace.rs"]
mod workspace;
use model::{Intent, JobKind, PreparedAsset, Route, State, Ticket};
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);

fn route(id: &str) -> Option<Route> {
    match id {
        "css-noise-generator" => Some(Route::CssGrain),
        "noise-texture-generator" => Some(Route::Background),
        "placeholder-image" => Some(Route::Placeholder),
        _ => None,
    }
}
pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}

#[derive(Clone)]
struct Snapshot {
    source: Ticket,
    route: Route,
    parameters: serde_json::Value,
    handle: u64,
}
impl Snapshot {
    fn intent(&self) -> Intent {
        Intent::Preview {
            ticket: self.source,
            route: self.route,
            parameters: self.parameters.clone(),
        }
    }
}
struct DraftState {
    state: State,
    snapshot: Option<Snapshot>,
    automation: bool,
}
struct Pending {
    snapshot: Snapshot,
}
struct Control(file_io::PublicationGate);
impl asset_core::Control for Control {
    fn cancelled(&self) -> bool {
        self.0.check().is_err()
    }
    fn progress(&self, done: u64, total: u64) {
        let _ = self.0.progress(file_io::Progress {
            processed: done,
            total: Some(total),
        });
    }
}
enum Completion {
    Preview(Result<PreparedAsset, String>),
    Export(Result<Option<bool>, String>),
    Copy(Result<(), String>),
}
struct Reply {
    completion: Completion,
    cache: Option<adapter::Retained>,
}
struct Job {
    ticket: Ticket,
    gate: file_io::PublicationGate,
    receive: mpsc::Receiver<Reply>,
    thread: JoinHandle<()>,
    snapshot: Option<Snapshot>,
}

#[derive(Default)]
pub(super) struct Service {
    drafts: Vec<DraftState>,
    active: Option<Job>,
    pending: Option<Pending>,
    cache: Option<adapter::Retained>,
    handle: u64,
    shutting_down: bool,
}
impl Service {
    pub fn prepare(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.shutting_down {
            return Err("Image generators are shutting down.".into());
        }
        if self.drafts.iter().any(|d| d.state.draft.route() == route) {
            return Ok(());
        }
        let instance = NEXT_INSTANCE
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| "Workspace identifiers exhausted; restart Polymath.")?;
        self.drafts.push(DraftState {
            state: State::new(instance, route),
            snapshot: None,
            automation: false,
        });
        Ok(())
    }
    fn draft_mut(&mut self, ticket: Ticket) -> Option<&mut DraftState> {
        self.drafts
            .iter_mut()
            .find(|d| d.state.instance() == ticket.instance)
    }
    fn current(&self, ticket: Ticket) -> bool {
        self.drafts
            .iter()
            .any(|d| d.state.instance() == ticket.instance && d.state.revision() == ticket.revision)
    }
    pub fn has_work(&self, id: &str) -> bool {
        route(id).is_some_and(|r| {
            self.drafts
                .iter()
                .any(|d| d.state.draft.route() == r && (d.state.dirty || d.state.job.is_some()))
        })
    }
    pub fn has_any_work(&self) -> bool {
        self.busy() || self.drafts.iter().any(|d| d.state.dirty)
    }
    pub fn busy(&self) -> bool {
        self.active.is_some() || self.pending.is_some()
    }
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        let Some(r) = route(id) else { return Ok(()) };
        if self.busy() {
            return Err("Cancel or finish image generation and saving before resetting.".into());
        }
        if let Some(draft) = self.drafts.iter_mut().find(|d| d.state.draft.route() == r) {
            draft.state.reset();
            draft.snapshot = None;
            // API resets cannot cause an automatic native render during a pure run.
            if draft.automation {
                draft.state.needs_preview = false;
            }
        }
        Ok(())
    }
    pub fn release(&mut self, id: &str) {
        if !self.has_work(id)
            && let Some(r) = route(id)
        {
            self.drafts.retain(|d| d.state.draft.route() != r);
            if self.cache.as_ref().is_some_and(|c| !self.current(c.source)) {
                self.cache = None;
            }
        }
    }
    /// Pure API runs never start the native auto-preview or grant native output authority.
    pub fn automation(&mut self, id: &str) {
        if let Some(r) = route(id)
            && let Some(d) = self.drafts.iter_mut().find(|d| d.state.draft.route() == r)
        {
            d.automation = true;
            d.state.needs_preview = false;
        }
    }
    pub fn shutdown(&mut self) {
        self.shutting_down = true;
        if let Some(pending) = self.pending.take()
            && let Some(d) = self.draft_mut(pending.snapshot.source)
        {
            d.state.job = None;
            d.state.cancelling = false;
        }
        if let Some(job) = &self.active {
            let _ = job.gate.request_cancel();
        }
        for d in &mut self.drafts {
            d.state.needs_preview = false;
        }
    }
    pub fn inspect(&self, id: &str) -> Option<serde_json::Value> {
        let route = route(id)?;
        let d = self
            .drafts
            .iter()
            .find(|d| d.state.draft.route() == route)?;
        Some(serde_json::json!({
            "route":id,"dirty":d.state.dirty,"busy":self.busy(),"current":d.state.current(),
            "automation":d.automation,"cancelling":d.state.cancelling,
            "queued":self.pending.as_ref().is_some_and(|p|p.snapshot.route==route),
            "result":d.state.result.as_ref().map(|r|serde_json::json!({"width":r.asset.width,"height":r.asset.height,
                "previewWidth":r.asset.preview_width,"previewHeight":r.asset.preview_height,
                "cssBytes":r.asset.css.as_ref().map_or(0,|s|s.len()),"svgBytes":r.asset.svg.as_ref().map_or(0,|s|s.len())})),
            "error":d.state.error.is_some(),"exportError":d.state.export_error.is_some()
        }))
    }
    fn queue(&mut self, intent: Intent, ctx: &egui::Context) {
        let Intent::Preview {
            ticket,
            route,
            parameters,
        } = intent
        else {
            return;
        };
        if self.shutting_down {
            return;
        }
        let Some(handle) = self.handle.checked_add(1) else {
            if let Some(d) = self.draft_mut(ticket) {
                d.state.accept_preview(
                    ctx,
                    ticket,
                    Err("Asset identifiers exhausted; reopen Polymath.".into()),
                );
            }
            return;
        };
        self.handle = handle;
        let next = Pending {
            snapshot: Snapshot {
                source: ticket,
                route,
                parameters,
                handle,
            },
        };
        if let Some(old) = self.pending.replace(next)
            && let Some(d) = self.draft_mut(old.snapshot.source)
        {
            d.state.cancelling = true;
            d.state
                .accept_preview(ctx, old.snapshot.source, Err("Superseded preview.".into()));
        }
        // Only automatic preview jobs may be superseded. Explicit saves/copies finish first.
        if let Some(job) = &self.active
            && job.snapshot.is_some()
            && job.ticket.kind == JobKind::Preview
        {
            let _ = job.gate.request_cancel();
        }
        self.start_pending(ctx);
    }
    fn start_pending(&mut self, ctx: &egui::Context) {
        if self.active.is_some() || self.shutting_down {
            return;
        }
        let Some(pending) = self.pending.take() else {
            return;
        };
        let snapshot = pending.snapshot;
        let ticket = snapshot.source;
        if !self.current(ticket) {
            if let Some(d) = self.draft_mut(ticket) {
                d.state
                    .accept_preview(ctx, ticket, Err("Superseded preview.".into()));
            }
            return;
        }
        let gate = file_io::PublicationGate::new(ticket.generation);
        let worker_gate = gate.clone();
        let task = snapshot.clone();
        // Drop the previous heavy tree before creating its replacement.
        self.cache = None;
        self.spawn(ticket, gate, Some(snapshot), ctx, move || {
            let result = adapter::prepare(task.intent(), task.handle, &Control(worker_gate));
            match result {
                Ok((_, asset, retained)) => Reply {
                    completion: Completion::Preview(Ok(asset)),
                    cache: Some(retained),
                },
                Err(error) => Reply {
                    completion: Completion::Preview(Err(error)),
                    cache: None,
                },
            }
        });
    }
    fn spawn(
        &mut self,
        ticket: Ticket,
        gate: file_io::PublicationGate,
        snapshot: Option<Snapshot>,
        ctx: &egui::Context,
        work: impl FnOnce() -> Reply + Send + 'static,
    ) {
        let (send, receive) = mpsc::sync_channel(1);
        let wake = ctx.clone();
        let thread = std::thread::Builder::new()
            .name("Polymath generated asset".into())
            .spawn(move || {
                // A panic disconnects this owned job. Polling retires it with a generic error.
                let _ = send.send(work());
                wake.request_repaint();
            });
        match thread {
            Ok(thread) => {
                self.active = Some(Job {
                    ticket,
                    gate,
                    snapshot,
                    receive,
                    thread,
                })
            }
            Err(_) => {
                if let Some(d) = self.draft_mut(ticket) {
                    if ticket.kind == JobKind::Preview && snapshot.is_none() {
                        d.state.export_error = Some("Could not start the clipboard worker.".into());
                    } else if ticket.kind == JobKind::Preview {
                        d.state.accept_preview(
                            ctx,
                            ticket,
                            Err("Could not start the image worker.".into()),
                        );
                    } else {
                        d.state.finish_export(
                            ticket,
                            Err("Could not start the output worker.".into()),
                        );
                    }
                }
            }
        }
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        // An edit invalidates publication immediately, even while its native picker is open.
        if let Some(job) = &self.active
            && (!self.current(job.ticket) || self.shutting_down)
        {
            let _ = job.gate.request_cancel();
        }
        if let Some(old) = self
            .pending
            .as_ref()
            .filter(|p| !self.current(p.snapshot.source))
            .map(|p| p.snapshot.source)
        {
            self.pending = None;
            if let Some(d) = self.draft_mut(old) {
                d.state
                    .accept_preview(ctx, old, Err("Superseded preview.".into()));
            }
        }
        if let Some(job) = &self.active {
            let ticket = job.ticket;
            let progress = job.gate.take_progress().ok().flatten();
            if let Some(p) = progress
                && let Some(d) = self.draft_mut(ticket)
                && d.state.job == Some(ticket)
            {
                d.state.progress = Some(model::Progress {
                    completed: p.processed,
                    total: p.total.unwrap_or(0),
                    label: "Rendering".into(),
                });
            }
        }
        if self
            .active
            .as_ref()
            .is_some_and(|job| job.thread.is_finished())
        {
            let Some(job) = self.active.take() else {
                return;
            };
            let _ = job.thread.join();
            let reply = job.receive.try_recv();
            let cancelled = job.gate.is_cancelled() || self.shutting_down;
            match reply {
                Ok(Reply { completion, cache }) => {
                    self.cache = cache;
                    if let Some(d) = self.draft_mut(job.ticket) {
                        match completion {
                            Completion::Preview(result) => {
                                if cancelled {
                                    d.state.cancelling = true;
                                }
                                let accepted = d.state.accept_preview(ctx, job.ticket, result);
                                if accepted && d.state.current() && !cancelled {
                                    d.snapshot = job.snapshot;
                                }
                            }
                            Completion::Export(result) => {
                                d.state.finish_export(job.ticket, result);
                            }
                            Completion::Copy(result) => {
                                if d.state.revision() == job.ticket.revision {
                                    match result {
                                        Ok(()) => d.state.notice = Some("Copied.".into()),
                                        Err(e) => d.state.export_error = Some(e),
                                    }
                                }
                            }
                        }
                    }
                }
                Err(_) => {
                    if let Some(d) = self.draft_mut(job.ticket) {
                        if job.ticket.kind == JobKind::Preview && job.snapshot.is_none() {
                            d.state.export_error =
                                Some("The clipboard worker stopped before completion.".into());
                        } else if job.ticket.kind == JobKind::Preview {
                            d.state.accept_preview(ctx, job.ticket, Err("The image worker stopped. Update the preview to retry.".into()));
                        } else {
                            d.state.finish_export(
                                job.ticket,
                                Err("The output worker stopped before completion.".into()),
                            );
                        }
                    }
                }
            }
        }
        self.start_pending(ctx);
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
    fn cancel(&mut self, ticket: Ticket, ctx: &egui::Context) {
        if let Some(job) = &self.active
            && job.ticket == ticket
        {
            let _ = job.gate.request_cancel();
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.snapshot.source == ticket)
        {
            self.pending = None;
            if let Some(d) = self.draft_mut(ticket) {
                d.state
                    .accept_preview(ctx, ticket, Err("Preview cancelled.".into()));
            }
        }
    }
    fn copy(&mut self, source: Ticket, text: Arc<str>, ctx: &egui::Context) {
        let current_result = self.drafts.iter().any(|draft| {
            draft.state.current()
                && draft
                    .state
                    .result
                    .as_ref()
                    .is_some_and(|result| result.ticket == source)
        });
        if self.busy() || self.shutting_down || !current_result || text.len() > 4 * 1024 * 1024 {
            return;
        }
        let gate = file_io::PublicationGate::new(source.generation);
        let worker_gate = gate.clone();
        let cache = self.cache.take();
        self.spawn(source, gate, None, ctx, move || {
            let result = (|| -> Result<(), &str> {
                worker_gate.begin_commit().map_err(|_| "Copy cancelled.")?;
                #[cfg(not(test))]
                clipboard::copy_sensitive(text.to_string())
                    .map_err(|_| "Could not copy the generated source.")?;
                #[cfg(test)]
                let _ = text;
                worker_gate
                    .mark_published()
                    .map_err(|_| "Clipboard publication could not finish.")?;
                Ok(())
            })()
            .map_err(String::from);
            Reply {
                completion: Completion::Copy(result),
                cache,
            }
        });
    }
    fn save(&mut self, intent: Intent, frame: &eframe::Frame, ctx: &egui::Context) {
        let Intent::Save {
            ticket,
            source,
            handle,
            format,
            ref filename,
        } = intent
        else {
            return;
        };
        let snapshot = self
            .drafts
            .iter()
            .find_map(|d| {
                d.snapshot
                    .as_ref()
                    .filter(|s| s.source == source && s.handle == handle)
            })
            .cloned();
        if self.busy() || self.shutting_down || !self.current(source) || snapshot.is_none() {
            if let Some(d) = self.draft_mut(ticket) {
                d.state
                    .finish_export(ticket, Err("Update the preview before saving.".into()));
            }
            return;
        }
        let Some(snapshot) = snapshot else { return };
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Save generated image to a new file")
            .set_file_name(filename)
            .add_filter(format.label(), &[format.id()]);
        let gate = file_io::PublicationGate::new(ticket.generation);
        let worker_gate = gate.clone();
        let mut cache = self.cache.take();
        self.spawn(ticket, gate, None, ctx, move || {
            let result = (|| {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                worker_gate
                    .check()
                    .map_err(|_| "Save cancelled.".to_owned())?;
                let retained = restore_cache(&mut cache, &snapshot, &Control(worker_gate.clone()))?;
                save_selected(file.path().to_path_buf(), retained, &intent, &worker_gate).map(Some)
            })();
            Reply {
                completion: Completion::Export(result),
                cache,
            }
        });
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        id: &'static str,
        dark: bool,
        exports_busy: bool,
        _shortcuts: bool,
    ) {
        if let Err(error) = self.prepare(id) {
            ui.label(error);
            return;
        }
        let Some(route) = route(id) else { return };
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
        let blocked = exports_busy || self.busy() || self.shutting_down;
        let Some(d) = self
            .drafts
            .iter_mut()
            .find(|d| d.state.draft.route() == route)
        else {
            return;
        };
        if d.automation {
            ui.label("Generate an image preview from the settings below.");
            if ui
                .add_enabled(!blocked, egui::Button::new("Open image preview"))
                .clicked()
            {
                d.automation = false;
                d.state.needs_preview = true;
            }
        }
        let intents = egui::ScrollArea::vertical()
            .id_salt((id, "asset-workspace"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                workspace::show(
                    ui,
                    &mut d.state,
                    &theme,
                    &workspace::Frame {
                        narrow: ui.ctx().content_rect().width() < 720.0,
                        external_busy: blocked || d.automation,
                        multiline_approved: true,
                        resolve_color: adapter::resolve_color,
                    },
                )
            })
            .inner;
        // Invalidate a picker/render in the same frame as a parameter edit.
        if let Some(job) = &self.active
            && !self.current(job.ticket)
        {
            let _ = job.gate.request_cancel();
        }
        for intent in intents {
            if self.shutting_down {
                break;
            }
            match intent {
                i @ Intent::Preview { .. } => self.queue(i, ui.ctx()),
                Intent::Cancel(ticket) => self.cancel(ticket, ui.ctx()),
                Intent::Shuffle { instance, revision } => {
                    let mut bytes = [0; 8];
                    let seed = getrandom::fill(&mut bytes).map(|_| u64::from_le_bytes(bytes));
                    if let Some(d) = self
                        .drafts
                        .iter_mut()
                        .find(|d| d.state.instance() == instance)
                    {
                        match seed {
                            Ok(seed) => {
                                d.state.accept_seed(instance, revision, seed);
                            }
                            Err(_) => {
                                d.state.error = Some("Could not obtain a new random seed.".into())
                            }
                        }
                    }
                }
                Intent::Copy { source, text, .. } if !exports_busy => {
                    self.copy(source, text, ui.ctx())
                }
                i @ Intent::Save { .. } if !exports_busy => self.save(i, frame, ui.ctx()),
                _ => {}
            }
        }
        // Selected source text uses the same explicit sensitive clipboard route.
        let mut selection = None;
        ui.ctx().output_mut(|out| {
            out.commands.retain(|c| {
                if let egui::OutputCommand::CopyText(text) = c {
                    selection = Some(text.clone());
                    false
                } else {
                    true
                }
            })
        });
        if let Some(text) = selection
            && !exports_busy
        {
            let source = self
                .drafts
                .iter()
                .find(|d| d.state.draft.route() == route && d.state.current())
                .and_then(|d| d.state.result.as_ref().map(|r| r.ticket));
            if let Some(source) = source {
                self.copy(source, Arc::from(text), ui.ctx());
            }
        }
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn restore_cache<'a>(
    cache: &'a mut Option<adapter::Retained>,
    snapshot: &Snapshot,
    control: &dyn asset_core::Control,
) -> Result<&'a adapter::Retained, String> {
    if !cache
        .as_ref()
        .is_some_and(|r| r.source == snapshot.source && r.handle == snapshot.handle)
    {
        *cache = None;
        let (_, _, retained) = adapter::prepare(snapshot.intent(), snapshot.handle, control)?;
        *cache = Some(retained);
    }
    cache
        .as_ref()
        .ok_or_else(|| "The generated image is unavailable.".into())
}
fn save_selected(
    path: std::path::PathBuf,
    retained: &adapter::Retained,
    intent: &Intent,
    gate: &file_io::PublicationGate,
) -> Result<bool, String> {
    let auth = file_io::OutputAuthorization::from_native_save(path, &[])
        .map_err(|_| "Choose a writable destination without symbolic-link folders.".to_owned())?;
    let mut stage = file_io::StageFile::create(auth, gate)
        .map_err(|_| "Could not create a private output file.".to_owned())?;
    adapter::encode(
        retained,
        intent,
        &Control(gate.clone()),
        stage.writer(),
        Some(&asset_core::webp_bridge::NativeWebp),
    )?;
    match stage.publish(gate, || Ok(())) {
        Ok(published) => Ok(published.durability_warning),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(
            "That file already exists. Choose another name; the existing file was preserved."
                .into(),
        ),
        Err(_) if gate.is_cancelled() => Err("Save cancelled before publication.".into()),
        Err(_) => {
            Err("Could not publish the complete image. Choose a writable new destination.".into())
        }
    }
}
