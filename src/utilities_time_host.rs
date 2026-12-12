//! Retained timing service with injected platform clock and output-only audio.
//! Pure injected boundary except the explicitly named MacClock implementation.
use polymath_local_tools::{time_computations as computations, time_timing as timing};
use std::time::Duration;

pub trait ClockSource {
    fn continuous_ns(&mut self) -> Result<u128, String>;
    fn utc(&mut self) -> Result<String, String>;
}

/// Completion audio must enqueue bounded work, not block the UI or open files.
/// A failed attempt is visible and is never automatically replayed.
pub trait CompletionAudio {
    fn enqueue_completion(&mut self) -> Result<(), String>;
    fn set_enabled(&mut self, _enabled: bool) {}
    fn has_pending_work(&self) -> bool {
        false
    }
    fn take_feedback(&mut self) -> Option<Result<(), String>> {
        None
    }
}

#[cfg(target_os = "macos")]
pub struct MacClock;
#[cfg(target_os = "macos")]
impl ClockSource for MacClock {
    fn continuous_ns(&mut self) -> Result<u128, String> {
        super::clock::continuous_ns()
    }
    fn utc(&mut self) -> Result<String, String> {
        let elapsed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "The system clock is before the supported Unix epoch.".to_owned())?;
        let nanos = i128::try_from(elapsed.as_nanos())
            .map_err(|_| "The system clock is outside the supported range.".to_owned())?;
        let timestamp = jiff::Timestamp::from_nanosecond(nanos).map_err(|e| e.to_string())?;
        let text = timestamp.to_string();
        computations::parse_instant(&text).map_err(|e| e.message)?;
        Ok(text)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Poll {
    pub next_repaint: Option<Duration>,
    /// At most once per elapsed second; recompute visible live cards only then.
    pub wall_changed: bool,
    pub completions: u64,
}

/// Store in Utilities, outside the eight evictable tool Sessions. Navigation,
/// scanner suspend, clipboard success and unrelated utility jobs never reset it.
pub struct TimeService {
    timing: timing::State,
    clock_error: Option<String>,
    action_error: Option<String>,
    wall_error: Option<String>,
    audio_notice: Option<String>,
    wall_reference: Option<String>,
    next_wall_sample_ns: Option<u128>,
}
impl TimeService {
    pub fn new() -> Result<Self, timing::Error> {
        Ok(Self {
            timing: timing::State::new(timing::Mode::Stopwatch, timing::Settings::default())?,
            clock_error: None,
            action_error: None,
            wall_error: None,
            audio_notice: None,
            wall_reference: None,
            next_wall_sample_ns: None,
        })
    }
    pub fn view(&self) -> timing::TimingView<'_> {
        self.timing.view()
    }
    pub fn clock_error(&self) -> Option<&str> {
        self.clock_error.as_deref()
    }
    pub fn action_error(&self) -> Option<&str> {
        self.action_error.as_deref()
    }
    pub fn audio_notice(&self) -> Option<&str> {
        self.audio_notice.as_deref()
    }
    pub fn wall_error(&self) -> Option<&str> {
        self.wall_error.as_deref()
    }
    /// No stale wall value is advertised as current after a clock failure.
    pub fn wall_reference(&self) -> Option<&str> {
        if self.wall_error.is_some() || self.clock_error.is_some() {
            None
        } else {
            self.wall_reference.as_deref()
        }
    }
    pub fn has_retained_work(&self) -> bool {
        self.timing.requires_confirmation()
    }
    pub fn copy_laps_explicit(&self) -> String {
        self.timing.copy_laps()
    }

