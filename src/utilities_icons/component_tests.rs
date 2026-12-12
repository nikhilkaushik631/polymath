//! Production component controls/state checks. Core-backed image fixtures; no fake emoji success.
use super::{model::*, workspace};
use polymath_icon_tools as icon_core;
#[path = "adapter.rs"]
mod adapter;
use egui::{Color32, FontId, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
fn pixels() -> icon_core::Raster {
    icon_core::Raster::new(
        8,
        4,
        (0..32)
            .flat_map(|i| {
                if i % 8 < 4 {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                }
            })
            .collect(),
    )
    .unwrap()
}
fn image() -> ImageDraft {
    ImageDraft {
        token: 7,
        name: "synthetic.png".into(),
        width: 8,
        height: 4,
    }
}
fn state(route: Route) -> State {
    let mut state = State::new(1, route);
    assert!(state.stage_image(1, 0, image()));
    state
}
fn prepared(state: &mut State) -> (Ticket, PreparedView, adapter::Retained) {
    let intent = state.request(false, adapter::validate).unwrap();
    adapter::prepare(
        intent,
        |id| {
            assert_eq!(id, 7);
            Ok(pixels())
        },
        &adapter::UnavailableText,
        &|| false,
    )
    .unwrap()
}
fn ready(state: &mut State, ctx: &egui::Context) -> adapter::Retained {
    let (t, v, r) = prepared(state);
    assert!(state.accept(ctx, t, Ok(v)));
    r
}
#[test]
fn defaults_match_core_and_routes_preserve_both_source_drafts() {
    for route in Route::ALL {
        let s = State::new(1, route);
        let request = Request {
            route,
            source: Source::Text(s.text.clone()),
            artwork: s.artwork.clone(),
        };
        assert_eq!(
            adapter::options(&request),
            icon_core::Options::for_route(adapter::core_route(route))
        );
    }
    let mut s = state(Route::Favicon);
    s.text.text = "AB".into();
    s.artwork.padding = 12;
    s.changed();
    for route in Route::ALL {
        s.select_route(route);
        assert_eq!(s.image.as_ref().unwrap().token, 7);
        assert_eq!(s.text.text, "AB");
        assert_eq!(s.artwork.padding, 12);
    }
    s.switch_source(SourceMode::Text);
    s.switch_source(SourceMode::Image);
    assert_eq!(s.text.text, "AB");
}
#[test]
fn stale_completion_retires_its_job_without_replacing_newer_artwork() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Favicon);
    let (t, v, _) = prepared(&mut s);
    s.artwork.padding = 10;
    s.changed();
    assert!(!s.accept(&ctx, t, Ok(v)));
    assert!(s.job.is_none());
    assert!(!s.export_enabled());
    let (n, v, _) = prepared(&mut s);
    assert!(!s.cancelled(t));
    assert_eq!(s.job, Some(n));
    assert!(s.accept(&ctx, n, Ok(v)));
}
#[test]
fn navigation_keeps_cancel_reachable_and_terminal_retires_original_route() {
    let mut s = state(Route::Favicon);
    let Intent::Prepare { ticket, .. } = s.request(false, adapter::validate).unwrap() else {
        panic!()
    };
    s.select_route(Route::App);
    assert_eq!(s.job, Some(ticket));
    assert!(s.cancel().is_some());
    assert!(s.job.is_some());
    assert!(s.request(false, adapter::validate).is_none());
    assert!(s.cancelled(ticket));
    assert_eq!(s.image.as_ref().unwrap().token, 7);
    assert!(s.request(false, adapter::validate).is_some());
}
#[test]
fn inactive_draft_and_option_edits_are_work_and_replacement_is_atomic() {
    let mut s = state(Route::Ico);
    s.text.text = "kept".into();
    s.changed();
    let revision = s.revision();
    let new = ImageDraft {
        token: 9,
        name: "replacement.png".into(),
        width: 4,
        height: 4,
    };
    assert!(s.stage_image(s.instance(), revision, new.clone()));
    assert_eq!(s.image.as_ref().unwrap().token, 7);
    s.pending = None;
    assert_eq!(s.text.text, "kept");
    assert!(s.stage_image(s.instance(), revision, new));
    assert!(s.replace_pending());
    assert_eq!(s.image.as_ref().unwrap().token, 9);
    assert_eq!(s.text.text, "kept");
    assert!(s.has_work());
    assert!(!s.stage_image(s.instance(), revision, image()));
    assert_eq!(s.image.as_ref().unwrap().token, 9);
}
#[test]
fn empty_ico_selection_blocks_export_without_reselecting_sizes() {
    let mut s = state(Route::Ico);
    s.artwork.ico_sizes.clear();
    s.changed();
    assert!(s.request(false, adapter::validate).is_none());
    assert!(s.error.as_deref().unwrap().contains("Select at least one"));
    assert!(s.artwork.ico_sizes.is_empty());
    assert!(s.job.is_none());
}
#[test]
fn grapheme_limit_keeps_clusters_and_unavailable_renderer_never_generates() {
    let mut s = State::new(1, Route::Text);
    s.text.text = "👩‍💻é🇮🇳A".into();
    s.changed();
    let original = s.text.text.clone();
    assert!(s.request(false, adapter::validate).is_none());
    assert!(s.job.is_none());
    assert_eq!(s.text.text, original);
    assert!(s.request(true, adapter::validate).is_some());
    let ticket = s.job.unwrap();
    s.cancelled(ticket);
    s.text.text.push('B');
    s.changed();
    assert!(s.request(true, adapter::validate).is_none());
    assert_eq!(s.text.text, format!("{original}B"));
}
#[test]
fn selected_opaque_entry_uses_its_real_pixels_and_keeps_artwork_alpha() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Favicon);
    s.artwork.shape = Shape::Square;
    let retained = ready(&mut s, &ctx);
    let ordinary = retained.prepared.preview(32, &|| false).unwrap();
    assert_eq!(ordinary.rgba[3], 0);
    let index = s
        .result()
        .unwrap()
        .entries
        .iter()
        .position(|e| e.name == "apple-touch-icon.png")
        .unwrap();
    let intent = s.preview_member(index).unwrap();
    let Intent::PreviewMember { ticket, source, .. } = &intent else {
        panic!()
    };
    let pixels = adapter::preview_member(&retained, &intent, &|| false).unwrap();
    assert_eq!(&pixels.rgba[..4], &[255, 216, 77, 255]);
    assert!(s.accept_member(
        &ctx,
        *ticket,
        *source,
        PreviewTarget::Entry(index),
        Ok(pixels)
    ));
    assert_eq!(
        s.member.as_ref().unwrap().target,
        PreviewTarget::Entry(index)
    );
    assert!(s.export_enabled());
    s.show_artwork();
    assert!(s.current());
}
#[test]
fn actual_entry_counts_and_exact_full_html_copy_are_not_preview_counts() {
    let ctx = egui::Context::default();
    for (route, count) in [
        (Route::Favicon, 10),
        (Route::Text, 10),
        (Route::Ico, 1),
        (Route::App, 19),
    ] {
        let mut s = state(route);
        let retained = ready(&mut s, &ctx);
        assert_eq!(s.result().unwrap().entries.len(), count);
        if route.website() {
            let Intent::Copy { text, .. } = s.copy().unwrap() else {
                panic!()
            };
            assert_eq!(text.as_ref(), retained.prepared.snippet.as_deref().unwrap());
            assert!(!text.ends_with('\n'));
        }
    }
}
#[test]
fn changed_options_disable_copy_save_and_invalid_colors_preserve_input() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Favicon);
    ready(&mut s, &ctx);
    assert!(s.copy().is_some());
    s.artwork.background = "not a color".into();
    s.changed();
    assert!(s.copy().is_none());
    assert!(s.save(Export::Package).is_none());
    assert!(s.request(false, adapter::validate).is_none());
    assert_eq!(s.artwork.background, "not a color");
}
fn theme(dark: bool) -> workspace::Theme {
    workspace::Theme {
        surface: Color32::from_gray(if dark { 35 } else { 255 }),
        canvas: Color32::from_gray(if dark { 22 } else { 250 }),
        ink: Color32::from_gray(if dark { 240 } else { 25 }),
        muted: Color32::from_gray(if dark { 172 } else { 102 }),
        outline: Color32::from_gray(if dark { 140 } else { 128 }),
        accent: Color32::from_rgb(112, 183, 190),
        on_accent: Color32::BLACK,
        error: if dark {
            Color32::from_rgb(255, 145, 145)
        } else {
            Color32::from_rgb(160, 30, 30)
        },
        body: FontId::proportional(13.0),
        heading: FontId::new(15.0, egui::FontFamily::Name("icon-semibold".into())),
        mono: FontId::monospace(12.0),
        dark,
    }
}
fn fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    defs.font_data.insert(
        "icon-inter".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../../reader/assets/fonts/Inter-Regular.ttf"
        ))
        .into(),
    );
    defs.families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "icon-inter".into());
    defs.font_data.insert(
        "icon-semibold".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../../reader/assets/fonts/Inter-SemiBold.ttf"
        ))
        .into(),
    );
    defs.families.insert(
        egui::FontFamily::Name("icon-semibold".into()),
        vec!["icon-semibold".into()],
    );
    ctx.set_fonts(defs);
    // Match eframe's native system-font fallback for popup glyphs. Keep the
    // missing-glyph assertion enabled; no replacement/tofu policy is installed.
    static SYSTEM_FONTS: std::sync::OnceLock<
        std::sync::Arc<egui_system_font_provider::SystemFontProvider>,
    > = std::sync::OnceLock::new();
    ctx.add_font_provider(
        SYSTEM_FONTS
            .get_or_init(|| {
                std::sync::Arc::new(egui_system_font_provider::SystemFontProvider::new())
            })
            .clone(),
    );
}
struct Fixture {
    state: State,
    narrow: bool,
    dark: bool,
    intents: Vec<Intent>,
}
fn fixture(route: Route, narrow: bool, dark: bool, result: bool) -> Harness<'static, Fixture> {
    let mut h = Harness::builder()
        .with_context_setup(fonts)
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .with_size(vec2(if narrow { 390.0 } else { 1280.0 }, 820.0))
        .build_ui_state(
            |ui, f: &mut Fixture| {
                egui::Frame::NONE
                    .inner_margin(egui::Margin {
                        left: if f.narrow { 12 } else { 16 },
                        right: if f.narrow { 12 } else { 16 },
                        top: 12,
                        bottom: 8,
                    })
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(f.state.route.title())
                                .font(FontId::new(
                                    20.0,
                                    egui::FontFamily::Name("icon-semibold".into()),
                                ))
                                .color(theme(f.dark).ink),
                        );
                    });
                let actions = egui::ScrollArea::vertical()
                    .id_salt("icon-fixture")
                    .show(ui, |ui| {
                        workspace::show(
                            ui,
                            &mut f.state,
                            &theme(f.dark),
                            &workspace::Frame {
                                narrow: f.narrow,
                                external_busy: false,
                                text_renderer_ready: false,
                                validate: adapter::validate,
                                color: adapter::color,
                            },
                        )
                    })
                    .inner;
                f.intents.extend(actions);
            },
            Fixture {
                state: state(route),
                narrow,
                dark,
                intents: Vec::new(),
            },
        );
    h.ctx.set_zoom_factor(1.25);
    if result {
        let ctx = h.ctx.clone();
        ready(&mut h.state_mut().state, &ctx);
    }
    h.run_steps(5);
    h
}
fn visible(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(8);
    let rect = h.get_by_role_and_label(role, label).rect();
    assert!(
        h.ctx.content_rect().expand(0.5).contains_rect(rect),
        "{label}: {rect:?}"
    );
}
#[test]
fn primary_export_and_cancel_fit_initial_narrow_and_desktop_viewports() {
    for route in Route::ALL {
        for narrow in [false, true] {
            for dark in [false, true] {
                let mut h = fixture(route, narrow, dark, true);
                let rect = h
                    .get_by_role_and_label(Role::Button, route.save_label())
                    .rect();
                assert!(
                    h.ctx.content_rect().expand(0.5).contains_rect(rect),
                    "{route:?} Save initially clipped {rect:?}"
                );
                h.state_mut()
                    .state
                    .request(false, adapter::validate)
                    .unwrap();
                h.run_steps(5);
                let rect = h.get_by_role_and_label(Role::Button, "Cancel").rect();
                assert!(
                    h.ctx.content_rect().expand(0.5).contains_rect(rect),
                    "{route:?} Cancel clipped {rect:?}"
                );
            }
        }
    }
}
#[test]
fn all_size_choices_and_color_fields_are_reachable_without_horizontal_overflow() {
    for dark in [false, true] {
        let mut h = fixture(Route::Ico, true, dark, true);
        for size in ICO_SIZES {
            visible(&mut h, Role::CheckBox, &format!("{size} px"));
        }
        for label in ["Square", "Rounded", "Circle"] {
            visible(&mut h, Role::Button, label);
        }
        visible(&mut h, Role::CheckBox, "Fill background");
        h.get_by_role_and_label(Role::CheckBox, "Fill background")
            .click();
        h.run_steps(5);
        visible(&mut h, Role::ColorWell, "Background");
    }
}
#[test]
fn clear_confirmation_keeps_preview_until_confirmed_and_preserves_on_keep() {
    let mut h = fixture(Route::Favicon, true, true, true);
    visible(&mut h, Role::Button, "Reset");
    h.get_by_role_and_label(Role::Button, "Reset").click();
    h.run_steps(6);
    assert!(h.state().state.result().is_some());
    visible(&mut h, Role::Button, "Keep work");
    h.get_by_role_and_label(Role::Button, "Keep work").click();
    h.run_steps(5);
    assert!(h.state().state.current());
    visible(&mut h, Role::Button, "Reset");
    h.get_by_role_and_label(Role::Button, "Reset").click();
    h.run_steps(5);
    visible(&mut h, Role::Button, "Clear icon workspace");
    h.get_by_role_and_label(Role::Button, "Clear icon workspace")
        .click();
    h.run_steps(5);
    assert!(h.state().state.image.is_none());
    assert!(h.state().state.results.is_empty());
}
#[test]
#[ignore = "Actual GPU prototype capture; parent owns compiler/runtime slot"]
fn capture_icon_workspace_four_profiles() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_ICON_CAPTURE_DIR").expect("explicit output directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir_all(&out).unwrap();
    let started = std::time::Instant::now();
    let mut images = Vec::new();
    let mut bytes = 0;
    for (profile, narrow, dark) in [
        ("desktop-light", false, false),
        ("desktop-dark", false, true),
        ("narrow-light", true, false),
        ("narrow-dark", true, true),
    ] {
        assert!(started.elapsed().as_secs() < 120);
        let mut h = fixture(Route::Favicon, narrow, dark, true);
        h.run_steps(8);
        let name = format!("{profile}-favicon-ready.png");
        let path = out.join(&name);
        assert!(!path.exists());
        h.render().unwrap().save(&path).unwrap();
        let n = std::fs::metadata(path).unwrap().len();
        bytes += n;
        assert!(bytes < 8 * 1024 * 1024);
        images.push(serde_json::json!({"file":name,"bytes":n,"profile":profile}));
    }
    let path = out.join("manifest.json");
    assert!(!path.exists());
    std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_individual_review","scope":"Artifact component only; actual core image pixels; no emoji, OS input, worker supervision or publication acceptance","scale":1.25,"bytes":bytes,"images":images})).unwrap()).unwrap();
}

