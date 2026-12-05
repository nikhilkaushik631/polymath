//! One place for Polymath-wide preferences and local access.
use crate::{
    Polymath, Workspace, clipboard_history::ClipboardHistory, global_dictation::GlobalDictation,
    ui_kit::command_shortcut, voice::Voice,
};
use egui::{Align, Color32, Layout, RichText, vec2};
use std::sync::mpsc::{self, Receiver};

#[derive(Default)]
pub(crate) struct DefaultApps {
    result: Option<Receiver<Result<serde_json::Value, String>>>,
    report: Option<serde_json::Value>,
    loaded: bool,
    busy: bool,
    notice: String,
}

impl DefaultApps {
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.result {
            match rx.try_recv() {
                Ok(Ok(report)) => {
                    self.report = Some(report);
                    self.notice = "File defaults checked.".into();
                    self.busy = false;
                    self.result = None;
                }
                Ok(Err(error)) => {
                    self.notice = error;
                    self.busy = false;
                    self.result = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.notice = "Could not check file defaults.".into();
                    self.busy = false;
                    self.result = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(250))
                }
            }
        }
    }

    fn start(&mut self, set: bool, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        self.loaded = true;
        self.busy = true;
        self.notice = if set {
            "Waiting for macOS to confirm file defaults…"
        } else {
            "Checking Finder defaults…"
        }
        .into();
        let (tx, rx) = mpsc::channel();
        self.result = Some(rx);
        if let Err(error) = std::thread::Builder::new()
            .name("polymath-file-defaults".into())
            .spawn(move || {
                let app = "/Applications/Polymath.app";
                let helper = format!("{app}/Contents/MacOS/PolymathDefaults");
                let result = (|| -> Result<serde_json::Value, String> {
                    if !std::path::Path::new(&helper).is_file() {
                        return Err(
                            "Install the latest Polymath in Applications to manage file defaults."
                                .into(),
                        );
                    }
                    if set {
                        let output = std::process::Command::new(&helper)
                            .args(["--set", app])
                            .output()
                            .map_err(|error| {
                                format!("Could not start macOS defaults setup: {error}")
                            })?;
                        if !output.status.success() {
                            let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                            return Err(if detail.is_empty() {
                                "macOS did not complete the default app change.".into()
                            } else {
                                detail
                            });
                        }
                    }
                    let output = std::process::Command::new(&helper)
                        .args(["--status", app])
                        .output()
                        .map_err(|error| format!("Could not check macOS file defaults: {error}"))?;
                    if !output.status.success() {
                        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
                    }
                    serde_json::from_slice(&output.stdout)
                        .map_err(|error| format!("Could not read file default status: {error}"))
                })();
                let _ = tx.send(result);
            })
        {
            self.busy = false;
            self.result = None;
            self.notice = format!("Could not start defaults check: {error}");
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Appearance,
    Voice,
    Clipboard,
    Shortcuts,
    Files,
    Info,
}

impl Page {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "appearance" => Some(Self::Appearance),
            "voice" => Some(Self::Voice),
            "clipboard" => Some(Self::Clipboard),
            "shortcuts" => Some(Self::Shortcuts),
            "files" => Some(Self::Files),
            "info" | "formats" => Some(Self::Info),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Voice => "Voice",
            Self::Clipboard => "Clipboard",
            Self::Shortcuts => "Shortcuts",
            Self::Files => "Files & privacy",
            Self::Info => "Info & defaults",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Appearance => "palette",
            Self::Voice => "mic",
            Self::Clipboard => "copy",
            Self::Shortcuts => "sliders-horizontal",
            Self::Files => "folder",
            Self::Info => "info",
        }
    }
}

