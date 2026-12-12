use super::super::worker::{Outcome, Worker};
use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::time::{Duration, Instant};

enum Reply {
    Rows(Vec<model::SelectedFile>),
    Result(ResultSet),
    Count(usize),
    Indices(Vec<usize>),
    Unit,
}
struct Harness {
    worker: Worker<Backend, Reply>,
    instance: u64,
    revision: u64,
    generation: u64,
}
impl Harness {
    fn new(instance: u64) -> Self {
        Self {
            worker: Worker::new(Backend::new(instance)).unwrap(),
            instance,
            revision: 0,
            generation: 0,
        }
    }
    fn call(
        &mut self,
        action: impl FnOnce(&mut Backend, &mut Context) -> Result<Reply, String> + Send + 'static,
    ) -> Result<Reply, String> {
        self.generation += 1;
        self.worker.submit(
            Ticket {
                instance: self.instance,
                revision: self.revision,
                generation: self.generation,
            },
            action,
        )?;
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(event) = self.worker.poll() {
                return match event.outcome {
                    Outcome::Complete(value) => Ok(value),
                    Outcome::Cancelled => Err("Cancelled".into()),
                    Outcome::Failed(e) => Err(e),
                };
            }
            if Instant::now() > until {
                return Err("Synthetic backend fixture deadline exceeded.".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn file(&mut self, path: PathBuf, name: &str) -> FileId {
        let name = name.to_owned();
        match self
            .call(move |backend, ctx| {
                backend
                    .accept_file(
                        ExplicitSelection::from_native_selection(path).map_err(message)?,
                        name,
                        ctx,
                    )
                    .map(|r| Reply::Rows(vec![r]))
            })
            .unwrap()
        {
            Reply::Rows(rows) => rows[0].id,
            _ => panic!("Expected selected row"),
        }
    }
    fn run(&mut self, operation: Operation) -> Result<ResultSet, String> {
        match self.call(move |backend, ctx| backend.run(operation, None, ctx).map(Reply::Result))? {
            Reply::Result(value) => Ok(value),
            _ => Err("Expected result".into()),
        }
    }
}
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let root = std::env::var_os("POLYMATH_BACKEND_TEST_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .canonicalize()
            .unwrap();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!("pm-backend-{}-{id}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn oracle(folder: &Path, mode: &str) {
    let status = std::process::Command::new("python3")
        .arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src/utilities_files/independent_exports.py"),
        )
        .arg(folder)
        .arg(mode)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn hash_compare_and_reports_preserve_sources_and_independent_bytes() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("alpha.bin"), b"abc").unwrap();
    let mut h = Harness::new(10);
    let id = h.file(dir.0.join("alpha.bin"), "alpha.bin");
    let ResultSet::Hashes(rows) = h.run(Operation::HashFiles { files: vec![id] }).unwrap() else {
        panic!()
    };
    assert_eq!(
        rows[0].result.as_ref().unwrap().digests["sha256"].hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let output = dir.0.join("SHA256SUMS");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.export(Export::Checksums, d, c).map(Reply::Result)
    })
    .unwrap();
    let ResultSet::Compare(result) = h.run(Operation::Compare { a: id, b: id }).unwrap() else {
        panic!()
    };
    assert!(result.equal);
    assert_eq!(result.differing_bytes, 0);
    assert_eq!(result.size_a, 3);
    let output = dir.0.join("compare.json");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.export(Export::CompareReport, d, c).map(Reply::Result)
    })
    .unwrap();
    h.run(Operation::Metadata { files: vec![id] }).unwrap();
    let output = dir.0.join("metadata.json");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.export(Export::MetadataReport, d, c).map(Reply::Result)
    })
    .unwrap();
    oracle(&dir.0, "reports");
}

