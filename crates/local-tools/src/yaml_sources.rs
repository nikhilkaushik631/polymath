//! Bounded YAML/JSON data conversion with exact numbers and checked alias expansion.
//! YAML syntax comes from the pinned yaml-rust2 incremental event parser.
//! No filesystem, network, execution, unsafe code or floating-point conversion.
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use yaml_rust2::parser::{Event, Parser, Tag};
use yaml_rust2::scanner::{Scanner, TScalarStyle, Token, TokenType};

pub const MAX_INPUT: usize = 256 * 1024;
pub const MAX_OUTPUT: usize = 1024 * 1024;
pub const MAX_DEPTH: usize = 128;
pub const MAX_NODES: usize = 100_000;
pub const MAX_EVENTS: usize = 200_000;
pub const MAX_DOCUMENTS: usize = 128;
pub const MAX_ALIASES: usize = 10_000;
pub const LOSS_NOTICE: &str = "This is data formatting: comments, anchor notation, scalar style and flow layout are not preserved. Aliases expand; merge keys remain ordinary data. Numbers retain their exact JSON spelling.";

type Id = usize;
type Result<T> = std::result::Result<T, String>;
#[derive(Debug)]
enum Node {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Sequence(Vec<Id>),
    Mapping(Vec<(String, Id)>),
}
#[derive(Default, Debug)]
struct Graph {
    nodes: Vec<Node>,
    roots: Vec<Id>,
}
impl Graph {
    fn add(&mut self, node: Node) -> Result<Id> {
        if self.nodes.len() >= MAX_NODES {
            return Err("Data exceeds 100,000 source nodes.".into());
        }
        let id = self.nodes.len();
        self.nodes.push(node);
        Ok(id)
    }
    fn node(&self, id: Id) -> Result<&Node> {
        self.nodes
            .get(id)
            .ok_or_else(|| "Invalid data reference.".into())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    FormatYaml,
    ToJson,
    FromJson,
}
#[derive(Debug)]
pub struct Options {
    pub operation: Operation,
    pub indent: usize,
    pub sort_keys: bool,
}
impl Options {
    pub fn for_route(id: &str, parameters: &BTreeMap<String, String>) -> Result<Self> {
        if !matches!(id, "yaml-formatter" | "yaml-json") {
            return Err("Unknown YAML tool.".into());
        }
        if parameters
            .keys()
            .any(|k| !matches!(k.as_str(), "operation" | "indent" | "sort_keys"))
        {
            return Err("Unknown YAML option.".into());
        }
        let value = |key: &str| parameters.get(key).map(String::as_str);
        let operation = match value("operation").unwrap_or(if id == "yaml-formatter" {
            "Format YAML"
        } else {
            "YAML to JSON"
        }) {
            "Format YAML" => Operation::FormatYaml,
            "YAML to JSON" => Operation::ToJson,
            "JSON to YAML" => Operation::FromJson,
            _ => return Err("Choose Format YAML, YAML to JSON or JSON to YAML.".into()),
        };
        let indent = match value("indent").unwrap_or("2") {
            "2" => 2,
            "4" => 4,
            _ => return Err("Choose 2 or 4 spaces.".into()),
        };
        let sort_keys = match value("sort_keys").unwrap_or("false") {
            "true" => true,
            "false" => false,
            _ => return Err("Key sorting must be true or false.".into()),
        };
        Ok(Self {
            operation,
            indent,
            sort_keys,
        })
    }
}
#[derive(Debug)]
pub struct Converted {
    pub text: String,
    pub extension: &'static str,
    pub documents: usize,
    pub notes: Vec<&'static str>,
}
pub fn convert(id: &str, source: &str, parameters: &BTreeMap<String, String>) -> Result<Converted> {
    let options = Options::for_route(id, parameters)?;
    if source.len() > MAX_INPUT {
        return Err("Keep source within 256 KiB of UTF-8 text.".into());
    }
    let graph = if source.is_empty() {
        Graph::default()
    } else if options.operation == Operation::FromJson {
        JsonReader::parse(source)?
    } else {
        parse_yaml(source)?
    };
    // Validate the entire graph BEFORE emitting/expanding. Alias subtrees are
    // never cloned: memoized sizes prevent exponential work and allocation.
    validate_graph(&graph)?;
    let mut writer = Writer::default();
    if options.operation == Operation::ToJson {
        match graph.roots.as_slice() {
            [] => (),
            [root] => json_node(&graph, *root, 0, &options, &mut writer)?,
            roots => {
                writer.push("[\n")?;
                for (i, root) in roots.iter().enumerate() {
                    writer.indent(1, options.indent)?;
                    json_node(&graph, *root, 1, &options, &mut writer)?;
                    writer.push(if i + 1 < roots.len() { ",\n" } else { "\n" })?;
                }
                writer.push("]")?;
            }
        }
    } else {
        for (i, root) in graph.roots.iter().enumerate() {
            if i > 0 {
                writer.push("---\n")?;
            }
            yaml_node(&graph, *root, 0, &options, &mut writer)?;
        }
    }
    Ok(Converted {
        text: writer.text,
        extension: if options.operation == Operation::ToJson {
            "json"
        } else {
            "yaml"
        },
        documents: graph.roots.len(),
        notes: vec![LOSS_NOTICE],
    })
}

struct Frame {
    id: Id,
    pending_key: Option<String>,
    keys: BTreeSet<String>,
}
fn duplicate_key_error(key: &str) -> String {
    let preview: String = key.chars().take(64).collect();
    let suffix = if preview.len() < key.len() { "…" } else { "" };
    format!("Duplicate mapping key: {preview:?}{suffix}. Keys must be unique.")
}
fn attach(graph: &mut Graph, frames: &mut [Frame], root: &mut Option<Id>, id: Id) -> Result<()> {
    let Some(frame) = frames.last_mut() else {
        if root.replace(id).is_some() {
            return Err("Multiple roots in one YAML document.".into());
        }
        return Ok(());
    };
    if matches!(graph.node(frame.id)?, Node::Mapping(_)) && frame.pending_key.is_none() {
        let Node::String(key) = graph.node(id)? else {
            return Err(
                "Mapping keys must be strings; numeric and complex keys are unsupported.".into(),
            );
        };
        if !frame.keys.insert(key.clone()) {
            return Err(duplicate_key_error(key));
        }
        frame.pending_key = Some(key.clone());
        return Ok(());
    }
    match graph.nodes.get_mut(frame.id) {
        Some(Node::Sequence(items)) => items.push(id),
        Some(Node::Mapping(items)) => {
            let key = frame.pending_key.take().ok_or("Missing mapping key.")?;
            items.push((key, id));
        }
        _ => return Err("Invalid YAML collection state.".into()),
    }
    Ok(())
}
fn string_tag(tag: &Tag) -> bool {
    (tag.handle == "tag:yaml.org,2002:" && tag.suffix == "str")
        || (tag.handle.is_empty() && tag.suffix == "tag:yaml.org,2002:str")
}
fn scalar(value: String, style: TScalarStyle, tag: Option<Tag>) -> Result<Node> {
    if let Some(tag) = tag {
        if !string_tag(&tag) {
            return Err("Only the standard !!str scalar tag is supported.".into());
        }
        return Ok(Node::String(value));
    }
    if style != TScalarStyle::Plain {
        return Ok(Node::String(value));
    }
    Ok(match value.as_str() {
        "" | "null" => Node::Null,
        "true" => Node::Bool(true),
        "false" => Node::Bool(false),
        _ if is_json_number(&value) => Node::Number(value),
        _ => Node::String(value),
    })
}

/// Resolve actual tag tokens before parsing. yaml-rust2 0.13.2 replaces its tag
/// map for each directive, which can incorrectly restore the default `!!`
/// binding after an earlier directive overrides it. Canonicalizing accepted
/// tags avoids that bug without changing strings/comments or the dependency.
fn canonical_yaml_tags(source: &str) -> Result<Cow<'_, str>> {
    if !source.contains(['!', '%']) {
        return Ok(Cow::Borrowed(source));
    }
    let mut line_starts = vec![0];
    let mut bytes = source.as_bytes().iter().enumerate().peekable();
    while let Some((index, byte)) = bytes.next() {
        if *byte == b'\r' {
            let end = if bytes.peek().is_some_and(|(_, byte)| **byte == b'\n') {
                bytes.next();
                index + 2
            } else {
                index + 1
            };
            line_starts.push(end);
        } else if *byte == b'\n' {
            line_starts.push(index + 1);
        }
    }
    let char_offsets: Vec<usize> = source.char_indices().map(|(offset, _)| offset).collect();
    let mut scanner = Scanner::new(source.chars());
    let mut pending = BTreeMap::<String, String>::new();
    let mut active = BTreeMap::<String, String>::new();
    let mut output = String::new();
    let mut copied_until = 0;
    let mut depth = 0usize;
    for (index, Token(marker, token)) in scanner.by_ref().enumerate() {
        if index >= MAX_EVENTS {
            return Err("YAML exceeds its 200,000-token tag-validation budget.".into());
        }
        match token {
            TokenType::TagDirective(handle, prefix) => {
                if pending.insert(handle, prefix).is_some() {
                    return Err(
                        "YAML syntax: duplicate TAG directive handle in one document.".into(),
                    );
                }
            }
            TokenType::DocumentStart => active = std::mem::take(&mut pending),
            TokenType::DocumentEnd => active.clear(),
            TokenType::BlockSequenceStart
            | TokenType::BlockMappingStart
            | TokenType::FlowSequenceStart
            | TokenType::FlowMappingStart => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err("YAML nesting exceeds 128 collection levels.".into());
                }
            }
            TokenType::BlockEnd | TokenType::FlowSequenceEnd | TokenType::FlowMappingEnd => {
                depth = depth.saturating_sub(1);
            }
            TokenType::Tag(handle, suffix) => {
                let resolved = if handle.is_empty() {
                    suffix
                } else if let Some(prefix) = active.get(&handle) {
                    format!("{prefix}{suffix}")
                } else if handle == "!!" {
                    format!("tag:yaml.org,2002:{suffix}")
                } else {
                    return Err("Only the standard !!str scalar tag is supported; its handle must be defined in the current document.".into());
                };
                if resolved != "tag:yaml.org,2002:str" {
                    return Err("Only the standard !!str scalar tag is supported.".into());
                }
                // Upstream Marker.index() mixes character and byte counts after
                // optimized Unicode block-scalar reads. The token's physical
                // line and character column give an unambiguous UTF-8 position.
                let line_start = *line_starts
                    .get(marker.line().saturating_sub(1))
                    .ok_or("Invalid YAML tag line.")?;
                // O(log n) per token, including many tags on one long line.
                // Repeatedly rescanning each line prefix would be quadratic.
                let first_char = char_offsets
                    .binary_search(&line_start)
                    .map_err(|_| "Invalid YAML tag line boundary.")?;
                let character = first_char
                    .checked_add(marker.col())
                    .ok_or("Invalid YAML tag column.")?;
                let start = *char_offsets
                    .get(character)
                    .ok_or("Invalid YAML tag column.")?;
                if line_starts
                    .get(marker.line())
                    .is_some_and(|end| start >= *end)
                {
                    return Err("Invalid YAML tag line boundary.".into());
                }
                let tail = source.get(start..).ok_or("Invalid YAML tag span.")?;
                if start < copied_until || !tail.starts_with('!') {
                    return Err("Cannot preserve YAML tag source position.".into());
                }
                let length = if tail.starts_with("!<") {
                    tail.find('>')
                        .map(|end| end + 1)
                        .ok_or("Unfinished YAML tag.")?
                } else {
                    tail.find(|ch: char| ch.is_ascii_whitespace() || ",[]{}".contains(ch))
                        .unwrap_or(tail.len())
                };
                let prefix = &source[copied_until..start];
                const CANONICAL: &str = "!<tag:yaml.org,2002:str>";
                if prefix.len() + CANONICAL.len() > MAX_OUTPUT.saturating_sub(output.len()) {
                    return Err("Expanded YAML tag source exceeds 1 MiB.".into());
                }
                output.push_str(prefix);
                output.push_str(CANONICAL);
                copied_until = start + length;
            }
            _ => {}
        }
    }
    if let Some(error) = scanner.get_error() {
        return Err(format!("YAML syntax: {error}"));
    }
    if copied_until == 0 {
        return Ok(Cow::Borrowed(source));
    }
    let tail = &source[copied_until..];
    if tail.len() > MAX_OUTPUT.saturating_sub(output.len()) {
        return Err("Expanded YAML tag source exceeds 1 MiB.".into());
    }
    output.push_str(tail);
    Ok(Cow::Owned(output))
}
fn parse_yaml(source: &str) -> Result<Graph> {
    // The upstream scanner uses NUL as its EOF sentinel and does not validate
    // the full YAML printable-character set. Reject literal disallowed input
    // before it can be mistaken for EOF; escaped controls remain string data.
    for (at, ch) in source.char_indices() {
        if !matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{7e}' | '\u{85}'
            | '\u{a0}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
        {
            return Err(format!(
                "YAML contains a disallowed literal character at UTF-8 byte {at}; use a quoted escape."
            ));
        }
    }
    let canonical = canonical_yaml_tags(source)?;
    let mut parser = Parser::new_from_str(&canonical).keep_tags(false);
    let mut graph = Graph::default();
    let mut frames: Vec<Frame> = Vec::new();
    let mut anchors: BTreeMap<usize, Id> = BTreeMap::new();
    let mut root = None;
    let mut documents = 0usize;
    let mut aliases = 0usize;
    let mut events = 0usize;
    let mut in_document = false;
    loop {
        if events >= MAX_EVENTS {
            return Err("YAML exceeds its 200,000-event parsing budget.".into());
        }
        let (event, marker) = parser
            .next_token()
            .map_err(|e| format!("YAML syntax: {e}"))?;
        events += 1;
        match event {
            Event::StreamStart | Event::Nothing => (),
            Event::StreamEnd => break,
            Event::DocumentStart => {
                if in_document || !frames.is_empty() {
                    return Err("Unexpected YAML document start.".into());
                }
                documents += 1;
                if documents > MAX_DOCUMENTS {
                    return Err("Use at most 128 YAML documents.".into());
                }
                anchors.clear();
                root = None;
                in_document = true;
            }
            Event::DocumentEnd => {
                if !in_document || !frames.is_empty() {
                    return Err("Unfinished YAML collection.".into());
                }
                let id = match root.take() {
                    Some(id) => id,
                    None => graph.add(Node::Null)?,
                };
                graph.roots.push(id);
                in_document = false;
            }
            Event::Scalar(value, style, anchor, tag) => {
                let node = scalar(value, style, tag).map_err(|e| format!("{e} At {marker:?}"))?;
                let id = graph.add(node)?;
                if anchor != 0 {
                    anchors.insert(anchor, id);
                }
                attach(&mut graph, &mut frames, &mut root, id)?;
            }
            Event::Alias(anchor) => {
                aliases += 1;
                if aliases > MAX_ALIASES {
                    return Err("Use at most 10,000 alias references.".into());
                }
                let id = *anchors
                    .get(&anchor)
                    .ok_or("Undefined or cross-document YAML alias.")?;
                attach(&mut graph, &mut frames, &mut root, id)?;
            }
            event @ (Event::SequenceStart(_, _) | Event::MappingStart(_, _)) => {
                if frames.len() >= MAX_DEPTH {
                    return Err("YAML nesting exceeds 128 collection levels.".into());
                }
                let (anchor, tag, mapping) = match event {
                    Event::SequenceStart(a, t) => (a, t, false),
                    Event::MappingStart(a, t) => (a, t, true),
                    _ => return Err("Invalid collection event.".into()),
                };
                if tag.is_some() {
                    return Err("Tagged YAML collections are unsupported.".into());
                }
                let id = graph.add(if mapping {
                    Node::Mapping(Vec::new())
                } else {
                    Node::Sequence(Vec::new())
                })?;
                if anchor != 0 {
                    anchors.insert(anchor, id);
                }
                attach(&mut graph, &mut frames, &mut root, id)?;
                frames.push(Frame {
                    id,
                    pending_key: None,
                    keys: BTreeSet::new(),
                });
            }
            event @ (Event::SequenceEnd | Event::MappingEnd) => {
                let frame = frames.pop().ok_or("Unexpected YAML collection end.")?;
                if frame.pending_key.is_some() {
                    return Err("Missing YAML mapping value.".into());
                }
                if !matches!(
                    (event, graph.node(frame.id)?),
                    (Event::SequenceEnd, Node::Sequence(_)) | (Event::MappingEnd, Node::Mapping(_))
                ) {
                    return Err("Mismatched YAML collection end.".into());
                }
            }
        }
    }
    if in_document || !frames.is_empty() {
        return Err("Incomplete YAML document.".into());
    }
    // Explicit contract: truly empty input is zero documents; a nonempty blank
    // or comment-only YAML stream represents one empty (null) document.
    if graph.roots.is_empty() {
        let id = graph.add(Node::Null)?;
        graph.roots.push(id);
    }
    Ok(graph)
}

