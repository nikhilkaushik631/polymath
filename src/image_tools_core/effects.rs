//! Original deterministic pixel rules and strength blending for image effects.
//! Arithmetic acts on decoded 8-bit encoded sRGB, not linear-light luminance.
//! Point effects preserve alpha; spatial effects define their alpha explicitly.
use super::{Operation, Rgba8, cancelled, dimensions};
use std::sync::atomic::AtomicBool;

pub(super) fn validate(operation: &Operation) -> Result<(), String> {
    if let Operation::Posterize { levels } = operation
        && !(2..=256).contains(levels)
    {
        return Err("Posterize levels must be between 2 and 256 per color channel.".into());
    }
    if let Operation::Blur { radius } = operation
        && !(1..=40).contains(radius)
    {
        return Err("Blur radius must be between 1 and 40 pixels.".into());
    }
    if let Operation::Pixelate { block_size } = operation
        && !(2..=80).contains(block_size)
    {
        return Err("Pixel block size must be between 2 and 80 pixels.".into());
    }
    super::tonal::validate(operation)
}

pub(super) fn validate_strength(strength: u8) -> Result<(), String> {
    if strength > 100 {
        return Err("Effect strength must be between 0 and 100 percent.".into());
    }
    Ok(())
}

/// Blend straight RGBA through integer premultiplied channels. Full-strength
/// endpoints remain exact, including hidden RGB in the original point effects.
pub(super) fn mix(original: [u8; 4], effect: [u8; 4], strength: u8) -> [u8; 4] {
    if strength == 0 {
        return original;
    }
    if strength == 100 {
        return effect;
    }
    let a = u32::from(original[3]) * u32::from(100 - strength);
    let b = u32::from(effect[3]) * u32::from(strength);
    let total = a + b;
    let alpha = (total + 50) / 100;
    if alpha == 0 {
        return [0; 4];
    }
    let mut out = [0, 0, 0, alpha as u8];
    for c in 0..3 {
        out[c] =
            ((u32::from(original[c]) * a + u32::from(effect[c]) * b + total / 2) / total) as u8;
    }
    out
}

/// Rec.709 weights applied to encoded sRGB channels; nearest integer, ties up.
pub(super) fn luma(pixel: &[u8; 4]) -> u8 {
    ((2126 * u32::from(pixel[0]) + 7152 * u32::from(pixel[1]) + 722 * u32::from(pixel[2]) + 5000)
        / 10_000) as u8
}

#[cfg(test)]
pub(super) fn apply(
    image: &mut Rgba8,
    operation: &Operation,
    cancel: &AtomicBool,
) -> Result<(), String> {
    apply_with_strength(image, operation, 100, cancel)
}

pub(super) fn apply_with_strength(
    image: &mut Rgba8,
    operation: &Operation,
    strength: u8,
    cancel: &AtomicBool,
) -> Result<(), String> {
    validate(operation)?;
    validate_strength(strength)?;
    cancelled(cancel)?;
    let width = u32::try_from(image.width).map_err(|_| "Image width exceeds the tool limit.")?;
    let height = u32::try_from(image.height).map_err(|_| "Image height exceeds the tool limit.")?;
    let pixels = dimensions(width, height)?;
    if image.data.len() != pixels {
        return Err("Image pixel data does not match its dimensions.".into());
    }
    if !matches!(
        operation,
        Operation::Grayscale
            | Operation::Invert
            | Operation::Threshold { .. }
            | Operation::Posterize { .. }
            | Operation::Solarize { .. }
            | Operation::Blur { .. }
            | Operation::EdgeDetection
            | Operation::Emboss
            | Operation::Pixelate { .. }
            | Operation::Sharpen
    ) && !super::tonal::handles(operation)
    {
        return Err("Choose a supported pixel effect.".into());
    }
    if strength == 0 {
        return Ok(());
    }
    if super::tonal::handles(operation) {
        return super::tonal::apply(image, operation, strength, cancel);
    }
    if matches!(
        operation,
        Operation::Blur { .. }
            | Operation::EdgeDetection
            | Operation::Emboss
            | Operation::Pixelate { .. }
            | Operation::Sharpen
    ) {
        *image = super::spatial::apply(image, operation, strength, cancel)?;
        return Ok(());
    }
    for row in image.data.chunks_mut(image.width) {
        cancelled(cancel)?;
        for pixel in row {
            let original = *pixel;
            match operation {
                Operation::Grayscale => {
                    let value = luma(pixel);
                    pixel[..3].fill(value);
                }
                Operation::Invert => {
                    for channel in &mut pixel[..3] {
                        *channel = 255 - *channel;
                    }
                }
                Operation::Threshold { cutoff } => {
                    let value = if luma(pixel) >= *cutoff { 255 } else { 0 };
                    pixel[..3].fill(value);
                }
                Operation::Posterize { levels } => {
                    // Quantize to the nearest index, then the nearest 8-bit value
                    // of that evenly spaced level. Endpoints remain 0 and 255.
                    let steps = u32::from(*levels) - 1;
                    for channel in &mut pixel[..3] {
                        let index = (u32::from(*channel) * steps + 127) / 255;
                        *channel = ((index * 255 + steps / 2) / steps) as u8;
                    }
                }
                Operation::Solarize { cutoff } => {
                    for channel in &mut pixel[..3] {
                        if *channel >= *cutoff {
                            *channel = 255 - *channel;
                        }
                    }
                }
                _ => return Err("Choose a supported pixel effect.".into()),
            }
            *pixel = mix(original, *pixel, strength);
        }
    }
    cancelled(cancel)
}
