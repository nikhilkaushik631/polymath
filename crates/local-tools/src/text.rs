use crate::{Field, FieldKind, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter};
use base64::Engine;
use regex::{Regex, RegexBuilder};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use unicode_segmentation::UnicodeSegmentation;

const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Text",
        description,
        input_label: "Input",
        input_hint: "Type or paste text to process",
        fields,
    }
}

const CASES: &[&str] = &[
    "lowercase",
    "UPPERCASE",
    "Title Case",
    "Sentence case",
    "camelCase",
    "PascalCase",
    "snake_case",
    "kebab-case",
    "CONSTANT_CASE",
    "dot.case",
    "path/case",
];
const CASE_FIELDS: &[Field] = &[Field {
    key: "case",
    label: "Letter case",
    default: "lowercase",
    kind: FieldKind::Choice(CASES),
}];
const SORT_FIELDS: &[Field] = &[
    Field {
        key: "order",
        label: "Order",
        default: "Ascending",
        kind: FieldKind::Choice(&["Ascending", "Descending"]),
    },
    Field {
        key: "case",
        label: "Comparison",
        default: "Case-sensitive",
        kind: FieldKind::Choice(&["Case-sensitive", "Ignore case"]),
    },
];
const DEDUP_FIELDS: &[Field] = &[Field {
    key: "case",
    label: "Comparison",
    default: "Case-sensitive",
    kind: FieldKind::Choice(&["Case-sensitive", "Ignore case"]),
}];
const READING_FIELDS: &[Field] = &[Field {
    key: "wpm",
    label: "Words per minute",
    default: "200",
    kind: FieldKind::Number,
}];
const NUMBER_FIELDS: &[Field] = &[
    Field {
        key: "start",
        label: "Starting number",
        default: "1",
        kind: FieldKind::Number,
    },
    Field {
        key: "separator",
        label: "Separator",
        default: ". ",
        kind: FieldKind::Text,
    },
];
const FIND_FIELDS: &[Field] = &[
    Field {
        key: "find",
        label: "Find literal text",
        default: "",
        kind: FieldKind::Text,
    },
    Field {
        key: "replacement",
        label: "Replace with",
        default: "",
        kind: FieldKind::Multiline,
    },
    Field {
        key: "scope",
        label: "Occurrences",
        default: "All",
        kind: FieldKind::Choice(&["All", "First"]),
    },
];
const REGEX_FIELDS: &[Field] = &[
    Field {
        key: "pattern",
        label: "Pattern",
        default: r"\w+",
        kind: FieldKind::Text,
    },
    Field {
        key: "case",
        label: "Comparison",
        default: "Case-sensitive",
        kind: FieldKind::Choice(&["Case-sensitive", "Ignore case"]),
    },
];
const PHRASE_FIELDS: &[Field] = &[Field {
    key: "words",
    label: "Words per phrase",
    default: "2",
    kind: FieldKind::Number,
}];
const DIFF_FIELDS: &[Field] = &[Field {
    key: "other",
    label: "Compare with",
    default: "",
    kind: FieldKind::Multiline,
}];
const URL_DECODE_FIELDS: &[Field] = &[Field {
    key: "plus",
    label: "Plus sign handling",
    default: "Keep literal +",
    kind: FieldKind::Choice(&["Keep literal +", "+ means space"]),
}];
const BASE64_FIELDS: &[Field] = &[Field {
    key: "alphabet",
    label: "Alphabet",
    default: "Standard",
    kind: FieldKind::Choice(&["Standard", "URL-safe"]),
}];
const BASE32_FIELDS: &[Field] = &[Field {
    key: "direction",
    label: "Operation",
    default: "Encode",
    kind: FieldKind::Choice(&["Encode", "Decode"]),
}];
const LOREM_FIELDS: &[Field] = &[Field {
    key: "paragraphs",
    label: "Paragraphs",
    default: "3",
    kind: FieldKind::Number,
}];

