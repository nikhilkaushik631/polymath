//! Bounded, cancellable subprocess capture. Never invokes a shell.
use super::{MAX_OUTPUT_BYTES, cancelled};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const STDOUT_LIMIT: usize = 2 * 1024 * 1024;
const STDERR_LIMIT: usize = 64 * 1024;

fn capture(mut pipe: impl Read, limit: usize, exceeded: &AtomicBool) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let count = pipe
            .read(&mut buffer)
            .map_err(|e| format!("Cannot read media worker: {e}"))?;
        if count == 0 {
            return Ok(bytes);
        }
        if bytes.len().saturating_add(count) > limit {
            exceeded.store(true, Ordering::Relaxed);
            return Err("Media worker exceeded its diagnostic output limit.".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
}

pub(super) fn run(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
    output: Option<&Path>,
) -> Result<Vec<u8>, String> {
    Ok(run_capture(command, cancel, timeout, output)?.stdout)
}

pub(super) struct Captured {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub(super) fn run_capture(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
    output: Option<&Path>,
) -> Result<Captured, String> {
    cancelled(cancel)?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Cannot start local media worker: {e}"))?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Media worker stdout is unavailable.".into());
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Media worker stderr is unavailable.".into());
    };
    let exceeded = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::channel();
    let limit = Arc::clone(&exceeded);
    let out_sender = sender.clone();
    let out_reader = thread::Builder::new()
        .name("media-stdout".into())
        .spawn(move || {
            let result = capture(stdout, STDOUT_LIMIT, &limit);
            let _ = out_sender.send((true, result));
        });
    let out_reader = match out_reader {
        Ok(reader) => reader,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("Cannot start media capture: {e}"));
        }
    };
    let limit = Arc::clone(&exceeded);
    let err_reader = thread::Builder::new()
        .name("media-stderr".into())
        .spawn(move || {
            let result = capture(stderr, STDERR_LIMIT, &limit);
            let _ = sender.send((false, result));
        });
    let err_reader = match err_reader {
        Ok(reader) => reader,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = out_reader.join();
            return Err(format!("Cannot start media capture: {e}"));
        }
    };
    let started = Instant::now();
    let status = loop {
        let failure = if cancel.load(Ordering::Relaxed) {
            Some("Media operation cancelled.")
        } else if started.elapsed() >= timeout {
            Some("Media operation exceeded its time limit.")
        } else if exceeded.load(Ordering::Relaxed) {
            Some("Media worker exceeded its diagnostic output limit.")
        } else if output
            .and_then(|path| std::fs::metadata(path).ok())
            .is_some_and(|m| m.len() >= MAX_OUTPUT_BYTES)
        {
            Some("Media output exceeds the 2 GiB limit.")
        } else {
            None
        };
        if let Some(message) = failure {
            let _ = child.kill();
            let _ = child.wait();
            break Err(message.to_owned());
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => thread::sleep(Duration::from_millis(25)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(format!("Cannot monitor media worker: {e}"));
            }
        }
    };
    let _ = out_reader.join();
    let _ = err_reader.join();
    let mut stdout = None;
    let mut stderr = None;
    for (is_stdout, result) in receiver.try_iter() {
        if is_stdout {
            stdout = Some(result);
        } else {
            stderr = Some(result);
        }
    }
    let status = status?;
    let stdout = stdout.ok_or("Media stdout capture did not finish.")??;
    let stderr = stderr.ok_or("Media stderr capture did not finish.")??;
    cancelled(cancel)?;
    if !status.success() {
        let detail: String = String::from_utf8_lossy(&stderr).chars().take(600).collect();
        return Err(format!("Local media worker failed: {}", detail.trim()));
    }
    Ok(Captured { stdout, stderr })
}

pub(super) fn write_json(path: &Path, bytes: &[u8], cancel: &AtomicBool) -> Result<(), String> {
    cancelled(cancel)?;
    if bytes.len() > STDOUT_LIMIT {
        return Err("Media metadata exceeds the 2 MiB limit.".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Cannot create metadata output: {e}"))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| format!("Cannot save metadata output: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_capture_stops_at_its_byte_limit() {
        let exceeded = AtomicBool::new(false);
        assert_eq!(
            capture(std::io::Cursor::new(b"abc"), 3, &exceeded).expect("bytes"),
            b"abc"
        );
        assert!(!exceeded.load(Ordering::Relaxed));
        assert!(capture(std::io::Cursor::new(b"abcd"), 3, &exceeded).is_err());
        assert!(exceeded.load(Ordering::Relaxed));
    }
}
