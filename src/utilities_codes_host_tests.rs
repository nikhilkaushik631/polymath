//! Actual host forms; no native save panels or user clipboard changes.
use super::*;

fn code_case(id: &str) -> (&'static str, Parameters) {
    match id {
        "qr-generator" => ("https://example.com", Parameters::new()),
        "wifi-qr" => (
            "Studio WiFi",
            Parameters::from([("password".into(), "synthetic-only".into())]),
        ),
        "vcard-qr" => (
            "Alex",
            Parameters::from([
                ("last_name".into(), "River".into()),
                ("email".into(), "alex@example.com".into()),
            ]),
        ),
        "ean-barcode" => ("400638133393", Parameters::new()),
        "upc-barcode" => ("03600029145", Parameters::new()),
        _ => ("POLYMATH-001", Parameters::new()),
    }
}

fn prepare_code(harness: &mut Harness<'_, Fixture>, id: &str) {
    let (input, parameters) = code_case(id);
    let utilities = &mut harness.state_mut().utilities;
    utilities.select(id).unwrap();
    utilities
        .set_input(input.into(), parameters.clone())
        .unwrap();
    utilities.sessions.get_mut(id).unwrap().output =
        Some(core::run(id, input, &parameters).unwrap());
    harness.run_steps(5);
}

#[test]
fn codes_all_six_forms_expose_image_exports_and_generate_without_raw_json_editor() {
    for (width, height, mobile, dark) in [(1280.0, 820.0, false, false), (390.0, 780.0, true, true)]
    {
        for id in [
            "qr-generator",
            "wifi-qr",
            "vcard-qr",
            "barcode-generator",
            "ean-barcode",
            "upc-barcode",
        ] {
            let mut harness = fixture(width, height, mobile, dark);
            prepare_code(&mut harness, id);
            assert!(
                harness
                    .query_by_role_and_label(Role::MultilineTextInput, "Result")
                    .is_none()
            );
            for label in ["Save PNG", "Save SVG", "Generate code"] {
                visible_control(&mut harness, Role::Button, label);
                assert!(
                    !harness
                        .get_by_role_and_label(Role::Button, label)
                        .accesskit_node()
                        .is_disabled(),
                    "{id}: {label}"
                );
            }
        }
    }
}

#[test]
fn codes_narrow_primary_editor_remains_visible_without_scrolling_after_generation() {
    for id in [
        "qr-generator",
        "wifi-qr",
        "vcard-qr",
        "barcode-generator",
        "ean-barcode",
        "upc-barcode",
    ] {
        for text_mode in [false, true] {
            if text_mode && id != "qr-generator" {
                continue;
            }
            let mut harness = fixture(390.0, 780.0, true, true);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(390.0, 780.0));
            prepare_code(&mut harness, id);
            if text_mode {
                let parameters = Parameters::from([("mode".into(), "Text".into())]);
                harness
                    .state_mut()
                    .utilities
                    .set_input("A local note".into(), parameters.clone())
                    .unwrap();
                harness
                    .state_mut()
                    .utilities
                    .sessions
                    .get_mut(id)
                    .unwrap()
                    .output = Some(core::run(id, "A local note", &parameters).unwrap());
                harness.run_steps(5);
            }
            let session = &harness.state().utilities.sessions[id];
            let label = codes::input_label(core::find(id).unwrap(), &session.parameters);
            let role = if text_mode {
                Role::MultilineTextInput
            } else {
                Role::TextInput
            };
            let rect = harness.get_by_role_and_label(role, label).rect();
            let clip = harness
                .ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::unique(("utility-form-clip", id)))
                })
                .unwrap();
            assert!(
                clip.expand(0.5).contains_rect(rect),
                "{id}/{text_mode}: primary editor {rect:?} must fit form clip {clip:?} without scrolling"
            );
        }
    }
}

