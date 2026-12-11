//! Native, local video assembly workspace. The timeline holds references to source files;
//! playback prepares disposable local media, while Export writes a chosen output.

use crate::video_pipeline::{
    self, AudioTrack, Clip, ExportJob, ExportPhase, ExportRequest, ExportStatus, Probe, Quality,
    TextOverlay, TextPlacement, TransitionKind, TransitionSpec,
};
use crate::video_preview::VideoPreview;
use egui::{
    Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, pos2, vec2,
};
use egui_shadcn::{Button, ButtonRadius, ButtonSize, ButtonStyle, ButtonVariant};
use std::{
    future::Future,
    hash::{Hash, Hasher},
    path::PathBuf,
    pin::Pin,
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};

const MAX_CLIPS: usize = 64;
const MIN_TRIM: f64 = 0.25;
const KEY_SEEK_SECONDS: f64 = 10.0;

#[derive(Clone)]
struct UiClip {
    id: u64,
    path: PathBuf,
    probe: Option<Probe>,
    start: f64,
    end: f64,
    thumbnail: Option<TextureHandle>,
    error: Option<String>,
}

impl UiClip {
    fn length(&self) -> f64 {
        (self.end - self.start).max(0.0)
    }
    fn filename(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Video")
            .to_owned()
    }
    fn ready(&self) -> bool {
        self.probe.is_some() && self.error.is_none() && self.length() >= MIN_TRIM
    }
}

#[derive(Clone)]
struct UiAudio {
    id: u64,
    path: PathBuf,
    duration: Option<f64>,
    source_start: f64,
    source_end: f64,
    start: f64,
    gain: f32,
    original: bool,
    align_to_video: Option<u64>,
    error: Option<String>,
}

impl UiAudio {
    fn length(&self) -> f64 {
        (self.source_end - self.source_start).max(0.0)
    }
    fn ready(&self) -> bool {
        self.duration.is_some() && self.error.is_none() && self.length() >= MIN_TRIM
    }
    fn filename(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Audio")
            .to_owned()
    }
}

enum WorkerMessage {
    #[cfg(target_os = "android")]
    PhoneAction(Result<(), String>),
    Clip {
        id: u64,
        result: Result<(Probe, Option<Vec<u8>>), String>,
    },
    Audio {
        id: u64,
        result: Result<Probe, String>,
    },
    Preview {
        key: (u64, u32),
        result: Result<Vec<u8>, String>,
    },
}

#[derive(Clone, Copy)]
enum PickerKind {
    Clips,
    Audio,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InspectorPanel {
    Properties,
    Transitions,
    Text,
}

pub(crate) struct VideoEditor {
    clips: Vec<UiClip>,
    audios: Vec<UiAudio>,
    transitions: Vec<TransitionSpec>,
    texts: Vec<TextOverlay>,
    selected_text: Option<usize>,
    selected_boundary: usize,
    selected: Option<u64>,
    selected_audio: Option<u64>,
    next_id: u64,
    next_audio_id: u64,
    playhead: f64,
    preview_source_time: f64,
    preview_key: Option<(u64, u32)>,
    preview_pending: bool,
    preview: Option<TextureHandle>,
    playback: VideoPreview,
    timeline_scale: f32,
    timeline_auto_fit: bool,
    output: Option<PathBuf>,
    quality: Quality,
    mute_original: bool,
    inspector_open: bool,
    inspector_panel: InspectorPanel,
    exported_path: Option<PathBuf>,
    job: Option<ExportJob>,
    export_status: Option<ExportStatus>,
    picker: Option<(PickerKind, Receiver<Vec<PathBuf>>)>,
    worker_tx: Sender<WorkerMessage>,
    worker_rx: Receiver<WorkerMessage>,
    notice: Option<String>,
    dirty: bool,
    phone_action_pending: bool,
    phone_export_after_picker: bool,
}

impl Default for VideoEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl VideoEditor {
    pub(crate) fn new() -> Self {
        let (worker_tx, worker_rx) = mpsc::channel();
        Self {
            clips: Vec::new(),
            audios: Vec::new(),
            transitions: Vec::new(),
            texts: Vec::new(),
            selected_text: None,
            selected_boundary: 0,
            selected: None,
            selected_audio: None,
            next_id: 1,
            next_audio_id: 1,
            playhead: 0.0,
            preview_source_time: 0.0,
            preview_key: None,
            preview_pending: false,
            preview: None,
            playback: VideoPreview::default(),
            timeline_scale: 18.0,
            timeline_auto_fit: true,
            output: None,
            quality: Quality::Balanced,
            mute_original: false,
            inspector_open: false,
            inspector_panel: InspectorPanel::Properties,
            exported_path: None,
            job: None,
            export_status: None,
            picker: None,
            worker_tx,
            worker_rx,
            notice: None,
            dirty: false,
            phone_action_pending: false,
            phone_export_after_picker: false,
        }
    }

    pub(crate) fn has_unsaved_work(&self) -> bool {
        self.dirty || self.job.is_some()
    }
    pub(crate) fn has_export_running(&self) -> bool {
        self.job.is_some()
    }
    pub(crate) fn tick(&mut self, ctx: &egui::Context, visible: bool) {
        self.poll_background(ctx);
        let revision = self.cut_revision();
        let total = self.total_length();
        if let Some(position) = self
            .playback
            .tick(ctx, visible, revision, self.playhead, total)
        {
            self.update_playhead(position);
        }
    }
    pub(crate) fn take_exported_path(&mut self) -> Option<PathBuf> {
        self.exported_path.take()
    }

    pub(crate) fn inspect(&self) -> serde_json::Value {
        serde_json::json!({
            "kind":"videoEditor",
            "clipCount":self.clips.len(),
            "clips":self.clips.iter().map(|clip| serde_json::json!({
                "id":clip.id,"path":clip.path.display().to_string(),"start":clip.start,"end":clip.end,"duration":clip.length(),
                "ready":clip.ready(),"error":clip.error.as_deref(),
            })).collect::<Vec<_>>(),
            "timelineSeconds":self.total_length(),
            "transitions":self.transitions.iter().map(|transition| serde_json::json!({"kind":transition.kind.label(),"duration":transition.duration})).collect::<Vec<_>>(),
            "texts":self.texts.iter().map(|overlay| serde_json::json!({"text":overlay.text,"start":overlay.start,"end":overlay.end,"placement":overlay.placement.label(),"size":overlay.size})).collect::<Vec<_>>(),
            "playheadSeconds":self.playhead,
            "playback":self.playback.state(),
            "playbackProgress":self.playback.progress(),
            "playbackError":self.playback.error(),
            "selectedClip":self.selected,
            "selectedAudio":self.selected_audio,
            "audio":self.audios.iter().find(|track| !track.original).map(|track| serde_json::json!({
                "id":track.id,"path":track.path.display().to_string(),"start":track.start,"gain":track.gain,
                "ready":track.ready(),"error":track.error.as_deref(),
            })),
            "audioClips":self.audios.iter().map(|track| serde_json::json!({
                "id":track.id,"path":track.path.display().to_string(),"start":track.start,
                "sourceStart":track.source_start,"sourceEnd":track.source_end,"duration":track.length(),
                "gain":track.gain,"original":track.original,"ready":track.ready(),
                "error":track.error.as_deref(),
            })).collect::<Vec<_>>(),
            "muteOriginal":self.mute_original,
            "audioMode":if self.clips.is_empty() { "audio only" } else if self.mute_original { "strip original" } else if self.audios.iter().any(|track| !track.original) { "mix" } else { "original" },
            "output":self.output.as_ref(),
            "quality":self.quality.label(),
            "exporting":self.job.is_some(),
            "phase":self.export_status.as_ref().map(|status| status.phase.label()),
            "progress":self.export_status.as_ref().map(|status| status.fraction),
            "exportError":self.export_status.as_ref().and_then(|status| status.error.as_deref()),
        })
    }

