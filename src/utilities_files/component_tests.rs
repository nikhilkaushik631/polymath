//! Component-only synthetic data. No native picker, filesystem reads, clipboard or audio.
use super::{model::*, workspace};
use egui::accesskit::Role;
use egui::{Color32, FontId, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use polymath_file_tools as core;
use std::io::Cursor;

fn file(id: u64, name: &str, size: u64) -> SelectedFile {
    SelectedFile {
        id: FileId(id),
        name: name.into(),
        logical_bytes: size,
        directory: false,
        issue: None,
    }
}
fn hash() -> core::streams::HashResult {
    core::streams::hash_reader(&mut Cursor::new(b"abc"), 3, None, &mut core::Uninterrupted).unwrap()
}
fn archive() -> Vec<core::archive::ArchiveEntry> {
    vec![
        core::archive::ArchiveEntry {
            index: 0,
            path: "root/readme.txt".into(),
            size: 3,
            compressed_size: 5,
            directory: false,
            method: 8,
            modified: Some("2024-01-01 12:00".into()),
            crc32: 0,
            encrypted: false,
            unavailable: None,
        },
        core::archive::ArchiveEntry {
            index: 1,
            path: "root/nested/empty.bin".into(),
            size: 0,
            compressed_size: 0,
            directory: false,
            method: 0,
            modified: None,
            crc32: 0,
            encrypted: false,
            unavailable: None,
        },
        core::archive::ArchiveEntry {
            index: 2,
            path: "encrypted.txt".into(),
            size: 100,
            compressed_size: 80,
            directory: false,
            method: 8,
            modified: None,
            crc32: 0,
            encrypted: true,
            unavailable: Some(core::error(
                "encrypted",
                "Encrypted entry cannot be extracted without a supported password path.",
            )),
        },
    ]
}
fn summary() -> MetadataResult {
    let entries = vec![
        core::metadata::Entry {
            path: "root/video.mp4".into(),
            size: 5_368_709_120,
            mime: "video/mp4".into(),
        },
        core::metadata::Entry {
            path: "root/sub/readme.txt".into(),
            size: 3,
            mime: "text/plain".into(),
        },
    ];
    MetadataResult {
        summary: core::metadata::summarize(entries, &mut core::Uninterrupted).unwrap(),
        empty_directories: 1,
        skipped: 1,
        errors: vec!["Synthetic inaccessible folder was skipped; report is partial.".into()],
    }
}
fn loaded(route: Route) -> State {
    let mut s = State::new(route, 1);
    match route {
        Route::Hash => {
            s.accept_selection(
                SelectionTarget::Batch,
                vec![file(1, "example.bin", 3), file(2, "retry.bin", 2)],
                false,
            )
            .unwrap();
            let t = s.begin().unwrap();
            s.accept(
                t,
                Ok(ResultSet::Hashes(vec![
                    HashRecord {
                        file: FileId(1),
                        result: Ok(hash()),
                    },
                    HashRecord {
                        file: FileId(2),
                        result: Err("Synthetic read failed; retry this file.".into()),
                    },
                ])),
            );
            s.hash.expanded = Some(FileId(1));
        }
        Route::Compare => {
            s.accept_selection(SelectionTarget::CompareA, vec![file(1, "A.bin", 3)], false)
                .unwrap();
            s.accept_selection(SelectionTarget::CompareB, vec![file(2, "B.bin", 3)], false)
                .unwrap();
            let result = core::streams::compare_readers(
                &mut Cursor::new(b"abc"),
                3,
                &mut Cursor::new(b"abd"),
                3,
                &mut core::Uninterrupted,
            )
            .unwrap();
            let t = s.begin().unwrap();
            s.accept(t, Ok(ResultSet::Compare(result)));
        }
        Route::Size | Route::Folder => {
            s.accept_selection(
                SelectionTarget::Batch,
                vec![file(1, "Explicitly selected folder", 5_368_709_123)],
                false,
            )
            .unwrap();
            let t = s.begin().unwrap();
            s.accept(t, Ok(ResultSet::Metadata(summary())));
        }
        Route::Hex => {
            s.accept_selection(
                SelectionTarget::Hex,
                vec![file(1, "large-sparse.bin", 5_368_709_120)],
                false,
            )
            .unwrap();
            let t = s.begin().unwrap();
            s.accept(
                t,
                Ok(ResultSet::Hex(HexResult {
                    window: core::hex::Window {
                        offset: 4_294_967_296,
                        size: 5_368_709_120,
                        bytes: (0..64).collect(),
                    },
                    search: Some(core::hex::SearchResult {
                        offsets: vec![4_294_967_297, 4_294_967_301],
                        truncated: true,
                        next_start: Some(4_294_967_302),
                    }),
                    selected: Some(4_294_967_297),
                    inspector: vec![
                        InspectorField {
                            label: "Unsigned 8",
                            exact: "1".into(),
                        },
                        InspectorField {
                            label: "Signed 8",
                            exact: "1".into(),
                        },
                        InspectorField {
                            label: "Int64 LE",
                            exact: "9223372036854775807".into(),
                        },
                        InspectorField {
                            label: "Float32 LE",
                            exact: "NaN".into(),
                        },
                        InspectorField {
                            label: "Binary",
                            exact: "00000001".into(),
                        },
                    ],
                })),
            );
        }
        Route::Zip => {
            s.accept_selection(
                SelectionTarget::Batch,
                vec![
                    file(1, "root/readme.txt", 3),
                    file(2, "root/nested/empty.bin", 0),
                ],
                false,
            )
            .unwrap();
        }
    }
    s
}
fn theme(dark: bool) -> workspace::Theme {
    workspace::Theme {
        surface: if dark {
            Color32::from_gray(28)
        } else {
            Color32::WHITE
        },
        ink: if dark {
            Color32::from_gray(238)
        } else {
            Color32::from_gray(28)
        },
        muted: if dark {
            Color32::from_gray(185)
        } else {
            Color32::from_gray(85)
        },
        outline: if dark {
            Color32::from_gray(145)
        } else {
            Color32::from_gray(110)
        },
        accent: if dark {
            Color32::from_rgb(137, 203, 205)
        } else {
            Color32::from_rgb(13, 103, 117)
        },
        on_accent: if dark {
            Color32::from_gray(20)
        } else {
            Color32::WHITE
        },
        error: if dark {
            Color32::from_rgb(255, 145, 145)
        } else {
            Color32::from_rgb(160, 25, 35)
        },
        body: FontId::proportional(13.5),
        heading: FontId::new(16.0, egui::FontFamily::Name("file-ui-semibold".into())),
        mono: FontId::monospace(12.0),
    }
}
fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            "file-ui-inter",
            include_bytes!("../../../reader/assets/fonts/Inter-Regular.ttf").as_slice(),
        ),
        (
            "file-ui-semibold",
            include_bytes!("../../../reader/assets/fonts/Inter-SemiBold.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
    }
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "file-ui-inter".into());
    fonts.families.insert(
        egui::FontFamily::Name("file-ui-semibold".into()),
        vec!["file-ui-semibold".into()],
    );
    ctx.set_fonts(fonts);
}
struct Fixture {
    state: State,
    actions: Vec<Intent>,
    narrow: bool,
    dark: bool,
}
fn fixture(state: State, narrow: bool, dark: bool) -> Harness<'static, Fixture> {
    let width = if narrow { 390.0 } else { 1180.0 };
    let mut h = Harness::builder()
        .with_size(vec2(width, 820.0))
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .with_context_setup(fonts)
        .build_ui_state(
            |ui, f: &mut Fixture| {
                ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
                ui.label(RichText::new(f.state.route.title()).font(theme(f.dark).heading));
                let frame = workspace::Frame {
                    narrow: f.narrow,
                    exports_busy: false,
                    allow_paste_shortcut: false,
                };
                let actions = egui::ScrollArea::vertical()
                    .id_salt("file-workspace-outer")
                    .show(ui, |ui| {
                        workspace::show(ui, &mut f.state, &frame, &theme(f.dark))
                    })
                    .inner;
                f.actions.extend(actions);
            },
            Fixture {
                state,
                actions: Vec::new(),
                narrow,
                dark,
            },
        );
    h.ctx.set_zoom_factor(1.25);
    h.run_steps(1);
    h.set_size(vec2(width, 820.0));
    h.run_steps(3);
    h
}
use egui::RichText;
fn click(h: &mut Harness<'_, Fixture>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).scroll_to_me();
    h.run_steps(3);
    let node = h.get_by_role_and_label(Role::Button, label);
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(node.rect()),
        "{label} is outside viewport"
    );
    node.click();
    h.run_steps(3);
}

