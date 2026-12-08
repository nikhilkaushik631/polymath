//! Pending native utility batch. Root wiring and dependency declarations are separate.
//! No network, filesystem, process execution, or implicit document mutation.

use crate::{
    Field, FieldKind, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter,
};
use semver::Version;
use serde::{
    Deserialize,
    de::{self, SeqAccess, Visitor},
};
use serde_json::json;
use std::{cmp::Ordering, fmt};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use url::Url;

const MAX_ITEMS: usize = 10_000;
const MAX_URL_BYTES: usize = 16 * 1024;
const UTM: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
];

const fn choice(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    choices: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Choice(choices),
    }
}
const fn field(key: &'static str, label: &'static str, kind: FieldKind) -> Field {
    Field {
        key,
        label,
        default: "",
        kind,
    }
}
const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    input_label: &'static str,
    input_hint: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        description,
        category: "Developer",
        input_label,
        input_hint,
        fields,
    }
}

pub static TOOLS: &[Tool] = &[
    tool(
        "query-string-parser",
        "Query String Parser",
        "Decode up to 10,000 query pairs without losing duplicate keys or order. Invalid escapes and UTF-8 are rejected; empty segments are ignored.",
        "Query string",
        "?tag=rust&tag=ui",
        &[choice(
            "plus",
            "Plus signs",
            "Form space",
            &["Form space", "Literal plus"],
        )],
    ),
    tool(
        "query-string-builder",
        "Query String Builder",
        "Encode a JSON array of string pairs, preserving order and repeated keys. Uses form encoding; up to 10,000 pairs.",
        "JSON string pairs",
        r#"[["tag","rust"],["tag","ui"]]"#,
        &[
            choice("space", "Encode spaces", "Plus", &["Plus", "Percent-20"]),
            choice("prefix", "Prefix", "None", &["None", "?"]),
        ],
    ),
    tool(
        "url-parser",
        "URL Parser",
        "Inspect an absolute HTTP(S) URL locally. Rejects credentials, whitespace, backslashes and malformed escapes. Host/path normalize; default ports report null. No address is contacted.",
        "URL",
        "https://example.com/path?x=1#part",
        &[],
    ),
    tool(
        "utm-builder",
        "UTM Link Builder",
        "Add campaign parameters to an HTTP(S) URL. Keeps unrelated raw query components and fragments. Source, medium and campaign are required; existing lowercase UTM keys are replaced or rejected.",
        "URL",
        "https://example.com/read?lang=en",
        &[
            field("source", "Source", FieldKind::Text),
            field("medium", "Medium", FieldKind::Text),
            field("campaign", "Campaign", FieldKind::Text),
            field("term", "Term (optional)", FieldKind::Text),
            field("content", "Content (optional)", FieldKind::Text),
            choice(
                "existing",
                "Existing UTM values",
                "Replace",
                &["Replace", "Error"],
            ),
        ],
    ),
    tool(
        "utm-cleaner",
        "UTM Cleaner",
        "Remove only the five standard UTM campaign keys. Keeps other raw query components, duplicate keys, encoding and fragments unchanged. Does not visit the URL.",
        "URL",
        "https://example.com/?utm_source=email&x=1",
        &[choice(
            "case",
            "Key comparison",
            "Exact lowercase",
            &["Exact lowercase", "Ignore case"],
        )],
    ),
    tool(
        "semver-parser",
        "Semantic Version Parser",
        "Parse a strict major.minor.patch version, with optional prerelease and build metadata. No leading v or surrounding whitespace.",
        "Version",
        "1.2.3-beta.2+build.7",
        &[],
    ),
    tool(
        "semver-calculator",
        "Semantic Version Calculator",
        "Bump a version or compare precedence. Bumps clear prerelease/build metadata; precedence comparisons ignore build metadata.",
        "Version",
        "1.2.3",
        &[
            choice(
                "operation",
                "Operation",
                "Bump patch",
                &[
                    "Bump major",
                    "Bump minor",
                    "Bump patch",
                    "Compare precedence",
                ],
            ),
            field("other", "Other version (comparison only)", FieldKind::Text),
        ],
    ),
    tool(
        "chmod-calculator",
        "Permission Calculator",
        "Convert the ordinary nine Unix permission bits. Special setuid, setgid and sticky bits are unsupported. Produces text only; never changes a file.",
        "Permissions",
        "754 or rwxr-xr--",
        &[choice(
            "format",
            "Input format",
            "Octal",
            &["Octal", "Symbolic"],
        )],
    ),
    tool(
        "conventional-commit",
        "Conventional Commit Builder",
        "Build a commit message without running Git. Trims field edges; rejects control characters and line breaks in the summary. Scope accepts ASCII letters, digits and /._-.",
        "Summary",
        "preserve draft input",
        &[
            choice(
                "type",
                "Type",
                "fix",
                &[
                    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci",
                    "chore", "revert",
                ],
            ),
            field("scope", "Scope (optional)", FieldKind::Text),
            choice("breaking", "Breaking change", "No", &["No", "Yes"]),
            field("body", "Body (optional)", FieldKind::Multiline),
            field("footer", "Footer (optional)", FieldKind::Multiline),
        ],
    ),
    tool(
        "code-point-converter",
        "Unicode Code Point Converter",
        "Convert up to 10,000 Unicode scalar values to U+ tokens or back. Rejects surrogate code points and invalid tokens.",
        "Text or code points",
        "A🌍 or U+0041 U+1F30D",
        &[choice(
            "direction",
            "Direction",
            "Text to code points",
            &["Text to code points", "Code points to text"],
        )],
    ),
    tool(
        "unicode-inspector",
        "Unicode Inspector",
        "Inspect up to 10,000 Unicode scalars, grapheme count, UTF-8 length and NFC text. Code points reveal invisible characters; this is not a character-name database.",
        "Text",
        "e followed by a combining accent",
        &[],
    ),
    Tool {
        category: "Text",
        ..tool(
            "shuffle-lines",
            "Shuffle Lines",
            "Shuffle up to 10,000 LF-separated lines with OS randomness. Duplicate and empty lines remain. Preserve keeps CRLF/LF separators in their original positions; LF normalizes them. The final-newline state remains unchanged. Bare carriage returns are rejected. A shuffle can equal its input.",
            "Lines",
            "alpha\nbeta\ngamma",
            &[choice(
                "endings",
                "Line endings",
                "Preserve",
                &["Preserve", "LF"],
            )],
        )
    },
];

