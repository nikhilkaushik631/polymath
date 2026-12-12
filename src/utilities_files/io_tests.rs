use super::*;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let parent = std::env::var_os("POLYMATH_HOST_TEST_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/private/tmp"))
            .canonicalize()
            .unwrap();
        // Short private synthetic paths keep AF_UNIX socket fixtures within
        // macOS SUN_LEN even when the app's TMPDIR is a long per-user path.
        let mut random = [0u8; 8];
        getrandom::fill(&mut random).unwrap();
        let name = format!("pmio-{:016x}", u64::from_ne_bytes(random));
        let path = parent.join(name);
        std::fs::create_dir(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
    fn pick(&self, name: &str) -> ExplicitSelection {
        ExplicitSelection::from_native_selection(self.0.join(name)).unwrap()
    }
    fn save(&self, name: &str) -> OutputAuthorization {
        OutputAuthorization::from_native_save(self.0.join(name), &[]).unwrap()
    }
    fn names(&self) -> Vec<OsString> {
        std::fs::read_dir(&self.0)
            .unwrap()
            .map(|v| v.unwrap().file_name())
            .collect()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn parts(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

#[test]
fn selected_regular_file_reads_exact_bytes_and_rejects_mutation() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("input"), b"abc\0def").unwrap();
    let mut selected = scratch.pick("input").open_file().unwrap();
    let bytes = selected
        .with_validated(|file, size| {
            assert_eq!(size, 7);
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            Ok(bytes)
        })
        .unwrap();
    assert_eq!(bytes, b"abc\0def");
    std::fs::write(scratch.0.join("input"), b"different").unwrap();
    assert!(selected.validate().is_err());
}

#[test]
fn rejects_selected_links_parent_links_fifo_socket_and_directory() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("regular"), b"data").unwrap();
    symlink("regular", scratch.0.join("link")).unwrap();
    assert!(scratch.pick("link").open_file().is_err());
    std::fs::create_dir(scratch.0.join("folder")).unwrap();
    std::fs::write(scratch.0.join("folder/file"), b"private").unwrap();
    symlink("folder", scratch.0.join("parent-link")).unwrap();
    assert!(scratch.pick("parent-link/file").open_file().is_err());
    assert!(scratch.pick("folder").open_file().is_err());
    // rustix mkfifoat is not exposed on macOS; fixture creation only uses the
    // system utility with literal arguments (no shell and no user paths).
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .args(["-m", "600"])
            .arg(scratch.0.join("pipe"))
            .status()
            .unwrap()
            .success()
    );
    assert!(scratch.pick("pipe").open_file().is_err());
    let _socket = std::os::unix::net::UnixListener::bind(scratch.0.join("socket")).unwrap();
    assert!(scratch.pick("socket").open_file().is_err());
}

#[test]
fn retained_parent_does_not_follow_a_replacement_ancestor() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("selected")).unwrap();
    std::fs::create_dir(scratch.0.join("outside")).unwrap();
    std::fs::write(scratch.0.join("selected/file"), b"authorized").unwrap();
    std::fs::write(scratch.0.join("outside/file"), b"outside").unwrap();
    let mut selected = scratch.pick("selected/file").open_file().unwrap();
    std::fs::rename(scratch.0.join("selected"), scratch.0.join("moved")).unwrap();
    symlink("outside", scratch.0.join("selected")).unwrap();
    let bytes = selected
        .with_validated(|file, _| {
            let mut value = Vec::new();
            file.read_to_end(&mut value)?;
            Ok(value)
        })
        .unwrap();
    assert_eq!(bytes, b"authorized");
}

#[test]
fn replacing_selected_leaf_invalidates_even_when_old_handle_survives() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("file"), b"original").unwrap();
    let selected = scratch.pick("file").open_file().unwrap();
    std::fs::rename(scratch.0.join("file"), scratch.0.join("old")).unwrap();
    std::fs::write(scratch.0.join("file"), b"original").unwrap();
    assert!(selected.validate().is_err());
}

