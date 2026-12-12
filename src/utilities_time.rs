//! Native time workspaces and retained timing. Documents and clocks stay local.
use super::{Session, WorkbenchActions};
use egui::{Color32, FontId};
use polymath_local_tools::{
    self as core, Output, Parameters, Tool, time_computations as computations,
    time_timing as timing,
};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU64, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

#[path = "utilities_time_audio.rs"]
mod audio;
#[path = "utilities_time_clock.rs"]
mod clock;
#[path = "utilities_time_host.rs"]
mod host;
#[path = "utilities_time_workspace.rs"]
mod workspace;
use host::ClockSource;

pub(super) fn supports(id: &str) -> bool {
    route(id).is_some()
}
fn route(id: &str) -> Option<workspace::Route> {
    Some(match id {
        "timezone-converter" => workspace::Route::Converter,
        "world-clock" => workspace::Route::WorldClock,
        "relative-time" => workspace::Route::Relative,
        "countdown-timer" => workspace::Route::Countdown,
        "stopwatch" => workspace::Route::Stopwatch,
        _ => return None,
    })
}
#[derive(Default)]
struct NativeClock {
    #[cfg(test)]
    injected: Option<(String, u128)>,
}
impl ClockSource for NativeClock {
    fn continuous_ns(&mut self) -> Result<u128, String> {
        #[cfg(test)]
        if let Some((_, ns)) = &self.injected {
            return Ok(*ns);
        }
        #[cfg(target_os = "macos")]
        {
            clock::continuous_ns()
        }
        #[cfg(not(target_os = "macos"))]
        {
            Err(
                "Elapsed timing is unavailable on this platform; no wall-clock fallback is used."
                    .into(),
            )
        }
    }
    fn utc(&mut self) -> Result<String, String> {
        #[cfg(test)]
        if let Some((reference, _)) = &self.injected {
            return Ok(reference.clone());
        }
        let duration = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "Current time is before the supported Unix epoch.".to_owned())?;
        let nanos = i128::try_from(duration.as_nanos())
            .map_err(|_| "Current time exceeds the supported range.".to_owned())?;
        let text = jiff::Timestamp::from_nanosecond(nanos)
            .map_err(|e| e.to_string())?
            .to_string();
        computations::parse_instant(&text).map_err(|e| e.message)?;
        Ok(text)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Ticket {
    instance: u64,
    revision: u64,
    generation: u64,
}
struct Work {
    ticket: Ticket,
    request: workspace::ComputeRequest,
    reply: mpsc::Sender<Reply>,
}
struct Reply {
    ticket: Ticket,
    result: Result<serde_json::Value, String>,
}
fn calculate(request: &workspace::ComputeRequest) -> Result<serde_json::Value, String> {
    let resolved = if matches!(request.id, "relative-time" | "countdown-timer")
        && request.draft.exact_target.is_none()
    {
        Some(
            computations::resolve_local(
                &format!("{}T{}", request.draft.date, request.draft.time),
                &request.draft.source_zone,
                &request.draft.policy,
            )
            .map_err(|e| e.message)?,
        )
    } else {
        None
    };
    let body = request
        .core_request(
            request
                .draft
                .exact_target
                .as_deref()
                .or_else(|| resolved.as_ref().map(|r| r.utc.as_str())),
        )
        .map_err(str::to_owned)?;
    let mut result = core::time_run_request(request.id, &body).map_err(|e| e.message)?;
    if let Some(resolved) = resolved.filter(|r| matches!(r.resolution, "gap" | "fold")) {
        result["civilResolution"] =
            serde_json::json!({"kind":resolved.resolution,"local":resolved.local});
    }
    Ok(result)
}

/// Lives in Utilities, never in the eight-entry evictable Session map.
pub(super) struct TimeService {
    retained: Option<host::TimeService>,
    initialization_error: Option<String>,
    clock: NativeClock,
    audio: audio::CueClient,
    worker: Option<mpsc::SyncSender<Work>>,
    wall: Option<String>,
    wall_error: Option<String>,
    last_wall_poll: Option<Instant>,
    completion_count: u64,
}
impl Default for TimeService {
    fn default() -> Self {
        let result = host::TimeService::new();
        let initialization_error = result.as_ref().err().map(|e| e.message.clone());
        #[cfg(not(test))]
        let audio = audio::CueClient::native();
        // Test construction can never open speakers; dedicated audio tests use fake drivers.
        #[cfg(test)]
        let audio = audio::CueClient::with_factory(Box::new(|| {
            Err("Audio disabled in component tests.".into())
        }));
        Self {
            retained: result.ok(),
            initialization_error,
            clock: NativeClock::default(),
            audio,
            worker: None,
            wall: None,
            wall_error: None,
            last_wall_poll: None,
            completion_count: 0,
        }
    }
}
impl TimeService {
    pub(super) fn inspect(&self) -> serde_json::Value {
        let view = self.retained.as_ref().map(host::TimeService::view);
        serde_json::json!({"running":view.is_some_and(|v|v.running),
            "mode":view.map(|v|v.mode.label()),"completed":view.is_some_and(|v|v.completed),
            "started":view.is_some_and(|v|v.started),
            "elapsedNanoseconds":view.map(|v|v.elapsed_ns.to_string()),
            "remainingNanoseconds":view.and_then(|v|v.remaining_ns).map(|n|n.to_string()),
            "lapCount":view.map_or(0,|v|v.laps.len()),
            "sound":view.is_some_and(|v|v.settings.sound),
            "retainedWork":self.has_retained_work(),"completionCount":self.completion_count,
            "clockAvailable":self.initialization_error.is_none() && self.retained.as_ref().is_some_and(|v|v.clock_error().is_none()),
            "wallAvailable":self.wall.is_some() && self.wall_error.is_none()})
    }
    pub(super) fn tick(
        &mut self,
        ctx: &egui::Context,
        visible_timing: bool,
        visible_live_cards: bool,
    ) {
        if let Some(service) = self.retained.as_mut() {
            let poll = service.poll(&mut self.clock, &mut self.audio, visible_timing, false);
            self.completion_count = self.completion_count.saturating_add(poll.completions);
            if let Some(after) = poll.next_repaint {
                ctx.request_repaint_after(after);
            }
        }
        // Instant controls only sampling cadence, never timing elapsed semantics.
        // Wall tools remain useful even on platforms lacking the elapsed adapter.
        if visible_live_cards {
            if self
                .last_wall_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(1))
            {
                let _ = self.refresh_wall();
            }
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
    fn refresh_wall(&mut self) -> Result<String, String> {
        self.last_wall_poll = Some(Instant::now());
        match self.clock.utc() {
            Ok(text) => {
                self.wall = Some(text.clone());
                self.wall_error = None;
                Ok(text)
            }
            Err(error) => {
                self.wall = None;
                self.wall_error = Some(error.clone());
                Err(error)
            }
        }
    }
    pub(super) fn has_retained_work(&self) -> bool {
        self.retained
            .as_ref()
            .is_some_and(host::TimeService::has_retained_work)
    }
    #[cfg(test)]
    pub(super) fn set_test_clock(&mut self, reference: &str, ns: u128) -> Result<(), String> {
        computations::parse_instant(reference).map_err(|e| e.message)?;
        if ns > timing::MAX_STAMP_NS {
            return Err("Injected elapsed time is out of range.".into());
        }
        self.clock.injected = Some((reference.into(), ns));
        self.wall = Some(reference.into());
        self.wall_error = None;
        self.last_wall_poll = None;
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn test_view(&self) -> Option<timing::TimingView<'_>> {
        self.retained.as_ref().map(host::TimeService::view)
    }
    pub(super) fn completion_count(&self) -> u64 {
        self.completion_count
    }
    pub(super) fn restore_defaults_confirmed(&mut self, confirmed: bool) -> Result<bool, String> {
        let Some(service) = self.retained.as_mut() else {
            return Err(self
                .initialization_error
                .clone()
                .unwrap_or_else(|| "Timing service unavailable.".into()));
        };
        let done = service
            .restore_defaults_confirmed(confirmed)
            .map_err(|e| e.message)?;
        if done {
            self.audio.set_muted(true);
            self.completion_count = 0;
        }
        Ok(done)
    }
    fn action(&mut self, intent: workspace::TimingIntent) -> Result<(), String> {
        let action = match intent {
            workspace::TimingIntent::Toggle => timing::Action::Toggle,
            workspace::TimingIntent::Lap => timing::Action::Lap,
            workspace::TimingIntent::Reset { confirmed } => timing::Action::Reset { confirmed },
            workspace::TimingIntent::Switch { mode, confirmed } => timing::Action::SwitchMode {
                mode: timing::Mode::parse(&mode).map_err(|e| e.message)?,
                confirmed,
            },
            workspace::TimingIntent::Sound(value) => timing::Action::SetSound(value),
            workspace::TimingIntent::Configure(v) => timing::Action::Configure(timing::Settings {
                minutes: u64::from(v.minutes),
                seconds: u64::from(v.seconds),
                focus_minutes: u64::from(v.focus_minutes),
                short_minutes: u64::from(v.short_minutes),
                long_minutes: u64::from(v.long_minutes),
                sound: v.sound,
            }),
        };
        let service = self
            .retained
            .as_mut()
            .ok_or("Timing service unavailable.")?;
        // Explicit discard must remain possible when the platform clock fails.
        if matches!(action, timing::Action::Reset { confirmed: true })
            && service.clock_error().is_some()
        {
            service.discard_confirmed(true).map_err(|e| e.message)?;
            self.audio.set_muted(true);
            return Ok(());
        }
        let update = service.action(action, &mut self.clock, &mut self.audio)?;
        if matches!(
            action,
            timing::Action::Reset { .. } | timing::Action::SwitchMode { .. }
        ) && !update.confirmation_required
        {
            self.audio.set_muted(true);
        }
        self.completion_count = self
            .completion_count
            .saturating_add(update.new_completion_count);
        Ok(())
    }
    fn submit(&mut self, work: Work) -> Result<(), (Work, Option<String>)> {
        if self.worker.is_none() {
            let (send, receive) = mpsc::sync_channel::<Work>(1);
            if std::thread::Builder::new()
                .name("polymath-time-calculations".into())
                .spawn(move || {
                    while let Ok(work) = receive.recv() {
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            calculate(&work.request)
                        }))
                        .unwrap_or_else(|_| {
                            Err("Time calculation failed safely; edit inputs and try again.".into())
                        });
                        let _ = work.reply.send(Reply {
                            ticket: work.ticket,
                            result,
                        });
                    }
                })
                .is_err()
            {
                return Err((
                    work,
                    Some("Unable to start time calculation worker. Try Update again.".into()),
                ));
            }
            self.worker = Some(send);
        }
        let Some(sender) = self.worker.as_ref() else {
            return Err((work, Some("Time calculation queue unavailable.".into())));
        };
        match sender.try_send(work) {
            Ok(()) => Ok(()),
            Err(mpsc::TrySendError::Full(work)) => Err((work, None)),
            Err(mpsc::TrySendError::Disconnected(work)) => {
                self.worker = None;
                Err((
                    work,
                    Some("Time calculation worker stopped. Try Update again.".into()),
                ))
            }
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    instance: u64,
    view: Option<workspace::State>,
    result: Option<workspace::Computed>,
    external: Option<(String, String, Parameters)>,
    generation: u64,
    receiving: Option<mpsc::Receiver<Reply>>,
    pending: Option<Work>,
    dirty: bool,
    last_live: Option<Instant>,
    last_reference: String,
    auto_initial: bool,
    error: Option<String>,
}
impl State {
    pub(super) fn displays_error(&self, message: &str) -> bool {
        self.error.as_deref() == Some(message)
            || self.result.as_ref().and_then(|r| r.error.as_deref()) == Some(message)
    }
    pub(super) fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"pending":self.is_pending(),"live":self.is_live(),
            "status":if self.is_pending(){"updating"}else if self.error.is_some() || self.result.as_ref().is_some_and(|r|r.error.is_some()){"error"}else if self.result.is_some(){"ready"}else{"empty"}})
    }
    pub(super) fn is_pending(&self) -> bool {
        self.receiving.is_some() || self.pending.is_some()
    }
    pub(super) fn has_draft_work(&self) -> bool {
        self.dirty
    }
    pub(super) fn is_live(&self) -> bool {
        self.view
            .as_ref()
            .is_some_and(|v| v.draft.live && v.route != workspace::Route::Stopwatch)
    }
    pub(super) fn invalidate(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.result = None;
        self.pending = None;
        self.receiving = None;
        self.last_reference.clear();
        self.auto_initial = false;
    }
    pub(super) fn accept_external_input(&mut self, id: &str, input: &str, parameters: &Parameters) {
        self.invalidate();
        self.receiving = None;
        self.external = Some((id.into(), input.into(), parameters.clone()));
        self.view = None;
        self.dirty = true;
        self.error = None;
    }
    pub(super) fn accept_output(&mut self, output: &Output) {
        self.auto_initial = false;
        match serde_json::from_str(&output.text) {
            Ok(value) => {
                self.result = Some(workspace::Computed {
                    revision: self.view.as_ref().map_or(0, |v| v.revision),
                    value,
                    error: None,
                });
                self.error = None;
            }
            Err(_) => self.error = Some("Unable to display time result.".into()),
        }
    }
    fn initialize(&mut self, id: &str, reference: &str) -> Result<(), String> {
        if self.view.is_some() {
            return Ok(());
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if self.instance == 0 {
            self.instance = NEXT
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_| "Time session identifiers exhausted.".to_owned())?;
        }
        let route = route(id).ok_or("Unknown time workspace.")?;
        let (zone, notice) = match iana_time_zone::get_timezone() {
            Ok(zone) if core::validate_cron_timezone(&zone).is_ok() => (zone, None),
            _ => (
                "UTC".into(),
                Some(
                    "Using UTC — local timezone unavailable. Choose a source zone to change it."
                        .into(),
                ),
            ),
        };
        let mut draft = workspace::Draft {
            live: route != workspace::Route::Converter,
            date: String::new(),
            time: String::new(),
            source_zone: zone.clone(),
            zones: Vec::new(),
            add_zone: "Australia/Sydney".into(),
            policy: "Reject".into(),
            reference: reference.into(),
            event: "Event".into(),
            exact_target: None,
        };
        if route != workspace::Route::Stopwatch {
            let initial = computations::initialize(id, reference, &zone).map_err(|e| e.message)?;
            draft.zones = initial["zones"]
                .as_array()
                .map(|rows| {
                    rows.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let civil = if let Some(local) = initial["local"].as_str() {
                local.into()
            } else if let Some(target) = initial["targetUtc"].as_str() {
                civil_at(target, &zone)?
            } else {
                civil_at(reference, &zone)?
            };
            split_civil(&mut draft, &civil);
            if matches!(
                route,
                workspace::Route::Relative | workspace::Route::Countdown
            ) {
                draft.exact_target = initial["targetUtc"].as_str().map(str::to_owned);
            }
        }
        self.auto_initial = self.external.is_none() && self.result.is_none();
        if let Some((_, input, parameters)) = self.external.take() {
            if let Err(error) = apply_external(id, &input, &parameters, &mut draft) {
                if !input.is_empty() {
                    split_civil(&mut draft, &input);
                }
                self.error = Some(error);
            }
        }
        self.view = Some(workspace::State::new(
            route,
            workspace::Initial {
                draft,
                local_zone_notice: notice,
            },
        ));
        Ok(())
    }
    fn queue(&mut self, request: workspace::ComputeRequest) {
        let Some(next) = self.generation.checked_add(1) else {
            self.error = Some("Time request identifiers exhausted.".into());
            return;
        };
        self.generation = next;
        self.auto_initial = false;
        let (send, receive) = mpsc::channel();
        self.pending = Some(Work {
            ticket: Ticket {
                instance: self.instance,
                revision: request.revision,
                generation: next,
            },
            request,
            reply: send,
        });
        // One running worker and one replacement request per session. An obsolete
        // worker's receiver is discarded; its completed reply cannot repopulate UI.
        self.receiving = Some(receive);
        self.result = None;
        self.error = None;
    }
    fn drain(&mut self, service: &mut TimeService, session: &mut Session, ctx: &egui::Context) {
        if let Some(work) = self.pending.take() {
            if let Err((work, error)) = service.submit(work) {
                if let Some(error) = error {
                    self.error = Some(error);
                    self.receiving = None;
                } else {
                    self.pending = Some(work);
                }
            }
        }
        if let Some(receiver) = &self.receiving {
            match receiver.try_recv() {
                Ok(reply) => {
                    self.receiving = None;
                    if reply.ticket.instance == self.instance
                        && reply.ticket.generation == self.generation
                        && self
                            .view
                            .as_ref()
                            .is_some_and(|v| v.revision == reply.ticket.revision)
                    {
                        match reply.result {
                            Ok(value) => {
                                session.output = Output::json(&value).ok();
                                session.error = None;
                                self.result = Some(workspace::Computed {
                                    revision: reply.ticket.revision,
                                    value,
                                    error: None,
                                });
                            }
                            Err(error) => {
                                session.output = None;
                                session.error = Some(error.clone());
                                self.result = Some(workspace::Computed {
                                    revision: reply.ticket.revision,
                                    value: serde_json::Value::Null,
                                    error: Some(error),
                                });
                            }
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.receiving = None;
                    if self.pending.is_none() {
                        self.error =
                            Some("Time calculation worker stopped. Try Update again.".into());
                    }
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.receiving.is_some() || self.pending.is_some() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }
}
fn split_civil(draft: &mut workspace::Draft, text: &str) {
    if let Some((date, time)) = text.split_once('T') {
        draft.date = date.into();
        draft.time = time.into();
    } else {
        draft.date = text.into();
        draft.time.clear();
    }
}
fn civil_at(reference: &str, zone: &str) -> Result<String, String> {
    let instant = computations::parse_instant(reference).map_err(|e| e.message)?;
    let row = computations::zone_row(instant, zone).map_err(|error| error.message)?;
    let date = row["date"].as_str().ok_or("Missing resolved date.")?;
    let time = row["time"].as_str().ok_or("Missing resolved time.")?;
    // Civil editors intentionally use whole seconds. Exact imported target
    // instants are retained separately until a target field changes.
    Ok(format!("{date}T{}", time.split('.').next().unwrap_or(time)))
}
fn apply_external(
    id: &str,
    input: &str,
    parameters: &Parameters,
    draft: &mut workspace::Draft,
) -> Result<(), String> {
    // A failed external replacement must never reuse the default/previous
    // target instant behind the invalid civil fields.
    draft.exact_target = None;
    let parameter = |key: &str, default: &str| core::parameter(parameters, key, default).to_owned();
    draft.source_zone = parameter(
        if matches!(id, "relative-time" | "countdown-timer") {
            "zone"
        } else {
            "source_zone"
        },
        &draft.source_zone,
    );
    if let Some(reference) = parameters
        .get("reference")
        .filter(|value| !value.is_empty())
    {
        computations::parse_instant(reference).map_err(|e| e.message)?;
        draft.reference = reference.clone();
        draft.live = false;
    }
    draft.policy = parameter("disambiguation", "Reject");
    draft.event = parameter("label", "Event");
    if matches!(id, "timezone-converter" | "world-clock") {
        if let Some(zones) = parameters.get("zones") {
            let rows: Vec<_> = zones.split(',').map(str::trim).collect();
            if rows.len() > 64 {
                return Err("At most 64 raw zone selections are supported.".into());
            }
            if !zones.is_empty() && rows.iter().any(|s| s.is_empty()) {
                return Err("Comparison zones cannot contain an empty entry.".into());
            }
            draft.zones = if zones.is_empty() {
                Vec::new()
            } else {
                rows.into_iter().map(str::to_owned).collect()
            };
        }
        if parameter("mode", if id == "world-clock" { "Live" } else { "Fixed" }) == "Fixed" {
            draft.live = false;
            split_civil(draft, input);
        } else if !draft.live {
            let civil = civil_at(&draft.reference, &draft.source_zone)?;
            split_civil(draft, &civil);
        }
    } else if id != "stopwatch" {
        let civil = civil_at(input, &draft.source_zone)?;
        split_civil(draft, &civil);
        draft.exact_target = Some(input.into());
    }
    Ok(())
}
fn theme(dark: bool, mobile: bool) -> workspace::Theme {
    let colors = crate::ui_kit::chrome(dark);
    workspace::Theme {
        surface: colors.surface,
        ink: colors.ink,
        muted: colors.muted,
        outline: colors.muted,
        accent: crate::Workspace::Utilities.accent(dark),
        error: if dark {
            Color32::from_rgb(255, 145, 145)
        } else {
            Color32::from_rgb(160, 25, 35)
        },
        body: FontId::proportional(if mobile { 14.0 } else { 13.0 }),
        heading: crate::home_fonts::heading(16.0),
        digits: FontId::monospace(28.0),
    }
}
fn sync_settings(view: &mut workspace::State, value: timing::Settings) {
    view.settings = workspace::TimingSettings {
        minutes: value.minutes as u32,
        seconds: value.seconds as u32,
        focus_minutes: value.focus_minutes as u32,
        short_minutes: value.short_minutes as u32,
        long_minutes: value.long_minutes as u32,
        sound: value.sound,
    };
}

pub(super) fn show(
    ui: &mut egui::Ui,
    tool: &Tool,
    session: &mut Session,
    service: &mut TimeService,
    dark: bool,
    mobile: bool,
    export_busy: bool,
    shortcut_allowed: bool,
) -> WorkbenchActions {
    let mut state = std::mem::take(&mut session.time);
    let mut returned = WorkbenchActions::default();
    if service.wall.is_none() && service.wall_error.is_none() {
        let _ = service.refresh_wall();
    }
    let reference = service.wall.clone().unwrap_or_default();
    if state.view.is_none() {
        if let Err(error) = state.initialize(tool.id, &reference) {
            state.error = Some(error);
        }
    }
    state.drain(service, session, ui.ctx());
    if state.is_live() && service.wall_error.is_some() {
        state.result = None;
        session.output = None;
    }
    if let Some(view) = state.view.as_mut() {
        if let Some(retained) = service.retained.as_ref() {
            sync_settings(view, retained.view().settings);
        }
        let live_civil = civil_at(&reference, &view.draft.source_zone).unwrap_or_default();
        let (date, time) = live_civil.split_once('T').unwrap_or(("", ""));
        static ZONES: OnceLock<Arc<Vec<String>>> = OnceLock::new();
        let zones = ZONES.get_or_init(|| Arc::new(computations::available_zones()));
        let retained = service.retained.as_ref();
        let clock_error = retained
            .and_then(host::TimeService::clock_error)
            .or_else(|| retained.and_then(host::TimeService::action_error))
            .or(service.initialization_error.as_deref());
        let frame = workspace::Frame {
            reference_utc: &reference,
            live_date: date,
            live_time: time,
            available_zones: zones,
            tzdb: computations::tzdb_version().unwrap_or("bundled"),
            result: state.result.as_ref(),
            timing: retained.map(host::TimeService::view),
            timing_error: clock_error,
            allow_shortcuts: shortcut_allowed,
            audio_notice: retained.and_then(host::TimeService::audio_notice),
            export_busy,
        };
        let actions = workspace::show(ui, view, &frame, &theme(dark, mobile), mobile);
        if actions.changed {
            state.dirty = true;
            session.changed();
            state.result = None;
            state.pending = None;
            state.generation = state.generation.saturating_add(1);
            state.error = None;
            state.auto_initial = false;
        }
        if actions.capture_current {
            match service
                .refresh_wall()
                .and_then(|now| civil_at(&now, &view.draft.source_zone).map(|civil| (now, civil)))
            {
                Ok((now, civil)) => {
                    let mut draft = view.draft.clone();
                    split_civil(&mut draft, &civil);
                    draft.reference = now;
                    if let Err(error) = view.replace_draft(draft) {
                        state.error = Some(error.into());
                    }
                    state.dirty = true;
                    session.changed();
                    state.result = None;
                }
                Err(error) => state.error = Some(error),
            }
        }
        for intent in actions.timing {
            state.error = service.action(intent).err();
        }
        if let Some(request) = actions.compute {
            state.queue(request);
            session.output = None;
            session.error = None;
            session.unsaved = true;
        }
        if !export_busy {
            returned.copy = actions.copy;
            returned.save = actions.save.map(|value| Output {
                text: value.text,
                extension: if value.filename.ends_with(".tsv") {
                    "tsv"
                } else {
                    "txt"
                },
            });
        }
    }
    let auto_request = state
        .view
        .as_ref()
        .filter(|view| view.route != workspace::Route::Stopwatch)
        .and_then(|view| {
            let cadence = if view.route == workspace::Route::Relative {
                10
            } else {
                1
            };
            let due = view.draft.live
                && state.last_reference != reference
                && state
                    .last_live
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(cadence));
            (service.wall_error.is_none() && !reference.is_empty() && (state.auto_initial || due))
                .then(|| view.request(&reference))
        });
    if let Some(request) = auto_request {
        state.last_reference = reference.clone();
        state.last_live = Some(Instant::now());
        state.queue(request);
    }
    if state.is_live() && service.wall_error.is_some() {
        state.result = None;
        session.output = None;
    }
    if let Some(error) = state.error.as_deref().or(service.wall_error.as_deref()) {
        ui.add(
            egui::Label::new(egui::RichText::new(error).color(theme(dark, mobile).error)).wrap(),
        );
    }
    if state.receiving.is_some() || state.pending.is_some() {
        ui.label("Updating time…");
        ui.ctx().request_repaint_after(Duration::from_millis(30));
    }
    session.time = state;
    returned
}

#[cfg(test)]
mod worker_tests {
    use super::*;
    fn initialized() -> State {
        let mut state = State::default();
        state
            .initialize("world-clock", "2024-01-01T00:00:00Z")
            .unwrap();
        state
    }
    #[test]
    fn superseded_success_and_error_cannot_repopulate_current_result() {
        let mut state = initialized();
        let reference = "2024-01-01T00:00:00Z";
        let request = state.view.as_ref().unwrap().request(reference);
        state.queue(request.clone());
        let old = state.pending.take().unwrap();
        state.queue(request);
        let newest = state.pending.take().unwrap();
        assert!(
            old.reply
                .send(Reply {
                    ticket: old.ticket,
                    result: Err("obsolete error".into())
                })
                .is_err(),
            "superseded receiver dropped"
        );
        newest
            .reply
            .send(Reply {
                ticket: newest.ticket,
                result: Ok(serde_json::json!({"utc":reference})),
            })
            .unwrap();
        let mut session = Session::default();
        let mut service = TimeService::default();
        let context = egui::Context::default();
        state.drain(&mut service, &mut session, &context);
        assert_eq!(state.result.as_ref().unwrap().value["utc"], reference);
        assert!(session.error.is_none());
        let request = state.view.as_ref().unwrap().request(reference);
        state.queue(request);
        let stale = state.pending.take().unwrap();
        state.invalidate();
        assert!(
            stale
                .reply
                .send(Reply {
                    ticket: stale.ticket,
                    result: Ok(serde_json::json!({"utc":"old"})),
                })
                .is_err()
        );
        state.drain(&mut service, &mut session, &context);
        assert!(state.result.is_none());
    }
    #[test]
    fn api_fixed_reference_preserves_original_nanoseconds_and_does_not_tick() {
        let mut state = State::default();
        let mut parameters = Parameters::new();
        parameters.insert("reference".into(), "2024-01-01T00:00:00.000000001Z".into());
        parameters.insert("zone".into(), "UTC".into());
        state.accept_external_input(
            "relative-time",
            "2024-01-01T00:00:01.000000002Z",
            &parameters,
        );
        state
            .initialize("relative-time", "2099-01-01T00:00:00Z")
            .unwrap();
        let view = state.view.as_ref().unwrap();
        assert!(!view.draft.live);
        let result = calculate(&view.request("2100-01-01T00:00:00Z")).unwrap();
        assert_eq!(result["signedNanoseconds"], "1000000001");
    }
    #[test]
    fn native_audio_is_lazy_and_calculations_do_not_start_it() {
        let mut service = TimeService::default();
        service.set_test_clock("2024-01-01T00:00:00Z", 0).unwrap();
        service.tick(&egui::Context::default(), false, true);
        assert!(!service.audio.worker_started());
        assert!(!service.has_retained_work());
    }
}
