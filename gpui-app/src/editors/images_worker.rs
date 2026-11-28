//! Lightcraft's shader compiler needs more stack than a macOS GCD task provides.
//! Two retained workers bound both stack reservations and concurrent image work.
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex, OnceLock, mpsc},
    task::{Context, Poll, Waker},
};

type Job = Box<dyn FnOnce() + Send + 'static>;
static POOL: OnceLock<Result<mpsc::SyncSender<Job>, String>> = OnceLock::new();

fn pool() -> Result<&'static mpsc::SyncSender<Job>, String> {
    POOL.get_or_init(|| {
        let (sender, receiver) = mpsc::sync_channel::<Job>(8);
        let receiver = Arc::new(Mutex::new(receiver));
        for index in 0..2 {
            let receiver = receiver.clone();
            std::thread::Builder::new()
                .name(format!("Polymath image worker {index}"))
                .stack_size(8 * 1024 * 1024)
                .spawn(move || {
                    loop {
                        let job = match receiver.lock() {
                            Ok(receiver) => receiver.recv(),
                            Err(_) => break,
                        };
                        match job {
                            Ok(job) => job(),
                            Err(_) => break,
                        }
                    }
                })
                .map_err(|error| format!("Could not start the image processor: {error}"))?;
        }
        Ok(sender)
    })
    .as_ref()
    .map_err(Clone::clone)
}

struct State<T> {
    result: Option<Result<T, String>>,
    waker: Option<Waker>,
}

pub(super) struct Work<T>(Arc<Mutex<State<T>>>);
impl<T> Future for Work<T> {
    type Output = Result<T, String>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.0.lock() {
            Ok(mut state) => match state.result.take() {
                Some(result) => Poll::Ready(result),
                None => {
                    state.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            },
            Err(_) => Poll::Ready(Err("The image processor result is unavailable.".into())),
        }
    }
}

fn complete<T>(state: &Arc<Mutex<State<T>>>, result: Result<T, String>) {
    let waker = if let Ok(mut state) = state.lock() {
        state.result = Some(result);
        state.waker.take()
    } else {
        None
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

pub(super) fn spawn<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Work<T> {
    let state = Arc::new(Mutex::new(State {
        result: None,
        waker: None,
    }));
    let result = state.clone();
    let job = Box::new(move || {
        let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation))
            .unwrap_or_else(|_| Err("The image operation failed unexpectedly. Try again.".into()));
        complete(&result, output);
    });
    match pool() {
        Ok(pool) => {
            if let Err(error) = pool.try_send(job) {
                complete(
                    &state,
                    Err(match error {
                        mpsc::TrySendError::Full(_) => {
                            "The image processor is busy. Try again when current work finishes."
                                .into()
                        }
                        mpsc::TrySendError::Disconnected(_) => {
                            "The image processor stopped. Restart Polymath to retry.".into()
                        }
                    }),
                );
            }
        }
        Err(error) => complete(&state, Err(error)),
    }
    Work(state)
}
