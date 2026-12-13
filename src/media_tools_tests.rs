//! Synthetic component checks; no user files, native dialogs or audible playback.
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
pub(super) struct Fixture {
    pub(super) tools: MediaTools,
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
pub(super) fn fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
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
pub(super) fn info(name: &str, duration: f64) -> core::MediaInfo {
    core::MediaInfo {
        path: PathBuf::from(name),
        size_bytes: 1024 * 1024,
        duration,
        container: "mov,mp4,m4a".into(),
        bit_rate: Some(820000),
        tags: Default::default(),
        metadata_truncated: false,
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
                start_time: None,
                sample_format: None,
                bits_per_sample: None,
                bits_per_raw_sample: None,
                tags: Default::default(),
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
                start_time: None,
                sample_format: None,
                bits_per_sample: None,
                bits_per_raw_sample: None,
                tags: Default::default(),
            },
        ],
    }
}
pub(super) fn populated(h: &mut Harness<'_, Fixture>, id: &str) {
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
        peak_dbfs: Some(-0.92),
        rms_dbfs: Some(-4.77),
        peaks: (0..128)
            .map(|i| ((i as f32 * 0.21).sin().abs() * 0.8) + 0.1)
            .collect(),
    });
    h.run_steps(3);
}
#[test]
fn media_catalog_ids_are_unique_and_each_native_route_opens() {
    let mut h = fixture(1100.0, 780.0, false);
    let ids: std::collections::BTreeSet<_> = enabled_tools().map(|t| t.id).collect();
    assert_eq!(ids.len(), 21);
    for tool in enabled_tools() {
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
fn original_media_tool(tool: &&Tool) -> bool {
    !matches!(
        tool.kind,
        Kind::Normalize
            | Kind::Spectrogram
            | Kind::Tone
            | Kind::Binaural
            | Kind::Dtmf
            | Kind::Sweep
            | Kind::Metronome
            | Kind::Reverse
            | Kind::RemoveSilence
            | Kind::Noise
            | Kind::GifFrames
            | Kind::GifMaker
            | Kind::VideoGif
    )
}
#[test]
fn all_media_forms_keep_actions_and_controls_reachable_in_both_profiles() {
    assert_eq!(TOOLS.iter().filter(original_media_tool).count(), 23);
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        for tool in TOOLS.iter().filter(original_media_tool) {
            populated(&mut h, tool.id);
            let save = if matches!(tool.kind, Kind::VideoFrames | Kind::VideoThumbnails) {
                "Save image…"
            } else if tool.kind == Kind::Waveform {
                "Save waveform…"
            } else if matches!(tool.kind, Kind::Inspect | Kind::AudioInspect) {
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
                Kind::Fade => "Volume (dB)",
                Kind::Channels => "Channel operation",
                Kind::AudioInspect => "Save as",
                Kind::Waveform => "Waveform color (hex)",
                Kind::Convert => "Sample rate",
                Kind::Speed => "Speed multiplier",
                Kind::Tempo => "Tempo multiplier",
                Kind::Pitch => "Pitch shift (semitones)",
                Kind::VideoResize => "Video size (%)",
                Kind::VideoCrop => "Crop ratio",
                Kind::VideoRotate => "Clockwise rotation",
                Kind::VideoSpeed => "Video speed multiplier",
                Kind::VideoConvert => "Video format",
                Kind::VideoCompress => "Video quality",
                Kind::VideoFrames | Kind::VideoThumbnails => "Frame output",
                _ => unreachable!("Audio lab controls have a separate focused suite"),
            };
            let rect = scroll_form_anchor(&mut h, anchor);
            assert!(
                h.ctx.content_rect().contains_rect(rect),
                "{} control unreachable",
                tool.id
            );
        }
    }
}
fn scroll_form_anchor(h: &mut Harness<'_, Fixture>, label: &str) -> egui::Rect {
    let role = match label {
        "Volume (dB)"
        | "Speed multiplier"
        | "Tempo multiplier"
        | "Pitch shift (semitones)"
        | "Video size (%)"
        | "Video speed multiplier" => Some(Role::Slider),
        "Waveform color (hex)" | "Background color (hex)" => Some(Role::TextInput),
        "Channel operation" | "Save as" | "Sample rate" | "Crop ratio" | "Clockwise rotation"
        | "Video format" | "Video quality" | "Frame output" => Some(Role::ComboBox),
        _ => None,
    };
    if let Some(role) = role {
        h.get_by_role_and_label(role, label).scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(role, label).rect()
    } else {
        h.get_by_label(label).scroll_to_me();
        h.run_steps(4);
        h.get_by_label(label).rect()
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
        for label in ["Audio track", "Output format", "WAV precision"] {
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
    let requested_profile = std::env::var("MEDIA_TOOL_CAPTURE_PROFILE").ok();
    assert!(
        requested_profile
            .as_deref()
            .is_none_or(|p| matches!(p, "desktop-light" | "narrow-dark"))
    );
    for (profile, width, height, dark) in [
        ("desktop-light", 1100.0, 780.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        if requested_profile.as_deref().is_some_and(|p| p != profile) {
            continue;
        }
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        h.run_steps(3);
        let path = output.join(format!("{profile}-library.png"));
        h.render().unwrap().save(&path).unwrap();
        rows.push(serde_json::json!({"file":path.file_name().unwrap().to_string_lossy(),"profile":profile,"tool":"library","state":"top"}));
        for tool in TOOLS.iter().filter(original_media_tool) {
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
            if h.state().tools.is_video_transform() || h.state().tools.is_frame_tool() {
                seed_video_preview(&mut h);
            }
            let mut states = vec!["top", "controls"];
            if h.state().tools.is_video_transform() {
                states.push("more-video");
            }
            if h.state().tools.is_video_transform() || h.state().tools.is_frame_tool() {
                states.push("video-preview");
            }
            if matches!(
                tool.kind,
                Kind::Extract
                    | Kind::AudioTrim
                    | Kind::Join
                    | Kind::Volume
                    | Kind::Channels
                    | Kind::Convert
                    | Kind::Speed
                    | Kind::Tempo
                    | Kind::Pitch
            ) {
                states.push("audio-options");
            }
            if matches!(
                tool.kind,
                Kind::VideoTrim
                    | Kind::Extract
                    | Kind::AudioTrim
                    | Kind::Volume
                    | Kind::Fade
                    | Kind::Waveform
                    | Kind::AudioInspect
            ) {
                states.push("waveform");
            }
            if tool.kind == Kind::Inspect {
                states.push("frame");
            }
            if h.state().tools.is_audio_export() {
                states.push("output-options");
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
                            Kind::Fade => "Volume (dB)",
                            Kind::Channels => "Channel operation",
                            Kind::AudioInspect => "Save as",
                            Kind::Waveform => "Waveform color (hex)",
                            Kind::Convert => "Sample rate",
                            Kind::Speed => "Speed multiplier",
                            Kind::Tempo => "Tempo multiplier",
                            Kind::Pitch => "Pitch shift (semitones)",
                            Kind::VideoResize => "Video size (%)",
                            Kind::VideoCrop => "Crop ratio",
                            Kind::VideoRotate => "Clockwise rotation",
                            Kind::VideoSpeed => "Video speed multiplier",
                            Kind::VideoConvert => "Video format",
                            Kind::VideoCompress => "Video quality",
                            Kind::VideoFrames | Kind::VideoThumbnails => "Frame output",
                            _ => unreachable!("Audio lab controls have a separate focused suite"),
                        };
                        scroll_form_anchor(&mut h, label);
                    }
                    "more-video" => {
                        h.get_by_label("More video settings").scroll_to_me();
                        h.run_steps(3);
                        h.get_by_label("More video settings").click();
                        h.run_steps(3);
                        h.get_by_label("Remove audio").scroll_to_me();
                        h.run_steps(4);
                    }
                    "video-preview" => {
                        h.get_by_role_and_label(Role::Image, "Processed video preview")
                            .scroll_to_me();
                        h.run_steps(4);
                        assert!(
                            h.ctx.content_rect().contains_rect(
                                h.get_by_role_and_label(Role::Image, "Processed video preview")
                                    .rect()
                            )
                        );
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
                    "output-options" => {
                        h.get_by_role_and_label(Role::ComboBox, "WAV precision")
                            .scroll_to_me();
                        h.run_steps(4);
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
                            h.state()
                                .tools
                                .estimated_duration()
                                .map(|(_, out)| out)
                                .unwrap_or(12.0),
                        );
                        if h.state().tools.is_audio_export() {
                            result_info.container = "wav".into();
                            result_info.streams.retain(|stream| stream.kind == "audio");
                            let stream = &mut result_info.streams[0];
                            stream.index = 0;
                            let channels = u32::from(h.state().tools.effective_channels());
                            let rate = h.state().tools.output_sample_rate.unwrap_or(44100);
                            let (codec, format, bits) = match h.state().tools.wav_encoding {
                                core::WavEncoding::Pcm16 => ("pcm_s16le", "s16", 16),
                                core::WavEncoding::Pcm24 => ("pcm_s24le", "s32", 24),
                                core::WavEncoding::Float32 => ("pcm_f32le", "flt", 32),
                            };
                            stream.codec = codec.into();
                            stream.sample_format = Some(format.into());
                            stream.bits_per_sample = Some(bits);
                            stream.bits_per_raw_sample = Some(bits);
                            stream.channels = Some(channels);
                            stream.channel_layout =
                                Some(if channels == 1 { "mono" } else { "stereo" }.into());
                            stream.sample_rate = Some(rate);
                            stream.duration = Some(result_info.duration);
                            stream.bit_rate = Some(u64::from(rate * channels * bits));
                            result_info.bit_rate = stream.bit_rate;
                            result_info.size_bytes = h.state().tools.wav_size_estimate().unwrap();
                        } else if h.state().tools.is_video_transform() {
                            let v = &h.state().tools.video_options;
                            let summary =
                                core::video_summary(&info("synthetic-media.mp4", 12.0), v).unwrap();
                            result_info.container = v.format.extension().into();
                            result_info.duration = summary.output_duration;
                            result_info.streams[0].width = Some(summary.width);
                            result_info.streams[0].height = Some(summary.height);
                            result_info.streams[0].display_width = Some(summary.width);
                            result_info.streams[0].display_height = Some(summary.height);
                            result_info.streams[0].codec = if v.format == core::VideoFormat::Mp4 {
                                "h264"
                            } else {
                                "vp9"
                            }
                            .into();
                            result_info.streams[0].fps = Some(f64::from(v.fps));
                            for stream in &mut result_info.streams {
                                stream.duration = Some(summary.output_duration);
                            }
                            if v.remove_audio {
                                result_info.streams.retain(|s| s.kind != "audio");
                            }
                        } else if h.state().tools.is_frame_tool() {
                            result_info.container = extension.into();
                            result_info.duration = 0.0;
                            result_info.size_bytes = 32000;
                            result_info.bit_rate = None;
                            result_info.streams.retain(|s| s.kind == "video");
                            let stream = &mut result_info.streams[0];
                            stream.kind = "image".into();
                            stream.codec = extension.into();
                            stream.fps = None;
                            stream.duration = None;
                            stream.bit_rate = None;
                            if h.state().tools.frames_mode == "sheet" {
                                stream.width = Some(1320);
                                stream.height = Some(572);
                                stream.display_width = stream.width;
                                stream.display_height = stream.height;
                            }
                        } else if tool.kind == Kind::Mute {
                            result_info.streams.retain(|stream| stream.kind == "video");
                        } else if matches!(
                            tool.kind,
                            Kind::Inspect | Kind::AudioInspect | Kind::Waveform
                        ) {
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
                assert!(total < 28 * 1024 * 1024);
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
            assert!(total < 28 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"extract-audio","state":suffix,"bytes":size,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
        }
        for (id, label, suffix) in [
            ("audio-converter", "Sample rate", "rate-popup"),
            ("audio-converter", "WAV precision", "precision-popup"),
            ("stereo-to-mono", "Channel operation", "channels-popup"),
            ("audio-inspector", "Save as", "save-popup"),
            ("video-crop", "Crop ratio", "crop-popup"),
            ("video-rotate", "Clockwise rotation", "rotation-popup"),
            ("video-converter", "Video format", "video-format-popup"),
            ("video-compress", "Video quality", "quality-popup"),
            ("video-frames", "Frame output", "mode-popup"),
            ("video-thumbnails", "Image format", "image-format-popup"),
            ("video-converter", "Frame rate", "fps-popup"),
        ] {
            populated(&mut h, id);
            if label == "Frame rate" {
                h.get_by_label("More video settings").scroll_to_me();
                h.run_steps(3);
                h.get_by_label("More video settings").click();
                h.run_steps(3);
            }
            open_dropdown(&mut h, label);
            let name = format!("{profile}-{id}-{suffix}.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let size = std::fs::metadata(path).unwrap().len();
            total += size;
            assert!(total < 28 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":suffix,"bytes":size,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
        populated(&mut h, "video-frames");
        h.state_mut()
            .tools
            .configure(serde_json::json!({"frames_mode":"many"}))
            .unwrap();
        seed_video_preview(&mut h);
        h.run_steps(3);
        h.get_by_role_and_label(Role::SpinButton, "Frame count")
            .scroll_to_me();
        h.run_steps(4);
        let name = format!("{profile}-video-frames-many.png");
        let path = output.join(&name);
        h.render().unwrap().save(&path).unwrap();
        let size = std::fs::metadata(path).unwrap().len();
        total += size;
        assert!(total < 28 * 1024 * 1024);
        rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"video-frames","state":"many","bytes":size,"review":"pending"}));
        for id in ["video-frames", "video-thumbnails"] {
            populated(&mut h, id);
            h.state_mut()
                .tools
                .configure(serde_json::json!({"frames_format":"png"}))
                .unwrap();
            seed_video_preview(&mut h);
            h.run_steps(3);
            h.get_by_role_and_label(Role::ComboBox, "Image format")
                .scroll_to_me();
            h.run_steps(4);
            assert!(
                h.ctx
                    .content_rect()
                    .contains_rect(h.get_by_role_and_label(Role::Button, "Save image…").rect())
            );
            let name = format!("{profile}-{id}-png-selected.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let size = std::fs::metadata(path).unwrap().len();
            total += size;
            assert!(total < 28 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":"png-selected","bytes":size,"review":"pending"}));
        }
        for (label, suffix) in [
            ("Waveform color (hex)", "foreground-popup"),
            ("Background color (hex)", "background-popup"),
        ] {
            populated(&mut h, "audio-waveform");
            open_color(&mut h, label);
            let name = format!("{profile}-audio-waveform-{suffix}.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let size = std::fs::metadata(path).unwrap().len();
            total += size;
            assert!(total < 28 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"audio-waveform","state":suffix,"bytes":size,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
        // Two targeted additions per profile; the established 304 states above
        // remain intact. These inherit host spacing, rather than default egui.
        h = density_fixture(width, height, dark);
        populated(&mut h, "video-resize");
        if profile == "narrow-dark" {
            let path = PathBuf::from(
                "/synthetic/exports/A long original recording filename with a distinguishable ending session-B.mp4",
            );
            h.state_mut().tools.sources[0].path = path.clone();
            h.state_mut().tools.sources[0].info = Some(info(path.to_str().unwrap(), 12.0));
        }
        seed_video_preview(&mut h);
        let name = format!("{profile}-single-source-density.png");
        let path = output.join(&name);
        h.render().unwrap().save(&path).unwrap();
        let size = std::fs::metadata(path).unwrap().len();
        total += size;
        assert!(total < 28 * 1024 * 1024);
        rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"video-resize","state":"host-spacing-density","bytes":size,"review":"pending"}));

        populated(&mut h, "audio-joiner");
        h.ctx.memory_mut(|m| m.data.clear());
        let (tx, receiver) = mpsc::channel();
        h.state_mut().tools.job = Some(Job {
            cancel: Arc::new(AtomicBool::new(false)),
            receiver,
        });
        h.state_mut().tools.status = "Rendering synthetic task…".into();
        h.run_steps(3);
        let name = format!("{profile}-join-busy-density.png");
        let path = output.join(&name);
        h.render().unwrap().save(&path).unwrap();
        let size = std::fs::metadata(path).unwrap().len();
        total += size;
        assert!(total < 28 * 1024 * 1024);
        rows.push(serde_json::json!({"file":name,"profile":profile,"tool":"audio-joiner","state":"host-spacing-busy","bytes":size,"review":"pending"}));
        tx.send(Event::Finished).unwrap();
        h.run_steps(3);
    }
    assert!(
        rows.len() <= 308,
        "Capture count must stay within deliberate storage budget"
    );
    let manifest_name = requested_profile
        .map(|p| format!("manifest-{p}.json"))
        .unwrap_or_else(|| "manifest.json".into());
    std::fs::write(output.join(manifest_name),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic GPU components; no native picker, playback or package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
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

#[test]
fn new_audio_configuration_rejects_invalid_fields_atomically_and_maps_requests() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "audio-speed");
    let before = h.state().tools.inspect();
    for bad in [
        serde_json::json!({"speed_factor":0.24,"gain_percent":5}),
        serde_json::json!({"speed_factor":1.21}),
        serde_json::json!({"tempo_factor":4.1}),
        serde_json::json!({"pitch_semitones":2.25}),
        serde_json::json!({"gain_db":-25}),
        serde_json::json!({"wav_encoding":"pcm8"}),
        serde_json::json!({"output_sample_rate":8000}),
        serde_json::json!({"channel_mode":"surround"}),
        serde_json::json!({"waveform_foreground":[-1,0,0]}),
        serde_json::json!({"waveform_width":319}),
        serde_json::json!({"waveform_height":1025}),
        serde_json::json!({"inspector_export":"html"}),
    ] {
        assert!(h.state_mut().tools.configure(bad).is_err());
        assert_eq!(h.state().tools.inspect(), before);
    }
    h.state_mut().tools.configure(serde_json::json!({"speed_factor":2,"output_sample_rate":32000,"wav_encoding":"float32"})).unwrap();
    let r = h.state().tools.request("new.wav".into()).unwrap();
    assert_eq!(r.transform, core::AudioTransform::Speed { factor: 2.0 });
    assert_eq!(r.wav_encoding, core::WavEncoding::Float32);
    assert_eq!(r.output_sample_rate, Some(32000));
    assert_eq!(
        h.state().tools.wav_size_estimate(),
        Some(6 * 32000 * 2 * 4 + 44)
    );
    h.state_mut()
        .tools
        .configure(serde_json::json!({"format":"m4a"}))
        .unwrap();
    assert_eq!(
        h.state()
            .tools
            .request("new.m4a".into())
            .unwrap()
            .wav_encoding,
        core::WavEncoding::Pcm16
    );
    h.state_mut().tools.select("audio-tempo").unwrap();
    assert_eq!(
        h.state().tools.request("new.wav".into()).unwrap().transform,
        core::AudioTransform::Tempo { factor: 1.25 }
    );
    h.state_mut().tools.select("audio-pitch").unwrap();
    assert_eq!(
        h.state().tools.request("new.wav".into()).unwrap().transform,
        core::AudioTransform::Pitch { semitones: 2.0 }
    );
    h.state_mut().tools.select("audio-fade").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"gain_db":-6}))
        .unwrap();
    assert!(
        (h.state()
            .tools
            .request("new.wav".into())
            .unwrap()
            .audio_gain
            - 10.0_f64.powf(-0.3))
        .abs()
            < 1e-12
    );
    h.state_mut().tools.select("stereo-to-mono").unwrap();
    for (mode, routing, channels) in [
        (
            "mono_mix",
            core::ChannelRouting::Standard,
            core::AudioChannels::Mono,
        ),
        (
            "mono_to_stereo",
            core::ChannelRouting::Standard,
            core::AudioChannels::Stereo,
        ),
        (
            "swap_stereo",
            core::ChannelRouting::SwapStereo,
            core::AudioChannels::Stereo,
        ),
        (
            "left",
            core::ChannelRouting::Left,
            core::AudioChannels::Mono,
        ),
        (
            "right",
            core::ChannelRouting::Right,
            core::AudioChannels::Mono,
        ),
    ] {
        h.state_mut()
            .tools
            .configure(serde_json::json!({"channel_mode":mode}))
            .unwrap();
        let r = h.state().tools.request("new.wav".into()).unwrap();
        assert_eq!(r.channel_routing, routing);
        assert_eq!(r.channels, channels);
    }
    h.state_mut().tools.select("audio-converter").unwrap();
    assert_eq!(
        h.state()
            .tools
            .request("new.wav".into())
            .unwrap()
            .channel_routing,
        core::ChannelRouting::Standard
    );
    for id in ["audio-inspector", "audio-waveform"] {
        h.state_mut().tools.select(id).unwrap();
        h.state_mut()
            .tools
            .configure(
                serde_json::json!({"inspector_export":"png","waveform_foreground":[42,123,193]}),
            )
            .unwrap();
        let r = h.state().tools.request("wave.png".into()).unwrap();
        assert!(matches!(
            r.operation,
            core::Operation::WaveformExport { .. }
        ));
        assert_eq!(r.waveform_options.foreground, [42, 123, 193]);
        assert_eq!(h.state().tools.output_extension(), "png");
    }
    h.state_mut().tools.select("audio-inspector").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"inspector_export":"json"}))
        .unwrap();
    assert!(matches!(
        h.state().tools.operation().unwrap(),
        core::Operation::Inspect
    ));
}
#[test]
fn original_preview_bypasses_processing_but_keeps_selected_stream_and_range() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "audio-speed");
    h.state_mut().tools.configure(serde_json::json!({"stream_index":1,"start_seconds":2,"end_seconds":7,"trim_enabled":true,"gain_percent":350,"gain_db":12,"fade_in":1,"fade_out":2,"channels":1,"speed_factor":4,"tempo_factor":0.5,"pitch_semitones":12,"wav_encoding":"float32","output_sample_rate":16000,"channel_mode":"right"})).unwrap();
    let before = h.state().tools.inspect();
    let r = h.state().tools.original_request().unwrap();
    assert!(matches!(
        r.operation,
        core::Operation::AudioProcess {
            stream_index: Some(1),
            format: core::AudioFormat::Wav
        }
    ));
    assert_eq!(r.audio_start, Some(2.0));
    assert_eq!(r.audio_end, Some(7.0));
    assert_eq!(r.transform, core::AudioTransform::Identity);
    assert_eq!(r.channel_routing, core::ChannelRouting::Standard);
    assert_eq!(r.channels, core::AudioChannels::Stereo);
    assert_eq!(r.audio_gain, 1.0);
    assert_eq!(r.fade_in, 0.0);
    assert_eq!(r.fade_out, 0.0);
    assert_eq!(r.output_sample_rate, None);
    assert_eq!(r.wav_encoding, core::WavEncoding::Pcm16);
    assert_eq!(h.state().tools.inspect(), before);
}
#[test]
fn audio_effect_sliders_accept_keyboard_changes_and_invalidate_only_result() {
    let mut h = fixture(360.0, 640.0, true);
    h.ctx.set_zoom_factor(1.25);
    for (id, label, key) in [
        ("audio-speed", "Speed multiplier", "speed_factor"),
        ("audio-tempo", "Tempo multiplier", "tempo_factor"),
        ("audio-pitch", "Pitch shift (semitones)", "pitch_semitones"),
        ("audio-fade", "Volume (dB)", "gain_db"),
    ] {
        populated(&mut h, id);
        let before = h.state().tools.inspect()["parameters"][key]
            .as_f64()
            .unwrap();
        h.state_mut().tools.result = Some(core::Report {
            output: "old.wav".into(),
            info: info("old.wav", 12.0),
            source_count: 1,
            warnings: vec![],
        });
        h.run_steps(3);
        h.get_by_role_and_label(Role::Slider, label).scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Slider, label).focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(4);
        assert!(
            h.state().tools.inspect()["parameters"][key]
                .as_f64()
                .unwrap()
                > before
        );
        assert!(h.state().tools.result.is_none());
        assert!(h.state().tools.waveform.is_some());
    }
}
fn open_color(h: &mut Harness<'_, Fixture>, label: &str) {
    h.get_by_role_and_label(Role::ColorWell, label)
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::ColorWell, label).click();
    h.run_steps(4);
    assert!(egui::Popup::is_any_open(&h.ctx));
    let name = label.strip_suffix(" (hex)").unwrap();
    let rect = h
        .ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(("media-waveform-color-popup", name))))
        .unwrap();
    assert!(h.ctx.content_rect().expand(0.5).contains_rect(rect));
    assert!(
        h.ctx
            .content_rect()
            .contains_rect(h.get_by_role_and_label(Role::Button, "Done").rect())
    );
}
#[test]
fn new_audio_menus_and_color_pickers_fit_and_escape_preserves_settings() {
    for (w, h, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(w, h, dark);
        h.ctx.set_zoom_factor(1.25);
        for (id, label) in [
            ("audio-converter", "Sample rate"),
            ("audio-converter", "WAV precision"),
            ("stereo-to-mono", "Channel operation"),
            ("audio-inspector", "Save as"),
        ] {
            populated(&mut h, id);
            let before = h.state().tools.inspect()["parameters"].clone();
            open_dropdown(&mut h, label);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
            assert_eq!(h.state().tools.inspect()["parameters"], before);
        }
        populated(&mut h, "audio-waveform");
        for label in ["Waveform color (hex)", "Background color (hex)"] {
            let before = h.state().tools.inspect()["parameters"].clone();
            open_color(&mut h, label);
            h.get_by_role_and_label(Role::Button, "Done").click();
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
            open_color(&mut h, label);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
            assert_eq!(h.state().tools.inspect()["parameters"], before);
        }
    }
}
#[test]
fn waveform_hex_edit_validates_draft_and_preserves_saved_result_on_bad_hex() {
    let mut h = fixture(360.0, 640.0, true);
    populated(&mut h, "audio-waveform");
    for (label, key) in [
        ("Waveform color (hex)", "waveform_foreground"),
        ("Background color (hex)", "waveform_background"),
    ] {
        for (text, valid) in [("#2A7BC1", true), ("#GG1234", false), ("F1E2D3", true)] {
            h.state_mut().tools.result = Some(core::Report {
                output: "old.png".into(),
                info: info("source.wav", 12.0),
                source_count: 1,
                warnings: vec![],
            });
            h.run_steps(3);
            let before = h.state().tools.inspect()["parameters"][key].clone();
            h.get_by_role_and_label(Role::TextInput, label)
                .scroll_to_me();
            h.run_steps(4);
            h.get_by_role_and_label(Role::TextInput, label).focus();
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
            h.get_by_role_and_label(Role::TextInput, label)
                .type_text(text);
            h.run_steps(4);
            if valid {
                assert_ne!(h.state().tools.inspect()["parameters"][key], before);
                assert!(h.state().tools.result.is_none());
            } else {
                assert_eq!(h.state().tools.inspect()["parameters"][key], before);
                assert!(h.state().tools.result.is_some());
            }
        }
    }
}

