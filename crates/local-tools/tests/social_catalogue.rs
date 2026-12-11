//! Independent whole-output goldens for the four local social-text operations.
use polymath_local_tools::{MAX_INPUT_BYTES, Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-social-tools.json"
    ))
    .expect("valid independent social fixtures")
}

#[test]
fn social_catalogue_matches_all_70_independent_positive_outputs() {
    let data = catalogue();
    let cases = data["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 70);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let output = run(id, case["input"].as_str().unwrap(), &params)
            .unwrap_or_else(|error| panic!("case {index} {id}: {error}"));
        assert_eq!(
            output.extension, case["expectedExtension"],
            "case {index} {id}"
        );
        if let Some(text) = case.get("expectedEquals") {
            assert_eq!(output.text, text.as_str().unwrap(), "case {index} {id}");
        } else {
            let actual: Value = serde_json::from_str(&output.text).unwrap();
            assert_eq!(actual, case["expectedJson"], "case {index} {id}");
        }
    }
}

#[test]
fn social_catalogue_rejects_bad_options_and_bounds_without_partial_results() {
    let data = catalogue();
    let cases = data["invalidCases"].as_array().unwrap();
    assert_eq!(cases.len(), 14);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let error = run(id, case["input"].as_str().unwrap(), &params).unwrap_err();
        assert!(
            error.contains(case["expectedErrorContains"].as_str().unwrap()),
            "invalid {index} {id}: {error}"
        );
    }
    for id in [
        "caption-formatter",
        "hashtag-formatter",
        "line-break-formatter",
        "thread-splitter",
    ] {
        assert!(run(id, &"x".repeat(MAX_INPUT_BYTES + 1), &Parameters::new()).is_err());
    }
}
