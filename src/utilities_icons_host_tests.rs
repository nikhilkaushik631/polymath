//! Combined Utilities ownership checks. Synthetic held-thread probes test only
//! terminal ownership; real child/API output is checked separately below.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

fn install_native_font_fallback(ctx: &egui::Context) {
    // Match eframe's native system-font fallback for popup glyphs. Keep the
    // missing-glyph assertion enabled; no replacement/tofu policy is installed.
    static SYSTEM_FONTS: std::sync::OnceLock<
        std::sync::Arc<egui_system_font_provider::SystemFontProvider>,
    > = std::sync::OnceLock::new();
    ctx.add_font_provider(
        SYSTEM_FONTS
            .get_or_init(|| {
                std::sync::Arc::new(egui_system_font_provider::SystemFontProvider::new())
            })
            .clone(),
    );
}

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
    u.icon_api_job = Some(IconApiJob {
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
    while u.icon_api_job.is_some() {
        u.tick_icon_api();
        assert!(
            Instant::now() < deadline,
            "owned icon API thread did not drain"
        );
        std::thread::yield_now();
    }
}
#[test]
fn icon_api_terminal_is_not_published_until_its_owned_thread_finishes() {
    let mut u = Utilities::default();
    u.select("favicon-generator").unwrap();
    let release = pending_api(&mut u, "favicon-generator");
    u.tick_icon_api();
    assert!(u.is_busy());
    assert!(u.sessions["favicon-generator"].output.is_none());
    release.send(()).unwrap();
    settle(&mut u);
    assert_eq!(
        u.sessions["favicon-generator"]
            .output
            .as_ref()
            .unwrap()
            .text,
        "synthetic ownership result"
    );
    assert!(!u.is_busy());
    assert!(
        !u.icon_service.has_any_work(),
        "data-only output must not manufacture native artwork"
    );
}
#[test]
fn icon_api_edit_cancels_and_discards_old_revision_without_losing_new_input() {
    let mut u = Utilities::default();
    u.select("image-to-ico").unwrap();
    let release = pending_api(&mut u, "image-to-ico");
    let newer = r#"{"source":{"kind":"text","text":"A"}}"#;
    u.set_input(newer.into(), Parameters::new()).unwrap();
    assert!(
        u.icon_api_job
            .as_ref()
            .unwrap()
            .cancel
            .load(Ordering::Acquire)
    );
    assert!(
        u.reset("image-to-ico").is_err(),
        "reset cannot detach running icon work"
    );
    release.send(()).unwrap();
    settle(&mut u);
    assert_eq!(u.sessions["image-to-ico"].input, newer);
    assert!(u.sessions["image-to-ico"].output.is_none());
    assert!(!u.icon_service.has_any_work());
}
#[test]
fn icon_shutdown_cancels_and_holds_close_until_api_thread_is_joined() {
    let mut u = Utilities::default();
    u.select("app-icon-generator").unwrap();
    let release = pending_api(&mut u, "app-icon-generator");
    u.shutdown_background_workers();
    assert!(u.background_workers_busy());
    assert!(
        u.icon_api_job
            .as_ref()
            .unwrap()
            .cancel
            .load(Ordering::Acquire)
    );
    release.send(()).unwrap();
    settle(&mut u);
    assert!(!u.background_workers_busy());
    assert!(u.sessions["app-icon-generator"].output.is_none());
    assert!(
        u.sessions["app-icon-generator"]
            .error
            .as_deref()
            .unwrap()
            .contains("cancelled")
    );
    u.start(&egui::Context::default());
    assert!(
        u.icon_api_job.is_none(),
        "shutdown must reject new child work"
    );
}
fn executables() -> polymath_icon_host::Executables {
    let icon = std::env::var_os("POLYMATH_TEST_ICON_WORKER")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../reader/target/debug/icon-host")
        });
    let text = std::env::var_os("POLYMATH_TEST_ICON_TEXT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| icon.with_file_name("PolymathIconText"));
    assert!(
        icon.is_file(),
        "Build icon-host or provide POLYMATH_TEST_ICON_WORKER before this actual-process test"
    );
    assert!(
        text.is_file(),
        "Build PolymathIconText or provide POLYMATH_TEST_ICON_TEXT before this actual-process test"
    );
    polymath_icon_host::Executables { icon, text }
}
fn finish_actual_api(h: &mut Harness<'_, Fixture>) {
    // Actual normalization/CoreText, preview and optional package export are
    // multiple serial children; the generic tiny-utility 3s limit is unsuitable.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        h.run_steps(1);
        if !h.state().utilities.is_busy() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "bounded real icon API did not finish"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    h.run_steps(3);
    assert!(
        h.state().utilities.icon_api_job.is_none(),
        "API thread must be joined before accepting its result"
    );
}
#[test]
fn actual_icon_api_preserves_edited_native_letter_and_navigation_draft() {
    let mut h = fixture(1100.0, 820.0, false, false);
    install_native_font_fallback(&h.ctx);
    h.state_mut().utilities.set_time_host_state(true, true);
    h.state_mut().utilities.select("text-favicon").unwrap();
    h.run_steps(3);
    visible_control(&mut h, Role::TextInput, "Letter or emoji");
    h.get_by_role_and_label(Role::TextInput, "Letter or emoji")
        .focus();
    h.run_steps(1);
    h.get_by_role_and_label(Role::TextInput, "Letter or emoji")
        .type_text("K");
    h.run_steps(3);
    let native = h.state().utilities.icon_service.test_state().unwrap();
    let text = native.text.text.clone();
    assert_ne!(
        text, "E",
        "actual native edit must precede API verification"
    );
    assert!(native.has_work());
    assert!(native.results.is_empty());
    let native_before = h.state().utilities.icon_service.inspect("text-favicon");
    h.state_mut().utilities.icon_test_executables = Some(executables());
    // A literal opaque red source exercises actual child rendering independently
    // of the retained native letter. No native source/IO authority is supplied.
    let input = r#"{"source":{"kind":"rgba","width":1,"height":1,"rgbaBase64":"/wAA/w=="},"previewEdge":16,"export":false}"#;
    h.state_mut()
        .utilities
        .set_input(input.into(), Parameters::new())
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_actual_api(&mut h);
    let session = &h.state().utilities.sessions["text-favicon"];
    assert!(
        session.error.is_none(),
        "actual icon API: {:?}",
        session.error
    );
    let result: serde_json::Value =
        serde_json::from_str(&session.output.as_ref().expect("actual child result").text).unwrap();
    assert_eq!(result["route"], "text-favicon");
    assert_eq!(result["entries"].as_array().unwrap().len(), 10);
    assert_eq!(result["preview"]["width"], 16);
    assert_eq!(result["preview"]["height"], 16);
    assert!(result["artifact"].is_null());
    assert_eq!(
        h.state().utilities.icon_service.inspect("text-favicon"),
        native_before
    );
    for id in [
        "favicon-generator",
        "app-icon-generator",
        "image-to-ico",
        "text-favicon",
    ] {
        h.state_mut().utilities.select(id).unwrap();
        h.run_steps(2);
        let native = h.state().utilities.icon_service.test_state().unwrap();
        assert_eq!(native.text.text, text);
        assert!(
            native.results.is_empty(),
            "API must not populate native accepted snapshots"
        );
        assert!(
            !h.state().utilities.is_busy(),
            "navigation must not regenerate artwork"
        );
    }
}

