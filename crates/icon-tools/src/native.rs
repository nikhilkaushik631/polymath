//! Decode the native text helper's bounded binary response. No process or file authority.
use crate::{GlyphRaster, Raster, Result, error};
use serde::Deserialize;

pub const MAX_TEXT_FRAME_BYTES: usize = 12 + 8192 + 1024 * 1024 * 4;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Header {
    status: String,
    width: Option<u32>,
    height: Option<u32>,
    renderer: Option<String>,
    notes: Option<Vec<String>>,
    fonts: Option<Vec<String>>,
    error_class: Option<String>,
    message: Option<String>,
}

pub fn decode_text_frame(bytes: &[u8]) -> Result<GlyphRaster> {
    let invalid = || {
        error(
            "text-protocol",
            "The local text renderer returned an invalid response.",
        )
    };
    if bytes.len() < 12 || bytes.len() > MAX_TEXT_FRAME_BYTES || &bytes[..8] != b"PICON1\r\n" {
        return Err(invalid());
    }
    let metadata_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    if metadata_len == 0 || metadata_len > 8192 || bytes.len() < 12 + metadata_len {
        return Err(invalid());
    }
    let header: Header =
        serde_json::from_slice(&bytes[12..12 + metadata_len]).map_err(|_| invalid())?;
    let pixels = &bytes[12 + metadata_len..];
    match header.status.as_str() {
        "error" => {
            let class = header.error_class.ok_or_else(invalid)?;
            let message = header.message.ok_or_else(invalid)?;
            if !pixels.is_empty()
                || class.is_empty()
                || class.len() > 128
                || message.is_empty()
                || message.len() > 4096
                || header.width.is_some()
                || header.height.is_some()
                || header.renderer.is_some()
                || header.notes.is_some()
                || header.fonts.is_some()
            {
                return Err(invalid());
            }
            Err(error(&class, &message))
        }
        "ok" => {
            let width = header.width.ok_or_else(invalid)?;
            let height = header.height.ok_or_else(invalid)?;
            let renderer = header.renderer.ok_or_else(invalid)?;
            let notes = header.notes.ok_or_else(invalid)?;
            let fonts = header.fonts.ok_or_else(invalid)?;
            if width == 0
                || height == 0
                || width > 1024
                || height > 1024
                || pixels.len() as u64 != u64::from(width) * u64::from(height) * 4
                || renderer.is_empty()
                || renderer.len() > 256
                || notes.len() > 16
                || notes.iter().any(|n| n.len() > 1024)
                || fonts.is_empty()
                || fonts.len() > 16
                || fonts.iter().any(|n| n.is_empty() || n.len() > 256)
                || header.error_class.is_some()
                || header.message.is_some()
                || !pixels.chunks_exact(4).any(|p| p[3] != 0)
            {
                return Err(invalid());
            }
            Ok(GlyphRaster {
                raster: Raster::new(width, height, pixels.to_vec())?,
                renderer,
                notes,
            })
        }
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(header: serde_json::Value, pixels: &[u8]) -> Vec<u8> {
        let metadata = serde_json::to_vec(&header).unwrap();
        let mut out = b"PICON1\r\n".to_vec();
        out.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
        out.extend_from_slice(&metadata);
        out.extend_from_slice(pixels);
        out
    }
    fn valid_header() -> serde_json::Value {
        serde_json::json!({"status":"ok","width":1,"height":1,"renderer":"fixture","notes":[],"fonts":["fixture"]})
    }
    #[test]
    fn native_protocol_preserves_straight_rgba_and_rejects_truncation_or_trailing_data() {
        let bytes = frame(valid_header(), &[200, 40, 20, 128]);
        assert_eq!(
            decode_text_frame(&bytes).unwrap().raster.rgba,
            [200, 40, 20, 128]
        );
        for end in 0..bytes.len() {
            assert!(decode_text_frame(&bytes[..end]).is_err());
        }
        let mut extra = bytes;
        extra.push(0);
        assert!(decode_text_frame(&extra).is_err());
        assert!(decode_text_frame(&frame(valid_header(), &[0, 0, 0, 0])).is_err());
    }
    #[test]
    fn native_protocol_rejects_oversized_or_inconsistent_headers() {
        for (key, value) in [
            ("width", serde_json::json!(1025)),
            ("status", serde_json::json!("unknown")),
            ("fonts", serde_json::json!([])),
            ("errorClass", serde_json::json!("mixed")),
            ("unexpected", serde_json::json!(true)),
        ] {
            let mut h = valid_header();
            h[key] = value;
            assert!(decode_text_frame(&frame(h, &[0, 0, 0, 255])).is_err());
        }
        let mut bytes = frame(valid_header(), &[0, 0, 0, 255]);
        bytes[8..12].copy_from_slice(&8193u32.to_le_bytes());
        assert!(decode_text_frame(&bytes).is_err());
    }
    #[test]
    fn native_protocol_preserves_explicit_missing_glyph_failure_without_pixels() {
        let h = serde_json::json!({"status":"error","errorClass":"missing-glyph","message":"No installed glyph."});
        let err = decode_text_frame(&frame(h.clone(), &[])).err().unwrap();
        assert_eq!(err.class, "missing-glyph");
        assert!(decode_text_frame(&frame(h, &[0, 0, 0, 255])).is_err());
    }
}
