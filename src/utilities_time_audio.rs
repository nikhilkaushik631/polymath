//! On-demand, output-only completion cue. No files, microphone, speech
//! models, network, subprocesses or speaker playback in the unit tests.
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    mpsc,
};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CueStage {
    Queued,
    Started,
    Completed,
    Muted,
    Cancelled,
    Failed(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CueStatus {
    pub generation: u64,
    pub stage: CueStage,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestOutcome {
    Queued,
    Muted,
    Duplicate,
}

pub trait CueDriver {
    fn start(&mut self) -> Result<(), String>;
    /// True only when the finite sample sequence completed.
    fn finished(&mut self) -> Result<bool, String>;
    fn stop(&mut self);
}
type Factory = Box<dyn FnOnce() -> Result<Box<dyn CueDriver>, String> + Send>;
#[derive(Default)]
struct StatusState {
    watermark: u64,
    pending: Option<CueStatus>,
}
type StatusSlot = Arc<Mutex<StatusState>>;
fn publish(slot: &StatusSlot, generation: u64, stage: CueStage) {
    if let Ok(mut state) = slot.lock() {
        if generation < state.watermark {
            return;
        }
        state.watermark = generation;
        state.pending = Some(CueStatus { generation, stage });
    }
}
fn short_error(message: String) -> String {
    message.chars().take(256).collect()
}

pub struct CueClient {
    factory: Option<Factory>,
    sender: Option<mpsc::SyncSender<u64>>,
    worker: Option<JoinHandle<()>>,
    status: StatusSlot,
    muted: Arc<AtomicBool>,
    cancel_through: Arc<AtomicU64>,
    shutdown: Arc<AtomicBool>,
    highest_generation: u64,
    inflight: Arc<AtomicUsize>,
}
impl CueClient {
    pub fn with_factory(factory: Factory) -> Self {
        Self {
            factory: Some(factory),
            sender: None,
            worker: None,
            status: Arc::new(Mutex::new(StatusState::default())),
            muted: Arc::new(AtomicBool::new(false)),
            cancel_through: Arc::new(AtomicU64::new(0)),
            shutdown: Arc::new(AtomicBool::new(false)),
            highest_generation: 0,
            inflight: Arc::new(AtomicUsize::new(0)),
        }
    }
    pub fn native() -> Self {
        Self::with_factory(Box::new(|| Ok(Box::new(native::CpalCue::default()))))
    }
    pub fn set_muted(&mut self, muted: bool) {
        self.muted.store(muted, Ordering::Release);
        if muted {
            self.cancel_through
                .store(self.highest_generation, Ordering::Release);
        }
    }
    /// Starts one worker only after an unmuted cue is explicitly requested.
    fn ensure_worker(&mut self) -> Result<(), String> {
        if self.sender.is_some() {
            return Ok(());
        }
        let factory = self
            .factory
            .take()
            .ok_or("The sound worker is unavailable.")?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let (status, muted, cancel, shutdown) = (
            self.status.clone(),
            self.muted.clone(),
            self.cancel_through.clone(),
            self.shutdown.clone(),
        );
        let inflight = self.inflight.clone();
        let worker = std::thread::Builder::new()
            .name("polymath-completion-cue".into())
            .spawn(move || run_worker(factory, receiver, status, muted, cancel, shutdown, inflight))
            .map_err(|e| format!("Could not start the completion sound worker: {e}"))?;
        self.sender = Some(sender);
        self.worker = Some(worker);
        Ok(())
    }
    /// Generation must increase for each *logical* completion update. A delayed
    /// multi-phase update receives one generation, not one per skipped phase.
    pub fn request(&mut self, generation: u64) -> Result<RequestOutcome, String> {
        if generation == 0 {
            return Err("Cue generations start at one.".into());
        }
        if generation <= self.highest_generation {
            return Ok(RequestOutcome::Duplicate);
        }
        self.highest_generation = generation;
        if self.muted.load(Ordering::Acquire) {
            self.cancel_through.store(generation, Ordering::Release);
            publish(&self.status, generation, CueStage::Muted);
            return Ok(RequestOutcome::Muted);
        }
        if let Err(error) = self.ensure_worker() {
            publish(
                &self.status,
                generation,
                CueStage::Failed(short_error(error.clone())),
            );
            return Err(error);
        }
        // Publish before sending: a fast worker must not have Completed replaced
        // with an older Queued event from the UI thread.
        publish(&self.status, generation, CueStage::Queued);
        self.inflight.fetch_add(1, Ordering::AcqRel);
        let sent = self
            .sender
            .as_ref()
            .ok_or("The sound queue is unavailable.")?
            .try_send(generation)
            .map_err(|error| match error {
                mpsc::TrySendError::Full(_) => {
                    "The completion sound queue is busy; this cue was not replayed.".to_owned()
                }
                mpsc::TrySendError::Disconnected(_) => {
                    "The completion sound worker stopped.".to_owned()
                }
            });
        if let Err(error) = sent {
            self.inflight.fetch_sub(1, Ordering::AcqRel);
            publish(&self.status, generation, CueStage::Failed(error.clone()));
            return Err(error);
        }
        Ok(RequestOutcome::Queued)
    }
    /// Latest bounded status only. Ignore older generations when updating UI.
    pub fn take_status(&self) -> Option<CueStatus> {
        self.status
            .lock()
            .ok()
            .and_then(|mut slot| slot.pending.take())
    }
    pub fn worker_started(&self) -> bool {
        self.worker.is_some()
    }
}
impl super::host::CompletionAudio for CueClient {
    fn enqueue_completion(&mut self) -> Result<(), String> {
        let generation = self
            .highest_generation
            .checked_add(1)
            .ok_or("Cue generation exhausted.")?;
        self.request(generation).map(|_| ())
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.set_muted(!enabled);
    }
    fn has_pending_work(&self) -> bool {
        self.inflight.load(Ordering::Acquire) != 0
            && self
                .worker
                .as_ref()
                .is_some_and(|worker| !worker.is_finished())
    }
    fn take_feedback(&mut self) -> Option<Result<(), String>> {
        if self.inflight.load(Ordering::Acquire) != 0
            && self.worker.as_ref().is_some_and(JoinHandle::is_finished)
        {
            self.inflight.store(0, Ordering::Release);
            return Some(Err(
                "The sound worker stopped before completing its cue.".into()
            ));
        }
        let status = self.take_status()?;
        if status.generation != self.highest_generation {
            return None;
        }
        match status.stage {
            CueStage::Failed(error) => Some(Err(error)),
            CueStage::Started | CueStage::Completed => Some(Ok(())),
            _ => None,
        }
    }
}
impl Drop for CueClient {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        self.sender.take();
        // Never block the app on an OS audio-device call. Normally the worker
        // observes shutdown within its 10/20ms poll; a blocked native call is an
        // explicit limitation, not a claimed cancellable hard deadline.
        if let Some(worker) = self.worker.take() {
            if worker.is_finished() {
                let _ = worker.join();
            }
        }
    }
}
fn run_worker(
    factory: Factory,
    receiver: mpsc::Receiver<u64>,
    status: StatusSlot,
    muted: Arc<AtomicBool>,
    cancel: Arc<AtomicU64>,
    shutdown: Arc<AtomicBool>,
    inflight: Arc<AtomicUsize>,
) {
    let mut factory = Some(factory);
    let mut driver: Option<Box<dyn CueDriver>> = None;
    while !shutdown.load(Ordering::Acquire) {
        let generation = match receiver.recv_timeout(Duration::from_millis(20)) {
            Ok(value) => value,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        struct Pending(Arc<AtomicUsize>);
        impl Drop for Pending {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::AcqRel);
            }
        }
        let _pending = Pending(inflight.clone());
        let cancelled = || {
            shutdown.load(Ordering::Acquire)
                || muted.load(Ordering::Acquire)
                || generation <= cancel.load(Ordering::Acquire)
        };
        if cancelled() {
            publish(&status, generation, CueStage::Cancelled);
            continue;
        }
        if driver.is_none() {
            let Some(create) = factory.take() else {
                publish(
                    &status,
                    generation,
                    CueStage::Failed("Sound initialization is unavailable.".into()),
                );
                continue;
            };
            match create() {
                Ok(created) => driver = Some(created),
                Err(error) => {
                    publish(&status, generation, CueStage::Failed(short_error(error)));
                    continue;
                }
            }
        }
        let Some(output) = driver.as_mut() else {
            break;
        };
        if cancelled() {
            publish(&status, generation, CueStage::Cancelled);
            continue;
        }
        if let Err(error) = output.start() {
            output.stop();
            publish(&status, generation, CueStage::Failed(short_error(error)));
            continue;
        }
        publish(&status, generation, CueStage::Started);
        let deadline = Instant::now();
        let ending = loop {
            if cancelled() {
                break CueStage::Cancelled;
            }
            match output.finished() {
                Ok(true) => break CueStage::Completed,
                Ok(false) => {}
                Err(error) => break CueStage::Failed(short_error(error)),
            }
            if deadline.elapsed() > Duration::from_secs(1) {
                break CueStage::Failed("Audio output did not finish its bounded cue.".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        output.stop();
        publish(&status, generation, ending);
    }
    if let Some(output) = driver.as_mut() {
        output.stop();
    }
    inflight.store(0, Ordering::Release);
}

/// One 180ms tone, generated as samples. No allocation or locking per sample.
struct Tone {
    frame: u32,
    frames: u32,
    rate: u32,
}
impl Tone {
    fn new(rate: u32) -> Result<Self, String> {
        if !(8_000..=384_000).contains(&rate) {
            return Err("Unsupported cue sample rate.".into());
        }
        Ok(Self {
            frame: 0,
            frames: rate * 180 / 1000,
            rate,
        })
    }
    fn sample(&mut self) -> Option<f32> {
        if self.frame >= self.frames {
            return None;
        }
        let attack = (self.frame as f32 / (self.rate as f32 * 0.005)).min(1.0);
        let release = ((self.frames - self.frame) as f32 / (self.rate as f32 * 0.020)).min(1.0);
        let phase = self.frame as f32 * (880.0 * std::f32::consts::TAU / self.rate as f32);
        self.frame += 1;
        Some(phase.sin() * 0.08 * attack * release)
    }
}

mod native {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    #[derive(Default)]
    pub struct CpalCue {
        stream: Option<cpal::Stream>,
        finished: Arc<AtomicBool>,
        error: Arc<Mutex<Option<String>>>,
    }
    impl CueDriver for CpalCue {
        fn start(&mut self) -> Result<(), String> {
            self.stop();
            self.finished.store(false, Ordering::Release);
            if let Ok(mut error) = self.error.lock() {
                *error = None;
            }
            let device = cpal::default_host()
                .default_output_device()
                .ok_or("No audio output device.")?;
            let supported = device.default_output_config().map_err(|e| e.to_string())?;
            let config = supported.config();
            if !(1..=32).contains(&config.channels) {
                return Err("Unsupported audio output channel count.".into());
            }
            let stream = match supported.sample_format() {
                cpal::SampleFormat::F32 => {
                    stream::<f32>(&device, &config, self.finished.clone(), self.error.clone())
                }
                cpal::SampleFormat::I16 => {
                    stream::<i16>(&device, &config, self.finished.clone(), self.error.clone())
                }
                cpal::SampleFormat::U16 => {
                    stream::<u16>(&device, &config, self.finished.clone(), self.error.clone())
                }
                _ => Err("Unsupported audio output sample format.".into()),
            }?;
            stream.play().map_err(|e| e.to_string())?;
            self.stream = Some(stream);
            Ok(())
        }
        fn finished(&mut self) -> Result<bool, String> {
            if let Ok(mut slot) = self.error.lock() {
                if let Some(error) = slot.take() {
                    return Err(error);
                }
            }
            Ok(self.finished.load(Ordering::Acquire))
        }
        fn stop(&mut self) {
            self.stream = None;
        }
    }
    #[derive(Default)]
    struct PlaybackDrain {
        prior_callback: Option<cpal::StreamInstant>,
        tail_deadline: Option<cpal::StreamInstant>,
    }
    impl PlaybackDrain {
        fn observe(
            &mut self,
            timestamp: cpal::OutputStreamTimestamp,
        ) -> Result<bool, &'static str> {
            if self
                .prior_callback
                .is_some_and(|prior| timestamp.callback < prior)
                || timestamp.playback < timestamp.callback
            {
                return Err("Audio playback timestamps are unsupported or moved backwards.");
            }
            self.prior_callback = Some(timestamp.callback);
            Ok(self
                .tail_deadline
                .is_some_and(|end| timestamp.callback >= end))
        }
        fn final_frame(
            &mut self,
            playback: cpal::StreamInstant,
            frames: usize,
            rate: u32,
        ) -> Result<(), &'static str> {
            if frames == 0 || rate == 0 {
                return Err("Invalid audio tail duration.");
            }
            let nanos = (frames as u128)
                .checked_mul(1_000_000_000)
                .and_then(|n| n.checked_add(u128::from(rate) - 1))
                .ok_or("Audio tail duration overflow.")?
                / u128::from(rate);
            let nanos = u64::try_from(nanos).map_err(|_| "Audio tail duration overflow.")?;
            self.tail_deadline = Some(
                playback
                    .add(Duration::from_nanos(nanos))
                    .ok_or("Audio playback deadline overflow.")?,
            );
            Ok(())
        }
    }
    fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        done: Arc<AtomicBool>,
        error: Arc<Mutex<Option<String>>>,
    ) -> Result<cpal::Stream, String> {
        let mut tone = Tone::new(config.sample_rate.0)?;
        let channels = usize::from(config.channels);
        let mut drain = PlaybackDrain::default();
        let mut failed = false;
        let callback_error = error.clone();
        device
            .build_output_stream(
                config,
                move |samples: &mut [T], info| {
                    let timestamp = info.timestamp();
                    let mut problem = None;
                    if !failed {
                        match drain.observe(timestamp) {
                            Ok(true) => done.store(true, Ordering::Release),
                            Ok(false) => {}
                            Err(message) => {
                                failed = true;
                                problem = Some(message);
                            }
                        }
                    }
                    for (index, frame) in samples.chunks_mut(channels).enumerate() {
                        let sample = if failed {
                            0.0
                        } else {
                            tone.sample().unwrap_or(0.0)
                        };
                        if !failed && tone.frame == tone.frames && drain.tail_deadline.is_none() {
                            match index
                                .checked_add(1)
                                .ok_or("Audio buffer offset overflow.")
                                .and_then(|frames| {
                                    drain.final_frame(timestamp.playback, frames, tone.rate)
                                }) {
                                Ok(()) => {}
                                Err(message) => {
                                    failed = true;
                                    problem = Some(message);
                                }
                            }
                        }
                        for target in frame {
                            *target = T::from_sample(sample);
                        }
                    }
                    if let Some(message) = problem {
                        if let Ok(mut slot) = callback_error.try_lock() {
                            if slot.is_none() {
                                *slot = Some(message.to_owned());
                            }
                        }
                    }
                },
                move |failure| {
                    if let Ok(mut slot) = error.try_lock() {
                        if slot.is_none() {
                            *slot = Some(short_error(failure.to_string()));
                        }
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn instant(nanos: u32) -> cpal::StreamInstant {
            cpal::StreamInstant::new(1, nanos)
        }
        #[test]
        fn generated_samples_wait_until_predicted_final_frame_delivery() {
            let mut drain = PlaybackDrain::default();
            assert!(
                !drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(0),
                        playback: instant(20_000_000)
                    })
                    .unwrap()
            );
            drain.final_frame(instant(20_000_000), 8640, 48000).unwrap();
            // All180ms of samples could be generated in the first callback, yet
            // playback is predicted to complete200ms after its callback time.
            assert!(
                !drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(30_000_000),
                        playback: instant(210_000_000)
                    })
                    .unwrap()
            );
            assert!(
                !drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(199_999_999),
                        playback: instant(220_000_000)
                    })
                    .unwrap()
            );
            assert!(
                drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(200_000_000),
                        playback: instant(220_000_000)
                    })
                    .unwrap()
            );
        }
        #[test]
        fn tail_math_rounds_up_and_rejects_invalid_playback_clocks() {
            let mut drain = PlaybackDrain::default();
            drain.final_frame(instant(0), 1, 44100).unwrap();
            assert_eq!(
                drain
                    .tail_deadline
                    .unwrap()
                    .duration_since(&instant(0))
                    .unwrap()
                    .as_nanos(),
                22676
            );
            assert!(drain.final_frame(instant(0), 0, 44100).is_err());
            assert!(drain.final_frame(instant(0), 1, 0).is_err());
            assert!(
                drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(10),
                        playback: instant(9)
                    })
                    .is_err()
            );
            drain
                .observe(cpal::OutputStreamTimestamp {
                    callback: instant(20),
                    playback: instant(30),
                })
                .unwrap();
            assert!(
                drain
                    .observe(cpal::OutputStreamTimestamp {
                        callback: instant(19),
                        playback: instant(30)
                    })
                    .is_err()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    struct Fake {
        starts: Arc<AtomicUsize>,
        fail: bool,
    }
    impl CueDriver for Fake {
        fn start(&mut self) -> Result<(), String> {
            self.starts.fetch_add(1, Ordering::SeqCst);
            if self.fail {
                Err("synthetic init error".into())
            } else {
                Ok(())
            }
        }
        fn finished(&mut self) -> Result<bool, String> {
            Ok(true)
        }
        fn stop(&mut self) {}
    }
    fn await_terminal(client: &CueClient) -> CueStatus {
        let deadline = Instant::now();
        loop {
            if let Some(status) = client.take_status() {
                if !matches!(status.stage, CueStage::Queued | CueStage::Started) {
                    return status;
                }
            }
            assert!(
                deadline.elapsed() < Duration::from_secs(2),
                "fake audio timeout"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn muted_request_does_not_initialize_worker_or_replay_after_unmuting() {
        let starts = Arc::new(AtomicUsize::new(0));
        let shared = starts.clone();
        let mut client = CueClient::with_factory(Box::new(move || {
            Ok(Box::new(Fake {
                starts: shared,
                fail: false,
            }))
        }));
        client.set_muted(true);
        assert_eq!(client.request(1), Ok(RequestOutcome::Muted));
        assert!(!client.worker_started());
        client.set_muted(false);
        assert_eq!(client.request(1), Ok(RequestOutcome::Duplicate));
        assert_eq!(client.request(2), Ok(RequestOutcome::Queued));
        assert_eq!(await_terminal(&client).stage, CueStage::Completed);
        assert_eq!(client.request(2), Ok(RequestOutcome::Duplicate));
        assert_eq!(starts.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn initialization_failure_is_visible_and_same_generation_is_not_retried() {
        let starts = Arc::new(AtomicUsize::new(0));
        let shared = starts.clone();
        let mut client = CueClient::with_factory(Box::new(move || {
            Ok(Box::new(Fake {
                starts: shared,
                fail: true,
            }))
        }));
        client.request(1).unwrap();
        assert!(matches!(await_terminal(&client).stage, CueStage::Failed(_)));
        assert_eq!(client.request(1), Ok(RequestOutcome::Duplicate));
        assert_eq!(starts.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn generated_tone_has_finite_samples_safe_gain_and_exact_duration() {
        for rate in [8_000, 44_100, 48_000, 384_000] {
            let mut tone = Tone::new(rate).unwrap();
            let mut count = 0;
            while let Some(sample) = tone.sample() {
                assert!(sample.is_finite() && sample.abs() <= 0.081);
                count += 1;
            }
            assert_eq!(count, rate * 180 / 1000);
            assert!(tone.sample().is_none());
        }
        assert!(Tone::new(0).is_err());
        assert!(Tone::new(u32::MAX).is_err());
    }
    #[test]
    fn status_watermark_survives_take_and_rejects_old_worker_publications() {
        let slot = Arc::new(Mutex::new(StatusState::default()));
        publish(&slot, 3, CueStage::Failed("queue busy".into()));
        publish(&slot, 1, CueStage::Started);
        publish(&slot, 2, CueStage::Completed);
        assert_eq!(
            slot.lock().unwrap().pending.take(),
            Some(CueStatus {
                generation: 3,
                stage: CueStage::Failed("queue busy".into())
            })
        );
        publish(&slot, 2, CueStage::Completed);
        assert!(slot.lock().unwrap().pending.is_none());
        publish(&slot, 4, CueStage::Started);
        publish(&slot, 4, CueStage::Completed);
        assert_eq!(
            slot.lock().unwrap().pending.as_ref().unwrap().stage,
            CueStage::Completed
        );
    }
}