#[test]
fn ico_frame_preview_has_actual_frame_dimensions_and_does_not_change_selection() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Ico);
    s.artwork.ico_sizes = ICO_SIZES.to_vec();
    s.changed();
    let retained = ready(&mut s, &ctx);
    let intent = s.preview_target(PreviewTarget::IcoFrame(256)).unwrap();
    let pixels = adapter::preview_member(&retained, &intent, &|| false).unwrap();
    assert_eq!((pixels.width, pixels.height), (256, 256));
    let Intent::PreviewSize {
        ticket,
        source,
        target,
        ..
    } = intent
    else {
        panic!()
    };
    assert!(s.accept_member(&ctx, ticket, source, target, Ok(pixels)));
    assert_eq!(s.artwork.ico_sizes, ICO_SIZES);
    assert!(s.export_enabled());
    assert!(s.preview_target(PreviewTarget::IcoFrame(128)).is_some());
}
#[test]
fn clear_active_source_preserves_inactive_draft_and_options() {
    let mut s = state(Route::Favicon);
    s.text.text = "AB".into();
    s.artwork.padding = 15;
    s.changed();
    s.confirm_clear_source = true;
    assert!(s.clear_source());
    assert!(s.image.is_none());
    assert_eq!(s.text.text, "AB");
    assert_eq!(s.artwork.padding, 15);
    assert!(s.has_work());
}
#[test]
fn text_controls_remain_editable_while_renderer_capability_is_pending() {
    let mut h = fixture(Route::Text, true, true, false);
    visible(&mut h, Role::Button, "Letter / emoji");
    h.get_by_role_and_label(Role::Button, "Letter / emoji")
        .click();
    h.run_steps(5);
    visible(&mut h, Role::TextInput, "Letter or emoji");
    visible(&mut h, Role::ColorWell, "Text color");
    visible(&mut h, Role::Slider, "Weight");
    visible(&mut h, Role::Button, "Update preview");
    h.get_by_role_and_label(Role::Button, "Update preview")
        .click();
    h.run_steps(5);
    assert!(h.state().state.job.is_none());
    assert!(
        h.state()
            .state
            .error
            .as_deref()
            .unwrap()
            .contains("unavailable")
    );
}

