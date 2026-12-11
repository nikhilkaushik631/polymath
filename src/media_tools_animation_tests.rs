//! Synthetic animation controls and GPU fixtures. No file dialogs, decoders or players run.
use super::tests::{Fixture, fixture, info};
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
const IDS: [&str; 3] = ["gif-frames", "gif-maker-media", "video-to-gif"];

fn animation_fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut h = fixture(width, height, dark);
    h.ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(10.0, 10.0);
        s.spacing.button_padding = vec2(12.0, 8.0);
        s.spacing.interact_size.y = 44.0;
    });
    h.ctx.set_zoom_factor(1.25);
    h.run_steps(3);
    h
}
fn populate(h: &mut Harness<'_, Fixture>, id: &str) {
    h.state_mut().tools = MediaTools::default();
    h.state_mut().tools.select(id).unwrap();
    if id == "gif-maker-media" {
        h.state_mut()
            .tools
            .add_paths(vec![
                PathBuf::from("first-image.png"),
                PathBuf::from("second-image.png"),
                PathBuf::from("first-image.png"),
            ])
            .unwrap();
    } else {
        let path = PathBuf::from(if id == "gif-frames" {
            "synthetic-animation.gif"
        } else {
            "synthetic-video.mp4"
        });
        let mut metadata = info(path.to_str().unwrap(), 2.0);
        metadata.streams.retain(|s| s.kind == "video");
        if id == "gif-frames" {
            metadata.container = "gif".into();
            metadata.streams[0].codec = "gif".into();
        }
        h.state_mut().tools.sources.push(Source {
            path,
            info: Some(metadata),
        });
        h.state_mut().tools.use_source_duration();
    }
    h.ctx.memory_mut(|m| m.data.clear());
    h.run_steps(3);
}
fn scroll(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(4);
}
fn action(id: &str) -> &'static str {
    if id == "gif-frames" {
        "Save frame…"
    } else {
        "Save GIF…"
    }
}
fn control(id: &str) -> (Role, &'static str) {
    match id {
        "gif-frames" => (Role::ComboBox, "Save frames"),
        "gif-maker-media" => (Role::Slider, "Frame delay (ms)"),
        _ => (Role::Slider, "Frame rate (fps)"),
    }
}
fn seed_preview(h: &mut Harness<'_, Fixture>, id: &str) {
    let extraction = id == "gif-frames";
    let delays = if extraction { [0, 1, 10] } else { [10, 10, 10] };
    let colors = [[220, 65, 60, 255], [30, 140, 110, 255], [40, 95, 205, 255]];
    let preview = core::AnimationPreview {
        summary: core::AnimationSummary {
            width: 48,
            height: 32,
            frame_count: 3,
            duration_cs: delays.iter().map(|x| u64::from(*x)).sum(),
            loop_forever: true,
            source_count: if id == "gif-maker-media" { 3 } else { 1 },
        },
        truncated: false,
        frames: delays
            .into_iter()
            .enumerate()
            .map(|(index, delay_cs)| core::AnimationPreviewFrame {
                width: 48,
                height: 32,
                rgba: colors[index].repeat(48 * 32),
                delay_cs,
                index,
            })
            .collect(),
    };
    let info = if extraction {
        Some(core::GifInfo {
            width: 48,
            height: 32,
            frame_count: 3,
            duration_cs: 11,
            loop_count: Some(2),
            frames: delays
                .into_iter()
                .enumerate()
                .map(|(index, delay_cs)| core::GifFrameInfo {
                    index,
                    delay_cs,
                    timestamp_cs: [0, 0, 1][index],
                    left: 0,
                    top: 0,
                    width: 48,
                    height: 32,
                    disposal: 1,
                })
                .collect(),
        })
    } else {
        None
    };
    let key = h.state().tools.animation_key();
    let ctx = h.ctx.clone();
    h.state_mut()
        .tools
        .receive_animation(key, preview, info, &ctx);
    h.run_steps(3);
}
fn seed_result(h: &mut Harness<'_, Fixture>, id: &str) {
    seed_preview(h, id);
    let extension = if id == "gif-frames" { "png" } else { "gif" };
    let output = PathBuf::from(format!("synthetic-animation-result.{extension}"));
    let mut metadata = info(output.to_str().unwrap(), 0.3);
    metadata.container = extension.into();
    metadata.streams.retain(|s| s.kind == "video");
    metadata.streams[0].codec = extension.into();
    metadata.streams[0].width = Some(48);
    metadata.streams[0].height = Some(32);
    metadata.tags.insert(
        "frame_count".into(),
        if id == "gif-frames" { "1" } else { "3" }.into(),
    );
    h.state_mut().tools.result = Some(core::Report {
        output,
        info: metadata,
        source_count: if id == "gif-maker-media" { 3 } else { 1 },
        warnings: vec![],
    });
    h.run_steps(3);
}

