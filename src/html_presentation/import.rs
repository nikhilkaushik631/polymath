use std::path::Path;

use craft_html::{Lexer, Tag, Token};

use super::resources::ResourceBuilder;

pub(super) struct Prepared {
    pub title: Option<String>,
    pub css: String,
    pub shared: String,
    pub slides: Vec<Slide>,
    pub document: bool,
    pub width: f64,
    pub height: f64,
}

pub(super) struct Slide {
    pub title: Option<String>,
    pub html: String,
}

struct Open {
    name: String,
    inner: usize,
    start: usize,
    slide: bool,
    reveal_section: bool,
    nested_section: bool,
    reveal_container: bool,
    title: Option<String>,
}

pub(super) fn prepare(
    source: &str,
    path: &Path,
    resources: &mut ResourceBuilder,
) -> Result<Prepared, String> {
    let mut lexer = Lexer::new(source);
    let mut stack: Vec<Open> = Vec::new();
    let mut templates = Vec::new();
    let mut sections = Vec::new();
    let mut shared_svg = Vec::new();
    let mut title = None;
    let mut css = String::new();
    let mut tokens = 0_usize;
    while lexer.pos() < source.len() {
        let start = lexer.pos();
        let Some(token) = lexer.next() else {
            break;
        };
        tokens += 1;
        if tokens > 250_000 {
            return Err("HTML exceeds the 250,000-token preview limit".into());
        }
        match token {
            Token::Start(tag) => {
                match tag.name.as_str() {
                    "script" => {
                        resources.warn("Imported JavaScript is disabled. Static slides and local media remain available.");
                        lexer.raw_content("script");
                        continue;
                    }
                    "style" => {
                        css.push_str("<style>");
                        css.push_str(&resources.css(lexer.raw_content("style"), path, 0));
                        css.push_str("</style>");
                        if css.len() > 4 * 1024 * 1024 {
                            return Err("HTML styles exceed the 4 MiB preview limit".into());
                        }
                        continue;
                    }
                    "iframe" | "object" | "textarea" | "xmp" | "plaintext" | "noscript" => {
                        lexer.raw_content(&tag.name);
                        continue;
                    }
                    "title" => {
                        if title.is_none() {
                            title = Some(
                                craft_html::unescape(lexer.raw_content("title"))
                                    .chars()
                                    .take(300)
                                    .collect(),
                            );
                        } else {
                            lexer.raw_content("title");
                        }
                        continue;
                    }
                    "link"
                        if tag.attr("rel").is_some_and(|s| {
                            s.split_ascii_whitespace()
                                .any(|v| v.eq_ignore_ascii_case("stylesheet"))
                        }) =>
                    {
                        if let Some(url) = tag
                            .attr("href")
                            .and_then(|s| resources.reference(&s, path, 0))
                        {
                            css.push_str("<link rel=\"stylesheet\" href=\"");
                            css.push_str(&craft_html::escape_dq(&url));
                            css.push_str("\">");
                        }
                        continue;
                    }
                    _ => {}
                }
                if void(&tag.name) || tag.self_close {
                    continue;
                }
                if stack.len() >= 128 {
                    return Err("HTML nesting exceeds the 128-level preview limit".into());
                }
                let reveal_container = tag
                    .attr("class")
                    .is_some_and(|s| s.split_ascii_whitespace().any(|c| c == "slides"));
                let reveal_section =
                    tag.name == "section" && stack.iter().any(|s| s.reveal_container);
                if reveal_section {
                    for parent in &mut stack {
                        if parent.reveal_section {
                            parent.nested_section = true;
                        }
                    }
                }
                let slide = tag.name == "template"
                    && tag.attr("id").is_some_and(|s| {
                        s.strip_prefix("slide-")
                            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                    });
                stack.push(Open {
                    name: tag.name.clone(),
                    inner: lexer.pos(),
                    start,
                    slide,
                    reveal_section,
                    nested_section: false,
                    reveal_container,
                    title: tag
                        .attr("aria-label")
                        .map(|s| s.chars().take(300).collect()),
                });
            }
            Token::End(name) => {
                let Some(index) = stack.iter().rposition(|open| open.name == name) else {
                    continue;
                };
                let open = stack.remove(index);
                stack.truncate(index);
                if open.name == "svg"
                    && !stack
                        .iter()
                        .any(|s| s.slide || s.reveal_section || s.name == "svg")
                {
                    shared_svg.push((open.start, lexer.pos()));
                }
                if open.slide && !stack.iter().any(|s| s.slide) {
                    templates.push((open.inner, start, open.title));
                } else if open.reveal_section && !open.nested_section {
                    sections.push((open.start, lexer.pos(), open.title));
                }
                if templates.len() > super::MAX_SLIDES || sections.len() > super::MAX_SLIDES {
                    return Err("HTML presentations are limited to 500 slides".into());
                }
            }
            Token::Text(_) => {}
        }
        if css.len() > 4 * 1024 * 1024 {
            return Err("HTML styles exceed the 4 MiB preview limit".into());
        }
    }
    let structured = !templates.is_empty() || !sections.is_empty();
    let mut ranges = if !templates.is_empty() {
        templates
    } else {
        sections
    };
    if ranges.is_empty() {
        ranges.push((0, source.len(), None));
    }
    ranges.sort_by_key(|(start, _, _)| *start);
    let mut slides = Vec::with_capacity(ranges.len());
    for (start, end, title) in ranges {
        let html = sanitize(
            source
                .get(start..end)
                .ok_or("Invalid HTML slide boundary")?,
            path,
            resources,
        )?;
        slides.push(Slide { title, html });
    }
    let mut shared = String::new();
    if structured {
        for (start, end) in shared_svg {
            shared.push_str(&sanitize(
                source
                    .get(start..end)
                    .ok_or("Invalid shared SVG boundary")?,
                path,
                resources,
            )?);
        }
    }
    let dimensions = slides.first().and_then(|s| dimensions(&s.html));
    let document = !structured && dimensions.is_none();
    let (width, height) = dimensions.unwrap_or((1920.0, 1080.0));
    Ok(Prepared {
        title,
        css,
        shared,
        slides,
        document,
        width,
        height,
    })
}

