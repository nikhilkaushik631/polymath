use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use polymath_local_tools::{
    MAX_SCAN_BYTES, Parameters, ScanResult, run, scan_gray, scan_image_bytes, scan_rgba,
};
use std::io::Cursor;

#[test]
fn scanner_rejects_invalid_dimensions_before_reading_pixels() {
    for (width, height) in [
        (0, 1),
        (1, 0),
        (8193, 1),
        (4001, 4000),
        (u32::MAX, u32::MAX),
    ] {
        assert!(scan_gray(width, height, &[]).is_err());
    }
    assert!(scan_gray(8, 8, &[255; 63]).is_err());
    assert!(scan_rgba(2, 2, vec![255; 15]).is_err());
}
#[test]
fn no_code_is_a_normal_result_and_alpha_is_composited_over_white() {
    let scan = scan_rgba(4, 3, vec![0; 4 * 3 * 4]).unwrap();
    assert_eq!(scan.result.status, "no-code");
    assert!(scan.result.codes.is_empty());
    assert!(scan.preview_rgba.iter().all(|value| *value == 255));
    let restored: ScanResult = serde_json::from_str(&scan.result.output().unwrap().text).unwrap();
    assert_eq!((restored.width, restored.height), (4, 3));
}
#[test]
fn supported_containers_decode_and_preview_stays_bounded() {
    let image =
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(800, 400, Rgba([255, 255, 255, 255])));
    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::WebP,
        ImageFormat::Gif,
        ImageFormat::Bmp,
        ImageFormat::Tiff,
    ] {
        let mut encoded = Cursor::new(Vec::new());
        // JPEG accepts RGB; this still verifies the same no-code image.
        if format == ImageFormat::Jpeg {
            image.to_rgb8().write_to(&mut encoded, format).unwrap();
        } else {
            image.write_to(&mut encoded, format).unwrap();
        }
        let scan = scan_image_bytes(encoded.get_ref()).unwrap();
        assert_eq!(scan.result.status, "no-code", "{format:?}");
        assert_eq!((scan.preview_width, scan.preview_height), (640, 320));
        assert_eq!((scan.result.width, scan.result.height), (800, 400));
    }
}
#[test]
fn malformed_and_oversize_images_are_errors_instead_of_empty_success() {
    assert!(scan_image_bytes(b"not an image").is_err());
    assert!(scan_image_bytes(b"\x89PNG\r\n\x1a\n").is_err());
    assert!(scan_image_bytes(&vec![0; MAX_SCAN_BYTES + 1]).is_err());
    assert!(run("qr-scanner", "not base64", &Parameters::new()).is_err());
    assert!(
        run(
            "qr-scanner",
            "data:text/plain;base64,QQ==",
            &Parameters::new()
        )
        .is_err()
    );
}
#[test]
fn base64_and_data_uri_automation_return_the_same_result() {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(8, 6, Rgba([255, 255, 255, 255])));
    let mut encoded = Cursor::new(Vec::new());
    image.write_to(&mut encoded, ImageFormat::Png).unwrap();
    let payload = STANDARD.encode(encoded.get_ref());
    let plain = run("qr-scanner", &payload, &Parameters::new()).unwrap();
    let uri = run(
        "qr-scanner",
        &format!("data:image/png;base64,{payload}"),
        &Parameters::new(),
    )
    .unwrap();
    assert_eq!(plain, uri);
}

#[test]
fn independent_zxing_fixtures_match_literal_payloads_and_geometry() {
    use sha2::{Digest, Sha256};
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/qr-scanner-independent");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.join("manifest.json")).unwrap()).unwrap();
    for case in manifest["cases"].as_array().unwrap() {
        let name = case["file"].as_str().unwrap();
        if case["format"] == "AVIF" {
            continue;
        } // Existing bounded host adapter is tested separately.
        let bytes = std::fs::read(directory.join(name)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            case["sha256"].as_str().unwrap(),
            "{name}: fixture changed"
        );
        assert_eq!(
            bytes.len() as u64,
            case["bytes"].as_u64().unwrap(),
            "{name}"
        );
        let scanned = scan_image_bytes(&bytes);
        if case["expectedStatus"] == "error" {
            assert!(scanned.is_err(), "{name}");
            continue;
        }
        let scanned = scanned.unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = &scanned.result;
        assert_eq!(
            result.status,
            case["expectedStatus"].as_str().unwrap(),
            "{name}: {:?}",
            result.diagnostics
        );
        assert_eq!(
            result.codes.len() as u64,
            case["expectedCount"].as_u64().unwrap(),
            "{name}"
        );
        let mut actual: Vec<_> = result
            .codes
            .iter()
            .map(|code| code.payload_base64.as_str())
            .collect();
        let mut expected: Vec<_> = case["expectedPayloadBase64"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "{name}");
        for code in &result.codes {
            assert!((1..=40).contains(&code.version), "{name}");
            assert!(["L", "M", "Q", "H"].contains(&code.ecc.as_str()), "{name}");
            assert!((0..=7).contains(&code.mask), "{name}");
            for point in code.corners {
                assert!(
                    point.x >= 0
                        && point.y >= 0
                        && point.x <= result.width as i32
                        && point.y <= result.height as i32,
                    "{name}: {point:?}"
                );
            }
            if let Some(texts) = case["expectedText"].as_array() {
                let index = case["expectedPayloadBase64"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .position(|p| p.as_str() == Some(&code.payload_base64))
                    .unwrap();
                assert_eq!(code.text.as_deref(), texts[index].as_str(), "{name}");
            }
            if let Some(eci) = case["writerRequestedEci"].as_u64() {
                assert!(
                    code.eci_assignments.contains(&(eci as u32)),
                    "{name}: {:?}",
                    code.eci_assignments
                );
            }
            if name == "mirrored.png" {
                assert!(code.mirrored);
            }
            if name == "inverted.png" {
                assert!(code.inverted);
            }
        }
    }
}

#[test]
fn jpeg_exif_orientation_is_applied_before_preview_and_coordinates() {
    let image = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        80,
        40,
        image::Rgb([255, 255, 255]),
    ));
    let mut encoded = Cursor::new(Vec::new());
    image.write_to(&mut encoded, ImageFormat::Jpeg).unwrap();
    // Independent, literal little-endian TIFF IFD0: one SHORT Orientation tag set to 6.
    let exif = b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let mut jpeg = vec![0xff, 0xd8, 0xff, 0xe1];
    jpeg.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
    jpeg.extend_from_slice(exif);
    jpeg.extend_from_slice(&encoded.get_ref()[2..]);
    let scan = scan_image_bytes(&jpeg).unwrap();
    assert!(scan.result.orientation_applied);
    assert_eq!((scan.result.width, scan.result.height), (40, 80));
    assert_eq!((scan.preview_width, scan.preview_height), (40, 80));
}

#[test]
fn large_bright_field_scans_both_polarities_without_false_codes() {
    let result = scan_gray(3000, 3000, &vec![255; 9_000_000]).unwrap();
    assert_eq!(result.status, "no-code");
    assert_eq!(result.candidate_count, 0);
    assert!(result.codes.is_empty());
    assert!(result.diagnostics.is_empty());
}

#[test]
fn exact_pixel_budget_is_admitted_before_pixel_buffer_validation() {
    // No huge allocation is needed to distinguish the dimension gate from
    // the subsequent exact-buffer-length gate.
    assert!(
        scan_gray(4000, 4000, &[])
            .unwrap_err()
            .contains("one byte per pixel")
    );
    assert!(
        scan_gray(4000, 4001, &[])
            .unwrap_err()
            .contains("too large")
    );
}