fn push(output: &mut String, text: &str) -> Result<(), String> {
    if output.len().saturating_add(text.len()) > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit.".into());
    }
    output.push_str(text);
    Ok(())
}

fn validate(id: &str, input: &str, params: &Parameters) -> Result<(), String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown developer tool.")?;
    if params
        .values()
        .fold(input.len(), |size, value| size.saturating_add(value.len()))
        > MAX_INPUT_BYTES
    {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|field| field.key == key)
            .ok_or("Unknown tool option.")?;
        let limit = if matches!(field.kind, FieldKind::Multiline) {
            16 * 1024
        } else {
            4096
        };
        if value.len() > limit {
            return Err(format!("{} is too long.", field.label));
        }
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err(format!("Choose a valid {}.", field.label));
        }
    }
    Ok(())
}

fn decode_component(input: &str, plus_space: bool) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let pair = bytes
                    .get(index + 1..index + 3)
                    .ok_or("Incomplete percent escape.")?;
                let high = char::from(pair[0])
                    .to_digit(16)
                    .ok_or("Invalid percent escape.")?;
                let low = char::from(pair[1])
                    .to_digit(16)
                    .ok_or("Invalid percent escape.")?;
                output.push((high * 16 + low) as u8);
                index += 3;
            }
            b'+' if plus_space => {
                output.push(b' ');
                index += 1;
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(output).map_err(|_| "Decoded component is not valid UTF-8.".into())
}

fn append_component(output: &mut String, input: &str, percent_space: bool) -> Result<(), String> {
    for part in url::form_urlencoded::byte_serialize(input.as_bytes()) {
        push(
            output,
            if percent_space && part == "+" {
                "%20"
            } else {
                part
            },
        )?;
    }
    Ok(())
}

fn parse_query(input: &str, plus_space: bool) -> Result<Vec<[String; 2]>, String> {
    let input = input.strip_prefix('?').unwrap_or(input);
    let mut pairs = Vec::new();
    // Count empty segments too, so hostile separators cannot bypass the work cap.
    for (index, segment) in input.split('&').enumerate() {
        if index == MAX_ITEMS {
            return Err("Use at most 10,000 query segments.".into());
        }
        if segment.is_empty() {
            continue;
        }
        let (key, value) = segment.split_once('=').unwrap_or((segment, ""));
        pairs.push([
            decode_component(key, plus_space)?,
            decode_component(value, plus_space)?,
        ]);
    }
    Ok(pairs)
}

