//! Native developer workbenches. The host owns jobs, files and exact clipboard writes.
use super::{BoundedText, Session, action_button, form_style, input_outline};
use egui::{RichText, vec2};
use polymath_local_tools::{self as core, Output, Parameters, Tool, parameter};
use serde_json::Value;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(super) fn supports(id: &str) -> bool {
    matches!(
        id,
        "nanoid-generator" | "regex-library" | "timestamp-converter"
    )
}
#[derive(Clone)]
pub(super) struct Request {
    pub input: String,
    pub parameters: Parameters,
}
#[derive(Default)]
pub(super) struct Actions {
    pub run: Option<Request>,
    pub copy: Option<String>,
    pub save: Option<Output>,
    pub import: bool,
}
#[derive(Default)]
pub(super) struct State {
    generated: Option<Value>,
    inspection: Option<Value>,
    inspection_error: Option<String>,
    forward: Option<Value>,
    reverse: Option<Value>,
    reverse_input: String,
    reverse_zone: String,
    reverse_disambiguation: String,
    zone_query: String,
    regex: Option<Value>,
    library_query: String,
    pending_pattern: Option<String>,
    regex_page: usize,
    last_action: String,
    clock: Option<(Instant, String)>,
}
impl State {
    pub(super) fn begin_request(&mut self, request: &Request) {
        self.last_action = parameter(&request.parameters, "action", "").into();
        match self.last_action.as_str() {
            "Reverse" => self.reverse = None,
            "Convert" => self.forward = None,
            "Generate" => self.generated = None,
            "Inspect" => {
                self.inspection = None;
                self.inspection_error = None;
            }
            "Test" => {
                self.regex = None;
                self.regex_page = 0;
            }
            _ => {}
        }
    }
    pub(super) fn accept_output(&mut self, output: &Output) {
        let Ok(value) = serde_json::from_str::<Value>(&output.text) else {
            return;
        };
        match value["tool"].as_str() {
            Some("nanoid-generator") => {
                if value["action"] == "Inspect" {
                    self.inspection = Some(value["inspection"].clone());
                    self.inspection_error = None;
                } else {
                    self.generated = Some(value);
                }
            }
            Some("regex-library") => self.regex = Some(value),
            _ if value.get("iso").is_some() => {
                if value["action"] == "Reverse" {
                    self.reverse = Some(value);
                } else {
                    self.forward = Some(value);
                }
            }
            _ => {}
        }
    }
    /// A host import or automation replacement must hide stale derived values.
    pub(super) fn input_changed(&mut self) {
        self.generated = None;
        self.inspection = None;
        self.inspection_error = None;
        self.forward = None;
        self.regex = None;
        self.last_action.clear();
    }
    pub(super) fn invalidate(&mut self) {
        self.input_changed();
        self.reverse = None;
    }
}