#[test]
fn channel_task_mode_determines_output_count_even_after_generic_channel_configuration() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "stereo-to-mono");
    h.state_mut()
        .tools
        .configure(serde_json::json!({"channel_mode":"right"}))
        .unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"channels":2}))
        .unwrap();
    let r = h.state().tools.request("right.wav".into()).unwrap();
    assert_eq!(r.channels, core::AudioChannels::Mono);
    assert_eq!(r.channel_routing, core::ChannelRouting::Right);
    assert_eq!(
        h.state().tools.wav_size_estimate(),
        Some(12 * 44100 * 2 + 44)
    );
    h.state_mut()
        .tools
        .configure(serde_json::json!({"channel_mode":"swap_stereo"}))
        .unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"channels":1}))
        .unwrap();
    let r = h.state().tools.request("swap.wav".into()).unwrap();
    assert_eq!(r.channels, core::AudioChannels::Stereo);
    assert_eq!(r.channel_routing, core::ChannelRouting::SwapStereo);
    assert_eq!(
        h.state().tools.wav_size_estimate(),
        Some(12 * 44100 * 2 * 2 + 44)
    );
    h.state_mut().tools.select("audio-converter").unwrap();
    assert_eq!(
        h.state().tools.request("mono.wav".into()).unwrap().channels,
        core::AudioChannels::Mono
    );
}

