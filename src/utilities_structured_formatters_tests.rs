//! Real native YAML/SQL controls and shared editor behavior; synthetic data only.
//! No OS dialogs, real clipboard access, user files or database connections.
use super::*;

fn structured_fixture(
    width: f32,
    height: f32,
    mobile: bool,
    dark: bool,
) -> Harness<'static, Fixture> {
    let mut harness = super::fixture(width, height, mobile, dark);
    crate::ui_kit::apply_app_theme(&harness.ctx, dark);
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
    harness.ctx.set_zoom_factor(1.25);
    harness.run_steps(1);
    harness.set_size(vec2(width, height));
    harness.run_steps(3);
    harness
}
fn select(harness: &mut Harness<'_, Fixture>, id: &str) {
    harness
        .state_mut()
        .utilities
        .select(id)
        .expect("registered formatter");
    harness.run_steps(4);
}
fn input(harness: &mut Harness<'_, Fixture>, text: &str, parameters: Parameters) {
    harness
        .state_mut()
        .utilities
        .set_input(text.into(), parameters)
        .expect("synthetic source");
    harness.run_steps(4);
}
fn activate(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(2);
    finish_job(harness);
}
fn choose(harness: &mut Harness<'_, Fixture>, label: &str, title: &str) {
    visible_control(harness, Role::ComboBox, label);
    harness.get_by_role_and_label(Role::ComboBox, label).click();
    harness.run_steps(3);
    let initial_layer = harness
        .ctx
        .memory(|memory| memory.areas().top_layer_id(egui::Order::Foreground))
        .expect("open choice popup");
    let initial_rect = harness
        .ctx
        .memory(|memory| memory.area_rect(initial_layer.id))
        .expect("popup bounds");
    // Long dialect lists need a real popup scroll. YAML's Format YAML option
    // shares its label with the underlying run button; target the popup only.
    let options: Vec<_> = harness
        .query_all_by_role_and_label(Role::Button, title)
        .collect();
    if options.len() == 1 {
        options[0].scroll_to_me();
    } else {
        let option = options
            .iter()
            .find(|node| {
                initial_rect.contains(node.rect().center())
                    && harness.ctx.layer_id_at(node.rect().center()) == Some(initial_layer)
            })
            .expect("unique popup option");
        option.scroll_to_me();
    }
    harness.run_steps(4);
    let layer = harness
        .ctx
        .memory(|memory| memory.areas().top_layer_id(egui::Order::Foreground))
        .expect("popup remains open");
    let rect = harness
        .ctx
        .memory(|memory| memory.area_rect(layer.id))
        .expect("popup bounds");
    let options: Vec<_> = harness
        .query_all_by_role_and_label(Role::Button, title)
        .filter(|node| {
            rect.contains(node.rect().center())
                && harness.ctx.layer_id_at(node.rect().center()) == Some(layer)
                && !node.accesskit_node().is_disabled()
        })
        .collect();
    assert_eq!(
        options.len(),
        1,
        "one visible option {title} in popup {rect:?}"
    );
    options[0].click();
    harness.run_steps(4);
}
fn disabled(harness: &Harness<'_, Fixture>, label: &str) {
    assert!(
        harness
            .get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .is_disabled(),
        "{label} must not expose absent/stale output"
    );
}
fn copied(harness: &Harness<'_, Fixture>) -> String {
    harness
        .ctx
        .data(|data| data.get_temp::<String>(egui::Id::unique("markup-formatters-exact-copy")))
        .expect("real explicit copy action")
}

