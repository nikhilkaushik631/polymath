use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use cssparser::{Parser, ToCss, Token};

const MAX_ASSET_BYTES: usize = 64 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;
const MAX_ASSETS: usize = 512;
const MAX_CSS_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug)]
pub(super) struct Asset {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
}

pub(super) struct ResourceBuilder {
    root: PathBuf,
    origin: String,
    paths: HashMap<PathBuf, String>,
    loading: HashSet<PathBuf>,
    total: usize,
    next_id: usize,
    virtual_assets: Option<HashMap<PathBuf, Vec<u8>>>,
    pub assets: HashMap<String, Asset>,
    pub warnings: Vec<String>,
}

impl ResourceBuilder {
    pub fn new(root: PathBuf, origin: String) -> Self {
        Self {
            root,
            origin,
            paths: HashMap::new(),
            loading: HashSet::new(),
            total: 0,
            next_id: 0,
            virtual_assets: None,
            assets: HashMap::new(),
            warnings: Vec::new(),
        }
    }

    pub fn set_embedded_assets(&mut self, assets: HashMap<String, Vec<u8>>) {
        self.virtual_assets = Some(
            assets
                .into_iter()
                .map(|(name, bytes)| (self.root.join(name), bytes))
                .collect(),
        );
    }

    pub fn warn(&mut self, message: &str) {
        if self.warnings.len() < 20 && !self.warnings.iter().any(|s| s == message) {
            self.warnings.push(message.to_owned());
        }
    }

    pub fn reference(&mut self, value: &str, base: &Path, depth: usize) -> Option<String> {
        let value = value.trim();
        if value.is_empty()
            || value.len() > super::MAX_SOURCE_BYTES
            || value.chars().any(char::is_control)
        {
            return None;
        }
        if value.starts_with('#') {
            return Some(value.to_owned());
        }
        if value.starts_with("data:") {
            let mime = value
                .split_once([',', ';'])
                .map(|(s, _)| &s[5..])
                .unwrap_or("");
            return matches!(
                mime,
                "image/png"
                    | "image/jpeg"
                    | "image/gif"
                    | "image/webp"
                    | "image/avif"
                    | "image/svg+xml"
                    | "font/woff"
                    | "font/woff2"
                    | "audio/mpeg"
                    | "audio/ogg"
                    | "video/mp4"
                    | "video/webm"
            )
            .then(|| value.to_owned());
        }
        if depth > 8
            || value.starts_with(['/', '\\'])
            || value.contains('\\')
            || url::Url::parse(value).is_ok()
        {
            self.warn("Remote URLs and files outside the HTML folder are disabled.");
            return None;
        }
        let source_url = url::Url::from_file_path(base).ok()?;
        let resolved = source_url.join(value).ok()?;
        if resolved.scheme() != "file" {
            return None;
        }
        let fragment = resolved.fragment().map(str::to_owned);
        let file = resolved.to_file_path().ok()?;
        let file = if self.virtual_assets.is_some() {
            file
        } else {
            file.canonicalize().ok()?
        };
        if !file.starts_with(&self.root) {
            self.warn("Remote URLs and files outside the HTML folder are disabled.");
            return None;
        }
        if self.loading.contains(&file) {
            return None;
        }
        let route = if let Some(route) = self.paths.get(&file) {
            route.clone()
        } else {
            if self.paths.len() >= MAX_ASSETS {
                self.warn("Some local assets exceed the 512-file preview limit.");
                return None;
            }
            let mime = mime_for(&file)?;
            let limit = if mime.starts_with("text/css") {
                MAX_CSS_BYTES
            } else {
                MAX_ASSET_BYTES
            };
            let result = if let Some(assets) = &mut self.virtual_assets {
                assets
                    .remove(&file)
                    .ok_or_else(|| "Missing bundled asset".to_owned())
            } else {
                read_regular(&file, limit)
            };
            let bytes = match result {
                Ok(bytes) => bytes,
                Err(_) => {
                    self.warn(
                        "Some local assets could not be read or exceed the preview size limit.",
                    );
                    return None;
                }
            };
            if bytes.len() > limit {
                self.warn("A bundled asset exceeds its preview size limit.");
                return None;
            }
            if self.total.saturating_add(bytes.len()) > MAX_TOTAL_BYTES {
                self.warn("Some local assets exceed the 128 MiB total preview limit.");
                return None;
            }
            let original_len = bytes.len();
            self.total += original_len;
            let route = format!("/assets/{}", self.next_id);
            self.next_id += 1;
            self.paths.insert(file.clone(), route.clone());
            self.loading.insert(file.clone());
            let bytes = if mime.starts_with("text/css") {
                let css = String::from_utf8_lossy(&bytes);
                self.css(&css, &file, depth + 1).into_bytes()
            } else {
                bytes
            };
            self.loading.remove(&file);
            let updated_total = self
                .total
                .saturating_sub(original_len)
                .saturating_add(bytes.len());
            if updated_total > MAX_TOTAL_BYTES {
                self.paths.remove(&file);
                self.total = self.total.saturating_sub(original_len);
                self.warn("Expanded styles exceed the 128 MiB total preview limit.");
                return None;
            }
            self.total = updated_total;
            self.assets.insert(route.clone(), Asset { bytes, mime });
            route
        };
        let mut target = format!("{}{route}", self.origin);
        if let Some(fragment) = fragment {
            target.push('#');
            target.push_str(&fragment);
        }
        Some(target)
    }