#[test]
fn text_hmac_hex_window_search_inspector_and_dump_are_real() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("bytes.bin"), [0, 1, 0, 1, 255]).unwrap();
    let mut h = Harness::new(11);
    let id = h.file(dir.0.join("bytes.bin"), "bytes.bin");
    let ResultSet::TextHash(hash) = h
        .run(Operation::HashText {
            text: "The quick brown fox jumps over the lazy dog".into(),
            key: Some("key".into()),
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(
        hash.digests["sha256"].hex,
        "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    );
    let ResultSet::Hex(result) = h
        .run(Operation::HexOpen {
            file: id,
            offset: 1,
            length: 3,
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(result.window.bytes, [1, 0, 1]);
    let ResultSet::Hex(result) = h
        .run(Operation::HexSearch {
            file: id,
            query: "00 01".into(),
            mode: model::SearchMode::Hex,
            start: 0,
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(result.search.unwrap().offsets, [0, 2]);
    let ResultSet::Hex(result) = h
        .run(Operation::HexInspect {
            file: id,
            offset: 4,
        })
        .unwrap()
    else {
        panic!()
    };
    assert!(
        result
            .inspector
            .iter()
            .any(|f| f.label == "Unsigned 8-bit" && f.exact == "255")
    );
    let output = dir.0.join("bytes.hex.txt");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.export(
            Export::HexDump {
                file: id,
                start: 0,
                end: 5,
                width: 8,
            },
            d,
            c,
        )
        .map(Reply::Result)
    })
    .unwrap();
    oracle(&dir.0, "hex");
}

#[test]
fn folders_create_extract_and_repack_preserve_independent_zip_bytes() {
    let dir = Scratch::new();
    std::fs::create_dir_all(dir.0.join("source/empty")).unwrap();
    std::fs::write(dir.0.join("source/a.txt"), b"hello\0world").unwrap();
    let mut h = Harness::new(12);
    let source = dir.0.join("source");
    let Reply::Rows(rows) = h
        .call(move |b, c| {
            b.accept_folder(
                ExplicitSelection::from_native_selection(source).map_err(message)?,
                "source".into(),
                c,
            )
            .map(Reply::Rows)
        })
        .unwrap()
    else {
        panic!()
    };
    let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
    let ResultSet::Metadata(result) = h.run(Operation::Metadata { files: ids.clone() }).unwrap()
    else {
        panic!()
    };
    assert_eq!(result.summary.total_bytes, 11);
    assert_eq!(result.empty_directories, 1);
    let output = dir.0.join("created.zip");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.run(
            Operation::CreateZip {
                files: ids,
                name: "created".into(),
                level: 6,
            },
            Some(d),
            c,
        )
        .map(Reply::Result)
    })
    .unwrap();
    let zip = h.file(dir.0.join("created.zip"), "created.zip");
    let ResultSet::Archive(entries) = h.run(Operation::ArchiveOpen { file: zip }).unwrap() else {
        panic!()
    };
    let indices: Vec<_> = entries.iter().map(|e| e.index).collect();
    let extract = indices.clone();
    let output = dir.0.join("extracted");
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.run(
            Operation::Extract {
                file: zip,
                members: extract,
                output: model::ExtractionOutput::Folder,
                budget: 1024,
            },
            Some(d),
            c,
        )
        .map(Reply::Result)
    })
    .unwrap();
    let output = dir.0.join("selected.zip");
    let one = entries.iter().find(|e| !e.directory).unwrap().index;
    h.call(move |b, c| {
        let d = b.authorize_native_destination(output)?;
        b.run(
            Operation::Extract {
                file: zip,
                members: vec![one],
                output: model::ExtractionOutput::Zip,
                budget: 1024,
            },
            Some(d),
            c,
        )
        .map(Reply::Result)
    })
    .unwrap();
    oracle(&dir.0, "zip");
}

