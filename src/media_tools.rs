//! Native, local media tasks. All probing and conversion runs on a cancellable worker.
use crate::{media_tools_core as core, ui_kit};
use egui::{RichText, vec2};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
#[path = "media_tools_animation.rs"]
mod animation;
#[path = "media_tools_audio_lab.rs"]
mod audio_lab;
#[path = "media_tools_config.rs"]
mod configuration;
#[path = "media_tools_playback.rs"]
mod playback;
#[path = "media_tools_presentation.rs"]
mod presentation;
#[path = "media_tools_video.rs"]
mod video;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    VideoTrim,
    Mute,
    Extract,
    AudioTrim,
    Join,
    Volume,
    Inspect,
    Fade,
    Channels,
    AudioInspect,
    Waveform,
    Convert,
    Speed,
    Tempo,
    Pitch,
    VideoResize,
    VideoCrop,
    VideoRotate,
    VideoSpeed,
    VideoConvert,
    VideoCompress,
    VideoFrames,
    VideoThumbnails,
    Normalize,
    Spectrogram,
    Tone,
    Binaural,
    Dtmf,
    Sweep,
    Metronome,
    Reverse,
    RemoveSilence,
    Noise,
    GifFrames,
    GifMaker,
    VideoGif,
}
struct Tool {
    id: &'static str,
    name: &'static str,
    group: &'static str,
    detail: &'static str,
    icon: &'static str,
    kind: Kind,
}
const TOOLS: &[Tool] = &[
    Tool {
        id: "video-trim",
        name: "Trim video",
        group: "Video",
        detail: "Keep a precise time range in a new MP4.",
        icon: "scissors",
        kind: Kind::VideoTrim,
    },
    Tool {
        id: "mute-video",
        name: "Remove video audio",
        group: "Video",
        detail: "Save the video with every audio track removed.",
        icon: "film",
        kind: Kind::Mute,
    },
    Tool {
        id: "extract-audio",
        name: "Extract audio",
        group: "Audio",
        detail: "Save a chosen soundtrack as WAV or M4A.",
        icon: "headphones",
        kind: Kind::Extract,
    },
    Tool {
        id: "audio-trimmer",
        name: "Trim audio",
        group: "Audio",
        detail: "Keep the part you need, with optional fades.",
        icon: "scissors",
        kind: Kind::AudioTrim,
    },
    Tool {
        id: "audio-joiner",
        name: "Join audio",
        group: "Audio",
        detail: "Arrange clips in order and export one audio file.",
        icon: "list-ordered",
        kind: Kind::Join,
    },
    Tool {
        id: "audio-volume",
        name: "Adjust audio volume",
        group: "Audio",
        detail: "Reduce or amplify a soundtrack in a new copy.",
        icon: "sliders-horizontal",
        kind: Kind::Volume,
    },
    Tool {
        id: "video-inspector",
        name: "Inspect media",
        group: "Inspect",
        detail: "Read duration, tracks, codecs and display dimensions.",
        icon: "info",
        kind: Kind::Inspect,
    },
    Tool {
        id: "audio-fade",
        name: "Fade audio",
        group: "Audio",
        detail: "Shape a smooth beginning and ending for a new audio copy.",
        icon: "sliders-horizontal",
        kind: Kind::Fade,
    },
    Tool {
        id: "stereo-to-mono",
        name: "Convert audio channels",
        group: "Audio",
        detail: "Mix to mono, duplicate, swap, or isolate a stereo channel.",
        icon: "sliders-horizontal",
        kind: Kind::Channels,
    },
    Tool {
        id: "audio-inspector",
        name: "Inspect audio",
        group: "Inspect",
        detail: "Read audio properties and measured signal levels.",
        icon: "info",
        kind: Kind::AudioInspect,
    },
    Tool {
        id: "audio-waveform",
        name: "View audio waveform",
        group: "Audio",
        detail: "Inspect the sound envelope and save its waveform image.",
        icon: "headphones",
        kind: Kind::Waveform,
    },
    Tool {
        id: "audio-converter",
        name: "Convert audio",
        group: "Audio",
        detail: "Choose the sample rate and WAV precision for a new copy.",
        icon: "headphones",
        kind: Kind::Convert,
    },
    Tool {
        id: "audio-speed",
        name: "Change audio speed",
        group: "Audio",
        detail: "Change duration and pitch together, like changing tape speed.",
        icon: "sliders-horizontal",
        kind: Kind::Speed,
    },
    Tool {
        id: "audio-tempo",
        name: "Change audio tempo",
        group: "Audio",
        detail: "Change duration while keeping the original pitch.",
        icon: "sliders-horizontal",
        kind: Kind::Tempo,
    },
    Tool {
        id: "audio-pitch",
        name: "Shift audio pitch",
        group: "Audio",
        detail: "Raise or lower pitch while keeping the duration.",
        icon: "sliders-horizontal",
        kind: Kind::Pitch,
    },
    Tool {
        id: "video-resize",
        name: "Resize video",
        group: "Video",
        detail: "Scale a video down while keeping its proportions.",
        icon: "film",
        kind: Kind::VideoResize,
    },
    Tool {
        id: "video-crop",
        name: "Crop video",
        group: "Video",
        detail: "Choose an aspect ratio and position the visible area.",
        icon: "film",
        kind: Kind::VideoCrop,
    },
    Tool {
        id: "video-rotate",
        name: "Rotate video",
        group: "Video",
        detail: "Turn or mirror a video in a new copy.",
        icon: "film",
        kind: Kind::VideoRotate,
    },
    Tool {
        id: "video-speed",
        name: "Change video speed",
        group: "Video",
        detail: "Change playback speed while preserving audio pitch.",
        icon: "sliders-horizontal",
        kind: Kind::VideoSpeed,
    },
    Tool {
        id: "video-converter",
        name: "Convert video",
        group: "Video",
        detail: "Save a compatible MP4 or WebM copy.",
        icon: "film",
        kind: Kind::VideoConvert,
    },
    Tool {
        id: "video-compress",
        name: "Compress video",
        group: "Video",
        detail: "Balance dimensions and quality for a smaller copy.",
        icon: "sliders-horizontal",
        kind: Kind::VideoCompress,
    },
    Tool {
        id: "video-frames",
        name: "Extract video frames",
        group: "Video",
        detail: "Save one frame or a collection of evenly spaced stills.",
        icon: "film",
        kind: Kind::VideoFrames,
    },
    Tool {
        id: "video-thumbnails",
        name: "Make a thumbnail sheet",
        group: "Video",
        detail: "Create a contact sheet to scan a video at a glance.",
        icon: "film",
        kind: Kind::VideoThumbnails,
    },
    Tool {
        id: "reverse-audio",
        name: "Reverse audio",
        group: "Audio",
        detail: "Play a whole audio track backwards and save a WAV copy.",
        icon: "headphones",
        kind: Kind::Reverse,
    },
    Tool {
        id: "remove-silence",
        name: "Remove silence",
        group: "Audio",
        detail: "Shorten quiet gaps while keeping padding around the sound.",
        icon: "scissors",
        kind: Kind::RemoveSilence,
    },
    Tool {
        id: "noise-generator",
        name: "Generate noise",
        group: "Generate",
        detail: "Create repeatable white, pink or brown noise as a WAV file.",
        icon: "headphones",
        kind: Kind::Noise,
    },
    Tool {
        id: "normalize-audio",
        name: "Normalize audio",
        group: "Audio",
        detail: "Set a shared peak level while preserving channel balance.",
        icon: "headphones",
        kind: Kind::Normalize,
    },
    Tool {
        id: "audio-spectrogram",
        name: "View audio spectrogram",
        group: "Inspect",
        detail: "See frequency energy over time and save a labeled image.",
        icon: "headphones",
        kind: Kind::Spectrogram,
    },
    Tool {
        id: "tone-generator",
        name: "Generate a tone",
        group: "Generate",
        detail: "Choose a frequency and waveform for a new sound.",
        icon: "headphones",
        kind: Kind::Tone,
    },
    Tool {
        id: "binaural-beats",
        name: "Generate stereo beats",
        group: "Generate",
        detail: "Set separate left and right tones with a frequency offset.",
        icon: "headphones",
        kind: Kind::Binaural,
    },
    Tool {
        id: "dtmf-generator",
        name: "Generate keypad tones",
        group: "Generate",
        detail: "Turn a keypad sequence into a WAV recording.",
        icon: "headphones",
        kind: Kind::Dtmf,
    },
    Tool {
        id: "frequency-sweep",
        name: "Generate a frequency sweep",
        group: "Generate",
        detail: "Move smoothly between two frequencies.",
        icon: "headphones",
        kind: Kind::Sweep,
    },
    Tool {
        id: "metronome",
        name: "Generate a metronome",
        group: "Generate",
        detail: "Create an accented beat with a selected tempo and meter.",
        icon: "headphones",
        kind: Kind::Metronome,
    },
    Tool {
        id: "gif-frames",
        name: "Extract GIF frames",
        group: "Animation",
        detail: "Inspect animation timing and save full frames as PNG or ZIP.",
        icon: "image",
        kind: Kind::GifFrames,
    },
    Tool {
        id: "gif-maker-media",
        name: "Create an animated GIF",
        group: "Animation",
        detail: "Arrange still images into a timed animation.",
        icon: "image",
        kind: Kind::GifMaker,
    },
    Tool {
        id: "video-to-gif",
        name: "Video to GIF",
        group: "Animation",
        detail: "Turn a short video interval into a looping animation.",
        icon: "film",
        kind: Kind::VideoGif,
    },
];
struct Source {
    path: PathBuf,
    info: Option<core::MediaInfo>,
}
struct FramePreview {
    path: PathBuf,
    seconds: f64,
    texture: egui::TextureHandle,
}
struct WavePreview {
    path: PathBuf,
    stream_index: Option<u32>,
    duration: f64,
    peaks: Vec<f32>,
    peak_dbfs: Option<f64>,
    rms_dbfs: Option<f64>,
}
struct FramePixels {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}
struct VideoPreview {
    path: PathBuf,
    key: String,
    seconds: f64,
    original: egui::TextureHandle,
    result: Option<egui::TextureHandle>,
}
struct Job {
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Event>,
}
enum Event {
    Animation(String, core::AnimationPreview, Option<core::GifInfo>),
    Info(usize, core::MediaInfo),
    Exported(core::Report),
    Spectrogram(PathBuf, String, FramePixels, core::MediaInfo, Vec<String>),
    Frame(PathBuf, f64, usize, usize, Vec<u8>),
    VideoPreview(PathBuf, String, f64, FramePixels, FramePixels),
    Wave(PathBuf, Option<u32>, core::Waveform),
    Picked(Vec<PathBuf>),
    Status(String),
    Error(String),
    Finished,
}
pub struct MediaTools {
    animation: animation::AnimationState,
    lab: audio_lab::LabSettings,
    spectrogram_preview: Option<(
        PathBuf,
        String,
        egui::TextureHandle,
        core::MediaInfo,
        Vec<String>,
    )>,
    selected: Option<usize>,
    query: String,
    group: String,
    sources: Vec<Source>,
    active: usize,
    start_seconds: f64,
    end_seconds: f64,
    range_touched: bool,
    trim_enabled: bool,
    stream_index: Option<u32>,
    format: core::AudioFormat,
    gain_percent: u16,
    gain_db: f64,
    speed_factor: f64,
    tempo_factor: f64,
    pitch_semitones: f64,
    output_sample_rate: Option<u32>,
    wav_encoding: core::WavEncoding,
    channel_mode: String,
    waveform_width: u32,
    waveform_height: u32,
    waveform_foreground: [u8; 3],
    waveform_background: [u8; 3],
    foreground_hex: String,
    background_hex: String,
    inspector_export: String,
    channels: u8,
    fade_in: f64,
    fade_out: f64,
    join_gap: f64,
    join_crossfade: f64,
    preview_seconds: f64,
    video_options: core::VideoOptions,
    frames_mode: String,
    frames_seconds: f64,
    frames_count: u16,
    frames_columns: u8,
    frames_format: core::FrameFormat,
    video_preview: Option<VideoPreview>,
    frame_preview: Option<FramePreview>,
    waveform: Option<WavePreview>,
    playback: playback::MediaPlayback,
    result: Option<core::Report>,
    notice: Option<String>,
    status: String,
    job: Option<Job>,
    dirty: bool,
    open_result: Option<PathBuf>,
}
impl Default for MediaTools {
    fn default() -> Self {
        Self {
            animation: animation::AnimationState::default(),
            lab: audio_lab::LabSettings::default(),
            spectrogram_preview: None,
            selected: None,
            query: String::new(),
            group: String::new(),
            sources: Vec::new(),
            active: 0,
            start_seconds: 0.0,
            end_seconds: 10.0,
            range_touched: false,
            trim_enabled: false,
            stream_index: None,
            format: core::AudioFormat::Wav,
            gain_percent: 100,
            gain_db: 0.0,
            speed_factor: 1.25,
            tempo_factor: 1.25,
            pitch_semitones: 2.0,
            output_sample_rate: None,
            wav_encoding: core::WavEncoding::Pcm16,
            channel_mode: "mono_mix".into(),
            waveform_width: 1280,
            waveform_height: 320,
            waveform_foreground: [17, 17, 17],
            waveform_background: [255, 255, 255],
            foreground_hex: "#111111".into(),
            background_hex: "#FFFFFF".into(),
            inspector_export: "json".into(),
            channels: 2,
            fade_in: 0.0,
            fade_out: 0.0,
            join_gap: 0.0,
            join_crossfade: 0.0,
            preview_seconds: 0.0,
            video_options: core::VideoOptions::default(),
            frames_mode: "current".into(),
            frames_seconds: 0.0,
            frames_count: 12,
            frames_columns: 4,
            frames_format: core::FrameFormat::Jpeg,
            video_preview: None,
            frame_preview: None,
            waveform: None,
            playback: playback::MediaPlayback::default(),
            result: None,
            notice: None,
            status: "Ready".into(),
            job: None,
            dirty: false,
            open_result: None,
        }
    }
}
impl Drop for MediaTools {
    fn drop(&mut self) {
        self.playback.stop();
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            // Give the worker a bounded opportunity to reap its process and staging file.
            // Ordinary cancellation and repaint paths remain nonblocking.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) {
                match job.receiver.recv_timeout(remaining) {
                    Ok(Event::Finished) | Err(_) => break,
                    Ok(_) => {}
                }
            }
        }
    }
}
fn enabled_tools() -> impl Iterator<Item = &'static Tool> {
    TOOLS
        .iter()
        .filter(|tool| polymath_local_tools::tool_scope::is_enabled(tool.id))
}

