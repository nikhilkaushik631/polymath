use super::*;
fn cancel() -> AtomicBool {
    AtomicBool::new(false)
}
fn asymmetric() -> Rgba8 {
    Rgba8 {
        width: 3,
        height: 2,
        data: vec![
            [250, 10, 20, 255],
            [20, 240, 30, 128],
            [30, 40, 230, 0],
            [200, 180, 10, 255],
            [10, 190, 180, 80],
            [170, 10, 190, 255],
        ],
    }
}
fn png(image: &Rgba8) -> Vec<u8> {
    codecs::encode_png(&EncodeImage::rgba8(image), &EncodeMeta::default()).unwrap()
}
fn run(image: &Rgba8, operation: Operation) -> Processed {
    process_bytes(
        &png(image),
        &Options {
            operation,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap()
}
fn decode_output(result: &Processed) -> Rgba8 {
    codecs::decode(
        result.output.as_ref().unwrap(),
        DecodeOptions {
            max_size: None,
            max_pixels: MAX_PIXELS,
        },
    )
    .unwrap()
    .to_srgb8()
}

#[test]
fn png_and_lossless_webp_preserve_straight_alpha_and_signatures() {
    for format in [OutputFormat::Png, OutputFormat::WebP] {
        let source = asymmetric();
        let result = process_bytes(
            &png(&source),
            &Options {
                format,
                ..Default::default()
            },
            &cancel(),
        )
        .unwrap();
        let bytes = result.output.as_ref().unwrap();
        assert_eq!(
            codecs::sniff(bytes),
            Some(if format == OutputFormat::Png {
                Format::Png
            } else {
                Format::WebP
            })
        );
        let decoded = decode_output(&result);
        assert_eq!((decoded.width, decoded.height), (3, 2));
        for (a, b) in source.data.iter().zip(&decoded.data) {
            assert_eq!(a[3], b[3]);
            if a[3] > 0 {
                for c in 0..3 {
                    assert!(a[c].abs_diff(b[c]) <= 1);
                }
            }
        }
    }
}
#[test]
fn resize_interpolates_premultiplied_alpha_without_hidden_blue_bleed() {
    let source = Rgba8 {
        width: 2,
        height: 1,
        data: vec![[255, 0, 0, 255], [0, 0, 255, 0]],
    };
    let result = run(
        &source,
        Operation::Resize {
            width: 3,
            height: 1,
            mode: ResizeMode::Exact,
        },
    );
    let pixels = decode_output(&result).data;
    assert_eq!(pixels[1], [255, 0, 0, 128]);
    let fit = run(
        &asymmetric(),
        Operation::Resize {
            width: 12,
            height: 12,
            mode: ResizeMode::Fit,
        },
    );
    assert_eq!((fit.output_width, fit.output_height), (12, 8));
    let percent = run(&asymmetric(), Operation::ResizePercent { percent: 200.0 });
    assert_eq!((percent.output_width, percent.output_height), (6, 4));
}
#[test]
fn orientation_maps_all_eight_asymmetric_matrices() {
    let source = Rgba8 {
        width: 3,
        height: 2,
        data: (1..=6).map(|v| [v, 0, 0, 255]).collect(),
    };
    let expected: [&[u8]; 8] = [
        &[1, 2, 3, 4, 5, 6],
        &[3, 2, 1, 6, 5, 4],
        &[6, 5, 4, 3, 2, 1],
        &[4, 5, 6, 1, 2, 3],
        &[1, 4, 2, 5, 3, 6],
        &[4, 1, 5, 2, 6, 3],
        &[6, 3, 5, 2, 4, 1],
        &[3, 6, 2, 5, 1, 4],
    ];
    for (i, expected) in expected.iter().enumerate() {
        let result = orient(&source, (i + 1) as u16, &cancel()).unwrap();
        assert_eq!(
            result.data.iter().map(|p| p[0]).collect::<Vec<_>>(),
            *expected
        );
        assert_eq!(
            (result.width, result.height),
            if i >= 4 { (2, 3) } else { (3, 2) }
        );
    }
}
#[test]
fn crop_ratio_rotate_flip_and_invalid_geometry_are_explicit() {
    let source = asymmetric();
    let crop_result = run(
        &source,
        Operation::Crop {
            x: 1,
            y: 0,
            width: 2,
            height: 2,
        },
    );
    assert_eq!(
        decode_output(&crop_result)
            .data
            .iter()
            .map(|p| p[3])
            .collect::<Vec<_>>(),
        vec![128, 0, 80, 255]
    );
    let ratio = run(
        &source,
        Operation::CropRatio {
            numerator: 1,
            denominator: 1,
        },
    );
    assert_eq!((ratio.output_width, ratio.output_height), (2, 2));
    let rotated = run(&source, Operation::Rotate(Rotation::Clockwise90));
    assert_eq!((rotated.output_width, rotated.output_height), (2, 3));
    let flipped = run(&source, Operation::Flip(Flip::Horizontal));
    assert_eq!(decode_output(&flipped).data[0][3], 0);
    assert!(
        process_bytes(
            &png(&source),
            &Options {
                operation: Operation::Crop {
                    x: u32::MAX,
                    y: 0,
                    width: 2,
                    height: 1
                },
                ..Default::default()
            },
            &cancel()
        )
        .is_err()
    );
}
#[test]
fn arbitrary_straightening_expands_transparent_canvas_and_quarter_turns_stay_exact() {
    let source = Rgba8 {
        width: 3,
        height: 2,
        data: vec![[255, 0, 0, 255]; 6],
    };
    let diagonal = run(&source, Operation::RotateAngle { degrees: 45.0 });
    assert_eq!((diagonal.output_width, diagonal.output_height), (4, 4));
    assert!(decode_output(&diagonal).data.iter().any(|p| p[3] < 255));
    let exact = rotate_angle(&source, 90.0, &cancel()).unwrap();
    assert_eq!(exact, orient(&source, 6, &cancel()).unwrap());
}
#[test]
fn jpeg_composites_selected_background_instead_of_silently_whitening() {
    let source = Rgba8 {
        width: 8,
        height: 8,
        data: vec![[0, 255, 0, 0]; 64],
    };
    let result = process_bytes(
        &png(&source),
        &Options {
            format: OutputFormat::Jpeg,
            jpeg_background: [180, 30, 60],
            jpeg_quality: 100,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    assert_eq!(
        codecs::sniff(result.output.as_ref().unwrap()),
        Some(Format::Jpeg)
    );
    let decoded = decode_output(&result);
    for p in decoded.data {
        assert_eq!(p[3], 255);
        for (c, target) in [180_u8, 30, 60].iter().enumerate() {
            assert!(p[c].abs_diff(*target) < 5);
        }
    }
    assert!(result.warnings.iter().any(|s| s.contains("transparency")));
}
#[test]
fn metadata_inspection_reads_real_camera_gps_and_reencoding_removes_it() {
    let original = lightcraft_meta::Metadata {
        make: Some("Synthetic Camera".into()),
        artist: Some("Test Artist".into()),
        gps: Some(lightcraft_meta::Gps {
            latitude: 0.0,
            longitude: 0.0,
            altitude: None,
        }),
        ..Default::default()
    };
    let exif = lightcraft_meta::write_exif(&original);
    let xmp = lightcraft_meta::write_xmp(&original, None);
    let bytes = codecs::encode_png(
        &EncodeImage::rgba8(&asymmetric()),
        &EncodeMeta {
            exif: Some(&exif),
            xmp: Some(&xmp),
            ..Default::default()
        },
    )
    .unwrap();
    let inspected = process_bytes(
        &bytes,
        &Options {
            operation: Operation::Inspect,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    assert!(inspected.output.is_none());
    assert_eq!(inspected.metadata.details["make"], "Synthetic Camera");
    assert_eq!(inspected.metadata.details["artist"], "Test Artist");
    assert_eq!(inspected.metadata.details["gps"]["latitude"], 0.0);
    assert_eq!(inspected.metadata.aspect_ratio, "3:2");
    let stripped = process_bytes(
        &bytes,
        &Options {
            operation: Operation::RemoveMetadata,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    let metadata = lightcraft_meta::embedded(stripped.output.as_ref().unwrap());
    assert!(metadata.exif.is_none() && metadata.xmp.is_none() && metadata.icc.is_none());
    assert_eq!(
        lightcraft_meta::extract(stripped.output.as_ref().unwrap()).gps,
        None
    );
}
#[test]
fn conversion_resize_and_followup_flip_have_declared_order() {
    let result = process_bytes(
        &png(&asymmetric()),
        &Options {
            convert_resize: Some(ResizeSpec {
                width: 6,
                height: 4,
                mode: ResizeMode::Fit,
            }),
            flip: Some(Flip::Vertical),
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    assert_eq!((result.output_width, result.output_height), (6, 4));
    assert_eq!(decode_output(&result).data[0][3], 255);
}
#[test]
fn invalid_bounds_nonfinite_values_malformed_and_cancelled_sources_fail() {
    for operation in [
        Operation::Resize {
            width: 0,
            height: 10,
            mode: ResizeMode::Exact,
        },
        Operation::Resize {
            width: u32::MAX,
            height: u32::MAX,
            mode: ResizeMode::Exact,
        },
        Operation::ResizePercent { percent: f64::NAN },
        Operation::RotateAngle {
            degrees: f64::INFINITY,
        },
        Operation::CropRatio {
            numerator: 0,
            denominator: 1,
        },
    ] {
        assert!(
            process_bytes(
                b"invalid",
                &Options {
                    operation,
                    ..Default::default()
                },
                &cancel()
            )
            .is_err()
        );
    }
    assert!(process_bytes(b"invalid", &Options::default(), &cancel()).is_err());
    assert!(
        process_bytes(
            &png(&asymmetric()),
            &Options::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err()
        .contains("cancelled")
    );
}
#[test]
fn lossy_webp_and_avif_reopen_with_expected_dimensions() {
    let source = Rgba8 {
        width: 16,
        height: 16,
        data: vec![[170, 30, 60, 190]; 256],
    };
    for format in [OutputFormat::WebP, OutputFormat::Avif] {
        let result = process_bytes(
            &png(&source),
            &Options {
                format,
                webp_lossless: false,
                ..Default::default()
            },
            &cancel(),
        )
        .unwrap();
        assert_eq!(
            codecs::sniff(result.output.as_ref().unwrap()),
            Some(if format == OutputFormat::Avif {
                Format::Avif
            } else {
                Format::WebP
            })
        );
        let decoded = decode_output(&result);
        assert_eq!((decoded.width, decoded.height), (16, 16));
        assert!(decoded.data.iter().all(|p| p[3].abs_diff(190) <= 2));
        assert_eq!(
            result.preview.rgba,
            decoded
                .data
                .iter()
                .flat_map(|p| p.iter().copied())
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn watermark_draws_visible_pixels_without_losing_transparency() {
    let source = Rgba8 {
        width: 160,
        height: 60,
        data: vec![[0; 4]; 160 * 60],
    };
    let mark = Watermark {
        text: "Test & <safe>".into(),
        font_size: 12,
        color: [255, 255, 255, 160],
        position: WatermarkPosition::Center,
        margin: 4,
    };
    let result = run(&source, Operation::Watermark(mark.clone()));
    let pixels = decode_output(&result).data;
    assert!(pixels.iter().any(|p| p[3] > 0));
    assert!(pixels.iter().any(|p| p[3] == 0));
    assert!(pixels.iter().all(|p| p[3] <= 161));
    let mut bad = mark;
    bad.text = "\n".into();
    assert!(watermark::validate(&bad).is_err());
}
struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "polymath-image-test-{}-{}",
            std::process::id(),
            EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn output_publication_never_replaces_existing_destination_or_source() {
    let scratch = Scratch::new();
    let source = scratch.0.join("source.png");
    let target = scratch.0.join("output.png");
    let bytes = png(&asymmetric());
    fs::write(&source, &bytes).unwrap();
    publish_new(&source, &target, b"complete output", &cancel()).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"complete output");
    assert!(publish_new(&source, &target, b"replacement", &cancel()).is_err());
    assert!(publish_new(&source, &source, b"replacement", &cancel()).is_err());
    let cancelled_target = scratch.0.join("cancelled.png");
    assert!(
        publish_new(
            &source,
            &cancelled_target,
            b"output",
            &AtomicBool::new(true)
        )
        .is_err()
    );
    assert!(!cancelled_target.exists());
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 2);
}
#[test]
fn staged_archive_publication_is_no_clobber_and_rejects_symlinks() {
    let scratch = Scratch::new();
    let source = scratch.0.join("source.png");
    let stage = scratch.0.join(".stage");
    let target = scratch.0.join("out.zip");
    fs::write(&source, b"source").unwrap();
    fs::write(&stage, b"zip").unwrap();
    publish_staged_new(&stage, &target, std::slice::from_ref(&source), &cancel()).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"zip");
    assert!(publish_staged_new(&stage, &target, std::slice::from_ref(&source), &cancel()).is_err());
    #[cfg(unix)]
    {
        let link = scratch.0.join("link");
        std::os::unix::fs::symlink(&stage, &link).unwrap();
        assert!(
            publish_staged_new(&link, &scratch.0.join("other.zip"), &[source], &cancel()).is_err()
        );
    }
}
#[cfg(unix)]
#[test]
fn special_file_input_is_rejected_before_open() {
    let scratch = Scratch::new();
    let fifo = scratch.0.join("fifo.png");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    assert!(
        process_file(&fifo, &Options::default(), &cancel())
            .unwrap_err()
            .contains("regular")
    );
}

#[test]
fn inspection_ignores_output_transforms_and_preserves_source_preview() {
    let source = asymmetric();
    let bytes = png(&source);
    let plain = process_bytes(
        &bytes,
        &Options {
            operation: Operation::Inspect,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    let transformed = process_bytes(
        &bytes,
        &Options {
            operation: Operation::Inspect,
            flip: Some(Flip::Horizontal),
            convert_resize: Some(ResizeSpec {
                width: 12,
                height: 12,
                mode: ResizeMode::Exact,
            }),
            format: OutputFormat::Jpeg,
            jpeg_background: [0; 3],
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    assert_eq!(plain.preview.rgba, transformed.preview.rgba);
    assert_eq!(
        (transformed.output_width, transformed.output_height),
        (3, 2)
    );
    assert!(transformed.output.is_none());
}

#[test]
fn bounded_avif_api_accepts_fixture_and_rejects_allocation_and_malformed_input() {
    // Existing tiny, attributed codec fixture; no duplicated media asset.
    let bytes = include_bytes!(
        "../../../lightcraft/crates/codecs/tests/fixtures/quad-444-gbr-lossless.avif"
    );
    let options = DecodeOptions {
        max_size: None,
        max_pixels: 33 * 17,
    };
    let decoded = codecs::decode_avif_bounded(bytes, options, 32 * 1024 * 1024).unwrap();
    assert_eq!((decoded.width, decoded.height), (33, 17));
    assert_eq!(decoded.to_srgb8().data.len(), 33 * 17);
    assert!(codecs::decode_avif_bounded(bytes, options, 1024).is_err());
    assert!(codecs::decode_avif_bounded(bytes, options, 0).is_err());
    assert!(codecs::decode_avif_bounded(&bytes[..32], options, 32 * 1024 * 1024).is_err());
    assert!(codecs::decode_avif_bounded(b"not an AVIF", options, 32 * 1024 * 1024).is_err());
}

#[test]
fn effects_grayscale_uses_declared_encoded_srgb_weights_and_preserves_alpha() {
    let mut image = Rgba8 {
        width: 6,
        height: 1,
        data: vec![
            [255, 0, 0, 0],
            [0, 255, 0, 1],
            [0, 0, 255, 127],
            [12, 130, 240, 128],
            [0, 0, 0, 254],
            [255, 255, 255, 255],
        ],
    };
    effects::apply(&mut image, &Operation::Grayscale, &cancel()).unwrap();
    // Hand-derived weighted sums: red 54.213, green 182.376, blue 18.411,
    // mixed 112.8552; black/white are exact. All six original alphas survive.
    assert_eq!(
        image.data,
        vec![
            [54, 54, 54, 0],
            [182, 182, 182, 1],
            [18, 18, 18, 127],
            [113, 113, 113, 128],
            [0, 0, 0, 254],
            [255, 255, 255, 255]
        ]
    );
    let previous = image.clone();
    effects::apply(&mut image, &Operation::Grayscale, &cancel()).unwrap();
    assert_eq!(image, previous, "grayscale pixels remain unchanged");
}

#[test]
fn effects_invert_is_exact_and_self_inverse_including_transparent_pixels() {
    let original = Rgba8 {
        width: 2,
        height: 1,
        data: vec![[0, 127, 255, 0], [12, 130, 240, 153]],
    };
    let mut image = original.clone();
    effects::apply(&mut image, &Operation::Invert, &cancel()).unwrap();
    assert_eq!(image.data, vec![[255, 128, 0, 0], [243, 125, 15, 153]]);
    effects::apply(&mut image, &Operation::Invert, &cancel()).unwrap();
    assert_eq!(image, original);
}

#[test]
fn effects_threshold_equality_and_endpoint_cutoffs_are_explicit() {
    let original = Rgba8 {
        width: 5,
        height: 1,
        data: vec![
            [0, 0, 0, 0],
            [127, 127, 127, 1],
            [128, 128, 128, 128],
            [255, 255, 255, 255],
            [255, 0, 0, 80],
        ],
    };
    for (cutoff, expected) in [
        (0, [255, 255, 255, 255, 255]),
        (128, [0, 0, 255, 255, 0]),
        (255, [0, 0, 0, 255, 0]),
    ] {
        let mut image = original.clone();
        effects::apply(&mut image, &Operation::Threshold { cutoff }, &cancel()).unwrap();
        for (at, pixel) in image.data.iter().enumerate() {
            assert_eq!(&pixel[..3], &[expected[at]; 3]);
            assert_eq!(pixel[3], original.data[at][3]);
        }
    }
}

#[test]
fn effects_posterize_quantization_boundaries_levels_and_identity() {
    let original = Rgba8 {
        width: 4,
        height: 1,
        data: vec![
            [0, 42, 43, 0],
            [127, 128, 212, 1],
            [213, 254, 255, 128],
            [63, 64, 192, 255],
        ],
    };
    let mut four = original.clone();
    effects::apply(&mut four, &Operation::Posterize { levels: 4 }, &cancel()).unwrap();
    assert_eq!(
        four.data,
        vec![
            [0, 0, 85, 0],
            [85, 170, 170, 1],
            [255, 255, 255, 128],
            [85, 85, 170, 255]
        ]
    );
    let mut two = original.clone();
    effects::apply(&mut two, &Operation::Posterize { levels: 2 }, &cancel()).unwrap();
    assert_eq!(two.data[1], [0, 255, 255, 1]);
    let mut three = original.clone();
    effects::apply(&mut three, &Operation::Posterize { levels: 3 }, &cancel()).unwrap();
    assert_eq!(three.data[3], [0, 128, 255, 255]);
    let mut identity = original.clone();
    effects::apply(
        &mut identity,
        &Operation::Posterize { levels: 256 },
        &cancel(),
    )
    .unwrap();
    assert_eq!(identity, original);
    for levels in [0, 1, 257, u16::MAX] {
        let mut unchanged = original.clone();
        assert!(
            effects::apply(&mut unchanged, &Operation::Posterize { levels }, &cancel()).is_err()
        );
        assert_eq!(
            unchanged, original,
            "invalid options must not mutate pixels"
        );
        assert!(
            process_bytes(
                b"not an image",
                &Options {
                    operation: Operation::Posterize { levels },
                    ..Default::default()
                },
                &cancel()
            )
            .unwrap_err()
            .contains("levels")
        );
    }
}

#[test]
fn effects_solarize_applies_per_channel_and_honors_cutoff_equality() {
    let original = Rgba8 {
        width: 2,
        height: 1,
        data: vec![[0, 127, 128, 0], [129, 254, 255, 150]],
    };
    let mut middle = original.clone();
    effects::apply(&mut middle, &Operation::Solarize { cutoff: 128 }, &cancel()).unwrap();
    assert_eq!(middle.data, vec![[0, 127, 127, 0], [126, 1, 0, 150]]);
    let mut high = original.clone();
    effects::apply(&mut high, &Operation::Solarize { cutoff: 255 }, &cancel()).unwrap();
    assert_eq!(high.data, vec![[0, 127, 128, 0], [129, 254, 0, 150]]);
    let mut full = original.clone();
    effects::apply(&mut full, &Operation::Solarize { cutoff: 0 }, &cancel()).unwrap();
    let mut inverted = original;
    effects::apply(&mut inverted, &Operation::Invert, &cancel()).unwrap();
    assert_eq!(full, inverted);
}

#[test]
fn effects_cancel_and_malformed_rasters_leave_pixels_unchanged() {
    for operation in [
        Operation::Grayscale,
        Operation::Invert,
        Operation::Threshold { cutoff: 128 },
        Operation::Posterize { levels: 4 },
        Operation::Solarize { cutoff: 128 },
    ] {
        let mut image = asymmetric();
        let original = image.clone();
        assert!(
            effects::apply(&mut image, &operation, &AtomicBool::new(true))
                .unwrap_err()
                .contains("cancelled")
        );
        assert_eq!(image, original);
    }
    let mut malformed = Rgba8 {
        width: 0,
        height: 1,
        data: vec![],
    };
    assert!(effects::apply(&mut malformed, &Operation::Invert, &cancel()).is_err());
    let mut malformed = Rgba8 {
        width: 2,
        height: 2,
        data: vec![[1, 2, 3, 4]],
    };
    let original = malformed.clone();
    assert!(effects::apply(&mut malformed, &Operation::Invert, &cancel()).is_err());
    assert_eq!(malformed, original);
}

#[test]
fn effects_pipeline_png_export_preserves_dimensions_alpha_and_source_bytes() {
    let source = Rgba8 {
        width: 3,
        height: 1,
        data: vec![[0, 127, 255, 255], [12, 130, 240, 128], [255, 0, 0, 0]],
    };
    let original_bytes = png(&source);
    let mut expected_source = codecs::decode(&original_bytes, DecodeOptions::default())
        .unwrap()
        .to_srgb8();
    assert_eq!(expected_source.width, 3);
    // Independently hand-derived negative of the two visible source pixels.
    expected_source.data = vec![[255, 128, 0, 255], [243, 125, 15, 128], [0, 255, 255, 0]];
    let result = process_bytes(
        &original_bytes,
        &Options {
            operation: Operation::Invert,
            ..Default::default()
        },
        &cancel(),
    )
    .unwrap();
    let decoded = decode_output(&result);
    assert_eq!((result.output_width, result.output_height), (3, 1));
    for (got, expected) in decoded.data.iter().zip(&expected_source.data) {
        assert_eq!(got[3], expected[3]);
        if expected[3] != 0 {
            for channel in 0..3 {
                assert!(got[channel].abs_diff(expected[channel]) <= 1);
            }
        }
    }
    assert_eq!(original_bytes, png(&source));
    assert_eq!(result.preview.width, 3);
    assert!(
        result
            .warnings
            .iter()
            .any(|warning| warning.contains("metadata"))
    );
}

#[test]
fn effects_posterize_ramp_is_monotonic_has_all_levels_and_preserves_endpoints() {
    let source = Rgba8 {
        width: 256,
        height: 1,
        data: (0..=255)
            .map(|value| [value, value, value, value])
            .collect(),
    };
    for levels in 2..=256 {
        let mut image = source.clone();
        effects::apply(&mut image, &Operation::Posterize { levels }, &cancel()).unwrap();
        assert_eq!(image.data[0], [0; 4]);
        assert_eq!(image.data[255], [255; 4]);
        assert!(image.data.windows(2).all(|pair| pair[0][0] <= pair[1][0]));
        assert_eq!(
            image
                .data
                .iter()
                .map(|pixel| pixel[0])
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            usize::from(levels)
        );
        for (at, pixel) in image.data.iter().enumerate() {
            assert_eq!(pixel[0], pixel[1]);
            assert_eq!(pixel[1], pixel[2]);
            assert_eq!(pixel[3], at as u8);
        }
    }
    let mut gray = source.clone();
    effects::apply(&mut gray, &Operation::Grayscale, &cancel()).unwrap();
    assert_eq!(gray, source);
}
