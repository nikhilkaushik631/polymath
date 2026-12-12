//! Bounded native tool registry and stateless time request adapter.
//! Computations are pure. Stateless timing traces never access the native store.
use crate::{Field, FieldKind, Output, Parameters, Tool};
use crate::{time_computations as computations, time_timing as timing};
use serde_json::{Map, Value, json};

pub const MAX_TRACE_INPUT_BYTES: usize = 1024 * 1024;
pub const MAX_TIME_INPUT_BYTES: usize = 256;
pub const MAX_PARAMETER_BYTES: usize = 16 * 1024;
pub const MAX_ZONE_CSV_BYTES: usize = 64 * 128 + 63;
pub const MAX_TRACE_STEPS: usize = 1024;
const DEFAULT_ZONES: &str = "UTC,America/New_York,Europe/London,Asia/Kolkata,Asia/Tokyo";

/// Run a deterministic request without accessing clocks, audio or retained app state.
/// Timing requests are independent simulations; their cue events do not play sound.
pub fn time_run_request(id: &str, request: &Value) -> Result<Value, computations::Error> {
    validate_request_budget(request)?;
    if id == "stopwatch" {
        timing::run(id, request).map_err(|error| computations::Error {
            class: error.class,
            message: error.message,
        })
    } else {
        computations::run(id, request)
    }
}

fn validate_request_budget(request: &Value) -> Result<(), computations::Error> {
    fn limit() -> computations::Error {
        computations::Error {
            class: "ResourceLimit".into(),
            message: "Time requests must fit within 1 MiB, 65,536 values and 64 nesting levels."
                .into(),
        }
    }
    // Validate tree size before recursive serialization. Public callers may create
    // Value directly, bypassing serde_json's parser recursion guard.
    let mut pending = vec![(request, 0usize)];
    let mut nodes = 0usize;
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        if nodes > 65_536 || depth > 64 {
            return Err(limit());
        }
        let children = match value {
            Value::Array(values) => values.len(),
            Value::Object(values) => values.len(),
            _ => 0,
        };
        if children > 65_536 - nodes || pending.len() > 65_536 - nodes - children {
            return Err(limit());
        }
        match value {
            Value::Array(values) => pending.extend(values.iter().map(|v| (v, depth + 1))),
            Value::Object(values) => pending.extend(values.values().map(|v| (v, depth + 1))),
            _ => {}
        }
    }
    struct Budget(usize);
    impl std::io::Write for Budget {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.0 {
                return Err(std::io::Error::other("Time request byte budget exceeded."));
            }
            self.0 -= bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(Budget(MAX_TRACE_INPUT_BYTES), request).map_err(|_| limit())
}

