//! Native developer workflows; no Git processes, real clipboard or save dialogs.
use super::*;

fn cron_parameters() -> Parameters {
    Parameters::from([
        ("timezone".into(), "UTC".into()),
        ("start".into(), "2026-01-01T00:00:00Z".into()),
        ("count".into(), "8".into()),
    ])
}
fn prepare(harness: &mut Harness<'_, Fixture>, id: &str, input: &str, parameters: Parameters) {
    let utilities = &mut harness.state_mut().utilities;
    utilities.select(id).unwrap();
    utilities.set_input(input.into(), parameters).unwrap();
    let session = utilities.sessions.get_mut(id).unwrap();
    match core::run(id, &session.input, &session.parameters) {
        Ok(output) => session.output = Some(output),
        Err(error) => session.error = Some(error),
    }
    harness.run_steps(5);
}
fn copied(harness: &Harness<'_, Fixture>) -> String {
    harness
        .ctx
        .data(|data| data.get_temp::<String>(egui::Id::unique("developer-exact-copy")))
        .expect("actual copy action")
}
fn activate(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(3);
    finish_job(harness);
}

#[test]
fn developer_forms_keep_primary_actions_reachable_in_four_native_profiles() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        for (id, input, parameters, action, result_action) in [
            (
                "git-commands",
                "git clone",
                Parameters::new(),
                "Find commands",
                "Copy command",
            ),
            (
                "gitignore-generator",
                "private/",
                Parameters::new(),
                "Generate .gitignore",
                "Save .gitignore",
            ),
            (
                "cron-helper",
                "0 9 * * 1-5",
                cron_parameters(),
                "Calculate next runs",
                "Copy expression",
            ),
        ] {
            let mut harness = fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            prepare(&mut harness, id, input, parameters);
            visible_control(&mut harness, Role::Button, action);
            visible_control(&mut harness, Role::Button, result_action);
            assert!(
                harness
                    .query_by_role_and_label(Role::MultilineTextInput, "Result")
                    .is_none(),
                "dedicated UI should not be a raw JSON form"
            );
        }
    }
}

#[test]
fn developer_git_search_category_and_example_copy_use_real_result() {
    let mut harness = fixture(1280.0, 820.0, false, false);
    prepare(&mut harness, "git-commands", "git clone", Parameters::new());
    let result: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["git-commands"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    let expected = result["rows"][0]["example"].as_str().unwrap().to_owned();
    assert!(!expected.is_empty());
    activate(&mut harness, "Copy example");
    assert_eq!(copied(&harness), expected);
    activate(&mut harness, "Copy command");
    assert_eq!(
        copied(&harness),
        result["rows"][0]["command"].as_str().unwrap()
    );
    harness
        .state_mut()
        .utilities
        .set_input(String::new(), Parameters::new())
        .unwrap();
    harness.run_steps(3);
    activate(&mut harness, "Undo");
    assert!(
        harness.state().utilities.sessions["git-commands"]
            .output
            .is_none()
    );
    activate(&mut harness, "Find commands");
    let result: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["git-commands"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    assert!(!result["rows"].as_array().unwrap().is_empty());
    assert!(
        result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["category"] == "Undo")
    );
    prepare(
        &mut harness,
        "git-commands",
        "zzzznomatchingcommand",
        Parameters::new(),
    );
    assert!(
        harness
            .query_by_label("No matches. Try a shorter command or choose All categories.")
            .is_some()
    );
}

#[test]
fn developer_gitignore_templates_keep_custom_rules_and_clear_stale_output() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    let custom = "# custom\nprivate/\n!private/example.txt\nprivate/\n";
    prepare(
        &mut harness,
        "gitignore-generator",
        custom,
        Parameters::new(),
    );
    let before = harness.state().utilities.sessions["gitignore-generator"]
        .output
        .as_ref()
        .unwrap()
        .text
        .clone();
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), before);
    visible_control(&mut harness, Role::CheckBox, "Rust");
    harness
        .get_by_role_and_label(Role::CheckBox, "Rust")
        .click();
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions["gitignore-generator"];
    assert!(
        session.parameters["templates"]
            .split(',')
            .any(|id| id == "rust")
    );
    assert_eq!(session.input, custom);
    assert!(session.output.is_none());
    activate(&mut harness, "Generate .gitignore");
    let output = &harness.state().utilities.sessions["gitignore-generator"]
        .output
        .as_ref()
        .unwrap()
        .text;
    assert!(output.contains("**/*.rs.bk"));
    assert!(output.contains(custom));
    visible_control(&mut harness, Role::Button, "Save .gitignore");
}

