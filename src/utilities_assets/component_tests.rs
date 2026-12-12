//! Synthetic UI/core-adapter checks. No native clipboard, dialogs or entropy source.
use super::{adapter, model::*, workspace};
use egui::{Color32, FontId, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

fn prepared(state: &mut State, ctx: &egui::Context) -> adapter::Retained {
    let intent = state.preview().expect("preview intent");
    let (ticket, asset, retained) =
        adapter::prepare(intent, 17, &|| false).expect("real core asset");
    assert!(state.accept_preview(ctx, ticket, Ok(asset)));
    retained
}
fn small_background(style: Style) -> State {
    let mut state = State::new(1, Route::Background);
    if let Draft::Background(d) = &mut state.draft {
        d.style = style;
        d.width = "128".into();
        d.height = "96".into();
    }
    state
}
#[test]
fn all_fourteen_styles_keep_complete_observed_control_action_matrix() {
    assert_eq!(STYLES.len(), 14);
    assert_eq!(STYLES.iter().filter(|s| s.css()).count(), 8);
    assert_eq!(STYLES.iter().filter(|s| s.shuffle()).count(), 3);
    assert!(!Style::Checker.weight_active() && !Style::Triangles.weight_active());
    assert_eq!(Style::Triangles.colors_used(6), 6);
    assert_eq!(Style::Noise.colors_used(6), 1);
    for style in STYLES {
        let mut state = small_background(style);
        let retained = prepared(&mut state, &egui::Context::default());
        assert!(state.current());
        assert_eq!(
            state.result.as_ref().unwrap().asset.css.is_some(),
            style.css()
        );
        assert_eq!(state.shuffle_request().is_some(), style.shuffle());
        assert!(state.copy(CopyKind::Svg).is_none());
        let export = state.save(Format::Png).unwrap();
        let mut bytes = Vec::new();
        adapter::encode(&retained, &export, &|| false, &mut bytes, None).unwrap();
        let image = image::load_from_memory(&bytes).unwrap();
        assert_eq!((image.width(), image.height()), (128, 96));
    }
}
#[test]
fn jpg_preview_uses_exact_nearest_black_matte_while_png_retains_straight_alpha() {
    for (format, expected) in [
        (Format::Png, [17, 34, 51, 68]),
        (Format::Jpg, [5, 9, 14, 255]),
    ] {
        let mut state = State::new(1, Route::Placeholder);
        if let Draft::Placeholder(d) = &mut state.draft {
            d.width = "64".into();
            d.height = "64".into();
            d.pattern = Pattern::None;
            d.text = " ".into();
            d.background = "#1234".into();
            d.foreground = "#0000".into();
            d.format = format;
        }
        let intent = state.preview().unwrap();
        let (_, asset, _) = adapter::prepare(intent, 17, &|| false).unwrap();
        assert_eq!(&asset.rgba[..4], &expected);
    }
}
#[test]
fn background_matte_pixels_are_exact_and_view_switch_preserves_source_identity() {
    let mut state = small_background(Style::Solid);
    if let Draft::Background(d) = &mut state.draft {
        d.colors[0] = "#1234".into();
    }
    let intent = state.preview().unwrap();
    let (ticket, asset, _) = adapter::prepare(intent, 17, &|| false).unwrap();
    assert_eq!(&asset.rgba[..4], &[17, 34, 51, 68]);
    assert!(
        asset
            .jpeg_rgba
            .as_ref()
            .unwrap()
            .chunks_exact(4)
            .all(|p| p == [5, 9, 14, 255])
    );
    assert_eq!(asset.jpeg_matte.as_deref(), Some("Black"));
    assert!(state.accept_preview(&egui::Context::default(), ticket, Ok(asset)));
    assert!(state.result.as_ref().unwrap().jpeg_texture.is_some());
    assert!(state.result.as_ref().unwrap().asset.jpeg_rgba.is_none());
    let draft = state.draft.clone();
    let revision = state.revision();
    let dirty = state.dirty;
    assert!(state.set_background_jpg_preview(true));
    assert!(state.set_background_jpg_preview(false));
    assert_eq!(state.draft, draft);
    assert_eq!(state.revision(), revision);
    assert_eq!(state.dirty, dirty);
    assert_eq!(state.result.as_ref().unwrap().ticket, ticket);
    assert!(state.current() && !state.needs_preview && state.job.is_none());
    let Intent::Save { source, handle, .. } = state.save(Format::Jpg).unwrap() else {
        panic!("save")
    };
    assert_eq!((source, handle), (ticket, 17));
}

#[test]
fn invalid_matte_buffer_is_rejected_before_texture_upload() {
    let mut state = small_background(Style::Solid);
    let intent = state.preview().unwrap();
    let (ticket, mut asset, _) = adapter::prepare(intent, 17, &|| false).unwrap();
    asset.jpeg_rgba = Some(vec![0; 4]);
    assert!(state.accept_preview(&egui::Context::default(), ticket, Ok(asset)));
    assert!(state.error.is_some() && state.result.is_none() && state.job.is_none());
}

#[test]
fn invalid_dimensions_stay_editable_and_never_export_old_preview() {
    let mut state = small_background(Style::Solid);
    prepared(&mut state, &egui::Context::default());
    if let Draft::Background(d) = &mut state.draft {
        d.width = "1.5".into();
    }
    state.changed();
    assert!(state.preview().is_none());
    assert!(!state.current());
    assert!(state.save(Format::Png).is_none());
    assert!(state.result.is_some());
    assert!(matches!(&state.draft,Draft::Background(d) if d.width=="1.5"));
}
#[test]
fn shuffle_changes_only_seed_and_retains_mode_palette_and_hidden_controls() {
    let mut state = small_background(Style::Noise);
    let before = state.draft.clone();
    let Intent::Shuffle { instance, revision } = state.shuffle_request().unwrap() else {
        panic!("shuffle intent")
    };
    assert!(state.accept_seed(instance, revision, 123));
    let Draft::Background(mut expected) = before else {
        unreachable!()
    };
    expected.seed = 123;
    assert_eq!(state.draft, Draft::Background(expected));
    assert!(!state.accept_seed(instance, revision, 456));
}
#[test]
fn stale_preview_terminal_retires_its_job_without_restoring_old_result() {
    let mut state = small_background(Style::Dots);
    let request = state.preview().unwrap();
    let (ticket, asset, _) = adapter::prepare(request, 1, &|| false).unwrap();
    if let Draft::Background(d) = &mut state.draft {
        d.scale = 64;
    }
    state.changed();
    assert!(!state.accept_preview(&egui::Context::default(), ticket, Ok(asset)));
    assert!(state.job.is_none() && state.needs_preview && state.result.is_none());
    let newer = state.preview().unwrap();
    let ticket_new = state.job.unwrap();
    assert!(!state.accept_preview(&egui::Context::default(), ticket, Err("old".into())));
    assert_eq!(state.job, Some(ticket_new));
    drop(newer);
}
#[test]
fn placeholder_copy_svg_is_independent_of_all_four_save_formats() {
    let ctx = egui::Context::default();
    for format in [Format::Png, Format::Jpg, Format::Webp, Format::Svg] {
        let mut state = State::new(1, Route::Placeholder);
        if let Draft::Placeholder(d) = &mut state.draft {
            d.width = "160".into();
            d.height = "90".into();
            d.text = "A<&\" é\nB".into();
            d.format = format;
        }
        prepared(&mut state, &ctx);
        let Intent::Copy {
            kind: CopyKind::Svg,
            text: svg,
            ..
        } = state.copy(CopyKind::Svg).unwrap()
        else {
            panic!("SVG copy")
        };
        let Intent::Copy {
            kind: CopyKind::SvgDataUri,
            text: uri,
            ..
        } = state.copy(CopyKind::SvgDataUri).unwrap()
        else {
            panic!("URI copy")
        };
        assert!(svg.contains("<svg") && uri.starts_with("data:image/svg+xml"));
        assert!(!uri.contains("base64,"));
        let Intent::Save {
            filename,
            format: saved,
            ..
        } = state.save(format).unwrap()
        else {
            panic!("save")
        };
        assert_eq!(saved, format);
        assert_eq!(filename, format!("placeholder-160x90.{}", format.id()));
    }
}
#[test]
fn bounded_optional_copy_source_does_not_disable_valid_image_exports() {
    let mut state = State::new(1, Route::Placeholder);
    let intent = state.preview().unwrap();
    let (ticket, mut asset, _) = adapter::prepare(intent, 17, &|| false).unwrap();
    // Model a successful bounded image/vector preparation whose percent-encoded
    // data URI exceeds its separate copy budget; the worker reports this limitation.
    asset.svg_uri = None;
    asset.notes.push("Data URI exceeds its copy budget.".into());
    assert!(state.accept_preview(&egui::Context::default(), ticket, Ok(asset)));
    assert!(state.current() && state.can_copy(CopyKind::Svg));
    assert!(!state.can_copy(CopyKind::SvgDataUri));
    assert!(state.copy(CopyKind::SvgDataUri).is_none());
    assert!(state.save(Format::Png).is_some());
}
#[test]
fn cancelled_export_preserves_current_asset_and_collision_failure_allows_retry() {
    let mut state = small_background(Style::Grid);
    prepared(&mut state, &egui::Context::default());
    let Intent::Save { ticket, .. } = state.save(Format::Png).unwrap() else {
        unreachable!()
    };
    assert!(!state.reset());
    assert!(state.finish_export(ticket, Ok(None)));
    assert!(state.current());
    let Intent::Save { ticket, .. } = state.save(Format::Png).unwrap() else {
        unreachable!()
    };
    assert!(state.finish_export(ticket, Err("Choose a new destination.".into())));
    assert!(state.current());
    assert!(state.save(Format::Jpg).is_some());
}
fn theme(dark: bool) -> workspace::Theme {
    workspace::Theme {
        surface: Color32::from_gray(if dark { 35 } else { 250 }),
        ink: Color32::from_gray(if dark { 240 } else { 25 }),
        muted: Color32::from_gray(if dark { 172 } else { 102 }),
        outline: Color32::from_gray(if dark { 140 } else { 128 }),
        accent: if dark {
            Color32::from_rgb(139, 207, 214)
        } else {
            Color32::from_rgb(40, 99, 110)
        },
        on_accent: if dark { Color32::BLACK } else { Color32::WHITE },
        error: if dark {
            Color32::from_rgb(255, 150, 150)
        } else {
            Color32::from_rgb(170, 35, 35)
        },
        body: FontId::proportional(13.5),
        heading: FontId::proportional(16.0),
        mono: FontId::monospace(12.0),
    }
}
fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "asset-inter".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../reader/assets/fonts/Inter-Regular.ttf"
        ))
        .into(),
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "asset-inter".into());
    ctx.set_fonts(fonts);
}
struct Fixture {
    state: State,
    narrow: bool,
    dark: bool,
    intents: Vec<Intent>,
}
fn fixture(state: State, narrow: bool, dark: bool) -> Harness<'static, Fixture> {
    let size = vec2(if narrow { 390.0 } else { 1280.0 }, 820.0);
    let mut h = Harness::builder()
        .with_size(size)
        .with_context_setup(fonts)
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .build_ui_state(
            |ui, f: &mut Fixture| {
                ui.painter().rect_filled(
                    ui.max_rect(),
                    0,
                    Color32::from_gray(if f.dark { 22 } else { 250 }),
                );
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.heading(f.state.draft.route().title());
                let intents = egui::ScrollArea::vertical()
                    .id_salt("asset-test-outer")
                    .show(ui, |ui| {
                        workspace::show(
                            ui,
                            &mut f.state,
                            &theme(f.dark),
                            &workspace::Frame {
                                narrow: f.narrow,
                                external_busy: false,
                                multiline_approved: true,
                                resolve_color: adapter::resolve_color,
                            },
                        )
                    })
                    .inner;
                f.intents.extend(intents);
            },
            Fixture {
                state,
                narrow,
                dark,
                intents: vec![],
            },
        );
    h.ctx.set_zoom_factor(1.25);
    h.set_size(size);
    h.run_steps(4);
    h
}
fn visible(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(5);
    let rect = h.get_by_role_and_label(role, label).rect();
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(rect),
        "{label} clipped: {rect:?}"
    );
}
fn finish_preview(h: &mut Harness<'_, Fixture>) {
    let intents = std::mem::take(&mut h.state_mut().intents);
    for intent in intents {
        if matches!(intent, Intent::Preview { .. }) {
            let (ticket, asset, _) = adapter::prepare(intent, 17, &|| false).unwrap();
            let ctx = h.ctx.clone();
            assert!(h.state_mut().state.accept_preview(&ctx, ticket, Ok(asset)));
        }
    }
    h.run_steps(4);
}
#[test]
fn all_route_initial_controls_and_current_exports_are_reachable_in_four_profiles() {
    for narrow in [false, true] {
        for dark in [false, true] {
            for route in [Route::CssGrain, Route::Background, Route::Placeholder] {
                let mut h = fixture(State::new(1, route), narrow, dark);
                finish_preview(&mut h);
                match route {
                    Route::CssGrain => {
                        visible(&mut h, Role::Button, "Copy CSS");
                        visible(&mut h, Role::Button, "Reset settings");
                    }
                    Route::Background => {
                        visible(&mut h, Role::Button, "Shuffle");
                        visible(&mut h, Role::Button, "Add color");
                        visible(&mut h, Role::Button, "Save PNG");
                        visible(&mut h, Role::Button, "Save JPG");
                    }
                    Route::Placeholder => {
                        visible(&mut h, Role::Button, "Save image");
                        visible(&mut h, Role::Button, "Copy SVG");
                        visible(&mut h, Role::Button, "Copy SVG data URI");
                    }
                }
                assert!(h.state().state.current());
            }
        }
    }
}
#[test]
fn export_toolbar_is_fully_visible_without_scrolling_in_all_initial_profiles() {
    for narrow in [false, true] {
        for dark in [false, true] {
            for route in [Route::CssGrain, Route::Background, Route::Placeholder] {
                let mut h = fixture(State::new(1, route), narrow, dark);
                finish_preview(&mut h);
                let labels: &[&str] = match route {
                    Route::CssGrain => &["Copy CSS", "Reset settings"],
                    Route::Background => &["Save PNG", "Save JPG"],
                    Route::Placeholder => &["Save image", "Copy SVG", "Copy SVG data URI"],
                };
                // Do not use visible(): that helper scrolls and would hide an
                // initial-layout regression like the first Placeholder capture.
                for label in labels {
                    let node = h.get_by_role_and_label(Role::Button, label);
                    let rect = node.rect();
                    assert!(
                        h.ctx.content_rect().expand(0.5).contains_rect(rect),
                        "initial {route:?} narrow={narrow} dark={dark}: {label} clipped {rect:?}"
                    );
                    assert!(
                        !node.accesskit_node().is_disabled(),
                        "current action disabled: {label}"
                    );
                }
            }
        }
    }
}