#[test]
fn waveform_and_inspector_saved_results_identify_source_properties_separately() {
    let mut h = fixture(1100.0, 780.0, false);
    for (id, extension, label) in [
        ("audio-waveform", "png", "Waveform image saved · PNG"),
        ("audio-inspector", "png", "Waveform image saved · PNG"),
        ("audio-inspector", "json", "Metadata report saved · JSON"),
    ] {
        populated(&mut h, id);
        h.state_mut().tools.result = Some(core::Report {
            output: format!("saved.{extension}").into(),
            info: info("source.mp4", 12.0),
            source_count: 1,
            warnings: vec![],
        });
        h.run_steps(3);
        h.get_by_label(label).scroll_to_me();
        h.run_steps(3);
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_label(label).rect())
        );
        h.get_by_label("Source media").scroll_to_me();
        h.run_steps(3);
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_label("Source media").rect())
        );
    }
}

fn seed_video_preview(h: &mut Harness<'_, Fixture>) {
    let original = h.ctx.load_texture(
        "synthetic-video-original",
        egui::ColorImage::new(
            [160, 90],
            vec![egui::Color32::from_rgb(44, 112, 136); 160 * 90],
        ),
        egui::TextureOptions::LINEAR,
    );
    let tools = &h.state().tools;
    let (width, height) = if tools.is_video_transform() {
        let summary = core::video_summary(
            tools.sources[0].info.as_ref().unwrap(),
            &tools.video_options,
        )
        .unwrap();
        let factor = (320.0 / summary.width.max(summary.height) as f32).min(1.0);
        (
            (summary.width as f32 * factor).round().max(1.0) as usize,
            (summary.height as f32 * factor).round().max(1.0) as usize,
        )
    } else if tools.frames_mode == "current" {
        (160, 90)
    } else {
        (320, 135)
    };
    let mut pixels = vec![egui::Color32::from_rgb(166, 76, 65); width * height];
    if tools.is_frame_tool() && tools.frames_mode != "current" {
        for y in 0..height {
            for x in 0..width {
                if (x / (width / 4).max(1) + y / (height / 3).max(1)) % 2 == 0 {
                    pixels[y * width + x] = egui::Color32::from_rgb(44, 112, 136);
                }
            }
        }
    }
    let result = h.ctx.load_texture(
        "synthetic-video-result",
        egui::ColorImage::new([width, height], pixels),
        egui::TextureOptions::LINEAR,
    );
    let key = h.state().tools.video_key();
    let path = h.state().tools.sources[0].path.clone();
    h.state_mut().tools.video_preview = Some(VideoPreview {
        path,
        key,
        seconds: 0.0,
        original,
        result: Some(result),
    });
    h.run_steps(3);
}
#[test]
fn video_presets_map_native_operations_and_preserve_audio_drafts() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "audio-speed");
    h.state_mut()
        .tools
        .configure(serde_json::json!({"speed_factor":1.5,"gain_percent":135}))
        .unwrap();
    for (id, scale, crop, rotation, speed, quality) in [
        (
            "video-resize",
            50,
            core::VideoCrop::Original,
            0,
            1.0,
            core::VideoQuality::Medium,
        ),
        (
            "video-crop",
            100,
            core::VideoCrop::Square,
            0,
            1.0,
            core::VideoQuality::High,
        ),
        (
            "video-rotate",
            100,
            core::VideoCrop::Original,
            90,
            1.0,
            core::VideoQuality::High,
        ),
        (
            "video-speed",
            100,
            core::VideoCrop::Original,
            0,
            2.0,
            core::VideoQuality::High,
        ),
        (
            "video-converter",
            100,
            core::VideoCrop::Original,
            0,
            1.0,
            core::VideoQuality::High,
        ),
        (
            "video-compress",
            50,
            core::VideoCrop::Original,
            0,
            1.0,
            core::VideoQuality::Medium,
        ),
    ] {
        h.state_mut().tools.select(id).unwrap();
        let r = h.state().tools.request("new.webm".into()).unwrap();
        let core::Operation::VideoTransform { options } = r.operation else {
            panic!("Wrong transform route")
        };
        assert_eq!(options.scale_percent, scale);
        assert_eq!(options.crop, crop);
        assert_eq!(options.rotation, rotation);
        assert_eq!(options.speed, speed);
        assert_eq!(options.quality, quality);
        assert_eq!(options.format, core::VideoFormat::WebM);
        assert_eq!(r.audio_gain, 1.0);
        assert_eq!(r.transform, core::AudioTransform::Identity);
        assert_eq!(h.state().tools.inspect()["parameters"]["speed_factor"], 1.5);
        assert_eq!(h.state().tools.gain_percent, 135);
    }
    h.state_mut().tools.select("video-frames").unwrap();
    assert!(matches!(
        h.state().tools.operation().unwrap(),
        core::Operation::VideoFrames {
            options: core::FrameOptions {
                mode: core::FrameMode::Current { seconds: 0.0 },
                ..
            }
        }
    ));
    assert_eq!(h.state().tools.output_extension(), "jpg");
    h.state_mut()
        .tools
        .configure(
            serde_json::json!({"frames_mode":"many","frames_count":300,"frames_format":"png"}),
        )
        .unwrap();
    assert_eq!(h.state().tools.output_extension(), "zip");
    h.state_mut().tools.select("video-thumbnails").unwrap();
    assert!(matches!(
        h.state().tools.operation().unwrap(),
        core::Operation::VideoFrames {
            options: core::FrameOptions {
                mode: core::FrameMode::Sheet {
                    count: 12,
                    columns: 4
                },
                ..
            }
        }
    ));
}
#[test]
fn video_configuration_rejects_every_invalid_value_without_mutation() {
    let mut h = fixture(1100.0, 780.0, false);
    populated(&mut h, "video-crop");
    seed_video_preview(&mut h);
    let before = h.state().tools.inspect();
    for bad in [
        serde_json::json!({"video_start":-1,"video_crop":"original"}),
        serde_json::json!({"video_start":2,"video_end":2.01}),
        serde_json::json!({"video_end":21601}),
        serde_json::json!({"video_crop":"circle"}),
        serde_json::json!({"video_crop_x":101}),
        serde_json::json!({"video_crop_y":101}),
        serde_json::json!({"video_rotation":45}),
        serde_json::json!({"video_scale_percent":19}),
        serde_json::json!({"video_scale_percent":51}),
        serde_json::json!({"video_speed":1.1}),
        serde_json::json!({"video_speed":4.25}),
        serde_json::json!({"video_quality":"low"}),
        serde_json::json!({"video_fps":25}),
        serde_json::json!({"video_format":"avi"}),
        serde_json::json!({"frames_mode":"all"}),
        serde_json::json!({"frames_seconds":-1}),
        serde_json::json!({"frames_count":301}),
        serde_json::json!({"frames_count":1}),
        serde_json::json!({"frames_columns":0}),
        serde_json::json!({"frames_columns":11}),
        serde_json::json!({"frames_format":"gif"}),
    ] {
        assert!(h.state_mut().tools.configure(bad).is_err());
        assert_eq!(h.state().tools.inspect(), before);
    }
    h.state_mut().tools.configure(serde_json::json!({"video_start":1,"video_end":6,"video_crop":"portrait_9_16","video_crop_x":0,"video_crop_y":100,"video_rotation":270,"video_flip_horizontal":true,"video_flip_vertical":true,"video_scale_percent":75,"video_speed":1.75,"video_quality":"small","video_fps":60,"video_remove_audio":true,"video_format":"mp4"})).unwrap();
    assert_eq!(h.state().tools.output_extension(), "mp4");
    assert_eq!(h.state().tools.inspect()["video_preview"]["original"], true);
    assert_eq!(h.state().tools.inspect()["video_preview"]["result"], false);
    h.state_mut()
        .tools
        .configure(serde_json::json!({"video_start":null,"video_end":null}))
        .unwrap();
    assert!(h.state().tools.video_options.start.is_none());
    assert!(h.state().tools.video_options.end.is_none());
}
#[test]
fn video_slider_keyboard_changes_invalidate_processed_side_preserve_source_preview() {
    let mut h = fixture(360.0, 640.0, true);
    h.ctx.set_zoom_factor(1.25);
    for (id, label, key) in [
        ("video-resize", "Video size (%)", "video_scale_percent"),
        ("video-crop", "Horizontal position (%)", "video_crop_x"),
        ("video-speed", "Video speed multiplier", "video_speed"),
    ] {
        populated(&mut h, id);
        seed_video_preview(&mut h);
        let before = h.state().tools.inspect()["parameters"][key]
            .as_f64()
            .unwrap();
        h.get_by_role_and_label(Role::Slider, label).scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Slider, label).focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(3);
        assert!(
            h.state().tools.inspect()["parameters"][key]
                .as_f64()
                .unwrap()
                > before
        );
        assert_eq!(h.state().tools.inspect()["video_preview"]["original"], true);
        assert_eq!(h.state().tools.inspect()["video_preview"]["result"], false);
        h.state_mut().tools.sources[0].path = "different.mp4".into();
        assert_eq!(
            h.state().tools.inspect()["video_preview"]["original"],
            false
        );
    }
}
#[test]
fn frame_modes_expose_relevant_count_columns_and_seek_without_overflow() {
    let mut h = fixture(360.0, 640.0, true);
    h.ctx.set_zoom_factor(1.25);
    for mode in ["current", "many", "sheet"] {
        populated(&mut h, "video-frames");
        h.state_mut()
            .tools
            .configure(serde_json::json!({"frames_mode":mode,"frames_count":24,"frames_columns":6}))
            .unwrap();
        h.run_steps(3);
        let seek_label = if mode == "current" {
            "Seek video"
        } else {
            "Seek original preview"
        };
        h.get_by_role_and_label(Role::Slider, seek_label)
            .scroll_to_me();
        h.run_steps(4);
        assert!(
            h.ctx
                .content_rect()
                .contains_rect(h.get_by_role_and_label(Role::Slider, seek_label).rect())
        );
        if mode != "current" {
            h.get_by_role_and_label(Role::SpinButton, "Frame count")
                .scroll_to_me();
            h.run_steps(4);
            assert!(
                h.ctx.content_rect().contains_rect(
                    h.get_by_role_and_label(Role::SpinButton, "Frame count")
                        .rect()
                )
            );
        }
        if mode == "sheet" {
            h.get_by_role_and_label(Role::SpinButton, "Sheet columns")
                .scroll_to_me();
            h.run_steps(4);
            assert!(
                h.ctx.content_rect().contains_rect(
                    h.get_by_role_and_label(Role::SpinButton, "Sheet columns")
                        .rect()
                )
            );
        }
    }
}
#[test]
fn new_video_menus_fit_and_escape_preserves_the_selected_task() {
    for (w, h, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(w, h, dark);
        h.ctx.set_zoom_factor(1.25);
        for (id, label) in [
            ("video-crop", "Crop ratio"),
            ("video-rotate", "Clockwise rotation"),
            ("video-converter", "Video format"),
            ("video-compress", "Video quality"),
            ("video-frames", "Frame output"),
            ("video-thumbnails", "Image format"),
            ("video-converter", "Frame rate"),
        ] {
            populated(&mut h, id);
            if label == "Frame rate" {
                h.get_by_label("More video settings").scroll_to_me();
                h.run_steps(3);
                h.get_by_label("More video settings").click();
                h.run_steps(3);
            }
            let before = h.state().tools.inspect()["parameters"].clone();
            open_dropdown(&mut h, label);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(!egui::Popup::is_any_open(&h.ctx));
            assert_eq!(h.state().tools.inspect()["parameters"], before);
        }
    }
}

