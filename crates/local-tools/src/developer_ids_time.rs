//! Bounded identifier generation, regex references and exact timestamp conversion.
//! No commands, files or decoded links are executed. Clock values are explicit inputs.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use boa_engine::{Context, JsValue, Source, js_string, property::Attribute};
use jiff::{
    Timestamp,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "regex-library",
        name: "Regex Pattern Library",
        category: "Developer",
        description: "Browse practical regex patterns and test JavaScript matching, captures and replacement in an isolated desktop worker.",
        input_label: "Test text",
        input_hint: "Contact team@example.test or support@example.test",
        fields: &[
            Field {
                key: "action",
                label: "Action",
                default: "Test",
                kind: FieldKind::Choice(&["Browse", "Test"]),
            },
            Field {
                key: "pattern",
                label: "Pattern",
                default: r"([\w.]+)@([\w.]+\.\w+)",
                kind: FieldKind::Text,
            },
            Field {
                key: "flags",
                label: "Flags",
                default: "g",
                kind: FieldKind::Text,
            },
            Field {
                key: "replace",
                label: "Replace",
                default: "No",
                kind: FieldKind::Choice(&["No", "Yes"]),
            },
            Field {
                key: "replacement",
                label: "Replacement",
                default: "<$1 at $2>",
                kind: FieldKind::Text,
            },
        ],
    },
    Tool {
        id: "nanoid-generator",
        name: "Nano ID & UUID Generator",
        category: "Developer",
        description: "Generate URL-safe Nano IDs or UUID v4/v7 using operating-system randomness, and inspect UUID structure without executing anything.",
        input_label: "UUID to inspect",
        input_hint: "550e8400-e29b-41d4-a716-446655440000",
        fields: &[
            Field {
                key: "action",
                label: "Action",
                default: "Generate",
                kind: FieldKind::Choice(&["Generate", "Inspect"]),
            },
            Field {
                key: "mode",
                label: "Identifier type",
                default: "Nano ID",
                kind: FieldKind::Choice(&["Nano ID", "UUID v4", "UUID v7"]),
            },
            Field {
                key: "count",
                label: "Count",
                default: "10",
                kind: FieldKind::Number,
            },
            Field {
                key: "length",
                label: "Nano ID length",
                default: "21",
                kind: FieldKind::Number,
            },
            Field {
                key: "uppercase",
                label: "Uppercase UUID",
                default: "No",
                kind: FieldKind::Choice(&["No", "Yes"]),
            },
            Field {
                key: "hyphens",
                label: "UUID hyphens",
                default: "Yes",
                kind: FieldKind::Choice(&["No", "Yes"]),
            },
            Field {
                key: "braces",
                label: "UUID braces",
                default: "No",
                kind: FieldKind::Choice(&["No", "Yes"]),
            },
            Field {
                key: "reference",
                label: "UUID v7 reference instant",
                default: "",
                kind: FieldKind::Text,
            },
        ],
    },
    Tool {
        id: "timestamp-converter",
        name: "Timestamp Converter",
        category: "Developer",
        description: "Convert exact Unix timestamps and calendar dates, compare named time zones and inspect relative time using a captured reference instant.",
        input_label: "Timestamp or date",
        input_hint: "1704067200, 2024-01-01T00:00:00Z, or now",
        fields: &[
            Field {
                key: "action",
                label: "Direction",
                default: "Convert",
                kind: FieldKind::Choice(&["Convert", "Reverse"]),
            },
            Field {
                key: "unit",
                label: "Timestamp unit",
                default: "Auto",
                kind: FieldKind::Choice(&[
                    "Auto",
                    "Seconds",
                    "Milliseconds",
                    "Microseconds",
                    "Nanoseconds",
                ]),
            },
            Field {
                key: "timezone",
                label: "Local time zone",
                default: "UTC",
                kind: FieldKind::Text,
            },
            Field {
                key: "zones",
                label: "Comparison time zones",
                default: "UTC,America/Los_Angeles,America/New_York,Europe/London,Europe/Berlin",
                kind: FieldKind::Text,
            },
            Field {
                key: "reference",
                label: "Reference instant",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "disambiguation",
                label: "Ambiguous local time",
                default: "Reject",
                kind: FieldKind::Choice(&["Reject", "Earlier", "Later"]),
            },
        ],
    },
];

fn integer(
    params: &Parameters,
    key: &str,
    default: &str,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    let value = parameter(params, key, default).trim();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("{key} must be a whole number from {min} to {max}."));
    }
    value
        .parse::<usize>()
        .ok()
        .filter(|number| (min..=max).contains(number))
        .ok_or_else(|| format!("{key} must be a whole number from {min} to {max}."))
}

// Jiff intentionally discards offsets while parsing civil dates and clamps
// leap seconds to 59. Neither conversion is acceptable for an explicit-input
// utility, so validate the supported spelling before invoking its parser.
fn strict_datetime(input: &str, local_only: bool) -> Result<(), String> {
    let syntax = regex::Regex::new(r"^(?:[0-9]{4}|[+-][0-9]{6})-[0-9]{2}-[0-9]{2}[Tt ][0-9]{2}:[0-9]{2}(?::(?P<second>[0-9]{2})(?:[.,][0-9]{1,9})?)?(?P<offset>[Zz]|[+-][0-9]{2}(?::?[0-9]{2})?(?::?[0-9]{2})?)?$")
        .map_err(|_| "Could not validate the date/time format.".to_owned())?;
    let captures = syntax.captures(input).ok_or_else(|| "Use an ISO date/time with at most nine fractional digits and no bracketed timezone annotation.".to_owned())?;
    if captures
        .name("second")
        .is_some_and(|value| value.as_str() == "60")
    {
        return Err(
            "Leap-second values are not supported by Unix timestamps; seconds must be 00–59."
                .into(),
        );
    }
    let has_offset = captures.name("offset").is_some();
    if local_only && has_offset {
        return Err("Enter a local date/time without Z or an offset. Choose its timezone separately, or use the forward converter for an explicit instant.".into());
    }
    if !local_only && !has_offset {
        return Err("An explicit instant requires Z or a numeric UTC offset.".into());
    }
    Ok(())
}

fn reference(params: &Parameters) -> Result<Timestamp, String> {
    let value = parameter(params, "reference", "").trim();
    if value.len() > 128 || value.is_empty() {
        return Err(
            "Supply a reference instant in RFC3339 format. Use Now to capture the current time."
                .into(),
        );
    }
    strict_datetime(value, false)?;
    value
        .parse::<Timestamp>()
        .map_err(|_| "Reference must be an RFC3339 instant with Z or a numeric UTC offset.".into())
}

