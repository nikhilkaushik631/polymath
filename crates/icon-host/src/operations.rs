use crate::{
    WORKER_FLAG, process,
    protocol::{self, Header, Operation, Received, Request},
    types::*,
};
use icon_core::{Options, Raster, Route, Scene, Source};
use std::{
    io::{Read, Write},
    process::Command,
    sync::Arc,
    time::Duration,
};
pub struct NormalizedResult {
    pub scene: Scene,
    pub metrics: Vec<Metrics>,
}
fn map_svg(e: svg_core::Error) -> icon_core::Error {
    error(&e.class, &e.message)
}
fn run_request<W: Write + Send + 'static>(
    request: Request,
    executables: &Executables,
    out: W,
    cancel: Cancellation,
) -> Result<(Received<W>, Metrics)> {
    let budget = if matches!(request.header.operation, Operation::Export { .. }) {
        Duration::from_secs(60)
    } else {
        Duration::from_secs(20)
    };
    let (prefix, body) = request.parts()?;
    let mut command = Command::new(&executables.icon);
    command.arg(WORKER_FLAG);
    let rc = Arc::clone(&cancel);
    process::run(
        &mut command,
        prefix,
        body,
        move |stdout| protocol::read_response(stdout, out, &request, rc.as_ref()),
        cancel,
        budget,
        &mut |_, _| {},
    )
}
fn request(ticket: Ticket, operation: Operation, bytes: Vec<u8>) -> Result<Request> {
    let r = Request {
        header: Header {
            ticket,
            operation,
            body_bytes: bytes.len(),
        },
        body: bytes.into(),
    };
    r.validate()?;
    Ok(r)
}
pub fn normalize_owned(
    ticket: Ticket,
    source: NativeSource,
    executables: &Executables,
    cancel: Cancellation,
) -> Result<NormalizedResult> {
    check(cancel.as_ref())?;
    match source {
        NativeSource::Scene(scene) => {
            scene.info().validate()?;
            Ok(NormalizedResult {
                scene,
                metrics: vec![],
            })
        }
        NativeSource::Text(text) => {
            text.validate()?;
            let bytes = protocol::json(&text, 4096)?;
            let mut command = Command::new(&executables.text);
            let cc = Arc::clone(&cancel);
            let (glyph, metrics) = process::run(
                &mut command,
                bytes,
                Arc::from([]),
                move |stdout| {
                    let mut raw = Vec::new();
                    stdout
                        .take(icon_core::MAX_TEXT_FRAME_BYTES as u64 + 1)
                        .read_to_end(&mut raw)
                        .map_err(|_| protocol::io_error())?;
                    check(cc.as_ref())?;
                    icon_core::decode_text_frame(&raw)
                },
                Arc::clone(&cancel),
                Duration::from_secs(10),
                &mut |_, _| {},
            )?;
            check(cancel.as_ref())?;
            let scene = Scene::from_source(
                Source::RenderedText {
                    source: text,
                    glyph,
                },
                &NoText,
                &|| cancel(),
            )?;
            Ok(NormalizedResult {
                scene,
                metrics: vec![metrics],
            })
        }
        NativeSource::Svg(source) => {
            let options = svg_core::Options {
                remove_comments: false,
                remove_metadata: false,
                remove_title_desc: false,
                remove_editor_data: false,
                remove_empty_groups: false,
                collapse_whitespace: false,
                remove_dimensions: false,
                precision: svg_core::Precision::Off,
                scale: 1,
                custom_width: None,
                preview_background: svg_core::PreviewBackground::Transparent,
            };
            let r = svg_host::compute_owned(
                svg_host::Ticket {
                    instance: ticket.instance,
                    revision: ticket.revision,
                    generation: ticket.generation,
                },
                svg_host::ComputeRequest {
                    route: "svg-tools".into(),
                    source,
                    options,
                    preview_edge: 1024,
                },
                &executables.icon,
                Arc::clone(&cancel),
            )
            .map_err(map_svg)?;
            check(cancel.as_ref())?;
            let m = &r.response.metadata;
            let raster = Raster::new(m.body_width, m.body_height, r.response.output)?;
            let aspect = m.dimensions.intrinsic_width / m.dimensions.intrinsic_height;
            let scene = Scene::from_source(Source::Image(raster), &NoText, &|| cancel())?
                .with_image_aspect(aspect)?;
            let mut notes = m.diagnostics.clone();
            notes.truncate(15);
            notes.push(
                "SVG is rendered into an immutable image master using the isolated SVG worker."
                    .into(),
            );
            let scene = scene.with_notes(notes)?;
            let metrics = Metrics {
                child_pid: r.metrics.child_pid,
                peak_sampled_rss: r.metrics.peak_sampled_rss,
                memory_samples: r.metrics.memory_samples,
                elapsed: r.metrics.elapsed,
                child_reaped: r.metrics.child_reaped,
            };
            Ok(NormalizedResult {
                scene,
                metrics: vec![metrics],
            })
        }
        NativeSource::Encoded(bytes) => {
            decode_request(ticket, Operation::Decode, bytes, executables, cancel)
        }
        NativeSource::Raster(r) => {
            let r = Raster::new(r.width, r.height, r.rgba)?;
            decode_request(
                ticket,
                Operation::Normalize {
                    width: r.width,
                    height: r.height,
                },
                r.rgba,
                executables,
                cancel,
            )
        }
    }
}
fn decode_request(
    ticket: Ticket,
    operation: Operation,
    bytes: Vec<u8>,
    executables: &Executables,
    cancel: Cancellation,
) -> Result<NormalizedResult> {
    let r = request(ticket, operation, bytes)?;
    let (received, metrics) = run_request(r, executables, Vec::new(), cancel)?;
    let scene = Scene::from_normalized(
        received.header.scene.ok_or_else(protocol::io_error)?,
        received.output,
    )?;
    Ok(NormalizedResult {
        scene,
        metrics: vec![metrics],
    })
}
pub fn prepare_owned(
    ticket: Ticket,
    route: Route,
    source: NativeSource,
    options: Options,
    preview_edge: u32,
    executables: &Executables,
    cancel: Cancellation,
) -> Result<PreparedResult> {
    options.validate()?;
    if preview_edge == 0 || preview_edge > 640 {
        return Err(error("preview-limit", "Preview edge must be 1 to 640."));
    }
    let normalized = normalize_owned(ticket, source, executables, Arc::clone(&cancel))?;
    let scene = normalized.scene;
    let r = request(
        ticket,
        Operation::Prepare {
            route,
            options: options.clone(),
            scene: scene.info().clone(),
            edge: preview_edge,
        },
        scene.raster().rgba.clone(),
    )?;
    let (received, metrics) = run_request(r, executables, Vec::new(), cancel)?;
    let metadata = received.header.prepared.ok_or_else(protocol::io_error)?;
    let preview = Raster::new(
        received.header.width,
        received.header.height,
        received.output,
    )?;
    let snapshot = Snapshot {
        scene,
        route,
        options,
        digest: metadata.recipe_sha256.clone(),
    };
    let mut phases = normalized.metrics;
    phases.push(metrics);
    Ok(PreparedResult {
        snapshot,
        metadata,
        preview,
        metrics: phases,
    })
}
pub fn preview_owned(
    ticket: Ticket,
    snapshot: &Snapshot,
    target: PreviewTarget,
    executables: &Executables,
    cancel: Cancellation,
) -> Result<PreviewResult> {
    let entries = describe(snapshot.route, &snapshot.scene, &snapshot.options)?.entries;
    protocol::preview_edge(snapshot.route, &snapshot.options, &entries, target)?;
    let r = request(
        ticket,
        Operation::Preview {
            route: snapshot.route,
            options: snapshot.options.clone(),
            scene: snapshot.scene.info().clone(),
            target,
            expected_digest: snapshot.digest.clone(),
        },
        snapshot.scene.raster().rgba.clone(),
    )?;
    let (received, metrics) = run_request(r, executables, Vec::new(), cancel)?;
    Ok(PreviewResult {
        preview: Raster::new(
            received.header.width,
            received.header.height,
            received.output,
        )?,
        metrics,
    })
}
pub fn export_owned<W: Write + Send + 'static>(
    ticket: Ticket,
    snapshot: &Snapshot,
    format: ExportFormat,
    executables: &Executables,
    output: W,
    cancel: Cancellation,
) -> Result<ExportResult<W>> {
    let allowed = match format {
        ExportFormat::Ico => snapshot.route == Route::ImageToIco,
        ExportFormat::Package => snapshot.route != Route::ImageToIco,
        ExportFormat::Manifest => matches!(snapshot.route, Route::Favicon | Route::TextFavicon),
    };
    if !allowed {
        return Err(error(
            "output-kind",
            "This output is not included in the selected icon workspace.",
        ));
    }
    let r = request(
        ticket,
        Operation::Export {
            route: snapshot.route,
            options: snapshot.options.clone(),
            scene: snapshot.scene.info().clone(),
            format,
            expected_digest: snapshot.digest.clone(),
        },
        snapshot.scene.raster().rgba.clone(),
    )?;
    let (received, metrics) = run_request(r, executables, output, cancel)?;
    Ok(ExportResult {
        output: received.output,
        bytes: received.bytes,
        sha256: received.sha256,
        metrics,
    })
}