/// Only explicit Generate/Convert actions capture clock and local timezone.
pub(super) fn prepare_request(id: &str, request: &mut Request) -> String {
    let p = &mut request.parameters;
    let timestamp = id == "timestamp-converter";
    let timed_uuid = id == "nanoid-generator"
        && parameter(p, "action", "Generate") == "Generate"
        && parameter(p, "mode", "Nano ID") == "UUID v7";
    let mut notes = Vec::new();
    if (timestamp || timed_uuid) && parameter(p, "reference", "").trim().is_empty() {
        p.insert("reference".into(), core::cron_current_utc());
        notes.push("Current time captured for this operation.".to_owned());
    }
    if timestamp && parameter(p, "timezone", "").trim().is_empty() {
        match iana_time_zone::get_timezone()
            .ok()
            .filter(|z| core::validate_cron_timezone(z).is_ok())
        {
            Some(zone) => {
                notes.push(format!("Using the local timezone: {zone}."));
                p.insert("timezone".into(), zone);
            }
            None => {
                p.insert("timezone".into(), "UTC".into());
                notes.push(
                    "Local timezone unavailable. Using UTC; choose an IANA timezone to change it."
                        .into(),
                );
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
            .id_salt((label, "input-scroll"))
            .max_height(180.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut buffer)
                        .id_salt(label)
                        .desired_rows(5)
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
        ui.colored_label(
            crate::ui_kit::theme(dark, crate::Workspace::Utilities)
                .palette
                .destructive,
            format!("This field accepts at most {limit} bytes. The previous value was kept."),
        );
        return false;
    }
    response.changed()
}
fn param(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    dark: bool,
    mobile: bool,
) -> bool {
    editor(
        ui,
        label,
        parameters.entry(key.into()).or_default(),
        false,
        256,
        dark,
        mobile,
    )
}

fn timezone_picker(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    dark: bool,
    mobile: bool,
) -> bool {
    let mut changed = editor(ui, label, value, false, 128, dark, mobile);
    // The editable field supports exact IANA names; the bounded native menu makes
    // every bundled name discoverable without requiring the user to know one.
    static ZONES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let zones = ZONES.get_or_init(core::supported_timezone_ids);
    ui.push_id(label, |ui| {
        egui::ComboBox::from_id_salt("timezone-menu")
            .selected_text("Browse timezones")
            .width(ui.available_width().min(250.0))
            .height(220.0)
            .show_ui(ui, |ui| {
                for zone in zones {
                    if ui.selectable_label(value == zone, zone).clicked() {
                        *value = zone.clone();
                        changed = true;
                        ui.close();
                    }
                }
            });
    });
    changed
}
fn choices(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    values: &[&str],
    mobile: bool,
) -> bool {
    ui.label(form_style::weighted(ui, label, 13.0, true));
    let selected = parameters
        .entry(key.into())
        .or_insert_with(|| values.first().copied().unwrap_or_default().into());
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for value in values {
            if ui
                .add(
                    egui::Button::new(*value)
                        .selected(selected == value)
                        .min_size(vec2(0.0, if mobile { 48.0 } else { 32.0 })),
                )
                .clicked()
            {
                changed |= selected != value;
                *selected = (*value).into();
            }
        }
    });
    changed
}
fn checkbox_style(ui: &mut egui::Ui, mobile: bool) {
    ui.spacing_mut().interact_size.y = if mobile { 48.0 } else { 32.0 };
    // A visible unchecked boundary must not depend on the subtle surface fill.
    // Scope this to these controls; preserve native hover, active and checkmark accents.
    let boundary = egui::Color32::from_gray(if ui.visuals().dark_mode { 137 } else { 119 });
    ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, boundary);
}
fn toggle(
    ui: &mut egui::Ui,
    parameters: &mut Parameters,
    key: &str,
    label: &str,
    default: bool,
    mobile: bool,
) -> bool {
    let mut checked = parameter(parameters, key, if default { "Yes" } else { "No" }) == "Yes";
    let response = ui
        .scope(|ui| {
            checkbox_style(ui, mobile);
            ui.add(egui::Checkbox::new(&mut checked, label))
        })
        .inner;
    if response.changed() {
        parameters.insert(key.into(), if checked { "Yes" } else { "No" }.into());
    }
    response.changed()
}
fn text_view(ui: &mut egui::Ui, label: &str, text: &str, height: f32) {
    let heading = ui.label(form_style::weighted(ui, label, 13.0, true));
    let mut excerpt = super::preview(text);
    egui::ScrollArea::vertical()
        .id_salt((label, "result-scroll"))
        .max_height(height)
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut excerpt)
                    .interactive(false)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .font(egui::TextStyle::Monospace),
            )
            .labelled_by(heading.id);
        });
    if text.len() > super::PREVIEW_BYTES {
        ui.label("Preview shortened. Copy retains the complete result.");
    }
}
fn value_text(value: &Value, key: &str) -> String {
    match &value[key] {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
fn copy_value(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    ui.push_id(label, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(form_style::weighted(ui, label, 12.0, true));
            if form_style::secondary_button(ui, &format!("Copy {label}"), dark, mobile).clicked() {
                actions.copy = Some(value.into());
            }
        });
        ui.add(
            egui::Label::new(RichText::new(value).monospace())
                .wrap()
                .selectable(true),
        );
        ui.add_space(8.0);
    });
}
fn notes(ui: &mut egui::Ui, value: &Value, dark: bool) {
    if let Some(context) = value["hostContext"].as_str() {
        ui.add(egui::Label::new(context).wrap());
    }
    for key in ["warnings", "notes"] {
        if let Some(notes) = value[key].as_array() {
            for note in notes.iter().filter_map(Value::as_str) {
                ui.add(
                    egui::Label::new(
                        RichText::new(note)
                            .small()
                            .color(crate::ui_kit::chrome(dark).muted),
                    )
                    .wrap(),
                );
            }
        }
    }
}
fn operation_error(ui: &mut egui::Ui, session: &Session, dark: bool) {
    if let Some(error) = &session.error {
        ui.add(
            egui::Label::new(
                RichText::new(super::preview(error)).color(
                    crate::ui_kit::theme(dark, crate::Workspace::Utilities)
                        .palette
                        .destructive,
                ),
            )
            .wrap(),
        );
    }
}

/// Wrapping toolbars use content-sized actions. A full-row mobile button can
/// inherit an expanded child width and push the scroller sideways.
fn primary_action(ui: &mut egui::Ui, label: &str, dark: bool, mobile: bool) -> egui::Response {
    if !mobile {
        return action_button(ui, label, dark, false);
    }
    let response = ui.add(
        egui::Button::new(form_style::weighted(ui, label, 14.0, false).color(if dark {
            egui::Color32::from_gray(22)
        } else {
            egui::Color32::WHITE
        }))
        .fill(crate::Workspace::Utilities.accent(dark))
        .corner_radius(8)
        .min_size(vec2(0.0, 48.0)),
    );
    input_outline(ui, &response, dark);
    response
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
        "nanoid-generator" => identifiers(ui, session, dark, mobile, &mut actions),
        "timestamp-converter" => timestamps(ui, session, dark, mobile, &mut actions),
        "regex-library" => regex(ui, session, dark, mobile, &mut actions),
        _ => {}
    }
    actions
}