#[test]
fn structured_all_routes_keep_defaults_and_reachable_controls_at_125_percent() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        for (id, source, action, option, default) in [
            (
                "yaml-formatter",
                "YAML source",
                "Format YAML",
                "operation",
                "Format YAML",
            ),
            (
                "yaml-json",
                "YAML source",
                "Convert to JSON",
                "operation",
                "YAML to JSON",
            ),
            (
                "sql-formatter",
                "SQL source",
                "Format SQL",
                "mode",
                "Format",
            ),
            ("sql-minifier", "SQL source", "Minify SQL", "mode", "Minify"),
        ] {
            let mut harness = structured_fixture(width, height, mobile, dark);
            select(&mut harness, id);
            assert!(harness.state().utilities.current_input().is_empty());
            assert_eq!(
                harness.state().utilities.sessions[id].parameters[option],
                default
            );
            if mobile && id.starts_with("sql-") {
                let editor = harness.get_by_role_and_label(Role::MultilineTextInput, source);
                assert!(
                    editor.rect().intersect(harness.ctx.content_rect()).height() >= 80.0,
                    "Initial SQL source needs usable space before scrolling"
                );
            }
            visible_control(&mut harness, Role::MultilineTextInput, source);
            visible_control(&mut harness, Role::Button, action);
            visible_control(&mut harness, Role::Button, "Open");
            visible_control(&mut harness, Role::Button, "Clear source");
            disabled(&harness, "Copy result");
            disabled(&harness, "Save result");
            if id.starts_with("yaml") {
                visible_control(&mut harness, Role::ComboBox, "Operation");
            } else {
                visible_control(&mut harness, Role::ComboBox, "Dialect");
            }
        }
    }
}

#[test]
fn structured_yaml_operation_menu_preserves_separate_json_and_yaml_drafts() {
    let mut harness = structured_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "yaml-formatter");
    let yaml = "name: Ada\ncount: 9007199254740993\n";
    input(&mut harness, yaml, Parameters::new());
    activate(&mut harness, "4 spaces");
    choose(&mut harness, "Operation", "YAML to JSON");
    assert_eq!(harness.state().utilities.current_input(), yaml);
    activate(&mut harness, "Convert to JSON");
    let json = harness.state().utilities.sessions["yaml-formatter"]
        .output
        .as_ref()
        .expect("JSON")
        .text
        .clone();
    assert_eq!(
        json,
        "{\n    \"name\": \"Ada\",\n    \"count\": 9007199254740993\n}"
    );
    choose(&mut harness, "Operation", "Format YAML");
    assert_eq!(harness.state().utilities.current_input(), yaml);
    disabled(&harness, "Copy result");
    choose(&mut harness, "Operation", "JSON to YAML");
    assert!(harness.state().utilities.current_input().is_empty());
    input(
        &mut harness,
        r#"{"privateDraft":"界😀"}"#,
        Parameters::new(),
    );
    activate(&mut harness, "2 spaces");
    choose(&mut harness, "Operation", "Format YAML");
    assert_eq!(harness.state().utilities.current_input(), yaml);
    assert_eq!(
        harness.state().utilities.sessions["yaml-formatter"].parameters["indent"],
        "4"
    );
    choose(&mut harness, "Operation", "JSON to YAML");
    assert_eq!(
        harness.state().utilities.current_input(),
        r#"{"privateDraft":"界😀"}"#
    );
    assert_eq!(
        harness.state().utilities.sessions["yaml-formatter"].parameters["indent"],
        "2"
    );
    activate(&mut harness, "Convert to YAML");
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), "privateDraft: \"界😀\"\n");
}

#[test]
fn structured_hidden_option_only_json_draft_remains_unsaved_after_empty_yaml_copy() {
    let mut harness = structured_fixture(1100.0, 880.0, false, true);
    select(&mut harness, "yaml-formatter");
    choose(&mut harness, "Operation", "JSON to YAML");
    activate(&mut harness, "4 spaces");
    choose(&mut harness, "Operation", "Format YAML");
    activate(&mut harness, "Format YAML");
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), "");
    assert!(
        harness.state().utilities.sessions["yaml-formatter"]
            .markup_formatters
            .has_draft_work()
    );
    assert!(harness.state().utilities.has_unsaved_work());
    choose(&mut harness, "Operation", "JSON to YAML");
    assert!(harness.state().utilities.current_input().is_empty());
    assert_eq!(
        harness.state().utilities.sessions["yaml-formatter"].parameters["indent"],
        "4"
    );
}

