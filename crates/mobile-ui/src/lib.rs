//! Native egui touch controls. No document or platform dependencies.
#![forbid(unsafe_code)]

use egui::{Button, Frame, Id, Margin, ScrollArea, Ui, Vec2};

pub fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(Id::new("polymath.mobile"))
            .unwrap_or(false)
    })
}

/// Scroll mode lets a finger move a canvas; Edit mode preserves selection/drawing drags.
pub fn scroll_mode(ctx: &egui::Context, name: &str) -> bool {
    enabled(ctx)
        && ctx.data(|d| {
            d.get_temp::<bool>(Id::new(("mobile-scroll-mode", name)))
                .unwrap_or(name != "slides")
        })
}

pub struct Command {
    pub id: String,
    pub label: String,
    pub group: String,
    pub enabled: bool,
}

/// Inspectors become bottom sheets on a phone, retaining their existing contents.
pub fn side_panel(ui: &Ui, id: impl Into<Id>, left: bool, width: f32) -> egui::Panel {
    if enabled(ui.ctx()) {
        egui::Panel::bottom(id).exact_size((ui.available_height() * 0.45).clamp(100.0, 320.0))
    } else if left {
        egui::Panel::left(id).default_size(width).resizable(true)
    } else {
        egui::Panel::right(id).default_size(width).resizable(true)
    }
}

#[derive(Default, Clone)]
struct Tools {
    open: bool,
    query: String,
}

/// Common actions remain visible; the command drawer scrolls independently of the canvas.
/// The caller dispatches through its existing UI command handler, including dialogs and undo.
pub fn toolbar(
    ui: &mut Ui,
    name: &str,
    quick: &[(&str, &str)],
    commands: &[Command],
) -> Option<String> {
    let id = Id::new(("mobile-tools", name));
    let mut state = ui
        .ctx()
        .data(|d| d.get_temp::<Tools>(id).unwrap_or_default());
    if ui
        .ctx()
        .data_mut(|d| d.remove_temp::<bool>(Id::new("mobile-close-tools")))
        .unwrap_or(false)
    {
        state.open = false;
    }
    let mut selected = None;
    egui::Panel::bottom(id.with("bar"))
        .frame(Frame::NONE.inner_margin(Margin::symmetric(8, 4)))
        .show(ui, |ui| {
            ScrollArea::horizontal()
                .id_salt(id.with("quick-scroll"))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().interact_size = Vec2::splat(48.0);
                        if ui
                            .add_sized([70.0, 48.0], Button::new("Tools").selected(state.open))
                            .clicked()
                        {
                            state.open = !state.open;
                        }
                        if matches!(name, "writer" | "sheets" | "slides") {
                            let scrolling = scroll_mode(ui.ctx(), name);
                            if ui
                                .add_sized(
                                    [76.0, 48.0],
                                    Button::new(if scrolling { "Scroll" } else { "Edit" })
                                        .selected(scrolling),
                                )
                                .on_hover_text(
                                    "Scroll: drag the view. Edit: select, draw or move content.",
                                )
                                .clicked()
                            {
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(Id::new(("mobile-scroll-mode", name)), !scrolling)
                                });
                            }
                        }
                        for &(label, action) in quick {
                            let allowed = commands
                                .iter()
                                .find(|c| c.id == action)
                                .is_none_or(|c| c.enabled);
                            if ui
                                .add_enabled(
                                    allowed,
                                    Button::new(label).min_size(Vec2::new(56.0, 48.0)),
                                )
                                .clicked()
                            {
                                selected = Some(action.to_owned());
                            }
                        }
                    });
                });
        });
    if state.open {
        let height = (ui.available_height() * 0.5).clamp(120.0, 340.0);
        egui::Panel::bottom(id.with("drawer"))
            .exact_size(height)
            .frame(Frame::NONE.inner_margin(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 64.0).max(60.0);
                    ui.add_sized(
                        [width, 48.0],
                        egui::TextEdit::singleline(&mut state.query).hint_text("Find a tool"),
                    );
                    if ui.add_sized([56.0, 48.0], Button::new("Done")).clicked() {
                        state.open = false;
                    }
                });
                let query = state.query.trim().to_lowercase();
                ScrollArea::vertical()
                    .id_salt(id.with("list"))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut found = false;
                        for command in commands.iter().filter(|c| {
                            !c.group.is_empty()
                                && c.group != "Agents"
                                && (c.label.to_lowercase().contains(&query)
                                    || c.group.to_lowercase().contains(&query))
                        }) {
                            found = true;
                            let text = format!("{}  ·  {}", command.label, command.group);
                            let response = ui.add_enabled(
                                command.enabled,
                                Button::new(text)
                                    .min_size(Vec2::new(ui.available_width(), 48.0))
                                    .wrap()
                                    .frame(false),
                            );
                            if response.clicked() {
                                selected = Some(command.id.clone());
                                state.open = false;
                            }
                            ui.separator();
                        }
                        if !found {
                            ui.label("No matching tools.");
                        }
                    });
            });
    }
    ui.ctx().data_mut(|d| {
        d.insert_temp(Id::new("mobile-tools-open"), state.open);
        d.insert_temp(id, state);
    });
    selected
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phone_tools_leave_canvas_space_and_keep_touch_targets_inside_viewport() {
        for width in [320.0, 360.0, 412.0, 800.0] {
            let ctx = egui::Context::default();
            ctx.data_mut(|d| d.insert_temp(Id::new("polymath.mobile"), true));
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 600.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let _ = toolbar(
                    ui,
                    "test",
                    &[("Save", "save"), ("Undo", "undo"), ("Redo", "redo")],
                    &[],
                );
                assert!(
                    ui.available_height() >= 400.0,
                    "toolbar consumed the phone canvas"
                );
                assert!(
                    ui.max_rect().right() <= width,
                    "toolbar widened the viewport"
                );
            });
            output.textures_delta.clear();
        }
    }
    #[test]
    fn mobile_flag_is_explicit_and_desktop_remains_default() {
        let ctx = egui::Context::default();
        assert!(!enabled(&ctx));
        ctx.data_mut(|d| d.insert_temp(Id::new("polymath.mobile"), true));
        assert!(enabled(&ctx));
    }
}