#[test]
fn metadata_traversal_is_bounded_skips_links_and_preserves_raw_names() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("root")).unwrap();
    std::fs::create_dir(scratch.0.join("root/nested")).unwrap();
    std::fs::write(scratch.0.join("root/nested/file"), b"abc").unwrap();
    symlink("..", scratch.0.join("root/nested/loop")).unwrap();
    let raw_a = OsString::from_vec(vec![b'a', 0xff]);
    let raw_b = OsString::from_vec(vec![b'a', 0xfe]);
    // APFS rejects these bytes with EILSEQ. Test raw identity independently,
    // then exercise actual traversal with two valid native Unicode names.
    assert_eq!(raw_a.to_string_lossy(), raw_b.to_string_lossy());
    let mut raw_keys = BTreeMap::new();
    raw_keys.insert(vec![raw_a], 1);
    raw_keys.insert(vec![raw_b], 2);
    assert_eq!(raw_keys.len(), 2);
    let native_a = OsString::from("alpha-α");
    let native_b = OsString::from("alpha-β");
    std::fs::write(scratch.0.join("root").join(&native_a), []).unwrap();
    std::fs::write(scratch.0.join("root").join(&native_b), []).unwrap();
    let root = scratch.pick("root").open_directory().unwrap();
    let report = root.scan(Limits::default(), &JobControl::new(1)).unwrap();
    assert_eq!(report.examined, 5);
    assert_eq!(report.entries.len(), 4);
    assert_eq!(report.skipped.len(), 1);
    assert!(!report.complete());
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.components == [native_a.clone()])
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.components == [native_b.clone()])
    );
    let file = report
        .entries
        .iter()
        .find(|entry| entry.components == parts(&["nested", "file"]))
        .unwrap();
    let mut handle = root.reopen(file).unwrap();
    assert_eq!(
        handle
            .with_validated(|f, _| {
                let mut bytes = Vec::new();
                f.read_to_end(&mut bytes)?;
                Ok(bytes)
            })
            .unwrap(),
        b"abc"
    );
    assert!(
        root.scan(
            Limits {
                entries: 2,
                ..Limits::default()
            },
            &JobControl::new(2)
        )
        .is_err()
    );
    assert!(
        root.scan(
            Limits {
                metadata_bytes: 128,
                ..Limits::default()
            },
            &JobControl::new(3)
        )
        .is_err()
    );
    assert!(
        root.scan(
            Limits {
                depth: 0,
                ..Limits::default()
            },
            &JobControl::new(4)
        )
        .is_err()
    );
}

#[test]
fn descendant_reopen_rejects_link_replacement_and_sparse_offsets_have_no_file_cap() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("root")).unwrap();
    let file = File::create(scratch.0.join("root/large")).unwrap();
    file.set_len(5 * 1024 * 1024 * 1024 + 17).unwrap();
    assert!(file.metadata().unwrap().blocks() * 512 < 1024 * 1024);
    drop(file);
    let root = scratch.pick("root").open_directory().unwrap();
    let report = root.scan(Limits::default(), &JobControl::new(1)).unwrap();
    let mut selected = root.reopen(&report.entries[0]).unwrap();
    let value = selected
        .with_validated(|file, length| {
            assert_eq!(length, 5 * 1024 * 1024 * 1024 + 17);
            file.seek(SeekFrom::Start(length - 1))?;
            let mut byte = [1u8];
            file.read_exact(&mut byte)?;
            Ok(byte)
        })
        .unwrap();
    assert_eq!(value, [0]);
    std::fs::remove_file(scratch.0.join("root/large")).unwrap();
    symlink("../outside", scratch.0.join("root/large")).unwrap();
    assert!(root.reopen(&report.entries[0]).is_err());
}

#[test]
fn publication_gate_has_one_irreversible_commit_point_and_coalesced_progress() {
    let gate = PublicationGate::new(1);
    for processed in 0..1000 {
        gate.progress(Progress {
            processed,
            total: Some(1000),
        })
        .unwrap();
    }
    assert_eq!(gate.take_progress().unwrap().unwrap().processed, 999);
    assert!(gate.take_progress().unwrap().is_none());
    gate.begin_commit().unwrap();
    assert!(!gate.request_cancel().unwrap());
    assert!(!gate.is_cancelled());
    assert!(!gate.supersede(2).unwrap());
    gate.mark_published().unwrap();
    gate.mark_failed().unwrap();
    assert_eq!(gate.phase().unwrap(), Phase::Published);
    let cancelled = PublicationGate::new(1);
    assert!(cancelled.request_cancel().unwrap());
    assert!(cancelled.begin_commit().is_err());
    let stale = PublicationGate::new(1);
    assert!(stale.supersede(2).unwrap());
    assert!(stale.check().is_err());
}

