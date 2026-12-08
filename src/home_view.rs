//! The shared file library. Rendering is separate from native dialogs and document engines.
use crate::{home_fonts, workspace::Workspace};
use egui::{
    Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind, vec2,
};
use std::path::Path;

#[derive(Default)]
pub struct HomeState {
    pub query: String,
    pub kind: Option<Workspace>,
    pub folder: Option<String>,
    pub reduce_motion: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FolderStatus {
    Loading,
    Ready,
    Unavailable,
}
pub struct Folder {
    pub path: String,
    pub files: Vec<String>,
    pub status: FolderStatus,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    OpenDialog,
    OpenArchiveDialog,
    OpenMusicDialog,
    Enter(Workspace),
    ChooseFolder,
    RemoveFolder(String),
    Refresh,
    Open(String),
}

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    canvas: Color32,
    surface: Color32,
    ink: Color32,
    muted: Color32,
    accent: Color32,
    line: Color32,
    hover: Color32,
}
#[derive(Clone, Copy)]
enum HomeDestination {
    Workspace(Workspace),
    Music,
    Archives,
}
impl Palette {
    fn new(dark: bool) -> Self {
        let gray = Color32::from_gray;
        if dark {
            Self {
                dark,
                canvas: gray(22),
                surface: gray(35),
                ink: gray(240),
                muted: gray(172),
                accent: Color32::from_rgb(135, 188, 218),
                line: gray(62),
                hover: gray(48),
            }
        } else {
            Self {
                dark,
                canvas: gray(250),
                surface: gray(237),
                ink: gray(25),
                muted: gray(102),
                accent: Color32::from_rgb(42, 95, 126),
                line: gray(218),
                hover: gray(231),
            }
        }
    }
}

pub fn show(
    ui: &mut egui::Ui,
    state: &mut HomeState,
    recent: &[String],
    folders: &[Folder],
    dark: bool,
) -> Option<Action> {
    // Editors replace the context's font families. New definitions take effect
    // on the next egui pass, so never draw named Home fonts in the old atlas.
    if !home_fonts::ready(ui.ctx()) {
        home_fonts::install(ui.ctx());
        ui.ctx()
            .request_discard("Load Home typography after workspace switch");
        ui.ctx().request_repaint();
        return None;
    }
    let p = Palette::new(dark);
    let mut action = None;
    if state
        .folder
        .as_ref()
        .is_some_and(|path| !folders.iter().any(|f| &f.path == path))
    {
        state.folder = None;
    }
    ui.visuals_mut().override_text_color = Some(p.ink);
    ui.visuals_mut().weak_text_color = Some(p.muted);
    ui.visuals_mut().selection.bg_fill = p.hover;
    ui.visuals_mut().selection.stroke = Stroke::new(1.0, p.ink);
    ui.style_mut().spacing.item_spacing = vec2(8.0, 8.0);
    ui.style_mut().spacing.button_padding = vec2(12.0, 8.0);

    egui::CentralPanel::default().frame(egui::Frame::new().fill(p.canvas).inner_margin(0)).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("home-content").auto_shrink([false, false]).show(ui, |ui| {
            let padding = if ui.available_width() < 620.0 { 18 } else { 30 };
            egui::Frame::new().inner_margin(padding).show(ui, |ui| {
                ui.set_width(ui.available_width());
                home_hero(ui, p, state.reduce_motion, &mut action);
                if !recent.is_empty() {
                    ui.add_space(20.0);
                    recent_work(ui, recent, state.reduce_motion, p, &mut action);
                }
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Your tools").font(home_fonts::heading(19.0)));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Choose where to work")
                            .font(home_fonts::medium(11.5))
                            .color(p.muted),
                    );
                });
                ui.add_space(12.0);
                launchpad(ui, p, state.reduce_motion, &mut action);
                ui.add_space(26.0);
                let selected_folder = state.folder.as_ref().and_then(|path| folders.iter().find(|f| &f.path == path));
                let title = selected_folder.map_or_else(|| "Library".to_string(), |f| basename(&f.path));
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(title).font(home_fonts::heading(19.0))).truncate());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(folder) = selected_folder {
                            ui.menu_button("Folder…", |ui| {
                                if ui.button("Refresh files").clicked() { action = Some(Action::Refresh); ui.close(); }
                                if ui.button("Remove from library").clicked() { action = Some(Action::RemoveFolder(folder.path.clone())); ui.close(); }
                            });
                        }
                    });
                });
                ui.add_space(12.0);
                library_sources(ui, state, folders, p, &mut action);
                ui.add_space(12.0);
                let show_filters = !recent.is_empty() || selected_folder.is_some() || !state.query.is_empty() || state.kind.is_some();
                if show_filters { library_toolbar(ui, state, p); }
                ui.add_space(10.0);
                let paths = selected_folder.map_or(recent, |f| f.files.as_slice());
                let visible = filtered(paths, state);
                let status = selected_folder.map(|f| f.status);
                if status == Some(FolderStatus::Unavailable) {
                    empty(ui, p, "This folder is unavailable", "Choose it again to grant access, or remove it from your library.", Some(("Choose folder…", Action::ChooseFolder)), &mut action);
                } else if status == Some(FolderStatus::Loading) {
                    ui.add_space(30.0);
                    ui.label("Looking for files…");
                    for width in [0.65, 0.45, 0.55] {
                        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width() * width, 12.0), Sense::hover());
                        ui.painter().rect_filled(rect, 3, p.surface);
                        ui.add_space(15.0);
                    }
                } else if visible.is_empty() {
                    if !state.query.is_empty() || state.kind.is_some() {
                        if egui_shadcn::Button::new("Clear filters")
                            .variant(egui_shadcn::ButtonVariant::Outline)
                            .size(egui_shadcn::ButtonSize::Sm)
                            .show(ui, &crate::ui_kit::theme(p.dark, Workspace::Home))
                            .clicked()
                        {
                            state.query.clear();
                            state.kind = None;
                        }
                        empty(ui, p, "No matching files", "Try another name or show all file types.", None, &mut action);
                    } else if selected_folder.is_some() {
                        empty(ui, p, "No supported files here", "PDFs, source code, documents, spreadsheets, presentations and images in this folder will appear here.", Some(("Refresh files", Action::Refresh)), &mut action);
                    } else {
                        welcome_library(ui, p, &mut action);
                    }
                } else {
                    egui::Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0, p.line))
                        .corner_radius(10)
                        .inner_margin(egui::Margin::symmetric(1, 1))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            file_header(ui, p);
                            for path in &visible {
                                if file_row(ui, path, state.reduce_motion, p).clicked() {
                                    action = Some(Action::Open((*path).clone()));
                                }
                            }
                        });
                    ui.add_space(10.0);
                    ui.label(RichText::new(format!("{} {}{}", visible.len(), if visible.len() == 1 {"file"} else {"files"}, if selected_folder.is_some() {" · Newest first · Up to 100 files per folder"} else {" · Recently opened"})).size(11.5).color(p.muted));
                }
            });
        });
    });
    action
}