#[test]
fn model_preserves_modes_and_rejects_stale_replies() {
    let mut s = loaded(Route::Hash);
    s.switch_hash(HashMode::Text);
    assert!(s.result.is_none());
    s.hash.text = "different".into();
    let t = s.begin().unwrap();
    assert!(s.accept(t, Ok(ResultSet::TextHash(hash()))));
    s.switch_hash(HashMode::Files);
    assert!(matches!(s.result, Some(ResultSet::Hashes(_))));
    s.switch_hash(HashMode::Text);
    assert_eq!(s.hash.text, "different");
    assert!(matches!(s.result, Some(ResultSet::TextHash(_))));
    let t = s.begin().unwrap();
    assert!(s.cancelled(t));
    s.changed().unwrap();
    let newer = s.begin().unwrap();
    assert!(!s.accept(t, Ok(ResultSet::TextHash(hash()))));
    assert!(s.accept(newer, Err("current failure".into())));
    assert!(s.result.is_none());
    assert_eq!(s.error.as_deref(), Some("current failure"));
}
#[test]
fn selection_is_atomic_bounded_and_accepts_large_logical_files() {
    let mut s = State::new(Route::Hex, 8);
    s.accept_selection(
        SelectionTarget::Hex,
        vec![file(1, "large.bin", 5_368_709_120)],
        false,
    )
    .unwrap();
    assert_eq!(s.hex_file.as_ref().unwrap().logical_bytes, 5_368_709_120);
    let revision = s.revision;
    assert!(
        s.accept_selection(
            SelectionTarget::Hex,
            vec![file(2, "a", 1), file(3, "b", 1)],
            false
        )
        .is_err()
    );
    assert_eq!(s.revision, revision);
    assert_eq!(s.hex_file.as_ref().unwrap().id, FileId(1));
}
#[test]
fn zip_publication_retains_listing_and_unavailable_entries_are_not_selected() {
    let mut s = State::new(Route::Zip, 3);
    s.switch_zip(ZipMode::Extract);
    let t = s.begin().unwrap();
    s.accept(t, Ok(ResultSet::Archive(archive())));
    assert_eq!(
        s.zip.selected.iter().copied().collect::<Vec<_>>(),
        vec![0, 1]
    );
    assert_eq!(s.selected_bytes(), Some(3));
    s.select_member(2, true);
    assert!(!s.zip.selected.contains(&2));
    s.select_member(0, false);
    assert_eq!(s.selected_bytes(), Some(0));
    let t = s.begin().unwrap();
    s.accept(
        t,
        Ok(ResultSet::Published(Publication {
            warning: Some(
                "Output exists, but storage synchronization could not be confirmed.".into(),
            ),
            destination: "Synthetic new folder".into(),
            bytes: 0,
            complete: 1,
            failed: 0,
            skipped: 0,
        })),
    );
    assert!(matches!(s.result, Some(ResultSet::Archive(_))));
    assert!(s.publication.is_some());
    s.switch_zip(ZipMode::Create);
    assert!(s.result.is_none());
    s.switch_zip(ZipMode::Extract);
    assert!(matches!(s.result, Some(ResultSet::Archive(_))));
}
#[test]
fn all_six_initial_native_actions_fit_four_profiles() {
    for narrow in [false, true] {
        for dark in [false, true] {
            for route in [
                Route::Hash,
                Route::Compare,
                Route::Size,
                Route::Folder,
                Route::Hex,
                Route::Zip,
            ] {
                let mut h = fixture(State::new(route, 1), narrow, dark);
                let action = match route {
                    Route::Hash | Route::Size | Route::Folder | Route::Zip => "Add files",
                    Route::Hex => "Choose file",
                    Route::Compare => "Choose File A",
                };
                click(&mut h, action);
                assert!(matches!(
                    h.state().actions.last(),
                    Some(Intent::Pick { .. })
                ));
            }
        }
    }
}
#[test]
fn cancel_emits_once_and_keeps_selection() {
    let mut s = loaded(Route::Hash);
    let t = s.begin().unwrap();
    s.update_progress(
        t,
        Progress {
            phase: "Hashing example.bin".into(),
            file: Some(FileId(1)),
            processed: 4_294_967_296,
            total: Some(5_368_709_120),
            completed_files: 0,
            discovered: 2,
            cancelling: false,
        },
    );
    let mut h = fixture(s, true, true);
    click(&mut h, "Cancel");
    assert!(matches!(h.state().actions.last(),Some(Intent::Cancel(ticket))if *ticket==t));
    assert_eq!(h.state().state.files.len(), 2);
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_none());
    assert!(h.state().state.job.as_ref().unwrap().1.cancelling);
}
#[test]
fn hash_copy_uses_display_encoding_without_starting_read() {
    let mut h = fixture(loaded(Route::Hash), true, false);
    click(&mut h, "Base64");
    click(&mut h, "Copy SHA-256");
    let copy = h
        .state()
        .actions
        .iter()
        .find_map(|a| {
            if let Intent::Copy(v) = a {
                Some(v)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(copy, "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=");
    assert!(
        !h.state()
            .actions
            .iter()
            .any(|a| matches!(a, Intent::Start { .. }))
    );
}
#[test]
fn hmac_empty_key_is_prompted_and_cannot_start() {
    let mut s = State::new(Route::Hash, 1);
    s.switch_hash(HashMode::Text);
    s.hash.hmac = true;
    let h = fixture(s, true, true);
    assert!(
        h.get_by_role_and_label(Role::Button, "Hash text")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.query_by_label("Enter a secret key to calculate HMAC.")
            .is_some()
    );
}
#[test]
fn hex_go_is_exact_above_four_gib_and_invalid_suffix_is_rejected() {
    let mut h = fixture(loaded(Route::Hex), true, true);
    h.state_mut().state.hex.jump = "0x100000001".into();
    h.run_steps(1);
    click(&mut h, "Go");
    assert!(matches!(
        h.state().actions.last(),
        Some(Intent::Start {
            operation: Operation::HexOpen {
                offset: 4_294_967_297,
                ..
            },
            ..
        })
    ));
    let ticket = h.state().state.current_ticket();
    h.state_mut().state.cancelled(ticket);
    h.state_mut().actions.clear();
    h.state_mut().state.hex.jump = "12garbage".into();
    h.run_steps(1);
    click(&mut h, "Go");
    assert!(h.state().state.error.is_some());
    assert!(
        !h.state()
            .actions
            .iter()
            .any(|a| matches!(a, Intent::Start { .. }))
    );
}

#[test]
#[ignore = "Isolated file-workspace component GPU capture; not production/native OS acceptance"]
fn capture_file_workspaces() {
    const CASES: [&str; 25] = [
        "hash-empty",
        "hash-files",
        "hash-text",
        "hash-hmac",
        "compare-empty",
        "compare-result",
        "size-result",
        "folder-result",
        "hex-empty",
        "hex-result",
        "hex-search-error",
        "zip-create",
        "zip-extract",
        "zip-filter",
        "progress",
        "cancelling",
        "error",
        "clear-confirmation",
        "hash-verification",
        "hash-failure",
        "hex-inspector",
        "hex-export",
        "zip-limits",
        "folder-groups",
        "zip-warning",
    ];
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_FILE_UI_CAPTURE_DIR").expect("fresh absolute capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite captures");
    let filter = std::env::var("POLYMATH_FILE_UI_CAPTURE_CASE").ok();
    if let Some(case) = filter.as_deref() {
        assert!(CASES.contains(&case));
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    let mut receipt = Vec::new();
    let mut total_bytes = 0u64;
    for (profile, narrow, dark) in [
        ("desktop-light", false, false),
        ("desktop-dark", false, true),
        ("narrow-light", true, false),
        ("narrow-dark", true, true),
    ] {
        for case in CASES {
            if filter.as_deref().is_some_and(|v| v != case) {
                continue;
            }
            assert!(std::time::Instant::now() < deadline);
            let route = if case.starts_with("compare") {
                Route::Compare
            } else if case.starts_with("size") {
                Route::Size
            } else if case.starts_with("folder") {
                Route::Folder
            } else if case.starts_with("hex") {
                Route::Hex
            } else if case.starts_with("zip") {
                Route::Zip
            } else {
                Route::Hash
            };
            let mut s = if case.ends_with("empty") {
                State::new(route, 1)
            } else {
                loaded(route)
            };
            match case {
                "hash-text" | "hash-hmac" => {
                    s.switch_hash(HashMode::Text);
                    s.hash.text = "Example text\nSecond line".into();
                    s.hash.hmac = case == "hash-hmac";
                    if s.hash.hmac {
                        s.hash.secret = "synthetic-unlogged-key".into();
                    }
                    let ticket = s.begin().unwrap();
                    let result = core::streams::hash_reader(
                        &mut Cursor::new(s.hash.text.as_bytes()),
                        s.hash.text.len() as u64,
                        s.hash.hmac.then_some(s.hash.secret.as_bytes()),
                        &mut core::Uninterrupted,
                    )
                    .unwrap();
                    s.accept(ticket, Ok(ResultSet::TextHash(result)));
                }
                "zip-extract" | "zip-filter" | "zip-limits" | "zip-warning" => {
                    s.switch_zip(ZipMode::Extract);
                    s.accept_selection(
                        SelectionTarget::Archive,
                        vec![file(4, "synthetic.zip", 218)],
                        false,
                    )
                    .unwrap();
                    let ticket = s.begin().unwrap();
                    s.accept(ticket, Ok(ResultSet::Archive(archive())));
                    if case == "zip-limits" {
                        s.zip.output = ExtractionOutput::Zip;
                    }
                    if case == "zip-warning" {
                        s.publication = Some(Publication { destination: "Selected output folder / extracted files".into(), warning: Some("Output was created. Storage synchronization could not be confirmed; keep this copy until it is verified.".into()), bytes: 3, complete: 2, failed: 0, skipped: 1 });
                    }
                    if case == "zip-filter" {
                        s.zip.filter = "nested".into();
                        let request = s.ensure_filter(FilterKind::Archive).unwrap().unwrap();
                        assert!(s.accept_filter(&request, vec![1]));
                    }
                }
                "progress" | "cancelling" => {
                    let ticket = s.begin().unwrap();
                    s.update_progress(
                        ticket,
                        Progress {
                            phase: "Hashing selected file".into(),
                            file: Some(FileId(1)),
                            processed: 4_294_967_296,
                            total: Some(5_368_709_120),
                            completed_files: 0,
                            discovered: 2,
                            cancelling: case == "cancelling",
                        },
                    );
                }
                "error" | "hex-search-error" => s.error = Some(
                    "Synthetic input changed while reading. Choose Retry after the file is stable."
                        .into(),
                ),
                "clear-confirmation" => s.confirmation = Some(Confirmation::Clear),
                "hash-verification" => {
                    s.hash.expected =
                        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into();
                }
                "hash-failure" => s.hash.expanded = Some(FileId(2)),
                "hex-export" => {
                    s.hex.dump = DumpScope::Range;
                    s.hex.range_start = "0x100000000".into();
                    s.hex.range_end = "0x100000040".into();
                }
                "folder-groups" => s.summary = SummaryMode::Folder,
                _ => {}
            }
            let mut h = fixture(s, narrow, dark);
            h.set_render_cursor(false);
            let disclosure = match case {
                "hash-verification" => Some("Verify an expected checksum"),
                "hex-export" => Some("Save hex dump"),
                "hex-inspector" if narrow => Some("Selected byte inspector"),
                "zip-limits" => Some("Extraction limits"),
                _ => None,
            };
            if let Some(label) = disclosure {
                h.get_by_label(label).scroll_to_me();
                h.run_steps(3);
                h.get_by_label(label).click();
                h.run_steps(3);
            }
            let anchor = match case {
                "hash-verification" => Some("Expected hash"),
                "hash-failure" => Some("Synthetic read failed; retry this file."),
                "hex-inspector" => Some("Copy Binary"),
                "hex-export" => Some("Choose destination and save dump"),
                "zip-limits" => Some("Save 2 selected entries as ZIP"),
                "zip-warning" => Some("Created with a storage warning"),
                _ => None,
            };
            if let Some(label) = anchor {
                h.get_by_label(label).scroll_to_me();
                h.run_steps(3);
            }
            let name = format!("{profile}-{case}.png");
            h.render().expect("GPU").save(out.join(&name)).unwrap();
            let bytes = std::fs::metadata(out.join(&name)).unwrap().len();
            total_bytes += bytes;
            assert!(total_bytes <= 96 * 1024 * 1024);
            receipt
                .push(serde_json::json!({"file":name,"profile":profile,"case":case,"bytes":bytes}));
        }
    }
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","images":receipt,"bytes":total_bytes,"scale":1.25,"scope":"Isolated original native component with synthetic typed fixtures and injected theme tokens/Inter. No production chrome, native OS input, file dialogs, clipboard, filesystem publication or performance acceptance."})).unwrap()).unwrap();
}

#[test]
fn filter_tickets_reject_old_queries_modes_datasets_and_bad_indices() {
    let mut s = loaded(Route::Size);
    s.search = "root".into();
    let first = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    s.search = "video".into();
    assert!(!s.filtered_ready(FilterKind::Metadata(SummaryMode::Largest)));
    let second = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    assert!(!s.accept_filter(&first, vec![0]));
    assert!(s.accept_filter(&second, vec![0]));
    s.summary = SummaryMode::Type;
    assert!(!s.filtered_ready(FilterKind::Metadata(SummaryMode::Type)));
    let types = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Type))
        .unwrap()
        .unwrap();
    assert!(!s.accept_filter(&second, vec![0]));
    assert!(!s.accept_filter(&types, vec![usize::MAX]));
    assert!(!s.accept_filter(&types, vec![0, 0]));
    assert!(s.accept_filter(&types, vec![0]));
    s.summary = SummaryMode::Folder;
    let folders = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Folder))
        .unwrap()
        .unwrap();
    assert!(s.accept_filter(&folders, vec![0]));
    s.search.clear();
    assert!(
        s.ensure_filter(FilterKind::Metadata(SummaryMode::Folder))
            .unwrap()
            .is_none()
    );
    assert!(!s.accept_filter(&folders, vec![0]));
    s.changed().unwrap();
    assert!(!s.accept_filter(&folders, vec![0]));

    let mut z = loaded(Route::Zip);
    z.switch_zip(ZipMode::Extract);
    let ticket = z.begin().unwrap();
    assert!(z.accept(ticket, Ok(ResultSet::Archive(archive()))));
    z.zip.filter = "nested".into();
    let request = z.ensure_filter(FilterKind::Archive).unwrap().unwrap();
    assert!(z.accept_filter(&request, vec![1]));
    z.switch_zip(ZipMode::Create);
    assert!(!z.accept_filter(&request, vec![1]));
}

