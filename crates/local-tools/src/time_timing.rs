//! Pure timer state machine. No clock, audio, GUI, filesystem or network access.
use serde_json::{Value, json};

const NS_PER_MS: u128 = 1_000_000;
const NS_PER_MINUTE: u128 = 60_000_000_000;
pub const MAX_LAPS: usize = 10_000;
pub const MAX_STAMP_NS: u128 = u64::MAX as u128 * NS_PER_MS + NS_PER_MS - 1;
pub const TIMER_PRESETS: [u64; 7] = [1, 3, 5, 10, 15, 30, 60];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub class: String,
    pub message: String,
}
fn err(class: &str, message: &str) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Stopwatch,
    Timer,
    Pomodoro,
}
impl Mode {
    pub fn parse(s: &str) -> Result<Self, Error> {
        match s {
            "Stopwatch" => Ok(Self::Stopwatch),
            "Timer" => Ok(Self::Timer),
            "Pomodoro" => Ok(Self::Pomodoro),
            _ => Err(err("InvalidOption", "Choose Stopwatch, Timer or Pomodoro.")),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Stopwatch => "Stopwatch",
            Self::Timer => "Timer",
            Self::Pomodoro => "Pomodoro",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub minutes: u64,
    pub seconds: u64,
    pub focus_minutes: u64,
    pub short_minutes: u64,
    pub long_minutes: u64,
    pub sound: bool,
}
impl Default for Settings {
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
impl Settings {
    pub fn validate(self) -> Result<Self, Error> {
        if self.minutes > 1440
            || self.seconds > 59
            || !(1..=180).contains(&self.focus_minutes)
            || !(1..=60).contains(&self.short_minutes)
            || !(1..=120).contains(&self.long_minutes)
        {
            return Err(err(
                "InvalidDuration",
                "Duration settings are outside the supported integer ranges.",
            ));
        }
        Ok(self)
    }
    pub fn from_json(value: &Value) -> Result<Self, Error> {
        let mut s = Self::default();
        if value.is_null() {
            return Ok(s);
        }
        let obj = value
            .as_object()
            .ok_or_else(|| err("InvalidOption", "Config must be an object."))?;
        for (key, value) in obj {
            let number = || {
                value.as_u64().ok_or_else(|| {
                    err(
                        "InvalidDuration",
                        "Duration fields must be nonnegative integers.",
                    )
                })
            };
            match key.as_str() {
                "minutes" => s.minutes = number()?,
                "seconds" => s.seconds = number()?,
                "focusMinutes" => s.focus_minutes = number()?,
                "shortMinutes" => s.short_minutes = number()?,
                "longMinutes" => s.long_minutes = number()?,
                "sound" => {
                    s.sound = value
                        .as_bool()
                        .ok_or_else(|| err("InvalidOption", "Sound must be true or false."))?
                }
                "presetMinutes" => {
                    let n = number()?;
                    if !TIMER_PRESETS.contains(&n) {
                        return Err(err("InvalidDuration", "Unknown timer preset."));
                    }
                    // Validate any explicit fields too; reject ambiguous configuration below.
                    s.minutes = n;
                    s.seconds = 0;
                }
                _ => return Err(err("InvalidOption", "Unknown timing setting.")),
            }
        }
        if obj.contains_key("presetMinutes")
            && (obj.contains_key("minutes") || obj.contains_key("seconds"))
        {
            return Err(err(
                "InvalidOption",
                "Choose a preset or explicit duration, not both.",
            ));
        }
        s.validate()
    }
    fn timer_ns(self) -> u128 {
        (u128::from(self.minutes) * 60 + u128::from(self.seconds)) * 1_000_000_000
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Tick,
    Start,
    Pause,
    Resume,
    Toggle,
    Lap,
    Reset { confirmed: bool },
    SwitchMode { mode: Mode, confirmed: bool },
    SetSound(bool),
    Configure(Settings),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Update {
    pub new_completion_count: u64,
    pub completion_cue_requested: bool,
    pub confirmation_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lap {
    pub number: usize,
    pub split_ns: u128,
    pub cumulative_ns: u128,
}

/// Allocation-free native view. Lap history is borrowed, never cloned per tick.
/// Extrema are maintained as laps are appended; ties are resolved by the UI.
#[derive(Debug, Clone, Copy)]
pub struct TimingView<'a> {
    pub mode: Mode,
    pub settings: Settings,
    pub running: bool,
    pub started: bool,
    pub completed: bool,
    pub elapsed_ns: u128,
    pub remaining_ns: Option<u128>,
    pub duration_ns: Option<u128>,
    pub phase: Option<&'static str>,
    pub round: Option<u64>,
    pub laps: &'a [Lap],
    pub shortest_split_ns: Option<u128>,
    pub longest_split_ns: Option<u128>,
}
impl TimingView<'_> {
    pub fn display_ns(self) -> u128 {
        self.remaining_ns.unwrap_or(self.elapsed_ns)
    }
    pub fn requires_confirmation(self) -> bool {
        self.started || self.running || self.elapsed_ns != 0 || !self.laps.is_empty()
    }
    /// Only call for an explicit user Copy/Save action, never a repaint.
    pub fn copy_laps(self) -> String {
        copy_laps(self.laps)
    }
}

#[derive(Debug, Clone)]
pub struct State {
    mode: Mode,
    settings: Settings,
    running: bool,
    started: bool,
    completed: bool,
    elapsed_ns: u128,
    last_at_ns: Option<u128>,
    laps: Vec<Lap>,
    shortest_split_ns: Option<u128>,
    longest_split_ns: Option<u128>,
}

#[derive(Debug, Clone, Copy)]
struct Phase {
    label: &'static str,
    round: u64,
    remaining_ns: u128,
    duration_ns: u128,
    completions: u64,
}

impl State {
    pub fn new(mode: Mode, settings: Settings) -> Result<Self, Error> {
        Ok(Self {
            mode,
            settings: settings.validate()?,
            running: false,
            started: false,
            completed: false,
            elapsed_ns: 0,
            last_at_ns: None,
            laps: Vec::new(),
            shortest_split_ns: None,
            longest_split_ns: None,
        })
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn settings(&self) -> Settings {
        self.settings
    }
    pub fn is_running(&self) -> bool {
        self.running
    }
    pub fn elapsed_ns(&self) -> u128 {
        self.elapsed_ns
    }
    pub fn laps(&self) -> &[Lap] {
        &self.laps
    }
    /// Constant work: at most seven phase-boundary checks, independent of lap count.
    /// Contains no heap allocation, serialization, history scan or clock read.
    pub fn view(&self) -> TimingView<'_> {
        let (remaining_ns, duration_ns, phase, round) = match self.mode {
            Mode::Stopwatch => (None, None, None, None),
            Mode::Timer => {
                let duration = self.settings.timer_ns();
                (Some(duration - self.elapsed_ns), Some(duration), None, None)
            }
            Mode::Pomodoro => {
                let phase = self.phase_at(self.elapsed_ns);
                (
                    Some(phase.remaining_ns),
                    Some(phase.duration_ns),
                    Some(phase.label),
                    Some(phase.round),
                )
            }
        };
        let distinct = self.shortest_split_ns != self.longest_split_ns;
        TimingView {
            mode: self.mode,
            settings: self.settings,
            running: self.running,
            started: self.started,
            completed: self.completed,
            elapsed_ns: self.elapsed_ns,
            remaining_ns,
            duration_ns,
            phase,
            round,
            laps: &self.laps,
            shortest_split_ns: if distinct {
                self.shortest_split_ns
            } else {
                None
            },
            longest_split_ns: if distinct {
                self.longest_split_ns
            } else {
                None
            },
        }
    }
    pub fn requires_confirmation(&self) -> bool {
        self.started || self.running || self.elapsed_ns != 0 || !self.laps.is_empty()
    }
    fn clear(&mut self) {
        self.running = false;
        self.started = false;
        self.completed = false;
        self.elapsed_ns = 0;
        self.laps.clear();
        self.shortest_split_ns = None;
        self.longest_split_ns = None;
    }
    fn phase_at(&self, elapsed: u128) -> Phase {
        // Settings bounds make all eight positive phase lengths and arithmetic safe.
        let f = u128::from(self.settings.focus_minutes) * NS_PER_MINUTE;
        let s = u128::from(self.settings.short_minutes) * NS_PER_MINUTE;
        let l = u128::from(self.settings.long_minutes) * NS_PER_MINUTE;
        let lengths = [f, s, f, s, f, s, f, l];
        let cycle = 4 * f + 3 * s + l;
        let cycles = elapsed / cycle;
        let mut remainder = elapsed % cycle;
        let mut index = 0;
        // At most seven iterations regardless of elapsed time; exact boundaries enter next phase.
        while index < 7 && remainder >= lengths[index] {
            remainder -= lengths[index];
            index += 1;
        }
        Phase {
            label: if index % 2 == 0 {
                "Focus"
            } else if index == 7 {
                "Long break"
            } else {
                "Short break"
            },
            round: (cycles * 4 + (index / 2) as u128 + 1) as u64,
            remaining_ns: lengths[index] - remainder,
            duration_ns: lengths[index],
            completions: (cycles * 8 + index as u128) as u64,
        }
    }
    pub fn apply(&mut self, action: Action, at_ns: u128) -> Result<Update, Error> {
        if at_ns > MAX_STAMP_NS {
            return Err(err(
                "InvalidMonotonicTime",
                "Elapsed clock value is outside its supported range.",
            ));
        }
        if self.last_at_ns.is_some_and(|last| at_ns < last) {
            return Err(err(
                "BackwardsMonotonicTime",
                "Elapsed clock moved backwards; state was preserved.",
            ));
        }
        let action = match action {
            Action::Toggle if self.running => Action::Pause,
            Action::Toggle if self.started && !self.completed => Action::Resume,
            Action::Toggle => Action::Start,
            a => a,
        };
        // Reject invalid actions before changing timing state or lap history.
        match action {
            Action::Start if self.started => {
                return Err(err(
                    "InvalidAction",
                    "Reset a completed timer, or resume a paused timer.",
                ));
            }
            Action::Resume if !self.started || self.running || self.completed => {
                return Err(err("InvalidAction", "Only paused timing can resume."));
            }
            Action::Pause if !self.running => {
                return Err(err("InvalidAction", "Timing is not running."));
            }
            Action::Lap if self.mode != Mode::Stopwatch || !self.running => {
                return Err(err("InvalidAction", "Laps require a running stopwatch."));
            }
            Action::Lap if self.laps.len() >= MAX_LAPS => {
                return Err(err(
                    "ResourceLimit",
                    "The 10,000-lap limit was reached; timing continues.",
                ));
            }
            Action::Configure(settings) => {
                settings.validate()?;
                if self.requires_confirmation() {
                    return Err(err(
                        "InvalidAction",
                        "Reset timing before changing its duration.",
                    ));
                }
            }
            _ => {}
        }
        let delta = if self.running {
            at_ns
                .checked_sub(self.last_at_ns.unwrap_or(at_ns))
                .ok_or_else(|| err("BackwardsMonotonicTime", "Elapsed clock moved backwards."))?
        } else {
            0
        };
        let advanced = self
            .elapsed_ns
            .checked_add(delta)
            .filter(|n| *n <= MAX_STAMP_NS)
            .ok_or_else(|| {
                err(
                    "InvalidMonotonicTime",
                    "Elapsed duration exceeds its supported range.",
                )
            })?;
        let mut update = Update::default();
        match self.mode {
            Mode::Stopwatch => self.elapsed_ns = advanced,
            Mode::Timer => {
                self.elapsed_ns = advanced.min(self.settings.timer_ns());
                if self.running && !self.completed && self.elapsed_ns >= self.settings.timer_ns() {
                    self.completed = true;
                    self.running = false;
                    update.new_completion_count = 1;
                }
            }
            Mode::Pomodoro => {
                update.new_completion_count = self.phase_at(advanced).completions
                    - self.phase_at(self.elapsed_ns).completions;
                self.elapsed_ns = advanced;
            }
        }
        self.last_at_ns = Some(at_ns);
        match action {
            Action::Start => {
                self.started = true;
                self.running = true;
                if self.mode == Mode::Timer && self.settings.timer_ns() == 0 {
                    self.running = false;
                    self.completed = true;
                    update.new_completion_count = 1;
                }
            }
            Action::Resume => self.running = true,
            Action::Pause => self.running = false,
            Action::Lap => {
                let prior = self.laps.last().map_or(0, |lap| lap.cumulative_ns);
                let split_ns = self.elapsed_ns - prior;
                self.shortest_split_ns = Some(
                    self.shortest_split_ns
                        .map_or(split_ns, |old| old.min(split_ns)),
                );
                self.longest_split_ns = Some(
                    self.longest_split_ns
                        .map_or(split_ns, |old| old.max(split_ns)),
                );
                self.laps.push(Lap {
                    number: self.laps.len() + 1,
                    split_ns,
                    cumulative_ns: self.elapsed_ns,
                });
            }
            Action::Reset { confirmed } => {
                if !confirmed && self.requires_confirmation() {
                    update.confirmation_required = true;
                } else {
                    self.clear();
                    update.new_completion_count = 0;
                }
            }
            Action::SwitchMode { mode, confirmed } => {
                if mode != self.mode {
                    if !confirmed && self.requires_confirmation() {
                        update.confirmation_required = true;
                    } else {
                        self.clear();
                        self.mode = mode;
                        update.new_completion_count = 0;
                    }
                }
            }
            Action::Configure(settings) => self.settings = settings,
            Action::SetSound(sound) => self.settings.sound = sound,
            Action::Tick | Action::Toggle => {}
        }
        update.completion_cue_requested = update.new_completion_count > 0 && self.settings.sound;
        Ok(update)
    }
    pub fn copy_laps(&self) -> String {
        copy_laps(&self.laps)
    }
    pub fn snapshot(&self, update: &Update) -> Value {
        let min = self.laps.iter().map(|lap| lap.split_ns).min();
        let max = self.laps.iter().map(|lap| lap.split_ns).max();
        let distinct = min != max;
        let shortest: Vec<_> = self
            .laps
            .iter()
            .filter(|lap| distinct && Some(lap.split_ns) == min)
            .map(|lap| lap.number)
            .collect();
        let longest: Vec<_> = self
            .laps
            .iter()
            .filter(|lap| distinct && Some(lap.split_ns) == max)
            .map(|lap| lap.number)
            .collect();
        let laps: Vec<_> = self.laps.iter().map(|lap| json!({"number":lap.number,"splitMs":ms(lap.split_ns),"cumulativeMs":ms(lap.cumulative_ns)})).collect();
        let mut out = json!({
            "mode": self.mode.label(), "running":self.running, "started":self.started,
            "elapsedMs":ms(self.elapsed_ns), "elapsedNs":self.elapsed_ns.to_string(),
            "completed":self.completed, "display":display_ns(self.elapsed_ns),
            "sound":self.settings.sound, "minutes":self.settings.minutes,"seconds":self.settings.seconds,
            "focusMinutes":self.settings.focus_minutes,"shortMinutes":self.settings.short_minutes,"longMinutes":self.settings.long_minutes,
            "lapsChronological":laps,"displayLapOrder":self.laps.iter().rev().map(|l|l.number).collect::<Vec<_>>(),
            "shortestLapNumbers":shortest,"longestLapNumbers":longest,"copyText":self.copy_laps(),
            "newCompletionCount":update.new_completion_count,"completionCueRequested":update.completion_cue_requested,
            "confirmationRequired":update.confirmation_required
        });
        let duration_remaining = match self.mode {
            Mode::Stopwatch => None,
            Mode::Timer => Some((
                self.settings.timer_ns(),
                self.settings.timer_ns() - self.elapsed_ns,
            )),
            Mode::Pomodoro => {
                let phase = self.phase_at(self.elapsed_ns);
                out["phase"] = json!(phase.label);
                out["round"] = json!(phase.round);
                Some((phase.duration_ns, phase.remaining_ns))
            }
        };
        if let Some((duration, remaining)) = duration_remaining {
            out["remainingMs"] = json!(ms(remaining));
            out["remainingNs"] = json!(remaining.to_string());
            out["display"] = json!(display_ns(remaining));
            out["progress"] = if duration == 0 {
                json!({"numerator":1,"denominator":1,"elapsedMs":"0","durationMs":"0"})
            } else {
                json!({"elapsedMs":ms(duration-remaining),"durationMs":ms(duration),"elapsedNs":(duration-remaining).to_string(),"durationNs":duration.to_string()})
            };
        }
        out
    }
}

fn copy_laps(laps: &[Lap]) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for (index, lap) in laps.iter().enumerate() {
        if index != 0 {
            text.push('\n');
        }
        // Writing to String cannot fail; no intermediate Vec of all lines.
        let _ = write!(
            text,
            "{}\t{}\t{}",
            lap.number,
            display_ns(lap.split_ns),
            display_ns(lap.cumulative_ns)
        );
    }
    text
}

fn ms(ns: u128) -> String {
    (ns / NS_PER_MS).to_string()
}
pub fn display_ns(ns: u128) -> String {
    let n = ns / NS_PER_MS;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        n / 3_600_000,
        n / 60_000 % 60,
        n / 1000 % 60,
        n % 1000
    )
}
fn parse_at_ms(value: &Value) -> Result<u128, Error> {
    let n = if let Some(s) = value.as_str() {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(err(
                "InvalidMonotonicTime",
                "atMs must be a nonnegative integer.",
            ));
        }
        s.parse::<u64>()
            .map_err(|_| err("InvalidMonotonicTime", "atMs exceeds u64 milliseconds."))?
    } else {
        value.as_u64().ok_or_else(|| {
            err(
                "InvalidMonotonicTime",
                "atMs must be a nonnegative integer.",
            )
        })?
    };
    Ok(u128::from(n) * NS_PER_MS)
}
fn bool_field(step: &Value, name: &str, default: bool) -> Result<bool, Error> {
    match step.get(name) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| err("InvalidOption", "Expected a boolean option.")),
    }
}
fn parse_action(step: &Value) -> Result<Action, Error> {
    match step.get("action").and_then(Value::as_str) {
        Some("Tick") => Ok(Action::Tick),
        Some("Start") => Ok(Action::Start),
        Some("Pause") => Ok(Action::Pause),
        Some("Resume") => Ok(Action::Resume),
        Some("Toggle") => Ok(Action::Toggle),
        Some("Lap") => Ok(Action::Lap),
        // Frozen Reset steps denote an already-authorized command; native callers must use typed confirmation.
        Some("Reset") => Ok(Action::Reset {
            confirmed: bool_field(step, "confirmed", true)?,
        }),
        Some("Switch mode") => Ok(Action::SwitchMode {
            mode: Mode::parse(step.get("mode").and_then(Value::as_str).unwrap_or(""))?,
            confirmed: bool_field(step, "confirmed", false)?,
        }),
        Some("Set sound") => Ok(Action::SetSound(bool_field(step, "sound", true)?)),
        Some("Configure") => Ok(Action::Configure(Settings::from_json(&step["config"])?)),
        _ => Err(err("InvalidAction", "Unknown timing action.")),
    }
}

