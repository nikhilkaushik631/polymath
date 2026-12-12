//! Process-wide child ownership, shared by native Update/Save and data-only API.
use crate::protocol::{Result, error};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
static CHILD_IN_USE: AtomicBool = AtomicBool::new(false);
pub const MAX_QUEUE_WAIT: Duration = Duration::from_secs(65);
const POLL_INTERVAL: Duration = Duration::from_millis(5);
pub struct ChildPermit<'a>(&'a AtomicBool);
impl Drop for ChildPermit<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
fn acquire<'a>(
    occupied: &'a AtomicBool,
    cancel: &dyn Fn() -> bool,
    budget: Duration,
) -> Result<ChildPermit<'a>> {
    let until = Instant::now()
        .checked_add(budget)
        .ok_or_else(|| error("busy", "SVG worker queue deadline is unavailable."))?;
    loop {
        if cancel() {
            return Err(error("cancelled", "SVG operation cancelled."));
        }
        if occupied
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
        {
            let permit = ChildPermit(occupied);
            if cancel() {
                return Err(error("cancelled", "SVG operation cancelled."));
            }
            return Ok(permit);
        }
        let remaining = until.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(error(
                "busy",
                "Another SVG operation is still finishing. Retry after it completes.",
            ));
        }
        thread::sleep(POLL_INTERVAL.min(remaining));
    }
}
pub(crate) fn acquire_process(cancel: &dyn Fn() -> bool) -> Result<ChildPermit<'static>> {
    acquire(&CHILD_IN_USE, cancel, MAX_QUEUE_WAIT)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, mpsc};
    #[test]
    fn permit_keeps_waiter_queued_until_previous_owner_releases() {
        let occupied = Arc::new(AtomicBool::new(false));
        let first = acquire(&occupied, &|| false, Duration::from_secs(1)).unwrap();
        let other = Arc::clone(&occupied);
        let (send, receive) = mpsc::channel();
        let waiter = thread::spawn(move || {
            let _second = acquire(&other, &|| false, Duration::from_secs(1)).unwrap();
            send.send(()).unwrap();
        });
        assert!(receive.recv_timeout(Duration::from_millis(25)).is_err());
        drop(first);
        receive.recv_timeout(Duration::from_secs(1)).unwrap();
        waiter.join().unwrap();
        assert!(!occupied.load(Ordering::Acquire));
    }
    #[test]
    fn queued_cancel_and_deadline_do_not_release_someone_elses_permit() {
        let occupied = AtomicBool::new(false);
        let first = acquire(&occupied, &|| false, Duration::from_secs(1)).unwrap();
        let start = Instant::now();
        assert_eq!(
            acquire(
                &occupied,
                &|| start.elapsed() >= Duration::from_millis(15),
                Duration::from_secs(1)
            )
            .err()
            .unwrap()
            .class,
            "cancelled"
        );
        assert!(occupied.load(Ordering::Acquire));
        assert_eq!(
            acquire(&occupied, &|| false, Duration::from_millis(15))
                .err()
                .unwrap()
                .class,
            "busy"
        );
        assert!(occupied.load(Ordering::Acquire));
        drop(first);
        assert!(acquire(&occupied, &|| false, Duration::ZERO).is_ok());
    }
}

/// Shared SVG/icon/native-text child slot. Do not hold while calling a supervisor that acquires it.
pub fn acquire_render_slot(cancel: &dyn Fn() -> bool) -> Result<ChildPermit<'static>> {
    acquire_process(cancel)
}