// Typed arrays cannot trigger serde_json::Value's reserved number-key handling.
// Stop while deserializing instead of allocating an unbounded Vec then counting.
struct Pairs(Vec<[String; 2]>);
impl<'de> Deserialize<'de> for Pairs {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PairsVisitor;
        impl<'de> Visitor<'de> for PairsVisitor {
            type Value = Pairs;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("an array of up to 10,000 pairs of strings")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Pairs, A::Error> {
                let mut pairs = Vec::new();
                while let Some(pair) = access.next_element::<[String; 2]>()? {
                    if pairs.len() == MAX_ITEMS {
                        return Err(de::Error::custom("too many query pairs"));
                    }
                    pairs.push(pair);
                }
                Ok(Pairs(pairs))
            }
        }
        deserializer.deserialize_seq(PairsVisitor)
    }
}

fn build_query(input: &str, params: &Parameters) -> Result<String, String> {
    let pairs: Pairs = serde_json::from_str(input)
        .map_err(|_| "Provide a JSON array of at most 10,000 two-string pairs.")?;
    let mut output = String::new();
    if parameter(params, "prefix", "None") == "?" {
        push(&mut output, "?")?;
    }
    let percent_space = parameter(params, "space", "Plus") == "Percent-20";
    for (index, [key, value]) in pairs.0.iter().enumerate() {
        if index > 0 {
            push(&mut output, "&")?;
        }
        append_component(&mut output, key, percent_space)?;
        push(&mut output, "=")?;
        append_component(&mut output, value, percent_space)?;
    }
    Ok(output)
}

fn http_url(input: &str) -> Result<Url, String> {
    if input.len() > MAX_URL_BYTES {
        return Err("Use a URL of at most 16 KiB.".into());
    }
    if input
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
    {
        return Err("Encode URL whitespace and remove control characters or backslashes.".into());
    }
    let (scheme, authority_path) = input
        .split_once("://")
        .ok_or("Provide an absolute HTTP(S) URL with ://.")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err("Only HTTP and HTTPS URLs are supported.".into());
    }
    if authority_path
        .split(['/', '?', '#'])
        .next()
        .is_some_and(|authority| authority.contains('@'))
    {
        return Err("URLs containing credentials are unsupported.".into());
    }
    // Validate escapes independently: URL parsing accepts some malformed escapes.
    let _ = decode_component(input, false)?;
    let parsed = Url::parse(input).map_err(|_| "Provide a valid absolute HTTP(S) URL.")?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err("Provide an HTTP(S) URL with a host and without credentials.".into());
    }
    Ok(parsed)
}

fn utm(input: &str, params: &Parameters, build: bool) -> Result<String, String> {
    let _ = http_url(input)?;
    let (before_fragment, fragment) = match input.find('#') {
        Some(index) => (&input[..index], &input[index..]),
        None => (input, ""),
    };
    let (base, query) = match before_fragment.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (before_fragment, None),
    };
    let ignore_case = !build && parameter(params, "case", "Exact lowercase") == "Ignore case";
    let mut kept = Vec::new();
    let mut removed = false;
    if let Some(query) = query {
        for (index, segment) in query.split('&').enumerate() {
            if index == MAX_ITEMS {
                return Err("Use at most 10,000 query segments.".into());
            }
            let raw_key = segment.split_once('=').map_or(segment, |(key, _)| key);
            let key = decode_component(raw_key, true)?;
            let matches = UTM.iter().any(|name| {
                if ignore_case {
                    key.eq_ignore_ascii_case(name)
                } else {
                    key == *name
                }
            });
            if matches {
                if build && parameter(params, "existing", "Replace") == "Error" {
                    return Err("The URL already contains a standard UTM key.".into());
                }
                removed = true;
            } else {
                kept.push(segment);
            }
        }
    }
    if !build && !removed {
        return Ok(input.to_owned());
    }
    let mut components = kept.join("&");
    let mut has_component = !kept.is_empty();
    if build {
        for (index, (field, key)) in ["source", "medium", "campaign", "term", "content"]
            .iter()
            .zip(UTM)
            .enumerate()
        {
            let value = parameter(params, field, "");
            if index < 3 && value.trim().is_empty() {
                return Err(format!("{field} is required."));
            }
            if value.is_empty() {
                continue;
            }
            if has_component {
                push(&mut components, "&")?;
            }
            push(&mut components, key)?;
            push(&mut components, "=")?;
            append_component(&mut components, value, false)?;
            has_component = true;
        }
    }
    let mut output = String::new();
    push(&mut output, base)?;
    if !components.is_empty() || !kept.is_empty() && !build {
        push(&mut output, "?")?;
        push(&mut output, &components)?;
    }
    push(&mut output, fragment)?;
    if output.len() > MAX_URL_BYTES {
        return Err("The resulting URL exceeds 16 KiB.".into());
    }
    Ok(output)
}

