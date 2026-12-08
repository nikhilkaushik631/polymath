//! Touch shell shared by Android and the explicit desktop mobile preview.
//! Sessions stay in `Polymath`; navigation never replaces an editor or its undo history.
use crate::{Polymath, Workspace, ui_kit};
use egui::{Button, Frame, Margin, RichText, ScrollArea, Vec2};
use std::path::Path;

const MOBILE_KEY: &str = "polymath.mobile";

fn ensure_phone_font(ctx: &egui::Context) {
    let family = egui::FontFamily::Name("polymath-phone".into());
    if !ctx.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        let generation = ctx.cumulative_pass_nr();
        let fallbacks = ctx.fonts(|fonts| {
            let definitions = fonts.definitions();
            definitions
                .families
                .get(&egui::FontFamily::Proportional)
                .into_iter()
                .flatten()
                .filter_map(|name| {
                    definitions
                        .font_data
                        .get(name)
                        .map(|data| (name.clone(), data.clone()))
                })
                .collect::<Vec<_>>()
        });
        ctx.add_font(egui::epaint::text::FontInsert::new(
            &format!("polymath-phone-inter-{generation}"),
            egui::FontData::from_static(include_bytes!(
                "../../reader/assets/fonts/Inter-Regular.ttf"
            )),
            vec![egui::epaint::text::InsertFontFamily {
                family: family.clone(),
                priority: egui::epaint::text::FontPriority::Highest,
            }],
        ));
        // Keep the active engine's installed script fallbacks for real filenames.
        for (name, data) in fallbacks {
            ctx.add_font(egui::epaint::text::FontInsert::new(
                &format!("polymath-phone-fallback-{generation}-{name}"),
                (*data).clone(),
                vec![egui::epaint::text::InsertFontFamily {
                    family: family.clone(),
                    priority: egui::epaint::text::FontPriority::Lowest,
                }],
            ));
        }
    }
}

fn phone_font(ui: &egui::Ui, size: f32) -> egui::FontId {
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

fn phone_typography(ui: &mut egui::Ui) {
    let family = phone_font(ui, 14.0).family;
    for font in ui.style_mut().text_styles.values_mut() {
        font.family = family.clone();
    }
}

fn phone_focus(ui: &egui::Ui, response: &egui::Response, dark_surface: bool) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(3.0),
            10,
            egui::Stroke::new(2.0, Workspace::Home.accent(dark_surface)),
            egui::StrokeKind::Inside,
        );
    }
}

// Phone chrome uses real egui buttons for keyboard and accessibility semantics;
// the vector artwork is decoration inside those fixed hit targets.
fn navigation_button(
    ui: &mut egui::Ui,
    label: &str,
    icon: &str,
    width: f32,
    selected: bool,
    dark: bool,
    compact: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Home.accent(dark);
    let response = ui.add_sized(
        [width, if compact { 48.0 } else { 56.0 }],
        Button::new(
            RichText::new(label)
                .size(1.0)
                .color(egui::Color32::TRANSPARENT),
        )
        .selected(selected)
        .frame(false),
    );
    let rect = response.rect;
    let indicator = egui::Rect::from_center_size(
        egui::pos2(
            rect.center().x,
            rect.top() + if compact { 15.0 } else { 19.0 },
        ),
        Vec2::new(48.0, 30.0),
    );
    if selected || response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(
            indicator,
            15,
            if selected {
                accent.gamma_multiply(0.14)
            } else {
                colors.hover
            },
        );
    }
    let ink = if selected { accent } else { colors.muted };
    crate::icons::paint(ui, indicator, icon, 21.0, ink);
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 9.0),
        egui::Align2::CENTER_CENTER,
        label,
        phone_font(ui, 12.0),
        if selected { colors.ink } else { colors.muted },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(2.0),
            10,
            egui::Stroke::new(2.0, accent),
            egui::StrokeKind::Inside,
        );
    }
    response
}

fn section_heading(ui: &mut egui::Ui, title: &str, detail: &str, dark: bool) {
    let colors = ui_kit::chrome(dark);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(17.0).strong().color(colors.ink));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(detail).size(12.0).color(colors.muted));
        });
    });
    ui.add_space(6.0);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PhoneFileAction {
    Open,
    Export,
}

fn phone_file_detail(path: &Path, directory: bool, bytes: Option<u64>) -> String {
    if directory {
        return "Folder".to_owned();
    }
    let format = path
        .extension()
        .map(|s| s.to_string_lossy().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "File".to_owned());
    match bytes {
        Some(bytes) if bytes >= 1024 * 1024 * 1024 => format!(
            "{format} · {:.1} GB",
            bytes as f64 / (1024.0 * 1024.0 * 1024.0)
        ),
        Some(bytes) if bytes >= 1024 * 1024 => {
            format!("{format} · {:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        }
        Some(bytes) if bytes >= 1024 => format!("{format} · {:.0} KB", bytes as f64 / 1024.0),
        Some(bytes) => format!("{format} · {bytes} bytes"),
        None => format,
    }
}

/// A whole-row open target and a separate, named export target. Decorative
/// text never captures a drag, so the surrounding list owns finger scrolling.
fn phone_file_row(
    ui: &mut egui::Ui,
    path: &Path,
    directory: bool,
    detail: &str,
    export_enabled: Option<bool>,
    dark: bool,
) -> Option<PhoneFileAction> {
    let colors = ui_kit::chrome(dark);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let workspace = Workspace::for_path(path).unwrap_or(Workspace::Reader);
    let mut action = None;
    ui.push_id(path, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let width = (ui.available_width() - if export_enabled.is_some() { 56.0 } else { 0.0 })
                .max(48.0);
            let response = ui.add_sized(
                [width, 64.0],
                Button::new(
                    RichText::new(name.as_ref())
                        .size(1.0)
                        .color(egui::Color32::TRANSPARENT),
                )
                .fill(colors.surface)
                .stroke(egui::Stroke::NONE)
                .corner_radius(8)
                .truncate(),
            );
            let r = response.rect;
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(r.left() + 24.0, r.center().y),
                Vec2::splat(22.0),
            );
            if directory {
                crate::icons::paint(ui, icon_rect, "folder", 22.0, colors.muted);
                crate::icons::paint(
                    ui,
                    egui::Rect::from_center_size(
                        egui::pos2(r.right() - 16.0, r.center().y),
                        Vec2::splat(16.0),
                    ),
                    "chevron-right",
                    16.0,
                    colors.muted,
                );
            } else {
                egui::Image::new(workspace.icon())
                    .tint(workspace.accent(dark))
                    .paint_at(ui, icon_rect);
            }
            let text_rect = egui::Rect::from_min_max(
                r.min + Vec2::new(46.0, 10.0),
                r.max - Vec2::new(if directory { 28.0 } else { 10.0 }, 8.0),
            );
            let mut text = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(text_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            text.shrink_clip_rect(text_rect);
            text.add(
                egui::Label::new(RichText::new(name.as_ref()).size(14.0).color(colors.ink))
                    .truncate()
                    .selectable(false),
            );
            text.add(
                egui::Label::new(RichText::new(detail).size(12.0).color(colors.muted))
                    .truncate()
                    .selectable(false),
            );
            phone_focus(ui, &response, dark);
            if response.clicked() {
                action = Some(PhoneFileAction::Open);
            }
            if let Some(enabled) = export_enabled {
                let response = ui
                    .add_enabled_ui(enabled, |ui| {
                        ui.add_sized(
                            [48.0, 64.0],
                            Button::new(
                                RichText::new(format!("Export a copy of {name}"))
                                    .size(1.0)
                                    .color(egui::Color32::TRANSPARENT),
                            )
                            .fill(colors.surface)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(8)
                            .truncate(),
                        )
                    })
                    .inner;
                let ink = if enabled {
                    workspace.accent(dark)
                } else {
                    colors.muted
                };
                crate::icons::paint(
                    ui,
                    egui::Rect::from_center_size(
                        response.rect.center() - Vec2::new(0.0, 9.0),
                        Vec2::splat(20.0),
                    ),
                    "share-2",
                    20.0,
                    ink,
                );
                ui.painter().text(
                    response.rect.center() + Vec2::new(0.0, 14.0),
                    egui::Align2::CENTER_CENTER,
                    "Export",
                    phone_font(ui, 12.0),
                    if enabled { colors.ink } else { colors.muted },
                );
                phone_focus(ui, &response, dark);
                if response.clicked() {
                    action = Some(PhoneFileAction::Export);
                }
            }
        });
    });
    action
}

fn phone_files_compact(ui: &egui::Ui) -> bool {
    ui.available_width() >= 480.0 && ui.ctx().content_rect().height() <= 440.0
}

fn phone_file_search(ui: &mut egui::Ui, query: &mut String, dark: bool) {
    phone_file_search_field(ui, query, dark, false);
    ui.add_space(8.0);
}

fn phone_file_search_field(ui: &mut egui::Ui, query: &mut String, dark: bool, compact: bool) {
    let colors = ui_kit::chrome(dark);
    let label =
        (!compact).then(|| ui.label(RichText::new("Search files").size(12.0).color(colors.muted)));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let can_clear = !query.is_empty();
        let width = (ui.available_width() - if can_clear { 56.0 } else { 0.0 }).max(48.0);
        let response = ui.add_sized(
            [width, 48.0],
            egui::TextEdit::singleline(query)
                .hint_text(RichText::new("Search by name").color(colors.muted))
                .background_color(colors.surface)
                .margin(egui::Margin::symmetric(12, 12))
                .font(phone_font(ui, 14.0)),
        );
        if let Some(label) = label {
            response.labelled_by(label.id);
        } else {
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Search files")
            });
        }
        if can_clear
            && ui
                .add_sized([48.0, 48.0], Button::new("Clear").frame(false))
                .clicked()
        {
            query.clear();
        }
    });
}

