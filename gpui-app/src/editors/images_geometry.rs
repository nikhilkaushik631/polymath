//! Shared image gesture mapping, including the original crop and display flips.
use lightcraft_geom::{CropGeometry, Point, Rect};

pub(super) fn source_point(
    crop: CropGeometry,
    width: f64,
    height: f64,
    flip_h: bool,
    flip_v: bool,
    point: [f64; 2],
) -> [f64; 2] {
    let x = if flip_h { 1.0 - point[0] } else { point[0] };
    let y = if flip_v { 1.0 - point[1] } else { point[1] };
    let source = crop
        .output_to_source(width, height, 1.0, 1.0)
        .apply(Point::new(x, y));
    [
        (source.x / width).clamp(0.0, 1.0),
        (source.y / height).clamp(0.0, 1.0),
    ]
}

pub(super) fn output_point(
    crop: CropGeometry,
    width: f64,
    height: f64,
    flip_h: bool,
    flip_v: bool,
    point: [f64; 2],
) -> Option<[f64; 2]> {
    let output = crop
        .output_to_source(width, height, 1.0, 1.0)
        .inverse()?
        .apply(Point::new(point[0] * width, point[1] * height));
    Some([
        if flip_h { 1.0 - output.x } else { output.x },
        if flip_v { 1.0 - output.y } else { output.y },
    ])
}

pub(super) fn crop_drag(
    rect: Rect,
    flip_h: bool,
    flip_v: bool,
    first: [f64; 2],
    last: [f64; 2],
) -> Option<[f64; 4]> {
    let map = |point: [f64; 2]| {
        [
            rect.x0 + (if flip_h { 1.0 - point[0] } else { point[0] }) * rect.width(),
            rect.y0 + (if flip_v { 1.0 - point[1] } else { point[1] }) * rect.height(),
        ]
    };
    let a = map(first);
    let b = map(last);
    ((a[0] - b[0]).abs() > 0.01 && (a[1] - b[1]).abs() > 0.01).then_some([
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[0].max(b[0]),
        a[1].max(b[1]),
    ])
}

#[cfg(test)]
mod tests {
    use super::{crop_drag, output_point, source_point};
    use lightcraft_geom::{CropGeometry, Rect};
    #[test]
    fn flipped_rotated_crop_gestures_and_pins_retain_source_positions() {
        let crop = CropGeometry {
            rect: Rect::new(0.2, 0.2, 0.8, 0.8),
            angle: 12.0,
        };
        for (flip_h, flip_v) in [(false, false), (true, false), (false, true), (true, true)] {
            let original = [0.3, 0.7];
            let source = source_point(crop, 640.0, 480.0, flip_h, flip_v, original);
            let output = output_point(crop, 640.0, 480.0, flip_h, flip_v, source).unwrap();
            assert!((output[0] - original[0]).abs() < 1e-10);
            assert!((output[1] - original[1]).abs() < 1e-10);
        }
        let normal = crop_drag(Rect::UNIT, false, false, [0.1, 0.2], [0.4, 0.8]).unwrap();
        let mirrored = crop_drag(Rect::UNIT, true, true, [0.1, 0.2], [0.4, 0.8]).unwrap();
        assert_eq!(normal, [0.1, 0.2, 0.4, 0.8]);
        for (actual, expected) in mirrored.into_iter().zip([0.6, 0.2, 0.9, 0.8]) {
            assert!((actual - expected).abs() < 1e-10);
        }
        assert!(crop_drag(Rect::UNIT, false, false, [0.5, 0.5], [0.5, 0.7]).is_none());
    }
}
