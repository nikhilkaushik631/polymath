//! Frozen independent YAML/SQL goldens exercised through the registered public API.
//! Literal expectations predate implementation and are never produced by this test.
use polymath_local_tools::{Parameters, STRUCTURED_SQL_DIALECTS, run};
use serde_json::Value;
use std::collections::BTreeSet;

fn catalogue() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-structured-formatters.json"
    ))
    .expect("independent structured formatter catalogue")
}

fn parameters(case: &Value) -> Parameters {
    serde_json::from_value(case["parameters"].clone()).expect("literal string parameters")
}

// Match independent semantic classes, not implementation-specific full wording.
// An unrelated failure (for example an unsupported dialect when testing a
// nesting budget) must not make a rejection fixture pass accidentally.
fn diagnostic_matches_class(class: &str, diagnostic: &str) -> bool {
    let message = diagnostic.to_lowercase();
    match class {
        "DuplicateKey" => message.contains("duplicate") && message.contains("key"),
        "NonStringKey" => message.contains("key") && message.contains("string"),
        "UnsupportedTag" => {
            message.contains("tag")
                && (message.contains("unsupported") || message.contains("supported"))
        }
        "AliasCycle" => {
            message.contains("alias") && (message.contains("cycle") || message.contains("cyclic"))
        }
        "UndefinedAlias" => {
            (message.contains("alias") || message.contains("anchor"))
                && (message.contains("undefined") || message.contains("unknown"))
        }
        "Syntax" => [
            "syntax",
            "unterminated",
            "unclosed",
            "unexpected",
            "expected",
            "invalid json",
        ]
        .iter()
        .any(|word| message.contains(word)),
        "InvalidOption" => ["choose", "option", "indent", "dialect", "keyword case"]
            .iter()
            .any(|word| message.contains(word)),
        "InputBudget" => {
            message.contains("256") && (message.contains("source") || message.contains("input"))
        }
        "DepthBudget" => {
            message.contains("128")
                && (message.contains("nesting")
                    || message.contains("depth")
                    || message.contains("levels"))
        }
        "DocumentBudget" => message.contains("128") && message.contains("document"),
        "AliasBudget" => message.contains("10,000") && message.contains("alias"),
        "UnsupportedClientSyntax" => {
            message.contains("not supported")
                && (message.contains("client")
                    || message.contains("copy from stdin")
                    || message.contains("delimiter"))
        }
        _ => false,
    }
}

#[test]
fn structured_formatters_match_all_124_independent_byte_goldens() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().expect("positive cases");
    assert_eq!(cases.len(), 124, "preserve the complete frozen catalogue");
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("route");
        let name = case["name"].as_str().expect("fixture name");
        let input = case["input"].as_str().expect("literal source");
        let expected = case["expected"]["text"].as_str().expect("literal golden");
        assert_eq!(case["expected"]["type"], "exact");
        assert_eq!(
            case["utf8Bytes"]["input"].as_u64(),
            Some(input.len() as u64)
        );
        assert_eq!(
            case["utf8Bytes"]["output"].as_u64(),
            Some(expected.len() as u64)
        );
        match run(id, input, &parameters(case)) {
            Ok(output) => {
                if output.text != expected {
                    failures.push(format!(
                        "fixture {index} {id} ({name}): actual {} bytes, expected {} bytes; actual prefix {:?}; expected prefix {:?}",
                        output.text.len(), expected.len(),
                        output.text.chars().take(180).collect::<String>(),
                        expected.chars().take(180).collect::<String>(),
                    ));
                }
                if output.extension != case["extension"].as_str().expect("export extension") {
                    failures.push(format!(
                        "fixture {index} {id} ({name}): incorrect extension"
                    ));
                }
            }
            Err(error) => failures.push(format!("fixture {index} {id} ({name}): {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn structured_formatters_reject_all_27_independent_invalid_inputs() {
    let catalogue = catalogue();
    let cases = catalogue["invalidCases"]
        .as_array()
        .expect("rejection cases");
    assert_eq!(cases.len(), 27);
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().expect("route");
        let name = case["name"].as_str().expect("fixture name");
        assert!(
            !case["reason"]
                .as_str()
                .expect("independent rationale")
                .is_empty()
        );
        match run(id, case["input"].as_str().unwrap(), &parameters(case)) {
            Ok(_) => failures.push(format!("rejection {index} {id} ({name}): accepted")),
            Err(error) if error.trim().is_empty() => {
                failures.push(format!("rejection {index} {id} ({name}): empty diagnostic"));
            }
            Err(error) => {
                let class = case["reason"].as_str().unwrap();
                if !diagnostic_matches_class(class, &error) {
                    failures.push(format!(
                        "rejection {index} {id} ({name}): expected {class} diagnostic, got {error:?}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn independent_formatted_outputs_are_stable_without_reversing_conversions() {
    let catalogue = catalogue();
    let mut failures = Vec::new();
    let mut checked = 0;
    for (index, case) in catalogue["cases"].as_array().unwrap().iter().enumerate() {
        let id = case["id"].as_str().unwrap();
        // A conversion's output language differs from its source. Reapplying
        // that operation would test the wrong contract, unlike data formatting.
        if id.starts_with("yaml-") && case["parameters"]["operation"] != "Format YAML" {
            continue;
        }
        checked += 1;
        let expected = case["expected"]["text"].as_str().unwrap();
        match run(id, expected, &parameters(case)) {
            Ok(output) if output.text == expected => {}
            Ok(_) => failures.push(format!(
                "fixture {index}: independent formatted output changed"
            )),
            Err(error) => failures.push(format!(
                "fixture {index}: formatted output rejected: {error}"
            )),
        }
    }
    assert!(
        checked > 80,
        "exercise SQL and YAML formatting, not conversions"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn frozen_catalogue_covers_four_routes_all_operations_and_all_13_sql_dialects() {
    let catalogue = catalogue();
    let cases = catalogue["cases"].as_array().unwrap();
    let ids: BTreeSet<_> = cases
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        BTreeSet::from([
            "yaml-formatter",
            "yaml-json",
            "sql-formatter",
            "sql-minifier"
        ])
    );
    let dialects: BTreeSet<_> = STRUCTURED_SQL_DIALECTS.iter().map(|(id, _)| *id).collect();
    assert_eq!(dialects.len(), 13);
    for mode in ["Format", "Minify"] {
        let covered: BTreeSet<_> = cases
            .iter()
            .filter(|case| {
                case["id"].as_str().unwrap().starts_with("sql-")
                    && case["parameters"]["mode"] == mode
            })
            .map(|case| case["parameters"]["dialect"].as_str().unwrap())
            .collect();
        assert_eq!(
            covered, dialects,
            "every advertised dialect needs {mode} examples"
        );
    }
    for route in ["yaml-formatter", "yaml-json"] {
        let operations: BTreeSet<_> = cases
            .iter()
            .filter(|case| case["id"] == route)
            .map(|case| case["parameters"]["operation"].as_str().unwrap())
            .collect();
        assert_eq!(
            operations,
            BTreeSet::from(["Format YAML", "YAML to JSON", "JSON to YAML"])
        );
    }
}
