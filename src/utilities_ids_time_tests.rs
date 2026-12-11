//! Dedicated native workflows. No real clipboard, native picker or user files.
use super::*;

fn visible_control(harness: &mut Harness<'_, Fixture>, role: Role, label: &str) -> egui::Rect {
    harness.get_by_role_and_label(role, label).scroll_to_me();
    harness.run_steps(4);
    let rect = harness.get_by_role_and_label(role, label).rect();
    let bounds = harness.ctx.content_rect();
    if !bounds.expand(0.5).contains_rect(rect) {
        let root = std::env::var_os("POLYMATH_IDS_TIME_FAILURE_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::env::temp_dir()
                    .join(format!("polymath-ids-time-failure-{}", std::process::id()))
            });
        if root.is_absolute() && std::fs::create_dir_all(&root).is_ok() {
            let safe: String = label
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let name = format!("visibility-{}-{safe}", std::process::id());
            let image_path = root.join(format!("{name}.png"));
            if !image_path.exists() {
                if let Ok(image) = harness.render() {
                    let _ = image.save(&image_path);
                }
                let metadata = serde_json::json!({"label":label,"role":format!("{role:?}"),
                    "tool":harness.state().utilities.selected,
                    "mobile":harness.state().mobile,"dark":harness.state().dark,
                    "bounds":format!("{bounds:?}"),"control":format!("{rect:?}"),
                    "image":image_path});
                let _ = std::fs::write(
                    root.join(format!("{name}.json")),
                    serde_json::to_vec_pretty(&metadata).unwrap(),
                );
                eprintln!("Visibility failure evidence: {}", image_path.display());
            }
        }
    }
    assert!(
        bounds.expand(0.5).contains_rect(rect),
        "{label} should scroll into {bounds:?}, got {rect:?}"
    );
    rect
}

fn time_parameters() -> Parameters {
    Parameters::from([
        ("timezone".into(), "UTC".into()),
        ("reference".into(), "2026-01-01T00:00:00Z".into()),
        ("zones".into(), "UTC,Asia/Kolkata".into()),
    ])
}
fn regex_parameters() -> Parameters {
    Parameters::from([
        ("pattern".into(), r"(?<word>\w+)-(\d+)".into()),
        ("flags".into(), "g".into()),
        ("replace".into(), "Yes".into()),
        ("replacement".into(), "$<word>:$2".into()),
    ])
}
fn prepare(harness: &mut Harness<'_, Fixture>, id: &str, input: &str, parameters: Parameters) {
    let utilities = &mut harness.state_mut().utilities;
    utilities.select(id).unwrap();
    utilities.set_input(input.into(), parameters).unwrap();
    let session = utilities.sessions.get_mut(id).unwrap();
    match core::run(id, &session.input, &session.parameters) {
        Ok(output) => {
            session.ids_time.accept_output(&output);
            session.output = Some(output);
        }
        Err(error) => session.error = Some(error),
    }
    harness.run_steps(4);
}
fn activate(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(3);
    finish_job(harness);
}
fn disclose(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::DisclosureTriangle, label);
    harness
        .get_by_role_and_label(Role::DisclosureTriangle, label)
        .click();
    harness.run_steps(3);
}
fn copied(harness: &Harness<'_, Fixture>) -> String {
    harness
        .ctx
        .data(|data| data.get_temp::<String>(egui::Id::unique("ids-time-exact-copy")))
        .expect("real copy action")
}
fn enter(harness: &mut Harness<'_, Fixture>, label: &str, value: &str) {
    visible_control(harness, Role::TextInput, label);
    harness
        .get_by_role_and_label(Role::TextInput, label)
        .focus();
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::TextInput, label)
        .type_text(value);
    harness.run_steps(3);
}