    fn read_clock(&mut self, source: &mut impl ClockSource) -> Result<u128, String> {
        source.continuous_ns().inspect_err(|error| {
            self.clock_error = Some(format!("Elapsed clock unavailable: {error} Timing state is retained; no wall-clock substitute is used."));
        })
    }
    fn record_update(&mut self, update: timing::Update, audio: &mut impl CompletionAudio) {
        if update.completion_cue_requested {
            self.audio_notice = audio.enqueue_completion().err().map(|error| {
                format!("Completion sound unavailable: {error} The timer still completed.")
            });
        }
    }
    fn apply_at(
        &mut self,
        action: timing::Action,
        now: u128,
        audio: &mut impl CompletionAudio,
    ) -> Result<timing::Update, String> {
        match self.timing.apply(action, now) {
            Ok(update) => {
                self.clock_error = None;
                self.action_error = None;
                audio.set_enabled(self.timing.settings().sound);
                self.record_update(update, audio);
                Ok(update)
            }
            Err(error) => {
                if matches!(
                    error.class.as_str(),
                    "BackwardsMonotonicTime" | "InvalidMonotonicTime"
                ) {
                    self.clock_error = Some(error.message.clone());
                } else {
                    self.action_error = Some(error.message.clone());
                }
                Err(error.message)
            }
        }
    }
    pub fn action(
        &mut self,
        action: timing::Action,
        source: &mut impl ClockSource,
        audio: &mut impl CompletionAudio,
    ) -> Result<timing::Update, String> {
        let now = self.read_clock(source)?;
        self.apply_at(action, now, audio)
    }
    /// Call at the start of Utilities::tick, before its early no-job return.
    /// This is also called while another app workspace is active.
    pub fn poll(
        &mut self,
        source: &mut impl ClockSource,
        audio: &mut impl CompletionAudio,
        visible_timing: bool,
        visible_live_cards: bool,
    ) -> Poll {
        if let Some(result) = audio.take_feedback() {
            self.audio_notice = result
                .err()
                .map(|error| format!("Completion sound unavailable: {error} Timing continues."));
        }
        let need_clock =
            self.timing.is_running() || self.clock_error.is_some() || visible_live_cards;
        if !need_clock {
            return Poll {
                next_repaint: audio
                    .has_pending_work()
                    .then_some(Duration::from_millis(50)),
                ..Poll::default()
            };
        }
        let mut poll = Poll {
            next_repaint: Some(Duration::from_millis(
                if self.timing.is_running() && visible_timing {
                    33
                } else if self.timing.is_running() {
                    250
                } else {
                    1000
                },
            )),
            ..Poll::default()
        };
        let Ok(now) = self.read_clock(source) else {
            return poll;
        };
        if self.timing.is_running() || self.clock_error.is_some() {
            match self.apply_at(timing::Action::Tick, now, audio) {
                Ok(update) => poll.completions = update.new_completion_count,
                Err(_) => return poll,
            }
        }
        if visible_live_cards && self.next_wall_sample_ns.is_none_or(|next| now >= next) {
            self.next_wall_sample_ns = now.checked_add(1_000_000_000);
            match source.utc().and_then(|text| {
                computations::parse_instant(&text)
                    .map(|_| text)
                    .map_err(|e| e.message)
            }) {
                Ok(text) => {
                    self.wall_error = None;
                    self.wall_reference = Some(text);
                    poll.wall_changed = true;
                }
                Err(error) => self.wall_error = Some(format!("Current time unavailable: {error}")),
            }
        }
        poll
    }
    /// Explicit Refresh captures a new UTC sample; no fake advancing reference.
    pub fn refresh_wall(&mut self, source: &mut impl ClockSource) -> Result<&str, String> {
        match source.utc().and_then(|text| {
            computations::parse_instant(&text)
                .map(|_| text)
                .map_err(|e| e.message)
        }) {
            Ok(text) => {
                self.wall_error = None;
                self.wall_reference = Some(text);
            }
            Err(error) => {
                self.wall_error = Some(error.clone());
                return Err(error);
            }
        }
        self.wall_reference
            .as_deref()
            .ok_or_else(|| "Current time unavailable.".into())
    }
    /// The global Reset tool action restores route defaults; the timer's Reset
    /// button instead clears elapsed work while retaining chosen durations.
    pub fn restore_defaults_confirmed(&mut self, confirmed: bool) -> Result<bool, timing::Error> {
        if self.has_retained_work() && !confirmed {
            return Ok(false);
        }
        *self = Self::new()?;
        Ok(true)
    }
    /// Destructive, explicitly confirmed discard must remain possible even if
    /// the OS clock is broken. It never invents an elapsed reading.
    pub fn discard_confirmed(&mut self, confirmed: bool) -> Result<bool, timing::Error> {
        if self.has_retained_work() && !confirmed {
            return Ok(false);
        }
        self.timing = timing::State::new(self.timing.mode(), self.timing.settings())?;
        self.clock_error = None;
        self.action_error = None;
        self.audio_notice = None;
        Ok(true)
    }
}

