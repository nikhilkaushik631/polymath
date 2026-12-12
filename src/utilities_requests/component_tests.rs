//! Synthetic component/state checks only. No network, native clipboard or file dialogs.
use super::{model::*, workspace};
use egui::{Color32, FontId, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use polymath_request_tools as request_core;
use std::sync::Arc;

fn response(bytes: &[u8]) -> Response {
    Response {
        status: 200,
        status_text: "OK".into(),
        elapsed_ms: 12,
        mime: "application/json".into(),
        headers: vec![
            ResponseHeader {
                name: "Content-Type".into(),
                value: Arc::from(b"application/json".as_slice()),
            },
            ResponseHeader {
                name: "Set-Cookie".into(),
                value: Arc::from(b"a=1".as_slice()),
            },
            ResponseHeader {
                name: "Set-Cookie".into(),
                value: Arc::from(b"b=2".as_slice()),
            },
        ],
        body: Arc::from(bytes),
        preview: BodyPreview::prepare(bytes),
        encoded_bytes: u64::try_from(bytes.len()).unwrap(),
        received_bytes_total: u64::try_from(bytes.len()).unwrap(),
        decoded_bytes: u64::try_from(bytes.len()).unwrap(),
        redirects_followed: 0,
        content_encoding: "identity".into(),
        notes: vec![],
    }
}
fn sent(s: &mut State) -> Ticket {
    match s.begin_send().unwrap() {
        Intent::Send { ticket, .. } => ticket,
        _ => panic!("expected Send intent"),
    }
}
fn generated(s: &mut State) -> Ticket {
    match s.begin_generate().unwrap() {
        Intent::Generate { ticket, .. } => ticket,
        _ => panic!("expected Generate intent"),
    }
}
fn imported(s: &mut State) -> Ticket {
    match s.begin_import().unwrap() {
        Intent::Import { ticket, .. } => ticket,
        _ => panic!("expected Import intent"),
    }
}
fn code() -> Code {
    Code {
        text: "curl --url 'https://example.test/'\n".into(),
        extension: "sh".into(),
        target: "curl".into(),
        notes: vec!["Generated code is never executed.".into()],
    }
}

#[test]
fn cancel_and_revised_request_never_publish_late_response() {
    let mut s = State::new(9, Route::Http);
    let old = sent(&mut s);
    assert!(matches!(s.cancel_send(),Some(Intent::Cancel(t)) if t==old));
    assert!(s.accept_response(old, Ok(response(b"late"))));
    assert!(s.response.is_none());
    let stale = sent(&mut s);
    s.request.url = "https://example.test/changed".into();
    s.changed();
    assert!(!s.accept_response(stale, Ok(response(b"stale"))));
    assert!(s.sending.is_none());
    let current = sent(&mut s);
    assert!(!s.accept_response(stale, Err("late error".into())));
    assert_eq!(s.sending, Some(current));
    assert!(s.accept_response(current, Ok(response(b"current"))));
    assert!(s.response_current());
    assert_eq!(&*s.response.unwrap().body, b"current");
}
#[test]
fn import_apply_cancel_and_failure_preserve_exact_draft_until_success() {
    let mut s = State::new(4, Route::Converter);
    let original = s.request.url.clone();
    s.import_text = "synthetic invalid command".into();
    let t = imported(&mut s);
    assert!(s.accept_import(t, Err("Missing URL.".into())));
    assert!(s.import_open);
    assert_eq!(s.request.url, original);
    let t = imported(&mut s);
    s.cancel_import();
    assert!(!s.accept_import(t, Ok(request_core::Request::default())));
    assert_eq!(s.request.url, original);
    s.import_open = true;
    s.import_text = "curl --data-raw 'a=1' https://example.test/".into();
    let t = imported(&mut s);
    let parsed = request_core::parse_curl(&s.import_text).unwrap();
    assert!(s.accept_import(t, Ok(parsed)));
    assert_eq!(s.request.method, "POST");
    assert_eq!(s.body_text, "a=1");
    assert!(!s.import_open);
}
#[test]
fn body_mode_switch_preserves_text_and_explicit_empty_is_not_none() {
    let mut s = State::new(1, Route::Http);
    s.request.method = "POST".into();
    s.request.body.mode = "json".into();
    s.body_text = "{\"n\":9007199254740993}\r\n".into();
    s.sync_body();
    assert_eq!(
        request_core::model::body_bytes(&s.request).unwrap(),
        s.body_text.as_bytes()
    );
    s.request.body.mode = "none".into();
    s.sync_body();
    assert!(s.request.body.base64.is_empty());
    assert!(!s.body_text.is_empty());
    s.request.body.mode = "text".into();
    s.sync_body();
    assert_eq!(
        request_core::model::body_bytes(&s.request).unwrap(),
        s.body_text.as_bytes()
    );
    s.body_text.clear();
    s.request.method = "GET".into();
    assert!(s.begin_send().is_none());
    assert!(s.error.as_deref().unwrap().contains("GET"));
}
#[test]
fn generation_target_change_rejects_old_result_and_navigation_retains_draft() {
    let mut s = State::new(1, Route::Http);
    let t = generated(&mut s);
    s.target = "python".into();
    assert!(s.accept_code(t, Ok(code())));
    assert!(!s.code_current());
    s.body_text = "retained draft".into();
    s.select_route(Route::Converter);
    assert_eq!(s.body_text, "retained draft");
    s.select_route(Route::Http);
    assert!(s.sending.is_none());
    assert_eq!(s.body_text, "retained draft");
}
#[test]
fn bounded_preview_keeps_unicode_boundary_and_authoritative_bytes() {
    let text = format!("{}é\r\n", "x".repeat(PREVIEW_BYTES - 1));
    assert_eq!(preview(&text).len(), PREVIEW_BYTES - 1);
    assert!(text.ends_with("é\r\n"));
    let mut s = State::new(1, Route::Http);
    let t = sent(&mut s);
    assert!(s.accept_response(t, Ok(response(text.as_bytes()))));
    assert_eq!(&*s.response.as_ref().unwrap().body, text.as_bytes());
    s.changed();
    assert!(!s.response_current());
}
#[test]
fn response_bound_rejection_is_not_a_successful_truncated_result() {
    let mut s = State::new(1, Route::Http);
    s.receive_mib = 1;
    let t = sent(&mut s);
    assert!(s.accept_response(t, Ok(response(&vec![0; 1024 * 1024 + 1]))));
    assert!(s.response.is_none());
    assert!(!s.response_current());
    assert!(s.error.is_some());
}

#[test]
fn non_utf8_headers_keep_exact_bytes_and_metadata_mismatches_reject() {
    let mut value = response(b"abc");
    value.headers.push(ResponseHeader {
        name: "X-Raw".into(),
        value: Arc::from([0x66, 0x80, 0xff].as_slice()),
    });
    assert!(value.text_headers().is_none());
    assert_eq!(&*value.headers[3].value, &[0x66, 0x80, 0xff]);
    let mut s = State::new(1, Route::Http);
    let t = sent(&mut s);
    assert!(s.accept_response(t, Ok(value)));
    assert!(s.response_current());
    for kind in 0..4 {
        let t = sent(&mut s);
        let mut value = response(b"abc");
        match kind {
            0 => value.decoded_bytes = u64::MAX,
            1 => value.decoded_bytes = 2,
            2 => value.encoded_bytes = 4,
            _ => value.received_bytes_total = u64::MAX,
        }
        assert!(s.accept_response(t, Ok(value)));
        assert!(s.response.is_none());
        assert!(!s.response_current());
    }
    assert_eq!(
        response(b"").text_headers().unwrap(),
        "Content-Type: application/json\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\n"
    );
}

#[test]
fn binary_header_has_explicit_base64_copy_without_replacement_characters() {
    for dark in [false, true] {
        let mut s = State::new(1, Route::Http);
        let t = sent(&mut s);
        let mut r = response(b"abc");
        r.headers = vec![ResponseHeader {
            name: "X-Raw".into(),
            value: Arc::from([0x66, 0x80, 0xff].as_slice()),
        }];
        s.accept_response(t, Ok(r));
        s.response_tab = ResponseTab::Headers;
        let mut h = fixture(s, Route::Http, true, dark);
        assert!(
            h.get_by_role_and_label(Role::Button, "Copy headers")
                .accesskit_node()
                .is_disabled()
        );
        click(&mut h, "Copy value 1 as Base64");
        assert!(
            h.state()
                .intents
                .iter()
                .any(|i| matches!(i,Intent::Copy(v) if v=="ZoD/"))
        );
        assert!(
            !h.state()
                .intents
                .iter()
                .any(|i| matches!(i,Intent::Copy(v) if v.contains('\u{fffd}')))
        );
    }
}
fn theme(dark: bool) -> workspace::Theme {
    workspace::Theme {
        surface: Color32::from_gray(if dark { 35 } else { 255 }),
        ink: Color32::from_gray(if dark { 240 } else { 25 }),
        muted: Color32::from_gray(if dark { 172 } else { 102 }),
        outline: Color32::from_gray(if dark { 140 } else { 128 }),
        accent: if dark {
            Color32::from_rgb(140, 204, 210)
        } else {
            Color32::from_rgb(53, 104, 112)
        },
        on_accent: if dark { Color32::BLACK } else { Color32::WHITE },
        error: if dark {
            Color32::from_rgb(255, 155, 150)
        } else {
            Color32::from_rgb(160, 25, 35)
        },
        body: FontId::proportional(13.5),
        heading: FontId::proportional(16.0),
        mono: FontId::monospace(12.0),
    }
}
fn fonts(ctx: &egui::Context) {
    let mut definitions = egui::FontDefinitions::default();
    definitions.font_data.insert(
        "request-ui-inter".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../reader/assets/fonts/Inter-Regular.ttf"
        ))
        .into(),
    );
    definitions
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "request-ui-inter".into());
    ctx.set_fonts(definitions);
}
struct Fixture {
    state: State,
    route: Route,
    narrow: bool,
    dark: bool,
    intents: Vec<Intent>,
}
fn fixture(state: State, route: Route, narrow: bool, dark: bool) -> Harness<'static, Fixture> {
    let width = if narrow { 390.0 } else { 1280.0 };
    let mut h = Harness::builder()
        .with_size(vec2(width, 820.0))
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .with_context_setup(fonts)
        .build_ui_state(
            |ui, f: &mut Fixture| {
                // Paint the complete isolated viewport, including unused space.
                // Production chrome supplies its own canvas.
                ui.painter().rect_filled(
                    ui.max_rect(),
                    0.0,
                    Color32::from_gray(if f.dark { 22 } else { 250 }),
                );
                ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
                ui.heading(if f.route == Route::Http {
                    "HTTP Client"
                } else {
                    "cURL Converter"
                });
                let frame = workspace::Frame {
                    route: f.route,
                    narrow: f.narrow,
                    exports_busy: false,
                    allow_url_shortcut: false,
                };
                let intents = egui::ScrollArea::vertical()
                    .id_salt("request-workspace-outer")
                    .show(ui, |ui| {
                        workspace::show(ui, &mut f.state, &theme(f.dark), &frame)
                    })
                    .inner;
                f.intents.extend(intents);
            },
            Fixture {
                state,
                route,
                narrow,
                dark,
                intents: vec![],
            },
        );
    h.ctx.set_zoom_factor(1.25);
    h.run_steps(1);
    h.set_size(vec2(width, 820.0));
    h.run_steps(4);
    h
}
fn click(h: &mut Harness<'_, Fixture>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).scroll_to_me();
    h.run_steps(4);
    let node = h.get_by_role_and_label(Role::Button, label);
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(node.rect()),
        "{label} clipped: {:?}",
        node.rect()
    );
    node.click();
    h.run_steps(3);
}
#[test]
fn converter_has_no_send_and_import_cancel_does_not_modify_draft() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(
                State::new(1, Route::Converter),
                Route::Converter,
                narrow,
                dark,
            );
            assert!(
                h.query_by_role_and_label(Role::Button, "Send request")
                    .is_none()
            );
            click(&mut h, "Cancel import");
            assert!(!h.state().state.import_open);
            assert!(
                !h.state()
                    .intents
                    .iter()
                    .any(|i| matches!(i, Intent::Send { .. }))
            );
        }
    }
}
#[test]
fn http_send_converter_navigation_cancel_rejects_late_success_without_restart() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(State::new(1, Route::Http), Route::Http, narrow, dark);
            click(&mut h, "Send request");
            let first = h.state().state.sending.unwrap();
            let url = h.state().state.request.url.clone();
            // The host dispatches route selection to the retained family State.
            h.state_mut().state.select_route(Route::Converter);
            h.state_mut().route = Route::Converter;
            h.run_steps(4);
            assert_eq!(h.state().state.sending, Some(first));
            assert_eq!(h.state().state.request.url, url);
            assert!(
                h.query_by_role_and_label(Role::Button, "Send request")
                    .is_none()
            );
            assert_eq!(
                h.state()
                    .intents
                    .iter()
                    .filter(|i| matches!(i, Intent::Send { .. }))
                    .count(),
                1
            );
            click(&mut h, "Cancel request");
            assert!(
                h.state()
                    .intents
                    .iter()
                    .any(|i| matches!(i,Intent::Cancel(t) if *t==first))
            );
            assert!(
                h.state_mut()
                    .state
                    .accept_response(first, Ok(response(b"late success")))
            );
            assert!(h.state().state.response.is_none());
            assert!(!h.state().state.response_current());
            h.state_mut().state.select_route(Route::Http);
            h.state_mut().route = Route::Http;
            h.run_steps(4);
            assert_eq!(
                h.state()
                    .intents
                    .iter()
                    .filter(|i| matches!(i, Intent::Send { .. }))
                    .count(),
                1
            );
            click(&mut h, "Send request");
            let newer = h.state().state.sending.unwrap();
            assert!(
                !h.state_mut()
                    .state
                    .accept_response(first, Ok(response(b"duplicate stale reply")))
            );
            assert_eq!(h.state().state.sending, Some(newer));
        }
    }
}
#[test]
fn actual_send_cancel_and_binary_export_controls_fit_four_profiles() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(State::new(1, Route::Http), Route::Http, narrow, dark);
            click(&mut h, "Send request");
            let t = h.state().state.sending.unwrap();
            click(&mut h, "Cancel request");
            assert!(h.state().state.cancelling);
            h.state_mut()
                .state
                .accept_response(t, Err("cancelled".into()));
            let t = sent(&mut h.state_mut().state);
            h.state_mut()
                .state
                .accept_response(t, Ok(response(&[0, 255, 1])));
            h.run_steps(3);
            click(&mut h, "Copy Base64");
            assert!(h.state().intents.iter().any(
                |i| matches!(i,Intent::CopyBytes{bytes,base64:true} if bytes.as_ref()==[0,255,1])
            ));
            click(&mut h, "Save raw body");
            assert!(
                h.state()
                    .intents
                    .iter()
                    .any(|i| matches!(i,Intent::Save{bytes,..} if bytes.as_ref()==[0,255,1]))
            );
        }
    }
}
#[test]
fn duplicate_header_rows_and_all_body_modes_have_reachable_controls() {
    for dark in [false, true] {
        let mut h = fixture(State::new(1, Route::Http), Route::Http, true, dark);
        click(&mut h, "Add header");
        assert_eq!(h.state().state.request.headers.len(), 2);
        click(&mut h, "JSON");
        click(&mut h, "Text");
        click(&mut h, "Form");
        click(&mut h, "None");
        assert_eq!(h.state().state.request.body.mode, "none");
    }
}