#[test]
fn ids_time_forms_actions_fit_desktop_narrow_light_dark_at_125_percent() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        for (id, input, parameters, action, copy) in [
            (
                "nanoid-generator",
                "",
                Parameters::from([("count".into(), "3".into())]),
                "Generate IDs",
                "Copy all IDs",
            ),
            (
                "regex-library",
                "route-12 and lane-34",
                regex_parameters(),
                "Test pattern",
                "Copy regex literal",
            ),
            (
                "timestamp-converter",
                "1700000000000000001",
                time_parameters(),
                "Convert timestamp",
                "Copy Unix seconds",
            ),
        ] {
            let mut harness = fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            harness.state_mut().utilities.select(id).unwrap();
            harness.run_steps(4);
            // Initial inputs must be visible before any scroll-to-control helper.
            let initial_editor = match id {
                "regex-library" => Some("Regular expression"),
                "timestamp-converter" => Some("Timestamp or date"),
                _ => None,
            };
            if let Some(label) = initial_editor {
                let rect = harness.get_by_role_and_label(Role::TextInput, label).rect();
                assert!(
                    harness.ctx.content_rect().expand(0.5).contains_rect(rect),
                    "Initial {label} must fit without scrolling: {rect:?}"
                );
            }
            prepare(&mut harness, id, input, parameters);
            if id == "regex-library" {
                for label in [
                    "g · Global",
                    "i · Ignore case",
                    "m · Multiline",
                    "s · Dot all",
                    "u · Unicode",
                    "y · Sticky",
                    "Replace matches",
                ] {
                    visible_control(&mut harness, Role::CheckBox, label);
                }
            }
            visible_control(&mut harness, Role::Button, action);
            visible_control(&mut harness, Role::Button, copy);
            assert!(
                harness
                    .query_by_role_and_label(Role::MultilineTextInput, "Result")
                    .is_none(),
                "No raw JSON workbench"
            );
        }
    }
}

