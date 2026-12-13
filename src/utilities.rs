//! Shared native utilities. Inputs stay in memory until explicitly exported.
use crate::{Workspace, ui_kit};
use egui::{RichText, vec2};
use polymath_local_tools::{self as core, FieldKind, Output, Parameters, Tool};

/// Native app/API catalogue; shared engines keep their complete registry for reuse.
pub(crate) fn available_tools() -> impl Iterator<Item = &'static Tool> {
    core::tools().filter(|tool| {
        core::tool_scope::is_enabled(tool.id) && consolidated_tool(tool.id).is_none()
    })
}

fn available_tool(id: &str) -> Option<&'static Tool> {
    core::find(id).filter(|tool| {
        core::tool_scope::is_enabled(tool.id) && consolidated_tool(tool.id).is_none()
    })
}

const RETIRED_TOOL_MESSAGE: &str = "This tool was removed by your saved tool choices.";

/// Remove redundant app entries only. Keep shared engines and the original
/// manual-choice snapshot unchanged; canonical tools retain these operations.
fn consolidated_tool(id: &str) -> Option<&'static str> {
    match id {
        "camel-case" => Some("Case Converter"),
        "csv-formatter" | "csv-to-tsv" | "tsv-to-csv" => Some("CSV Delimiter Converter"),
        _ => None,
    }
}

fn canonical_utility_id(id: &str) -> &str {
    match id {
        "camel-case" => "case-converter",
        "csv-formatter" | "csv-to-tsv" | "tsv-to-csv" => "csv-delimiter-converter",
        _ => id,
    }
}

#[cfg(test)]
#[path = "utilities_consolidation_tests.rs"]
mod consolidation_tests;

use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Read,
    path::Path,
    sync::{Arc, mpsc},
};

const MAX_SESSIONS: usize = 8;
const PREVIEW_BYTES: usize = 16 * 1024;

#[path = "utilities_clipboard.rs"]
mod clipboard;

#[path = "utilities_dashboard.rs"]
mod dashboard;

#[path = "utilities_form_style.rs"]
mod form_style;

#[path = "utilities_reuse.rs"]
mod reuse;

#[path = "utilities_reference.rs"]
mod reference;

#[path = "utilities_mime_file.rs"]
mod mime_file;

#[path = "utilities_code_export.rs"]
mod code_export;

#[path = "utilities_codes.rs"]
mod codes;

#[path = "utilities_scanner.rs"]
mod scanner;

#[path = "utilities_developer.rs"]
mod developer;

#[path = "utilities_ids_time.rs"]
mod ids_time;

#[path = "utilities_markup_formatters.rs"]
mod markup_formatters;
#[path = "utilities_structured_formatters.rs"]
mod structured_formatters;
#[path = "utilities_time.rs"]
mod time_tools;

#[cfg(target_os = "macos")]
#[path = "utilities_files.rs"]
mod file_tools;

#[cfg(target_os = "macos")]
#[path = "utilities_requests.rs"]
mod request_tools;

#[cfg(target_os = "macos")]
#[path = "utilities_assets.rs"]
mod asset_tools;

#[cfg(target_os = "macos")]
#[path = "utilities_svg.rs"]
mod svg_tools;

#[cfg(target_os = "macos")]
#[path = "utilities_icons.rs"]
mod icon_tools;

#[derive(Clone)]
struct RunRequest {
    input: String,
    parameters: Parameters,
}

#[derive(Default)]
struct WorkbenchActions {
    run: Option<RunRequest>,
    copy: Option<String>,
    save: Option<Output>,
    import: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    favorites: Vec<String>,
    recent: Vec<String>,
}

#[derive(Default)]
struct Session {
    input: String,
    parameters: Parameters,
    output: Option<Output>,
    error: Option<String>,
    note: Option<String>,
    revision: u64,
    unsaved: bool,
    confirm_clear: bool,
    confirm_import: bool,
    reference: reference::State,
    codes: codes::State,
    scanner: scanner::State,
    developer: developer::State,
    ids_time: ids_time::State,
    markup_formatters: markup_formatters::State,
    time: time_tools::State,
    pending_mime_file: Option<std::path::PathBuf>,
}

impl Session {
    fn has_input_work(&self, tool: &Tool) -> bool {
        self.markup_formatters.has_draft_work()
            || self.time.has_draft_work()
            || self.input != initial_input(tool)
            || tool.fields.iter().any(|field| {
                self.parameters.get(field.key).is_some_and(|value| {
                    value
                        != if matches!(tool.id, "cron-helper" | "timestamp-converter")
                            && field.key == "timezone"
                        {
                            ""
                        } else {
                            field.default
                        }
                })
            })
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.time.invalidate();
        self.output = None;
        self.error = None;
        self.note = None;
        self.unsaved = true;
        self.reference = reference::State::default();
        self.codes = codes::State::default();
        self.pending_mime_file = None;
    }
}

enum Event {
    Output(Output),
    MarkupOutput {
        output: Output,
        notes: Vec<String>,
        source_bytes: usize,
    },
    Imported(String),
    Saved,
    Copied(bool),
}

struct Job {
    tool: &'static str,
    revision: u64,
    receiver: mpsc::Receiver<Result<Option<Event>, String>>,
}

#[cfg(target_os = "macos")]
struct SvgApiJob {
    tool: &'static str,
    revision: u64,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    receiver: mpsc::Receiver<Result<Output, String>>,
    thread: std::thread::JoinHandle<()>,
}

