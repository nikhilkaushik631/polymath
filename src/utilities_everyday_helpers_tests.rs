//! Four field-only workflows, exercised through the real shared forms.
use super::*;

fn run_visible(harness: &mut Harness<'_, Fixture>) {
    visible_control(harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(harness);
}

#[test]
fn amount_words_are_full_width_wrapped_and_copy_only_the_phrase_without_losing_json() {
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        for amount in ["1234.56", "999999999999.99"] {
            let mut harness = fixture(width, height, mobile, mobile);
            harness
                .state_mut()
                .utilities
                .select("amount-in-words")
                .unwrap();
            harness
                .state_mut()
                .utilities
                .set_input(
                    "".into(),
                    Parameters::from([
                        ("amount".into(), amount.into()),
                        ("currency".into(), "GBP".into()),
                    ]),
                )
                .unwrap();
            harness.run_steps(3);
            run_visible(&mut harness);
            let session = &harness.state().utilities.sessions["amount-in-words"];
            let original = session.output.clone().unwrap();
            let unsaved = session.unsaved;
            let params = session.parameters.clone();
            let value: serde_json::Value = serde_json::from_str(&original.text).unwrap();
            let phrase = value["words"].as_str().unwrap().to_owned();
            if amount == "1234.56" {
                assert_eq!(
                    phrase,
                    "one thousand two hundred thirty-four pounds sterling and fifty-six pence only"
                );
            } else {
                assert!(phrase.len() > 160, "exercise the prior summary cutoff");
                assert!(phrase.ends_with("pounds sterling and ninety-nine pence only"));
            }
            let words_rect = visible_control(&mut harness, Role::Label, &phrase);
            let heading_rect = harness.get_by_role_and_label(Role::Label, "Words").rect();
            assert!(
                (words_rect.left() - heading_rect.left()).abs() < 0.5,
                "phrase must start at full-width left edge"
            );
            if mobile {
                assert!(words_rect.height() > 44.0, "narrow phrase must wrap");
            }
            let button = visible_control(&mut harness, Role::Button, "Copy words");
            assert!(button.height() >= if mobile { 48.0 } else { 34.0 });
            harness
                .get_by_role_and_label(Role::Button, "Copy words")
                .click();
            harness.run_steps(1);
            assert!(
                harness
                    .output()
                    .platform_output
                    .commands
                    .iter()
                    .any(|command| {
                        matches!(command, egui::OutputCommand::CopyText(text) if text == &phrase)
                    }),
                "copy must contain the exact phrase without JSON quotes or metadata"
            );
            let session = &harness.state().utilities.sessions["amount-in-words"];
            assert_eq!(session.output.as_ref(), Some(&original));
            assert_eq!(session.parameters, params);
            assert_eq!(
                session.unsaved, unsaved,
                "partial phrase copy must not mark complete JSON saved"
            );
            assert_eq!(session.note.as_deref(), Some("Words copied."));
            visible_control(&mut harness, Role::Button, "Copy result");
            visible_control(&mut harness, Role::Button, "Save result");
        }
    }
}

#[test]
fn everyday_defaults_run_in_desktop_and_narrow_forms_without_a_primary_editor() {
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        for (id, key, expected) in [
            ("age-calculator", "years", serde_json::json!(26)),
            (
                "amount-in-words",
                "words",
                serde_json::json!(
                    "one thousand two hundred thirty-four rupees and fifty-six paise only"
                ),
            ),
            ("time-calculator", "duration", serde_json::json!("01:30:00")),
            ("vat-calculator", "tax", serde_json::json!("20.00")),
        ] {
            let mut harness = fixture(width, height, mobile, mobile);
            harness.state_mut().utilities.select(id).unwrap();
            harness.run_steps(4);
            assert!(harness.query_by_label("Input").is_none());
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Import text file")
                    .is_none()
            );
            for field in core::find(id).unwrap().fields {
                let session = &harness.state().utilities.sessions[id];
                let label =
                    form_style::field_label(core::find(id).unwrap(), field, &session.parameters)
                        .to_owned();
                let role = if matches!(field.kind, FieldKind::Choice(_)) {
                    Role::ComboBox
                } else {
                    Role::TextInput
                };
                visible_control(&mut harness, role, &label);
            }
            run_visible(&mut harness);
            let session = &harness.state().utilities.sessions[id];
            assert!(session.error.is_none(), "{id}: {:?}", session.error);
            let output = session.output.as_ref().unwrap();
            assert_eq!(output.extension, "json");
            let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
            assert_eq!(value[key], expected, "{id}");
            visible_control(&mut harness, Role::Button, "Copy result");
            visible_control(&mut harness, Role::Button, "Save result");
            assert!(
                !harness
                    .get_by_role_and_label(Role::Button, "Save result")
                    .accesskit_node()
                    .data()
                    .is_disabled()
            );
        }
    }
}