#[test]
fn frame_image_export_actions_are_distinct_from_waveform_and_report_actions() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        for id in ["video-frames", "video-thumbnails"] {
            populated(&mut h, id);
            for format in ["png", "jpeg"] {
                h.state_mut()
                    .tools
                    .configure(serde_json::json!({"frames_format":format}))
                    .unwrap();
                h.run_steps(3);
                assert!(
                    h.ctx
                        .content_rect()
                        .contains_rect(h.get_by_role_and_label(Role::Button, "Save image…").rect())
                );
            }
            h.state_mut()
                .tools
                .configure(serde_json::json!({"frames_mode":"many","frames_format":"png"}))
                .unwrap();
            h.run_steps(3);
            h.get_by_role_and_label(Role::Button, "Save a copy…");
        }
        populated(&mut h, "audio-waveform");
        h.get_by_role_and_label(Role::Button, "Save waveform…");
        populated(&mut h, "audio-inspector");
        h.get_by_role_and_label(Role::Button, "Save report…");
        h.state_mut()
            .tools
            .configure(serde_json::json!({"inspector_export":"png"}))
            .unwrap();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Save waveform…");
    }
}

// Deliberately inherit the host's roomy defaults: a local layout must not pass
// only because the standalone harness starts with tighter egui spacing.
fn density_fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut h = fixture(width, height, dark);
    h.ctx.global_style_mut(|style| {
        style.spacing.item_spacing = vec2(10.0, 10.0);
        style.spacing.button_padding = vec2(12.0, 8.0);
        style.spacing.interact_size.y = 44.0;
    });
    h.ctx.set_zoom_factor(1.25);
    h.run_steps(3);
    h
}

