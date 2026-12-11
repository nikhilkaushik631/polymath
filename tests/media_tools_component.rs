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

    fn execute(job: &Value, cancel: &AtomicBool) -> Result<Value, String> {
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
