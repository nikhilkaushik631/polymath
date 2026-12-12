//! Combined app dispatch and repaint regression. No native input or file picker.
use super::*;

pub(super) fn exercise_form(h: &mut Harness<'_, Fixture>, id: &str, case: &serde_json::Value) {
    // Start before the first paint, as the API does. Native preview must stay idle.
    let ctx = h.ctx.clone();
    h.state_mut().utilities.start(&ctx);
    finish_job(h);
    let session = &h.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    let output = session.output.as_ref().expect("real preview API output");
    super::all_forms::check_fixture_result(id, case, &h.state().utilities.inspect(), &output.text);
    let native = h.state().utilities.asset_service.inspect(id).unwrap();
    assert_eq!(native["automation"], true);
    assert_eq!(native["busy"], false);
    assert!(
        native["result"].is_null(),
        "API must not manufacture native preview authority"
    );
    h.run_steps(4);
    assert!(
        !h.state().utilities.is_busy(),
        "repaint must not restart native rendering"
    );
    assert!(
        h.query_by_role_and_label(Role::MultilineTextInput, "Input")
            .is_none()
    );
}

#[test]
fn asset_api_run_reset_and_repaint_keep_native_rendering_idle() {
    let catalogue: serde_json::Value = serde_json::from_str(include_str!(
        "../crates/local-tools/tests/fixtures/asset_workspaces.json"
    ))
    .unwrap();
    for (width, height, mobile, dark) in [(960.0, 760.0, false, false), (360.0, 640.0, true, true)]
    {
        let mut h = fixture(width, height, mobile, dark);
        for id in [
            "css-noise-generator",
            "noise-texture-generator",
            "placeholder-image",
        ] {
            let case = catalogue["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == id)
                .unwrap();
            h.state_mut().utilities.select(id).unwrap();
            h.state_mut()
                .utilities
                .set_input(
                    case["input"].as_str().unwrap().into(),
                    core::Parameters::new(),
                )
                .unwrap();
            exercise_form(&mut h, id, case);
            h.state_mut().utilities.reset(id).unwrap();
            h.run_steps(4);
            assert!(!h.state().utilities.is_busy());
            assert_eq!(
                h.state().utilities.asset_service.inspect(id).unwrap()["automation"],
                true
            );
        }
    }
}
