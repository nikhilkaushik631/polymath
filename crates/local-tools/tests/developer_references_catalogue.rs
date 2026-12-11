//! Independent ASCII arithmetic, registry goldens and file-signature evidence.
use polymath_local_tools::{MAX_INPUT_BYTES, Parameters, inspect_mime_bytes, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-developer-references.json"
    ))
    .unwrap()
}

#[test]
fn reference_catalogue_matches_independent_queries_and_filters() {
    let data = catalogue();
    let cases = data["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 40);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let output = run(id, case["input"].as_str().unwrap(), &params)
            .unwrap_or_else(|error| panic!("case {index} {id}: {error}"));
        assert_eq!(output.extension, "json");
        let result: Value = serde_json::from_str(&output.text).unwrap();
        for (pointer, expected) in case["expected"]["fields"].as_object().unwrap() {
            assert_eq!(
                result.pointer(pointer),
                Some(expected),
                "case {index} {id} {pointer}"
            );
        }
    }
}

#[test]
fn reference_catalogue_rejects_invalid_options_codes_and_media_types() {
    let data = catalogue();
    let cases = data["invalidCases"].as_array().unwrap();
    assert_eq!(cases.len(), 15);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let error = run(id, case["input"].as_str().unwrap(), &params).unwrap_err();
        assert!(
            error.contains(case["expectedErrorContains"].as_str().unwrap()),
            "invalid case {index} {id}: {error}"
        );
    }
    for id in [
        "ascii-table",
        "http-status",
        "http-headers-reference",
        "mime-lookup",
    ] {
        assert!(run(id, &"x".repeat(MAX_INPUT_BYTES + 1), &Parameters::new()).is_err());
    }
}

#[test]
fn every_seven_bit_ascii_value_roundtrips_through_each_numeric_representation() {
    for code in 0_u8..=127 {
        for (kind, input) in [
            ("Decimal", code.to_string()),
            ("Hexadecimal", format!("{code:X}")),
            ("Octal", format!("{code:o}")),
            ("Binary", format!("{code:b}")),
            ("Character", char::from(code).to_string()),
        ] {
            let output = run(
                "ascii-table",
                &input,
                &Parameters::from([("query_kind".into(), kind.into())]),
            )
            .unwrap_or_else(|error| panic!("ASCII {code} {kind}: {error}"));
            let data: Value = serde_json::from_str(&output.text).unwrap();
            assert_eq!(data["count"], 1, "ASCII {code} {kind}");
            let row = &data["rows"][0];
            assert_eq!(row["decimal"], code);
            assert_eq!(row["value"], char::from(code).to_string());
            assert_eq!(row["hex"], format!("0x{code:02X}"));
            assert_eq!(row["octal"], format!("{code:03o}"));
            assert_eq!(row["binary"], format!("{code:08b}"));
        }
    }
}

fn detected(bytes: &[u8], name: &str, file_bytes: u64) -> Value {
    let out = inspect_mime_bytes(bytes, name, file_bytes).unwrap();
    assert_eq!(out.extension, "json");
    serde_json::from_str(&out.text).unwrap()
}

#[test]
fn mime_content_evidence_does_not_trust_a_misleading_extension() {
    for (bytes, filename, expected) in [
        (b"%PDF-1.7\n".as_slice(), "renamed.txt", "application/pdf"),
        (
            b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(),
            "renamed.pdf",
            "image/png",
        ),
        (
            b"GIF89a\x01\0\x01\0\x80\0\0".as_slice(),
            "unknown",
            "image/gif",
        ),
        (
            b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0".as_slice(),
            "chapter.epub",
            "application/zip",
        ),
    ] {
        let result = detected(bytes, filename, bytes.len() as u64);
        assert_eq!(result["detection"]["mediaType"], expected, "{filename}");
        assert_eq!(result["detection"]["method"], "signature");
        assert_eq!(result["detection"]["fileName"], filename);
        assert_eq!(result["detection"]["inspectedBytes"], bytes.len());
    }
    let plain = detected(b"Plain text, not a PDF.", "fake.pdf", 22);
    assert_eq!(plain["detection"]["mediaType"], "text/plain");
    assert_eq!(plain["detection"]["method"], "text-heuristic");
    assert_eq!(plain["detection"]["extensionConflict"], true);
    let unknown = detected(&[0, 255, 17, 200, 0, 128, 7], "guess.png", 7);
    assert_eq!(unknown["detection"]["mediaType"], Value::Null);
    assert_eq!(unknown["detection"]["method"], "unknown");
    assert_eq!(unknown["detection"]["extensionConflict"], Value::Null);
}

#[test]
fn mime_text_detection_distinguishes_complete_structures_from_prefixes() {
    let json = br#"{"kind":"sample","values":[1,2]}"#;
    let complete = detected(json, "sample.bin", json.len() as u64);
    assert_eq!(complete["detection"]["mediaType"], "application/json");
    assert_eq!(complete["detection"]["method"], "parsed-text");
    let partial = detected(json, "sample.bin", json.len() as u64 + 100);
    assert_eq!(partial["detection"]["prefixOnly"], true);
    assert_ne!(partial["detection"]["method"], "parsed-text");
    let empty = detected(b"", "empty.png", 0);
    assert_eq!(empty["detection"]["method"], "empty");
    assert_eq!(empty["detection"]["mediaType"], Value::Null);
}
