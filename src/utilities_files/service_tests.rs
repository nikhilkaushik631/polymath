//! Service lifecycle checks use only owned synthetic paths and worker messages.
//! No native dialogs, clipboard writes, GUI clicks, or application launches.
use super::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct OwnedDirectory(PathBuf);
impl OwnedDirectory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "polymath-file-service-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        // Resolve only this newly created test-owned directory. macOS temp_dir()
        // starts with /var (a symlink); production no-follow policy stays strict.
        Self(std::fs::canonicalize(path).unwrap())
    }
    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for OwnedDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn drain(service: &mut Service) {
    let ctx = egui::Context::default();
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        service.tick(&ctx);
        if !service.busy() && !service.reconcile && service.filters.is_empty() {
            return;
        }
        assert!(
            Instant::now() < until,
            "File worker or maintenance did not settle"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn service(id: &str) -> Service {
    let mut service = Service::default();
    service.prepare(id).unwrap();
    service
}
fn counts(service: &mut Service) -> (usize, usize) {
    drain(service);
    let ticket = service
        .states
        .values()
        .next()
        .map(State::current_ticket)
        .unwrap_or(Ticket {
            instance: 0,
            revision: 0,
            generation: 0,
        });
    let (send, receive) = mpsc::channel();
    service
        .submit(ticket, move |family, _| {
            send.send((family.stores.len(), family.handles()))
                .map_err(|e| e.to_string())?;
            Ok(Reply::Reconciled)
        })
        .unwrap();
    drain(service);
    receive.recv_timeout(Duration::from_secs(1)).unwrap()
}
fn validate_current_snapshot(service: &mut Service, id: &str) -> Result<(), String> {
    drain(service);
    let state = &service.states[id];
    let ticket = state.current_ticket();
    let source = state.result_source;
    let (send, receive) = mpsc::channel();
    service
        .submit(ticket, move |family, context| {
            send.send(family.store(ticket).validate_snapshot(source, context))
                .map_err(|e| e.to_string())?;
            Ok(Reply::Reconciled)
        })
        .unwrap();
    drain(service);
    receive.recv_timeout(Duration::from_secs(1)).unwrap()
}
fn hash_selected(service: &mut Service) {
    assert!(
        service.states["file-hash"].error.is_none(),
        "Synthetic file admission failed: {:?}",
        service.states["file-hash"].error
    );
    assert!(
        !service.states["file-hash"].files.is_empty(),
        "Hash lifecycle test requires an admitted file, never an empty batch"
    );
    let ids = service.states["file-hash"]
        .files
        .iter()
        .map(|row| row.id)
        .collect();
    let ticket = service.begin("file-hash").unwrap();
    service
        .submit(ticket, move |family, context| {
            family
                .store(ticket)
                .run(Operation::HashFiles { files: ids }, None, context)
                .map(Reply::Result)
        })
        .unwrap();
    drain(service);
    assert!(matches!(
        service.states["file-hash"].result,
        Some(ResultSet::Hashes(ref rows)) if !rows.is_empty() && rows.iter().all(|row| row.result.is_ok())
    ));
}

#[test]
fn rejected_batch_drop_rolls_back_new_authority_and_preserves_existing_result() {
    let temp = OwnedDirectory::new();
    let existing = temp.file("existing.txt", b"old");
    let added = temp.file("added.txt", b"new");
    let mut service = service("file-hash");
    service.accept_drop("file-hash", vec![existing]).unwrap();
    drain(&mut service);
    hash_selected(&mut service);
    let original_id = service.states["file-hash"].files[0].id;
    let baseline = counts(&mut service);
    service
        .accept_drop("file-hash", vec![added, temp.0.join("missing.txt")])
        .unwrap();
    drain(&mut service);
    let state = &service.states["file-hash"];
    assert_eq!(state.files.len(), 1);
    assert_eq!(state.files[0].id, original_id);
    assert!(state.error.is_some());
    assert!(matches!(state.result, Some(ResultSet::Hashes(_))));
    assert_eq!(counts(&mut service), baseline);
    assert!(
        validate_current_snapshot(&mut service, "file-hash").is_ok(),
        "Failed admission must preserve the valid backend result as well as its UI snapshot"
    );
}

#[test]
fn oversized_drop_and_multiple_files_for_single_slot_leave_no_handles() {
    let temp = OwnedDirectory::new();
    let path = temp.file("input.bin", b"abc");
    let mut service = service("hex-viewer");
    for paths in [vec![path.clone(), path.clone()], vec![path; 65]] {
        service.accept_drop("hex-viewer", paths).unwrap();
        drain(&mut service);
        let state = &service.states["hex-viewer"];
        assert!(state.hex_file.is_none());
        assert!(state.error.is_some());
        assert_eq!(counts(&mut service).1, 0);
    }
}

#[cfg(unix)]
#[test]
fn symlink_drop_is_rejected_without_following_its_target() {
    let temp = OwnedDirectory::new();
    let target = temp.file("target.bin", b"never selected");
    let link = temp.0.join("link.bin");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut service = service("file-hash");
    service.accept_drop("file-hash", vec![link]).unwrap();
    drain(&mut service);
    assert!(service.states["file-hash"].files.is_empty());
    assert!(service.states["file-hash"].error.is_some());
    assert_eq!(counts(&mut service).1, 0);
    assert_eq!(std::fs::read(target).unwrap(), b"never selected");
}

#[cfg(unix)]
#[test]
fn output_basename_rejects_non_utf8_without_lossy_renaming() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    // APFS can reject malformed UTF-8 paths before creation. Exercise the naming
    // boundary directly; this test never asks the OS to create such a filename.
    let path = PathBuf::from("/synthetic-only").join(OsString::from_vec(b"name-\xff.bin".to_vec()));
    assert!(selection_basename(&path).is_err());
    assert_eq!(
        selection_basename(Path::new("/synthetic-only/café.txt")).unwrap(),
        "café.txt"
    );
}

#[test]
fn cleanup_maintenance_drains_and_does_not_keep_the_family_busy() {
    let mut service = service("file-hash");
    service.reconcile = true;
    drain(&mut service);
    assert!(!service.busy());
    assert!(!service.has_any_work());
    let ticket = service.begin("file-hash").unwrap();
    service
        .submit_preserving(ticket, |_, _| Ok(Reply::Dismissed))
        .unwrap();
    drain(&mut service);
    assert!(!service.states["file-hash"].busy());
    assert!(!service.busy());
}

#[test]
fn filter_backend_failure_is_visible_and_does_not_erase_the_source_result() {
    let mut service = service("zip-create");
    let state = service.states.get_mut("zip-create").unwrap();
    state.zip.mode = model::ZipMode::Extract;
    state.result = Some(ResultSet::Archive(vec![]));
    state.result_source = Some(state.current_ticket());
    state.zip.filter = "missing".into();
    let request = state
        .ensure_filter(model::FilterKind::Archive)
        .unwrap()
        .unwrap();
    service.filters.insert(request.source.instance, request);
    assert!(
        service.busy(),
        "Queued filtering must not report idle before its first tick"
    );
    // There is deliberately no backend cache: this is a genuine failed filter,
    // rather than an injected terminal event that bypasses production dispatch.
    drain(&mut service);
    let state = &service.states["zip-create"];
    assert!(
        state.filter_error_for(model::FilterKind::Archive).is_some(),
        "Failed filter must expose a recovery message"
    );
    assert!(matches!(state.result, Some(ResultSet::Archive(_))));
    assert!(!state.busy());
    assert!(service.filters.is_empty());
    service.tick(&egui::Context::default());
    assert!(
        !service.busy(),
        "Failed query must not enter an automatic retry loop"
    );
}

#[test]
fn queued_read_cancel_suppresses_result_and_releases_job_slot() {
    let mut service = service("file-hash");
    let ticket = service.begin("file-hash").unwrap();
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    service
        .submit(ticket, move |_, _| {
            started.send(()).map_err(|e| e.to_string())?;
            wait.recv_timeout(Duration::from_secs(3))
                .map_err(|e| e.to_string())?;
            Ok(Reply::Result(ResultSet::Archive(vec![])))
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(service.worker.as_ref().unwrap().cancel(ticket).unwrap());
    release.send(()).unwrap();
    drain(&mut service);
    let state = &service.states["file-hash"];
    assert!(state.result.is_none());
    assert!(!state.busy());
    assert!(
        state
            .notice
            .as_deref()
            .is_some_and(|s| s.contains("Cancelled"))
    );
}

#[test]
fn committed_publication_survives_late_cancel_and_failed_followup() {
    let mut service = service("zip-create");
    let ticket = service.begin("zip-create").unwrap();
    let (committed, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    service
        .submit(ticket, move |_, context| {
            context.gate().begin_commit().map_err(|e| e.to_string())?;
            context.gate().mark_published().map_err(|e| e.to_string())?;
            committed.send(()).map_err(|e| e.to_string())?;
            wait.recv_timeout(Duration::from_secs(3))
                .map_err(|e| e.to_string())?;
            Ok(Reply::Result(ResultSet::Published(model::Publication {
                destination: "synthetic committed output".into(),
                warning: None,
                bytes: 3,
                complete: 1,
                failed: 0,
                skipped: 0,
            })))
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(!service.worker.as_ref().unwrap().cancel(ticket).unwrap());
    release.send(()).unwrap();
    drain(&mut service);
    assert_eq!(
        service.states["zip-create"]
            .publication
            .as_ref()
            .unwrap()
            .bytes,
        3
    );
    let ticket = service.begin("zip-create").unwrap();
    service
        .submit_preserving(ticket, |_, _| Err("synthetic destination refused".into()))
        .unwrap();
    drain(&mut service);
    let state = &service.states["zip-create"];
    assert!(state.error.is_some());
    assert_eq!(
        state.publication.as_ref().unwrap().destination,
        "synthetic committed output"
    );
}

#[test]
fn evicted_workspace_releases_authority_and_reopen_ignores_old_completion() {
    let temp = OwnedDirectory::new();
    let path = temp.file("selected.txt", b"abc");
    let mut service = service("file-hash");
    service.accept_drop("file-hash", vec![path]).unwrap();
    drain(&mut service);
    assert_eq!(counts(&mut service).1, 2);
    let ticket = service.begin("file-hash").unwrap();
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    service
        .submit(ticket, move |_, _| {
            started.send(()).map_err(|e| e.to_string())?;
            wait.recv_timeout(Duration::from_secs(3))
                .map_err(|e| e.to_string())?;
            Ok(Reply::Result(ResultSet::Archive(vec![])))
        })
        .unwrap();
    ready.recv_timeout(Duration::from_secs(1)).unwrap();
    service.release("file-hash");
    service.prepare("file-hash").unwrap();
    assert_ne!(service.states["file-hash"].instance, ticket.instance);
    release.send(()).unwrap();
    drain(&mut service);
    assert!(service.states["file-hash"].result.is_none());
    assert!(service.states["file-hash"].files.is_empty());
    assert_eq!(counts(&mut service), (0, 0));
}

#[test]
fn mutated_file_cannot_validate_an_old_result_for_copy() {
    let temp = OwnedDirectory::new();
    let path = temp.file("source.txt", b"abc");
    let mut service = service("file-hash");
    service
        .accept_drop("file-hash", vec![path.clone()])
        .unwrap();
    drain(&mut service);
    hash_selected(&mut service);
    assert!(validate_current_snapshot(&mut service, "file-hash").is_ok());
    std::fs::write(&path, b"changed length").unwrap();
    assert!(validate_current_snapshot(&mut service, "file-hash").is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"changed length");
}