fn uuid_format(bytes: &[u8; 16], uppercase: bool, hyphens: bool, braces: bool) -> String {
    let digits = if uppercase {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut text = String::with_capacity(38);
    if braces {
        text.push('{');
    }
    for (index, byte) in bytes.iter().enumerate() {
        if hyphens && matches!(index, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        text.push(char::from(digits[usize::from(byte >> 4)]));
        text.push(char::from(digits[usize::from(byte & 15)]));
    }
    if braces {
        text.push('}');
    }
    text
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UuidInspection {
    pub valid: bool,
    pub canonical: Option<String>,
    pub version: Option<u8>,
    pub version_label: String,
    pub variant: String,
    pub timestamp: Option<String>,
    pub unix_milliseconds: Option<String>,
    pub notes: Vec<String>,
}

/// Inspect canonical 8-4-4-4-12 syntax only. Valid syntax does not imply assignment,
/// randomness, uniqueness, or a supported RFC version. No entropy is requested.
pub fn inspect_uuid(input: &str) -> Result<UuidInspection, String> {
    if input.len() > 128 {
        return Err("Use at most 128 bytes for a UUID.".into());
    }
    let trimmed = input.trim();
    let text = trimmed
        .strip_prefix('{')
        .and_then(|value| value.strip_suffix('}'))
        .unwrap_or(trimmed);
    let invalid = || UuidInspection {
        valid: false,
        canonical: None,
        version: None,
        version_label: "Invalid".into(),
        variant: "Unknown".into(),
        timestamp: None,
        unix_milliseconds: None,
        notes: vec!["Expected 8-4-4-4-12 hexadecimal UUID syntax.".into()],
    };
    if text.len() != 36 {
        return Ok(invalid());
    }
    let mut bytes = [0u8; 16];
    let mut nibble = 0usize;
    for (index, byte) in text.bytes().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Ok(invalid());
            }
            continue;
        }
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Ok(invalid()),
        };
        let Some(output) = bytes.get_mut(nibble / 2) else {
            return Ok(invalid());
        };
        *output = (*output << 4) | digit;
        nibble += 1;
    }
    if nibble != 32 {
        return Ok(invalid());
    }
    let nil = bytes.iter().all(|byte| *byte == 0);
    let max = bytes.iter().all(|byte| *byte == 255);
    let version = bytes[6] >> 4;
    let rfc = bytes[8] & 0xc0 == 0x80;
    let variant = if nil {
        "Nil"
    } else if max {
        "Max"
    } else if rfc {
        "RFC 9562"
    } else if bytes[8] & 0x80 == 0 {
        "NCS (legacy)"
    } else if bytes[8] & 0xe0 == 0xc0 {
        "Microsoft (legacy)"
    } else {
        "Reserved"
    };
    let version_label = if nil {
        "Nil UUID".into()
    } else if max {
        "Max UUID".into()
    } else {
        format!("v{version}")
    };
    let mut notes =
        vec!["Structure alone does not establish uniqueness or cryptographic randomness.".into()];
    if !nil && !max && (!rfc || !(1..=8).contains(&version)) {
        notes
            .push("This structure is not a supported RFC 9562 version/variant combination.".into());
    }
    let timestamp = if rfc && matches!(version, 1 | 6 | 7) {
        let nanos = if version == 7 {
            let millis = bytes[..6]
                .iter()
                .fold(0i128, |value, byte| (value << 8) | i128::from(*byte));
            millis * 1_000_000
        } else {
            let ticks = if version == 1 {
                (i128::from(u16::from_be_bytes([bytes[6], bytes[7]]) & 0xfff) << 48)
                    | (i128::from(u16::from_be_bytes([bytes[4], bytes[5]])) << 32)
                    | i128::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            } else {
                (i128::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])) << 28)
                    | (i128::from(u16::from_be_bytes([bytes[4], bytes[5]])) << 12)
                    | i128::from(u16::from_be_bytes([bytes[6], bytes[7]]) & 0xfff)
            };
            (ticks - 122_192_928_000_000_000) * 100
        };
        match Timestamp::from_nanosecond(nanos) {
            Ok(value) => Some(value),
            Err(_) => {
                notes.push("Embedded timestamp is outside the supported calendar range.".into());
                None
            }
        }
    } else {
        None
    };
    Ok(UuidInspection {
        valid: true,
        canonical: Some(uuid_format(&bytes, false, true, false)),
        version: if nil || max { None } else { Some(version) },
        version_label,
        variant: variant.into(),
        timestamp: timestamp.map(|value| value.to_string()),
        unix_milliseconds: timestamp
            .map(|value| value.as_nanosecond().div_euclid(1_000_000).to_string()),
        notes,
    })
}

