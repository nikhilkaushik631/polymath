//! Public tool behavior, output reopening and preservation of both scan files.
use pdfcraft_automation::{Automation, Content};
use serde_json::{Value, json};

fn call(app: &mut Automation, name: &str, args: Value) -> Value {
    match app.call(name, &args).unwrap_or_else(|e| panic!("{name}: {e}")).remove(0) {
        Content::Json(value) => value,
        other => panic!("expected JSON: {other:?}"),
    }
}

fn fixture(widths: &[usize]) -> Vec<u8> {
    let kids = (0..widths.len()).map(|i| format!("{} 0 R", i + 3)).collect::<Vec<_>>().join(" ");
    let mut objects = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_owned(), format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", widths.len())];
    objects.extend(widths.iter().map(|width| format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} 200] >>")));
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

fn setup(backs: &[usize]) -> (tempfile::TempDir, Automation) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("fronts.pdf"), fixture(&[100, 120, 140])).unwrap();
    std::fs::write(dir.path().join("backs.pdf"), fixture(backs)).unwrap();
    let app = Automation::new().with_root(dir.path()).unwrap();
    (dir, app)
}

fn widths(app: &mut Automation, id: u64) -> Vec<f64> {
    call(app, "doc_info", json!({"doc":id}))["pages"].as_array().unwrap().iter().map(|p| p["width"].as_f64().unwrap()).collect()
}

#[test]
fn interleave_tool_saves_reopens_in_order_and_preserves_sources() {
    let (dir, mut app) = setup(&[110, 130, 150]);
    let before_front = std::fs::read(dir.path().join("fronts.pdf")).unwrap();
    let before_back = std::fs::read(dir.path().join("backs.pdf")).unwrap();
    let source_id = call(&mut app, "doc_open", json!({"path":"fronts.pdf"}))["doc"].as_u64().unwrap();
    let before = call(&mut app, "doc_info", json!({"doc":source_id}));
    let result =
        call(&mut app, "command_run", json!({"id":"page.interleave","params":{"fronts":"fronts.pdf","backs":"backs.pdf","out":"result.pdf"}}));
    assert!(result["document"].is_null());
    let id = call(&mut app, "doc_open", json!({"path":"result.pdf"}))["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, id), [100., 110., 120., 130., 140., 150.]);
    assert_eq!(call(&mut app, "doc_info", json!({"doc":source_id})), before);
    assert_eq!(std::fs::read(dir.path().join("fronts.pdf")).unwrap(), before_front);
    assert_eq!(std::fs::read(dir.path().join("backs.pdf")).unwrap(), before_back);
}

#[test]
fn interleave_tool_reverses_backs_and_supports_selected_ranges() {
    let (_dir, mut app) = setup(&[150, 130, 110]);
    let result = call(&mut app, "doc_interleave", json!({"fronts":"fronts.pdf","backs":"backs.pdf","reverse_back":true}));
    let id = result["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, id), [100., 110., 120., 130., 140., 150.]);
    let result = call(&mut app, "doc_interleave", json!({"fronts":"fronts.pdf","backs":"backs.pdf","front_pages":"1,3","back_pages":"3,1"}));
    let id = result["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, id), [100., 110., 140., 150.]);
}

#[test]
fn interleave_tool_requires_explicit_remainder_and_refuses_bad_ranges() {
    let (dir, mut app) = setup(&[110]);
    let args = json!({"fronts":"fronts.pdf","backs":"backs.pdf","out":"must-not-exist.pdf"});
    assert!(app.call("doc_interleave", &args).is_err());
    assert!(!dir.path().join("must-not-exist.pdf").exists());
    for range in ["0", "4", ",;", "1-3,".repeat(1500).as_str()] {
        let mut args = args.clone();
        args["front_pages"] = json!(range);
        assert!(app.call("doc_interleave", &args).is_err());
        assert!(!dir.path().join("must-not-exist.pdf").exists());
    }
    let result = call(&mut app, "doc_interleave", json!({"fronts":"fronts.pdf","backs":"backs.pdf","append_remainder":true}));
    let id = result["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, id), [100., 110., 120., 140.]);
}

#[test]
fn interleave_tool_refuses_source_overwrite_existing_output_and_root_escape() {
    let (dir, mut app) = setup(&[110, 130, 150]);
    let before = std::fs::read(dir.path().join("fronts.pdf")).unwrap();
    std::fs::write(dir.path().join("existing.pdf"), b"keep existing").unwrap();
    for out in ["fronts.pdf", "backs.pdf", "existing.pdf", "../forbidden.pdf"] {
        assert!(app.call("doc_interleave", &json!({"fronts":"fronts.pdf","backs":"backs.pdf","out":out})).is_err());
    }
    assert!(app.call("doc_interleave", &json!({"fronts":"../outside.pdf","backs":"backs.pdf"})).is_err());
    assert_eq!(std::fs::read(dir.path().join("fronts.pdf")).unwrap(), before);
    assert_eq!(std::fs::read(dir.path().join("existing.pdf")).unwrap(), b"keep existing");
    assert_eq!(call(&mut app, "doc_list", json!({})), json!({"documents":[]}));
}

#[test]
fn interleave_tool_bounds_file_reads_before_parsing() {
    let (dir, mut app) = setup(&[110, 130, 150]);
    let oversized = std::fs::File::create(dir.path().join("oversized.pdf")).unwrap();
    oversized.set_len(128 * 1024 * 1024 + 1).unwrap(); // Sparse fixture: no large allocation or write.
    let err = app.call("doc_interleave", &json!({"fronts":"oversized.pdf","backs":"backs.pdf","out":"no.pdf"})).unwrap_err();
    assert!(err.to_string().contains("128 MiB"));
    assert!(!dir.path().join("no.pdf").exists());
    assert!(app.call("doc_interleave", &json!({"fronts":".","backs":"backs.pdf"})).is_err());
}

#[test]
fn interleave_tool_honors_encryption_and_copy_permissions() {
    let (dir, mut app) = setup(&[110, 130, 150]);
    let id = call(&mut app, "doc_open", json!({"path":"fronts.pdf"}))["doc"].as_u64().unwrap();
    call(
        &mut app,
        "doc_protect",
        json!({"doc":id,"open_password":"open","permissions_password":"owner","changes":"any-except-extract","copy":false}),
    );
    call(&mut app, "doc_save", json!({"doc":id,"path":"restricted.pdf"}));
    let before = std::fs::read(dir.path().join("restricted.pdf")).unwrap();
    for password in [None, Some("wrong"), Some("open")] {
        let err = app.call("doc_interleave", &json!({"fronts":"restricted.pdf","backs":"backs.pdf","front_password":password,"out":"no.pdf"}));
        assert!(err.is_err());
        assert!(!dir.path().join("no.pdf").exists());
    }
    let result = call(&mut app, "doc_interleave", json!({"fronts":"restricted.pdf","backs":"backs.pdf","front_password":"owner"}));
    let new_id = result["document"]["doc"].as_u64().unwrap();
    assert_eq!(widths(&mut app, new_id), [100., 110., 120., 130., 140., 150.]);
    assert_eq!(std::fs::read(dir.path().join("restricted.pdf")).unwrap(), before);
}

#[test]
fn interleave_invalid_open_option_does_not_write() {
    let (dir, mut app) = setup(&[110, 130, 150]);
    assert!(app.call("doc_interleave", &json!({"fronts":"fronts.pdf","backs":"backs.pdf","out":"no.pdf","open":"yes"})).is_err());
    assert!(!dir.path().join("no.pdf").exists());
}
