//! Independent finish-tool interactions and bounded synthetic visual states.
use super::tests::{Fixture, fixture, info};
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
const IDS: [&str; 3] = ["reverse-audio", "remove-silence", "noise-generator"];
fn finish_fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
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
fn audio_info(name: &str, channels: u32, rate: u32, duration: f64) -> core::MediaInfo {
    let mut data = info(name, duration);
    data.container = "wav".into();
    data.streams.retain(|s| s.kind == "audio");
    let s = &mut data.streams[0];
    s.index = 0;
    s.codec = "pcm_s16le".into();
    s.sample_rate = Some(rate);
    s.channels = Some(channels);
    s.sample_format = Some("s16".into());
    s.bits_per_sample = Some(16);
    s.bits_per_raw_sample = Some(16);
    s.channel_layout = Some(if channels == 1 { "mono" } else { "stereo" }.into());
    s.bit_rate = Some(u64::from(rate * channels * 16));
    data.bit_rate = s.bit_rate;
    data.size_bytes = (duration * f64::from(rate * channels * 2)).round() as u64 + 44;
    data
}
fn populate(h: &mut Harness<'_, Fixture>, id: &str) {
    h.state_mut().tools = MediaTools::default();
    h.state_mut().tools.select(id).unwrap();
    if !h.state().tools.is_generator() {
        let source = PathBuf::from("synthetic-audio.wav");
        h.state_mut().tools.sources.push(Source {
            path: source.clone(),
            info: Some(audio_info(source.to_str().unwrap(), 2, 44100, 12.0)),
        });
        h.state_mut().tools.use_source_duration();
    }
    h.ctx.memory_mut(|m| m.data.clear());
    h.run_steps(3);
}

fn control(id: &str) -> (Role, &'static str) {
    match id {
        "reverse-audio" => (Role::ComboBox, "WAV precision"),
        "remove-silence" => (Role::Slider, "Quiet threshold (dBFS)"),
        "noise-generator" => (Role::ComboBox, "Noise color"),
        _ => unreachable!(),
    }
}
fn scroll(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(4);
}
fn seed_result(h: &mut Harness<'_, Fixture>, id: &str) {
    let generated = id == "noise-generator";
    let output = PathBuf::from("synthetic-finished.wav");
    let mut metadata = audio_info(
        "synthetic-finished.wav",
        if generated { 1 } else { 2 },
        if generated { 48000 } else { 44100 },
        if id == "reverse-audio" { 12.0 } else { 10.0 },
    );
    if !generated {
        for (key, value) in [
            ("original_duration_seconds", "12"),
            (
                "output_duration_seconds",
                if id == "reverse-audio" { "12" } else { "10" },
            ),
            (
                "full_output_duration_seconds",
                if id == "reverse-audio" { "12" } else { "10" },
            ),
            (
                "removed_seconds",
                if id == "reverse-audio" { "0" } else { "2" },
            ),
            (
                "removed_regions",
                if id == "reverse-audio" { "0" } else { "3" },
            ),
        ] {
            metadata.tags.insert(key.into(), value.into());
        }
    }
    h.state_mut().tools.result = Some(core::Report {
        output,
        info: metadata,
        source_count: if generated { 0 } else { 1 },
        warnings: vec![],
    });
    h.run_steps(3);
}

#[test]
fn finish_dispatch_is_atomic_and_preserves_whole_stream_parameters() {
    let mut h = finish_fixture(1100.0, 780.0, false);
    for id in &IDS[..2] {
        populate(&mut h, id);
        h.state_mut().tools.configure(serde_json::json!({"silence_threshold_dbfs":-36,"silence_minimum_ms":123,"silence_padding_ms":17,"wav_encoding":"float32"})).unwrap();
        match h.state().tools.export_request(PathBuf::new()).unwrap() {
            audio_lab::ExportRequest::Finish(request) => {
                assert_eq!(request.source, PathBuf::from("synthetic-audio.wav"));
                assert_eq!(request.wav_encoding, core::WavEncoding::Float32);
                assert_eq!(request.silence.threshold_dbfs, -36.0);
                assert_eq!(request.silence.minimum_ms, 123);
                assert_eq!(request.silence.padding_ms, 17);
                assert!(matches!(
                    (id, request.kind),
                    (&"reverse-audio", core::FinishKind::Reverse)
                        | (&"remove-silence", core::FinishKind::RemoveSilence)
                ));
            }
            _ => panic!("finish tool dispatched through a generic audio pipeline"),
        }
        let before = h.state().tools.inspect()["parameters"].clone();
        for invalid in [
            serde_json::json!({"silence_threshold_dbfs":-36.5}),
            serde_json::json!({"silence_minimum_ms":9}),
            serde_json::json!({"silence_padding_ms":1001}),
            serde_json::json!({"silence_threshold_dbfs":-20,"silence_minimum_ms":10001}),
        ] {
            assert!(h.state_mut().tools.configure(invalid).is_err());
            assert_eq!(h.state().tools.inspect()["parameters"], before);
        }
    }
}

