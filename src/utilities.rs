//! Shared native utilities. Inputs stay in memory until explicitly exported.
use crate::{Workspace, ui_kit};
use egui::{RichText, vec2};
use polymath_local_tools::{self as core, FieldKind, Output, Parameters, Tool};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, path::Path, sync::mpsc};

const MAX_SESSIONS: usize = 8;
const PREVIEW_BYTES: usize = 16 * 1024;

#[path = "utilities_clipboard.rs"]
mod clipboard;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    favorites: Vec<String>,
    recent: Vec<String>,
}

#[derive(Default)]
struct Session {
    input: String,
    parameters: Parameters,
    output: Option<Output>,
    error: Option<String>,
    note: Option<String>,
    revision: u64,
    unsaved: bool,
    confirm_clear: bool,
    confirm_import: bool,
}

impl Session {
    fn has_input_work(&self, tool: &Tool) -> bool {
        !self.input.is_empty()
            || tool.fields.iter().any(|field| {
                self.parameters
                    .get(field.key)
                    .is_some_and(|value| value != field.default)
            })
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.output = None;
        self.error = None;
        self.note = None;
        self.unsaved = true;
    }
}

enum Event {
    Output(Output),
    Imported(String),
    Saved,
    Copied(bool),
}

struct Job {
    tool: &'static str,
    revision: u64,
    receiver: mpsc::Receiver<Result<Option<Event>, String>>,
}

#[derive(Default)]
pub(crate) struct Utilities {
    pub preferences: Preferences,
    preferences_changed: bool,
    query: String,
    category: String,
    favorites_only: bool,
    selected: Option<&'static str>,
    sessions: BTreeMap<&'static str, Session>,
    job: Option<Job>,
    notice: Option<String>,
    focus_search: bool,
}

impl Utilities {
    pub fn restore_preferences(&mut self, mut preferences: Preferences) {
        preferences.favorites.retain(|id| core::find(id).is_some());
        preferences.favorites.sort();
        preferences.favorites.dedup();
        preferences.recent.retain(|id| core::find(id).is_some());
        preferences.recent.truncate(12);
        self.preferences = preferences;
    }

    pub fn take_preferences_changed(&mut self) -> bool {
        std::mem::take(&mut self.preferences_changed)
    }