#[cfg(target_os = "macos")]
struct IconApiJob {
    tool: &'static str,
    revision: u64,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    receiver: mpsc::Receiver<Result<Output, String>>,
    thread: std::thread::JoinHandle<()>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum DesignView {
    #[default]
    Preview,
    Code,
}

struct DesignCache {
    tool: &'static str,
    revision: u64,
    input: String,
    parameters: Parameters,
    output: Output,
    dark: bool,
    width: f32,
    key: String,
    content: DesignContent,
    contrast_feedback: Option<[String; 2]>,
}

enum DesignContent {
    Palette(crate::utilities_design_preview::Palette),
    Html(crate::html_presentation_ui::HtmlPreviewState),
    Error(String),
}

impl DesignCache {
    fn matches_session(&self, tool: &str, session: &Session) -> bool {
        self.tool == tool
            && self.revision == session.revision
            && self.input == session.input
            && self.parameters == session.parameters
            && session.output.as_ref() == Some(&self.output)
    }
}

#[derive(Default)]
pub(crate) struct Utilities {
    #[cfg(not(target_os = "android"))]
    business_documents: crate::business_documents::BusinessDocuments,
    #[cfg(not(target_os = "android"))]
    business_documents_visible: bool,
    pub preferences: Preferences,
    preferences_changed: bool,
    query: String,
    category: String,
    favorites_only: bool,
    recent_only: bool,
    requested_workspace: Option<Workspace>,
    selected: Option<&'static str>,
    sessions: BTreeMap<&'static str, Session>,
    job: Option<Job>,
    notice: Option<String>,
    focus_search: bool,
    design_view: DesignView,
    design_cache: Option<DesignCache>,
    design_preview_visible: bool,
    design_canvas: Option<egui::Rect>,
    time_service: time_tools::TimeService,
    time_workspace_active: bool,
    time_shortcuts_allowed: bool,
    icon_interaction_allowed: bool,
    #[cfg(target_os = "macos")]
    file_service: file_tools::Service,
    #[cfg(target_os = "macos")]
    request_service: request_tools::Service,
    #[cfg(target_os = "macos")]
    asset_service: asset_tools::Service,
    #[cfg(target_os = "macos")]
    svg_service: svg_tools::Service,
    #[cfg(target_os = "macos")]
    svg_api_job: Option<SvgApiJob>,
    #[cfg(target_os = "macos")]
    svg_shutting_down: bool,
    #[cfg(target_os = "macos")]
    icon_service: icon_tools::Service,
    #[cfg(target_os = "macos")]
    icon_api_job: Option<IconApiJob>,
    #[cfg(target_os = "macos")]
    icon_shutting_down: bool,
    #[cfg(all(test, target_os = "macos"))]
    icon_test_executables: Option<polymath_icon_host::Executables>,
    #[cfg(all(test, target_os = "macos"))]
    svg_test_executable: Option<std::path::PathBuf>,
}

impl Utilities {
    fn request_workspace_has_work(&self, id: &str) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.request_service.has_work(id)
                || self.asset_service.has_work(id)
                || self.icon_service.has_work(id)
                || self.icon_api_job.as_ref().is_some_and(|job| job.tool == id)
                || self.svg_service.has_work(id)
                || self.svg_api_job.as_ref().is_some_and(|job| job.tool == id)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = id;
            false
        }
    }

    pub(crate) fn shutdown_background_workers(&mut self) {
        #[cfg(target_os = "macos")]
        {
            self.request_service.shutdown();
            self.asset_service.shutdown();
            self.icon_shutting_down = true;
            self.icon_service.shutdown();
            if let Some(job) = &self.icon_api_job {
                job.cancel.store(true, std::sync::atomic::Ordering::Release);
            }
            self.svg_shutting_down = true;
            self.svg_service.shutdown();
            if let Some(job) = &self.svg_api_job {
                job.cancel.store(true, std::sync::atomic::Ordering::Release);
            }
        }
    }

    pub(crate) fn background_workers_busy(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.request_service.busy()
                || self.asset_service.busy()
                || self.svg_service.busy()
                || self.svg_api_job.is_some()
                || self.icon_service.busy()
                || self.icon_api_job.is_some()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    fn request_target_active(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.selected.is_some_and(|id| {
                request_tools::supports(id)
                    || asset_tools::supports(id)
                    || svg_tools::supports(id)
                    || icon_tools::supports(id)
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    #[cfg(target_os = "macos")]
    fn request_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        if let Some(session) = self.sessions.get_mut(tool.id) {
            if session.confirm_clear {
                ui.label("Clear the shared HTTP and cURL draft and results? Saved files are kept.");
                let mut clear = false;
                ui.horizontal_wrapped(|ui| {
                    if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                        session.confirm_clear = false;
                    }
                    clear = ui
                        .add_enabled_ui(!self.request_service.busy() && self.job.is_none(), |ui| {
                            form_style::secondary_button(ui, "Clear tool", dark, mobile)
                        })
                        .inner
                        .clicked();
                });
                if clear {
                    match self.request_service.reset(tool.id) {
                        Ok(()) => Self::clear_session(session, tool),
                        Err(error) => session.error = Some(error),
                    }
                } else {
                    return;
                }
            }
            if let Some(error) = &session.error {
                ui.colored_label(
                    ui_kit::theme(dark, Workspace::Utilities)
                        .palette
                        .destructive,
                    error,
                );
            }
        }
        let shortcuts = self.time_shortcuts_allowed
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
        self.request_service
            .show(ui, frame, tool.id, dark, self.job.is_some(), shortcuts);
    }

    #[cfg(target_os = "macos")]
    fn asset_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        if let Some(session) = self.sessions.get_mut(tool.id) {
            if session.confirm_clear {
                ui.label("Clear this generator's settings and preview? Saved files and other tools are kept.");
                let mut clear = false;
                ui.horizontal_wrapped(|ui| {
                    if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                        session.confirm_clear = false;
                    }
                    clear = ui
                        .add_enabled_ui(!self.asset_service.busy() && self.job.is_none(), |ui| {
                            form_style::secondary_button(ui, "Clear tool", dark, mobile)
                        })
                        .inner
                        .clicked();
                });
                if clear {
                    match self.asset_service.reset(tool.id) {
                        Ok(()) => Self::clear_session(session, tool),
                        Err(e) => session.error = Some(e),
                    }
                } else {
                    return;
                }
            }
            if let Some(error) = &session.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        }
        let shortcuts = self.time_shortcuts_allowed
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|m| m.top_modal_layer().is_some());
        self.asset_service.show(
            ui,
            frame,
            tool.id,
            dark,
            self.job.is_some() || self.request_service.busy() || self.file_service.busy(),
            shortcuts,
        );
    }

    #[cfg(target_os = "macos")]
    fn start_svg_request(&mut self, ctx: &egui::Context, id: &'static str, request: RunRequest) {
        if self.is_busy() || self.svg_shutting_down {
            if let Some(session) = self.sessions.get_mut(id) {
                session.error =
                    Some("Finish or cancel the current operation before running SVG.".into());
            }
            return;
        }
        let Some(session) = self.sessions.get_mut(id) else {
            return;
        };
        let revision = session.revision;
        session.error = None;
        session.output = None;
        session.note = None;
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = Arc::clone(&cancel);
        let cancellation: polymath_svg_host::Cancellation =
            Arc::new(move || observed.load(std::sync::atomic::Ordering::Acquire));
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        #[cfg(test)]
        let test_executable = self.svg_test_executable.clone();
        match std::thread::Builder::new()
            .name("Polymath SVG compute".into())
            .spawn(move || {
                #[cfg(test)]
                let result = if let Some(executable) = test_executable {
                    svg_tools::compute_api_with_executable(
                        id,
                        &request.input,
                        &request.parameters,
                        cancellation,
                        &executable,
                    )
                } else {
                    svg_tools::compute_api(id, &request.input, &request.parameters, cancellation)
                };
                #[cfg(not(test))]
                let result =
                    svg_tools::compute_api(id, &request.input, &request.parameters, cancellation);
                let _ = sender.send(result);
                wake.request_repaint();
            }) {
            Ok(thread) => {
                self.svg_api_job = Some(SvgApiJob {
                    tool: id,
                    revision,
                    cancel,
                    receiver,
                    thread,
                })
            }
            Err(_) => session.error = Some("Could not start SVG processing.".into()),
        }
    }

    #[cfg(target_os = "macos")]
    fn tick_svg_api(&mut self) {
        if !self
            .svg_api_job
            .as_ref()
            .is_some_and(|job| job.thread.is_finished())
        {
            return;
        }
        let Some(job) = self.svg_api_job.take() else {
            return;
        };
        let result = if job.thread.join().is_err() {
            Err("SVG processing stopped before producing a result.".into())
        } else {
            job.receiver
                .try_recv()
                .unwrap_or_else(|_| Err("SVG processing returned no result.".into()))
        };
        if let Some(session) = self.sessions.get_mut(job.tool)
            && session.revision == job.revision
        {
            if job.cancel.load(std::sync::atomic::Ordering::Acquire) {
                session.error = Some("SVG processing cancelled.".into());
            } else {
                match result {
                    Ok(output) => {
                        session.output = Some(output);
                        session.unsaved = true;
                    }
                    Err(error) => session.error = Some(error),
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn svg_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        let busy = self.is_busy();
        if let Some(session) = self.sessions.get_mut(tool.id) {
            if session.confirm_clear {
                ui.label("Clear the shared SVG source, options and preview? Saved files are kept.");
                let mut clear = false;
                ui.horizontal_wrapped(|ui| {
                    if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                        session.confirm_clear = false;
                    }
                    clear = ui
                        .add_enabled_ui(!busy, |ui| {
                            form_style::secondary_button(ui, "Clear tool", dark, mobile)
                        })
                        .inner
                        .clicked();
                });
                if clear {
                    match self.svg_service.reset(tool.id) {
                        Ok(()) => Self::clear_session(session, tool),
                        Err(error) => session.error = Some(error),
                    }
                } else {
                    return;
                }
            }
            if let Some(error) = &session.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        }
        let shortcuts = self.time_shortcuts_allowed
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
        self.svg_service.show(
            ui,
            frame,
            tool.id,
            dark,
            self.job.is_some()
                || self.svg_api_job.is_some()
                || self.file_service.busy()
                || self.request_service.busy()
                || self.asset_service.busy()
                || self.icon_service.busy()
                || self.icon_api_job.is_some(),
            shortcuts,
        );
    }

    #[cfg(target_os = "macos")]
    fn start_icon_request(&mut self, ctx: &egui::Context, id: &'static str, request: RunRequest) {
        if self.is_busy() || self.icon_shutting_down {
            if let Some(session) = self.sessions.get_mut(id) {
                session.error = Some(
                    "Finish or cancel the current operation before running icon tools.".into(),
                );
            }
            return;
        }
        let Some(session) = self.sessions.get_mut(id) else {
            return;
        };
        let revision = session.revision;
        session.error = None;
        session.output = None;
        session.note = None;
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = Arc::clone(&cancel);
        let cancellation: polymath_icon_host::Cancellation =
            Arc::new(move || observed.load(std::sync::atomic::Ordering::Acquire));
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        #[cfg(test)]
        let test_executables = self.icon_test_executables.clone();
        match std::thread::Builder::new()
            .name("Polymath icon compute".into())
            .spawn(move || {
                #[cfg(test)]
                let result = if let Some(executables) = test_executables {
                    icon_tools::compute_api_with_executables(
                        id,
                        &request.input,
                        &request.parameters,
                        cancellation,
                        &executables,
                    )
                } else {
                    icon_tools::compute_api(id, &request.input, &request.parameters, cancellation)
                };
                #[cfg(not(test))]
                let result =
                    icon_tools::compute_api(id, &request.input, &request.parameters, cancellation);
                let _ = sender.send(result);
                wake.request_repaint();
            }) {
            Ok(thread) => {
                self.icon_api_job = Some(IconApiJob {
                    tool: id,
                    revision,
                    cancel,
                    receiver,
                    thread,
                })
            }
            Err(_) => session.error = Some("Could not start icon processing.".into()),
        }
    }

    #[cfg(target_os = "macos")]
    fn tick_icon_api(&mut self) {
        if !self
            .icon_api_job
            .as_ref()
            .is_some_and(|job| job.thread.is_finished())
        {
            return;
        }
        let Some(job) = self.icon_api_job.take() else {
            return;
        };
        let result = if job.thread.join().is_err() {
            Err("Icon processing stopped before producing a result.".into())
        } else {
            job.receiver
                .try_recv()
                .unwrap_or_else(|_| Err("Icon processing returned no result.".into()))
        };
        if let Some(session) = self.sessions.get_mut(job.tool)
            && session.revision == job.revision
        {
            if job.cancel.load(std::sync::atomic::Ordering::Acquire) {
                session.error = Some("Icon processing cancelled.".into());
            } else {
                match result {
                    Ok(output) => {
                        session.output = Some(output);
                        session.unsaved = true;
                    }
                    Err(error) => session.error = Some(error),
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn icon_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        let busy = self.is_busy();
        if let Some(session) = self.sessions.get_mut(tool.id) {
            if session.confirm_clear {
                ui.label(
                    "Clear the shared icon source, options and preview? Saved files are kept.",
                );
                let mut clear = false;
                ui.horizontal_wrapped(|ui| {
                    if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                        session.confirm_clear = false;
                    }
                    clear = ui
                        .add_enabled_ui(!busy, |ui| {
                            form_style::secondary_button(ui, "Clear tool", dark, mobile)
                        })
                        .inner
                        .clicked();
                });
                if clear {
                    match self.icon_service.reset(tool.id) {
                        Ok(()) => Self::clear_session(session, tool),
                        Err(error) => session.error = Some(error),
                    }
                } else {
                    return;
                }
            }
            if let Some(error) = &session.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        }
        let interaction_allowed = self.icon_interaction_allowed
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
        self.icon_service.show(
            ui,
            frame,
            tool.id,
            dark,
            self.job.is_some()
                || self.icon_api_job.is_some()
                || self.file_service.busy()
                || self.request_service.busy()
                || self.asset_service.busy()
                || self.svg_service.busy()
                || self.svg_api_job.is_some(),
            interaction_allowed,
        );
    }

    fn file_workspace_has_work(&self, id: &str) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.file_service.has_work(id)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = id;
            false
        }
    }

    pub(crate) fn file_target_active(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.selected.is_some_and(|id| {
                file_tools::supports(id) || svg_tools::supports(id) || icon_tools::supports(id)
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    pub(crate) fn accept_utility_files(
        &mut self,
        ctx: &egui::Context,
        paths: Vec<std::path::PathBuf>,
    ) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            if self.job.is_some() {
                return Err("Wait for the current clipboard or file operation to finish.".into());
            }
            if self.selected.is_some_and(icon_tools::supports) {
                if self.icon_api_job.is_some() {
                    return Err("Wait for the icon operation to finish.".into());
                }
                return self.icon_service.accept_files(ctx, paths);
            }
            if self.selected.is_some_and(svg_tools::supports) {
                if self.svg_api_job.is_some() {
                    return Err("Wait for the SVG operation to finish.".into());
                }
                return self.svg_service.accept_files(ctx, paths);
            }
            let id = self
                .selected
                .filter(|id| file_tools::supports(id))
                .ok_or("Open a file utility first.")?;
            self.file_service.accept_drop(id, paths)?;
            ctx.request_repaint();
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (ctx, paths);
            Err("Native file workspaces are currently available on Mac.".into())
        }
    }

    #[cfg(target_os = "macos")]
    fn file_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        if let Some(session) = self.sessions.get_mut(tool.id) {
            if session.confirm_clear {
                let mut clear = false;
                ui.label("Clear this file workspace and its selections? Saved files are kept.");
                ui.horizontal_wrapped(|ui| {
                    if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                        session.confirm_clear = false;
                    }
                    clear = ui
                        .add_enabled_ui(!self.file_service.busy() && self.job.is_none(), |ui| {
                            form_style::secondary_button(ui, "Clear tool", dark, mobile)
                        })
                        .inner
                        .clicked();
                });
                if clear {
                    self.file_service.release(tool.id);
                    Self::clear_session(session, tool);
                    if let Err(error) = self.file_service.prepare(tool.id) {
                        session.error = Some(error);
                    }
                } else {
                    return;
                }
            }
            if let Some(error) = &session.error {
                ui.colored_label(
                    ui_kit::theme(dark, Workspace::Utilities)
                        .palette
                        .destructive,
                    error,
                );
            }
        }
        let shortcuts = self.time_shortcuts_allowed
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
        self.file_service
            .show(ui, frame, tool.id, dark, self.job.is_some(), shortcuts);
    }

    pub fn restore_preferences(&mut self, mut preferences: Preferences) {
        for id in preferences
            .favorites
            .iter_mut()
            .chain(preferences.recent.iter_mut())
        {
            if let Some(existing) = available_tool(canonical_utility_id(id)) {
                *id = existing.id.into();
            }
        }
        preferences
            .favorites
            .retain(|id| available_tool(id).is_some());
        preferences.favorites.sort();
        preferences.favorites.dedup();
        let mut seen = std::collections::BTreeSet::new();
        preferences
            .recent
            .retain(|id| available_tool(id).is_some() && seen.insert(id.clone()));
        preferences.recent.truncate(12);
        self.preferences = preferences;
    }

    pub fn take_preferences_changed(&mut self) -> bool {
        std::mem::take(&mut self.preferences_changed)
    }

    pub fn has_unsaved_work(&self) -> bool {
        #[cfg(target_os = "macos")]
        if self.file_service.has_any_work()
            || self.request_service.has_any_work()
            || self.asset_service.has_any_work()
            || self.svg_service.has_any_work()
            || self.svg_api_job.is_some()
            || self.icon_service.has_any_work()
            || self.icon_api_job.is_some()
        {
            return true;
        }
        #[cfg(not(target_os = "android"))]
        if self.business_documents.has_unsaved_work() {
            return true;
        }
        self.time_service.has_retained_work()
            || self.job.is_some()
            || self.sessions.values().any(|session| {
                session.unsaved
                    || session.scanner.has_work()
                    || session.markup_formatters.has_draft_work()
                    || session.time.has_draft_work()
            })
    }

    pub fn is_busy(&self) -> bool {
        #[cfg(target_os = "macos")]
        if self.file_service.busy()
            || self.request_service.busy()
            || self.asset_service.busy()
            || self.svg_service.busy()
            || self.svg_api_job.is_some()
            || self.icon_service.busy()
            || self.icon_api_job.is_some()
        {
            return true;
        }
        #[cfg(not(target_os = "android"))]
        if self.business_documents.is_busy() {
            return true;
        }
        self.job.is_some() || self.sessions.values().any(|session| session.scanner.busy())
    }

    /// Host overlays are checked before the leaf workspace handles shortcuts.
    pub(crate) fn set_time_host_state(&mut self, active: bool, shortcuts_allowed: bool) {
        self.time_workspace_active = active;
        self.time_shortcuts_allowed = active && shortcuts_allowed;
        // Existing fixtures provide a compatible default. The native host supplies
        // the separate overlay-aware interaction state immediately afterwards.
        self.icon_interaction_allowed = active && shortcuts_allowed;
    }

    pub(crate) fn set_icon_host_state(&mut self, active: bool, interaction_allowed: bool) {
        self.icon_interaction_allowed = active && interaction_allowed;
    }

    pub(crate) fn has_retained_timer(&self) -> bool {
        self.time_service.has_retained_work()
    }

    pub(crate) fn review_retained_timer(&mut self) {
        if self.has_retained_timer()
            && let Err(error) = self.select("stopwatch")
        {
            self.notice = Some(error);
        }
    }

    /// Stop camera capture immediately when the host leaves Utilities.
    pub(crate) fn suspend(&mut self) {
        for session in self.sessions.values_mut() {
            session.scanner.stop_camera();
        }
    }

    pub fn back(&mut self) -> bool {
        self.suspend();
        self.design_preview_visible = false;
        self.design_canvas = None;
        #[cfg(not(target_os = "android"))]
        if std::mem::take(&mut self.business_documents_visible) {
            return true;
        }
        self.selected.take().is_some()
    }

    #[cfg(not(target_os = "android"))]
    pub fn take_business_document(&mut self) -> Option<wordcraft_doc::Document> {
        self.business_documents.take_writer_request()
    }

    #[cfg(not(target_os = "android"))]
    fn open_business_documents(&mut self) {
        self.back();
        self.selected = None;
        self.business_documents_visible = true;
    }

    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !core::tool_scope::is_enabled(id) {
            return Err(RETIRED_TOOL_MESSAGE.into());
        }
        if let Some(existing) = consolidated_tool(id) {
            return Err(format!(
                "This tool is available in {existing}. Use that existing tool instead."
            ));
        }
        let tool = available_tool(id).ok_or_else(|| "Unknown utility.".to_owned())?;
        if !self.sessions.contains_key(tool.id) {
            if self.sessions.len() >= MAX_SESSIONS {
                let removable = self.sessions.iter().find_map(|(&id, session)| {
                    (!session.unsaved
                        && !session.scanner.has_work()
                        && !session.markup_formatters.has_draft_work()
                        && !session.time.has_draft_work()
                        && !self.file_workspace_has_work(id)
                        && !self.request_workspace_has_work(id)
                        && (id != "stopwatch" || !self.time_service.has_retained_work())
                        && self.job.as_ref().is_none_or(|job| job.tool != id))
                    .then_some(id)
                });
                if let Some(id) = removable {
                    self.sessions.remove(id);
                    #[cfg(target_os = "macos")]
                    {
                        self.file_service.release(id);
                        self.request_service.release(id);
                        self.asset_service.release(id);
                        self.svg_service.release(id);
                        self.icon_service.release(id);
                    }
                } else {
                    return Err("Eight tools contain work. Save the results you need, then choose Reset tool → Clear tool on an earlier tool before opening another.".into());
                }
            }
            self.sessions.insert(tool.id, Self::new_session(tool));
        }
        #[cfg(target_os = "macos")]
        {
            self.file_service.prepare(tool.id)?;
            self.request_service.prepare(tool.id)?;
            self.asset_service.prepare(tool.id)?;
            self.svg_service.prepare(tool.id)?;
            self.svg_service.select_route(tool.id)?;
            self.icon_service.prepare(tool.id)?;
            self.icon_service.select_route(tool.id)?;
        }
        if self.selected != Some(tool.id) {
            self.suspend();
            self.design_cache = None;
            self.design_preview_visible = false;
            self.design_canvas = None;
        }
        self.selected = Some(tool.id);
        #[cfg(not(target_os = "android"))]
        {
            self.business_documents_visible = false;
        }
        self.preferences.recent.retain(|id| id != tool.id);
        self.preferences.recent.insert(0, tool.id.into());
        self.preferences.recent.truncate(12);
        self.preferences_changed = true;
        self.notice = None;
        Ok(())
    }

    /// Explicitly discard one existing tool's scratch input, options and result.
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current utility operation to finish".into());
        }
        let tool = available_tool(id).ok_or("Unknown utility.")?;
        let session = self
            .sessions
            .get_mut(tool.id)
            .ok_or("This tool has no open session.")?;
        if id == "stopwatch" {
            self.time_service.restore_defaults_confirmed(true)?;
        }
        Self::clear_session(session, tool);
        #[cfg(target_os = "macos")]
        {
            self.file_service.release(tool.id);
            self.file_service.prepare(tool.id)?;
            self.request_service.reset(tool.id)?;
            self.asset_service.reset(tool.id)?;
            self.svg_service.reset(tool.id)?;
            self.icon_service.reset(tool.id)?;
        }
        if self
            .design_cache
            .as_ref()
            .is_some_and(|cache| cache.tool == id)
        {
            self.design_cache = None;
            self.design_preview_visible = false;
            self.design_canvas = None;
        }
        Ok(())
    }

    fn clear_session(session: &mut Session, tool: &Tool) {
        // Never reuse an in-flight job's revision when replacing a draft. Dropping
        // the old session also cancels scanner work and releases its camera.
        let next_revision = session.revision.wrapping_add(1);
        *session = Self::new_session(tool);
        session.revision = next_revision;
    }

    fn new_session(tool: &Tool) -> Session {
        let mut session = Session {
            input: initial_input(tool).into(),
            parameters: tool
                .fields
                .iter()
                .map(|field| (field.key.into(), field.default.into()))
                .collect(),
            ..Default::default()
        };
        if matches!(tool.id, "cron-helper" | "timestamp-converter") {
            session.parameters.insert("timezone".into(), String::new());
        }
        session
    }

    pub fn set_input(&mut self, input: String, parameters: Parameters) -> Result<(), String> {
        let tool = self
            .selected
            .and_then(available_tool)
            .ok_or("Choose a utility first.")?;
        if business_metric(tool.id) && (input.len() > 64 || !input.trim().is_empty()) {
            return Err(
                "Use the labelled options for this business calculator; no text input is needed."
                    .into(),
            );
        }
        if everyday_helper(tool.id) && (input.len() > 1024 || !input.trim().is_empty()) {
            return Err(
                "Use the labelled fields for this calculator; no text input is needed.".into(),
            );
        }
        if parameters
            .keys()
            .any(|key| !tool.fields.iter().any(|field| field.key == key))
        {
            return Err("This utility does not recognize one of the supplied options.".into());
        }
        for field in tool.fields {
            let limit = option_editor_limit(tool.id, field.kind);
            if parameters
                .get(field.key)
                .is_some_and(|value| value.len() > limit)
            {
                return Err(format!("{} must fit within {limit} bytes.", field.label));
            }
        }
        let session = self
            .selected
            .and_then(|id| self.sessions.get_mut(id))
            .ok_or_else(|| "Choose a utility first.".to_owned())?;
        let mut merged = session.parameters.clone();
        for (key, value) in parameters {
            merged.insert(key, value);
        }
        if !input_within_limits(tool.id, input.len(), &merged) {
            return Err(input_limit_message(tool.id).into());
        }
        if tool.id == "qr-scanner" {
            session.scanner.stop_camera();
            session.scanner.cancel();
        }
        if markup_formatters::supports(tool.id) {
            session
                .markup_formatters
                .remember_current(&session.input, &session.parameters);
        }
        #[cfg(target_os = "macos")]
        if let Some(job) = &self.svg_api_job
            && job.tool == tool.id
        {
            job.cancel.store(true, std::sync::atomic::Ordering::Release);
        }
        #[cfg(target_os = "macos")]
        if let Some(job) = &self.icon_api_job
            && job.tool == tool.id
        {
            job.cancel.store(true, std::sync::atomic::Ordering::Release);
        }
        session.input = input;
        session.parameters = merged;
        session.changed();
        session.ids_time.invalidate();
        if time_tools::supports(tool.id) {
            session
                .time
                .accept_external_input(tool.id, &session.input, &session.parameters);
        }
        if markup_formatters::supports(tool.id) {
            session
                .markup_formatters
                .accept_external_input(&session.input, &session.parameters);
        }
        self.design_cache = None;
        self.design_preview_visible = false;
        self.design_canvas = None;
        Ok(())
    }

    pub fn current_input(&self) -> &str {
        self.selected
            .and_then(|id| self.sessions.get(id))
            .map_or("", |session| session.input.as_str())
    }

    pub fn inspect(&self) -> serde_json::Value {
        #[cfg(target_os = "macos")]
        let files = self.selected.and_then(|id| self.file_service.inspect(id));
        #[cfg(not(target_os = "macos"))]
        let files: Option<serde_json::Value> = None;
        #[cfg(target_os = "macos")]
        let requests = self
            .selected
            .and_then(|id| self.request_service.inspect(id));
        #[cfg(not(target_os = "macos"))]
        let requests: Option<serde_json::Value> = None;
        #[cfg(target_os = "macos")]
        let assets = self.selected.and_then(|id| self.asset_service.inspect(id));
        #[cfg(not(target_os = "macos"))]
        let assets: Option<serde_json::Value> = None;
        #[cfg(target_os = "macos")]
        let svg = self.selected.and_then(|id| self.svg_service.inspect(id));
        #[cfg(not(target_os = "macos"))]
        let svg: Option<serde_json::Value> = None;
        #[cfg(target_os = "macos")]
        let icons = self.selected.and_then(|id| self.icon_service.inspect(id));
        #[cfg(not(target_os = "macos"))]
        let icons: Option<serde_json::Value> = None;
        let session = self.selected.and_then(|id| self.sessions.get(id));
        let design = self.selected.filter(|id| design_generator(id)).map(|id| {
            let cache = self.design_cache.as_ref().filter(|cache| session.is_some_and(|session| cache.matches_session(id, session)));
            let content = match cache.map(|cache| &cache.content) {
                Some(DesignContent::Palette(_)) => "palette",
                Some(DesignContent::Html(_)) => "html",
                Some(DesignContent::Error(_)) => "error",
                None => "empty",
            };
            serde_json::json!({
                "view": if self.design_view == DesignView::Preview { "preview" } else { "code" },
                "content": content,
                "stale": session.is_some_and(|session| session.unsaved && session.output.is_none()),
                "visible": self.design_preview_visible && cache.is_some(),
                "key": cache.map(|cache| &cache.key),
                "canvas": self.design_canvas.map(|rect| serde_json::json!({"x":rect.min.x,"y":rect.min.y,"width":rect.width(),"height":rect.height()})),
            })
        });
        serde_json::json!({
            "selected": self.selected,
            "browse": {"category": self.category, "query": self.query, "favorites_only": self.favorites_only, "recent_only": self.recent_only},
            "running": self.is_busy() || session.is_some_and(|s| s.time.is_pending()),
            "tool_count": available_tools().count(),
            "output": session.and_then(|s| s.output.as_ref()).map(|o| &o.text),
            "extension": session.and_then(|s| s.output.as_ref()).map(|o| o.extension),
            "error": session.and_then(|s| s.error.as_ref()),
            "unsaved": self.has_unsaved_work(),
            "design_preview": design
            ,"scanner": session.filter(|_| self.selected == Some("qr-scanner")).map(|session| session.scanner.inspect()),
            "time": session.filter(|_| self.selected.is_some_and(time_tools::supports)).map(|session| session.time.inspect()),
            "timing": self.time_service.inspect(),
            "files": files,
            "requests": requests,
            "assets": assets,
            "svg": svg,
            "icons": icons
        })
    }

    fn current_design_cache(&self) -> bool {
        self.design_preview_visible
            && self.design_view == DesignView::Preview
            && self.design_cache.as_ref().is_some_and(|cache| {
                self.selected == Some(cache.tool)
                    && self
                        .sessions
                        .get(cache.tool)
                        .is_some_and(|session| cache.matches_session(cache.tool, session))
            })
    }

    pub(crate) fn preview_key(&self) -> Option<&str> {
        self.current_design_cache()
            .then(|| self.design_cache.as_ref())
            .flatten()
            .filter(|cache| matches!(&cache.content, DesignContent::Html(_)))
            .map(|cache| cache.key.as_str())
    }

    pub(crate) fn preview_state_mut(
        &mut self,
    ) -> Option<&mut crate::html_presentation_ui::HtmlPreviewState> {
        if !self.current_design_cache() {
            return None;
        }
        match &mut self.design_cache.as_mut()?.content {
            DesignContent::Html(state) => Some(state),
            _ => None,
        }
    }

    fn prepare_design_cache(&mut self, tool: &'static Tool, width: f32, dark: bool) {
        let Some(session) = self.sessions.get(tool.id) else {
            return;
        };
        let Some(output) = session.output.as_ref() else {
            self.design_cache = None;
            return;
        };
        let width = width.clamp(160.0, 2048.0).round();
        if self.design_cache.as_ref().is_some_and(|cache| {
            cache.matches_session(tool.id, session) && cache.dark == dark && cache.width == width
        }) {
            return;
        }
        let content = match crate::utilities_design_preview::prepare(
            tool.id,
            &session.input,
            &session.parameters,
            output,
            width,
            dark,
        ) {
            Ok(crate::utilities_design_preview::Preview::Palette(palette)) => {
                DesignContent::Palette(palette)
            }
            Ok(crate::utilities_design_preview::Preview::Html(html)) => {
                match crate::html_presentation::HtmlPresentation::from_generated(html) {
                    Ok(document) => {
                        DesignContent::Html(crate::html_presentation_ui::HtmlPreviewState {
                            preview: true,
                            document: Some(Arc::new(document)),
                            ..Default::default()
                        })
                    }
                    Err(error) => DesignContent::Error(error),
                }
            }
            Err(error) => DesignContent::Error(error),
        };
        self.design_cache = Some(DesignCache {
            tool: tool.id,
            revision: session.revision,
            input: session.input.clone(),
            parameters: session.parameters.clone(),
            output: output.clone(),
            dark,
            width,
            key: format!("utilities:{}:{}", tool.id, session.revision),
            content,
            contrast_feedback: if tool.id == "css-button-generator" {
                button_contrast_feedback(&session.input, &session.parameters).ok()
            } else {
                None
            },
        });
    }

    /// The native preview owns a fixed rectangle; only options and code use egui scrolling.
    fn design_result_ui(
        &mut self,
        ui: &mut egui::Ui,
        tool: &'static Tool,
        dark: bool,
        busy: bool,
        mobile: bool,
    ) -> (bool, bool) {
        let accent = Workspace::Utilities.accent(dark);
        ui.visuals_mut().selection.bg_fill = accent.gamma_multiply(if dark { 0.20 } else { 0.10 });
        ui.visuals_mut().selection.stroke = egui::Stroke::new(1.0, accent);
        self.design_preview_visible = false;
        self.design_canvas = None;
        let output = self
            .sessions
            .get(tool.id)
            .and_then(|session| session.output.clone());
        let Some(output) = output else {
            self.design_cache = None;
            let changed = self
                .sessions
                .get(tool.id)
                .is_some_and(|session| session.unsaved);
            ui.label(if changed {
                "Inputs changed. Run tool again to update the preview and code."
            } else {
                "Run tool to preview the design and copy its code."
            });
            return (false, false);
        };
        let mut export = false;
        let mut open_contrast = false;
        let result_label = ui
            .horizontal_wrapped(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                let label = form_style::section_heading(ui, "Result", dark).id;
                ui.selectable_value(&mut self.design_view, DesignView::Preview, "Preview");
                ui.selectable_value(
                    &mut self.design_view,
                    DesignView::Code,
                    if tool.id == "palette-generator" {
                        "JSON"
                    } else {
                        "Code"
                    },
                );
                label
            })
            .inner;
        ui.horizontal_wrapped(|ui| {
            // Wrap complete actions to the next line, never individual label words.
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            let enabled = !busy;
            if ui
                .add_enabled_ui(enabled, |ui| {
                    form_style::secondary_button(ui, "Copy result", dark, mobile)
                })
                .inner
                .clicked()
            {
                ui.ctx().copy_text(output.text.clone());
                if let Some(session) = self.sessions.get_mut(tool.id) {
                    session.unsaved = session.has_input_work(tool);
                    session.note = Some("Result copied.".into());
                }
            }
            export = ui
                .add_enabled_ui(enabled, |ui| {
                    form_style::secondary_button(ui, "Save result", dark, mobile)
                })
                .inner
                .clicked();
            if tool.id == "palette-generator" && core::tool_scope::is_enabled("contrast-checker") {
                open_contrast = ui
                    .add_enabled_ui(enabled, |ui| {
                        form_style::secondary_button(ui, "Open contrast checker", dark, mobile)
                    })
                    .inner
                    .on_hover_text(
                        "Keep this palette and any existing contrast-checker inputs and results.",
                    )
                    .clicked();
            }
        });
        ui.separator();
        if self.design_view == DesignView::Code {
            let code_scroll = egui::ScrollArea::vertical()
                .id_salt((tool.id, "design-code"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut code = output.text.as_str();
                    ui.add(
                        egui::TextEdit::multiline(&mut code)
                            .id_salt((tool.id, "output"))
                            .font(egui::TextStyle::Monospace)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(result_label);
                });
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::unique(("utility-result-clip", tool.id)),
                    code_scroll.inner_rect.intersect(ui.clip_rect()),
                )
            });
            #[cfg(not(test))]
            let _ = code_scroll;
            return (export, open_contrast);
        }
        self.prepare_design_cache(tool, ui.available_width() * ui.ctx().zoom_factor(), dark);
        if let Some(cache) = self.design_cache.as_ref() {
            if let Some(feedback) = &cache.contrast_feedback {
                for line in feedback {
                    ui.label(line);
                }
                ui.label(RichText::new("Opaque text/background pairs only; focus-ring and disabled contrast are not evaluated.").small());
                ui.separator();
            }
            match &cache.content {
                DesignContent::Palette(palette) => {
                    self.design_preview_visible = true;
                    self.design_canvas =
                        Some(ui.available_rect_before_wrap().intersect(ui.clip_rect()));
                    egui::ScrollArea::vertical()
                        .id_salt((tool.id, "design-palette"))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            crate::utilities_design_preview::show_palette(ui, palette, dark);
                        });
                }
                DesignContent::Html(state) => {
                    self.design_preview_visible = state.error.is_none();
                    self.design_canvas =
                        Some(ui.available_rect_before_wrap().intersect(ui.clip_rect()));
                    crate::html_presentation_ui::generated_canvas(ui, state, &cache.key, dark);
                }
                DesignContent::Error(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                    ui.label("The complete generated result remains available in Code.");
                }
            }
        }
        (export, open_contrast)
    }

    fn spawn(
        &mut self,
        ctx: &egui::Context,
        tool: &'static str,
        work: impl FnOnce() -> Result<Option<Event>, String> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        let Some(session) = self.sessions.get_mut(tool) else {
            return;
        };
        session.error = None;
        session.note = None;
        let revision = session.revision;
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Polymath utility".into())
            .spawn(move || {
                let _ = sender.send(work());
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.job = Some(Job {
                    tool,
                    revision,
                    receiver,
                })
            }
            Err(error) => session.error = Some(format!("Could not start this operation: {error}")),
        }
    }

    pub fn start(&mut self, ctx: &egui::Context) {
        let Some(id) = self.selected else { return };
        let Some(session) = self.sessions.get(id) else {
            return;
        };
        if id == "qr-scanner" && (session.input.is_empty() || session.scanner.busy()) {
            return;
        }
        let request = RunRequest {
            input: session.input.clone(),
            parameters: session.parameters.clone(),
        };
        self.start_request(ctx, id, request);
    }

    fn start_request(&mut self, ctx: &egui::Context, id: &'static str, mut request: RunRequest) {
        if !core::tool_scope::is_enabled(id) {
            self.notice = Some(RETIRED_TOOL_MESSAGE.into());
            return;
        }
        #[cfg(target_os = "macos")]
        if icon_tools::supports(id) {
            self.start_icon_request(ctx, id, request);
            return;
        }
        #[cfg(target_os = "macos")]
        if svg_tools::supports(id) {
            self.start_svg_request(ctx, id, request);
            return;
        }
        #[cfg(target_os = "macos")]
        self.asset_service.automation(id);
        if self.job.is_some() {
            return;
        }
        if ids_time::supports(id)
            && let Some(session) = self.sessions.get_mut(id)
        {
            session.ids_time.begin_request(&request);
        }
        if markup_formatters::supports(id)
            && let Some(session) = self.sessions.get_mut(id)
        {
            session.markup_formatters.begin_request(&request);
            session.output = None;
        }
        self.spawn(ctx, id, move || {
            if markup_formatters::supports(id) {
                let source_bytes = request.input.len();
                let result = core::format_source(id, &request.input, &request.parameters)?;
                return Ok(Some(Event::MarkupOutput {
                    output: result.output,
                    notes: result.notes,
                    source_bytes,
                }));
            }
            let context = if id == "cron-helper" {
                developer::prepare_cron(&mut request.parameters)
            } else if ids_time::supports(id) {
                ids_time::prepare_request(id, &mut request)
            } else {
                String::new()
            };
            let mut output = if id == "regex-library" {
                #[cfg(all(not(target_os = "android"), not(test)))]
                {
                    crate::utilities_regex_worker::run(&request.input, &request.parameters)?
                }
                #[cfg(test)]
                {
                    core::run(id, &request.input, &request.parameters)?
                }
                #[cfg(all(target_os = "android", not(test)))]
                {
                    return Err(
                        "Regex testing requires the desktop edition's isolated worker.".into(),
                    );
                }
            } else {
                core::run(id, &request.input, &request.parameters)?
            };
            if !context.is_empty() {
                let mut result: serde_json::Value =
                    serde_json::from_str(&output.text).map_err(|error| error.to_string())?;
                result["hostContext"] = context.into();
                output.text =
                    serde_json::to_string_pretty(&result).map_err(|error| error.to_string())?;
            }
            Ok(Some(Event::Output(output)))
        });
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        {
            self.file_service.tick(ctx);
            self.request_service.tick(ctx);
            self.asset_service.tick(ctx);
            self.svg_service.tick(ctx);
            self.tick_svg_api();
            self.icon_service.tick(ctx);
            self.tick_icon_api();
        }
        let visible = self.time_workspace_active
            && ctx.input(|input| input.viewport().focused.unwrap_or(false));
        self.time_service.tick(
            ctx,
            visible && self.selected == Some("stopwatch"),
            visible
                && self.selected.is_some_and(time_tools::supports)
                && self.selected != Some("stopwatch"),
        );
        for session in self.sessions.values_mut() {
            session.scanner.tick(ctx);
        }
        #[cfg(not(target_os = "android"))]
        self.business_documents.tick(ctx);
        let Some(job) = &self.job else { return };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("The operation stopped before producing a result.".into())
            }
        };
        let id = job.tool;
        let revision = job.revision;
        self.job = None;
        if let Some(session) = self.sessions.get_mut(id)
            && session.revision == revision
        {
            match result {
                Ok(Some(Event::MarkupOutput {
                    output,
                    notes,
                    source_bytes,
                })) => {
                    session
                        .markup_formatters
                        .accept_output(&output, notes, source_bytes);
                    session.output = Some(output);
                    session.unsaved = true;
                }
                Ok(Some(Event::Output(output))) => {
                    if time_tools::supports(id) {
                        session.time.accept_output(&output);
                    }
                    if ids_time::supports(id) {
                        session.ids_time.accept_output(&output);
                    }
                    if id == "qr-scanner" {
                        if let Ok(result) = serde_json::from_str::<core::ScanResult>(&output.text) {
                            session.scanner.automation_result(result);
                        }
                    }
                    session.output = Some(output);
                    session.unsaved = true;
                }
                Ok(Some(Event::Imported(text))) => {
                    if fits_input(id, session, &text) {
                        if markup_formatters::supports(id) {
                            session
                                .markup_formatters
                                .remember_current(&session.input, &session.parameters);
                        }
                        session.input = text;
                        session.changed();
                        session.ids_time.input_changed();
                        if time_tools::supports(id) {
                            session.time.accept_external_input(
                                id,
                                &session.input,
                                &session.parameters,
                            );
                        }
                        if markup_formatters::supports(id) {
                            session
                                .markup_formatters
                                .accept_external_input(&session.input, &session.parameters);
                        }
                        session.note =
                            Some("Imported locally. The source file is unchanged.".into());
                    } else {
                        session.error = Some(format!(
                            "{} Existing input was kept.",
                            input_limit_message(id)
                        ));
                    }
                }
                Ok(Some(Event::Saved)) => {
                    session.unsaved =
                        available_tool(id).is_some_and(|tool| session.has_input_work(tool));
                    session.note = Some("Result saved.".into());
                }
                Ok(Some(Event::Copied(complete))) => {
                    if complete {
                        session.unsaved =
                            available_tool(id).is_some_and(|tool| session.has_input_work(tool));
                    }
                    session.note = Some("Copied. Clipboard-history exclusion requested.".into());
                }
                Ok(None) => {}
                Err(error) => session.error = Some(error),
            }
        }
        ctx.request_repaint();
    }

    fn import(&mut self, ctx: &egui::Context, frame: &eframe::Frame, id: &'static str) {
        #[cfg(target_os = "android")]
        {
            let _ = frame;
            self.spawn(ctx, id, move || android_import(id));
        }
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Import utility input");
            self.spawn(ctx, id, move || {
                let Some(file) = pollster::block_on(dialog.pick_file()) else {
                    return Ok(None);
                };
                let text = if markup_formatters::supports(id) {
                    read_input_with_limit(file.path(), core::MAX_MARKUP_INPUT_BYTES, true)
                } else {
                    read_input(file.path())
                }?;
                Ok(Some(Event::Imported(text)))
            });
        }
    }

    /// A dropped file belongs to this tool only while its reference form is active.
    /// Existing query/result work is retained until its inline replacement action.
    pub(crate) fn mime_file_target_active(&self) -> bool {
        self.selected == Some("mime-lookup")
    }

    pub(crate) fn scanner_target_active(&self) -> bool {
        self.selected == Some("qr-scanner")
    }

    pub(crate) fn accept_scan_files(
        &mut self,
        ctx: &egui::Context,
        paths: Vec<std::path::PathBuf>,
    ) -> Result<(), String> {
        if !self.scanner_target_active() {
            return Err("Open QR Scanner before scanning images.".into());
        }
        if self.job.is_some() {
            return Err("Wait for the current operation to finish.".into());
        }
        self.sessions
            .get_mut("qr-scanner")
            .ok_or("Open QR Scanner first.")?
            .scanner
            .scan_files(ctx, paths)
    }

    pub(crate) fn accept_mime_file(
        &mut self,
        ctx: &egui::Context,
        path: std::path::PathBuf,
    ) -> Result<(), String> {
        if self.selected != Some("mime-lookup") {
            return Err("Open MIME Type Lookup before inspecting a file.".into());
        }
        if self.is_busy() {
            return Err("Wait for the current operation before inspecting another file.".into());
        }
        let session = self
            .sessions
            .get_mut("mime-lookup")
            .ok_or("Open MIME Type Lookup first.")?;
        if session.unsaved && session.output.is_some() {
            session.pending_mime_file = Some(path);
        } else {
            self.spawn(ctx, "mime-lookup", move || {
                mime_file::read_mime_file(&path)
                    .map(Event::Output)
                    .map(Some)
            });
        }
        Ok(())
    }

    #[cfg(not(target_os = "android"))]
    fn choose_mime_file(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Inspect file type");
        self.spawn(ctx, "mime-lookup", move || {
            let Some(file) = pollster::block_on(dialog.pick_file()) else {
                return Ok(None);
            };
            mime_file::read_mime_file(file.path())
                .map(Event::Output)
                .map(Some)
        });
    }

    fn export(&mut self, ctx: &egui::Context, frame: &eframe::Frame, id: &'static str) {
        let Some(output) = self.sessions.get(id).and_then(|s| s.output.clone()) else {
            return;
        };
        self.export_output(ctx, frame, id, output);
    }

    fn export_output(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        id: &'static str,
        output: Output,
    ) {
        #[cfg(target_os = "android")]
        {
            let _ = frame;
            self.spawn(ctx, id, move || android_export(id, &output));
        }
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Save utility result");
            let dialog = if id == "gitignore-generator" {
                dialog.set_file_name(".gitignore")
            } else {
                dialog
                    .set_file_name(format!("{id}.{}", output.extension))
                    .add_filter("Result", &[output.extension])
            };
            self.spawn(ctx, id, move || {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                let path = file
                    .path()
                    .to_str()
                    .ok_or("Choose a destination with a Unicode filename.")?;
                lightcraft_engine::export::write_file(path, output.text.as_bytes())?;
                Ok(Some(Event::Saved))
            });
        }
    }

    fn export_code(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        id: &'static str,
        format: codes::Export,
    ) {
        let Some(output) = self
            .sessions
            .get(id)
            .and_then(|session| session.output.clone())
        else {
            return;
        };
        #[cfg(target_os = "android")]
        {
            let _ = frame;
            self.spawn(ctx, id, move || {
                let bytes = format.bytes(&output.text)?;
                android_export_bytes(id, format.extension(), format.mime(), &bytes)
            });
        }
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Save generated code")
                .set_file_name(format!("{id}.{}", format.extension()))
                .add_filter("Code image", &[format.extension()]);
            self.spawn(ctx, id, move || {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                let bytes = format.bytes(&output.text)?;
                let path = file
                    .path()
                    .to_str()
                    .ok_or("Choose a destination with a Unicode filename.")?;
                lightcraft_engine::export::write_file(path, &bytes)?;
                Ok(Some(Event::Saved))
            });
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, mobile: bool) {
        self.design_preview_visible = false;
        self.design_canvas = None;
        if self
            .selected
            .is_some_and(|id| !core::tool_scope::is_enabled(id))
        {
            self.selected = None;
            self.notice = Some(RETIRED_TOOL_MESSAGE.into());
        }
        let colors = ui_kit::chrome(dark);
        if !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some())
        {
            if ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
                self.back();
                self.focus_search = true;
            }
            if !self.is_busy()
                && !self.file_target_active()
                && !self.request_target_active()
                && ui.input_mut(|input| {
                    input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                })
            {
                self.start(ui.ctx());
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(colors.canvas).inner_margin(0))
            .show(ui, |ui| {
                *ui.visuals_mut() = ui_kit::host_visuals(dark);
                // Scope the desktop workspace baseline; document and phone fonts stay owned by their editors.
                if !mobile {
                    for (style, size) in [
                        (egui::TextStyle::Body, 13.0),
                        (egui::TextStyle::Button, 13.0),
                        (egui::TextStyle::Small, 11.0),
                        (egui::TextStyle::Heading, 18.0),
                    ] {
                        ui.style_mut()
                            .text_styles
                            .insert(style, egui::FontId::proportional(size));
                    }
                    ui.spacing_mut().button_padding = vec2(12.0, 8.0);
                }
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.spacing_mut().interact_size.y = if mobile { 48.0 } else { 34.0 };
                if mobile {
                    polymath_mobile_ui::apply_scroll_style(ui);
                }
                let compact = mobile || ui.available_width() < 720.0;
                if compact {
                    #[cfg(not(target_os = "android"))]
                    if self.business_documents_visible {
                        if self.business_documents.show(ui, frame, dark) {
                            self.back();
                        }
                        return;
                    }
                    if self.selected.is_some() {
                        self.tool_ui(ui, frame, dark, mobile, true);
                    } else {
                        self.catalogue_ui(ui, dark, mobile);
                    }
                } else {
                    egui::Panel::left("utilities-catalogue")
                        .exact_size(188.0)
                        .frame(egui::Frame::new().fill(colors.surface).inner_margin(16))
                        .show_inside(ui, |ui| self.navigation_ui(ui, dark));
                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::new()
                                .inner_margin(egui::Margin::symmetric(20, 16))
                                .fill(colors.canvas),
                        )
                        .show_inside(ui, |ui| {
                            #[cfg(not(target_os = "android"))]
                            if self.business_documents_visible {
                                if self.business_documents.show(ui, frame, dark) {
                                    self.back();
                                }
                                return;
                            }
                            if self.selected.is_some() {
                                self.tool_ui(ui, frame, dark, false, false);
                            } else {
                                self.catalogue_ui(ui, dark, false);
                            }
                        });
                }
            });
    }

    fn catalogue_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        self.library_ui(ui, dark, mobile);
    }

    fn scanner_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some("qr-scanner") {
            return;
        }
        ui.add_space(8.0);
        let Some(session) = self.sessions.get_mut("qr-scanner") else {
            return;
        };
        if session.confirm_clear {
            session.scanner.stop_camera();
            ui.label("Clear the scanned images and decoded results? Copy anything you need first.");
            let mut clear = false;
            ui.horizontal_wrapped(|ui| {
                if form_style::secondary_button(ui, "Keep results", dark, mobile).clicked() {
                    session.confirm_clear = false;
                }
                clear = form_style::secondary_button(ui, "Clear results", dark, mobile).clicked();
            });
            if clear {
                Self::clear_session(session, tool);
            }
        }
        if let Some(error) = &session.error {
            ui.colored_label(ui.visuals().error_fg_color, preview(error));
        }
        if let Some(note) = &session.note {
            ui.label(note);
        }
        let actions = ui
            .add_enabled_ui(self.job.is_none(), |ui| {
                session.scanner.show(ui, dark, mobile)
            })
            .inner;
        for action in actions {
            match action {
                scanner::Action::Copy(text) => self.spawn(ui.ctx(), "qr-scanner", move || {
                    #[cfg(not(test))]
                    clipboard::copy_sensitive(text)?;
                    #[cfg(test)]
                    let _ = text;
                    Ok(Some(Event::Copied(false)))
                }),
                scanner::Action::OpenLink(url) => self.spawn(ui.ctx(), "qr-scanner", move || {
                    #[cfg(not(test))]
                    open::that(url).map_err(|error| format!("Could not open the link: {error}"))?;
                    #[cfg(test)]
                    let _ = url;
                    Ok(None)
                }),
                other => {
                    let Some(session) = self.sessions.get_mut("qr-scanner") else {
                        continue;
                    };
                    match other {
                        scanner::Action::OpenFiles => session.scanner.choose_files(ui.ctx(), frame),
                        scanner::Action::Paste => session.scanner.paste(ui.ctx()),
                        scanner::Action::PastePixels(image) => {
                            session.scanner.paste_pixels(ui.ctx(), image)
                        }
                        scanner::Action::StartCamera => session.scanner.start_camera(),
                        scanner::Action::StopCamera => session.scanner.stop_camera(),
                        scanner::Action::Cancel => session.scanner.cancel(),
                        _ => {}
                    }
                }
            }
        }
    }

    fn developer_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        let busy = self.job.is_some();
        let Some(session) = self.sessions.get_mut(tool.id) else {
            return;
        };
        let actions = egui::ScrollArea::vertical()
            .id_salt((tool.id, "developer-workspace"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if session.confirm_clear {
                    ui.label("Restore this tool's defaults and clear its result?");
                    ui.horizontal_wrapped(|ui| {
                        if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                            session.confirm_clear = false;
                        }
                        if ui
                            .add_enabled_ui(!busy, |ui| {
                                form_style::secondary_button(ui, "Clear tool", dark, mobile)
                            })
                            .inner
                            .clicked()
                        {
                            Self::clear_session(session, tool);
                        }
                    });
                }
                ui.add_space(8.0);
                let actions = ui
                    .add_enabled_ui(!busy, |ui| developer::show(ui, tool, session, dark, mobile))
                    .inner;
                if let Some(error) = &session.error {
                    ui.colored_label(
                        ui_kit::theme(dark, Workspace::Utilities)
                            .palette
                            .destructive,
                        preview(error),
                    );
                }
                if let Some(note) = &session.note {
                    ui.label(note);
                }
                ui.add_space(12.0);
                actions
            })
            .inner;
        if actions.run {
            self.start(ui.ctx());
        }
        if actions.save {
            self.export(ui.ctx(), frame, tool.id);
        }
        if let Some(text) = actions.copy {
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique("developer-exact-copy"), text.clone())
            });
            self.spawn(ui.ctx(), tool.id, move || {
                #[cfg(not(test))]
                clipboard::copy_sensitive(text)?;
                #[cfg(test)]
                let _ = text;
                Ok(Some(Event::Copied(false)))
            });
        }
    }

    fn workbench_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        let busy = self.job.is_some();
        let Some(session) = self.sessions.get_mut(tool.id) else {
            return;
        };
        let mut import_confirmed = false;
        let markup = markup_formatters::supports(tool.id);
        let actions = egui::ScrollArea::vertical()
            .id_salt((
                tool.id,
                if markup {
                    "markup-formatters-workspace"
                } else {
                    "ids-time-workspace"
                },
            ))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if session.confirm_clear {
                    ui.label("Restore this tool's defaults and clear its result?");
                    ui.horizontal_wrapped(|ui| {
                        if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                            session.confirm_clear = false;
                        }
                        if ui
                            .add_enabled_ui(!busy, |ui| {
                                form_style::secondary_button(ui, "Clear tool", dark, mobile)
                            })
                            .inner
                            .clicked()
                        {
                            Self::clear_session(session, tool);
                        }
                    });
                }
                if session.confirm_import {
                    ui.label("Choose a file to replace this tool's current input?");
                    ui.horizontal_wrapped(|ui| {
                        if form_style::secondary_button(ui, "Keep current input", dark, mobile)
                            .clicked()
                        {
                            session.confirm_import = false;
                        }
                        if ui
                            .add_enabled_ui(!busy, |ui| {
                                form_style::secondary_button(
                                    ui,
                                    "Choose replacement file",
                                    dark,
                                    mobile,
                                )
                            })
                            .inner
                            .clicked()
                        {
                            session.confirm_import = false;
                            import_confirmed = true;
                        }
                    });
                }
                ui.add_space(8.0);
                let actions = ui
                    .add_enabled_ui(!busy, |ui| {
                        if markup {
                            markup_formatters::show(ui, tool, session, dark, mobile)
                        } else {
                            ids_time::show(ui, tool, session, dark, mobile)
                        }
                    })
                    .inner;
                if let Some(note) = &session.note {
                    ui.label(note);
                }
                if busy {
                    ui.label("Working locally…");
                }
                ui.add_space(12.0);
                actions
            })
            .inner;
        if actions.import {
            if session.unsaved || session.markup_formatters.has_draft_work() {
                session.confirm_import = true;
            } else {
                import_confirmed = true;
            }
        }
        if import_confirmed {
            self.import(ui.ctx(), frame, tool.id);
        }
        if let Some(request) = actions.run {
            self.start_request(ui.ctx(), tool.id, request);
        }
        if let Some(output) = actions.save {
            self.export_output(ui.ctx(), frame, tool.id, output);
        }
        if let Some(text) = actions.copy {
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::unique(if markup {
                        "markup-formatters-exact-copy"
                    } else {
                        "ids-time-exact-copy"
                    }),
                    text.clone(),
                )
            });
            self.spawn(ui.ctx(), tool.id, move || {
                #[cfg(not(test))]
                clipboard::copy_sensitive(text)?;
                #[cfg(test)]
                let _ = text;
                Ok(Some(Event::Copied(false)))
            });
        }
    }

    fn time_workspace_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        mobile: bool,
    ) {
        self.tool_header_ui(ui, tool, dark, mobile);
        if self.selected != Some(tool.id) {
            return;
        }
        let export_busy = self.job.is_some();
        let Some(session) = self.sessions.get_mut(tool.id) else {
            return;
        };
        let shortcuts_allowed = self.time_shortcuts_allowed
            && !export_busy
            && !session.confirm_clear
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
        let actions = egui::ScrollArea::vertical()
            .id_salt((tool.id, "time-workspace"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if session.confirm_clear {
                    ui.label(if tool.id == "stopwatch" {
                        "Restore defaults and discard this timer's progress and laps?"
                    } else {
                        "Restore this tool's defaults and clear its result?"
                    });
                    ui.horizontal_wrapped(|ui| {
                        if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() {
                            session.confirm_clear = false;
                        }
                        if ui
                            .add_enabled_ui(!export_busy, |ui| {
                                form_style::secondary_button(ui, "Clear tool", dark, mobile)
                            })
                            .inner
                            .clicked()
                        {
                            let reset = if tool.id == "stopwatch" {
                                self.time_service
                                    .restore_defaults_confirmed(true)
                                    .map(|_| ())
                            } else {
                                Ok(())
                            };
                            match reset {
                                Ok(()) => Self::clear_session(session, tool),
                                Err(error) => session.error = Some(error),
                            }
                        }
                    });
                }
                ui.add_space(8.0);
                let actions = time_tools::show(
                    ui,
                    tool,
                    session,
                    &mut self.time_service,
                    dark,
                    mobile,
                    export_busy,
                    shortcuts_allowed,
                );
                if let Some(error) = &session.error
                    && !session.time.displays_error(error)
                {
                    ui.colored_label(
                        ui_kit::theme(dark, Workspace::Utilities)
                            .palette
                            .destructive,
                        preview(error),
                    );
                }
                if let Some(note) = &session.note {
                    ui.label(note);
                }
                if export_busy {
                    ui.label("A file or clipboard operation is in progress. Timing continues.");
                }
                ui.add_space(12.0);
                actions
            })
            .inner;
        // Live calculations have their own bounded worker; the shared job only
        // performs explicit exports and clipboard actions from this workspace.
        if export_busy {
            return;
        }
        if let Some(output) = actions.save {
            self.export_output(ui.ctx(), frame, tool.id, output);
        } else if let Some(text) = actions.copy {
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique("time-workspace-exact-copy"), text.clone())
            });
            self.spawn(ui.ctx(), tool.id, move || {
                #[cfg(not(test))]
                clipboard::copy_sensitive(text)?;
                #[cfg(test)]
                let _ = text;
                Ok(Some(Event::Copied(false)))
            });
        }
    }

    fn tool_header_ui(&mut self, ui: &mut egui::Ui, tool: &Tool, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        let favorite = self.preferences.favorites.iter().any(|id| id == tool.id);
        let busy = self.is_busy();
        let inline_title = !mobile && ui.available_width() >= 680.0;
        let mut reset = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if form_style::header_button(ui, "All utilities", dark, mobile, true).clicked() {
                self.back();
            }
            if inline_title {
                ui.separator();
                let title_width = (ui.available_width() - 254.0).max(130.0);
                ui.allocate_ui_with_layout(
                    vec2(title_width, 32.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                form_style::weighted(ui, tool.name, 18.0, true).color(colors.ink),
                            )
                            .wrap(),
                        );
                    },
                );
            }
            if form_style::header_button(
                ui,
                if favorite {
                    "Remove favorite"
                } else {
                    "Add favorite"
                },
                dark,
                mobile,
                true,
            )
            .clicked()
            {
                if favorite {
                    self.preferences.favorites.retain(|id| id != tool.id);
                } else {
                    self.preferences.favorites.push(tool.id.into());
                }
                self.preferences_changed = true;
            }
            reset = form_style::header_button(ui, "Reset tool", dark, mobile, !busy).clicked();
        });
        if inline_title {
            let summary = tool
                .description
                .split_once(". ")
                .map_or(tool.description, |(first, _)| first);
            ui.add(egui::Label::new(RichText::new(summary).size(12.0).color(colors.muted)).wrap());
            if summary.len() < tool.description.len() {
                ui.collapsing("About this tool", |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tool.description)
                                .size(12.0)
                                .color(colors.muted),
                        )
                        .wrap(),
                    );
                });
            }
        } else {
            ui.add_space(4.0);
            form_style::tool_heading(ui, tool, dark);
        }
        ui.add_space(6.0);
        ui.separator();
        if reset && let Some(session) = self.sessions.get_mut(tool.id) {
            session.confirm_clear = true;
        }
    }

    fn tool_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        dark: bool,
        mobile: bool,
        compact: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        let Some(tool) = self.selected.and_then(available_tool) else {
            ui.add_space(24.0);
            ui.heading("Choose a tool");
            ui.label("Format data, work with text or calculate a result. Search or browse the tools on the left.");
            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "Tools process input locally. HTTP Client connects only when you choose Send request.",
                )
                .color(colors.muted),
            );
            for id in self.preferences.recent.clone().iter().take(5) {
                if let Some(tool) = available_tool(id)
                    && ui.button(tool.name).clicked()
                {
                    let _ = self.select(tool.id);
                }
            }
            return;
        };
        let busy = self.job.is_some();
        let mut run = false;
        #[cfg(target_os = "macos")]
        if icon_tools::supports(tool.id) {
            self.icon_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        #[cfg(target_os = "macos")]
        if svg_tools::supports(tool.id) {
            self.svg_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        #[cfg(target_os = "macos")]
        if asset_tools::supports(tool.id) {
            self.asset_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        #[cfg(target_os = "macos")]
        if request_tools::supports(tool.id) {
            self.request_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        #[cfg(target_os = "macos")]
        if file_tools::supports(tool.id) {
            self.file_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        if time_tools::supports(tool.id) {
            self.time_workspace_ui(ui, frame, tool, dark, mobile);
            return;
        }
        if tool.id == "qr-scanner" {
            self.scanner_ui(ui, frame, tool, dark, mobile);
            return;
        }
        if developer::supports(tool.id) {
            self.developer_ui(ui, frame, tool, dark, mobile);
            return;
        }
        if ids_time::supports(tool.id) || markup_formatters::supports(tool.id) {
            self.workbench_ui(ui, frame, tool, dark, mobile);
            return;
        }
        if reference::supports(tool.id) && !mobile {
            ui.spacing_mut().item_spacing.y = 4.0;
        }
        let mut import = false;
        let mut inspect_mime_file = false;
        let mut dropped_mime_file = None;
        let mut export = false;
        let mut code_export = None;
        let mut open_contrast = false;
        let mut secure_copy = None;
        let mut open_scalar_inspector = false;
        // A single desktop title spans both panes, keeping Input and Result aligned.
        // Short/narrow windows retain the scrolling header so controls stay reachable.
        let wide_header =
            !compact && !mobile && ui.available_width() >= 760.0 && ui.available_height() >= 480.0;
        if wide_header {
            self.tool_header_ui(ui, tool, dark, mobile);
            ui.add_space(8.0);
        }
        let available = ui.available_rect_before_wrap();
        let footer_height = if mobile { 82.0 } else { 54.0 };
        let split = (available.bottom() - footer_height).max(available.top());
        let body_rect =
            egui::Rect::from_min_max(available.min, egui::pos2(available.right(), split));
        let footer_rect =
            egui::Rect::from_min_max(egui::pos2(available.left(), split), available.max);
        #[cfg(test)]
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique(("utility-body-clip", tool.id)), body_rect);
            data.insert_temp(
                egui::Id::unique(("utility-footer-clip", tool.id)),
                footer_rect,
            );
        });
        let has_output = self
            .sessions
            .get(tool.id)
            .is_some_and(|session| session.output.is_some());
        let side_result = !compact
            && !mobile
            && body_rect.width() >= 760.0
            && (!design_generator(tool.id) || has_output)
            && !reference::supports(tool.id);
        // Independently clipped form/result regions cannot cover the persistent footer.
        ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(body_rect));
        let mut result_region=None;
        if side_result {
            let width=ui.available_width();
            let panel=egui::Panel::right(("utilities-result-side",tool.id))
                .resizable(true).default_size(width*0.53).min_size(360.0).max_size(width-320.0)
                .frame(egui::Frame::new().fill(colors.surface).inner_margin(16))
                .show(ui,|ui|{
                    let rect=ui.available_rect_before_wrap();
                    ui.take_available_space();
                    rect
                });
            result_region=Some(panel.inner);
            let center=egui::pos2(panel.response.rect.left()+2.0,panel.response.rect.center().y);
            ui.painter().line_segment([center-vec2(0.0,18.0),center+vec2(0.0,18.0)],egui::Stroke::new(2.0,colors.muted));
            #[cfg(test)]
            ui.ctx().data_mut(|data|{
                data.insert_temp(egui::Id::unique(("utility-result-panel",tool.id)),panel.response.rect);
                if design_generator(tool.id){data.insert_temp(egui::Id::unique(("utility-design-panel",tool.id)),panel.response.rect);}
            });
        } else if design_generator(tool.id) || codes::supports(tool.id) {
            let available = ui.available_height().max(0.0);
            let has_output = self.sessions.get(tool.id).is_some_and(|session| session.output.is_some());
            // Empty/stale results need only a notice, not a reserved native canvas.
            // Keep separate size memory so editing never overwrites a user's
            // chosen result-pane height. Compact and desktop sizes are independent.
            let panel = if has_output {
                // Code content selectors and the primary editor must remain visible
                // above a generated preview, including at 125% display scale.
                let code_form = codes::supports(tool.id);
                let max_height = (available - if code_form { 360.0 } else { 160.0 }).max(60.0);
                let min_height: f32 = if code_form { 160.0 } else if compact && tool.id == "css-button-generator" && self.design_view == DesignView::Preview {
                    320.0 // wrapped action rows, contrast feedback and a usable preview
                } else if compact { 220.0 } else { 160.0 };
                let min_height = min_height.min(max_height);
                egui::Panel::bottom(("utilities-design-result", tool.id, compact))
                    .resizable(true)
                    .default_size((available * if code_form { 0.40 } else { 0.55 }).clamp(min_height, max_height))
                    .min_size(min_height)
                    .max_size(max_height)
            } else {
                egui::Panel::bottom(("utilities-design-notice", tool.id, compact))
                    .resizable(false)
                    .exact_size((if compact { 78.0_f32 } else { 52.0_f32 }).min(available))
            };
            let panel = panel
                .frame(
                    egui::Frame::new()
                        .fill(colors.canvas)
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(ui, |ui| {
                    let rect=ui.available_rect_before_wrap();
                    ui.take_available_space();
                    rect
                });
            result_region=Some(panel.inner);
            if has_output {
                let center = egui::pos2(panel.response.rect.center().x, panel.response.rect.top() + 2.0);
                ui.painter().line_segment([center - vec2(18.0, 0.0), center + vec2(18.0, 0.0)], egui::Stroke::new(2.0, colors.muted));
            }
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique(("utility-design-panel", tool.id)), panel.response.rect);
            });
        }
        #[cfg(test)]
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique(("utility-form-clip", tool.id)), ui.available_rect_before_wrap().intersect(ui.clip_rect()));
        });
        egui::ScrollArea::vertical().id_salt(("utility-form", tool.id)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin {
                left: if compact { 16 } else { 0 },
                right: 16,
                top: if reference::supports(tool.id) { 4 } else if wide_header { 16 } else if compact { 16 } else { 0 },
                bottom: 16,
            }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if !wide_header {
                    self.tool_header_ui(ui, tool, dark, mobile);
                    ui.add_space(8.0);
                }
                let Some(session) = self.sessions.get_mut(tool.id) else { return };
                if session.error.is_none() {
                    ui.ctx().data_mut(|data| data.remove::<egui::Id>(egui::Id::new(("utility-error-reveal", tool.id))));
                } else if !side_result && let Some(error) = &session.error {
                    utility_error_ui(ui, tool.id, error);
                    ui.add_space(8.0);
                }
                ui.add_enabled_ui(!busy, |ui| {
                    if codes::supports(tool.id) {
                        if let Some(field) = tool.fields.iter().find(|field| field.key == codes::selector(tool.id)) {
                            tool_option_ui(ui, tool, field, session, mobile, 0.0);
                            ui.add_space(8.0);
                        }
                    }
                    if !tool.input_label.is_empty() {
                        let input_label = codes::input_label(tool, &session.parameters);
                        let input_hint = codes::input_hint(tool, &session.parameters);
                        let single_line = if codes::supports(tool.id) { !codes::multiline(tool.id, &session.parameters) } else { form_style::single_line_input(tool) };
                        let label = if reference::supports(tool.id) {
                            ui.label(form_style::weighted(ui,tool.input_label,12.0,true).color(colors.muted))
                        } else { form_style::section_heading(ui, input_label, dark) };
                        let input_id = ui.make_persistent_id((tool.id, "input"));
                        let input_preview_id = ui.make_persistent_id((tool.id, "input-preview"));
                        let reveal_input = ui.input(|input| [input_id, input_preview_id].iter().any(|id|
                            input.has_accesskit_action_request(*id, egui::accesskit::Action::ScrollIntoView)));
                        let input_height = if side_result && tool.fields.is_empty() {
                            (ui.available_height() - 88.0).clamp(220.0, 480.0)
                        } else { 220.0 };
                        let input_scroll = egui::ScrollArea::vertical().id_salt((tool.id, "input-scroll")).max_height(input_height);
                        let input_scroll = if reference::supports(tool.id) || codes::supports(tool.id) {input_scroll.min_scrolled_height(0.0)} else {input_scroll};
                        let input_scroll = input_scroll.show(ui, |ui| {
                            if session.input.len() > PREVIEW_BYTES {
                                let mut excerpt = preview(&session.input);
                                ui.add(egui::TextEdit::multiline(&mut excerpt).id(input_preview_id)
                                    .font(form_style::input_font(ui,tool)).desired_rows(5).desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)).background_color(colors.surface))
                                    .labelled_by(label.id);
                                ui.label("Showing the first 16 KiB. The full input will be processed. Use Reset tool to replace it.");
                            } else {
                                let previous = session.input.clone();
                                let limit = input_editor_limit(tool.id);
                                let mut buffer = BoundedText { text: &mut session.input, limit, rejected: false };
                                let response = if single_line {
                                    ui.add_sized([ui.available_width(), if mobile { 48.0 } else { 36.0 }],
                                        egui::TextEdit::singleline(&mut buffer)
                                            .id(input_id).hint_text(input_hint)
                                            .font(form_style::input_font(ui,tool)).margin(vec2(10.0, 8.0)).background_color(colors.surface))
                                } else {
                                    ui.add(egui::TextEdit::multiline(&mut buffer)
                                        .id(input_id).hint_text(input_hint)
                                        .font(form_style::input_font(ui,tool))
                                        .desired_rows(if codes::supports(tool.id) { 4 } else if side_result && tool.fields.is_empty() {
                                            ((input_height - 20.0) / ui.text_style_height(&egui::TextStyle::Monospace)).max(5.0) as usize
                                        } else { form_style::input_rows(tool, mobile) })
                                        .desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)).background_color(colors.surface))
                                };
                                input_outline(ui, &response, dark);
                                response.clone().labelled_by(label.id);
                                if buffer.rejected {
                                    session.input = previous;
                                    session.error = Some(if design_generator(tool.id) {
                                        format!("This input accepts {limit} bytes. Your previous input was kept.")
                                    } else if form_style::single_line_input(tool) {
                                        format!("This field accepts {limit} bytes. Your previous input was kept.")
                                    } else if text_codec(tool.id) {
                                        "The editor accepts 16 KiB. Import text file accepts up to 64 KiB for this codec. Your previous input was kept.".into()
                                    } else {
                                        "The editor accepts 16 KiB. Use Import text file for larger input, up to 1 MiB. Your previous input was kept.".into()
                                    });
                                } else if response.changed() { session.changed(); }
                            }
                        });
                        if reveal_input {
                            ui.scroll_to_rect_animation(input_scroll.inner_rect, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
                        }
                        form_style::input_swatch(ui, tool, &session.input, dark);
                        if !reference::supports(tool.id) && !codes::supports(tool.id) && (!design_generator(tool.id) || matches!(tool.id, "mesh-gradient-generator" | "css-blob-generator")) {
                        ui.horizontal_wrapped(|ui| {
                            if form_style::secondary_button(ui, "Import text file", dark, mobile).clicked() {
                                if session.unsaved { session.confirm_import = true; }
                                else { import = true; }
                            }
                            ui.label(RichText::new(format!("{} bytes", session.input.len())).small().color(colors.muted));
                        });
                        }
                    }
                    #[cfg(not(target_os = "android"))]
                    if tool.id == "mime-lookup" {
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if form_style::secondary_button(ui,"Inspect a file",dark,mobile).clicked() {
                                if session.unsaved && session.output.is_some() { session.confirm_import = true; }
                                else { inspect_mime_file = true; }
                            }
                            ui.add(egui::Label::new(RichText::new("Or drop one file here. Content checks read a small prefix locally.").small().color(colors.muted)).wrap());
                        });
                    }
                    if session.confirm_import {
                        ui.label(if tool.id=="mime-lookup" {"Inspect a file in place of this result? Your query and filters will be kept."}else{"Replace this tool's current input and result with a file? Options will be kept."});
                        ui.horizontal_wrapped(|ui| {
                            if form_style::secondary_button(ui, "Keep current input", dark, mobile).clicked() { session.confirm_import = false; }
                            if form_style::secondary_button(ui, "Choose replacement file", dark, mobile).clicked() {
                                session.confirm_import = false;
                                if tool.id=="mime-lookup" { inspect_mime_file = true; } else { import = true; }
                            }
                        });
                    }
                    if let Some(path)=session.pending_mime_file.clone() {
                        ui.add_space(8.0);
                        ui.add(egui::Label::new(format!("Inspect {} in place of this result?",path.file_name().unwrap_or_default().to_string_lossy())).wrap());
                        ui.horizontal_wrapped(|ui| {
                            if form_style::secondary_button(ui,"Keep current result",dark,mobile).clicked() { session.pending_mime_file=None; }
                            if form_style::secondary_button(ui,"Inspect dropped file",dark,mobile).clicked() {
                                dropped_mime_file=session.pending_mime_file.take();
                            }
                        });
                    }
                    let mut fields: Vec<_> = tool.fields.iter().filter(|field| {
                        design_field_visible(tool.id, field.key, &session.parameters)
                            && form_style::field_visible(tool, field.key, &session.parameters)
                            && codes::field_visible(tool.id, field.key, &session.parameters)
                    }).collect();
                    if codes::supports(tool.id) { fields.sort_by_key(|field| codes::appearance_field(field.key)); }
                    if !fields.is_empty() {
                        if reference::supports(tool.id) && ui.available_width() >= 600.0 {
                            ui.add_space(4.0);
                            ui.columns(fields.len(), |columns| {
                                for (column, field) in columns.iter_mut().zip(fields.iter()) {
                                    tool_option_ui(column, tool, field, session, mobile, 0.0);
                                }
                            });
                        } else {
                        ui.add_space(if reference::supports(tool.id) { 4.0 } else { 16.0 });
                        if !reference::supports(tool.id) && !codes::supports(tool.id) {
                        ui.separator();
                        ui.add_space(4.0);
                        form_style::section_heading(ui, "Options", dark);
                        ui.add_space(4.0);
                        }
                        egui::Frame::new().inner_margin(egui::Margin::symmetric(0,4)).show(ui, |ui| {
                            let mut index = 0;
                            while index < fields.len() {
                                let field = fields[index];
                                if let Some(group) = design_field_group(tool.id, field.key).or_else(|| codes::field_group(tool.id, field.key)) {
                                    ui.add_space(4.0);
                                    if index>0 {ui.separator();}
                                    ui.label(form_style::weighted(ui,group,12.0,true).color(colors.muted));
                                }
                                let pair = index + 1 < fields.len()
                                    && (ui.available_width() >= 520.0 || (!mobile && ui.available_width() >= 320.0
                                        && matches!(field.kind,FieldKind::Number) && matches!(fields[index+1].kind,FieldKind::Number)))
                                    && !matches!(field.kind, FieldKind::Multiline)
                                    && !matches!(fields[index + 1].kind, FieldKind::Multiline)
                                    && design_field_group(tool.id, fields[index + 1].key).or_else(|| codes::field_group(tool.id, fields[index + 1].key)).is_none();
                                if pair {
                                    let width = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
                                    let label_height = [form_style::field_label(tool, field, &session.parameters), form_style::field_label(tool, fields[index + 1], &session.parameters)].iter().map(|label| {
                                        ui.painter().layout((*label).into(), if crate::home_fonts::ready(ui.ctx()){crate::home_fonts::heading(13.0)}else{egui::FontId::proportional(13.0)}, colors.ink, width).size().y
                                    }).fold(0.0_f32, f32::max);
                                    ui.columns(2, |columns| {
                                        tool_option_ui(&mut columns[0], tool, field, session, mobile, label_height);
                                        tool_option_ui(&mut columns[1], tool, fields[index + 1], session, mobile, label_height);
                                    });
                                    index += 2;
                                } else {
                                    tool_option_ui(ui, tool, field, session, mobile, 0.0);
                                    index += 1;
                                }
                                ui.add_space(4.0);
                            }
                        });
                        }
                    }
                    if session.confirm_clear {
                        ui.label(if design_generator(tool.id) { "Restore the sample input and default options, and clear this result?" } else { "Clear this tool's input, options and result?" });
                        ui.horizontal_wrapped(|ui| {
                            if form_style::secondary_button(ui, "Keep work", dark, mobile).clicked() { session.confirm_clear = false; }
                            if form_style::secondary_button(ui, if design_generator(tool.id) { "Restore defaults" } else { "Clear tool" }, dark, mobile).clicked() { Self::clear_session(session, tool); }
                        });
                    }
                    ui.add_space(if reference::supports(tool.id) { 4.0 } else { 12.0 });
                    if tool.id == "unicode-converter" && core::tool_scope::is_enabled("unicode-inspector") {
                        open_scalar_inspector = form_style::secondary_button(ui, "Open Unicode scalar inspector", dark, mobile)
                            .on_hover_text("Inspect U+ code points. This tool's input and result, and any existing inspector work, are kept.")
                            .clicked();
                    }

                });

                if let Some(note) = &session.note { ui.label(RichText::new(note).color(colors.muted)); }
                if !design_generator(tool.id) && !codes::supports(tool.id) && !side_result {
                    ui.add_space(if reference::supports(tool.id) { 4.0 } else { 16.0 });
                    (export,secure_copy)=standard_result_ui(ui,tool,session,dark,mobile,busy,false);
                }
                ui.add_space(12.0);
            });
        });
        // Register fields before result controls so Tab follows the visual workflow.
        // The reserved panel owns geometry; this scope keeps native content fixed.
        if let Some(rect)=result_region {
            ui.scope_builder(egui::UiBuilder::new().id_salt(("utility-result-content",tool.id,side_result)).max_rect(rect),|ui|{
                ui.set_clip_rect(ui.clip_rect().intersect(rect));
                if codes::supports(tool.id) {
                    if let Some(session) = self.sessions.get_mut(tool.id) {
                        egui::ScrollArea::vertical().id_salt(("code-result",tool.id)).auto_shrink([false,false]).show(ui, |ui| {
                            let action = session.codes.show(ui,session.output.as_ref().map(|output|output.text.as_str()),dark,mobile,busy,rect.height()-150.0);
                            code_export = action.export;
                            if let Some(text) = action.copy { secure_copy = Some((text,false)); }
                        });
                    }
                } else if design_generator(tool.id) {
                    (export,open_contrast)=self.design_result_ui(ui,tool,dark,busy,mobile);
                } else if let Some(session)=self.sessions.get_mut(tool.id) {
                    egui::ScrollArea::vertical().id_salt(("utility-result-side-scroll",tool.id)).auto_shrink([false,false]).show(ui,|ui|{
                        (export,secure_copy)=standard_result_ui(ui,tool,session,dark,mobile,busy,true);
                    });
                }
            });
        }
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(footer_rect));
            ui.painter().rect_filled(footer_rect, 0, colors.surface);
            ui.painter().hline(
                footer_rect.x_range(),
                footer_rect.top(),
                egui::Stroke::new(1.0, colors.line),
            );
            egui::Frame::new()
                .fill(colors.surface)
                .inner_margin(egui::Margin::symmetric(if compact { 16 } else { 0 }, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            ui.scope(|ui| {
                                ui.set_max_width(if reference::supports(tool.id) {
                                    160.0
                                } else {
                                    128.0
                                });
                                run = action_button(ui, run_label(tool.id), dark, mobile).clicked();
                            });
                        });
                        ui.label(
                            RichText::new(if busy {
                                "Working locally…"
                            } else {
                                "Runs on your device"
                            })
                            .small()
                            .color(colors.muted),
                        );
                        if !mobile && ui.available_width() > 120.0 {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(ui_kit::command_shortcut(
                                            ui.ctx(),
                                            egui::Key::Enter,
                                        ))
                                        .size(11.0)
                                        .color(colors.muted),
                                    );
                                },
                            );
                        }
                    });
                });
        });
        ui.advance_cursor_after_rect(available);
        // Keyboard selection copy/cut must use the same sensitive route as the button.
        if sensitive_tool(tool) {
            ui.ctx().output_mut(|output| {
                output.commands.retain(|command| {
                    if let egui::OutputCommand::CopyText(text) = command {
                        secure_copy = Some((text.clone(), false));
                        false
                    } else {
                        true
                    }
                });
            });
        }
        if let Some((text, complete)) = secure_copy {
            if busy {
                if let Some(session) = self.sessions.get_mut(tool.id) {
                    session.note = Some("Wait for the current operation before copying.".into());
                }
            } else {
                self.spawn(ui.ctx(), tool.id, move || {
                    #[cfg(not(test))]
                    clipboard::copy_sensitive(text)?;
                    #[cfg(test)]
                    let _ = text;
                    Ok(Some(Event::Copied(complete)))
                });
            }
        }
        if run {
            self.start(ui.ctx());
        }
        if import {
            self.import(ui.ctx(), frame, tool.id);
        }
        #[cfg(not(target_os = "android"))]
        if inspect_mime_file {
            self.choose_mime_file(ui.ctx(), frame);
        }
        #[cfg(target_os = "android")]
        let _ = inspect_mime_file;
        if let Some(path) = dropped_mime_file {
            self.spawn(ui.ctx(), "mime-lookup", move || {
                mime_file::read_mime_file(&path)
                    .map(Event::Output)
                    .map(Some)
            });
        }
        if export {
            self.export(ui.ctx(), frame, tool.id);
        }
        if let Some(format) = code_export {
            self.export_code(ui.ctx(), frame, tool.id, format);
        }
        if open_contrast && let Err(error) = self.select("contrast-checker") {
            if let Some(session) = self.sessions.get_mut(tool.id) {
                session.error = Some(error);
            }
        }
        if open_scalar_inspector && let Err(error) = self.select("unicode-inspector") {
            if let Some(session) = self.sessions.get_mut(tool.id) {
                session.error = Some(error);
            }
        }
    }
}

