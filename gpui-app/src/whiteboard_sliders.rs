//! Native continuous controls matching Whiteboard's original size/rotation sliders.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum SliderKind {
    Stroke,
    Rotation { board: u64, object: u64 },
}
pub(super) struct SliderDrag {
    kind: SliderKind,
    bounds: Bounds<Pixels>,
    remembered: bool,
}
impl SliderKind {
    fn limits(self) -> (f32, f32) {
        match self {
            Self::Stroke => (1.0, 20.0),
            Self::Rotation { .. } => (-180.0, 180.0),
        }
    }
}
impl WhiteboardView {
    fn set_slider_value(
        &mut self,
        kind: SliderKind,
        value: f32,
        remember: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let (min, max) = kind.limits();
        let value = value.clamp(min, max);
        match kind {
            SliderKind::Stroke => {
                if (self.stroke_width - value).abs() < 0.001 {
                    return false;
                }
                self.stroke_width = value;
                cx.notify();
                true
            }
            SliderKind::Rotation { board, object } => {
                if self.data.active != board {
                    return false;
                }
                let old = self
                    .data
                    .board()
                    .and_then(|b| b.objects.iter().find(|o| o.id == object))
                    .map(|o| o.rotation);
                let Some(old) = old else {
                    return false;
                };
                let angle = value.to_radians();
                if (old - angle).abs() < 0.00001 {
                    return false;
                }
                if remember {
                    self.remember();
                }
                if let Some(o) = self
                    .data
                    .board_mut()
                    .and_then(|b| b.objects.iter_mut().find(|o| o.id == object))
                {
                    o.rotation = angle;
                }
                self.sync_properties(cx);
                self.edited(cx);
                true
            }
        }
    }
    pub(super) fn move_board_slider(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = &self.slider_drag else {
            return;
        };
        let (min, max) = drag.kind.limits();
        let width = f32::from(drag.bounds.size.width).max(1.0);
        let fraction = (f32::from(position.x - drag.bounds.left()) / width).clamp(0.0, 1.0);
        let (kind, remember) = (drag.kind, !drag.remembered);
        let changed = self.set_slider_value(kind, min + (max - min) * fraction, remember, cx);
        if changed {
            if let Some(drag) = &mut self.slider_drag {
                drag.remembered = true;
            }
        }
    }
    pub(super) fn board_slider(
        &self,
        id: &'static str,
        kind: SliderKind,
        value: f32,
        width: f32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let paint_bounds = bounds.clone();
        let start_bounds = bounds.clone();
        let (min, max) = kind.limits();
        let fraction = ((value - min) / (max - min)).clamp(0.0, 1.0);
        div()
            .id(id)
            .tab_index(0)
            .w(scaled(width))
            .h(scaled(28.0))
            .flex_shrink_0()
            .cursor(CursorStyle::PointingHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |v, e: &MouseDownEvent, _, cx| {
                    if !v.commit_note(cx) {
                        cx.stop_propagation();
                        return;
                    }
                    v.slider_drag = Some(SliderDrag {
                        kind,
                        bounds: start_bounds.get(),
                        remembered: false,
                    });
                    v.move_board_slider(e.position, cx);
                    cx.stop_propagation();
                }),
            )
            .on_key_down(cx.listener(move |v, e: &KeyDownEvent, _, cx| {
                let next = match e.keystroke.key.as_str() {
                    "left" | "down" => value - 1.0,
                    "right" | "up" => value + 1.0,
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                if v.commit_note(cx) {
                    v.set_slider_value(kind, next, true, cx);
                }
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |b, _, _| {
                        paint_bounds.set(b);
                    },
                    move |b, (), window, _| {
                        let y = b.top() + b.size.height / 2.0;
                        window.paint_quad(fill(
                            Bounds::new(point(b.left(), y - px(2.0)), size(b.size.width, px(4.0))),
                            p.line,
                        ));
                        window.paint_quad(fill(
                            Bounds::new(
                                point(b.left(), y - px(2.0)),
                                size(b.size.width * fraction, px(4.0)),
                            ),
                            p.accent,
                        ));
                        let mut knob = fill(
                            Bounds::new(
                                point(
                                    b.left() + b.size.width * fraction - scaled(5.0),
                                    y - scaled(5.0),
                                ),
                                size(scaled(10.0), scaled(10.0)),
                            ),
                            p.accent,
                        );
                        knob.corner_radii = scaled(5.0).into();
                        window.paint_quad(knob);
                    },
                )
                .size_full(),
            )
    }
}
