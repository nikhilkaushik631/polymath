//! Original Lightcraft mask pin/handle geometry, independent of the UI renderer.
use lightcraft_engine::develop::MaskShape;
use lightcraft_geom::Point;

/// Where a mask component's pin sits (normalized), for shapes that have a place on the photo.
pub(super) fn component_pin(shape: &MaskShape) -> Option<Point> {
    match shape {
        MaskShape::Radial { center, .. } => Some(*center),
        MaskShape::Linear { start, end } => {
            Some(Point::new((start.x + end.x) / 2.0, (start.y + end.y) / 2.0))
        }
        MaskShape::Brush { strokes } => strokes
            .iter()
            .find(|s| !s.erase)
            .and_then(|s| s.points.first())
            .copied(),
        _ => None,
    }
}

/// `shape` moved by `dn` (normalized); `handle` 1/2 = a linear gradient's start/end set to `at`.
pub(super) fn moved_shape(
    shape: &MaskShape,
    handle: u8,
    dn: Point,
    at: Point,
    long_norm: (f64, f64),
    alt: bool,
) -> MaskShape {
    let mv = |p: Point| Point::new(p.x + dn.x, p.y + dn.y);
    match shape.clone() {
        MaskShape::Radial {
            center,
            rx,
            ry,
            angle,
            feather,
            invert,
        } => match handle {
            1 | 3 => {
                let l = long_norm;
                let dx = (at.x - center.x) / l.0;
                let dy = (at.y - center.y) / l.1;
                let (s, co) = angle.to_radians().sin_cos();
                let new_rx = (dx * co + dy * s).abs().max(0.01);
                let mut new_ry = ry;
                if alt {
                    new_ry = ry * (new_rx / rx.max(0.01));
                }
                if (new_rx - new_ry).abs() / new_rx.max(new_ry) < 0.05 {
                    new_ry = new_rx;
                }
                MaskShape::Radial {
                    center,
                    rx: new_rx,
                    ry: new_ry,
                    angle,
                    feather,
                    invert,
                }
            }
            2 | 4 => {
                let l = long_norm;
                let dx = (at.x - center.x) / l.0;
                let dy = (at.y - center.y) / l.1;
                let (s, co) = angle.to_radians().sin_cos();
                let new_ry = (dx * (-s) + dy * co).abs().max(0.01);
                let mut new_rx = rx;
                if alt {
                    new_rx = rx * (new_ry / ry.max(0.01));
                }
                if (new_rx - new_ry).abs() / new_rx.max(new_ry) < 0.05 {
                    new_rx = new_ry;
                }
                MaskShape::Radial {
                    center,
                    rx: new_rx,
                    ry: new_ry,
                    angle,
                    feather,
                    invert,
                }
            }
            5 => {
                let l = long_norm;
                let dx = (at.x - center.x) / l.0;
                let dy = (at.y - center.y) / l.1;
                let new_angle = dy.atan2(dx).to_degrees();
                MaskShape::Radial {
                    center,
                    rx,
                    ry,
                    angle: new_angle,
                    feather,
                    invert,
                }
            }
            _ => MaskShape::Radial {
                center: mv(center),
                rx,
                ry,
                angle,
                feather,
                invert,
            },
        },
        MaskShape::Linear { start, end } => match handle {
            1 => MaskShape::Linear { start: at, end },
            2 => MaskShape::Linear { start, end: at },
            _ => MaskShape::Linear {
                start: mv(start),
                end: mv(end),
            },
        },
        MaskShape::Brush { mut strokes } => {
            for st in &mut strokes {
                st.points.iter_mut().for_each(|p| *p = mv(*p));
            }
            MaskShape::Brush { strokes }
        }
        s => s,
    }
}

/// Hit the geometric ellipse, independently of feather/inversion. Radii use long-edge units,
/// so undo the same scaling and rotation used to draw its outline before testing containment.
pub(super) fn radial_body_contains(shape: &MaskShape, at: Point, long_norm: (f64, f64)) -> bool {
    let MaskShape::Radial {
        center,
        rx,
        ry,
        angle,
        ..
    } = shape
    else {
        return false;
    };
    if !rx.is_finite() || !ry.is_finite() || *rx <= 0.0 || *ry <= 0.0 {
        return false;
    }
    let l = long_norm;
    let dx = (at.x - center.x) / l.0;
    let dy = (at.y - center.y) / l.1;
    let (s, co) = angle.to_radians().sin_cos();
    let x = (dx * co + dy * s) / rx;
    let y = (-dx * s + dy * co) / ry;
    x * x + y * y <= 1.0
}

#[cfg(test)]
mod tests {
    use super::{MaskShape, Point, component_pin, moved_shape, radial_body_contains};
    #[test]
    fn radial_handles_keep_original_long_edge_units_and_option_resize_ratio() {
        let shape = MaskShape::Radial {
            center: Point::new(0.5, 0.5),
            rx: 0.2,
            ry: 0.1,
            angle: 0.,
            feather: 50.,
            invert: false,
        };
        let moved = moved_shape(
            &shape,
            1,
            Point::new(0., 0.),
            Point::new(0.9, 0.5),
            (1., 2.),
            true,
        );
        let MaskShape::Radial { rx, ry, .. } = moved else {
            panic!("radial shape")
        };
        assert!((rx - 0.4).abs() < 1e-10);
        assert!((ry - 0.2).abs() < 1e-10);
        assert!(radial_body_contains(
            &shape,
            Point::new(0.5, 0.69),
            (1., 2.)
        ));
        assert!(!radial_body_contains(
            &shape,
            Point::new(0.5, 0.71),
            (1., 2.)
        ));
    }
    #[test]
    fn linear_start_handle_and_center_pin_retain_distinct_original_behaviors() {
        let shape = MaskShape::Linear {
            start: Point::new(0.2, 0.3),
            end: Point::new(0.6, 0.7),
        };
        assert_eq!(component_pin(&shape), Some(Point::new(0.4, 0.5)));
        let handle = moved_shape(
            &shape,
            1,
            Point::new(0.1, 0.1),
            Point::new(0.4, 0.3),
            (1., 1.),
            false,
        );
        let MaskShape::Linear { start, end } = handle else {
            panic!("linear shape")
        };
        assert_eq!(start, Point::new(0.4, 0.3));
        assert_eq!(end, Point::new(0.6, 0.7));
        let center = moved_shape(
            &shape,
            0,
            Point::new(0.1, -0.1),
            Point::new(0., 0.),
            (1., 1.),
            false,
        );
        let MaskShape::Linear { start, end } = center else {
            panic!("linear shape")
        };
        assert!((start.x - 0.3).abs() < 1e-10);
        assert!((end.y - 0.6).abs() < 1e-10);
    }
}
