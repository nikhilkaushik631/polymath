//! Shared controls from the local egui 0.37 port of egui-shadcn.
use crate::Workspace;
use egui::Color32;
use egui_shadcn::{
    Theme,
    tokens::{ColorPalette, DEFAULT_FOCUS, DEFAULT_MOTION, DEFAULT_RADIUS},
};

/// Apply the native host theme; shared with component verification fixtures.
pub(crate) fn apply_app_theme(ctx: &egui::Context, dark: bool) {
    let chrome = chrome(dark);
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut style = egui::Style {
        visuals: if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        },
        ..Default::default()
    };
    style.visuals.override_text_color = Some(chrome.ink);
    style.visuals.weak_text_color = Some(chrome.muted);
    style.visuals.panel_fill = chrome.canvas;
    style.visuals.window_fill = chrome.surface;
    style.visuals.widgets.inactive.weak_bg_fill = chrome.surface;
    style.visuals.widgets.hovered.weak_bg_fill = chrome.hover;
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, chrome.line);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, chrome.line);
    style.visuals.selection.bg_fill = egui::Color32::from_gray(if dark { 80 } else { 210 });
    style.visuals.selection.stroke = egui::Stroke::new(1.0, style.visuals.text_color());
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));
    ctx.set_style_of(
        if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        },
        style,
    );
}

pub(crate) fn command_shortcut(ctx: &egui::Context, key: egui::Key) -> String {
    ctx.format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key))
}

/// Toolbar actions use one compact height, independent of an editor's widget sizing.
pub(crate) fn toolbar_action(
    ui: &mut egui::Ui,
    label: &str,
    icon: &str,
    dark: bool,
    primary: bool,
) -> egui::Response {
    let colors = chrome(dark);
    let accent = Workspace::Reader.accent(dark);
    let ink = if primary {
        if dark { colors.canvas } else { Color32::WHITE }
    } else {
        colors.ink
    };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);
        ui.spacing_mut().interact_size.y = 30.0;
        ui.add(
            egui::Button::image_and_text(
                crate::icons::image(icon, 14.0, ink),
                egui::RichText::new(label).size(12.0).color(ink),
            )
            .min_size(egui::vec2(0.0, 30.0))
            .corner_radius(6)
            .fill(if primary { accent } else { colors.surface })
            .stroke(egui::Stroke::new(
                1.0,
                if primary { accent } else { colors.line },
            )),
        )
    })
    .inner
}

pub(crate) fn toolbar_separator(ui: &mut egui::Ui, dark: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 20.0), egui::Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range(),
        egui::Stroke::new(1.0, chrome(dark).line),
    );
}

/// Neutral chrome shared by the host bar, Home, and read-only viewers.
/// Document canvases keep their own colors; workspace accents identify actions.
#[derive(Clone, Copy)]
pub(crate) struct Chrome {
    pub canvas: Color32,
    pub surface: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub hover: Color32,
}

pub(crate) fn chrome(dark: bool) -> Chrome {
    let gray = Color32::from_gray;
    if dark {
        Chrome {
            canvas: gray(22),
            surface: gray(35),
            ink: gray(240),
            muted: gray(172),
            line: gray(62),
            hover: gray(49),
        }
    } else {
        Chrome {
            canvas: gray(250),
            surface: Color32::WHITE,
            ink: gray(25),
            muted: gray(102),
            line: gray(218),
            hover: gray(237),
        }
    }
}

/// Keep host controls legible when an embedded editor changes the context style.
pub(crate) fn host_visuals(dark: bool) -> egui::Visuals {
    let colors = chrome(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(colors.ink);
    visuals.weak_text_color = Some(colors.muted);
    visuals.panel_fill = colors.canvas;
    visuals.window_fill = colors.surface;
    visuals
}

/// Shared treatment for app-owned confirmation and notice dialogs.
pub(crate) fn modal_frame(dark: bool) -> egui::Frame {
    let colors = chrome(dark);
    egui::Frame::new()
        .fill(colors.surface)
        .stroke(egui::Stroke::new(1.0, colors.line))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(20))
}

