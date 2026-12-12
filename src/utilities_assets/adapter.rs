//! Explicit worker adapter. Never call preparation or encoding from widget paint.
use super::model::{Format, Intent, PREVIEW_EDGE, PreparedAsset, Route, Ticket};
use polymath_asset_tools as asset_core;
use std::sync::Arc;
pub struct Retained {
    pub source: Ticket,
    pub handle: u64,
    pub prepared: asset_core::Prepared,
}
pub fn resolve_color(route: Route, value: &str) -> Option<[u8; 4]> {
    if route == Route::Placeholder && !value.starts_with('#') {
        return None;
    }
    asset_core::resolve_color(value).ok()
}
pub fn prepare(
    intent: Intent,
    handle: u64,
    control: &dyn asset_core::Control,
) -> Result<(Ticket, PreparedAsset, Retained), String> {
    let Intent::Preview {
        ticket,
        route,
        parameters,
    } = intent
    else {
        return Err("Expected an explicit preview request.".into());
    };
    let request = asset_core::Request::parse(route.id(), &parameters).map_err(|e| e.message)?;
    let prepared = asset_core::prepare(&request, control).map_err(|e| e.message)?;
    let mut raster = prepared
        .preview(PREVIEW_EDGE, control)
        .map_err(|e| e.message)?;
    let transparency = raster.rgba.chunks_exact(4).any(|pixel| pixel[3] != 255);
    // Bounded view-only matte pixels are prepared here, never during painting.
    // Opaque backgrounds can reuse the PNG texture without a redundant allocation.
    let jpeg_rgba = if route == Route::Background && transparency {
        let mut pixels = raster.rgba.clone();
        black_matte(&mut pixels);
        Some(pixels)
    } else {
        None
    };
    let jpeg_matte = if route == Route::Background {
        Some("Black".to_owned())
    } else if matches!(&request,asset_core::Request::Placeholder(options) if options.format==asset_core::Format::Jpg)
    {
        black_matte(&mut raster.rgba);
        Some("Black".to_owned())
    } else {
        None
    };
    let mut notes = prepared.notes.clone();
    let svg_uri = if route == Route::Placeholder {
        match prepared.copy_data_uri() {
            Ok(s) => Some(Arc::<str>::from(s)),
            Err(e) => {
                notes.push(e.message);
                None
            }
        }
    } else {
        None
    };
    let asset = PreparedAsset {
        handle,
        width: prepared.width,
        height: prepared.height,
        preview_width: raster.width,
        preview_height: raster.height,
        rgba: raster.rgba,
        jpeg_rgba,
        css: prepared.css.as_deref().map(Arc::from),
        svg: prepared.svg.as_deref().map(Arc::from),
        svg_uri,
        notes,
        transparency,
        jpeg_matte,
        encoded_bytes: None,
    };
    Ok((
        ticket,
        asset,
        Retained {
            source: ticket,
            handle,
            prepared,
        },
    ))
}
pub fn encode(
    retained: &Retained,
    intent: &Intent,
    control: &dyn asset_core::Control,
    writer: &mut dyn std::io::Write,
    webp: Option<&dyn asset_core::WebpEncoder>,
) -> Result<(), String> {
    let Intent::Save {
        source,
        handle,
        format,
        ..
    } = intent
    else {
        return Err("Expected an explicit save request.".into());
    };
    if *source != retained.source || *handle != retained.handle {
        return Err("Asset changed before export. Update the preview first.".into());
    }
    let format = match format {
        Format::Png => asset_core::Format::Png,
        Format::Jpg => asset_core::Format::Jpg,
        Format::Webp => asset_core::Format::WebP,
        Format::Svg => asset_core::Format::Svg,
    };
    retained
        .prepared
        .encode(format, control, writer, webp)
        .map_err(|e| e.message)
}

fn black_matte(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        for channel in 0..3 {
            pixel[channel] = ((u16::from(pixel[channel]) * u16::from(pixel[3]) + 127) / 255) as u8;
        }
        pixel[3] = 255;
    }
}
