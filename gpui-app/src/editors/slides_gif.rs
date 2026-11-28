// Original animated-picture clock and play/pause controls from ui-egui/{canvas,media}.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
// Uses the same per-picture clock and source-renderer frame selection.
#[derive(Default)]
pub(super) struct SlideGifPlayback {
    frames: Vec<slides_media_host::Gif>,
    key: Vec<(deckcraft_engine::model::ShapeId, usize)>,
    pub(super) times: Vec<(deckcraft_engine::model::ShapeId, f64)>,
    polling: bool,
    hover: Option<deckcraft_engine::model::ShapeId>,
}
impl EditorView {
    fn sync_slides_gifs(&mut self, cx: &mut Context<Self>) -> Option<std::time::Duration> {
        if !self.slides_ui.visible || self.slides_ui.show.is_some() {
            return None;
        }
        let Engine::Slides(editor) = &self.engine else {
            return None;
        };
        let state = editor.session.active()?;
        if state.selection.target != deckcraft_engine::Target::Slides {
            return None;
        }
        let frames = self.slides_ui.media.borrow_mut().gifs(
            &state.doc,
            state.selection.slide,
            slides_media_now(),
            &editor.session.gif_paused,
        );
        let delay = frames
            .iter()
            .filter(|g| !g.paused)
            .map(|g| g.next)
            .filter(|seconds| seconds.is_finite())
            .reduce(f64::min)
            .map(|seconds| std::time::Duration::from_secs_f64(seconds.clamp(0.016, 1.)));
        let key = frames.iter().map(|g| (g.id, g.frame)).collect::<Vec<_>>();
        // Keep one render in flight. The next tick samples current time after it finishes.
        if key != self.slides_ui.gif.key && !self.rendering {
            self.slides_ui.gif.key = key;
            self.slides_ui.gif.times = frames.iter().map(|g| (g.id, g.t)).collect();
            self.render_document(cx);
        }
        self.slides_ui.gif.frames = frames;
        delay
    }

    fn start_slides_gif_clock(&mut self, cx: &mut Context<Self>) {
        let delay = self.sync_slides_gifs(cx);
        if self.slides_ui.gif.polling || delay.is_none() {
            return;
        }
        self.slides_ui.gif.polling = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let mut delay = delay;
            while let Some(wait) = delay {
                executor.timer(wait).await;
                delay = this
                    .update(cx, |this, cx| {
                        let next = this.sync_slides_gifs(cx);
                        if next.is_none() {
                            this.slides_ui.gif.polling = false;
                        }
                        next
                    })
                    .ok()
                    .flatten();
            }
        })
        .detach();
    }

    fn slides_gif_buttons(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Engine::Slides(editor) = &self.engine else {
            return vec![];
        };
        let Some(state) = editor.session.active() else {
            return vec![];
        };
        if state.selection.target != deckcraft_engine::Target::Slides
            || state.selection.text.is_some()
            || self.slides_drag.is_some()
        {
            return vec![];
        }
        let selected = (state.selection.shapes.len() == 1).then(|| state.selection.shapes[0]);
        let fit = self.slides_bounds;
        let scale = f32::from(fit.size.width) / state.doc.slide_size.width.max(1.) as f32;
        self.slides_ui
            .gif
            .frames
            .iter()
            .filter_map(|g| {
                let rect = Bounds::new(
                    fit.origin + point(px(g.rect.x as f32 * scale), px(g.rect.y as f32 * scale)),
                    size(px(g.rect.w as f32 * scale), px(g.rect.h as f32 * scale)),
                );
                if selected != Some(g.id) && !rect.contains(&window.mouse_position()) {
                    return None;
                }
                let bounds = slides_gif_button_bounds(rect);
                let origin = bounds.origin - self.slides_ui.media_stage_origin;
                let id = g.id;
                let paused = g.paused;
                Some(
                    div()
                        .id(SharedString::from(format!("slide-gif-{}", id.0)))
                        .absolute()
                        .left(origin.x)
                        .top(origin.y)
                        .size(bounds.size.width)
                        .rounded_full()
                        .bg(gpui::rgba(0x00000096))
                        .hover(|s| s.bg(gpui::rgba(0x000000d2)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(slides_icon(
                            if paused { "play" } else { "pause" },
                            gpui::white(),
                            f32::from(bounds.size.width) * 0.55 / f32::from(scaled(1.)),
                        ))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.command("media.gifPlay", json!({"id":id}), cx);
                            this.start_slides_gif_clock(cx);
                        }))
                        .into_any_element(),
                )
            })
            .collect()
    }
}

