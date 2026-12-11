//! Independent identifier, ECMAScript and calendar fixtures through the public API.
use polymath_local_tools::{Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-developer-ids-time.json"
    ))
    .expect("independent identifier, regex and timestamp fixtures")
}

#[test]
fn developer_ids_time_match_independent_goldens() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().expect("positive cases");
    assert!(
        cases.len() >= 15,
        "cover each workflow and calendar boundaries"
    );
    let mut mismatches = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("tool ID");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("parameters");
        let output = match run(id, case["input"].as_str().unwrap_or(""), &parameters) {
            Ok(output) => output,
            Err(error) => {
                mismatches.push(format!("fixture {index} {id}: {error}"));
                continue;
            }
        };
        if let Some(extension) = case["expectedExtension"].as_str() {
            assert_eq!(output.extension, extension, "fixture {index} extension");
        }
        let expected = &case["expected"];
        match expected["type"].as_str() {
            Some("exact") => assert_eq!(
                output.text,
                expected["text"].as_str().expect("literal output"),
                "fixture {index} {id}"
            ),
            Some("json") => assert_eq!(
                serde_json::from_str::<Value>(&output.text).expect("JSON output"),
                expected["value"],
                "fixture {index} {id}"
            ),
            Some("json_fields") => {
                let value: Value = serde_json::from_str(&output.text).expect("JSON output");
                for (pointer, expected_value) in expected["fields"]
                    .as_object()
                    .expect("literal expected fields")
                {
                    if value.pointer(pointer) != Some(expected_value) {
                        let actual = value
                            .pointer(pointer)
                            .map(Value::to_string)
                            .unwrap_or_default();
                        mismatches.push(format!(
                            "fixture {index} {id}: {pointer}; actual={} expected={}",
                            actual.chars().take(180).collect::<String>(),
                            expected_value
                                .to_string()
                                .chars()
                                .take(180)
                                .collect::<String>()
                        ));
                    }
                }
            }
            Some("identifier_batch") => assert_identifiers(&output.text, &expected["fields"]),
            kind => panic!("fixture {index}: unsupported expectation {kind:?}"),
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn developer_ids_time_reject_invalid_syntax_and_options() {
    let catalogue = catalogue();
    let cases = catalogue["invalidCases"]
        .as_array()
        .expect("negative cases");
    assert!(
        cases.len() >= 10,
        "include syntax, option and time-zone errors"
    );
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("tool ID");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("parameters");
        let result = run(id, case["input"].as_str().unwrap_or(""), &parameters);
        let error = result.unwrap_err();
        assert!(
            !error.trim().is_empty(),
            "fixture {index} {id}: useful error"
        );
        if let Some(fragment) = case["errorContains"].as_str() {
            assert!(error.contains(fragment), "fixture {index} {id}: {error}");
        }
    }
}

fn assert_identifiers(text: &str, expected: &Value) {
    let value: Value = serde_json::from_str(text).expect("identifier JSON");
    let ids = value["ids"].as_array().expect("identifier array");
    assert_eq!(ids.len(), expected["count"].as_u64().unwrap() as usize);
    assert_eq!(value["mode"], expected["mode"]);
    let lines: Vec<&str> = ids.iter().map(|v| v.as_str().expect("string ID")).collect();
    assert_eq!(value["text"].as_str().unwrap(), lines.join("\n"));
    for id in lines {
        if expected["mode"] == "Nano ID" {
            assert_eq!(id.len(), expected["length"].as_u64().unwrap() as usize);
            assert!(
                id.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            );
            continue;
        }
        let braces = expected["braces"].as_bool().unwrap_or(false);
        assert_eq!(id.starts_with('{'), braces);
        assert_eq!(id.ends_with('}'), braces);
        let id = if braces { &id[1..id.len() - 1] } else { id };
        let hyphens = expected["hyphens"].as_bool().unwrap_or(true);
        assert_eq!(id.len(), if hyphens { 36 } else { 32 });
        if hyphens {
            for at in [8, 13, 18, 23] {
                assert_eq!(id.as_bytes()[at], b'-');
            }
        }
        let hex = id.replace('-', "");
        assert_eq!(hex.len(), 32);
        assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()));
        let upper = expected["uppercase"].as_bool().unwrap_or(false);
        assert_eq!(
            hex,
            if upper {
                hex.to_ascii_uppercase()
            } else {
                hex.to_ascii_lowercase()
            }
        );
        let bytes: Vec<u8> = (0..16)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        assert_eq!(bytes[8] & 0xc0, 0x80);
        let version = if expected["mode"] == "UUID v7" { 7 } else { 4 };
        assert_eq!(bytes[6] >> 4, version);
        if version == 7 {
            let millis = u64::from_str_radix(&hex[..12], 16).unwrap();
            assert_eq!(
                millis.to_string(),
                expected["unixMilliseconds"].as_str().unwrap()
            );
        }
    }
}