fn home_hero(ui: &mut egui::Ui, p: Palette, reduce_motion: bool, action: &mut Option<Action>) {
    let width = ui.available_width();
    let compact = width < 560.0;
    let height = if compact { 174.0 } else { 158.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    let base = if p.dark {
        Color32::from_rgb(28, 50, 64)
    } else {
        Color32::from_rgb(34, 64, 80)
    };
    painter.rect_filled(rect, 14, base);
    painter.rect_stroke(
        rect,
        14,
        Stroke::new(1.0, Color32::from_rgb(74, 111, 130)),
        StrokeKind::Inside,
    );
    painter.vline(
        rect.left() + 5.0,
        (rect.top() + 23.0)..=(rect.bottom() - 23.0),
        Stroke::new(3.0, Color32::from_rgb(135, 188, 218)),
    );
    let x = rect.left() + 30.0;
    painter.text(
        egui::pos2(x, rect.top() + 22.0),
        Align2::LEFT_TOP,
        "OPEN YOUR WORK",
        home_fonts::medium(10.5),
        Color32::from_rgb(154, 205, 228),
    );
    painter.text(
        egui::pos2(x, rect.top() + 43.0),
        Align2::LEFT_TOP,
        if compact {
            "Open your work."
        } else {
            "Everything starts with a file."
        },
        home_fonts::heading(if compact { 23.0 } else { 30.0 }),
        Color32::WHITE,
    );
    painter.text(
        egui::pos2(x, rect.top() + if compact { 79.0 } else { 81.0 }),
        Align2::LEFT_TOP,
        if compact {
            "Recent files and tools are below."
        } else {
            "Pick up recent work or choose a tool below."
        },
        FontId::proportional(13.0),
        Color32::from_rgb(206, 223, 231),
    );
    let button = Rect::from_min_size(egui::pos2(x, rect.bottom() - 54.0), vec2(208.0, 42.0));
    let open = open_file_action(ui, button);
    reveal_focus(&open, reduce_motion);
    if open.clicked() {
        *action = Some(Action::OpenDialog);
    }
    if width >= 560.0 {
        painter.text(
            egui::pos2(button.right() + 18.0, button.center().y),
            Align2::LEFT_CENTER,
            "or drop a file here",
            FontId::proportional(11.5),
            Color32::from_rgb(178, 202, 214),
        );
    }
}

fn open_file_action(ui: &mut egui::Ui, rect: Rect) -> egui::Response {
    let shortcut = crate::ui_kit::command_shortcut(ui.ctx(), egui::Key::O);
    let response = ui.interact(rect, ui.id().with("home-open-file"), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Open a file")
    });
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("Choose a local file · {shortcut}"));
    let bg = if response.hovered() {
        Color32::from_rgb(222, 242, 250)
    } else {
        Color32::from_rgb(240, 249, 252)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 10, bg);
    painter.rect_stroke(
        rect,
        10,
        Stroke::new(
            if response.has_focus() { 2.0 } else { 1.0 },
            if response.has_focus() {
                Color32::from_rgb(255, 255, 255)
            } else {
                Color32::from_rgb(208, 235, 245)
            },
        ),
        StrokeKind::Inside,
    );
    let icon = Color32::from_rgb(37, 87, 111);
    let x = rect.left() + 16.0;
    let y = rect.center().y - 9.0;
    let s = Stroke::new(1.8, icon);
    painter.line_segment([egui::pos2(x, y), egui::pos2(x + 10.0, y)], s);
    painter.line_segment([egui::pos2(x + 10.0, y), egui::pos2(x + 15.0, y + 5.0)], s);
    painter.line_segment(
        [
            egui::pos2(x + 15.0, y + 5.0),
            egui::pos2(x + 15.0, y + 18.0),
        ],
        s,
    );
    painter.line_segment([egui::pos2(x + 15.0, y + 18.0), egui::pos2(x, y + 18.0)], s);
    painter.line_segment([egui::pos2(x, y + 18.0), egui::pos2(x, y)], s);
    painter.line_segment(
        [
            egui::pos2(x + 3.0, y + 11.0),
            egui::pos2(x + 12.0, y + 11.0),
        ],
        Stroke::new(1.3, icon),
    );
    painter.text(
        rect.left_center() + vec2(43.0, 0.0),
        Align2::LEFT_CENTER,
        "Open a file",
        home_fonts::medium(13.0),
        Color32::from_rgb(24, 52, 65),
    );
    let divider = rect.right() - 52.0;
    painter.vline(
        divider,
        (rect.top() + 9.0)..=(rect.bottom() - 9.0),
        Stroke::new(1.0, Color32::from_rgb(181, 207, 220)),
    );
    painter.text(
        egui::pos2(rect.right() - 26.0, rect.center().y),
        Align2::CENTER_CENTER,
        shortcut,
        home_fonts::medium(11.0),
        Color32::from_rgb(55, 91, 109),
    );
    response
}

