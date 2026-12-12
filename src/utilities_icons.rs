//! Four native icon routes sharing source drafts and immutable accepted snapshots.
//! IO is obtained only by explicit actions. All rendering runs in owned children.
#[cfg(not(test))]
use super::clipboard;
use super::file_tools::file_io;
use crate::{Workspace, ui_kit};
use polymath_icon_host as host;
use polymath_icon_tools as core;
use std::{
    io::{Read, Write},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread::JoinHandle,
};
#[path = "utilities_icons/api.rs"]
mod api;
#[path = "utilities_icons/model.rs"]
pub(super) mod model;
#[path = "utilities_icons/workspace.rs"]
mod workspace;
pub(super) use api::compute_api;
#[cfg(test)]
pub(super) use api::compute_api_with_executables;
#[cfg(test)]
#[path = "utilities_icons/component_tests.rs"]
mod component_tests;
#[cfg(test)]
#[path = "utilities_icons/host_tests.rs"]
mod host_tests;
use model::{
    Export, ImageDraft, Intent, Kind, Pixels, PreparedView, PreviewTarget, Request, Route, Source,
    State, Ticket,
};
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;
const MAX_CLIPBOARD_BYTES: usize = 64 * 1024;
fn route(id: &str) -> Option<Route> {
    Route::ALL.into_iter().find(|route| route.id() == id)
}
pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}
fn next_instance() -> Result<u64, String> {
    NEXT_INSTANCE
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "Icon workspace identifiers exhausted. Restart Polymath.".into())
}
fn host_ticket(t: Ticket) -> host::Ticket {
    host::Ticket {
        instance: t.instance,
        revision: t.revision,
        generation: t.generation,
    }
}
fn cancellation(gate: &file_io::PublicationGate) -> host::Cancellation {
    let gate = gate.clone();
    Arc::new(move || gate.check().is_err())
}
fn checked(gate: &file_io::PublicationGate) -> Result<(), String> {
    gate.check()
        .map_err(|_| "Operation cancelled. Your artwork is kept.".into())
}
#[derive(Clone)]
struct Snapshot {
    source: Ticket,
    handle: u64,
    snapshot: host::Snapshot,
    snippet: Option<Arc<str>>,
    manifest: Option<Arc<str>>,
}
#[derive(Clone)]
struct ImageSource {
    token: u64,
    scene: core::Scene,
}
struct Imported {
    draft: ImageDraft,
    scene: core::Scene,
}
enum Reply {
    Prepared(Result<(PreparedView, Snapshot), String>),
    Imported(Result<Option<Imported>, String>),
    Preview {
        source: Ticket,
        target: PreviewTarget,
        result: Result<Pixels, String>,
    },
    Saved(Result<Option<bool>, String>),
    Copied(Result<(), String>),
}
struct Job {
    ticket: Ticket,
    gate: file_io::PublicationGate,
    receive: mpsc::Receiver<Reply>,
    thread: JoinHandle<()>,
}
#[derive(Default)]
pub(super) struct Service {
    state: Option<State>,
    snapshots: Vec<Snapshot>,
    images: Vec<ImageSource>,
    active: Option<Job>,
    shutting_down: bool,
    #[cfg(test)]
    test_executables: Option<host::Executables>,
}
impl Service {
    pub fn prepare(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.shutting_down {
            return Err("Icon workspaces are shutting down.".into());
        }
        if let Some(state) = &mut self.state {
            state.select_route(route)
        } else {
            self.state = Some(State::new(next_instance()?, route));
        }
        Ok(())
    }
    pub fn select_route(&mut self, id: &str) -> Result<(), String> {
        self.prepare(id)
    }
    pub fn automation(&mut self, _id: &str) {}
    pub fn busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn has_work(&self, id: &str) -> bool {
        supports(id) && self.has_any_work()
    }
    pub fn has_any_work(&self) -> bool {
        self.busy() || self.state.as_ref().is_some_and(State::has_work)
    }
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.busy() {
            return Err(
                "Cancel or finish the icon operation before resetting the shared draft.".into(),
            );
        }
        self.state = Some(State::new(next_instance()?, route));
        self.snapshots.clear();
        self.images.clear();
        Ok(())
    }
    pub fn release(&mut self, id: &str) {
        if supports(id) && !self.has_any_work() {
            self.state = None;
            self.snapshots.clear();
            self.images.clear();
        }
    }
    pub fn shutdown(&mut self) {
        self.shutting_down = true;
        if let Some(job) = &self.active {
            let _ = job.gate.request_cancel();
        }
    }
    fn current(&self, t: Ticket) -> bool {
        self.state
            .as_ref()
            .is_some_and(|s| s.instance() == t.instance && s.revision() == t.revision)
    }
    fn accepted(&self, t: Ticket, handle: u64) -> Option<&Snapshot> {
        if !self.current(t) {
            return None;
        }
        let state = self.state.as_ref()?;
        if state.error.is_some()
            || !state
                .results
                .iter()
                .any(|r| r.source == t && r.handle == handle)
        {
            return None;
        }
        self.snapshots
            .iter()
            .find(|s| s.source == t && s.handle == handle)
    }
    pub fn inspect(&self, id: &str) -> Option<serde_json::Value> {
        if !supports(id) {
            return None;
        }
        let s = self.state.as_ref()?;
        Some(
            serde_json::json!({"route":s.route.id(),"hasDraft":s.has_work(),"busy":self.busy(),"cancelling":s.cancelling||self.active.as_ref().is_some_and(|j|j.gate.is_cancelled()),"pendingReplacement":s.pending.is_some(),"sourceMode":if s.mode==model::SourceMode::Image{"image"}else{"text"},"hasImage":s.image.is_some(),"textBytes":s.text.text.len(),"resultCurrent":s.current(),"entries":s.result().map(|r|r.entries.len()),"preview":s.result().map(|r|[r.width,r.height]),"memberPreview":s.member.as_ref().map(|m|[m.width,m.height]),"error":s.error.is_some()}),
        )
    }
    fn executables(&self) -> Result<host::Executables, String> {
        #[cfg(test)]
        if let Some(e) = &self.test_executables {
            return Ok(e.clone());
        }
        api::executables()
    }
    fn begin_host(&mut self, kind: Kind) -> Result<Ticket, String> {
        if self.busy() || self.shutting_down {
            return Err("Finish or cancel the current icon operation first.".into());
        }
        self.state
            .as_mut()
            .and_then(|s| s.begin_host(kind))
            .ok_or_else(|| "Resolve the current icon confirmation before continuing.".into())
    }
    fn spawn(
        &mut self,
        ticket: Ticket,
        gate: file_io::PublicationGate,
        ctx: &egui::Context,
        work: impl FnOnce() -> Reply + Send + 'static,
    ) {
        let (send, receive) = mpsc::sync_channel(1);
        let repaint = ctx.clone();
        match std::thread::Builder::new()
            .name("Polymath icons".into())
            .spawn(move || {
                let _ = send.send(work());
                repaint.request_repaint();
            }) {
            Ok(thread) => {
                self.active = Some(Job {
                    ticket,
                    gate,
                    receive,
                    thread,
                })
            }
            Err(_) => {
                if let Some(s) = &mut self.state {
                    s.cancelled(ticket);
                    s.error = Some("Could not start the icon operation. Try again.".into());
                }
            }
        }
    }
    fn fail(&mut self, ticket: Ticket, message: String) {
        if let Some(s) = &mut self.state {
            s.cancelled(ticket);
            s.error = Some(message);
        }
    }
    fn prune(&mut self) {
        if let Some(s) = &self.state {
            self.snapshots.retain(|snapshot| {
                s.results
                    .iter()
                    .any(|r| r.source == snapshot.source && r.handle == snapshot.handle)
            });
            self.images.retain(|image| {
                s.image.as_ref().is_some_and(|d| d.token == image.token)
                    || s.pending
                        .as_ref()
                        .is_some_and(|p| p.image.token == image.token)
            });
        } else {
            self.snapshots.clear();
            self.images.clear();
        }
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.active {
            if !self.current(job.ticket) || self.shutting_down {
                let _ = job.gate.request_cancel();
            }
        }
        if self.active.as_ref().is_some_and(|j| j.thread.is_finished()) {
            let Some(job) = self.active.take() else {
                return;
            };
            let _ = job.thread.join();
            let cancelled = job.gate.is_cancelled() || self.shutting_down;
            let current = self.current(job.ticket);
            let reply = job.receive.try_recv();
            if let Some(state) = &mut self.state {
                match reply {
                    Ok(Reply::Prepared(result)) => {
                        if cancelled {
                            state.cancelled(job.ticket);
                        } else {
                            match result {
                                Ok((view, snapshot)) => {
                                    if state.accept(ctx, job.ticket, Ok(view)) {
                                        self.snapshots
                                            .retain(|s| s.source.route != snapshot.source.route);
                                        self.snapshots.push(snapshot);
                                    }
                                }
                                Err(error) => {
                                    state.accept(ctx, job.ticket, Err(error));
                                }
                            }
                        }
                    }
                    Ok(Reply::Preview {
                        source,
                        target,
                        result,
                    }) => {
                        if cancelled {
                            state.cancelled(job.ticket);
                        } else {
                            state.accept_member(ctx, job.ticket, source, target, result);
                        }
                    }
                    Ok(Reply::Imported(result)) => {
                        if cancelled {
                            state.cancelled(job.ticket);
                        } else if state.finish_host(job.ticket) && current {
                            match result {
                                Ok(Some(imported)) => {
                                    if state.stage_image(
                                        job.ticket.instance,
                                        job.ticket.revision,
                                        imported.draft.clone(),
                                    ) {
                                        self.images.push(ImageSource {
                                            token: imported.draft.token,
                                            scene: imported.scene,
                                        });
                                    }
                                }
                                Ok(None) => {}
                                Err(e) => state.error = Some(e),
                            }
                        }
                    }
                    Ok(Reply::Saved(result)) => {
                        // Once NOREPLACE publication has succeeded, report the complete file even
                        // if cancellation raced its final durability sync.
                        let published = result.as_ref().ok().is_some_and(Option::is_some);
                        if published {
                            let warning = result.as_ref().ok().and_then(|v| *v).unwrap_or(false);
                            state.finish_export(job.ticket, result.map(|v| v.is_some()));
                            if warning {
                                state.notice = Some(
                                    "Saved. The destination could not confirm its directory sync."
                                        .into(),
                                );
                            }
                        } else if cancelled {
                            state.cancelled(job.ticket);
                        } else {
                            state.finish_export(job.ticket, result.map(|v| v.is_some()));
                        }
                    }
                    Ok(Reply::Copied(result)) => {
                        let valid = state.finish_host(job.ticket);
                        if valid && !cancelled {
                            match result {
                                Ok(()) => state.notice = Some("Copied.".into()),
                                Err(e) => state.notice = Some(e),
                            }
                        }
                    }
                    Err(_) => {
                        state.cancelled(job.ticket);
                        if current && !cancelled {
                            state.error = Some(
                                "The icon operation stopped before completion. Try again.".into(),
                            );
                        }
                    }
                }
            }
            self.prune();
        }
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
    fn update(&mut self, intent: Intent, ctx: &egui::Context) {
        let Intent::Prepare { ticket, request } = intent else {
            return;
        };
        if self.busy() || self.shutting_down {
            self.fail(ticket, "Finish the current icon operation first.".into());
            return;
        }
        let executables = match self.executables() {
            Ok(e) => e,
            Err(e) => {
                self.fail(ticket, e);
                return;
            }
        };
        let source = match &request.source {
            Source::Text(text) => host::NativeSource::Text(core::TextSource {
                text: text.text.clone(),
                weight: text.weight,
                color: text.color.clone(),
            }),
            Source::Image(image) => {
                let Some(source) = self.images.iter().find(|s| s.token == image.token) else {
                    self.fail(
                        ticket,
                        "Open the source image again before preparing icons.".into(),
                    );
                    return;
                };
                host::NativeSource::Scene(source.scene.clone())
            }
        };
        let gate = file_io::PublicationGate::new(ticket.generation);
        let cancel = cancellation(&gate);
        self.spawn(ticket, gate, ctx, move || {
            Reply::Prepared(prepare_owned(ticket, request, source, &executables, cancel))
        });
    }
    fn preview(&mut self, intent: Intent, ctx: &egui::Context) {
        let (ticket, source, handle, target) = match intent {
            Intent::PreviewMember {
                ticket,
                source,
                handle,
                index,
            } => (ticket, source, handle, PreviewTarget::Entry(index)),
            Intent::PreviewSize {
                ticket,
                source,
                handle,
                target,
            } => (ticket, source, handle, target),
            _ => return,
        };
        let Some(snapshot) = self.accepted(source, handle).cloned() else {
            self.fail(
                ticket,
                "Update the icon result before previewing an output.".into(),
            );
            return;
        };
        if self.busy() || self.shutting_down {
            self.fail(ticket, "Finish the current icon operation first.".into());
            return;
        }
        let executables = match self.executables() {
            Ok(e) => e,
            Err(e) => {
                self.fail(ticket, e);
                return;
            }
        };
        let gate = file_io::PublicationGate::new(ticket.generation);
        let cancel = cancellation(&gate);
        self.spawn(ticket, gate, ctx, move || Reply::Preview {
            source,
            target,
            result: host::preview_owned(
                host_ticket(ticket),
                &snapshot.snapshot,
                host_target(target),
                &executables,
                cancel,
            )
            .map(|r| pixels(r.preview))
            .map_err(|e| e.message),
        });
    }
    fn import_path(&mut self, path: PathBuf, ctx: &egui::Context) -> Result<(), String> {
        let executables = self.executables()?;
        let ticket = self.begin_host(Kind::Import)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported(read_selected(path, ticket, &executables, &g).map(Some))
        });
        Ok(())
    }
    pub fn accept_files(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) -> Result<(), String> {
        if self.state.is_none() {
            return Err("Open an icon workspace before dropping an image.".into());
        }
        if files.len() != 1 {
            return Err("Choose one source image at a time.".into());
        }
        let Some(path) = files.into_iter().next() else {
            return Err("Choose an image.".into());
        };
        self.import_path(path, ctx)
    }
    fn open(&mut self, frame: &eframe::Frame, ctx: &egui::Context) -> Result<(), String> {
        let executables = self.executables()?;
        let ticket = self.begin_host(Kind::Import)?;
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Open icon artwork")
            .add_filter(
                "Images",
                &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "avif", "svg",
                ],
            );
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported((|| {
                let Some(file) = pollster::block_on(dialog.pick_file()) else {
                    return Ok(None);
                };
                checked(&g)?;
                read_selected(file.path().to_path_buf(), ticket, &executables, &g).map(Some)
            })())
        });
        Ok(())
    }
    fn paste(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let executables = self.executables()?;
        let ticket = self.begin_host(Kind::Import)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported((|| {
                checked(&g)?;
                let source = read_clipboard_source()?;
                normalize_import(ticket, "clipboard-image".into(), source, &executables, &g)
                    .map(Some)
            })())
        });
        Ok(())
    }
    fn copy(&mut self, text: Arc<str>, ctx: &egui::Context) -> Result<(), String> {
        if text.len() > MAX_CLIPBOARD_BYTES {
            return Err("Selected icon text exceeds the clipboard limit.".into());
        }
        let ticket = self.begin_host(Kind::Copy)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Copied((|| {
                g.begin_commit()
                    .map_err(|_| "Copy cancelled.".to_string())?;
                #[cfg(not(test))]
                clipboard::copy_sensitive(text.to_string())
                    .map_err(|_| "Could not copy the selected icon text.".to_string())?;
                #[cfg(test)]
                let _ = text;
                g.mark_published()
                    .map_err(|_| "Clipboard operation could not finish.".to_string())?;
                Ok(())
            })())
        });
        Ok(())
    }
    fn save(&mut self, intent: Intent, frame: &eframe::Frame, ctx: &egui::Context) {
        let Intent::Save {
            ticket,
            source,
            handle,
            format,
            filename,
        } = intent
        else {
            return;
        };
        if self.busy() || self.shutting_down {
            self.fail(ticket, "Finish the current icon operation first.".into());
            return;
        }
        let Some(snapshot) = self.accepted(source, handle).cloned() else {
            self.fail(ticket, "Update the icon result before saving.".into());
            return;
        };
        let executables = match self.executables() {
            Ok(e) => e,
            Err(e) => {
                self.fail(ticket, e);
                return;
            }
        };
        let extension = match format {
            Export::Package => "zip",
            Export::Ico => "ico",
            Export::Manifest => "webmanifest",
        };
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Save icons to a new file")
            .set_file_name(&filename)
            .add_filter(extension, &[extension]);
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Saved((|| {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                save_selected(
                    file.path().to_path_buf(),
                    ticket,
                    &snapshot,
                    format,
                    &executables,
                    &g,
                )
                .map(Some)
            })())
        });
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        id: &str,
        dark: bool,
        exports_busy: bool,
        interaction_allowed: bool,
    ) {
        if !supports(id) {
            return;
        }
        if let Err(e) = self.prepare(id) {
            ui.label(e);
            return;
        }
        let colors = ui_kit::chrome(dark);
        let palette = ui_kit::theme(dark, Workspace::Utilities).palette;
        let theme = workspace::Theme {
            surface: colors.surface,
            canvas: colors.surface,
            ink: colors.ink,
            muted: colors.muted,
            outline: egui::Color32::from_gray(if dark { 140 } else { 128 }),
            accent: palette.primary,
            on_accent: palette.primary_foreground,
            error: palette.destructive,
            body: egui::TextStyle::Body.resolve(ui.style()),
            heading: egui::FontId::proportional(15.0),
            mono: egui::FontId::monospace(12.0),
            dark,
        };
        let blocked = exports_busy
            || self.busy()
            || self.shutting_down
            || self
                .state
                .as_ref()
                .is_some_and(|s| s.pending.is_some() || s.confirm_reset || s.confirm_clear_source);
        guard_clipboard_input(ui.ctx(), interaction_allowed, blocked);
        workspace::begin_clipboard_frame(ui.ctx());
        let command_start = ui.ctx().output(|out| out.commands.len());
        let intents = egui::ScrollArea::vertical()
            .id_salt("icon-family-workspace")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let Some(state) = &mut self.state else {
                    return Vec::new();
                };
                ui.add_enabled_ui(interaction_allowed && !self.shutting_down, |ui| {
                    workspace::show(
                        ui,
                        state,
                        &theme,
                        &workspace::Frame {
                            narrow: ui.ctx().content_rect().width() < 720.0,
                            external_busy: exports_busy,
                            text_renderer_ready: true,
                            validate: validate,
                            color,
                        },
                    )
                })
                .inner
            })
            .inner;
        // Same gate protects accepted-source edits and final stage publication.
        if let Some(job) = &self.active {
            if !self.current(job.ticket) {
                let _ = job.gate.request_cancel();
            }
        }
        if let Some(text) = take_workspace_copy(ui.ctx(), command_start) {
            if interaction_allowed && !blocked {
                if let Err(e) = self.copy(Arc::from(text), ui.ctx()) {
                    if let Some(s) = &mut self.state {
                        s.notice = Some(e);
                    }
                }
            }
        }
        self.prune();
        for intent in intents {
            if !interaction_allowed || self.shutting_down {
                break;
            }
            match intent {
                Intent::Open { .. } if !exports_busy => {
                    if let Err(e) = self.open(frame, ui.ctx()) {
                        if let Some(s) = &mut self.state {
                            s.notice = Some(e);
                        }
                    }
                }
                Intent::Paste { .. } if !exports_busy => {
                    if let Err(e) = self.paste(ui.ctx()) {
                        if let Some(s) = &mut self.state {
                            s.notice = Some(e);
                        }
                    }
                }
                i @ Intent::Prepare { .. } if !exports_busy => self.update(i, ui.ctx()),
                i @ (Intent::PreviewMember { .. } | Intent::PreviewSize { .. })
                    if !exports_busy =>
                {
                    self.preview(i, ui.ctx())
                }
                Intent::Cancel(ticket) => {
                    if let Some(job) = &self.active {
                        if job.ticket == ticket {
                            let _ = job.gate.request_cancel();
                        }
                    }
                }
                Intent::Copy { source, text } if !exports_busy => {
                    let valid = self.snapshots.iter().any(|s| {
                        self.accepted(source, s.handle).is_some()
                            && s.source == source
                            && s.snippet.as_deref() == Some(text.as_ref())
                    });
                    if valid {
                        if let Err(e) = self.copy(text, ui.ctx()) {
                            if let Some(s) = &mut self.state {
                                s.notice = Some(e);
                            }
                        }
                    }
                }
                i @ Intent::Save { .. } if !exports_busy => self.save(i, frame, ui.ctx()),
                _ => {}
            }
        }
    }
    #[cfg(test)]
    pub(super) fn test_state(&self) -> Option<&State> {
        self.state.as_ref()
    }
    #[cfg(test)]
    pub(super) fn with_test_executables(executables: host::Executables) -> Self {
        let mut s = Self::default();
        s.test_executables = Some(executables);
        s
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.shutdown();
        if let Some(job) = self.active.take() {
            let _ = job.thread.join();
        }
    }
}
fn guard_clipboard_input(ctx: &egui::Context, shortcuts: bool, blocked: bool) {
    if shortcuts && blocked && workspace::owns_keyboard_focus(ctx) {
        ctx.input_mut(|input| {
            input
                .events
                .retain(|event| !matches!(event, egui::Event::Copy | egui::Event::Cut))
        });
    }
}
fn take_workspace_copy(ctx: &egui::Context, start: usize) -> Option<String> {
    let mut selected = None;
    ctx.output_mut(|out| {
        let tail = out.commands.split_off(start.min(out.commands.len()));
        for command in tail {
            if let egui::OutputCommand::CopyText(text) = command {
                selected = Some(text)
            } else {
                out.commands.push(command)
            }
        }
    });
    selected
}
fn core_route(r: Route) -> core::Route {
    match r {
        Route::Favicon => core::Route::Favicon,
        Route::Ico => core::Route::ImageToIco,
        Route::Text => core::Route::TextFavicon,
        Route::App => core::Route::AppIcon,
    }
}
fn options(r: &Request) -> core::Options {
    let a = &r.artwork;
    core::Options {
        shape: match a.shape {
            model::Shape::Square => core::Shape::Square,
            model::Shape::Rounded => core::Shape::Rounded,
            model::Shape::Circle => core::Shape::Circle,
        },
        padding_percent: a.padding,
        fill_background: a.fill,
        background: a.background.clone(),
        site_name: a.site_name.clone(),
        sizes: a.ico_sizes.clone(),
    }
}
fn validate(r: &Request) -> Result<(), String> {
    options(r).validate().map_err(|e| e.message)?;
    if let Source::Text(t) = &r.source {
        core::TextSource {
            text: t.text.clone(),
            weight: t.weight,
            color: t.color.clone(),
        }
        .validate()
        .map_err(|e| e.message)?;
    }
    if r.route == Route::Ico && r.artwork.ico_sizes.is_empty() {
        return Err("Select at least one icon size.".into());
    }
    Ok(())
}
fn color(value: &str) -> Option<[u8; 4]> {
    core::color(value).ok()
}
fn pixels(r: core::Raster) -> Pixels {
    Pixels {
        width: r.width,
        height: r.height,
        rgba: r.rgba,
    }
}
fn host_target(t: PreviewTarget) -> host::PreviewTarget {
    match t {
        PreviewTarget::Entry(n) => host::PreviewTarget::Entry(n),
        PreviewTarget::IcoFrame(n) => host::PreviewTarget::IcoFrame(n),
        PreviewTarget::Appearance(n) => host::PreviewTarget::Appearance(n),
    }
}
fn prepare_owned(
    ticket: Ticket,
    request: Request,
    source: host::NativeSource,
    executables: &host::Executables,
    cancel: host::Cancellation,
) -> Result<(PreparedView, Snapshot), String> {
    validate(&request)?;
    let prepared = host::prepare_owned(
        host_ticket(ticket),
        core_route(request.route),
        source,
        options(&request),
        model::PREVIEW_EDGE,
        executables,
        cancel,
    )
    .map_err(|e| e.message)?;
    let metadata = prepared.metadata;
    let entries = metadata
        .entries
        .into_iter()
        .map(|entry| {
            let kind = match entry.kind {
                core::EntryKind::Png => model::EntryKind::Png,
                core::EntryKind::Ico => model::EntryKind::Ico,
                core::EntryKind::Manifest => model::EntryKind::Manifest,
                core::EntryKind::Html => model::EntryKind::Html,
            };
            let mut frames = if kind == model::EntryKind::Ico {
                if request.route == Route::Ico {
                    metadata.options.sizes.clone()
                } else {
                    vec![16, 32, 48]
                }
            } else {
                Vec::new()
            };
            frames.sort_unstable();
            model::Entry {
                name: entry.path.to_string(),
                kind,
                width: if kind == model::EntryKind::Png {
                    entry.edge
                } else {
                    None
                },
                height: if kind == model::EntryKind::Png {
                    entry.edge
                } else {
                    None
                },
                frames,
                opaque: !matches!(entry.variant, core::Variant::Ordinary),
            }
        })
        .collect();
    let snippet = metadata.snippet.map(Arc::<str>::from);
    let manifest = metadata.manifest.map(Arc::<str>::from);
    let view = PreparedView {
        handle: ticket.generation,
        preview: pixels(prepared.preview),
        entries,
        snippet: snippet.clone(),
        manifest: manifest.clone(),
        filename: filename(&request),
        notes: metadata.notes,
    };
    Ok((
        view,
        Snapshot {
            source: ticket,
            handle: ticket.generation,
            snapshot: prepared.snapshot,
            snippet,
            manifest,
        },
    ))
}
fn filename(request: &Request) -> String {
    match request.route {
        Route::Ico => "favicon.ico".into(),
        Route::App => {
            let name = match &request.source {
                Source::Image(i) => i.name.as_str(),
                Source::Text(_) => "text",
            };
            let leaf = name.rsplit(['/', '\\']).next().unwrap_or("image");
            let stem = leaf.rsplit_once('.').map_or(leaf, |(s, _)| s);
            let mut safe = String::new();
            for c in stem.chars().filter(|c| !c.is_control()) {
                if safe.len() + c.len_utf8() + 14 > 240 {
                    break;
                }
                safe.push(c);
            }
            if safe.trim().is_empty() {
                safe = "image".into();
            }
            format!("{safe}-app-icons.zip")
        }
        _ => "favicons.zip".into(),
    }
}
fn normalize_import(
    ticket: Ticket,
    name: String,
    source: host::NativeSource,
    executables: &host::Executables,
    gate: &file_io::PublicationGate,
) -> Result<Imported, String> {
    checked(gate)?;
    let result =
        host::normalize_owned(host_ticket(ticket), source, executables, cancellation(gate))
            .map_err(|e| e.message)?;
    checked(gate)?;
    Ok(Imported {
        draft: ImageDraft {
            token: ticket.generation,
            name,
            width: result.scene.info().width,
            height: result.scene.info().height,
        },
        scene: result.scene,
    })
}
#[cfg(test)]
fn read_clipboard_source() -> Result<host::NativeSource, String> {
    Err("Native clipboard access is disabled in tests.".into())
}
#[cfg(not(test))]
fn read_clipboard_source() -> Result<host::NativeSource, String> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|_| "Could not read the clipboard.".to_string())?;
    if let Ok(image) = clipboard.get_image() {
        let width =
            u32::try_from(image.width).map_err(|_| "Clipboard image is too wide.".to_string())?;
        let height =
            u32::try_from(image.height).map_err(|_| "Clipboard image is too tall.".to_string())?;
        if width == 0
            || height == 0
            || width > core::MAX_INPUT_EDGE
            || height > core::MAX_INPUT_EDGE
            || u64::from(width) * u64::from(height) > core::MAX_INPUT_PIXELS
        {
            return Err("Clipboard image exceeds 16 million pixels or a 16,384-pixel edge.".into());
        }
        Ok(host::NativeSource::Raster(
            core::Raster::new(width, height, image.bytes.into_owned()).map_err(|e| e.message)?,
        ))
    } else {
        let svg = clipboard
            .get_text()
            .map_err(|_| "Copy an image or SVG source before choosing Paste image.".to_string())?;
        if svg.len() > 1024 * 1024 {
            return Err("Clipboard SVG exceeds the 1 MiB source limit.".into());
        }
        Ok(host::NativeSource::Svg(svg))
    }
}
fn read_selected(
    path: PathBuf,
    ticket: Ticket,
    executables: &host::Executables,
    gate: &file_io::PublicationGate,
) -> Result<Imported, String> {
    checked(gate)?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect::<String>();
    let is_svg = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let selection = file_io::ExplicitSelection::from_native_selection(path)
        .map_err(|_| "Could not authorize the selected image.".to_string())?;
    let mut file = selection
        .open_file()
        .map_err(|_| "Choose a regular image file.".to_string())?;
    let limit = if is_svg { 1024 * 1024 } else { MAX_INPUT_BYTES };
    let bytes = file
        .with_validated(|input, size| {
            gate.check()?;
            if size > limit as u64 {
                return Err(std::io::Error::other("source limit"));
            }
            let mut bytes = Vec::with_capacity(size as usize);
            input.take(limit as u64 + 1).read_to_end(&mut bytes)?;
            gate.check()?;
            if bytes.len() > limit {
                return Err(std::io::Error::other("source limit"));
            }
            Ok(bytes)
        })
        .map_err(|_| {
            "Could not read a stable source within the 32 MiB image / 1 MiB SVG limit.".to_string()
        })?;
    let source = if is_svg {
        host::NativeSource::Svg(
            String::from_utf8(bytes).map_err(|_| "SVG source must be UTF-8 text.".to_string())?,
        )
    } else {
        host::NativeSource::Encoded(bytes)
    };
    normalize_import(ticket, name, source, executables, gate)
}
struct StagedWriter {
    stage: file_io::StageFile,
    gate: file_io::PublicationGate,
}
impl Write for StagedWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.gate.check()?;
        self.stage.writer().write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.gate.check()?;
        self.stage.writer().flush()
    }
}
fn save_selected(
    path: PathBuf,
    ticket: Ticket,
    snapshot: &Snapshot,
    format: Export,
    executables: &host::Executables,
    gate: &file_io::PublicationGate,
) -> Result<bool, String> {
    checked(gate)?;
    let authorization = file_io::OutputAuthorization::from_native_save(path, &[])
        .map_err(|_| "Choose a new file in an accessible destination.".to_string())?;
    let stage = file_io::StageFile::create(authorization, gate).map_err(|_| {
        "Could not create a private output stage. Choose a new filename.".to_string()
    })?;
    let mut writer = StagedWriter {
        stage,
        gate: gate.clone(),
    };
    if format == Export::Manifest {
        let text = snapshot
            .manifest
            .as_ref()
            .ok_or_else(|| "The accepted result has no manifest.".to_string())?;
        writer
            .write_all(text.as_bytes())
            .map_err(|_| "Could not write the complete manifest.".to_string())?;
    } else {
        writer = host::export_owned(
            host_ticket(ticket),
            &snapshot.snapshot,
            match format {
                Export::Ico => host::ExportFormat::Ico,
                _ => host::ExportFormat::Package,
            },
            executables,
            writer,
            cancellation(gate),
        )
        .map_err(|e| e.message)?
        .output;
    }
    checked(gate)?;
    let published = writer.stage.publish(gate, || Ok(())).map_err(|_| {
        "Could not publish the result. Choose a new filename; existing files are kept.".to_string()
    })?;
    Ok(published.durability_warning)
}