#[test]
fn secret_keys_clear_independently_and_remain_owned_by_worker() {
    let mut draft = SecretKey::from("synthetic test-only key");
    let worker = draft.clone();
    draft.clear();
    assert!(draft.is_empty());
    assert_eq!(worker.as_str(), "synthetic test-only key");
    let mut s = State::new(Route::Hash, 12);
    s.hash.secret = worker;
    s.clear_confirmed(Confirmation::HashText).unwrap();
    assert!(s.hash.secret.is_empty());
    // Zeroizing owns and clears both allocations on drop; no raw-memory reads are used.
}

#[test]
fn leading_error_and_progress_remain_visible_without_test_scroll() {
    for dark in [false, true] {
        for route in [Route::Hash, Route::Hex] {
            let mut s = loaded(route);
            s.error = Some(
                "Synthetic input changed while reading. Choose Retry after the file is stable."
                    .into(),
            );
            let h = fixture(s, true, dark);
            let heading = h.get_by_label("Unable to complete this step");
            assert!(h.ctx.content_rect().contains_rect(heading.rect()));
            let message = h.get_by_label(
                "Synthetic input changed while reading. Choose Retry after the file is stable.",
            );
            assert!(h.ctx.content_rect().contains_rect(message.rect()));
        }
        let mut s = loaded(Route::Hash);
        s.begin().unwrap();
        let h = fixture(s, true, dark);
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_role_and_label(Role::Button, "Cancel").rect())
        );
    }
}