fn generate_with(
    params: &Parameters,
    mut fill: impl FnMut(&mut [u8]) -> Result<(), String>,
) -> Result<Output, String> {
    let mode = parameter(params, "mode", "Nano ID");
    let count = integer(params, "count", "10", 1, 10_000)?;
    let length = if mode == "Nano ID" {
        integer(params, "length", "21", 4, 64)?
    } else {
        16
    };
    let mut bytes = vec![0u8; count * length];
    let stamp = if mode == "UUID v7" {
        Some(reference(params)?)
    } else {
        None
    };
    let milliseconds = if let Some(value) = stamp {
        let value = value.as_nanosecond().div_euclid(1_000_000);
        if !(0..=0xffff_ffff_ffff).contains(&value) {
            return Err(
                "UUID v7 requires a Unix millisecond timestamp between 0 and 281474976710655."
                    .into(),
            );
        }
        Some(value as u64)
    } else {
        None
    };
    if !matches!(mode, "Nano ID" | "UUID v4" | "UUID v7") {
        return Err("Choose Nano ID, UUID v4 or UUID v7.".into());
    }
    fill(&mut bytes)?;
    let mut ids = Vec::with_capacity(count);
    for raw in bytes.chunks_exact(length) {
        let id = if mode == "Nano ID" {
            // Exactly 64 distinct ASCII symbols divide 256: masking is unbiased.
            const ALPHABET: &[u8; 64] =
                b"_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
            raw.iter()
                .map(|byte| char::from(ALPHABET[usize::from(byte & 63)]))
                .collect()
        } else {
            let mut uuid = [0u8; 16];
            uuid.copy_from_slice(raw);
            if let Some(millis) = milliseconds {
                uuid[..6].copy_from_slice(&millis.to_be_bytes()[2..]);
            }
            uuid[6] = (uuid[6] & 0x0f) | if mode == "UUID v4" { 0x40 } else { 0x70 };
            uuid[8] = (uuid[8] & 0x3f) | 0x80;
            uuid_format(
                &uuid,
                parameter(params, "uppercase", "No") == "Yes",
                parameter(params, "hyphens", "Yes") == "Yes",
                parameter(params, "braces", "No") == "Yes",
            )
        };
        ids.push(id);
    }
    let text = ids.join("\n");
    Output::json(
        &json!({"tool":"nanoid-generator","action":"Generate","mode":mode,"count":count,
        "length":if mode == "Nano ID" {length} else {ids.first().map_or(0, String::len)},
        "ids":ids,"text":text,"reference":stamp.map(|value|value.to_string()),
        "filename": match mode {"UUID v4"=>"uuids-v4.txt","UUID v7"=>"uuids-v7.txt",_=>"nanoids.txt"},
        "notes":if mode == "UUID v7" {vec!["UUID v7 uses the captured millisecond timestamp and fresh random bits. Identifiers within one millisecond are not promised to be sorted."]} else {vec!["Identifiers use operating-system randomness. Uniqueness is probabilistic, not guaranteed."]}}),
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    match id {
        "nanoid-generator" => {
            match parameter(params, "action", "Generate") {
                "Inspect" => Output::json(
                    &json!({"tool":id,"action":"Inspect","inspection":inspect_uuid(input)?}),
                ),
                "Generate" => generate_with(params, |bytes| {
                    getrandom::fill(bytes).map_err(|_| "Operating-system random generation failed. No identifiers were generated.".into())
                }),
                _ => Err("Choose Generate or Inspect.".into()),
            }
        }
        "timestamp-converter" => timestamp_convert(input, params),
        "regex-library" => regex_run(input, params),
        _ => Err("This developer tool is unavailable.".into()),
    }
}

fn timezone(name: &str) -> Result<TimeZone, String> {
    if name.is_empty() || name.len() > 128 {
        return Err("Choose a bundled IANA time zone, such as UTC or Asia/Kolkata.".into());
    }
    let (canonical, bytes) =
        jiff_tzdb::get(name).ok_or_else(|| format!("Unknown bundled IANA time zone: {name}."))?;
    TimeZone::tzif(canonical, bytes).map_err(|error| format!("Could not load time zone: {error}"))
}

fn iso_offset(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let absolute = seconds.unsigned_abs();
    let (hours, minutes, remainder) = (absolute / 3600, (absolute % 3600) / 60, absolute % 60);
    if remainder == 0 {
        format!("{sign}{hours:02}:{minutes:02}")
    } else {
        format!("{sign}{hours:02}:{minutes:02}:{remainder:02}")
    }
}

fn unit_power(unit: &str) -> Result<u32, String> {
    match unit {
        "Seconds" => Ok(9),
        "Milliseconds" => Ok(6),
        "Microseconds" => Ok(3),
        "Nanoseconds" => Ok(0),
        _ => Err("Choose Auto, Seconds, Milliseconds, Microseconds or Nanoseconds.".into()),
    }
}

/// Exact decimal parsing, with no binary floating-point intermediate. Fractions
/// finer than a nanosecond are rejected unless the extra digits are all zero.
fn numeric_timestamp(input: &str, unit: &str) -> Result<(Timestamp, String), String> {
    let (negative, unsigned) = input
        .strip_prefix('-')
        .map_or((false, input), |value| (true, value));
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        || (unsigned.contains('.') && fraction.is_empty())
    {
        return Err("Use decimal digits with an optional minus sign and fraction; scientific notation is not accepted.".into());
    }
    let magnitude = whole
        .parse::<i128>()
        .map_err(|_| "Timestamp is outside the supported calendar range.".to_owned())?;
    let chosen = if unit == "Auto" {
        if magnitude >= 100_000_000_000_000_000 {
            "Nanoseconds"
        } else if magnitude >= 100_000_000_000_000 {
            "Microseconds"
        } else if magnitude >= 100_000_000_000 {
            "Milliseconds"
        } else {
            "Seconds"
        }
    } else {
        unit
    };
    let power = unit_power(chosen)?;
    let factor = 10i128.pow(power);
    let keep = usize::min(fraction.len(), power as usize);
    if fraction[keep..].bytes().any(|byte| byte != b'0') {
        return Err("This value has precision finer than one nanosecond.".into());
    }
    let fractional = if keep == 0 {
        0
    } else {
        fraction[..keep]
            .parse::<i128>()
            .map_err(|_| "Invalid timestamp fraction.".to_owned())?
            * 10i128.pow(power - keep as u32)
    };
    let nanos = magnitude
        .checked_mul(factor)
        .and_then(|value| value.checked_add(fractional))
        .ok_or_else(|| "Timestamp is outside the supported calendar range.".to_owned())?;
    let nanos = if negative { -nanos } else { nanos };
    Timestamp::from_nanosecond(nanos)
        .map(|stamp| (stamp, chosen.into()))
        .map_err(|_| {
            "Timestamp is outside the supported calendar range (-9999 through 9999).".into()
        })
}

fn civil_timestamp(
    input: &str,
    zone: &TimeZone,
    disambiguation: &str,
) -> Result<Timestamp, String> {
    strict_datetime(input, true)?;
    let civil = input.parse::<DateTime>().map_err(|_|"Use an ISO local date and time, such as 2026-11-01T01:30:00. Invalid calendar dates are rejected.".to_owned())?;
    let ambiguous = zone.to_ambiguous_timestamp(civil);
    let value = match disambiguation {
        "Reject" => ambiguous.unambiguous(),
        "Earlier" => ambiguous.earlier(),
        "Later" => ambiguous.later(),
        _ => return Err("Choose Reject, Earlier or Later for ambiguous local times.".into()),
    };
    value.map_err(|_|"This local date/time is ambiguous, nonexistent or outside the supported range. Choose Earlier/Later explicitly to resolve a daylight-saving transition, or enter an ISO instant with an offset.".into())
}

fn relative_time(stamp: Timestamp, reference: Timestamp) -> String {
    let delta = stamp.as_nanosecond() - reference.as_nanosecond();
    let magnitude = delta.abs();
    let (unit, seconds) = if magnitude < 60_000_000_000 {
        ("second", 1i128)
    } else if magnitude < 3_600_000_000_000 {
        ("minute", 60)
    } else if magnitude < 86_400_000_000_000 {
        ("hour", 3600)
    } else if magnitude < 604_800_000_000_000 {
        ("day", 86400)
    } else if magnitude < 2_592_000_000_000_000 {
        ("week", 604800)
    } else if magnitude < 31_536_000_000_000_000 {
        ("month", 2592000)
    } else {
        ("year", 31536000)
    };
    let unit_nanos = seconds * 1_000_000_000;
    // Mirrors nearest integer with half ties toward positive infinity.
    let value = (delta + unit_nanos / 2).div_euclid(unit_nanos);
    match (unit, value) {
        ("second", 0) => "now".into(),
        ("day", -1) => "yesterday".into(),
        ("day", 0) => "today".into(),
        ("day", 1) => "tomorrow".into(),
        ("week" | "month" | "year", -1) => format!("last {unit}"),
        ("week" | "month" | "year", 0) => format!("this {unit}"),
        ("week" | "month" | "year", 1) => format!("next {unit}"),
        _ => {
            let count = value.abs();
            let plural = if count == 1 { "" } else { "s" };
            if value < 0 {
                format!("{count} {unit}{plural} ago")
            } else {
                format!("in {count} {unit}{plural}")
            }
        }
    }
}

/// Convert one explicit value. The host supplies `reference` only on the user's
/// Calculate/Now action; this function never reads the clock or system timezone.
pub fn timestamp_convert(input: &str, params: &Parameters) -> Result<Output, String> {
    if input.len() > 512 {
        return Err("Use at most 512 bytes for a timestamp or date.".into());
    }
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter a timestamp, ISO date or now.".into());
    }
    let zone_name = parameter(params, "timezone", "UTC").trim();
    let zone = timezone(zone_name)?;
    let reference = reference(params)?;
    let unit = parameter(params, "unit", "Auto");
    let action = parameter(params, "action", "Convert");
    let policy = parameter(params, "disambiguation", "Reject");
    if !matches!(policy, "Reject" | "Earlier" | "Later") {
        return Err("Choose Reject, Earlier or Later for ambiguous local times.".into());
    }
    let (stamp, inferred) = if action == "Reverse" {
        (
            civil_timestamp(input, &zone, policy)?,
            "Calendar date".to_owned(),
        )
    } else if action != "Convert" {
        return Err("Choose Convert or Reverse.".into());
    } else if input.eq_ignore_ascii_case("now") {
        (reference, "Reference instant".to_owned())
    } else if input
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'-' | b'.'))
        && !input[1..].contains('-')
    {
        numeric_timestamp(input, unit)?
    } else if input.len() == 10
        && input.as_bytes().get(4) == Some(&b'-')
        && input.as_bytes().get(7) == Some(&b'-')
    {
        let date = input
            .parse::<Date>()
            .map_err(|_| "Invalid ISO calendar date. Use YYYY-MM-DD.".to_owned())?;
        (
            TimeZone::UTC
                .to_ambiguous_timestamp(date.at(0, 0, 0, 0))
                .unambiguous()
                .map_err(|_| "Date is outside the supported range.".to_owned())?,
            "ISO date (UTC)".to_owned(),
        )
    } else if input.contains('[') || input.contains(']') {
        return Err("Supply the named timezone separately; use an ISO date/time without bracket annotations.".into());
    } else if let Ok(stamp) = input.parse::<Timestamp>() {
        strict_datetime(input, false)?;
        (stamp, "ISO instant".to_owned())
    } else {
        (
            civil_timestamp(input, &zone, policy)?,
            "Local date/time".to_owned(),
        )
    };
    let local = stamp.to_zoned(zone.clone());
    let iso_week = local.date().iso_week_date();
    let raw_zones = parameter(
        params,
        "zones",
        "UTC,America/Los_Angeles,America/New_York,Europe/London,Europe/Berlin",
    );
    if raw_zones.len() > 4096 {
        return Err("Keep the comparison timezone list within 4 KiB and at most 32 zones.".into());
    }
    let mut names = vec![zone_name];
    for name in raw_zones
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        if !names.contains(&name) {
            names.push(name);
        }
        if names.len() > 32 {
            return Err("Compare at most 32 distinct time zones including the local zone.".into());
        }
    }
    let mut zones = Vec::with_capacity(names.len());
    for name in names {
        let value = stamp.to_zoned(timezone(name)?);
        zones.push(json!({"timezone":name,"local":format!("{}{}",value.datetime(),iso_offset(value.offset().seconds())),"offset":iso_offset(value.offset().seconds())}));
    }
    let nanos = stamp.as_nanosecond();
    let warnings = if policy != "Reject"
        && matches!(inferred.as_str(), "Calendar date" | "Local date/time")
    {
        vec![format!(
            "Local times use the explicit {policy} daylight-saving policy; a nonexistent time may shift across a clock transition."
        )]
    } else {
        vec![]
    };
    Output::json(
        &json!({"tool":"timestamp-converter","action":action,"input":input,"unit":unit,"inferredUnit":inferred,
        "timezone":zone_name,"reference":reference.to_string(),"nanoseconds":nanos.to_string(),"microseconds":nanos.div_euclid(1000).to_string(),
        "milliseconds":nanos.div_euclid(1_000_000).to_string(),"seconds":nanos.div_euclid(1_000_000_000).to_string(),
        "iso":stamp.to_string(),"local":format!("{}{}",local.datetime(),iso_offset(local.offset().seconds())),"rfc2822":stamp.to_zoned(TimeZone::UTC).strftime("%a, %d %b %Y %H:%M:%S %z").to_string(),
        "relative":relative_time(stamp,reference),"dayOfYear":local.day_of_year(),"isoWeek":iso_week.week(),"isoWeekYear":iso_week.year(),
        "zones":zones,"warnings":warnings,"tzdbVersion":jiff_tzdb::VERSION,
        "notes":["Numeric arithmetic is exact to nanoseconds. Integer units round toward negative infinity.","Auto units use absolute magnitude thresholds: 1e11 milliseconds, 1e14 microseconds, 1e17 nanoseconds; choose an explicit unit for ambiguous values.","Date-only inputs mean midnight UTC. Local date/time inputs use the selected timezone. Day and week numbers use that local calendar.","Relative time uses the captured reference, fixed 30-day months and 365-day years; it does not refresh automatically."]}),
    )
}