#[test]
fn sessions_stale_reports_and_source_changes_fail_without_overwriting() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("source"), b"abc").unwrap();
    std::fs::write(dir.0.join("existing"), b"keep").unwrap();
    let mut h = Harness::new(13);
    let id = h.file(dir.0.join("source"), "source");
    let mut other = Harness::new(14);
    assert!(other.run(Operation::Compare { a: id, b: id }).is_err());
    h.run(Operation::HashFiles { files: vec![id] }).unwrap();
    h.revision += 1;
    let output = dir.0.join("stale");
    assert!(
        h.call(move |b, c| {
            let d = b.authorize_native_destination(output)?;
            b.export(Export::Checksums, d, c).map(Reply::Result)
        })
        .is_err()
    );
    assert!(!dir.0.join("stale").exists());
    h.run(Operation::HashFiles { files: vec![id] }).unwrap();
    let output = dir.0.join("existing");
    assert!(
        h.call(move |b, c| {
            let d = b.authorize_native_destination(output)?;
            b.export(Export::Checksums, d, c).map(Reply::Result)
        })
        .is_err()
    );
    assert_eq!(std::fs::read(dir.0.join("existing")).unwrap(), b"keep");
    std::fs::write(dir.0.join("source"), b"changed").unwrap();
    assert!(h.run(Operation::Compare { a: id, b: id }).is_err());
    assert!(
        !std::fs::read_dir(&dir.0).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".stage"))
    );
}

#[test]
fn cancelled_work_cannot_admit_authority_or_publish_an_output() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("file"), b"data").unwrap();
    let path = dir.0.join("file");
    let mut h = Harness::new(15);
    assert!(
        h.call(move |b, c| {
            c.gate().request_cancel().map_err(message)?;
            b.accept_file(
                ExplicitSelection::from_native_selection(path).map_err(message)?,
                "file".into(),
                c,
            )
            .map(|r| Reply::Rows(vec![r]))
        })
        .is_err()
    );
    let Reply::Count(count) = h
        .call(|b, _| Ok(Reply::Count(b.authority_handle_count())))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 0);
    let id = h.file(dir.0.join("file"), "file");
    h.run(Operation::HashFiles { files: vec![id] }).unwrap();
    let output = dir.0.join("cancelled");
    assert!(
        h.call(move |b, c| {
            let d = b.authorize_native_destination(output)?;
            c.gate().request_cancel().map_err(message)?;
            b.export(Export::Checksums, d, c).map(Reply::Result)
        })
        .is_err()
    );
    assert!(!dir.0.join("cancelled").exists());
    h.call(|b, c| b.clear(c).map(|_| Reply::Unit)).unwrap();
    let Reply::Count(count) = h
        .call(|b, _| Ok(Reply::Count(b.authority_handle_count())))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 0);
}

#[test]
fn partial_folder_selection_is_visible_and_not_silently_archived() {
    let dir = Scratch::new();
    std::fs::create_dir(dir.0.join("folder")).unwrap();
    std::fs::write(dir.0.join("folder/a"), b"a").unwrap();
    symlink("a", dir.0.join("folder/link")).unwrap();
    let mut h = Harness::new(16);
    let source = dir.0.join("folder");
    let Reply::Rows(rows) = h
        .call(move |b, c| {
            b.accept_folder(
                ExplicitSelection::from_native_selection(source).map_err(message)?,
                "folder".into(),
                c,
            )
            .map(Reply::Rows)
        })
        .unwrap()
    else {
        panic!()
    };
    assert!(rows.iter().any(|r| r.issue.is_some()));
    let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
    let ResultSet::Metadata(report) = h.run(Operation::Metadata { files: ids.clone() }).unwrap()
    else {
        panic!()
    };
    assert_eq!(report.skipped, 1);
    let output = dir.0.join("partial.zip");
    assert!(
        h.call(move |b, c| {
            let d = b.authorize_native_destination(output)?;
            b.run(
                Operation::CreateZip {
                    files: ids,
                    name: "partial".into(),
                    level: 6,
                },
                Some(d),
                c,
            )
            .map(Reply::Result)
        })
        .is_err()
    );
    assert!(!dir.0.join("partial.zip").exists());
}

#[test]
fn same_revision_hash_retry_merges_results_and_noop_prune_preserves_export() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("a"), b"abc").unwrap();
    std::fs::write(dir.0.join("b"), b"def").unwrap();
    let mut h = Harness::new(17);
    let a = h.file(dir.0.join("a"), "a");
    let b = h.file(dir.0.join("b"), "b");
    h.run(Operation::HashFiles { files: vec![a] }).unwrap();
    let ResultSet::Hashes(rows) = h.run(Operation::HashFiles { files: vec![b] }).unwrap() else {
        panic!()
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().map(|r| r.file).collect::<Vec<_>>(), vec![a, b]);
    assert!(rows.iter().all(|r| r.result.is_ok()));
    let output = dir.0.join("retry-sums");
    h.call(move |backend, ctx| {
        backend.prune_authority(&BTreeSet::from([a, b]));
        let destination = backend.authorize_native_destination(output)?;
        backend
            .export(Export::Checksums, destination, ctx)
            .map(Reply::Result)
    })
    .unwrap();
    oracle(&dir.0, "retry");
}

