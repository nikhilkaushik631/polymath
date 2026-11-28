//! Native egui touch controls. No document or platform dependencies.
#![forbid(unsafe_code)]

pub mod touch;

use egui::{Button, Frame, Id, Margin, ScrollArea, Ui, Vec2};

pub fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(Id::new("polymath.mobile"))
            .unwrap_or(false)
    })
}

/// Phone lists use a quiet floating indicator, never a desktop-sized gutter.
/// Call inside the UI scope that owns a ScrollArea; desktop styles are unchanged.
pub fn apply_scroll_style(ui: &mut Ui) {
    if !enabled(ui.ctx()) {
        return;
    }
    let scroll = &mut ui.spacing_mut().scroll;
    scroll.floating = true;
    scroll.bar_width = 5.0;
    scroll.floating_width = 3.0;
    scroll.floating_allocated_width = 0.0;
    scroll.handle_min_length = 32.0;
    scroll.bar_inner_margin = 2.0;
    scroll.bar_outer_margin = 0.0;
    scroll.dormant_background_opacity = 0.0;
    scroll.active_background_opacity = 0.0;
    scroll.interact_background_opacity = 0.0;
}

/// Apply to forms/inspectors only, so document geometry keeps its own scale.
pub fn apply_control_style(ui: &mut Ui) {
    if !enabled(ui.ctx()) {
        return;
    }
    apply_scroll_style(ui);
    ui.spacing_mut().interact_size.y = 48.0;
    ui.spacing_mut().button_padding = Vec2::new(12.0, 10.0);
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.spacing_mut().slider_width = (ui.available_width() - 100.0).max(48.0);
}

