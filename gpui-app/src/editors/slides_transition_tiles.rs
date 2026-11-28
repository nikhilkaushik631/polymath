// Geometry and colors from the original Slides ribbon::paint_transition_tile.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
fn slide_transition_tile(kind: &'static str) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let blue: Hsla = rgb(0x2e6fd8).into();
            let light: Hsla = rgb(0xbfd4f5).into();
            let x = f32::from(bounds.origin.x);
            let y = f32::from(bounds.origin.y);
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let rect = |a: f32, b: f32, c: f32, d: f32| {
                Bounds::new(
                    point(px(x + a * w), px(y + b * h)),
                    size(px(c * w), px(d * h)),
                )
            };
            window.paint_quad(fill(bounds, light));
            match kind {
                "none" => window.paint_quad(fill(bounds, rgb(0xe6ecf5))),
                "fade" | "dissolve" | "flash" => window.paint_quad(fill(bounds, blue.opacity(0.5))),
                "push" | "cover" | "uncover" | "pan" | "conveyor" => {
                    window.paint_quad(fill(rect(0.5, 0., 0.5, 1.), blue));
                    let mut path = PathBuilder::stroke(scaled(1.5));
                    path.move_to(point(px(x + w * 0.75), px(y + h * 0.5)));
                    path.line_to(point(px(x + w * 0.48), px(y + h * 0.5)));
                    path.line_to(point(px(x + w * 0.57), px(y + h * 0.36)));
                    path.move_to(point(px(x + w * 0.48), px(y + h * 0.5)));
                    path.line_to(point(px(x + w * 0.57), px(y + h * 0.64)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, gpui::white());
                    }
                }
                "wipe" | "reveal" => window.paint_quad(fill(rect(0., 0., 0.5, 1.), blue)),
                "split" | "doors" | "window" | "curtains" => {
                    window.paint_quad(fill(rect(0.3, 0., 0.4, 1.), blue))
                }
                "randomBar" | "blinds" | "comb" | "shred" => {
                    for k in 0..5 {
                        window.paint_quad(fill(rect(k as f32 / 5., 0., 0.1, 1.), blue));
                    }
                }
                "checker" | "honeycomb" | "glitter" | "fracture" => {
                    for k in 0..12 {
                        if k % 2 == (k / 4) % 2 {
                            window.paint_quad(fill(
                                rect((k % 4) as f32 / 4., (k / 4) as f32 / 3., 0.25, 1. / 3.),
                                blue,
                            ));
                        }
                    }
                }
                "shape" | "zoom" | "ripple" | "vortex" | "clock" | "morph" => {
                    let radius = h * if kind == "morph" { 0.25 } else { 0.38 };
                    let center = point(
                        px(x + w * if kind == "morph" { 0.3 } else { 0.5 }),
                        px(y + h * 0.5),
                    );
                    let mut circle = PathBuilder::fill();
                    for step in 0..=40 {
                        let theta = step as f32 * std::f32::consts::TAU / 40.;
                        let p = center + point(px(theta.cos() * radius), px(theta.sin() * radius));
                        if step == 0 {
                            circle.move_to(p);
                        } else {
                            circle.line_to(p);
                        }
                    }
                    circle.close();
                    if let Ok(path) = circle.build() {
                        window.paint_path(path, blue);
                    }
                    if kind == "morph" {
                        window.paint_quad(fill(
                            rect(0.7 - h / w * 0.225, 0.275, h / w * 0.45, 0.45),
                            blue.opacity(0.7),
                        ));
                    }
                }
                _ => {
                    let mut path = PathBuilder::fill();
                    for (i, (a, b)) in [(0.15, 0.15), (0.925, 0.04), (0.925, 0.96), (0.15, 0.85)]
                        .into_iter()
                        .enumerate()
                    {
                        let p = point(px(x + a * w), px(y + b * h));
                        if i == 0 {
                            path.move_to(p);
                        } else {
                            path.line_to(p);
                        }
                    }
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(path, blue);
                    }
                }
            }
            let mut edge = PathBuilder::stroke(scaled(1.));
            edge.move_to(bounds.origin);
            edge.line_to(point(bounds.right(), bounds.top()));
            edge.line_to(bounds.bottom_right());
            edge.line_to(point(bounds.left(), bounds.bottom()));
            edge.close();
            if let Ok(path) = edge.build() {
                window.paint_path(path, rgb(0x9bb4db));
            }
        },
    )
    .w_full()
    .h(scaled(30.))
    .flex_shrink_0()
}
