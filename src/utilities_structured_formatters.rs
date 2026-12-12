//! Native YAML/SQL controls; shared formatter editors own source and result actions.
use super::{Session, WorkbenchActions, form_style, markup_formatters};
use egui::vec2;
use polymath_local_tools::{self as core, Parameters, Tool, parameter};

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "yaml-formatter" | "yaml-json" | "sql-formatter" | "sql-minifier"
    )
}

fn control_height(mobile: bool) -> f32 {
    if mobile { 48.0 } else { 36.0 }
}

fn control_outline(ui: &egui::Ui, response: &egui::Response, dark: bool) {
    let focused = response.has_focus();
    ui.painter().rect_stroke(
        response.rect,
        6,
        egui::Stroke::new(
            if focused { 2.0 } else { 1.0 },
            if focused {
                crate::Workspace::Utilities.accent(dark)
            } else {
                crate::ui_kit::chrome(dark).muted
            },
        ),
        egui::StrokeKind::Inside,
    );
}

fn prose(ui: &mut egui::Ui, text: &str, dark: bool) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .size(12.0)
                    .color(crate::ui_kit::chrome(dark).muted),
            )
            .wrap(),
        );
    });
}

fn picker(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    current: &str,
    choices: &[(&str, &str)],
    dark: bool,
    mobile: bool,
) -> Option<String> {
    let mut selected = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = control_height(mobile);
        let heading = ui.label(form_style::weighted(ui, label, 12.0, true));
        let title = choices
            .iter()
            .find(|(value, _)| *value == current)
            .map_or(current, |(_, title)| *title);
        let width = ui.available_width().clamp(120.0, 230.0);
        let response = egui::ComboBox::from_id_salt(id)
            .selected_text(title)
            .width(width)
            .height(280.0)
            .show_ui(ui, |ui| {
                for (value, title) in choices {
                    if ui.selectable_label(current == *value, *title).clicked() && current != *value
                    {
                        selected = Some((*value).into());
                    }
                }
            });
        let response = response.response.labelled_by(heading.id);
        control_outline(ui, &response, dark);
    });
    selected
}