fn library_toolbar(ui: &mut egui::Ui, state: &mut HomeState, p: Palette) {
    let wide = ui.available_width() >= 1060.0;
    let filters = [
        (None, "All files"),
        (Some(Workspace::Reader), "Reader files"),
        (Some(Workspace::Writer), "Documents"),
        (Some(Workspace::Sheets), "Spreadsheets"),
        (Some(Workspace::Slides), "Presentations"),
        (Some(Workspace::Images), "Pictures"),
    ];
    let choices =
        |ui: &mut egui::Ui, state: &mut HomeState, items: &[(Option<Workspace>, &str)]| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for &(kind, label) in items {
                let response = filter_pill(ui, label, state.kind == kind, p);
                reveal_focus(&response, state.reduce_motion);
                if response.clicked() {
                    state.kind = kind;
                }
            }
        };
    if wide {
        ui.horizontal(|ui| {
            choices(ui, state, &filters);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                library_search(ui, &mut state.query, 230.0, p);
            });
        });
    } else {
        for group in filters.chunks(3) {
            ui.horizontal(|ui| choices(ui, state, group));
        }
        ui.add_space(4.0);
        library_search(ui, &mut state.query, ui.available_width(), p);
    }
}

fn filter_pill(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> egui::Response {
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = vec2(14.0, 7.0);
            let visuals = ui.visuals_mut();
            visuals.selection.bg_fill = p.ink;
            visuals.selection.stroke = Stroke::new(1.0, p.ink);
            visuals.widgets.inactive.weak_bg_fill = p.canvas;
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.line);
            visuals.widgets.hovered.weak_bg_fill = p.hover;
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.muted);
            visuals.widgets.active.weak_bg_fill = p.hover.lerp_to_gamma(p.ink, 0.1);
            visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.ink);
            ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .font(home_fonts::medium(12.0))
                        .color(if selected { p.canvas } else { p.ink }),
                )
                .selected(selected)
                .corner_radius(255)
                .min_size(vec2(0.0, 32.0)),
            )
        })
        .inner;
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            255,
            Stroke::new(1.0, p.ink),
            StrokeKind::Outside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn library_search(ui: &mut egui::Ui, query: &mut String, width: f32, p: Palette) {
    let frame = egui::Frame::new()
        .fill(p.canvas)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(9)
        .inner_margin(egui::Margin::symmetric(10, 7));
    let response = frame.show(ui, |ui| {
        ui.set_width((width - 22.0).max(104.0));
        ui.allocate_ui_with_layout(
            vec2((width - 22.0).max(104.0), 18.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(crate::icons::image("search", 16.0, p.muted));
                ui.add(
                    egui::TextEdit::singleline(query)
                        .id_salt("library-search")
                        .hint_text(RichText::new("Search files…").color(p.muted))
                        .font(egui::FontId::proportional(12.0))
                        .frame(egui::Frame::NONE)
                        .desired_width((width - 46.0).max(80.0))
                        .margin(vec2(0.0, 1.0)),
                )
                .on_hover_text("Search files by name")
            },
        )
        .inner
    });
    if response.inner.has_focus() {
        ui.painter().rect_stroke(
            response.response.rect,
            9,
            Stroke::new(1.0, p.ink),
            StrokeKind::Inside,
        );
    }
}

