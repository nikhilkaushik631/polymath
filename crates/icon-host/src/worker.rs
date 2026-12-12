use crate::{
    protocol::{self, BodyKind, Operation, ResponseHeader, Stream},
    types::*,
};
use icon_core::{Raster, Scene, Source};
use std::io::{Cursor, Read, Write};
pub type AvifDecoder = dyn Fn(&[u8]) -> Result<Raster>;
fn is_avif(bytes: &[u8]) -> bool {
    bytes.len() >= 12
        && &bytes[4..8] == b"ftyp"
        && (matches!(&bytes[8..12], b"avif" | b"avis")
            || bytes
                .get(16..bytes.len().min(256))
                .is_some_and(|b| b.chunks_exact(4).any(|v| matches!(v, b"avif" | b"avis"))))
}
pub fn serve(input: impl Read, output: impl Write) -> Result<()> {
    serve_with_decoder(input, output, None)
}
pub fn serve_with_decoder(
    input: impl Read,
    output: impl Write,
    avif: Option<&AvifDecoder>,
) -> Result<()> {
    let mut stream = Stream::new(output)?;
    let result = (|| {
        let request = protocol::read_request(input)?;
        let ticket = request.header.ticket;
        match request.header.operation {
            Operation::Decode => {
                let (bytes, format_notes) = if is_avif(&request.body) {
                    let decoder = avif.ok_or_else(|| {
                        error(
                            "image-format",
                            "AVIF decoding is not connected in this host build.",
                        )
                    })?;
                    (decoder(&request.body)?,vec!["AVIF primary image only; animation frames are not included. Container orientation was already applied.".into()])
                } else {
                    let decoded = icon_core::decode_image(&request.body, &|| false)?;
                    (decoded.raster, decoded.notes)
                };
                let scene = Scene::from_source(Source::Image(bytes), &NoText, &|| false)?
                    .with_notes(format_notes)?;
                write_scene(&mut stream, ticket, scene)?;
            }
            Operation::Normalize { width, height } => {
                let scene = Scene::from_source(
                    Source::Image(Raster::new(width, height, request.body.to_vec())?),
                    &NoText,
                    &|| false,
                )?;
                write_scene(&mut stream, ticket, scene)?;
            }
            operation => {
                let (route, options, info) = match &operation {
                    Operation::Prepare {
                        route,
                        options,
                        scene,
                        ..
                    }
                    | Operation::Preview {
                        route,
                        options,
                        scene,
                        ..
                    }
                    | Operation::Export {
                        route,
                        options,
                        scene,
                        ..
                    } => (*route, options.clone(), scene.clone()),
                    _ => return Err(protocol::io_error()),
                };
                let scene = Scene::from_normalized(info, request.body.to_vec())?;
                let metadata = describe(route, &scene, &options)?;
                if let Operation::Preview {
                    expected_digest, ..
                }
                | Operation::Export {
                    expected_digest, ..
                } = &operation
                {
                    if expected_digest != &metadata.recipe_sha256 {
                        return Err(error(
                            "stale",
                            "Icon recipe changed; update the preview before exporting.",
                        ));
                    }
                }
                let p = icon_core::prepare_scene(route, scene, options.clone(), &|| false)?;
                match operation {
                    Operation::Prepare { edge, .. } => {
                        let raster = p.preview(edge, &|| false)?;
                        write_preview(&mut stream, ticket, metadata, raster)?;
                    }
                    Operation::Preview { target, .. } => {
                        let edge = protocol::preview_edge(route, &options, p.entries(), target)?;
                        let raster = match target {
                            PreviewTarget::Entry(i) => p.preview_entry(i, 640, &|| false)?,
                            _ => p.preview(edge, &|| false)?,
                        };
                        write_preview(&mut stream, ticket, metadata, raster)?;
                    }
                    Operation::Export { format, .. } => {
                        let (kind, bytes) = match format {
                            ExportFormat::Ico => {
                                if route != icon_core::Route::ImageToIco {
                                    return Err(error(
                                        "output-kind",
                                        "ICO-only export belongs to Image to ICO.",
                                    ));
                                }
                                let mut b = Vec::new();
                                p.write_ico(&mut b, &|| false)?;
                                (BodyKind::Ico, b)
                            }
                            ExportFormat::Package => {
                                let b = p
                                    .write_package(Cursor::new(Vec::new()), &|| false)?
                                    .into_inner();
                                (BodyKind::Zip, b)
                            }
                            ExportFormat::Manifest => (
                                BodyKind::Manifest,
                                p.manifest
                                    .as_ref()
                                    .ok_or_else(|| {
                                        error(
                                            "output-kind",
                                            "This icon package has no web manifest.",
                                        )
                                    })?
                                    .as_bytes()
                                    .to_vec(),
                            ),
                        };
                        stream.metadata(&ResponseHeader {
                            ticket,
                            scene: None,
                            prepared: Some(metadata),
                            width: 0,
                            height: 0,
                            body_kind: kind,
                        })?;
                        stream.write_all(&bytes).map_err(|_| protocol::io_error())?;
                    }
                    _ => return Err(protocol::io_error()),
                }
            }
        }
        Ok(())
    })();
    stream.finish(result)
}
fn write_scene<W: Write>(stream: &mut Stream<W>, ticket: Ticket, scene: Scene) -> Result<()> {
    stream.metadata(&ResponseHeader {
        ticket,
        width: scene.info().width,
        height: scene.info().height,
        scene: Some(scene.info().clone()),
        prepared: None,
        body_kind: BodyKind::Scene,
    })?;
    stream
        .write_all(&scene.raster().rgba)
        .map_err(|_| protocol::io_error())
}
fn write_preview<W: Write>(
    stream: &mut Stream<W>,
    ticket: Ticket,
    metadata: PreparedMetadata,
    raster: Raster,
) -> Result<()> {
    stream.metadata(&ResponseHeader {
        ticket,
        scene: None,
        prepared: Some(metadata),
        width: raster.width,
        height: raster.height,
        body_kind: BodyKind::Rgba,
    })?;
    stream
        .write_all(&raster.rgba)
        .map_err(|_| protocol::io_error())
}
