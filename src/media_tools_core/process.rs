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

/// Decode bounded float PCM incrementally. The callback cannot accumulate
/// unbounded pipe data; cancellation and deadlines remain monitored while a
/// decoder or its stdout reader is blocked.
pub(super) fn stream_pcm(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
    max_samples: u64,
    mut consume: impl FnMut(&[f32]) -> Result<(), String> + Send,
) -> Result<(), String> {
    cancelled(cancel)?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Cannot start PCM decoder: {e}"))?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("PCM decoder stdout unavailable.".into());
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("PCM decoder diagnostics unavailable.".into());
    };
    let failed = AtomicBool::new(false);
    thread::scope(|scope| {
        let flag = &failed;
        let reader = thread::Builder::new()
            .name("media-pcm".into())
            .spawn_scoped(scope, move || {
                let result: Result<(), String> = (|| {
                    let mut bytes = [0u8; 16384];
                    let mut pending = 0;
                    let mut count = 0u64;
                    let mut samples = Vec::with_capacity(4096);
                    loop {
                        cancelled(cancel)?;
                        let read = stdout
                            .read(&mut bytes[pending..])
                            .map_err(|e| format!("Cannot read PCM: {e}"))?;
                        if read == 0 {
                            return if pending == 0 {
                                Ok(())
                            } else {
                                Err("Truncated float PCM sample.".into())
                            };
                        }
                        let length = pending + read;
                        let complete = length / 4 * 4;
                        count = count
                            .checked_add((complete / 4) as u64)
                            .ok_or("PCM sample count overflow.")?;
                        if count > max_samples {
                            return Err("Decoded audio exceeds its sample budget.".into());
                        }
                        samples.clear();
                        for chunk in bytes[..complete].chunks_exact(4) {
                            let sample =
                                f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                            if !sample.is_finite() {
                                return Err("Audio contains nonfinite samples.".into());
                            }
                            samples.push(sample);
                        }
                        consume(&samples)?;
                        bytes.copy_within(complete..length, 0);
                        pending = length - complete;
                    }
                })();
                if result.is_err() {
                    flag.store(true, Ordering::Relaxed);
                }
                result
            });
        let reader = match reader {
            Ok(r) => r,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Cannot start PCM reader: {e}"));
            }
        };
        let flag = &failed;
        let diagnostics = thread::Builder::new()
            .name("media-pcm-errors".into())
            .spawn_scoped(scope, move || capture(stderr, STDERR_LIMIT, flag));
        let diagnostics = match diagnostics {
            Ok(r) => r,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(format!("Cannot read PCM diagnostics: {e}"));
            }
        };
        let start = Instant::now();
        let status = loop {
            let error = if cancel.load(Ordering::Relaxed) {
                Some("Media operation cancelled.")
            } else if start.elapsed() >= timeout {
                Some("Audio analysis exceeded its time limit.")
            } else if failed.load(Ordering::Relaxed) {
                Some("PCM reader rejected the decoded data.")
            } else {
                None
            };
            if let Some(error) = error {
                let _ = child.kill();
                let _ = child.wait();
                break Err(error.to_owned());
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => thread::sleep(Duration::from_millis(25)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(format!("Cannot monitor PCM decoder: {e}"));
                }
            }
        };
        reader
            .join()
            .map_err(|_| "PCM reader failed.".to_owned())??;
        let diagnostic = diagnostics
            .join()
            .map_err(|_| "PCM diagnostics reader failed.".to_owned())??;
        let status = status?;
        cancelled(cancel)?;
        if !status.success() {
            return Err(format!(
                "Cannot decode audio: {}",
                String::from_utf8_lossy(&diagnostic)
                    .chars()
                    .take(600)
                    .collect::<String>()
            ));
        }
        Ok(())
    })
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
