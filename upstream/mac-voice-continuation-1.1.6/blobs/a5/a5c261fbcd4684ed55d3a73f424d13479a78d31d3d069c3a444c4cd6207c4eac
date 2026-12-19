//! Odd/even extraction through the public tool table and existing local output policy.

use pdfcraft_automation::{Automation, Content, ToolError};
use serde_json::{Value, json};

fn tool(app: &mut Automation, name: &str, args: Value) -> Value {
    match app.call(name, &args).unwrap().remove(0) {
        Content::Json(value) => value,
        other => panic!("expected JSON: {other:?}"),
    }
}

fn fixture(count: usize) -> Vec<u8> {
    let kids = (0..count).map(|i| format!("{} 0 R", i + 3)).collect::<Vec<_>>().join(" ");
    let mut pdf =
        format!("%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Count {count} /Kids [{kids}] >> endobj\n");
    for i in 0..count {
        pdf.push_str(&format!("{} 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 {} 200] >> endobj\n", i + 3, 100 + i * 10));
    }
    pdf.push_str("trailer << /Root 1 0 R >>\n%%EOF\n");
    pdf.into_bytes()
}

fn setup(count: usize) -> (tempfile::TempDir, Automation, u64) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("source.pdf"), fixture(count)).unwrap();
    let mut app = Automation::new().with_root(dir.path()).unwrap();
    let doc = tool(&mut app, "doc_open", json!({ "path": "source.pdf" }))["doc"].as_u64().unwrap();
    (dir, app, doc)
}

fn widths(app: &mut Automation, doc: u64) -> Vec<f64> {
    tool(app, "doc_info", json!({ "doc": doc }))["pages"].as_array().unwrap().iter().map(|p| p["width"].as_f64().unwrap()).collect()
}

#[test]
fn physical_subsets_default_to_odd_and_preserve_order_and_source() {
    let (dir, mut app, doc) = setup(5);
    let before = tool(&mut app, "doc_info", json!({ "doc": doc }));
    let source = std::fs::read(dir.path().join("source.pdf")).unwrap();
    let odd = tool(&mut app, "command_run", json!({ "id": "page.extract_subset", "params": { "doc": doc } }));
    let odd_id = odd["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, odd_id), vec![100.0, 120.0, 140.0]);
    let even = tool(&mut app, "page_extract_subset", json!({ "doc": doc, "subset": "even", "pages": [5, 4, 2, 4, 1] }));
    let even_id = even["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, even_id), vec![110.0, 130.0]);
    let all = tool(&mut app, "page_extract_subset", json!({ "doc": doc, "subset": "all", "pages": [5, 1, 3, 1], "out": "all.pdf" }));
    assert!(all["document"].is_null(), "saving without open does not add an unsaved document");
    let reopened = tool(&mut app, "doc_open", json!({ "path": "all.pdf" }))["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, reopened), vec![100.0, 120.0, 140.0]);
    assert_eq!(tool(&mut app, "doc_info", json!({ "doc": doc })), before);
    assert_eq!(std::fs::read(dir.path().join("source.pdf")).unwrap(), source);
}

#[test]
fn subset_rejects_empty_invalid_and_oversized_selections_before_writing() {
    let (dir, mut app, doc) = setup(1);
    let before = tool(&mut app, "doc_info", json!({ "doc": doc }));
    for extra in [
        json!({ "subset": "even" }),
        json!({ "subset": "unknown" }),
        json!({ "pages": [] }),
        json!({ "pages": [0] }),
        json!({ "pages": [2] }),
        json!({ "pages": ["1"] }),
        json!({ "pages": vec![1; 100_001] }),
        json!({ "delete": true }),
    ] {
        let mut args = extra.as_object().unwrap().clone();
        args.insert("doc".into(), json!(doc));
        args.insert("out".into(), json!("must-not-exist.pdf"));
        assert!(matches!(app.call("page_extract_subset", &Value::Object(args)), Err(ToolError::InvalidArgs(_))));
        assert!(!dir.path().join("must-not-exist.pdf").exists());
        assert_eq!(tool(&mut app, "doc_info", json!({ "doc": doc })), before);
    }
}

#[test]
fn separate_subset_outputs_reopen_and_obey_the_root() {
    let (dir, mut app, doc) = setup(4);
    let before = tool(&mut app, "doc_info", json!({ "doc": doc }));
    assert!(app.call("page_extract_subset", &json!({ "doc": doc, "separate": true })).is_err());
    let outside = tempfile::tempdir().unwrap();
    let outside_path = outside.path().join("forbidden");
    assert!(app.call("page_extract_subset", &json!({ "doc": doc, "separate": true, "out_dir": outside_path })).is_err());
    assert!(!outside_path.exists());
    let out = tool(&mut app, "page_extract_subset", json!({ "doc": doc, "subset": "even", "separate": true, "out_dir": "pages" }));
    assert_eq!(out["files"].as_array().unwrap().len(), 2);
    for (page, width) in [(2, 110.0), (4, 130.0)] {
        let path = format!("pages/source-page{page}.pdf");
        assert!(dir.path().join(&path).exists());
        let id = tool(&mut app, "doc_open", json!({ "path": path }))["doc"].as_u64().unwrap();
        assert_eq!(widths(&mut app, id), vec![width]);
    }
    assert_eq!(tool(&mut app, "doc_info", json!({ "doc": doc })), before);
}

#[test]
fn protected_subset_is_refused_without_output_or_source_changes() {
    let (dir, mut app, doc) = setup(3);
    tool(
        &mut app,
        "doc_protect",
        json!({ "doc": doc, "open_password": "open", "permissions_password": "owner", "changes": "any-except-extract", "copy": false }),
    );
    tool(&mut app, "doc_save", json!({ "doc": doc, "path": "restricted.pdf" }));
    let mut reader = Automation::new().with_root(dir.path()).unwrap();
    let locked = tool(&mut reader, "doc_open", json!({ "path": "restricted.pdf", "password": "open" }))["doc"].as_u64().unwrap();
    let before = tool(&mut reader, "doc_info", json!({ "doc": locked }));
    assert_eq!(before["security"]["extract_pages"], false);
    assert!(matches!(
        reader.call("page_extract_subset", &json!({ "doc": locked, "separate": true, "out_dir": "refused" })),
        Err(ToolError::Failed(_))
    ));
    assert!(!dir.path().join("refused").exists());
    assert_eq!(tool(&mut reader, "doc_info", json!({ "doc": locked })), before);
}
