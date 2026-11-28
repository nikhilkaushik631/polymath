//! Shared controls from the local egui 0.36 port of egui-shadcn.
use crate::Workspace;
use egui::Color32;
use egui_shadcn::{
    Theme,
    tokens::{ColorPalette, DEFAULT_FOCUS, DEFAULT_MOTION, DEFAULT_RADIUS},
};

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

/// Shared treatment for app-owned confirmation and notice dialogs.
pub(crate) fn modal_frame(dark: bool) -> egui::Frame {
    let colors = chrome(dark);
    egui::Frame::new()
        .fill(colors.surface)
        .stroke(egui::Stroke::new(1.0, colors.line))
        .corner_radius(12)
        .inner_margin(egui::Margin::same(20))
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
        (compact_file_title(self.title).chars().count() as f32 * 6.8 + 32.0).clamp(100.0, 204.0)
    }

    pub fn show(self, ui: &mut egui::Ui) -> FileTabResponse {
        let colors = chrome(self.dark);
        let mobile = crate::mobile::enabled(ui.ctx());
        let height = if mobile { 48.0 } else { 28.0 };
        let width = self.title_width();
        let mut selected = false;
        let mut closed = false;
        let mut focused = false;
        let frame = egui::Frame::NONE
            .fill(if self.active {
                colors
                    .surface
                    .lerp_to_gamma(self.accent, if self.dark { 0.17 } else { 0.09 })
            } else {
                Color32::TRANSPARENT
            })
            .stroke(egui::Stroke::new(
                1.0,
                if self.active {
                    colors.line.lerp_to_gamma(self.accent, 0.25)
                } else {
                    Color32::TRANSPARENT
                },
            ))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let title = compact_file_title(self.title);
                    let mut label = egui::RichText::new(title).size(13.0).color(if self.active {
                        colors.ink
                    } else {
                        colors.muted
                    });
                    if self.active {
                        label = label.strong();
                    }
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
                        egui::Button::image(pdfcraft_ui_egui::icons::image(
                            "x",
                            13.0,
                            colors.muted,
                        ))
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
    let mut result = FileTabsResponse::default();
    let colors = chrome(dark);
    let mobile = crate::mobile::enabled(ui.ctx());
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
    let viewport_width = (width - controls_width - arrows_width).max(40.0);
    let state_id = ui.make_persistent_id((id, "position"));
    let (previous_offset, previous_max) = ui
        .ctx()
        .data(|data| data.get_temp::<(f32, f32)>(state_id).unwrap_or_default());
    let mut delta = 0.0;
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
        let mut offset = output.state.offset.x;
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
            let mut state = output.state;
            offset = (offset + viewport_width * 0.75).min(max_offset);
            state.offset.x = offset;
            state.store(ui.ctx(), output.id);
            ui.ctx().request_repaint();
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(state_id, (offset, max_offset)));
        result.open = tab_strip_action(ui, "plus", "Open file · ⌘O", size, colors, true).clicked();
        if tabs.len() > 1 {
            let button = egui::Button::image_and_text(
                pdfcraft_ui_egui::icons::image("chevron-down", 13.0, colors.muted),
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
        egui::Button::image(pdfcraft_ui_egui::icons::image(icon, 14.0, colors.muted))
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
