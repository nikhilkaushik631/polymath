//! Bounded CommonMark link inventory. Destinations remain inert strings: no network,
//! filesystem access, HTML execution, URL validation or relative-path resolution.
//! Raw HTML links, bare-URL extensions and unresolved references are not links in
//! this contract. Effective reference definitions are reported even when unused.
//! Parser 0.13.6 privately limits resolved-reference URL+title expansion to
//! max(input UTF-8 bytes, 100,000) and then silently treats later uses as text.
//! We mirror that fuel and fail conservatively on exhaustion, even when the
//! last reference might have been the last use, instead of reporting a partial
//! inventory. The independent 2 MiB extracted-string cap also covers label/alt
//! text replicated by nested images. See pulldown-cmark src/parse.rs
//! new_with_broken_link_callback and fetch_link_type_url_title.
use crate::{Field, FieldKind, MAX_INPUT_BYTES, Output, Parameters, Tool, parameter};
use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};
use serde::Serialize;
use std::{collections::BTreeSet, ops::Range};

const MAX_RECORDS: usize = 10_000;
const MAX_FIELD_BYTES: usize = 64 * 1024;
const MAX_EXTRACTED_BYTES: usize = 2 * 1024 * 1024;
const MAX_LINK_DEPTH: usize = 64;

pub static TOOLS: &[Tool] = &[Tool {
    id: "markdown-link-extractor",
    name: "Markdown Link Extractor",
    category: "Text",
    description: "Extract CommonMark links, images, autolinks and resolved references, with visible text and UTF-8 byte positions. JSON also lists effective reference definitions. Code and raw HTML links are excluded; URLs are never opened. Limit: 10,000 records and 64 KiB per field. Large reference expansions are rejected rather than partially listed.",
    input_label: "Markdown",
    input_hint: "[Read more](https://example.com \"Title\")",
    fields: &[
        Field {
            key: "filter",
            label: "Include",
            default: "All",
            kind: FieldKind::Choice(&["All", "Links", "Images"]),
        },
        Field {
            key: "duplicates",
            label: "Duplicates",
            default: "Keep",
            kind: FieldKind::Choice(&["Keep", "Unique destination"]),
        },
        Field {
            key: "format",
            label: "Output format",
            default: "JSON",
            kind: FieldKind::Choice(&["JSON", "URL lines"]),
        },
    ],
}];

#[derive(Serialize)]
struct Source {
    start_byte: usize,
    end_byte: usize,
}
impl From<Range<usize>> for Source {
    fn from(range: Range<usize>) -> Self {
        Self {
            start_byte: range.start,
            end_byte: range.end,
        }
    }
}

#[derive(Serialize)]
struct Item {
    kind: &'static str,
    syntax: &'static str,
    text: String,
    destination: String,
    title: String,
    reference: Option<String>,
    source: Source,
}

#[derive(Serialize)]
struct Definition {
    label: String,
    destination: String,
    title: String,
    source: Source,
}

#[derive(Serialize)]
struct Report {
    count: usize,
    items: Vec<Item>,
    reference_definitions: Vec<Definition>,
}

#[derive(Default)]
struct Budget {
    records: usize,
    bytes: usize,
}
impl Budget {
    fn record(&mut self) -> Result<(), String> {
        if self.records >= MAX_RECORDS {
            return Err("Markdown exceeds the 10,000 link/reference limit.".into());
        }
        self.records += 1;
        Ok(())
    }
    fn reserve(&mut self, bytes: usize) -> Result<(), String> {
        if self.bytes.saturating_add(bytes) > MAX_EXTRACTED_BYTES {
            return Err("Markdown exceeds the 2 MiB extracted-text limit.".into());
        }
        self.bytes += bytes;
        Ok(())
    }
    fn copy(&mut self, text: &str) -> Result<String, String> {
        let mut copied = String::new();
        self.extend(&mut copied, text)?;
        Ok(copied)
    }
    fn extend(&mut self, target: &mut String, text: &str) -> Result<(), String> {
        if target.len().saturating_add(text.len()) > MAX_FIELD_BYTES {
            return Err("Markdown exceeds the 64 KiB field limit.".into());
        }
        self.reserve(text.len())?;
        target.push_str(text);
        Ok(())
    }
    fn label(&mut self, text: &str) -> Result<String, String> {
        if text.len() > MAX_FIELD_BYTES {
            return Err("Markdown exceeds the 64 KiB field limit.".into());
        }
        let mut normalized = String::new();
        for part in text.split_ascii_whitespace() {
            if !normalized.is_empty() {
                self.extend(&mut normalized, " ")?;
            }
            self.extend(&mut normalized, part)?;
        }
        Ok(normalized)
    }
}