fn reveal_focus(response: &egui::Response, reduce_motion: bool) {
    if response.gained_focus() {
        if reduce_motion {
            response
                .scroll_to_me_animation(Some(Align::Center), egui::style::ScrollAnimation::none());
        } else {
            response.scroll_to_me(Some(Align::Center));
        }
    }
}

fn library_sources(
    ui: &mut egui::Ui,
    state: &mut HomeState,
    folders: &[Folder],
    p: Palette,
    action: &mut Option<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        let recent = state.folder.is_none();
        let recent_button =
            egui::Button::new(RichText::new("Recent files").font(home_fonts::medium(11.5)))
                .corner_radius(18)
                .fill(if recent { p.hover } else { p.surface })
                .stroke(Stroke::new(1.0, if recent { p.accent } else { p.line }));
        let recent_response = ui.add(recent_button);
        if recent_response.clicked() {
            state.folder = None;
        }
        if recent_response.gained_focus() || recent_response.clicked() {
            reveal_source(&recent_response, state.reduce_motion);
        }
        for folder in folders {
            let selected = state.folder.as_ref() == Some(&folder.path);
            let name = basename(&folder.path);
            let button = egui::Button::new(RichText::new(&name).font(home_fonts::medium(11.5)))
                .corner_radius(18)
                .fill(if selected { p.hover } else { p.surface })
                .stroke(Stroke::new(1.0, if selected { p.accent } else { p.line }));
            let width = ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(name.clone(), home_fonts::medium(11.5), p.ink)
                    .size()
                    .x
            }) + 24.0;
            let response = ui
                .add_sized([width.min(240.0), 32.0], button.truncate())
                .on_hover_text(&folder.path);
            if response.clicked() {
                state.folder = Some(folder.path.clone());
            }
            if response.gained_focus() || response.clicked() {
                reveal_source(&response, state.reduce_motion);
            }
            response.context_menu(|ui| {
                if ui
                    .button("Remove from library")
                    .on_hover_text("The files stay where they are.")
                    .clicked()
                {
                    *action = Some(Action::RemoveFolder(folder.path.clone()));
                    ui.close();
                }
            });
        }
        let add = egui::Button::new(RichText::new("+ Add folder").font(home_fonts::medium(11.5)))
            .corner_radius(18)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, p.line));
        let response = ui
            .add(add)
            .on_hover_text("Choose a folder using the system picker");
        reveal_focus(&response, state.reduce_motion);
        if response.clicked() {
            *action = Some(Action::ChooseFolder);
        }
    });
}

