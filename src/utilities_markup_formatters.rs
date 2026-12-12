//! Source-only HTML/CSS/YAML/SQL workbench. File access and background jobs belong to the host.
use super::{BoundedText, RunRequest, Session, form_style, input_outline};
use egui::vec2;
use polymath_local_tools::{self as core, Output, Parameters, Tool, parameter};
use std::collections::BTreeMap;

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "html-formatter"
            | "html-minifier"
            | "css-formatter"
            | "css-minifier"
            | "yaml-formatter"
            | "yaml-json"
            | "sql-formatter"
            | "sql-minifier"
    )
}

pub(super) fn source_kind(parameters: &Parameters) -> &str {
    if parameters.contains_key("operation") {
        if parameter(parameters, "operation", "Format YAML") == "JSON to YAML" {
            "JSON"
        } else {
            "YAML"
        }
    } else if parameters.contains_key("dialect") {
        "SQL"
    } else {
        parameter(parameters, "language", "HTML")
    }
}

pub(super) type Actions = super::WorkbenchActions;

#[derive(Clone)]
struct ResultData {
    output: Output,
    notes: Vec<String>,
    source_bytes: usize,
    current: bool,
    minify: bool,
}

#[derive(Clone, Default)]
struct Draft {
    input: String,
    parameters: Parameters,
    result: Option<ResultData>,
}

#[derive(Default)]
pub(super) struct State {
    language: String,
    drafts: BTreeMap<String, Draft>,
    result: Option<ResultData>,
    confirm_clear_source: bool,
    pending_minify: bool,
    default_mode: String,
    default_operation: String,
}

impl State {
    pub(super) fn initialize(&mut self, parameters: &Parameters) {
        if self.language.is_empty() {
            self.language = source_kind(parameters).into();
        }
        if self.default_mode.is_empty() {
            self.default_mode = parameter(parameters, "mode", "Beautify").into();
            self.default_operation = parameter(parameters, "operation", "").into();
        }
    }

    /// Capture before a host import/API replacement; never infer the old input afterwards.
    pub(super) fn remember_current(&mut self, input: &str, parameters: &Parameters) {
        self.initialize(parameters);
        let language = source_kind(parameters);
        self.language = language.into();
        self.drafts.insert(
            language.into(),
            Draft {
                input: input.into(),
                parameters: parameters.clone(),
                result: self.result.clone(),
            },
        );
    }

    /// Call after a successful atomic host replacement. Explicit API input wins over caches.
    pub(super) fn accept_external_input(&mut self, input: &str, parameters: &Parameters) {
        let language = source_kind(parameters);
        if self.language != language {
            self.result = self
                .drafts
                .get(language)
                .and_then(|draft| draft.result.clone());
        }
        self.language = language.into();
        self.input_changed();
        self.remember_current(input, parameters);
    }

    pub(super) fn input_changed(&mut self) {
        if let Some(result) = &mut self.result {
            result.current = false;
        }
        self.confirm_clear_source = false;
    }

    pub(super) fn begin_request(&mut self, request: &RunRequest) {
        self.language = source_kind(&request.parameters).into();
        self.pending_minify = parameter(&request.parameters, "mode", "Beautify") == "Minify";
        self.input_changed();
    }

    pub(super) fn accept_output(
        &mut self,
        output: &Output,
        notes: Vec<String>,
        source_bytes: usize,
    ) {
        self.result = Some(ResultData {
            output: output.clone(),
            notes,
            source_bytes,
            current: true,
            minify: self.pending_minify,
        });
    }

    /// Hidden language buffers still count as work after exporting the active language.
    pub(super) fn has_draft_work(&self) -> bool {
        self.drafts.iter().any(|(language, draft)| {
            language != &self.language
                && (!draft.input.is_empty()
                    || draft.result.is_some()
                    || parameter(&draft.parameters, "mode", "Beautify") != self.default_mode
                    || parameter(&draft.parameters, "indent", "2") != "2"
                    || parameter(&draft.parameters, "comments", "Preserve") != "Preserve"
                    || parameter(&draft.parameters, "operation", "") != self.default_operation
                    || parameter(&draft.parameters, "sort_keys", "false") != "false")
        })
    }

