//! Offline, searchable reference tables. Queries never access a file or network.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::{Value, json};
use std::sync::OnceLock;

const ASCII_GROUPS: &[&str] = &[
    "All",
    "Control",
    "Letters",
    "Symbols",
    "Digits",
    "Printable",
    "Whitespace",
];
const ASCII_QUERIES: &[&str] = &[
    "Search",
    "Character",
    "Decimal",
    "Hexadecimal",
    "Octal",
    "Binary",
];
const HEADER_CATEGORIES: &[&str] = &[
    "All",
    "Request",
    "Caching",
    "General",
    "Response",
    "Representation",
    "Security",
    "CORS",
    "Proxy",
    "Other",
];
const MIME_FAMILIES: &[&str] = &[
    "All",
    "application",
    "audio",
    "example",
    "font",
    "haptics",
    "image",
    "message",
    "model",
    "multipart",
    "text",
    "video",
];
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "ascii-table",
        name: "ASCII Table",
        category: "Developer",
        description: "Explore all 128 ASCII characters, their names and binary, octal, decimal and hexadecimal values. Search or look up one exact character or code.",
        input_label: "Search or character code",
        input_hint: "Leave empty to browse; try newline, 65 or 0x41",
        fields: &[
            Field {
                key: "group",
                label: "Character group",
                default: "All",
                kind: FieldKind::Choice(ASCII_GROUPS),
            },
            Field {
                key: "query_kind",
                label: "Interpret input as",
                default: "Search",
                kind: FieldKind::Choice(ASCII_QUERIES),
            },
        ],
    },
    Tool {
        id: "http-status",
        name: "HTTP Status Codes",
        category: "Developer",
        description: "Find registered HTTP response codes, their meaning and use. Includes registry lifecycle notes and source references; no requests are sent.",
        input_label: "Find a status",
        input_hint: "Leave empty to browse; try 404, redirect or 5xx",
        fields: &[Field {
            key: "class",
            label: "Response class",
            default: "All",
            kind: FieldKind::Choice(&["All", "1xx", "2xx", "3xx", "4xx", "5xx"]),
        }],
    },
    Tool {
        id: "http-headers-reference",
        name: "HTTP Headers Reference",
        category: "Developer",
        description: "Search HTTP field names, purposes, examples and registry status. Common fields have practical examples; remaining registered fields link to their specifications.",
        input_label: "Find a header",
        input_hint: "Leave empty to browse; try content-type, cache or authorization",
        fields: &[
            Field {
                key: "category",
                label: "Purpose",
                default: "All",
                kind: FieldKind::Choice(HEADER_CATEGORIES),
            },
            Field {
                key: "direction",
                label: "Message direction",
                default: "All",
                kind: FieldKind::Choice(&["All", "Request", "Response", "Both", "Unspecified"]),
            },
            Field {
                key: "status",
                label: "Registry status",
                default: "All",
                kind: FieldKind::Choice(&[
                    "All",
                    "Permanent",
                    "Provisional",
                    "Deprecated",
                    "Obsoleted",
                    "Proposed",
                    "Unregistered",
                ]),
            },
        ],
    },
    Tool {
        id: "mime-lookup",
        name: "MIME Type Lookup",
        category: "Developer",
        description: "Look up media types and filename extensions using bundled reference data. Filename and header lookups do not read files or validate their actual contents.",
        input_label: "Extension, media type or filename",
        input_hint: "Leave empty to browse; try .pdf or image/png; choose Filename for a path",
        fields: &[
            Field {
                key: "mode",
                label: "Interpret input as",
                default: "Search",
                kind: FieldKind::Choice(&[
                    "Search",
                    "Extension",
                    "Media type",
                    "Filename",
                    "Content-Type",
                ]),
            },
            Field {
                key: "family",
                label: "Media family",
                default: "All",
                kind: FieldKind::Choice(MIME_FAMILIES),
            },
        ],
    },
];

const CONTROLS: &[(&str, &str)] = &[
    ("NUL", "Null"),
    ("SOH", "Start of heading"),
    ("STX", "Start of text"),
    ("ETX", "End of text"),
    ("EOT", "End of transmission"),
    ("ENQ", "Enquiry"),
    ("ACK", "Acknowledge"),
    ("BEL", "Bell"),
    ("BS", "Backspace"),
    ("HT", "Horizontal tab"),
    ("LF", "Line feed / newline"),
    ("VT", "Vertical tab"),
    ("FF", "Form feed"),
    ("CR", "Carriage return"),
    ("SO", "Shift out"),
    ("SI", "Shift in"),
    ("DLE", "Data link escape"),
    ("DC1", "Device control 1"),
    ("DC2", "Device control 2"),
    ("DC3", "Device control 3"),
    ("DC4", "Device control 4"),
    ("NAK", "Negative acknowledge"),
    ("SYN", "Synchronous idle"),
    ("ETB", "End of transmission block"),
    ("CAN", "Cancel"),
    ("EM", "End of medium"),
    ("SUB", "Substitute"),
    ("ESC", "Escape"),
    ("FS", "File separator"),
    ("GS", "Group separator"),
    ("RS", "Record separator"),
    ("US", "Unit separator"),
];

