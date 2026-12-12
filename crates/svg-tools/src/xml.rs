use crate::{Control, Error, Inspection, Options, Result, SVG_NS, checkpoint, css, numbers};
use base64::Engine;
use roxmltree::{Document, Node};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
};

pub struct Sanitized {
    pub text: String,
    pub width: f64,
    pub height: f64,
    pub inspection: Inspection,
    pub diagnostics: Vec<String>,
}
struct Edit {
    range: Range<usize>,
    replacement: String,
}
fn note(notes: &mut Vec<String>, text: &str) {
    if notes.len() < 32 && !notes.iter().any(|n| n == text) {
        notes.push(text.into());
    }
}
fn preflight(source: &str, control: &dyn Control) -> Result<bool> {
    if source.len() > crate::MAX_SOURCE_BYTES {
        return Err(Error::new("source-limit", "SVG source exceeds 1 MiB."));
    }
    let mut reader = quick_xml::Reader::from_str(source);
    let mut depth = 0usize;
    let mut nodes = 0;
    let mut root_seen = false;
    let mut explicit_default = false;
    loop {
        checkpoint(control)?;
        let event = reader
            .read_event()
            .map_err(|_| Error::new("invalid-xml", "Malformed XML."))?;
        let element = match event {
            quick_xml::events::Event::DocType(_) => {
                return Err(Error::new(
                    "doctype-not-supported",
                    "DTD and custom entities are not supported.",
                ));
            }
            quick_xml::events::Event::Start(e) => {
                depth += 1;
                Some(e)
            }
            quick_xml::events::Event::Empty(e) => {
                if depth + 1 > crate::MAX_DEPTH {
                    return Err(Error::new(
                        "depth-limit",
                        "SVG nesting exceeds 128 elements.",
                    ));
                }
                Some(e)
            }
            quick_xml::events::Event::End(_) => {
                depth = depth.saturating_sub(1);
                None
            }
            quick_xml::events::Event::Eof => break,
            _ => None,
        };
        if depth > crate::MAX_DEPTH {
            return Err(Error::new(
                "depth-limit",
                "SVG nesting exceeds 128 elements.",
            ));
        }
        if let Some(e) = element {
            nodes += 1;
            if nodes > crate::MAX_NODES {
                return Err(Error::new(
                    "node-limit",
                    "SVG element count exceeds 20,000.",
                ));
            }
            let mut attrs = 0;
            for a in e.attributes() {
                let a = a.map_err(|_| Error::new("invalid-xml", "Malformed XML attribute."))?;
                attrs += 1;
                if attrs > 128 {
                    return Err(Error::new(
                        "attribute-limit",
                        "An SVG element exceeds 128 attributes.",
                    ));
                }
                if !root_seen && a.key.as_ref() == b"xmlns" {
                    explicit_default = true;
                }
            }
            root_seen = true;
        }
    }
    Ok(explicit_default)
}
fn parse(source: &str) -> Result<Document<'_>> {
    Document::parse_with_options(
        source,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: crate::MAX_NODES as u32 * 4,
        },
    )
    .map_err(|e| Error {
        class: "invalid-xml".into(),
        message: "Malformed XML or duplicate expanded attributes.".into(),
        line: Some(e.pos().row),
        column: Some(e.pos().col),
    })
}
fn editor(namespace: Option<&str>) -> bool {
    namespace.is_some_and(|s| {
        matches!(
            s,
            "http://www.inkscape.org/namespaces/inkscape"
                | "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"
                | "http://ns.adobe.com/AdobeIllustrator/10.0/"
                | "http://ns.adobe.com/AdobeSVGViewerExtensions/3.0/"
        )
    })
}
fn allowed(name: &str) -> bool {
    matches!(
        name,
        "svg"
            | "g"
            | "defs"
            | "symbol"
            | "use"
            | "a"
            | "switch"
            | "title"
            | "desc"
            | "metadata"
            | "style"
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
            | "linearGradient"
            | "radialGradient"
            | "stop"
            | "pattern"
            | "clipPath"
            | "mask"
            | "marker"
            | "image"
            | "filter"
            | "feBlend"
            | "feColorMatrix"
            | "feComponentTransfer"
            | "feComposite"
            | "feConvolveMatrix"
            | "feDiffuseLighting"
            | "feDisplacementMap"
            | "feDistantLight"
            | "feDropShadow"
            | "feFlood"
            | "feFuncA"
            | "feFuncB"
            | "feFuncG"
            | "feFuncR"
            | "feGaussianBlur"
            | "feImage"
            | "feMerge"
            | "feMergeNode"
            | "feMorphology"
            | "feOffset"
            | "fePointLight"
            | "feSpecularLighting"
            | "feSpotLight"
            | "feTile"
            | "feTurbulence"
    )
}
fn empty_group(node: Node<'_, '_>) -> bool {
    node.has_tag_name((SVG_NS, "g"))
        && node.attributes().len() == 0
        && node.children().all(|c| {
            c.is_comment()
                || (c.is_text() && c.text().unwrap_or_default().trim().is_empty())
                || (c.is_element() && empty_group(c))
        })
}
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn image_allowed(value: &str, total: &mut usize, pixels: &mut u64) -> Result<bool> {
    let Some((header, encoded)) = value.split_once(',') else {
        return Ok(false);
    };
    let format = match header {
        "data:image/png;base64" => image::ImageFormat::Png,
        "data:image/jpeg;base64" | "data:image/jpg;base64" => image::ImageFormat::Jpeg,
        "data:image/webp;base64" => image::ImageFormat::WebP,
        _ => return Ok(false),
    };
    if encoded.len() > crate::MAX_SOURCE_BYTES {
        return Err(Error::new(
            "image-limit",
            "Embedded raster data exceeds its byte budget.",
        ));
    }
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| Error::new("invalid-image", "Embedded image Base64 is malformed."))?;
    *total = total
        .checked_add(data.len())
        .ok_or_else(|| Error::new("image-limit", "Embedded raster budget exceeded."))?;
    if *total > 768 * 1024 {
        return Err(Error::new(
            "image-limit",
            "Embedded raster data exceeds 768 KiB in total.",
        ));
    }
    let reader = image::ImageReader::with_format(std::io::Cursor::new(&data), format);
    let (w, h) = reader
        .into_dimensions()
        .map_err(|_| Error::new("invalid-image", "Embedded raster header is invalid."))?;
    *pixels = pixels
        .checked_add(u64::from(w) * u64::from(h))
        .ok_or_else(|| Error::new("image-limit", "Embedded image dimensions overflow."))?;
    if w == 0 || h == 0 || w > 16384 || h > 16384 || *pixels > 4_000_000 {
        return Err(Error::new(
            "image-limit",
            "Embedded raster images exceed 4 million pixels.",
        ));
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(32 * 1024 * 1024);
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(&data), format);
    reader.limits(limits);
    reader.decode().map_err(|_| {
        Error::new(
            "invalid-image",
            "Embedded image data is malformed or exceeds its decode budget.",
        )
    })?;
    Ok(true)
}
fn apply(source: &str, mut edits: Vec<Edit>) -> Result<String> {
    edits.sort_by_key(|e| (e.range.start, std::cmp::Reverse(e.range.end)));
    let mut out = String::new();
    let mut position = 0;
    for edit in edits {
        if edit.range.start < position {
            continue;
        }
        out.push_str(&source[position..edit.range.start]);
        out.push_str(&edit.replacement);
        position = edit.range.end;
        if out.len() > crate::MAX_OUTPUT_BYTES {
            return Err(Error::new("output-limit", "Optimized SVG exceeds 4 MiB."));
        }
    }
    out.push_str(&source[position..]);
    if out.len() > crate::MAX_OUTPUT_BYTES {
        return Err(Error::new("output-limit", "Optimized SVG exceeds 4 MiB."));
    }
    Ok(out)
}
fn length(value: Option<&str>) -> Result<Option<f64>> {
    let Some(value) = value else { return Ok(None) };
    let Ok(l) = value.parse::<svgtypes::Length>() else {
        return Ok(None);
    };
    use svgtypes::LengthUnit::{Cm, Em, Ex, In, Mm, None as Unitless, Pc, Percent, Pt, Px};
    let factor = match l.unit {
        Unitless | Px => 1.,
        In => 96.,
        Cm => 96. / 2.54,
        Mm => 96. / 25.4,
        Pt => 96. / 72.,
        Pc => 16.,
        Percent | Em | Ex => return Ok(Option::None),
    };
    let n = l.number * factor;
    if !n.is_finite() || n <= 0. {
        return Err(Error::new(
            "invalid-dimensions",
            "SVG dimensions must be finite and positive.",
        ));
    }
    Ok(Some(n))
}
pub fn dimensions(root: Node<'_, '_>) -> Result<(f64, f64)> {
    let width = length(root.attribute("width"))?;
    let height = length(root.attribute("height"))?;
    let view = root
        .attribute("viewBox")
        .and_then(|v| v.parse::<svgtypes::ViewBox>().ok());
    let pair = match (width, height, view) {
        (Some(w), Some(h), _) => (w, h),
        (Some(w), None, Some(v)) => (w, w * v.h / v.w),
        (None, Some(h), Some(v)) => (h * v.w / v.h, h),
        (None, None, Some(v)) => (v.w, v.h),
        (w, h, None) => (w.unwrap_or(300.), h.unwrap_or(150.)),
    };
    if !pair.0.is_finite() || !pair.1.is_finite() || pair.0 <= 0. || pair.1 <= 0. {
        return Err(Error::new(
            "invalid-dimensions",
            "SVG has invalid intrinsic dimensions.",
        ));
    }
    Ok(pair)
}
fn filter_limits(node: Node<'_, '_>) -> Result<()> {
    fn list(node: Node<'_, '_>, name: &str, max: usize) -> Result<Vec<f64>> {
        let Some(value) = node.attribute(name) else {
            return Ok(Vec::new());
        };
        let mut numbers = Vec::new();
        for n in svgtypes::NumberListParser::from(value) {
            let n = n.map_err(|_| {
                Error::new("filter-limit", "A filter numeric parameter is malformed.")
            })?;
            if !n.is_finite() || numbers.len() >= max {
                return Err(Error::new(
                    "filter-limit",
                    "A filter parameter exceeds its supported budget.",
                ));
            }
            numbers.push(n);
        }
        Ok(numbers)
    }
    let name = node.tag_name().name();
    if name == "feConvolveMatrix" {
        if list(node, "order", 2)?
            .iter()
            .any(|n| *n < 1. || *n > 25. || n.fract() != 0.)
        {
            return Err(Error::new(
                "filter-limit",
                "Convolution order must be integer1..25 per axis.",
            ));
        }
        list(node, "kernelMatrix", 625)?;
    }
    if name == "feTurbulence"
        && list(node, "numOctaves", 1)?
            .iter()
            .any(|n| *n < 0. || *n > 8. || n.fract() != 0.)
    {
        return Err(Error::new(
            "filter-limit",
            "Turbulence supports integer0..8 octaves.",
        ));
    }
    if name == "feMorphology"
        && list(node, "radius", 2)?
            .iter()
            .any(|n| *n < 0. || *n > 128.)
    {
        return Err(Error::new(
            "filter-limit",
            "Morphology radius must be0..128.",
        ));
    }
    Ok(())
}
pub fn sanitize(source: &str, options: &Options, control: &dyn Control) -> Result<Sanitized> {
    let original_source_bytes = source.len();
    let explicit_default = preflight(source, control)?;
    let original = parse(source)?;
    let root = original.root_element();
    let mut notes = Vec::new();
    if root.tag_name().name() != "svg" {
        return Err(Error::new(
            "not-svg",
            "The XML root must be an SVG element.",
        ));
    }
    let normalized;
    let source = if root.tag_name().namespace() == Some(SVG_NS) {
        source
    } else if root.tag_name().namespace().is_none() && !explicit_default {
        let at = root.range().start + 4;
        normalized = format!("{} xmlns=\"{}\"{}", &source[..at], SVG_NS, &source[at..]);
        note(
            &mut notes,
            "Added the missing SVG namespace to the root; explicitly rebound child namespaces remain unchanged.",
        );
        &normalized
    } else {
        return Err(Error::new(
            "not-svg",
            "The root declares an incompatible or empty SVG namespace.",
        ));
    };
    let doc = parse(source)?;
    let root = doc.root_element();
    let (width, height) = dimensions(root)?;
    let mut edits = Vec::new();
    let mut operations = 0;
    let mut embedded = 0;
    let mut image_pixels = 0;
    let mut histogram = BTreeMap::new();
    let has_styles = doc.descendants().any(|n| n.has_tag_name((SVG_NS, "style")));
    let mut skip_until = 0;
    let mut filters = 0;
    for node in doc.descendants() {
        checkpoint(control)?;
        if node.range().start < skip_until {
            continue;
        }
        if node.is_pi() {
            edits.push(Edit {
                range: node.range(),
                replacement: String::new(),
            });
            note(
                &mut notes,
                "Removed XML processing instructions; external stylesheets are never loaded.",
            );
            continue;
        }
        if node.is_comment() {
            if options.remove_comments {
                edits.push(Edit {
                    range: node.range(),
                    replacement: String::new(),
                });
            }
            continue;
        }
        if node.is_text() {
            if options.collapse_whitespace
                && !has_styles
                && node.text().unwrap_or_default().trim().is_empty()
                && !node.ancestors().any(|n| {
                    n.is_element()
                        && (matches!(
                            n.tag_name().name(),
                            "text" | "tspan" | "textPath" | "style" | "title" | "desc" | "metadata"
                        ) || n.attribute(("http://www.w3.org/XML/1998/namespace", "space"))
                            == Some("preserve"))
                })
            {
                edits.push(Edit {
                    range: node.range(),
                    replacement: String::new(),
                });
            }
            continue;
        }
        if !node.is_element() {
            continue;
        }
        let name = node.tag_name().name();
        *histogram.entry(name.to_owned()).or_insert(0usize) += 1;
        let foreign = node.tag_name().namespace() != Some(SVG_NS);
        let unsafe_element = foreign || !allowed(name);
        let remove = unsafe_element
            || (options.remove_metadata && name == "metadata")
            || (options.remove_title_desc && matches!(name, "title" | "desc"))
            || (options.remove_empty_groups && !has_styles && empty_group(node));
        if remove {
            skip_until = node.range().end;
            edits.push(Edit {
                range: node.range(),
                replacement: String::new(),
            });
            if unsafe_element {
                note(
                    &mut notes,
                    "Removed active, foreign-namespace or unsupported SVG elements from every preview and export.",
                );
            }
            continue;
        }
        filter_limits(node)?;
        if name == "filter" {
            filters += 1;
            if filters > 128 {
                return Err(Error::new("filter-limit", "SVG exceeds 128 filters."));
            }
        }
        if name == "text" {
            note(
                &mut notes,
                "SVG export retains text and its font declarations. Raster previews use only bundled Inter; unsupported fonts fall back and missing glyphs may differ.",
            );
        }
        if name == "style" {
            let css_source = node
                .children()
                .filter(|n| n.is_text())
                .filter_map(|n| n.text())
                .collect::<String>();
            let (safe, changed) = css::stylesheet(&css_source)?;
            if changed {
                let part = &source[node.range()];
                let mut reader = quick_xml::Reader::from_str(part);
                reader
                    .read_event()
                    .map_err(|_| Error::new("invalid-xml", "Malformed style element."))?;
                let open = reader.buffer_position() as usize;
                if let Some(close) = part.rfind("</") {
                    edits.push(Edit {
                        range: node.range().start + open..node.range().start + close,
                        replacement: escape(&safe),
                    });
                }
                note(
                    &mut notes,
                    "Removed external CSS resources and unsupported at-rules; safe ordinary declarations were retained.",
                );
            }
        }
        for a in node.attributes() {
            let name = a.name();
            let value = a.value();
            let mut remove = false;
            if name.to_ascii_lowercase().starts_with("on")
                || (a.namespace() == Some("http://www.w3.org/XML/1998/namespace") && name == "base")
            {
                remove = true;
                note(
                    &mut notes,
                    "Removed event handlers and xml:base from all output.",
                );
            }
            if options.remove_editor_data && editor(a.namespace()) {
                remove = true;
            }
            if options.remove_dimensions
                && node == root
                && a.namespace().is_none()
                && matches!(name, "width" | "height")
            {
                remove = true;
            }
            if matches!(name, "href" | "src") {
                let safe = css::local(value)
                    || ((node.tag_name().name() == "image" || node.tag_name().name() == "feImage")
                        && image_allowed(value, &mut embedded, &mut image_pixels)?);
                if !safe {
                    remove = true;
                    note(
                        &mut notes,
                        "Removed nonlocal links and unsupported embedded resources; local fragment references remain available.",
                    );
                }
            }
            if remove {
                edits.push(Edit {
                    range: a.range(),
                    replacement: String::new(),
                });
                continue;
            }
            if a.namespace().is_some() {
                continue;
            }
            if name == "style" {
                let (safe, changed) = css::inline(value)?;
                if changed {
                    edits.push(Edit {
                        range: a.range_value(),
                        replacement: escape(&safe),
                    });
                    note(
                        &mut notes,
                        "Removed resource-loading CSS declarations while retaining safe inline styles.",
                    );
                }
                continue;
            }
            if matches!(
                name,
                "fill"
                    | "stroke"
                    | "filter"
                    | "clip-path"
                    | "mask"
                    | "marker"
                    | "marker-start"
                    | "marker-mid"
                    | "marker-end"
                    | "cursor"
                    | "color-profile"
            ) {
                if !css::safe_value(value)? {
                    edits.push(Edit {
                        range: a.range(),
                        replacement: String::new(),
                    });
                    note(&mut notes, "Removed an external SVG resource reference.");
                    continue;
                }
            }
            if let Some(rounded) =
                numbers::attribute(name, value, options.precision.digits(), &mut operations)?
            {
                if rounded != value {
                    edits.push(Edit {
                        range: a.range_value(),
                        replacement: escape(&rounded),
                    });
                }
            }
        }
    }
    // Stable source-span edits retain original namespace declarations and all meaningful text bytes.
    if options.remove_dimensions && root.attribute("viewBox").is_none() {
        let name_end = source[root.range().start + 1..]
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .map(|i| root.range().start + 1 + i)
            .ok_or_else(|| Error::new("invalid-xml", "Missing root name."))?;
        edits.push(Edit {
            range: name_end..name_end,
            replacement: format!(" viewBox=\"0 0 {width} {height}\""),
        });
        note(
            &mut notes,
            "Added a viewBox while removing root dimensions to preserve the original viewport and aspect ratio.",
        );
    }
    let text = apply(source, edits)?;
    let output = parse(&text)?;
    let (width, height) = if options.remove_dimensions {
        (width, height)
    } else {
        dimensions(output.root_element())?
    };
    reference_budget(&output)?;
    if has_styles && (options.remove_empty_groups || options.collapse_whitespace) {
        note(
            &mut notes,
            "Kept structural groups and whitespace when stylesheets could depend on their selectors.",
        );
    }
    histogram.clear();
    for node in output.descendants().filter(Node::is_element) {
        *histogram
            .entry(node.tag_name().name().to_owned())
            .or_insert(0usize) += 1;
    }
    let inspection = Inspection {
        source_bytes: original_source_bytes,
        optimized_bytes: text.len(),
        original_elements: original.descendants().filter(Node::is_element).count(),
        optimized_elements: output.descendants().filter(Node::is_element).count(),
        element_counts: histogram,
        path_operations: operations,
        embedded_image_bytes: embedded,
    };
    Ok(Sanitized {
        text,
        width,
        height,
        inspection,
        diagnostics: notes,
    })
}
fn reference_budget(doc: &Document<'_>) -> Result<()> {
    let elements: Vec<_> = doc.descendants().filter(Node::is_element).collect();
    let mut positions = HashMap::new();
    let mut ids = HashMap::new();
    for (i, n) in elements.iter().enumerate() {
        positions.insert(n.id(), i);
        if let Some(id) = n.attribute("id") {
            if id.len() > 1024 {
                return Err(Error::new(
                    "reference-limit",
                    "SVG identifiers exceed 1,024 bytes.",
                ));
            }
            if ids.insert(id, i).is_some() {
                return Err(Error::new(
                    "duplicate-id",
                    "Duplicate SVG IDs are ambiguous and unsupported.",
                ));
            }
        }
    }
    let mut structural = vec![Vec::new(); elements.len()];
    let mut edges = vec![Vec::new(); elements.len()];
    for (i, n) in elements.iter().enumerate() {
        for child in n.children().filter(Node::is_element) {
            if let Some(j) = positions.get(&child.id()) {
                structural[i].push(*j);
                edges[i].push(*j);
            }
        }
        if n.has_tag_name((SVG_NS, "use")) {
            if let Some(href) = crate::references::use_href(*n).filter(|s| css::local(s)) {
                if let Some(j) = ids.get(&href[1..]) {
                    structural[i].push(*j);
                }
            }
        } else {
            for a in n.attributes() {
                if a.name() == "href" && css::local(a.value()) {
                    if let Some(j) = ids.get(&a.value()[1..]) {
                        structural[i].push(*j);
                        edges[i].push(*j);
                    }
                }
            }
        }
    }
    // Bound instance expansion before matching styles or walking cloned trees.
    validate_graph(&structural)?;
    let styled = crate::references::effective(doc)?;
    for (i, node) in elements.iter().enumerate() {
        if let Some(references) = styled.get(&node.id()) {
            for reference in references {
                if let Some(j) = ids.get(reference.as_str()) {
                    edges[i].push(*j);
                }
            }
        }
    }
    validate_graph(&edges)
}