pub static TOOLS: &[Tool] = &[
    tool(
        "lowercase",
        "Lowercase",
        "Convert letters to Unicode lowercase, preserving punctuation and spacing.",
        &[],
    ),
    tool(
        "uppercase",
        "Uppercase",
        "Convert letters to Unicode uppercase, preserving punctuation and spacing.",
        &[],
    ),
    tool(
        "title-case",
        "Title Case",
        "Capitalize each Unicode word. This is mechanical casing, not an editorial title style.",
        &[],
    ),
    tool(
        "sentence-case",
        "Sentence Case",
        "Capitalize the start and text after . ! ?; lowercase other letters. Abbreviations need review.",
        &[],
    ),
    tool(
        "camel-case",
        "camelCase",
        "Join words with a lowercase first word and capitalized following words.",
        &[],
    ),
    tool(
        "pascal-case",
        "PascalCase",
        "Join words with capitalized initials; recognize existing case boundaries.",
        &[],
    ),
    tool(
        "snake-case",
        "snake_case",
        "Join Unicode words with underscores in lowercase.",
        &[],
    ),
    tool(
        "kebab-case",
        "kebab-case",
        "Join Unicode words with hyphens in lowercase.",
        &[],
    ),
    tool(
        "constant-case",
        "CONSTANT_CASE",
        "Join Unicode words with underscores in uppercase.",
        &[],
    ),
    tool(
        "dot-case",
        "dot.case",
        "Join Unicode words with periods in lowercase.",
        &[],
    ),
    tool(
        "path-case",
        "path/case",
        "Join words with slashes. Produces text only; does not create paths.",
        &[],
    ),
    tool(
        "slug-generator",
        "Slug Generator",
        "Create a lowercase Unicode slug with hyphens; no transliteration.",
        &[],
    ),
    tool(
        "case-converter",
        "Case Converter",
        "Choose a text or identifier casing convention.",
        CASE_FIELDS,
    ),
    tool(
        "word-counter",
        "Word Counter",
        "Count Unicode word segments containing letters or numbers.",
        &[],
    ),
    tool(
        "character-counter",
        "Character Counter",
        "Count visible grapheme clusters, Unicode scalar values and UTF-8 bytes.",
        &[],
    ),
    tool(
        "line-counter",
        "Line Counter",
        "Count logical lines; a final line break does not add an empty line.",
        &[],
    ),
    tool(
        "paragraph-counter",
        "Paragraph Counter",
        "Count nonempty text blocks separated by blank lines.",
        &[],
    ),
    tool(
        "sentence-counter",
        "Sentence Counter",
        "Estimate sentences separated by . ! ?; abbreviations may affect the count.",
        &[],
    ),
    tool(
        "reading-time",
        "Reading Time",
        "Estimate reading duration from Unicode word count and your reading pace.",
        READING_FIELDS,
    ),
    tool(
        "text-analyzer",
        "Text Analyzer",
        "Inspect words, graphemes, scalar values, bytes, logical lines and paragraphs.",
        &[],
    ),
    tool(
        "remove-duplicate-lines",
        "Remove Duplicate Lines",
        "Keep the first occurrence of each line in its original order.",
        DEDUP_FIELDS,
    ),
    tool(
        "remove-empty-lines",
        "Remove Empty Lines",
        "Remove lines that are empty or contain only whitespace.",
        &[],
    ),
    tool(
        "remove-extra-spaces",
        "Remove Extra Spaces",
        "Collapse horizontal whitespace within each line; keep line breaks.",
        &[],
    ),
    tool(
        "reverse-lines",
        "Reverse Lines",
        "Reverse line order without reversing the text within each line.",
        &[],
    ),
    tool(
        "sort-lines",
        "Sort Lines",
        "Sort lines by Unicode scalar order; optionally ignore case.",
        SORT_FIELDS,
    ),
    tool(
        "trim-whitespace",
        "Trim Whitespace",
        "Trim leading and trailing whitespace from every line.",
        &[],
    ),
    tool(
        "line-numbers",
        "Line Numbers",
        "Prefix each logical line with a number and your chosen separator.",
        NUMBER_FIELDS,
    ),
    tool(
        "whitespace-visualizer",
        "Whitespace Visualizer",
        "Show spaces as ·, tabs as → and line breaks as ↵.",
        &[],
    ),
    tool(
        "smart-quotes",
        "Straighten Quotes",
        "Replace typographic single and double quotes with straight quotes.",
        &[],
    ),
    tool(
        "text-cleaner",
        "Text Cleaner",
        "Straighten quotes, normalize line endings and horizontal spacing, and trim the result.",
        &[],
    ),
    tool(
        "find-replace",
        "Find & Replace",
        "Replace literal, case-sensitive text. The replacement is never interpreted as a pattern.",
        FIND_FIELDS,
    ),
    tool(
        "duplicate-word-finder",
        "Duplicate Word Finder",
        "List repeated words and their frequencies, ignoring case.",
        &[],
    ),
    tool(
        "repeated-phrase-finder",
        "Repeated Phrase Finder",
        "Find repeated consecutive word groups, ignoring case and punctuation.",
        PHRASE_FIELDS,
    ),
    tool(
        "extract-emails",
        "Extract Email Addresses",
        "Find common email-shaped tokens. Does not validate deliverability or every RFC address form.",
        &[],
    ),
    tool(
        "extract-urls",
        "Extract Web URLs",
        "Extract http:// and https:// tokens; does not request or validate destinations.",
        &[],
    ),
    tool(
        "extract-phone-numbers",
        "Extract Phone Numbers",
        "Find phone-shaped sequences with 7–15 digits. Review matches for dates or other numbers.",
        &[],
    ),
    tool(
        "extract-numbers",
        "Extract Numbers",
        "Extract signed decimal/scientific numbers using a period as the decimal separator.",
        &[],
    ),
    tool(
        "extract-mentions",
        "Extract Mentions",
        "Find @handles containing Unicode letters, numbers and underscores.",
        &[],
    ),
    tool(
        "extract-hashtags",
        "Extract Hashtags",
        "Find #tags containing Unicode letters, numbers and underscores.",
        &[],
    ),
    tool(
        "regex-escape",
        "Escape Regex Text",
        "Escape metacharacters so text can be used literally in a regular expression.",
        &[],
    ),
    tool(
        "regex-tester",
        "Regex Tester",
        "Find bounded Rust-regex matches with byte offsets. Backreferences and look-around are unsupported.",
        REGEX_FIELDS,
    ),
    tool(
        "regex-match-extractor",
        "Extract Regex Matches",
        "Return one complete match per line using Rust regex syntax.",
        REGEX_FIELDS,
    ),
    tool(
        "regex-splitter",
        "Split by Regex",
        "Split text at regular-expression matches and return the parts as JSON.",
        REGEX_FIELDS,
    ),
    tool(
        "base64",
        "Base64 Encoder",
        "Encode UTF-8 text as standard or URL-safe Base64 with padding.",
        BASE64_FIELDS,
    ),
    tool(
        "base64-decode",
        "Base64 Decoder",
        "Decode Base64 into UTF-8 text; accepts whitespace and optional padding.",
        BASE64_FIELDS,
    ),
    tool(
        "hex-encoder",
        "Hex Encoder",
        "Encode UTF-8 bytes as lowercase hexadecimal.",
        &[],
    ),
    tool(
        "hex-decoder",
        "Hex Decoder",
        "Decode paired hexadecimal bytes into UTF-8 text; whitespace is ignored.",
        &[],
    ),
    tool(
        "url-encoder",
        "URL Component Encoder",
        "Percent-encode UTF-8 text as one URL component, preserving only unreserved characters.",
        &[],
    ),
    tool(
        "url-decoder",
        "URL Decoder",
        "Decode percent escapes into UTF-8 text; choose whether + represents a space.",
        URL_DECODE_FIELDS,
    ),
    tool(
        "html-entities",
        "HTML Encoder",
        "Escape &, <, >, single quotes and double quotes for HTML text.",
        &[],
    ),
    tool(
        "html-decode",
        "HTML Decoder",
        "Decode numeric character references and amp, lt, gt, quot, apos and nbsp; leave other names unchanged.",
        &[],
    ),
    tool(
        "base32-encoder",
        "Base32 Encode / Decode",
        "Encode UTF-8 text or strictly decode RFC 4648 Base32. Decoded output must be UTF-8.",
        BASE32_FIELDS,
    ),
    tool(
        "text-diff",
        "Text Diff",
        "Compare lines with a shortest insertion/deletion sequence. Limited to one million comparison cells.",
        DIFF_FIELDS,
    ),
    Tool {
        input_label: "",
        ..tool(
            "lorem-ipsum",
            "Lorem Ipsum",
            "Generate a chosen number of plain-text sample paragraphs.",
            LOREM_FIELDS,
        )
    },
    tool(
        "bold-text-generator",
        "Bold Unicode Text",
        "Map Latin letters and digits to mathematical bold characters. Other characters remain unchanged.",
        &[],
    ),
    tool(
        "italic-text-generator",
        "Italic Unicode Text",
        "Map Latin letters to mathematical italic characters. Other characters remain unchanged.",
        &[],
    ),
    tool(
        "bubble-text",
        "Circled Text",
        "Map Latin letters and digits to circled characters. Other characters remain unchanged.",
        &[],
    ),
    tool(
        "strikethrough-text",
        "Strikethrough Text",
        "Add a combining strike to each visible grapheme. Display depends on the destination font.",
        &[],
    ),
];