#[test]
fn animation_preview_is_explicit_scrubbing_stops_playback_and_settings_invalidate() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = animation_fixture(width, height, dark);
        for id in IDS {
            populate(&mut h, id);
            seed_preview(&mut h, id);
            assert!(!h.state().tools.animation.playing);
            scroll(&mut h, Role::Button, "Play");
            h.get_by_role_and_label(Role::Button, "Play").click();
            h.run_steps(2);
            assert!(h.state().tools.animation.playing);
            assert!(!h.state().tools.is_busy());
            h.get_by_role_and_label(Role::Button, "Pause").click();
            h.run_steps(2);
            assert!(!h.state().tools.animation.playing);
            h.state_mut().tools.animation.current_frame = 0;
            scroll(&mut h, Role::Slider, "Preview frame");
            h.get_by_role_and_label(Role::Slider, "Preview frame")
                .focus();
            h.run_steps(2);
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(3);
            assert_eq!(h.state().tools.animation.current_frame, 1);
            assert!(!h.state().tools.animation.playing);
            if id == "gif-frames" {
                h.state_mut()
                    .tools
                    .configure(
                        serde_json::json!({"gif_frame_index":2,"gif_extract_mode":"current"}),
                    )
                    .unwrap();
                h.run_steps(3);
                assert!(
                    h.state().tools.animation.preview.is_some(),
                    "Selecting an export frame should preserve the decoded animation"
                );
                assert!(matches!(
                    h.state().tools.animation_request().unwrap().operation,
                    core::AnimationOperation::Extract {
                        mode: core::GifExtractMode::Current { index: 2 }
                    }
                ));
            } else {
                h.state_mut()
                    .tools
                    .configure(if id == "gif-maker-media" {
                        serde_json::json!({"gif_delay_ms":200})
                    } else {
                        serde_json::json!({"gif_video_fps":12})
                    })
                    .unwrap();
                h.run_steps(3);
                assert!(h.state().tools.animation.preview.is_none());
                assert!(!h.state().tools.animation.playing);
            }
        }
    }
}

#[test]
fn animation_configuration_is_atomic_and_dispatch_keeps_exact_options() {
    let mut h = animation_fixture(1100.0, 780.0, false);
    populate(&mut h, "gif-maker-media");
    let before = h.state().tools.inspect()["parameters"].clone();
    for invalid in [
        serde_json::json!({"gif_width":12}),
        serde_json::json!({"gif_width":4097,"gif_height":2}),
        serde_json::json!({"gif_width":3000,"gif_height":3000}),
        serde_json::json!({"gif_delay_ms":25}),
        serde_json::json!({"gif_video_fps":31}),
        serde_json::json!({"gif_source_order":[0,0,1]}),
        serde_json::json!({"gif_active_index":3}),
        serde_json::json!({"gif_background":[1,2,300]}),
    ] {
        assert!(h.state_mut().tools.configure(invalid).is_err());
        assert_eq!(h.state().tools.inspect()["parameters"], before);
    }
    h.state_mut().tools.configure(serde_json::json!({"gif_width":12,"gif_height":9,"gif_fit":"fill","gif_delay_ms":250,"gif_loop_forever":false,"gif_quality":"best","gif_background":[20,40,60]})).unwrap();
    match h.state().tools.animation_request().unwrap().operation {
        core::AnimationOperation::Images { options } => {
            assert_eq!(
                (options.width, options.height, options.delay_ms),
                (12, 9, 250)
            );
            assert_eq!(options.background, [20, 40, 60]);
            assert_eq!(options.fit, core::GifFit::Fill);
            assert!(!options.loop_forever);
            assert!(matches!(options.quality, core::GifQuality::Best));
        }
        _ => panic!("Images routed through wrong engine"),
    }
    populate(&mut h, "video-to-gif");
    h.state_mut().tools.configure(serde_json::json!({"gif_video_start":0.125,"gif_video_end":1.625,"gif_video_width":13,"gif_video_fps":3})).unwrap();
    match h.state().tools.animation_request().unwrap().operation {
        core::AnimationOperation::Video { options } => {
            assert_eq!(options.start, 0.125);
            assert_eq!(options.end, Some(1.625));
            assert_eq!((options.width, options.fps), (13, 3));
        }
        _ => panic!("Video routed through wrong engine"),
    }
}