fn validate_graph(edges: &[Vec<usize>]) -> Result<()> {
    fn cost(
        i: usize,
        edges: &[Vec<usize>],
        colors: &mut [u8],
        memo: &mut [usize],
        depth: usize,
    ) -> Result<usize> {
        if depth > 128 {
            return Err(Error::new(
                "reference-limit",
                "SVG reference nesting exceeds 128.",
            ));
        }
        if colors[i] == 1 {
            return Err(Error::new(
                "cyclic-reference",
                "Cyclic SVG references are unsupported.",
            ));
        }
        if colors[i] == 2 {
            return Ok(memo[i]);
        }
        colors[i] = 1;
        let mut value = 1usize;
        for j in &edges[i] {
            value = value
                .checked_add(cost(*j, edges, colors, memo, depth + 1)?)
                .ok_or_else(|| {
                    Error::new(
                        "reference-limit",
                        "SVG reference expansion exceeds its budget.",
                    )
                })?;
            if value > 100_000 {
                return Err(Error::new(
                    "reference-limit",
                    "SVG reference expansion exceeds 100,000 elements.",
                ));
            }
        }
        colors[i] = 2;
        memo[i] = value;
        Ok(value)
    }
    let mut colors = vec![0; edges.len()];
    let mut memo = vec![0; edges.len()];
    for i in 0..edges.len() {
        cost(i, edges, &mut colors, &mut memo, 0)?;
    }
    Ok(())
}