fn reveal_source(response: &egui::Response, reduce_motion: bool) {
    if reduce_motion {
        response.scroll_to_me_animation(Some(Align::Min), egui::style::ScrollAnimation::none());
    } else {
        response.scroll_to_me(Some(Align::Min));
    }
}

pub fn filtered<'a>(paths: &'a [String], state: &HomeState) -> Vec<&'a String> {
    let query = state.query.trim().to_lowercase();
    paths
        .iter()
        .filter(|path| {
            state
                .kind
                .is_none_or(|kind| Workspace::for_path(Path::new(path)).ok() == Some(kind))
                && basename(path).to_lowercase().contains(&query)
        })
        .collect()
}
fn basename(path: &str) -> String {
    Path::new(path).file_name().map_or_else(
        || path.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn recent_work(
    ui: &mut egui::Ui,
    recent: &[String],
    reduce_motion: bool,
    p: Palette,
    action: &mut Option<Action>,
) {
    let count = recent.len().min(3);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Continue working").font(home_fonts::heading(19.0)));
        ui.label(
            RichText::new(format!(
                "{} recent {}",
                recent.len(),
                if recent.len() == 1 { "file" } else { "files" }
            ))
            .font(home_fonts::medium(11.5))
            .color(p.muted),
        );
    });
    ui.add_space(10.0);
    let width = ui.available_width();
    let row_height = 59.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, count as f32 * row_height), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 10, p.surface);
    painter.rect_stroke(rect, 10, Stroke::new(1.0, p.line), StrokeKind::Inside);
    for (index, path) in recent.iter().take(count).enumerate() {
        let row = Rect::from_min_size(
            rect.min + vec2(1.0, 1.0 + index as f32 * row_height),
            vec2(rect.width() - 2.0, row_height - 1.0),
        );
        let name = basename(path);
        let response = ui.interact(row, ui.id().with(("home-recent", path)), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("Open {name}"),
            )
        });
        reveal_focus(&response, reduce_motion);
        if response.hovered() {
            painter.rect_filled(row.shrink2(vec2(4.0, 2.0)), 7, p.hover);
        }
        if response.has_focus() {
            painter.rect_stroke(
                row.shrink2(vec2(3.0, 2.0)),
                7,
                Stroke::new(1.5, p.accent),
                StrokeKind::Inside,
            );
        }
        let compact = width < 510.0;
        let icon_x = if compact {
            row.left() + 18.0
        } else {
            row.left() + 53.0
        };
        if !compact {
            painter.text(
                egui::pos2(row.left() + 19.0, row.center().y),
                Align2::LEFT_CENTER,
                format!("{:02}", index + 1),
                home_fonts::medium(10.0),
                p.muted,
            );
        }
        let workspace = Workspace::for_path(Path::new(path)).unwrap_or(Workspace::Reader);
        let accent = workspace.accent(p.dark);
        let icon_back =
            Rect::from_center_size(egui::pos2(icon_x + 15.0, row.center().y), vec2(32.0, 32.0));
        painter.rect_filled(
            icon_back,
            7,
            accent.gamma_multiply(if p.dark { 0.17 } else { 0.11 }),
        );
        egui::Image::new(workspace.icon())
            .tint(accent)
            .paint_at(ui, icon_back.shrink(7.0));
        let text_x = icon_back.right() + 12.0;
        let detail_room = if compact { 44.0 } else { 145.0 };
        let text_width = (row.right() - detail_room - text_x).max(55.0);
        text_clipped(
            ui,
            egui::pos2(text_x, row.top() + 10.0),
            &name,
            13.5,
            p.ink,
            text_width,
        );
        let parent = Path::new(path)
            .parent()
            .map(|folder| basename(&folder.to_string_lossy()))
            .unwrap_or_default();
        text_clipped(
            ui,
            egui::pos2(text_x, row.top() + 32.0),
            &parent,
            11.0,
            p.muted,
            text_width,
        );
        if !compact {
            let kind = Path::new(path)
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or("file")
                .to_ascii_uppercase();
            paint_format_badge(
                &painter,
                egui::pos2(row.right() - 102.0, row.center().y),
                &kind,
                accent,
                p,
            );
        }
        painter.text(
            egui::pos2(row.right() - 21.0, row.center().y),
            Align2::CENTER_CENTER,
            "↗",
            home_fonts::heading(16.0),
            p.muted,
        );
        if index + 1 < count {
            painter.hline(
                (row.left() + if compact { 59.0 } else { 94.0 })..=(row.right() - 13.0),
                row.bottom(),
                Stroke::new(1.0, p.line),
            );
        }
        if response
            .on_hover_text(path)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            *action = Some(Action::Open(path.clone()));
        }
    }
}

