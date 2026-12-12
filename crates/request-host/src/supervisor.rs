use crate::protocol::{self, Failure, Input, Response, Ticket};
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// Trusted host creates this only from the visible Send action or its focused
/// shortcut. It has no Deserialize implementation and is not an inline API.
pub struct PreparedSend {
    input: Input,
}
impl PreparedSend {
    pub fn from_explicit_send(
        request: request_core::Request,
        receive_budget: usize,
        ticket: Ticket,
    ) -> Result<Self, Failure> {
        let input = Input {
            request,
            receive_budget,
            ticket,
        };
        let _ = protocol::encode_request(&input)?;
        Ok(Self { input })
    }
}
pub enum Event {
    Complete {
        ticket: Ticket,
        result: Result<Response, Failure>,
    },
    Stale {
        ticket: Ticket,
    },
}
struct Job {
    ticket: Ticket,
    cancel: Arc<AtomicBool>,
    receive: mpsc::Receiver<Result<Response, Failure>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
/// One request across both routes. Keep this service outside per-page session
/// eviction. poll() requires the current revision, so stale results never publish.
#[derive(Default)]
pub struct Service {
    job: Option<Job>,
}
impl Service {
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
    }
    pub fn start(&mut self, send: PreparedSend, owned_executable: &Path) -> Result<(), Failure> {
        if self.busy() {
            return Err(Failure::new(
                "busy",
                "Cancel or finish the active request first.",
            ));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let ticket = send.input.ticket;
        let executable = owned_executable.to_path_buf();
        let started = Instant::now();
        let (sender, receive) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("Polymath request supervisor".into())
            .spawn(move || {
                let result = run_owned(executable, send.input, worker_cancel, started);
                let _ = sender.send(result);
            })
            .map_err(|_| Failure::new("worker", "Could not start the request supervisor."))?;
        self.job = Some(Job {
            ticket,
            cancel,
            receive,
        });
        Ok(())
    }
    pub fn poll(&mut self, current: Ticket) -> Option<Event> {
        let job = self.job.as_ref()?;
        let result = match job.receive.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(Failure::new("worker", "The request supervisor stopped."))
            }
        };
        let job = self.job.take()?;
        let ticket = job.ticket;
        if current != ticket {
            return Some(Event::Stale { ticket });
        }
        let result = if job.cancel.load(Ordering::Acquire) {
            Err(cancelled())
        } else {
            result
        };
        Some(Event::Complete { ticket, result })
    }
}
fn cancelled() -> Failure {
    Failure::new("cancelled", "Request cancelled.")
}
fn timed_out() -> Failure {
    Failure::new("timeout", "Request exceeded its overall deadline.")
}
struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
fn run_owned(
    executable: PathBuf,
    input: Input,
    cancel: Arc<AtomicBool>,
    started: Instant,
) -> Result<Response, Failure> {
    let deadline = Duration::from_millis(input.request.timeout_ms as u64);
    let bytes = protocol::encode_request(&input)?;
    if cancel.load(Ordering::Acquire) {
        return Err(cancelled());
    }
    // No inherited proxy, credentials, user HOME/config, logger or TLS-keylog
    // variables. Platform trust is accessed through its system API by Rustls.
    let mut child = OwnedChild(
        Command::new(executable)
            .arg(crate::WORKER_FLAG)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Failure::new("worker", "Could not launch the request worker."))?,
    );
    let mut stdin = child.0.stdin.take().ok_or_else(protocol::io_error)?;
    let stdout = child.0.stdout.take().ok_or_else(protocol::io_error)?;
    let (write_send, write_receive) = mpsc::sync_channel(1);
    let writer = std::thread::Builder::new()
        .name("Request input pipe".into())
        .spawn(move || {
            let result = stdin.write_all(&bytes).map_err(|_| protocol::io_error());
            drop(stdin);
            let _ = write_send.send(result);
        })
        .map_err(|_| Failure::new("worker", "Could not open the request input worker."))?;
    let (read_send, read_receive) = mpsc::sync_channel(1);
    let budget = input.receive_budget;
    let ticket = input.ticket;
    let reader = match std::thread::Builder::new()
        .name("Request result pipe".into())
        .spawn(move || {
            let _ = read_send.send(protocol::read_response(stdout, budget, ticket));
        }) {
        Ok(thread) => thread,
        Err(_) => {
            drop(child);
            let _ = writer.join();
            return Err(Failure::new(
                "worker",
                "Could not open the request result worker.",
            ));
        }
    };
    let result = (|| {
        let mut response = None;
        let mut write_finished = false;
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err(cancelled());
            }
            if started.elapsed() >= deadline {
                return Err(timed_out());
            }
            if !write_finished {
                match write_receive.try_recv() {
                    Ok(result) => {
                        result?;
                        write_finished = true;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => return Err(protocol::io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            if response.is_none() {
                match read_receive.try_recv() {
                    Ok(result) => response = Some(result?),
                    Err(mpsc::TryRecvError::Disconnected) => return Err(protocol::io_error()),
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            match child.0.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() {
                        return Err(Failure::new(
                            "worker",
                            "The request worker stopped without completing.",
                        ));
                    }
                    if write_finished {
                        if let Some(response) = response.take() {
                            return Ok(response);
                        }
                    }
                }
                Err(_) => {
                    return Err(Failure::new(
                        "worker",
                        "Could not observe the request worker.",
                    ));
                }
                Ok(None) => {}
            }
            std::thread::sleep(
                Duration::from_millis(5).min(deadline.saturating_sub(started.elapsed())),
            );
        }
    })();
    // Kill and reap before joining pipe threads, including on protocol errors.
    drop(child);
    let _ = writer.join();
    let _ = reader.join();
    if cancel.load(Ordering::Acquire) {
        return Err(cancelled());
    }
    if started.elapsed() >= deadline {
        return Err(timed_out());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ticket() -> Ticket {
        Ticket {
            instance: 5,
            revision: 6,
            generation: 7,
        }
    }
    #[test]
    fn queued_cancel_wins_over_an_already_received_terminal_error() {
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, receive) = mpsc::sync_channel(1);
        sender
            .send(Err(Failure::new("connection", "synthetic")))
            .unwrap();
        let mut service = Service {
            job: Some(Job {
                ticket: ticket(),
                cancel,
                receive,
            }),
        };
        service.cancel();
        let Some(Event::Complete { result, .. }) = service.poll(ticket()) else {
            panic!("missing completion");
        };
        assert_eq!(result.err().unwrap().class, "cancelled");
        assert!(!service.busy());
    }
    #[test]
    fn changed_revision_discards_the_entire_result_event() {
        let (sender, receive) = mpsc::sync_channel(1);
        sender
            .send(Err(Failure::new("connection", "synthetic")))
            .unwrap();
        let mut service = Service {
            job: Some(Job {
                ticket: ticket(),
                cancel: Arc::new(AtomicBool::new(false)),
                receive,
            }),
        };
        let mut current = ticket();
        current.revision += 1;
        assert!(matches!(service.poll(current), Some(Event::Stale { .. })));
        assert!(!service.busy());
    }
    #[test]
    fn dropping_service_requests_cleanup_without_blocking_ui() {
        let cancel = Arc::new(AtomicBool::new(false));
        let (_sender, receive) = mpsc::sync_channel(1);
        drop(Service {
            job: Some(Job {
                ticket: ticket(),
                cancel: Arc::clone(&cancel),
                receive,
            }),
        });
        assert!(cancel.load(Ordering::Acquire));
    }
    #[test]
    fn prepared_send_rejects_invalid_model_and_receive_bounds_before_spawn() {
        let mut request = request_core::Request::default();
        request.url = "https://example.test/".into();
        assert!(PreparedSend::from_explicit_send(request.clone(), 0, ticket()).is_err());
        assert!(
            PreparedSend::from_explicit_send(
                request.clone(),
                protocol::MAX_RECEIVE_BYTES + 1,
                ticket()
            )
            .is_err()
        );
        request.url = "file:///private/example".into();
        assert!(
            PreparedSend::from_explicit_send(request, protocol::MIN_RECEIVE_BYTES, ticket())
                .is_err()
        );
    }
}
