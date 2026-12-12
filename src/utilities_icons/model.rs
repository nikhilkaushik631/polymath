//! Native icon family state. No file, clipboard, font, clock or renderer access.
use std::sync::Arc;
use unicode_segmentation::UnicodeSegmentation;
pub const PREVIEW_EDGE: u32 = 640;
pub const MAX_ENTRIES: usize = 32;
pub const MAX_TEXT_BYTES: usize = 256;
pub const ICO_SIZES: [u16; 7] = [16, 24, 32, 48, 64, 128, 256];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Favicon,
    Ico,
    Text,
    App,
}
impl Route {
    pub const ALL: [Self; 4] = [Self::Favicon, Self::Ico, Self::Text, Self::App];
    pub fn id(self) -> &'static str {
        match self {
            Self::Favicon => "favicon-generator",
            Self::Ico => "image-to-ico",
            Self::Text => "text-favicon",
            Self::App => "app-icon-generator",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Favicon => "Favicon package",
            Self::Ico => "Image to ICO",
            Self::Text => "Letter or emoji favicon",
            Self::App => "App icons",
        }
    }
    pub fn website(self) -> bool {
        matches!(self, Self::Favicon | Self::Text)
    }
    pub fn save_label(self) -> &'static str {
        match self {
            Self::Ico => "Save ICO",
            Self::App => "Save app icons ZIP",
            _ => "Save favicon ZIP",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceMode {
    Image,
    Text,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Square,
    Rounded,
    Circle,
}
impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Square",
            Self::Rounded => "Rounded",
            Self::Circle => "Circle",
        }
    }
}
#[derive(Clone)]
pub struct ImageDraft {
    pub token: u64,
    pub name: String,
    pub width: u32,
    pub height: u32,
}
#[derive(Clone)]
pub struct TextDraft {
    pub text: String,
    pub weight: u16,
    pub color: String,
}
#[derive(Clone)]
pub struct Artwork {
    pub shape: Shape,
    pub padding: u8,
    pub fill: bool,
    pub background: String,
    pub site_name: String,
    pub ico_sizes: Vec<u16>,
}
impl Default for Artwork {
    fn default() -> Self {
        Self {
            shape: Shape::Rounded,
            padding: 0,
            fill: false,
            background: "#FFD84D".into(),
            site_name: "My site".into(),
            ico_sizes: vec![16, 32, 48],
        }
    }
}
#[derive(Clone)]
pub enum Source {
    Image(ImageDraft),
    Text(TextDraft),
}
#[derive(Clone)]
pub struct Request {
    pub route: Route,
    pub source: Source,
    pub artwork: Artwork,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Prepare,
    MemberPreview,
    Export,
    Import,
    Copy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
    pub route: Route,
    pub kind: Kind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Export {
    Package,
    Ico,
    Manifest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Png,
    Ico,
    Manifest,
    Html,
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub frames: Vec<u16>,
    pub opaque: bool,
}
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
pub struct PreparedView {
    pub handle: u64,
    pub preview: Pixels,
    pub entries: Vec<Entry>,
    pub snippet: Option<Arc<str>>,
    pub manifest: Option<Arc<str>>,
    pub filename: String,
    pub notes: Vec<String>,
}
pub struct ResultView {
    pub source: Ticket,
    pub handle: u64,
    pub texture: egui::TextureHandle,
    pub width: u32,
    pub height: u32,
    pub entries: Vec<Entry>,
    pub snippet: Option<Arc<str>>,
    pub manifest: Option<Arc<str>>,
    pub filename: String,
    pub notes: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewTarget {
    Entry(usize),
    IcoFrame(u16),
    Appearance(u16),
}
pub struct MemberView {
    pub source: Ticket,
    pub target: PreviewTarget,
    pub texture: egui::TextureHandle,
    pub width: u32,
    pub height: u32,
}
pub enum Intent {
    Open {
        instance: u64,
        revision: u64,
    },
    Paste {
        instance: u64,
        revision: u64,
    },
    Prepare {
        ticket: Ticket,
        request: Request,
    },
    Cancel(Ticket),
    PreviewMember {
        ticket: Ticket,
        source: Ticket,
        handle: u64,
        index: usize,
    },
    PreviewSize {
        ticket: Ticket,
        source: Ticket,
        handle: u64,
        target: PreviewTarget,
    },
    Copy {
        source: Ticket,
        text: Arc<str>,
    },
    Save {
        ticket: Ticket,
        source: Ticket,
        handle: u64,
        format: Export,
        filename: String,
    },
}
pub struct PendingImage {
    pub instance: u64,
    pub revision: u64,
    pub image: ImageDraft,
}
pub struct State {
    pub route: Route,
    pub mode: SourceMode,
    pub image: Option<ImageDraft>,
    pub text: TextDraft,
    pub artwork: Artwork,
    pub results: Vec<ResultView>,
    pub member: Option<MemberView>,
    pub selected_member: Option<PreviewTarget>,
    pub pending: Option<PendingImage>,
    pub job: Option<Ticket>,
    pub cancelling: bool,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub confirm_reset: bool,
    pub confirm_clear_source: bool,
    pub dirty: bool,
    instance: u64,
    revision: u64,
    generation: u64,
    exhausted: bool,
}
impl State {
    pub fn new(instance: u64, route: Route) -> Self {
        let mut artwork = Artwork::default();
        if route == Route::Text {
            artwork.padding = 6;
        }
        Self {
            route,
            mode: if route == Route::Text {
                SourceMode::Text
            } else {
                SourceMode::Image
            },
            image: None,
            text: TextDraft {
                text: "E".into(),
                weight: 800,
                color: "#111111".into(),
            },
            artwork,
            results: Vec::new(),
            member: None,
            selected_member: None,
            pending: None,
            job: None,
            cancelling: false,
            error: None,
            notice: None,
            confirm_reset: false,
            confirm_clear_source: false,
            dirty: false,
            instance,
            revision: 0,
            generation: 0,
            exhausted: false,
        }
    }
    pub fn instance(&self) -> u64 {
        self.instance
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn has_work(&self) -> bool {
        self.dirty
            || self.image.is_some()
            || self.job.is_some()
            || self.pending.is_some()
            || !self.results.is_empty()
    }
    pub fn select_route(&mut self, route: Route) {
        if self.route == route {
            return;
        }
        self.route = route;
        self.selected_member = None;
        self.member = None;
    }
    pub fn switch_source(&mut self, mode: SourceMode) {
        if self.mode != mode {
            self.mode = mode;
            self.changed();
        }
    }
    pub fn changed(&mut self) {
        self.dirty = true;
        self.error = None;
        self.notice = None;
        self.member = None;
        if let Some(n) = self.revision.checked_add(1) {
            self.revision = n;
        } else {
            self.exhausted = true;
            self.results.clear();
            self.error = Some("Reopen the icon workspace before making more changes.".into());
        }
    }
    pub fn result(&self) -> Option<&ResultView> {
        self.results.iter().find(|r| r.source.route == self.route)
    }
    pub fn current(&self) -> bool {
        self.error.is_none()
            && self.result().is_some_and(|r| {
                r.source.instance == self.instance && r.source.revision == self.revision
            })
    }
    pub fn export_enabled(&self) -> bool {
        self.current()
            && self.job.is_none()
            && !self.confirm_reset
            && !self.confirm_clear_source
            && self.pending.is_none()
    }
    fn ticket(&mut self, kind: Kind) -> Option<Ticket> {
        if self.job.is_some()
            || self.pending.is_some()
            || self.confirm_reset
            || self.confirm_clear_source
        {
            return None;
        }
        if self.exhausted {
            self.error =
                Some("Reopen the icon workspace before starting another operation.".into());
            return None;
        }
        let Some(n) = self.generation.checked_add(1) else {
            self.exhausted = true;
            self.error =
                Some("Reopen the icon workspace before starting another operation.".into());
            return None;
        };
        self.generation = n;
        let t = Ticket {
            instance: self.instance,
            revision: self.revision,
            generation: n,
            route: self.route,
            kind,
        };
        self.job = Some(t);
        self.cancelling = false;
        self.notice = None;
        Some(t)
    }
    /// Host acquisition and clipboard work participates in the same ticket lifecycle.
    pub fn begin_host(&mut self, kind: Kind) -> Option<Ticket> {
        if !matches!(kind, Kind::Import | Kind::Copy) {
            return None;
        }
        self.ticket(kind)
    }
    pub fn finish_host(&mut self, ticket: Ticket) -> bool {
        if !matches!(ticket.kind, Kind::Import | Kind::Copy) {
            return false;
        }
        self.retire(ticket) == Some(true)
    }
    pub fn request(
        &mut self,
        text_ready: bool,
        validate: impl FnOnce(&Request) -> Result<(), String>,
    ) -> Option<Intent> {
        if self.job.is_some()
            || self.pending.is_some()
            || self.confirm_reset
            || self.confirm_clear_source
        {
            return None;
        }
        self.error = None;
        self.notice = None;
        let source = match self.mode {
            SourceMode::Image => match self.image.clone() {
                Some(image) => Source::Image(image),
                None => {
                    self.error = Some("Open an image or choose Letter / emoji.".into());
                    return None;
                }
            },
            SourceMode::Text => {
                if !text_ready {
                    self.error=Some("Letter and emoji rendering is unavailable. Your text is kept; choose an image or retry when the renderer is available.".into());
                    return None;
                }
                if self.text.text.is_empty()
                    || self.text.text.len() > MAX_TEXT_BYTES
                    || self.text.text.graphemes(true).count() > 4
                {
                    self.error = Some("Enter one to four complete letters or emoji.".into());
                    return None;
                }
                Source::Text(self.text.clone())
            }
        };
        if self.route == Route::Ico && self.artwork.ico_sizes.is_empty() {
            self.error = Some("Select at least one icon size.".into());
            return None;
        }
        let request = Request {
            route: self.route,
            source,
            artwork: self.artwork.clone(),
        };
        if let Err(e) = validate(&request) {
            self.error = Some(e);
            return None;
        }
        let ticket = self.ticket(Kind::Prepare)?;
        Some(Intent::Prepare { ticket, request })
    }
    fn retire(&mut self, ticket: Ticket) -> Option<bool> {
        if self.job != Some(ticket) {
            return None;
        }
        let current = ticket.instance == self.instance
            && ticket.revision == self.revision
            && !self.cancelling;
        self.job = None;
        self.cancelling = false;
        Some(current)
    }
    pub fn accept(
        &mut self,
        ctx: &egui::Context,
        ticket: Ticket,
        result: Result<PreparedView, String>,
    ) -> bool {
        if ticket.kind != Kind::Prepare {
            return false;
        }
        if self.retire(ticket) != Some(true) {
            return false;
        }
        let data = match result {
            Ok(data) => data,
            Err(e) => {
                self.error = Some(e);
                return false;
            }
        };
        if !valid_pixels(&data.preview)
            || data.entries.is_empty()
            || data.entries.len() > MAX_ENTRIES
            || data
                .entries
                .iter()
                .any(|e| e.name.len() > 240 || e.frames.len() > 7)
            || data.snippet.as_ref().is_some_and(|s| s.len() > 64 * 1024)
            || data.manifest.as_ref().is_some_and(|s| s.len() > 64 * 1024)
            || data.notes.len() > 16
            || data.notes.iter().any(|s| s.len() > 4096)
        {
            self.error =
                Some("Icon result exceeds the bounded preview or package metadata budget.".into());
            return false;
        }
        let texture = texture(
            ctx,
            &format!("icon-{}-{}", ticket.instance, ticket.generation),
            &data.preview,
        );
        self.results.retain(|r| r.source.route != ticket.route);
        self.results.push(ResultView {
            source: ticket,
            handle: data.handle,
            texture,
            width: data.preview.width,
            height: data.preview.height,
            entries: data.entries,
            snippet: data.snippet,
            manifest: data.manifest,
            filename: data.filename,
            notes: data.notes,
        });
        self.selected_member = None;
        self.member = None;
        self.error = None;
        true
    }
    pub fn preview_member(&mut self, index: usize) -> Option<Intent> {
        self.preview_target(PreviewTarget::Entry(index))
    }
    pub fn preview_target(&mut self, target: PreviewTarget) -> Option<Intent> {
        if !self.export_enabled() {
            return None;
        }
        let result = self.result()?;
        let allowed = match target {
            PreviewTarget::Entry(index) => result
                .entries
                .get(index)
                .is_some_and(|e| e.kind == EntryKind::Png),
            PreviewTarget::IcoFrame(size) => {
                self.route == Route::Ico && self.artwork.ico_sizes.contains(&size)
            }
            PreviewTarget::Appearance(size) => {
                if self.route == Route::App {
                    [29, 40, 60, 120, 180].contains(&size)
                } else {
                    [16, 32, 48, 96, 180].contains(&size)
                }
            }
        };
        if !allowed {
            return None;
        }
        let (source, handle) = (result.source, result.handle);
        self.selected_member = Some(target);
        self.member = None;
        let ticket = self.ticket(Kind::MemberPreview)?;
        Some(match target {
            PreviewTarget::Entry(index) => Intent::PreviewMember {
                ticket,
                source,
                handle,
                index,
            },
            _ => Intent::PreviewSize {
                ticket,
                source,
                handle,
                target,
            },
        })
    }
    pub fn accept_member(
        &mut self,
        ctx: &egui::Context,
        ticket: Ticket,
        source: Ticket,
        target: PreviewTarget,
        result: Result<Pixels, String>,
    ) -> bool {
        if ticket.kind != Kind::MemberPreview {
            return false;
        }
        if self.retire(ticket) != Some(true) {
            return false;
        }
        if self.route != source.route
            || self.selected_member != Some(target)
            || !self.result().is_some_and(|r| r.source == source)
        {
            return false;
        }
        match result {
            Ok(pixels) if valid_pixels(&pixels) => {
                self.member = Some(MemberView {
                    source,
                    target,
                    texture: texture(
                        ctx,
                        &format!("icon-member-{}-{}", ticket.instance, ticket.generation),
                        &pixels,
                    ),
                    width: pixels.width,
                    height: pixels.height,
                });
                true
            }
            Ok(_) => {
                self.error = Some("Selected icon preview exceeds its image budget.".into());
                false
            }
            Err(e) => {
                self.error = Some(e);
                false
            }
        }
    }
    pub fn show_artwork(&mut self) {
        self.selected_member = None;
        self.member = None;
    }
    pub fn cancel(&mut self) -> Option<Intent> {
        let ticket = self.job?;
        if self.cancelling {
            return None;
        }
        self.cancelling = true;
        Some(Intent::Cancel(ticket))
    }
    pub fn cancelled(&mut self, ticket: Ticket) -> bool {
        if self.job != Some(ticket) {
            return false;
        }
        self.job = None;
        self.cancelling = false;
        if ticket.revision == self.revision {
            self.notice = Some("Operation cancelled. Your artwork and options are kept.".into());
        }
        true
    }
    pub fn copy(&self) -> Option<Intent> {
        if !self.export_enabled() {
            return None;
        }
        let result = self.result()?;
        Some(Intent::Copy {
            source: result.source,
            text: Arc::clone(result.snippet.as_ref()?),
        })
    }
    pub fn save(&mut self, format: Export) -> Option<Intent> {
        if !self.export_enabled() {
            return None;
        }
        let permitted = match format {
            Export::Package => self.route != Route::Ico,
            Export::Ico => self.route == Route::Ico,
            Export::Manifest => self.route.website(),
        };
        if !permitted {
            return None;
        }
        let result = self.result()?;
        if format == Export::Manifest && result.manifest.is_none() {
            return None;
        }
        let (source, handle, filename) = (
            result.source,
            result.handle,
            if format == Export::Manifest {
                "site.webmanifest".into()
            } else {
                result.filename.clone()
            },
        );
        let ticket = self.ticket(Kind::Export)?;
        Some(Intent::Save {
            ticket,
            source,
            handle,
            format,
            filename,
        })
    }
    pub fn finish_export(&mut self, ticket: Ticket, result: Result<bool, String>) -> bool {
        if ticket.kind != Kind::Export {
            return false;
        }
        if self.retire(ticket) != Some(true) {
            return false;
        }
        self.notice = Some(match result {
            Ok(true) => "Saved.".into(),
            Ok(false) => "Save cancelled. Your artwork is kept.".into(),
            Err(e) => e,
        });
        true
    }
    pub fn stage_image(&mut self, instance: u64, revision: u64, image: ImageDraft) -> bool {
        if instance != self.instance || revision != self.revision || self.job.is_some() {
            return false;
        }
        if self.has_work() {
            self.pending = Some(PendingImage {
                instance,
                revision,
                image,
            });
        } else {
            self.image = Some(image);
            self.mode = SourceMode::Image;
            self.changed();
        }
        true
    }
    pub fn replace_pending(&mut self) -> bool {
        let Some(pending) = self.pending.take() else {
            return false;
        };
        if pending.instance != self.instance
            || pending.revision != self.revision
            || self.job.is_some()
        {
            return false;
        }
        self.image = Some(pending.image);
        self.mode = SourceMode::Image;
        self.changed();
        true
    }
    pub fn clear_source(&mut self) -> bool {
        if self.job.is_some() || self.pending.is_some() {
            return false;
        }
        match self.mode {
            SourceMode::Image => self.image = None,
            SourceMode::Text => self.text.text.clear(),
        }
        self.results.clear();
        self.member = None;
        self.selected_member = None;
        self.confirm_clear_source = false;
        self.changed();
        true
    }
    pub fn reset(&mut self) -> bool {
        if self.job.is_some() {
            return false;
        }
        let Some(next) = self.instance.checked_add(1) else {
            self.error = Some("Reopen the icon workspace before resetting.".into());
            return false;
        };
        *self = Self::new(next, self.route);
        true
    }
}
pub fn valid_pixels(p: &Pixels) -> bool {
    p.width > 0
        && p.height > 0
        && p.width <= PREVIEW_EDGE
        && p.height <= PREVIEW_EDGE
        && p.rgba.len() == p.width as usize * p.height as usize * 4
}
fn texture(ctx: &egui::Context, name: &str, p: &Pixels) -> egui::TextureHandle {
    ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied([p.width as usize, p.height as usize], &p.rgba),
        egui::TextureOptions::LINEAR,
    )
}
pub fn bounded_text(s: &str) -> &str {
    let mut n = s.len().min(16 * 1024);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    &s[..n]
}
