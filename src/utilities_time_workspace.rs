//! Native time controls. No clock, filesystem, clipboard,
//! audio, core execution or repaint loop lives in this module.
//! Host maps intents to pure computations/timing state, then supplies snapshots.
use egui::{Color32, FontId, RichText, Ui, vec2};
use polymath_local_tools::time_timing::{TimingView, display_ns};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Converter,
    WorldClock,
    Relative,
    Countdown,
    Stopwatch,
}
impl Route {
    pub fn id(self) -> &'static str {
        match self {
            Self::Converter => "timezone-converter",
            Self::WorldClock => "world-clock",
            Self::Relative => "relative-time",
            Self::Countdown => "countdown-timer",
            Self::Stopwatch => "stopwatch",
        }
    }
    fn comparison(self) -> bool {
        matches!(self, Self::Converter | Self::WorldClock)
    }
}

/// Construct using the existing app fonts/chrome/accent; no new global theme.
pub struct Theme {
    pub surface: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub accent: Color32,
    pub error: Color32,
    pub body: FontId,
    pub heading: FontId,
    pub digits: FontId,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub live: bool,
    pub date: String,
    pub time: String,
    pub source_zone: String,
    pub zones: Vec<String>,
    pub add_zone: String,
    pub policy: String,
    pub reference: String,
    pub event: String,
    /// Exact API target survives display at civil-second resolution until edited.
    pub exact_target: Option<String>,
}
/// Values originate in core::initialize plus host local-zone fallback metadata.
/// Host formats civil input without an offset; no string truncation guesses here.
pub struct Initial {
    pub draft: Draft,
    pub local_zone_notice: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingSettings {
    pub minutes: u32,
    pub seconds: u32,
    pub focus_minutes: u32,
    pub short_minutes: u32,
    pub long_minutes: u32,
    pub sound: bool,
}
impl Default for TimingSettings {
    fn default() -> Self {
        Self {
            minutes: 5,
            seconds: 0,
            focus_minutes: 25,
            short_minutes: 5,
            long_minutes: 15,
            sound: true,
        }
    }
}
#[derive(Clone, Debug)]
pub enum TimingIntent {
    Toggle,
    Lap,
    Reset { confirmed: bool },
    Switch { mode: String, confirmed: bool },
    Configure(TimingSettings),
    Sound(bool),
}
#[derive(Clone, Debug)]
pub struct ComputeRequest {
    pub id: &'static str,
    pub revision: u64,
    pub reference: String,
    pub draft: Draft,
}
impl ComputeRequest {
    /// Civil target resolution occurs in the host through pure resolve_local().
    /// No local value is passed off as an already resolved instant.
    pub fn core_request(&self, resolved_target: Option<&str>) -> Result<Value, &'static str> {
        if matches!(self.id, "timezone-converter" | "world-clock") {
            let mut request = json!({"mode":if self.draft.live {"Live"} else {"Fixed"},
                "sourceZone":self.draft.source_zone,"zones":self.draft.zones,
                "disambiguation":self.draft.policy});
            if self.draft.live {
                request["reference"] = self.reference.clone().into();
            } else {
                request["local"] = format!("{}T{}", self.draft.date, self.draft.time).into();
            }
            Ok(request)
        } else {
            let target =
                resolved_target.ok_or("Resolve the civil target before computing this result")?;
            let mut request =
                json!({"target":target,"reference":self.reference,"zone":self.draft.source_zone});
            if self.id == "countdown-timer" {
                request["label"] = self.draft.event.clone().into();
            }
            Ok(request)
        }
    }
}
pub struct Export {
    pub filename: &'static str,
    pub text: String,
}
#[derive(Default)]
pub struct Actions {
    pub compute: Option<ComputeRequest>,
    pub timing: Vec<TimingIntent>,
    pub copy: Option<String>,
    pub save: Option<Export>,
    /// Host captures current UTC once and resolves it in the selected zone.
    /// It must preserve Fixed mode for Converter, never enable Live implicitly.
    pub capture_current: bool,
    pub changed: bool,
}
/// A worker result belongs to one exact draft revision; stale outputs disappear.
pub struct Computed {
    pub revision: u64,
    pub value: Value,
    pub error: Option<String>,
}
pub struct Frame<'a> {
    pub export_busy: bool,
    pub reference_utc: &'a str,
    /// Same injected instant, rendered by the host in the selected source zone.
    pub live_date: &'a str,
    pub live_time: &'a str,
    pub available_zones: &'a [String],
    pub tzdb: &'a str,
    pub result: Option<&'a Computed>,
    pub timing: Option<TimingView<'a>>,
    pub timing_error: Option<&'a str>,
    pub allow_shortcuts: bool,
    pub audio_notice: Option<&'a str>,
}
#[derive(Clone)]
enum Pending {
    Reset,
    Switch(String),
    ChangeSettings,
}
pub struct State {
    pub route: Route,
    pub draft: Draft,
    pub revision: u64,
    pub settings: TimingSettings,
    local_zone_notice: Option<String>,
    source_search: String,
    add_search: String,
    feedback: Option<String>,
    pending: Option<Pending>,
}
impl State {
    pub fn new(route: Route, initial: Initial) -> Self {
        Self {
            route,
            draft: initial.draft,
            revision: 0,
            settings: TimingSettings::default(),
            local_zone_notice: initial.local_zone_notice,
            source_search: String::new(),
            add_search: String::new(),
            feedback: None,
            pending: None,
        }
    }
    pub fn request(&self, host_reference: &str) -> ComputeRequest {
        ComputeRequest {
            id: self.route.id(),
            revision: self.revision,
            reference: if self.draft.live {
                host_reference.into()
            } else {
                self.draft.reference.clone()
            },
            draft: self.draft.clone(),
        }
    }
    /// Host calls this after capturing Now or externally changing a draft.
    /// Never reset revisions to zero while old jobs may still finish.
    pub fn replace_draft(&mut self, draft: Draft) -> Result<(), &'static str> {
        let revision = self
            .revision
            .checked_add(1)
            .ok_or("Draft revision exhausted")?;
        self.draft = draft;
        self.revision = revision;
        Ok(())
    }
}
fn prose(ui: &mut Ui, text: &str, t: &Theme) {
    // Parent columns justify their children; keep prose naturally left aligned.
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.body.clone()).color(t.muted)).wrap());
    });
}
fn heading(ui: &mut Ui, text: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.heading.clone()).color(t.ink)).wrap());
    });
}
fn action(
    ui: &mut Ui,
    label: &str,
    primary: bool,
    enabled: bool,
    t: &Theme,
    narrow: bool,
) -> egui::Response {
    let is_export = label.starts_with("Copy ") || label.starts_with("Save ");
    let export_busy = ui
        .data(|d| d.get_temp::<bool>(egui::Id::new("time-export-busy")))
        .unwrap_or(false);
    let r = ui.add_enabled(
        enabled && !(is_export && export_busy),
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(if primary {
            t.surface
        } else {
            t.ink
        }))
        .fill(if primary { t.accent } else { t.surface })
        .stroke(egui::Stroke::new(
            1.0,
            if primary { t.accent } else { t.outline },
        ))
        .min_size(vec2(0.0, if narrow { 48.0 } else { 36.0 })),
    );
    if r.has_focus() {
        ui.painter().rect_stroke(
            r.rect,
            6,
            egui::Stroke::new(2.0, t.accent),
            egui::StrokeKind::Inside,
        );
    }
    r
}
fn text_field(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut String,
    hint: &str,
    t: &Theme,
    narrow: bool,
) -> bool {
    let label = ui.label(RichText::new(label).font(t.body.clone()).color(t.ink));
    let r = ui.add_sized(
        [ui.available_width(), if narrow { 48.0 } else { 36.0 }],
        egui::TextEdit::singleline(value)
            .id_source(id)
            .char_limit(256)
            .hint_text(hint),
    );
    let r = r.labelled_by(label.id);
    ui.painter().rect_stroke(
        r.rect,
        6,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    r.changed()
}
fn choice(ui: &mut Ui, label: &str, selected: bool, t: &Theme, narrow: bool) -> bool {
    let r = action(ui, label, false, true, t, narrow);
    if selected {
        ui.painter().rect_stroke(
            r.rect,
            6,
            egui::Stroke::new(2.0, t.accent),
            egui::StrokeKind::Inside,
        );
    }
    r.clicked()
}
fn civil_fields(ui: &mut Ui, draft: &mut Draft, t: &Theme, narrow: bool) -> bool {
    let mut changed = false;
    // Stacked labels avoid fractional widths and horizontal overflow at 125%.
    changed |= text_field(
        ui,
        "time-date",
        "Date",
        &mut draft.date,
        "YYYY-MM-DD",
        t,
        narrow,
    );
    changed |= text_field(
        ui,
        "time-time",
        "Time",
        &mut draft.time,
        "HH:MM[:SS]",
        t,
        narrow,
    );
    changed
}
fn zone_picker(
    ui: &mut Ui,
    id: &str,
    label: &str,
    current: &mut String,
    search: &mut String,
    zones: &[String],
    t: &Theme,
    narrow: bool,
) -> bool {
    let mut changed = false;
    heading(ui, label, t);
    ui.add(egui::Label::new(current.as_str()).wrap());
    egui::CollapsingHeader::new(format!("Choose {label}"))
        .id_salt(id)
        .show(ui, |ui| {
            text_field(
                ui,
                &format!("{id}-search"),
                "Find a time zone",
                search,
                "City or IANA name",
                t,
                narrow,
            );
            let needle = search.trim().to_lowercase();
            let matches: Vec<&String> = zones
                .iter()
                .filter(|z| z.to_lowercase().contains(&needle))
                .collect();
            if matches.is_empty() {
                prose(ui, "No matching time zones", t);
            }
            egui::ScrollArea::vertical()
                .id_salt((id, "matches"))
                .max_height(240.0)
                .show(ui, |ui| {
                    for zone in matches {
                        let response = ui.add(
                            egui::Button::new(
                                egui::RichText::new(zone.as_str()).font(t.body.clone()),
                            )
                            .selected(current == zone)
                            .wrap()
                            .min_size(vec2(0.0, if narrow { 48.0 } else { 36.0 })),
                        );
                        if response.clicked() {
                            *current = zone.clone();
                            changed = true;
                        }
                    }
                });
        });
    changed
}
fn policy(ui: &mut Ui, draft: &mut Draft, t: &Theme, narrow: bool) {
    egui::CollapsingHeader::new("Clock-change resolution").id_salt("time-resolution").show(ui,|ui|{
        ui.horizontal_wrapped(|ui|for value in ["Reject","Earlier","Later"]{
            if choice(ui,value,draft.policy==value,t,narrow){draft.policy=value.into();}
        });
        prose(ui,"Reject ambiguous or missing local times. Earlier/Later explicitly resolves a clock change; a gap may shift the resulting civil time.",t);
    });
}
fn value(v: &Value, key: &str) -> String {
    match &v[key] {
        Value::String(s) => s.clone(),
        Value::Null => "—".into(),
        other => other.to_string(),
    }
}
fn components(ui: &mut Ui, v: &Value, t: &Theme) {
    ui.horizontal_wrapped(|ui| {
        for (key, label) in [
            ("days", "days"),
            ("hours", "hours"),
            ("minutes", "minutes"),
            ("seconds", "seconds"),
        ] {
            ui.vertical(|ui| {
                heading(ui, &value(v, key), t);
                prose(ui, label, t);
            });
        }
    });
}
fn export_actions(
    ui: &mut Ui,
    copy_label: &str,
    text: &str,
    filename: &'static str,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    ui.horizontal_wrapped(|ui| {
        if action(ui, copy_label, false, true, t, narrow).clicked() {
            a.copy = Some(text.into());
        }
        if action(ui, "Save snapshot", false, true, t, narrow).clicked() {
            a.save = Some(Export {
                filename,
                text: text.into(),
            });
        }
    });
}
fn comparison_results(
    ui: &mut Ui,
    state: &mut State,
    result: &Value,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    let utc = value(result, "utc");
    heading(ui, "Same moment", t);
    prose(ui, &utc, t);
    let mut snapshot = format!("UTC\t{utc}");
    let rows: Vec<&Value> = std::iter::once(&result["source"])
        .chain(result["rows"].as_array().into_iter().flatten())
        .collect();
    let mut remove = None;
    prose(
        ui,
        &format!("{} zones · scroll to compare all times", rows.len()),
        t,
    );
    let mut draw_rows = |ui: &mut Ui| {
        for (index, row) in rows.iter().enumerate() {
            let response = ui
                .push_id(index, |ui| {
                    let zone = value(row, "zone");
                    let local = value(row, "local");
                    ui.separator();
                    heading(ui, &zone, t);
                    ui.add(
                        egui::Label::new(
                            RichText::new(value(row, "time"))
                                .font(t.digits.clone())
                                .color(t.ink),
                        )
                        .wrap(),
                    );
                    prose(
                        ui,
                        &format!(
                            "{} · {} · UTC{}",
                            value(row, "weekday"),
                            value(row, "date"),
                            value(row, "offset")
                        ),
                        t,
                    );
                    prose(
                        ui,
                        if index == 0 {
                            "Source zone"
                        } else {
                            row["dayStatus"].as_str().unwrap_or("Status unavailable")
                        },
                        t,
                    );
                    ui.horizontal_wrapped(|ui| {
                        let copy_name = format!("Copy full local time in {zone}");
                        let copy = action(ui, "Copy time", false, true, t, narrow)
                            .on_hover_text(&copy_name);
                        copy.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                ui.is_enabled(),
                                &copy_name,
                            )
                        });
                        if copy.clicked() {
                            a.copy = Some(format!("{local} [{zone}]"));
                        }
                        if index > 0 {
                            let remove_name = format!("Remove {zone}");
                            let button = action(ui, "Remove", false, true, t, narrow)
                                .on_hover_text(&remove_name);
                            button.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    ui.is_enabled(),
                                    &remove_name,
                                )
                            });
                            if button.clicked() {
                                remove = Some(zone.clone());
                            }
                        }
                    });
                    snapshot.push_str(&format!("\n{zone}\t{local}\t{}", value(row, "dayStatus")));
                })
                .response;
            #[cfg(test)]
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("time-zone-row", value(row, "zone"))),
                    response.rect,
                )
            });
            #[cfg(not(test))]
            let _ = response;
        }
    };
    if narrow {
        // At most 33 rows including source. Use the page scroll on narrow views,
        // avoiding a nested area that collapses below a partial first row.
        draw_rows(ui);
    } else {
        egui::ScrollArea::vertical()
            .id_salt("time-zone-results")
            .min_scrolled_height(300.0)
            .max_height(460.0)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, draw_rows);
    }

    if let Some(zone) = remove {
        state.draft.zones.retain(|z| z != &zone);
    }
    ui.horizontal_wrapped(|ui| {
        if action(ui, "Copy UTC ISO", false, true, t, narrow).clicked() {
            a.copy = Some(utc);
        }
        if action(ui, "Save comparison", false, true, t, narrow).clicked() {
            a.save = Some(Export {
                filename: "time-zones.tsv",
                text: snapshot,
            });
        }
    });
    let resolution = value(result, "resolution");
    if matches!(resolution.as_str(), "gap" | "fold") {
        prose(
            ui,
            &format!(
                "Clock-change resolution: {resolution}. Compare the resulting local time with your entered value."
            ),
            t,
        );
    }
}
fn date_results(
    ui: &mut Ui,
    route: Route,
    result: &Value,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    if route == Route::Relative {
        let phrase = value(&result["relative"], "phrase");
        heading(ui, &phrase, t);
        prose(ui, &value(result, "direction"), t);
        components(ui, &result["components"], t);
        prose(
            ui,
            &format!("Signed seconds: {}", value(result, "signedSeconds")),
            t,
        );
        prose(
            ui,
            &format!("Absolute hours: {}", value(result, "absoluteTotalHours")),
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Copy phrase", false, true, t, narrow).clicked() {
                a.copy = Some(phrase.clone());
            }
        });
        let exact = format!(
            "{phrase}\nSigned seconds: {}\nNanoseconds: {}\nAbsolute hours: {}",
            value(result, "signedSeconds"),
            value(result, "signedNanoseconds"),
            value(result, "absoluteTotalHours")
        );
        export_actions(
            ui,
            "Copy details",
            &exact,
            "relative-time.txt",
            a,
            t,
            narrow,
        );
        prose(
            ui,
            "Exact days are 24-hour durations. Wording uses approximate 30-day months and 365-day years, rounded symmetrically.",
            t,
        );
    } else {
        let status = match result["state"].as_str() {
            Some("elapsed") => "Since",
            Some("reached") => "Reached",
            _ => "Until",
        };
        let label = value(result, "label");
        heading(ui, &format!("{status} {label}"), t);
        components(ui, &result["components"], t);
        prose(ui, &format!("Target: {}", value(result, "targetLocal")), t);
        prose(
            ui,
            &format!("Weekdays remaining: {}", value(result, "weekdaysRemaining")),
            t,
        );
        prose(
            ui,
            "Monday–Friday dates from the reference date up to the target date; holidays are not excluded.",
            t,
        );
        let exact = format!(
            "{status} {label}\nTarget: {}\nSigned seconds: {}\nWeekdays remaining: {}",
            value(result, "targetLocal"),
            value(result, "signedSeconds"),
            value(result, "weekdaysRemaining")
        );
        export_actions(ui, "Copy countdown", &exact, "countdown.txt", a, t, narrow);
    }
    if let Some(kind) = result["civilResolution"]["kind"]
        .as_str()
        .filter(|kind| matches!(*kind, "gap" | "fold"))
    {
        prose(
            ui,
            &format!(
                "Clock-change resolution: {kind}. Resolved target: {}",
                value(&result["civilResolution"], "local")
            ),
            t,
        );
    }
}
fn computation_inputs(
    ui: &mut Ui,
    state: &mut State,
    frame: &Frame<'_>,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    if state.route.comparison() {
        ui.horizontal_wrapped(|ui| {
            for (live, title) in [(true, "Live"), (false, "Fixed moment")] {
                if choice(ui, title, state.draft.live == live, t, narrow) {
                    if state.draft.live && !live {
                        state.draft.date = frame.live_date.into();
                        state.draft.time = frame.live_time.into();
                    }
                    state.draft.live = live;
                }
            }
        });
        if state.draft.live {
            let mut shown = state.draft.clone();
            shown.date = frame.live_date.into();
            shown.time = frame.live_time.into();
            if civil_fields(ui, &mut shown, t, narrow) {
                state.draft.date = shown.date;
                state.draft.time = shown.time;
                state.draft.live = false;
            }
        } else {
            civil_fields(ui, &mut state.draft, t, narrow);
        }
        zone_picker(
            ui,
            "source-zone",
            "Source zone",
            &mut state.draft.source_zone,
            &mut state.source_search,
            frame.available_zones,
            t,
            narrow,
        );
        prose(
            ui,
            if state.draft.live {
                "Live: zones display one shared current instant."
            } else {
                "Fixed: changing the source zone reinterprets these civil fields."
            },
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Use current time", false, true, t, narrow).clicked() {
                a.capture_current = true;
            }
        });
        policy(ui, &mut state.draft, t, narrow);
    } else {
        if state
            .draft
            .exact_target
            .as_ref()
            .is_some_and(|target| target.contains('.'))
        {
            prose(
                ui,
                "The exact target retains its fractional seconds. Editing its date, time or zone uses the displayed second precision.",
                t,
            );
        }
        if state.route == Route::Countdown {
            text_field(
                ui,
                "countdown-event",
                "Event",
                &mut state.draft.event,
                "Event name",
                t,
                narrow,
            );
        }
        civil_fields(ui, &mut state.draft, t, narrow);
        egui::CollapsingHeader::new("Reference and time zone")
            .id_salt("time-reference")
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (live, title) in [(true, "Live now"), (false, "Fixed reference")] {
                        if choice(ui, title, state.draft.live == live, t, narrow) {
                            if state.draft.live && !live {
                                state.draft.reference = frame.reference_utc.into();
                            }
                            state.draft.live = live;
                        }
                    }
                });
                if !state.draft.live {
                    text_field(
                        ui,
                        "time-reference-iso",
                        "Reference instant",
                        &mut state.draft.reference,
                        "YYYY-MM-DDTHH:MM:SSZ",
                        t,
                        narrow,
                    );
                }
                zone_picker(
                    ui,
                    "target-zone",
                    "Target zone",
                    &mut state.draft.source_zone,
                    &mut state.source_search,
                    frame.available_zones,
                    t,
                    narrow,
                );
                policy(ui, &mut state.draft, t, narrow);
            });
        prose(
            ui,
            if state.draft.live {
                "Reference: live now"
            } else {
                "Reference: fixed — this result will not tick"
            },
            t,
        );
    }
    if let Some(notice) = &state.local_zone_notice {
        prose(ui, notice, t);
    }
    let title = if state.route.comparison() {
        "Compare time"
    } else {
        "Update result"
    };
    if action(ui, title, true, true, t, narrow).clicked() {
        a.compute = Some(state.request(frame.reference_utc));
    }
}
fn computation_results(
    ui: &mut Ui,
    state: &mut State,
    frame: &Frame<'_>,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    match frame.result.filter(|r| r.revision == state.revision) {
        Some(r) if r.error.is_some() => {
            ui.add(
                egui::Label::new(
                    RichText::new("Invalid date or time")
                        .font(t.heading.clone())
                        .color(t.error),
                )
                .wrap(),
            );
            prose(
                ui,
                r.error.as_deref().unwrap_or("Time calculation failed"),
                t,
            );
        }
        Some(r) => {
            if state.route.comparison() {
                comparison_results(ui, state, &r.value, a, t, narrow);
            } else {
                date_results(ui, state.route, &r.value, a, t, narrow);
            }
        }
        None => prose(
            ui,
            "Update the result after editing. Copy and Save become available when the current inputs are valid.",
            t,
        ),
    }
    if state.route.comparison() {
        ui.separator();
        zone_picker(
            ui,
            "add-zone",
            "Comparison zone",
            &mut state.draft.add_zone,
            &mut state.add_search,
            frame.available_zones,
            t,
            narrow,
        );
        if action(ui, "Add zone", false, true, t, narrow).clicked() {
            let zone = state.draft.add_zone.clone();
            if zone == state.draft.source_zone || state.draft.zones.contains(&zone) {
                state.feedback = Some("This zone is already displayed.".into());
            } else if state.draft.zones.len() >= 32 {
                state.feedback = Some(
                    "Remove a comparison before adding another; up to 32 rows are supported."
                        .into(),
                );
            } else if !frame.available_zones.contains(&zone) {
                state.feedback = Some("Choose a supported IANA time zone.".into());
            } else {
                state.draft.zones.push(zone);
                state.feedback = Some("Zone added. Update the comparison.".into());
            }
        }
    }
    if let Some(message) = &state.feedback {
        prose(ui, message, t);
    }
    egui::CollapsingHeader::new("About time calculations").show(ui,|ui|{
        prose(ui,&format!("Bundled timezone database: {}. Local fields are never silently treated as UTC.",frame.tzdb),t);
        prose(ui,"Hour labels indicate local clock bands, not business availability. No system clock changes or network time lookup.",t);
    });
}
fn computations(
    ui: &mut Ui,
    state: &mut State,
    frame: &Frame<'_>,
    actions: &mut Actions,
    theme: &Theme,
    narrow: bool,
) {
    if !narrow && ui.available_width() >= 760.0 {
        // Original native split; fields remain readable, results can scroll separately.
        ui.columns(2, |columns| {
            computation_inputs(&mut columns[0], state, frame, actions, theme, narrow);
            computation_results(&mut columns[1], state, frame, actions, theme, narrow);
        });
    } else {
        computation_inputs(ui, state, frame, actions, theme, narrow);
        ui.separator();
        computation_results(ui, state, frame, actions, theme, narrow);
    }
}
fn progress_fraction(view: TimingView<'_>) -> Option<f32> {
    let duration = view.duration_ns?;
    let remaining = view.remaining_ns?;
    if duration == 0 {
        return Some(if view.completed { 1.0 } else { 0.0 });
    }
    if remaining > duration {
        return None;
    }
    // Only the drawn bar uses float; all values and exports retain integer precision.
    Some(((duration - remaining) as f64 / duration as f64) as f32)
}
fn fresh_key(ui: &mut Ui, key: egui::Key) -> bool {
    let fresh = ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(event,
        egui::Event::Key { key: pressed_key, pressed: true, repeat: false, modifiers, .. }
        if *pressed_key == key && modifiers.is_none())
        })
    });
    fresh && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key))
}
fn numeric(ui: &mut Ui, label: &str, value: &mut u32, min: u32, max: u32, t: &Theme) -> bool {
    let label = ui.label(RichText::new(label).font(t.body.clone()));
    let response = ui
        .add(egui::DragValue::new(value).range(min..=max))
        .labelled_by(label.id);
    ui.painter().rect_stroke(
        response.rect,
        4,
        egui::Stroke::new(
            1.0,
            if response.has_focus() {
                t.accent
            } else {
                t.outline
            },
        ),
        egui::StrokeKind::Inside,
    );
    response.changed()
}
fn timing(
    ui: &mut Ui,
    state: &mut State,
    frame: &Frame<'_>,
    a: &mut Actions,
    t: &Theme,
    narrow: bool,
) {
    let Some(view) = frame.timing else {
        prose(
            ui,
            "Timing service is unavailable. No clock has started.",
            t,
        );
        return;
    };
    let mode = view.mode.label();
    let running = view.running;
    let completed = view.completed;
    ui.add_enabled_ui(state.pending.is_none(), |ui| {
        ui.horizontal_wrapped(|ui| {
            for next in ["Stopwatch", "Timer", "Pomodoro"] {
                if choice(ui, next, mode == next, t, narrow) && mode != next {
                    if view.requires_confirmation() {
                        state.pending = Some(Pending::Switch(next.into()));
                    } else {
                        a.timing.push(TimingIntent::Switch {
                            mode: next.into(),
                            confirmed: false,
                        });
                    }
                }
            }
        });
    });
    if let Some(pending) = state.pending.clone() {
        heading(ui, "Discard current timing progress?", t);
        prose(
            ui,
            "A running clock continues while you decide. Reset clears progress and laps; it does not close the application.",
            t,
        );
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Keep current timer", false, true, t, narrow).clicked() {
                state.pending = None;
            }
            let confirm_label = match &pending {
                Pending::Reset => "Reset timer",
                Pending::Switch(_) => "Switch and reset",
                Pending::ChangeSettings => "Reset and change settings",
            };
            if action(ui, confirm_label, true, true, t, narrow).clicked() {
                a.timing.push(match pending {
                    Pending::Switch(mode) => TimingIntent::Switch {
                        mode,
                        confirmed: true,
                    },
                    _ => TimingIntent::Reset { confirmed: true },
                });
                state.pending = None;
            }
        });
    }
    let enabled = state.pending.is_none();
    if mode == "Pomodoro" {
        heading(
            ui,
            &format!(
                "{} · Round {}",
                view.phase.unwrap_or("Unknown phase"),
                view.round.unwrap_or(1)
            ),
            t,
        );
    }
    ui.add(
        egui::Label::new(
            RichText::new(display_ns(view.display_ns()))
                .font(t.digits.clone())
                .color(t.ink),
        )
        .wrap(),
    );
    prose(
        ui,
        if completed {
            "Completed — reset to start again"
        } else if running {
            "Running"
        } else {
            "Stopped / paused"
        },
        t,
    );
    if mode != "Stopwatch" {
        if let Some(fraction) = progress_fraction(view) {
            ui.add(egui::ProgressBar::new(fraction).show_percentage());
        }
    }
    ui.horizontal_wrapped(|ui| {
        if action(
            ui,
            if completed {
                "Completed"
            } else if running {
                "Pause"
            } else if !view.started {
                "Start"
            } else {
                "Resume"
            },
            true,
            enabled && !completed,
            t,
            narrow,
        )
        .clicked()
        {
            a.timing.push(TimingIntent::Toggle);
        }
        if mode == "Stopwatch" && action(ui, "Lap", false, enabled && running, t, narrow).clicked()
        {
            a.timing.push(TimingIntent::Lap);
        }
        if action(ui, "Reset", false, enabled, t, narrow).clicked() {
            if view.requires_confirmation() {
                state.pending = Some(Pending::Reset);
            } else {
                a.timing.push(TimingIntent::Reset { confirmed: false });
            }
        }
    });
    if enabled && frame.allow_shortcuts && ui.memory(|m| m.focused().is_none()) {
        if !completed && fresh_key(ui, egui::Key::Space) {
            a.timing.push(TimingIntent::Toggle);
        }
        if running && mode == "Stopwatch" && fresh_key(ui, egui::Key::L) {
            a.timing.push(TimingIntent::Lap);
        }
    }
    if mode != "Stopwatch" {
        let before = state.settings.clone();
        if view.requires_confirmation() {
            if mode == "Timer" {
                heading(
                    ui,
                    &format!(
                        "Duration: {} min {} sec",
                        view.settings.minutes, view.settings.seconds
                    ),
                    t,
                );
            } else {
                heading(ui, "Session durations", t);
                prose(
                    ui,
                    &format!(
                        "Focus: {} min · Short break: {} min · Long break: {} min",
                        view.settings.focus_minutes,
                        view.settings.short_minutes,
                        view.settings.long_minutes
                    ),
                    t,
                );
            }
        } else {
            ui.add_enabled_ui(enabled, |ui| {
                ui.spacing_mut().interact_size.y = if narrow { 48.0 } else { 36.0 };
                if mode == "Timer" {
                    numeric(ui, "Minutes", &mut state.settings.minutes, 0, 1440, t);
                    numeric(ui, "Seconds", &mut state.settings.seconds, 0, 59, t);
                    ui.horizontal_wrapped(|ui| {
                        for minutes in [1, 3, 5, 10, 15, 30, 60] {
                            if action(ui, &format!("{minutes} min"), false, true, t, narrow)
                                .clicked()
                            {
                                state.settings.minutes = minutes;
                                state.settings.seconds = 0;
                            }
                        }
                    });
                } else {
                    numeric(
                        ui,
                        "Focus minutes",
                        &mut state.settings.focus_minutes,
                        1,
                        180,
                        t,
                    );
                    numeric(
                        ui,
                        "Short break minutes",
                        &mut state.settings.short_minutes,
                        1,
                        60,
                        t,
                    );
                    numeric(
                        ui,
                        "Long break minutes",
                        &mut state.settings.long_minutes,
                        1,
                        120,
                        t,
                    );
                }
            });
        }
        prose(
            ui,
            if mode == "Timer" {
                "Zero duration completes once when started."
            } else {
                "Automatic phases; every fourth focus round gets a long break."
            },
            t,
        );
        if before != state.settings {
            a.timing
                .push(TimingIntent::Configure(state.settings.clone()));
        }
        if view.requires_confirmation()
            && action(ui, "Change settings", false, enabled, t, narrow).clicked()
        {
            state.pending = Some(Pending::ChangeSettings);
        }
        ui.scope(|ui| {
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
            ui.spacing_mut().interact_size.y = if narrow { 48.0 } else { 36.0 };
            if ui
                .add_enabled(
                    enabled,
                    egui::Checkbox::new(&mut state.settings.sound, "Sound on completion"),
                )
                .changed()
            {
                a.timing.push(TimingIntent::Sound(state.settings.sound));
            }
        });
        if let Some(message) = frame.audio_notice {
            prose(ui, message, t);
        }
    } else {
        let laps = view.laps;
        heading(ui, &format!("{} laps", laps.len()), t);
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Copy laps", false, !laps.is_empty(), t, narrow).clicked() {
                a.copy = Some(view.copy_laps());
            }
            if action(ui, "Save laps", false, !laps.is_empty(), t, narrow).clicked() {
                a.save = Some(Export {
                    filename: "stopwatch-laps.tsv",
                    text: view.copy_laps(),
                });
            }
        });
        if laps.is_empty() {
            prose(ui, "Start, then choose Lap to record a split.", t);
        }
        egui::ScrollArea::vertical()
            .id_salt("time-laps")
            .max_height(360.0)
            .show_rows(
                ui,
                if narrow { 160.0 } else { 110.0 },
                laps.len(),
                |ui, range| {
                    for visual_index in range {
                        let lap = &laps[laps.len() - 1 - visual_index];
                        heading(ui, &format!("Lap {}", lap.number), t);
                        prose(ui, &format!("Split {}", display_ns(lap.split_ns)), t);
                        prose(ui, &format!("Total {}", display_ns(lap.cumulative_ns)), t);
                        if view.shortest_split_ns == Some(lap.split_ns) {
                            prose(ui, "Shortest split", t);
                        }
                        if view.longest_split_ns == Some(lap.split_ns) {
                            prose(ui, "Longest split", t);
                        }
                        ui.separator();
                    }
                },
            );
    }
    if let Some(error) = frame.timing_error {
        prose(ui, error, t);
    }
    egui::CollapsingHeader::new("Keys and background behavior").show(ui,|ui|{
        prose(ui,"Space starts/pauses; L records a running stopwatch lap. Typing, focused controls and confirmation panels keep their own keys. Escape never resets timing.",t);
        prose(ui,"Navigating within the app does not reset the clock. Closing the app stops it. Sleep and sound behavior require the host platform service; no closed-app alarm is promised.",t);
    });
}

