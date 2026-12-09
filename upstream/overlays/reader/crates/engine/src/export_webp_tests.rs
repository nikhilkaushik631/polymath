//! Synthetic lossless WebP export, bounded raster planning, and cancellation regressions.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::{Edit, Session};

fn fixture() -> Arc<Vec<u8>> {
    // Original, font-free test artwork: two coloured rectangles with different crop/rotation.
    let red = "1 0 0 rg 0 0 80 40 re f";
    let green = "0 1 0 rg 0 0 80 40 re f";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 80 40] >>".into(),
        "<< /Type /Page /Parent 2 0 R /Resources << >> /Contents 5 0 R >>".into(),
        "<< /Type /Page /Parent 2 0 R /Resources << >> /CropBox [10 5 70 35] /Rotate 90 /Contents 6 0 R >>".into(),
        format!("<< /Length {} >>\nstream\n{red}\nendstream", red.len()),
        format!("<< /Length {} >>\nstream\n{green}\nendstream", green.len()),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(b"xref\n0 7\n0000000000 65535 f \n");
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Root 1 0 R /Size 7 >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    Arc::new(out)
}

fn decoded_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let img = craft_image_codecs::decode(bytes).unwrap();
    let rgba = img.converted(craft_image_codecs::ChannelLayout::Rgba, craft_image_codecs::SampleType::U8);
    (rgba.width(), rgba.height(), rgba.data().to_vec())
}

#[test]
fn webp_is_lossless_and_unpremultiplies_translucent_pixels() {
    let pixels = [64, 0, 32, 128, 0, 0, 0, 0, 10, 20, 30, 255];
    let encoded = encode_image(3, 1, &pixels, ImageFormat::WebP, 150.0).unwrap();
    assert_eq!(&encoded[..4], b"RIFF");
    assert_eq!(&encoded[8..12], b"WEBP");
    assert!(encoded.windows(4).any(|s| s == b"VP8L"));
    assert_eq!(decoded_rgba(&encoded), (3, 1, vec![128, 0, 64, 128, 0, 0, 0, 0, 10, 20, 30, 255]));
    let (x, y) = craft_image_codecs::decode(&encoded).unwrap().meta.dpi.unwrap();
    assert!((x - 150.0).abs() < 0.01 && (y - 150.0).abs() < 0.01);
    assert_eq!(ImageFormat::WebP.extension(), "webp");
}

#[test]
fn webp_export_matches_displayed_pixels_crop_rotation_and_unsaved_edits() {
    let bytes = fixture();
    let original = bytes.clone();
    let mut session = Session::new();
    let id = session.open("test.pdf", None, bytes, None).unwrap();
    session.apply(id, Edit::RotatePages { pages: vec![0], degrees: 90 }).unwrap();
    let doc = session.get(id).unwrap();
    assert!(doc.dirty);
    let before = doc.bytes.clone();
    let mut exporter = Exporter::new(doc);
    let mut actual = Vec::new();
    exporter
        .images(&[0, 1], 72.0, ImageFormat::WebP, |page, image| {
            actual.push((page, decoded_rgba(&image)));
            Ok(())
        })
        .unwrap();
    assert_eq!((actual[0].1.0, actual[0].1.1), (40, 80));
    assert_eq!((actual[1].1.0, actual[1].1.1), (30, 60));
    for (page, pixels) in actual {
        assert_eq!(pixels, decoded_rgba(&exporter.image(page, 72.0, ImageFormat::Png).unwrap()));
    }
    let doc = session.get(id).unwrap();
    assert!(doc.dirty);
    assert_eq!(doc.bytes, before);
    assert_eq!(doc.saved_bytes(), original);
}

#[test]
fn raster_plans_bound_allocations_and_report_effective_dpi() {
    let letter = image_plan((612.0, 792.0), 150.0, false).unwrap();
    assert!((f64::from(letter.scale) * 72.0 - 150.0).abs() < 0.001);
    let reduced = image_plan((612.0, 792.0), 600.0, false).unwrap();
    assert!(f64::from(reduced.scale) * 72.0 < 600.0);
    assert!(reduced.raster_bytes <= MAX_RASTER_BYTES);
    assert!(reduced.raster_bytes * 8 + MAX_ENCODED_IMAGE <= IMAGE_MEMORY);
    assert!(image_plan((612.0, 792.0), 600.0, true).is_err());
    for size in [(f32::MAX, f32::MAX), (f32::NAN, 20.0), (0.0, 30.0), (100_000.0, 100_000.0)] {
        assert!(image_plan(size, 150.0, false).is_err());
    }
    assert!(image_plan((20.0, 30.0), f64::NAN, false).is_err());
    assert!(raster_bytes(u32::MAX, u32::MAX).is_err());
    assert!(encode_webp(100_000, 100_000, &[], 72.0).is_err());
}

#[test]
fn actual_renderer_geometry_cannot_bypass_the_preallocation_limit() {
    let mut session = Session::new();
    let bytes = session.create_blank(8000.0, 8000.0, 1).unwrap();
    let id = session.open("huge.pdf", None, bytes, None).unwrap();
    let mut source = session.get(id).unwrap().export_source();
    source.sizes = vec![(1.0, 1.0)]; // Public metadata must not bypass the actual raster guard.
    let mut exporter = Exporter::from_source(source);
    let error = exporter.image(0, 72.0, ImageFormat::WebP).unwrap_err();
    assert!(error.contains("memory limit"), "{error}");
}

#[test]
fn cancellation_and_sink_failure_keep_only_completed_outputs() {
    let mut session = Session::new();
    let id = session.open("test.pdf", None, fixture(), None).unwrap();
    let mut exporter = Exporter::new(session.get(id).unwrap());
    let cancel = AtomicBool::new(false);
    let mut written = Vec::new();
    let result = exporter.images_cancellable(&[0, 1], 72.0, ImageFormat::WebP, &|| cancel.load(Ordering::Relaxed), |page, bytes| {
        assert_eq!(&bytes[8..12], b"WEBP");
        written.push(page);
        cancel.store(true, Ordering::Relaxed);
        Ok(())
    });
    assert_eq!(result, Err("cancelled".into()));
    assert_eq!(written, [0]);
    let mut calls = 0;
    assert!(
        exporter
            .images_cancellable(&[0], 72.0, ImageFormat::WebP, &|| true, |_, _| {
                calls += 1;
                Ok(())
            })
            .is_err()
    );
    assert_eq!(calls, 0);
    let result = exporter.images(&[0, 1], 72.0, ImageFormat::WebP, |_, _| Err("disk full".into()));
    assert_eq!(result, Err("disk full".into()));
    assert!(exporter.image(1, 72.0, ImageFormat::WebP).is_ok());
}
