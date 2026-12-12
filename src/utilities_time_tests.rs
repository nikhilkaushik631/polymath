//! Production time controls with deterministic clocks; never opens speakers.
use super::*;
const NOW: &str = "2024-01-01T00:00:00Z";
fn time_fixture(width: f32, height: f32, mobile: bool, dark: bool) -> Harness<'static, Fixture> {
    let mut harness = super::fixture(width, height, mobile, dark);
    crate::ui_kit::apply_app_theme(&harness.ctx, dark);
    harness.ctx.set_zoom_factor(1.25);
    harness
        .state_mut()
        .utilities
        .time_service
        .set_test_clock(NOW, 0)
        .expect("injected clock");
    harness.run_steps(1);
    harness.set_size(vec2(width, height));
    harness.run_steps(3);
    harness
}
fn clock(h: &mut Harness<'_, Fixture>, ns: u128) {
    h.state_mut()
        .utilities
        .time_service
        .set_test_clock(NOW, ns)
        .expect("injected elapsed time");
    h.run_steps(2);
}
fn click(h: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(h, Role::Button, label);
    h.get_by_role_and_label(Role::Button, label).click();
    h.run_steps(3);
}
fn finish_time(h: &mut Harness<'_, Fixture>, id: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        h.run_steps(2);
        if !h.state().utilities.sessions[id].time.is_pending() {
            break;
        }
        assert!(Instant::now() < deadline, "bounded native time result");
        std::thread::sleep(Duration::from_millis(2));
    }
    h.run_steps(2);
}
/// Shared all-form sweep calls this after selecting and seeding the case. The
/// clock is injected before native control activation; stateless trace fixtures
/// remain in core tests and never reset the actual retained timer implicitly.
pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    let reference = case["parameters"]["reference"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(NOW);
    h.state_mut()
        .utilities
        .time_service
        .set_test_clock(reference, 0)
        .expect("fixture clock");
    h.run_steps(3);
    if id == "stopwatch" {
        h.state_mut()
            .utilities
            .time_service
            .restore_defaults_confirmed(true)
            .expect("test reset");
        h.run_steps(2);
        click(h, "Start");
        clock(h, 1_250_000_000);
        click(h, "Lap");
        clock(h, 2_500_000_000);
        click(h, "Pause");
        clock(h, 9_000_000_000);
        assert_eq!(
            h.state()
                .utilities
                .time_service
                .test_view()
                .unwrap()
                .elapsed_ns,
            2_500_000_000
        );
        clock(h, 10_000_000_000);
        click(h, "Resume");
        clock(h, 11_000_000_000);
        click(h, "Lap");
        let view = h.state().utilities.time_service.test_view().unwrap();
        assert_eq!(view.elapsed_ns, 3_500_000_000);
        assert_eq!(view.laps.len(), 2);
        click(h, "Copy laps");
        finish_job(h);
        assert_eq!(
            h.ctx
                .data(|d| d.get_temp::<String>(egui::Id::unique("time-workspace-exact-copy")))
                .as_deref(),
            Some("1\t00:00:01.250\t00:00:01.250\n2\t00:00:02.250\t00:00:03.500")
        );
        assert!(h.state().utilities.time_service.has_retained_work());
        click(h, "Reset");
        click(h, "Keep current timer");
        assert_eq!(
            h.state()
                .utilities
                .time_service
                .test_view()
                .unwrap()
                .laps
                .len(),
            2
        );
        click(h, "Reset");
        click(h, "Reset timer");
        assert!(!h.state().utilities.time_service.has_retained_work());
        return;
    }
    click(
        h,
        if matches!(id, "timezone-converter" | "world-clock") {
            "Compare time"
        } else {
            "Update result"
        },
    );
    finish_time(h, id);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session.output.as_ref().expect("native calculation result");
    assert_eq!(output.extension, "json");
    let actual: serde_json::Value = serde_json::from_str(&output.text).expect("structured result");
    assert_eq!(
        actual, case["expected"]["value"],
        "exact frozen native result {id}"
    );
    for label in match id {
        "relative-time" => ["Copy phrase", "Save snapshot"],
        "countdown-timer" => ["Copy countdown", "Save snapshot"],
        _ => ["Copy UTC ISO", "Save comparison"],
    } {
        visible_control(h, Role::Button, label);
    }
}
fn cases() -> std::collections::BTreeMap<String, serde_json::Value> {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../docs/testing/utilities-time-tools.json")).unwrap();
    let mut result = std::collections::BTreeMap::new();
    for case in fixture["cases"].as_array().unwrap() {
        result
            .entry(case["id"].as_str().unwrap().into())
            .or_insert_with(|| case.clone());
    }
    result
}
#[test]
fn time_workspaces_exact_results_and_retained_controls_fit_native_themes() {
    for mobile in [false, true] {
        for dark in [false, true] {
            let mut h = time_fixture(if mobile { 390.0 } else { 1100.0 }, 780.0, mobile, dark);
            for (id, case) in cases() {
                h.state_mut().utilities.select(&id).unwrap();
                let parameters = case["parameters"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap().into()))
                    .collect();
                h.state_mut()
                    .utilities
                    .set_input(case["input"].as_str().unwrap().into(), parameters)
                    .unwrap();
                h.run_steps(3);
                exercise_form(&mut h, &id, &case);
            }
        }
    }
}
#[test]
fn time_running_clock_survives_navigation_copy_and_other_session_eviction() {
    let mut h = time_fixture(390.0, 780.0, true, true);
    h.state_mut().utilities.select("stopwatch").unwrap();
    h.run_steps(3);
    click(&mut h, "Start");
    clock(&mut h, 1_000_000_000);
    click(&mut h, "Lap");
    let ids: Vec<_> = core::tools()
        .filter(|tool| !time_tools::supports(tool.id))
        .take(12)
        .map(|tool| tool.id)
        .collect();
    assert_eq!(ids.len(), 12);
    for id in ids {
        h.state_mut()
            .utilities
            .select(id)
            .expect("unrelated utility");
        h.run_steps(1);
    }
    clock(&mut h, 5_000_000_000);
    assert!(h.state().utilities.time_service.has_retained_work());
    let view = h.state().utilities.time_service.test_view().unwrap();
    assert!(view.running);
    assert_eq!(view.elapsed_ns, 5_000_000_000);
    assert_eq!(view.laps.len(), 1);
    h.state_mut().utilities.select("stopwatch").unwrap();
    h.run_steps(3);
    visible_control(&mut h, Role::Button, "Pause");
    click(&mut h, "Reset");
    click(&mut h, "Reset timer");
}
#[test]
fn time_completed_duration_is_readable_and_cannot_resume() {
    let mut h = time_fixture(390.0, 780.0, true, false);
    h.state_mut().utilities.select("stopwatch").unwrap();
    h.run_steps(3);
    click(&mut h, "Timer");
    click(&mut h, "1 min");
    click(&mut h, "Start");
    clock(&mut h, 60_000_000_000);
    assert!(h.query_by_role_and_label(Role::Button, "Resume").is_none());
    assert!(
        h.get_by_role_and_label(Role::Button, "Completed")
            .accesskit_node()
            .is_disabled()
    );
    assert!(h.query_by_label("Duration: 1 min 0 sec").is_some());
    visible_control(&mut h, Role::Button, "Reset");
    assert_eq!(h.state().utilities.time_service.completion_count(), 1);
    clock(&mut h, 90_000_000_000);
    assert_eq!(h.state().utilities.time_service.completion_count(), 1);
}