fn ascii_name(code: u8) -> (String, String) {
    if let Some((short, description)) = CONTROLS.get(usize::from(code)) {
        return ((*short).into(), (*description).into());
    }
    let ch = char::from(code);
    let description = match code {
        32 => "Space",
        33 => "Exclamation mark",
        34 => "Quotation mark",
        35 => "Number sign",
        36 => "Dollar sign",
        37 => "Percent sign",
        38 => "Ampersand",
        39 => "Apostrophe",
        40 => "Left parenthesis",
        41 => "Right parenthesis",
        42 => "Asterisk",
        43 => "Plus sign",
        44 => "Comma",
        45 => "Hyphen-minus",
        46 => "Full stop / period",
        47 => "Solidus / slash",
        58 => "Colon",
        59 => "Semicolon",
        60 => "Less-than sign",
        61 => "Equals sign",
        62 => "Greater-than sign",
        63 => "Question mark",
        64 => "Commercial at",
        91 => "Left square bracket",
        92 => "Reverse solidus / backslash",
        93 => "Right square bracket",
        94 => "Circumflex accent",
        95 => "Low line / underscore",
        96 => "Grave accent / backtick",
        123 => "Left curly bracket",
        124 => "Vertical line / pipe",
        125 => "Right curly bracket",
        126 => "Tilde",
        127 => "Delete",
        _ => "",
    };
    let description = if ch.is_ascii_uppercase() {
        format!("Latin capital letter {ch}")
    } else if ch.is_ascii_lowercase() {
        format!("Latin small letter {ch}")
    } else if ch.is_ascii_digit() {
        format!("Digit {ch}")
    } else {
        description.into()
    };
    let name = match code {
        32 => "SPACE".into(),
        127 => "DEL".into(),
        _ => ch.to_string(),
    };
    (name, description)
}

fn ascii_group(code: u8, group: &str) -> bool {
    match group {
        "Control" => code < 32 || code == 127,
        "Letters" => code.is_ascii_alphabetic(),
        "Symbols" => code.is_ascii_punctuation(),
        "Digits" => code.is_ascii_digit(),
        "Printable" => (32..127).contains(&code),
        "Whitespace" => matches!(code, 9..=13 | 32),
        _ => true,
    }
}

fn exact_ascii(input: &str, kind: &str) -> Result<Option<u8>, String> {
    if kind == "Search" {
        return Ok(None);
    }
    if kind == "Character" {
        if input.len() == 1 && input.is_ascii() {
            return Ok(input.as_bytes().first().copied());
        }
        return Err(
            "Enter exactly one ASCII character (0–127), including a space if needed.".into(),
        );
    }
    let (radix, prefix) = match kind {
        "Decimal" => (10, ""),
        "Hexadecimal" => (16, "0x"),
        "Octal" => (8, "0o"),
        "Binary" => (2, "0b"),
        _ => return Err("Choose a supported ASCII input interpretation.".into()),
    };
    let lower = input.trim().to_ascii_lowercase();
    let digits = if prefix.is_empty() {
        lower.as_str()
    } else {
        lower.strip_prefix(prefix).unwrap_or(&lower)
    };
    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii() && ch.is_digit(radix)) {
        return Err(format!("Enter a valid {kind} ASCII code within 0–127."));
    }
    let code = u8::from_str_radix(digits, radix)
        .ok()
        .filter(|code| *code <= 127)
        .ok_or_else(|| {
            "ASCII codes must be within 0–127; extended encodings are not ASCII.".to_string()
        })?;
    Ok(Some(code))
}

