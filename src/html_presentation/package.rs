//! Declarative compatibility with Folio's portable HTML packet. No exporter scripts run.
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use base64::Engine;
use craft_html::{Lexer, Tag, Token};
use serde::Deserialize;
use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};

use super::{MAX_SLIDES, MAX_SOURCE_BYTES, import, resources::ResourceBuilder};

#[derive(Deserialize)]
pub(super) struct Packet {
    deck: Deck,
    #[serde(deserialize_with = "assets")]
    assets: HashMap<String, Vec<u8>>,
}

#[derive(Deserialize)]
struct Deck {
    name: String,
    #[serde(default)]
    source: String,
    #[serde(deserialize_with = "slides")]
    slides: Vec<Slide>,
    #[serde(default, deserialize_with = "layers")]
    metadata: HashMap<String, Layer>,
    #[serde(default, deserialize_with = "layers")]
    edits: HashMap<String, Layer>,
}

#[derive(Deserialize)]
struct Slide {
    id: String,
    title: String,
    html: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Layer {
    text: Option<String>,
    size: Option<f64>,
    weight: Option<u16>,
    italic: Option<bool>,
    color: Option<String>,
    width: Option<f64>,
    line_height: Option<f64>,
    baseline: Option<f64>,
    align: Option<String>,
    tracking: Option<f64>,
    font_family: Option<String>,
    native_svg: Option<NativeSvg>,
    html_text: Option<bool>,
    html_object: Option<bool>,
    base_transform: Option<String>,
    matrix: Option<[f64; 6]>,
    crop: Option<[f64; 4]>,
    #[serde(flatten)]
    extra: HashMap<String, IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NativeSvg {
    x: Option<f64>,
    y: Option<f64>,
    unit_scale: Option<f64>,
    font_family: Option<String>,
}

pub(super) fn extract(source: &str) -> Result<Option<Packet>, String> {
    let mut lexer = Lexer::new(source);
    let mut packet = None;
    let mut count = 0;
    while let Some(token) = lexer.next() {
        count += 1;
        if count > 250_000 {
            return Err("HTML token limit exceeded".into());
        }
        if let Token::Start(tag) = token {
            if tag.name == "script" {
                let content = lexer.raw_content("script");
                if tag.attr("id").as_deref() == Some("folio-package") {
                    if packet.is_some() {
                        return Err("Duplicate presentation package".into());
                    }
                    if !tag
                        .attr("type")
                        .is_some_and(|v| v.eq_ignore_ascii_case("application/json"))
                    {
                        return Err("Presentation package must contain declarative JSON".into());
                    }
                    packet = Some(
                        serde_json::from_str(content)
                            .map_err(|e| format!("Invalid presentation package: {e}"))?,
                    );
                }
            } else if matches!(
                tag.name.as_str(),
                "style" | "textarea" | "iframe" | "xmp" | "plaintext" | "noscript"
            ) {
                lexer.raw_content(&tag.name);
            }
        }
    }
    Ok(packet)
}

pub(super) fn prepare(
    packet: Packet,
    path: &Path,
    resources: &mut ResourceBuilder,
) -> Result<import::Prepared, String> {
    let deck = packet.deck;
    if deck.name.len() > 1000 || deck.source.len() > MAX_SOURCE_BYTES {
        return Err("Packed presentation text exceeds its limit".into());
    }
    resources.set_embedded_assets(packet.assets);
    // The source supplies styles and shared glyphs. The ordered slide array is authoritative.
    let mut prepared = import::prepare(&deck.source, path, resources)?;
    prepared.title = Some(deck.name);
    prepared.slides.clear();
    let mut total = 0_usize;
    let mut applied = HashSet::new();
    for slide in deck.slides {
        let materialized = materialize(
            &slide.html,
            &deck.metadata,
            &deck.edits,
            resources,
            &mut applied,
        )?;
        let html = import::sanitize(&materialized, path, resources)?;
        total = total.saturating_add(html.len());
        if total > MAX_SOURCE_BYTES * 2 {
            return Err("Expanded packed slides exceed the 32 MiB preview limit".into());
        }
        prepared.slides.push(import::Slide {
            title: Some(slide.title),
            html,
        });
    }
    if deck.edits.keys().any(|id| !applied.contains(id)) {
        resources
            .warn("Some saved edits refer to missing or unsupported objects and were not applied.");
    }
    prepared.document = false;
    (prepared.width, prepared.height) = prepared
        .slides
        .first()
        .and_then(|s| import::dimensions(&s.html))
        .unwrap_or((1920.0, 1080.0));
    Ok(prepared)
}

fn slides<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Slide>, D::Error> {
    struct Slides;
    impl<'de> Visitor<'de> for Slides {
        type Value = Vec<Slide>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("1–500 slide objects")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Self::Value, A::Error> {
            let mut slides = Vec::new();
            let mut ids = HashSet::new();
            let mut total = 0_usize;
            while let Some(slide) = sequence.next_element::<Slide>()? {
                if slides.len() >= MAX_SLIDES
                    || slide.id.is_empty()
                    || slide.id.len() > 100
                    || !ids.insert(slide.id.clone())
                    || slide.title.len() > 1000
                    || slide.html.len() > 700_000
                {
                    return Err(serde::de::Error::custom(
                        "Invalid, duplicate, oversized, or excessive slides",
                    ));
                }
                total = total.saturating_add(slide.html.len());
                if total > MAX_SOURCE_BYTES {
                    return Err(serde::de::Error::custom(
                        "Packed slide markup exceeds 16 MiB",
                    ));
                }
                slides.push(slide);
            }
            if slides.is_empty() {
                return Err(serde::de::Error::custom("Presentation has no slides"));
            }
            Ok(slides)
        }
    }
    d.deserialize_seq(Slides)
}

fn assets<'de, D: serde::Deserializer<'de>>(d: D) -> Result<HashMap<String, Vec<u8>>, D::Error> {
    struct Assets;
    impl<'de> Visitor<'de> for Assets {
        type Value = HashMap<String, Vec<u8>>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("bounded base64 assets")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut assets = HashMap::new();
            let mut total = 0_usize;
            while let Some(name) = map.next_key::<String>()? {
                if assets.len() >= 512
                    || assets.contains_key(&name)
                    || !name.starts_with("assets/")
                    || name.len() > 500
                    || name.contains('\\')
                    || name.chars().any(char::is_control)
                    || name
                        .split('/')
                        .any(|p| p.is_empty() || p == "." || p == "..")
                {
                    return Err(serde::de::Error::custom(
                        "Invalid or duplicate packed asset path",
                    ));
                }
                let encoded = map.next_value::<String>()?;
                if encoded.len() > MAX_SOURCE_BYTES {
                    return Err(serde::de::Error::custom(
                        "Packed asset exceeds 16 MiB encoded limit",
                    ));
                }
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(encoded)
                    .map_err(serde::de::Error::custom)?;
                total = total.saturating_add(bytes.len());
                if bytes.len() > 64 * 1024 * 1024 || total > 128 * 1024 * 1024 {
                    return Err(serde::de::Error::custom(
                        "Packed assets exceed preview limits",
                    ));
                }
                assets.insert(name, bytes);
            }
            Ok(assets)
        }
    }
    d.deserialize_map(Assets)
}

fn layers<'de, D: serde::Deserializer<'de>>(d: D) -> Result<HashMap<String, Layer>, D::Error> {
    struct Layers;
    impl<'de> Visitor<'de> for Layers {
        type Value = HashMap<String, Layer>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("bounded declarative layers")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut layers = HashMap::new();
            while let Some(key) = map.next_key::<String>()? {
                if layers.len() >= 10_000 || key.len() > 100 || layers.contains_key(&key) {
                    return Err(serde::de::Error::custom(
                        "Invalid or excessive layer identifiers",
                    ));
                }
                let layer: Layer = map.next_value()?;
                if layer.text.as_ref().is_some_and(|s| s.len() > 700_000)
                    || layer.extra.len() > 100
                    || layer.font_family.as_ref().is_some_and(|s| s.len() > 500)
                    || layer.color.as_ref().is_some_and(|s| s.len() > 256)
                    || layer.align.as_ref().is_some_and(|s| s.len() > 32)
                    || layer
                        .base_transform
                        .as_ref()
                        .is_some_and(|s| s.len() > 4096)
                    || layer
                        .native_svg
                        .as_ref()
                        .and_then(|n| n.font_family.as_ref())
                        .is_some_and(|s| s.len() > 500)
                {
                    return Err(serde::de::Error::custom("Oversized presentation layer"));
                }
                layers.insert(key, layer);
            }
            Ok(layers)
        }
    }
    d.deserialize_map(Layers)
}

