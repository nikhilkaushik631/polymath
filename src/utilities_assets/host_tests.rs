//! Deterministic controller/worker tests using only tiny synthetic assets and owned paths.
//! No native picker, clipboard call, GUI input, or entropy-triggering Shuffle action.
use super::*;
use model::{CopyKind, Draft, Format, Pattern, Style};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const IDS: [&str; 3] = [
    "css-noise-generator",
    "noise-texture-generator",
    "placeholder-image",
];
fn draft(service: &mut Service, route: Route) -> &mut DraftState {
    service
        .drafts
        .iter_mut()
        .find(|d| d.state.draft.route() == route)
        .unwrap()
}
fn small_service() -> Service {
    let mut service = Service::default();
    for id in IDS {
        service.prepare(id).unwrap();
    }
    if let Draft::Background(d) = &mut draft(&mut service, Route::Background).state.draft {
        d.width = "32".into();
        d.height = "24".into();
        d.style = Style::Solid;
    }
    if let Draft::Placeholder(d) = &mut draft(&mut service, Route::Placeholder).state.draft {
        d.width = "32".into();
        d.height = "24".into();
        d.text = " ".into();
        d.pattern = Pattern::None;
        d.background = "#1234".into();
    }
    service
}
fn drain(service: &mut Service, ctx: &egui::Context) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        service.tick(ctx);
        if !service.busy() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "Owned asset worker did not retire"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn preview(service: &mut Service, route: Route, ctx: &egui::Context) {
    let intent = draft(service, route).state.preview().unwrap();
    service.queue(intent, ctx);
    drain(service, ctx);
    assert!(draft(service, route).state.current());
}
/// Hold a real preview before computation, then deliberately return its result even
/// if cancelled. This exercises the controller's terminal publication checks, not
/// only the renderer's cooperative cancellation check.
fn blocked_preview(
    service: &mut Service,
    route: Route,
    ctx: &egui::Context,
) -> (Ticket, mpsc::SyncSender<()>) {
    let intent = draft(service, route).state.preview().unwrap();
    let Intent::Preview {
        ticket,
        route,
        parameters,
    } = intent
    else {
        unreachable!()
    };
    service.handle += 1;
    let snapshot = Snapshot {
        source: ticket,
        route,
        parameters,
        handle: service.handle,
    };
    let task = snapshot.clone();
    let gate = file_io::PublicationGate::new(ticket.generation);
    let (send, receive) = mpsc::sync_channel(1);
    service.spawn(ticket, gate, Some(snapshot), ctx, move || {
        receive.recv_timeout(Duration::from_secs(5)).unwrap();
        let (_, asset, cache) = adapter::prepare(task.intent(), task.handle, &|| false).unwrap();
        Reply {
            completion: Completion::Preview(Ok(asset)),
            cache: Some(cache),
        }
    });
    (ticket, send)
}
fn save_intent(snapshot: &Snapshot, format: Format) -> Intent {
    Intent::Save {
        ticket: Ticket {
            kind: JobKind::Export,
            generation: snapshot.source.generation + 1,
            ..snapshot.source
        },
        source: snapshot.source,
        handle: snapshot.handle,
        format,
        filename: format!("synthetic.{}", format.id()),
    }
}
fn encoded(retained: &adapter::Retained, snapshot: &Snapshot, format: Format) -> Vec<u8> {
    let mut bytes = Vec::new();
    adapter::encode(
        retained,
        &save_intent(snapshot, format),
        &|| false,
        &mut bytes,
        None,
    )
    .unwrap();
    bytes
}

#[test]
fn preparation_and_automation_do_not_start_jobs_or_change_random_seed() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    let original: Vec<_> = service
        .drafts
        .iter()
        .map(|d| d.state.draft.parameters().unwrap())
        .collect();
    for _ in 0..4 {
        for id in IDS {
            service.prepare(id).unwrap();
        }
        service.tick(&ctx);
    }
    assert_eq!(service.drafts.len(), 3);
    assert_eq!(service.handle, 0);
    assert!(!service.busy());
    assert!(service.cache.is_none());
    assert!(
        service
            .drafts
            .iter()
            .all(|d| d.state.result.is_none() && d.snapshot.is_none() && d.state.notice.is_none())
    );
    assert_eq!(
        original,
        service
            .drafts
            .iter()
            .map(|d| d.state.draft.parameters().unwrap())
            .collect::<Vec<_>>()
    );
    for id in IDS {
        service.automation(id);
        service.reset(id).unwrap();
        assert!(!service.inspect(id).unwrap()["busy"].as_bool().unwrap());
    }
    service.tick(&ctx);
    assert!(
        service
            .drafts
            .iter()
            .all(|d| d.automation && !d.state.needs_preview && d.state.job.is_none())
    );
    assert!(!service.busy());
    assert_eq!(service.handle, 0);
}

