//! Explicit local text assistance. The platform helper receives text on stdin
//! only after the user presses Generate.

use crate::{Polymath, Workspace};
use egui::{Color32, RichText, vec2};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

const MAX_INPUT_CHARS: usize = 6_000;
const MAX_INSTRUCTION_CHARS: usize = 1_024;
const MAX_REPLY_BYTES: u64 = 128 * 1024;

fn helper_path() -> Option<PathBuf> {
    let use_override = cfg!(target_os = "windows")
        || std::env::var_os("POLYMATH_NO_PREFS").is_some()
        || cfg!(debug_assertions);
    if use_override && let Some(path) = std::env::var_os("POLYMATH_AI_HELPER").map(PathBuf::from) {
        return path.is_file().then_some(path);
    }
    #[cfg(target_os = "windows")]
    if let Some(path) = std::env::var_os("POLYMATH_WINDOWS_HELPER_DIR")
        .map(PathBuf::from)
        .map(|directory| directory.join("PolymathWindowsAI.exe"))
        .filter(|path| path.is_file())
    {
        return Some(path);
    }
    let helper = if cfg!(target_os = "windows") {
        "PolymathWindowsAI.exe"
    } else {
        "PolymathAI"
    };
    std::env::current_exe()
        .ok()
        .map(|path| path.with_file_name(helper))
        .filter(|path| path.is_file())
}

#[cfg(target_os = "windows")]
fn windows_runtime() -> Option<PathBuf> {
    let runtime = match std::env::var_os("POLYMATH_AI_RUNTIME") {
        Some(path) => PathBuf::from(path),
        None => std::env::current_exe().ok()?.parent()?.join("ai"),
    };
    (runtime.join("bin/llama-completion.exe").is_file()
        && runtime.join("models/Qwen3-1.7B-Q4_K_M.gguf").is_file())
    .then_some(runtime)
}

pub(crate) fn available_in_ui() -> bool {
    #[cfg(target_os = "windows")]
    {
        helper_path().is_some() && windows_runtime().is_some()
    }
    #[cfg(not(target_os = "windows"))]
    {
        cfg!(target_os = "macos")
    }
}

pub(crate) struct AiAssistant {
    pub(crate) visible: bool,
    input: String,
    instruction: String,
    output: String,
    notice: String,
    receiver: Option<Receiver<Result<String, String>>>,
    cancel: Arc<AtomicBool>,
}