/// Phone actions use one bounded sheet, never a desktop menu inherited from a
/// horizontal toolbar. The title and dismissal stay visible while options scroll.
pub(crate) fn mobile_action_sheet(
    ctx: &egui::Context,
    id: egui::Id,
    title: &str,
    subtitle: Option<&str>,
    dark: bool,
    content: impl FnOnce(&mut egui::Ui),
) -> bool {
    let colors = chrome(dark);
    let bounds = ctx.content_rect();
    let width = (bounds.width() - 48.0).clamp(160.0, 440.0);
    let mut done = false;
    let frame = ctx.cumulative_frame_nr();
    let opening = ctx.data_mut(|data| {
        let key = id.with("last-visible-frame");
        let previous = data.get_temp::<u64>(key);
        data.insert_temp(key, frame);
        previous.is_none_or(|previous| previous.saturating_add(1) < frame)
    });
    let owner = id.with("back");
    let escape = craft::keymap::Chord::plain(craft::keymap::Key::Escape);
    craft::ui::runtime::keys::capture(ctx, owner, escape);
    let back = craft::ui::runtime::keys::take_claimed(ctx, owner, escape);
    let response = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -8.0]))
        .frame(
            egui::Frame::NONE
                .fill(colors.surface)
                .corner_radius(16)
                .inner_margin(16),
        )
        .show(ctx, |ui| {
            *ui.visuals_mut() = host_visuals(dark);
            polymath_mobile_ui::apply_scroll_style(ui);
            let family = egui::FontFamily::Name("polymath-phone".into());
            if ctx.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
                for font in ui.style_mut().text_styles.values_mut() {
                    font.family = family.clone();
                }
            }
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
            ui.spacing_mut().interact_size = egui::vec2(48.0, 48.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(width - 72.0, 48.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(egui::RichText::new(title).size(20.0).strong())
                                .truncate(),
                        );
                    },
                );
                let dismiss = ui.add_sized([64.0, 48.0], egui::Button::new("Done").frame(false));
                if opening {
                    // Sliders otherwise receive initial focus and scroll their
                    // captions out of view. Keep opening focus in the fixed header.
                    dismiss.request_focus();
                }
                done = dismiss.clicked();
            });
            if let Some(subtitle) = subtitle {
                ui.add(
                    egui::Label::new(egui::RichText::new(subtitle).size(13.0).color(colors.muted))
                        .truncate(),
                );
                ui.add_space(8.0);
            }
            ui.separator();
            let options = egui::ScrollArea::vertical()
                .id_salt(id.with("options"))
                .max_height((bounds.height() - 164.0).max(48.0))
                .auto_shrink([false, true]);
            let options = if opening {
                options.vertical_scroll_offset(0.0)
            } else {
                options
            };
            options.show(ui, content);
        });
    done || back || response.should_close()
}

/// Consistent touch target and semantic button, with a wrapped label and optional
/// explanation. Painting the content explicitly keeps icons/text aligned even
/// when the parent toolbar flows right-to-left.
pub(crate) fn mobile_action_row(
    ui: &mut egui::Ui,
    label: &str,
    icon: &str,
    detail: Option<&str>,
    selected: bool,
    dark: bool,
) -> egui::Response {
    let colors = chrome(dark);
    let ink = if ui.is_enabled() {
        colors.ink
    } else {
        colors.muted
    };
    let width = ui.available_width();
    let text_width = (width - 76.0).max(1.0);
    let text = ui.painter().layout(
        label.to_owned(),
        egui::FontId::new(15.0, egui::TextStyle::Body.resolve(ui.style()).family),
        ink,
        text_width,
    );
    let detail = detail.map(|value| {
        ui.painter().layout(
            value.to_owned(),
            egui::FontId::new(12.5, egui::TextStyle::Body.resolve(ui.style()).family),
            colors.muted,
            text_width,
        )
    });
    let text_height = text.size().y + detail.as_ref().map_or(0.0, |text| text.size().y + 4.0);
    let height = (text_height + 24.0).max(52.0);
    let response = ui.add_sized(
        [width, height],
        egui::Button::new(egui::RichText::new(label).color(egui::Color32::TRANSPARENT))
            .frame(false)
            .selected(selected)
            .truncate(),
    );
    let rect = response.rect;
    if selected || response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 10, colors.hover);
    }
    crate::icons::paint(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 22.0, rect.center().y),
            egui::Vec2::splat(22.0),
        ),
        icon,
        21.0,
        ink,
    );
    let origin = egui::pos2(rect.left() + 44.0, rect.center().y - text_height / 2.0);
    let detail_y = origin.y + text.size().y + 4.0;
    ui.painter().galley(origin, text, ink);
    if let Some(detail) = detail {
        ui.painter()
            .galley(egui::pos2(origin.x, detail_y), detail, colors.muted);
    }
    if selected {
        crate::icons::paint(
            ui,
            egui::Rect::from_center_size(
                egui::pos2(rect.right() - 17.0, rect.center().y),
                egui::Vec2::splat(18.0),
            ),
            "check",
            18.0,
            colors.ink,
        );
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            10,
            egui::Stroke::new(2.0, Workspace::Reader.accent(dark)),
            egui::StrokeKind::Inside,
        );
    }
    response
}

