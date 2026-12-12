//! All-form UI coverage without WindowServer input or native file panels.
//! Fixtures select/populate state; egui accessibility actions exercise real Run,
//! outer scrolling, selectable results and result-action reachability. This is
//! not native OS input, native HTML rendering, option editing or file export QA.
//! Exact-text/JSON fixtures and declared extensions are checked here; randomized
//! output properties and the other fixture schemas remain in the API suite.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn first_cases() -> BTreeMap<String, serde_json::Value> {
    let mut cases = BTreeMap::new();
    for source in [
        include_str!("../docs/testing/utilities-icon-tools.json"),
        include_str!("../docs/testing/utilities-svg-tools.json"),
        include_str!("../crates/local-tools/tests/fixtures/asset_workspaces.json"),
        include_str!("../docs/testing/utilities-everyday-helpers.json"),
        include_str!("../docs/testing/utilities-markup-tools.json"),
        include_str!("../docs/testing/utilities-social-tools.json"),
        include_str!("../docs/testing/utilities-developer-references.json"),
        include_str!("../docs/testing/utilities-code-generators.json"),
        include_str!("../docs/testing/utilities-qr-scanner.json"),
        include_str!("../docs/testing/utilities-developer-workflows.json"),
        include_str!("../docs/testing/utilities-developer-ids-time.json"),
        include_str!("../docs/testing/utilities-markup-formatters.json"),
        include_str!("../docs/testing/utilities-structured-formatters.json"),
        include_str!("../docs/testing/utilities-time-tools.json"),
        include_str!("../docs/testing/file-tools-runtime-fixtures.json"),
        include_str!("../docs/testing/utilities-text-security.json"),
        include_str!("../docs/testing/utilities-data.json"),
        include_str!("../docs/testing/utilities-numbers.json"),
        include_str!("../docs/testing/utilities-developer.json"),
        include_str!("../docs/testing/utilities-network-random.json"),
        include_str!("../docs/testing/utilities-statistics.json"),
        include_str!("../docs/testing/utilities-business.json"),
        include_str!("../docs/testing/utilities-mock-data.json"),
        include_str!("../docs/testing/utilities-text-extra.json"),
        include_str!("../docs/testing/utilities-xml.json"),
        include_str!("../docs/testing/utilities-network-extra.json"),
        include_str!("../docs/testing/utilities-everyday-numbers.json"),
        include_str!("../docs/testing/utilities-design-generators.json"),
        include_str!("../docs/testing/utilities-text-codecs.json"),
        include_str!("../docs/testing/utilities-business-metrics.json"),
        include_str!("../docs/testing/utilities-financial-math.json"),
        include_str!("../docs/testing/utilities-request-tools.json"),
        include_str!("../docs/testing/utilities-request-workspaces.json"),
    ] {
        let document: serde_json::Value = serde_json::from_str(source).expect("fixture JSON");
        for case in document["cases"].as_array().expect("fixture cases") {
            cases
                .entry(case["id"].as_str().expect("fixture ID").to_owned())
                .or_insert_with(|| case.clone());
        }
    }
    let ids: BTreeSet<_> = cases.keys().map(String::as_str).collect();
    assert_eq!(
        ids,
        core::tools().map(|tool| tool.id).collect(),
        "every registered form needs a fixture"
    );
    assert_eq!(
        ids.len(),
        291,
        "update explicit form coverage with each registration batch"
    );
    cases
}

