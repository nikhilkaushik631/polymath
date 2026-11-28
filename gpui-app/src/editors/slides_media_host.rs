//! GPUI playback adapter ported from Slides ui-egui/media.rs.
//! Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
//! Media playback in the UI host: the [`deckcraft_media::Player`] (audio out + clocks), video
//! feeds and their textures, the editor's media control bar, and the engine's `media.*` requests.

use std::collections::{HashMap, HashSet};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, SyncSender},
};

use deckcraft_engine::model::{MediaClip, Presentation, ShapeId, ShapeKind};
use deckcraft_engine::{MediaStatus, Session};
use deckcraft_media::{
    AudioOut, ClipParams, Frame, PlayState, Player, VideoFeed, VoiceSpec, VoiceStatus,
};
use gpui::RenderImage;

/// Who started a voice: the editor's control bar stops when you leave the slide, the slide show
/// manages its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Editor,
    Show,
}

struct Video {
    feed: Option<VideoFeed>,
    frame: Option<Arc<Frame>>,
    tex: Option<Arc<RenderImage>>,
    awaiting_until: std::time::Instant,
}

struct Prepared {
    duration: f64,
    feed: Option<VideoFeed>,
    error: Option<String>,
}
struct Pending {
    rx: Receiver<Prepared>,
    cancelled: Arc<AtomicBool>,
    position: f64,
    paused: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}
type InitJob = Box<dyn FnOnce() + Send>;
/// One retained initializer and eight waiting jobs bound probing/decoder setup across hosts.
fn initialize(job: InitJob) -> Result<(), String> {
    static WORKER: OnceLock<Result<SyncSender<InitJob>, String>> = OnceLock::new();
    let sender = WORKER
        .get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<InitJob>(8);
            std::thread::Builder::new()
                .name("gpui-slides-media-init".into())
                .stack_size(8 * 1024 * 1024)
                .spawn(move || {
                    while let Ok(job) = rx.recv() {
                        job();
                    }
                })
                .map_err(|error| error.to_string())?;
            Ok(tx)
        })
        .as_ref()
        .map_err(Clone::clone)?;
    sender.try_send(job).map_err(|error| match error {
        mpsc::TrySendError::Full(_) => "Media initialization is busy. Try Play again.".into(),
        mpsc::TrySendError::Disconnected(_) => "Media initialization worker stopped.".into(),
    })
}

pub struct MediaHost {
    player: Player,
    owners: HashMap<ShapeId, (Owner, MediaClip)>,
    videos: HashMap<ShapeId, Video>,
    /// Probed durations by media bytes (for media imported without a probe).
    durations: HashMap<ShapeId, f64>,
    bytes: HashMap<ShapeId, deckcraft_media::Bytes>,
    media_keys: HashMap<ShapeId, u64>,
    next_media_key: u64,
    quiet_until: Option<std::time::Instant>,
    pending: HashMap<ShapeId, Pending>,
    parked: HashMap<ShapeId, VoiceStatus>,
    errors: HashMap<ShapeId, String>,
    /// Animated GIF clocks: when each started and, while paused, the time it holds.
    gifs: HashMap<ShapeId, (f64, Option<f64>)>,
}

/// An animated GIF picture on a slide: its box, play time, frame and seconds to the next frame.
pub struct Gif {
    pub id: ShapeId,
    pub rect: deckcraft_engine::geom::Xfrm,
    pub t: f64,
    pub frame: usize,
    pub next: f64,
    pub paused: bool,
}

impl Default for MediaHost {
    fn default() -> Self {
        MediaHost::new(None)
    }
}

fn key(id: ShapeId) -> u64 {
    id.0 as u64
}

impl MediaHost {
    pub fn new(out: Option<Box<dyn AudioOut>>) -> MediaHost {
        MediaHost {
            player: Player::new(out),
            owners: HashMap::new(),
            videos: HashMap::new(),
            durations: HashMap::new(),
            bytes: HashMap::new(),
            media_keys: HashMap::new(),
            next_media_key: 1,
            quiet_until: None,
            pending: HashMap::new(),
            parked: HashMap::new(),
            errors: HashMap::new(),
            gifs: HashMap::new(),
        }
    }

