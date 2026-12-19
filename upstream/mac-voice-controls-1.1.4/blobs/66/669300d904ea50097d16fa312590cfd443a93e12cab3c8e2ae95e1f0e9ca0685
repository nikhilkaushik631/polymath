use super::*;

/// Four empty synthetic pages, alternating portrait and landscape, with a proper xref.
fn fixture() -> Vec<u8> {
    let mut objects =
        vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(), "<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R 6 0 R] /Count 4 >>".to_string()];
    for (width, height) in [(200, 300), (300, 200), (200, 300), (300, 200)] {
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << >> >>"));
    }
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

fn app() -> (PdfCraftApp, egui::Context, DocId) {
    let ctx = egui::Context::default();
    PdfCraftApp::install_runtime(&ctx);
    let mut app = PdfCraftApp::for_unit_tests();
    app.open_bytes(&ctx, "rotation.pdf", None, fixture()).unwrap();
    let id = app.active_ids().unwrap().1;
    (app, ctx, id)
}

fn fields(scope: PageScope, subset: Subset, direction: &str, orientation: &str) -> DialogFields {
    let mut fields = DialogFields::new();
    fields.set("pages", PageRangeOptions::field_value(&PageRange { scope, subset, ..PageRange::default() }));
    fields.set("direction", direction);
    fields.set("orientation", orientation);
    fields
}

fn rotations(app: &PdfCraftApp, id: DocId) -> Vec<u16> {
    app.session.get(id).unwrap().info.pages.iter().map(|page| page.rotation).collect()
}

fn confirm(app: &mut PdfCraftApp, ctx: &egui::Context, fields: &DialogFields) {
    let dialog = app.dialogs.get_mut_by_id::<HostedParamDialog>(dialog_id(ROTATE)).unwrap();
    for (key, value) in fields.iter() {
        dialog.set_field(key, value.clone());
    }
    assert!(app.dialogs.confirm_by_id(ctx, dialog_id(ROTATE)));
    app.page_dialogs_pass(ctx);
    assert!(app.rotate_target.is_none());
}

#[test]
fn cancel_and_missing_rotate_target_leave_document_and_history_unchanged() {
    let (mut app, ctx, id) = app();
    let original = app.session.get(id).unwrap().bytes.clone();
    app.open_rotate(&ctx);
    assert!(app.rotate_target.is_some());
    let dialog = app.dialogs.get_mut_by_id::<HostedParamDialog>(dialog_id(ROTATE)).unwrap();
    assert_eq!(PageRangeOptions::value(dialog.fields(), "pages").unwrap().scope, PageScope::All);
    assert!(!app.session.get(id).unwrap().dirty, "opening is not an edit");
    assert!(app.dialogs.cancel_by_id(&ctx, dialog_id(ROTATE)));
    app.page_dialogs_pass(&ctx);
    assert!(app.rotate_target.is_none());
    assert!(!app.finish_rotate(&ctx, &fields(PageScope::All, Subset::All, "90", "both")));
    assert_eq!(app.session.get(id).unwrap().bytes, original);
    assert!(app.session.get(id).unwrap().can_undo().is_none());
}

#[test]
fn rotate_confirmation_rejects_a_different_active_document() {
    let (mut app, ctx, first) = app();
    app.open_rotate(&ctx);
    app.open_bytes(&ctx, "other.pdf", None, fixture()).unwrap();
    let second = app.active_ids().unwrap().1;
    assert_ne!(first, second);
    confirm(&mut app, &ctx, &fields(PageScope::All, Subset::All, "90", "both"));
    for id in [first, second] {
        assert_eq!(rotations(&app, id), [0; 4]);
        assert!(!app.session.get(id).unwrap().dirty);
        assert!(app.session.get(id).unwrap().can_undo().is_none());
    }
}

#[test]
fn rotate_confirmation_rejects_an_edited_origin_without_an_extra_undo_entry() {
    let (mut app, ctx, id) = app();
    app.open_rotate(&ctx);
    assert!(app.apply_edit(&ctx, Edit::RotatePages { pages: vec![0], degrees: 180 }));
    let edited = app.session.get(id).unwrap().bytes.clone();
    confirm(&mut app, &ctx, &fields(PageScope::All, Subset::All, "90", "both"));
    assert_eq!(app.session.get(id).unwrap().bytes, edited);
    app.session.undo(id).unwrap();
    assert_eq!(rotations(&app, id), [0; 4]);
    assert!(app.session.get(id).unwrap().can_undo().is_none());
}

#[test]
fn rotate_uses_opening_selection_and_survives_undo_redo_and_save_reopen() {
    let (mut app, ctx, id) = app();
    let original = app.session.get(id).unwrap().bytes.clone();
    let index = app.active_ids().unwrap().0;
    app.views[index].selected.items = vec![1, 3];
    app.open_rotate(&ctx);
    let dialog = app.dialogs.get_mut_by_id::<HostedParamDialog>(dialog_id(ROTATE)).unwrap();
    assert_eq!(PageRangeOptions::value(dialog.fields(), "pages").unwrap().scope, PageScope::Selection);
    app.views[index].selected.items = vec![0];
    confirm(&mut app, &ctx, &fields(PageScope::Selection, Subset::All, "270", "both"));
    assert_eq!(rotations(&app, id), [0, 270, 0, 270]);
    app.session.undo(id).unwrap();
    assert_eq!(rotations(&app, id), [0; 4]);
    assert!(app.session.get(id).unwrap().can_undo().is_none());
    app.session.redo(id).unwrap();
    assert_eq!(rotations(&app, id), [0, 270, 0, 270]);
    let saved = app.session.save_bytes(id).unwrap();
    app.session.check_save(id, &saved).unwrap();
    let reopened = app.session.open("saved-copy.pdf", None, saved, None).unwrap();
    assert_eq!(rotations(&app, reopened), [0, 270, 0, 270]);
    assert_eq!(original.as_slice(), fixture(), "the original source remains untouched");
}

#[test]
fn rotate_filters_physical_parity_and_orientation_and_refuses_empty_matches() {
    let (mut app, ctx, id) = app();
    app.open_rotate(&ctx);
    confirm(&mut app, &ctx, &fields(PageScope::All, Subset::Even, "90", "portrait"));
    assert!(app.session.get(id).unwrap().can_undo().is_none());
    app.open_rotate(&ctx);
    confirm(&mut app, &ctx, &fields(PageScope::All, Subset::Even, "180", "landscape"));
    assert_eq!(rotations(&app, id), [0, 180, 0, 180]);
}

#[test]
fn reopening_rotate_uses_the_new_origin_and_discards_the_cancelled_target() {
    let (mut app, ctx, first) = app();
    app.open_rotate(&ctx);
    app.open_bytes(&ctx, "other.pdf", None, fixture()).unwrap();
    let second = app.active_ids().unwrap().1;
    app.open_rotate(&ctx);
    // A cancellation result from replacing the first dialog must not cancel this opening.
    app.page_dialogs_pass(&ctx);
    assert_eq!(app.rotate_target.as_ref().unwrap().doc, second);
    confirm(&mut app, &ctx, &fields(PageScope::All, Subset::All, "90", "both"));
    assert_eq!(rotations(&app, first), [0; 4]);
    assert_eq!(rotations(&app, second), [90; 4]);
}
