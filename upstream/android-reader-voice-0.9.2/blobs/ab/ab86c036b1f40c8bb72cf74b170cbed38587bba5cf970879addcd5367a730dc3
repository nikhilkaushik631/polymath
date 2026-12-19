//! Fixed date stamps through the public tool table, including save, reopen and Undo.

use pdfcraft_automation::{Automation, Content, ToolError};
use pdfcraft_engine::DocId;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

struct Workdir(PathBuf);

impl Workdir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pdfcraft-fixed-date-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Workdir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn call(a: &mut Automation, name: &str, args: Value) -> Value {
    match a.call(name, &args).unwrap_or_else(|error| panic!("{name}: {error}")).remove(0) {
        Content::Json(value) => value,
        other => panic!("{name}: expected JSON, got {other:?}"),
    }
}

fn blank(a: &mut Automation) -> u64 {
    call(a, "doc_create", json!({"from":"blank", "pages":2, "width":612, "height":792}))["doc"].as_u64().unwrap()
}

fn text(a: &mut Automation, doc: u64) -> Vec<String> {
    call(a, "text_extract", json!({"doc":doc}))["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|page| page["text"].as_str().unwrap().trim().to_owned())
        .collect()
}

#[test]
fn literal_dates_preserve_marks_selected_pages_and_undo_after_save() {
    let dir = Workdir::new("literal");
    let mut a = Automation::new().with_root(&dir.0).unwrap().with_clock(|| 0);
    for (index, position) in ["header_left", "header_center", "header_right", "footer_left", "footer_center", "footer_right"].iter().enumerate() {
        let doc = blank(&mut a);
        call(&mut a, "doc_header_footer", json!({"doc":doc,"header_left":"RETAINED", "margins":[150,36,72,72]}));
        let before = text(&mut a, doc);
        let depth = a.session().get(DocId(doc)).unwrap().undo_depth();
        let result = call(
            &mut a,
            "doc_add_date",
            json!({
                "doc":doc,"date":"2028-02-29","position":position,"pages":[2],
                "font":(["Helvetica","Times","Courier"][index % 3]),"font_size":12,
                "margins":[24,24,24,24],"color":"#000000","underline":true
            }),
        );
        assert_eq!(result["date"], "2028-02-29");
        assert!(result["utc_offset_seconds"].is_null());
        assert_eq!(a.session().get(DocId(doc)).unwrap().undo_depth(), depth + 1);
        let stamped = text(&mut a, doc);
        assert_eq!(stamped[0], before[0], "unselected page: {position}");
        assert!(stamped[1].contains("RETAINED") && stamped[1].contains("2028-02-29"), "{position}: {stamped:?}");
        let path = format!("{position}.pdf");
        call(&mut a, "doc_save", json!({"doc":doc,"path":path}));
        let reopened = call(&mut a, "doc_open", json!({"path":path}))["doc"].as_u64().unwrap();
        assert_eq!(text(&mut a, reopened), stamped, "saved literal: {position}");
        call(&mut a, "edit_undo", json!({"doc":doc}));
        assert_eq!(text(&mut a, doc), before, "Undo retains the earlier header: {position}");
        call(&mut a, "edit_redo", json!({"doc":doc}));
        assert_eq!(text(&mut a, doc), stamped);
    }
}

static NOW: AtomicI64 = AtomicI64::new(0);

#[test]
fn default_date_is_captured_in_local_time_and_remains_literal_after_clock_changes() {
    let dir = Workdir::new("captured");
    NOW.store(0, Ordering::SeqCst);
    let mut a = Automation::new().with_root(&dir.0).unwrap().with_wall_clock(|| NOW.load(Ordering::SeqCst), || -18_000);
    let doc = blank(&mut a);
    let result = call(&mut a, "doc_add_date", json!({"doc":doc}));
    assert_eq!(result["date"], "1969-12-31");
    assert_eq!(result["utc_offset_seconds"], -18_000);
    assert_eq!(text(&mut a, doc), ["1969-12-31", "1969-12-31"]);
    NOW.store(864_000, Ordering::SeqCst);
    call(&mut a, "doc_save", json!({"doc":doc,"path":"captured.pdf"}));
    let reopened = call(&mut a, "doc_open", json!({"path":"captured.pdf"}))["doc"].as_u64().unwrap();
    assert_eq!(text(&mut a, reopened), ["1969-12-31", "1969-12-31"]);
    call(&mut a, "edit_undo", json!({"doc":doc}));
    assert_eq!(text(&mut a, doc), ["", ""]);
    call(&mut a, "edit_redo", json!({"doc":doc}));
    assert_eq!(text(&mut a, doc), ["1969-12-31", "1969-12-31"]);
}

#[test]
fn invalid_dates_and_options_leave_the_document_and_history_unchanged() {
    let mut a = Automation::new().with_clock(|| 0);
    let doc = blank(&mut a);
    let depth = a.session().get(DocId(doc)).unwrap().undo_depth();
    let dirty = a.session().get(DocId(doc)).unwrap().dirty;
    let bad = [
        json!({"date":"2027-02-29"}),
        json!({"date":"1900-02-29"}),
        json!({"date":"0000-01-01"}),
        json!({"date":"2028-04-31"}),
        json!({"date":"2028-2-29"}),
        json!({"date":"2028-02-29 "}),
        json!({"date":"<<yyyy-mm-dd>>"}),
        json!({"date":7}),
        json!({"date":"x".repeat(100_000)}),
        json!({"position":"middle"}),
        json!({"pages":[]}),
        json!({"pages":[1,1]}),
        json!({"pages":[3]}),
        json!({"pages":vec![1;10_001]}),
        json!({"font":"Arial"}),
        json!({"font_size":0}),
        json!({"font_size":73}),
        json!({"margins":[0,0,0]}),
        json!({"margins":[0,0,0,721]}),
        json!({"margins":[0,0,-1,0]}),
        json!({"margins":"bad"}),
        json!({"margins":[0,0,"bad",0]}),
        json!({"underline":"yes"}),
    ];
    for mut args in bad {
        args["doc"] = json!(doc);
        assert!(matches!(a.call("doc_add_date", &args), Err(ToolError::InvalidArgs(_))), "{args}");
        let state = a.session().get(DocId(doc)).unwrap();
        assert_eq!((state.undo_depth(), state.dirty), (depth, dirty));
    }
    assert_eq!(text(&mut a, doc), ["", ""]);
}

#[test]
fn unavailable_clock_requires_a_literal_and_permissions_still_apply() {
    let dir = Workdir::new("permissions");
    let mut a = Automation::new().with_root(&dir.0).unwrap().with_wall_clock(|| 0, || 86_400);
    let doc = blank(&mut a);
    assert!(matches!(a.call("doc_add_date", &json!({"doc":doc})), Err(ToolError::Failed(message)) if message.contains("Device date unavailable")));
    assert_eq!(a.session().get(DocId(doc)).unwrap().undo_depth(), 0);
    call(&mut a, "doc_add_date", json!({"doc":doc,"date":"2000-02-29"}));
    call(&mut a, "doc_protect", json!({"doc":doc,"permissions_password":"test-owner","changes":"none"}));
    call(&mut a, "doc_save", json!({"doc":doc,"path":"locked.pdf"}));
    let mut reader = Automation::new().with_root(&dir.0).unwrap().with_clock(|| 0);
    let locked = call(&mut reader, "doc_open", json!({"path":"locked.pdf"}))["doc"].as_u64().unwrap();
    assert!(matches!(reader.call("doc_add_date", &json!({"doc":locked,"date":"2028-02-29"})), Err(ToolError::Failed(_))));
    let state = reader.session().get(DocId(locked)).unwrap();
    assert_eq!(state.undo_depth(), 0);
    assert!(!state.dirty);
}