fn launchpad(ui: &mut egui::Ui, p: Palette, reduce_motion: bool, action: &mut Option<Action>) {
    let choices = [
        (
            HomeDestination::Workspace(Workspace::Utilities),
            "Utilities",
            "Text, data & calculations",
        ),
        (
            HomeDestination::Workspace(Workspace::Reader),
            "Reader",
            "Preview any file",
        ),
        (
            HomeDestination::Workspace(Workspace::Writer),
            "Writer",
            "Documents & notes",
        ),
        (
            HomeDestination::Workspace(Workspace::Sheets),
            "Sheets",
            "Tables & data",
        ),
        (
            HomeDestination::Workspace(Workspace::Slides),
            "Slides",
            "Presentations",
        ),
        (
            HomeDestination::Workspace(Workspace::Tools),
            "PDF Tools",
            "Edit, sign & convert",
        ),
        (
            HomeDestination::Workspace(Workspace::Images),
            "Images",
            "Photos & graphics",
        ),
        (
            HomeDestination::Workspace(Workspace::Video),
            "Video",
            "Trim & assemble",
        ),
        (
            HomeDestination::Workspace(Workspace::Compress),
            "Compress",
            "Make files smaller",
        ),
        (
            HomeDestination::Workspace(Workspace::Whiteboard),
            "Whiteboard",
            "Draw, arrange & write",
        ),
        #[cfg(target_os = "macos")]
        (
            HomeDestination::Workspace(Workspace::Android),
            "Android files",
            "Browse & copy over USB",
        ),
        (HomeDestination::Music, "Music", "Listen to local audio"),
        (HomeDestination::Archives, "Archives", "Browse & extract"),
    ];
    let width = ui.available_width();
    let columns = if width >= 980.0 {
        4
    } else if width >= 710.0 {
        3
    } else if width >= 430.0 {
        2
    } else {
        1
    };
    let gap = 10.0;
    ui.spacing_mut().item_spacing.x = gap;
    for row in choices.chunks(columns) {
        let tile_width = (width - gap * (columns - 1) as f32) / columns as f32;
        ui.horizontal(|ui| {
            for &(destination, label, detail) in row {
                workspace_tile(
                    ui,
                    p,
                    reduce_motion,
                    destination,
                    label,
                    detail,
                    tile_width,
                    action,
                );
            }
        });
        if row.len() == columns {
            ui.add_space(2.0);
        }
    }
    ui.spacing_mut().item_spacing.x = 8.0;
}

fn workspace_tile(
    ui: &mut egui::Ui,
    p: Palette,
    reduce_motion: bool,
    destination: HomeDestination,
    label: &str,
    detail: &str,
    width: f32,
    action: &mut Option<Action>,
) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 78.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            format!("Open {label}"),
        )
    });
    reveal_focus(&response, reduce_motion);
    let hover = card_hover(ui, &response, reduce_motion);
    let tone = match destination {
        HomeDestination::Workspace(workspace) => workspace.accent(p.dark),
        HomeDestination::Music => {
            if p.dark {
                Color32::from_rgb(145, 211, 180)
            } else {
                Color32::from_rgb(45, 111, 80)
            }
        }
        HomeDestination::Archives => {
            if p.dark {
                Color32::from_rgb(223, 188, 132)
            } else {
                Color32::from_rgb(127, 88, 43)
            }
        }
    };
    let fill = if response.hovered() {
        p.hover
    } else {
        p.surface
    };
    ui.painter().rect_filled(rect, 9, fill);
    ui.painter().rect_stroke(
        rect,
        9,
        Stroke::new(1.0, if response.has_focus() { tone } else { p.line }),
        StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min + vec2(0.0, 15.0), vec2(2.0, 48.0)),
        1,
        tone.gamma_multiply(0.75 + 0.25 * hover),
    );
    let icon_back = Rect::from_min_size(rect.min + vec2(15.0, 18.0), vec2(42.0, 42.0));
    ui.painter().rect_filled(
        icon_back,
        8,
        tone.gamma_multiply(if p.dark { 0.17 } else { 0.11 }),
    );
    let icon_rect = Rect::from_center_size(icon_back.center(), vec2(22.0, 22.0));
    match destination {
        HomeDestination::Workspace(workspace) => egui::Image::new(workspace.icon())
            .tint(tone)
            .paint_at(ui, icon_rect),
        HomeDestination::Music => {
            egui::Image::new(egui::include_image!("../assets/icons/music.svg"))
                .tint(tone)
                .paint_at(ui, icon_rect)
        }
        HomeDestination::Archives => crate::archive_view::icon(22.0, tone).paint_at(ui, icon_rect),
    }
    let text_width = (width - 105.0).max(40.0);
    text_clipped(
        ui,
        rect.min + vec2(69.0, 17.0),
        label,
        15.0,
        p.ink,
        text_width,
    );
    text_clipped(
        ui,
        rect.min + vec2(69.0, 44.0),
        detail,
        11.5,
        p.muted,
        text_width,
    );
    ui.painter().text(
        rect.right_center() - vec2(17.0, 0.0),
        Align2::CENTER_CENTER,
        "›",
        home_fonts::heading(20.0),
        p.muted,
    );
    card_focus(ui, &response, p);
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        *action = Some(match destination {
            HomeDestination::Workspace(workspace) => Action::Enter(workspace),
            HomeDestination::Music => Action::OpenMusicDialog,
            HomeDestination::Archives => Action::OpenArchiveDialog,
        });
    }
}