#[test]
fn codes_color_picker_is_bounded_and_escape_preserves_the_draft() {
    for (width, height, mobile, dark) in [(1280.0, 820.0, false, false), (390.0, 780.0, true, true)]
    {
        let mut harness = fixture(width, height, mobile, dark);
        harness.ctx.set_zoom_factor(1.25);
        harness.run_steps(1);
        harness.set_size(vec2(width, height));
        prepare_code(&mut harness, "qr-generator");
        for (label, key) in [
            ("Code color", "foreground"),
            ("Background color", "background"),
        ] {
            let before = harness.state().utilities.sessions["qr-generator"]
                .parameters
                .clone();
            harness
                .get_by_role_and_label(Role::TextInput, label)
                .scroll_to_me();
            harness.run_steps(4);
            harness
                .get_by_role_and_label(Role::ColorWell, label)
                .click();
            harness.run_steps(4);
            let popup = harness
                .ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::unique((
                        "utility-code-color-popup",
                        "qr-generator",
                        key,
                    )))
                })
                .expect("visible color picker");
            assert!(
                harness.ctx.content_rect().expand(0.5).contains_rect(popup),
                "{label}: {popup:?}"
            );
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
            assert!(!egui::Popup::is_any_open(&harness.ctx));
            assert_eq!(
                harness.state().utilities.sessions["qr-generator"].parameters,
                before
            );
        }
    }
}

#[test]
fn codes_mode_fields_are_relevant_and_wifi_password_is_masked() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    prepare_code(&mut harness, "wifi-qr");
    assert!(
        harness
            .query_by_role_and_label(Role::PasswordInput, "WiFi password")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Last name")
            .is_none()
    );
    let mut parameters = harness.state().utilities.sessions["wifi-qr"]
        .parameters
        .clone();
    parameters.insert("auth".into(), "Open".into());
    harness
        .state_mut()
        .utilities
        .set_input("Studio WiFi".into(), parameters.clone())
        .unwrap();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::PasswordInput, "WiFi password")
            .is_none()
    );
    assert_eq!(
        harness.state().utilities.sessions["wifi-qr"].parameters["password"],
        "synthetic-only"
    );
    parameters.insert("mode".into(), "Contact".into());
    harness
        .state_mut()
        .utilities
        .set_input("Alex".into(), parameters)
        .unwrap();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "First name")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Last name")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Network name (SSID)")
            .is_none()
    );
    assert!(
        harness.state().utilities.sessions["wifi-qr"]
            .output
            .is_none()
    );
}

#[test]
fn codes_stale_preview_and_exports_disappear_after_content_edit_without_losing_other_drafts() {
    let mut harness = fixture(1280.0, 820.0, false, false);
    prepare_code(&mut harness, "ean-barcode");
    prepare_code(&mut harness, "qr-generator");
    harness
        .state_mut()
        .utilities
        .set_input("https://example.org/new".into(), Parameters::new())
        .unwrap();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Save PNG")
            .is_none()
    );
    assert!(
        harness.state().utilities.sessions["qr-generator"]
            .output
            .is_none()
    );
    assert!(
        harness.state().utilities.sessions["ean-barcode"]
            .output
            .is_some()
    );
    assert!(harness.state().utilities.sessions["qr-generator"].unsaved);
}

