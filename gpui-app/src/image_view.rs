use crate::{
    components as ui,
    components::ButtonVariant,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use std::sync::Arc;
actions!(image_view, [ExitFullscreen]);
pub struct Changed;
impl EventEmitter<Changed> for ImageView {}
pub struct ImageView {
    image: Arc<RenderImage>,
    dimensions: (u32, u32),
    bytes: u64,
    dark: bool,
    zoom: f32,
    pan: Point<Pixels>,
    drag: Option<Point<Pixels>>,
    bounds: Bounds<Pixels>,
    fullscreen: bool,
    focus: FocusHandle,
}
impl ImageView {
    pub fn new(
        image: Arc<RenderImage>,
        dimensions: (u32, u32),
        bytes: u64,
        dark: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.bind_keys([KeyBinding::new("escape", ExitFullscreen, Some("ImageView"))]);
        Self {
            image,
            dimensions,
            bytes,
            dark,
            zoom: 1.0,
            pan: point(px(0.0), px(0.0)),
            drag: None,
            bounds: Bounds::default(),
            fullscreen: false,
            focus: cx.focus_handle(),
        }
    }
    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            cx.notify();
        }
    }
    fn zoom_at(&mut self, zoom: f32, anchor: Point<Pixels>, cx: &mut Context<Self>) {
        let new = zoom.clamp(0.1, 16.0);
        let ratio = new / self.zoom;
        let center = self.bounds.center();
        self.pan = anchor - center - (anchor - center - self.pan) * ratio;
        self.zoom = new;
        cx.notify();
    }
}
impl Render for ImageView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let image = self.image.clone();
        let zoom = self.zoom;
        let pan = self.pan;
        let owner = cx.weak_entity();
        let stage = div()
            .id("image-stage")
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .p(scaled(16.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus);
                    this.drag = Some(e.position);
                    if e.click_count == 2 {
                        this.fullscreen = !this.fullscreen;
                        cx.emit(Changed);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.drag = None;
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if e.dragging() {
                    if let Some(last) = this.drag {
                        this.pan += e.position - last;
                        this.drag = Some(e.position);
                        cx.notify();
                    }
                } else {
                    this.drag = None;
                }
            }))
            .on_scroll_wheel(cx.listener(|this, e: &ScrollWheelEvent, _, cx| {
                let delta = e.delta.pixel_delta(px(20.0));
                this.zoom_at(
                    this.zoom * (f32::from(delta.y) * 0.004).exp(),
                    e.position,
                    cx,
                );
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let _ = owner.update(cx, |this, _| this.bounds = bounds);
                    },
                    move |bounds, (), window, _| {
                        let fit = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                        let rendered = size(fit.size.width * zoom, fit.size.height * zoom);
                        let origin = bounds.center()
                            - point(rendered.width / 2.0, rendered.height / 2.0)
                            + pan;
                        let _ = window.paint_image(
                            Bounds {
                                origin,
                                size: rendered,
                            },
                            Default::default(),
                            image,
                            0,
                            false,
                        );
                    },
                )
                .flex_1()
                .h_full(),
            );
        let controls = ui::row()
            .flex_wrap()
            .justify_between()
            .px(scaled(16.0))
            .py(scaled(8.0))
            .child(ui::caption(
                format!(
                    "{} × {} · {:.1} MB",
                    self.dimensions.0,
                    self.dimensions.1,
                    self.bytes as f64 / 1048576.0
                ),
                p,
            ))
            .child(
                ui::row()
                    .flex_wrap()
                    .child(
                        ui::button("image-fit", "Fit to window", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.zoom = 1.0;
                                this.pan = point(px(0.0), px(0.0));
                                cx.notify();
                            })),
                    )
                    .child(ui::caption(format!("{:.0}%", self.zoom * 100.0), p))
                    .child(
                        ui::button(
                            "image-fullscreen",
                            if self.fullscreen {
                                "Exit full screen"
                            } else {
                                "Full screen"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            window.focus(&this.focus);
                            this.fullscreen = !this.fullscreen;
                            cx.emit(Changed);
                            cx.notify();
                        })),
                    ),
            );
        ui::workspace(p)
            .id("image-view")
            .key_context("ImageView")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ExitFullscreen, _, cx| {
                this.fullscreen = false;
                cx.emit(Changed);
                cx.notify();
            }))
            .child(stage)
            .child(controls)
    }
}