#[test]
fn developer_cron_presets_rebuild_expression_and_copy_exact_schedule() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    prepare(
        &mut harness,
        "cron-helper",
        "0 9 * * 1-5",
        cron_parameters(),
    );
    activate(&mut harness, "Copy expression");
    assert_eq!(copied(&harness), "0 9 * * 1-5");
    activate(&mut harness, "Every 30 seconds");
    assert_eq!(harness.state().utilities.current_input(), "*/30 * * * * *");
    assert!(
        harness.state().utilities.sessions["cron-helper"]
            .output
            .is_none()
    );
    activate(&mut harness, "Calculate next runs");
    let result: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["cron-helper"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    assert_eq!(result["fields"].as_array().unwrap().len(), 6);
    assert_eq!(result["timezone"], "UTC");
    assert_eq!(result["nextRuns"].as_array().unwrap().len(), 8);
    assert!(result.get("hostContext").is_none());
}

#[test]
fn developer_cron_supplied_reference_and_invalid_timezone_are_never_replaced() {
    let mut parameters = cron_parameters();
    parameters.insert("timezone".into(), "Invalid/Timezone".into());
    let original = parameters.clone();
    assert_eq!(developer::prepare_cron(&mut parameters), "");
    assert_eq!(parameters, original);
    assert!(core::run("cron-helper", "0 9 * * *", &parameters).is_err());
}

#[test]
fn developer_browsing_and_cancelled_reset_keep_all_three_drafts() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    for (id, input, parameters) in [
        ("git-commands", "git clone", Parameters::new()),
        ("gitignore-generator", "private/", Parameters::new()),
        ("cron-helper", "0 9 * * 1-5", cron_parameters()),
    ] {
        prepare(&mut harness, id, input, parameters);
    }
    let snapshots: Vec<_> = harness
        .state()
        .utilities
        .sessions
        .iter()
        .map(|(id, session)| {
            (
                *id,
                session.input.clone(),
                session.parameters.clone(),
                session.output.clone(),
            )
        })
        .collect();
    harness.state_mut().utilities.browse("Developer").unwrap();
    for (id, input, parameters, output) in snapshots {
        harness.state_mut().utilities.select(id).unwrap();
        harness.run_steps(3);
        activate(&mut harness, "Reset tool");
        activate(&mut harness, "Keep work");
        let session = &harness.state().utilities.sessions[id];
        assert_eq!(session.input, input);
        assert_eq!(session.parameters, parameters);
        assert_eq!(session.output, output);
    }
}