fn phone_files_controls(
    ui: &mut egui::Ui,
    query: &mut String,
    dark: bool,
    enabled: bool,
    show_search: bool,
) -> bool {
    let compact = phone_files_compact(ui);
    let colors = ui_kit::chrome(dark);
    let button = Button::image_and_text(
        crate::icons::image("folder-open", 19.0, colors.surface),
        RichText::new(if cfg!(target_os = "android") {
            "Import a file"
        } else {
            "Open a file"
        })
        .size(14.0)
        .color(colors.surface),
    )
    .fill(Workspace::Reader.accent(dark))
    .stroke(egui::Stroke::NONE)
    .corner_radius(8);
    let clicked = if compact && show_search {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let clicked = ui
                .add_enabled_ui(enabled, |ui| ui.add_sized([156.0, 48.0], button))
                .inner
                .clicked();
            let remaining = ui.available_size();
            ui.allocate_ui_with_layout(
                egui::vec2(remaining.x, 48.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    phone_file_search_field(ui, query, dark, true);
                },
            );
            clicked
        })
        .inner
    } else {
        ui.add_enabled_ui(enabled, |ui| {
            ui.add_sized([ui.available_width(), 48.0], button)
        })
        .inner
        .clicked()
    };
    ui.add_space(if compact { 6.0 } else { 10.0 });
    clicked
}

fn phone_files_scroll(id: impl egui::AsIdSalt) -> ScrollArea {
    ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
}

fn phone_files_empty(ui: &mut egui::Ui, title: &str, detail: &str, dark: bool) {
    let colors = ui_kit::chrome(dark);
    ui.add_space(20.0);
    ui.label(RichText::new(title).size(17.0).strong().color(colors.ink));
    ui.add(egui::Label::new(RichText::new(detail).size(13.0).color(colors.muted)).wrap());
}

// Read settled label selection after every egui plugin has produced its output.
// Only document-content gestures are accepted, never text in a search/settings field.
#[derive(Default)]
struct DocumentSelection {
    // A label double-tap can settle on the pass after Android removes hover.
    release: Option<(String, egui::Pos2, u64)>,
}
impl egui::Plugin for DocumentSelection {
    fn debug_name(&self) -> &'static str {
        "Polymath document selection"
    }
    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if egui::Popup::is_any_open(ctx) || ctx.memory(|memory| memory.top_modal_layer().is_some())
        {
            self.release = None;
            return;
        }
        let target = ctx.data(|data| {
            data.get_temp::<(String, egui::Rect)>(egui::Id::new("phone-selection-target"))
        });
        let Some((path, rect)) = target else {
            self.release = None;
            return;
        };
        let frame = ctx.cumulative_frame_nr();
        let (press, release, cancel) = ctx.input(|input| {
            let press = input.events.iter().find_map(|event| match event {
                egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    pos,
                    ..
                } => Some(*pos),
                _ => None,
            });
            let release = input.events.iter().rev().find_map(|event| match event {
                egui::Event::Touch {
                    phase: egui::TouchPhase::End,
                    pos,
                    ..
                }
                | egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    pos,
                    ..
                } => Some(*pos),
                _ => None,
            });
            let cancel = input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Touch {
                        phase: egui::TouchPhase::Cancel,
                        ..
                    }
                )
            });
            (press, release, cancel)
        });
        if press.is_some() || cancel {
            self.release = None;
        }
        if press.is_some_and(|pos| rect.contains(pos)) {
            ctx.data_mut(|data| {
                data.remove::<(String, String)>(egui::Id::new("phone-document-selection"));
            });
        }
        if let Some(pos) = release {
            self.release = (!cancel && rect.contains(pos)).then(|| (path.clone(), pos, frame));
        }
        if !self.release.as_ref().is_some_and(|(owner, pos, ended)| {
            owner == &path && rect.contains(*pos) && frame.saturating_sub(*ended) <= 1
        }) {
            return;
        }
        if let Some(text) = output
            .platform_output
            .commands
            .iter()
            .rev()
            .find_map(|command| {
                if let egui::OutputCommand::TextSelectionSettled(text) = command {
                    Some(text.clone())
                } else {
                    None
                }
            })
        {
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::new("phone-document-selection"), (path, text))
            });
            ctx.request_repaint();
        }
    }
}

#[derive(Default)]
pub(crate) struct MobileState {
    pub enabled: bool,
    sheet: Option<Sheet>,
    search: String,
    back_to_editor: bool,
    minimum_size_set: bool,
    more_open: bool,
    #[cfg(target_os = "android")]
    last_save: Option<std::time::Instant>,
    #[cfg(target_os = "android")]
    folder: Option<std::path::PathBuf>,
    #[cfg(target_os = "android")]
    export_job: Option<std::sync::mpsc::Receiver<Result<serde_json::Value, String>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    Workspaces,
    Files,
    Settings,
}

pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new(MOBILE_KEY))
            .unwrap_or(false)
    })
}

impl Polymath {
    fn mobile_tools_is_topmost(&self, ctx: &egui::Context) -> bool {
        let name = match self.active {
            Workspace::Writer => "writer",
            Workspace::Sheets => "sheets",
            Workspace::Slides => "slides",
            Workspace::Images => "images",
            _ => return false,
        };
        let layer = egui::Id::new(("mobile-tools", name)).with("drawer");
        ctx.memory(|memory| memory.top_modal_layer().is_some_and(|top| top.id == layer))
    }

    fn mobile_editor_overlay_open(&self, ctx: &egui::Context) -> bool {
        self.notice.is_some()
            || self.external_link.is_some()
            || self.pending_editor_close.is_some()
            || self.quit_requested
            || egui::Popup::is_any_open(ctx)
            || ctx.text_edit_focused()
            || ctx.memory(|memory| memory.top_modal_layer().is_some())
            || match self.active {
                Workspace::Writer => {
                    !self.writer.dialog_host.is_empty() || self.writer.ui.backstage
                }
                Workspace::Sheets => {
                    self.sheets.dialog.is_some()
                        || !self.sheets.framework_dialogs.is_empty()
                        || self.sheets.backstage.is_some()
                }
                Workspace::Slides => {
                    self.slides.dialog.is_some()
                        || !self.slides.framework_dialogs.is_empty()
                        || self.slides.backstage.is_some()
                }
                Workspace::Reader | Workspace::Tools => {
                    !self.reader.dialogs.is_empty()
                        || self.reader.password_prompt.is_some()
                        || self.reader.unlock_prompt.is_some()
                }
                Workspace::Images => self.images.ui.dialog.is_some(),
                _ => false,
            }
    }

    fn mobile_reader_fullscreen(&self) -> bool {
        self.active == Workspace::Reader
            && (self.reader.full_screen()
                || self.epub_preview.as_ref().is_some_and(|v| v.fullscreen)
                || self.image_preview.as_ref().is_some_and(|v| v.fullscreen)
                || self.media.as_ref().is_some_and(|v| v.fullscreen))
    }
    pub(crate) fn enable_mobile(&mut self, ctx: &egui::Context) {
        if !self.mobile.enabled {
            ctx.add_plugin(DocumentSelection::default());
        }
        self.mobile.enabled = true;
        ctx.data_mut(|data| data.insert_temp(egui::Id::new(MOBILE_KEY), true));
        ctx.set_zoom_factor(1.0);
        self.sheets.ui.interface_scale = 100;
        self.slides.ui.ui_scale = 1.0;
        if self.active == Workspace::Android {
            self.activate(self.active, ctx);
        }
        let _ = self.writer.run("view.webLayout", serde_json::json!({}));
    }