#[derive(Clone, Debug, Serialize)]
pub struct RegexLibraryEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub pattern: &'static str,
    pub flags: &'static str,
    pub sample: &'static str,
}
static REGEX_LIBRARY: &[RegexLibraryEntry] = &[
    RegexLibraryEntry {
        id: "email",
        name: "Email address",
        description: "Find common email-like strings; not a complete address validator.",
        pattern: "[\\w.+-]+@[\\w-]+\\.[\\w.-]+",
        flags: "g",
        sample: "Write to hello@example.test or editor@sample.test.",
    },
    RegexLibraryEntry {
        id: "url",
        name: "URL",
        description: "Find HTTP and HTTPS links in prose; confirm the result before opening.",
        pattern: "https?:\\/\\/[^\\s/$.?#].[^\\s]*",
        flags: "gi",
        sample: "Read https://example.test/docs and http://sample.test/help.",
    },
    RegexLibraryEntry {
        id: "phone",
        name: "Phone (international)",
        description: "Find phone-like digit groups; national numbering rules vary.",
        pattern: "\\+?\\d{1,3}[\\s.-]?\\(?\\d{2,4}\\)?[\\s.-]?\\d{3,4}[\\s.-]?\\d{3,4}",
        flags: "g",
        sample: "Call +44 20 7946 0123 or +1 202 555 0198.",
    },
    RegexLibraryEntry {
        id: "iso-date",
        name: "ISO date (YYYY-MM-DD)",
        description: "Find ISO-shaped dates; calendar validity requires a date parser.",
        pattern: "\\b(\\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])\\b",
        flags: "g",
        sample: "The dates are 2026-12-12 and 2024-02-29.",
    },
    RegexLibraryEntry {
        id: "time24",
        name: "Time (24h HH:MM)",
        description: "Match 24-hour hours and minutes.",
        pattern: "\\b([01]\\d|2[0-3]):([0-5]\\d)\\b",
        flags: "g",
        sample: "Sessions start at 09:30 and 18:45.",
    },
    RegexLibraryEntry {
        id: "ipv4",
        name: "IPv4 address",
        description: "Find dotted-decimal IPv4 addresses.",
        pattern: "\\b(?:(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\.){3}(?:25[0-5]|2[0-4]\\d|1?\\d?\\d)\\b",
        flags: "g",
        sample: "Local endpoints: 127.0.0.1 and 192.0.2.10.",
    },
    RegexLibraryEntry {
        id: "hex-color",
        name: "Hex color",
        description: "Find three- or six-digit CSS hex colors.",
        pattern: "#(?:[0-9a-fA-F]{3}){1,2}\\b",
        flags: "g",
        sample: "Use #abc, #12A4ef and #000000.",
    },
    RegexLibraryEntry {
        id: "uuid",
        name: "UUID",
        description: "Find canonical RFC-variant UUID version 1 through 8 strings.",
        pattern: "\\b[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\\b",
        flags: "gi",
        sample: "ID: 550e8400-e29b-41d4-a716-446655440000",
    },
    RegexLibraryEntry {
        id: "slug",
        name: "Slug",
        description: "Check lowercase hyphen-separated slugs, one per line.",
        pattern: "^[a-z0-9]+(?:-[a-z0-9]+)*$",
        flags: "gm",
        sample: "first-post\nrelease-2026\nNot a slug",
    },
    RegexLibraryEntry {
        id: "strong-password",
        name: "Strong password",
        description: "Illustrate character-class checks; this is not a password-strength assessment.",
        pattern: "^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d)(?=.*[^\\w\\s]).{12,}$",
        flags: "gm",
        sample: "ExampleOnly-2026!\nshort",
    },
    RegexLibraryEntry {
        id: "hashtag",
        name: "Hashtag",
        description: "Find Unicode hashtags separated from word characters.",
        pattern: "(?<![\\w#])#[\\p{L}\\p{N}_]+",
        flags: "gu",
        sample: "Explore #Rust and #世界, but skip word#inside.",
    },
    RegexLibraryEntry {
        id: "duplicate-words",
        name: "Duplicate words",
        description: "Find adjacent repeated ASCII-style words.",
        pattern: "\\b(\\w+)\\s+\\1\\b",
        flags: "gi",
        sample: "This this sentence has a repeated repeated word.",
    },
    RegexLibraryEntry {
        id: "trailing-whitespace",
        name: "Trailing whitespace",
        description: "Find spaces or tabs at the ends of lines.",
        pattern: "[ \\t]+$",
        flags: "gm",
        sample: "first line  \nsecond line\t\nclean",
    },
    RegexLibraryEntry {
        id: "html-tag",
        name: "HTML tag",
        description: "Find simple HTML tag shapes; use an HTML parser for actual documents.",
        pattern: "<\\/?([a-z][a-z0-9]*)\\b[^>]*>",
        flags: "gi",
        sample: "<p class=\"note\">Hello <strong>reader</strong></p>",
    },
    RegexLibraryEntry {
        id: "semver",
        name: "Semantic version",
        description: "Find common semantic-version shapes; use a SemVer parser for strict validation.",
        pattern: "\\bv?(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-([\\w.-]+))?\\b",
        flags: "g",
        sample: "Versions: 1.2.3, v2.0.0-beta.1 and 0.9.0.",
    },
    RegexLibraryEntry {
        id: "credit-card",
        name: "Credit card (digits)",
        description: "Find card-like digit groups; this does not validate payment details.",
        pattern: "\\b(?:\\d[ -]?){13,16}\\b",
        flags: "g",
        sample: "Synthetic number: 4111 1111 1111 1111",
    },
];
pub fn regex_library() -> &'static [RegexLibraryEntry] {
    REGEX_LIBRARY
}

