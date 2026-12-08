//! Conservative XML layout: validated syntax, original markup slices, no entity resolution.
use crate::{
    Field, FieldKind, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter,
};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use roxmltree::{Document, ParsingOptions};
use serde_json::json;
use std::ops::Range;

const MAX_DEPTH: usize = 128;
const MAX_NODES: usize = 20_000;
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "xml-validator",
        name: "XML Validator",
        category: "Developer",
        description: "Check UTF-8 XML 1.0 well-formedness and namespaces locally. DTDs are rejected; no schema validation or external resources.",
        input_label: "XML document",
        input_hint: "<root><item id=\"1\">text</item></root>",
        fields: &[],
    },
    Tool {
        id: "xml-formatter",
        name: "XML Formatter",
        category: "Developer",
        description: "Reindent element-only layout while preserving original markup. Mixed content, CDATA, character-reference text and xml:space subtrees stay unchanged.",
        input_label: "XML document",
        input_hint: "<root><item id=\"1\"/><item id=\"2\"/></root>",
        fields: &[Field {
            key: "indent",
            label: "Indentation",
            default: "2 spaces",
            kind: FieldKind::Choice(&["2 spaces", "4 spaces", "Tab"]),
        }],
    },
];

#[derive(Debug)]
enum Item {
    Element(usize),
    Raw(Range<usize>),
    Layout(Range<usize>),
}
#[derive(Debug)]
struct Element {
    open: Range<usize>,
    close: Option<Range<usize>>,
    full: Range<usize>,
    children: Vec<Item>,
    preserve: bool,
}
struct Syntax {
    elements: Vec<Element>,
    outer: Vec<Item>,
    maximum_depth: usize,
    nodes: usize,
    attributes: usize,
}
fn add_item(syntax: &mut Syntax, stack: &[usize], item: Item) {
    if let Some(parent) = stack.last() {
        syntax.elements[*parent].children.push(item);
    } else {
        syntax.outer.push(item);
    }
}
fn xml_space(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}
fn syntax(input: &str) -> Result<Syntax, String> {
    let mut reader = Reader::from_str(input);
    reader.config_mut().check_comments = true;
    let mut tree = Syntax {
        elements: Vec::new(),
        outer: Vec::new(),
        maximum_depth: 0,
        nodes: 0,
        attributes: 0,
    };
    let mut stack = Vec::new();
    loop {
        let start = reader.buffer_position() as usize;
        let event = reader
            .read_event()
            .map_err(|_| format!("Invalid XML syntax near byte {}.", reader.error_position()))?;
        let end = reader.buffer_position() as usize;
        if end > input.len()
            || start > end
            || !input.is_char_boundary(start)
            || !input.is_char_boundary(end)
        {
            return Err("XML parser returned an invalid source boundary.".into());
        }
        let span = start..end;
        let empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(tag) | Event::Empty(tag) => {
                for attribute in tag.attributes() {
                    attribute.map_err(|_| "Invalid or duplicate XML attribute syntax.")?;
                    tree.attributes += 1;
                    if tree.attributes > MAX_NODES {
                        return Err("XML exceeds 20,000 attributes.".into());
                    }
                }
                let depth = stack.len() + 1;
                if depth > MAX_DEPTH { return Err("XML nesting exceeds 128 element levels.".into()); }
                tree.maximum_depth = tree.maximum_depth.max(depth);
                tree.nodes += 1;
                let index = tree.elements.len();
                tree.elements.push(Element { open: span.clone(), close: None, full: span, children: Vec::new(), preserve: false });
                add_item(&mut tree, &stack, Item::Element(index));
                if !empty { stack.push(index); }
            }
            Event::End(_) => {
                let index = stack.pop().ok_or("An XML closing tag has no opening tag.")?;
                tree.elements[index].full.end = end;
                tree.elements[index].close = Some(span);
            }
            Event::Text(_) => {
                tree.nodes += 1;
                if xml_space(&input.as_bytes()[span.clone()]) {
                    add_item(&mut tree, &stack, Item::Layout(span));
                } else {
                    if let Some(index) = stack.last() { tree.elements[*index].preserve = true; }
                    add_item(&mut tree, &stack, Item::Raw(span));
                }
            }
            Event::CData(_) | Event::GeneralRef(_) => {
                tree.nodes += 1;
                // Even whitespace character references / empty CDATA are intentional source data.
                if let Some(index) = stack.last() { tree.elements[*index].preserve = true; }
                add_item(&mut tree, &stack, Item::Raw(span));
            }
            Event::PI(instruction) if instruction.target().eq_ignore_ascii_case(b"xml") => {
                return Err("The processing-instruction target xml is reserved in every letter case.".into());
            }
            Event::Comment(_) | Event::PI(_) => {
                tree.nodes += 1;
                add_item(&mut tree, &stack, Item::Raw(span));
            }
            Event::Decl(declaration) => {
                if start != 0 {
                    return Err("An XML declaration must be first, immediately after the optional BOM.".into());
                }
                // roxmltree checks declaration structure but permits prefix-like names
                // and arbitrary standalone values. Validate every raw pseudo-attribute.
                let content = std::str::from_utf8(&declaration).map_err(|_| "Invalid declaration encoding.")?;
                let declaration = BytesStart::from_content(content, 3);
                let mut previous = None;
                for attribute in declaration.attributes() {
                    let attribute = attribute.map_err(|_| "Invalid or repeated XML declaration property.")?;
                    let rank = match attribute.key.as_ref() {
                        b"version" => {
                            if attribute.value.as_ref() != b"1.0" {
                                return Err("Only XML version 1.0 is supported.".into());
                            }
                            0
                        }
                        b"encoding" => {
                            if !attribute.value.as_ref().eq_ignore_ascii_case(b"UTF-8") {
                                return Err("Only UTF-8 XML declarations are supported; convert the file to UTF-8 first.".into());
                            }
                            1
                        }
                        b"standalone" => {
                            if attribute.value.as_ref() != b"yes" && attribute.value.as_ref() != b"no" {
                                return Err("XML standalone must be exactly yes or no.".into());
                            }
                            2
                        }
                        _ => return Err("Unknown XML declaration property.".into()),
                    };
                    if previous.is_none() && rank != 0 || previous.is_some_and(|old| rank <= old) {
                        return Err("XML declaration requires version, then optional encoding and standalone in that order.".into());
                    }
                    previous = Some(rank);
                }
                if previous.is_none() { return Err("XML declaration requires version 1.0.".into()); }
                add_item(&mut tree, &stack, Item::Raw(span));
            }
            Event::DocType(_) => return Err("DOCTYPE declarations are unsupported, including empty or internal DTDs. No external resources are read.".into()),
            Event::Eof => break,
        }
        if tree.nodes > MAX_NODES {
            return Err("XML exceeds 20,000 syntax nodes.".into());
        }
    }
    if !stack.is_empty() {
        return Err("XML contains an unclosed element.".into());
    }
    Ok(tree)
}
fn document(input: &str, limit: usize) -> Result<Document<'_>, String> {
    Document::parse_with_options(
        input,
        ParsingOptions {
            allow_dtd: false,
            // roxmltree 0.20 represents a declaration with tab/LF after xml as a PI.
            // Preflight validates that legal declaration and excludes it from syntax_nodes.
            nodes_limit: (limit + 2) as u32,
        },
    )
    .map_err(|error| {
        let position = error.pos();
        let detail: String = error.to_string().chars().take(240).collect();
        format!(
            "XML is not well formed at line {}, column {}: {detail}",
            position.row, position.col
        )
    })
}