    pub(crate) fn add_clip_path(
        &mut self,
        path: PathBuf,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        if self.clips.len() >= MAX_CLIPS {
            return Err(format!("This project supports up to {MAX_CLIPS} clips."));
        }
        if !path.is_file() {
            return Err(format!("Video is unavailable: {}", path.display()));
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        if !self.clips.is_empty() {
            self.transitions.push(TransitionSpec::default());
        }
        self.clips.push(UiClip {
            id,
            path: path.clone(),
            probe: None,
            start: 0.0,
            end: 0.0,
            thumbnail: None,
            error: None,
        });
        if self.selected.is_none() {
            self.selected = Some(id);
        }
        self.dirty = true;
        let sender = self.worker_tx.clone();
        let wake = ctx.clone();
        std::thread::Builder::new()
            .name("polymath-video-probe".into())
            .spawn(move || {
                let result = video_pipeline::probe(&path).and_then(|probe| {
                    if !probe.has_video {
                        return Err("This file has no video track.".into());
                    }
                    let frame =
                        video_pipeline::thumbnail(&path, (probe.duration * 0.3).min(5.0), 240).ok();
                    Ok((probe, frame))
                });
                let _ = sender.send(WorkerMessage::Clip { id, result });
                wake.request_repaint();
            })
            .map_err(|error| format!("Could not inspect video: {error}"))?;
        Ok(())
    }

    pub(crate) fn set_audio_path(
        &mut self,
        path: PathBuf,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        if !path.is_file() {
            return Err(format!("Audio is unavailable: {}", path.display()));
        }
        let id = self.next_audio_id;
        self.next_audio_id = self.next_audio_id.saturating_add(1);
        self.audios.push(UiAudio {
            id,
            path: path.clone(),
            duration: None,
            source_start: 0.0,
            source_end: 0.0,
            start: 0.0,
            gain: 0.7,
            original: false,
            align_to_video: None,
            error: None,
        });
        self.selected_audio = Some(id);
        self.dirty = true;
        let sender = self.worker_tx.clone();
        let wake = ctx.clone();
        std::thread::Builder::new()
            .name("polymath-audio-probe".into())
            .spawn(move || {
                let result = video_pipeline::probe(&path).and_then(|probe| {
                    if !probe.has_audio {
                        return Err("This file has no audio track.".into());
                    }
                    Ok(probe)
                });
                let _ = sender.send(WorkerMessage::Audio { id, result });
                wake.request_repaint();
            })
            .map_err(|error| format!("Could not inspect audio: {error}"))?;
        Ok(())
    }

    fn total_video_length(&self) -> f64 {
        self.clips.iter().map(UiClip::length).sum::<f64>()
            - self
                .transitions
                .iter()
                .map(|transition| transition.overlap())
                .sum::<f64>()
    }

    fn clip_timeline_start(&self, index: usize) -> f64 {
        self.clips
            .iter()
            .take(index)
            .map(UiClip::length)
            .sum::<f64>()
            - self
                .transitions
                .iter()
                .take(index)
                .map(|transition| transition.overlap())
                .sum::<f64>()
    }

    fn reconcile_effects(&mut self) {
        self.transitions
            .truncate(self.clips.len().saturating_sub(1));
        for (index, transition) in self.transitions.iter_mut().enumerate() {
            let maximum = self.clips[index]
                .length()
                .min(self.clips[index + 1].length())
                * 0.5;
            if maximum < 0.1 {
                transition.kind = TransitionKind::Cut;
            } else {
                transition.duration = transition.duration.min(maximum).min(2.0);
            }
        }
        let total = self.total_video_length();
        self.texts.retain(|overlay| overlay.start < total);
        for overlay in &mut self.texts {
            overlay.end = overlay.end.min(total);
        }
        if self
            .selected_text
            .is_some_and(|index| index >= self.texts.len())
        {
            self.selected_text = self.texts.len().checked_sub(1);
        }
    }

    pub(crate) fn set_transition(
        &mut self,
        index: usize,
        kind: TransitionKind,
        duration: f64,
    ) -> Result<(), String> {
        let Some(transition) = self.transitions.get_mut(index) else {
            return Err("Choose a cut between two video clips.".into());
        };
        let maximum = self.clips[index]
            .length()
            .min(self.clips[index + 1].length())
            * 0.5;
        if kind != TransitionKind::Cut
            && (!duration.is_finite() || duration < 0.1 || duration > maximum || duration > 2.0)
        {
            return Err(
                "Transition must fit within both neighboring clips (0.1–2 seconds).".into(),
            );
        }
        *transition = TransitionSpec {
            kind,
            duration: duration.max(0.1).min(2.0),
        };
        self.selected_boundary = index;
        self.reconcile_effects();
        self.sync_linked_audio();
        self.set_playhead(self.playhead);
        self.preview_key = None;
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn add_text_overlay(
        &mut self,
        text: String,
        start: f64,
        end: f64,
    ) -> Result<(), String> {
        if self.clips.is_empty()
            || self.texts.len() >= 32
            || text.trim().is_empty()
            || text.len() > 500
            || !start.is_finite()
            || !end.is_finite()
            || start < 0.0
            || end <= start
            || end > self.total_video_length()
        {
            return Err("Enter text and a time range within the video.".into());
        }
        self.texts.push(TextOverlay {
            text,
            start,
            end,
            placement: TextPlacement::Bottom,
            size: 42,
        });
        self.selected_text = Some(self.texts.len() - 1);
        self.inspector_open = true;
        self.inspector_panel = InspectorPanel::Text;
        self.dirty = true;
        Ok(())
    }

    fn total_length(&self) -> f64 {
        if !self.clips.is_empty() {
            self.total_video_length()
        } else {
            self.audios
                .iter()
                .fold(0.0, |end, track| end.max(track.start + track.length()))
        }
    }

    fn sync_linked_audio(&mut self) {
        let positions: Vec<_> = self
            .clips
            .iter()
            .enumerate()
            .map(|(index, clip)| {
                (
                    clip.id,
                    self.clip_timeline_start(index),
                    clip.start,
                    clip.end,
                )
            })
            .collect();
        for track in &mut self.audios {
            if let Some(id) = track.align_to_video {
                if let Some((_, start, source_start, source_end)) =
                    positions.iter().find(|(clip_id, ..)| *clip_id == id)
                {
                    track.start = *start;
                    track.source_start = *source_start;
                    track.source_end = *source_end;
                } else {
                    track.align_to_video = None;
                }
            }
        }
    }

    pub(crate) fn set_clip_trim(
        &mut self,
        index: usize,
        start: f64,
        end: f64,
    ) -> Result<(), String> {
        let Some(clip) = self.clips.get_mut(index) else {
            return Err("Clip index is out of range.".into());
        };
        let Some(probe) = &clip.probe else {
            return Err("Clip is still loading.".into());
        };
        if !start.is_finite()
            || !end.is_finite()
            || start < 0.0
            || end > probe.duration
            || end - start < MIN_TRIM
        {
            return Err("Trim must stay inside the source and keep at least 0.25 seconds.".into());
        }
        clip.start = start;
        clip.end = end;
        if self.selected == Some(clip.id) {
            self.preview_source_time = self.preview_source_time.clamp(start, end);
        }
        self.reconcile_effects();
        self.sync_linked_audio();
        self.playhead = self.playhead.min(self.total_length());
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn move_clip(&mut self, from: usize, to: usize) -> Result<(), String> {
        if from >= self.clips.len() || to >= self.clips.len() {
            return Err("Clip index is out of range.".into());
        }
        if from != to {
            let clip = self.clips.remove(from);
            self.clips.insert(to, clip);
            self.transitions.fill(TransitionSpec::default());
            self.sync_linked_audio();
            if let Some(id) = self.selected {
                self.select_clip(id);
            }
            self.dirty = true;
        }
        Ok(())
    }

    pub(crate) fn set_audio_options(&mut self, start: f64, gain: f32) -> Result<(), String> {
        if !start.is_finite()
            || start < 0.0
            || start >= self.total_length()
            || !gain.is_finite()
            || !(0.0..=1.0).contains(&gain)
        {
            return Err("Audio start must be on the timeline and level between 0 and 1.".into());
        }
        let Some(track) = self.audios.iter_mut().find(|track| !track.original) else {
            return Err("Add an audio track first.".into());
        };
        track.start = start;
        track.gain = gain;
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn set_mute_original(&mut self, mute: bool) {
        self.mute_original = mute;
        self.dirty = true;
    }
    pub(crate) fn set_quality(&mut self, quality: Quality) {
        self.quality = quality;
        self.dirty = true;
    }

    pub(crate) fn set_output_path(&mut self, output: PathBuf) -> Result<(), String> {
        let extension = if self.clips.is_empty() { "m4a" } else { "mp4" };
        if !output
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|actual| actual.eq_ignore_ascii_case(extension))
        {
            return Err(format!("Choose an .{extension} output file."));
        }
        if self.clips.iter().any(|clip| clip.path == output)
            || self.audios.iter().any(|track| track.path == output)
        {
            return Err("Choose a new file; source files cannot be overwritten.".into());
        }
        self.output = Some(output);
        self.dirty = true;
        Ok(())
    }
    fn selected_index(&self) -> Option<usize> {
        self.clips
            .iter()
            .position(|clip| Some(clip.id) == self.selected)
    }

    fn selected_timeline_start(&self) -> f64 {
        self.clip_timeline_start(self.selected_index().unwrap_or(0))
    }

    fn set_playhead(&mut self, seconds: f64) {
        self.update_playhead(seconds);
        self.playback.seek(self.playhead);
    }

    fn update_playhead(&mut self, seconds: f64) {
        let target = seconds.clamp(0.0, self.total_length());
        self.playhead = target;
        for (index, clip) in self.clips.iter().enumerate() {
            let start = self.clip_timeline_start(index);
            let next_start = self
                .clips
                .get(index + 1)
                .map(|_| self.clip_timeline_start(index + 1));
            if next_start.is_none_or(|next| target < next) {
                if clip.ready() {
                    self.selected = Some(clip.id);
                    self.preview_source_time =
                        (clip.start + (target - start)).clamp(clip.start, clip.end);
                }
                break;
            }
        }
    }

    fn select_clip(&mut self, id: u64) {
        self.selected = Some(id);
        self.selected_audio = None;
        self.preview = None;
        self.preview_key = None;
        if let Some(index) = self.selected_index() {
            self.playhead = self.clip_timeline_start(index);
            self.preview_source_time = self.clips[index].start;
            self.playback.seek(self.playhead);
        }
    }

    fn select_audio(&mut self, id: u64) {
        if let Some(track) = self.audios.iter().find(|track| track.id == id) {
            self.selected_audio = Some(id);
            self.set_playhead(track.start);
        }
    }

    pub(crate) fn select_segment(&mut self, kind: &str, id: u64) -> Result<(), String> {
        match kind {
            "video" if self.clips.iter().any(|clip| clip.id == id) => self.select_clip(id),
            "audio" if self.audios.iter().any(|track| track.id == id) => self.select_audio(id),
            _ => return Err("Segment is no longer on the timeline.".into()),
        }
        Ok(())
    }

    pub(crate) fn seek(&mut self, seconds: f64) -> Result<(), String> {
        if !seconds.is_finite() {
            return Err("Choose a valid timestamp.".into());
        }
        self.set_playhead(seconds);
        Ok(())
    }

    fn can_split(&self) -> bool {
        if let Some(id) = self.selected_audio {
            return self
                .audios
                .iter()
                .find(|track| track.id == id)
                .is_some_and(|track| {
                    track.ready()
                        && self.playhead > track.start + MIN_TRIM
                        && self.playhead < track.start + track.length() - MIN_TRIM
                });
        }
        self.selected_index().is_some_and(|index| {
            let clip = &self.clips[index];
            let local = self.playhead - self.selected_timeline_start();
            clip.ready() && local > MIN_TRIM && local < clip.length() - MIN_TRIM
        })
    }

    pub(crate) fn split_selected(&mut self) -> Result<(), String> {
        if self.job.is_some() {
            return Err("Wait for the export to finish.".into());
        }
        if !self.can_split() {
            return Err("Move the playhead inside the selected segment, at least 0.25 seconds from either edge.".into());
        }
        if let Some(id) = self.selected_audio {
            let index = self
                .audios
                .iter()
                .position(|track| track.id == id)
                .ok_or_else(|| "Select an audio segment to split.".to_string())?;
            let offset = self.playhead - self.audios[index].start;
            let mut right = self.audios[index].clone();
            right.id = self.next_audio_id;
            self.next_audio_id = self.next_audio_id.saturating_add(1);
            right.source_start += offset;
            right.start = self.playhead;
            right.align_to_video = None;
            self.audios[index].source_end = right.source_start;
            self.audios[index].align_to_video = None;
            self.audios.insert(index + 1, right);
            self.selected_audio = Some(self.next_audio_id - 1);
        } else {
            let index = self
                .selected_index()
                .ok_or_else(|| "Select a video segment to split.".to_string())?;
            let source_cut =
                self.clips[index].start + self.playhead - self.selected_timeline_start();
            let original_id = self.clips[index].id;
            let mut right = self.clips[index].clone();
            right.id = self.next_id;
            self.next_id = self.next_id.saturating_add(1);
            right.start = source_cut;
            self.clips[index].end = source_cut;
            self.clips.insert(index + 1, right);
            self.transitions.insert(index, TransitionSpec::default());
            if let Some(audio_index) = self
                .audios
                .iter()
                .position(|track| track.align_to_video == Some(original_id))
            {
                let mut right_audio = self.audios[audio_index].clone();
                right_audio.id = self.next_audio_id;
                self.next_audio_id = self.next_audio_id.saturating_add(1);
                right_audio.align_to_video = Some(self.next_id - 1);
                self.audios.insert(audio_index + 1, right_audio);
            }
            self.reconcile_effects();
            self.sync_linked_audio();
            self.selected = Some(self.next_id - 1);
            self.preview_source_time = source_cut;
            self.preview_key = None;
        }
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn delete_selected(&mut self) -> Result<(), String> {
        if self.job.is_some() {
            return Err("Wait for the export to finish.".into());
        }
        if let Some(id) = self.selected_audio.take() {
            let Some(index) = self.audios.iter().position(|track| track.id == id) else {
                return Err("Select an audio segment first.".into());
            };
            self.audios.remove(index);
            self.playhead = self.playhead.min(self.total_length());
            if self.clips.is_empty() {
                self.output = None;
            }
            self.dirty = true;
            return Ok(());
        }
        if self.close_selected_clip() {
            Ok(())
        } else {
            Err("Select a segment first.".into())
        }
    }

    fn close_selected_clip(&mut self) -> bool {
        let Some(index) = self.selected_index() else {
            return false;
        };
        if self.job.is_some() {
            return false;
        }
        self.clips.remove(index);
        if !self.transitions.is_empty() {
            self.transitions
                .remove(index.min(self.transitions.len() - 1));
            if index > 0 && index < self.clips.len() {
                self.transitions[index - 1] = TransitionSpec::default();
            }
        }
        self.reconcile_effects();
        self.sync_linked_audio();
        self.preview = None;
        self.preview_key = None;
        self.preview_pending = false;
        if let Some(next) = self
            .clips
            .get(index)
            .or_else(|| self.clips.last())
            .map(|clip| clip.id)
        {
            self.select_clip(next);
        } else {
            self.selected = None;
            self.playhead = self.playhead.min(self.total_length());
            self.preview_source_time = 0.0;
            self.output = None;
            self.mute_original = false;
        }
        self.dirty = !self.clips.is_empty() || !self.audios.is_empty();
        true
    }

    pub(crate) fn close_opened_video(&mut self) -> bool {
        if self.job.is_some() || (self.clips.is_empty() && self.audios.is_empty()) {
            return false;
        }
        self.playback.stop();
        self.clips.clear();
        self.audios.clear();
        self.transitions.clear();
        self.texts.clear();
        self.selected_text = None;
        self.selected_boundary = 0;
        self.selected = None;
        self.selected_audio = None;
        self.playhead = 0.0;
        self.preview_source_time = 0.0;
        self.preview_key = None;
        self.preview_pending = false;
        self.preview = None;
        while self.worker_rx.try_recv().is_ok() {}
        self.timeline_auto_fit = true;
        self.picker = None;
        self.phone_action_pending = false;
        self.phone_export_after_picker = false;
        self.output = None;
        self.mute_original = false;
        self.inspector_open = false;
        self.exported_path = None;
        self.export_status = None;
        self.notice = None;
        self.dirty = false;
        true
    }

    fn poll_background(&mut self, ctx: &egui::Context) {
        if self.phone_action_pending {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        while let Ok(message) = self.worker_rx.try_recv() {
            match message {
                #[cfg(target_os = "android")]
                WorkerMessage::PhoneAction(result) => {
                    self.phone_action_pending = false;
                    self.notice = result.err();
                }
                WorkerMessage::Clip { id, result } => {
                    let mut source_audio = None;
                    if let Some(clip) = self.clips.iter_mut().find(|clip| clip.id == id) {
                        match result {
                            Ok((probe, thumbnail)) => {
                                if probe.has_audio {
                                    source_audio = Some((clip.path.clone(), probe.duration));
                                }
                                clip.end = probe.duration.max(0.0);
                                clip.probe = Some(probe);
                                if let Some(bytes) = thumbnail {
                                    clip.thumbnail =
                                        texture_from_png(ctx, &bytes, &format!("video-clip-{id}"))
                                            .ok();
                                }
                                if clip.end < MIN_TRIM {
                                    clip.error = Some("Video is too short to trim.".into());
                                }
                                if self.selected == Some(id) {
                                    self.preview_source_time = clip.start;
                                }
                            }
                            Err(error) => clip.error = Some(error),
                        }
                    }
                    if let Some((path, duration)) = source_audio {
                        let audio_id = self.next_audio_id;
                        self.next_audio_id = self.next_audio_id.saturating_add(1);
                        self.audios.push(UiAudio {
                            id: audio_id,
                            path,
                            duration: Some(duration),
                            source_start: 0.0,
                            source_end: duration,
                            start: 0.0,
                            gain: 1.0,
                            original: true,
                            align_to_video: Some(id),
                            error: None,
                        });
                    }
                    self.sync_linked_audio();
                }
                WorkerMessage::Audio { id, result } => {
                    if let Some(track) = self.audios.iter_mut().find(|track| track.id == id) {
                        match result {
                            Ok(probe) => {
                                track.duration = Some(probe.duration);
                                track.source_end = probe.duration;
                            }
                            Err(error) => track.error = Some(error),
                        }
                    }
                }
                WorkerMessage::Preview { key, result } => {
                    self.preview_pending = false;
                    let current = self.selected == Some(key.0)
                        && (self.preview_source_time * 2.0).round() as u32 == key.1;
                    if current {
                        self.preview = result.ok().and_then(|bytes| {
                            texture_from_png(ctx, &bytes, "video-frame-preview").ok()
                        });
                    }
                }
            }
            ctx.request_repaint();
        }
        if let Some((kind, receiver)) = &self.picker {
            let result = receiver.try_recv();
            if let Ok(paths) = result {
                let kind = *kind;
                self.picker = None;
                match kind {
                    PickerKind::Clips => {
                        for path in paths {
                            if let Err(error) = self.add_clip_path(path, ctx) {
                                self.notice = Some(error);
                            }
                        }
                    }
                    PickerKind::Audio => {
                        if let Some(path) = paths.into_iter().next()
                            && let Err(error) = self.set_audio_path(path, ctx)
                        {
                            self.notice = Some(error);
                        }
                    }
                    PickerKind::Output => {
                        let export_after = std::mem::take(&mut self.phone_export_after_picker);
                        if let Some(path) = paths.into_iter().next() {
                            if let Err(error) = self.set_output_path(path) {
                                self.notice = Some(error);
                            } else if export_after && let Err(error) = self.start_export() {
                                self.notice = Some(error);
                            }
                        }
                    }
                }
            } else if matches!(result, Err(mpsc::TryRecvError::Disconnected)) {
                self.picker = None;
                self.phone_export_after_picker = false;
            }
        }
        if let Some(job) = &mut self.job {
            let status = job.poll();
            let finished = status.phase.is_terminal();
            if matches!(status.phase, ExportPhase::Done) {
                self.dirty = false;
                self.exported_path = status.output.clone();
            }
            self.export_status = Some(status);
            if finished {
                self.job = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }

    fn request_preview(&mut self, ctx: &egui::Context) {
        if self.playback.playing_or_preparing() {
            return;
        }
        let Some(index) = self.selected_index() else {
            return;
        };
        let clip = &self.clips[index];
        if !clip.ready() || self.preview_pending {
            return;
        }
        let source_time = self.preview_source_time.clamp(clip.start, clip.end);
        let key = (clip.id, (source_time * 2.0).round() as u32);
        if self.preview_key == Some(key) {
            return;
        }
        self.preview_key = Some(key);
        self.preview_pending = true;
        let path = clip.path.clone();
        let transition = if index > 0 {
            self.transitions.get(index - 1).and_then(|spec| {
                let start = self.clip_timeline_start(index);
                if spec.kind == TransitionKind::Cut
                    || self.playhead < start
                    || self.playhead >= start + spec.duration
                {
                    return None;
                }
                let previous = &self.clips[index - 1];
                Some((
                    previous.path.clone(),
                    (previous.end - spec.duration + self.playhead - start).min(previous.end - 0.02),
                    spec.kind,
                    ((self.playhead - start) / spec.duration).clamp(0.0, 1.0) as f32,
                ))
            })
        } else {
            None
        };
        let sender = self.worker_tx.clone();
        let wake = ctx.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("polymath-video-frame".into())
            .spawn(move || {
                let result =
                    video_pipeline::thumbnail(&path, source_time, 1000).and_then(|current| {
                        if let Some((previous_path, previous_time, kind, progress)) = transition {
                            let previous =
                                video_pipeline::thumbnail(&previous_path, previous_time, 1000)?;
                            blend_transition_preview(&previous, &current, kind, progress)
                        } else {
                            Ok(current)
                        }
                    });
                let _ = sender.send(WorkerMessage::Preview { key, result });
                wake.request_repaint();
            })
        {
            self.preview_pending = false;
            self.notice = Some(format!("Could not preview frame: {error}"));
        }
    }

    fn start_picker(&mut self, kind: PickerKind, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.picker.is_some() {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new().set_parent(frame);
        let audio_only = self.clips.is_empty();
        let future: Pin<Box<dyn Future<Output = Vec<PathBuf>> + Send>> = match kind {
            PickerKind::Clips => Box::pin(async move {
                dialog
                    .set_title("Add videos to Polymath")
                    .add_filter("Videos", &["mp4", "m4v", "mov", "mkv", "webm"])
                    .pick_files()
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .map(|handle| handle.path().to_path_buf())
                    .collect()
            }),
            PickerKind::Audio => Box::pin(async move {
                dialog
                    .set_title("Add an audio track")
                    .add_filter(
                        "Audio",
                        &["mp3", "m4a", "aac", "wav", "aiff", "flac", "ogg", "opus"],
                    )
                    .pick_file()
                    .await
                    .into_iter()
                    .map(|handle| handle.path().to_path_buf())
                    .collect()
            }),
            PickerKind::Output => Box::pin(async move {
                dialog
                    .set_title(if audio_only {
                        "Export audio to"
                    } else {
                        "Export video to"
                    })
                    .add_filter(
                        if audio_only { "M4A audio" } else { "MP4 video" },
                        if audio_only { &["m4a"] } else { &["mp4"] },
                    )
                    .set_file_name(if audio_only {
                        "Polymath export.m4a"
                    } else {
                        "Polymath export.mp4"
                    })
                    .save_file()
                    .await
                    .into_iter()
                    .map(|handle| handle.path().to_path_buf())
                    .collect()
            }),
        };
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("polymath-video-picker".into())
            .spawn(move || {
                let paths = pollster::block_on(future);
                let _ = sender.send(paths);
                wake.request_repaint();
            }) {
            Ok(_) => self.picker = Some((kind, receiver)),
            Err(error) => self.notice = Some(format!("Could not open file picker: {error}")),
        }
    }

    fn cut_revision(&self) -> u64 {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        self.clips.len().hash(&mut hash);
        for clip in &self.clips {
            clip.id.hash(&mut hash);
            clip.path.hash(&mut hash);
            clip.start.to_bits().hash(&mut hash);
            clip.end.to_bits().hash(&mut hash);
        }
        for track in &self.audios {
            track.id.hash(&mut hash);
            track.path.hash(&mut hash);
            track.start.to_bits().hash(&mut hash);
            track.source_start.to_bits().hash(&mut hash);
            track.source_end.to_bits().hash(&mut hash);
            track.gain.to_bits().hash(&mut hash);
            track.original.hash(&mut hash);
        }
        for transition in &self.transitions {
            transition.kind.label().hash(&mut hash);
            transition.duration.to_bits().hash(&mut hash);
        }
        for overlay in &self.texts {
            overlay.text.hash(&mut hash);
            overlay.start.to_bits().hash(&mut hash);
            overlay.end.to_bits().hash(&mut hash);
            overlay.placement.label().hash(&mut hash);
            overlay.size.hash(&mut hash);
        }
        self.mute_original.hash(&mut hash);
        hash.finish()
    }

    fn cut_request(&self, output: PathBuf, quality: Quality) -> ExportRequest {
        ExportRequest {
            clips: self
                .clips
                .iter()
                .map(|clip| Clip {
                    path: clip.path.clone(),
                    start: clip.start,
                    end: clip.end,
                })
                .collect(),
            audio: self
                .audios
                .iter()
                .map(|track| AudioTrack {
                    path: track.path.clone(),
                    start: track.start,
                    source_start: track.source_start,
                    source_end: track.source_end,
                    gain: track.gain,
                    original: track.original,
                })
                .collect(),
            transitions: self.transitions.clone(),
            texts: self.texts.clone(),
            output,
            quality,
            mute_original: self.mute_original,
        }
    }

    pub(crate) fn play_preview(&mut self) -> Result<(), String> {
        if self.job.is_some() {
            return Err("Wait for the export to finish before playing the cut.".into());
        }
        if self.clips.is_empty() && self.audios.is_empty() {
            return Err("Add video or audio before playing.".into());
        }
        if self.clips.iter().any(|clip| !clip.ready())
            || self.audios.iter().any(|track| !track.ready())
        {
            return Err("Wait for every segment to load before playing.".into());
        }
        if self.playhead >= self.total_length() - 0.15 {
            self.update_playhead(0.0);
        }
        #[cfg(target_os = "android")]
        {
            if self.phone_action_pending {
                return Err("A video action is still opening".into());
            }
            let clips = video_pipeline::android_clip_arguments(
                &self.cut_request(PathBuf::new(), Quality::Preview),
            )?;
            let mute = self.mute_original;
            let sender = self.worker_tx.clone();
            std::thread::Builder::new()
                .name("Android video preview".into())
                .spawn(move || {
                    let result = polymath_android_platform::video::preview(clips, mute);
                    let _ = sender.send(WorkerMessage::PhoneAction(result));
                })
                .map_err(|error| error.to_string())?;
            self.phone_action_pending = true;
            Ok(())
        }
        #[cfg(not(target_os = "android"))]
        {
            let cut = self.cut_request(PathBuf::new(), Quality::Preview);
            self.playback.play(cut, self.cut_revision(), self.playhead)
        }
    }

    pub(crate) fn pause_preview(&mut self) {
        self.playback.pause();
    }

    pub(crate) fn stop_preview(&mut self) {
        self.playback.stop();
    }

    pub(crate) fn start_export(&mut self) -> Result<(), String> {
        if self.job.is_some() {
            return Err("An export is already running.".into());
        }
        let Some(output) = self.output.clone() else {
            return Err("Choose an output file first.".into());
        };
        self.playback.stop();
        if self.clips.is_empty() && self.audios.is_empty() {
            return Err("Add a video or audio segment first.".into());
        }
        if self.clips.iter().any(|clip| !clip.ready()) {
            return Err("Wait for every clip to load before exporting.".into());
        }
        if self.audios.iter().any(|track| !track.ready()) {
            return Err("Wait for every audio segment to load, or remove it.".into());
        }
        let request = self.cut_request(output, self.quality);
        let job = ExportJob::spawn(request)?;
        self.job = Some(job);
        self.export_status = None;
        self.notice = None;
        Ok(())
    }
}

fn texture_from_png(
    ctx: &egui::Context,
    bytes: &[u8],
    name: &str,
) -> Result<TextureHandle, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|error| format!("Could not decode preview: {error}"))?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Ok(ctx.load_texture(name, color, TextureOptions::LINEAR))
}

fn blend_transition_preview(
    previous: &[u8],
    current: &[u8],
    kind: TransitionKind,
    progress: f32,
) -> Result<Vec<u8>, String> {
    let current = image::load_from_memory(current)
        .map_err(|error| format!("Could not decode transition frame: {error}"))?
        .to_rgba8();
    let previous = image::load_from_memory(previous)
        .map_err(|error| format!("Could not decode transition frame: {error}"))?
        .to_rgba8();
    let previous = image::imageops::resize(
        &previous,
        current.width(),
        current.height(),
        image::imageops::FilterType::Triangle,
    );
    let (width, height) = current.dimensions();
    let mut output = image::RgbaImage::new(width, height);
    let fraction = progress.clamp(0.0, 1.0);
    for y in 0..height {
        for x in 0..width {
            let position = x as f32 / width.max(1) as f32;
            let pixel = match kind {
                TransitionKind::Cut => *current.get_pixel(x, y),
                TransitionKind::Dissolve | TransitionKind::FadeBlack => {
                    let (prior_weight, next_weight) = if kind == TransitionKind::FadeBlack {
                        (
                            (1.0 - 2.0 * fraction).max(0.0),
                            (2.0 * fraction - 1.0).max(0.0),
                        )
                    } else {
                        (1.0 - fraction, fraction)
                    };
                    let prior = previous.get_pixel(x, y);
                    let next = current.get_pixel(x, y);
                    image::Rgba([
                        (prior[0] as f32 * prior_weight + next[0] as f32 * next_weight) as u8,
                        (prior[1] as f32 * prior_weight + next[1] as f32 * next_weight) as u8,
                        (prior[2] as f32 * prior_weight + next[2] as f32 * next_weight) as u8,
                        255,
                    ])
                }
                TransitionKind::WipeLeft => {
                    if position >= 1.0 - fraction {
                        *current.get_pixel(x, y)
                    } else {
                        *previous.get_pixel(x, y)
                    }
                }
                TransitionKind::WipeRight => {
                    if position <= fraction {
                        *current.get_pixel(x, y)
                    } else {
                        *previous.get_pixel(x, y)
                    }
                }
                TransitionKind::SlideLeft => {
                    let shift = (fraction * width as f32) as u32;
                    if x + shift < width {
                        *previous.get_pixel(x + shift, y)
                    } else {
                        *current.get_pixel(x + shift - width, y)
                    }
                }
                TransitionKind::SlideRight => {
                    let shift = (fraction * width as f32) as u32;
                    if x >= shift {
                        *previous.get_pixel(x - shift, y)
                    } else {
                        *current.get_pixel(width - shift + x, y)
                    }
                }
            };
            output.put_pixel(x, y, pixel);
        }
    }
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgba8(output)
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .map_err(|error| format!("Could not encode transition preview: {error}"))?;
    Ok(bytes)
}

#[derive(Clone, Copy)]
struct Palette {
    canvas: Color32,
    surface: Color32,
    raised: Color32,
    line: Color32,
    ink: Color32,
    muted: Color32,
    accent: Color32,
    video: Color32,
    audio: Color32,
}

fn palette(dark: bool) -> Palette {
    let chrome = crate::ui_kit::chrome(dark);
    Palette {
        canvas: chrome.canvas,
        surface: chrome.surface,
        raised: chrome.hover,
        line: chrome.line,
        ink: chrome.ink,
        muted: chrome.muted,
        accent: if dark {
            Color32::from_rgb(255, 158, 124)
        } else {
            Color32::from_rgb(192, 69, 52)
        },
        video: if dark {
            Color32::from_rgb(65, 98, 114)
        } else {
            Color32::from_rgb(207, 224, 231)
        },
        audio: if dark {
            Color32::from_rgb(56, 111, 97)
        } else {
            Color32::from_rgb(209, 234, 224)
        },
    }
}

impl VideoEditor {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let ctx = ui.ctx().clone();
        self.poll_background(&ctx);
        if crate::mobile::enabled(&ctx) {
            self.show_phone(ui, frame, dark);
            return;
        }
        if !ctx.egui_wants_keyboard_input() && (!self.clips.is_empty() || !self.audios.is_empty()) {
            if ctx.input(|input| input.modifiers.is_none() && input.key_pressed(egui::Key::Space)) {
                if self.playback.playing_or_preparing() {
                    self.pause_preview();
                } else if let Err(error) = self.play_preview() {
                    self.notice = Some(error);
                }
            }
            let delta = ctx.input(|input| {
                if input.modifiers.is_none() && input.key_pressed(egui::Key::ArrowLeft) {
                    -KEY_SEEK_SECONDS
                } else if input.modifiers.is_none() && input.key_pressed(egui::Key::ArrowRight) {
                    KEY_SEEK_SECONDS
                } else {
                    0.0
                }
            });
            if delta != 0.0 {
                self.set_playhead(self.playhead + delta);
                ctx.request_repaint();
            }
        }
        self.request_preview(&ctx);
        let p = palette(dark);
        let theme = crate::ui_kit::theme(dark, crate::Workspace::Video);
        let mut picker_request = None;
        let mut begin_export = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(22, 16)),
            )
            .show(ui, |ui| {
                let viewport_height = ui.available_height();
                let viewport_width = ui.available_width();
                egui::ScrollArea::vertical()
                    .id_salt("polymath-video-workspace")
                    .show(ui, |ui| {
                        ui.visuals_mut().override_text_color = Some(p.ink);
                        let heading = |ui: &mut egui::Ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("VIDEO STUDIO")
                                        .size(10.0)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.label(
                                    egui::RichText::new("Your cut")
                                        .size(26.0)
                                        .strong()
                                        .color(p.ink),
                                );
                            });
                        };
                        if viewport_width < 1050.0 {
                            heading(ui);
                            if !self.clips.is_empty() || !self.audios.is_empty() {
                                ui.add_space(9.0);
                                ui.horizontal_wrapped(|ui| {
                                    self.show_header_actions(
                                        ui,
                                        p,
                                        &theme,
                                        &mut picker_request,
                                        &mut begin_export,
                                    )
                                });
                            }
                        } else {
                            ui.horizontal(|ui| {
                                heading(ui);
                                if !self.clips.is_empty() || !self.audios.is_empty() {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            self.show_header_actions(
                                                ui,
                                                p,
                                                &theme,
                                                &mut picker_request,
                                                &mut begin_export,
                                            );
                                        },
                                    );
                                }
                            });
                        }
                        ui.add_space(14.0);
                        if self.clips.is_empty() && self.audios.is_empty() {
                            self.show_empty(ui, p, &theme, &mut picker_request, viewport_height);
                        } else {
                            let width = viewport_width;
                            let top_height = (viewport_height * 0.60).clamp(320.0, 620.0);
                            if self.inspector_open && width >= 850.0 {
                                ui.horizontal_top(|ui| {
                                    let inspector_width = 286.0;
                                    let spacing = ui.spacing().item_spacing.x;
                                    let preview_width =
                                        (width - inspector_width - 12.0 - 2.0 * spacing - 4.0)
                                            .max(320.0);
                                    ui.allocate_ui_with_layout(
                                        vec2(preview_width, top_height),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| self.show_preview(ui, p, &theme),
                                    );
                                    ui.add_space(12.0);
                                    ui.allocate_ui_with_layout(
                                        vec2(inspector_width, top_height),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            self.show_inspector(ui, p, &theme, &mut picker_request)
                                        },
                                    );
                                });
                            } else if self.inspector_open {
                                let preview_height = (viewport_height * 0.55).clamp(300.0, 520.0);
                                ui.allocate_ui(vec2(width, preview_height), |ui| {
                                    self.show_preview(ui, p, &theme)
                                });
                                ui.add_space(8.0);
                                self.show_inspector(ui, p, &theme, &mut picker_request);
                            } else {
                                ui.allocate_ui(vec2(width, top_height), |ui| {
                                    self.show_preview(ui, p, &theme)
                                });
                            }
                            ui.add_space(12.0);
                            self.show_timeline(ui, p, &theme, &mut picker_request);
                        }
                        if let Some(status) = &self.export_status {
                            ui.add_space(10.0);
                            self.show_export_status(ui, status, p, &theme);
                        }
                        if let Some(notice) = &self.notice {
                            ui.add_space(8.0);
                            ui.colored_label(p.accent, notice);
                        }
                    });
            });
        if let Some(kind) = picker_request {
            self.start_picker(kind, frame, &ctx);
        }
        if begin_export && let Err(error) = self.start_export() {
            self.notice = Some(error);
        }
    }

    fn show_phone(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let ctx = ui.ctx().clone();
        self.request_preview(&ctx);
        let colors = crate::ui_kit::chrome(dark);
        let mut picker = None;
        let mut preview_cut = false;
        let mut share = None;
        let ready = !self.clips.is_empty()
            && self.clips.iter().all(UiClip::ready)
            && self.job.is_none()
            && self.picker.is_none()
            && !self.phone_action_pending;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(colors.canvas)
                    .inner_margin(egui::Margin::symmetric(14, 12)),
            )
            .show(ui, |ui| {
                polymath_mobile_ui::apply_control_style(ui);
                egui::ScrollArea::vertical()
                    .id_salt("phone-video-cut")
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Your video").size(22.0).strong());
                        ui.label(
                            egui::RichText::new(if self.clips.is_empty() {
                                "Trim clips, arrange their order and save a new video."
                            } else {
                                "Your original clips stay unchanged."
                            })
                            .color(colors.muted)
                            .size(14.0),
                        );
                        ui.add_space(8.0);
                        if self.clips.is_empty() {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                "Add videos",
                                "plus",
                                Some("Choose clips from this device"),
                                false,
                                dark,
                            )
                            .clicked()
                            {
                                picker = Some(PickerKind::Clips);
                            }
                        } else {
                            let size = vec2(ui.available_width(), 190.0);
                            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                            ui.painter().rect_filled(rect, 10, Color32::from_gray(20));
                            let texture = self.preview.as_ref().or_else(|| {
                                self.selected_index()
                                    .and_then(|index| self.clips[index].thumbnail.as_ref())
                            });
                            if let Some(texture) = texture {
                                let dimensions = texture.size_vec2();
                                let scale = (rect.width() / dimensions.x.max(1.0))
                                    .min(rect.height() / dimensions.y.max(1.0));
                                let fit = Rect::from_center_size(rect.center(), dimensions * scale);
                                ui.painter().image(
                                    texture.id(),
                                    fit,
                                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            } else {
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    if self.preview_pending {
                                        "Preparing preview…"
                                    } else {
                                        "Select a clip"
                                    },
                                    egui::FontId::proportional(14.0),
                                    Color32::from_gray(210),
                                );
                            }
                            let total = format!(
                                "{} clips · {}",
                                self.clips.len(),
                                timecode(self.total_length())
                            );
                            ui.add_enabled_ui(ready, |ui| {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Play your cut",
                                    "play",
                                    Some(&total),
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    preview_cut = true;
                                }
                            });
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Clips").size(17.0).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(
                                                self.job.is_none(),
                                                egui::Button::new("Add clips")
                                                    .min_size(vec2(100.0, 48.0)),
                                            )
                                            .clicked()
                                        {
                                            picker = Some(PickerKind::Clips);
                                        }
                                    },
                                );
                            });
                            let mut selected = None;
                            for (index, clip) in self.clips.iter().enumerate() {
                                let label = format!("{}. {}", index + 1, clip.filename());
                                let detail = clip.error.clone().unwrap_or_else(|| {
                                    if clip.ready() {
                                        format!(
                                            "{} – {}",
                                            timecode_precise(clip.start),
                                            timecode_precise(clip.end)
                                        )
                                    } else {
                                        "Reading clip…".into()
                                    }
                                });
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    &label,
                                    "film",
                                    Some(&detail),
                                    self.selected == Some(clip.id),
                                    dark,
                                )
                                .clicked()
                                {
                                    selected = Some(clip.id);
                                }
                            }
                            if let Some(id) = selected {
                                self.select_clip(id);
                            }
                            if let Some(index) = self.selected_index() {
                                let clip = self.clips[index].clone();
                                if let Some(probe) = clip.probe.as_ref().filter(|_| clip.ready()) {
                                    ui.separator();
                                    ui.label(
                                        egui::RichText::new("Trim selected clip")
                                            .size(17.0)
                                            .strong(),
                                    );
                                    ui.add_enabled_ui(self.job.is_none(), |ui| {
                                        let mut start = clip.start;
                                        let mut end = clip.end;
                                        ui.label(format!("Start · {}", timecode_precise(start)));
                                        let start_changed = ui
                                            .add_sized(
                                                [ui.available_width(), 48.0],
                                                egui::Slider::new(
                                                    &mut start,
                                                    0.0..=(end - MIN_TRIM).max(0.0),
                                                )
                                                .show_value(false),
                                            )
                                            .changed();
                                        ui.label(format!("End · {}", timecode_precise(end)));
                                        let end_changed = ui
                                            .add_sized(
                                                [ui.available_width(), 48.0],
                                                egui::Slider::new(
                                                    &mut end,
                                                    (start + MIN_TRIM).min(probe.duration)
                                                        ..=probe.duration,
                                                )
                                                .show_value(false),
                                            )
                                            .changed();
                                        if start_changed || end_changed {
                                            if let Err(error) =
                                                self.set_clip_trim(index, start, end)
                                            {
                                                self.notice = Some(error);
                                            }
                                            self.preview_source_time =
                                                if start_changed { start } else { end };
                                            self.preview_key = None;
                                        }
                                        ui.columns(2, |columns| {
                                            let earlier_width = columns[0].available_width();
                                            let later_width = columns[1].available_width();
                                            if columns[0]
                                                .add_enabled(
                                                    index > 0,
                                                    egui::Button::new("Move earlier")
                                                        .min_size(vec2(earlier_width, 48.0)),
                                                )
                                                .clicked()
                                            {
                                                let _ = self.move_clip(index, index - 1);
                                            }
                                            if columns[1]
                                                .add_enabled(
                                                    index + 1 < self.clips.len(),
                                                    egui::Button::new("Move later")
                                                        .min_size(vec2(later_width, 48.0)),
                                                )
                                                .clicked()
                                            {
                                                let _ = self.move_clip(index, index + 1);
                                            }
                                        });
                                    });
                                }
                                if ui
                                    .add_enabled(
                                        self.job.is_none(),
                                        egui::Button::new("Remove selected clip")
                                            .min_size(vec2(ui.available_width(), 48.0)),
                                    )
                                    .clicked()
                                {
                                    if let Err(error) = self.delete_selected() {
                                        self.notice = Some(error);
                                    }
                                }
                            }
                            ui.separator();
                            ui.label(egui::RichText::new("Export").size(17.0).strong());
                            ui.add_enabled_ui(self.job.is_none(), |ui| {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Mute original audio",
                                    "volume-x",
                                    None,
                                    self.mute_original,
                                    dark,
                                )
                                .clicked()
                                {
                                    self.set_mute_original(!self.mute_original);
                                }
                                ui.label("Video size");
                                ui.columns(3, |columns| {
                                    for (column, (quality, label)) in columns.iter_mut().zip([
                                        (Quality::Small, "480p"),
                                        (Quality::Balanced, "720p"),
                                        (Quality::High, "1080p"),
                                    ]) {
                                        if column
                                            .add(
                                                egui::Button::new(label)
                                                    .selected(self.quality == quality)
                                                    .min_size(vec2(column.available_width(), 48.0)),
                                            )
                                            .clicked()
                                        {
                                            self.set_quality(quality);
                                        }
                                    }
                                });
                            });
                            ui.add_enabled_ui(ready, |ui| {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Export video",
                                    "download",
                                    Some("Save a new MP4 on this device"),
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    self.phone_export_after_picker = true;
                                    picker = Some(PickerKind::Output);
                                }
                            });
                            if let Some(status) = &self.export_status {
                                ui.label(status.phase.label());
                                if !status.phase.is_terminal() {
                                    ui.add(
                                        egui::ProgressBar::new(status.fraction).show_percentage(),
                                    );
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), 48.0],
                                            egui::Button::new("Cancel export"),
                                        )
                                        .clicked()
                                    {
                                        if let Some(job) = &self.job {
                                            job.cancel();
                                        }
                                    }
                                }
                                if let Some(error) = &status.error {
                                    ui.colored_label(ui.visuals().error_fg_color, error);
                                }
                                if let Some(path) = &status.output {
                                    if crate::ui_kit::mobile_action_row(
                                        ui,
                                        "Save a copy to…",
                                        "folder-open",
                                        Some("Choose a device folder or document provider"),
                                        false,
                                        dark,
                                    )
                                    .clicked()
                                    {
                                        share = Some(("export", path.clone()));
                                    }
                                    if crate::ui_kit::mobile_action_row(
                                        ui,
                                        "Share video",
                                        "share-2",
                                        None,
                                        false,
                                        dark,
                                    )
                                    .clicked()
                                    {
                                        share = Some(("share", path.clone()));
                                    }
                                }
                            }
                        }
                        if let Some(notice) = &self.notice {
                            ui.label(notice);
                        }
                    });
            });
        if let Some(kind) = picker {
            self.start_picker(kind, frame, &ctx);
        }
        if preview_cut && let Err(error) = self.play_preview() {
            self.notice = Some(error);
        }
        if let Some((operation, path)) = share {
            #[cfg(target_os = "android")]
            {
                let sender = self.worker_tx.clone();
                let wake = ctx.clone();
                match std::thread::Builder::new()
                    .name("Android video share".into())
                    .spawn(move || {
                        let result = polymath_android_platform::request(
                            operation,
                            serde_json::json!({"path":path,"mime":"video/mp4"}),
                        )
                        .map(|_| ());
                        let _ = sender.send(WorkerMessage::PhoneAction(result));
                        wake.request_repaint();
                    }) {
                    Ok(_) => self.phone_action_pending = true,
                    Err(error) => self.notice = Some(error.to_string()),
                }
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = (operation, path);
                self.notice = Some("Device sharing is available in the Android app.".into());
            }
        }
    }

    fn show_header_actions(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: &egui_shadcn::Theme,
        picker_request: &mut Option<PickerKind>,
        begin_export: &mut bool,
    ) {
        let ready = self.clips.iter().all(UiClip::ready)
            && (!self.clips.is_empty() || !self.audios.is_empty())
            && self.job.is_none()
            && self.picker.is_none()
            && self.audios.iter().all(UiAudio::ready);
        let export_style = primary_button_style(theme, p.accent);
        if Button::new(if self.clips.is_empty() {
            "Export audio"
        } else {
            "Export video"
        })
        .variant(ButtonVariant::Solid)
        .size(ButtonSize::Default)
        .radius(ButtonRadius::Medium)
        .style(export_style)
        .enabled(ready)
        .loading(self.job.is_some())
        .show(ui, theme)
        .on_hover_text(if self.clips.is_empty() {
            "Save this audio-only cut as M4A"
        } else {
            "Save this cut as MP4"
        })
        .clicked()
        {
            if self.output.is_some() {
                *begin_export = true;
            } else {
                self.inspector_open = true;
                *picker_request = Some(PickerKind::Output);
            }
        }
        ui.add_space(8.0);
        if Button::new("Add videos")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Default)
            .radius(ButtonRadius::Medium)
            .enabled(self.picker.is_none() && self.clips.len() < MAX_CLIPS)
            .show(ui, theme)
            .clicked()
        {
            *picker_request = Some(PickerKind::Clips);
        }
        ui.add_space(8.0);
        if Button::new("Properties")
            .variant(
                if self.inspector_open && self.inspector_panel == InspectorPanel::Properties {
                    ButtonVariant::Soft
                } else {
                    ButtonVariant::Ghost
                },
            )
            .size(ButtonSize::Default)
            .radius(ButtonRadius::Medium)
            .show(ui, theme)
            .clicked()
        {
            self.inspector_open =
                !(self.inspector_open && self.inspector_panel == InspectorPanel::Properties);
            self.inspector_panel = InspectorPanel::Properties;
        }
        for (label, panel) in [
            ("Transitions", InspectorPanel::Transitions),
            ("Text", InspectorPanel::Text),
        ] {
            ui.add_space(6.0);
            if Button::new(label)
                .variant(if self.inspector_open && self.inspector_panel == panel {
                    ButtonVariant::Soft
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Default)
                .radius(ButtonRadius::Medium)
                .enabled(!self.clips.is_empty())
                .show(ui, theme)
                .clicked()
            {
                self.inspector_open = true;
                self.inspector_panel = panel;
            }
        }
        ui.add_space(8.0);
        if Button::new(if self.clips.is_empty() {
            "Close audio"
        } else {
            "Close video"
        })
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Default)
        .radius(ButtonRadius::Medium)
        .enabled((!self.clips.is_empty() || !self.audios.is_empty()) && self.job.is_none())
        .show(ui, theme)
        .on_hover_text("Clear the open cut and start fresh. Source files stay on your device.")
        .clicked()
        {
            self.close_opened_video();
        }
    }

    fn show_empty(
        &self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: &egui_shadcn::Theme,
        picker_request: &mut Option<PickerKind>,
        viewport_height: f32,
    ) {
        let stage_height = (viewport_height * 0.48).clamp(260.0, 430.0);
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("FRAME PREVIEW")
                        .size(10.0)
                        .strong()
                        .color(p.muted),
                );
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(Color32::from_rgb(13, 18, 24))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_min_height((stage_height - 47.0).max(200.0));
                        ui.add_space(((stage_height - 220.0) * 0.38).max(12.0));
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("01  /  IMPORT FOOTAGE")
                                    .size(10.0)
                                    .strong()
                                    .color(p.accent),
                            );
                            ui.add_space(9.0);
                            ui.label(
                                egui::RichText::new("Every cut starts here")
                                    .size(23.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new(if cfg!(target_os = "android") {
                                    "Video preview and export are not available on Android yet."
                                } else {
                                    "Choose videos from your device. Arrange and trim them below."
                                })
                                .size(12.0)
                                .color(Color32::from_rgb(174, 185, 195)),
                            );
                            ui.add_space(18.0);
                            if Button::new("Choose videos")
                                .variant(ButtonVariant::Solid)
                                .size(ButtonSize::Lg)
                                .radius(ButtonRadius::Medium)
                                .style(primary_button_style(theme, p.accent))
                                .show(ui, theme)
                                .clicked()
                            {
                                *picker_request = Some(PickerKind::Clips);
                            }
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("Your source files remain untouched")
                                    .size(10.0)
                                    .color(Color32::from_rgb(137, 151, 164)),
                            );
                        });
                    });
            });
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("TIMELINE")
                        .size(10.0)
                        .strong()
                        .color(p.accent),
                );
                ui.add_space(10.0);
                for (lane, hint) in [
                    ("VIDEO", "Your clips will appear here"),
                    ("AUDIO", "Add a soundtrack after importing video"),
                ] {
                    egui::Frame::new()
                        .fill(p.raised)
                        .corner_radius(7)
                        .inner_margin(egui::Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(lane).size(10.0).strong().color(p.muted),
                                );
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new(hint).size(11.0).color(p.muted));
                            });
                        });
                    ui.add_space(6.0);
                }
            });
    }

    fn show_preview(&mut self, ui: &mut egui::Ui, p: Palette, theme: &egui_shadcn::Theme) {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                let selected = self.selected_index();
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("CUT PREVIEW")
                            .size(10.0)
                            .strong()
                            .color(p.muted),
                    );
                    if let Some(index) = selected {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(self.clips[index].filename())
                                    .size(12.0)
                                    .color(p.muted),
                            )
                            .on_hover_text(self.clips[index].path.display().to_string());
                        });
                    }
                });
                ui.add_space(8.0);
                let size = vec2(
                    ui.available_width(),
                    (ui.available_height() - 105.0).max(190.0),
                );
                let (stage, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter().with_clip_rect(stage);
                let mut content_rect = stage;
                painter.rect_filled(stage, 8.0, Color32::from_rgb(13, 18, 22));
                let live = self.playback.texture(ui.ctx());
                if self.clips.is_empty() {
                    painter.text(
                        stage.center() + vec2(0.0, -16.0),
                        egui::Align2::CENTER_CENTER,
                        "AUDIO-ONLY CUT",
                        egui::FontId::proportional(18.0),
                        Color32::WHITE,
                    );
                    painter.text(
                        stage.center() + vec2(0.0, 16.0),
                        egui::Align2::CENTER_CENTER,
                        "Your audio segments remain on the timeline. Export as M4A.",
                        egui::FontId::proportional(12.0),
                        Color32::from_rgb(169, 180, 187),
                    );
                } else if let Some(texture) = live.as_ref().or(self.preview.as_ref()) {
                    let source = texture.size_vec2();
                    let fit = (stage.width() / source.x).min(stage.height() / source.y);
                    let image_rect = Rect::from_center_size(stage.center(), source * fit);
                    content_rect = image_rect;
                    painter.image(
                        texture.id(),
                        image_rect,
                        Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    painter.text(
                        stage.center(),
                        egui::Align2::CENTER_CENTER,
                        if self.preview_pending {
                            "Reading frame…"
                        } else {
                            "Select a video clip"
                        },
                        egui::FontId::proportional(15.0),
                        Color32::from_rgb(169, 180, 187),
                    );
                }
                if !self.clips.is_empty() && live.is_none() {
                    for overlay in self.texts.iter().filter(|overlay| {
                        self.playhead >= overlay.start && self.playhead <= overlay.end
                    }) {
                        let y = match overlay.placement {
                            TextPlacement::Top => content_rect.top() + content_rect.height() * 0.13,
                            TextPlacement::Center => content_rect.center().y,
                            TextPlacement::Bottom => {
                                content_rect.bottom() - content_rect.height() * 0.13
                            }
                        };
                        let font_size =
                            (overlay.size as f32 * content_rect.height() / 720.0).clamp(16.0, 54.0);
                        let anchor = pos2(content_rect.center().x, y);
                        let galley = painter.layout_no_wrap(
                            overlay.text.clone(),
                            egui::FontId::proportional(font_size),
                            Color32::WHITE,
                        );
                        let bounds = Rect::from_center_size(anchor, galley.size()).expand(10.0);
                        painter.rect_filled(
                            bounds,
                            5.0,
                            Color32::from_rgba_unmultiplied(0, 0, 0, 185),
                        );
                        painter.galley(bounds.min + vec2(10.0, 10.0), galley, Color32::WHITE);
                    }
                }
                ui.add_space(8.0);
                let active = self.playback.playing_or_preparing();
                let total = self.total_length().max(0.1);
                ui.horizontal(|ui| {
                    let icon = |painter: &egui::Painter, center: Pos2, _: f32, color: Color32| {
                        if active {
                            painter.rect_filled(
                                Rect::from_center_size(center + vec2(-3.0, 0.0), vec2(3.0, 12.0)),
                                1.0,
                                color,
                            );
                            painter.rect_filled(
                                Rect::from_center_size(center + vec2(3.0, 0.0), vec2(3.0, 12.0)),
                                1.0,
                                color,
                            );
                        } else {
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    center + vec2(-4.0, -6.0),
                                    center + vec2(6.0, 0.0),
                                    center + vec2(-4.0, 6.0),
                                ],
                                color,
                                Stroke::NONE,
                            ));
                        }
                    };
                    if Button::new(if active { "Pause" } else { "Play" })
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Sm)
                        .radius(ButtonRadius::Medium)
                        .accent_color(p.accent)
                        .icon(&icon)
                        .show(ui, theme)
                        .on_hover_text(if active {
                            "Pause preview · Space"
                        } else {
                            "Play cut · Space"
                        })
                        .clicked()
                    {
                        if active {
                            self.pause_preview();
                        } else if let Err(error) = self.play_preview() {
                            self.notice = Some(error);
                        }
                    }
                    ui.label(
                        egui::RichText::new(timecode_precise(self.playhead))
                            .monospace()
                            .size(11.0)
                            .color(p.ink),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(timecode_precise(total))
                                .monospace()
                                .size(11.0)
                                .color(p.muted),
                        );
                    });
                });
                let seek_width = ui.available_width();
                let (seek_rect, seek_response) =
                    ui.allocate_exact_size(vec2(seek_width, 24.0), Sense::click_and_drag());
                let seek_response = seek_response.on_hover_text("Seek through the cut");
                let track =
                    Rect::from_center_size(seek_rect.center(), vec2(seek_width - 16.0, 5.0));
                let fraction = (self.playhead / total).clamp(0.0, 1.0) as f32;
                ui.painter().rect_filled(track, 3.0, p.line);
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        track.min,
                        pos2(track.left() + track.width() * fraction, track.bottom()),
                    ),
                    3.0,
                    p.accent,
                );
                ui.painter().circle_filled(
                    pos2(track.left() + track.width() * fraction, track.center().y),
                    6.5,
                    p.accent,
                );
                if (seek_response.clicked() || seek_response.dragged())
                    && let Some(pointer) = seek_response.interact_pointer_pos()
                {
                    let fraction = ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0);
                    self.pause_preview();
                    self.set_playhead(fraction as f64 * total);
                }
                if self.playback.state() == "preparing" {
                    ui.label(
                        egui::RichText::new(format!(
                            "Preparing local preview… {}%",
                            (self.playback.progress() * 100.0).round() as u32
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                } else if let Some(error) = self.playback.error() {
                    ui.label(egui::RichText::new(error).size(11.0).color(p.accent));
                }
            });
    }

    fn show_effects_inspector(&mut self, ui: &mut egui::Ui, p: Palette) {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.inspector_panel {
                    InspectorPanel::Transitions => {
                        ui.label(
                            egui::RichText::new("TRANSITIONS")
                                .size(10.0)
                                .strong()
                                .color(p.accent),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(
                                "Choose a cut, then an effect. The transition overlaps both clips.",
                            )
                            .size(12.0)
                            .color(p.muted),
                        );
                        if self.transitions.is_empty() {
                            ui.add_space(12.0);
                            ui.label("Add or split a video clip to create a cut.");
                            return;
                        }
                        self.selected_boundary =
                            self.selected_boundary.min(self.transitions.len() - 1);
                        ui.add_space(14.0);
                        egui::ComboBox::from_id_salt("video-transition-boundary")
                            .selected_text(format!(
                                "Between clips {} and {}",
                                self.selected_boundary + 1,
                                self.selected_boundary + 2
                            ))
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for index in 0..self.transitions.len() {
                                    ui.selectable_value(
                                        &mut self.selected_boundary,
                                        index,
                                        format!("Between clips {} and {}", index + 1, index + 2),
                                    );
                                }
                            });
                        let current = self.transitions[self.selected_boundary];
                        let mut kind = current.kind;
                        let mut duration = current.duration;
                        ui.add_space(14.0);
                        ui.label(
                            egui::RichText::new("EFFECT")
                                .size(10.0)
                                .strong()
                                .color(p.muted),
                        );
                        ui.add_space(6.0);
                        for row in TransitionKind::ALL.chunks(2) {
                            ui.horizontal(|ui| {
                                for option in row {
                                    let selected = kind == *option;
                                    if ui
                                        .add_sized(
                                            [124.0, 38.0],
                                            egui::Button::new(option.label())
                                                .fill(if selected { p.video } else { p.raised })
                                                .stroke(Stroke::new(
                                                    1.0,
                                                    if selected { p.accent } else { p.line },
                                                )),
                                        )
                                        .clicked()
                                    {
                                        kind = *option;
                                    }
                                }
                            });
                        }
                        if kind != TransitionKind::Cut {
                            let maximum = self.clips[self.selected_boundary]
                                .length()
                                .min(self.clips[self.selected_boundary + 1].length())
                                * 0.5;
                            ui.add_space(12.0);
                            ui.label(
                                egui::RichText::new("DURATION")
                                    .size(10.0)
                                    .strong()
                                    .color(p.muted),
                            );
                            if maximum >= 0.1 {
                                duration = duration.min(maximum).min(2.0).max(0.1);
                                ui.add(
                                    egui::Slider::new(&mut duration, 0.1..=maximum.min(2.0))
                                        .step_by(0.1)
                                        .suffix(" s"),
                                );
                            } else {
                                ui.label("Both clips need at least 0.2 seconds for a transition.");
                            }
                        }
                        if kind != current.kind || (duration - current.duration).abs() > 0.001 {
                            if let Err(error) =
                                self.set_transition(self.selected_boundary, kind, duration)
                            {
                                self.notice = Some(error);
                            }
                        }
                    }
                    InspectorPanel::Text => {
                        ui.label(
                            egui::RichText::new("TEXT OVERLAYS")
                                .size(10.0)
                                .strong()
                                .color(p.accent),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(
                                "Place a title over the video for a chosen time range.",
                            )
                            .size(12.0)
                            .color(p.muted),
                        );
                        ui.add_space(12.0);
                        if ui.button("+ Add text at playhead").clicked() {
                            let total = self.total_video_length();
                            let start = self.playhead.min((total - 0.25).max(0.0));
                            let end = (start + 3.0).min(total);
                            if let Err(error) =
                                self.add_text_overlay("Your text".into(), start, end)
                            {
                                self.notice = Some(error);
                            }
                        }
                        if self.texts.is_empty() {
                            ui.add_space(12.0);
                            ui.label("No text on this cut yet.");
                            return;
                        }
                        ui.add_space(12.0);
                        let mut index = self.selected_text.unwrap_or(0).min(self.texts.len() - 1);
                        egui::ComboBox::from_id_salt("video-text-select")
                            .selected_text(format!(
                                "Title {} · {}",
                                index + 1,
                                shorten_label(&self.texts[index].text, 18)
                            ))
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for (item, overlay) in self.texts.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut index,
                                        item,
                                        format!(
                                            "Title {} · {}",
                                            item + 1,
                                            shorten_label(&overlay.text, 18)
                                        ),
                                    );
                                }
                            });
                        self.selected_text = Some(index);
                        let mut overlay = self.texts[index].clone();
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new("TEXT")
                                .size(10.0)
                                .strong()
                                .color(p.muted),
                        );
                        ui.add(
                            egui::TextEdit::multiline(&mut overlay.text)
                                .desired_rows(3)
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label("From");
                            ui.add(
                                egui::DragValue::new(&mut overlay.start)
                                    .range(0.0..=self.total_video_length())
                                    .speed(0.05)
                                    .suffix(" s"),
                            );
                            ui.label("To");
                            ui.add(
                                egui::DragValue::new(&mut overlay.end)
                                    .range(0.0..=self.total_video_length())
                                    .speed(0.05)
                                    .suffix(" s"),
                            );
                        });
                        ui.add_space(8.0);
                        egui::ComboBox::from_id_salt("video-title-position")
                            .selected_text(overlay.placement.label())
                            .show_ui(ui, |ui| {
                                for placement in [
                                    TextPlacement::Top,
                                    TextPlacement::Center,
                                    TextPlacement::Bottom,
                                ] {
                                    ui.selectable_value(
                                        &mut overlay.placement,
                                        placement,
                                        placement.label(),
                                    );
                                }
                            });
                        ui.add(egui::Slider::new(&mut overlay.size, 16..=96).text("Size"));
                        if overlay.text != self.texts[index].text
                            || overlay.start != self.texts[index].start
                            || overlay.end != self.texts[index].end
                            || overlay.placement != self.texts[index].placement
                            || overlay.size != self.texts[index].size
                        {
                            if !overlay.text.trim().is_empty()
                                && overlay.text.len() <= 500
                                && overlay.start >= 0.0
                                && overlay.end > overlay.start
                                && overlay.end <= self.total_video_length()
                            {
                                self.texts[index] = overlay;
                                self.dirty = true;
                            }
                        }
                        ui.add_space(12.0);
                        if ui.button("Delete title").clicked() {
                            self.texts.remove(index);
                            self.selected_text = self.texts.len().checked_sub(1);
                            self.dirty = true;
                        }
                    }
                    InspectorPanel::Properties => {}
                });
            });
    }

    fn show_inspector(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: &egui_shadcn::Theme,
        picker_request: &mut Option<PickerKind>,
    ) {
        if self.inspector_panel != InspectorPanel::Properties {
            self.show_effects_inspector(ui, p);
            return;
        }
        let selected = self.selected_index();
        let clip_count = self.clips.len();
        let total = self.total_length();
        let mut move_clip = 0_i8;
        let mut remove_clip = false;
        let mut trim_changed = false;
        let mut remove_audio = false;
        let mut selected_choice = self.selected;
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("CLIP PROPERTIES")
                            .size(10.0)
                            .strong()
                            .color(p.accent),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("SELECT CLIP")
                            .size(10.0)
                            .strong()
                            .color(p.muted),
                    );
                    let selected_label = selected
                        .and_then(|index| self.clips.get(index))
                        .map_or_else(
                            || "Choose clip".to_owned(),
                            |clip| {
                                format!("Clip {} · {}", selected.unwrap_or(0) + 1, clip.filename())
                            },
                        );
                    egui::ComboBox::from_id_salt("polymath-video-selected-clip")
                        .selected_text(selected_label)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for (index, clip) in self.clips.iter().enumerate() {
                                ui.selectable_value(
                                    &mut selected_choice,
                                    Some(clip.id),
                                    format!("Clip {} · {}", index + 1, clip.filename()),
                                );
                            }
                        });
                    ui.add_space(8.0);
                    if let Some(index) = selected {
                        let clip = &mut self.clips[index];
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(clip.filename())
                                    .size(14.0)
                                    .strong()
                                    .color(p.ink),
                            )
                            .truncate(),
                        )
                        .on_hover_text(clip.path.display().to_string());
                        if let Some(probe) = &clip.probe {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} × {}  ·  {} source",
                                    probe.width,
                                    probe.height,
                                    timecode(probe.duration)
                                ))
                                .size(11.0)
                                .color(p.muted),
                            );
                            let video_codec = probe.video_codec.as_deref().unwrap_or("Video");
                            let codec = if let Some(audio_codec) = probe.audio_codec.as_deref() {
                                format!("{video_codec} video  ·  {audio_codec} audio")
                            } else if probe.has_audio {
                                format!("{video_codec} video  ·  audio track")
                            } else {
                                format!("{video_codec} video  ·  no audio")
                            };
                            ui.label(egui::RichText::new(codec).size(11.0).color(p.muted));
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("IN").size(10.0).strong().color(p.muted),
                                );
                                let changed = ui
                                    .add(
                                        egui::DragValue::new(&mut clip.start)
                                            .range(0.0..=(clip.end - MIN_TRIM).max(0.0))
                                            .speed(0.05)
                                            .fixed_decimals(2)
                                            .suffix(" s"),
                                    )
                                    .changed();
                                trim_changed |= changed;
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("OUT")
                                        .size(10.0)
                                        .strong()
                                        .color(p.muted),
                                );
                                let changed = ui
                                    .add(
                                        egui::DragValue::new(&mut clip.end)
                                            .range((clip.start + MIN_TRIM)..=probe.duration)
                                            .speed(0.05)
                                            .fixed_decimals(2)
                                            .suffix(" s"),
                                    )
                                    .changed();
                                trim_changed |= changed;
                            });
                            ui.label(
                                egui::RichText::new(format!(
                                    "Using {} of {}",
                                    timecode(clip.length()),
                                    timecode(probe.duration)
                                ))
                                .size(11.0)
                                .color(p.muted),
                            );
                        } else if let Some(error) = &clip.error {
                            ui.colored_label(p.accent, error);
                        } else {
                            ui.spinner();
                            ui.label("Reading source…");
                        }
                        ui.add_space(11.0);
                        ui.horizontal(|ui| {
                            if Button::new("Move left")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .radius(ButtonRadius::Medium)
                                .enabled(index > 0)
                                .show(ui, theme)
                                .clicked()
                            {
                                move_clip = -1;
                            }
                            if Button::new("Move right")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .radius(ButtonRadius::Medium)
                                .enabled(index + 1 < clip_count)
                                .show(ui, theme)
                                .clicked()
                            {
                                move_clip = 1;
                            }
                        });
                        if Button::new("Remove clip")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .radius(ButtonRadius::Medium)
                            .show(ui, theme)
                            .clicked()
                        {
                            remove_clip = true;
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Select a clip on the timeline to trim it.")
                                .size(12.0)
                                .color(p.muted),
                        );
                    }
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("AUDIO TRACK")
                            .size(10.0)
                            .strong()
                            .color(p.accent),
                    );
                    let audio_index = self
                        .selected_audio
                        .and_then(|id| self.audios.iter().position(|track| track.id == id))
                        .or_else(|| self.audios.iter().position(|track| !track.original));
                    if let Some(audio) = audio_index.and_then(|index| self.audios.get_mut(index)) {
                        ui.label(
                            egui::RichText::new(if audio.original {
                                "Source audio segment"
                            } else {
                                "Added audio segment"
                            })
                            .size(11.0)
                            .strong()
                            .color(p.muted),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    audio
                                        .path
                                        .file_name()
                                        .and_then(|name| name.to_str())
                                        .unwrap_or("Audio"),
                                )
                                .size(12.0),
                            )
                            .truncate(),
                        )
                        .on_hover_text(audio.path.display().to_string());
                        if let Some(error) = &audio.error {
                            ui.colored_label(p.accent, error);
                        } else if audio.duration.is_none() {
                            ui.label(
                                egui::RichText::new("Reading audio…")
                                    .size(11.0)
                                    .color(p.muted),
                            );
                        }
                        let max_start = total.max(audio.start);
                        if ui
                            .add(
                                egui::Slider::new(&mut audio.start, 0.0..=max_start)
                                    .text("Start")
                                    .suffix(" s"),
                            )
                            .changed()
                        {
                            audio.align_to_video = None;
                            self.dirty = true;
                        }
                        if let Some(duration) = audio.duration {
                            ui.horizontal(|ui| {
                                ui.label("In");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut audio.source_start)
                                            .range(0.0..=(audio.source_end - MIN_TRIM).max(0.0))
                                            .speed(0.05)
                                            .suffix(" s"),
                                    )
                                    .changed()
                                {
                                    audio.align_to_video = None;
                                    self.dirty = true;
                                }
                                ui.label("Out");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut audio.source_end)
                                            .range(audio.source_start + MIN_TRIM..=duration)
                                            .speed(0.05)
                                            .suffix(" s"),
                                    )
                                    .changed()
                                {
                                    audio.align_to_video = None;
                                    self.dirty = true;
                                }
                            });
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut audio.gain, 0.0..=1.0)
                                    .text("Level")
                                    .show_value(true),
                            )
                            .changed()
                        {
                            self.dirty = true;
                        }
                        if Button::new("Remove audio")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .radius(ButtonRadius::Medium)
                            .show(ui, theme)
                            .clicked()
                        {
                            remove_audio = true;
                        }
                    } else if Button::new("Add audio")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .radius(ButtonRadius::Medium)
                        .enabled(self.picker.is_none())
                        .show(ui, theme)
                        .clicked()
                    {
                        *picker_request = Some(PickerKind::Audio);
                    }
                    if !self.clips.is_empty()
                        && ui
                            .checkbox(&mut self.mute_original, "Mute source audio")
                            .changed()
                    {
                        self.dirty = true;
                    }
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("EXPORT")
                            .size(10.0)
                            .strong()
                            .color(p.accent),
                    );
                    egui::ComboBox::from_id_salt("polymath-video-quality")
                        .selected_text(quality_label(self.quality))
                        .show_ui(ui, |ui| {
                            for quality in [
                                Quality::Original,
                                Quality::High,
                                Quality::Balanced,
                                Quality::Small,
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.quality,
                                        quality,
                                        quality_label(quality),
                                    )
                                    .changed()
                                {
                                    self.dirty = true;
                                }
                            }
                        });
                    ui.add_space(5.0);
                    if Button::new(if self.output.is_some() {
                        "Change destination"
                    } else {
                        "Choose destination"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .radius(ButtonRadius::Medium)
                    .enabled(self.picker.is_none())
                    .show(ui, theme)
                    .clicked()
                    {
                        *picker_request = Some(PickerKind::Output);
                    }
                    if let Some(output) = &self.output {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(output.display().to_string())
                                    .size(11.0)
                                    .color(p.muted),
                            )
                            .truncate(),
                        )
                        .on_hover_text(output.display().to_string());
                    }
                });
            });
        if let Some(index) = selected {
            if trim_changed {
                self.reconcile_effects();
                self.sync_linked_audio();
                self.preview_source_time = self
                    .preview_source_time
                    .clamp(self.clips[index].start, self.clips[index].end);
                self.playhead = self.selected_timeline_start() + self.preview_source_time
                    - self.clips[index].start;
                self.dirty = true;
            }
            if move_clip != 0 {
                let target = (index as isize + move_clip as isize) as usize;
                self.clips.swap(index, target);
                self.transitions.fill(TransitionSpec::default());
                self.sync_linked_audio();
                self.dirty = true;
                let moved_id = self.clips[target].id;
                self.select_clip(moved_id);
            }
            if remove_clip {
                self.close_selected_clip();
            }
        }
        if remove_audio {
            if let Some(id) = self.selected_audio.or_else(|| {
                self.audios
                    .iter()
                    .find(|track| !track.original)
                    .map(|track| track.id)
            }) {
                self.audios.retain(|track| track.id != id);
                self.selected_audio = None;
            }
            self.dirty = true;
        }
        if selected_choice != self.selected
            && let Some(id) = selected_choice
        {
            self.select_clip(id);
        }
    }

    fn timeline_metadata(&self, ui: &mut egui::Ui, p: Palette, total: f64) {
        ui.label(
            egui::RichText::new("TIMELINE")
                .size(11.0)
                .strong()
                .color(p.accent),
        );
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(format!(
                "{} {}",
                self.clips.len(),
                if self.clips.len() == 1 {
                    "clip"
                } else {
                    "clips"
                }
            ))
            .size(12.0)
            .color(p.muted),
        );
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(timecode_precise(self.playhead))
                .monospace()
                .size(12.0)
                .color(p.ink),
        );
        ui.label(
            egui::RichText::new(format!("/ {}", timecode(total)))
                .monospace()
                .size(12.0)
                .color(p.muted),
        );
    }

    fn timeline_split_button(&self, ui: &mut egui::Ui, theme: &egui_shadcn::Theme) -> bool {
        Button::new("Split at playhead")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .radius(ButtonRadius::Medium)
            .enabled(self.can_split() && self.job.is_none())
            .show(ui, theme)
            .on_hover_text("Cut the selected video or audio segment at the red playhead")
            .clicked()
    }

    fn timeline_delete_button(&self, ui: &mut egui::Ui, theme: &egui_shadcn::Theme) -> bool {
        Button::new("Delete segment")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .radius(ButtonRadius::Medium)
            .enabled(
                (self.selected.is_some() || self.selected_audio.is_some()) && self.job.is_none(),
            )
            .show(ui, theme)
            .on_hover_text("Remove only the selected segment from this cut")
            .clicked()
    }

    fn timeline_zoom_buttons(
        &mut self,
        ui: &mut egui::Ui,
        theme: &egui_shadcn::Theme,
        viewport_width: f32,
        total: f64,
    ) {
        if Button::new("+")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .radius(ButtonRadius::Medium)
            .show(ui, theme)
            .on_hover_text("Zoom into timeline")
            .clicked()
        {
            self.timeline_auto_fit = false;
            self.timeline_scale = (self.timeline_scale * 1.3).min(8192.0);
        }
        if Button::new("−")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .radius(ButtonRadius::Medium)
            .show(ui, theme)
            .on_hover_text("Zoom out of timeline")
            .clicked()
        {
            self.timeline_auto_fit = false;
            self.timeline_scale = (self.timeline_scale / 1.3).max(0.01);
        }
        if !self.timeline_auto_fit
            && Button::new("Fit")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .radius(ButtonRadius::Medium)
                .show(ui, theme)
                .on_hover_text("Fit the entire timeline")
                .clicked()
        {
            self.timeline_auto_fit = true;
            let full_scale = viewport_width / total.max(0.25) as f32;
            self.timeline_scale = if self.clips.is_empty() {
                full_scale
            } else {
                fit_timeline_scale(&self.clips, viewport_width).min(full_scale)
            };
        }
    }

    fn timeline_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: &egui_shadcn::Theme,
        total: f64,
        viewport_width: f32,
    ) -> (bool, bool) {
        let width = ui.available_width();
        let mut split = false;
        let mut delete = false;
        if width < 800.0 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                self.timeline_metadata(ui, p, total);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                split = self.timeline_split_button(ui, theme);
                delete = self.timeline_delete_button(ui, theme);
                if width >= 420.0 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.timeline_zoom_buttons(ui, theme, viewport_width, total);
                    });
                }
            });
            if width < 420.0 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    self.timeline_zoom_buttons(ui, theme, viewport_width, total);
                });
            }
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                self.timeline_metadata(ui, p, total);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.timeline_zoom_buttons(ui, theme, viewport_width, total);
                    ui.add_space(12.0);
                    delete = self.timeline_delete_button(ui, theme);
                    split = self.timeline_split_button(ui, theme);
                });
            });
        }
        (split, delete)
    }

    fn show_timeline(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        theme: &egui_shadcn::Theme,
        picker_request: &mut Option<PickerKind>,
    ) {
        let mut select = None;
        let mut select_audio = None;
        let mut reorder = None;
        let mut seek_to = None;
        let mut split = false;
        let mut delete = false;
        let mut trimmed = false;
        let total_length = self.total_length();
        let selected = self.selected;
        let timeline_viewport_width = (ui.available_width() - 28.0).max(160.0);
        if self.timeline_auto_fit {
            let full_scale = timeline_viewport_width / total_length.max(0.25) as f32;
            self.timeline_scale = if self.clips.is_empty() {
                full_scale
            } else {
                fit_timeline_scale(&self.clips, timeline_viewport_width).min(full_scale)
            };
        }
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                let (split_now, delete_now) = self.timeline_toolbar(ui, p, theme, total_length, timeline_viewport_width);
                split = split_now;
                delete = delete_now;
                ui.add_space(9.0);
                let scale = self.timeline_scale;
                let widths: Vec<f32> = self
                    .clips
                    .iter()
                    .map(|clip| clip_width(clip, scale))
                    .collect();
                let video_width = widths.iter().sum::<f32>()
                    + self.transitions.iter().map(|transition| if transition.kind == TransitionKind::Cut { 7.0 } else { -(transition.duration as f32 * scale) }).sum::<f32>();
                let track_width = video_width
                    + ((total_length - self.total_video_length()).max(0.0) as f32 * scale);
                egui::ScrollArea::horizontal()
                    .id_salt("polymath-video-timeline")
                    .show(ui, |ui| {
                        let width = track_width.max(timeline_viewport_width);
                        let (ruler, ruler_response) =
                            ui.allocate_exact_size(vec2(width, 32.0), Sense::click_and_drag());
                        let ruler_response = ruler_response
                            .on_hover_text("Click or drag to seek through the whole cut")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        let (video_lane, _) =
                            ui.allocate_exact_size(vec2(width, 76.0), Sense::hover());
                        let (text_lane, _) =
                            ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
                        let (audio_lane, _) =
                            ui.allocate_exact_size(vec2(width, 43.0), Sense::hover());
                        let (added_audio_lane, _) =
                            ui.allocate_exact_size(vec2(width, 43.0), Sense::hover());
                        let painter = ui.painter().clone();
                        painter.rect_filled(ruler, 4.0, p.raised);
                        painter.rect_filled(video_lane, 7.0, p.raised);
                        painter.rect_filled(text_lane, 7.0, p.raised);
                        painter.rect_filled(audio_lane, 7.0, p.raised);
                        painter.rect_filled(added_audio_lane, 7.0, p.raised);
                        painter.text(
                            pos2(audio_lane.left() + 9.0, audio_lane.center().y),
                            egui::Align2::LEFT_CENTER,
                            "SOURCE AUDIO",
                            egui::FontId::proportional(10.0),
                            p.muted,
                        );
                        painter.text(
                            pos2(added_audio_lane.left() + 9.0, added_audio_lane.center().y),
                            egui::Align2::LEFT_CENTER,
                            "ADDED AUDIO",
                            egui::FontId::proportional(10.0),
                            p.muted,
                        );
                        let mut positions: Vec<(u64, Rect, f64, f64)> =
                            Vec::with_capacity(self.clips.len());
                        let mut x = video_lane.left();
                        let starts: Vec<_> = (0..self.clips.len()).map(|index| self.clip_timeline_start(index)).collect();
                        for (index, clip) in self.clips.iter_mut().enumerate() {
                            let elapsed = starts[index];
                            let w = widths[index];
                            let rect =
                                Rect::from_min_size(pos2(x, video_lane.top() + 4.0), vec2(w, 68.0));
                            painter.rect_filled(rect, 8.0, p.video);
                            if let Some(texture) = &clip.thumbnail {
                                let card_painter = painter.with_clip_rect(rect.shrink(1.0));
                                let mut tile_x = rect.left();
                                while tile_x < rect.right() {
                                    let tile = Rect::from_min_size(
                                        pos2(tile_x, rect.top()),
                                        vec2(112.0_f32.min(rect.right() - tile_x), rect.height()),
                                    );
                                    card_painter.image(
                                        texture.id(),
                                        tile,
                                        Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                    tile_x += 112.0;
                                }
                            }
                            painter.rect_filled(
                                Rect::from_min_max(
                                    pos2(rect.left(), rect.bottom() - 30.0),
                                    rect.max,
                                ),
                                0.0,
                                Color32::from_rgba_unmultiplied(10, 18, 24, 215),
                            );
                            painter.text(
                                pos2(rect.left() + 13.0, rect.bottom() - 17.0),
                                egui::Align2::LEFT_CENTER,
                                shorten_label(&clip.filename(), (w / 8.5) as usize),
                                egui::FontId::proportional(12.0),
                                Color32::WHITE,
                            );
                            painter.rect_stroke(
                                rect,
                                8.0,
                                Stroke::new(
                                    if selected == Some(clip.id) { 2.0 } else { 1.0 },
                                    if selected == Some(clip.id) {
                                        p.accent
                                    } else {
                                        p.line
                                    },
                                ),
                                egui::StrokeKind::Inside,
                            );
                            let left_handle = Rect::from_min_max(
                                rect.min,
                                pos2(rect.left() + 11.0, rect.bottom()),
                            );
                            let right_handle =
                                Rect::from_min_max(pos2(rect.right() - 11.0, rect.top()), rect.max);
                            painter.rect_filled(left_handle, 6.0, p.accent);
                            painter.rect_filled(right_handle, 6.0, p.accent);
                            let body = ui
                                .interact(
                                    rect.shrink2(vec2(12.0, 0.0)),
                                    ui.make_persistent_id(("video-clip", clip.id)),
                                    Sense::click_and_drag(),
                                )
                                .on_hover_text("Select or drag to reorder");
                            if body.clicked() {
                                select = Some(clip.id);
                            }
                            if body.drag_stopped()
                                && let Some(pointer) = body.interact_pointer_pos()
                            {
                                reorder = Some((clip.id, pointer.x - video_lane.left()));
                            }
                            if let Some(probe) = &clip.probe {
                                let left = ui
                                    .interact(
                                        left_handle,
                                        ui.make_persistent_id(("trim-in", clip.id)),
                                        Sense::drag(),
                                    )
                                    .on_hover_text("Drag to trim the beginning");
                                let right = ui
                                    .interact(
                                        right_handle,
                                        ui.make_persistent_id(("trim-out", clip.id)),
                                        Sense::drag(),
                                    )
                                    .on_hover_text("Drag to trim the end");
                                if left.dragged() {
                                    self.timeline_auto_fit = false;
                                    clip.start = (clip.start
                                        + left.drag_delta().x as f64 / scale as f64)
                                        .clamp(0.0, (clip.end - MIN_TRIM).max(0.0));
                                    trimmed = true;
                                }
                                if right.dragged() {
                                    self.timeline_auto_fit = false;
                                    clip.end = (clip.end
                                        + right.drag_delta().x as f64 / scale as f64)
                                        .clamp(clip.start + MIN_TRIM, probe.duration);
                                    trimmed = true;
                                }
                            }
                            painter.text(
                                pos2(x + 5.0, ruler.top() + 7.0),
                                egui::Align2::LEFT_TOP,
                                timecode(elapsed),
                                egui::FontId::monospace(10.0),
                                p.muted,
                            );
                            positions.push((clip.id, rect, elapsed, clip.length()));
                            x += w + self.transitions.get(index).map_or(0.0, |transition|
                                if transition.kind == TransitionKind::Cut { 7.0 } else { -(transition.duration as f32 * scale) });
                        }
                        let video_end = self.total_video_length();
                        if total_length > video_end || positions.is_empty() {
                            let tail_left = positions
                                .last()
                                .map_or(video_lane.left(), |(_, rect, _, _)| rect.right());
                            let tail_width =
                                ((total_length - video_end).max(0.25) as f32 * scale).max(1.0);
                            positions.push((
                                0,
                                Rect::from_min_size(
                                    pos2(tail_left, video_lane.top()),
                                    vec2(tail_width, video_lane.height()),
                                ),
                                video_end,
                                total_length - video_end,
                            ));
                        }
                        for track in &self.audios {
                            let lane = if track.original {
                                audio_lane
                            } else {
                                added_audio_lane
                            };
                            let start_x = timeline_x_for_time(&positions, track.start);
                            let end_x =
                                timeline_x_for_time(&positions, track.start + track.length());
                            if end_x > start_x {
                                let bar = Rect::from_min_max(
                                    pos2(start_x, lane.top() + 5.0),
                                    pos2(end_x, lane.bottom() - 5.0),
                                );
                                painter.rect_filled(bar, 6.0, p.audio);
                                painter.rect_stroke(
                                    bar,
                                    6.0,
                                    Stroke::new(
                                        if self.selected_audio == Some(track.id) {
                                            2.0
                                        } else {
                                            1.0
                                        },
                                        if self.selected_audio == Some(track.id) {
                                            p.accent
                                        } else {
                                            p.line
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                painter.text(
                                    pos2(bar.left() + 12.0, bar.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    shorten_label(
                                        &format!(
                                            "{} · {}",
                                            if track.original { "Source" } else { "Added" },
                                            track.filename()
                                        ),
                                        (bar.width() / 8.0) as usize,
                                    ),
                                    egui::FontId::proportional(11.0),
                                    p.ink,
                                );
                                if ui
                                    .interact(
                                        bar,
                                        ui.make_persistent_id(("audio-segment", track.id)),
                                        Sense::click(),
                                    )
                                    .on_hover_text("Select audio segment")
                                    .clicked()
                                {
                                    select_audio = Some(track.id);
                                }
                            }
                        }
                        for (index, transition) in self.transitions.iter().enumerate() {
                            if let Some((_, rect, _, _)) = positions.get(index + 1) {
                                let marker = Rect::from_center_size(pos2(rect.left(), ruler.center().y), vec2(22.0, 21.0));
                                painter.rect_filled(marker, 6.0, if transition.kind == TransitionKind::Cut { p.raised } else { p.video });
                                painter.rect_stroke(marker, 6.0, Stroke::new(1.0, p.accent), egui::StrokeKind::Inside);
                                painter.text(marker.center(), egui::Align2::CENTER_CENTER, "◀▶", egui::FontId::proportional(9.0), p.ink);
                                if ui.interact(marker, ui.make_persistent_id(("transition", index)), Sense::click())
                                    .on_hover_text(format!("{} · edit transition", transition.kind.label())).clicked() {
                                    self.selected_boundary = index;
                                    self.inspector_open = true;
                                    self.inspector_panel = InspectorPanel::Transitions;
                                }
                            }
                        }
                        if self.texts.is_empty() {
                            painter.text(pos2(text_lane.left() + 9.0, text_lane.center().y), egui::Align2::LEFT_CENTER,
                                "TEXT OVERLAYS", egui::FontId::proportional(10.0), p.muted);
                        } else {
                            for (index, overlay) in self.texts.iter().enumerate() {
                                let left = timeline_x_for_time(&positions, overlay.start);
                                let right = timeline_x_for_time(&positions, overlay.end);
                                if right > left {
                                    let bar = Rect::from_min_max(pos2(left, text_lane.top() + 3.0), pos2(right, text_lane.bottom() - 3.0));
                                    painter.rect_filled(bar, 5.0, p.video);
                                    painter.text(pos2(bar.left() + 8.0, bar.center().y), egui::Align2::LEFT_CENTER,
                                        shorten_label(&overlay.text, (bar.width() / 8.0) as usize), egui::FontId::proportional(11.0), p.ink);
                                    if ui.interact(bar, ui.make_persistent_id(("title", index)), Sense::click()).clicked() {
                                        self.selected_text = Some(index);
                                        self.inspector_open = true;
                                        self.inspector_panel = InspectorPanel::Text;
                                    }
                                }
                            }
                        }
                        let playhead_x = timeline_x_for_time(&positions, self.playhead);
                        let seek_track = Rect::from_min_max(
                            pos2(ruler.left() + 4.0, ruler.bottom() - 8.0),
                            pos2(ruler.right() - 4.0, ruler.bottom() - 4.0),
                        );
                        painter.rect_filled(seek_track, 2.0, p.line);
                        if playhead_x > seek_track.left() {
                            painter.rect_filled(
                                Rect::from_min_max(seek_track.min, pos2(playhead_x.min(seek_track.right()), seek_track.bottom())),
                                2.0,
                                p.accent,
                            );
                        }
                        painter.line_segment(
                            [
                                pos2(playhead_x, ruler.top()),
                                pos2(playhead_x, added_audio_lane.bottom()),
                            ],
                            Stroke::new(2.0, p.accent),
                        );
                        painter.circle_filled(pos2(playhead_x, ruler.bottom() - 6.0), 6.0, p.accent);
                        if (ruler_response.clicked() || ruler_response.dragged())
                            && let Some(pointer) = ruler_response.interact_pointer_pos()
                        {
                            seek_to = Some(timeline_time_for_x(&positions, pointer.x));
                        }
                        let visible_track = ruler
                            .union(video_lane)
                            .union(text_lane)
                            .union(audio_lane)
                            .union(added_audio_lane)
                            .intersect(ui.clip_rect());
                        let (pointer, scroll_x, zoom, dragging) = ui.input(|input| {
                            (
                                input.pointer.hover_pos(),
                                input.smooth_scroll_delta.x,
                                input.zoom_delta(),
                                input.pointer.primary_down(),
                            )
                        });
                        if !positions.is_empty()
                            && pointer.is_some_and(|point| visible_track.contains(point))
                            && scroll_x.abs() > 0.5
                            && (zoom - 1.0).abs() < 0.001
                            && !dragging
                        {
                            seek_to = Some(timeline_time_after_swipe(
                                &positions,
                                self.playhead,
                                scroll_x,
                            ));
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Click or drag the seek bar · ← / → seek 10 s · Drag clip edges to trim")
                            .size(11.0)
                            .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Button::new("Add audio")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .radius(ButtonRadius::Medium)
                            .enabled(self.picker.is_none())
                            .show(ui, theme)
                            .clicked()
                        {
                            *picker_request = Some(PickerKind::Audio);
                        }
                    });
                });
            });
        if let Some(id) = select {
            self.select_clip(id);
        }
        if let Some(id) = select_audio {
            self.select_audio(id);
        }
        if let Some(seconds) = seek_to {
            self.pause_preview();
            self.set_playhead(seconds);
            ui.ctx().request_repaint();
        }
        if split {
            if let Err(error) = self.split_selected() {
                self.notice = Some(error);
            }
        }
        if delete {
            if let Err(error) = self.delete_selected() {
                self.notice = Some(error);
            }
        }
        if trimmed {
            self.reconcile_effects();
            self.sync_linked_audio();
            self.dirty = true;
            if let Some(index) = self.selected_index() {
                self.preview_source_time = self
                    .preview_source_time
                    .clamp(self.clips[index].start, self.clips[index].end);
                self.playhead = self.selected_timeline_start() + self.preview_source_time
                    - self.clips[index].start;
            }
        }
        if let Some((id, pointer_x)) = reorder {
            let widths: Vec<f32> = self
                .clips
                .iter()
                .map(|clip| clip_width(clip, self.timeline_scale))
                .collect();
            let mut cursor = 0.0;
            let mut destination = self.clips.len();
            for (index, width) in widths.iter().enumerate() {
                if pointer_x < cursor + *width * 0.5 {
                    destination = index;
                    break;
                }
                cursor += *width + 7.0;
            }
            if let Some(from) = self.clips.iter().position(|clip| clip.id == id) {
                let insertion = if destination > from {
                    destination - 1
                } else {
                    destination
                };
                if insertion != from {
                    let clip = self.clips.remove(from);
                    self.clips.insert(insertion, clip);
                    self.transitions.fill(TransitionSpec::default());
                    self.sync_linked_audio();
                    self.dirty = true;
                    self.select_clip(id);
                }
            }
        }
    }

    fn show_export_status(
        &self,
        ui: &mut egui::Ui,
        status: &ExportStatus,
        p: Palette,
        theme: &egui_shadcn::Theme,
    ) {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(9)
            .inner_margin(egui::Margin::symmetric(13, 9))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(status.phase.label())
                            .size(12.0)
                            .strong()
                            .color(p.ink),
                    );
                    if self.job.is_some() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if Button::new("Cancel")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .radius(ButtonRadius::Medium)
                                .show(ui, theme)
                                .clicked()
                            {
                                if let Some(job) = &self.job {
                                    job.cancel();
                                }
                            }
                        });
                    }
                });
                ui.add(
                    egui::ProgressBar::new(status.fraction.clamp(0.0, 1.0))
                        .desired_width(ui.available_width()),
                );
                if let Some(error) = &status.error {
                    ui.colored_label(p.accent, error);
                }
                if let Some(path) = &status.output {
                    ui.label(
                        egui::RichText::new(path.display().to_string())
                            .size(11.0)
                            .color(p.muted),
                    );
                }
            });
    }
}

