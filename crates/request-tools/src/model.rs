use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_INPUT: usize = 1024 * 1024;
pub const MAX_CODE: usize = 4 * 1024 * 1024;
pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourceSpan {
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Error {
    pub class: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<SourceSpan>,
}
pub(crate) fn error(class: &str, message: &str) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
        span: None,
    }
}
impl Error {
    pub fn at(mut self, start: usize, end: usize) -> Self {
        self.span = Some(SourceSpan { start, end });
        self
    }
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub name: String,
    pub value: String,
    pub enabled: bool,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub mode: String,
    pub base64: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Redirects {
    pub follow: bool,
    pub max: u8,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<Header>,
    #[serde(default)]
    pub suppressed_headers: Vec<String>,
    pub body: Body,
    pub redirects: Redirects,
    pub timeout_ms: u32,
    pub connect_timeout_ms: u32,
    #[serde(default)]
    pub compressed: bool,
    #[serde(default)]
    pub notes: Vec<String>,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            method: "GET".into(),
            url: String::new(),
            headers: Vec::new(),
            suppressed_headers: Vec::new(),
            body: Body {
                mode: "none".into(),
                base64: String::new(),
            },
            redirects: Redirects {
                follow: false,
                max: 5,
            },
            timeout_ms: 30000,
            connect_timeout_ms: 10000,
            compressed: false,
            notes: Vec::new(),
        }
    }
}
pub(crate) fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
pub(crate) fn framing(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "host"
            | "content-length"
            | "transfer-encoding"
            | "connection"
            | "te"
            | "trailer"
            | "upgrade"
    ) || name.to_ascii_lowercase().starts_with("proxy-")
}
pub(crate) fn check_header(name: &str, value: &str) -> Result<()> {
    if !token(name)
        || value
            .chars()
            .any(|c| c == '\r' || c == '\n' || c == '\0' || (c.is_control() && c != '\t'))
    {
        return Err(error(
            "invalid-header",
            "Header name or value contains unsupported syntax.",
        ));
    }
    if framing(name) {
        return Err(error(
            "transport-header",
            "Transport framing and proxy headers are controlled by the HTTP client.",
        ));
    }
    Ok(())
}
pub(crate) fn check_url(value: &str) -> Result<()> {
    if value.len() > 16 * 1024 {
        return Err(error("resource-limit", "URL exceeds 16 KiB."));
    }
    if value
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(error(
            "invalid-url",
            "URL contains whitespace, controls or a backslash.",
        ));
    }
    let bytes = value.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'%'
            && !(bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit))
        {
            return Err(error(
                "invalid-url",
                "URL has an incomplete percent escape.",
            ));
        }
    }
    let parsed = url::Url::parse(value)
        .map_err(|_| error("invalid-url", "Use one absolute HTTP or HTTPS URL."))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(error(
            "unsupported-scheme",
            "Only HTTP and HTTPS are supported.",
        ));
    }
    if !value.contains("://") {
        return Err(error(
            "invalid-url",
            "Use an explicit absolute HTTP or HTTPS URL.",
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(error(
            "url-userinfo",
            "Use an explicit Authorization header instead of URL credentials.",
        ));
    }
    if parsed.host_str().is_none() {
        return Err(error("invalid-url", "URL requires a host."));
    }
    if parsed.fragment().is_some() {
        return Err(error(
            "url-fragment",
            "Remove the URL fragment before importing.",
        ));
    }
    let authority = value
        .split_once("://")
        .map(|(_, v)| v.split(['/', '?', '#']).next().unwrap_or(""))
        .unwrap_or("");
    if authority.contains('@') {
        return Err(error(
            "url-userinfo",
            "Use an explicit Authorization header instead of URL credentials.",
        ));
    }
    Ok(())
}
pub fn body_bytes(request: &Request) -> Result<Vec<u8>> {
    if request.body.base64.len() > ((MAX_INPUT + 2) / 3) * 4 {
        return Err(error("resource-limit", "Body exceeds 1 MiB."));
    }
    let bytes = STANDARD
        .decode(&request.body.base64)
        .map_err(|_| error("invalid-body", "Body must use canonical padded Base64."))?;
    if bytes.len() > MAX_INPUT || STANDARD.encode(&bytes) != request.body.base64 {
        return Err(error(
            "invalid-body",
            "Body must use bounded canonical padded Base64.",
        ));
    }
    Ok(bytes)
}
pub fn validate(request: &Request) -> Result<()> {
    if !METHODS.contains(&request.method.as_str()) {
        return Err(error(
            "unsupported-method",
            "Choose one of the seven supported HTTP methods.",
        ));
    }
    check_url(&request.url)?;
    if request.headers.len() > 128 || request.suppressed_headers.len() > 128 {
        return Err(error("resource-limit", "Use at most 128 header rows."));
    }
    let mut count = 0usize;
    for h in &request.headers {
        check_header(&h.name, &h.value)?;
        count = count.saturating_add(h.name.len() + h.value.len());
    }
    for name in &request.suppressed_headers {
        check_header(name, "")?;
        count = count.saturating_add(name.len());
    }
    if count > 65536 {
        return Err(error("resource-limit", "Headers exceed 64 KiB."));
    }
    if !["none", "json", "text", "form"].contains(&request.body.mode.as_str()) {
        return Err(error("invalid-body", "Choose No body, JSON, Text or Form."));
    }
    let bytes = body_bytes(request)?;
    if request.body.mode == "none" && !bytes.is_empty() {
        return Err(error("invalid-body", "No body cannot contain bytes."));
    }
    if matches!(request.method.as_str(), "GET" | "HEAD") && request.body.mode != "none" {
        return Err(error(
            "method-body-conflict",
            "GET and HEAD bodies are not supported by this workspace.",
        ));
    }
    if request.timeout_ms == 0
        || request.timeout_ms > 120000
        || request.connect_timeout_ms == 0
        || request.connect_timeout_ms > request.timeout_ms
    {
        return Err(error(
            "invalid-timeout",
            "Use positive timeouts up to 120 seconds, with connect no longer than overall.",
        ));
    }
    if request.redirects.max > 10 {
        return Err(error(
            "invalid-redirect-limit",
            "Use at most ten redirects.",
        ));
    }
    if request.notes.len() > 32 || request.notes.iter().map(String::len).sum::<usize>() > 4096 {
        return Err(error(
            "resource-limit",
            "Diagnostic notes exceed their bound.",
        ));
    }
    let total = request.url.len()
        + count
        + bytes.len()
        + request.notes.iter().map(String::len).sum::<usize>();
    if total > MAX_INPUT {
        return Err(error(
            "resource-limit",
            "Combined request data exceeds 1 MiB.",
        ));
    }
    Ok(())
}
pub fn effective_headers(request: &Request) -> Result<Vec<Header>> {
    validate(request)?;
    let mut headers: Vec<_> = request
        .headers
        .iter()
        .filter(|h| h.enabled)
        .cloned()
        .collect();
    let suppressed: BTreeSet<_> = request
        .suppressed_headers
        .iter()
        .map(|h| h.to_ascii_lowercase())
        .collect();
    if request.body.mode != "none"
        && !headers
            .iter()
            .any(|h| h.name.eq_ignore_ascii_case("content-type"))
        && !suppressed.contains("content-type")
    {
        headers.push(Header {
            name: "Content-Type".into(),
            value: match request.body.mode.as_str() {
                "json" => "application/json",
                "form" => "application/x-www-form-urlencoded",
                _ => "text/plain",
            }
            .into(),
            enabled: true,
        });
    }
    if request.compressed
        && !headers
            .iter()
            .any(|h| h.name.eq_ignore_ascii_case("accept-encoding"))
        && !suppressed.contains("accept-encoding")
    {
        headers.push(Header {
            name: "Accept-Encoding".into(),
            value: "gzip, deflate".into(),
            enabled: true,
        });
    }
    Ok(headers)
}