#[test]
fn structured_sql_dialect_popup_reaches_every_policy_without_replacing_source() {
    let mut harness = structured_fixture(900.0, 760.0, false, false);
    select(&mut harness, "sql-formatter");
    let source = "select identifier from items where id = 1;";
    input(&mut harness, source, Parameters::new());
    for (value, title) in core::STRUCTURED_SQL_DIALECTS {
        choose(&mut harness, "Dialect", title);
        assert_eq!(
            harness.state().utilities.sessions["sql-formatter"].parameters["dialect"],
            *value
        );
        assert_eq!(harness.state().utilities.current_input(), source);
    }
    assert_eq!(core::STRUCTURED_SQL_DIALECTS.len(), 13);
}

#[test]
fn structured_yaml_and_sql_edits_and_errors_disable_exports() {
    for (id, source, run_action, edit_action, invalid) in [
        (
            "yaml-formatter",
            "name: Ada\n",
            "Format YAML",
            "4 spaces",
            "a: [1,2",
        ),
        (
            "sql-formatter",
            "select a from items;",
            "Format SQL",
            "Minify",
            "select 'unterminated",
        ),
    ] {
        let mut harness = structured_fixture(1100.0, 880.0, false, true);
        select(&mut harness, id);
        input(&mut harness, source, Parameters::new());
        activate(&mut harness, run_action);
        activate(&mut harness, "Copy result");
        let previous = copied(&harness);
        activate(&mut harness, edit_action);
        disabled(&harness, "Copy result");
        disabled(&harness, "Save result");
        assert_eq!(
            harness
                .get_by_role_and_label(Role::MultilineTextInput, "Result")
                .value()
                .as_deref(),
            Some(previous.as_str())
        );
        input(&mut harness, invalid, Parameters::new());
        activate(
            &mut harness,
            if id.starts_with("sql") {
                "Minify SQL"
            } else {
                run_action
            },
        );
        assert!(harness.state().utilities.sessions[id].error.is_some());
        disabled(&harness, "Copy result");
        disabled(&harness, "Save result");
        assert_eq!(harness.state().utilities.current_input(), invalid);
    }
}

#[test]
fn structured_large_unicode_json_preview_is_bounded_but_copy_is_exact() {
    let mut harness = structured_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "yaml-json");
    let source = format!("{}😀尾", "a".repeat(PREVIEW_BYTES - 2));
    let expected = format!("\"{source}\"");
    assert_eq!(expected.find('😀'), Some(PREVIEW_BYTES - 1));
    input(&mut harness, &source, Parameters::new());
    activate(&mut harness, "Convert to JSON");
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    assert!(result.accesskit_node().data().is_read_only());
    let preview = result.value().expect("bounded preview");
    assert_eq!(preview.len(), PREVIEW_BYTES - 1);
    assert_eq!(preview, &expected[..PREVIEW_BYTES - 1]);
    assert!(harness.query_by_label("Showing the first 16 KiB at a complete character boundary. Copy and Save retain the complete result.").is_some());
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), expected);
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Save result")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(harness.state().utilities.current_input(), source);
}