impl Polymath {
    pub(crate) fn settings_window(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if !self.voice.panel_open {
            self.settings_scroll_key = None;
            return;
        }
        let mut open = self.voice.panel_open;
        let mut close_clicked = false;
        let mut reader_action = None;
        let shortcut_was_recording = self.recording_reader_shortcut
            || self.clipboard_history.recording_shortcut
            || self.clipboard_history.recording_read_aloud_shortcut;
        let chrome = crate::ui_kit::chrome(self.dark);
        let muted = chrome.muted;
        let accent = Workspace::Reader.accent(self.dark);
        let selected_fill = if self.dark {
            Color32::from_rgb(37, 62, 75)
        } else {
            Color32::from_rgb(225, 238, 245)
        };
        let width = (ctx.content_rect().width() - 32.0).clamp(240.0, 780.0);
        let height = (ctx.content_rect().height() - 32.0).clamp(200.0, 560.0);
        let narrow = width < 640.0;
        let pages = [
            Page::Appearance,
            Page::Voice,
            #[cfg(not(target_os = "windows"))]
            Page::Clipboard,
            Page::Shortcuts,
            Page::Files,
            Page::Info,
        ];
        let modal = egui::Modal::new(egui::Id::new("polymath-settings"))
            .backdrop_color(Color32::from_black_alpha(if self.dark { 150 } else { 85 }))
            .frame(
                egui::Frame::popup(&ctx.style_of(if self.dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                }))
                .fill(chrome.canvas)
                .stroke(egui::Stroke::new(1.0, chrome.line))
                .corner_radius(12)
                .inner_margin(0),
            )
            .show(ctx, |ui| {
                *ui.visuals_mut() = crate::ui_kit::host_visuals(self.dark);
                ui.set_width(width);
                // Keep shared typography even when an editor installs its own fonts.
                for font in ui.style_mut().text_styles.values_mut() {
                    font.family = egui::FontFamily::Proportional;
                }
                for (style, size) in [
                    (egui::TextStyle::Body, 13.0),
                    (egui::TextStyle::Button, 13.0),
                    (egui::TextStyle::Small, 12.0),
                ] {
                    ui.style_mut()
                        .text_styles
                        .insert(style, egui::FontId::proportional(size));
                }
                ui.visuals_mut().override_text_color = Some(chrome.ink);
                ui.visuals_mut().weak_text_color = Some(muted);
                ui.visuals_mut().selection.bg_fill = selected_fill;
                ui.visuals_mut().selection.stroke = egui::Stroke::new(1.0, accent);
                ui.spacing_mut().button_padding = vec2(12.0, 7.0);
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Settings").size(18.0).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new("Done").min_size(vec2(64.0, 32.0)))
                                    .on_hover_text("Close Settings (Esc)")
                                    .clicked()
                                {
                                    close_clicked = true;
                                }
                            });
                        });
                    });
                ui.add(egui::Separator::default().spacing(0.0));
                if narrow {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 8))
                        .show(ui, |ui| {
                            egui::ComboBox::from_id_salt("settings-category")
                                .width(ui.available_width())
                                .selected_text(self.settings_page.label())
                                .show_ui(ui, |ui| {
                                    for page in pages {
                                        ui.selectable_value(
                                            &mut self.settings_page,
                                            page,
                                            page.label(),
                                        );
                                    }
                                })
                                .response
                                .on_hover_text("Settings category");
                        });
                }
                let body_height = (height - if narrow { 104.0 } else { 56.0 }).max(96.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if !narrow {
                        egui::Frame::new()
                            .fill(chrome.surface)
                            .inner_margin(egui::Margin::symmetric(12, 16))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(156.0);
                                    ui.set_height(body_height - 32.0);
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    for page in pages {
                                        let selected = self.settings_page == page;
                                        let icon = crate::icons::image(
                                            page.icon(),
                                            16.0,
                                            if selected { accent } else { muted },
                                        );
                                        if ui
                                            .add(
                                                egui::Button::image_and_text(icon, page.label())
                                                    .selected(selected)
                                                    .fill(if selected {
                                                        selected_fill
                                                    } else {
                                                        Color32::TRANSPARENT
                                                    })
                                                    .stroke(egui::Stroke::NONE)
                                                    .corner_radius(6)
                                                    .min_size(vec2(156.0, 36.0)),
                                            )
                                            .clicked()
                                        {
                                            self.settings_page = page;
                                        }
                                    }
                                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                                        ui.label(
                                            RichText::new(concat!(
                                                "Polymath ",
                                                env!("CARGO_PKG_VERSION")
                                            ))
                                            .size(11.0)
                                            .color(muted),
                                        );
                                    });
                                });
                            });
                    }
                    egui::Frame::new().inner_margin(20).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((width - if narrow { 40.0 } else { 220.0 }).max(100.0));
                            let scroll_key = (
                                self.settings_page,
                                self.settings_page == Page::Voice && self.voice.settings_read_aloud,
                            );
                            let reset_scroll = self.settings_scroll_key != Some(scroll_key);
                            self.settings_scroll_key = Some(scroll_key);
                            let mut content = egui::ScrollArea::vertical()
                                .id_salt(("settings-content", self.settings_page.label()))
                                .max_height((body_height - 40.0).max(56.0))
                                .auto_shrink([false, false]);
                            if reset_scroll {
                                content = content.vertical_scroll_offset(0.0);
                            }
                            content.show(ui, |ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                match self.settings_page {
                                    Page::Appearance => {
                                        reader_action = self.appearance_settings(ui, ctx, muted)
                                    }
                                    Page::Voice => self.voice_settings(ui, muted),
                                    Page::Clipboard => self.clipboard_settings(ui, ctx, muted),
                                    Page::Shortcuts => self.shortcut_settings(ui, muted),
                                    Page::Files => self.file_settings(ui, frame, ctx, muted),
                                    Page::Info => self.info_settings(ui, ctx, muted),
                                }
                            });
                        });
                    });
                });
            });
        if self.next == Some(Workspace::Android) {
            open = false;
        }
        // The shared runtime routes Escape before egui sees it. Capture it for
        // this host modal so an underlying editor cannot consume it first.
        let escape =
            craft::keymap::Chord::new(craft::keymap::Mods::NONE, craft::keymap::Key::Escape);
        let escape_owner = egui::Id::new("polymath-settings-escape");
        let captured_escape = craft::ui::runtime::keys::take_claimed(ctx, escape_owner, escape);
        if captured_escape && shortcut_was_recording {
            self.recording_reader_shortcut = false;
            self.clipboard_history.recording_shortcut = false;
            self.clipboard_history.recording_read_aloud_shortcut = false;
            self.reader_shortcut_warning.clear();
        }
        if close_clicked || (!shortcut_was_recording && (captured_escape || modal.should_close())) {
            open = false;
        }
        if open && modal.is_top_modal && !egui::Popup::is_any_open(ctx) {
            craft::ui::runtime::keys::capture(ctx, escape_owner, escape);
        }
        if !open || self.settings_page != Page::Shortcuts {
            self.recording_reader_shortcut = false;
            self.clipboard_history.recording_shortcut = false;
            self.clipboard_history.recording_read_aloud_shortcut = false;
            self.reader_shortcut_warning.clear();
        }
        self.voice.panel_open = open;
        if let Some(command) = reader_action {
            // The PDF workspace paints its own preferences/help dialogs. Close this modal
            // before handing over, including when a text or EPUB preview was visible.
            self.voice.panel_open = false;
            self.activate(Workspace::Tools, ctx);
            self.reader.run_command(ctx, command);
            ctx.request_repaint();
        }
    }

    fn appearance_settings(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        muted: Color32,
    ) -> Option<&'static str> {
        let mut reader_action = None;
        heading(
            ui,
            "Appearance",
            "Choose a theme and control interface motion.",
            muted,
        );
        ui.add_space(18.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Theme").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new("Applies to menus and tools. Document colors stay as authored.")
                    .size(12.0)
                    .color(muted),
            );
            ui.add_space(13.0);
            ui.horizontal(|ui| {
                let option_width = ((ui.available_width() - 8.0) / 2.0).max(70.0);
                for (dark, name) in [(false, "Light"), (true, "Dark")] {
                    if theme_option(ui, name, dark, self.dark == dark, option_width).clicked() {
                        self.set_dark(dark, ctx);
                    }
                }
            });
        });
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Motion").size(15.0).strong());
            ui.add_space(7.0);
            let reduce_motion = self.home_state.reduce_motion;
            let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
            ui.horizontal(|ui| {
                egui_shadcn::switch_with_props(
                    ui,
                    &switch_theme,
                    egui_shadcn::SwitchProps::new(
                        egui::Id::new("polymath-reduce-motion"),
                        &mut self.home_state.reduce_motion,
                        "Reduce motion",
                    )
                    .animate(!reduce_motion)
                    .accent(Workspace::Reader.accent(self.dark)),
                );
            });
            ui.label(
                RichText::new("Turns off card transitions and animated focus scrolling.")
                    .size(12.0)
                    .color(muted),
            );
        });
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("PDF preferences").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Open PDF Tools to adjust page display, accessibility and PDF shortcuts.",
                )
                .size(12.0)
                .color(muted),
            );
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open PDF preferences").clicked() {
                    reader_action = Some("app.preferences");
                }
                if ui.button("View PDF keyboard shortcuts").clicked() {
                    reader_action = Some("help.shortcuts");
                }
            });
        });
        reader_action
    }

    fn clipboard_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, muted: Color32) {
        if !cfg!(target_os = "macos") && !ClipboardHistory::supported() {
            heading(
                ui,
                "Clipboard History",
                if cfg!(target_os = "windows") {
                    "Windows provides clipboard history. Ordinary copy and paste use the system clipboard."
                } else {
                    "Clipboard History is unavailable in this build. Copy and paste use the system clipboard."
                },
                muted,
            );
            return;
        }
        let chrome = crate::ui_kit::chrome(self.dark);
        let accent = Workspace::Reader.accent(self.dark);
        let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        heading(
            ui,
            "Clipboard History",
            if cfg!(target_os = "windows") {
                "Choose whether to save clipboard copies on this device."
            } else {
                "Your pinned clips and recent copies, ready in any app."
            },
            muted,
        );
        ui.add_space(18.0);
        settings_card(ui, self.dark, |ui| {
            ui.horizontal(|ui| {
                ui.add(crate::icons::image("copy", 21.0, accent));
                ui.label(RichText::new("Capture copies").size(15.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut enabled = self.clipboard_history.enabled;
                    egui_shadcn::switch_with_props(
                        ui,
                        &switch_theme,
                        egui_shadcn::SwitchProps::new(
                            egui::Id::new("polymath-clipboard-enabled"),
                            &mut enabled,
                            "Clipboard History",
                        )
                        .accent(accent),
                    );
                    if enabled != self.clipboard_history.enabled {
                        self.clipboard_history.set_enabled(enabled, ctx);
                        self.save_preferences();
                    }
                });
            });
            ui.add_space(7.0);
            ui.label(
                RichText::new("Text, images and file links are saved locally. Pinned clips stay above recent copies.")
                    .size(12.0)
                    .color(muted),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&self.clipboard_history.status)
                        .size(11.5)
                        .color(if self.clipboard_history.status.starts_with("Ready") {
                            accent
                        } else {
                            chrome.muted
                        }),
                );
            });
        });
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Open your clips").size(15.0).strong());
            ui.add_space(8.0);
            if egui_shadcn::Button::new("Open Clipboard History")
                .variant(egui_shadcn::ButtonVariant::Solid)
                .show(ui, &switch_theme)
                .clicked()
            {
                self.clipboard_history.show(ctx);
                self.save_preferences();
            }
            ui.add_space(9.0);
            ui.label(
                RichText::new(if cfg!(target_os = "windows") {
                    "Search, preview, pin and restore saved clips. Clips marked to exclude from history are skipped."
                } else {
                    "The panel has search, type filters, preview, Pin, Copy, Paste and Clear recents. Password-manager clips marked concealed are skipped."
                })
                    .size(12.0)
                    .color(muted),
            );
        });
    }

    fn shortcut_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        let macos = cfg!(target_os = "macos");
        let global_shortcuts = ClipboardHistory::global_actions_supported();
        heading(
            ui,
            "Shortcuts",
            if macos {
                "Choose keys for Polymath and actions across your Mac."
            } else if global_shortcuts {
                "Choose keys for Polymath and actions available across Windows apps."
            } else {
                "Choose keys to use inside Polymath."
            },
            muted,
        );
        let reader_alias = command_shortcut(ui.ctx(), egui::Key::Num1);
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Open Reader").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new(if macos {
                    format!("Open Reader from any app, even when the window is closed. {reader_alias} works inside Polymath.")
                } else if global_shortcuts && ClipboardHistory::global_shortcut_allowed(&self.reader_shortcut) {
                    format!("The assigned key opens Reader inside Polymath. Check its Windows registration below. {reader_alias} also opens Reader.")
                } else if global_shortcuts {
                    format!("Open Reader while Polymath is focused. Use two of Ctrl, Alt and Shift for a global shortcut. {reader_alias} also opens Reader.")
                } else {
                    format!("Open Reader while Polymath is focused. {reader_alias} also opens Reader.")
                })
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                let shortcut = reader_shortcut_label(ui.ctx(), &self.reader_shortcut);
                shortcut_key(ui, &shortcut, self.dark);
                ui.add_space(8.0);
                if ui
                    .button(if self.recording_reader_shortcut {
                        "Press shortcut…"
                    } else {
                        "Change"
                    })
                    .clicked()
                {
                    self.recording_reader_shortcut = !self.recording_reader_shortcut;
                    self.reader_shortcut_warning.clear();
                }
            });
            if self.recording_reader_shortcut {
                ui.add_space(7.0);
                ui.label(
                    RichText::new("Press modifiers with a letter. Common edit keys are reserved; Esc cancels.")
                        .size(11.0)
                        .color(muted),
                );
                let events = ui.input(|input| input.events.clone());
                for event in events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    {
                        if key == egui::Key::Escape {
                            self.recording_reader_shortcut = false;
                            self.reader_shortcut_warning.clear();
                        } else if let Some(shortcut) = shortcut_from_key(key, modifiers) {
                            if !reader_shortcut_allowed(&shortcut) {
                                self.reader_shortcut_warning =
                                    "That key is reserved for editing or navigation.".into();
                            } else if (ClipboardHistory::supported()
                                && shortcut == self.clipboard_history.shortcut)
                                || shortcut == self.clipboard_history.read_aloud_shortcut
                            {
                                self.reader_shortcut_warning =
                                    "That key is already used by another shortcut.".into();
                            } else {
                                self.reader_shortcut = shortcut;
                                self.clipboard_history
                                    .set_reader_shortcut(self.reader_shortcut.clone());
                                self.recording_reader_shortcut = false;
                                self.reader_shortcut_warning.clear();
                                self.save_preferences();
                            }
                        }
                    }
                }
            }
            if !self.reader_shortcut_warning.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&self.reader_shortcut_warning)
                        .size(11.0)
                        .color(if self.dark {
                            Color32::from_rgb(255, 145, 134)
                        } else {
                            Color32::from_rgb(153, 42, 37)
                        }),
                );
            }
            if global_shortcuts {
                ui.add_space(7.0);
                ui.label(
                    RichText::new(&self.clipboard_history.reader_status)
                        .size(11.0)
                        .color(muted),
                );
            }
        });
        if ClipboardHistory::supported() {
            ui.add_space(12.0);
            self.clipboard_shortcut_settings(ui, muted);
        }
        if global_shortcuts {
            ui.add_space(12.0);
            if crate::voice::narration_available_in_ui(ui.ctx()) {
                self.read_aloud_shortcut_settings(ui, muted);
            } else {
                ui.label("The global read-aloud shortcut requires local narration.");
            }
        }
        if GlobalDictation::supported(ui.ctx()) {
            ui.add_space(12.0);
            settings_card(ui, self.dark, |ui| {
                ui.label(RichText::new("Dictate anywhere").size(15.0).strong());
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if cfg!(target_os = "windows") {
                        "Enable global dictation in Voice Settings. Hold the shortcut to speak, then release to transcribe."
                    } else {
                        "Hold both keys, speak, then release to insert the text."
                    })
                    .size(11.5)
                    .color(muted),
                );
                ui.add_space(9.0);
                self.global_dictation_shortcut_picker(ui);
            });
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new("Changes are saved automatically and take effect immediately.")
                .size(11.0)
                .color(muted),
        );
    }

    fn clipboard_shortcut_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Clipboard History").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new("Open your saved clips over any app.")
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                shortcut_key(ui, &self.clipboard_history.display_shortcut(), self.dark);
                ui.add_space(8.0);
                if ui
                    .button(if self.clipboard_history.recording_shortcut {
                        "Press shortcut…"
                    } else {
                        "Change"
                    })
                    .clicked()
                {
                    self.clipboard_history.recording_shortcut =
                        !self.clipboard_history.recording_shortcut;
                }
            });
            if self.clipboard_history.recording_shortcut {
                ui.add_space(7.0);
                ui.label(
                    RichText::new(if cfg!(target_os = "windows") {
                        "Press two or more of Ctrl, Alt and Shift with a letter or number. Use a different key from Reader and Read aloud. Esc cancels."
                    } else {
                        "Press ⌘, ⌥ or ⌃ with a letter or number, using a different key from Reader and Read aloud. Esc cancels."
                    })
                        .size(11.0)
                        .color(muted),
                );
                let events = ui.input(|input| input.events.clone());
                for event in events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    {
                        if key == egui::Key::Escape {
                            self.clipboard_history.recording_shortcut = false;
                        } else if let Some(shortcut) = shortcut_from_key(key, modifiers) {
                            if ClipboardHistory::global_shortcut_allowed(&shortcut)
                                && shortcut != self.clipboard_history.read_aloud_shortcut
                                && shortcut != self.reader_shortcut
                            {
                                self.clipboard_history.set_shortcut(shortcut);
                                self.clipboard_history.recording_shortcut = false;
                                self.save_preferences();
                            }
                        }
                    }
                }
            }
        });
    }

    fn read_aloud_shortcut_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Read selection aloud").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new(if cfg!(target_os = "windows") {
                    "While Polymath is running, select text in an app that provides accessible text selections, then press the shortcut."
                } else {
                    "Select text in Polymath or another app, then press the shortcut. The menu bar keeps it available when the window is closed."
                })
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                shortcut_key(
                    ui,
                    &self.clipboard_history.display_read_aloud_shortcut(),
                    self.dark,
                );
                ui.add_space(8.0);
                if ui
                    .button(if self.clipboard_history.recording_read_aloud_shortcut {
                        "Press shortcut…"
                    } else {
                        "Change"
                    })
                    .clicked()
                {
                    self.clipboard_history.recording_read_aloud_shortcut =
                        !self.clipboard_history.recording_read_aloud_shortcut;
                }
            });
            if self.clipboard_history.recording_read_aloud_shortcut {
                ui.add_space(7.0);
                ui.label(
                    RichText::new(if cfg!(target_os = "windows") {
                        "Press two or more of Ctrl, Alt and Shift with a letter or number. Use a different key from Reader. Esc cancels."
                    } else {
                        "Press ⌘, ⌥ or ⌃ with a letter or number, using a different key from Reader and Clipboard History. Esc cancels."
                    })
                        .size(11.0)
                        .color(muted),
                );
                let events = ui.input(|input| input.events.clone());
                for event in events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    {
                        if key == egui::Key::Escape {
                            self.clipboard_history.recording_read_aloud_shortcut = false;
                        } else if let Some(shortcut) = shortcut_from_key(key, modifiers) {
                            if ClipboardHistory::global_shortcut_allowed(&shortcut)
                                && (!ClipboardHistory::supported()
                                    || shortcut != self.clipboard_history.shortcut)
                                && shortcut != self.reader_shortcut
                            {
                                self.clipboard_history.set_read_aloud_shortcut(shortcut);
                                self.clipboard_history.recording_read_aloud_shortcut = false;
                                self.save_preferences();
                            }
                        }
                    }
                }
            }
            ui.add_space(7.0);
            ui.label(
                RichText::new(&self.clipboard_history.read_aloud_status)
                    .size(11.0)
                    .color(muted),
            );
        });
    }

    fn global_dictation_shortcut_picker(&mut self, ui: &mut egui::Ui) {
        let shortcuts: &[(&str, &str)] = if cfg!(target_os = "windows") {
            &[
                ("ctrl+shift+space", "Ctrl + Shift + Space"),
                ("ctrl+option+space", "Ctrl + Alt + Space"),
                ("option+shift+space", "Alt + Shift + Space"),
            ]
        } else {
            &[
                ("cmd+option", "⌘ + ⌥"),
                ("ctrl+option", "⌃ + ⌥"),
                ("ctrl+shift", "⌃ + ⇧"),
                ("option+shift", "⌥ + ⇧"),
                ("cmd+shift", "⌘ + ⇧"),
            ]
        };
        let previous = self.global_dictation.shortcut.clone();
        egui::ComboBox::from_id_salt("global-dictation-shortcut")
            .selected_text(self.global_dictation.display_shortcut())
            .show_ui(ui, |ui| {
                for &(keys, label) in shortcuts {
                    ui.selectable_value(
                        &mut self.global_dictation.shortcut,
                        keys.to_owned(),
                        label,
                    );
                }
            });
        if self.global_dictation.shortcut != previous {
            self.global_dictation.sync_shortcut();
            self.save_preferences();
        }
    }

    fn voice_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        if cfg!(target_os = "android") {
            self.mobile_narration_settings(ui);
            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "Dictation, voice cloning and voice design require the desktop speech tools.",
                )
                .color(muted),
            );
            return;
        }

        if self.mobile.enabled {
            unavailable_voice_settings(ui, self.dark, muted, "Android");
            return;
        }
        let windows = cfg!(target_os = "windows");
        let narration = crate::voice::narration_available_in_ui(ui.ctx());
        if windows && !narration && !crate::voice::available_in_ui(ui.ctx()) {
            unavailable_voice_settings(ui, self.dark, muted, "Windows");
            return;
        }
        if !windows {
            self.voice.voicebox.poll(ui.ctx());
        }
        heading(
            ui,
            "Voice",
            if windows {
                "Local narration and dictation."
            } else {
                "Speech tools that stay on this Mac."
            },
            muted,
        );
        ui.add_space(14.0);
        let accent = Workspace::Reader.accent(self.dark);
        let selected_fill = if self.dark {
            Color32::from_rgb(37, 62, 75)
        } else {
            Color32::from_rgb(225, 238, 245)
        };
        ui.horizontal(|ui| {
            for (read, label, icon_name) in [
                (true, "Read aloud", "book-open"),
                (false, "Dictation", "mic"),
            ] {
                let icon = crate::icons::image(
                    icon_name,
                    16.0,
                    if self.voice.settings_read_aloud == read {
                        accent
                    } else {
                        muted
                    },
                );
                if ui
                    .add(
                        egui::Button::image_and_text(icon, label)
                            .selected(self.voice.settings_read_aloud == read)
                            .fill(if self.voice.settings_read_aloud == read {
                                selected_fill
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(egui::Stroke::new(
                                1.0,
                                if self.voice.settings_read_aloud == read {
                                    accent
                                } else {
                                    crate::ui_kit::chrome(self.dark).line
                                },
                            ))
                            .min_size(vec2(140.0, 38.0)),
                    )
                    .clicked()
                {
                    self.voice.settings_read_aloud = read;
                }
            }
        });
        ui.add_space(17.0);
        if self.voice.settings_read_aloud {
            if !windows || narration {
                self.read_aloud_settings(ui, muted);
            } else {
                ui.label(
                    RichText::new("The Windows read-aloud helper is unavailable.").color(muted),
                );
            }
        } else if windows {
            self.windows_dictation_settings(ui, muted);
        } else {
            self.dictation_settings(ui, muted);
        }
    }

    fn windows_dictation_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        let available = crate::voice::available_in_ui(ui.ctx());
        let theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("In Polymath").size(15.0).strong());
            ui.add_space(4.0);
            let detail = if available {
                "Record here to review the transcript below. Use the toolbar microphone to dictate into a selected editor field."
            } else {
                crate::voice::unavailable_reason()
            };
            ui.label(RichText::new(detail).size(11.5).color(muted));
            if available {
                ui.add_space(8.0);
                let recording = self.voice.recording();
                let label = if recording {
                    "Stop recording"
                } else {
                    "Record transcript"
                };
                if ui
                    .add_enabled(!self.voice.transcribing(), egui::Button::new(label))
                    .clicked()
                {
                    let result = if recording {
                        self.voice.stop_dictation()
                    } else {
                        // Home records for review. The result never pastes into an editor,
                        // even if Settings closes before transcription finishes.
                        self.voice.start_dictation(Workspace::Home, None)
                    };
                    if let Err(error) = result {
                        self.voice.notice = error;
                    }
                }
            }
            self.dictation_review(ui, muted, &theme);
        });
        if !available {
            return;
        }
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Dictate anywhere").size(15.0).strong());
            ui.add_space(4.0);
            if !GlobalDictation::supported(ui.ctx()) {
                ui.label(
                    RichText::new("The Windows global dictation helper is unavailable.")
                        .color(muted),
                );
                return;
            }
            ui.label(
                RichText::new("Hold the shortcut to speak, then release. If you switch apps, the transcript stays here for review.")
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let mut enabled = self.global_dictation.enabled;
                egui_shadcn::switch_with_props(
                    ui,
                    &theme,
                    egui_shadcn::SwitchProps::new(
                        egui::Id::new("windows-global-dictation-enabled"),
                        &mut enabled,
                        "Enable global dictation",
                    ),
                );
                if enabled != self.global_dictation.enabled {
                    self.global_dictation
                        .set_enabled(enabled, ui.ctx(), &self.voice.language);
                    self.save_preferences();
                }
                self.global_dictation_shortcut_picker(ui);
            });
            ui.label(
                RichText::new(&self.global_dictation.status)
                    .size(11.5)
                    .color(muted),
            );
        });
    }

    fn dictation_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        use crate::global_dictation::DictationPhase;
        let accent = Workspace::Reader.accent(self.dark);
        let chrome = crate::ui_kit::chrome(self.dark);
        let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        let width = ui.available_width();
        let hero_fill = if self.dark {
            Color32::from_rgb(27, 41, 49)
        } else {
            Color32::from_rgb(237, 246, 250)
        };
        let hero_line = if self.dark {
            Color32::from_rgb(62, 94, 109)
        } else {
            Color32::from_rgb(188, 216, 229)
        };
        egui::Frame::new()
            .fill(hero_fill)
            .stroke(egui::Stroke::new(1.0, hero_line))
            .corner_radius(12)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_width((width - 34.0).max(100.0));
                ui.horizontal(|ui| {
                    ui.add(crate::icons::image("mic", 20.0, accent));
                    ui.label(RichText::new("Dictate anywhere").size(16.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut enabled = self.global_dictation.enabled;
                        egui_shadcn::switch_with_props(
                            ui,
                            &switch_theme,
                            egui_shadcn::SwitchProps::new(
                                egui::Id::new("polymath-global-dictation"),
                                &mut enabled,
                                "Shortcut",
                            )
                            .accent(accent),
                        );
                        if enabled != self.global_dictation.enabled {
                            self.global_dictation.set_enabled(
                                enabled,
                                ui.ctx(),
                                &self.voice.language,
                            );
                            self.save_preferences();
                        }
                    });
                });
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    shortcut_key(ui, &self.global_dictation.display_shortcut(), self.dark);
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("Hold · speak · release")
                            .size(12.0)
                            .color(chrome.ink),
                    );
                    if ui.small_button("Change").clicked() {
                        self.settings_page = Page::Shortcuts;
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(5.0);

                let phase = self.global_dictation.phase();
                let (label, detail, ink, fill) = match phase {
                    DictationPhase::Off => {
                        ("Off", "Enable to use in other apps.", muted, chrome.hover)
                    }
                    DictationPhase::Starting => {
                        ("Checking", "Checking macOS access…", accent, hero_fill)
                    }
                    DictationPhase::Ready => (
                        "Ready",
                        "Use the shortcut in any text field.",
                        accent,
                        hero_fill,
                    ),
                    DictationPhase::InputMonitoring => (
                        "Setup needed",
                        "Input Monitoring is blocking the shortcut.",
                        if self.dark {
                            Color32::from_rgb(248, 199, 119)
                        } else {
                            Color32::from_rgb(121, 70, 15)
                        },
                        if self.dark {
                            Color32::from_rgb(67, 49, 29)
                        } else {
                            Color32::from_rgb(255, 241, 214)
                        },
                    ),
                    DictationPhase::Accessibility => (
                        "Setup needed",
                        if self
                            .global_dictation
                            .status
                            .starts_with("Allow Accessibility")
                        {
                            "Accessibility is needed for the shortcut."
                        } else {
                            "Accessibility is needed to paste into other apps."
                        },
                        if self.dark {
                            Color32::from_rgb(248, 199, 119)
                        } else {
                            Color32::from_rgb(121, 70, 15)
                        },
                        if self.dark {
                            Color32::from_rgb(67, 49, 29)
                        } else {
                            Color32::from_rgb(255, 241, 214)
                        },
                    ),
                    DictationPhase::Listening => (
                        "Listening",
                        "Release either key to insert.",
                        accent,
                        hero_fill,
                    ),
                    DictationPhase::Transcribing => {
                        ("Working", "Transcribing on this Mac…", accent, hero_fill)
                    }
                    DictationPhase::Copied => (
                        "Copied",
                        "Paste the transcript into your app.",
                        accent,
                        hero_fill,
                    ),
                    DictationPhase::Error => (
                        "Needs attention",
                        "The shortcut could not start.",
                        muted,
                        chrome.hover,
                    ),
                };
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(fill)
                        .corner_radius(6)
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.label(RichText::new(label).size(11.5).strong().color(ink));
                        });
                    ui.label(RichText::new(detail).size(11.5).color(chrome.ink));
                });
                if matches!(
                    phase,
                    DictationPhase::InputMonitoring | DictationPhase::Accessibility
                ) {
                    let (pane, destination) = if phase == DictationPhase::InputMonitoring {
                        ("Privacy_ListenEvent", "Input Monitoring")
                    } else {
                        ("Privacy_Accessibility", "Accessibility")
                    };
                    ui.add_space(7.0);
                    ui.label(
                        RichText::new(format!(
                            "Allow Polymath in {destination}, then check access here."
                        ))
                        .size(11.5)
                        .color(muted),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if egui_shadcn::Button::new(format!("Open {destination}"))
                            .variant(egui_shadcn::ButtonVariant::Solid)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &switch_theme)
                            .clicked()
                            && let Err(error) = open_privacy_pane(pane)
                        {
                            self.voice.notice = error;
                        }
                        if egui_shadcn::Button::new("Check access")
                            .variant(egui_shadcn::ButtonVariant::Outline)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &switch_theme)
                            .clicked()
                        {
                            self.global_dictation.set_enabled(
                                false,
                                ui.ctx(),
                                &self.voice.language,
                            );
                            self.global_dictation
                                .set_enabled(true, ui.ctx(), &self.voice.language);
                        }
                    });
                    if self
                        .voice
                        .notice
                        .starts_with("Could not open System Settings")
                    {
                        ui.add_space(6.0);
                        ui.label(RichText::new(&self.voice.notice).size(11.5).color(ink));
                    }
                } else if phase == DictationPhase::Error {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.global_dictation.status)
                            .size(11.5)
                            .color(muted),
                    );
                    if egui_shadcn::Button::new("Retry shortcut")
                        .variant(egui_shadcn::ButtonVariant::Outline)
                        .size(egui_shadcn::ButtonSize::Sm)
                        .show(ui, &switch_theme)
                        .clicked()
                    {
                        self.global_dictation
                            .set_enabled(false, ui.ctx(), &self.voice.language);
                        self.global_dictation
                            .set_enabled(true, ui.ctx(), &self.voice.language);
                    }
                }
            });

        ui.add_space(15.0);
        settings_card(ui, self.dark, |ui| {
            ui.horizontal(|ui| {
                ui.add(crate::icons::image(
                    "text-cursor-input",
                    18.0,
                    Workspace::Writer.accent(self.dark),
                ));
                ui.label(RichText::new("In Polymath").size(15.0).strong());
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("Select a field in Writer, Sheets, Slides or PDF Tools. Click the toolbar microphone to start and stop.")
                    .size(11.5)
                    .color(muted),
            );
            self.dictation_review(ui, muted, &switch_theme);
        });
    }

    fn dictation_review(&mut self, ui: &mut egui::Ui, muted: Color32, theme: &egui_shadcn::Theme) {
        ui.add_space(9.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Language").size(12.0));
            egui::ComboBox::from_id_salt("polymath-dictation-language")
                .selected_text(
                    Voice::languages()
                        .iter()
                        .find(|(_, code)| *code == self.voice.language)
                        .map(|(name, _)| *name)
                        .unwrap_or("Detect language"),
                )
                .show_ui(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for (name, code) in Voice::languages() {
                                ui.selectable_value(
                                    &mut self.voice.language,
                                    (*code).into(),
                                    *name,
                                );
                            }
                        });
                });
        });
        if !self.voice.notice.is_empty() {
            ui.add_space(7.0);
            ui.label(RichText::new(&self.voice.notice).size(11.5).color(muted));
        }
        if !self.voice.last_transcript.is_empty() {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Last transcript").size(12.0).strong());
                if egui_shadcn::Button::new("Copy transcript")
                    .variant(egui_shadcn::ButtonVariant::Ghost)
                    .size(egui_shadcn::ButtonSize::Sm)
                    .show(ui, theme)
                    .clicked()
                {
                    ui.ctx().copy_text(self.voice.last_transcript.clone());
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.voice.last_transcript)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
        }
    }

    fn read_aloud_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        let installed_only = cfg!(target_os = "windows");
        if !installed_only && !self.voice.voicebox.attempted {
            self.voice.voicebox.refresh(ui.ctx());
        }
        let accent = Workspace::Reader.accent(self.dark);
        let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        settings_card(ui, self.dark, |ui| {
            ui.horizontal(|ui| {
                ui.add(crate::icons::image("book-open", 18.0, accent));
                ui.label(RichText::new("Read aloud").size(15.0).strong());
            });
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
            ui.spacing_mut().interact_size.y = 30.0;
            ui.spacing_mut().button_padding = egui::vec2(10.0, 6.0);
            ui.add_space(4.0);
            ui.label(
                RichText::new("Choose a voice for documents, selections and text.")
                    .size(11.5)
                    .color(muted),
            );
            let active_pdf = (self.active == Workspace::Tools
                || (self.active == Workspace::Reader
                    && self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()))
                && self.reader.active_ids().is_some();
            let page = self
                .reader
                .active
                .and_then(|index| self.reader.views.get(index))
                .map(|view| view.current() + 1)
                .unwrap_or(1);
            ui.add_space(10.0);
            let voice_label = ui.label(RichText::new("Reading voice").size(12.0).strong());
            let has_voice = !self.voice.voice.is_empty()
                && (!installed_only
                    || self
                        .voice
                        .voices
                        .iter()
                        .any(|(name, _)| name == &self.voice.voice));
            let selected_voice = if installed_only && !has_voice {
                if self.voice.voices.is_empty() {
                    "No installed voices"
                } else {
                    "Choose an installed voice"
                }
                .into()
            } else {
                crate::voicebox::profile_id(&self.voice.voice)
                    .and_then(|id| {
                        self.voice
                            .voicebox
                            .profiles
                            .iter()
                            .find(|profile| profile.id == id)
                    })
                    .map(|profile| {
                        format!(
                            "{} · {}",
                            profile.name,
                            if profile.voice_type == "designed" {
                                "Designed"
                            } else {
                                "Cloned"
                            }
                        )
                    })
                    .unwrap_or_else(|| {
                        if crate::voicebox::profile_id(&self.voice.voice).is_some() {
                            "Saved local voice".into()
                        } else if self.voice.voice.is_empty() {
                            "No installed voices".into()
                        } else {
                            self.voice.voice.clone()
                        }
                    })
            };
            egui::ComboBox::from_id_salt("polymath-narration-voice")
                .width(ui.available_width())
                .truncate()
                .selected_text(RichText::new(&selected_voice).size(12.5))
                .show_ui(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for (name, language) in &self.voice.voices {
                                ui.selectable_value(
                                    &mut self.voice.voice,
                                    name.clone(),
                                    format!("{name} · {language}"),
                                );
                            }
                            if !installed_only && !self.voice.voicebox.profiles.is_empty() {
                                ui.separator();
                                ui.label(RichText::new("LOCAL VOICES").size(10.0).color(muted));
                                for profile in &self.voice.voicebox.profiles {
                                    ui.selectable_value(
                                        &mut self.voice.voice,
                                        format!("voicebox:{}", profile.id),
                                        format!("{} · {}", profile.name, profile.language),
                                    );
                                }
                            }
                        });
                })
                .response
                .labelled_by(voice_label.id)
                .on_hover_text(selected_voice);
            if !installed_only && self.voice.voice == crate::voice::POCKET_VOICE {
                ui.label(
                    RichText::new("Fast local playback · 0.85× pace")
                        .size(11.5)
                        .color(muted),
                );
            } else if installed_only || crate::voicebox::profile_id(&self.voice.voice).is_none() {
                ui.add_space(6.0);
                let pace_label = ui.label(RichText::new("Reading pace").size(12.0).strong());
                ui.add_sized(
                    [ui.available_width(), 30.0],
                    egui::Slider::new(&mut self.voice.rate_wpm, 140..=260).suffix(" words/min"),
                )
                .labelled_by(pace_label.id);
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(if active_pdf {
                    format!("Read the open PDF from page {page}.")
                } else {
                    "Open a PDF in Reader to read a document.".to_owned()
                })
                .size(11.5)
                .color(muted),
            );
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled_ui(active_pdf && has_voice, |ui| {
                        egui_shadcn::Button::new("Read PDF")
                            .variant(egui_shadcn::ButtonVariant::Solid)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &switch_theme)
                    })
                    .inner
                    .clicked()
                    && let Some((index, id)) = self.reader.active_ids()
                    && let Some(doc) = self.reader.session.docs().iter().find(|doc| doc.id == id)
                {
                    let page = self.reader.views[index].current();
                    self.voice.narration.start(
                        doc.export_source(),
                        page,
                        &self.voice.voice,
                        self.voice.rate_wpm,
                    );
                }
                if installed_only
                    && ui
                        .add_enabled(has_voice, egui::Button::new("Preview voice"))
                        .clicked()
                {
                    self.voice.narration.start_text(
                        "This is a preview of your reading voice.",
                        &self.voice.voice,
                        self.voice.rate_wpm,
                    );
                }
                if self.voice.narration.busy()
                    && egui_shadcn::Button::new("Stop reading")
                        .variant(egui_shadcn::ButtonVariant::Outline)
                        .size(egui_shadcn::ButtonSize::Sm)
                        .show(ui, &switch_theme)
                        .clicked()
                {
                    self.voice.narration.stop();
                }
            });
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);
            let text_label = ui.label(RichText::new("Text to speech").size(13.0).strong());
            ui.add_space(5.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.voice.tts_text)
                    .hint_text("Type or paste a passage here")
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(text_label.id);
            ui.add_space(6.0);
            if ui
                .add_enabled_ui(!self.voice.tts_text.trim().is_empty() && has_voice, |ui| {
                    egui_shadcn::Button::new("Speak text")
                        .variant(egui_shadcn::ButtonVariant::Solid)
                        .size(egui_shadcn::ButtonSize::Sm)
                        .show(ui, &switch_theme)
                })
                .inner
                .clicked()
            {
                self.voice.narration.start_text(
                    &self.voice.tts_text,
                    &self.voice.voice,
                    self.voice.rate_wpm,
                );
            }
            if !self.voice.narration.status.is_empty() {
                ui.add_space(5.0);
                ui.label(
                    RichText::new(&self.voice.narration.status)
                        .size(11.5)
                        .color(muted),
                );
            }
        });
        if installed_only {
            return;
        }
        ui.add_space(12.0);
        egui::CollapsingHeader::new(RichText::new("Create a custom voice").strong())
            .id_salt("settings-create-voice")
            .default_open(false)
            .show(ui, |ui| self.create_voice_settings(ui, muted));
        ui.add_space(10.0);
        egui::CollapsingHeader::new(RichText::new("Audiobooks").strong())
            .id_salt("settings-audiobooks")
            .default_open(false)
            .show(ui, |ui| {
                settings_card(ui, self.dark, |ui| self.audiobook.ui(ui));
            });
    }

    fn create_voice_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        let mode_id = egui::Id::new("settings-voice-design-mode");
        let mut design = ui
            .ctx()
            .data(|data| data.get_temp::<bool>(mode_id))
            .unwrap_or(false);
        if self.voice.voicebox.editing_design.is_some() {
            design = true;
        }
        let form_top = ui.cursor().min;
        let button_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        settings_card(ui, self.dark, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 7.0);
            ui.spacing_mut().interact_size.y = if self.mobile.enabled { 48.0 } else { 32.0 };
            ui.label(RichText::new("Custom voices").size(15.0).strong());
            ui.add_enabled_ui(
                !self.voice.voicebox.busy && self.voice.voicebox.editing_design.is_none(),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut design, false, "Clone from audio");
                        ui.selectable_value(&mut design, true, "Design from a description");
                    });
                },
            );
            ui.label(RichText::new(if design {
                "Describe a new voice. Save its profile now, then select it above to generate speech."
            } else {
                "Use a clear 10–30 second recording of a voice you have permission to use."
            }).size(11.5).color(muted));
            if !self.voice.voicebox.notice.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    if self.voice.voicebox.busy {
                        ui.spinner();
                    }
                    ui.label(RichText::new(&self.voice.voicebox.notice).size(12.0));
                });
            }
            if !self.voice.voicebox.model_discovery_notice.is_empty() {
                ui.label(
                    RichText::new(&self.voice.voicebox.model_discovery_notice)
                        .size(11.5)
                        .color(muted),
                );
            }
            if !self.voice.voicebox.busy && ui.button("Refresh local voices and engines").clicked()
            {
                self.voice.voicebox.refresh(ui.ctx());
            }
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(5.0);
            ui.add_enabled_ui(!self.voice.voicebox.busy, |ui| {
                let name = ui.label(RichText::new("Voice name").size(12.0).strong());
                ui.add(egui::TextEdit::singleline(&mut self.voice.voicebox.name)
                    .hint_text("My reading voice").desired_width(f32::INFINITY)).labelled_by(name.id);
                let language = ui.label(RichText::new("Language").size(12.0).strong());
                const LANGUAGES: &[(&str, &str)] = &[
                    ("English", "en"), ("Hindi", "hi"), ("Spanish", "es"), ("French", "fr"),
                    ("German", "de"), ("Italian", "it"), ("Portuguese", "pt"), ("Arabic", "ar"),
                    ("Japanese", "ja"), ("Korean", "ko"), ("Chinese", "zh"), ("Russian", "ru"),
                ];
                egui::ComboBox::from_id_salt("voicebox-profile-language")
                    .width(ui.available_width())
                    .selected_text(LANGUAGES.iter().find(|(_, code)| *code == self.voice.voicebox.language)
                        .map(|(label, _)| *label).unwrap_or("Select language"))
                    .show_ui(ui, |ui| {
                        for (label, code) in LANGUAGES {
                            if (design && !VOICE_DESIGN_LANGUAGES.contains(code)) || (!design && *code == "ru") {
                                continue;
                            }
                            ui.selectable_value(&mut self.voice.voicebox.language, (*code).into(), *label);
                        }
                    }).response.labelled_by(language.id);
                ui.add_space(4.0);
                if design {
                    if !VOICE_DESIGN_LANGUAGES.contains(&self.voice.voicebox.language.as_str()) {
                        ui.label("Choose a supported language for voice design.");
                    }
                    let description = ui.label(RichText::new("Voice description").size(12.0).strong());
                    ui.add(egui::TextEdit::multiline(&mut self.voice.voicebox.design_prompt)
                        .hint_text("A warm, clear narrator with a low pitch and a relaxed pace")
                        .desired_rows(3).desired_width(f32::INFINITY)).labelled_by(description.id);
                    voice_engine_status(ui, &self.voice.voicebox, "qwen_voice_design", muted);
                    ui.label(RichText::new("Saving a profile does not download a model or change your reading voice.")
                        .size(11.5).color(muted));
                } else {
                    let engine = ui.label(RichText::new("Speech engine").size(12.0).strong());
                    let omnivoice = self.voice.voicebox.supports_engine("omnivoice");
                    egui::ComboBox::from_id_salt("voicebox-clone-engine")
                        .width(ui.available_width())
                        .selected_text(if self.voice.voicebox.clone_engine == "omnivoice" { "OmniVoice" } else { "Automatic" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.voice.voicebox.clone_engine, String::new(), "Automatic");
                            ui.add_enabled_ui(omnivoice, |ui| {
                                ui.selectable_value(&mut self.voice.voicebox.clone_engine, "omnivoice".into(), "OmniVoice");
                            });
                        }).response.labelled_by(engine.id);
                    let chosen = if self.voice.voicebox.clone_engine == "omnivoice" { "omnivoice" }
                        else if self.voice.voicebox.language == "en" { "luxtts" } else { "chatterbox" };
                    voice_engine_status(ui, &self.voice.voicebox, chosen, muted);
                    if !omnivoice {
                        ui.label(RichText::new("OmniVoice is unavailable in this local engine.")
                            .size(11.5).color(muted));
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new("Voice sample").size(12.0).strong());
                    if ui.button("Choose audio file…").clicked() {
                        self.voice.voicebox.choose_sample(ui.ctx());
                    }
                    let sample = self.voice.voicebox.sample.as_ref()
                        .and_then(|path| path.file_name()).map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| "WAV, MP3, M4A, FLAC or OGG".into());
                    ui.label(RichText::new(sample).size(11.5).color(muted));
                    let reference = ui.label(RichText::new("Words spoken in the sample").size(12.0).strong());
                    ui.add(egui::TextEdit::multiline(&mut self.voice.voicebox.reference_text)
                        .hint_text("Enter the exact words in the recording")
                        .desired_rows(2).desired_width(f32::INFINITY)).labelled_by(reference.id);
                    ui.checkbox(&mut self.voice.voicebox.consent, "I have permission to use this voice");
                }
            });
            ui.add_space(8.0);
            let editing = self.voice.voicebox.editing_design.is_some();
            let can_create = self.voice.voicebox.available
                && !self.voice.voicebox.busy
                && !self.voice.voicebox.name.trim().is_empty()
                && if design {
                    self.voice.voicebox.supports_engine("qwen_voice_design")
                        && VOICE_DESIGN_LANGUAGES.contains(&self.voice.voicebox.language.as_str())
                        && !self.voice.voicebox.design_prompt.trim().is_empty()
                } else {
                    (self.voice.voicebox.clone_engine.is_empty()
                        || self
                            .voice
                            .voicebox
                            .supports_engine(&self.voice.voicebox.clone_engine))
                        && self.voice.voicebox.sample.is_some()
                        && !self.voice.voicebox.reference_text.trim().is_empty()
                        && self.voice.voicebox.consent
                };
            ui.horizontal_wrapped(|ui| {
                let action = if editing {
                    "Save voice changes"
                } else if design {
                    "Create designed voice"
                } else {
                    "Create cloned voice"
                };
                if ui
                    .add_enabled_ui(can_create, |ui| {
                        egui_shadcn::Button::new(action)
                            .variant(egui_shadcn::ButtonVariant::Solid)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &button_theme)
                    })
                    .inner
                    .clicked()
                {
                    if design {
                        self.voice.voicebox.save_designed_voice(ui.ctx());
                    } else {
                        self.voice.voicebox.clone_voice(ui.ctx());
                    }
                }
                if editing
                    && ui
                        .add_enabled(
                            !self.voice.voicebox.busy,
                            egui::Button::new("Cancel editing"),
                        )
                        .clicked()
                {
                    self.voice.voicebox.cancel_design_edit();
                }
            });
            if !self.voice.voicebox.profiles.is_empty() {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(5.0);
                ui.label(RichText::new("Saved voices").size(13.0).strong());
                for profile in self.voice.voicebox.profiles.clone() {
                    ui.push_id(&profile.id, |ui| {
                        ui.label(RichText::new(&profile.name).size(12.5).strong());
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                profile.language.to_uppercase(),
                                if profile.voice_type == "designed" {
                                    "Designed"
                                } else {
                                    "Cloned"
                                }
                            ))
                            .size(11.5)
                            .color(muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Use for reading").clicked() {
                                self.voice.voice = format!("voicebox:{}", profile.id);
                            }
                            if profile.voice_type == "designed"
                                && ui
                                    .add_enabled(
                                        !self.voice.voicebox.busy,
                                        egui::Button::new("Edit description"),
                                    )
                                    .clicked()
                                && self.voice.voicebox.begin_edit_designed(&profile)
                            {
                                design = true;
                                ui.scroll_to_rect(
                                    egui::Rect::from_min_size(form_top, egui::vec2(1.0, 1.0)),
                                    Some(Align::Min),
                                );
                            }
                        });
                        ui.add_space(7.0);
                    });
                }
            }
        });
        ui.ctx().data_mut(|data| data.insert_temp(mode_id, design));
    }

    fn file_settings(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        ctx: &egui::Context,
        muted: Color32,
    ) {
        heading(
            ui,
            "Files & privacy",
            "Choose exactly which folders appear in your library.",
            muted,
        );
        ui.add_space(16.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Library folders").size(15.0).strong());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if egui_shadcn::Button::new("Add folder…")
                    .variant(egui_shadcn::ButtonVariant::Solid)
                    .size(egui_shadcn::ButtonSize::Sm)
                    .show(ui, &crate::ui_kit::theme(self.dark, Workspace::Home))
                    .clicked()
                {
                    self.pick(true, frame, ctx);
                }
                if egui_shadcn::Button::new("Refresh")
                    .variant(egui_shadcn::ButtonVariant::Outline)
                    .size(egui_shadcn::ButtonSize::Sm)
                    .show(ui, &crate::ui_kit::theme(self.dark, Workspace::Home))
                    .clicked()
                {
                    self.listing.refresh();
                }
            });
            ui.add_space(10.0);
            if self.folders.is_empty() {
                ui.label(
                    RichText::new("No folders selected yet.")
                        .size(12.0)
                        .color(muted),
                );
            } else {
                let mut removed = None;
                for path in &self.folders {
                    ui.push_id(path, |ui| {
                        ui.horizontal(|ui| {
                            let label_width = (ui.available_width() - 82.0).max(100.0);
                            ui.allocate_ui_with_layout(
                                vec2(label_width, 40.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    ui.set_width(label_width);
                                    let name = std::path::Path::new(path)
                                        .file_name()
                                        .and_then(|name| name.to_str())
                                        .unwrap_or(path);
                                    ui.add(
                                        egui::Label::new(RichText::new(name).size(12.5).strong())
                                            .truncate(),
                                    )
                                    .on_hover_text(path);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(path).size(11.0).color(muted),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(path);
                                },
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .small_button("Remove")
                                    .on_hover_text(format!(
                                        "Stop listing {path}. Its files are kept."
                                    ))
                                    .clicked()
                                {
                                    removed = Some(path.clone());
                                }
                            });
                        })
                    });
                    if path != self.folders.last().unwrap_or(path) {
                        ui.separator();
                    }
                }
                if let Some(path) = removed {
                    self.folders.retain(|folder| folder != &path);
                    self.listing.forget(&path);
                }
            }
        });
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Local file handling").size(15.0).strong());
            ui.label(
                RichText::new(
                    "Files open in Reader first. Use Edit to open the original in its editor.",
                )
                .size(12.0),
            );
            ui.add_space(8.0);
            ui.label(
            RichText::new("Polymath lists only folders you choose. Normal use starts no account, cloud sync, or control server.")
                .size(11.0)
                .color(muted),
        );
        });
        #[cfg(target_os = "macos")]
        {
            ui.add_space(12.0);
            settings_card(ui, self.dark, |ui| {
                ui.label(RichText::new("Android phone files").size(15.0).strong());
                ui.add_space(5.0);
                ui.label(
                    RichText::new(
                        "Connect and unlock your phone, then choose File transfer on the phone. Browse phone folders and copy files inside Polymath.",
                    )
                    .size(12.0),
                );
                ui.add_space(10.0);
                if egui_shadcn::Button::new("Browse Android files")
                    .variant(egui_shadcn::ButtonVariant::Outline)
                    .size(egui_shadcn::ButtonSize::Sm)
                    .show(ui, &crate::ui_kit::theme(self.dark, Workspace::Home))
                    .clicked()
                {
                    self.next = Some(Workspace::Android);
                }
            });
        }
    }

    fn info_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, muted: Color32) {
        self.default_apps.poll(ctx);
        if !self.default_apps.loaded && cfg!(target_os = "macos") {
            self.default_apps.start(false, ctx);
        }
        heading(
            ui,
            "Info & defaults",
            if cfg!(target_os = "macos") {
                "Supported files and Finder associations."
            } else {
                "Supported files and default apps."
            },
            muted,
        );
        ui.add_space(11.0);
        let total = crate::workspace::EXTENSIONS.len();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{total} formats"))
                    .size(13.0)
                    .strong()
                    .color(Workspace::Reader.accent(self.dark)),
            );
            ui.label(RichText::new("·").color(muted));
            ui.label(
                RichText::new("Open in Reader first")
                    .size(11.5)
                    .color(muted),
            );
        });
        ui.add_space(14.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Open with Polymath").size(14.0).strong());
            #[cfg(target_os = "macos")]
            {
                let assigned = self
                    .default_apps
                    .report
                    .as_ref()
                    .and_then(|r| r["assigned"].as_u64())
                    .unwrap_or(0);
                let eligible = self
                    .default_apps
                    .report
                    .as_ref()
                    .and_then(|r| r["eligible"].as_u64())
                    .unwrap_or((total - 2) as u64);
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!(
                        "{assigned} of {eligible} eligible types use Polymath in Finder"
                    ))
                    .size(11.5)
                    .color(muted),
                );
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.default_apps.busy,
                            egui::Button::new(RichText::new("Set as default").color(
                                if self.dark {
                                    Color32::BLACK
                                } else {
                                    Color32::WHITE
                                },
                            ))
                            .fill(Workspace::Reader.accent(self.dark))
                            .corner_radius(7),
                        )
                        .on_hover_text(
                            "Ask macOS to make Polymath the default for supported documents",
                        )
                        .clicked()
                    {
                        self.default_apps.start(true, ctx);
                    }
                    if ui
                        .add_enabled(
                            !self.default_apps.busy,
                            egui::Button::new("Refresh").corner_radius(7),
                        )
                        .clicked()
                    {
                        self.default_apps.start(false, ctx);
                    }
                });
                if self.default_apps.busy
                    || self.default_apps.notice.contains("Could not")
                    || self.default_apps.notice.contains("did not")
                {
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new(&self.default_apps.notice)
                            .size(11.0)
                            .color(muted),
                    );
                }
            }
            #[cfg(target_os = "windows")]
            {
                ui.label(
                    RichText::new(
                        "Choose Polymath for supported file types in Windows Default apps.",
                    )
                    .size(11.5)
                    .color(muted),
                );
                if ui.button("Open Default apps").clicked() {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg("ms-settings:defaultapps")
                        .spawn();
                }
            }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            ui.label(RichText::new("Choose Polymath from your device's Open with menu when a mobile build is available.").size(11.5).color(muted));
        });
        ui.add_space(15.0);
        ui.label(
            RichText::new("SUPPORTED FORMATS")
                .size(10.5)
                .strong()
                .color(muted),
        );
        ui.add_space(5.0);
        ui.add_sized(
            [ui.available_width(), 36.0],
            egui::TextEdit::singleline(&mut self.format_filter)
                .hint_text("Find an extension or workspace…")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(7.0);
        let query = self
            .format_filter
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        let mut match_count = 0;
        for group in FORMAT_GROUPS {
            let extensions: Vec<&str> = group.extensions.split_whitespace().collect();
            let matches_group = query.is_empty()
                || group.name.to_ascii_lowercase().contains(&query)
                || group.destination.to_ascii_lowercase().contains(&query);
            let visible: Vec<&str> = if matches_group {
                extensions.clone()
            } else {
                extensions
                    .iter()
                    .copied()
                    .filter(|ext| ext.contains(&query))
                    .collect()
            };
            if visible.is_empty() {
                continue;
            }
            match_count += visible.len();
            settings_card(ui, self.dark, |ui| {
                ui.horizontal(|ui| {
                    let icon = match group.name {
                        "Archives" => {
                            egui::Image::new(egui::include_image!("../assets/icons/archive.svg"))
                                .fit_to_exact_size(vec2(18.0, 18.0))
                                .tint(Workspace::Reader.accent(self.dark))
                        }
                        "Audio" => {
                            egui::Image::new(egui::include_image!("../assets/icons/music.svg"))
                                .fit_to_exact_size(vec2(18.0, 18.0))
                                .tint(Workspace::Reader.accent(self.dark))
                        }
                        _ => crate::icons::image(
                            group.icon,
                            18.0,
                            Workspace::Reader.accent(self.dark),
                        ),
                    };
                    ui.add(icon);
                    ui.label(RichText::new(group.name).size(13.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} format{}",
                                extensions.len(),
                                if extensions.len() == 1 { "" } else { "s" }
                            ))
                            .size(10.5)
                            .color(muted),
                        );
                    });
                });
                ui.label(RichText::new(group.destination).size(11.0).color(muted));
                ui.add_space(7.0);
                egui::Grid::new(("format-extensions", group.name))
                    .num_columns(4)
                    .spacing(vec2(6.0, 6.0))
                    .show(ui, |ui| {
                        for (index, ext) in visible.iter().enumerate() {
                            egui::Frame::new()
                                .fill(if self.dark {
                                    Color32::from_rgb(44, 49, 53)
                                } else {
                                    Color32::from_rgb(235, 239, 241)
                                })
                                .corner_radius(5)
                                .inner_margin(egui::Margin::symmetric(7, 4))
                                .show(ui, |ui| {
                                    ui.set_min_width(82.0);
                                    ui.label(
                                        RichText::new(format!(".{ext}")).size(10.5).monospace(),
                                    );
                                });
                            if index % 4 == 3 {
                                ui.end_row();
                            }
                        }
                    });
            });
            ui.add_space(8.0);
        }
        if match_count == 0 {
            settings_card(ui, self.dark, |ui| {
                ui.label(RichText::new("No matching formats").size(13.0).strong());
                ui.label(
                    RichText::new("Try a file extension such as PDF, or a workspace name.")
                        .size(11.5)
                        .color(muted),
                );
            });
        }
    }
}