#[test]
#[ignore = "Production-themed deterministic time workspaces; no native OS actions"]
fn time_capture_workspaces_controls_and_errors() {
    const CASES: [&str; 12] = [
        "converter-initial",
        "converter-result",
        "world-live",
        "relative-result",
        "relative-error",
        "countdown-result",
        "stopwatch-idle",
        "stopwatch-laps",
        "reset-confirmation",
        "timer-idle",
        "timer-complete",
        "pomodoro-running",
    ];
    const PROFILES: [(&str, f32, f32, bool, bool); 4] = [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ];
    let selected_case = std::env::var("POLYMATH_TIME_CAPTURE_CASE").ok();
    let selected_profile = std::env::var("POLYMATH_TIME_CAPTURE_PROFILE").ok();
    if let Some(case) = selected_case.as_deref() {
        assert!(CASES.contains(&case), "unknown capture case");
    }
    if let Some(profile) = selected_profile.as_deref() {
        assert!(PROFILES.iter().any(|p| p.0 == profile), "unknown profile");
    }
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_TIME_CAPTURE_DIR").expect("fresh absolute capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite capture evidence");
    let deadline = Instant::now() + Duration::from_secs(600);
    let mut rows = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, mobile, dark) in PROFILES {
        if selected_profile.as_deref().is_some_and(|p| p != profile) {
            continue;
        }
        for case in CASES {
            if selected_case.as_deref().is_some_and(|c| c != case) {
                continue;
            }
            assert!(Instant::now() < deadline, "bounded capture deadline");
            let mut h = time_fixture(width, height, mobile, dark);
            h.set_render_cursor(false);
            let id = match case {
                "converter-initial" | "converter-result" => "timezone-converter",
                "world-live" => "world-clock",
                "relative-result" | "relative-error" => "relative-time",
                "countdown-result" => "countdown-timer",
                _ => "stopwatch",
            };
            h.state_mut().utilities.select(id).unwrap();
            if id != "stopwatch" {
                let fixture = &cases()[id];
                let mut parameters: Parameters = fixture["parameters"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap().into()))
                    .collect();
                let input = match case {
                    "relative-error" => "not-a-date",
                    "countdown-result" => "2024-01-05T12:00:00Z",
                    _ => fixture["input"].as_str().unwrap(),
                };
                if case == "world-live" {
                    parameters.insert("mode".into(), "Live".into());
                    parameters.remove("reference");
                }
                h.state_mut()
                    .utilities
                    .set_input(input.into(), parameters)
                    .unwrap();
                h.run_steps(4);
                if case != "converter-initial" {
                    click(
                        &mut h,
                        if matches!(id, "timezone-converter" | "world-clock") {
                            "Compare time"
                        } else {
                            "Update result"
                        },
                    );
                    finish_time(&mut h, id);
                    if case == "relative-error" {
                        assert!(h.state().utilities.sessions[id].error.is_some());
                    } else {
                        assert!(h.state().utilities.sessions[id].output.is_some());
                    }
                }
            } else {
                h.run_steps(4);
                match case {
                    "stopwatch-laps" | "reset-confirmation" => {
                        click(&mut h, "Start");
                        clock(&mut h, 100_000_000_000);
                        click(&mut h, "Lap");
                        clock(&mut h, 7_300_000_000_000);
                        click(&mut h, "Lap");
                        click(&mut h, "Pause");
                        if case == "reset-confirmation" {
                            click(&mut h, "Reset");
                        }
                    }
                    "timer-idle" | "timer-complete" => {
                        click(&mut h, "Timer");
                        if case == "timer-complete" {
                            click(&mut h, "1 min");
                            click(&mut h, "Start");
                            clock(&mut h, 60_000_000_000);
                        }
                    }
                    "pomodoro-running" => {
                        click(&mut h, "Pomodoro");
                        click(&mut h, "Start");
                        clock(&mut h, 200_000_000_000);
                    }
                    _ => {}
                }
            }
            // Return to the top to inspect initial viewport and real production
            // chrome; other behavioral tests explicitly reveal lower actions.
            if let Some(first) = h.query_by_role_and_label(
                Role::Button,
                if id == "stopwatch" {
                    "Stopwatch"
                } else if matches!(id, "timezone-converter" | "world-clock") {
                    "Live"
                } else {
                    "Update result"
                },
            ) {
                first.scroll_to_me();
            }
            h.run_steps(4);
            let filename = format!("{profile}-{case}.png");
            h.render()
                .expect("GPU render")
                .save(out.join(&filename))
                .expect("PNG");
            let size = std::fs::metadata(out.join(&filename)).unwrap().len();
            bytes += size;
            assert!(bytes <= 64 * 1024 * 1024, "bounded capture artifacts");
            rows.push(
                serde_json::json!({"file":filename,"profile":profile,"case":case,"bytes":size}),
            );
        }
    }
    assert_eq!(
        rows.len(),
        if selected_case.is_some() {
            1
        } else {
            CASES.len()
        } * if selected_profile.is_some() {
            1
        } else {
            PROFILES.len()
        }
    );
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({
        "status":"rendered_pending_review","captures":rows,"bytes":bytes,"scale":1.25,
        "scope":"Actual production host/component theme, deterministic clocks and synthetic data. No native OS input, clipboard, file dialog or audio acceptance. Every image requires individual visual review."
    })).unwrap()).unwrap();
}

