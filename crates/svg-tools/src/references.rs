//! Resource dependencies from the pinned renderer's selector and cascade semantics.
//! Instance trees are evaluated with the <use> parent context instead of treating
//! every source href as an unconditional paint dependency.
use crate::{Error, Result, SVG_NS, css};
use roxmltree::{Document, Node, NodeId};
use std::{collections::HashMap, sync::Arc};
const PROPERTIES: [&str; 8] = [
    "fill",
    "stroke",
    "filter",
    "clip-path",
    "mask",
    "marker-start",
    "marker-mid",
    "marker-end",
];
#[derive(Clone)]
struct Value {
    source: Arc<str>,
    important: bool,
}
type Values = [Option<Value>; 8];
#[derive(Clone)]
struct Action {
    index: usize,
    source: Arc<str>,
    important: bool,
}
type Pool = HashMap<(usize, usize), Arc<str>>;
fn intern(pool: &mut Pool, text: &str) -> Arc<str> {
    Arc::clone(
        pool.entry((text.as_ptr() as usize, text.len()))
            .or_insert_with(|| Arc::from(text)),
    )
}
// Match pinned usvg::svgtree::parse::resolve_href, including the case where
// both attributes exist. Do not retry the losing attribute for a missing ID.
pub(crate) fn use_href<'a, 'i>(node: Node<'a, 'i>) -> Option<&'a str> {
    node.attribute(("http://www.w3.org/1999/xlink", "href"))
        .or_else(|| node.attribute("href"))
}