struct FormatGroup {
    name: &'static str,
    destination: &'static str,
    icon: &'static str,
    extensions: &'static str,
}
const FORMAT_GROUPS: &[FormatGroup] = &[
    FormatGroup {
        name: "PDF",
        destination: "Reader · PDF Tools for editing",
        icon: "file-text",
        extensions: "pdf",
    },
    FormatGroup {
        name: "E-books",
        destination: "Reader · reflowable EPUB reading",
        icon: "book-open",
        extensions: "epub",
    },
    FormatGroup {
        name: "Archives",
        destination: "Reader · browse and extract",
        icon: "archive",
        extensions: "zip rar 7z",
    },
    FormatGroup {
        name: "Documents",
        destination: "Reader · Writer for editing",
        icon: "file-text",
        extensions: "docx docm dotx dotm doc dot odt rtf txt md",
    },
    FormatGroup {
        name: "Source & structured text",
        destination: "Reader · read only source and SVG preview",
        icon: "code-xml",
        extensions: "py pyi js mjs cjs jsx ts tsx html htm css scss sass less json jsonl yaml yml toml xml svg rs go java kt swift c h cc cpp hpp cs fs fsx php rb pl lua dart r jl scala sql sh bash zsh fish ps1 bat cmd tex mdx vue svelte astro graphql gql proto ini cfg conf properties gradle ipynb",
    },
    FormatGroup {
        name: "Spreadsheets",
        destination: "Reader · Sheets for editing",
        icon: "file-spreadsheet",
        extensions: "xlsx xlsm xltx xltm xlsb ods csv tsv",
    },
    FormatGroup {
        name: "Presentations",
        destination: "Reader · Slides for editing",
        icon: "presentation",
        extensions: "pptx potx ppsx ppt pot pps deckcraft slidecraft",
    },
    FormatGroup {
        name: "Images",
        destination: "Reader · Images for editing",
        icon: "image",
        extensions: "jpg jpeg png tif tiff webp jxl bmp gif dng cr2 cr3 nef arw raf rw2 orf pef srw",
    },
    FormatGroup {
        name: "Audio",
        destination: "Reader · local playback and folder queue",
        icon: "music-2",
        extensions: "mp3 m4a aac wav aiff aif caf flac ogg opus",
    },
    FormatGroup {
        name: "Video",
        destination: "Reader · Video timeline for editing",
        icon: "film",
        extensions: "mp4 m4v mov webm mkv",
    },
];