#[test]
fn editor_outline_stays_inside_input_and_short_body_remains_visible_after_reveal() {
    for dark in [false, true] {
        let mut s = State::new(1, Route::Converter);
        s.import_text = "curl https://example.test/".into();
        let h = fixture(s, Route::Converter, true, dark);
        let (_, _, outline) = h.ctx.data(|d| {
            d.get_temp::<(egui::Rect, egui::Rect, egui::Rect)>(egui::Id::unique((
                "request-editor-geometry",
                "curl-import",
            )))
            .unwrap()
        });
        let apply = h.get_by_role_and_label(Role::Button, "Apply import").rect();
        assert!(
            outline.bottom() <= apply.top(),
            "editor outline overlaps Apply import"
        );
        let mut s = State::new(2, Route::Http);
        s.request.method = "POST".into();
        s.request.body.mode = "json".into();
        s.body_text = "{\"count\":9007199254740993}\r\n".into();
        let mut h = fixture(s, Route::Http, true, dark);
        h.get_by_label("Body content").scroll_to_me();
        h.run_steps(5);
        let (content, clip, outline) = h.ctx.data(|d| {
            d.get_temp::<(egui::Rect, egui::Rect, egui::Rect)>(egui::Id::unique((
                "request-editor-geometry",
                "request-body",
            )))
            .unwrap()
        });
        assert!(
            clip.expand(0.5).contains_rect(content),
            "short body hidden after reveal: content={content:?}, clip={clip:?}"
        );
        assert!(content.expand(0.5).contains_rect(outline));
        assert_eq!(
            h.state().state.body_text,
            "{\"count\":9007199254740993}\r\n"
        );
    }
}

