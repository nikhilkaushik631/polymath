//! Independently authored HTML/CSS contracts through the public Utilities API.
//! Expected text is never produced by the implementation under test.
use polymath_local_tools::{Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-markup-formatters.json"
    ))
    .expect("independent markup fixture catalogue")
}

#[test]
fn markup_formatters_match_independent_source_and_byte_goldens() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().expect("positive cases");
    assert!(cases.len() >= 90, "cover shared modes and protected syntax");
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("tool ID");
        let name = case["name"].as_str().expect("fixture name");
        let source = case["input"].as_str().expect("literal source");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("options");
        let expected = case["expected"]["text"]
            .as_str()
            .expect("independent literal output");
        assert_eq!(case["expected"]["type"], "exact");
        assert_eq!(
            source.len() as u64,
            case["expectedUtf8Bytes"]["input"].as_u64().unwrap(),
            "fixture {index}: input bytes"
        );
        assert_eq!(
            expected.len() as u64,
            case["expectedUtf8Bytes"]["output"].as_u64().unwrap(),
            "fixture {index}: independent output bytes"
        );
        match run(id, source, &parameters) {
            Ok(output) => {
                if output.text != expected {
                    failures.push(format!(
                        "fixture {index} {id} ({name}): text mismatch; actual {} bytes, expected {} bytes; actual prefix {:?}; expected prefix {:?}",
                        output.text.len(),
                        expected.len(),
                        output.text.chars().take(180).collect::<String>(),
                        expected.chars().take(180).collect::<String>()
                    ));
                }
                if output.extension != case["expectedExtension"].as_str().unwrap() {
                    failures.push(format!("fixture {index} {id} ({name}): extension mismatch"));
                }
            }
            Err(error) => failures.push(format!("fixture {index} {id} ({name}): {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn markup_formatters_reject_malformed_options_and_resource_excess() {
    let catalogue = catalogue();
    let cases = catalogue["invalidCases"]
        .as_array()
        .expect("rejection cases");
    assert!(cases.len() >= 20, "cover grammar and resource failures");
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("tool ID");
        let name = case["name"].as_str().expect("fixture name");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("options");
        match run(id, case["input"].as_str().unwrap(), &parameters) {
            Ok(_) => failures.push(format!(
                "fixture {index} {id} ({name}): unexpectedly accepted"
            )),
            Err(error) if error.trim().is_empty() => {
                failures.push(format!("fixture {index} {id} ({name}): missing diagnostic"));
            }
            Err(_) => {}
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn markup_formatters_are_idempotent_on_independent_expected_outputs() {
    // This checks canonical stability independently of the first run. Exact
    // source-preservation tests remain essential: idempotence alone is not safety.
    let catalogue = catalogue();
    let mut failures = Vec::new();
    for (index, case) in catalogue["cases"].as_array().unwrap().iter().enumerate() {
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("options");
        let expected = case["expected"]["text"].as_str().unwrap();
        match run(case["id"].as_str().unwrap(), expected, &parameters) {
            Ok(output) if output.text == expected => {}
            Ok(_) => failures.push(format!("fixture {index}: expected output is not stable")),
            Err(error) => failures.push(format!(
                "fixture {index}: expected output rejected: {error}"
            )),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
