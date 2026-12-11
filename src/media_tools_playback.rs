//! Disposable, local selection playback for Mac Media tools.
//! The worker owns its temporary directory until both render and playback exit.
use crate::media_tools_core as core;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

static NEXT_PREVIEW: AtomicU64 = AtomicU64::new(0);
const PREVIEW_SECONDS: f64 = 30.0;

struct TemporaryPreview(PathBuf);
impl TemporaryPreview {
    fn create() -> Result<Self, String> {
        for _ in 0..16 {
            let index = NEXT_PREVIEW.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "polymath-media-listen-{}-{index}",
                std::process::id()
            ));
            let mut builder = std::fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("Cannot prepare audio preview: {error}")),
            }
        }
        Err("Cannot allocate a new audio preview folder.".into())
    }
}
impl Drop for TemporaryPreview {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn selection_window(request: &mut core::Request, duration: f64) -> Result<bool, String> {
    if request.sources.len() != 1 {
        return Err("Select one audio source to preview.".into());
    }
    let (start, end) = match &mut request.operation {
        core::Operation::AudioTrim {
            start, end, format, ..
        } => {
            *format = core::AudioFormat::Wav;
            (*start, *end)
        }
        core::Operation::ExtractAudio { format, .. }
        | core::Operation::AudioVolume { format, .. }
        | core::Operation::AudioProcess { format, .. } => {
            *format = core::AudioFormat::Wav;
            (
                request.audio_start.unwrap_or(0.0),
                request.audio_end.unwrap_or(duration),
            )
        }
        _ => {
            return Err("Selection playback is available for single-file audio tools.".into());
        }
    };
    if !start.is_finite()
        || !end.is_finite()
        || start < 0.0
        || end - start < 0.25
        || end > duration + 0.05
    {
        return Err("Choose a valid audio selection of at least 0.25 seconds.".into());
    }
    let output_duration = request.transform.output_duration(end - start)?;
    if [request.fade_in, request.fade_out]
        .iter()
        .any(|x| !x.is_finite() || *x < 0.0)
        || request.fade_in + request.fade_out > output_duration
    {
        return Err("Fades must fit inside the resulting audio duration.".into());
    }
    // The renderer caps final output, after full selection fades are applied.
    // Moving the selection endpoint here would shift the fade-out curve.
    let shortened = output_duration > PREVIEW_SECONDS;
    Ok(shortened)
}

enum Event {
    Playing(bool),
    Finished(Result<(), String>),
}
struct Job {
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Event>,
    started: Instant,
}
#[derive(Default)]
pub struct MediaPlayback {
    job: Option<Job>,
    status: String,
}
impl Drop for MediaPlayback {
    fn drop(&mut self) {
        self.stop();
        if let Some(job) = self.job.take() {
            let deadline = Instant::now() + Duration::from_secs(2);
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                match job.receiver.recv_timeout(remaining) {
                    Ok(Event::Finished(_)) | Err(_) => break,
                    Ok(Event::Playing(_)) => {}
                }
            }
        }
    }
}
impl MediaPlayback {
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    pub fn stop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
            self.status = "Stopping preview…".into();
        }
    }
    pub fn tick(&mut self) {
        let Some(job) = &self.job else {
            return;
        };
        if job.started.elapsed() > Duration::from_secs(80) {
            job.cancel.store(true, Ordering::Relaxed);
            self.status = "Preview timed out; stopping…".into();
        }
        let mut done = false;
        loop {
            match job.receiver.try_recv() {
                Ok(Event::Playing(shortened)) => {
                    self.status = if shortened {
                        "Playing first 30 seconds of selection"
                    } else {
                        "Playing selection"
                    }
                    .into()
                }
                Ok(Event::Finished(result)) => {
                    self.status = match result {
                        Ok(()) => "Preview finished".into(),
                        Err(error) => error,
                    };
                    done = true;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    done = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        if done {
            self.job = None;
        }
    }
    pub fn start(&mut self, mut request: core::Request) -> Result<(), String> {
        self.start_render(move |output, cancel| {
            let source = request
                .sources
                .first()
                .ok_or("Choose a media file to preview.")?;
            let info = core::probe(source, cancel)?;
            let selected_stream = match request.operation {
                core::Operation::ExtractAudio { stream_index, .. }
                | core::Operation::AudioTrim { stream_index, .. }
                | core::Operation::AudioVolume { stream_index, .. }
                | core::Operation::AudioProcess { stream_index, .. } => stream_index,
                _ => None,
            };
            let duration = info
                .streams
                .iter()
                .find(|stream| {
                    stream.kind == "audio"
                        && selected_stream.is_none_or(|index| stream.index == index)
                })
                .and_then(|stream| stream.duration)
                .unwrap_or(info.duration);
            let shortened = selection_window(&mut request, duration)?;
            request.output = output;
            core::execute_preview(&request, cancel)?;
            Ok(shortened)
        })
    }
    pub fn start_generator(&mut self, mut request: core::GenerateRequest) -> Result<(), String> {
        core::generator_summary(request.kind, &request.options)?;
        self.start_render(move |output, cancel| {
            let full = core::generator_summary(request.kind, &request.options)?;
            request.output = output;
            request.preview_seconds = Some(PREVIEW_SECONDS);
            core::generate(&request, cancel)?;
            Ok(full.duration_seconds > PREVIEW_SECONDS)
        })
    }
    pub fn start_normalize(&mut self, mut request: core::NormalizeRequest) -> Result<(), String> {
        self.start_render(move |output, cancel| {
            request.output = output;
            let info = core::probe(&request.source, cancel)?;
            let duration = info
                .streams
                .iter()
                .find(|stream| {
                    stream.kind == "audio"
                        && request
                            .stream_index
                            .is_none_or(|index| index == stream.index)
                })
                .and_then(|stream| stream.duration)
                .unwrap_or(info.duration);
            core::normalize_preview(&request, cancel)?;
            Ok(duration > PREVIEW_SECONDS)
        })
    }
    pub fn start_finish(&mut self, mut request: core::FinishRequest) -> Result<(), String> {
        self.start_render(move |output, cancel| {
            request.output = output;
            let report = core::finish_preview(&request, cancel)?;
            // The core preview is already bounded after reversing or removing gaps.
            Ok(report.info.duration >= PREVIEW_SECONDS)
        })
    }
    fn start_render(
        &mut self,
        render: impl FnOnce(PathBuf, &AtomicBool) -> Result<bool, String> + Send + 'static,
    ) -> Result<(), String> {
        if self.is_busy() {
            return Err("Stop the current preview before starting another.".into());
        }
        if !cfg!(target_os = "macos") {
            return Err("Inline playback is currently available on Mac. Open an exported copy in Reader to listen.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("media-selection-playback".into())
            .spawn(move || {
                let result = (|| {
                    let directory = TemporaryPreview::create()?;
                    let output = directory.0.join("selection.wav");
                    let shortened = render(output.clone(), &worker_cancel)?;
                    if worker_cancel.load(Ordering::Relaxed) {
                        return Err("Preview stopped.".into());
                    }
                    let mut player = crate::external_tools::command("/usr/bin/afplay")
                        .arg(&output)
                        .stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .spawn()
                        .map_err(|e| format!("Cannot play audio selection: {e}"))?;
                    let _ = sender.send(Event::Playing(shortened));
                    let started = Instant::now();
                    loop {
                        if worker_cancel.load(Ordering::Relaxed)
                            || started.elapsed() > Duration::from_secs(35)
                        {
                            let _ = player.kill();
                            let _ = player.wait();
                            return Err("Preview stopped.".into());
                        }
                        match player.try_wait() {
                            Ok(Some(status)) if status.success() => return Ok(()),
                            Ok(Some(_)) => {
                                return Err(
                                    "Audio playback failed. Check the Mac output device.".into()
                                );
                            }
                            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
                            Err(error) => {
                                let _ = player.kill();
                                let _ = player.wait();
                                return Err(format!("Cannot monitor audio playback: {error}"));
                            }
                        }
                    }
                })();
                let _ = sender.send(Event::Finished(result));
            })
            .map_err(|e| format!("Cannot start selection preview: {e}"))?;
        self.job = Some(Job {
            cancel,
            receiver,
            started: Instant::now(),
        });
        self.status = "Preparing audio preview…".into();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(start: f64, end: f64) -> core::Request {
        core::Request::new(
            core::Operation::AudioTrim {
                start,
                end,
                stream_index: None,
                format: core::AudioFormat::M4a,
            },
            vec!["/tmp/source.wav".into()],
            "/tmp/unused.wav".into(),
        )
    }
    #[test]
    fn preview_is_bounded_without_premature_end_fade() {
        let mut r = request(60.0, 120.0);
        r.fade_in = 2.0;
        r.fade_out = 5.0;
        assert!(selection_window(&mut r, 120.0).unwrap());
        assert!(matches!(
            r.operation,
            core::Operation::AudioTrim {
                start: 60.0,
                end: 120.0,
                format: core::AudioFormat::Wav,
                ..
            }
        ));
        assert_eq!(r.fade_in, 2.0);
        assert_eq!(r.fade_out, 5.0);
    }
    #[test]
    fn short_preview_preserves_range_and_fades_and_rejects_invalid_selection() {
        let mut r = request(0.5, 2.5);
        r.fade_in = 0.25;
        r.fade_out = 0.5;
        assert!(!selection_window(&mut r, 3.0).unwrap());
        assert_eq!(r.fade_out, 0.5);
        for (start, end) in [(0.0, 0.1), (-1.0, 2.0), (0.0, 4.0), (f64::NAN, 2.0)] {
            assert!(selection_window(&mut request(start, end), 3.0).is_err());
        }
    }

    #[test]
    fn transformed_preview_uses_output_duration_for_fades_and_limit() {
        let mut r = core::Request::new(
            core::Operation::AudioProcess {
                stream_index: Some(2),
                format: core::AudioFormat::Wav,
            },
            vec!["/tmp/source.wav".into()],
            "/tmp/unused.wav".into(),
        );
        r.audio_start = Some(5.0);
        r.audio_end = Some(25.0);
        r.transform = core::AudioTransform::Tempo { factor: 0.5 };
        r.fade_in = 15.0;
        r.fade_out = 20.0;
        assert!(selection_window(&mut r, 30.0).unwrap());
        assert_eq!(r.audio_end, Some(25.0));
        assert_eq!(r.fade_out, 20.0);

        r.transform = core::AudioTransform::Speed { factor: 2.0 };
        assert!(selection_window(&mut r, 30.0).is_err());
        r.fade_in = 2.0;
        r.fade_out = 5.0;
        assert!(!selection_window(&mut r, 30.0).unwrap());
        r.transform = core::AudioTransform::Pitch { semitones: 12.0 };
        assert!(!selection_window(&mut r, 30.0).unwrap());
    }

    #[test]
    fn dropping_preview_waits_for_cancelled_worker_cleanup() {
        let cancel = Arc::new(AtomicBool::new(false));
        let cleaned = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let worker_cancel = cancel.clone();
        let worker_cleaned = cleaned.clone();
        let worker = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(1);
            while !worker_cancel.load(Ordering::Relaxed) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(1));
            }
            let directory = TemporaryPreview::create().unwrap();
            let path = directory.0.clone();
            drop(directory);
            worker_cleaned.store(!path.exists(), Ordering::Relaxed);
            let _ = sender.send(Event::Finished(Err("Preview stopped.".into())));
        });
        drop(MediaPlayback {
            job: Some(Job {
                cancel: cancel.clone(),
                receiver,
                started: Instant::now(),
            }),
            status: String::new(),
        });
        assert!(cancel.load(Ordering::Relaxed));
        assert!(cleaned.load(Ordering::Relaxed));
        worker.join().unwrap();
    }
}
