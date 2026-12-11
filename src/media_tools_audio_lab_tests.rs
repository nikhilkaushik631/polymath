//! Focused audio-lab events and bounded GPU states; no runtime, dialog or playback.
use super::tests::{Fixture, fixture, info};
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const IDS: [&str; 7] = [
    "normalize-audio",
    "audio-spectrogram",
    "tone-generator",
    "binaural-beats",
    "dtmf-generator",
    "frequency-sweep",
    "metronome",
];

fn lab_fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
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
fn save_label(id: &str) -> &'static str {
    if id == "audio-spectrogram" {
        "Save image…"
    } else {
        "Save WAV…"
    }
}
fn control(id: &str) -> (Role, &'static str) {
    match id {
        "normalize-audio" => (Role::Slider, "Target peak (dBFS)"),
        "audio-spectrogram" => (Role::ComboBox, "Frequency axis"),
        "tone-generator" | "binaural-beats" => (Role::Slider, "Frequency (Hz)"),
        "dtmf-generator" => (Role::TextInput, "Keypad sequence"),
        "frequency-sweep" => (Role::Slider, "Start frequency (Hz)"),
        "metronome" => (Role::Slider, "Tempo (BPM)"),
        _ => unreachable!(),
    }
}
fn scroll(h: &mut Harness<'_, Fixture>, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(4);
}
fn seed_spectrum(h: &mut Harness<'_, Fixture>) {
    let pixels = (0..768)
        .flat_map(|y| {
            (0..1536).map(move |x| {
                if (80..1504).contains(&x) && (24..704).contains(&y) {
                    if (y as i32 - (640 - x / 4) as i32).abs() < 5 {
                        egui::Color32::from_rgb(255, 231, 128)
                    } else {
                        egui::Color32::from_rgb(12, 18, 32)
                    }
                } else {
                    egui::Color32::from_rgb(38, 42, 48)
                }
            })
        })
        .collect();
    let texture = h.ctx.load_texture(
        "synthetic-lab-spectrum",
        egui::ColorImage::new([1536, 768], pixels),
        egui::TextureOptions::LINEAR,
    );
    let tools = &mut h.state_mut().tools;
    let mut metadata = audio_info("synthetic-spectrum.png", 2, 44100, 12.0);
    metadata
        .tags
        .insert("strongest_frequency_hz".into(), "1500".into());
    metadata
        .tags
        .insert("source_sample_rate".into(), "44100".into());
    metadata
        .tags
        .insert("source_duration_seconds".into(), "12".into());
    tools.spectrogram_preview = Some((
        tools.sources[0].path.clone(),
        tools.lab_key(),
        texture,
        metadata,
        vec![],
    ));
}
fn seed_result(h: &mut Harness<'_, Fixture>, id: &str) {
    let generator = h.state().tools.is_generator();
    if id == "audio-spectrogram" {
        seed_spectrum(h);
    }
    let output = PathBuf::from(if id == "audio-spectrogram" {
        "synthetic-spectrum.png"
    } else {
        "synthetic-sound.wav"
    });
    let (channels, rate, duration) = if generator {
        let value = h.state().tools.generator_summary_value();
        (
            value["channels"].as_u64().unwrap() as u32,
            value["sample_rate"].as_u64().unwrap() as u32,
            value["duration_seconds"].as_f64().unwrap(),
        )
    } else {
        (2, 44100, 12.0)
    };
    let mut metadata = audio_info(output.to_str().unwrap(), channels, rate, duration);
    if id == "audio-spectrogram" {
        metadata.container = "png".into();
        metadata.duration = 0.0;
        metadata.streams.clear();
        metadata.bit_rate = None;
        metadata.size_bytes = 32000;
    }
    h.state_mut().tools.result = Some(core::Report {
        output,
        info: metadata,
        source_count: if generator { 0 } else { 1 },
        warnings: vec![],
    });
    h.run_steps(3);
}

