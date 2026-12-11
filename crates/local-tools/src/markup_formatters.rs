//! Bounded source-preserving CSS and HTML formatting. Never executes source.
//! CSS uses token spans; HTML5 tree context is used only to select tokenizer
//! states. Export always uses original source slices, never DOM serialization.

use crate::{Field, FieldKind, Output, Parameters, Tool};
use cssparser::{ParseError, Parser, Token};
use dom_query::{Document, NodeId};
use html5ever::tokenizer::{
    BufferQueue, TagKind, Token as HtmlToken, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use html5ever::tree_builder::{TreeBuilder, TreeBuilderOpts};
use std::cell::{Cell, RefCell};

pub const MAX_MARKUP_INPUT_BYTES: usize = 256 * 1024;
pub const MAX_MARKUP_OUTPUT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct MarkupResult {
    pub output: Output,
    pub notes: Vec<String>,
}
const fn fields(language: &'static str, mode: &'static str) -> [Field; 4] {
    [
        Field {
            key: "language",
            label: "Language",
            default: language,
            kind: FieldKind::Choice(&["HTML", "CSS"]),
        },
        Field {
            key: "mode",
            label: "Operation",
            default: mode,
            kind: FieldKind::Choice(&["Beautify", "Minify"]),
        },
        Field {
            key: "indent",
            label: "Indentation",
            default: "2",
            kind: FieldKind::Choice(&["2", "4", "Tab"]),
        },
        Field {
            key: "comments",
            label: "Comments",
            default: "Preserve",
            kind: FieldKind::Choice(&["Preserve", "Remove ordinary"]),
        },
    ]
}
static CSS_FORMAT_FIELDS: [Field; 4] = fields("CSS", "Beautify");
static CSS_MINIFY_FIELDS: [Field; 4] = fields("CSS", "Minify");
static HTML_FORMAT_FIELDS: [Field; 4] = fields("HTML", "Beautify");
static HTML_MINIFY_FIELDS: [Field; 4] = fields("HTML", "Minify");
const fn tool(id: &'static str, name: &'static str, fields: &'static [Field]) -> Tool {
    Tool {
        id,
        name,
        category: "Developer",
        description: "Format or conservatively minify local HTML and CSS while preserving source text, attributes and protected values. Source is never rendered or executed.",
        input_label: "Source",
        input_hint: "Paste or open HTML or CSS source",
        fields,
    }
}
pub static TOOLS: &[Tool] = &[
    tool("css-formatter", "CSS Formatter", &CSS_FORMAT_FIELDS),
    tool("css-minifier", "CSS Minifier", &CSS_MINIFY_FIELDS),
    tool("html-formatter", "HTML Formatter", &HTML_FORMAT_FIELDS),
    tool("html-minifier", "HTML Minifier", &HTML_MINIFY_FIELDS),
];
pub fn format_markup(id: &str, source: &str, params: &Parameters) -> Result<MarkupResult, String> {
    if params
        .keys()
        .any(|key| !matches!(key.as_str(), "language" | "mode" | "indent" | "comments"))
    {
        return Err("Unknown markup formatting option.".into());
    }
    let option = |key: &str| params.get(key).map(String::as_str);
    let options = Options::for_route(
        id,
        option("language"),
        option("mode"),
        option("indent"),
        option("comments"),
    )?;
    let result = format(source, &options)?;
    Ok(MarkupResult {
        output: Output {
            text: result.text,
            extension: result.extension,
        },
        notes: result.notes.into_iter().map(str::to_owned).collect(),
    })
}
pub fn run(id: &str, source: &str, params: &Parameters) -> Result<Output, String> {
    format_markup(id, source, params).map(|result| result.output)
}

const MAX_INPUT: usize = MAX_MARKUP_INPUT_BYTES;
const MAX_OUTPUT: usize = MAX_MARKUP_OUTPUT_BYTES;
pub const MAX_DEPTH: usize = 128;
pub const MAX_TOKENS: usize = 200_000;
pub const MAX_ATTRIBUTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Css,
    Html,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Beautify,
    Minify,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comments {
    Preserve,
    RemoveOrdinary,
}
#[derive(Clone, Debug)]
pub struct Options {
    pub language: Language,
    pub mode: Mode,
    pub indent: &'static str,
    pub comments: Comments,
}
impl Options {
    pub fn for_route(
        route: &str,
        language: Option<&str>,
        mode: Option<&str>,
        indent: Option<&str>,
        comments: Option<&str>,
    ) -> Result<Self, String> {
        let (initial_language, initial_mode) = match route {
            "css-formatter" => ("CSS", "Beautify"),
            "css-minifier" => ("CSS", "Minify"),
            "html-formatter" => ("HTML", "Beautify"),
            "html-minifier" => ("HTML", "Minify"),
            _ => return Err("Unknown markup formatting route.".into()),
        };
        Ok(Self {
            language: match language.unwrap_or(initial_language) {
                "CSS" => Language::Css,
                "HTML" => Language::Html,
                _ => return Err("Choose CSS or HTML.".into()),
            },
            mode: match mode.unwrap_or(initial_mode) {
                "Beautify" => Mode::Beautify,
                "Minify" => Mode::Minify,
                _ => return Err("Choose Beautify or Minify.".into()),
            },
            indent: match indent.unwrap_or("2") {
                "2" => "  ",
                "4" => "    ",
                "Tab" => "\t",
                _ => return Err("Choose 2 spaces, 4 spaces or Tab.".into()),
            },
            comments: match comments.unwrap_or("Preserve") {
                "Preserve" => Comments::Preserve,
                "Remove ordinary" => Comments::RemoveOrdinary,
                _ => return Err("Choose Preserve or Remove ordinary comments.".into()),
            },
        })
    }
}
#[derive(Debug)]
pub struct Formatted {
    pub text: String,
    pub extension: &'static str,
    pub notes: Vec<&'static str>,
}

/// Original bytes are authoritative. A leading BOM is retained; inserted layout
/// uses LF, while untouched text, strings and protected islands retain CR/LF.
pub fn format(source: &str, options: &Options) -> Result<Formatted, String> {
    if source.len() > MAX_INPUT {
        return Err("Keep source within 256 KiB of UTF-8 text.".into());
    }
    let (bom, source) = source
        .strip_prefix('\u{feff}')
        .map_or(("", source), |s| ("\u{feff}", s));
    let mut notes = Vec::new();
    let body = match options.language {
        Language::Css => css(source, options)?,
        Language::Html => html(source, options, &mut notes)?,
    };
    let mut output = Writer::default();
    output.push(bom)?;
    output.push(&body)?;
    Ok(Formatted {
        text: output.0,
        extension: if options.language == Language::Css {
            "css"
        } else {
            "html"
        },
        notes,
    })
}

#[derive(Default)]
struct Writer(String);
impl Writer {
    fn push(&mut self, text: &str) -> Result<(), String> {
        if text.len() > MAX_OUTPUT.saturating_sub(self.0.len()) {
            return Err(
                "Formatted output exceeds 1 MiB. Use less input or a smaller indentation.".into(),
            );
        }
        self.0.push_str(text);
        Ok(())
    }
    fn indent(&mut self, options: &Options, depth: usize) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err("Markup exceeds the 128-level nesting budget.".into());
        }
        for _ in 0..depth {
            self.push(options.indent)?;
        }
        Ok(())
    }
}
fn diagnostic(language: &str, source: &str, at: usize, message: &str) -> String {
    let prefix = &source[..at.min(source.len())];
    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    format!("{language}, line {line}, column {column}: {message}")
}