fn choices(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    values: &[(&str, &str)],
    dark: bool,
    mobile: bool,
) -> bool {
    let mut changed = false;
    let colors = crate::ui_kit::chrome(dark);
    let accent = crate::Workspace::Utilities.accent(dark);
    ui.horizontal_wrapped(|ui| {
        ui.label(form_style::weighted(ui, label, 12.0, true));
        for (value, title) in values {
            let selected = parameter(parameters, key, values[0].0) == *value;
            let response = ui.add(
                egui::Button::new(egui::RichText::new(*title).color(if selected {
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
                .min_size(vec2(0.0, control_height(mobile))),
            );
            if response.has_focus() {
                control_outline(ui, &response, dark);
            }
            if response.clicked() && !selected {
                parameters.insert(key.into(), (*value).into());
                changed = true;
            }
        }
    });
    changed
}

fn checkbox(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    dark: bool,
    mobile: bool,
) -> bool {
    let mut value = parameter(parameters, key, "false") == "true";
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().interact_size.y = control_height(mobile);
            let accent = crate::Workspace::Utilities.accent(dark);
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.bg_stroke = egui::Stroke::new(1.0, crate::ui_kit::chrome(dark).muted);
            widgets.hovered.bg_stroke = egui::Stroke::new(1.5, accent);
            widgets.active.bg_stroke = egui::Stroke::new(1.5, accent);
            ui.checkbox(&mut value, label)
        })
        .inner;
    if response.changed() {
        parameters.insert(key.into(), value.to_string());
        true
    } else {
        false
    }
}

pub(super) fn show(
    ui: &mut egui::Ui,
    tool: &Tool,
    session: &mut Session,
    dark: bool,
    mobile: bool,
) -> WorkbenchActions {
    let mut actions = WorkbenchActions::default();
    let mut state = std::mem::take(&mut session.markup_formatters);
    state.initialize(&session.parameters);
    let yaml = matches!(tool.id, "yaml-formatter" | "yaml-json");
    let mut changed = false;

    if yaml {
        let default = if tool.id == "yaml-json" {
            "YAML to JSON"
        } else {
            "Format YAML"
        };
        let operation = parameter(&session.parameters, "operation", default).to_owned();
        if let Some(next) = picker(
            ui,
            "structured-yaml-operation",
            "Operation",
            &operation,
            &[
                ("Format YAML", "Format YAML"),
                ("YAML to JSON", "YAML to JSON"),
                ("JSON to YAML", "JSON to YAML"),
            ],
            dark,
            mobile,
        ) {
            state.switch_operation(session, &next);
        }
        changed |= choices(
            ui,
            &mut session.parameters,
            "indent",
            "Indent",
            &[("2", "2 spaces"), ("4", "4 spaces")],
            dark,
            mobile,
        );
        if parameter(&session.parameters, "operation", default) != "YAML to JSON" {
            changed |= checkbox(
                ui,
                &mut session.parameters,
                "sort_keys",
                "Sort keys recursively",
                dark,
                mobile,
            );
            prose(ui, "Mapping keys only; list order stays unchanged.", dark);
        }
        ui.add_space(6.0);
        prose(
            ui,
            "Rewrites data. Comments, anchor notation and original styling may be removed.",
            dark,
        );
    } else {
        changed |= choices(
            ui,
            &mut session.parameters,
            "mode",
            "Operation",
            &[("Format", "Format"), ("Minify", "Minify")],
            dark,
            mobile,
        );
        let dialect = parameter(&session.parameters, "dialect", "sql").to_owned();
        if let Some(next) = picker(
            ui,
            "structured-sql-dialect",
            "Dialect",
            &dialect,
            core::STRUCTURED_SQL_DIALECTS,
            dark,
            mobile,
        ) {
            session.parameters.insert("dialect".into(), next);
            changed = true;
        }
        egui::CollapsingHeader::new("Formatting settings")
            .id_salt("structured-sql-settings")
            .default_open(!mobile && session.input.is_empty())
            .show(ui, |ui| {
                let case = parameter(&session.parameters, "keyword_case", "Upper").to_owned();
                if let Some(next) = picker(
                    ui,
                    "structured-sql-keyword-case",
                    "Keyword case",
                    &case,
                    &[
                        ("Upper", "Uppercase"),
                        ("Lower", "Lowercase"),
                        ("Preserve", "Preserve"),
                    ],
                    dark,
                    mobile,
                ) {
                    session.parameters.insert("keyword_case".into(), next);
                    changed = true;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().interact_size.y = control_height(mobile);
                    let heading = ui.label(form_style::weighted(ui, "Indent width", 12.0, true));
                    let mut width = parameter(&session.parameters, "indent_width", "2")
                        .parse::<u8>()
                        .unwrap_or(2);
                    let response = ui.add(egui::DragValue::new(&mut width).range(1..=8));
                    let response = response.labelled_by(heading.id);
                    control_outline(ui, &response, dark);
                    ui.label("spaces");
                    if response.changed() {
                        session
                            .parameters
                            .insert("indent_width".into(), width.to_string());
                        changed = true;
                    }
                });
                changed |= checkbox(
                    ui,
                    &mut session.parameters,
                    "tabs",
                    "Use tabs",
                    dark,
                    mobile,
                );
                changed |= checkbox(
                    ui,
                    &mut session.parameters,
                    "dense_operators",
                    "Dense operators (a=b)",
                    dark,
                    mobile,
                );
                prose(
                    ui,
                    "Indentation applies to Format. Required token separators are always retained.",
                    dark,
                );
            });
        prose(ui, "Formats SQL text; does not execute queries.", dark);
    }

    if changed {
        session.changed();
        state.input_changed();
    }
    ui.add_space(10.0);
    markup_formatters::editors(ui, session, &mut state, dark, mobile, &mut actions);
    ui.add_space(8.0);
    egui::CollapsingHeader::new(if yaml { "YAML behavior" } else { "Formatting details" })
        .id_salt("structured-formatter-details")
        .show(ui, |ui| {
            prose(
                ui,
                if yaml {
                    "Numbers retain their precision. Mapping keys must be unique strings. Aliases expand within size limits; merge keys remain literal data. Multiple YAML documents become one JSON array; a JSON array remains one YAML document. Empty input produces an empty file; an explicit empty YAML document becomes null."
                } else {
                    "Quoted values, identifiers and meaningful comments are preserved. Compact output can retain necessary line breaks. COPY data and DELIMITER client scripts are unsupported and report an error; no query is executed."
                },
                dark,
            );
        });
    session.markup_formatters = state;
    actions
}
