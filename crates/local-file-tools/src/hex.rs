//! Bounded hex windows, streaming overlapping search and streamed text export.
use super::*;
use serde_json::{Value, json};
use std::io::{Read, Seek, SeekFrom, Write};

pub fn row_width(value: usize) -> Result<usize> {
    if [8, 16, 32].contains(&value) {
        Ok(value)
    } else {
        Err(error("invalid-option", "Choose 8, 16 or 32 bytes per row."))
    }
}
pub fn parse_offset(value: &str, size: u64) -> Result<u64> {
    let value = value.trim();
    let (digits, radix) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .map_or((value, 10), |v| (v, 16));
    if digits.is_empty()
        || !digits.bytes().all(|b| {
            if radix == 16 {
                b.is_ascii_hexdigit()
            } else {
                b.is_ascii_digit()
            }
        })
    {
        return Err(error(
            "invalid-offset",
            "Enter a complete decimal or 0x hexadecimal byte offset.",
        ));
    }
    let offset = u64::from_str_radix(digits, radix)
        .map_err(|_| error("invalid-offset", "The byte offset exceeds u64."))?;
    if offset >= size && !(size == 0 && offset == 0) {
        return Err(error(
            "invalid-offset",
            "The byte offset is outside this file.",
        ));
    }
    Ok(offset)
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub offset: u64,
    pub size: u64,
    pub bytes: Vec<u8>,
}
pub fn window(
    reader: &mut (impl Read + Seek),
    size: u64,
    offset: u64,
    length: usize,
    control: &mut impl Control,
) -> Result<Window> {
    if length > MAX_WINDOW_BYTES || offset > size {
        return Err(error(
            "resource-limit",
            "Requested hex window is too large or outside this file.",
        ));
    }
    control.check()?;
    reader.seek(SeekFrom::Start(offset)).map_err(io_error)?;
    let count = (size - offset).min(length as u64) as usize;
    let mut bytes = vec![0; count];
    if read_filled(reader, &mut bytes, control)? != count {
        return Err(error(
            "changed-input",
            "File ended before the requested window.",
        ));
    }
    Ok(Window {
        offset,
        size,
        bytes,
    })
}
pub fn parse_search(value: &str, mode: &str) -> Result<Vec<u8>> {
    if value.len() > MAX_PATTERN_BYTES {
        return Err(error("resource-limit", "Search input exceeds 64 KiB."));
    }
    if !["Auto", "Hex", "Text"].contains(&mode) {
        return Err(error("invalid-option", "Choose Auto, Hex or Text search."));
    }
    if value.is_empty() {
        return Ok(Vec::new());
    }
    if mode == "Text" {
        return Ok(value.as_bytes().to_vec());
    }
    let without_prefix = value.replace("0x", "").replace("0X", "");
    let compact: String = without_prefix
        .chars()
        .filter(|c| !c.is_whitespace() && ![',', ':', '-'].contains(c))
        .collect();
    if !compact.is_empty()
        && compact.len() % 2 == 0
        && compact.bytes().all(|b| b.is_ascii_hexdigit())
    {
        let mut bytes = Vec::with_capacity(compact.len() / 2);
        for pair in compact.as_bytes().chunks_exact(2) {
            fn digit(v: u8) -> u8 {
                if v.is_ascii_digit() {
                    v - b'0'
                } else {
                    v.to_ascii_lowercase() - b'a' + 10
                }
            }
            bytes.push(digit(pair[0]) * 16 + digit(pair[1]));
        }
        Ok(bytes)
    } else if mode == "Auto" {
        Ok(value.as_bytes().to_vec())
    } else {
        Err(error(
            "invalid-pattern",
            "Hex search needs complete byte pairs; spaces, commas, colons and hyphens may separate them.",
        ))
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub offsets: Vec<u64>,
    pub truncated: bool,
    pub next_start: Option<u64>,
}
/// Each page scans from start and includes overlapping matches. Continuing from
/// next_start retains overlaps while avoiding a duplicate previously returned hit.
pub fn search(
    reader: &mut (impl Read + Seek),
    size: u64,
    pattern: &[u8],
    start: u64,
    limit: usize,
    control: &mut impl Control,
) -> Result<SearchResult> {
    if start > size || pattern.len() > MAX_PATTERN_BYTES || limit == 0 || limit > 1000 {
        return Err(error(
            "resource-limit",
            "Search needs a valid start, at most 64 KiB pattern and 1–1,000 matches per page.",
        ));
    }
    let mut result = SearchResult {
        offsets: Vec::new(),
        truncated: false,
        next_start: None,
    };
    if pattern.is_empty() {
        return Ok(result);
    }
    let mut prefix = vec![0usize; pattern.len()];
    for i in 1..pattern.len() {
        let mut j = prefix[i - 1];
        while j > 0 && pattern[i] != pattern[j] {
            j = prefix[j - 1];
        }
        if pattern[i] == pattern[j] {
            j += 1;
        }
        prefix[i] = j;
    }
    control.check()?;
    reader.seek(SeekFrom::Start(start)).map_err(io_error)?;
    let mut buffer = vec![0u8; BUFFER_BYTES];
    let (mut at, mut matched) = (start, 0usize);
    while at < size {
        let wanted = (size - at).min(BUFFER_BYTES as u64) as usize;
        let count = read_some(reader, &mut buffer[..wanted], control)?;
        if count == 0 {
            return Err(error("changed-input", "File ended during search."));
        }
        for &byte in &buffer[..count] {
            while matched > 0 && pattern[matched] != byte {
                matched = prefix[matched - 1];
            }
            if pattern[matched] == byte {
                matched += 1;
            }
            at = add(at, 1)?;
            if matched == pattern.len() {
                let found = at - pattern.len() as u64;
                if result.offsets.len() == limit {
                    result.truncated = true;
                    result.next_start = result.offsets.last().and_then(|v| v.checked_add(1));
                    control.progress(at, Some(size));
                    return Ok(result);
                }
                result.offsets.push(found);
                matched = prefix[matched - 1];
            }
        }
        control.progress(at, Some(size));
    }
    if read_some(reader, &mut buffer[..1], control)? != 0 {
        return Err(error("changed-input", "File grew during search."));
    }
    Ok(result)
}
fn float(v: f64) -> Value {
    if v.is_nan() {
        json!("NaN")
    } else if v == f64::INFINITY {
        json!("Infinity")
    } else if v == f64::NEG_INFINITY {
        json!("-Infinity")
    } else {
        json!(v)
    }
}
pub fn inspect(bytes: &[u8]) -> Result<Value> {
    let first = *bytes
        .first()
        .ok_or_else(|| error("invalid-offset", "There is no byte at this position."))?;
    let mut result = json!({"int8":first as i8,"uint8":first,"binary":format!("{first:08b}"),"available64":bytes.len()>=8});
    if let Some(b) = bytes.get(..2) {
        let b = [b[0], b[1]];
        result["int16LE"] = json!(i16::from_le_bytes(b));
        result["int16BE"] = json!(i16::from_be_bytes(b));
        result["uint16LE"] = json!(u16::from_le_bytes(b));
        result["uint16BE"] = json!(u16::from_be_bytes(b));
    }
    if let Some(b) = bytes.get(..4) {
        let b = [b[0], b[1], b[2], b[3]];
        result["int32LE"] = json!(i32::from_le_bytes(b));
        result["int32BE"] = json!(i32::from_be_bytes(b));
        result["uint32LE"] = json!(u32::from_le_bytes(b));
        result["uint32BE"] = json!(u32::from_be_bytes(b));
        result["float32LE"] = float(f32::from_le_bytes(b) as f64);
    }
    if let Some(b) = bytes.get(..8) {
        let b = [b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]];
        result["int64LE"] = json!(i64::from_le_bytes(b).to_string());
        result["float64LE"] = float(f64::from_le_bytes(b));
    }
    Ok(result)
}
pub fn dump_row(offset: u64, bytes: &[u8], width: usize) -> Result<String> {
    row_width(width)?;
    if bytes.len() > width {
        return Err(error("invalid-option", "Hex row exceeds its column width."));
    }
    let hex = bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ");
    let ascii: String = bytes
        .iter()
        .map(|b| {
            if (32..=126).contains(b) {
                *b as char
            } else {
                '.'
            }
        })
        .collect();
    Ok(format!(
        "{offset:08x}  {hex:<pad$}  {ascii}",
        pad = width * 3 - 1
    ))
}
/// Conservative output estimate; exact address width may make the export smaller.
pub fn dump_upper_bound(length: u64, width: usize) -> Result<u64> {
    row_width(width)?;
    let rows = (length as u128).div_ceil(width as u128);
    u64::try_from(rows * (16 + 4 + 4 * width) as u128)
        .map_err(|_| error("size-overflow", "The hex dump size exceeds u64."))
}
pub fn write_dump(
    reader: &mut (impl Read + Seek),
    writer: &mut impl Write,
    size: u64,
    start: u64,
    length: u64,
    width: usize,
    control: &mut impl Control,
) -> Result<u64> {
    row_width(width)?;
    if start > size || length > size - start {
        return Err(error(
            "invalid-offset",
            "Export range exceeds the selected file.",
        ));
    }
    dump_upper_bound(length, width)?;
    control.check()?;
    reader.seek(SeekFrom::Start(start)).map_err(io_error)?;
    let mut bytes = [0u8; 32];
    let (mut done, mut output) = (0u64, 0u64);
    while done < length {
        let count = (length - done).min(width as u64) as usize;
        if read_filled(reader, &mut bytes[..count], control)? != count {
            return Err(error("changed-input", "File ended during hex export."));
        }
        if done != 0 {
            writer.write_all(b"\n").map_err(io_error)?;
            output = add(output, 1)?;
        }
        let row = dump_row(add(start, done)?, &bytes[..count], width)?;
        writer.write_all(row.as_bytes()).map_err(io_error)?;
        output = add(output, row.len() as u64)?;
        done = add(done, count as u64)?;
        control.progress(done, Some(length));
    }
    control.check()?;
    Ok(output)
}