// JSON decimal grammar, checked without parsing into fixed-width integers/f64.
fn is_json_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = usize::from(bytes.first() == Some(&b'-'));
    match bytes.get(at) {
        Some(b'0') => at += 1,
        Some(b'1'..=b'9') => {
            at += 1;
            while bytes.get(at).is_some_and(u8::is_ascii_digit) {
                at += 1;
            }
        }
        _ => return false,
    }
    if bytes.get(at) == Some(&b'.') {
        at += 1;
        let start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(bytes.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        let start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    at == bytes.len()
}
struct JsonReader<'a> {
    source: &'a str,
    at: usize,
    graph: Graph,
}
impl<'a> JsonReader<'a> {
    fn parse(source: &'a str) -> Result<Graph> {
        let mut reader = Self {
            source,
            at: 0,
            graph: Graph::default(),
        };
        let root = reader.value(0)?;
        reader.space();
        if reader.at != source.len() {
            return Err("Unexpected content after JSON value.".into());
        }
        reader.graph.roots.push(root);
        Ok(reader.graph)
    }
    fn space(&mut self) {
        while self
            .source
            .as_bytes()
            .get(self.at)
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.at += 1;
        }
    }
    fn eat(&mut self, byte: u8) -> bool {
        self.space();
        if self.source.as_bytes().get(self.at) == Some(&byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<String> {
        self.space();
        let start = self.at;
        if !self.eat(b'"') {
            return Err("Expected a JSON string.".into());
        }
        loop {
            let byte = *self
                .source
                .as_bytes()
                .get(self.at)
                .ok_or("Unterminated JSON string.")?;
            if byte == b'"' {
                self.at += 1;
                return serde_json::from_str(&self.source[start..self.at])
                    .map_err(|e| format!("JSON string: {e}"));
            }
            if byte == b'\\' {
                self.at += 1;
                let c = self
                    .source
                    .get(self.at..)
                    .and_then(|s| s.chars().next())
                    .ok_or("Unfinished JSON escape.")?;
                self.at += c.len_utf8();
            } else {
                let c = self.source[self.at..]
                    .chars()
                    .next()
                    .ok_or("Unterminated JSON string.")?;
                self.at += c.len_utf8();
            }
        }
    }
    fn value(&mut self, depth: usize) -> Result<Id> {
        self.space();
        let byte = *self
            .source
            .as_bytes()
            .get(self.at)
            .ok_or("Expected a JSON value.")?;
        if matches!(byte, b'[' | b'{') && depth >= MAX_DEPTH {
            return Err("JSON nesting exceeds 128 collection levels.".into());
        }
        let node = match byte {
            b'"' => Node::String(self.string()?),
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                if !self.eat(b']') {
                    loop {
                        items.push(self.value(depth + 1)?);
                        if self.eat(b']') {
                            break;
                        }
                        if !self.eat(b',') {
                            return Err("Expected comma or ] in JSON array.".into());
                        }
                    }
                }
                Node::Sequence(items)
            }
            b'{' => {
                self.at += 1;
                let mut items = Vec::new();
                let mut seen = BTreeSet::new();
                if !self.eat(b'}') {
                    loop {
                        let key = self.string()?;
                        if !seen.insert(key.clone()) {
                            return Err(duplicate_key_error(&key));
                        }
                        if !self.eat(b':') {
                            return Err("Expected colon after JSON key.".into());
                        }
                        let value = self.value(depth + 1)?;
                        items.push((key, value));
                        if self.eat(b'}') {
                            break;
                        }
                        if !self.eat(b',') {
                            return Err("Expected comma or } in JSON object.".into());
                        }
                    }
                }
                Node::Mapping(items)
            }
            _ => {
                let start = self.at;
                while self.source.as_bytes().get(self.at).is_some_and(|b| {
                    !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b',' | b']' | b'}')
                }) {
                    self.at += self.source[self.at..]
                        .chars()
                        .next()
                        .ok_or("Invalid JSON scalar.")?
                        .len_utf8();
                }
                match &self.source[start..self.at] {
                    "null" => Node::Null,
                    "true" => Node::Bool(true),
                    "false" => Node::Bool(false),
                    number if is_json_number(number) => Node::Number(number.into()),
                    _ => return Err("Invalid JSON scalar or number.".into()),
                }
            }
        };
        self.graph.add(node)
    }
}