pub(crate) fn theme(dark: bool, workspace: Workspace) -> Theme {
    let chrome = chrome(dark);
    let mut palette = if dark {
        ColorPalette::dark()
    } else {
        ColorPalette::light()
    };
    // Keep the upstream component states, but map its semantic colors to
    // Polymath's neutral surfaces and the active workspace's accent.
    let accent = if workspace == Workspace::Home {
        Color32::from_gray(if dark { 235 } else { 29 })
    } else {
        workspace.accent(dark)
    };
    palette.primary = accent;
    palette.primary_foreground = if dark {
        Color32::from_gray(22)
    } else {
        Color32::WHITE
    };
    palette.ring = accent;
    palette.background = chrome.canvas;
    palette.foreground = chrome.ink;
    palette.card = chrome.surface;
    palette.card_foreground = palette.foreground;
    palette.border = chrome.line;
    palette.secondary = chrome.hover;
    palette.secondary_foreground = palette.foreground;
    palette.muted = palette.secondary;
    palette.muted_foreground = chrome.muted;
    Theme {
        palette,
        motion: DEFAULT_MOTION,
        radius: DEFAULT_RADIUS,
        focus: DEFAULT_FOCUS,
    }
}

/// One file-tab treatment for Reader and all document editors.
#[derive(Clone)]
pub(crate) struct FileTab<'a> {
    pub title: &'a str,
    pub tooltip: &'a str,
    pub icon: egui::Image<'static>,
    pub active: bool,
    pub dirty: bool,
    pub dark: bool,
    pub accent: Color32,
}

pub(crate) struct FileTabResponse {
    pub selected: bool,
    pub closed: bool,
    pub response: egui::Response,
}

impl FileTab<'_> {
    fn title_width(&self) -> f32 {
        (compact_file_title(self.title).chars().count() as f32 * 6.8 + 32.0).clamp(90.0, 194.0)
    }

    pub fn show(self, ui: &mut egui::Ui) -> FileTabResponse {
        let colors = chrome(self.dark);
        let mobile = polymath_mobile_ui::enabled(ui.ctx());
        let height = if mobile { 48.0 } else { 28.0 };
        let width = self.title_width();
        let mut selected = false;
        let mut closed = false;
        let mut focused = false;
        let frame = egui::Frame::NONE
            .fill(if self.active {
                colors.surface
            } else {
                Color32::TRANSPARENT
            })
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius {
                nw: 5,
                ne: 5,
                sw: 0,
                se: 0,
            })
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                if !mobile {
                    ui.spacing_mut().button_padding = egui::vec2(6.0, 4.0);
                    ui.spacing_mut().interact_size.y = height;
                }
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let title = compact_file_title(self.title);
                    let label = egui::RichText::new(title).size(12.5).color(if self.active {
                        colors.ink
                    } else {
                        colors.muted
                    });
                    let button = ui.add_sized(
                        egui::vec2(width, height),
                        egui::Button::image_and_text(self.icon, label)
                            .frame(false)
                            .wrap_mode(egui::TextWrapMode::Truncate),
                    );
                    button.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            true,
                            self.active,
                            self.title,
                        )
                    });
                    focused |= button.has_focus();
                    selected = button.on_hover_text(self.tooltip).clicked();
                    if self.dirty {
                        ui.label(egui::RichText::new("•").size(13.0).color(self.accent))
                            .on_hover_text("Unsaved changes");
                    }
                    let close_label = format!("Close {}", self.title);
                    let close = ui.add_sized(
                        egui::vec2(if mobile { 48.0 } else { 26.0 }, height),
                        egui::Button::image(crate::icons::image("x", 13.0, colors.muted))
                            .frame(false),
                    );
                    close.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &close_label)
                    });
                    focused |= close.has_focus();
                    closed = close.on_hover_text(close_label).clicked();
                });
            });
        let rect = frame.response.rect;
        if self.active {
            ui.painter().hline(
                rect.left() + 6.0..=rect.right() - 6.0,
                rect.bottom() - 1.0,
                egui::Stroke::new(2.0, self.accent),
            );
        }
        if focused {
            ui.painter().rect_stroke(
                rect,
                6,
                egui::Stroke::new(1.5, self.accent),
                egui::StrokeKind::Inside,
            );
        }
        FileTabResponse {
            selected,
            closed,
            response: frame.response,
        }
    }
}

