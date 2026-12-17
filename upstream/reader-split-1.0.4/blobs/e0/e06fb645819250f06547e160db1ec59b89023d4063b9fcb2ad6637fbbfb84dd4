use super::*;
use crate::tests::{fixture, page_texts};
use std::sync::Arc;

fn scans() -> [CombineSource; 2] {
    [("Fronts".into(), Arc::new(fixture(3)), None), ("Backs".into(), Arc::new(fixture(3)), None)]
}

#[test]
fn interleave_plan_preserves_selection_order_and_reverses_backs_only() {
    let options = InterleaveOptions::default();
    assert_eq!(interleave_plan(&[2, 0], &[1, 3], options).unwrap(), [(0, 2), (1, 1), (0, 0), (1, 3)]);
    assert_eq!(interleave_plan(&[2, 0], &[1, 3], InterleaveOptions { reverse_back: true, ..options }).unwrap(), [(0, 2), (1, 3), (0, 0), (1, 1)]);
    assert_eq!(interleave_plan(&[0], &[0], options).unwrap(), [(0, 0), (1, 0)]);
}

#[test]
fn interleave_plan_requires_explicit_remainder_and_bounds_allocations() {
    let options = InterleaveOptions::default();
    assert!(interleave_plan(&[0, 1], &[0], options).is_err());
    assert!(interleave_plan(&[], &[0], options).is_err());
    assert!(interleave_plan(&[0], &[], options).is_err());
    assert!(interleave_plan(&[usize::MAX], &[0], options).is_err());
    assert!(interleave_plan(&vec![0; MAX_INTERLEAVE_PAGES], &[0], options).is_err());
    let options = InterleaveOptions { reverse_back: true, append_remainder: true };
    assert_eq!(interleave_plan(&[0], &[0, 1, 2], options).unwrap(), [(0, 0), (1, 2), (1, 1), (1, 0)]);
    assert_eq!(interleave_plan(&[0, 1, 2], &[0], options).unwrap(), [(0, 0), (1, 0), (0, 1), (0, 2)]);
}

#[test]
fn interleave_reopens_with_one_bookmark_per_source_and_unchanged_inputs() {
    let mut session = Session::new();
    let sources = scans();
    let before = [sources[0].1.clone(), sources[1].1.clone()];
    let out = session
        .interleave_reporting(&sources, &[None, None], InterleaveOptions { reverse_back: true, append_remainder: false }, FieldConflicts::Rename)
        .unwrap();
    assert!(session.docs().is_empty(), "assembly itself creates no session documents");
    let id = session.open_new("Result", out.bytes).unwrap();
    assert_eq!(page_texts(&session, id), ["Page 1", "Page 3", "Page 2", "Page 2", "Page 3", "Page 1"]);
    let outlines = &session.get(id).unwrap().info.outline;
    assert_eq!(outlines.len(), 2, "grouping avoids one bookmark for every page run");
    assert_eq!([sources[0].1.clone(), sources[1].1.clone()], before);
}

#[test]
fn interleave_ranges_reject_invalid_empty_and_excessive_input() {
    let mut sources = scans();
    let session = Session::new();
    for range in ["0", "4", ",;", "1-3,1-3,".repeat(1000).as_str()] {
        sources[0].2 = Some(range.into());
        assert!(session.interleave_reporting(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Rename).is_err(), "{range}");
    }
    sources[0].2 = Some("1,3".into());
    sources[1].2 = Some("2-3".into());
    assert!(session.interleave_reporting(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Rename).is_ok());
    sources[1].1 = Arc::new(b"not a pdf".to_vec());
    assert!(session.interleave_reporting(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Rename).is_err());
    assert!(session.docs().is_empty());
}

#[test]
fn interleave_selection_bounds_count_ranges_and_repeated_expansion() {
    assert_eq!(interleave_selection(4, Some("4-3,1")).unwrap(), [3, 2, 0]);
    assert_eq!(interleave_selection(2, None).unwrap(), [0, 1]);
    for (count, range) in [(0, None), (10_001, None), (4, Some(",;")), (10_000, Some("1-10000,1"))] {
        assert!(interleave_selection(count, range).is_err());
    }
    assert!(interleave_selection(4, Some(&"1,".repeat(2049))).is_err());
}

#[test]
fn interleave_cancellation_produces_no_document_at_every_stage() {
    let session = Session::new();
    let sources = scans();
    for stop_after in 0..15 {
        let mut checks = 0;
        let result = session.interleave_reporting_while(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Rename, || {
            let keep = checks < stop_after;
            checks += 1;
            keep
        });
        if checks > stop_after {
            assert_eq!(result.unwrap_err(), EditError::Cancelled);
        }
        assert!(session.docs().is_empty());
    }
}

fn field_fixture() -> Arc<Vec<u8>> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] >> >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >>",
        "<< /Type /Page /Parent 2 0 R /Annots [4 0 R] >>",
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (ScanName) /V (kept) /Rect [20 20 200 50] /P 3 0 R >>",
    ];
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
    Arc::new(bytes)
}

#[test]
fn interleave_colliding_fields_are_renamed_by_default_and_merge_only_when_requested() {
    let mut session = Session::new();
    let sources = [("Fronts".into(), field_fixture(), None), ("Backs".into(), field_fixture(), None)];
    let out = session.interleave_reporting(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Rename).unwrap();
    assert_eq!(out.renamed_fields, [("ScanName".into(), "ScanName-1".into())]);
    let id = session.open_new("Interleaved", out.bytes).unwrap();
    let names: Vec<_> = session.get(id).unwrap().form.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["ScanName", "ScanName-1"]);
    session.apply(id, crate::Edit::SetFieldValue { name: "ScanName".into(), value: crate::FieldValue::Text("front only".into()) }).unwrap();
    let values: Vec<_> = session.get(id).unwrap().form.iter().map(|field| field.value.clone()).collect();
    assert_eq!(values, [vec!["front only".to_owned()], vec!["kept".to_owned()]], "renamed source fields remain independent");
    let out = session.interleave_reporting(&sources, &[None, None], InterleaveOptions::default(), FieldConflicts::Merge).unwrap();
    assert!(out.renamed_fields.is_empty());
    let id = session.open_new("Merged", out.bytes).unwrap();
    // Merge retains two terminal dictionaries with the same fully-qualified name (the
    // established Combine behavior), rather than collapsing the widget records. Those
    // same-name dictionaries represent one logical field and must share edits.
    let fields = &session.get(id).unwrap().form;
    assert_eq!(fields.iter().map(|field| field.name.as_str()).collect::<Vec<_>>(), ["ScanName", "ScanName"]);
    assert_eq!(fields.iter().flat_map(|field| field.widgets.iter().filter_map(|widget| widget.page)).collect::<Vec<_>>(), [0, 1]);
    session.apply(id, crate::Edit::SetFieldValue { name: "ScanName".into(), value: crate::FieldValue::Text("both sides".into()) }).unwrap();
    let values: Vec<_> = session.get(id).unwrap().form.iter().map(|field| field.value.clone()).collect();
    assert_eq!(values, [vec!["both sides".to_owned()], vec!["both sides".to_owned()]], "explicit merge shares the logical field value");
}