fn input_outline(ui: &egui::Ui, response: &egui::Response, dark: bool) {
    let color = if response.has_focus() {
        Workspace::Utilities.accent(dark)
    } else if response.hovered() {
        ui_kit::chrome(dark).muted
    } else {
        ui_kit::chrome(dark).line
    };
    ui.painter().rect_stroke(
        response.rect,
        6,
        egui::Stroke::new(if response.has_focus() { 2.0 } else { 1.0 }, color),
        egui::StrokeKind::Inside,
    );
}

fn tool_option_ui(
    ui: &mut egui::Ui,
    tool: &Tool,
    field: &core::Field,
    session: &mut Session,
    mobile: bool,
    label_height: f32,
) {
    ui.add_space(4.0);
    let field_label = form_style::field_label(tool, field, &session.parameters);
    let label = ui
        .allocate_ui_with_layout(
            vec2(ui.available_width(), label_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_height(label_height);
                ui.label(form_style::weighted(ui, field_label, 13.0, true))
            },
        )
        .inner;
    let value = session
        .parameters
        .entry(field.key.into())
        .or_insert_with(|| field.default.into());
    let previous = value.clone();
    let mut buffer = BoundedText {
        text: value,
        limit: option_editor_limit(tool.id, field.kind),
        rejected: false,
    };
    let changed = match field.kind {
        FieldKind::Choice(choices) => {
            // Style in place so the ComboBox keeps its existing parent UI and ID.
            let previous_height = ui.spacing().interact_size.y;
            let previous_padding = ui.spacing().button_padding;
            ui.spacing_mut().interact_size.y = if mobile { 48.0 } else { 36.0 };
            ui.spacing_mut().button_padding = vec2(10.0, 8.0);
            let response = egui::ComboBox::from_id_salt((tool.id, field.key))
                .width(ui.available_width())
                .selected_text(buffer.text.as_str())
                .show_ui(ui, |ui| {
                    for choice in choices {
                        ui.selectable_value(buffer.text, (*choice).into(), *choice);
                    }
                })
                .response
                .labelled_by(label.id);
            ui.spacing_mut().interact_size.y = previous_height;
            ui.spacing_mut().button_padding = previous_padding;
            input_outline(ui, &response, ui.visuals().dark_mode);
            previous != *buffer.text
        }
        FieldKind::Multiline => {
            let id = ui.make_persistent_id((tool.id, field.key));
            let reveal = ui.input(|input| {
                input.has_accesskit_action_request(id, egui::accesskit::Action::ScrollIntoView)
            });
            let scroll = egui::ScrollArea::vertical()
                .id_salt((tool.id, field.key, "scroll"))
                .max_height(180.0)
                .show(ui, |ui| {
                    let response = ui
                        .add(
                            egui::TextEdit::multiline(&mut buffer)
                                .id(id)
                                .font(egui::TextStyle::Monospace)
                                .margin(vec2(10.0, 8.0))
                                .background_color(ui_kit::chrome(ui.visuals().dark_mode).surface)
                                .desired_rows(4)
                                .desired_width(f32::INFINITY),
                        )
                        .labelled_by(label.id);
                    input_outline(ui, &response, ui.visuals().dark_mode);
                    response
                });
            if reveal {
                ui.scroll_to_rect_animation(
                    scroll.inner_rect,
                    Some(egui::Align::Center),
                    egui::style::ScrollAnimation::none(),
                );
            }
            scroll.inner.changed()
        }
        FieldKind::Text | FieldKind::Number | FieldKind::Secret => {
            if codes::supports(tool.id) && matches!(field.key, "foreground" | "background") {
                codes::color_control(ui, tool.id, field, label.id, &mut buffer, mobile)
            } else {
                let response = ui.add_sized(
                    [ui.available_width(), if mobile { 48.0 } else { 36.0 }],
                    egui::TextEdit::singleline(&mut buffer)
                        .id_salt((tool.id, field.key))
                        .password(matches!(field.kind, FieldKind::Secret))
                        .margin(vec2(10.0, 8.0))
                        .background_color(ui_kit::chrome(ui.visuals().dark_mode).surface)
                        .desired_width(ui.available_width()),
                );
                input_outline(ui, &response, ui.visuals().dark_mode);
                let changed = response.changed();
                response.labelled_by(label.id);
                changed
            }
        }
    };
    if buffer.rejected {
        *buffer.text = previous;
        session.error = Some(format!(
            "{} is too large for this field. The previous value was kept.",
            field.label
        ));
    } else if changed {
        session.changed();
    }
}