#[test]
#[ignore = "GPU captures only; parent owns the single compiler and bounded artifact budget"]
fn capture_request_workspace_states() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_REQUEST_CAPTURE_DIR").expect("explicit output directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir_all(&out).unwrap();
    let cases = [
        "http-initial",
        "converter-import",
        "converter-running",
        "import-error",
        "json-body",
        "form-body",
        "response",
        "response-headers",
        "binary-headers",
        "transfer-details",
        "binary-response",
        "network-error",
        "sending",
        "cancelling",
        "stale-response",
        "limits",
        "code-curl",
        "code-fetch",
        "code-axios",
        "code-httpie",
        "code-python",
        "code-node",
        "code-go",
        "code-php",
    ];
    let selected = std::env::var("POLYMATH_REQUEST_CAPTURE_CASE").ok();
    if let Some(value) = &selected {
        assert!(cases.contains(&value.as_str()), "unknown capture case");
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
    let mut receipt = Vec::new();
    let mut total = 0u64;
    for (profile, narrow, dark) in [
        ("desktop-light", false, false),
        ("desktop-dark", false, true),
        ("narrow-light", true, false),
        ("narrow-dark", true, true),
    ] {
        for case in cases {
            if selected.as_deref().is_some_and(|s| s != case) {
                continue;
            }
            assert!(std::time::Instant::now() < deadline);
            let route = if case == "converter-import"
                || case == "converter-running"
                || case == "import-error"
                || case.starts_with("code-")
            {
                Route::Converter
            } else {
                Route::Http
            };
            let mut s = State::new(1, route);
            match case {
                "converter-import" => {
                    s.import_text =
                        "curl --json '{\"count\":9007199254740993}' https://example.test/items"
                            .into()
                }
                "import-error" => {
                    s.import_text = "curl -k https://example.test/".into();
                    let t = imported(&mut s);
                    s.accept_import(t,Err("Insecure TLS is unsupported. Certificate verification remains enabled.".into()));
                }
                "json-body" | "form-body" => {
                    s.request.method = "POST".into();
                    s.request.body.mode = if case == "json-body" { "json" } else { "form" }.into();
                    s.body_text = if case == "json-body" {
                        "{\"count\":9007199254740993,\"message\":\"Hello\"}\r\n"
                    } else {
                        "name=Ada&role=admin"
                    }
                    .into();
                    s.sync_body();
                }
                "response" | "response-headers" | "binary-response" | "stale-response"
                | "binary-headers" | "transfer-details" => {
                    let t = sent(&mut s);
                    s.accept_response(
                        t,
                        Ok(response(if case == "binary-response" {
                            &[0, 255, 1, 127]
                        } else {
                            b"{\"count\":9007199254740993}\r\n"
                        })),
                    );
                    if case == "stale-response" {
                        s.request.url = "https://example.test/new".into();
                        s.changed();
                    }
                    if case == "binary-headers" {
                        s.response.as_mut().unwrap().headers = vec![ResponseHeader {
                            name: "X-Raw".into(),
                            value: Arc::from([0x66, 0x80, 0xff].as_slice()),
                        }];
                    }
                    if case == "response-headers" || case == "binary-headers" {
                        s.response_tab = ResponseTab::Headers;
                    }
                }
                "network-error" => {
                    let t = sent(&mut s);
                    s.accept_response(
                        t,
                        Err("Connection failed. No response was published.".into()),
                    );
                }
                "sending" | "cancelling" | "converter-running" => {
                    sent(&mut s);
                    if case == "cancelling" {
                        s.cancel_send();
                    }
                }
                _ => {}
            }
            if let Some(target) = case.strip_prefix("code-") {
                s.import_open = false;
                s.target = target.into();
                s.request.method = "POST".into();
                s.request.body.mode = "json".into();
                s.body_text = "{\"count\":9007199254740993}\r\n".into();
                let t = generated(&mut s);
                let target = match target {
                    "curl" => request_core::Target::Curl,
                    "fetch" => request_core::Target::Fetch,
                    "axios" => request_core::Target::Axios,
                    "httpie" => request_core::Target::Httpie,
                    "python" => request_core::Target::Python,
                    "node" => request_core::Target::Node,
                    "go" => request_core::Target::Go,
                    "php" => request_core::Target::Php,
                    _ => unreachable!(),
                };
                let result = request_core::generate(&s.request, target).unwrap();
                s.accept_code(
                    t,
                    Ok(Code {
                        text: result.text,
                        extension: result.language,
                        target: s.target.clone(),
                        notes: result.notes,
                    }),
                );
            }
            let mut h = fixture(s, route, narrow, dark);
            h.set_render_cursor(false);
            if case == "limits" {
                h.get_by_role_and_label(Role::DisclosureTriangle, "Request limits & redirects")
                    .scroll_to_me();
                h.run_steps(3);
                h.get_by_role_and_label(Role::DisclosureTriangle, "Request limits & redirects")
                    .click();
                h.run_steps(3);
                h.get_by_role_and_label(Role::SpinButton, "Receive budget (MiB)")
                    .scroll_to_me();
                h.run_steps(4);
            }
            if case == "transfer-details" {
                h.get_by_role_and_label(Role::DisclosureTriangle, "Transfer details")
                    .scroll_to_me();
                h.run_steps(3);
                h.get_by_role_and_label(Role::DisclosureTriangle, "Transfer details")
                    .click();
                h.run_steps(3);
                h.get_by_label(
                    "Header names are normalized; status text is the standard status label.",
                )
                .scroll_to_me();
                h.run_steps(4);
            }
            let anchor = if case.starts_with("code-") {
                Some("Copy code")
            } else {
                match case {
                    "response" | "stale-response" => Some("Copy body"),
                    "response-headers" => Some("Copy headers"),
                    "binary-response" => Some("Copy Base64"),
                    "binary-headers" => Some("Copy value 1 as Base64"),
                    _ => None,
                }
            };
            if let Some(label) = anchor {
                h.get_by_role_and_label(Role::Button, label).scroll_to_me();
                h.run_steps(4);
            }
            if matches!(case, "json-body" | "form-body") {
                h.get_by_label("Body content").scroll_to_me();
                h.run_steps(4);
            }
            let name = format!("{profile}-{case}.png");
            let path = out.join(&name);
            assert!(!path.exists(), "capture must not replace prior evidence");
            h.render().unwrap().save(&path).unwrap();
            let bytes = std::fs::metadata(&path).unwrap().len();
            total += bytes;
            assert!(total <= 64 * 1024 * 1024);
            receipt
                .push(serde_json::json!({"file":name,"bytes":bytes,"profile":profile,"case":case}));
        }
    }
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","scope":"Isolated native component only; synthetic state and no actual network, clipboard, file panel or shell execution","scale":1.25,"images":receipt,"bytes":total})).unwrap()).unwrap();
}

