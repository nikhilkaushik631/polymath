use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};
use svg_core::{Error, Options};
pub const MAX_REQUEST: usize = 8 * 1024 * 1024;
pub const MAX_METADATA: usize = 8 * 1024 * 1024;
pub const CHUNK: usize = 64 * 1024;
pub const MAX_PNG: usize = 80 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"PMSVG1\r\n";
const META: u8 = 1;
const DATA: u8 = 2;
const END: u8 = 3;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Operation {
    Prepare { preview_edge: u32 },
    Png { expected_svg_sha256: String },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Input {
    pub ticket: Ticket,
    pub route: String,
    pub source: String,
    pub options: Options,
    pub operation: Operation,
}
impl Input {
    pub fn validate(&self) -> Result<()> {
        svg_core::initial_view(&self.route)?;
        self.options.validate()?;
        if self.source.len() > svg_core::MAX_SOURCE_BYTES {
            return Err(error("source-limit", "SVG source exceeds 1 MiB."));
        }
        match &self.operation {
            Operation::Prepare { preview_edge } if *preview_edge == 0 || *preview_edge > 1024 => {
                return Err(error("preview-limit", "Preview edge must be 1 to 1,024."));
            }
            Operation::Png {
                expected_svg_sha256,
            } if !hash_valid(expected_svg_sha256) => {
                return Err(error(
                    "request",
                    "PNG export requires the exact prepared SVG digest.",
                ));
            }
            _ => {}
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BodyKind {
    Rgba,
    Png,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dimensions {
    pub intrinsic_width: f64,
    pub intrinsic_height: f64,
    pub png_width: u32,
    pub png_height: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Metadata {
    pub ticket: Ticket,
    pub body_kind: BodyKind,
    pub body_width: u32,
    pub body_height: u32,
    pub svg_sha256: String,
    pub svg: Option<String>,
    pub dimensions: Dimensions,
    pub inspection: crate::Inspection,
    pub diagnostics: Vec<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
enum Terminal {
    Complete { bytes: usize, sha256: String },
    Failed { error: Error },
}
pub(crate) fn error(class: &str, message: &str) -> Error {
    Error::new(class, message)
}
pub(crate) fn io_error() -> Error {
    error(
        "protocol",
        "The SVG worker pipe stopped or returned invalid data.",
    )
}
pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hash_valid(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
struct Limited(Vec<u8>, usize);
impl Write for Limited {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.0.len().saturating_add(b.len()) > self.1 {
            return Err(io::Error::other("bounded JSON limit"));
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn json<T: Serialize>(value: &T, limit: usize) -> Result<Vec<u8>> {
    let mut writer = Limited(Vec::new(), limit);
    serde_json::to_writer(&mut writer, value).map_err(|_| {
        error(
            "protocol-limit",
            "SVG worker JSON exceeds its bounded frame.",
        )
    })?;
    Ok(writer.0)
}
pub(crate) fn request(input: &Input) -> Result<Vec<u8>> {
    input.validate()?;
    json(input, MAX_REQUEST)
}
pub(crate) fn read_input(reader: impl Read) -> Result<Input> {
    let mut b = Vec::new();
    reader
        .take((MAX_REQUEST + 1) as u64)
        .read_to_end(&mut b)
        .map_err(|_| io_error())?;
    if b.len() > MAX_REQUEST {
        return Err(error("request-limit", "SVG worker request is too large."));
    }
    let v: Input = serde_json::from_slice(&b)
        .map_err(|_| error("request", "Malformed SVG worker request."))?;
    v.validate()?;
    Ok(v)
}
fn write_frame(w: &mut impl Write, kind: u8, bytes: &[u8]) -> Result<()> {
    let n = u32::try_from(bytes.len()).map_err(|_| io_error())?;
    w.write_all(&[kind])
        .and_then(|_| w.write_all(&n.to_le_bytes()))
        .and_then(|_| w.write_all(bytes))
        .map_err(|_| io_error())
}
pub(crate) struct Stream<W: Write> {
    writer: W,
    digest: Sha256,
    count: usize,
    limit: usize,
    metadata: bool,
    ended: bool,
}
impl<W: Write> Stream<W> {
    pub fn new(mut writer: W) -> Result<Self> {
        writer.write_all(MAGIC).map_err(|_| io_error())?;
        Ok(Self {
            writer,
            digest: Sha256::new(),
            count: 0,
            limit: 0,
            metadata: false,
            ended: false,
        })
    }
    pub fn metadata(&mut self, value: &Metadata) -> Result<()> {
        if self.metadata || self.ended {
            return Err(io_error());
        }
        self.limit = match value.body_kind {
            BodyKind::Png => MAX_PNG,
            BodyKind::Rgba => (value.body_width as usize)
                .checked_mul(value.body_height as usize)
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(io_error)?,
        };
        write_frame(&mut self.writer, META, &json(value, MAX_METADATA)?)?;
        self.metadata = true;
        Ok(())
    }
    pub fn complete(mut self) -> Result<()> {
        if !self.metadata || self.ended {
            return Err(io_error());
        }
        let terminal = Terminal::Complete {
            bytes: self.count,
            sha256: format!("{:x}", self.digest.finalize()),
        };
        write_frame(&mut self.writer, END, &json(&terminal, 4096)?)?;
        self.writer.flush().map_err(|_| io_error())
    }
    pub fn failed(mut self, failure: Error) -> Result<()> {
        if self.ended {
            return Err(io_error());
        }
        self.ended = true;
        write_frame(
            &mut self.writer,
            END,
            &json(&Terminal::Failed { error: failure }, 4096)?,
        )?;
        self.writer.flush().map_err(|_| io_error())
    }
}
impl<W: Write> Write for Stream<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.metadata || self.ended || self.count.saturating_add(bytes.len()) > self.limit {
            return Err(io::Error::other("SVG stream limit"));
        }
        for chunk in bytes.chunks(CHUNK) {
            write_frame(&mut self.writer, DATA, chunk).map_err(|_| io::Error::other("SVG pipe"))?;
            self.digest.update(chunk);
            self.count += chunk.len();
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}
pub struct Received<W> {
    pub metadata: Metadata,
    pub output: W,
    pub bytes: usize,
    pub sha256: String,
}
pub(crate) fn read_response<W: Write>(
    mut reader: impl Read,
    mut output: W,
    input: &Input,
    cancel: &dyn Fn() -> bool,
) -> Result<Received<W>> {
    let mut magic = [0u8; 8];
    reader.read_exact(&mut magic).map_err(|_| io_error())?;
    if &magic != MAGIC {
        return Err(io_error());
    }
    let mut metadata = None;
    let mut count = 0usize;
    let mut digest = Sha256::new();
    let mut limit = 0usize;
    let mut prefix = Vec::with_capacity(24);
    loop {
        if cancel() {
            return Err(error("cancelled", "SVG operation cancelled."));
        }
        let mut header = [0u8; 5];
        reader.read_exact(&mut header).map_err(|_| io_error())?;
        let kind = header[0];
        let n = u32::from_le_bytes([header[1], header[2], header[3], header[4]]) as usize;
        let cap = match kind {
            META => MAX_METADATA,
            DATA => CHUNK,
            END => 4096,
            _ => return Err(io_error()),
        };
        if n > cap {
            return Err(error(
                "protocol-limit",
                "SVG worker frame exceeds its bound.",
            ));
        }
        let mut bytes = vec![0; n];
        reader.read_exact(&mut bytes).map_err(|_| io_error())?;
        match kind {
            META => {
                if metadata.is_some() || count != 0 {
                    return Err(io_error());
                }
                let value: Metadata = serde_json::from_slice(&bytes).map_err(|_| io_error())?;
                if value.ticket != input.ticket
                    || !hash_valid(&value.svg_sha256)
                    || value.diagnostics.len() > 64
                    || value.diagnostics.iter().any(|s| s.len() > 4096)
                {
                    return Err(io_error());
                }
                value.inspection.validate()?;
                if value.inspection.source_bytes != input.source.len() {
                    return Err(io_error());
                }
                let d = &value.dimensions;
                if !d.intrinsic_width.is_finite()
                    || !d.intrinsic_height.is_finite()
                    || d.intrinsic_width <= 0.
                    || d.intrinsic_height <= 0.
                    || d.png_width == 0
                    || d.png_height == 0
                    || d.png_width > svg_core::MAX_EDGE
                    || d.png_height > svg_core::MAX_EDGE
                    || u64::from(d.png_width) * u64::from(d.png_height) > svg_core::MAX_PIXELS
                {
                    return Err(io_error());
                }
                match &input.operation {
                    Operation::Prepare { preview_edge } => {
                        if value.body_kind != BodyKind::Rgba
                            || value.body_width == 0
                            || value.body_height == 0
                            || value.body_width > *preview_edge
                            || value.body_height > *preview_edge
                        {
                            return Err(io_error());
                        }
                        let source = value.svg.as_ref().ok_or_else(io_error)?;
                        if source.len() > svg_core::MAX_OUTPUT_BYTES
                            || source.len() != value.inspection.optimized_bytes
                            || sha256(source.as_bytes()) != value.svg_sha256
                        {
                            return Err(io_error());
                        }
                        limit = value.body_width as usize * value.body_height as usize * 4;
                    }
                    Operation::Png {
                        expected_svg_sha256,
                    } => {
                        if value.body_kind != BodyKind::Png
                            || value.svg.is_some()
                            || &value.svg_sha256 != expected_svg_sha256
                            || value.body_width != d.png_width
                            || value.body_height != d.png_height
                        {
                            return Err(io_error());
                        }
                        limit = MAX_PNG;
                    }
                }
                metadata = Some(value);
            }
            DATA => {
                if metadata.is_none() || n == 0 || count.saturating_add(n) > limit {
                    return Err(error(
                        "protocol-limit",
                        "SVG worker output exceeds its declared budget.",
                    ));
                }
                if cancel() {
                    return Err(error("cancelled", "SVG operation cancelled."));
                }
                let extra = (24 - prefix.len()).min(bytes.len());
                prefix.extend_from_slice(&bytes[..extra]);
                output
                    .write_all(&bytes)
                    .map_err(|_| error("write", "Could not write the owned SVG staging output."))?;
                digest.update(&bytes);
                count += n;
            }
            END => {
                let terminal: Terminal = serde_json::from_slice(&bytes).map_err(|_| io_error())?;
                match terminal {
                    Terminal::Failed { error: failure } => {
                        if failure.message.len() > 2048 || failure.class.len() > 64 {
                            return Err(io_error());
                        }
                        return Err(failure);
                    }
                    Terminal::Complete {
                        bytes,
                        sha256: expected,
                    } => {
                        let metadata = metadata.ok_or_else(io_error)?;
                        let actual = format!("{:x}", digest.finalize());
                        if bytes != count
                            || expected != actual
                            || count == 0
                            || (metadata.body_kind == BodyKind::Rgba && count != limit)
                        {
                            return Err(io_error());
                        }
                        if metadata.body_kind == BodyKind::Png {
                            if prefix.len() < 24
                                || &prefix[..8] != b"\x89PNG\r\n\x1a\n"
                                || &prefix[8..16] != b"\0\0\0\rIHDR"
                            {
                                return Err(io_error());
                            }
                            let w = u32::from_be_bytes([
                                prefix[16], prefix[17], prefix[18], prefix[19],
                            ]);
                            let h = u32::from_be_bytes([
                                prefix[20], prefix[21], prefix[22], prefix[23],
                            ]);
                            if w != metadata.body_width || h != metadata.body_height {
                                return Err(io_error());
                            }
                        }
                        let mut extra = [0u8; 1];
                        if reader.read(&mut extra).map_err(|_| io_error())? != 0 {
                            return Err(io_error());
                        }
                        if cancel() {
                            return Err(error("cancelled", "SVG operation cancelled."));
                        }
                        return Ok(Received {
                            metadata,
                            output,
                            bytes: count,
                            sha256: actual,
                        });
                    }
                }
            }
            _ => return Err(io_error()),
        }
    }
}
