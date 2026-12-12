//! Real Utilities chrome + native file workspaces. Tests use owned tiny files;
//! no picker, clipboard, speaker or WindowServer input is invoked.
use super::super::file_tools::model::{Operation, ResultSet};
use super::*;
use base64::Engine;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

const IDS: [&str; 6] = [
    "file-hash",
    "file-compare",
    "file-size-analyzer",
    "folder-inspector",
    "hex-viewer",
    "zip-create",
];
const PROFILES: [(&str, f32, f32, bool, bool); 4] = [
    ("desktop-light", 1280.0, 820.0, false, false),
    ("desktop-dark", 1280.0, 820.0, false, true),
    ("narrow-light", 390.0, 780.0, true, false),
    ("narrow-dark", 390.0, 780.0, true, true),
];
fn file_fixture(width: f32, height: f32, mobile: bool, dark: bool) -> Harness<'static, Fixture> {
    let mut h = fixture(width, height, mobile, dark);
    crate::ui_kit::apply_app_theme(&h.ctx, dark);
    h.ctx.set_zoom_factor(1.25);
    h.run_steps(1);
    h.set_size(vec2(width, height));
    h.run_steps(3);
    h
}
fn primary(id: &str) -> &'static str {
    match id {
        "file-compare" => "Choose File A",
        "hex-viewer" => "Choose file",
        _ => "Add files",
    }
}
fn finish_native(h: &mut Harness<'_, Fixture>) {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        h.run_steps(2);
        if !h.state().utilities.is_busy() {
            break;
        }
        assert!(Instant::now() < until, "Tiny native file task must finish");
        std::thread::sleep(Duration::from_millis(1));
    }
    h.run_steps(3);
}
fn click(h: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(h, Role::Button, label);
    h.get_by_role_and_label(Role::Button, label).click();
    h.run_steps(3);
}
struct OwnedFiles {
    root: PathBuf,
    folder: PathBuf,
    first: PathBuf,
    second: PathBuf,
    zip: PathBuf,
}
impl OwnedFiles {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "polymath-file-ui-{}-{now}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let folder = root.join("Project");
        std::fs::create_dir(&folder).unwrap();
        let first = folder.join("first.txt");
        let second = folder.join("second.txt");
        std::fs::write(&first, b"abc").unwrap();
        std::fs::write(&second, b"aXcd").unwrap();
        let catalogue: serde_json::Value = serde_json::from_str(include_str!(
            "../docs/testing/file-tools-runtime-fixtures.json"
        ))
        .unwrap();
        let case = catalogue["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "zip-list")
            .unwrap();
        let request: serde_json::Value =
            serde_json::from_str(case["input"].as_str().unwrap()).unwrap();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(request["archiveBase64"].as_str().unwrap())
            .unwrap();
        assert!(bytes.len() < 4096);
        let zip = root.join("sample.zip");
        std::fs::write(&zip, bytes).unwrap();
        Self {
            root,
            folder,
            first,
            second,
            zip,
        }
    }
}
impl Drop for OwnedFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
fn drop_paths(h: &mut Harness<'_, Fixture>, paths: Vec<PathBuf>) {
    let ctx = h.ctx.clone();
    h.state_mut()
        .utilities
        .accept_utility_files(&ctx, paths)
        .unwrap();
    finish_native(h);
    let id = h.state().utilities.selected.unwrap();
    assert!(
        h.state()
            .utilities
            .file_service
            .test_state(id)
            .unwrap()
            .error
            .is_none()
    );
}
fn populate_native(h: &mut Harness<'_, Fixture>, id: &str, files: &OwnedFiles) {
    if id == "zip-create" {
        click(h, "Extract");
    }
    match id {
        "file-compare" => {
            drop_paths(h, vec![files.first.clone()]);
            drop_paths(h, vec![files.second.clone()]);
        }
        "folder-inspector" => drop_paths(h, vec![files.folder.clone()]),
        "zip-create" => drop_paths(h, vec![files.zip.clone()]),
        "file-size-analyzer" => drop_paths(h, vec![files.first.clone(), files.second.clone()]),
        _ => drop_paths(h, vec![files.first.clone()]),
    }
    click(
        h,
        match id {
            "file-hash" => "Hash files",
            "file-compare" => "Compare files",
            "file-size-analyzer" | "folder-inspector" => "Analyse selection",
            "hex-viewer" => "Open byte preview",
            _ => "Inspect ZIP contents",
        },
    );
    finish_native(h);
    let state = h.state().utilities.file_service.test_state(id).unwrap();
    assert!(state.error.is_none(), "{id}: {:?}", state.error);
    match state.result.as_ref().expect("real backend result") {
        ResultSet::Hashes(rows) => assert_eq!(
            rows[0].result.as_ref().unwrap().digests["sha256"].hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ),
        ResultSet::Compare(r) => {
            assert_eq!(r.differing_bytes, 2);
            assert_eq!(r.first_difference, Some(1));
        }
        ResultSet::Metadata(r) => {
            assert_eq!(r.summary.total_bytes, 7);
            assert_eq!(r.summary.file_count, 2);
        }
        ResultSet::Hex(r) => assert_eq!(r.window.bytes, b"abc"),
        ResultSet::Archive(rows) => {
            assert_eq!(rows.len(), 3);
            assert_eq!(rows[1].path, "folder/hello.txt");
        }
        _ => panic!("Unexpected result kind for {id}"),
    }
}

