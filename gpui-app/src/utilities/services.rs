//! Explicit local native services. Merely constructing this panel starts no model,
//! recorder, speech playback or listener; operations require their own user action.
pub mod global_dictation;
pub mod voice;
pub mod voicebox;
use crate::{
    components::{self, ButtonVariant},
    editors::input::TextInput,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{ClipboardItem, Context, Entity, Render, Window, div, prelude::*};
use std::{
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// Sent only when transcription finishes. The host must verify the retained
/// document/focus target before inserting; switching tabs must not retarget it.
pub struct Dictated {
    pub text: String,
    pub document: u64,
    pub focus: Option<u64>,
}
pub struct Generated {
    pub text: String,
}
pub struct PreferencesChanged {
    pub voice: String,
    pub rate_wpm: u32,
    pub language: String,
}
/// The host resolves the currently open PDF and page when the user clicks.
pub struct ReadPdf;
pub struct GlobalPreferencesChanged {
    pub enabled: bool,
    pub shortcut: String,
}
impl gpui::EventEmitter<Dictated> for ServicesView {}
impl gpui::EventEmitter<Generated> for ServicesView {}
impl gpui::EventEmitter<PreferencesChanged> for ServicesView {}
impl gpui::EventEmitter<ReadPdf> for ServicesView {}
impl gpui::EventEmitter<GlobalPreferencesChanged> for ServicesView {}

pub struct ServicesView {
    pub voice: voice::Voice,
    pub global_dictation: global_dictation::GlobalDictation,
    dark: bool,
    text: Entity<TextInput>,
    instruction: Entity<TextInput>,
    clone_name: Entity<TextInput>,
    output: String,
    notice: String,
    generating: bool,
    generation: u64,
    cancel: Arc<AtomicBool>,
    target: (u64, Option<u64>),
    voice_menu: bool,
    language_menu: bool,
    pace_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    read_pdf_available: bool,
    shortcut_menu: bool,
}
impl ServicesView {
    pub fn new(dark: bool, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| TextInput::new("", dark, cx));
        let instruction = cx
            .new(|cx| TextInput::new("Summarize this text in clear, concise language.", dark, cx));
        let clone_name = cx.new(|cx| TextInput::new("My voice", dark, cx));
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(Duration::from_millis(100)).await;
                if this
                    .update(cx, |this, cx| {
                        let busy = this.voice.busy() || this.voice.voicebox.busy;
                        let old_status = this.global_dictation.status.clone();
                        if let Some(result) = this.global_dictation.poll() {
                            this.voice.last_transcript = result.text;
                            this.voice.notice = if result.pasted {
                                "Global dictation inserted in the focused app."
                            } else {
                                "Global dictation copied to the clipboard. Paste it where you want it."
                            }.into();
                            cx.notify();
                        }
                        this.global_dictation.sync_language(&this.voice.language);
                        this.voice.voicebox.poll();
                        if let Some(result) = this.voice.poll() {
                            this.text
                                .update(cx, |input, cx| input.set_text(&result.text, cx));
                            cx.emit(Dictated {
                                text: result.text,
                                document: result.workspace,
                                focus: result.focus,
                            });
                        }
                        if busy || old_status != this.global_dictation.status {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            voice: voice::Voice::default(),
            global_dictation: global_dictation::GlobalDictation::default(),
            dark,
            text,
            instruction,
            clone_name,
            output: String::new(),
            notice: String::new(),
            generating: false,
            generation: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            target: (0, None),
            voice_menu: false,
            language_menu: false,
            pace_bounds: Default::default(),
            read_pdf_available: false,
            shortcut_menu: false,
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            self.text.update(cx, |input, cx| input.set_dark(dark, cx));
            self.instruction
                .update(cx, |input, cx| input.set_dark(dark, cx));
            self.clone_name
                .update(cx, |input, cx| input.set_dark(dark, cx));
            cx.notify();
        }
    }
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.text.update(cx, |input, cx| input.set_text(text, cx));
        cx.notify();
    }
    pub fn set_target(&mut self, document: u64, focus: Option<u64>) {
        self.target = (document, focus);
    }
    pub fn set_pdf_available(&mut self, available: bool, cx: &mut Context<Self>) {
        if self.read_pdf_available != available {
            self.read_pdf_available = available;
            cx.notify();
        }
    }
    fn preferences_changed(&self, cx: &mut Context<Self>) {
        cx.emit(PreferencesChanged {
            voice: self.voice.voice.clone(),
            rate_wpm: self.voice.rate_wpm,
            language: self.voice.language.clone(),
        });
        cx.notify();
    }
    pub fn read_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.voice
            .narration
            .start_text(text, &self.voice.voice, self.voice.rate_wpm);
        cx.notify();
    }
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.voice.narration.stop();
        self.voice.cancel_dictation();
        self.cancel.store(true, Ordering::Relaxed);
        self.generation = self.generation.saturating_add(1);
        self.generating = false;
        cx.notify();
    }
    pub fn shutdown(&mut self, cx: &mut Context<Self>) {
        self.stop(cx);
        self.global_dictation.shutdown();
    }
    fn global_preferences_changed(&self, cx: &mut Context<Self>) {
        cx.emit(GlobalPreferencesChanged {
            enabled: self.global_dictation.enabled,
            shortcut: self.global_dictation.shortcut.clone(),
        });
        cx.notify();
    }
    fn generate(&mut self, cx: &mut Context<Self>) {
        if self.generating {
            return;
        }
        let text = self.text.read(cx).text().trim().to_owned();
        let instruction = self.instruction.read(cx).text().trim().to_owned();
        if text.is_empty() || text.chars().count() > 6000 || instruction.chars().count() > 2000 {
            self.notice =
                "Enter up to 6,000 characters of text and 2,000 characters of instructions.".into();
            cx.notify();
            return;
        }
        let helper = std::env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name("PolymathAI"));
        let Some(helper) = helper.filter(|p| p.is_file()) else {
            self.notice = "The Apple model helper is missing from this installation.".into();
            cx.notify();
            return;
        };
        self.generating = true;
        self.generation = self.generation.saturating_add(1);
        let generation = self.generation;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        self.output.clear();
        self.notice = "Generating on this Mac…".into();
        let payload = serde_json::json!({"model":"system","instruction":instruction,"text":text});
        let task = cx
            .background_executor()
            .spawn(async move { run_ai(helper, payload, cancel) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if generation != this.generation {
                    return;
                }
                this.generating = false;
                match result {
                    Ok(output) => {
                        this.output = output;
                        this.notice = "Ready".into();
                    }
                    Err(error) => this.notice = error,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
impl Drop for ServicesView {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Render for ServicesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let mut body = components::column()
            .w_full()
            .p(scaled(24.0))
            .bg(p.canvas)
            .text_color(p.ink)
            .child(components::section_header("Voice", p))
            .child(components::caption(
                "Speech tools that stay on this Mac.",
                p,
            ))
            .child(
                components::row().children(
                    [(true, "Read aloud"), (false, "Dictation")]
                        .into_iter()
                        .map(|(read, title)| {
                            components::button(
                                if read {
                                    "voice-tab-read"
                                } else {
                                    "voice-tab-dictation"
                                },
                                title,
                                p,
                                if self.voice.settings_read_aloud == read {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.voice.settings_read_aloud = read;
                                    this.voice_menu = false;
                                    this.language_menu = false;
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            )
            .child(self.voice_controls(p, cx));
        if self.voice.settings_read_aloud {
            body = body
                .child(components::section_header("Voice cloning", p))
                .child(
                    components::button(
                        "voice-profiles",
                        "Load local cloned voices",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.voice.voicebox.refresh();
                        cx.notify();
                    })),
                );
            body = body.child(
                components::row()
                    .flex_wrap()
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex_shrink_0()
                            .child(self.clone_name.clone()),
                    )
                    .child(
                        components::button(
                            "voice-sample",
                            "Choose voice sample…",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|_, _, _, cx| {
                            let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
                                files: true,
                                directories: false,
                                multiple: false,
                                prompt: Some("Use voice sample".into()),
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(Some(paths))) = picker.await {
                                    let _ = this.update(cx, |this, cx| {
                                        this.voice.voicebox.sample = paths.into_iter().next();
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                    )
                    .child(
                        components::button(
                            "voice-consent",
                            if self.voice.voicebox.consent {
                                "✓ Permission confirmed"
                            } else {
                                "Confirm permission to use voice"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.voice.voicebox.consent = !this.voice.voicebox.consent;
                            cx.notify();
                        })),
                    )
                    .child(
                        components::button(
                            "voice-clone",
                            "Create local voice",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.voice.voicebox.name = this.clone_name.read(cx).text().to_owned();
                            this.voice.voicebox.reference_text =
                                this.text.read(cx).text().to_owned();
                            this.voice.voicebox.language = this.voice.language.clone();
                            this.voice.voicebox.clone_voice();
                            cx.notify();
                        })),
                    ),
            );
            if let Some(sample) = &self.voice.voicebox.sample {
                body = body.child(format!(
                    "Sample: {}",
                    sample.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            for (index, profile) in self.voice.voicebox.profiles.iter().enumerate() {
                let id = profile.id.clone();
                body = body.child(
                    components::button(
                        ("voice-profile", index),
                        profile.name.clone(),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.voice.voice = format!("voicebox:{id}");
                        this.preferences_changed(cx);
                    })),
                );
            }
        }
        let content = body
            .child(self.voice.voicebox.notice.clone())
            .child("Ask Polymath")
            .child(
                div()
                    .text_size(scaled(11.5))
                    .text_color(p.muted)
                    .child("Instruction"),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .child(self.instruction.clone()),
            )
            .child(
                components::row()
                    .flex_wrap()
                    .child(
                        components::button(
                            "ai-generate",
                            if self.generating {
                                "Generating…"
                            } else {
                                "Generate"
                            },
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.generate(cx))),
                    )
                    .child(
                        components::button("ai-copy", "Copy result", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.output.is_empty() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        this.output.clone(),
                                    ));
                                }
                            })),
                    )
                    .child(
                        components::button(
                            "ai-insert",
                            "Insert result",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.output.is_empty() {
                                cx.emit(Generated {
                                    text: this.output.clone(),
                                });
                            }
                        })),
                    ),
            )
            .child(self.notice.clone())
            .child(
                div()
                    .id("service-output")
                    .overflow_y_scroll()
                    .min_h(scaled(80.0))
                    .max_h(scaled(260.0))
                    .child(self.output.clone()),
            );
        div()
            .id("services-scroll")
            .size_full()
            .overflow_y_scroll()
            .bg(p.canvas)
            .child(content)
    }
}

