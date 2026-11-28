//! Local custom-color control: saturation/value plane, hue strip and RGB hex entry.
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Submitted, TextInput},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};

pub(super) struct ColorChanged(pub [u8; 3]);
#[derive(Clone, Copy)]
enum Plane {
    Saturation,
    Hue,
}
pub(super) struct ColorPicker {
    dark: bool,
    hsv: [f32; 3],
    hex: Entity<TextInput>,
    drag: Option<Plane>,
    plane: Rc<Cell<Bounds<Pixels>>>,
    hue: Rc<Cell<Bounds<Pixels>>>,
    error: Option<String>,
    _subscription: Subscription,
}
impl EventEmitter<ColorChanged> for ColorPicker {}
fn from_rgb(rgb: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(|v| v as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    [hue / 6.0, if max == 0.0 { 0.0 } else { delta / max }, max]
}
fn to_rgb([h, s, v]: [f32; 3]) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let chroma = v * s;
    let x = chroma * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - chroma;
    let rgb = match h as u32 {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    rgb.map(|v| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}
fn gradient(angle: f32, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(from, 0.0),
        linear_color_stop(to, 1.0),
    )
}
fn color(rgb: [u8; 3]) -> Hsla {
    gpui::rgb((u32::from(rgb[0]) << 16) | (u32::from(rgb[1]) << 8) | u32::from(rgb[2])).into()
}
fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}
fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let text = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if text.len() != 6 || !text.is_ascii() {
        return None;
    }
    Some([
        u8::from_str_radix(&text[0..2], 16).ok()?,
        u8::from_str_radix(&text[2..4], 16).ok()?,
        u8::from_str_radix(&text[4..6], 16).ok()?,
    ])
}
impl ColorPicker {
    pub(super) fn new(rgb: [u8; 3], dark: bool, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(&hex(rgb), dark, cx));
        let subscription = cx.subscribe(&input, |v, _, _: &Submitted, cx| v.commit_hex(cx));
        Self {
            dark,
            hsv: from_rgb(rgb),
            hex: input,
            drag: None,
            plane: Rc::new(Cell::new(Bounds::default())),
            hue: Rc::new(Cell::new(Bounds::default())),
            error: None,
            _subscription: subscription,
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        self.hex.update(cx, |v, cx| v.set_dark(dark, cx));
        cx.notify();
    }
    pub(super) fn set_color(&mut self, rgb: [u8; 3], cx: &mut Context<Self>) {
        self.hsv = from_rgb(rgb);
        self.hex.update(cx, |v, cx| v.set_text(&hex(rgb), cx));
        self.error = None;
        cx.notify();
    }
    fn commit_hex(&mut self, cx: &mut Context<Self>) {
        if let Some(rgb) = parse_hex(self.hex.read(cx).text()) {
            self.hsv = from_rgb(rgb);
            self.error = None;
            cx.emit(ColorChanged(rgb));
        } else {
            self.error = Some("Use six hexadecimal digits, for example #276FAB.".into());
        }
        cx.notify();
    }
    fn publish(&mut self, cx: &mut Context<Self>) {
        let rgb = to_rgb(self.hsv);
        self.hex.update(cx, |v, cx| v.set_text(&hex(rgb), cx));
        self.error = None;
        cx.emit(ColorChanged(rgb));
        cx.notify();
    }
    fn pointer(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(plane) = self.drag else {
            return;
        };
        let b = match plane {
            Plane::Saturation => self.plane.get(),
            Plane::Hue => self.hue.get(),
        };
        let x =
            (f32::from(position.x - b.left()) / f32::from(b.size.width).max(1.0)).clamp(0.0, 1.0);
        match plane {
            Plane::Hue => self.hsv[0] = x.min(0.999999),
            Plane::Saturation => {
                self.hsv[1] = x;
                self.hsv[2] = 1.0
                    - (f32::from(position.y - b.top()) / f32::from(b.size.height).max(1.0))
                        .clamp(0.0, 1.0);
            }
        }
        self.publish(cx);
    }
}
impl Render for ColorPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Whiteboard);
        let hsv = self.hsv;
        let plane_bounds = self.plane.clone();
        let hue_bounds = self.hue.clone();
        let plane = div()
            .id("custom-saturation")
            .tab_index(0)
            .w_full()
            .h(scaled(150.0))
            .cursor(CursorStyle::Crosshair)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    v.drag = Some(Plane::Saturation);
                    v.pointer(e.position, cx);
                    cx.stop_propagation();
                }),
            )
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, _, cx| {
                match e.keystroke.key.as_str() {
                    "left" => v.hsv[1] = (v.hsv[1] - 0.02).max(0.0),
                    "right" => v.hsv[1] = (v.hsv[1] + 0.02).min(1.0),
                    "up" => v.hsv[2] = (v.hsv[2] + 0.02).min(1.0),
                    "down" => v.hsv[2] = (v.hsv[2] - 0.02).max(0.0),
                    _ => return,
                };
                v.publish(cx);
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |b, _, _| plane_bounds.set(b),
                    move |b, (), window, _| {
                        window.paint_quad(fill(
                            b,
                            gradient(90.0, white(), color(to_rgb([hsv[0], 1.0, 1.0]))),
                        ));
                        window.paint_quad(fill(b, gradient(180.0, rgba(0x00000000), black())));
                        let at = point(
                            b.left() + b.size.width * hsv[1],
                            b.top() + b.size.height * (1.0 - hsv[2]),
                        );
                        let mut marker = fill(
                            Bounds::new(at - point(px(5.0), px(5.0)), size(px(10.0), px(10.0))),
                            rgba(0x00000000),
                        )
                        .corner_radii(px(5.0));
                        marker.border_widths = px(1.5).into();
                        marker.border_color = white();
                        window.paint_quad(marker);
                    },
                )
                .size_full(),
            );
        let hue = div()
            .id("custom-hue")
            .tab_index(0)
            .w_full()
            .h(scaled(20.0))
            .cursor(CursorStyle::PointingHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    v.drag = Some(Plane::Hue);
                    v.pointer(e.position, cx);
                    cx.stop_propagation();
                }),
            )
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, _, cx| {
                let step = match e.keystroke.key.as_str() {
                    "left" | "down" => -0.01,
                    "right" | "up" => 0.01,
                    _ => return,
                };
                v.hsv[0] = (v.hsv[0] + step).rem_euclid(1.0);
                v.publish(cx);
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |b, _, _| hue_bounds.set(b),
                    move |b, (), window, _| {
                        for i in 0..6 {
                            let rect = Bounds::new(
                                point(b.left() + b.size.width * (i as f32 / 6.0), b.top()),
                                size(b.size.width / 6.0 + px(0.5), b.size.height),
                            );
                            window.paint_quad(fill(
                                rect,
                                gradient(
                                    90.0,
                                    color(to_rgb([i as f32 / 6.0, 1.0, 1.0])),
                                    color(to_rgb([(i + 1) as f32 / 6.0, 1.0, 1.0])),
                                ),
                            ));
                        }
                        window.paint_quad(fill(
                            Bounds::new(
                                point(b.left() + b.size.width * hsv[0] - px(1.0), b.top()),
                                size(px(2.0), b.size.height),
                            ),
                            white(),
                        ));
                    },
                )
                .size_full(),
            );
        div()
            .flex()
            .flex_col()
            .gap(scaled(8.0))
            .w(scaled(240.0))
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if v.drag.is_some() {
                    v.pointer(e.position, cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|v, _, _, _| v.drag = None))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|v, _, _, _| v.drag = None))
            .child(plane)
            .child(hue)
            .child("RGB hexadecimal")
            .child(
                div()
                    .flex()
                    .gap(scaled(6.0))
                    .child(div().flex_1().min_w_0().child(self.hex.clone()))
                    .child(
                        button("apply-custom-color", "Apply", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|v, _, _, cx| v.commit_hex(cx))),
                    ),
            )
            .children(
                self.error
                    .as_ref()
                    .map(|error| div().text_color(p.danger).child(error.clone())),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::{from_rgb, parse_hex, to_rgb};
    #[test]
    fn custom_color_round_trips_all_primary_and_original_palette_colors() {
        for rgb in [
            [0, 0, 0],
            [255, 255, 255],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [33, 39, 47],
            [39, 111, 171],
            [198, 69, 63],
            [46, 130, 91],
            [224, 157, 48],
            [139, 85, 173],
        ] {
            assert_eq!(to_rgb(from_rgb(rgb)), rgb);
        }
    }
    #[test]
    fn custom_color_hex_is_bounded_and_validated() {
        assert_eq!(parse_hex(" #276fab "), Some([39, 111, 171]));
        for bad in ["123", "#FFFFFF00", "#GG0000", "é00000"] {
            assert!(parse_hex(bad).is_none());
        }
    }
}
