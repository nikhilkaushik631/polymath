//! Retained, renderer-independent Reader playback using the existing local codecs.
//! The host calls `poll` every frame while loading/playing and pauses hidden sessions.
use deckcraft_media::{
    Bytes, ClipParams, Frame, MediaInfo, PlayState, Player, VideoFeed, VoiceSpec,
};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
        mpsc::{self, Receiver},
    },
    time::Instant,
};
#[path = "../../src/audio.rs"]
mod audio;
#[path = "../../src/media_queue.rs"]
mod queue;
const MAX_BYTES: u64 = 512 * 1024 * 1024;
const VOICE: u64 = 1;

/// Creates a dormant output; the device opens only on explicit playback.
pub(crate) fn audio_output() -> Box<dyn deckcraft_media::AudioOut> {
    Box::new(audio::CpalOut::default())
}

struct Loaded {
    bytes: Bytes,
    info: MediaInfo,
    feed: Option<VideoFeed>,
}
enum State {
    Loading(Receiver<Result<Loaded, String>>),
    Ready(Loaded),
    Failed(String),
}

pub struct MediaSession {
    pub path: PathBuf,
    state: State,
    player: Player,
    gain: Arc<AtomicU32>,
    speed: f64,
    position: f64,
    clock: Instant,
}

impl MediaSession {
    /// Returns promptly; bounded reading, probing and decoder initialization happen on a worker.
    pub fn open(path: &Path) -> Result<Self, String> {
        let path = path
            .canonicalize()
            .map_err(|e| format!("Could not open media: {e}"))?;
        let meta = path.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > MAX_BYTES {
            return Err("Choose a media file no larger than 512 MiB.".into());
        }
        let (tx, rx) = mpsc::channel();
        let file = path.clone();
        std::thread::Builder::new()
            .name("gpui-media-open".into())
            .spawn(move || {
                let _ = tx.send(load(&file));
            })
            .map_err(|e| e.to_string())?;
        let gain = Arc::new(AtomicU32::new(1.0f32.to_bits()));
        Ok(Self {
            path,
            state: State::Loading(rx),
            player: Player::new(Some(Box::new(audio::CpalOut::with_gain(gain.clone())))),
            gain,
            speed: 1.0,
            position: 0.0,
            clock: Instant::now(),
        })
    }
    pub fn poll(&mut self) {
        if let State::Loading(rx) = &self.state {
            match rx.try_recv() {
                Ok(Ok(loaded)) => self.state = State::Ready(loaded),
                Ok(Err(error)) => self.state = State::Failed(error),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.state = State::Failed("Media reader stopped unexpectedly.".into())
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        self.player.tick(self.clock.elapsed().as_secs_f64());
    }
    pub fn loading(&self) -> bool {
        matches!(self.state, State::Loading(_))
    }
    pub fn error(&self) -> Option<&str> {
        if let State::Failed(error) = &self.state {
            Some(error)
        } else {
            None
        }
    }
    pub fn info(&self) -> Option<&MediaInfo> {
        if let State::Ready(loaded) = &self.state {
            Some(&loaded.info)
        } else {
            None
        }
    }
    pub fn playback_error(&self) -> Option<String> {
        self.player.status(VOICE).and_then(|status| status.error)
    }
    pub fn duration(&self) -> f64 {
        self.info().map_or(0.0, |i| i.duration())
    }
    pub fn position(&self) -> f64 {
        self.player
            .status(VOICE)
            .map_or(self.position, |s| s.position)
    }
    pub fn playing(&self) -> bool {
        self.player
            .status(VOICE)
            .is_some_and(|s| matches!(s.state, PlayState::Playing | PlayState::Loading))
    }
    pub fn ended(&self) -> bool {
        self.player
            .status(VOICE)
            .is_some_and(|s| s.state == PlayState::Ended)
    }
    pub fn play(&mut self) -> Result<(), String> {
        let State::Ready(loaded) = &mut self.state else {
            return Err(self.error().unwrap_or("Media is still opening.").into());
        };
        let first = self.player.status(VOICE).is_none().then_some(self.position);
        self.player.play(
            VOICE,
            VOICE,
            &loaded.bytes,
            VoiceSpec {
                clip: ClipParams::default(),
                looping: false,
                duration: loaded.info.duration(),
                audio: loaded.info.audio.as_ref().is_some_and(|a| a.decodable),
            },
            first,
        );
        self.player.set_speed(VOICE, self.speed);
        Ok(())
    }
    pub fn pause(&mut self) {
        self.player.pause(VOICE);
    }
    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err("Seek time must be finite and nonnegative.".into());
        }
        let State::Ready(loaded) = &mut self.state else {
            return Err("Media is still opening.".into());
        };
        self.position = seconds.min(loaded.info.duration());
        if self.player.status(VOICE).is_some() {
            self.player.seek(VOICE, self.position);
        }
        if let Some(feed) = &mut loaded.feed {
            feed.seek(self.position);
        }
        Ok(())
    }
    pub fn volume(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }
    pub fn set_volume(&mut self, volume: f32) -> Result<(), String> {
        if !volume.is_finite() {
            return Err("Volume must be finite.".into());
        }
        self.gain
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        Ok(())
    }
    pub fn speed(&self) -> f64 {
        self.speed
    }
    pub fn set_speed(&mut self, speed: f64) -> Result<(), String> {
        if !speed.is_finite() || !(0.25..=4.0).contains(&speed) {
            return Err("Speed must be between 0.25× and 4×.".into());
        }
        self.speed = speed;
        self.player.set_speed(VOICE, speed);
        Ok(())
    }
    /// Shared RGBA frame. Upload only when `time` changes; keep the preceding frame otherwise.
    pub fn frame(&mut self) -> Option<Arc<Frame>> {
        let position = self.position();
        if let State::Ready(loaded) = &mut self.state {
            loaded.feed.as_mut()?.frame_at(position)
        } else {
            None
        }
    }
}
impl Drop for MediaSession {
    fn drop(&mut self) {
        self.player.stop_all();
    }
}

