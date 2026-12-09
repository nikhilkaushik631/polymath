//! The public geometry tool reads the current PDF graph without editing or saving it.

use pdfcraft_automation::{Automation, Content, ToolError, tools};
use serde_json::{Value, json};

/// Content-free contributor-original PDF, with no external assets.
fn fixture(inherited: &str, pages: &[&str]) -> Vec<u8> {
    let kids = (0..pages.len()).map(|i| format!("{} 0 R", i + 3)).collect::<Vec<_>>().join(" ");
    let mut objects =
        vec!["<< /Type /Catalog /Pages 2 0 R >>".to_owned(), format!("<< /Type /Pages /Kids [{kids}] /Count {} {inherited} >>", pages.len())];
    objects.extend(pages.iter().map(|page| format!("<< /Type /Page /Parent 2 0 R {page} >>")));
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", index + 1).as_bytes());
    }
    let xref = bytes.len();
    bytes.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for offset in offsets {
        bytes.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    bytes.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).as_bytes());
    bytes
}

fn call(app: &mut Automation, tool: &str, args: Value) -> Value {
    match app.call(tool, &args).unwrap_or_else(|error| panic!("{tool}: {error:?}")).remove(0) {
        Content::Json(value) => value,
        other => panic!("{tool}: expected JSON, got {other:?}"),
    }
}

fn setup(inherited: &str, pages: &[&str]) -> (tempfile::TempDir, Automation, u64, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let bytes = fixture(inherited, pages);
    std::fs::write(dir.path().join("source.pdf"), &bytes).unwrap();
    let mut app = Automation::new().with_root(dir.path()).unwrap();
    let id = call(&mut app, "doc_open", json!({"path": "source.pdf"}))["doc"].as_u64().unwrap();
    (dir, app, id, bytes)
}

#[test]
fn geometry_tool_reports_inherited_boxes_rotation_and_leaf_user_unit() {
    let (dir, mut app, id, bytes) = setup("/MediaBox [0 0 612 792] /CropBox [18 36 594 756] /Rotate 90 /UserUnit 3", &["/UserUnit 2", ""]);
    let before = call(&mut app, "doc_list", json!({}));
    let report = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    assert_eq!(report["page_count"], 2);
    assert_eq!(report["next"], Value::Null);
    assert!(report["units"]["boxes"].as_str().unwrap().contains("unrotated PDF user-space"));
    assert!(report["units"]["paper_points"].as_str().unwrap().contains("1/72 inch"));
    let first = &report["pages"][0];
    assert_eq!(first["physical_page"], 1);
    assert_eq!(first["rotation"], 90);
    assert_eq!(first["user_unit"], 2.0);
    assert_eq!(first["raw_media_box"], json!([0.0, 0.0, 612.0, 792.0]));
    assert_eq!(first["media_box"], first["raw_media_box"]);
    assert_eq!(first["raw_crop_box"], json!([18.0, 36.0, 594.0, 756.0]));
    assert_eq!(first["crop_box"], first["raw_crop_box"]);
    assert_eq!(first["paper_points"], json!([1584.0, 1224.0]));
    assert_eq!(first["visible_points"], json!([1440.0, 1152.0]));
    assert_eq!(first["crop_defaulted"], false);
    assert_eq!(first["unavailable_reason"], Value::Null);
    assert_eq!(report["pages"][1]["physical_page"], 2);
    assert_eq!(report["pages"][1]["user_unit"], 1.0, "UserUnit does not inherit from the page tree");
    assert_eq!(report["pages"][1]["visible_points"], json!([720.0, 576.0]));
    assert_eq!(call(&mut app, "doc_list", json!({})), before);
    assert_eq!(std::fs::read(dir.path().join("source.pdf")).unwrap(), bytes);
}

#[test]
fn geometry_tool_distinguishes_raw_boxes_clipped_crop_and_defaults() {
    let (_dir, mut app, id, _) =
        setup("", &["/MediaBox [200 300 -100 -200] /Rotate -90", "/MediaBox [-100 -200 200 300] /CropBox [-150 -150 250 250]"]);
    let report = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    let first = &report["pages"][0];
    assert_eq!(first["raw_media_box"], json!([200.0, 300.0, -100.0, -200.0]));
    assert_eq!(first["media_box"], json!([-100.0, -200.0, 200.0, 300.0]));
    assert_eq!(first["raw_crop_box"], Value::Null);
    assert_eq!(first["crop_defaulted"], true);
    assert_eq!(first["crop_box"], first["media_box"]);
    assert_eq!(first["rotation"], 270);
    assert_eq!(first["visible_points"], json!([500.0, 300.0]));
    let second = &report["pages"][1];
    assert_eq!(second["raw_crop_box"], json!([-150.0, -150.0, 250.0, 250.0]));
    assert_eq!(second["crop_box"], json!([-100.0, -150.0, 200.0, 250.0]));
    assert_eq!(second["visible_points"], json!([300.0, 400.0]));
    assert_eq!(second["unavailable_reason"], Value::Null);
}