/// Scroll mode moves the canvas; Select/Edit mode preserves selection/drawing drags.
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
pub fn side_panel(ui: &Ui, id: impl egui::AsIdSalt, left: bool, width: f32) -> egui::Panel {
    if enabled(ui.ctx()) {
        egui::Panel::bottom(id).exact_size((ui.available_height() * 0.45).min(320.0).max(0.0))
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

#[derive(Clone, Copy)]
struct Palette {
    surface: egui::Color32,
    ink: egui::Color32,
    muted: egui::Color32,
    border: egui::Color32,
    hover: egui::Color32,
    accent: egui::Color32,
}

fn palette(ui: &Ui, name: &str) -> Palette {
    use egui::Color32 as C;
    let dark = ui.visuals().dark_mode;
    let (light, night) = match name {
        "writer" => ((44, 105, 113), (137, 204, 207)),
        "sheets" => ((45, 111, 73), (135, 209, 162)),
        "slides" => ((161, 85, 64), (233, 161, 139)),
        "images" => ((142, 104, 49), (224, 192, 128)),
        _ => ((42, 95, 126), (135, 188, 218)),
    };
    let (r, g, b) = if dark { night } else { light };
    Palette {
        surface: C::from_gray(if dark { 35 } else { 255 }),
        ink: C::from_gray(if dark { 240 } else { 25 }),
        muted: C::from_gray(if dark { 172 } else { 102 }),
        border: C::from_gray(if dark { 62 } else { 218 }),
        hover: C::from_gray(if dark { 49 } else { 237 }),
        accent: C::from_rgb(r, g, b),
    }
}

fn phone_font(ui: &Ui, size: f32) -> egui::FontId {
    let family = egui::FontFamily::Name("polymath-phone".into());
    if ui
        .ctx()
        .fonts(|fonts| fonts.definitions().families.contains_key(&family))
    {
        egui::FontId::new(size, family)
    } else {
        egui::FontId::proportional(size)
    }
}

// Reuse the application's licensed Lucide artwork; no new assets or font glyphs.
// See assets/icons/LICENSE-lucide.txt at the host root.
fn icon(name: &str, size: f32, color: egui::Color32) -> egui::Image<'static> {
    use std::collections::HashMap;
    use std::sync::{Arc, OnceLock};
    static ICONS: OnceLock<HashMap<&'static str, Arc<[u8]>>> = OnceLock::new();
    let icons = ICONS.get_or_init(|| {
        let originals: &[(&str, &[u8])] = &[
            (
                "tools",
                include_bytes!("../../../assets/icons/lucide/sliders-horizontal.svg"),
            ),
            (
                "scroll",
                include_bytes!("../../../assets/icons/lucide/hand.svg"),
            ),
            (
                "edit",
                include_bytes!("../../../assets/icons/lucide/pencil.svg"),
            ),
            (
                "select",
                include_bytes!("../../../assets/icons/lucide/text-cursor-input.svg"),
            ),
            (
                "selection",
                include_bytes!("../../../assets/icons/lucide/text-select.svg"),
            ),
            (
                "find",
                include_bytes!("../../../assets/icons/lucide/search.svg"),
            ),
            (
                "fit",
                include_bytes!("../../../assets/icons/lucide/maximize.svg"),
            ),
            (
                "save",
                include_bytes!("../../../assets/icons/lucide/save.svg"),
            ),
            (
                "undo",
                include_bytes!("../../../assets/icons/lucide/undo-2.svg"),
            ),
            (
                "redo",
                include_bytes!("../../../assets/icons/lucide/redo-2.svg"),
            ),
            (
                "format",
                include_bytes!("../../../assets/icons/lucide/type.svg"),
            ),
            (
                "slides",
                include_bytes!("../../../assets/icons/lucide/layout-grid.svg"),
            ),
            (
                "export",
                include_bytes!("../../../assets/icons/lucide/move-right.svg"),
            ),
            (
                "next",
                include_bytes!("../../../assets/icons/lucide/chevron-right.svg"),
            ),
        ];
        originals
            .iter()
            .map(|(name, bytes)| {
                let svg = String::from_utf8_lossy(bytes)
                    .replace("currentColor", "#ffffff")
                    .replace("stroke-width=\"2\"", "stroke-width=\"1.75\"");
                (*name, Arc::from(svg.into_bytes().into_boxed_slice()))
            })
            .collect()
    });
    let bytes = icons.get(name).cloned().unwrap_or_default();
    egui::Image::from_bytes(
        format!("bytes://polymath-mobile/{name}.svg"),
        egui::load::Bytes::Shared(bytes),
    )
    .fit_to_exact_size(Vec2::splat(size))
    .tint(color)
}

fn action(
    ui: &mut Ui,
    label: &str,
    glyph: &str,
    width: f32,
    selected: bool,
    allowed: bool,
    colors: Palette,
) -> egui::Response {
    let button = Button::new(
        egui::RichText::new(label)
            .font(phone_font(ui, 11.5))
            .color(egui::Color32::TRANSPARENT),
    )
    .frame(false)
    .min_size(Vec2::new(width, 48.0))
    .truncate();
    // Only modes and the drawer are toggles; Save/Undo/etc. stay ordinary buttons.
    let button = if matches!(glyph, "tools" | "scroll" | "edit" | "select" | "selection") {
        button.selected(selected)
    } else {
        button
    };
    let response = ui
        .add_enabled_ui(allowed, |ui| ui.add_sized([width, 48.0], button))
        .inner;
    let rect = response.rect;
    if selected || (allowed && (response.hovered() || response.is_pointer_button_down_on())) {
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(2.0, 0.0)),
            9,
            if selected {
                colors.accent.gamma_multiply(0.14)
            } else {
                colors.hover
            },
        );
    }
    let ink = if !allowed {
        colors.muted
    } else if selected {
        colors.accent
    } else {
        colors.ink
    };
    icon(glyph, 21.0, ink).paint_at(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.top() + 15.0),
            Vec2::splat(21.0),
        ),
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 9.0),
        egui::Align2::CENTER_CENTER,
        label,
        phone_font(ui, 11.5),
        if allowed { colors.ink } else { colors.muted },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            9,
            egui::Stroke::new(2.0, colors.accent),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn command_row(ui: &mut Ui, command: &Command, colors: Palette) -> egui::Response {
    let ink = if command.enabled {
        colors.ink
    } else {
        colors.muted
    };
    let width = ui.available_width();
    let text = ui.painter().layout(
        command.label.clone(),
        phone_font(ui, 15.0),
        ink,
        (width - 44.0).max(1.0),
    );
    let height = (text.size().y + 20.0).max(48.0);
    let response = ui.add_enabled(
        command.enabled,
        Button::new(egui::RichText::new(&command.label).color(egui::Color32::TRANSPARENT))
            .frame(false)
            .min_size(Vec2::new(width, height))
            .truncate(),
    );
    let rect = response.rect;
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 8, colors.hover);
    }
    ui.painter().galley(
        egui::pos2(rect.left() + 8.0, rect.center().y - text.size().y * 0.5),
        text,
        ink,
    );
    icon("next", 16.0, colors.muted).paint_at(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.right() - 13.0, rect.center().y),
            Vec2::splat(16.0),
        ),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            8,
            egui::Stroke::new(2.0, colors.accent),
            egui::StrokeKind::Inside,
        );
    }
    response
}

