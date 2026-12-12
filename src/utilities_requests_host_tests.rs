//! Production chrome checks; no native input, network, clipboard or file panels.
use super::*;

const IDS: [&str; 2] = ["http-client", "curl-converter"];

pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    h.run_steps(3);
    if id == "curl-converter" {
        visible_control(h, Role::MultilineTextInput, "cURL command");
        visible_control(h, Role::Button, "Apply import");
    } else {
        visible_control(h, Role::Button, "Import cURL");
    }
    assert!(
        h.query_by_role_and_label(Role::MultilineTextInput, "Input")
            .is_none()
    );
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_job(h);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session.output.as_ref().expect("offline API result");
    super::all_forms::check_fixture_result(id, case, &h.state().utilities.inspect(), &output.text);
    let native = h.state().utilities.request_service.test_state().unwrap();
    assert!(
        native.response.is_none() && native.sending.is_none(),
        "Data-only API must not send or manufacture a native response"
    );
}

#[test]
fn request_forms_keep_offline_catalogue_execution_separate_from_native_send() {
    let catalogue: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/testing/utilities-request-workspaces.json"
    ))
    .unwrap();
    for (width, height, mobile, dark) in [(1280.0, 820.0, false, false), (390.0, 780.0, true, true)]
    {
        for id in IDS {
            let case = catalogue["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["id"] == id)
                .unwrap();
            let mut h = fixture(width, height, mobile, dark);
            h.state_mut().utilities.select(id).unwrap();
            h.state_mut()
                .utilities
                .set_input(
                    case["input"].as_str().unwrap().into(),
                    serde_json::from_value(case["parameters"].clone()).unwrap(),
                )
                .unwrap();
            exercise_form(&mut h, id, case);
        }
    }
}

#[test]
fn native_request_forms_import_and_retain_drafts_across_routes_in_four_profiles() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        let mut h = fixture(width, height, mobile, dark);
        crate::ui_kit::apply_app_theme(&h.ctx, dark);
        h.ctx.set_zoom_factor(1.25);
        h.set_size(vec2(width, height));
        h.state_mut().utilities.select("http-client").unwrap();
        h.run_steps(3);
        let send = visible_control(&mut h, Role::Button, "Send request");
        if mobile {
            assert!(send.height() >= 44.0, "narrow input target size");
        } else {
            assert!(send.height() <= 40.0, "desktop keeps compact controls");
            let headers = h.get_by_label("Headers").rect();
            let response = h.get_by_label("Response").rect();
            assert!(
                response.left() > headers.right(),
                "desktop response beside request"
            );
            assert!(
                (response.top() - headers.top()).abs() <= 4.0,
                "desktop request and response share a row"
            );
        }
        visible_control(&mut h, Role::Button, "Import cURL");
        h.get_by_role_and_label(Role::Button, "Import cURL").click();
        h.run_steps(3);
        visible_control(&mut h, Role::MultilineTextInput, "cURL command");
        h.get_by_role_and_label(Role::MultilineTextInput, "cURL command")
            .focus();
        h.run_steps(1);
        h.get_by_role_and_label(Role::MultilineTextInput, "cURL command")
            .type_text("curl --url https://example.invalid/keep -H 'X-Test: native'");
        h.run_steps(3);
        assert_eq!(
            h.state()
                .utilities
                .request_service
                .test_state()
                .unwrap()
                .import_text,
            "curl --url https://example.invalid/keep -H 'X-Test: native'"
        );
        visible_control(&mut h, Role::Button, "Apply import");
        h.get_by_role_and_label(Role::Button, "Apply import")
            .click();
        finish_job(&mut h);
        let native = h.state().utilities.request_service.test_state().unwrap();
        assert_eq!(native.request.url, "https://example.invalid/keep");
        assert_eq!(native.request.headers[0].name, "X-Test");
        assert_eq!(native.request.headers[0].value, "native");
        assert!(native.response.is_none() && native.sending.is_none());
        h.state_mut().utilities.select("curl-converter").unwrap();
        finish_job(&mut h);
        assert!(
            h.query_by_role_and_label(Role::Button, "Send request")
                .is_none()
        );
        visible_control(&mut h, Role::Button, "Copy code");
        let native = h.state().utilities.request_service.test_state().unwrap();
        assert_eq!(native.request.url, "https://example.invalid/keep");
        assert!(
            native
                .code
                .as_ref()
                .unwrap()
                .text
                .contains("https://example.invalid/keep")
        );
        let inspected = h.state().utilities.inspect().to_string();
        assert!(
            !inspected.contains("example.invalid/keep") && !inspected.contains("X-Test"),
            "Native inspection must not expose request payload"
        );
        h.state_mut().utilities.select("http-client").unwrap();
        h.run_steps(3);
        assert_eq!(
            h.state()
                .utilities
                .request_service
                .test_state()
                .unwrap()
                .request
                .url,
            "https://example.invalid/keep"
        );
    }
}