#[derive(Clone, Copy, Default)]
struct Size {
    nodes: usize,
    scalar_bytes: usize,
    height: usize,
}
fn bounded_add(left: usize, right: usize, limit: usize, reason: &str) -> Result<usize> {
    left.checked_add(right)
        .filter(|sum| *sum <= limit)
        .ok_or_else(|| reason.into())
}
fn graph_size(
    graph: &Graph,
    id: Id,
    visiting: &mut [bool],
    memo: &mut [Option<Size>],
    level: usize,
) -> Result<Size> {
    if level > MAX_DEPTH + 1 {
        return Err("Expanded data nesting exceeds 128 levels.".into());
    }
    if visiting.get(id).copied().unwrap_or(false) {
        return Err("Cyclic YAML aliases cannot be expanded.".into());
    }
    if let Some(size) = memo.get(id).copied().flatten() {
        return Ok(size);
    }
    let slot = visiting.get_mut(id).ok_or("Invalid data reference.")?;
    *slot = true;
    let node = graph.node(id)?;
    let mut size = Size {
        nodes: 1,
        scalar_bytes: 0,
        height: 0,
    };
    let merge = |size: &mut Size, next: Size, key_bytes: usize| -> Result<()> {
        size.nodes = bounded_add(
            size.nodes,
            next.nodes,
            MAX_NODES,
            "Expanded aliases exceed 100,000 nodes.",
        )?;
        size.scalar_bytes = bounded_add(
            size.scalar_bytes,
            key_bytes,
            MAX_OUTPUT,
            "Expanded scalar text exceeds 1 MiB.",
        )?;
        size.scalar_bytes = bounded_add(
            size.scalar_bytes,
            next.scalar_bytes,
            MAX_OUTPUT,
            "Expanded scalar text exceeds 1 MiB.",
        )?;
        size.height = size.height.max(next.height + 1);
        Ok(())
    };
    match node {
        Node::String(s) | Node::Number(s) => size.scalar_bytes = s.len(),
        Node::Sequence(items) => {
            size.height = 1;
            for id in items {
                let next = graph_size(graph, *id, visiting, memo, level + 1)?;
                merge(&mut size, next, 0)?;
            }
        }
        Node::Mapping(items) => {
            size.height = 1;
            for (key, id) in items {
                let next = graph_size(graph, *id, visiting, memo, level + 1)?;
                merge(&mut size, next, key.len())?;
            }
        }
        _ => (),
    }
    if size.height > MAX_DEPTH {
        return Err("Expanded aliases exceed 128 collection levels.".into());
    }
    visiting[id] = false;
    memo[id] = Some(size);
    Ok(size)
}
fn validate_graph(graph: &Graph) -> Result<usize> {
    let mut memo = vec![None; graph.nodes.len()];
    let mut visiting = vec![false; graph.nodes.len()];
    let mut total = Size::default();
    for root in &graph.roots {
        let size = graph_size(graph, *root, &mut visiting, &mut memo, 0)?;
        total.nodes = bounded_add(
            total.nodes,
            size.nodes,
            MAX_NODES,
            "Expanded documents exceed 100,000 nodes.",
        )?;
        total.scalar_bytes = bounded_add(
            total.scalar_bytes,
            size.scalar_bytes,
            MAX_OUTPUT,
            "Expanded scalar text exceeds 1 MiB.",
        )?;
    }
    Ok(total.nodes)
}

