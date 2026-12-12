//! Strict bounded data-only API. No filesystem, clipboard or native token fields.
use crate::{
    operations::{export_owned, prepare_owned},
    types::*,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use icon_core::{Options, Raster, Route, Shape, TextSource};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
const MAX_INPUT: usize = 1024 * 1024;
const MAX_DECODED: usize = 768 * 1024;
const MAX_ARTIFACT: usize = 2 * 1024 * 1024;
const MAX_OUTPUT: usize = 4 * 1024 * 1024;
fn weight() -> u16 {
    800
}
fn color() -> String {
    "#111111".into()
}
fn edge() -> u32 {
    128
}
fn yes() -> bool {
    true
}
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum InlineSource {
    Text {
        text: String,
        #[serde(default = "weight")]
        weight: u16,
        #[serde(default = "color")]
        color: String,
    },
    Image {
        bytes_base64: String,
    },
    Svg {
        text: String,
    },
    Rgba {
        width: u32,
        height: u32,
        rgba_base64: String,
    },
}
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct Patch {
    #[serde(deserialize_with = "present")]
    shape: Option<Shape>,
    #[serde(deserialize_with = "present")]
    padding_percent: Option<u8>,
    #[serde(deserialize_with = "present")]
    fill_background: Option<bool>,
    #[serde(deserialize_with = "present")]
    background: Option<String>,
    #[serde(deserialize_with = "present")]
    site_name: Option<String>,
    #[serde(deserialize_with = "present")]
    sizes: Option<Vec<u16>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    source: InlineSource,
    #[serde(default)]
    options: Patch,
    #[serde(default = "edge")]
    preview_edge: u32,
    #[serde(default = "yes")]
    export: bool,
}
pub struct ComputeRequest {
    route: Route,
    source: NativeSource,
    options: Options,
    preview_edge: u32,
    export: bool,
}
fn decode(s: &str) -> Result<Vec<u8>> {
    if s.len() > MAX_INPUT
        || s.len()
            .checked_add(3)
            .and_then(|n| (n / 4).checked_mul(3))
            .is_none_or(|n| n > MAX_DECODED + 2)
    {
        return Err(error(
            "input-limit",
            "Decoded inline image exceeds 768 KiB; use native Open image.",
        ));
    }
    let bytes = STANDARD
        .decode(s)
        .map_err(|_| error("base64", "Inline image has invalid Base64."))?;
    if bytes.len() > MAX_DECODED {
        return Err(error(
            "input-limit",
            "Decoded inline image exceeds 768 KiB.",
        ));
    }
    Ok(bytes)
}
impl ComputeRequest {
    pub fn parse(route: &str, raw: &str) -> Result<Self> {
        if raw.len() > MAX_INPUT {
            return Err(error("input-limit", "Inline icon input exceeds 1 MiB."));
        }
        let route = Route::parse(route)?;
        let input: Input = serde_json::from_str(raw).map_err(|_| {
            error(
                "request",
                "Icon input contains an unknown, duplicate or invalid field.",
            )
        })?;
        if input.preview_edge == 0 || input.preview_edge > 640 {
            return Err(error("preview-limit", "Preview edge must be 1 to 640."));
        }
        let mut options = Options::for_route(route);
        let p = input.options;
        if let Some(v) = p.shape {
            options.shape = v;
        }
        if let Some(v) = p.padding_percent {
            options.padding_percent = v;
        }
        if let Some(v) = p.fill_background {
            options.fill_background = v;
        }
        if let Some(v) = p.background {
            options.background = v;
        }
        if let Some(v) = p.site_name {
            options.site_name = v;
        }
        if let Some(v) = p.sizes {
            options.sizes = v;
        }
        options.validate()?;
        if input.export && route == Route::ImageToIco && options.sizes.is_empty() {
            return Err(error(
                "no-sizes",
                "Select at least one ICO size before exporting.",
            ));
        }
        let source = match input.source {
            InlineSource::Text {
                text,
                weight,
                color,
            } => {
                let t = TextSource {
                    text,
                    weight,
                    color,
                };
                t.validate()?;
                NativeSource::Text(t)
            }
            InlineSource::Image { bytes_base64 } => NativeSource::Encoded(decode(&bytes_base64)?),
            InlineSource::Svg { text } => {
                if text.len() > svg_core::MAX_SOURCE_BYTES {
                    return Err(error("input-limit", "SVG source exceeds 1 MiB."));
                }
                NativeSource::Svg(text)
            }
            InlineSource::Rgba {
                width,
                height,
                rgba_base64,
            } => {
                if u64::from(width) * u64::from(height) * 4 > MAX_DECODED as u64 {
                    return Err(error("input-limit", "Inline RGBA exceeds 768 KiB."));
                }
                NativeSource::Raster(Raster::new(width, height, decode(&rgba_base64)?)?)
            }
        };
        Ok(Self {
            route,
            source,
            options,
            preview_edge: input.preview_edge,
            export: input.export,
        })
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub width: u32,
    pub height: u32,
    pub rgba_base64: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub name: String,
    pub media_type: String,
    pub bytes_base64: String,
    pub bytes: usize,
    pub sha256: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComputeResult {
    pub route: String,
    pub options: Options,
    pub entries: Vec<icon_core::EntrySpec>,
    pub preview: Preview,
    pub manifest: Option<String>,
    pub snippet: Option<String>,
    pub notes: Vec<String>,
    pub artifact: Option<Artifact>,
}
struct Bounded {
    bytes: Vec<u8>,
    exceeded: Arc<AtomicBool>,
}
impl Write for Bounded {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len().saturating_add(b.len()) > MAX_ARTIFACT {
            self.exceeded.store(true, Ordering::Release);
            return Err(std::io::Error::other("inline icon artifact limit"));
        }
        self.bytes.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub fn compute_owned(
    ticket: Ticket,
    request: ComputeRequest,
    executables: &Executables,
    cancel: Cancellation,
) -> Result<ComputeResult> {
    let prepared = prepare_owned(
        ticket,
        request.route,
        request.source,
        request.options,
        request.preview_edge,
        executables,
        Arc::clone(&cancel),
    )?;
    let artifact = if request.export {
        let exceeded = Arc::new(AtomicBool::new(false));
        let out = Bounded {
            bytes: Vec::new(),
            exceeded: Arc::clone(&exceeded),
        };
        let format = if request.route == Route::ImageToIco {
            ExportFormat::Ico
        } else {
            ExportFormat::Package
        };
        let exported = export_owned(
            ticket,
            &prepared.snapshot,
            format,
            executables,
            out,
            Arc::clone(&cancel),
        )
        .map_err(|e| {
            if exceeded.load(Ordering::Acquire) {
                error(
                    "output-limit",
                    "Inline icon artifact exceeds 2 MiB; use native Save.",
                )
            } else {
                e
            }
        })?;
        let (name, media) = match request.route {
            Route::ImageToIco => ("favicon.ico", "image/vnd.microsoft.icon"),
            Route::AppIcon => ("app-icons.zip", "application/zip"),
            _ => ("favicons.zip", "application/zip"),
        };
        Some(Artifact {
            name: name.into(),
            media_type: media.into(),
            bytes_base64: STANDARD.encode(exported.output.bytes),
            bytes: exported.bytes,
            sha256: exported.sha256,
        })
    } else {
        None
    };
    check(cancel.as_ref())?;
    let metadata = prepared.metadata;
    let result = ComputeResult {
        route: request.route.id().into(),
        options: metadata.options,
        entries: metadata.entries,
        preview: Preview {
            width: prepared.preview.width,
            height: prepared.preview.height,
            rgba_base64: STANDARD.encode(prepared.preview.rgba),
        },
        manifest: metadata.manifest,
        snippet: metadata.snippet,
        notes: metadata.notes,
        artifact,
    };
    crate::protocol::json(&result, MAX_OUTPUT).map_err(|_| {
        error(
            "output-limit",
            "Inline icon JSON exceeds 4 MiB; reduce preview size or use native Save.",
        )
    })?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_request_rejects_duplicate_unknown_and_native_authority_fields() {
        for s in [
            r#"{"source":{"kind":"text","text":"E"},"source":{"kind":"text","text":"A"}}"#,
            r#"{"source":{"kind":"text","text":"E","path":"/private"}}"#,
            r#"{"source":{"kind":"text","text":"E"},"options":{"shape":"Square","shape":"Circle"}}"#,
            r#"{"source":{"kind":"text","text":"E"},"options":{"shape":null}}"#,
            r#"{"source":{"kind":"path","path":"/private"}}"#,
        ] {
            assert!(ComputeRequest::parse("favicon-generator", s).is_err());
        }
    }
    #[test]
    fn defaults_and_empty_ico_preview_are_explicit() {
        let a = ComputeRequest::parse("text-favicon", r#"{"source":{"kind":"text","text":"🚀"}}"#)
            .unwrap();
        assert_eq!(a.options.padding_percent, 6);
        assert!(a.export);
        assert_eq!(a.preview_edge, 128);
        assert!(
            ComputeRequest::parse(
                "image-to-ico",
                r#"{"source":{"kind":"text","text":"E"},"options":{"sizes":[]}}"#
            )
            .is_err()
        );
        assert!(
            ComputeRequest::parse(
                "image-to-ico",
                r#"{"source":{"kind":"text","text":"E"},"options":{"sizes":[]},"export":false}"#
            )
            .is_ok()
        );
    }
    #[test]
    fn invalid_base64_and_predecoded_sizes_fail_before_worker() {
        for s in [
            r#"{"source":{"kind":"image","bytesBase64":"%%%"}}"#,
            r#"{"source":{"kind":"rgba","width":5000,"height":5000,"rgbaBase64":""}}"#,
            r#"{"source":{"kind":"rgba","width":1,"height":1,"rgbaBase64":"AA=="}}"#,
        ] {
            assert!(ComputeRequest::parse("image-to-ico", s).is_err());
        }
    }
}