    pub fn has_unsaved_work(&self) -> bool {
        self.job.is_some() || self.sessions.values().any(|session| session.unsaved)
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn back(&mut self) -> bool {
        self.selected.take().is_some()
    }

    pub fn select(&mut self, id: &str) -> Result<(), String> {
        let tool = core::find(id).ok_or_else(|| "Unknown utility.".to_owned())?;
        if !self.sessions.contains_key(tool.id) {
            if self.sessions.len() >= MAX_SESSIONS {
                let removable = self.sessions.iter().find_map(|(&id, session)| {
                    (!session.unsaved && self.job.as_ref().is_none_or(|job| job.tool != id))
                        .then_some(id)
                });
                if let Some(id) = removable {
                    self.sessions.remove(id);
                } else {
                    return Err("Eight tools contain work. Save the results you need, then choose Reset tool → Clear tool on an earlier tool before opening another.".into());
                }
            }
            self.sessions.insert(tool.id, Self::new_session(tool));
        }
        self.selected = Some(tool.id);
        self.preferences.recent.retain(|id| id != tool.id);
        self.preferences.recent.insert(0, tool.id.into());
        self.preferences.recent.truncate(12);
        self.preferences_changed = true;
        self.notice = None;
        Ok(())
    }

    fn new_session(tool: &Tool) -> Session {
        Session {
            parameters: tool
                .fields
                .iter()
                .map(|field| (field.key.into(), field.default.into()))
                .collect(),
            ..Default::default()
        }
    }

    pub fn set_input(&mut self, input: String, parameters: Parameters) -> Result<(), String> {
        let tool = self
            .selected
            .and_then(core::find)
            .ok_or("Choose a utility first.")?;
        if parameters
            .keys()
            .any(|key| !tool.fields.iter().any(|field| field.key == key))
        {
            return Err("This utility does not recognize one of the supplied options.".into());
        }
        for field in tool.fields {
            let limit = if matches!(field.kind, FieldKind::Multiline) {
                PREVIEW_BYTES
            } else {
                4096
            };
            if parameters
                .get(field.key)
                .is_some_and(|value| value.len() > limit)
            {
                return Err(format!("{} must fit within {limit} bytes.", field.label));
            }
        }
        let session = self
            .selected
            .and_then(|id| self.sessions.get_mut(id))
            .ok_or_else(|| "Choose a utility first.".to_owned())?;
        let mut merged = session.parameters.clone();
        for (key, value) in parameters {
            merged.insert(key, value);
        }
        if merged
            .values()
            .fold(input.len(), |size, value| size.saturating_add(value.len()))
            > core::MAX_INPUT_BYTES
        {
            return Err("Input and options must fit within 1 MiB.".into());
        }
        session.input = input;
        session.parameters = merged;
        session.changed();
        Ok(())
    }

    pub fn current_input(&self) -> &str {
        self.selected
            .and_then(|id| self.sessions.get(id))
            .map_or("", |session| session.input.as_str())
    }

    pub fn inspect(&self) -> serde_json::Value {
        let session = self.selected.and_then(|id| self.sessions.get(id));
        serde_json::json!({
            "selected": self.selected,
            "running": self.job.is_some(),
            "tool_count": core::tools().count(),
            "output": session.and_then(|s| s.output.as_ref()).map(|o| &o.text),
            "extension": session.and_then(|s| s.output.as_ref()).map(|o| o.extension),
            "error": session.and_then(|s| s.error.as_ref()),
            "unsaved": self.has_unsaved_work()
        })
    }

    fn spawn(
        &mut self,
        ctx: &egui::Context,
        tool: &'static str,
        work: impl FnOnce() -> Result<Option<Event>, String> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        let Some(session) = self.sessions.get_mut(tool) else {
            return;
        };
        session.error = None;
        session.note = None;
        let revision = session.revision;
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Polymath utility".into())
            .spawn(move || {
                let _ = sender.send(work());
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.job = Some(Job {
                    tool,
                    revision,
                    receiver,
                })
            }
            Err(error) => session.error = Some(format!("Could not start this operation: {error}")),
        }
    }

    pub fn start(&mut self, ctx: &egui::Context) {
        let Some(id) = self.selected else { return };
        let Some(session) = self.sessions.get(id) else {
            return;
        };
        let input = session.input.clone();
        let parameters = session.parameters.clone();
        self.spawn(ctx, id, move || {
            core::run(id, &input, &parameters)
                .map(Event::Output)
                .map(Some)
        });
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("The operation stopped before producing a result.".into())
            }
        };
        let id = job.tool;
        let revision = job.revision;
        self.job = None;
        if let Some(session) = self.sessions.get_mut(id)
            && session.revision == revision
        {
            match result {
                Ok(Some(Event::Output(output))) => {
                    session.output = Some(output);
                    session.unsaved = true;
                }
                Ok(Some(Event::Imported(text))) => {
                    if fits_input(session, &text) {
                        session.input = text;
                        session.changed();
                        session.note =
                            Some("Imported locally. The source file is unchanged.".into());
                    } else {
                        session.error = Some(
                            "Input and options must fit within 1 MiB. Existing input was kept."
                                .into(),
                        );
                    }
                }
                Ok(Some(Event::Saved)) => {
                    session.unsaved =
                        core::find(id).is_some_and(|tool| session.has_input_work(tool));
                    session.note = Some("Result saved.".into());
                }
                Ok(Some(Event::Copied(complete))) => {
                    if complete {
                        session.unsaved =
                            core::find(id).is_some_and(|tool| session.has_input_work(tool));
                    }
                    session.note = Some("Copied. Clipboard-history exclusion requested.".into());
                }
                Ok(None) => {}
                Err(error) => session.error = Some(error),
            }
        }
        ctx.request_repaint();
    }

    fn import(&mut self, ctx: &egui::Context, frame: &eframe::Frame, id: &'static str) {
        #[cfg(target_os = "android")]
        {
            let _ = frame;
            self.spawn(ctx, id, android_import);
        }
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Import utility input");
            self.spawn(ctx, id, move || {
                let Some(file) = pollster::block_on(dialog.pick_file()) else {
                    return Ok(None);
                };
                read_input(file.path()).map(Event::Imported).map(Some)
            });
        }
    }

    fn export(&mut self, ctx: &egui::Context, frame: &eframe::Frame, id: &'static str) {
        let Some(output) = self.sessions.get(id).and_then(|s| s.output.clone()) else {
            return;
        };
        #[cfg(target_os = "android")]
        {
            let _ = frame;
            self.spawn(ctx, id, move || android_export(id, &output));
        }
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Save utility result")
                .set_file_name(format!("{id}.{}", output.extension))
                .add_filter("Result", &[output.extension]);
            self.spawn(ctx, id, move || {
                let Some(file) = pollster::block_on(dialog.save_file()) else {
                    return Ok(None);
                };
                let path = file
                    .path()
                    .to_str()
                    .ok_or("Choose a destination with a Unicode filename.")?;
                lightcraft_engine::export::write_file(path, output.text.as_bytes())?;
                Ok(Some(Event::Saved))
            });
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        if !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some())
        {
            if ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
                self.back();
                self.focus_search = true;
            }
            if !self.is_busy()
                && ui.input_mut(|input| {
                    input.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)
                })
            {
                self.start(ui.ctx());
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(colors.canvas).inner_margin(0))
            .show(ui, |ui| {
                *ui.visuals_mut() = ui_kit::host_visuals(dark);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.spacing_mut().interact_size.y = if mobile { 48.0 } else { 34.0 };
                if mobile {
                    polymath_mobile_ui::apply_scroll_style(ui);
                }
                let compact = mobile || ui.available_width() < 720.0;
                if compact {
                    if self.selected.is_some() {
                        self.tool_ui(ui, frame, dark, mobile, true);
                    } else {
                        self.catalogue_ui(ui, dark, mobile);
                    }
                } else {
                    egui::Panel::left("utilities-catalogue")
                        .exact_size(268.0)
                        .frame(egui::Frame::new().fill(colors.surface).inner_margin(16))
                        .show_inside(ui, |ui| self.catalogue_ui(ui, dark, false));
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().inner_margin(20).fill(colors.canvas))
                        .show_inside(ui, |ui| self.tool_ui(ui, frame, dark, false, false));
                }
            });
    }

    fn catalogue_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        // Phone keyboards and short windows must not trap the results beneath a fixed header.
        let scroll_all =
            mobile || ui.ctx().content_rect().width() < 720.0 || ui.available_height() < 360.0;
        if scroll_all {
            egui::ScrollArea::vertical()
                .id_salt("utility-catalogue-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| self.catalogue_contents(ui, dark, mobile, true));
        } else {
            self.catalogue_contents(ui, dark, mobile, false);
        }
    }

    fn catalogue_contents(
        &mut self,
        ui: &mut egui::Ui,
        dark: bool,
        mobile: bool,
        scroll_all: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        let margin = if mobile { 16 } else { 0 };
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Find a tool");
            ui.label(
                RichText::new(format!("{} tools · works offline", core::tools().count()))
                    .color(colors.muted),
            );
            let label = ui.label("Search tools");
            let search = ui
                .add_sized(
                    [ui.available_width(), if mobile { 48.0 } else { 36.0 }],
                    egui::TextEdit::singleline(&mut self.query)
                        .id_salt("utility-search")
                        .hint_text("Name, task or format")
                        .char_limit(200),
                )
                .labelled_by(label.id);
            if std::mem::take(&mut self.focus_search) {
                search.request_focus();
            }
            let mut categories: Vec<_> = core::tools().map(|tool| tool.category).collect();
            categories.sort_unstable();
            categories.dedup();
            let category_label = ui.label("Category");
            egui::ComboBox::from_id_salt("utility-category")
                .width(ui.available_width())
                .selected_text(if self.category.is_empty() {
                    "All categories"
                } else {
                    &self.category
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.category, String::new(), "All categories");
                    for category in categories {
                        ui.selectable_value(&mut self.category, category.into(), category);
                    }
                })
                .response
                .labelled_by(category_label.id);
            ui.checkbox(&mut self.favorites_only, "Favorites only");
            if let Some(notice) = &self.notice {
                ui.colored_label(ui.visuals().error_fg_color, notice);
            }
            ui.add_space(4.0);
            let query = self.query.to_lowercase();
            let mut tools: Vec<_> = core::tools()
                .filter(|tool| {
                    (self.category.is_empty() || self.category == tool.category)
                        && (!self.favorites_only
                            || self.preferences.favorites.iter().any(|id| id == tool.id))
                        && (query.is_empty()
                            || format!("{} {} {}", tool.name, tool.id, tool.description)
                                .to_lowercase()
                                .contains(&query))
                })
                .collect();
            tools.sort_by_key(|tool| (tool.category, tool.name));
            let mut chosen = None;
            let show_list = |ui: &mut egui::Ui| {
                if tools.is_empty() {
                    ui.label(if self.favorites_only {
                        "No matching favorites. Open a tool and choose Add favorite."
                    } else {
                        "No matching tools. Try a shorter search or another category."
                    });
                }
                let mut category = "";
                for tool in tools {
                    if tool.category != category {
                        category = tool.category;
                        ui.add_space(12.0);
                        ui.label(RichText::new(category).strong().color(colors.muted));
                    }
                    ui.push_id(tool.id, |ui| {
                        let button = egui::Button::new(tool.name)
                            .wrap()
                            .selected(self.selected == Some(tool.id))
                            .frame(self.selected == Some(tool.id));
                        if ui
                            .add_sized(
                                [ui.available_width(), if mobile { 48.0 } else { 36.0 }],
                                button,
                            )
                            .on_hover_text(tool.description)
                            .clicked()
                        {
                            chosen = Some(tool.id);
                        }
                    });
                }
            };
            if scroll_all {
                show_list(ui);
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("utility-list")
                    .auto_shrink([false, false])
                    .show(ui, show_list);
            }
            if let Some(id) = chosen
                && let Err(error) = self.select(id)
            {
                self.notice = Some(error);
            }
        });
    }

    fn tool_ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        dark: bool,
        mobile: bool,
        compact: bool,
    ) {
        let colors = ui_kit::chrome(dark);
        let Some(tool) = self.selected.and_then(core::find) else {
            ui.add_space(24.0);
            ui.heading("Choose a tool");
            ui.label("Format data, work with text or calculate a result. Search or browse the tools on the left.");
            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "Your input stays on this device. Copy or save results when you need them.",
                )
                .color(colors.muted),
            );
            for id in self.preferences.recent.clone().iter().take(5) {
                if let Some(tool) = core::find(id)
                    && ui.button(tool.name).clicked()
                {
                    let _ = self.select(tool.id);
                }
            }
            return;
        };
        let busy = self.job.is_some();
        let mut run = false;
        let mut import = false;
        let mut export = false;
        let mut secure_copy = None;
        let margin = if compact { 16 } else { 0 };
        egui::ScrollArea::vertical().id_salt(("utility-form", tool.id)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if compact && ui.add_sized([110.0, 48.0], egui::Button::new("All utilities")).clicked() {
                    self.back();
                }
                ui.heading(tool.name);
                ui.label(RichText::new(tool.description).color(colors.muted));
                ui.add_space(4.0);
                let favorite = self.preferences.favorites.iter().any(|id| id == tool.id);
                if ui.button(if favorite { "Remove favorite" } else { "Add favorite" }).clicked() {
                    if favorite { self.preferences.favorites.retain(|id| id != tool.id); }
                    else { self.preferences.favorites.push(tool.id.into()); }
                    self.preferences_changed = true;
                }
                ui.add_space(12.0);
                let Some(session) = self.sessions.get_mut(tool.id) else { return };
                ui.add_enabled_ui(!busy, |ui| {
                    if !tool.input_label.is_empty() {
                        let label = ui.label(RichText::new(tool.input_label).strong());
                        egui::ScrollArea::vertical().id_salt((tool.id, "input-scroll")).max_height(220.0).show(ui, |ui| {
                            if session.input.len() > PREVIEW_BYTES {
                                let mut excerpt = preview(&session.input);
                                ui.add(egui::TextEdit::multiline(&mut excerpt).id_salt((tool.id, "input-preview"))
                                    .font(egui::TextStyle::Monospace).desired_rows(5).desired_width(f32::INFINITY))
                                    .labelled_by(label.id);
                                ui.label("Showing the first 16 KiB. The full input will be processed. Use Reset tool to replace it.");
                            } else {
                                let previous = session.input.clone();
                                let mut buffer = BoundedText { text: &mut session.input, limit: PREVIEW_BYTES, rejected: false };
                                let response = ui.add(egui::TextEdit::multiline(&mut buffer)
                                    .id_salt((tool.id, "input")).hint_text(tool.input_hint)
                                    .font(egui::TextStyle::Monospace).desired_rows(if mobile { 5 } else { 7 })
                                    .desired_width(f32::INFINITY));
                                response.clone().labelled_by(label.id);
                                if buffer.rejected {
                                    session.input = previous;
                                    session.error = Some("The editor accepts 16 KiB. Use Import text file for larger input, up to 1 MiB. Your previous input was kept.".into());
                                } else if response.changed() { session.changed(); }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Import text file").clicked() {
                                if session.unsaved { session.confirm_import = true; }
                                else { import = true; }
                            }
                            ui.label(RichText::new(format!("{} bytes", session.input.len())).small().color(colors.muted));
                        });
                    }
                    if session.confirm_import {
                        ui.label("Replace this tool's current input and result with a file? Options will be kept.");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Keep current input").clicked() { session.confirm_import = false; }
                            if ui.button("Choose replacement file").clicked() {
                                session.confirm_import = false;
                                import = true;
                            }
                        });
                    }
                    if ui.button("Reset tool").clicked() { session.confirm_clear = true; }
                    for field in tool.fields {
                        ui.add_space(4.0);
                        let label = ui.label(field.label);
                        let value = session.parameters.entry(field.key.into()).or_insert_with(|| field.default.into());
                        let previous = value.clone();
                        let mut buffer = BoundedText { text: value, limit: if matches!(field.kind, FieldKind::Multiline) { PREVIEW_BYTES } else { 4096 }, rejected: false };
                        let changed = match field.kind {
                            FieldKind::Choice(choices) => {
                                egui::ComboBox::from_id_salt((tool.id, field.key)).width(ui.available_width().min(420.0))
                                    .selected_text(buffer.text.as_str()).show_ui(ui, |ui| {
                                        for choice in choices { ui.selectable_value(buffer.text, (*choice).into(), *choice); }
                                    }).response.labelled_by(label.id);
                                previous != *buffer.text
                            }
                            FieldKind::Multiline => {
                                let response = ui.add(egui::TextEdit::multiline(&mut buffer).id_salt((tool.id, field.key))
                                    .desired_rows(3).desired_width(f32::INFINITY));
                                let changed = response.changed(); response.labelled_by(label.id); changed
                            }
                            FieldKind::Text | FieldKind::Number | FieldKind::Secret => {
                                let response = ui.add_sized([ui.available_width().min(420.0), if mobile { 48.0 } else { 34.0 }], egui::TextEdit::singleline(&mut buffer).id_salt((tool.id, field.key))
                                    .password(matches!(field.kind, FieldKind::Secret))
                                    .desired_width(ui.available_width().min(420.0)));
                                let changed = response.changed(); response.labelled_by(label.id); changed
                            }
                        };
                        if buffer.rejected {
                            *buffer.text = previous;
                            session.error = Some(format!("{} is too large for this field. The previous value was kept.", field.label));
                        } else if changed { session.changed(); }
                    }
                    if session.confirm_clear {
                        ui.label("Clear this tool's input, options and result?");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Keep work").clicked() { session.confirm_clear = false; }
                            if ui.button("Clear tool").clicked() { *session = Self::new_session(tool); }
                        });
                    }
                    ui.add_space(12.0);
                    run = action_button(ui, "Run tool", dark, mobile).clicked();
                });
                if busy { ui.label("Working locally…"); }
                if let Some(error) = &session.error {
                    ui.colored_label(ui.visuals().error_fg_color, preview(error));
                    if error.len() > PREVIEW_BYTES { ui.label("Error message shortened to keep the interface responsive."); }
                }
                if let Some(note) = &session.note { ui.label(RichText::new(note).color(colors.muted)); }
                ui.add_space(16.0);
                ui.separator();
                let result_label = ui.label(RichText::new("Result").strong());
                if let Some(output) = &session.output {
                    let retain_input = session.has_input_work(tool);
                    let can_reuse_input = fits_input(session, &output.text);
                    let mut text = preview(&output.text);
                    egui::ScrollArea::vertical().id_salt((tool.id, "output-scroll")).min_scrolled_height(160.0).max_height(340.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut text).id_salt((tool.id, "output"))
                            .font(egui::TextStyle::Monospace).desired_rows(6).desired_width(f32::INFINITY))
                            .labelled_by(result_label.id);
                    });
                    if output.text.len() > PREVIEW_BYTES {
                        ui.label("Showing the first 16 KiB. Copy result and Save result include the complete output.");
                    }
                    let mut use_input = false;
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Copy result").clicked() {
                                if tool.category == "Security" {
                                    secure_copy = Some((output.text.clone(), true));
                                } else {
                                    ui.ctx().copy_text(output.text.clone());
                                    session.unsaved = retain_input;
                                    session.note = Some("Result copied.".into());
                                }
                            }
                            export = ui.button("Save result").clicked();
                            if !tool.input_label.is_empty() && can_reuse_input {
                                use_input = ui.button("Use as input").clicked();
                            }
                        });
                    });
                    if use_input { session.input = output.text.clone(); session.changed(); }
                } else {
                    ui.label(RichText::new("Run the tool to see a selectable result here.").color(colors.muted));
                }
                ui.add_space(12.0);
                ui.label(RichText::new("Inputs are kept in memory for this session. Copy or save results before closing.").small().color(colors.muted));
            });
        });
        // Keyboard selection copy/cut must use the same sensitive route as the button.
        if tool.category == "Security" {
            ui.ctx().output_mut(|output| {
                output.commands.retain(|command| {
                    if let egui::OutputCommand::CopyText(text) = command {
                        secure_copy = Some((text.clone(), false));
                        false
                    } else {
                        true
                    }
                });
            });
        }
        if let Some((text, complete)) = secure_copy {
            if busy {
                if let Some(session) = self.sessions.get_mut(tool.id) {
                    session.note = Some("Wait for the current operation before copying.".into());
                }
            } else {
                self.spawn(ui.ctx(), tool.id, move || {
                    #[cfg(not(test))]
                    clipboard::copy_sensitive(text)?;
                    #[cfg(test)]
                    let _ = text;
                    Ok(Some(Event::Copied(complete)))
                });
            }
        }
        if run {
            self.start(ui.ctx());
        }
        if import {
            self.import(ui.ctx(), frame, tool.id);
        }
        if export {
            self.export(ui.ctx(), frame, tool.id);
        }
    }
}

