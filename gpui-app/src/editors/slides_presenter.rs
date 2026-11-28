//! Original presenter window: current/next slide, notes, elapsed time and navigation.
//! Reference: slides/crates/ui-egui/src/show.rs (MIT OR Apache-2.0).
use super::*;

actions!(slides_presenter, [EndShow]);

pub(super) struct Presenter {
    show: WeakEntity<SlideShow>,
    main_window: AnyWindowHandle,
    next: Option<usize>,
    next_image: Option<Arc<RenderImage>>,
    next_busy: bool,
    focus: FocusHandle,
    focus_pending: bool,
    _subscription: Subscription,
}
impl Presenter {
    pub(super) fn new(
        show: Entity<SlideShow>,
        main_window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.bind_keys([KeyBinding::new(
            "escape",
            EndShow,
            Some("PolymathPresenter"),
        )]);
        let subscription = cx.observe(&show, |this, _, cx| {
            this.refresh_next(cx);
            cx.notify();
        });
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(Duration::from_secs(1)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        let view = Self {
            show: show.downgrade(),
            main_window,
            next: None,
            next_image: None,
            next_busy: false,
            focus: cx.focus_handle(),
            focus_pending: true,
            _subscription: subscription,
        };
        let owner = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = owner.update(cx, |view, cx| view.refresh_next(cx));
        });
        view
    }
    fn next_slide(show: &SlideShow) -> Option<usize> {
        if show.state.ended {
            return None;
        }
        let order = deckcraft_anim::show_order(&show.doc);
        let current = order.iter().position(|index| *index == show.state.slide)?;
        order.get(current + 1).copied().or_else(|| {
            (show.doc.show.loop_until_esc || show.doc.show.show_type == "kiosk")
                .then(|| order.first().copied())
                .flatten()
        })
    }
    fn refresh_next(&mut self, cx: &mut Context<Self>) {
        let Some(show) = self.show.upgrade() else {
            return;
        };
        let show = show.read(cx);
        let next = Self::next_slide(show);
        if next != self.next {
            self.next = next;
            self.next_image = None;
        }
        let Some(index) = next else { return };
        if self.next_busy || self.next_image.is_some() {
            return;
        }
        let doc = show.doc.clone();
        self.next_busy = true;
        let task = cx.background_executor().spawn(async move {
            let opts = RenderOpts {
                scale: 480. / doc.slide_size.width.max(doc.slide_size.height).max(1.),
                ..Default::default()
            };
            let result = render::render_slide(&doc, index, &opts);
            let mut pixels = result.to_straight();
            for pixel in pixels.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            image::RgbaImage::from_raw(result.width, result.height, pixels)
                .map(|pixels| Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
        });
        cx.spawn(async move |this, cx| {
            let image = task.await;
            let _ = this.update(cx, |this, cx| {
                this.next_busy = false;
                if this.next == Some(index) {
                    this.next_image = image;
                }
                this.refresh_next(cx);
                cx.notify();
            });
        })
        .detach();
    }
    fn navigate(&mut self, action: &'static str, cx: &mut Context<Self>) {
        let Some(show) = self.show.upgrade() else {
            return;
        };
        let _ = self.main_window.update(cx, |_, window, cx| {
            show.update(cx, |show, cx| match action {
                "next" => show.next(window, cx),
                "previous" => show.previous(cx),
                _ => show.close(window, cx),
            });
        });
    }
}
fn frame(image: Option<Arc<RenderImage>>, empty: &'static str, height: f32) -> AnyElement {
    let mut stage = div()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .bg(rgb(0x282828))
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = image {
        stage = stage.child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let fit = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                    let _ = window.paint_image(fit, Default::default(), image, 0, false);
                },
            )
            .size_full(),
        );
    } else {
        stage = stage.child(empty);
    }
    stage.into_any_element()
}
impl Render for Presenter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.focus_pending {
            window.focus(&self.focus);
            self.focus_pending = false;
        }
        let p = Palette::new(true, WorkspaceAccent::Slides);
        let Some(entity) = self.show.upgrade() else {
            return div().into_any_element();
        };
        let show = entity.read(cx);
        let seconds = show.show_start.elapsed().as_secs();
        let elapsed = format!(
            "{:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
        let counter = format!(
            "Slide {} of {}",
            show.state.slide + 1,
            show.doc.slides.len()
        );
        let notes = show
            .doc
            .slides
            .get(show.state.slide)
            .map(|slide| slide.notes_text())
            .unwrap_or_default();
        let ratio = (show.doc.slide_size.width / show.doc.slide_size.height.max(1.)) as f32;
        let current = if show.state.ended {
            None
        } else {
            show.image.clone()
        };
        let ended = show.state.ended;
        let width = (f32::from(window.viewport_size().width) - f32::from(scaled(32.))).max(1.);
        let height = (f32::from(window.viewport_size().height) - f32::from(scaled(90.))).max(1.);
        let current_height = (width * 0.62 / ratio).min(height * 0.8);
        let next_height =
            ((width * 0.38 - f32::from(scaled(16.))).max(1.) / ratio).min(height * 0.45);
        let top = ui::row()
            .gap(scaled(12.))
            .flex_shrink_0()
            .child(div().text_size(scaled(22.)).child(elapsed))
            .child(div().text_size(scaled(16.)).child(counter))
            .child(div().flex_1())
            .child(
                ui::button(
                    "presenter-previous",
                    "◀ Previous",
                    p,
                    ui::ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| this.navigate("previous", cx))),
            )
            .child(
                ui::button("presenter-next", "Next ▶", p, ui::ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.navigate("next", cx))),
            )
            .child(
                ui::button("presenter-end", "End Show", p, ui::ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.navigate("end", cx))),
            );
        ui::column()
            .size_full()
            .key_context("PolymathPresenter")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &EndShow, _, cx| {
                this.navigate("end", cx);
                cx.stop_propagation();
            }))
            .p(scaled(16.))
            .gap(scaled(10.))
            .bg(rgb(0x181818))
            .text_color(rgb(0xe6e6e6))
            .font_family("Inter")
            .child(top)
            .child(
                ui::row()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .gap(scaled(16.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_shrink_0()
                            .w(relative(0.62))
                            .min_w_0()
                            .child(frame(
                                current,
                                if ended {
                                    "End of slide show"
                                } else {
                                    "Preparing slide…"
                                },
                                current_height,
                            )),
                    )
                    .child(
                        ui::column()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .gap(scaled(10.))
                            .child(ui::caption("Next", p))
                            .child(frame(
                                self.next_image.clone(),
                                if self.next.is_some() {
                                    "Preparing slide…"
                                } else {
                                    "End of slide show"
                                },
                                next_height,
                            ))
                            .child(
                                div()
                                    .id("presenter-notes")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .text_size(scaled(18.))
                                    .child(if notes.is_empty() {
                                        "No notes.".into()
                                    } else {
                                        notes
                                    }),
                            ),
                    ),
            )
            .into_any_element()
    }
}
