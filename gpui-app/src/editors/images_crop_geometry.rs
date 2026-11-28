//! Original uncropped-frame mapping for crop handles, rotation and straighten lines.
//! Adapted from Lightcraft ui-egui panels/detail.rs; the engine owns crop constraints.
use lightcraft_engine::{catalog::Photo, develop::DevelopSettings, pipeline::geometry::Frame};
use lightcraft_geom::{Affine, CropGeometry, Point};

#[derive(Clone)]
pub(super) struct CropMap {
    pub frame: Frame,
    pub crop: CropGeometry,
}
impl CropMap {
    pub fn new(photo: &Photo, settings: &DevelopSettings) -> Self {
        Self {
            frame: Frame::with_lens(
                photo.width.max(1) as usize,
                photo.height.max(1) as usize,
                settings,
                false,
                photo.embedded_lens.as_ref(),
            ),
            crop: settings.crop.geometry,
        }
    }
    /// Screen-normalized point to the oriented, unstraightened frame, including flips.
    pub fn oriented(&self, point: [f64; 2]) -> Point {
        self.frame
            .out_to_norm(10000, 10000)
            .apply(Point::new(point[0] * 10000., point[1] * 10000.))
    }
    pub fn displayed(&self, point: Point) -> [f64; 2] {
        let point = self
            .frame
            .out_to_norm(10000, 10000)
            .inverse()
            .unwrap_or(Affine::IDENTITY)
            .apply(point);
        [point.x / 10000., point.y / 10000.]
    }
    pub fn straight(&self, point: [f64; 2], angle: f64) -> Point {
        let point = self.oriented(point);
        let pixel = Point::new(point.x * self.frame.ow, point.y * self.frame.oh);
        let point = Affine::rotate_about(
            angle.to_radians(),
            Point::new(self.frame.ow / 2., self.frame.oh / 2.),
        )
        .apply(pixel);
        Point::new(point.x / self.frame.ow, point.y / self.frame.oh)
    }
    pub fn quad(&self) -> [[f64; 2]; 4] {
        let frame = Frame {
            crop: self.crop,
            ..self.frame.clone()
        };
        frame.crop_quad_norm().map(|point| self.displayed(point))
    }
    pub fn handles(&self) -> [[f64; 2]; 8] {
        let quad = self.quad();
        std::array::from_fn(|index| {
            if index < 4 {
                quad[index]
            } else {
                let i = index - 4;
                [
                    (quad[i][0] + quad[(i + 1) % 4][0]) / 2.,
                    (quad[i][1] + quad[(i + 1) % 4][1]) / 2.,
                ]
            }
        })
    }
    pub fn contains(&self, point: [f64; 2]) -> bool {
        self.crop
            .rect
            .contains(self.straight(point, self.crop.angle))
    }
}
/// Original straighten tool chooses the nearest horizontal/vertical axis, then rounds to .01°.
pub(super) fn straighten_angle(
    first: [f64; 2],
    last: [f64; 2],
    width: f64,
    height: f64,
) -> Option<f64> {
    let (dx, dy) = ((last[0] - first[0]) * width, (last[1] - first[1]) * height);
    if !dx.is_finite() || !dy.is_finite() || dx.hypot(dy) < 8. {
        return None;
    }
    let mut degrees = dy.atan2(dx).to_degrees();
    while degrees > 45. {
        degrees -= 90.;
    }
    while degrees < -45. {
        degrees += 90.;
    }
    Some((-degrees * 100.).round() / 100.)
}