    pub(super) fn switch_operation(&mut self, session: &mut Session, operation: &str) {
        let kind = if operation == "JSON to YAML" {
            "JSON"
        } else {
            "YAML"
        };
        if kind == source_kind(&session.parameters) {
            session
                .parameters
                .insert("operation".into(), operation.into());
            session.changed();
            self.input_changed();
            return;
        }
        self.remember_current(&session.input, &session.parameters);
        let mut draft = self.drafts.get(kind).cloned().unwrap_or_else(|| Draft {
            parameters: session.parameters.clone(),
            ..Default::default()
        });
        let operation_changed =
            parameter(&draft.parameters, "operation", "Format YAML") != operation;
        draft
            .parameters
            .insert("operation".into(), operation.into());
        session.input = draft.input;
        session.parameters = draft.parameters;
        session.changed();
        self.language = kind.into();
        self.result = draft.result;
        if operation_changed {
            self.input_changed();
        }
        session.output = self
            .result
            .as_ref()
            .filter(|r| r.current)
            .map(|r| r.output.clone());
        self.confirm_clear_source = false;
    }

    fn switch_language(&mut self, session: &mut Session, language: &str) {
        self.remember_current(&session.input, &session.parameters);
        let draft = self.drafts.get(language).cloned().unwrap_or_else(|| {
            let mut parameters = session.parameters.clone();
            parameters.insert("language".into(), language.into());
            Draft {
                parameters,
                ..Default::default()
            }
        });
        session.input = draft.input;
        session.parameters = draft.parameters;
        session
            .parameters
            .insert("language".into(), language.into());
        session.changed();
        self.language = language.into();
        self.result = draft.result;
        // A cached result is current only for this restored draft and its saved options.
        session.output = self
            .result
            .as_ref()
            .filter(|r| r.current)
            .map(|r| r.output.clone());
        self.confirm_clear_source = false;
    }
}

fn height(mobile: bool) -> f32 {
    if mobile { 48.0 } else { 36.0 }
}

fn choice(ui: &mut egui::Ui, label: &str, selected: bool, dark: bool, mobile: bool) -> bool {
    let colors = crate::ui_kit::chrome(dark);
    let accent = crate::Workspace::Utilities.accent(dark);
    let response = ui.add(
        egui::Button::new(egui::RichText::new(label).color(if selected {
            accent
        } else {
            colors.ink
        }))
        .selected(selected)
        .fill(if selected {
            colors.hover
        } else {
            colors.surface
        })
        .stroke(egui::Stroke::new(
            1.0,
            if selected { accent } else { colors.muted },
        ))
        .min_size(vec2(0.0, height(mobile))),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            6,
            egui::Stroke::new(2.0, accent),
            egui::StrokeKind::Inside,
        );
    }
    response.clicked()
}

fn option_row(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    values: &[(&str, &str)],
    dark: bool,
    mobile: bool,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(form_style::weighted(ui, label, 12.0, true));
        for (value, title) in values {
            let selected = parameter(parameters, key, values[0].0) == *value;
            if choice(ui, title, selected, dark, mobile) && !selected {
                parameters.insert(key.into(), (*value).into());
                changed = true;
            }
        }
    });
    changed
}

fn primary(ui: &mut egui::Ui, title: &str, dark: bool, mobile: bool) -> egui::Response {
    let text =
        form_style::weighted(ui, title, if mobile { 14.0 } else { 12.0 }, true).color(if dark {
            egui::Color32::from_gray(15)
        } else {
            egui::Color32::WHITE
        });
    let response = ui.add(
        egui::Button::new(text)
            .fill(crate::Workspace::Utilities.accent(dark))
            .corner_radius(8)
            .min_size(vec2(0.0, height(mobile))),
    );
    input_outline(ui, &response, dark);
    response
}

