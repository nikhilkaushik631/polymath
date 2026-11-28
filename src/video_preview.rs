//! Short, disposable render windows let Video Studio play the actual cut without
//! loading a full-length movie or decoded soundtrack into the 8 GB host's memory.

use crate::media_view::MediaView;
use crate::video_pipeline::{
    AudioTrack, Clip, ExportJob, ExportPhase, ExportRequest, Quality, TextOverlay, TransitionKind,
    TransitionSpec,
};
use egui::TextureHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const WINDOW_SECONDS: f64 = 30.0;
const PREFETCH_SECONDS: f64 = 12.0;
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct PreviewFile {
    dir: PathBuf,
    path: PathBuf,
}

impl PreviewFile {
    fn create(video: bool) -> Result<Self, String> {
        for _ in 0..16 {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("polymath-preview-{}-{id}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => {
                    let path = dir.join(if video { "preview.mp4" } else { "preview.m4a" });
                    return Ok(Self { dir, path });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("Could not prepare video preview: {error}")),
            }
        }
        Err("Could not prepare video preview folder.".into())
    }
}

impl Drop for PreviewFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct PreviewTask {
    job: Option<ExportJob>,
    file: Option<PreviewFile>,
    start: f64,
    end: f64,
}

impl Drop for PreviewTask {
    fn drop(&mut self) {
        let Some(mut job) = self.job.take() else {
            return;
        };
        job.cancel();
        let file = self.file.take();
        // The renderer may still have FFmpeg open. Release its files only after it
        // observes cancellation and exits, including when the app closes the cut.
        let _ = std::thread::Builder::new()
            .name("polymath-preview-cleanup".into())
            .spawn(move || {
                while !job.poll().phase.is_terminal() {
                    std::thread::sleep(Duration::from_millis(80));
                }
                drop(file);
            });
    }
}

struct PreviewSegment {
    media: MediaView,
    file: PreviewFile,
    start: f64,
    end: f64,
    pending_seek: Option<f64>,
}

impl PreviewSegment {
    fn contains(&self, time: f64) -> bool {
        time >= self.start && time < self.end - 0.01
    }

