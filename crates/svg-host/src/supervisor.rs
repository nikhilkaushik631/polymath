use crate::{
    WORKER_FLAG,
    protocol::{self, Input, Operation, Received, Result, Ticket, error},
};
use std::{
    io::{Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
pub type Cancellation = Arc<dyn Fn() -> bool + Send + Sync>;
const MEMORY_LIMIT: u64 = 768 * 1024 * 1024;
const SAMPLE_INTERVAL: Duration = Duration::from_millis(250);
/// Validated job with distinct explicit-native and data-only constructors.
/// Source/options are retained snapshots; this job token has no Deserialize.
pub struct PreparedJob {
    input: Input,
}
impl PreparedJob {
    pub fn from_data_only_compute(ticket: Ticket, request: crate::ComputeRequest) -> Result<Self> {
        request.validate()?;
        Self::new(Input {
            ticket,
            route: request.route,
            source: request.source,
            options: request.options,
            operation: Operation::Prepare {
                preview_edge: request.preview_edge,
            },
        })
    }
    /// Data-only PNG computation. The caller supplies an owned bounded memory
    /// sink to run_owned and the digest from the same immutable prepare request.
    /// This does not authorize a native picker, destination or file publication.
    pub fn from_data_only_png(
        ticket: Ticket,
        request: crate::ComputeRequest,
        expected_svg_sha256: String,
    ) -> Result<Self> {
        request.validate()?;
        Self::new(Input {
            ticket,
            route: request.route,
            source: request.source,
            options: request.options,
            operation: Operation::Png {
                expected_svg_sha256,
            },
        })
    }
    pub fn from_explicit_update(
        ticket: Ticket,
        route: &str,
        source: String,
        options: svg_core::Options,
        preview_edge: u32,
    ) -> Result<Self> {
        Self::new(Input {
            ticket,
            route: route.into(),
            source,
            options,
            operation: Operation::Prepare { preview_edge },
        })
    }
    pub fn from_explicit_png_save(
        ticket: Ticket,
        route: &str,
        source: String,
        options: svg_core::Options,
        expected_svg_sha256: String,
    ) -> Result<Self> {
        Self::new(Input {
            ticket,
            route: route.into(),
            source,
            options,
            operation: Operation::Png {
                expected_svg_sha256,
            },
        })
    }
    fn new(input: Input) -> Result<Self> {
        input.validate()?;
        Ok(Self { input })
    }
}
#[derive(Debug, Clone)]
pub struct Metrics {
    pub child_pid: u32,
    pub peak_sampled_rss: u64,
    pub memory_samples: u64,
    pub elapsed: Duration,
    pub child_reaped: bool,
}
pub struct Completion<W> {
    pub response: Received<W>,
    pub metrics: Metrics,
}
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
fn cancelled() -> svg_core::Error {
    error("cancelled", "SVG operation cancelled.")
}
fn timeout() -> svg_core::Error {
    error(
        "timeout",
        "SVG processing exceeded its bounded execution deadline. Simplify the SVG or reduce output size.",
    )
}
/// Blocking supervisor entry: invoke only on a retained host worker. The output
/// is an owned staging capability, not a path; failure drops it without publishing.
pub fn run_owned<W: Write + Send + 'static>(
    job: PreparedJob,
    owned_executable: &Path,
    output: W,
    cancel: Cancellation,
) -> Result<Completion<W>> {
    run_owned_observed(job, owned_executable, output, cancel, &mut |_, _| {})
}
/// Observer receives only process/resource metrics and the terminal error class,
/// after child and pipe cleanup. It never receives SVG text, paths or tokens.
pub fn run_owned_observed<W: Write + Send + 'static>(
    job: PreparedJob,
    owned_executable: &Path,
    output: W,
    cancel: Cancellation,
    observe: &mut dyn FnMut(&Metrics, Option<&str>),
) -> Result<Completion<W>> {
    // The permit stays alive through child wait and both pipe joins. Queued
    // requests are cancellable and cannot bypass the one-child process budget.
    let _permit = crate::permit::acquire_process(cancel.as_ref())?;
    let deadline = match job.input.operation {
        Operation::Prepare { .. } => Duration::from_secs(20),
        Operation::Png { .. } => Duration::from_secs(60),
    };
    let mut command = Command::new(owned_executable);
    command.arg(WORKER_FLAG);
    run_command(
        &mut command,
        job.input,
        output,
        cancel,
        deadline,
        &mut MacRss,
        observe,
    )
}
trait MemoryProbe {
    fn sample(
        &mut self,
        pid: u32,
        cancel: &dyn Fn() -> bool,
        deadline: Instant,
    ) -> Result<Option<u64>>;
}
struct MacRss;
impl MemoryProbe for MacRss {
    fn sample(
        &mut self,
        pid: u32,
        cancel: &dyn Fn() -> bool,
        deadline: Instant,
    ) -> Result<Option<u64>> {
        #[cfg(target_os = "macos")]
        {
            sample_mac_rss(pid, cancel, deadline)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (pid, cancel, deadline);
            Err(error(
                "unsupported-platform",
                "SVG child memory monitoring is currently implemented for macOS only.",
            ))
        }
    }
}
#[cfg(target_os = "macos")]
fn sample_mac_rss(pid: u32, cancel: &dyn Fn() -> bool, overall: Instant) -> Result<Option<u64>> {
    // Fixed system binary and a PID from our live Child handle only; no source text,
    // paths, shell, inherited proxy/config variables, or unrelated process listing.
    let mut sample = OwnedChild(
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
                    "Could not start the owned-child memory monitor.",
                )
            })?,
    );
    let deadline = (Instant::now() + Duration::from_millis(200)).min(overall);
    let status = loop {
        if cancel() {
            return Err(cancelled());
        }
        if Instant::now() >= deadline {
            return Err(error(
                "memory-monitor",
                "The owned-child memory sample timed out.",
            ));
        }
        match sample.0.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(_) => {
                return Err(error(
                    "memory-monitor",
                    "Could not observe the memory sample.",
                ));
            }
        }
    };
    let mut data = Vec::new();
    sample
        .0
        .stdout
        .take()
        .ok_or_else(protocol::io_error)?
        .take(129)
        .read_to_end(&mut data)
        .map_err(|_| protocol::io_error())?;
    if data.len() > 128 {
        return Err(error("memory-monitor", "Unexpected memory-sample output."));
    }
    let text = std::str::from_utf8(&data)
        .map_err(|_| protocol::io_error())?
        .trim();
    if !status.success() && text.is_empty() {
        return Ok(None);
    }
    if !status.success() {
        return Err(error(
            "memory-monitor",
            "The owned-child memory sample failed.",
        ));
    }
    let kib = text.parse::<u64>().map_err(|_| {
        error(
            "memory-monitor",
            "Invalid owned-child resident-memory sample.",
        )
    })?;
    Ok(Some(kib.checked_mul(1024).ok_or_else(protocol::io_error)?))
}
fn run_command<W: Write + Send + 'static>(
    command: &mut Command,
    input: Input,
    output: W,
    cancel: Cancellation,
    deadline: Duration,
    memory: &mut dyn MemoryProbe,
    observe: &mut dyn FnMut(&Metrics, Option<&str>),
) -> Result<Completion<W>> {
    let started = Instant::now();
    let until = started.checked_add(deadline).ok_or_else(timeout)?;
    let bytes = protocol::request(&input)?;
    if cancel() {
        return Err(cancelled());
    }
    let mut child = OwnedChild(
        command
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| error("worker", "Could not start the isolated SVG worker."))?,
    );
    let pid = child.0.id();
    let mut stdin = child.0.stdin.take().ok_or_else(protocol::io_error)?;
    let stdout = child.0.stdout.take().ok_or_else(protocol::io_error)?;
    let (write_send, write_receive) = mpsc::sync_channel(1);
    let writer = thread::Builder::new()
        .name("SVG request pipe".into())
        .spawn(move || {
            let result = stdin.write_all(&bytes).map_err(|_| protocol::io_error());
            drop(stdin);
            let _ = write_send.send(result);
        })
        .map_err(|_| error("worker", "Could not start the SVG input pipe."))?;
    let (read_send, read_receive) = mpsc::sync_channel(1);
    let reader_cancel = Arc::clone(&cancel);
    let reader = match thread::Builder::new()
        .name("SVG result pipe".into())
        .spawn(move || {
            let result = protocol::read_response(stdout, output, &input, reader_cancel.as_ref());
            let _ = read_send.send(result);
        }) {
        Ok(t) => t,
        Err(_) => {
            drop(child);
            let _ = writer.join();
            return Err(error("worker", "Could not start the SVG result pipe."));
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
        let mut response = None;
        let mut wrote = false;
        let mut last_sample = started.checked_sub(SAMPLE_INTERVAL).unwrap_or(started);
        loop {
            if cancel() {
                return Err(cancelled());
            }
            if Instant::now() >= until {
                return Err(timeout());
            }
            if !wrote {
                match write_receive.try_recv() {
                    Ok(r) => {
                        r?;
                        wrote = true;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => return Err(protocol::io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            if response.is_none() {
                match read_receive.try_recv() {
                    Ok(r) => response = Some(r?),
                    Err(mpsc::TryRecvError::Disconnected) => return Err(protocol::io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            match child.0.try_wait() {
                Ok(Some(status)) => {
                    metrics.child_reaped = true;
                    if !status.success() {
                        return Err(error(
                            "worker",
                            "The SVG worker stopped before successful completion.",
                        ));
                    }
                    if wrote {
                        if let Some(response) = response.take() {
                            return Ok(response);
                        }
                    }
                }
                Ok(None) => {
                    if last_sample.elapsed() >= SAMPLE_INTERVAL {
                        match memory.sample(pid, cancel.as_ref(), until)? {
                            Some(rss) => {
                                metrics.memory_samples += 1;
                                metrics.peak_sampled_rss = metrics.peak_sampled_rss.max(rss);
                                if rss > MEMORY_LIMIT {
                                    return Err(error(
                                        "memory-limit",
                                        "SVG worker exceeded the sampled 768 MiB resident-memory budget.",
                                    ));
                                }
                            }
                            None => {
                                if !matches!(child.0.try_wait(), Ok(Some(_))) {
                                    return Err(error(
                                        "memory-monitor",
                                        "Could not measure the running SVG worker.",
                                    ));
                                }
                            }
                        }
                        last_sample = Instant::now();
                    }
                }
                Err(_) => {
                    return Err(error(
                        "worker",
                        "Could not observe the isolated SVG worker.",
                    ));
                }
            }
            thread::sleep(
                Duration::from_millis(5).min(until.saturating_duration_since(Instant::now())),
            );
        }
    })();
    // Close owned process first: this wakes pipe readers/writers before joining.
    let reaped = child.terminate();
    drop(child);
    let writer_ok = writer.join().is_ok();
    let reader_ok = reader.join().is_ok();
    metrics.child_reaped = reaped;
    metrics.elapsed = started.elapsed();
    let result = if !reaped {
        Err(error("worker", "Could not confirm SVG child termination."))
    } else if cancel() {
        Err(cancelled())
    } else if Instant::now() >= until {
        Err(timeout())
    } else if !writer_ok || !reader_ok {
        Err(error("worker", "An SVG pipe worker stopped unexpectedly."))
    } else {
        result
    };
    observe(&metrics, result.as_ref().err().map(|e| e.class.as_str()));
    Ok(Completion {
        response: result?,
        metrics,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    struct FixedMemory(u64);
    impl MemoryProbe for FixedMemory {
        fn sample(&mut self, _: u32, _: &dyn Fn() -> bool, _: Instant) -> Result<Option<u64>> {
            Ok(Some(self.0))
        }
    }
    fn input() -> Input {
        Input {
            ticket: Ticket {
                instance: 1,
                revision: 2,
                generation: 3,
            },
            route: "svg-tools".into(),
            source: "<svg/>".into(),
            options: svg_core::Options::default(),
            operation: Operation::Prepare { preview_edge: 8 },
        }
    }
    #[cfg(target_os = "macos")]
    fn assert_gone(metrics: &Metrics) {
        assert!(
            metrics.child_reaped,
            "kernel wait must confirm reaping before completion"
        );
        assert_eq!(
            sample_mac_rss(
                metrics.child_pid,
                &|| false,
                Instant::now() + Duration::from_secs(1)
            )
            .unwrap(),
            None,
            "exact owned PID must no longer exist"
        );
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn owned_child_deadline_and_rss_breach_are_reaped_and_pid_is_gone() {
        for (budget, deadline, expected) in [
            (1, Duration::from_millis(80), "timeout"),
            (MEMORY_LIMIT + 1, Duration::from_secs(2), "memory-limit"),
        ] {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", "while :; do :; done"]);
            let start = Instant::now();
            let mut receipt = None;
            let result = run_command(
                &mut command,
                input(),
                Vec::<u8>::new(),
                Arc::new(|| false),
                deadline,
                &mut FixedMemory(budget),
                &mut |metrics, class| receipt = Some((metrics.clone(), class.map(str::to_owned))),
            );
            assert_eq!(result.err().unwrap().class, expected);
            let (metrics, class) = receipt.expect("failure must have cleanup evidence");
            assert_eq!(class.as_deref(), Some(expected));
            assert_gone(&metrics);
            assert!(start.elapsed() < Duration::from_secs(3));
        }
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn cancellation_during_stuck_child_reaps_before_return() {
        let started = Instant::now();
        let cancel: Cancellation = Arc::new(move || started.elapsed() >= Duration::from_millis(50));
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "while :; do :; done"]);
        let mut receipt = None;
        let result = run_command(
            &mut command,
            input(),
            Vec::<u8>::new(),
            cancel,
            Duration::from_secs(2),
            &mut FixedMemory(1),
            &mut |m, c| receipt = Some((m.clone(), c.map(str::to_owned))),
        );
        assert_eq!(result.err().unwrap().class, "cancelled");
        let (m, c) = receipt.unwrap();
        assert_eq!(c.as_deref(), Some("cancelled"));
        assert_gone(&m);
    }
    #[test]
    fn cancelled_or_invalid_input_never_launches_an_executable() {
        let mut command = Command::new("/synthetic/not-a-program");
        assert_eq!(
            run_command(
                &mut command,
                input(),
                Vec::<u8>::new(),
                Arc::new(|| true),
                Duration::from_secs(1),
                &mut FixedMemory(0),
                &mut |_, _| panic!("must not spawn")
            )
            .err()
            .unwrap()
            .class,
            "cancelled"
        );
        let mut invalid = input();
        invalid.source = "x".repeat(svg_core::MAX_SOURCE_BYTES + 1);
        assert_eq!(
            run_command(
                &mut command,
                invalid,
                Vec::<u8>::new(),
                Arc::new(|| false),
                Duration::from_secs(1),
                &mut FixedMemory(0),
                &mut |_, _| panic!("must not spawn")
            )
            .err()
            .unwrap()
            .class,
            "source-limit"
        );
    }
}
