//! Public-API acceptance cases also serve as the manual Utilities test catalogue.
//! Keep expected values independent of the calculator implementation.
use polymath_local_tools::{Parameters, run, tools};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Catalogue {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    id: String,
    input: String,
    parameters: Parameters,
    expected_contains: Vec<String>,
    expected_equals: Option<String>,
    expected_extension: String,
    #[serde(default)]
    expected_numeric_lines: Vec<NumericLine>,
    how_to_test: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NumericLine {
    prefix: String,
    value: f64,
    absolute_tolerance: f64,
}

fn catalogue() -> Catalogue {
    serde_json::from_str(include_str!("../../../docs/testing/utilities-numbers.json"))
        .expect("valid, machine-readable numeric utility fixtures")
}

#[test]
fn documented_numeric_subset_has_one_fixture_per_tool() {
    let cases = catalogue().cases;
    let ids = cases
        .iter()
        .map(|case| case.id.as_str())
        .collect::<BTreeSet<_>>();
    let registered = tools()
        .filter(|tool| matches!(tool.category, "Calculators" | "Design"))
        .map(|tool| tool.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        cases.len(),
        48,
        "update the acceptance catalogue when adding tools"
    );
    assert_eq!(ids.len(), cases.len(), "fixture IDs must not repeat");
    assert!(
        ids.is_subset(&registered),
        "numeric fixtures must name registered calculator or design tools"
    );
    for case in cases {
        assert!(
            !case.expected_contains.is_empty(),
            "{} lacks output assertions",
            case.id
        );
        assert!(case.expected_contains.iter().all(|value| !value.is_empty()));
        assert!(
            !case.how_to_test.is_empty(),
            "{} lacks manual steps",
            case.id
        );
    }
}

#[test]
fn all_numeric_catalogue_examples_produce_the_documented_results() {
    // Collect all failures so a single incorrect fixture does not hide the rest.
    let mut failures = Vec::new();
    for case in catalogue().cases {
        let output = match run(&case.id, &case.input, &case.parameters) {
            Ok(output) => output,
            Err(error) => {
                failures.push(format!("{}: expected success, got {error}", case.id));
                continue;
            }
        };
        if output.extension != case.expected_extension {
            failures.push(format!(
                "{}: extension {:?}, expected {:?}",
                case.id, output.extension, case.expected_extension
            ));
        }
        if let Some(expected) = case.expected_equals
            && output.text != expected
        {
            failures.push(format!(
                "{}: result {:?}, expected {:?}",
                case.id, output.text, expected
            ));
        }
        for expected in case.expected_contains {
            if !output.text.contains(&expected) {
                failures.push(format!(
                    "{}: missing {expected:?} in {:?}",
                    case.id, output.text
                ));
            }
        }
        for expected in case.expected_numeric_lines {
            let actual = output
                .text
                .lines()
                .find_map(|line| line.strip_prefix(&expected.prefix))
                .and_then(|number| number.parse::<f64>().ok());
            if !actual.is_some_and(|number| {
                number.is_finite() && (number - expected.value).abs() <= expected.absolute_tolerance
            }) {
                failures.push(format!(
                    "{}: {:?} was {:?}, expected {} ± {}",
                    case.id, expected.prefix, actual, expected.value, expected.absolute_tolerance
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} acceptance failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