#[test]
fn structured_narrow_short_results_reveal_above_notes_without_editor_collapse() {
    for height in [560.0, 780.0] {
        for dark in [false, true] {
            let mut harness = structured_fixture(390.0, height, true, dark);
            select(&mut harness, "yaml-json");
            input(&mut harness, "name: Ada\n", Parameters::new());
            activate(&mut harness, "Convert to JSON");
            let result = visible_control(&mut harness, Role::MultilineTextInput, "Result");
            let viewport = harness
                .ctx
                .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("markup-result-clip")))
                .expect("shared result viewport");
            assert!(
                (128.0..=210.5).contains(&viewport.height()),
                "usable result viewport: {viewport:?}"
            );
            assert!(
                viewport.expand(0.5).contains_rect(result),
                "short JSON should fit: {result:?} within {viewport:?}"
            );
            let details = harness.get_by_label("YAML behavior").rect();
            assert!(
                details.top() >= result.bottom(),
                "notes/details must follow result"
            );
            assert_eq!(
                harness
                    .get_by_role_and_label(Role::MultilineTextInput, "Result")
                    .value()
                    .as_deref(),
                Some("{\n  \"name\": \"Ada\"\n}")
            );
            assert_eq!(harness.state().utilities.current_input(), "name: Ada\n");
        }
    }
}