    /// The animated GIF pictures directly on slide `index` at `now`: each plays from when it was
    /// first shown; a paused one holds its time and resumes from it.
    pub fn gifs(
        &mut self,
        doc: &Presentation,
        index: usize,
        now: f64,
        paused: &HashSet<ShapeId>,
    ) -> Vec<Gif> {
        let Some(slide) = doc.slides.get(index) else {
            return vec![];
        };
        let mut out = vec![];
        for sh in &slide.shapes {
            let (ShapeKind::Picture { fill }, Some(rect)) = (&sh.kind, sh.xfrm) else {
                continue;
            };
            let Some(item) = doc
                .media(fill.media)
                .filter(|m| m.data.starts_with(b"GIF8"))
            else {
                continue;
            };
            let p = paused.contains(&sh.id);
            let c = self.gifs.entry(sh.id).or_insert((now, None));
            if p && c.1.is_none() {
                c.1 = Some(now - c.0);
            } else if !p && let Some(held) = c.1.take() {
                c.0 = now - held;
            }
            let t = c.1.unwrap_or(now - c.0);
            if let Some((frame, next)) =
                deckcraft_engine::render::gif_frame(&item.data, &fill.adjust, t)
            {
                out.push(Gif {
                    id: sh.id,
                    rect,
                    t,
                    frame,
                    next,
                    paused: p,
                });
            }
        }
        out
    }

    /// Replace the audio output (the host injects cpal after start-up).
    pub fn set_output(&mut self, out: Option<Box<dyn AudioOut>>) {
        for id in self.ids() {
            self.stop(id);
        }
        self.player = Player::new(out);
        self.quiet_until = None;
    }

    pub fn status(&self, id: ShapeId) -> Option<VoiceStatus> {
        if let Some(pending) = self.pending.get(&id) {
            return Some(VoiceStatus {
                state: if pending.paused {
                    PlayState::Paused
                } else {
                    PlayState::Loading
                },
                position: pending.position,
                duration: self.durations.get(&id).copied().unwrap_or(0.0),
                error: None,
            });
        }
        let mut status = self
            .parked
            .get(&id)
            .cloned()
            .or_else(|| self.player.status(key(id)))?;
        if status.error.is_none() {
            status.error = self.errors.get(&id).cloned();
        }
        Some(status)
    }

    /// Playing or loading (not paused / ended).
    pub fn is_playing(&self, id: ShapeId) -> bool {
        self.status(id)
            .is_some_and(|s| matches!(s.state, PlayState::Playing | PlayState::Loading))
    }

    pub fn owner(&self, id: ShapeId) -> Option<Owner> {
        self.owners.get(&id).map(|o| o.0)
    }

    /// Shapes with a voice (playing, paused or ended).
    pub fn ids(&self) -> Vec<ShapeId> {
        self.owners.keys().copied().collect()
    }

    pub fn any_active(&self) -> bool {
        !self.owners.is_empty()
    }

