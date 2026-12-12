//! Owned local SVG child jobs. This crate never selects paths or publishes outputs.
mod compute;
mod inspection;
mod permit;
mod protocol;
mod supervisor;
pub use compute::{ComputeRequest, compute_owned};
pub use inspection::Inspection;
pub use permit::{ChildPermit, MAX_QUEUE_WAIT, acquire_render_slot};
pub use protocol::{BodyKind, Dimensions, Metadata, Operation, Received, Ticket, sha256};
use protocol::{Result, Stream, error};
use std::io::{Read, Write};
pub use supervisor::{
    Cancellation, Completion, Metrics, PreparedJob, run_owned, run_owned_observed,
};
pub const WORKER_FLAG: &str = "--polymath-svg-worker-v1";

/// Dispatch before GUI, app initialization, document reopening or agent-server startup.
/// The only request channel is inherited stdin; no source/path is passed in argv.
pub fn serve(input: impl Read, output: impl Write) -> Result<()> {
    let mut stream = Stream::new(output)?;
    let result = (|| {
        let input = protocol::read_input(input)?;
        let prepared = svg_core::prepare(&input.route, &input.source, &input.options, &|| false)?;
        let digest = protocol::sha256(prepared.optimized_svg.as_bytes());
        if let Operation::Png {
            expected_svg_sha256,
        } = &input.operation
        {
            if *expected_svg_sha256 != digest {
                return Err(error(
                    "stale",
                    "The prepared SVG changed; update its preview before exporting.",
                ));
            }
        }
        let dimensions = Dimensions {
            intrinsic_width: prepared.dimensions.intrinsic_width,
            intrinsic_height: prepared.dimensions.intrinsic_height,
            png_width: prepared.dimensions.png_width,
            png_height: prepared.dimensions.png_height,
        };
        let inspection = Inspection::try_from(&prepared.inspection)?;
        match input.operation {
            Operation::Prepare { preview_edge } => {
                let raster = prepared.preview(preview_edge, &|| false)?;
                stream.metadata(&Metadata {
                    ticket: input.ticket,
                    body_kind: BodyKind::Rgba,
                    body_width: raster.width,
                    body_height: raster.height,
                    svg_sha256: digest,
                    svg: Some(prepared.optimized_svg),
                    dimensions,
                    inspection,
                    diagnostics: prepared.diagnostics,
                })?;
                stream
                    .write_all(&raster.rgba)
                    .map_err(|_| protocol::io_error())?;
            }
            Operation::Png { .. } => {
                stream.metadata(&Metadata {
                    ticket: input.ticket,
                    body_kind: BodyKind::Png,
                    body_width: dimensions.png_width,
                    body_height: dimensions.png_height,
                    svg_sha256: digest,
                    svg: None,
                    dimensions,
                    inspection,
                    diagnostics: prepared.diagnostics.clone(),
                })?;
                prepared.encode_png(&mut stream, &|| false)?;
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => stream.complete(),
        Err(e) => stream.failed(e),
    }
}
#[cfg(test)]
mod tests;