fn bounded(text: String) -> Result<Output, String> {
    if text.len() > MAX_OUTPUT_BYTES {
        Err("Result exceeds the 4 MiB limit. Use a smaller input.".into())
    } else {
        Ok(Output::text(text))
    }
}

fn push(out: &mut String, value: &str) -> Result<(), String> {
    if out
        .len()
        .checked_add(value.len())
        .is_none_or(|size| size > MAX_OUTPUT_BYTES)
    {
        return Err("Result exceeds the 4 MiB limit. Use a smaller input.".into());
    }
    out.push_str(value);
    Ok(())
}

fn integer(
    params: &Parameters,
    key: &str,
    default: &str,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    let value = parameter(params, key, default)
        .parse::<usize>()
        .map_err(|_| format!("{key} must be a whole number from {min} to {max}."))?;
    if !(min..=max).contains(&value) {
        return Err(format!("{key} must be between {min} and {max}."));
    }
    Ok(value)
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

// Split identifiers at lower→upper and acronym→word boundaries, while retaining
// combining marks in their graphemes and using Unicode word segmentation.
fn identifier_words(input: &str) -> Vec<String> {
    let mut separated = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        let previous = i.checked_sub(1).and_then(|j| chars.get(j)).copied();
        let next = chars.get(i + 1).copied();
        if ch == '_'
            || ch == '-'
            || ch == '.'
            || ch == '/'
            || !ch.is_alphanumeric() && !is_combining(ch)
        {
            separated.push(' ');
        } else {
            if ch.is_uppercase() && previous.is_some_and(|p| p.is_lowercase() || p.is_numeric())
                || ch.is_uppercase()
                    && previous.is_some_and(char::is_uppercase)
                    && next.is_some_and(char::is_lowercase)
            {
                separated.push(' ');
            }
            separated.push(ch);
        }
    }
    separated.unicode_words().map(str::to_owned).collect()
}

fn is_combining(ch: char) -> bool {
    // Determine joining behavior from the Unicode grapheme tables rather than
    // assuming combining marks only occur in the Latin combining block.
    let probe = format!("a{ch}");
    probe.graphemes(true).count() == 1
}

fn sentence_case(input: &str) -> String {
    let mut start = true;
    let mut result = String::new();
    for ch in input.chars() {
        if ch.is_alphabetic() {
            if start {
                result.extend(ch.to_uppercase());
            } else {
                result.extend(ch.to_lowercase());
            }
            start = false;
        } else {
            result.push(ch);
            if matches!(ch, '.' | '!' | '?') {
                start = true;
            }
        }
    }
    result
}

fn change_case(input: &str, id: &str) -> String {
    match id {
        "lowercase" => input.to_lowercase(),
        "uppercase" => input.to_uppercase(),
        "title-case" => input
            .split_word_bounds()
            .map(|part| {
                if part.chars().any(char::is_alphanumeric) {
                    capitalize(part)
                } else {
                    part.to_owned()
                }
            })
            .collect(),
        "sentence-case" => sentence_case(input),
        _ => {
            let words = identifier_words(input);
            match id {
                "camel-case" => words
                    .iter()
                    .enumerate()
                    .map(|(i, word)| {
                        if i == 0 {
                            word.to_lowercase()
                        } else {
                            capitalize(word)
                        }
                    })
                    .collect(),
                "pascal-case" => words.iter().map(|word| capitalize(word)).collect(),
                "constant-case" => words.join("_").to_uppercase(),
                "snake-case" => words.join("_").to_lowercase(),
                "dot-case" => words.join(".").to_lowercase(),
                "path-case" => words.join("/").to_lowercase(),
                _ => words.join("-").to_lowercase(),
            }
        }
    }
}

fn paragraphs(input: &str) -> usize {
    let mut count = 0;
    let mut in_paragraph = false;
    for line in input.lines() {
        if line.trim().is_empty() {
            in_paragraph = false;
        } else if !in_paragraph {
            count += 1;
            in_paragraph = true;
        }
    }
    count
}