/// Reach native controls without opening a picker, then independently exercise
/// the already seeded data-only API fixture. This does not claim native IO.
pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    h.run_steps(3);
    visible_control(h, Role::Button, primary(id));
    assert!(
        h.query_by_role_and_label(Role::MultilineTextInput, "Input")
            .is_none()
    );
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_job(h);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session.output.as_ref().expect("data-only API result");
    assert_eq!(output.extension, "json");
    let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
    let fields = case["expected"]["fields"]
        .as_object()
        .expect("first file cases use independent JSON pointers");
    for (pointer, expected) in fields {
        assert_eq!(value.pointer(pointer), Some(expected), "{id}: {pointer}");
    }
    assert!(
        h.state()
            .utilities
            .file_service
            .test_state(id)
            .unwrap()
            .result
            .is_none(),
        "Inline results must not impersonate native retained-file results"
    );
}

#[test]
fn six_native_forms_and_real_results_fit_production_chrome_in_four_profiles() {
    let files = OwnedFiles::new();
    for (_, width, height, mobile, dark) in PROFILES {
        for id in IDS {
            let mut h = file_fixture(width, height, mobile, dark);
            h.state_mut().utilities.select(id).unwrap();
            h.run_steps(3);
            visible_control(&mut h, Role::Button, primary(id));
            assert!(
                h.query_by_role_and_label(Role::MultilineTextInput, "Input")
                    .is_none()
            );
            populate_native(&mut h, id, &files);
            for label in match id {
                "file-hash" => vec!["Copy SHA-256", "Hash files"],
                "file-compare" => vec!["Compare files", "Copy report", "Save report"],
                "file-size-analyzer" | "folder-inspector" => {
                    vec!["Analyse selection", "Copy summary", "Save report"]
                }
                "hex-viewer" => vec!["Change file", "Previous page", "Next page"],
                _ => vec!["Select all", "Save to folder"],
            } {
                visible_control(&mut h, Role::Button, label);
            }
        }
    }
}

#[test]
fn files_category_exposes_all_six_native_routes_in_actual_dashboard() {
    for dark in [false, true] {
        let mut h = file_fixture(1100.0, 820.0, false, dark);
        h.state_mut().utilities.browse("Files").unwrap();
        h.run_steps(3);
        assert_eq!(h.state().utilities.category, "Files");
        for id in IDS {
            visible_control(&mut h, Role::Button, core::find(id).unwrap().name);
        }
    }
}

#[test]
fn command_enter_never_runs_hidden_json_in_a_native_file_workspace() {
    for id in IDS {
        let mut h = file_fixture(960.0, 760.0, false, false);
        h.state_mut().utilities.select(id).unwrap();
        h.state_mut()
            .utilities
            .set_input(core::find(id).unwrap().input_hint.into(), Parameters::new())
            .unwrap();
        h.run_steps(3);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Enter);
        h.run_steps(4);
        assert!(h.state().utilities.job.is_none());
        assert!(h.state().utilities.sessions[id].output.is_none());
        assert!(
            h.state()
                .utilities
                .file_service
                .test_state(id)
                .unwrap()
                .result
                .is_none()
        );
    }
}