const fn comparison_fields(mode: &'static str) -> [Field; 5] {
    [
        Field {
            key: "mode",
            label: "Moment",
            default: mode,
            kind: FieldKind::Choice(&["Fixed", "Live"]),
        },
        Field {
            key: "source_zone",
            label: "Source IANA zone",
            default: "UTC",
            kind: FieldKind::Text,
        },
        Field {
            key: "zones",
            label: "Comparison zones (comma-separated)",
            default: DEFAULT_ZONES,
            kind: FieldKind::Text,
        },
        Field {
            key: "disambiguation",
            label: "Clock-change resolution",
            default: "Reject",
            kind: FieldKind::Choice(&["Reject", "Earlier", "Later"]),
        },
        Field {
            key: "reference",
            label: "Explicit reference instant (required for Live)",
            default: "",
            kind: FieldKind::Text,
        },
    ]
}
static CONVERTER_FIELDS: [Field; 5] = comparison_fields("Fixed");
static WORLD_FIELDS: [Field; 5] = comparison_fields("Live");
static RELATIVE_FIELDS: [Field; 2] = [
    Field {
        key: "zone",
        label: "IANA zone",
        default: "UTC",
        kind: FieldKind::Text,
    },
    Field {
        key: "reference",
        label: "Explicit reference instant",
        default: "",
        kind: FieldKind::Text,
    },
];
static COUNTDOWN_FIELDS: [Field; 3] = [
    Field {
        key: "zone",
        label: "Target IANA zone",
        default: "UTC",
        kind: FieldKind::Text,
    },
    Field {
        key: "reference",
        label: "Explicit reference instant",
        default: "",
        kind: FieldKind::Text,
    },
    Field {
        key: "label",
        label: "Event",
        default: "Event",
        kind: FieldKind::Text,
    },
];
static TIMING_FIELDS: [Field; 7] = [
    Field {
        key: "mode",
        label: "Timing mode",
        default: "Stopwatch",
        kind: FieldKind::Choice(&["Stopwatch", "Timer", "Pomodoro"]),
    },
    Field {
        key: "minutes",
        label: "Timer minutes",
        default: "5",
        kind: FieldKind::Number,
    },
    Field {
        key: "seconds",
        label: "Timer seconds",
        default: "0",
        kind: FieldKind::Number,
    },
    Field {
        key: "focus_minutes",
        label: "Focus minutes",
        default: "25",
        kind: FieldKind::Number,
    },
    Field {
        key: "short_minutes",
        label: "Short break minutes",
        default: "5",
        kind: FieldKind::Number,
    },
    Field {
        key: "long_minutes",
        label: "Long break minutes",
        default: "15",
        kind: FieldKind::Number,
    },
    Field {
        key: "sound",
        label: "Request completion cue in trace",
        default: "true",
        kind: FieldKind::Choice(&["true", "false"]),
    },
];

// Frozen inventory categorizes all five as utilities. Calculators is Polymath's
// existing native grouping for calculation helpers, not a copied source category.
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "timezone-converter",
        name: "Time Zone Converter",
        category: "Calculators",
        description: "Convert a date and time across cities, including daylight-saving changes.",
        input_label: "Fixed local date and time",
        input_hint: "YYYY-MM-DDTHH:MM[:SS]; leave empty for Live",
        fields: &CONVERTER_FIELDS,
    },
    Tool {
        id: "world-clock",
        name: "World Clock",
        category: "Calculators",
        description: "See the time in several cities together, live or at a chosen date.",
        input_label: "Fixed local date and time",
        input_hint: "Empty for Live; YYYY-MM-DDTHH:MM[:SS] for Fixed",
        fields: &WORLD_FIELDS,
    },
    Tool {
        id: "relative-time",
        name: "Relative Time",
        category: "Calculators",
        description: "Find how long ago a date was, or how far away it is.",
        input_label: "Target instant",
        input_hint: "YYYY-MM-DDTHH:MM:SS[.fraction]Z or explicit numeric offset",
        fields: &RELATIVE_FIELDS,
    },
    Tool {
        id: "countdown-timer",
        name: "Event Countdown",
        category: "Calculators",
        description: "Count down to an event and see the remaining days and weekdays.",
        input_label: "Target instant",
        input_hint: "YYYY-MM-DDTHH:MM:SS[.fraction]Z or explicit numeric offset",
        fields: &COUNTDOWN_FIELDS,
    },
    Tool {
        id: "stopwatch",
        name: "Stopwatch",
        category: "Calculators",
        description: "Record laps, set a countdown timer, or alternate focus and break sessions.",
        input_label: "Synthetic timing steps (JSON array)",
        input_hint: "Optional array of actions with explicit atMs; blank means no steps",
        fields: &TIMING_FIELDS,
    },
];

