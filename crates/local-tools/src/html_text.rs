//! Text extraction from HTML tokens; never a renderer or a sanitization API.
use crate::{Field, FieldKind, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter};
use html5ever::tokenizer::{
    BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, states::RawKind,
};
use std::cell::RefCell;

pub const TOOLS: &[Tool] = &[Tool {
    id: "strip-html-tags",
    name: "HTML to plain text",
    category: "Text",
    description: "Extract text and decode HTML entities. Excludes head, script, style and template contents. Does not evaluate CSS visibility or run scripts.",
    input_label: "HTML source",
    input_hint: "<p>Hello <strong>world</strong>.</p>",
    fields: &[
        Field {
            key: "whitespace",
            label: "Whitespace",
            default: "Readable lines",
            kind: FieldKind::Choice(&["Readable lines", "Single line", "Preserve text"]),
        },
        Field {
            key: "images",
            label: "Images",
            default: "Include alt text",
            kind: FieldKind::Choice(&["Include alt text", "Omit"]),
        },
    ],
}];

const MAX_TOKENS: usize = 200_000;
const MAX_ATTRIBUTES: usize = 128;

// html5ever compares duplicate attributes before emitting a tag. Preflight
// every tag-like opener, including malformed comments and end tags, using the
// HTML attribute delimiters. It is deliberately conservative in raw/comment
// text; it never supplies extraction semantics. A shared scan budget prevents
// overlapping fake openers from turning this preflight itself quadratic.
fn preflight(input: &str) -> Result<(), String> {
    #[derive(Clone, Copy)]
    enum State {
        Name,
        Before,
        Attribute,
        After,
        Value,
        Quoted(u8),
        Unquoted,
    }
    let bytes = input.as_bytes();
    let mut work = 0usize;
    for (opening, _) in input.match_indices('<') {
        let mut pos = opening + 1;
        if bytes.get(pos) == Some(&b'/') {
            pos += 1;
        }
        if !bytes.get(pos).is_some_and(u8::is_ascii_alphabetic) {
            continue;
        }
        let name_start = pos;
        let mut state = State::Name;
        let mut attrs = 0usize;
        while let Some(&ch) = bytes.get(pos) {
            work += 1;
            if work > 4 * crate::MAX_INPUT_BYTES {
                return Err(
                    "HTML exceeds the markup preflight work limit. Use a smaller input.".into(),
                );
            }
            let space = matches!(ch, b' ' | b'\t' | b'\n' | b'\r' | 0x0c);
            let mut again = false;
            match state {
                State::Name => {
                    if space || ch == b'/' || ch == b'>' {
                        if pos - name_start > 128 {
                            return Err("HTML tag names must not exceed 128 bytes.".into());
                        }
                        state = State::Before;
                        again = true;
                    } else if pos - name_start >= 128 {
                        return Err("HTML tag names must not exceed 128 bytes.".into());
                    }
                }
                State::Before => {
                    if ch == b'>' {
                        break;
                    }
                    if !space && ch != b'/' {
                        attrs += 1;
                        if attrs > MAX_ATTRIBUTES {
                            return Err(
                                "HTML tag-like sequences must not exceed 128 attributes.".into()
                            );
                        }
                        state = State::Attribute;
                    }
                }
                State::Attribute => {
                    if space {
                        state = State::After;
                    } else if ch == b'=' {
                        state = State::Value;
                    } else if ch == b'/' || ch == b'>' {
                        state = State::Before;
                        again = true;
                    }
                }
                State::After => {
                    if ch == b'=' {
                        state = State::Value;
                    } else if !space {
                        state = State::Before;
                        again = true;
                    }
                }
                State::Value => {
                    if matches!(ch, b'\'' | b'"') {
                        state = State::Quoted(ch);
                    } else if ch == b'>' {
                        break;
                    } else if !space {
                        state = State::Unquoted;
                    }
                }
                State::Quoted(quote) => {
                    if ch == quote {
                        state = State::Before;
                    }
                }
                State::Unquoted => {
                    if ch == b'>' {
                        break;
                    }
                    if space {
                        state = State::Before;
                    }
                }
            }
            if !again {
                pos += 1;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Whitespace {
    Lines,
    Single,
    Preserve,
}

struct Extractor {
    text: String,
    whitespace: Whitespace,
    images: bool,
    pending: Option<char>,
    head: bool,
    templates: usize,
    excluded_raw: Option<String>,
    tokens: usize,
    error: Option<String>,
}

impl Extractor {
    fn append(&mut self, text: &str) {
        if self.error.is_some() {
            return;
        }
        if self.text.len().saturating_add(text.len()) > MAX_OUTPUT_BYTES {
            self.error = Some("Result exceeds the 4 MiB limit. Use a smaller input.".into());
        } else {
            self.text.push_str(text);
        }
    }

    fn characters(&mut self, text: &str) {
        if self.head || self.templates > 0 || self.excluded_raw.is_some() {
            return;
        }
        if self.whitespace == Whitespace::Preserve {
            self.append(text);
            return;
        }
        for ch in text.chars() {
            if matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{000c}') {
                self.pending.get_or_insert(' ');
            } else {
                if let Some(separator) = self.pending.take()
                    && !self.text.is_empty()
                {
                    self.append(if separator == '\n' { "\n" } else { " " });
                }
                self.append(ch.encode_utf8(&mut [0; 4]));
            }
        }
    }

    fn boundary(&mut self, block: bool) {
        if self.whitespace != Whitespace::Preserve {
            if block && self.whitespace == Whitespace::Lines {
                self.pending = Some('\n');
            } else {
                self.pending.get_or_insert(' ');
            }
        }
    }
}

fn block_element(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "article"
            | "aside"
            | "blockquote"
            | "br"
            | "caption"
            | "dd"
            | "details"
            | "dialog"
            | "div"
            | "dl"
            | "dt"
            | "fieldset"
            | "figcaption"
            | "figure"
            | "footer"
            | "form"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "hgroup"
            | "hr"
            | "li"
            | "main"
            | "menu"
            | "nav"
            | "ol"
            | "p"
            | "pre"
            | "section"
            | "summary"
            | "table"
            | "tbody"
            | "tfoot"
            | "thead"
            | "tr"
            | "ul"
    )
}

struct Sink(RefCell<Extractor>);

impl TokenSink for Sink {
    type Handle = ();

    fn process_token(&self, token: Token, _line_number: u64) -> TokenSinkResult<()> {
        let mut state = self.0.borrow_mut();
        state.tokens += 1;
        if state.tokens > MAX_TOKENS {
            state.error.get_or_insert_with(|| {
                "HTML exceeds the 200,000-token limit. Use a smaller input.".into()
            });
        }
        match token {
            Token::CharacterTokens(text) => state.characters(&text),
            Token::NullCharacterToken => state.characters("\u{fffd}"),
            Token::TagToken(tag) => {
                let name: &str = tag.name.as_ref();
                let start = tag.kind == TagKind::StartTag;
                match (name, start) {
                    ("head", true) if state.templates == 0 => state.head = true,
                    ("head", false) | ("body", true) if state.templates == 0 => state.head = false,
                    ("template", true) => state.templates += 1,
                    ("template", false) => state.templates = state.templates.saturating_sub(1),
                    ("script" | "style", true) => state.excluded_raw = Some(name.to_owned()),
                    (_, false) if state.excluded_raw.as_deref() == Some(name) => {
                        state.excluded_raw = None
                    }
                    _ => {}
                }
                if !state.head && state.templates == 0 && state.excluded_raw.is_none() {
                    if block_element(name) {
                        state.boundary(true);
                    } else if matches!(name, "td" | "th") {
                        state.boundary(false);
                    }
                    if start
                        && name == "img"
                        && state.images
                        && let Some(alt) = tag.attrs.iter().find(|attr| &*attr.name.local == "alt")
                    {
                        state.characters(&alt.value);
                    }
                }
                // HTML void-element rules apply: a slash on script/textarea does
                // not make it self-closing. All content is inert throughout.
                if start {
                    return match name {
                        "script" => TokenSinkResult::RawData(RawKind::ScriptData),
                        "style" | "xmp" | "iframe" | "noembed" | "noframes" => {
                            TokenSinkResult::RawData(RawKind::Rawtext)
                        }
                        "textarea" | "title" => TokenSinkResult::RawData(RawKind::Rcdata),
                        "plaintext" => TokenSinkResult::Plaintext,
                        _ => TokenSinkResult::Continue,
                    };
                }
            }
            // Parse errors use HTML's tolerant token recovery, not invented text.
            Token::CommentToken(_)
            | Token::DoctypeToken(_)
            | Token::ParseError(_)
            | Token::EOFToken => {}
        }
        TokenSinkResult::Continue
    }
}

pub fn run(_id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    preflight(input)?;
    let whitespace = match parameter(params, "whitespace", "Readable lines") {
        "Readable lines" => Whitespace::Lines,
        "Single line" => Whitespace::Single,
        "Preserve text" => Whitespace::Preserve,
        _ => return Err("Choose a valid whitespace mode.".into()),
    };
    let images = match parameter(params, "images", "Include alt text") {
        "Include alt text" => true,
        "Omit" => false,
        _ => return Err("Choose a valid image mode.".into()),
    };
    let tokenizer = Tokenizer::new(
        Sink(RefCell::new(Extractor {
            text: String::new(),
            whitespace,
            images,
            pending: None,
            head: false,
            templates: 0,
            excluded_raw: None,
            tokens: 0,
            error: None,
        })),
        Default::default(),
    );
    let queue = BufferQueue::default();
    queue.push_back(input.into());
    let _ = tokenizer.feed(&queue);
    tokenizer.end();
    let state = tokenizer.sink.0.into_inner();
    match state.error {
        Some(error) => Err(error),
        None => Ok(Output::text(state.text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn extract(input: &str, mode: &str) -> String {
        run(
            "strip-html-tags",
            input,
            &Parameters::from([("whitespace".into(), mode.into())]),
        )
        .unwrap()
        .text
    }

    #[test]
    fn html_text_respects_blocks_inline_edges_and_table_cells() {
        assert_eq!(
            extract(
                "<p> Hello <b>world</b>! </p><p>Next<br>line</p>",
                "Readable lines"
            ),
            "Hello world!\nNext\nline"
        );
        assert_eq!(
            extract(
                "<table><tr><td>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
                "Readable lines"
            ),
            "A B\nC D"
        );
        assert_eq!(extract("a<b>b</b>c", "Readable lines"), "abc");
    }

    #[test]
    fn html_text_uses_full_entity_and_quoted_attribute_tokenization() {
        assert_eq!(
            extract(
                "<p title='a > b'>&NotEqualTilde; &#x1F30D; &amp;nbsp; &unknown;</p>",
                "Readable lines"
            ),
            "≂\u{338} 🌍 &nbsp; &unknown;"
        );
        assert_eq!(extract("a&nbsp; b\0c", "Single line"), "a\u{a0} b\u{fffd}c");
    }

    #[test]
    fn html_text_excludes_noncontent_and_handles_raw_states() {
        assert_eq!(
            extract(
                "<head><title>Title</title><style>x</style></head><p>A<script>if(a<b){x()}</script><template>no<template>nested</template>no</template>B</p>",
                "Readable lines"
            ),
            "AB"
        );
        assert_eq!(
            extract("before<script/>not shown<p>still script", "Readable lines"),
            "before"
        );
        assert_eq!(
            extract(
                "<textarea>&amp;<b>x</b></textarea><xmp>&amp;<b>x</b></xmp>",
                "Readable lines"
            ),
            "&<b>x</b>&amp;<b>x</b>"
        );
        assert_eq!(
            extract("<plaintext>a<b>x</b>&amp;", "Readable lines"),
            "a<b>x</b>&amp;"
        );
    }

    #[test]
    fn html_text_template_head_and_body_tags_cannot_change_outer_exclusion() {
        assert_eq!(
            extract(
                "Before<template><head>hidden</template>After",
                "Readable lines"
            ),
            "BeforeAfter"
        );
        assert_eq!(
            extract(
                "<head><template></head><body>hidden</template>still hidden</head>Visible",
                "Readable lines"
            ),
            "Visible"
        );
    }

    #[test]
    fn html_text_modes_keep_explicit_whitespace_and_image_policy() {
        let html = "  <p>A\r\n B</p><p>C</p>  ";
        assert_eq!(extract(html, "Preserve text"), "  A\n BC  ");
        assert_eq!(extract(html, "Single line"), "A B C");
        assert_eq!(
            extract("a<img alt='diagram &amp; icon'>b", "Readable lines"),
            "adiagram & iconb"
        );
        let options = Parameters::from([("images".into(), "Omit".into())]);
        assert_eq!(
            run("strip-html-tags", "a<img alt='x'>b", &options)
                .unwrap()
                .text,
            "ab"
        );
    }

    #[test]
    fn html_text_limit_returns_error_instead_of_partial_text() {
        assert!(
            run(
                "strip-html-tags",
                &"<b></b>".repeat(MAX_TOKENS / 2 + 1),
                &Parameters::new()
            )
            .is_err()
        );
        let mut sink = Extractor {
            text: "x".repeat(MAX_OUTPUT_BYTES),
            whitespace: Whitespace::Preserve,
            images: false,
            pending: None,
            head: false,
            templates: 0,
            excluded_raw: None,
            tokens: 0,
            error: None,
        };
        sink.characters("a");
        assert!(sink.error.is_some());
        assert_eq!(sink.text.len(), MAX_OUTPUT_BYTES);
    }

    #[test]
    fn html_text_rejects_attribute_bombs_before_html5_duplicate_scans() {
        let attrs = (0..100_000).map(|i| format!(" a{i}")).collect::<String>();
        let hostile = format!("<p{attrs}>ok");
        assert!(hostile.len() < crate::MAX_INPUT_BYTES);
        assert!(preflight(&hostile).unwrap_err().contains("128 attributes"));
        assert!(preflight(&hostile.replacen("<p", "</p", 1)).is_err());
        assert!(preflight(&format!("<!--x--!>{hostile}")).is_err());
        assert!(preflight(&format!("</{}>", "a".repeat(129))).is_err());
        assert!(preflight(&format!("<p {}>", "a='x'".repeat(129))).is_err());
        let allowed = (0..128)
            .map(|i| format!(" a{i}='value>text'"))
            .collect::<String>();
        assert_eq!(extract(&format!("<p{allowed}>ok"), "Readable lines"), "ok");
        assert!(preflight(&format!("<p{allowed} extra>ok")).is_err());
        assert!(preflight(&format!("<script>{hostile}</script>")).is_err());
        assert!(preflight(&format!("<plaintext>{hostile}")).is_err());
    }
}