#[test]
fn ids_time_uuid_inspection_preserves_generated_batch_and_exact_copy() {
    let mut harness = fixture(1100.0, 900.0, false, false);
    prepare(
        &mut harness,
        "nanoid-generator",
        "",
        Parameters::from([("count".into(), "4".into())]),
    );
    let output: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["nanoid-generator"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    let expected = output["text"].as_str().unwrap();
    activate(&mut harness, "Copy all IDs");
    assert_eq!(copied(&harness), expected);
    assert!(!copied(&harness).ends_with('\n'));
    enter(
        &mut harness,
        "UUID to inspect",
        "{01890f3e-7c00-7000-8000-000000000000}",
    );
    activate(&mut harness, "Inspect UUID");
    assert!(harness.query_by_label("Valid UUID structure").is_some());
    activate(&mut harness, "Copy UUID timestamp");
    assert_eq!(copied(&harness), "2023-07-01T02:18:20.544Z");
    activate(&mut harness, "Copy all IDs");
    assert_eq!(copied(&harness), expected);
    activate(&mut harness, "UUID v4");
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Copy all IDs")
            .is_none()
    );
    visible_control(&mut harness, Role::CheckBox, "Uppercase");
    harness
        .get_by_role_and_label(Role::CheckBox, "Uppercase")
        .click();
    harness.run_steps(3);
    activate(&mut harness, "Generate IDs");
    let output: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["nanoid-generator"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    assert!(output["ids"].as_array().unwrap().iter().all(|id| {
        let text = id.as_str().unwrap();
        text == text.to_uppercase() && core::inspect_uuid(text).unwrap().valid
    }));
}

#[test]
fn ids_time_prepare_request_preserves_explicit_invalid_clock_and_zone() {
    let parameters = Parameters::from([
        ("reference".into(), "not-an-instant".into()),
        ("timezone".into(), "Mars/Base".into()),
    ]);
    let mut request = ids_time::Request {
        input: "0".into(),
        parameters: parameters.clone(),
    };
    assert!(ids_time::prepare_request("timestamp-converter", &mut request).is_empty());
    assert_eq!(request.parameters, parameters);
    let mut request = ids_time::Request {
        input: String::new(),
        parameters: Parameters::from([("mode".into(), "UUID v4".into())]),
    };
    assert!(ids_time::prepare_request("nanoid-generator", &mut request).is_empty());
    assert!(!request.parameters.contains_key("reference"));
    request.parameters.insert("mode".into(), "UUID v7".into());
    assert!(!ids_time::prepare_request("nanoid-generator", &mut request).is_empty());
    assert!(!request.parameters["reference"].is_empty());
}

#[test]
fn ids_time_timezone_limit_counts_display_zone_and_duplicate_add_is_noop() {
    let mut zones: Vec<String> = core::supported_timezone_ids()
        .into_iter()
        .filter(|zone| zone != "UTC")
        .take(31)
        .collect();
    assert_eq!(zones.len(), 31);
    let candidate = core::supported_timezone_ids()
        .into_iter()
        .find(|zone| zone != "UTC" && !zones.contains(zone))
        .unwrap();
    let before = zones.clone();
    assert!(ids_time::add_timezone(&mut zones, &candidate, "UTC").is_err());
    assert_eq!(zones, before);
    let duplicate = zones[0].clone();
    assert!(!ids_time::add_timezone(&mut zones, &duplicate, "UTC").unwrap());
    assert_eq!(zones, before);
    assert!(ids_time::add_timezone(&mut zones, "UTC", "UTC").unwrap());
    assert_eq!(zones.len(), 32);
}

#[test]
fn ids_time_long_timezone_actions_fit_narrow_and_keep_specific_accessible_names() {
    let longest = core::supported_timezone_ids()
        .into_iter()
        .max_by_key(String::len)
        .unwrap();
    for dark in [false, true] {
        let mut harness = fixture(390.0, 780.0, true, dark);
        harness.ctx.set_zoom_factor(1.25);
        harness.run_steps(1);
        harness.set_size(vec2(390.0, 780.0));
        let mut parameters = time_parameters();
        parameters.insert("zones".into(), longest.clone());
        prepare(&mut harness, "timestamp-converter", "0", parameters);
        disclose(&mut harness, "Additional timezones");
        visible_control(&mut harness, Role::Button, &format!("Remove {longest}"));
        activate(&mut harness, &format!("Copy time in {longest}"));
        assert!(!copied(&harness).is_empty());
        activate(&mut harness, &format!("Remove {longest}"));
        assert_eq!(
            harness.state().utilities.sessions["timestamp-converter"].parameters["zones"],
            ""
        );
    }
}

#[test]
fn ids_time_regex_replacement_named_captures_flags_and_preset_preserve_text() {
    let mut harness = fixture(1280.0, 900.0, false, true);
    prepare(
        &mut harness,
        "regex-library",
        "route-12 and lane-34",
        regex_parameters(),
    );
    activate(&mut harness, "Copy replacement");
    assert_eq!(copied(&harness), "route:12 and lane:34");
    activate(&mut harness, "Copy regex literal");
    assert_eq!(copied(&harness), r"/(?<word>\w+)-(\d+)/g");
    visible_control(&mut harness, Role::CheckBox, "i · Ignore case");
    harness
        .get_by_role_and_label(Role::CheckBox, "i · Ignore case")
        .click();
    harness.run_steps(3);
    assert!(
        harness.state().utilities.sessions["regex-library"]
            .output
            .is_none()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Copy replacement")
            .is_none()
    );
    assert_eq!(
        harness.state().utilities.sessions["regex-library"].parameters["flags"],
        "gi"
    );
    activate(&mut harness, "Use Email address");
    assert_eq!(
        harness.state().utilities.current_input(),
        "route-12 and lane-34"
    );
    activate(&mut harness, "Use pattern, keep text");
    assert_eq!(
        harness.state().utilities.current_input(),
        "route-12 and lane-34"
    );
    let entry = core::regex_library()
        .iter()
        .find(|entry| entry.id == "email")
        .unwrap();
    assert_eq!(
        harness.state().utilities.sessions["regex-library"].parameters["pattern"],
        entry.pattern
    );
    assert_eq!(
        harness.state().utilities.sessions["regex-library"].parameters["replace"],
        "No"
    );
    activate(&mut harness, "Use Email address");
    activate(&mut harness, "Use pattern and sample");
    assert_eq!(harness.state().utilities.current_input(), entry.sample);
    activate(&mut harness, "Test pattern");
    let output: serde_json::Value = serde_json::from_str(
        &harness.state().utilities.sessions["regex-library"]
            .output
            .as_ref()
            .unwrap()
            .text,
    )
    .unwrap();
    assert!(output["count"].as_u64().unwrap() > 0);
}

#[test]
fn ids_time_regex_unpaired_utf16_copy_is_explicit_and_lossless() {
    let mut harness = fixture(1100.0, 900.0, false, false);
    prepare(
        &mut harness,
        "regex-library",
        "😀",
        Parameters::from([("pattern".into(), ".".into()), ("flags".into(), "g".into())]),
    );
    activate(&mut harness, "Copy match 1 UTF-16");
    assert_eq!(copied(&harness), "[55357]");
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Copy match 1")
            .is_none()
    );
}