fn load(path: &Path) -> Result<Loaded, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Media exceeds the 512 MiB playback limit.".into());
    }
    let bytes = Arc::new(bytes);
    let info = deckcraft_media::probe(&bytes).map_err(|e| e.to_string())?;
    if !info.playable() {
        return Err("This media codec is not supported.".into());
    }
    if info
        .video
        .as_ref()
        .is_some_and(|v| u64::from(v.width) * u64::from(v.height) > 8_294_400)
    {
        return Err("Video exceeds the 4K preview pixel budget.".into());
    }
    let feed = if info.video.as_ref().is_some_and(|v| v.decodable) {
        Some(VideoFeed::new(bytes.clone()).map_err(|e| e.to_string())?)
    } else {
        None
    };
    if let Some(feed) = &feed {
        let (width, height) = feed.size();
        if u64::from(width) * u64::from(height) > 8_294_400 {
            return Err("Video exceeds the 4K preview pixel budget.".into());
        }
    }
    Ok(Loaded { bytes, info, feed })
}

pub fn timestamp(seconds: f64) -> String {
    let seconds = if seconds.is_finite() {
        seconds.max(0.0) as u64
    } else {
        0
    };
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_media_fails_without_playback() {
        let path =
            std::env::temp_dir().join(format!("gpui-invalid-media-{}.wav", std::process::id()));
        std::fs::write(&path, b"invalid").unwrap();
        assert!(load(&path).is_err());
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn local_wav_probe_preserves_source_and_duration() {
        let path =
            std::env::temp_dir().join(format!("gpui-valid-media-{}.wav", std::process::id()));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&1636u32.to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&8000u32.to_le_bytes());
        bytes.extend_from_slice(&16000u32.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&1600u32.to_le_bytes());
        bytes.resize(1644, 0);
        std::fs::write(&path, &bytes).unwrap();
        let loaded = load(&path).unwrap();
        assert!((loaded.info.duration() - 0.1).abs() < 0.001);
        assert!(
            loaded
                .info
                .audio
                .as_ref()
                .is_some_and(|audio| audio.decodable)
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn timestamps_are_finite_and_nonnegative() {
        assert_eq!(timestamp(65.9), "1:05");
        assert_eq!(timestamp(f64::NAN), "0:00");
        assert_eq!(timestamp(-1.0), "0:00");
    }
}

use crate::{
    components::{self, ButtonVariant},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{
    Context, ObjectFit, Render, RenderImage, Window, canvas, div, prelude::*, uniform_list,
};

/// Mount as an entity in Reader. Call set_active(false) on workspace/tab departure.
pub struct MediaView {
    pub session: MediaSession,
    dark: bool,
    notice: Option<String>,
    image: Option<Arc<RenderImage>>,
    frame_time: Option<f64>,
    active: bool,
    queue: Option<queue::Queue>,
    queue_open: bool,
    speed_menu: bool,
    fullscreen: bool,
    fullscreen_activity: std::time::Instant,
    fullscreen_controls_visible: bool,
    fullscreen_controls_hovered: bool,
    auto_play: bool,
    end_handled: bool,
    zoom: f32,
    pan: gpui::Point<gpui::Pixels>,
    drag_point: Option<gpui::Point<gpui::Pixels>>,
    dragged: bool,
    panel_size: std::rc::Rc<std::cell::Cell<Option<gpui::Size<gpui::Pixels>>>>,
    stage_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    seek_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    volume_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
}
impl MediaView {
    pub fn new(path: &Path, dark: bool, cx: &mut Context<Self>) -> Result<Self, String> {
        let session = MediaSession::open(path)?;
        Ok(Self::from_session(session, dark, cx))
    }
    pub fn from_session(session: MediaSession, dark: bool, cx: &mut Context<Self>) -> Self {
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(33)).await;
                if this
                    .update(cx, |this, cx| {
                        let was_loading = this.session.loading();
                        let was_playing = this.session.playing();
                        this.session.poll();
                        let mut queue_changed = false;
                        if let Some(queue) = &mut this.queue {
                            let previous = (queue.ready, queue.items.len());
                            queue.poll(&this.session.path);
                            queue_changed = previous != (queue.ready, queue.items.len());
                        }
                        if this.auto_play && !this.session.loading() {
                            this.auto_play = false;
                            this.notice = this.session.play().err();
                        }
                        if this.session.ended() && !this.end_handled {
                            this.end_handled = true;
                            if let Some(path) = this
                                .queue
                                .as_ref()
                                .and_then(|q| q.adjacent(&this.session.path, 1))
                                .map(Path::to_path_buf)
                            {
                                this.select(path, true);
                            }
                        }
                        let mut changed = queue_changed
                            || was_loading != this.session.loading()
                            || was_playing
                            || this.session.playing();
                        if this.fullscreen
                            && this.fullscreen_controls_visible
                            && !this.fullscreen_controls_hovered
                            && !this.speed_menu
                            && this.session.info().is_some_and(|info| info.video.is_some())
                            && this.fullscreen_activity.elapsed()
                                >= std::time::Duration::from_secs(2)
                        {
                            this.fullscreen_controls_visible = false;
                            changed = true;
                        }
                        if this.active {
                            if let Some(frame) = this.session.frame() {
                                if this.frame_time != Some(frame.time) {
                                    if let Some(mut bgra) = image::RgbaImage::from_raw(
                                        frame.width,
                                        frame.height,
                                        frame.rgba.clone(),
                                    ) {
                                        for pixel in bgra.pixels_mut() {
                                            pixel.0.swap(0, 2);
                                        }
                                        this.image = Some(Arc::new(RenderImage::new(vec![
                                            image::Frame::new(bgra),
                                        ])));
                                        this.frame_time = Some(frame.time);
                                        changed = true;
                                    }
                                }
                            }
                            if changed {
                                cx.notify();
                            }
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
            session,
            dark,
            notice: None,
            image: None,
            frame_time: None,
            active: true,
            queue: None,
            queue_open: false,
            speed_menu: false,
            fullscreen: false,
            fullscreen_activity: std::time::Instant::now(),
            fullscreen_controls_visible: true,
            fullscreen_controls_hovered: false,
            auto_play: false,
            end_handled: false,
            zoom: 1.0,
            pan: Default::default(),
            drag_point: None,
            dragged: false,
            panel_size: Default::default(),
            stage_bounds: Default::default(),
            seek_bounds: Default::default(),
            volume_bounds: Default::default(),
        }
    }
    pub fn pause(&mut self, cx: &mut Context<Self>) {
        if self.session.playing() || self.auto_play {
            self.auto_play = false;
            self.session.pause();
            cx.notify();
        }
    }
    pub fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.active == active {
            return;
        }
        self.active = active;
        if !active {
            self.session.pause();
        }
        cx.notify();
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            cx.notify();
        }
    }
}
impl MediaView {
    fn select(&mut self, path: PathBuf, play: bool) {
        match MediaSession::open(&path) {
            Ok(session) => {
                self.session = session;
                self.auto_play = play;
                self.end_handled = false;
                self.image = None;
                self.frame_time = None;
                self.zoom = 1.0;
                self.pan = Default::default();
                self.notice = None;
            }
            Err(e) => self.notice = Some(e),
        }
    }
    fn adjacent(&mut self, direction: i8, cx: &mut Context<Self>) {
        if let Some(path) = self
            .queue
            .as_ref()
            .and_then(|q| q.adjacent(&self.session.path, direction))
            .map(Path::to_path_buf)
        {
            self.select(path, true);
        }
        cx.notify();
    }
    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.session.playing() {
            self.session.pause();
        } else {
            self.notice = self.session.play().err();
            self.end_handled = false;
        }
        cx.notify();
    }
    fn clamp_pan(&mut self) {
        if let (Some(bounds), Some(image)) = (self.stage_bounds.get(), self.image.as_ref()) {
            let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
            let display = gpui::size(
                fitted.size.width * self.zoom,
                fitted.size.height * self.zoom,
            );
            let x = ((display.width - bounds.size.width) * 0.5).max(gpui::px(0.0));
            let y = ((display.height - bounds.size.height) * 0.5).max(gpui::px(0.0));
            self.pan.x = self.pan.x.clamp(-x, x);
            self.pan.y = self.pan.y.clamp(-y, y);
        }
    }
    pub fn seek_by(&mut self, seconds: f64, cx: &mut Context<Self>) {
        self.notice = self
            .session
            .seek((self.session.position() + seconds).max(0.0))
            .err();
        cx.notify();
    }
    fn scrub(&mut self, x: gpui::Pixels, volume: bool, cx: &mut Context<Self>) {
        let bounds = if volume {
            self.volume_bounds.get()
        } else {
            self.seek_bounds.get()
        };
        if let Some(bounds) = bounds {
            if bounds.size.width > gpui::px(0.0) {
                let ratio = ((x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
                self.notice = if volume {
                    self.session.set_volume(ratio).err()
                } else {
                    self.session
                        .seek(f64::from(ratio) * self.session.duration())
                        .err()
                };
                cx.notify();
            }
        }
    }
    fn choose_queue(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Use media folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picker.await {
                if let Some(folder) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| {
                        let filename = this.session.path.file_name().unwrap_or_default();
                        this.queue = Some(queue::Queue::new(&folder.join(filename)));
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
}
impl Render for MediaView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fullscreen = window.is_fullscreen();
        if self.fullscreen != fullscreen {
            self.fullscreen = fullscreen;
            self.fullscreen_activity = std::time::Instant::now();
            self.fullscreen_controls_visible = true;
            self.fullscreen_controls_hovered = false;
        }
        let dark = self.dark || fullscreen;
        let mut p = Palette::new(dark, WorkspaceAccent::Reader);
        p.canvas = gpui::rgb(if dark { 0x16181b } else { 0xfafafa }).into();
        p.ink = gpui::rgb(if dark { 0xf1f5f7 } else { 0x191b1e }).into();
        p.muted = gpui::rgb(if dark { 0xb2bfc6 } else { 0x666c73 }).into();
        p.accent = gpui::rgb(if dark { 0x89c7e1 } else { 0x246584 }).into();
        let orange: gpui::Hsla = gpui::rgb(0xeb6548).into();
        let playing = self.session.playing();
        let video = self.session.info().map_or_else(
            || {
                self.session
                    .path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| {
                        matches!(
                            e.to_ascii_lowercase().as_str(),
                            "mp4" | "mov" | "m4v" | "mkv" | "webm"
                        )
                    })
            },
            |i| i.video.is_some(),
        );
        // Measure the mounted panel, including any Reader toolbars above it.
        // Whole-window estimates made the video transport fall below the viewport.
        let available = self.panel_size.get().unwrap_or_else(|| {
            gpui::size(
                window.viewport_size().width,
                window.viewport_size().height - scaled(170.0),
            )
        });
        let viewport_w = f32::from(available.width) / 1.25;
        let viewport_h = f32::from(available.height) / 1.25;
        let panel_size = self.panel_size.clone();
        let entity_id = cx.entity_id();
        let measure_panel = canvas(
            move |bounds, _, cx| {
                if panel_size.get() != Some(bounds.size) {
                    panel_size.set(Some(bounds.size));
                    cx.notify(entity_id);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full();
        let can_queue = viewport_w > 740.0;
        let queue_width = if self.queue_open && can_queue {
            292.0
        } else {
            0.0
        };
        let aspect = self
            .session
            .info()
            .and_then(|i| i.video.as_ref())
            .filter(|v| v.height > 0)
            .map_or(16.0 / 9.0, |v| v.width as f32 / v.height as f32);
        let control_height = if video { 182.0 } else { 277.0 }
            + if self.zoom > 1.0 { 46.0 } else { 0.0 }
            + if viewport_w < 460.0 { 34.0 } else { 0.0 };
        let budget = (viewport_h - control_height).max(100.0);
        let mut width = (viewport_w - 44.0 - queue_width).max(280.0).min(if video {
            budget * aspect
        } else {
            1060.0
        });
        let mut height = if video {
            (width / aspect).min(budget)
        } else {
            300.0f32.min(budget)
        };
        if fullscreen {
            width = viewport_w;
            height = viewport_h;
        }
        let filename = self
            .session
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let item = self
            .queue
            .as_ref()
            .and_then(|q| q.current(&self.session.path));
        let title = item.map_or_else(
            || {
                self.session
                    .path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            },
            |i| i.title.clone(),
        );
        let credit = item.map_or(String::new(), |i| {
            [
                i.artist.clone().unwrap_or_default(),
                i.album.clone().unwrap_or_default(),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
        });
        let codec = self.session.info().map_or(String::new(), |i| {
            i.audio
                .as_ref()
                .map_or(i.container.to_owned(), |a| a.codec.clone())
        });
        let mut central = components::column()
            .items_center()
            .gap(scaled(0.0))
            .flex_1()
            .min_w_0();
        let mut stage_column = components::column()
            .w(scaled(width))
            .max_w_full()
            .gap(scaled(0.0));
        if !video {
            stage_column = stage_column.child(
                div()
                    .h(scaled(57.0))
                    .child(
                        div()
                            .text_size(scaled(11.0))
                            .text_color(p.accent)
                            .child("NOW PLAYING"),
                    )
                    .child(
                        div()
                            .text_size(scaled(25.0))
                            .text_color(p.ink)
                            .child(filename.clone()),
                    ),
            );
        }
        let mut stage = div()
            .id("media-stage")
            .relative()
            .w_full()
            .h(scaled(height))
            .flex_shrink_0()
            .rounded(scaled(14.0))
            .overflow_hidden()
            .bg(gpui::rgb(0x0f1c25))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.dragged {
                    this.toggle(cx);
                }
                this.dragged = false;
            }))
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(gpui::MouseButton::Left) && this.zoom > 1.0 {
                    if let Some(previous) = this.drag_point {
                        let delta = event.position - previous;
                        this.pan = this.pan + delta;
                        this.clamp_pan();
                        this.dragged = true;
                        cx.notify();
                    }
                    this.drag_point = Some(event.position);
                }
            }))
            .on_scroll_wheel(cx.listener(|this, event: &gpui::ScrollWheelEvent, _, cx| {
                if event.modifiers.control {
                    if let Some(bounds) = this.stage_bounds.get() {
                        let delta = f32::from(event.delta.pixel_delta(scaled(16.0)).y);
                        let next = (this.zoom * (-delta * 0.004).exp()).clamp(1.0, 5.0);
                        let factor = next / this.zoom;
                        let anchor = event.position - bounds.center();
                        this.pan = anchor - (anchor - this.pan) * factor;
                        this.zoom = next;
                        this.clamp_pan();
                        if next == 1.0 {
                            this.pan = Default::default();
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }
                }
            }))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, window, _| {
                    this.drag_point = Some(event.position);
                    this.dragged = false;
                    if event.click_count == 2 {
                        this.dragged = true;
                        window.toggle_fullscreen();
                    }
                }),
            );
        if self.session.loading() {
            stage = stage.child(div().text_color(p.muted).child("Opening local media…"));
        } else if let Some(error) = self.session.error() {
            stage = stage.child(
                div()
                    .p(scaled(24.0))
                    .text_color(p.danger)
                    .child(error.to_owned()),
            );
        } else if video {
            if let Some(image) = self.image.clone() {
                let stage_bounds = self.stage_bounds.clone();
                let zoom = self.zoom;
                let pan = self.pan;
                stage = stage.child(
                    canvas(
                        move |bounds, _, _| {
                            stage_bounds.set(Some(bounds));
                        },
                        move |bounds, (), window, _| {
                            let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                            let display =
                                gpui::size(fitted.size.width * zoom, fitted.size.height * zoom);
                            let limit = gpui::point(
                                ((display.width - bounds.size.width) * 0.5).max(gpui::px(0.0)),
                                ((display.height - bounds.size.height) * 0.5).max(gpui::px(0.0)),
                            );
                            let pan = gpui::point(
                                pan.x.clamp(-limit.x, limit.x),
                                pan.y.clamp(-limit.y, limit.y),
                            );
                            let fitted = gpui::Bounds::new(
                                bounds.center() + pan
                                    - gpui::point(display.width * 0.5, display.height * 0.5),
                                display,
                            );
                            let _ = window.paint_image(fitted, Default::default(), image, 0, false);
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                );
            }
            if !playing {
                stage = stage.child(
                    div()
                        .size(scaled(76.0))
                        .rounded_full()
                        .bg(gpui::rgba(0x0c171ede))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(transport_icon(0, gpui::rgb(0xffffff).into())),
                );
            }
        } else {
            let art_size = (height - 95.0 - 28.0).clamp(24.0, 244.0);
            let art = div()
                .relative()
                .size(scaled(art_size))
                .rounded(scaled(14.0))
                .bg(gpui::rgb(0x195b76))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .relative()
                        .size(scaled(art_size * 0.78))
                        .rounded_full()
                        .bg(gpui::rgb(0x0b2534))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .absolute()
                                .size(scaled(art_size * 0.70))
                                .rounded_full()
                                .border_1()
                                .border_color(gpui::rgb(0x4c899e)),
                        )
                        .child(
                            div()
                                .absolute()
                                .size(scaled(art_size * 0.62))
                                .rounded_full()
                                .border_1()
                                .border_color(gpui::rgb(0x4c899e)),
                        )
                        .child(
                            div()
                                .absolute()
                                .size(scaled(art_size * 0.54))
                                .rounded_full()
                                .border_1()
                                .border_color(gpui::rgb(0x4c899e)),
                        )
                        .child(
                            div()
                                .size(scaled(art_size * 0.21))
                                .rounded_full()
                                .bg(orange)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(scaled(art_size * 0.044))
                                        .rounded_full()
                                        .bg(gpui::rgb(0x122833)),
                                ),
                        ),
                );
            stage = stage
                .child(art)
                .child(
                    div()
                        .mt(scaled(12.0))
                        .text_size(scaled(11.0))
                        .text_color(gpui::rgb(0x8acdde))
                        .child("LOCAL MUSIC"),
                )
                .child(
                    div()
                        .mt(scaled(3.0))
                        .text_size(scaled(24.0))
                        .text_color(gpui::rgb(0xffffff))
                        .child(title.clone()),
                )
                .when(!credit.is_empty(), |stage| {
                    stage.child(
                        div()
                            .text_size(scaled(13.0))
                            .text_color(gpui::rgb(0xb5ccd6))
                            .child(credit),
                    )
                })
                .child(
                    div()
                        .text_size(scaled(12.0))
                        .text_color(gpui::rgb(0x8badbc))
                        .child(format!(
                            "{codec}  ·  {}",
                            clock_label(self.session.duration())
                        )),
                );
        }
        let seek_bounds = self.seek_bounds.clone();
        let ratio = if self.session.duration() > 0.0 {
            (self.session.position() / self.session.duration()).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let seek = div()
            .id("media-seek")
            .flex_shrink_0()
            .mt(scaled(if video { 3.0 } else { 17.0 }))
            .h(scaled(if video { 18.0 } else { 30.0 }))
            .w_full()
            .cursor_pointer()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.scrub(event.position.x, false, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(gpui::MouseButton::Left) {
                    this.scrub(event.position.x, false, cx);
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| seek_bounds.set(Some(bounds)),
                    move |bounds, (), window, _| {
                        let track = gpui::Bounds::new(
                            gpui::point(bounds.origin.x, bounds.center().y - scaled(2.5)),
                            gpui::size(bounds.size.width, scaled(5.0)),
                        );
                        window.paint_quad(gpui::fill(
                            track,
                            gpui::rgb(if p.dark { 0x44535c } else { 0xc4d1d8 }),
                        ));
                        let progress = gpui::Bounds::new(
                            track.origin,
                            gpui::size(track.size.width * ratio, track.size.height),
                        );
                        window.paint_quad(gpui::fill(progress, orange));
                        let dot = gpui::Bounds::new(
                            gpui::point(
                                track.origin.x + track.size.width * ratio - scaled(5.0),
                                bounds.center().y - scaled(5.0),
                            ),
                            gpui::size(scaled(10.0), scaled(10.0)),
                        );
                        let mut quad = gpui::fill(dot, orange);
                        quad.corner_radii = gpui::Corners::all(scaled(5.0));
                        window.paint_quad(quad);
                    },
                )
                .size_full(),
            );
        let icon_button = |id: &'static str, kind: u8| {
            components::button(id, "", p, ButtonVariant::Ghost)
                .px(scaled(0.0))
                .w(scaled(34.0))
                .border_0()
                .focus(move |style| style.border_2().border_color(p.accent))
                .child(transport_icon(kind, p.ink))
        };
        let transport = components::row()
            .flex_shrink_0()
            .justify_center()
            .w_full()
            .gap(scaled(16.0))
            .mt(scaled(8.0))
            .child(
                icon_button("media-prev", 2)
                    .on_click(cx.listener(|this, _, _, cx| this.adjacent(-1, cx))),
            )
            .child(
                components::button("media-back", "30", p, ButtonVariant::Ghost)
                    .size(scaled(24.0))
                    .p(scaled(0.0))
                    .rounded_full()
                    .border_1()
                    .border_color(p.ink)
                    .text_size(scaled(8.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.notice = this
                            .session
                            .seek((this.session.position() - 30.0).max(0.0))
                            .err();
                        cx.notify();
                    })),
            )
            .child(
                components::button(
                    "media-play",
                    "",
                    Palette {
                        accent: orange,
                        accent_ink: p.ink,
                        ..p
                    },
                    ButtonVariant::Primary,
                )
                .size(scaled(40.0))
                .p(scaled(0.0))
                .rounded_full()
                .child(transport_icon(
                    if playing { 1 } else { 0 },
                    if p.dark {
                        gpui::rgb(0x101b22).into()
                    } else {
                        gpui::rgb(0xffffff).into()
                    },
                ))
                .on_click(cx.listener(|this, _, _, cx| this.toggle(cx))),
            )
            .child(
                components::button("media-forward", "30", p, ButtonVariant::Ghost)
                    .size(scaled(24.0))
                    .p(scaled(0.0))
                    .rounded_full()
                    .border_1()
                    .border_color(p.ink)
                    .text_size(scaled(8.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.notice = this.session.seek(this.session.position() + 30.0).err();
                        cx.notify();
                    })),
            )
            .child(
                icon_button("media-next", 3)
                    .on_click(cx.listener(|this, _, _, cx| this.adjacent(1, cx))),
            );
        let volume_bounds = self.volume_bounds.clone();
        let volume = self.session.volume();
        let volume_slider = div()
            .id("media-volume-slider")
            .w(scaled(100.0))
            .h(scaled(20.0))
            .cursor_pointer()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.scrub(event.position.x, true, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(gpui::MouseButton::Left) {
                    this.scrub(event.position.x, true, cx);
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| volume_bounds.set(Some(bounds)),
                    move |bounds, (), window, _| {
                        let track = gpui::Bounds::new(
                            gpui::point(bounds.origin.x, bounds.center().y - scaled(3.0)),
                            gpui::size(bounds.size.width, scaled(6.0)),
                        );
                        window.paint_quad(gpui::fill(track, p.line));
                        let thumb = gpui::Bounds::new(
                            gpui::point(
                                bounds.origin.x + bounds.size.width * volume - scaled(4.0),
                                bounds.center().y - scaled(7.0),
                            ),
                            gpui::size(scaled(8.0), scaled(14.0)),
                        );
                        window.paint_quad(gpui::fill(thumb, p.muted));
                    },
                )
                .size_full(),
            );
        let bottom = components::row()
            .flex_shrink_0()
            .justify_between()
            .w_full()
            .mt(scaled(10.0))
            .flex_wrap()
            .child(
                div()
                    .font_family("monospace")
                    .text_size(scaled(12.0))
                    .text_color(p.muted)
                    .child(format!(
                        "{}  /  {}",
                        clock_label(self.session.position()),
                        clock_label(self.session.duration())
                    )),
            )
            .child(
                components::row()
                    .child(
                        components::button("media-fullscreen", "⛶", p, ButtonVariant::Ghost)
                            .on_click(|_, window, _| window.toggle_fullscreen()),
                    )
                    .child(
                        div()
                            .id("media-speed-picker")
                            .relative()
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation()
                            })
                            .child(
                                components::button(
                                    "media-speed",
                                    format!("{}×  ▾", self.session.speed()),
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .rounded(scaled(2.0))
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.speed_menu = !this.speed_menu;
                                        cx.notify();
                                    },
                                )),
                            )
                            .when(self.speed_menu, |picker| {
                                picker.child(
                                    components::column()
                                        .absolute()
                                        .bottom(scaled(38.0))
                                        .left_0()
                                        .w(scaled(98.0))
                                        .gap(scaled(2.0))
                                        .p(scaled(4.0))
                                        .bg(p.surface)
                                        .border_1()
                                        .border_color(p.line)
                                        .rounded(scaled(6.0))
                                        .children(
                                            [0.5_f64, 0.75, 1.0, 1.25, 1.5, 2.0]
                                                .into_iter()
                                                .enumerate()
                                                .map(|(index, speed)| {
                                                    components::button(
                                                        ("media-speed-option", index),
                                                        format!("{speed}×"),
                                                        p,
                                                        if self.session.speed() == speed {
                                                            ButtonVariant::Secondary
                                                        } else {
                                                            ButtonVariant::Ghost
                                                        },
                                                    )
                                                    .w_full()
                                                    .h(scaled(28.0))
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.notice =
                                                            this.session.set_speed(speed).err();
                                                        this.speed_menu = false;
                                                        cx.notify();
                                                    }))
                                                }),
                                        ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(scaled(10.0))
                            .text_color(p.muted)
                            .child("VOL"),
                    )
                    .child(volume_slider)
                    .child(
                        div()
                            .text_size(scaled(11.0))
                            .text_color(p.muted)
                            .child(format!("{:.0}%", volume * 100.0)),
                    ),
            );
        if fullscreen {
            let controls = components::column()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .px(scaled(18.0))
                .py(scaled(8.0))
                .gap(scaled(0.0))
                .bg(gpui::rgba(0x000000dc))
                .child(seek)
                .child(transport)
                .child(bottom);
            return div()
                .id("media-fullscreen-panel")
                .relative()
                .size_full()
                .overflow_hidden()
                .bg(gpui::rgb(0x000000))
                .text_color(p.ink)
                .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                    this.fullscreen_activity = std::time::Instant::now();
                    this.fullscreen_controls_hovered = this
                        .stage_bounds
                        .get()
                        .is_some_and(|bounds| event.position.y >= bounds.bottom() - scaled(145.0));
                    if !this.fullscreen_controls_visible {
                        this.fullscreen_controls_visible = true;
                        cx.notify();
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.fullscreen_activity = std::time::Instant::now();
                        if this.speed_menu {
                            this.speed_menu = false;
                            cx.notify();
                        }
                    }),
                )
                .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        window.toggle_fullscreen();
                        cx.stop_propagation();
                    }
                }))
                .child(measure_panel)
                .child(
                    stage
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(scaled(0.0))
                        .when(video, |stage| stage.bg(gpui::rgb(0x000000))),
                )
                .when(
                    !video || self.fullscreen_controls_visible || self.speed_menu,
                    |panel| panel.child(controls),
                )
                .into_any_element();
        }
        stage_column = stage_column
            .child(stage)
            .child(seek)
            .child(transport)
            .child(bottom);
        if let Some(error) = self
            .session
            .playback_error()
            .or_else(|| self.notice.clone())
        {
            stage_column = stage_column.child(div().text_color(p.danger).child(error));
        }
        central = central.child(stage_column);
        let mut body = components::row()
            .items_start()
            .gap(scaled(16.0))
            .flex_1()
            .min_h_0()
            .when(!can_queue, |row| row.flex_col().flex_shrink_0())
            .child(central);
        if self.queue_open {
            let mut queue_panel = components::column()
                .when(can_queue, |panel| panel.w(scaled(292.0)).h_full())
                .when(!can_queue, |panel| {
                    panel.w_full().h(scaled(360.0)).flex_shrink_0()
                })
                .p(scaled(16.0))
                .bg(gpui::rgb(if p.dark { 0x1f2125 } else { 0xf2f4f6 }))
                .child(
                    div()
                        .text_size(scaled(11.0))
                        .text_color(p.accent)
                        .child("UP NEXT"),
                );
            if let Some(queue) = &self.queue {
                queue_panel = queue_panel
                    .child(queue.folder.clone())
                    .child(format!("{} tracks", queue.items.len()))
                    .child(
                        components::row().child("SORT BY").children(
                            [queue::Sort::Name, queue::Sort::Artist, queue::Sort::Album]
                                .into_iter()
                                .enumerate()
                                .map(|(i, sort)| {
                                    components::button(
                                        ("media-sort", i),
                                        sort.label(),
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(queue) = &mut this.queue {
                                                queue.set_sort(sort);
                                            }
                                            cx.notify();
                                        },
                                    ))
                                }),
                        ),
                    );
                queue_panel = queue_panel.child(
                    uniform_list(
                        "media-queue-list",
                        queue.items.len(),
                        cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                            range
                                .filter_map(|index| {
                                    let item = this.queue.as_ref()?.items.get(index)?;
                                    let path = item.path.clone();
                                    let selected = item.path == this.session.path;
                                    Some(
                                        components::button(
                                            ("media-queue", index),
                                            "",
                                            p,
                                            if selected {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                        )
                                        .h(scaled(48.0))
                                        .w_full()
                                        .justify_start()
                                        .child(
                                            components::column()
                                                .gap(scaled(2.0))
                                                .child(item.title.clone())
                                                .child(
                                                    div()
                                                        .text_size(scaled(10.5))
                                                        .text_color(p.muted)
                                                        .child(
                                                            item.artist.clone().unwrap_or_else(
                                                                || item.name.clone(),
                                                            ),
                                                        ),
                                                ),
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.select(path.clone(), true);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                })
                                .collect::<Vec<_>>()
                        }),
                    )
                    .flex_1()
                    .min_h_0()
                    .w_full(),
                );
            }
            queue_panel = queue_panel.child(
                components::button(
                    "media-choose-folder",
                    "Choose folder…",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| this.choose_queue(cx))),
            );
            body = body.child(queue_panel);
        }
        components::column()
            .id("media-panel")
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.speed_menu {
                        this.speed_menu = false;
                        cx.notify();
                    }
                }),
            )
            .relative()
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .child(measure_panel)
            .px(scaled(if video { 18.0 } else { 22.0 }))
            .py(scaled(if video { 8.0 } else { 14.0 }))
            .bg(p.canvas)
            .text_color(p.ink)
            .gap(scaled(12.0))
            .child(
                components::row()
                    .justify_between()
                    .child(
                        div()
                            .text_size(scaled(11.0))
                            .text_color(p.accent)
                            .child(if video {
                                "VIDEO / LOCAL FOLDER"
                            } else {
                                "MUSIC / LOCAL FOLDER"
                            }),
                    )
                    .child(
                        components::button("media-queue-toggle", "", p, ButtonVariant::Ghost)
                            .child(components::icon(
                                if self.queue_open {
                                    "chevron-right"
                                } else {
                                    "chevron-left"
                                },
                                p.ink,
                                18.0,
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.queue_open = !this.queue_open;
                                cx.notify();
                            })),
                    ),
            )
            .when(self.zoom > 1.0, |view| {
                view.child(
                    components::button("media-fit", "Fit video to window", p, ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.zoom = 1.0;
                            this.pan = Default::default();
                            cx.notify();
                        })),
                )
            })
            .child(body)
            .into_any_element()
    }
}
fn clock_label(seconds: f64) -> String {
    let total = if seconds.is_finite() {
        seconds.max(0.0) as u64
    } else {
        0
    };
    format!("{:02}:{:02}", total / 60, total % 60)
}
fn transport_icon(kind: u8, color: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let edge = bounds.size.width.min(bounds.size.height);
            let x = center.x;
            let y = center.y;
            if kind == 1 {
                for offset in [-0.22, 0.10] {
                    let bar = gpui::Bounds::new(
                        gpui::point(x + edge * offset, y - edge * 0.3),
                        gpui::size(edge * 0.12, edge * 0.6),
                    );
                    window.paint_quad(gpui::fill(bar, color));
                }
            } else {
                let direction = if kind == 2 { -1.0 } else { 1.0 };
                let mut path = gpui::PathBuilder::fill();
                path.move_to(gpui::point(x - edge * 0.22 * direction, y - edge * 0.32));
                path.line_to(gpui::point(x + edge * 0.3 * direction, y));
                path.line_to(gpui::point(x - edge * 0.22 * direction, y + edge * 0.32));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
                if kind >= 2 {
                    let offset = if kind == 2 { -0.4 } else { 0.38 };
                    window.paint_quad(gpui::fill(
                        gpui::Bounds::new(
                            gpui::point(x + edge * offset, y - edge * 0.34),
                            gpui::size(edge * 0.055, edge * 0.68),
                        ),
                        color,
                    ));
                }
            }
        },
    )
    .size(scaled(25.0))
}