fn syntax(link_type: LinkType) -> (&'static str, bool) {
    match link_type {
        LinkType::Inline => ("inline", false),
        LinkType::Reference | LinkType::ReferenceUnknown => ("reference", true),
        LinkType::Collapsed | LinkType::CollapsedUnknown => ("collapsed", true),
        LinkType::Shortcut | LinkType::ShortcutUnknown => ("shortcut", true),
        LinkType::Autolink => ("autolink", false),
        LinkType::Email => ("email", false),
        // Extensions are disabled. Keep exhaustive handling if a caller changes that.
        LinkType::WikiLink { .. } => ("wikilink", false),
    }
}

fn full_link_range(
    input: &str,
    mut range: Range<usize>,
    link_type: LinkType,
) -> Result<Range<usize>, String> {
    // pulldown-cmark 0.13.6 reports only [label] for a collapsed reference,
    // although it consumes the following []. Include those bytes in our full
    // source-syntax contract; never extend unrelated shortcut references.
    if link_type == LinkType::Collapsed {
        let tail = input
            .get(range.end..)
            .ok_or("Invalid Markdown link range.")?;
        if !tail.starts_with("[]") {
            return Err("Invalid Markdown collapsed-reference range.".into());
        }
        range.end += 2;
    }
    Ok(range)
}