#[test]
fn stage_file_publishes_exact_bytes_and_never_replaces_an_existing_name() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut stage = StageFile::create(scratch.save("output"), &gate).unwrap();
    stage.writer().write_all(b"complete\0bytes").unwrap();
    stage.publish(&gate, || Ok(())).unwrap();
    assert_eq!(
        std::fs::read(scratch.0.join("output")).unwrap(),
        b"complete\0bytes"
    );
    assert_eq!(scratch.names(), [OsString::from("output")]);
    let other = PublicationGate::new(2);
    let mut stage = StageFile::create(scratch.save("output"), &other).unwrap();
    stage.writer().write_all(b"replacement").unwrap();
    assert!(stage.publish(&other, || Ok(())).is_err());
    assert_eq!(other.phase().unwrap(), Phase::Failed);
    assert_eq!(
        std::fs::read(scratch.0.join("output")).unwrap(),
        b"complete\0bytes"
    );
    assert_eq!(scratch.names(), [OsString::from("output")]);
}

#[test]
fn cancel_and_source_validation_failure_clean_only_the_stage() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("existing"), b"preserve").unwrap();
    let gate = PublicationGate::new(1);
    let mut stage = StageFile::create(scratch.save("new"), &gate).unwrap();
    stage.writer().write_all(b"partial").unwrap();
    gate.request_cancel().unwrap();
    assert!(stage.publish(&gate, || Ok(())).is_err());
    let gate = PublicationGate::new(2);
    let stage = StageFile::create(scratch.save("new"), &gate).unwrap();
    assert!(stage.publish(&gate, || Err(changed())).is_err());
    assert_eq!(scratch.names(), [OsString::from("existing")]);
    assert_eq!(
        std::fs::read(scratch.0.join("existing")).unwrap(),
        b"preserve"
    );
}

#[test]
fn destination_parent_handle_is_retained_and_output_inside_input_is_rejected() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.0.join("source")).unwrap();
    let source = scratch.pick("source").open_directory().unwrap();
    assert!(
        OutputAuthorization::from_native_save(scratch.0.join("source/new"), &[&source]).is_err()
    );
    std::fs::create_dir(scratch.0.join("destination")).unwrap();
    std::fs::create_dir(scratch.0.join("outside")).unwrap();
    let authorization = scratch.save("destination/new");
    std::fs::rename(scratch.0.join("destination"), scratch.0.join("moved")).unwrap();
    symlink("outside", scratch.0.join("destination")).unwrap();
    let gate = PublicationGate::new(1);
    let mut stage = StageFile::create(authorization, &gate).unwrap();
    stage.writer().write_all(b"selected parent").unwrap();
    stage.publish(&gate, || Ok(())).unwrap();
    assert_eq!(
        std::fs::read(scratch.0.join("moved/new")).unwrap(),
        b"selected parent"
    );
    assert!(!scratch.0.join("outside/new").exists());
}

#[test]
fn staged_tree_reserves_all_names_and_publishes_only_after_writing() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut tree = StageTree::create(scratch.save("output"), &gate).unwrap();
    tree.reserve_directory(&parts(&["dir"]), &gate).unwrap();
    tree.reserve_directory(&parts(&["empty"]), &gate).unwrap();
    let member = tree.reserve_file(&parts(&["dir", "file"]), &gate).unwrap();
    assert!(tree.reserve_file(&parts(&["dir"]), &gate).is_err());
    assert!(tree.reserve_file(&parts(&["dir", "file"]), &gate).is_err());
    assert!(tree.reserve_file(&parts(&["..", "escape"]), &gate).is_err());
    assert!(tree.write_member(member, &gate, |_| Ok(())).is_err());
    tree.seal_manifest(&gate).unwrap();
    assert!(tree.reserve_file(&parts(&["late"]), &gate).is_err());
    tree.write_member(member, &gate, |file| file.write_all(b"verified bytes"))
        .unwrap();
    assert!(tree.write_member(member, &gate, |_| Ok(())).is_err());
    tree.publish(&gate, || Ok(())).unwrap();
    assert_eq!(
        std::fs::read(scratch.0.join("output/dir/file")).unwrap(),
        b"verified bytes"
    );
    assert!(scratch.0.join("output/empty").is_dir());
    assert_eq!(scratch.names(), [OsString::from("output")]);
}