pub(super) fn run_label(parameters: &Parameters) -> String {
    if parameters.contains_key("operation") {
        return match parameter(parameters, "operation", "Format YAML") {
            "YAML to JSON" => "Convert to JSON",
            "JSON to YAML" => "Convert to YAML",
            _ => "Format YAML",
        }
        .into();
    }
    if parameters.contains_key("dialect") {
        return if parameter(parameters, "mode", "Format") == "Minify" {
            "Minify SQL"
        } else {
            "Format SQL"
        }
        .into();
    }

    let action = if parameter(parameters, "mode", "Beautify") == "Minify" {
        "Minify"
    } else {
        "Format"
    };
    format!("{action} {}", parameter(parameters, "language", "HTML"))
}

pub(super) fn byte_metrics(source: usize, result: usize, minify: bool) -> String {
    let base = format!("{source} bytes → {result} bytes");
    if !minify || source == 0 {
        return base;
    }
    if source == result {
        return format!("{base} · Same size");
    }
    let change = source.abs_diff(result) as f64 * 100.0 / source as f64;
    format!(
        "{base} · {change:.1}% {}",
        if result < source { "smaller" } else { "larger" }
    )
}

pub(super) fn show(
    ui: &mut egui::Ui,
    tool: &Tool,
    session: &mut Session,
    dark: bool,
    mobile: bool,
) -> Actions {
    if super::structured_formatters::supports(tool.id) {
        return super::structured_formatters::show(ui, tool, session, dark, mobile);
    }
    let mut actions = Actions::default();
    let mut state = std::mem::take(&mut session.markup_formatters);
    state.initialize(&session.parameters);
    let mut next_language = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(form_style::weighted(ui, "Language", 12.0, true));
        for language in ["HTML", "CSS"] {
            let selected = parameter(&session.parameters, "language", "HTML") == language;
            if choice(ui, language, selected, dark, mobile) && !selected {
                next_language = Some(language);
            }
        }
        ui.label("Source only · local processing");
    });
    if let Some(language) = next_language {
        state.switch_language(session, language);
    }

    let mut changed = option_row(
        ui,
        &mut session.parameters,
        "mode",
        "Operation",
        &[("Beautify", "Beautify"), ("Minify", "Minify")],
        dark,
        mobile,
    );
    if parameter(&session.parameters, "mode", "Beautify") == "Beautify" {
        changed |= option_row(
            ui,
            &mut session.parameters,
            "indent",
            "Indent",
            &[("2", "2 spaces"), ("4", "4 spaces"), ("Tab", "Tab")],
            dark,
            mobile,
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = height(mobile);
        let label = ui.label(form_style::weighted(ui, "Comments", 12.0, true));
        let current = parameter(&session.parameters, "comments", "Preserve").to_owned();
        let response = egui::ComboBox::from_id_salt("markup-comments")
            .selected_text(&current)
            .width(170.0)
            .show_ui(ui, |ui| {
                for option in ["Preserve", "Remove ordinary"] {
                    if ui.selectable_label(current == option, option).clicked() && current != option
                    {
                        session.parameters.insert("comments".into(), option.into());
                        changed = true;
                    }
                }
            });
        response.response.labelled_by(label.id);
    });
    if changed {
        session.changed();
        state.input_changed();
    }
    editors(ui, session, &mut state, dark, mobile, &mut actions);
    ui.add_space(12.0);
    egui::CollapsingHeader::new("Formatting details").show(ui, |ui| {
        ui.label("HTML and CSS remain source text. Scripts are not executed, and external resources are not loaded.");
        ui.label("Formatting may change whitespace-sensitive styling or DOM text-node inspection. Mixed text, attributes and protected regions retain their content; some recovered HTML stays compact.");
        ui.label("HTML minification also processes style-element CSS. Scripts and inline style attributes stay unchanged.");
        ui.label("Preserve keeps comments. Remove ordinary retains license comments, conditional HTML comments and protected CSS values where required.");
        ui.label("Source is limited to 256 KiB of UTF-8 text; results to 1 MiB. Copy and Save preserve the complete result, including its exact line endings and any BOM.");
    });
    // Persist inactive drafts without duplicating the active source every frame.
    session.markup_formatters = state;
    actions
}

