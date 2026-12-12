//! Pure time-workspace calculations using explicit reference instants.
//! Pinned dependencies: jiff 0.2.46, jiff-tzdb 0.1.10, serde, serde_json.
//! No clock reads, OS timezone discovery, files, network, execution or unsafe.
use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::{AmbiguousOffset, TimeZone};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::fmt;

pub const MAX_RAW_ZONES: usize = 64;
pub const MAX_COMPARISON_ZONES: usize = 32;
pub const MAX_ZONE_BYTES: usize = 128;
pub const MAX_LABEL_BYTES: usize = 512;
const NS: i128 = 1_000_000_000;
const DAY_SECONDS: i128 = 86_400;
const DEFAULT_ZONES: &[&str] = &[
    "UTC",
    "America/New_York",
    "Europe/London",
    "Asia/Kolkata",
    "Asia/Tokyo",
];
const WEEKDAY_POLICY: &str =
    "target-zone dates [reference date, target date), Monday-Friday; no holidays";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Error {
    pub class: String,
    pub message: String,
}
impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}
impl std::error::Error for Error {}
type Result<T> = std::result::Result<T, Error>;
fn error(class: &str, message: impl Into<String>) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
    }
}
fn range_error() -> Error {
    error(
        "TimeRange",
        "This value is outside the supported calendar or duration range.",
    )
}

