//! Session-only UI state. Deliberately no Debug or Serialize on credential-bearing data.
use base64::{Engine, engine::general_purpose::STANDARD};
use polymath_request_tools as request_core;
use request_core::{Header, Request};
use std::sync::Arc;

pub const PREVIEW_BYTES: usize = 256 * 1024;
pub const TARGETS: &[(&str, &str)] = &[
    ("curl", "cURL"),
    ("fetch", "fetch"),
    ("axios", "Axios"),
    ("httpie", "HTTPie"),
    ("python", "Python"),
    ("node", "Node.js"),
    ("go", "Go"),
    ("php", "PHP"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Http,
    Converter,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequestTab {
    Request,
    Code,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResponseTab {
    Body,
    Headers,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Import,
    Generate,
    Send,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
    pub job: Job,
}

pub struct ResponseHeader {
    pub name: String,
    pub value: Arc<[u8]>,
}
/// Prepared once by the response worker, never by the paint loop.
pub struct BodyPreview {
    pub utf8: bool,
    pub truncated: bool,
    pub text: String,
}
impl BodyPreview {
    pub(super) fn prepare(bytes: &[u8]) -> Self {
        match std::str::from_utf8(bytes) {
            Ok(text) => {
                let shown = preview(text);
                Self {
                    utf8: true,
                    truncated: shown.len() < text.len(),
                    text: shown.into(),
                }
            }
            Err(_) => {
                let shown = &bytes[..bytes.len().min(PREVIEW_BYTES / 4 * 3)];
                Self {
                    utf8: false,
                    truncated: shown.len() < bytes.len(),
                    text: STANDARD.encode(shown),
                }
            }
        }
    }
}
pub struct Response {
    pub status: u16,
    pub status_text: String,
    pub elapsed_ms: u64,
    pub mime: String,
    pub headers: Vec<ResponseHeader>,
    pub body: Arc<[u8]>,
    pub preview: BodyPreview,
    pub encoded_bytes: u64,
    pub received_bytes_total: u64,
    pub decoded_bytes: u64,
    pub redirects_followed: u8,
    pub content_encoding: String,
    pub notes: Vec<String>,
}
impl Response {
    /// Normalized names and original value bytes; not a copy of original wire casing/framing.
    pub fn text_headers(&self) -> Option<String> {
        let mut text = String::new();
        for header in &self.headers {
            let value = std::str::from_utf8(&header.value).ok()?;
            text.push_str(&header.name);
            text.push_str(": ");
            text.push_str(value);
            text.push_str("\r\n");
        }
        Some(text)
    }
    fn within_bounds(&self, budget: usize) -> bool {
        let budget_u64 = match u64::try_from(budget) {
            Ok(n) => n,
            Err(_) => return false,
        };
        let decoded = match usize::try_from(self.decoded_bytes) {
            Ok(n) => n,
            Err(_) => return false,
        };
        let header_bytes = self.headers.iter().try_fold(0usize, |total, h| {
            total.checked_add(h.name.len())?.checked_add(h.value.len())
        });
        (100..=599).contains(&self.status)
            && self.body.len() <= budget
            && self.preview.text.len() <= PREVIEW_BYTES
            && decoded == self.body.len()
            && self.encoded_bytes <= self.received_bytes_total
            && self.received_bytes_total <= budget_u64
            && self.headers.len() <= 128
            && header_bytes.is_some_and(|n| n <= 65536)
            && self.headers.iter().all(|h| {
                !h.name.is_empty()
                    && h.name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
            })
            && self.status_text.len() <= 4096
            && self.mime.len() <= 4096
            && self.content_encoding.len() <= 64
            && self.redirects_followed <= 10
            && self.notes.len() <= 32
            && self.notes.iter().map(String::len).sum::<usize>() <= 8192
    }
}
pub struct Code {
    pub text: String,
    pub extension: String,
    pub target: String,
    pub notes: Vec<String>,
}
pub enum Intent {
    Import {
        ticket: Ticket,
        command: String,
    },
    Generate {
        ticket: Ticket,
        request: Request,
        target: String,
    },
    Send {
        ticket: Ticket,
        request: Request,
        receive_limit: usize,
    },
    Cancel(Ticket),
    Copy(String),
    CopyBytes {
        bytes: Arc<[u8]>,
        base64: bool,
    },
    Save {
        filename: String,
        bytes: Arc<[u8]>,
    },
}
pub struct State {
    pub request: Request,
    pub body_text: String,
    pub binary_body: bool,
    pub request_tab: RequestTab,
    pub response_tab: ResponseTab,
    pub target: String,
    pub import_open: bool,
    pub import_text: String,
    pub import_error: Option<String>,
    pub error: Option<String>,
    pub code_error: Option<String>,
    pub receive_mib: u8,
    pub reveal_headers: bool,
    pub response: Option<Response>,
    pub code: Option<Code>,
    pub sending: Option<Ticket>,
    pub cancelling: bool,
    pub importing: Option<Ticket>,
    pub generating: Option<Ticket>,
    pub response_source: Option<Ticket>,
    pub code_source: Option<Ticket>,
    instance: u64,
    revision: u64,
    generation: u64,
    pub needs_code: bool,
}
impl State {
    pub fn new(instance: u64, route: Route) -> Self {
        let mut request = Request::default();
        request.url = "https://example.invalid/".into();
        request.headers.push(Header {
            name: "Accept".into(),
            value: "application/json".into(),
            enabled: true,
        });
        request.redirects.follow = true;
        Self {
            request,
            body_text: String::new(),
            binary_body: false,
            request_tab: if route == Route::Converter {
                RequestTab::Code
            } else {
                RequestTab::Request
            },
            response_tab: ResponseTab::Body,
            target: "curl".into(),
            import_open: route == Route::Converter,
            import_text: String::new(),
            import_error: None,
            error: None,
            code_error: None,
            receive_mib: 16,
            reveal_headers: false,
            response: None,
            code: None,
            sending: None,
            cancelling: false,
            importing: None,
            generating: None,
            response_source: None,
            code_source: None,
            instance,
            revision: 0,
            generation: 0,
            // A clean selection/reset is idle. Only edits, import, target changes
            // or explicit Update code schedule offline work; a repaint must not
            // race the next guarded generic utility request.
            needs_code: false,
        }
    }
    /// Metadata-only host access; do not serialize the request to inspect it.
    pub(super) fn current_revision(&self) -> u64 {
        self.revision
    }
    pub(super) fn expects(&self, ticket: Ticket) -> bool {
        self.current(ticket)
            && match ticket.job {
                Job::Import => self.importing == Some(ticket),
                Job::Generate => self.generating == Some(ticket),
                Job::Send => self.sending == Some(ticket),
            }
    }
    pub(super) fn has_work(&self) -> bool {
        self.revision != 0
            || !self.import_text.is_empty()
            || self.response.is_some()
            || self.sending.is_some()
            || self.importing.is_some()
            || self.target != "curl"
            || self.receive_mib != 16
    }
    /// The host retains this one State across route changes; navigation does not send.
    pub fn select_route(&mut self, route: Route) {
        self.request_tab = if route == Route::Converter {
            RequestTab::Code
        } else {
            RequestTab::Request
        };
        if route == Route::Converter {
            self.import_open = true;
        }
    }
    pub fn changed(&mut self) {
        self.revision = match self.revision.checked_add(1) {
            Some(v) => v,
            None => {
                self.error = Some(
                    "Draft revision exhausted. Close this workspace before continuing.".into(),
                );
                return;
            }
        };
        self.error = None;
        self.code_error = None;
        self.generating = None;
        self.importing = None;
        self.needs_code = true;
    }
    pub fn sync_body(&mut self) {
        if !self.binary_body {
            self.request.body.base64 = if self.request.body.mode == "none" {
                String::new()
            } else {
                STANDARD.encode(self.body_text.as_bytes())
            };
        }
    }
    fn ticket(&mut self, job: Job) -> Option<Ticket> {
        let next = self.generation.checked_add(1)?;
        self.generation = next;
        Some(Ticket {
            instance: self.instance,
            revision: self.revision,
            generation: next,
            job,
        })
    }
    fn current(&self, ticket: Ticket) -> bool {
        ticket.instance == self.instance && ticket.revision == self.revision
    }
    pub fn response_current(&self) -> bool {
        self.sending.is_none()
            && self.error.is_none()
            && self.response_source.is_some_and(|t| self.current(t))
    }
    pub fn code_current(&self) -> bool {
        self.generating.is_none()
            && self.code_error.is_none()
            && self.code_source.is_some_and(|t| self.current(t))
            && self.code.as_ref().is_some_and(|c| c.target == self.target)
    }
    pub fn begin_send(&mut self) -> Option<Intent> {
        if self.sending.is_some() {
            return None;
        }
        self.sync_body();
        if let Err(error) = request_core::validate(&self.request) {
            self.error = Some(error.message);
            return None;
        }
        let ticket = self.ticket(Job::Send)?;
        self.sending = Some(ticket);
        self.cancelling = false;
        self.error = None;
        self.response = None;
        self.response_source = None;
        Some(Intent::Send {
            ticket,
            request: self.request.clone(),
            receive_limit: usize::from(self.receive_mib.clamp(1, 64)) * 1024 * 1024,
        })
    }
    pub fn begin_generate(&mut self) -> Option<Intent> {
        self.needs_code = false;
        self.sync_body();
        if let Err(error) = request_core::validate(&self.request) {
            self.code_error = Some(error.message);
            return None;
        }
        let ticket = self.ticket(Job::Generate)?;
        self.generating = Some(ticket);
        self.code_error = None;
        Some(Intent::Generate {
            ticket,
            request: self.request.clone(),
            target: self.target.clone(),
        })
    }
    pub fn begin_import(&mut self) -> Option<Intent> {
        if self.import_text.len() > request_core::model::MAX_INPUT {
            self.import_error = Some("Command exceeds 1 MiB.".into());
            return None;
        }
        let ticket = self.ticket(Job::Import)?;
        self.importing = Some(ticket);
        self.import_error = None;
        Some(Intent::Import {
            ticket,
            command: self.import_text.clone(),
        })
    }
    pub fn cancel_import(&mut self) {
        self.importing = None;
        self.import_error = None;
        self.import_open = false;
    }
    pub fn import_edited(&mut self) {
        self.importing = None;
        self.import_error = None;
    }
    pub fn accept_import(&mut self, ticket: Ticket, result: Result<Request, String>) -> bool {
        if self.importing != Some(ticket) {
            return false;
        }
        self.importing = None;
        if !self.current(ticket) {
            return false;
        }
        match result {
            Ok(request) => {
                if let Err(e) = request_core::validate(&request) {
                    self.import_error = Some(e.message);
                    return true;
                }
                let bytes = match request_core::model::body_bytes(&request) {
                    Ok(v) => v,
                    Err(e) => {
                        self.import_error = Some(e.message);
                        return true;
                    }
                };
                match String::from_utf8(bytes) {
                    Ok(text) => {
                        self.body_text = text;
                        self.binary_body = false;
                    }
                    Err(_) => {
                        self.body_text.clear();
                        self.binary_body = true;
                    }
                }
                self.request = request;
                self.changed();
                self.import_open = false;
                self.import_text.clear();
                self.import_error = None;
            }
            Err(error) => self.import_error = Some(bounded_message(&error)),
        }
        true
    }
    pub fn accept_code(&mut self, ticket: Ticket, result: Result<Code, String>) -> bool {
        if self.generating != Some(ticket) {
            return false;
        }
        self.generating = None;
        if !self.current(ticket) {
            return false;
        }
        match result {
            Ok(code)
                if code.text.len() <= request_core::model::MAX_CODE
                    && code.target == self.target
                    && code.notes.len() <= 32
                    && code.notes.iter().map(String::len).sum::<usize>() <= 8192 =>
            {
                self.code = Some(code);
                self.code_source = Some(ticket);
                self.code_error = None;
            }
            Ok(_) => {
                self.code = None;
                self.code_source = None;
                self.code_error =
                    Some("Generated code exceeded its bound or target changed.".into());
            }
            Err(error) => {
                self.code = None;
                self.code_source = None;
                self.code_error = Some(bounded_message(&error));
            }
        }
        true
    }
    pub fn cancel_send(&mut self) -> Option<Intent> {
        let ticket = self.sending?;
        if self.cancelling {
            return None;
        }
        self.cancelling = true;
        Some(Intent::Cancel(ticket))
    }
    pub fn accept_response(&mut self, ticket: Ticket, result: Result<Response, String>) -> bool {
        if self.sending != Some(ticket) {
            return false;
        }
        self.sending = None;
        let cancelled = std::mem::take(&mut self.cancelling);
        if !self.current(ticket) {
            return false;
        }
        if cancelled {
            self.error = Some("Request cancelled. No response was published.".into());
            return true;
        }
        match result {
            Ok(response) if response.within_bounds(usize::from(self.receive_mib.clamp(1,64))*1024*1024) => {
                self.response=Some(response);self.response_source=Some(ticket);self.error=None;
            }
            Ok(_) => self.error=Some("Response metadata or byte limits are invalid. Incomplete bytes are not available for export.".into()),
            Err(error) => self.error=Some(bounded_message(&error)),
        }
        true
    }
}
pub fn preview(text: &str) -> &str {
    let mut end = text.len().min(PREVIEW_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
fn bounded_message(text: &str) -> String {
    let mut end = text.len().min(4096);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].into()
}
