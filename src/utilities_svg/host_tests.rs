//! Production controller tests. Native dialogs/clipboard are never activated.
//! The ignored child test requires an explicitly supplied real worker executable.
use super::*;
use std::time::{Duration, Instant};
const SVG: &str = "\u{feff}<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"4\">\r\n<rect width=\"4\" height=\"4\" fill=\"red\"/></svg>";
fn service() -> Service {
    let mut service = Service::default();
    service.prepare("svg-tools").unwrap();
    service
}
fn snapshot() -> Snapshot {
    Snapshot {
        source: Ticket {
            instance: 1,
            revision: 2,
            generation: 3,
            kind: Kind::Prepare,
        },
        handle: 3,
        route: Route::Tools,
        input: Arc::from(SVG),
        options: svg_core::Options::default(),
        optimized: Arc::from(SVG),
        digest: host::sha256(SVG.as_bytes()),
    }
}
fn temp() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().canonicalize().unwrap();
    (temp, path)
}
fn settle(service: &mut Service, ctx: &egui::Context) {
    let until = Instant::now() + Duration::from_secs(3);
    while service.busy() && Instant::now() < until {
        service.tick(ctx);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!service.busy(), "owned host thread did not drain");
}
#[test]
fn all_routes_share_draft_and_selection_or_api_never_starts_work() {
    let mut service = service();
    service
        .state
        .as_mut()
        .unwrap()
        .replace_source(SVG.into(), "original.svg".into())
        .unwrap();
    for id in ["svg-inspector", "svg-optimizer", "svg-to-png", "svg-tools"] {
        service.select_route(id).unwrap();
        service.automation(id);
        service.tick(&egui::Context::default());
        assert_eq!(service.test_state().unwrap().source, SVG);
        assert!(!service.busy());
        assert!(service.has_work(id));
    }
    service.select_route("not-svg").unwrap();
    assert_eq!(service.test_state().unwrap().route, Route::Tools);
}
#[test]
fn option_only_draft_survives_clear_and_clean_eviction() {
    let mut service = service();
    let state = service.state.as_mut().unwrap();
    state.options.scale = 4;
    state.changed();
    assert!(state.clear());
    assert!(service.has_any_work());
    service.release("svg-tools");
    assert!(service.state.is_some());
    service.reset("svg-tools").unwrap();
    assert!(!service.has_any_work());
    service.release("svg-tools");
    assert!(service.state.is_none());
}
#[test]
fn stale_import_is_retired_without_replacing_newer_edits() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    let gate = file_io::PublicationGate::new(ticket.generation);
    service.spawn(ticket, gate, &ctx, || {
        Reply::Imported(Ok(Some((SVG.into(), "selected.svg".into()))))
    });
    service
        .state
        .as_mut()
        .unwrap()
        .replace_source("newer".into(), "newer.svg".into())
        .unwrap_err();
    let state = service.state.as_mut().unwrap();
    state.source = "newer draft".into();
    state.changed();
    settle(&mut service, &ctx);
    assert_eq!(service.test_state().unwrap().source, "newer draft");
    assert!(service.replacement.is_none());
    assert!(service.test_state().unwrap().job.is_none());
}
#[test]
fn pending_replacement_cancel_and_apply_preserve_options_and_check_revision() {
    let mut service = service();
    let state = service.state.as_mut().unwrap();
    state.source = "old".into();
    state.options.scale = 4;
    state.changed();
    let ticket = state.begin_host(Kind::Import).unwrap();
    assert!(state.finish_host(ticket));
    service.replacement = Some(Replacement {
        ticket,
        source: SVG.into(),
        filename: "opened.svg".into(),
    });
    service.replacement = None;
    assert_eq!(service.test_state().unwrap().source, "old");
    service.replacement = Some(Replacement {
        ticket,
        source: SVG.into(),
        filename: "opened.svg".into(),
    });
    service.replace_pending().unwrap();
    assert_eq!(service.test_state().unwrap().source, SVG);
    assert_eq!(service.test_state().unwrap().options.scale, 4);
    service.replacement = Some(Replacement {
        ticket,
        source: "stale".into(),
        filename: "stale.svg".into(),
    });
    assert!(service.replace_pending().is_err());
    assert_eq!(service.test_state().unwrap().source, SVG);
}
#[test]
fn shutdown_keeps_busy_until_owned_thread_terminal_and_rejects_new_actions() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    let gate = file_io::PublicationGate::new(ticket.generation);
    let (check, receive) = mpsc::sync_channel(1);
    service.spawn(ticket, gate, &ctx, move || {
        let _ = receive.recv();
        Reply::Imported(Ok(Some((SVG.into(), "late.svg".into()))))
    });
    service.shutdown();
    assert!(service.busy());
    assert!(service.reset("svg-tools").is_err());
    assert!(service.prepare("svg-tools").is_err());
    check.send(()).unwrap();
    settle(&mut service, &ctx);
    assert!(service.test_state().unwrap().source.is_empty());
}
#[test]
fn selected_source_preserves_bom_crlf_and_rejects_oversize_or_non_utf8() {
    let (_temp, root) = temp();
    let path = root.join("source.svg");
    std::fs::write(&path, SVG).unwrap();
    let (source, name) = read_selected(path.clone(), &file_io::PublicationGate::new(1)).unwrap();
    assert_eq!(source, SVG);
    assert_eq!(name, "source.svg");
    std::fs::write(&path, [0xff, 0xfe]).unwrap();
    assert_eq!(
        read_selected(path.clone(), &file_io::PublicationGate::new(2))
            .unwrap_err()
            .class,
        "encoding"
    );
    std::fs::write(&path, vec![b'x'; svg_core::MAX_SOURCE_BYTES + 1]).unwrap();
    assert!(read_selected(path, &file_io::PublicationGate::new(3)).is_err());
}
#[cfg(unix)]
#[test]
fn selected_symlink_and_fifo_fail_without_blocking() {
    let (_temp, root) = temp();
    let file = root.join("original.svg");
    std::fs::write(&file, SVG).unwrap();
    let link = root.join("link.svg");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    assert!(read_selected(link, &file_io::PublicationGate::new(1)).is_err());
    let fifo = root.join("pipe.svg");
    // macOS rustix does not expose mkfifoat; fixture creation only.
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let before = Instant::now();
    assert!(read_selected(fifo, &file_io::PublicationGate::new(2)).is_err());
    assert!(before.elapsed() < Duration::from_secs(1));
}
#[test]
fn exact_svg_save_is_new_file_only_and_cancel_never_publishes() {
    let (_temp, root) = temp();
    let path = root.join("saved.svg");
    let snapshot = snapshot();
    let ticket = Ticket {
        kind: Kind::Export,
        ..snapshot.source
    };
    save_selected(
        path.clone(),
        ticket,
        &snapshot,
        Format::Svg,
        std::path::Path::new("/unused"),
        &file_io::PublicationGate::new(4),
    )
    .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), SVG.as_bytes());
    assert!(
        save_selected(
            path.clone(),
            ticket,
            &snapshot,
            Format::Svg,
            std::path::Path::new("/unused"),
            &file_io::PublicationGate::new(5)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), SVG.as_bytes());
    let cancelled = root.join("cancelled.svg");
    let gate = file_io::PublicationGate::new(6);
    gate.request_cancel().unwrap();
    assert!(
        save_selected(
            cancelled.clone(),
            ticket,
            &snapshot,
            Format::Svg,
            std::path::Path::new("/unused"),
            &gate
        )
        .is_err()
    );
    assert!(!cancelled.exists());
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 1);
}
#[test]
fn edits_revoke_staging_gate_before_publication() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    let gate = file_io::PublicationGate::new(ticket.generation);
    let observed = gate.clone();
    let (send, receive) = mpsc::sync_channel(1);
    service.spawn(ticket, gate, &ctx, move || {
        let _ = receive.recv();
        Reply::Imported(Ok(None))
    });
    service.state.as_mut().unwrap().changed();
    service.tick(&ctx);
    assert!(observed.check().is_err());
    assert!(service.busy());
    send.send(()).unwrap();
    settle(&mut service, &ctx);
}
#[test]
fn data_only_validation_and_cancellation_do_not_need_a_worker() {
    let path = std::path::Path::new("/not-an-executable");
    let params = polymath_local_tools::Parameters::new();
    assert!(
        compute_api_with_executable("svg-tools", SVG, &params, Arc::new(|| true), path)
            .unwrap_err()
            .contains("cancel")
    );
    for (key, value) in [
        ("preview_edge", "641"),
        ("options", r#"{"nativePath":"/no"}"#),
        ("destination", "/no"),
    ] {
        let params = [(key.to_owned(), value.to_owned())].into_iter().collect();
        assert!(
            compute_api_with_executable("svg-tools", SVG, &params, Arc::new(|| false), path)
                .is_err()
        );
    }
}
#[test]
fn png_result_budget_fails_without_returning_partial_success() {
    let exceeded = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut sink = BoundedPng {
        bytes: vec![0; 2 * 1024 * 1024],
        exceeded: Arc::clone(&exceeded),
    };
    assert!(sink.write_all(&[1]).is_err());
    assert!(exceeded.load(Ordering::Acquire));
    assert_eq!(sink.bytes.len(), 2 * 1024 * 1024);
}
#[test]
fn inspection_excludes_source_names_paths_and_output_text() {
    let mut service = service();
    service
        .state
        .as_mut()
        .unwrap()
        .replace_source(SVG.into(), "private-label.svg".into())
        .unwrap();
    let json = service.inspect("svg-tools").unwrap();
    let serialized = json.to_string();
    assert!(!serialized.contains("private-label"));
    assert!(!serialized.contains("<svg"));
    assert!(!serialized.contains("fill"));
    assert_eq!(json["sourceBytes"], SVG.len());
    assert_eq!(json["busy"], false);
}
#[test]
#[ignore = "requires explicit real SVG worker executable; no in-process renderer substitute"]
fn real_child_native_snapshot_and_data_only_png_agree_and_shutdown_drains() {
    let path = PathBuf::from(
        std::env::var_os("POLYMATH_SVG_TEST_WORKER")
            .expect("set an explicit real worker executable"),
    );
    let path = path.canonicalize().unwrap();
    assert!(path.is_file());
    let mut service = Service::with_test_executable(path.clone());
    service.prepare("svg-tools").unwrap();
    service
        .state
        .as_mut()
        .unwrap()
        .replace_source(SVG.into(), "real.svg".into())
        .unwrap();
    let ctx = egui::Context::default();
    let intent = service.state.as_mut().unwrap().request().unwrap();
    service.update(intent, &ctx);
    let deadline = Instant::now() + Duration::from_secs(30);
    while service.busy() && Instant::now() < deadline {
        service.tick(&ctx);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!service.busy());
    assert!(
        service.test_state().unwrap().current(),
        "{:?}",
        service.test_state().unwrap().error
    );
    let native = service.snapshot.as_ref().unwrap().optimized.clone();
    let result = compute_api_with_executable(
        "svg-to-png",
        SVG,
        &polymath_local_tools::Parameters::new(),
        Arc::new(|| false),
        &path,
    )
    .unwrap();
    let result: serde_json::Value = serde_json::from_str(&result.text).unwrap();
    assert_eq!(result["optimizedSvg"].as_str(), Some(native.as_ref()));
    let png = STANDARD
        .decode(result["png"]["base64"].as_str().unwrap())
        .unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(result["png"]["sha256"], host::sha256(&png));
    assert_eq!(result["png"]["width"], 16);
    assert_eq!(result["png"]["height"], 8);

    // Exercise the native streamed publication path, not just API JSON output.
    let (_temp, root) = temp();
    let destination = root.join("native.png");
    let accepted = service.snapshot.as_ref().unwrap();
    let ticket = Ticket {
        kind: Kind::Export,
        ..accepted.source
    };
    save_selected(
        destination.clone(),
        ticket,
        accepted,
        Format::Png,
        &path,
        &file_io::PublicationGate::new(101),
    )
    .unwrap();
    let saved = std::fs::read(&destination).unwrap();
    let decoded = image::load_from_memory_with_format(&saved, image::ImageFormat::Png)
        .unwrap()
        .to_rgba8();
    assert_eq!(decoded.dimensions(), (16, 8));
    for (x, _, pixel) in decoded.enumerate_pixels() {
        assert_eq!(
            pixel.0,
            if x < 8 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 0, 0]
            }
        );
    }
    assert!(
        save_selected(
            destination.clone(),
            ticket,
            accepted,
            Format::Png,
            &path,
            &file_io::PublicationGate::new(102)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&destination).unwrap(), saved);
    let cancelled = root.join("cancelled.png");
    let gate = file_io::PublicationGate::new(103);
    gate.request_cancel().unwrap();
    assert!(
        save_selected(
            cancelled.clone(),
            ticket,
            accepted,
            Format::Png,
            &path,
            &gate
        )
        .is_err()
    );
    assert!(!cancelled.exists());
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        1,
        "no private stage survives"
    );
    service.shutdown();
    assert!(!service.busy());
}

