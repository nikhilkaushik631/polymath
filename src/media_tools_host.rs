//! Focused media tasks share Video without replacing its timeline or undo state.
use crate::Polymath;
#[cfg(not(target_os = "android"))]
use crate::Workspace;
use std::path::PathBuf;

impl Polymath {
    #[cfg(not(target_os = "android"))]
    pub(crate) fn dispatch_media_tool(
        &mut self,
        method: &str,
        params: &serde_json::Value,
        ctx: &egui::Context,
    ) -> serde_json::Value {
        use crate::control;
        use serde_json::{Value, json};
        let result = match method {
            "app.media_tools.list" => {
                return control::ok(json!({"tools": crate::media_tools::tools()}));
            }
            "app.media_tools.inspect" => {
                return control::ok(json!({
                    "visible": self.active == Workspace::Video && self.media_tools_visible,
                    "state": self.media_tools.inspect(),
                }));
            }
            "app.media_tools.open" => match params.get("id").and_then(Value::as_str) {
                Some(id) => self.open_media_tool(id, ctx),
                None => Err("id must name a media tool".into()),
            },
            "app.media_tools.browse" => self.media_tools.browse().map(|()| {
                self.video_editor.stop_preview();
                self.activate(Workspace::Video, ctx);
                self.media_tools_visible = true;
            }),
            "app.media_tools.configure" => self.media_tools.configure(params.clone()),
            "app.media_tools.clear" => self.media_tools.clear_queue(),
            "app.media_tools.add" => {
                let paths = params
                    .get("paths")
                    .and_then(Value::as_array)
                    .filter(|paths| !paths.is_empty() && paths.len() <= 32)
                    .and_then(|paths| {
                        paths
                            .iter()
                            .map(|path| {
                                path.as_str()
                                    .filter(|path| !path.is_empty())
                                    .map(PathBuf::from)
                            })
                            .collect::<Option<Vec<_>>>()
                    });
                match paths {
                    Some(paths) => self.add_media_tool_paths(paths),
                    None => Err("paths must contain between 1 and 32 nonempty file paths".into()),
                }
            }
            "app.media_tools.probe" => self.media_tools.start_inspect(ctx),
            "app.media_tools.thumbnail" => self.media_tools.start_thumbnail(ctx),
            "app.media_tools.waveform" => self.media_tools.start_waveform(ctx),
            "app.media_tools.play" => self.media_tools.play_selection(),
            "app.media_tools.play_original" => self.media_tools.play_original(),
            "app.media_tools.export" => match params
                .get("path")
                .and_then(Value::as_str)
                .filter(|path| !path.is_empty())
            {
                Some(path) => self.media_tools.start_export(path.into(), ctx),
                None => Err("path must name a new output file".into()),
            },
            "app.media_tools.cancel" => self.media_tools.cancel(),
            _ => Err("Unknown Media tools command".into()),
        };
        ctx.request_repaint();
        match result {
            Ok(()) => control::ok(self.media_tools.inspect()),
            Err(error) => control::error(error),
        }
    }

    pub(crate) fn media_tools_are_visible(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            self.media_tools_visible
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }

    pub(crate) fn media_tools_has_work(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            self.media_tools.dirty()
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }

    pub(crate) fn show_video_timeline(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            self.media_tools.stop_playback();
            self.media_tools_visible = false;
        }
    }

    pub(crate) fn stop_media_tool_playback(&mut self) {
        #[cfg(not(target_os = "android"))]
        self.media_tools.stop_playback();
    }

    pub(crate) fn add_media_tool_paths(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        #[cfg(not(target_os = "android"))]
        {
            self.media_tools.add_paths(paths)
        }
        #[cfg(target_os = "android")]
        {
            let _ = paths;
            Err("Media tools are not available on Android yet.".into())
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn open_media_tool(&mut self, id: &str, ctx: &egui::Context) -> Result<(), String> {
        self.media_tools.select(id)?;
        self.video_editor.stop_preview();
        self.activate(Workspace::Video, ctx);
        self.media_tools_visible = true;
        ctx.request_repaint();
        Ok(())
    }

    pub(crate) fn media_tools_content_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
    ) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            let colors = crate::ui_kit::chrome(self.dark);
            ui.painter()
                .rect_filled(ui.available_rect_before_wrap(), 0, colors.canvas);
            ui.scope(|ui| {
                *ui.visuals_mut() = crate::ui_kit::host_visuals(self.dark);
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
                egui::Frame::new()
                    .fill(colors.canvas)
                    .inner_margin(egui::Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (name, tools) in [("Video timeline", false), ("Media tools", true)]
                            {
                                let active = self.media_tools_visible == tools;
                                let accent = Workspace::Video.accent(self.dark);
                                if ui
                                    .add(
                                        egui::Button::new(name)
                                            .selected(active)
                                            .fill(if active {
                                                accent.gamma_multiply(0.14)
                                            } else {
                                                colors.surface
                                            })
                                            .stroke(egui::Stroke::new(
                                                1.0,
                                                if active { accent } else { colors.line },
                                            ))
                                            .min_size(egui::vec2(112.0, 36.0))
                                            .corner_radius(7),
                                    )
                                    .clicked()
                                {
                                    if tools {
                                        self.video_editor.stop_preview();
                                    } else {
                                        self.media_tools.stop_playback();
                                    }
                                    self.media_tools_visible = tools;
                                }
                            }
                            if self.media_tools.is_busy() {
                                ui.spinner();
                                ui.label(
                                    egui::RichText::new("Processing media")
                                        .color(colors.muted)
                                        .size(12.0),
                                );
                            }
                        });
                    });
            });
            if self.media_tools_visible {
                ui.scope(|ui| {
                    *ui.visuals_mut() = crate::ui_kit::host_visuals(self.dark);
                    self.media_tools
                        .show(ui, frame, self.dark, self.mobile.enabled);
                });
                if let Some(path) = self.media_tools.take_open_result() {
                    match path.to_str() {
                        Some(path) => {
                            if let Err(error) = self.open(path, ui.ctx()) {
                                self.notice = Some(error);
                            }
                        }
                        None => self.notice = Some("The result path cannot be displayed.".into()),
                    }
                }
                return true;
            }
        }
        #[cfg(target_os = "android")]
        {
            let _ = (ui, frame);
        }
        false
    }
}