// User text is registered as data, never interpolated into this fixed program.
// Desktop callers must use the parent process's deadline-controlled worker:
// Boa VM loop limits do not interrupt a backtracking regex engine search.
const REGEX_SCRIPT: &str = r#"
(() => {
    'use strict';
    const request = POLYMATH_REGEX_INPUT;
    const input = request.input;
    const flags = request.flags;
    const re = new RegExp(request.pattern, flags + 'd');
    const limit = 5000;
    const budget = 1048576;
    let used = 0;
    let truncated = false;
    const matches = [];
    const rawMatches = [];
    function account(n) {
        used += n;
        if (used > budget) throw new Error('Match and replacement data exceeds the 1 MiB character budget. Use a smaller input or fewer captures.');
    }
    function safeText(text) {
        let lossless = true;
        let display = '';
        for (let i = 0; i < text.length; i++) {
            const n = text.charCodeAt(i);
            if (n >= 0xD800 && n <= 0xDBFF) {
                const next = text.charCodeAt(i + 1);
                if (next >= 0xDC00 && next <= 0xDFFF) { display += text[i] + text[++i]; }
                else { display += '\uFFFD'; lossless = false; }
            } else if (n >= 0xDC00 && n <= 0xDFFF) { display += '\uFFFD'; lossless = false; }
            else { display += text[i]; }
        }
        const value = {text:display, textLossless:lossless};
        if (!lossless) {
            value.utf16 = [];
            for (let i = 0; i < text.length; i++) value.utf16.push(text.charCodeAt(i));
        }
        return value;
    }
    function capture(text, range, index) {
        account((text === undefined ? 0 : text.length) + 32);
        if (text === undefined) return {index:index,start:null,end:null,text:null,textLossless:true};
        return Object.assign({index:index,start:range[0],end:range[1]}, safeText(text));
    }
    if (request.pattern.length !== 0) {
        while (true) {
            const m = re.exec(input);
            if (m === null) break;
            if (matches.length === limit) { truncated = true; break; }
            const captures = [];
            for (let i = 1; i < m.length; i++) captures.push(capture(m[i],m.indices[i],i));
            const groups = Object.create(null);
            if (m.groups !== undefined) {
                for (const name of Object.keys(m.groups)) groups[name] = capture(m.groups[name],m.indices.groups[name],null);
            }
            account(m[0].length + 64);
            matches.push(Object.assign({start:m.index,end:m.index+m[0].length,captures:captures,groups:groups},safeText(m[0])));
            rawMatches.push(m);
            if (!re.global) break;
            if (m[0].length === 0) {
                let next = re.lastIndex + 1;
                if (re.unicode && re.lastIndex < input.length) {
                    const hi = input.charCodeAt(re.lastIndex), lo = input.charCodeAt(re.lastIndex+1);
                    if (hi >= 0xD800 && hi <= 0xDBFF && lo >= 0xDC00 && lo <= 0xDFFF) next++;
                }
                re.lastIndex = next;
            }
        }
    }
    let replacement = null;
    if (request.replace) {
        if (truncated) throw new Error('More than 5000 matches. Reduce the input before replacing so no matches are silently omitted.');
        const pieces = [];
        let outputLength = 0;
        function append(text) {
            outputLength += text.length;
            if (outputLength > budget) throw new Error('Replacement exceeds the 1 MiB character budget. Use a smaller input or replacement.');
            pieces.push(text);
        }
        let previous = 0;
        for (const m of rawMatches) {
            append(input.slice(previous,m.index));
            const r = request.replacement;
            for (let i = 0; i < r.length; i++) {
                if (r[i] !== '$' || i + 1 >= r.length) { append(r[i]); continue; }
                const next = r[i+1];
                if (next === '$') { append('$'); i++; }
                else if (next === '&') { append(m[0]); i++; }
                else if (next === '`') { append(input.slice(0,m.index)); i++; }
                else if (next === "'") { append(input.slice(m.index+m[0].length)); i++; }
                else if (next === '<' && m.groups !== undefined) {
                    const end = r.indexOf('>',i+2);
                    if (end < 0) { append('$'); }
                    else { append(m.groups[r.slice(i+2,end)] || ''); i=end; }
                } else if (next >= '0' && next <= '9') {
                    let n = Number(next), consumed = 1;
                    const second = r[i+2];
                    if (second >= '0' && second <= '9') {
                        const two = n*10+Number(second);
                        if (two > 0 && two < m.length) { n=two; consumed=2; }
                    }
                    if (n > 0 && n < m.length) { append(m[n] || ''); i+=consumed; }
                    else { append('$'); }
                } else { append('$'); }
            }
            previous = m.index+m[0].length;
        }
        append(input.slice(previous));
        account(outputLength);
        replacement = safeText(pieces.join(''));
    }
    return JSON.stringify({tool:'regex-library',action:'Test',pattern:request.pattern,flags:flags,
        count:matches.length,truncated:truncated,
        offsetUnit:'UTF-16 code units',matches:matches,replacement:replacement,
        notes:[request.pattern.length===0?'Enter a pattern to begin.':'JavaScript regular-expression semantics; capture ranges use UTF-16 code units.',
        'Unpaired UTF-16 surrogate results are displayed with a replacement character; the exact code units remain available in utf16.',
        'Pattern examples identify shapes and are not comprehensive validators.']});
})()
"#;

