//! Actual media utility sources, independent CLI fixture exchange, and UI tests.
//! No app installation, OS input, network, or user media is involved.
#![allow(dead_code)]
#[path = "../src/external_tools.rs"]
mod external_tools;
#[path = "../src/home_fonts.rs"]
mod home_fonts;
#[path = "../src/icon_data.rs"]
mod icon_data;
#[path = "../src/icons.rs"]
mod icons;
#[path = "../src/media_tools.rs"]
mod media_tools;
#[path = "../src/media_tools_core.rs"]
mod media_tools_core;
#[path = "../src/ui_kit.rs"]
mod ui_kit;
#[path = "../src/workspace.rs"]
mod workspace;
pub use workspace::Workspace;

#[cfg(test)]
mod independent_exchange {
    use super::media_tools_core as core;
    use serde_json::{Value, json};
    use std::path::PathBuf;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use std::time::{Duration, Instant};

    fn number(job: &Value, name: &str, default: f64) -> f64 {
        job[name].as_f64().unwrap_or(default)
    }

    fn video_options(job: &Value) -> Result<core::VideoOptions, String> {
        let value = &job["video_options"];
        let mut options = core::VideoOptions::default();
        options.start = value["start"].as_f64();
        options.end = value["end"].as_f64();
        options.crop = match value["crop"].as_str().unwrap_or("original") {
            "original" => core::VideoCrop::Original,
            "1:1" => core::VideoCrop::Square,
            "9:16" => core::VideoCrop::Portrait9x16,
            "4:5" => core::VideoCrop::Portrait4x5,
            "16:9" => core::VideoCrop::Landscape16x9,
            "4:3" => core::VideoCrop::Landscape4x3,
            _ => return Err("Unknown QA video crop".into()),
        };
        options.crop_x = value["position_x_percent"]
            .as_u64()
            .unwrap_or(50)
            .try_into()
            .map_err(|_| "QA crop x exceeds u8")?;
        options.crop_y = value["position_y_percent"]
            .as_u64()
            .unwrap_or(50)
            .try_into()
            .map_err(|_| "QA crop y exceeds u8")?;
        options.rotation = value["rotation_degrees"]
            .as_u64()
            .unwrap_or(0)
            .try_into()
            .map_err(|_| "QA rotation exceeds u16")?;
        options.flip_horizontal = value["flip_horizontal"].as_bool().unwrap_or(false);
        options.flip_vertical = value["flip_vertical"].as_bool().unwrap_or(false);
        options.scale_percent = value["scale_percent"]
            .as_u64()
            .unwrap_or(100)
            .try_into()
            .map_err(|_| "QA scale exceeds u8")?;
        options.speed = number(value, "speed", 1.0);
        options.fps = value["fps"]
            .as_u64()
            .unwrap_or(30)
            .try_into()
            .map_err(|_| "QA fps exceeds u32")?;
        options.remove_audio = value["remove_audio"].as_bool().unwrap_or(false);
        options.quality = match value["quality"].as_str().unwrap_or("high") {
            "high" => core::VideoQuality::High,
            "medium" => core::VideoQuality::Medium,
            "small" => core::VideoQuality::Small,
            _ => return Err("Unknown QA video quality".into()),
        };
        options.format = match value["format"].as_str().unwrap_or("webm") {
            "mp4" => core::VideoFormat::Mp4,
            "webm" => core::VideoFormat::WebM,
            _ => return Err("Unknown QA video format".into()),
        };
        Ok(options)
    }

    fn frame_options(job: &Value) -> Result<core::FrameOptions, String> {
        let value = &job["frame_options"];
        let count = value["count"]
            .as_u64()
            .unwrap_or(12)
            .try_into()
            .map_err(|_| "QA frame count exceeds u16")?;
        let columns = value["columns"]
            .as_u64()
            .unwrap_or(4)
            .try_into()
            .map_err(|_| "QA columns exceed u8")?;
        let mode = match value["mode"].as_str().unwrap_or("current") {
            "current" => core::FrameMode::Current {
                seconds: number(value, "seconds", 0.0),
            },
            "many" => core::FrameMode::Many { count },
            "sheet" => core::FrameMode::Sheet { count, columns },
            _ => return Err("Unknown QA frame mode".into()),
        };
        let format = match value["format"].as_str().unwrap_or("jpeg") {
            "jpeg" => core::FrameFormat::Jpeg,
            "png" => core::FrameFormat::Png,
            _ => return Err("Unknown QA frame format".into()),
        };
        Ok(core::FrameOptions { mode, format })
    }

