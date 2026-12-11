//! Local social-text formatting with bounded, explicit counting modes. X uses
//! twitter-text v3; Threads/Bluesky use grapheme budgets, not publishing validation.
//! Mastodon discounts recognized URLs and mentions. SMS counts one message at
//! a time, without concatenation headers, carrier transformations or billing claims.
//! Caption and line-break tools intentionally share the reference tool controls.
use crate::{Field, FieldKind, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use twitter_text::extractor::{Extract, Extractor};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const MAX_POSTS: usize = 1000;
const MAX_TAGS: usize = 10_000;
const MAX_PARSER_WORK: usize = 16 * 1024 * 1024;

const fn choice(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    values: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Choice(values),
    }
}
const fn number(key: &'static str, label: &'static str, default: &'static str) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Number,
    }
}
const CLEANUP: &[Field] = &[
    choice(
        "keep_blank_lines",
        "Keep blank lines",
        "Yes",
        &["Yes", "No"],
    ),
    choice("trim_lines", "Trim line edges", "Yes", &["Yes", "No"]),
    choice(
        "collapse_spaces",
        "Collapse extra spaces",
        "Yes",
        &["Yes", "No"],
    ),
    choice(
        "move_hashtags",
        "Move hashtags to end",
        "Yes",
        &["Yes", "No"],
    ),
    choice(
        "separator",
        "Hashtag separator",
        "Dots",
        &["Dots", "Blank line"],
    ),
];
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "caption-formatter",
        name: "Caption Formatter",
        category: "Text",
        description: "Clean caption spacing and arrange hashtags at the end.",
        input_label: "Caption",
        input_hint: "A new chapter\n\nMade with care. #CreativeWork #Local",
        fields: CLEANUP,
    },
    Tool {
        id: "hashtag-formatter",
        name: "Hashtag Formatter",
        category: "Text",
        description: "Turn phrases into consistent hashtags, then sort and limit your list.",
        input_label: "Hashtag phrases",
        input_hint: "summer vibes\ntravel photography\n#Travel\nnew york city, street food",
        fields: &[
            choice(
                "case",
                "Letter case",
                "CamelCase",
                &["CamelCase", "Lowercase", "As typed"],
            ),
            number("max_tags", "Maximum hashtags", "30"),
            choice("sort", "Sort A–Z", "No", &["No", "Yes"]),
            choice(
                "format",
                "Output layout",
                "Space separated",
                &["Space separated", "One per line"],
            ),
        ],
    },
    Tool {
        id: "line-break-formatter",
        name: "Line Break Formatter",
        category: "Text",
        description: "Arrange paragraphs and keep caption spacing consistent.",
        input_label: "Text with line breaks",
        input_hint: "First paragraph\n\nSecond paragraph\n\n#Writing",
        fields: CLEANUP,
    },
    Tool {
        id: "thread-splitter",
        name: "Thread Splitter",
        category: "Text",
        description: "Divide a long message into readable, numbered posts.",
        input_label: "Thread text",
        input_hint: "Paste the complete text to divide into readable posts. Words stay together when they fit.",
        fields: &[
            choice(
                "platform",
                "Post-size preset",
                "X",
                &["X", "Threads", "Bluesky", "Mastodon", "SMS", "Custom"],
            ),
            number("limit", "Custom grapheme limit", "280"),
            choice(
                "numbering",
                "Post numbering",
                "1/n",
                &["1/n", "(1/n)", "None"],
            ),
            choice("format", "Output format", "JSON", &["JSON", "Plain text"]),
        ],
    },
];

fn push(out: &mut String, value: &str) -> Result<(), String> {
    if out.len().saturating_add(value.len()) > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit.".into());
    }
    out.push_str(value);
    Ok(())
}
fn normalized_lines(input: &str) -> String {
    input.replace("\r\n", "\n").replace('\r', "\n")
}
fn integer(
    params: &Parameters,
    key: &str,
    default: &str,
    low: usize,
    high: usize,
) -> Result<usize, String> {
    let raw = parameter(params, key, default).trim();
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "{key} must be a whole number from {low} to {high}."
        ));
    }
    raw.parse::<usize>()
        .ok()
        .filter(|n| (low..=high).contains(n))
        .ok_or_else(|| format!("{key} must be a whole number from {low} to {high}."))
}
fn yes(params: &Parameters, key: &str) -> bool {
    parameter(params, key, "Yes") == "Yes"
}