    pub fn css(&mut self, css: &str, base: &Path, resource_depth: usize) -> String {
        if css.len() > MAX_CSS_BYTES {
            self.warn("An oversized stylesheet was omitted.");
            return String::new();
        }
        let mut parser = Parser::new(css);
        parser.set_nested_block_limit(32);
        self.css_tokens(&mut parser, base, resource_depth, 0)
            .unwrap_or_else(|_| {
                self.warn("An invalid or excessively nested stylesheet was omitted.");
                String::new()
            })
            .replace('<', "\\3c ")
    }

    fn css_tokens(
        &mut self,
        parser: &mut Parser<'_>,
        base: &Path,
        resource_depth: usize,
        nesting: usize,
    ) -> Result<String, ()> {
        if nesting > 32 {
            return Err(());
        }
        let mut out = String::new();
        let mut import = false;
        let mut colon = false;
        while let Ok(token) = parser.next_including_whitespace_and_comments().cloned() {
            // CSS tokenization keeps strings and URL payloads intact. The document root is
            // the shadow host in the isolated viewer, so presentation theme variables inherit.
            if colon && matches!(&token, Token::Ident(name) if name.eq_ignore_ascii_case("root")) {
                out.push_str("host");
                colon = false;
                continue;
            }
            if !matches!(token, Token::WhiteSpace(_) | Token::Comment(_)) {
                colon = matches!(token, Token::Colon);
            }
            match token {
                Token::AtKeyword(ref name) if name.eq_ignore_ascii_case("import") => {
                    import = true;
                    out.push_str("@import");
                }
                Token::UnquotedUrl(ref value) => {
                    let target = self
                        .reference(value, base, resource_depth)
                        .unwrap_or_default();
                    out.push_str("url(");
                    out.push_str(&Token::QuotedString(target.into()).to_css_string());
                    out.push(')');
                    import = false;
                }
                Token::QuotedString(ref value) if import => {
                    let target = self
                        .reference(value, base, resource_depth)
                        .unwrap_or_default();
                    out.push_str(&Token::QuotedString(target.into()).to_css_string());
                    import = false;
                }
                Token::Function(ref name) if name.eq_ignore_ascii_case("url") => {
                    let value: Result<String, cssparser::ParseError<()>> = parser
                        .parse_nested_block(|nested| {
                            let value = nested.expect_string()?.to_string();
                            nested.expect_exhausted()?;
                            Ok(value)
                        });
                    let target = value
                        .ok()
                        .and_then(|v| self.reference(&v, base, resource_depth))
                        .unwrap_or_default();
                    out.push_str("url(");
                    out.push_str(&Token::QuotedString(target.into()).to_css_string());
                    out.push(')');
                    import = false;
                }
                Token::Function(_)
                | Token::ParenthesisBlock
                | Token::SquareBracketBlock
                | Token::CurlyBracketBlock => {
                    let closing = match token {
                        Token::SquareBracketBlock => ']',
                        Token::CurlyBracketBlock => '}',
                        _ => ')',
                    };
                    out.push_str(&token.to_css_string());
                    let nested: Result<String, cssparser::ParseError<()>> = parser
                        .parse_nested_block(|nested| {
                            self.css_tokens(nested, base, resource_depth, nesting + 1)
                                .map_err(cssparser::ParseError::custom)
                        });
                    out.push_str(&nested.map_err(|_| ())?);
                    out.push(closing);
                    import = false;
                }
                Token::BadUrl(_) | Token::BadString(_) => return Err(()),
                _ => {
                    if matches!(token, Token::Semicolon) {
                        import = false;
                    }
                    out.push_str(&token.to_css_string());
                }
            }
            if out.len() > 4 * 1024 * 1024 {
                return Err(());
            }
        }
        Ok(out)
    }
}

pub(super) fn read_regular(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let before = std::fs::metadata(path).map_err(|e| format!("Cannot read local file: {e}"))?;
    if !before.is_file() || before.len() > limit as u64 {
        return Err(format!(
            "Expected a regular file of at most {} MiB",
            limit / 1024 / 1024
        ));
    }
    #[cfg(unix)]
    let file: File = {
        use rustix::fs::{Mode, OFlags};
        rustix::fs::open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOFOLLOW,
            Mode::empty(),
        )
        .map_err(|e| format!("Cannot open local file: {e}"))?
        .into()
    };
    #[cfg(not(unix))]
    let file = File::open(path).map_err(|e| format!("Cannot open local file: {e}"))?;
    let metadata = file
        .metadata()
        .map_err(|e| format!("Cannot inspect local file: {e}"))?;
    if !metadata.is_file() || metadata.len() > limit as u64 {
        return Err("Local file type or size changed".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Cannot read local file: {e}"))?;
    if bytes.len() > limit {
        return Err("Local file exceeds its preview size limit".into());
    }
    Ok(bytes)
}

fn mime_for(path: &Path) -> Option<&'static str> {
    Some(
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "css" => "text/css; charset=utf-8",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "avif" => "image/avif",
            "svg" => "image/svg+xml",
            "woff" => "font/woff",
            "woff2" => "font/woff2",
            "ttf" => "font/ttf",
            "otf" => "font/otf",
            "mp4" | "m4v" => "video/mp4",
            "webm" => "video/webm",
            "mov" => "video/quicktime",
            "mp3" => "audio/mpeg",
            "m4a" => "audio/mp4",
            "ogg" => "audio/ogg",
            "wav" => "audio/wav",
            "vtt" => "text/vtt; charset=utf-8",
            _ => return None,
        },
    )
}
