//! Original encoded-sRGB tonal and artistic effects. All preserve center alpha.
//! Point effects use constant scratch; sketch/halftone use one output raster.
//! The shared caller validates dimensions, parameters and strength before entry.
use super::{Operation, Rgba8, allocate, cancelled, effects, spatial};
use std::sync::atomic::AtomicBool;

pub(super) fn handles(operation: &Operation) -> bool {
    matches!(
        operation,
        Operation::Sepia
            | Operation::Duotone { .. }
            | Operation::Colorize { .. }
            | Operation::Gamma { .. }
            | Operation::HueShift { .. }
            | Operation::Vignette { .. }
            | Operation::FilmGrain { .. }
            | Operation::PencilSketch { .. }
            | Operation::Halftone { .. }
    )
}

pub(super) fn validate(operation: &Operation) -> Result<(), String> {
    let error = match operation {
        Operation::Gamma { hundredths } if !(20..=300).contains(hundredths) => {
            Some("Gamma must be between 0.20 and 3.00.")
        }
        Operation::HueShift { degrees } if !(-180..=180).contains(degrees) => {
            Some("Hue shift must be between -180 and 180 degrees.")
        }
        Operation::Vignette { size } if !(10..=100).contains(size) => {
            Some("Vignette size must be between 10 and 100 percent.")
        }
        Operation::FilmGrain { amount, .. } if !(1..=100).contains(amount) => {
            Some("Film grain amount must be between 1 and 100.")
        }
        Operation::PencilSketch { line_strength } if !(1..=10).contains(line_strength) => {
            Some("Pencil line strength must be between 1 and 10.")
        }
        Operation::Halftone { dot_size } if !(4..=40).contains(dot_size) => {
            Some("Halftone dot size must be between 4 and 40 pixels.")
        }
        _ => None,
    };
    error.map_or(Ok(()), |message| Err(message.into()))
}

fn byte(value: f64) -> u8 {
    value.clamp(0.0, 255.0).round() as u8
}

pub(super) fn apply(
    image: &mut Rgba8,
    operation: &Operation,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if let Operation::PencilSketch { line_strength } = operation {
        let mut output = spatial::apply(image, &Operation::EdgeDetection, 100, cancel)?;
        for (source, result) in image
            .data
            .chunks(image.width)
            .zip(output.data.chunks_mut(image.width))
        {
            cancelled(cancel)?;
            for (original, pixel) in source.iter().zip(result) {
                let value = if original[3] == 0 {
                    *original
                } else {
                    let gray = 255
                        - ((u16::from(pixel[0]) * u16::from(*line_strength) + 2) / 5).min(255)
                            as u8;
                    [gray, gray, gray, original[3]]
                };
                *pixel = effects::mix(*original, value, strength);
            }
        }
        cancelled(cancel)?;
        *image = output;
        return Ok(());
    }
    if let Operation::Halftone { dot_size } = operation {
        *image = halftone(image, usize::from(*dot_size), strength, cancel)?;
        return Ok(());
    }
    let gamma: [u8; 256] = if let Operation::Gamma { hundredths } = operation {
        std::array::from_fn(|i| {
            if *hundredths == 100 {
                i as u8
            } else {
                byte(255.0 * (i as f64 / 255.0).powf(100.0 / f64::from(*hundredths)))
            }
        })
    } else {
        [0; 256]
    };
    let width = image.width;
    let height = image.height;
    for (y, row) in image.data.chunks_mut(width).enumerate() {
        cancelled(cancel)?;
        for (x, pixel) in row.iter_mut().enumerate() {
            if x % 256 == 0 {
                cancelled(cancel)?;
            }
            let original = *pixel;
            let mut value = original;
            if original[3] != 0 {
                match operation {
                    Operation::Sepia => {
                        const MATRIX: [[u32; 3]; 3] =
                            [[393, 769, 189], [349, 686, 168], [272, 534, 131]];
                        for c in 0..3 {
                            let sum: u32 =
                                (0..3).map(|i| MATRIX[c][i] * u32::from(original[i])).sum();
                            value[c] = ((sum + 500) / 1000).min(255) as u8;
                        }
                    }
                    Operation::Duotone {
                        shadows,
                        highlights,
                    } => {
                        let luma = u32::from(effects::luma(&original));
                        for c in 0..3 {
                            value[c] = ((u32::from(shadows[c]) * (255 - luma)
                                + u32::from(highlights[c]) * luma
                                + 127)
                                / 255) as u8;
                        }
                    }
                    Operation::Colorize { color } => {
                        let luma = u32::from(effects::luma(&original));
                        for c in 0..3 {
                            value[c] = ((luma * u32::from(color[c]) + 127) / 255) as u8;
                        }
                    }
                    Operation::Gamma { .. } => {
                        for c in 0..3 {
                            value[c] = gamma[usize::from(original[c])];
                        }
                    }
                    Operation::HueShift { degrees } => value = hue(original, *degrees),
                    Operation::Vignette { size } => {
                        if *size != 100 {
                            let dx = (2.0 * x as f64 + 1.0 - width as f64) / width as f64;
                            let dy = (2.0 * y as f64 + 1.0 - height as f64) / height as f64;
                            let inner = f64::from(*size) / 100.0;
                            let t = ((dx.hypot(dy) / std::f64::consts::SQRT_2 - inner)
                                / (1.0 - inner))
                                .clamp(0.0, 1.0);
                            for c in 0..3 {
                                value[c] = byte(f64::from(original[c]) * (1.0 - t * t));
                            }
                        }
                    }
                    Operation::FilmGrain { amount, seed } => {
                        let delta = ((grain_hash(x as u32, y as u32, *seed) % 201) as i32 - 100)
                            * i32::from(*amount)
                            / 100;
                        for c in 0..3 {
                            value[c] = (i32::from(original[c]) + delta).clamp(0, 255) as u8;
                        }
                    }
                    _ => return Err("Choose a supported tonal effect.".into()),
                }
            }
            *pixel = effects::mix(original, value, strength);
        }
    }
    cancelled(cancel)
}