#[test]
fn native_select_controls_have_full_interaction_height_and_preserve_editor_reachability() {
    for narrow in [false, true] {
        for dark in [false, true] {
            for route in [Route::Background, Route::Placeholder] {
                let mut h = fixture(State::new(1, route), narrow, dark);
                finish_preview(&mut h);
                let labels: &[&str] = match route {
                    Route::Background => &["Style", "Size preset"],
                    _ => &["Size preset", "Save format"],
                };
                for label in labels {
                    let rect = h.get_by_role_and_label(Role::ComboBox, label).rect();
                    assert!(
                        h.ctx.content_rect().expand(0.5).contains_rect(rect),
                        "initial select {label} clipped: {rect:?}"
                    );
                    // egui_kittest::Node::rect() converts AccessKit physical bounds back
                    // to logical UI coordinates (framework/egui_kittest/src/node.rs).
                    let expected = if narrow { 44.0 } else { 36.0 };
                    assert!(
                        rect.height() + 0.5 >= expected,
                        "{label} has insufficient hit height {} < {expected}",
                        rect.height()
                    );
                }
                if route == Route::Placeholder {
                    visible(&mut h, Role::MultilineTextInput, "Text");
                    h.get_by_role_and_label(Role::MultilineTextInput, "Text")
                        .focus();
                    h.run_steps(3);
                    assert!(
                        h.get_by_role_and_label(Role::MultilineTextInput, "Text")
                            .is_focused()
                    );
                }
            }
        }
    }
}