    pub(crate) fn mobile_chrome(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) -> bool {
        let ctx = ui.ctx().clone();
        ensure_phone_font(&ctx);
        ctx.set_zoom_factor(1.0);
        if !self.mobile.minimum_size_set && (ctx.zoom_factor() - 1.0).abs() < f32::EPSILON {
            // The native window is created before the phone's 100% scale takes
            // effect. Reapply its minimum after that change, otherwise desktop
            // 125% scaling clamps a 320-point-wide phone to 400 points.
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(Vec2::new(320.0, 280.0)));
            self.mobile.minimum_size_set = true;
        }
        ui.spacing_mut().interact_size = Vec2::new(48.0, 48.0);
        ui.spacing_mut().button_padding = Vec2::new(12.0, 10.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        let colors = ui_kit::chrome(self.dark);
        // Editors install their own context style. Keep the host's phone controls
        // legible against the selected shell theme when switching workspaces.
        *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
        let accent = self.active.accent(self.dark);
        let back_to_editor = std::mem::take(&mut self.mobile.back_to_editor);
        let tools_open = ctx
            .data(|d| d.get_temp::<bool>(egui::Id::new("mobile-tools-open")))
            .unwrap_or(false);
        let tools_modal = self.mobile_tools_is_topmost(&ctx);
        let owner = egui::Id::new("polymath-mobile-escape");
        let escape = craft::keymap::Chord::plain(craft::keymap::Key::Escape);
        let shell_owns_escape = !back_to_editor
            && !self.voice.panel_open
            && self.notice.is_none()
            && self.external_link.is_none()
            && self.pending_editor_close.is_none()
            && !self.quit_requested
            && !egui::Popup::is_any_open(&ctx)
            && (tools_modal || !ctx.memory(|memory| memory.top_modal_layer().is_some()))
            && (self.mobile.sheet.is_some()
                || tools_modal
                || !self.mobile_editor_overlay_open(&ctx)
                    && (tools_open
                        || self.active != Workspace::Home
                            && !self.mobile_reader_fullscreen()
                            && !(self.active == Workspace::Slides && self.slides.show.is_some())));
        if shell_owns_escape {
            // The craft input router removes Escape from egui events. Capture it
            // for the visible phone layer so a hidden editor cannot consume it.
            craft::ui::runtime::keys::capture(&ctx, owner, escape);
        }
        let claimed_escape = craft::ui::runtime::keys::take_claimed(&ctx, owner, escape);
        if !back_to_editor
            && (claimed_escape || ctx.input(|input| input.key_pressed(egui::Key::Escape)))
        {
            if self.mobile.sheet.take().is_some() {
                ctx.input_mut(|input| {
                    input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
                });
            } else if tools_modal {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-close-tools"), true));
                ctx.input_mut(|input| {
                    input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
                });
            } else if self.mobile_editor_overlay_open(&ctx) {
                // The editor owns cancellation, including reverting its live dialog preview.
            } else if tools_open {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-close-tools"), true));
                ctx.input_mut(|input| {
                    input.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
                });
            } else if self.active == Workspace::Slides && self.slides.show.is_some() {
                // Slides handles Escape and restores the presentation's previous view.
            } else if self.active == Workspace::Utilities && self.utilities.back() {
                // Return from a tool to the utility catalogue.
            } else if self.active != Workspace::Home && !self.mobile_reader_fullscreen() {
                self.next = Some(Workspace::Home);
            }
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-tools-open"), false));
        // The filename row already identifies an open Reader document. Keep the
        // workspace header for empty states and navigation sheets only.
        let reading_document = self.active == Workspace::Reader
            && self.mobile.sheet.is_none()
            && !self.reader_tabs().is_empty();
        if !reading_document {
            egui::Panel::top("mobile_header")
                .frame(
                    Frame::NONE
                        .fill(colors.surface)
                        .inner_margin(Margin::symmetric(16, 2)),
                )
                .show(ui, |ui| {
                    phone_typography(ui);
                    ui.horizontal(|ui| {
                        ui.set_min_height(48.0);
                        if let Some(sheet) = self.mobile.sheet {
                            ui.label(
                                RichText::new(match sheet {
                                    Sheet::Workspaces => "Your workspaces",
                                    Sheet::Files => "Your files",
                                    Sheet::Settings => "Settings",
                                })
                                .size(20.0)
                                .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add_sized([64.0, 48.0], Button::new("Done").frame(false))
                                        .clicked()
                                    {
                                        self.mobile.sheet = None;
                                    }
                                },
                            );
                        } else {
                            if self.active == Workspace::Home {
                                ui.add(
                                    egui::Image::new(egui::include_image!(
                                        "../assets/icons/polymath.svg"
                                    ))
                                    .fit_to_exact_size(Vec2::splat(24.0)),
                                );
                                ui.label(RichText::new("Polymath").size(19.0).strong());
                            } else {
                                ui.add(
                                    egui::Image::new(self.active.icon())
                                        .fit_to_exact_size(Vec2::splat(22.0))
                                        .tint(accent),
                                );
                                ui.label(RichText::new(self.active.label()).size(19.0).strong());
                                if self.dirty(self.active) {
                                    ui.label(RichText::new("•").color(accent));
                                }
                            }
                            // Reader owns a single file-actions menu beside its filename.
                            // Home navigation already lives in the persistent bottom bar.
                            if self.active != Workspace::Reader {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let actions = ui.add_sized(
                                            [48.0, 48.0],
                                            Button::image(crate::icons::image(
                                                "ellipsis", 22.0, colors.ink,
                                            ))
                                            .frame(false),
                                        );
                                        actions.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::Button,
                                                true,
                                                "Workspace actions",
                                            )
                                        });
                                        if actions.clicked() {
                                            self.mobile.more_open = true;
                                        }
                                    },
                                );
                            }
                        }
                    });
                });
        }
        egui::Panel::bottom("mobile_navigation")
            .frame(
                Frame::NONE
                    .fill(colors.surface)
                    .inner_margin(Margin::symmetric(8, if reading_document { 2 } else { 4 })),
            )
            .show(ui, |ui| {
                phone_typography(ui);
                ui.spacing_mut().item_spacing.x = 0.0;
                let width = (ui.available_width() / 4.0).max(48.0);
                ui.horizontal(|ui| {
                    for (label, icon, sheet) in [
                        ("Home", "house", None),
                        ("Files", "folder", Some(Sheet::Files)),
                        ("Workspaces", "layout-grid", Some(Sheet::Workspaces)),
                        ("Settings", "settings", Some(Sheet::Settings)),
                    ] {
                        let selected = self.mobile.sheet == sheet
                            && (sheet.is_some() || self.active == Workspace::Home);
                        if navigation_button(
                            ui,
                            label,
                            icon,
                            width,
                            selected,
                            self.dark,
                            reading_document,
                        )
                        .clicked()
                        {
                            self.mobile.search.clear();
                            if sheet.is_none() {
                                self.next = Some(Workspace::Home);
                            }
                            self.mobile.sheet = if self.mobile.sheet == sheet {
                                None
                            } else {
                                sheet
                            };
                        }
                    }
                });
            });
        self.mobile_narration_status(ui);
        let sheet_visible = self.mobile.sheet.is_some();
        if let Some(sheet) = self.mobile.sheet {
            let height = ui.available_height().max(0.0);
            egui::Panel::bottom("mobile_sheet")
                .exact_size(height)
                .frame(
                    Frame::NONE
                        .fill(colors.canvas)
                        .inner_margin(Margin::symmetric(16, 8)),
                )
                .show(ui, |ui| {
                    phone_typography(ui);
                    match sheet {
                        Sheet::Files => {
                            #[cfg(target_os = "android")]
                            self.android_files_ui(ui, frame);
                            #[cfg(not(target_os = "android"))]
                            self.mobile_recents(ui, frame);
                        }
                        Sheet::Workspaces | Sheet::Settings => {
                            ScrollArea::vertical()
                                .id_salt(("mobile_sheet_scroll", sheet as u8))
                                .auto_shrink([false, false])
                                .show(ui, |ui| match sheet {
                                    Sheet::Workspaces => self.mobile_workspaces(ui),
                                    Sheet::Settings => self.mobile_settings(ui),
                                    Sheet::Files => {}
                                });
                        }
                    }
                });
        }
        if self.mobile.more_open {
            self.mobile_more_actions(&ctx, frame);
        }
        sheet_visible
    }

    pub(crate) fn mobile_narration_status(&mut self, ui: &mut egui::Ui) {
        let busy = self.voice.narration.busy();
        if !cfg!(target_os = "android") || (!busy && self.voice.narration.status.is_empty()) {
            return;
        }
        let colors = ui_kit::chrome(self.dark);
        egui::Panel::bottom("mobile_narration_status")
            .frame(
                Frame::NONE
                    .fill(colors.surface)
                    .inner_margin(Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                phone_typography(ui);
                if !busy {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 120.0).max(48.0);
                        ui.add_sized(
                            [width, 48.0],
                            egui::Label::new(
                                RichText::new(crate::voice::POCKET_VOICE)
                                    .size(13.0)
                                    .strong(),
                            )
                            .wrap(),
                        );
                        if ui
                            .add_sized([112.0, 48.0], Button::new("Dismiss"))
                            .clicked()
                        {
                            self.voice.narration.status.clear();
                        }
                    });
                    if !self.voice.narration.status.is_empty() {
                        ScrollArea::vertical()
                            .id_salt(("mobile_narration_result", &self.voice.narration.status))
                            .scroll_source(egui::scroll_area::ScrollSource::ALL)
                            .max_height((ui.ctx().content_rect().height() * 0.3).clamp(48.0, 140.0))
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&self.voice.narration.status)
                                            .size(13.0)
                                            .color(colors.ink),
                                    )
                                    .wrap(),
                                );
                            });
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 120.0).max(48.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 48.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(crate::voice::POCKET_VOICE)
                                        .size(13.0)
                                        .strong(),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&self.voice.narration.status)
                                        .size(12.0)
                                        .color(colors.muted),
                                )
                                .truncate(),
                            );
                        },
                    );
                    if ui
                        .add_sized([112.0, 48.0], Button::new("Stop reading"))
                        .clicked()
                    {
                        self.voice.narration.stop();
                    }
                });
            });
    }

    pub(crate) fn mobile_narration_settings(&mut self, ui: &mut egui::Ui) {
        let colors = ui_kit::chrome(self.dark);
        section_heading(ui, "Read aloud", "", self.dark);
        Frame::NONE.fill(colors.surface).corner_radius(12).inner_margin(16).show(ui, |ui| {
            ui.label(RichText::new(crate::voice::POCKET_VOICE).size(15.0).strong());
            ui.add_space(6.0);
            ui.label(RichText::new(if crate::voice::narration_available_in_ui(ui.ctx()) {
                "Read PDF pages, text and book chapters on your device. Open a document, then use File actions to read its page, chapter or selected text."
            } else {
                "Raphael is not ready on this device. Restart Polymath and try again."
            }).size(13.0).color(colors.muted));
            ui.add_space(12.0);
            if self.voice.narration.busy() {
                if ui.add_sized([ui.available_width(), 48.0], Button::new("Stop reading")).clicked() { self.voice.narration.stop(); }
            } else if ui.add_enabled_ui(crate::voice::narration_available_in_ui(ui.ctx()), |ui| {
                ui.add_sized([ui.available_width(), 48.0], Button::new("Preview Raphael"))
            }).inner.clicked() { self.preview_mobile_voice(ui.ctx()); }
            if !self.voice.narration.status.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(&self.voice.narration.status).size(13.0).color(colors.muted));
            }
        });
    }

    pub(crate) fn mobile_file_actions(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        let dark = self.dark;
        let mut chosen = false;
        if let Some(path) = self.current_reader_path() {
            let kind = if crate::workspace::is_video_path(Path::new(&path)) {
                Some(Workspace::Video)
            } else {
                Workspace::for_path(Path::new(&path)).ok()
            };
            if matches!(
                kind,
                Some(
                    Workspace::Writer
                        | Workspace::Sheets
                        | Workspace::Slides
                        | Workspace::Images
                        | Workspace::Video
                )
            ) || (kind == Some(Workspace::Reader)
                && Path::new(&path)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")))
            {
                let label = match kind {
                    Some(Workspace::Reader) => "Edit PDF",
                    Some(Workspace::Images) => "Edit image",
                    Some(Workspace::Sheets) => "Edit spreadsheet",
                    Some(Workspace::Slides) => "Edit presentation",
                    Some(Workspace::Video) => "Edit video",
                    _ => "Edit document",
                };
                if ui_kit::mobile_action_row(ui, label, "pencil", None, false, dark).clicked() {
                    if let Err(error) = self.open_for_edit(&path, &ctx) {
                        self.notice = Some(error);
                    }
                    chosen = true;
                }
            }
            if kind == Some(Workspace::Slides)
                && ui_kit::mobile_action_row(
                    ui,
                    "Slideshow",
                    "play",
                    Some("Present this file from the first slide"),
                    false,
                    dark,
                )
                .clicked()
            {
                if let Err(error) = self.present_slides(&path, 0, &ctx) {
                    self.notice = Some(error);
                }
                chosen = true;
            }
        }
        if let Some(source) = self.source.as_mut() {
            if ui_kit::mobile_action_row(
                ui,
                if source.touch_select {
                    "Scroll text"
                } else {
                    "Select text"
                },
                "text-cursor-input",
                Some(if source.touch_select {
                    "Drag to scroll the document"
                } else {
                    "Drag across words, then open File actions"
                }),
                source.touch_select,
                dark,
            )
            .clicked()
            {
                source.touch_select = !source.touch_select;
                ctx.data_mut(|data| {
                    data.remove::<(String, String)>(egui::Id::new("phone-document-selection"));
                });
                chosen = true;
            }
        }
        if chosen {
            true
        } else {
            self.mobile_reading_actions(ui)
        }
    }

    fn mobile_reading_actions(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        let selected = self.mobile_selected_reader_text(&ctx);
        let content_ready = self.reader_narration_available();
        if !content_ready && selected.is_none() {
            return false;
        }
        let dark = self.dark;
        let ready = crate::voice::narration_available_in_ui(&ctx);
        let mut chosen = false;
        ui.separator();
        ui.label(
            RichText::new("READ ALOUD")
                .size(12.0)
                .color(ui_kit::chrome(dark).muted),
        );
        if self.voice.narration.busy() {
            if ui_kit::mobile_action_row(
                ui,
                "Stop reading",
                "square",
                Some(crate::voice::POCKET_VOICE),
                false,
                dark,
            )
            .clicked()
            {
                self.voice.narration.stop();
                chosen = true;
            }
        } else {
            if let Some(text) = selected {
                if ui
                    .add_enabled_ui(ready, |ui| {
                        ui_kit::mobile_action_row(
                            ui,
                            "Read selection",
                            "headphones",
                            Some(crate::voice::POCKET_VOICE),
                            false,
                            dark,
                        )
                    })
                    .inner
                    .clicked()
                {
                    self.voice.narration.start_text(
                        &text,
                        crate::voice::POCKET_VOICE,
                        self.voice.rate_wpm,
                    );
                    chosen = true;
                }
                if ui_kit::mobile_action_row(ui, "Copy selection", "copy", None, false, dark)
                    .clicked()
                {
                    ctx.copy_text(text);
                    chosen = true;
                }
            }
            let label = if self.epub_preview.is_some() {
                "Read chapter aloud"
            } else if self.source.is_some() {
                "Read document aloud"
            } else {
                "Read page aloud"
            };
            if content_ready
                && ui
                    .add_enabled_ui(ready, |ui| {
                        ui_kit::mobile_action_row(
                            ui,
                            label,
                            "headphones",
                            Some("Raphael · No selection needed"),
                            false,
                            dark,
                        )
                    })
                    .inner
                    .clicked()
            {
                self.start_reader_narration(&ctx);
                chosen = true;
            }
            if !ready {
                ui.add(
                    egui::Label::new("Raphael is not ready. Restart Polymath and try again.")
                        .wrap(),
                );
            }
        }
        chosen
    }

    fn preview_mobile_voice(&mut self, ctx: &egui::Context) {
        self.voice.narration.start_text(
            "Hello. I am Raphael, your reading voice in Polymath. Choose a page, a chapter, or selected text, and I will read it aloud.",
            crate::voice::POCKET_VOICE, self.voice.rate_wpm);
        ctx.request_repaint();
    }

    pub(crate) fn mobile_selected_reader_text(&self, ctx: &egui::Context) -> Option<String> {
        if self.active != Workspace::Reader
            || self.media.is_some()
            || self.image_preview.is_some()
            || self.archive_preview.is_some()
        {
            return None;
        }
        if self.source.is_none() && self.epub_preview.is_none() {
            return self
                .reader
                .active
                .and_then(|index| self.reader.views.get(index))
                .and_then(|view| view.selected_text())
                .filter(|text| !text.trim().is_empty());
        }
        if let Some(book) = &self.epub_preview {
            return book.selected_text();
        }
        if !self
            .source
            .as_ref()
            .is_some_and(|source| source.touch_select)
        {
            return None;
        }
        let current = self.current_reader_path()?;
        ctx.data(|data| {
            data.get_temp::<(String, String)>(egui::Id::new("phone-document-selection"))
        })
        .filter(|(path, text)| path == &current && !text.trim().is_empty())
        .map(|(_, text)| text)
    }

    fn mobile_more_actions(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let mut chosen = false;
        let dark = self.dark;
        let dismissed = ui_kit::mobile_action_sheet(
            ctx,
            egui::Id::new("mobile-more-sheet"),
            "Workspace actions",
            Some(self.active.label()),
            dark,
            |ui| {
                let selection = match self.active {
                    Workspace::Writer => self.writer.session.selected_text(),
                    Workspace::Sheets => self.sheets.session.selected_text(50_001),
                    Workspace::Slides => self.slides.session.selected_text(50_001),
                    Workspace::Tools => self
                        .reader
                        .active
                        .and_then(|index| self.reader.views.get(index))
                        .and_then(|view| view.selected_text())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                if matches!(
                    self.active,
                    Workspace::Writer | Workspace::Sheets | Workspace::Slides | Workspace::Tools
                ) && !selection.trim().is_empty()
                {
                    let ready = crate::voice::narration_available_in_ui(ctx);
                    if ui
                        .add_enabled_ui(ready, |ui| {
                            ui_kit::mobile_action_row(
                                ui,
                                "Read selection",
                                "headphones",
                                Some(crate::voice::POCKET_VOICE),
                                false,
                                dark,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        self.voice.narration.start_text(
                            &selection,
                            crate::voice::POCKET_VOICE,
                            self.voice.rate_wpm,
                        );
                        chosen = true;
                    }
                    ui.separator();
                }
                if ui_kit::mobile_action_row(
                    ui,
                    "Open a file",
                    "folder-open",
                    Some("Choose a document from your device"),
                    false,
                    dark,
                )
                .clicked()
                {
                    self.pick(false, frame, ctx);
                    chosen = true;
                }
                if cfg!(target_os = "android") && self.active == Workspace::Reader {
                    if self.voice.narration.busy() {
                        if ui_kit::mobile_action_row(
                            ui,
                            "Stop reading",
                            "square",
                            Some(crate::voice::POCKET_VOICE),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            self.voice.narration.stop();
                            chosen = true;
                        }
                    } else if crate::voice::narration_available_in_ui(ctx)
                        && self.reader_narration_available()
                    {
                        let label = if self.epub_preview.is_some() {
                            "Read chapter"
                        } else if self.source.is_some() {
                            "Read aloud"
                        } else {
                            "Read page"
                        };
                        if ui_kit::mobile_action_row(
                            ui,
                            label,
                            "book-open",
                            Some(crate::voice::POCKET_VOICE),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            self.start_reader_narration(ctx);
                            chosen = true;
                        }
                    }
                }
                if self.active == Workspace::Reader {
                    if let Some(path) = self.editable_reader_path() {
                        let label = match Workspace::for_path(Path::new(&path)) {
                            Ok(Workspace::Images) => "Edit image",
                            Ok(Workspace::Sheets) => "Edit spreadsheet",
                            Ok(Workspace::Slides) => "Edit presentation",
                            _ => "Edit document",
                        };
                        if ui_kit::mobile_action_row(
                            ui,
                            label,
                            "pencil",
                            Some("Open this file in its workspace"),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            if let Err(error) = self.open_for_edit(&path, ctx) {
                                self.notice = Some(error);
                            }
                            chosen = true;
                        }
                    }
                }
                #[cfg(target_os = "android")]
                if matches!(
                    self.active,
                    Workspace::Reader | Workspace::Writer | Workspace::Sheets | Workspace::Slides
                ) {
                    if ui
                        .add_enabled_ui(self.mobile.export_job.is_none(), |ui| {
                            ui_kit::mobile_action_row(
                                ui,
                                "Export a copy",
                                "share-2",
                                Some("Save a copy to a location you choose"),
                                false,
                                dark,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        self.android_export(ctx);
                        chosen = true;
                    }
                }
            },
        );
        if dismissed || chosen {
            self.mobile.more_open = false;
        }
    }

    fn mobile_settings(&mut self, ui: &mut egui::Ui) {
        let colors = ui_kit::chrome(self.dark);
        let accent = Workspace::Home.accent(self.dark);
        let ctx = ui.ctx().clone();
        section_heading(ui, "Appearance", "", self.dark);
        ui.label(
            RichText::new("Choose your reading environment.")
                .size(14.0)
                .color(colors.muted),
        );
        ui.add_space(12.0);
        let width = (ui.available_width() - 12.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (label, dark, icon) in [("Light", false, "sun"), ("Dark", true, "moon")] {
                let preview = ui_kit::chrome(dark);
                let selected = self.dark == dark;
                let response = ui.add_sized(
                    [width, 100.0],
                    Button::new(
                        RichText::new(label)
                            .size(1.0)
                            .color(egui::Color32::TRANSPARENT),
                    )
                    .selected(selected)
                    .fill(preview.surface)
                    .stroke(egui::Stroke::new(
                        if selected { 2.0 } else { 1.0 },
                        if selected { accent } else { colors.line },
                    ))
                    .corner_radius(12),
                );
                let r = response.rect;
                crate::icons::paint(
                    ui,
                    egui::Rect::from_center_size(r.min + Vec2::new(25.0, 26.0), Vec2::splat(22.0)),
                    icon,
                    22.0,
                    preview.ink,
                );
                ui.painter().text(
                    r.min + Vec2::new(16.0, 68.0),
                    egui::Align2::LEFT_CENTER,
                    label,
                    phone_font(ui, 15.0),
                    preview.ink,
                );
                if selected {
                    crate::icons::paint(
                        ui,
                        egui::Rect::from_center_size(
                            egui::pos2(r.right() - 22.0, r.bottom() - 22.0),
                            Vec2::splat(18.0),
                        ),
                        "check-circle-2",
                        18.0,
                        preview.ink,
                    );
                }
                phone_focus(ui, &response, dark);
                if response.clicked() {
                    self.set_dark(dark, &ctx);
                }
            }
        });
        ui.add_space(24.0);
        section_heading(ui, "Comfort", "", self.dark);
        if ui_kit::mobile_action_row(
            ui,
            "Reduce motion",
            "sparkles",
            Some(if self.home_state.reduce_motion {
                "On · Keep transitions still while you work"
            } else {
                "Off · Keep transitions still while you work"
            }),
            self.home_state.reduce_motion,
            self.dark,
        )
        .clicked()
        {
            self.home_state.reduce_motion = !self.home_state.reduce_motion;
            self.save_preferences();
        }
        ui.add_space(24.0);
        self.mobile_narration_settings(ui);
        ui.add_space(24.0);
        section_heading(ui, "Files and privacy", "", self.dark);
        if ui_kit::mobile_action_row(
            ui,
            "Manage files",
            "folder",
            Some("Browse documents and export copies"),
            false,
            self.dark,
        )
        .clicked()
        {
            self.mobile.search.clear();
            self.mobile.sheet = Some(Sheet::Files);
        }
        ui.add_space(12.0);
        ui.label(RichText::new("Documents are processed on your device. Switching workspaces keeps your open work and undo history.").size(14.0).color(colors.muted));
        ui.add_space(24.0);
        ui.separator();
        ui.label(
            RichText::new(format!("Polymath {}", env!("CARGO_PKG_VERSION")))
                .size(13.0)
                .color(colors.muted),
        );
    }

    pub(crate) fn mobile_home(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let colors = ui_kit::chrome(self.dark);
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(colors.canvas).inner_margin(20))
            .show(ui, |ui| {
                phone_typography(ui);
                ScrollArea::vertical()
                    .id_salt("mobile_home_scroll")
                    .scroll_source(egui::scroll_area::ScrollSource::ALL)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new("Your documents").size(26.0).strong());
                        ui.label(
                            RichText::new("Read, write and keep your work together.")
                                .size(13.0)
                                .color(colors.muted),
                        );
                        ui.add_space(16.0);
                        let response = ui.add_sized(
                            [ui.available_width(), 80.0],
                            Button::new(
                                RichText::new("Open a file").size(1.0).color(egui::Color32::TRANSPARENT),
                            )
                            .fill(if self.dark {
                                colors.surface
                            } else {
                                egui::Color32::from_gray(29)
                            })
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(14),
                        );
                        let r = response.rect;
                        let foreground = egui::Color32::from_gray(245);
                        crate::icons::paint(
                            ui,
                            egui::Rect::from_center_size(
                                egui::pos2(r.left() + 33.0, r.center().y),
                                Vec2::splat(28.0),
                            ),
                            "folder-open",
                            27.0,
                            foreground,
                        );
                        ui.painter().text(
                            egui::pos2(r.left() + 60.0, r.top() + 27.0),
                            egui::Align2::LEFT_CENTER,
                            "Open a file",
                            phone_font(ui, 18.0),
                            foreground,
                        );
                        ui.painter().text(
                            egui::pos2(r.left() + 60.0, r.top() + 51.0),
                            egui::Align2::LEFT_CENTER,
                            "Documents, books and images",
                            phone_font(ui, 12.0),
                            egui::Color32::from_gray(185),
                        );
                        phone_focus(ui, &response, true);
                        if response.clicked() {
                            self.pick(false, frame, &ui.ctx().clone());
                        }
                        ui.add_space(18.0);
                        if !self.recent.is_empty() {
                            section_heading(ui, "Continue working", "Recent files", self.dark);
                            self.mobile_recent_rows(ui, 3);
                            ui.add_space(18.0);
                        }
                        section_heading(ui, "Create", "Start something new", self.dark);
                        let width = (ui.available_width() - 16.0) / 3.0;
                        ui.horizontal(|ui| {
                            for (workspace, label, action) in [
                                (Workspace::Writer, "Document", "New document"),
                                (Workspace::Sheets, "Sheet", "New spreadsheet"),
                                (Workspace::Slides, "Slides", "New presentation"),
                            ] {
                                let response = ui.add_sized([width, 68.0], Button::new(RichText::new(action).size(1.0).color(egui::Color32::TRANSPARENT)).frame(false));
                                let r = response.rect;
                                egui::Image::new(workspace.icon()).tint(workspace.accent(self.dark)).paint_at(ui, egui::Rect::from_center_size(egui::pos2(r.center().x, r.top() + 20.0), Vec2::splat(24.0)));
                                ui.painter().text(egui::pos2(r.center().x, r.bottom() - 12.0), egui::Align2::CENTER_CENTER, label, phone_font(ui, 13.0), colors.ink);
                                phone_focus(ui, &response, self.dark);
                                if response.clicked() {
                                    let result = match workspace {
                                        Workspace::Writer => self.writer.run("file.new", serde_json::json!({})).map(|_| ()),
                                        Workspace::Sheets => self.sheets.run("file.new", serde_json::json!({})).map(|_| ()),
                                        Workspace::Slides => self.slides.run("file.new", serde_json::json!({})).map(|_| ()),
                                        _ => Ok(()),
                                    };
                                    match result {
                                        Ok(()) => self.next = Some(workspace),
                                        Err(error) => self.notice = Some(error.to_string()),
                                    }
                                }
                            }
                        });
                        ui.add_space(18.0);
                        if self.recent.is_empty() {
                            Frame::NONE.fill(colors.surface).corner_radius(12).inner_margin(18).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("No recent files yet").size(15.0).strong());
                                ui.label(RichText::new("Open a file or create a document. Your recent work will appear here.").size(13.0).color(colors.muted));
                            });
                        }

                    });
            });
    }

    fn mobile_workspaces(&mut self, ui: &mut egui::Ui) {
        let colors = ui_kit::chrome(self.dark);
        ui.label(
            RichText::new("Switch tools without closing your work.")
                .size(13.0)
                .color(colors.muted),
        );
        ui.add_space(12.0);
        let workspaces = [
            (Workspace::Utilities, "Text, data & calculations"),
            (Workspace::Reader, "Documents & books"),
            (Workspace::Writer, "Write & edit"),
            (Workspace::Sheets, "Calculate & organize"),
            (Workspace::Slides, "Build presentations"),
            (Workspace::Images, "Photos & adjustments"),
            (Workspace::Whiteboard, "Draw & explore"),
            (Workspace::Tools, "Edit & organize PDFs"),
            (Workspace::Compress, "Make smaller copies"),
            (Workspace::Video, "Trim & assemble"),
        ];
        let columns = if ui.available_width() >= 310.0 { 2 } else { 1 };
        let width = (ui.available_width() - (columns - 1) as f32 * 10.0) / columns as f32;
        for row in workspaces.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for &(workspace, detail) in row {
                    let available = true;
                    let current = workspace == self.active;
                    let accent = if available {
                        workspace.accent(self.dark)
                    } else {
                        colors.muted
                    };
                    let response = ui
                        .add_enabled_ui(available, |ui| {
                            ui.add_sized(
                                [width, 100.0],
                                Button::new(
                                    RichText::new(format!("{}: {detail}", workspace.label()))
                                        .size(1.0)
                                        .color(egui::Color32::TRANSPARENT),
                                )
                                .selected(current)
                                .fill(if current {
                                    accent.gamma_multiply(0.10)
                                } else {
                                    colors.surface
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if current {
                                        accent
                                    } else {
                                        colors.line.gamma_multiply(0.55)
                                    },
                                ))
                                .corner_radius(12),
                            )
                        })
                        .inner;
                    let r = response.rect;
                    let icon_rect =
                        egui::Rect::from_min_size(r.min + Vec2::splat(13.0), Vec2::splat(25.0));
                    egui::Image::new(workspace.icon())
                        .tint(accent)
                        .paint_at(ui, icon_rect);
                    ui.painter().text(
                        egui::pos2(r.left() + 13.0, r.top() + 56.0),
                        egui::Align2::LEFT_CENTER,
                        workspace.label(),
                        phone_font(ui, 15.0),
                        if available { colors.ink } else { colors.muted },
                    );
                    let galley = ui.painter().layout(
                        detail.to_owned(),
                        phone_font(ui, 12.0),
                        colors.muted,
                        width - 26.0,
                    );
                    ui.painter().galley(
                        egui::pos2(r.left() + 13.0, r.top() + 71.0),
                        galley,
                        colors.muted,
                    );
                    if current {
                        crate::icons::paint(
                            ui,
                            egui::Rect::from_center_size(
                                egui::pos2(r.right() - 20.0, r.top() + 24.0),
                                Vec2::splat(16.0),
                            ),
                            "check",
                            16.0,
                            accent,
                        );
                    }
                    phone_focus(ui, &response, self.dark);
                    if response.clicked() {
                        self.next = Some(workspace);
                        self.mobile.sheet = None;
                    }
                }
            });
            ui.add_space(2.0);
        }
    }

    fn mobile_recent_rows(&mut self, ui: &mut egui::Ui, limit: usize) {
        let query = self.mobile.search.trim().to_lowercase();
        let files: Vec<_> = self
            .recent
            .iter()
            .filter(|path| {
                Path::new(path)
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().to_lowercase().contains(&query))
            })
            .take(limit)
            .cloned()
            .collect();
        if files.is_empty() {
            phone_files_empty(
                ui,
                "No matching files",
                "Try a different name or clear the search.",
                self.dark,
            );
        }
        for path in files {
            let file = Path::new(&path);
            let detail = phone_file_detail(file, false, file.metadata().ok().map(|m| m.len()));
            if phone_file_row(ui, file, false, &detail, None, self.dark)
                == Some(PhoneFileAction::Open)
            {
                if let Err(error) = self.open(&path, &ui.ctx().clone()) {
                    self.notice = Some(error);
                }
                self.mobile.sheet = None;
            }
        }
    }

    fn mobile_files_import(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, show_search: bool) {
        if phone_files_controls(
            ui,
            &mut self.mobile.search,
            self.dark,
            self.picker.is_none(),
            show_search,
        ) {
            self.pick(false, frame, &ui.ctx().clone());
        }
    }

    fn mobile_recents(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let compact = phone_files_compact(ui);
        let show_search = !self.recent.is_empty() || !self.mobile.search.is_empty();
        self.mobile_files_import(ui, frame, show_search);
        let colors = ui_kit::chrome(self.dark);
        if !compact {
            ui.label(
                RichText::new("Recently opened")
                    .size(13.0)
                    .color(colors.muted),
            );
            ui.add_space(4.0);
        }
        if show_search && !compact {
            phone_file_search(ui, &mut self.mobile.search, self.dark);
        }
        phone_files_scroll("mobile_recent_files").show(ui, |ui| {
            if self.recent.is_empty() {
                phone_files_empty(
                    ui,
                    "No files yet",
                    "Open a document to read it here. Your recent files will stay in this list.",
                    self.dark,
                );
            } else {
                self.mobile_recent_rows(ui, usize::MAX);
            }
        });
    }
}