fn cleanup_lines(input: &str, trim: bool, collapse: bool, safe: bool) -> Result<String, String> {
    let mut out = String::new();
    let mut first = true;
    let mut previous_blank = false;
    for source in input.split('\n') {
        // Recognize our visible spacer so repeating spacing cleanup is stable.
        let source = if source.trim() == "\u{2800}" {
            ""
        } else {
            source
        };
        let source = if trim { source.trim() } else { source };
        let mut line = String::new();
        if collapse {
            let mut in_space = false;
            for ch in source.chars() {
                if ch.is_whitespace() {
                    if !in_space {
                        push(&mut line, " ")?;
                    }
                    in_space = true;
                } else {
                    let mut bytes = [0; 4];
                    push(&mut line, ch.encode_utf8(&mut bytes))?;
                    in_space = false;
                }
            }
        } else {
            push(&mut line, source)?;
        }
        let blank = line.is_empty() || line.chars().all(char::is_whitespace);
        if blank && previous_blank {
            continue;
        }
        if !first {
            push(&mut out, "\n")?;
        }
        push(&mut out, if blank && safe { "\u{2800}" } else { &line })?;
        first = false;
        previous_blank = blank;
    }
    Ok(out)
}
// Nom's URL scan can rescan both sides of each candidate character in a
// non-whitespace run. Account for squared run-byte lengths before entering it;
// shared per-invocation fuel also covers uncached parse(false) cluster scans.
// This is a conservative work estimate, not a wall-clock or total-RSS limit.
fn charge_parser_work(input: &str, remaining: &mut usize) -> Result<(), String> {
    let mut run = 0usize;
    for byte in input.bytes() {
        if matches!(byte, b' ' | b'\t' | b'\r' | b'\n') {
            run = 0;
        } else {
            let increment = run * 2 + 1;
            *remaining = remaining.checked_sub(increment).ok_or_else(|| {
                "Text exceeds the parsing work limit. Break up long runs of text or use a smaller input.".to_owned()
            })?;
            run += 1;
        }
    }
    Ok(())
}

fn caption_url_spans(input: &str) -> Result<Vec<(usize, usize)>, String> {
    if !input.contains('#') || !input.contains('.') {
        return Ok(Vec::new());
    }
    let mut work = MAX_PARSER_WORK;
    charge_parser_work(input, &mut work)?;
    let entities = Extractor::new().extract_urls_with_indices(input);
    if entities.len() > MAX_TAGS {
        return Err("Use at most 10,000 URLs in a caption.".into());
    }
    let mut wanted: Vec<_> = entities
        .iter()
        .flat_map(|entity| [entity.start, entity.end])
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    let mut positions = wanted.into_iter().peekable();
    let mut offsets = BTreeMap::new();
    let mut utf16 = 0i32;
    for (byte, ch) in input.char_indices() {
        if positions.peek() == Some(&utf16) {
            offsets.insert(utf16, byte);
            positions.next();
        }
        utf16 += ch.len_utf16() as i32;
    }
    offsets.insert(utf16, input.len());
    let mut spans = Vec::with_capacity(entities.len());
    for entity in entities {
        let start = *offsets
            .get(&entity.start)
            .ok_or("Invalid caption URL boundary.")?;
        let end = *offsets
            .get(&entity.end)
            .ok_or("Invalid caption URL boundary.")?;
        spans.push((start, end));
    }
    spans.sort_unstable();
    Ok(spans)
}