/// Reuse the existing contrast engine; retain the exported CSS and chosen colors exactly.
fn button_contrast_feedback(input: &str, parameters: &Parameters) -> Result<[String; 2], String> {
    let foreground = parameters
        .get("foreground")
        .map_or("#ffffff", String::as_str);
    let hover = parameters.get("hover").map_or("#24486b", String::as_str);
    let summarize = |label: &str, background: &str| {
        let result = core::run(
            "contrast-checker",
            foreground,
            &Parameters::from([("background".into(), background.into())]),
        )?;
        let text = result.text.lines().take(2).collect::<Vec<_>>().join(" · ");
        Ok::<_, String>(format!("{label} — {text}"))
    };
    Ok([summarize("Default", input)?, summarize("Hover", hover)?])
}

fn action_button(ui: &mut egui::Ui, label: &str, dark: bool, mobile: bool) -> egui::Response {
    if mobile {
        let accent = Workspace::Utilities.accent(dark);
        ui.add_sized(
            [ui.available_width().min(300.0), 48.0],
            egui::Button::new(RichText::new(label).color(if dark {
                egui::Color32::from_gray(22)
            } else {
                egui::Color32::WHITE
            }))
            .fill(accent)
            .corner_radius(8),
        )
    } else {
        egui_shadcn::Button::new(label).show(ui, &ui_kit::theme(dark, Workspace::Utilities))
    }
}

