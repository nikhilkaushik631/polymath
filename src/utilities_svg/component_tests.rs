//! Production leaf controls with test-only core fixture generation.
//! No Service, native dialog, clipboard or child-supervisor acceptance claim.
use super::{model::*, workspace};
use polymath_svg_tools as svg_core;
#[path = "fixture_adapter.rs"]
mod adapter;
use egui::{Color32, FontId, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><rect width="40" height="40" fill="red"/></svg>"#;
fn state(route: Route) -> State {
    let mut s = State::new(1, route);
    s.replace_source(SVG.into(), "native original.svg".into())
        .unwrap();
    s
}
fn ready(s: &mut State, ctx: &egui::Context) -> adapter::Retained {
    let i = s.request().unwrap();
    let (t, v, r) = adapter::prepare(i, 7, &|| false).unwrap();
    assert!(s.accept(ctx, t, Ok(v)));
    r
}
#[test]
fn route_defaults_and_navigation_preserve_shared_source() {
    for route in [Route::Tools, Route::Inspector, Route::Optimizer, Route::Png] {
        let s = State::new(1, route);
        assert_eq!(
            s.view,
            if route == Route::Optimizer {
                View::Code
            } else {
                View::Preview
            }
        );
    }
    let mut s = state(Route::Optimizer);
    s.options.remove_comments = false;
    s.select_route(Route::Png);
    assert_eq!(s.source, SVG);
    assert!(!s.options.remove_comments);
    assert_eq!(s.view, View::Code);
}
#[test]
fn stale_reply_retires_only_its_own_job_and_never_enables_export() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Tools);
    let i = s.request().unwrap();
    let (t, v, _) = adapter::prepare(i, 1, &|| false).unwrap();
    s.source.push(' ');
    s.changed();
    assert!(!s.accept(&ctx, t, Ok(v)));
    assert!(s.job.is_none());
    assert!(!s.export_enabled());
    let newer = s.request().unwrap();
    let (new, v, _) = adapter::prepare(newer, 2, &|| false).unwrap();
    assert!(!s.cancelled(t));
    assert_eq!(s.job, Some(new));
    assert!(s.accept(&ctx, new, Ok(v)));
}
#[test]
fn cancel_requires_terminal_and_retry_preserves_source() {
    let mut s = state(Route::Tools);
    let intent = s.request().unwrap();
    let Intent::Prepare { ticket, .. } = intent else {
        panic!()
    };
    assert!(s.cancel().is_some());
    assert!(s.job.is_some());
    assert!(s.request().is_none());
    assert!(s.cancelled(ticket));
    assert_eq!(s.source, SVG);
    assert!(s.request().is_some());
    assert!(s.notice.is_none());
}
#[test]
fn background_is_display_only_and_exports_keep_exact_alpha() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Tools);
    let retained = ready(&mut s, &ctx);
    let source = s.result.as_ref().unwrap().source;
    for bg in [
        svg_core::PreviewBackground::Transparent,
        svg_core::PreviewBackground::Light,
        svg_core::PreviewBackground::Dark,
    ] {
        s.background = bg;
        assert!(s.current());
        assert_eq!(s.result.as_ref().unwrap().source, source);
        let save = s.save(Format::Png).unwrap();
        let mut png = Vec::new();
        adapter::encode(&retained, &save, &mut png, &|| false).unwrap();
        let pixels = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (160, 80));
        assert_eq!(pixels.get_pixel(150, 20).0, [0, 0, 0, 0]);
        let Intent::Save { ticket, .. } = save else {
            panic!()
        };
        assert!(s.finish_export(ticket, Ok(false)));
    }
}
#[test]
fn invalid_custom_width_keeps_draft_and_disables_old_exports() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Png);
    ready(&mut s, &ctx);
    for invalid in ["0", "-1", "1.5", "16385", ""] {
        s.custom_width_enabled = true;
        s.custom_width = invalid.into();
        s.changed();
        assert!(s.request().is_none());
        assert!(s.error.is_some());
        assert!(s.copy().is_none());
        assert_eq!(s.source, SVG);
    }
}
#[test]
fn exact_svg_copy_and_save_use_same_result_and_original_filename() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Tools);
    let retained = ready(&mut s, &ctx);
    let Intent::Copy { text, .. } = s.copy().unwrap() else {
        panic!()
    };
    let save = s.save(Format::Svg).unwrap();
    let Intent::Save { filename, .. } = &save else {
        panic!()
    };
    assert_eq!(filename, "native original.min.svg");
    let mut bytes = Vec::new();
    adapter::encode(&retained, &save, &mut bytes, &|| false).unwrap();
    assert_eq!(bytes, text.as_bytes());
}
#[test]
fn bounded_code_preview_preserves_unicode_boundary_and_full_result() {
    let text = "é".repeat(12000);
    let shown = bounded_text(&text);
    assert_eq!(shown.len(), CODE_PREVIEW_BYTES);
    assert_eq!(text.len(), 24000);
    assert!(text.starts_with(shown));
}
fn theme(ui: &egui::Ui, dark: bool) -> workspace::Theme {
    let colors = crate::ui_kit::chrome(dark);
    let palette = crate::ui_kit::theme(dark, crate::Workspace::Utilities).palette;
    workspace::Theme {
        surface: colors.surface,
        ink: colors.ink,
        muted: colors.muted,
        outline: Color32::from_gray(if dark { 140 } else { 128 }),
        accent: palette.primary,
        on_accent: palette.primary_foreground,
        error: palette.destructive,
        body: egui::TextStyle::Body.resolve(ui.style()),
        heading: FontId::proportional(15.0),
        mono: FontId::monospace(12.0),
    }
}
struct Fixture {
    state: State,
    narrow: bool,
    dark: bool,
    intents: Vec<Intent>,
}
// Match the verified native asset fixture: install the app's bundled Inter
// before any widget layout. Missing-glyph errors remain enabled.
fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "svg-inter".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../../reader/assets/fonts/Inter-Regular.ttf"
        ))
        .into(),
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "svg-inter".into());
    ctx.set_fonts(fonts);
}
fn fixture(route: Route, narrow: bool, dark: bool, with_result: bool) -> Harness<'static, Fixture> {
    let s = state(route);
    let mut h = Harness::builder()
        .with_context_setup(move |ctx| {
            fonts(ctx);
            crate::ui_kit::apply_app_theme(ctx, dark);
        })
        .with_size(vec2(if narrow { 390.0 } else { 1280.0 }, 820.0))
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .build_ui_state(
            |ui, f: &mut Fixture| {
                ui.heading(f.state.route.title());
                let emitted = egui::ScrollArea::vertical()
                    .id_salt("svg-ui-test")
                    .show(ui, |ui| {
                        let theme = theme(ui, f.dark);
                        workspace::show(
                            ui,
                            &mut f.state,
                            &theme,
                            &workspace::Frame {
                                narrow: f.narrow,
                                external_busy: false,
                            },
                        )
                    })
                    .inner;
                f.intents.extend(emitted);
            },
            Fixture {
                state: s,
                narrow,
                dark,
                intents: Vec::new(),
            },
        );
    h.ctx.set_zoom_factor(1.25);
    if with_result {
        let ctx = h.ctx.clone();
        h.state_mut().state.result = None;
        ready(&mut h.state_mut().state, &ctx);
    }
    h.run_steps(5);
    h
}
fn visible(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(6);
    let rect = h.get_by_role_and_label(role, label).rect();
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(rect),
        "{label} clipped: {rect:?}"
    );
}
#[test]
fn exports_fit_initial_viewport_in_all_routes_and_profiles() {
    for route in [Route::Tools, Route::Inspector, Route::Optimizer, Route::Png] {
        for narrow in [false, true] {
            for dark in [false, true] {
                let h = fixture(route, narrow, dark, true);
                for label in ["Copy SVG", "Save SVG", "Save PNG"] {
                    let rect = h.get_by_role_and_label(Role::Button, label).rect();
                    assert!(
                        h.ctx.content_rect().expand(0.5).contains_rect(rect),
                        "{route:?} {label} initially clipped {rect:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn seven_toggles_and_all_precision_values_are_reachable() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(Route::Tools, narrow, dark, true);
            visible(&mut h, Role::DisclosureTriangle, "Optimization settings");
            h.get_by_role_and_label(Role::DisclosureTriangle, "Optimization settings")
                .click();
            h.run_steps(10);
            for label in [
                "Remove comments",
                "Remove metadata",
                "Remove title and description",
                "Remove editor data",
                "Remove empty groups",
                "Compact structural whitespace",
                "Remove root width and height",
            ] {
                visible(&mut h, Role::CheckBox, label);
            }
            for label in ["Off", "1", "2", "3", "5"] {
                visible(&mut h, Role::Button, label);
            }
            h.get_by_role_and_label(Role::Button, "Off").click();
            h.run_steps(3);
            assert_eq!(h.state().state.options.precision, svg_core::Precision::Off);
            assert!(!h.state().state.current());
        }
    }
}
#[test]
fn clear_confirmation_retains_result_until_explicit_confirmation() {
    let mut h = fixture(Route::Tools, true, true, true);
    h.get_by_role_and_label(Role::Button, "Clear").click();
    h.run_steps(3);
    assert!(h.state().state.confirm_clear);
    assert!(h.state().state.result.is_some());
    h.get_by_role_and_label(Role::Button, "Keep SVG").click();
    h.run_steps(3);
    assert_eq!(h.state().state.source, SVG);
    visible(&mut h, Role::Button, "Clear");
    h.get_by_role_and_label(Role::Button, "Clear").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Clear SVG").click();
    h.run_steps(3);
    assert!(h.state().state.source.is_empty());
    assert!(h.state().state.result.is_none());
}
#[test]
#[ignore = "Four actual GPU component captures; parent owns runtime budget"]
fn capture_production_svg_four_profiles() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_SVG_CAPTURE_DIR").expect("explicit capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir_all(&out).unwrap();
    let mut receipt = Vec::new();
    let mut total = 0;
    let started = std::time::Instant::now();
    for (profile, narrow, dark) in [
        ("desktop-light", false, false),
        ("desktop-dark", false, true),
        ("narrow-light", true, false),
        ("narrow-dark", true, true),
    ] {
        assert!(started.elapsed().as_secs() < 120);
        let mut h = fixture(Route::Tools, narrow, dark, true);
        h.run_steps(10);
        for label in ["Copy SVG", "Save SVG", "Save PNG"] {
            let rect = h.get_by_role_and_label(Role::Button, label).rect();
            assert!(
                h.ctx.content_rect().expand(0.5).contains_rect(rect),
                "{profile} {label} initially clipped: {rect:?}"
            );
        }
        let name = format!("{profile}-production-svg-ready.png");
        let path = out.join(&name);
        assert!(!path.exists());
        h.render().unwrap().save(&path).unwrap();
        let bytes = std::fs::read(path).unwrap();
        total += bytes.len();
        assert!(total <= 8 * 1024 * 1024);
        receipt.push(serde_json::json!({"file":name,"profile":profile,"bytes":bytes.len(),"sha256":polymath_svg_host::sha256(&bytes)}));
    }
    let path = out.join("manifest.json");
    assert!(!path.exists());
    std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({
        "status":"rendered_pending_individual_review",
        "scope":"Actual production model/workspace and app theme, test-only production-core fixture adapter; not full Utilities chrome, Service, native OS input or export acceptance",
        "scale":1.25,"bytes":total,"images":receipt
    })).unwrap()).unwrap();
}
#[test]
fn png_scale_choices_and_custom_width_control_are_reachable() {
    for narrow in [false, true] {
        for dark in [false, true] {
            let mut h = fixture(Route::Png, narrow, dark, true);
            for label in ["1×", "2×", "3×", "4×", "8×"] {
                visible(&mut h, Role::Button, label);
            }
            visible(&mut h, Role::Button, "8×");
            h.get_by_role_and_label(Role::Button, "8×").click();
            h.run_steps(3);
            assert_eq!(h.state().state.options.scale, 8);
            assert!(!h.state().state.current());
            visible(&mut h, Role::CheckBox, "Custom width");
            h.get_by_role_and_label(Role::CheckBox, "Custom width")
                .click();
            h.run_steps(25);
            assert!(h.state().state.custom_width_enabled);
            assert_width_visible(&h);
        }
    }
}