struct Node<'a> {
    tag: Tag<'a>,
    start: usize,
    inner: usize,
}

#[derive(Default)]
struct PatchBudget {
    seen: HashSet<String>,
    bytes: usize,
}

fn materialize(
    html: &str,
    metadata: &HashMap<String, Layer>,
    edits: &HashMap<String, Layer>,
    resources: &mut ResourceBuilder,
    applied: &mut HashSet<String>,
) -> Result<String, String> {
    if edits.is_empty() {
        return Ok(html.to_owned());
    }
    let mut lexer = Lexer::new(html);
    let mut stack: Vec<Node<'_>> = Vec::new();
    let mut changes: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let mut budget = PatchBudget::default();
    let mut tokens = 0;
    while lexer.pos() < html.len() {
        let start = lexer.pos();
        let Some(token) = lexer.next() else {
            break;
        };
        tokens += 1;
        if tokens > 100_000 {
            return Err("Packed slide token limit exceeded".into());
        }
        match token {
            Token::Start(tag) => {
                if matches!(
                    tag.name.as_str(),
                    "script" | "style" | "iframe" | "textarea"
                ) {
                    lexer.raw_content(&tag.name);
                    continue;
                }
                if tag.self_close
                    || matches!(
                        tag.name.as_str(),
                        "img"
                            | "br"
                            | "hr"
                            | "input"
                            | "source"
                            | "track"
                            | "meta"
                            | "link"
                            | "wbr"
                    )
                {
                    patch_node(
                        Node {
                            tag,
                            start,
                            inner: lexer.pos(),
                        },
                        lexer.pos(),
                        metadata,
                        edits,
                        resources,
                        applied,
                        &mut changes,
                        &mut budget,
                    );
                } else {
                    if stack.len() >= 128 {
                        return Err("Packed slide nesting limit exceeded".into());
                    }
                    stack.push(Node {
                        tag,
                        start,
                        inner: lexer.pos(),
                    });
                }
            }
            Token::End(name) => {
                if let Some(index) = stack.iter().rposition(|node| node.tag.name == name) {
                    let node = stack.remove(index);
                    stack.truncate(index);
                    patch_node(
                        node,
                        start,
                        metadata,
                        edits,
                        resources,
                        applied,
                        &mut changes,
                        &mut budget,
                    );
                }
            }
            Token::Text(_) => {}
        }
    }
    changes.sort_by_key(|(range, _)| range.start);
    let mut result = String::new();
    let mut cursor = 0;
    for (range, replacement) in changes {
        if range.start < cursor {
            resources.warn("An overlapping nested text edit was omitted.");
            continue;
        }
        result.push_str(
            html.get(cursor..range.start)
                .ok_or("Invalid saved edit boundary")?,
        );
        result.push_str(&replacement);
        cursor = range.end;
        if result.len() > 2 * MAX_SOURCE_BYTES {
            return Err("Expanded saved edits exceed preview limits".into());
        }
    }
    result.push_str(html.get(cursor..).ok_or("Invalid saved edit boundary")?);
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn patch_node(
    node: Node<'_>,
    end: usize,
    metadata: &HashMap<String, Layer>,
    edits: &HashMap<String, Layer>,
    resources: &mut ResourceBuilder,
    applied: &mut HashSet<String>,
    changes: &mut Vec<(std::ops::Range<usize>, String)>,
    budget: &mut PatchBudget,
) {
    let Some(id) = node.tag.attr("data-node") else {
        return;
    };
    let (Some(base), Some(patch)) = (metadata.get(&id), edits.get(&id)) else {
        return;
    };
    if !budget.seen.insert(id.clone()) {
        resources.warn("A duplicate saved object identifier was not edited twice.");
        return;
    }
    let text_edit = patch.text.is_some()
        || patch.size.is_some()
        || patch.weight.is_some()
        || patch.color.is_some()
        || patch.italic.is_some();
    let text = if text_edit {
        patch.text.as_deref().or(base.text.as_deref()).unwrap_or("")
    } else {
        ""
    };
    let extra_strings = base.base_transform.as_ref().map_or(0, String::len)
        + base.font_family.as_ref().map_or(0, String::len)
        + base
            .native_svg
            .as_ref()
            .and_then(|n| n.font_family.as_ref())
            .map_or(0, String::len)
        + base.color.as_ref().map_or(0, String::len)
        + patch.color.as_ref().map_or(0, String::len);
    let estimate = node
        .inner
        .saturating_sub(node.start)
        .saturating_mul(6)
        .saturating_add(text.len().saturating_mul(6))
        .saturating_add(if base.native_svg.is_some() && text_edit {
            text.bytes()
                .filter(|b| *b == b'\n')
                .count()
                .saturating_add(1)
                .saturating_mul(160)
        } else {
            0
        })
        .saturating_add(extra_strings.saturating_mul(6))
        .saturating_add(2048);
    if budget.bytes.saturating_add(estimate) > MAX_SOURCE_BYTES {
        resources
            .warn("Some saved edits exceed the bounded text expansion limit and were omitted.");
        return;
    }
    budget.bytes += estimate;
    applied.insert(id);
    if !patch.extra.is_empty() {
        resources.warn("Some saved edit properties are unsupported and were omitted.");
    }
    let mut style = node.tag.attr("style").unwrap_or_default();
    let mut transform = None;
    if let Some(matrix) = patch.matrix {
        if matrix
            .iter()
            .enumerate()
            .all(|(i, v)| v.is_finite() && v.abs() <= if i < 4 { 100.0 } else { 100_000.0 })
            && (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs() >= 0.000001
        {
            let value = format!(
                "matrix({}) {}",
                matrix
                    .iter()
                    .map(f64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
                base.base_transform.as_deref().unwrap_or("")
            );
            if base.html_text == Some(true) || base.html_object == Some(true) {
                style.push_str(&format!(";transform:{value};transform-origin:0 0;"));
            } else {
                transform = Some(value);
            }
        } else {
            resources.warn("An invalid saved object transformation was omitted.");
        }
    }
    if let Some(crop) = patch.crop {
        if crop.iter().all(|v| v.is_finite() && (0.0..1.0).contains(v))
            && crop[0] + crop[2] < 0.99
            && crop[1] + crop[3] < 0.99
        {
            style.push_str(&format!(
                ";clip-path:inset({}% {}% {}% {}%);",
                crop[1] * 100.0,
                crop[2] * 100.0,
                crop[3] * 100.0,
                crop[0] * 100.0
            ));
        } else {
            resources.warn("An invalid saved crop was omitted.");
        }
    }
    let text_change = patch.text.is_some()
        || patch.size.is_some()
        || patch.weight.is_some()
        || patch.color.is_some()
        || patch.italic.is_some();
    if text_change {
        if let Some(text) = patch
            .text
            .as_deref()
            .or(base.text.as_deref())
            .filter(|_| base.text.is_some())
        {
            let size = finite(patch.size.or(base.size), 32.0, 0.1, 10_000.0);
            let weight = patch.weight.or(base.weight).unwrap_or(400).clamp(1, 1000);
            let color = patch
                .color
                .as_deref()
                .or(base.color.as_deref())
                .unwrap_or("#111");
            let italic = if patch.italic.or(base.italic).unwrap_or(false) {
                "italic"
            } else {
                "normal"
            };
            let content = if base.html_text == Some(true) {
                style.push_str(&format!(";font-size:{size}px;font-weight:{weight};font-style:{italic};color:{color};white-space:pre-wrap;"));
                craft_html::escape(text)
            } else if let Some(native) = &base.native_svg {
                let scale = finite(native.unit_scale, 1.0, 0.0001, 100_000.0);
                let x = finite(native.x, 0.0, -1_000_000.0, 1_000_000.0);
                let y = finite(native.y, size, -1_000_000.0, 1_000_000.0);
                let family =
                    craft_html::escape_dq(native.font_family.as_deref().unwrap_or("Arial"));
                let lines = text
                    .split('\n')
                    .enumerate()
                    .map(|(i, line)| {
                        format!(
                            "<tspan x=\"{x}\" y=\"{}\">{}</tspan>",
                            y + i as f64 * size / scale * 1.25,
                            craft_html::escape(line)
                        )
                    })
                    .collect::<String>();
                format!(
                    "<text font-family=\"{family}\" font-size=\"{}\" font-weight=\"{weight}\" font-style=\"{italic}\" fill=\"{}\">{lines}</text>",
                    size / scale,
                    craft_html::escape_dq(color)
                )
            } else {
                let width = finite(base.width, 1000.0, 1.0, 100_000.0).max(size);
                let line_height = finite(base.line_height, 1.25, 0.1, 1000.0);
                let line_height = if line_height > 5.0 {
                    line_height / size
                } else {
                    line_height
                };
                let padding = (finite(base.baseline, 0.0, -100_000.0, 100_000.0)
                    - finite(base.size, size, 0.1, 10_000.0) * 1.05)
                    .max(0.0);
                let align = base
                    .align
                    .as_deref()
                    .filter(|v| matches!(*v, "left" | "right" | "center" | "justify"))
                    .unwrap_or("left");
                let tracking = finite(base.tracking, 0.0, -100.0, 100.0);
                let family = base
                    .font_family
                    .as_deref()
                    .unwrap_or("system-ui,sans-serif");
                let css = craft_html::escape_dq(&format!(
                    "font-family:{family};font-size:{size}px;font-weight:{weight};font-style:{italic};color:{color};line-height:{line_height};letter-spacing:{tracking}em;white-space:pre-wrap;overflow-wrap:break-word;text-align:{align};padding-top:{padding}px;margin:0"
                ));
                format!(
                    "<foreignObject width=\"{width}\" height=\"1080\" style=\"overflow:visible\"><div xmlns=\"http://www.w3.org/1999/xhtml\" style=\"{css}\">{}</div></foreignObject>",
                    craft_html::escape(text)
                )
            };
            if !node.tag.self_close && end >= node.inner {
                changes.push((node.inner..end, content));
            } else {
                resources.warn("A text edit on an empty or self-closing object was omitted.");
            }
        } else {
            resources.warn("A saved text edit has no supported text metadata.");
        }
    }
    let mut opening = format!("<{}", node.tag.name);
    for (name, value) in node.tag.attributes() {
        if !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_:.".contains(&b))
        {
            continue;
        }
        if name.eq_ignore_ascii_case("style")
            || (transform.is_some() && name.eq_ignore_ascii_case("transform"))
        {
            continue;
        }
        opening.push_str(&format!(" {name}=\"{}\"", craft_html::escape_dq(&value)));
    }
    if !style.is_empty() {
        opening.push_str(&format!(" style=\"{}\"", craft_html::escape_dq(&style)));
    }
    if let Some(transform) = transform {
        opening.push_str(&format!(
            " transform=\"{}\"",
            craft_html::escape_dq(&transform)
        ));
    }
    opening.push_str(if node.tag.self_close { "/>" } else { ">" });
    changes.push((node.start..node.inner, opening));
}

fn finite(value: Option<f64>, fallback: f64, min: f64, max: f64) -> f64 {
    value
        .filter(|n| n.is_finite() && (min..=max).contains(n))
        .unwrap_or(fallback)
}
