//! Shared, renderer-independent local EPUB parsing. No scripts or network access.
use std::{collections::HashMap, fs::File, io::Read, path::Path};

const XML_LIMIT: usize = 4 * 1024 * 1024;
const IMAGE_LIMIT: usize = 8 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Chapter {
    pub path: String,
    pub title: String,
}
#[derive(Clone, Debug)]
pub struct Toc {
    pub title: String,
    pub chapter: usize,
    pub anchor: String,
}
#[derive(Clone, Debug)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub chapters: Vec<Chapter>,
    pub toc: Vec<Toc>,
}
#[derive(Clone, Debug, Default)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}
#[derive(Clone, Debug)]
pub enum Block {
    Text {
        spans: Vec<Span>,
        heading: u8,
    },
    Image {
        alt: String,
        pixels: Option<image::RgbaImage>,
    },
}
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub blocks: Vec<Block>,
    pub anchors: HashMap<String, usize>,
}
pub fn is_epub(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("epub"))
}

pub fn archive(path: &Path) -> Result<zip::ZipArchive<File>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let zip =
        zip::ZipArchive::new(file).map_err(|_| "This file is not a readable EPUB archive.")?;
    if zip.len() > 20000 {
        return Err("This EPUB has too many resources to open.".into());
    }
    Ok(zip)
}
fn bytes(zip: &mut zip::ZipArchive<File>, name: &str, limit: usize) -> Result<Vec<u8>, String> {
    let file = zip
        .by_name(name)
        .map_err(|_| format!("EPUB resource is missing or encrypted: {name}"))?;
    if file.size() > limit as u64 {
        return Err(format!("EPUB resource is too large: {name}"));
    }
    let mut data = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > limit {
        return Err(format!("EPUB resource exceeds its size limit: {name}"));
    }
    Ok(data)
}
fn xml_text(zip: &mut zip::ZipArchive<File>, name: &str) -> Result<String, String> {
    let mut text =
        String::from_utf8(bytes(zip, name, XML_LIMIT)?).map_err(|_| "EPUB text must use UTF-8.")?;
    // EPUB 2 commonly declares the external XHTML DTD. Do not fetch it or
    // accept custom entity declarations; support standard HTML named entities.
    if let Some(start) = text.find("<!DOCTYPE") {
        let end = text[start..].find('>').ok_or("Invalid EPUB doctype.")? + start;
        if text[start..end].contains('[') {
            return Err("Custom XML entities are not supported in EPUB files.".into());
        }
        text.replace_range(start..=end, "");
    }
    let mut normalized = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(index) = rest.find('&') {
        normalized.push_str(&rest[..index]);
        rest = &rest[index..];
        if let Some(end) = rest.find(';').filter(|end| *end <= 40) {
            let entity = &rest[1..end];
            if !matches!(entity, "amp" | "lt" | "gt" | "quot" | "apos")
                && !entity.starts_with('#')
                && let Some(value) = quick_xml::escape::resolve_html5_entity(entity)
            {
                for c in value.chars() {
                    normalized.push_str(&format!("&#{};", c as u32));
                }
                rest = &rest[end + 1..];
                continue;
            }
        }
        normalized.push('&');
        rest = &rest[1..];
    }
    normalized.push_str(rest);
    Ok(normalized)
}
fn xml(text: &str) -> Result<roxmltree::Document<'_>, String> {
    roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 100000,
        },
    )
    .map_err(|e| format!("Cannot read EPUB XML: {e}"))
}
fn text(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect::<Vec<_>>()
        .join("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn decode(value: &str) -> Result<String, String> {
    let mut out = Vec::new();
    let mut i = 0;
    let b = value.as_bytes();
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return Err("Invalid EPUB resource URL.".into());
            }
            let hex =
                std::str::from_utf8(&b[i + 1..i + 3]).map_err(|_| "Invalid EPUB resource URL.")?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| "Invalid EPUB resource URL.")?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "Invalid UTF-8 EPUB resource URL.".into())
}
fn resolve(base: &str, href: &str) -> Result<(String, String), String> {
    let (path, anchor) = href.split_once('#').unwrap_or((href, ""));
    let path = decode(path)?;
    if path.contains([':', '\\', '\0', '?']) || path.starts_with('/') {
        return Err("Only resources inside this EPUB can be opened.".into());
    }
    if path.is_empty() {
        return Ok((base.into(), decode(anchor)?));
    }
    let mut parts: Vec<&str> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("EPUB resource escapes its archive.".into());
                }
            }
            _ => parts.push(part),
        }
    }
    if parts.is_empty() {
        return Err("Empty EPUB resource path.".into());
    }
    Ok((parts.join("/"), decode(anchor)?))
}
pub fn load_book(path: &Path) -> Result<(Book, Page), String> {
    let mut zip = archive(path)?;
    if bytes(&mut zip, "mimetype", 100)? != b"application/epub+zip" {
        return Err("This archive is not an EPUB book.".into());
    }
    let container = xml_text(&mut zip, "META-INF/container.xml")?;
    let doc = xml(&container)?;
    let package = doc
        .descendants()
        .find(|n| n.has_tag_name("rootfile"))
        .and_then(|n| n.attribute("full-path"))
        .ok_or("EPUB has no package document.")?;
    let (package, _) = resolve("", package)?;
    let package_text = xml_text(&mut zip, &package)?;
    let doc = xml(&package_text)?;
    let title = doc
        .descendants()
        .find(|n| n.has_tag_name("title"))
        .map(text)
        .unwrap_or_else(|| "Untitled book".into());
    let author = doc
        .descendants()
        .find(|n| n.has_tag_name("creator"))
        .map(text)
        .unwrap_or_default();
    let mut manifest = HashMap::new();
    let mut navigation = None;
    let mut ncx = None;
    for item in doc.descendants().filter(|n| n.has_tag_name("item")) {
        if let (Some(id), Some(href)) = (item.attribute("id"), item.attribute("href")) {
            let Ok((path, _)) = resolve(&package, href) else {
                continue;
            };
            if item
                .attribute("properties")
                .is_some_and(|v| v.split_whitespace().any(|p| p == "nav"))
            {
                navigation = Some(path.clone());
            }
            if item.attribute("media-type") == Some("application/x-dtbncx+xml") {
                ncx = Some(path.clone());
            }
            manifest.insert(
                id.to_owned(),
                (path, item.attribute("media-type").unwrap_or("").to_owned()),
            );
        }
    }
    let mut chapters = Vec::new();
    for item in doc.descendants().filter(|n| n.has_tag_name("itemref")) {
        let (path, kind) = item
            .attribute("idref")
            .and_then(|id| manifest.get(id))
            .ok_or("EPUB reading order refers to a missing chapter.")?;
        if kind != "application/xhtml+xml" {
            return Err(
                "This book uses a chapter format not yet supported. Open a reflowable XHTML EPUB."
                    .into(),
            );
        }
        if chapters.len() >= 2000 {
            return Err("This book has more than 2,000 chapters.".into());
        }
        chapters.push(Chapter {
            path: path.clone(),
            title: format!("Chapter {}", chapters.len() + 1),
        });
    }
    if chapters.is_empty() {
        return Err("This EPUB has no readable chapters.".into());
    }
    if zip.by_name("META-INF/encryption.xml").is_ok() {
        let encrypted = xml_text(&mut zip, "META-INF/encryption.xml")?;
        for reference in xml(&encrypted)?
            .descendants()
            .filter(|n| n.has_tag_name("CipherReference"))
        {
            if let Some(uri) = reference.attribute("URI")
                && let Ok((path, _)) = resolve("", uri)
                && chapters.iter().any(|c| c.path == path)
            {
                return Err("This EPUB is encrypted or DRM-protected. Use a DRM-free copy.".into());
            }
        }
    }
    let mut toc = Vec::new();
    if let Some(nav) = navigation.or(ncx) {
        let nav_text = xml_text(&mut zip, &nav)?;
        let nav_doc = xml(&nav_text)?;
        let nav_root = nav_doc
            .descendants()
            .find(|n| {
                n.has_tag_name("nav")
                    && n.attributes().any(|a| {
                        a.name() == "type" && a.value().split_whitespace().any(|p| p == "toc")
                    })
            })
            .unwrap_or(nav_doc.root());
        for n in nav_root.descendants() {
            let pair = if n.has_tag_name("a") {
                n.attribute("href").map(|h| (h, text(n)))
            } else if n.has_tag_name("navPoint") {
                n.children()
                    .find(|c| c.has_tag_name("content"))
                    .and_then(|c| c.attribute("src"))
                    .map(|h| {
                        (
                            h,
                            n.children()
                                .find(|c| c.has_tag_name("navLabel"))
                                .map(text)
                                .unwrap_or_default(),
                        )
                    })
            } else {
                None
            };
            if let Some((href, title)) = pair
                && let Ok((target, anchor)) = resolve(&nav, href)
                && let Some(chapter) = chapters.iter().position(|c| c.path == target)
            {
                if chapters[chapter].title.starts_with("Chapter ") {
                    chapters[chapter].title = title.clone();
                }
                if toc.len() < 5000 {
                    toc.push(Toc {
                        title,
                        chapter,
                        anchor,
                    });
                }
            }
        }
    }
    if toc.is_empty() {
        toc = chapters
            .iter()
            .enumerate()
            .map(|(chapter, c)| Toc {
                title: c.title.clone(),
                chapter,
                anchor: String::new(),
            })
            .collect();
    }
    let page = load_page(&mut zip, &chapters[0].path)?;
    Ok((
        Book {
            title,
            author,
            chapters,
            toc,
        },
        page,
    ))
}
fn flush(spans: &mut Vec<Span>, heading: u8, page: &mut Page) {
    if spans.iter().any(|s| !s.text.trim().is_empty()) {
        page.blocks.push(Block::Text {
            spans: std::mem::take(spans),
            heading,
        });
    } else {
        spans.clear();
    }
}
pub fn load_page(zip: &mut zip::ZipArchive<File>, path: &str) -> Result<Page, String> {
    let content = xml_text(zip, path)?;
    let doc = xml(&content)?;
    let body = doc
        .descendants()
        .find(|n| n.has_tag_name("body"))
        .ok_or("EPUB chapter has no body.")?;
    let mut page = Page::default();
    let mut spans = Vec::new();
    let mut memory = 0;
    walk(
        body,
        &Span::default(),
        0,
        0,
        &mut spans,
        &mut page,
        zip,
        path,
        &mut memory,
    )?;
    flush(&mut spans, 0, &mut page);
    Ok(page)
}
#[allow(clippy::too_many_arguments)]
fn walk(
    node: roxmltree::Node<'_, '_>,
    style: &Span,
    heading: u8,
    depth: usize,
    spans: &mut Vec<Span>,
    page: &mut Page,
    zip: &mut zip::ZipArchive<File>,
    path: &str,
    memory: &mut usize,
) -> Result<(), String> {
    if depth > 64 {
        return Err("EPUB chapter markup is nested too deeply.".into());
    }
    if node.is_text() {
        let value = node.text().unwrap_or("");
        let value = if style.code {
            value.to_owned()
        } else {
            let mut s = String::new();
            let mut space = false;
            for c in value.chars() {
                if c.is_whitespace() {
                    if !space {
                        s.push(' ');
                    }
                    space = true;
                } else {
                    s.push(c);
                    space = false;
                }
            }
            s
        };
        if !value.is_empty() {
            spans.push(Span {
                text: value,
                ..style.clone()
            });
        }
        return Ok(());
    }
    let tag = node.tag_name().name();
    if matches!(tag, "script" | "style" | "head" | "iframe" | "object")
        || node.attribute("hidden").is_some()
    {
        return Ok(());
    }
    let block = matches!(
        tag,
        "p" | "div"
            | "section"
            | "article"
            | "blockquote"
            | "li"
            | "pre"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "tr"
    );
    if block {
        flush(spans, heading, page);
    }
    if let Some(id) = node.attribute("id") {
        page.anchors.insert(id.into(), page.blocks.len());
    }
    let heading = match tag {
        "h1" => 1,
        "h2" => 2,
        "h3" | "h4" | "h5" | "h6" => 3,
        _ => heading,
    };
    let style = Span {
        bold: style.bold || matches!(tag, "strong" | "b" | "th"),
        italic: style.italic || matches!(tag, "i" | "em"),
        code: style.code || matches!(tag, "pre" | "code"),
        text: String::new(),
    };
    if tag == "li" {
        spans.push(Span {
            text: "•  ".into(),
            ..style.clone()
        });
    }
    if tag == "br" {
        spans.push(Span {
            text: "\n".into(),
            ..style.clone()
        });
    }
    if matches!(tag, "img" | "image") {
        flush(spans, heading, page);
        let href = node.attribute("src").or_else(|| {
            node.attributes()
                .find(|a| a.name() == "href")
                .map(|a| a.value())
        });
        let pixels = href
            .and_then(|href| resolve(path, href).ok())
            .and_then(|(resource, _)| bytes(zip, &resource, IMAGE_LIMIT).ok())
            .and_then(|data| {
                let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
                    .with_guessed_format()
                    .ok()?;
                let mut limits = image::Limits::default();
                limits.max_image_width = Some(4096);
                limits.max_image_height = Some(4096);
                limits.max_alloc = Some(64 * 1024 * 1024);
                reader.limits(limits);
                let image = reader.decode().ok()?.to_rgba8();
                let size = image.as_raw().len();
                if *memory + size > 64 * 1024 * 1024 {
                    return None;
                }
                *memory += size;
                Some(image)
            });
        page.blocks.push(Block::Image {
            alt: node
                .attribute("alt")
                .unwrap_or("Image unavailable in this reading view")
                .into(),
            pixels,
        });
    }
    for child in node.children() {
        walk(
            child,
            &style,
            heading,
            depth + 1,
            spans,
            page,
            zip,
            path,
            memory,
        )?;
    }
    if block {
        flush(spans, heading, page);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn resource_paths_stay_inside_the_book() {
        assert_eq!(
            resolve("OPS/Text/ch1.xhtml", "../Images/a%20b.png#caption").unwrap(),
            ("OPS/Images/a b.png".into(), "caption".into())
        );
        for bad in [
            "../../../private",
            "/etc/passwd",
            "https://example.test/a",
            "file:///etc/passwd",
            "%2e%2e/%2e%2e/%2e%2e/a",
            "a%00b",
        ] {
            assert!(resolve("OPS/Text/ch1.xhtml", bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn reads_spine_order_toc_unicode_and_blocks_remote_images_without_changing_book() {
        let path = std::env::temp_dir().join(format!("polymath-epub-{}.epub", std::process::id()));
        let file = File::create(&path).unwrap();
        let mut z = zip::ZipWriter::new(file);
        for (name, content) in [
            ("mimetype", "application/epub+zip"),
            (
                "META-INF/container.xml",
                "<container><rootfiles><rootfile full-path=\"OPS/book.opf\"/></rootfiles></container>",
            ),
            (
                "OPS/book.opf",
                "<package><metadata><title>Book &amp; Café</title><creator>Author</creator></metadata><manifest><item id=\"two\" href=\"two.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"one\" href=\"one.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"nav\" href=\"nav.xhtml\" properties=\"nav\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"one\"/><itemref idref=\"two\"/></spine></package>",
            ),
            (
                "OPS/nav.xhtml",
                "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><nav epub:type=\"toc\"><a href=\"one.xhtml#start\">Beginning</a><a href=\"two.xhtml\">Next chapter</a></nav></body></html>",
            ),
            (
                "OPS/one.xhtml",
                "<!DOCTYPE html><html><body><h1 id=\"start\">Hello</h1><p>Read <em>this</em>&nbsp;book.</p><script>NEVER DISPLAY</script><img src=\"https://example.test/pixel.png\" alt=\"External image\"/></body></html>",
            ),
            (
                "OPS/two.xhtml",
                "<html><body><p>Second chapter.</p></body></html>",
            ),
        ] {
            z.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(content.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let before = std::fs::read(&path).unwrap();
        let (book, page) = load_book(&path).unwrap();
        assert_eq!(book.title, "Book & Café");
        assert_eq!(book.chapters[0].path, "OPS/one.xhtml");
        assert_eq!(book.toc[0].anchor, "start");
        let text = page
            .blocks
            .iter()
            .filter_map(|b| {
                if let Block::Text { spans, .. } = b {
                    Some(spans.iter().map(|s| s.text.as_str()).collect::<String>())
                } else {
                    None
                }
            })
            .collect::<String>();
        assert!(text.contains("Read this"));
        assert!(!text.contains("NEVER DISPLAY"));
        assert!(matches!(
            page.blocks.last(),
            Some(Block::Image { pixels: None, .. })
        ));
        assert_eq!(before, std::fs::read(&path).unwrap());
        std::fs::remove_file(path).unwrap();
    }
}