fn identifiers(
    ui: &mut egui::Ui,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    let mut changed = choices(
        ui,
        &mut session.parameters,
        "mode",
        "Identifier type",
        &["Nano ID", "UUID v4", "UUID v7"],
        mobile,
    );
    let mode = parameter(&session.parameters, "mode", "Nano ID").to_owned();
    ui.add_space(8.0);
    if ui.available_width() >= 560.0 {
        ui.columns(if mode == "Nano ID" { 2 } else { 1 }, |columns| {
            changed |= param(
                &mut columns[0],
                &mut session.parameters,
                "count",
                "Number of IDs (1–10,000)",
                dark,
                mobile,
            );
            if mode == "Nano ID" {
                changed |= param(
                    &mut columns[1],
                    &mut session.parameters,
                    "length",
                    "ID length (4–64)",
                    dark,
                    mobile,
                );
            }
        });
    } else {
        changed |= param(
            ui,
            &mut session.parameters,
            "count",
            "Number of IDs (1–10,000)",
            dark,
            mobile,
        );
        if mode == "Nano ID" {
            changed |= param(
                ui,
                &mut session.parameters,
                "length",
                "ID length (4–64)",
                dark,
                mobile,
            );
        }
    }
    if mode != "Nano ID" {
        ui.horizontal_wrapped(|ui| {
            changed |= toggle(
                ui,
                &mut session.parameters,
                "uppercase",
                "Uppercase",
                false,
                mobile,
            );
            changed |= toggle(
                ui,
                &mut session.parameters,
                "hyphens",
                "Hyphens",
                true,
                mobile,
            );
            changed |= toggle(
                ui,
                &mut session.parameters,
                "braces",
                "Braces",
                false,
                mobile,
            );
        });
    }
    if mode == "UUID v7" {
        ui.collapsing("UUID timestamp", |ui| {
            changed |= param(
                ui,
                &mut session.parameters,
                "reference",
                "Reference instant (blank uses now)",
                dark,
                mobile,
            );
        });
    }
    if changed {
        session.changed();
        session.ids_time.generated = None;
    }
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if primary_action(ui, "Generate IDs", dark, mobile).clicked() {
            let mut parameters = session.parameters.clone();
            parameters.insert("action".into(), "Generate".into());
            actions.run = Some(Request {
                input: String::new(),
                parameters,
            });
            session.ids_time.generated = None;
        }
        if let Some(result) = &session.ids_time.generated {
            let text = value_text(result, "text");
            if form_style::secondary_button(ui, "Copy all IDs", dark, mobile).clicked() {
                actions.copy = Some(text.clone());
            }
            if form_style::secondary_button(ui, "Save IDs", dark, mobile).clicked() {
                actions.save = Some(Output::text(format!("{text}\n")));
            }
        }
    });
    operation_error(ui, session, dark);
    if let Some(result) = &session.ids_time.generated {
        ui.label(format!("{} identifiers", value_text(result, "count")));
        text_view(ui, "Generated IDs", &value_text(result, "text"), 220.0);
        notes(ui, result, dark);
    } else if session.error.is_none() {
        ui.label("Choose a type and generate a fresh batch locally.");
    }
    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    if editor(
        ui,
        "UUID to inspect",
        &mut session.input,
        false,
        128,
        dark,
        mobile,
    ) {
        // Inspection is independent: do not clear or regenerate a generated batch.
        session.revision = session.revision.wrapping_add(1);
        session.unsaved = true;
        session.error = None;
        session.note = None;
        session.ids_time.inspection = None;
        session.ids_time.inspection_error = None;
    }
    if form_style::secondary_button(ui, "Inspect UUID", dark, mobile).clicked() {
        match core::inspect_uuid(&session.input)
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string()))
        {
            Ok(mut value) => {
                if let Some(timestamp) = value["timestamp"].as_str() {
                    let mut request = Request {
                        input: timestamp.into(),
                        parameters: Parameters::new(),
                    };
                    let context = prepare_request("timestamp-converter", &mut request);
                    if let Ok(converted) =
                        core::timestamp_convert(&request.input, &request.parameters)
                        && let Ok(local) = serde_json::from_str::<Value>(&converted.text)
                    {
                        value["localTimestamp"] = local["local"].clone();
                        value["localTimezone"] = local["timezone"].clone();
                        value["hostContext"] = context.into();
                    }
                }
                session.ids_time.inspection = Some(value);
                session.ids_time.inspection_error = None;
            }
            Err(error) => session.ids_time.inspection_error = Some(error),
        }
    }
    if let Some(error) = &session.ids_time.inspection_error {
        ui.colored_label(
            crate::ui_kit::theme(dark, crate::Workspace::Utilities)
                .palette
                .destructive,
            error,
        );
    }
    if let Some(value) = &session.ids_time.inspection {
        ui.label(if value["valid"] == true {
            "Valid UUID structure"
        } else {
            "Invalid UUID structure"
        });
        if value["valid"] == true {
            ui.label(format!("Version: {}", value_text(value, "versionLabel")));
            ui.label(format!("Variant: {}", value_text(value, "variant")));
            if let Some(canonical) = value["canonical"].as_str() {
                copy_value(ui, "canonical UUID", canonical, dark, mobile, actions);
            }
            if let Some(timestamp) = value["timestamp"].as_str() {
                copy_value(ui, "UUID timestamp", timestamp, dark, mobile, actions);
            }
            if let Some(local) = value["localTimestamp"].as_str() {
                ui.label(format!(
                    "Local timezone: {}",
                    value_text(value, "localTimezone")
                ));
                copy_value(ui, "UUID local time", local, dark, mobile, actions);
            }
        }
        notes(ui, value, dark);
    }
}