fn version(input: &str) -> Result<Version, String> {
    if input.len() > 4096 {
        return Err("Use a version of at most 4096 bytes.".into());
    }
    Version::parse(input)
        .map_err(|_| "Use a strict semantic version such as 1.2.3-beta.2+build.7.".into())
}
fn calculate_version(input: &str, params: &Parameters) -> Result<String, String> {
    let current = version(input)?;
    if parameter(params, "operation", "Bump patch") == "Compare precedence" {
        let other = version(parameter(params, "other", ""))?;
        return Ok(match current.cmp_precedence(&other) {
            Ordering::Less => "less",
            Ordering::Equal => "equal",
            Ordering::Greater => "greater",
        }
        .into());
    }
    let increment = |value: u64| value.checked_add(1).ok_or("Version component overflow.");
    let bumped = match parameter(params, "operation", "Bump patch") {
        "Bump major" => Version::new(increment(current.major)?, 0, 0),
        "Bump minor" => Version::new(current.major, increment(current.minor)?, 0),
        "Bump patch" => Version::new(current.major, current.minor, increment(current.patch)?),
        _ => return Err("Choose a version operation.".into()),
    };
    Ok(bumped.to_string())
}

fn permissions(input: &str, params: &Parameters) -> Result<Output, String> {
    let input = input.trim();
    let mut bits = 0_u16;
    if parameter(params, "format", "Octal") == "Octal" {
        let digits = if input.len() == 4 {
            input
                .strip_prefix('0')
                .ok_or("Special permission bits are unsupported.")?
        } else {
            input
        };
        if digits.len() != 3 || !digits.bytes().all(|byte| (b'0'..=b'7').contains(&byte)) {
            return Err("Enter three octal digits, optionally prefixed with 0.".into());
        }
        for byte in digits.bytes() {
            bits = (bits << 3) | u16::from(byte - b'0');
        }
    } else {
        if input.len() != 9 {
            return Err("Enter nine symbolic permission characters, such as rwxr-xr--.".into());
        }
        for (index, byte) in input.bytes().enumerate() {
            let expected = b"rwx"[index % 3];
            if byte != expected && byte != b'-' {
                return Err(
                    "Use only positional r, w, x or -. Special bits are unsupported.".into(),
                );
            }
            bits = (bits << 1) | u16::from(byte == expected);
        }
    }
    let symbolic: String = (0..9)
        .map(|index| {
            if bits & (1 << (8 - index)) != 0 {
                char::from(b"rwx"[index % 3])
            } else {
                '-'
            }
        })
        .collect();
    Output::json(
        &json!({"octal":format!("{bits:03o}"),"symbolic":symbolic,"owner":&symbolic[..3],"group":&symbolic[3..6],"other":&symbolic[6..]}),
    )
}

fn commit(input: &str, params: &Parameters) -> Result<String, String> {
    if input
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
    {
        return Err("The summary must be one line without control characters.".into());
    }
    let summary = input.trim();
    if summary.is_empty() || summary.chars().count() > 240 {
        return Err("Use a summary of 1–240 characters.".into());
    }
    let raw_scope = parameter(params, "scope", "");
    if raw_scope
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
    {
        return Err("Scope must be one line without control characters.".into());
    }
    let scope = raw_scope.trim();
    if scope.len() > 80
        || !scope
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/._-".contains(&byte))
    {
        return Err("Scope accepts at most 80 ASCII letters, digits or /._-.".into());
    }
    let mut output = parameter(params, "type", "fix").to_owned();
    if !scope.is_empty() {
        push(&mut output, "(")?;
        push(&mut output, scope)?;
        push(&mut output, ")")?;
    }
    if parameter(params, "breaking", "No") == "Yes" {
        push(&mut output, "!")?;
    }
    push(&mut output, ": ")?;
    push(&mut output, summary)?;
    for key in ["body", "footer"] {
        let text = parameter(params, key, "").trim();
        if text
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
        {
            return Err("Body and footer cannot contain non-text control characters.".into());
        }
        if !text.is_empty() {
            push(&mut output, "\n\n")?;
            push(&mut output, text)?;
        }
    }
    Ok(output)
}