impl Default for AiAssistant {
    fn default() -> Self {
        Self {
            visible: false,
            input: String::new(),
            instruction: "Summarize this text in clear, concise language.".into(),
            output: String::new(),
            notice: String::new(),
            receiver: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl AiAssistant {
    pub(crate) fn inspect(&self) -> Value {
        json!({
            "visible": self.visible,
            "model": "system",
            "busy": self.busy(),
            "instruction": self.instruction,
            "inputChars": self.input.chars().count(),
            "output": self.output,
            "notice": self.notice,
            "pccAvailable": false,
        })
    }

    pub(crate) fn set_request(&mut self, text: &str, instruction: &str) {
        if self.busy() {
            self.stop();
        }
        self.input = text.to_owned();
        self.instruction = instruction.to_owned();
        self.output.clear();
        self.notice.clear();
    }

    pub(crate) fn close(&mut self) {
        if self.busy() {
            self.stop();
        }
        self.visible = false;
    }

    fn prepare(&mut self, input: String, workspace: Workspace) {
        if self.busy() {
            self.stop();
        }
        self.visible = true;
        self.input = input;
        self.output.clear();
        self.notice.clear();
        self.instruction = if workspace == Workspace::Writer {
            "Improve clarity while preserving the meaning and tone.".into()
        } else {
            "Summarize this text in clear, concise language.".into()
        };
    }

    fn busy(&self) -> bool {
        self.receiver.is_some()
    }

    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(output)) => {
                self.output = output;
                self.notice.clear();
                self.receiver = None;
                ctx.request_repaint();
            }
            Ok(Err(error)) => {
                self.notice = error;
                self.receiver = None;
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.notice = "The local model stopped without a response.".into();
                self.receiver = None;
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
        }
    }

    pub(crate) fn start(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let input = self.input.trim();
        if input.is_empty() {
            self.notice = "Select or paste some text first.".into();
            return;
        }
        if input.chars().count() > MAX_INPUT_CHARS {
            self.notice = format!(
                "Keep the text under {MAX_INPUT_CHARS} characters for the on-device model."
            );
            return;
        }
        if cfg!(target_os = "windows")
            && self.instruction.trim().chars().count() > MAX_INSTRUCTION_CHARS
        {
            self.notice = format!("Keep the instruction under {MAX_INSTRUCTION_CHARS} characters.");
            return;
        }
        let Some(helper) = helper_path() else {
            self.notice = "The local model helper is missing from this installation.".into();
            return;
        };
        let payload = json!({"model":"system","instruction":self.instruction.trim(),"text":input});
        let (sender, receiver) = mpsc::channel();
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&self.cancel);
        match std::thread::Builder::new()
            .name("polymath-local-model".into())
            .spawn(move || {
                let result = run_helper(&helper, payload, cancel);
                let _ = sender.send(result);
            }) {
            Ok(_) => {
                self.output.clear();
                self.notice = if cfg!(target_os = "macos") {
                    "Generating on this Mac…"
                } else {
                    "Generating on this device…"
                }
                .into();
                self.receiver = Some(receiver);
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            Err(error) => self.notice = format!("Could not start the local model: {error}"),
        }
    }

    pub(crate) fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.receiver = None;
        self.notice = "Generation stopped.".into();
    }
}

impl Drop for AiAssistant {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[cfg(target_os = "windows")]
struct PromptDirectory(PathBuf);

#[cfg(target_os = "windows")]
impl PromptDirectory {
    fn create() -> Result<Self, String> {
        let parent = crate::platform_paths::data_dir()
            .ok_or("Windows application storage is unavailable.")?
            .join("ai-work");
        std::fs::create_dir_all(&parent).map_err(|error| error.to_string())?;
        let mut random = [0u8; 8];
        getrandom::fill(&mut random).map_err(|error| error.to_string())?;
        let directory = parent.join(format!(
            "request-{}-{:016x}",
            std::process::id(),
            u64::from_le_bytes(random)
        ));
        std::fs::create_dir(&directory).map_err(|error| error.to_string())?;
        Ok(Self(directory))
    }
}

#[cfg(target_os = "windows")]
impl Drop for PromptDirectory {
    fn drop(&mut self) {
        let prompt = self.0.join("prompt.txt");
        // A cancelled helper closes its job before the inference process exits.
        // Its file handle can briefly outlive the helper's exit status.
        for _ in 0..10 {
            match std::fs::remove_file(&prompt) {
                Err(error) if error.raw_os_error() == Some(32) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                _ => break,
            }
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

fn run_helper(helper: &Path, payload: Value, cancel: Arc<AtomicBool>) -> Result<String, String> {
    let mut command = Command::new(helper);
    #[cfg(target_os = "windows")]
    let directory = PromptDirectory::create()?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let runtime = windows_runtime().ok_or("The pinned local model or runtime is missing.")?;
        command
            .creation_flags(CREATE_NO_WINDOW)
            .env("POLYMATH_AI_RUNTIME", runtime)
            .env("POLYMATH_AI_WORK_DIR", &directory.0)
            .env("POLYMATH_AI_PARENT_PID", std::process::id().to_string());
    }
    let data = serde_json::to_vec(&payload).map_err(|error| error.to_string())?;
    let mut child = command
        .arg("--respond")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not start the local model: {error}"))?;
    if let Some(mut stdin) = child.stdin.take()
        && let Err(error) = stdin.write_all(&data)
    {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("Could not send text to the local model: {error}"));
    }
    let reader = child.stdout.take().map(|output| {
        std::thread::spawn(move || {
            let mut result = Vec::new();
            output.take(MAX_REPLY_BYTES + 1).read_to_end(&mut result)?;
            Ok::<_, std::io::Error>(result)
        })
    });
    let started = Instant::now();
    let status = loop {
        if cancel.load(Ordering::Relaxed) || started.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Generation stopped or timed out.".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Could not wait for the local model: {error}"));
            }
        }
    };
    let data = reader
        .ok_or("The local model did not open its response channel.")?
        .join()
        .map_err(|_| "Could not read the model response.")?
        .map_err(|error| format!("Could not read the model response: {error}"))?;
    if data.len() as u64 > MAX_REPLY_BYTES {
        return Err("The local model response exceeded its size limit.".into());
    }
    let reply: Value = serde_json::from_slice(&data)
        .map_err(|_| "The local model returned an unreadable response.".to_owned())?;
    if !status.success() || reply["ok"] != true {
        return Err(reply["error"]
            .as_str()
            .unwrap_or("The local model could not complete the request.")
            .to_owned());
    }
    reply["content"]
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "The local model returned an empty response.".into())
}

