//! Purpose-built developer workflows. Commands are displayed and copied, never executed.
use super::{BoundedText, Session, action_button, form_style, input_outline, preview};
use egui::{RichText, vec2};
use polymath_local_tools::{self as core, Parameters, Tool};
use serde_json::Value;

pub(super) const GIT_QUERY_BYTES: usize = 1024;
pub(super) const CUSTOM_RULE_BYTES: usize = 64 * 1024;
const CRON_MAIN_PRESETS: &[(&str, &str)] = &[
    ("Every 5 minutes", "*/5 * * * *"),
    ("Hourly", "0 * * * *"),
    ("Weekdays at 9", "0 9 * * 1-5"),
    ("Monthly", "0 0 1 * *"),
    ("Every minute", "* * * * *"),
    ("Every 30 seconds", "*/30 * * * * *"),
];
const CRON_MORE_PRESETS: &[(&str, &str)] = &[
    ("Sunday at 02:30", "30 2 * * 0"),
    ("Every 6 hours", "0 */6 * * *"),
    ("Twice monthly at 14:15", "15 14 1,15 * *"),
    ("Daily (@daily)", "@daily"),
    ("Daily at 9", "0 9 * * *"),
    ("Weekly", "0 0 * * 0"),
];

pub(super) fn supports(id: &str) -> bool {
    matches!(id, "git-commands" | "gitignore-generator" | "cron-helper")
}
#[derive(Default)]
pub(super) struct State {
    page: usize,
    template_query: String,
}
#[derive(Default)]
pub(super) struct Actions {
    pub run: bool,
    pub save: bool,
    pub copy: Option<String>,
}

/// Called only by the host's explicit Run action. Supplied values stay deterministic.
pub(super) fn prepare_cron(parameters: &mut Parameters) -> String {
    let mut notes = Vec::new();
    if parameters
        .get("start")
        .is_none_or(|value| value.trim().is_empty())
    {
        parameters.insert("start".into(), core::cron_current_utc());
        notes.push("Reference time captured for this calculation.".to_owned());
    }
    if parameters
        .get("timezone")
        .is_none_or(|value| value.trim().is_empty())
    {
        match iana_time_zone::get_timezone()
            .ok()
            .filter(|zone| core::validate_cron_timezone(zone).is_ok())
        {
            Some(zone) => {
                notes.push(format!("Using the local timezone: {zone}."));
                parameters.insert("timezone".into(), zone);
            }
            None => {
                parameters.insert("timezone".into(), "UTC".into());
                notes.push("Local timezone could not be resolved. Using UTC; choose an IANA timezone to change it.".into());
            }
        }
    }
    notes.join(" ")
}

fn editor(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    multiline: bool,
    limit: usize,
    dark: bool,
    mobile: bool,
) -> bool {
    let colors = crate::ui_kit::chrome(dark);
    let heading = ui.label(form_style::weighted(ui, label, 13.0, true));
    let previous = value.clone();
    let mut buffer = BoundedText {
        text: value,
        limit,
        rejected: false,
    };
    let response = if multiline {
        egui::ScrollArea::vertical()
            .id_salt((label, "editor-scroll"))
            .max_height(144.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut buffer)
                        .id_salt(label)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace)
                        .margin(vec2(10.0, 8.0))
                        .background_color(colors.surface),
                )
                .labelled_by(heading.id)
            })
            .inner
    } else {
        ui.add_sized(
            [ui.available_width(), if mobile { 48.0 } else { 36.0 }],
            egui::TextEdit::singleline(&mut buffer)
                .id_salt(label)
                .margin(vec2(10.0, 8.0))
                .background_color(colors.surface),
        )
        .labelled_by(heading.id)
    };
    input_outline(ui, &response, dark);
    if buffer.rejected {
        *buffer.text = previous;
        return false;
    }
    response.changed()
}
fn parameter(
    ui: &mut egui::Ui,
    session: &mut Session,
    key: &str,
    label: &str,
    dark: bool,
    mobile: bool,
) -> bool {
    editor(
        ui,
        label,
        session.parameters.entry(key.into()).or_default(),
        false,
        256,
        dark,
        mobile,
    )
}
fn output_text(ui: &mut egui::Ui, source: &str, label: &str) {
    let heading = ui.label(label);
    let mut text = preview(source);
    egui::ScrollArea::vertical()
        .id_salt((label, "preview"))
        .max_height(320.0)
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut text)
                    .interactive(false)
                    .font(egui::TextStyle::Monospace)
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(heading.id);
        });
    if source.len() > super::PREVIEW_BYTES {
        ui.label("Preview shortened. Copy and Save retain the complete result.");
    }
}