#[test]
fn generators_need_no_source_and_presets_do_not_autoplay_or_open_dialogs() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = lab_fixture(width, height, dark);
        for id in &IDS[2..] {
            populate(&mut h, id);
            assert_eq!(h.state().tools.inspect()["required_sources"], 0);
            assert!(h.state().tools.sources.is_empty());
            for label in [
                "Add files…",
                "Inspect media",
                "Open source",
                "Play original",
            ] {
                assert!(
                    h.query_by_role_and_label(Role::Button, label).is_none(),
                    "{id}: {label}"
                );
            }
            assert!(h.query_by_role_and_label(Role::Button, "Play").is_some());
            let save = h.get_by_role_and_label(Role::Button, "Save WAV…");
            assert!(h.ctx.content_rect().contains_rect(save.rect()));
            assert!(save.rect().height() >= if width < 600.0 { 43.5 } else { 35.5 });
            assert!(
                !h.state().tools.inspect()["playback_busy"]
                    .as_bool()
                    .unwrap()
            );
            assert!(!h.state().tools.is_busy());
            match h.state().tools.export_request(PathBuf::new()).unwrap() {
                audio_lab::ExportRequest::Generate(r) => {
                    assert!(r.preview_seconds.is_none());
                    assert_eq!(r.options.volume_percent, 30);
                }
                _ => panic!("source-free task dispatched through a source pipeline"),
            }
        }
        populate(&mut h, "tone-generator");
        scroll(&mut h, Role::Button, "C4");
        h.get_by_role_and_label(Role::Button, "C4").click();
        h.run_steps(3);
        assert_eq!(h.state().tools.lab.generator.frequency_hz, 261.63);
        assert_eq!(
            h.state()
                .tools
                .generate_request(PathBuf::new())
                .unwrap()
                .options
                .frequency_hz,
            261.63
        );
        scroll(&mut h, Role::Slider, "Volume (%)");
        h.get_by_role_and_label(Role::Slider, "Volume (%)").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(3);
        assert!(h.state().tools.lab.generator.volume_percent > 30);
        assert!(!h.state().tools.is_busy());
        assert_eq!(h.state().tools.inspect()["playback_busy"], false);
    }
}

#[test]
fn lab_configure_is_atomic_and_routes_analysis_without_generic_audio_options() {
    let mut h = lab_fixture(1100.0, 780.0, false);
    populate(&mut h, "tone-generator");
    let before = h.state().tools.inspect()["parameters"].clone();
    for invalid in [
        serde_json::json!({"generator_frequency_hz":261.63,"generator_volume_percent":0}),
        serde_json::json!({"generator_bpm":120,"generator_beats_per_bar":8}),
        serde_json::json!({"generator_beat_hz":1.25}),
        serde_json::json!({"generator_digits":"1☎2"}),
        serde_json::json!({"generator_duration_seconds":301}),
        serde_json::json!({"normalize_target_dbfs":-0.25}),
        serde_json::json!({"spectrogram_axis":"unknown"}),
        serde_json::json!({"spectrogram_quality":"ultra"}),
        serde_json::json!({"spectrogram_noise_floor_db":-141}),
    ] {
        assert!(h.state_mut().tools.configure(invalid).is_err());
        assert_eq!(h.state().tools.inspect()["parameters"], before);
    }
    populate(&mut h, "normalize-audio");
    h.state_mut()
        .tools
        .configure(serde_json::json!({"normalize_target_dbfs":-6.5,"wav_encoding":"pcm24"}))
        .unwrap();
    match h.state().tools.export_request(PathBuf::new()).unwrap() {
        audio_lab::ExportRequest::Normalize(r) => {
            assert_eq!(r.target_dbfs, -6.5);
            assert_eq!(r.wav_encoding, core::WavEncoding::Pcm24);
            assert_eq!(r.source, PathBuf::from("synthetic-audio.wav"));
        }
        _ => panic!("normalize dispatch"),
    }
    populate(&mut h, "audio-spectrogram");
    h.state_mut().tools.configure(serde_json::json!({"spectrogram_axis":"linear","spectrogram_quality":"fine","spectrogram_noise_floor_db":-120})).unwrap();
    match h.state().tools.export_request(PathBuf::new()).unwrap() {
        audio_lab::ExportRequest::Spectrogram(r) => {
            assert!(matches!(r.options.axis, core::FrequencyAxis::Linear));
            assert!(matches!(r.options.quality, core::SpectrogramQuality::Fine));
            assert_eq!(r.options.noise_floor_db, -120.0);
        }
        _ => panic!("spectrogram dispatch"),
    }
}

