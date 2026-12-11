//! Independent whole-output goldens for the two local markup operations.
use polymath_local_tools::{MAX_INPUT_BYTES, Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-markup-tools.json"
    ))
    .expect("valid independent markup fixtures")
}

#[test]
fn markup_catalogue_matches_all_40_independent_positive_outputs() {
    let data = catalogue();
    let cases = data["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 40);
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
fn markup_catalogue_rejects_bad_options_and_bounds_without_partial_results() {
    let data = catalogue();
    let cases = data["invalidCases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let error = run(id, case["input"].as_str().unwrap(), &params).unwrap_err();
        assert!(
            error.contains(case["expectedErrorContains"].as_str().unwrap()),
            "invalid {index} {id}: {error}"
        );
    }
    for id in ["strip-html-tags", "markdown-link-extractor"] {
        assert!(run(id, &"x".repeat(MAX_INPUT_BYTES + 1), &Parameters::new()).is_err());
    }
}