#[test]
fn unfinished_or_cancelled_tree_does_not_publish_and_existing_tree_survives() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut tree = StageTree::create(scratch.save("unfinished"), &gate).unwrap();
    tree.reserve_file(&parts(&["file"]), &gate).unwrap();
    tree.seal_manifest(&gate).unwrap();
    assert!(tree.publish(&gate, || Ok(())).is_err());
    assert!(scratch.names().is_empty());
    let gate = PublicationGate::new(2);
    let mut tree = StageTree::create(scratch.save("cancelled"), &gate).unwrap();
    tree.reserve_directory(&parts(&["dir"]), &gate).unwrap();
    tree.reserve_file(&parts(&["dir", "file"]), &gate).unwrap();
    gate.request_cancel().unwrap();
    tree.abort().unwrap();
    assert!(scratch.names().is_empty());
    std::fs::create_dir(scratch.0.join("existing")).unwrap();
    std::fs::write(scratch.0.join("existing/keep"), b"keep").unwrap();
    let gate = PublicationGate::new(3);
    let mut tree = StageTree::create(scratch.save("existing"), &gate).unwrap();
    tree.seal_manifest(&gate).unwrap();
    assert!(tree.publish(&gate, || Ok(())).is_err());
    assert_eq!(
        std::fs::read(scratch.0.join("existing/keep")).unwrap(),
        b"keep"
    );
}

#[test]
fn cleanup_does_not_delete_a_replacement_stage_entry() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut tree = StageTree::create(scratch.save("new"), &gate).unwrap();
    tree.reserve_file(&parts(&["file"]), &gate).unwrap();
    let private = scratch.0.join(&tree.name);
    std::fs::rename(private.join("file"), private.join("original")).unwrap();
    std::fs::write(private.join("file"), b"unrelated replacement").unwrap();
    assert!(tree.abort().is_err());
    assert_eq!(
        std::fs::read(private.join("file")).unwrap(),
        b"unrelated replacement"
    );
    assert!(!scratch.0.join("new").exists());
}

#[test]
fn tree_member_token_cannot_be_used_in_another_stage() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut a = StageTree::create(scratch.save("a"), &gate).unwrap();
    let mut b = StageTree::create(scratch.save("b"), &gate).unwrap();
    let token = a.reserve_file(&parts(&["file"]), &gate).unwrap();
    b.reserve_file(&parts(&["file"]), &gate).unwrap();
    b.seal_manifest(&gate).unwrap();
    assert!(b.write_member(token, &gate, |_| Ok(())).is_err());
    a.abort().unwrap();
    b.abort().unwrap();
    assert!(scratch.names().is_empty());
}

#[test]
fn unexpected_stage_entry_prevents_publication_and_is_not_deleted() {
    let scratch = Scratch::new();
    let gate = PublicationGate::new(1);
    let mut tree = StageTree::create(scratch.save("new"), &gate).unwrap();
    let private = scratch.0.join(&tree.name);
    tree.seal_manifest(&gate).unwrap();
    std::fs::write(private.join("unrelated"), b"preserve").unwrap();
    assert!(tree.publish(&gate, || Ok(())).is_err());
    assert_eq!(
        std::fs::read(private.join("unrelated")).unwrap(),
        b"preserve"
    );
    assert!(!scratch.0.join("new").exists());
}

#[test]
fn independent_cursors_interleave_without_changing_shared_file_offset() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("input"), b"abcdefgh").unwrap();
    let selected = scratch.pick("input").open_file().unwrap();
    selected
        .with_validated_ref(|file, length| {
            assert_eq!(length, 8);
            let mut shared = file;
            shared.seek(SeekFrom::Start(5))?;
            let mut left = FileCursor::new(file);
            let mut right = FileCursor::new(file);
            let mut two = [0u8; 2];
            left.read_exact(&mut two)?;
            assert_eq!(&two, b"ab");
            right.seek(SeekFrom::Start(4))?;
            right.read_exact(&mut two)?;
            assert_eq!(&two, b"ef");
            left.read_exact(&mut two)?;
            assert_eq!(&two, b"cd");
            assert_eq!(left.position(), 4);
            assert_eq!(right.position(), 6);
            assert_eq!(shared.stream_position()?, 5);
            right.seek(SeekFrom::End(-1))?;
            let mut last = [0u8];
            right.read_exact(&mut last)?;
            assert_eq!(&last, b"h");
            assert_eq!(left.stream_position()?, 4);
            Ok(())
        })
        .unwrap();
}

