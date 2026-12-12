//! Public preview API checked against independently authored geometry and byte fixtures.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use polymath_local_tools::{MAX_OUTPUT_BYTES, Parameters, find, run};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const FIXTURES: &str = include_str!("fixtures/asset_workspaces.json");

fn decode_uri(uri: &str) -> String {
    let encoded = uri
        .strip_prefix("data:image/svg+xml;charset=utf-8,")
        .expect("SVG data URI with explicit UTF-8");
    let mut decoded = Vec::new();
    let mut i = 0;
    while i < encoded.len() {
        if encoded.as_bytes()[i] == b'%' {
            decoded.push(u8::from_str_radix(&encoded[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            decoded.push(encoded.as_bytes()[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).expect("complete UTF-8 SVG")
}

#[test]
fn independent_asset_fixtures_render_real_pngs_and_preserve_supported_vectors() {
    let fixture: Value = serde_json::from_str(FIXTURES).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let id = case["id"].as_str().unwrap();
        let result = run(id, case["input"].as_str().unwrap(), &Parameters::new())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(result.extension, "json", "{name}");
        assert!(result.text.len() <= MAX_OUTPUT_BYTES, "{name}");
        let output: Value = serde_json::from_str(&result.text).unwrap();
        for (pointer, expected) in case["expected"]["fields"].as_object().unwrap() {
            assert_eq!(output.pointer(pointer), Some(expected), "{name}: {pointer}");
        }
        let png = STANDARD
            .decode(output["preview"]["bytesBase64"].as_str().unwrap())
            .unwrap();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{name}");
        let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .unwrap()
            .into_rgba8();
        assert_eq!(
            u64::from(image.width()),
            output["preview"]["width"].as_u64().unwrap()
        );
        assert_eq!(
            u64::from(image.height()),
            output["preview"]["height"].as_u64().unwrap()
        );
        assert_eq!(
            output["preview"]["rgbaSha256"],
            format!("{:x}", Sha256::digest(image.as_raw())),
            "{name}: reported digest must describe decoded PNG bytes"
        );
        if let Some(samples) = case["pixelSamples"].as_array() {
            let tolerance = case["pixelTolerance"].as_u64().unwrap() as i16;
            for sample in samples {
                let x = sample["xy"][0].as_u64().unwrap() as u32;
                let y = sample["xy"][1].as_u64().unwrap() as u32;
                let actual = image.get_pixel(x, y).0;
                for (channel, value) in actual.iter().enumerate() {
                    let expected = sample["rgba"][channel].as_i64().unwrap() as i16;
                    assert!(
                        (i16::from(*value) - expected).abs() <= tolerance,
                        "{name}: ({x},{y}) channel {channel}: {value} vs {expected}"
                    );
                }
            }
        }
        if let Some(uniform) = case["uniformRgba"].as_array() {
            let expected: Vec<_> = uniform.iter().map(|v| v.as_u64().unwrap() as u8).collect();
            assert!(
                image.pixels().all(|pixel| pixel.0.as_slice() == expected),
                "{name}"
            );
        }
        if case["requiresNonuniformPixels"] == true {
            let first = image.get_pixel(0, 0);
            assert!(image.pixels().any(|pixel| pixel != first), "{name}");
        }
        if case["svgExpected"] == true {
            let svg = output["svg"].as_str().expect("placeholder SVG");
            assert_eq!(decode_uri(output["svgDataUri"].as_str().unwrap()), svg);
            let doc = roxmltree::Document::parse(svg).expect("well-formed generated SVG");
            assert_eq!(doc.root_element().tag_name().name(), "svg");
            assert!(
                !doc.descendants().any(|n| n.has_tag_name("text")),
                "{name}: glyphs must be outlined"
            );
        }
        if case["cssExpected"] == true || case.get("cssNoise").is_some() {
            let css = output["css"].as_str().expect("supported CSS output");
            let uri = css
                .split("url(\"")
                .nth(1)
                .unwrap()
                .split("\")")
                .next()
                .unwrap();
            let svg = decode_uri(uri);
            let doc = roxmltree::Document::parse(&svg).expect("CSS embeds real SVG");
            if let Some(noise) = case.get("cssNoise") {
                let turbulence = doc
                    .descendants()
                    .find(|n| n.has_tag_name("feTurbulence"))
                    .unwrap();
                assert_eq!(
                    turbulence.attribute("baseFrequency"),
                    noise["baseFrequency"].as_str()
                );
                assert_eq!(
                    turbulence.attribute("numOctaves"),
                    noise["octaves"].as_str()
                );
                assert_eq!(turbulence.attribute("seed"), Some("0"));
                assert_eq!(turbulence.attribute("stitchTiles"), Some("stitch"));
                let filter = doc
                    .descendants()
                    .find(|n| n.has_tag_name("filter"))
                    .unwrap();
                assert_eq!(filter.attribute("filterUnits"), Some("userSpaceOnUse"));
                assert_eq!(filter.attribute("width"), Some("240"));
                assert_eq!(filter.attribute("height"), Some("240"));
                // Transparent base + black grain: RGB must remain black and alpha
                // cannot exceed the configured opacity, allowing one rounding unit.
                let alpha_max = (noise["strength"].as_u64().unwrap() * 255).div_ceil(100) + 1;
                assert!(
                    image
                        .pixels()
                        .all(|p| p.0[..3] == [0, 0, 0] && u64::from(p.0[3]) <= alpha_max)
                );
                assert!(
                    image.pixels().any(|p| p.0[3] > 0),
                    "{name}: actual grain must be rendered"
                );
            }
        }
    }
}

#[test]
fn independent_asset_rejections_do_not_produce_partial_previews() {
    let fixture: Value = serde_json::from_str(FIXTURES).unwrap();
    for case in fixture["invalidCases"].as_array().unwrap() {
        assert!(
            run(
                case["id"].as_str().unwrap(),
                case["input"].as_str().unwrap(),
                &Parameters::new()
            )
            .is_err(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn registry_defaults_are_deterministic_and_previews_do_not_upscale_or_claim_jpeg_matte() {
    let result = |id, input| {
        serde_json::from_str::<Value>(&run(id, input, &Parameters::new()).unwrap().text).unwrap()
    };
    for id in [
        "css-noise-generator",
        "noise-texture-generator",
        "placeholder-image",
    ] {
        assert_eq!(find(id).unwrap().category, "Design");
        let first = result(id, "{}");
        let second = result(id, "{}");
        assert_eq!(
            first, second,
            "default request must not obtain random entropy"
        );
        assert!(first["preview"]["width"].as_u64().unwrap() <= 128);
        assert!(first["preview"]["height"].as_u64().unwrap() <= 128);
    }
    let request = json!({"options":{"width":16,"height":8,"text":" ","pattern":"none","background":"#1234","format":"JPG"},"previewEdge":1024});
    let output = result("placeholder-image", &request.to_string());
    assert_eq!(output["requestedFormat"], "JPG");
    assert_eq!(output["preview"]["format"], "PNG");
    assert_eq!(output["preview"]["width"], 16);
    assert_eq!(output["preview"]["jpegMatteApplied"], false);
}

#[test]
fn public_asset_api_rejects_external_parameters_and_over_budget_input() {
    assert!(
        run(
            "placeholder-image",
            "{}",
            &Parameters::from([("path".into(), "/synthetic/not-opened".into())])
        )
        .is_err()
    );
    let at_limit = format!("{{}}{}", " ".repeat(65_534));
    assert!(run("css-noise-generator", &at_limit, &Parameters::new()).is_ok());
    assert!(
        run("css-noise-generator", &(at_limit + " "), &Parameters::new())
            .unwrap_err()
            .contains("64 KiB")
    );
}
