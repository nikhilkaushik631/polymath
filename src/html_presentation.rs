//! Local, read-only HTML slide preparation. Imported JavaScript never executes.
//!
//! The native webview only serves this immutable snapshot; requests cannot read the filesystem.
//! Packed slide data is declarative; application-specific JavaScript is never evaluated.

mod import;
mod package;
mod resources;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;

use resources::{Asset, ResourceBuilder, read_regular};

pub const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_SLIDES: usize = 500;
const MAX_RANGE_BYTES: usize = 8 * 1024 * 1024;
const REVEAL_JS: &[u8] = include_bytes!("../assets/html-presentations/reveal-6.0.2/reveal.js");
const REVEAL_CSS: &[u8] = include_bytes!("../assets/html-presentations/reveal-6.0.2/reveal.css");
const VIEWER_JS: &str = include_str!("html_presentation/viewer.js");

#[derive(Debug)]
pub struct HtmlSlide {
    pub title: String,
}

#[derive(Debug)]
pub struct HtmlPresentation {
    title: String,
    slides: Vec<HtmlSlide>,
    origin: String,
    csp: String,
    shell: Vec<u8>,
    assets: HashMap<String, Asset>,
    warnings: Vec<String>,
}

#[derive(Debug)]
pub struct HtmlResponse {
    pub status: u16,
    pub mime: &'static str,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HtmlPresentation {
    /// Only the typed, recomputed Design result can enter this resource-free shell.
    /// Its generated CSS is shown unchanged; no user markup or filesystem is loaded.
    pub(crate) fn from_generated(
        preview: crate::utilities_design_preview::HtmlPreview,
    ) -> Result<Self, String> {
        if preview.html.len() > 96 * 1024
            || !preview.width.is_finite()
            || !preview.height.is_finite()
            || !(160.0..=2048.0).contains(&preview.width)
            || !(1.0..=1280.0).contains(&preview.height)
        {
            return Err("Generated preview exceeds its size limits.".into());
        }
        let mut random = [0_u8; 32];
        getrandom::fill(&mut random).map_err(|e| format!("Cannot initialize preview: {e}"))?;
        let token: String = random[..16].iter().map(|b| format!("{b:02x}")).collect();
        let nonce: String = random[16..].iter().map(|b| format!("{b:02x}")).collect();
        let origin = format!("polymath-slide://{token}");
        let csp = format!(
            "default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-{nonce}'; \
             connect-src 'none'; img-src 'none'; font-src 'none'; object-src 'none'; \
             frame-src 'none'; worker-src 'none'; base-uri 'none'; form-action 'none'"
        );
        // Replace only the helper's exact policy directive. All other restrictions
        // remain, and the nonce is known only to this immutable generated snapshot.
        if preview.html.matches("script-src 'none'").count() != 1
            || preview.html.matches("</body>").count() != 1
        {
            return Err("Generated preview shell is invalid.".into());
        }
        let controller = format!(
            "<script nonce=\"{nonce}\">\
             Object.defineProperty(window,'polymathPresentation',{{value:Object.freeze({{\
             go:()=>{{}},pause:()=>{{}},focus:()=>document.querySelector('main')?.focus()\
             }}),writable:false,configurable:false}});\
             window.ipc.postMessage(JSON.stringify({{kind:'ready',index:0,total:1}}));\
             </script></body>"
        );
        let shell = preview
            .html
            .replacen(
                "script-src 'none'",
                &format!("script-src 'nonce-{nonce}'"),
                1,
            )
            .replacen("</body>", &controller, 1)
            .into_bytes();
        Ok(Self {
            title: "Design preview".to_owned(),
            slides: vec![HtmlSlide {
                title: "Design preview".to_owned(),
            }],
            origin,
            csp,
            shell,
            assets: HashMap::new(),
            warnings: Vec::new(),
        })
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let canonical = path
            .canonicalize()
            .map_err(|e| format!("Cannot open HTML: {e}"))?;
        let source = read_regular(&canonical, MAX_SOURCE_BYTES)?;
        let source = std::str::from_utf8(&source)
            .map_err(|_| "HTML presentations must be UTF-8. Save a UTF-8 copy first.".to_owned())?;
        let root = canonical.parent().ok_or("HTML has no containing folder")?;
        let mut random = [0_u8; 32];
        getrandom::fill(&mut random).map_err(|e| format!("Cannot initialize HTML viewer: {e}"))?;
        let token: String = random[..16].iter().map(|b| format!("{b:02x}")).collect();
        let nonce: String = random[16..].iter().map(|b| format!("{b:02x}")).collect();
        let origin = format!("polymath-slide://{token}");
        let mut resources = ResourceBuilder::new(root.to_path_buf(), origin.clone());
        let prepared = if let Some(packet) = package::extract(source)? {
            package::prepare(packet, &canonical, &mut resources)?
        } else {
            import::prepare(source, &canonical, &mut resources)?
        };
        let title = prepared
            .title
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("HTML presentation")
                    .to_owned()
            });
        let csp = format!(
            "default-src 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline' {origin}; \
             img-src {origin} data:; media-src {origin} data:; font-src {origin} data:; \
             connect-src 'none'; object-src 'none'; frame-src 'none'; worker-src 'none'; \
             base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
        );
        let mut shell = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
             <meta http-equiv=\"Content-Security-Policy\" content=\"{}\"><title>{}</title>\
             <link rel=\"stylesheet\" href=\"{origin}/runtime/reveal.css\"><style>\
             html,body{{margin:0;width:100%;height:100%;overflow:hidden;background:#181818}}\
             .reveal{{width:100%;height:100%;font-family:system-ui,sans-serif;color:#111}}\
             .reveal .slides{{text-align:left}}.reveal .slides>section{{padding:0;height:100%}}\
             .polymath-slide-content{{width:100%;height:100%;overflow:hidden;background:white;position:relative}}\
             .polymath-slide-content img,.polymath-slide-content video{{max-width:100%}}\
             </style></head><body><template id=\"polymath-slide-styles\">{}<div aria-hidden=\"true\" style=\"position:absolute;width:0;height:0;overflow:hidden\">{}</div></template><div id=\"polymath-viewer-root\" class=\"reveal\" data-width=\"{}\" data-height=\"{}\" data-document=\"{}\"><div class=\"slides\">",
            craft_html::escape_dq(&csp),
            craft_html::escape(&title),
            prepared.css,
            prepared.shared,
            prepared.width,
            prepared.height,
            prepared.document
        );
        let mut slides = Vec::with_capacity(prepared.slides.len());
        for (index, slide) in prepared.slides.into_iter().enumerate() {
            let slide_title = slide
                .title
                .unwrap_or_else(|| format!("Slide {}", index + 1));
            shell.push_str(&format!(
                "<section aria-label=\"{}\"><div class=\"polymath-slide-content\"><template class=\"polymath-page-content\">{}</template></div></section>",
                craft_html::escape_dq(&slide_title), slide.html
            ));
            slides.push(HtmlSlide { title: slide_title });
        }
        shell.push_str(&format!(
            "</div></div><script nonce=\"{nonce}\" src=\"{origin}/runtime/reveal.js\"></script>\
             <script nonce=\"{nonce}\">{VIEWER_JS}</script></body></html>"
        ));
        if shell.len() > MAX_SOURCE_BYTES * 4 {
            return Err("Prepared HTML exceeds the 64 MiB viewer limit".into());
        }
        Ok(Self {
            title,
            slides,
            origin,
            csp,
            shell: shell.into_bytes(),
            assets: resources.assets,
            warnings: resources.warnings,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn slides(&self) -> &[HtmlSlide] {
        &self.slides
    }
    pub fn slide_count(&self) -> usize {
        self.slides.len()
    }
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
    pub fn origin(&self) -> &str {
        &self.origin
    }
    pub fn url(&self) -> String {
        format!("{}/index.html", self.origin)
    }

    /// Exact snapshot routes only. Range requests are single-range and capped at 8 MiB.
    pub fn response(&self, uri: &str, method: &str, range: Option<&str>) -> HtmlResponse {
        let mut response = HtmlResponse {
            status: 404,
            mime: "text/plain; charset=utf-8",
            headers: vec![
                ("Content-Security-Policy".into(), self.csp.clone()),
                ("X-Content-Type-Options".into(), "nosniff".into()),
                ("Cache-Control".into(), "no-store".into()),
                ("Referrer-Policy".into(), "no-referrer".into()),
            ],
            body: Vec::new(),
        };
        if !matches!(method, "GET" | "HEAD") {
            response.status = 405;
            return response;
        }
        let Some(route) = uri
            .strip_prefix(&self.origin)
            .filter(|s| s.starts_with('/'))
        else {
            return response;
        };
        let (bytes, mime) = match route {
            "/index.html" => (self.shell.as_slice(), "text/html; charset=utf-8"),
            "/runtime/reveal.js" => (REVEAL_JS, "text/javascript; charset=utf-8"),
            "/runtime/reveal.css" => (REVEAL_CSS, "text/css; charset=utf-8"),
            _ => match self.assets.get(route) {
                Some(asset) => (asset.bytes.as_slice(), asset.mime),
                None => return response,
            },
        };
        response.mime = mime;
        response
            .headers
            .push(("Accept-Ranges".into(), "bytes".into()));
        let selection = if let Some(range) = range {
            match byte_range(range, bytes.len()) {
                Some((start, end)) => {
                    response.status = 206;
                    response.headers.push((
                        "Content-Range".into(),
                        format!("bytes {start}-{end}/{}", bytes.len()),
                    ));
                    start..end + 1
                }
                None => {
                    response.status = 416;
                    response
                        .headers
                        .push(("Content-Range".into(), format!("bytes */{}", bytes.len())));
                    return response;
                }
            }
        } else {
            response.status = 200;
            0..bytes.len()
        };
        response
            .headers
            .push(("Content-Length".into(), selection.len().to_string()));
        if method != "HEAD" {
            response.body.extend_from_slice(&bytes[selection]);
        }
        response
    }
}

fn byte_range(value: &str, len: usize) -> Option<(usize, usize)> {
    if len == 0 || value.len() > 100 {
        return None;
    }
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if start.is_empty() {
        let suffix = end.parse::<usize>().ok()?.min(MAX_RANGE_BYTES);
        return (suffix > 0).then_some((len.saturating_sub(suffix), len - 1));
    }
    let start = start.parse::<usize>().ok()?;
    let end = if end.is_empty() {
        len - 1
    } else {
        end.parse::<usize>().ok()?.min(len - 1)
    };
    if start >= len || end < start {
        return None;
    }
    Some((start, end.min(start.saturating_add(MAX_RANGE_BYTES - 1))))
}