#[derive(Default)]
pub(crate) struct FileTabsResponse {
    pub selected: Option<usize>,
    pub closed: Option<usize>,
    pub open: bool,
}

/// Bounded scrolling with fixed controls: opening and finding a file never
/// requires scrolling to the end of the strip.
pub(crate) fn file_tab_strip(
    ui: &mut egui::Ui,
    id: &'static str,
    tabs: &[FileTab<'_>],
    reveal_active: bool,
    dark: bool,
) -> FileTabsResponse {
    if polymath_mobile_ui::enabled(ui.ctx()) {
        return mobile_file_tab_strip(ui, id, tabs, dark);
    }
    let mut result = FileTabsResponse::default();
    let colors = chrome(dark);
    let mobile = polymath_mobile_ui::enabled(ui.ctx());
    let size = if mobile { 48.0 } else { 32.0 };
    let gap = 4.0;
    let width = ui.available_width();
    let menu_width = if tabs.len() > 1 {
        size + 20.0 + gap
    } else {
        0.0
    };
    let controls_width = size + gap + menu_width;
    let content_width: f32 = tabs
        .iter()
        .map(|tab| {
            tab.title_width()
                + if mobile { 66.0 } else { 44.0 }
                + if tab.dirty { 14.0 } else { 0.0 }
                + gap
        })
        .sum();
    let overflow = content_width > width - controls_width;
    let arrows_width = if overflow { 2.0 * (size + gap) } else { 0.0 };
    let viewport_width = (width - controls_width - arrows_width)
        .max(40.0)
        .min(content_width.max(40.0));
    let state_id = ui.make_persistent_id((id, "position"));
    let (previous_offset, previous_max) = ui
        .ctx()
        .data(|data| data.get_temp::<(f32, f32)>(state_id).unwrap_or_default());
    let requested = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<f32>(state_id.with("requested")));
    let mut delta = requested.map_or(0.0, |offset| offset - previous_offset);
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        if overflow
            && tab_strip_action(
                ui,
                "chevron-left",
                "Scroll tabs left",
                size,
                colors,
                previous_offset > 0.5,
            )
            .clicked()
        {
            delta = -viewport_width * 0.75;
        }
        let output = ui
            .allocate_ui_with_layout(
                egui::vec2(viewport_width, size),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let mut scroll = egui::ScrollArea::horizontal()
                        .id_salt(id)
                        .max_width(viewport_width)
                        .auto_shrink([false, true])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                        );
                    if delta != 0.0 {
                        scroll =
                            scroll.horizontal_scroll_offset((previous_offset + delta).max(0.0));
                    }
                    scroll.show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for (index, tab) in tabs.iter().enumerate() {
                                ui.push_id(index, |ui| {
                                    let response = tab.clone().show(ui);
                                    if response.selected {
                                        result.selected = Some(index);
                                    }
                                    if response.closed {
                                        result.closed = Some(index);
                                    }
                                    if tab.active && reveal_active {
                                        response.response.scroll_to_me(Some(egui::Align::Center));
                                    }
                                });
                            }
                        });
                    })
                },
            )
            .inner;
        let max_offset = (output.content_size.x - output.inner_rect.width()).max(0.0);
        let mut offset = output.state.clamped_offset().x;
        if overflow
            && tab_strip_action(
                ui,
                "chevron-right",
                "Scroll tabs right",
                size,
                colors,
                previous_offset < previous_max - 0.5,
            )
            .clicked()
        {
            offset = (offset + viewport_width * 0.75).min(max_offset);
            ui.ctx()
                .data_mut(|d| d.insert_temp(state_id.with("requested"), offset));
            ui.ctx().request_repaint();
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(state_id, (offset, max_offset)));
        result.open = tab_strip_action(ui, "plus", "Open file · ⌘O", size, colors, true).clicked();
        if tabs.len() > 1 {
            let button = egui::Button::image_and_text(
                crate::icons::image("chevron-down", 13.0, colors.muted),
                egui::RichText::new(tabs.len().to_string())
                    .size(12.0)
                    .color(colors.muted),
            )
            .frame(false)
            .min_size(egui::vec2(size + 20.0, size));
            let menu = egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
                ui.set_width(280.0);
                ui.label(
                    egui::RichText::new(format!("Open files · {}", tabs.len()))
                        .size(12.0)
                        .color(colors.muted),
                );
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(280.0)
                    .show(ui, |ui| {
                        for (index, tab) in tabs.iter().enumerate() {
                            let title = if tab.dirty {
                                format!("{}  •", tab.title)
                            } else {
                                tab.title.to_owned()
                            };
                            let entry = ui
                                .add_sized(
                                    egui::vec2(280.0, size),
                                    egui::Button::image_and_text(tab.icon.clone(), title)
                                        .right_text("")
                                        .selected(tab.active)
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                )
                                .on_hover_text(tab.tooltip);
                            entry.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::Button,
                                    true,
                                    tab.active,
                                    format!("Switch to {}", tab.title),
                                )
                            });
                            if entry.clicked() {
                                result.selected = Some(index);
                                ui.close();
                            }
                        }
                    });
            });
            menu.0.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Show all open files")
            });
            menu.0.on_hover_text("Show all open files");
        }
    });
    result
}