#[test]
fn ids_time_timestamp_exact_nanoseconds_reverse_is_independent_and_drafts_survive() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    prepare(
        &mut harness,
        "timestamp-converter",
        "1700000000000000001",
        time_parameters(),
    );
    activate(&mut harness, "Copy ISO 8601 (UTC)");
    assert_eq!(copied(&harness), "2023-11-14T22:13:20.000000001Z");
    enter(&mut harness, "Local date and time", "2024-02-29T12:34:56");
    enter(
        &mut harness,
        "Date timezone (blank uses local)",
        "Asia/Kolkata",
    );
    activate(&mut harness, "Convert date");
    activate(&mut harness, "Copy Date ISO 8601");
    assert_eq!(copied(&harness), "2024-02-29T07:04:56Z");
    activate(&mut harness, "Copy ISO 8601 (UTC)");
    assert_eq!(copied(&harness), "2023-11-14T22:13:20.000000001Z");
    assert_eq!(
        harness.state().utilities.current_input(),
        "1700000000000000001"
    );
    harness
        .state_mut()
        .utilities
        .select("nanoid-generator")
        .unwrap();
    harness
        .state_mut()
        .utilities
        .select("timestamp-converter")
        .unwrap();
    harness.run_steps(3);
    activate(&mut harness, "Copy Date ISO 8601");
    assert_eq!(copied(&harness), "2024-02-29T07:04:56Z");
    activate(&mut harness, "Use current time");
    assert!(
        harness
            .state()
            .utilities
            .current_input()
            .parse::<u64>()
            .unwrap()
            > 1_700_000_000
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Copy ISO 8601 (UTC)")
            .is_none()
    );
    activate(&mut harness, "Copy Date ISO 8601");
    assert_eq!(copied(&harness), "2024-02-29T07:04:56Z");
}

#[test]
fn ids_time_import_cancel_and_failed_retry_do_not_expose_stale_output() {
    let mut harness = fixture(1100.0, 900.0, false, false);
    prepare(
        &mut harness,
        "regex-library",
        "route-12",
        regex_parameters(),
    );
    activate(&mut harness, "Open text file");
    assert!(harness.state().utilities.sessions["regex-library"].confirm_import);
    activate(&mut harness, "Keep current input");
    assert_eq!(harness.state().utilities.current_input(), "route-12");
    activate(&mut harness, "Copy replacement");
    assert_eq!(copied(&harness), "route:12");
    // Keep the old visible result but invalidate the new requested expression:
    // the explicit Run action must remove it before an error returns.
    harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("regex-library")
        .unwrap()
        .parameters
        .insert("pattern".into(), "(".into());
    activate(&mut harness, "Test pattern");
    assert!(
        harness.state().utilities.sessions["regex-library"]
            .error
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Copy replacement")
            .is_none()
    );
}