fn unavailable_voice_settings(ui: &mut egui::Ui, dark: bool, muted: Color32, platform: &str) {
    heading(
        ui,
        "Voice",
        &format!("Speech availability on {platform}"),
        muted,
    );
    settings_card(ui, dark, |ui| {
        ui.label(
            RichText::new(format!(
                "Voice tools are not available in this {platform} build."
            ))
            .strong(),
        );
        ui.label(if platform == "Android" {
            "Voice cloning, voice design and audiobook generation or export require the desktop voice runtime. It is not included in this APK."
        } else {
            "The local voice runtime for cloning, voice design and audiobook generation or export is not included in this Windows package."
        });
        ui.add_space(8.0);
        ui.label(format!(
            "Read aloud and dictation are not connected to {platform} speech services yet."
        ));
    });
}

const VOICE_DESIGN_LANGUAGES: &[&str] =
    &["zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"];

fn voice_engine_status(
    ui: &mut egui::Ui,
    bridge: &crate::voicebox::Bridge,
    engine: &str,
    muted: Color32,
) {
    let Some(model) = bridge.model_status(engine) else {
        ui.label(RichText::new("Model availability is unknown. Refresh the local engine to check required downloads.").size(11.5).color(muted));
        return;
    };
    let state = if !model.available {
        model
            .unavailable_reason
            .clone()
            .unwrap_or_else(|| "Unavailable on this device".into())
    } else if !model.download_state_known {
        "Download status unavailable for this model cache".into()
    } else if model.loaded {
        "Loaded and ready".into()
    } else if model.downloaded {
        "Downloaded locally".into()
    } else if let Some(size) = model.size_mb.filter(|size| size.is_finite() && *size > 0.0) {
        format!(
            "Speech generation requires a model download (about {:.1} GB)",
            size / 1024.0
        )
    } else {
        "Speech generation requires a model download; size not reported".into()
    };
    ui.label(
        RichText::new(format!("{} · {state}", model.display_name))
            .size(11.5)
            .color(muted),
    );
}

fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str, muted: Color32) {
    ui.add_space(4.0);
    ui.label(RichText::new(title).size(21.0).strong());
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).size(11.5).color(muted));
    ui.add_space(3.0);
}

fn theme_option(
    ui: &mut egui::Ui,
    name: &str,
    dark: bool,
    selected: bool,
    width: f32,
) -> egui::Response {
    let chrome = crate::ui_kit::chrome(dark);
    let response = ui.add_sized(
        [width, 104.0],
        egui::Button::new(format!("\n\n\n{name}"))
            .selected(selected)
            .corner_radius(8),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, name)
    });
    let preview = egui::Rect::from_min_size(
        response.rect.min + vec2(10.0, 10.0),
        vec2((response.rect.width() - 20.0).max(0.0), 56.0),
    );
    let painter = ui.painter();
    painter.rect_filled(preview, 4, chrome.canvas);
    painter.rect_stroke(
        preview,
        4,
        egui::Stroke::new(1.0, chrome.line),
        egui::StrokeKind::Inside,
    );
    let rail = egui::Rect::from_min_max(
        preview.min + vec2(1.0, 1.0),
        egui::pos2(
            preview.left() + preview.width() * 0.25,
            preview.bottom() - 1.0,
        ),
    );
    painter.rect_filled(rail, 3, chrome.surface);
    for row in 0..3 {
        let left = preview.left() + preview.width() * 0.34;
        let top = preview.top() + 14.0 + row as f32 * 11.0;
        painter.line_segment(
            [
                egui::pos2(left, top),
                egui::pos2(preview.right() - 12.0, top),
            ],
            egui::Stroke::new(
                3.0,
                if row == 0 {
                    Workspace::Reader.accent(dark)
                } else {
                    chrome.line
                },
            ),
        );
    }
    response.on_hover_text(format!("Use {name} theme"))
}

