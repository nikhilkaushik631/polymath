//! Real Writer session and front-end lifecycle checks for generated documents.
//!
//! This exercises the same public engine/lifecycle APIs used by Polymath's
//! handoff. It does not click the full host's button, switch its workspace, or
//! establish installed-app/native-dialog acceptance.
use polymath_local_tools::documents::{DocumentKind, Draft};
use serde_json::json;
use wordcraft_doc::{Document, StoryRef};
use wordcraft_engine::Session;
use wordcraft_ui_egui::{Services, WordApp};

fn writer() -> (WordApp, egui::Context) {
    let mut app = WordApp::new(
        Session::new(Document::from_text("Existing unsaved work.")),
        Services::default(),
    );
    // No files, preferences, control server or platform host are installed.
    // Explicitly disable AutoSave even when a synthetic path is used below.
    app.autosave = false;
    app.use_host_file_tabs();
    let ctx = egui::Context::default();
    app.logic(&ctx);
    (app, ctx)
}

fn generated(kind: DocumentKind) -> Document {
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/business_documents.json")).unwrap();
    let draft = fixtures["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|case| {
            let text = serde_json::to_string(&case["draft"]).unwrap();
            Draft::from_json(&text).ok()
        })
        .find(|draft| draft.kind() == kind && draft.validate().is_ok())
        .expect("a valid independent fixture for each document kind");
    crate::business_document_render::render(&draft.validate().unwrap()).unwrap()
}

fn receive(app: &mut WordApp, ctx: &egui::Context, document: Document) -> u64 {
    // Deliberately only the public Writer boundary, not a substitute host.
    let id = app.session.add_document(document);
    app.session.dirty = true;
    app.logic(ctx);
    id
}

#[test]
fn business_writer_ten_generated_documents_keep_existing_work_open() {
    let (mut app, ctx) = writer();
    let original = app.session.document_id();
    app.session
        .run("text.insert", &json!({"text": "Edited: "}))
        .unwrap();
    let original_doc = serde_json::to_value(&app.session.doc).unwrap();
    let mut expected = Vec::new();
    for kind in DocumentKind::ALL {
        let document = generated(kind);
        let source = serde_json::to_value(&document).unwrap();
        let id = receive(&mut app, &ctx, document);
        assert_eq!(app.session.document_id(), id);
        assert_eq!(serde_json::to_value(&app.session.doc).unwrap(), source);
        assert!(app.session.path.is_none());
        assert!(app.session.document_dirty(original));
        assert!(app.document_unsaved_in_host(id));
        assert_eq!(app.session.undo_depth(), 0, "fresh {:?} history", kind);
        assert!(!app.session.can_redo());
        expected.push((id, source));
    }
    assert_eq!(app.session.documents().len(), 11);
    for (id, source) in expected {
        app.session.switch_document(id).unwrap();
        app.logic(&ctx);
        assert_eq!(serde_json::to_value(&app.session.doc).unwrap(), source);
        assert!(app.document_unsaved_in_host(id));
    }
    app.session.switch_document(original).unwrap();
    app.logic(&ctx);
    assert_eq!(
        serde_json::to_value(&app.session.doc).unwrap(),
        original_doc
    );
    assert!(app.session.can_undo());
}

#[test]
fn business_writer_handoff_preserves_both_undo_redo_and_selection() {
    let (mut app, ctx) = writer();
    let original = app.session.document_id();
    let before = serde_json::to_value(&app.session.doc).unwrap();
    app.session.path = Some(std::path::PathBuf::from("synthetic-unsaved-source.docx"));
    app.session.file_name = Some("Original work".into());
    app.session
        .run("text.insert", &json!({"text": "Changed: "}))
        .unwrap();
    let edited = serde_json::to_value(&app.session.doc).unwrap();
    let selection = app.session.sel.clone();
    let labels = app.session.undo_labels();
    let id = receive(&mut app, &ctx, generated(DocumentKind::Invoice));
    let generated_doc = serde_json::to_value(&app.session.doc).unwrap();
    app.session
        .run("text.insert", &json!({"text": "New document edit: "}))
        .unwrap();
    let generated_edit = serde_json::to_value(&app.session.doc).unwrap();
    assert_ne!(generated_edit, generated_doc);
    app.session.switch_document(original).unwrap();
    app.logic(&ctx);
    assert_eq!(serde_json::to_value(&app.session.doc).unwrap(), edited);
    assert_eq!(app.session.sel, selection);
    assert_eq!(app.session.undo_labels(), labels);
    assert_eq!(app.session.file_name.as_deref(), Some("Original work"));
    assert_eq!(
        app.session.path.as_deref(),
        Some(std::path::Path::new("synthetic-unsaved-source.docx"))
    );
    assert!(app.session.dirty);
    assert!(app.session.undo());
    assert_eq!(serde_json::to_value(&app.session.doc).unwrap(), before);
    assert!(app.session.can_redo());
    // Park an actual redo stack while another document is edited and undone.
    app.session.switch_document(id).unwrap();
    app.logic(&ctx);
    assert_eq!(
        serde_json::to_value(&app.session.doc).unwrap(),
        generated_edit
    );
    assert!(app.session.undo());
    assert_eq!(
        serde_json::to_value(&app.session.doc).unwrap(),
        generated_doc
    );
    app.session.switch_document(original).unwrap();
    app.logic(&ctx);
    assert!(app.session.redo());
    assert_eq!(serde_json::to_value(&app.session.doc).unwrap(), edited);
    app.session.switch_document(id).unwrap();
    app.logic(&ctx);
    assert!(app.session.redo());
    assert_eq!(
        serde_json::to_value(&app.session.doc).unwrap(),
        generated_edit
    );
}

#[test]
fn business_writer_host_close_boundary_refuses_unsaved_generated_and_parked_documents() {
    let (mut app, ctx) = writer();
    let original = app.session.document_id();
    app.session
        .run("text.insert", &json!({"text": "Retain me: "}))
        .unwrap();
    let expected = app.session.doc.plain_text(StoryRef::Body);
    let id = receive(&mut app, &ctx, generated(DocumentKind::PackingSlip));
    assert!(app.has_unsaved_documents_in_host());
    assert!(app.close_document_in_host(original, false).is_err());
    assert!(app.close_document_in_host(id, false).is_err());
    assert_eq!(app.session.document_id(), id);
    assert_eq!(app.session.documents().len(), 2);
    app.close_document_in_host(id, true).unwrap();
    assert!(!app.session.is_open(id));
    assert!(app.session.is_open(original));
    app.session.switch_document(original).unwrap();
    app.logic(&ctx);
    assert_eq!(app.session.doc.plain_text(StoryRef::Body), expected);
    assert!(app.document_unsaved_in_host(original));
    assert!(app.session.can_undo());
}