fn timecode(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}",
        total / 3600,
        (total / 60) % 60,
        total % 60
    )
}

fn timecode_precise(seconds: f64) -> String {
    let centiseconds = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}.{:02}",
        centiseconds / 360_000,
        (centiseconds / 6_000) % 60,
        (centiseconds / 100) % 60,
        centiseconds % 100
    )
}

fn quality_label(quality: Quality) -> &'static str {
    quality.label()
}

fn clip_width(clip: &UiClip, scale: f32) -> f32 {
    (clip.length() as f32 * scale).clamp(128.0, 2400.0)
}

fn fit_timeline_scale(clips: &[UiClip], viewport_width: f32) -> f32 {
    if clips.is_empty() {
        return 18.0;
    }
    let target = (viewport_width - 10.0).max(160.0);
    let content_width = |scale: f32| {
        clips
            .iter()
            .map(|clip| clip_width(clip, scale))
            .sum::<f32>()
            + clips.len().saturating_sub(1) as f32 * 7.0
    };
    let mut low = 0.01_f32;
    let mut high = 8192.0_f32;
    for _ in 0..22 {
        let middle = (low + high) * 0.5;
        if content_width(middle) <= target {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn primary_button_style(theme: &egui_shadcn::Theme, accent: Color32) -> ButtonStyle {
    let mut style =
        ButtonStyle::from_variant_with_accent(&theme.palette, ButtonVariant::Solid, accent);
    let ink = if accent.r() > 220 {
        Color32::from_rgb(25, 27, 30)
    } else {
        Color32::WHITE
    };
    style.text = ink;
    style.text_hover = ink;
    style.text_active = ink;
    style
}

fn timeline_x_for_time(positions: &[(u64, Rect, f64, f64)], seconds: f64) -> f32 {
    if let Some((_, rect, start, length)) = positions
        .iter()
        .rev()
        .find(|(_, _, start, length)| seconds >= *start && seconds <= start + length)
    {
        return rect.left()
            + ((seconds - start) / length.max(MIN_TRIM)).clamp(0.0, 1.0) as f32 * rect.width();
    }
    positions.last().map_or(0.0, |(_, rect, _, _)| rect.right())
}

fn timeline_time_for_x(positions: &[(u64, Rect, f64, f64)], x: f32) -> f64 {
    if let Some((_, rect, start, length)) = positions
        .iter()
        .rev()
        .find(|(_, rect, _, _)| x >= rect.left())
    {
        return start + ((x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64 * length;
    }
    0.0
}

fn timeline_time_after_swipe(
    positions: &[(u64, Rect, f64, f64)],
    playhead: f64,
    scroll_x: f32,
) -> f64 {
    let current_x = timeline_x_for_time(positions, playhead);
    timeline_time_for_x(positions, current_x - scroll_x)
}

fn shorten_label(value: &str, max_chars: usize) -> String {
    let limit = max_chars.max(4);
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let head: String = value.chars().take(limit.saturating_sub(1)).collect();
    format!("{head}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_finger_swipe_moves_and_clamps_the_playhead() {
        let positions = [(
            1,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 20.0)),
            0.0,
            10.0,
        )];
        assert!((timeline_time_after_swipe(&positions, 5.0, -20.0) - 7.0).abs() < 0.001);
        assert!((timeline_time_after_swipe(&positions, 5.0, 20.0) - 3.0).abs() < 0.001);
        assert_eq!(timeline_time_after_swipe(&positions, 5.0, 200.0), 0.0);
        assert_eq!(timeline_time_after_swipe(&positions, 5.0, -200.0), 10.0);
    }

    #[test]
    fn closing_the_last_video_resets_the_editor_state() {
        let mut editor = VideoEditor::new();
        editor.clips.push(UiClip {
            id: 1,
            path: PathBuf::from("/tmp/video-test-source.mp4"),
            probe: None,
            start: 0.0,
            end: 10.0,
            thumbnail: None,
            error: None,
        });
        editor.selected = Some(1);
        editor.playhead = 5.0;
        editor.output = Some(PathBuf::from("/tmp/video-test-output.mp4"));
        editor.dirty = true;
        assert!(editor.close_selected_clip());
        assert!(editor.clips.is_empty());
        assert_eq!(editor.playhead, 0.0);
        assert!(editor.output.is_none());
        assert!(!editor.has_unsaved_work());
    }

    #[test]
    fn deleting_last_video_keeps_remaining_audio_unsaved() {
        let mut editor = VideoEditor::new();
        editor.clips.push(UiClip {
            id: 1,
            path: PathBuf::from("/tmp/video-test-source.mp4"),
            probe: None,
            start: 0.0,
            end: 10.0,
            thumbnail: None,
            error: None,
        });
        editor.audios.push(UiAudio {
            id: 1,
            path: PathBuf::from("/tmp/audio-test-source.wav"),
            duration: Some(10.0),
            source_start: 0.0,
            source_end: 10.0,
            start: 0.0,
            gain: 1.0,
            original: false,
            align_to_video: None,
            error: None,
        });
        editor.selected = Some(1);
        assert!(editor.close_selected_clip());
        assert!(editor.clips.is_empty());
        assert_eq!(editor.audios.len(), 1);
        assert!(editor.has_unsaved_work());
        assert!(editor.close_opened_video());
        assert!(!editor.has_unsaved_work());
    }
}