fn code_points(input: &str) -> Result<Vec<String>, String> {
    let mut points = Vec::new();
    for ch in input.chars() {
        if points.len() == MAX_ITEMS {
            return Err("Use at most 10,000 Unicode scalar values.".into());
        }
        points.push(format!("U+{:04X}", u32::from(ch)));
    }
    Ok(points)
}
fn from_code_points(input: &str) -> Result<String, String> {
    let mut output = String::new();
    for (index, token) in input.split_whitespace().enumerate() {
        if index == MAX_ITEMS {
            return Err("Use at most 10,000 code points.".into());
        }
        let digits = token
            .strip_prefix("U+")
            .ok_or("Each code point needs an uppercase U+ prefix.")?;
        if !(4..=6).contains(&digits.len()) || !digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("Use U+ followed by 4–6 hexadecimal digits.".into());
        }
        let value = u32::from_str_radix(digits, 16).map_err(|_| "Invalid code point.")?;
        let ch = char::from_u32(value)
            .ok_or("Surrogates and values above U+10FFFF are not Unicode scalar values.")?;
        let mut encoded = [0_u8; 4];
        push(&mut output, ch.encode_utf8(&mut encoded))?;
    }
    Ok(output)
}

fn random_index(
    bound: usize,
    entropy: &mut impl FnMut(&mut [u8]) -> Result<(), String>,
) -> Result<usize, String> {
    if bound == 1 {
        return Ok(0);
    }
    if bound == 0 {
        return Err("Cannot sample an empty set of lines.".into());
    }
    let bound = bound as u64;
    let threshold = bound.wrapping_neg() % bound;
    for _ in 0..32 {
        let mut bytes = [0_u8; 8];
        entropy(&mut bytes)?;
        let value = u64::from_le_bytes(bytes);
        if value >= threshold {
            return Ok((value % bound) as usize);
        }
    }
    Err("Random sampling failed; try again.".into())
}