fn read_input(path: &Path) -> Result<String, String> {
    read_input_with_limit(path, core::MAX_INPUT_BYTES, false)
}

fn read_input_with_limit(
    path: &Path,
    max_bytes: usize,
    preserve_bom: bool,
) -> Result<String, String> {
    let limit_message = if max_bytes == core::MAX_INPUT_BYTES {
        "Choose a text file no larger than 1 MiB."
    } else {
        "Choose a UTF-8 source file no larger than 256 KiB."
    };
    // Reject special files before open: opening a named pipe can otherwise wait
    // indefinitely. Recheck the opened handle below before reading its content.
    let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("Choose a regular text file.".into());
    }
    if metadata.len() > max_bytes as u64 {
        return Err(limit_message.into());
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A path can change after metadata: never block if replaced by a FIFO.
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options.open(path).map_err(|error| error.to_string())?;
    if !file
        .metadata()
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("Choose a regular text file.".into());
    }
    let mut bytes = Vec::new();
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > max_bytes {
        return Err(limit_message.into());
    }
    String::from_utf8(bytes)
        .map(|text| {
            if preserve_bom {
                text
            } else {
                text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned()
            }
        })
        .map_err(|_| "This file is not UTF-8 text. Export it as UTF-8 before importing.".into())
}

