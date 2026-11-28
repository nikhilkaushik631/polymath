//! Private, bounded requests to the Android Activity. No sockets or JNI pointer access.
#![forbid(unsafe_code)]
pub mod video;
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

static FILES: OnceLock<PathBuf> = OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(1);

pub fn initialize(files: PathBuf) -> Result<(), String> {
    let requests = files.join("platform-requests");
    fs::create_dir_all(&requests).map_err(|e| e.to_string())?;
    if FILES.get().is_none() {
        // These are private transient PCM queues, never user recordings.
        let _ = fs::remove_dir_all(files.join("speech-audio"));
        // Replies from a terminated process must never satisfy a later request after PID reuse.
        for entry in fs::read_dir(&requests)
            .map_err(|e| e.to_string())?
            .flatten()
            .take(2000)
        {
            let path = entry.path();
            if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("request" | "reply" | "tmp")
            ) {
                let _ = fs::remove_file(path);
            }
        }
    }
    match FILES.set(files.clone()) {
        Ok(()) => Ok(()),
        Err(_) if FILES.get() == Some(&files) => Ok(()),
        Err(_) => Err("Android storage changed while the app was running".into()),
    }
}

pub fn files_dir() -> Option<PathBuf> {
    FILES.get().cloned()
}

/// Cheap APK capability check; actual assets are hash-verified by voice.prepare.
pub fn voice_available() -> bool {
    let Some(root) = files_dir() else {
        return false;
    };
    let path = root.join("voice-capabilities.json");
    if !fs::metadata(&path).is_ok_and(|metadata| metadata.len() <= 1024) {
        return false;
    }
    fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
        .is_some_and(|value| value["raphael"].as_bool() == Some(true))
}

pub fn request(operation: &str, arguments: Value) -> Result<Value, String> {
    let root = FILES
        .get()
        .ok_or("Android host is not ready")?
        .join("platform-requests");
    let id = format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let request = root.join(format!("{id}.request"));
    let reply = root.join(format!("{id}.reply"));
    let temporary = root.join(format!("{id}.tmp"));
    let data = serde_json::to_vec(&json!({"operation":operation, "arguments":arguments}))
        .map_err(|e| e.to_string())?;
    if data.len() > 4 * 1024 * 1024 {
        return Err("This Android request is too large".into());
    }
    fs::write(&temporary, data)
        .and_then(|()| fs::rename(&temporary, &request))
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    // Immediate services have no picker: a paused Activity must not stall an editor.
    let timeout = if operation.starts_with("clipboard.") || operation.starts_with("audio.") {
        Duration::from_secs(2)
    } else if matches!(operation, "video.play" | "video.export") {
        Duration::from_secs(10)
    } else if operation.starts_with("video.") {
        Duration::from_secs(30)
    } else {
        Duration::from_secs(300)
    };
    let result = loop {
        match read_reply(&reply) {
            Ok(Some(value)) => break value,
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(Duration::from_millis(40)),
            Ok(None) => {
                break Err(if operation.starts_with("audio.") {
                    "Android audio did not answer. Reopen Polymath and try again.".into()
                } else {
                    "Android did not answer. Reopen the file picker and try again.".into()
                });
            }
            Err(error) => break Err(error.to_string()),
        }
    };
    let _ = fs::remove_file(request);
    let _ = fs::remove_file(reply);
    let _ = fs::remove_file(temporary);
    result
}