#[cfg(target_os = "android")]
impl Polymath {
    /// Android Back enters the same input frame as a keyboard Escape, before editor dispatch.
    pub(crate) fn android_back_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(root) = polymath_android_platform::files_dir() else {
            return;
        };
        let back = root.join("back-request.json");
        if back.is_file() {
            let _ = std::fs::remove_file(back);
            if self.notice.take().is_some() || self.external_link.take().is_some() {
                // Dismiss the modal before changing the document behind it.
            } else if self.pending_editor_close.take().is_some() || self.quit_requested {
                self.quit_requested = false;
            } else if std::mem::take(&mut self.mobile.more_open) {
                // The action sheet is above navigation and the open document.
            } else if self.mobile_tools_is_topmost(ctx) {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-close-tools"), true));
            } else if self.mobile.sheet.take().is_some() {
                // Navigation sheets are the topmost app surface.
            } else if self.mobile_editor_overlay_open(ctx) {
                // Feed Android Back through the editor's normal cancel path instead of
                // abandoning a dialog or losing a preview's rollback state.
                self.mobile.back_to_editor = true;
                for pressed in [true, false] {
                    raw.events.push(egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            } else if ctx
                .data(|d| d.get_temp::<bool>(egui::Id::new("mobile-tools-open")))
                .unwrap_or(false)
            {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-close-tools"), true));
            } else if self.active == Workspace::Slides && self.slides.show.is_some() {
                let _ = self.slides.run("show.end", serde_json::json!({}));
            } else if self.active == Workspace::Reader
                && (self.reader.full_screen()
                    || self.epub_preview.as_ref().is_some_and(|v| v.fullscreen)
                    || self.image_preview.as_ref().is_some_and(|v| v.fullscreen)
                    || self.media.as_ref().is_some_and(|v| v.fullscreen))
            {
                self.reader.set_full_screen(false);
                if let Some(v) = &mut self.epub_preview {
                    v.set_fullscreen(ctx, false);
                }
                if let Some(v) = &mut self.image_preview {
                    v.set_fullscreen(ctx, false);
                }
                if let Some(v) = &mut self.media {
                    let _ = v.set_fullscreen(ctx, false);
                }
            } else if self.active == Workspace::Utilities && self.utilities.back() {
                // Return from a tool before leaving Utilities.
            } else if self.active != Workspace::Home {
                self.next = Some(Workspace::Home);
            } else {
                self.quit_requested = true;
            }
        }
    }

    pub(crate) fn android_tick(&mut self, ctx: &egui::Context) {
        let Some(root) = polymath_android_platform::files_dir() else {
            return;
        };
        let incoming = root.join("open-document.json");
        if incoming.is_file() {
            if let Ok(bytes) = std::fs::read(&incoming) {
                if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    if let Some(path) = value["path"].as_str() {
                        if let Ok(path) = Path::new(path).canonicalize() {
                            if root
                                .join("Documents")
                                .canonicalize()
                                .is_ok_and(|library| path.starts_with(library))
                            {
                                if let Err(error) = self.open(&path.to_string_lossy(), ctx) {
                                    self.notice = Some(error);
                                }
                            }
                        }
                    }
                }
            }
            let _ = std::fs::remove_file(incoming);
        }

        if let Some(job) = &self.mobile.export_job {
            if let Ok(result) = job.try_recv() {
                self.mobile.export_job = None;
                self.notice = Some(match result {
                    Ok(serde_json::Value::Bool(true)) => "A copy was exported.".into(),
                    Ok(_) => "Export cancelled.".into(),
                    Err(error) => error,
                });
            }
        }
        let save_request = root.join("save-request.json");
        if save_request.is_file()
            || self
                .mobile
                .last_save
                .is_none_or(|last| last.elapsed().as_secs() >= 3)
        {
            let _ = std::fs::remove_file(save_request);
            self.mobile.last_save = Some(std::time::Instant::now());
            self.android_save_work();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    pub(crate) fn android_save_work(&mut self) {
        use serde_json::json;
        let Some(root) = polymath_android_platform::files_dir() else {
            return;
        };
        let documents = root.join("Documents");
        if let Err(error) = std::fs::create_dir_all(&documents) {
            self.notice = Some(error.to_string());
            return;
        }
        let path_for = |label: &str, extension: &str| {
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|t| t.as_millis())
                .unwrap_or_default();
            documents.join(format!("{label}-{time}.{extension}"))
        };
        let active_writer = self.writer.session.document_id();
        for doc in self
            .writer
            .session
            .documents()
            .into_iter()
            .filter(|doc| doc.dirty)
        {
            let path = doc
                .path
                .unwrap_or_else(|| path_for(&format!("Document-{}", doc.id), "docx"));
            if let Err(error) = self.writer.session.activate(doc.id).and_then(|()| {
                self.writer
                    .session
                    .run("file.save", &json!({"path": path}))
                    .map(|_| ())
            }) {
                self.notice = Some(format!("Could not save document: {error}"));
            }
        }
        if let Err(error) = self.writer.session.activate(active_writer) {
            self.notice = Some(format!("Could not restore the active document: {error}"));
        }
        let selected = self.sheets.session.active_index();
        for index in 0..self.sheets.session.documents().len() {
            self.sheets.session.set_active(index);
            if let Some(doc) = self.sheets.session.active().filter(|d| d.is_dirty()) {
                let path = doc
                    .path
                    .clone()
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| path_for(&format!("Workbook-{index}"), "xlsx"));
                if let Err(error) = self.sheets.session.run("file.save", json!({"path":path})) {
                    self.notice = Some(format!("Could not save spreadsheet: {error}"));
                }
            }
        }
        self.sheets.session.set_active(selected);
        let selected = self.slides.session.active_index();
        for index in 0..self.slides.session.documents().len() {
            self.slides.session.set_active(index);
            if let Some(doc) = self.slides.session.active().filter(|d| d.is_dirty()) {
                let path = doc
                    .path
                    .clone()
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| path_for(&format!("Presentation-{index}"), "pptx"));
                if let Err(error) = self
                    .slides
                    .session
                    .execute("file.save", &json!({"path":path}))
                {
                    self.notice = Some(format!("Could not save presentation: {error}"));
                }
            }
        }
        if let Some(selected) = selected {
            self.slides.session.set_active(selected);
        }
        if self.whiteboard.has_unsaved_work() {
            self.whiteboard.save();
        }
        // Android may terminate a paused process before Reader's regular
        // recovery interval. Snapshot pending annotations without saving over
        // the imported document or asking for a destination while pausing.
        self.reader.autosave_now();
        self.save_preferences();
    }

    fn android_export(&mut self, ctx: &egui::Context) {
        self.android_save_work();
        if self.dirty(self.active) {
            self.notice = Some("Save this workspace's changes before exporting a copy.".into());
            return;
        }
        let path = match self.active {
            Workspace::Writer => self.writer.session.path.clone(),
            Workspace::Sheets => self
                .sheets
                .session
                .active()
                .and_then(|doc| doc.path.clone())
                .map(Into::into),
            Workspace::Slides => self
                .slides
                .session
                .active()
                .and_then(|doc| doc.path.clone())
                .map(Into::into),
            Workspace::Reader => self
                .reader_tabs()
                .into_iter()
                .find(|tab| tab.active)
                .and_then(|tab| tab.path)
                .map(Into::into),
            _ => None,
        };
        let Some(path) = path else {
            self.notice = Some("Use this workspace's Export action to create a file first.".into());
            return;
        };
        self.android_export_path(path, ctx);
    }

    fn android_export_path(&mut self, path: std::path::PathBuf, ctx: &egui::Context) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Android export".into())
            .spawn(move || {
                let result =
                    polymath_android_platform::request("export", serde_json::json!({"path":path}));
                let _ = sender.send(result);
                wake.request_repaint();
            }) {
            Ok(_) => self.mobile.export_job = Some(receiver),
            Err(error) => self.notice = Some(format!("Could not start export: {error}")),
        }
    }
    fn android_files_ui(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let compact = phone_files_compact(ui);
        self.mobile_files_import(ui, frame, compact);
        let Some(root) = polymath_android_platform::files_dir().map(|p| p.join("Documents")) else {
            phone_files_empty(
                ui,
                "Files unavailable",
                "App storage is not ready. Try opening Files again.",
                self.dark,
            );
            return;
        };
        let folder = self
            .mobile
            .folder
            .clone()
            .filter(|p| p.starts_with(&root) && p.is_dir())
            .unwrap_or_else(|| root.clone());
        let colors = ui_kit::chrome(self.dark);
        ui.horizontal(|ui| {
            if folder != root
                && ui
                    .add_sized(
                        [48.0, 48.0],
                        Button::image_and_text(
                            crate::icons::image("chevron-left", 18.0, colors.ink),
                            "Up",
                        )
                        .frame(false),
                    )
                    .on_hover_text("Parent folder")
                    .clicked()
            {
                self.mobile.folder = folder.parent().map(Path::to_path_buf);
                self.mobile.search.clear();
            }
            ui.add(
                egui::Label::new(
                    RichText::new(if folder == root {
                        "On this device".to_owned()
                    } else {
                        folder
                            .strip_prefix(&root)
                            .unwrap_or(&folder)
                            .to_string_lossy()
                            .into_owned()
                    })
                    .size(13.0)
                    .color(colors.muted),
                )
                .truncate()
                .selectable(false),
            );
        });
        ui.add_space(4.0);
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && folder == root => {
                phone_files_empty(
                    ui,
                    "No files yet",
                    "Import a file or create a document. Saved copies will appear here.",
                    self.dark,
                );
                return;
            }
            Err(_) => {
                phone_files_empty(
                    ui,
                    "Could not read this folder",
                    "Open another folder or return to Files and try again.",
                    self.dark,
                );
                return;
            }
        };
        let mut entries: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| !t.is_symlink()))
            .take(2000)
            .collect();
        entries.sort_by_key(|e| {
            (
                !e.path().is_dir(),
                e.file_name().to_string_lossy().to_lowercase(),
            )
        });
        if !compact && (!entries.is_empty() || !self.mobile.search.is_empty()) {
            phone_file_search(ui, &mut self.mobile.search, self.dark);
        }
        if self.mobile.export_job.is_some() {
            ui.label(
                RichText::new("Export in progress…")
                    .size(12.0)
                    .color(colors.muted),
            );
        }
        let query = self.mobile.search.trim().to_lowercase();
        let empty_folder = entries.is_empty();
        let limit_reached = entries.len() == 2000;
        let mut shown = 0;
        phone_files_scroll(("android_files", &folder)).show(ui, |ui| {
            for entry in entries {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.to_lowercase().contains(&query) {
                    continue;
                }
                shown += 1;
                let path = entry.path();
                let directory = path.is_dir();
                let detail =
                    phone_file_detail(&path, directory, entry.metadata().ok().map(|m| m.len()));
                match phone_file_row(
                    ui,
                    &path,
                    directory,
                    &detail,
                    (!directory).then_some(self.mobile.export_job.is_none()),
                    self.dark,
                ) {
                    Some(PhoneFileAction::Open) if directory => {
                        self.mobile.folder = Some(path);
                        self.mobile.search.clear();
                    }
                    Some(PhoneFileAction::Open) => {
                        if let Err(error) = self.open(&path.to_string_lossy(), &ui.ctx().clone()) {
                            self.notice = Some(error);
                        }
                        self.mobile.sheet = None;
                    }
                    Some(PhoneFileAction::Export) => self.android_export_path(path, ui.ctx()),
                    None => {}
                }
            }
            if shown == 0 {
                if empty_folder {
                    phone_files_empty(
                        ui,
                        "This folder is empty",
                        "Import a file or create a document to get started.",
                        self.dark,
                    );
                } else {
                    phone_files_empty(
                        ui,
                        "No matching files",
                        "Try a different name or clear the search.",
                        self.dark,
                    );
                }
            }
            if limit_reached {
                ui.label(
                    RichText::new("Showing the first 2,000 items in this folder.")
                        .size(12.0)
                        .color(colors.muted),
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn phone_pdf_opens_without_presentation_prompt_and_keeps_compact_controls() {
        // Include a valid cross-reference table: a deliberately repaired PDF has
        // its own warning banner and is not a baseline for document chrome.
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R /PageMode /FullScreen >>",
            "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 300 1200] >>",
            "<< /Type /Page /Parent 2 0 R >>",
            "<< /Type /Page /Parent 2 0 R >>",
        ];
        let mut pdf = String::from("%PDF-1.7\n");
        let mut offsets = Vec::new();
        for (index, object) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
        }
        let xref = pdf.len();
        pdf.push_str("xref\n0 5\n0000000000 65535 f \n");
        for offset in offsets {
            pdf.push_str(&format!("{offset:010} 00000 n \n"));
        }
        pdf.push_str(&format!(
            "trailer\n<< /Root 1 0 R /Size 5 >>\nstartxref\n{xref}\n%%EOF\n"
        ));
        let bytes = pdf.into_bytes();
        for (width, height, dark) in [(320.0, 568.0, false), (412.0, 850.0, true)] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(width, height))
                .build_eframe(|cc| {
                    crate::services::install_runtime(&cc.egui_ctx).unwrap();
                    let mut app = Polymath::new(
                        &cc.egui_ctx,
                        #[cfg(target_os = "macos")]
                        Default::default(),
                    );
                    app.enable_mobile(&cc.egui_ctx);
                    app.dark = dark;
                    app.reader
                        .open_bytes(
                            &cc.egui_ctx,
                            "Compact reading.pdf",
                            Some("/synthetic/Compact reading.pdf".into()),
                            bytes.to_vec(),
                        )
                        .unwrap();
                    app.activate(Workspace::Reader, &cc.egui_ctx);
                    app
                });
            harness.run_steps(6);
            harness.set_size(egui::vec2(width, height));
            harness.run_steps(4);
            assert!(
                harness.state().reader.dialogs.is_empty(),
                "Opening a phone PDF must not ask for desktop presentation mode"
            );
            assert!(!harness.state().reader.full_screen());
            let document = harness
                .state()
                .reader
                .session
                .get(harness.state().reader.views[0].id)
                .unwrap();
            assert!(
                document.repair_log().is_empty(),
                "Baseline PDF must not have a repair warning: {:?}",
                document.repair_log()
            );
            let viewport = harness.state().reader.views[0].viewport_rect();
            assert!(
                viewport.height() >= height - 195.0,
                "PDF chrome must leave room for the page: viewport={viewport:?}, height={height}"
            );
            let picker = harness
                .get_by_role_and_label(Role::Button, "Open files: Compact reading.pdf")
                .rect();
            assert!(
                picker.top() < 8.0,
                "No duplicate workspace header above filename: {picker:?}"
            );
            for label in [
                "Open file",
                "File actions",
                "Home",
                "Files",
                "Workspaces",
                "Settings",
            ] {
                let rect = harness.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    rect.height() >= 48.0 && rect.width() >= 48.0,
                    "{label}: {rect:?}"
                );
                assert!(
                    harness.ctx.content_rect().contains_rect(rect),
                    "{label}: {rect:?}"
                );
            }
            assert_eq!(
                harness
                    .state()
                    .reader
                    .session
                    .get(harness.state().reader.views[0].id)
                    .unwrap()
                    .info
                    .pages
                    .len(),
                2
            );
            harness
                .get_by_role_and_label(Role::Button, "File actions")
                .click();
            harness.run_steps(3);
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Edit PDF")
                    .is_some()
            );
            // File actions is a layer over the current document, not a new workspace.
            assert_eq!(harness.state().active, Workspace::Reader);
        }
    }

    #[test]
    fn phone_file_actions_fit_narrow_rows_and_remain_separate() {
        let path = Path::new("A long document title that must not cover Export.pdf");
        for width in [280.0, 320.0] {
            for dark in [false, true] {
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(width, 180.0))
                    .build_ui_state(
                        |ui, action| {
                            egui_extras::install_image_loaders(ui.ctx());
                            ui.set_max_width(ui.available_width());
                            if let Some(clicked) =
                                phone_file_row(ui, path, false, "PDF · 12 KB", Some(true), dark)
                            {
                                *action = Some(clicked);
                            }
                        },
                        None,
                    );
                harness.run_steps(3);
                let name = path.file_name().unwrap().to_string_lossy();
                let open = harness
                    .get_by_role_and_label(Role::Button, name.as_ref())
                    .rect();
                let export_label = format!("Export a copy of {name}");
                let export = harness
                    .get_by_role_and_label(Role::Button, &export_label)
                    .rect();
                let title = harness
                    .get_by_role_and_label(Role::Label, name.as_ref())
                    .rect();
                let detail = harness
                    .get_by_role_and_label(Role::Label, "PDF · 12 KB")
                    .rect();
                assert!(
                    detail.top() >= title.bottom(),
                    "Metadata must sit below the filename"
                );
                assert!(open.contains_rect(title) && open.contains_rect(detail));
                assert!(harness.ctx.content_rect().contains_rect(open));
                assert!(harness.ctx.content_rect().contains_rect(export));
                assert!(open.height() >= 48.0 && export.width() >= 48.0 && export.height() >= 48.0);
                assert!(
                    open.right() + 7.0 <= export.left(),
                    "Open and Export need distinct touch regions"
                );
                harness
                    .get_by_role_and_label(Role::Button, &export_label)
                    .click();
                harness.run_steps(2);
                assert_eq!(*harness.state(), Some(PhoneFileAction::Export));
                *harness.state_mut() = None;
                harness
                    .get_by_role_and_label(Role::Button, name.as_ref())
                    .click();
                harness.run_steps(2);
                assert_eq!(*harness.state(), Some(PhoneFileAction::Open));
            }
        }
    }

    #[test]
    fn phone_file_swipe_scrolls_without_opening_or_exporting() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(320.0, 260.0))
            .build_ui_state(
                |ui, state: &mut (Option<PhoneFileAction>, f32)| {
                    egui_extras::install_image_loaders(ui.ctx());
                    let output = phone_files_scroll("file_swipe_test").show(ui, |ui| {
                        for i in 0..20 {
                            let path = std::path::PathBuf::from(format!("Document {i}.pdf"));
                            if let Some(action) =
                                phone_file_row(ui, &path, false, "PDF · 12 KB", Some(true), false)
                            {
                                state.0 = Some(action);
                            }
                        }
                    });
                    state.1 = output.state.offset().y;
                },
                (None, 0.0),
            );
        harness.run_steps(3);
        let start = harness
            .get_by_role_and_label(Role::Button, "Document 1.pdf")
            .rect()
            .center();
        harness.event(egui::Event::PointerMoved(start));
        harness.event(egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(1);
        for distance in [20.0, 40.0, 60.0] {
            harness.event(egui::Event::PointerMoved(start - egui::vec2(0.0, distance)));
            harness.run_steps(1);
        }
        harness.event(egui::Event::PointerButton {
            pos: start - egui::vec2(0.0, 60.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(2);
        assert_eq!(
            harness.state().0,
            None,
            "A file-row swipe must not activate either action"
        );
        assert!(harness.state().1 > 20.0, "The list must follow the swipe");
    }

    #[test]
    fn short_sheets_canvas_keeps_tools_done_operable_and_preserves_cells() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).unwrap();
                let mut app = Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app.sheets.run("file.new", serde_json::json!({})).unwrap();
                app.sheets
                    .run(
                        "cell.set",
                        serde_json::json!({"cell":"A1","input":"Keep this cell"}),
                    )
                    .unwrap();
                app.activate(Workspace::Sheets, &cc.egui_ctx);
                app
            });
        harness.run_steps(5);
        harness.get_by_role_and_label(Role::Button, "Tools").click();
        harness.run_steps(3);
        let done = harness.get_by_role_and_label(Role::Button, "Done");
        assert!(harness.ctx.content_rect().contains_rect(done.rect()));
        done.click();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Done")
                .is_none()
        );
        assert_eq!(harness.state().active, Workspace::Sheets);
        let app = harness.state_mut();
        assert!(
            app.sheets
                .run("cell.get", serde_json::json!({"cell":"A1"}))
                .unwrap()
                .to_string()
                .contains("Keep this cell")
        );
        app.sheets.run("edit.undo", serde_json::json!({})).unwrap();
        assert!(
            !app.sheets
                .run("cell.get", serde_json::json!({"cell":"A1"}))
                .unwrap()
                .to_string()
                .contains("Keep this cell")
        );
    }

    #[test]
    fn phone_font_retains_fallbacks_after_editor_font_replacement() {
        let ctx = egui::Context::default();
        for marker in ["reader-script-fallback", "writer-script-fallback"] {
            let mut definitions = egui::FontDefinitions::default();
            definitions.font_data.insert(
                marker.into(),
                egui::FontData::from_static(include_bytes!(
                    "../../reader/assets/fonts/Inter-Regular.ttf"
                ))
                .into(),
            );
            definitions
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .push(marker.into());
            ctx.set_fonts(definitions);
            for _ in 0..3 {
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    ensure_phone_font(ui.ctx());
                    ui.label("Phone shell");
                });
                output.textures_delta.clear();
            }
            ctx.fonts(|fonts| {
                let definitions = fonts.definitions();
                let family =
                    &definitions.families[&egui::FontFamily::Name("polymath-phone".into())];
                assert!(
                    family
                        .iter()
                        .any(|name| name.starts_with("polymath-phone-fallback-")
                            && name.ends_with(marker)),
                    "{marker} missing from phone family"
                );
                assert!(
                    family
                        .iter()
                        .all(|name| definitions.font_data.contains_key(name))
                );
                assert!(
                    definitions.families[&egui::FontFamily::Proportional]
                        .contains(&marker.to_owned()),
                    "editor font family was changed"
                );
            });
        }
    }

    #[test]
    fn landscape_files_keeps_search_and_first_document_above_navigation() {
        for dark in [false, true] {
            let path = "/synthetic/Long reading document with a detailed descriptive filename.pdf";
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(700.0, 360.0))
                .build_eframe(|cc| {
                    crate::services::install_runtime(&cc.egui_ctx).unwrap();
                    let mut app = Polymath::new(
                        &cc.egui_ctx,
                        #[cfg(target_os = "macos")]
                        Default::default(),
                    );
                    app.enable_mobile(&cc.egui_ctx);
                    app.dark = dark;
                    app.recent = vec![path.into()];
                    app.mobile.sheet = Some(Sheet::Files);
                    app
                });
            harness.run_steps(4);
            // Initial native window restoration runs before the fixture's first input.
            // Reapply the actual device viewport after that one-time handshake.
            harness.set_size(egui::vec2(700.0, 360.0));
            harness.run_steps(4);
            assert_eq!(harness.ctx.content_rect().size(), egui::vec2(700.0, 360.0));
            let open = harness
                .get_by_role_and_label(Role::Button, "Open a file")
                .rect();
            let search = harness.get_by_label("Search files").rect();
            let file = harness
                .get_by_role_and_label(
                    Role::Button,
                    "Long reading document with a detailed descriptive filename.pdf",
                )
                .rect();
            let navigation = harness.get_by_role_and_label(Role::Button, "Files").rect();
            assert!(open.height() >= 48.0 && search.height() >= 48.0);
            assert!(
                search.left() >= open.right() && (search.top() - open.top()).abs() < 2.0,
                "Open and Search must share the compact row: open={open:?}, search={search:?}, file={file:?}, navigation={navigation:?}, viewport={:?}",
                harness.ctx.content_rect()
            );
            assert!(
                file.top() >= search.bottom() && file.bottom() <= navigation.top(),
                "The first file must be fully visible above navigation: {file:?}, {navigation:?}"
            );
            harness.state_mut().mobile.search = "No match".into();
            harness.run_steps(2);
            assert!(harness.query_by_label("No matching files").is_some());
            harness.get_by_role_and_label(Role::Button, "Clear").click();
            harness.run_steps(2);
            assert!(
                harness
                    .get_by_role_and_label(
                        Role::Button,
                        "Long reading document with a detailed descriptive filename.pdf"
                    )
                    .rect()
                    .bottom()
                    <= navigation.top()
            );
        }
    }

    #[test]
    fn tapping_recent_filename_opens_the_file() {
        let path =
            std::env::temp_dir().join(format!("polymath-phone-row-{}.txt", std::process::id()));
        std::fs::write(&path, "A synthetic document for the phone row test.").unwrap();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).unwrap();
                let mut app = Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app.recent = vec![path.to_string_lossy().into_owned()];
                app.mobile.sheet = Some(Sheet::Files);
                app
            });
        harness.run_steps(4);
        let name = path.file_name().unwrap().to_string_lossy();
        let row = harness
            .get_by_role_and_label(Role::Button, name.as_ref())
            .rect();
        // Hit the visible filename, not the icon or empty area of the row.
        let pos = row.min + egui::vec2(72.0, 18.0);
        harness.event(egui::Event::PointerMoved(pos));
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(1);
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(3);
        assert!(harness.state().mobile.sheet.is_none());
        assert_eq!(harness.state().active, Workspace::Reader);
        assert_eq!(
            harness.state().current_reader_path().as_deref(),
            path.to_str()
        );
        drop(harness);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn phone_create_actions_preserve_existing_dirty_documents_and_undo() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(412.0, 850.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
                let mut app = Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app.writer
                    .run("text.insert", serde_json::json!({"text":"Keep this draft"}))
                    .unwrap();
                app.sheets.run("file.new", serde_json::json!({})).unwrap();
                app.sheets
                    .run(
                        "cell.set",
                        serde_json::json!({"cell":"A1","input":"Keep this cell"}),
                    )
                    .unwrap();
                app.slides.run("file.new", serde_json::json!({})).unwrap();
                app.slides.run("slide.new", serde_json::json!({})).unwrap();
                app
            });
        let writer = harness.state().writer.session.document_id();
        let writer_undo = harness.state().writer.session.undo_depth();
        let sheets = harness.state().sheets.session.active_index();
        let slides = harness.state().slides.session.active_index().unwrap();
        let sheet_count = harness.state().sheets.session.documents().len();
        let slide_count = harness.state().slides.session.documents().len();
        for (label, workspace) in [
            ("New document", Workspace::Writer),
            ("New spreadsheet", Workspace::Sheets),
            ("New presentation", Workspace::Slides),
        ] {
            harness.state_mut().next = Some(Workspace::Home);
            harness.run_steps(4);
            let button = harness.get_by_role_and_label(Role::Button, label);
            assert!(harness.ctx.content_rect().contains_rect(button.rect()));
            button.click();
            harness.run_steps(4);
            assert_eq!(harness.state().active, workspace);
        }
        let app = harness.state_mut();
        assert_ne!(app.writer.session.document_id(), writer);
        app.writer.session.activate(writer).unwrap();
        assert_eq!(app.writer.session.word_count(), 3);
        assert_eq!(app.writer.session.undo_depth(), writer_undo);
        assert!(app.writer.session.dirty);
        assert!(app.writer.session.undo());
        assert_eq!(app.writer.session.word_count(), 0);
        assert_eq!(app.sheets.session.documents().len(), sheet_count + 1);
        app.sheets.session.set_active(sheets);
        assert!(app.sheets.session.active().unwrap().is_dirty());
        let value = app
            .sheets
            .run("cell.get", serde_json::json!({"cell":"A1"}))
            .unwrap();
        assert!(value.to_string().contains("Keep this cell"));
        app.sheets.run("edit.undo", serde_json::json!({})).unwrap();
        assert!(
            !app.sheets
                .run("cell.get", serde_json::json!({"cell":"A1"}))
                .unwrap()
                .to_string()
                .contains("Keep this cell")
        );
        assert_eq!(app.slides.session.documents().len(), slide_count + 1);
        app.slides.session.set_active(slides);
        assert!(app.slides.session.active().unwrap().is_dirty());
        let before = app
            .slides
            .run("document.inspect", serde_json::json!({}))
            .unwrap();
        app.slides.run("edit.undo", serde_json::json!({})).unwrap();
        let after = app
            .slides
            .run("document.inspect", serde_json::json!({}))
            .unwrap();
        assert_ne!(before["slides"], after["slides"]);
    }

    #[test]
    fn compact_phone_navigation_keeps_named_targets_in_both_themes() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
                let mut app = Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app
            });
        for dark in [false, true] {
            let ctx = harness.ctx.clone();
            harness.state_mut().set_dark(dark, &ctx);
            harness.run_steps(4);
            for label in [
                "Home",
                "Files",
                "Workspaces",
                "Settings",
                "Workspace actions",
            ] {
                let button = harness.get_by_role_and_label(Role::Button, label);
                assert!(button.rect().width() >= 48.0 && button.rect().height() >= 48.0);
                assert!(
                    harness.ctx.content_rect().contains_rect(button.rect()),
                    "{label} clipped"
                );
            }
            harness
                .get_by_role_and_label(Role::Button, "Settings")
                .click();
            harness.run_steps(3);
            for label in ["Light", "Dark", "Done"] {
                let button = harness.get_by_role_and_label(Role::Button, label);
                assert!(harness.ctx.content_rect().contains_rect(button.rect()));
            }
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
            assert!(harness.state().mobile.sheet.is_none());
        }
    }

    #[test]
    fn escape_dismisses_phone_sheets_and_writer_tools_before_the_editor() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(412.0, 850.0))
            .build_eframe(|cc| {
                crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
                let mut app = Polymath::new(
                    &cc.egui_ctx,
                    #[cfg(target_os = "macos")]
                    Default::default(),
                );
                app.enable_mobile(&cc.egui_ctx);
                app
            });
        for sheet in [Sheet::Workspaces, Sheet::Files, Sheet::Settings] {
            harness.state_mut().mobile.sheet = Some(sheet);
            harness.run_steps(4);
            harness.get_by_role_and_label(Role::Button, "Done");
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
            assert!(
                harness.state().mobile.sheet.is_none(),
                "Escape did not close the phone sheet"
            );
            assert_eq!(harness.state().active, Workspace::Home);
        }
        harness.state_mut().next = Some(Workspace::Writer);
        harness.run_steps(5);
        harness.get_by_role_and_label(Role::Button, "Tools").click();
        harness.run_steps(3);
        harness.get_by_role_and_label(Role::Button, "Done");
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Done")
                .is_none()
        );
        assert_eq!(harness.state().active, Workspace::Writer);
    }
}