    /// Start (or resume) shape `id` from `from` seconds.
    pub fn play(
        &mut self,
        doc: &Presentation,
        id: ShapeId,
        clip: &MediaClip,
        from: Option<f64>,
        owner: Owner,
    ) {
        let Some(item) = doc.media(clip.media) else {
            return;
        };
        let bytes = item.data.clone();
        if self
            .bytes
            .get(&id)
            .is_some_and(|old| Arc::ptr_eq(old, &bytes))
        {
            self.owners.insert(id, (owner, clip.clone()));
            if let Some(pending) = self.pending.get_mut(&id) {
                pending.paused = false;
                if let Some(position) = from {
                    pending.position = position.max(0.0);
                }
                return;
            }
            // A failed initialization is retryable; successful voices retain their decoder.
            if self
                .parked
                .get(&id)
                .is_none_or(|status| status.state != PlayState::Ended)
            {
                self.start_ready(id, from);
                return;
            }
        }
        self.stop(id);
        self.bytes.insert(id, bytes.clone());
        self.media_keys.insert(id, self.next_media_key);
        self.next_media_key = self.next_media_key.wrapping_add(1);
        self.owners.insert(id, (owner, clip.clone()));
        self.durations.insert(id, clip.duration_ms as f64 / 1000.0);
        let position = from.unwrap_or(clip.trim_start_ms as f64 / 1000.0).max(0.0);
        let (tx, rx) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let token = cancelled.clone();
        let video = clip.video;
        let known_duration = clip.duration_ms as f64 / 1000.0;
        let result = initialize(Box::new(move || {
            if token.load(Ordering::Acquire) {
                return;
            }
            let mut error = None;
            let duration = if known_duration > 0.0 {
                known_duration
            } else {
                match deckcraft_media::probe(&bytes) {
                    Ok(info) => info.duration(),
                    Err(failure) => {
                        error = Some(failure.to_string());
                        0.0
                    }
                }
            };
            if token.load(Ordering::Acquire) {
                return;
            }
            let feed = if video {
                match VideoFeed::new(bytes) {
                    Ok(feed) => Some(feed),
                    Err(failure) => {
                        error = Some(failure.to_string());
                        None
                    }
                }
            } else {
                None
            };
            // Dropping a replaced request's receiver rejects its stale generation.
            if !token.load(Ordering::Acquire) {
                let _ = tx.send(Prepared {
                    duration,
                    feed,
                    error,
                });
            }
        }));
        match result {
            Ok(()) => {
                self.pending.insert(
                    id,
                    Pending {
                        rx,
                        cancelled,
                        position,
                        paused: false,
                    },
                );
            }
            Err(error) => {
                self.parked.insert(
                    id,
                    VoiceStatus {
                        state: PlayState::Ended,
                        position,
                        duration: known_duration,
                        error: Some(error),
                    },
                );
            }
        }
    }

    fn start_ready(&mut self, id: ShapeId, from: Option<f64>) {
        let Some((_, clip)) = self.owners.get(&id) else {
            return;
        };
        let Some(bytes) = self.bytes.get(&id) else {
            return;
        };
        let held = self.parked.remove(&id).map(|status| status.position);
        let spec = VoiceSpec {
            clip: ClipParams::from_ms(
                clip.trim_start_ms,
                clip.trim_end_ms,
                clip.fade_in_ms,
                clip.fade_out_ms,
                clip.volume,
            ),
            looping: clip.loop_play,
            duration: self.durations.get(&id).copied().unwrap_or(0.0),
            audio: clip.volume > 0.0,
        };
        self.player.play(
            key(id),
            self.media_keys.get(&id).copied().unwrap_or(0),
            bytes,
            spec,
            from.or(held),
        );
    }