#[test]
fn time_operation_menu_updates_labels_and_restores_the_hidden_clock_rule() {
    let mut harness = fixture(360.0, 640.0, true, true);
    harness
        .state_mut()
        .utilities
        .select("time-calculator")
        .unwrap();
    harness
        .state_mut()
        .utilities
        .set_input(
            "".into(),
            Parameters::from([
                ("clock_day".into(), "Next occurrence".into()),
                ("first".into(), "23:00:00".into()),
                ("second".into(), "01:00:00".into()),
            ]),
        )
        .unwrap();
    harness.run_steps(4);
    for (operation, first, second, rule_visible) in [
        (
            "Shift clock",
            "Start clock (H:MM:SS, 0–23 hours)",
            "Signed offset (H:MM:SS)",
            false,
        ),
        (
            "Add durations",
            "First signed duration (H:MM:SS)",
            "Second signed duration (H:MM:SS)",
            false,
        ),
        (
            "Subtract durations",
            "First signed duration (H:MM:SS)",
            "Second signed duration (H:MM:SS)",
            false,
        ),
        (
            "Clock difference",
            "Start clock (H:MM:SS, 0–23 hours)",
            "End clock (H:MM:SS, 0–23 hours)",
            true,
        ),
    ] {
        visible_control(&mut harness, Role::ComboBox, "Operation");
        harness
            .get_by_role_and_label(Role::ComboBox, "Operation")
            .click();
        harness.run_steps(2);
        harness.get_by_label(operation).click();
        harness.run_steps(4);
        visible_control(&mut harness, Role::TextInput, first);
        assert_eq!(
            harness
                .get_by_role_and_label(Role::TextInput, first)
                .value()
                .as_deref(),
            Some("23:00:00")
        );
        visible_control(&mut harness, Role::TextInput, second);
        assert_eq!(
            harness
                .get_by_role_and_label(Role::TextInput, second)
                .value()
                .as_deref(),
            Some("01:00:00")
        );
        assert_eq!(
            harness
                .query_by_role_and_label(Role::ComboBox, "Clock difference rule")
                .is_some(),
            rule_visible
        );
        let session = &harness.state().utilities.sessions["time-calculator"];
        assert_eq!(session.parameters["operation"], operation);
        assert_eq!(session.parameters["clock_day"], "Next occurrence");
    }
    run_visible(&mut harness);
    let output = harness.state().utilities.sessions["time-calculator"]
        .output
        .as_ref()
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
    assert_eq!(value["total_seconds"], 7200);
    assert_eq!(value["end_day_offset"], 1);
}

#[test]
fn rejected_helper_updates_keep_previous_real_results_and_drafts_atomically() {
    let mut harness = fixture(960.0, 760.0, false, false);
    for (id, field) in [
        ("age-calculator", "birth"),
        ("amount-in-words", "amount"),
        ("time-calculator", "first"),
        ("vat-calculator", "rate"),
    ] {
        harness.state_mut().utilities.select(id).unwrap();
        harness.run_steps(3);
        run_visible(&mut harness);
        let before = &harness.state().utilities.sessions[id];
        let (output, params, revision, unsaved) = (
            before.output.clone(),
            before.parameters.clone(),
            before.revision,
            before.unsaved,
        );
        for (input, options) in [
            (
                "".into(),
                Parameters::from([(field.into(), "x".repeat(129))]),
            ),
            (
                "".into(),
                Parameters::from([("unknown".into(), "x".into())]),
            ),
            ("unexpected primary text".into(), Parameters::new()),
            (" ".repeat(1025), Parameters::new()),
        ] {
            assert!(
                harness
                    .state_mut()
                    .utilities
                    .set_input(input, options)
                    .is_err(),
                "{id}"
            );
            let after = &harness.state().utilities.sessions[id];
            assert_eq!(after.output, output);
            assert_eq!(after.parameters, params);
            assert_eq!(after.revision, revision);
            assert_eq!(after.unsaved, unsaved);
            assert!(after.input.is_empty());
        }
    }
}

#[test]
fn invalid_helper_values_report_errors_through_real_run_without_fabricating_output() {
    let mut harness = fixture(960.0, 760.0, false, true);
    for (id, key, invalid) in [
        ("age-calculator", "birth", "2026-02-30"),
        ("amount-in-words", "amount", "-1"),
        ("time-calculator", "first", "24:00:00"),
        ("vat-calculator", "rate", "1000.0001"),
    ] {
        harness.state_mut().utilities.select(id).unwrap();
        harness
            .state_mut()
            .utilities
            .set_input("".into(), Parameters::from([(key.into(), invalid.into())]))
            .unwrap();
        harness.run_steps(3);
        run_visible(&mut harness);
        let session = &harness.state().utilities.sessions[id];
        assert_eq!(session.parameters[key], invalid);
        assert!(session.output.is_none());
        let error = session
            .error
            .clone()
            .expect("invalid value must report an error");
        assert!(
            harness.query_by_label(&error).is_some(),
            "{id}: error must be rendered"
        );
    }
}
