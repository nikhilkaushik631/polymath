//! Transient native HTTP/cURL family. Only a visible Send intent grants network authority.
//! No request, header, response, path, or generated source enters diagnostics or settings.
#[cfg(not(test))]
use super::clipboard;
use super::file_tools::file_io;
use crate::{Workspace, ui_kit};
use base64::{Engine, engine::general_purpose::STANDARD};
use polymath_request_host as transport;
use polymath_request_tools as request_core;
use std::io::Write;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc,
};
use std::time::Duration;

#[cfg(test)]
#[path = "utilities_requests/component_tests.rs"]
mod component_tests;
#[path = "utilities_requests/model.rs"]
pub(super) mod model;
#[cfg(test)]
#[path = "utilities_requests/controller_tests.rs"]
mod tests;
#[path = "utilities_requests/workspace.rs"]
mod workspace;

use model::{Code, Intent, Job, Response, ResponseHeader, Route, State, Ticket};
static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);

pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}
fn route(id: &str) -> Option<Route> {
    match id {
        "http-client" => Some(Route::Http),
        "curl-converter" => Some(Route::Converter),
        _ => None,
    }
}
fn host_ticket(ticket: Ticket) -> transport::Ticket {
    transport::Ticket {
        instance: ticket.instance,
        revision: ticket.revision,
        generation: ticket.generation,
    }
}
enum OfflineTask {
    Import {
        ticket: Ticket,
        command: String,
    },
    Generate {
        ticket: Ticket,
        request: request_core::Request,
        target: String,
    },
}
impl OfflineTask {
    fn ticket(&self) -> Ticket {
        match self {
            Self::Import { ticket, .. } | Self::Generate { ticket, .. } => *ticket,
        }
    }
}
enum OfflineReply {
    Import(Result<request_core::Request, String>),
    Code(Result<Code, String>),
}
struct ResponseJob {
    ticket: Ticket,
    receive: mpsc::Receiver<Result<Response, String>>,
}
enum CopyPayload {
    Text(String),
    Bytes { bytes: Arc<[u8]>, base64: bool },
}
impl CopyPayload {
    fn into_text(self) -> Result<String, &'static str> {
        match self {
            Self::Text(text) => Ok(text),
            Self::Bytes {
                bytes,
                base64: true,
            } => Ok(STANDARD.encode(bytes)),
            Self::Bytes {
                bytes,
                base64: false,
            } => String::from_utf8(bytes.to_vec())
                .map_err(|_| "Body is not valid UTF-8; copy Base64 instead."),
        }
    }
}
struct OfflineJob {
    ticket: Ticket,
    receive: mpsc::Receiver<OfflineReply>,
}
enum ExportReply {
    Copied,
    Dismissed,
    Saved { durability_warning: bool },
}
struct ExportJob {
    gate: file_io::PublicationGate,
    receive: mpsc::Receiver<Result<ExportReply, String>>,
}