#[test]
#[ignore = "Dedicated developer GPU captures; no native clipboard or save dialogs"]
fn developer_capture_workflows_and_edge_states() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_DEVELOPER_CAPTURE_DIR").expect("fresh absolute directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("do not overwrite evidence");
    let start = Instant::now();
    let mut rows = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ] {
        for case in [
            "git",
            "git-empty",
            "gitignore",
            "gitignore-long",
            "cron",
            "cron-error",
        ] {
            assert!(start.elapsed() < Duration::from_secs(240));
            let mut harness = fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            harness.set_render_cursor(false);
            match case {
                "git" => prepare(&mut harness, "git-commands", "git clone", Parameters::new()),
                "git-empty" => prepare(
                    &mut harness,
                    "git-commands",
                    "zzzznomatchingcommand",
                    Parameters::new(),
                ),
                "gitignore" => prepare(
                    &mut harness,
                    "gitignore-generator",
                    "# Local project rules\nprivate/\n!private/example.txt",
                    Parameters::new(),
                ),
                "gitignore-long" => prepare(
                    &mut harness,
                    "gitignore-generator",
                    &"# synthetic ordered rules\nprivate/\n!private/example.txt\n".repeat(500),
                    Parameters::new(),
                ),
                "cron" => prepare(
                    &mut harness,
                    "cron-helper",
                    "0 9 * * 1-5",
                    cron_parameters(),
                ),
                _ => prepare(
                    &mut harness,
                    "cron-helper",
                    "99 99 * * *",
                    cron_parameters(),
                ),
            }
            let label = match case {
                "git" => Some("Copy command"),
                "gitignore" | "gitignore-long" => Some("Save .gitignore"),
                "cron" => Some("Copy expression"),
                _ => None,
            };
            if let Some(label) = label {
                visible_control(&mut harness, Role::Button, label);
            }
            let name = format!("{profile}-{case}.png");
            harness.render().unwrap().save(out.join(&name)).unwrap();
            let size = std::fs::metadata(out.join(&name)).unwrap().len();
            bytes += size;
            assert!(bytes < 40 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"bytes":size,"profile":profile,"case":case}));
        }
    }
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","captures":rows,"bytes":bytes,"scale":1.25,"scope":"24 native component captures; synthetic inputs; no real clipboard, files or Git commands accessed."})).unwrap()).unwrap();
}

#[test]
fn developer_cron_required_presets_retain_exact_expressions() {
    let mut harness = fixture(960.0, 900.0, false, false);
    prepare(
        &mut harness,
        "cron-helper",
        "0 9 * * 1-5",
        cron_parameters(),
    );
    harness.get_by_label("More presets").click();
    harness.run_steps(3);
    for (label, expression) in [
        ("Every 5 minutes", "*/5 * * * *"),
        ("Hourly", "0 * * * *"),
        ("Weekdays at 9", "0 9 * * 1-5"),
        ("Sunday at 02:30", "30 2 * * 0"),
        ("Monthly", "0 0 1 * *"),
        ("Every 6 hours", "0 */6 * * *"),
        ("Twice monthly at 14:15", "15 14 1,15 * *"),
        ("Daily (@daily)", "@daily"),
        ("Every 30 seconds", "*/30 * * * * *"),
    ] {
        activate(&mut harness, label);
        assert_eq!(harness.state().utilities.current_input(), expression);
        assert!(
            harness.state().utilities.sessions["cron-helper"]
                .output
                .is_none()
        );
    }
}

#[test]
fn developer_input_limits_reject_whole_oversized_changes_and_preserve_drafts() {
    let mut utilities = Utilities::default();
    for (id, limit) in [
        ("git-commands", 1024usize),
        ("gitignore-generator", 64 * 1024),
    ] {
        utilities.select(id).unwrap();
        utilities
            .set_input("x".repeat(limit), Parameters::new())
            .unwrap();
        let previous = utilities.current_input().to_owned();
        let parameters = utilities.sessions[id].parameters.clone();
        assert!(
            utilities
                .set_input("é".repeat(limit / 2 + 1), Parameters::new())
                .is_err()
        );
        assert_eq!(utilities.current_input(), previous);
        assert_eq!(utilities.sessions[id].parameters, parameters);
    }
}

