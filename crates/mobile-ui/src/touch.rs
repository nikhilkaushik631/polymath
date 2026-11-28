//! Finger scrolling for explicitly registered reading surfaces.
//!
//! Native integrations report both Touch and synthetic primary-pointer events. Hold that
//! primary press until a tap is established, so dragging over a link or selectable text
//! scrolls without first activating it. Mouse input and unregistered editing surfaces stay
//! unchanged; all Touch events remain available for two-finger pinch/rotation.
use egui::{
    Context, Event, Id, LayerId, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    RawInput, Rect, TouchDeviceId, TouchId, TouchPhase, Ui, Vec2,
};

const SLOP: f32 = 8.0;

#[derive(Clone)]
struct Region {
    rect: Rect,
    layer: LayerId,
    frame: u64,
}

#[derive(Clone, Default)]
struct Gesture {
    fingers: Vec<(TouchDeviceId, TouchId)>,
    owner: Option<(TouchDeviceId, TouchId)>,
    origin: Pos2,
    previous: Pos2,
    dragging: bool,
    multiple: bool,
    release: Option<Pos2>,
    wheel_end: Option<TouchPhase>,
}

/// Register the visible reading area after its toolbars and inspectors have taken space.
/// Do not register drawing/selection-edit modes or controls such as sliders.
pub fn reading_surface(ui: &Ui, rect: Rect) {
    if super::enabled(ui.ctx()) && rect.is_positive() {
        let frame = ui.ctx().cumulative_frame_nr();
        ui.ctx().data_mut(|data| {
            let key = Id::new("polymath.touch-reading-region");
            let mut regions = data.get_temp::<Vec<Region>>(key).unwrap_or_default();
            regions.retain(|region| region.frame == frame);
            if regions.len() < 8 {
                regions.push(Region {
                    rect: rect.intersect(ui.clip_rect()),
                    layer: ui.layer_id(),
                    frame,
                });
            }
            data.insert_temp(key, regions);
        });
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn wheel(delta: Vec2, phase: TouchPhase) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Trackpad,
    }
}

