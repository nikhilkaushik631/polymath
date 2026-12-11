//! Local QR and linear barcode construction. Generated SVG contains only local shapes/text.
//! Encoding uses pinned MIT libraries; payload builders and presentation are Polymath code.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use barcoders::sym::{code39::Code39, code128::Code128, ean8::EAN8, ean13::EAN13};
use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};
use serde::{Deserialize, Serialize};

pub const MAX_CODE_EDGE: u32 = 8192;
pub const MAX_CODE_PIXELS: u64 = 64_000_000;
const MAX_PAYLOAD_BYTES: usize = 16_384;
const MODES: &[&str] = &[
    "Link", "Text", "WiFi", "Email", "Phone", "SMS", "Contact", "Location",
];
const FORMATS: &[&str] = &["Code128", "EAN13", "UPCA", "EAN8", "Code39"];
const YES_NO: &[&str] = &["No", "Yes"];

const fn field(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    kind: FieldKind,
) -> Field {
    Field {
        key,
        label,
        default,
        kind,
    }
}
const fn qr_fields(mode: &'static str) -> [Field; 21] {
    [
        field("mode", "Content type", mode, FieldKind::Choice(MODES)),
        field(
            "auth",
            "WiFi security",
            "WPA",
            FieldKind::Choice(&["WPA", "WEP", "Open"]),
        ),
        field("password", "WiFi password", "", FieldKind::Secret),
        field("hidden", "Hidden network", "No", FieldKind::Choice(YES_NO)),
        field("subject", "Email subject", "", FieldKind::Text),
        field("message", "Message", "", FieldKind::Multiline),
        field("last_name", "Last name", "", FieldKind::Text),
        field("organization", "Organization", "", FieldKind::Text),
        field("title", "Job title", "", FieldKind::Text),
        field("phone", "Contact phone", "", FieldKind::Text),
        field("email", "Contact email", "", FieldKind::Text),
        field("website", "Contact website", "", FieldKind::Text),
        field(
            "longitude",
            "Longitude (−180 to 180)",
            "0",
            FieldKind::Number,
        ),
        field(
            "ecc",
            "Error correction",
            "M",
            FieldKind::Choice(&["L", "M", "Q", "H"]),
        ),
        field("scale", "Pixels per module (4–40)", "16", FieldKind::Number),
        field(
            "quiet_zone",
            "Quiet zone (0–10 modules)",
            "4",
            FieldKind::Number,
        ),
        field("foreground", "Code color", "#111111", FieldKind::Text),
        field("background", "Background color", "#ffffff", FieldKind::Text),
        field(
            "shape",
            "Module shape",
            "Square",
            FieldKind::Choice(&["Square", "Rounded"]),
        ),
        field("address", "Contact address", "", FieldKind::Text),
        field("notes", "Contact notes", "", FieldKind::Multiline),
    ]
}
const fn barcode_fields(format: &'static str) -> [Field; 6] {
    [
        field(
            "format",
            "Barcode format",
            format,
            FieldKind::Choice(FORMATS),
        ),
        field("bar_width", "Bar width (1–6 px)", "3", FieldKind::Number),
        field(
            "bar_height",
            "Bar height (40–240 px)",
            "110",
            FieldKind::Number,
        ),
        field(
            "show_text",
            "Show readable text",
            "Yes",
            FieldKind::Choice(YES_NO),
        ),
        field("foreground", "Bar color", "#111111", FieldKind::Text),
        field("background", "Background color", "#ffffff", FieldKind::Text),
    ]
}
const QR_FIELDS: [Field; 21] = qr_fields("Link");
const WIFI_FIELDS: [Field; 21] = qr_fields("WiFi");
const CONTACT_FIELDS: [Field; 21] = qr_fields("Contact");
const BARCODE_FIELDS: [Field; 6] = barcode_fields("Code128");
const EAN_FIELDS: [Field; 6] = barcode_fields("EAN13");
const UPC_FIELDS: [Field; 6] = barcode_fields("UPCA");

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "qr-generator",
        name: "QR Code Generator",
        category: "Design",
        description: "Create a local QR code for links, text, WiFi, contact details and more. Preview and export PNG or SVG.",
        input_label: "Content",
        input_hint: "https://example.com",
        fields: &QR_FIELDS,
    },
    Tool {
        id: "wifi-qr",
        name: "WiFi QR Code",
        category: "Design",
        description: "Share network details in a QR code. Passwords stay local and are readable by anyone who scans the code.",
        input_label: "Network name (SSID)",
        input_hint: "Studio WiFi",
        fields: &WIFI_FIELDS,
    },
    Tool {
        id: "vcard-qr",
        name: "Contact QR Code",
        category: "Design",
        description: "Create a vCard contact QR code with name, organization and contact details. Nothing is uploaded.",
        input_label: "First name",
        input_hint: "Alex",
        fields: &CONTACT_FIELDS,
    },
    Tool {
        id: "barcode-generator",
        name: "Barcode Generator",
        category: "Design",
        description: "Create Code128, Code39, EAN-13, UPC-A or EAN-8 symbols with verified check digits and readable labels.",
        input_label: "Barcode value",
        input_hint: "POLYMATH-001",
        fields: &BARCODE_FIELDS,
    },
    Tool {
        id: "ean-barcode",
        name: "EAN-13 Barcode",
        category: "Design",
        description: "Generate a retail-format symbol from 12 digits, or verify all 13. A valid check digit does not assign a retail identifier.",
        input_label: "Barcode value",
        input_hint: "400638133393",
        fields: &EAN_FIELDS,
    },
    Tool {
        id: "upc-barcode",
        name: "UPC-A Barcode",
        category: "Design",
        description: "Generate a retail-format symbol from 11 digits, or verify all 12. A valid check digit does not assign a retail identifier.",
        input_label: "Barcode value",
        input_hint: "03600029145",
        fields: &UPC_FIELDS,
    },
];