#[test]
#[ignore = "Dedicated developer identifier/time GPU captures; synthetic data, no native I/O"]
fn ids_time_capture_all_workflows_and_edge_states() {
    const CASES: [&str; 13] = [
        "nanoid-initial",
        "uuid-initial",
        "regex-initial",
        "timestamp-initial",
        "nanoid",
        "uuid-inspector",
        "regex",
        "regex-replace",
        "regex-error",
        "timestamp",
        "timestamp-reverse",
        "timestamp-zones",
        "timestamp-error",
    ];
    let selected_case = std::env::var("POLYMATH_IDS_TIME_CAPTURE_CASE").ok();
    if let Some(case) = selected_case.as_deref() {
        assert!(
            CASES.contains(&case),
            "Unknown or empty capture case: {case:?}"
        );
    }
    let expected_count = if selected_case.is_some() { 4 } else { 52 };
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_IDS_TIME_CAPTURE_DIR").expect("fresh absolute directory"),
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
        for case in CASES {
            if selected_case
                .as_deref()
                .is_some_and(|selected| selected != case)
            {
                continue;
            }
            assert!(start.elapsed() < Duration::from_secs(480));
            let mut harness = fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            harness.set_render_cursor(false);
            let focus = match case {
                "nanoid-initial" | "uuid-initial" | "regex-initial" | "timestamp-initial" => {
                    let id = match case {
                        "nanoid-initial" | "uuid-initial" => "nanoid-generator",
                        "regex-initial" => "regex-library",
                        _ => "timestamp-converter",
                    };
                    harness.state_mut().utilities.select(id).unwrap();
                    if case == "uuid-initial" {
                        harness
                            .state_mut()
                            .utilities
                            .set_input(
                                String::new(),
                                Parameters::from([("mode".into(), "UUID v4".into())]),
                            )
                            .unwrap();
                    }
                    harness.run_steps(4);
                    // Preserve first-open scroll position and default drafts.
                    None
                }
                "nanoid" => {
                    prepare(
                        &mut harness,
                        "nanoid-generator",
                        "",
                        Parameters::from([("count".into(), "10".into())]),
                    );
                    Some("Copy all IDs")
                }
                "uuid-inspector" => {
                    prepare(
                        &mut harness,
                        "nanoid-generator",
                        "{01890f3e-7c00-7000-8000-000000000000}",
                        Parameters::from([
                            ("mode".into(), "UUID v7".into()),
                            ("count".into(), "3".into()),
                            ("reference".into(), "2026-01-01T00:00:00Z".into()),
                        ]),
                    );
                    activate(&mut harness, "Inspect UUID");
                    Some("Copy UUID timestamp")
                }
                "regex" => {
                    let mut p = regex_parameters();
                    p.insert("replace".into(), "No".into());
                    prepare(&mut harness, "regex-library", "route-12 and lane-34", p);
                    Some("Copy match 1")
                }
                "regex-replace" => {
                    prepare(
                        &mut harness,
                        "regex-library",
                        "route-12 and lane-34",
                        regex_parameters(),
                    );
                    Some("Copy replacement")
                }
                "regex-error" => {
                    prepare(
                        &mut harness,
                        "regex-library",
                        "synthetic input",
                        Parameters::from([("pattern".into(), "(".into())]),
                    );
                    None
                }
                "timestamp" => {
                    prepare(
                        &mut harness,
                        "timestamp-converter",
                        "1700000000000000001",
                        time_parameters(),
                    );
                    Some("Copy ISO 8601 (UTC)")
                }
                "timestamp-reverse" => {
                    prepare(&mut harness, "timestamp-converter", "0", time_parameters());
                    enter(&mut harness, "Local date and time", "2024-02-29T12:34:56");
                    enter(
                        &mut harness,
                        "Date timezone (blank uses local)",
                        "Asia/Kolkata",
                    );
                    activate(&mut harness, "Convert date");
                    Some("Copy Date ISO 8601")
                }
                "timestamp-zones" => {
                    let longest = core::supported_timezone_ids()
                        .into_iter()
                        .max_by_key(String::len)
                        .unwrap();
                    let mut parameters = time_parameters();
                    parameters.insert("zones".into(), longest.clone());
                    prepare(&mut harness, "timestamp-converter", "0", parameters);
                    disclose(&mut harness, "Additional timezones");
                    visible_control(
                        &mut harness,
                        Role::Button,
                        &format!("Copy time in {longest}"),
                    );
                    None
                }
                _ => {
                    prepare(
                        &mut harness,
                        "timestamp-converter",
                        "2024-02-30",
                        time_parameters(),
                    );
                    None
                }
            };
            if let Some(label) = focus {
                visible_control(&mut harness, Role::Button, label);
            }
            let name = format!("{profile}-{case}.png");
            harness.render().unwrap().save(out.join(&name)).unwrap();
            let size = std::fs::metadata(out.join(&name)).unwrap().len();
            bytes += size;
            assert!(bytes < 48 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"bytes":size,"profile":profile,"case":case}));
        }
    }
    assert_eq!(rows.len(), expected_count);
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","captures":rows,"bytes":bytes,"scale":1.25,"selectedCase":selected_case,"expectedCount":expected_count,"scope":"Native component captures across four profiles; synthetic inputs; no actual clipboard or picker. Unfiltered: 52 captures including 16 initial viewports."})).unwrap()).unwrap();
}
