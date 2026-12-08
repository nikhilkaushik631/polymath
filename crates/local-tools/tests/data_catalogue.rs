//! Executable acceptance examples, shared with the manual test catalogue.
use polymath_local_tools::{Parameters, run, tools};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Catalogue {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    purpose: String,
    input: String,
    parameters: Parameters,
    extension: String,
    expected: Expected,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Expected {
    Exact { text: String },
    Json { value: Value },
}

fn catalogue() -> Catalogue {
    serde_json::from_str(include_str!("../../../docs/testing/utilities-data.json"))
        .expect("Data acceptance catalogue must be valid JSON")
}

#[test]
fn documented_data_subset_has_one_fixture_per_tool() {
    let cases = catalogue().cases;
    let ids = cases
        .iter()
        .map(|case| case.id.as_str())
        .collect::<BTreeSet<_>>();
    let registered = tools()
        .filter(|tool| matches!(tool.category, "Data" | "Developer"))
        .map(|tool| tool.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        ids.len(),
        cases.len(),
        "Each tool must have one primary example"
    );
    assert_eq!(cases.len(), 30, "preserve the documented data subset");
    assert!(
        ids.is_subset(&registered),
        "data fixtures must name registered data or developer tools"
    );
}

#[test]
fn all_data_catalogue_examples_produce_the_documented_output() {
    for case in catalogue().cases {
        let output = run(&case.id, &case.input, &case.parameters)
            .unwrap_or_else(|error| panic!("{}: {}: {error}", case.id, case.purpose));
        assert_eq!(output.extension, case.extension, "{} export type", case.id);
        match case.expected {
            Expected::Exact { text } => {
                assert_eq!(output.text, text, "{}: {}", case.id, case.purpose);
            }
            Expected::Json { value } => {
                let actual: Value = serde_json::from_str(&output.text)
                    .unwrap_or_else(|error| panic!("{} returned invalid JSON: {error}", case.id));
                assert_eq!(actual, value, "{}: {}", case.id, case.purpose);
            }
        }
    }
}