struct Bounded(String);
impl Bounded {
    fn push(&mut self, value: &str) -> Result<(), String> {
        if self.0.len().saturating_add(value.len()) > MAX_OUTPUT_BYTES {
            return Err("Formatted XML exceeds the 4 MiB output limit.".into());
        }
        self.0.push_str(value);
        Ok(())
    }
    fn source(&mut self, input: &str, range: &Range<usize>) -> Result<(), String> {
        self.push(input.get(range.clone()).ok_or("Invalid XML source span.")?)
    }
    fn newline(&mut self, depth: usize, indent: &str) -> Result<(), String> {
        self.push("\n")?;
        for _ in 0..depth {
            self.push(indent)?;
        }
        Ok(())
    }
}
fn render(
    index: usize,
    depth: usize,
    input: &str,
    syntax: &Syntax,
    indent: &str,
    output: &mut Bounded,
) -> Result<(), String> {
    let element = &syntax.elements[index];
    // Pure text/whitespace leaves and all protected subtrees are copied exactly.
    if element.preserve
        || element.close.is_none()
        || element
            .children
            .iter()
            .all(|item| matches!(item, Item::Layout(_)))
    {
        return output.source(input, &element.full);
    }
    output.source(input, &element.open)?;
    for child in &element.children {
        match child {
            Item::Layout(_) => {}
            Item::Element(index) => {
                output.newline(depth + 1, indent)?;
                render(*index, depth + 1, input, syntax, indent, output)?;
            }
            Item::Raw(range) => {
                output.newline(depth + 1, indent)?;
                output.source(input, range)?;
            }
        }
    }
    output.newline(depth, indent)?;
    output.source(
        input,
        element.close.as_ref().ok_or("Missing XML closing span.")?,
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This XML tool is unavailable.")?;
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|field| field.key == key)
            .ok_or("Unknown XML tool option.")?;
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err("Choose a valid indentation style.".into());
        }
    }
    let bom = input.starts_with('\u{feff}');
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    if input.starts_with('\u{feff}') {
        return Err("Only one initial UTF-8 byte-order mark is permitted.".into());
    }
    let mut syntax = syntax(input)?;
    let doc = document(input, MAX_NODES)?;
    for node in doc.descendants() {
        if let Some(instruction) = node.pi() {
            if instruction.target.contains(':') {
                return Err(
                    "Processing-instruction targets must be namespace-free names without a colon."
                        .into(),
                );
            }
            let tail = input
                .get(node.range())
                .and_then(|raw| raw.strip_prefix("<?"))
                .and_then(|raw| raw.strip_prefix(instruction.target))
                .ok_or("XML parsers disagree about a processing-instruction boundary.")?;
            if tail != "?>" && !tail.starts_with([' ', '\t', '\r', '\n']) {
                return Err("Processing-instruction data must be separated from its target by XML whitespace.".into());
            }
        }
    }
    // The event preflight bounds nesting/node allocation; the DOM validates namespaces,
    // duplicate attributes, character references, document structure and XML 1.0 characters.
    for node in doc.descendants().filter(|node| node.is_element()) {
        if node
            .attribute((XML_NAMESPACE, "space"))
            .is_some_and(|value| value != "default")
        {
            let start = node.range().start;
            // Source-order element starts are monotonic; avoid an O(n²) correspondence scan.
            let index = syntax
                .elements
                .binary_search_by_key(&start, |element| element.open.start)
                .map_err(|_| "XML parsers disagree about an element boundary.")?;
            syntax.elements[index].preserve = true;
        }
    }
    if id == "xml-validator" {
        let root = doc.root_element();
        return Output::json(&json!({
            "valid": true,
            "xml_version": "1.0",
            "encoding": "UTF-8",
            "root": root.tag_name().name(),
            "root_namespace": root.tag_name().namespace(),
            "elements": syntax.elements.len(),
            "maximum_depth": syntax.maximum_depth,
            "syntax_nodes": syntax.nodes,
            "attributes": syntax.attributes
        }));
    }
    let indent = match parameter(params, "indent", "2 spaces") {
        "2 spaces" => "  ",
        "4 spaces" => "    ",
        "Tab" => "\t",
        _ => return Err("Choose a valid indentation style.".into()),
    };
    let mut output = Bounded(String::new());
    if bom {
        output.push("\u{feff}")?;
    }
    for item in &syntax.outer {
        match item {
            Item::Element(index) => render(*index, 0, input, &syntax, indent, &mut output)?,
            Item::Raw(range) | Item::Layout(range) => output.source(input, range)?,
        }
    }
    // Added indentation can introduce at most roughly twice the original syntax-node count.
    // Check well-formedness again without applying the input-only 1 MiB ceiling to output.
    document(
        output.0.strip_prefix('\u{feff}').unwrap_or(&output.0),
        MAX_NODES * 3,
    )?;
    Ok(Output {
        text: output.0,
        extension: "xml",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    fn format(input: &str) -> String {
        run("xml-formatter", input, &Parameters::new())
            .expect("valid XML")
            .text
    }
    #[test]
    fn shared_xml_fixtures_match_public_output() {
        let fixtures: Value =
            serde_json::from_str(include_str!("../../../docs/testing/utilities-xml.json"))
                .expect("fixture JSON");
        for case in fixtures["cases"].as_array().expect("cases") {
            let parameters: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let output = crate::run(
                case["id"].as_str().expect("id"),
                case["input"].as_str().expect("input"),
                &parameters,
            )
            .expect("valid case");
            assert_eq!(
                output.extension,
                case["expectedExtension"].as_str().expect("extension")
            );
            if let Some(expected) = case.get("expectedJson") {
                assert_eq!(
                    &serde_json::from_str::<Value>(&output.text).expect("JSON"),
                    expected
                );
            }
            if let Some(expected) = case.get("expectedEquals") {
                assert_eq!(output.text, expected.as_str().expect("text"));
            }
        }
    }
    #[test]
    fn preserves_mixed_content_references_cdata_and_space_subtrees_exactly() {
        for input in [
            "<p>Hello <b>world</b>!</p>",
            "<r>&#32;<a/></r>",
            "<r>&#x20;<a/></r>",
            "<r>&amp;<a/></r>",
            "<r><![CDATA[ ]]><a/></r>",
            "<r><![CDATA[]]><a/></r>",
            "<r>\u{a0}<a/></r>",
            "<r>\u{feff}</r>",
            "<r> \t\r\n </r>",
            "<r xml:space='preserve'>  <a><b/></a> </r>",
            "<r xml:space='preserve'><a xml:space='default'><b/></a></r>",
            "<r xml:space='unexpected'><a/></r>",
        ] {
            assert_eq!(format(input), input);
        }
        assert_eq!(
            format("<r><p>Hello <b>world</b>!</p><a/></r>"),
            "<r>\n  <p>Hello <b>world</b>!</p>\n  <a/>\n</r>"
        );
        assert_eq!(
            format("<r><p>&#32;<a/></p></r>"),
            "<r>\n  <p>&#32;<a/></p>\n</r>"
        );
    }
    #[test]
    fn retains_markup_spelling_namespaces_comments_declaration_and_bom() {
        let input = "\u{feff}<?xml version='1.0' encoding='utf-8'?>\r\n<!--before--><p:r xmlns:p='urn:test' z='&#x20;' a = \"&amp;\"><!--in--><?work keep?><p:x /></p:r>\r\n";
        let output = format(input);
        assert_eq!(
            output,
            "\u{feff}<?xml version='1.0' encoding='utf-8'?>\r\n<!--before--><p:r xmlns:p='urn:test' z='&#x20;' a = \"&amp;\">\n  <!--in-->\n  <?work keep?>\n  <p:x />\n</p:r>\r\n"
        );
        assert_eq!(format(&output), output, "formatting must be idempotent");
        for separator in ["\t", "\n", "\r\n"] {
            let declaration = format!("<?xml{separator}version='1.0'?><r/>");
            assert_eq!(format(&declaration), declaration);
        }
        for instruction in ["<?pi?>", "<?pi data?>", "<?pi\tdata?>", "<?pi\n?data?>"] {
            let document = format!("{instruction}<r/>");
            assert_eq!(format(&document), document);
        }
        let stylesheet = "<?xml-stylesheet type='text/xsl' href='local.xsl'?><r/>";
        assert_eq!(format(stylesheet), stylesheet);
        for standalone in ["yes", "no"] {
            let input = format!("<?xml version='1.0' standalone='{standalone}'?><r/>");
            assert_eq!(format(&input), input);
        }
    }
    #[test]
    fn rejects_dtd_invalid_xml_versions_encoding_and_document_errors() {
        for input in [
            "<!DOCTYPE r><r/>",
            "<!DOCTYPE r []><r/>",
            "<!DOCTYPE r [<!ENTITY a 'text'>]><r>&a;</r>",
            "<!DOCTYPE r SYSTEM 'file:///private/data'><r/>",
            "<?xml version='1.1'?><r/>",
            "<?xml version='1.0' encoding='ISO-8859-1'?><r/>",
            "<?xml version='1.0' standalone='maybe'?><r/>",
            "<?xml version='1.0' standalone='YES'?><r/>",
            "<?xml version='1.0' standalone='&#121;es'?><r/>",
            "<?xml version='1.0' encodingExtra='UTF-8'?><r/>",
            "<?xml version='1.0' standaloneExtra='yes'?><r/>",
            "<?xml version='1.0' standalone='yes' encoding='UTF-8'?><r/>",
            "<?xml version='1.0' version='1.0'?><r/>",
            "<?XML version='1.0'?><r/>",
            "<r><?XmL a?></r>",
            "<r><?pi=data?></r>",
            "<r><?pi?data?></r>",
            "<?pi:data value?><r/>",
            "<r><?xml\tversion='1.0'?></r>",
            "\n<?xml version='1.0'?><r/>",
            "<!--before--><?xml\nversion='1.0'?><r/>",
            "\u{feff}\u{feff}<r/>",
            "<r>&bogus;</r>",
            "<r>&#0;</r>",
            "<r>\u{b}</r>",
            "<r a='1' a='2'/>",
            "<p:r/>",
            "<r xmlns:a='x' xmlns:b='x' a:n='1' b:n='2'/>",
            "<r><!--a--b--></r>",
            "<a/><b/>",
            "<a><b></a>",
            "text<r/>",
            "<r/><!--unfinished",
            "",
        ] {
            for id in ["xml-validator", "xml-formatter"] {
                assert!(
                    run(id, input, &Parameters::new()).is_err(),
                    "accepted {input}"
                );
            }
        }
    }
    #[test]
    fn enforces_depth_nodes_input_and_bounded_output() {
        let input = format!("{}{}", "<r>".repeat(MAX_DEPTH), "</r>".repeat(MAX_DEPTH));
        assert!(run("xml-validator", &input, &Parameters::new()).is_ok());
        assert!(
            run(
                "xml-validator",
                &format!("<r>{input}</r>"),
                &Parameters::new()
            )
            .is_err()
        );
        let nodes = format!("<r>{}</r>", "<a/>".repeat(MAX_NODES - 1));
        assert!(run("xml-validator", &nodes, &Parameters::new()).is_ok());
        assert!(
            run(
                "xml-validator",
                &format!("<?xml\tversion='1.0'?>{nodes}"),
                &Parameters::new()
            )
            .is_ok()
        );
        assert!(
            run(
                "xml-validator",
                &nodes.replace("</r>", "<a/></r>"),
                &Parameters::new()
            )
            .is_err()
        );
        assert!(
            run(
                "xml-validator",
                &" ".repeat(MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
        let expanded = format!(
            "{}{}{}",
            "<r>".repeat(MAX_DEPTH - 1),
            "<a/>".repeat(10_000),
            "</r>".repeat(MAX_DEPTH - 1)
        );
        let wide_indent: Parameters = [("indent".to_owned(), "4 spaces".to_owned())]
            .into_iter()
            .collect();
        assert!(
            run("xml-formatter", &expanded, &wide_indent).is_err(),
            "indentation expansion must be bounded"
        );
        let mut out = Bounded("x".repeat(MAX_OUTPUT_BYTES));
        assert!(out.push("y").is_err());
        assert_eq!(out.0.len(), MAX_OUTPUT_BYTES);
    }
}
