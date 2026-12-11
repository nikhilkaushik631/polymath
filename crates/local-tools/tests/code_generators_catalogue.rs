//! Independent payload goldens and published retail checksum examples.
use polymath_local_tools::{Parameters, run};
use serde_json::Value;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-code-generators.json"
    ))
    .unwrap()
}

#[test]
fn code_generators_match_independent_payload_goldens() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().unwrap();
    assert!(cases.len() >= 30);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let parameters: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let output = run(id, case["input"].as_str().unwrap(), &parameters)
            .unwrap_or_else(|error| panic!("fixture {index} {id}: {error}"));
        assert_eq!(output.extension, "json");
        let value: Value = serde_json::from_str(&output.text).unwrap();
        for (pointer, expected) in case["expected"]["fields"].as_object().unwrap() {
            assert_eq!(
                value.pointer(pointer),
                Some(expected),
                "fixture {index}: {pointer}"
            );
        }
        let svg = value["svg"].as_str().unwrap();
        assert!(svg.contains("<svg"));
        for forbidden in [
            "<script",
            "<!ENTITY",
            "<!DOCTYPE",
            "<image",
            "href=",
            "url(",
        ] {
            assert!(
                !svg.contains(forbidden),
                "Unexpected external/active SVG content"
            );
        }
    }
}

#[test]
fn code_generators_reject_invalid_payloads_checksums_and_parameters() {
    let catalogue = catalogue();
    let cases = catalogue["invalidCases"].as_array().unwrap();
    assert!(cases.len() >= 15);
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        let parameters: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
        let error = run(id, case["input"].as_str().unwrap(), &parameters).unwrap_err();
        assert!(
            !error.trim().is_empty(),
            "invalid fixture {index} {id}: missing explanation"
        );
    }
}

#[test]
fn every_retail_payload_has_valid_independently_computed_check_digit() {
    for (id, lengths) in [("ean-barcode", 12), ("upc-barcode", 11)] {
        for prefix in ["0", "1", "9", "123456789012", "987654321098"] {
            let input: String = prefix.chars().cycle().take(lengths).collect();
            let output = run(id, &input, &Parameters::new()).unwrap();
            let value: Value = serde_json::from_str(&output.text).unwrap();
            let actual = value["payload"].as_str().unwrap();
            let sum: u32 = input
                .chars()
                .rev()
                .enumerate()
                .map(|(i, ch)| ch.to_digit(10).unwrap() * if i % 2 == 0 { 3 } else { 1 })
                .sum();
            assert_eq!(actual, format!("{input}{}", (10 - sum % 10) % 10));
            let valid = run(id, actual, &Parameters::new()).unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(&valid.text).unwrap()["payload"],
                actual
            );
            let changed = format!("{input}{}", (11 - sum % 10) % 10);
            assert!(run(id, &changed, &Parameters::new()).is_err());
        }
    }
}