pub(super) fn dimensions(html: &str) -> Option<(f64, f64)> {
    let mut lexer = Lexer::new(html);
    while let Some(token) = lexer.next() {
        if let Token::Start(tag) = token {
            if tag.name != "svg" {
                return None;
            }
            let numbers = tag
                .attr("viewBox")
                .map(|v| {
                    v.split(|c: char| c.is_ascii_whitespace() || c == ',')
                        .filter(|s| !s.is_empty())
                        .map(str::parse::<f64>)
                        .collect::<Result<Vec<_>, _>>()
                })
                .transpose()
                .ok()?;
            let (width, height) = if let Some(numbers) = numbers.filter(|n| n.len() == 4) {
                (numbers[2], numbers[3])
            } else {
                (
                    tag.attr("width")?
                        .trim_end_matches("px")
                        .parse::<f64>()
                        .ok()?,
                    tag.attr("height")?
                        .trim_end_matches("px")
                        .parse::<f64>()
                        .ok()?,
                )
            };
            if !width.is_finite()
                || !height.is_finite()
                || width <= 0.0
                || height <= 0.0
                || !(0.1..=10.0).contains(&(width / height))
            {
                return None;
            }
            let scale = 1920.0 / width;
            return Some((1920.0, height * scale));
        }
    }
    None
}