    // JSON strings for nonfinite values are confined to this QA transport. They
    // exercise the typed core API without writing invalid JSON or weakening it.
    fn lab_number(job: &Value, name: &str, default: f64) -> f64 {
        match job[name].as_str() {
            Some("NaN") => f64::NAN,
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            _ => number(job, name, default),
        }
    }

    fn audio_lab_execute(job: &Value, cancel: &AtomicBool) -> Result<Value, String> {
        let output = PathBuf::from(job["output"].as_str().ok_or("QA output missing")?);
        let action = job["action"].as_str().unwrap_or("export");
        if job["tool"].as_str() == Some("generate-audio") {
            let value = &job["generator"];
            let kind = match value["kind"].as_str().unwrap_or("tone") {
                "tone" => core::GeneratorKind::Tone,
                "binaural" => core::GeneratorKind::Binaural,
                "dtmf" => core::GeneratorKind::Dtmf,
                "sweep" => core::GeneratorKind::Sweep,
                "metronome" => core::GeneratorKind::Metronome,
                "noise" => core::GeneratorKind::Noise,
                _ => return Err("Unknown QA generator kind".into()),
            };
            let waveform = match value["waveform"].as_str().unwrap_or("sine") {
                "sine" => core::GeneratorWaveform::Sine,
                "square" => core::GeneratorWaveform::Square,
                "sawtooth" => core::GeneratorWaveform::Sawtooth,
                "triangle" => core::GeneratorWaveform::Triangle,
                _ => return Err("Unknown QA generator waveform".into()),
            };
            let options = core::GeneratorOptions {
                frequency_hz: lab_number(value, "frequency_hz", 440.0),
                waveform,
                noise_color: match value["noise_color"].as_str().unwrap_or("white") {
                    "white" => core::NoiseColor::White,
                    "pink" => core::NoiseColor::Pink,
                    "brown" => core::NoiseColor::Brown,
                    _ => return Err("Unknown QA noise color".into()),
                },
                noise_seed: value["noise_seed"].as_u64().unwrap_or(1),
                beat_hz: lab_number(value, "beat_hz", 10.0),
                sweep_start_hz: lab_number(value, "from_hz", 20.0),
                sweep_end_hz: lab_number(value, "to_hz", 20000.0),
                bpm: value["tempo_bpm"]
                    .as_u64()
                    .unwrap_or(120)
                    .try_into()
                    .map_err(|_| "QA tempo exceeds u16")?,
                beats_per_bar: value["meter"]
                    .as_u64()
                    .unwrap_or(4)
                    .try_into()
                    .map_err(|_| "QA meter exceeds u8")?,
                digits: value["sequence"].as_str().unwrap_or("555-0123").into(),
                duration_seconds: lab_number(job, "duration_seconds", 10.0),
                volume_percent: job["volume_percent"]
                    .as_u64()
                    .unwrap_or(30)
                    .try_into()
                    .map_err(|_| "QA volume exceeds u8")?,
            };
            let request = core::GenerateRequest {
                kind,
                output,
                options,
                preview_seconds: if action == "preview" {
                    Some(lab_number(job, "preview_seconds", 30.0))
                } else {
                    None
                },
            };
            if action == "summary" {
                return serde_json::to_value(core::validate_generate(&request)?)
                    .map_err(|e| e.to_string());
            }
            return serde_json::to_value(core::generate(&request, cancel)?)
                .map_err(|e| e.to_string());
        }
        let source = PathBuf::from(job["sources"][0].as_str().ok_or("QA source missing")?);
        let stream_index = job["stream_index"]
            .as_u64()
            .map(u32::try_from)
            .transpose()
            .map_err(|_| "QA stream index exceeds u32")?;
        if matches!(
            job["tool"].as_str(),
            Some("reverse-audio" | "remove-silence")
        ) {
            let kind = if job["tool"].as_str() == Some("reverse-audio") {
                core::FinishKind::Reverse
            } else {
                core::FinishKind::RemoveSilence
            };
            let wav_encoding = match job["wav_encoding"].as_str().unwrap_or("pcm16") {
                "pcm16" => core::WavEncoding::Pcm16,
                "pcm24" => core::WavEncoding::Pcm24,
                "float32" => core::WavEncoding::Float32,
                _ => return Err("Unknown QA WAV encoding".into()),
            };
            let value = &job["silence_options"];
            let request = core::FinishRequest {
                kind,
                source,
                output,
                stream_index,
                wav_encoding,
                silence: core::SilenceOptions {
                    threshold_dbfs: lab_number(value, "threshold_dbfs", -40.0),
                    minimum_ms: value["minimum_ms"]
                        .as_u64()
                        .unwrap_or(250)
                        .try_into()
                        .map_err(|_| "QA quiet duration exceeds u32")?,
                    padding_ms: value["padding_ms"]
                        .as_u64()
                        .unwrap_or(50)
                        .try_into()
                        .map_err(|_| "QA quiet padding exceeds u32")?,
                },
            };
            let report = if action == "preview" {
                core::finish_preview(&request, cancel)?
            } else {
                core::finish(&request, cancel)?
            };
            return serde_json::to_value(report).map_err(|e| e.to_string());
        }
        if job["tool"].as_str() == Some("normalize-audio") {
            let wav_encoding = match job["wav_encoding"].as_str().unwrap_or("pcm16") {
                "pcm16" => core::WavEncoding::Pcm16,
                "pcm24" => core::WavEncoding::Pcm24,
                "float32" => core::WavEncoding::Float32,
                _ => return Err("Unknown QA WAV encoding".into()),
            };
            let request = core::NormalizeRequest {
                source,
                output,
                stream_index,
                wav_encoding,
                target_dbfs: lab_number(job, "target_dbfs", -1.0),
            };
            let report = if action == "preview" {
                core::normalize_preview(&request, cancel)?
            } else {
                core::normalize(&request, cancel)?
            };
            return serde_json::to_value(report).map_err(|e| e.to_string());
        }
        let value = &job["spectrogram_options"];
        let axis = match value["axis"].as_str().unwrap_or("logarithmic") {
            "logarithmic" => core::FrequencyAxis::Logarithmic,
            "linear" => core::FrequencyAxis::Linear,
            _ => return Err("Unknown QA frequency axis".into()),
        };
        let quality = match value["quality"].as_str().unwrap_or("balanced") {
            "fast" => core::SpectrogramQuality::Fast,
            "balanced" => core::SpectrogramQuality::Balanced,
            "fine" => core::SpectrogramQuality::Fine,
            _ => return Err("Unknown QA spectrogram quality".into()),
        };
        let request = core::SpectrogramRequest {
            source,
            output: output.clone(),
            stream_index,
            options: core::SpectrogramOptions {
                axis,
                quality,
                noise_floor_db: lab_number(value, "noise_floor_db", -90.0),
            },
        };
        if action == "preview" {
            let bytes = core::spectrogram_preview(&request, cancel)?;
            use std::io::Write;
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&output)
                .map_err(|e| e.to_string())?
                .write_all(&bytes)
                .map_err(|e| e.to_string())?;
            return Ok(json!({"output":output,"bytes":bytes.len()}));
        }
        serde_json::to_value(core::spectrogram(&request, cancel)?).map_err(|e| e.to_string())
    }

    fn animation_execute(job: &Value, cancel: &AtomicBool) -> Result<Value, String> {
        let sources: Vec<PathBuf> =
            serde_json::from_value(job["sources"].clone()).map_err(|e| e.to_string())?;
        let value = &job["gif_options"];
        let integer = |name: &str, default: u32| -> Result<u32, String> {
            value[name]
                .as_u64()
                .unwrap_or(u64::from(default))
                .try_into()
                .map_err(|_| format!("QA GIF {name} exceeds u32"))
        };
        let quality = match value["quality"].as_str().unwrap_or("balanced") {
            "best" => core::GifQuality::Best,
            "balanced" => core::GifQuality::Balanced,
            "fast" => core::GifQuality::Fast,
            _ => return Err("Unknown QA GIF quality".into()),
        };
        let operation = match job["tool"].as_str().unwrap_or("") {
            "gif-extract" => core::AnimationOperation::Extract {
                mode: match value["mode"].as_str().unwrap_or("all") {
                    "all" => core::GifExtractMode::All,
                    "current" => core::GifExtractMode::Current {
                        index: value["index"]
                            .as_u64()
                            .unwrap_or(0)
                            .try_into()
                            .map_err(|_| "QA GIF frame index overflow")?,
                    },
                    _ => return Err("Unknown QA GIF extraction mode".into()),
                },
            },
            "gif-images" => core::AnimationOperation::Images {
                options: core::GifMakeOptions {
                    width: integer("width", 0)?,
                    height: integer("height", 0)?,
                    fit: match value["fit"].as_str().unwrap_or("fit") {
                        "fit" => core::GifFit::Fit,
                        "fill" => core::GifFit::Fill,
                        _ => return Err("Unknown QA GIF fit".into()),
                    },
                    background: if value["background"].is_null() {
                        [255, 255, 255]
                    } else {
                        serde_json::from_value(value["background"].clone())
                            .map_err(|e| e.to_string())?
                    },
                    delay_ms: integer("delay_ms", 100)?,
                    loop_forever: value["loop_forever"].as_bool().unwrap_or(true),
                    quality,
                },
            },
            "gif-video" => core::AnimationOperation::Video {
                options: core::VideoGifOptions {
                    start: lab_number(value, "start", 0.0),
                    end: if value["end"].is_null() {
                        None
                    } else {
                        Some(lab_number(value, "end", 0.0))
                    },
                    width: integer("width", 0)?,
                    fps: integer("fps", 10)?,
                    loop_forever: value["loop_forever"].as_bool().unwrap_or(true),
                    quality,
                },
            },
            _ => return Err("Unknown QA animation operation".into()),
        };
        let request = core::AnimationRequest { sources, operation };
        let output = PathBuf::from(
            job["output"]
                .as_str()
                .ok_or("QA animation output missing")?,
        );
        match job["action"].as_str().unwrap_or("export") {
            "inspect" => serde_json::to_value(core::gif_probe(
                request.sources.first().ok_or("QA GIF source missing")?,
                cancel,
            )?)
            .map_err(|e| e.to_string()),
            "summary" => serde_json::to_value(core::animation_summary(&request, cancel)?)
                .map_err(|e| e.to_string()),
            "preview" => {
                use std::io::Write;
                let preview = core::animation_preview(&request, cancel)?;
                let mut frames = Vec::new();
                let parent = output.parent().ok_or("QA preview parent missing")?;
                let stem = output
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or("QA preview stem missing")?;
                for (number, frame) in preview.frames.into_iter().enumerate() {
                    let image = image::RgbaImage::from_raw(frame.width, frame.height, frame.rgba)
                        .ok_or("QA preview RGBA size mismatch")?;
                    let mut bytes = std::io::Cursor::new(Vec::new());
                    image::DynamicImage::ImageRgba8(image)
                        .write_to(&mut bytes, image::ImageFormat::Png)
                        .map_err(|e| e.to_string())?;
                    let path = parent.join(format!("{stem}-frame-{number:04}.png"));
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&path)
                        .map_err(|e| e.to_string())?
                        .write_all(bytes.get_ref())
                        .map_err(|e| e.to_string())?;
                    frames.push(json!({"index":frame.index,"width":frame.width,"height":frame.height,"delay_cs":frame.delay_cs,"png":path}));
                }
                Ok(json!({"summary":preview.summary,"truncated":preview.truncated,"frames":frames}))
            }
            "export" => serde_json::to_value(core::export_animation(&request, &output, cancel)?)
                .map_err(|e| e.to_string()),
            _ => Err("Unknown QA animation action".into()),
        }
    }

    fn execute(job: &Value, cancel: &AtomicBool) -> Result<Value, String> {
        if matches!(
            job["tool"].as_str(),
            Some("gif-extract" | "gif-images" | "gif-video")
        ) {
            return animation_execute(job, cancel);
        }
        if matches!(
            job["tool"].as_str(),
            Some(
                "generate-audio"
                    | "normalize-audio"
                    | "audio-spectrogram"
                    | "reverse-audio"
                    | "remove-silence"
            )
        ) {
            return audio_lab_execute(job, cancel);
        }
        let sources: Vec<PathBuf> =
            serde_json::from_value(job["sources"].clone()).map_err(|e| e.to_string())?;
        let first = sources.first().ok_or("QA job has no source")?;
        let output = PathBuf::from(job["output"].as_str().unwrap_or(""));
        match job["action"].as_str().unwrap_or("export") {
            "waveform" => {
                let stream_index = job["stream_index"].as_u64().map(|n| n.try_into().unwrap());
                return serde_json::to_value(core::waveform(first, stream_index, cancel)?)
                    .map_err(|e| e.to_string());
            }
            "probe" => {
                return serde_json::to_value(core::probe(first, cancel)?)
                    .map_err(|e| e.to_string());
            }
            "video-summary" => {
                let info = core::probe(first, cancel)?;
                return serde_json::to_value(core::video_summary(&info, &video_options(job)?)?)
                    .map_err(|e| e.to_string());
            }
            "thumbnail" | "transformed-thumbnail" | "frames-thumbnail" => {
                let png = match job["action"].as_str() {
                    Some("transformed-thumbnail") => core::transformed_thumbnail(
                        first,
                        &video_options(job)?,
                        number(job, "seconds", 0.0),
                        cancel,
                    )?,
                    Some("frames-thumbnail") => {
                        core::frames_thumbnail(first, &frame_options(job)?, cancel)?
                    }
                    _ => core::thumbnail(first, number(job, "seconds", 0.0), cancel)?,
                };
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&output)
                    .map_err(|e| e.to_string())?;
                file.write_all(&png).map_err(|e| e.to_string())?;
                return Ok(json!({"output":output,"bytes":png.len()}));
            }
            _ => {}
        }
        let format = match job["format"].as_str().unwrap_or("wav") {
            "wav" => core::AudioFormat::Wav,
            "m4a" => core::AudioFormat::M4a,
            _ => return Err("Unknown QA format".into()),
        };
        let stream_index = job["stream_index"].as_u64().map(|n| n.try_into().unwrap());
        let operation = match job["tool"].as_str().unwrap_or("") {
            "video-trim" => core::Operation::VideoTrim {
                start: number(job, "start", 0.0),
                end: number(job, "end", 1.0),
            },
            "mute-video" => core::Operation::MuteVideo,
            "video-transform" => core::Operation::VideoTransform {
                options: video_options(job)?,
            },
            "video-frames" => core::Operation::VideoFrames {
                options: frame_options(job)?,
            },
            "extract-audio" => core::Operation::ExtractAudio {
                stream_index,
                format,
            },
            "audio-trimmer" => core::Operation::AudioTrim {
                start: number(job, "start", 0.0),
                end: number(job, "end", 1.0),
                stream_index,
                format,
            },
            "audio-joiner" => core::Operation::AudioJoin { format },
            "audio-volume" => core::Operation::AudioVolume {
                gain: number(job, "gain", 1.0),
                stream_index,
                format,
            },
            "audio-process" => core::Operation::AudioProcess {
                stream_index,
                format,
            },
            "waveform-export" => core::Operation::WaveformExport { stream_index },
            "video-inspector" => core::Operation::Inspect,
            _ => return Err("Unknown QA media tool".into()),
        };
        let mut request = core::Request::new(operation, sources, output);
        request.audio_start = job["audio_start"].as_f64();
        request.audio_end = job["audio_end"].as_f64();
        request.audio_gain = number(job, "audio_gain", 1.0);
        request.fade_in = number(job, "fade_in", 0.0);
        request.fade_out = number(job, "fade_out", 0.0);
        request.join_gap = number(job, "join_gap", 0.0);
        request.join_crossfade = number(job, "join_crossfade", 0.0);
        request.transform = match job["transform"]["kind"].as_str().unwrap_or("identity") {
            "identity" => core::AudioTransform::Identity,
            "speed" => core::AudioTransform::Speed {
                factor: number(&job["transform"], "factor", 1.0),
            },
            "tempo" => core::AudioTransform::Tempo {
                factor: number(&job["transform"], "factor", 1.0),
            },
            "pitch" => core::AudioTransform::Pitch {
                semitones: number(&job["transform"], "semitones", 0.0),
            },
            _ => return Err("Unknown QA transform".into()),
        };
        request.output_sample_rate = job["output_sample_rate"]
            .as_u64()
            .map(u32::try_from)
            .transpose()
            .map_err(|_| "QA sample rate exceeds u32")?;
        request.wav_encoding = match job["wav_encoding"].as_str().unwrap_or("pcm16") {
            "pcm16" => core::WavEncoding::Pcm16,
            "pcm24" => core::WavEncoding::Pcm24,
            "float32" => core::WavEncoding::Float32,
            _ => return Err("Unknown QA WAV encoding".into()),
        };
        request.channel_routing = match job["channel_routing"].as_str().unwrap_or("standard") {
            "standard" => core::ChannelRouting::Standard,
            "swap_stereo" => core::ChannelRouting::SwapStereo,
            "left" => core::ChannelRouting::Left,
            "right" => core::ChannelRouting::Right,
            _ => return Err("Unknown QA channel routing".into()),
        };
        if let Some(options) = job["waveform_options"].as_object() {
            let options = Value::Object(options.clone());
            request.waveform_options = core::WaveformOptions {
                width: options["width"]
                    .as_u64()
                    .unwrap_or(1280)
                    .try_into()
                    .map_err(|_| "QA waveform width exceeds u32")?,
                height: options["height"]
                    .as_u64()
                    .unwrap_or(320)
                    .try_into()
                    .map_err(|_| "QA waveform height exceeds u32")?,
                foreground: serde_json::from_value(options["foreground"].clone())
                    .map_err(|e| format!("QA foreground: {e}"))?,
                background: serde_json::from_value(options["background"].clone())
                    .map_err(|e| format!("QA background: {e}"))?,
            };
        }
        request.channels = if job["channels"].as_str() == Some("mono") {
            core::AudioChannels::Mono
        } else {
            core::AudioChannels::Stereo
        };
        let report = if job["action"].as_str() == Some("preview") {
            core::execute_preview(&request, cancel)?
        } else {
            core::execute(&request, cancel)?
        };
        serde_json::to_value(report).map_err(|e| e.to_string())
    }

    #[test]
    #[ignore = "Run only from bounded media_tools_smoke.py with synthetic fixtures"]
    fn media_tools_qa_requests() {
        let input = PathBuf::from(std::env::var_os("POLYMATH_MEDIA_TOOLS_REQUEST").unwrap());
        let output = PathBuf::from(std::env::var_os("POLYMATH_MEDIA_TOOLS_RESPONSE").unwrap());
        let bytes = std::fs::read(input).unwrap();
        assert!(bytes.len() <= 1024 * 1024);
        let jobs: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
        assert!(jobs.len() <= 128);
        let mut outcomes = Vec::new();
        for job in jobs {
            let cancel = Arc::new(AtomicBool::new(job["cancel"].as_bool().unwrap_or(false)));
            let delayed = job["cancel_after_ms"].as_u64().map(|ms| {
                assert!(ms <= 1000);
                let cancel = cancel.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(ms));
                    cancel.store(true, Ordering::Relaxed);
                })
            });
            let start = Instant::now();
            let result = execute(&job, &cancel);
            if let Some(thread) = delayed {
                thread.join().unwrap();
            }
            outcomes.push(match result {
                Ok(result) => json!({"id":job["id"],"ok":true,"result":result,"elapsed_ms":start.elapsed().as_millis()}),
                Err(error) => json!({"id":job["id"],"ok":false,"error":error,"elapsed_ms":start.elapsed().as_millis()}),
            });
        }
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)
            .unwrap();
        file.write_all(&serde_json::to_vec_pretty(&outcomes).unwrap())
            .unwrap();
    }
}
