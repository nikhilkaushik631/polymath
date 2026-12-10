//! Image utility mode shares the Images workspace without replacing its editor session.
use crate::Polymath;
#[cfg(not(target_os = "android"))]
use crate::Workspace;
use std::path::PathBuf;

impl Polymath {
    pub(crate) fn image_tools_are_visible(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            self.image_tools_visible
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }

    pub(crate) fn image_tools_has_work(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            self.image_tools.dirty()
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }

    pub(crate) fn show_photo_editor(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            self.image_tools_visible = false;
        }
    }

    pub(crate) fn add_image_tool_paths(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        #[cfg(not(target_os = "android"))]
        {
            self.image_tools.add_paths(paths)
        }
        #[cfg(target_os = "android")]
        {
            let _ = paths;
            Err("Image tools are not available on Android yet.".into())
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn open_image_tool(&mut self, id: &str, ctx: &egui::Context) -> Result<(), String> {
        self.image_tools.select(id)?;
        self.activate(Workspace::Images, ctx);
        self.image_tools_visible = true;
        ctx.request_repaint();
        Ok(())
    }

    pub(crate) fn image_tools_content_ui(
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
                egui::Frame::new()
                    .fill(colors.canvas)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (name, tools) in [("Photo editor", false), ("Image tools", true)] {
                                let selected = self.image_tools_visible == tools;
                                if ui
                                    .add(
                                        egui::Button::new(name)
                                            .selected(selected)
                                            .min_size(egui::vec2(112.0, 34.0))
                                            .corner_radius(7),
                                    )
                                    .clicked()
                                {
                                    self.image_tools_visible = tools;
                                }
                            }
                            if self.image_tools.is_busy() {
                                ui.spinner();
                                ui.label(
                                    egui::RichText::new("Processing images")
                                        .color(colors.muted)
                                        .size(12.0),
                                );
                            }
                        });
                    });
            });
            if self.image_tools_visible {
                ui.scope(|ui| {
                    *ui.visuals_mut() = crate::ui_kit::host_visuals(self.dark);
                    self.image_tools
                        .show(ui, frame, self.dark, self.mobile.enabled);
                });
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

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;
    use eframe::App;

    fn harness() -> egui_kittest::Harness<'static, Polymath> {
        egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).unwrap();
                Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                )
            })
    }

    #[test]
    fn switching_tools_and_editor_keeps_both_sessions_and_dirty_guard() {
        let mut h = harness();
        let ctx = h.ctx.clone();
        let before = h.state().images.session.catalog.len();
        h.state_mut().open_image_tool("image-resize", &ctx).unwrap();
        // Queuing a path is a draft; no source is read until Preview or Export.
        h.state_mut()
            .add_image_tool_paths(vec!["/tmp/polymath-test-image-draft.png".into()])
            .unwrap();
        h.run_steps(3);
        let draft = h.state().image_tools.inspect();
        assert!(h.state().dirty(Workspace::Images));
        h.state_mut().show_photo_editor();
        h.state_mut().activate(Workspace::Home, &ctx);
        h.run_steps(3);
        h.state_mut().open_image_tool("image-resize", &ctx).unwrap();
        h.run_steps(3);
        assert_eq!(h.state().image_tools.inspect(), draft);
        assert_eq!(h.state().images.session.catalog.len(), before);
        assert!(h.state().dirty(Workspace::Images));
    }

    #[test]
    fn browsing_tools_without_draft_does_not_mark_work_unsaved() {
        let mut h = harness();
        let ctx = h.ctx.clone();
        for tool in crate::image_tools::tools() {
            h.state_mut()
                .open_image_tool(tool["id"].as_str().unwrap(), &ctx)
                .unwrap();
            h.run_steps(2);
            assert!(!h.state().image_tools_has_work());
        }
        assert!(
            h.state_mut()
                .open_image_tool("unknown-image-tool", &ctx)
                .is_err()
        );
    }

    #[derive(Debug)]
    struct DropFile(PathBuf);
    impl egui::DroppedFile for DropFile {
        fn path(&self) -> &std::path::Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            Err("Not read while queuing".into())
        }
    }

    #[test]
    fn tool_drop_stages_paths_without_opening_reader_or_importing_editor() {
        let mut h = harness();
        let ctx = h.ctx.clone();
        h.state_mut()
            .open_image_tool("batch-convert", &ctx)
            .unwrap();
        let documents = h.state().reader.session.docs().len();
        let images = h.state().images.session.catalog.len();
        let mut raw = egui::RawInput::default();
        raw.dropped_files.push(std::sync::Arc::new(DropFile(
            "/tmp/polymath-test-drop.png".into(),
        )));
        h.state_mut().raw_input_hook(&ctx, &mut raw);
        h.run_steps(2);
        assert_eq!(h.state().reader.session.docs().len(), documents);
        assert_eq!(h.state().images.session.catalog.len(), images);
        assert_eq!(
            h.state().image_tools.inspect()["queue"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(h.state().image_tools_are_visible());
    }
}