/// Call before the editors' raw input hooks. Acts only on touch gestures that start in a
/// freshly registered, unobstructed reading region. Releases a true tap on the following
/// frame, giving both egui and the framework their normal down-then-up sequence.
pub fn filter(ctx: &Context, raw: &mut RawInput) {
    if !super::enabled(ctx) {
        return;
    }
    let key = Id::new("polymath.touch-reading-gesture");
    let mut gesture = ctx
        .data(|data| data.get_temp::<Gesture>(key))
        .unwrap_or_default();
    let region =
        ctx.data(|data| data.get_temp::<Vec<Region>>(Id::new("polymath.touch-reading-region")));
    let mut generated = Vec::new();
    if let Some(phase) = gesture.wheel_end.take() {
        generated.push(wheel(Vec2::ZERO, phase));
    }
    if let Some(pos) = gesture.release.take() {
        generated.push(Event::PointerMoved(pos));
        generated.push(button(pos, false));
    }
    let mut suppress = gesture.owner.is_some();
    let mut frame_fingers = gesture.fingers.clone();
    for event in &raw.events {
        if let Event::Touch {
            device_id,
            id,
            phase: TouchPhase::Start,
            ..
        } = event
        {
            let finger = (*device_id, *id);
            if !frame_fingers.contains(&finger) && frame_fingers.len() < 16 {
                frame_fingers.push(finger);
            }
        }
    }
    let multiple_this_frame = frame_fingers.len() > 1;
    if gesture.owner.is_some() {
        gesture.multiple |= multiple_this_frame;
    }
    for event in &raw.events {
        let Event::Touch {
            device_id,
            id,
            phase,
            pos,
            ..
        } = event
        else {
            continue;
        };
        let finger = (*device_id, *id);
        match phase {
            TouchPhase::Start => {
                let first = gesture.fingers.is_empty();
                if !gesture.fingers.contains(&finger) && gesture.fingers.len() < 16 {
                    gesture.fingers.push(finger);
                }
                if first
                    && region.as_ref().is_some_and(|regions| {
                        regions.iter().any(|region| {
                            ctx.cumulative_frame_nr().saturating_sub(region.frame) <= 1
                                && region.rect.contains(*pos)
                                && ctx
                                    .layer_id_at(*pos)
                                    .is_none_or(|layer| layer == region.layer)
                                && !egui::Popup::is_any_open(ctx)
                        })
                    })
                {
                    gesture.owner = Some(finger);
                    gesture.origin = *pos;
                    gesture.previous = *pos;
                    gesture.dragging = false;
                    gesture.multiple = multiple_this_frame;
                    suppress = true;
                } else if gesture.owner.is_some() {
                    gesture.multiple = true;
                }
            }
            TouchPhase::Move if gesture.owner == Some(finger) && !gesture.multiple => {
                let was_dragging = gesture.dragging;
                gesture.dragging |= pos.distance(gesture.origin) >= SLOP;
                if gesture.dragging {
                    let delta = *pos
                        - if was_dragging {
                            gesture.previous
                        } else {
                            gesture.origin
                        };
                    generated.push(Event::PointerMoved(*pos));
                    // egui treats Start as a boundary and only accumulates Move deltas.
                    if !was_dragging {
                        generated.push(wheel(Vec2::ZERO, TouchPhase::Start));
                    }
                    generated.push(wheel(delta, TouchPhase::Move));
                }
                gesture.previous = *pos;
            }
            TouchPhase::End | TouchPhase::Cancel => {
                if gesture.owner == Some(finger) {
                    // Some devices coalesce the final move into the lift event.
                    let was_dragging = gesture.dragging;
                    gesture.dragging |= pos.distance(gesture.origin) >= SLOP;
                    if !gesture.multiple && gesture.dragging {
                        if *phase == TouchPhase::End {
                            let delta = *pos
                                - if was_dragging {
                                    gesture.previous
                                } else {
                                    gesture.origin
                                };
                            if delta != Vec2::ZERO {
                                generated.push(Event::PointerMoved(*pos));
                                if !was_dragging {
                                    generated.push(wheel(Vec2::ZERO, TouchPhase::Start));
                                }
                                generated.push(wheel(delta, TouchPhase::Move));
                                // End clears egui's accumulated wheel delta. Deliver it in
                                // the next frame, after this final displacement is applied.
                                gesture.wheel_end = Some(*phase);
                                ctx.request_repaint();
                            }
                        }
                        let moved_this_frame = generated.iter().any(|event| {
                            matches!(
                                event,
                                Event::MouseWheel { phase: TouchPhase::Move, delta, .. }
                                    if *delta != Vec2::ZERO
                            )
                        });
                        if *phase == TouchPhase::End && moved_this_frame {
                            gesture.wheel_end = Some(*phase);
                            ctx.request_repaint();
                        } else if gesture.wheel_end.is_none() {
                            generated.push(wheel(Vec2::ZERO, *phase));
                        }
                    } else if !gesture.multiple && *phase == TouchPhase::End {
                        generated.push(Event::PointerMoved(*pos));
                        generated.push(button(*pos, true));
                        gesture.release = Some(*pos);
                        ctx.request_repaint();
                    }
                }
                gesture.fingers.retain(|held| *held != finger);
                if gesture.fingers.is_empty() {
                    gesture.owner = None;
                    gesture.dragging = false;
                    gesture.multiple = false;
                }
            }
            _ => {}
        }
    }
    if suppress {
        raw.events.retain(|event| {
            !matches!(
                event,
                Event::PointerButton {
                    button: PointerButton::Primary,
                    ..
                } | Event::PointerGone
            )
        });
    }
    raw.events.extend(generated);
    ctx.data_mut(|data| data.insert_temp(key, gesture));
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reading {
        ctx: Context,
        time: f64,
        offset: f32,
        clicks: usize,
        button: Rect,
        text: Rect,
    }
    impl Reading {
        fn new() -> Self {
            let ctx = Context::default();
            ctx.data_mut(|data| data.insert_temp(Id::new("polymath.mobile"), true));
            let mut reading = Self {
                ctx,
                time: 0.0,
                offset: 0.0,
                clicks: 0,
                button: Rect::NOTHING,
                text: Rect::NOTHING,
            };
            for _ in 0..3 {
                reading.frame(vec![]);
            }
            reading
        }
        fn frame(&mut self, events: Vec<Event>) {
            self.time += 1.0 / 60.0;
            let mut raw = RawInput {
                time: Some(self.time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(360.0, 520.0))),
                events,
                ..Default::default()
            };
            filter(&self.ctx, &mut raw);
            let mut output = self.ctx.run_ui(raw, |ui| {
                reading_surface(ui, ui.max_rect());
                let scroll = egui::ScrollArea::vertical()
                    .id_salt("reader")
                    .animated(false)
                    .show(ui, |ui| {
                        ui.add_space(180.0);
                        let response =
                            ui.add_sized([280.0, 48.0], egui::Button::new("Document link"));
                        self.button = response.rect;
                        self.clicks += usize::from(response.clicked());
                        self.text = ui
                            .add(egui::Label::new("Selectable document text").selectable(true))
                            .rect;
                        ui.add_space(1800.0);
                    });
                self.offset = scroll.state.clamped_offset().y;
            });
            output.textures_delta.clear();
        }
    }
    fn finger(id: u64, phase: TouchPhase, pos: Pos2) -> Vec<Event> {
        let mut events = vec![
            Event::PointerMoved(pos),
            Event::Touch {
                device_id: TouchDeviceId(0),
                id: TouchId(id),
                phase,
                pos,
                force: None,
            },
        ];
        match phase {
            TouchPhase::Start => events.push(button(pos, true)),
            TouchPhase::End | TouchPhase::Cancel => {
                events.push(button(pos, false));
                events.push(Event::PointerGone);
            }
            TouchPhase::Move => {}
        }
        events
    }
    #[test]
    fn finger_drag_over_buttons_and_selectable_text_scrolls_without_clicking() {
        for text in [false, true] {
            let mut reading = Reading::new();
            let origin = if text {
                reading.text.center()
            } else {
                reading.button.center()
            };
            reading.frame(finger(1, TouchPhase::Start, origin));
            assert!(reading.ctx.data(|data| data.get_temp::<Gesture>(Id::new("polymath.touch-reading-gesture"))).unwrap().owner.is_some(), "finger press must be captured before selectable content sees it");
            reading.frame(finger(1, TouchPhase::Move, origin - Vec2::new(0.0, 80.0)));
            reading.frame(finger(1, TouchPhase::End, origin - Vec2::new(0.0, 80.0)));
            reading.frame(vec![]);
            assert!(
                reading.offset > 50.0,
                "a finger over document content must scroll; offset={}",
                reading.offset
            );
            assert_eq!(reading.clicks, 0, "a scroll must never activate the link");
        }
    }
    #[test]
    fn coalesced_start_to_end_swipe_scrolls_instead_of_tapping() {
        let mut reading = Reading::new();
        let origin = reading.button.center();
        reading.frame(finger(1, TouchPhase::Start, origin));
        reading.frame(finger(1, TouchPhase::End, origin - Vec2::new(0.0, 90.0)));
        reading.frame(vec![]);
        assert!(
            reading.offset > 50.0,
            "coalesced swipe offset={}",
            reading.offset
        );
        assert_eq!(reading.clicks, 0);
    }

    #[test]
    fn move_and_lift_in_one_frame_keeps_the_final_scroll_delta() {
        let mut reading = Reading::new();
        let origin = reading.button.center();
        reading.frame(finger(1, TouchPhase::Start, origin));
        let destination = origin - Vec2::new(0.0, 90.0);
        let mut events = finger(1, TouchPhase::Move, destination);
        events.extend(finger(1, TouchPhase::End, destination));
        reading.frame(events);
        reading.frame(vec![]);
        assert!(
            reading.offset > 50.0,
            "batched move/lift offset={}",
            reading.offset
        );
        assert_eq!(reading.clicks, 0);
    }

    #[test]
    fn a_finger_tap_activates_once_and_cancel_never_activates() {
        let mut reading = Reading::new();
        let origin = reading.button.center();
        reading.frame(finger(1, TouchPhase::Start, origin));
        reading.frame(finger(1, TouchPhase::End, origin));
        reading.frame(vec![]);
        reading.frame(vec![]);
        assert_eq!(reading.clicks, 1);
        reading.frame(finger(2, TouchPhase::Start, origin));
        reading.frame(finger(2, TouchPhase::Cancel, origin));
        reading.frame(vec![]);
        assert_eq!(reading.clicks, 1);
    }
    #[test]
    fn two_fingers_keep_pinch_events_without_a_synthetic_tap_or_single_finger_wheel() {
        let mut reading = Reading::new();
        let origin = reading.button.center();
        reading.frame(finger(1, TouchPhase::Start, origin));
        reading.frame(finger(2, TouchPhase::Start, origin + Vec2::new(30.0, 0.0)));
        let touch = finger(1, TouchPhase::Move, origin - Vec2::new(20.0, 0.0));
        let mut raw = RawInput {
            events: touch,
            ..Default::default()
        };
        filter(&reading.ctx, &mut raw);
        assert!(raw.events.iter().any(|event| matches!(
            event,
            Event::Touch {
                phase: TouchPhase::Move,
                ..
            }
        )));
        assert!(!raw.events.iter().any(|event| matches!(
            event,
            Event::MouseWheel { .. } | Event::PointerButton { .. }
        )));
        reading.frame(finger(1, TouchPhase::End, origin));
        reading.frame(finger(2, TouchPhase::End, origin + Vec2::new(30.0, 0.0)));
        reading.frame(vec![]);
        assert_eq!(reading.clicks, 0);
    }
    #[test]
    fn mouse_and_touch_outside_registered_reading_areas_keep_their_native_events() {
        let reading = Reading::new();
        for events in [
            vec![button(reading.button.center(), true)],
            finger(1, TouchPhase::Start, Pos2::new(500.0, 700.0)),
        ] {
            let mut raw = RawInput {
                events: events.clone(),
                ..Default::default()
            };
            filter(&reading.ctx, &mut raw);
            assert_eq!(raw.events, events);
        }
    }
}
