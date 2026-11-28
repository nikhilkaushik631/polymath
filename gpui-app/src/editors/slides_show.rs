//! Retained slide-show playback using the same timeline as the original editor.
use crate::{
    components as ui,
    theme::{Palette, WorkspaceAccent, scaled},
};
use deckcraft_anim::{ShowAction, ShowState};
use deckcraft_engine::{
    model::Presentation,
    render::{self, ParaState, RenderOpts, ShapeState},
};
use gpui::{prelude::*, *};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[path = "slides_presenter.rs"]
mod presenter;
#[path = "slides_show_transition.rs"]
mod transition;
#[path = "slides_transition_compositor.rs"]
mod transition_compositor;
include!("slides_show_media.rs");
include!("slides_show_gif.rs");

pub struct Closed {
    pub slide: usize,
    pub timings: Vec<(usize, f64)>,
    pub gif_paused: std::collections::HashSet<deckcraft_engine::model::ShapeId>,
}
pub struct SlideShow {
    doc: Arc<Presentation>,
    media: std::rc::Rc<std::cell::RefCell<MediaHost>>,
    media_status:
        std::collections::HashMap<deckcraft_engine::model::ShapeId, deckcraft_engine::MediaStatus>,
    media_slide: Option<usize>,
    media_visible: bool,
    hidden_media: Vec<deckcraft_engine::model::ShapeId>,
    gif_paused: std::collections::HashSet<deckcraft_engine::model::ShapeId>,
    gifs: Vec<slides_media_host::Gif>,
    gif_key: Vec<(deckcraft_engine::model::ShapeId, usize)>,
    gif_times: Vec<(deckcraft_engine::model::ShapeId, f64)>,
    state: ShowState,
    timeline: Arc<deckcraft_anim::Timeline>,
    focus: FocusHandle,
    image: Option<Arc<RenderImage>>,
    raw_image: Option<Arc<render::Image>>,
    raw_slide: Option<usize>,
    transition: Option<transition::Transition>,
    busy: bool,
    generation: u64,
    rendered: Option<(usize, usize, bool)>,
    step_start: Instant,
    slide_start: Instant,
    step_end: Instant,
    blank: Option<bool>,
    reading: bool,
    entered_fullscreen: bool,
    number: String,
    pen: bool,
    drawing: bool,
    strokes: Vec<Vec<[f32; 2]>>,
    bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    last_move: Instant,
    controls_visible: bool,
    rehearse: bool,
    preview_only: bool,
    preview_autoplay: bool,
    timings: Vec<(usize, f64)>,
    timing_slide: usize,
    show_start: Instant,
    presenter: Option<WindowHandle<presenter::Presenter>>,
    presenter_error: bool,
    closed: bool,
    links: Vec<render::PlacedLink>,
    links_slide: Option<usize>,
    last_slide: Option<usize>,
    ticks: u64,
}
impl EventEmitter<Closed> for SlideShow {}
impl SlideShow {
    pub fn new(
        doc: Arc<Presentation>,
        from: Option<usize>,
        reading: bool,
        media: std::rc::Rc<std::cell::RefCell<MediaHost>>,
        gif_paused: std::collections::HashSet<deckcraft_engine::model::ShapeId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus);
        let entered_fullscreen = !reading && !window.is_fullscreen();
        if entered_fullscreen {
            window.toggle_fullscreen();
        }
        let state = from.map_or_else(
            || ShowState::new(&doc),
            |index| ShowState::start_at(&doc, index),
        );
        let timeline = Arc::new(ShowState::timeline(&doc, state.slide));
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(Duration::from_millis(40)).await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.on_release(|show, cx| {
            if !show.closed {
                show.media
                    .borrow_mut()
                    .set_output(Some(crate::media::audio_output()));
            }
            if let Some(presenter) = show.presenter.take() {
                cx.defer(move |cx| {
                    let _ = presenter.update(cx, |_, window, _| window.remove_window());
                });
            }
        })
        .detach();
        let now = Instant::now();
        let transition = transition::Transition::new(&doc, state.slide, None, None);
        Self {
            media,
            media_status: Default::default(),
            media_slide: None,
            media_visible: true,
            hidden_media: vec![],
            gif_paused,
            gifs: vec![],
            gif_key: vec![],
            gif_times: vec![],
            doc,
            state,
            timeline,
            focus,
            image: None,
            raw_image: None,
            raw_slide: None,
            transition,
            busy: false,
            generation: 0,
            rendered: None,
            step_start: now,
            slide_start: now,
            step_end: now,
            blank: None,
            reading,
            entered_fullscreen,
            number: String::new(),
            pen: false,
            drawing: false,
            strokes: Vec::new(),
            bounds: std::rc::Rc::new(std::cell::Cell::new(Bounds::default())),
            last_move: now,
            controls_visible: true,
            rehearse: false,
            preview_only: false,
            preview_autoplay: false,
            timings: Vec::new(),
            timing_slide: state.slide,
            show_start: now,
            presenter: None,
            presenter_error: false,
            closed: false,
            links: Vec::new(),
            links_slide: None,
            last_slide: None,
            ticks: 0,
        }
    }
    pub fn open_presenter(&mut self, main_window: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.reading || self.presenter.is_some() || self.closed {
            return;
        }
        let show = cx.entity();
        // Opening a native window may immediately render it. Do this outside the
        // SlideShow update so Presenter can read the live session safely.
        cx.defer(move |cx| {
            if show.read(cx).closed || show.read(cx).presenter.is_some() {
                return;
            }
            let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
            let owner = show.clone();
            let result = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Presenter View — Polymath Slides".into()),
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(640.), px(480.))),
                    // The original presenter is an active secondary window.
                    // Leaving it unfocused during macOS's fullscreen transition
                    // can leave it occluded on the previous Space.
                    focus: true,
                    ..Default::default()
                },
                move |_, cx| cx.new(|cx| presenter::Presenter::new(owner, main_window, cx)),
            );
            show.update(cx, |show, cx| {
                match result {
                    Ok(window) => show.presenter = Some(window),
                    Err(error) => {
                        eprintln!("Could not open presenter window: {error}");
                        show.presenter_error = true;
                    }
                }
                cx.notify();
            });
        });
    }
    pub fn preview(&mut self, autoplay: bool, cx: &mut Context<Self>) {
        self.preview_only = true;
        self.preview_autoplay = autoplay;
        cx.notify();
    }
    fn finish_preview(&mut self, cx: &mut Context<Self>) {
        self.closed = true;
        self.media
            .borrow_mut()
            .set_output(Some(crate::media::audio_output()));
        cx.emit(Closed {
            slide: self.timing_slide,
            timings: Vec::new(),
            gif_paused: self.gif_paused.clone(),
        });
    }
    pub fn rehearse(&mut self, cx: &mut Context<Self>) {
        self.rehearse = true;
        cx.notify();
    }
    fn record_timing(&mut self) {
        if self.rehearse && self.timing_slide < self.doc.slides.len() {
            self.timings
                .push((self.timing_slide, self.slide_start.elapsed().as_secs_f64()));
            self.timing_slide = usize::MAX;
        }
    }
    pub fn fullscreen(&self) -> bool {
        !self.reading
    }
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.media
            .borrow_mut()
            .set_output(Some(crate::media::audio_output()));
        self.media_status.clear();

        if let Some(presenter) = self.presenter.take() {
            cx.defer(move |cx| {
                let _ = presenter.update(cx, |_, window, _| window.remove_window());
            });
        }
        if self.entered_fullscreen && window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        self.record_timing();
        cx.emit(Closed {
            slide: self.state.slide,
            timings: std::mem::take(&mut self.timings),
            gif_paused: self.gif_paused.clone(),
        });
    }
    fn apply(&mut self, action: ShowAction, cx: &mut Context<Self>) {
        if self.preview_only
            && matches!(
                action,
                ShowAction::Slide(_) | ShowAction::End | ShowAction::Exit
            )
        {
            self.finish_preview(cx);
            return;
        }
        let now = Instant::now();
        match action {
            ShowAction::Slide(index) => {
                if let Some((previous, _, _)) = self.rendered {
                    if previous != index {
                        self.last_slide = Some(previous);
                    }
                }
                self.links.clear();
                self.links_slide = None;
                self.record_timing();
                self.timing_slide = self.state.slide;
                self.timeline = Arc::new(ShowState::timeline(&self.doc, self.state.slide));
                self.slide_start = now;
                self.step_start = now;
                self.step_end = now;
                self.transition = transition::Transition::new(
                    &self.doc,
                    index,
                    self.raw_slide,
                    self.raw_image.clone(),
                );
                self.raw_image = None;
                self.raw_slide = None;
                if self.transition.is_none() {
                    self.image = None;
                }
                self.strokes.clear();
                self.drawing = false;
            }
            ShowAction::End => self.record_timing(),
            ShowAction::PlayStep(_) => self.step_start = now,
            ShowAction::FinishStep(_) | ShowAction::StepBack(_) => self.step_end = now,
            _ => {}
        }
        if action != ShowAction::None {
            self.generation = self.generation.wrapping_add(1);
            self.rendered = None;
            self.blank = None;
            cx.notify();
        }
    }
    fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.blank.take().is_some() {
            cx.notify();
            return;
        }
        let action = self.state.next(&self.doc);
        if action == ShowAction::Exit {
            self.close(window, cx);
        } else {
            self.apply(action, cx);
        }
    }
    fn previous(&mut self, cx: &mut Context<Self>) {
        let action = self.state.prev(&self.doc);
        self.apply(action, cx);
    }
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.closed {
            return;
        }
        self.tick_media(cx);
        self.tick_gifs(cx);
        self.ticks = self.ticks.wrapping_add(1);
        if self.controls_visible && self.last_move.elapsed() > Duration::from_millis(2500) {
            self.controls_visible = false;
            cx.notify();
        }
        if self.rehearse {
            cx.notify();
        }
        if self.state.ended || self.blank.is_some() {
            return;
        }
        if self
            .transition
            .as_ref()
            .is_some_and(|transition| transition.progress() >= 1.)
        {
            self.transition = None;
            self.generation = self.generation.wrapping_add(1);
            self.rendered = None;
        }
        let timeline = self.timeline.clone();
        if self.state.playing {
            if self.step_start.elapsed().as_secs_f64() >= timeline.step_duration(self.state.step) {
                let action = self.state.step_done(&self.doc);
                self.step_end = Instant::now();
                self.apply(action, cx);
            }
        } else if self.transition.is_none() {
            let idle = self.step_end.max(self.slide_start).elapsed().as_secs_f64();
            if self.preview_only && self.state.step >= timeline.steps() && idle > 0.8 {
                self.finish_preview(cx);
                return;
            }
            if (self.state.step < timeline.steps()
                && (timeline.step_is_auto(self.state.step)
                    || (self.preview_autoplay && idle > 0.3)))
                || (!self.preview_only
                    && !self.rehearse
                    && self.state.auto_advance_due(&self.doc, idle))
            {
                let action = self.state.next(&self.doc);
                self.apply(action, cx);
            }
        }
        if self.closed {
            return;
        }
        let key = (self.state.slide, self.state.step, self.state.playing);
        if self.busy
            || (self.transition.is_none() && !self.state.playing && self.rendered == Some(key))
        {
            return;
        }
        self.busy = true;
        let doc = self.doc.clone();
        let state = self.state;
        let generation = self.generation;
        let time = if state.playing {
            self.step_start.elapsed().as_secs_f64()
        } else {
            0.0
        };
        let timeline = self.timeline.clone();
        let collect_links = self.links_slide != Some(state.slide);
        let transition = self.transition.clone();
        let progress = transition
            .as_ref()
            .map(|transition| transition.progress())
            .unwrap_or(1.);
        let hidden_media = self.hidden_media.clone();
        let gif_times = self.gif_times.clone();
        let task = cx.background_executor().spawn(async move {
            let shape_state = |id| {
                let a = timeline.state(id, None, state.step, time);
                if hidden_media.contains(&id) {
                    return ShapeState {
                        visible: false,
                        ..Default::default()
                    };
                }
                if doc.show.without_animation {
                    return ShapeState::default();
                }
                ShapeState {
                    visible: a.visible,
                    opacity: a.opacity,
                    offset: deckcraft_engine::geom::Vec2::new(a.offset_x, a.offset_y),
                    scale: (a.scale_x, a.scale_y),
                    rotate: a.rotate,
                    clip: a.clip,
                    tint: a.tint,
                    paras: timeline
                        .paragraph_targets(id)
                        .into_iter()
                        .map(|p| {
                            let a = timeline.state(id, Some(p), state.step, time);
                            (
                                p,
                                ParaState {
                                    visible: a.visible,
                                    opacity: a.opacity,
                                    offset: deckcraft_engine::geom::Vec2::new(
                                        a.offset_x, a.offset_y,
                                    ),
                                },
                            )
                        })
                        .collect(),
                }
            };
            let options = RenderOpts {
                scale: (1600.0 / doc.slide_size.width.max(doc.slide_size.height).max(1.0)).min(1.5),
                state: Some(&shape_state as &dyn Fn(_) -> _),
                gif_times: &gif_times,
                ..Default::default()
            };
            let raw = transition
                .as_ref()
                .filter(|transition| {
                    !state.playing
                        && gif_times.is_empty()
                        && transition.new_step == Some(state.step)
                })
                .and_then(|transition| transition.new.clone())
                .unwrap_or_else(|| Arc::new(render::render_slide(&doc, state.slide, &options)));
            let composed = transition.as_ref().map(|transition| {
                transition.render(&doc, state.slide, &raw, progress, &timeline, &gif_times)
            });
            let result = composed.as_ref().unwrap_or(&raw);
            let mut pixels = result.to_straight();
            for pixel in pixels.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            let image = image::RgbaImage::from_raw(result.width, result.height, pixels)
                .map(|pixels| Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])));
            let links = collect_links.then(|| render::place_slide(&doc, state.slide).links);
            (image, links, raw)
        });
        cx.spawn(async move |this, cx| {
            let (image, links, raw) = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if this.generation == generation {
                    this.image = image;
                    this.raw_slide = Some(state.slide);
                    this.raw_image = Some(raw.clone());
                    if let Some(transition) = &mut this.transition {
                        if transition.start.is_none() {
                            transition.start = Some(Instant::now());
                        }
                        transition.new = Some(raw);
                        transition.new_step = Some(state.step);
                    }
                    if let Some(links) = links {
                        this.links = links;
                        this.links_slide = Some(state.slide);
                    }
                    this.rendered = Some(key);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(super) fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"slide":self.state.slide,"step":self.state.step,
            "ticks":self.ticks,"elapsed":self.show_start.elapsed().as_secs_f64(),
            "busy":self.busy,"rendered":self.rendered,"hasImage":self.image.is_some(),
            "ended":self.state.ended,"closed":self.closed,"presenter":self.presenter.is_some(),
            "media":self.media_status,
            "gifs":self.gifs.iter().map(|g|serde_json::json!({"id":g.id,"frame":g.frame,"paused":g.paused})).collect::<Vec<_>>(),
            "transition":self.transition.as_ref().map(|t|serde_json::json!({"kind":t.kind,"progress":t.progress()}))})
    }
    fn follow_link(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.state.ended || self.blank.is_some() {
            return false;
        }
        let Some(point) = self.pen_point(position) else {
            return false;
        };
        let x = f64::from(point[0]) * self.doc.slide_size.width;
        let y = f64::from(point[1]) * self.doc.slide_size.height;
        let Some(action) = self
            .links
            .iter()
            .rev()
            .find(|link| {
                link.rect.x0 <= x && x <= link.rect.x1 && link.rect.y0 <= y && y <= link.rect.y1
            })
            .map(|link| link.link.action.clone())
        else {
            return false;
        };
        match self.state.follow(&self.doc, &action, self.last_slide) {
            deckcraft_anim::LinkJump::Show(action) => self.apply(action, cx),
            deckcraft_anim::LinkJump::Open(url) => {
                cx.write_to_clipboard(ClipboardItem::new_string(url))
            }
            deckcraft_anim::LinkJump::Exit => self.close(window, cx),
            deckcraft_anim::LinkJump::None => {}
        }
        true
    }
    fn pen_point(&self, position: Point<Pixels>) -> Option<[f32; 2]> {
        let bounds = self.bounds.get();
        if bounds.size.width <= px(0.0)
            || bounds.size.height <= px(0.0)
            || !bounds.contains(&position)
        {
            return None;
        }
        Some([
            f32::from(position.x - bounds.left()) / f32::from(bounds.size.width),
            f32::from(position.y - bounds.top()) / f32::from(bounds.size.height),
        ])
    }
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform || modifiers.control {
            match event.keystroke.key.as_str() {
                "p" => self.pen = !self.pen,
                "a" => self.pen = false,
                _ => return,
            }
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if modifiers.alt {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" | "-" => self.close(window, cx),
            "e" => {
                self.strokes.clear();
                cx.notify();
            }
            "right" | "down" | "pagedown" | "space" | "n" => self.next(window, cx),
            "left" | "up" | "pageup" | "backspace" | "p" => self.previous(cx),
            "enter" => {
                if let Ok(number) = self.number.parse::<usize>() {
                    let action = self.state.goto(&self.doc, number.saturating_sub(1));
                    self.apply(action, cx);
                } else {
                    self.next(window, cx);
                }
                self.number.clear();
            }
            "home" | "end" => {
                let order = deckcraft_anim::show_order(&self.doc);
                if let Some(&index) = if event.keystroke.key == "home" {
                    order.first()
                } else {
                    order.last()
                } {
                    let action = self.state.goto(&self.doc, index);
                    self.apply(action, cx);
                }
            }
            "b" | "." => {
                self.blank = if self.blank == Some(false) {
                    None
                } else {
                    Some(false)
                };
                cx.notify();
            }
            "w" | "," => {
                self.blank = if self.blank == Some(true) {
                    None
                } else {
                    Some(true)
                };
                cx.notify();
            }
            key if key.len() == 1 && key.bytes().all(|b| b.is_ascii_digit()) => {
                if self.number.len() < 6 {
                    self.number.push_str(key);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}
impl Render for SlideShow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(true, WorkspaceAccent::Slides);
        let mut stage = div()
            .id("slide-show-stage")
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .bg(if self.blank == Some(true) {
                white()
            } else {
                black()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if this.pen {
                        if let Some(point) = this.pen_point(event.position) {
                            if this.strokes.len() < 512 {
                                this.strokes.push(vec![point]);
                                this.drawing = true;
                                cx.notify();
                            }
                        }
                    } else if !this.toggle_gif_at(event.position, cx)
                        && !this.toggle_media_at(event.position, cx)
                        && !this.follow_link(event.position, window, cx)
                    {
                        this.next(window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| this.previous(cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.drawing = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.drawing = false),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.last_move = Instant::now();
                if !this.gifs.is_empty() {
                    cx.notify();
                }
                if !this.controls_visible {
                    this.controls_visible = true;
                    cx.notify();
                }
                if this.drawing && event.pressed_button == Some(MouseButton::Left) {
                    if let Some(point) = this.pen_point(event.position) {
                        if let Some(stroke) = this.strokes.last_mut() {
                            if stroke.len() < 8192 {
                                stroke.push(point);
                                cx.notify();
                            }
                        }
                    }
                }
            }));
        if self.blank.is_none() {
            if self.state.ended {
                stage = stage.child(
                    div()
                        .text_color(white())
                        .child("End of slide show, click to exit."),
                );
            } else if let Some(image) = &self.image {
                let image = image.clone();
                let bounds_store = self.bounds.clone();
                let strokes = self.strokes.clone();
                let color = self.doc.show.pen_color;
                let media_frames = self.media_frames();
                let gif_frames = if self.controls_visible && !self.pen {
                    self.gifs
                        .iter()
                        .map(|g| (g.rect, g.paused))
                        .collect::<Vec<_>>()
                } else {
                    vec![]
                };
                let slide_width = self.doc.slide_size.width;
                stage = stage.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let fit = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                            bounds_store.set(fit);
                            let _ = window.paint_image(fit, Default::default(), image, 0, false);
                            super::slides_paint_media_frames(
                                &media_frames,
                                fit,
                                slide_width,
                                window,
                            );
                            super::slides_paint_gif_buttons(&gif_frames, fit, slide_width, window);
                            for stroke in &strokes {
                                let mut path = PathBuilder::stroke(px(3.0));
                                for (index, p) in stroke.iter().enumerate() {
                                    let point = point(
                                        fit.left() + fit.size.width * p[0],
                                        fit.top() + fit.size.height * p[1],
                                    );
                                    if index == 0 {
                                        path.move_to(point);
                                    } else {
                                        path.line_to(point);
                                    }
                                }
                                if let Ok(path) = path.build() {
                                    window.paint_path(
                                        path,
                                        rgba(u32::from_be_bytes([
                                            color.r, color.g, color.b, color.a,
                                        ])),
                                    );
                                }
                            }
                        },
                    )
                    .size_full(),
                );
            } else {
                stage = stage.child(div().text_color(white()).child("Preparing slide…"));
            }
        }
        let mut root = ui::column()
            .relative()
            .size_full()
            .key_context("PolymathSlideShow")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(stage);
        if self.reading {
            root = root.child(
                ui::row()
                    .flex_shrink_0()
                    .h(scaled(32.0))
                    .px(scaled(12.0))
                    .bg(p.surface)
                    .text_color(p.ink)
                    .child(
                        ui::button("show-prev", "Previous", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.previous(cx))),
                    )
                    .child(format!(
                        "Slide {} of {}",
                        self.state.slide + 1,
                        self.doc.slides.len()
                    ))
                    .child(div().flex_1())
                    .child(
                        ui::button("show-next", "Next", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, window, cx| this.next(window, cx))),
                    )
                    .child(
                        ui::button("show-end", "Close", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            );
        }
        if self.presenter_error {
            root = root.child(
                div()
                    .absolute()
                    .top(scaled(12.))
                    .right(scaled(12.))
                    .p(scaled(8.))
                    .bg(black().opacity(0.8))
                    .text_color(white())
                    .child("Presenter View could not open."),
            );
        }
        if self.rehearse {
            let elapsed = self.slide_start.elapsed().as_secs_f64();
            let total = self.show_start.elapsed().as_secs();
            root = root.child(
                div()
                    .absolute()
                    .top(scaled(12.))
                    .left(scaled(12.))
                    .px(scaled(12.))
                    .py(scaled(6.))
                    .rounded(scaled(6.))
                    .bg(black().opacity(0.65))
                    .text_color(white())
                    .text_size(scaled(13.))
                    .child(format!(
                        "Slide {:02}:{:04.1}   Total {:02}:{:02}",
                        (elapsed / 60.) as u64,
                        elapsed % 60.,
                        total / 60,
                        total % 60
                    )),
            );
        }
        if !self.reading && self.controls_visible {
            root = root.child(
                ui::row()
                    .absolute()
                    .left(scaled(20.0))
                    .bottom(scaled(16.0))
                    .rounded_full()
                    .px(scaled(10.0))
                    .bg(black().opacity(0.55))
                    .child(
                        ui::button("show-back", "◀", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.previous(cx))),
                    )
                    .child(
                        ui::button("show-forward", "▶", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, window, cx| this.next(window, cx))),
                    )
                    .child(
                        ui::button(
                            "show-pen",
                            if self.pen { "✏ on" } else { "✏" },
                            p,
                            ui::ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.pen = !this.pen;
                            cx.notify();
                        })),
                    )
                    .child(
                        ui::button("show-black", "⬛", p, ui::ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.blank = Some(false);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        ui::button("show-exit", "End", p, ui::ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            );
        }
        root
    }
}