#[test]
fn compact_desktop_source_keeps_main_control_and_processed_preview_above_actions() {
    let mut h = density_fixture(1100.0, 780.0, false);
    for (id, role, control) in [
        ("video-resize", Role::Slider, "Video size (%)"),
        ("video-crop", Role::ComboBox, "Crop ratio"),
        ("video-rotate", Role::ComboBox, "Clockwise rotation"),
        ("video-speed", Role::Slider, "Video speed multiplier"),
        ("video-converter", Role::ComboBox, "Video format"),
        ("video-compress", Role::ComboBox, "Video quality"),
    ] {
        populated(&mut h, id);
        h.ctx.memory_mut(|m| m.data.clear());
        seed_video_preview(&mut h);
        let content = h.ctx.content_rect();
        let save = h.get_by_role_and_label(Role::Button, "Save a copy…").rect();
        let setting = h.get_by_role_and_label(role, control).rect();
        let preview_time = h
            .get_by_role_and_label(Role::SpinButton, "Preview time (mm:ss)")
            .rect();
        let update_preview = h
            .get_by_role_and_label(Role::Button, "Update preview")
            .rect();
        let original = h.get_by_label("Original video frame").rect();
        let processed = h.get_by_label("Processed video preview").rect();
        for (name, rect) in [
            ("main setting", setting),
            ("preview time", preview_time),
            ("update preview", update_preview),
            ("original", original),
            ("processed", processed),
        ] {
            assert!(
                content.contains_rect(rect),
                "{id}: {name} outside initial viewport: {rect:?}"
            );
            assert!(
                rect.bottom() < save.top(),
                "{id}: {name} overlaps fixed actions"
            );
            assert!(rect.width() > 0.0 && rect.height() > 0.0);
        }
        assert!(
            save.height() >= 35.5,
            "36 logical points provide a 45-pixel target at 125%"
        );
        assert!(
            setting.top() < content.height() * 0.48,
            "source summary consumes the working area"
        );
        let parameters = h.state().tools.inspect()["parameters"].clone();
        let (tx, receiver) = mpsc::channel();
        h.state_mut().tools.job = Some(Job {
            cancel: Arc::new(AtomicBool::new(false)),
            receiver,
        });
        h.state_mut().tools.status = "Rendering synthetic task…".into();
        h.run_steps(3);
        for (role, label) in [
            (Role::SpinButton, "Preview time (mm:ss)"),
            (Role::Button, "Update preview"),
        ] {
            assert!(
                h.get_by_role_and_label(role, label)
                    .accesskit_node()
                    .is_disabled(),
                "{id}: relocated {label} must stay disabled while busy"
            );
        }
        assert_eq!(h.state().tools.inspect()["parameters"], parameters);
        assert_eq!(h.state().tools.inspect()["video_preview"]["result"], true);
        let cancel = h.get_by_role_and_label(Role::Button, "Cancel task");
        assert!(h.ctx.content_rect().contains_rect(cancel.rect()));
        tx.send(Event::Finished).unwrap();
        h.run_steps(3);
        assert!(!h.state().tools.is_busy());
    }
}