fn get<'a>(params: &'a Parameters, key: &str, default: &'a str) -> &'a str {
    params.get(key).map(String::as_str).unwrap_or(default)
}
fn bounded_parameters(params: &Parameters, fields: &[Field]) -> Result<(), String> {
    if params.len() > 16 {
        return Err("ResourceLimit: Supply at most 16 time parameters.".into());
    }
    let mut bytes = 0usize;
    for (key, value) in params {
        if key.len() > 64 {
            return Err("ResourceLimit: Time parameter names must fit within 64 bytes.".into());
        }
        if !fields.iter().any(|field| field.key == key.as_str()) {
            return Err(format!("InvalidOption: Unknown time parameter: {key}."));
        }
        let limit = match key.as_str() {
            "zones" => MAX_ZONE_CSV_BYTES,
            "label" => 512,
            _ => 256,
        };
        if value.len() > limit {
            return Err("ResourceLimit: A time parameter exceeds its byte limit.".into());
        }
        bytes = bytes
            .checked_add(key.len())
            .and_then(|n| n.checked_add(value.len()))
            .ok_or("ResourceLimit: Time parameters exceed their byte budget.")?;
        if bytes > MAX_PARAMETER_BYTES {
            return Err("ResourceLimit: Time parameters exceed 16 KiB.".into());
        }
    }
    Ok(())
}
fn zone_csv(text: &str) -> Result<Vec<String>, String> {
    if text.len() > MAX_ZONE_CSV_BYTES || text.chars().any(char::is_control) {
        return Err("InvalidTimeZone: Comparison zones exceed their byte limit or contain control characters.".into());
    }
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    // Count raw tokens before deduplication, validation or allocation.
    if text.split(',').count() > 64 {
        return Err("ZoneInputBudget: Supply at most 64 raw zone selections.".into());
    }
    text.split(',').map(|part| {
        let name = part.trim();
        if name.is_empty() {
            return Err("InvalidTimeZone: Empty comparison-zone tokens are not allowed.".into());
        }
        if name.len() > 128 || name.chars().any(char::is_control) {
            return Err("InvalidTimeZone: Zone names must fit within 128 bytes and contain no control characters.".into());
        }
        Ok(name.to_owned())
    }).collect()
}
fn unsigned(params: &Parameters, key: &str, default: &str) -> Result<u64, String> {
    let value = get(params, key, default);
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "InvalidDuration: {key} must be an unsigned decimal integer."
        ));
    }
    value
        .parse()
        .map_err(|_| format!("InvalidDuration: {key} exceeds its integer range."))
}
fn trace_steps(input: &str) -> Result<Vec<Value>, String> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }
    let value: Value = serde_json::from_str(input).map_err(|error| {
        format!("InvalidTrace: Enter a JSON array of explicit timing steps: {error}")
    })?;
    let steps = value
        .as_array()
        .ok_or("InvalidTrace: Timing steps must be a JSON array.")?;
    if steps.len() > MAX_TRACE_STEPS {
        return Err("ResourceLimit: Timing traces allow at most 1,024 steps.".into());
    }
    for step in steps {
        let object = step
            .as_object()
            .ok_or("InvalidTrace: Each timing step must be an object.")?;
        let action = object
            .get("action")
            .and_then(Value::as_str)
            .ok_or("InvalidAction: Each timing step needs an action.")?;
        let extra: &[&str] = match action {
            "Tick" | "Start" | "Pause" | "Resume" | "Toggle" | "Lap" => &[],
            "Reset" => &["confirmed"],
            "Switch mode" => &["mode", "confirmed"],
            "Set sound" => &["sound"],
            "Configure" => &["config"],
            _ => return Err("InvalidAction: Unknown timing action.".into()),
        };
        if object
            .keys()
            .any(|key| key != "action" && key != "atMs" && !extra.contains(&key.as_str()))
        {
            return Err("InvalidTrace: A timing step has an unknown or unrelated field.".into());
        }
        if !object.contains_key("atMs") {
            return Err("InvalidMonotonicTime: Every timing action needs an explicit atMs.".into());
        }
    }
    Ok(steps.clone())
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown time tool.")?;
    let limit = if id == "stopwatch" {
        MAX_TRACE_INPUT_BYTES
    } else {
        MAX_TIME_INPUT_BYTES
    };
    if input.len() > limit {
        return Err(format!("ResourceLimit: Input exceeds {limit} UTF-8 bytes."));
    }
    bounded_parameters(params, tool.fields)?;
    let result = if id == "stopwatch" {
        let sound = match get(params, "sound", "true") {
            "true" => true,
            "false" => false,
            _ => return Err("InvalidOption: Sound must be true or false.".into()),
        };
        let request = json!({"mode":get(params,"mode","Stopwatch"), "config": {
            "minutes":unsigned(params,"minutes","5")?, "seconds":unsigned(params,"seconds","0")?,
            "focusMinutes":unsigned(params,"focus_minutes","25")?, "shortMinutes":unsigned(params,"short_minutes","5")?,
            "longMinutes":unsigned(params,"long_minutes","15")?, "sound":sound }, "steps":trace_steps(input)?});
        timing::run(id, &request).map_err(|error| format!("{}: {}", error.class, error.message))?
    } else {
        let reference = get(params, "reference", "");
        let reference_required = matches!(id, "relative-time" | "countdown-timer")
            || get(
                params,
                "mode",
                if id == "world-clock" { "Live" } else { "Fixed" },
            ) == "Live";
        if reference_required && reference.is_empty() {
            return Err("MissingReference: Supply an explicit reference instant; this API does not read the clock.".into());
        }
        // Explicit invalid references never fall back to the system clock, even
        // when Fixed mode would not otherwise consume this optional field.
        if !reference.is_empty() {
            computations::parse_instant(reference)
                .map_err(|error| format!("{}: {}", error.class, error.message))?;
        }
        let mut request = Map::new();
        if matches!(id, "timezone-converter" | "world-clock") {
            let mode = get(
                params,
                "mode",
                if id == "world-clock" { "Live" } else { "Fixed" },
            );
            if mode == "Live" && !input.is_empty() {
                return Err(
                    "InvalidOption: Leave local input empty for Live mode, or choose Fixed.".into(),
                );
            }
            request.insert("mode".into(), json!(mode));
            request.insert("local".into(), json!(input));
            request.insert(
                "sourceZone".into(),
                json!(get(params, "source_zone", "UTC")),
            );
            request.insert(
                "zones".into(),
                json!(zone_csv(get(params, "zones", DEFAULT_ZONES))?),
            );
            request.insert(
                "disambiguation".into(),
                json!(get(params, "disambiguation", "Reject")),
            );
        } else {
            request.insert("target".into(), json!(input));
            request.insert("zone".into(), json!(get(params, "zone", "UTC")));
            if id == "countdown-timer" {
                request.insert("label".into(), json!(get(params, "label", "Event")));
            }
        }
        request.insert("reference".into(), json!(reference));
        computations::run(id, &Value::Object(request))
            .map_err(|error| format!("{}: {}", error.class, error.message))?
    };
    Output::json(&result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zone_csv_bounds_raw_selections_before_duplicates() {
        assert!(zone_csv(&vec!["UTC"; 65].join(",")).is_err());
        assert_eq!(zone_csv(&vec!["UTC"; 64].join(",")).unwrap().len(), 64);
        for value in ["UTC,,Asia/Tokyo", ",UTC", "UTC,"] {
            assert!(zone_csv(value).is_err());
        }
        assert!(zone_csv("").unwrap().is_empty());
    }
    #[test]
    fn pure_live_requires_reference_and_never_uses_machine_time() {
        assert!(
            run("world-clock", "", &Parameters::new())
                .unwrap_err()
                .contains("MissingReference")
        );
    }
    #[test]
    fn unknown_trace_fields_and_missing_timestamps_fail() {
        assert!(trace_steps(r#"[{"action":"Start","atMs":"0","unexpected":true}]"#).is_err());
        assert!(trace_steps(r#"[{"action":"Start"}]"#).is_err());
    }

    #[test]
    fn parameter_and_csv_limits_precede_optional_trimming() {
        assert!(zone_csv("\n").is_err());
        assert!(zone_csv("UTC,\tAsia/Tokyo").is_err());
        assert_eq!(
            zone_csv(" UTC , Asia/Tokyo ").unwrap(),
            ["UTC", "Asia/Tokyo"]
        );
        let mut params = Parameters::new();
        params.insert("x".repeat(65), "".into());
        assert!(
            bounded_parameters(&params, &WORLD_FIELDS)
                .unwrap_err()
                .contains("64 bytes")
        );
        params.clear();
        params.insert("zone".into(), "UTC".into());
        assert!(
            bounded_parameters(&params, &WORLD_FIELDS)
                .unwrap_err()
                .contains("Unknown")
        );
    }

    #[test]
    fn stateless_trace_rejects_excess_steps_and_loose_duration_numbers() {
        let text = format!(
            "[{}]",
            vec![r#"{"action":"Tick","atMs":"0"}"#; 1025].join(",")
        );
        assert!(trace_steps(&text).unwrap_err().contains("1,024"));
        for invalid in ["-1", "+1", "1.0", "1e2", " 1"] {
            let mut params = Parameters::new();
            params.insert("minutes".into(), invalid.into());
            assert!(
                run("stopwatch", "", &params)
                    .unwrap_err()
                    .contains("InvalidDuration")
            );
        }
    }

    #[test]
    fn fixed_validates_supplied_reference_and_live_does_not_discard_local_input() {
        let mut params = Parameters::new();
        params.insert("zones".into(), "".into());
        assert!(run("timezone-converter", "2026-12-12T12:00", &params).is_ok());
        params.insert("reference".into(), "not an instant".into());
        assert!(run("timezone-converter", "2026-12-12T12:00", &params).is_err());
        params.insert("reference".into(), "2026-12-12T12:00:00Z".into());
        params.insert("mode".into(), "Live".into());
        assert!(
            run("world-clock", "2026-12-12T12:00", &params)
                .unwrap_err()
                .contains("Leave local input empty")
        );
        assert!(run("world-clock", "", &params).is_ok());
    }

    #[test]
    fn public_registry_rejects_unknown_and_invalid_choice_parameters() {
        let mut params = Parameters::new();
        params.insert("mode".into(), "Ambient".into());
        assert!(crate::run("stopwatch", "", &params).is_err());
        params.clear();
        params.insert("system_clock".into(), "true".into());
        assert!(crate::run("world-clock", "", &params).is_err());
        params.clear();
        params.insert("reference".into(), "x".repeat(257));
        assert!(
            run("world-clock", "", &params)
                .unwrap_err()
                .contains("byte limit")
        );
    }

    #[test]
    fn comparison_csv_deduplicates_without_reordering_or_including_source() {
        let params = Parameters::from([
            ("source_zone".into(), "UTC".into()),
            (
                "zones".into(),
                "Asia/Tokyo, UTC, Europe/London, Asia/Tokyo".into(),
            ),
        ]);
        let result = run("timezone-converter", "2026-12-12T12:00", &params).unwrap();
        let result: Value = serde_json::from_str(&result.text).unwrap();
        let rows = result["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["zone"], "Asia/Tokyo");
        assert_eq!(rows[1]["zone"], "Europe/London");
    }

    #[test]
    fn simulation_is_deterministic_and_cannot_start_an_independent_timer() {
        let retained =
            timing::State::new(timing::Mode::Stopwatch, timing::Settings::default()).unwrap();
        let request = json!({"mode":"Timer", "config":{"minutes":0,"seconds":1,"sound":true},
            "steps":[{"action":"Start","atMs":"0"},{"action":"Tick","atMs":"1000"}]});
        let first = time_run_request("stopwatch", &request).unwrap();
        let second = time_run_request("stopwatch", &request).unwrap();
        assert_eq!(first, second);
        assert_eq!(first["completed"], true);
        assert!(!retained.view().started);
        assert!(!retained.view().running);
        assert_eq!(retained.view().elapsed_ns, 0);
    }

    #[test]
    fn direct_request_budget_precedes_dispatch_and_recursive_serialization() {
        let large = json!({"reference": "x".repeat(MAX_TRACE_INPUT_BYTES)});
        assert_eq!(
            time_run_request("world-clock", &large).unwrap_err().class,
            "ResourceLimit"
        );
        let mut deep = Value::Null;
        for _ in 0..66 {
            deep = Value::Array(vec![deep]);
        }
        assert_eq!(
            time_run_request("world-clock", &deep).unwrap_err().class,
            "ResourceLimit"
        );
        let wide = Value::Array(vec![Value::Null; 65_536]);
        assert_eq!(
            time_run_request("world-clock", &wide).unwrap_err().class,
            "ResourceLimit"
        );
    }
}