#[test]
fn narrow_result_export_actions_reveal_and_emit_exact_intents() {
    for dark in [false, true] {
        for (route, label) in [
            (Route::Hash, "Save SHA256SUMS (1 complete)"),
            (Route::Compare, "Save report"),
            (Route::Size, "Save report"),
            (Route::Folder, "Save report"),
        ] {
            let mut h = fixture(loaded(route), true, dark);
            click(&mut h, label);
            assert!(
                h.state()
                    .actions
                    .iter()
                    .any(|a| matches!(a, Intent::Save(_)))
            );
        }
        let mut s = loaded(Route::Zip);
        s.switch_zip(ZipMode::Extract);
        s.accept_selection(
            SelectionTarget::Archive,
            vec![file(91, "synthetic.zip", 218)],
            false,
        )
        .unwrap();
        let ticket = s.begin().unwrap();
        s.accept(ticket, Ok(ResultSet::Archive(archive())));
        let mut h = fixture(s, true, dark);
        click(&mut h, "Extract 2 entries");
        assert!(h.state().actions.iter().any(|a|matches!(a,Intent::Start{operation:Operation::Extract{members,..},..}if members==&vec![0,1])));
    }
}

#[test]
fn stale_terminals_retire_only_their_own_job_without_publishing() {
    for terminal in 0..3 {
        let mut s = loaded(Route::Hash);
        let old = s.begin().unwrap();
        s.changed().unwrap();
        let applied = match terminal {
            0 => s.accept(old, Ok(ResultSet::TextHash(hash()))),
            1 => s.accept(old, Err("obsolete failure".into())),
            _ => s.cancelled(old),
        };
        assert!(!applied);
        assert!(!s.busy());
        assert!(s.result.is_none());
        assert!(s.error.is_none());
        assert!(s.notice.is_none());
        let newer = s.begin().unwrap();
        assert!(!s.accept(old, Ok(ResultSet::TextHash(hash()))));
        assert!(!s.accept(old, Err("obsolete failure".into())));
        assert!(!s.cancelled(old));
        assert_eq!(s.job.as_ref().unwrap().0, newer);
        assert!(s.cancelled(newer));
    }
}

