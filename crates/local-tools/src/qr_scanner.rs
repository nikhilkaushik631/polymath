//! Local QR decoding. Raw payloads are always retained; links are never opened here.
use crate::{Output, Parameters, Tool};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage, metadata::Orientation,
};
use quircs::{Code, Data, DataType, Quirc};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

pub const MAX_SCAN_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_SCAN_PIXELS: u64 = 16_000_000;
pub const MAX_SCAN_EDGE: u32 = 8192;
pub const SCAN_PREVIEW_EDGE: u32 = 640;
pub const MAX_SCAN_CODES: usize = 64;

pub const TOOLS: &[Tool] = &[Tool {
    id: "qr-scanner",
    name: "QR scanner",
    category: "Design",
    description: "Read QR codes from an image locally, retaining text and original bytes.",
    input_label: "Image data",
    input_hint: "Base64 image or image data URI; use the native image picker for larger files.",
    fields: &[],
}];

#[derive(Clone, Debug)]
pub struct ScanImage {
    pub result: ScanResult,
    pub preview_width: u32,
    pub preview_height: u32,
    pub preview_rgba: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub schema_version: u32,
    pub width: u32,
    pub height: u32,
    pub status: String,
    pub codes: Vec<ScannedCode>,
    pub diagnostics: Vec<ScanDiagnostic>,
    pub candidate_count: usize,
    pub truncated: bool,
    pub notes: Vec<String>,
    pub image_format: Option<String>,
    pub orientation_applied: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedCode {
    pub corners: [ScanPoint; 4],
    pub version: u8,
    pub ecc: String,
    pub mask: i32,
    pub data_type: String,
    pub eci: Option<u32>,
    pub eci_assignments: Vec<u32>,
    pub payload_base64: String,
    pub byte_length: usize,
    pub text: Option<String>,
    pub text_encoding: Option<String>,
    pub segments: Vec<ScanSegment>,
    pub mirrored: bool,
    pub inverted: bool,
    pub notes: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanPoint {
    pub x: i32,
    pub y: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanDiagnostic {
    pub stage: String,
    pub message: String,
    pub corners: Option<[ScanPoint; 4]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSegment {
    pub data_type: String,
    pub eci: Option<u32>,
    pub byte_start: usize,
    pub byte_end: usize,
    pub text_encoding: Option<String>,
}
impl ScanResult {
    pub fn output(&self) -> Result<Output, String> {
        Output::json(&serde_json::to_value(self).map_err(|error| error.to_string())?)
    }
}
fn pixel_count(width: u32, height: u32) -> Result<usize, String> {
    let pixels = u64::from(width) * u64::from(height);
    if width == 0 || height == 0 {
        return Err("Image dimensions must be nonzero.".into());
    }
    if width > MAX_SCAN_EDGE || height > MAX_SCAN_EDGE || pixels > MAX_SCAN_PIXELS {
        return Err("This image is too large to scan. Resize it to at most 16 megapixels and 8192 pixels on either edge.".into());
    }
    usize::try_from(pixels).map_err(|_| "Image dimensions exceed this platform's capacity.".into())
}

pub fn scan_gray(width: u32, height: u32, pixels: &[u8]) -> Result<ScanResult, String> {
    let count = pixel_count(width, height)?;
    if pixels.len() != count {
        return Err("Grayscale data must contain exactly one byte per pixel.".into());
    }
    let mut result = ScanResult {
        schema_version: 1,
        width,
        height,
        status: "no-code".into(),
        codes: Vec::new(),
        diagnostics: Vec::new(),
        candidate_count: 0,
        truncated: false,
        notes: Vec::new(),
        image_format: None,
        orientation_applied: false,
    };
    let mut decoder = Quirc::new();
    scan_pass(&mut decoder, pixels, false, &mut result);
    let inverted: Vec<u8> = pixels.iter().map(|value| 255 - value).collect();
    scan_pass(&mut decoder, &inverted, true, &mut result);
    result.status = if !result.codes.is_empty() {
        "decoded"
    } else if result.candidate_count > 0 {
        "undecodable"
    } else {
        "no-code"
    }
    .into();
    if result.truncated {
        result.notes.push("The detector reached its candidate budget. Crop the image into smaller groups to scan remaining codes.".into());
    }
    Ok(result)
}
fn scan_pass(decoder: &mut Quirc, pixels: &[u8], inverted: bool, result: &mut ScanResult) {
    let candidates: Vec<_> = decoder
        .identify(result.width as usize, result.height as usize, pixels)
        .take(MAX_SCAN_CODES)
        .collect();
    result.candidate_count += decoder.count();
    result.truncated |= decoder.count() >= 8 || decoder.num_capstones() >= 32;
    for candidate in candidates {
        let code = match candidate {
            Ok(code) => code,
            Err(error) => {
                result.diagnostics.push(ScanDiagnostic {
                    stage: "identify".into(),
                    message: error.to_string(),
                    corners: None,
                });
                continue;
            }
        };
        let corners = code.corners.map(|point| ScanPoint {
            x: point.x,
            y: point.y,
        });
        let (data, mirrored) = match code.decode() {
            Ok(data) => (data, false),
            Err(first) => match transpose(&code).and_then(|code| code.decode().ok()) {
                Some(data) => (data, true),
                None => {
                    result.diagnostics.push(ScanDiagnostic {stage:"decode".into(),message:format!("QR candidate could not be decoded: {first}. It may be damaged or use an unsupported QR mode."),corners:Some(corners)});
                    continue;
                }
            },
        };
        let decoded = decoded_code(data, corners, mirrored, inverted);
        // Different polarities can rediscover the same physical symbol; keep spatially distinct copies.
        if result.codes.iter().any(|prior| {
            prior.payload_base64 == decoded.payload_base64
                && prior.corners.iter().zip(&corners).all(|(a, b)| {
                    (i64::from(a.x) - i64::from(b.x)).abs() <= 3
                        && (i64::from(a.y) - i64::from(b.y)).abs() <= 3
                })
        }) {
            continue;
        }
        if result.codes.len() == MAX_SCAN_CODES {
            result.truncated = true;
            break;
        }
        result.codes.push(decoded);
    }
}
fn transpose(code: &Code) -> Option<Code> {
    let size = usize::try_from(code.size)
        .ok()
        .filter(|size| (21..=177).contains(size))?;
    let mut flipped = *code;
    flipped.cell_bitmap.fill(0);
    for y in 0..size {
        for x in 0..size {
            let from = y * size + x;
            if code.cell_bitmap[from / 8] & (1 << (from % 8)) != 0 {
                let to = x * size + y;
                flipped.cell_bitmap[to / 8] |= 1 << (to % 8);
            }
        }
    }
    Some(flipped)
}
fn decoded_code(
    data: Data,
    corners: [ScanPoint; 4],
    mirrored: bool,
    inverted: bool,
) -> ScannedCode {
    let mut text = Some(String::new());
    let mut segments = Vec::new();
    let mut encodings = Vec::new();
    let mut notes = Vec::new();
    for segment in &data.segments {
        let bytes = data.payload.get(segment.payload_start..segment.payload_end);
        let decoded =
            bytes.and_then(|bytes| decode_text(bytes, segment.data_type, segment.eci_assignment));
        let encoding = decoded.as_ref().map(|(_, encoding)| encoding.clone());
        if let Some((value, encoding)) = decoded {
            if let Some(text) = &mut text {
                text.push_str(&value);
            }
            if !encodings.contains(&encoding) {
                encodings.push(encoding);
            }
        } else {
            text = None;
        }
        segments.push(ScanSegment {
            data_type: segment.data_type.to_string(),
            eci: segment.eci_assignment,
            byte_start: segment.payload_start,
            byte_end: segment.payload_end,
            text_encoding: encoding,
        });
    }
    if encodings.iter().any(|value| value.contains("inferred")) {
        notes.push("This code has no encoding declaration; valid UTF-8 was inferred. Original bytes are preserved.".into());
    }
    if encodings.iter().any(|value| value.contains("default")) {
        notes.push("This code has no encoding declaration and is not UTF-8; ISO-8859-1 was used as the QR default. Original bytes are preserved.".into());
    }
    if text.is_none() {
        notes.push("One or more segments have an unsupported encoding or invalid text bytes. Use the original Base64 payload; no replacement text was invented.".into());
    }
    let text_encoding = text.as_ref().map(|_| {
        if encodings.is_empty() {
            "ASCII".into()
        } else {
            encodings.join(" + ")
        }
    });
    ScannedCode {
        corners,
        version: data.version as u8,
        ecc: format!("{:?}", data.ecc_level),
        mask: data.mask,
        data_type: data
            .data_type
            .map(|kind| kind.to_string())
            .unwrap_or_else(|| "empty".into()),
        eci: data.eci_assignment,
        eci_assignments: data.eci_assignments,
        payload_base64: STANDARD.encode(&data.payload),
        byte_length: data.payload.len(),
        text,
        text_encoding,
        segments,
        mirrored,
        inverted,
        notes,
    }
}
fn decode_text(bytes: &[u8], kind: DataType, eci: Option<u32>) -> Option<(String, String)> {
    use encoding_rs::*;
    if matches!(kind, DataType::Numeric | DataType::Alpha) {
        return bytes
            .is_ascii()
            .then(|| (String::from_utf8_lossy(bytes).into_owned(), "ASCII".into()));
    }
    if kind == DataType::Kanji {
        return SHIFT_JIS
            .decode_without_bom_handling_and_without_replacement(bytes)
            .map(|value| (value.into_owned(), "Shift_JIS (Kanji)".into()));
    }
    let Some(eci) = eci else {
        return Some(match std::str::from_utf8(bytes) {
            Ok(text) => (
                text.into(),
                if bytes.is_ascii() {
                    "ASCII"
                } else {
                    "UTF-8 (inferred)"
                }
                .into(),
            ),
            Err(_) => (
                bytes.iter().copied().map(char::from).collect(),
                "ISO-8859-1 (default)".into(),
            ),
        });
    };
    if matches!(eci, 1 | 3) {
        return Some((
            bytes.iter().copied().map(char::from).collect(),
            "ISO-8859-1".into(),
        ));
    }
    if matches!(eci, 27 | 170) {
        return bytes
            .is_ascii()
            .then(|| (String::from_utf8_lossy(bytes).into_owned(), "ASCII".into()));
    }
    // These WHATWG aliases differ only in C1 controls from the ISO assignment.
    if matches!(eci, 11 | 13) {
        let decoder = if eci == 11 { WINDOWS_1254 } else { WINDOWS_874 };
        let mut text = String::new();
        for &byte in bytes {
            if byte < 0xa0 {
                text.push(char::from(byte));
            } else {
                let single = [byte];
                text.push_str(
                    &decoder.decode_without_bom_handling_and_without_replacement(&single)?,
                );
            }
        }
        return Some((
            text,
            if eci == 11 {
                "ISO-8859-9"
            } else {
                "ISO-8859-11"
            }
            .into(),
        ));
    }
    let encoding = match eci {
        4 => ISO_8859_2,
        5 => ISO_8859_3,
        6 => ISO_8859_4,
        7 => ISO_8859_5,
        8 => ISO_8859_6,
        9 => ISO_8859_7,
        10 => ISO_8859_8,
        12 => ISO_8859_10,
        15 => ISO_8859_13,
        16 => ISO_8859_14,
        17 => ISO_8859_15,
        18 => ISO_8859_16,
        20 => SHIFT_JIS,
        21 => WINDOWS_1250,
        22 => WINDOWS_1251,
        23 => WINDOWS_1252,
        24 => WINDOWS_1256,
        25 => UTF_16BE,
        26 => UTF_8,
        28 => BIG5,
        29 => GB18030,
        30 => EUC_KR,
        _ => return None,
    };
    encoding
        .decode_without_bom_handling_and_without_replacement(bytes)
        .map(|value| (value.into_owned(), encoding.name().into()))
}

pub fn scan_rgba(width: u32, height: u32, mut rgba: Vec<u8>) -> Result<ScanImage, String> {
    let count = pixel_count(width, height)?;
    if rgba.len() != count * 4 {
        return Err("RGBA data must contain exactly four bytes per pixel.".into());
    }
    let mut gray = Vec::with_capacity(count);
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
        }
        pixel[3] = 255;
        gray.push(
            ((299 * u32::from(pixel[0])
                + 587 * u32::from(pixel[1])
                + 114 * u32::from(pixel[2])
                + 500)
                / 1000) as u8,
        );
    }
    let result = scan_gray(width, height, &gray)?;
    drop(gray);
    let rgba = RgbaImage::from_raw(width, height, rgba)
        .ok_or("Image pixel dimensions do not match RGBA data.")?;
    let preview = if width > SCAN_PREVIEW_EDGE || height > SCAN_PREVIEW_EDGE {
        image::imageops::thumbnail(
            &rgba,
            (u64::from(width) * u64::from(SCAN_PREVIEW_EDGE) / u64::from(width.max(height))).max(1)
                as u32,
            (u64::from(height) * u64::from(SCAN_PREVIEW_EDGE) / u64::from(width.max(height))).max(1)
                as u32,
        )
    } else {
        rgba
    };
    Ok(ScanImage {
        result,
        preview_width: preview.width(),
        preview_height: preview.height(),
        preview_rgba: preview.into_raw(),
    })
}
pub fn scan_image_bytes(encoded: &[u8]) -> Result<ScanImage, String> {
    if encoded.is_empty() {
        return Err("Choose an image to scan.".into());
    }
    if encoded.len() > MAX_SCAN_BYTES {
        return Err(
            "The QR image exceeds the 32 MiB file limit. Use a smaller image or crop the QR code."
                .into(),
        );
    }
    let format = image::guess_format(encoded)
        .map_err(|_| "This is not a supported image. Choose PNG, JPEG, WebP, GIF, BMP or TIFF.")?;
    if !matches!(
        format,
        ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::WebP
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
    ) {
        return Err("Choose a PNG, JPEG, WebP, GIF, BMP or TIFF image.".into());
    }
    let mut reader = ImageReader::with_format(Cursor::new(encoded), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SCAN_EDGE);
    limits.max_image_height = Some(MAX_SCAN_EDGE);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .map_err(|error| format!("Could not read the image: {error}"))?;
    let (width, height) = decoder.dimensions();
    pixel_count(width, height)?;
    if decoder.total_bytes() > 128 * 1024 * 1024 {
        return Err("Decoded image data is too large. Convert it to an 8-bit image first.".into());
    }
    let orientation = decoder
        .orientation()
        .map_err(|error| format!("Could not read image orientation: {error}"))?;
    let mut image = DynamicImage::from_decoder(decoder)
        .map_err(|error| format!("Could not decode the image: {error}"))?;
    image.apply_orientation(orientation);
    let rgba = image.into_rgba8();
    let mut scan = scan_rgba(rgba.width(), rgba.height(), rgba.into_raw())?;
    scan.result.orientation_applied = orientation != Orientation::NoTransforms;
    scan.result.image_format = Some(format!("{format:?}"));
    if matches!(format, ImageFormat::Gif | ImageFormat::WebP) {
        scan.result
            .notes
            .push("For animated images, only the first frame is scanned.".into());
    }
    if format == ImageFormat::Tiff {
        scan.result
            .notes
            .push("For multipage TIFF images, only the first page is scanned.".into());
    }
    Ok(scan)
}
pub fn run(_id: &str, input: &str, _params: &Parameters) -> Result<Output, String> {
    let input = input.trim();
    let base64 = if input.starts_with("data:") {
        let (header, content) = input
            .split_once(',')
            .ok_or("The image data URI is missing its data separator.")?;
        if !header.starts_with("data:image/") || !header.ends_with(";base64") {
            return Err("Use a Base64 image data URI, such as data:image/png;base64,...".into());
        }
        content
    } else {
        input
    };
    let encoded = STANDARD
        .decode(base64)
        .map_err(|_| "Image data is not valid standard Base64.")?;
    scan_image_bytes(&encoded)?.result.output()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encoding_is_strict_and_raw_default_is_explicit() {
        assert_eq!(
            decode_text(&[0x80], DataType::Byte, Some(3)),
            Some(("\u{80}".into(), "ISO-8859-1".into()))
        );
        assert!(decode_text(&[0xff], DataType::Byte, Some(26)).is_none());
        assert!(decode_text(b"abc", DataType::Byte, Some(70000)).is_none());
        assert!(decode_text(&[0xff], DataType::Byte, Some(170)).is_none());
        assert_eq!(
            decode_text("雪".as_bytes(), DataType::Byte, None).map(|v| v.1),
            Some("UTF-8 (inferred)".into())
        );
        assert_eq!(
            decode_text(&[0xe9], DataType::Byte, None).map(|v| v.0),
            Some("é".into())
        );
    }
    #[test]
    fn mixed_segments_decode_independently_without_replacement() {
        let data = Data {
            payload: vec![0xe9, 0xc3, 0xa9],
            segments: vec![
                quircs::Segment {
                    data_type: DataType::Byte,
                    eci_assignment: Some(3),
                    payload_start: 0,
                    payload_end: 1,
                },
                quircs::Segment {
                    data_type: DataType::Byte,
                    eci_assignment: Some(26),
                    payload_start: 1,
                    payload_end: 3,
                },
            ],
            ..Default::default()
        };
        let decoded = decoded_code(data, [ScanPoint { x: 0, y: 0 }; 4], false, false);
        assert_eq!(decoded.text.as_deref(), Some("éé"));
        assert_eq!(
            STANDARD.decode(decoded.payload_base64).unwrap(),
            [0xe9, 0xc3, 0xa9]
        );
    }
}