fn current_seconds() -> String {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(value) => value.as_secs().to_string(),
        Err(value) => format!(
            "-{}",
            value
                .duration()
                .as_secs()
                .saturating_add(u64::from(value.duration().subsec_nanos() != 0))
        ),
    }
}
fn timestamps(
    ui: &mut egui::Ui,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    if session
        .ids_time
        .clock
        .as_ref()
        .is_none_or(|(last, _)| last.elapsed() >= Duration::from_secs(1))
    {
        session.ids_time.clock = Some((Instant::now(), current_seconds()));
    }
    ui.ctx().request_repaint_after(Duration::from_secs(1));
    if let Some((_, seconds)) = &session.ids_time.clock {
        ui.label(
            RichText::new(format!("Current Unix time: {seconds}"))
                .monospace()
                .color(crate::ui_kit::chrome(dark).muted),
        );
    }
    let mut changed = editor(
        ui,
        "Timestamp or date",
        &mut session.input,
        false,
        256,
        dark,
        mobile,
    );
    changed |= choices(
        ui,
        &mut session.parameters,
        "unit",
        "Timestamp unit",
        &[
            "Auto",
            "Seconds",
            "Milliseconds",
            "Microseconds",
            "Nanoseconds",
        ],
        mobile,
    );
    ui.add_space(8.0);
    changed |= timezone_picker(
        ui,
        "Display timezone (blank uses local)",
        session.parameters.entry("timezone".into()).or_default(),
        dark,
        mobile,
    );
    ui.collapsing("Conversion options", |ui| {
        changed |= param(
            ui,
            &mut session.parameters,
            "reference",
            "Reference instant for relative time (blank uses now)",
            dark,
            mobile,
        );
        changed |= choices(
            ui,
            &mut session.parameters,
            "disambiguation",
            "Ambiguous local time",
            &["Reject", "Earlier", "Later"],
            mobile,
        );
    });
    if changed {
        session.changed();
        session.ids_time.forward = None;
    }
    ui.horizontal_wrapped(|ui| {
        if form_style::secondary_button(ui, "Use current time", dark, mobile).clicked() {
            session.input = current_seconds();
            session.parameters.insert("unit".into(), "Seconds".into());
            session.changed();
            session.ids_time.forward = None;
        }
        if primary_action(ui, "Convert timestamp", dark, mobile).clicked() {
            let mut parameters = session.parameters.clone();
            parameters.insert("action".into(), "Convert".into());
            actions.run = Some(Request {
                input: session.input.clone(),
                parameters,
            });
            session.ids_time.forward = None;
            session.ids_time.last_action = "Convert".into();
        }
    });
    if session.ids_time.last_action != "Reverse" {
        operation_error(ui, session, dark);
    }
    if let Some(value) = &session.ids_time.forward {
        ui.add_space(10.0);
        for (label, key) in [
            ("Unix seconds", "seconds"),
            ("Unix milliseconds", "milliseconds"),
            ("ISO 8601 (UTC)", "iso"),
            ("Local time", "local"),
            ("RFC 2822", "rfc2822"),
            ("Relative time", "relative"),
        ] {
            copy_value(ui, label, &value_text(value, key), dark, mobile, actions);
        }
        copy_value(
            ui,
            "Day and ISO week",
            &format!(
                "Day {} · {}-W{}",
                value_text(value, "dayOfYear"),
                value_text(value, "isoWeekYear"),
                value_text(value, "isoWeek")
            ),
            dark,
            mobile,
            actions,
        );
        ui.collapsing("Exact subsecond values", |ui| {
            copy_value(
                ui,
                "Unix microseconds",
                &value_text(value, "microseconds"),
                dark,
                mobile,
                actions,
            );
            copy_value(
                ui,
                "Unix nanoseconds",
                &value_text(value, "nanoseconds"),
                dark,
                mobile,
                actions,
            );
        });
        notes(ui, value, dark);
    }
    zone_controls(ui, session, dark, mobile, actions);
    ui.add_space(16.0);
    ui.separator();
    ui.label(form_style::weighted(ui, "Date to timestamp", 16.0, true));
    let mut reverse_changed = editor(
        ui,
        "Local date and time",
        &mut session.ids_time.reverse_input,
        false,
        128,
        dark,
        mobile,
    );
    ui.label(
        RichText::new("YYYY-MM-DDTHH:mm:ss, with optional fractional seconds")
            .small()
            .color(crate::ui_kit::chrome(dark).muted),
    );
    reverse_changed |= timezone_picker(
        ui,
        "Date timezone (blank uses local)",
        &mut session.ids_time.reverse_zone,
        dark,
        mobile,
    );
    ui.collapsing("Date overlap policy", |ui| {
        let mut parameters = Parameters::from([(
            "disambiguation".into(),
            if session.ids_time.reverse_disambiguation.is_empty() {
                "Reject".into()
            } else {
                session.ids_time.reverse_disambiguation.clone()
            },
        )]);
        if choices(
            ui,
            &mut parameters,
            "disambiguation",
            "Ambiguous date",
            &["Reject", "Earlier", "Later"],
            mobile,
        ) {
            session.ids_time.reverse_disambiguation = parameters["disambiguation"].clone();
            reverse_changed = true;
        }
    });
    if reverse_changed {
        session.changed();
        session.ids_time.reverse = None;
        session.ids_time.last_action = "Reverse".into();
    }
    if session.ids_time.last_action == "Reverse" {
        operation_error(ui, session, dark);
    }
    if primary_action(ui, "Convert date", dark, mobile).clicked() {
        let mut parameters = session.parameters.clone();
        parameters.insert("action".into(), "Reverse".into());
        parameters.insert("timezone".into(), session.ids_time.reverse_zone.clone());
        parameters.insert(
            "disambiguation".into(),
            if session.ids_time.reverse_disambiguation.is_empty() {
                "Reject".into()
            } else {
                session.ids_time.reverse_disambiguation.clone()
            },
        );
        actions.run = Some(Request {
            input: session.ids_time.reverse_input.clone(),
            parameters,
        });
        session.ids_time.reverse = None;
    }
    if let Some(value) = &session.ids_time.reverse {
        for (label, key) in [
            ("Date Unix seconds", "seconds"),
            ("Date Unix milliseconds", "milliseconds"),
            ("Date ISO 8601", "iso"),
        ] {
            copy_value(ui, label, &value_text(value, key), dark, mobile, actions);
        }
        notes(ui, value, dark);
    }
}
fn zone_controls(
    ui: &mut egui::Ui,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    ui.add_space(10.0);
    ui.collapsing("Additional timezones", |ui| {
        let mut zones: Vec<String> = parameter(
            &session.parameters,
            "zones",
            "UTC,America/Los_Angeles,America/New_York,Europe/London,Europe/Berlin",
        )
        .split(',')
        .map(str::trim)
        .filter(|z| !z.is_empty())
        .map(str::to_owned)
        .collect();
        let mut seen = std::collections::HashSet::new();
        zones.retain(|zone| seen.insert(zone.clone()));
        let mut removed = None;
        for (index, zone) in zones.iter().enumerate() {
            ui.push_id(zone, |ui| {
                ui.add(egui::Label::new(form_style::weighted(ui, zone, 13.0, true)).wrap());
                let remove_name = format!("Remove {zone}");
                let remove = form_style::secondary_button(ui, "Remove", dark, mobile)
                    .on_hover_text(&remove_name);
                remove.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &remove_name)
                });
                if remove.clicked() {
                    removed = Some(index);
                }
                if let Some(values) = session
                    .ids_time
                    .forward
                    .as_ref()
                    .and_then(|v| v["zones"].as_array())
                {
                    if let Some(value) =
                        values.iter().find(|v| v["timezone"].as_str() == Some(zone))
                    {
                        let local = value_text(value, "local");
                        ui.add(
                            egui::Label::new(RichText::new(&local).monospace())
                                .wrap()
                                .selectable(true),
                        );
                        let copy_name = format!("Copy time in {zone}");
                        let copy = form_style::secondary_button(ui, "Copy time", dark, mobile)
                            .on_hover_text(&copy_name);
                        copy.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                ui.is_enabled(),
                                &copy_name,
                            )
                        });
                        if copy.clicked() {
                            actions.copy = Some(local);
                        }
                        ui.add_space(8.0);
                    }
                }
            });
        }
        timezone_picker(
            ui,
            "Add IANA timezone",
            &mut session.ids_time.zone_query,
            dark,
            mobile,
        );
        let mut changed = false;
        if form_style::secondary_button(ui, "Add timezone", dark, mobile).clicked() {
            let zone = session.ids_time.zone_query.trim();
            let configured = parameter(&session.parameters, "timezone", "").trim();
            let local = if configured.is_empty() {
                iana_time_zone::get_timezone()
                    .ok()
                    .filter(|zone| core::validate_cron_timezone(zone).is_ok())
                    .unwrap_or_else(|| "UTC".into())
            } else {
                configured.into()
            };
            match add_timezone(&mut zones, zone, &local) {
                Ok(added) => {
                    changed |= added;
                    session.ids_time.zone_query.clear();
                }
                Err(error) => session.error = Some(error),
            }
            session.ids_time.last_action = "Convert".into();
        }
        if let Some(index) = removed {
            zones.remove(index);
            changed = true;
        }
        if changed {
            session.parameters.insert("zones".into(), zones.join(","));
            session.changed();
            session.ids_time.forward = None;
        }
    });
}