fn card_hover(ui: &egui::Ui, response: &egui::Response, reduce_motion: bool) -> f32 {
    let active = response.hovered() || response.has_focus();
    if reduce_motion {
        if active { 1.0 } else { 0.0 }
    } else {
        ui.ctx().animate_bool_with_time_and_easing(
            response.id.with("lift"),
            active,
            0.18,
            egui::emath::easing::cubic_out,
        )
    }
}

fn card_focus(ui: &egui::Ui, response: &egui::Response, p: Palette) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(3.0),
            14,
            Stroke::new(1.5, p.accent),
            StrokeKind::Inside,
        );
    }
}

fn welcome_library(ui: &mut egui::Ui, p: Palette, action: &mut Option<Action>) {
    let wide = ui.available_width() > 680.0;
    let ink = p.ink;
    let muted = p.muted;
    let surface = if p.dark {
        Color32::from_rgb(32, 43, 49)
    } else {
        Color32::from_rgb(235, 245, 249)
    };
    let border = if p.dark {
        p.line
    } else {
        Color32::from_rgb(180, 207, 219)
    };
    egui::Frame::new().fill(surface).stroke(Stroke::new(1.0, border)).corner_radius(14).inner_margin(22).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let width = if wide { ui.available_width() * 0.64 } else { ui.available_width() };
            ui.allocate_ui_with_layout(vec2(width, 130.0), Layout::top_down(Align::LEFT), |ui| {
                ui.label(RichText::new("Keep your work within reach.").font(home_fonts::heading(20.0)).color(ink));
                ui.add_space(6.0);
                ui.label(RichText::new("Choose a folder to browse your files here.\nEverything stays on your Mac.").size(13.0).color(muted));
                ui.add_space(14.0);
                let mut theme = crate::ui_kit::theme(p.dark, Workspace::Home);
                theme.palette.primary = p.accent;
                theme.palette.primary_foreground = Color32::WHITE;
                if egui_shadcn::Button::new("Choose folder…")
                    .variant(egui_shadcn::ButtonVariant::Solid)
                    .size(egui_shadcn::ButtonSize::Default)
                    .min_width(143.0)
                    .show(ui, &theme)
                    .clicked()
                {
                    *action = Some(Action::ChooseFolder);
                }
            });
            if wide {
                ui.separator();
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.add_space(5.0);
                    ui.label(RichText::new("Already have a file?").font(home_fonts::medium(14.0)).color(ink));
                    ui.label(RichText::new("Drop it anywhere in Polymath.").size(12.0).color(muted));
                    ui.add_space(24.0);
                    ui.label(RichText::new("PDF   DOCX   XLSX   PPTX\nMD   CSV").size(11.0).color(muted));
                });
            }
        });
    });
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Or drag a file into this window")
                .size(12.0)
                .color(p.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let shortcut = crate::ui_kit::command_shortcut(ui.ctx(), egui::Key::O);
            ui.label(
                RichText::new(format!("{shortcut}  Open file"))
                    .size(12.0)
                    .color(p.muted),
            );
        });
    });
}