#[test]
fn retry_merges_only_matching_file_results_from_the_current_revision() {
    let mut s = loaded(Route::Hash);
    let ticket = s.begin().unwrap();
    assert!(s.accept(
        ticket,
        Ok(ResultSet::Hashes(vec![HashRecord {
            file: FileId(2),
            result: Ok(hash()),
        }]))
    ));
    let Some(ResultSet::Hashes(rows)) = &s.result else {
        panic!("file results")
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].file, FileId(1));
    assert_eq!(rows[1].file, FileId(2));
    assert!(rows.iter().all(|row| row.result.is_ok()));
    assert_eq!(
        rows[0].result.as_ref().unwrap().digests["sha256"].hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let obsolete = s.begin().unwrap();
    s.changed().unwrap();
    assert!(!s.accept(
        obsolete,
        Ok(ResultSet::Hashes(vec![HashRecord {
            file: FileId(2),
            result: Ok(hash()),
        }]))
    ));
    assert!(s.result.is_none());
    let fresh = s.begin().unwrap();
    assert!(!s.accept(obsolete, Ok(ResultSet::Hashes(vec![]))));
    assert_eq!(s.job.as_ref().unwrap().0, fresh);
    assert!(s.accept(
        fresh,
        Ok(ResultSet::Hashes(vec![HashRecord {
            file: FileId(2),
            result: Ok(hash()),
        }]))
    ));
    let Some(ResultSet::Hashes(rows)) = &s.result else {
        panic!("file results")
    };
    assert_eq!(rows.len(), 1, "previous revision must not be merged");
}