#[test]
fn silence_keyboard_edits_invalidate_result_without_changing_sources_or_starting_work() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = finish_fixture(width, height, dark);
        for (label, key) in [
            ("Quiet threshold (dBFS)", "silence_threshold_dbfs"),
            ("Minimum quiet time (ms)", "silence_minimum_ms"),
            ("Padding (ms)", "silence_padding_ms"),
        ] {
            populate(&mut h, "remove-silence");
            seed_result(&mut h, "remove-silence");
            scroll(&mut h, Role::Button, "Open result");
            assert!(
                h.ctx.content_rect().contains_rect(
                    h.get_by_label("Removed 2.00 seconds across 3 pauses.")
                        .rect()
                )
            );
            let before = h.state().tools.inspect();
            scroll(&mut h, Role::Slider, label);
            h.get_by_role_and_label(Role::Slider, label).focus();
            h.run_steps(2);
            assert!(
                h.state().tools.result.is_some(),
                "focus alone discarded the result"
            );
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(3);
            let after = h.state().tools.inspect();
            assert!(
                after["parameters"][key].as_f64().unwrap()
                    > before["parameters"][key].as_f64().unwrap(),
                "{label}"
            );
            let mut unchanged = after["parameters"].clone();
            unchanged[key] = before["parameters"][key].clone();
            assert_eq!(
                unchanged, before["parameters"],
                "a different setting changed with {label}"
            );
            assert_eq!(after["sources"], before["sources"]);
            assert_eq!(after["active_index"], before["active_index"]);
            assert!(after["result"].is_null(), "stale result survived {label}");
            assert!(!h.state().tools.is_busy());
            assert_eq!(after["playback_busy"], false);
        }
    }
}

#[test]
fn noise_exact_seed_and_source_free_actions_do_not_autoplay() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = finish_fixture(width, height, dark);
        populate(&mut h, "noise-generator");
        assert_eq!(h.state().tools.inspect()["required_sources"], 0);
        for label in ["Add files…", "Inspect media", "Open source"] {
            assert!(h.query_by_role_and_label(Role::Button, label).is_none());
        }
        h.state_mut()
            .tools
            .configure(
                serde_json::json!({"generator_noise_seed":u64::MAX,"generator_noise_color":"pink"}),
            )
            .unwrap();
        let request = h.state().tools.generate_request(PathBuf::new()).unwrap();
        assert_eq!(request.options.noise_seed, u64::MAX);
        assert!(matches!(
            request.options.noise_color,
            core::NoiseColor::Pink
        ));
        h.get_by_label("Advanced").scroll_to_me();
        h.run_steps(3);
        h.get_by_label("Advanced").click();
        h.run_steps(3);
        scroll(&mut h, Role::TextInput, "Seed");
        h.get_by_role_and_label(Role::TextInput, "Seed").focus();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_by_role_and_label(Role::TextInput, "Seed")
            .type_text("18446744073709551615");
        h.run_steps(3);
        assert_eq!(
            h.state()
                .tools
                .generate_request(PathBuf::new())
                .unwrap()
                .options
                .noise_seed,
            u64::MAX
        );
        h.state_mut().tools.lab.noise_seed_draft = "18446744073709551616".into();
        h.run_steps(3);
        assert!(h.state().tools.generate_request(PathBuf::new()).is_err());
        assert!(h.state_mut().tools.play_selection().is_err());
        assert!(!h.state().tools.is_busy());
        assert_eq!(h.state().tools.inspect()["playback_busy"], false);
        assert!(
            h.get_by_role_and_label(Role::Button, "Save WAV…")
                .accesskit_node()
                .is_disabled()
        );
        assert!(
            h.get_by_role_and_label(Role::Button, "Play")
                .accesskit_node()
                .is_disabled()
        );
    }
}

