//! Shared native SVG family. Only explicit actions obtain local IO authority.
//! All untrusted SVG preparation/PNG encoding runs in the owned isolated child.
#[cfg(not(test))]
use super::clipboard;
use super::file_tools::file_io;
use crate::{Workspace, ui_kit};
use base64::{Engine, engine::general_purpose::STANDARD};
use polymath_svg_host as host;
use polymath_svg_tools as svg_core;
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
#[path = "utilities_svg/model.rs"]
pub(super) mod model;
#[cfg(test)]
#[path = "utilities_svg/host_tests.rs"]
mod tests;
#[path = "utilities_svg/workspace.rs"]
mod workspace;
use model::{Format, Intent, Kind, PreparedView, Route, State, Ticket};
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
static NEXT_API: AtomicU64 = AtomicU64::new(1);
fn route(id: &str) -> Option<Route> {
    match id {
        "svg-tools" => Some(Route::Tools),
        "svg-inspector" => Some(Route::Inspector),
        "svg-optimizer" => Some(Route::Optimizer),
        "svg-to-png" => Some(Route::Png),
        _ => None,
    }
}
pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}
fn error(class: &str, message: &str) -> svg_core::Error {
    svg_core::Error::new(class, message)
}
fn host_ticket(t: Ticket) -> host::Ticket {
    host::Ticket {
        instance: t.instance,
        revision: t.revision,
        generation: t.generation,
    }
}
fn next_instance() -> Result<u64, String> {
    NEXT_INSTANCE
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "SVG workspace identifiers exhausted; restart Polymath.".into())
}
#[derive(Clone)]
struct Snapshot {
    source: Ticket,
    handle: u64,
    route: Route,
    input: Arc<str>,
    options: svg_core::Options,
    optimized: Arc<str>,
    digest: String,
}
struct Replacement {
    ticket: Ticket,
    source: String,
    filename: String,
}
enum Reply {
    Prepared(Result<(PreparedView, Snapshot), svg_core::Error>),
    Imported(Result<Option<(String, String)>, svg_core::Error>),
    Saved(Result<Option<bool>, svg_core::Error>),
    Copied(Result<(), svg_core::Error>),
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
    snapshot: Option<Snapshot>,
    active: Option<Job>,
    replacement: Option<Replacement>,
    shutting_down: bool,
    notice: Option<String>,
    #[cfg(test)]
    test_executable: Option<PathBuf>,
}
impl Service {
    pub fn prepare(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.shutting_down {
            return Err("SVG workspaces are shutting down.".into());
        }
        if let Some(state) = &mut self.state {
            state.select_route(route);
        } else {
            self.state = Some(State::new(next_instance()?, route));
        }
        Ok(())
    }
    pub fn select_route(&mut self, id: &str) -> Result<(), String> {
        self.prepare(id)
    }
    pub fn has_work(&self, id: &str) -> bool {
        supports(id) && self.has_any_work()
    }
    pub fn has_any_work(&self) -> bool {
        self.busy()
            || self.replacement.is_some()
            || self.state.as_ref().is_some_and(State::has_work)
    }
    pub fn busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.busy() {
            return Err("Cancel or finish SVG processing and saving before resetting.".into());
        }
        self.state = Some(State::new(next_instance()?, route));
        self.snapshot = None;
        self.replacement = None;
        self.notice = None;
        Ok(())
    }
    pub fn release(&mut self, id: &str) {
        if supports(id) && !self.has_any_work() {
            self.state = None;
            self.snapshot = None;
        }
    }
    /// Data-only API selection/run never edits or starts the native draft.
    pub fn automation(&mut self, _id: &str) {}
    pub fn shutdown(&mut self) {
        self.shutting_down = true;
        self.replacement = None;
        if let Some(j) = &self.active {
            let _ = j.gate.request_cancel();
        }
    }
    fn current(&self, t: Ticket) -> bool {
        self.state
            .as_ref()
            .is_some_and(|s| s.instance() == t.instance && s.revision() == t.revision)
    }
    fn accepted(&self, t: Ticket, handle: u64) -> bool {
        self.current(t)
            && self
                .snapshot
                .as_ref()
                .is_some_and(|s| s.source == t && s.handle == handle)
            && self
                .state
                .as_ref()
                .is_some_and(|s| s.current() && s.result.as_ref().is_some_and(|r| r.source == t))
    }
    pub fn inspect(&self, id: &str) -> Option<serde_json::Value> {
        if !supports(id) {
            return None;
        }
        let s = self.state.as_ref()?;
        Some(
            serde_json::json!({"route":s.route.id(),"hasDraft":s.has_work(),"busy":self.busy(),"cancelling":s.cancelling||self.active.as_ref().is_some_and(|j|j.gate.is_cancelled()),"pendingReplacement":self.replacement.is_some(),"sourceBytes":s.source.len(),"resultCurrent":s.current(),"resultBytes":s.result.as_ref().map(|r|r.data.svg.len()),"preview":s.result.as_ref().map(|r|[r.data.width,r.data.height]),"png":s.result.as_ref().map(|r|[r.data.dimensions.png_width,r.data.dimensions.png_height]),"errorClass":s.error.as_ref().map(|e|e.class.as_str())}),
        )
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
            .name("Polymath SVG".into())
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
                    s.finish_host(ticket);
                    s.error = Some(error("worker", "Could not start the SVG operation."));
                }
            }
        }
    }
    fn begin_host(&mut self, kind: Kind) -> Result<Ticket, String> {
        if self.busy() || self.shutting_down || self.replacement.is_some() {
            return Err("Finish or cancel the current SVG operation first.".into());
        }
        self.notice = None;
        self.state
            .as_mut()
            .and_then(|s| s.begin_host(kind))
            .ok_or_else(|| "The SVG workspace is unavailable.".into())
    }
    fn update(&mut self, intent: Intent, ctx: &egui::Context) {
        let Intent::Prepare {
            ticket,
            route,
            source,
            filename,
            options,
        } = intent
        else {
            return;
        };
        if self.busy() || self.shutting_down {
            if let Some(s) = &mut self.state {
                s.cancelled(ticket);
            }
            return;
        }
        let executable = match self.executable() {
            Ok(p) => p,
            Err(e) => {
                if let Some(s) = &mut self.state {
                    s.accept(ctx, ticket, Err(e));
                }
                return;
            }
        };
        let gate = file_io::PublicationGate::new(ticket.generation);
        let cancel_gate = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Prepared(prepare_owned(
                ticket,
                route,
                source,
                filename,
                options,
                executable,
                Arc::new(move || cancel_gate.check().is_err()),
            ))
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if let Some(j) = &self.active {
            if !self.current(j.ticket) || self.shutting_down {
                let _ = j.gate.request_cancel();
            }
        }
        if self.active.as_ref().is_some_and(|j| j.thread.is_finished()) {
            let Some(j) = self.active.take() else {
                return;
            };
            let _ = j.thread.join();
            let cancelled = j.gate.is_cancelled() || self.shutting_down;
            let current = self.current(j.ticket);
            let reply = j.receive.try_recv();
            if let Some(s) = &mut self.state {
                match reply {
                    Ok(Reply::Prepared(result)) => {
                        if cancelled {
                            s.cancelled(j.ticket);
                        } else {
                            match result {
                                Ok((view, snapshot)) => {
                                    if s.accept(ctx, j.ticket, Ok(view)) {
                                        self.snapshot = Some(snapshot);
                                    }
                                }
                                Err(e) => {
                                    s.accept(ctx, j.ticket, Err(e));
                                }
                            }
                        }
                    }
                    Ok(Reply::Imported(result)) => {
                        if cancelled {
                            s.cancelled(j.ticket);
                        } else if s.finish_host(j.ticket) && current {
                            match result {
                                Ok(Some((source, filename))) => {
                                    if s.has_work() {
                                        self.replacement = Some(Replacement {
                                            ticket: j.ticket,
                                            source,
                                            filename,
                                        });
                                    } else if let Err(e) = s.replace_source(source, filename) {
                                        s.error = Some(e);
                                    }
                                }
                                Ok(None) => {}
                                Err(e) => s.error = Some(e),
                            }
                        } else {
                            s.finish_host(j.ticket);
                        }
                    }
                    Ok(Reply::Saved(result)) => {
                        let committed = result.as_ref().ok().is_some_and(Option::is_some);
                        if committed {
                            let warning = result.as_ref().ok().and_then(|v| *v).unwrap_or(false);
                            s.finish_export(j.ticket, result.map(|v| v.is_some()));
                            self.notice = Some(
                                if warning {
                                    "Saved. The destination could not confirm its directory sync."
                                } else {
                                    "Saved."
                                }
                                .into(),
                            );
                        } else if cancelled {
                            s.cancelled(j.ticket);
                        } else {
                            s.finish_export(j.ticket, result.map(|v| v.is_some()));
                        }
                    }
                    Ok(Reply::Copied(result)) => {
                        let valid = s.finish_host(j.ticket);
                        if result.is_ok() {
                            self.notice = Some("Copied.".into());
                        } else if valid && !cancelled {
                            s.notice = Some("Could not copy the selected SVG text.".into());
                        }
                    }
                    Err(_) => {
                        s.finish_host(j.ticket);
                        if current && !cancelled {
                            s.error = Some(error(
                                "worker",
                                "The SVG operation stopped before completion. Try again.",
                            ));
                        }
                    }
                }
            }
        }
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
    fn cancel(&mut self, t: Ticket) {
        if let Some(j) = &self.active {
            if j.ticket == t {
                let _ = j.gate.request_cancel();
            }
        }
    }
    fn import_path(&mut self, path: PathBuf, ctx: &egui::Context) -> Result<(), String> {
        let ticket = self.begin_host(Kind::Import)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported(read_selected(path, &g).map(Some))
        });
        Ok(())
    }
    pub fn accept_files(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) -> Result<(), String> {
        if self.state.is_none() {
            return Err("Open an SVG workspace before dropping a file.".into());
        }
        if files.len() != 1 {
            return Err("Choose one SVG source file at a time.".into());
        }
        let Some(path) = files.into_iter().next() else {
            return Err("Choose an SVG file.".into());
        };
        self.import_path(path, ctx)
    }
    fn open(&mut self, frame: &eframe::Frame, ctx: &egui::Context) -> Result<(), String> {
        let ticket = self.begin_host(Kind::Import)?;
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Open SVG")
            .add_filter("SVG", &["svg"]);
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported((|| {
                let Some(file) = pollster::block_on(dialog.pick_file()) else {
                    return Ok(None);
                };
                g.check()
                    .map_err(|_| error("cancelled", "Open cancelled."))?;
                read_selected(file.path().to_path_buf(), &g).map(Some)
            })())
        });
        Ok(())
    }
    fn paste(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let ticket = self.begin_host(Kind::Import)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Imported((|| {
                g.check()
                    .map_err(|_| error("cancelled", "Paste cancelled."))?;
                #[cfg(not(test))]
                let text = arboard::Clipboard::new()
                    .and_then(|mut c| c.get_text())
                    .map_err(|_| {
                        error(
                            "clipboard",
                            "The clipboard does not contain readable SVG text.",
                        )
                    })?;
                #[cfg(test)]
                let text = String::new();
                validate_source(&text)?;
                g.check()
                    .map_err(|_| error("cancelled", "Paste cancelled."))?;
                Ok(Some((text, "clipboard.svg".into())))
            })())
        });
        Ok(())
    }
    fn copy(&mut self, text: Arc<str>, ctx: &egui::Context) -> Result<(), String> {
        if text.len() > svg_core::MAX_OUTPUT_BYTES {
            return Err("Selected SVG text exceeds the clipboard limit.".into());
        }
        let ticket = self.begin_host(Kind::Copy)?;
        let gate = file_io::PublicationGate::new(ticket.generation);
        let g = gate.clone();
        self.spawn(ticket, gate, ctx, move || {
            Reply::Copied((|| {
                g.begin_commit()
                    .map_err(|_| error("cancelled", "Copy cancelled."))?;
                #[cfg(not(test))]
                clipboard::copy_sensitive(text.to_string())
                    .map_err(|_| error("clipboard", "Could not copy the SVG text."))?;
                #[cfg(test)]
                let _ = text;
                g.mark_published()
                    .map_err(|_| error("clipboard", "Clipboard operation could not finish."))?;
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
        if self.busy() || self.shutting_down || !self.accepted(source, handle) {
            if let Some(s) = &mut self.state {
                s.finish_export(
                    ticket,
                    Err(error("stale", "Update the SVG result before saving.")),
                );
            }
            return;
        }
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let executable = match self.executable() {
            Ok(p) => p,
            Err(e) => {
                if let Some(s) = &mut self.state {
                    s.finish_export(ticket, Err(e));
                }
                return;
            }
        };
        let extension = if format == Format::Png { "png" } else { "svg" };
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Save SVG result to a new file")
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
                    &executable,
                    &g,
                )
                .map(Some)
            })())
        });
    }
    fn executable(&self) -> Result<PathBuf, svg_core::Error> {
        #[cfg(test)]
        if let Some(path) = &self.test_executable {
            return Ok(path.clone());
        }
        std::env::current_exe()
            .map_err(|_| error("worker", "Could not locate the owned SVG worker."))
    }
    fn replace_pending(&mut self) -> Result<(), String> {
        let Some(replacement) = self.replacement.take() else {
            return Ok(());
        };
        if !self.current(replacement.ticket) || self.busy() {
            return Err("The SVG draft changed. Choose the replacement again.".into());
        }
        let Some(state) = &mut self.state else {
            return Err("The SVG workspace is unavailable.".into());
        };
        state
            .replace_source(replacement.source, replacement.filename)
            .map_err(|e| e.message)?;
        self.snapshot = None;
        self.notice = None;
        Ok(())
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        id: &str,
        dark: bool,
        exports_busy: bool,
        shortcuts: bool,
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
        let blocked =
            exports_busy || self.busy() || self.shutting_down || self.replacement.is_some();
        // Only SVG-owned focused editors may have Copy/Cut suppressed. Foreign
        // modal text fields retain their own events and clipboard commands.
        guard_clipboard_input(ui.ctx(), shortcuts, blocked);
        workspace::begin_clipboard_frame(ui.ctx());
        let command_start = ui.ctx().output(|out| out.commands.len());
        let mut replace = false;
        let mut keep = false;
        let intents=egui::ScrollArea::vertical().id_salt("svg-family-workspace").auto_shrink([false,false]).show(ui,|ui|{
            if self.replacement.is_some(){
                ui.label(egui::RichText::new("Replace this SVG?").strong());
                ui.add(egui::Label::new("The opened source will replace the current shared SVG draft. Your options are kept.").wrap());
                ui.horizontal_wrapped(|ui|{keep=ui.add_enabled(shortcuts,egui::Button::new("Keep current SVG")).clicked();replace=ui.add_enabled(shortcuts,egui::Button::new("Replace SVG")).clicked();});
            }
            if let Some(notice)=&self.notice{ui.add(egui::Label::new(notice).wrap());}
            let Some(state)=&mut self.state else{return Vec::new();};
            ui.add_enabled_ui(shortcuts&&self.replacement.is_none()&&!self.shutting_down,|ui|workspace::show(ui,state,&theme,&workspace::Frame{narrow:ui.ctx().content_rect().width()<720.0,external_busy:exports_busy})).inner
        }).inner;
        if keep {
            self.replacement = None;
        }
        if replace {
            if let Err(e) = self.replace_pending() {
                self.notice = Some(e);
            }
        }
        // Edits revoke the same gate checked by staging publication in this frame.
        if let Some(job) = &self.active {
            if !self.current(job.ticket) {
                let _ = job.gate.request_cancel();
            }
        }
        let selection = take_workspace_copy(ui.ctx(), command_start);
        // Keyboard Copy/Cut has priority over other new actions in the same frame.
        if let Some(text) = selection {
            if shortcuts && !blocked {
                if let Err(e) = self.copy(Arc::from(text), ui.ctx()) {
                    self.notice = Some(e);
                }
            }
        }
        for intent in intents {
            if self.shutting_down || !shortcuts {
                break;
            }
            match intent {
                Intent::Open { .. } if !exports_busy => {
                    if let Err(e) = self.open(frame, ui.ctx()) {
                        self.notice = Some(e);
                    }
                }
                Intent::Paste { .. } if !exports_busy => {
                    if let Err(e) = self.paste(ui.ctx()) {
                        self.notice = Some(e);
                    }
                }
                i @ Intent::Prepare { .. } if !exports_busy => self.update(i, ui.ctx()),
                Intent::Cancel(ticket) => self.cancel(ticket),
                Intent::Copy { source, text } if !exports_busy => {
                    let valid = self.snapshot.as_ref().is_some_and(|p| {
                        self.accepted(source, p.handle) && p.optimized.as_ref() == text.as_ref()
                    });
                    if valid {
                        if let Err(e) = self.copy(text, ui.ctx()) {
                            self.notice = Some(e);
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
    pub(super) fn with_test_executable(path: PathBuf) -> Self {
        let mut service = Self::default();
        service.test_executable = Some(path);
        service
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
    let mut selection = None;
    ctx.output_mut(|out| {
        // Prefix commands were emitted by other UI and retain their original order.
        let tail = out.commands.split_off(start.min(out.commands.len()));
        for command in tail {
            if let egui::OutputCommand::CopyText(text) = command {
                selection = Some(text);
            } else {
                out.commands.push(command);
            }
        }
    });
    selection
}

impl Drop for Service {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn validate_source(source: &str) -> Result<(), svg_core::Error> {
    if source.len() > svg_core::MAX_SOURCE_BYTES {
        return Err(error(
            "source-limit",
            "SVG source exceeds the 1 MiB input limit.",
        ));
    }
    if source.trim_start_matches('\u{feff}').trim().is_empty() {
        return Err(error("empty-source", "The selected source is empty."));
    }
    Ok(())
}
fn read_selected(
    path: PathBuf,
    gate: &file_io::PublicationGate,
) -> Result<(String, String), svg_core::Error> {
    gate.check()
        .map_err(|_| error("cancelled", "Open cancelled."))?;
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image.svg")
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect::<String>();
    let selection = file_io::ExplicitSelection::from_native_selection(path)
        .map_err(|_| error("open", "Could not authorize the selected SVG file."))?;
    let mut file = selection
        .open_file()
        .map_err(|_| error("open", "Choose a regular SVG source file."))?;
    let bytes = file
        .with_validated(|input, size| {
            gate.check()?;
            if size > svg_core::MAX_SOURCE_BYTES as u64 {
                return Err(std::io::Error::other("source limit"));
            }
            let mut bytes = Vec::with_capacity(size as usize);
            input
                .take(svg_core::MAX_SOURCE_BYTES as u64 + 1)
                .read_to_end(&mut bytes)?;
            gate.check()?;
            if bytes.len() > svg_core::MAX_SOURCE_BYTES {
                return Err(std::io::Error::other("source limit"));
            }
            Ok(bytes)
        })
        .map_err(|_| {
            error(
                "open",
                "Could not read a stable UTF-8 SVG file within the 1 MiB limit.",
            )
        })?;
    let source = String::from_utf8(bytes)
        .map_err(|_| error("encoding", "SVG source must be UTF-8 text."))?;
    validate_source(&source)?;
    Ok((source, filename))
}
fn filenames(original: &str, dimensions: &svg_core::Dimensions) -> (String, String) {
    let leaf = original.rsplit(['/', '\\']).next().unwrap_or("image");
    let stem = if leaf.to_ascii_lowercase().ends_with(".svg") {
        &leaf[..leaf.len() - 4]
    } else {
        leaf
    };
    let stem = stem
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect::<String>();
    let stem = if stem.trim().is_empty() {
        "image"
    } else {
        stem.trim()
    };
    (
        format!("{stem}.min.svg"),
        format!(
            "{stem}@{}x.png",
            f64::from(dimensions.png_width) / dimensions.intrinsic_width
        ),
    )
}
fn prepare_owned(
    ticket: Ticket,
    route: Route,
    source: Arc<str>,
    filename: String,
    options: svg_core::Options,
    executable: PathBuf,
    cancel: host::Cancellation,
) -> Result<(PreparedView, Snapshot), svg_core::Error> {
    let job = host::PreparedJob::from_explicit_update(
        host_ticket(ticket),
        route.id(),
        source.to_string(),
        options.clone(),
        model::PREVIEW_EDGE,
    )?;
    let complete = host::run_owned(job, &executable, Vec::new(), cancel)?;
    let received = complete.response;
    let metadata = received.metadata;
    let optimized: Arc<str> = Arc::from(
        metadata
            .svg
            .ok_or_else(|| error("protocol", "The SVG worker returned no optimized source."))?,
    );
    let dimensions = svg_core::Dimensions {
        intrinsic_width: metadata.dimensions.intrinsic_width,
        intrinsic_height: metadata.dimensions.intrinsic_height,
        png_width: metadata.dimensions.png_width,
        png_height: metadata.dimensions.png_height,
    };
    let (svg_filename, png_filename) = filenames(&filename, &dimensions);
    let view = PreparedView {
        handle: ticket.generation,
        svg: Arc::clone(&optimized),
        inspection: metadata.inspection.into_core(),
        dimensions,
        diagnostics: metadata.diagnostics,
        width: metadata.body_width,
        height: metadata.body_height,
        rgba: received.output,
        svg_filename,
        png_filename,
    };
    let snapshot = Snapshot {
        source: ticket,
        handle: ticket.generation,
        route,
        input: source,
        options,
        optimized,
        digest: metadata.svg_sha256,
    };
    Ok((view, snapshot))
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
    format: Format,
    executable: &std::path::Path,
    gate: &file_io::PublicationGate,
) -> Result<bool, svg_core::Error> {
    gate.check()
        .map_err(|_| error("cancelled", "Save cancelled."))?;
    let authorization =
        file_io::OutputAuthorization::from_native_save(path, &[]).map_err(|_| {
            error(
                "destination",
                "Choose a new file in an accessible destination.",
            )
        })?;
    let stage = file_io::StageFile::create(authorization, gate).map_err(|_| {
        error(
            "destination",
            "Could not create a private output stage. Choose a new filename.",
        )
    })?;
    let mut writer = StagedWriter {
        stage,
        gate: gate.clone(),
    };
    match format {
        Format::Svg => {
            for chunk in snapshot.optimized.as_bytes().chunks(64 * 1024) {
                writer
                    .write_all(chunk)
                    .map_err(|_| error("write", "Could not write the new SVG file."))?;
            }
        }
        Format::Png => {
            let job = host::PreparedJob::from_explicit_png_save(
                host_ticket(ticket),
                snapshot.route.id(),
                snapshot.input.to_string(),
                snapshot.options.clone(),
                snapshot.digest.clone(),
            )?;
            let g = gate.clone();
            writer = host::run_owned(
                job,
                executable,
                writer,
                Arc::new(move || g.check().is_err()),
            )?
            .response
            .output;
        }
    }
    gate.check()
        .map_err(|_| error("cancelled", "Save cancelled."))?;
    let published = writer.stage.publish(gate, || Ok(())).map_err(|_| {
        error(
            "publication",
            "Could not publish the result. Choose a new filename; existing files are kept.",
        )
    })?;
    Ok(published.durability_warning)
}

pub(super) fn compute_api(
    id: &str,
    input: &str,
    parameters: &polymath_local_tools::Parameters,
    cancel: host::Cancellation,
) -> Result<polymath_local_tools::Output, String> {
    let executable =
        std::env::current_exe().map_err(|_| "Could not locate the owned SVG worker.".to_owned())?;
    compute_api_with_executable(id, input, parameters, cancel, &executable)
}
/// Host-owned executable argument is internal, never supplied by API input.
pub(super) fn compute_api_with_executable(
    id: &str,
    input: &str,
    parameters: &polymath_local_tools::Parameters,
    cancel: host::Cancellation,
    executable: &std::path::Path,
) -> Result<polymath_local_tools::Output, String> {
    if !supports(id) {
        return Err("Unknown SVG workspace.".into());
    }
    if parameters
        .keys()
        .any(|key| !matches!(key.as_str(), "options" | "preview_edge"))
    {
        return Err("Unknown SVG parameter.".into());
    }
    validate_source(input).map_err(|e| e.message)?;
    let option_text = parameters.get("options").map_or("{}", String::as_str);
    if option_text.len() > 64 * 1024 {
        return Err("SVG options exceed their 64 KiB limit.".into());
    }
    let options: svg_core::Options = serde_json::from_str(option_text)
        .map_err(|_| "SVG options contain an unknown or invalid value.".to_owned())?;
    options.validate().map_err(|e| e.message)?;
    let edge = match parameters.get("preview_edge") {
        Some(s) => s
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=model::PREVIEW_EDGE).contains(n))
            .ok_or_else(|| "Preview edge must be an integer from 1 to 640.".to_owned())?,
        None => 128,
    };
    let generation = NEXT_API
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "SVG operation identifiers exhausted; restart Polymath.".to_owned())?;
    let ticket = host::Ticket {
        instance: u64::MAX,
        revision: 0,
        generation,
    };
    let request = host::ComputeRequest {
        route: id.to_owned(),
        source: input.to_owned(),
        options,
        preview_edge: edge,
    };
    let completed = host::compute_owned(ticket, request.clone(), executable, Arc::clone(&cancel))
        .map_err(|e| e.message)?;
    let response = completed.response;
    let metadata = response.metadata;
    let mut result = serde_json::json!({"optimizedSvg":metadata.svg,"dimensions":metadata.dimensions,"inspection":metadata.inspection,"diagnostics":metadata.diagnostics,"preview":{"width":metadata.body_width,"height":metadata.body_height,"rgbaBase64":STANDARD.encode(response.output)}});
    if id == "svg-to-png" {
        let job = host::PreparedJob::from_data_only_png(ticket, request, metadata.svg_sha256)
            .map_err(|e| e.message)?;
        let exceeded = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let sink = BoundedPng {
            bytes: Vec::new(),
            exceeded: Arc::clone(&exceeded),
        };
        let completed=host::run_owned(job,executable,sink,Arc::clone(&cancel)).map_err(|e|if exceeded.load(Ordering::Acquire){"SVG API PNG exceeds its 2 MiB result limit. Reduce output size or use native Save PNG.".to_owned()}else{e.message})?;
        let bytes = completed.response.output.bytes;
        result["png"] = serde_json::json!({"width":completed.response.metadata.body_width,"height":completed.response.metadata.body_height,"base64":STANDARD.encode(&bytes),"sha256":host::sha256(&bytes)});
    }
    if cancel() {
        return Err("SVG operation cancelled.".into());
    }
    polymath_local_tools::Output::json(&result).map_err(|_|"SVG API result exceeds the 4 MiB limit. Reduce preview or output size, or use native Save.".into())
}
struct BoundedPng {
    bytes: Vec<u8>,
    exceeded: Arc<std::sync::atomic::AtomicBool>,
}
impl Write for BoundedPng {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len().saturating_add(bytes.len()) > 2 * 1024 * 1024 {
            self.exceeded.store(true, Ordering::Release);
            return Err(std::io::Error::other("result limit"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "utilities_svg/component_tests.rs"]
mod component_tests;