#[test]
#[ignore = "Dedicated structured formatter GPU captures; synthetic components only"]
fn structured_capture_workspaces_controls_and_errors() {
    const CASES: [&str; 20] = [
        "yaml-formatter-initial",
        "yaml-json-initial",
        "sql-formatter-initial",
        "sql-minifier-initial",
        "yaml-format",
        "yaml-to-json",
        "json-to-yaml",
        "yaml-multidoc",
        "yaml-error",
        "yaml-stale",
        "yaml-empty",
        "yaml-long",
        "yaml-operation-popup",
        "sql-format",
        "sql-minify",
        "sql-procedural",
        "sql-error",
        "sql-settings",
        "sql-dialect-popup",
        "sql-long",
    ];
    const PROFILES: [(&str, f32, f32, bool, bool); 4] = [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ];
    let selected_case = std::env::var("POLYMATH_STRUCTURED_CAPTURE_CASE").ok();
    let selected_profile = std::env::var("POLYMATH_STRUCTURED_CAPTURE_PROFILE").ok();
    if let Some(case) = selected_case.as_deref() {
        assert!(CASES.contains(&case), "unknown capture case");
    }
    if let Some(profile) = selected_profile.as_deref() {
        assert!(
            PROFILES.iter().any(|entry| entry.0 == profile),
            "unknown profile"
        );
    }
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_STRUCTURED_CAPTURE_DIR").expect("fresh capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite capture evidence");
    let deadline = Instant::now() + Duration::from_secs(600);
    let mut rows = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, mobile, dark) in PROFILES {
        if selected_profile
            .as_deref()
            .is_some_and(|value| value != profile)
        {
            continue;
        }
        for case in CASES {
            if selected_case.as_deref().is_some_and(|value| value != case) {
                continue;
            }
            assert!(Instant::now() < deadline, "bounded capture deadline");
            let mut harness = structured_fixture(width, height, mobile, dark);
            harness.set_render_cursor(false);
            if let Some(id) = case.strip_suffix("-initial") {
                select(&mut harness, id);
            } else {
                let id = match case {
                    "yaml-to-json" | "yaml-multidoc" | "yaml-long" => "yaml-json",
                    "sql-minify" => "sql-minifier",
                    value if value.starts_with("sql-") => "sql-formatter",
                    _ => "yaml-formatter",
                };
                select(&mut harness, id);
                if case == "yaml-operation-popup" || case == "sql-dialect-popup" {
                    let label = if case.starts_with("yaml") {
                        "Operation"
                    } else {
                        "Dialect"
                    };
                    if label == "Dialect" {
                        choose(&mut harness, label, "SQL Server (T-SQL)");
                    }
                    visible_control(&mut harness, Role::ComboBox, label);
                    harness.get_by_role_and_label(Role::ComboBox, label).click();
                    harness.run_steps(4);
                    assert!(
                        harness
                            .ctx
                            .memory(|memory| memory.areas().top_layer_id(egui::Order::Foreground))
                            .is_some(),
                        "actual choice popup must be open"
                    );
                } else if case == "sql-settings" {
                    // Narrow layouts start with advanced settings collapsed.
                    // Open the real disclosure; never inject private widget state.
                    if mobile {
                        visible_control(
                            &mut harness,
                            Role::DisclosureTriangle,
                            "Formatting settings",
                        );
                        harness
                            .get_by_role_and_label(Role::DisclosureTriangle, "Formatting settings")
                            .click();
                        harness.run_steps(4);
                    }
                    visible_control(&mut harness, Role::ComboBox, "Keyword case");
                    visible_control(&mut harness, Role::CheckBox, "Dense operators (a=b)");
                } else {
                    let mut parameters = Parameters::new();
                    let source = match case {
                        "json-to-yaml" => {
                            parameters.insert("operation".into(), "JSON to YAML".into());
                            r#"{"name":"Ada","message":"界","items":[1,2]}"#.into()
                        }
                        "yaml-multidoc" => "name: Ada\n---\nname: Lin\n".into(),
                        "yaml-error" => "name: Ada\nitems: [1, 2\n".into(),
                        "yaml-empty" => String::new(),
                        "yaml-long" => (0..700)
                            .map(|index| {
                                format!("entry_{index}: \"Local text 界 stays on this device\"\n")
                            })
                            .collect::<String>(),
                        "sql-error" => "select 'unfinished".into(),
                        "sql-procedural" => {
                            parameters.insert("dialect".into(), "plsql".into());
                            "begin if flag = 1 then null; else null; end if; end;\n/\n".into()
                        }
                        "sql-long" => (0..100)
                            .map(|index| format!("select {index} as item;\n"))
                            .collect::<String>(),
                        value if value.starts_with("sql-") => {
                            "select name,total from items where total > 10 order by name;".into()
                        }
                        _ => "name: Ada\ncount: 9007199254740993\nitems: [1, 2]\n".into(),
                    };
                    input(&mut harness, &source, parameters);
                    let run = markup_formatters::run_label(
                        &harness.state().utilities.sessions[id].parameters,
                    );
                    activate(&mut harness, &run);
                    if case.ends_with("-error") {
                        let error = harness.state().utilities.sessions[id]
                            .error
                            .clone()
                            .expect("synthetic invalid source must report an error");
                        harness.get_by_label(&error).scroll_to_me();
                        harness.run_steps(4);
                        disabled(&harness, "Copy result");
                        disabled(&harness, "Save result");
                    } else {
                        assert!(harness.state().utilities.sessions[id].error.is_none());
                        assert!(harness.state().utilities.sessions[id].output.is_some());
                        if case == "yaml-stale" {
                            activate(&mut harness, "4 spaces");
                            disabled(&harness, "Copy result");
                            disabled(&harness, "Save result");
                        }
                        visible_control(&mut harness, Role::Button, "Copy result");
                    }
                }
            }
            let filename = format!("{profile}-{case}.png");
            harness
                .render()
                .expect("GPU render")
                .save(out.join(&filename))
                .expect("PNG");
            let size = std::fs::metadata(out.join(&filename))
                .expect("capture file")
                .len();
            bytes += size;
            assert!(bytes <= 64 * 1024 * 1024, "bounded capture artifacts");
            rows.push(
                serde_json::json!({"file":filename,"profile":profile,"case":case,"bytes":size}),
            );
        }
    }
    let expected = if selected_case.is_some() {
        1
    } else {
        CASES.len()
    } * if selected_profile.is_some() {
        1
    } else {
        PROFILES.len()
    };
    assert_eq!(rows.len(), expected);
    std::fs::write(
        out.join("manifest.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "status":"rendered_pending_review", "captures":rows, "bytes":bytes,
            "scale":1.25, "selectedCase":selected_case, "selectedProfile":selected_profile,
            "scope":"Actual native GPU component images using production theme and system font provider. Synthetic data only. No OS picker, system clipboard, native mouse/trackpad or save acceptance. Every image requires independent visual review."
        })).expect("manifest JSON"),
    ).expect("manifest write");
}
