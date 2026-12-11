//! Real host state and inline actions. Does not drive a native file picker.
use super::*;

#[test]
fn reference_first_result_and_copy_are_visible_at_desktop_scale_without_scrolling() {
    for (id, query, copy_label) in [
        ("ascii-table", "A", "Copy character 65"),
        ("http-status", "404", "Copy code 404"),
        (
            "http-headers-reference",
            "Content-Type",
            "Copy header Content-Type",
        ),
        ("mime-lookup", "image/png", "Copy type image/png"),
    ] {
        let mut harness = fixture(1280.0, 820.0, false, false);
        harness.ctx.set_zoom_factor(1.25);
        let mut parameters = Parameters::new();
        if id == "ascii-table" {
            parameters.insert("query_kind".into(), "Character".into());
        }
        let utilities = &mut harness.state_mut().utilities;
        utilities.select(id).unwrap();
        utilities
            .set_input(query.into(), parameters.clone())
            .unwrap();
        utilities.sessions.get_mut(id).unwrap().output =
            Some(core::run(id, query, &parameters).unwrap());
        harness.run_steps(5);
        let clip = harness
            .ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique(("utility-body-clip", id))))
            .unwrap();
        let copy = harness
            .get_by_role_and_label(Role::Button, copy_label)
            .rect();
        assert!(
            clip.contains_rect(copy),
            "{id}: first result action {copy:?} must be visible inside {clip:?} without scrolling"
        );
    }
}

#[test]
fn reference_mime_drop_requires_explicit_replacement_and_cancel_keeps_work() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness.state_mut().utilities.select("mime-lookup").unwrap();
    harness
        .state_mut()
        .utilities
        .set_input("image/png".into(), Parameters::new())
        .unwrap();
    let original = core::run("mime-lookup", "image/png", &Parameters::new()).unwrap();
    harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("mime-lookup")
        .unwrap()
        .output = Some(original.clone());
    let ctx = harness.ctx.clone();
    let path = std::path::PathBuf::from("/synthetic/not-opened.pdf");
    assert!(harness.state().utilities.mime_file_target_active());
    harness
        .state_mut()
        .utilities
        .accept_mime_file(&ctx, path.clone())
        .unwrap();
    assert!(!harness.state().utilities.is_busy());
    assert_eq!(harness.state().utilities.current_input(), "image/png");
    assert_eq!(
        harness.state().utilities.sessions["mime-lookup"].output,
        Some(original.clone())
    );
    assert_eq!(
        harness.state().utilities.sessions["mime-lookup"].pending_mime_file,
        Some(path)
    );
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Keep current result");
    harness
        .get_by_role_and_label(Role::Button, "Keep current result")
        .click();
    harness.run_steps(3);
    assert!(
        harness.state().utilities.sessions["mime-lookup"]
            .pending_mime_file
            .is_none()
    );
    assert_eq!(
        harness.state().utilities.sessions["mime-lookup"].output,
        Some(original)
    );
    assert_eq!(harness.state().utilities.current_input(), "image/png");
    harness.state_mut().utilities.back();
    assert!(!harness.state().utilities.mime_file_target_active());
}

#[test]
fn reference_busy_drop_and_cancelled_picker_preserve_the_result_and_dirty_state() {
    let mut utilities = Utilities::default();
    let ctx = egui::Context::default();
    let path = std::path::PathBuf::from("/synthetic/not-opened.pdf");
    assert!(utilities.accept_mime_file(&ctx, path.clone()).is_err());
    utilities.select("mime-lookup").unwrap();
    let original = core::run("mime-lookup", "image/png", &Parameters::new()).unwrap();
    let session = utilities.sessions.get_mut("mime-lookup").unwrap();
    session.output = Some(original.clone());
    session.input = "image/png".into();
    session.unsaved = false;
    let revision = session.revision;
    let (sender, receiver) = mpsc::channel();
    utilities.job = Some(Job {
        tool: "mime-lookup",
        revision,
        receiver,
    });
    assert!(utilities.accept_mime_file(&ctx, path).is_err());
    assert!(
        utilities.sessions["mime-lookup"]
            .pending_mime_file
            .is_none()
    );
    sender.send(Ok(None)).unwrap(); // The exact event returned by a cancelled picker.
    utilities.tick(&ctx);
    let session = &utilities.sessions["mime-lookup"];
    assert_eq!(session.output, Some(original));
    assert_eq!(session.input, "image/png");
    assert!(!session.unsaved);
    assert!(!utilities.is_busy());
}

#[test]
fn reference_query_limit_rejects_atomically_and_matches_the_editor_limit() {
    let mut utilities = Utilities::default();
    for id in [
        "ascii-table",
        "http-status",
        "http-headers-reference",
        "mime-lookup",
    ] {
        utilities.select(id).unwrap();
        utilities
            .set_input("kept query".into(), Parameters::new())
            .unwrap();
        assert_eq!(input_editor_limit(id), 4096);
        let before = utilities.sessions[id].revision;
        assert!(
            utilities
                .set_input("a".repeat(4097), Parameters::new())
                .is_err()
        );
        assert_eq!(utilities.current_input(), "kept query");
        assert_eq!(utilities.sessions[id].revision, before);
        utilities
            .set_input("a".repeat(4096), Parameters::new())
            .unwrap();
    }
}