#[test]
fn time_invalid_external_target_keeps_editable_fields_without_default_result_and_recovers() {
    let mut h = time_fixture(390.0, 780.0, true, true);
    h.state_mut().utilities.select("relative-time").unwrap();
    h.state_mut()
        .utilities
        .set_input(
            "not-a-date".into(),
            [
                ("reference".into(), NOW.into()),
                ("zone".into(), "UTC".into()),
            ]
            .into(),
        )
        .unwrap();
    h.run_steps(4);
    assert!(
        h.state().utilities.sessions["relative-time"]
            .output
            .is_none()
    );
    visible_control(&mut h, Role::TextInput, "Date");
    click(&mut h, "Update result");
    finish_time(&mut h, "relative-time");
    let session = &h.state().utilities.sessions["relative-time"];
    assert!(
        session.output.is_none(),
        "invalid external text must not calculate the initialized default target"
    );
    assert!(session.error.is_some());
    assert!(
        h.query_by_role_and_label(Role::Button, "Copy phrase")
            .is_none()
    );
    for (label, value) in [("Date", "2024-01-02"), ("Time", "00:00:00")] {
        visible_control(&mut h, Role::TextInput, label);
        h.get_by_role_and_label(Role::TextInput, label).focus();
        h.run_steps(1);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.run_steps(1);
        h.get_by_role_and_label(Role::TextInput, label)
            .type_text(value);
        h.run_steps(3);
    }
    click(&mut h, "Update result");
    finish_time(&mut h, "relative-time");
    let session = &h.state().utilities.sessions["relative-time"];
    assert!(
        session.error.is_none(),
        "corrected fields: {:?}",
        session.error
    );
    let result: serde_json::Value =
        serde_json::from_str(&session.output.as_ref().unwrap().text).unwrap();
    assert_eq!(result["signedSeconds"], "86400");
    // Frozen next-time-tools/contract.md numeric:auto vocabulary: one future
    // day is "tomorrow"; this expectation is not inferred from app output.
    assert_eq!(result["relative"]["phrase"], "tomorrow");
    visible_control(&mut h, Role::Button, "Copy phrase");
}
