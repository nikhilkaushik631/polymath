use super::*;

fn request(operation: Operation) -> Request {
    Request::new(
        operation,
        vec![PathBuf::from("/missing/source.wav")],
        PathBuf::from("/missing/output.wav"),
    )
}
fn audio_info(rate: u32, channels: u32, duration: f64) -> MediaInfo {
    MediaInfo {
        path: PathBuf::from("/synthetic/input.wav"),
        size_bytes: 1024,
        duration,
        container: "wav".into(),
        bit_rate: None,
        tags: BTreeMap::new(),
        metadata_truncated: false,
        streams: vec![MediaStream {
            index: 2,
            kind: "audio".into(),
            codec: "pcm_s16le".into(),
            width: None,
            height: None,
            display_width: None,
            display_height: None,
            rotation: None,
            fps: None,
            sample_rate: Some(rate),
            channels: Some(channels),
            channel_layout: None,
            bit_rate: None,
            duration: Some(duration),
            start_time: None,
            sample_format: Some("s16".into()),
            bits_per_sample: Some(16),
            bits_per_raw_sample: None,
            tags: BTreeMap::new(),
        }],
    }
}
fn filter(command: &Command) -> String {
    let args: Vec<_> = command
        .get_args()
        .map(|v| v.to_string_lossy().into_owned())
        .collect();
    let index = args
        .iter()
        .position(|v| v == "-filter_complex")
        .expect("filter");
    args[index + 1].clone()
}

#[test]
fn invalid_controls_fail_before_filesystem_access() {
    for operation in [
        Operation::AudioVolume {
            gain: 4.01,
            stream_index: None,
            format: AudioFormat::Wav,
        },
        Operation::AudioVolume {
            gain: f64::NAN,
            stream_index: None,
            format: AudioFormat::Wav,
        },
        Operation::AudioTrim {
            start: 0.0,
            end: 0.1,
            stream_index: None,
            format: AudioFormat::Wav,
        },
        Operation::AudioTrim {
            start: -1.0,
            end: 2.0,
            stream_index: None,
            format: AudioFormat::Wav,
        },
    ] {
        assert!(validate_request(&request(operation)).is_err());
    }
    let mut r = request(Operation::AudioJoin {
        format: AudioFormat::Wav,
    });
    r.join_gap = 1.0;
    r.join_crossfade = 0.5;
    assert!(validate_request(&r).is_err());
    r.join_gap = 0.0;
    r.join_crossfade = f64::NAN;
    assert!(validate_request(&r).is_err());
    r.join_crossfade = 0.0;
    r.fade_in = -1.0;
    assert!(validate_request(&r).is_err());
    r.fade_in = 0.0;
    r.audio_start = Some(1.0);
    assert!(validate_request(&r).is_err());
    let mut r = request(Operation::AudioVolume {
        gain: 2.0,
        stream_index: None,
        format: AudioFormat::Wav,
    });
    r.audio_gain = 3.0;
    assert!(validate_request(&r).is_err());
    r.audio_gain = 2.0;
    assert!(validate_request(&r).is_ok());
}

#[test]
fn cancellation_precedes_filesystem_and_runtime_discovery() {
    let cancel = AtomicBool::new(true);
    let r = request(Operation::ExtractAudio {
        stream_index: None,
        format: AudioFormat::Wav,
    });
    assert!(
        execute(&r, &cancel)
            .expect_err("cancelled")
            .contains("cancelled")
    );
    assert!(
        probe(Path::new("/missing/source.wav"), &cancel)
            .expect_err("cancelled")
            .contains("cancelled")
    );
    assert!(
        process::run(
            &mut Command::new("nonexistent-worker"),
            &cancel,
            Duration::from_millis(10),
            None
        )
        .expect_err("cancelled")
        .contains("cancelled")
    );
}