pub(super) fn show(
    ui: &mut egui::Ui,
    tool: &Tool,
    session: &mut Session,
    dark: bool,
    mobile: bool,
) -> Actions {
    let mut actions = Actions::default();
    match tool.id {
        "git-commands" => git(ui, session, dark, mobile, &mut actions),
        "gitignore-generator" => gitignore(ui, session, dark, mobile, &mut actions),
        "cron-helper" => cron(ui, session, dark, mobile, &mut actions),
        _ => {}
    }
    actions
}
fn git(ui: &mut egui::Ui, session: &mut Session, dark: bool, mobile: bool, actions: &mut Actions) {
    let colors = crate::ui_kit::chrome(dark);
    let mut changed = editor(
        ui,
        "Search commands",
        &mut session.input,
        false,
        GIT_QUERY_BYTES,
        dark,
        mobile,
    );
    ui.add_space(6.0);
    let category = session
        .parameters
        .entry("category".into())
        .or_insert_with(|| "All".into());
    ui.horizontal_wrapped(|ui| {
        for choice in [
            "All",
            "Start",
            "Everyday",
            "Inspect",
            "Branches",
            "Rewrite",
            "Remote",
            "Save work",
            "Undo",
            "Release",
            "Advanced",
        ] {
            changed |= ui
                .add(
                    egui::Button::new(choice)
                        .selected(category == choice)
                        .min_size(vec2(0.0, if mobile { 48.0 } else { 32.0 })),
                )
                .clicked()
                .then(|| {
                    *category = choice.into();
                    true
                })
                .unwrap_or(false);
        }
    });
    if changed {
        session.developer.page = 0;
        session.changed();
    }
    let narrow = mobile || ui.available_width() < 600.0;
    ui.horizontal_wrapped(|ui| {
        actions.run = action_button(ui, "Find commands", dark, mobile).clicked();
        if !narrow {
            ui.label(
                RichText::new("Reference only · nothing is executed")
                    .small()
                    .color(colors.muted),
            );
        }
    });
    if narrow {
        ui.label(
            RichText::new("Reference only · nothing is executed")
                .small()
                .color(colors.muted),
        );
    }
    ui.add_space(8.0);
    let Some(output) = session.output.as_ref() else {
        ui.label("Search a command or choose a category, then find matching examples.");
        return;
    };
    let Ok(document) = serde_json::from_str::<Value>(&output.text) else {
        ui.label("The command result could not be displayed.");
        return;
    };
    let rows = document["rows"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    ui.label(form_style::weighted(
        ui,
        format!(
            "{} matching {}",
            rows.len(),
            if rows.len() == 1 {
                "command"
            } else {
                "commands"
            }
        ),
        15.0,
        true,
    ));
    if rows.is_empty() {
        ui.label("No matches. Try a shorter command or choose All categories.");
        return;
    }
    let pages = rows.len().div_ceil(8);
    session.developer.page = session.developer.page.min(pages.saturating_sub(1));
    if pages > 1 {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    session.developer.page > 0,
                    egui::Button::new("Previous commands"),
                )
                .clicked()
            {
                session.developer.page -= 1;
            }
            ui.label(format!("{} / {}", session.developer.page + 1, pages));
            if ui
                .add_enabled(
                    session.developer.page + 1 < pages,
                    egui::Button::new("Next commands"),
                )
                .clicked()
            {
                session.developer.page += 1;
            }
        });
    }
    for row in rows.iter().skip(session.developer.page * 8).take(8) {
        ui.push_id(row["id"].as_str().unwrap_or("command"), |ui| {
            egui::Frame::new()
                .fill(colors.surface)
                .inner_margin(12)
                .corner_radius(8)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(row["command"].as_str().unwrap_or(""))
                                    .monospace()
                                    .strong(),
                            )
                            .wrap(),
                        );
                        if form_style::secondary_button(ui, "Copy command", dark, mobile).clicked()
                        {
                            actions.copy = row["command"].as_str().map(str::to_owned);
                        }
                    });
                    ui.label(row["description"].as_str().unwrap_or(""));
                    if let Some(example) = row["example"].as_str().filter(|value| !value.is_empty())
                    {
                        ui.add(
                            egui::Label::new(
                                RichText::new(example).monospace().color(colors.muted),
                            )
                            .wrap(),
                        );
                        if form_style::secondary_button(ui, "Copy example", dark, mobile).clicked()
                        {
                            actions.copy = Some(example.into());
                        }
                    }
                    if let Some(risk) = row["risk"]
                        .as_str()
                        .filter(|value| !value.is_empty() && *value != "None" && *value != "none")
                    {
                        ui.label(RichText::new(risk).color(colors.muted));
                    }
                });
            ui.add_space(6.0);
        });
    }
}
fn gitignore(
    ui: &mut egui::Ui,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    let colors = crate::ui_kit::chrome(dark);
    let mut selected: Vec<String> = session
        .parameters
        .get("templates")
        .map_or("", String::as_str)
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .fold(Vec::new(), |mut ids, value| {
            if !ids.iter().any(|id| id == value) {
                ids.push(value.to_owned());
            }
            ids
        });
    ui.label(form_style::weighted(
        ui,
        format!("Project templates · {} selected", selected.len()),
        15.0,
        true,
    ));
    editor(
        ui,
        "Find a template",
        &mut session.developer.template_query,
        false,
        128,
        dark,
        mobile,
    );
    let query = session.developer.template_query.trim().to_lowercase();
    let mut changed = false;
    egui::ScrollArea::vertical()
        .id_salt("gitignore-templates")
        .max_height(if mobile { 240.0 } else { 200.0 })
        .show(ui, |ui| {
            let templates: Vec<_> = core::gitignore_templates()
                .iter()
                .filter(|item| {
                    query.is_empty()
                        || format!("{} {}", item.name, item.group)
                            .to_lowercase()
                            .contains(&query)
                })
                .collect();
            if templates.is_empty() {
                ui.label("No matching templates. Try a language, platform or editor.");
            }
            let groups: Vec<_> =
                templates
                    .iter()
                    .map(|item| item.group)
                    .fold(Vec::new(), |mut groups, group| {
                        if !groups.contains(&group) {
                            groups.push(group);
                        }
                        groups
                    });
            for group in groups {
                ui.label(RichText::new(group).small().color(colors.muted));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().interact_size.y = if mobile { 48.0 } else { 32.0 };
                    for template in templates.iter().filter(|item| item.group == group) {
                        let mut checked = selected.iter().any(|id| id == template.id);
                        if ui
                            .add(egui::Checkbox::new(&mut checked, template.name))
                            .on_hover_text(template.description)
                            .changed()
                        {
                            changed = true;
                            if checked {
                                selected.push(template.id.into());
                            } else {
                                selected.retain(|id| id != template.id);
                            }
                        }
                    }
                });
            }
        });
    ui.add_space(8.0);
    changed |= editor(
        ui,
        "Custom ignore rules",
        &mut session.input,
        true,
        CUSTOM_RULE_BYTES,
        dark,
        mobile,
    );
    if changed {
        session
            .parameters
            .insert("templates".into(), selected.join(","));
        session.changed();
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        actions.run = action_button(ui, "Generate .gitignore", dark, mobile).clicked();
        if let Some(output) = &session.output {
            if form_style::secondary_button(ui, "Copy result", dark, mobile).clicked() {
                actions.copy = Some(output.text.clone());
            }
            actions.save =
                form_style::secondary_button(ui, "Save .gitignore", dark, mobile).clicked();
        }
    });
    ui.add_space(8.0);
    if let Some(output) = &session.output {
        output_text(ui, &output.text, "Generated .gitignore");
    } else {
        ui.label(RichText::new("Choose templates and add any project-specific rules. Saving creates a file at the destination you choose.").color(colors.muted));
    }
}
fn cron(ui: &mut egui::Ui, session: &mut Session, dark: bool, mobile: bool, actions: &mut Actions) {
    let colors = crate::ui_kit::chrome(dark);
    let mut changed = editor(
        ui,
        "Cron expression",
        &mut session.input,
        false,
        512,
        dark,
        mobile,
    );
    ui.label(
        RichText::new("Minute · Hour · Day · Month · Weekday; optional leading Seconds")
            .small()
            .color(colors.muted),
    );
    changed |= preset_buttons(ui, &mut session.input, CRON_MAIN_PRESETS, mobile);
    ui.collapsing("More presets", |ui| {
        changed |= preset_buttons(ui, &mut session.input, CRON_MORE_PRESETS, mobile);
    });
    ui.collapsing("Edit individual fields", |ui| {
        let mut tokens: Vec<String> = session
            .input
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if matches!(tokens.len(), 5 | 6) {
            let labels = if tokens.len() == 6 {
                &[
                    "Seconds",
                    "Minutes",
                    "Hours",
                    "Day of month",
                    "Month",
                    "Day of week",
                ][..]
            } else {
                &["Minutes", "Hours", "Day of month", "Month", "Day of week"][..]
            };
            let mut fields_changed = false;
            for (label, token) in labels.iter().zip(tokens.iter_mut()) {
                fields_changed |= editor(ui, label, token, false, 128, dark, mobile);
            }
            if fields_changed {
                session.input = tokens.join(" ");
                changed = true;
            }
        } else {
            ui.label("Enter five or six fields, or choose a preset to begin.");
        }
    });
    ui.collapsing("Schedule options", |ui| {
        changed |= parameter(
            ui,
            session,
            "timezone",
            "Timezone (IANA name; blank uses local)",
            dark,
            mobile,
        );
        changed |= parameter(
            ui,
            session,
            "start",
            "Reference time (RFC3339; blank uses now)",
            dark,
            mobile,
        );
        changed |= parameter(
            ui,
            session,
            "count",
            "Number of upcoming runs",
            dark,
            mobile,
        );
    });
    if changed {
        session.changed();
    }
    ui.horizontal_wrapped(|ui| {
        actions.run = action_button(ui, "Calculate next runs", dark, mobile).clicked();
        if let Some(output) = &session.output {
            if form_style::secondary_button(ui, "Copy expression", dark, mobile).clicked() {
                actions.copy = serde_json::from_str::<Value>(&output.text)
                    .ok()
                    .and_then(|value| value["expression"].as_str().map(str::to_owned));
            }
        }
    });
    ui.add_space(8.0);
    let Some(output) = &session.output else {
        if session.error.is_none() {
            ui.label("Choose a schedule to see what it means and when it runs next.");
        }
        return;
    };
    let Ok(document) = serde_json::from_str::<Value>(&output.text) else {
        ui.label("The schedule result could not be displayed.");
        return;
    };
    ui.label(form_style::weighted(
        ui,
        document["explanation"].as_str().unwrap_or("Schedule"),
        16.0,
        true,
    ));
    ui.label(
        RichText::new(format!(
            "{} · From {}",
            document["timezone"].as_str().unwrap_or(""),
            document["start"].as_str().unwrap_or("")
        ))
        .small()
        .color(colors.muted),
    );
    if let Some(context) = document["hostContext"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        ui.label(RichText::new(context).small().color(colors.muted));
    }
    if let Some(runs) = document["nextRuns"].as_array() {
        ui.add_space(8.0);
        ui.label(form_style::weighted(ui, "Upcoming runs", 14.0, true));
        for (index, run) in runs.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{:02}", index + 1)).color(colors.muted));
                ui.label(run["local"].as_str().unwrap_or(""));
                ui.label(
                    RichText::new(format!("UTC{}", run["offset"].as_str().unwrap_or("")))
                        .small()
                        .color(colors.muted),
                );
            });
        }
    }
    ui.collapsing("Schedule interpretation", |ui| {
        for key in ["dayPolicy", "dstPolicy"] {
            if let Some(text) = document[key].as_str() {
                ui.label(text);
            }
        }
        if let Some(warnings) = document["warnings"].as_array() {
            for warning in warnings {
                if let Some(text) = warning.as_str() {
                    ui.label(text);
                }
            }
        }
    });
}

fn preset_buttons(
    ui: &mut egui::Ui,
    input: &mut String,
    presets: &[(&str, &str)],
    mobile: bool,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for &(label, expression) in presets {
            if ui
                .add(egui::Button::new(label).min_size(vec2(0.0, if mobile { 48.0 } else { 32.0 })))
                .clicked()
            {
                *input = expression.into();
                changed = true;
            }
        }
    });
    changed
}