fn preview(text: &str) -> &str {
    let mut end = text.len().min(PREVIEW_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn design_generator(id: &str) -> bool {
    matches!(
        id,
        "palette-generator"
            | "css-blob-generator"
            | "css-pattern-generator"
            | "mesh-gradient-generator"
            | "css-button-generator"
            | "glassmorphism-generator"
            | "neumorphism-generator"
            | "neo-brutalism-generator"
    )
}

fn initial_input(tool: &Tool) -> &'static str {
    if tool.id == "cron-helper" {
        "0 9 * * 1-5"
    } else if tool.id == "timestamp-converter" {
        "now"
    } else if tool.id == "regex-library" {
        "Contact team@example.test or support@example.test"
    } else if matches!(
        tool.id,
        "css-noise-generator" | "noise-texture-generator" | "placeholder-image"
    ) {
        "{}"
    } else if design_generator(tool.id) {
        tool.input_hint
    } else {
        ""
    }
}

fn text_codec(id: &str) -> bool {
    matches!(
        id,
        "ascii-converter"
            | "binary-converter"
            | "octal-converter"
            | "unicode-converter"
            | "morse-code"
            | "rot13"
    )
}

fn business_metric(id: &str) -> bool {
    matches!(
        id,
        "conversion-rate"
            | "ctr-calculator"
            | "freelance-rate-calculator"
            | "salary-calculator"
            | "revenue-calculator"
            | "roas-calculator"
            | "roi-calculator"
    )
}

fn everyday_helper(id: &str) -> bool {
    matches!(
        id,
        "age-calculator" | "amount-in-words" | "time-calculator" | "vat-calculator"
    )
}

fn financial_math(id: &str) -> bool {
    matches!(
        id,
        "simple-interest"
            | "compound-interest"
            | "cagr-calculator"
            | "inflation-calculator"
            | "rule-of-72"
            | "savings-goal"
            | "sip-calculator"
    )
}

fn request_tool(id: &str) -> bool {
    matches!(
        id,
        "curl-generator"
            | "fetch-generator"
            | "axios-generator"
            | "httpie-generator"
            | "github-url-parser"
            | "url-cleaner"
    )
}

/// Keep validation feedback at the active work area and reveal each new error once.
fn utility_error_ui(ui: &mut egui::Ui, tool_id: &str, error: &str) {
    let color = ui.visuals().error_fg_color;
    let shown = preview(error);
    let marker = egui::Id::new(("utility-error-reveal", tool_id));
    let error_id = egui::Id::new(shown);
    let reveal = ui.ctx().data_mut(|data| {
        let changed = data.get_temp::<egui::Id>(marker) != Some(error_id);
        data.insert_temp(marker, error_id);
        changed
    });
    let response = ui
        .horizontal_top(|ui| {
            ui.add(crate::icons::image("triangle-alert", 16.0, color));
            ui.vertical(|ui| {
                ui.label(
                    form_style::weighted(ui, "Unable to run this tool", 13.0, true).color(color),
                );
                egui::ScrollArea::vertical()
                    .id_salt(("utility-error-detail", tool_id))
                    .max_height(112.0)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(shown).color(color)).wrap());
                    });
                if error.len() > PREVIEW_BYTES {
                    ui.label("Error message shortened to keep the interface responsive.");
                }
            });
        })
        .response;
    if reveal {
        response.scroll_to_me(Some(egui::Align::Min));
    }
}

fn standard_result_ui(
    ui: &mut egui::Ui,
    tool: &Tool,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    busy: bool,
    error_in_result: bool,
) -> (bool, Option<(String, bool)>) {
    let colors = ui_kit::chrome(dark);
    let mut export = false;
    let mut secure_copy = None;
    // Notices above the result can appear after Copy. Keep its controls' IDs stable
    // across that layout change so keyboard/accessibility reveal targets survive.
    ui.scope_builder(egui::UiBuilder::new().id(egui::Id::unique(("utility-standard-result", tool.id))), |ui| {
    egui::Frame::new().inner_margin(0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let result_label = if reference::supports(tool.id) {
                    ui.label(form_style::weighted(ui,"Result",12.0,true).color(colors.muted))
                } else {form_style::section_heading(ui, "Result", dark)};
                ui.add_space(if reference::supports(tool.id) { 2.0 } else { 8.0 });
                if let Some(index) = form_style::thread_overview(ui, tool, session.output.as_ref(), dark, mobile, busy) {
                    session.note = Some(format!("Post {index} copied."));
                }
                if let Some(output) = &session.output {
                    form_style::result_overview(ui, tool, output, dark);
                    let copy_words = form_style::copyable_words(tool, output);
                    let retain_input = session.has_input_work(tool);
                    let can_reuse_input = reuse::supports_reuse(tool, &session.parameters) && fits_input(tool.id, session, &output.text);
                    let mut use_input = false;
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if let Some(words) = &copy_words
                                && form_style::secondary_button(ui, "Copy words", dark, mobile).clicked() {
                                ui.ctx().copy_text(words.clone());
                                session.note = Some("Words copied.".into());
                            }
                            if form_style::secondary_button(ui, "Copy result", dark, mobile).clicked() {
                                if sensitive_tool(tool) {
                                    secure_copy = Some((output.text.clone(), true));
                                } else {
                                    ui.ctx().copy_text(output.text.clone());
                                    session.unsaved = retain_input;
                                    session.note = Some("Result copied.".into());
                                }
                            }
                            export = form_style::secondary_button(ui, "Save result", dark, mobile).clicked();
                            if !tool.input_label.is_empty() && can_reuse_input {
                                use_input = form_style::secondary_button(ui, "Use as input", dark, mobile).clicked();
                            }
                            if reference::supports(tool.id) {
                                ui.add_space(8.0);
                                let style = reference::Style {ink:colors.ink,muted:colors.muted,line:colors.line,surface:colors.surface,accent:Workspace::Utilities.accent(dark),mobile};
                                session.reference.view_buttons(ui,style);
                            }
                        });
                    });
                    ui.add_space(8.0);
                    if reference::supports(tool.id) {
                        let style = reference::Style {ink:colors.ink,muted:colors.muted,line:colors.line,surface:colors.surface,accent:Workspace::Utilities.accent(dark),mobile};
                        if !session.reference.raw {
                            if let Some(text)=session.reference.show(ui,tool.id,&output.text,style,busy) {
                                ui.ctx().copy_text(text);
                                session.note=Some("Reference value copied.".into());
                            }
                            return;
                        }
                    }
                    let mut text = preview(&output.text);
                    let output_id = ui.make_persistent_id((tool.id, "output"));
                    let reveal_output = ui.input(|input| input.has_accesskit_action_request(
                        output_id, egui::accesskit::Action::ScrollIntoView));
                    let output_scroll = egui::ScrollArea::vertical().id_salt((tool.id, "output-scroll")).min_scrolled_height(if output.text.lines().count() > 8 { 160.0 } else { 100.0 }).max_height(340.0).show(ui, |ui| {
                        let response = ui.add(egui::TextEdit::multiline(&mut text).id(output_id)
                            .font(form_style::output_font(ui, tool, output)).desired_rows(output.text.lines().count().clamp(2, 8)).desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)).background_color(colors.surface))
                            .labelled_by(result_label.id);
                        input_outline(ui, &response, dark);
                    });
                    #[cfg(test)]
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique(("utility-result-clip", tool.id)), output_scroll.inner_rect.intersect(ui.clip_rect())));
                    // The inner scroll consumes the accessibility target even when its
                    // text already fits. Also reveal its bounded viewport in the outer
                    // form, so the result can be reached from below the window edge.
                    if reveal_output {
                        ui.scroll_to_rect_animation(output_scroll.inner_rect, Some(egui::Align::Center),
                            egui::style::ScrollAnimation::none());
                    }
                    if output.text.len() > PREVIEW_BYTES {
                        ui.label("Showing the first 16 KiB. Copy result and Save result include the complete output.");
                    }
                    if use_input { session.input = output.text.clone(); session.changed(); }
                } else if let Some(error) = &session.error {
                    if error_in_result {
                        utility_error_ui(ui, tool.id, error);
                    } else {
                        ui.label("Correct the input above, then run the tool again.");
                    }
                } else {
                    ui.add_space(12.0);
                    ui.horizontal_top(|ui| {
                        ui.add(crate::icons::image(if busy { "loader-circle" } else { "file-output" }, 20.0, colors.muted));
                        ui.vertical(|ui| {
                            ui.label(form_style::weighted(ui, if busy { "Preparing your result" } else { "Result will appear here" }, 14.0, true).color(colors.ink));
                            let message = if busy {
                                "Your input is being processed on this device."
                            } else if reference::supports(tool.id) {
                                "Search the local reference to see matching entries. Leave the query empty to browse all entries."
                            } else if tool.input_label.is_empty() {
                                "Adjust the options, then run the tool. Copy and Save appear here with the result."
                            } else {
                                "Enter your input, adjust any options, then run the tool. Copy and Save appear here with the result."
                            };
                            ui.add(egui::Label::new(RichText::new(message).size(12.0).color(colors.muted)).wrap());
                        });
                    });
                }
                });
    });
    (export, secure_copy)
}

