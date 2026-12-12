//! Independent frozen time calculations and lifecycle checkpoints through public APIs.
use polymath_local_tools::{Parameters, run, time_computations, time_run_request};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const RAW: &str = include_str!("../../../docs/testing/time-workspaces-fixtures.json");
const CATALOGUE: &str = include_str!("../../../docs/testing/utilities-time-tools.json");
const RAW_SHA: &str = "f25776e22107011da93cfa0b7fbd774e51765f6a620352fe11a32708c2fa58ea";
fn raw() -> Value {
    serde_json::from_str(RAW).expect("frozen independent time fixtures")
}
fn catalogue() -> Value {
    serde_json::from_str(CATALOGUE).expect("derived runtime catalogue")
}
fn project_subset(fields: &mut serde_json::Map<String, Value>, path: &str, expected: &Value) {
    if let Some(object) = expected.as_object() {
        for (key, value) in object {
            let escaped = key.replace('~', "~0").replace('/', "~1");
            project_subset(fields, &format!("{path}/{escaped}"), value);
        }
    } else {
        // Arrays and scalar values are exact in the original lifecycle matcher.
        fields.insert(path.to_owned(), expected.clone());
    }
}

#[test]
fn time_workspaces_public_dispatch_matches_128_independent_cases() {
    let document = catalogue();
    let cases = document["cases"].as_array().expect("runtime cases");
    assert_eq!(cases.len(), 128);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("route");
        let parameters: Parameters =
            serde_json::from_value(case["parameters"].clone()).expect("string parameters");
        let output = run(id, case["input"].as_str().expect("input"), &parameters)
            .unwrap_or_else(|error| panic!("case {index} {id}: {error}"));
        assert_eq!(output.extension, "json", "case {index}");
        let actual: Value = serde_json::from_str(&output.text).expect("JSON result");
        let expected = &case["expected"];
        match expected["type"].as_str().expect("expectation type") {
            "json" => assert_eq!(actual, expected["value"], "case {index} {id}"),
            "json_fields" => {
                for (pointer, value) in expected["fields"].as_object().expect("expected fields") {
                    assert_eq!(
                        actual.pointer(pointer),
                        Some(value),
                        "case {index} {id} {pointer}"
                    );
                }
                let count = case["frozenSource"]["expectedSnapshotCount"]
                    .as_u64()
                    .expect("checkpoint count") as usize;
                assert_eq!(
                    actual["snapshots"].as_array().expect("snapshots").len(),
                    count,
                    "case {index} trace length"
                );
            }
            other => panic!("Unsupported independent expectation: {other}"),
        }
    }
}

#[test]
fn time_workspaces_reject_all_57_frozen_invalid_requests_by_class() {
    let document = raw();
    let cases = document["invalidCases"].as_array().expect("rejections");
    assert_eq!(cases.len(), 57);
    for (index, case) in cases.iter().enumerate() {
        let error =
            time_run_request(case["id"].as_str().expect("route"), &case["request"]).unwrap_err();
        assert_eq!(
            error.class,
            case["expectedErrorClass"].as_str().expect("class"),
            "rejection {index}: {}",
            error.message
        );
    }
}

#[test]
fn time_workspaces_initialization_matches_seven_independent_defaults() {
    let document = raw();
    let cases = document["initialCases"]
        .as_array()
        .expect("initializations");
    assert_eq!(cases.len(), 7);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("route");
        if id == "stopwatch" {
            let actual = time_run_request(id, &json!({"mode":case["mode"]}))
                .expect("pure initial timing state");
            for (key, value) in case["expected"].as_object().expect("initial field subset") {
                assert_eq!(
                    actual.get(key),
                    Some(value),
                    "initialization {index}: {key}"
                );
            }
        } else {
            let actual = time_computations::initialize(
                id,
                case["reference"].as_str().expect("explicit reference"),
                case["localZone"].as_str().expect("local zone"),
            )
            .expect("pure explicit initialization");
            assert_eq!(actual, case["expected"], "initialization {index}");
        }
    }
}

#[test]
fn time_workspaces_runtime_expectations_are_only_a_projection_of_frozen_goldens() {
    assert_eq!(format!("{:x}", Sha256::digest(RAW.as_bytes())), RAW_SHA);
    let frozen = raw();
    let derived = catalogue();
    assert_eq!(derived["provenance"]["sha256"], RAW_SHA);
    for case in derived["cases"].as_array().expect("runtime cases") {
        let group = case["frozenSource"]["group"]
            .as_str()
            .expect("original group");
        let index = case["frozenSource"]["index"]
            .as_u64()
            .expect("original index") as usize;
        let original = &frozen[group][index];
        assert_eq!(case["id"], original["id"]);
        if group == "cases" {
            assert_eq!(case["expected"]["value"], original["expected"]);
        } else {
            assert_eq!(group, "stateCases");
            let mut fields = serde_json::Map::new();
            let steps = original["steps"].as_array().expect("original steps");
            for (position, step) in steps.iter().enumerate() {
                project_subset(
                    &mut fields,
                    &format!("/snapshots/{position}"),
                    &step["expected"],
                );
            }
            if let Some(last) = steps.last() {
                project_subset(&mut fields, "", &last["expected"]);
            }
            assert_eq!(case["expected"]["fields"], Value::Object(fields));
            assert_eq!(case["frozenSource"]["expectedSnapshotCount"], steps.len());
        }
    }
}
