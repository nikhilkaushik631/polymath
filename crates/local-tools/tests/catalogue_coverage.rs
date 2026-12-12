//! Every shipped utility must have an executable, documented positive example.
use polymath_local_tools::tools;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Catalogue {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
}

#[test]
fn all_catalogues_cover_exactly_the_registered_tools() {
    let catalogues = [
        (
            "icon-tools",
            include_str!("../../../docs/testing/utilities-icon-tools.json"),
            true,
        ),
        (
            "svg-tools",
            include_str!("../../../docs/testing/utilities-svg-tools.json"),
            true,
        ),
        (
            "asset-workspaces",
            include_str!("fixtures/asset_workspaces.json"),
            true,
        ),
        (
            "request-workspaces",
            include_str!("../../../docs/testing/utilities-request-workspaces.json"),
            true,
        ),
        (
            "file-workspaces",
            include_str!("../../../docs/testing/file-tools-runtime-fixtures.json"),
            true,
        ),
        (
            "time-tools",
            include_str!("../../../docs/testing/utilities-time-tools.json"),
            true,
        ),
        (
            "structured-formatters",
            include_str!("../../../docs/testing/utilities-structured-formatters.json"),
            true,
        ),
        (
            "markup-formatters",
            include_str!("../../../docs/testing/utilities-markup-formatters.json"),
            true,
        ),
        (
            "developer-ids-time",
            include_str!("../../../docs/testing/utilities-developer-ids-time.json"),
            true,
        ),
        (
            "developer-workflows",
            include_str!("../../../docs/testing/utilities-developer-workflows.json"),
            true,
        ),
        (
            "qr-scanner",
            include_str!("../../../docs/testing/utilities-qr-scanner.json"),
            true,
        ),
        (
            "code-generators",
            include_str!("../../../docs/testing/utilities-code-generators.json"),
            true,
        ),
        (
            "developer-references",
            include_str!("../../../docs/testing/utilities-developer-references.json"),
            true,
        ),
        (
            "social-tools",
            include_str!("../../../docs/testing/utilities-social-tools.json"),
            true,
        ),
        (
            "markup-tools",
            include_str!("../../../docs/testing/utilities-markup-tools.json"),
            true,
        ),
        (
            "everyday-helpers",
            include_str!("../../../docs/testing/utilities-everyday-helpers.json"),
            true,
        ),
        (
            "financial-math",
            include_str!("../../../docs/testing/utilities-financial-math.json"),
            true,
        ),
        (
            "request-tools",
            include_str!("../../../docs/testing/utilities-request-tools.json"),
            true,
        ),
        (
            "design-generators",
            include_str!("../../../docs/testing/utilities-design-generators.json"),
            true,
        ),
        (
            "text-codecs",
            include_str!("../../../docs/testing/utilities-text-codecs.json"),
            true,
        ),
        (
            "business-metrics",
            include_str!("../../../docs/testing/utilities-business-metrics.json"),
            true,
        ),
        (
            "everyday-numbers",
            include_str!("../../../docs/testing/utilities-everyday-numbers.json"),
            true,
        ),
        (
            "network-extra",
            include_str!("../../../docs/testing/utilities-network-extra.json"),
            true,
        ),
        (
            "xml",
            include_str!("../../../docs/testing/utilities-xml.json"),
            true,
        ),
        (
            "text-extra",
            include_str!("../../../docs/testing/utilities-text-extra.json"),
            true,
        ),
        (
            "mock-data",
            include_str!("../../../docs/testing/utilities-mock-data.json"),
            true,
        ),
        (
            "business",
            include_str!("../../../docs/testing/utilities-business.json"),
            false,
        ),
        (
            "numbers",
            include_str!("../../../docs/testing/utilities-numbers.json"),
            false,
        ),
        (
            "data",
            include_str!("../../../docs/testing/utilities-data.json"),
            false,
        ),
        (
            "text-security",
            include_str!("../../../docs/testing/utilities-text-security.json"),
            false,
        ),
        (
            "developer",
            include_str!("../../../docs/testing/utilities-developer.json"),
            false,
        ),
        (
            "network-random",
            include_str!("../../../docs/testing/utilities-network-random.json"),
            true,
        ),
        (
            "statistics",
            include_str!("../../../docs/testing/utilities-statistics.json"),
            true,
        ),
    ];
    let mut owners = BTreeMap::new();
    for (name, json, allow_multiple_examples) in catalogues {
        let catalogue: Catalogue = serde_json::from_str(json).expect("valid fixture catalogue");
        assert!(!catalogue.cases.is_empty(), "{name} has no examples");
        let mut local_ids = BTreeSet::new();
        for case in catalogue.cases {
            let first_example = local_ids.insert(case.id.clone());
            assert!(
                first_example || allow_multiple_examples,
                "duplicate example for {} in {name}",
                case.id
            );
            if first_example {
                let previous = owners.insert(case.id.clone(), name);
                assert!(
                    previous.is_none(),
                    "{} appears in both {previous:?} and {name}",
                    case.id
                );
            }
        }
    }
    let registered: Vec<_> = tools().map(|tool| tool.id.to_owned()).collect();
    let registered_ids: BTreeSet<_> = registered.iter().cloned().collect();
    assert_eq!(
        registered.len(),
        registered_ids.len(),
        "registry has duplicate IDs"
    );
    assert_eq!(
        registered_ids.len(),
        291,
        "update acceptance coverage when shipping another batch"
    );
    let documented_ids: BTreeSet<_> = owners.into_keys().collect();
    let missing: Vec<_> = registered_ids.difference(&documented_ids).collect();
    let obsolete: Vec<_> = documented_ids.difference(&registered_ids).collect();
    assert!(
        missing.is_empty() && obsolete.is_empty(),
        "missing examples: {missing:?}; obsolete examples: {obsolete:?}"
    );
}