// CSS token structure comes from cssparser. Raw spans, not ToCss numeric/string
// serializers, are printed. A lexical preflight rejects EOF recovery that CSS
// tokenizers normally allow (unclosed strings/comments/delimiters).
#[derive(Debug)]
struct CssNode<'a> {
    token: Token<'a>,
    start: usize,
    end: usize,
    children: Vec<CssNode<'a>>,
}
impl CssNode<'_> {
    fn whitespace(&self) -> bool {
        matches!(self.token, Token::WhiteSpace(_))
    }
    fn comment(&self) -> bool {
        matches!(self.token, Token::Comment(_))
    }
    fn trivia(&self) -> bool {
        self.whitespace() || self.comment()
    }
}
fn css_preflight(source: &str) -> Result<(), String> {
    let bytes = source.as_bytes();
    let mut stack: Vec<(u8, usize)> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                let Some(end) = source[at + 2..].find("*/") else {
                    return Err(diagnostic("CSS", source, at, "Unterminated comment."));
                };
                at += end + 4;
            }
            quote @ (b'\'' | b'"') => {
                let start = at;
                at += 1;
                let mut closed = false;
                while at < bytes.len() {
                    if bytes[at] == quote {
                        at += 1;
                        closed = true;
                        break;
                    }
                    if bytes[at] == b'\\' {
                        at += 1;
                        if at < bytes.len() {
                            if bytes[at] == b'\r' && bytes.get(at + 1) == Some(&b'\n') {
                                at += 1;
                            }
                            at += source[at..].chars().next().map_or(0, char::len_utf8);
                        }
                    } else if matches!(bytes[at], b'\n' | b'\r' | b'\x0c') {
                        return Err(diagnostic(
                            "CSS",
                            source,
                            at,
                            "Unescaped newline in a string.",
                        ));
                    } else {
                        at += source[at..].chars().next().map_or(1, char::len_utf8);
                    }
                }
                if !closed {
                    return Err(diagnostic("CSS", source, start, "Unterminated string."));
                }
            }
            b'\\' => {
                if bytes
                    .get(at + 1)
                    .is_none_or(|byte| matches!(byte, b'\n' | b'\r' | b'\x0c'))
                {
                    return Err(diagnostic(
                        "CSS",
                        source,
                        at,
                        "Invalid or unfinished escape outside a string.",
                    ));
                }
                at += 1;
                if at < bytes.len() {
                    at += source[at..].chars().next().map_or(1, char::len_utf8);
                }
            }
            opening @ (b'(' | b'[' | b'{') => {
                stack.push((opening, at));
                if stack.len() > MAX_DEPTH {
                    return Err(diagnostic("CSS", source, at, "Nesting exceeds 128 levels."));
                }
                at += 1;
            }
            closing @ (b')' | b']' | b'}') => {
                let expected = match closing {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if stack.pop().map(|v| v.0) != Some(expected) {
                    return Err(diagnostic(
                        "CSS",
                        source,
                        at,
                        "Unmatched closing delimiter.",
                    ));
                }
                at += 1;
            }
            _ => at += source[at..].chars().next().map_or(1, char::len_utf8),
        }
    }
    if let Some((_, at)) = stack.last() {
        return Err(diagnostic(
            "CSS",
            source,
            *at,
            "Unclosed block or function.",
        ));
    }
    Ok(())
}
fn css_nodes<'a>(
    parser: &mut Parser<'a>,
    source: &'a str,
    count: &mut usize,
    depth: usize,
) -> Result<Vec<CssNode<'a>>, String> {
    if depth > MAX_DEPTH {
        return Err("CSS nesting exceeds 128 levels.".into());
    }
    let mut nodes = Vec::new();
    loop {
        let start = parser.position().byte_index();
        let token = match parser.next_including_whitespace_and_comments() {
            Ok(token) => token.clone(),
            Err(_) => break,
        };
        *count += 1;
        if *count > MAX_TOKENS {
            return Err("CSS exceeds the 200,000-token budget.".into());
        }
        if matches!(
            token,
            Token::BadString(_)
                | Token::BadUrl(_)
                | Token::CloseCurlyBracket
                | Token::CloseSquareBracket
                | Token::CloseParenthesis
        ) {
            return Err(diagnostic(
                "CSS",
                source,
                start,
                "Invalid string, URL or unmatched delimiter.",
            ));
        }
        let children = if matches!(
            token,
            Token::Function(_)
                | Token::ParenthesisBlock
                | Token::SquareBracketBlock
                | Token::CurlyBracketBlock
        ) {
            parser
                .parse_nested_block(|nested| {
                    css_nodes(nested, source, count, depth + 1)
                        .map_err(ParseError::<String>::custom)
                })
                .map_err(|e| e.to_string())?
        } else {
            Vec::new()
        };
        nodes.push(CssNode {
            token,
            start,
            end: parser.position().byte_index(),
            children,
        });
    }
    Ok(nodes)
}
fn css(source: &str, options: &Options) -> Result<String, String> {
    css_preflight(source)?;
    let mut parser = Parser::new(source);
    let nodes = css_nodes(&mut parser, source, &mut 0, 0)?;
    let mut writer = Writer::default();
    css_body(&nodes, source, options, 0, true, &mut writer)?;
    Ok(writer.0)
}
fn trimmed<'a, 'i>(nodes: &'a [CssNode<'i>]) -> &'a [CssNode<'i>] {
    let start = nodes
        .iter()
        .position(|n| !n.whitespace())
        .unwrap_or(nodes.len());
    let end = nodes
        .iter()
        .rposition(|n| !n.whitespace())
        .map_or(start, |i| i + 1);
    &nodes[start..end]
}
fn tight_punctuation(node: &CssNode<'_>, selector: bool) -> bool {
    matches!(node.token, Token::Comma)
        || (selector && matches!(node.token, Token::Delim('>' | '+' | '~')))
}
/// Remove only comment spans inside an otherwise opaque function/bracket group.
/// All existing whitespace is retained; token separators use an empty comment
/// rather than a new space, which could change selector meaning.
fn css_group_without_comments(node: &CssNode<'_>, source: &str) -> Result<String, String> {
    if node.children.is_empty() {
        return Ok(source[node.start..node.end].to_owned());
    }
    let mut output = Writer::default();
    let mut cursor = node.start;
    for (index, child) in node.children.iter().enumerate() {
        output.push(&source[cursor..child.start])?;
        let raw = &source[child.start..child.end];
        if child.comment() && !raw.starts_with("/*!") {
            let left = node.children[..index]
                .iter()
                .rfind(|candidate| !candidate.comment());
            let right = node.children[index + 1..]
                .iter()
                .find(|candidate| !candidate.comment());
            if let (Some(left), Some(right)) = (left, right) {
                if !left.whitespace()
                    && !right.whitespace()
                    && left
                        .token
                        .serialization_type()
                        .needs_separator_when_before(right.token.serialization_type())
                {
                    output.push("/**/")?;
                }
            }
        } else {
            output.push(&css_group_without_comments(child, source)?)?;
        }
        cursor = child.end;
    }
    output.push(&source[cursor..node.end])?;
    Ok(output.0)
}
fn css_inline(
    nodes: &[CssNode<'_>],
    source: &str,
    options: &Options,
    selector: bool,
) -> Result<String, String> {
    css_inline_context(nodes, source, options, selector, false)
}
fn comparison(node: &CssNode<'_>) -> bool {
    matches!(node.token, Token::Delim('<' | '>' | '='))
}
fn css_group(
    node: &CssNode<'_>,
    source: &str,
    options: &Options,
    condition: bool,
) -> Result<String, String> {
    let math = matches!(&node.token, Token::Function(name) if matches!(name.to_ascii_lowercase().as_str(), "calc" | "min" | "max" | "clamp"));
    let conditional = condition && matches!(node.token, Token::ParenthesisBlock);
    if options.mode == Mode::Minify && (math || conditional) && !node.children.is_empty() {
        let first = &node.children[0];
        let last = &node.children[node.children.len() - 1];
        let mut output = Writer::default();
        output.push(&source[node.start..first.start])?;
        if conditional {
            if let Some((colon, custom)) = declaration_colon(&node.children) {
                if custom {
                    return Ok(source[node.start..node.end].to_owned());
                }
                output.push(&css_inline(
                    &node.children[..colon],
                    source,
                    options,
                    false,
                )?)?;
                output.push(":")?;
                output.push(&css_inline(
                    &node.children[colon + 1..],
                    source,
                    options,
                    false,
                )?)?;
            } else {
                output.push(&css_inline_context(
                    &node.children,
                    source,
                    options,
                    false,
                    true,
                )?)?;
            }
        } else {
            output.push(&css_inline(&node.children, source, options, false)?)?;
        }
        output.push(&source[last.end..node.end])?;
        return Ok(output.0);
    }
    if options.comments == Comments::RemoveOrdinary && !node.children.is_empty() {
        css_group_without_comments(node, source)
    } else {
        Ok(source[node.start..node.end].to_owned())
    }
}
fn css_inline_context(
    nodes: &[CssNode<'_>],
    source: &str,
    options: &Options,
    selector: bool,
    condition: bool,
) -> Result<String, String> {
    let nodes = trimmed(nodes);
    let mut output = Writer::default();
    let mut previous: Option<&CssNode<'_>> = None;
    let mut whitespace = false;
    let mut removed_comment = false;
    let mut previous_comment = false;
    for node in nodes {
        if node.whitespace() {
            whitespace = true;
            continue;
        }
        let raw = &source[node.start..node.end];
        if node.comment() {
            if options.comments == Comments::RemoveOrdinary && !raw.starts_with("/*!") {
                removed_comment = true;
                continue;
            }
            if whitespace && previous_comment {
                output.push(" ")?;
            } else if whitespace && previous.is_some() {
                output.push(" ")?;
            }
            output.push(raw)?;
            whitespace = false;
            removed_comment = false;
            previous_comment = true;
            continue;
        }
        if let Some(left) = previous {
            if whitespace
                && !previous_comment
                && !tight_punctuation(left, selector)
                && !tight_punctuation(node, selector)
                && !(condition
                    && (comparison(left) || comparison(node))
                    && !(comparison(left) && comparison(node)))
            {
                output.push(" ")?;
            } else if removed_comment
                && !whitespace
                && left
                    .token
                    .serialization_type()
                    .needs_separator_when_before(node.token.serialization_type())
            {
                output.push("/**/")?;
            }
            // A preserved comment is already a token separator. Space following
            // it is meaningful in selectors/value lists if preceded by a token.
            if previous_comment && whitespace {
                output.push(" ")?;
            }
        }
        // Parentheses/brackets retain exact raw interior bytes. This preserves
        // math spacing, selector grammar, URL escapes and unknown function syntax.
        output.push(&css_group(node, source, options, condition)?)?;
        previous = Some(node);
        whitespace = false;
        removed_comment = false;
        previous_comment = false;
    }
    Ok(output.0)
}
fn declaration_colon(nodes: &[CssNode<'_>]) -> Option<(usize, bool)> {
    let mut meaningful = nodes.iter().enumerate().filter(|(_, n)| !n.trivia());
    let (_, property) = meaningful.next()?;
    let Token::Ident(name) = &property.token else {
        return None;
    };
    let (colon, token) = meaningful.next()?;
    matches!(token.token, Token::Colon).then_some((colon, name.starts_with("--")))
}
fn recognized_at_rule(nodes: &[CssNode<'_>]) -> bool {
    let Some(first) = nodes.iter().find(|n| !n.trivia()) else {
        return true;
    };
    let Token::AtKeyword(name) = &first.token else {
        return true;
    };
    matches!(
        name.to_ascii_lowercase().as_str(),
        "media"
            | "supports"
            | "layer"
            | "container"
            | "scope"
            | "starting-style"
            | "keyframes"
            | "-webkit-keyframes"
            | "font-face"
            | "page"
            | "property"
            | "counter-style"
            | "import"
            | "charset"
            | "namespace"
    )
}
fn css_declaration(
    nodes: &[CssNode<'_>],
    source: &str,
    options: &Options,
    semicolon: bool,
    depth: usize,
    output: &mut Writer,
) -> Result<(), String> {
    let raw_value_end = nodes.last().map(|node| node.end);
    let nodes = trimmed(nodes);
    if nodes.is_empty() {
        return Ok(());
    }
    if options.mode == Mode::Beautify {
        output.indent(options, depth)?;
    }
    if let Some((colon, custom)) = declaration_colon(nodes) {
        output.push(&css_inline(&nodes[..colon], source, options, false)?)?;
        output.push(":")?;
        let value = &nodes[colon + 1..];
        if custom {
            // Never trim a custom property's raw token stream, even in Minify.
            let end = raw_value_end.unwrap_or(nodes[colon].end);
            output.push(&source[nodes[colon].end..end])?;
        } else {
            if options.mode == Mode::Beautify && value.iter().any(|n| !n.whitespace()) {
                output.push(" ")?;
            }
            output.push(&css_inline(value, source, options, false)?)?;
        }
    } else {
        output.push(&css_inline(nodes, source, options, false)?)?;
    }
    if semicolon {
        output.push(";")?;
    }
    let protected_tail = !semicolon && declaration_colon(nodes).is_some_and(|(_, custom)| custom);
    if options.mode == Mode::Beautify && !protected_tail {
        output.push("\n")?;
    }
    Ok(())
}
fn reject_selector_interpolation(nodes: &[CssNode<'_>], source: &str) -> Result<(), String> {
    for (index, node) in nodes.iter().enumerate() {
        if matches!(node.token, Token::Delim('#' | '@')) {
            let next = nodes[index + 1..]
                .iter()
                .find(|candidate| !candidate.trivia());
            if next.is_some_and(|next| matches!(next.token, Token::CurlyBracketBlock)) {
                return Err(diagnostic(
                    "CSS",
                    source,
                    node.start,
                    "Preprocessor selector interpolation is not CSS. Compile SCSS/Less first or format the original source in its own language.",
                ));
            }
        }
        if !matches!(node.token, Token::CurlyBracketBlock) && !node.children.is_empty() {
            reject_selector_interpolation(&node.children, source)?;
        }
    }
    Ok(())
}
fn css_body(
    nodes: &[CssNode<'_>],
    source: &str,
    options: &Options,
    depth: usize,
    root: bool,
    output: &mut Writer,
) -> Result<(), String> {
    let mut start = 0;
    let mut i = 0;
    let mut top_rule = false;
    while i < nodes.len() {
        if matches!(nodes[i].token, Token::Semicolon) {
            if !recognized_at_rule(&nodes[start..i]) {
                let begin = nodes[start..i]
                    .iter()
                    .find(|node| !node.whitespace())
                    .map_or(nodes[i].start, |node| node.start);
                if options.mode == Mode::Beautify {
                    output.indent(options, depth)?;
                }
                output.push(&source[begin..nodes[i].end])?;
                start = i + 1;
                i += 1;
                continue;
            }
            let more = nodes[i + 1..].iter().any(|n| !n.whitespace());
            css_declaration(
                &nodes[start..i],
                source,
                options,
                options.mode == Mode::Beautify || root || more,
                depth,
                output,
            )?;
            start = i + 1;
        } else if matches!(nodes[i].token, Token::CurlyBracketBlock)
            && (root || !declaration_colon(&nodes[start..i]).is_some_and(|(_, custom)| custom))
        {
            let prelude = trimmed(&nodes[start..i]);
            if recognized_at_rule(prelude) {
                // Include the opening block token so `.#{...}` is detected
                // before treating the interpolation body as a CSS rule block.
                reject_selector_interpolation(&nodes[start..=i], source)?;
            }
            if options.mode == Mode::Beautify {
                if root && top_rule {
                    output.push("\n")?;
                }
                output.indent(options, depth)?;
            }
            if !recognized_at_rule(prelude) || (!root && declaration_colon(prelude).is_some()) {
                let begin = prelude.first().map_or(nodes[i].start, |n| n.start);
                output.push(&source[begin..nodes[i].end])?;
                if options.mode == Mode::Beautify {
                    output.push("\n")?;
                }
            } else {
                let condition = prelude.iter().find(|node| !node.trivia()).is_some_and(|node| matches!(&node.token, Token::AtKeyword(name) if matches!(name.to_ascii_lowercase().as_str(), "media" | "supports" | "container")));
                output.push(&css_inline_context(
                    prelude, source, options, true, condition,
                )?)?;
                if options.mode == Mode::Beautify {
                    output.push(" {\n")?;
                } else {
                    output.push("{")?;
                }
                css_body(
                    &nodes[i].children,
                    source,
                    options,
                    depth + 1,
                    false,
                    output,
                )?;
                let last_separator = nodes[i]
                    .children
                    .iter()
                    .rposition(|child| matches!(child.token, Token::Semicolon))
                    .map_or(0, |position| position + 1);
                let protected_tail = declaration_colon(&nodes[i].children[last_separator..])
                    .is_some_and(|(_, custom)| custom)
                    || !recognized_at_rule(&nodes[i].children[last_separator..]);
                if options.mode == Mode::Beautify && !protected_tail {
                    output.indent(options, depth)?;
                }
                output.push("}")?;
                if options.mode == Mode::Beautify {
                    output.push("\n")?;
                }
            }
            top_rule = true;
            start = i + 1;
        }
        i += 1;
    }
    let tail = &nodes[start..];
    if !recognized_at_rule(tail) {
        if let (Some(first), Some(last)) =
            (tail.iter().find(|node| !node.whitespace()), tail.last())
        {
            if options.mode == Mode::Beautify {
                output.indent(options, depth)?;
            }
            output.push(&source[first.start..last.end])?;
        }
        return Ok(());
    }
    css_declaration(tail, source, options, false, depth, output)
}

// HTML source-span prototype. It never decodes/re-encodes attributes/entities.
// Ordinary malformed tree structure remains an unformatted compact source run.
#[derive(Debug)]
enum HtmlKind {
    Text,
    Comment,
    Declaration,
    Open(String, bool),
    Close(String),
    Island(String),
    VerbatimToEnd,
}
#[derive(Debug)]
struct HtmlSpan {
    start: usize,
    end: usize,
    kind: HtmlKind,
    style: Option<(usize, usize)>,
}
fn html_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
}
fn ascii_prefix(source: &str, expected: &str) -> bool {
    source
        .get(..expected.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(expected))
}
fn void_element(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}
fn block_element(name: &str) -> bool {
    matches!(
        name,
        "html"
            | "head"
            | "body"
            | "div"
            | "main"
            | "section"
            | "article"
            | "aside"
            | "nav"
            | "header"
            | "footer"
            | "ul"
            | "ol"
            | "li"
            | "dl"
            | "dt"
            | "dd"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "td"
            | "th"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "pre"
            | "textarea"
            | "blockquote"
            | "figure"
            | "figcaption"
            | "form"
            | "fieldset"
            | "legend"
            | "address"
            | "hr"
    )
}
fn scan_tag(source: &str, start: usize) -> Result<(usize, String, bool, bool), String> {
    let bytes = source.as_bytes();
    let closing = bytes.get(start + 1) == Some(&b'/');
    let mut at = start + if closing { 2 } else { 1 };
    let name_start = at;
    while at < bytes.len() && !html_space(bytes[at]) && !matches!(bytes[at], b'/' | b'>') {
        at += source[at..].chars().next().map_or(1, char::len_utf8);
    }
    let name = source[name_start..at].to_ascii_lowercase();
    if name.is_empty() {
        return Err(diagnostic("HTML", source, start, "Expected a tag name."));
    }
    let mut attributes = 0;
    loop {
        while at < bytes.len() && html_space(bytes[at]) {
            at += 1;
        }
        if at >= bytes.len() {
            return Err(diagnostic("HTML", source, start, "Unterminated tag."));
        }
        if bytes[at] == b'>' {
            return Ok((at + 1, name, closing, false));
        }
        if bytes[at] == b'/' && bytes.get(at + 1) == Some(&b'>') {
            return Ok((at + 2, name, closing, true));
        }
        attributes += 1;
        if attributes > MAX_ATTRIBUTES {
            return Err(diagnostic(
                "HTML",
                source,
                at,
                "More than 128 attributes in one tag.",
            ));
        }
        let attribute_start = at;
        while at < bytes.len() && !html_space(bytes[at]) && !matches!(bytes[at], b'=' | b'>') {
            at += source[at..].chars().next().map_or(1, char::len_utf8);
        }
        if at == attribute_start {
            return Err(diagnostic(
                "HTML",
                source,
                at,
                "Unsupported malformed attribute syntax.",
            ));
        }
        while at < bytes.len() && html_space(bytes[at]) {
            at += 1;
        }
        if bytes.get(at) != Some(&b'=') {
            continue;
        }
        at += 1;
        while at < bytes.len() && html_space(bytes[at]) {
            at += 1;
        }
        if let Some(quote @ (b'\'' | b'"')) = bytes.get(at).copied() {
            at += 1;
            let Some(end) = bytes[at..].iter().position(|b| *b == quote) else {
                return Err(diagnostic(
                    "HTML",
                    source,
                    attribute_start,
                    "Unterminated attribute value.",
                ));
            };
            at += end + 1;
        } else {
            while at < bytes.len() && !html_space(bytes[at]) && bytes[at] != b'>' {
                at += source[at..].chars().next().map_or(1, char::len_utf8);
            }
        }
    }
}
// The tree builder supplies HTML5 raw-text, script escape and namespace state.
// It is never serialized. Token endpoints are measured against the remaining
// original UTF-8 input, including requeued character-reference lookahead.
struct HtmlSink<'a> {
    source: &'a str,
    queue: &'a BufferQueue,
    tree: TreeBuilder<NodeId, Document>,
    spans: RefCell<Vec<HtmlSpan>>,
    cursor: Cell<usize>,
    tokens: Cell<usize>,
    text_run: Cell<bool>,
    work: Cell<usize>,
    raw: RefCell<Option<(usize, String, usize, bool)>>,
    error: RefCell<Option<String>>,
    source_stack: RefCell<Vec<String>>,
    #[cfg(test)]
    forwarded_start_tags: Cell<usize>,
}
impl<'a> HtmlSink<'a> {
    fn new(source: &'a str, queue: &'a BufferQueue) -> Self {
        Self {
            source,
            queue,
            tree: TreeBuilder::new(
                Document::default(),
                TreeBuilderOpts {
                    scripting_enabled: false,
                    ..Default::default()
                },
            ),
            spans: RefCell::new(Vec::new()),
            cursor: Cell::new(0),
            tokens: Cell::new(0),
            text_run: Cell::new(false),
            work: Cell::new(0),
            raw: RefCell::new(None),
            error: RefCell::new(None),
            source_stack: RefCell::new(Vec::new()),
            #[cfg(test)]
            forwarded_start_tags: Cell::new(0),
        }
    }
    fn fail(&self, at: usize, reason: &str) {
        if self.error.borrow().is_none() {
            *self.error.borrow_mut() = Some(diagnostic("HTML", self.source, at, reason));
        }
    }
    fn consumed(&self) -> usize {
        let remaining = BufferQueue::clone(self.queue);
        let mut bytes = 0usize;
        while let Some(chunk) = remaining.pop_front() {
            bytes = bytes.saturating_add(chunk.len());
        }
        self.source.len().saturating_sub(bytes)
    }
    fn gap(&self, end: usize) {
        let start = self.cursor.get();
        if end > start {
            self.spans.borrow_mut().push(HtmlSpan {
                start,
                end,
                kind: HtmlKind::Text,
                style: None,
            });
        }
        self.cursor.set(end);
    }
    fn start_for(&self, token: &HtmlToken, end: usize) -> Option<usize> {
        let begin = self.cursor.get();
        if end < begin || !self.source.is_char_boundary(end) {
            return None;
        }
        for (relative, _) in self.source[begin..end].match_indices('<') {
            let start = begin + relative;
            self.work.set(self.work.get().saturating_add(1));
            if self.work.get() > MAX_INPUT * 16 {
                self.fail(
                    start,
                    "Source-span matching exceeded its bounded work budget.",
                );
                return None;
            }
            let tail = &self.source[start..end];
            let matches =
                match token {
                    HtmlToken::TagToken(tag) => {
                        let prefix = if tag.kind == TagKind::EndTag { 2 } else { 1 };
                        if (prefix == 2) != tail.starts_with("</") {
                            false
                        } else if let Some(rest) = tail.get(prefix..) {
                            if !ascii_prefix(rest, tag.name.as_ref()) {
                                false
                            } else {
                                let parsed = scan_tag(self.source, start);
                                self.work.set(self.work.get().saturating_add(
                                    parsed.as_ref().map_or(self.source.len() - start, |parsed| {
                                        parsed.0 - start
                                    }),
                                ));
                                parsed.is_ok_and(|(stop, name, closing, _)| {
                                    stop == end
                                        && name == tag.name.as_ref()
                                        && closing == (tag.kind == TagKind::EndTag)
                                })
                            }
                        } else {
                            false
                        }
                    }
                    HtmlToken::DoctypeToken(_) => ascii_prefix(tail, "<!DOCTYPE"),
                    HtmlToken::CommentToken(_) => {
                        tail.starts_with("<!") || tail.starts_with("<?") || tail.starts_with("</")
                    }
                    _ => false,
                };
            if matches {
                return Some(start);
            }
        }
        None
    }
}
impl TokenSink for HtmlSink<'_> {
    type Handle = NodeId;
    fn process_token(&self, token: HtmlToken, line: u64) -> TokenSinkResult<NodeId> {
        let text = matches!(
            token,
            HtmlToken::CharacterTokens(_) | HtmlToken::NullCharacterToken
        );
        let source_token = !matches!(token, HtmlToken::ParseError(_) | HtmlToken::EOFToken);
        if source_token {
            if !text || !self.text_run.get() {
                self.tokens.set(self.tokens.get().saturating_add(1));
            }
            self.text_run.set(text);
        }
        if self.tokens.get() > MAX_TOKENS {
            self.fail(self.consumed(), "More than 200,000 HTML tokens.");
        }
        if self.error.borrow().is_some() {
            return TokenSinkResult::Continue;
        }
        if let HtmlToken::ParseError(reason) = &token {
            if reason.starts_with("Saw EOF in state") || reason.as_ref() == "Unexpected EOF" {
                self.fail(
                    self.source.len(),
                    "Unterminated tag, attribute, comment or raw-text construct.",
                );
                return TokenSinkResult::Continue;
            }
        }
        let structural = matches!(
            token,
            HtmlToken::TagToken(_) | HtmlToken::DoctypeToken(_) | HtmlToken::CommentToken(_)
        );
        let mut opening: Option<(usize, String, usize, bool)> = None;
        if structural {
            let end = self.consumed();
            let Some(start) = self.start_for(&token, end) else {
                self.fail(
                    end,
                    "Could not safely preserve this malformed markup's source span.",
                );
                return TokenSinkResult::Continue;
            };
            // Reject source nesting before the HTML tree builder performs scope
            // searches or allocates another element. A post-parse check alone
            // permits quadratic work on a small but deeply nested input.
            if let HtmlToken::TagToken(tag) = &token {
                let name = tag.name.to_string();
                let kind = if tag.kind == TagKind::StartTag {
                    let foreign = self
                        .tree
                        .adjusted_current_node_present_but_not_in_html_namespace();
                    let is_void = void_element(&name)
                        || (tag.self_closing
                            && (foreign || matches!(name.as_str(), "svg" | "math")));
                    HtmlKind::Open(name, is_void)
                } else {
                    HtmlKind::Close(name)
                };
                if let Err(error) = html_depth_step(
                    &mut self.source_stack.borrow_mut(),
                    &kind,
                    self.source,
                    start,
                ) {
                    *self.error.borrow_mut() = Some(error);
                    return TokenSinkResult::Continue;
                }
            }
            let mut finished_raw = false;
            if let HtmlToken::TagToken(tag) = &token {
                let pending = self.raw.borrow().clone();
                if let Some((index, name, content_start, css_style)) = pending {
                    if tag.kind == TagKind::EndTag && tag.name.as_ref() == name {
                        let mut spans = self.spans.borrow_mut();
                        if let Some(span) = spans.get_mut(index) {
                            span.end = end;
                            span.kind = HtmlKind::Island(name);
                            span.style = css_style.then_some((content_start, start));
                        }
                        self.raw.borrow_mut().take();
                        self.cursor.set(end);
                        finished_raw = true;
                    }
                }
            }
            if !finished_raw {
                self.gap(start);
                let foreign = self
                    .tree
                    .adjusted_current_node_present_but_not_in_html_namespace();
                let kind = match &token {
                    HtmlToken::TagToken(tag) => {
                        if tag.attrs.len() > MAX_ATTRIBUTES {
                            self.fail(start, "More than 128 attributes in one tag.");
                            return TokenSinkResult::Continue;
                        }
                        let name = tag.name.to_string();
                        if tag.kind == TagKind::StartTag {
                            let css_style = name == "style"
                                && tag
                                    .attrs
                                    .iter()
                                    .find(|attribute| {
                                        AsRef::<str>::as_ref(&attribute.name.local) == "type"
                                    })
                                    .is_none_or(|attribute| {
                                        attribute.value.trim().is_empty()
                                            || attribute
                                                .value
                                                .trim()
                                                .eq_ignore_ascii_case("text/css")
                                    });
                            opening =
                                Some((self.spans.borrow().len(), name.clone(), end, css_style));
                            HtmlKind::Open(
                                name.clone(),
                                void_element(&name)
                                    || (tag.self_closing
                                        && (foreign || matches!(name.as_str(), "svg" | "math"))),
                            )
                        } else {
                            HtmlKind::Close(name)
                        }
                    }
                    HtmlToken::CommentToken(_)
                        if self.source[start..end].starts_with("<!--")
                            && self.source[start..end].ends_with("-->") =>
                    {
                        HtmlKind::Comment
                    }
                    _ => HtmlKind::Declaration,
                };
                self.spans.borrow_mut().push(HtmlSpan {
                    start,
                    end,
                    kind,
                    style: None,
                });
                self.cursor.set(end);
            }
        }
        #[cfg(test)]
        if matches!(&token, HtmlToken::TagToken(tag) if tag.kind == TagKind::StartTag) {
            self.forwarded_start_tags
                .set(self.forwarded_start_tags.get() + 1);
        }
        let result = self.tree.process_token(token, line);
        // Recoverable parse errors only inform context; retaining them all would
        // allocate unnecessary diagnostics for a deliberately malformed fragment.
        self.tree.sink.errors.borrow_mut().clear();
        if matches!(
            result,
            TokenSinkResult::RawData(_) | TokenSinkResult::Plaintext
        ) {
            if let Some(opening) = opening {
                *self.raw.borrow_mut() = Some(opening);
            }
        }
        // A script suspension is a parser signal only. Never execute the script.
        match result {
            TokenSinkResult::Script(_) | TokenSinkResult::EncodingIndicator(_) => {
                TokenSinkResult::Continue
            }
            other => other,
        }
    }
    fn adjusted_current_node_present_but_not_in_html_namespace(&self) -> bool {
        self.tree
            .adjusted_current_node_present_but_not_in_html_namespace()
    }
    fn end(&self) {
        self.tree.end();
    }
}

// Attribute counts are bounded before html5ever's duplicate-attribute checks.
// This conservative scan is not used to infer DOM or raw-text semantics.
fn html_attribute_preflight(source: &str) -> Result<(), String> {
    let mut work = 0usize;
    for (start, _) in source.match_indices('<') {
        let mut at = start + 1;
        if source.as_bytes().get(at) == Some(&b'/') {
            at += 1;
        }
        if !source
            .as_bytes()
            .get(at)
            .is_some_and(u8::is_ascii_alphabetic)
        {
            continue;
        }
        let mut quote = None;
        let mut attributes = 0;
        let mut in_name = true;
        let mut in_attribute = false;
        let mut after_equal = false;
        let mut unquoted_value = false;
        while at < source.len() {
            work += 1;
            if work > MAX_INPUT * 8 {
                return Err(diagnostic(
                    "HTML",
                    source,
                    at,
                    "Attribute preflight exceeded its bounded work budget.",
                ));
            }
            let byte = source.as_bytes()[at];
            if let Some(q) = quote {
                if byte == q {
                    quote = None;
                    after_equal = false;
                    in_attribute = false;
                }
            } else if in_name {
                if html_space(byte) {
                    in_name = false;
                } else if byte == b'>' {
                    break;
                }
            } else if byte == b'>' {
                break;
            } else if unquoted_value {
                if html_space(byte) {
                    unquoted_value = false;
                    in_attribute = false;
                }
            } else if after_equal {
                if matches!(byte, b'\'' | b'"') {
                    quote = Some(byte);
                } else if !html_space(byte) {
                    unquoted_value = true;
                    after_equal = false;
                }
            } else if byte == b'=' {
                after_equal = true;
            } else if html_space(byte) {
                in_attribute = false;
            } else if !in_attribute && byte != b'/' {
                attributes += 1;
                in_attribute = true;
                if attributes > MAX_ATTRIBUTES {
                    return Err(diagnostic(
                        "HTML",
                        source,
                        at,
                        "More than 128 attributes in a tag-like sequence.",
                    ));
                }
            }
            at += source[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    Ok(())
}
fn html_spans(source: &str) -> Result<Vec<HtmlSpan>, String> {
    html_attribute_preflight(source)?;
    let queue = BufferQueue::default();
    queue.push_back(source.into());
    let sink = HtmlSink::new(source, &queue);
    let tokenizer = Tokenizer::new(
        sink,
        TokenizerOpts {
            exact_errors: true,
            ..Default::default()
        },
    );
    let _ = tokenizer.feed(&queue);
    tokenizer.end();
    if let Some(error) = tokenizer.sink.error.borrow_mut().take() {
        return Err(error);
    }
    if let Some((index, name, _, _)) = tokenizer.sink.raw.borrow_mut().take() {
        if name != "plaintext" {
            return Err(diagnostic(
                "HTML",
                source,
                source.len(),
                "Unterminated raw-text or RCDATA element.",
            ));
        }
        let mut spans = tokenizer.sink.spans.borrow_mut();
        if let Some(span) = spans.get_mut(index) {
            span.end = source.len();
            span.kind = HtmlKind::VerbatimToEnd;
        }
        tokenizer.sink.cursor.set(source.len());
    }
    tokenizer.sink.gap(source.len());
    let spans = tokenizer.sink.spans.into_inner();
    html_depth_preflight(&spans, source)?;
    Ok(protect_html_islands(spans, source))
}
fn optional_end_before(current: &str, incoming: &str) -> bool {
    match current {
        "li" => incoming == "li",
        "dt" | "dd" => matches!(incoming, "dt" | "dd"),
        "rt" | "rp" => matches!(incoming, "rt" | "rp"),
        "option" => matches!(incoming, "option" | "optgroup"),
        "optgroup" => incoming == "optgroup",
        "td" | "th" => matches!(incoming, "td" | "th" | "tr" | "thead" | "tbody" | "tfoot"),
        "tr" => matches!(incoming, "tr" | "thead" | "tbody" | "tfoot"),
        "thead" | "tbody" | "tfoot" => matches!(incoming, "thead" | "tbody" | "tfoot"),
        "p" => block_element(incoming) && !matches!(incoming, "textarea" | "legend" | "figcaption"),
        "head" => incoming == "body",
        _ => false,
    }
}
fn html_depth_preflight(spans: &[HtmlSpan], source: &str) -> Result<(), String> {
    let mut stack = Vec::new();
    for span in spans {
        html_depth_step(&mut stack, &span.kind, source, span.start)?;
    }
    Ok(())
}
fn html_depth_step(
    stack: &mut Vec<String>,
    kind: &HtmlKind,
    source: &str,
    at: usize,
) -> Result<(), String> {
    match kind {
        HtmlKind::Open(name, is_void) => {
            // Only pop optional-end-tag scopes. Nested lists/tables/templates
            // form boundaries, so repeated valid flat items do not look deep.
            loop {
                let mut close = None;
                for (index, current) in stack.iter().enumerate().rev() {
                    if optional_end_before(current, name) {
                        close = Some(index);
                        break;
                    }
                    if matches!(
                        current.as_str(),
                        "ul" | "ol"
                            | "dl"
                            | "ruby"
                            | "select"
                            | "table"
                            | "template"
                            | "svg"
                            | "math"
                    ) {
                        break;
                    }
                }
                if let Some(index) = close {
                    stack.truncate(index);
                } else {
                    break;
                }
            }
            if stack.len() >= MAX_DEPTH {
                return Err(diagnostic(
                    "HTML",
                    source,
                    at,
                    "Nesting exceeds 128 element levels.",
                ));
            }
            if !is_void {
                stack.push(name.clone());
            }
        }
        HtmlKind::Close(name) => {
            if let Some(index) = stack.iter().rposition(|current| current == name) {
                stack.truncate(index);
            }
        }
        HtmlKind::Island(_) | HtmlKind::VerbatimToEnd if stack.len() >= MAX_DEPTH => {
            return Err(diagnostic(
                "HTML",
                source,
                at,
                "Nesting exceeds 128 element levels.",
            ));
        }
        _ => (),
    }
    Ok(())
}
fn protect_html_islands(spans: Vec<HtmlSpan>, source: &str) -> Vec<HtmlSpan> {
    let mut result = Vec::with_capacity(spans.len());
    let mut iterator = spans.into_iter();
    while let Some(mut span) = iterator.next() {
        let name = match &span.kind {
            HtmlKind::Open(name, false)
                if matches!(
                    name.as_str(),
                    "pre" | "listing" | "noscript" | "template" | "svg" | "math"
                ) =>
            {
                Some(name.clone())
            }
            _ => None,
        };
        if let Some(name) = name {
            let mut depth = 1usize;
            let mut closed = false;
            for child in iterator.by_ref() {
                match &child.kind {
                    HtmlKind::Open(child_name, false) if child_name == &name => depth += 1,
                    HtmlKind::Close(child_name) if child_name == &name => depth -= 1,
                    _ => (),
                }
                if depth == 0 {
                    span.end = child.end;
                    closed = true;
                    break;
                }
            }
            span.style = None;
            span.kind = if closed {
                HtmlKind::Island(name)
            } else {
                span.end = source.len();
                HtmlKind::VerbatimToEnd
            };
        }
        result.push(span);
    }
    result
}
fn html_comment_keep(raw: &str, options: &Options) -> bool {
    options.comments == Comments::Preserve
        || raw.starts_with("<!--!")
        || raw.to_ascii_lowercase().starts_with("<!--[if")
        || raw.to_ascii_lowercase().contains("<![endif]")
}
fn span_text(span: &HtmlSpan, source: &str, options: &Options) -> Result<String, String> {
    let raw = &source[span.start..span.end];
    if matches!(span.kind, HtmlKind::Comment) && !html_comment_keep(raw, options) {
        return Ok(String::new());
    }
    if options.mode == Mode::Minify {
        if let Some((start, end)) = span.style {
            let mut output = Writer::default();
            output.push(&source[span.start..start])?;
            output.push(&css(&source[start..end], options)?)?;
            output.push(&source[end..span.end])?;
            return Ok(output.0);
        }
    }
    Ok(raw.to_owned())
}
#[derive(Debug)]
struct HtmlTree {
    open: usize,
    close: Option<usize>,
    children: Vec<HtmlTree>,
}
fn html_tree(
    spans: &[HtmlSpan],
    cursor: &mut usize,
    closing: Option<&str>,
    depth: usize,
) -> Result<Option<Vec<HtmlTree>>, String> {
    if depth > MAX_DEPTH {
        return Err("HTML nesting exceeds 128 levels.".into());
    }
    let mut nodes = Vec::new();
    while *cursor < spans.len() {
        let at = *cursor;
        match &spans[at].kind {
            HtmlKind::Close(name) => {
                if closing == Some(name.as_str()) {
                    return Ok(Some(nodes));
                }
                return Ok(None); // Omitted end tags/recovery: preserve source run.
            }
            HtmlKind::Open(name, false) => {
                if closing.is_some_and(|current| optional_end_before(current, name)) {
                    return Ok(None);
                }
                *cursor += 1;
                let Some(children) = html_tree(spans, cursor, Some(name), depth + 1)? else {
                    return Ok(None);
                };
                if *cursor >= spans.len() {
                    return Ok(None);
                }
                nodes.push(HtmlTree {
                    open: at,
                    close: Some(*cursor),
                    children,
                });
                *cursor += 1;
            }
            _ => {
                nodes.push(HtmlTree {
                    open: at,
                    close: None,
                    children: Vec::new(),
                });
                *cursor += 1;
            }
        }
    }
    Ok(if closing.is_none() { Some(nodes) } else { None })
}
fn html_block_child(tree: &HtmlTree, spans: &[HtmlSpan], source: &str) -> bool {
    match &spans[tree.open].kind {
        HtmlKind::Text => source[spans[tree.open].start..spans[tree.open].end]
            .bytes()
            .all(html_space),
        HtmlKind::Open(name, _) | HtmlKind::Island(name) => block_element(name),
        HtmlKind::Comment | HtmlKind::Declaration => true,
        HtmlKind::Close(_) | HtmlKind::VerbatimToEnd => false,
    }
}
fn html_pretty_node(
    tree: &HtmlTree,
    spans: &[HtmlSpan],
    source: &str,
    options: &Options,
    depth: usize,
    output: &mut Writer,
) -> Result<(), String> {
    let span = &spans[tree.open];
    let Some(close) = tree.close else {
        return output.push(&span_text(span, source, options)?);
    };
    let HtmlKind::Open(name, _) = &span.kind else {
        return Err("Could not safely match HTML source spans.".into());
    };
    let protected = matches!(
        name.as_str(),
        "pre" | "template" | "svg" | "math" | "listing"
    ) || source[span.start..span.end]
        .to_ascii_lowercase()
        .contains("white-space");
    let structural = !protected
        && block_element(name)
        && !tree.children.is_empty()
        && tree
            .children
            .iter()
            .all(|child| html_block_child(child, spans, source));
    if !structural {
        // Walk spans only to honor explicit comment policy. All meaningful source
        // bytes and every tag/attribute remain untouched within compact runs.
        for item in &spans[tree.open..=close] {
            output.push(&span_text(item, source, options)?)?;
        }
        return Ok(());
    }
    output.push(&source[span.start..span.end])?;
    output.push("\n")?;
    for child in &tree.children {
        let child_span = &spans[child.open];
        if matches!(child_span.kind, HtmlKind::Text)
            && source[child_span.start..child_span.end]
                .bytes()
                .all(html_space)
        {
            continue;
        }
        if matches!(child_span.kind, HtmlKind::Comment)
            && !html_comment_keep(&source[child_span.start..child_span.end], options)
        {
            continue;
        }
        output.indent(options, depth + 1)?;
        html_pretty_node(child, spans, source, options, depth + 1, output)?;
        output.push("\n")?;
    }
    output.indent(options, depth)?;
    output.push(&source[spans[close].start..spans[close].end])
}
fn html(source: &str, options: &Options, notes: &mut Vec<&'static str>) -> Result<String, String> {
    let spans = html_spans(source)?;
    if spans
        .iter()
        .any(|span| matches!(span.kind, HtmlKind::VerbatimToEnd))
    {
        notes.push("Content that consumes the remaining source was kept byte-for-byte unchanged, including its trailing whitespace.");
    }
    let tree = html_tree(&spans, &mut 0, None, 0)?;
    let mut output = Writer::default();
    if options.mode == Mode::Minify || tree.is_none() {
        if tree.is_none() {
            notes.push("Optional-end-tag or recovered HTML structure was preserved without inserting or closing elements.");
        }
        for span in &spans {
            output.push(&span_text(span, source, options)?)?;
        }
    } else if let Some(tree) = tree {
        notes.push("Structural indentation can affect whitespace-sensitive CSS and DOM text-node inspection; mixed text and protected islands are kept unchanged.");
        for node in &tree {
            html_pretty_node(node, &spans, source, options, 0, &mut output)?;
        }
    }
    // A trailing text span can contain meaningful whitespace or ordinary text.
    // Do not normalize or append bytes to it. The final LF applies only to a
    // structurally terminated document and is an explicit formatting tradeoff.
    if options.mode == Mode::Beautify
        && spans
            .last()
            .is_some_and(|span| !matches!(span.kind, HtmlKind::Text | HtmlKind::VerbatimToEnd))
        && !output.0.is_empty()
        && !output.0.ends_with('\n')
    {
        output.push("\n")?;
    }
    Ok(output.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(input: &str, language: &str, mode: &str) -> String {
        let options = Options::for_route("css-formatter", Some(language), Some(mode), None, None)
            .expect("options");
        format(input, &options).expect("format").text
    }
    #[test]
    fn all_routes_share_both_language_and_mode_controls() {
        for route in [
            "css-formatter",
            "css-minifier",
            "html-formatter",
            "html-minifier",
        ] {
            for language in ["CSS", "HTML"] {
                for mode in ["Beautify", "Minify"] {
                    let options = Options::for_route(route, Some(language), Some(mode), None, None)
                        .expect("options");
                    assert_eq!(options.comments, Comments::Preserve);
                    assert!(format("", &options).expect("empty").text.is_empty());
                }
            }
        }
    }
    #[test]
    fn css_math_lexical_separators_numbers_and_custom_tokens_are_preserved() {
        assert_eq!(
            run("a { width: calc(1px + 2px); color: red; }", "CSS", "Minify"),
            "a{width:calc(1px + 2px);color:red}"
        );
        assert_eq!(
            run("a { width: 1/**/px; height: 20px; }", "CSS", "Minify"),
            "a{width:1/**/px;height:20px}"
        );
        assert_eq!(
            run(
                "a{--n: 12345678901234567890123456789;--pair: foo/**/bar;}",
                "CSS",
                "Minify"
            ),
            "a{--n: 12345678901234567890123456789;--pair: foo/**/bar}"
        );
    }
    #[test]
    fn html_text_attributes_raw_islands_and_omitted_end_tags_remain_exact() {
        for input in [
            "<p>a <b>b</b> c</p>",
            "<img alt='a  b' src='x'>",
            "<ul><li>one<li>two</ul>",
            "<script>let x = 1 + 2;</script>",
            "<pre> a\r\n b </pre>",
        ] {
            assert_eq!(run(input, "HTML", "Minify"), input);
        }
        assert_eq!(
            run("<div><section><p>x</p></section></div>", "HTML", "Beautify"),
            "<div>\n  <section>\n    <p>x</p>\n  </section>\n</div>\n"
        );
    }
    #[test]
    fn unfinished_source_rejects_atomically() {
        for input in [
            "a{color:red",
            "a{content:'x}",
            "/* unfinished",
            "a{width:calc(1px}",
        ] {
            let options =
                Options::for_route("css-minifier", None, None, None, None).expect("options");
            assert!(format(input, &options).is_err());
        }
        for input in ["<p title='x>", "<!-- open", "<script>let x=1"] {
            let options =
                Options::for_route("html-minifier", None, None, None, None).expect("options");
            assert!(format(input, &options).is_err());
        }
    }
    #[test]
    fn embedded_style_minifies_but_script_and_custom_values_keep_bytes() {
        assert_eq!(
            run(
                "<style>a { width: calc(1px + 2px); }</style><script> x  y </script>",
                "HTML",
                "Minify"
            ),
            "<style>a{width:calc(1px + 2px)}</style><script> x  y </script>"
        );
    }
    #[test]
    fn custom_value_trailing_bytes_and_html_trailing_text_are_not_trimmed() {
        assert_eq!(
            run("a{--x:  a \r\n ;color:red;}", "CSS", "Minify"),
            "a{--x:  a \r\n ;color:red}"
        );
        assert_eq!(
            run("\u{feff}<p>x</p> \r\n \t", "HTML", "Beautify"),
            "\u{feff}<p>x</p> \r\n \t"
        );
        assert_eq!(run("hello", "HTML", "Beautify"), "hello");
        assert_eq!(run("a{--x: foo}", "CSS", "Beautify"), "a {\n  --x: foo}\n");
    }
    #[test]
    fn removing_comments_cannot_merge_a_number_with_a_unit() {
        let options = Options::for_route("css-minifier", None, None, None, Some("Remove ordinary"))
            .expect("options");
        assert_eq!(
            format("/*! Keep */ /* remove */ a {width:1/**/px;}", &options)
                .expect("format")
                .text,
            "/*! Keep */a{width:1/**/px}"
        );
        assert_eq!(
            format(
                "a{width:calc(1/**/px + 2px);color:var(/*ordinary*/--x);}",
                &options
            )
            .expect("format")
            .text,
            "a{width:calc(1/**/px + 2px);color:var(--x)}"
        );
    }
    #[test]
    fn html5_context_preserves_script_escapes_foreign_cdata_and_source_offsets() {
        for input in [
            "<script><!--<script>first</script>still inside</script><p>after</p>",
            "<script>const x = '</scripted>';</script ignored><p>x</p>",
            "<svg><script><![CDATA[if (a < b) x();]]></script></svg>",
            "<svg><foreignObject><div><p>x</p></div></foreignObject></svg>",
            "<!DOCTYPE html PUBLIC \"a>b\" \"c\"><p title=\"a<b>c\">é &notit; &amp;</p>",
            "<café data-v='x'>世界</café>",
            "<meta charset='utf-8'><p>x &copy; y</p>",
        ] {
            assert_eq!(run(input, "HTML", "Minify"), input, "{input}");
        }
    }
    #[test]
    fn opaque_contexts_and_non_css_mime_do_not_enter_the_css_formatter() {
        for input in [
            "<noscript><style>a { color: red; }</style></noscript>",
            "<pre><style>a { color: red; }</style></pre>",
            "<template><style>a { color: red; }</style></template>",
            "<style type='text/less'>@color: red; a{color:@color}</style>",
            "<svg><style><![CDATA[a { color: red; }]]></style></svg>",
            "<plaintext>literal <b>text</b>  \r\n",
        ] {
            assert_eq!(run(input, "HTML", "Minify"), input);
        }
        assert_eq!(
            run("<plaintext>literal", "HTML", "Beautify"),
            "<plaintext>literal"
        );
        assert_eq!(
            run("<pre>unfinished  ", "HTML", "Beautify"),
            "<pre>unfinished  "
        );
    }
    #[test]
    fn known_css_conditions_and_math_compact_without_inventing_comparison_tokens() {
        assert_eq!(
            run(
                "@supports (display: grid) { @container (width > 20px) { .a { display: grid; } } }",
                "CSS",
                "Minify"
            ),
            "@supports (display:grid){@container (width>20px){.a{display:grid}}}"
        );
        assert_eq!(
            run(
                "a{width:min(1px + 2px, 10px);height:clamp(1px, 3px + 2px, 9px);}",
                "CSS",
                "Minify"
            ),
            "a{width:min(1px + 2px,10px);height:clamp(1px,3px + 2px,9px)}"
        );
        assert_eq!(
            run(
                "@container (width > = 20px) {a{color:red}}",
                "CSS",
                "Minify"
            ),
            "@container (width> =20px){a{color:red}}"
        );
        let unknown = "@future custom { a { thing: value; } }";
        assert_eq!(run(unknown, "CSS", "Minify"), unknown);
    }
    #[test]
    fn markup_limits_and_metadata_do_not_leak_into_exported_text() {
        let result =
            format_markup("html-formatter", "<p>a<p>b", &Parameters::new()).expect("recovery");
        assert_eq!(result.output.text, "<p>a<p>b");
        assert_eq!(result.output.extension, "html");
        assert!(!result.notes.is_empty());
        assert!(
            format_markup(
                "css-minifier",
                &"x".repeat(MAX_MARKUP_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            format_markup(
                "html-minifier",
                &format!(
                    "<p {}>x</p>",
                    (0..129)
                        .map(|index| format!("a{index}=x"))
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            format_markup(
                "css-formatter",
                "a{}",
                &Parameters::from([("unexpected".into(), "value".into())])
            )
            .is_err()
        );
    }
    #[test]
    fn html_depth_limit_applies_before_protected_island_collapsing() {
        for tag in ["div", "template", "svg"] {
            let input = format!(
                "{}x{}",
                format!("<{tag}>").repeat(129),
                format!("</{tag}>").repeat(129)
            );
            assert!(
                format_markup("html-minifier", &input, &Parameters::new()).is_err(),
                "{tag}"
            );
        }
        let flat = format!("<ul>{}</ul>", "<li>item".repeat(512));
        assert_eq!(run(&flat, "HTML", "Minify"), flat);
        let capped = format!("{}x{}", "<div>".repeat(128), "</div>".repeat(128));
        assert_eq!(run(&capped, "HTML", "Minify"), capped);
    }
    #[test]
    fn deep_html_is_rejected_before_forwarding_unbounded_tree_builder_work() {
        // Within both byte and token budgets, but formerly all 50,000 starts
        // reached html5ever's increasingly expensive open-element scope scans.
        let source = "<div>".repeat(50_000);
        assert!(source.len() <= MAX_INPUT);
        let queue = BufferQueue::default();
        queue.push_back(source.as_str().into());
        let tokenizer = Tokenizer::new(HtmlSink::new(&source, &queue), TokenizerOpts::default());
        let _ = tokenizer.feed(&queue);
        tokenizer.end();
        assert_eq!(tokenizer.sink.forwarded_start_tags.get(), MAX_DEPTH);
        assert_eq!(tokenizer.sink.source_stack.borrow().len(), MAX_DEPTH);
        assert!(
            tokenizer
                .sink
                .error
                .borrow()
                .as_ref()
                .is_some_and(|error| { error.contains("Nesting exceeds 128 element levels") })
        );
    }
    #[test]
    fn full_input_budget_accepts_ascii_and_unicode_logical_text_runs() {
        for input in [
            "x".repeat(MAX_MARKUP_INPUT_BYTES),
            "é".repeat(MAX_MARKUP_INPUT_BYTES / 2),
        ] {
            assert_eq!(run(&input, "HTML", "Minify"), input);
        }
    }
    #[test]
    fn unknown_at_rule_statements_retain_their_opaque_preludes() {
        let input = "@future  a  b ;";
        assert_eq!(run(input, "CSS", "Minify"), input);
        assert_eq!(run(input, "CSS", "Beautify"), input);
        for mode in ["Beautify", "Minify"] {
            assert_eq!(run("@future  a  b  ", "CSS", mode), "@future  a  b  ");
        }
    }
    #[test]
    fn unsupported_selector_interpolation_is_rejected_without_touching_protected_text() {
        for input in [
            ".#{$name}{color:red}",
            ".@{name}{color:red}",
            ":is(.#{$name}){color:red}",
        ] {
            let error = format_markup("css-formatter", input, &Parameters::new())
                .expect_err("preprocessor selector");
            assert!(error.contains("interpolation"));
        }
        for input in [
            "a{--raw: #{$name};}",
            "a{content:\"#{$name}\";}",
            "/* #{$name} */ #valid{color:red}",
            "@future { .#{$name} {} }",
        ] {
            assert!(
                format_markup("css-minifier", input, &Parameters::new()).is_ok(),
                "{input}"
            );
        }
    }
}