fn inherited(index: usize) -> bool {
    matches!(index, 0 | 1 | 5 | 6 | 7)
}
fn add(
    actions: &mut Vec<Action>,
    pool: &mut Pool,
    name: &str,
    value: &str,
    important: bool,
    total: &mut usize,
) -> Result<()> {
    for (index, key) in PROPERTIES.iter().enumerate() {
        if name == *key || (name == "marker" && index >= 5) {
            *total += 1;
            if *total > 100_000 {
                return Err(Error::new(
                    "style-limit",
                    "SVG matched declarations exceed the bounded cascade budget.",
                ));
            }
            actions.push(Action {
                index,
                source: intern(pool, value),
                important,
            });
        }
    }
    Ok(())
}
fn resolve(actions: &[Action], parent: &Values) -> Values {
    let mut values: Values = std::array::from_fn(|_| None);
    for action in actions {
        let i = action.index;
        // Pinned usvg keeps an existing important value while traversing stable
        // ascending-specificity rules, then inline declarations. Mirror it for safety.
        if values[i].as_ref().is_some_and(|v| v.important) {
            continue;
        }
        values[i] = if action.source.as_ref() == "inherit" {
            parent[i].clone().or_else(|| {
                Some(Value {
                    source: Arc::from(if i == 0 { "black" } else { "none" }),
                    important: false,
                })
            })
        } else {
            Some(Value {
                source: Arc::clone(&action.source),
                important: action.important,
            })
        };
    }
    for i in 0..values.len() {
        if values[i].is_none() && inherited(i) {
            values[i] = parent[i].clone();
        }
    }
    values
}
struct Element<'a, 'i>(Node<'a, 'i>);
impl simplecss::Element for Element<'_, '_> {
    fn parent_element(&self) -> Option<Self> {
        self.0.parent_element().map(Self)
    }
    fn prev_sibling_element(&self) -> Option<Self> {
        self.0.prev_sibling_element().map(Self)
    }
    fn has_local_name(&self, name: &str) -> bool {
        self.0.tag_name().name() == name
    }
    fn attribute_matches(&self, name: &str, op: simplecss::AttributeOperator<'_>) -> bool {
        self.0.attribute(name).is_some_and(|v| op.matches(v))
    }
    fn pseudo_class_matches(&self, class: simplecss::PseudoClass<'_>) -> bool {
        matches!(class, simplecss::PseudoClass::FirstChild)
            && self.0.prev_sibling_element().is_none()
    }
}
fn rendered_source(node: Node<'_, '_>) -> bool {
    for ancestor in node.ancestors().skip(1) {
        if !ancestor.is_element() {
            continue;
        }
        match ancestor.tag_name().name() {
            "defs" | "symbol" => return false,
            "pattern" | "mask" | "marker" | "clipPath" | "filter" => return true,
            _ => {}
        }
    }
    true
}
fn source_clip_context(node: Node<'_, '_>) -> bool {
    for ancestor in node.ancestors().skip(1).filter(Node::is_element) {
        match ancestor.tag_name().name() {
            "clipPath" => return true,
            "pattern" | "mask" | "marker" | "filter" => return false,
            _ => {}
        }
    }
    false
}
fn instance_element(node: Node<'_, '_>) -> bool {
    matches!(
        node.tag_name().name(),
        "svg"
            | "g"
            | "symbol"
            | "a"
            | "switch"
            | "use"
            | "path"
            | "rect"
            | "circle"
            | "ellipse"
            | "line"
            | "polyline"
            | "polygon"
            | "text"
            | "tspan"
            | "textPath"
            | "image"
    )
}
struct ReferenceCache {
    items: HashMap<usize, Arc<[String]>>,
    count: usize,
    bytes: usize,
}
impl ReferenceCache {
    fn collect(
        &mut self,
        node: Node<'_, '_>,
        values: &Values,
        clipping: bool,
        out: &mut Vec<String>,
    ) -> Result<()> {
        let tag = node.tag_name().name();
        let paints = matches!(
            tag,
            "path"
                | "rect"
                | "circle"
                | "ellipse"
                | "line"
                | "polyline"
                | "polygon"
                | "text"
                | "tspan"
                | "textPath"
        );
        for (i, value) in values.iter().enumerate() {
            let applies = match i {
                // usvg paints clip geometry black and never resolves its stroke.
                0 | 1 => paints && !clipping,
                5 | 6 | 7 => matches!(tag, "path" | "line" | "polyline" | "polygon"),
                _ => !matches!(
                    tag,
                    "defs"
                        | "style"
                        | "title"
                        | "desc"
                        | "metadata"
                        | "linearGradient"
                        | "radialGradient"
                        | "stop"
                ),
            };
            if !applies {
                continue;
            }
            let Some(value) = value else { continue };
            let identity = Arc::as_ptr(&value.source) as *const u8 as usize;
            if !self.items.contains_key(&identity) {
                let found = css::local_references(&value.source)?;
                if found.iter().any(|id| id.len() > 1024) {
                    return Err(Error::new(
                        "reference-limit",
                        "SVG reference identifiers exceed 1,024 bytes.",
                    ));
                }
                self.items.insert(identity, Arc::from(found));
            }
            if let Some(found) = self.items.get(&identity) {
                self.count = self.count.saturating_add(found.len());
                self.bytes = self
                    .bytes
                    .saturating_add(found.iter().map(String::len).sum::<usize>());
                if self.count > 100_000 || self.bytes > 32 * 1024 * 1024 {
                    return Err(Error::new(
                        "reference-limit",
                        "SVG resource graph exceeds its bounded edge or identifier budget.",
                    ));
                }
                out.extend(found.iter().cloned());
            }
        }
        Ok(())
    }
}
fn instance<'a, 'i>(
    node: Node<'a, 'i>,
    parent: &Values,
    clipping: bool,
    plans: &HashMap<NodeId, Vec<Action>>,
    ids: &HashMap<&'a str, Node<'a, 'i>>,
    cache: &mut ReferenceCache,
    stack: &mut Vec<NodeId>,
    visits: &mut usize,
    out: &mut Vec<String>,
) -> Result<()> {
    if !instance_element(node) {
        return Ok(());
    }
    if stack.contains(&node.id()) {
        return Err(Error::new(
            "cyclic-reference",
            "Cyclic SVG instance references are unsupported.",
        ));
    }
    if stack.len() >= 128 {
        return Err(Error::new(
            "reference-limit",
            "SVG instance nesting exceeds 128.",
        ));
    }
    *visits += 1;
    if *visits > 100_000 {
        return Err(Error::new(
            "reference-limit",
            "SVG instance expansion exceeds 100,000 elements.",
        ));
    }
    stack.push(node.id());
    let values = resolve(
        plans.get(&node.id()).map(Vec::as_slice).unwrap_or_default(),
        parent,
    );
    cache.collect(node, &values, clipping, out)?;
    if node.has_tag_name((SVG_NS, "use")) {
        if let Some(href) = use_href(node) {
            if let Some(target) = href.strip_prefix('#').and_then(|id| ids.get(id)) {
                instance(
                    *target, &values, clipping, plans, ids, cache, stack, visits, out,
                )?;
            }
        }
    } else {
        for child in node.children().filter(Node::is_element) {
            instance(
                child, &values, clipping, plans, ids, cache, stack, visits, out,
            )?;
        }
    }
    stack.pop();
    Ok(())
}
pub fn effective(doc: &Document<'_>) -> Result<HashMap<NodeId, Vec<String>>> {
    let mut sheet = simplecss::StyleSheet::new();
    for style in doc
        .descendants()
        .filter(|n| n.has_tag_name((SVG_NS, "style")))
    {
        if style.attribute("type").is_some_and(|t| t != "text/css") {
            continue;
        }
        if let Some(text) = style.text() {
            sheet.parse_more(text);
        }
    }
    let elements: Vec<_> = doc.descendants().filter(Node::is_element).collect();
    if sheet.rules.len() > 4096 || sheet.rules.len().saturating_mul(elements.len()) > 1_000_000 {
        return Err(Error::new(
            "style-limit",
            "SVG stylesheet matching exceeds the bounded rule/element budget.",
        ));
    }
    let mut pool = Pool::new();
    let mut plans = HashMap::new();
    let mut total = 0usize;
    let mut ids = HashMap::new();
    for node in &elements {
        if let Some(id) = node.attribute("id") {
            ids.insert(id, *node);
        }
        let mut actions = Vec::new();
        for name in PROPERTIES {
            if let Some(value) = node.attribute(name) {
                add(&mut actions, &mut pool, name, value, false, &mut total)?;
            }
        }
        for rule in &sheet.rules {
            if rule.selector.matches(&Element(*node)) {
                for d in &rule.declarations {
                    add(
                        &mut actions,
                        &mut pool,
                        d.name,
                        d.value,
                        d.important,
                        &mut total,
                    )?;
                }
            }
        }
        if let Some(text) = node.attribute("style") {
            for d in simplecss::DeclarationTokenizer::from(text) {
                add(
                    &mut actions,
                    &mut pool,
                    d.name,
                    d.value,
                    d.important,
                    &mut total,
                )?;
            }
        }
        plans.insert(node.id(), actions);
    }
    let mut computed: HashMap<NodeId, Values> = HashMap::new();
    let mut result = HashMap::new();
    let mut cache = ReferenceCache {
        items: HashMap::new(),
        count: 0,
        bytes: 0,
    };
    let mut visits = 0;
    for node in elements {
        let parent = node
            .parent_element()
            .and_then(|n| computed.get(&n.id()))
            .cloned()
            .unwrap_or_else(|| std::array::from_fn(|_| None));
        let values = resolve(
            plans.get(&node.id()).map(Vec::as_slice).unwrap_or_default(),
            &parent,
        );
        let mut refs = Vec::new();
        if rendered_source(node) {
            let clipping = source_clip_context(node);
            cache.collect(node, &values, clipping, &mut refs)?;
            if node.has_tag_name((SVG_NS, "use")) {
                if let Some(href) = use_href(node) {
                    if let Some(target) = href.strip_prefix('#').and_then(|id| ids.get(id)) {
                        instance(
                            *target,
                            &values,
                            clipping,
                            &plans,
                            &ids,
                            &mut cache,
                            &mut vec![node.id()],
                            &mut visits,
                            &mut refs,
                        )?;
                    }
                }
            }
        }
        refs.sort();
        refs.dedup();
        result.insert(node.id(), refs);
        computed.insert(node.id(), values);
    }
    Ok(result)
}