    fn poll_initializers(&mut self) {
        let completed: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(id, pending)| match pending.rx.try_recv() {
                Ok(prepared) => Some((*id, Ok(prepared))),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some((*id, Err("Media initialization stopped.".to_string())))
                }
            })
            .collect();
        for (id, result) in completed {
            let Some(pending) = self.pending.remove(&id) else {
                continue;
            };
            match result {
                Ok(prepared) => {
                    self.durations.insert(id, prepared.duration);
                    if prepared.duration <= 0.0
                        && prepared.feed.is_none()
                        && prepared.error.is_some()
                    {
                        self.parked.insert(
                            id,
                            VoiceStatus {
                                state: PlayState::Ended,
                                position: pending.position,
                                duration: 0.0,
                                error: prepared.error,
                            },
                        );
                        continue;
                    }
                    if let Some(error) = prepared.error {
                        self.errors.insert(id, error);
                    }
                    if let Some(mut feed) = prepared.feed {
                        if pending.position > 0.0 {
                            feed.seek(pending.position);
                        }
                        self.videos.insert(
                            id,
                            Video {
                                feed: Some(feed),
                                frame: None,
                                tex: None,
                                awaiting_until: std::time::Instant::now()
                                    + std::time::Duration::from_secs(3),
                            },
                        );
                    }
                    self.parked.insert(
                        id,
                        VoiceStatus {
                            state: PlayState::Paused,
                            position: pending.position,
                            duration: prepared.duration,
                            error: None,
                        },
                    );
                    if !pending.paused {
                        self.start_ready(id, None);
                    }
                }
                Err(error) => {
                    self.parked.insert(
                        id,
                        VoiceStatus {
                            state: PlayState::Ended,
                            position: pending.position,
                            duration: 0.0,
                            error: Some(error),
                        },
                    );
                }
            }
        }
    }

    pub fn pause(&mut self, id: ShapeId) {
        if let Some(pending) = self.pending.get_mut(&id) {
            pending.paused = true;
        }
        self.player.pause(key(id));
    }

    pub fn toggle(&mut self, doc: &Presentation, id: ShapeId, clip: &MediaClip, owner: Owner) {
        if self.is_playing(id) {
            self.pause(id);
        } else {
            self.play(doc, id, clip, None, owner);
        }
    }

    pub fn stop(&mut self, id: ShapeId) {
        self.player.stop(key(id));
        self.owners.remove(&id);
        self.videos.remove(&id);
        self.pending.remove(&id);
        self.parked.remove(&id);
        self.bytes.remove(&id);
        self.media_keys.remove(&id);
        self.durations.remove(&id);
        self.errors.remove(&id);
    }

    pub fn stop_all(&mut self) {
        for id in self.ids() {
            self.stop(id);
        }
        self.reset_gifs();
        self.player.stop_all();
    }

    /// Call only when replacing the document; audio output changes preserve GIF timing.
    pub fn reset_gifs(&mut self) {
        self.gifs.clear();
    }

    pub fn stop_owned(&mut self, owner: Owner) {
        let ids: Vec<ShapeId> = self
            .owners
            .iter()
            .filter(|(_, o)| o.0 == owner)
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.stop(id);
        }
    }

    /// Move to `t` seconds; a shape that isn't playing is cued there, paused.
    pub fn seek(
        &mut self,
        doc: &Presentation,
        id: ShapeId,
        clip: &MediaClip,
        t: f64,
        owner: Owner,
    ) {
        let range = ClipParams::from_ms(
            clip.trim_start_ms,
            clip.trim_end_ms,
            clip.fade_in_ms,
            clip.fade_out_ms,
            clip.volume,
        )
        .range(
            self.durations
                .get(&id)
                .copied()
                .unwrap_or(clip.duration_ms as f64 / 1000.0),
        );
        let t = if t.is_finite() {
            t.max(range.0).min(range.1)
        } else {
            range.0
        };
        if self.status(id).is_none() {
            self.play(doc, id, clip, Some(t), owner);
            self.pause(id);
        }
        if let Some(pending) = self.pending.get_mut(&id) {
            pending.position = t.max(0.0);
        }
        if let Some(parked) = self.parked.get_mut(&id) {
            parked.position = t.max(0.0);
        }
        self.player.seek(key(id), t);
        if let Some(video) = self.videos.get_mut(&id) {
            video.awaiting_until = std::time::Instant::now() + std::time::Duration::from_secs(3);
            if let Some(feed) = video.feed.as_mut() {
                feed.seek(t.max(0.0));
            }
        }
    }

    /// The current video frame of shape `id`, once one has decoded.
    pub fn texture(&self, id: ShapeId) -> Option<&Arc<RenderImage>> {
        self.videos.get(&id).and_then(|v| v.tex.as_ref())
    }

    /// Per frame: run the clocks, upload due video frames, apply loop/rewind, and report state to
    /// the engine. Returns whether anything is playing (the caller keeps repainting).
    pub fn tick(&mut self, now: f64, session: &mut Session) -> bool {
        self.tick_status(now, &mut session.media_status)
    }

    /// Shared editor/show playback clocks, with no dependency on a second engine Session.
    pub fn tick_status(&mut self, now: f64, status: &mut HashMap<ShapeId, MediaStatus>) -> bool {
        self.poll_initializers();
        self.player.tick(now);
        let mut ended = vec![];
        for (id, (_, clip)) in &self.owners {
            if let Some(st) = self.player.status(key(*id))
                && st.state == PlayState::Ended
                && clip.rewind
            {
                ended.push(*id);
            }
        }
        // Rewind after playing: back to the poster.
        for id in ended {
            self.stop(id);
        }
        for (id, v) in &mut self.videos {
            let Some(st) = self
                .parked
                .get(id)
                .cloned()
                .or_else(|| self.player.status(key(*id)))
            else {
                continue;
            };
            let Some(feed) = v.feed.as_mut() else {
                continue;
            };
            let f = feed.frame_at(st.position);
            if let Some(f) = f
                && v.frame.as_ref().is_none_or(|old| !Arc::ptr_eq(old, &f))
            {
                let mut pixels = f.rgba.clone();
                for pixel in pixels.chunks_exact_mut(4) {
                    pixel.swap(0, 2);
                }
                v.tex = image::RgbaImage::from_raw(f.width, f.height, pixels)
                    .map(|pixels| Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])));
                v.frame = Some(f);
            }
        }
        *status = self
            .owners
            .keys()
            .filter_map(|id| {
                self.status(*id).map(|s| {
                    (
                        *id,
                        MediaStatus {
                            state: s.state.name().into(),
                            position_ms: (s.position.max(0.0) * 1000.0).round() as u64,
                            duration_ms: (s.duration.max(0.0) * 1000.0).round() as u64,
                            error: s.error,
                        },
                    )
                })
            })
            .collect();
        let playing = self.owners.keys().any(|id| self.is_playing(*id));
        if playing {
            // The original Player releases its audio device after three idle seconds.
            self.quiet_until =
                Some(std::time::Instant::now() + std::time::Duration::from_millis(3200));
        }
        !self.pending.is_empty()
            || playing
            || self
                .quiet_until
                .is_some_and(|until| std::time::Instant::now() < until)
            || self.videos.values().any(|video| {
                video.feed.is_some() && std::time::Instant::now() < video.awaiting_until
            })
    }

    /// Carry out a `media.*` request from the engine.
    pub fn request(
        &mut self,
        doc: &Presentation,
        action: &str,
        id: ShapeId,
        ms: Option<u64>,
        owner: Owner,
    ) {
        if action == "stop" {
            self.stop(id);
            return;
        }
        if action == "pause" {
            self.pause(id);
            return;
        }
        let Some(clip) = find_clip(doc, id) else {
            return;
        };
        let t = ms.map(|v| v as f64 / 1000.0);
        match action {
            "play" => self.play(doc, id, &clip, t, owner),
            "pause" => self.pause(id),
            "toggle" => self.toggle(doc, id, &clip, owner),
            "stop" => self.stop(id),
            "seek" => self.seek(doc, id, &clip, t.unwrap_or(0.0), owner),
            _ => {}
        }
    }
}