pub(super) fn add_timezone(
    zones: &mut Vec<String>,
    candidate: &str,
    local: &str,
) -> Result<bool, String> {
    let candidate = candidate.trim();
    core::validate_cron_timezone(candidate)?;
    if zones.iter().any(|old| old == candidate) {
        return Ok(false);
    }
    let mut distinct: std::collections::HashSet<&str> = zones.iter().map(String::as_str).collect();
    distinct.insert(local);
    distinct.insert(candidate);
    if distinct.len() > 32 {
        return Err(
            "Compare at most 32 distinct timezones, including the display timezone.".into(),
        );
    }
    zones.push(candidate.into());
    Ok(true)
}

fn regex(
    ui: &mut egui::Ui,
    session: &mut Session,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    let mut changed = editor(
        ui,
        "Regular expression",
        session.parameters.entry("pattern".into()).or_default(),
        false,
        4096,
        dark,
        mobile,
    );
    let current_flags = parameter(&session.parameters, "flags", "g").to_owned();
    let mut flags = current_flags.clone();
    ui.scope(|ui| {
        checkbox_style(ui, mobile);
        ui.horizontal_wrapped(|ui| {
            for (flag, label) in [
                ('g', "g · Global"),
                ('i', "i · Ignore case"),
                ('m', "m · Multiline"),
                ('s', "s · Dot all"),
                ('u', "u · Unicode"),
                ('y', "y · Sticky"),
            ] {
                let mut selected = flags.contains(flag);
                if ui.add(egui::Checkbox::new(&mut selected, label)).changed() {
                    flags.retain(|c| c != flag);
                    if selected {
                        flags.push(flag);
                    }
                }
            }
        });
    });
    if flags != current_flags {
        // Canonical order keeps equivalent selections stable in copied literals.
        session.parameters.insert(
            "flags".into(),
            "gimsuy"
                .chars()
                .filter(|flag| flags.contains(*flag))
                .collect(),
        );
        changed = true;
    }
    changed |= toggle(
        ui,
        &mut session.parameters,
        "replace",
        "Replace matches",
        false,
        mobile,
    );
    if parameter(&session.parameters, "replace", "No") == "Yes" {
        changed |= editor(
            ui,
            "Replacement text",
            session.parameters.entry("replacement".into()).or_default(),
            false,
            4096,
            dark,
            mobile,
        );
        ui.label(RichText::new("Use $1 for a numbered group, $<name> for a named group, or $& for the whole match.").small().color(crate::ui_kit::chrome(dark).muted));
    }
    ui.add_space(8.0);
    changed |= editor(
        ui,
        "Test text",
        &mut session.input,
        true,
        64 * 1024,
        dark,
        mobile,
    );
    ui.horizontal_wrapped(|ui| {
        if form_style::secondary_button(ui, "Open text file", dark, mobile).clicked() {
            actions.import = true;
        }
        if form_style::secondary_button(ui, "Clear test text", dark, mobile).clicked()
            && !session.input.is_empty()
        {
            session.input.clear();
            changed = true;
        }
    });
    if changed {
        session.changed();
        session.ids_time.regex = None;
        session.ids_time.regex_page = 0;
    }
    ui.horizontal_wrapped(|ui| {
        if primary_action(ui, "Test pattern", dark, mobile).clicked() {
            let mut parameters = session.parameters.clone();
            parameters.insert("action".into(), "Test".into());
            actions.run = Some(Request {
                input: session.input.clone(),
                parameters,
            });
            session.ids_time.regex = None;
            session.ids_time.regex_page = 0;
        }
        if let Some(value) = &session.ids_time.regex {
            if let Some(literal) = value["literal"].as_str() {
                if form_style::secondary_button(ui, "Copy regex literal", dark, mobile).clicked() {
                    actions.copy = Some(literal.into());
                }
            }
        }
    });
    operation_error(ui, session, dark);
    if let Some(value) = &session.ids_time.regex {
        if let Some(replacement) = value.get("replacement").filter(|v| !v.is_null()) {
            ui.add_space(10.0);
            text_view(
                ui,
                "Replacement result",
                &value_text(replacement, "text"),
                180.0,
            );
            copy_regex_text(ui, "replacement", replacement, dark, mobile, actions);
        }
        if let Some(matches) = value["matches"].as_array() {
            let count = matches.len();
            ui.add_space(10.0);
            ui.label(form_style::weighted(
                ui,
                format!(
                    "{count} match{}{}",
                    if count == 1 { "" } else { "es" },
                    if value["truncated"] == true {
                        " shown; result limit reached"
                    } else {
                        ""
                    }
                ),
                15.0,
                true,
            ));
            ui.label(
                RichText::new("Positions are zero-based UTF-16 code units; the end is exclusive.")
                    .small()
                    .color(crate::ui_kit::chrome(dark).muted),
            );
            let page_count = count.div_ceil(12).max(1);
            session.ids_time.regex_page = session.ids_time.regex_page.min(page_count - 1);
            if page_count > 1 {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            session.ids_time.regex_page > 0,
                            egui::Button::new("Previous matches"),
                        )
                        .clicked()
                    {
                        session.ids_time.regex_page -= 1;
                    }
                    ui.label(format!(
                        "Page {} of {page_count}",
                        session.ids_time.regex_page + 1
                    ));
                    if ui
                        .add_enabled(
                            session.ids_time.regex_page + 1 < page_count,
                            egui::Button::new("Next matches"),
                        )
                        .clicked()
                    {
                        session.ids_time.regex_page += 1;
                    }
                });
            }
            for (index, matched) in matches
                .iter()
                .enumerate()
                .skip(session.ids_time.regex_page * 12)
                .take(12)
            {
                ui.push_id(("regex-match", index), |ui| {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(form_style::weighted(
                            ui,
                            format!("Match {}", index + 1),
                            13.0,
                            true,
                        ));
                        ui.label(format!(
                            "{} → {}",
                            value_text(matched, "start"),
                            value_text(matched, "end")
                        ));
                    });
                    let text = value_text(matched, "text");
                    if text.is_empty() {
                        ui.label("Empty match");
                    } else {
                        text_view(ui, &format!("Matched text {}", index + 1), &text, 120.0);
                    }
                    copy_regex_text(
                        ui,
                        &format!("match {}", index + 1),
                        matched,
                        dark,
                        mobile,
                        actions,
                    );
                    let captures = matched["captures"].as_array();
                    let groups = matched["groups"].as_object();
                    if captures.is_some_and(|v| !v.is_empty())
                        || groups.is_some_and(|v| !v.is_empty())
                    {
                        ui.collapsing(format!("Capture groups for match {}", index + 1), |ui| {
                            if let Some(captures) = captures {
                                for capture in captures {
                                    capture_row(
                                        ui,
                                        &format!("Group {}", value_text(capture, "index")),
                                        capture,
                                        dark,
                                        mobile,
                                        actions,
                                    );
                                }
                            }
                            if let Some(groups) = groups {
                                for (name, capture) in groups {
                                    capture_row(
                                        ui,
                                        &format!("Named group {name}"),
                                        capture,
                                        dark,
                                        mobile,
                                        actions,
                                    );
                                }
                            }
                        });
                    }
                });
            }
            if matches.is_empty() && !parameter(&session.parameters, "pattern", "").is_empty() {
                ui.label("No matches. Adjust the pattern, flags or test text.");
            }
        }
        notes(ui, value, dark);
    } else if session.error.is_none() {
        ui.label("Test the expression to see matches and captures.");
    }
    ui.add_space(16.0);
    regex_library(ui, session, dark, mobile);
    ui.collapsing("Regex cheatsheet", |ui| {
        for (syntax, description) in [
            (
                ".",
                "Any character except line endings; s includes line endings.",
            ),
            (r"\d \D", "ASCII digit, or anything except an ASCII digit."),
            (
                r"\w \W",
                "Word character, or its complement; Unicode case folding can affect i + u.",
            ),
            (r"\s \S", "Whitespace, or a non-whitespace character."),
            (
                "[abc] [^abc]",
                "A character in the set, or outside the set.",
            ),
            (
                "* + ? {m,n}",
                "Zero or more, one or more, optional, or a counted repetition.",
            ),
            (
                "*? +? ?? {m,n}?",
                "Lazy repetition: prefer the shortest successful match.",
            ),
            ("^ $", "Start and end; m also enables line boundaries."),
            (
                r"\b \B",
                "Word boundary, or a position that is not a word boundary.",
            ),
            (
                "(text) (?<name>text) (?:text)",
                "Numbered capture, named capture, or noncapturing group.",
            ),
            ("(?=text) (?!text)", "Positive and negative lookahead."),
            ("(?<=text) (?<!text)", "Positive and negative lookbehind."),
            (r"\1 \k<name>", "Match a previously captured group again."),
            (
                "$1 $<name> $& $$",
                "Replacement: numbered group, named group, full match, literal dollar.",
            ),
        ] {
            ui.label(RichText::new(syntax).monospace());
            ui.add(egui::Label::new(description).wrap());
            ui.add_space(6.0);
        }
    });
}