fn tokens(input: &str) -> Vec<String> {
    input.split_whitespace().map(str::to_lowercase).collect()
}
fn matches_search(row: &Value, terms: &[String]) -> bool {
    fn values(value: &Value, out: &mut String) {
        match value {
            Value::String(text) => {
                out.push_str(text);
                out.push(' ');
            }
            Value::Number(number) => {
                out.push_str(&number.to_string());
                out.push(' ');
            }
            Value::Array(items) => items.iter().for_each(|item| values(item, out)),
            Value::Object(items) => items.values().for_each(|item| values(item, out)),
            _ => {}
        }
    }
    let mut searchable = String::new();
    values(row, &mut searchable);
    let searchable = searchable.to_lowercase();
    terms.iter().all(|term| searchable.contains(term))
}
fn columns(values: &[(&str, &str)]) -> Value {
    json!(
        values
            .iter()
            .map(|(key, label)| json!({"key":key,"label":label}))
            .collect::<Vec<_>>()
    )
}
fn result(
    tool: &str,
    query: &str,
    total: usize,
    rows: Vec<Value>,
    columns: Value,
    source: Value,
    notes: &[&str],
) -> Result<Output, String> {
    Output::json(&json!({
        "tool":tool, "query":query, "total":total, "count":rows.len(),
        "columns":columns, "rows":rows, "source":source, "notes":notes,
    }))
}
fn ascii(input: &str, params: &Parameters) -> Result<Output, String> {
    let group = parameter(params, "group", "All");
    let exact = exact_ascii(input, parameter(params, "query_kind", "Search"))?;
    let terms = tokens(input);
    let mut rows = Vec::new();
    for code in 0_u8..=127 {
        if !ascii_group(code, group) || exact.is_some_and(|exact| code != exact) {
            continue;
        }
        let (name, description) = ascii_name(code);
        let character = if code < 32 || code == 127 {
            format!("<{name}>")
        } else if code == 32 {
            "SPACE".into()
        } else {
            char::from(code).to_string()
        };
        let row = json!({
            "decimal":code, "hex":format!("0x{code:02X}"), "octal":format!("{code:03o}"),
            "binary":format!("{code:08b}"), "character":character, "name":name,
            "description":description, "value":char::from(code).to_string(),
            "category":if code<32 || code==127 {"Control"} else if code.is_ascii_alphabetic() {"Letters"} else if code.is_ascii_digit() {"Digits"} else if code==32 {"Whitespace"} else {"Symbols"},
        });
        if exact.is_some() || matches_search(&row, &terms) {
            rows.push(row);
        }
    }
    result(
        "ascii-table",
        input,
        128,
        rows,
        columns(&[
            ("decimal", "Decimal"),
            ("hex", "Hex"),
            ("octal", "Octal"),
            ("binary", "Binary"),
            ("character", "Character"),
            ("name", "Name"),
            ("description", "Meaning"),
        ]),
        json!({"label":"ASCII (RFC 20)","url":"https://www.rfc-editor.org/rfc/rfc20","retrieved":"2026-12-11"}),
        &[
            "ASCII contains 128 values. Codes above 127 depend on another encoding.",
            "Control characters are displayed by name; the value field preserves the actual character.",
        ],
    )
}

type Rows = Result<Vec<Value>, String>;
static HTTP: OnceLock<Rows> = OnceLock::new();
static HEADERS: OnceLock<Rows> = OnceLock::new();
static MIME: OnceLock<Rows> = OnceLock::new();
fn cached_rows<'a>(cache: &'a OnceLock<Rows>, text: &str) -> Result<&'a [Value], String> {
    match cache.get_or_init(|| {
        serde_json::from_str(text)
            .map_err(|_| "The bundled reference data could not be read.".to_string())
    }) {
        Ok(rows) => Ok(rows),
        Err(error) => Err(error.clone()),
    }
}
fn string<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}
fn choice_matches(actual: &str, selected: &str) -> bool {
    selected == "All" || actual.eq_ignore_ascii_case(selected)
}

fn http(input: &str, params: &Parameters) -> Result<Output, String> {
    let data = cached_rows(
        &HTTP,
        include_str!("../data/developer-references/http-status.json"),
    )?;
    let class = parameter(params, "class", "All");
    let terms = tokens(input);
    let exact_code = (input.trim().len() == 3 && input.trim().bytes().all(|b| b.is_ascii_digit()))
        .then(|| input.trim().parse::<u64>().ok())
        .flatten();
    let mut rows = Vec::new();
    for item in data {
        let Some(code) = item.get("code").and_then(Value::as_u64) else {
            return Err("A bundled HTTP status entry is invalid.".into());
        };
        let class_name = format!("{}xx", code / 100);
        if !choice_matches(&class_name, class) {
            continue;
        }
        if exact_code.is_some_and(|wanted| wanted != code) {
            continue;
        }
        let mut row = item.clone();
        row["class"] = json!(class_name);
        row["name"] = json!(
            item.get("name")
                .or_else(|| item.get("phrase"))
                .and_then(Value::as_str)
                .unwrap_or("")
        );
        row["lifecycle"] = json!(
            item.get("lifecycle")
                .or_else(|| item.get("status"))
                .and_then(Value::as_str)
                .unwrap_or("")
        );
        if exact_code.is_some() || matches_search(&row, &terms) {
            rows.push(row);
        }
    }
    result(
        "http-status",
        input,
        data.len(),
        rows,
        columns(&[
            ("code", "Code"),
            ("name", "Status"),
            ("description", "Meaning"),
            ("usage", "Use"),
            ("lifecycle", "Lifecycle"),
        ]),
        json!({"label":"IANA HTTP Status Code Registry","url":"https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml","retrieved":"2026-12-11"}),
        &[
            "Registered status rows reflect the bundled snapshot; unused, obsolete and temporary entries retain their lifecycle notes.",
            "Explanations are reference guidance, not a request or server test.",
        ],
    )
}