/// The clip of media shape `id` anywhere in the deck.
pub fn find_clip(doc: &Presentation, id: ShapeId) -> Option<MediaClip> {
    fn walk(shapes: &[deckcraft_engine::model::Shape], id: ShapeId) -> Option<MediaClip> {
        shapes.iter().find_map(|s| match &s.kind {
            ShapeKind::Media(m) if s.id == id => Some(m.clone()),
            ShapeKind::Group { children, .. } => walk(children, id),
            _ => None,
        })
    }
    doc.slides.iter().find_map(|s| walk(&s.shapes, id))
}

/// Media shapes directly on slide `index`: (id, box in slide points, clip).
pub fn slide_media(
    doc: &Presentation,
    index: usize,
) -> Vec<(ShapeId, deckcraft_engine::geom::Xfrm, MediaClip)> {
    let Some(s) = doc.slides.get(index) else {
        return vec![];
    };
    s.shapes
        .iter()
        .filter_map(|sh| match (&sh.kind, sh.xfrm) {
            (ShapeKind::Media(m), Some(x)) => Some((sh.id, x, m.clone())),
            _ => None,
        })
        .collect()
}

/// "1:05.25" style time.
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0);
    format!("{:02}:{:05.2}", (s / 60.0) as u32, s % 60.0)
}

