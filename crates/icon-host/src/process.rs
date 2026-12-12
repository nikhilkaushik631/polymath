//! Owned local child lifecycle, adapted from the verified SVG supervisor.
use crate::types::*;
use std::{
    io::{Read, Write},
    process::{Child, ChildStdout, Command, Stdio},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
const MEMORY_LIMIT: u64 = 768 * 1024 * 1024;
struct OwnedChild(Child);
impl OwnedChild {
    fn terminate(&mut self) -> bool {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        self.0.wait().is_ok()
    }
}
impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.terminate();
    }
}
fn io_error() -> icon_core::Error {
    error(
        "protocol",
        "The owned icon worker pipe stopped unexpectedly.",
    )
}
fn timeout() -> icon_core::Error {
    error(
        "timeout",
        "Icon processing exceeded its execution deadline.",
    )
}
fn map_svg(e: svg_core::Error) -> icon_core::Error {
    error(&e.class, &e.message)
}
pub(crate) fn run<T: Send + 'static>(
    command: &mut Command,
    prefix: Vec<u8>,
    body: Arc<[u8]>,
    receive: impl FnOnce(ChildStdout) -> Result<T> + Send + 'static,
    cancel: Cancellation,
    budget: Duration,
    observe: &mut dyn FnMut(&Metrics, Option<&str>),
) -> Result<(T, Metrics)> {
    let _permit = svg_host::acquire_render_slot(cancel.as_ref()).map_err(map_svg)?;
    run_inner(
        command,
        prefix,
        body,
        receive,
        cancel,
        budget,
        &mut MacRss,
        observe,
    )
}
trait MemoryProbe {
    fn sample(
        &mut self,
        pid: u32,
        cancel: &dyn Fn() -> bool,
        until: Instant,
    ) -> Result<Option<u64>>;
}
struct MacRss;
impl MemoryProbe for MacRss {
    fn sample(
        &mut self,
        pid: u32,
        cancel: &dyn Fn() -> bool,
        until: Instant,
    ) -> Result<Option<u64>> {
        sample_rss(pid, cancel, until)
    }
}
#[cfg(target_os = "macos")]
fn sample_rss(pid: u32, cancel: &dyn Fn() -> bool, until: Instant) -> Result<Option<u64>> {
    let mut child = OwnedChild(
        Command::new("/bin/ps")
            .args(["-o", "rss=", "-p", &pid.to_string()])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| {
                error(
                    "memory-monitor",
                    "Could not start the owned-child memory sample.",
                )
            })?,
    );
    let deadline = (Instant::now() + Duration::from_millis(200)).min(until);
    let status = loop {
        check(cancel)?;
        if Instant::now() >= deadline {
            return Err(error(
                "memory-monitor",
                "Owned-child memory sampling timed out.",
            ));
        }
        match child.0.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(_) => {
                return Err(error(
                    "memory-monitor",
                    "Could not observe the memory sampler.",
                ));
            }
        }
    };
    let mut bytes = Vec::new();
    child
        .0
        .stdout
        .take()
        .ok_or_else(io_error)?
        .take(129)
        .read_to_end(&mut bytes)
        .map_err(|_| io_error())?;
    if bytes.len() > 128 {
        return Err(io_error());
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| io_error())?.trim();
    if !status.success() && text.is_empty() {
        return Ok(None);
    }
    if !status.success() {
        return Err(error(
            "memory-monitor",
            "Owned-child memory sampling failed.",
        ));
    }
    let kib = text.parse::<u64>().map_err(|_| io_error())?;
    Ok(Some(kib.checked_mul(1024).ok_or_else(io_error)?))
}
#[cfg(not(target_os = "macos"))]
fn sample_rss(_: u32, _: &dyn Fn() -> bool, _: Instant) -> Result<Option<u64>> {
    Err(error(
        "unsupported-platform",
        "Native icon process monitoring is currently implemented for macOS.",
    ))
}
fn run_inner<T: Send + 'static>(
    command: &mut Command,
    prefix: Vec<u8>,
    body: Arc<[u8]>,
    receive: impl FnOnce(ChildStdout) -> Result<T> + Send + 'static,
    cancel: Cancellation,
    budget: Duration,
    memory: &mut dyn MemoryProbe,
    observe: &mut dyn FnMut(&Metrics, Option<&str>),
) -> Result<(T, Metrics)> {
    check(cancel.as_ref())?;
    let start = Instant::now();
    let until = start.checked_add(budget).ok_or_else(timeout)?;
    let mut child = OwnedChild(
        command
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| error("worker", "Could not start the owned icon renderer."))?,
    );
    let pid = child.0.id();
    let mut stdin = child.0.stdin.take().ok_or_else(io_error)?;
    let stdout = child.0.stdout.take().ok_or_else(io_error)?;
    let (ws, wr) = mpsc::sync_channel(1);
    let wc = Arc::clone(&cancel);
    let writer = thread::Builder::new()
        .name("Icon request pipe".into())
        .spawn(move || {
            let result = (|| {
                check(wc.as_ref())?;
                stdin.write_all(&prefix).map_err(|_| io_error())?;
                for c in body.chunks(64 * 1024) {
                    check(wc.as_ref())?;
                    stdin.write_all(c).map_err(|_| io_error())?;
                }
                Ok(())
            })();
            drop(stdin);
            let _ = ws.send(result);
        })
        .map_err(|_| error("worker", "Could not start the icon request pipe."))?;
    let (rs, rr) = mpsc::sync_channel(1);
    let reader = match thread::Builder::new()
        .name("Icon result pipe".into())
        .spawn(move || {
            let _ = rs.send(receive(stdout));
        }) {
        Ok(t) => t,
        Err(_) => {
            drop(child);
            let _ = writer.join();
            return Err(error("worker", "Could not start the icon result pipe."));
        }
    };
    let mut metrics = Metrics {
        child_pid: pid,
        peak_sampled_rss: 0,
        memory_samples: 0,
        elapsed: Duration::ZERO,
        child_reaped: false,
    };
    let result = (|| {
        let mut wrote = false;
        let mut response = None;
        let mut status = None;
        let mut last_sample = start
            .checked_sub(Duration::from_millis(250))
            .unwrap_or(start);
        loop {
            check(cancel.as_ref())?;
            if Instant::now() >= until {
                return Err(timeout());
            }
            if !wrote {
                match wr.try_recv() {
                    Ok(r) => {
                        r?;
                        wrote = true;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => return Err(io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            if response.is_none() {
                match rr.try_recv() {
                    Ok(r) => response = Some(r),
                    Err(mpsc::TryRecvError::Disconnected) => return Err(io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            if status.is_none() {
                status = child
                    .0
                    .try_wait()
                    .map_err(|_| error("worker", "Could not observe the icon child."))?;
            }
            if let Some(s) = status {
                if wrote {
                    if let Some(r) = response.take() {
                        return match r {
                            Err(e) => Err(e),
                            Ok(v) if s.success() => Ok(v),
                            Ok(_) => {
                                Err(error("worker", "The icon renderer exited unsuccessfully."))
                            }
                        };
                    }
                }
            } else if last_sample.elapsed() >= Duration::from_millis(250) {
                match memory.sample(pid, cancel.as_ref(), until)? {
                    Some(rss) => {
                        metrics.memory_samples += 1;
                        metrics.peak_sampled_rss = metrics.peak_sampled_rss.max(rss);
                        if rss > MEMORY_LIMIT {
                            return Err(error(
                                "memory-limit",
                                "Icon renderer exceeded the sampled 768 MiB memory budget.",
                            ));
                        }
                    }
                    None => {
                        if !matches!(child.0.try_wait(), Ok(Some(_))) {
                            return Err(error(
                                "memory-monitor",
                                "Could not measure the owned icon renderer.",
                            ));
                        }
                    }
                }
                last_sample = Instant::now();
            }
            thread::sleep(
                Duration::from_millis(5).min(until.saturating_duration_since(Instant::now())),
            );
        }
    })();
    let reaped = child.terminate();
    drop(child);
    let w = writer.join().is_ok();
    let r = reader.join().is_ok();
    metrics.child_reaped = reaped;
    metrics.elapsed = start.elapsed();
    let result = if !reaped {
        Err(error("worker", "Could not confirm icon child termination."))
    } else if cancel() {
        Err(error("cancelled", "Icon operation cancelled."))
    } else if Instant::now() >= until {
        Err(timeout())
    } else if !w || !r {
        Err(error("worker", "An icon pipe thread stopped unexpectedly."))
    } else {
        result
    };
    observe(&metrics, result.as_ref().err().map(|e| e.class.as_str()));
    Ok((result?, metrics))
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Fixed(u64);
    impl MemoryProbe for Fixed {
        fn sample(&mut self, _: u32, _: &dyn Fn() -> bool, _: Instant) -> Result<Option<u64>> {
            Ok(Some(self.0))
        }
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn owned_deadline_cancel_and_memory_failures_reap_exact_child() {
        for expected in ["timeout", "cancelled", "memory-limit"] {
            let start = Instant::now();
            let c: Cancellation = Arc::new(move || {
                expected == "cancelled" && start.elapsed() > Duration::from_millis(50)
            });
            let mut command = Command::new("/bin/sh");
            command.args(["-c", "while :; do :; done"]);
            let mut observed = None;
            let result = run_inner(
                &mut command,
                Vec::new(),
                Arc::from([]),
                |stdout| {
                    let mut b = Vec::new();
                    stdout
                        .take(16)
                        .read_to_end(&mut b)
                        .map_err(|_| io_error())?;
                    Ok(b)
                },
                c,
                if expected == "timeout" {
                    Duration::from_millis(80)
                } else {
                    Duration::from_secs(2)
                },
                &mut Fixed(if expected == "memory-limit" {
                    MEMORY_LIMIT + 1
                } else {
                    1
                }),
                &mut |m, e| observed = Some((m.clone(), e.map(str::to_owned))),
            );
            assert_eq!(result.err().unwrap().class, expected);
            let (m, e) = observed.unwrap();
            assert_eq!(e.as_deref(), Some(expected));
            assert!(m.child_reaped);
            assert_eq!(
                sample_rss(
                    m.child_pid,
                    &|| false,
                    Instant::now() + Duration::from_secs(1)
                )
                .unwrap(),
                None
            );
        }
    }
}