impl Polymath {
    pub(crate) fn insert_ai_in_writer(&mut self) -> Result<(), String> {
        if self.active != Workspace::Writer {
            return Err("Open Writer to insert the result.".into());
        }
        if self.ai.output.trim().is_empty() {
            return Err("Generate a result before inserting it.".into());
        }
        self.writer
            .run("text.insert", json!({"text":self.ai.output}))
            .map(|_| ())
    }

    pub(crate) fn open_ai(&mut self) {
        let source_truncated = self
            .source
            .as_ref()
            .is_some_and(|source| source.text.chars().count() > MAX_INPUT_CHARS);
        let pdf_text = self
            .reader
            .active
            .and_then(|index| self.reader.views.get(index))
            .and_then(|view| view.selected_text())
            .filter(|text| !text.trim().is_empty());
        let secondary_pdf_text =
            self.reader_secondary_tab
                .and_then(|tab| match tab {
                    crate::reader_tabs::TabId::Pdf(id) => Some(id),
                    crate::reader_tabs::TabId::Preview(_)
                    | crate::reader_tabs::TabId::Restored(_) => None,
                })
                .and_then(|id| self.reader.views.iter().find(|view| view.id == id))
                .and_then(|view| view.selected_text())
                .filter(|text| !text.trim().is_empty());
        let selected = match self.active {
            Workspace::Writer => self.writer.session.selected_text(),
            Workspace::Reader => {
                if let Some(source) = &self.source {
                    source.text.chars().take(MAX_INPUT_CHARS).collect()
                } else {
                    pdf_text.or(secondary_pdf_text).unwrap_or_default()
                }
            }
            Workspace::Tools => pdf_text.unwrap_or_default(),
            _ => String::new(),
        };
        self.ai.prepare(selected, self.active);
        if source_truncated && self.active == Workspace::Reader {
            self.ai.notice = format!(
                "Loaded the first {MAX_INPUT_CHARS} characters of this source file. Edit the text to focus the request."
            );
        }
    }

