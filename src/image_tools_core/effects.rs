//! Original deterministic pixel rules for Polymath's five basic image effects.
//! Arithmetic acts on decoded 8-bit encoded sRGB, not linear-light luminance.
//! Alpha, including fully transparent pixels, is never modified by an effect.
use super::{Operation, Rgba8, cancelled, dimensions};
use std::sync::atomic::AtomicBool;

pub(super) fn validate(operation: &Operation) -> Result<(), String> {
    if let Operation::Posterize { levels } = operation
        && !(2..=256).contains(levels)
    {
        return Err("Posterize levels must be between 2 and 256 per color channel.".into());
    }
    Ok(())
}

/// Rec.709 weights applied to encoded sRGB channels; nearest integer, ties up.
fn luma(pixel: &[u8; 4]) -> u8 {
    ((2126 * u32::from(pixel[0]) + 7152 * u32::from(pixel[1]) + 722 * u32::from(pixel[2]) + 5000)
        / 10_000) as u8
}

pub(super) fn apply(
    image: &mut Rgba8,
    operation: &Operation,
    cancel: &AtomicBool,
) -> Result<(), String> {
    validate(operation)?;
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
    ) {
        return Err("Choose a supported pixel effect.".into());
    }
    for row in image.data.chunks_mut(image.width) {
        cancelled(cancel)?;
        for pixel in row {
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
        }
    }
    cancelled(cancel)
}