#[test]
fn newest_pending_preview_replaces_older_pending_without_overlapping_workers() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    let (first, release) = blocked_preview(&mut service, Route::Placeholder, &ctx);
    let second = draft(&mut service, Route::CssGrain)
        .state
        .preview()
        .unwrap();
    service.queue(second, &ctx);
    assert!(service.active.as_ref().unwrap().gate.is_cancelled());
    let third = draft(&mut service, Route::Background)
        .state
        .preview()
        .unwrap();
    service.queue(third, &ctx);
    assert_eq!(service.active.as_ref().unwrap().ticket, first);
    assert_eq!(
        service.pending.as_ref().unwrap().snapshot.route,
        Route::Background
    );
    assert!(draft(&mut service, Route::CssGrain).state.job.is_none());
    assert!(!draft(&mut service, Route::CssGrain).state.current());
    release.send(()).unwrap();
    drain(&mut service, &ctx);
    assert!(!draft(&mut service, Route::Placeholder).state.current());
    assert!(draft(&mut service, Route::Background).state.current());
    let cached_instance = service.cache.as_ref().unwrap().source.instance;
    assert_eq!(
        cached_instance,
        draft(&mut service, Route::Background).state.instance()
    );
}

#[test]
fn stale_terminal_is_retired_before_a_changed_draft_can_publish_again() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    let (old, release) = blocked_preview(&mut service, Route::Placeholder, &ctx);
    let state = &mut draft(&mut service, Route::Placeholder).state;
    if let Draft::Placeholder(d) = &mut state.draft {
        d.text = "new revision".into();
    }
    state.changed();
    assert!(
        state.preview().is_none(),
        "Old worker must retire before replacement starts"
    );
    service.tick(&ctx);
    assert!(service.active.as_ref().unwrap().gate.is_cancelled());
    release.send(()).unwrap();
    drain(&mut service, &ctx);
    let state = &mut draft(&mut service, Route::Placeholder).state;
    assert!(state.job.is_none());
    assert!(!state.current());
    assert!(state.result.is_none());
    assert!(state.needs_preview);
    assert!(state.copy(CopyKind::Svg).is_none());
    assert!(state.save(Format::Svg).is_none());
    preview(&mut service, Route::Placeholder, &ctx);
    let d = draft(&mut service, Route::Placeholder);
    assert_ne!(d.snapshot.as_ref().unwrap().source, old);
    assert_eq!(
        d.snapshot.as_ref().unwrap().parameters["text"],
        "new revision"
    );
}

#[test]
fn drafts_survive_navigation_and_evicted_cache_rebuilds_identical_png_and_svg() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    draft(&mut service, Route::Placeholder).state.changed();
    preview(&mut service, Route::Placeholder, &ctx);
    let snapshot = draft(&mut service, Route::Placeholder)
        .snapshot
        .clone()
        .unwrap();
    let png = encoded(service.cache.as_ref().unwrap(), &snapshot, Format::Png);
    let svg = encoded(service.cache.as_ref().unwrap(), &snapshot, Format::Svg);
    for route in [Route::CssGrain, Route::Background] {
        draft(&mut service, route).state.changed();
        preview(&mut service, route, &ctx);
    }
    assert_ne!(service.cache.as_ref().unwrap().source, snapshot.source);
    for id in IDS {
        service.release(id);
    }
    assert_eq!(
        service.drafts.len(),
        3,
        "Dirty drafts are not evicted by navigation"
    );
    let retained = restore_cache(&mut service.cache, &snapshot, &|| false).unwrap();
    assert_eq!(encoded(retained, &snapshot, Format::Png), png);
    assert_eq!(encoded(retained, &snapshot, Format::Svg), svg);
    let image = image::load_from_memory(&png).unwrap().to_rgba8();
    assert_eq!(image.dimensions(), (32, 24));
    assert!(image.pixels().all(|p| p.0 == [17, 34, 51, 68]));
    assert!(std::str::from_utf8(&svg).unwrap().contains("<svg"));
    assert_eq!(
        draft(&mut service, Route::Placeholder)
            .state
            .draft
            .parameters()
            .unwrap(),
        snapshot.parameters
    );
}

#[test]
fn cancel_keeps_settings_and_shutdown_drains_active_and_pending_jobs() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    let original = draft(&mut service, Route::Placeholder)
        .state
        .draft
        .parameters()
        .unwrap();
    let (ticket, release) = blocked_preview(&mut service, Route::Placeholder, &ctx);
    let Intent::Cancel(cancel) = draft(&mut service, Route::Placeholder)
        .state
        .cancel()
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(cancel, ticket);
    service.cancel(cancel, &ctx);
    assert!(service.busy());
    release.send(()).unwrap();
    drain(&mut service, &ctx);
    let state = &mut draft(&mut service, Route::Placeholder).state;
    assert_eq!(state.draft.parameters().unwrap(), original);
    assert!(!state.current());
    assert!(state.error.is_none());
    assert!(state.notice.as_ref().unwrap().contains("cancelled"));
    let (_, release) = blocked_preview(&mut service, Route::Placeholder, &ctx);
    let pending = draft(&mut service, Route::Background)
        .state
        .preview()
        .unwrap();
    service.queue(pending, &ctx);
    service.shutdown();
    assert!(
        service.busy(),
        "Shutdown must retain the active job until terminal retirement"
    );
    assert!(service.pending.is_none());
    assert!(draft(&mut service, Route::Background).state.job.is_none());
    assert!(service.prepare(IDS[0]).is_err());
    release.send(()).unwrap();
    drain(&mut service, &ctx);
    assert!(!service.busy());
    assert!(
        service
            .drafts
            .iter()
            .all(|d| d.state.job.is_none() && !d.state.needs_preview)
    );
    assert!(!draft(&mut service, Route::Placeholder).state.current());
}