impl MediaTools {
    pub fn tools() -> serde_json::Value {
        serde_json::Value::Array(
            enabled_tools()
                .map(|tool| serde_json::json!({"id":tool.id,"name":tool.name,"group":tool.group,"required_sources":if audio_lab::generator_kind(tool.kind).is_some(){0}else if tool.kind==Kind::Join{2}else{1}}))
                .collect(),
        )
    }
    pub fn is_busy(&self) -> bool {
        self.job.is_some() || self.playback.is_busy()
    }
    pub fn dirty(&self) -> bool {
        self.dirty || self.is_busy()
    }
    pub fn stop_playback(&mut self) {
        self.animation.playing = false;
        self.animation.next_frame = None;
        self.playback.stop();
    }
    pub fn take_open_result(&mut self) -> Option<PathBuf> {
        self.open_result.take()
    }
    fn ensure_idle(&self) -> Result<(), String> {
        if self.is_busy() {
            Err("Wait for the current media task or cancel it first.".into())
        } else {
            Ok(())
        }
    }
    fn kind(&self) -> Option<Kind> {
        self.selected.map(|i| TOOLS[i].kind)
    }
    fn invalidate(&mut self) {
        self.invalidate_animation();
        if let Some(preview) = &mut self.video_preview {
            preview.result = None;
        }
        self.result = None;
        self.spectrogram_preview = None;
        self.dirty =
            self.is_generator() || !self.sources.is_empty() || !self.animation.images.is_empty();
        self.notice = None;
        self.status = "Ready · settings changed".into();
    }
    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !polymath_local_tools::tool_scope::is_enabled(id) {
            return Err("This media tool was removed from your tool selection.".into());
        }
        self.ensure_idle()?;
        let i = TOOLS
            .iter()
            .position(|tool| tool.id == id)
            .ok_or("Unknown media tool.")?;
        if self.selected != Some(i) {
            self.selected = Some(i);
            self.reset_video_preset(TOOLS[i].kind);
            if TOOLS[i].kind == Kind::Channels {
                self.channels = if self.channel_mode == "mono_to_stereo"
                    || self.channel_mode == "swap_stereo"
                {
                    2
                } else {
                    1
                };
            }
            self.use_source_duration();
            self.invalidate();
        }
        Ok(())
    }
    pub fn browse(&mut self) -> Result<(), String> {
        self.ensure_idle()?;
        self.stop_playback();
        self.selected = None;
        Ok(())
    }
    pub fn clear_queue(&mut self) -> Result<(), String> {
        self.ensure_idle()?;
        if self.kind() == Some(Kind::GifMaker) {
            self.animation.images.clear();
            self.animation.active_image = 0;
            self.invalidate();
            return Ok(());
        }
        self.sources.clear();
        self.frame_preview = None;
        self.video_preview = None;
        self.waveform = None;
        self.active = 0;
        self.result = None;
        self.notice = None;
        self.dirty = false;
        self.range_touched = false;
        self.status = "Ready".into();
        Ok(())
    }
    pub fn add_paths(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        self.ensure_idle()?;
        if self.kind() == Some(Kind::GifMaker) {
            if self.animation.images.len().saturating_add(paths.len()) > 1000 {
                return Err("Choose at most 1000 still images.".into());
            }
            self.animation.images.extend(paths);
            self.invalidate();
            return Ok(());
        }
        let additions: Vec<_> = paths
            .into_iter()
            .filter(|p| !self.sources.iter().any(|s| s.path == *p))
            .collect();
        if self.sources.len() + additions.len() > 32 {
            return Err("Choose at most 32 media files.".into());
        }
        for path in additions {
            if !self.sources.iter().any(|s| s.path == path) {
                self.sources.push(Source { path, info: None });
            }
        }
        self.invalidate();
        Ok(())
    }
    pub fn inspect(&self) -> serde_json::Value {
        let mut value = serde_json::json!({"tool":self.selected.map(|i|TOOLS[i].id),"busy":self.is_busy(),"dirty":self.dirty(),"active_index":self.active,
            "status":self.status,"notice":self.notice,"sources":self.sources.iter().map(|s|serde_json::json!({"name":file_name(&s.path),"info":s.info})).collect::<Vec<_>>(),
            "parameters":{"start_seconds":self.start_seconds,"end_seconds":self.end_seconds,"trim_enabled":self.trim_enabled,"stream_index":self.stream_index,"format":self.format_name(),"gain_percent":self.gain_percent,"gain_db":self.gain_db,"channels":self.channels,"fade_in":self.fade_in,"fade_out":self.fade_out,"join_gap":self.join_gap,"join_crossfade":self.join_crossfade,"preview_seconds":self.preview_seconds,"speed_factor":self.speed_factor,"tempo_factor":self.tempo_factor,"pitch_semitones":self.pitch_semitones,"output_sample_rate":self.output_sample_rate,"wav_encoding":self.wav_encoding_name(),"channel_mode":self.channel_mode,"waveform_width":self.waveform_width,"waveform_height":self.waveform_height,"waveform_foreground":self.waveform_foreground,"waveform_background":self.waveform_background,"inspector_export":self.inspector_export},
            "result":self.result,"frame_preview":self.frame_preview.is_some(),"waveform":self.waveform.is_some(),"waveform_details":self.waveform.as_ref().map(|w|serde_json::json!({"duration":w.duration,"peak_dbfs":w.peak_dbfs,"rms_dbfs":w.rms_dbfs,"bin_count":w.peaks.len()})),"playback_status":self.playback.status(),"playback_busy":self.playback.is_busy()});
        if let Some(parameters) = value["parameters"].as_object_mut() {
            if let Some(video) = self.video_parameters().as_object() {
                parameters.extend(video.clone());
            }
        }
        if let Some(parameters) = value["parameters"].as_object_mut() {
            parameters.extend(self.lab.parameters());
            parameters.extend(self.animation.options.parameters());
        }
        value["animation_preview"] = self.animation_inspect_value();
        if self.kind() == Some(Kind::GifMaker) {
            value["sources"] = serde_json::json!(
                self.animation
                    .images
                    .iter()
                    .map(|p| serde_json::json!({"name":file_name(p)}))
                    .collect::<Vec<_>>()
            );
            value["active_index"] = serde_json::json!(self.animation.active_image);
        }
        value["required_sources"] = serde_json::json!(if self.is_generator() {
            0
        } else if self.kind() == Some(Kind::Join) {
            2
        } else {
            1
        });
        value["generator_summary"] = self.generator_summary_value();
        value["spectrogram_preview"] = serde_json::json!(
            self.spectrogram_preview
                .as_ref()
                .is_some_and(
                    |(p, k, _, _, _)| self.active_source_matches(p) && *k == self.lab_key()
                )
        );
        value["spectrogram_details"] = self.spectrogram_preview.as_ref().filter(|(p,k,_,_,_)|self.active_source_matches(p)&&*k==self.lab_key()).map(|(_,_,_,info,warnings)|serde_json::json!({"tags":info.tags,"warnings":warnings})).unwrap_or(serde_json::Value::Null);
        value["video_summary"] = self.video_summary_value();
        value["video_preview"] = serde_json::json!({"original":self.video_preview.as_ref().is_some_and(|p|self.active_source_matches(&p.path)),"result":self.video_preview.as_ref().is_some_and(|p|self.active_source_matches(&p.path)&&p.result.is_some()&&p.key==self.video_key())});
        value
    }
    fn selected_duration(&self) -> Option<f64> {
        let info = self.sources.get(self.active)?.info.as_ref()?;
        Some(source_duration(info, self.kind(), self.stream_index))
    }
    fn format_name(&self) -> &'static str {
        match self.format {
            core::AudioFormat::Wav => "wav",
            core::AudioFormat::M4a => "m4a",
        }
    }
    fn output_extension(&self) -> &'static str {
        if self.is_animation() {
            return if self.kind() == Some(Kind::GifFrames) {
                if self.animation.options.extract_all {
                    "zip"
                } else {
                    "png"
                }
            } else {
                "gif"
            };
        }
        if self.is_generator() || self.is_finish() || self.kind() == Some(Kind::Normalize) {
            return "wav";
        }
        if self.kind() == Some(Kind::Spectrogram) {
            return "png";
        }
        if self.is_video_transform() {
            return self.video_options.format.extension();
        }
        if self.is_frame_tool() {
            return if self.frames_mode == "many" {
                "zip"
            } else {
                self.frames_format.extension()
            };
        }
        match self.kind() {
            Some(Kind::VideoTrim | Kind::Mute) => "mp4",
            Some(Kind::Waveform) => "png",
            Some(Kind::AudioInspect) if self.inspector_export == "png" => "png",
            Some(Kind::Inspect | Kind::AudioInspect) => "json",
            _ => self.format_name(),
        }
    }
    fn paths(&self) -> Result<Vec<PathBuf>, String> {
        if self.kind() == Some(Kind::Join) {
            if self.sources.len() < 2 {
                return Err("Add at least two audio files to join.".into());
            }
            Ok(self.sources.iter().map(|s| s.path.clone()).collect())
        } else {
            self.sources
                .get(self.active)
                .map(|s| vec![s.path.clone()])
                .ok_or_else(|| "Choose a media file first.".into())
        }
    }
    fn operation(&self) -> Result<core::Operation, String> {
        Ok(match self.kind().ok_or("Choose a media tool first.")? {
            Kind::GifFrames
            | Kind::GifMaker
            | Kind::VideoGif
            | Kind::Normalize
            | Kind::Reverse
            | Kind::RemoveSilence
            | Kind::Noise
            | Kind::Spectrogram
            | Kind::Tone
            | Kind::Binaural
            | Kind::Dtmf
            | Kind::Sweep
            | Kind::Metronome => return Err("This tool uses its dedicated typed request.".into()),
            Kind::VideoResize
            | Kind::VideoCrop
            | Kind::VideoRotate
            | Kind::VideoSpeed
            | Kind::VideoConvert
            | Kind::VideoCompress => core::Operation::VideoTransform {
                options: self.video_options.clone(),
            },
            Kind::VideoFrames | Kind::VideoThumbnails => core::Operation::VideoFrames {
                options: self.frame_options(),
            },
            Kind::VideoTrim => core::Operation::VideoTrim {
                start: self.start_seconds,
                end: self.end_seconds,
            },
            Kind::Mute => core::Operation::MuteVideo,
            Kind::Extract => core::Operation::ExtractAudio {
                stream_index: self.stream_index,
                format: self.format,
            },
            Kind::AudioTrim => core::Operation::AudioTrim {
                start: self.start_seconds,
                end: self.end_seconds,
                stream_index: self.stream_index,
                format: self.format,
            },
            Kind::Join => core::Operation::AudioJoin {
                format: self.format,
            },
            Kind::Volume => core::Operation::AudioVolume {
                gain: f64::from(self.gain_percent) / 100.0,
                stream_index: self.stream_index,
                format: self.format,
            },
            Kind::Waveform => core::Operation::WaveformExport {
                stream_index: self.stream_index,
            },
            Kind::AudioInspect if self.inspector_export == "png" => {
                core::Operation::WaveformExport {
                    stream_index: self.stream_index,
                }
            }
            Kind::Inspect | Kind::AudioInspect => core::Operation::Inspect,
            Kind::Fade
            | Kind::Channels
            | Kind::Convert
            | Kind::Speed
            | Kind::Tempo
            | Kind::Pitch => core::Operation::AudioProcess {
                stream_index: self.stream_index,
                format: self.format,
            },
        })
    }
    fn request(&self, output: PathBuf) -> Result<core::Request, String> {
        if (matches!(self.kind(), Some(Kind::VideoTrim | Kind::AudioTrim))
            || (self.trim_enabled && self.is_audio_export() && self.kind() != Some(Kind::Join)))
            && !self.range_touched
            && self
                .sources
                .get(self.active)
                .is_some_and(|source| source.info.is_none())
        {
            return Err(
                "Inspect the source to use its full duration, or enter a time range first.".into(),
            );
        }
        let mut request = core::Request::new(self.operation()?, self.paths()?, output);
        if self.is_audio_export()
            && self.kind() != Some(Kind::AudioTrim)
            && self.kind() != Some(Kind::Join)
            && self.trim_enabled
        {
            request.audio_start = Some(self.start_seconds);
            request.audio_end = Some(self.end_seconds);
        }
        if self.is_audio_export() {
            request.audio_gain = if self.kind() == Some(Kind::Fade) {
                10.0_f64.powf(self.gain_db / 20.0)
            } else {
                f64::from(self.gain_percent) / 100.0
            };
            request.channels = if self.effective_channels() == 1 {
                core::AudioChannels::Mono
            } else {
                core::AudioChannels::Stereo
            };
            request.fade_in = self.fade_in;
            request.fade_out = self.fade_out;
            request.output_sample_rate = self.output_sample_rate;
            request.wav_encoding = if self.format == core::AudioFormat::Wav {
                self.wav_encoding
            } else {
                core::WavEncoding::Pcm16
            };
            request.transform = match self.kind() {
                Some(Kind::Speed) => core::AudioTransform::Speed {
                    factor: self.speed_factor,
                },
                Some(Kind::Tempo) => core::AudioTransform::Tempo {
                    factor: self.tempo_factor,
                },
                Some(Kind::Pitch) => core::AudioTransform::Pitch {
                    semitones: self.pitch_semitones,
                },
                _ => core::AudioTransform::Identity,
            };
            if self.kind() == Some(Kind::Channels) {
                request.channel_routing = match self.channel_mode.as_str() {
                    "swap_stereo" => core::ChannelRouting::SwapStereo,
                    "left" => core::ChannelRouting::Left,
                    "right" => core::ChannelRouting::Right,
                    _ => core::ChannelRouting::Standard,
                };
            }
        }
        request.waveform_options = core::WaveformOptions {
            width: self.waveform_width,
            height: self.waveform_height,
            foreground: self.waveform_foreground,
            background: self.waveform_background,
        };
        if self.kind() == Some(Kind::Join) {
            request.join_gap = self.join_gap;
            request.join_crossfade = self.join_crossfade;
        }
        Ok(request)
    }
    fn spawn(
        &mut self,
        ctx: &egui::Context,
        status: &str,
        task: impl FnOnce(mpsc::Sender<Event>, Arc<AtomicBool>) -> Result<(), String> + Send + 'static,
    ) -> Result<(), String> {
        self.ensure_idle()?;
        let (tx, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("polymath-media-task".into())
            .spawn(move || {
                if let Err(error) = task(tx.clone(), worker_cancel) {
                    let _ = tx.send(Event::Error(error));
                }
                let _ = tx.send(Event::Finished);
                ctx.request_repaint();
            })
            .map_err(|e| format!("Could not start media task: {e}"))?;
        self.animation.playing = false;
        self.animation.next_frame = None;
        self.job = Some(Job { cancel, receiver });
        self.notice = None;
        self.status = status.into();
        Ok(())
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        self.playback.tick();
        self.tick_animation(ctx);
        let events: Vec<_> = self
            .job
            .as_ref()
            .map(|j| j.receiver.try_iter().collect())
            .unwrap_or_default();
        let mut picked = None;
        for event in events {
            match event {
                Event::Animation(key, preview, info) => {
                    self.receive_animation(key, preview, info, ctx)
                }
                Event::Info(index, info) => {
                    if let Some(source) = self.sources.get_mut(index) {
                        source.info = Some(info);
                    }
                    if index == self.active {
                        self.use_source_duration();
                    }
                }
                Event::Frame(path, seconds, width, height, rgba) => {
                    let image = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
                    self.frame_preview = Some(FramePreview {
                        path,
                        seconds,
                        texture: ctx.load_texture(
                            "media-inspector-frame",
                            image,
                            egui::TextureOptions::LINEAR,
                        ),
                    });
                    self.status = "Frame ready".into();
                }
                Event::VideoPreview(path, key, seconds, original, result) => {
                    let load = |name: &str, pixels: FramePixels| {
                        ctx.load_texture(
                            name,
                            egui::ColorImage::from_rgba_unmultiplied(
                                [pixels.width, pixels.height],
                                &pixels.rgba,
                            ),
                            egui::TextureOptions::LINEAR,
                        )
                    };
                    self.video_preview = Some(VideoPreview {
                        path,
                        key,
                        seconds,
                        original: load("media-video-original", original),
                        result: Some(load("media-video-result", result)),
                    });
                    self.status = "Video preview ready".into();
                }
                Event::Wave(path, stream_index, wave) => {
                    self.waveform = Some(WavePreview {
                        path,
                        stream_index,
                        duration: wave.duration,
                        peaks: wave.peaks,
                        peak_dbfs: wave.peak_dbfs,
                        rms_dbfs: wave.rms_dbfs,
                    });
                    self.status = "Waveform ready".into();
                }
                Event::Spectrogram(path, key, pixels, info, warnings) => {
                    if self.active_source_matches(&path) && key == self.lab_key() {
                        self.spectrogram_preview = Some((
                            path,
                            key,
                            ctx.load_texture(
                                "media-spectrogram",
                                egui::ColorImage::from_rgba_unmultiplied(
                                    [pixels.width, pixels.height],
                                    &pixels.rgba,
                                ),
                                egui::TextureOptions::LINEAR,
                            ),
                            info,
                            warnings,
                        ));
                        self.status = "Spectrogram ready".into();
                    }
                }
                Event::Exported(report) => {
                    self.result = Some(report);
                    self.dirty = false;
                    self.status = "Copy saved".into();
                }
                Event::Picked(paths) => picked = Some(paths),
                Event::Status(status) => self.status = status,
                Event::Error(error) => {
                    self.notice = Some(error);
                    self.status = "Task stopped".into();
                }
                Event::Finished => {
                    self.job = None;
                    if self.status.starts_with("Inspecting") {
                        self.status = "Inspection ready".into();
                    }
                }
            }
        }
        if let Some(paths) = picked {
            if let Err(e) = self.add_paths(paths) {
                self.notice = Some(e);
            } else if !self.sources.is_empty() || !self.animation.images.is_empty() {
                let _ = self.start_inspect(ctx);
            }
        }
        if self.is_busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }
    }
    pub fn start_inspect(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.is_animation() {
            return self.start_animation_preview(ctx);
        }
        self.ensure_idle()?;
        if self.sources.is_empty() {
            return Err("Choose a media file first.".into());
        }
        let paths: Vec<_> = if self.kind() == Some(Kind::Join) {
            self.sources
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.path.clone()))
                .collect()
        } else {
            vec![(self.active, self.sources[self.active].path.clone())]
        };
        self.spawn(ctx, "Inspecting media…", move |tx, cancel| {
            let count = paths.len();
            for (position, (index, path)) in paths.into_iter().enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Media inspection cancelled.".into());
                }
                let _ = tx.send(Event::Status(format!(
                    "Inspecting file {} of {count}",
                    position + 1
                )));
                let info = core::probe(&path, &cancel)?;
                let _ = tx.send(Event::Info(index, info));
            }
            Ok(())
        })
    }
    pub fn start_export(&mut self, path: PathBuf, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let request = self.export_request(path)?;
        self.spawn(ctx, "Creating a new copy…", move |tx, cancel| {
            let report = request.execute(&cancel)?;
            let _ = tx.send(Event::Exported(report));
            Ok(())
        })
    }
    pub fn start_thumbnail(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.is_animation() {
            return self.start_animation_preview(ctx);
        }
        if self.kind() == Some(Kind::Spectrogram) {
            return self.start_spectrogram(ctx);
        }
        if self.is_video_transform() || self.is_frame_tool() {
            return self.start_video_preview(ctx);
        }
        self.ensure_idle()?;
        let path = self
            .sources
            .get(self.active)
            .ok_or("Choose a media file first.")?
            .path
            .clone();
        let seconds = self.preview_seconds;
        self.spawn(ctx, "Rendering frame…", move |tx, cancel| {
            let png = core::thumbnail(&path, seconds, &cancel)?;
            let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
                .map_err(|e| format!("Could not decode frame: {e}"))?
                .to_rgba8();
            if cancel.load(Ordering::Relaxed) {
                return Err("Frame preview cancelled.".into());
            }
            let (width, height) = image.dimensions();
            let _ = tx.send(Event::Frame(
                path,
                seconds,
                width as usize,
                height as usize,
                image.into_raw(),
            ));
            Ok(())
        })
    }
    pub fn start_waveform(&mut self, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let path = self
            .sources
            .get(self.active)
            .ok_or("Choose a media file first.")?
            .path
            .clone();
        let stream_index = self.stream_index;
        self.spawn(ctx, "Reading waveform…", move |tx, cancel| {
            let wave = core::waveform(&path, stream_index, &cancel)?;
            let _ = tx.send(Event::Wave(path, stream_index, wave));
            Ok(())
        })
    }
    pub fn play_selection(&mut self) -> Result<(), String> {
        self.ensure_idle()?;
        if self.is_generator() {
            return self
                .playback
                .start_generator(self.generate_request(PathBuf::new())?);
        }
        if self.is_finish() {
            return self
                .playback
                .start_finish(self.finish_request(PathBuf::new())?);
        }
        if self.kind() == Some(Kind::Normalize) {
            return self
                .playback
                .start_normalize(self.normalize_request(PathBuf::new())?);
        }
        if matches!(
            self.kind(),
            Some(Kind::AudioInspect | Kind::Waveform | Kind::Spectrogram)
        ) {
            return self.play_original();
        }
        if !self.is_single_audio_task() {
            return Err("Choose a single-file audio tool to play a selection.".into());
        }
        let request = self.request(PathBuf::new())?;
        self.playback.start(request)
    }
    pub fn play_original(&mut self) -> Result<(), String> {
        self.ensure_idle()?;
        if !self.is_single_audio_task() && self.kind() != Some(Kind::AudioInspect) {
            return Err("Choose a single-file audio tool to preview the original.".into());
        }
        let request = self.original_request()?;
        self.playback.start(request)
    }
    fn original_request(&self) -> Result<core::Request, String> {
        let mut request = core::Request::new(
            core::Operation::AudioProcess {
                stream_index: self.stream_index,
                format: core::AudioFormat::Wav,
            },
            self.paths()?,
            PathBuf::new(),
        );
        if (self.is_audio_export()
            && self.kind() != Some(Kind::Normalize)
            && !self.is_finish()
            && self.trim_enabled)
            || self.kind() == Some(Kind::AudioTrim)
        {
            request.audio_start = Some(self.start_seconds);
            request.audio_end = Some(self.end_seconds);
        }
        let count = self
            .sources
            .get(self.active)
            .and_then(|s| s.info.as_ref())
            .and_then(|info| {
                info.streams.iter().find(|stream| {
                    stream.kind == "audio" && self.stream_index.is_none_or(|i| i == stream.index)
                })
            })
            .and_then(|stream| stream.channels)
            .ok_or("Inspect the source before playing its original audio.")?;
        if count > 2 {
            return Err("Original preview currently supports mono or stereo tracks.".into());
        }
        request.channels = if count == 1 {
            core::AudioChannels::Mono
        } else {
            core::AudioChannels::Stereo
        };
        Ok(request)
    }
    fn is_single_audio_task(&self) -> bool {
        matches!(
            self.kind(),
            Some(
                Kind::Extract
                    | Kind::AudioTrim
                    | Kind::Volume
                    | Kind::Fade
                    | Kind::Channels
                    | Kind::Waveform
                    | Kind::Convert
                    | Kind::Speed
                    | Kind::Tempo
                    | Kind::Pitch
                    | Kind::Normalize
                    | Kind::Reverse
                    | Kind::RemoveSilence
                    | Kind::Spectrogram
            )
        )
    }
    fn effective_channels(&self) -> u8 {
        if self.kind() == Some(Kind::Channels) {
            if matches!(self.channel_mode.as_str(), "mono_to_stereo" | "swap_stereo") {
                2
            } else {
                1
            }
        } else {
            self.channels
        }
    }
    fn is_audio_export(&self) -> bool {
        (self.is_single_audio_task()
            && !matches!(self.kind(), Some(Kind::Waveform | Kind::Spectrogram)))
            || self.kind() == Some(Kind::Join)
    }
    fn wav_encoding_name(&self) -> &'static str {
        match self.wav_encoding {
            core::WavEncoding::Pcm16 => "pcm16",
            core::WavEncoding::Pcm24 => "pcm24",
            core::WavEncoding::Float32 => "float32",
        }
    }
    pub fn cancel(&mut self) -> Result<(), String> {
        if self.playback.is_busy() {
            self.playback.stop();
            self.status = "Playback stopped".into();
            return Ok(());
        }
        let Some(job) = &self.job else {
            return Err("No media task is running.".into());
        };
        job.cancel.store(true, Ordering::Relaxed);
        self.status = "Cancelling…".into();
        Ok(())
    }
    pub fn pick_files(&mut self, frame: &eframe::Frame, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Choose media files");
            let dialog = match self.kind() {
                Some(Kind::GifMaker) => {
                    dialog.add_filter("Still images", &["png", "jpg", "jpeg", "webp"])
                }
                Some(Kind::GifFrames) => dialog.add_filter("GIF animation", &["gif"]),
                _ => dialog.add_filter(
                    "Media",
                    &[
                        "mp4", "mov", "mkv", "webm", "avi", "mp3", "wav", "m4a", "aac", "flac",
                        "ogg", "opus",
                    ],
                ),
            };
            self.spawn(ctx, "Choosing media files…", move |tx, cancel| {
                if let Some(files) = pollster::block_on(dialog.pick_files()) {
                    if !cancel.load(Ordering::Relaxed) {
                        let _ = tx.send(Event::Picked(
                            files.into_iter().map(|f| f.path().to_path_buf()).collect(),
                        ));
                    }
                }
                Ok(())
            })
        }
        #[cfg(target_os = "android")]
        {
            let _ = (frame, ctx);
            Err("Media tools currently require the desktop file workflow.".into())
        }
    }
    fn save_copy(&mut self, frame: &eframe::Frame, ctx: &egui::Context) -> Result<(), String> {
        self.ensure_idle()?;
        let extension = self.output_extension();
        let source = if self.is_generator() {
            None
        } else if self.is_animation() {
            self.animation_paths()?.into_iter().next()
        } else {
            self.paths()?.into_iter().next()
        };
        let stem = source
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("media");
        let id = self
            .selected
            .map(|i| TOOLS[i].id)
            .ok_or("Choose a media tool.")?;
        let request = self.export_request(PathBuf::new())?;
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title(
                    if matches!(self.kind(), Some(Kind::Inspect | Kind::AudioInspect)) {
                        "Save media report"
                    } else {
                        "Save media copy"
                    },
                )
                .set_file_name(format!("{stem}-{id}.{extension}"))
                .add_filter("New copy", &[extension]);
            self.spawn(ctx, "Choose where to save…", move |tx, cancel| {
                if let Some(file) = pollster::block_on(dialog.save_file()) {
                    if cancel.load(Ordering::Relaxed) {
                        return Err("Save cancelled.".into());
                    }
                    let mut request = request;
                    request.set_output(file.path().to_path_buf());
                    let _ = tx.send(Event::Status("Creating a new copy…".into()));
                    let report = request.execute(&cancel)?;
                    let _ = tx.send(Event::Exported(report));
                }
                Ok(())
            })
        }
        #[cfg(target_os = "android")]
        {
            let _ = (frame, ctx, stem, id, extension, request);
            Err("Media export currently requires the desktop file workflow.".into())
        }
    }
}
pub fn tools() -> serde_json::Value {
    MediaTools::tools()
}
fn source_duration(info: &core::MediaInfo, kind: Option<Kind>, stream_index: Option<u32>) -> f64 {
    let wanted = match kind {
        Some(
            Kind::VideoTrim
            | Kind::Mute
            | Kind::VideoResize
            | Kind::VideoCrop
            | Kind::VideoRotate
            | Kind::VideoSpeed
            | Kind::VideoConvert
            | Kind::VideoCompress
            | Kind::VideoFrames
            | Kind::VideoThumbnails,
        ) => "video",
        Some(
            Kind::Extract
            | Kind::AudioTrim
            | Kind::Volume
            | Kind::Join
            | Kind::Fade
            | Kind::Channels
            | Kind::AudioInspect
            | Kind::Waveform
            | Kind::Convert
            | Kind::Speed
            | Kind::Tempo
            | Kind::Pitch
            | Kind::Normalize
            | Kind::Reverse
            | Kind::RemoveSilence
            | Kind::Spectrogram,
        ) => "audio",
        _ => return info.duration,
    };
    info.streams
        .iter()
        .find(|s| {
            s.kind == wanted && (wanted != "audio" || stream_index.is_none_or(|i| i == s.index))
        })
        .and_then(|s| s.duration)
        .filter(|d| d.is_finite() && *d > 0.0)
        .unwrap_or(info.duration)
}
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
#[cfg(test)]
#[path = "media_tools_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "media_tools_audio_lab_tests.rs"]
mod audio_lab_tests;

#[cfg(test)]
#[path = "media_tools_audio_finish_tests.rs"]
mod audio_finish_tests;

#[cfg(test)]
#[path = "media_tools_animation_tests.rs"]
mod animation_tests;