#[test]
fn animation_duplicate_queue_reorders_without_silent_deduplication_and_busy_edits_block() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = animation_fixture(width, height, dark);
        populate(&mut h, "gif-maker-media");
        seed_preview(&mut h, "gif-maker-media");
        assert_eq!(h.state().tools.animation.images.len(), 3);
        let label = "2. second-image.png";
        scroll(&mut h, Role::Button, label);
        h.get_by_role_and_label(Role::Button, label).click();
        h.run_steps(3);
        assert_eq!(h.state().tools.animation.active_image, 1);
        h.query_all_by_role_and_label(Role::Button, "Move up")
            .find(|n| !n.accesskit_node().is_disabled())
            .unwrap()
            .scroll_to_me();
        h.run_steps(3);
        h.query_all_by_role_and_label(Role::Button, "Move up")
            .find(|n| !n.accesskit_node().is_disabled())
            .unwrap()
            .click();
        h.run_steps(3);
        assert_eq!(
            h.state().tools.animation.images,
            vec![
                PathBuf::from("second-image.png"),
                PathBuf::from("first-image.png"),
                PathBuf::from("first-image.png")
            ]
        );
        assert_eq!(h.state().tools.animation.active_image, 0);
        assert!(h.state().tools.animation.preview.is_none());
        let paths = h.state().tools.animation.images.clone();
        let (tx, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        h.state_mut().tools.job = Some(Job {
            cancel: cancel.clone(),
            receiver,
        });
        h.run_steps(3);
        for label in [
            "Move up",
            "Move down",
            "Remove",
            "Clear images",
            "Add images…",
        ] {
            for n in h.query_all_by_role_and_label(Role::Button, label) {
                assert!(n.accesskit_node().is_disabled());
            }
        }
        assert!(
            h.state_mut()
                .tools
                .configure(serde_json::json!({"gif_source_order":[2,1,0]}))
                .is_err()
        );
        assert!(
            h.state_mut()
                .tools
                .add_paths(vec![PathBuf::from("third.png")])
                .is_err()
        );
        assert!(h.state_mut().tools.clear_queue().is_err());
        let cancel_button = h.get_by_role_and_label(Role::Button, "Cancel task");
        assert!(h.ctx.content_rect().contains_rect(cancel_button.rect()));
        cancel_button.click();
        h.run_steps(3);
        assert!(cancel.load(Ordering::Relaxed));
        assert_eq!(h.state().tools.animation.images, paths);
        tx.send(Event::Finished).unwrap();
        h.run_steps(3);
    }
}

fn dropdown(h: &mut Harness<'_, Fixture>, label: &str) {
    scroll(h, Role::ComboBox, label);
    h.get_by_role_and_label(Role::ComboBox, label).click();
    h.run_steps(3);
    assert!(egui::Popup::is_any_open(&h.ctx));
    let layer = h
        .ctx
        .data(|d| d.get_temp::<egui::Id>(egui::Id::unique(("media-dropdown-layer", label))))
        .expect("animation popup layer");
    let rect = h
        .ctx
        .memory(|m| m.area_rect(layer))
        .expect("animation popup bounds");
    assert!(h.ctx.content_rect().contains_rect(rect), "{label}");
}
const MENUS: [(&str, &str, &str); 6] = [
    ("gif-frames", "Save frames", "mode"),
    ("gif-maker-media", "Image placement", "placement"),
    ("gif-maker-media", "Playback loop", "loop"),
    ("gif-maker-media", "Palette quality", "quality"),
    ("video-to-gif", "Playback loop", "loop"),
    ("video-to-gif", "Palette quality", "quality"),
];
#[test]
fn animation_menus_escape_preserves_settings_and_actions_remain_bounded() {
    let mut h = animation_fixture(360.0, 640.0, true);
    for (id, label, _) in MENUS {
        populate(&mut h, id);
        let before = h.state().tools.inspect()["parameters"].clone();
        dropdown(&mut h, label);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert_eq!(h.state().tools.inspect()["parameters"], before);
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_role_and_label(Role::Button, action(id)).rect())
        );
    }
}

