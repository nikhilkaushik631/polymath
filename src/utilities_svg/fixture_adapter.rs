//! TEST ONLY: deterministic core fixture construction and exact-byte checks.
//! Never register this adapter outside the cfg(test) component test module.
use super::super::model::*;
use polymath_svg_tools as svg_core;
use std::{io::Write, sync::Arc};
pub struct Retained {
    pub source: Ticket,
    pub handle: u64,
    pub prepared: svg_core::Prepared,
}
pub fn prepare(
    intent: Intent,
    handle: u64,
    control: &dyn svg_core::Control,
) -> Result<(Ticket, PreparedView, Retained), svg_core::Error> {
    let Intent::Prepare {
        ticket,
        route,
        source,
        filename,
        options,
    } = intent
    else {
        return Err(svg_core::Error::new("request", "Expected SVG preparation."));
    };
    let prepared = svg_core::prepare(route.id(), &source, &options, control)?;
    let raster = prepared.preview(PREVIEW_EDGE, control)?;
    let view = PreparedView {
        handle,
        svg: Arc::from(prepared.optimized_svg.as_str()),
        inspection: prepared.inspection.clone(),
        dimensions: prepared.dimensions.clone(),
        diagnostics: prepared.diagnostics.clone(),
        width: raster.width,
        height: raster.height,
        rgba: raster.rgba,
        svg_filename: prepared.filename(&filename, false),
        png_filename: prepared.filename(&filename, true),
    };
    Ok((
        ticket,
        view,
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
    writer: &mut dyn Write,
    control: &dyn svg_core::Control,
) -> Result<(), svg_core::Error> {
    let Intent::Save {
        source,
        handle,
        format,
        ..
    } = intent
    else {
        return Err(svg_core::Error::new(
            "request",
            "Expected an explicit save request.",
        ));
    };
    if *source != retained.source || *handle != retained.handle {
        return Err(svg_core::Error::new(
            "stale",
            "Update the SVG result before saving.",
        ));
    }
    if control.cancelled() {
        return Err(svg_core::Error::new(
            "cancelled",
            "SVG export was cancelled.",
        ));
    }
    match format {
        Format::Png => retained.prepared.encode_png(writer, control)?,
        Format::Svg => {
            for chunk in retained.prepared.optimized_svg.as_bytes().chunks(64 * 1024) {
                if control.cancelled() {
                    return Err(svg_core::Error::new(
                        "cancelled",
                        "SVG export was cancelled.",
                    ));
                }
                writer.write_all(chunk).map_err(|_| {
                    svg_core::Error::new("write", "Could not write the new SVG file.")
                })?;
            }
        }
    }
    if control.cancelled() {
        return Err(svg_core::Error::new(
            "cancelled",
            "SVG export was cancelled.",
        ));
    }
    Ok(())
}