pub(super) fn editors(
    ui: &mut egui::Ui,
    session: &mut Session,
    state: &mut State,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    ui.add_space(10.0);
    let split = !mobile && ui.available_width() >= 860.0;
    let editor_height = if split {
        (ui.clip_rect().height() - 220.0).clamp(240.0, 440.0)
    } else {
        210.0
    };
    if split {
        ui.columns(2, |columns| {
            source_ui(
                &mut columns[0],
                session,
                state,
                dark,
                mobile,
                editor_height,
                actions,
            );
            result_ui(
                &mut columns[1],
                session,
                state,
                dark,
                mobile,
                editor_height,
                actions,
            );
        });
    } else {
        source_ui(ui, session, state, dark, mobile, editor_height, actions);
        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        result_ui(ui, session, state, dark, mobile, editor_height, actions);
    }
}

fn source_ui(
    ui: &mut egui::Ui,
    session: &mut Session,
    state: &mut State,
    dark: bool,
    mobile: bool,
    editor_height: f32,
    actions: &mut Actions,
) {
    let colors = crate::ui_kit::chrome(dark);
    let language = source_kind(&session.parameters).to_owned();
    let heading = ui.label(form_style::weighted(
        ui,
        format!("{language} source"),
        14.0,
        true,
    ));
    ui.horizontal_wrapped(|ui| {
        if form_style::secondary_button(ui, "Open", dark, mobile).clicked() {
            actions.import = true;
        }
        if form_style::secondary_button(ui, "Clear source", dark, mobile).clicked()
            && !session.input.is_empty()
        {
            state.confirm_clear_source = true;
        }
        if primary(ui, &run_label(&session.parameters), dark, mobile).clicked() {
            actions.run = Some(RunRequest {
                input: session.input.clone(),
                parameters: session.parameters.clone(),
            });
        }
    });
    if state.confirm_clear_source {
        ui.label(if language == "SQL" {
            "Clear the SQL source?".to_owned()
        } else {
            format!("Clear the {language} source? The other language draft will be kept.")
        });
        ui.horizontal_wrapped(|ui| {
            if form_style::secondary_button(ui, "Keep source", dark, mobile).clicked() {
                state.confirm_clear_source = false;
            }
            if form_style::secondary_button(ui, "Clear this source", dark, mobile).clicked() {
                session.input.clear();
                session.changed();
                state.input_changed();
            }
        });
    }
    let previous = session.input.clone();
    let mut buffer = BoundedText {
        text: &mut session.input,
        limit: core::MAX_MARKUP_INPUT_BYTES,
        rejected: false,
    };
    let editor_id = ui.make_persistent_id((language.as_str(), "markup-source"));
    let reveal_editor = ui.input(|input| {
        input.has_accesskit_action_request(editor_id, egui::accesskit::Action::ScrollIntoView)
    });
    let scroll = egui::ScrollArea::vertical()
        .id_salt((language.as_str(), "markup-source-scroll"))
        .max_height(editor_height)
        .min_scrolled_height(editor_height.min(160.0))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut buffer)
                    .id(editor_id)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(8)
                    .hint_text(format!("Paste {language} source or choose Open"))
                    .margin(vec2(10.0, 8.0))
                    .background_color(colors.surface),
            )
            .labelled_by(heading.id)
        });
    let response = scroll.inner;
    editor_outline(ui, &response, scroll.inner_rect, dark);
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::unique("markup-source-clip"),
            scroll.inner_rect.intersect(ui.clip_rect()),
        );
    });
    if reveal_editor {
        ui.scroll_to_rect_animation(
            scroll.inner_rect,
            Some(egui::Align::Center),
            egui::style::ScrollAnimation::none(),
        );
    }
    if buffer.rejected {
        *buffer.text = previous;
        session.error = Some(
            "Source must fit within 256 KiB of UTF-8 text. The previous value was kept.".into(),
        );
    } else if response.changed() {
        session.changed();
        state.input_changed();
    }
    ui.label(
        egui::RichText::new(format!("{} UTF-8 bytes", session.input.len()))
            .small()
            .color(colors.muted),
    );
    if let Some(error) = &session.error {
        ui.colored_label(
            crate::ui_kit::theme(dark, crate::Workspace::Utilities)
                .palette
                .destructive,
            error,
        );
    }
}