/// Bounded mono PCM16/24 kHz playback through Android AudioTrack.
/// Call only from a worker. Android applies speed 0.85 with pitch 1.0.
pub struct PcmPlayback {
    root: PathBuf,
    sequence: u64,
    ended: bool,
}
/// Keeps Stop and Android lifecycle cancellation responsive while inference is busy.
pub struct PcmMonitor {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Drop for PcmMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
impl PcmPlayback {
    pub fn start(cancel: &AtomicBool) -> Result<Self, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("Speech cancelled".into());
        }
        let session = format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let sessions = files_dir()
            .ok_or("Android host is not ready")?
            .join("speech-audio");
        if let Ok(entries) = fs::read_dir(&sessions) {
            for entry in entries.flatten().take(100) {
                let path = entry.path();
                if path.join("cancel").exists() {
                    continue;
                }
                let status = path.join("status.json");
                if fs::metadata(&status).is_ok_and(|metadata| metadata.len() <= 4096)
                    && fs::read(status)
                        .ok()
                        .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
                        .is_some_and(|value| {
                            matches!(value["state"].as_str(), Some("finished" | "error"))
                        })
                {
                    let _ = fs::remove_dir_all(path);
                }
            }
        }
        let root = sessions.join(&session);
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let mut playback = Self {
            root,
            sequence: 0,
            ended: false,
        };
        request("audio.start", json!({"session": session}))?;
        let start = Instant::now();
        loop {
            playback.ensure_running(cancel)?;
            if playback.status()? == "ready" {
                return Ok(playback);
            }
            if start.elapsed() > Duration::from_secs(2) {
                return Err("Android audio could not start".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    pub fn monitor(&self, cancel: Arc<AtomicBool>) -> Result<PcmMonitor, String> {
        let root = self.root.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::Builder::new()
            .name("Android audio cancellation".into())
            .spawn(move || {
                while !stopped.load(Ordering::Acquire) {
                    if cancel.load(Ordering::Acquire) {
                        let _ = fs::write(root.join("cancel"), []);
                        break;
                    }
                    let status = root.join("status.json");
                    let failed = if !root.exists() {
                        false // finish() already observed successful draining and removed the queue.
                    } else if fs::metadata(&status).is_ok_and(|metadata| metadata.len() <= 4096) {
                        fs::read(status)
                            .ok()
                            .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
                            .is_none_or(|value| value["state"] == "error")
                    } else {
                        true
                    };
                    if failed {
                        cancel.store(true, Ordering::Release);
                        let _ = fs::write(root.join("cancel"), []);
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
            })
            .map_err(|error| error.to_string())?;
        Ok(PcmMonitor {
            stop,
            thread: Some(thread),
        })
    }
    pub fn push_i16(&mut self, samples: &[i16], cancel: &AtomicBool) -> Result<(), String> {
        for chunk in samples.chunks(4800) {
            self.ensure_running(cancel)?;
            let path = self.root.join(format!("{}.pcm", self.sequence % 4));
            let wait = Instant::now();
            while path.exists() {
                self.ensure_running(cancel)?;
                if wait.elapsed() > Duration::from_secs(10) {
                    return Err("Android audio stopped consuming speech".into());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let bytes: Vec<u8> = chunk.iter().flat_map(|s| s.to_le_bytes()).collect();
            let temporary = self.root.join("chunk.tmp");
            fs::write(&temporary, bytes)
                .and_then(|()| fs::rename(&temporary, &path))
                .map_err(|e| e.to_string())?;
            self.sequence += 1;
        }
        Ok(())
    }
    pub fn finish(&mut self, cancel: &AtomicBool) -> Result<(), String> {
        self.ensure_running(cancel)?;
        let temporary = self.root.join("finish.tmp");
        fs::write(&temporary, self.sequence.to_string())
            .and_then(|()| fs::rename(&temporary, self.root.join("finish")))
            .map_err(|e| e.to_string())?;
        let wait = Instant::now();
        loop {
            if cancel.load(Ordering::Acquire) {
                self.cancel()?;
                return Err("Speech cancelled".into());
            }
            if self.status()? == "finished" {
                self.ended = true;
                let _ = fs::remove_dir_all(&self.root);
                return Ok(());
            }
            if wait.elapsed() > Duration::from_secs(15) {
                return Err("Android audio did not finish playback".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    pub fn cancel(&mut self) -> Result<(), String> {
        if self.ended {
            return Ok(());
        }
        fs::write(self.root.join("cancel"), []).map_err(|e| e.to_string())?;
        self.ended = true;
        Ok(())
    }
    fn ensure_running(&mut self, cancel: &AtomicBool) -> Result<(), String> {
        if self.ended || cancel.load(Ordering::Acquire) {
            self.cancel()?;
            return Err("Speech cancelled".into());
        }
        self.status().map(|_| ())
    }
    fn status(&self) -> Result<String, String> {
        let path = self.root.join("status.json");
        if !path.exists() {
            return Ok("starting".into());
        }
        let bytes = fs::metadata(&path).map_err(|e| e.to_string())?.len();
        if bytes > 4096 {
            return Err("Android audio status exceeded its limit".into());
        }
        let value: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        match value["state"].as_str() {
            Some("error") => Err(value["reason"]
                .as_str()
                .unwrap_or("Android audio stopped")
                .to_owned()),
            Some(state) => Ok(state.to_owned()),
            None => Err("Invalid Android audio status".into()),
        }
    }
}
impl Drop for PcmPlayback {
    fn drop(&mut self) {
        let _ = self.cancel();
    }
}

fn read_reply(path: &Path) -> io::Result<Option<Result<Value, String>>> {
    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if metadata.len() > 4 * 1024 * 1024 {
        return Err(io::Error::other("Android reply exceeded its limit"));
    }
    let value: Value = serde_json::from_slice(&fs::read(path)?).map_err(io::Error::other)?;
    Ok(Some(
        if let Some(error) = value.get("error").and_then(Value::as_str) {
            Err(error.to_owned())
        } else {
            Ok(value.get("result").cloned().unwrap_or(Value::Null))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_reply_reports_cancellation_errors_and_oversize_without_panicking() {
        let root = std::env::temp_dir().join(format!(
            "polymath-android-reply-test-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("reply.json");
        assert!(read_reply(&path).unwrap().is_none());
        fs::write(&path, br#"{"result":null}"#).unwrap();
        assert_eq!(read_reply(&path).unwrap(), Some(Ok(Value::Null)));
        fs::write(&path, br#"{"error":"Destination is full"}"#).unwrap();
        assert_eq!(
            read_reply(&path).unwrap(),
            Some(Err("Destination is full".into()))
        );
        fs::write(&path, b"not JSON").unwrap();
        assert!(read_reply(&path).is_err());
        fs::File::create(&path)
            .unwrap()
            .set_len(4 * 1024 * 1024 + 1)
            .unwrap();
        assert!(read_reply(&path).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn speech_queue_backpressure_cancels_without_overwriting_pending_audio() {
        let root =
            std::env::temp_dir().join(format!("polymath-pcm-queue-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("status.json"), br#"{"state":"ready"}"#).unwrap();
        let mut playback = PcmPlayback {
            root: root.clone(),
            sequence: 0,
            ended: false,
        };
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        playback.push_i16(&vec![123; 4800 * 4], &cancel).unwrap();
        let bytes = fs::read(root.join("0.pcm")).unwrap();
        assert_eq!(bytes.len(), 9600);
        assert_eq!(
            fs::read_dir(&root)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "pcm"))
                .count(),
            4
        );
        let signal = cancel.clone();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            signal.store(true, Ordering::Release);
        });
        let started = Instant::now();
        assert!(playback.push_i16(&[456; 4800], &cancel).is_err());
        thread.join().unwrap();
        assert!(started.elapsed() < Duration::from_secs(1));
        assert_eq!(fs::read(root.join("0.pcm")).unwrap(), bytes);
        assert!(root.join("cancel").is_file());
        drop(playback);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn speech_terminal_error_propagates_and_cancel_stays_in_its_session() {
        let root =
            std::env::temp_dir().join(format!("polymath-pcm-error-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("old")).unwrap();
        fs::create_dir_all(root.join("new")).unwrap();
        fs::write(
            root.join("old/status.json"),
            br#"{"state":"error","reason":"Audio output disconnected"}"#,
        )
        .unwrap();
        let mut playback = PcmPlayback {
            root: root.join("old"),
            sequence: 0,
            ended: false,
        };
        assert_eq!(
            playback.push_i16(&[1], &AtomicBool::new(false)),
            Err("Audio output disconnected".into())
        );
        playback.cancel().unwrap();
        assert!(root.join("old/cancel").exists());
        assert!(!root.join("new/cancel").exists());
        drop(playback);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn speech_monitor_cancels_without_waiting_for_another_generated_chunk() {
        let root =
            std::env::temp_dir().join(format!("polymath-pcm-monitor-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("status.json"), br#"{"state":"ready"}"#).unwrap();
        let playback = PcmPlayback {
            root: root.clone(),
            sequence: 0,
            ended: false,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let monitor = playback.monitor(cancel.clone()).unwrap();
        cancel.store(true, Ordering::Release);
        let start = Instant::now();
        while !root.join("cancel").exists() && start.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(root.join("cancel").exists());
        drop(monitor);
        fs::remove_file(root.join("cancel")).unwrap();
        cancel.store(false, Ordering::Release);
        let monitor = playback.monitor(cancel.clone()).unwrap();
        fs::write(
            root.join("status.json"),
            br#"{"state":"error","reason":"App paused"}"#,
        )
        .unwrap();
        let start = Instant::now();
        while !cancel.load(Ordering::Acquire) && start.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(cancel.load(Ordering::Acquire));
        drop(monitor);
        drop(playback);
        fs::remove_dir_all(root).unwrap();
    }
}