/// Common actions remain visible; the command drawer scrolls independently of the canvas.
/// The caller dispatches through its existing UI command handler, including dialogs and undo.
pub fn toolbar(
    ui: &mut Ui,
    name: &str,
    quick: &[(&str, &str)],
    commands: &[Command],
) -> Option<String> {
    apply_scroll_style(ui);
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
    let colors = palette(ui, name);
    let has_mode = matches!(name, "writer" | "sheets" | "slides");
    let mut selected = None;
    egui::Panel::bottom(id.with("bar"))
        .frame(
            Frame::NONE
                .fill(colors.surface)
                .inner_margin(Margin::symmetric(8, 4)),
        )
        .show(ui, |ui| {
            let width = ((ui.available_width()
                - (quick.len() + usize::from(has_mode)) as f32 * 4.0)
                / (1 + quick.len() + usize::from(has_mode)) as f32)
                .clamp(48.0, 72.0);
            ScrollArea::horizontal()
                .id_salt(id.with("quick-scroll"))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if action(ui, "Tools", "tools", width, state.open, true, colors).clicked() {
                            state.open = !state.open;
                        }
                        if has_mode {
                            let scrolling = scroll_mode(ui.ctx(), name);
                            let selection_mode = matches!(name, "writer" | "sheets");
                            if action(
                                ui,
                                if scrolling { "Scroll" } else if selection_mode { "Select" } else { "Edit" },
                                if scrolling { "scroll" } else if selection_mode { "selection" } else { "edit" },
                                width,
                                true,
                                true,
                                colors,
                            )
                            .on_hover_text(if selection_mode {
                                "Tap to switch modes. Scroll moves the view; Select lets you drag across text or cells."
                            } else {
                                "Tap to switch modes. Scroll moves the view; Edit lets you select and edit slide objects."
                            })
                            .clicked()
                            {
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(Id::new(("mobile-scroll-mode", name)), !scrolling)
                                });
                            }
                        }
                        for &(label, command) in quick {
                            let allowed = commands
                                .iter()
                                .find(|c| c.id == command)
                                .is_none_or(|c| c.enabled);
                            let glyph = match label {
                                "Save" => "save",
                                "Undo" => "undo",
                                "Redo" => "redo",
                                "Format" => "format",
                                "Slides" => "slides",
                                "Export" => "export",
                                "Select" => "select",
                                "Find" => "find",
                                "Fit" => "fit",
                                _ => "tools",
                            };
                            let active = name == "reader"
                                && command == "view.select_tool"
                                && !scroll_mode(ui.ctx(), name);
                            if action(ui, label, glyph, width, active, allowed, colors).clicked() {
                                selected = Some(command.to_owned());
                            }
                        }
                    });
                });
        });
    if state.open {
        // Modal input isolation keeps a swipe or tap in the sheet from reaching
        // the document. The header stays visible above an independent tool list.
        let bounds = ui.ctx().content_rect();
        let height = (bounds.height() - 24.0).clamp(0.0, 640.0);
        let width = (bounds.width() - 24.0).clamp(0.0, 560.0);
        let modal = egui::Modal::new(id.with("drawer"))
            .area(
                egui::Modal::default_area(id.with("drawer"))
                    .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -12.0)),
            )
            .frame(
                Frame::NONE
                    .fill(colors.surface)
                    .stroke(egui::Stroke::new(1.0, colors.border))
                    .corner_radius(14)
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ui.ctx(), |ui| {
                ui.set_width((width - 24.0).max(1.0));
                apply_scroll_style(ui);
                ui.horizontal(|ui| {
                    let title = match name {
                        "writer" => "Writing tools",
                        "sheets" => "Sheet tools",
                        "slides" => "Slide tools",
                        "images" => "Image tools",
                        _ => "Tools",
                    };
                    ui.add_sized(
                        [(ui.available_width() - 72.0).max(1.0), 48.0],
                        egui::Label::new(
                            egui::RichText::new(title)
                                .font(phone_font(ui, 18.0))
                                .strong()
                                .color(colors.ink),
                        )
                        .halign(egui::Align::Min)
                        .truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_sized(
                                [64.0, 48.0],
                                Button::new(
                                    egui::RichText::new("Done")
                                        .font(phone_font(ui, 14.0))
                                        .color(colors.ink),
                                )
                                .fill(colors.accent.gamma_multiply(0.10))
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(9),
                            )
                            .clicked()
                        {
                            state.open = false;
                        }
                    });
                });
                ui.scope(|ui| {
                    // The engine's text-edit theme may be borderless. Give
                    // search its own field surface and stable focus ring.
                    ui.visuals_mut().weak_text_color = Some(colors.muted);
                    let response = ui.add_sized(
                        [ui.available_width(), 48.0],
                        egui::TextEdit::singleline(&mut state.query)
                            .id(id.with("search"))
                            .hint_text("Find a tool")
                            .font(phone_font(ui, 15.0))
                            .text_color(colors.ink)
                            .min_size(Vec2::new(0.0, 48.0))
                            .frame(
                                Frame::NONE
                                    .fill(colors.hover)
                                    .stroke(egui::Stroke::new(1.0, colors.border))
                                    .corner_radius(9)
                                    .inner_margin(Margin::symmetric(12, 10)),
                            ),
                    );
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            response.rect.shrink(1.0),
                            9,
                            egui::Stroke::new(2.0, colors.accent),
                            egui::StrokeKind::Inside,
                        );
                    }
                });
                ScrollArea::vertical()
                    .id_salt(id.with("list"))
                    .max_height((height - 136.0).max(1.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Keep the indicator beside rows and the search field
                        // fixed above results while they scroll or are filtered.
                        ui.set_width((ui.available_width() - 8.0).max(1.0));
                        let query = state.query.trim().to_lowercase();
                        let mut groups: Vec<(&str, Vec<&Command>)> = Vec::new();
                        for command in commands.iter().filter(|c| {
                            !c.group.is_empty()
                                && c.group != "Agents"
                                && (c.label.to_lowercase().contains(&query)
                                    || c.group.to_lowercase().contains(&query))
                        }) {
                            if let Some((_, rows)) =
                                groups.iter_mut().find(|(group, _)| *group == command.group)
                            {
                                rows.push(command);
                            } else {
                                groups.push((&command.group, vec![command]));
                            }
                        }
                        if groups.is_empty() {
                            ui.add_space(16.0);
                            ui.label(egui::RichText::new("No matching tools.").color(colors.muted));
                        }
                        for (group, rows) in groups {
                            ui.add_space(12.0);
                            ui.label(
                                egui::RichText::new(group)
                                    .font(phone_font(ui, 12.0))
                                    .strong()
                                    .color(colors.muted),
                            );
                            ui.add_space(2.0);
                            for command in rows {
                                if command_row(ui, command, colors).clicked() {
                                    selected = Some(command.id.clone());
                                    state.open = false;
                                }
                            }
                        }
                    });
            });
        if modal.should_close() {
            state.open = false;
        }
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
    fn open_tools_and_inspector_stay_inside_short_phone_viewport() {
        for height in [240.0, 360.0, 600.0] {
            let ctx = egui::Context::default();
            ctx.data_mut(|d| {
                d.insert_temp(Id::new("polymath.mobile"), true);
                d.insert_temp(
                    Id::new(("mobile-tools", "test")),
                    Tools {
                        open: true,
                        query: String::new(),
                    },
                );
            });
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(360.0, height),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let _ = toolbar(ui, "test", &[], &[]);
                    side_panel(ui, "test-inspector", false, 280.0).show(ui, |ui| {
                        ui.label("Inspector");
                    });
                    assert!(
                        ui.available_height() > 0.0,
                        "tools covered the canvas at height {height}"
                    );
                    assert!(ui.max_rect().bottom() <= height);
                },
            );
            output.textures_delta.clear();
        }
    }

    #[test]
    fn filtering_tools_keeps_search_stationary_inside_short_viewports() {
        for size in [Vec2::new(320.0, 520.0), Vec2::new(700.0, 360.0)] {
            let ctx = egui::Context::default();
            let id = Id::new(("mobile-tools", "test"));
            ctx.data_mut(|d| {
                d.insert_temp(Id::new("polymath.mobile"), true);
                d.insert_temp(
                    id,
                    Tools {
                        open: true,
                        query: String::new(),
                    },
                );
            });
            let commands: Vec<_> = (0..30)
                .map(|n| Command {
                    id: format!("command-{n}"),
                    label: format!("Document action {n}"),
                    group: "Document".into(),
                    enabled: true,
                })
                .collect();
            let render = || {
                for _ in 0..4 {
                    let mut output = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            toolbar(ui, "test", &[], &commands);
                        },
                    );
                    output.textures_delta.clear();
                }
                ctx.read_response(id.with("search"))
                    .expect("visible search")
                    .rect
            };
            let before = render();
            ctx.data_mut(|d| {
                d.insert_temp(
                    id,
                    Tools {
                        open: true,
                        query: "No matching action".into(),
                    },
                )
            });
            let after = render();
            assert!(ctx.content_rect().contains_rect(after));
            assert!(
                (before.top() - after.top()).abs() < 1.0,
                "filtering must not move the focused field"
            );
            assert_eq!(before.size(), after.size());
        }
    }

    #[test]
    fn back_closes_tools_without_dispatching_a_command() {
        let ctx = egui::Context::default();
        let id = Id::new(("mobile-tools", "test"));
        ctx.data_mut(|d| {
            d.insert_temp(Id::new("polymath.mobile"), true);
            d.insert_temp(
                id,
                Tools {
                    open: true,
                    query: "Save".into(),
                },
            );
            d.insert_temp(Id::new("mobile-close-tools"), true);
        });
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            assert!(toolbar(ui, "test", &[], &[]).is_none());
        });
        output.textures_delta.clear();
        assert!(!ctx.data(|d| d.get_temp::<Tools>(id).unwrap().open));
        assert!(
            !ctx.data(|d| d.get_temp::<bool>(Id::new("mobile-tools-open")))
                .unwrap_or(false)
        );
    }

    #[test]
    fn compact_actions_keep_touch_targets_and_keyboard_activation() {
        let ctx = egui::Context::default();
        for pressed in [false, true] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(360.0, 600.0),
                    )),
                    events: if pressed {
                        vec![egui::Event::Key {
                            key: egui::Key::Enter,
                            physical_key: Some(egui::Key::Enter),
                            pressed: true,
                            repeat: false,
                            modifiers: egui::Modifiers::NONE,
                        }]
                    } else {
                        Vec::new()
                    },
                    ..Default::default()
                },
                |ui| {
                    let colors = palette(ui, "writer");
                    let response = action(ui, "Format", "format", 48.0, false, true, colors);
                    assert_eq!(response.rect.size(), Vec2::splat(48.0));
                    if !pressed {
                        response.request_focus();
                    }
                    assert_eq!(response.clicked(), pressed);
                },
            );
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