#[test]
fn probe_parses_rotation_stream_selection_and_audio_rate() {
    let mut value = serde_json::json!({"format":{"format_name":"mov","duration":"3.5"},"streams":[
        {"index":0,"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"avg_frame_rate":"30000/1001","side_data_list":[{"rotation":-90}]},
        {"index":1,"codec_type":"audio","codec_name":"aac","sample_rate":"44100","channels":2}]});
    let parse = |v: &Value| {
        parse_info(
            PathBuf::from("/input.mp4"),
            1000,
            &serde_json::to_vec(v).expect("json"),
        )
    };
    let info = parse(&value).expect("probe");
    assert_eq!(info.streams[0].display_width, Some(1080));
    assert_eq!(info.streams[0].display_height, Some(1920));
    assert_eq!(info.streams[1].sample_rate, Some(44100));
    assert!((info.streams[0].fps.expect("fps") - 29.97002997).abs() < 0.00001);
    assert_eq!(selected_audio(&info, Some(1)).expect("audio"), 1);
    assert!(selected_audio(&info, Some(0)).is_err());
    value["streams"][0]["width"] = serde_json::json!(65535);
    assert!(parse(&value).is_err());
}

#[test]
fn join_preserves_first_rate_order_and_explicit_transition_duration() {
    let sources = vec![audio_info(44100, 1, 2.0), audio_info(48000, 2, 3.0)];
    let mut r = request(Operation::AudioJoin {
        format: AudioFormat::Wav,
    });
    r.sources.push(PathBuf::from("/missing/other.wav"));
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(
        prepare_audio(&mut cmd, &r, &sources).expect("join"),
        (5.0, 44100)
    );
    let graph = filter(&cmd);
    assert!(graph.contains("pan=stereo|c0=c0|c1=c0"));
    assert!(graph.contains("[a0][a1]concat=n=2:v=0:a=1"));
    assert!(!graph.contains("amix"));
    assert!(!graph.contains("48000"));
    r.join_gap = 0.5;
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(prepare_audio(&mut cmd, &r, &sources).expect("gap").0, 5.5);
    assert!(filter(&cmd).contains("[a0][gap0][a1]concat=n=3"));
    r.join_gap = 0.0;
    r.join_crossfade = 0.5;
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(
        prepare_audio(&mut cmd, &r, &sources).expect("crossfade").0,
        4.5
    );
    assert!(filter(&cmd).contains("acrossfade=d=0.500000:c1=tri:c2=tri"));
    r.join_crossfade = 2.0;
    assert!(prepare_audio(&mut Command::new("ffmpeg"), &r, &sources).is_err());
}

#[test]
fn trim_mono_gain_and_fades_apply_exactly_once() {
    let mut r = request(Operation::AudioVolume {
        gain: 4.0,
        stream_index: Some(2),
        format: AudioFormat::Wav,
    });
    r.audio_gain = 4.0;
    r.channels = AudioChannels::Mono;
    r.audio_start = Some(1.0);
    r.audio_end = Some(4.0);
    r.fade_in = 0.5;
    r.fade_out = 1.0;
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(
        prepare_audio(&mut cmd, &r, &[audio_info(44100, 2, 5.0)]).expect("volume"),
        (3.0, 44100)
    );
    let graph = filter(&cmd);
    assert!(graph.contains("atrim=start=1.000000:end=4.000000"));
    assert!(graph.contains("pan=mono|c0=0.500000000000*c0+0.500000000000*c1"));
    assert_eq!(graph.matches("volume=4.000000000").count(), 1);
    assert!(graph.contains("afade=t=out:st=2.000000:d=1.000000"));
    r.fade_in = 3.0;
    assert!(
        prepare_audio(
            &mut Command::new("ffmpeg"),
            &r,
            &[audio_info(44100, 2, 5.0)]
        )
        .is_err()
    );
}

#[test]
fn publication_never_replaces_existing_files_and_stage_is_cleaned() {
    let base = std::env::temp_dir().join(format!(
        "polymath-media-test-{}-{}",
        std::process::id(),
        WORK_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&base).expect("directory");
    let source = base.join("source.wav");
    fs::write(&source, b"original").expect("source");
    let output = base.join("copy.wav");
    let stage_path;
    {
        let work = WorkDir::create(&base).expect("work");
        stage_path = work.0.clone();
        let stage = work.0.join("result.wav");
        fs::write(&stage, b"rendered").expect("stage");
        publish(&stage, &output, &AtomicBool::new(false)).expect("publish");
        assert!(publish(&stage, &output, &AtomicBool::new(false)).is_err());
        assert!(publish(&stage, &source, &AtomicBool::new(false)).is_err());
        assert_eq!(fs::read(&source).expect("source"), b"original");
        assert_eq!(fs::read(&output).expect("output"), b"rendered");
    }
    assert!(!stage_path.exists());
    fs::remove_dir_all(base).expect("cleanup");
}

#[test]
fn extraction_uses_selected_stream_duration_instead_of_longer_container() {
    let mut info = audio_info(44100, 1, 10.0);
    info.streams[0].duration = Some(2.0);
    let request = request(Operation::ExtractAudio {
        stream_index: Some(2),
        format: AudioFormat::Wav,
    });
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(
        prepare_audio(&mut cmd, &request, &[info])
            .expect("short stream")
            .0,
        2.0
    );
    assert!(filter(&cmd).contains("asetpts=PTS-STARTPTS,atrim=start=0.000000:end=2.000000"));
}

#[test]
fn audio_transforms_validate_bounds_and_identity() {
    for transform in [
        AudioTransform::Identity,
        AudioTransform::Speed { factor: 1.0 },
        AudioTransform::Tempo { factor: 1.0 },
        AudioTransform::Pitch { semitones: 0.0 },
    ] {
        assert_eq!(transform.output_duration(12.0).unwrap(), 12.0);
        assert_eq!(timing_filter(transform, 44100).unwrap(), "");
    }
    for transform in [
        AudioTransform::Speed { factor: f64::NAN },
        AudioTransform::Tempo { factor: 4.01 },
        AudioTransform::Pitch { semitones: 0.25 },
        AudioTransform::Pitch { semitones: 12.5 },
    ] {
        assert!(transform.output_duration(12.0).is_err());
    }
    assert_eq!(
        AudioTransform::Tempo { factor: 0.25 }
            .output_duration(12.0)
            .unwrap(),
        48.0
    );
    assert_eq!(tempo_filter(0.25), "atempo=0.5,atempo=0.500000000000,");
    assert!(
        AudioTransform::Identity
            .output_duration(f64::INFINITY)
            .is_err()
    );
}

#[test]
fn transformed_fades_follow_output_duration_and_routing_is_explicit() {
    let mut r = request(Operation::AudioProcess {
        stream_index: Some(2),
        format: AudioFormat::Wav,
    });
    r.audio_start = Some(10.0);
    r.audio_end = Some(130.0);
    r.transform = AudioTransform::Speed { factor: 2.0 };
    r.fade_in = 45.0;
    r.fade_out = 15.0;
    r.output_sample_rate = Some(48000);
    r.channel_routing = ChannelRouting::SwapStereo;
    let mut cmd = Command::new("ffmpeg");
    assert_eq!(
        prepare_audio(&mut cmd, &r, &[audio_info(44100, 2, 150.0)]).unwrap(),
        (60.0, 48000)
    );
    let graph = filter(&cmd);
    assert!(graph.contains("pan=stereo|c0=c1|c1=c0,asetrate=88200,aresample=48000"));
    assert!(graph.contains("afade=t=out:st=45.000000:d=15.000000"));
    r.fade_in = 46.0;
    assert!(
        prepare_audio(
            &mut Command::new("ffmpeg"),
            &r,
            &[audio_info(44100, 2, 150.0)]
        )
        .is_err()
    );
    assert!(channel_filter(1, AudioChannels::Mono, ChannelRouting::Right).is_err());
    assert!(channel_filter(2, AudioChannels::Mono, ChannelRouting::SwapStereo).is_err());
    assert_eq!(
        channel_filter(2, AudioChannels::Stereo, ChannelRouting::Right).unwrap(),
        "pan=stereo|c0=c1|c1=c1,"
    );
}

#[test]
fn waveform_raster_has_exact_margins_and_cancellation() {
    let wave = Waveform {
        duration: 1.0,
        peaks: vec![0.0, 0.5, 1.0],
        peak_dbfs: Some(0.0),
        rms_dbfs: Some(-3.0),
    };
    let options = WaveformOptions {
        width: 320,
        height: 128,
        foreground: [13, 17, 23],
        background: [241, 242, 243],
    };
    let pixels = waveform_pixels(&wave, &options, &AtomicBool::new(false)).unwrap();
    assert_eq!(pixels.len(), 320 * 128 * 3);
    assert_eq!(&pixels[..3], &options.background);
    assert_eq!(&pixels[pixels.len() - 3..], &options.background);
    assert!(pixels.chunks_exact(3).any(|p| p == options.foreground));
    assert!(waveform_pixels(&wave, &options, &AtomicBool::new(true)).is_err());
    assert!(
        waveform_pixels(
            &wave,
            &WaveformOptions {
                width: u32::MAX,
                ..options
            },
            &AtomicBool::new(false)
        )
        .is_err()
    );
}

#[test]
fn audio_metadata_budget_truncates_utf8_safely() {
    let mut budget = 10;
    let mut truncated = false;
    let tags = bounded_tags(
        &serde_json::json!({"title":"éééééééé"}),
        &mut budget,
        &mut truncated,
    );
    assert!(truncated);
    assert_eq!(tags["title"], "éé");
    assert!(budget <= 1);
    let mut budget = 65536;
    let mut truncated = false;
    let tags = bounded_tags(
        &serde_json::json!({"comment":"a".repeat(3000)}),
        &mut budget,
        &mut truncated,
    );
    assert_eq!(tags["comment"].len(), 2048);
    assert!(truncated);
}
