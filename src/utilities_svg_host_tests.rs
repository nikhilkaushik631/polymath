//! Combined host ownership checks. Worker rendering has separate process tests.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

fn pending_api(u: &mut Utilities, id: &'static str) -> mpsc::Sender<()> {
    let revision = u.sessions[id].revision;
    let (sender, receiver) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let (ready, started) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        let _ = sender.send(Ok(Output::text("synthetic ownership result")));
        let _ = ready.send(());
        let _ = wait.recv_timeout(Duration::from_secs(3));
    });
    started.recv_timeout(Duration::from_secs(1)).unwrap();
    u.svg_api_job = Some(SvgApiJob {
        tool: id,
        revision,
        cancel: Arc::new(AtomicBool::new(false)),
        receiver,
        thread,
    });
    release
}

fn settle(u: &mut Utilities) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while u.svg_api_job.is_some() {
        u.tick_svg_api();
        assert!(Instant::now() < deadline, "owned API thread did not drain");
        std::thread::yield_now();
    }
}

#[test]
fn svg_api_terminal_is_not_published_until_its_owned_thread_finishes() {
    let mut u = Utilities::default();
    u.select("svg-tools").unwrap();
    let release = pending_api(&mut u, "svg-tools");
    u.tick_svg_api();
    assert!(u.is_busy());
    assert!(u.sessions["svg-tools"].output.is_none());
    release.send(()).unwrap();
    settle(&mut u);
    assert_eq!(
        u.sessions["svg-tools"].output.as_ref().unwrap().text,
        "synthetic ownership result"
    );
    assert!(!u.is_busy());
    assert!(
        !u.svg_service.has_any_work(),
        "data-only output must not manufacture a native SVG draft"
    );
}

#[test]
fn svg_api_edit_cancels_and_discards_old_revision_without_losing_new_input() {
    let mut u = Utilities::default();
    u.select("svg-tools").unwrap();
    let release = pending_api(&mut u, "svg-tools");
    u.set_input("<svg/>".into(), Parameters::new()).unwrap();
    assert!(
        u.svg_api_job
            .as_ref()
            .unwrap()
            .cancel
            .load(Ordering::Acquire)
    );
    assert!(
        u.reset("svg-tools").is_err(),
        "reset cannot detach running work"
    );
    release.send(()).unwrap();
    settle(&mut u);
    assert_eq!(u.sessions["svg-tools"].input, "<svg/>");
    assert!(u.sessions["svg-tools"].output.is_none());
}

#[test]
fn svg_shutdown_cancels_and_holds_close_until_api_thread_is_joined() {
    let mut u = Utilities::default();
    u.select("svg-to-png").unwrap();
    let release = pending_api(&mut u, "svg-to-png");
    u.shutdown_background_workers();
    assert!(u.background_workers_busy());
    assert!(
        u.svg_api_job
            .as_ref()
            .unwrap()
            .cancel
            .load(Ordering::Acquire)
    );
    release.send(()).unwrap();
    settle(&mut u);
    assert!(!u.background_workers_busy());
    assert!(u.sessions["svg-to-png"].output.is_none());
    assert!(
        u.sessions["svg-to-png"]
            .error
            .as_deref()
            .unwrap()
            .contains("cancelled")
    );
    u.start(&egui::Context::default());
    assert!(
        u.svg_api_job.is_none(),
        "shutdown must reject new child work"
    );
}

pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    let worker = std::env::var_os("POLYMATH_TEST_SVG_WORKER")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../reader/target/debug/polymath-svg-host")
        });
    assert!(
        worker.is_file(),
        "Build polymath-svg-host or provide POLYMATH_TEST_SVG_WORKER before this process integration test"
    );
    h.state_mut().utilities.svg_test_executable = Some(worker);
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_job(h);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session
        .output
        .as_ref()
        .expect("actual isolated SVG API result");
    super::all_forms::check_fixture_result(id, case, &h.state().utilities.inspect(), &output.text);
    assert!(
        !h.state().utilities.svg_service.has_any_work(),
        "API run must leave native draft untouched"
    );
}