pub fn available_zones() -> Vec<String> {
    let mut names: Vec<_> = jiff_tzdb::available().map(str::to_owned).collect();
    names.sort();
    names
}
pub fn tzdb_version() -> Option<&'static str> {
    jiff_tzdb::VERSION
}
fn zone(name: &str) -> Result<TimeZone> {
    if name.is_empty() || name.len() > MAX_ZONE_BYTES || name.chars().any(char::is_control) {
        return Err(error(
            "InvalidTimeZone",
            "Choose a bundled IANA time zone of at most 128 bytes.",
        ));
    }
    let (canonical, bytes) = jiff_tzdb::get(name).ok_or_else(|| {
        error(
            "InvalidTimeZone",
            format!("Unknown bundled IANA time zone: {name}."),
        )
    })?;
    TimeZone::tzif(canonical, bytes).map_err(|_| {
        error(
            "InvalidTimeZone",
            "The bundled time-zone data could not be loaded.",
        )
    })
}
fn object<'a>(request: &'a Value, allowed: &[&str]) -> Result<&'a Map<String, Value>> {
    let value = request
        .as_object()
        .ok_or_else(|| error("InvalidRequest", "Supply a request object."))?;
    if value.len() > 12 || value.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err(error(
            "InvalidOption",
            "This request contains an unsupported option.",
        ));
    }
    Ok(value)
}
fn required<'a>(object: &'a Map<String, Value>, key: &str, class: &str) -> Result<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| error(class, format!("Supply {key} explicitly as text.")))
}
fn optional<'a>(object: &'a Map<String, Value>, key: &str, fallback: &'a str) -> Result<&'a str> {
    match object.get(key) {
        None => Ok(fallback),
        Some(Value::String(value)) => Ok(value),
        Some(_) => Err(error("InvalidOption", format!("{key} must be text."))),
    }
}
fn policy(value: &str) -> Result<()> {
    if matches!(value, "Reject" | "Earlier" | "Later") {
        Ok(())
    } else {
        Err(error(
            "InvalidOption",
            "Choose Reject, Earlier or Later for local clock transitions.",
        ))
    }
}
fn decimal_pair(bytes: &[u8], start: usize) -> Option<u8> {
    let pair = bytes.get(start..start.checked_add(2)?)?;
    if !pair.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some((pair[0] - b'0') * 10 + pair[1] - b'0')
}
fn valid_date_time_prefix(bytes: &[u8], with_seconds: bool) -> bool {
    let length = if with_seconds { 19 } else { 16 };
    if bytes.len() < length {
        return false;
    }
    for (position, byte) in bytes[..length].iter().enumerate() {
        let separator = match position {
            4 | 7 => Some(b'-'),
            10 => Some(b'T'),
            13 | 16 => Some(b':'),
            _ => None,
        };
        if separator.map_or(!byte.is_ascii_digit(), |expected| *byte != expected) {
            return false;
        }
    }
    bytes[..4] != *b"0000"
        && decimal_pair(bytes, 11).is_some_and(|hour| hour < 24)
        && decimal_pair(bytes, 14).is_some_and(|minute| minute < 60)
        && (!with_seconds || decimal_pair(bytes, 17).is_some_and(|second| second < 60))
}
/// Strict explicit-offset ISO instant. Jiff may accept additional grammar or
/// normalize leap seconds, so those forms are rejected before its parser.
pub fn parse_instant(text: &str) -> Result<Timestamp> {
    let invalid = || {
        error(
            "InvalidInstant",
            "Use YYYY-MM-DDTHH:MM:SS[.fraction] with Z or an explicit ±HH:MM offset; invalid dates and leap seconds are rejected.",
        )
    };
    let bytes = text.as_bytes();
    if bytes.len() > 64 || !valid_date_time_prefix(bytes, true) {
        return Err(invalid());
    }
    let mut at = 19;
    if bytes.get(at) == Some(&b'.') {
        at += 1;
        let start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if !(1..=9).contains(&(at - start)) {
            return Err(invalid());
        }
    }
    let tail = bytes.get(at..).ok_or_else(invalid)?;
    if tail != b"Z" {
        if tail.len() != 6
            || !matches!(tail.first(), Some(b'+' | b'-'))
            || tail.get(3) != Some(&b':')
            || !decimal_pair(tail, 1).is_some_and(|hour| hour < 24)
            || !decimal_pair(tail, 4).is_some_and(|minute| minute < 60)
        {
            return Err(invalid());
        }
    }
    let value = text.parse::<Timestamp>().map_err(|_| invalid())?;
    if value.to_zoned(TimeZone::UTC).year() < 1 {
        return Err(invalid());
    }
    Ok(value)
}
fn parse_local(text: &str) -> Result<DateTime> {
    let invalid = || {
        error(
            "InvalidLocalTime",
            "Use a valid local YYYY-MM-DDTHH:MM[:SS] and select its zone separately; offsets and leap seconds are not accepted here.",
        )
    };
    if !matches!(text.len(), 16 | 19) || !valid_date_time_prefix(text.as_bytes(), text.len() == 19)
    {
        return Err(invalid());
    }
    text.parse::<DateTime>().map_err(|_| invalid())
}
fn resolve(
    local: &str,
    selected: &TimeZone,
    chosen_policy: &str,
) -> Result<(Timestamp, &'static str)> {
    policy(chosen_policy)?;
    let civil = parse_local(local)?;
    let ambiguous = selected.to_ambiguous_timestamp(civil);
    let resolution = match ambiguous.offset() {
        AmbiguousOffset::Unambiguous { .. } => "unique",
        AmbiguousOffset::Gap { .. } => "gap",
        AmbiguousOffset::Fold { .. } => "fold",
    };
    if chosen_policy == "Reject" && resolution != "unique" {
        return Err(error(
            if resolution == "gap" {
                "NonexistentLocalTime"
            } else {
                "AmbiguousLocalTime"
            },
            if resolution == "gap" {
                "This local time does not exist because the clock moved forward. Choose Earlier or Later explicitly."
            } else {
                "This local time occurs twice because the clock moved back. Choose Earlier or Later explicitly."
            },
        ));
    }
    let instant = match chosen_policy {
        "Earlier" => ambiguous.earlier(),
        "Later" => ambiguous.later(),
        _ => ambiguous.unambiguous(),
    }
    .map_err(|_| range_error())?;
    if instant.to_zoned(TimeZone::UTC).year() < 1 {
        return Err(range_error());
    }
    Ok((instant, resolution))
}
#[derive(Clone, Debug, Serialize)]
pub struct ResolvedLocal {
    pub utc: String,
    pub resolution: &'static str,
    pub local: String,
}
/// Native date editors can resolve their civil draft, show any gap/fold notice,
/// then pass this explicit UTC value to Relative Time or Countdown.
pub fn resolve_local(local: &str, zone_name: &str, chosen_policy: &str) -> Result<ResolvedLocal> {
    let selected = zone(zone_name)?;
    let (value, resolution) = resolve(local, &selected, chosen_policy)?;
    let local = local_text(value, selected)?;
    Ok(ResolvedLocal {
        utc: value.to_string(),
        resolution,
        local,
    })
}
fn iso_offset(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let seconds = seconds.unsigned_abs();
    let (hour, minute, second) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    if second == 0 {
        format!("{sign}{hour:02}:{minute:02}")
    } else {
        format!("{sign}{hour:02}:{minute:02}:{second:02}")
    }
}
fn fraction(nanoseconds: i32) -> String {
    if nanoseconds == 0 {
        String::new()
    } else {
        format!(".{nanoseconds:09}")
            .trim_end_matches('0')
            .to_owned()
    }
}
fn local_text(value: Timestamp, selected: TimeZone) -> Result<String> {
    let local = value.to_zoned(selected);
    if !(1..=9999).contains(&local.year()) {
        return Err(range_error());
    }
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}{}",
        local.year(),
        local.month(),
        local.day(),
        local.hour(),
        local.minute(),
        local.second(),
        fraction(local.subsec_nanosecond()),
        iso_offset(local.offset().seconds())
    ))
}
pub fn zone_row(value: Timestamp, zone_name: &str) -> Result<Value> {
    let selected = zone(zone_name)?;
    let local = value.to_zoned(selected.clone());
    let full = local_text(value, selected)?;
    let date = format!(
        "{:04}-{:02}-{:02}",
        local.year(),
        local.month(),
        local.day()
    );
    let time = format!(
        "{:02}:{:02}:{:02}{}",
        local.hour(),
        local.minute(),
        local.second(),
        fraction(local.subsec_nanosecond())
    );
    let status = match local.hour() {
        9..=17 => "working",
        0..=6 | 22..=23 => "night",
        _ => "off-hours",
    };
    Ok(
        json!({"zone":zone_name,"local":full,"date":date,"time":time,"weekday":local.strftime("%A").to_string(),
        "offsetSeconds":local.offset().seconds(),"offset":iso_offset(local.offset().seconds()),"dayStatus":status}),
    )
}
fn default_zones(source: &str) -> Vec<String> {
    DEFAULT_ZONES
        .iter()
        .filter(|name| **name != source)
        .map(|name| (*name).to_owned())
        .collect()
}
fn comparison_names(request: &Map<String, Value>, source: &str) -> Result<Vec<String>> {
    let Some(value) = request.get("zones") else {
        return Ok(default_zones(source));
    };
    let names = value.as_array().ok_or_else(|| {
        error(
            "InvalidOption",
            "Comparison zones must be an ordered list of zone names.",
        )
    })?;
    if names.len() > MAX_RAW_ZONES {
        return Err(error(
            "ZoneInputBudget",
            "Supply at most 64 zone selections before duplicate removal.",
        ));
    }
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for name in names {
        let name = name.as_str().ok_or_else(|| {
            error(
                "InvalidTimeZone",
                "Each comparison zone must be a named zone.",
            )
        })?;
        zone(name)?; // Invalid rows are not silently skipped, including duplicates.
        if name != source && seen.insert(name.to_owned()) {
            if result.len() >= MAX_COMPARISON_ZONES {
                return Err(error(
                    "ZoneRowBudget",
                    "Compare at most 32 distinct non-source zones.",
                ));
            }
            result.push(name.to_owned());
        }
    }
    Ok(result)
}
fn comparison(id: &str, request: &Value) -> Result<Value> {
    let request = object(
        request,
        &[
            "mode",
            "local",
            "reference",
            "sourceZone",
            "zones",
            "disambiguation",
        ],
    )?;
    let source_name = required(request, "sourceZone", "InvalidTimeZone")?;
    let source_zone = zone(source_name)?;
    let mode = optional(
        request,
        "mode",
        if id == "world-clock" { "Live" } else { "Fixed" },
    )?;
    let chosen_policy = optional(request, "disambiguation", "Reject")?;
    policy(chosen_policy)?;
    let (value, resolution) = match mode {
        "Fixed" => resolve(
            required(request, "local", "InvalidLocalTime")?,
            &source_zone,
            chosen_policy,
        )?,
        "Live" => (
            parse_instant(required(request, "reference", "MissingReference")?)?,
            "explicit-reference",
        ),
        _ => return Err(error("InvalidOption", "Choose Live or Fixed time.")),
    };
    let names = comparison_names(request, source_name)?;
    let rows: Vec<Value> = names
        .iter()
        .map(|name| zone_row(value, name))
        .collect::<Result<_>>()?;
    Ok(
        json!({"utc":value.to_string(),"resolution":resolution,"source":zone_row(value,source_name)?,"rows":rows}),
    )
}
fn delta(target: Timestamp, reference: Timestamp) -> Result<i128> {
    target
        .as_nanosecond()
        .checked_sub(reference.as_nanosecond())
        .ok_or_else(range_error)
}
fn magnitude(value: i128) -> Result<i128> {
    value.checked_abs().ok_or_else(range_error)
}
fn exact_seconds(value: i128) -> Result<String> {
    let absolute = magnitude(value)?;
    let sign = if value < 0 { "-" } else { "" };
    let whole = absolute / NS;
    let nanos = absolute % NS;
    if nanos == 0 {
        Ok(format!("{sign}{whole}"))
    } else {
        Ok(format!("{sign}{whole}.{:09}", nanos)
            .trim_end_matches('0')
            .to_owned())
    }
}
fn components(value: i128) -> Result<Value> {
    let absolute = magnitude(value)?;
    let seconds = absolute / NS;
    let days = u64::try_from(seconds / DAY_SECONDS).map_err(|_| range_error())?;
    let hours = u32::try_from((seconds % DAY_SECONDS) / 3600).map_err(|_| range_error())?;
    let minutes = u32::try_from((seconds % 3600) / 60).map_err(|_| range_error())?;
    let seconds = u32::try_from(seconds % 60).map_err(|_| range_error())?;
    let nanos = u32::try_from(absolute % NS).map_err(|_| range_error())?;
    Ok(json!({"days":days,"hours":hours,"minutes":minutes,"seconds":seconds,"nanoseconds":nanos}))
}
fn grouped(value: u64) -> String {
    let text = value.to_string();
    let mut output = String::with_capacity(text.len() + text.len() / 3);
    for (index, byte) in text.bytes().enumerate() {
        if index > 0 && (text.len() - index) % 3 == 0 {
            output.push(',');
        }
        output.push(char::from(byte));
    }
    output
}
fn relative_phrase(unit: &str, rounded: i64) -> String {
    match (unit, rounded) {
        ("second", 0) => "now".into(),
        ("day", -1) => "yesterday".into(),
        ("day", 0) => "today".into(),
        ("day", 1) => "tomorrow".into(),
        ("week" | "month" | "year", -1) => format!("last {unit}"),
        ("week" | "month" | "year", 0) => format!("this {unit}"),
        ("week" | "month" | "year", 1) => format!("next {unit}"),
        _ => {
            let count = rounded.unsigned_abs();
            let words = format!(
                "{} {unit}{}",
                grouped(count),
                if count == 1 { "" } else { "s" }
            );
            if rounded > 0 {
                format!("in {words}")
            } else {
                format!("{words} ago")
            }
        }
    }
}
pub fn relative_snapshot(target: Timestamp, reference: Timestamp) -> Result<Value> {
    let value = delta(target, reference)?;
    let absolute = magnitude(value)?;
    let (unit, seconds) = if absolute >= 365 * DAY_SECONDS * NS {
        ("year", 365 * DAY_SECONDS)
    } else if absolute >= 30 * DAY_SECONDS * NS {
        ("month", 30 * DAY_SECONDS)
    } else if absolute >= 7 * DAY_SECONDS * NS {
        ("week", 7 * DAY_SECONDS)
    } else if absolute >= DAY_SECONDS * NS {
        ("day", DAY_SECONDS)
    } else if absolute >= 3600 * NS {
        ("hour", 3600)
    } else if absolute >= 60 * NS {
        ("minute", 60)
    } else {
        ("second", 1)
    };
    let unit_ns = seconds.checked_mul(NS).ok_or_else(range_error)?;
    // Half away from zero on the magnitude, followed by one signed direction.
    let rounded_abs = absolute.checked_add(unit_ns / 2).ok_or_else(range_error)? / unit_ns;
    let rounded = i64::try_from(rounded_abs)
        .map_err(|_| range_error())?
        .checked_mul(if value < 0 { -1 } else { 1 })
        .ok_or_else(range_error)?;
    let hour_ns = 3600 * NS;
    let tenths = absolute
        .checked_mul(10)
        .and_then(|n| n.checked_add(hour_ns / 2))
        .ok_or_else(range_error)?
        / hour_ns;
    Ok(
        json!({"signedNanoseconds":value.to_string(),"signedSeconds":exact_seconds(value)?,
        "direction":if value>0 {"future"} else if value<0 {"past"} else {"present"},
        "components":components(value)?,"relative":{"unit":unit,"roundedValue":rounded,"phrase":relative_phrase(unit,rounded)},
        "absoluteTotalHours":format!("{}.{:01}",tenths/10,tenths%10)}),
    )
}
fn date_request(
    request: &Value,
    countdown: bool,
) -> Result<(Timestamp, Timestamp, String, String)> {
    let request = object(
        request,
        if countdown {
            &["reference", "target", "zone", "label"]
        } else {
            &["reference", "target", "zone"]
        },
    )?;
    let reference = parse_instant(required(request, "reference", "MissingReference")?)?;
    let target = parse_instant(required(request, "target", "InvalidInstant")?)?;
    let zone_name = required(request, "zone", "InvalidTimeZone")?;
    zone(zone_name)?;
    let label = optional(request, "label", "Event")?;
    if label.len() > MAX_LABEL_BYTES || label.chars().any(|ch| ch.is_control() && ch != '\t') {
        return Err(error(
            "InvalidLabel",
            "Use a single-line event label of at most 512 UTF-8 bytes.",
        ));
    }
    Ok((reference, target, zone_name.to_owned(), label.to_owned()))
}
fn weekday_count(reference: Date, target: Date) -> Result<u32> {
    // Local dates can reverse across a historical midnight fold even while UTC
    // advances; an inverted/empty half-open date interval contains zero dates.
    if target <= reference {
        return Ok(0);
    }
    let days = reference
        .until(target)
        .map_err(|_| range_error())?
        .get_days();
    let days = u32::try_from(days).map_err(|_| range_error())?;
    let start =
        u32::try_from(reference.weekday().to_monday_zero_offset()).map_err(|_| range_error())?;
    let mut count = (days / 7).checked_mul(5).ok_or_else(range_error)?;
    for next in 0..days % 7 {
        if (start + next) % 7 < 5 {
            count = count.checked_add(1).ok_or_else(range_error)?;
        }
    }
    Ok(count)
}
fn countdown(request: &Value) -> Result<Value> {
    let (reference, target, zone_name, label) = date_request(request, true)?;
    let selected = zone(&zone_name)?;
    let value = delta(target, reference)?;
    let weekdays = if value < 0 {
        None
    } else {
        Some(weekday_count(
            reference.to_zoned(selected.clone()).date(),
            target.to_zoned(selected.clone()).date(),
        )?)
    };
    Ok(
        json!({"label":label,"targetUtc":target.to_string(),"targetLocal":local_text(target,selected)?,
        "state":if value>0 {"remaining"} else if value<0 {"elapsed"} else {"reached"},
        "signedSeconds":exact_seconds(value)?,"components":components(value)?,
        "weekdaysRemaining":weekdays,"weekdayPolicy":WEEKDAY_POLICY}),
    )
}
/// JSON adapter for the four computation routes. Timing modes are deliberately
/// handled by the separate lifecycle state machine, not wall-clock arithmetic.
pub fn run(id: &str, request: &Value) -> Result<Value> {
    match id {
        "timezone-converter" | "world-clock" => comparison(id, request),
        "relative-time" => {
            let (reference, target, _, _) = date_request(request, false)?;
            relative_snapshot(target, reference)
        }
        "countdown-timer" => countdown(request),
        _ => Err(error(
            "UnknownTool",
            "This computation route is not available.",
        )),
    }
}
/// Host supplies an already resolved local IANA zone. No silent system-zone or
/// UTC fallback is performed here. Defaults are computed once, not each paint.
pub fn initialize(id: &str, reference: &str, local_zone: &str) -> Result<Value> {
    let reference = parse_instant(reference)?;
    let selected = zone(local_zone)?;
    let local = reference.to_zoned(selected.clone());
    if !(1..=9999).contains(&local.year()) {
        return Err(range_error());
    }
    match id {
        "timezone-converter" => Ok(
            json!({"mode":"Fixed","local":format!("{:04}-{:02}-{:02}T{:02}:00:00",local.year(),local.month(),local.day(),local.hour()),
            "sourceZone":local_zone,"zones":default_zones(local_zone),"suggestedAddZone":"Australia/Sydney"}),
        ),
        "world-clock" => Ok(
            json!({"mode":"Live","utc":reference.to_string(),"sourceZone":local_zone,"zones":default_zones(local_zone)}),
        ),
        "relative-time" => {
            let earlier = reference
                .as_nanosecond()
                .checked_sub(3 * DAY_SECONDS * NS)
                .ok_or_else(range_error)?;
            let target = Timestamp::from_nanosecond(earlier).map_err(|_| range_error())?;
            if target.to_zoned(TimeZone::UTC).year() < 1 {
                return Err(range_error());
            }
            Ok(
                json!({"targetUtc":target.to_string(),"targetLocal":local_text(target,selected)?,
                "policy":"Three elapsed24-hour days before reference, not subtracting three civil dates."}),
            )
        }
        "countdown-timer" => {
            let year = local.year().checked_add(1).ok_or_else(range_error)?;
            let date = Date::new(year, 1, 1).map_err(|_| range_error())?;
            let chosen = format!("{date}T00:00:00");
            let (target, _) = resolve(&chosen, &selected, "Reject")?;
            let explanation = if local.month() == 1 && local.day() == 1 {
                format!(
                    "NextJanuary1 after reference in the chosen local zone; local date is already{}Jan1.",
                    local.year()
                )
            } else {
                "NextJanuary1 after reference in the chosen local zone.".to_owned()
            };
            Ok(
                json!({"targetLocal":local_text(target,selected)?,"targetUtc":target.to_string(),
                "policy":explanation}),
            )
        }
        _ => Err(error(
            "UnknownTool",
            "Timing mode defaults belong to the lifecycle state machine.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_grammars_reject_silent_normalization() {
        for text in [
            "2024-02-30T00:00:00Z",
            "2024-01-01T00:00:60Z",
            "2024-01-01T00:00:00",
            "2024-01-01T00:00:00Z[UTC]",
            "2024-01-01T00:00:00.1234567890Z",
        ] {
            assert_eq!(
                parse_instant(text).expect_err("invalid instant").class,
                "InvalidInstant"
            );
        }
        for text in [
            "2024-02-30T00:00",
            "2024-01-01T00:00Z",
            "2024-01-01T00:00+05:30",
            "2024-01-01T00:00[UTC]",
            "2024-01-01T00:00:60",
        ] {
            assert_eq!(
                resolve_local(text, "UTC", "Reject")
                    .expect_err("invalid local")
                    .class,
                "InvalidLocalTime"
            );
        }
    }
    #[test]
    fn transition_classes_and_shifted_local_values_are_explicit() {
        assert_eq!(
            resolve_local("2024-03-10T02:30", "America/New_York", "Reject")
                .unwrap_err()
                .class,
            "NonexistentLocalTime"
        );
        assert_eq!(
            resolve_local("2024-11-03T01:30", "America/New_York", "Reject")
                .unwrap_err()
                .class,
            "AmbiguousLocalTime"
        );
        let earlier = resolve_local("2024-03-10T02:30", "America/New_York", "Earlier").unwrap();
        assert_eq!(earlier.utc, "2024-03-10T06:30:00Z");
        assert_eq!(earlier.local, "2024-03-10T01:30:00-05:00");
        assert_eq!(earlier.resolution, "gap");
    }
    #[test]
    fn relative_rounding_is_symmetric_and_preserves_nanoseconds() {
        let reference = parse_instant("2024-01-01T00:00:00Z").unwrap();
        let before = parse_instant("2023-12-31T23:58:30Z").unwrap();
        let after = parse_instant("2024-01-01T00:01:30Z").unwrap();
        assert_eq!(
            relative_snapshot(before, reference).unwrap()["relative"]["phrase"],
            "2 minutes ago"
        );
        assert_eq!(
            relative_snapshot(after, reference).unwrap()["relative"]["phrase"],
            "in 2 minutes"
        );
        let next = parse_instant("2024-01-01T00:00:00.000000001Z").unwrap();
        assert_eq!(
            relative_snapshot(next, reference).unwrap()["signedSeconds"],
            "0.000000001"
        );
        assert_eq!(
            relative_snapshot(reference, next).unwrap()["signedSeconds"],
            "-0.000000001"
        );
    }
    #[test]
    fn weekday_arithmetic_is_calendar_based_and_bounded() {
        let start = Date::new(2000, 1, 1).unwrap();
        let end = Date::new(2100, 1, 1).unwrap();
        assert_eq!(weekday_count(start, end).unwrap(), 26089);
        assert_eq!(weekday_count(end, start).unwrap(), 0);
        let result=run("countdown-timer",&json!({"reference":"2024-03-10T05:00:00Z","target":"2024-03-11T04:00:00Z","zone":"America/New_York","label":"DST"})).unwrap();
        assert_eq!(result["components"]["days"], 0);
        assert_eq!(result["components"]["hours"], 23);
        assert_eq!(result["weekdaysRemaining"], 0);
    }
    #[test]
    fn duplicate_selection_cannot_bypass_raw_zone_budget() {
        let request = json!({"mode":"Fixed","local":"2024-01-01T00:00","sourceZone":"UTC","zones":vec!["Asia/Tokyo";65]});
        assert_eq!(
            run("timezone-converter", &request).unwrap_err().class,
            "ZoneInputBudget"
        );
    }
    #[test]
    fn defaults_follow_actual_local_calendar_and_reject_out_of_range() {
        let result = initialize("countdown-timer", "2024-06-01T07:04:56Z", "Asia/Kolkata").unwrap();
        assert_eq!(result["targetUtc"], "2024-12-31T18:30:00Z");
        assert!(!result["policy"].as_str().unwrap().contains("already"));
        assert_eq!(
            initialize(
                "timezone-converter",
                "0001-01-01T00:00:00Z",
                "America/New_York"
            )
            .unwrap_err()
            .class,
            "TimeRange"
        );
        assert!(initialize("countdown-timer", "9999-12-31T00:00:00Z", "UTC").is_err());
        assert_eq!(
            initialize("relative-time", "0001-01-03T23:30:00Z", "Etc/GMT-1")
                .unwrap_err()
                .class,
            "TimeRange"
        );
        assert_eq!(
            resolve_local("0001-01-01T00:00", "Etc/GMT-1", "Reject")
                .unwrap_err()
                .class,
            "TimeRange"
        );
    }

    #[test]
    fn frozen_independent_computations_initialization_and_rejections() {
        let catalogue: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/time-workspaces-fixtures.json"
        ))
        .expect("frozen JSON");
        let mut failures = Vec::new();
        let mut checked = [0_usize; 3];
        for case in catalogue["cases"].as_array().unwrap() {
            checked[0] += 1;
            let actual = run(case["id"].as_str().unwrap(), &case["request"]);
            if actual.as_ref().ok() != Some(&case["expected"]) {
                failures.push(format!(
                    "{}: expected {}, got {:?}",
                    case["name"], case["expected"], actual
                ));
            }
        }
        for case in catalogue["initialCases"].as_array().unwrap() {
            if case["id"] == "stopwatch" {
                continue;
            }
            checked[1] += 1;
            let actual = initialize(
                case["id"].as_str().unwrap(),
                case["reference"].as_str().unwrap(),
                case["localZone"].as_str().unwrap(),
            );
            if actual.as_ref().ok() != Some(&case["expected"]) {
                failures.push(format!(
                    "initialize {}: expected {}, got {:?}",
                    case["id"], case["expected"], actual
                ));
            }
        }
        for case in catalogue["invalidCases"].as_array().unwrap() {
            if case["id"] == "stopwatch" {
                continue;
            }
            checked[2] += 1;
            match run(case["id"].as_str().unwrap(), &case["request"]) {
                Err(error) if error.class == case["expectedErrorClass"].as_str().unwrap() => {}
                other => failures.push(format!(
                    "{}: expected {}, got {:?}",
                    case["name"], case["expectedErrorClass"], other
                )),
            }
        }
        assert_eq!(checked, [106, 4, 38]);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