#[test]
fn compact_library_keeps_two_card_rows_visible_with_host_spacing() {
    let h = density_fixture(1100.0, 780.0, false);
    let content = h.ctx.content_rect();
    for label in [
        "Trim video",
        "Remove video audio",
        "Resize video",
        "Crop video",
    ] {
        let rect = h.get_by_role_and_label(Role::Button, label).rect();
        assert!(
            content.contains_rect(rect),
            "library task below initial viewport: {label}"
        );
        assert!(rect.height() >= 35.5);
    }
    let search = h
        .get_by_role_and_label(Role::TextInput, "Search media tools")
        .rect();
    assert!(content.contains_rect(search));
}

#[test]
fn compact_narrow_actions_and_long_filename_preserve_bounds_and_source_access() {
    let mut h = density_fixture(360.0, 640.0, true);
    let long_path = PathBuf::from(
        "/synthetic/projects/Original exports/Very long recording name with meaningful words and a final distinguishing suffix 2026-12-11 session-B.mp4",
    );
    for id in ["video-resize", "video-frames", "video-thumbnails"] {
        populated(&mut h, id);
        h.state_mut().tools.sources[0].path = long_path.clone();
        h.state_mut().tools.sources[0].info = Some(info(long_path.to_str().unwrap(), 12.0));
        h.ctx.memory_mut(|m| m.data.clear());
        h.run_steps(3);
        let label = file_name(&long_path);
        let source = h.get_by_role_and_label(Role::Button, &label);
        let source_rect = source.rect();
        assert!(source_rect.left() >= h.ctx.content_rect().left());
        assert!(source_rect.right() <= h.ctx.content_rect().right());
        let save_label = h.state().tools.save_action_label();
        for action in ["Inspect media", save_label] {
            let rect = h.get_by_role_and_label(Role::Button, action).rect();
            assert!(h.ctx.content_rect().contains_rect(rect), "{id}: {action}");
            assert!(
                rect.height() >= 43.5,
                "narrow action target fell below 44 logical points"
            );
        }
        h.get_by_role_and_label(Role::Button, "Open source")
            .scroll_to_me();
        h.run_steps(4);
        let open = h.get_by_role_and_label(Role::Button, "Open source");
        assert!(h.ctx.content_rect().contains_rect(open.rect()));
        open.click();
        h.run_steps(3);
        assert_eq!(
            h.state_mut().tools.take_open_result(),
            Some(long_path.clone())
        );
        assert_eq!(h.state().tools.sources[0].path, long_path);
    }
}

