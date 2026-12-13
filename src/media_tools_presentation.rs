//! Original Polymath task cards and contextual media forms.
use super::*;
use egui::{FontId, Rect, Role, Sense, Stroke, StrokeKind, WidgetInfo};
impl MediaTools {
    pub(super) fn save_action_label(&self) -> &'static str {
        if self.is_animation() {
            if self.kind() == Some(Kind::GifFrames) {
                if self.animation.options.extract_all {
                    "Save frames ZIP…"
                } else {
                    "Save frame…"
                }
            } else {
                "Save GIF…"
            }
        } else if self.is_generator() || self.is_finish() || self.kind() == Some(Kind::Normalize) {
            "Save WAV…"
        } else if self.kind() == Some(Kind::Spectrogram) {
            "Save image…"
        } else if self.is_frame_tool() && self.output_extension() != "zip" {
            "Save image…"
        } else if self.output_extension() == "png"
            && matches!(
                self.kind(),
                Some(Kind::Waveform | Kind::AudioInspect | Kind::Inspect)
            )
        {
            "Save waveform…"
        } else if matches!(self.kind(), Some(Kind::Inspect | Kind::AudioInspect)) {
            "Save report…"
        } else {
            "Save a copy…"
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, mobile: bool) {
        self.tick(ui.ctx());
        if (self.is_generator()
            || self.is_single_audio_task()
            || self.kind() == Some(Kind::AudioInspect))
            && !ui.ctx().egui_wants_keyboard_input()
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|m| m.top_modal_layer().is_some())
            && ui
                .ctx()
                .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
        {
            if self.playback.is_busy() {
                self.stop_playback();
            } else if let Err(e) = self.play_selection() {
                self.notice = Some(e);
            }
        }
        let colors = ui_kit::chrome(dark);
        ui.painter().rect_filled(ui.max_rect(), 0, colors.canvas);
        egui::Frame::new()
            .fill(colors.canvas)
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                let compact = mobile || ui.available_width() < 680.0;
                ui.spacing_mut().interact_size.y = if compact { 44.0 } else { 36.0 };
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.spacing_mut().button_padding = if compact {
                    vec2(8.0, 6.0)
                } else {
                    vec2(10.0, 6.0)
                };
                ui.visuals_mut().selection.bg_fill =
                    crate::Workspace::Video.accent(dark).gamma_multiply(0.14);
                ui.visuals_mut().selection.stroke = Stroke::new(1.0, colors.ink);
                #[cfg(target_os = "android")]
                {
                    ui.heading("Media tools");
                    ui.label("This local file workflow is currently available on desktop.");
                    return;
                }
                let Some(index) = self.selected else {
                    self.library_ui(ui, dark);
                    return;
                };
                let tool = &TOOLS[index];
                self.actions_ui(ui, frame, tool, dark, compact);
                egui::ScrollArea::vertical()
                    .id_salt("media-tools-body")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            if compact {
                                if ui
                                    .add_enabled(
                                        !self.is_busy(),
                                        egui::Button::new("All media tools"),
                                    )
                                    .clicked()
                                {
                                    let _ = self.browse();
                                }
                                ui.add_space(2.0);
                                ui.label(RichText::new(tool.name).size(25.0).strong());
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .add_enabled(
                                            !self.is_busy(),
                                            egui::Button::new("All media tools"),
                                        )
                                        .clicked()
                                    {
                                        let _ = self.browse();
                                    }
                                    ui.label(RichText::new(tool.name).size(25.0).strong());
                                });
                            }
                            ui.label(RichText::new(tool.detail).color(colors.muted));
                            ui.add_space(6.0);
                            if let Some(notice) = &self.notice {
                                egui::Frame::new()
                                    .fill(colors.surface)
                                    .stroke(Stroke::new(1.0, ui.visuals().error_fg_color))
                                    .corner_radius(9)
                                    .inner_margin(12)
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("Task needs attention").strong());
                                        ui.label(notice);
                                    });
                                ui.add_space(10.0);
                            }
                            if !self.is_generator() {
                                self.sources_ui(ui, frame, dark);
                            }
                            ui.add_space(6.0);
                            let before = self.settings_key();
                            if ui.available_width() >= 760.0 {
                                ui.columns(2, |columns| {
                                    columns[0].with_layout(
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            ui.add_enabled_ui(!self.is_busy(), |ui| {
                                                self.options_ui(ui, tool, dark)
                                            });
                                        },
                                    );
                                    columns[1].with_layout(
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| self.result_ui(ui, tool, dark),
                                    );
                                });
                            } else {
                                ui.add_enabled_ui(!self.is_busy(), |ui| {
                                    self.options_ui(ui, tool, dark)
                                });
                                ui.add_space(8.0);
                                self.result_ui(ui, tool, dark);
                            }
                            if before != self.settings_key() {
                                self.invalidate();
                            }
                            if self.is_single_audio_task() || tool.kind == Kind::AudioInspect {
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    if self.playback.is_busy() {
                                        if ui.button("Stop playback").clicked() {
                                            self.stop_playback();
                                        }
                                    } else {
                                        if !self.is_generator()
                                            && ui
                                                .add_enabled(
                                                    !self.is_busy() && !self.sources.is_empty(),
                                                    egui::Button::new("Play original"),
                                                )
                                                .clicked()
                                        {
                                            if let Err(e) = self.play_original() {
                                                self.notice = Some(e);
                                            }
                                        }
                                        if (self.is_generator() || self.is_audio_export())
                                            && ui
                                                .add_enabled(
                                                    !self.is_busy()
                                                        && (self.is_generator()
                                                            || !self.sources.is_empty()),
                                                    egui::Button::new(if self.is_generator() {
                                                        "Play"
                                                    } else if matches!(
                                                        tool.kind,
                                                        Kind::Normalize
                                                            | Kind::Reverse
                                                            | Kind::RemoveSilence
                                                            | Kind::Fade
                                                            | Kind::Channels
                                                            | Kind::Convert
                                                            | Kind::Speed
                                                            | Kind::Tempo
                                                            | Kind::Pitch
                                                    ) {
                                                        "Play result"
                                                    } else {
                                                        "Play selection"
                                                    }),
                                                )
                                                .on_hover_text(
                                                    "Listen to the result with these settings",
                                                )
                                                .clicked()
                                        {
                                            if let Err(e) = self.play_selection() {
                                                self.notice = Some(e);
                                            }
                                        }
                                    }
                                    ui.label(
                                        RichText::new("Space · preview up to 30 seconds")
                                            .small()
                                            .color(colors.muted),
                                    );
                                });
                            }
                        });
                    });
            });
    }
    fn actions_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        tool: &Tool,
        dark: bool,
        compact: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        egui::Panel::bottom("media-tools-actions")
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if self.is_busy() {
                        ui.spinner();
                        ui.label(if self.playback.is_busy() {
                            self.playback.status()
                        } else {
                            &self.status
                        });
                        if ui.button(if self.is_generator() && self.playback.is_busy(){"Stop playback"}else{"Cancel task"}).clicked() {
                            let _ = self.cancel();
                        }
                    } else {
                        if self.is_generator() && ui.add_enabled(self.generate_request(PathBuf::new()).is_ok(),egui::Button::new("Play")).on_hover_text("Listen to the first 30 seconds; playback never starts automatically").clicked() {if let Err(e)=self.play_selection(){self.notice=Some(e);}}
                        if !self.is_generator() && ui.add_enabled(if self.is_animation() { self.animation_request().is_ok() } else { !self.sources.is_empty() }, egui::Button::new(
                            if self.is_animation() { "Inspect animation" } else if tool.kind == Kind::Join { "Inspect files" } else { "Inspect media" }
                        )).clicked() {
                            if let Err(e) = self.start_inspect(ui.ctx()) { self.notice = Some(e); }
                        }
                        let can_save = if self.is_animation() { self.animation_request().is_ok() } else if self.is_generator() { self.generate_request(PathBuf::new()).is_ok() } else if tool.kind == Kind::Join {
                            self.sources.len() >= 2
                        } else {
                            !self.sources.is_empty()
                        };
                        if ui.add_enabled(can_save, egui::Button::new(
                            RichText::new(self.save_action_label()).color(
                                if dark { egui::Color32::BLACK } else { egui::Color32::WHITE }
                            )
                        ).fill(crate::Workspace::Video.accent(dark))).clicked() {
                            if let Err(e) = self.save_copy(frame, ui.ctx()) { self.notice = Some(e); }
                        }
                    }
                    if !compact {
                        ui.label(RichText::new(if self.is_generator(){"New WAV · existing files kept"}else{"New copies · originals kept"}).small().color(colors.muted))
                            .on_hover_text("Source files stay unchanged. Existing destination files are never replaced.");
                    }
                });
                if compact {
                    ui.scope(|ui| {
                        ui.spacing_mut().interact_size.y = 0.0;
                        ui.label(RichText::new(if self.is_generator(){"New WAV · existing files kept"}else{"New copies · originals kept"}).small().color(colors.muted))
                            .on_hover_text("Source files stay unchanged. Existing destination files are never replaced.");
                    });
                }
                ui.add_space(2.0);
            });
    }

    fn library_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        let colors = ui_kit::chrome(dark);
        egui::ScrollArea::vertical()
            .id_salt("media-tools-library")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.heading("Media tools");
                ui.label(
                    RichText::new(format!(
                        "{} local tasks · create, inspect and edit",
                        enabled_tools().count()
                    ))
                    .color(colors.muted),
                );
                ui.add_space(6.0);
                let label = ui.label("Search media tools");
                ui.add_sized(
                    [ui.available_width(), ui.spacing().interact_size.y],
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Trim, audio, metadata…")
                        .char_limit(100),
                )
                .labelled_by(label.id);
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    for group in [
                        "All tools",
                        "Video",
                        "Audio",
                        "Animation",
                        "Generate",
                        "Inspect",
                    ] {
                        if group != "All tools" && !enabled_tools().any(|tool| tool.group == group)
                        {
                            continue;
                        }
                        let active = if group == "All tools" {
                            self.group.is_empty()
                        } else {
                            self.group == group
                        };
                        if ui
                            .add(
                                egui::Button::new(group)
                                    .selected(active)
                                    .fill(if active {
                                        crate::Workspace::Video.accent(dark).gamma_multiply(0.14)
                                    } else {
                                        colors.surface
                                    })
                                    .corner_radius(8)
                                    .stroke(Stroke::new(
                                        1.0,
                                        if active {
                                            crate::Workspace::Video.accent(dark)
                                        } else {
                                            colors.line
                                        },
                                    )),
                            )
                            .clicked()
                        {
                            self.group = if group == "All tools" {
                                String::new()
                            } else {
                                group.into()
                            };
                        }
                    }
                    if !self.query.is_empty() || !self.group.is_empty() {
                        if ui.button("Clear filters").clicked() {
                            self.query.clear();
                            self.group.clear();
                        }
                    }
                });
                let query = self.query.to_lowercase();
                let words: Vec<_> = query.split_whitespace().collect();
                let mut count = 0;
                for group in ["Video", "Audio", "Animation", "Generate", "Inspect"] {
                    if !self.group.is_empty() && self.group != group {
                        continue;
                    }
                    let filtered: Vec<_> = enabled_tools()
                        .filter(|t| {
                            t.group == group
                                && words.iter().all(|w| {
                                    format!("{} {} {}", t.name, t.detail, t.id)
                                        .to_lowercase()
                                        .contains(w)
                                })
                        })
                        .collect();
                    if filtered.is_empty() {
                        continue;
                    }
                    count += filtered.len();
                    ui.add_space(8.0);
                    ui.label(RichText::new(group).size(18.0).strong());
                    ui.add_space(2.0);
                    let columns = if ui.available_width() >= 680.0 { 2 } else { 1 };
                    for pair in filtered.chunks(columns) {
                        ui.columns(columns, |uis| {
                            let layouts: Vec<_> = uis
                                .iter()
                                .zip(pair)
                                .map(|(ui, t)| card_layout(ui, t, dark))
                                .collect();
                            let height = layouts.iter().map(|l| l.2).fold(0.0, f32::max);
                            for ((ui, tool), (title, detail, _)) in
                                uis.iter_mut().zip(pair).zip(layouts)
                            {
                                if card(ui, tool, title, detail, height, dark).clicked() {
                                    let _ = self.select(tool.id);
                                }
                            }
                        });
                        ui.add_space(8.0);
                    }
                }
                if count == 0 {
                    ui.add_space(20.0);
                    ui.heading("No media tools found");
                    ui.label("Try audio, trim or inspect, or clear the filters.");
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new(
                        "Sound generators run locally in Rust. File processing uses local FFmpeg.",
                    )
                    .small()
                    .color(colors.muted),
                );
            });
    }
    fn sources_ui(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        if self.kind() == Some(Kind::GifMaker) {
            self.animation_sources_ui(ui, frame, dark);
            return;
        }
        let colors = ui_kit::chrome(dark);
        let join = self.kind() == Some(Kind::Join);
        if !join && self.sources.len() == 1 {
            self.single_source_ui(ui, frame, dark);
            return;
        }
        panel(ui, dark, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(if join { "Clip order" } else { "Source files" }).strong());
                if ui
                    .add_enabled(!self.is_busy(), egui::Button::new("Add files…"))
                    .clicked()
                {
                    if let Err(e) = self.pick_files(frame, ui.ctx()) {
                        self.notice = Some(e);
                    }
                }
                if self.sources.len() > 1 {
                    if ui
                        .add_enabled(!self.is_busy(), egui::Button::new("Clear files"))
                        .clicked()
                    {
                        let _ = self.clear_queue();
                    }
                }
            });
            if self.sources.is_empty() {
                ui.add_space(10.0);
                ui.label("Choose a video or audio file to begin.");
                return;
            }
            let busy = self.is_busy();
            let mut open_path = None;
            let mut choose = None;
            let mut remove = None;
            let mut movement = None;
            egui::ScrollArea::vertical()
                .id_salt("media-source-list")
                .max_height(196.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (index, source) in self.sources.iter().enumerate() {
                        ui.push_id(index, |ui| {
                            ui.add_space(5.0);
                            let title = if join {
                                format!("{}. {}", index + 1, file_name(&source.path))
                            } else {
                                file_name(&source.path)
                            };
                            if ui
                                .add_enabled(
                                    !busy,
                                    egui::Button::new(title)
                                        .selected(index == self.active)
                                        .fill(if index == self.active {
                                            crate::Workspace::Video
                                                .accent(dark)
                                                .gamma_multiply(0.14)
                                        } else {
                                            colors.surface
                                        })
                                        .stroke(Stroke::new(
                                            1.0,
                                            if index == self.active {
                                                crate::Workspace::Video.accent(dark)
                                            } else {
                                                colors.line
                                            },
                                        ))
                                        .wrap()
                                        .min_size(vec2(
                                            ui.available_width(),
                                            ui.spacing().interact_size.y,
                                        )),
                                )
                                .clicked()
                            {
                                choose = Some(index);
                            }
                            if let Some(info) = &source.info {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}",
                                        duration(info.duration),
                                        bytes(info.size_bytes)
                                    ))
                                    .small()
                                    .color(colors.muted),
                                );
                            } else {
                                ui.label(
                                    RichText::new("Not inspected").small().color(colors.muted),
                                );
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add_enabled(!busy, egui::Button::new("Open source"))
                                    .clicked()
                                {
                                    open_path = Some(source.path.clone());
                                }
                                if join {
                                    if ui
                                        .add_enabled(
                                            !busy && index > 0,
                                            egui::Button::new("Move up"),
                                        )
                                        .clicked()
                                    {
                                        movement = Some((index, -1));
                                    }
                                    if ui
                                        .add_enabled(
                                            !busy && index + 1 < self.sources.len(),
                                            egui::Button::new("Move down"),
                                        )
                                        .clicked()
                                    {
                                        movement = Some((index, 1));
                                    }
                                }
                                if ui.add_enabled(!busy, egui::Button::new("Remove")).clicked() {
                                    remove = Some(index);
                                }
                            });
                        });
                    }
                });
            if let Some(path) = open_path {
                self.open_result = Some(path);
            }
            if let Some(index) = choose {
                if self.active != index {
                    self.active = index;
                    self.range_touched = false;
                    self.stream_index = None;
                    self.use_source_duration();
                    self.invalidate();
                }
            }
            if let Some((index, delta)) = movement {
                self.move_source(index, delta);
            }
            if let Some(index) = remove {
                self.remove_source(index);
            }
        });
    }
    fn single_source_ui(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let colors = ui_kit::chrome(dark);
        let compact = ui.spacing().interact_size.y >= 44.0;
        let busy = self.is_busy();
        let source = &self.sources[0];
        let path = source.path.clone();
        let name = file_name(&path);
        let metadata = source
            .info
            .as_ref()
            .map(|info| format!("{} · {}", duration(info.duration), bytes(info.size_bytes)))
            .unwrap_or_else(|| "Not inspected".into());
        let mut add = false;
        let mut open = false;
        let mut remove = false;
        egui::Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(1.0, colors.line))
            .corner_radius(11)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let identity = |ui: &mut egui::Ui| {
                    ui.scope(|ui| {
                        ui.spacing_mut().interact_size.y = 0.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Source files").small().strong());
                            ui.label(RichText::new(&metadata).small().color(colors.muted));
                        });
                    });
                    let height = ui.spacing().interact_size.y;
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.add_sized(
                            [ui.available_width(), height],
                            egui::Button::new(&name)
                                .selected(true)
                                .truncate()
                                .fill(crate::Workspace::Video.accent(dark).gamma_multiply(0.14))
                                .stroke(Stroke::new(1.0, crate::Workspace::Video.accent(dark))),
                        )
                        .on_hover_text(path.display().to_string());
                    });
                };
                let mut actions = |ui: &mut egui::Ui| {
                    ui.horizontal_wrapped(|ui| {
                        add = ui
                            .add_enabled(!busy, egui::Button::new("Add files…"))
                            .clicked();
                        open = ui
                            .add_enabled(!busy, egui::Button::new("Open source"))
                            .clicked();
                        remove = ui.add_enabled(!busy, egui::Button::new("Remove")).clicked();
                    });
                };
                if compact {
                    identity(ui);
                    ui.scope(|ui| {
                        ui.spacing_mut().button_padding.x = 4.0;
                        ui.spacing_mut().item_spacing.x = 6.0;
                        actions(ui);
                    });
                } else {
                    ui.horizontal(|ui| {
                        let identity_width = (ui.available_width() - 304.0).max(180.0);
                        ui.allocate_ui_with_layout(
                            vec2(identity_width, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            identity,
                        );
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), 36.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| actions(ui),
                        );
                    });
                }
            });
        if add {
            if let Err(e) = self.pick_files(frame, ui.ctx()) {
                self.notice = Some(e);
            }
        }
        if open {
            self.open_result = Some(path);
        }
        if remove {
            self.remove_source(0);
        }
    }

    fn options_ui(&mut self, ui: &mut egui::Ui, tool: &Tool, dark: bool) {
        panel(ui, dark, |ui| {
            ui.label(
                RichText::new(if tool.kind == Kind::Inspect {
                    "Frame preview"
                } else {
                    "Settings"
                })
                .strong(),
            );
            ui.add_space(8.0);
            if self.is_animation() {
                self.animation_controls_ui(ui, dark);
                return;
            }
            if self.is_lab() {
                self.lab_controls_ui(ui);
                return;
            }
            if self.is_video_transform() || self.is_frame_tool() {
                self.video_controls_ui(ui, tool.kind, dark);
                return;
            }
            if tool.kind == Kind::Inspect {
                seconds(
                    ui,
                    "Frame time (mm:ss)",
                    &mut self.preview_seconds,
                    0.0..=21600.0,
                );
                if ui
                    .add_enabled(!self.sources.is_empty(), egui::Button::new("Preview frame"))
                    .clicked()
                {
                    if let Err(e) = self.start_thumbnail(ui.ctx()) {
                        self.notice = Some(e);
                    }
                }
                ui.label(
                    RichText::new("For files with a video track. Audio details appear alongside.")
                        .small()
                        .color(ui_kit::chrome(dark).muted),
                );
                return;
            }
            if tool.kind == Kind::Mute {
                ui.label("The exported MP4 contains no audio streams.");
                ui.collapsing("Output details", |ui| {ui.label("Copies the video stream without re-encoding. Formats incompatible with MP4 are reported before saving.");});
                return;
            }
            match tool.kind {
                Kind::Convert => self.sample_rate_ui(ui),
                Kind::Speed => {
                    scalar(
                        ui,
                        "Speed multiplier",
                        &mut self.speed_factor,
                        0.25..=4.0,
                        0.05,
                        "×",
                    );
                    ui.label(RichText::new("Faster also raises pitch; slower lowers it.").small());
                }
                Kind::Tempo => {
                    scalar(
                        ui,
                        "Tempo multiplier",
                        &mut self.tempo_factor,
                        0.25..=4.0,
                        0.05,
                        "×",
                    );
                    ui.label(RichText::new("Changes the duration while preserving pitch.").small());
                }
                Kind::Pitch => {
                    scalar(
                        ui,
                        "Pitch shift (semitones)",
                        &mut self.pitch_semitones,
                        -12.0..=12.0,
                        0.5,
                        "",
                    );
                    ui.label(
                        RichText::new("12 semitones equals one octave. Duration stays the same.")
                            .small(),
                    );
                }
                Kind::Channels => {
                    let names = [
                        ("mono_mix", "Mix stereo to mono"),
                        ("mono_to_stereo", "Duplicate mono to stereo"),
                        ("swap_stereo", "Swap left and right"),
                        ("left", "Keep left channel"),
                        ("right", "Keep right channel"),
                    ];
                    let label = ui.label("Channel operation");
                    let current = names
                        .iter()
                        .find(|(key, _)| *key == self.channel_mode)
                        .map(|(_, name)| *name)
                        .unwrap_or("Mix stereo to mono");
                    let before = self.channel_mode.clone();
                    egui::ComboBox::from_id_salt("media-channel-mode")
                        .selected_text(current)
                        .width(ui.available_width().min(280.0))
                        .show_ui(ui, |ui| {
                            for (key, name) in names {
                                ui.selectable_value(&mut self.channel_mode, key.into(), name);
                            }
                            dropdown_layer(ui, "Channel operation");
                        })
                        .response
                        .labelled_by(label.id);
                    if before != self.channel_mode {
                        self.channels = if matches!(
                            self.channel_mode.as_str(),
                            "mono_to_stereo" | "swap_stereo"
                        ) {
                            2
                        } else {
                            1
                        };
                    }
                }
                Kind::Fade => {
                    let limit = self
                        .estimated_duration()
                        .map(|(_, output)| output / 2.0)
                        .unwrap_or(10800.0);
                    seconds(ui, "Fade in (mm:ss)", &mut self.fade_in, 0.0..=limit);
                    seconds(ui, "Fade out (mm:ss)", &mut self.fade_out, 0.0..=limit);
                    scalar(
                        ui,
                        "Volume (dB)",
                        &mut self.gain_db,
                        -24.0..=12.0,
                        0.5,
                        " dB",
                    );
                    let mut mono = self.channels == 1;
                    if checkbox(ui, &mut mono, "Mix to mono").changed() {
                        self.channels = if mono { 1 } else { 2 };
                    }
                }
                Kind::Volume => gain(ui, &mut self.gain_percent),
                _ => {}
            }
            if !matches!(tool.kind, Kind::Join | Kind::VideoTrim) {
                let previous = self.stream_index;
                self.stream_ui(ui);
                if previous != self.stream_index {
                    self.range_touched = false;
                    self.use_source_duration();
                }
            }
            if matches!(tool.kind, Kind::AudioInspect | Kind::Waveform) {
                if tool.kind == Kind::AudioInspect {
                    let label = ui.label("Save as");
                    egui::ComboBox::from_id_salt("media-inspector-export")
                        .selected_text(if self.inspector_export == "png" {
                            "Waveform PNG"
                        } else {
                            "Metadata JSON"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.inspector_export,
                                "json".into(),
                                "Metadata JSON",
                            );
                            ui.selectable_value(
                                &mut self.inspector_export,
                                "png".into(),
                                "Waveform PNG",
                            );
                            dropdown_layer(ui, "Save as");
                        })
                        .response
                        .labelled_by(label.id);
                }
                if tool.kind == Kind::Waveform || self.inspector_export == "png" {
                    color_option(
                        ui,
                        "Waveform color",
                        "Waveform color (hex)",
                        &mut self.waveform_foreground,
                        &mut self.foreground_hex,
                    );
                    color_option(
                        ui,
                        "Background color",
                        "Background color (hex)",
                        &mut self.waveform_background,
                        &mut self.background_hex,
                    );
                    ui.label(
                        RichText::new(format!(
                            "PNG · {} × {} pixels",
                            self.waveform_width, self.waveform_height
                        ))
                        .small(),
                    );
                }
                self.waveform_ui(ui, dark);
                return;
            }
            if self.is_single_audio_task() && tool.kind != Kind::AudioTrim {
                checkbox(ui, &mut self.trim_enabled, "Use a time range");
            }
            if matches!(tool.kind, Kind::VideoTrim | Kind::AudioTrim) || self.trim_enabled {
                let before = (self.start_seconds, self.end_seconds);
                seconds(ui, "Start (mm:ss)", &mut self.start_seconds, 0.0..=21600.0);
                seconds(ui, "End (mm:ss)", &mut self.end_seconds, 0.0..=21600.0);
                if before != (self.start_seconds, self.end_seconds) {
                    self.range_touched = true;
                }
                if self.end_seconds - self.start_seconds < 0.25 {
                    ui.colored_label(ui.visuals().error_fg_color, "Keep at least 0.25 seconds.");
                }
                if let Some(duration) = self.selected_duration() {
                    if ui.button("Use full duration").clicked() {
                        self.start_seconds = 0.0;
                        self.end_seconds = duration.min(21600.0);
                        self.range_touched = false;
                    }
                }
            }
            if matches!(tool.kind, Kind::VideoTrim | Kind::AudioTrim | Kind::Fade)
                || self.trim_enabled
            {
                self.waveform_ui(ui, dark);
            }
            if tool.kind == Kind::VideoTrim {
                ui.label(RichText::new("MP4 · H.264 video · AAC audio").small());
                return;
            }
            self.output_options_ui(ui, tool.kind == Kind::Convert);
            if tool.kind == Kind::Join {
                ui.add_space(8.0);
                ui.label("Between clips");
                let mut mode = if self.join_crossfade > 0.0 {
                    2
                } else if self.join_gap > 0.0 {
                    1
                } else {
                    0
                };
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut mode, 0, "Cut");
                    ui.selectable_value(&mut mode, 1, "Gap");
                    ui.selectable_value(&mut mode, 2, "Crossfade");
                });
                match mode {
                    0 => {
                        self.join_gap = 0.0;
                        self.join_crossfade = 0.0;
                    }
                    1 => {
                        self.join_crossfade = 0.0;
                        if self.join_gap == 0.0 {
                            self.join_gap = 0.5;
                        }
                        seconds(ui, "Gap (mm:ss)", &mut self.join_gap, 0.01..=60.0);
                    }
                    _ => {
                        self.join_gap = 0.0;
                        if self.join_crossfade == 0.0 {
                            self.join_crossfade = 0.5;
                        }
                        seconds(
                            ui,
                            "Crossfade (mm:ss)",
                            &mut self.join_crossfade,
                            0.01..=30.0,
                        );
                    }
                }
            }
            if tool.kind != Kind::Fade {
                let mut adjusted = Vec::new();
                if tool.kind != Kind::Volume && self.gain_percent != 100 {
                    adjusted.push(format!("Volume {}%", self.gain_percent));
                }
                if self.effective_channels() == 1 {
                    adjusted.push("Mono".into());
                }
                if self.fade_in > 0.0 {
                    adjusted.push(format!("Fade in {:.2}s", self.fade_in));
                }
                if self.fade_out > 0.0 {
                    adjusted.push(format!("Fade out {:.2}s", self.fade_out));
                }
                if !adjusted.is_empty() {
                    ui.label(RichText::new(adjusted.join(" · ")).small());
                }
                ui.collapsing("Audio options",|ui|{
                    if tool.kind!=Kind::Volume {gain(ui,&mut self.gain_percent);}
                    if tool.kind!=Kind::Channels {
                        let label=ui.label("Channels");
                        egui::ComboBox::from_id_salt("media-channels").selected_text(if self.channels==1{"Mono"}else{"Stereo"}).show_ui(ui,|ui|{ui.selectable_value(&mut self.channels,1,"Mono");ui.selectable_value(&mut self.channels,2,"Stereo");dropdown_layer(ui,"Channels");}).response.labelled_by(label.id);
                    }
                    let limit=self.estimated_duration().map(|(_,output)|output).unwrap_or(21600.0);
                    seconds(ui,"Fade in (mm:ss)",&mut self.fade_in,0.0..=limit);
                    seconds(ui,"Fade out (mm:ss)",&mut self.fade_out,0.0..=limit);
                    ui.label(RichText::new(if tool.kind==Kind::Join{"Fades apply to the finished audio. A crossfade must be shorter than each clip."}else if matches!(tool.kind,Kind::Speed|Kind::Tempo){"Fades apply after the duration change."}else{"Fades apply to the selected audio range."}).small());
                });
            }
            if let Some((input, output)) = self.estimated_duration() {
                row(ui, "Selected duration", duration(input));
                row(ui, "Result duration", duration(output));
            }
            if self.format_name() == "wav" {
                if let Some(size) = self.wav_size_estimate() {
                    ui.label(RichText::new(format!("Estimated WAV: {}", bytes(size))).small());
                }
            }
            ui.collapsing("Output details",|ui|{ui.label("Source sample rate is preserved unless changed. M4A uses AAC. Amplification can clip loud peaks; compare the original and result before saving.");});
        });
    }
    fn output_options_ui(&mut self, ui: &mut egui::Ui, show_rate: bool) {
        let label = ui.label("Output format");
        egui::ComboBox::from_id_salt("media-audio-format")
            .selected_text(if self.format_name() == "wav" {
                "WAV · uncompressed"
            } else {
                "M4A · smaller file"
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.format,
                    core::AudioFormat::Wav,
                    "WAV · uncompressed",
                );
                ui.selectable_value(
                    &mut self.format,
                    core::AudioFormat::M4a,
                    "M4A · smaller file",
                );
                dropdown_layer(ui, "Output format");
            })
            .response
            .labelled_by(label.id);
        if self.format_name() == "wav" {
            let label = ui.label("WAV precision");
            egui::ComboBox::from_id_salt("media-wav-encoding")
                .selected_text(match self.wav_encoding {
                    core::WavEncoding::Pcm16 => "16-bit PCM",
                    core::WavEncoding::Pcm24 => "24-bit PCM",
                    core::WavEncoding::Float32 => "32-bit float",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Pcm16,
                        "16-bit PCM",
                    );
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Pcm24,
                        "24-bit PCM",
                    );
                    ui.selectable_value(
                        &mut self.wav_encoding,
                        core::WavEncoding::Float32,
                        "32-bit float",
                    );
                    dropdown_layer(ui, "WAV precision");
                })
                .response
                .labelled_by(label.id);
        }
        if !show_rate && self.output_sample_rate.is_some() {
            self.sample_rate_ui(ui);
        }
    }
    fn sample_rate_ui(&mut self, ui: &mut egui::Ui) {
        let label = ui.label("Sample rate");
        egui::ComboBox::from_id_salt("media-output-rate")
            .selected_text(
                self.output_sample_rate
                    .map(|r| format!("{r} Hz"))
                    .unwrap_or_else(|| "Same as source".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.output_sample_rate, None, "Same as source");
                for rate in [16000, 22050, 32000, 44100, 48000, 96000] {
                    ui.selectable_value(
                        &mut self.output_sample_rate,
                        Some(rate),
                        format!("{rate} Hz"),
                    );
                }
                dropdown_layer(ui, "Sample rate");
            })
            .response
            .labelled_by(label.id);
    }
    pub(super) fn estimated_duration(&self) -> Option<(f64, f64)> {
        let input = if self.kind() == Some(Kind::Join) {
            let mut total = 0.0;
            for source in &self.sources {
                total += source_duration(source.info.as_ref()?, Some(Kind::Join), None);
            }
            total
                + (self.sources.len().saturating_sub(1)) as f64
                    * (self.join_gap - self.join_crossfade)
        } else if self.kind() == Some(Kind::AudioTrim) || self.trim_enabled {
            self.end_seconds - self.start_seconds
        } else {
            self.selected_duration()?
        };
        if !input.is_finite() || input < 0.0 {
            return None;
        }
        let output = match self.kind() {
            Some(Kind::Speed) => input / self.speed_factor,
            Some(Kind::Tempo) => input / self.tempo_factor,
            _ => input,
        };
        Some((input, output))
    }
    fn waveform_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.add_space(8.0);
        let matches_source = self.waveform.as_ref().is_some_and(|w| {
            w.stream_index == self.stream_index
                && self
                    .sources
                    .get(self.active)
                    .is_some_and(|s| s.path == w.path)
        });
        if !matches_source {
            if ui
                .add_enabled(!self.sources.is_empty(), egui::Button::new("Load waveform"))
                .clicked()
            {
                if let Err(e) = self.start_waveform(ui.ctx()) {
                    self.notice = Some(e);
                }
            }
            return;
        }
        let Some(wave) = &self.waveform else {
            return;
        };
        let read_only = matches!(self.kind(), Some(Kind::AudioInspect | Kind::Waveform));
        ui.label(
            RichText::new(if read_only {
                "Audio waveform"
            } else {
                "Audio selection"
            })
            .strong(),
        );
        let (rect, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), 124.0),
            if read_only {
                Sense::hover()
            } else {
                Sense::click_and_drag()
            },
        );
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Image, ui.is_enabled(), "Audio waveform selection")
        });
        let colors = ui_kit::chrome(dark);
        let accent = crate::Workspace::Video.accent(dark);
        let plot_color = if read_only {
            egui::Color32::from_rgb(
                self.waveform_foreground[0],
                self.waveform_foreground[1],
                self.waveform_foreground[2],
            )
        } else {
            colors.muted
        };
        let background = if read_only {
            egui::Color32::from_rgb(
                self.waveform_background[0],
                self.waveform_background[1],
                self.waveform_background[2],
            )
        } else {
            colors.canvas
        };
        ui.painter().rect_filled(rect, 8, background);
        let total = wave.duration.max(0.25);
        let x_at =
            |seconds: f64| rect.left() + (seconds / total).clamp(0.0, 1.0) as f32 * rect.width();
        let x_start = x_at(self.start_seconds);
        let x_end = x_at(self.end_seconds);
        if !read_only {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    egui::pos2(x_start, rect.top()),
                    egui::pos2(x_end.max(x_start), rect.bottom()),
                ),
                0,
                accent.gamma_multiply(0.12),
            );
        }
        for (index, peak) in wave.peaks.iter().enumerate() {
            let x = rect.left()
                + index as f32 / (wave.peaks.len().saturating_sub(1).max(1)) as f32 * rect.width();
            let h = peak.clamp(0.0, 1.0) * rect.height() * 0.40;
            ui.painter().line_segment(
                [
                    egui::pos2(x, rect.center().y - h),
                    egui::pos2(x, rect.center().y + h.max(1.0)),
                ],
                Stroke::new(1.0, plot_color),
            );
        }
        if !read_only {
            for x in [x_start, x_end] {
                ui.painter().line_segment(
                    [
                        egui::pos2(x, rect.top() + 4.0),
                        egui::pos2(x, rect.bottom() - 4.0),
                    ],
                    Stroke::new(3.0, accent),
                );
            }
        }
        let key = response.id.with("drag-end");
        if !read_only && (response.drag_started() || response.clicked()) {
            if let Some(pos) = response.interact_pointer_pos() {
                ui.ctx().data_mut(|data| {
                    data.insert_temp(key, (pos.x - x_end).abs() < (pos.x - x_start).abs())
                });
            }
        }
        if !read_only && (response.dragged() || response.clicked()) {
            if let Some(pos) = response.interact_pointer_pos() {
                let time =
                    ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) as f64 * total;
                let end_handle = ui
                    .ctx()
                    .data(|data| data.get_temp::<bool>(key))
                    .unwrap_or(false);
                if end_handle {
                    self.end_seconds = time.max(self.start_seconds + 0.25).min(total);
                } else {
                    self.start_seconds = time.min((self.end_seconds - 0.25).max(0.0));
                }
                self.range_touched = true;
                if !matches!(self.kind(), Some(Kind::VideoTrim)) {
                    self.trim_enabled = true;
                }
            }
        }
        if read_only {
            ui.scope(|ui| {
                ui.spacing_mut().interact_size.y = 0.0;
                ui.horizontal(|ui| {
                    ui.label("0:00");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(duration(total));
                    });
                });
            });
            row(
                ui,
                "Peak",
                wave.peak_dbfs
                    .map(|v| format!("{v:.2} dBFS"))
                    .unwrap_or_else(|| "Silence (−∞ dBFS)".into()),
            );
            row(
                ui,
                "RMS",
                wave.rms_dbfs
                    .map(|v| format!("{v:.2} dBFS"))
                    .unwrap_or_else(|| "Silence (−∞ dBFS)".into()),
            );
            ui.label(
                RichText::new("Amplitude scale: −1 to +1. Levels measure the full selected track.")
                    .small()
                    .color(colors.muted),
            );
            return;
        }
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = 0.0;
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{} to {}",
                    duration(self.start_seconds),
                    duration(self.end_seconds)
                ));
                ui.label(
                    RichText::new(
                        if self.trim_enabled
                            || matches!(self.kind(), Some(Kind::VideoTrim | Kind::AudioTrim))
                        {
                            "Drag either edge, or edit the times above."
                        } else {
                            "Drag either edge to select a time range."
                        },
                    )
                    .small()
                    .color(colors.muted),
                );
            });
        });
    }
    pub(super) fn wav_size_estimate(&self) -> Option<u64> {
        let join = self.kind() == Some(Kind::Join);
        let source = self.sources.get(if join { 0 } else { self.active })?;
        let info = source.info.as_ref()?;
        let stream = info.streams.iter().find(|s| {
            s.kind == "audio" && (join || self.stream_index.is_none_or(|i| s.index == i))
        })?;
        let rate = self.output_sample_rate.or(stream.sample_rate)?;
        let (_, seconds) = self.estimated_duration()?;
        let sample_bytes = match self.wav_encoding {
            core::WavEncoding::Pcm16 => 2.0,
            core::WavEncoding::Pcm24 => 3.0,
            core::WavEncoding::Float32 => 4.0,
        };
        Some(
            ((seconds * rate as f64 * self.effective_channels() as f64 * sample_bytes).ceil()
                as u64)
                .saturating_add(44),
        )
    }

    pub(super) fn stream_ui(&mut self, ui: &mut egui::Ui) {
        let tracks: Vec<_> = self
            .sources
            .get(self.active)
            .and_then(|s| s.info.as_ref())
            .map(|info| {
                info.streams
                    .iter()
                    .filter(|s| s.kind == "audio")
                    .map(|s| {
                        (
                            s.index,
                            format!(
                                "Track {} · {} · {} channels",
                                s.index,
                                s.codec,
                                s.channels.unwrap_or(0)
                            ),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let selected = self
            .stream_index
            .and_then(|i| tracks.iter().find(|t| t.0 == i).map(|t| t.1.clone()))
            .unwrap_or_else(|| {
                self.stream_index
                    .map(|i| format!("Track {i}"))
                    .unwrap_or_else(|| "First audio track".into())
            });
        let label = ui.label("Audio track");
        egui::ComboBox::from_id_salt("media-audio-track")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.stream_index, None, "First audio track");
                for (index, label) in tracks {
                    ui.selectable_value(&mut self.stream_index, Some(index), label);
                }
                #[cfg(test)]
                ui.ctx().data_mut(|data| {
                    data.insert_temp(
                        egui::Id::unique(("media-dropdown-layer", "Audio track")),
                        ui.layer_id().id,
                    )
                });
            })
            .response
            .labelled_by(label.id);
        if self
            .sources
            .get(self.active)
            .is_some_and(|s| s.info.is_none())
        {
            ui.label(RichText::new("Inspect media to list its audio tracks.").small());
        }
    }
    fn result_ui(&mut self, ui: &mut egui::Ui, tool: &Tool, dark: bool) {
        if self.is_animation() {
            panel(ui, dark, |ui| self.animation_result_ui(ui, dark));
            return;
        }
        if self.is_generator() || self.kind() == Some(Kind::Spectrogram) {
            panel(ui, dark, |ui| self.lab_result_ui(ui, dark));
            return;
        }
        if self.is_video_transform() || self.is_frame_tool() {
            panel(ui, dark, |ui| self.video_result_ui(ui, dark));
            return;
        }
        panel(ui, dark, |ui| {
            ui.label(
                RichText::new(if self.result.is_some() {
                    "Saved result"
                } else {
                    "Media details"
                })
                .strong(),
            );
            ui.add_space(8.0);
            if let Some(result) = &self.result {
                ui.label(RichText::new(file_name(&result.output)).strong());
                if ui.button("Open result").clicked() {
                    self.open_result = Some(result.output.clone());
                }
                for warning in &result.warnings {
                    ui.label(warning);
                }
                if tool.kind == Kind::RemoveSilence {
                    let removed = result
                        .info
                        .tags
                        .get("removed_seconds")
                        .and_then(|value| value.parse::<f64>().ok())
                        .filter(|value| value.is_finite() && *value >= 0.0);
                    let regions = result
                        .info
                        .tags
                        .get("removed_regions")
                        .and_then(|value| value.parse::<u64>().ok());
                    if let (Some(seconds), Some(count)) = (removed, regions) {
                        let noun = if count == 1 { "pause" } else { "pauses" };
                        ui.label(format!(
                            "Removed {seconds:.2} seconds across {count} {noun}."
                        ));
                    }
                }
                if matches!(
                    tool.kind,
                    Kind::Inspect | Kind::AudioInspect | Kind::Waveform
                ) {
                    let png = result
                        .output
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
                    ui.label(if png {
                        "Waveform image saved · PNG"
                    } else {
                        "Metadata report saved · JSON"
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.label(RichText::new("Source media").strong());
                    ui.label(RichText::new(file_name(&result.info.path)).small());
                }
                info_ui(ui, &result.info, dark, None);
            } else if let Some(info) = self.sources.get(self.active).and_then(|s| s.info.as_ref()) {
                info_ui(ui, info, dark, self.stream_index);
            } else {
                ui.label("Inspect the source to see duration, tracks and codecs.");
            }
            if tool.kind == Kind::Inspect {
                ui.add_space(10.0);
                if let Some(frame) = self.frame_preview.as_ref().filter(|frame| {
                    self.sources
                        .get(self.active)
                        .is_some_and(|s| s.path == frame.path)
                }) {
                    ui.label(format!("Frame at {:.2} seconds", frame.seconds));
                    ui.add(
                        egui::Image::new(&frame.texture)
                            .alt_text("Media frame preview")
                            .fit_to_exact_size(fit(
                                frame.texture.size_vec2(),
                                vec2(ui.available_width(), 280.0),
                            )),
                    );
                } else {
                    ui.label(
                        RichText::new("No frame preview yet")
                            .small()
                            .color(ui_kit::chrome(dark).muted),
                    );
                }
            }
        });
    }
    fn settings_key(&self) -> String {
        let mut key = self.inspect()["parameters"].to_string();
        if self.kind() == Some(Kind::Noise) {
            key.push_str(&self.lab.noise_seed_draft);
        }
        key
    }
}
fn panel<R>(ui: &mut egui::Ui, dark: bool, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let colors = ui_kit::chrome(dark);
    egui::Frame::new()
        .fill(colors.surface)
        .stroke(Stroke::new(1.0, colors.line))
        .corner_radius(11)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}
pub(super) fn seconds(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
) {
    let label = ui.label(name);
    ui.add(
        egui::DragValue::new(value)
            .range(range)
            .speed(0.05)
            .custom_formatter(|value, _| duration(value))
            .custom_parser(parse_time),
    )
    .labelled_by(label.id)
    .on_hover_text("Enter minutes:seconds or a decimal number of seconds.");
}
fn gain(ui: &mut egui::Ui, value: &mut u16) {
    let label = ui.label("Volume (%)");
    ui.add(egui::Slider::new(value, 0..=400))
        .labelled_by(label.id);
    if *value > 100 {
        ui.label("Amplification may clip loud peaks.");
    }
}
pub(super) fn parse_time(text: &str) -> Option<f64> {
    let parts: Vec<_> = text.trim().split(':').collect();
    let value = match parts.as_slice() {
        [seconds] => seconds.parse::<f64>().ok()?,
        [minutes, seconds] => {
            let m = minutes.parse::<u32>().ok()?;
            let s = seconds.parse::<f64>().ok()?;
            if !(0.0..60.0).contains(&s) {
                return None;
            }
            f64::from(m) * 60.0 + s
        }
        _ => return None,
    };
    (value.is_finite() && (0.0..=21600.0).contains(&value)).then_some(value)
}
pub(super) fn duration(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "Unknown duration".into();
    }
    format!(
        "{}:{:05.2}",
        (seconds / 60.0).floor() as u64,
        seconds % 60.0
    )
}
fn bytes(value: u64) -> String {
    if value >= 1024 * 1024 * 1024 {
        format!("{:.2} GiB", value as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        format!("{:.1} MiB", value as f64 / (1024.0 * 1024.0))
    }
}
pub(super) fn fit(size: egui::Vec2, bounds: egui::Vec2) -> egui::Vec2 {
    size * (bounds.x / size.x.max(1.0))
        .min(bounds.y / size.y.max(1.0))
        .min(1.0)
}
pub(super) fn row(ui: &mut egui::Ui, label: &str, value: impl ToString) {
    ui.scope(|ui| {
        // Metadata is static text; retain full-sized targets for actual controls.
        ui.spacing_mut().interact_size.y = 0.0;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(label).strong());
            ui.label(value.to_string());
        });
    });
}
pub(super) fn info_ui(
    ui: &mut egui::Ui,
    info: &core::MediaInfo,
    dark: bool,
    selected_stream: Option<u32>,
) {
    info_ui_with_caption(
        ui,
        info,
        dark,
        selected_stream,
        "Inspected locally · source not modified",
    );
}
pub(super) fn info_ui_with_caption(
    ui: &mut egui::Ui,
    info: &core::MediaInfo,
    dark: bool,
    selected_stream: Option<u32>,
    caption: &str,
) {
    row(ui, "Duration", duration(info.duration));
    row(ui, "Size", bytes(info.size_bytes));
    row(ui, "Container", &info.container);
    if let Some(rate) = info.bit_rate {
        row(ui, "Bit rate", format!("{} kb/s", rate / 1000));
    }
    if let Some(audio) = info
        .streams
        .iter()
        .find(|s| s.kind == "audio" && selected_stream.is_none_or(|index| index == s.index))
    {
        if selected_stream.is_some() {
            row(ui, "Selected audio track", audio.index);
        }
        if let Some(rate) = audio.sample_rate {
            row(ui, "Sample rate", format!("{rate} Hz"));
        }
        if let Some(channels) = audio.channels {
            row(ui, "Audio channels", channels);
        }
        row(ui, "Audio codec", &audio.codec);
    }
    if !info.tags.is_empty() {
        ui.collapsing("File metadata", |ui| {
            for (key, value) in &info.tags {
                row(ui, key, value);
            }
        });
    }
    if info.metadata_truncated {
        ui.label(RichText::new("Some metadata was omitted to keep inspection bounded.").small());
    }
    ui.add_space(6.0);
    for stream in &info.streams {
        let title = format!(
            "Track {} · {} · {}",
            stream.index, stream.kind, stream.codec
        );
        egui::CollapsingHeader::new(title)
            .id_salt(("media-track", stream.index))
            .default_open(false)
            .show(ui, |ui| {
                if let (Some(w), Some(h)) = (stream.width, stream.height) {
                    row(ui, "Encoded size", format!("{w} × {h}"));
                }
                if let (Some(w), Some(h)) = (stream.display_width, stream.display_height) {
                    row(ui, "Display size", format!("{w} × {h}"));
                }
                if let Some(rotation) = stream.rotation {
                    row(ui, "Rotation", format!("{rotation:.1}°"));
                }
                if let Some(fps) = stream.fps {
                    row(ui, "Frame rate", format!("{fps:.3} fps"));
                }
                if let Some(hz) = stream.sample_rate {
                    row(ui, "Sample rate", format!("{hz} Hz"));
                }
                if let Some(channels) = stream.channels {
                    row(ui, "Channels", channels);
                }
                if let Some(format) = &stream.sample_format {
                    row(ui, "Sample format", format);
                }
                if let Some(bits) = stream.bits_per_raw_sample.or(stream.bits_per_sample) {
                    row(ui, "Bit depth", format!("{bits}-bit"));
                }
                for (key, value) in &stream.tags {
                    row(ui, key, value);
                }
                if let Some(layout) = &stream.channel_layout {
                    row(ui, "Layout", layout);
                }
                if let Some(rate) = stream.bit_rate {
                    row(ui, "Bit rate", format!("{} kb/s", rate / 1000));
                }
            });
    }
    ui.label(
        RichText::new(caption)
            .small()
            .color(ui_kit::chrome(dark).muted),
    );
}
type CardLayout = (Arc<egui::Galley>, Arc<egui::Galley>, f32);
fn card_layout(ui: &egui::Ui, tool: &Tool, dark: bool) -> CardLayout {
    let colors = ui_kit::chrome(dark);
    let width = ui.available_width();
    let title = ui.painter().layout(
        tool.name.into(),
        FontId::proportional(16.0),
        colors.ink,
        (width - 78.0).max(1.0),
    );
    let detail = ui.painter().layout(
        tool.detail.into(),
        FontId::proportional(12.0),
        colors.muted,
        (width - 28.0).max(1.0),
    );
    let height = 14.0 + title.size().y.max(28.0) + 10.0 + detail.size().y + 14.0;
    (title, detail, height)
}
fn card(
    ui: &mut egui::Ui,
    tool: &Tool,
    title: Arc<egui::Galley>,
    detail: Arc<egui::Galley>,
    height: f32,
    dark: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = crate::Workspace::Video.accent(dark);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tool.name));
    ui.painter().rect_filled(
        rect,
        11,
        if response.hovered() {
            colors.hover
        } else {
            colors.surface
        },
    );
    ui.painter().rect_stroke(
        rect,
        11,
        Stroke::new(
            if response.has_focus() { 2.0 } else { 1.0 },
            if response.has_focus() {
                accent
            } else {
                colors.line
            },
        ),
        StrokeKind::Inside,
    );
    let badge = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(28.0, 28.0));
    ui.painter()
        .rect_filled(badge, 7, accent.gamma_multiply(0.12));
    crate::icons::paint(ui, badge, tool.icon, 17.0, accent);
    let title_height = title.size().y.max(28.0);
    ui.painter()
        .galley(rect.min + vec2(52.0, 14.0), title, colors.ink);
    ui.painter().galley(
        rect.min + vec2(14.0, 24.0 + title_height),
        detail,
        colors.muted,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(super) fn color_option(
    ui: &mut egui::Ui,
    name: &str,
    hex_label: &str,
    color: &mut [u8; 3],
    draft: &mut String,
) {
    let label = ui.label(hex_label);
    ui.horizontal_wrapped(|ui| {
        let (rect, swatch) = ui.allocate_exact_size(
            egui::vec2(
                38.0_f32.max(ui.spacing().interact_size.y),
                ui.spacing().interact_size.y,
            ),
            egui::Sense::click(),
        );
        swatch.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ColorWell, ui.is_enabled(), hex_label)
        });
        let swatch = swatch
            .labelled_by(label.id)
            .on_hover_text(format!("Choose {}", name.to_lowercase()));
        let visuals = ui.style().interact(&swatch);
        ui.painter().rect_filled(
            rect,
            6,
            egui::Color32::from_rgb(color[0], color[1], color[2]),
        );
        ui.painter()
            .rect_stroke(rect, 6, visuals.fg_stroke, egui::StrokeKind::Inside);
        let geometry_id = egui::Id::unique(("media-waveform-color-popup", name));
        ui.ctx().data_mut(|data| {
            data.remove::<egui::Rect>(geometry_id);
        });
        let bounds = ui.ctx().content_rect();
        let picker_width = (bounds.width() - 48.0).clamp(140.0, 220.0);
        let dark = ui.visuals().dark_mode;
        let popup = egui::Popup::menu(&swatch)
            .id(ui.make_persistent_id(("media-waveform-color-menu", name)))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(picker_width)
            .frame(ui_kit::modal_frame(dark).inner_margin(egui::Margin::same(10)))
            .show(|ui| {
                ui.set_width(picker_width);
                ui.spacing_mut().slider_width = picker_width;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Choose {}", name.to_lowercase())).strong());
                    if ui.button("Done").clicked() {
                        ui.close();
                    }
                });
                ui.add_space(6.0);
                let mut chosen = egui::Color32::from_rgb(color[0], color[1], color[2]);
                if egui::color_picker::color_picker_color32(
                    ui,
                    &mut chosen,
                    egui::color_picker::Alpha::Opaque,
                ) {
                    *color = [chosen.r(), chosen.g(), chosen.b()];
                    *draft = color_hex(*color);
                }
            });
        if let Some(popup) = popup {
            ui.ctx()
                .data_mut(|data| data.insert_temp(geometry_id, popup.response.rect));
        }
        let response = ui
            .add(
                egui::TextEdit::singleline(draft)
                    .id_salt(("media-waveform-hex", name))
                    .desired_width(100.0)
                    .frame(
                        egui::Frame::new()
                            .fill(ui_kit::chrome(dark).canvas)
                            .stroke(egui::Stroke::new(1.0, ui_kit::chrome(dark).line))
                            .corner_radius(6)
                            .inner_margin(egui::Margin::symmetric(8, 6)),
                    )
                    .char_limit(7)
                    .hint_text("#RRGGBB"),
            )
            .labelled_by(label.id);
        if response.changed() {
            if let Some(value) = parse_color_hex(draft) {
                *color = value;
            }
        }
    });
    if parse_color_hex(draft).is_none() {
        ui.colored_label(
            ui.visuals().error_fg_color,
            "Use six hex digits, such as #28758A.",
        );
    }
}