fn settings_card(ui: &mut egui::Ui, dark: bool, body: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width();
    let chrome = crate::ui_kit::chrome(dark);
    egui::Frame::new()
        .fill(chrome.surface)
        .stroke(egui::Stroke::new(1.0, chrome.line))
        .corner_radius(10)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width((width - 34.0).max(0.0));
            body(ui);
        });
}

fn shortcut_key(ui: &mut egui::Ui, key: &str, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    egui::Frame::new()
        .fill(chrome.surface)
        .stroke(egui::Stroke::new(1.0, chrome.line))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(key).size(13.0).strong());
        });
}

#[cfg(test)]
mod voice_ui_tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };
    use serde_json::json;

    struct VoiceFixture {
        app: Polymath,
        full_page: bool,
    }

    impl eframe::App for VoiceFixture {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            let muted = crate::ui_kit::chrome(false).muted;
            if self.full_page {
                self.app.voice_settings(ui, muted);
            } else {
                self.app.create_voice_settings(ui, muted);
            }
        }
    }

    fn fixture(ctx: &egui::Context) -> VoiceFixture {
        crate::services::install_runtime(ctx).expect("test runtime");
        let mut app = Polymath::new(
            ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        );
        app.voice.voicebox.attempted = true;
        app.voice.voicebox.available = true;
        app.voice.voicebox.models = serde_json::from_value(json!([
            {"model_name":"design-test", "display_name":"Test voice design", "engine":"qwen_voice_design",
             "available":true, "downloaded":false, "size_mb":2048},
            {"model_name":"omni-test", "display_name":"Test OmniVoice", "engine":"omnivoice",
             "available":false, "unavailable_reason":"Not installed in this test"}
        ])).expect("synthetic model metadata");
        VoiceFixture {
            app,
            full_page: false,
        }
    }

    #[test]
    fn settings_escape_cancels_recording_then_closes_without_reaching_reader() {
        let mut harness = Harness::builder().with_size(vec2(1200.0, 800.0))
            .build_eframe(|cc| {
                let mut app = fixture(&cc.egui_ctx).app;
                app.activate(Workspace::Reader, &cc.egui_ctx);
                let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
                app.reader.open_bytes(&cc.egui_ctx, "escape-fixture.pdf", None, pdf.to_vec()).expect("synthetic PDF");
                app.reader.set_full_screen(true);
                app.settings_page = Page::Shortcuts;
                app
            });
        for recording in 0..3 {
            {
                let app = harness.state_mut();
                app.voice.panel_open = true;
                app.recording_reader_shortcut = recording == 0;
                app.clipboard_history.recording_shortcut = recording == 1;
                app.clipboard_history.recording_read_aloud_shortcut = recording == 2;
            }
            harness.run_steps(3);
            assert!(
                harness.query_by_label("Open Reader").is_some(),
                "Settings must be visible over the fullscreen Reader before Escape"
            );
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
            assert!(
                harness.state().voice.panel_open,
                "First Escape must keep Settings open"
            );
            assert!(!harness.state().recording_reader_shortcut);
            assert!(!harness.state().clipboard_history.recording_shortcut);
            assert!(
                !harness
                    .state()
                    .clipboard_history
                    .recording_read_aloud_shortcut
            );
            assert!(
                harness.state().reader.full_screen(),
                "Settings must own Escape ahead of Reader"
            );
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
            assert!(
                !harness.state().voice.panel_open,
                "Second Escape must close Settings"
            );
            assert!(harness.state().reader.full_screen());
            assert_eq!(harness.state().reader.session.docs().len(), 1);
        }
    }

    #[test]
    fn custom_voice_form_switches_modes_and_gates_unavailable_engines() {
        let mut harness = Harness::builder()
            .with_size(vec2(680.0, 1100.0))
            .build_eframe(|cc| fixture(&cc.egui_ctx));
        harness.run_steps(3);
        let reading_voice = harness.state().app.voice.voice.clone();
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Choose audio file…")
                .is_some()
        );
        assert_eq!(harness.query_all_by_label("Voice description").count(), 0);
        assert!(
            harness
                .get_by_role_and_label(Role::Button, "Create cloned voice")
                .accesskit_node()
                .is_disabled()
        );
        harness.state_mut().app.voice.voicebox.name = "Test narrator".into();
        harness.state_mut().app.voice.voicebox.design_prompt = "A clear, calm narrator".into();
        harness.get_by_label("Design from a description").click();
        harness.run_steps(3);
        assert!(harness.query_all_by_label("Voice description").count() > 0);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Choose audio file…")
                .is_none()
        );
        assert!(
            !harness
                .get_by_role_and_label(Role::Button, "Create designed voice")
                .accesskit_node()
                .is_disabled()
        );
        harness.state_mut().app.voice.voicebox.models[0].available = false;
        harness.run_steps(2);
        assert!(
            harness
                .get_by_role_and_label(Role::Button, "Create designed voice")
                .accesskit_node()
                .is_disabled()
        );
        assert_eq!(harness.state().app.voice.voice, reading_voice);
        assert!(
            !harness.state().app.voice.voicebox.busy,
            "Viewing and editing the form must not start the engine"
        );
    }

    #[test]
    fn designed_profile_edit_keeps_saved_voice_until_explicit_save() {
        let mut harness = Harness::builder().with_size(vec2(680.0, 1100.0))
            .build_eframe(|cc| {
                let mut fixture = fixture(&cc.egui_ctx);
                fixture.app.voice.voicebox.profiles = serde_json::from_value(json!([
                    {"id":"design-fixture", "name":"Saved narrator", "language":"en", "voice_type":"designed",
                     "default_engine":"qwen_voice_design", "design_prompt":"A calm, warm narrator"}
                ])).expect("synthetic profile");
                fixture
            });
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Edit description")
            .click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().app.voice.voicebox.editing_design.as_deref(),
            Some("design-fixture")
        );
        assert_eq!(
            harness.state().app.voice.voicebox.design_prompt,
            "A calm, warm narrator"
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Save voice changes")
                .is_some()
        );
        harness.state_mut().app.voice.voicebox.design_prompt = "Unsaved change".into();
        harness
            .get_by_role_and_label(Role::Button, "Cancel editing")
            .click();
        harness.run_steps(3);
        assert!(harness.state().app.voice.voicebox.editing_design.is_none());
        assert_eq!(
            harness.state().app.voice.voicebox.profiles[0]
                .design_prompt
                .as_deref(),
            Some("A calm, warm narrator")
        );
        assert!(!harness.state().app.voice.voicebox.busy);
    }

    #[test]
    fn windows_voice_settings_show_availability_without_unusable_actions() {
        let mut harness = Harness::builder()
            .with_size(vec2(420.0, 500.0))
            .build_ui(|ui| {
                unavailable_voice_settings(
                    ui,
                    false,
                    crate::ui_kit::chrome(false).muted,
                    "Windows",
                );
            });
        harness.run_steps(3);
        let availability =
            harness.get_by_label("Voice tools are not available in this Windows build.");
        assert!(
            harness
                .ctx
                .content_rect()
                .contains_rect(availability.rect())
        );
        assert_eq!(harness.query_all_by_role(Role::Button).count(), 0);
    }

    #[test]
    fn android_voice_settings_explain_missing_runtime_without_starting_it() {
        let mut harness = Harness::builder()
            .with_size(vec2(360.0, 720.0))
            .build_eframe(|cc| {
                let mut fixture = fixture(&cc.egui_ctx);
                fixture.full_page = true;
                fixture.app.mobile.enabled = true;
                fixture.app.voice.voicebox.attempted = false;
                fixture
            });
        harness.run_steps(3);
        let availability =
            harness.get_by_label("Voice tools are not available in this Android build.");
        assert!(
            harness
                .ctx
                .content_rect()
                .contains_rect(availability.rect())
        );
        for label in [
            "Refresh local voices and engines",
            "Create cloned voice",
            "Create designed voice",
            "Speak text",
            "Read PDF",
        ] {
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, label)
                    .is_none()
            );
        }
        assert!(!harness.state().app.voice.voicebox.attempted);
        assert!(!harness.state().app.voice.voicebox.busy);
    }
}