/// Called after all_forms selected the route and supplied its frozen input.
/// Uses the real data-only API; this is not a native Update/Save action claim.
pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    h.state_mut().utilities.icon_test_executables = Some(executables());
    let before = h.state().utilities.icon_service.inspect(id);
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_actual_api(h);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session
        .output
        .as_ref()
        .expect("actual isolated icon API result");
    super::all_forms::check_fixture_result(id, case, &h.state().utilities.inspect(), &output.text);
    assert_eq!(
        h.state().utilities.icon_service.inspect(id),
        before,
        "API computation must leave the complete native draft metadata unchanged"
    );
    assert!(
        !h.state().utilities.icon_service.has_any_work(),
        "clean all-form API fixture must leave native artwork untouched"
    );
}

#[test]
fn icon_local_popup_survives_timer_shortcut_suppression_but_not_a_foreign_overlay() {
    let mut h = fixture(1100.0, 850.0, false, false);
    install_native_font_fallback(&h.ctx);
    h.state_mut().utilities.set_time_host_state(true, true);
    h.state_mut().utilities.select("text-favicon").unwrap();
    h.run_steps(4);
    visible_control(&mut h, Role::ColorWell, "Text color");
    h.get_by_role_and_label(Role::ColorWell, "Text color")
        .click();
    h.run_steps(6);
    assert!(egui::Popup::is_any_open(&h.ctx));
    // Native main applies both values each logic/UI frame: timer shortcuts are
    // suppressed by popups, while ordinary own-popup controls remain eligible.
    h.state_mut().utilities.set_time_host_state(true, false);
    h.state_mut().utilities.set_icon_host_state(true, true);
    h.run_steps(6);
    assert!(
        !h.get_by_role_and_label(Role::Button, "Done")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_role_and_label(Role::Button, "Done").click();
    h.run_steps(4);
    assert!(!egui::Popup::is_any_open(&h.ctx));
    h.state_mut().utilities.set_icon_host_state(true, false);
    h.run_steps(3);
    assert!(
        h.get_by_role_and_label(Role::TextInput, "Letter or emoji")
            .accesskit_node()
            .is_disabled()
    );
    assert!(!h.state().utilities.icon_service.busy());
}