#[test]
fn native_request_shortcuts_do_not_run_hidden_automation_input() {
    for id in IDS {
        let mut h = fixture(960.0, 760.0, false, false);
        h.state_mut().utilities.select(id).unwrap();
        h.state_mut()
            .utilities
            .set_input(core::find(id).unwrap().input_hint.into(), Parameters::new())
            .unwrap();
        finish_job(&mut h);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Enter);
        h.run_steps(4);
        assert!(h.state().utilities.job.is_none());
        assert!(h.state().utilities.sessions[id].output.is_none());
        let native = h.state().utilities.request_service.test_state().unwrap();
        assert!(native.response.is_none() && native.sending.is_none());
    }
}

#[test]
#[ignore = "Explicit production Utilities GPU capture; no desktop input or network"]
fn capture_native_request_host_forms() {
    let output = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_REQUEST_HOST_CAPTURE_DIR")
            .expect("explicit new output directory"),
    );
    assert!(output.is_absolute());
    std::fs::create_dir(&output).expect("fresh evidence directory");
    let mut images = Vec::new();
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ] {
        let mut h = fixture(width, height, mobile, dark);
        crate::ui_kit::apply_app_theme(&h.ctx, dark);
        h.ctx.set_zoom_factor(1.25);
        h.set_size(vec2(width, height));
        h.set_render_cursor(false);
        for id in IDS {
            h.state_mut().utilities.select(id).unwrap();
            finish_job(&mut h);
            let name = format!("{profile}-{id}.png");
            h.render().unwrap().save(output.join(&name)).unwrap();
            images.push(serde_json::json!({"path":name,"tool":id,"profile":profile}));
        }
    }
    std::fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "status":"rendered-pending-review","scale":1.25,"images":images,
            "scope":"Production Utilities chrome and default request forms; synthetic example URL, no network, clipboard, native input or export"
        })).unwrap(),
    ).unwrap();
}

#[test]
fn repeated_offline_http_converter_http_runs_remain_idle_after_reset_and_repaint() {
    let catalogue: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/testing/utilities-request-workspaces.json"
    ))
    .unwrap();
    let cases = &catalogue["cases"].as_array().unwrap()[..3];
    assert_eq!(
        cases
            .iter()
            .map(|case| case["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["http-client", "curl-converter", "http-client"]
    );
    let mut h = fixture(1280.0, 820.0, false, false);
    for _ in 0..2 {
        for case in cases {
            // The control endpoint applies this guard BEFORE selecting the next
            // route. Keep it here to reproduce the signed sequential-run failure.
            assert!(
                !h.state().utilities.is_busy(),
                "Next guarded API run would be rejected"
            );
            let id = case["id"].as_str().unwrap();
            h.state_mut().utilities.select(id).unwrap();
            h.state_mut()
                .utilities
                .set_input(
                    case["input"].as_str().unwrap().into(),
                    serde_json::from_value(case["parameters"].clone()).unwrap(),
                )
                .unwrap();
            let ctx = h.ctx.clone();
            h.state_mut().utilities.start(&ctx);
            finish_job(&mut h);
            let output = h.state().utilities.sessions[id].output.as_ref().unwrap();
            super::all_forms::check_fixture_result(
                id,
                case,
                &h.state().utilities.inspect(),
                &output.text,
            );
            let native = h.state().utilities.request_service.test_state().unwrap();
            assert!(native.sending.is_none() && native.response.is_none());
            assert_eq!(
                native.request.url, "https://example.invalid/",
                "Pure API execution must not edit or send the native draft"
            );
            h.state_mut().utilities.reset(id).unwrap();
            assert!(!h.state().utilities.is_busy(), "Reset returns idle");
            for _ in 0..8 {
                h.run_steps(1);
                assert!(
                    !h.state().utilities.is_busy(),
                    "Repaint after reset must not launch background template generation"
                );
            }
        }
    }
}