fn assert_width_visible(h: &Harness<'_, Fixture>) {
    let rect = h
        .ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("svg-width-viewport")))
        .unwrap();
    assert!(rect.height() >= if h.state().narrow { 43.5 } else { 35.5 });
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(rect),
        "New width editor must be fully visible: {rect:?}"
    );
    let id = h.ctx.memory(|m| m.focused());
    assert!(
        id.is_some(),
        "Explicit width enable should focus its editor"
    );
}
fn assert_source_visible(h: &Harness<'_, Fixture>) {
    let rect = h
        .ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("svg-source-viewport")))
        .unwrap();
    assert!(
        rect.height() >= 179.5,
        "Meaningful source viewport required: {rect:?}"
    );
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(rect),
        "Opened source viewport must be revealed: {rect:?}"
    );
}
#[test]
fn opening_original_source_reveals_the_actual_bounded_editor() {
    for dark in [false, true] {
        let mut h = fixture(Route::Tools, true, dark, true);
        visible(&mut h, Role::DisclosureTriangle, "Original SVG source");
        h.get_by_role_and_label(Role::DisclosureTriangle, "Original SVG source")
            .click();
        h.run_steps(25);
        assert_source_visible(&h);
        assert!(
            h.state().state.current(),
            "Revealing source does not invalidate output"
        );
    }
}
fn luminance(color: Color32) -> f64 {
    let c = [color.r(), color.g(), color.b()].map(|v| {
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}
#[test]
fn no_result_status_has_uniform_readable_canvas_for_every_background_choice() {
    for dark in [false, true] {
        for pending in [false, true] {
            for bg in [
                svg_core::PreviewBackground::Transparent,
                svg_core::PreviewBackground::Light,
                svg_core::PreviewBackground::Dark,
            ] {
                let mut h = fixture(Route::Tools, true, dark, false);
                h.state_mut().state.background = bg;
                if pending {
                    h.state_mut().state.request();
                } else {
                    h.state_mut().state.clear();
                }
                h.run_steps(5);
                let (_, fill, ink, checker) = h
                    .ctx
                    .data(|d| {
                        d.get_temp::<(egui::Rect, Color32, Color32, bool)>(egui::Id::unique(
                            "svg-preview-paint",
                        ))
                    })
                    .unwrap();
                assert!(!checker, "No checkerboard behind instructional/status text");
                let a = luminance(fill);
                let b = luminance(ink);
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "Actual rendered status colors require4.5:1, got{ratio}"
                );
                assert!(h.state().state.copy().is_none());
            }
        }
    }
}