fn run_label(id: &str) -> &'static str {
    if id == "html-formatter" {
        "Format HTML"
    } else if id == "html-minifier" {
        "Minify HTML"
    } else if id == "css-formatter" {
        "Format CSS"
    } else if id == "css-minifier" {
        "Minify CSS"
    } else if id == "yaml-formatter" {
        "Format YAML"
    } else if id == "yaml-json" {
        "Convert to JSON"
    } else if id == "sql-formatter" {
        "Format SQL"
    } else if id == "sql-minifier" {
        "Minify SQL"
    } else if id == "nanoid-generator" {
        "Generate IDs"
    } else if id == "regex-library" {
        "Test pattern"
    } else if id == "timestamp-converter" {
        "Convert timestamp"
    } else if id == "git-commands" {
        "Find commands"
    } else if id == "gitignore-generator" {
        "Generate .gitignore"
    } else if id == "cron-helper" {
        "Calculate next runs"
    } else if reference::supports(id) {
        "Search references"
    } else if codes::supports(id) {
        "Generate code"
    } else {
        "Run tool"
    }
}

fn sensitive_tool(tool: &Tool) -> bool {
    tool.category == "Security"
        || codes::supports(tool.id)
        || matches!(
            tool.id,
            "curl-generator" | "fetch-generator" | "axios-generator" | "httpie-generator"
        )
}

fn input_within_limits(id: &str, input_bytes: usize, parameters: &Parameters) -> bool {
    if markup_formatters::supports(id) && input_bytes > core::MAX_MARKUP_INPUT_BYTES {
        return false;
    }
    if (id == "git-commands" && input_bytes > developer::GIT_QUERY_BYTES)
        || (id == "gitignore-generator" && input_bytes > developer::CUSTOM_RULE_BYTES)
    {
        return false;
    }
    if reference::supports(id) && input_bytes > 4096 {
        return false;
    }
    if everyday_helper(id)
        && (input_bytes > 1024 || parameters.values().any(|value| value.len() > 128))
    {
        return false;
    }
    if (business_metric(id) || financial_math(id))
        && (input_bytes > 64 || parameters.values().any(|value| value.len() > 64))
    {
        return false;
    }
    if request_tool(id)
        && (input_bytes > 16 * 1024
            || parameters.values().any(|value| value.len() > 64 * 1024)
            || parameters
                .get("extra_keys")
                .is_some_and(|value| value.len() > 4096))
    {
        return false;
    }
    if text_codec(id)
        && (input_bytes > 64 * 1024 || parameters.values().any(|value| value.len() > 64))
    {
        return false;
    }
    parameters
        .values()
        .fold(input_bytes, |size, value| size.saturating_add(value.len()))
        <= input_limit(id)
}

fn input_limit(id: &str) -> usize {
    if design_generator(id) {
        4096
    } else {
        core::MAX_INPUT_BYTES
    }
}

fn input_limit_message(id: &str) -> &'static str {
    if markup_formatters::supports(id) {
        "Source must fit within 256 KiB of UTF-8 text."
    } else if id == "git-commands" {
        "Git command searches must fit within 1 KiB."
    } else if id == "gitignore-generator" {
        "Custom ignore rules must fit within 64 KiB."
    } else if reference::supports(id) {
        "Reference queries must fit within 4 KiB."
    } else if design_generator(id) {
        "Design input and options must fit within 4 KiB."
    } else if text_codec(id) {
        "Text codecs accept up to 64 KiB of input and 64 bytes per option."
    } else if business_metric(id) {
        "Business calculator options must each fit within 64 bytes. No text input is needed."
    } else if everyday_helper(id) {
        "Calculator options must each fit within 128 bytes. No text input is needed."
    } else if financial_math(id) {
        "Interest and savings options must each fit within 64 bytes. No text input is needed."
    } else if request_tool(id) {
        "Use a URL up to 16 KiB, options up to 64 KiB each and additional query keys up to 4 KiB."
    } else {
        "Input and options must fit within 1 MiB."
    }
}

fn input_editor_limit(id: &str) -> usize {
    if reference::supports(id) || matches!(id, "mesh-gradient-generator" | "css-blob-generator") {
        4096
    } else if design_generator(id) {
        64
    } else {
        PREVIEW_BYTES
    }
}

fn option_editor_limit(id: &str, kind: FieldKind) -> usize {
    if everyday_helper(id) {
        128
    } else if design_generator(id) || text_codec(id) || business_metric(id) || financial_math(id) {
        64
    } else if request_tool(id) && matches!(kind, FieldKind::Multiline) {
        64 * 1024
    } else if matches!(kind, FieldKind::Multiline) {
        PREVIEW_BYTES
    } else {
        4096
    }
}

fn design_field_visible(id: &str, key: &str, params: &Parameters) -> bool {
    match (id, key) {
        ("palette-generator", "seed" | "count") => {
            core::parameter(params, "mode", "Complementary") == "Seeded"
        }
        ("css-pattern-generator", "angle") => {
            core::parameter(params, "pattern", "Stripes") == "Stripes"
        }
        ("css-pattern-generator", "thickness") => {
            core::parameter(params, "pattern", "Stripes") != "Checkerboard"
        }
        _ => true,
    }
}

fn design_field_group(id: &str, key: &str) -> Option<&'static str> {
    match (id, key) {
        ("palette-generator", "seed") => Some("Seeded colors"),
        ("css-blob-generator", "width") => Some("Geometry"),
        ("css-blob-generator", "fill") => Some("Color"),
        ("css-pattern-generator", "background")
        | ("css-button-generator", "foreground")
        | ("neo-brutalism-generator", "border") => Some("Colors"),
        ("css-pattern-generator", "pattern") => Some("Pattern"),
        ("mesh-gradient-generator", "base") => Some("Background"),
        ("css-button-generator", "padding_x") | ("neo-brutalism-generator", "border_width") => {
            Some("Geometry")
        }
        ("glassmorphism-generator", "opacity") => Some("Effect"),
        ("glassmorphism-generator", "fallback") => Some("Fallback color"),
        ("neumorphism-generator", "mode") => Some("Lighting"),
        ("neumorphism-generator", "radius") => Some("Shape"),
        _ => None,
    }
}

fn fits_input(id: &str, session: &Session, text: &str) -> bool {
    input_within_limits(id, text.len(), &session.parameters)
}

// Reject an oversized insertion whole; never silently truncate data or secrets.
// The caller restores the pre-edit value if egui deleted a selection first.
struct BoundedText<'a> {
    text: &'a mut String,
    limit: usize,
    rejected: bool,
}

impl egui::TextBuffer for BoundedText<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<BoundedText<'static>>()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text
    }
    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        if self.text.len().saturating_add(text.len()) > self.limit {
            self.rejected = true;
            0
        } else {
            egui::TextBuffer::insert_text(self.text, text, index)
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.text, range);
    }
}

#[cfg(test)]
#[path = "utilities_tests.rs"]
mod ui_tests;

#[cfg(target_os = "android")]
fn android_import(id: &str) -> Result<Option<Event>, String> {
    let reply = polymath_android_platform::request("utility.import", serde_json::json!({}))?;
    let Some(path) = reply
        .as_array()
        .and_then(|paths| paths.first())
        .and_then(serde_json::Value::as_str)
    else {
        return Ok(None);
    };
    let path = std::path::PathBuf::from(path);
    let root = polymath_android_platform::files_dir().ok_or("Android storage is unavailable")?;
    let expected = root.join("utility-inputs");
    // Only delete files created by this bounded import operation.
    if path.parent() != Some(expected.as_path()) || path.extension().is_none_or(|ext| ext != "utf8")
    {
        return Err("Android returned an unexpected temporary input path.".into());
    }
    let result = if markup_formatters::supports(id) {
        read_input_with_limit(&path, core::MAX_MARKUP_INPUT_BYTES, true)
    } else {
        read_input(&path)
    }
    .map(Event::Imported)
    .map(Some);
    let _ = std::fs::remove_file(&path);
    result
}

#[cfg(target_os = "android")]
fn android_export(id: &str, output: &Output) -> Result<Option<Event>, String> {
    let mime = match output.extension {
        "json" => "application/json",
        "csv" => "text/csv",
        "html" => "text/html",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        _ => "text/plain",
    };
    android_export_bytes(id, output.extension, mime, output.text.as_bytes())
}

