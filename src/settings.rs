//! One place for Polymath-wide preferences and local access.
use crate::{Polymath, Workspace, voice::Voice};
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
                                        let icon = pdfcraft_ui_egui::icons::image(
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
                                    Page::Appearance => self.appearance_settings(ui, ctx, muted),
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
        if close_clicked || (!shortcut_was_recording && modal.should_close()) {
            open = false;
        }
        if !open || self.settings_page != Page::Shortcuts {
            self.recording_reader_shortcut = false;
            self.clipboard_history.recording_shortcut = false;
            self.clipboard_history.recording_read_aloud_shortcut = false;
            self.reader_shortcut_warning.clear();
        }
        self.voice.panel_open = open;
    }

    fn appearance_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, muted: Color32) {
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
    }

    fn clipboard_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, muted: Color32) {
        let chrome = crate::ui_kit::chrome(self.dark);
        let accent = Workspace::Reader.accent(self.dark);
        let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        heading(
            ui,
            "Clipboard History",
            "Your pinned clips and recent copies, ready in any app.",
            muted,
        );
        ui.add_space(18.0);
        settings_card(ui, self.dark, |ui| {
            ui.horizontal(|ui| {
                ui.add(pdfcraft_ui_egui::icons::image("copy", 21.0, accent));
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
                RichText::new("The panel has search, type filters, preview, Pin, Copy, Paste and Clear recents. Password-manager clips marked concealed are skipped.")
                    .size(12.0)
                    .color(muted),
            );
        });
    }

    fn shortcut_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        heading(
            ui,
            "Shortcuts",
            "Choose keys for Polymath and actions across your Mac.",
            muted,
        );
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Open Reader").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new("Open Reader from any app, even when the window is closed. ⌘1 works inside Polymath.")
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                shortcut_key(
                    ui,
                    &crate::clipboard_history::ClipboardHistory::format_shortcut(
                        &self.reader_shortcut,
                    ),
                    self.dark,
                );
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
                            } else if shortcut == self.clipboard_history.shortcut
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
            ui.add_space(7.0);
            ui.label(
                RichText::new(&self.clipboard_history.reader_status)
                    .size(11.0)
                    .color(muted),
            );
        });
        ui.add_space(12.0);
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
                    RichText::new("Press ⌘, ⌥ or ⌃ with a letter or number, using a different key from Reader and Read aloud. Esc cancels.")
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
                            if shortcut != self.clipboard_history.read_aloud_shortcut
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
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Read selection aloud").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new("Select text in Polymath or another app, then press the shortcut. The menu bar keeps it available when the window is closed.")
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
                    RichText::new("Press ⌘, ⌥ or ⌃ with a letter or number, using a different key from Reader and Clipboard History. Esc cancels.")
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
                            if shortcut != self.clipboard_history.shortcut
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
        ui.add_space(12.0);
        settings_card(ui, self.dark, |ui| {
            ui.label(RichText::new("Dictate anywhere").size(15.0).strong());
            ui.add_space(4.0);
            ui.label(
                RichText::new("Hold both keys, speak, then release to insert the text.")
                    .size(11.5)
                    .color(muted),
            );
            ui.add_space(9.0);
            let previous = self.global_dictation.shortcut.clone();
            egui::ComboBox::from_id_salt("global-dictation-shortcut")
                .selected_text(self.global_dictation.display_shortcut())
                .show_ui(ui, |ui| {
                    for (keys, label) in [
                        ("cmd+option", "⌘ + ⌥"),
                        ("ctrl+option", "⌃ + ⌥"),
                        ("ctrl+shift", "⌃ + ⇧"),
                        ("option+shift", "⌥ + ⇧"),
                        ("cmd+shift", "⌘ + ⇧"),
                    ] {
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
        });
        ui.add_space(10.0);
        ui.label(
            RichText::new("Changes are saved automatically and take effect immediately.")
                .size(11.0)
                .color(muted),
        );
    }

    fn voice_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        self.voice.voicebox.poll(ui.ctx());
        heading(ui, "Voice", "Speech tools that stay on this Mac.", muted);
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
                let icon = pdfcraft_ui_egui::icons::image(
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
            self.read_aloud_settings(ui, muted);
            return;
        }
        self.dictation_settings(ui, muted);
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
                    ui.add(pdfcraft_ui_egui::icons::image("mic", 20.0, accent));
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
                ui.add(pdfcraft_ui_egui::icons::image(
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
                        .show(ui, &switch_theme)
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
        });
    }

    fn read_aloud_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        if !self.voice.voicebox.attempted {
            self.voice.voicebox.refresh(ui.ctx());
        }
        let accent = Workspace::Reader.accent(self.dark);
        let switch_theme = crate::ui_kit::theme(self.dark, Workspace::Reader);
        settings_card(ui, self.dark, |ui| {
            ui.horizontal(|ui| {
                ui.add(pdfcraft_ui_egui::icons::image("book-open", 18.0, accent));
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
                .map(|view| view.current + 1)
                .unwrap_or(1);
            ui.add_space(10.0);
            let voice_label = ui.label(RichText::new("Reading voice").size(12.0).strong());
            let selected_voice = crate::voicebox::profile_id(&self.voice.voice)
                .and_then(|id| {
                    self.voice
                        .voicebox
                        .profiles
                        .iter()
                        .find(|profile| profile.id == id)
                })
                .map(|profile| format!("{} · Cloned", profile.name))
                .unwrap_or_else(|| {
                    if crate::voicebox::profile_id(&self.voice.voice).is_some() {
                        "Saved cloned voice".into()
                    } else if self.voice.voice.is_empty() {
                        "No installed voices".into()
                    } else {
                        self.voice.voice.clone()
                    }
                });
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
                            if !self.voice.voicebox.profiles.is_empty() {
                                ui.separator();
                                ui.label(RichText::new("CLONED VOICES").size(10.0).color(muted));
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
            if self.voice.voice == crate::voice::POCKET_VOICE {
                ui.label(
                    RichText::new("Fast local playback · 0.85× pace")
                        .size(11.5)
                        .color(muted),
                );
            } else if crate::voicebox::profile_id(&self.voice.voice).is_none() {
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
                    .add_enabled_ui(active_pdf && !self.voice.voice.is_empty(), |ui| {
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
                    let page = self.reader.views[index].current;
                    self.voice.narration.start(
                        doc.export_source(),
                        page,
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
                .add_enabled_ui(
                    !self.voice.tts_text.trim().is_empty() && !self.voice.voice.is_empty(),
                    |ui| {
                        egui_shadcn::Button::new("Speak text")
                            .variant(egui_shadcn::ButtonVariant::Solid)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &switch_theme)
                    },
                )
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
        ui.add_space(12.0);
        egui::CollapsingHeader::new(RichText::new("Create a custom voice").strong())
            .id_salt("settings-create-voice")
            .default_open(false)
            .show(ui, |ui| self.create_voice_settings(ui, muted));
    }

    fn create_voice_settings(&mut self, ui: &mut egui::Ui, muted: Color32) {
        let accent = Workspace::Reader.accent(self.dark);
        settings_card(ui, self.dark, |ui| {
            let can_create = self.voice.voicebox.available
                && !self.voice.voicebox.busy
                && self.voice.voicebox.sample.is_some()
                && !self.voice.voicebox.name.trim().is_empty()
                && !self.voice.voicebox.reference_text.trim().is_empty()
                && self.voice.voicebox.consent;
            ui.horizontal(|ui| {
                ui.add(pdfcraft_ui_egui::icons::image("mic", 20.0, accent));
                ui.label(RichText::new("Create a voice").size(17.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(can_create, egui::Button::new("Create voice").fill(accent))
                        .clicked()
                    {
                        self.voice.voicebox.clone_voice(ui.ctx());
                    }
                });
            });
            ui.add_space(7.0);
            ui.label(RichText::new("Use a clear 10–30 second sample of a voice you have permission to use. Profiles and recordings stay in Polymath.").size(12.5).color(muted));
            if !self.voice.voicebox.notice.is_empty() {
                ui.add_space(9.0);
                ui.horizontal_wrapped(|ui| {
                    if self.voice.voicebox.busy {
                        ui.spinner();
                    }
                    ui.label(RichText::new(&self.voice.voicebox.notice).size(12.0).color(
                        if self.voice.voicebox.available {
                            accent
                        } else {
                            muted
                        },
                    ));
                    if self.voice.voicebox.attempted
                        && !self.voice.voicebox.available
                        && !self.voice.voicebox.busy
                        && ui.button("Retry engine").clicked()
                    {
                        self.voice.voicebox.refresh(ui.ctx());
                    }
                });
            }
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(13.0);
            ui.columns(2, |columns| {
                columns[0].label(RichText::new("Voice name").size(12.0).strong());
                columns[0].add(
                    egui::TextEdit::singleline(&mut self.voice.voicebox.name)
                        .hint_text("My reading voice")
                        .desired_width(f32::INFINITY),
                );
                columns[1].label(RichText::new("Language").size(12.0).strong());
                egui::ComboBox::from_id_salt("voicebox-clone-language")
                    .width(columns[1].available_width().max(140.0))
                    .selected_text(match self.voice.voicebox.language.as_str() {
                        "en" => "English",
                        "hi" => "Hindi",
                        "es" => "Spanish",
                        "fr" => "French",
                        "de" => "German",
                        "it" => "Italian",
                        "pt" => "Portuguese",
                        "ar" => "Arabic",
                        "ja" => "Japanese",
                        "ko" => "Korean",
                        "zh" => "Chinese",
                        _ => "Select language",
                    })
                    .show_ui(&mut columns[1], |ui| {
                        for (label, code) in [
                            ("English", "en"),
                            ("Hindi", "hi"),
                            ("Spanish", "es"),
                            ("French", "fr"),
                            ("German", "de"),
                            ("Italian", "it"),
                            ("Portuguese", "pt"),
                            ("Arabic", "ar"),
                            ("Japanese", "ja"),
                            ("Korean", "ko"),
                            ("Chinese", "zh"),
                        ] {
                            ui.selectable_value(
                                &mut self.voice.voicebox.language,
                                code.into(),
                                label,
                            );
                        }
                    });
            });
            ui.add_space(11.0);
            ui.label(RichText::new("Voice sample").size(12.0).strong());
            ui.horizontal_wrapped(|ui| {
                if ui.button("Choose audio file…").clicked() {
                    self.voice.voicebox.choose_sample(ui.ctx());
                }
                let sample = self
                    .voice
                    .voicebox
                    .sample
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_else(|| "WAV, MP3, M4A, FLAC or OGG".into());
                ui.label(RichText::new(sample).size(12.0).color(muted));
            });
            ui.add_space(11.0);
            ui.label(
                RichText::new("Words spoken in the sample")
                    .size(12.0)
                    .strong(),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.voice.voicebox.reference_text)
                    .hint_text("Enter the exact words in the recording")
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(9.0);
            ui.checkbox(
                &mut self.voice.voicebox.consent,
                "I have permission to use this voice",
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(if self.voice.voicebox.language == "en" {
                    "First playback downloads local voice weights (about 1.4 GB)."
                } else {
                    "First playback downloads a ~3 GB multilingual model."
                })
                .size(11.5)
                .color(muted),
            );
            if !self.voice.voicebox.profiles.is_empty() {
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(9.0);
                ui.label(RichText::new("Saved voices").size(12.0).strong());
                for profile in &self.voice.voicebox.profiles {
                    if profile.voice_type != "cloned" {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&profile.name).size(12.5));
                        ui.label(
                            RichText::new(profile.language.to_uppercase())
                                .size(11.0)
                                .color(muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Use for reading").clicked() {
                                self.voice.voice = format!("voicebox:{}", profile.id);
                            }
                        });
                    });
                }
            }
        });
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
            "Supported files and Finder associations.",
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
                        _ => pdfcraft_ui_egui::icons::image(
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
        extensions: "pptx potx ppsx deckcraft",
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
    fn reader_shortcut_keeps_common_edit_keys_available() {
        assert!(reader_shortcut_allowed("cmd+r"));
        assert!(reader_shortcut_allowed("shift+cmd+r"));
        assert!(reader_shortcut_allowed("ctrl+option+k"));
        assert!(!reader_shortcut_allowed("cmd+s"));
        assert!(!reader_shortcut_allowed("shift+cmd+o"));
        assert!(!reader_shortcut_allowed("cmd+1"));
        assert!(!reader_shortcut_allowed("cmd+cmd+r"));
    }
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
    if modifiers.command {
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
    if modifiers.contains(&"cmd") && matches!(letter, "o" | "q") {
        return false;
    }
    !(modifiers.len() == 1
        && modifiers[0] == "cmd"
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