/// Immutable generated artifact. Matrix rows exclude margins; SVG is the complete export.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeArtifact {
    pub schema_version: u32,
    pub tool: String,
    pub kind: String,
    pub payload: String,
    pub symbology: String,
    pub width: u32,
    pub height: u32,
    pub module_size: u32,
    pub offset_x: u32,
    pub offset_y: u32,
    pub rows: Vec<String>,
    pub foreground: String,
    pub background: String,
    pub shape: String,
    pub quiet_zone: u32,
    pub label: Option<String>,
    pub ecc: Option<String>,
    pub qr_version: Option<u8>,
    pub svg: String,
    pub notes: Vec<String>,
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if input.len() > MAX_PAYLOAD_BYTES {
        return Err(
            "Content exceeds the QR/barcode input budget; shorten it before generating.".into(),
        );
    }
    let artifact = match id {
        "qr-generator" | "wifi-qr" | "vcard-qr" => make_qr(id, input, params)?,
        "barcode-generator" | "ean-barcode" | "upc-barcode" => make_barcode(id, input, params)?,
        _ => return Err("Unknown code generator.".into()),
    };
    Output::json(&serde_json::to_value(artifact).map_err(|e| e.to_string())?)
}

fn integer(
    params: &Parameters,
    key: &str,
    default: &str,
    min: u32,
    max: u32,
) -> Result<u32, String> {
    let value = parameter(params, key, default)
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("Enter a whole number from {min} to {max} for {key}."))?;
    if !(min..=max).contains(&value) {
        return Err(format!("Choose {key} from {min} to {max}."));
    }
    Ok(value)
}
fn color(params: &Parameters, key: &str, default: &str) -> Result<String, String> {
    let value = parameter(params, key, default).trim();
    if value.len() != 7
        || !value.starts_with('#')
        || !value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
    {
        return Err(format!(
            "Use a six-digit HEX color such as #111111 for {key}."
        ));
    }
    Ok(value.to_ascii_lowercase())
}
fn luminance(hex: &str) -> f64 {
    let mut rgb = [0.0; 3];
    for (index, channel) in rgb.iter_mut().enumerate() {
        let value =
            u8::from_str_radix(&hex[1 + index * 2..3 + index * 2], 16).unwrap_or(0) as f64 / 255.0;
        *channel = if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        };
    }
    rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722
}
fn color_notes(foreground: &str, background: &str) -> Vec<String> {
    let foreground = luminance(foreground);
    let background = luminance(background);
    let ratio = (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05);
    let mut notes = Vec::new();
    if ratio < 4.5 {
        notes.push(format!("Low contrast ({ratio:.2}:1): use darker code marks and a lighter background, then test the exported code."));
    }
    if foreground >= background {
        notes.push("Light marks on a dark background may not scan reliably; dark marks on a light background are recommended.".into());
    }
    notes
}
fn dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0
        || height == 0
        || width > MAX_CODE_EDGE
        || height > MAX_CODE_EDGE
        || u64::from(width) * u64::from(height) > MAX_CODE_PIXELS
    {
        return Err(
            "Code image is too large. Reduce the module/bar width or shorten the content.".into(),
        );
    }
    Ok(())
}
fn safe_field(value: &str, name: &str, multiline: bool) -> Result<String, String> {
    if value.len() > 4096 {
        return Err(format!("{name} is too long; use at most 4096 UTF-8 bytes."));
    }
    if value
        .chars()
        .any(|c| c.is_control() && !(multiline && matches!(c, '\n' | '\r' | '\t')))
    {
        return Err(format!(
            "Remove unsupported control characters from {name}."
        ));
    }
    Ok(value.to_owned())
}
fn uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
fn email_address(value: &str) -> Result<String, String> {
    let value = safe_field(value.trim(), "Email address", false)?;
    let valid = value.rsplit_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !local.contains('@')
    });
    if !valid
        || value.chars().any(char::is_whitespace)
        || value
            .chars()
            .any(|c| matches!(c, '<' | '>' | ',' | ';' | '?' | '#'))
    {
        return Err("Enter one email address with a local part and domain.".into());
    }
    Ok(value)
}
fn telephone(value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 128
        || !value.bytes().any(|b| b.is_ascii_digit())
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+(). -".contains(&b))
    {
        return Err("Enter a phone number using digits, an optional +, spaces, parentheses, dots or hyphens.".into());
    }
    let canonical: String = value
        .bytes()
        .filter(|b| *b != b' ')
        .map(char::from)
        .collect();
    if canonical.matches('+').count() > 1 || canonical.find('+').is_some_and(|at| at != 0) {
        return Err("Put an optional + only at the beginning of the phone number.".into());
    }
    Ok(canonical)
}
fn link(value: &str) -> Result<String, String> {
    let value = safe_field(value.trim(), "Link", false)?;
    if value.is_empty() {
        return Err("Enter a link to encode.".into());
    }
    let value = if value.contains("://") {
        value
    } else {
        format!("https://{value}")
    };
    let parsed =
        url::Url::parse(&value).map_err(|_| "Enter a valid HTTP or HTTPS link.".to_owned())?;
    if !matches!(parsed.scheme(), "https" | "http")
        || parsed.host_str().is_none()
        || value.chars().any(char::is_whitespace)
    {
        return Err("Enter a valid HTTP or HTTPS link without spaces.".into());
    }
    Ok(value)
}
fn wifi_escape(value: &str) -> String {
    let mut escaped = String::new();
    for c in value.chars() {
        if matches!(c, '\\' | ';' | ',' | '"' | ':') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
fn vcard_escape(value: &str) -> Result<String, String> {
    let value = safe_field(value, "Contact field", true)?
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    Ok(value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,"))
}
fn vcard_line(output: &mut String, line: &str) {
    // RFC 2425/2426 folding: continuation whitespace counts toward the 75-octet limit.
    let mut used = 0;
    for ch in line.chars() {
        if used + ch.len_utf8() > 75 {
            output.push_str("\r\n ");
            used = 1;
        }
        output.push(ch);
        used += ch.len_utf8();
    }
    output.push_str("\r\n");
}
fn contact(input: &str, params: &Parameters) -> Result<String, String> {
    let first = input.trim();
    let last = parameter(params, "last_name", "").trim();
    if first.is_empty() && last.is_empty() {
        return Err("Enter a first or last name for the contact.".into());
    }
    let first = vcard_escape(first)?;
    let last = vcard_escape(last)?;
    let full = [first.as_str(), last.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    for line in [
        "BEGIN:VCARD".to_owned(),
        "VERSION:3.0".into(),
        format!("N:{last};{first};;;"),
        format!("FN:{full}"),
    ] {
        vcard_line(&mut out, &line);
    }
    for (key, property) in [
        ("organization", "ORG"),
        ("title", "TITLE"),
        ("phone", "TEL"),
        ("email", "EMAIL"),
        ("website", "URL"),
        ("address", "ADR"),
        ("notes", "NOTE"),
    ] {
        let value = parameter(params, key, "");
        if value.is_empty() {
            continue;
        }
        let checked = match key {
            "email" => email_address(value)?,
            "website" => link(value)?,
            _ => value.to_owned(),
        };
        let escaped = if key == "website" {
            checked
        } else {
            vcard_escape(&checked)?
        };
        let line = if key == "address" {
            format!("{property}:;;{escaped};;;;")
        } else {
            format!("{property}:{escaped}")
        };
        vcard_line(&mut out, &line);
    }
    vcard_line(&mut out, "END:VCARD");
    Ok(out)
}
fn qr_payload(id: &str, input: &str, params: &Parameters) -> Result<(String, String), String> {
    let default = match id {
        "wifi-qr" => "WiFi",
        "vcard-qr" => "Contact",
        _ => "Link",
    };
    let mode = parameter(params, "mode", default);
    let payload = match mode {
        "Text" => {
            if input.is_empty() {
                return Err("Enter text to encode.".into());
            }
            input.to_owned()
        }
        "Link" => link(input)?,
        "WiFi" => {
            let ssid = safe_field(input, "Network name", false)?;
            if ssid.is_empty() || ssid.len() > 32 {
                return Err("Enter a network name of 1–32 UTF-8 bytes.".into());
            }
            let auth = parameter(params, "auth", "WPA");
            let password = safe_field(parameter(params, "password", ""), "WiFi password", false)?;
            if auth != "Open" && password.is_empty() {
                return Err(
                    "Enter the WiFi password, or choose Open for a network without a password."
                        .into(),
                );
            }
            let mut out = format!(
                "WIFI:T:{};S:{};",
                if auth == "Open" { "nopass" } else { auth },
                wifi_escape(&ssid)
            );
            if auth != "Open" {
                out.push_str(&format!("P:{};", wifi_escape(&password)));
            }
            if parameter(params, "hidden", "No") == "Yes" {
                out.push_str("H:true;");
            }
            out.push(';');
            out
        }
        "Email" => {
            let to = email_address(input)?;
            let mut out = format!(
                "mailto:{}",
                to.split('@')
                    .map(uri_component)
                    .collect::<Vec<_>>()
                    .join("@")
            );
            let mut parts = Vec::new();
            for (key, name) in [("subject", "subject"), ("message", "body")] {
                let value = safe_field(parameter(params, key, ""), name, key == "message")?;
                if !value.is_empty() {
                    let value = if key == "message" {
                        value
                            .replace("\r\n", "\n")
                            .replace('\r', "\n")
                            .replace('\n', "\r\n")
                    } else {
                        value
                    };
                    parts.push(format!("{name}={}", uri_component(&value)));
                }
            }
            if !parts.is_empty() {
                out.push('?');
                out.push_str(&parts.join("&"));
            }
            out
        }
        "Phone" => format!("tel:{}", telephone(input)?),
        "SMS" => {
            let phone = telephone(input)?;
            let message = safe_field(parameter(params, "message", ""), "Message", true)?;
            if message.is_empty() {
                format!("sms:{phone}")
            } else {
                format!("sms:{phone}?body={}", uri_component(&message))
            }
        }
        "Contact" => contact(input, params)?,
        "Location" => {
            let lat = input
                .trim()
                .parse::<f64>()
                .map_err(|_| "Enter a latitude from −90 to 90.".to_owned())?;
            let lon = parameter(params, "longitude", "0")
                .trim()
                .parse::<f64>()
                .map_err(|_| "Enter a longitude from −180 to 180.".to_owned())?;
            if !lat.is_finite()
                || !lon.is_finite()
                || !(-90.0..=90.0).contains(&lat)
                || !(-180.0..=180.0).contains(&lon)
            {
                return Err("Latitude must be −90 to 90 and longitude −180 to 180.".into());
            }
            format!("geo:{lat},{lon}")
        }
        _ => return Err("Choose a valid QR content type.".into()),
    };
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err("The composed QR content is too long; shorten its fields.".into());
    }
    Ok((payload, mode.to_owned()))
}

fn make_qr(id: &str, input: &str, params: &Parameters) -> Result<CodeArtifact, String> {
    let (payload, mode) = qr_payload(id, input, params)?;
    let foreground = color(params, "foreground", "#111111")?;
    let background = color(params, "background", "#ffffff")?;
    let scale = integer(params, "scale", "16", 4, 40)?;
    let quiet = integer(params, "quiet_zone", "4", 0, 10)?;
    let ecc_name = parameter(params, "ecc", "M");
    let ecc = match ecc_name {
        "L" => QrCodeEcc::Low,
        "M" => QrCodeEcc::Medium,
        "Q" => QrCodeEcc::Quartile,
        "H" => QrCodeEcc::High,
        _ => return Err("Choose L, M, Q or H error correction.".into()),
    };
    let shape = parameter(params, "shape", "Square");
    if !matches!(shape, "Square" | "Rounded") {
        return Err("Choose Square or Rounded modules.".into());
    }
    let segments = if payload.is_ascii() {
        QrSegment::make_segments(&payload)
    } else {
        vec![
            QrSegment::make_eci(26),
            QrSegment::make_bytes(payload.as_bytes()),
        ]
    };
    // Empty segment vectors are forbidden above, including empty text and contacts.
    let qr = QrCode::encode_segments_advanced(&segments, ecc, Version::MIN, Version::MAX, None, false)
        .map_err(|_| "This content does not fit a QR code at the selected correction level. Shorten it or choose a lower correction level.".to_owned())?;
    let size = qr.size() as u32;
    let side = (size + 2 * quiet) * scale;
    dimensions(side, side)?;
    let rows = (0..qr.size())
        .map(|y| {
            (0..qr.size())
                .map(|x| if qr.get_module(x, y) { '1' } else { '0' })
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let mut notes = color_notes(&foreground, &background);
    if quiet < 4 {
        notes.push("QR codes need a four-module light quiet zone for reliable scanning. Add a clear border before using this export.".into());
    }
    if shape == "Rounded" {
        notes.push("Rounded data modules retain square finder patterns; test the exported code with your intended scanner.".into());
    }
    if mode == "WiFi" {
        notes.push(
            "Anyone with this code can read the network details, including its password.".into(),
        );
    }
    let mut artifact = CodeArtifact {
        schema_version: 1,
        tool: id.into(),
        kind: "qr".into(),
        payload,
        symbology: "QR".into(),
        width: side,
        height: side,
        module_size: scale,
        offset_x: quiet * scale,
        offset_y: quiet * scale,
        rows,
        foreground,
        background,
        shape: shape.into(),
        quiet_zone: quiet,
        label: None,
        ecc: Some(ecc_name.into()),
        qr_version: Some(qr.version().value()),
        svg: String::new(),
        notes,
    };
    artifact.svg = qr_svg(&artifact);
    Ok(artifact)
}
fn svg_start(artifact: &CodeArtifact) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><rect width=\"{}\" height=\"{}\" fill=\"{}\"/>",
        artifact.width,
        artifact.height,
        artifact.width,
        artifact.height,
        artifact.width,
        artifact.height,
        artifact.background
    )
}
fn qr_svg(artifact: &CodeArtifact) -> String {
    let mut svg = svg_start(artifact);
    svg.push_str(&format!("<g fill=\"{}\">", artifact.foreground));
    let side = artifact.rows.len();
    for (y, row) in artifact.rows.iter().enumerate() {
        let bytes = row.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            if bytes[x] == b'0' {
                x += 1;
                continue;
            }
            let finder = (y < 8 && (x < 8 || x + 8 >= side)) || (x < 8 && y + 8 >= side);
            let px = artifact.offset_x + x as u32 * artifact.module_size;
            let py = artifact.offset_y + y as u32 * artifact.module_size;
            if artifact.shape == "Rounded" && !finder {
                let radius = f64::from(artifact.module_size) / 2.0;
                svg.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{radius}\"/>",
                    f64::from(px) + radius,
                    f64::from(py) + radius
                ));
                x += 1;
            } else {
                let start = x;
                x += 1;
                while x < bytes.len()
                    && bytes[x] == b'1'
                    && (artifact.shape == "Square"
                        || (y < 8 && (x < 8 || x + 8 >= side))
                        || (x < 8 && y + 8 >= side))
                {
                    x += 1;
                }
                svg.push_str(&format!(
                    "<rect x=\"{px}\" y=\"{py}\" width=\"{}\" height=\"{}\"/>",
                    (x - start) as u32 * artifact.module_size,
                    artifact.module_size
                ));
            }
        }
    }
    svg.push_str("</g></svg>");
    svg
}
fn retail_value(input: &str, digits: usize) -> Result<String, String> {
    if !input.bytes().all(|b| b.is_ascii_digit())
        || !matches!(input.len(), n if n==digits || n+1==digits)
    {
        return Err(format!(
            "Enter {} data digits or all {digits} digits including the check digit.",
            digits - 1
        ));
    }
    let body = &input[..digits - 1];
    let sum: u32 = body
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 3 } else { 1 })
        .sum();
    let check = (10 - sum % 10) % 10;
    if input.len() == digits && u32::from(input.as_bytes()[digits - 1] - b'0') != check {
        return Err(format!(
            "The supplied check digit is incorrect; expected {check}."
        ));
    }
    Ok(format!("{body}{check}"))
}
fn code128_value(input: &str) -> Result<String, String> {
    if !input.is_ascii() {
        return Err("Code128 supports ASCII; use QR for Unicode text.".into());
    }
    let mut out = String::from("Ɓ");
    let mut set_a = false;
    for b in input.bytes() {
        if b < 32 && !set_a {
            out.push('À');
            set_a = true;
        }
        if b > 95 && set_a {
            out.push('Ɓ');
            set_a = false;
        }
        // barcoders uses U+00F7 as the Set B spelling of codeword 95 (DEL).
        // This is only encoder syntax: the artifact retains the original ASCII byte.
        out.push(if b == 127 { '\u{00f7}' } else { char::from(b) });
    }
    Ok(out)
}
fn make_barcode(id: &str, input: &str, params: &Parameters) -> Result<CodeArtifact, String> {
    // Spaces are valid Code128/Code39 data; retail formats trim outer whitespace only.
    let default = match id {
        "ean-barcode" => "EAN13",
        "upc-barcode" => "UPCA",
        _ => "Code128",
    };
    let format = parameter(params, "format", default);
    if input.is_empty() || input.len() > 128 {
        return Err("Enter 1–128 ASCII characters for the barcode.".into());
    }
    let error = |e: barcoders::error::Error| format!("The value is not valid for {format}: {e:?}.");
    let (payload, bits) = match format {
        "EAN13" => {
            let value = retail_value(input.trim(), 13)?;
            let bits = EAN13::new(&value).map_err(error)?.encode();
            (value, bits)
        }
        "UPCA" => {
            let value = retail_value(input.trim(), 12)?;
            let bits = EAN13::new(format!("0{value}")).map_err(error)?.encode();
            (value, bits)
        }
        "EAN8" => {
            let value = retail_value(input.trim(), 8)?;
            let bits = EAN8::new(&value).map_err(error)?.encode();
            (value, bits)
        }
        "Code128" => {
            let encoded = code128_value(input)?;
            let bits = Code128::new(encoded).map_err(error)?.encode();
            (input.to_owned(), bits)
        }
        "Code39" => {
            let value = input.to_ascii_uppercase();
            if !value.is_ascii() {
                return Err(
                    "Code39 supports uppercase ASCII letters, digits, spaces and - . $ / + %."
                        .into(),
                );
            }
            let bits = Code39::new(&value).map_err(error)?.encode();
            (value, bits)
        }
        _ => return Err("Choose a supported barcode format.".into()),
    };
    let scale = integer(params, "bar_width", "3", 1, 6)?;
    let bar_height = integer(params, "bar_height", "110", 40, 240)?;
    let show_text = parameter(params, "show_text", "Yes") == "Yes";
    let foreground = color(params, "foreground", "#111111")?;
    let background = color(params, "background", "#ffffff")?;
    let quiet = 11;
    let offset_y = 8;
    let width = (bits.len() as u32 + quiet * 2) * scale;
    let guard_height = if matches!(format, "EAN13" | "UPCA" | "EAN8") {
        8
    } else {
        0
    };
    let height = offset_y + bar_height + if show_text { 30 } else { guard_height + 8 };
    dimensions(width, height)?;
    let mut notes = color_notes(&foreground, &background);
    if matches!(format, "EAN13" | "UPCA" | "EAN8") {
        notes.push("A valid check digit verifies the number's structure; it does not assign a GS1 retail identifier.".into());
    }
    if format == "Code39" && payload != input {
        notes.push(
            "Code39 uses uppercase letters; the encoded value was normalized to uppercase.".into(),
        );
    }
    let label = show_text.then(|| {
        payload
            .chars()
            .map(|c| if c.is_control() { '�' } else { c })
            .collect()
    });
    let mut artifact = CodeArtifact {
        schema_version: 1,
        tool: id.into(),
        kind: "barcode".into(),
        payload,
        symbology: format.into(),
        width,
        height,
        module_size: scale,
        offset_x: quiet * scale,
        offset_y,
        rows: vec![
            bits.into_iter()
                .map(|b| if b == 1 { '1' } else { '0' })
                .collect(),
        ],
        foreground,
        background,
        shape: "Square".into(),
        quiet_zone: quiet,
        label,
        ecc: None,
        qr_version: None,
        svg: String::new(),
        notes,
    };
    artifact.svg = barcode_svg(&artifact, bar_height);
    Ok(artifact)
}
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn barcode_svg(artifact: &CodeArtifact, bar_height: u32) -> String {
    let mut svg = svg_start(artifact);
    svg.push_str(&format!("<g fill=\"{}\">", artifact.foreground));
    if let Some(row) = artifact.rows.first() {
        for (x, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'1') {
            let guard = match artifact.symbology.as_str() {
                "EAN13" | "UPCA" => x < 3 || (45..50).contains(&x) || x >= 92,
                "EAN8" => x < 3 || (31..36).contains(&x) || x >= 64,
                _ => false,
            };
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
                artifact.offset_x + x as u32 * artifact.module_size,
                artifact.offset_y,
                artifact.module_size,
                bar_height + if guard { 8 } else { 0 }
            ));
        }
    }
    if let Some(label) = &artifact.label {
        // Inter's supported ASCII/replacement glyphs fit inside 1.1 em each.
        // Keep the full label inside the unchanged canvas, even at one-pixel bars.
        let glyphs = label.chars().count().max(1) as f64;
        let font_size = (f64::from(artifact.width.saturating_sub(16)) / (glyphs * 1.1)).min(18.0);
        svg.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Inter, sans-serif\" font-size=\"{font_size}\">{}</text>",f64::from(artifact.width)/2.0,artifact.offset_y+bar_height+23,xml_escape(label)));
    }
    svg.push_str("</g></svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    #[test]
    fn qr_payload_preserves_unicode_and_mode_templates() {
        assert_eq!(
            qr_payload(
                "qr-generator",
                " Hello\n世界 ",
                &params(&[("mode", "Text")])
            )
            .unwrap()
            .0,
            " Hello\n世界 "
        );
        assert_eq!(
            qr_payload(
                "qr-generator",
                "a+b@example.com",
                &params(&[
                    ("mode", "Email"),
                    ("subject", "Hi & café"),
                    ("message", "Line 1\nLine 2")
                ])
            )
            .unwrap()
            .0,
            "mailto:a%2Bb@example.com?subject=Hi%20%26%20caf%C3%A9&body=Line%201%0D%0ALine%202"
        );
        assert_eq!(
            qr_payload(
                "qr-generator",
                "+1 (555) 123-4567",
                &params(&[("mode", "SMS"), ("message", "Hi: there")])
            )
            .unwrap()
            .0,
            "sms:+1(555)123-4567?body=Hi%3A%20there"
        );
        assert_eq!(
            qr_payload(
                "qr-generator",
                "-12.5",
                &params(&[("mode", "Location"), ("longitude", "180")])
            )
            .unwrap()
            .0,
            "geo:-12.5,180"
        );
    }
    #[test]
    fn wifi_escaping_hidden_and_open_networks() {
        assert_eq!(
            qr_payload(
                "wifi-qr",
                "A;B,\"C:D\\E",
                &params(&[("password", "p;ass:word"), ("hidden", "Yes")])
            )
            .unwrap()
            .0,
            "WIFI:T:WPA;S:A\\;B\\,\\\"C\\:D\\\\E;P:p\\;ass\\:word;H:true;;"
        );
        assert_eq!(
            qr_payload(
                "wifi-qr",
                "Guest",
                &params(&[("auth", "Open"), ("password", "must-not-appear")])
            )
            .unwrap()
            .0,
            "WIFI:T:nopass;S:Guest;;"
        );
        assert!(qr_payload("wifi-qr", "Guest", &Parameters::new()).is_err());
    }
    #[test]
    fn contact_properties_escape_and_utf8_fold_without_injection() {
        let payload = contact(
            "Alex",
            &params(&[
                ("last_name", "Test;Line\nEND:VCARD"),
                ("organization", "A,B\\C"),
                ("notes", &"é".repeat(100)),
            ]),
        )
        .unwrap();
        assert!(
            payload
                .starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\nN:Test\\;Line\\nEND:VCARD;Alex;;;\r\n")
        );
        assert!(payload.contains("ORG:A\\,B\\\\C\r\n"));
        assert!(payload.split("\r\n").all(|line| line.len() <= 75));
        assert_eq!(payload.matches("\r\nEND:VCARD\r\n").count(), 1);
    }
    #[test]
    fn retail_checks_preserve_leading_zeros_and_reject_wrong_supplied_digit() {
        assert_eq!(retail_value("400638133393", 13).unwrap(), "4006381333931");
        assert_eq!(retail_value("03600029145", 12).unwrap(), "036000291452");
        assert_eq!(retail_value("9638507", 8).unwrap(), "96385074");
        assert!(retail_value("4006381333932", 13).is_err());
        assert!(retail_value("036000291453", 12).is_err());
        assert!(retail_value("１２３４５６７", 8).is_err());
    }
    #[test]
    fn qr_exact_ecc_dimensions_and_structural_finder_modules() {
        let artifact = make_qr(
            "qr-generator",
            "HELLO WORLD",
            &params(&[("mode", "Text"), ("ecc", "L")]),
        )
        .unwrap();
        assert_eq!(artifact.ecc.as_deref(), Some("L"));
        assert_eq!(artifact.qr_version, Some(1));
        assert_eq!(artifact.rows.len(), 21);
        assert_eq!(artifact.width, 29 * 16);
        assert_eq!(&artifact.rows[0][..7], "1111111");
        assert_eq!(&artifact.rows[1][..7], "1000001");
        assert_eq!(&artifact.rows[2][..7], "1011101");
        assert!(artifact.svg.starts_with("<svg xmlns="));
    }
    #[test]
    fn barcode_modules_checksum_guards_and_code39_normalization() {
        let ean = make_barcode("ean-barcode", "400638133393", &Parameters::new()).unwrap();
        assert_eq!(ean.payload, "4006381333931");
        assert_eq!(ean.rows[0].len(), 95);
        assert_eq!(&ean.rows[0][..3], "101");
        assert_eq!(&ean.rows[0][45..50], "01010");
        assert_eq!(&ean.rows[0][92..], "101");
        assert_eq!(
            make_barcode(
                "barcode-generator",
                "abc-123",
                &params(&[("format", "Code39")])
            )
            .unwrap()
            .payload,
            "ABC-123"
        );
        let upc = make_barcode("upc-barcode", "03600029145", &Parameters::new()).unwrap();
        let equivalent = make_barcode("ean-barcode", "003600029145", &Parameters::new()).unwrap();
        assert_eq!(upc.rows, equivalent.rows);
    }
    #[test]
    fn color_markup_and_incorrect_parameters_are_rejected_or_warned() {
        assert!(
            make_qr(
                "qr-generator",
                "hello",
                &params(&[("mode", "Text"), ("foreground", "#fff\"/>bad")])
            )
            .is_err()
        );
        assert!(
            make_qr(
                "qr-generator",
                "hello",
                &params(&[("mode", "Text"), ("scale", "41")])
            )
            .is_err()
        );
        let artifact = make_qr(
            "qr-generator",
            "hello",
            &params(&[
                ("mode", "Text"),
                ("quiet_zone", "0"),
                ("foreground", "#ffffff"),
            ]),
        )
        .unwrap();
        assert!(artifact.notes.len() >= 2);
        assert!(artifact.svg.contains("fill=\"#ffffff\""));
        let barcode = make_barcode("barcode-generator", "<&\"'", &Parameters::new()).unwrap();
        assert!(barcode.svg.contains("&lt;&amp;&quot;&apos;"));
        assert!(!barcode.svg.contains("<script"));
    }
    #[test]
    fn qr_preserves_full_numeric_capacity_and_rejects_overflow() {
        let p = params(&[
            ("mode", "Text"),
            ("ecc", "L"),
            ("scale", "40"),
            ("quiet_zone", "10"),
        ]);
        let artifact = make_qr("qr-generator", &"1".repeat(7089), &p).unwrap();
        assert_eq!(artifact.qr_version, Some(40));
        assert_eq!(artifact.width, 7880);
        assert!(make_qr("qr-generator", &"1".repeat(7090), &p).is_err());
    }
    #[test]
    fn code128_retains_del_and_control_bytes_across_sets() {
        let input = "A\u{0001}a\u{007f}";
        let artifact = make_barcode("barcode-generator", input, &Parameters::new()).unwrap();
        assert_eq!(artifact.payload, input);
        assert_eq!(code128_value(input).unwrap(), "ƁAÀ\u{0001}Ɓa÷");
        // The DEL module pattern is codeword 95, not the literal division sign.
        let del = make_barcode("barcode-generator", "\u{007f}", &Parameters::new()).unwrap();
        assert_eq!(&del.rows[0][11..22], "10111101000");
        assert_eq!(del.payload.as_bytes(), &[127]);
    }

    #[test]
    fn narrow_barcode_labels_fit_without_clipping_or_truncation() {
        for (tool, input) in [
            ("ean-barcode", "400638133393".to_owned()),
            ("barcode-generator", "W".repeat(100)),
        ] {
            let artifact = make_barcode(tool, &input, &params(&[("bar_width", "1")])).unwrap();
            let svg = roxmltree::Document::parse(&artifact.svg).unwrap();
            let text = svg
                .descendants()
                .find(|node| node.has_tag_name("text"))
                .unwrap();
            let size: f64 = text.attribute("font-size").unwrap().parse().unwrap();
            let label = artifact.label.as_ref().unwrap();
            assert_eq!(text.text(), Some(label.as_str()));
            assert!(size < 18.0 && size > 0.0);
            assert!(
                size * label.chars().count() as f64 * 1.1 <= f64::from(artifact.width - 16) + 0.001
            );
            assert_eq!(artifact.offset_x, 11);
            assert_eq!(artifact.width, artifact.rows[0].len() as u32 + 22);
        }
    }

    #[test]
    fn alternate_presets_retain_all_modes_and_formats() {
        assert_eq!(
            make_qr("wifi-qr", "hello", &params(&[("mode", "Text")]))
                .unwrap()
                .payload,
            "hello"
        );
        assert_eq!(
            make_qr("vcard-qr", "example.com", &params(&[("mode", "Link")]))
                .unwrap()
                .payload,
            "https://example.com"
        );
        assert_eq!(
            make_barcode("ean-barcode", "ABC", &params(&[("format", "Code128")]))
                .unwrap()
                .payload,
            "ABC"
        );
    }
}