#[test]
fn ico_display_frame_order_matches_ascending_export_even_for_unsorted_input() {
    let ctx = egui::Context::default();
    let mut s = state(Route::Ico);
    s.artwork.ico_sizes = vec![256, 16, 48];
    s.changed();
    ready(&mut s, &ctx);
    assert_eq!(s.result().unwrap().entries[0].frames, vec![16, 48, 256]);
}

#[test]
fn narrow_artwork_precedes_collapsed_files_and_long_rows_stay_inside_viewport() {
    for dark in [false, true] {
        let mut h = fixture(Route::Favicon, true, dark, true);
        let shaping = h.get_by_role_and_label(Role::Button, "Rounded").rect();
        let files = h
            .get_by_role_and_label(Role::DisclosureTriangle, "Package files")
            .rect();
        assert!(
            shaping.top() < files.top(),
            "Artwork must precede the file list on narrow screens"
        );
        assert!(
            h.ctx
                .data(|d| d
                    .get_temp::<Vec<(String, egui::Rect)>>(egui::Id::unique("icon-package-rows")))
                .unwrap_or_default()
                .is_empty(),
            "File list initially collapsed"
        );
        visible(&mut h, Role::DisclosureTriangle, "Package files");
        h.get_by_role_and_label(Role::DisclosureTriangle, "Package files")
            .click();
        h.run_steps(20);
        let rows = h
            .ctx
            .data(|d| {
                d.get_temp::<Vec<(String, egui::Rect)>>(egui::Id::unique("icon-package-rows"))
            })
            .unwrap();
        assert!(
            rows.iter()
                .any(|(name, _)| name == "android-chrome-512x512.png")
        );
        let viewport = h.ctx.content_rect();
        for (name, rect) in rows {
            assert!(
                rect.left() >= viewport.left() + 11.5 && rect.right() <= viewport.right() - 11.5,
                "{name} escaped horizontal gutters: {rect:?}"
            );
        }
    }
}