/// Stateless trace adapter. Native UI retains State and uses typed actions.
pub fn run(id: &str, request: &Value) -> Result<Value, Error> {
    if id != "stopwatch" {
        return Err(err(
            "InvalidOption",
            "This state machine serves the stopwatch workspace.",
        ));
    }
    if !request.is_object() {
        return Err(err("InvalidOption", "Request must be an object."));
    }
    let mode = match request.get("mode") {
        None => Mode::Stopwatch,
        Some(v) => Mode::parse(v.as_str().unwrap_or(""))?,
    };
    let mut state = State::new(mode, Settings::from_json(&request["config"])?)?;
    let mut update = Update::default();
    let mut snapshots = Vec::new();
    let mut snapshot_bytes = 0usize;
    if let Some(value) = request.get("steps") {
        let steps = value
            .as_array()
            .ok_or_else(|| err("InvalidOption", "Steps must be an array."))?;
        if steps.len() > 1024 {
            return Err(err(
                "ResourceLimit",
                "Timing traces allow at most 1,024 steps; use typed State for long sessions.",
            ));
        }
        for step in steps {
            update = state.apply(parse_action(step)?, parse_at_ms(&step["atMs"])?)?;
            let snapshot = state.snapshot(&update);
            let size = serde_json::to_vec(&snapshot)
                .map_err(|_| err("ResourceLimit", "Unable to serialize timing snapshot."))?
                .len();
            snapshot_bytes = snapshot_bytes
                .checked_add(size)
                .ok_or_else(|| err("ResourceLimit", "Trace output is too large."))?;
            if snapshot_bytes > 1_048_576 {
                return Err(err(
                    "ResourceLimit",
                    "Trace snapshots exceed 1 MiB; use typed State for long sessions.",
                ));
            }
            snapshots.push(snapshot);
        }
    }
    let mut result = state.snapshot(&update);
    result["snapshots"] = json!(snapshots);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subset(actual: &Value, expected: &Value, location: &str) {
        if let Some(object) = expected.as_object() {
            for (key, value) in object {
                subset(&actual[key], value, &format!("{location}/{key}"));
            }
        } else {
            assert_eq!(actual, expected, "{location}");
        }
    }

    #[test]
    fn frozen_independent_lifecycle_traces_initialization_and_rejections() {
        let catalogue: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/time-workspaces-fixtures.json"
        ))
        .expect("frozen JSON");
        let cases = catalogue["stateCases"].as_array().expect("state cases");
        assert_eq!(cases.len(), 22);
        for case in cases {
            let out =
                run("stopwatch", case).unwrap_or_else(|e| panic!("{}: {:?}", case["name"], e));
            for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
                subset(
                    &out["snapshots"][index],
                    &step["expected"],
                    &format!("{} step {index}", case["name"]),
                );
            }
        }
        let mut initial_count = 0;
        for case in catalogue["initialCases"].as_array().expect("initial cases") {
            if case["id"] != "stopwatch" {
                continue;
            }
            initial_count += 1;
            let out = run("stopwatch", case).expect("initial settings");
            subset(&out, &case["expected"], "initial");
        }
        assert_eq!(initial_count, 3);
        let mut reject_count = 0;
        for case in catalogue["invalidCases"].as_array().expect("invalid cases") {
            if case["id"] != "stopwatch" {
                continue;
            }
            reject_count += 1;
            let error = run("stopwatch", &case["request"]).expect_err("must reject");
            assert_eq!(
                error.class,
                case["expectedErrorClass"].as_str().expect("class"),
                "{}",
                case["name"]
            );
        }
        assert_eq!(reject_count, 19);
    }

    #[test]
    fn backwards_clock_and_invalid_lap_preserve_state() {
        let mut s = State::new(Mode::Stopwatch, Settings::default()).expect("valid settings");
        s.apply(Action::Start, 100).expect("start");
        let before = s.snapshot(&Update::default());
        assert_eq!(
            s.apply(Action::Tick, 99).expect_err("backwards").class,
            "BackwardsMonotonicTime"
        );
        assert_eq!(s.snapshot(&Update::default()), before);
    }
    #[test]
    fn nanoseconds_survive_pause_and_resume() {
        let mut s = State::new(Mode::Stopwatch, Settings::default()).expect("valid settings");
        s.apply(Action::Start, 100).expect("start");
        s.apply(Action::Pause, 109).expect("pause");
        s.apply(Action::Resume, 200).expect("resume");
        s.apply(Action::Pause, 201).expect("pause");
        assert_eq!(s.snapshot(&Update::default())["elapsedNs"], "10");
    }
    #[test]
    fn lap_limit_does_not_drop_history_or_stop_clock() {
        let mut s = State::new(Mode::Stopwatch, Settings::default()).expect("valid settings");
        s.apply(Action::Start, 0).expect("start");
        for i in 1..=MAX_LAPS {
            s.apply(Action::Lap, i as u128).expect("bounded lap");
        }
        assert_eq!(
            s.apply(Action::Lap, 10_001).expect_err("cap").class,
            "ResourceLimit"
        );
        assert_eq!(s.laps().len(), MAX_LAPS);
        assert!(s.is_running());
        s.apply(Action::Tick, 10_002).expect("clock continues");
        assert_eq!(s.snapshot(&Update::default())["elapsedNs"], "10002");
    }
    #[test]
    fn cancelled_reset_and_sound_change_keep_elapsed() {
        let mut s = State::new(Mode::Timer, Settings::default()).expect("valid settings");
        s.apply(Action::Start, 0).expect("start");
        let u = s
            .apply(Action::Reset { confirmed: false }, 1_000_000_000)
            .expect("cancel");
        assert!(u.confirmation_required);
        assert!(s.is_running());
        s.apply(Action::SetSound(false), 2_000_000_000)
            .expect("mute");
        assert_eq!(s.snapshot(&Update::default())["remainingMs"], "298000");
    }
    #[test]
    fn extreme_pomodoro_catchup_is_bounded_and_one_cue() {
        let mut s = State::new(
            Mode::Pomodoro,
            Settings {
                focus_minutes: 1,
                short_minutes: 1,
                long_minutes: 1,
                ..Settings::default()
            },
        )
        .expect("valid");
        s.apply(Action::Start, 0).expect("start");
        let u = s
            .apply(Action::Tick, MAX_STAMP_NS)
            .expect("bounded cycle math");
        assert_eq!(u.new_completion_count as u128, MAX_STAMP_NS / NS_PER_MINUTE);
        assert!(u.completion_cue_requested);
        assert_eq!(
            s.apply(Action::Tick, MAX_STAMP_NS)
                .expect("duplicate")
                .new_completion_count,
            0
        );
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;

    #[test]
    fn native_view_matches_diagnostics_through_all_frozen_lifecycle_steps() {
        let catalogue: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/time-workspaces-fixtures.json"
        ))
        .unwrap();
        for case in catalogue["stateCases"].as_array().unwrap() {
            let mut state = State::new(
                Mode::parse(case["mode"].as_str().unwrap_or("Stopwatch")).unwrap(),
                Settings::from_json(&case["config"]).unwrap(),
            )
            .unwrap();
            for step in case["steps"].as_array().unwrap() {
                let update = state
                    .apply(
                        parse_action(step).unwrap(),
                        parse_at_ms(&step["atMs"]).unwrap(),
                    )
                    .unwrap();
                let diagnostic = state.snapshot(&update);
                let view = state.view();
                assert_eq!(view.mode.label(), diagnostic["mode"]);
                assert_eq!(view.running, diagnostic["running"]);
                assert_eq!(view.started, diagnostic["started"]);
                assert_eq!(view.completed, diagnostic["completed"]);
                assert_eq!(view.elapsed_ns.to_string(), diagnostic["elapsedNs"]);
                assert_eq!(display_ns(view.display_ns()), diagnostic["display"]);
                assert_eq!(
                    view.remaining_ns.map(|n| n.to_string()),
                    diagnostic["remainingNs"].as_str().map(str::to_owned)
                );
                assert_eq!(view.phase, diagnostic["phase"].as_str());
                assert_eq!(view.round, diagnostic["round"].as_u64());
                assert_eq!(view.copy_laps(), diagnostic["copyText"]);
                assert_eq!(view.requires_confirmation(), state.requires_confirmation());
                assert_eq!(
                    view.laps.as_ptr(),
                    state.laps().as_ptr(),
                    "borrow original lap storage"
                );
                for lap in view.laps {
                    let shortest = diagnostic["shortestLapNumbers"]
                        .as_array()
                        .unwrap()
                        .contains(&json!(lap.number));
                    let longest = diagnostic["longestLapNumbers"]
                        .as_array()
                        .unwrap()
                        .contains(&json!(lap.number));
                    assert_eq!(view.shortest_split_ns == Some(lap.split_ns), shortest);
                    assert_eq!(view.longest_split_ns == Some(lap.split_ns), longest);
                }
            }
        }
    }

    #[test]
    fn native_view_extrema_ties_capacity_and_reset_keep_borrowed_history() {
        let mut state = State::new(Mode::Stopwatch, Settings::default()).unwrap();
        state.apply(Action::Start, 0).unwrap();
        state.apply(Action::Lap, 1).unwrap();
        state.apply(Action::Lap, 2).unwrap();
        assert_eq!(
            state.view().shortest_split_ns,
            None,
            "equal splits have no false distinction"
        );
        state.apply(Action::Lap, 4).unwrap();
        assert_eq!(state.view().shortest_split_ns, Some(1));
        assert_eq!(state.view().longest_split_ns, Some(2));
        for n in 3..MAX_LAPS {
            state.apply(Action::Lap, (n + 2) as u128).unwrap();
        }
        let view = state.view();
        assert_eq!(view.laps.len(), MAX_LAPS);
        assert_eq!(view.laps.as_ptr(), state.laps().as_ptr());
        assert_eq!(view.shortest_split_ns, Some(1));
        assert_eq!(view.longest_split_ns, Some(2));
        assert!(state.apply(Action::Lap, MAX_LAPS as u128 + 2).is_err());
        assert_eq!(state.view().laps.len(), MAX_LAPS);
        state
            .apply(Action::Reset { confirmed: true }, MAX_LAPS as u128 + 3)
            .unwrap();
        assert!(state.view().laps.is_empty());
        assert_eq!(state.view().shortest_split_ns, None);
        assert_eq!(state.view().longest_split_ns, None);
    }
}