#[test]
fn background_preview_buttons_toggle_view_without_render_or_export_intent() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(small_background(Style::Solid), narrow, dark);
            finish_preview(&mut h);
            let draft = h.state().state.draft.clone();
            let source = h.state().state.result.as_ref().unwrap().ticket;
            h.state_mut().intents.clear();
            for (label, jpg) in [("JPG matte preview", true), ("PNG preview", false)] {
                visible(&mut h, Role::Button, label);
                h.get_by_role_and_label(Role::Button, label).click();
                h.run_steps(3);
                assert_eq!(h.state().state.background_jpg_preview, jpg);
                assert_eq!(h.state().state.draft, draft);
                assert_eq!(h.state().state.result.as_ref().unwrap().ticket, source);
                assert!(h.state().intents.is_empty() && h.state().state.current());
            }
        }
    }
}

#[test]
fn cancelled_preview_can_retry_from_visible_status_without_editing_settings() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(State::new(1, Route::CssGrain), narrow, dark);
            let original = h.state().state.draft.clone();
            let ticket = h.state().state.job.unwrap();
            h.get_by_role_and_label(Role::Button, "Cancel").click();
            h.run_steps(3);
            assert!(h.state().state.cancelling);
            let ctx = h.ctx.clone();
            assert!(
                h.state_mut()
                    .state
                    .accept_preview(&ctx, ticket, Err("Cancelled.".into()))
            );
            h.state_mut().intents.clear();
            h.run_steps(3);
            assert!(h.state().state.notice.is_some() && h.state().state.error.is_none());
            let retry = h.get_by_role_and_label(Role::Button, "Update preview");
            assert!(
                h.ctx.content_rect().contains_rect(retry.rect()),
                "Retry must be visible initially"
            );
            retry.click();
            h.run_steps(3);
            assert!(h.state().state.notice.is_none());
            assert!(
                h.state()
                    .state
                    .job
                    .is_some_and(|next| next.generation > ticket.generation)
            );
            assert_eq!(h.state().state.draft, original);
            finish_preview(&mut h);
            assert!(h.state().state.current() && h.state().state.job.is_none());
            assert_eq!(h.state().state.draft, original);
        }
    }
}