struct OwnedDirectory(PathBuf);
impl OwnedDirectory {
    fn new() -> Self {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "polymath-assets-test-{}-{stamp}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(std::fs::canonicalize(path).unwrap())
    }
    fn names(&self) -> Vec<std::ffi::OsString> {
        let mut names: Vec<_> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        names.sort();
        names
    }
}
impl Drop for OwnedDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn explicit_save_preserves_collisions_and_cleans_stages_after_failure_or_cancel() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    preview(&mut service, Route::Placeholder, &ctx);
    let snapshot = draft(&mut service, Route::Placeholder)
        .snapshot
        .clone()
        .unwrap();
    let retained = service.cache.as_ref().unwrap();
    let intent = save_intent(&snapshot, Format::Png);
    let owned = OwnedDirectory::new();
    let destination = owned.0.join("result.png");
    std::fs::write(&destination, b"preserve existing document").unwrap();
    let original_names = owned.names();
    let error = save_selected(
        destination.clone(),
        retained,
        &intent,
        &file_io::PublicationGate::new(1),
    )
    .unwrap_err();
    assert!(error.contains("already exists"));
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        b"preserve existing document"
    );
    assert_eq!(owned.names(), original_names);
    let mut wrong = snapshot.clone();
    wrong.handle += 1;
    assert!(
        save_selected(
            owned.0.join("wrong.png"),
            retained,
            &save_intent(&wrong, Format::Png),
            &file_io::PublicationGate::new(2)
        )
        .is_err()
    );
    assert_eq!(
        owned.names(),
        original_names,
        "Failed encoding must discard the private stage"
    );
    let gate = file_io::PublicationGate::new(3);
    gate.request_cancel().unwrap();
    assert!(save_selected(owned.0.join("cancelled.png"), retained, &intent, &gate).is_err());
    assert_eq!(owned.names(), original_names);
    let path = owned.0.join("new.png");
    save_selected(
        path.clone(),
        retained,
        &intent,
        &file_io::PublicationGate::new(4),
    )
    .unwrap();
    assert_eq!(
        std::fs::read(path).unwrap(),
        encoded(retained, &snapshot, Format::Png)
    );
    assert_eq!(
        owned.names().len(),
        2,
        "Only completed new output may remain"
    );
}

#[test]
fn copy_requires_exact_current_result_generation_and_bounded_explicit_text() {
    let ctx = egui::Context::default();
    let mut service = small_service();
    preview(&mut service, Route::Placeholder, &ctx);
    let old = draft(&mut service, Route::Placeholder)
        .state
        .result
        .as_ref()
        .unwrap()
        .ticket;
    // Regenerate unchanged parameters: revision stays equal, generation changes.
    // Rejecting only a mismatched revision would incorrectly authorize old here.
    preview(&mut service, Route::Placeholder, &ctx);
    let Intent::Copy { source, text, .. } = draft(&mut service, Route::Placeholder)
        .state
        .copy(CopyKind::Svg)
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(old.revision, source.revision);
    assert_ne!(old.generation, source.generation);
    let forged = Ticket {
        generation: source.generation + 99,
        ..source
    };
    for rejected in [
        old,
        forged,
        Ticket {
            kind: JobKind::Export,
            ..source
        },
    ] {
        service.copy(rejected, text.clone(), &ctx);
        assert!(service.active.is_none());
        assert!(!service.busy());
        assert!(
            draft(&mut service, Route::Placeholder)
                .state
                .notice
                .is_none()
        );
        assert_eq!(service.cache.as_ref().unwrap().source, source);
    }
    service.copy(source, Arc::from("x".repeat(4 * 1024 * 1024 + 1)), &ctx);
    assert!(
        service.active.is_none(),
        "Over-budget copy must not start a worker"
    );
    assert_eq!(service.cache.as_ref().unwrap().source, source);
    service.copy(source, text, &ctx);
    assert!(service.busy());
    drain(&mut service, &ctx);
    let state = &draft(&mut service, Route::Placeholder).state;
    assert_eq!(state.notice.as_deref(), Some("Copied."));
    assert!(state.current());
    assert!(state.export_error.is_none());
    assert_eq!(service.cache.as_ref().unwrap().source, source);
}