/// Phone editors keep the current filename readable. The full document list
/// lives in a sheet instead of competing with scroll arrows and close buttons.
fn mobile_file_tab_strip(
    ui: &mut egui::Ui,
    id: &'static str,
    tabs: &[FileTab<'_>],
    dark: bool,
) -> FileTabsResponse {
    let mut result = FileTabsResponse::default();
    let colors = chrome(dark);
    let active = tabs
        .iter()
        .position(|tab| tab.active)
        .or_else(|| (!tabs.is_empty()).then_some(0));
    let key = egui::Id::new((id, "mobile-picker"));
    let mut expanded = ui.ctx().data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let width = (ui.available_width() - 104.0).max(48.0);
        let title = active
            .map(|i| {
                if tabs[i].dirty {
                    format!("{} •", tabs[i].title)
                } else {
                    tabs[i].title.to_owned()
                }
            })
            .unwrap_or_else(|| "No open files".into());
        let picker = ui.add_sized(
            [width, 48.0],
            egui::Button::image_and_text(
                crate::icons::image("chevron-down", 16.0, colors.muted),
                egui::RichText::new(title).size(14.0),
            )
            .fill(colors.hover)
            .stroke(egui::Stroke::NONE)
            .corner_radius(10)
            .truncate(),
        );
        picker.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Open files")
        });
        if picker.clicked() {
            expanded = true;
        }
        result.open = tab_strip_action(ui, "plus", "Open file", 48.0, colors, true).clicked();
        if tab_strip_action(
            ui,
            "x",
            "Close current file",
            48.0,
            colors,
            active.is_some(),
        )
        .clicked()
        {
            result.closed = active;
        }
    });
    if expanded {
        let dismissed = mobile_action_sheet(
            ui.ctx(),
            key.with("sheet"),
            "Open files",
            None,
            dark,
            |ui| {
                for (index, tab) in tabs.iter().enumerate() {
                    if mobile_action_row(
                        ui,
                        tab.title,
                        "file-text",
                        tab.dirty.then_some("Unsaved changes"),
                        tab.active,
                        dark,
                    )
                    .clicked()
                    {
                        result.selected = Some(index);
                    }
                }
                if tabs.is_empty() {
                    ui.label("Open a file to start working.");
                }
            },
        );
        if dismissed || result.selected.is_some() {
            expanded = false;
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, expanded));
    result
}