#[test]
fn lab_stale_previews_and_invalid_play_do_not_start_work() {
    let mut h = lab_fixture(1100.0, 780.0, false);
    populate(&mut h, "audio-spectrogram");
    seed_spectrum(&mut h);
    h.run_steps(3);
    assert_eq!(h.state().tools.inspect()["spectrogram_preview"], true);
    h.state_mut()
        .tools
        .configure(serde_json::json!({"spectrogram_noise_floor_db":-100}))
        .unwrap();
    h.run_steps(3);
    assert_eq!(h.state().tools.inspect()["spectrogram_preview"], false);
    seed_spectrum(&mut h);
    h.state_mut().tools.sources[0].path = PathBuf::from("another-source.wav");
    h.run_steps(3);
    assert_eq!(h.state().tools.inspect()["spectrogram_preview"], false);
    populate(&mut h, "tone-generator");
    scroll(&mut h, Role::Button, "Play");
    h.state_mut().tools.lab.generator.frequency_hz = 0.0;
    // Invalid requests must fail before any afplay/subprocess worker is created.
    assert!(h.state_mut().tools.play_selection().is_err());
    assert!(!h.state().tools.is_busy());
    assert_eq!(h.state().tools.inspect()["playback_busy"], false);
}

#[test]
fn lab_busy_cancel_preserves_parameters_and_fixed_actions() {
    let mut h = lab_fixture(360.0, 640.0, true);
    for id in IDS {
        populate(&mut h, id);
        let before = h.state().tools.inspect()["parameters"].clone();
        let (tx, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        h.state_mut().tools.job = Some(Job {
            cancel: cancel.clone(),
            receiver,
        });
        h.state_mut().tools.status = "Preparing synthetic task…".into();
        h.run_steps(3);
        let (role, label) = control(id);
        scroll(&mut h, role, label);
        assert!(
            h.get_by_role_and_label(role, label)
                .accesskit_node()
                .is_disabled(),
            "{id}"
        );
        assert!(
            h.state_mut()
                .tools
                .configure(serde_json::json!({"generator_volume_percent":45}))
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
        assert!(!h.state().tools.is_busy());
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
fn lab_dropdown_escape_preserves_values() {
    let mut h = lab_fixture(360.0, 640.0, true);
    for (id, label) in [
        ("normalize-audio", "WAV precision"),
        ("audio-spectrogram", "Frequency axis"),
        ("audio-spectrogram", "Analysis quality"),
        ("tone-generator", "Waveform"),
        ("metronome", "Beats per bar"),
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
#[ignore = "Bounded synthetic Audio lab GPU states; set MEDIA_AUDIO_LAB_CAPTURE_DIR"]
fn media_audio_lab_layout_captures() {
    let output =
        PathBuf::from(std::env::var_os("MEDIA_AUDIO_LAB_CAPTURE_DIR").expect("capture directory"));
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
        let mut h = lab_fixture(width, height, dark);
        for id in IDS {
            for state in ["top", "controls", "result", "error", "busy"] {
                populate(&mut h, id);
                let mut finish = None;
                match state {
                    "controls" => {
                        let (role, label) = control(id);
                        scroll(&mut h, role, label);
                    }
                    "result" => {
                        seed_result(&mut h, id);
                        scroll(&mut h, Role::Button, "Open result");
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
                    save_label(id)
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
                assert!(total <= 8 * 1024 * 1024);
                rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":state,"bytes":bytes,"review":"pending"}));
                if let Some(tx) = finish {
                    tx.send(Event::Finished).unwrap();
                    h.run_steps(3);
                }
            }
        }
        for (id, label, suffix) in [
            ("normalize-audio", "WAV precision", "precision"),
            ("audio-spectrogram", "Frequency axis", "axis"),
            ("audio-spectrogram", "Analysis quality", "quality"),
            ("tone-generator", "Waveform", "waveform"),
            ("metronome", "Beats per bar", "meter"),
        ] {
            populate(&mut h, id);
            dropdown(&mut h, label);
            let name = format!("{profile}-{id}-{suffix}-popup.png");
            let path = output.join(&name);
            h.render().unwrap().save(&path).unwrap();
            let bytes = std::fs::metadata(path).unwrap().len();
            total += bytes;
            assert!(total <= 8 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"tool":id,"state":format!("{suffix}-popup"),"bytes":bytes,"review":"pending"}));
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
    }
    assert_eq!(rows.len(), if profile_filter.is_some() { 40 } else { 80 });
    let manifest = profile_filter
        .map(|p| format!("audio-lab-manifest-{p}.json"))
        .unwrap_or_else(|| "audio-lab-manifest.json".into());
    std::fs::write(output.join(manifest),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic Audio lab components; no native dialog/playback/package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
}