fn extract(input: &str) -> Result<Report, String> {
    let parser = Parser::new(input);
    let mut budget = Budget::default();
    let mut definitions = Vec::new();
    for (label, definition) in parser.reference_definitions().iter() {
        budget.record()?;
        let mut range = definition.span.clone();
        let raw = input
            .get(range.clone())
            .ok_or("Invalid Markdown definition range.")?;
        range.end = range.start
            + raw
                .trim_end_matches(|c: char| c.is_ascii_whitespace())
                .len();
        definitions.push(Definition {
            label: budget.label(label)?,
            destination: budget.copy(&definition.dest)?,
            title: budget.copy(definition.title.as_deref().unwrap_or(""))?,
            source: range.into(),
        });
    }
    definitions.sort_by_key(|definition| definition.source.start_byte);
    let mut items: Vec<Item> = Vec::new();
    let mut active: Vec<usize> = Vec::new();
    let mut reference_fuel = input.len().max(100_000);
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag @ (Tag::Link { .. } | Tag::Image { .. })) => {
                let kind = if matches!(tag, Tag::Image { .. }) {
                    "image"
                } else {
                    "link"
                };
                let (Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) = tag
                else {
                    return Err("Unexpected Markdown link event.".into());
                };
                if active.len() >= MAX_LINK_DEPTH {
                    return Err("Markdown link/image nesting exceeds 64 levels.".into());
                }
                budget.record()?;
                let (syntax, referenced) = syntax(link_type);
                if referenced {
                    // The parser spends exactly decoded URL bytes + title bytes
                    // on each resolved reference, before emitting this event.
                    reference_fuel =
                        reference_fuel.saturating_sub(dest_url.len().saturating_add(title.len()));
                    if reference_fuel == 0 {
                        return Err("Markdown reaches the reference-expansion safety limit (decoded URL and title bytes). Shorten repeated reference destinations or split the document; no partial inventory was returned.".into());
                    }
                }
                let mut destination = String::new();
                if link_type == LinkType::Email {
                    budget.extend(&mut destination, "mailto:")?;
                }
                budget.extend(&mut destination, &dest_url)?;
                let item = Item {
                    kind,
                    syntax,
                    text: String::new(),
                    destination,
                    title: budget.copy(&title)?,
                    reference: if referenced {
                        Some(budget.label(&id)?)
                    } else {
                        None
                    },
                    source: full_link_range(input, range, link_type)?.into(),
                };
                active.push(items.len());
                items.push(item);
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if active.pop().is_none() {
                    return Err("Unbalanced Markdown link events.".into());
                }
            }
            Event::Text(text) | Event::Code(text) => {
                for &index in &active {
                    let item = items.get_mut(index).ok_or("Invalid Markdown link state.")?;
                    budget.extend(&mut item.text, &text)?;
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                for &index in &active {
                    let item = items.get_mut(index).ok_or("Invalid Markdown link state.")?;
                    budget.extend(&mut item.text, "\n")?;
                }
            }
            // HTML events are not interpreted. Fenced/indented code emits text
            // outside link events, and a code span inside a link is label text.
            _ => {}
        }
    }
    if !active.is_empty() {
        return Err("Unbalanced Markdown link events.".into());
    }
    Ok(Report {
        count: items.len(),
        items,
        reference_definitions: definitions,
    })
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This tool is unavailable.")?;
    if params
        .keys()
        .any(|key| !tool.fields.iter().any(|field| field.key == key))
    {
        return Err("This utility does not recognize one of the supplied options.".into());
    }
    let bytes = params
        .values()
        .try_fold(input.len(), |sum, value| sum.checked_add(value.len()));
    if bytes.is_none_or(|bytes| bytes > MAX_INPUT_BYTES) {
        return Err("Input is too large. Use at most 1 MiB across the input and options.".into());
    }
    for field in tool.fields {
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    let filter = parameter(params, "filter", "All");
    let unique = parameter(params, "duplicates", "Keep") == "Unique destination";
    let mut report = extract(input)?;
    report.items.retain(|item| {
        filter == "All"
            || filter == "Links" && item.kind == "link"
            || filter == "Images" && item.kind == "image"
    });
    if unique {
        // At most 10,000 borrowed keys; no second copy of potentially long URLs.
        let mut seen = BTreeSet::new();
        let keep: Vec<_> = report
            .items
            .iter()
            .map(|item| seen.insert(item.destination.as_str()))
            .collect();
        drop(seen);
        let mut keep = keep.into_iter();
        report.items.retain(|_| keep.next().unwrap_or(false));
    }
    report.count = report.items.len();
    if parameter(params, "format", "JSON") == "URL lines" {
        let mut text = String::new();
        for (index, item) in report.items.iter().enumerate() {
            if index != 0 {
                text.push('\n');
            }
            // A decoded Markdown destination can contain entity-encoded newlines.
            // Reject ambiguous line output, preserving those strings in JSON.
            if item.destination.contains(['\r', '\n']) {
                return Err("A destination contains a line break. Choose JSON output.".into());
            }
            text.push_str(&item.destination);
        }
        Ok(Output::text(text))
    } else {
        let value = serde_json::to_value(report).map_err(|error| error.to_string())?;
        Output::json(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn output(input: &str, params: &[(&str, &str)]) -> Output {
        run(
            "markdown-link-extractor",
            input,
            &params
                .iter()
                .map(|(key, value)| ((*key).into(), (*value).into()))
                .collect(),
        )
        .unwrap()
    }
    fn report(input: &str) -> Value {
        serde_json::from_str(&output(input, &[]).text).unwrap()
    }
    fn items(input: &str) -> Vec<Value> {
        report(input)["items"].as_array().unwrap().clone()
    }

    #[test]
    fn nested_formatting_images_code_labels_and_utf8_positions() {
        let input = "é [**bold** ![small *alt*](a.png) `code`](target \"Title\")";
        let entries = items(input);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0],
            json!({"kind":"link","syntax":"inline","text":"bold small alt code","destination":"target","title":"Title","reference":null,"source":{"start_byte":3,"end_byte":input.len()}})
        );
        assert_eq!(entries[1]["kind"], "image");
        assert_eq!(entries[1]["text"], "small alt");
        let start = entries[1]["source"]["start_byte"].as_u64().unwrap() as usize;
        let end = entries[1]["source"]["end_byte"].as_u64().unwrap() as usize;
        assert_eq!(&input[start..end], "![small *alt*](a.png)");
    }

    #[test]
    fn escapes_entities_balanced_parentheses_and_inert_destinations() {
        let entries = items(
            r#"[a \[b\] &amp; c](path/a\(b\)?x=1&amp;y=2 "t &quot;q&quot;") [inert](javascript:alert(1))"#,
        );
        assert_eq!(entries[0]["text"], "a [b] & c");
        assert_eq!(entries[0]["destination"], "path/a(b)?x=1&y=2");
        assert_eq!(entries[0]["title"], "t \"q\"");
        assert_eq!(entries[1]["destination"], "javascript:alert(1)");
    }

    #[test]
    fn effective_references_are_resolved_and_unused_definitions_retained() {
        let input = "[Use][ID] [ID][] [ID] ![alt][id]\n\n[ID]: /first \"title\"\n[id]: /ignored\n[Unused]: /other\n";
        let data = report(input);
        let entries = data["items"].as_array().unwrap();
        assert_eq!(entries.len(), 4);
        assert_eq!(
            entries
                .iter()
                .map(|item| item["syntax"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["reference", "collapsed", "shortcut", "reference"]
        );
        assert!(
            entries
                .iter()
                .all(|item| item["destination"] == "/first" && item["title"] == "title")
        );
        let definitions = data["reference_definitions"].as_array().unwrap();
        assert_eq!(definitions.len(), 2);
        assert_eq!(definitions[0]["label"], "ID");
        assert_eq!(definitions[1]["label"], "Unused");
        for (definition, expected) in definitions
            .iter()
            .zip(["[ID]: /first \"title\"", "[Unused]: /other"])
        {
            let start = definition["source"]["start_byte"].as_u64().unwrap() as usize;
            let end = definition["source"]["end_byte"].as_u64().unwrap() as usize;
            assert_eq!(&input[start..end], expected);
        }
    }

    #[test]
    fn collapsed_link_and_image_spans_include_empty_reference_brackets() {
        let input = "[guide][] ![guide][] [guide]\n\n[guide]: /docs";
        let entries = items(input);
        assert_eq!(entries.len(), 3);
        for (item, expected) in entries.iter().zip(["[guide][]", "![guide][]", "[guide]"]) {
            let start = item["source"]["start_byte"].as_u64().unwrap() as usize;
            let end = item["source"]["end_byte"].as_u64().unwrap() as usize;
            assert_eq!(&input[start..end], expected);
        }
        assert_eq!(entries[0]["source"], json!({"start_byte":0,"end_byte":9}));
        assert_eq!(entries[1]["source"], json!({"start_byte":10,"end_byte":20}));
        assert_eq!(entries[2]["source"], json!({"start_byte":21,"end_byte":28}));
    }

    #[test]
    fn reference_case_whitespace_and_multiline_titles_preserve_source() {
        let input = "[use][MiXeD  Name]\n\n[MiXeD Name]: /target\n  \"two\nlines\"\n";
        let data = report(input);
        assert_eq!(data["items"][0]["reference"], "MiXeD Name");
        assert_eq!(data["items"][0]["title"], "two\nlines");
        let definition = &data["reference_definitions"][0];
        assert_eq!(definition["label"], "MiXeD Name");
        assert_eq!(
            &input[definition["source"]["start_byte"].as_u64().unwrap() as usize
                ..definition["source"]["end_byte"].as_u64().unwrap() as usize],
            "[MiXeD Name]: /target\n  \"two\nlines\""
        );
    }

    #[test]
    fn autolinks_email_and_breaks_have_explicit_text_semantics() {
        let entries = items("<https://example.com/a?x=1&y=2> <me@example.com> [a\nb  \nc](x)");
        assert_eq!(entries[0]["syntax"], "autolink");
        assert_eq!(entries[1]["syntax"], "email");
        assert_eq!(entries[1]["destination"], "mailto:me@example.com");
        assert_eq!(entries[1]["text"], "me@example.com");
        assert_eq!(entries[2]["text"], "a\nb\nc");
    }

    #[test]
    fn code_raw_html_unresolved_references_and_bare_urls_are_excluded() {
        let input = "`[code](x)`\n\n```md\n[fenced](y)\n```\n\n    [indented](z)\n\n<a href=\"hidden\">html</a> <img src=\"hidden.png\">\n\n[unresolved] https://example.com\n\n[<b>shown</b>](kept)";
        let entries = items(input);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["destination"], "kept");
        assert_eq!(entries[0]["text"], "shown");
    }

    #[test]
    fn filter_then_unique_destination_keeps_first_source_occurrence() {
        let input = "[link](same) ![image](same) [other](Other) [again](same)";
        let result = output(input, &[("duplicates", "Unique destination")]);
        let data: Value = serde_json::from_str(&result.text).unwrap();
        assert_eq!(data["count"], 2);
        assert_eq!(data["items"][0]["kind"], "link");
        let result = output(
            input,
            &[
                ("filter", "Images"),
                ("duplicates", "Unique destination"),
                ("format", "URL lines"),
            ],
        );
        assert_eq!(result, Output::text("same"));
        assert_eq!(
            output(input, &[("filter", "Links"), ("format", "URL lines")]),
            Output::text("same\nOther\nsame")
        );
    }

    #[test]
    fn empty_and_malformed_markdown_are_valid_literal_text() {
        assert_eq!(
            report(""),
            json!({"count":0,"items":[],"reference_definitions":[]})
        );
        assert_eq!(items("[unfinished](url").len(), 0);
        assert_eq!(
            output("plain", &[("format", "URL lines")]),
            Output::text("")
        );
        assert_eq!(items("[empty]()")[0]["destination"], "");
        assert_eq!(
            output("[empty]() [other](b)", &[("format", "URL lines")]),
            Output::text("\nb")
        );
    }

    #[test]
    fn options_and_input_limits_reject_without_partial_output() {
        for (key, value) in [
            ("filter", "all"),
            ("duplicates", "Drop"),
            ("format", "CSV"),
            ("extra", "value"),
        ] {
            assert!(
                run(
                    "markdown-link-extractor",
                    "",
                    &[(key.into(), value.into())].into()
                )
                .is_err()
            );
        }
        assert!(run("other", "", &Parameters::new()).is_err());
        assert!(
            run(
                "markdown-link-extractor",
                &"x".repeat(MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .unwrap_err()
            .contains("1 MiB")
        );
        let over_field = format!("[x]({})", "a".repeat(MAX_FIELD_BYTES + 1));
        assert!(
            run("markdown-link-extractor", &over_field, &Parameters::new())
                .unwrap_err()
                .contains("64 KiB field limit")
        );
    }

    #[test]
    fn record_budget_counts_filtered_and_duplicate_occurrences() {
        let allowed = "[x](a) ".repeat(MAX_RECORDS);
        assert_eq!(report(&allowed)["count"], MAX_RECORDS);
        let excessive = allowed + "[x](a)";
        for parameters in [
            Parameters::new(),
            [
                ("filter".into(), "Images".into()),
                ("duplicates".into(), "Unique destination".into()),
            ]
            .into(),
        ] {
            assert!(
                run("markdown-link-extractor", &excessive, &parameters)
                    .unwrap_err()
                    .contains("10,000 link/reference limit")
            );
        }
    }

    #[test]
    fn repeated_large_reference_destination_cannot_amplify_unboundedly() {
        let input = format!(
            "{}\n\n[r]: {}",
            "[x][r] ".repeat(40),
            "a".repeat(MAX_FIELD_BYTES)
        );
        assert!(input.len() < MAX_INPUT_BYTES);
        let result = run("markdown-link-extractor", &input, &Parameters::new());
        assert!(
            result.is_err(),
            "Repeated references must not return a partial success."
        );
        assert!(
            result
                .err()
                .as_deref()
                .is_some_and(|error| error.contains("reference-expansion safety limit"))
        );
    }

    #[test]
    fn reference_expansion_below_fuel_is_complete_and_boundary_is_explicit() {
        let destination = "a".repeat(50_000);
        let below = format!("[x][r]\n\n[r]: {destination}");
        assert_eq!(report(&below)["count"], 1);
        let exact = format!("[x][r] [y][r]\n\n[r]: {destination}");
        assert!(exact.len() < 100_000);
        let result = run("markdown-link-extractor", &exact, &Parameters::new());
        assert!(
            result.is_err(),
            "An exhausted parser budget must be diagnosed conservatively."
        );
        assert!(
            result
                .err()
                .as_deref()
                .is_some_and(|error| error.contains("reference-expansion safety limit"))
        );
    }

    #[test]
    fn nested_alt_text_amplification_respects_independent_extracted_budget() {
        let input = format!(
            "{}{}{}",
            "![".repeat(40),
            "x".repeat(60_000),
            "](x)".repeat(40)
        );
        assert!(input.len() < MAX_INPUT_BYTES);
        let result = run("markdown-link-extractor", &input, &Parameters::new());
        assert!(result.is_err(), "Nested alt text must remain bounded.");
        assert!(
            result
                .err()
                .as_deref()
                .is_some_and(|error| error.contains("2 MiB extracted-text limit"))
        );
    }

    #[test]
    fn nested_images_are_bounded_and_alt_text_is_not_lost() {
        let allowed = format!(
            "{}alt{}",
            "![".repeat(MAX_LINK_DEPTH),
            "](x)".repeat(MAX_LINK_DEPTH)
        );
        assert_eq!(report(&allowed)["count"], MAX_LINK_DEPTH);
        let excessive = format!(
            "{}alt{}",
            "![".repeat(MAX_LINK_DEPTH + 1),
            "](x)".repeat(MAX_LINK_DEPTH + 1)
        );
        assert!(
            run("markdown-link-extractor", &excessive, &Parameters::new())
                .unwrap_err()
                .contains("64 levels")
        );
    }

    #[test]
    fn url_lines_reject_decoded_newlines_instead_of_forging_entries() {
        let input = "[x](a&#10;b)";
        assert_eq!(items(input)[0]["destination"], "a\nb");
        assert!(
            run(
                "markdown-link-extractor",
                input,
                &[("format".into(), "URL lines".into())].into()
            )
            .unwrap_err()
            .contains("line break")
        );
    }
}