#[test]
fn finish_busy_controls_and_cancel_preserve_settings() {
    let mut h = finish_fixture(360.0, 640.0, true);
    for id in IDS {
        populate(&mut h, id);
        let before = h.state().tools.inspect()["parameters"].clone();
        let (tx, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        h.state_mut().tools.job = Some(Job {
            cancel: cancel.clone(),
            receiver,
        });
        h.run_steps(3);
        let (role, label) = control(id);
        scroll(&mut h, role, label);
        assert!(
            h.get_by_role_and_label(role, label)
                .accesskit_node()
                .is_disabled()
        );
        assert!(
            h.state_mut()
                .tools
                .configure(serde_json::json!({"silence_padding_ms":25}))
                .is_err()
        );
        let button = h.get_by_role_and_label(Role::Button, "Cancel task");
        assert!(h.ctx.content_rect().contains_rect(button.rect()));
        button.click();
        h.run_steps(3);
        assert!(cancel.load(Ordering::Relaxed));
        assert_eq!(h.state().tools.inspect()["parameters"], before);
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
        .data(|data| data.get_temp::<egui::Id>(egui::Id::unique(("media-dropdown-layer", label))))
        .expect("lab dropdown layer recorded");
    let rect = h
        .ctx
        .memory(|memory| memory.area_rect(layer))
        .expect("lab dropdown bounds");
    assert!(
        h.ctx.content_rect().contains_rect(rect),
        "{label}: popup outside viewport"
    );
}

#[test]
fn finish_menus_fit_and_escape_keeps_parameters() {
    let mut h = finish_fixture(360.0, 640.0, true);
    for (id, label) in [
        ("reverse-audio", "WAV precision"),
        ("remove-silence", "WAV precision"),
        ("noise-generator", "Noise color"),
    ] {
        populate(&mut h, id);
        let before = h.state().tools.inspect()["parameters"].clone();
        dropdown(&mut h, label);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert_eq!(h.state().tools.inspect()["parameters"], before);
    }
}
#[test]
#[ignore = "Bounded synthetic Audio finish GPU states; set MEDIA_AUDIO_FINISH_CAPTURE_DIR"]
fn media_audio_finish_layout_captures() {
    let output = PathBuf::from(
        std::env::var_os("MEDIA_AUDIO_FINISH_CAPTURE_DIR").expect("capture directory"),
    );
    std::fs::create_dir_all(&output).unwrap();
    let profile_filter = std::env::var("MEDIA_TOOL_CAPTURE_PROFILE").ok();
    assert!(
        profile_filter
            .as_deref()
            .is_none_or(|p| matches!(p, "desktop-light" | "narrow-dark"))
    );
    let mut rows = Vec::new();
    let mut total = 0;
    for (profile, width, height, dark) in [
        ("desktop-light", 1100.0, 780.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        if profile_filter.as_deref().is_some_and(|p| p != profile) {
            continue;
        }
        let mut h = finish_fixture(width, height, dark);
        for id in IDS {
            for state in ["top", "controls", "result", "error", "busy"] {
                populate(&mut h, id);
                let mut finish = None;
                match state {
                    "controls" => {
                        if id == "noise-generator" {
                            h.get_by_label("Advanced").scroll_to_me();
                            h.run_steps(3);
                            h.get_by_label("Advanced").click();
                            h.run_steps(3);
                            scroll(&mut h, Role::TextInput, "Seed");
                        } else {
                            scroll(&mut h, Role::ComboBox, "WAV precision");
                        }
                    }
                    "result" => {
                        seed_result(&mut h, id);
                        scroll(&mut h, Role::Button, "Open result");
                        if id == "remove-silence" {
                            let summary = h.get_by_label("Removed 2.00 seconds across 3 pauses.");
                            assert!(
                                h.ctx.content_rect().contains_rect(summary.rect()),
                                "Actual removed-time summary must be visible with the saved result"
                            );
                        }
                    }
                    "error" => {
                        h.state_mut().tools.notice=Some("The destination already exists. Choose a new filename; your current files have not changed.".into());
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
                        h.state_mut().tools.status = "Preparing synthetic task…".into();
                        finish = Some(tx);
                        h.run_steps(3);
                    }
                    _ => {}
                }
                let action = if state == "busy" {
                    "Cancel task"
                } else {
                    "Save WAV…"
                };
                assert!(
                    h.ctx
                        .content_rect()
                        .contains_rect(h.get_by_role_and_label(Role::Button, action).rect())
                );
                let name = format!("{profile}-{id}-{state}.png");
                let path = output.join(&name);
                h.render().unwrap().save(&path).unwrap();
                let bytes = std::fs::metadata(path).unwrap().len();
                total += bytes;
                assert!(total <= 4 * 1024 * 1024);
                rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":state,"bytes":bytes,"review":"pending"}));
                if let Some(tx) = finish {
                    tx.send(Event::Finished).unwrap();
                    h.run_steps(3);
                }
            }
        }
        populate(&mut h, "remove-silence");
        scroll(&mut h, Role::Slider, "Minimum quiet time (ms)");
        assert!(
            h.ctx.content_rect().contains_rect(
                h.get_by_role_and_label(Role::Slider, "Minimum quiet time (ms)")
                    .rect()
            )
        );
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_role_and_label(Role::Button, "Save WAV…").rect())
        );
        let name = format!("{profile}-remove-silence-silence-settings.png");
        let path = output.join(&name);
        h.render().unwrap().save(&path).unwrap();
        let bytes = std::fs::metadata(path).unwrap().len();
        total += bytes;
        assert!(total <= 4 * 1024 * 1024);
        rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"remove-silence","state":"silence-settings","bytes":bytes,"review":"pending"}));
        for (id, label, suffix) in [
            ("reverse-audio", "WAV precision", "precision"),
            ("remove-silence", "WAV precision", "precision"),
            ("noise-generator", "Noise color", "color"),
        ] {
            populate(&mut h, id);
            dropdown(&mut h, label);
            let name = format!("{profile}-{id}-{suffix}-popup.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let bytes = std::fs::metadata(path).unwrap().len();
            total += bytes;
            assert!(total <= 4 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":format!("{suffix}-popup"),"bytes":bytes,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
    }
    assert_eq!(rows.len(), if profile_filter.is_some() { 19 } else { 38 });
    let manifest = profile_filter
        .map(|p| format!("audio-finish-manifest-{p}.json"))
        .unwrap_or_else(|| "audio-finish-manifest.json".into());
    std::fs::write(output.join(manifest),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic Audio finish components; no native dialog/playback/package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
}