fn sentences(input: &str) -> usize {
    input
        .split(['.', '!', '?'])
        .filter(|s| s.chars().any(char::is_alphanumeric))
        .count()
}

fn straight_quotes(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            '‘' | '’' | '‚' | '‛' => '\'',
            '“' | '”' | '„' | '‟' => '"',
            _ => ch,
        })
        .collect()
}

fn line_transform(input: &str, id: &str, params: &Parameters) -> Result<String, String> {
    let mut lines: Vec<String> = input.lines().map(str::to_owned).collect();
    let ending = input.ends_with('\n');
    match id {
        "remove-duplicate-lines" => {
            let mut seen = BTreeSet::new();
            let insensitive = parameter(params, "case", "Case-sensitive") == "Ignore case";
            lines.retain(|line| {
                seen.insert(if insensitive {
                    line.to_lowercase()
                } else {
                    line.clone()
                })
            });
        }
        "remove-empty-lines" => lines.retain(|line| !line.trim().is_empty()),
        "remove-extra-spaces" => {
            for line in &mut lines {
                *line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            }
        }
        "trim-whitespace" => {
            for line in &mut lines {
                *line = line.trim().to_owned();
            }
        }
        "reverse-lines" => lines.reverse(),
        "sort-lines" => {
            if parameter(params, "case", "Case-sensitive") == "Ignore case" {
                lines.sort_by_cached_key(|line| line.to_lowercase());
            } else {
                lines.sort();
            }
            if parameter(params, "order", "Ascending") == "Descending" {
                lines.reverse();
            }
        }
        "line-numbers" => {
            let start = integer(params, "start", "1", 0, 1_000_000_000)?;
            let separator = parameter(params, "separator", ". ");
            let mut out = String::new();
            for (i, line) in lines.iter().enumerate() {
                if i > 0 {
                    push(&mut out, "\n")?;
                }
                push(&mut out, &(start + i).to_string())?;
                push(&mut out, separator)?;
                push(&mut out, line)?;
            }
            if ending && !lines.is_empty() {
                push(&mut out, "\n")?;
            }
            return Ok(out);
        }
        _ => return Err("Unknown line operation.".into()),
    }
    let mut out = lines.join("\n");
    if ending && !lines.is_empty() {
        out.push('\n');
    }
    Ok(out)
}

fn regex(pattern: &str, ignore_case: bool) -> Result<Regex, String> {
    if pattern.len() > 8192 {
        return Err("Use a regular expression of at most 8 KiB.".into());
    }
    RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .size_limit(2 * 1024 * 1024)
        .dfa_size_limit(2 * 1024 * 1024)
        .build()
        .map_err(|err| format!("Invalid or too complex regular expression: {err}"))
}

fn regex_tool(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let re = regex(
        parameter(params, "pattern", r"\w+"),
        parameter(params, "case", "Case-sensitive") == "Ignore case",
    )?;
    // Each search may scan the remaining input. The match limit bounds iterator
    // work and JSON overhead even for patterns matching empty strings.
    const LIMIT: usize = 10_000;
    if id == "regex-splitter" {
        let mut parts = Vec::new();
        for part in re.split(input) {
            if parts.len() == LIMIT {
                return Err(
                    "More than 10,000 parts. Use a smaller input or a more specific pattern."
                        .into(),
                );
            }
            parts.push(part);
        }
        return Output::json(&serde_json::json!(parts));
    }
    let mut matches = Vec::new();
    for found in re.find_iter(input) {
        if matches.len() == LIMIT {
            return Err(
                "More than 10,000 matches. Use a smaller input or a more specific pattern.".into(),
            );
        }
        matches.push(found);
    }
    if id == "regex-tester" {
        Output::json(&serde_json::json!({
            "count": matches.len(),
            "offset_unit": "UTF-8 bytes",
            "matches": matches.iter().map(|m| serde_json::json!({"start":m.start(),"end":m.end(),"text":m.as_str()})).collect::<Vec<_>>()
        }))
    } else {
        bounded(
            matches
                .iter()
                .map(|m| m.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}

fn extract(id: &str, input: &str) -> Result<String, String> {
    let pattern = match id {
        "extract-emails" => {
            r"[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)+"
        }
        "extract-urls" => r#"https?://[^\s<>"']+"#,
        "extract-phone-numbers" => r"\+?[0-9][0-9 ()-]{5,}[0-9]",
        "extract-numbers" => r"[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?",
        "extract-mentions" => r"@[\p{L}\p{N}_]+",
        "extract-hashtags" => r"#[\p{L}\p{N}_]+",
        _ => return Err("Unknown extraction operation.".into()),
    };
    let re = regex(pattern, id == "extract-urls")?;
    let mut out = String::new();
    for m in re.find_iter(input).take(10_001) {
        if matches!(id, "extract-mentions" | "extract-hashtags")
            && input[..m.start()]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '.'))
        {
            continue;
        }
        let value = if id == "extract-urls" {
            trim_url_punctuation(m.as_str())
        } else {
            m.as_str()
        };
        if id == "extract-phone-numbers"
            && !(7..=15).contains(&value.chars().filter(|ch| ch.is_ascii_digit()).count())
        {
            continue;
        }
        if !out.is_empty() {
            push(&mut out, "\n")?;
        }
        push(&mut out, value)?;
    }
    // Never silently truncate the requested output.
    if re.find_iter(input).nth(10_000).is_some() {
        return Err("More than 10,000 candidate matches. Use a smaller input.".into());
    }
    Ok(out)
}

fn trim_url_punctuation(input: &str) -> &str {
    let mut value = input.trim_end_matches(['.', ',', ';', '!', '?']);
    let mut parentheses = 0isize;
    let mut brackets = 0isize;
    for ch in value.chars() {
        match ch {
            '(' => parentheses += 1,
            ')' => parentheses -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            _ => {}
        }
    }
    loop {
        match value.chars().next_back() {
            Some(')') if parentheses < 0 => parentheses += 1,
            Some(']') if brackets < 0 => brackets += 1,
            _ => return value,
        }
        value = value[..value.len() - 1].trim_end_matches(['.', ',', ';', '!', '?']);
    }
}

fn percent_decode(input: &str, plus_space: bool) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let pair = bytes
                .get(index + 1..index + 3)
                .ok_or_else(|| "Incomplete percent escape.".to_owned())?;
            let high = (pair[0] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid percent escape.".to_owned())?;
            let low = (pair[1] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid percent escape.".to_owned())?;
            result.push((high * 16 + low) as u8);
            index += 3;
        } else {
            result.push(if plus_space && bytes[index] == b'+' {
                b' '
            } else {
                bytes[index]
            });
            index += 1;
        }
    }
    String::from_utf8(result).map_err(|_| "Decoded bytes are not valid UTF-8 text.".into())
}