fn headers(input: &str, params: &Parameters) -> Result<Output, String> {
    let data = cached_rows(
        &HEADERS,
        include_str!("../data/developer-references/http-headers.json"),
    )?;
    let terms = tokens(input);
    let exact_name = data
        .iter()
        .any(|row| string(row, "name").eq_ignore_ascii_case(input.trim()));
    let rows = data
        .iter()
        .filter(|row| {
            let category = if string(row, "category") == "Registry" {
                "Other"
            } else {
                string(row, "category")
            };
            let direction = parameter(params, "direction", "All");
            choice_matches(category, parameter(params, "category", "All"))
                && (choice_matches(string(row, "direction"), direction)
                    || string(row, "direction") == "Both"
                        && matches!(direction, "Request" | "Response"))
                && (choice_matches(string(row, "status"), parameter(params, "status", "All"))
                    || parameter(params, "status", "All") == "Unregistered"
                        && string(row, "status").starts_with("unregistered"))
                && if exact_name {
                    string(row, "name").eq_ignore_ascii_case(input.trim())
                } else {
                    matches_search(row, &terms)
                }
        })
        .map(|row| {
            let mut row = row.clone();
            if string(&row, "category") == "Registry" {
                row["category"] = json!("Other");
            }
            row
        })
        .collect();
    result(
        "http-headers-reference",
        input,
        data.len(),
        rows,
        columns(&[
            ("name", "Header"),
            ("category", "Purpose"),
            ("description", "Meaning"),
            ("example", "Example"),
            ("direction", "Direction"),
            ("status", "Registry status"),
        ]),
        json!({"label":"IANA HTTP Field Name Registry and documented common fields","url":"https://www.iana.org/assignments/http-fields/http-fields.xhtml","retrieved":"2026-12-11"}),
        &[
            "Examples are illustrative text and are never sent. Registered names without a practical supplement link to their specifications.",
            "Unspecified direction does not mean a field is valid in every message.",
        ],
    )
}

