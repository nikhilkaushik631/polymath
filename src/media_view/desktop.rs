//! Desktop playback keeps the timeline and transport anchored below the picture.
use super::*;

impl MediaView {
    pub(super) fn show_desktop(&mut self, ui: &mut egui::Ui, dark: bool) {
        let theme = crate::ui_kit::theme(dark, crate::Workspace::Reader);
        let mut action = None;
        let status = self.player.status(VOICE);
        let playing = status
            .as_ref()
            .is_some_and(|s| matches!(s.state, PlayState::Playing | PlayState::Loading));
        let position = status.as_ref().map_or(self.seek_to, |s| s.position);
        let duration = match &self.state {
            State::Ready(loaded) => {
                effective_media_duration(loaded.info.duration(), status.as_ref())
            }
            _ => 0.0,
        };
        let filename = Path::new(&self.path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Media")
            .to_owned();
        let item = self.queue.current(Path::new(&self.path));
        let title = item.map_or(filename.clone(), |item| item.title.clone());
        let credit = item.map_or(String::new(), |item| {
            [item.artist.as_deref(), item.album.as_deref()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ")
        });
        let mut stage_id = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                let narrow = ui.available_width() < 540.0;
                let compact = ui.available_width() < 900.0;
                egui::Panel::bottom(("reader-media-transport", self.path.clone()))
                    .resizable(false)
                    .exact_size(if narrow {
                        176.0
                    } else if compact {
                        140.0
                    } else {
                        100.0
                    })
                    .frame(
                        egui::Frame::new()
                            .fill(ui.visuals().panel_fill)
                            .inner_margin(egui::Margin::symmetric(16, 8)),
                    )
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                        ui.spacing_mut().interact_size.y = 20.0;
                        ui.style_mut().override_font_id = None;
                        for role in [
                            egui::TextStyle::Body,
                            egui::TextStyle::Button,
                            egui::TextStyle::Small,
                        ] {
                            ui.style_mut()
                                .text_styles
                                .insert(role, egui::FontId::proportional(12.0));
                        }
                        ui.style_mut()
                            .text_styles
                            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
                        ui.visuals_mut().handle_shape = egui::style::HandleShape::Circle;
                        ui.horizontal(|ui| {
                            ui.monospace(timestamp(position));
                            ui.spacing_mut().slider_width = (ui.available_width() - 58.0).max(30.0);
                            let mut seek = position.min(duration.max(0.0));
                            let response = ui.add_enabled(
                                duration > 0.0,
                                egui::Slider::new(&mut seek, 0.0..=duration.max(1.0))
                                    .show_value(false),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Slider,
                                    true,
                                    "Position",
                                )
                            });
                            if response.changed() {
                                action = Some(Action::Seek(seek));
                            }
                            ui.monospace(timestamp(duration));
                        });
                        let width = ui.available_width();
                        let (row, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
                        let transport = Rect::from_center_size(row.center(), vec2(220.0, 44.0));
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(transport)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.add_enabled_ui(matches!(self.state, State::Ready(_)), |ui| {
                                    show_transport(
                                        ui,
                                        &theme,
                                        playing,
                                        position,
                                        duration,
                                        &mut action,
                                    );
                                });
                            },
                        );
                        if compact {
                            ui.horizontal(|ui| {
                                let group_width = if narrow { 184.0 } else { 380.0 };
                                ui.add_space(((width - group_width) / 2.0).max(0.0));
                                self.desktop_volume(ui, &theme, &mut action);
                                if !narrow {
                                    self.desktop_options(ui, &theme, &mut action);
                                }
                            });
                            if narrow {
                                ui.horizontal(|ui| {
                                    ui.add_space(
                                        ((width
                                            - if self.video_zoom > 1.0 { 280.0 } else { 184.0 })
                                            / 2.0)
                                            .max(0.0),
                                    );
                                    self.desktop_options(ui, &theme, &mut action);
                                });
                            }
                        } else {
                            let left = Rect::from_min_max(
                                row.min,
                                egui::pos2(transport.left() - 12.0, row.bottom()),
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(left)
                                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                |ui| {
                                    self.desktop_volume(ui, &theme, &mut action);
                                },
                            );
                            let options_width = if self.video_zoom > 1.0 { 280.0 } else { 184.0 };
                            let right = Rect::from_min_max(
                                egui::pos2(row.right() - options_width, row.top()),
                                row.max,
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(right)
                                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                |ui| {
                                    self.desktop_options(ui, &theme, &mut action);
                                },
                            );
                        }
                        if let Some(notice) = &self.notice {
                            ui.colored_label(ui.visuals().error_fg_color, notice);
                        }
                    });
                if self.queue_open {
                    let narrow = ui.available_width() < 540.0;
                    let panel = if narrow {
                        egui::Panel::bottom(("reader-media-playlist", self.path.clone()))
                            .default_size((ui.available_height() * 0.45).min(240.0))
                            .min_size(100.0)
                    } else {
                        egui::Panel::right(("reader-media-playlist", self.path.clone()))
                            .default_size(260.0)
                            .min_size(210.0)
                            .max_size(380.0)
                    };
                    panel
                        .resizable(true)
                        .frame(
                            egui::Frame::new()
                                .fill(ui.visuals().faint_bg_color)
                                .inner_margin(egui::Margin::same(12)),
                        )
                        .show(ui, |ui| {
                            if let Some(chosen) =
                                show_queue(ui, &self.queue, Path::new(&self.path), dark)
                            {
                                action = Some(chosen);
                            }
                        });
                }
                let size = ui.available_size().max(vec2(1.0, 1.0));
                let (stage, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
                stage_id = Some(response.id);
                let painter = ui.painter().with_clip_rect(stage);
                painter.rect_filled(stage, 0.0, Color32::from_rgb(16, 20, 24));
                match &mut self.state {
                    State::Loading(_) => {
                        painter.text(
                            stage.center(),
                            egui::Align2::CENTER_CENTER,
                            "Opening media…",
                            egui::FontId::proportional(16.0),
                            Color32::WHITE,
                        );
                    }
                    State::Error(error) => {
                        let area = stage.shrink(24.0);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                            ui.set_clip_rect(area.intersect(ui.clip_rect()));
                            ui.label(
                                egui::RichText::new(error.as_str())
                                    .color(Color32::from_rgb(255, 190, 180)),
                            );
                        });
                    }
                    State::Ready(loaded) => {
                        let video = loaded.info.video.as_ref().is_some_and(|v| v.decodable);
                        if response.double_clicked() && video {
                            action = Some(Action::Fullscreen(true));
                        } else if response.clicked() {
                            response.request_focus();
                            action = Some(if playing { Action::Pause } else { Action::Play });
                        }
                        if video {
                            let (pinch, pointer) =
                                ui.input(|i| (i.zoom_delta(), i.pointer.hover_pos()));
                            if let Some(pointer) = pointer.filter(|p| stage.contains(*p))
                                && (pinch - 1.0).abs() > 0.001
                            {
                                apply_anchored_zoom(
                                    &mut self.video_zoom,
                                    &mut self.video_pan,
                                    stage,
                                    pointer,
                                    pinch,
                                );
                            }
                            if response.dragged() && self.video_zoom > 1.0 {
                                self.video_pan += response.drag_delta();
                            }
                            render_video_frame(
                                loaded,
                                ui,
                                stage,
                                position,
                                self.video_zoom,
                                &mut self.video_pan,
                            );
                            if !playing {
                                painter.circle_filled(
                                    stage.center(),
                                    30.0,
                                    Color32::from_black_alpha(190),
                                );
                                draw_play_icon(&painter, stage.center(), false, Color32::WHITE);
                            }
                        } else if stage.height() > 260.0 {
                            paint_audio_art(
                                &painter,
                                stage,
                                &title,
                                &credit,
                                &loaded.info,
                                stage.width() < 620.0,
                            );
                        } else {
                            painter.text(
                                stage.center(),
                                egui::Align2::CENTER_CENTER,
                                shorten(&title, (stage.width() / 9.0).max(1.0) as usize),
                                egui::FontId::proportional(16.0),
                                Color32::WHITE,
                            );
                        }
                    }
                }
                if response.has_focus() {
                    painter.rect_stroke(
                        stage.shrink(2.0),
                        0.0,
                        Stroke::new(2.0, ui.visuals().selection.stroke.color),
                        egui::StrokeKind::Inside,
                    );
                }
            });
        let focused = ui.ctx().memory(|m| m.focused());
        if crate::image_view::preview_keys_allowed(ui) && (focused.is_none() || focused == stage_id)
        {
            let key = ui.ctx().input_mut(|input| {
                [
                    egui::Key::Space,
                    egui::Key::ArrowLeft,
                    egui::Key::ArrowRight,
                    egui::Key::M,
                    egui::Key::S,
                    egui::Key::F,
                ]
                .into_iter()
                .find(|key| input.consume_key(egui::Modifiers::NONE, *key))
            });
            action = match key {
                Some(egui::Key::Space) => Some(if playing { Action::Pause } else { Action::Play }),
                Some(egui::Key::ArrowLeft) => Some(Action::Seek((position - 5.0).max(0.0))),
                Some(egui::Key::ArrowRight) => Some(Action::Seek((position + 5.0).min(duration))),
                Some(egui::Key::M) => Some(Action::Mute),
                Some(egui::Key::S) => Some(Action::Stop),
                Some(egui::Key::F) => Some(Action::Fullscreen(true)),
                _ => action,
            };
        }
        if let Some(action) = action {
            self.apply_action(action, ui.ctx());
        }
    }
    fn desktop_volume(
        &self,
        ui: &mut egui::Ui,
        _theme: &egui_shadcn::Theme,
        action: &mut Option<Action>,
    ) {
        let mut volume = self.volume();
        if ui
            .add_sized(
                [54.0, 30.0],
                egui::Button::new(
                    egui::RichText::new(if volume == 0.0 { "Unmute" } else { "Mute" }).size(12.0),
                )
                .frame(false),
            )
            .on_hover_text("Mute / restore volume · M")
            .clicked()
        {
            *action = Some(Action::Mute);
        }
        ui.spacing_mut().slider_width = 88.0;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, "Volume"));
        if response.changed() {
            *action = Some(Action::Volume(volume));
        }
        ui.label(egui::RichText::new(format!("{:.0}%", volume * 100.0)).small());
    }

    fn desktop_options(
        &self,
        ui: &mut egui::Ui,
        theme: &egui_shadcn::Theme,
        action: &mut Option<Action>,
    ) {
        ui.spacing_mut().item_spacing.x = 8.0;
        let dark = ui.visuals().dark_mode;
        if crate::theme_button::icon(ui, "square", "Stop", dark, false, theme.palette.primary)
            .on_hover_text("Stop and return to the beginning · S")
            .clicked()
        {
            *action = Some(Action::Stop);
        }
        show_speed(ui, self.speed, action);
        if crate::theme_button::icon(
            ui,
            "list",
            "Playlist",
            dark,
            self.queue_open,
            theme.palette.primary,
        )
        .clicked()
        {
            *action = Some(Action::Queue(!self.queue_open));
        }
        if crate::theme_button::icon(
            ui,
            "maximize",
            "Full screen",
            dark,
            false,
            theme.palette.primary,
        )
        .on_hover_text("Full screen · F · Escape to exit")
        .clicked()
        {
            *action = Some(Action::Fullscreen(true));
        }
        if self.video_zoom > 1.0 && ui.small_button("Fit video").clicked() {
            *action = Some(Action::FitVideo);
        }
    }
}