#[cfg(target_os = "android")]
fn android_export_bytes(
    id: &str,
    extension: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<Option<Event>, String> {
    let root = polymath_android_platform::files_dir().ok_or("Android storage is unavailable")?;
    let mut random = [0_u8; 8];
    getrandom::fill(&mut random).map_err(|error| error.to_string())?;
    let suffix: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = root.join("utility-exports").join(suffix);
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join(format!("{id}.{extension}"));
    let result = (|| {
        std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
        let reply = polymath_android_platform::request(
            "export",
            serde_json::json!({
                "path": path, "mime": mime,
            }),
        )?;
        Ok((reply.as_bool() == Some(true)).then_some(Event::Saved))
    })();
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&directory);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utilities_redesign_standard_workbench_keeps_result_pane_and_run_fixed_before_and_after_output()
     {
        use egui::accesskit::Role;
        use egui_kittest::{
            Harness,
            kittest::{NodeT, Queryable},
        };
        struct Fixture {
            utilities: Utilities,
            dark: bool,
        }
        impl eframe::App for Fixture {
            fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
                self.utilities.show(ui, frame, self.dark, false);
            }
        }
        for dark in [false, true] {
            let mut utilities = Utilities::default();
            utilities.select("json-formatter").unwrap();
            utilities
                .set_input(
                    r#"{"name":"Polymath","items":[1,2]}"#.into(),
                    Parameters::new(),
                )
                .unwrap();
            let mut harness = Harness::builder()
                .with_size(vec2(1500.0, 1000.0))
                .with_context_setup(crate::home_fonts::install)
                .build_eframe(move |_| Fixture { utilities, dark });
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(4);
            let region = |harness: &Harness<'_, Fixture>, kind| {
                harness
                    .ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(egui::Id::unique((kind, "json-formatter")))
                    })
                    .expect("workbench region")
            };
            let panel = region(&harness, "utility-result-panel");
            let footer = region(&harness, "utility-footer-clip");
            let run = harness
                .get_by_role_and_label(Role::Button, "Run tool")
                .rect();
            assert!(footer.contains_rect(run));
            // egui treats touching rectangle edges as an intersection. The
            // result panel and footer intentionally share the body boundary.
            assert!(
                panel.bottom() <= footer.top() + 0.5,
                "result panel must not extend into the footer: panel={panel:?}, footer={footer:?}"
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Copy result")
                    .is_none()
            );
            let input = harness.state().utilities.current_input().to_owned();
            let output = core::run("json-formatter", &input, &Parameters::new()).unwrap();
            harness
                .state_mut()
                .utilities
                .sessions
                .get_mut("json-formatter")
                .unwrap()
                .output = Some(output.clone());
            harness.run_steps(4);
            assert_eq!(region(&harness, "utility-result-panel"), panel);
            assert_eq!(region(&harness, "utility-footer-clip"), footer);
            for label in ["Copy result", "Save result"] {
                assert!(
                    panel.contains_rect(harness.get_by_role_and_label(Role::Button, label).rect())
                );
            }
            assert_eq!(harness.state().utilities.current_input(), input);
            assert_eq!(
                harness.state().utilities.sessions["json-formatter"].output,
                Some(output)
            );
            harness
                .state_mut()
                .utilities
                .set_input(r#"{"updated":true}"#.into(), Parameters::new())
                .unwrap();
            harness.run_steps(4);
            assert_eq!(region(&harness, "utility-result-panel"), panel);
            harness
                .state_mut()
                .utilities
                .sessions
                .get_mut("json-formatter")
                .unwrap()
                .error = Some("Expected a JSON object key at line 1 column 2.".into());
            harness.run_steps(4);
            assert!(panel.contains_rect(harness.get_by_label("Unable to run this tool").rect()));
            assert!(harness.query_by_label("Result will appear here").is_none());
            assert_eq!(
                harness
                    .get_by_role_and_label(Role::Button, "Run tool")
                    .rect(),
                run
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Copy result")
                    .is_none()
            );
        }
    }

    #[test]
    fn manual_rejections_are_hidden_and_cannot_replace_a_kept_draft() {
        let mut state = Utilities::default();
        state.select("json-formatter").unwrap();
        state
            .set_input(r#"{"retained":true}"#.into(), Parameters::new())
            .unwrap();
        let revision = state.sessions["json-formatter"].revision;
        let retired: Vec<_> = core::tools()
            .filter(|tool| !core::tool_scope::is_enabled(tool.id))
            .collect();
        assert_eq!(retired.len(), 220);
        assert_eq!(available_tools().count(), 67);
        assert_eq!(state.inspect()["tool_count"], 67);
        for tool in retired {
            assert_eq!(state.select(tool.id).unwrap_err(), RETIRED_TOOL_MESSAGE);
            assert!(available_tool(tool.id).is_none());
            assert!(
                !state
                    .filtered_tools()
                    .iter()
                    .any(|listed| listed.id == tool.id)
            );
        }
        assert_eq!(state.selected, Some("json-formatter"));
        assert_eq!(state.sessions.len(), 1);
        assert_eq!(state.current_input(), r#"{"retained":true}"#);
        assert_eq!(state.sessions["json-formatter"].revision, revision);
    }

    #[test]
    fn five_explicitly_kept_utilities_remain_selectable() {
        let mut state = Utilities::default();
        for id in [
            "json-formatter",
            "http-client",
            "folder-inspector",
            "hex-viewer",
            "add-days",
        ] {
            assert!(available_tools().any(|tool| tool.id == id), "{id}");
            state.select(id).unwrap();
            assert_eq!(state.selected, Some(id));
        }
    }

    #[test]
    fn restored_library_shortcuts_remove_manual_rejections() {
        let mut state = Utilities::default();
        state.restore_preferences(Preferences {
            favorites: vec!["sort-lines".into(), "json-formatter".into()],
            recent: vec!["sort-lines".into(), "add-days".into()],
            ..Default::default()
        });
        assert_eq!(state.preferences.favorites, ["json-formatter"]);
        assert_eq!(state.preferences.recent, ["add-days"]);
    }

    #[test]
    fn stale_rejected_selection_cannot_start_a_worker() {
        let mut state = Utilities::default();
        let tool = core::find("sort-lines").unwrap();
        assert!(!core::tool_scope::is_enabled(tool.id));
        state.sessions.insert(tool.id, Utilities::new_session(tool));
        state.selected = Some(tool.id);
        assert!(state.set_input("b\na".into(), Parameters::new()).is_err());
        state.start(&egui::Context::default());
        assert!(state.job.is_none());
        assert_eq!(state.notice.as_deref(), Some(RETIRED_TOOL_MESSAGE));
    }

    #[test]
    fn markup_file_import_preserves_bytes_and_rejects_invalid_or_oversized_sources() {
        struct OwnedDirectory(std::path::PathBuf);
        impl Drop for OwnedDirectory {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = OwnedDirectory(std::env::temp_dir().join(format!(
            "polymath-markup-import-{}-{stamp}",
            std::process::id()
        )));
        std::fs::create_dir(&directory.0).unwrap();
        let path = directory.0.join("synthetic.css");
        let input = "\u{feff}a { --raw: é\r\n  ; }\r\n";
        std::fs::write(&path, input.as_bytes()).unwrap();
        assert_eq!(
            read_input_with_limit(&path, core::MAX_MARKUP_INPUT_BYTES, true).unwrap(),
            input
        );
        // Existing text tools retain their documented BOM-stripping behavior.
        assert_eq!(read_input(&path).unwrap(), &input[3..]);
        assert_eq!(std::fs::read(&path).unwrap(), input.as_bytes());

        let boundary = "x".repeat(core::MAX_MARKUP_INPUT_BYTES);
        std::fs::write(&path, boundary.as_bytes()).unwrap();
        assert_eq!(
            read_input_with_limit(&path, core::MAX_MARKUP_INPUT_BYTES, true).unwrap(),
            boundary
        );
        let oversized = format!("{boundary}x");
        std::fs::write(&path, oversized.as_bytes()).unwrap();
        assert!(
            read_input_with_limit(&path, core::MAX_MARKUP_INPUT_BYTES, true)
                .unwrap_err()
                .contains("256 KiB")
        );
        assert_eq!(std::fs::read(&path).unwrap(), oversized.as_bytes());
        std::fs::write(&path, [0xff, 0xfe]).unwrap();
        assert!(
            read_input_with_limit(&path, core::MAX_MARKUP_INPUT_BYTES, true)
                .unwrap_err()
                .contains("not UTF-8")
        );
        assert!(read_input_with_limit(&directory.0, core::MAX_MARKUP_INPUT_BYTES, true).is_err());
    }

    #[test]
    fn business_metric_host_rejects_oversized_options_without_replacing_a_draft() {
        let mut state = Utilities::default();
        state.select("salary-calculator").unwrap();
        state
            .set_input(
                "".into(),
                Parameters::from([("amount".into(), "50.00".into())]),
            )
            .unwrap();
        state.sessions.get_mut("salary-calculator").unwrap().output =
            Some(Output::text("retained result"));
        let before = state.sessions["salary-calculator"].parameters.clone();
        let revision = state.sessions["salary-calculator"].revision;
        for (input, options) in [
            ("unexpected".into(), Parameters::new()),
            (" ".repeat(65), Parameters::new()),
            (
                "".into(),
                Parameters::from([("amount".into(), "1".repeat(65))]),
            ),
            (
                "".into(),
                Parameters::from([("amount".into(), "é".repeat(33))]),
            ),
        ] {
            assert!(state.set_input(input, options).is_err());
            let session = &state.sessions["salary-calculator"];
            assert!(session.input.is_empty());
            assert_eq!(session.parameters, before);
            assert_eq!(session.revision, revision);
            assert_eq!(session.output.as_ref().unwrap().text, "retained result");
        }
        let exact_limit = format!("{}1", "0".repeat(63));
        state
            .set_input(
                "".into(),
                Parameters::from([("amount".into(), exact_limit.clone())]),
            )
            .unwrap();
        assert_eq!(
            state.sessions["salary-calculator"].parameters["amount"],
            exact_limit
        );
        assert!(state.sessions["salary-calculator"].output.is_none());
        assert!(!input_within_limits(
            "salary-calculator",
            0,
            &Parameters::from([("amount".into(), "1".repeat(65))])
        ));
    }

    #[test]
    fn business_metric_forms_keep_declared_defaults_and_independent_drafts() {
        let tools = core::tools()
            .filter(|tool| business_metric(tool.id))
            .collect::<Vec<_>>();
        assert_eq!(tools.len(), 7);
        let mut state = Utilities::default();
        for tool in tools {
            state.select(tool.id).unwrap();
            assert!(tool.input_label.is_empty());
            assert!(state.current_input().is_empty());
            let session = &state.sessions[tool.id];
            assert_eq!(session.parameters.len(), tool.fields.len());
            for field in tool.fields {
                assert_eq!(session.parameters[field.key], field.default);
                assert_eq!(option_editor_limit(tool.id, field.kind), 64);
            }
            assert!(!session.unsaved);
        }
        state.select("salary-calculator").unwrap();
        state
            .set_input(
                "".into(),
                Parameters::from([
                    ("basis".into(), "Annual".into()),
                    ("amount".into(), "60000.00".into()),
                ]),
            )
            .unwrap();
        state.sessions.get_mut("salary-calculator").unwrap().output =
            Some(Output::text("salary result"));
        state.select("roi-calculator").unwrap();
        state
            .set_input(
                "".into(),
                Parameters::from([("cost".into(), "200.00".into())]),
            )
            .unwrap();
        state.reset("roi-calculator").unwrap();
        state.select("salary-calculator").unwrap();
        assert_eq!(
            state.sessions["salary-calculator"].parameters["basis"],
            "Annual"
        );
        assert_eq!(
            state.sessions["salary-calculator"].parameters["amount"],
            "60000.00"
        );
        assert_eq!(
            state.sessions["salary-calculator"]
                .output
                .as_ref()
                .unwrap()
                .text,
            "salary result"
        );
        assert!(state.sessions["salary-calculator"].unsaved);
    }

    #[test]
    fn text_codec_forms_register_six_valid_clean_defaults_and_bounded_fields() {
        let codecs = core::tools()
            .filter(|tool| text_codec(tool.id))
            .collect::<Vec<_>>();
        assert_eq!(codecs.len(), 6);
        let mut state = Utilities::default();
        for tool in codecs {
            assert_eq!(tool.category, "Developer");
            state.select(tool.id).unwrap();
            let session = &state.sessions[tool.id];
            assert!(session.input.is_empty());
            assert!(!session.has_input_work(tool));
            assert!(!session.unsaved);
            assert_eq!(
                core::run(tool.id, &session.input, &session.parameters).unwrap(),
                Output::text("")
            );
            assert_eq!(input_editor_limit(tool.id), PREVIEW_BYTES);
            if tool.id == "rot13" {
                assert!(tool.fields.is_empty());
            } else {
                assert_eq!(tool.fields.len(), 1);
                assert_eq!(session.parameters["direction"], "Encode");
                assert_eq!(option_editor_limit(tool.id, tool.fields[0].kind), 64);
            }
        }
    }

    #[test]
    fn text_codec_host_limits_preserve_previous_input_options_and_output() {
        let mut state = Utilities::default();
        state.select("binary-converter").unwrap();
        state.set_input("é".into(), Parameters::new()).unwrap();
        state.sessions.get_mut("binary-converter").unwrap().output =
            Some(Output::text("11000011 10101001"));
        let before = state.sessions["binary-converter"].revision;
        for (input, options) in [
            ("a".repeat(64 * 1024 + 1), Parameters::new()),
            ("é".repeat(32 * 1024 + 1), Parameters::new()),
            (
                "replacement".into(),
                Parameters::from([("direction".into(), "x".repeat(65))]),
            ),
        ] {
            assert!(state.set_input(input, options).is_err());
            let session = &state.sessions["binary-converter"];
            assert_eq!(session.input, "é");
            assert_eq!(session.parameters["direction"], "Encode");
            assert_eq!(session.revision, before);
            assert_eq!(session.output.as_ref().unwrap().text, "11000011 10101001");
        }
        let session = &state.sessions["binary-converter"];
        assert!(fits_input(
            "binary-converter",
            session,
            &"x".repeat(64 * 1024)
        ));
        assert!(!fits_input(
            "binary-converter",
            session,
            &"x".repeat(64 * 1024 + 1)
        ));
        assert!(fits_input("uppercase", session, &"x".repeat(64 * 1024 + 1)));
        // Primary limit excludes the small Direction option, matching the core API.
        state
            .set_input("x".repeat(64 * 1024), Parameters::new())
            .unwrap();
        assert!(state.sessions["binary-converter"].output.is_none());
        state.reset("binary-converter").unwrap();
        assert!(state.current_input().is_empty());
        assert!(!state.sessions["binary-converter"].unsaved);
    }

    #[test]
    fn unicode_related_inspector_preserves_existing_drafts_and_results() {
        let mut state = Utilities::default();
        state.select("unicode-inspector").unwrap();
        state
            .set_input("e\u{301}".into(), Parameters::new())
            .unwrap();
        state.select("unicode-converter").unwrap();
        state.set_input("A🌍".into(), Parameters::new()).unwrap();
        state.sessions.get_mut("unicode-converter").unwrap().output =
            Some(Output::text(r"\u0041\ud83c\udf0d"));
        state.select("unicode-inspector").unwrap();
        assert_eq!(state.current_input(), "e\u{301}");
        state.select("unicode-converter").unwrap();
        assert_eq!(state.current_input(), "A🌍");
        assert_eq!(
            state.sessions["unicode-converter"]
                .output
                .as_ref()
                .unwrap()
                .text,
            r"\u0041\ud83c\udf0d"
        );
    }

    #[test]
    fn design_defaults_are_runnable_clean_and_reset_without_losing_other_work() {
        let mut state = Utilities::default();
        let tools = core::tools()
            .filter(|tool| design_generator(tool.id))
            .collect::<Vec<_>>();
        assert_eq!(tools.len(), 8);
        for tool in tools {
            state.select(tool.id).unwrap();
            let session = &state.sessions[tool.id];
            assert_eq!(session.input, tool.input_hint);
            assert!(!session.has_input_work(tool));
            assert!(!session.unsaved);
            assert!(core::run(tool.id, &session.input, &session.parameters).is_ok());
        }
        state.select("palette-generator").unwrap();
        state
            .set_input("#123456".into(), Parameters::new())
            .unwrap();
        assert!(
            state.sessions["palette-generator"]
                .has_input_work(core::find("palette-generator").unwrap())
        );
        state.select("css-button-generator").unwrap();
        state
            .set_input("#654321".into(), Parameters::new())
            .unwrap();
        state.reset("palette-generator").unwrap();
        assert_eq!(state.sessions["palette-generator"].input, "#336699");
        assert!(!state.sessions["palette-generator"].unsaved);
        assert_eq!(state.sessions["css-button-generator"].input, "#654321");
        assert!(state.sessions["css-button-generator"].unsaved);
    }

    #[test]
    fn design_active_options_change_visibility_without_erasing_values() {
        let mut options = Parameters::from([
            ("mode".into(), "Complementary".into()),
            ("seed".into(), "18446744073709551615".into()),
        ]);
        assert!(!design_field_visible("palette-generator", "seed", &options));
        assert!(!design_field_visible(
            "palette-generator",
            "count",
            &options
        ));
        options.insert("mode".into(), "Seeded".into());
        assert!(design_field_visible("palette-generator", "seed", &options));
        assert_eq!(options["seed"], "18446744073709551615");
        for (pattern, angle, thickness) in [
            ("Stripes", true, true),
            ("Dots", false, true),
            ("Checkerboard", false, false),
        ] {
            options.insert("pattern".into(), pattern.into());
            assert_eq!(
                design_field_visible("css-pattern-generator", "angle", &options),
                angle
            );
            assert_eq!(
                design_field_visible("css-pattern-generator", "thickness", &options),
                thickness
            );
        }
        assert!(design_field_visible(
            "gradient-generator",
            "angle",
            &options
        ));
    }

    #[test]
    fn design_host_limits_reject_whole_changes_and_keep_the_last_result() {
        let mut state = Utilities::default();
        state.select("palette-generator").unwrap();
        let session = state.sessions.get_mut("palette-generator").unwrap();
        session.output =
            Some(core::run("palette-generator", &session.input, &session.parameters).unwrap());
        let input = session.input.clone();
        let parameters = session.parameters.clone();
        let output = session.output.clone();
        let revision = session.revision;
        for (text, options) in [
            ("x".repeat(4097), Parameters::new()),
            (
                "#fff".into(),
                Parameters::from([("seed".into(), "1".repeat(65))]),
            ),
            ("é".repeat(2048), Parameters::new()),
        ] {
            assert!(state.set_input(text, options).is_err());
            let session = &state.sessions["palette-generator"];
            assert_eq!(session.input, input);
            assert_eq!(session.parameters, parameters);
            assert_eq!(session.output, output);
            assert_eq!(session.revision, revision);
        }
        let session = &state.sessions["palette-generator"];
        assert!(!fits_input("palette-generator", session, &"a".repeat(4096)));
        assert!(fits_input("uppercase", session, &"a".repeat(4096)));
        state.set_input("#123".into(), Parameters::new()).unwrap();
        assert!(state.sessions["palette-generator"].output.is_none());
        assert_ne!(state.sessions["palette-generator"].revision, revision);
    }

    #[test]
    fn design_form_uses_compact_color_input_and_reveals_seed_controls_only_when_active() {
        use egui::accesskit::Role;
        use egui_kittest::{
            Harness,
            kittest::{NodeT, Queryable},
        };
        struct Fixture(Utilities);
        impl eframe::App for Fixture {
            fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
                self.0.show(ui, frame, false, false);
            }
        }
        let mut state = Utilities::default();
        state.select("palette-generator").unwrap();
        let mut harness = Harness::builder()
            .with_size(vec2(960.0, 760.0))
            .build_eframe(move |_| Fixture(state));
        harness.run_steps(3);
        let input = harness.get_by_role_and_label(Role::TextInput, "Base HEX color");
        assert!(input.rect().height() <= 48.0);
        assert!(
            harness
                .query_by_role_and_label(Role::MultilineTextInput, "Base HEX color")
                .is_none()
        );
        let label = core::find("palette-generator")
            .unwrap()
            .fields
            .iter()
            .find(|field| field.key == "seed")
            .unwrap()
            .label;
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, label)
                .is_none()
        );
        harness
            .state_mut()
            .0
            .set_input(
                "#336699".into(),
                Parameters::from([("mode".into(), "Seeded".into())]),
            )
            .unwrap();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, label)
                .is_some()
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Import text file")
                .is_none()
        );
    }

    #[test]
    fn design_preview_cache_reuses_document_and_hides_stale_or_closed_results() {
        let tool = core::find("css-button-generator").unwrap();
        let mut state = Utilities::default();
        state.select(tool.id).unwrap();
        let session = state.sessions.get_mut(tool.id).unwrap();
        session.output = Some(core::run(tool.id, &session.input, &session.parameters).unwrap());
        state.prepare_design_cache(tool, 640.0, false);
        state.design_preview_visible = true;
        let document = state.preview_state_mut().unwrap().document.clone().unwrap();
        let key = state.preview_key().unwrap().to_owned();
        state.prepare_design_cache(tool, 640.0, false);
        assert!(Arc::ptr_eq(
            &document,
            state
                .preview_state_mut()
                .unwrap()
                .document
                .as_ref()
                .unwrap()
        ));
        assert_eq!(state.preview_key(), Some(key.as_str()));
        state.prepare_design_cache(tool, 480.0, false);
        assert!(!Arc::ptr_eq(
            &document,
            state
                .preview_state_mut()
                .unwrap()
                .document
                .as_ref()
                .unwrap()
        ));
        let resized = state.preview_state_mut().unwrap().document.clone().unwrap();
        state.prepare_design_cache(tool, 480.0, true);
        assert!(!Arc::ptr_eq(
            &resized,
            state
                .preview_state_mut()
                .unwrap()
                .document
                .as_ref()
                .unwrap()
        ));
        state.design_view = DesignView::Code;
        assert!(state.preview_key().is_none());
        assert!(state.preview_state_mut().is_none());
        state.design_view = DesignView::Preview;
        // Direct form edits must invalidate ownership even before the next render.
        state.sessions.get_mut(tool.id).unwrap().changed();
        assert!(state.preview_key().is_none());
        assert!(state.preview_state_mut().is_none());
        state.reset(tool.id).unwrap();
        assert!(state.design_cache.is_none());
        assert!(state.preview_key().is_none());
    }

    #[test]
    fn button_contrast_feedback_reuses_checker_without_changing_css() {
        let parameters = Parameters::from([
            ("foreground".into(), "#ffffff".into()),
            ("hover".into(), "#000000".into()),
        ]);
        let before = core::run("css-button-generator", "#ffffff", &parameters).unwrap();
        let feedback = button_contrast_feedback("#ffffff", &parameters).unwrap();
        assert!(feedback[0].contains("1.0000:1"));
        assert!(feedback[0].contains("AA normal text (4.5:1): Fail"));
        assert!(feedback[1].contains("21.0000:1"));
        assert!(feedback[1].contains("AA normal text (4.5:1): Pass"));
        assert_eq!(
            before,
            core::run("css-button-generator", "#ffffff", &parameters).unwrap()
        );
        assert!(button_contrast_feedback("red;url(x)", &parameters).is_err());
    }

    #[test]
    fn palette_contrast_follow_up_preserves_both_tools_work() {
        let mut state = Utilities::default();
        state.select("contrast-checker").unwrap();
        state
            .set_input(
                "#123456".into(),
                Parameters::from([("background".into(), "#abcdef".into())]),
            )
            .unwrap();
        state.sessions.get_mut("contrast-checker").unwrap().output =
            Some(Output::text("existing result"));
        state.select("palette-generator").unwrap();
        state
            .set_input("#336699".into(), Parameters::new())
            .unwrap();
        let palette = state.sessions.get_mut("palette-generator").unwrap();
        palette.output =
            Some(core::run("palette-generator", &palette.input, &palette.parameters).unwrap());
        let output = palette.output.clone();
        let revision = palette.revision;
        state.select("contrast-checker").unwrap();
        assert_eq!(state.current_input(), "#123456");
        assert_eq!(
            state.sessions["contrast-checker"]
                .output
                .as_ref()
                .unwrap()
                .text,
            "existing result"
        );
        state.select("palette-generator").unwrap();
        assert_eq!(state.current_input(), "#336699");
        assert_eq!(state.sessions["palette-generator"].output, output);
        assert_eq!(state.sessions["palette-generator"].revision, revision);
    }

    #[test]
    fn switching_tools_preserves_unsaved_input_without_persisting_it() {
        let ids: Vec<_> = core::tools().take(2).map(|t| t.id).collect();
        let mut state = Utilities::default();
        state.select(ids[0]).unwrap();
        state
            .set_input("private scratch text".into(), Parameters::new())
            .unwrap();
        state.select(ids[1]).unwrap();
        state.back();
        state.select(ids[0]).unwrap();
        assert_eq!(state.sessions[ids[0]].input, "private scratch text");
        assert!(state.has_unsaved_work());
        assert!(
            !serde_json::to_string(&state.preferences)
                .unwrap()
                .contains("private scratch")
        );
    }

    #[test]
    fn session_limit_never_evicts_unsaved_work() {
        let ids: Vec<_> = core::tools().take(MAX_SESSIONS + 1).map(|t| t.id).collect();
        let mut state = Utilities::default();
        for id in &ids[..MAX_SESSIONS] {
            state.select(id).unwrap();
            state.set_input(id.to_string(), Parameters::new()).unwrap();
        }
        assert!(state.select(ids[MAX_SESSIONS]).is_err());
        assert_eq!(state.sessions.len(), MAX_SESSIONS);
        for id in &ids[..MAX_SESSIONS] {
            assert_eq!(&state.sessions[id].input, id);
        }
    }
    #[test]
    fn explicit_reset_preserves_other_drafts_and_refuses_running_work() {
        let ids: Vec<_> = core::tools()
            .take(MAX_SESSIONS + 1)
            .map(|tool| tool.id)
            .collect();
        let mut state = Utilities::default();
        for id in &ids[..MAX_SESSIONS] {
            state.select(id).unwrap();
            state.set_input(id.to_string(), Parameters::new()).unwrap();
        }
        let (_sender, receiver) = mpsc::channel();
        state.job = Some(Job {
            tool: ids[0],
            revision: 0,
            receiver,
        });
        assert!(state.reset(ids[0]).is_err());
        assert_eq!(state.sessions[ids[0]].input, ids[0]);
        state.job = None;
        let selected = state.selected;
        state.reset(ids[0]).unwrap();
        assert_eq!(state.selected, selected);
        assert!(state.sessions[ids[0]].input.is_empty());
        assert!(!state.sessions[ids[0]].unsaved);
        for id in &ids[1..MAX_SESSIONS] {
            assert_eq!(state.sessions[id].input, *id);
        }
        assert!(state.reset("missing-utility").is_err());
        assert!(state.reset(ids[MAX_SESSIONS]).is_err());
        state.select(ids[MAX_SESSIONS]).unwrap();
        assert_eq!(state.sessions.len(), MAX_SESSIONS);
    }
}