fn copy_regex_text(
    ui: &mut egui::Ui,
    label: &str,
    value: &Value,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    if value["textLossless"] == false {
        ui.add(egui::Label::new("This match contains an unpaired UTF-16 surrogate. The display uses a replacement character; copy code units to preserve it exactly.").wrap());
        if form_style::secondary_button(ui, &format!("Copy {label} UTF-16"), dark, mobile).clicked()
        {
            actions.copy = Some(value["utf16"].to_string());
        }
    } else if form_style::secondary_button(ui, &format!("Copy {label}"), dark, mobile).clicked() {
        actions.copy = value["text"].as_str().map(str::to_owned);
    }
}

fn capture_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &Value,
    dark: bool,
    mobile: bool,
    actions: &mut Actions,
) {
    ui.push_id(label, |ui| {
        ui.label(form_style::weighted(ui, label, 12.0, true));
        if value.get("text").is_none_or(Value::is_null) {
            ui.label("Not participating in this match");
        } else {
            ui.label(format!(
                "{} → {}",
                value_text(value, "start"),
                value_text(value, "end")
            ));
            text_view(
                ui,
                &format!("{label} text"),
                &value_text(value, "text"),
                96.0,
            );
            copy_regex_text(ui, label, value, dark, mobile, actions);
        }
    });
}

