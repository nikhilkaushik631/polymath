//! One cached Android Pocket engine with a single replaceable pending request.
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub(crate) const MAX_PASSAGE_CHARS: usize = 50_000;

pub(crate) fn validate_text(text: &str) -> Result<&str, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("There is no readable text in this passage.".into());
    }
    if text.chars().take(MAX_PASSAGE_CHARS + 1).count() > MAX_PASSAGE_CHARS {
        return Err(
            "This passage is too long to read at once. Select a shorter section or chapter.".into(),
        );
    }
    Ok(text)
}

#[derive(Default)]
struct Latest<T> {
    active: Option<Arc<AtomicBool>>,
    pending: Option<T>,
}
impl<T> Latest<T> {
    fn replace(&mut self, cancelled: Arc<AtomicBool>, value: T) {
        if let Some(previous) = self.active.replace(cancelled) {
            previous.store(true, Ordering::Release);
        }
        self.pending = Some(value);
    }
    fn take(&mut self) -> Option<T> {
        self.pending.take()
    }
}

#[cfg(target_os = "android")]
mod runtime {
    use super::*;
    use std::sync::{
        Condvar, Mutex, OnceLock,
        mpsc::{self, Receiver, SyncSender},
    };

    pub(crate) enum Event {
        Preparing,
        Speaking,
        Finished(Result<(), String>),
    }
    struct Request {
        text: String,
        cancel: Arc<AtomicBool>,
        events: SyncSender<Event>,
        context: egui::Context,
    }
    impl Request {
        fn send(&self, event: Event) {
            let _ = self.events.try_send(event);
            self.context.request_repaint();
        }
    }
    struct Worker {
        queue: Arc<(Mutex<Latest<Request>>, Condvar)>,
    }
    static WORKER: OnceLock<Result<Worker, String>> = OnceLock::new();

    pub(crate) fn start(
        text: &str,
        cancel: Arc<AtomicBool>,
        context: &egui::Context,
    ) -> Result<Receiver<Event>, String> {
        let text = validate_text(text)?.to_owned();
        let worker = WORKER
            .get_or_init(|| {
                let queue = Arc::new((
                    Mutex::new(Latest {
                        active: None,
                        pending: None,
                    }),
                    Condvar::new(),
                ));
                let thread_queue = queue.clone();
                std::thread::Builder::new()
                    .name("Pocket narration".into())
                    .spawn(move || run(thread_queue))
                    .map_err(|error| error.to_string())?;
                Ok(Worker { queue })
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let (events, receiver) = mpsc::sync_channel(4);
        let mut queue = worker
            .queue
            .0
            .lock()
            .map_err(|_| "Narration queue is unavailable")?;
        queue.replace(
            cancel.clone(),
            Request {
                text,
                cancel,
                events,
                context: context.clone(),
            },
        );
        worker.queue.1.notify_one();
        Ok(receiver)
    }

    fn run(queue: Arc<(Mutex<Latest<Request>>, Condvar)>) {
        let mut engine = None;
        loop {
            let request = {
                let Ok(mut state) = queue.0.lock() else {
                    return;
                };
                while state.pending.is_none() {
                    let Ok(next) = queue.1.wait(state) else {
                        return;
                    };
                    state = next;
                }
                state.take()
            };
            let Some(request) = request else { continue };
            if request.cancel.load(Ordering::Acquire) {
                continue;
            }
            request.send(Event::Preparing);
            let result = play(&mut engine, &request);
            request.send(Event::Finished(result));
        }
    }

    fn play(
        engine: &mut Option<polymath_pocket_voice::Engine>,
        request: &Request,
    ) -> Result<(), String> {
        if engine.is_none() {
            let prepared =
                polymath_android_platform::request("voice.prepare", serde_json::json!({}))?;
            let path = prepared
                .get("path")
                .and_then(serde_json::Value::as_str)
                .ok_or("Pocket voice preparation returned no asset folder")?;
            let path = std::path::Path::new(path)
                .canonicalize()
                .map_err(|error| error.to_string())?;
            let private = polymath_android_platform::files_dir()
                .ok_or("Android private storage is unavailable")?
                .canonicalize()
                .map_err(|error| error.to_string())?;
            if !path.starts_with(private) {
                return Err("Pocket voice assets must stay in private app storage".into());
            }
            if request.cancel.load(Ordering::Acquire) {
                return Ok(());
            }
            *engine =
                Some(polymath_pocket_voice::Engine::load(path).map_err(|error| error.to_string())?);
        }
        if request.cancel.load(Ordering::Acquire) {
            return Ok(());
        }
        let Some(engine) = engine.as_ref() else {
            return Err("Pocket voice is not ready".into());
        };
        let mut playback = polymath_android_platform::PcmPlayback::start(&request.cancel)?;
        let _monitor = playback.monitor(request.cancel.clone())?;
        let mut speaking = false;
        let result = engine
            .generate(&request.text, &request.cancel, &mut |samples| {
                if request.cancel.load(Ordering::Acquire) {
                    return Ok(());
                }
                for chunk in samples.chunks(4800) {
                    let pcm: Vec<i16> = chunk
                        .iter()
                        .map(|sample| {
                            if sample.is_finite() {
                                (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16
                            } else {
                                0
                            }
                        })
                        .collect();
                    playback
                        .push_i16(&pcm, &request.cancel)
                        .map_err(std::io::Error::other)?;
                    if !speaking && !pcm.is_empty() {
                        speaking = true;
                        request.send(Event::Speaking);
                    }
                }
                Ok(())
            })
            .map_err(|error| error.to_string());
        if result.is_err() || request.cancel.load(Ordering::Acquire) {
            let _ = playback.cancel();
            return result;
        }
        playback.finish(&request.cancel)
    }
}
#[cfg(target_os = "android")]
pub(crate) use runtime::{Event, start};

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn replacing_requests_cancels_active_and_keeps_only_latest() {
        let mut queue = Latest::default();
        let first = Arc::new(AtomicBool::new(false));
        queue.replace(first.clone(), 1);
        assert_eq!(queue.take(), Some(1));
        let second = Arc::new(AtomicBool::new(false));
        queue.replace(second.clone(), 2);
        assert!(first.load(Ordering::Acquire));
        let third = Arc::new(AtomicBool::new(false));
        queue.replace(third.clone(), 3);
        assert!(second.load(Ordering::Acquire));
        assert!(!third.load(Ordering::Acquire));
        assert_eq!(queue.take(), Some(3));
        assert_eq!(queue.take(), None);
        third.store(true, Ordering::Release);
        assert!(queue.active.as_ref().unwrap().load(Ordering::Acquire));
    }
    #[test]
    fn passage_limit_counts_unicode_characters_and_rejects_empty_or_oversized_text() {
        assert!(validate_text(" \n\t ").is_err());
        assert_eq!(validate_text("  A passage.  ").unwrap(), "A passage.");
        let maximum = "あ".repeat(MAX_PASSAGE_CHARS);
        assert_eq!(
            validate_text(&maximum).unwrap().chars().count(),
            MAX_PASSAGE_CHARS
        );
        assert!(validate_text(&(maximum + "a")).is_err());
    }
}