fn run_ai(
    helper: PathBuf,
    payload: serde_json::Value,
    cancel: Arc<AtomicBool>,
) -> Result<String, String> {
    let data = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    let mut child = Command::new(helper)
        .arg("--respond")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start the Apple model: {e}"))?;
    let result = (|| {
        let mut stdin = child.stdin.take().ok_or("Model input is unavailable.")?;
        stdin.write_all(&data).map_err(|e| e.to_string())?;
        drop(stdin);
        let stdout = child.stdout.take().ok_or("Model output is unavailable.")?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("gpui-model-response".into())
            .spawn(move || {
                let mut bytes = Vec::new();
                let result = stdout
                    .take(128 * 1024 + 1)
                    .read_to_end(&mut bytes)
                    .map(|_| bytes)
                    .map_err(|e| e.to_string());
                let _ = tx.send(result);
            })
            .map_err(|e| e.to_string())?;
        let start = Instant::now();
        let status = loop {
            if cancel.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(120) {
                return Err("Generation stopped or timed out.".into());
            }
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(status) => break status,
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        };
        let bytes = rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| "Model output did not finish.")??;
        if bytes.len() > 128 * 1024 {
            return Err("Model response exceeds the output limit.".into());
        }
        let reply: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| "The model returned an unreadable response.")?;
        if !status.success() || reply["ok"] != true {
            return Err(reply["error"]
                .as_str()
                .unwrap_or("The model could not complete the request.")
                .into());
        }
        reply["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "The model returned an empty response.".into())
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[path = "service_controls.rs"]
mod controls;