fn valid_media_type(input: &str) -> Result<String, String> {
    let lower = input.trim().to_ascii_lowercase();
    let Some((family, subtype)) = lower.split_once('/') else {
        return Err("Enter a media type such as text/plain, with one type/subtype pair.".into());
    };
    let token = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b))
    };
    if !token(family) || !token(subtype) {
        return Err(
            "Enter a media type such as text/plain, without wildcards or parameters.".into(),
        );
    }
    Ok(lower)
}
fn extension(input: &str) -> Result<String, String> {
    let value = input
        .trim()
        .strip_prefix('.')
        .unwrap_or(input.trim())
        .to_ascii_lowercase();
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_+-.".contains(&b))
        || value.starts_with('.')
        || value.ends_with('.')
        || value.contains("..")
    {
        return Err("Enter one filename extension, for example pdf, .jpg or tar.gz.".into());
    }
    Ok(value)
}
fn has_extension(row: &Value, wanted: &str) -> bool {
    row.get("extensions")
        .and_then(Value::as_array)
        .is_some_and(|values| {
            values
                .iter()
                .any(|v| v.as_str().is_some_and(|s| s.eq_ignore_ascii_case(wanted)))
        })
}
fn mime(input: &str, params: &Parameters) -> Result<Output, String> {
    let data = cached_rows(
        &MIME,
        include_str!("../data/developer-references/mime-types.json"),
    )?;
    let mode = parameter(params, "mode", "Search");
    let terms = tokens(input);
    let mut wanted_type = None;
    let mut wanted_ext = None;
    match mode {
        "Extension" => wanted_ext = Some(extension(input)?),
        "Media type" => wanted_type = Some(valid_media_type(input)?),
        "Content-Type" => {
            if input.contains(['\r', '\n']) {
                return Err(
                    "Enter one Content-Type value or a single Content-Type header line.".into(),
                );
            }
            // Parameters can contain colons (for example a quoted profile URL).
            // Only the type/header prefix participates in header-name detection.
            let mut value = input.split(';').next().unwrap_or("").trim();
            if let Some((name, rest)) = value.split_once(':') {
                if !name.eq_ignore_ascii_case("content-type") {
                    return Err("Use a Content-Type header, not another header name.".into());
                }
                value = rest.trim();
            }
            wanted_type = Some(valid_media_type(value)?);
        }
        "Filename" => {
            if input.contains(['\0', '\r', '\n']) {
                return Err("Enter one filename or path without control characters.".into());
            }
            let name = input
                .trim()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            let candidates: Vec<_> = name
                .match_indices('.')
                .filter(|(i, _)| *i > 0)
                .map(|(i, _)| &name[i + 1..])
                .collect();
            if candidates.is_empty() || candidates.iter().any(|v| v.is_empty()) {
                return Err("The filename has no extension to look up. Choose a file with an extension or use media-type search.".into());
            }
            wanted_ext = Some(
                candidates
                    .iter()
                    .find(|ext| data.iter().any(|row| has_extension(row, ext)))
                    .copied()
                    .unwrap_or(candidates.last().copied().unwrap_or(""))
                    .to_string(),
            );
        }
        "Search" => {
            if input.trim().starts_with('.') && !input.trim().contains(char::is_whitespace) {
                wanted_ext = Some(extension(input)?);
            } else if let Ok(media_type) = valid_media_type(input) {
                wanted_type = Some(media_type);
            }
        }
        _ => return Err("Choose a supported MIME lookup mode.".into()),
    }
    let family = parameter(params, "family", "All");
    let mut rows = Vec::new();
    for item in data {
        let media_type = item
            .get("media_type")
            .or_else(|| item.get("type"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !choice_matches(media_type.split('/').next().unwrap_or(""), family) {
            continue;
        }
        if wanted_type
            .as_ref()
            .is_some_and(|wanted| !wanted.eq_ignore_ascii_case(media_type))
            || wanted_ext
                .as_ref()
                .is_some_and(|wanted| !has_extension(item, wanted))
        {
            continue;
        }
        let mut row = item.clone();
        row["media_type"] = json!(media_type);
        if wanted_type.is_some()
            || wanted_ext.is_some()
            || mode != "Search"
            || matches_search(&row, &terms)
        {
            rows.push(row);
        }
    }
    result(
        "mime-lookup",
        input,
        data.len(),
        rows,
        columns(&[
            ("media_type", "Media type"),
            ("extensions", "Extensions"),
            ("description", "Description"),
            ("source", "Registration source"),
        ]),
        json!({"label":"IANA media types and pinned mime-db extension mappings","url":"https://www.iana.org/assignments/media-types/media-types.xhtml","retrieved":"2026-12-11"}),
        &[
            "Extensions are conventions, not proof of file content. One extension can map to multiple media types.",
            "Content-Type mode looks up the type/subtype only; parameters are not interpreted. Filename mode never opens a file.",
        ],
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if input.len() > 4096 {
        return Err("Keep reference searches within 4,096 bytes.".into());
    }
    match id {
        "ascii-table" => ascii(input, params),
        "http-status" => http(input, params),
        "http-headers-reference" => headers(input, params),
        "mime-lookup" => mime(input, params),
        _ => Err("This reference tool is unavailable.".into()),
    }
}

/// The host reads no more than this prefix for a selected file.
pub const MAX_MIME_PREFIX_BYTES: usize = 64 * 1024;

struct Detection {
    media_type: Option<&'static str>,
    method: &'static str,
    confidence: &'static str,
    evidence: String,
}

fn plain_text(text: &str) -> bool {
    text.chars()
        .all(|ch| !ch.is_control() || matches!(ch, '\t' | '\n' | '\r' | '\u{c}'))
}

fn detect_text(text: &str, complete: bool) -> Detection {
    let text = text.trim_start_matches('\u{feff}');
    let trimmed = text.trim();
    if complete && !trimmed.is_empty() && serde_json::from_str::<Value>(trimmed).is_ok() {
        return Detection {media_type:Some("application/json"),method:"parsed-text",confidence:"parsed",evidence:"The complete sampled file parses as JSON. This does not validate an application-specific schema.".into()};
    }
    if complete
        && trimmed.starts_with('<')
        && let Ok(document) = roxmltree::Document::parse(trimmed)
    {
        let root = document.root_element();
        let (media_type, name) = if root.tag_name().name() == "svg"
            && root.tag_name().namespace() == Some("http://www.w3.org/2000/svg")
        {
            ("image/svg+xml", "SVG XML")
        } else if root.tag_name().name().eq_ignore_ascii_case("html") {
            if root.tag_name().namespace() == Some("http://www.w3.org/1999/xhtml") {
                ("application/xhtml+xml", "XHTML XML")
            } else {
                ("text/html", "HTML-shaped XML")
            }
        } else {
            ("application/xml", "XML")
        };
        return Detection {
            media_type: Some(media_type),
            method: "parsed-text",
            confidence: "parsed",
            evidence: format!(
                "The complete sampled file parses as {name}. External resources are not loaded."
            ),
        };
    }
    let lower = trimmed
        .get(..trimmed.floor_char_boundary(256))
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    if ["<!doctype html", "<html", "<head", "<body"]
        .iter()
        .any(|prefix| {
            lower.strip_prefix(prefix).is_some_and(|rest| {
                rest.starts_with(|ch: char| ch.is_ascii_whitespace() || ch == '>')
            })
        })
    {
        return Detection {media_type:Some("text/html"),method:"text-heuristic",confidence:"probable",evidence:"The text starts with an HTML document marker. It is not rendered, executed or validated.".into()};
    }
    if lower.starts_with("<?xml") {
        return Detection {
            media_type: Some("application/xml"),
            method: "text-heuristic",
            confidence: "probable",
            evidence:
                "The text starts with an XML declaration. The full document has not been validated."
                    .into(),
        };
    }
    Detection {
        media_type: Some("text/plain"),
        method: "text-heuristic",
        confidence: "probable",
        evidence: if complete {
            "The sampled file is readable text with no recognized structured format."
        } else {
            "The inspected prefix is readable text; later bytes may contain other content."
        }
        .into(),
    }
}

fn detect(prefix: &[u8], complete: bool) -> Detection {
    if prefix.is_empty() {
        return Detection {
            media_type: None,
            method: "empty",
            confidence: "none",
            evidence: "The file is empty; content cannot identify a media type.".into(),
        };
    }
    if let Some(kind) = craft_sniff::identify(prefix) {
        return Detection {
            media_type: Some(kind.mime_type()),
            method: "signature",
            confidence: "signature",
            evidence: format!(
                "The prefix matches the {kind:?} signature. Signatures do not validate the complete file or distinguish every subtype in a shared container."
            ),
        };
    }
    let utf8 = match std::str::from_utf8(prefix) {
        Ok(text) => Some(text),
        Err(error) if !complete && error.error_len().is_none() => prefix
            .get(..error.valid_up_to())
            .and_then(|value| std::str::from_utf8(value).ok()),
        Err(_) => None,
    };
    if let Some(text) = utf8.filter(|text| !text.is_empty() && plain_text(text)) {
        return detect_text(text, complete);
    }
    let little = prefix.starts_with(&[0xff, 0xfe]);
    let big = prefix.starts_with(&[0xfe, 0xff]);
    if little || big {
        let bytes = prefix.get(2..).unwrap_or(&[]);
        let mut units: Vec<u16> = bytes
            .chunks_exact(2)
            .filter_map(|pair| {
                let a = *pair.first()?;
                let b = *pair.get(1)?;
                Some(if little {
                    u16::from_le_bytes([a, b])
                } else {
                    u16::from_be_bytes([a, b])
                })
            })
            .collect();
        if !complete
            && units
                .last()
                .is_some_and(|last| (0xd800..=0xdbff).contains(last))
        {
            units.pop();
        }
        if (!complete || bytes.len() % 2 == 0)
            && let Ok(text) = String::from_utf16(&units)
            && plain_text(&text)
        {
            let mut detection = detect_text(&text, complete);
            detection.evidence.push_str(if little {
                " A UTF-16 little-endian byte-order mark is present."
            } else {
                " A UTF-16 big-endian byte-order mark is present."
            });
            return detection;
        }
    }
    Detection {media_type:None,method:"unknown",confidence:"none",evidence:"No supported signature or readable-text pattern matched the inspected bytes. Filename suggestions are separate and may be wrong.".into()}
}

/// Inspect only caller-supplied bytes. This function never opens a path or sends data.
/// `file_size` is the full file length; `prefix` starts at byte zero and is bounded.
pub fn inspect_mime_bytes(
    prefix: &[u8],
    file_name: &str,
    file_size: u64,
) -> Result<Output, String> {
    if prefix.len() > MAX_MIME_PREFIX_BYTES {
        return Err("MIME inspection accepts at most 64 KiB from the beginning of a file.".into());
    }
    if file_size < prefix.len() as u64 {
        return Err("The inspected prefix cannot be longer than the file.".into());
    }
    if file_name.len() > 4096 || file_name.contains(['\0', '\r', '\n']) {
        return Err("Use a filename within 4,096 bytes without control characters.".into());
    }
    if prefix.is_empty() && file_size > 0 {
        return Err("Read the beginning of this nonempty file before inspecting it.".into());
    }
    let complete = file_size == prefix.len() as u64;
    let detection = detect(prefix, complete);
    let data = cached_rows(
        &MIME,
        include_str!("../data/developer-references/mime-types.json"),
    )?;
    let name = file_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let extension = name
        .match_indices('.')
        .filter(|(i, _)| *i > 0)
        .map(|(i, _)| &name[i + 1..])
        .find(|ext| data.iter().any(|row| has_extension(row, ext)));
    let suggestions: Vec<&str> = data
        .iter()
        .filter(|row| extension.is_some_and(|ext| has_extension(row, ext)))
        .filter_map(|row| {
            row.get("media_type")
                .or_else(|| row.get("type"))
                .and_then(Value::as_str)
        })
        .collect();
    let conflict = detection
        .media_type
        .filter(|_| !suggestions.is_empty())
        .map(|media_type| {
            !suggestions
                .iter()
                .any(|suggestion| suggestion.eq_ignore_ascii_case(media_type))
        });
    let row = json!({
        "media_type":detection.media_type.unwrap_or("Not identified"),
        "description":detection.evidence,"method":detection.method,"confidence":detection.confidence,
        "file_name":file_name,"extension_suggestions":suggestions,
        "evidence":detection.evidence,
    });
    Output::json(&json!({
        "tool":"mime-lookup","query":file_name,"total":1,"count":1,
        "columns":columns(&[("media_type","Detected media type"),("method","Method"),("evidence","Evidence"),("extension_suggestions","Filename suggestions")]),
        "rows":[row],
        "source":{"label":"Local signature and bounded text inspection","url":"https://www.iana.org/assignments/media-types/media-types.xhtml","retrieved":"2026-12-11"},
        "notes":["Only the first 64 KiB is read. Signatures and text patterns are clues, not complete-file validation.","Filename extension suggestions do not override content inspection. No file is uploaded or executed."],
        "detection":{
            "fileName":file_name,"fileBytes":file_size,"inspectedBytes":prefix.len(),"prefixOnly":!complete,
            "mediaType":detection.media_type,"method":detection.method,"confidence":detection.confidence,"evidence":detection.evidence,
            "extensionSuggestions":suggestions,"extensionConflict":conflict,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn query(id: &str, input: &str, params: &[(&str, &str)]) -> Value {
        let params = params
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        serde_json::from_str(&crate::run(id, input, &params).unwrap().text).unwrap()
    }
    fn inspected(bytes: &[u8], name: &str, size: u64) -> Value {
        serde_json::from_str(&inspect_mime_bytes(bytes, name, size).unwrap().text).unwrap()
    }
    #[test]
    fn ascii_groups_are_complete_and_numeric_roundtrip_is_exact() {
        for (group, count) in [
            ("All", 128),
            ("Control", 33),
            ("Letters", 52),
            ("Symbols", 32),
            ("Digits", 10),
            ("Printable", 95),
            ("Whitespace", 6),
        ] {
            let result = query("ascii-table", "", &[("group", group)]);
            assert_eq!(result["count"], count, "{group}");
            assert_eq!(result["total"], 128);
        }
        for code in 0_u8..=127 {
            for (kind, value) in [
                ("Decimal", code.to_string()),
                ("Hexadecimal", format!("0x{code:X}")),
                ("Octal", format!("0o{code:o}")),
                ("Binary", format!("0b{code:b}")),
            ] {
                let row = query("ascii-table", &value, &[("query_kind", kind)]);
                assert_eq!(row["count"], 1);
                assert_eq!(row["rows"][0]["decimal"], code);
                assert_eq!(row["rows"][0]["value"], char::from(code).to_string());
            }
        }
    }
    #[test]
    fn ascii_exact_whitespace_is_not_trimmed_and_bad_codes_fail() {
        assert_eq!(
            query("ascii-table", " ", &[("query_kind", "Character")])["rows"][0]["decimal"],
            32
        );
        assert_eq!(
            query("ascii-table", "\n", &[("query_kind", "Character")])["rows"][0]["decimal"],
            10
        );
        for (kind, value) in [
            ("Character", "é"),
            ("Character", "ab"),
            ("Decimal", "128"),
            ("Decimal", "-1"),
            ("Decimal", "+1"),
            ("Hexadecimal", "0x80"),
            ("Binary", "102"),
            ("Octal", "8"),
        ] {
            assert!(exact_ascii(value, kind).is_err(), "{kind} {value}");
        }
    }
    #[test]
    fn headers_exact_names_and_both_directions_are_queryable() {
        let result = query(
            "http-headers-reference",
            "content-type",
            &[("direction", "Request")],
        );
        assert_eq!(result["count"], 1);
        assert_eq!(result["rows"][0]["name"], "Content-Type");
        assert_eq!(result["rows"][0]["direction"], "Both");
        assert_eq!(
            query(
                "http-headers-reference",
                "content-type",
                &[("direction", "Response")]
            )["count"],
            1
        );
        assert_eq!(
            query(
                "http-headers-reference",
                "content-type",
                &[("category", "Security")]
            )["count"],
            0
        );
        assert_eq!(
            query("http-headers-reference", "zzzz-no-such-header", &[])["count"],
            0
        );
    }
    #[test]
    fn status_numeric_query_does_not_match_unrelated_reference_urls() {
        assert_eq!(query("http-status", "200", &[])["count"], 1);
        assert_eq!(query("http-status", "200", &[])["rows"][0]["name"], "OK");
        assert_eq!(query("http-status", "200", &[("class", "4xx")])["count"], 0);
        assert_eq!(query("http-status", "999", &[])["count"], 0);
        let result = query("http-status", "4xx", &[]);
        assert!(result["count"].as_u64().unwrap() > 10);
        assert!(
            result["rows"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["class"] == "4xx")
        );
    }
    #[test]
    fn mime_modes_normalize_case_and_keep_ambiguous_extensions() {
        for (mode, input) in [
            ("Search", ".PDF"),
            ("Extension", "PDF"),
            ("Filename", r"C:\docs\report.PDF"),
            ("Media type", "APPLICATION/PDF"),
            (
                "Content-Type",
                "Content-Type: application/pdf; charset=binary",
            ),
        ] {
            let result = query("mime-lookup", input, &[("mode", mode)]);
            assert_eq!(result["count"], 1, "{mode}");
            assert_eq!(result["rows"][0]["media_type"], "application/pdf");
        }
        let result = query("mime-lookup", "xml", &[("mode", "Extension")]);
        let values: Vec<_> = result["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["media_type"].as_str().unwrap())
            .collect();
        assert!(values.contains(&"application/xml"));
        assert!(values.contains(&"text/xml"));
        assert_eq!(
            query("mime-lookup", "application/pdf", &[("family", "audio")])["count"],
            0
        );
    }

    #[test]
    fn mime_lookup_matches_mixed_case_iana_registration_names() {
        for input in ["application/A2L", "application/a2l", "APPLICATION/A2L"] {
            let result = query("mime-lookup", input, &[("mode", "Media type")]);
            assert_eq!(result["count"], 1);
            assert_eq!(result["rows"][0]["media_type"], "application/A2L");
        }
        let data = cached_rows(
            &MIME,
            include_str!("../data/developer-references/mime-types.json"),
        )
        .unwrap();
        let mut names = std::collections::BTreeSet::new();
        for row in data {
            let name = string(row, "type");
            assert!(
                names.insert(name.to_ascii_lowercase()),
                "Duplicate case-insensitive MIME registration: {name}"
            );
        }
    }
    #[test]
    fn mime_invalid_inputs_are_actionable_not_silent_guesses() {
        for (mode, input) in [
            ("Extension", "../pdf"),
            ("Media type", "text"),
            ("Media type", "text/plain; charset=utf-8"),
            ("Media type", "image/*"),
            ("Content-Type", "Content-Length: 12"),
            ("Content-Type", "text/plain\r\nX: value"),
            ("Filename", ".gitignore"),
            ("Filename", "report."),
        ] {
            let params = [("mode".to_string(), mode.to_string())]
                .into_iter()
                .collect();
            assert!(
                crate::run("mime-lookup", input, &params).is_err(),
                "{mode}: {input}"
            );
        }
    }

    #[test]
    fn mime_content_type_parameters_may_contain_colons() {
        for input in [
            r#"application/ld+json; profile="https://example.org/context""#,
            r#"Content-Type: application/ld+json; profile="https://example.org/context""#,
        ] {
            let result = query("mime-lookup", input, &[("mode", "Content-Type")]);
            assert_eq!(result["count"], 1);
            assert_eq!(result["rows"][0]["media_type"], "application/ld+json");
        }
        for input in [
            "application/ld+json; profile=\"https://example.org/context\"\r\nX-Injected: yes",
            "Content-Type: application/ld+json;\nprofile=\"https://example.org/context\"",
        ] {
            let params = [("mode".to_string(), "Content-Type".to_string())]
                .into_iter()
                .collect();
            assert!(crate::run("mime-lookup", input, &params).is_err());
        }
    }
    #[test]
    fn signature_detection_is_separate_from_extension_hints() {
        let png = b"\x89PNG\r\n\x1a\n";
        let result = inspected(png, "picture.pdf", png.len() as u64);
        assert_eq!(result["detection"]["mediaType"], "image/png");
        assert_eq!(result["detection"]["method"], "signature");
        assert_eq!(result["detection"]["extensionConflict"], true);
        assert_eq!(
            result["detection"]["extensionSuggestions"],
            json!(["application/pdf"])
        );
        let zip = inspected(b"PK\x03\x04", "book.epub", 1000);
        assert_eq!(zip["detection"]["mediaType"], "application/zip");
        assert_eq!(zip["detection"]["prefixOnly"], true);
        let unknown = inspected(&[0, 1, 2, 3], "picture.png", 4);
        assert_eq!(unknown["detection"]["mediaType"], Value::Null);
        assert_eq!(unknown["detection"]["extensionConflict"], Value::Null);
    }
    #[test]
    fn complete_text_formats_are_parsed_and_partial_text_is_only_heuristic() {
        for (text, mime) in [
            (r#"{"x":1}"#, "application/json"),
            ("<?xml version=\"1.0\"?><root/>", "application/xml"),
            (
                "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
                "image/svg+xml",
            ),
            ("<html><body>Hello</body></html>", "text/html"),
        ] {
            let result = inspected(text.as_bytes(), "unlabelled", text.len() as u64);
            assert_eq!(result["detection"]["mediaType"], mime);
            assert_eq!(result["detection"]["method"], "parsed-text");
        }
        let result = inspected(br#"{"x":"#, "data.json", 1000);
        assert_eq!(result["detection"]["mediaType"], "text/plain");
        assert_eq!(result["detection"]["method"], "text-heuristic");
        assert_eq!(
            inspected(b"hello", "fake.pdf", 5)["detection"]["extensionConflict"],
            true
        );
    }
    #[test]
    fn bounded_utf8_utf16_and_empty_detection_do_not_invent_certainty() {
        let partial = b"hello \xe2\x82";
        assert_eq!(
            inspected(partial, "", 100)["detection"]["mediaType"],
            "text/plain"
        );
        assert_eq!(
            inspected(partial, "", partial.len() as u64)["detection"]["mediaType"],
            Value::Null
        );
        assert_eq!(
            inspected(&[0xe2], "", 2)["detection"]["mediaType"],
            Value::Null
        );
        for little in [true, false] {
            let mut bytes = if little {
                vec![0xff, 0xfe]
            } else {
                vec![0xfe, 0xff]
            };
            for unit in "Hello 世界".encode_utf16() {
                bytes.extend_from_slice(&if little {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            let result = inspected(&bytes, "words.bin", bytes.len() as u64);
            assert_eq!(result["detection"]["mediaType"], "text/plain");
        }
        let result = inspected(&[], "empty.png", 0);
        assert_eq!(result["detection"]["method"], "empty");
        assert_eq!(result["detection"]["mediaType"], Value::Null);
        assert!(inspect_mime_bytes(&[], "not-empty", 10).is_err());
        assert!(inspect_mime_bytes(&[0, 1], "short", 1).is_err());
        assert!(inspect_mime_bytes(&vec![0; MAX_MIME_PREFIX_BYTES + 1], "large", 100000).is_err());
    }
    #[test]
    fn full_reference_results_are_bounded_and_counts_are_truthful() {
        for tool in TOOLS {
            let output = crate::run(tool.id, "", &Parameters::new()).unwrap();
            assert!(output.text.len() < crate::MAX_OUTPUT_BYTES);
            let result: Value = serde_json::from_str(&output.text).unwrap();
            assert_eq!(result["total"], result["count"]);
            assert_eq!(
                result["count"].as_u64().unwrap() as usize,
                result["rows"].as_array().unwrap().len()
            );
            assert!(!result["rows"].as_array().unwrap().is_empty());
        }
    }
}