#[cfg(test)]
mod format_tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn format_page_covers_every_reader_extension_once() {
        let listed: Vec<&str> = FORMAT_GROUPS
            .iter()
            .flat_map(|group| group.extensions.split_whitespace())
            .collect();
        let unique: HashSet<&str> = listed.iter().copied().collect();
        let reader: HashSet<&str> = crate::workspace::EXTENSIONS.iter().copied().collect();
        assert_eq!(unique, reader);
        assert_eq!(listed.len(), unique.len());
        assert!(unique.contains("html") && unique.contains("htm"));
    }

    #[test]
    fn reader_shortcut_keeps_control_distinct_from_command_alias() {
        let control = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        assert_eq!(
            shortcut_from_key(egui::Key::R, control).as_deref(),
            Some("ctrl+r")
        );
        let control_command = egui::Modifiers {
            mac_cmd: true,
            ..control
        };
        assert_eq!(
            shortcut_from_key(egui::Key::R, control_command).as_deref(),
            Some("ctrl+cmd+r")
        );
        assert_eq!(
            shortcut_from_key(egui::Key::R, egui::Modifiers::COMMAND).as_deref(),
            Some("cmd+r")
        );
    }

    #[test]
    fn reader_shortcut_keeps_common_edit_keys_available() {
        assert_eq!(
            reader_shortcut_allowed("cmd+r"),
            !cfg!(target_os = "windows")
        );
        assert_eq!(
            reader_shortcut_allowed("shift+cmd+r"),
            !cfg!(target_os = "windows")
        );
        assert!(reader_shortcut_allowed("ctrl+option+k"));
        if cfg!(target_os = "windows") {
            assert!(reader_shortcut_allowed("ctrl+r"));
            assert!(!reader_shortcut_allowed("ctrl+c"));
            assert!(!reader_shortcut_allowed("ctrl+shift+o"));
        }
        assert!(!reader_shortcut_allowed("cmd+s"));
        assert!(!reader_shortcut_allowed("shift+cmd+o"));
        assert!(!reader_shortcut_allowed("cmd+1"));
        assert!(!reader_shortcut_allowed("cmd+cmd+r"));
    }
}

