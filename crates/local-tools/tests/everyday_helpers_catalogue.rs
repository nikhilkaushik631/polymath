//! Registered calendar/time/money helpers checked against independent full-JSON goldens.
use polymath_local_tools::{FieldKind, Parameters, find, run};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const EXPECTED_COUNTS: [(&str, usize); 4] = [
    ("age-calculator", 9),
    ("amount-in-words", 10),
    ("time-calculator", 10),
    ("vat-calculator", 10),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Catalogue {
    schema_version: u32,
    status: String,
    scope: String,
    reference: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Case {
    id: String,
    input: String,
    parameters: Parameters,
    expected_extension: String,
    expected_json: serde_json::Value,
    status: String,
}

fn catalogue() -> Catalogue {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-everyday-helpers.json"
    ))
    .expect("strict candidate fixture schema")
}

#[test]
fn four_registered_helpers_have_exact_unique_contracts_and_39_distinct_goldens() {
    let expected: BTreeSet<_> = EXPECTED_COUNTS.iter().map(|(id, _)| *id).collect();
    let candidate_tools: Vec<_> = EXPECTED_COUNTS
        .iter()
        .map(|(id, _)| find(id).expect("registered helper"))
        .collect();
    let candidate: BTreeSet<_> = candidate_tools.iter().map(|tool| tool.id).collect();
    assert_eq!(candidate_tools.len(), candidate.len());
    assert_eq!(candidate, expected);
    let registered: BTreeSet<_> = polymath_local_tools::tools().map(|tool| tool.id).collect();
    assert_eq!(
        registered.len(),
        242,
        "update explicit registered count with each batch"
    );
    assert!(candidate.is_subset(&registered));
    for tool in candidate_tools {
        assert_eq!(tool.category, "Calculators");
        assert!(tool.input_label.is_empty() && tool.input_hint.is_empty());
        assert!(!tool.name.is_empty() && !tool.description.is_empty());
        assert!((1..=4).contains(&tool.fields.len()));
        let keys: BTreeSet<_> = tool.fields.iter().map(|field| field.key).collect();
        assert_eq!(keys.len(), tool.fields.len(), "{} duplicate field", tool.id);
        for field in tool.fields {
            assert!(!field.key.is_empty() && !field.label.is_empty());
            assert!(field.default.len() <= 128);
            if let FieldKind::Choice(choices) = field.kind {
                assert!(choices.contains(&field.default));
                assert_eq!(choices.iter().collect::<BTreeSet<_>>().len(), choices.len());
            }
        }
    }

    let fixture = catalogue();
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(fixture.status, "registered_source_candidate");
    assert!(!fixture.scope.is_empty() && !fixture.reference.is_empty());
    assert_eq!(fixture.cases.len(), 39);
    let mut counts = BTreeMap::new();
    let mut requests = BTreeSet::new();
    for case in fixture.cases {
        assert_eq!(case.status, "registered_source_candidate");
        assert!(expected.contains(case.id.as_str()));
        assert_eq!(case.input, "", "field-only fixture contract");
        assert_eq!(case.expected_extension, "json");
        assert!(
            case.expected_json
                .as_object()
                .is_some_and(|v| !v.is_empty())
        );
        let tool = find(&case.id).expect("registered helper");
        for (key, value) in &case.parameters {
            let field = tool
                .fields
                .iter()
                .find(|f| f.key == key)
                .expect("declared option");
            assert!(value.len() <= 128);
            if let FieldKind::Choice(choices) = field.kind {
                assert!(choices.contains(&value.as_str()));
            }
        }
        assert!(
            requests.insert((case.id.clone(), case.input, case.parameters)),
            "duplicate request for {}",
            case.id
        );
        *counts.entry(case.id).or_insert(0) += 1;
    }
    assert_eq!(
        counts,
        EXPECTED_COUNTS
            .into_iter()
            .map(|(id, count)| (id.to_owned(), count))
            .collect()
    );
}

#[test]
fn all_39_independent_full_json_goldens_match_registered_output() {
    let mut failures = Vec::new();
    for (index, case) in catalogue().cases.into_iter().enumerate() {
        match run(&case.id, &case.input, &case.parameters) {
            Ok(output) => {
                let actual = serde_json::from_str::<serde_json::Value>(&output.text);
                if output.extension != case.expected_extension
                    || output.text.len() > 8192
                    || actual.as_ref().ok() != Some(&case.expected_json)
                {
                    failures.push(format!("case {index} ({}): extension/size/full JSON contract mismatch; actual={actual:?}, expected={}", case.id, case.expected_json));
                }
            }
            Err(error) => failures.push(format!("case {index} ({}): {error}", case.id)),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