/// Host assembles these flags from Polymath's current overlay/input state.
/// The widget must additionally reject repeat=true and consume exactly one key.
#[derive(Default)]
pub struct ShortcutScope {
    pub active_utilities: bool,
    pub selected_stopwatch: bool,
    pub root_viewport_focused: bool,
    pub overlay_open: bool,
    pub widget_has_focus: bool,
    pub text_input_active: bool,
    pub recording_shortcut: bool,
}
impl ShortcutScope {
    pub fn permits_timing_keys(&self) -> bool {
        self.active_utilities
            && self.selected_stopwatch
            && self.root_viewport_focused
            && !self.overlay_open
            && !self.widget_has_focus
            && !self.text_input_active
            && !self.recording_shortcut
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Clock {
        ns: u128,
        broken: bool,
    }
    impl ClockSource for Clock {
        fn continuous_ns(&mut self) -> Result<u128, String> {
            if self.broken {
                Err("synthetic failure".into())
            } else {
                Ok(self.ns)
            }
        }
        fn utc(&mut self) -> Result<String, String> {
            Ok("2024-01-01T00:00:00Z".into())
        }
    }
    #[derive(Default)]
    struct Audio {
        attempts: usize,
        fail: bool,
    }
    impl CompletionAudio for Audio {
        fn enqueue_completion(&mut self) -> Result<(), String> {
            self.attempts += 1;
            if self.fail {
                Err("synthetic device failure".into())
            } else {
                Ok(())
            }
        }
    }
    #[test]
    fn hidden_completion_is_once_and_audio_failure_does_not_restart_it() {
        let mut service = TimeService::new().unwrap();
        let mut clock = Clock {
            ns: 0,
            broken: false,
        };
        let mut audio = Audio {
            fail: true,
            ..Audio::default()
        };
        service
            .action(
                timing::Action::SwitchMode {
                    mode: timing::Mode::Timer,
                    confirmed: true,
                },
                &mut clock,
                &mut audio,
            )
            .unwrap();
        service
            .action(
                timing::Action::Configure(timing::Settings {
                    minutes: 0,
                    seconds: 1,
                    ..timing::Settings::default()
                }),
                &mut clock,
                &mut audio,
            )
            .unwrap();
        service
            .action(timing::Action::Start, &mut clock, &mut audio)
            .unwrap();
        clock.ns = 5_000_000_000;
        assert_eq!(
            service
                .poll(&mut clock, &mut audio, false, false)
                .completions,
            1
        );
        service.poll(&mut clock, &mut audio, false, false);
        assert_eq!(audio.attempts, 1);
        assert!(service.audio_notice().is_some());
        assert!(service.has_retained_work());
    }
    #[test]
    fn clock_failure_preserves_elapsed_then_recovers_without_wall_fallback() {
        let mut service = TimeService::new().unwrap();
        let mut clock = Clock {
            ns: 0,
            broken: false,
        };
        let mut audio = Audio::default();
        service
            .action(timing::Action::Start, &mut clock, &mut audio)
            .unwrap();
        clock.broken = true;
        clock.ns = 5_000_000_000;
        service.poll(&mut clock, &mut audio, false, false);
        assert_eq!(service.view().elapsed_ns, 0);
        assert!(service.clock_error().is_some());
        clock.broken = false;
        clock.ns = 9_000_000_000;
        service.poll(&mut clock, &mut audio, true, false);
        assert_eq!(service.view().elapsed_ns, 9_000_000_000);
        assert!(service.clock_error().is_none());
        assert!(!service.discard_confirmed(false).unwrap());
        clock.broken = true;
        assert!(
            service
                .action(timing::Action::Tick, &mut clock, &mut audio)
                .is_err()
        );
        assert!(service.clock_error().is_some());
        assert!(service.discard_confirmed(true).unwrap());
        assert!(!service.has_retained_work());
    }
    #[test]
    fn key_scope_requires_the_actual_unobstructed_root_workspace() {
        let mut scope = ShortcutScope {
            active_utilities: true,
            selected_stopwatch: true,
            root_viewport_focused: true,
            ..ShortcutScope::default()
        };
        assert!(scope.permits_timing_keys());
        scope.overlay_open = true;
        assert!(!scope.permits_timing_keys());
        scope.overlay_open = false;
        scope.widget_has_focus = true;
        assert!(!scope.permits_timing_keys());
        scope.widget_has_focus = false;
        scope.selected_stopwatch = false;
        assert!(!scope.permits_timing_keys());
    }
}