    pub(crate) fn ai_window(&mut self, ctx: &egui::Context) {
        if !self.ai.visible {
            return;
        }
        let mut close_clicked = false;
        let chrome = crate::ui_kit::chrome(self.dark);
        let accent = Workspace::Reader.accent(self.dark);
        egui::Window::new("Ask Polymath")
            .id(egui::Id::new("polymath-ai"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .resizable(true)
            .default_size(vec2(540.0, 520.0))
            .min_width(460.0)
            .max_width(620.0)
            .max_height((ctx.content_rect().height() - 64.0).max(300.0))
            .frame(
                egui::Frame::window(&ctx.style_of(if self.dark { egui::Theme::Dark } else { egui::Theme::Light }))
                    .fill(chrome.canvas)
                    .stroke(egui::Stroke::new(1.0, chrome.line))
                    .corner_radius(12)
                    .inner_margin(0),
            )
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(chrome.ink);
                ui.style_mut().spacing.item_spacing = vec2(8.0, 10.0);
                egui::Frame::new().fill(chrome.surface).inner_margin(egui::Margin::symmetric(18, 12)).show(ui, |ui| {
                        ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(crate::icons::image("sparkles", 19.0, accent));
                        ui.label(RichText::new("Ask Polymath").size(17.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::image(crate::icons::image("x", 16.0, chrome.muted)).frame(false))
                                .on_hover_text("Close")
                                .clicked() {
                                close_clicked = true;
                            }
                        });
                    });
                });
                ui.add(egui::Separator::default().spacing(0.0));
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 150.0).max(260.0)).show(ui, |ui| {
                    ui.set_min_width(505.0);
                    ui.add_space(8.0);
                    egui::Frame::new().fill(chrome.surface).stroke(egui::Stroke::new(1.0, chrome.line))
                        .corner_radius(9).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(crate::icons::image("sparkles", 16.0, accent));
                            ui.label(RichText::new(if cfg!(target_os = "macos") { "On this Mac" } else { "Local model" }).size(12.0).strong());
                            ui.label(RichText::new("· Your text stays here").size(11.5).color(chrome.muted));
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (label, instruction) in [
                            ("Summarize", "Summarize this text in clear, concise language."),
                            ("Explain", "Explain this text in plain language, preserving important details."),
                            ("Rewrite", "Improve clarity while preserving the meaning and tone."),
                        ] {
                            if ui.add(egui::Button::new(label).selected(self.ai.instruction == instruction)
                                .corner_radius(7)).clicked() {
                                self.ai.instruction = instruction.into();
                            }
                        }
                    });
                    ui.label(RichText::new("Instruction").size(12.0).strong());
                    ui.add(egui::TextEdit::singleline(&mut self.ai.instruction).desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Text to use").size(12.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} / {MAX_INPUT_CHARS}", self.ai.input.chars().count())).small().color(chrome.muted));
                        });
                    });
                    ui.add(egui::TextEdit::multiline(&mut self.ai.input).desired_rows(6).desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        let generate = egui::Button::new(RichText::new("Generate").color(if self.dark { Color32::BLACK } else { Color32::WHITE }))
                            .fill(accent).corner_radius(7).min_size(vec2(110.0, 32.0));
                        if ui.add_enabled(!self.ai.busy(), generate).clicked() {
                            self.ai.start(ctx);
                        }
                        if self.ai.busy() && ui.button("Stop").clicked() {
                            self.ai.stop();
                        }
                    });
                    if !self.ai.notice.is_empty() {
                        ui.label(RichText::new(&self.ai.notice).size(11.5).color(if self.ai.busy() { chrome.muted } else { chrome.ink }));
                    }
                    if !self.ai.output.is_empty() {
                        ui.add_space(4.0);
                        ui.separator();
                        ui.label(RichText::new("RESULT").size(10.0).strong().color(accent));
                        ui.add(egui::TextEdit::multiline(&mut self.ai.output).desired_rows(4).desired_width(f32::INFINITY).interactive(false));
                        ui.horizontal(|ui| {
                            if ui.button("Copy result").clicked() {
                                ctx.copy_text(self.ai.output.clone());
                            }
                            if self.active == Workspace::Writer && ui.button("Insert into Writer").clicked() {
                                match self.insert_ai_in_writer() {
                                    Ok(()) => self.ai.notice = "Inserted into Writer. Review before saving.".into(),
                                    Err(error) => self.ai.notice = error,
                                }
                            }
                        });
                    }
                });
            });
        if close_clicked {
            self.ai.close();
        }
    }
}
