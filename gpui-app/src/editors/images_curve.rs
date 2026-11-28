//! Original parametric and monotone point-curve inspector.
use super::*;
use lightcraft_color::spline::MonotoneCurve;
use lightcraft_engine::develop::DevelopSettings;

pub(super) struct CurveState {
    pub channel: &'static str,
    pub bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    pub dragging: Option<usize>,
    pub last_pointer: Option<Point<Pixels>>,
}
impl Default for CurveState {
    fn default() -> Self {
        Self {
            channel: "parametric",
            bounds: Default::default(),
            dragging: None,
            last_pointer: None,
        }
    }
}
fn points(settings: &DevelopSettings, channel: &str) -> Vec<[f64; 2]> {
    let source = match channel {
        "red" => &settings.curve.red,
        "green" => &settings.curve.green,
        "blue" => &settings.curve.blue,
        _ => &settings.curve.master,
    };
    let mut out: Vec<_> = source
        .iter()
        .filter(|p| p.x.is_finite() && p.y.is_finite())
        .map(|p| [p.x.clamp(0., 1.), p.y.clamp(0., 1.)])
        .collect();
    out.sort_by(|a, b| a[0].total_cmp(&b[0]));
    if out.len() < 2 {
        vec![[0., 0.], [1., 1.]]
    } else {
        out
    }
}
fn move_point(points: &mut [[f64; 2]], index: usize, mut x: f64, y: f64) {
    if index >= points.len() || !x.is_finite() || !y.is_finite() {
        return;
    }
    let lo = if index == 0 {
        0.
    } else {
        points[index - 1][0] + 0.01
    };
    let hi = if index + 1 >= points.len() {
        1.
    } else {
        points[index + 1][0] - 0.01
    };
    x = if index == 0 {
        x.min(hi)
    } else if index + 1 == points.len() {
        x.max(lo)
    } else if lo <= hi {
        x.clamp(lo, hi)
    } else {
        (points[index - 1][0] + points[index + 1][0]) / 2.
    };
    points[index] = [x.clamp(0., 1.), y.clamp(0., 1.)];
}
impl ImagesView {
    fn curve_settings(&self) -> Option<std::sync::Arc<DevelopSettings>> {
        self.editor
            .session
            .develop_of(self.editor.session.active()?)
            .map(|s| s.clone())
    }
    pub(super) fn begin_curve(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.curve.channel == "parametric" || self.importing || self.processing {
            return;
        }
        let Some(bounds) = self
            .curve
            .bounds
            .get()
            .filter(|b| b.size.width > px(0.) && b.size.height > px(0.))
        else {
            return;
        };
        let Some(settings) = self.curve_settings() else {
            return;
        };
        let mut values = points(&settings, self.curve.channel);
        let x = f64::from(((event.position.x - bounds.left()) / bounds.size.width).clamp(0., 1.));
        let y =
            f64::from(((bounds.bottom() - event.position.y) / bounds.size.height).clamp(0., 1.));
        let nearest = values
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let dx = (p[0] - x) * f64::from(f32::from(bounds.size.width));
                let dy = (p[1] - y) * f64::from(f32::from(bounds.size.height));
                (i, (dx * dx + dy * dy).sqrt())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if event.click_count == 2 {
            if let Some((index, distance)) = nearest {
                if distance < f64::from(f32::from(scaled(10.)))
                    && index > 0
                    && index + 1 < values.len()
                {
                    values.remove(index);
                    self.command(
                        "develop.curve",
                        json!({"channel":self.curve.channel,"points":values}),
                        cx,
                    );
                }
            }
            return;
        }
        self.end_slider(cx);
        self.status = self
            .editor
            .command("develop.beginInteraction", json!({"label":"Tone Curve"}))
            .err()
            .unwrap_or_default();
        let index = match nearest {
            Some((index, distance)) if distance < f64::from(f32::from(scaled(10.))) => index,
            _ => {
                if values.len() >= 256 {
                    let _ = self.editor.command("develop.endInteraction", json!({}));
                    return;
                }
                let index = values.iter().position(|p| p[0] > x).unwrap_or(values.len());
                values.insert(index, [x, y]);
                self.command(
                    "develop.curve",
                    json!({"channel":self.curve.channel,"points":values}),
                    cx,
                );
                index
            }
        };
        self.curve.dragging = Some(index);
        self.curve.last_pointer = Some(event.position);
        cx.notify();
    }
    pub(super) fn move_curve(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(index) = self.curve.dragging else {
            return;
        };
        let Some(bounds) = self
            .curve
            .bounds
            .get()
            .filter(|b| b.size.width > px(0.) && b.size.height > px(0.))
        else {
            return;
        };
        let Some(settings) = self.curve_settings() else {
            return;
        };
        let mut values = points(&settings, self.curve.channel);
        if index >= values.len() {
            return;
        }
        let (x, y) = if event.modifiers.alt {
            let last = self.curve.last_pointer.unwrap_or(event.position);
            (
                values[index][0] + f64::from((event.position.x - last.x) / bounds.size.width) * 0.1,
                values[index][1]
                    - f64::from((event.position.y - last.y) / bounds.size.height) * 0.1,
            )
        } else {
            (
                f64::from((event.position.x - bounds.left()) / bounds.size.width),
                f64::from((bounds.bottom() - event.position.y) / bounds.size.height),
            )
        };
        self.curve.last_pointer = Some(event.position);
        move_point(&mut values, index, x, y);
        self.command(
            "develop.curve",
            json!({"channel":self.curve.channel,"points":values}),
            cx,
        );
    }
    pub(super) fn end_curve(&mut self, cx: &mut Context<Self>) {
        if self.curve.dragging.take().is_some() {
            self.curve.last_pointer = None;
            self.status = self
                .editor
                .command("develop.endInteraction", json!({}))
                .err()
                .unwrap_or_default();
            cx.notify();
        }
    }
    pub(super) fn curve_editor(
        &mut self,
        settings: &DevelopSettings,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let channel = self.curve.channel;
        let mut body = components::column()
            .px(scaled(18.))
            .py(scaled(8.))
            .gap(scaled(8.));
        body = body.child(
            components::row().flex_wrap().gap(scaled(4.)).children(
                [
                    ("parametric", "∿"),
                    ("master", "RGB"),
                    ("red", "R"),
                    ("green", "G"),
                    ("blue", "B"),
                ]
                .into_iter()
                .map(|(value, label)| {
                    button(
                        value,
                        label,
                        p,
                        if value == channel {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .h(scaled(26.))
                    .px(scaled(6.))
                    .on_click(cx.listener(
                        move |this, event: &ClickEvent, _, cx| {
                            this.end_curve(cx);
                            this.curve.channel = value;
                            if event.click_count() == 2 {
                                this.command("curve.reset", json!({"channel":value}), cx);
                            }
                            cx.notify();
                        },
                    ))
                }),
            ),
        );
        let values = points(settings, channel);
        let spline = MonotoneCurve::new(&values.iter().map(|p| (p[0], p[1])).collect::<Vec<_>>());
        let curve = settings.curve.clone();
        let histogram = self.histogram.clone();
        let bounds = self.curve.bounds.clone();
        let dragging = self.curve.dragging;
        let color = match channel {
            "red" => rgb(0xdd3333).into(),
            "green" => rgb(0x33bb55).into(),
            "blue" => rgb(0x3377ee).into(),
            _ => p.ink,
        };
        body = body.child(
            div()
                .id("image-tone-curve")
                .h(scaled(200.))
                .w_full()
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        window.focus(&this.focus);
                        this.begin_curve(event, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(
                    canvas(
                        move |bounds_value, _, _| {
                            bounds.set(Some(bounds_value));
                        },
                        move |bounds, (), window, _| {
                            window.paint_quad(fill(bounds, p.canvas));
                            let at = |x: f64, y: f64| {
                                point(
                                    bounds.left() + bounds.size.width * x as f32,
                                    bounds.bottom() - bounds.size.height * y as f32,
                                )
                            };
                            let mut grid = PathBuilder::stroke(px(1.));
                            for i in 1..4 {
                                let f = i as f64 / 4.;
                                grid.move_to(at(f, 0.));
                                grid.line_to(at(f, 1.));
                                grid.move_to(at(0., f));
                                grid.line_to(at(1., f));
                            }
                            grid.move_to(at(0., 0.));
                            grid.line_to(at(1., 1.));
                            if let Ok(path) = grid.build() {
                                window.paint_path(path, p.line);
                            }
                            if let Some(hist) = &histogram {
                                let index = match channel {
                                    "green" => 1,
                                    "blue" => 2,
                                    _ => 0,
                                };
                                let bins: Vec<f64> = (0..128)
                                    .map(|i| {
                                        if channel == "master" || channel == "parametric" {
                                            (hist[0][i] + hist[1][i] + hist[2][i]) as f64 / 3.
                                        } else {
                                            hist[index][i] as f64
                                        }
                                    })
                                    .collect();
                                let peak = bins.iter().copied().fold(1., f64::max);
                                let mut path = PathBuilder::fill();
                                path.move_to(at(0., 0.));
                                for (i, count) in bins.iter().enumerate() {
                                    path.line_to(at(i as f64 / 127., (count / peak).sqrt() * 0.7));
                                }
                                path.line_to(at(1., 0.));
                                path.close();
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, p.muted.opacity(0.18));
                                }
                            }
                            let mut path = PathBuilder::stroke(scaled(1.5));
                            for i in 0..=96 {
                                let x = i as f64 / 96.;
                                let y = if channel == "parametric" {
                                    let mut delta = 0.;
                                    for (a, b, amount) in [
                                        (0., curve.split_shadows / 100., curve.shadows),
                                        (
                                            curve.split_shadows / 100.,
                                            curve.split_mid / 100.,
                                            curve.darks,
                                        ),
                                        (
                                            curve.split_mid / 100.,
                                            curve.split_highlights / 100.,
                                            curve.lights,
                                        ),
                                        (curve.split_highlights / 100., 1., curve.highlights),
                                    ] {
                                        let center = (a + b) / 2.;
                                        let half = (b - a) * 0.75 + 0.05;
                                        let t = ((x - center) / half).clamp(-1., 1.);
                                        delta += amount / 100.
                                            * 0.22
                                            * (0.5 + 0.5 * (t * std::f64::consts::PI).cos());
                                    }
                                    (x + delta * 4. * x * (1. - x)).clamp(0., 1.)
                                } else {
                                    spline.eval(x).clamp(0., 1.)
                                };
                                if i == 0 {
                                    path.move_to(at(x, y));
                                } else {
                                    path.line_to(at(x, y));
                                }
                            }
                            if let Ok(path) = path.build() {
                                window.paint_path(path, color);
                            }
                            if channel != "parametric" {
                                for (index, p) in values.iter().enumerate() {
                                    let radius =
                                        scaled(if dragging == Some(index) { 5.5 } else { 4. });
                                    let center = at(p[0], p[1]);
                                    let mut dot = fill(
                                        Bounds::new(
                                            center - point(radius, radius),
                                            size(radius * 2., radius * 2.),
                                        ),
                                        color,
                                    );
                                    dot.corner_radii = radius.into();
                                    window.paint_quad(dot);
                                }
                            }
                        },
                    )
                    .size_full(),
                ),
        );
        let presets = lightcraft_engine::cmd::curves::all_presets(&self.editor.session);
        body = body
            .child(components::row().flex_wrap().gap(scaled(4.)).children(
                presets.into_iter().enumerate().map(|(index, preset)| {
                    let name = preset.name;
                    button(
                        ("image-curve-preset", index),
                        name.clone(),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .h(scaled(25.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("curve.applyPreset", json!({"name":name}), cx)
                    }))
                }),
            ))
            .child(
                button(
                    "image-curve-reset",
                    "Reset Tone Curve",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| this.command("curve.reset", json!({}), cx))),
            );
        body
    }
}

#[cfg(test)]
mod tests {
    use super::move_point;
    #[test]
    fn curve_drag_keeps_neighbor_order_and_handles_crowded_points() {
        let mut values = [[0., 0.], [0.5, 0.5], [0.501, 0.501], [1., 1.]];
        move_point(&mut values, 1, 0.9, 2.);
        assert!(values[1][0] < values[2][0]);
        assert_eq!(values[1][1], 1.);
        move_point(&mut values, 2, 0., -1.);
        assert!(values[2][0] > values[1][0]);
        assert_eq!(values[2][1], 0.);
        let before = values;
        move_point(&mut values, 2, f64::NAN, 0.);
        assert_eq!(values, before);
        let mut crowded = [[0.49, 0.2], [0.495, 0.3], [0.501, 0.4]];
        move_point(&mut crowded, 1, 0.9, 0.8);
        assert!((crowded[1][0] - 0.4955).abs() < 1e-9);
    }
}