// Boa 0.22's RegExp.source over-escapes existing slash escapes. Serialize the
// original validated pattern directly, following ECMAScript literal grammar.
fn regex_literal(pattern: &str, flags: &str) -> String {
    let mut source = String::with_capacity(pattern.len() + 16);
    let mut escaped = false;
    let mut in_class = false;
    for ch in pattern.chars() {
        let line_escape = match ch {
            '\n' => Some("n"),
            '\r' => Some("r"),
            '\u{2028}' => Some("u2028"),
            '\u{2029}' => Some("u2029"),
            _ => None,
        };
        if let Some(suffix) = line_escape {
            if !escaped {
                source.push('\\');
            }
            source.push_str(suffix);
            escaped = false;
            continue;
        }
        if escaped {
            source.push(ch);
            escaped = false;
        } else if ch == '\\' {
            source.push(ch);
            escaped = true;
        } else {
            if ch == '/' && !in_class {
                source.push('\\');
            }
            source.push(ch);
            if ch == '[' {
                in_class = true;
            } else if ch == ']' {
                in_class = false;
            }
        }
    }
    if source.is_empty() {
        source.push_str("(?:)");
    }
    let canonical_flags: String = "gimsuy"
        .chars()
        .filter(|flag| flags.contains(*flag))
        .collect();
    format!("/{source}/{canonical_flags}")
}