#[test]
fn geometry_tool_returns_null_sizes_for_invalid_geometry() {
    let (dir, mut app, id, bytes) =
        setup("/MediaBox [0 0 612 792]", &["/CropBox [900 900 1000 1000]", "/CropBox (bad)", "/UserUnit 0", "/Rotate 45"]);
    let before = call(&mut app, "doc_list", json!({}));
    let report = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    assert_eq!(report["pages"].as_array().unwrap().len(), 4);
    for row in report["pages"].as_array().unwrap() {
        assert_eq!(row["paper_points"], Value::Null, "{row}");
        assert_eq!(row["visible_points"], Value::Null, "{row}");
        assert!(!row["unavailable_reason"].as_str().unwrap().is_empty(), "{row}");
    }
    assert_eq!(call(&mut app, "doc_list", json!({})), before);
    assert_eq!(std::fs::read(dir.path().join("source.pdf")).unwrap(), bytes);
}

#[test]
fn geometry_tool_reads_unsaved_rotation_and_undo_without_mutating_history() {
    let (dir, mut app, id, bytes) = setup("/MediaBox [0 0 200 300] /CropBox [10 20 190 280]", &[""]);
    let before = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    call(&mut app, "page_rotate", json!({"doc": id, "degrees": 90}));
    let edited_state = call(&mut app, "doc_list", json!({}));
    assert_eq!(edited_state["documents"][0]["dirty"], true);
    let edited = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    assert_eq!(edited["pages"][0]["paper_points"], json!([300.0, 200.0]));
    assert_eq!(edited["pages"][0]["visible_points"], json!([260.0, 180.0]));
    assert_eq!(call(&mut app, "doc_list", json!({})), edited_state);
    call(&mut app, "edit_undo", json!({"doc": id}));
    assert_eq!(call(&mut app, "doc_page_geometry", json!({"doc": id})), before);
    let restored = call(&mut app, "doc_list", json!({}));
    assert_eq!(restored["documents"][0]["dirty"], false);
    assert_eq!(restored["documents"][0]["undo"], Value::Null);
    assert!(restored["documents"][0]["redo"].as_str().is_some_and(|label| !label.is_empty()));
    call(&mut app, "edit_redo", json!({"doc": id}));
    assert_eq!(call(&mut app, "doc_page_geometry", json!({"doc": id})), edited);
    assert_eq!(std::fs::read(dir.path().join("source.pdf")).unwrap(), bytes);
}

#[test]
fn geometry_tool_is_read_only_discoverable_and_paginates_with_checked_limits() {
    let def = tools().into_iter().find(|tool| tool.name == "doc_page_geometry").unwrap();
    assert!(def.read_only);
    assert!(!def.destructive);
    assert_eq!(def.command, Some("file.page_dimensions"));
    let (_dir, mut app, id, _) = setup("/MediaBox [0 0 200 300]", &vec![""; 101]);
    let report = call(&mut app, "doc_page_geometry", json!({"doc": id}));
    assert_eq!(report["pages"].as_array().unwrap().len(), 100);
    assert_eq!(report["next"], 100);
    let last = call(&mut app, "doc_page_geometry", json!({"doc": id, "offset": 100, "limit": 1}));
    assert_eq!(last["pages"].as_array().unwrap().len(), 1);
    assert_eq!(last["pages"][0]["physical_page"], 101);
    assert_eq!(last["next"], Value::Null);
    let past = call(&mut app, "doc_page_geometry", json!({"doc": id, "offset": i64::MAX}));
    assert_eq!(past["pages"], json!([]));
    assert_eq!(past["next"], Value::Null);
    for args in
        [json!({"doc": id, "offset": -1}), json!({"doc": id, "limit": 0}), json!({"doc": id, "limit": 1001}), json!({"doc": id, "offset": 0.5})]
    {
        assert!(matches!(app.call("doc_page_geometry", &args), Err(ToolError::InvalidArgs(_))), "{args}");
    }
    assert!(matches!(app.call("doc_page_geometry", &json!({"doc": id + 1})), Err(ToolError::Failed(_))));
}
