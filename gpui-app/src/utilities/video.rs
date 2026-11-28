//! Timeline behavior extracted from src/video_editor.rs. Engine export and preview retain
//! the same source trims, linked original audio, transition overlap and title time semantics.
#[path = "../../../src/video_pipeline.rs"]
pub mod pipeline;
#[path = "video_preview.rs"]
mod preview;
use pipeline::{
    AudioTrack, Clip, ExportJob, ExportPhase, ExportRequest, ExportStatus, Probe, Quality,
    TextOverlay, TextPlacement, TransitionKind, TransitionSpec,
};
use preview::VideoPreview;
use std::{
    hash::{Hash, Hasher},
    path::PathBuf,
};
const MAX_CLIPS: usize = 64;
const MIN_TRIM: f64 = 0.25;
#[derive(Clone)]
struct UiClip {
    id: u64,
    path: PathBuf,
    probe: Option<Probe>,
    start: f64,
    end: f64,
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

#[derive(Default)]
pub struct Timeline {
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
    output: Option<PathBuf>,
    quality: Quality,
    mute_original: bool,
    dirty: bool,
    job: Option<ExportJob>,
    export_status: Option<ExportStatus>,
    notice: Option<String>,
    playback: VideoPreview,
}
impl Timeline {
    pub fn has_unsaved_work(&self) -> bool {
        self.dirty || self.job.is_some()
    }
    pub fn tick(&mut self, visible: bool) {
        if let Some(job) = &mut self.job {
            let status = job.poll();
            let terminal = status.phase.is_terminal();
            if status.phase == ExportPhase::Done {
                self.dirty = false;
            }
            self.export_status = Some(status);
            if terminal {
                self.job = None;
            }
        }
        let revision = self.cut_revision();
        let total = self.total_length();
        if let Some(time) = self.playback.tick(visible, revision, self.playhead, total) {
            self.update_playhead(time);
        }
    }
    /// Probing runs on the host's background worker before insertion.
    pub fn add_probed(
        &mut self,
        path: PathBuf,
        probe: Probe,
        audio_only: bool,
    ) -> Result<(), String> {
        if self.job.is_some() {
            return Err("Wait for the export to finish.".into());
        }
        if !probe.duration.is_finite() || probe.duration < MIN_TRIM {
            return Err("Media is too short.".into());
        }
        if audio_only {
            if !probe.has_audio {
                return Err("This file has no audio track.".into());
            }
            if self.audios.len() >= 128 {
                return Err("This timeline supports up to 128 audio segments.".into());
            }
            let id = self.next_audio_id;
            self.next_audio_id += 1;
            self.audios.push(UiAudio {
                id,
                path,
                duration: Some(probe.duration),
                source_start: 0.0,
                source_end: probe.duration,
                start: 0.0,
                gain: 0.7,
                original: false,
                align_to_video: None,
                error: None,
            });
            self.selected_audio = Some(id);
        } else {
            if !probe.has_video {
                return Err("This file has no video track.".into());
            }
            if self.clips.len() >= MAX_CLIPS {
                return Err("This timeline supports up to 64 video clips.".into());
            }
            let id = self.next_id;
            self.next_id += 1;
            if !self.clips.is_empty() {
                self.transitions.push(TransitionSpec::default());
            }
            if probe.has_audio {
                let audio_id = self.next_audio_id;
                self.next_audio_id += 1;
                self.audios.push(UiAudio {
                    id: audio_id,
                    path: path.clone(),
                    duration: Some(probe.duration),
                    source_start: 0.0,
                    source_end: probe.duration,
                    start: 0.0,
                    gain: 1.0,
                    original: true,
                    align_to_video: Some(id),
                    error: None,
                });
            }
            self.clips.push(UiClip {
                id,
                path,
                start: 0.0,
                end: probe.duration,
                probe: Some(probe),
                error: None,
            });
            self.sync_linked_audio();
            self.select_clip(id);
        }
        self.dirty = true;
        Ok(())
    }
    fn trim_selected(&mut self, start: f64, end: f64) -> Result<(), String> {
        if let Some(id) = self.selected_audio {
            let track = self
                .audios
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or("Select an audio segment.")?;
            if !start.is_finite()
                || !end.is_finite()
                || start < 0.0
                || end > track.duration.unwrap_or(0.0)
                || end - start < MIN_TRIM
            {
                return Err("Trim must stay inside the audio source and keep 0.25 seconds.".into());
            }
            track.source_start = start;
            track.source_end = end;
            track.align_to_video = None;
            self.dirty = true;
            Ok(())
        } else {
            let index = self.selected_index().ok_or("Select a segment.")?;
            self.set_clip_trim(index, start, end)
        }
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

        self.dirty = true;
        Ok(())
    }

