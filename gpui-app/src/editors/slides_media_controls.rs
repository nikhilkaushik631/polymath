// Native host integration and the original selected-media controls.
fn slides_media_now() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
}
impl EditorView {
    pub(super) fn sync_slides_media(&mut self, cx: &mut Context<Self>) {
        let Engine::Slides(editor) = &mut self.engine else {
            return;
        };
        let current = editor
            .session
            .active()
            .map(|state| (state.uid, state.selection.slide));
        let doc = editor.session.active().map(|state| state.doc.clone());
        if current != self.slides_ui.media_slide {
            if current.map(|s| s.0) != self.slides_ui.media_slide.map(|s| s.0) {
                self.slides_ui.media.borrow_mut().reset_gifs();
            }
            self.slides_ui.gif.key.clear();
            self.slides_ui.gif.times.clear();
            self.slides_ui.gif.frames.clear();
            self.slides_ui
                .media
                .borrow_mut()
                .stop_owned(slides_media_host::Owner::Editor);
            self.slides_ui.media_slide = current;
        }
        let requests = std::mem::take(&mut editor.session.ui_requests);
        let mut media_requested = false;
        for request in requests {
            match request {
                deckcraft_engine::UiRequest::Media { action, shape, ms } => {
                    if let Some(doc) = &doc {
                        self.slides_ui.media.borrow_mut().request(
                            doc,
                            &action,
                            shape,
                            ms,
                            slides_media_host::Owner::Editor,
                        );
                        media_requested = true;
                    }
                }
                other => editor.session.ui_requests.push(other),
            }
        }
        self.slides_ui
            .media
            .borrow_mut()
            .tick(slides_media_now(), &mut editor.session);
        if media_requested && !self.slides_ui.media_polling {
            self.slides_ui.media_polling = true;
            let executor = cx.background_executor().clone();
            cx.spawn(async move |this, cx| {
                loop {
                    executor.timer(std::time::Duration::from_millis(40)).await;
                    let keep = this
                        .update(cx, |this, cx| {
                            if !this.slides_ui.visible || this.slides_ui.show.is_some() {
                                this.slides_ui.media_polling = false;
                                return false;
                            }
                            let Engine::Slides(editor) = &mut this.engine else {
                                return false;
                            };
                            let keep = this
                                .slides_ui
                                .media
                                .borrow_mut()
                                .tick(slides_media_now(), &mut editor.session);
                            this.slides_ui.media_polling = keep;
                            cx.notify();
                            keep
                        })
                        .unwrap_or(false);
                    if !keep {
                        break;
                    }
                }
            })
            .detach();
        }
    }
    pub fn set_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.slides_ui.visible == visible {
            return;
        }
        self.slides_ui.visible = visible;
        if !visible {
            self.slides_ui.context_menu = None;
            self.slides_ui
                .media
                .borrow_mut()
                .set_output(Some(crate::media::audio_output()));
        }
        if let Some(show) = &self.slides_ui.show {
            show.update(cx, |show, cx| show.set_media_visible(visible, cx));
        }
    }
    fn update_slides_media_hover(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Engine::Slides(editor) = &self.engine else {
            return;
        };
        let Some(state) = editor.session.active() else {
            return;
        };
        let fit = self.slides_bounds;
        let scale = f32::from(fit.size.width) / state.doc.slide_size.width.max(1.) as f32;
        let hovered = slides_media_host::slide_media(&state.doc, state.selection.slide)
            .into_iter()
            .find(|(_, x, _)| {
                Bounds::new(
                    fit.origin + point(px(x.x as f32 * scale), px(x.y as f32 * scale - 40.)),
                    size(px(x.w as f32 * scale), px(x.h as f32 * scale + 80.)),
                )
                .contains(&position)
            })
            .map(|(id, _, _)| id);
        let gif_hover = self
            .slides_ui
            .gif
            .frames
            .iter()
            .find(|g| {
                Bounds::new(
                    fit.origin + point(px(g.rect.x as f32 * scale), px(g.rect.y as f32 * scale)),
                    size(px(g.rect.w as f32 * scale), px(g.rect.h as f32 * scale)),
                )
                .contains(&position)
            })
            .map(|g| g.id);
        if gif_hover != self.slides_ui.gif.hover {
            self.slides_ui.gif.hover = gif_hover;
            cx.notify();
        }
        if hovered != self.slides_ui.media_hover {
            self.slides_ui.media_hover = hovered;
            cx.notify();
        }
    }
    fn slides_media_frames(&self) -> Vec<(deckcraft_engine::geom::Xfrm, Arc<RenderImage>)> {
        let Engine::Slides(editor) = &self.engine else {
            return vec![];
        };
        let Some(state) = editor.session.active() else {
            return vec![];
        };
        let host = self.slides_ui.media.borrow();
        slides_media_host::slide_media(&state.doc, state.selection.slide)
            .into_iter()
            .filter_map(|(id, x, _)| host.texture(id).map(|image| (x, image.clone())))
            .collect()
    }
}
fn slides_paint_media_frames(
    frames: &[(deckcraft_engine::geom::Xfrm, Arc<RenderImage>)],
    fit: Bounds<Pixels>,
    slide_width: f64,
    window: &mut Window,
) {
    let scale = f32::from(fit.size.width) / slide_width.max(1.) as f32;
    for (x, image) in frames {
        let rect = Bounds::new(
            fit.origin + point(px(x.x as f32 * scale), px(x.y as f32 * scale)),
            size(px(x.w as f32 * scale), px(x.h as f32 * scale)),
        );
        let target = ObjectFit::Contain.get_bounds(rect, image.size(0));
        window.paint_quad(fill(rect, gpui::black()));
        let _ = window.paint_image(target, Default::default(), image.clone(), 0, false);
    }
}
impl EditorView {
    fn slides_media_bar(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Engine::Slides(editor) = &self.engine else {
            return None;
        };
        let state = editor.session.active()?;
        if state.selection.target != deckcraft_engine::Target::Slides
            || state.selection.text.is_some()
            || self.slides_drag.is_some()
        {
            return None;
        }
        let fit = self.slides_bounds;
        let scale = f32::from(fit.size.width) / state.doc.slide_size.width.max(1.) as f32;
        if scale <= 0. {
            return None;
        }
        let host = self.slides_ui.media.borrow();
        let media = slides_media_host::slide_media(&state.doc, state.selection.slide);
        let selected = media.iter().find(|(id, _, _)| {
            state.selection.shapes.len() == 1 && state.selection.shapes[0] == *id
        });
        let pick = selected.or_else(|| {
            media.iter().find(|(id, x, _)| {
                let rect = Bounds::new(
                    fit.origin + point(px(x.x as f32 * scale), px(x.y as f32 * scale - 40.)),
                    size(px(x.w as f32 * scale), px(x.h as f32 * scale + 80.)),
                );
                host.status(*id).is_some() || rect.contains(&window.mouse_position())
            })
        })?;
        let (id, x, clip) = pick;
        let id = *id;
        let status = host.status(id);
        let playing = status.as_ref().is_some_and(|s| {
            matches!(
                s.state,
                deckcraft_media::PlayState::Playing | deckcraft_media::PlayState::Loading
            )
        });
        let duration = status
            .as_ref()
            .map(|s| s.duration)
            .filter(|d| *d > 0.)
            .unwrap_or(clip.duration_ms as f64 / 1000.);
        let position = status
            .as_ref()
            .map(|s| s.position)
            .unwrap_or(clip.trim_start_ms as f64 / 1000.);
        let width = (x.w as f32 * scale).max(f32::from(scaled(230.)));
        let origin = fit.origin
            + point(
                px((x.x + x.w / 2.) as f32 * scale - width / 2.),
                px((x.y + x.h) as f32 * scale) + scaled(6.),
            )
            - self.slides_ui.media_stage_origin;
        let track = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
        let paint_track = track.clone();
        let press_track = track.clone();
        let fraction = if duration > 0. {
            (position / duration).clamp(0., 1.) as f32
        } else {
            0.
        };
        let trim_start = clip.trim_start_ms as f64 / 1000.;
        let trim_end = duration - clip.trim_end_ms as f64 / 1000.;
        let slider = div()
            .id("slide-media-track")
            .flex_1()
            .h_full()
            .cursor_pointer()
            .child(
                canvas(
                    move |bounds, _, _| {
                        paint_track.set(bounds);
                        bounds
                    },
                    move |_, bounds, window, _| {
                        let bar = Bounds::new(
                            point(bounds.left(), bounds.center().y - scaled(3.)),
                            size(bounds.size.width, scaled(6.)),
                        );
                        window.paint_quad(fill(bar, rgb(0x5a5a5a)));
                        window.paint_quad(fill(
                            Bounds::new(
                                bar.origin,
                                size(bar.size.width * fraction, bar.size.height),
                            ),
                            rgb(0x4c9aff),
                        ));
                        if duration > 0. {
                            for t in [trim_start, trim_end] {
                                if t > 0. && t < duration {
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(
                                                bar.left() + bar.size.width * (t / duration) as f32,
                                                bar.top() - scaled(3.),
                                            ),
                                            size(scaled(1.5), scaled(12.)),
                                        ),
                                        rgb(0xf2b134),
                                    ));
                                }
                            }
                        }
                        window.paint_quad(fill(
                            Bounds::new(
                                point(
                                    bar.left() + bar.size.width * fraction - scaled(3.),
                                    bar.center().y - scaled(4.),
                                ),
                                size(scaled(6.), scaled(8.)),
                            ),
                            rgb(0xebebeb),
                        ));
                    },
                )
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if duration > 0. {
                        let bounds = press_track.get();
                        this.slides_ui.media_seek = Some((id, bounds, duration));
                        this.seek_slides_media(event.position, cx);
                    }
                    cx.stop_propagation();
                }),
            );
        let mut controls = ui::row()
            .h(scaled(26.))
            .w(px(width))
            .gap(scaled(2.))
            .px(scaled(4.))
            .bg(rgba(0x1c1c20e6))
            .rounded(scaled(4.))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for (key, icon, label, command, params) in [
            (
                "slide-media-play",
                if playing { "pause" } else { "play" },
                if playing { "Pause" } else { "Play" },
                "media.toggle",
                json!({"id":id.0}),
            ),
            (
                "slide-media-back",
                "chevron-left",
                "Back 0.25 seconds",
                "media.seek",
                json!({"id":id.0,"ms":((position-0.25).max(0.)*1000.)as u64}),
            ),
            (
                "slide-media-forward",
                "chevron-right",
                "Forward 0.25 seconds",
                "media.seek",
                json!({"id":id.0,"ms":((position+0.25).min(duration)*1000.)as u64}),
            ),
        ] {
            controls =
                controls.child(
                    button(key, "", p, ButtonVariant::Ghost)
                        .size(scaled(22.))
                        .p_0()
                        .child(slides_icon(icon, rgb(0xebebeb).into(), 14.))
                        .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.command(command, params.clone(), cx)
                        })),
                );
        }
        let mut bar = ui::column()
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .gap(scaled(3.))
            .child(
                controls.child(slider).child(
                    div()
                        .w(scaled(58.))
                        .text_right()
                        .text_size(scaled(11.))
                        .text_color(rgb(0xebebeb))
                        .child(slides_media_host::clock(position)),
                ),
            );
        if let Some(error) = status.and_then(|s| s.error) {
            bar = bar.child(
                div()
                    .text_size(scaled(10.))
                    .text_color(rgb(0xc04040))
                    .child(format!("No sound: {error}")),
            );
        }
        Some(bar.into_any_element())
    }
    fn seek_slides_media(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some((id, bounds, duration)) = self.slides_ui.media_seek else {
            return;
        };
        let width = f32::from(bounds.size.width);
        if width <= 0. {
            return;
        }
        let fraction = (f32::from(position.x - bounds.left()) / width).clamp(0., 1.) as f64;
        self.command(
            "media.seek",
            json!({"id":id.0,"ms":(fraction*duration*1000.)as u64}),
            cx,
        );
    }
}
