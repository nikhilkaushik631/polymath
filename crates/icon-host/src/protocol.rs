use crate::types::*;
use icon_core::{Options, Route, SceneInfo};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::sync::Arc;
pub(crate) const META_LIMIT: usize = 64 * 1024;
pub(crate) const BODY_LIMIT: usize = 64 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"PMICO2\r\n";
// An external tag lets serde deserialize each typed variant directly. Internal
// tagging buffers floats through serde Content, which cannot interpret the
// arbitrary-precision number representation enabled by the full application.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Operation {
    Decode,
    Normalize {
        width: u32,
        height: u32,
    },
    Prepare {
        route: Route,
        options: Options,
        scene: SceneInfo,
        edge: u32,
    },
    Preview {
        route: Route,
        options: Options,
        scene: SceneInfo,
        target: PreviewTarget,
        expected_digest: String,
    },
    Export {
        route: Route,
        options: Options,
        scene: SceneInfo,
        format: ExportFormat,
        expected_digest: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Header {
    pub ticket: Ticket,
    pub operation: Operation,
    pub body_bytes: usize,
}
#[derive(Clone)]
pub(crate) struct Request {
    pub header: Header,
    pub body: Arc<[u8]>,
}
impl Request {
    pub fn validate(&self) -> Result<()> {
        self.header.validate()?;
        if self.body.len() != self.header.body_bytes {
            return Err(error(
                "protocol",
                "Icon request body does not match its header.",
            ));
        }
        Ok(())
    }
    pub fn parts(&self) -> Result<(Vec<u8>, Arc<[u8]>)> {
        self.validate()?;
        let header = json(&self.header, META_LIMIT)?;
        let mut prefix = MAGIC.to_vec();
        prefix.extend_from_slice(&(header.len() as u32).to_le_bytes());
        prefix.extend(header);
        Ok((prefix, Arc::clone(&self.body)))
    }
}
impl Header {
    fn validate(&self) -> Result<()> {
        let limit = match &self.operation {
            Operation::Decode => icon_core::MAX_INPUT_BYTES,
            Operation::Normalize { width, height } => {
                if *width == 0
                    || *height == 0
                    || *width > icon_core::MAX_INPUT_EDGE
                    || *height > icon_core::MAX_INPUT_EDGE
                    || u64::from(*width) * u64::from(*height) > icon_core::MAX_INPUT_PIXELS
                {
                    return Err(error("pixel-limit", "Raster source exceeds icon limits."));
                }
                let n = *width as usize * *height as usize * 4;
                if n != self.body_bytes {
                    return Err(error(
                        "protocol",
                        "Raster byte length does not match dimensions.",
                    ));
                }
                n
            }
            Operation::Prepare {
                options,
                scene,
                edge,
                ..
            } => {
                options.validate()?;
                if *edge == 0 || *edge > 640 {
                    return Err(error("preview-limit", "Preview edge must be 1 to 640."));
                }
                scene.rgba_bytes()?
            }
            Operation::Preview {
                options,
                scene,
                expected_digest,
                ..
            }
            | Operation::Export {
                options,
                scene,
                expected_digest,
                ..
            } => {
                options.validate()?;
                if !valid_hash(expected_digest) {
                    return Err(error(
                        "stale",
                        "Icon operation requires its accepted recipe digest.",
                    ));
                }
                scene.rgba_bytes()?
            }
        };
        if self.body_bytes > limit || self.body_bytes > BODY_LIMIT {
            return Err(error(
                "input-limit",
                "Icon request exceeds its bounded source length.",
            ));
        }
        if matches!(
            self.operation,
            Operation::Prepare { .. } | Operation::Preview { .. } | Operation::Export { .. }
        ) && self.body_bytes != limit
        {
            return Err(error(
                "protocol",
                "Icon scene pixels do not match their header.",
            ));
        }
        Ok(())
    }
}
pub(crate) fn read_request(mut input: impl Read) -> Result<Request> {
    let mut magic = [0; 8];
    input.read_exact(&mut magic).map_err(|_| io_error())?;
    if &magic != MAGIC {
        return Err(io_error());
    }
    let n = read_u32(&mut input)? as usize;
    if n == 0 || n > META_LIMIT {
        return Err(io_error());
    }
    let mut b = vec![0; n];
    input.read_exact(&mut b).map_err(|_| io_error())?;
    let header: Header = serde_json::from_slice(&b).map_err(|_| io_error())?;
    header.validate()?;
    let mut body = vec![0; header.body_bytes];
    input.read_exact(&mut body).map_err(|_| io_error())?;
    let mut tail = [0; 1];
    if input.read(&mut tail).map_err(|_| io_error())? != 0 {
        return Err(io_error());
    }
    let request = Request {
        header,
        body: body.into(),
    };
    request.validate()?;
    Ok(request)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ResponseHeader {
    pub ticket: Ticket,
    pub scene: Option<SceneInfo>,
    pub prepared: Option<PreparedMetadata>,
    pub width: u32,
    pub height: u32,
    pub body_kind: BodyKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum BodyKind {
    Scene,
    Rgba,
    Ico,
    Zip,
    Manifest,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
enum Terminal {
    Complete { bytes: usize, sha256: String },
    Failed { error: icon_core::Error },
}
pub(crate) struct Received<W> {
    pub header: ResponseHeader,
    pub output: W,
    pub bytes: usize,
    pub sha256: String,
}
pub(crate) struct Stream<W> {
    out: W,
    bytes: usize,
    hash: Sha256,
    limit: usize,
    header: bool,
}
impl<W: Write> Stream<W> {
    pub fn new(mut out: W) -> Result<Self> {
        out.write_all(MAGIC).map_err(|_| io_error())?;
        Ok(Self {
            out,
            bytes: 0,
            hash: Sha256::new(),
            limit: 0,
            header: false,
        })
    }
    pub fn metadata(&mut self, h: &ResponseHeader) -> Result<()> {
        if self.header {
            return Err(io_error());
        }
        self.limit = body_limit(h)?;
        frame(&mut self.out, 1, &json(h, META_LIMIT)?)?;
        self.header = true;
        Ok(())
    }
    pub fn finish(mut self, result: Result<()>) -> Result<()> {
        let terminal = match result {
            Ok(()) => {
                if !self.header {
                    return Err(io_error());
                }
                Terminal::Complete {
                    bytes: self.bytes,
                    sha256: format!("{:x}", self.hash.finalize()),
                }
            }
            Err(e) => Terminal::Failed { error: e },
        };
        frame(&mut self.out, 3, &json(&terminal, 8192)?)?;
        self.out.flush().map_err(|_| io_error())
    }
}
impl<W: Write> Write for Stream<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if !self.header || self.bytes.saturating_add(b.len()) > self.limit {
            return Err(std::io::Error::other("icon output limit"));
        }
        for c in b.chunks(64 * 1024) {
            frame(&mut self.out, 2, c).map_err(|_| std::io::Error::other("icon pipe"))?;
            self.hash.update(c);
            self.bytes += c.len();
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}
fn body_limit(h: &ResponseHeader) -> Result<usize> {
    match h.body_kind {
        BodyKind::Scene => h.scene.as_ref().ok_or_else(io_error)?.rgba_bytes(),
        BodyKind::Rgba => {
            if h.width == 0 || h.height == 0 || h.width > 640 || h.height > 640 {
                return Err(io_error());
            }
            Ok(h.width as usize * h.height as usize * 4)
        }
        BodyKind::Ico => Ok(icon_core::MAX_ENTRY_BYTES),
        BodyKind::Zip => Ok(icon_core::MAX_PACKAGE_BYTES as usize),
        BodyKind::Manifest => Ok(META_LIMIT),
    }
}
pub(crate) fn read_response<W: Write>(
    mut input: impl Read,
    mut out: W,
    request: &Request,
    cancel: &dyn Fn() -> bool,
) -> Result<Received<W>> {
    let mut magic = [0; 8];
    input.read_exact(&mut magic).map_err(|_| io_error())?;
    if &magic != MAGIC {
        return Err(io_error());
    }
    let mut header = None;
    let mut count = 0usize;
    let mut digest = Sha256::new();
    let mut limit = 0;
    loop {
        check(cancel)?;
        let mut kind = [0];
        input.read_exact(&mut kind).map_err(|_| io_error())?;
        let n = read_u32(&mut input)? as usize;
        let max = match kind[0] {
            1 => META_LIMIT,
            2 => 64 * 1024,
            3 => 8192,
            _ => return Err(io_error()),
        };
        if n > max {
            return Err(io_error());
        }
        let mut b = vec![0; n];
        input.read_exact(&mut b).map_err(|_| io_error())?;
        match kind[0] {
            1 => {
                if header.is_some() || count != 0 {
                    return Err(io_error());
                }
                let h: ResponseHeader = serde_json::from_slice(&b).map_err(|_| io_error())?;
                validate_response(&h, request)?;
                limit = body_limit(&h)?;
                header = Some(h);
            }
            2 => {
                if header.is_none() || n == 0 || count.saturating_add(n) > limit {
                    return Err(error(
                        "output-limit",
                        "Icon worker exceeded the accepted output size.",
                    ));
                }
                out.write_all(&b)
                    .map_err(|_| error("write", "Could not write the complete icon output."))?;
                digest.update(&b);
                count += n;
            }
            3 => {
                let t: Terminal = serde_json::from_slice(&b).map_err(|_| io_error())?;
                let mut tail = [0];
                if input.read(&mut tail).map_err(|_| io_error())? != 0 {
                    return Err(io_error());
                }
                check(cancel)?;
                return match t {
                    Terminal::Failed { error: e } => {
                        if e.class.is_empty() || e.class.len() > 128 || e.message.len() > 4096 {
                            return Err(io_error());
                        }
                        Err(e)
                    }
                    Terminal::Complete { bytes, sha256 } => {
                        let h = header.ok_or_else(io_error)?;
                        if bytes != count
                            || sha256 != format!("{:x}", digest.finalize())
                            || matches!(h.body_kind, BodyKind::Scene | BodyKind::Rgba)
                                && count != limit
                        {
                            return Err(io_error());
                        }
                        out.flush()
                            .map_err(|_| error("write", "Could not finish the icon output."))?;
                        Ok(Received {
                            header: h,
                            output: out,
                            bytes,
                            sha256,
                        })
                    }
                };
            }
            _ => return Err(io_error()),
        }
    }
}
fn validate_response(h: &ResponseHeader, r: &Request) -> Result<()> {
    if h.ticket != r.header.ticket {
        return Err(error(
            "stale",
            "Icon worker returned a different request ticket.",
        ));
    }
    match &r.header.operation {
        Operation::Decode | Operation::Normalize { .. } => {
            if h.body_kind != BodyKind::Scene || h.prepared.is_some() {
                return Err(io_error());
            }
            let s = h.scene.as_ref().ok_or_else(io_error)?;
            s.validate()?;
            if !matches!(s.kind, icon_core::SceneKind::Image)
                || h.width != s.width
                || h.height != s.height
            {
                return Err(io_error());
            }
        }
        Operation::Prepare {
            route,
            options,
            scene,
            edge: _,
        }
        | Operation::Preview {
            route,
            options,
            scene,
            target: _,
            expected_digest: _,
        }
        | Operation::Export {
            route,
            options,
            scene,
            format: _,
            expected_digest: _,
        } => {
            let s = icon_core::Scene::from_normalized(scene.clone(), r.body.to_vec())?;
            let expected = describe(*route, &s, options)?;
            if h.scene.is_some() || h.prepared.as_ref() != Some(&expected) {
                return Err(error(
                    "protocol",
                    "Icon worker returned inconsistent recipe metadata.",
                ));
            }
            let (kind, dimensions) = match &r.header.operation {
                Operation::Prepare { edge, .. } => (BodyKind::Rgba, Some((*edge, *edge))),
                Operation::Preview { target, .. } => {
                    let edge = preview_edge(*route, options, &expected.entries, *target)?;
                    (BodyKind::Rgba, Some((edge, edge)))
                }
                Operation::Export { format, .. } => (
                    match format {
                        ExportFormat::Ico => BodyKind::Ico,
                        ExportFormat::Package => BodyKind::Zip,
                        ExportFormat::Manifest => BodyKind::Manifest,
                    },
                    None,
                ),
                _ => return Err(io_error()),
            };
            if h.body_kind != kind
                || dimensions.is_some_and(|d| d != (h.width, h.height))
                || dimensions.is_none() && (h.width != 0 || h.height != 0)
            {
                return Err(io_error());
            }
        }
    }
    Ok(())
}
pub(crate) fn preview_edge(
    route: Route,
    options: &Options,
    entries: &[icon_core::EntrySpec],
    target: PreviewTarget,
) -> Result<u32> {
    match target {
        PreviewTarget::Entry(i) => entries
            .get(i)
            .and_then(|e| e.edge)
            .map(|e| e.min(640))
            .ok_or_else(|| error("entry", "Choose an existing image member.")),
        PreviewTarget::IcoFrame(n) => {
            let sizes: &[u16] = if route == Route::ImageToIco {
                options.sizes.as_slice()
            } else if matches!(route, Route::Favicon | Route::TextFavicon) {
                &[16, 32, 48]
            } else {
                &[]
            };
            if sizes.contains(&n) {
                Ok(n as u32)
            } else {
                Err(error(
                    "entry",
                    "This ICO frame does not belong to the accepted output.",
                ))
            }
        }
        PreviewTarget::Appearance(n) => {
            let allowed: &[u16] = if route == Route::AppIcon {
                &[29, 40, 60, 120, 180]
            } else {
                &[16, 32, 48, 96, 180]
            };
            if allowed.contains(&n) {
                Ok(n as u32)
            } else {
                Err(error("entry", "Choose an available appearance sample."))
            }
        }
    }
}
fn frame(out: &mut impl Write, kind: u8, b: &[u8]) -> Result<()> {
    out.write_all(&[kind])
        .and_then(|_| out.write_all(&(b.len() as u32).to_le_bytes()))
        .and_then(|_| out.write_all(b))
        .map_err(|_| io_error())
}
fn read_u32(r: &mut impl Read) -> Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b).map_err(|_| io_error())?;
    Ok(u32::from_le_bytes(b))
}
pub(crate) fn json(v: &impl Serialize, limit: usize) -> Result<Vec<u8>> {
    struct B(Vec<u8>, usize);
    impl Write for B {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if self.0.len().saturating_add(b.len()) > self.1 {
                return Err(std::io::Error::other("limit"));
            }
            self.0.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut b = B(Vec::new(), limit);
    serde_json::to_writer(&mut b, v)
        .map_err(|_| error("protocol-limit", "Icon JSON exceeds its bounded length."))?;
    Ok(b.0)
}
fn valid_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub(crate) fn io_error() -> icon_core::Error {
    error(
        "protocol",
        "Icon worker returned incomplete or invalid framed data.",
    )
}