fn reader_shortcut_label(ctx: &egui::Context, shortcut: &str) -> String {
    let mut parts = shortcut.split('+');
    let Some(key) = parts
        .next_back()
        .and_then(|key| egui::Key::from_name(&key.to_ascii_uppercase()))
    else {
        return shortcut.to_owned();
    };
    let mut modifiers = egui::Modifiers::NONE;
    for part in parts {
        match part {
            "ctrl" => modifiers.ctrl = true,
            "option" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            "cmd" => modifiers.mac_cmd = true,
            _ => return shortcut.to_owned(),
        }
    }
    ctx.format_shortcut(&egui::KeyboardShortcut::new(modifiers, key))
}

pub(crate) fn shortcut_from_key(key: egui::Key, modifiers: egui::Modifiers) -> Option<String> {
    if !modifiers.command && !modifiers.alt && !modifiers.ctrl {
        return None;
    }
    let raw = format!("{key:?}").to_ascii_lowercase();
    let letter = if raw.len() == 1
        && raw
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        raw
    } else if let Some(digit) = raw.strip_prefix("num")
        && digit.len() == 1
        && digit.chars().all(|character| character.is_ascii_digit())
    {
        digit.to_owned()
    } else {
        return None;
    };
    let mut parts = Vec::new();
    if modifiers.ctrl {
        parts.push("ctrl");
    }
    if modifiers.alt {
        parts.push("option");
    }
    if modifiers.shift {
        parts.push("shift");
    }
    // On Windows/Linux egui aliases physical Ctrl as `command` as well.
    // Keep the saved shortcut physical; only a separate Command key adds cmd.
    if modifiers.mac_cmd || (modifiers.command && !modifiers.ctrl) {
        parts.push("cmd");
    }
    parts.push(&letter);
    Some(parts.join("+"))
}

pub(crate) fn reader_shortcut_allowed(shortcut: &str) -> bool {
    let parts: Vec<_> = shortcut.split('+').collect();
    let Some((&letter, modifiers)) = parts.split_last() else {
        return false;
    };
    if modifiers.is_empty()
        || letter.len() != 1
        || !letter.bytes().all(|byte| byte.is_ascii_lowercase())
    {
        return false;
    }
    let mut last_rank = 0;
    for modifier in modifiers {
        let rank = match *modifier {
            "ctrl" => 1,
            "option" => 2,
            "shift" => 3,
            "cmd" => 4,
            _ => return false,
        };
        if rank <= last_rank {
            return false;
        }
        last_rank = rank;
    }
    let editing_modifier = if cfg!(target_os = "windows") {
        if modifiers.contains(&"cmd") {
            return false;
        }
        "ctrl"
    } else {
        "cmd"
    };
    if modifiers.contains(&editing_modifier) && matches!(letter, "o" | "q") {
        return false;
    }
    !(modifiers.len() == 1
        && modifiers[0] == editing_modifier
        && matches!(
            letter,
            "a" | "c" | "f" | "n" | "p" | "s" | "v" | "w" | "x" | "z"
        ))
}

fn open_privacy_pane(pane: &str) -> Result<(), String> {
    let url = format!("x-apple.systempreferences:com.apple.preference.security?{pane}");
    let status = std::process::Command::new("/usr/bin/open")
        .arg("-a")
        .arg("System Settings")
        .arg(url)
        .status()
        .map_err(|error| format!("Could not open System Settings: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Could not open System Settings. Open Privacy & Security manually.".to_owned())
    }
}