pub(super) fn sanitize(
    source: &str,
    base: &Path,
    resources: &mut ResourceBuilder,
) -> Result<String, String> {
    let mut lexer = Lexer::new(source);
    let mut out = String::new();
    let mut stack: Vec<(String, &'static str)> = Vec::new();
    let mut tokens = 0_usize;
    while let Some(token) = lexer.next() {
        tokens += 1;
        if tokens > 250_000 {
            return Err("HTML slide token limit exceeded".into());
        }
        match token {
            Token::Text(text) => out.push_str(&craft_html::escape(&craft_html::unescape(text))),
            Token::Start(tag) => {
                if matches!(
                    tag.name.as_str(),
                    "script"
                        | "iframe"
                        | "object"
                        | "embed"
                        | "noscript"
                        | "textarea"
                        | "title"
                        | "xmp"
                        | "plaintext"
                ) {
                    if !void(&tag.name) {
                        lexer.raw_content(&tag.name);
                    }
                    continue;
                }
                if tag.name == "style" {
                    // Styles were collected once while identifying slides.
                    lexer.raw_content("style");
                    continue;
                }
                let Some(name) = element(&tag.name) else {
                    continue;
                };
                if stack.len() >= 128 {
                    return Err("HTML slide nesting exceeds 128 levels".into());
                }
                out.push('<');
                out.push_str(name);
                write_attrs(&mut out, &tag, base, resources);
                if tag.name == "video" || tag.name == "audio" {
                    out.push_str(" controls preload=\"metadata\"");
                }
                if tag.self_close && !void(&tag.name) {
                    out.push_str("></");
                    out.push_str(name);
                    out.push('>');
                } else {
                    out.push('>');
                    if !void(&tag.name) {
                        stack.push((tag.name, name));
                    }
                }
            }
            Token::End(name) => {
                if let Some(index) = stack.iter().rposition(|(original, _)| original == &name) {
                    while stack.len() > index {
                        if let Some((_, name)) = stack.pop() {
                            out.push_str("</");
                            out.push_str(name);
                            out.push('>');
                        }
                    }
                }
            }
        }
        if out.len() > super::MAX_SOURCE_BYTES * 3 {
            return Err("HTML slide expansion exceeds the preview limit".into());
        }
    }
    while let Some((_, name)) = stack.pop() {
        out.push_str("</");
        out.push_str(name);
        out.push('>');
    }
    Ok(out)
}

fn write_attrs(out: &mut String, tag: &Tag<'_>, base: &Path, resources: &mut ResourceBuilder) {
    let mut seen = std::collections::HashSet::new();
    for (name, value) in tag.attributes() {
        let lower = name.to_ascii_lowercase();
        if !seen.insert(lower.clone())
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_:.".contains(&b))
        {
            continue;
        }
        if lower.starts_with("on")
            || lower.starts_with("data-")
            || matches!(
                lower.as_str(),
                "nonce"
                    | "name"
                    | "srcdoc"
                    | "formaction"
                    | "action"
                    | "target"
                    | "download"
                    | "autoplay"
                    | "contenteditable"
                    | "tabindex"
                    | "is"
                    | "ping"
                    | "integrity"
                    | "crossorigin"
            )
        {
            continue;
        }
        let value = match lower.as_str() {
            "style" => resources.css(&value, base, 0),
            "srcset" if matches!(tag.name.as_str(), "img" | "source") => {
                // Relative candidates with standard width/density descriptors. Data URLs use
                // the ordinary src fallback because commas are ambiguous in a srcset list.
                let mut candidates = Vec::new();
                for candidate in value.split(',').take(32) {
                    let mut parts = candidate.split_ascii_whitespace();
                    let Some(url) = parts
                        .next()
                        .filter(|s| !s.starts_with("data:"))
                        .and_then(|s| resources.reference(s, base, 0))
                    else {
                        continue;
                    };
                    let descriptor = parts.next().unwrap_or("");
                    if parts.next().is_some()
                        || !descriptor
                            .bytes()
                            .all(|b| b.is_ascii_digit() || b".wx".contains(&b))
                    {
                        continue;
                    }
                    candidates.push(format!("{url} {descriptor}"));
                }
                if candidates.is_empty() {
                    continue;
                }
                candidates.join(",")
            }
            "srcset" => continue,
            "src" | "poster" | "background" => {
                if !matches!(
                    tag.name.as_str(),
                    "img" | "image" | "video" | "audio" | "source" | "track"
                ) {
                    continue;
                }
                let Some(value) = resources.reference(&value, base, 0) else {
                    continue;
                };
                value
            }
            "href" | "xlink:href" => {
                if tag.name == "a" && !value.starts_with('#') {
                    continue;
                }
                if !matches!(tag.name.as_str(), "a" | "image" | "use" | "textpath") {
                    continue;
                }
                let Some(value) = resources.reference(&value, base, 0) else {
                    continue;
                };
                value
            }
            "id" if value.starts_with("polymath-")
                || matches!(value.as_str(), "ipc" | "Reveal" | "polymathPresentation") =>
            {
                continue;
            }
            "fill" | "stroke" | "filter" | "clip-path" | "mask" => resources.css(&value, base, 0),
            _ => value,
        };
        // Only attribute names on a known element are retained; active HTML attributes above
        // are omitted. Every value is re-escaped, including already-decoded entities.
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        out.push_str(&craft_html::escape_dq(&value));
        out.push('"');
    }
}

fn void(name: &str) -> bool {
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

fn element(name: &str) -> Option<&'static str> {
    Some(match name {
        "section" | "article" | "main" | "header" | "footer" | "nav" | "aside" | "body" => "div",
        "div" => "div",
        "span" => "span",
        "p" => "p",
        "h1" => "h1",
        "h2" => "h2",
        "h3" => "h3",
        "h4" => "h4",
        "h5" => "h5",
        "h6" => "h6",
        "a" => "a",
        "b" => "b",
        "strong" => "strong",
        "i" => "i",
        "em" => "em",
        "u" => "u",
        "s" => "s",
        "small" => "small",
        "sub" => "sub",
        "sup" => "sup",
        "br" => "br",
        "hr" => "hr",
        "wbr" => "wbr",
        "pre" => "pre",
        "code" => "code",
        "blockquote" => "blockquote",
        "q" => "q",
        "cite" => "cite",
        "ul" => "ul",
        "ol" => "ol",
        "li" => "li",
        "dl" => "dl",
        "dt" => "dt",
        "dd" => "dd",
        "figure" => "figure",
        "figcaption" => "figcaption",
        "table" => "table",
        "thead" => "thead",
        "tbody" => "tbody",
        "tfoot" => "tfoot",
        "tr" => "tr",
        "th" => "th",
        "td" => "td",
        "caption" => "caption",
        "colgroup" => "colgroup",
        "col" => "col",
        "img" => "img",
        "picture" => "picture",
        "video" => "video",
        "audio" => "audio",
        "source" => "source",
        "track" => "track",
        "svg" => "svg",
        "g" => "g",
        "defs" => "defs",
        "symbol" => "symbol",
        "use" => "use",
        "image" => "image",
        "path" => "path",
        "rect" => "rect",
        "circle" => "circle",
        "ellipse" => "ellipse",
        "line" => "line",
        "polyline" => "polyline",
        "polygon" => "polygon",
        "text" => "text",
        "tspan" => "tspan",
        "textpath" => "textPath",
        "clippath" => "clipPath",
        "mask" => "mask",
        "pattern" => "pattern",
        "lineargradient" => "linearGradient",
        "radialgradient" => "radialGradient",
        "stop" => "stop",
        "filter" => "filter",
        "fegaussianblur" => "feGaussianBlur",
        "feoffset" => "feOffset",
        "femerge" => "feMerge",
        "femergenode" => "feMergeNode",
        "fecolormatrix" => "feColorMatrix",
        "feblend" => "feBlend",
        "fecomposite" => "feComposite",
        "feflood" => "feFlood",
        "foreignobject" => "foreignObject",
        "desc" => "desc",
        _ => return None,
    })
}