#[test]
fn desktop_hash_export_is_visible_beside_source_and_copies_exact_digest() {
    for dark in [false, true] {
        let mut h = fixture(loaded(Route::Hash), false, dark);
        let source = h.get_by_role_and_label(Role::Button, "Hash files").rect();
        let save = h
            .get_by_role_and_label(Role::Button, "Save SHA256SUMS (1 complete)")
            .rect();
        let copy = h.get_by_role_and_label(Role::Button, "Copy SHA-256").rect();
        assert!(h.ctx.content_rect().contains_rect(source));
        assert!(h.ctx.content_rect().contains_rect(save));
        assert!(h.ctx.content_rect().contains_rect(copy));
        assert!(
            save.left() > source.right(),
            "results need their own desktop column"
        );
        assert!(
            save.bottom() < copy.top(),
            "save stays above digest scrolling"
        );
        click(&mut h, "Copy SHA-256");
        assert!(h.state().actions.iter().any(|intent| matches!(intent,
            Intent::Copy(text) if text == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")));
    }
}

#[test]
fn hash_exports_are_disabled_during_jobs_and_global_errors() {
    for busy in [false, true] {
        let mut s = loaded(Route::Hash);
        if busy {
            s.begin().unwrap();
        } else {
            s.error = Some("Source needs revalidation.".into());
        }
        let h = fixture(s, false, false);
        for label in ["Copy SHA-256", "Save SHA256SUMS (1 complete)"] {
            assert!(
                h.get_by_role_and_label(Role::Button, label)
                    .accesskit_node()
                    .is_disabled(),
                "{label} must not export while results are being replaced or invalid"
            );
        }
        assert!(
            !h.state()
                .actions
                .iter()
                .any(|a| matches!(a, Intent::Copy(_) | Intent::Save(_)))
        );
    }
}

#[test]
fn zip_can_retry_a_fresh_operation_after_an_idle_error() {
    for mode in [ZipMode::Create, ZipMode::Extract] {
        let mut s = loaded(Route::Zip);
        if mode == ZipMode::Extract {
            s.switch_zip(mode);
            s.accept_selection(
                SelectionTarget::Archive,
                vec![file(91, "synthetic.zip", 218)],
                false,
            )
            .unwrap();
            let ticket = s.begin().unwrap();
            s.accept(ticket, Ok(ResultSet::Archive(archive())));
        }
        s.error = Some("The selected destination is unavailable. Choose a new destination.".into());
        let mut h = fixture(s, true, false);
        let label = if mode == ZipMode::Create {
            "Choose destination and create ZIP"
        } else {
            "Extract 2 entries"
        };
        assert!(
            !h.get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, label);
        assert!(
            h.state().state.error.is_none(),
            "begin clears the preceding operation error"
        );
        assert!(h.state().state.busy());
        assert!(h.state().actions.iter().any(|a| matches!(
            a,
            Intent::Start {
                operation: Operation::CreateZip { .. } | Operation::Extract { .. },
                ..
            }
        )));
    }
}

#[test]
fn filters_keep_the_dataset_ticket_across_copy_save_and_mode_switches() {
    let mut s = loaded(Route::Size);
    let source = s.result_source.unwrap();
    let copy = s.begin().unwrap();
    assert_ne!(copy, source);
    // Service::finish_non_result retires a successful Copy without changing data.
    s.job = None;
    s.search = "video".into();
    let after_copy = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    assert_eq!(after_copy.source, source);
    assert!(s.accept_filter(&after_copy, vec![0]));
    let save = s.begin().unwrap();
    assert!(s.accept(
        save,
        Ok(ResultSet::Published(Publication {
            destination: "synthetic report".into(),
            warning: None,
            bytes: 42,
            complete: 1,
            failed: 0,
            skipped: 0,
        }))
    ));
    assert_eq!(s.result_source, Some(source));
    assert!(s.filtered_ready(FilterKind::Metadata(SummaryMode::Largest)));
    s.search = "readme".into();
    let after_save = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    assert_eq!(after_save.source, source);
    assert!(s.accept_filter(&after_save, vec![1]));
    let replacement = s.begin().unwrap();
    assert!(s.accept(replacement, Ok(ResultSet::Metadata(summary()))));
    assert_eq!(s.result_source, Some(replacement));
    assert!(!s.accept_filter(&after_save, vec![1]));
    s.changed().unwrap();
    assert!(s.result_source.is_none());

    let mut z = loaded(Route::Zip);
    z.switch_zip(ZipMode::Extract);
    let archive_source = z.begin().unwrap();
    z.accept(archive_source, Ok(ResultSet::Archive(archive())));
    z.switch_zip(ZipMode::Create);
    assert!(z.result_source.is_none());
    z.switch_zip(ZipMode::Extract);
    assert_eq!(z.result_source, Some(archive_source));
    z.zip.filter = "nested".into();
    assert_eq!(
        z.ensure_filter(FilterKind::Archive)
            .unwrap()
            .unwrap()
            .source,
        archive_source
    );

    let mut h = loaded(Route::Hash);
    let files_source = h.result_source.unwrap();
    h.switch_hash(HashMode::Text);
    let text_source = h.begin().unwrap();
    h.accept(text_source, Ok(ResultSet::TextHash(hash())));
    h.switch_hash(HashMode::Files);
    assert_eq!(h.result_source, Some(files_source));
    h.switch_hash(HashMode::Text);
    assert_eq!(h.result_source, Some(text_source));
}

#[test]
fn failed_filter_preserves_data_requires_retry_and_rejects_obsolete_errors() {
    let mut s = loaded(Route::Size);
    let source = s.result_source;
    s.search = "video".into();
    let first = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    assert!(s.accept_filter_error(&first, "Synthetic filter worker stopped.".into()));
    assert!(matches!(s.result, Some(ResultSet::Metadata(_))));
    assert_eq!(s.result_source, source);
    assert!(s.error.is_none());
    assert!(
        s.ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
            .unwrap()
            .is_none()
    );
    let mut h = fixture(s, true, false);
    assert!(h.query_by_label("Filtering rows…").is_none());
    click(&mut h, "Retry filter");
    let retried = h.state().state.filter_request.clone().unwrap();
    assert_ne!(retried.generation, first.generation);
    assert_eq!(retried.source, first.source);
    assert!(
        h.state()
            .actions
            .iter()
            .any(|a| matches!(a, Intent::FilterMetadata(request) if request == &retried))
    );
    let s = &mut h.state_mut().state;
    assert!(!s.accept_filter_error(&first, "obsolete".into()));
    assert!(s.accept_filter(&retried, vec![0]));
    s.search = "readme".into();
    let changed = s
        .ensure_filter(FilterKind::Metadata(SummaryMode::Largest))
        .unwrap()
        .unwrap();
    assert!(s.filter_error.is_none());
    assert!(!s.accept_filter_error(&retried, "obsolete".into()));
    assert!(s.accept_filter_error(&changed, "Retry after worker recovery.".into()));
    s.summary = SummaryMode::Type;
    assert!(
        s.filter_error_for(FilterKind::Metadata(SummaryMode::Type))
            .is_none()
    );
    assert!(
        s.ensure_filter(FilterKind::Metadata(SummaryMode::Type))
            .unwrap()
            .is_some()
    );
    assert!(s.filter_error.is_none());
}