fn apply_pattern(session: &mut Session, id: &str, sample: bool) {
    let Some(entry) = core::regex_library().iter().find(|entry| entry.id == id) else {
        return;
    };
    session
        .parameters
        .insert("pattern".into(), entry.pattern.into());
    session
        .parameters
        .insert("flags".into(), entry.flags.into());
    session.parameters.insert("replace".into(), "No".into());
    if sample {
        session.input = entry.sample.into();
    }
    session.changed();
    session.ids_time.regex = None;
    session.ids_time.regex_page = 0;
    session.ids_time.pending_pattern = None;
}

fn regex_library(ui: &mut egui::Ui, session: &mut Session, dark: bool, mobile: bool) {
    egui::CollapsingHeader::new("Pattern library")
        .default_open(true)
        .show(ui, |ui| {
            editor(
                ui,
                "Find a pattern",
                &mut session.ids_time.library_query,
                false,
                1024,
                dark,
                mobile,
            );
            if let Some(id) = session.ids_time.pending_pattern.clone() {
                if let Some(entry) = core::regex_library().iter().find(|entry| entry.id == id) {
                    ui.label(format!(
                        "Use {} with your current text, or replace it with its sample?",
                        entry.name
                    ));
                    ui.horizontal_wrapped(|ui| {
                        if form_style::secondary_button(ui, "Use pattern, keep text", dark, mobile)
                            .clicked()
                        {
                            apply_pattern(session, &id, false);
                        }
                        if form_style::secondary_button(ui, "Use pattern and sample", dark, mobile)
                            .clicked()
                        {
                            apply_pattern(session, &id, true);
                        }
                        if form_style::secondary_button(ui, "Keep current pattern", dark, mobile)
                            .clicked()
                        {
                            session.ids_time.pending_pattern = None;
                        }
                    });
                }
            }
            let query = session.ids_time.library_query.to_lowercase();
            let entries: Vec<_> = core::regex_library()
                .iter()
                .filter(|entry| {
                    query.is_empty()
                        || format!("{} {} {}", entry.name, entry.description, entry.pattern)
                            .to_lowercase()
                            .contains(&query)
                })
                .collect();
            if entries.is_empty() {
                ui.label("No patterns match this search.");
            }
            for entry in entries {
                ui.push_id(entry.id, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(form_style::weighted(ui, entry.name, 13.0, true));
                        if form_style::secondary_button(
                            ui,
                            &format!("Use {}", entry.name),
                            dark,
                            mobile,
                        )
                        .clicked()
                        {
                            session.ids_time.pending_pattern = Some(entry.id.into());
                        }
                    });
                    ui.add(egui::Label::new(entry.description).wrap());
                    ui.add(
                        egui::Label::new(RichText::new(entry.pattern).monospace())
                            .wrap()
                            .selectable(true),
                    );
                    ui.add_space(10.0);
                });
            }
        });
}