#[test]
fn svg_copy_interception_preserves_foreign_commands_and_uses_only_its_new_tail() {
    let ctx = egui::Context::default();
    ctx.output_mut(|o| {
        o.commands
            .push(egui::OutputCommand::CopyText("modal selection".into()))
    });
    let start = ctx.output(|o| o.commands.len());
    ctx.output_mut(|o| {
        o.commands
            .push(egui::OutputCommand::CopyText("SVG selection".into()));
        o.commands
            .push(egui::OutputCommand::OpenUrl(egui::OpenUrl::same_tab(
                "https://example.invalid/",
            )));
    });
    assert_eq!(
        take_workspace_copy(&ctx, start).as_deref(),
        Some("SVG selection")
    );
    ctx.output(|o| {
        assert_eq!(o.commands.len(), 2);
        assert!(
            matches!(&o.commands[0],egui::OutputCommand::CopyText(text) if text=="modal selection")
        );
        assert!(matches!(&o.commands[1], egui::OutputCommand::OpenUrl(_)));
    });
    let next = ctx.output(|o| o.commands.len());
    assert!(
        take_workspace_copy(&ctx, next).is_none(),
        "Never recopy the foreign prefix"
    );
}
#[test]
fn busy_svg_copy_cut_guard_yields_to_modal_or_foreign_editor_focus() {
    let ctx = egui::Context::default();
    let own = egui::Id::unique("test-svg-editor");
    let foreign = egui::Id::unique("test-modal-editor");
    workspace::begin_clipboard_frame(&ctx);
    workspace::register_clipboard_editor(&ctx, own);
    for (shortcuts, focus, consumed) in [
        (false, own, false),
        (true, foreign, false),
        (true, own, true),
    ] {
        ctx.memory_mut(|m| m.request_focus(focus));
        ctx.input_mut(|i| {
            i.events = vec![
                egui::Event::Copy,
                egui::Event::Cut,
                egui::Event::Text("x".into()),
            ]
        });
        guard_clipboard_input(&ctx, shortcuts, true);
        ctx.input(|i| {
            assert_eq!(i.events.len(), if consumed { 1 } else { 3 });
            assert!(matches!(i.events.last(),Some(egui::Event::Text(text)) if text=="x"));
        });
    }
    ctx.input_mut(|i| i.events = vec![egui::Event::Cut]);
    guard_clipboard_input(&ctx, true, false);
    assert_eq!(
        ctx.input(|i| i.events.len()),
        1,
        "Idle source Cut remains available"
    );
}
