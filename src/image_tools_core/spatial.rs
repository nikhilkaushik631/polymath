//! Original bounded spatial effects over encoded 8-bit sRGB.
//!
//! Gaussian is separable with finite support [-radius, radius], sigma=max(r/3,
//! 0.5), and clamped borders. A rolling f64 premultiplied row buffer avoids a
//! full floating-point image: at most 81×16,384×32 bytes (40.5 MiB), in addition
//! to one output RGBA raster (at most 64 MB). Work is O(pixels×radius), with
//! cancellation between rows and within long rows. No approximation or silent
//! resizing is used. Convolutions and block averaging need only one output.
use super::{Operation, Rgba8, allocate, cancelled, effects};
use std::sync::atomic::AtomicBool;

pub(super) fn apply(
    source: &Rgba8,
    operation: &Operation,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<Rgba8, String> {
    // The caller has checked shape, parameters, strength and cancellation.
    match operation {
        Operation::Blur { radius } => gaussian(source, usize::from(*radius), strength, cancel),
        Operation::Pixelate { block_size } => {
            pixelate(source, usize::from(*block_size), strength, cancel)
        }
        Operation::EdgeDetection | Operation::Emboss | Operation::Sharpen => {
            convolution(source, operation, strength, cancel)
        }
        _ => Err("Choose a supported spatial effect.".into()),
    }
}

fn byte(value: f64) -> u8 {
    value.clamp(0.0, 255.0).round() as u8
}

fn coordinate(center: usize, offset: isize, length: usize) -> usize {
    center.saturating_add_signed(offset).min(length - 1)
}

fn unpremultiply(value: [f64; 4]) -> [u8; 4] {
    let alpha = byte(value[3]);
    if alpha == 0 {
        return [0; 4];
    }
    [
        byte(value[0] / value[3]),
        byte(value[1] / value[3]),
        byte(value[2] / value[3]),
        alpha,
    ]
}

fn gaussian(
    source: &Rgba8,
    radius: usize,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<Rgba8, String> {
    cancelled(cancel)?;
    let sigma = (radius as f64 / 3.0).max(0.5);
    let taps = radius * 2 + 1;
    let mut weights: Vec<_> = (0..taps)
        .map(|i| {
            let d = i as f64 - radius as f64;
            (-d * d / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let total: f64 = weights.iter().sum();
    for weight in &mut weights {
        *weight /= total;
    }
    let rows = taps.min(source.height);
    let entries = rows
        .checked_mul(source.width)
        .ok_or("Blur scratch dimensions exceed capacity.")?;
    let mut ring = Vec::<[f64; 4]>::new();
    ring.try_reserve_exact(entries)
        .map_err(|_| "Not enough memory for the blur row buffer.".to_owned())?;
    ring.resize(entries, [0.0; 4]);
    let mut valid = vec![usize::MAX; rows];
    let mut out = allocate(source.width as u32, source.height as u32)?;
    for y in 0..source.height {
        cancelled(cancel)?;
        // Each real source row is horizontally filtered once. Repeated clamped
        // border taps refer to that same row; no imaginary rows are allocated.
        for sy in y.saturating_sub(radius)..=y.saturating_add(radius).min(source.height - 1) {
            let slot = sy % rows;
            if valid[slot] == sy {
                continue;
            }
            horizontal_row(
                source,
                sy,
                &weights,
                radius,
                &mut ring[slot * source.width..(slot + 1) * source.width],
                cancel,
            )?;
            valid[slot] = sy;
        }
        // Resolve the circular-row coordinates once, rather than doing a
        // modulus and multiplication for every pixel and kernel tap.
        let mut row_offsets = [0_usize; 81];
        for (i, offset) in row_offsets.iter_mut().enumerate().take(taps) {
            let sy = coordinate(y, i as isize - radius as isize, source.height);
            *offset = (sy % rows) * source.width;
        }
        for x in 0..source.width {
            if x % 256 == 0 {
                cancelled(cancel)?;
            }
            let mut value = [0.0; 4];
            for (i, weight) in weights.iter().enumerate() {
                let sample = ring[row_offsets[i] + x];
                for c in 0..4 {
                    value[c] += sample[c] * weight;
                }
            }
            let index = y * source.width + x;
            out.data[index] = effects::mix(source.data[index], unpremultiply(value), strength);
        }
    }
    cancelled(cancel)?;
    Ok(out)
}

fn horizontal_row(
    source: &Rgba8,
    y: usize,
    weights: &[f64],
    radius: usize,
    output: &mut [[f64; 4]],
    cancel: &AtomicBool,
) -> Result<(), String> {
    cancelled(cancel)?;
    for (x, value) in output.iter_mut().enumerate() {
        if x % 256 == 0 {
            cancelled(cancel)?;
        }
        *value = [0.0; 4];
        for (i, weight) in weights.iter().enumerate() {
            let sx = coordinate(x, i as isize - radius as isize, source.width);
            let pixel = source.data[y * source.width + sx];
            let alpha = f64::from(pixel[3]);
            for c in 0..3 {
                value[c] += f64::from(pixel[c]) * alpha * weight;
            }
            value[3] += alpha * weight;
        }
    }
    Ok(())
}

fn pixelate(
    source: &Rgba8,
    block: usize,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<Rgba8, String> {
    let mut out = allocate(source.width as u32, source.height as u32)?;
    for by in (0..source.height).step_by(block) {
        cancelled(cancel)?;
        let end_y = (by + block).min(source.height);
        for bx in (0..source.width).step_by(block) {
            let end_x = (bx + block).min(source.width);
            let count = ((end_x - bx) * (end_y - by)) as u64;
            let mut sum = [0_u64; 4];
            for y in by..end_y {
                cancelled(cancel)?;
                for x in bx..end_x {
                    let pixel = source.data[y * source.width + x];
                    let alpha = u64::from(pixel[3]);
                    for c in 0..3 {
                        sum[c] += u64::from(pixel[c]) * alpha;
                    }
                    sum[3] += alpha;
                }
            }
            let alpha = ((sum[3] + count / 2) / count) as u8;
            let mut value = [0; 4];
            if alpha != 0 {
                value[3] = alpha;
                for c in 0..3 {
                    value[c] = ((sum[c] + sum[3] / 2) / sum[3]) as u8;
                }
            }
            for y in by..end_y {
                cancelled(cancel)?;
                for x in bx..end_x {
                    let index = y * source.width + x;
                    out.data[index] = effects::mix(source.data[index], value, strength);
                }
            }
        }
    }
    cancelled(cancel)?;
    Ok(out)
}

/// Composite the neighbor over the center's encoded color. Transparent neighbor
/// RGB cannot bleed into visible pixels; uniform color stays uniform even when
/// the alpha coverage changes. These appearance effects retain center alpha.
fn neighbor(pixel: [u8; 4], center: [u8; 4]) -> [f64; 3] {
    let a = f64::from(pixel[3]);
    std::array::from_fn(|c| (f64::from(pixel[c]) * a + f64::from(center[c]) * (255.0 - a)) / 255.0)
}

fn luma(color: [f64; 3]) -> f64 {
    (2126.0 * color[0] + 7152.0 * color[1] + 722.0 * color[2]) / 10_000.0
}

fn convolution(
    source: &Rgba8,
    operation: &Operation,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<Rgba8, String> {
    const GX: [f64; 9] = [-1.0, 0.0, 1.0, -2.0, 0.0, 2.0, -1.0, 0.0, 1.0];
    const GY: [f64; 9] = [-1.0, -2.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 1.0];
    const EMBOSS: [f64; 9] = [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0];
    const SHARPEN: [f64; 9] = [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0];
    let mut out = allocate(source.width as u32, source.height as u32)?;
    for y in 0..source.height {
        cancelled(cancel)?;
        for x in 0..source.width {
            if x % 256 == 0 {
                cancelled(cancel)?;
            }
            let index = y * source.width + x;
            let center = source.data[index];
            if center[3] == 0 {
                out.data[index] = effects::mix(center, center, strength);
                continue;
            }
            let mut edge = [0.0; 2];
            let mut relief = 128.0;
            let mut sharp = [0.0; 3];
            for ky in 0..3 {
                let sy = coordinate(y, ky as isize - 1, source.height);
                for kx in 0..3 {
                    let sx = coordinate(x, kx as isize - 1, source.width);
                    let sample = neighbor(source.data[sy * source.width + sx], center);
                    let kernel = ky * 3 + kx;
                    match operation {
                        Operation::EdgeDetection => {
                            let brightness = luma(sample);
                            edge[0] += brightness * GX[kernel];
                            edge[1] += brightness * GY[kernel];
                        }
                        Operation::Emboss => relief += luma(sample) * EMBOSS[kernel],
                        Operation::Sharpen => {
                            for c in 0..3 {
                                sharp[c] += sample[c] * SHARPEN[kernel];
                            }
                        }
                        _ => return Err("Choose a supported convolution effect.".into()),
                    }
                }
            }
            let value = match operation {
                Operation::EdgeDetection => {
                    // 1020 is the largest single-axis Sobel gradient for 8-bit
                    // luma. Divide by 4; combined diagonals may saturate at 255.
                    let gray = byte(edge[0].hypot(edge[1]) / 4.0);
                    [gray, gray, gray, center[3]]
                }
                Operation::Emboss => {
                    let gray = byte(relief);
                    [gray, gray, gray, center[3]]
                }
                Operation::Sharpen => [byte(sharp[0]), byte(sharp[1]), byte(sharp[2]), center[3]],
                _ => return Err("Choose a supported convolution effect.".into()),
            };
            out.data[index] = effects::mix(center, value, strength);
        }
    }
    cancelled(cancel)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::{Options, process_bytes};
    use super::*;

    fn operations() -> [Operation; 5] {
        [
            Operation::Blur { radius: 6 },
            Operation::EdgeDetection,
            Operation::Emboss,
            Operation::Pixelate { block_size: 12 },
            Operation::Sharpen,
        ]
    }

    #[test]
    fn spatial_parameters_and_strength_fail_before_decoder() {
        let cancel = AtomicBool::new(false);
        for (operation, message) in [
            (Operation::Blur { radius: 0 }, "Blur radius"),
            (Operation::Blur { radius: 41 }, "Blur radius"),
            (Operation::Pixelate { block_size: 1 }, "Pixel block size"),
            (Operation::Pixelate { block_size: 81 }, "Pixel block size"),
        ] {
            let error = process_bytes(
                b"not an image",
                &Options {
                    operation,
                    ..Options::default()
                },
                &cancel,
            )
            .err()
            .expect("invalid controls must fail");
            assert!(error.starts_with(message), "{error}");
        }
        for operation in operations() {
            let error = process_bytes(
                b"not an image",
                &Options {
                    operation,
                    effect_strength: 101,
                    ..Options::default()
                },
                &cancel,
            )
            .err()
            .expect("invalid strength must fail");
            assert!(error.starts_with("Effect strength"), "{error}");
        }
    }

    #[test]
    fn cancelled_spatial_effects_preserve_source_pixels() {
        let pixels = vec![[201, 7, 42, 0], [19, 83, 219, 140]];
        for operation in operations() {
            let mut image = Rgba8 {
                width: 2,
                height: 1,
                data: pixels.clone(),
            };
            let error =
                effects::apply_with_strength(&mut image, &operation, 37, &AtomicBool::new(true))
                    .expect_err("cancelled work must fail");
            assert!(error.contains("cancelled"));
            assert_eq!(image.data, pixels);
        }
    }

    #[test]
    fn malformed_and_overflowing_spatial_rasters_fail_without_mutation() {
        let pixels = vec![[201, 7, 42, 0]];
        for operation in operations() {
            for (width, height) in [(2, 1), (0, 1), (usize::MAX, 2), (16_384, 16_384)] {
                let mut image = Rgba8 {
                    width,
                    height,
                    data: pixels.clone(),
                };
                assert!(
                    effects::apply_with_strength(
                        &mut image,
                        &operation,
                        0,
                        &AtomicBool::new(false)
                    )
                    .is_err()
                );
                assert_eq!(image.data, pixels);
            }
        }
    }

    #[test]
    fn transparent_convolution_centers_follow_strength_endpoint_rules() {
        let pixel = [201, 7, 42, 0];
        for operation in [
            Operation::EdgeDetection,
            Operation::Emboss,
            Operation::Sharpen,
        ] {
            for strength in [0, 37, 100] {
                let mut image = Rgba8 {
                    width: 1,
                    height: 1,
                    data: vec![pixel],
                };
                effects::apply_with_strength(
                    &mut image,
                    &operation,
                    strength,
                    &AtomicBool::new(false),
                )
                .expect("valid effect");
                assert_eq!(image.data[0], if strength == 37 { [0; 4] } else { pixel });
            }
        }
    }
}