fn tab_strip_action(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    size: f32,
    colors: Chrome,
    enabled: bool,
) -> egui::Response {
    let response = ui.add_enabled(
        enabled,
        egui::Button::image(crate::icons::image(icon, 14.0, colors.muted))
            .frame(false)
            .min_size(egui::Vec2::splat(size)),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    response.on_hover_text(label)
}

fn compact_file_title(title: &str) -> String {
    if title.chars().count() <= 25 {
        return title.to_owned();
    }
    let suffix = title
        .rsplit_once('.')
        .filter(|(_, ext)| ext.len() <= 8)
        .map(|(_, ext)| format!(".{ext}"))
        .unwrap_or_default();
    let prefix: String = title.chars().take(24 - suffix.chars().count()).collect();
    format!("{prefix}…{suffix}")
}

#[cfg(test)]
mod file_tab_tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn phone_action_sheet_aligns_wrapped_options_and_dismisses_without_activation() {
        for (width, height) in [(320.0, 520.0), (412.0, 850.0), (640.0, 360.0)] {
            for dark in [false, true] {
                let mut harness = Harness::builder()
                    .with_size(egui::vec2(width, height))
                    .build_ui_state(
                        |ui, state: &mut (bool, bool)| {
                            egui_extras::install_image_loaders(ui.ctx());
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::new("polymath.mobile"), true)
                            });
                            if state.0 {
                                let dismissed = mobile_action_sheet(
                                    ui.ctx(),
                                    egui::Id::new("sheet-regression"),
                                    "File actions",
                                    Some("A long document filename that stays inside the phone"),
                                    dark,
                                    |ui| {
                                        for label in [
                                            "Add to Favorites",
                                            "Show side by side",
                                            "Close current file",
                                        ] {
                                            let r = mobile_action_row(
                                                ui,
                                                label,
                                                "file-text",
                                                None,
                                                false,
                                                dark,
                                            );
                                            assert!(r.rect.height() >= 48.0);
                                            assert!(ui.ctx().content_rect().contains_rect(r.rect));
                                            state.1 |= r.clicked();
                                        }
                                    },
                                );
                                state.0 = !dismissed;
                            }
                        },
                        (true, false),
                    );
                harness.run_steps(5);
                let first = harness
                    .get_by_role_and_label(Role::Button, "Add to Favorites")
                    .rect();
                let split = harness
                    .get_by_role_and_label(Role::Button, "Show side by side")
                    .rect();
                assert_eq!(first.left(), split.left());
                assert_eq!(first.width(), split.width());
                harness.get_by_role_and_label(Role::Button, "Done").click();
                harness.run_steps(3);
                assert_eq!(*harness.state(), (false, false));
            }
        }
    }

    #[test]
    fn phone_editor_file_picker_keeps_filename_and_actions_inside_screen() {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(320.0, 520.0))
            .build_ui_state(
                |ui, state: &mut FileTabsResponse| {
                    egui_extras::install_image_loaders(ui.ctx());
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(egui::Id::new("polymath.mobile"), true));
                    let tabs: Vec<_> = [
                        "First long descriptive document.docx",
                        "Second document.docx",
                    ]
                    .iter()
                    .enumerate()
                    .map(|(i, title)| FileTab {
                        title,
                        tooltip: title,
                        icon: egui::Image::new(Workspace::Writer.icon()),
                        active: i == 0,
                        dirty: i == 0,
                        dark: false,
                        accent: Workspace::Writer.accent(false),
                    })
                    .collect();
                    egui::Panel::top("files").exact_size(56.0).show(ui, |ui| {
                        let response = file_tab_strip(ui, "phone-test", &tabs, false, false);
                        if response.selected.is_some() {
                            state.selected = response.selected;
                        }
                        if response.closed.is_some() {
                            state.closed = response.closed;
                        }
                        state.open |= response.open;
                    });
                },
                FileTabsResponse::default(),
            );
        harness.run_steps(4);
        for label in ["Open files", "Open file", "Close current file"] {
            let r = harness.get_by_role_and_label(Role::Button, label).rect();
            assert!(harness.ctx.content_rect().contains_rect(r));
            assert!(r.width() >= 48.0 && r.height() >= 48.0);
        }
        harness
            .get_by_role_and_label(Role::Button, "Open files")
            .click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Second document.docx")
            .click();
        harness.run_steps(3);
        assert_eq!(harness.state().selected, Some(1));
        assert_eq!(harness.state().closed, None);
        assert!(!harness.state().open);
    }

    #[test]
    fn overflow_keeps_controls_visible_and_menu_selects_hidden_files() {
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(egui::vec2(520.0, 420.0))
                .build_ui_state(
                    |ui, state: &mut FileTabsResponse| {
                        egui_extras::install_image_loaders(ui.ctx());
                        let names = [
                            "First document.docx",
                            "Second document.docx",
                            "Third document.docx",
                            "Fourth document.docx",
                            "Fifth document.docx",
                            "Sixth document.docx",
                        ];
                        let tabs: Vec<_> = names
                            .iter()
                            .enumerate()
                            .map(|(index, title)| FileTab {
                                title,
                                tooltip: title,
                                icon: egui::Image::new(Workspace::Writer.icon())
                                    .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                                active: index == 5,
                                dirty: false,
                                dark,
                                accent: Workspace::Writer.accent(dark),
                            })
                            .collect();
                        ui.allocate_ui(egui::vec2(500.0, 34.0), |ui| {
                            let response = file_tab_strip(ui, "overflow-test", &tabs, false, dark);
                            if response.selected.is_some() {
                                state.selected = response.selected;
                            }
                            if response.closed.is_some() {
                                state.closed = response.closed;
                            }
                            state.open |= response.open;
                        });
                    },
                    FileTabsResponse::default(),
                );
            harness.run_steps(4);
            for label in [
                "Scroll tabs left",
                "Scroll tabs right",
                "Open file · ⌘O",
                "Show all open files",
            ] {
                let rect = harness.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    harness.ctx.content_rect().contains_rect(rect),
                    "{label} was clipped"
                );
            }
            harness
                .get_by_role_and_label(Role::Button, "Scroll tabs right")
                .click();
            harness.run_steps(4);
            harness
                .get_by_role_and_label(Role::Button, "Show all open files")
                .click();
            harness.run_steps(3);
            harness
                .get_by_role_and_label(Role::Button, "Switch to First document.docx")
                .click();
            harness.run_steps(3);
            assert_eq!(harness.state().selected, Some(0));
            assert_eq!(harness.state().closed, None);
            harness
                .get_by_role_and_label(Role::Button, "Open file · ⌘O")
                .click();
            harness.run_steps(3);
            assert!(harness.state().open);
        }
    }

    #[test]
    fn file_tab_keeps_selection_and_close_distinct_with_long_names() {
        let title = "Quarterly planning and delivery notes.docx";
        assert!(compact_file_title(title).ends_with(".docx"));
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(egui::vec2(340.0, 80.0))
                .build_ui_state(
                    |ui, actions: &mut (bool, bool)| {
                        egui_extras::install_image_loaders(ui.ctx());
                        let response = FileTab {
                            title,
                            tooltip: title,
                            icon: egui::Image::new(Workspace::Writer.icon()),
                            active: true,
                            dirty: true,
                            dark,
                            accent: Workspace::Writer.accent(dark),
                        }
                        .show(ui);
                        actions.0 |= response.selected;
                        actions.1 |= response.closed;
                    },
                    (false, false),
                );
            harness.run_steps(3);
            let tab = harness.get_by_role_and_label(Role::Button, title).rect();
            let close_label = format!("Close {title}");
            let close = harness
                .get_by_role_and_label(Role::Button, &close_label)
                .rect();
            assert!(tab.right() < close.left());
            assert!(harness.ctx.content_rect().contains_rect(close));
            harness
                .get_by_role_and_label(Role::Button, &close_label)
                .click();
            harness.run_steps(3);
            assert_eq!(*harness.state(), (false, true));
            *harness.state_mut() = (false, false);
            harness.get_by_role_and_label(Role::Button, title).click();
            harness.run_steps(3);
            assert_eq!(*harness.state(), (true, false));
        }
    }
}