#[test]
fn converter_import_leads_with_visible_apply_and_cancel_in_four_profiles() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let h = fixture(
                State::new(1, Route::Converter),
                Route::Converter,
                narrow,
                dark,
            );
            for label in ["Apply import", "Cancel import"] {
                let rect = h.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    h.ctx.content_rect().contains_rect(rect),
                    "{label} requires scrolling in the initial importer: {rect:?}"
                );
            }
            assert!(
                h.query_by_role_and_label(Role::TextInput, "Request URL")
                    .is_none()
            );
            assert!(
                h.query_by_role_and_label(Role::Button, "Import cURL")
                    .is_none()
            );
            assert!(
                h.query_by_role_and_label(Role::DisclosureTriangle, "Current request")
                    .is_some()
            );
        }
    }
}
#[test]
fn desktop_request_split_fits_usable_panes_below_old_860_point_threshold() {
    for dark in [false, true] {
        let mut h = fixture(State::new(1, Route::Http), Route::Http, false, dark);
        h.set_size(vec2(980.0, 820.0));
        h.run_steps(5);
        let headers = h.get_by_label("Headers").rect();
        let response = h.get_by_label("Response").rect();
        assert!(
            response.left() > headers.right() + 100.0,
            "Response should share the desktop row, not sit below the input form: {headers:?} {response:?}"
        );
        assert!((response.top() - headers.top()).abs() < 2.0);
        let send = h.get_by_role_and_label(Role::Button, "Send request").rect();
        assert!(
            send.height() <= 40.0,
            "Desktop control inherited narrow height: {send:?}"
        );
        assert!(h.ctx.content_rect().contains_rect(send));
    }
}