/// Parent provides a vertical scroll viewport and native theme. All content is
/// width-bounded; lists have their own scrolling and no full JSON result editor.
pub fn show(
    ui: &mut Ui,
    state: &mut State,
    frame: &Frame<'_>,
    theme: &Theme,
    narrow: bool,
) -> Actions {
    let mut actions = Actions::default();
    ui.data_mut(|d| d.insert_temp(egui::Id::new("time-export-busy"), frame.export_busy));
    let before = state.draft.clone();
    ui.push_id(state.route.id(), |ui| {
        ui.set_max_width(ui.available_width());
        if state.route == Route::Stopwatch {
            timing(ui, state, frame, &mut actions, theme, narrow);
        } else {
            computations(ui, state, frame, &mut actions, theme, narrow);
        }
    });
    if state.draft.date != before.date
        || state.draft.time != before.time
        || state.draft.source_zone != before.source_zone
        || state.draft.policy != before.policy
    {
        state.draft.exact_target = None;
    }
    if state.draft != before {
        match state.revision.checked_add(1) {
            Some(next) => state.revision = next,
            None => {
                state.feedback = Some(
                    "Draft revision exhausted; close this workspace before editing further.".into(),
                )
            }
        }
        actions.changed = true;
        // Same-frame edits invalidate any exports created against the old view.
        actions.copy = None;
        actions.save = None;
        if actions.compute.is_some() {
            actions.compute = Some(state.request(frame.reference_utc));
        }
    }
    actions
}