#[test]
fn compact_multi_source_selection_resets_source_specific_state_without_removing_files() {
    let mut h = density_fixture(1100.0, 780.0, false);
    populated(&mut h, "video-resize");
    seed_video_preview(&mut h);
    h.state_mut().tools.sources.push(Source {
        path: PathBuf::from("other-recording.mp4"),
        info: Some(info("other-recording.mp4", 5.0)),
    });
    h.state_mut().tools.range_touched = true;
    h.state_mut().tools.stream_index = Some(1);
    h.state_mut().tools.result = Some(core::Report {
        output: PathBuf::from("old-copy.mp4"),
        info: info("old-copy.mp4", 12.0),
        source_count: 1,
        warnings: Vec::new(),
    });
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "other-recording.mp4")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "other-recording.mp4")
        .click();
    h.run_steps(3);
    assert_eq!(h.state().tools.active, 1);
    assert_eq!(h.state().tools.sources.len(), 2);
    assert_eq!(
        h.state().tools.sources[0].path,
        PathBuf::from("synthetic-media.mp4")
    );
    assert_eq!(h.state().tools.stream_index, None);
    assert!(!h.state().tools.range_touched);
    assert!(h.state().tools.result.is_none());
    assert_eq!(
        h.state().tools.inspect()["video_preview"]["original"],
        false
    );
    assert_eq!(h.state().tools.inspect()["video_preview"]["result"], false);
}