fn html_decode(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('&') {
        result.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.bytes().take(33).position(|byte| byte == b';');
        let decoded = end.and_then(|end| {
            let entity = &rest[1..end];
            match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => {
                    let number = if let Some(hex) = entity
                        .strip_prefix("#x")
                        .or_else(|| entity.strip_prefix("#X"))
                    {
                        u32::from_str_radix(hex, 16).ok()
                    } else if let Some(decimal) = entity.strip_prefix('#') {
                        decimal.parse().ok()
                    } else {
                        None
                    };
                    number.and_then(char::from_u32).filter(|ch| *ch != '\0')
                }
            }
        });
        if let (Some(end), Some(ch)) = (end, decoded) {
            result.push(ch);
            rest = &rest[end + 1..];
        } else {
            result.push('&');
            rest = &rest[1..];
        }
    }
    result.push_str(rest);
    result
}

fn base32(input: &str, decode: bool) -> Result<String, String> {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    if !decode {
        let mut out = String::new();
        let mut buffer = 0u16;
        let mut bits = 0;
        for byte in input.bytes() {
            buffer = (buffer << 8) | byte as u16;
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
            }
            buffer &= (1u16 << bits) - 1;
        }
        if bits > 0 {
            out.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
        }
        while !out.len().is_multiple_of(8) {
            out.push('=');
        }
        return Ok(out);
    }
    let compact: String = input
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    let unpadded = compact.trim_end_matches('=');
    let length = unpadded.len();
    if unpadded.contains('=') || !matches!(length % 8, 0 | 2 | 4 | 5 | 7) {
        return Err("Invalid Base32 length or padding.".into());
    }
    let padded_len = length.div_ceil(8) * 8;
    if compact.len() != length && compact.len() != padded_len {
        return Err("Invalid Base32 padding.".into());
    }
    let mut buffer = 0u16;
    let mut bits = 0;
    let mut out = Vec::with_capacity(length * 5 / 8);
    for byte in unpadded.bytes() {
        let value = match byte.to_ascii_uppercase() {
            b'A'..=b'Z' => byte.to_ascii_uppercase() - b'A',
            b'2'..=b'7' => byte - b'2' + 26,
            _ => return Err("Base32 accepts A–Z and 2–7 only.".into()),
        };
        buffer = (buffer << 5) | value as u16;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
        buffer &= (1u16 << bits) - 1;
    }
    if buffer != 0 {
        return Err("Base32 has nonzero trailing padding bits.".into());
    }
    String::from_utf8(out).map_err(|_| "Decoded bytes are not valid UTF-8 text.".into())
}

fn diff(input: &str, other: &str) -> Result<String, String> {
    // split_inclusive retains terminators, so a missing final newline is a real
    // change instead of silently comparing equal.
    let a: Vec<&str> = input.split_inclusive('\n').collect();
    let b: Vec<&str> = other.split_inclusive('\n').collect();
    let cells = (a.len() + 1)
        .checked_mul(b.len() + 1)
        .ok_or_else(|| "Comparison is too large.".to_owned())?;
    if cells > 1_000_000 {
        return Err("Comparison exceeds one million line pairs. Compare smaller sections.".into());
    }
    let width = b.len() + 1;
    let mut lengths = vec![0u32; cells];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lengths[i * width + j] = if a[i] == b[j] {
                lengths[(i + 1) * width + j + 1] + 1
            } else {
                lengths[(i + 1) * width + j].max(lengths[i * width + j + 1])
            };
        }
    }
    let mut out = String::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        let (prefix, line) = if i < a.len() && j < b.len() && a[i] == b[j] {
            let line = a[i];
            i += 1;
            j += 1;
            ("  ", line)
        } else if j < b.len()
            && (i == a.len() || lengths[i * width + j + 1] > lengths[(i + 1) * width + j])
        {
            let line = b[j];
            j += 1;
            ("+ ", line)
        } else {
            let line = a[i];
            i += 1;
            ("- ", line)
        };
        push(&mut out, prefix)?;
        push(&mut out, line)?;
        if !line.ends_with('\n') {
            push(&mut out, "\n\\ No newline at end\n")?;
        }
    }
    Ok(out)
}