#[test]
fn reset_confirmation_keeps_context_and_only_changes_settings_on_restore() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut state = State::new(1, Route::CssGrain);
            if let Draft::CssGrain(d) = &mut state.draft {
                d.strength = 60;
            }
            let mut h = fixture(state, narrow, dark);
            finish_preview(&mut h);
            let original = h.state().state.draft.clone();
            let source = h.state().state.result.as_ref().unwrap().ticket;
            for keep in [true, false] {
                visible(&mut h, Role::Button, "Reset settings");
                h.get_by_role_and_label(Role::Button, "Reset settings")
                    .click();
                h.run_steps(3);
                assert!(h.state().state.confirm_reset);
                assert_eq!(h.state().state.draft, original);
                assert_eq!(h.state().state.result.as_ref().unwrap().ticket, source);
                assert!(
                    h.get_by_role_and_label(Role::TextInput, "Base color")
                        .accesskit_node()
                        .is_disabled()
                );
                assert!(
                    h.get_by_role_and_label(Role::Button, "Copy CSS")
                        .accesskit_node()
                        .is_disabled()
                );
                let label = if keep {
                    "Keep settings"
                } else {
                    "Restore defaults"
                };
                visible(&mut h, Role::Button, label);
                h.get_by_role_and_label(Role::Button, label).click();
                h.run_steps(3);
                assert!(!h.state().state.confirm_reset);
                if keep {
                    assert_eq!(h.state().state.draft, original);
                    assert!(h.state().state.current());
                } else {
                    assert_eq!(h.state().state.draft, Draft::new(Route::CssGrain));
                    assert_eq!(h.state().state.result.as_ref().unwrap().ticket, source);
                    assert!(!h.state().state.current());
                    finish_preview(&mut h);
                    assert!(h.state().state.current());
                }
            }
        }
    }
}