#[test]
fn compact_join_rows_reorder_selected_clip_and_busy_state_preserves_queue() {
    let mut h = density_fixture(1100.0, 780.0, false);
    populated(&mut h, "audio-joiner");
    h.get_by_role_and_label(Role::Button, "2. second-clip.wav")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "2. second-clip.wav")
        .click();
    h.run_steps(3);
    assert_eq!(h.state().tools.active, 1);
    h.query_all_by_role_and_label(Role::Button, "Move up")
        .find(|node| !node.accesskit_node().is_disabled())
        .unwrap()
        .scroll_to_me();
    h.run_steps(4);
    h.query_all_by_role_and_label(Role::Button, "Move up")
        .find(|node| !node.accesskit_node().is_disabled())
        .unwrap()
        .click();
    h.run_steps(3);
    assert_eq!(h.state().tools.active, 0);
    assert_eq!(
        h.state().tools.sources[0].path,
        PathBuf::from("second-clip.wav")
    );
    assert_eq!(
        h.state()
            .tools
            .request(PathBuf::from("joined.wav"))
            .unwrap()
            .sources,
        vec![
            PathBuf::from("second-clip.wav"),
            PathBuf::from("synthetic-media.mp4")
        ]
    );
    for label in ["Move up", "Move down"] {
        let nodes: Vec<_> = h.query_all_by_role_and_label(Role::Button, label).collect();
        assert_eq!(nodes.len(), 2);
        assert_eq!(
            nodes
                .iter()
                .filter(|node| node.accesskit_node().is_disabled())
                .count(),
            1,
            "only the corresponding list endpoint is disabled while idle"
        );
    }
    let before: Vec<_> = h
        .state()
        .tools
        .sources
        .iter()
        .map(|s| s.path.clone())
        .collect();
    let parameters = h.state().tools.inspect()["parameters"].clone();
    let (tx, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    h.state_mut().tools.job = Some(Job {
        cancel: cancel.clone(),
        receiver,
    });
    h.state_mut().tools.status = "Rendering synthetic task…".into();
    h.run_steps(3);
    for label in [
        "All media tools",
        "Add files…",
        "Clear files",
        "Move up",
        "Move down",
        "Remove",
        "Open source",
    ] {
        let nodes: Vec<_> = h.query_all_by_role_and_label(Role::Button, label).collect();
        assert!(!nodes.is_empty(), "missing busy control: {label}");
        assert!(
            nodes.iter().all(|node| node.accesskit_node().is_disabled()),
            "busy control enabled: {label}"
        );
    }
    assert!(h.state_mut().tools.browse().is_err());
    assert!(h.state_mut().tools.clear_queue().is_err());
    assert!(
        h.state_mut()
            .tools
            .add_paths(vec![PathBuf::from("third.wav")])
            .is_err()
    );
    assert!(
        h.state_mut()
            .tools
            .configure(serde_json::json!({"source_order":[1,0]}))
            .is_err()
    );
    h.state_mut().tools.move_source(0, 1);
    h.state_mut().tools.remove_source(0);
    assert_eq!(
        h.state()
            .tools
            .sources
            .iter()
            .map(|s| s.path.clone())
            .collect::<Vec<_>>(),
        before
    );
    assert_eq!(h.state().tools.inspect()["parameters"], parameters);
    assert_eq!(h.state().tools.active, 0);
    let cancel_button = h.get_by_role_and_label(Role::Button, "Cancel task");
    assert!(h.ctx.content_rect().contains_rect(cancel_button.rect()));
    cancel_button.click();
    h.run_steps(3);
    assert!(cancel.load(Ordering::Relaxed));
    tx.send(Event::Finished).unwrap();
    h.run_steps(3);
    assert!(!h.state().tools.is_busy());
    assert_eq!(
        h.state()
            .tools
            .sources
            .iter()
            .map(|s| s.path.clone())
            .collect::<Vec<_>>(),
        before
    );
}

#[test]
fn tool_scope_rejected_media_routes_are_absent_and_selection_preserves_draft() {
    let listed = MediaTools::tools();
    let listed = listed.as_array().unwrap();
    assert_eq!(listed.len(), 21);
    let mut media = MediaTools::default();
    media.select("audio-volume").unwrap();
    media
        .configure(serde_json::json!({"gain_percent": 120}))
        .unwrap();
    let before = media.inspect();
    for tool in TOOLS {
        let appears = listed.iter().any(|item| item["id"] == tool.id);
        if polymath_local_tools::tool_scope::is_enabled(tool.id) {
            assert!(appears);
        } else {
            assert!(!appears);
            assert!(media.select(tool.id).unwrap_err().contains("removed"));
            assert_eq!(media.inspect(), before);
        }
    }
}

#[test]
fn tool_scope_rejected_media_configuration_is_atomic() {
    let mut media = MediaTools::default();
    media.selected = TOOLS.iter().position(|tool| tool.id == "video-trim");
    let before = media.inspect();
    assert!(
        media
            .configure(serde_json::json!({"video_start": 1.0}))
            .unwrap_err()
            .contains("removed")
    );
    assert_eq!(media.inspect(), before);
}

#[test]
fn tool_scope_media_library_search_excludes_rejected_cards() {
    let mut h = fixture(1100.0, 780.0, false);
    h.state_mut().tools.query = "video-trim".into();
    h.run_steps(3);
    assert!(h.query_by_label("No media tools found").is_some());
    h.state_mut().tools.query = "audio-volume".into();
    h.run_steps(3);
    let tool = enabled_tools()
        .find(|tool| tool.id == "audio-volume")
        .unwrap();
    h.get_by_role_and_label(Role::Button, tool.name).click();
    h.run_steps(3);
    assert_eq!(h.state().tools.inspect()["tool"], "audio-volume");
}