/// Exercise the actual Service wrapper, not just the stateless leaf. The host's
/// overlay eligibility remains true while this workspace owns a local popup.
#[test]
fn native_color_popup_keeps_its_controls_enabled_and_foreign_overlay_blocks_actions() {
    use egui_kittest::kittest::NodeT;
    struct NativeFixture {
        service: super::Service,
        interaction: bool,
    }
    impl eframe::App for NativeFixture {
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            self.service
                .show(ui, frame, "text-favicon", false, false, self.interaction);
        }
    }
    let mut h = Harness::builder()
        .with_size(vec2(1100.0, 850.0))
        .with_context_setup(|ctx| {
            fonts(ctx);
            crate::ui_kit::apply_app_theme(ctx, false);
            ctx.set_zoom_factor(1.25);
        })
        .build_eframe(|_| NativeFixture {
            service: super::Service::default(),
            interaction: true,
        });
    h.run_steps(4);
    h.get_by_role_and_label(Role::ColorWell, "Text color")
        .scroll_to_me();
    h.run_steps(8);
    h.get_by_role_and_label(Role::ColorWell, "Text color")
        .click();
    h.run_steps(8);
    assert!(egui::Popup::is_any_open(&h.ctx));
    let done = h.get_by_role_and_label(Role::Button, "Done");
    assert!(
        !done.accesskit_node().is_disabled(),
        "an icon-owned popup must stay interactive"
    );
    done.click();
    h.run_steps(4);
    assert!(!egui::Popup::is_any_open(&h.ctx));
    let before = h.state().service.test_state().unwrap().text.text.clone();
    h.state_mut().interaction = false;
    h.run_steps(4);
    assert!(
        h.get_by_role_and_label(Role::TextInput, "Letter or emoji")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.get_by_role_and_label(Role::Button, "Update preview")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(h.state().service.test_state().unwrap().text.text, before);
    assert!(!h.state().service.busy());
}