    fn tick(&mut self, ctx: &egui::Context, play: bool) -> Result<(), String> {
        self.media.tick(ctx);
        if let Some(error) = self.media.preview_error() {
            return Err(error.to_owned());
        }
        if self.media.preview_ready() {
            if let Some(target) = self.pending_seek.take() {
                self.media.seek((target - self.start).max(0.0))?;
                if play {
                    self.media.play()?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for PreviewSegment {
    fn drop(&mut self) {
        // `MediaView` owns a decoder and audio output. Stop it before its temp file
        // is removed by `PreviewFile`.
        self.media.pause();
        let _ = &self.file;
    }
}

#[derive(Default)]
pub(crate) struct VideoPreview {
    cut: Option<ExportRequest>,
    revision: u64,
    current: Option<PreviewSegment>,
    next: Option<PreviewSegment>,
    task: Option<PreviewTask>,
    wants_play: bool,
    progress: f32,
    error: Option<String>,
}

impl VideoPreview {
    pub fn state(&self) -> &'static str {
        if self.error.is_some() {
            "error"
        } else if self.wants_play
            && self
                .current
                .as_ref()
                .is_some_and(|segment| segment.media.preview_playing())
        {
            "playing"
        } else if self.wants_play {
            "preparing"
        } else if self.current.is_some() {
            "paused"
        } else {
            "stopped"
        }
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn playing_or_preparing(&self) -> bool {
        self.wants_play
    }

    pub fn texture(&mut self, ctx: &egui::Context) -> Option<TextureHandle> {
        self.current.as_mut()?.media.preview_texture(ctx)
    }

    pub fn stop(&mut self) {
        self.wants_play = false;
        self.task = None;
        self.next = None;
        self.current = None;
        self.cut = None;
        self.progress = 0.0;
        self.error = None;
    }

    pub fn pause(&mut self) {
        self.wants_play = false;
        self.task = None;
        self.next = None;
        if let Some(current) = &mut self.current {
            current.media.pause();
        } else {
            self.progress = 0.0;
        }
    }

    pub fn seek(&mut self, time: f64) {
        if let Some(current) = &mut self.current
            && current.contains(time)
        {
            if current.media.preview_ready() {
                let _ = current.media.seek(time - current.start);
            } else {
                current.pending_seek = Some(time);
            }
            return;
        }
        self.current = None;
        self.next = None;
        self.task = None;
        if self.wants_play && self.cut.is_some() {
            self.error = self.render_at(time).err();
            if self.error.is_some() {
                self.wants_play = false;
            }
        }
    }

    pub fn play(&mut self, cut: ExportRequest, revision: u64, time: f64) -> Result<(), String> {
        if self.revision != revision {
            self.stop();
        }
        self.cut = Some(cut);
        self.revision = revision;
        self.error = None;
        self.wants_play = true;
        if let Some(current) = &mut self.current
            && current.contains(time)
        {
            if current.media.preview_ready() {
                current.media.seek(time - current.start)?;
                current.media.play()?;
            } else {
                current.pending_seek = Some(time);
            }
            return Ok(());
        }
        self.current = None;
        self.next = None;
        self.task = None;
        if let Err(error) = self.render_at(time) {
            self.error = Some(error.clone());
            self.wants_play = false;
            return Err(error);
        }
        Ok(())
    }

    pub fn tick(
        &mut self,
        ctx: &egui::Context,
        visible: bool,
        revision: u64,
        playhead: f64,
        total: f64,
    ) -> Option<f64> {
        if !visible || (self.cut.is_some() && self.revision != revision) {
            self.stop();
            return None;
        }
        if let Some(task) = &mut self.task {
            let status = task.job.as_mut().map(ExportJob::poll);
            if let Some(status) = status {
                self.progress = status.fraction;
                if status.phase == ExportPhase::Done {
                    let mut task = self.task.take()?;
                    let file = task.file.take()?;
                    task.job = None;
                    match MediaView::open(&file.path) {
                        Ok(media) => {
                            let start = task.start;
                            let segment = PreviewSegment {
                                file,
                                media,
                                start,
                                end: task.end,
                                pending_seek: Some(if self.current.is_some() {
                                    start
                                } else {
                                    playhead
                                }),
                            };
                            if self.current.is_some() {
                                self.next = Some(segment);
                            } else {
                                self.current = Some(segment);
                            }
                        }
                        Err(error) => {
                            self.error = Some(error);
                            self.wants_play = false;
                        }
                    }
                } else if status.phase.is_terminal() {
                    self.error = status.error.or_else(|| Some(status.phase.label()));
                    self.wants_play = false;
                    self.task = None;
                } else {
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
            }
        }
        if let Some(next) = &mut self.next {
            if let Err(error) = next.tick(ctx, false) {
                self.error = Some(error);
                self.next = None;
            }
        }
        let (position, segment_end, pending) = {
            let current = self.current.as_mut()?;
            if let Err(error) = current.tick(ctx, self.wants_play) {
                self.error = Some(error);
                self.wants_play = false;
                self.current = None;
                return None;
            }
            (
                (current.start + current.media.preview_position()).min(total),
                current.end,
                current.pending_seek.is_some(),
            )
        };
        if !self.wants_play || pending {
            return None;
        }
        let remaining = segment_end - position;
        if remaining <= PREFETCH_SECONDS
            && self.next.is_none()
            && self.task.is_none()
            && segment_end < total - 0.02
        {
            self.error = self.render_at(segment_end).err();
            if self.error.is_some() {
                self.wants_play = false;
            }
        }
        if remaining <= 0.06
            && self
                .next
                .as_ref()
                .is_some_and(|next| next.media.preview_ready())
        {
            self.current = self.next.take();
            if let Some(current) = &mut self.current {
                current.pending_seek = Some(current.start);
                if let Err(error) = current.tick(ctx, true) {
                    self.error = Some(error);
                    self.wants_play = false;
                }
            }
        } else if position >= total - 0.06 {
            self.wants_play = false;
        }
        if self.wants_play {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        Some(position)
    }

    fn render_at(&mut self, start: f64) -> Result<(), String> {
        let cut = self.cut.as_ref().ok_or("No video cut is open.")?;
        let total = cut_length(cut);
        if start >= total - 0.02 {
            return Ok(());
        }
        let full = cut
            .transitions
            .iter()
            .any(|transition| transition.kind != TransitionKind::Cut);
        let render_start = if full { 0.0 } else { start };
        let mut request = slice_cut(cut, render_start, WINDOW_SECONDS);
        let end = if full {
            total
        } else {
            (start + WINDOW_SECONDS).min(total)
        };
        let file = PreviewFile::create(!request.clips.is_empty())?;
        request.output = file.path.clone();
        request.quality = Quality::Preview;
        let job = ExportJob::spawn(request)?;
        self.progress = 0.0;
        self.task = Some(PreviewTask {
            job: Some(job),
            file: Some(file),
            start: render_start,
            end,
        });
        Ok(())
    }
}

fn cut_length(cut: &ExportRequest) -> f64 {
    if cut.clips.is_empty() {
        cut.audio.iter().fold(0.0_f64, |end, audio| {
            end.max(audio.start + audio.source_end - audio.source_start)
        })
    } else {
        let clips = cut
            .clips
            .iter()
            .map(|clip| clip.end - clip.start)
            .sum::<f64>();
        clips
            - cut
                .transitions
                .iter()
                .map(|transition| transition.overlap())
                .sum::<f64>()
    }
}

fn slice_cut(cut: &ExportRequest, start: f64, window: f64) -> ExportRequest {
    // Crossfades need their neighboring frames before the requested time.
    // Keep the complete cut for those projects so their preview matches export.
    if cut
        .transitions
        .iter()
        .any(|transition| transition.kind != TransitionKind::Cut)
    {
        return cut.clone();
    }
    let end = (start + window).min(cut_length(cut));
    let mut elapsed = 0.0_f64;
    let mut clips = Vec::new();
    for clip in &cut.clips {
        let length = clip.end - clip.start;
        let left = elapsed.max(start);
        let right = (elapsed + length).min(end);
        if right - left >= 0.1 {
            clips.push(Clip {
                path: clip.path.clone(),
                start: clip.start + left - elapsed,
                end: clip.start + right - elapsed,
            });
        }
        elapsed += length;
    }
    let audio = cut
        .audio
        .iter()
        .filter_map(|track| {
            let left = track.start.max(start);
            let right = (track.start + track.source_end - track.source_start).min(end);
            (right - left >= 0.1).then(|| AudioTrack {
                path: track.path.clone(),
                start: left - start,
                source_start: track.source_start + left - track.start,
                source_end: track.source_start + right - track.start,
                gain: track.gain,
                original: track.original,
            })
        })
        .collect();
    let texts = cut
        .texts
        .iter()
        .filter_map(|text| {
            let left = text.start.max(start);
            let right = text.end.min(end);
            (right - left > 0.01).then(|| TextOverlay {
                text: text.text.clone(),
                start: left - start,
                end: right - start,
                placement: text.placement,
                size: text.size,
            })
        })
        .collect();
    ExportRequest {
        transitions: vec![TransitionSpec::default(); clips.len().saturating_sub(1)],
        clips,
        audio,
        texts,
        output: PathBuf::new(),
        quality: Quality::Preview,
        mute_original: cut.mute_original,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video_pipeline::TextPlacement;

    #[test]
    fn preview_window_rebases_video_audio_and_title() {
        let cut = ExportRequest {
            clips: vec![Clip {
                path: "/tmp/source.mp4".into(),
                start: 0.0,
                end: 60.0,
            }],
            audio: vec![AudioTrack {
                path: "/tmp/source.mp4".into(),
                start: 0.0,
                source_start: 0.0,
                source_end: 60.0,
                gain: 1.0,
                original: true,
            }],
            transitions: Vec::new(),
            texts: vec![TextOverlay {
                text: "Title".into(),
                start: 20.0,
                end: 40.0,
                placement: TextPlacement::Center,
                size: 32,
            }],
            mute_original: false,
            output: PathBuf::new(),
            quality: Quality::Preview,
        };
        let window = slice_cut(&cut, 25.0, 30.0);
        assert_eq!((window.clips[0].start, window.clips[0].end), (25.0, 55.0));
        assert_eq!(
            (window.audio[0].source_start, window.audio[0].source_end),
            (25.0, 55.0)
        );
        assert_eq!((window.texts[0].start, window.texts[0].end), (0.0, 15.0));
        assert_eq!(cut_length(&window), 30.0);
    }

    #[test]
    fn transitions_keep_full_cut_for_matching_playback() {
        let cut = ExportRequest {
            clips: vec![
                Clip {
                    path: "/tmp/a.mp4".into(),
                    start: 0.0,
                    end: 2.0,
                },
                Clip {
                    path: "/tmp/b.mp4".into(),
                    start: 0.0,
                    end: 2.0,
                },
            ],
            audio: Vec::new(),
            transitions: vec![TransitionSpec {
                kind: TransitionKind::Dissolve,
                duration: 0.5,
            }],
            texts: Vec::new(),
            mute_original: false,
            output: PathBuf::new(),
            quality: Quality::Preview,
        };
        let window = slice_cut(&cut, 1.0, 1.0);
        assert_eq!(window.clips.len(), 2);
        assert_eq!(window.transitions[0].kind, TransitionKind::Dissolve);
        assert_eq!(cut_length(&window), 3.5);
    }
}
