//! Artifact-only asset workbench state. No renderer, clock, entropy, clipboard or filesystem.
use serde_json::{Value, json};
use std::sync::Arc;

pub const PREVIEW_EDGE: u32 = 1024;
pub const MAX_PIXELS: u64 = 64_000_000;
pub const MAX_TEXT_BYTES: usize = 8192;
pub const MAX_TEXT_LINES: usize = 64;
pub const SOURCE_PREVIEW_BYTES: usize = 16 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    CssGrain,
    Background,
    Placeholder,
}
impl Route {
    pub fn id(self) -> &'static str {
        match self {
            Self::CssGrain => "css-noise-generator",
            Self::Background => "noise-texture-generator",
            Self::Placeholder => "placeholder-image",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::CssGrain => "CSS grain",
            Self::Background => "Backgrounds & textures",
            Self::Placeholder => "Placeholder image",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Solid,
    Linear,
    Radial,
    Mesh,
    Noise,
    Dots,
    Grid,
    Stripes,
    Diagonal,
    Checker,
    Waves,
    Zigzag,
    Triangles,
    Circles,
}
pub const STYLES: [Style; 14] = [
    Style::Solid,
    Style::Linear,
    Style::Radial,
    Style::Mesh,
    Style::Noise,
    Style::Dots,
    Style::Grid,
    Style::Stripes,
    Style::Diagonal,
    Style::Checker,
    Style::Waves,
    Style::Zigzag,
    Style::Triangles,
    Style::Circles,
];
impl Style {
    pub fn id(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Linear => "linear",
            Self::Radial => "radial",
            Self::Mesh => "mesh",
            Self::Noise => "noise",
            Self::Dots => "dots",
            Self::Grid => "grid",
            Self::Stripes => "stripes",
            Self::Diagonal => "diagonal",
            Self::Checker => "checker",
            Self::Waves => "waves",
            Self::Zigzag => "zigzag",
            Self::Triangles => "triangles",
            Self::Circles => "circles",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Solid => "Solid",
            Self::Linear => "Linear gradient",
            Self::Radial => "Radial gradient",
            Self::Mesh => "Mesh gradient",
            Self::Noise => "Noise / grain",
            Self::Dots => "Dots",
            Self::Grid => "Grid",
            Self::Stripes => "Stripes",
            Self::Diagonal => "Diagonal lines",
            Self::Checker => "Checkerboard",
            Self::Waves => "Waves",
            Self::Zigzag => "Zigzag",
            Self::Triangles => "Triangles",
            Self::Circles => "Circles",
        }
    }
    pub fn css(self) -> bool {
        matches!(
            self,
            Self::Solid
                | Self::Linear
                | Self::Radial
                | Self::Dots
                | Self::Grid
                | Self::Stripes
                | Self::Diagonal
                | Self::Checker
        )
    }
    pub fn shuffle(self) -> bool {
        matches!(self, Self::Mesh | Self::Noise | Self::Triangles)
    }
    pub fn scale(self) -> bool {
        !matches!(
            self,
            Self::Solid | Self::Linear | Self::Radial | Self::Mesh | Self::Noise
        )
    }
    pub fn weight(self) -> bool {
        self.scale() || self == Self::Noise
    }
    pub fn weight_active(self) -> bool {
        self.weight() && !matches!(self, Self::Checker | Self::Triangles)
    }
    pub fn angle(self) -> bool {
        matches!(self, Self::Linear | Self::Stripes)
    }
    pub fn colors_used(self, count: usize) -> usize {
        match self {
            Self::Solid | Self::Noise => 1,
            Self::Linear | Self::Radial | Self::Mesh | Self::Triangles => count,
            _ => 2,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpg,
    Webp,
    Svg,
}
impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpg => "JPG",
            Self::Webp => "WebP",
            Self::Svg => "SVG",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Webp => "webp",
            Self::Svg => "svg",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    None,
    Cross,
    Grid,
}
impl Pattern {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Cross => "Cross",
            Self::Grid => "Grid",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Cross => "cross",
            Self::Grid => "grid",
        }
    }
}
pub const PALETTES: [[&str; 4]; 6] = [
    ["#4D6FFF", "#FFD84D", "#FF6B5E", "#111111"],
    ["#F4F0E8", "#111111", "#FF6B5E", "#4D6FFF"],
    ["#0F172A", "#22D3EE", "#A78BFA", "#F472B6"],
    ["#FDE68A", "#F97316", "#DC2626", "#7C2D12"],
    ["#ECFCCB", "#84CC16", "#14532D", "#FDE047"],
    ["#FCE7F3", "#F472B6", "#8B5CF6", "#1E1B4B"],
];
pub const BACKGROUND_SIZES: [(&str, u32, u32); 6] = [
    ("Desktop", 1920, 1080),
    ("4K", 3840, 2160),
    ("Phone", 1170, 2532),
    ("Square", 1080, 1080),
    ("Tile", 512, 512),
    ("Banner", 1500, 500),
];
pub const PLACEHOLDER_SIZES: [(&str, u32, u32); 9] = [
    ("Open Graph", 1200, 630),
    ("Full HD", 1920, 1080),
    ("Square", 1080, 1080),
    ("Story", 1080, 1920),
    ("Avatar", 400, 400),
    ("Card", 800, 600),
    ("Leaderboard", 728, 90),
    ("Medium rectangle", 300, 250),
    ("Skyscraper", 160, 600),
];
#[derive(Clone, Debug, PartialEq)]
pub struct CssGrain {
    pub color: String,
    pub grain: u16,
    pub detail: u8,
    pub strength: u8,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Background {
    pub style: Style,
    pub width: String,
    pub height: String,
    pub colors: Vec<String>,
    pub scale: u16,
    pub weight: u8,
    pub angle: u16,
    pub seed: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Placeholder {
    pub width: String,
    pub height: String,
    pub text: String,
    pub background: String,
    pub foreground: String,
    pub pattern: Pattern,
    pub format: Format,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Draft {
    CssGrain(CssGrain),
    Background(Background),
    Placeholder(Placeholder),
}
impl Draft {
    pub fn new(route: Route) -> Self {
        match route {
            Route::CssGrain => Self::CssGrain(CssGrain {
                color: "#4D6FFF".into(),
                grain: 80,
                detail: 3,
                strength: 45,
            }),
            Route::Background => Self::Background(Background {
                style: Style::Noise,
                width: "1920".into(),
                height: "1080".into(),
                colors: PALETTES[0].iter().map(|x| (*x).into()).collect(),
                scale: 48,
                weight: 30,
                angle: 135,
                seed: 7,
            }),
            Route::Placeholder => Self::Placeholder(Placeholder {
                width: "1200".into(),
                height: "630".into(),
                text: String::new(),
                background: "#E5E5E5".into(),
                foreground: "#555555".into(),
                pattern: Pattern::Cross,
                format: Format::Png,
            }),
        }
    }
    pub fn route(&self) -> Route {
        match self {
            Self::CssGrain(_) => Route::CssGrain,
            Self::Background(_) => Route::Background,
            Self::Placeholder(_) => Route::Placeholder,
        }
    }
    pub fn dimensions(&self) -> Result<(u32, u32), String> {
        let (width, height, min) = match self {
            Self::CssGrain(_) => return Ok((240, 240)),
            Self::Background(d) => (&d.width, &d.height, 16),
            Self::Placeholder(d) => (&d.width, &d.height, 1),
        };
        let parse = |value: &str, label: &str| {
            let parsed = value
                .parse::<u32>()
                .map_err(|_| format!("{label} must be a whole number from {min} to 8000 px."))?;
            if !(min..=8000).contains(&parsed) {
                return Err(format!("{label} must be from {min} to 8000 px."));
            }
            Ok(parsed)
        };
        let (w, h) = (parse(width, "Width")?, parse(height, "Height")?);
        if u64::from(w) * u64::from(h) > MAX_PIXELS {
            return Err("Output exceeds 64 million pixels.".into());
        }
        Ok((w, h))
    }
    /// Original bounded host DTO; adapter maps these fields to the core's frozen parser.
    pub fn parameters(&self) -> Result<Value, String> {
        let (width, height) = self.dimensions()?;
        Ok(match self {
            Self::CssGrain(d) => {
                json!({"color":d.color,"grain":d.grain,"detail":d.detail,"strength":d.strength})
            }
            Self::Background(d) => {
                if !(2..=6).contains(&d.colors.len()) {
                    return Err("Keep between two and six palette colors.".into());
                }
                json!({"mode":d.style.id(),"width":width,"height":height,"colors":d.colors,"scale":d.scale,"weight":d.weight,"angle":d.angle,"seed":d.seed})
            }
            Self::Placeholder(d) => {
                if d.text.len() > MAX_TEXT_BYTES || d.text.split('\n').count() > MAX_TEXT_LINES {
                    return Err("Text is limited to 8 KiB and 64 lines.".into());
                }
                json!({"width":width,"height":height,"text":d.text,"background":d.background,"foreground":d.foreground,"pattern":d.pattern.id(),"format":d.format.label()})
            }
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobKind {
    Preview,
    Export,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
    pub kind: JobKind,
}
pub struct PreparedAsset {
    /// Opaque worker-retained Prepared identity; not a path or arbitrary rendering authority.
    pub handle: u64,
    pub width: u32,
    pub height: u32,
    pub preview_width: u32,
    pub preview_height: u32,
    pub rgba: Vec<u8>,
    /// Optional bounded black-matte pixels, prepared off-thread for Background JPG viewing.
    pub jpeg_rgba: Option<Vec<u8>>,
    pub css: Option<Arc<str>>,
    pub svg: Option<Arc<str>>,
    pub svg_uri: Option<Arc<str>>,
    pub notes: Vec<String>,
    pub transparency: bool,
    pub jpeg_matte: Option<String>,
    pub encoded_bytes: Option<u64>,
}
pub struct ResultView {
    pub ticket: Ticket,
    pub asset: PreparedAsset,
    pub texture: egui::TextureHandle,
    pub jpeg_texture: Option<egui::TextureHandle>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKind {
    Css,
    Svg,
    SvgDataUri,
}
pub enum Intent {
    Preview {
        ticket: Ticket,
        route: Route,
        parameters: Value,
    },
    /// Host obtains entropy only in response to this explicit action.
    Shuffle {
        instance: u64,
        revision: u64,
    },
    Copy {
        kind: CopyKind,
        source: Ticket,
        text: Arc<str>,
    },
    Save {
        ticket: Ticket,
        source: Ticket,
        handle: u64,
        format: Format,
        filename: String,
    },
    Cancel(Ticket),
}
pub struct Progress {
    pub completed: u64,
    pub total: u64,
    pub label: String,
}
pub struct State {
    pub draft: Draft,
    pub result: Option<ResultView>,
    pub error: Option<String>,
    pub export_error: Option<String>,
    pub notice: Option<String>,
    pub job: Option<Ticket>,
    pub cancelling: bool,
    pub progress: Option<Progress>,
    pub confirm_reset: bool,
    pub needs_preview: bool,
    pub repeated_tile: bool,
    pub background_jpg_preview: bool,
    pub dirty: bool,
    instance: u64,
    revision: u64,
    generation: u64,
}
impl State {
    pub fn new(instance: u64, route: Route) -> Self {
        Self {
            draft: Draft::new(route),
            result: None,
            error: None,
            export_error: None,
            notice: None,
            job: None,
            cancelling: false,
            progress: None,
            confirm_reset: false,
            needs_preview: true,
            repeated_tile: false,
            background_jpg_preview: false,
            dirty: false,
            instance,
            revision: 0,
            generation: 0,
        }
    }
    pub fn instance(&self) -> u64 {
        self.instance
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn changed(&mut self) {
        let Some(next) = self.revision.checked_add(1) else {
            self.error = Some("Draft revision exhausted; reopen this workspace.".into());
            self.result = None;
            self.needs_preview = false;
            return;
        };
        self.revision = next;
        self.dirty = true;
        self.needs_preview = true;
        self.error = None;
        self.export_error = None;
        self.notice = None;
    }
    /// A display preference only; it neither regenerates nor dirties source data.
    pub fn set_background_jpg_preview(&mut self, jpg: bool) -> bool {
        if self.draft.route() != Route::Background || self.background_jpg_preview == jpg {
            return false;
        }
        self.background_jpg_preview = jpg;
        true
    }
    pub fn current(&self) -> bool {
        self.error.is_none()
            && self.result.as_ref().is_some_and(|r| {
                r.ticket.instance == self.instance && r.ticket.revision == self.revision
            })
    }
    fn ticket(&mut self, kind: JobKind) -> Option<Ticket> {
        let Some(generation) = self.generation.checked_add(1) else {
            let message = "This workspace reached its operation limit. Reopen it before starting another operation.".to_owned();
            match kind {
                JobKind::Preview => self.error = Some(message),
                JobKind::Export => self.export_error = Some(message),
            }
            self.needs_preview = false;
            return None;
        };
        self.generation = generation;
        Some(Ticket {
            instance: self.instance,
            revision: self.revision,
            generation: self.generation,
            kind,
        })
    }
    pub fn preview(&mut self) -> Option<Intent> {
        if self.job.is_some() {
            return None;
        }
        self.needs_preview = false;
        self.notice = None;
        let parameters = match self.draft.parameters() {
            Ok(v) => v,
            Err(e) => {
                self.error = Some(e);
                return None;
            }
        };
        let ticket = self.ticket(JobKind::Preview)?;
        self.job = Some(ticket);
        self.cancelling = false;
        Some(Intent::Preview {
            ticket,
            route: self.draft.route(),
            parameters,
        })
    }
    pub fn accept_preview(
        &mut self,
        ctx: &egui::Context,
        ticket: Ticket,
        result: Result<PreparedAsset, String>,
    ) -> bool {
        if self.job != Some(ticket) || ticket.kind != JobKind::Preview {
            return false;
        }
        self.job = None;
        self.progress = None;
        let cancelled = std::mem::take(&mut self.cancelling);
        if ticket.instance != self.instance || ticket.revision != self.revision {
            return false;
        }
        if cancelled {
            self.notice = Some("Preview cancelled. Your settings are kept.".into());
            return true;
        }
        match result {
            Ok(mut asset) => {
                let size = usize::try_from(
                    u64::from(asset.preview_width) * u64::from(asset.preview_height) * 4,
                )
                .ok();
                let oversized_source = [
                    asset.css.as_ref(),
                    asset.svg.as_ref(),
                    asset.svg_uri.as_ref(),
                ]
                .into_iter()
                .flatten()
                .any(|source| source.len() > 4 * 1024 * 1024);
                if self.draft.dimensions().ok() != Some((asset.width, asset.height))
                    || asset.preview_width == 0
                    || asset.preview_height == 0
                    || asset.preview_width > PREVIEW_EDGE
                    || asset.preview_height > PREVIEW_EDGE
                    || size != Some(asset.rgba.len())
                    || asset.jpeg_rgba.as_ref().is_some_and(|rgba| {
                        self.draft.route() != Route::Background || size != Some(rgba.len())
                    })
                    || oversized_source
                    || asset.notes.len() > 32
                    || asset.notes.iter().map(String::len).sum::<usize>() > 8192
                {
                    self.error = Some("Prepared preview exceeded its bounds.".into());
                    return true;
                }
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [asset.preview_width as usize, asset.preview_height as usize],
                    &asset.rgba,
                );
                asset.rgba.clear();
                asset.rgba.shrink_to_fit();
                let texture = ctx.load_texture(
                    format!("generated-asset-{}-{}", self.instance, ticket.generation),
                    image,
                    egui::TextureOptions::LINEAR,
                );
                let jpeg_texture = asset.jpeg_rgba.take().map(|rgba| {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [asset.preview_width as usize, asset.preview_height as usize],
                        &rgba,
                    );
                    ctx.load_texture(
                        format!(
                            "generated-asset-jpg-{}-{}",
                            self.instance, ticket.generation
                        ),
                        image,
                        egui::TextureOptions::LINEAR,
                    )
                });
                self.result = Some(ResultView {
                    ticket,
                    asset,
                    texture,
                    jpeg_texture,
                });
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
        true
    }
    pub fn shuffle_request(&self) -> Option<Intent> {
        matches!(&self.draft,Draft::Background(d) if d.style.shuffle()).then_some(Intent::Shuffle {
            instance: self.instance,
            revision: self.revision,
        })
    }
    pub fn accept_seed(&mut self, instance: u64, revision: u64, seed: u64) -> bool {
        if instance != self.instance || revision != self.revision || self.job.is_some() {
            return false;
        }
        if let Draft::Background(d) = &mut self.draft {
            if d.style.shuffle() {
                d.seed = seed;
                self.changed();
                return true;
            }
        }
        false
    }
    pub fn cancel(&mut self) -> Option<Intent> {
        let ticket = self.job?;
        if self.cancelling {
            return None;
        }
        self.cancelling = true;
        Some(Intent::Cancel(ticket))
    }
    pub fn reset(&mut self) -> bool {
        if self.job.is_some() {
            return false;
        }
        let route = self.draft.route();
        self.draft = Draft::new(route);
        self.changed();
        self.confirm_reset = false;
        self.dirty = false;
        true
    }
    pub fn save(&mut self, format: Format) -> Option<Intent> {
        if !self.current() || self.job.is_some() {
            return None;
        }
        let result = self.result.as_ref()?;
        let valid = match self.draft.route() {
            Route::CssGrain => false,
            Route::Background => matches!(format, Format::Png | Format::Jpg),
            Route::Placeholder => true,
        };
        if !valid {
            return None;
        }
        let source = result.ticket;
        let handle = result.asset.handle;
        let prefix = if self.draft.route() == Route::Placeholder {
            "placeholder"
        } else {
            "background"
        };
        let filename = format!(
            "{prefix}-{}x{}.{}",
            result.asset.width,
            result.asset.height,
            format.id()
        );
        let ticket = self.ticket(JobKind::Export)?;
        self.job = Some(ticket);
        self.cancelling = false;
        self.export_error = None;
        Some(Intent::Save {
            ticket,
            source,
            handle,
            format,
            filename,
        })
    }
    pub fn finish_export(&mut self, ticket: Ticket, result: Result<Option<bool>, String>) -> bool {
        if self.job != Some(ticket) || ticket.kind != JobKind::Export {
            return false;
        }
        self.job = None;
        self.progress = None;
        self.cancelling = false;
        if ticket.instance != self.instance || ticket.revision != self.revision {
            return false;
        }
        match result {
            Ok(Some(false)) => self.notice = Some("Saved.".into()),
            Ok(Some(true)) => {
                self.notice = Some(
                    "Saved complete output; destination synchronization needs verification.".into(),
                )
            }
            Ok(None) => self.notice = Some("Save cancelled. Your result is kept.".into()),
            Err(e) => self.export_error = Some(e),
        }
        true
    }
    pub fn can_copy(&self, kind: CopyKind) -> bool {
        if !self.current() || self.job.is_some() {
            return false;
        }
        let permitted = match (&self.draft, kind) {
            (Draft::CssGrain(_), CopyKind::Css) => true,
            (Draft::Background(d), CopyKind::Css) => d.style.css(),
            (Draft::Placeholder(_), CopyKind::Svg | CopyKind::SvgDataUri) => true,
            _ => false,
        };
        permitted
            && self.result.as_ref().is_some_and(|result| match kind {
                CopyKind::Css => result.asset.css.is_some(),
                CopyKind::Svg => result.asset.svg.is_some(),
                CopyKind::SvgDataUri => result.asset.svg_uri.is_some(),
            })
    }
    pub fn copy(&self, kind: CopyKind) -> Option<Intent> {
        if !self.can_copy(kind) {
            return None;
        }
        let result = self.result.as_ref()?;
        let text = match kind {
            CopyKind::Css => result.asset.css.clone(),
            CopyKind::Svg => result.asset.svg.clone(),
            CopyKind::SvgDataUri => result.asset.svg_uri.clone(),
        }?;
        Some(Intent::Copy {
            kind,
            source: result.ticket,
            text,
        })
    }
}

#[cfg(test)]
mod sequence_tests {
    use super::*;
    #[test]
    fn exhausted_generation_reports_error_without_reusing_ticket_or_starting_job() {
        let mut state = State::new(1, Route::Placeholder);
        state.generation = u64::MAX;
        assert!(state.preview().is_none());
        assert!(
            state
                .error
                .as_deref()
                .is_some_and(|e| e.contains("operation limit"))
        );
        assert_eq!(state.generation, u64::MAX);
        assert!(state.job.is_none() && !state.needs_preview);
        state.error = None;
        assert!(state.ticket(JobKind::Export).is_none());
        assert!(
            state
                .export_error
                .as_deref()
                .is_some_and(|e| e.contains("operation limit"))
        );
        assert_eq!(state.generation, u64::MAX);
        assert!(state.job.is_none() && !state.needs_preview);
    }
}