#[derive(Default)]
struct Writer {
    text: String,
}
impl Writer {
    fn push(&mut self, text: &str) -> Result<()> {
        if text.len() > MAX_OUTPUT.saturating_sub(self.text.len()) {
            return Err("Converted output exceeds 1 MiB.".into());
        }
        self.text.push_str(text);
        Ok(())
    }
    fn indent(&mut self, depth: usize, width: usize) -> Result<()> {
        // The implicit multi-document JSON wrapper can add one display level.
        if depth > MAX_DEPTH + 1 {
            return Err("Output nesting exceeds its budget.".into());
        }
        for _ in 0..depth * width {
            self.push(" ")?;
        }
        Ok(())
    }
    fn quote(&mut self, text: &str) -> Result<()> {
        self.push("\"")?;
        for ch in text.chars() {
            match ch {
                '"' => self.push("\\\"")?,
                '\\' => self.push("\\\\")?,
                '\n' => self.push("\\n")?,
                '\r' => self.push("\\r")?,
                '\t' => self.push("\\t")?,
                '\u{08}' => self.push("\\b")?,
                '\u{0c}' => self.push("\\f")?,
                c if c <= '\u{1f}'
                    || ('\u{7f}'..='\u{9f}').contains(&c)
                    || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffe}' | '\u{ffff}') =>
                {
                    self.push(&format!("\\u{:04x}", u32::from(c)))?
                }
                c => {
                    let mut bytes = [0; 4];
                    self.push(c.encode_utf8(&mut bytes))?;
                }
            }
        }
        self.push("\"")
    }
}
fn plain_string(text: &str) -> bool {
    // Conservative subset: all other strings are JSON-double-quoted, including
    // multiline/Unicode scalars. This avoids new YAML implicit types or syntax.
    if !text
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
    {
        return false;
    }
    if !text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return false;
    }
    !matches!(text, "null" | "true" | "false")
}
fn scalar_output(node: &Node, yaml: bool, writer: &mut Writer) -> Result<bool> {
    match node {
        Node::Null => writer.push("null")?,
        Node::Bool(true) => writer.push("true")?,
        Node::Bool(false) => writer.push("false")?,
        Node::Number(number) => writer.push(number)?,
        Node::String(text) => {
            if yaml && plain_string(text) {
                writer.push(text)?;
            } else {
                writer.quote(text)?;
            }
        }
        Node::Sequence(items) if items.is_empty() => writer.push("[]")?,
        Node::Mapping(items) if items.is_empty() => writer.push("{}")?,
        _ => return Ok(false),
    }
    Ok(true)
}
fn json_node(
    graph: &Graph,
    id: Id,
    depth: usize,
    options: &Options,
    writer: &mut Writer,
) -> Result<()> {
    let node = graph.node(id)?;
    if scalar_output(node, false, writer)? {
        return Ok(());
    }
    match node {
        Node::Sequence(items) => {
            writer.push("[\n")?;
            for (i, item) in items.iter().enumerate() {
                writer.indent(depth + 1, options.indent)?;
                json_node(graph, *item, depth + 1, options, writer)?;
                writer.push(if i + 1 < items.len() { ",\n" } else { "\n" })?;
            }
            writer.indent(depth, options.indent)?;
            writer.push("]")?;
        }
        Node::Mapping(items) => {
            writer.push("{\n")?;
            for (i, (key, item)) in items.iter().enumerate() {
                writer.indent(depth + 1, options.indent)?;
                writer.quote(key)?;
                writer.push(": ")?;
                json_node(graph, *item, depth + 1, options, writer)?;
                writer.push(if i + 1 < items.len() { ",\n" } else { "\n" })?;
            }
            writer.indent(depth, options.indent)?;
            writer.push("}")?;
        }
        _ => return Err("Invalid JSON emission state.".into()),
    }
    Ok(())
}
fn is_collection(node: &Node) -> bool {
    matches!(node,Node::Sequence(items) if !items.is_empty())
        || matches!(node,Node::Mapping(items) if !items.is_empty())
}
fn yaml_node(
    graph: &Graph,
    id: Id,
    depth: usize,
    options: &Options,
    writer: &mut Writer,
) -> Result<()> {
    let node = graph.node(id)?;
    match node {
        Node::Sequence(items) if !items.is_empty() => {
            for item in items {
                writer.indent(depth, options.indent)?;
                writer.push("-")?;
                if is_collection(graph.node(*item)?) {
                    writer.push("\n")?;
                    yaml_node(graph, *item, depth + 1, options, writer)?;
                } else {
                    writer.push(" ")?;
                    scalar_output(graph.node(*item)?, true, writer)?;
                    writer.push("\n")?;
                }
            }
        }
        Node::Mapping(items) if !items.is_empty() => {
            let mut order: Vec<usize> = (0..items.len()).collect();
            if options.sort_keys {
                order.sort_by(|a, b| items[*a].0.cmp(&items[*b].0));
            }
            for i in order {
                let (key, item) = &items[i];
                writer.indent(depth, options.indent)?;
                if plain_string(key) {
                    writer.push(key)?;
                } else {
                    writer.quote(key)?;
                }
                writer.push(":")?;
                if is_collection(graph.node(*item)?) {
                    writer.push("\n")?;
                    yaml_node(graph, *item, depth + 1, options, writer)?;
                } else {
                    writer.push(" ")?;
                    scalar_output(graph.node(*item)?, true, writer)?;
                    writer.push("\n")?;
                }
            }
        }
        _ => {
            writer.indent(depth, options.indent)?;
            scalar_output(node, true, writer)?;
            writer.push("\n")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(source: &str, operation: &str) -> Converted {
        convert(
            "yaml-json",
            source,
            &BTreeMap::from([("operation".into(), operation.into())]),
        )
        .expect("conversion")
    }
    #[test]
    fn exact_numbers_never_enter_floating_point() {
        let result = run(
            "a: 9007199254740993\nb: -0\nc: 1.234567890123456789e-30\n",
            "YAML to JSON",
        );
        assert_eq!(
            result.text,
            "{\n  \"a\": 9007199254740993,\n  \"b\": -0,\n  \"c\": 1.234567890123456789e-30\n}"
        );
        assert_eq!(
            run("{\"a\":1E+1000,\"b\":-0.00}", "JSON to YAML").text,
            "a: 1E+1000\nb: -0.00\n"
        );
    }
    #[test]
    fn duplicate_alias_cycle_and_complex_keys_reject() {
        for source in [
            "a: 1\na: 2",
            "a: &a [*a]",
            "? [a,b]\n: c",
            "1: value",
            "a: !custom value",
        ] {
            assert!(
                convert("yaml-json", source, &BTreeMap::new()).is_err(),
                "{source}"
            );
        }
        assert!(
            convert(
                "yaml-json",
                "{\"a\":1,\"\\u0061\":2}",
                &BTreeMap::from([("operation".into(), "JSON to YAML".into())])
            )
            .is_err()
        );
    }
    #[test]
    fn shared_alias_nodes_expand_without_cloning() {
        assert_eq!(
            run("base: &b {x: 1}\ncopy: *b", "YAML to JSON").text,
            "{\n  \"base\": {\n    \"x\": 1\n  },\n  \"copy\": {\n    \"x\": 1\n  }\n}"
        );
        let mut graph = Graph::default();
        let mut id = graph.add(Node::String("x".into())).expect("node");
        for _ in 0..18 {
            id = graph.add(Node::Sequence(vec![id, id])).expect("node");
        }
        graph.roots.push(id);
        assert!(validate_graph(&graph).is_err());
        assert!(graph.nodes.len() < 20);
    }
    #[test]
    fn document_boundaries_and_empty_collections_are_explicit() {
        assert_eq!(
            run("a: 1\n---\nb: 2", "Format YAML").text,
            "a: 1\n---\nb: 2\n"
        );
        assert_eq!(run("[]", "JSON to YAML").text, "[]\n");
        assert_eq!(run("", "Format YAML").documents, 0);
        assert_eq!(run(" \n", "Format YAML").text, "null\n");
    }
    #[test]
    fn strings_and_block_values_remain_data_not_implicit_types() {
        assert_eq!(
            run("a: !!str 12\nb: >-\n  first\n  second", "YAML to JSON").text,
            "{\n  \"a\": \"12\",\n  \"b\": \"first second\"\n}"
        );
        for value in [
            "true",
            "012",
            "0x10",
            "null",
            "2026-01-02",
            "x:y",
            "first second",
            "\n",
        ] {
            assert!(!plain_string(value));
        }
        for value in ["yes", "on", "Ada", "_key", "TRUE"] {
            assert!(plain_string(value));
        }
        assert_eq!(
            run("{\"a\":\"yes\",\"b\":\"on\",\"c\":\"Ada\"}", "JSON to YAML").text,
            "a: yes\nb: on\nc: Ada\n"
        );
        assert_eq!(
            run("text: >-\n  first\n  second\n", "Format YAML").text,
            "text: \"first second\"\n"
        );
        assert_eq!(
            run("text: >-\n  word\n", "Format YAML").text,
            "text: word\n"
        );
    }
    #[test]
    fn literal_controls_cannot_hide_trailing_yaml_content() {
        for source in [
            "safe: 1\n\0hidden: 2",
            "\0",
            "name: x\u{01}y",
            "# comment\u{7f}\na: 1",
            "x: \u{ffff}",
        ] {
            let error =
                convert("yaml-json", source, &BTreeMap::new()).expect_err("disallowed literal");
            assert!(error.contains("disallowed literal character"), "{error}");
        }
        assert_eq!(
            run("a: \"\\0\\x7f\\x85\"", "YAML to JSON").text,
            "{\n  \"a\": \"\\u0000\\u007f\\u0085\"\n}"
        );
    }
    #[test]
    fn duplicate_decoded_keys_reject_before_silent_overwrite() {
        for source in [
            r#"{"a":1,"\u0061":2}"#,
            r#"{"😀":1,"\ud83d\ude00":2}"#,
            r#"{"outer":{"x":1,"x":2}}"#,
        ] {
            let error = convert(
                "yaml-json",
                source,
                &BTreeMap::from([("operation".into(), "JSON to YAML".into())]),
            )
            .expect_err("duplicate");
            assert!(error.contains("Duplicate mapping key"), "{error}");
        }
        for source in ["a: 1\n\"\\u0061\": 2", "&k key: 1\n*k : 2"] {
            assert!(
                convert("yaml-json", source, &BTreeMap::new())
                    .expect_err("duplicate")
                    .contains("Duplicate mapping key")
            );
        }
        let long = "界".repeat(1000);
        let error = duplicate_key_error(&long);
        assert!(error.len() < 512);
        assert!(error.contains('…'));
    }
    #[test]
    fn aliases_are_document_local_and_rebinding_uses_the_latest_anchor() {
        assert!(
            convert("yaml-json", "a: &x 1\n---\nb: *x", &BTreeMap::new())
                .expect_err("cross document")
                .contains("cross-document")
        );
        assert_eq!(
            run("a: &x 1\nb: *x\nc: &x 2\nd: *x", "YAML to JSON").text,
            "{\n  \"a\": 1,\n  \"b\": 1,\n  \"c\": 2,\n  \"d\": 2\n}"
        );
        assert_eq!(
            run("a: &x 1\n---\nb: &x 2\nc: *x", "YAML to JSON").documents,
            2
        );
        for source in ["&a [*a]", "&a [ &b [*a] ]"] {
            assert!(
                convert("yaml-json", source, &BTreeMap::new())
                    .expect_err("cycle")
                    .contains("Cyclic YAML aliases")
            );
        }
    }
    #[test]
    fn alias_reference_and_amplification_budgets_are_independent() {
        let mut source = "base: &b 0\ncopies: [".to_owned();
        source.push_str(&vec!["*b"; MAX_ALIASES].join(","));
        source.push(']');
        assert!(convert("yaml-json", &source, &BTreeMap::new()).is_ok());
        source.insert_str(source.len() - 1, ",*b");
        assert!(
            convert("yaml-json", &source, &BTreeMap::new())
                .expect_err("reference budget")
                .contains("10,000 alias")
        );
        let source = "a: &a [x,x,x,x,x,x,x,x,x,x]\nb: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a,*a]\nc: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b,*b]\nd: &d [*c,*c,*c,*c,*c,*c,*c,*c,*c,*c]\ne: [*d,*d,*d,*d,*d,*d,*d,*d,*d,*d]";
        assert!(
            convert("yaml-json", source, &BTreeMap::new())
                .expect_err("expanded nodes")
                .contains("100,000 nodes")
        );
    }
    #[test]
    fn parser_and_expanded_graph_depth_limits_agree_at_the_boundary() {
        for operation in ["Format YAML", "JSON to YAML"] {
            let source = format!("{}0{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
            assert!(
                convert(
                    "yaml-json",
                    &source,
                    &BTreeMap::from([("operation".into(), operation.into())])
                )
                .is_ok(),
                "{operation}"
            );
            let source = format!("[{source}]");
            assert!(
                convert(
                    "yaml-json",
                    &source,
                    &BTreeMap::from([("operation".into(), operation.into())])
                )
                .expect_err("depth")
                .contains("128")
            );
        }
        // The source has depth two, but chaining closed anchored collections can
        // create a much deeper expanded graph. Reject before recursive emission.
        let mut source = "- &a0 0\n".to_owned();
        for n in 1..=MAX_DEPTH {
            source.push_str(&format!("- &a{n} [*a{}]\n", n - 1));
        }
        assert!(
            convert("yaml-json", &source, &BTreeMap::new())
                .expect_err("expanded depth")
                .contains("128")
        );
    }
    #[test]
    fn input_and_document_budgets_include_exact_boundaries() {
        let input = "x".repeat(MAX_INPUT);
        assert_eq!(run(&input, "YAML to JSON").text.len(), MAX_INPUT + 2);
        assert!(
            convert("yaml-json", &(input + "x"), &BTreeMap::new())
                .expect_err("bytes")
                .contains("256 KiB")
        );
        let source = "---\nnull\n".repeat(MAX_DOCUMENTS);
        assert_eq!(run(&source, "YAML to JSON").documents, MAX_DOCUMENTS);
        assert!(
            convert("yaml-json", &(source + "---\nnull\n"), &BTreeMap::new())
                .expect_err("documents")
                .contains("128 YAML documents")
        );
    }
    #[test]
    fn output_and_scalar_expansion_are_bounded_before_unbounded_growth() {
        let mut writer = Writer::default();
        writer
            .push(&"x".repeat(MAX_OUTPUT))
            .expect("exact output bound");
        assert!(writer.push("é").is_err());
        assert_eq!(writer.text.len(), MAX_OUTPUT);
        let big = "x".repeat(64 * 1024);
        let source = format!("base: &x {big}\ncopies: [{}]", vec!["*x"; 16].join(","));
        assert!(
            convert("yaml-json", &source, &BTreeMap::new())
                .expect_err("scalar expansion")
                .contains("Expanded scalar text")
        );
        // Expanded decoded strings fit 1 MiB, but escaping them does not. The
        // output writer independently rejects, without returning partial text.
        let escaped = "\\u0001".repeat(20_000);
        let source = format!(
            "base: &x \"{escaped}\"\ncopies: [{}]",
            vec!["*x"; 9].join(",")
        );
        assert!(
            convert("yaml-json", &source, &BTreeMap::new())
                .expect_err("encoded output")
                .contains("Converted output exceeds")
        );
    }
    #[test]
    fn source_node_budget_counts_json_collection_members() {
        let source = format!("[{}]", vec!["0"; MAX_NODES - 1].join(","));
        let graph = JsonReader::parse(&source).expect("exact nodes");
        assert_eq!(graph.nodes.len(), MAX_NODES);
        assert_eq!(validate_graph(&graph).expect("expanded bound"), MAX_NODES);
        let source = format!("[{}]", vec!["0"; MAX_NODES].join(","));
        assert!(
            JsonReader::parse(&source)
                .expect_err("one extra root node")
                .contains("100,000 source nodes")
        );
    }
    #[test]
    fn tag_resolution_accepts_only_the_standard_string_tag() {
        for source in [
            "a: !!str 12",
            "a: !<tag:yaml.org,2002:str> 12",
            "%TAG !s! tag:yaml.org,2002:\n---\na: !s!str 12",
        ] {
            assert_eq!(run(source, "YAML to JSON").text, "{\n  \"a\": \"12\"\n}");
        }
        for source in [
            "a: !!int 12",
            "a: !!map {}",
            "%TAG !! tag:example.test,2026:\n---\na: !!str 12",
            "a: ! 12",
        ] {
            assert!(
                convert("yaml-json", source, &BTreeMap::new()).is_err(),
                "{source}"
            );
        }
    }
    #[test]
    fn multiple_directives_cannot_restore_a_shadowed_standard_tag() {
        for source in [
            "%TAG !! tag:example.org,2026:\n%TAG !s! tag:yaml.org,2002:\n---\na: !!str 12\n",
            "%TAG !! tag:example.org,2026:\n%YAML 1.2\n---\na: !!str 12\n",
            "%TAG !s! tag:yaml.org,2002:\n%TAG !s! tag:example.org,2026:\n---\na: !s!str 12\n",
            "%TAG !s! tag:yaml.org,2002:\n---\na: !s!str 12\n...\n---\nb: !s!str 13\n",
        ] {
            let error = convert("yaml-json", source, &BTreeMap::new()).expect_err("tag boundary");
            assert!(error.to_lowercase().contains("tag"), "{error}");
        }
        // All active handles must resolve, not only the last directive. Prefix
        // and suffix concatenate to the URI; either split is equivalent.
        for source in [
            "%TAG !s! tag:yaml.org,2002:\n%TAG !t! tag:yaml.org,2002:s\n---\na: !s!str 12\nb: !t!tr true\n",
            "%TAG !s! tag:yaml.org,2002:\n%YAML 1.2\n---\na: !s!str 12\nb: !!str true\n",
        ] {
            assert_eq!(
                run(source, "YAML to JSON").text,
                "{\n  \"a\": \"12\",\n  \"b\": \"true\"\n}"
            );
        }
    }
    #[test]
    fn tag_prepass_preserves_quoted_text_unicode_blocks_and_document_scope() {
        let source = "%TAG !s! tag:yaml.org,2002:\r\n---\r\nblock: |-\r\n  界😀 long block contents !s!str 12\r\n\"clé界\": !s!str 12\r\nquoted: \"!!str !custom %TAG\"\r\n...\r\n---\r\na: !!str true\r\n";
        assert_eq!(
            run(source, "YAML to JSON").text,
            "[\n  {\n    \"block\": \"界😀 long block contents !s!str 12\",\n    \"clé界\": \"12\",\n    \"quoted\": \"!!str !custom %TAG\"\n  },\n  {\n    \"a\": \"true\"\n  }\n]"
        );
        let source =
            "# !custom is only a comment\ra: !!str 12\rb: '!<tag:example.org,2026:kind>'\r";
        assert_eq!(
            run(source, "YAML to JSON").text,
            "{\n  \"a\": \"12\",\n  \"b\": \"!<tag:example.org,2026:kind>\"\n}"
        );
    }
    #[test]
    fn json_to_yaml_escapes_separator_and_control_data_without_folding() {
        let json = "{\"text\":\"a\u{85}b\u{2028}c\u{2029}d\u{7f}e\u{9f}f\",\"line\":\"x\\r\\ny\"}";
        let yaml = run(json, "JSON to YAML").text;
        assert_eq!(
            yaml,
            "text: \"a\\u0085b\\u2028c\\u2029d\\u007fe\\u009ff\"\nline: \"x\\r\\ny\"\n"
        );
        let converted = run(&yaml, "YAML to JSON").text;
        let expected: serde_json::Value = serde_json::from_str(json).expect("literal JSON");
        let actual: serde_json::Value = serde_json::from_str(&converted).expect("converted JSON");
        assert_eq!(actual, expected);
        assert!(!yaml.contains(['\u{85}', '\u{2028}', '\u{2029}', '\u{7f}', '\u{9f}']));
    }
    #[test]
    fn strict_schema_distinguishes_quoted_and_ambiguous_plain_scalars() {
        assert_eq!(run("a: TRUE\nb: Null\nc: ~\nd: +1\ne: .5\nf: 1.\ng: 1_000\nh: 0x10\ni: yes\nj: \"false\"","YAML to JSON").text,
            "{\n  \"a\": \"TRUE\",\n  \"b\": \"Null\",\n  \"c\": \"~\",\n  \"d\": \"+1\",\n  \"e\": \".5\",\n  \"f\": \"1.\",\n  \"g\": \"1_000\",\n  \"h\": \"0x10\",\n  \"i\": \"yes\",\n  \"j\": \"false\"\n}");
        let source =
            r#"{"empty":"","null":"null","unicode":"界","path":"a/b","line":"a\nb","astral":"😀"}"#;
        assert_eq!(
            run(source, "JSON to YAML").text,
            "empty: \"\"\n\"null\": \"null\"\nunicode: \"界\"\npath: \"a/b\"\nline: \"a\\nb\"\nastral: \"😀\"\n"
        );
    }
    #[test]
    fn sorting_is_recursive_for_yaml_and_never_reorders_sequences_or_json() {
        let source = "z: [3, 1, 2]\na: {z: 2, a: 1}\n---\nz: 0\na: 1";
        let parameters = BTreeMap::from([
            ("operation".into(), "Format YAML".into()),
            ("sort_keys".into(), "true".into()),
        ]);
        assert_eq!(
            convert("yaml-json", source, &parameters)
                .expect("sort")
                .text,
            "a:\n  a: 1\n  z: 2\nz:\n  - 3\n  - 1\n  - 2\n---\na: 1\nz: 0\n"
        );
        let sorted = convert(
            "yaml-json",
            source,
            &BTreeMap::from([("sort_keys".into(), "true".into())]),
        )
        .expect("json");
        assert_eq!(sorted.text, run(source, "YAML to JSON").text);
        assert_eq!(run("[1,2]", "JSON to YAML").documents, 1);
    }
    #[test]
    fn malformed_json_does_not_use_permissive_yaml_fallback() {
        for source in [
            " ",
            "\u{feff}{}",
            "[1,]",
            "{\"a\":1,}",
            "{a:1}",
            "+1",
            "01",
            "NaN",
            r#""\ud800""#,
            r#""\x41""#,
            "true false",
        ] {
            assert!(
                convert(
                    "yaml-json",
                    source,
                    &BTreeMap::from([("operation".into(), "JSON to YAML".into())])
                )
                .is_err(),
                "{source:?}"
            );
        }
        assert_eq!(run("", "JSON to YAML").documents, 0);
    }
}