fn background_picker(h: &mut Harness<'_, Fixture>) {
    scroll(h, Role::ColorWell, "Background hex");
    h.get_by_role_and_label(Role::ColorWell, "Background hex")
        .click();
    h.run_steps(4);
    assert!(egui::Popup::is_any_open(&h.ctx));
    let rect = h
        .ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::unique((
                "media-waveform-color-popup",
                "Background",
            )))
        })
        .expect("background picker geometry");
    assert!(h.ctx.content_rect().expand(0.5).contains_rect(rect));
    assert!(
        h.ctx
            .content_rect()
            .contains_rect(h.get_by_role_and_label(Role::Button, "Done").rect())
    );
}

#[test]
fn animation_narrow_preview_controls_fit_and_background_picker_dismisses_without_mutation() {
    let mut h = animation_fixture(360.0, 640.0, true);
    for id in IDS {
        populate(&mut h, id);
        seed_preview(&mut h, id);
        scroll(&mut h, Role::Slider, "Preview frame");
        let slider = h
            .get_by_role_and_label(Role::Slider, "Preview frame")
            .rect();
        let play = h.get_by_role_and_label(Role::Button, "Play").rect();
        let numeric = h
            .query_all_by_role(Role::SpinButton)
            .find(|n| {
                (n.rect().center().y - slider.center().y).abs() < 10.0
                    && n.rect().left() >= slider.left()
            })
            .expect("preview frame numeric control")
            .rect();
        for rect in [slider, play, numeric] {
            assert!(h.ctx.content_rect().contains_rect(rect), "{id}: {rect:?}");
            assert!(
                rect.height() >= 43.5,
                "{id}: undersized preview target {rect:?}"
            );
        }
        let footer = h.get_by_role_and_label(Role::Button, action(id)).rect();
        assert!(slider.bottom() <= footer.top() && play.bottom() <= footer.top());
        assert!(!h.state().tools.animation.playing);
        assert!(!h.state().tools.is_busy());
    }
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = animation_fixture(width, height, dark);
        populate(&mut h, "gif-maker-media");
        let before = h.state().tools.inspect()["parameters"].clone();
        background_picker(&mut h);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert_eq!(h.state().tools.inspect()["parameters"], before);
        background_picker(&mut h);
        h.get_by_role_and_label(Role::Button, "Done").click();
        h.run_steps(3);
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert_eq!(h.state().tools.inspect()["parameters"], before);
    }
}