fn action_button(ui: &mut egui::Ui, label: &str, dark: bool, mobile: bool) -> egui::Response {
    if mobile {
        let accent = Workspace::Utilities.accent(dark);
        ui.add_sized(
            [ui.available_width().min(300.0), 48.0],
            egui::Button::new(RichText::new(label).color(if dark {
                egui::Color32::from_gray(22)
            } else {
                egui::Color32::WHITE
            }))
            .fill(accent)
            .corner_radius(8),
        )
    } else {
        egui_shadcn::Button::new(label).show(ui, &ui_kit::theme(dark, Workspace::Utilities))
    }
}

fn read_input(path: &Path) -> Result<String, String> {
    // Reject special files before open: opening a named pipe can otherwise wait
    // indefinitely. Recheck the opened handle below before reading its content.
    let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("Choose a regular text file.".into());
    }
    if metadata.len() > core::MAX_INPUT_BYTES as u64 {
        return Err("Choose a text file no larger than 1 MiB.".into());
    }
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    if !file
        .metadata()
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("Choose a regular text file.".into());
    }
    let mut bytes = Vec::new();
    file.take(core::MAX_INPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > core::MAX_INPUT_BYTES {
        return Err("Choose a text file no larger than 1 MiB.".into());
    }
    String::from_utf8(bytes)
        .map(|text| text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned())
        .map_err(|_| "This file is not UTF-8 text. Export it as UTF-8 before importing.".into())
}

