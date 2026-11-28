//! Original selected-component range and edge refinement controls.
use super::*;
use lightcraft_engine::develop::{MaskShape, Track};
use lightcraft_engine::pipeline::MaskView;

impl ImagesView {
    fn selected_mask_shape(&self) -> Option<MaskShape> {
        self.editor
            .session
            .active()
            .and_then(|id| self.editor.session.develop_of(id))
            .and_then(|settings| {
                settings
                    .masks
                    .iter()
                    .find(|mask| Some(mask.id) == self.editor.session.active_mask)
                    .and_then(|mask| mask.components.get(self.masking.component))
                    .map(|component| component.shape.clone())
            })
    }
    fn update_mask_shape(&mut self, shape: MaskShape, cx: &mut Context<Self>) {
        self.command(
            "mask.update",
            json!({"component":self.masking.component,"shape":shape}),
            cx,
        );
    }
    pub(super) fn mask_shape_control(
        &mut self,
        id: &str,
        value: f64,
        cx: &mut Context<Self>,
    ) -> bool {
        if !matches!(
            id,
            "ui.maskSmoothness" | "ui.maskColorRefine" | "ui.maskEdge"
        ) {
            return false;
        }
        let Some(mut shape) = self.selected_mask_shape() else {
            return true;
        };
        match (&mut shape, id) {
            (
                MaskShape::LuminanceRange {
                    lo_feather,
                    hi_feather,
                    ..
                },
                "ui.maskSmoothness",
            ) => {
                *lo_feather = value / 200.;
                *hi_feather = value / 200.;
            }
            (MaskShape::ColorRange { refine, .. }, "ui.maskColorRefine") => *refine = value,
            (MaskShape::Object { edge, .. } | MaskShape::Prompt { edge, .. }, "ui.maskEdge") => {
                *edge = value
            }
            _ => return true,
        }
        self.update_mask_shape(shape, cx);
        true
    }
    pub(super) fn move_mask_range(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let (Some(low), Some(bounds), Some(mut shape)) = (
            self.masking.range_drag,
            self.masking.range_bounds.get(),
            self.selected_mask_shape(),
        ) else {
            return;
        };
        if bounds.size.width <= px(0.) {
            return;
        }
        let value = f64::from(((x - bounds.left()) / bounds.size.width).clamp(0., 1.));
        if let MaskShape::LuminanceRange { lo, hi, .. } = &mut shape {
            if low {
                *lo = value.min((*hi - 0.01).max(0.));
            } else {
                *hi = value.max((*lo + 0.01).min(1.));
            }
            self.update_mask_shape(shape, cx);
        }
    }
    pub(super) fn end_mask_range(&mut self, cx: &mut Context<Self>) {
        if self.masking.range_drag.take().is_some() {
            self.status = self
                .editor
                .command("develop.endInteraction", json!({}))
                .err()
                .unwrap_or_default();
            cx.notify();
        }
    }
    pub(super) fn mask_shape_panel(
        &mut self,
        shape: &MaskShape,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut body = components::column().gap(scaled(6.)).px(scaled(12.));
        match shape {
            MaskShape::LuminanceRange {
                lo,
                hi,
                lo_feather,
                hi_feather,
            } => {
                let (lo, hi) = (*lo, *hi);
                let bounds = self.masking.range_bounds.clone();
                body = body
                    .child(components::caption("Select Luminance Range", p))
                    .child(
                        div()
                            .id("images-mask-luminance-range")
                            .h(scaled(18.))
                            .w_full()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                    let Some(bounds) = this.masking.range_bounds.get() else {
                                        return;
                                    };
                                    if bounds.size.width <= px(0.) {
                                        return;
                                    }
                                    window.focus(&this.focus);
                                    this.end_slider(cx);
                                    let value = f64::from(
                                        ((event.position.x - bounds.left()) / bounds.size.width)
                                            .clamp(0., 1.),
                                    );
                                    this.masking.range_drag =
                                        Some((value - lo).abs() <= (value - hi).abs());
                                    this.status = this
                                        .editor
                                        .command(
                                            "develop.beginInteraction",
                                            json!({"label":"Luminance Range"}),
                                        )
                                        .err()
                                        .unwrap_or_default();
                                    this.move_mask_range(event.position.x, cx);
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                canvas(
                                    move |value, _, _| {
                                        bounds.set(Some(value));
                                    },
                                    move |bounds, (), window, _| {
                                        for k in 0..24 {
                                            let fraction = k as f32 / 24.;
                                            let gray = (fraction * 255.) as u32;
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(
                                                        bounds.left()
                                                            + bounds.size.width * fraction,
                                                        bounds.top() + scaled(4.),
                                                    ),
                                                    size(
                                                        bounds.size.width / 24. + px(0.5),
                                                        bounds.size.height - scaled(8.),
                                                    ),
                                                ),
                                                rgb(gray << 16 | gray << 8 | gray),
                                            ));
                                        }
                                        let at = |v: f64| {
                                            bounds.left()
                                                + bounds.size.width * v.clamp(0., 1.) as f32
                                        };
                                        let mut span = fill(
                                            Bounds::new(
                                                point(at(lo), bounds.top() + scaled(2.)),
                                                size(
                                                    (at(hi) - at(lo)).max(px(0.)),
                                                    bounds.size.height - scaled(4.),
                                                ),
                                            ),
                                            rgba(0x00000000),
                                        );
                                        span.border_widths = scaled(1.5).into();
                                        span.border_color = p.accent;
                                        window.paint_quad(span);
                                        for value in [lo, hi] {
                                            let mut handle = fill(
                                                Bounds::new(
                                                    point(
                                                        at(value) - scaled(5.),
                                                        bounds.center().y - scaled(5.),
                                                    ),
                                                    size(scaled(10.), scaled(10.)),
                                                ),
                                                gpui::white(),
                                            );
                                            handle.corner_radii = scaled(5.).into();
                                            handle.border_widths = px(1.).into();
                                            handle.border_color = rgb(0x282828).into();
                                            window.paint_quad(handle);
                                        }
                                    },
                                )
                                .size_full(),
                            ),
                    );
                body = body.child(self.slider(
                    mask_panel::control("ui.maskSmoothness", "Smoothness", 0., 100., 20.),
                    ((lo_feather + hi_feather) * 100.).clamp(0., 100.),
                    p,
                    cx,
                ));
                let map = self.masking.overlay && self.masking.view == MaskView::ColorOnBw;
                body = body.child(
                    button(
                        "image-mask-luminance-map",
                        if map {
                            "☑ Show Luminance Map"
                        } else {
                            "☐ Show Luminance Map"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !map {
                            this.masking.map_restore =
                                Some((this.masking.overlay, this.masking.view));
                            this.masking.overlay = true;
                            this.masking.view = MaskView::ColorOnBw;
                        } else {
                            let (enabled, mode) = this
                                .masking
                                .map_restore
                                .take()
                                .unwrap_or((false, MaskView::Color));
                            this.masking.overlay = enabled;
                            this.masking.view = if mode == MaskView::ColorOnBw {
                                MaskView::Color
                            } else {
                                mode
                            };
                        }
                        this.refresh(cx);
                    })),
                );
            }
            MaskShape::ColorRange { samples, refine } => {
                body = body
                    .child(
                        components::row()
                            .child(format!(
                                "{} sample{}",
                                samples.len(),
                                if samples.len() == 1 { "" } else { "s" }
                            ))
                            .child(
                                button(
                                    "image-mask-color-pick",
                                    "Pick",
                                    p,
                                    if self.tool == Some("colorRange") {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.tool = if this.tool == Some("colorRange") {
                                            None
                                        } else {
                                            Some("colorRange")
                                        };
                                        cx.notify();
                                    },
                                )),
                            ),
                    )
                    .child(self.slider(
                        mask_panel::control("ui.maskColorRefine", "Refine", 0., 100., 50.),
                        *refine,
                        p,
                        cx,
                    ));
            }
            MaskShape::Object { edge, .. } | MaskShape::Prompt { edge, .. } => {
                let mut spec = mask_panel::control("ui.maskEdge", "Edge", -100., 100., 0.);
                spec.track = Track::Centered;
                body = body
                    .child(self.slider(spec, *edge, p, cx))
                    .child(components::caption("− harder border · + softer border", p));
            }
            _ => {}
        }
        body
    }
}