pub(super) fn color_hex(color: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}
fn parse_color_hex(text: &str) -> Option<[u8; 3]> {
    let text = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if text.len() != 6 || !text.is_ascii() {
        return None;
    }
    Some([
        u8::from_str_radix(&text[0..2], 16).ok()?,
        u8::from_str_radix(&text[2..4], 16).ok()?,
        u8::from_str_radix(&text[4..6], 16).ok()?,
    ])
}
pub(super) fn scalar(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    suffix: &str,
) {
    let text = ui.label(label);
    ui.add(egui::Slider::new(value, range).step_by(step).suffix(suffix))
        .labelled_by(text.id);
}
pub(super) fn dropdown_layer(ui: &egui::Ui, label: &str) {
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::unique(("media-dropdown-layer", label)),
            ui.layer_id().id,
        )
    });
    #[cfg(not(test))]
    let _ = (ui, label);
}

// Scope the resting boundary to media options; keep native hover/focus styling.
pub(super) fn checkbox(ui: &mut egui::Ui, value: &mut bool, label: &str) -> egui::Response {
    ui.scope(|ui| {
        let shade = if ui.visuals().dark_mode { 160 } else { 96 };
        ui.visuals_mut().widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_gray(shade));
        ui.checkbox(value, label)
    })
    .inner
}