#[test]
fn developer_gitignore_padded_duplicate_template_ids_toggle_off_canonically() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    let custom = "private/\n!private/example.txt";
    prepare(
        &mut harness,
        "gitignore-generator",
        custom,
        Parameters::from([("templates".into(), " rust ,rust,node , ,macos".into())]),
    );
    visible_control(&mut harness, Role::CheckBox, "Rust");
    harness
        .get_by_role_and_label(Role::CheckBox, "Rust")
        .click();
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions["gitignore-generator"];
    assert_eq!(session.parameters["templates"], "node,macos");
    assert_eq!(session.input, custom);
    assert!(session.output.is_none());
    activate(&mut harness, "Generate .gitignore");
    let text = &harness.state().utilities.sessions["gitignore-generator"]
        .output
        .as_ref()
        .unwrap()
        .text;
    assert!(!text.contains("**/*.rs.bk"));
    assert!(text.contains("node_modules/"));
}

#[test]
fn developer_pending_job_disables_clear_and_reset_rejects_late_old_output() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("git-commands")
        .unwrap();
    let old_revision = harness.state().utilities.sessions["git-commands"].revision;
    assert_eq!(old_revision, 0);
    harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("git-commands")
        .unwrap()
        .confirm_clear = true;
    let (sender, receiver) = mpsc::channel();
    harness.state_mut().utilities.job = Some(Job {
        tool: "git-commands",
        revision: old_revision,
        receiver,
    });
    harness.run_steps(3);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Clear tool")
            .accesskit_node()
            .is_disabled()
    );
    assert!(harness.state_mut().utilities.reset("git-commands").is_err());
    assert_eq!(
        harness.state().utilities.sessions["git-commands"].revision,
        old_revision
    );
    let job = harness.state_mut().utilities.job.take();
    harness.state_mut().utilities.reset("git-commands").unwrap();
    assert_eq!(
        harness.state().utilities.sessions["git-commands"].revision,
        old_revision + 1
    );
    harness.state_mut().utilities.job = job;
    sender
        .send(Ok(Some(Event::Output(Output::text(
            "stale command result",
        )))))
        .unwrap();
    harness.run_steps(3);
    assert!(!harness.state().utilities.is_busy());
    assert!(
        harness.state().utilities.sessions["git-commands"]
            .output
            .is_none()
    );
    assert!(harness.state().utilities.current_input().is_empty());
}

#[test]
fn developer_reset_paths_keep_incrementing_revision_and_drop_scanner_work() {
    let mut utilities = Utilities::default();
    for id in [
        "uppercase",
        "git-commands",
        "gitignore-generator",
        "cron-helper",
        "qr-scanner",
        "qr-generator",
    ] {
        utilities.select(id).unwrap();
        for expected in 1..=3 {
            utilities.reset(id).unwrap();
            assert_eq!(utilities.sessions[id].revision, expected, "{id}");
        }
    }
    let tool = core::find("qr-scanner").unwrap();
    let session = utilities.sessions.get_mut("qr-scanner").unwrap();
    session.scanner.paste_pixels(
        &egui::Context::default(),
        std::sync::Arc::new(egui::ColorImage::filled([16, 16], egui::Color32::WHITE)),
    );
    Utilities::clear_session(session, tool);
    assert!(!session.scanner.busy());
    assert_eq!(
        session.scanner.inspect()["sources"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(session.revision, 4);
}

#[test]
fn developer_shared_reset_keeps_design_preview_clean_despite_nonzero_revision() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("palette-generator")
        .unwrap();
    let original = harness.state().utilities.current_input().to_owned();
    harness
        .state_mut()
        .utilities
        .set_input(original, Parameters::new())
        .unwrap();
    assert_eq!(
        harness.state().utilities.inspect()["design_preview"]["stale"],
        true
    );
    harness
        .state_mut()
        .utilities
        .reset("palette-generator")
        .unwrap();
    harness.run_steps(4);
    assert!(harness.state().utilities.sessions["palette-generator"].revision > 0);
    assert_eq!(
        harness.state().utilities.inspect()["design_preview"]["stale"],
        false
    );
    assert!(
        harness
            .query_by_label("Inputs changed. Run tool again to update the preview and code.")
            .is_none()
    );
}