fn capture(
    h: &mut Harness<'_, Fixture>,
    output: &std::path::Path,
    profile: &str,
    id: &str,
    state: &str,
    rows: &mut Vec<serde_json::Value>,
    total: &mut u64,
) {
    let name = format!("{profile}-{id}-{state}.png");
    let path = output.join(&name);
    h.render().unwrap().save(&path).unwrap();
    let bytes = std::fs::metadata(path).unwrap().len();
    *total += bytes;
    assert!(*total <= 6 * 1024 * 1024);
    rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":state,"bytes":bytes,"review":"pending"}));
}
#[test]
#[ignore = "Bounded synthetic animation GPU states; set MEDIA_ANIMATION_CAPTURE_DIR"]
fn media_animation_layout_captures() {
    let output =
        PathBuf::from(std::env::var_os("MEDIA_ANIMATION_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&output).unwrap();
    let filter = std::env::var("MEDIA_TOOL_CAPTURE_PROFILE").ok();
    assert!(
        filter
            .as_deref()
            .is_none_or(|p| matches!(p, "desktop-light" | "narrow-dark"))
    );
    let mut rows = Vec::new();
    let mut total = 0;
    for (profile, width, height, dark) in [
        ("desktop-light", 1100.0, 780.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        if filter.as_deref().is_some_and(|p| p != profile) {
            continue;
        }
        let mut h = animation_fixture(width, height, dark);
        for id in IDS {
            for state in ["top", "controls", "preview", "result", "error", "busy"] {
                populate(&mut h, id);
                let mut finish = None;
                match state {
                    "controls" => {
                        let (role, label) = control(id);
                        scroll(&mut h, role, label);
                    }
                    "preview" => {
                        seed_preview(&mut h, id);
                        scroll(&mut h, Role::Slider, "Preview frame");
                    }
                    "result" => {
                        seed_result(&mut h, id);
                        scroll(&mut h, Role::Button, "Open result");
                    }
                    "error" => {
                        h.state_mut().tools.notice=Some("The destination already exists. Choose a new filename; source files have not changed.".into());
                        h.run_steps(3);
                        h.get_by_label("Task needs attention").scroll_to_me();
                        h.run_steps(3);
                    }
                    "busy" => {
                        let (tx, receiver) = mpsc::channel();
                        h.state_mut().tools.job = Some(Job {
                            cancel: Arc::new(AtomicBool::new(false)),
                            receiver,
                        });
                        h.state_mut().tools.status = "Preparing synthetic animation…".into();
                        finish = Some(tx);
                        h.run_steps(3);
                    }
                    _ => {}
                }
                let label = if state == "busy" {
                    "Cancel task"
                } else {
                    action(id)
                };
                let button = h.get_by_role_and_label(Role::Button, label);
                assert!(h.ctx.content_rect().contains_rect(button.rect()));
                assert!(button.rect().height() >= if width < 600.0 { 43.5 } else { 35.5 });
                capture(&mut h, &output, profile, id, state, &mut rows, &mut total);
                if let Some(tx) = finish {
                    tx.send(Event::Finished).unwrap();
                    h.run_steps(3);
                }
            }
        }
        for (id, label, suffix) in MENUS {
            populate(&mut h, id);
            dropdown(&mut h, label);
            capture(
                &mut h,
                &output,
                profile,
                id,
                &format!("{suffix}-popup"),
                &mut rows,
                &mut total,
            );
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
        populate(&mut h, "gif-maker-media");
        h.state_mut().tools.clear_queue().unwrap();
        h.run_steps(3);
        capture(
            &mut h,
            &output,
            profile,
            "gif-maker-media",
            "empty",
            &mut rows,
            &mut total,
        );
        populate(&mut h, "gif-frames");
        seed_preview(&mut h, "gif-frames");
        h.state_mut()
            .tools
            .configure(serde_json::json!({"gif_extract_mode":"all"}))
            .unwrap();
        h.run_steps(3);
        scroll(&mut h, Role::ComboBox, "Save frames");
        assert!(
            h.ctx.content_rect().contains_rect(
                h.get_by_role_and_label(Role::Button, "Save frames ZIP…")
                    .rect()
            )
        );
        capture(
            &mut h,
            &output,
            profile,
            "gif-frames",
            "all-zip",
            &mut rows,
            &mut total,
        );
        for (id, state, parameters, label) in [
            (
                "gif-maker-media",
                "manual-canvas",
                serde_json::json!({"gif_width":640,"gif_height":480}),
                "Canvas height (px)",
            ),
            (
                "video-to-gif",
                "explicit-end",
                serde_json::json!({"gif_video_start":0.25,"gif_video_end":1.75}),
                "End (mm:ss)",
            ),
            (
                "video-to-gif",
                "explicit-width",
                serde_json::json!({"gif_video_width":320}),
                "Output width (px)",
            ),
        ] {
            populate(&mut h, id);
            h.state_mut().tools.configure(parameters).unwrap();
            h.run_steps(3);
            scroll(&mut h, Role::SpinButton, label);
            assert!(
                h.ctx
                    .content_rect()
                    .contains_rect(h.get_by_role_and_label(Role::SpinButton, label).rect())
            );
            capture(&mut h, &output, profile, id, state, &mut rows, &mut total);
        }
        populate(&mut h, "gif-maker-media");
        background_picker(&mut h);
        capture(
            &mut h,
            &output,
            profile,
            "gif-maker-media",
            "background-popup",
            &mut rows,
            &mut total,
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }
    assert_eq!(rows.len(), if filter.is_some() { 30 } else { 60 });
    let manifest = filter
        .map(|p| format!("animation-manifest-{p}.json"))
        .unwrap_or_else(|| "animation-manifest.json".into());
    std::fs::write(output.join(manifest),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic components only; no native dialogs, decoding, playback or package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
}