fn styled(input: &str, id: &str) -> Result<String, String> {
    let mut out = String::new();
    if id == "strikethrough-text" {
        for g in input.graphemes(true) {
            push(&mut out, g)?;
            if !g.chars().all(char::is_whitespace) && !g.contains('\u{336}') {
                push(&mut out, "\u{336}")?;
            }
        }
        return Ok(out);
    }
    for ch in input.chars() {
        let code = match (id, ch) {
            ("bold-text-generator", 'A'..='Z') => Some(0x1D400 + ch as u32 - 'A' as u32),
            ("bold-text-generator", 'a'..='z') => Some(0x1D41A + ch as u32 - 'a' as u32),
            ("bold-text-generator", '0'..='9') => Some(0x1D7CE + ch as u32 - '0' as u32),
            ("italic-text-generator", 'h') => Some(0x210E),
            ("italic-text-generator", 'A'..='Z') => Some(0x1D434 + ch as u32 - 'A' as u32),
            ("italic-text-generator", 'a'..='z') => Some(0x1D44E + ch as u32 - 'a' as u32),
            ("bubble-text", 'A'..='Z') => Some(0x24B6 + ch as u32 - 'A' as u32),
            ("bubble-text", 'a'..='z') => Some(0x24D0 + ch as u32 - 'a' as u32),
            ("bubble-text", '0') => Some(0x24EA),
            ("bubble-text", '1'..='9') => Some(0x2460 + ch as u32 - '1' as u32),
            _ => None,
        };
        let next = code.and_then(char::from_u32).unwrap_or(ch);
        let mut buffer = [0; 4];
        push(&mut out, next.encode_utf8(&mut buffer))?;
    }
    Ok(out)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let result = match id {
        "lowercase" | "uppercase" | "title-case" | "sentence-case" | "camel-case"
        | "pascal-case" | "snake-case" | "kebab-case" | "constant-case" | "dot-case"
        | "path-case" | "slug-generator" => change_case(input, id),
        "case-converter" => {
            let id = match parameter(params, "case", "lowercase") {
                "UPPERCASE" => "uppercase",
                "Title Case" => "title-case",
                "Sentence case" => "sentence-case",
                "camelCase" => "camel-case",
                "PascalCase" => "pascal-case",
                "snake_case" => "snake-case",
                "kebab-case" => "kebab-case",
                "CONSTANT_CASE" => "constant-case",
                "dot.case" => "dot-case",
                "path/case" => "path-case",
                _ => "lowercase",
            };
            change_case(input, id)
        }
        "word-counter" => input.unicode_words().count().to_string(),
        "character-counter" => {
            return Output::json(&serde_json::json!({
                "graphemes": input.graphemes(true).count(), "unicode_scalars": input.chars().count(),
                "utf8_bytes": input.len(), "graphemes_without_whitespace":input.graphemes(true).filter(|g| !g.chars().all(char::is_whitespace)).count()
            }));
        }
        "line-counter" => input.lines().count().to_string(),
        "paragraph-counter" => paragraphs(input).to_string(),
        "sentence-counter" => sentences(input).to_string(),
        "reading-time" => {
            let wpm = integer(params, "wpm", "200", 1, 10_000)?;
            let words = input.unicode_words().count();
            let seconds = (words * 60).div_ceil(wpm);
            return Output::json(
                &serde_json::json!({"words":words,"words_per_minute":wpm,"estimated_seconds":seconds,"minutes":seconds/60,"remaining_seconds":seconds%60}),
            );
        }
        "text-analyzer" => {
            return Output::json(&serde_json::json!({
                "words":input.unicode_words().count(), "graphemes":input.graphemes(true).count(),
                "unicode_scalars":input.chars().count(), "utf8_bytes":input.len(), "lines":input.lines().count(),
                "paragraphs":paragraphs(input), "estimated_sentences":sentences(input)
            }));
        }
        "remove-duplicate-lines"
        | "remove-empty-lines"
        | "remove-extra-spaces"
        | "reverse-lines"
        | "sort-lines"
        | "trim-whitespace"
        | "line-numbers" => line_transform(input, id, params)?,
        "whitespace-visualizer" => {
            let mut out = String::new();
            for ch in input.chars() {
                match ch {
                    ' ' => push(&mut out, "·")?,
                    '\t' => push(&mut out, "→")?,
                    '\n' => push(&mut out, "↵\n")?,
                    '\r' => push(&mut out, "␍")?,
                    _ => {
                        let mut b = [0; 4];
                        push(&mut out, ch.encode_utf8(&mut b))?;
                    }
                }
            }
            out
        }
        "smart-quotes" => straight_quotes(input),
        "text-cleaner" => line_transform(
            &straight_quotes(&input.replace("\r\n", "\n").replace('\r', "\n")),
            "remove-extra-spaces",
            params,
        )?
        .trim()
        .to_owned(),
        "find-replace" => {
            let needle = parameter(params, "find", "");
            if needle.is_empty() {
                return Err("Enter the literal text to find.".into());
            }
            let replacement = parameter(params, "replacement", "");
            let limit = if parameter(params, "scope", "All") == "First" {
                1
            } else {
                usize::MAX
            };
            let count = input.match_indices(needle).take(limit).count();
            let size = input.len().checked_sub(count * needle.len()).and_then(|n| {
                replacement
                    .len()
                    .checked_mul(count)
                    .and_then(|extra| n.checked_add(extra))
            });
            if size.is_none_or(|n| n > MAX_OUTPUT_BYTES) {
                return Err("Replacement would exceed the 4 MiB result limit.".into());
            }
            input.replacen(needle, replacement, limit)
        }
        "duplicate-word-finder" | "repeated-phrase-finder" => {
            let width = if id == "duplicate-word-finder" {
                1
            } else {
                integer(params, "words", "2", 2, 12)?
            };
            let words: Vec<String> = input.unicode_words().map(str::to_lowercase).collect();
            let mut counts = BTreeMap::<String, usize>::new();
            // Bound repeated-phrase materialization independently of input bytes.
            if words.len().saturating_mul(width) > 500_000 {
                return Err("Too many words for this phrase length. Use a smaller section.".into());
            }
            for phrase in words.windows(width) {
                *counts.entry(phrase.join(" ")).or_default() += 1;
            }
            let mut repeated: Vec<_> = counts.into_iter().filter(|(_, count)| *count > 1).collect();
            repeated.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            return Output::json(&serde_json::json!(
                repeated
                    .into_iter()
                    .map(|(text, count)| serde_json::json!({"text":text,"count":count}))
                    .collect::<Vec<_>>()
            ));
        }
        "extract-emails"
        | "extract-urls"
        | "extract-phone-numbers"
        | "extract-numbers"
        | "extract-mentions"
        | "extract-hashtags" => extract(id, input)?,
        "regex-escape" => regex::escape(input),
        "regex-tester" | "regex-match-extractor" | "regex-splitter" => {
            return regex_tool(id, input, params);
        }
        "base64" => {
            if parameter(params, "alphabet", "Standard") == "URL-safe" {
                base64::engine::general_purpose::URL_SAFE.encode(input.as_bytes())
            } else {
                base64::engine::general_purpose::STANDARD.encode(input.as_bytes())
            }
        }
        "base64-decode" => {
            let compact: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
            let alphabet = if parameter(params, "alphabet", "Standard") == "URL-safe" {
                &base64::alphabet::URL_SAFE
            } else {
                &base64::alphabet::STANDARD
            };
            let config = base64::engine::general_purpose::GeneralPurposeConfig::new()
                .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent);
            let engine = base64::engine::GeneralPurpose::new(alphabet, config);
            let bytes = engine
                .decode(compact)
                .map_err(|err| format!("Invalid Base64: {err}"))?;
            String::from_utf8(bytes)
                .map_err(|_| "Decoded bytes are not valid UTF-8 text.".to_owned())?
        }
        "hex-encoder" => {
            let mut out = String::with_capacity(input.len() * 2);
            for byte in input.bytes() {
                let _ = write!(out, "{byte:02x}");
            }
            out
        }
        "hex-decoder" => {
            let compact: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
            if !compact.len().is_multiple_of(2) || !compact.is_ascii() {
                return Err("Use an even number of hexadecimal digits.".into());
            }
            let mut bytes = Vec::with_capacity(compact.len() / 2);
            for pair in compact.as_bytes().chunks_exact(2) {
                let high = (pair[0] as char)
                    .to_digit(16)
                    .ok_or_else(|| "Invalid hexadecimal digit.".to_owned())?;
                let low = (pair[1] as char)
                    .to_digit(16)
                    .ok_or_else(|| "Invalid hexadecimal digit.".to_owned())?;
                bytes.push((high * 16 + low) as u8);
            }
            String::from_utf8(bytes)
                .map_err(|_| "Decoded bytes are not valid UTF-8 text.".to_owned())?
        }
        "url-encoder" => {
            let mut out = String::new();
            for byte in input.bytes() {
                if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                    out.push(byte as char);
                } else {
                    let _ = write!(out, "%{byte:02X}");
                }
            }
            out
        }
        "url-decoder" => percent_decode(
            input,
            parameter(params, "plus", "Keep literal +") == "+ means space",
        )?,
        "html-entities" => {
            let mut out = String::new();
            for ch in input.chars() {
                match ch {
                    '&' => push(&mut out, "&amp;")?,
                    '<' => push(&mut out, "&lt;")?,
                    '>' => push(&mut out, "&gt;")?,
                    '"' => push(&mut out, "&quot;")?,
                    '\'' => push(&mut out, "&#39;")?,
                    _ => {
                        let mut b = [0; 4];
                        push(&mut out, ch.encode_utf8(&mut b))?;
                    }
                }
            }
            out
        }
        "html-decode" => html_decode(input),
        "base32-encoder" => base32(input, parameter(params, "direction", "Encode") == "Decode")?,
        "text-diff" => diff(input, parameter(params, "other", ""))?,
        "lorem-ipsum" => {
            let count = integer(params, "paragraphs", "3", 1, 1000)?;
            const PARAGRAPH: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.";
            std::iter::repeat_n(PARAGRAPH, count)
                .collect::<Vec<_>>()
                .join("\n\n")
        }
        "bold-text-generator" | "italic-text-generator" | "bubble-text" | "strikethrough-text" => {
            styled(input, id)?
        }
        _ => return Err("Unknown text tool.".into()),
    };
    bounded(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn result(id: &str, input: &str, options: &[(&str, &str)]) -> String {
        let params = options
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        run(id, input, &params).expect("valid fixture").text
    }
    #[test]
    fn unicode_case_conversion_preserves_words_and_acronym_boundaries() {
        assert_eq!(
            result("snake-case", "XMLHttpRequest café déjà_vu", &[]),
            "xml_http_request_café_déjà_vu"
        );
        assert_eq!(
            result("camel-case", "hello-world_HTTP_server", &[]),
            "helloWorldHttpServer"
        );
        assert_eq!(
            result("title-case", "  CAFÉ, WORLD!\nhello", &[]),
            "  Café, World!\nHello"
        );
        assert_eq!(result("uppercase", "straße", &[]), "STRASSE");
        assert_eq!(
            result("snake-case", "cafe\u{301} au lait", &[]),
            "cafe\u{301}_au_lait"
        );
    }
    #[test]
    fn counts_distinguish_graphemes_scalars_and_bytes() {
        let text = "e\u{301} 👨‍👩‍👧‍👦";
        let v: serde_json::Value =
            serde_json::from_str(&result("character-counter", text, &[])).expect("JSON");
        assert_eq!(v["graphemes"], 3);
        assert_eq!(v["unicode_scalars"], 10);
        assert_eq!(result("paragraph-counter", "a\nb\n \n c\n", &[]), "2");
        assert_eq!(result("line-counter", "a\n", &[]), "1");
        assert_eq!(result("word-counter", "", &[]), "0");
    }
    #[test]
    fn line_operations_keep_terminal_newline_and_first_occurrence() {
        assert_eq!(result("remove-duplicate-lines", "b\na\nb\n", &[]), "b\na\n");
        assert_eq!(
            result(
                "remove-duplicate-lines",
                "A\na\n",
                &[("case", "Ignore case")]
            ),
            "A\n"
        );
        assert_eq!(
            result("reverse-lines", "first\r\nlast\r\n", &[]),
            "last\nfirst\n"
        );
        assert_eq!(result("remove-empty-lines", "\n \t\na\n", &[]), "a\n");
        assert_eq!(
            result(
                "line-numbers",
                "a\nb",
                &[("start", "7"), ("separator", ": ")]
            ),
            "7: a\n8: b"
        );
    }
    #[test]
    fn encoders_round_trip_unicode_and_reject_malformed_bytes() {
        let text = "café / नमस्ते + 🌍";
        for (encode, decode) in [
            ("base64", "base64-decode"),
            ("hex-encoder", "hex-decoder"),
            ("url-encoder", "url-decoder"),
            ("html-entities", "html-decode"),
        ] {
            let encoded = result(encode, text, &[]);
            assert_eq!(result(decode, &encoded, &[]), text, "{encode}");
        }
        assert_eq!(result("base64-decode", " Zg\n", &[]), "f");
        assert_eq!(
            result("url-decoder", "a+b%2Bc", &[("plus", "+ means space")]),
            "a b+c"
        );
        for (id, input) in [
            ("base64-decode", "!!"),
            ("hex-decoder", "ff"),
            ("hex-decoder", "0"),
            ("url-decoder", "%"),
            ("url-decoder", "%FF"),
        ] {
            assert!(run(id, input, &Parameters::new()).is_err(), "{id}");
        }
    }
    #[test]
    fn base32_matches_rfc_vectors_and_rejects_noncanonical_padding() {
        for (plain, encoded) in [
            ("", ""),
            ("f", "MY======"),
            ("fo", "MZXQ===="),
            ("foo", "MZXW6==="),
            ("foob", "MZXW6YQ="),
            ("fooba", "MZXW6YTB"),
            ("foobar", "MZXW6YTBOI======"),
        ] {
            assert_eq!(result("base32-encoder", plain, &[]), encoded);
            assert_eq!(
                result("base32-encoder", encoded, &[("direction", "Decode")]),
                plain
            );
        }
        assert!(base32("MZ======", true).is_err());
        assert!(base32("MY=", true).is_err());
        assert!(base32("M=Y=====", true).is_err());
        assert!(base32("A", true).is_err());
    }
    #[test]
    fn html_decode_is_single_pass_and_keeps_unknown_names() {
        assert_eq!(
            result(
                "html-decode",
                "&amp;lt; &#x1F30D; &#233; &unknown; &#xD800;",
                &[]
            ),
            "&lt; 🌍 é &unknown; &#xD800;"
        );
        assert_eq!(
            result("html-entities", "<&\"'>", &[]),
            "&lt;&amp;&quot;&#39;&gt;"
        );
    }
    #[test]
    fn extraction_avoids_email_mentions_and_keeps_balanced_url_parentheses() {
        assert_eq!(
            result("extract-mentions", "mail@example.com hello @reader", &[]),
            "@reader"
        );
        assert_eq!(
            result("extract-urls", "See (https://example.com/a_(b)).", &[]),
            "https://example.com/a_(b)"
        );
        assert_eq!(
            result("extract-phone-numbers", "Call +1 (202) 555-0198", &[]),
            "+1 (202) 555-0198"
        );
    }

    #[test]
    fn regex_offsets_are_bytes_and_invalid_patterns_are_errors() {
        let params = Parameters::from([("pattern".into(), "é".into())]);
        let output = run("regex-tester", "xé", &params).expect("regex");
        let v: serde_json::Value = serde_json::from_str(&output.text).expect("JSON");
        assert_eq!(v["matches"][0]["start"], 1);
        assert_eq!(v["matches"][0]["end"], 3);
        assert!(regex("(?=a)", false).is_err());
        assert_eq!(
            result("regex-splitter", "a,,b", &[("pattern", ",")]),
            "[\n  \"a\",\n  \"\",\n  \"b\"\n]"
        );
        assert!(
            run(
                "regex-tester",
                &"a".repeat(10_001),
                &Parameters::from([("pattern".into(), "a".into())])
            )
            .is_err()
        );
    }
    #[test]
    fn replacement_is_literal_and_bounds_expansion() {
        assert_eq!(
            result(
                "find-replace",
                "a a",
                &[("find", "a"), ("replacement", "$1")]
            ),
            "$1 $1"
        );
        assert_eq!(
            result(
                "find-replace",
                "a a",
                &[("find", "a"), ("replacement", "b"), ("scope", "First")]
            ),
            "b a"
        );
        assert!(run("find-replace", "abc", &Parameters::new()).is_err());
        let params = Parameters::from([
            ("find".into(), "a".into()),
            ("replacement".into(), "x".repeat(5000)),
        ]);
        assert!(run("find-replace", &"a".repeat(1000), &params).is_err());
    }
    #[test]
    fn diff_handles_insertions_deletions_and_final_newline() {
        assert_eq!(
            result("text-diff", "a\nb\n", &[("other", "a\nc\n")]),
            "  a\n- b\n+ c\n"
        );
        assert_eq!(result("text-diff", "", &[("other", "new\n")]), "+ new\n");
        assert!(result("text-diff", "same", &[("other", "same\n")]).contains("No newline at end"));
        assert!(diff(&"a\n".repeat(1000), &"b\n".repeat(1000)).is_err());
    }
    #[test]
    fn unicode_styles_handle_special_italic_h_and_combined_graphemes() {
        assert_eq!(result("italic-text-generator", "hi", &[]), "ℎ𝑖");
        assert_eq!(result("bubble-text", "Az09", &[]), "Ⓐⓩ⓪⑨");
        assert_eq!(
            result("strikethrough-text", "e\u{301} x", &[]),
            "e\u{301}\u{336} x\u{336}"
        );
    }
}