/// Check the deterministic fixture contracts without re-running the implementation.
pub(super) fn check_fixture_result(
    id: &str,
    case: &serde_json::Value,
    state: &serde_json::Value,
    output: &str,
) {
    let expected = &case["expected"];
    if let Some(extension) = case
        .get("expectedExtension")
        .or_else(|| case.get("extension"))
        .or_else(|| expected.get("extension"))
    {
        assert_eq!(&state["extension"], extension, "{id}: result extension");
    }
    let kind = expected
        .get("type")
        .or_else(|| expected.get("kind"))
        .and_then(serde_json::Value::as_str);
    if let Some(text) = case
        .get("expectedEquals")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            (kind == Some("exact")).then(|| expected["text"].as_str().expect("exact fixture text"))
        })
    {
        assert_eq!(
            output, text,
            "{id}: complete output differs from the fixture"
        );
    }
    if let Some(json) = case
        .get("expectedJson")
        .or_else(|| (kind == Some("json")).then(|| &expected["value"]))
    {
        let actual: serde_json::Value = serde_json::from_str(output)
            .unwrap_or_else(|error| panic!("{id}: invalid result JSON: {error}"));
        assert_eq!(&actual, json, "{id}: result JSON differs from the fixture");
    }
    if kind == Some("json_fields") {
        let actual: serde_json::Value = serde_json::from_str(output).expect("structured result");
        for (pointer, value) in expected["fields"].as_object().expect("expected fields") {
            assert_eq!(actual.pointer(pointer), Some(value), "{id}: {pointer}");
        }
    }
    if kind == Some("identifier_batch") {
        let actual: serde_json::Value = serde_json::from_str(output).expect("identifier batch");
        assert_eq!(actual["mode"], expected["fields"]["mode"]);
        assert_eq!(
            actual["ids"].as_array().unwrap().len() as u64,
            expected["fields"]["count"].as_u64().unwrap()
        );
        assert_eq!(
            actual["text"].as_str().unwrap(),
            actual["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

fn exercise_forms(width: f32, height: f32, mobile: bool, dark: bool) {
    for (id, case) in first_cases() {
        eprintln!("form case: {id}; mobile={mobile}; dark={dark}");
        let mut harness = fixture(width, height, mobile, dark);
        // Match eframe's on-demand native font provider. Reuse its system-font
        // enumeration across isolated harnesses without suppressing missing glyphs.
        static SYSTEM_FONTS: std::sync::OnceLock<
            std::sync::Arc<egui_system_font_provider::SystemFontProvider>,
        > = std::sync::OnceLock::new();
        harness.ctx.add_font_provider(
            SYSTEM_FONTS
                .get_or_init(|| {
                    std::sync::Arc::new(egui_system_font_provider::SystemFontProvider::new())
                })
                .clone(),
        );
        crate::home_fonts::add_indic_system_fallbacks(&harness.ctx);
        harness.run_steps(1);
        harness
            .state_mut()
            .utilities
            .select(&id)
            .expect("registered form");
        let parameters = case
            .get("parameters")
            .or_else(|| case.get("options"))
            .expect("fixture options");
        harness
            .state_mut()
            .utilities
            .set_input(
                case["input"].as_str().expect("fixture input").to_owned(),
                serde_json::from_value(parameters.clone()).expect("string options"),
            )
            .expect("bounded fixture");
        #[cfg(target_os = "macos")]
        if icon_tools::supports(&id) {
            super::icons_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        #[cfg(target_os = "macos")]
        if svg_tools::supports(&id) {
            super::svg_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        #[cfg(target_os = "macos")]
        if asset_tools::supports(&id) {
            super::asset_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        if time_tools::supports(&id) {
            super::time_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        #[cfg(target_os = "macos")]
        if request_tools::supports(&id) {
            super::request_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        #[cfg(target_os = "macos")]
        if file_tools::supports(&id) {
            super::file_workspaces_host::exercise_form(&mut harness, &id, &case);
            continue;
        }
        harness.run_steps(4);
        if id == "qr-scanner" {
            // Scanner's actual native inputs have dedicated worker/UI tests.
            // Exercise its automation result presentation without a fake Run button.
            let ctx = harness.ctx.clone();
            harness.state_mut().utilities.start(&ctx);
        } else {
            let label = if markup_formatters::supports(&id) {
                markup_formatters::run_label(
                    &serde_json::from_value(parameters.clone()).expect("options"),
                )
            } else {
                run_label(&id).to_owned()
            };
            visible_control(&mut harness, Role::Button, &label);
            harness.get_by_role_and_label(Role::Button, &label).click();
        }
        harness.run_steps(1);
        finish_job(&mut harness);
        let state = harness.state().utilities.inspect();
        assert!(
            state["error"].is_null(),
            "{id}: UI worker reported an error"
        );
        let output = state["output"]
            .as_str()
            .unwrap_or_else(|| panic!("{id}: Run produced no output"));
        assert!(
            !output.is_empty(),
            "{id}: positive fixture must produce a result"
        );
        assert_eq!(
            state["selected"].as_str(),
            Some(id.as_str()),
            "Run must keep the chosen tool"
        );
        check_fixture_result(&id, &case, &state, output);
        if markup_formatters::supports(&id) {
            for label in ["Copy result", "Save result"] {
                visible_control(&mut harness, Role::Button, label);
                assert!(
                    !harness
                        .get_by_role_and_label(Role::Button, label)
                        .accesskit_node()
                        .is_disabled()
                );
            }
            let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
            assert!(result.accesskit_node().data().is_read_only());
            assert_eq!(result.value().as_deref(), Some(output));
            continue;
        }
        if ids_time::supports(&id) {
            let labels: &[&str] = match id.as_str() {
                "nanoid-generator" => &["Copy all IDs", "Save IDs"],
                "timestamp-converter" => &["Copy Unix seconds", "Copy ISO 8601 (UTC)"],
                _ => &["Copy regex literal"],
            };
            for label in labels {
                visible_control(&mut harness, Role::Button, label);
                assert!(
                    !harness
                        .get_by_role_and_label(Role::Button, label)
                        .accesskit_node()
                        .is_disabled(),
                    "{id}: {label}"
                );
            }
            continue;
        }
        if matches!(
            id.as_str(),
            "git-commands" | "gitignore-generator" | "cron-helper"
        ) {
            let actions: &[&str] = match id.as_str() {
                "git-commands" => &["Copy command"],
                "gitignore-generator" => &["Copy result", "Save .gitignore"],
                _ => &["Copy expression"],
            };
            for label in actions {
                visible_control(&mut harness, Role::Button, label);
                assert!(
                    !harness
                        .get_by_role_and_label(Role::Button, label)
                        .accesskit_node()
                        .is_disabled(),
                    "{id}: {label} must be usable after success"
                );
            }
            if id == "gitignore-generator" {
                let result =
                    harness.get_by_role_and_label(Role::MultilineTextInput, "Generated .gitignore");
                assert!(result.accesskit_node().data().is_read_only());
                assert_eq!(result.value().as_deref(), Some(output));
            }
            continue;
        }
        if id == "qr-scanner" {
            visible_control(&mut harness, Role::Button, "Copy content");
            assert!(
                !harness
                    .get_by_role_and_label(Role::Button, "Copy content")
                    .accesskit_node()
                    .is_disabled()
            );
            continue;
        }
        if codes::supports(&id) {
            for label in ["Save PNG", "Save SVG"] {
                visible_control(&mut harness, Role::Button, label);
                assert!(
                    !harness
                        .get_by_role_and_label(Role::Button, label)
                        .accesskit_node()
                        .is_disabled()
                );
            }
            assert!(
                code_export::Artifact::parse(output).is_ok(),
                "{id}: valid bounded image result"
            );
            continue;
        }
        if design_generator(&id) {
            let label = if id == "palette-generator" {
                "JSON"
            } else {
                "Code"
            };
            harness.get_by_label(label).click();
            harness.run_steps(3);
        }
        if reference::supports(&id) {
            visible_control(&mut harness, Role::Button, "JSON");
            harness.get_by_role_and_label(Role::Button, "JSON").click();
            harness.run_steps(3);
        }
        harness
            .get_by_role_and_label(Role::MultilineTextInput, "Result")
            .scroll_to_me();
        harness.run_steps(4);
        let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
        assert!(
            result.accesskit_node().data().is_read_only(),
            "{id}: result must be selectable read-only text"
        );
        let visible = result.rect().intersect(harness.ctx.content_rect());
        assert!(
            visible.width() >= 100.0 && visible.height() >= 20.0,
            "{id}: result has no usable visible text area"
        );
        let expected = if design_generator(&id) {
            output
        } else {
            preview(output)
        };
        assert!(
            result.value().as_deref() == Some(expected),
            "{id}: visible result differs from actual worker output"
        );
        for label in ["Copy result", "Save result"] {
            visible_control(&mut harness, Role::Button, label);
            assert!(
                !harness
                    .get_by_role_and_label(Role::Button, label)
                    .accesskit_node()
                    .is_disabled(),
                "{id}: {label} must be enabled after a successful result"
            );
        }
    }
}

#[test]
fn every_registered_desktop_form_runs_and_exposes_its_result_actions() {
    exercise_forms(960.0, 760.0, false, false);
}

#[test]
fn every_registered_narrow_dark_form_runs_and_exposes_its_result_actions() {
    exercise_forms(360.0, 640.0, true, true);
}

#[path = "utilities_forms_visual_tests.rs"]
mod visual;