#[test]
fn filtering_checks_exact_source_and_pruning_keeps_root_until_last_child() {
    let dir = Scratch::new();
    std::fs::create_dir(dir.0.join("root")).unwrap();
    std::fs::write(dir.0.join("root/a.txt"), b"a").unwrap();
    let mut h = Harness::new(18);
    let source = dir.0.join("root");
    let Reply::Rows(rows) = h
        .call(move |b, c| {
            b.accept_folder(
                ExplicitSelection::from_native_selection(source).map_err(message)?,
                "root".into(),
                c,
            )
            .map(Reply::Rows)
        })
        .unwrap()
    else {
        panic!()
    };
    let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
    let child = rows.iter().find(|r| !r.directory).unwrap().id;
    h.run(Operation::Metadata { files: ids }).unwrap();
    let source = Ticket {
        instance: h.instance,
        revision: h.revision,
        generation: h.generation,
    };
    let request = model::FilterRequest {
        source,
        generation: 1,
        kind: model::FilterKind::Metadata(model::SummaryMode::Largest),
        query: "a.txt".into(),
    };
    let Reply::Indices(indices) = h
        .call(move |b, c| b.filter(request, c).map(Reply::Indices))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(indices, [0]);
    let request = model::FilterRequest {
        source: Ticket {
            generation: source.generation + 1,
            ..source
        },
        generation: 2,
        kind: model::FilterKind::Metadata(model::SummaryMode::Largest),
        query: "a".into(),
    };
    assert!(
        h.call(move |b, c| b.filter(request, c).map(Reply::Indices))
            .is_err()
    );
    let Reply::Count(count) = h
        .call(move |b, _| {
            b.prune_authority(&BTreeSet::from([child]));
            Ok(Reply::Count(b.authority_handle_count()))
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 1);
    let Reply::Count(count) = h
        .call(|b, _| {
            b.prune_authority(&BTreeSet::new());
            Ok(Reply::Count(b.authority_handle_count()))
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(count, 0);
}

#[test]
fn checksum_export_includes_only_successful_rows_and_reports_failures() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("good"), b"abc").unwrap();
    std::fs::write(dir.0.join("changed"), b"before").unwrap();
    let mut h = Harness::new(19);
    let good = h.file(dir.0.join("good"), "good");
    let changed = h.file(dir.0.join("changed"), "changed");
    std::fs::write(dir.0.join("changed"), b"after").unwrap();
    let ResultSet::Hashes(rows) = h
        .run(Operation::HashFiles {
            files: vec![good, changed],
        })
        .unwrap()
    else {
        panic!()
    };
    assert!(rows[0].result.is_ok());
    assert!(rows[1].result.is_err());
    let output = dir.0.join("partial-sums");
    let Reply::Result(ResultSet::Published(receipt)) = h
        .call(move |b, c| {
            let destination = b.authorize_native_destination(output)?;
            b.export(Export::Checksums, destination, c)
                .map(Reply::Result)
        })
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(receipt.complete, 1);
    assert_eq!(receipt.failed, 1);
    oracle(&dir.0, "partial");
    h.revision += 1;
    h.run(Operation::HashFiles {
        files: vec![changed],
    })
    .unwrap();
    let output = dir.0.join("no-success");
    assert!(
        h.call(move |b, c| {
            let destination = b.authorize_native_destination(output)?;
            b.export(Export::Checksums, destination, c)
                .map(Reply::Result)
        })
        .err()
        .unwrap()
        .contains("No completed")
    );
    assert!(!dir.0.join("no-success").exists());
}

#[test]
fn copy_snapshot_requires_exact_current_ticket_and_unchanged_successful_sources() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("a"), b"abc").unwrap();
    let mut h = Harness::new(20);
    let id = h.file(dir.0.join("a"), "a");
    h.run(Operation::HashFiles { files: vec![id] }).unwrap();
    let source = Ticket {
        instance: h.instance,
        revision: h.revision,
        generation: h.generation,
    };
    h.call(move |b, c| {
        b.validate_snapshot(Some(source), c)?;
        Ok(Reply::Unit)
    })
    .unwrap();
    assert!(
        h.call(move |b, c| {
            b.validate_snapshot(None, c)?;
            Ok(Reply::Unit)
        })
        .is_err()
    );
    let stale = Ticket {
        generation: source.generation + 1,
        ..source
    };
    assert!(
        h.call(move |b, c| {
            b.validate_snapshot(Some(stale), c)?;
            Ok(Reply::Unit)
        })
        .is_err()
    );
    // Editing the other mode changes global revision, not the retained dataset.
    h.revision += 1;
    h.call(move |b, c| {
        b.validate_snapshot(Some(source), c)?;
        Ok(Reply::Unit)
    })
    .unwrap();
    let output = dir.0.join("retained-sums");
    h.call(move |b, c| {
        let destination = b.authorize_native_destination(output)?;
        b.export_snapshot(Export::Checksums, Some(source), destination, c)
            .map(Reply::Result)
    })
    .unwrap();
    assert_eq!(
        std::fs::read(dir.0.join("retained-sums")).unwrap(),
        b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a\n"
    );
    let output = dir.0.join("fake-sums");
    assert!(
        h.call(move |b, c| {
            let destination = b.authorize_native_destination(output)?;
            b.export_snapshot(Export::Checksums, Some(stale), destination, c)
                .map(Reply::Result)
        })
        .is_err()
    );
    assert!(!dir.0.join("fake-sums").exists());
    h.revision -= 1;
    std::fs::write(dir.0.join("a"), b"changed").unwrap();
    assert!(
        h.call(move |b, c| {
            b.validate_snapshot(Some(source), c)?;
            Ok(Reply::Unit)
        })
        .is_err()
    );
    h.run(Operation::HashText {
        text: "abc".into(),
        key: None,
    })
    .unwrap();
    let source = Ticket {
        instance: h.instance,
        revision: h.revision,
        generation: h.generation,
    };
    h.call(move |b, c| {
        b.validate_snapshot(Some(source), c)?;
        Ok(Reply::Unit)
    })
    .unwrap();
}