#[test]
fn codes_qr_content_modes_use_correct_labels_and_only_relevant_fields() {
    for (mode, input, label, extra) in [
        ("Link", "https://example.com", "Website address", None),
        ("Text", "A local note", "Text to encode", None),
        (
            "WiFi",
            "Studio WiFi",
            "Network name (SSID)",
            Some("WiFi security"),
        ),
        (
            "Email",
            "alex@example.com",
            "Recipient email",
            Some("Email subject"),
        ),
        ("Phone", "+12025550100", "Phone number", None),
        ("SMS", "+12025550100", "Phone number", Some("Message")),
        ("Contact", "Alex", "First name", Some("Last name")),
        (
            "Location",
            "17.4",
            "Latitude",
            Some("Longitude (−180 to 180)"),
        ),
    ] {
        let mut harness = fixture(1280.0, 900.0, false, false);
        harness
            .state_mut()
            .utilities
            .select("qr-generator")
            .unwrap();
        harness
            .state_mut()
            .utilities
            .set_input(
                input.into(),
                Parameters::from([("mode".into(), mode.into())]),
            )
            .unwrap();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(
                    if mode == "Text" {
                        Role::MultilineTextInput
                    } else {
                        Role::TextInput
                    },
                    label
                )
                .is_some(),
            "{mode}"
        );
        if let Some(extra) = extra {
            assert!(harness.query_by_label(extra).is_some(), "{mode}: {extra}");
        }
        assert_eq!(
            harness
                .query_by_role_and_label(Role::PasswordInput, "WiFi password")
                .is_some(),
            mode == "WiFi"
        );
    }
}

#[test]
#[ignore = "Bounded GPU captures of six actual native code forms; requires visual review"]
fn codes_capture_six_tools_desktop_light_and_narrow_dark() {
    use image::ImageEncoder;
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_CODES_CAPTURE_DIR").expect("new capture directory"),
    );
    std::fs::create_dir(&out).expect("capture directory must be new");
    let started = Instant::now();
    let mut images = Vec::new();
    let mut total = 0;
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ] {
        let mut harness = fixture(width, height, mobile, dark);
        harness.ctx.set_zoom_factor(1.25);
        harness.run_steps(1);
        harness.set_size(vec2(width, height));
        harness.set_render_cursor(false);
        let mut cases: Vec<(String, String, Parameters)> = [
            "qr-generator",
            "wifi-qr",
            "vcard-qr",
            "barcode-generator",
            "ean-barcode",
            "upc-barcode",
        ]
        .into_iter()
        .map(|id| {
            let (input, parameters) = code_case(id);
            (id.into(), input.into(), parameters)
        })
        .collect();
        for (mode, input) in [
            ("Link", "https://example.com"),
            ("Text", "A local note"),
            ("WiFi", "Studio WiFi"),
            ("Email", "alex@example.com"),
            ("Phone", "+12025550100"),
            ("SMS", "+12025550100"),
            ("Contact", "Alex"),
            ("Location", "17.4"),
        ] {
            cases.push((
                format!("qr-mode-{mode}"),
                input.into(),
                Parameters::from([
                    ("mode".into(), mode.into()),
                    ("password".into(), "synthetic-only".into()),
                    ("longitude".into(), "78.4".into()),
                ]),
            ));
        }
        for (name, input, parameters) in cases {
            let id = if name.starts_with("qr-mode-") {
                "qr-generator"
            } else {
                name.as_str()
            };
            harness.state_mut().utilities = Utilities::default();
            harness.ctx.memory_mut(|memory| memory.data.clear());
            let utilities = &mut harness.state_mut().utilities;
            utilities.select(id).unwrap();
            utilities
                .set_input(input.clone(), parameters.clone())
                .unwrap();
            utilities.sessions.get_mut(id).unwrap().output =
                Some(core::run(id, &input, &parameters).unwrap());
            harness.run_steps(5);
            let image = harness.render().expect("GPU render");
            let mut png = Vec::new();
            image::codecs::png::PngEncoder::new(&mut png)
                .write_image(
                    image.as_raw(),
                    image.width(),
                    image.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .unwrap();
            total += png.len();
            assert!(total < 32 * 1024 * 1024 && started.elapsed() < Duration::from_secs(120));
            let file = format!("{name}-{profile}.png");
            std::fs::write(out.join(&file), png).unwrap();
            images.push(serde_json::json!({"tool":id,"profile":profile,"file":file}));
        }
    }
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","scope":"Actual host code tool forms at125%; synthetic inputs; no native OS input, save panels or phone scanner acceptance","captures":images,"bytes":total})).unwrap()).unwrap();
}