fn slides_gif_button_bounds(rect: Bounds<Pixels>) -> Bounds<Pixels> {
    let edge = scaled(24.)
        .min(rect.size.width - scaled(8.))
        .min(rect.size.height - scaled(8.))
        .max(scaled(12.));
    Bounds::new(
        rect.origin + point(scaled(6.), rect.size.height - scaled(6.) - edge),
        size(edge, edge),
    )
}

fn slides_paint_gif_buttons(
    frames: &[(deckcraft_engine::geom::Xfrm, bool)],
    fit: Bounds<Pixels>,
    slide_width: f64,
    window: &mut Window,
) {
    let scale = f32::from(fit.size.width) / slide_width.max(1.) as f32;
    let pointer = window.mouse_position();
    for (x, paused) in frames {
        let rect = Bounds::new(
            fit.origin + point(px(x.x as f32 * scale), px(x.y as f32 * scale)),
            size(px(x.w as f32 * scale), px(x.h as f32 * scale)),
        );
        if !rect.contains(&pointer) {
            continue;
        }
        let button = slides_gif_button_bounds(rect);
        let mut circle = fill(
            button,
            gpui::rgba(if button.contains(&pointer) {
                0x000000d2
            } else {
                0x00000096
            }),
        );
        circle.corner_radii = gpui::Corners::all(button.size.width / 2.);
        window.paint_quad(circle);
        let inner = Bounds::new(
            button.origin + point(button.size.width * 0.3, button.size.height * 0.3),
            size(button.size.width * 0.4, button.size.height * 0.4),
        );
        if *paused {
            let mut path = PathBuilder::fill();
            path.move_to(inner.origin);
            path.line_to(point(inner.right(), inner.center().y));
            path.line_to(point(inner.left(), inner.bottom()));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, gpui::rgb(0xebebeb));
            }
        } else {
            let bar = size(inner.size.width * 0.3, inner.size.height);
            window.paint_quad(fill(Bounds::new(inner.origin, bar), gpui::rgb(0xebebeb)));
            window.paint_quad(fill(
                Bounds::new(point(inner.right() - bar.width, inner.top()), bar),
                gpui::rgb(0xebebeb),
            ));
        }
    }
}

#[cfg(test)]
mod gif_render_tests {
    use super::render_slides_view_snapshot;
    use std::sync::Arc;

    #[test]
    fn editor_snapshot_uses_gif_time_and_preserves_grayscale_view() {
        use deckcraft_engine::model::{Presentation, Shape, ShapeId, ShapeKind};
        use image::{Delay, Frame, Rgba, RgbaImage};
        let frame = |pixel| {
            Frame::from_parts(
                RgbaImage::from_pixel(8, 8, Rgba(pixel)),
                0,
                0,
                Delay::from_numer_denom_ms(400, 1),
            )
        };
        let mut bytes = vec![];
        image::codecs::gif::GifEncoder::new(&mut bytes)
            .encode_frames([frame([255, 0, 0, 255]), frame([0, 0, 255, 255])])
            .unwrap();
        let mut doc = Presentation::default();
        doc.slide_size.width = 80.;
        doc.slide_size.height = 40.;
        let media = doc.add_media("clock.gif", "image/gif", bytes);
        let id = ShapeId(800);
        Arc::make_mut(&mut doc.slides[0]).shapes = vec![Shape {
            id,
            xfrm: Some(deckcraft_engine::geom::Xfrm::new(0., 0., 80., 40.)),
            kind: ShapeKind::Picture {
                fill: deckcraft_engine::model::style::PictureFill {
                    media,
                    ..Default::default()
                },
            },
            ..Default::default()
        }];
        let pixel = |seconds, gray| {
            let bytes = render_slides_view_snapshot(
                &doc,
                0,
                deckcraft_engine::Target::Slides,
                gray,
                &[(id, seconds)],
            );
            let image = image::load_from_memory(&bytes).unwrap().to_rgba8();
            image.get_pixel(image.width() / 2, image.height() / 2).0
        };
        let red = pixel(0.1, false);
        let blue = pixel(0.5, false);
        assert!(
            red[0] > 200 && red[2] < 60,
            "first GIF frame must render red"
        );
        assert!(
            blue[2] > 200 && blue[0] < 60,
            "second GIF frame must render blue"
        );
        let gray = pixel(0.5, true);
        assert_eq!(gray[0], gray[1]);
        assert_eq!(gray[1], gray[2]);
    }
}