#[test]
fn selected_native_work_survives_session_pressure_and_reset_requires_confirmation() {
    let files = OwnedFiles::new();
    let mut h = file_fixture(390.0, 780.0, true, true);
    h.state_mut().utilities.select("file-hash").unwrap();
    h.run_steps(2);
    populate_native(&mut h, "file-hash", &files);
    let original = h
        .state()
        .utilities
        .file_service
        .test_state("file-hash")
        .unwrap()
        .files[0]
        .id;
    let others: Vec<_> = core::tools()
        .filter(|t| t.category == "Text")
        .take(MAX_SESSIONS + 2)
        .map(|t| t.id)
        .collect();
    for id in others {
        h.state_mut().utilities.select(id).unwrap();
    }
    assert!(h.state().utilities.sessions.contains_key("file-hash"));
    h.state_mut().utilities.select("file-hash").unwrap();
    h.run_steps(3);
    assert_eq!(
        h.state()
            .utilities
            .file_service
            .test_state("file-hash")
            .unwrap()
            .files[0]
            .id,
        original
    );
    click(&mut h, "Reset tool");
    click(&mut h, "Keep work");
    assert_eq!(
        h.state()
            .utilities
            .file_service
            .test_state("file-hash")
            .unwrap()
            .files[0]
            .id,
        original
    );
    click(&mut h, "Reset tool");
    click(&mut h, "Clear tool");
    finish_native(&mut h);
    assert!(
        h.state()
            .utilities
            .file_service
            .test_state("file-hash")
            .unwrap()
            .files
            .is_empty()
    );
    assert!(
        h.state()
            .utilities
            .file_service
            .test_state("file-hash")
            .unwrap()
            .result
            .is_none()
    );
}

#[test]
fn native_worker_blocks_reset_until_terminal_result_is_received() {
    let files = OwnedFiles::new();
    let mut h = file_fixture(960.0, 760.0, false, false);
    h.state_mut().utilities.select("file-hash").unwrap();
    h.run_steps(2);
    drop_paths(&mut h, vec![files.first.clone()]);
    let ids = h
        .state()
        .utilities
        .file_service
        .test_state("file-hash")
        .unwrap()
        .files
        .iter()
        .map(|f| f.id)
        .collect();
    h.state_mut()
        .utilities
        .file_service
        .test_run("file-hash", Operation::HashFiles { files: ids })
        .unwrap();
    assert!(h.state_mut().utilities.reset("file-hash").is_err());
    finish_native(&mut h);
    h.state_mut().utilities.reset("file-hash").unwrap();
    assert!(
        h.state().utilities.is_busy(),
        "Reset cleanup must report busy before its first tick"
    );
    assert!(h.state_mut().utilities.reset("file-hash").is_err());
    finish_native(&mut h);
    assert!(
        h.state()
            .utilities
            .file_service
            .test_state("file-hash")
            .unwrap()
            .files
            .is_empty()
    );
    populate_native(&mut h, "file-hash", &files);
}

#[test]
#[ignore = "48 actual host-themed file screenshots; owned tiny files, no native panels or clipboard"]
fn file_capture_native_workspaces_in_production_chrome() {
    let out = PathBuf::from(
        std::env::var_os("POLYMATH_FILE_HOST_CAPTURE_DIR")
            .expect("fresh absolute capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite capture evidence");
    let files = OwnedFiles::new();
    let until = Instant::now() + Duration::from_secs(600);
    let mut rows = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, mobile, dark) in PROFILES {
        for id in IDS {
            for state in ["empty", "result"] {
                assert!(Instant::now() < until, "bounded capture time");
                let mut h = file_fixture(width, height, mobile, dark);
                h.set_render_cursor(false);
                h.state_mut().utilities.select(id).unwrap();
                h.run_steps(3);
                if state == "result" {
                    populate_native(&mut h, id, &files);
                }
                // Capture actual initial host viewport. Reveal checks above separately
                // validate scrolling to lower actions; do not crop away app chrome.
                if state == "result" {
                    let first = match id {
                        "file-compare" => "Change File A",
                        "hex-viewer" => "Change file",
                        "zip-create" => "Change ZIP",
                        _ => "Add files",
                    };
                    h.get_by_role_and_label(Role::Button, first).scroll_to_me();
                    h.run_steps(3);
                }
                h.get_by_role_and_label(Role::Button, "All utilities")
                    .scroll_to_me();
                h.run_steps(4);
                let filename = format!("{profile}-{id}-{state}.png");
                h.render()
                    .expect("GPU render")
                    .save(out.join(&filename))
                    .expect("PNG");
                let size = std::fs::metadata(out.join(&filename)).unwrap().len();
                bytes += size;
                assert!(bytes <= 32 * 1024 * 1024, "bounded capture artifacts");
                rows.push(serde_json::json!({"file":filename,"profile":profile,"tool":id,"state":state,"bytes":size}));
            }
        }
    }
    assert_eq!(rows.len(), 48);
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({
        "status":"rendered_pending_individual_review","scale":1.25,"captures":rows,"bytes":bytes,
        "scope":"Actual production Utilities chrome/theme/padding with owned synthetic files admitted through native drop boundary and retained-handle backend; safe egui compute actions execute actual Service dispatch; no OS dialogs. No clipboard, native picker or WindowServer input acceptance."
    })).unwrap()).unwrap();
}