fn grain_hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut hash = seed ^ x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x7feb_352d);
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x846c_a68b);
    hash ^ (hash >> 16)
}

fn hue(original: [u8; 4], degrees: i16) -> [u8; 4] {
    if degrees == 0 {
        return original;
    }
    let [r, g, b] = std::array::from_fn(|c| f64::from(original[c]) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta == 0.0 {
        return original;
    }
    let lightness = (max + min) / 2.0;
    let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());
    let initial = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    let h = (initial * 60.0 + f64::from(degrees)).rem_euclid(360.0) / 60.0;
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let second = chroma * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let rgb = match h as u8 {
        0 => [chroma, second, 0.0],
        1 => [second, chroma, 0.0],
        2 => [0.0, chroma, second],
        3 => [0.0, second, chroma],
        4 => [second, 0.0, chroma],
        _ => [chroma, 0.0, second],
    };
    let offset = lightness - chroma / 2.0;
    [
        byte((rgb[0] + offset) * 255.0),
        byte((rgb[1] + offset) * 255.0),
        byte((rgb[2] + offset) * 255.0),
        original[3],
    ]
}

fn halftone(
    source: &Rgba8,
    block: usize,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<Rgba8, String> {
    let mut output = allocate(source.width as u32, source.height as u32)?;
    for by in (0..source.height).step_by(block) {
        cancelled(cancel)?;
        let end_y = (by + block).min(source.height);
        for bx in (0..source.width).step_by(block) {
            let end_x = (bx + block).min(source.width);
            let mut sum_alpha = 0_u64;
            let mut sum_luma = 0_u64;
            for y in by..end_y {
                cancelled(cancel)?;
                for x in bx..end_x {
                    let pixel = source.data[y * source.width + x];
                    sum_alpha += u64::from(pixel[3]);
                    sum_luma += u64::from(effects::luma(&pixel)) * u64::from(pixel[3]);
                }
            }
            let average = if sum_alpha == 0 {
                255
            } else {
                (sum_luma + sum_alpha / 2) / sum_alpha
            };
            // Integer comparison of squared doubled pixel-center distances:
            // d² <= ((255-Y)/255)*(actual_width²+actual_height²)/4.
            let width = (end_x - bx) as i64;
            let height = (end_y - by) as i64;
            let radius = (255 - average) as i64 * (width * width + height * height);
            for y in by..end_y {
                cancelled(cancel)?;
                for x in bx..end_x {
                    let index = y * source.width + x;
                    let original = source.data[index];
                    let dx = 2 * (x - bx) as i64 + 1 - width;
                    let dy = 2 * (y - by) as i64 + 1 - height;
                    let gray = if average < 255 && 255 * (dx * dx + dy * dy) <= radius {
                        0
                    } else {
                        255
                    };
                    let value = if original[3] == 0 {
                        original
                    } else {
                        [gray, gray, gray, original[3]]
                    };
                    output.data[index] = effects::mix(original, value, strength);
                }
            }
        }
    }
    cancelled(cancel)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::super::{Options, process_bytes};
    use super::*;

    fn operations() -> [Operation; 9] {
        [
            Operation::Sepia,
            Operation::Duotone {
                shadows: [20, 30, 40],
                highlights: [220, 230, 240],
            },
            Operation::Colorize {
                color: [50, 100, 200],
            },
            Operation::Gamma { hundredths: 120 },
            Operation::HueShift { degrees: 90 },
            Operation::Vignette { size: 60 },
            Operation::FilmGrain {
                amount: 25,
                seed: 1,
            },
            Operation::PencilSketch { line_strength: 5 },
            Operation::Halftone { dot_size: 10 },
        ]
    }

    #[test]
    fn tonal_parameter_bounds_are_checked_before_decode() {
        let invalid = [
            (Operation::Gamma { hundredths: 19 }, "Gamma"),
            (Operation::Gamma { hundredths: 301 }, "Gamma"),
            (Operation::HueShift { degrees: -181 }, "Hue"),
            (Operation::HueShift { degrees: 181 }, "Hue"),
            (Operation::Vignette { size: 9 }, "Vignette"),
            (Operation::Vignette { size: 101 }, "Vignette"),
            (Operation::FilmGrain { amount: 0, seed: 1 }, "Film grain"),
            (
                Operation::FilmGrain {
                    amount: 101,
                    seed: 1,
                },
                "Film grain",
            ),
            (Operation::PencilSketch { line_strength: 0 }, "Pencil"),
            (Operation::PencilSketch { line_strength: 11 }, "Pencil"),
            (Operation::Halftone { dot_size: 3 }, "Halftone"),
            (Operation::Halftone { dot_size: 41 }, "Halftone"),
        ];
        for (operation, prefix) in invalid {
            let error = process_bytes(
                b"not an image",
                &Options {
                    operation,
                    ..Options::default()
                },
                &AtomicBool::new(false),
            )
            .err()
            .expect("invalid control");
            assert!(error.starts_with(prefix), "{error}");
        }
        for operation in operations() {
            let error = process_bytes(
                b"not an image",
                &Options {
                    operation,
                    effect_strength: 101,
                    ..Options::default()
                },
                &AtomicBool::new(false),
            )
            .err()
            .expect("invalid strength");
            assert!(error.starts_with("Effect strength"), "{error}");
        }
    }

    #[test]
    fn cancelled_and_malformed_tonal_inputs_preserve_pixels() {
        let pixels = vec![[4, 27, 219, 123]];
        for operation in operations() {
            for (width, height, cancel) in [
                (1, 1, true),
                (2, 1, false),
                (0, 1, false),
                (usize::MAX, 2, false),
                (16_384, 16_384, false),
            ] {
                let mut image = Rgba8 {
                    width,
                    height,
                    data: pixels.clone(),
                };
                assert!(
                    effects::apply_with_strength(
                        &mut image,
                        &operation,
                        100,
                        &AtomicBool::new(cancel)
                    )
                    .is_err()
                );
                assert_eq!(image.data, pixels);
            }
        }
    }

    #[test]
    fn tonal_effects_keep_alpha_and_strength_zero_keeps_hidden_rgb() {
        let pixels = vec![
            [19, 83, 219, 0],
            [7, 53, 199, 1],
            [111, 222, 13, 128],
            [253, 4, 187, 255],
        ];
        for operation in operations() {
            for strength in [0, 37, 100] {
                let mut image = Rgba8 {
                    width: 2,
                    height: 2,
                    data: pixels.clone(),
                };
                effects::apply_with_strength(
                    &mut image,
                    &operation,
                    strength,
                    &AtomicBool::new(false),
                )
                .expect("valid effect");
                assert_eq!(
                    image.data.iter().map(|p| p[3]).collect::<Vec<_>>(),
                    vec![0, 1, 128, 255]
                );
                if strength == 0 {
                    assert_eq!(image.data, pixels);
                }
                assert_eq!(
                    image.data[0],
                    if strength == 37 { [0; 4] } else { pixels[0] }
                );
            }
        }
    }

    #[test]
    fn neutral_gamma_hue_and_vignette_preserve_visible_channel_ramp() {
        let pixels: Vec<_> = (0..=255).map(|i| [i, 255 - i, i / 2, 173]).collect();
        for operation in [
            Operation::Gamma { hundredths: 100 },
            Operation::HueShift { degrees: 0 },
            Operation::Vignette { size: 100 },
        ] {
            let mut image = Rgba8 {
                width: 16,
                height: 16,
                data: pixels.clone(),
            };
            effects::apply_with_strength(&mut image, &operation, 100, &AtomicBool::new(false))
                .expect("neutral effect");
            assert_eq!(image.data, pixels);
        }
        assert_eq!(hue([255, 0, 0, 123], 120), [0, 255, 0, 123]);
        assert_eq!(hue([255, 0, 0, 123], -120), [0, 0, 255, 123]);
    }

    #[test]
    fn grain_is_reproducible_seeded_and_monochrome() {
        let pixels = vec![[120, 125, 130, 200]; 64];
        let render = |seed| {
            let mut image = Rgba8 {
                width: 8,
                height: 8,
                data: pixels.clone(),
            };
            effects::apply_with_strength(
                &mut image,
                &Operation::FilmGrain { amount: 25, seed },
                100,
                &AtomicBool::new(false),
            )
            .expect("valid grain");
            image.data
        };
        let first = render(u32::MAX);
        assert_eq!(first, render(u32::MAX));
        assert_ne!(first, render(0));
        for pixel in first {
            assert_eq!(pixel[1] - pixel[0], 5);
            assert_eq!(pixel[2] - pixel[1], 5);
        }
    }
}
