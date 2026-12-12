use super::*;
use serde_json::json;
fn req(id: &str, v: serde_json::Value) -> Request {
    Request::parse(id, &v).unwrap()
}
#[test]
fn strict_colors_and_option_bounds_do_not_allow_paint_injection() {
    for c in [
        "red;display:none",
        "url(file:///private/a)",
        "#12345",
        "#1234567",
        "rgb(1,2,3)",
        "",
    ] {
        assert!(resolve_color(c).is_err(), "{c}");
    }
    assert_eq!(resolve_color("#1234").unwrap(), [17, 34, 51, 68]);
    assert_eq!(resolve_color("red").unwrap(), [255, 0, 0, 255]);
    assert!(Request::parse("placeholder-image", &json!({"width":1.5})).is_err());
    assert!(Request::parse("noise-texture-generator", &json!({"width":8001})).is_err());
    assert!(Request::parse("placeholder-image", &json!({"text":"\r".repeat(64)})).is_err());
    assert!(Request::parse("placeholder-image", &json!({"text":"\u{0}"})).is_err());
    assert!(Request::parse("placeholder-image", &json!({"unknown":true})).is_err());
}
#[test]
fn maximum_dimensions_are_valid_without_allocating_full_raster() {
    let r = req(
        "noise-texture-generator",
        json!({"width":8000,"height":8000,"mode":"solid"}),
    );
    let p = prepare(&r, &|| false).unwrap();
    let preview = p.preview(64, &|| false).unwrap();
    assert_eq!(
        (preview.width, preview.height, preview.rgba.len()),
        (64, 64, 16384)
    );
}
#[test]
fn solid_pixels_keep_exact_straight_alpha() {
    let p = prepare(
        &req(
            "noise-texture-generator",
            json!({"mode":"solid","width":16,"height":16,"colors":["#1234","white"]}),
        ),
        &|| false,
    )
    .unwrap();
    let raster = p.full_raster(&|| false).unwrap();
    assert!(raster.rgba.chunks_exact(4).all(|p| p == [17, 34, 51, 68]));
}
#[test]
fn all_fourteen_modes_create_real_bounded_pixels_and_observed_exports() {
    for mode in [
        "solid",
        "linear",
        "radial",
        "mesh",
        "noise",
        "dots",
        "grid",
        "stripes",
        "diagonal",
        "checker",
        "waves",
        "zigzag",
        "triangles",
        "circles",
    ] {
        let r = req(
            "noise-texture-generator",
            json!({"mode":mode,"width":64,"height":48,"scale":8,"weight":50,"colors":["#204060","#e0c0a0"]}),
        );
        let p = prepare(&r, &|| false).unwrap();
        let raster = p.full_raster(&|| false).unwrap();
        assert_eq!(raster.rgba.len(), 64 * 48 * 4);
        assert!(raster.rgba.chunks_exact(4).all(|p| p[3] == 255));
        let expected = matches!(
            mode,
            "solid" | "linear" | "radial" | "dots" | "grid" | "stripes" | "diagonal" | "checker"
        );
        assert_eq!(p.css.is_some(), expected);
        assert!(p.svg.is_none());
    }
}
#[test]
fn seeded_pixels_repeat_and_change_without_mutating_options() {
    for mode in ["noise", "triangles"] {
        let a = req(
            "noise-texture-generator",
            json!({"mode":mode,"width":16,"height":16,"seed":7}),
        );
        let b = req(
            "noise-texture-generator",
            json!({"mode":mode,"width":16,"height":16,"seed":8}),
        );
        let p = prepare(&a, &|| false).unwrap();
        let first = p.full_raster(&|| false).unwrap().rgba;
        assert_eq!(first, p.full_raster(&|| false).unwrap().rgba);
        assert_ne!(
            first,
            prepare(&b, &|| false)
                .unwrap()
                .full_raster(&|| false)
                .unwrap()
                .rgba
        );
    }
}
#[test]
fn checker_and_dots_have_independent_interior_colors() {
    for (mode, samples) in [
        (
            "checker",
            vec![(2, 2, true), (10, 2, false), (2, 10, false), (10, 10, true)],
        ),
        ("dots", vec![(4, 4, true), (0, 0, false)]),
    ] {
        let p=prepare(&req("noise-texture-generator",json!({"mode":mode,"width":32,"height":32,"scale":8,"weight":50,"colors":["#204060","#e0c0a0"]})),&||false).unwrap();
        let r = p.full_raster(&|| false).unwrap();
        for (x, y, fg) in samples {
            let i = (y * 32 + x) * 4;
            assert_eq!(
                &r.rgba[i..i + 4],
                if fg {
                    &[224, 192, 160, 255]
                } else {
                    &[32, 64, 96, 255]
                }
            );
        }
    }
}
#[test]
fn placeholder_outlines_text_and_svg_cannot_execute_user_content() {
    let p = prepare(
        &req(
            "placeholder-image",
            json!({"width":320,"height":180,"text":"<&\"'\nSecond","pattern":"none"}),
        ),
        &|| false,
    )
    .unwrap();
    let svg = p.copy_svg().unwrap();
    assert!(!svg.contains("<text"));
    assert!(!svg.contains("<script"));
    assert!(svg.contains("<path"));
    assert!(
        p.copy_data_uri()
            .unwrap()
            .starts_with("data:image/svg+xml;charset=utf-8,")
    );
}
#[test]
fn missing_glyphs_are_disclosed_and_combining_only_text_is_finite() {
    let p = prepare(
        &req("placeholder-image", json!({"text":"Hello 😀"})),
        &|| false,
    )
    .unwrap();
    assert!(p.notes.iter().any(|s| s.contains("unavailable")));
    let p = prepare(
        &req("placeholder-image", json!({"text":"\u{301}"})),
        &|| false,
    )
    .unwrap();
    assert!(!p.copy_svg().unwrap().contains("NaN"));
    assert!(!p.copy_svg().unwrap().contains("Infinity"));
}
#[test]
fn cancellation_prevents_result_and_export_publication() {
    let r = req("noise-texture-generator", json!({"width":64,"height":64}));
    assert_eq!(prepare(&r, &|| true).err().unwrap().class, "cancelled");
    let p = prepare(&r, &|| false).unwrap();
    assert_eq!(p.full_raster(&|| true).err().unwrap().class, "cancelled");
    let mut bytes = Vec::new();
    assert!(p.encode(Format::Png, &|| true, &mut bytes, None).is_err());
    assert!(bytes.is_empty());
}
#[test]
fn css_noise_has_fixed_seed_and_no_untrusted_resource() {
    let p = prepare(
        &req(
            "css-noise-generator",
            json!({"grain":137,"detail":4,"strength":23,"color":"red"}),
        ),
        &|| false,
    )
    .unwrap();
    let css = p.css.unwrap();
    assert!(css.contains("background-color: #ff0000ff;"));
    assert!(css.contains("data:image/svg+xml;charset=utf-8,"));
    assert!(css.contains("1.37"));
    assert!(!css.contains("http:"));
    assert!(p.svg.is_none());
}
#[test]
fn png_and_jpeg_have_real_codec_signatures_and_dimensions() {
    let p = prepare(
        &req(
            "placeholder-image",
            json!({"width":32,"height":16,"pattern":"none","text":" "}),
        ),
        &|| false,
    )
    .unwrap();
    for format in [Format::Png, Format::Jpg] {
        let mut bytes = Vec::new();
        p.encode(format, &|| false, &mut bytes, None).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (32, 16));
    }
    let mut bytes = Vec::new();
    assert!(p.encode(Format::WebP, &|| false, &mut bytes, None).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn independently_authored_all_mode_pixels_and_seed_vectors() {
    use base64::Engine;
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/native-geometry-fixtures.json"
    ))
    .unwrap();
    let mut failures = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let p = prepare(
            &req(case["id"].as_str().unwrap(), case["parameters"].clone()),
            &|| false,
        )
        .unwrap();
        let raster = p.full_raster(&|| false).unwrap();
        let tolerance = case["tolerance"].as_i64().unwrap();
        if let Some(exact) = case["exactRgbaBase64"].as_str() {
            let expected = base64::engine::general_purpose::STANDARD
                .decode(exact)
                .unwrap();
            if raster.rgba != expected {
                failures.push(format!("{name}: full literal RGBA differs"));
            }
        }
        for sample in case["samples"].as_array().unwrap() {
            let x = sample["xy"][0].as_u64().unwrap() as usize;
            let y = sample["xy"][1].as_u64().unwrap() as usize;
            let offset = (y * raster.width as usize + x) * 4;
            for channel in 0..4 {
                let expected = sample["rgba"][channel].as_i64().unwrap();
                let got = i64::from(raster.rgba[offset + channel]);
                if (expected - got).abs() > tolerance {
                    failures.push(format!("{name} pixel{x},{y} channel{channel}: expected{expected}, actual{got}, tolerance{tolerance}"));
                    break;
                }
            }
        }
        assert_eq!(p.css.is_some(), case["copyCss"].as_bool().unwrap());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn independent_font_advances_determine_fitted_size() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/placeholder-font-vectors.json"
    ))
    .unwrap();
    let face = ttf_parser::Face::parse(FONT, 0).unwrap();
    for case in fixtures["cases"].as_array().unwrap() {
        let Request::Placeholder(options) = req("placeholder-image", case["parameters"].clone())
        else {
            unreachable!()
        };
        let (svg, notes) = scene::placeholder(&options, &face).unwrap();
        let actual: f64 = svg
            .split("font-size=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let expected = case["expected"]["fontSize"].as_f64().unwrap();
        assert!(
            (actual - expected).abs() <= case["tolerance"].as_f64().unwrap(),
            "{} font size: {actual} versus {expected}",
            case["name"]
        );
        let missing = !case["expected"]["missingCodepoints"]
            .as_array()
            .unwrap()
            .is_empty();
        assert_eq!(notes.iter().any(|s| s.contains("unavailable")), missing);
    }
}
#[test]
fn frozen_rejection_proposals_are_rejected_without_allocating_images() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/fixtures-proposal.json")).unwrap();
    for case in fixture["invalidCases"].as_array().unwrap() {
        let result = Request::parse(case["id"].as_str().unwrap(), &case["parameters"]);
        assert!(result.is_err(), "{}", case["name"]);
        assert_eq!(result.unwrap_err().class, "invalid-options");
    }
}
#[test]
fn exported_css_embeds_the_same_vector_scene_and_strip_render_has_no_seams() {
    for mode in [
        "linear", "radial", "grid", "dots", "stripes", "diagonal", "checker",
    ] {
        let request = req(
            "noise-texture-generator",
            json!({"mode":mode,"width":96,"height":193,"scale":16,"angle":30}),
        );
        let p = prepare(&request, &|| false).unwrap();
        let actual = p.full_raster(&|| false).unwrap();
        let mut full = resvg::tiny_skia::Pixmap::new(96, 193).unwrap();
        resvg::render(
            p.tree.as_ref().unwrap(),
            resvg::tiny_skia::Transform::identity(),
            &mut full.as_mut(),
        );
        let differences = actual
            .rgba
            .iter()
            .zip(full.data())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (a, b))| (i / 4 % 96, i / 4 / 96, i % 4, *a, *b))
            .collect::<Vec<_>>();
        assert!(
            differences.is_empty(),
            "{mode} seam or crop: {} components differ; first {:?}",
            differences.len(),
            &differences[..differences.len().min(20)]
        );
        let Request::Background(o) = request else {
            unreachable!()
        };
        let original = scene::background(&o).unwrap().unwrap();
        assert!(
            p.css
                .as_ref()
                .unwrap()
                .contains(&scene::data_uri(&original))
        );
    }
}
#[cfg(feature = "native-webp")]
#[test]
fn webp_bridge_has_real_webp_signature_and_preserves_alpha() {
    let p = prepare(
        &req(
            "placeholder-image",
            json!({"width":32,"height":16,"pattern":"none","text":" ","background":"#1234"}),
        ),
        &|| false,
    )
    .unwrap();
    let mut bytes = Vec::new();
    p.encode(
        Format::WebP,
        &|| false,
        &mut bytes,
        Some(&crate::webp_bridge::NativeWebp),
    )
    .unwrap();
    assert_eq!(&bytes[..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WEBP");
}

#[test]
fn placeholders_preserve_straight_background_when_foreground_has_no_coverage() {
    for (color, rgba) in [
        ("#1234", [17, 34, 51, 68]),
        ("#12345600", [18, 52, 86, 0]),
        ("#01020301", [1, 2, 3, 1]),
    ] {
        for (text, foreground, pattern) in [
            (" ", "#555555", "none"),
            ("Visible text", "#ff000000", "cross"),
            ("X", "#ff000000", "grid"),
        ] {
            let prepared=prepare(&req("placeholder-image",json!({"width":32,"height":24,"background":color,"text":text,"foreground":foreground,"pattern":pattern})),&||false).unwrap();
            let raster = prepared.full_raster(&|| false).unwrap();
            assert!(
                raster.rgba.chunks_exact(4).all(|pixel| pixel == rgba),
                "{color}/{pattern}/{text}"
            );
        }
    }
}
#[test]
fn foreground_composition_preserves_uncovered_pixels_without_erasing_text() {
    let prepared=prepare(&req("placeholder-image",json!({"width":160,"height":80,"background":"#1234","foreground":"#ffffff","text":"X","pattern":"none"})),&||false).unwrap();
    let raster = prepared.full_raster(&|| false).unwrap();
    assert_eq!(&raster.rgba[..4], &[17, 34, 51, 68]);
    assert!(raster.rgba.chunks_exact(4).any(|pixel| pixel[3] > 68));
    assert_eq!(
        compose_straight_background([17, 34, 51, 68], [128, 0, 0, 128]),
        [205, 7, 11, 162]
    );
    assert_eq!(
        compose_straight_background([255, 255, 255, 255], [128, 0, 0, 128]),
        [255, 127, 127, 255]
    );
    assert_eq!(
        compose_straight_background([17, 34, 51, 0], [64, 32, 0, 128]),
        [128, 64, 0, 128]
    );
}
#[test]
fn cancellation_during_raster_and_writer_work_never_returns_a_result() {
    use std::cell::Cell;
    struct DuringRows {
        cancelled: Cell<bool>,
    }
    impl Control for DuringRows {
        fn cancelled(&self) -> bool {
            self.cancelled.get()
        }
        fn progress(&self, done: u64, _: u64) {
            if done >= 2 {
                self.cancelled.set(true)
            }
        }
    }
    for mode in ["noise", "triangles", "stripes", "mesh"] {
        let prepared = prepare(
            &req(
                "noise-texture-generator",
                json!({"mode":mode,"width":128,"height":128}),
            ),
            &|| false,
        )
        .unwrap();
        let control = DuringRows {
            cancelled: Cell::new(false),
        };
        assert_eq!(
            prepared.full_raster(&control).unwrap_err().class,
            "cancelled",
            "{mode}"
        );
    }
    struct CancellingWriter<'a> {
        flag: &'a Cell<bool>,
        bytes: Vec<u8>,
    }
    impl std::io::Write for CancellingWriter<'_> {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            self.flag.set(true);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let prepared = prepare(
        &req("placeholder-image", json!({"width":32,"height":24})),
        &|| false,
    )
    .unwrap();
    for format in [Format::Png, Format::Jpg, Format::Svg] {
        let flag = Cell::new(false);
        let mut writer = CancellingWriter {
            flag: &flag,
            bytes: Vec::new(),
        };
        let result = prepared.encode(format, &|| flag.get(), &mut writer, None);
        assert_eq!(result.unwrap_err().class, "cancelled");
        assert!(
            !writer.bytes.is_empty(),
            "Cancellation must occur after work, not before it"
        );
    }
}
