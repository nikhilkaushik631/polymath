//! Synthetic component checks; no user files, native dialogs or audible playback.
use super::*;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
struct Fixture {
    tools: MediaTools,
    dark: bool,
    mobile: bool,
}
impl eframe::App for Fixture {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.tools.tick(ctx);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.tools.show(ui, frame, self.dark, self.mobile);
    }
}
fn fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut h = Harness::builder()
        .with_size(vec2(width, height))
        .build_eframe(move |_| Fixture {
            tools: MediaTools::default(),
            dark,
            mobile: width < 600.0,
        });
    egui_extras::install_image_loaders(&h.ctx);
    crate::home_fonts::install(&h.ctx);
    h.ctx.set_visuals(ui_kit::host_visuals(dark));
    h.run_steps(3);
    h
}
fn info(name: &str, duration: f64) -> core::MediaInfo {
    core::MediaInfo {
        path: PathBuf::from(name),
        size_bytes: 1024 * 1024,
        duration,
        container: "mov,mp4,m4a".into(),
        bit_rate: Some(820000),
        streams: vec![
            core::MediaStream {
                index: 0,
                kind: "video".into(),
                codec: "h264".into(),
                width: Some(320),
                height: Some(180),
                display_width: Some(320),
                display_height: Some(180),
                rotation: Some(0.0),
                fps: Some(25.0),
                sample_rate: None,
                channels: None,
                channel_layout: None,
                bit_rate: Some(628000),
                duration: Some(duration),
            },
            core::MediaStream {
                index: 1,
                kind: "audio".into(),
                codec: "aac".into(),
                width: None,
                height: None,
                display_width: None,
                display_height: None,
                rotation: None,
                fps: None,
                sample_rate: Some(44100),
                channels: Some(2),
                channel_layout: Some("stereo".into()),
                bit_rate: Some(192000),
                duration: Some(duration),
            },
        ],
    }
}
fn populated(h: &mut Harness<'_, Fixture>, id: &str) {
    h.state_mut().tools = MediaTools::default();
    h.state_mut().tools.select(id).unwrap();
    h.state_mut().tools.sources.push(Source {
        path: PathBuf::from("synthetic-media.mp4"),
        info: Some(info("synthetic-media.mp4", 12.0)),
    });
    if id == "audio-joiner" {
        h.state_mut().tools.sources.push(Source {
            path: PathBuf::from("second-clip.wav"),
            info: Some(info("second-clip.wav", 8.0)),
        });
    }
    h.state_mut().tools.use_source_duration();
    h.state_mut().tools.waveform = Some(WavePreview {
        path: PathBuf::from("synthetic-media.mp4"),
        stream_index: None,
        duration: 12.0,
        peaks: (0..128)
            .map(|i| ((i as f32 * 0.21).sin().abs() * 0.8) + 0.1)
            .collect(),
    });
    h.run_steps(3);
}
#[test]
fn media_catalog_has_seven_unique_native_cards_and_each_route_opens() {
    let mut h = fixture(1100.0, 780.0, false);
    let ids: std::collections::BTreeSet<_> = TOOLS.iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 7);
    for tool in TOOLS {
        h.get_by_role_and_label(Role::Button, tool.name)
            .scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, tool.name).click();
        h.run_steps(3);
        assert_eq!(h.state().tools.inspect()["tool"], tool.id);
        assert!(!h.state().tools.is_busy());
        h.get_by_role_and_label(Role::Button, "All media tools")
            .scroll_to_me();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "All media tools")
            .click();
        h.run_steps(3);
    }
}
#[test]
fn media_configuration_is_atomic_and_join_order_is_exact() {
    let mut h = fixture(360.0, 640.0, true);
    populated(&mut h, "audio-joiner");
    let before = h.state().tools.inspect();
    for bad in [
        serde_json::json!({"gain_percent":401,"channels":1}),
        serde_json::json!({"end_seconds":0.1}),
        serde_json::json!({"join_gap":1,"join_crossfade":1}),
        serde_json::json!({"source_order":[0,0]}),
        serde_json::json!({"source_order":[1,0],"format":"mp3"}),
        serde_json::json!({"stream_index":-1}),
        serde_json::json!({"channels":3}),
        serde_json::json!({"preview_seconds":21601}),
        serde_json::json!({"unknown":1}),
    ] {
        assert!(h.state_mut().tools.configure(bad).is_err());
        assert_eq!(h.state().tools.inspect(), before);
    }
    h.state_mut().tools.configure(serde_json::json!({"source_order":[1,0],"gain_percent":400,"channels":1,"join_crossfade":0.25})).unwrap();
    assert_eq!(
        file_name(&h.state().tools.sources[0].path),
        "second-clip.wav"
    );
    assert_eq!(h.state().tools.active, 1);
    assert_eq!(h.state().tools.channels, 1);
    assert_eq!(h.state().tools.gain_percent, 400);
    let request = h.state().tools.request(PathBuf::from("new.wav")).unwrap();
    assert_eq!(request.sources[0], PathBuf::from("second-clip.wav"));
    assert_eq!(request.join_crossfade, 0.25);
}
#[test]
fn media_uses_full_duration_and_does_not_silently_export_default_ten_seconds() {
    let mut tools = MediaTools::default();
    tools.select("audio-trimmer").unwrap();
    tools.add_paths(vec![PathBuf::from("clip.wav")]).unwrap();
    assert!(tools.request(PathBuf::from("copy.wav")).is_err());
    tools.sources[0].info = Some(info("clip.wav", 125.0));
    tools.use_source_duration();
    assert_eq!(tools.end_seconds, 125.0);
    let request = tools.request(PathBuf::from("copy.wav")).unwrap();
    assert!(matches!(
        request.operation,
        core::Operation::AudioTrim {
            start: 0.0,
            end: 125.0,
            ..
        }
    ));
    tools
        .configure(serde_json::json!({"start_seconds":5.0,"end_seconds":8.0}))
        .unwrap();
    tools.use_source_duration();
    assert_eq!(tools.end_seconds, 8.0);
}
#[test]
fn media_time_parser_accepts_clock_and_decimal_rejects_invalid_numbers() {
    for (text, want) in [
        ("1:02.50", 62.5),
        ("02:00", 120.0),
        ("0.25", 0.25),
        ("360:00", 21600.0),
    ] {
        assert_eq!(presentation::parse_time(text), Some(want));
    }
    for text in ["1:60", "-1", "NaN", "inf", "1:2:3", "21600.01", "bad"] {
        assert!(presentation::parse_time(text).is_none());
    }
}
#[test]
fn wav_estimate_uses_first_join_source_rate_channels_and_transition_duration() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "audio-joiner");
    h.state_mut().tools.active = 1;
    h.state_mut().tools.sources[1]
        .info
        .as_mut()
        .unwrap()
        .streams[1]
        .sample_rate = Some(48000);
    assert_eq!(
        h.state().tools.wav_size_estimate(),
        Some(20 * 44100 * 2 * 2 + 44)
    );
    h.state_mut()
        .tools
        .configure(serde_json::json!({"join_gap":1,"channels":1}))
        .unwrap();
    assert_eq!(
        h.state().tools.wav_size_estimate(),
        Some(21 * 44100 * 2 + 44)
    );
}
#[test]
fn media_volume_slider_keyboard_change_invalidates_saved_result() {
    let mut h = fixture(360.0, 640.0, true);
    populated(&mut h, "audio-volume");
    h.state_mut().tools.result = Some(core::Report {
        output: PathBuf::from("copy.wav"),
        info: info("copy.wav", 12.0),
        source_count: 1,
        warnings: Vec::new(),
    });
    h.run_steps(3);
    h.get_by_role_and_label(Role::Slider, "Volume (%)")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Slider, "Volume (%)").focus();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert!(h.state().tools.gain_percent > 100);
    assert!(h.state().tools.result.is_none());
    assert!(!h.state().tools.is_busy());
}
#[test]
fn media_cancel_button_signals_only_its_worker_and_returns_to_tool() {
    let mut h = fixture(360.0, 640.0, true);
    populated(&mut h, "video-trim");
    let (tx, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    h.state_mut().tools.job = Some(Job {
        cancel: cancel.clone(),
        receiver,
    });
    h.state_mut().tools.status = "Rendering synthetic task…".into();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Cancel task").click();
    h.run_steps(3);
    assert!(cancel.load(Ordering::Relaxed));
    tx.send(Event::Finished).unwrap();
    h.run_steps(3);
    assert!(!h.state().tools.is_busy());
    assert_eq!(h.state().tools.inspect()["tool"], "video-trim");
}
#[test]
fn all_media_forms_keep_actions_and_controls_reachable_in_both_profiles() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        for tool in TOOLS {
            populated(&mut h, tool.id);
            let save = if tool.kind == Kind::Inspect {
                "Save report…"
            } else {
                "Save a copy…"
            };
            let node = h.get_by_role_and_label(Role::Button, save);
            assert!(
                h.ctx.content_rect().contains_rect(node.rect()),
                "{} save outside view",
                tool.id
            );
            let anchor = match tool.kind {
                Kind::VideoTrim | Kind::AudioTrim => "Start (mm:ss)",
                Kind::Mute => "The exported MP4 contains no audio streams.",
                Kind::Extract | Kind::Volume => "Use a time range",
                Kind::Join => "Between clips",
                Kind::Inspect => "Frame time (mm:ss)",
            };
            h.get_by_label(anchor).scroll_to_me();
            h.run_steps(4);
            assert!(
                h.ctx
                    .content_rect()
                    .contains_rect(h.get_by_label(anchor).rect()),
                "{} control unreachable",
                tool.id
            );
        }
    }
}
fn open_dropdown(h: &mut Harness<'_, Fixture>, label: &str) {
    h.get_by_role_and_label(Role::ComboBox, label)
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::ComboBox, label).click();
    h.run_steps(4);
    assert!(egui::Popup::is_any_open(&h.ctx));
    let layer = h
        .ctx
        .data(|data| data.get_temp::<egui::Id>(egui::Id::unique(("media-dropdown-layer", label))))
        .expect("dropdown layer recorded");
    let rect = h
        .ctx
        .memory(|memory| memory.area_rect(layer))
        .expect("dropdown area bounds");
    assert!(
        h.ctx.content_rect().contains_rect(rect),
        "{label} popup {rect:?} outside {:?}",
        h.ctx.content_rect()
    );
}
#[test]
fn media_dropdowns_fit_and_escape_preserves_options_at_both_sizes() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        populated(&mut h, "extract-audio");
        let before = h.state().tools.inspect()["parameters"].clone();
        for label in ["Audio track", "Output format"] {
            open_dropdown(&mut h, label);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
            assert_eq!(h.state().tools.inspect()["parameters"], before);
            assert_eq!(h.state().tools.inspect()["tool"], "extract-audio");
        }
    }
}
#[test]
#[ignore = "Bounded synthetic GPU evidence; set MEDIA_TOOL_CAPTURE_DIR"]
fn media_tool_layout_captures() {
    let output =
        PathBuf::from(std::env::var_os("MEDIA_TOOL_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&output).unwrap();
    let mut rows = Vec::new();
    let mut total = 0;
    for (profile, width, height, dark) in [
        ("desktop-light", 1100.0, 780.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        h.run_steps(3);
        let path = output.join(format!("{profile}-library.png"));
        h.render().unwrap().save(&path).unwrap();
        rows.push(serde_json::json!({"file":path.file_name().unwrap().to_string_lossy(),"profile":profile,"tool":"library","state":"top"}));
        for tool in TOOLS {
            populated(&mut h, tool.id);
            h.ctx.memory_mut(|m| m.data.clear());
            h.run_steps(3);
            if tool.kind == Kind::Inspect {
                let pixels = vec![egui::Color32::from_rgb(44, 112, 136); 160 * 90];
                let texture = h.ctx.load_texture(
                    "synthetic-media-frame",
                    egui::ColorImage::new([160, 90], pixels),
                    egui::TextureOptions::LINEAR,
                );
                h.state_mut().tools.frame_preview = Some(FramePreview {
                    path: PathBuf::from("synthetic-media.mp4"),
                    seconds: 0.0,
                    texture,
                });
            }
            let mut states = vec!["top", "controls"];
            if matches!(
                tool.kind,
                Kind::Extract | Kind::AudioTrim | Kind::Join | Kind::Volume
            ) {
                states.push("audio-options");
            }
            if matches!(
                tool.kind,
                Kind::VideoTrim | Kind::Extract | Kind::AudioTrim | Kind::Volume
            ) {
                states.push("waveform");
            }
            if tool.kind == Kind::Inspect {
                states.push("frame");
            }
            states.extend(["result", "error"]);
            for state in states {
                match state {
                    "controls" => {
                        let label = match tool.kind {
                            Kind::VideoTrim | Kind::AudioTrim => "Start (mm:ss)",
                            Kind::Mute => "The exported MP4 contains no audio streams.",
                            Kind::Extract | Kind::Volume => "Use a time range",
                            Kind::Join => "Between clips",
                            Kind::Inspect => "Frame time (mm:ss)",
                        };
                        h.get_by_label(label).scroll_to_me();
                        h.run_steps(4);
                    }
                    "audio-options" => {
                        h.get_by_label("Audio options").scroll_to_me();
                        h.run_steps(3);
                        h.get_by_label("Audio options").click();
                        h.run_steps(3);
                        h.get_by_label("Fade out (mm:ss)").scroll_to_me();
                        h.run_steps(4);
                    }
                    "waveform" => {
                        if matches!(tool.kind, Kind::Extract | Kind::Volume) {
                            h.state_mut().tools.trim_enabled = true;
                            h.run_steps(3);
                        }
                        h.get_by_role_and_label(Role::Image, "Audio waveform selection")
                            .scroll_to_me();
                        h.run_steps(4);
                        assert!(
                            h.ctx.content_rect().contains_rect(
                                h.get_by_role_and_label(Role::Image, "Audio waveform selection")
                                    .rect()
                            )
                        );
                    }
                    "frame" => {
                        h.get_by_role_and_label(Role::Image, "Media frame preview")
                            .scroll_to_me();
                        h.run_steps(4);
                    }
                    "result" => {
                        let extension = h.state().tools.output_extension();
                        let output = PathBuf::from(format!("synthetic-copy.{extension}"));
                        let mut result_info = info(
                            output.to_str().unwrap(),
                            if tool.kind == Kind::Join { 20.0 } else { 12.0 },
                        );
                        if matches!(
                            tool.kind,
                            Kind::Extract | Kind::AudioTrim | Kind::Join | Kind::Volume
                        ) {
                            result_info.container = "wav".into();
                            result_info.streams.retain(|stream| stream.kind == "audio");
                            let stream = &mut result_info.streams[0];
                            stream.index = 0;
                            stream.codec = "pcm_s16le".into();
                            stream.duration = Some(result_info.duration);
                            stream.bit_rate = Some(44100 * 2 * 16);
                            result_info.bit_rate = stream.bit_rate;
                            result_info.size_bytes =
                                (result_info.duration * 44100.0 * 2.0 * 2.0) as u64 + 44;
                        } else if tool.kind == Kind::Mute {
                            result_info.streams.retain(|stream| stream.kind == "video");
                        } else if tool.kind == Kind::Inspect {
                            result_info = info("synthetic-media.mp4", 12.0);
                        }
                        h.state_mut().tools.result = Some(core::Report {
                            output,
                            info: result_info,
                            source_count: if tool.kind == Kind::Join { 2 } else { 1 },
                            warnings: Vec::new(),
                        });
                        h.run_steps(3);
                        h.get_by_role_and_label(Role::Button, "Open result")
                            .scroll_to_me();
                        h.run_steps(4);
                    }
                    "error" => {
                        h.state_mut().tools.result = None;
                        h.state_mut().tools.notice=Some("A local media runtime was not found. Install FFmpeg and retry; your source has not changed.".into());
                        h.run_steps(3);
                        h.get_by_label("Task needs attention").scroll_to_me();
                        h.run_steps(4);
                    }
                    _ => {}
                }
                let name = format!("{profile}-{}-{state}.png", tool.id);
                let path = output.join(&name);
                h.render().unwrap().save(&path).unwrap();
                let size = std::fs::metadata(path).unwrap().len();
                total += size;
                assert!(total < 16 * 1024 * 1024);
                rows.push(serde_json::json!({"file":name,"profile":profile,"tool":tool.id,"state":state,"bytes":size,"review":"pending"}));
            }
        }
        populated(&mut h, "extract-audio");
        for (label, suffix) in [
            ("Audio track", "track-popup"),
            ("Output format", "format-popup"),
        ] {
            open_dropdown(&mut h, label);
            let name = format!("{profile}-extract-audio-{suffix}.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let size = std::fs::metadata(&path).unwrap().len();
            total += size;
            assert!(total < 16 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"extract-audio","state":suffix,"bytes":size,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
        }
    }
    std::fs::write(output.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic GPU components; no native picker, playback or package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
}

#[test]
fn dropping_media_tools_signals_cancel_and_waits_for_worker_cleanup() {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cleaned = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    let worker_cleaned = cleaned.clone();
    let worker = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        while !worker_cancel.load(Ordering::Relaxed) {
            assert!(
                std::time::Instant::now() < deadline,
                "drop did not cancel worker"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        worker_cleaned.store(true, Ordering::Release);
        sender.send(Event::Finished).unwrap();
    });
    let mut media = MediaTools::default();
    media.job = Some(Job { cancel, receiver });
    let start = std::time::Instant::now();
    drop(media);
    assert!(cleaned.load(Ordering::Acquire));
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
    worker.join().unwrap();
}
