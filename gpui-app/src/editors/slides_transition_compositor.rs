//! CPU adapter for the original transition engine's textured quads.
//! GPUI exposes rectangular image sprites; this preserves the original UV triangles
//! on a bounded worker instead of substituting another transition style.
use deckcraft_anim::{Layer, Source};
use deckcraft_engine::render::Image;
use resvg::tiny_skia::{
    self as sk, FillRule, FilterQuality, Paint, Pattern, Pixmap, PixmapRef, SpreadMode, Transform,
};

pub(super) fn compose(
    old: Option<&Image>,
    new: &Image,
    kind: &str,
    option: &str,
    progress: f64,
) -> Option<Image> {
    if progress >= 1. {
        return Some(new.clone());
    }
    layers(
        old,
        new,
        &deckcraft_anim::transition_layers(kind, option, progress),
    )
}
fn affine(from: [[f32; 2]; 3], to: [[f32; 2]; 3]) -> Option<Transform> {
    let u = [from[1][0] - from[0][0], from[2][0] - from[0][0]];
    let v = [from[1][1] - from[0][1], from[2][1] - from[0][1]];
    let x = [to[1][0] - to[0][0], to[2][0] - to[0][0]];
    let y = [to[1][1] - to[0][1], to[2][1] - to[0][1]];
    let det = u[0] * v[1] - u[1] * v[0];
    if !det.is_finite() || det.abs() < 1e-6 {
        return None;
    }
    let sx = (x[0] * v[1] - x[1] * v[0]) / det;
    let kx = (u[0] * x[1] - u[1] * x[0]) / det;
    let ky = (y[0] * v[1] - y[1] * v[0]) / det;
    let sy = (u[0] * y[1] - u[1] * y[0]) / det;
    let tx = to[0][0] - sx * from[0][0] - kx * from[0][1];
    let ty = to[0][1] - ky * from[0][0] - sy * from[0][1];
    [sx, kx, ky, sy, tx, ty]
        .iter()
        .all(|v| v.is_finite())
        .then(|| Transform::from_row(sx, ky, kx, sy, tx, ty))
}
fn layers(old: Option<&Image>, new: &Image, layers: &[Layer]) -> Option<Image> {
    // The player renders to at most 1600 px; retain a defensive 4 MP ceiling here.
    if u64::from(new.width) * u64::from(new.height) > 4_000_000 {
        return None;
    }
    let mut output = Pixmap::new(new.width, new.height)?;
    output.fill(sk::Color::BLACK);
    for layer in layers {
        let source = match layer.source {
            Source::Old => old,
            Source::New => Some(new),
            _ => None,
        };
        let pixmap = source
            .and_then(|image| PixmapRef::from_bytes(&image.pixels, image.width, image.height));
        for indices in [[0, 1, 2], [0, 2, 3]] {
            let target = indices.map(|i| {
                [
                    (layer.quad[i][0] * f64::from(new.width)) as f32,
                    (layer.quad[i][1] * f64::from(new.height)) as f32,
                ]
            });
            if !target.iter().flatten().all(|p| p.is_finite()) {
                continue;
            }
            let mut path = sk::PathBuilder::new();
            path.move_to(target[0][0], target[0][1]);
            path.line_to(target[1][0], target[1][1]);
            path.line_to(target[2][0], target[2][1]);
            path.close();
            let Some(path) = path.finish() else { continue };
            let mut paint = Paint::default();
            paint.anti_alias = false;
            if let Some(pixmap) = pixmap {
                let from = indices.map(|i| {
                    [
                        (layer.uv[i][0] * f64::from(pixmap.width())) as f32,
                        (layer.uv[i][1] * f64::from(pixmap.height())) as f32,
                    ]
                });
                let Some(transform) = affine(from, target) else {
                    continue;
                };
                paint.shader = Pattern::new(
                    pixmap,
                    SpreadMode::Pad,
                    FilterQuality::Bilinear,
                    layer.alpha as f32,
                    transform,
                );
            } else {
                let shade = if layer.source == Source::White {
                    255
                } else {
                    0
                };
                paint.set_color_rgba8(
                    shade,
                    shade,
                    shade,
                    (layer.alpha.clamp(0., 1.) * 255.).round() as u8,
                );
            }
            output.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    Some(Image {
        width: new.width,
        height: new.height,
        pixels: output.take(),
    })
}
#[cfg(test)]
mod tests {
    use super::{Image, Layer, Source, compose, layers};
    fn solid(rgb: [u8; 3]) -> Image {
        Image {
            width: 32,
            height: 32,
            pixels: [rgb[0], rgb[1], rgb[2], 255].repeat(1024),
        }
    }
    #[test]
    fn fade_preserves_source_images_and_has_no_shared_triangle_seam() {
        let old = solid([255, 0, 0]);
        let new = solid([0, 0, 255]);
        let frame = compose(Some(&old), &new, "fade", "", 0.5).unwrap();
        for p in frame.pixels.chunks_exact(4) {
            assert!((120..=136).contains(&p[0]));
            assert!((120..=136).contains(&p[2]));
            assert_eq!(p[1], 0);
            assert_eq!(p[3], 255);
        }
        assert_eq!(old.pixels[0], 255);
        assert_eq!(new.pixels[2], 255);
        assert_eq!(
            compose(Some(&old), &new, "fade", "", 1.).unwrap().pixels,
            new.pixels
        );
    }
    #[test]
    fn mirrored_uv_quad_keeps_left_and_right_source_regions() {
        let mut source = solid([255, 0, 0]);
        for y in 0..32 {
            for x in 16..32 {
                let i = (y * 32 + x) * 4;
                source.pixels[i..i + 4].copy_from_slice(&[0, 255, 0, 255]);
            }
        }
        let mut layer = Layer::full(Source::New, 1.);
        layer.uv = [[1., 0.], [0., 0.], [0., 1.], [1., 1.]];
        let frame = layers(None, &source, &[layer]).unwrap();
        for y in [4, 16, 27] {
            let left = (y * 32 + 4) * 4;
            let right = (y * 32 + 27) * 4;
            assert_eq!(&frame.pixels[left..left + 4], &[0, 255, 0, 255]);
            assert_eq!(&frame.pixels[right..right + 4], &[255, 0, 0, 255]);
        }
    }
}