impl Drop for MediaHost {
    fn drop(&mut self) {
        self.stop_all();
    }
}

#[cfg(test)]
mod tests {
    use super::{MediaHost, Owner, Pending, Prepared};
    use deckcraft_engine::model::{MediaClip, Presentation, ShapeId};
    use deckcraft_media::{AudioOut, PlayState};
    use std::{
        cell::Cell,
        rc::Rc,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc,
        },
        time::{Duration, Instant},
    };

    struct CountOutput(Rc<Cell<usize>>);
    impl AudioOut for CountOutput {
        fn start(
            &mut self,
            _fill: Box<dyn FnMut(&mut [f32], usize, u32) + Send>,
        ) -> Result<(), String> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn stop(&mut self) {}
    }
    fn fixture() -> (Presentation, MediaClip) {
        let mut doc = Presentation::default();
        // One second of valid mono PCM, allowing a real asynchronous duration probe.
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&16036u32.to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.resize(16044, 0);
        let media = doc.add_media("synthetic.wav", "audio/wav", wav);
        (
            doc,
            MediaClip {
                media,
                ..Default::default()
            },
        )
    }
    fn finish(host: &mut MediaHost) {
        let until = Instant::now() + Duration::from_secs(5);
        while !host.pending.is_empty() && Instant::now() < until {
            host.poll_initializers();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(
            host.pending.is_empty(),
            "bounded initializer did not complete"
        );
    }
    #[test]
    fn pending_seek_and_pause_preserve_intent_without_opening_audio() {
        let (doc, clip) = fixture();
        let id = ShapeId(12);
        let starts = Rc::new(Cell::new(0));
        let mut host = MediaHost::new(Some(Box::new(CountOutput(starts.clone()))));
        host.play(&doc, id, &clip, None, Owner::Editor);
        assert_eq!(host.status(id).unwrap().state, PlayState::Loading);
        host.seek(&doc, id, &clip, 0.4, Owner::Editor);
        host.pause(id);
        finish(&mut host);
        let status = host.status(id).unwrap();
        assert_eq!(status.state, PlayState::Paused);
        assert!((status.position - 0.4).abs() < 0.001);
        assert!((status.duration - 1.0).abs() < 0.01);
        assert_eq!(starts.get(), 0);
        host.play(&doc, id, &clip, None, Owner::Editor);
        assert_eq!(starts.get(), 1);
        assert_eq!(host.status(id).unwrap().state, PlayState::Playing);
    }
    #[test]
    fn resetting_audio_preserves_gif_clocks_until_document_replacement() {
        let mut host = MediaHost::default();
        let id = ShapeId(16);
        host.gifs.insert(id, (3.5, Some(1.25)));
        host.set_output(None);
        assert_eq!(host.gifs.get(&id), Some(&(3.5, Some(1.25))));
        host.reset_gifs();
        assert!(host.gifs.is_empty());
    }

    #[test]
    fn cancelled_initialization_cannot_revive_a_stopped_or_replaced_voice() {
        let (doc, clip) = fixture();
        let id = ShapeId(13);
        let mut host = MediaHost::default();
        host.owners.insert(id, (Owner::Editor, clip.clone()));
        let (tx, rx) = mpsc::channel();
        let token = Arc::new(AtomicBool::new(false));
        host.pending.insert(
            id,
            Pending {
                rx,
                cancelled: token.clone(),
                position: 0.0,
                paused: false,
            },
        );
        host.stop(id);
        assert!(token.load(Ordering::Acquire));
        assert!(
            tx.send(Prepared {
                duration: 77.0,
                feed: None,
                error: None
            })
            .is_err()
        );
        host.play(&doc, id, &clip, Some(0.2), Owner::Show);
        host.pause(id);
        finish(&mut host);
        assert_eq!(host.owner(id), Some(Owner::Show));
        assert!(host.status(id).unwrap().duration < 2.0);
        host.stop_owned(Owner::Editor);
        assert!(host.any_active());
        host.stop_all();
        assert!(!host.any_active());
        assert!(host.status(id).is_none());
    }
}
