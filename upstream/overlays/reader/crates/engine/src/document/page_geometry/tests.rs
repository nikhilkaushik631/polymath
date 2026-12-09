use super::*;
use crate::{BoxSpec, Edit, PageBox, Session};
use std::sync::Arc;

/// Synthetic, content-free PDF: no external documents, fonts or assets.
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

fn info(width: f32, height: f32, rotation: u16, label: &str) -> PageInfo {
    PageInfo { width, height, rotation, label: label.into(), crop: [0.0; 4] }
}

fn report(inherited: &str, page: &str, size: [f32; 2], rotation: u16) -> PageGeometry {
    let doc = CosDocument::open(Arc::new(fixture(inherited, &[page]))).unwrap();
    inspect(&doc, &[info(size[0], size[1], rotation, "iv")]).remove(0)
}

#[test]
fn inherited_geometry_applies_rotation_and_user_unit_to_paper_and_crop() {
    for unit in [1.0, 2.0] {
        let row = report(
            "/MediaBox [0 0 612 792] /CropBox [18 36 594 756] /Rotate 90",
            &format!("/UserUnit {unit}"),
            [(720.0 * unit) as f32, (576.0 * unit) as f32],
            90,
        );
        assert_eq!(row.physical_page, 1);
        assert_eq!(row.label, "iv");
        assert_eq!(row.rotation, Some(90));
        assert_eq!(row.user_unit, Some(unit));
        assert_eq!(row.paper_points, Some([792.0 * unit, 612.0 * unit]));
        assert_eq!(row.visible_points, Some([720.0 * unit, 576.0 * unit]));
        assert_eq!(row.raw_crop_box, Some([18.0, 36.0, 594.0, 756.0]));
        assert_eq!(row.unavailable_reason, None);
    }
}

#[test]
fn reversed_coordinates_negative_origins_and_crop_defaults_remain_distinct() {
    let row = report("", "/MediaBox [200 300 -100 -200] /Rotate -90", [500.0, 300.0], 270);
    assert_eq!(row.raw_media_box, Some([200.0, 300.0, -100.0, -200.0]));
    assert_eq!(row.media_box, Some([-100.0, -200.0, 200.0, 300.0]));
    assert_eq!(row.crop_box, row.media_box);
    assert_eq!(row.paper_points, Some([500.0, 300.0]));
    assert!(row.crop_defaulted);
    assert_eq!(row.raw_crop_box, None);
    let clipped = report("/MediaBox [-100 -200 200 300]", "/CropBox [-150 -150 250 250]", [300.0, 400.0], 0);
    assert_eq!(clipped.raw_crop_box, Some([-150.0, -150.0, 250.0, 250.0]));
    assert_eq!(clipped.crop_box, Some([-100.0, -150.0, 200.0, 250.0]));
    assert_eq!(clipped.visible_points, Some([300.0, 400.0]));
    assert!(!clipped.crop_defaulted);
}

#[test]
fn mixed_pages_keep_physical_order_labels_and_individual_sizes() {
    let doc = CosDocument::open(Arc::new(fixture("/MediaBox [0 0 200 300]", &["", "/MediaBox [0 0 400 250]"]))).unwrap();
    let rows = inspect(&doc, &[info(200.0, 300.0, 0, "cover"), info(400.0, 250.0, 0, "i")]);
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].physical_page, rows[0].label.as_str()), (1, "cover"));
    assert_eq!((rows[1].physical_page, rows[1].label.as_str()), (2, "i"));
    assert_eq!(rows[0].paper_points, Some([200.0, 300.0]));
    assert_eq!(rows[1].paper_points, Some([400.0, 250.0]));
    let mismatch = inspect(&doc, &[info(612.0, 792.0, 0, "one")]);
    assert_eq!(mismatch.len(), 1);
    assert!(mismatch[0].unavailable_reason.unwrap().contains("do not match"));
    assert_eq!(mismatch[0].paper_points, None);
}

#[test]
fn leaf_overrides_and_noninherited_user_unit_match_displayed_geometry() {
    let row = report(
        "/MediaBox [0 0 612 792] /CropBox [18 36 594 756] /Rotate 90 /UserUnit 2",
        "/MediaBox [0 0 200 300] /CropBox null /Rotate 180",
        [200.0, 300.0],
        180,
    );
    assert_eq!(row.user_unit, Some(1.0), "UserUnit must not inherit from the page tree");
    assert_eq!(row.rotation, Some(180));
    assert_eq!(row.paper_points, Some([200.0, 300.0]));
    assert_eq!(row.visible_points, row.paper_points);
    assert!(row.crop_defaulted);
    assert_eq!(row.unavailable_reason, None);
}