#[test]
fn opening_source_disclosure_reveals_its_bounded_body() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(State::new(1, Route::CssGrain), narrow, dark);
            finish_preview(&mut h);
            visible(&mut h, Role::DisclosureTriangle, "CSS source");
            h.get_by_role_and_label(Role::DisclosureTriangle, "CSS source")
                .click();
            h.run_steps(25);
            let body = h
                .ctx
                .data(|data| data.get_temp::<egui::Rect>(egui::Id::new("asset-source-viewport")))
                .unwrap();
            assert!(
                body.height() >= 139.5
                    && body.height() <= 180.5
                    && h.ctx.content_rect().expand(0.5).contains_rect(body),
                "Expanded bounded source must be revealed: {body:?}"
            );
        }
    }
}

#[test]
fn six_color_narrow_palette_keeps_remove_actions_and_disables_add() {
    for dark in [false, true] {
        let mut state = small_background(Style::Triangles);
        if let Draft::Background(d) = &mut state.draft {
            d.colors.extend(["#FFFFFF".into(), "#000000".into()]);
        }
        let mut h = fixture(state, true, dark);
        finish_preview(&mut h);
        visible(&mut h, Role::Button, "Remove color 6");
        visible(&mut h, Role::Button, "Add color");
        assert!(
            h.get_by_role_and_label(Role::Button, "Add color")
                .accesskit_node()
                .is_disabled()
        );
        assert!(h.state().state.copy(CopyKind::Css).is_none());
    }
}