#[test]
fn clean_converter_and_reset_stay_idle_until_explicit_edit_or_update() {
    // Reset reports idle before the following paint. That paint must not start a
    // default-template conversion and race the next guarded generic API request.
    let mut service = super::Service::default();
    service.prepare("curl-converter").unwrap();
    for reset in [false, true] {
        if reset {
            service.reset("curl-converter").unwrap();
        }
        assert!(!service.busy());
        let state = service.state.take().unwrap();
        let mut h = fixture(state, Route::Converter, false, false);
        h.run_steps(12);
        assert!(
            h.state().intents.is_empty() && h.state().state.generating.is_none(),
            "Clean converter repaint queued work after an idle reset/selection"
        );
        assert!(h.state().state.sending.is_none());
        // The existing explicit action still generates the valid default draft.
        click(&mut h, "Update code");
        let intents = std::mem::take(&mut h.state_mut().intents);
        assert_eq!(intents.len(), 1);
        let ticket = match &intents[0] {
            Intent::Generate { ticket, .. } => *ticket,
            _ => panic!("Update code must issue only offline generation"),
        };
        assert!(h.state_mut().state.accept_code(ticket, Ok(code())));
        h.run_steps(5);
        assert!(h.state().intents.is_empty());
        // Import/request edits still enable normal automatic offline refresh.
        h.state_mut().state.request.url = "https://example.invalid/edited".into();
        h.state_mut().state.changed();
        h.run_steps(3);
        let intents = std::mem::take(&mut h.state_mut().intents);
        assert_eq!(intents.len(), 1);
        assert!(matches!(&intents[0], Intent::Generate { request, .. }
            if request.url == "https://example.invalid/edited"));
        assert!(h.state().state.sending.is_none());
        // Retain a synthetic completed state so the real controller reset path
        // can be exercised next, rather than substituting State::new in the test.
        let ticket = h.state().state.generating.unwrap();
        assert!(h.state_mut().state.accept_code(ticket, Ok(code())));
        service.state = Some(std::mem::replace(
            &mut h.state_mut().state,
            State::new(900, Route::Http),
        ));
    }
}