    fn update_title(
        &mut self,
        index: usize,
        text: String,
        start: f64,
        end: f64,
        size: u32,
    ) -> Result<(), String> {
        if text.trim().is_empty()
            || text.len() > 500
            || !start.is_finite()
            || !end.is_finite()
            || start < 0.0
            || end <= start
            || end > self.total_video_length()
            || !(16..=96).contains(&size)
        {
            return Err("Enter text and a valid video time range; title size is 16–96.".into());
        }
        let overlay = self.texts.get_mut(index).ok_or("Title is unavailable.")?;
        overlay.text = text;
        overlay.start = start;
        overlay.end = end;
        overlay.size = size;
        self.dirty = true;
        Ok(())
    }
    fn update_selected_audio(&mut self, start: f64, gain: f32) -> Result<(), String> {
        if !start.is_finite()
            || start < 0.0
            || start > self.total_length()
            || !gain.is_finite()
            || !(0.0..=1.0).contains(&gain)
        {
            return Err("Audio start must be on the timeline and level between 0 and 1.".into());
        }
        let id = self.selected_audio.ok_or("Select an audio segment.")?;
        let track = self
            .audios
            .iter_mut()
            .find(|track| track.id == id)
            .ok_or("Audio is unavailable.")?;
        track.start = start;
        track.gain = gain;
        track.align_to_video = None;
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
                .ok_or("Selected audio is missing.")?;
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
            let index = self.selected_index().ok_or("Selected clip is missing.")?;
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
        self.dirty = true;
        true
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
        let cut = self.cut_request(PathBuf::new(), Quality::Preview);
        self.playback.play(cut, self.cut_revision(), self.playhead)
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

impl Drop for Timeline {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
        self.playback.stop();
    }
}

use crate::{
    components::{self, ButtonVariant},
    editors::input::TextInput,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{
    Context, Entity, ObjectFit, PathPromptOptions, Render, RenderImage, Window, canvas, div,
    prelude::*,
};
use std::{path::Path, sync::Arc};

pub struct VideoView {
    pub timeline: Timeline,
    dark: bool,
    active: bool,
    loading: bool,
    generation: u64,
    notice: String,
    trim_start: Entity<TextInput>,
    trim_end: Entity<TextInput>,
    title: Entity<TextInput>,
    title_start: Entity<TextInput>,
    title_end: Entity<TextInput>,
    title_size: Entity<TextInput>,
    audio_start: Entity<TextInput>,
    audio_gain: Entity<TextInput>,
    transition_duration: Entity<TextInput>,
    inspector_open: bool,
    inspector_panel: u8,
    menu: Option<&'static str>,
    timeline_zoom: f32,
    timeline_drag: Option<controls::TimelineDrag>,
    image: Option<Arc<RenderImage>>,
    frame_time: Option<f64>,
    preview_key: Option<(u64, u32, u64)>,
    preview_pending: bool,
    still_frame: bool,
    ruler_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
}
impl VideoView {
    pub fn new(dark: bool, cx: &mut Context<Self>) -> Self {
        let trim_start = cx.new(|cx| TextInput::new("0", dark, cx));
        let trim_end = cx.new(|cx| TextInput::new("0", dark, cx));
        let title = cx.new(|cx| TextInput::new("Your text", dark, cx));
        let title_start = cx.new(|cx| TextInput::new("0", dark, cx));
        let title_end = cx.new(|cx| TextInput::new("3", dark, cx));
        let title_size = cx.new(|cx| TextInput::new("42", dark, cx));
        let audio_start = cx.new(|cx| TextInput::new("0", dark, cx));
        let audio_gain = cx.new(|cx| TextInput::new("0.7", dark, cx));
        let transition_duration = cx.new(|cx| TextInput::new("0.6", dark, cx));
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(40)).await;
                if this
                    .update(cx, |this, cx| {
                        let changing = this.timeline.job.is_some()
                            || this.timeline.playback.playing_or_preparing();
                        this.timeline.tick(this.active);
                        if let Some(frame) = this.timeline.playback.frame() {
                            if this.frame_time != Some(frame.time) {
                                if let Some(mut pixels) = image::RgbaImage::from_raw(
                                    frame.width,
                                    frame.height,
                                    frame.rgba.clone(),
                                ) {
                                    for pixel in pixels.pixels_mut() {
                                        pixel.0.swap(0, 2);
                                    }
                                    this.image =
                                        Some(Arc::new(RenderImage::new(vec![image::Frame::new(
                                            pixels,
                                        )])));
                                    this.frame_time = Some(frame.time);
                                    this.still_frame = false;
                                }
                            }
                        }
                        if this.active {
                            this.request_still(cx);
                        }
                        if changing {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            timeline: Timeline::default(),
            dark,
            active: true,
            loading: false,
            generation: 0,
            notice: String::new(),
            trim_start,
            trim_end,
            title,
            title_start,
            title_end,
            title_size,
            audio_start,
            audio_gain,
            transition_duration,
            inspector_open: false,
            inspector_panel: 0,
            menu: None,
            timeline_zoom: 1.0,
            timeline_drag: None,
            image: None,
            frame_time: None,
            preview_key: None,
            preview_pending: false,
            still_frame: false,
            ruler_bounds: Default::default(),
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark == dark {
            return;
        }
        self.dark = dark;
        for input in [
            &self.trim_start,
            &self.trim_end,
            &self.title,
            &self.title_start,
            &self.title_end,
            &self.title_size,
            &self.audio_start,
            &self.audio_gain,
            &self.transition_duration,
        ] {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        cx.notify();
    }
    pub fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.active == active {
            return;
        }
        self.active = active;
        if !active {
            self.timeline.pause_preview();
        }
        cx.notify();
    }
    pub fn has_export_running(&self) -> bool {
        self.timeline.job.is_some()
    }
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = &self.timeline.job {
            job.cancel();
        }
        self.timeline.stop_preview();
        self.generation = self.generation.saturating_add(1);
        self.loading = false;
        self.preview_pending = false;
        cx.notify();
    }
    pub fn has_unsaved_work(&self) -> bool {
        self.timeline.has_unsaved_work() || self.loading
    }
    pub fn discard(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.saturating_add(1);
        self.loading = false;
        self.timeline = Timeline::default();
        self.image = None;
        self.frame_time = None;
        self.preview_key = None;
        self.preview_pending = false;
        self.inspector_open = false;
        self.menu = None;
        self.timeline_zoom = 1.0;
        cx.notify();
    }
    pub fn add_paths(&mut self, paths: Vec<PathBuf>, audio: bool, cx: &mut Context<Self>) {
        if self.loading || self.timeline.job.is_some() {
            self.notice = "Wait for the current operation to finish.".into();
            cx.notify();
            return;
        }
        if paths.len() > 32 {
            self.notice = "Choose up to 32 clips at a time.".into();
            cx.notify();
            return;
        }
        self.loading = true;
        let generation = self.generation;
        let task = cx.background_executor().spawn(async move {
            paths
                .into_iter()
                .map(|path| {
                    let result = pipeline::probe(&path);
                    (path, result)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let results = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.loading = false;
                let mut errors = Vec::new();
                for (path, result) in results {
                    if let Err(error) =
                        result.and_then(|probe| this.timeline.add_probed(path, probe, audio))
                    {
                        errors.push(error);
                    }
                }
                this.notice = errors.join("\n");
                this.sync_fields(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn pick(&mut self, audio: bool, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(if audio { "Add audio" } else { "Add video" }.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picker.await {
                let _ = this.update(cx, |this, cx| this.add_paths(paths, audio, cx));
            }
        })
        .detach();
    }
    fn request_still(&mut self, cx: &mut Context<Self>) {
        if self.preview_pending || self.timeline.playback.playing_or_preparing() {
            return;
        }
        let Some(index) = self.timeline.selected_index() else {
            return;
        };
        let clip = &self.timeline.clips[index];
        if !clip.ready() {
            return;
        }
        let time = self
            .timeline
            .preview_source_time
            .clamp(clip.start, clip.end);
        let key = (
            clip.id,
            (time * 2.0).round() as u32,
            self.timeline.cut_revision(),
        );
        if self.preview_key == Some(key) {
            return;
        }
        self.preview_key = Some(key);
        self.preview_pending = true;
        let path = clip.path.clone();
        let generation = self.generation;
        let transition = index.checked_sub(1).and_then(|previous| {
            let spec = self.timeline.transitions.get(previous)?;
            let start = self.timeline.clip_timeline_start(index);
            if spec.kind == TransitionKind::Cut
                || self.timeline.playhead < start
                || self.timeline.playhead >= start + spec.duration
            {
                return None;
            }
            let previous = &self.timeline.clips[previous];
            Some((
                previous.path.clone(),
                (previous.end - spec.duration + self.timeline.playhead - start)
                    .min(previous.end - 0.02),
                spec.kind,
                ((self.timeline.playhead - start) / spec.duration).clamp(0.0, 1.0) as f32,
            ))
        });
        let task = cx.background_executor().spawn(async move {
            pipeline::thumbnail(&path, time, 1000)
                .and_then(|current| {
                    if let Some((path, time, kind, progress)) = transition {
                        let previous = pipeline::thumbnail(&path, time, 1000)?;
                        blend_transition_preview(&previous, &current, kind, progress)
                    } else {
                        Ok(current)
                    }
                })
                .and_then(|bytes| {
                    let mut pixels = image::load_from_memory(&bytes)
                        .map_err(|error| error.to_string())?
                        .to_rgba8();
                    for pixel in pixels.pixels_mut() {
                        pixel.0.swap(0, 2);
                    }
                    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
                })
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.generation != generation || this.preview_key != Some(key) {
                    return;
                }
                this.preview_pending = false;
                match result {
                    Ok(image) => {
                        this.image = Some(image);
                        this.still_frame = true;
                    }
                    Err(error) => this.notice = error,
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn sync_fields(&mut self, cx: &mut Context<Self>) {
        if let Some(track) = self
            .timeline
            .audios
            .iter()
            .find(|track| Some(track.id) == self.timeline.selected_audio)
        {
            self.trim_start.update(cx, |input, cx| {
                input.set_text(&format!("{:.3}", track.source_start), cx)
            });
            self.trim_end.update(cx, |input, cx| {
                input.set_text(&format!("{:.3}", track.source_end), cx)
            });
            self.audio_start.update(cx, |input, cx| {
                input.set_text(&format!("{:.3}", track.start), cx)
            });
            self.audio_gain.update(cx, |input, cx| {
                input.set_text(&format!("{:.2}", track.gain), cx)
            });
        } else if let Some(index) = self.timeline.selected_index() {
            let clip = &self.timeline.clips[index];
            self.trim_start.update(cx, |input, cx| {
                input.set_text(&format!("{:.3}", clip.start), cx)
            });
            self.trim_end.update(cx, |input, cx| {
                input.set_text(&format!("{:.3}", clip.end), cx)
            });
        }
    }
    fn act(
        &mut self,
        action: impl FnOnce(&mut Timeline) -> Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        if self.timeline.job.is_some() {
            self.notice = "Wait for the export to finish.".into();
        } else {
            self.notice = action(&mut self.timeline).err().unwrap_or_default();
        }
        self.sync_fields(cx);
        cx.notify();
    }
    fn scrub(&mut self, x: gpui::Pixels, cx: &mut Context<Self>) {
        if let Some(bounds) = self.ruler_bounds.get() {
            if bounds.size.width > gpui::px(0.0) {
                let ratio = ((x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
                let time = f64::from(ratio) * self.timeline.total_length();
                self.notice = self.timeline.seek(time).err().unwrap_or_default();
                cx.notify();
            }
        }
    }
    fn export(&mut self, cx: &mut Context<Self>) {
        if self.timeline.output.is_some() {
            self.notice = self.timeline.start_export().err().unwrap_or_default();
            cx.notify();
        } else {
            self.choose_output(cx);
        }
    }
    fn choose_output(&mut self, cx: &mut Context<Self>) {
        if self.timeline.job.is_some() || self.loading {
            return;
        }
        let suggestion = if self.timeline.clips.is_empty() {
            "Untitled audio.m4a"
        } else {
            "Untitled video.mp4"
        };
        let picker = cx.prompt_for_new_path(Path::new("."), Some(suggestion));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = picker.await {
                let _ = this.update(cx, |this, cx| {
                    this.notice = this
                        .timeline
                        .set_output_path(path)
                        .err()
                        .unwrap_or_default();
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
impl Render for VideoView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Video);
        if self.timeline.clips.is_empty() && self.timeline.audios.is_empty() {
            let label = |text: &'static str, color: gpui::Hsla| {
                div()
                    .text_size(scaled(10.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(color)
                    .child(text)
            };
            let stage = components::column()
                .gap(scaled(0.0))
                .p(scaled(12.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(12.0))
                .child(label("FRAME PREVIEW", p.muted))
                .child(
                    components::column()
                        .mt(scaled(10.0))
                        .h(scaled(340.0))
                        .rounded(scaled(10.0))
                        .bg(gpui::rgb(0x0d1218))
                        .items_center()
                        .justify_center()
                        .gap(scaled(9.0))
                        .child(label("01  /  IMPORT FOOTAGE", p.accent))
                        .child(
                            div()
                                .text_size(scaled(23.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(gpui::rgb(0xffffff))
                                .child("Every cut starts here"),
                        )
                        .child(
                            div()
                                .text_size(scaled(12.0))
                                .text_color(gpui::rgb(0xaeb9c3))
                                .child("Choose videos from your Mac. Arrange and trim them below."),
                        )
                        .child(
                            components::button(
                                "video-empty-import",
                                "Choose videos",
                                p,
                                ButtonVariant::Primary,
                            )
                            .mt(scaled(9.0))
                            .h(scaled(40.0))
                            .on_click(cx.listener(|this, _, _, cx| this.pick(false, cx))),
                        )
                        .child(
                            div()
                                .mt(scaled(1.0))
                                .text_size(scaled(10.0))
                                .text_color(gpui::rgb(0x8997a4))
                                .child("Your source files remain untouched"),
                        ),
                );
            let mut lanes = components::column()
                .gap(scaled(10.0))
                .px(scaled(14.0))
                .py(scaled(10.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(12.0))
                .child(label("TIMELINE", p.accent));
            for (lane, hint) in [
                ("VIDEO", "Your clips will appear here"),
                ("AUDIO", "Add a soundtrack after importing video"),
            ] {
                lanes = lanes.child(
                    components::row()
                        .px(scaled(12.0))
                        .py(scaled(9.0))
                        .rounded(scaled(7.0))
                        .bg(p.hover)
                        .gap(scaled(20.0))
                        .child(label(lane, p.muted))
                        .child(
                            div()
                                .text_size(scaled(11.0))
                                .text_color(p.muted)
                                .child(hint),
                        ),
                );
            }
            return div()
                .id("video-workspace-empty")
                .size_full()
                .overflow_y_scroll()
                .bg(p.canvas)
                .child(
                    components::column()
                        .px(scaled(22.0))
                        .py(scaled(16.0))
                        .gap(scaled(12.0))
                        .child(
                            components::column()
                                .gap(scaled(4.0))
                                .child(label("VIDEO STUDIO", p.accent))
                                .child(
                                    div()
                                        .text_size(scaled(26.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(p.ink)
                                        .child("Your cut"),
                                ),
                        )
                        .child(stage)
                        .child(lanes)
                        .when(self.loading, |view| view.child("Inspecting local clips…"))
                        .when(!self.notice.is_empty(), |view| {
                            view.child(self.notice.clone())
                        }),
                )
                .into_any_element();
        }

        self.render_populated(window, cx)
    }
}

#[path = "video_controls.rs"]
mod controls;

#[cfg(test)]
mod tests {
    use super::*;
    fn probe(duration: f64) -> Probe {
        Probe {
            duration,
            width: 640,
            height: 360,
            fps: Some(30.0),
            has_video: true,
            has_audio: true,
            video_codec: Some("h264".into()),
            audio_codec: Some("aac".into()),
        }
    }
    #[test]
    fn title_edits_reject_invalid_ranges_without_mutating_the_existing_overlay() {
        let mut timeline = Timeline::default();
        timeline
            .add_probed(PathBuf::from("clip.mp4"), probe(10.0), false)
            .unwrap();
        timeline
            .add_text_overlay("Original".into(), 1.0, 3.0)
            .unwrap();
        assert!(
            timeline
                .update_title(0, "Invalid".into(), f64::NAN, 3.0, 42)
                .is_err()
        );
        assert!(
            timeline
                .update_title(0, "Invalid".into(), 1.0, 11.0, 42)
                .is_err()
        );
        assert_eq!(timeline.texts[0].text, "Original");
        timeline
            .update_title(0, "Updated".into(), 2.0, 4.0, 60)
            .unwrap();
        assert_eq!(
            (
                timeline.texts[0].start,
                timeline.texts[0].end,
                timeline.texts[0].size
            ),
            (2.0, 4.0, 60)
        );
        assert_eq!(timeline.texts[0].placement, TextPlacement::Bottom);
    }
    #[test]
    fn audio_options_change_only_selected_segment_and_detach_its_timing() {
        let mut timeline = Timeline::default();
        timeline
            .add_probed(PathBuf::from("one.mp4"), probe(10.0), false)
            .unwrap();
        timeline
            .add_probed(PathBuf::from("two.mp4"), probe(10.0), false)
            .unwrap();
        let selected = timeline.audios[1].id;
        timeline.select_audio(selected);
        assert!(timeline.update_selected_audio(2.5, f32::NAN).is_err());
        assert_eq!(timeline.audios[1].gain, 1.0);
        timeline.update_selected_audio(2.5, 0.37).unwrap();
        assert_eq!(timeline.audios[0].start, 0.0);
        assert_eq!(timeline.audios[0].gain, 1.0);
        assert_eq!(timeline.audios[1].start, 2.5);
        assert_eq!(timeline.audios[1].gain, 0.37);
        assert_eq!(timeline.audios[1].align_to_video, None);
    }
    #[test]
    fn transitions_and_trim_keep_linked_audio_on_same_timeline() {
        let mut timeline = Timeline::default();
        timeline
            .add_probed(PathBuf::from("first.mp4"), probe(10.0), false)
            .unwrap();
        timeline
            .add_probed(PathBuf::from("second.mp4"), probe(8.0), false)
            .unwrap();
        timeline
            .set_transition(0, TransitionKind::Dissolve, 0.6)
            .unwrap();
        assert!((timeline.total_length() - 17.4).abs() < 0.001);
        assert!((timeline.audios[1].start - 9.4).abs() < 0.001);
        timeline.set_clip_trim(0, 2.0, 8.0).unwrap();
        assert!((timeline.audios[1].start - 5.4).abs() < 0.001);
        assert_eq!(timeline.audios[0].source_start, 2.0);
        assert_eq!(timeline.audios[0].source_end, 8.0);
    }
    #[test]
    fn split_preserves_source_ranges_and_dirty_state() {
        let mut timeline = Timeline::default();
        timeline
            .add_probed(PathBuf::from("first.mp4"), probe(10.0), false)
            .unwrap();
        timeline.seek(4.0).unwrap();
        timeline.split_selected().unwrap();
        assert_eq!(timeline.clips.len(), 2);
        assert_eq!(timeline.clips[0].end, 4.0);
        assert_eq!(timeline.clips[1].start, 4.0);
        assert_eq!(timeline.audios.len(), 2);
        assert_eq!(timeline.audios[1].start, 4.0);
        assert_eq!(timeline.total_length(), 10.0);
        assert!(timeline.has_unsaved_work());
    }
    #[test]
    fn invalid_trim_does_not_change_cut() {
        let mut timeline = Timeline::default();
        timeline
            .add_probed(PathBuf::from("first.mp4"), probe(10.0), false)
            .unwrap();
        assert!(timeline.set_clip_trim(0, f64::NAN, 8.0).is_err());
        assert!(timeline.set_clip_trim(0, 9.9, 10.0).is_err());
        assert_eq!(timeline.clips[0].start, 0.0);
        assert_eq!(timeline.clips[0].end, 10.0);
    }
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
