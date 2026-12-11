//! Independent command, ignore-rule and calendar fixtures through the public API.
use polymath_local_tools::{Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-developer-workflows.json"
    ))
    .expect("independent Developer workflow fixtures")
}

#[test]
fn developer_workflows_match_independent_goldens() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().expect("positive cases");
    assert!(
        cases.len() >= 15,
        "cover each workflow and calendar boundaries"
    );
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("tool ID");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("parameters");
        let output = run(id, case["input"].as_str().unwrap_or(""), &parameters)
            .unwrap_or_else(|error| panic!("fixture {index} {id}: {error}"));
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
                    assert_eq!(
                        value.pointer(pointer),
                        Some(expected_value),
                        "fixture {index} {id}: {pointer}"
                    );
                }
            }
            kind => panic!("fixture {index}: unsupported expectation {kind:?}"),
        }
    }
}

#[test]
fn developer_workflows_reject_invalid_syntax_and_options() {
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