fn preview(text: &str) -> &str {
    let mut end = text.len().min(PREVIEW_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn fits_input(session: &Session, text: &str) -> bool {
    session
        .parameters
        .values()
        .fold(text.len(), |size, value| size.saturating_add(value.len()))
        <= core::MAX_INPUT_BYTES
}

// Reject an oversized insertion whole; never silently truncate data or secrets.
// The caller restores the pre-edit value if egui deleted a selection first.
struct BoundedText<'a> {
    text: &'a mut String,
    limit: usize,
    rejected: bool,
}

impl egui::TextBuffer for BoundedText<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<BoundedText<'static>>()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text
    }
    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        if self.text.len().saturating_add(text.len()) > self.limit {
            self.rejected = true;
            0
        } else {
            egui::TextBuffer::insert_text(self.text, text, index)
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.text, range);
    }
}

#[cfg(test)]
#[path = "utilities_tests.rs"]
mod ui_tests;

#[cfg(target_os = "android")]
fn android_import() -> Result<Option<Event>, String> {
    let reply = polymath_android_platform::request("utility.import", serde_json::json!({}))?;
    let Some(path) = reply
        .as_array()
        .and_then(|paths| paths.first())
        .and_then(serde_json::Value::as_str)
    else {
        return Ok(None);
    };
    let path = std::path::PathBuf::from(path);
    let root = polymath_android_platform::files_dir().ok_or("Android storage is unavailable")?;
    let expected = root.join("utility-inputs");
    // Only delete files created by this bounded import operation.
    if path.parent() != Some(expected.as_path()) || path.extension().is_none_or(|ext| ext != "utf8")
    {
        return Err("Android returned an unexpected temporary input path.".into());
    }
    let result = read_input(&path).map(Event::Imported).map(Some);
    let _ = std::fs::remove_file(&path);
    result
}