#[test]
#[ignore = "Actual GPU component captures only; parent owns compiler/storage budget"]
fn capture_asset_workspace_states() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_ASSET_CAPTURE_DIR").expect("explicit output directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir_all(&out).unwrap();
    let mut cases = vec![
        "css-grain".to_owned(),
        "css-invalid".to_owned(),
        "css-source".to_owned(),
    ];
    cases.extend(STYLES.iter().map(|s| format!("background-{}", s.id())));
    cases.extend(
        [
            "palette-six",
            "background-png-alpha",
            "background-jpg-alpha",
            "invalid-size",
            "placeholder-none",
            "placeholder-cross",
            "placeholder-grid",
            "placeholder-jpg-alpha",
            "placeholder-webp",
            "placeholder-svg",
            "placeholder-multiline",
            "pending",
            "cancelling",
            "cancelled",
            "reset-confirmation",
        ]
        .iter()
        .map(|s| (*s).into()),
    );
    let only = std::env::var("POLYMATH_ASSET_CAPTURE_CASE").ok();
    if let Some(only) = &only {
        assert!(cases.contains(only), "unknown or empty capture case");
    }
    let only_profile = std::env::var("POLYMATH_ASSET_CAPTURE_PROFILE").ok();
    if let Some(profile) = &only_profile {
        assert!(
            [
                "desktop-light",
                "desktop-dark",
                "narrow-light",
                "narrow-dark"
            ]
            .contains(&profile.as_str()),
            "unknown or empty capture profile"
        );
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
    let mut total = 0u64;
    let mut receipt = vec![];
    for (profile, narrow, dark) in [
        ("desktop-light", false, false),
        ("desktop-dark", false, true),
        ("narrow-light", true, false),
        ("narrow-dark", true, true),
    ] {
        if only_profile.as_ref().is_some_and(|only| only != profile) {
            continue;
        }
        for case in &cases {
            if only.as_ref().is_some_and(|s| s != case) {
                continue;
            }
            assert!(std::time::Instant::now() < deadline);
            let route = if case.starts_with("css-") || case == "reset-confirmation" {
                Route::CssGrain
            } else if case.starts_with("placeholder-") {
                Route::Placeholder
            } else {
                Route::Background
            };
            let mut state = State::new(1, route);
            match &mut state.draft {
                Draft::Background(d) => {
                    if let Some(style) = STYLES
                        .iter()
                        .find(|s| case == &format!("background-{}", s.id()))
                    {
                        d.style = *style;
                    }
                    if matches!(
                        case.as_str(),
                        "background-png-alpha" | "background-jpg-alpha"
                    ) {
                        d.style = Style::Solid;
                        d.colors[0] = "#1234".into();
                    }
                    if case == "palette-six" {
                        d.style = Style::Triangles;
                        d.colors.extend(["#FFFFFF".into(), "#000000".into()]);
                    }
                }
                Draft::Placeholder(d) => {
                    d.pattern = match case.as_str() {
                        "placeholder-none" => Pattern::None,
                        "placeholder-grid" => Pattern::Grid,
                        _ => Pattern::Cross,
                    };
                    if case == "placeholder-jpg-alpha" {
                        d.format = Format::Jpg;
                        d.background = "#E5E5E580".into();
                    }
                    if case == "placeholder-webp" {
                        d.format = Format::Webp;
                    }
                    if case == "placeholder-svg" {
                        d.format = Format::Svg;
                    }
                    if case == "placeholder-multiline" {
                        d.text = "Native assets\nExact text: A<&\" café".into();
                    }
                }
                _ => {}
            }
            let mut h = fixture(state, narrow, dark);
            if !matches!(case.as_str(), "pending" | "cancelling" | "cancelled") {
                finish_preview(&mut h);
            }
            if case == "background-jpg-alpha" {
                h.get_by_role_and_label(Role::Button, "JPG matte preview")
                    .click();
                h.run_steps(3);
                assert!(h.state().state.background_jpg_preview);
            }
            if case == "cancelling" {
                h.state_mut().state.cancel();
                h.run_steps(3);
            }
            if case == "cancelled" {
                let ticket = h.state().state.job.unwrap();
                h.get_by_role_and_label(Role::Button, "Cancel").click();
                h.run_steps(3);
                let ctx = h.ctx.clone();
                h.state_mut()
                    .state
                    .accept_preview(&ctx, ticket, Err("Cancelled.".into()));
                h.state_mut().intents.clear();
                h.run_steps(3);
                let retry = h.get_by_role_and_label(Role::Button, "Update preview");
                assert!(h.ctx.content_rect().contains_rect(retry.rect()));
            }
            if case == "reset-confirmation" {
                h.state_mut().state.confirm_reset = true;
                h.run_steps(3);
            }
            if case == "css-invalid" || case == "invalid-size" {
                match &mut h.state_mut().state.draft {
                    Draft::CssGrain(d) => d.color = "url(external)".into(),
                    Draft::Background(d) => d.width = "0".into(),
                    _ => unreachable!(),
                };
                h.state_mut().state.changed();
                h.run_steps(3);
                let intents = std::mem::take(&mut h.state_mut().intents);
                for intent in intents {
                    if let Intent::Preview { ticket, .. } = &intent {
                        let ticket = *ticket;
                        let error = adapter::prepare(intent, 18, &|| false)
                            .err()
                            .expect("independent invalid input rejects");
                        let ctx = h.ctx.clone();
                        h.state_mut().state.accept_preview(&ctx, ticket, Err(error));
                    }
                }
                h.run_steps(3);
            }
            if case == "css-source" {
                visible(&mut h, Role::DisclosureTriangle, "CSS source");
                h.get_by_role_and_label(Role::DisclosureTriangle, "CSS source")
                    .click();
                // Match the behavioral reveal test: allow the disclosure and
                // outer scroll animations to settle before recording pixels.
                h.run_steps(25);
                let body = h
                    .ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(egui::Id::new("asset-source-viewport"))
                    })
                    .expect("expanded source body");
                assert!(
                    body.height() >= 139.5
                        && body.height() <= 180.5
                        && h.ctx.content_rect().expand(0.5).contains_rect(body),
                    "Capture must show the bounded source body: {body:?}"
                );
            }
            if case == "palette-six" {
                visible(&mut h, Role::Button, "Remove color 6");
            }
            let name = format!("{profile}-{case}.png");
            let path = out.join(&name);
            assert!(!path.exists(), "never overwrite prior capture evidence");
            h.render().unwrap().save(&path).unwrap();
            let bytes = std::fs::metadata(&path).unwrap().len();
            total += bytes;
            assert!(total <= 64 * 1024 * 1024, "64MiB artifact cap");
            receipt.push(serde_json::json!({"file":name,"bytes":bytes,"profile":profile,"case":case,"previewOrigin":if matches!(case.as_str(),"pending"|"cancelling"|"cancelled"){ "synthetic job lifecycle state only; no success claimed" }else{"actual production core prepare/preview result"}}));
        }
    }
    let manifest = out.join("manifest.json");
    assert!(!manifest.exists());
    std::fs::write(manifest,serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_visual_review","scope":"Native component source only; real generated previews, synthetic drafts; no OS clipboard/picker/export acceptance","scale":1.25,"images":receipt,"bytes":total})).unwrap()).unwrap();
}