#[test]
fn partial_failed_admission_preserves_prior_snapshot_after_pruning_new_authority() {
    let dir = Scratch::new();
    std::fs::write(dir.0.join("old"), b"abc").unwrap();
    std::fs::write(dir.0.join("new"), b"def").unwrap();
    let mut h = Harness::new(21);
    let old = h.file(dir.0.join("old"), "old");
    h.run(Operation::HashFiles { files: vec![old] }).unwrap();
    let source = Ticket {
        instance: h.instance,
        revision: h.revision,
        generation: h.generation,
    };
    let new = dir.0.join("new");
    let missing = dir.0.join("missing");
    assert!(
        h.call(move |b, c| {
            b.accept_file(
                ExplicitSelection::from_native_selection(new).map_err(message)?,
                "new".into(),
                c,
            )?;
            b.accept_file(
                ExplicitSelection::from_native_selection(missing).map_err(message)?,
                "missing".into(),
                c,
            )?;
            Ok(Reply::Unit)
        })
        .is_err()
    );
    let output = dir.0.join("preserved-sums");
    h.call(move |b, c| {
        b.prune_authority(&BTreeSet::from([old]));
        assert_eq!(b.authority_handle_count(), 2);
        b.validate_snapshot(Some(source), c)?;
        let destination = b.authorize_native_destination(output)?;
        b.export_snapshot(Export::Checksums, Some(source), destination, c)
            .map(Reply::Result)
    })
    .unwrap();
    assert_eq!(
        std::fs::read(dir.0.join("preserved-sums")).unwrap(),
        b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  old\n"
    );
}