fn regex_run(input: &str, params: &Parameters) -> Result<Output, String> {
    if parameter(params, "action", "Test") == "Browse" {
        return Output::json(
            &json!({"tool":"regex-library","action":"Browse","entries":regex_library(),"count":REGEX_LIBRARY.len()}),
        );
    }
    if parameter(params, "action", "Test") != "Test" {
        return Err("Choose Browse or Test.".into());
    }
    let pattern = parameter(params, "pattern", r"([\w.]+)@([\w.]+\.\w+)");
    let flags = parameter(params, "flags", "g");
    let replacement = parameter(params, "replacement", "<$1 at $2>");
    if input.len() > 65_536 {
        return Err("Use at most 64 KiB of UTF-8 test text.".into());
    }
    if pattern.len() > 4096 || replacement.len() > 4096 {
        return Err("Keep the pattern and replacement within 4 KiB each.".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    if flags
        .chars()
        .any(|flag| !matches!(flag, 'g' | 'i' | 'm' | 's' | 'u' | 'y') || !seen.insert(flag))
    {
        return Err("Use each supported JavaScript flag at most once: g, i, m, s, u, y.".into());
    }
    let mut context = Context::default();
    context
        .runtime_limits_mut()
        .set_loop_iteration_limit(2_000_000);
    context.runtime_limits_mut().set_recursion_limit(64);
    let data = JsValue::from_json(
        &json!({"input":input,"pattern":pattern,"flags":flags,
        "replace":parameter(params,"replace","No")=="Yes","replacement":replacement}),
        &mut context,
    )
    .map_err(|error| format!("Could not prepare regex data: {error}"))?;
    context
        .register_global_property(js_string!("POLYMATH_REGEX_INPUT"), data, Attribute::empty())
        .map_err(|error| format!("Could not prepare regex context: {error}"))?;
    let value = context
        .eval(Source::from_bytes(REGEX_SCRIPT))
        .map_err(|error| {
            let reason = error
                .try_native(&mut context)
                .map(|native| native.message().to_owned())
                .unwrap_or_else(|_| {
                    "The expression exceeded the evaluator's execution limits or could not be evaluated."
                        .to_owned()
                });
            format!("Regex error: {reason}")
        })?;
    let text = value
        .as_string()
        .ok_or("Regex evaluator returned an unexpected result.")?
        .to_std_string()
        .map_err(|_| "Regex evaluator returned invalid Unicode.".to_owned())?;
    if text.len() > crate::MAX_OUTPUT_BYTES {
        return Err("Regex result exceeds the 4 MiB output budget.".into());
    }
    let mut value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| format!("Could not decode regex result: {error}"))?;
    value["literal"] = json!(regex_literal(pattern, flags));
    Output::json(&value)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }
    fn value(output: Output) -> serde_json::Value {
        serde_json::from_str(&output.text).expect("JSON")
    }
    fn time(input: &str, extra: &[(&str, &str)]) -> Result<serde_json::Value, String> {
        let mut parameters = params(&[
            ("reference", "2026-01-01T00:00:00Z"),
            ("zones", ""),
            ("timezone", "UTC"),
        ]);
        parameters.extend(params(extra));
        timestamp_convert(input, &parameters).map(value)
    }
    #[test]
    fn nano_alphabet_uniform_mapping_and_entropy_errors() {
        let output = value(
            generate_with(&params(&[("length", "64"), ("count", "4")]), |bytes| {
                for (index, byte) in bytes.iter_mut().enumerate() {
                    *byte = index as u8;
                }
                Ok(())
            })
            .expect("generated"),
        );
        let mut counts = std::collections::BTreeMap::new();
        for id in output["ids"].as_array().expect("ids") {
            for ch in id.as_str().expect("id").chars() {
                *counts.entry(ch).or_insert(0) += 1;
            }
        }
        assert_eq!(counts.len(), 64);
        assert!(counts.values().all(|count| *count == 4));
        assert!(!output["text"].as_str().expect("text").ends_with('\n'));
        assert!(generate_with(&Parameters::new(), |_| Err("entropy unavailable".into())).is_err());
        for (key, bad) in [
            ("length", "3"),
            ("length", "65"),
            ("count", "0"),
            ("count", "10001"),
            ("count", "2.5"),
        ] {
            assert!(
                generate_with(&params(&[(key, bad)]), |_| panic!(
                    "invalid request must not read entropy"
                ))
                .is_err()
            );
        }
    }
    #[test]
    fn uuid_generators_set_version_variant_and_explicit_v7_time() {
        let generated = value(
            generate_with(
                &params(&[
                    ("mode", "UUID v4"),
                    ("count", "1"),
                    ("uppercase", "Yes"),
                    ("braces", "Yes"),
                ]),
                |bytes| {
                    bytes.fill(255);
                    Ok(())
                },
            )
            .expect("UUID"),
        );
        assert_eq!(
            generated["ids"][0],
            "{FFFFFFFF-FFFF-4FFF-BFFF-FFFFFFFFFFFF}"
        );
        let generated = value(
            generate_with(
                &params(&[
                    ("mode", "UUID v7"),
                    ("count", "1"),
                    ("reference", "2023-07-01T02:18:20.544Z"),
                ]),
                |bytes| {
                    bytes.fill(0);
                    Ok(())
                },
            )
            .expect("v7"),
        );
        assert_eq!(generated["ids"][0], "01890f3e-7c00-7000-8000-000000000000");
        assert!(
            generate_with(&params(&[("mode", "UUID v7")]), |_| panic!(
                "missing reference must not use entropy"
            ))
            .is_err()
        );
        assert!(
            generate_with(
                &params(&[("mode", "UUID v7"), ("reference", "1969-12-31T23:59:59Z")]),
                |_| panic!("negative time must not use entropy")
            )
            .is_err()
        );
    }
    #[test]
    fn uuid_inspector_handles_reserved_forms_and_embedded_dates() {
        let result = inspect_uuid(" {01890F3E-7C00-7000-8000-000000000000} ").expect("inspection");
        assert!(result.valid);
        assert_eq!(result.version, Some(7));
        assert_eq!(
            result.timestamp.as_deref(),
            Some("2023-07-01T02:18:20.544Z")
        );
        assert_eq!(
            inspect_uuid("00000000-0000-0000-0000-000000000000")
                .expect("nil")
                .version_label,
            "Nil UUID"
        );
        assert_eq!(
            inspect_uuid("ffffffff-ffff-ffff-ffff-ffffffffffff")
                .expect("max")
                .version_label,
            "Max UUID"
        );
        assert_eq!(
            inspect_uuid("00000000-0000-0000-8000-000000000001")
                .expect("v0")
                .version_label,
            "v0"
        );
        assert!(
            !inspect_uuid("01890f3e7c0070008000000000000000")
                .expect("invalid")
                .valid
        );
        let v1 = inspect_uuid("c232ab00-9414-11ec-b3c8-9f6bdeced846").expect("v1");
        let v6 = inspect_uuid("1ec9414c-232a-6b00-b3c8-9f6bdeced846").expect("v6");
        assert_eq!(v1.timestamp, v6.timestamp);
        assert_eq!(v6.timestamp.as_deref(), Some("2022-02-22T19:22:22Z"));
    }
    #[test]
    fn timestamps_preserve_nanoseconds_and_floor_negative_units() {
        let result = time("-0.000000001", &[("unit", "Seconds")]).expect("negative fraction");
        assert_eq!(result["nanoseconds"], "-1");
        assert_eq!(result["seconds"], "-1");
        assert_eq!(result["milliseconds"], "-1");
        assert_eq!(result["iso"], "1969-12-31T23:59:59.999999999Z");
        let result = time("1704067200123456789", &[("unit", "Nanoseconds")]).expect("exact ns");
        assert_eq!(result["nanoseconds"], "1704067200123456789");
        assert_eq!(result["iso"], "2024-01-01T00:00:00.123456789Z");
        assert_eq!(
            time("100000000000", &[]).expect("auto")["inferredUnit"],
            "Milliseconds"
        );
        for invalid in [
            "1e3",
            "+1",
            "NaN",
            "2024-02-30",
            "0.0000000001",
            "99999999999999999999999999999999999999999999",
        ] {
            assert!(time(invalid, &[]).is_err(), "{invalid}");
        }
        assert!(timestamp_convert("now", &Parameters::new()).is_err());
    }
    #[test]
    fn timestamp_offsets_use_complete_iso_minutes_and_historical_seconds() {
        assert_eq!(iso_offset(0), "+00:00");
        assert_eq!(iso_offset(-18000), "-05:00");
        assert_eq!(iso_offset(19800), "+05:30");
        assert_eq!(iso_offset(21208), "+05:53:28");
        let result = time("1700000000", &[]).expect("UTC");
        assert_eq!(result["local"], "2023-11-14T22:13:20+00:00");
        assert_eq!(result["zones"][0]["offset"], "+00:00");
    }
    #[test]
    fn timezone_calendar_and_reverse_fold_policy_are_explicit() {
        let result =
            time("2020-12-31T23:30:00Z", &[("timezone", "Asia/Kolkata")]).expect("local calendar");
        assert_eq!(result["dayOfYear"], 1);
        assert_eq!(result["isoWeek"], 53);
        assert_eq!(result["isoWeekYear"], 2020);
        assert_eq!(result["rfc2822"], "Thu, 31 Dec 2020 23:30:00 +0000");
        let options = [("action", "Reverse"), ("timezone", "America/New_York")];
        assert!(time("2026-11-01T01:30:00", &options).is_err());
        assert!(time("2026-03-08T02:30:00", &options).is_err());
        let early = time(
            "2026-11-01T01:30:00",
            &[
                ("action", "Reverse"),
                ("timezone", "America/New_York"),
                ("disambiguation", "Earlier"),
            ],
        )
        .expect("fold earlier");
        let late = time(
            "2026-11-01T01:30:00",
            &[
                ("action", "Reverse"),
                ("timezone", "America/New_York"),
                ("disambiguation", "Later"),
            ],
        )
        .expect("fold later");
        assert_eq!(early["iso"], "2026-11-01T05:30:00Z");
        assert_eq!(late["iso"], "2026-11-01T06:30:00Z");
        assert!(time("now", &[("zones", "Mars/Olympus")]).is_err());
        let result = time("NOW", &[("zones", "UTC,UTC,Asia/Kolkata,UTC")]).expect("dedup");
        assert_eq!(result["zones"].as_array().expect("zones").len(), 2);
    }
    #[test]
    fn civil_offsets_and_leap_seconds_are_never_silently_discarded() {
        for input in [
            "2024-01-01T00:00:00Z",
            "2024-01-01T00:00:00+05:30",
            "2024-01-01T00:00:00[Asia/Kolkata]",
        ] {
            assert!(time(input, &[("action", "Reverse")]).is_err(), "{input}");
        }
        for input in [
            "2016-12-31T23:59:60Z",
            "2016-12-31T23:59:60",
            "2016-12-31T23:59:60.5+00:00",
        ] {
            assert!(time(input, &[]).is_err(), "{input}");
            assert!(time(input, &[("action", "Reverse")]).is_err(), "{input}");
        }
        for bad in ["2016-12-31T23:59:60Z", "2024-01-01T00:00:00Z[UTC]"] {
            assert!(time("now", &[("reference", bad)]).is_err());
            assert!(
                generate_with(
                    &params(&[("mode", "UUID v7"), ("reference", bad)]),
                    |_| panic!("invalid reference must not use entropy")
                )
                .is_err()
            );
        }
        assert!(time("2024-01-01T00:00:00.123456789", &[("action", "Reverse")]).is_ok());
    }
    #[test]
    fn relative_time_rounding_uses_frozen_reference() {
        for (delta, expected) in [
            ("0", "now"),
            ("90", "in 2 minutes"),
            ("-90", "1 minute ago"),
            ("86400", "tomorrow"),
            ("604800", "next week"),
            ("31536000", "next year"),
        ] {
            let result = time(
                delta,
                &[("reference", "1970-01-01T00:00:00Z"), ("unit", "Seconds")],
            )
            .expect("relative");
            assert_eq!(result["relative"], expected);
        }
    }
    #[test]
    fn javascript_regex_supports_lookbehind_backreferences_and_replacement_tokens() {
        let result = value(
            regex_run(
                "foobar foofoo",
                &params(&[("pattern", r"(?<=foo)bar|\b(foo)\1\b"), ("flags", "g")]),
            )
            .expect("JS features"),
        );
        assert_eq!(result["count"], 2);
        assert_eq!(result["matches"][0]["text"], "bar");
        assert_eq!(result["matches"][1]["captures"][0]["text"], "foo");
        let result = value(
            regex_run(
                "ab",
                &params(&[
                    ("pattern", r"(a)(?<tail>b)?"),
                    ("replace", "Yes"),
                    ("replacement", "$&-$1-$<tail>-$2-$$"),
                ]),
            )
            .expect("replacement"),
        );
        assert_eq!(result["replacement"]["text"], "ab-a-b-b-$");
        assert_eq!(result["matches"][0]["groups"]["tail"]["start"], 1);
        assert!(regex_run("a", &params(&[("pattern", "[")])).is_err());
        assert!(regex_run("a", &params(&[("flags", "gg")])).is_err());
    }
    #[test]
    fn javascript_regex_preserves_utf16_halves_and_progresses_empty_matches() {
        let result = value(
            regex_run("🌍X", &params(&[("pattern", "."), ("flags", "g")])).expect("surrogates"),
        );
        assert_eq!(result["count"], 3);
        assert_eq!(result["matches"][0]["utf16"], json!([55356]));
        assert_eq!(result["matches"][0]["textLossless"], false);
        let result = value(
            regex_run("🌍X", &params(&[("pattern", "(?=.)"), ("flags", "gu")]))
                .expect("zero width"),
        );
        assert_eq!(result["count"], 2);
        assert_eq!(result["matches"][1]["start"], 2);
        let result = value(
            regex_run("🌍", &params(&[("pattern", "."), ("flags", "u")])).expect("whole scalar"),
        );
        assert_eq!(result["matches"][0]["text"], "🌍");
        assert_eq!(result["matches"][0]["end"], 2);
    }
    #[test]
    fn copied_regex_literals_preserve_slashes_and_line_terminators() {
        assert_eq!(
            regex_literal(r"https?:\/\/[^\s/$.?#].[^\s]*", "ig"),
            r"/https?:\/\/[^\s/$.?#].[^\s]*/gi"
        );
        assert_eq!(regex_literal("a/b", "g"), r"/a\/b/g");
        assert_eq!(regex_literal(r"[a/b]", ""), "/[a/b]/");
        assert_eq!(regex_literal(r"a\/b", ""), r"/a\/b/");
        assert_eq!(
            regex_literal("\n\r\u{2028}\u{2029}", ""),
            r"/\n\r\u2028\u2029/"
        );
        assert_eq!(regex_literal("\\\n", ""), r"/\n/");
        assert_eq!(regex_literal("", ""), "/(?:)/");
    }
    #[test]
    fn regex_errors_keep_actionable_reasons_without_engine_stack_traces() {
        let syntax = regex_run("text", &params(&[("pattern", "[")]))
            .expect_err("unfinished character class must fail");
        assert!(syntax.starts_with("Regex error: "));
        assert!(syntax.len() > "Regex error: ".len());
        let budget = regex_run(
            &"a".repeat(5001),
            &params(&[("pattern", "a"), ("replace", "Yes")]),
        )
        .expect_err("partial replacement must fail");
        assert!(budget.starts_with("Regex error: More than 5000 matches."));
        assert!(budget.contains("Reduce the input"));
        for error in [syntax, budget] {
            assert!(!error.contains("\n    at "));
            assert!(!error.contains("unknown at:"));
            assert!(!error.contains("<main>"));
        }
    }
    #[test]
    fn regex_bounds_and_preset_library_are_complete() {
        assert_eq!(regex_library().len(), 16);
        let ids: std::collections::BTreeSet<_> =
            regex_library().iter().map(|entry| entry.id).collect();
        assert_eq!(ids.len(), 16);
        for entry in regex_library() {
            assert!(
                regex_run(
                    entry.sample,
                    &params(&[("pattern", entry.pattern), ("flags", entry.flags)])
                )
                .is_ok(),
                "{}",
                entry.id
            );
        }
        let output =
            value(regex_run(&"a".repeat(5001), &params(&[("pattern", "a")])).expect("truncated"));
        assert_eq!(output["count"], 5000);
        assert_eq!(output["truncated"], true);
        assert!(
            regex_run(
                &"a".repeat(5001),
                &params(&[("pattern", "a"), ("replace", "Yes")])
            )
            .is_err()
        );
        assert!(regex_run(&"a".repeat(65_537), &Parameters::new()).is_err());
        assert!(regex_run("", &params(&[("pattern", &"a".repeat(4097))])).is_err());
    }
}
