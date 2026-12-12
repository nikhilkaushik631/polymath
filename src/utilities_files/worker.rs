//! Bounded file worker. Backend authority is owned by one worker thread.
use std::io;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use super::file_io::{Phase, PublicationGate};
use super::model::{Progress, Ticket};

type LatestProgress = Arc<Mutex<Option<(Ticket, Progress)>>>;
type Task<B, T> = Box<dyn FnOnce(&mut B, &mut Context) -> Result<T, String> + Send>;

fn bounded_error(mut message: String) -> String {
    if message.len() > 4096 {
        let mut end = 4093;
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        message.truncate(end);
        message.push('…');
    }
    message
}

pub enum Outcome<T> {
    Complete(T),
    Cancelled,
    Failed(String),
}
pub struct Event<T> {
    pub ticket: Ticket,
    pub outcome: Outcome<T>,
}
struct Command<B, T> {
    ticket: Ticket,
    gate: PublicationGate,
    task: Task<B, T>,
}
struct Active {
    ticket: Ticket,
    gate: PublicationGate,
}
pub struct Context {
    ticket: Ticket,
    gate: PublicationGate,
    latest: LatestProgress,
}
impl Context {
    pub fn ticket(&self) -> Ticket {
        self.ticket
    }
    pub fn gate(&self) -> &PublicationGate {
        &self.gate
    }
    pub fn check(&self) -> io::Result<()> {
        self.gate.check()
    }
    pub fn progress(&mut self, value: Progress) -> io::Result<()> {
        self.check()?;
        if value.phase.len() > 256
            || value.total.is_some_and(|total| value.processed > total)
            || value.completed_files > 100_000
            || value.discovered > 100_000
        {
            return Err(io::Error::other("Invalid bounded progress snapshot."));
        }
        let mut latest = self
            .latest
            .lock()
            .map_err(|_| io::Error::other("Progress state unavailable."))?;
        *latest = Some((self.ticket, value));
        Ok(())
    }
}

/// One active operation, one terminal event and one latest progress snapshot.
/// The caller supplies only trusted host closures; user text never becomes code.
pub struct Worker<B, T> {
    commands: Option<mpsc::SyncSender<Command<B, T>>>,
    events: mpsc::Receiver<Event<T>>,
    latest: LatestProgress,
    active: Option<Active>,
}
impl<B: Send + 'static, T: Send + 'static> Worker<B, T> {
    pub fn new(mut backend: B) -> io::Result<Self> {
        let (commands, receive) = mpsc::sync_channel::<Command<B, T>>(1);
        let (send, events) = mpsc::sync_channel(1);
        let latest: LatestProgress = Arc::new(Mutex::new(None));
        let progress = Arc::clone(&latest);
        thread::Builder::new()
            .name("polymath-file-work".into())
            .spawn(move || {
                while let Ok(command) = receive.recv() {
                    let mut context = Context {
                        ticket: command.ticket,
                        gate: command.gate,
                        latest: Arc::clone(&progress),
                    };
                    let outcome = if context.gate.is_cancelled() {
                        Outcome::Cancelled
                    } else {
                        match (command.task)(&mut backend, &mut context) {
                            Ok(value) if context.gate.is_cancelled() => {
                                drop(value);
                                Outcome::Cancelled
                            }
                            Ok(value) => Outcome::Complete(value),
                            Err(_) if context.gate.is_cancelled() => Outcome::Cancelled,
                            Err(message) => Outcome::Failed(bounded_error(message)),
                        }
                    };
                    if send
                        .send(Event {
                            ticket: command.ticket,
                            outcome,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            commands: Some(commands),
            events,
            latest,
            active: None,
        })
    }
    pub fn busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn available(&self) -> bool {
        self.commands.is_some()
    }
    pub fn submit<F>(&mut self, ticket: Ticket, task: F) -> Result<(), String>
    where
        F: FnOnce(&mut B, &mut Context) -> Result<T, String> + Send + 'static,
    {
        if self.active.is_some() {
            return Err("Finish or cancel the current file operation first.".into());
        }
        let gate = PublicationGate::new(ticket.generation);
        self.latest
            .lock()
            .map_err(|_| "Progress state unavailable.")?
            .take();
        self.commands
            .as_ref()
            .ok_or("File worker is unavailable.")?
            .try_send(Command {
                ticket,
                gate: gate.clone(),
                task: Box::new(task),
            })
            .map_err(|_| "File worker is busy or unavailable. Retry the operation.".to_string())?;
        self.active = Some(Active { ticket, gate });
        Ok(())
    }
    /// False includes stale requests and work already committing/published.
    pub fn cancel(&self, ticket: Ticket) -> io::Result<bool> {
        match &self.active {
            Some(active) if active.ticket == ticket => active.gate.request_cancel(),
            _ => Ok(false),
        }
    }
    pub fn phase(&self) -> io::Result<Option<Phase>> {
        self.active.as_ref().map(|a| a.gate.phase()).transpose()
    }
    pub fn take_progress(&self) -> io::Result<Option<(Ticket, Progress)>> {
        let mut latest = self
            .latest
            .lock()
            .map_err(|_| io::Error::other("Progress state unavailable."))?;
        Ok(latest
            .take()
            .filter(|(ticket, _)| self.active.as_ref().is_some_and(|a| a.ticket == *ticket)))
    }
    pub fn poll(&mut self) -> Option<Event<T>> {
        let mut event = match self.events.try_recv() {
            Ok(event) => event,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.commands.take();
                let active = self.active.take()?;
                return Some(Event {
                    ticket: active.ticket,
                    outcome: Outcome::Failed(
                        "File worker stopped. Reopen this workspace and select files again.".into(),
                    ),
                });
            }
        };
        // A cancellation arriving after a read result was queued still suppresses
        // it. Actual publication uses the shared irreversible gate and survives.
        if let Some(active) = self.active.take() {
            if active.ticket != event.ticket {
                self.active = Some(active);
                return None;
            }
            if active.gate.is_cancelled() {
                event.outcome = Outcome::Cancelled;
            }
        }
        if let Ok(mut latest) = self.latest.lock() {
            latest.take();
        }
        Some(event)
    }
}
impl<B, T> Drop for Worker<B, T> {
    fn drop(&mut self) {
        if let Some(active) = &self.active {
            let _ = active.gate.request_cancel();
        }
        self.commands.take();
        // No GUI-thread join: a mounted filesystem may be unresponsive. Dropping
        // the event receiver unblocks terminal sends and releases backend state.
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
