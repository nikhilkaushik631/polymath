//! Controller regressions. No native picker, clipboard, audio or window actions.
use super::*;
use std::time::{Duration, Instant};
fn service() -> Service {
    let mut service = Service::default();
    service.prepare("favicon-generator").unwrap();
    service
}
fn scene() -> core::Scene {
    core::Scene::from_normalized(
        core::SceneInfo {
            width: 2,
            height: 1,
            source_aspect: 2.0,
            kind: core::SceneKind::Image,
            notes: vec![],
        },
        vec![255, 0, 0, 255, 0, 0, 0, 0],
    )
    .unwrap()
}
fn imported(token: u64) -> Imported {
    Imported {
        draft: ImageDraft {
            token,
            name: "owned.png".into(),
            width: 2,
            height: 1,
        },
        scene: scene(),
    }
}
fn settle(service: &mut Service, ctx: &egui::Context) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while service.busy() && Instant::now() < deadline {
        service.tick(ctx);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!service.busy());
}
#[test]
fn all_four_routes_and_automation_preserve_drafts_without_starting_work() {
    let mut service = service();
    let state = service.state.as_mut().unwrap();
    state.text.text = "A".into();
    state.artwork.padding = 17;
    state.changed();
    for route in Route::ALL {
        service.select_route(route.id()).unwrap();
        service.automation(route.id());
        service.tick(&egui::Context::default());
        assert!(!service.busy());
        assert_eq!(service.test_state().unwrap().text.text, "A");
        assert_eq!(service.test_state().unwrap().artwork.padding, 17);
        assert!(service.has_work(route.id()));
    }
    service.release("favicon-generator");
    assert!(service.state.is_some());
    service.select_route("unrelated").unwrap();
    service.reset("unrelated").unwrap();
    assert!(service.state.is_some());
    service.reset("text-favicon").unwrap();
    assert!(!service.has_any_work());
}
#[test]
fn stale_import_retires_owned_job_without_replacing_edited_source() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    service.spawn(
        ticket,
        file_io::PublicationGate::new(ticket.generation),
        &ctx,
        move || Reply::Imported(Ok(Some(imported(ticket.generation)))),
    );
    service.state.as_mut().unwrap().text.text = "newer".into();
    service.state.as_mut().unwrap().changed();
    settle(&mut service, &ctx);
    let state = service.test_state().unwrap();
    assert!(state.job.is_none());
    assert!(state.image.is_none());
    assert!(state.pending.is_none());
    assert!(service.images.is_empty());
    assert_eq!(state.text.text, "newer");
}
#[test]
fn replacement_keeps_original_scene_until_explicit_acceptance_and_then_prunes() {
    let ctx = egui::Context::default();
    let mut service = service();
    let old = imported(99);
    let state = service.state.as_mut().unwrap();
    assert!(state.stage_image(state.instance(), state.revision(), old.draft));
    service.images.push(ImageSource {
        token: 99,
        scene: old.scene,
    });
    let ticket = service.begin_host(Kind::Import).unwrap();
    service.spawn(
        ticket,
        file_io::PublicationGate::new(ticket.generation),
        &ctx,
        move || Reply::Imported(Ok(Some(imported(ticket.generation)))),
    );
    settle(&mut service, &ctx);
    assert_eq!(
        service.test_state().unwrap().image.as_ref().unwrap().token,
        99
    );
    assert!(service.test_state().unwrap().pending.is_some());
    assert_eq!(service.images.len(), 2);
    service.state.as_mut().unwrap().pending = None;
    service.prune();
    assert_eq!(service.images.len(), 1);
    assert_eq!(service.images[0].token, 99);
    let ticket = service.begin_host(Kind::Import).unwrap();
    service.spawn(
        ticket,
        file_io::PublicationGate::new(ticket.generation),
        &ctx,
        move || Reply::Imported(Ok(Some(imported(ticket.generation)))),
    );
    settle(&mut service, &ctx);
    assert!(service.state.as_mut().unwrap().replace_pending());
    service.prune();
    assert_eq!(service.images.len(), 1);
    assert_eq!(service.images[0].token, ticket.generation);
}
#[test]
fn shutdown_cancels_but_remains_busy_until_owned_worker_is_joined() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    let (send, receive) = mpsc::sync_channel(1);
    service.spawn(
        ticket,
        file_io::PublicationGate::new(ticket.generation),
        &ctx,
        move || {
            receive.recv().unwrap();
            Reply::Imported(Ok(Some(imported(ticket.generation))))
        },
    );
    service.shutdown();
    assert!(service.busy());
    assert!(service.prepare("text-favicon").is_err());
    assert!(service.reset("favicon-generator").is_err());
    assert!(service.begin_host(Kind::Copy).is_err());
    send.send(()).unwrap();
    settle(&mut service, &ctx);
    assert!(service.test_state().unwrap().image.is_none());
    assert!(service.images.is_empty());
    assert!(service.test_state().unwrap().job.is_none());
}
#[test]
fn repeated_route_preparation_preserves_selected_preview_and_option_only_draft() {
    let mut service = service();
    let state = service.state.as_mut().unwrap();
    state.selected_member = Some(PreviewTarget::Appearance(32));
    state.artwork.padding = 19;
    state.changed();
    state.selected_member = Some(PreviewTarget::Appearance(32));
    service.prepare("favicon-generator").unwrap();
    assert_eq!(
        service.test_state().unwrap().selected_member,
        Some(PreviewTarget::Appearance(32))
    );
    assert!(service.state.as_mut().unwrap().clear_source());
    service.release("favicon-generator");
    assert_eq!(service.test_state().unwrap().artwork.padding, 19);
    assert!(service.has_any_work());
}
#[test]
fn owned_clipboard_guards_preserve_foreign_modal_events_and_commands() {
    let ctx = egui::Context::default();
    let owned = egui::Id::unique("icon-owned-input");
    let foreign = egui::Id::unique("foreign-modal");
    workspace::begin_clipboard_frame(&ctx);
    workspace::register_clipboard_editor(&ctx, owned);
    ctx.memory_mut(|m| m.request_focus(foreign));
    ctx.input_mut(|i| i.events.push(egui::Event::Copy));
    guard_clipboard_input(&ctx, true, true);
    assert!(ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))));
    ctx.memory_mut(|m| m.request_focus(owned));
    guard_clipboard_input(&ctx, false, true);
    assert!(ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))));
    guard_clipboard_input(&ctx, true, true);
    assert!(!ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))));
    ctx.output_mut(|o| {
        o.commands
            .push(egui::OutputCommand::CopyText("foreign".into()))
    });
    let start = ctx.output(|o| o.commands.len());
    ctx.output_mut(|o| {
        o.commands
            .push(egui::OutputCommand::CopyText("owned exact".into()))
    });
    assert_eq!(
        take_workspace_copy(&ctx, start).as_deref(),
        Some("owned exact")
    );
    assert!(ctx.output(
        |o| matches!(o.commands.first(),Some(egui::OutputCommand::CopyText(t)) if t=="foreign")
    ));
}
#[test]
fn selected_file_capability_rejects_special_or_oversize_before_worker() {
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().canonicalize().unwrap();
    let path = directory.join("large.png");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(MAX_INPUT_BYTES as u64 + 1).unwrap();
    drop(file);
    let t = Ticket {
        instance: 1,
        revision: 0,
        generation: 1,
        route: Route::Favicon,
        kind: Kind::Import,
    };
    let executables = host::Executables {
        icon: PathBuf::from("/not-used-icon"),
        text: PathBuf::from("/not-used-text"),
    };
    let gate = file_io::PublicationGate::new(1);
    assert!(
        read_selected(path, t, &executables, &gate)
            .err()
            .unwrap()
            .contains("limit")
    );
    assert!(read_selected(directory, t, &executables, &gate).is_err());
}
#[test]
fn cancelled_import_preserves_error_free_draft_and_can_retry() {
    let ctx = egui::Context::default();
    let mut service = service();
    let ticket = service.begin_host(Kind::Import).unwrap();
    let gate = file_io::PublicationGate::new(ticket.generation);
    gate.request_cancel().unwrap();
    service.spawn(ticket, gate, &ctx, || {
        Reply::Imported(Err("cancelled".into()))
    });
    settle(&mut service, &ctx);
    let state = service.test_state().unwrap();
    assert!(state.error.is_none());
    assert!(state.notice.as_ref().unwrap().contains("cancelled"));
    assert!(service.begin_host(Kind::Import).is_ok());
    service.state.as_mut().unwrap().cancelled(Ticket {
        generation: ticket.generation + 1,
        ..ticket
    });
}
/// Uses an actual dedicated worker and helper; no in-process renderer substitute.
#[test]
#[ignore = "requires POLYMATH_ICON_TEST_EXECUTABLE and POLYMATH_ICON_TEST_TEXT_HELPER"]
fn real_child_manifest_package_publication_keeps_collision_and_cancelled_destination_untouched() {
    let executables = host::Executables {
        icon: std::env::var_os("POLYMATH_ICON_TEST_EXECUTABLE")
            .map(PathBuf::from)
            .expect("explicit owned worker required"),
        text: std::env::var_os("POLYMATH_ICON_TEST_TEXT_HELPER")
            .map(PathBuf::from)
            .expect("explicit owned helper required"),
    };
    let mut state = State::new(1, Route::Favicon);
    assert!(state.stage_image(1, 0, imported(7).draft));
    let intent = state.request(true, validate).unwrap();
    let Intent::Prepare { ticket, request } = intent else {
        panic!()
    };
    let (view, snapshot) = prepare_owned(
        ticket,
        request,
        host::NativeSource::Scene(scene()),
        &executables,
        Arc::new(|| false),
    )
    .unwrap();
    assert_eq!(view.entries.len(), 10);
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("site.webmanifest");
    let export = Ticket {
        kind: Kind::Export,
        generation: 2,
        ..ticket
    };
    assert!(
        !save_selected(
            path.clone(),
            export,
            &snapshot,
            Export::Manifest,
            &executables,
            &file_io::PublicationGate::new(2)
        )
        .unwrap()
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        snapshot.manifest.as_ref().unwrap().as_bytes()
    );
    assert!(
        save_selected(
            path.clone(),
            export,
            &snapshot,
            Export::Manifest,
            &executables,
            &file_io::PublicationGate::new(2)
        )
        .is_err()
    );
    assert_eq!(
        std::fs::read(path).unwrap(),
        snapshot.manifest.as_ref().unwrap().as_bytes()
    );
    let cancelled = root.join("cancelled.zip");
    let gate = file_io::PublicationGate::new(3);
    gate.request_cancel().unwrap();
    assert!(
        save_selected(
            cancelled.clone(),
            Ticket {
                generation: 3,
                ..export
            },
            &snapshot,
            Export::Package,
            &executables,
            &gate
        )
        .is_err()
    );
    assert!(!cancelled.exists());
    let zip = root.join("favicons.zip");
    save_selected(
        zip.clone(),
        Ticket {
            generation: 4,
            ..export
        },
        &snapshot,
        Export::Package,
        &executables,
        &file_io::PublicationGate::new(4),
    )
    .unwrap();
    let bytes = std::fs::read(zip).unwrap();
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    assert!(bytes.windows(4).any(|w| w == b"PK\x05\x06"));
}