#[test]
fn renderer_disagreement_never_publishes_unverified_measurements() {
    for (size, rotation) in [([300.0, 200.0], 0), ([200.0, 300.0], 180), ([612.0, 792.0], 0), ([f32::NAN, 300.0], 0), ([200.0, f32::INFINITY], 0)] {
        let row = report("/MediaBox [0 0 200 300]", "", size, rotation);
        assert_eq!(row.paper_points, None);
        assert_eq!(row.visible_points, None);
        assert!(row.unavailable_reason.unwrap().contains("do not match"));
        assert_eq!(row.media_box, Some([0.0, 0.0, 200.0, 300.0]), "Keep source coordinates available for diagnosis");
    }
}

#[test]
fn invalid_geometry_never_becomes_measured_letter_paper() {
    for page in [
        "",
        "/MediaBox [0 0 0 792]",
        "/MediaBox [0 0 0.0001 792]",
        "/MediaBox [0 0 612 792 /extra]",
        "/MediaBox [0 0 612 792] /CropBox [0 0 0 1]",
        "/MediaBox [0 0 612 792] /CropBox [900 900 1000 1000]",
        "/MediaBox [0 0 612 792] /CropBox (bad)",
        "/MediaBox [0 0 612 792] /UserUnit 0",
        "/MediaBox [0 0 612 792] /UserUnit 0.5",
        "/MediaBox [0 0 612 792] /UserUnit 75001",
        "/MediaBox [0 0 612 792] /UserUnit /bad",
        "/MediaBox [0 0 612 792] /UserUnit 99 0 R",
        "/MediaBox [0 0 612 792] /Rotate 99 0 R",
        "/MediaBox [0 0 612 792] /CropBox 99 0 R",
        "/MediaBox [0 0 612 792] /Rotate 45",
        "/MediaBox [0 0 612 792] /Rotate (90)",
        "/MediaBox [0 0 0.5 792]",
    ] {
        let row = report("", page, [612.0, 792.0], 0);
        assert!(row.unavailable_reason.is_some(), "{page}");
        assert_eq!(row.paper_points, None, "{page}");
        assert_eq!(row.visible_points, None, "{page}");
    }
    let valid_letter = report("/MediaBox [0 0 612 792]", "", [612.0, 792.0], 0);
    assert_eq!(valid_letter.paper_points, Some([612.0, 792.0]));
    assert_eq!(valid_letter.unavailable_reason, None);
    assert!(physical_size([0.0, 0.0, f64::MAX, 10.0], 2.0, 0).is_none());
    assert!(!usable_box([f64::NEG_INFINITY, 0.0, f64::INFINITY, 10.0]));
}

#[test]
fn public_report_does_not_edit_and_follows_crop_rotation_and_undo() {
    let mut session = Session::new();
    let id = session.open("geometry.pdf", None, Arc::new(fixture("/MediaBox [0 0 612 792]", &[""])), None).unwrap();
    let doc = session.get(id).unwrap();
    let (bytes, generation, dirty) = (doc.bytes.clone(), doc.edit_generation(), doc.dirty);
    assert_eq!(doc.page_geometry()[0].visible_points, Some([612.0, 792.0]));
    assert_eq!(doc.bytes, bytes);
    assert_eq!((doc.edit_generation(), doc.dirty), (generation, dirty));
    session.apply(id, Edit::SetPageBox { pages: vec![0], which: PageBox::Crop, spec: BoxSpec::Rect([18.0, 36.0, 594.0, 756.0]) }).unwrap();
    assert_eq!(session.get(id).unwrap().page_geometry()[0].visible_points, Some([576.0, 720.0]));
    session.apply(id, Edit::RotatePages { pages: vec![0], degrees: 90 }).unwrap();
    let doc = session.get(id).unwrap();
    let (edited_bytes, edited_generation) = (doc.bytes.clone(), doc.edit_generation());
    let row = &doc.page_geometry()[0];
    assert_eq!(row.paper_points, Some([792.0, 612.0]));
    assert_eq!(row.visible_points, Some([720.0, 576.0]));
    assert_eq!(doc.bytes, edited_bytes);
    assert_eq!(doc.edit_generation(), edited_generation);
    session.undo(id).unwrap();
    assert_eq!(session.get(id).unwrap().page_geometry()[0].visible_points, Some([576.0, 720.0]));
    session.undo(id).unwrap();
    assert_eq!(session.get(id).unwrap().page_geometry()[0].visible_points, Some([612.0, 792.0]));
}