fn result_ui(
    ui: &mut egui::Ui,
    session: &Session,
    state: &State,
    dark: bool,
    mobile: bool,
    editor_height: f32,
    actions: &mut Actions,
) {
    let colors = crate::ui_kit::chrome(dark);
    let heading = ui.label(form_style::weighted(ui, "Result", 14.0, true));
    let result = state.result.as_ref();
    let current = result.is_some_and(|r| r.current) && session.error.is_none();
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(current, |ui| {
            if form_style::secondary_button(ui, "Copy result", dark, mobile).clicked() {
                actions.copy = result.map(|r| r.output.text.clone());
            }
            if form_style::secondary_button(ui, "Save result", dark, mobile).clicked() {
                actions.save = result.map(|r| r.output.clone());
            }
        });
    });
    if let Some(result) = result {
        if !current {
            paragraph(
                ui,
                "Inputs changed or the last run failed. Run again before copying or saving.",
            );
        }
        ui.label(
            egui::RichText::new(byte_metrics(
                result.source_bytes,
                result.output.text.len(),
                result.minify,
            ))
            .small()
            .color(colors.muted),
        );
        let mut text = super::preview(&result.output.text);
        let editor_id = ui.make_persistent_id("markup-result");
        let reveal_editor = ui.input(|input| {
            input.has_accesskit_action_request(editor_id, egui::accesskit::Action::ScrollIntoView)
        });
        let scroll = egui::ScrollArea::vertical()
            .id_salt("markup-result-scroll")
            .max_height(editor_height)
            .min_scrolled_height(editor_height.min(160.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .id(editor_id)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(8)
                        .margin(vec2(10.0, 8.0))
                        .background_color(colors.surface),
                )
                .labelled_by(heading.id)
            });
        editor_outline(ui, &scroll.inner, scroll.inner_rect, dark);
        #[cfg(test)]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("markup-result-clip"),
                scroll.inner_rect.intersect(ui.clip_rect()),
            );
        });
        // The inner scroller consumes the text request even if its viewport is
        // below the screen. Forward that bounded viewport to the outer workspace.
        if reveal_editor {
            ui.scroll_to_rect_animation(
                scroll.inner_rect,
                Some(egui::Align::Center),
                egui::style::ScrollAnimation::none(),
            );
        }
        if result.output.text.len() > super::PREVIEW_BYTES {
            paragraph(
                ui,
                "Showing the first 16 KiB at a complete character boundary. Copy and Save retain the complete result.",
            );
        }
        if result.output.text.is_empty() && current {
            ui.label("Ready · empty file");
        }
        for note in &result.notes {
            paragraph(ui, note);
        }
    } else {
        egui::Frame::new()
            .fill(colors.surface)
            .corner_radius(8)
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 24.0).max(0.0));
                ui.label("Run this tool to see your result here.");
                ui.label(
                    egui::RichText::new(
                        "Source stays editable. Copy and Save use the exact output.",
                    )
                    .small()
                    .color(colors.muted),
                );
            });
    }
}

fn paragraph(ui: &mut egui::Ui, text: &str) {
    // Split columns justify children; prose should retain ordinary word spacing.
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.add(egui::Label::new(text).wrap());
    });
}

fn editor_outline(ui: &egui::Ui, response: &egui::Response, viewport: egui::Rect, dark: bool) {
    // The TextEdit rectangle is the whole scrollable document, not the visible editor.
    let rect = response.rect.intersect(viewport);
    let color = if response.has_focus() {
        crate::Workspace::Utilities.accent(dark)
    } else {
        crate::ui_kit::chrome(dark).muted
    };
    ui.painter()
        .with_clip_rect(ui.clip_rect().intersect(viewport))
        .rect_stroke(
            rect,
            6,
            egui::Stroke::new(if response.has_focus() { 1.5 } else { 1.0 }, color),
            egui::StrokeKind::Inside,
        );
}