#[test]
fn same_selected_handle_can_be_both_compare_operands() {
    let scratch = Scratch::new();
    std::fs::write(scratch.0.join("input"), b"abcdefgh").unwrap();
    let selected = scratch.pick("input").open_file().unwrap();
    selected
        .with_validated_ref(|left_file, left_size| {
            selected.with_validated_ref(|right_file, right_size| {
                assert_eq!(left_size, right_size);
                let mut left = FileCursor::new(left_file);
                let mut right = FileCursor::new(right_file);
                let mut compared = 0;
                loop {
                    let mut a = [0u8; 3];
                    let mut b = [0u8; 3];
                    let n = left.read(&mut a)?;
                    let m = right.read(&mut b)?;
                    assert_eq!(n, m);
                    assert_eq!(&a[..n], &b[..m]);
                    if n == 0 {
                        break;
                    }
                    compared += n;
                }
                assert_eq!(compared, 8);
                assert_eq!(left.position(), 8);
                assert_eq!(right.position(), 8);
                Ok(())
            })
        })
        .unwrap();
}

#[test]
fn independent_cursor_sparse_seek_and_overflow_are_exact() {
    let scratch = Scratch::new();
    let file = File::create(scratch.0.join("large")).unwrap();
    let offset = 4 * 1024 * 1024 * 1024 + 7;
    file.set_len(offset + 3).unwrap();
    assert_eq!(file.write_at(b"XYZ", offset).unwrap(), 3);
    assert!(file.metadata().unwrap().blocks() * 512 < 1024 * 1024);
    drop(file);
    let selected = scratch.pick("large").open_file().unwrap();
    selected
        .with_validated_ref(|file, length| {
            assert_eq!(length, offset + 3);
            let mut high = FileCursor::new(file);
            let mut low = FileCursor::new(file);
            high.seek(SeekFrom::Start(offset))?;
            let mut marker = [0u8; 3];
            high.read_exact(&mut marker)?;
            assert_eq!(&marker, b"XYZ");
            let mut zero = [1u8];
            low.read_exact(&mut zero)?;
            assert_eq!(zero, [0]);
            assert_eq!(high.position(), offset + 3);
            assert_eq!(low.position(), 1);
            assert!(low.seek(SeekFrom::Current(-2)).is_err());
            assert_eq!(low.position(), 1);
            high.seek(SeekFrom::Start(u64::MAX))?;
            assert!(high.seek(SeekFrom::Current(1)).is_err());
            assert_eq!(high.position(), u64::MAX);
            assert!(high.read(&mut zero).is_err());
            assert_eq!(high.read(&mut [])?, 0);
            assert_eq!(high.position(), u64::MAX);
            Ok(())
        })
        .unwrap();
}

#[test]
fn immutable_validation_rejects_changed_source_after_reading() {
    let scratch = Scratch::new();
    let path = scratch.0.join("input");
    std::fs::write(&path, b"initial").unwrap();
    let selected = scratch.pick("input").open_file().unwrap();
    assert!(
        selected
            .with_validated_ref(|file, _| {
                let mut reader = FileCursor::new(file);
                let mut byte = [0u8];
                reader.read_exact(&mut byte)?;
                std::fs::write(&path, b"changed-length")?;
                Ok(byte)
            })
            .is_err()
    );
}

#[test]
fn nested_directory_mutation_is_detected_even_with_stable_root_metadata() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.0.join("root/nested")).unwrap();
    let root = scratch.pick("root").open_directory().unwrap();
    let report = root.scan(Limits::default(), &JobControl::new(1)).unwrap();
    let nested = report
        .entries
        .iter()
        .find(|e| e.components == parts(&["nested"]))
        .unwrap();
    root.validate_entry(nested).unwrap();
    std::fs::write(scratch.0.join("root/nested/new"), b"new").unwrap();
    root.validate().unwrap();
    assert!(root.validate_entry(nested).is_err());
}