fn empty(
    ui: &mut egui::Ui,
    p: Palette,
    title: &str,
    detail: &str,
    button: Option<(&str, Action)>,
    action: &mut Option<Action>,
) {
    egui::Frame::new()
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(14)
        .inner_margin(24)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(148.0);
            ui.vertical_centered(|ui| {
                ui.add_space(9.0);
                let (rect, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                ui.painter().rect_filled(rect, 10, p.surface);
                egui::Image::new(Workspace::Reader.icon())
                    .tint(p.muted)
                    .paint_at(ui, rect.shrink(8.0));
                ui.add_space(6.0);
                ui.label(RichText::new(title).size(17.0).strong());
                ui.add(egui::Label::new(RichText::new(detail).size(13.0).color(p.muted)).wrap());
                if let Some((label, value)) = button {
                    ui.add_space(5.0);
                    if egui_shadcn::Button::new(label)
                        .variant(egui_shadcn::ButtonVariant::Outline)
                        .size(egui_shadcn::ButtonSize::Sm)
                        .show(ui, &crate::ui_kit::theme(p.dark, Workspace::Home))
                        .clicked()
                    {
                        *action = Some(value);
                    }
                }
            });
        });
}
fn file_header(ui: &mut egui::Ui, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ui.painter().text(
        rect.left_center() + vec2(51.0, 0.0),
        Align2::LEFT_CENTER,
        "FILE",
        FontId::proportional(11.5),
        p.muted,
    );
    ui.painter().text(
        rect.right_center() - vec2(52.0, 0.0),
        Align2::CENTER_CENTER,
        "TYPE",
        FontId::proportional(11.5),
        p.muted,
    );
    ui.painter()
        .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, p.line));
}
fn file_row(ui: &mut egui::Ui, path: &str, reduce_motion: bool, p: Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 57.0), Sense::click());
    let name = basename(path);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &name)
    });
    reveal_focus(&response, reduce_motion);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect.shrink2(vec2(4.0, 2.0)), 7, p.hover);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink2(vec2(3.0, 2.0)),
            7,
            Stroke::new(1.5, p.accent),
            StrokeKind::Inside,
        );
    }
    let workspace = Workspace::for_path(Path::new(path)).unwrap_or(Workspace::Reader);
    let accent = workspace.accent(p.dark);
    let icon_back = Rect::from_center_size(rect.left_center() + vec2(24.0, 0.0), vec2(32.0, 32.0));
    ui.painter().rect_filled(
        icon_back,
        7,
        accent.gamma_multiply(if p.dark { 0.17 } else { 0.11 }),
    );
    egui::Image::new(workspace.icon())
        .tint(accent)
        .paint_at(ui, icon_back.shrink(7.0));
    let parent = Path::new(path)
        .parent()
        .map(|folder| basename(&folder.to_string_lossy()))
        .unwrap_or_default();
    let width = (rect.width() - 112.0).max(50.0);
    text_clipped(ui, rect.min + vec2(51.0, 9.0), &name, 13.5, p.ink, width);
    text_clipped(
        ui,
        rect.min + vec2(51.0, 31.0),
        &parent,
        11.5,
        p.muted,
        width,
    );
    let kind = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    let badge_width = (kind.chars().count() as f32 * 7.0 + 18.0).clamp(38.0, 72.0);
    paint_format_badge(
        ui.painter(),
        egui::pos2(rect.right() - 17.0 - badge_width / 2.0, rect.center().y),
        &kind,
        accent,
        p,
    );
    ui.painter().hline(
        (rect.left() + 51.0)..=(rect.right() - 10.0),
        rect.bottom(),
        Stroke::new(0.5, p.line),
    );
    response
        .on_hover_text(path)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn paint_format_badge(
    painter: &egui::Painter,
    center: egui::Pos2,
    kind: &str,
    accent: Color32,
    p: Palette,
) {
    let width = (kind.chars().count() as f32 * 7.0 + 18.0).clamp(38.0, 72.0);
    let badge = Rect::from_center_size(center, vec2(width, 20.0));
    painter.rect_filled(
        badge,
        6,
        p.canvas
            .lerp_to_gamma(accent, if p.dark { 0.18 } else { 0.09 }),
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        kind,
        home_fonts::medium(10.0),
        accent,
    );
}
fn text_clipped(ui: &egui::Ui, pos: egui::Pos2, text: &str, size: f32, color: Color32, width: f32) {
    let mut job =
        egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), color);
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    ui.painter().galley(pos, galley, color);
}