fn caption(input: &str, params: &Parameters) -> Result<Output, String> {
    let input = normalized_lines(input);
    // Match whole hashtags, preserving their original case and normalization.
    let pattern = Regex::new(r"#[\p{L}\p{M}\p{N}_]+").map_err(|e| e.to_string())?;
    let mut tags = Vec::new();
    let mut seen = BTreeSet::new();
    let mut body = String::new();
    if yes(params, "move_hashtags") {
        let urls = caption_url_spans(&input)?;
        let mut url_cursor = 0;
        let mut end = 0;
        for found in pattern.find_iter(&input) {
            while urls
                .get(url_cursor)
                .is_some_and(|(_, stop)| *stop <= found.start())
            {
                url_cursor += 1;
            }
            let in_url = urls
                .get(url_cursor)
                .is_some_and(|(start, stop)| *start < found.end() && *stop > found.start());
            let attached = input[..found.start()]
                .chars()
                .next_back()
                .is_some_and(|ch| mention_continues_word(ch) || matches!(ch, '#' | '＃'));
            if in_url || attached {
                continue;
            }
            push(&mut body, &input[end..found.start()])?;
            if seen.insert(found.as_str()) {
                if tags.len() >= MAX_TAGS {
                    return Err("Use at most 10,000 unique hashtags.".into());
                }
                tags.push(found.as_str());
            }
            end = found.end();
        }
        push(&mut body, &input[end..])?;
    } else {
        body = input.clone();
    }
    let safe = yes(params, "keep_blank_lines");
    // Edge-only empty lines left by moved tags are removed; no other body text is dropped.
    if !tags.is_empty() {
        body = body
            .trim_matches(|ch: char| ch == '\n' || ch == '\r')
            .to_owned();
    }
    let mut out = cleanup_lines(
        &body,
        yes(params, "trim_lines"),
        yes(params, "collapse_spaces"),
        safe,
    )?;
    if !tags.is_empty() {
        // Empty caption bodies do not need a decorative separator.
        if out.chars().all(|ch| ch.is_whitespace() || ch == '\u{2800}') {
            out.clear();
        }
        if !out.is_empty() {
            let separator = match parameter(params, "separator", "Dots") {
                "Blank line" if safe => "\n\u{2800}\n",
                "Blank line" => "\n\n",
                _ => "\n\u{2800}\n.\n.\n.\n",
            };
            push(&mut out, separator)?;
        }
        push(&mut out, &tags.join(" "))?;
    }
    // Empty input is an empty result, not a spacer-only caption.
    if input.is_empty() {
        out.clear();
    }
    Ok(Output::text(out))
}
fn hashtags(input: &str, params: &Parameters) -> Result<Output, String> {
    let max = integer(params, "max_tags", "30", 1, 100)?;
    let input: String = normalized_lines(input).nfc().collect();
    let words = Regex::new(r"[\p{L}\p{M}\p{N}_]+").map_err(|e| e.to_string())?;
    let mode = parameter(params, "case", "CamelCase");
    let mut tags = Vec::new();
    let mut seen = BTreeSet::new();
    for phrase in input.split(['\n', ',', '#']) {
        let mut tag = String::from("#");
        for word in words.find_iter(phrase) {
            if mode == "CamelCase" {
                let mut chars = word.as_str().chars();
                if let Some(first) = chars.next() {
                    for upper in first.to_uppercase() {
                        let mut bytes = [0; 4];
                        push(&mut tag, upper.encode_utf8(&mut bytes))?;
                    }
                    push(&mut tag, chars.as_str())?;
                }
            } else if mode == "Lowercase" {
                push(&mut tag, &word.as_str().to_lowercase())?;
            } else {
                push(&mut tag, word.as_str())?;
            }
        }
        if tag == "#" {
            continue;
        }
        let key: String = tag.to_lowercase().nfc().collect();
        if seen.insert(key) {
            if tags.len() >= MAX_TAGS {
                return Err("Use at most 10,000 unique hashtag phrases.".into());
            }
            tags.push(tag);
        }
    }
    if parameter(params, "sort", "No") == "Yes" {
        tags.sort();
    }
    tags.truncate(max);
    let separator = if parameter(params, "format", "Space separated") == "One per line" {
        "\n"
    } else {
        " "
    };
    Ok(Output::text(tags.join(separator)))
}
fn suffix(index: usize, total: usize, numbering: &str) -> String {
    match numbering {
        "1/n" => format!(" {index}/{total}"),
        "(1/n)" => format!(" ({index}/{total})"),
        _ => String::new(),
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Counting {
    Graphemes,
    X,
    Mastodon,
    Gsm7,
    Utf16,
}
impl Counting {
    fn label(self) -> &'static str {
        match self {
            Self::Graphemes => "Unicode grapheme clusters",
            Self::X => "X weighted characters",
            Self::Mastodon => "Mastodon characters",
            Self::Gsm7 => "GSM-7 septets",
            Self::Utf16 => "UTF-16 code units",
        }
    }
    fn count(self, input: &str) -> Result<usize, String> {
        match self {
            Self::Graphemes => Ok(input.graphemes(true).count()),
            // twitter-text 0.3.1's ValidatingExtractor recognizes bare URLs but
            // create_result discounts only Rule::url, not url_without_protocol.
            // Use the same extracted atomic URL units as the splitter (23),
            // with official v3 non-URL weights, for both final counts and splits.
            Self::X | Self::Mastodon => {
                Ok(units(input, self)?.iter().map(|unit| unit.weight).sum())
            }
            Self::Gsm7 => input.chars().try_fold(0usize, |sum, ch| {
                gsm_weight(ch)
                    .map(|weight| sum + weight)
                    .ok_or_else(|| "Text is not GSM-7 encodable.".to_owned())
            }),
            Self::Utf16 => Ok(input.encode_utf16().count()),
        }
    }
}
// GSM 03.38 default alphabet and extension table. Literal ESC is not a
// standalone printable character; it selects Unicode mode instead of silently
// consuming the next source character as an extension escape.
fn gsm_weight(ch: char) -> Option<usize> {
    const BASIC: &str = "@£$¥èéùìòÇ\nØø\rÅåΔ_ΦΓΛΩΠΨΣΘΞÆæßÉ !\"#¤%&'()*+,-./0123456789:;<=>?¡ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÑÜ§¿abcdefghijklmnopqrstuvwxyzäöñüà";
    const EXTENDED: &str = "\u{000c}^{}\\[~]|€";
    if BASIC.contains(ch) {
        Some(1)
    } else if EXTENDED.contains(ch) {
        Some(2)
    } else {
        None
    }
}
#[derive(Clone, Copy)]
struct Unit {
    start: usize,
    end: usize,
    weight: usize,
    whitespace: bool,
}

// The pinned mention parser recognizes ASCII remote hosts. Do not discount
// a recognized ASCII prefix of an unsupported Unicode handle, or a handle
// glued to a Unicode word. Unsupported whole sequences retain ordinary weight.
fn mention_continues_word(ch: char) -> bool {
    ch.is_alphanumeric()
        || ch == '_'
        || unicode_normalization::char::is_combining_mark(ch)
        || matches!(ch, '\u{200c}' | '\u{200d}' | '@' | '＠')
}
fn complete_mention(input: &str, start: usize, end: usize) -> bool {
    let value = input[start..end].trim_start_matches(['@', '＠']);
    if value
        .split_once('@')
        .is_some_and(|(_, host)| host.len() > 253)
    {
        return false;
    }
    let before = input[..start].chars().next_back();
    if before.is_some_and(|ch| mention_continues_word(ch) || matches!(ch, '=' | '/')) {
        return false;
    }
    let after = &input[end..];
    if after.starts_with("://") || after.chars().next().is_some_and(mention_continues_word) {
        return false;
    }
    let tail = after.trim_start_matches(['.', '-']);
    tail.len() == after.len() || !tail.chars().next().is_some_and(mention_continues_word)
}

fn units(input: &str, counting: Counting) -> Result<Vec<Unit>, String> {
    let clusters: Vec<_> = input.grapheme_indices(true).collect();
    let mut parser_work = MAX_PARSER_WORK;
    let mut urls = BTreeMap::new();
    if matches!(counting, Counting::X | Counting::Mastodon) {
        let mut extractor = Extractor::new();
        if counting == Counting::Mastodon {
            extractor.set_extract_url_without_protocol(false);
        }
        // Mirror only the dependency's public fast-exit conditions; do not
        // narrow URL grammar or silently skip possible entities.
        if input.contains(if counting == Counting::X { '.' } else { ':' }) {
            charge_parser_work(input, &mut parser_work)?;
        }
        let mut extracted = extractor.extract_urls_with_indices(input);
        if counting == Counting::Mastodon {
            if input.contains(['@', '＠']) {
                charge_parser_work(input, &mut parser_work)?;
            }
            extracted.extend(extractor.extract_federated_mentions_with_indices(input));
            // Earlier entities win; longer entities win when their starts match.
            extracted.sort_by_key(|entity| (entity.start, std::cmp::Reverse(entity.end)));
        }
        if extracted.len() > MAX_TAGS {
            return Err("Use at most 10,000 URLs or mentions in a thread.".into());
        }
        // Extractor ranges use UTF-16. Map only requested boundaries in one
        // traversal, without assuming ASCII URLs or allocating a per-byte map.
        let wanted: BTreeSet<_> = extracted.iter().flat_map(|e| [e.start, e.end]).collect();
        let mut offsets = BTreeMap::new();
        let mut utf16 = 0i32;
        for (byte, ch) in input.char_indices() {
            if wanted.contains(&utf16) {
                offsets.insert(utf16, byte);
            }
            utf16 += ch.len_utf16() as i32;
        }
        offsets.insert(utf16, input.len());
        let boundaries: BTreeSet<_> = clusters
            .iter()
            .map(|(i, _)| *i)
            .chain([input.len()])
            .collect();
        let mut previous_end = 0;
        for entity in extracted {
            let start = *offsets
                .get(&entity.start)
                .ok_or("Invalid URL start boundary.")?;
            let end = *offsets
                .get(&entity.end)
                .ok_or("Invalid URL end boundary.")?;
            if start < previous_end {
                continue;
            }
            if counting == Counting::Mastodon
                && entity.t != twitter_text::entity::Type::URL
                && !complete_mention(input, start, end)
            {
                continue;
            }
            if start >= end || !boundaries.contains(&start) || !boundaries.contains(&end) {
                return Err(
                    "A URL crosses a text-cluster boundary. Separate it with whitespace.".into(),
                );
            }
            let weight = if entity.t == twitter_text::entity::Type::URL {
                23
            } else {
                // The parser's remote entity includes @user@domain; ordinary
                // mention values omit @. Both count the visible local @user.
                let user = entity
                    .value
                    .trim_start_matches(['@', '＠'])
                    .split('@')
                    .next()
                    .unwrap_or("");
                user.graphemes(true).count() + 1
            };
            urls.insert(start, (end, weight));
            previous_end = end;
        }
    }
    let mut out = Vec::new();
    let mut cache = BTreeMap::new();
    let mut cursor = 0;
    while cursor < clusters.len() {
        let (start, cluster) = clusters[cursor];
        let end = clusters.get(cursor + 1).map_or(input.len(), |(i, _)| *i);
        if let Some(&(url_end, weight)) = urls.get(&start) {
            out.push(Unit {
                start,
                end: url_end,
                weight,
                whitespace: false,
            });
            while cursor < clusters.len() && clusters[cursor].0 < url_end {
                cursor += 1;
            }
            continue;
        }
        let weight = if matches!(counting, Counting::Graphemes | Counting::Mastodon) {
            1
        } else if counting == Counting::Gsm7 {
            cluster.chars().try_fold(0usize, |sum, ch| {
                gsm_weight(ch)
                    .map(|w| sum + w)
                    .ok_or("Text is not GSM-7 encodable.")
            })?
        } else if counting == Counting::Utf16 {
            cluster.encode_utf16().count()
        } else if cluster.is_ascii() {
            cluster.len()
        } else if let Some(&weight) = cache.get(cluster) {
            weight
        } else {
            charge_parser_work(cluster, &mut parser_work)?;
            let weight = usize::try_from(
                twitter_text::parse(cluster, twitter_text_config::config_v3(), false)
                    .weighted_length,
            )
            .map_err(|_| "Unable to count this text safely.")?;
            // Cache keys borrow the bounded source. Unique cluster parsing
            // processes no more total text than the input; no prefix rescans.
            cache.insert(cluster, weight);
            weight
        };
        out.push(Unit {
            start,
            end,
            weight,
            whitespace: cluster.chars().all(char::is_whitespace),
        });
        cursor += 1;
    }
    Ok(out)
}
fn ranges(
    units: &[Unit],
    limit: usize,
    numbering: &str,
    guess: usize,
) -> Result<Vec<(usize, usize)>, String> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while cursor < units.len() {
        if out.len() >= MAX_POSTS {
            return Err("Thread exceeds 1,000 posts. Increase the post-size limit.".into());
        }
        let room = limit
            .checked_sub(suffix(out.len() + 1, guess, numbering).len())
            .filter(|n| *n > 0)
            .ok_or("Post-size limit leaves no room after numbering.")?;
        let mut end = cursor;
        let mut weight = 0usize;
        let mut last_space = None;
        while let Some(unit) = units.get(end) {
            if weight.saturating_add(unit.weight) > room {
                break;
            }
            weight += unit.weight;
            end += 1;
            if unit.whitespace {
                last_space = Some(end);
            }
        }
        if end == cursor {
            return Err("One URL or text cluster cannot fit within the post-size limit.".into());
        }
        if end < units.len() {
            end = last_space.unwrap_or(end);
        }
        out.push((units[cursor].start, units[end - 1].end));
        cursor = end;
    }
    Ok(out)
}
fn thread(input: &str, params: &Parameters) -> Result<Output, String> {
    let platform = parameter(params, "platform", "X");
    let raw = normalized_lines(input);
    let gsm = raw.chars().all(|ch| gsm_weight(ch).is_some());
    let limit = match platform {
        "Threads" | "Mastodon" => 500,
        "Bluesky" => 300,
        "SMS" if gsm => 160,
        "SMS" => 70,
        "Custom" => integer(params, "limit", "280", 20, 10_000)?,
        _ => 280,
    };
    let counting = match platform {
        "X" => Counting::X,
        "Mastodon" => Counting::Mastodon,
        "SMS" if gsm => Counting::Gsm7,
        "SMS" => Counting::Utf16,
        _ => Counting::Graphemes,
    };
    let input = if counting == Counting::X {
        raw.nfc().collect::<String>()
    } else {
        raw
    };
    // A single post has no numbering even when a numbering style is selected.
    let single = counting.count(&input)? <= limit;
    let numbering = if single {
        "None"
    } else {
        parameter(params, "numbering", "1/n")
    };
    let tokens = units(&input, counting)?;
    let mut guess = 1;
    let mut parts = ranges(&tokens, limit, numbering, guess)?;
    for _ in 0..4 {
        if guess.to_string().len() == parts.len().max(1).to_string().len() {
            break;
        }
        guess = parts.len().max(1);
        parts = ranges(&tokens, limit, numbering, guess)?;
    }
    let total = parts.len();
    let mut posts = Vec::with_capacity(total);
    let mut plain = String::new();
    let mut total_bytes = 0usize;
    for (i, (start, end)) in parts.into_iter().enumerate() {
        let body = &input[start..end];
        let mut text = body.to_owned();
        push(&mut text, &suffix(i + 1, total, numbering))?;
        let count = counting.count(&text)?;
        let graphemes = text.graphemes(true).count();
        if count > limit {
            return Err("A post exceeds its budget after numbering or URL recognition. Add a word boundary and retry.".into());
        }
        total_bytes = total_bytes
            .saturating_add(body.len())
            .saturating_add(text.len());
        if total_bytes > MAX_OUTPUT_BYTES {
            return Err("Result exceeds the 4 MiB limit.".into());
        }
        if parameter(params, "format", "JSON") == "Plain text" {
            if i > 0 {
                push(&mut plain, "\n\n")?;
            }
            push(&mut plain, &text)?;
        } else {
            posts.push(
                json!({"index":i+1,"body":body,"text":text,"count":count,"graphemes":graphemes}),
            );
        }
    }
    if parameter(params, "format", "JSON") == "Plain text" {
        return Ok(Output::text(plain));
    }
    Output::json(&json!({"count":total,"limit":limit,"counting":counting.label(),"posts":posts}))
}
pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    match id {
        "caption-formatter" | "line-break-formatter" => caption(input, params),
        "hashtag-formatter" => hashtags(input, params),
        "thread-splitter" => thread(input, params),
        _ => Err("This social text tool is unavailable.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(id: &str, input: &str, options: &[(&str, &str)]) -> Output {
        crate::run(
            id,
            input,
            &options
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
        .expect("valid fixture")
    }
    fn thread_value(input: &str, options: &[(&str, &str)]) -> serde_json::Value {
        serde_json::from_str(&run("thread-splitter", input, options).text).expect("JSON")
    }
    #[test]
    fn caption_cleanup_moves_unique_tags_and_preserves_case_and_emoji() {
        assert_eq!(
            run(
                "caption-formatter",
                "  Hello   👩🏽‍💻  #Rust\r\n\r\n World #Rust #rust",
                &[]
            )
            .text,
            "Hello 👩🏽‍💻\n⠀\nWorld\n⠀\n.\n.\n.\n#Rust #rust"
        );
        assert_eq!(run("caption-formatter", "#Rust #Rust", &[]).text, "#Rust");
    }
    #[test]
    fn caption_hashtag_moves_preserve_url_fragments_and_attached_words() {
        let input = "👩‍💻 See https://example.com/page#intro and example.org/docs#part word#tag 文#话. #Real #你好";
        let expected = "👩‍💻 See https://example.com/page#intro and example.org/docs#part word#tag 文#话.\n⠀\n.\n.\n.\n#Real #你好";
        for id in ["caption-formatter", "line-break-formatter"] {
            assert_eq!(run(id, input, &[]).text, expected);
            let only = "https://example.com/#intro example.org/#part word#tag";
            assert_eq!(run(id, only, &[]).text, only);
            assert_eq!(
                run(id, "(#Tag), #Other!", &[]).text,
                "(), !\n⠀\n.\n.\n.\n#Tag #Other"
            );
        }
    }
    #[test]
    fn cleanup_options_are_independent_and_lf_is_explicit() {
        let input = "  a \r\n\r\n\r\n b #Tag";
        assert_eq!(
            run(
                "line-break-formatter",
                input,
                &[
                    ("keep_blank_lines", "No"),
                    ("trim_lines", "No"),
                    ("collapse_spaces", "No"),
                    ("move_hashtags", "No")
                ]
            )
            .text,
            "  a \n\n b #Tag"
        );
        assert_eq!(
            run(
                "caption-formatter",
                "a #Tag",
                &[("separator", "Blank line")]
            )
            .text,
            "a\n⠀\n#Tag"
        );
        assert_eq!(
            run(
                "caption-formatter",
                "a #Tag",
                &[("separator", "Blank line"), ("keep_blank_lines", "No")]
            )
            .text,
            "a\n\n#Tag"
        );
    }
    #[test]
    fn empty_caption_and_hashtags_stay_empty_and_spacers_are_recognized() {
        for id in [
            "caption-formatter",
            "line-break-formatter",
            "hashtag-formatter",
        ] {
            assert_eq!(run(id, "", &[]).text, "");
        }
        assert_eq!(
            run(
                "line-break-formatter",
                "a\n⠀\n⠀\nb",
                &[("move_hashtags", "No")]
            )
            .text,
            "a\n⠀\nb"
        );
    }
    #[test]
    fn hashtag_phrases_case_normalization_and_punctuation_are_explicit() {
        let input = "summer vibes\ntravel photography\n#Travel\nnew york city, street food";
        assert_eq!(
            run("hashtag-formatter", input, &[]).text,
            "#SummerVibes #TravelPhotography #Travel #NewYorkCity #StreetFood"
        );
        assert_eq!(
            run(
                "hashtag-formatter",
                "cafe\u{301},Café,hello-world,HELLO WORLD",
                &[]
            )
            .text,
            "#Café #HelloWorld"
        );
        assert_eq!(
            run(
                "hashtag-formatter",
                "new YORK, 你好 世界, hello_world",
                &[("case", "As typed")]
            )
            .text,
            "#newYORK #你好世界 #hello_world"
        );
    }
    #[test]
    fn hashtag_sort_and_limit_apply_after_unique_case_transform() {
        assert_eq!(
            run(
                "hashtag-formatter",
                "zebra, Apple,APPLE, beta",
                &[
                    ("case", "Lowercase"),
                    ("sort", "Yes"),
                    ("max_tags", "2"),
                    ("format", "One per line")
                ]
            )
            .text,
            "#apple\n#beta"
        );
    }
    #[test]
    fn thread_budget_includes_numbering_and_preserves_source_exactly() {
        let input = "One two three four five six seven eight nine ten";
        let out = thread_value(input, &[("platform", "Custom"), ("limit", "20")]);
        let posts = out["posts"].as_array().expect("posts");
        assert!(posts.len() > 1);
        assert_eq!(
            posts
                .iter()
                .map(|p| p["body"].as_str().expect("body"))
                .collect::<String>(),
            input
        );
        for post in posts {
            assert!(post["graphemes"].as_u64().expect("count") <= 20);
        }
        assert_eq!(posts[0]["text"], "One two three  1/4");
    }
    #[test]
    fn thread_keeps_emoji_combining_clusters_and_normalizes_crlf() {
        let text = format!("{}\r\n{}", "👩🏽‍💻e\u{301}".repeat(22), "🇮🇳".repeat(22));
        let out = thread_value(
            &text,
            &[
                ("platform", "Custom"),
                ("limit", "20"),
                ("numbering", "None"),
            ],
        );
        let bodies: Vec<_> = out["posts"]
            .as_array()
            .expect("posts")
            .iter()
            .map(|p| p["body"].as_str().expect("body"))
            .collect();
        assert_eq!(bodies.concat(), text.replace("\r\n", "\n"));
        let expected: Vec<_> = text
            .replace("\r\n", "\n")
            .graphemes(true)
            .map(str::to_owned)
            .collect();
        let actual: Vec<_> = bodies
            .iter()
            .flat_map(|p| p.graphemes(true))
            .map(str::to_owned)
            .collect();
        assert_eq!(actual, expected);
    }
    #[test]
    fn thread_numbering_crosses_two_and_three_digits_without_overflow() {
        for length in [200, 2000, 9_000] {
            let text = "x".repeat(length);
            let out = thread_value(
                &text,
                &[
                    ("platform", "Custom"),
                    ("limit", "20"),
                    ("numbering", "(1/n)"),
                ],
            );
            let posts = out["posts"].as_array().expect("posts");
            assert_eq!(
                posts
                    .iter()
                    .map(|p| p["body"].as_str().expect("body").len())
                    .sum::<usize>(),
                length
            );
            assert!(
                posts
                    .iter()
                    .all(|p| p["graphemes"].as_u64().is_some_and(|n| n <= 20))
            );
            assert!(
                posts.last().expect("last")["text"]
                    .as_str()
                    .expect("text")
                    .ends_with(&format!(" ({}/{})", posts.len(), posts.len()))
            );
        }
    }
    #[test]
    fn thread_empty_and_plain_text_contract_and_nominal_presets() {
        assert_eq!(
            thread_value("", &[]),
            json!({"count":0,"limit":280,"counting":"X weighted characters","posts":[]})
        );
        assert_eq!(
            run("thread-splitter", "hello", &[("format", "Plain text")]).text,
            "hello"
        );
        assert_eq!(
            thread_value("hello", &[("platform", "SMS"), ("limit", "not used")])["limit"],
            160
        );
        assert_eq!(
            run(
                "thread-splitter",
                "hello",
                &[("numbering", "None"), ("format", "Plain text")]
            )
            .text,
            "hello"
        );
    }
    #[test]
    fn x_uses_v3_weights_nfc_emoji_and_url_shortening() {
        let accent = thread_value("Short post 👩‍💻 e\u{301}", &[]);
        assert_eq!(accent["posts"][0]["body"], "Short post 👩‍💻 é");
        assert_eq!(accent["posts"][0]["count"], 15);
        assert_eq!(accent["posts"][0]["graphemes"], 14);
        assert_eq!(accent["posts"][0]["text"], accent["posts"][0]["body"]);
        let out = thread_value("https://example.com/this-is-a-long-path?q=abcdef 👨‍👩‍👧‍👦", &[]);
        assert_eq!(out["posts"][0]["count"], 26);
        assert_eq!(thread_value("example.com", &[])["posts"][0]["count"], 23);
        assert_eq!(
            thread_value("example.com https://example.org/long/path 👩‍💻", &[])["posts"][0]["count"],
            50
        );
        assert_eq!(thread_value("你", &[])["posts"][0]["count"], 2);
        // v3 keeps runic at weight two; do not accidentally opt into v4.
        assert_eq!(thread_value("ᚠ", &[])["posts"][0]["count"], 2);
    }
    #[test]
    fn recognized_urls_remain_atomic_when_posts_split() {
        let url = "https://example.com/this-is-a-long-path?q=abcdef";
        let source = format!("{} {url} {}", "x".repeat(260), "y".repeat(40));
        let out = thread_value(&source, &[]);
        let posts = out["posts"].as_array().expect("posts");
        assert!(posts.len() > 1);
        assert_eq!(
            posts
                .iter()
                .filter(|p| p["body"].as_str().expect("body").contains(url))
                .count(),
            1
        );
        assert_eq!(
            posts
                .iter()
                .map(|p| p["body"].as_str().expect("body"))
                .collect::<String>(),
            source
        );
        assert!(
            posts
                .iter()
                .all(|p| p["count"].as_u64().is_some_and(|n| n <= 280))
        );
    }
    #[test]
    fn mastodon_discounts_http_urls_and_remote_handles_only() {
        let out = thread_value(
            "@alice@example.com https://example.com/a-long-path",
            &[("platform", "Mastodon")],
        );
        assert_eq!(out["counting"], "Mastodon characters");
        assert_eq!(out["posts"][0]["count"], 30);
        assert_eq!(
            thread_value("example.com", &[("platform", "Mastodon")])["posts"][0]["count"],
            11
        );
        assert_eq!(
            thread_value("👨‍👩‍👧‍👦", &[("platform", "Mastodon")])["posts"][0]["count"],
            1
        );
    }
    #[test]
    fn mastodon_never_discounts_partial_unicode_handles_or_word_suffixes() {
        for input in [
            "@alice@例え.テスト",
            "@alice@example.comé",
            "@alice@example.com\u{301}",
            "@alice@example.com.例え",
            "文@alice@example.com",
        ] {
            let out = thread_value(input, &[("platform", "Mastodon")]);
            assert_eq!(out["posts"][0]["body"], input);
            assert_eq!(out["posts"][0]["count"], input.graphemes(true).count());
        }
        let oversized_host = format!("@alice@{}", "a".repeat(254));
        assert_eq!(
            thread_value(&oversized_host, &[("platform", "Mastodon")])["posts"][0]["count"],
            261
        );
        assert_eq!(
            thread_value("(@alice@example.com).", &[("platform", "Mastodon")])["posts"][0]["count"],
            9
        );
    }
    #[test]
    fn sms_counts_extension_septets_and_whole_message_unicode_encoding() {
        let out = thread_value("\u{000c}^{}\\[~]|€", &[("platform", "SMS")]);
        assert_eq!(out["counting"], "GSM-7 septets");
        assert_eq!(out["limit"], 160);
        assert_eq!(out["posts"][0]["count"], 20);
        let unicode = thread_value("A😀", &[("platform", "SMS")]);
        assert_eq!(unicode["counting"], "UTF-16 code units");
        assert_eq!(unicode["limit"], 70);
        assert_eq!(unicode["posts"][0]["count"], 3);
        assert_eq!(thread_value("é", &[("platform", "SMS")])["limit"], 160);
        assert_eq!(
            thread_value("e\u{301}", &[("platform", "SMS")])["limit"],
            70
        );
        let source = format!("{}😀", "A".repeat(75));
        let split = thread_value(&source, &[("platform", "SMS"), ("numbering", "None")]);
        assert_eq!(split["posts"][0]["count"], 70);
        assert_eq!(split["posts"][1]["count"], 7);
    }
    #[test]
    fn oversized_single_cluster_is_rejected_without_cutting_it() {
        let input = format!("a{}", "\u{301}".repeat(400));
        assert!(crate::run("thread-splitter", &input, &Parameters::new()).is_err());
        let out = thread_value(&input, &[("platform", "Custom"), ("limit", "20")]);
        assert_eq!(out["posts"][0]["body"], input);
        assert_eq!(out["posts"][0]["count"], 1);
    }
    #[test]
    fn parser_work_budget_has_exact_edges_and_preserves_ordinary_text() {
        let mut work = MAX_PARSER_WORK;
        charge_parser_work(&"a".repeat(4096), &mut work).expect("exact work cap");
        assert_eq!(work, 0);
        assert!(charge_parser_work("b", &mut work).is_err());
        let mut work = MAX_PARSER_WORK;
        assert!(charge_parser_work(&"a".repeat(4097), &mut work).is_err());
        let mut work = MAX_PARSER_WORK;
        charge_parser_work(&"ordinary words ".repeat(60_000), &mut work)
            .expect("long spaced text fits work budget");
        let plain = "a".repeat(5000);
        let out = thread_value(&plain, &[("numbering", "None")]);
        assert_eq!(
            out["posts"]
                .as_array()
                .expect("posts")
                .iter()
                .map(|p| p["body"].as_str().expect("body"))
                .collect::<String>(),
            plain
        );
    }
    #[test]
    fn pathological_url_and_non_url_parser_paths_fail_before_scanning() {
        let hostile = format!("{}. #real", "a".repeat(8192));
        for id in [
            "caption-formatter",
            "line-break-formatter",
            "thread-splitter",
        ] {
            let error = crate::run(id, &hostile, &Parameters::new()).expect_err("work cap");
            assert!(error.contains("parsing work limit"), "{id}: {error}");
        }
        let mastodon = format!("{}. @alice", "a".repeat(8192));
        assert!(
            crate::run(
                "thread-splitter",
                &mastodon,
                &Parameters::from([("platform".into(), "Mastodon".into())])
            )
            .expect_err("mention parser cap")
            .contains("parsing work limit")
        );
        let cluster = format!("a{}", "\u{301}".repeat(4096));
        assert!(
            crate::run("thread-splitter", &cluster, &Parameters::new())
                .expect_err("parse false cap")
                .contains("parsing work limit")
        );
        for id in ["caption-formatter", "line-break-formatter"] {
            assert_eq!(run(id, &hostile, &[("move_hashtags", "No")]).text, hostile);
        }
        assert_eq!(
            thread_value(&cluster, &[("platform", "Custom")])["posts"][0]["count"],
            1
        );
    }
    #[test]
    fn invalid_options_bounds_and_too_many_posts_are_rejected() {
        for (id, key, value) in [
            ("hashtag-formatter", "max_tags", "0"),
            ("hashtag-formatter", "max_tags", "101"),
            ("thread-splitter", "limit", "19"),
            ("thread-splitter", "limit", "10001"),
            ("thread-splitter", "limit", "1e3"),
        ] {
            let mut params = Parameters::from([(key.to_owned(), value.to_owned())]);
            if id == "thread-splitter" {
                params.insert("platform".into(), "Custom".into());
            }
            assert!(crate::run(id, "x", &params).is_err());
        }
        assert!(
            crate::run(
                "thread-splitter",
                &"x".repeat(20_001),
                &Parameters::from([
                    ("platform".into(), "Custom".into()),
                    ("limit".into(), "20".into()),
                    ("numbering".into(), "None".into())
                ])
            )
            .is_err()
        );
        assert!(
            crate::run(
                "caption-formatter",
                "x",
                &Parameters::from([("trim_lines".into(), "Maybe".into())])
            )
            .is_err()
        );
        assert!(
            crate::run(
                "caption-formatter",
                "x",
                &Parameters::from([("bogus".into(), "Yes".into())])
            )
            .is_err()
        );
    }
}