#[cfg(test)]
mod tests {
    use super::{CropMap, outside_strips, straighten_angle};
    use lightcraft_engine::{
        catalog::{Photo, PhotoId, Source},
        develop::DevelopSettings,
    };
    use lightcraft_geom::{Point, Rect};
    #[test]
    fn crop_handles_round_trip_rotated_flipped_oriented_rectangles() {
        let photo = Photo::new(
            PhotoId(1),
            Source::File {
                path: "/synthetic/crop.png".into(),
            },
            "crop.png",
            "png",
            640,
            480,
            "2026-11-12T10:00:00Z",
        );
        for (flip_h, flip_v) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut settings = DevelopSettings::default();
            settings.crop.geometry.rect = Rect::new(0.2, 0.2, 0.8, 0.8);
            settings.crop.geometry.angle = 12.;
            settings.crop.flip_h = flip_h;
            settings.crop.flip_v = flip_v;
            let map = CropMap::new(&photo, &settings);
            for (display, expected) in map
                .quad()
                .into_iter()
                .zip(settings.crop.geometry.rect.corners())
            {
                let actual = map.straight(display, 12.);
                assert!((actual.x - expected.x).abs() < 1e-9);
                assert!((actual.y - expected.y).abs() < 1e-9);
            }
            let screen = map.displayed(Point::new(0.5, 0.5));
            assert!(map.contains(screen));
            assert_eq!(map.handles().len(), 8);
            let area: f64 = outside_strips(map.quad())
                .iter()
                .map(|polygon| {
                    (polygon
                        .iter()
                        .enumerate()
                        .map(|(i, a)| {
                            let b = polygon[(i + 1) % polygon.len()];
                            a[0] * b[1] - b[0] * a[1]
                        })
                        .sum::<f64>()
                        / 2.)
                        .abs()
                })
                .sum();
            assert!(
                (area - 0.64).abs() < 1e-9,
                "Rotated/flip shading must cover only the outside: {area}"
            );
        }
    }
    #[test]
    fn straighten_uses_screen_aspect_nearest_axis_and_rejects_clicks() {
        assert_eq!(straighten_angle([0.2, 0.3], [0.2, 0.3], 640., 480.), None);
        assert_eq!(
            straighten_angle([0.1, 0.5], [0.9, 0.5], 640., 480.),
            Some(0.)
        );
        assert_eq!(
            straighten_angle([0.5, 0.1], [0.5, 0.9], 640., 480.),
            Some(0.)
        );
        assert_eq!(
            straighten_angle([0.1, 0.1], [0.9, 0.2], 640., 480.),
            Some(-5.36)
        );
        assert_eq!(
            straighten_angle([0.9, 0.2], [0.1, 0.1], 640., 480.),
            Some(-5.36)
        );
    }
}

/// Original disjoint outside strips avoid crossed/doubly-dark wedges on rotated crops.
pub(super) fn outside_strips(quad: [[f64; 2]; 4]) -> Vec<Vec<[f64; 2]>> {
    if !quad.iter().flatten().all(|value| value.is_finite()) {
        return vec![];
    }
    let center = [
        quad.iter().map(|p| p[0]).sum::<f64>() / 4.,
        quad.iter().map(|p| p[1]).sum::<f64>() / 4.,
    ];
    let side = |index: usize, point: [f64; 2]| -> Option<f64> {
        let (a, b) = (quad[index % 4], quad[(index + 1) % 4]);
        let n = [a[1] - b[1], b[0] - a[0]];
        let orient = n[0] * (center[0] - a[0]) + n[1] * (center[1] - a[1]);
        (orient.abs() > 1e-9 * n[0].hypot(n[1]).max(1.))
            .then(|| (n[0] * (point[0] - a[0]) + n[1] * (point[1] - a[1])) * orient.signum())
    };
    let clip =
        |polygon: &[[f64; 2]], keep: &dyn Fn([f64; 2]) -> Option<f64>| -> Option<Vec<[f64; 2]>> {
            let mut output = vec![];
            for (index, &a) in polygon.iter().enumerate() {
                let b = *polygon.get((index + 1) % polygon.len())?;
                let (da, db) = (keep(a)?, keep(b)?);
                if da >= 0. {
                    output.push(a);
                }
                if (da < 0.) != (db < 0.) && (da - db).abs() > f64::EPSILON {
                    let t = da / (da - db);
                    output.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                }
            }
            Some(output)
        };
    let photo = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let mut output = vec![];
    for index in 0..4 {
        let Some(strip) = clip(&photo, &|point| side(index, point).map(|value| -value))
            .and_then(|poly| clip(&poly, &|point| side(index + 1, point)))
        else {
            return vec![];
        };
        if strip.len() >= 3 {
            output.push(strip);
        }
    }
    output
}