#[cfg(target_os = "android")]
fn android_export(id: &str, output: &Output) -> Result<Option<Event>, String> {
    let root = polymath_android_platform::files_dir().ok_or("Android storage is unavailable")?;
    let mut random = [0_u8; 8];
    getrandom::fill(&mut random).map_err(|error| error.to_string())?;
    let suffix: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = root.join("utility-exports").join(suffix);
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join(format!("{id}.{}", output.extension));
    let result = (|| {
        std::fs::write(&path, output.text.as_bytes()).map_err(|error| error.to_string())?;
        let mime = match output.extension {
            "json" => "application/json",
            "csv" => "text/csv",
            "html" => "text/html",
            "svg" => "image/svg+xml",
            _ => "text/plain",
        };
        let reply = polymath_android_platform::request(
            "export",
            serde_json::json!({
                "path": path, "mime": mime,
            }),
        )?;
        Ok((reply.as_bool() == Some(true)).then_some(Event::Saved))
    })();
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&directory);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_tools_preserves_unsaved_input_without_persisting_it() {
        let ids: Vec<_> = core::tools().take(2).map(|t| t.id).collect();
        let mut state = Utilities::default();
        state.select(ids[0]).unwrap();
        state
            .set_input("private scratch text".into(), Parameters::new())
            .unwrap();
        state.select(ids[1]).unwrap();
        state.back();
        state.select(ids[0]).unwrap();
        assert_eq!(state.sessions[ids[0]].input, "private scratch text");
        assert!(state.has_unsaved_work());
        assert!(
            !serde_json::to_string(&state.preferences)
                .unwrap()
                .contains("private scratch")
        );
    }

    #[test]
    fn session_limit_never_evicts_unsaved_work() {
        let ids: Vec<_> = core::tools().take(MAX_SESSIONS + 1).map(|t| t.id).collect();
        let mut state = Utilities::default();
        for id in &ids[..MAX_SESSIONS] {
            state.select(id).unwrap();
            state.set_input(id.to_string(), Parameters::new()).unwrap();
        }
        assert!(state.select(ids[MAX_SESSIONS]).is_err());
        assert_eq!(state.sessions.len(), MAX_SESSIONS);
        for id in &ids[..MAX_SESSIONS] {
            assert_eq!(&state.sessions[id].input, id);
        }
    }
}