fn shuffle_with(
    input: &str,
    lf: bool,
    mut entropy: impl FnMut(&mut [u8]) -> Result<(), String>,
) -> Result<String, String> {
    let mut lines = Vec::new();
    let mut endings = Vec::new();
    for segment in input.split_inclusive('\n') {
        if lines.len() == MAX_ITEMS {
            return Err("Use at most 10,000 lines.".into());
        }
        let (line, ending) = if let Some(line) = segment.strip_suffix("\r\n") {
            (line, "\r\n")
        } else if let Some(line) = segment.strip_suffix('\n') {
            (line, "\n")
        } else {
            (segment, "")
        };
        if line.contains('\r') {
            return Err("Use LF or CRLF line endings. Bare carriage returns cannot be shuffled without changing line contents.".into());
        }
        lines.push(line);
        endings.push(if lf && !ending.is_empty() {
            "\n"
        } else {
            ending
        });
    }
    // An empty final entry without a terminator disappears when parsed again.
    // Choose the last entry uniformly from nonempty entries, then shuffle the
    // remaining entries. Every representable permutation has equal probability.
    let shuffle_len = if endings.last() == Some(&"") && lines.contains(&"") {
        let eligible = lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| (!line.is_empty()).then_some(index))
            .collect::<Vec<_>>();
        let chosen = eligible[random_index(eligible.len(), &mut entropy)?];
        let last = lines.len() - 1;
        lines.swap(last, chosen);
        last
    } else {
        lines.len()
    };
    for index in (1..shuffle_len).rev() {
        lines.swap(index, random_index(index + 1, &mut entropy)?);
    }
    let mut output = String::new();
    for (line, ending) in lines.into_iter().zip(endings) {
        push(&mut output, line)?;
        push(&mut output, ending)?;
    }
    Ok(output)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    validate(id, input, params)?;
    let text = match id {
        "query-string-parser" => {
            return Output::json(&json!(parse_query(
                input,
                parameter(params, "plus", "Form space") == "Form space"
            )?));
        }
        "query-string-builder" => build_query(input, params)?,
        "url-parser" => {
            let url = http_url(input)?;
            return Output::json(
                &json!({"scheme":url.scheme(),"host":url.host_str(),"port":url.port(),"path":url.path(),"query":url.query(),"fragment":url.fragment()}),
            );
        }
        "utm-builder" | "utm-cleaner" => utm(input, params, id == "utm-builder")?,
        "semver-parser" => {
            let version = version(input)?;
            return Output::json(
                &json!({"major":version.major,"minor":version.minor,"patch":version.patch,"prerelease":version.pre.as_str(),"build":version.build.as_str()}),
            );
        }
        "semver-calculator" => calculate_version(input, params)?,
        "chmod-calculator" => return permissions(input, params),
        "conventional-commit" => commit(input, params)?,
        "code-point-converter" => {
            if parameter(params, "direction", "Text to code points") == "Text to code points" {
                code_points(input)?.join(" ")
            } else {
                from_code_points(input)?
            }
        }
        "unicode-inspector" => {
            let points = code_points(input)?;
            let mut nfc = String::new();
            for ch in input.nfc() {
                let mut encoded = [0_u8; 4];
                push(&mut nfc, ch.encode_utf8(&mut encoded))?;
            }
            return Output::json(
                &json!({"graphemes":input.graphemes(true).count(),"scalars":points.len(),"utf8_bytes":input.len(),"code_points":points,"nfc":nfc}),
            );
        }
        "shuffle-lines" => shuffle_with(
            input,
            parameter(params, "endings", "Preserve") == "LF",
            |bytes| {
                getrandom::fill(bytes)
                    .map_err(|_| "Operating-system random generation failed.".into())
            },
        )?,
        _ => return Err("Unknown developer tool.".into()),
    };
    if text.len() > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit.".into());
    }
    Ok(Output::text(text))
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
    fn result(id: &str, input: &str, values: &[(&str, &str)]) -> String {
        run(id, input, &params(values)).expect("valid fixture").text
    }

    #[test]
    fn shared_fixture_catalogue_covers_every_new_tool() {
        let catalogue: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-developer.json"
        ))
        .expect("catalogue JSON");
        let cases = catalogue["cases"].as_array().expect("cases");
        let mut ids = std::collections::BTreeSet::new();
        for case in cases {
            let id = case["id"].as_str().expect("case ID");
            assert!(ids.insert(id), "duplicate fixture {id}");
            let options: Parameters =
                serde_json::from_value(case["options"].clone()).expect("string options");
            let output =
                crate::run(id, case["input"].as_str().expect("input"), &options).expect(id);
            match case["expected"]["type"].as_str().expect("expectation type") {
                "exact" => {
                    assert_eq!(output.extension, "txt");
                    assert_eq!(
                        output.text,
                        case["expected"]["text"].as_str().expect("text"),
                        "{id}"
                    );
                }
                "json" => {
                    assert_eq!(output.extension, "json");
                    let actual: serde_json::Value =
                        serde_json::from_str(&output.text).expect("output JSON");
                    assert_eq!(actual, case["expected"]["value"], "{id}");
                }
                "one_of" => {
                    assert_eq!(output.extension, "txt");
                    assert!(
                        case["expected"]["values"]
                            .as_array()
                            .expect("alternatives")
                            .iter()
                            .any(|value| value.as_str() == Some(output.text.as_str())),
                        "{id}"
                    );
                }
                _ => panic!("unknown fixture expectation"),
            }
        }
        assert_eq!(ids, TOOLS.iter().map(|tool| tool.id).collect());
    }

    #[test]
    fn query_pairs_are_lossless_and_strict() {
        let expected: Vec<[String; 2]> = [["a", "1"], ["a", "2"], ["empty", ""], ["flag", ""]]
            .into_iter()
            .map(|pair| pair.map(str::to_owned))
            .collect();
        assert_eq!(
            parse_query("a=1&a=2&empty=&flag", true).expect("query"),
            expected
        );
        assert_eq!(
            parse_query("x=a+b%2Bc", false).expect("literal plus")[0][1],
            "a+b+c"
        );
        for invalid in ["x=%", "x=%0G", "x=%FF", "x=%C0%AF", "x=%ED%A0%80"] {
            assert!(parse_query(invalid, true).is_err());
        }
        assert_eq!(
            result(
                "query-string-builder",
                r#"[["x","a b+c&é"]]"#,
                &[("space", "Percent-20"), ("prefix", "?")]
            ),
            "?x=a%20b%2Bc%26%C3%A9"
        );
        for invalid in [
            r#"{"a":"b"}"#,
            r#"[["a",1]]"#,
            r#"[["a","b","c"]]"#,
            r#"[["a",{"$serde_json::private::Number":"1"}]]"#,
        ] {
            assert!(run("query-string-builder", invalid, &Parameters::new()).is_err());
        }
    }

    #[test]
    fn url_validation_and_utm_preserve_unrelated_raw_components() {
        for invalid in [
            "https:example.com",
            "file:///tmp/a",
            "https://user:pass@example.com",
            "https://@example.com",
            "https://example.com/a b",
            "https://example.com/\\x",
            "https://example.com/%FF",
            "https://example.com/%",
        ] {
            assert!(http_url(invalid).is_err(), "accepted invalid fixture");
        }
        let raw = "https://EXAMPLE.com:443/?x=a%20b&&%75tm_source=email&x=2#%61";
        assert_eq!(
            result("utm-cleaner", raw, &[]),
            "https://EXAMPLE.com:443/?x=a%20b&&x=2#%61"
        );
        assert_eq!(
            result(
                "utm-cleaner",
                "https://example.com/?UTM_SOURCE=x&keep=1",
                &[("case", "Ignore case")]
            ),
            "https://example.com/?keep=1"
        );
        assert_eq!(
            result("utm-cleaner", "https://example.com/?x=%2b#x", &[]),
            "https://example.com/?x=%2b#x"
        );
        let options = params(&[
            ("source", "new"),
            ("medium", "email"),
            ("campaign", "sale"),
            ("existing", "Error"),
        ]);
        assert!(
            run(
                "utm-builder",
                "https://example.com/?utm_source=old",
                &options
            )
            .is_err()
        );
        assert!(run("utm-builder", "https://example.com", &Parameters::new()).is_err());
        assert_eq!(
            result(
                "utm-builder",
                "https://example.com/?&keep=1",
                &[("source", "s"), ("medium", "m"), ("campaign", "c")]
            ),
            "https://example.com/?&keep=1&utm_source=s&utm_medium=m&utm_campaign=c"
        );
        let normalized: serde_json::Value =
            serde_json::from_str(&result("url-parser", "https://EXAMPLE.com:443/a/../b", &[]))
                .expect("URL details");
        assert_eq!(normalized["host"], "example.com");
        assert_eq!(normalized["path"], "/b");
        assert!(normalized["port"].is_null());
    }

    #[test]
    fn semver_precedence_metadata_and_overflow() {
        assert_eq!(
            result(
                "semver-calculator",
                "1.2.3+one",
                &[("operation", "Compare precedence"), ("other", "1.2.3+two")]
            ),
            "equal"
        );
        assert_eq!(
            result(
                "semver-calculator",
                "1.2.3-beta.2",
                &[
                    ("operation", "Compare precedence"),
                    ("other", "1.2.3-beta.11")
                ]
            ),
            "less"
        );
        assert_eq!(
            result(
                "semver-calculator",
                "1.2.3-beta+build",
                &[("operation", "Bump minor")]
            ),
            "1.3.0"
        );
        assert!(
            run(
                "semver-calculator",
                "1.2.18446744073709551615",
                &Parameters::new()
            )
            .is_err()
        );
        for invalid in ["v1.2.3", "1.02.3", "1.2", " 1.2.3"] {
            assert!(version(invalid).is_err());
        }
    }

    #[test]
    fn permissions_and_commit_are_text_only_and_reject_ambiguous_input() {
        let symbolic: serde_json::Value = serde_json::from_str(&result(
            "chmod-calculator",
            "rw-r-----",
            &[("format", "Symbolic")],
        ))
        .expect("permissions");
        assert_eq!(symbolic["octal"], "640");
        for invalid in ["4755", "999", "-1"] {
            assert!(run("chmod-calculator", invalid, &Parameters::new()).is_err());
        }
        assert!(
            run(
                "chmod-calculator",
                "rwsr-xr-x",
                &params(&[("format", "Symbolic")])
            )
            .is_err()
        );
        assert_eq!(
            result(
                "conventional-commit",
                " change API ",
                &[
                    ("type", "feat"),
                    ("scope", "core"),
                    ("breaking", "Yes"),
                    ("body", "Details"),
                    ("footer", "Refs: #1")
                ]
            ),
            "feat(core)!: change API\n\nDetails\n\nRefs: #1"
        );
        for invalid in ["title\nbody", "title\u{2028}body", "title\0"] {
            assert!(run("conventional-commit", invalid, &Parameters::new()).is_err());
        }
        assert!(
            run(
                "conventional-commit",
                "summary",
                &params(&[("scope", "\ncore")])
            )
            .is_err()
        );
        assert!(
            run(
                "conventional-commit",
                "summary",
                &params(&[("scope", "a)\nfix")])
            )
            .is_err()
        );
    }

    #[test]
    fn unicode_scalar_conversion_rejects_surrogates_and_keeps_graphemes() {
        assert_eq!(
            result(
                "code-point-converter",
                "U+0041 U+1F30D",
                &[("direction", "Code points to text")]
            ),
            "A🌍"
        );
        for invalid in ["U+D800", "U+110000", "U+12", "U+ZZZZ", "0x0041"] {
            assert!(from_code_points(invalid).is_err());
        }
        let value: serde_json::Value =
            serde_json::from_str(&result("unicode-inspector", "👨‍👩‍👦", &[])).expect("inspection");
        assert_eq!(value["graphemes"], 1);
        assert_eq!(value["scalars"], 5);
    }

    #[test]
    fn shuffle_is_unbiased_bounded_and_preserves_separator_positions() {
        let result = shuffle_with("a\r\nb\nc", false, |bytes| {
            bytes.fill(255);
            Ok(())
        })
        .expect("shuffle");
        assert_eq!(result, "c\r\nb\na");
        assert_eq!(
            shuffle_with("a\r\nb\nc", true, |bytes| {
                bytes.fill(255);
                Ok(())
            })
            .expect("LF shuffle"),
            "c\nb\na"
        );
        assert!(shuffle_with("a\nb", false, |_| Err("synthetic failure".into())).is_err());
        assert!(
            shuffle_with("a\nb\nc", false, |bytes| {
                bytes.fill(0);
                Ok(())
            })
            .is_err()
        );
        assert_eq!(
            shuffle_with("\n", false, |_| Err("no entropy needed".into())).expect("one line"),
            "\n"
        );
    }

    #[test]
    fn shuffle_retains_blank_lines_without_inventing_a_final_terminator() {
        for input in ["\na", "\r\na", "\n\na", "\r\n\r\na"] {
            let output = shuffle_with(input, false, |bytes| {
                bytes.fill(0);
                Ok(())
            })
            .expect("blank lines remain representable");
            assert!(!output.ends_with('\n'));
            let mut before = input.lines().collect::<Vec<_>>();
            let mut after = output.lines().collect::<Vec<_>>();
            before.sort();
            after.sort();
            assert_eq!(before, after);
        }
        for input in ["", "\n", "\r\n", "\n\n"] {
            assert_eq!(
                shuffle_with(input, false, |bytes| {
                    bytes.fill(0);
                    Ok(())
                })
                .expect("empty or terminated blank lines"),
                input
            );
        }
        // Each of the four valid labelled permutations is selected once by
        // the two independent binary choices; the empty entry is never last.
        let mut outcomes = std::collections::BTreeSet::new();
        for last in 0_u64..2 {
            for first in 0_u64..2 {
                let mut choices = [last, first].into_iter();
                outcomes.insert(
                    shuffle_with("\na\nb", false, |bytes| {
                        bytes.copy_from_slice(&choices.next().expect("two choices").to_le_bytes());
                        Ok(())
                    })
                    .expect("uniform valid permutation"),
                );
                assert!(choices.next().is_none());
            }
        }
        assert_eq!(outcomes.len(), 4);
        for output in outcomes {
            assert!(!output.ends_with('\n'));
            let mut lines = output.lines().collect::<Vec<_>>();
            lines.sort();
            assert_eq!(lines, ["", "a", "b"]);
        }
        for input in ["a\n\r", "a\rb\n", "a\r\r\nb", "\r"] {
            for normalize_lf in [false, true] {
                let error = shuffle_with(input, normalize_lf, |_| {
                    panic!("ambiguous carriage return must fail before entropy")
                })
                .expect_err("bare carriage return is ambiguous");
                assert!(error.contains("Bare carriage returns"));
            }
        }
    }

    #[test]
    fn limits_apply_before_large_expansion_or_item_collection() {
        assert!(
            run(
                "query-string-parser",
                &"x=1&".repeat(MAX_ITEMS + 1),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "query-string-builder",
                &format!(
                    "[{}]",
                    std::iter::repeat_n(r#"["x","y"]"#, MAX_ITEMS + 1)
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "unicode-inspector",
                &"a".repeat(MAX_ITEMS + 1),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "shuffle-lines",
                &"x\n".repeat(MAX_ITEMS + 1),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "semver-parser",
                &"x".repeat(MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(run("semver-parser", "1.2.3", &params(&[("unexpected", "x")])).is_err());
    }
}