#[derive(Default)]
pub(super) struct Service {
    state: Option<State>,
    route: Option<Route>,
    network: transport::Service,
    network_ticket: Option<Ticket>,
    response_job: Option<ResponseJob>,
    offline: Option<OfflineJob>,
    pending: Option<OfflineTask>,
    export: Option<ExportJob>,
    export_generation: u64,
    shutting_down: bool,
    notice: Option<String>,
    export_error: Option<String>,
    network_error_class: Option<String>,
}
impl Service {
    pub fn prepare(&mut self, id: &str) -> Result<(), String> {
        let Some(route) = route(id) else {
            return Ok(());
        };
        if self.shutting_down {
            return Err("Request tools are shutting down.".into());
        }
        if self.state.is_none() {
            let instance = NEXT_INSTANCE
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_| "Request workspace identifiers exhausted; restart Polymath.")?;
            self.state = Some(State::new(instance, route));
        } else if self.route != Some(route) {
            if let Some(state) = &mut self.state {
                state.select_route(route);
            }
        }
        self.route = Some(route);
        Ok(())
    }
    pub fn has_work(&self, id: &str) -> bool {
        supports(id) && self.has_any_work()
    }
    pub fn has_any_work(&self) -> bool {
        self.busy() || self.state.as_ref().is_some_and(State::has_work)
    }
    pub fn busy(&self) -> bool {
        self.network.busy()
            || self.response_job.is_some()
            || self.offline.is_some()
            || self.pending.is_some()
            || self.export.is_some()
    }
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        if !supports(id) {
            return Ok(());
        }
        if self.busy() {
            return Err("Cancel or finish current request, conversion and save operations before clearing both tools.".into());
        }
        self.state = None;
        self.route = None;
        self.notice = None;
        self.export_error = None;
        self.network_error_class = None;
        self.prepare(id)
    }
    /// A clean route eviction never discards a shared family with work on the other route.
    pub fn release(&mut self, id: &str) {
        if supports(id) && !self.has_any_work() {
            self.state = None;
            self.route = None;
        }
    }
    pub fn shutdown(&mut self) {
        self.shutting_down = true;
        self.pending = None;
        if let Some(state) = &mut self.state {
            state.importing = None;
            state.generating = None;
            state.needs_code = false;
            if state.sending.is_some() {
                state.cancelling = true;
            }
        }
        self.network.cancel();
        if let Some(job) = &self.export {
            let _ = job.gate.request_cancel();
        }
        // Retain receiver/job ownership until every active worker/picker reaches its terminal state.
    }
    #[cfg(test)]
    pub(super) fn test_state(&self) -> Option<&State> {
        self.state.as_ref()
    }
    pub fn inspect(&self, id: &str) -> Option<serde_json::Value> {
        if !supports(id) {
            return None;
        }
        let state = self.state.as_ref()?;
        Some(serde_json::json!({
            "route": match self.route { Some(Route::Http)=>"http-client",Some(Route::Converter)=>"curl-converter",None=>"none" },
            "has_draft": state.has_work(), "busy": self.busy(), "shutting_down":self.shutting_down,
            "jobs":{"offline":self.offline.is_some(),"queued":self.pending.is_some(),"network":self.network.busy(),"response":self.response_job.is_some(),"export":self.export.is_some()},
            "cancelling":state.cancelling,
            "response":state.response.as_ref().map(|response| serde_json::json!({"status":response.status,"bytes":response.body.len(),"headers":response.headers.len(),"current":state.response_current(),"stale":!state.response_current()})),
            "code":state.code.as_ref().map(|code| serde_json::json!({"target":code.target,"bytes":code.text.len(),"current":state.code_current()})),
            "error":{"network":state.error.is_some(),"import":state.import_error.is_some(),"code":state.code_error.is_some(),"export":self.export_error.is_some(),"class":self.network_error_class}
        }))
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if let Some(ticket) = self.network_ticket {
            let mut current = host_ticket(ticket);
            if let Some(state) = &self.state {
                current.revision = state.current_revision();
            }
            if let Some(event) = self.network.poll(current) {
                self.network_ticket = None;
                match event {
                    transport::Event::Complete {
                        ticket: returned,
                        result,
                    } if returned == host_ticket(ticket) => {
                        let current = self.state.as_ref().is_some_and(|s| s.expects(ticket));
                        if current {
                            self.network_error_class = result
                                .as_ref()
                                .err()
                                .map(|e| safe_error_class(&e.class).into());
                        }
                        match result {
                            Ok(response) if current && !self.shutting_down => {
                                self.start_response(ticket, response, ctx)
                            }
                            Ok(_) => {
                                if let Some(state) = &mut self.state {
                                    state.accept_response(
                                        ticket,
                                        Err("An earlier response was discarded.".into()),
                                    );
                                }
                            }
                            Err(error) => {
                                if let Some(state) = &mut self.state {
                                    state.accept_response(ticket, Err(error.message));
                                }
                            }
                        }
                    }
                    _ => {
                        if let Some(state) = &mut self.state {
                            state.accept_response(
                                ticket,
                                Err("An earlier request was discarded.".into()),
                            );
                        }
                    }
                }
            }
        }
        let response_reply =
            self.response_job
                .as_ref()
                .and_then(|job| match job.receive.try_recv() {
                    Ok(reply) => Some(reply),
                    Err(mpsc::TryRecvError::Empty) => None,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        Some(Err("Response preparation stopped.".into()))
                    }
                });
        if let Some(reply) = response_reply {
            if let Some(job) = self.response_job.take() {
                if let Some(state) = &mut self.state {
                    state.accept_response(job.ticket, reply);
                }
            }
        }
        let offline_reply = self
            .offline
            .as_ref()
            .and_then(|job| match job.receive.try_recv() {
                Ok(reply) => Some(reply),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(match job.ticket.job {
                    Job::Import => {
                        OfflineReply::Import(Err("The local import worker stopped.".into()))
                    }
                    _ => OfflineReply::Code(Err("The local code worker stopped.".into())),
                }),
            });
        if let Some(reply) = offline_reply {
            if let Some(job) = self.offline.take() {
                if !self.shutting_down {
                    if let Some(state) = &mut self.state {
                        match reply {
                            OfflineReply::Import(result) => {
                                state.accept_import(job.ticket, result);
                            }
                            OfflineReply::Code(result) => {
                                state.accept_code(job.ticket, result);
                            }
                        }
                    }
                }
            }
        }
        if self.offline.is_none() && !self.shutting_down {
            if let Some(task) = self.pending.take() {
                if self
                    .state
                    .as_ref()
                    .is_some_and(|state| state.expects(task.ticket()))
                {
                    self.start_offline(task, ctx);
                }
            }
        }
        let export_reply = self
            .export
            .as_ref()
            .and_then(|job| match job.receive.try_recv() {
                Ok(reply) => Some(reply),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("The clipboard or save worker stopped.".into()))
                }
            });
        if let Some(reply) = export_reply {
            self.export = None;
            match reply {
                Ok(ExportReply::Copied)=>self.notice=Some("Copied.".into()),
                Ok(ExportReply::Dismissed)=>self.notice=Some("Save cancelled. Your result is kept.".into()),
                Ok(ExportReply::Saved{durability_warning:false})=>self.notice=Some("Saved.".into()),
                Ok(ExportReply::Saved{durability_warning:true})=>self.notice=Some("The complete file was saved, but the destination directory could not be synchronized. Keep the original result until you verify the file.".into()),
                Err(error)=>self.export_error=Some(error),
            }
        }
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(25));
        }
    }
    fn start_response(
        &mut self,
        ticket: Ticket,
        response: transport::Response,
        ctx: &egui::Context,
    ) {
        let (send, receive) = mpsc::sync_channel(1);
        let repaint = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("Polymath response preparation".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    response_from_transport(response)
                }))
                .unwrap_or_else(|_| Err("Response preparation could not complete.".into()));
                let _ = send.send(result);
                repaint.request_repaint();
            });
        if spawned.is_ok() {
            self.response_job = Some(ResponseJob { ticket, receive });
        } else if let Some(state) = &mut self.state {
            state.accept_response(ticket, Err("Could not prepare the response.".into()));
        }
    }
    fn start_offline(&mut self, task: OfflineTask, ctx: &egui::Context) {
        let ticket = task.ticket();
        let (send, receive) = mpsc::sync_channel(1);
        let repaint = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("Polymath request conversion".into())
            .spawn(move || {
                let reply =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_offline(task)))
                        .unwrap_or_else(|_| match ticket.job {
                            Job::Import => {
                                OfflineReply::Import(Err("Local import could not complete.".into()))
                            }
                            _ => OfflineReply::Code(Err(
                                "Local code generation could not complete.".into(),
                            )),
                        });
                let _ = send.send(reply);
                repaint.request_repaint();
            });
        match spawned {
            Ok(_) => self.offline = Some(OfflineJob { ticket, receive }),
            Err(_) => {
                if let Some(state) = &mut self.state {
                    match ticket.job {
                        Job::Import => {
                            state
                                .accept_import(ticket, Err("Could not start local import.".into()));
                        }
                        _ => {
                            state.accept_code(
                                ticket,
                                Err("Could not start local code generation.".into()),
                            );
                        }
                    }
                }
            }
        }
    }
    fn queue_offline(&mut self, task: OfflineTask, ctx: &egui::Context) {
        if self.offline.is_none() {
            self.start_offline(task, ctx);
            return;
        }
        // Keep one newest pending command. An explicit import takes priority over automatic code.
        if matches!(&self.pending, Some(OfflineTask::Import { .. }))
            && matches!(&task, OfflineTask::Generate { .. })
        {
            if let Some(state) = &mut self.state {
                state.generating = None;
                state.needs_code = true;
            }
            return;
        }
        self.pending = Some(task);
    }
    fn send_explicit(
        &mut self,
        ticket: Ticket,
        request: request_core::Request,
        receive_limit: usize,
    ) {
        let result = transport::PreparedSend::from_explicit_send(
            request,
            receive_limit,
            host_ticket(ticket),
        )
        .and_then(|prepared| {
            let executable = std::env::current_exe().map_err(|_| transport::Failure {
                class: "worker".into(),
                message: "Could not locate the owned request worker.".into(),
            })?;
            self.network.start(prepared, &executable)
        });
        match result {
            Ok(()) => {
                self.network_ticket = Some(ticket);
                self.network_error_class = None;
            }
            Err(error) => {
                self.network_error_class = Some(safe_error_class(&error.class).into());
                if let Some(state) = &mut self.state {
                    state.accept_response(ticket, Err(error.message));
                }
            }
        }
    }
    fn export_gate(&mut self) -> Result<file_io::PublicationGate, String> {
        if self.export.is_some() {
            return Err("Wait for the current clipboard or save operation.".into());
        }
        self.export_generation = self
            .export_generation
            .checked_add(1)
            .ok_or("Export identifiers exhausted; restart Polymath.")?;
        self.notice = None;
        self.export_error = None;
        Ok(file_io::PublicationGate::new(self.export_generation))
    }
    fn start_copy(&mut self, payload: CopyPayload, ctx: &egui::Context) {
        let gate = match self.export_gate() {
            Ok(g) => g,
            Err(e) => {
                self.export_error = Some(e);
                return;
            }
        };
        let worker_gate = gate.clone();
        let repaint = ctx.clone();
        let (send, receive) = mpsc::sync_channel(1);
        let spawned = std::thread::Builder::new()
            .name("Polymath request clipboard".into())
            .spawn(move || {
                let result = (|| -> Result<ExportReply, &'static str> {
                    worker_gate.check().map_err(|_| "Copy cancelled.")?;
                    let text = payload.into_text()?;
                    worker_gate.check().map_err(|_| "Copy cancelled.")?;
                    worker_gate.begin_commit().map_err(|_| "Copy cancelled.")?;
                    #[cfg(not(test))]
                    clipboard::copy_sensitive(text)
                        .map_err(|_| "Could not copy the selected text.")?;
                    #[cfg(test)]
                    let _ = text;
                    worker_gate
                        .mark_published()
                        .map_err(|_| "Clipboard operation could not finish.")?;
                    Ok(ExportReply::Copied)
                })()
                .map_err(String::from);
                let _ = send.send(result);
                repaint.request_repaint();
            });
        if spawned.is_ok() {
            self.export = Some(ExportJob { gate, receive });
        } else {
            self.export_error = Some("Could not start the sensitive clipboard worker.".into());
        }
    }
    fn start_save(
        &mut self,
        filename: String,
        bytes: Arc<[u8]>,
        frame: &eframe::Frame,
        ctx: &egui::Context,
    ) {
        let gate = match self.export_gate() {
            Ok(g) => g,
            Err(e) => {
                self.export_error = Some(e);
                return;
            }
        };
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Save request tool output to a new file")
            .set_file_name(filename);
        let worker_gate = gate.clone();
        let repaint = ctx.clone();
        let (send, receive) = mpsc::sync_channel(1);
        let spawned = std::thread::Builder::new()
            .name("Polymath request save".into())
            .spawn(move || {
                let result = (|| {
                    let selected = pollster::block_on(dialog.save_file());
                    let Some(selected) = selected else {
                        return Ok(ExportReply::Dismissed);
                    };
                    worker_gate
                        .check()
                        .map_err(|_| "Save cancelled before publication.".to_owned())?;
                    save_new_file(selected.path().to_path_buf(), &bytes, &worker_gate)
                })();
                let _ = send.send(result);
                repaint.request_repaint();
            });
        if spawned.is_ok() {
            self.export = Some(ExportJob { gate, receive });
        } else {
            self.export_error = Some("Could not start the save dialog worker.".into());
        }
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
        let Some(route) = route(id) else {
            return;
        };
        if let Err(error) = self.prepare(id) {
            ui.label(error);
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
        let export_blocked = exports_busy || self.export.is_some();
        // Touch-target sizing follows the viewport, independently of the content split.
        let narrow = ui.ctx().content_rect().width() < 720.0;
        if export_blocked {
            let mut blocked = false;
            ui.ctx().input_mut(|input| {
                input.events.retain(|event| {
                    if matches!(event, egui::Event::Copy | egui::Event::Cut) {
                        blocked = true;
                        false
                    } else {
                        true
                    }
                })
            });
            if blocked {
                self.export_error = Some(
                    "Wait for the current clipboard or save operation before copying or cutting."
                        .into(),
                );
            }
        }
        let Some(state) = &mut self.state else {
            return;
        };
        let intents = egui::ScrollArea::vertical()
            .id_salt((id, "request-workspace"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .fill(colors.surface)
                    .inner_margin(egui::Margin::same(14))
                    .corner_radius(10)
                    .show(ui, |ui| {
                        if let Some(note) = &self.notice {
                            ui.add(
                                egui::Label::new(egui::RichText::new(note).color(colors.muted))
                                    .wrap(),
                            );
                        }
                        if let Some(error) = &self.export_error {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(error).color(palette.destructive),
                                )
                                .wrap(),
                            );
                        }
                        workspace::show(
                            ui,
                            state,
                            &theme,
                            &workspace::Frame {
                                route,
                                narrow,
                                exports_busy: export_blocked,
                                allow_url_shortcut: shortcuts && !export_blocked,
                            },
                        )
                    })
                    .inner
            })
            .inner;
        for intent in intents {
            if self.shutting_down {
                break;
            }
            match intent {
                Intent::Import { ticket, command } => {
                    self.queue_offline(OfflineTask::Import { ticket, command }, ui.ctx())
                }
                Intent::Generate {
                    ticket,
                    request,
                    target,
                } => self.queue_offline(
                    OfflineTask::Generate {
                        ticket,
                        request,
                        target,
                    },
                    ui.ctx(),
                ),
                Intent::Send {
                    ticket,
                    request,
                    receive_limit,
                } => self.send_explicit(ticket, request, receive_limit),
                Intent::Cancel(ticket) => {
                    if self.network_ticket == Some(ticket) {
                        self.network.cancel();
                    }
                }
                Intent::Copy(text) => {
                    if !export_blocked {
                        self.start_copy(CopyPayload::Text(text), ui.ctx());
                    }
                }
                Intent::CopyBytes { bytes, base64 } => {
                    if !export_blocked {
                        self.start_copy(CopyPayload::Bytes { bytes, base64 }, ui.ctx());
                    }
                }
                Intent::Save { filename, bytes } => {
                    if !export_blocked {
                        self.start_save(filename, bytes, frame, ui.ctx());
                    }
                }
            }
        }
        // Native selection Copy/Cut must not fall through to an ordinary history-enabled copy.
        let mut selection_copy = None;
        ui.ctx().output_mut(|out| {
            out.commands.retain(|command| {
                if let egui::OutputCommand::CopyText(text) = command {
                    selection_copy = Some(text.clone());
                    false
                } else {
                    true
                }
            })
        });
        if let Some(text) = selection_copy {
            if !self.shutting_down && !exports_busy && self.export.is_none() {
                self.start_copy(CopyPayload::Text(text), ui.ctx());
            } else {
                self.export_error =
                    Some("Wait for the current clipboard or save operation before copying.".into());
            }
        }
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn safe_error_class(class: &str) -> &'static str {
    match class {
        "cancelled" => "cancelled",
        "timeout" => "timeout",
        "receive-limit" => "receive-limit",
        "worker-protocol" => "worker-protocol",
        "worker-io" => "worker-io",
        "worker" => "worker",
        "busy" => "busy",
        _ => "request-error",
    }
}
fn run_offline(task: OfflineTask) -> OfflineReply {
    match task {
        OfflineTask::Import { command, .. } => {
            OfflineReply::Import(request_core::parse_curl(&command).map_err(|e| e.message))
        }
        OfflineTask::Generate {
            request, target, ..
        } => {
            let kind = match target.as_str() {
                "curl" => request_core::Target::Curl,
                "fetch" => request_core::Target::Fetch,
                "axios" => request_core::Target::Axios,
                "httpie" => request_core::Target::Httpie,
                "python" => request_core::Target::Python,
                "node" => request_core::Target::Node,
                "go" => request_core::Target::Go,
                "php" => request_core::Target::Php,
                _ => return OfflineReply::Code(Err("Unknown source target.".into())),
            };
            let extension = match kind {
                request_core::Target::Curl | request_core::Target::Httpie => "sh",
                request_core::Target::Python => "py",
                request_core::Target::Go => "go",
                request_core::Target::Php => "php",
                _ => "js",
            };
            OfflineReply::Code(
                request_core::generate(&request, kind)
                    .map(|value| Code {
                        text: value.text,
                        extension: extension.into(),
                        target,
                        notes: value.notes,
                    })
                    .map_err(|e| e.message),
            )
        }
    }
}
fn response_from_transport(response: transport::Response) -> Result<Response, String> {
    let metadata = response.metadata;
    if metadata.headers.len() > 128 {
        return Err("Response header count exceeded its bound.".into());
    }
    let mut total = 0usize;
    let mut headers = Vec::with_capacity(metadata.headers.len());
    for header in metadata.headers {
        if header.value_base64.len() > 87384 {
            return Err("Response header value exceeded its bound.".into());
        }
        let value = STANDARD
            .decode(header.value_base64)
            .map_err(|_| "Response header bytes were invalid.")?;
        total = total
            .checked_add(header.name.len())
            .and_then(|n| n.checked_add(value.len()))
            .ok_or("Response header size overflowed.")?;
        if total > 65536 {
            return Err("Response headers exceeded their byte bound.".into());
        }
        headers.push(ResponseHeader {
            name: header.name,
            value: Arc::from(value),
        });
    }
    let mime = headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("content-type"))
        .and_then(|h| std::str::from_utf8(&h.value).ok())
        .unwrap_or("Unknown content type")
        .to_owned();
    let preview = model::BodyPreview::prepare(&response.body);
    Ok(Response {
        preview,
        status: metadata.status,
        status_text: metadata.status_text,
        elapsed_ms: metadata.elapsed_ms,
        mime,
        headers,
        body: Arc::from(response.body),
        encoded_bytes: metadata.encoded_bytes,
        received_bytes_total: metadata.received_bytes_total,
        decoded_bytes: metadata.decoded_bytes,
        redirects_followed: metadata.redirects_followed,
        content_encoding: metadata.content_encoding,
        notes: metadata.notes,
    })
}
fn save_new_file(
    path: std::path::PathBuf,
    bytes: &[u8],
    gate: &file_io::PublicationGate,
) -> Result<ExportReply, String> {
    let result = (|| {
        let authorization = file_io::OutputAuthorization::from_native_save(path, &[])?;
        let mut staged = file_io::StageFile::create(authorization, gate)?;
        for chunk in bytes.chunks(64 * 1024) {
            gate.check()?;
            staged.writer().write_all(chunk)?;
        }
        staged.publish(gate, || Ok(()))
    })();
    match result {
        Ok(published)=>Ok(ExportReply::Saved{durability_warning:published.durability_warning}),
        Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists=>Err("That destination already exists. Choose a new filename; the existing file was not replaced.".into()),
        Err(_) if gate.is_cancelled()=>Err("Save cancelled before publication.".into()),
        Err(_)=>Err("Could not publish the complete file. Choose a writable new destination.".into()),
    }
}
