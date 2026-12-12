use super::*;
use std::time::{Duration, Instant};

fn ticket(generation: u64) -> Ticket {
    Ticket {
        instance: 10,
        revision: 2,
        generation,
    }
}
fn event<B: Send + 'static, T: Send + 'static>(worker: &mut Worker<B, T>) -> Event<T> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(value) = worker.poll() {
            return value;
        }
        assert!(Instant::now() < deadline, "bounded worker completion");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn one_operation_owns_backend_and_new_generation_survives_stale_cancel() {
    let mut worker = Worker::<usize, usize>::new(0).unwrap();
    let (started, ready) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    worker
        .submit(ticket(1), move |backend, context| {
            context.check().map_err(|e| e.to_string())?;
            *backend += 1;
            started.send(()).unwrap();
            wait.recv().unwrap();
            Ok(*backend)
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(worker.submit(ticket(2), |_, _| Ok(999)).is_err());
    release.send(()).unwrap();
    assert!(matches!(event(&mut worker).outcome, Outcome::Complete(1)));
    worker
        .submit(ticket(2), |backend, context| {
            context.check().map_err(|e| e.to_string())?;
            *backend += 1;
            Ok(*backend)
        })
        .unwrap();
    assert!(!worker.cancel(ticket(1)).unwrap());
    assert!(matches!(event(&mut worker).outcome, Outcome::Complete(2)));
    assert!(!worker.busy());
}

#[test]
fn cancellation_suppresses_computed_read_result() {
    let mut worker = Worker::<(), String>::new(()).unwrap();
    let (computed, ready) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    worker
        .submit(ticket(1), move |_, _| {
            let result = String::from("completed sensitive preview");
            computed.send(()).unwrap();
            wait.recv().unwrap();
            Ok(result)
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(worker.cancel(ticket(1)).unwrap());
    release.send(()).unwrap();
    assert!(matches!(event(&mut worker).outcome, Outcome::Cancelled));
}

#[test]
fn commit_gate_prevents_cancellation_from_hiding_published_output() {
    let mut worker = Worker::<(), &'static str>::new(()).unwrap();
    let (committing, ready) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    worker
        .submit(ticket(1), move |_, context| {
            context.gate().begin_commit().map_err(|e| e.to_string())?;
            committing.send(()).unwrap();
            wait.recv().unwrap();
            context.gate().mark_published().map_err(|e| e.to_string())?;
            Ok("published result")
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(worker.phase().unwrap(), Some(Phase::Committing));
    assert!(!worker.cancel(ticket(1)).unwrap());
    release.send(()).unwrap();
    assert!(matches!(
        event(&mut worker).outcome,
        Outcome::Complete("published result")
    ));
}

#[test]
fn progress_is_one_latest_snapshot_and_rejects_invalid_totals() {
    let mut worker = Worker::<(), ()>::new(()).unwrap();
    let (updated, ready) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    worker
        .submit(ticket(1), move |_, context| {
            for n in 0..100_000 {
                context
                    .progress(Progress {
                        phase: "Reading".into(),
                        file: None,
                        processed: n,
                        total: Some(100_000),
                        completed_files: 0,
                        discovered: 1,
                        cancelling: false,
                    })
                    .map_err(|e| e.to_string())?;
            }
            assert!(
                context
                    .progress(Progress {
                        phase: "Invalid".into(),
                        file: None,
                        processed: 2,
                        total: Some(1),
                        completed_files: 0,
                        discovered: 1,
                        cancelling: false
                    })
                    .is_err()
            );
            updated.send(()).unwrap();
            wait.recv().unwrap();
            Ok(())
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    let (key, progress) = worker.take_progress().unwrap().unwrap();
    assert_eq!(key, ticket(1));
    assert_eq!(progress.processed, 99_999);
    assert!(worker.take_progress().unwrap().is_none());
    release.send(()).unwrap();
    assert!(matches!(event(&mut worker).outcome, Outcome::Complete(())));
}

#[test]
fn dropping_controller_does_not_wait_for_blocked_io_and_releases_backend() {
    struct Backend(mpsc::SyncSender<()>);
    impl Drop for Backend {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    let (dropped, observed) = mpsc::sync_channel(1);
    let (started, ready) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut worker = Worker::<Backend, ()>::new(Backend(dropped)).unwrap();
    worker
        .submit(ticket(1), move |_, context| {
            started.send(()).unwrap();
            wait.recv().unwrap();
            context.check().map_err(|e| e.to_string())
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(5)).unwrap();
    drop(worker);
    release.send(()).unwrap();
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
}

#[test]
fn failure_diagnostics_are_bounded_utf8_and_do_not_poison_later_work() {
    let mut worker = Worker::<(), ()>::new(()).unwrap();
    worker
        .submit(ticket(1), |_, _| Err("界".repeat(10_000)))
        .unwrap();
    match event(&mut worker).outcome {
        Outcome::Failed(message) => {
            assert!(message.len() <= 4096);
            assert!(message.ends_with('…'));
        }
        _ => panic!("expected bounded backend error"),
    }
    worker.submit(ticket(2), |_, _| Ok(())).unwrap();
    assert!(matches!(event(&mut worker).outcome, Outcome::Complete(())));
}

#[test]
fn backend_panic_is_terminal_and_requires_explicit_recreation() {
    let mut worker = Worker::<(), ()>::new(()).unwrap();
    worker
        .submit(ticket(1), |_, _| panic!("synthetic backend failure"))
        .unwrap();
    assert!(matches!(event(&mut worker).outcome, Outcome::Failed(_)));
    assert!(!worker.busy());
    assert!(!worker.available());
    assert!(worker.submit(ticket(2), |_, _| Ok(())).is_err());
}
