//! Original SVG family state. No filesystem, clipboard, clock or rendering work.
use polymath_svg_tools as svg_core;
use std::sync::Arc;
use svg_core::{Dimensions, Error, Inspection, Options, PreviewBackground};
pub const PREVIEW_EDGE: u32 = 640;
pub const CODE_PREVIEW_BYTES: usize = 16 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Tools,
    Inspector,
    Optimizer,
    Png,
}
impl Route {
    pub fn id(self) -> &'static str {
        match self {
            Self::Tools => "svg-tools",
            Self::Inspector => "svg-inspector",
            Self::Optimizer => "svg-optimizer",
            Self::Png => "svg-to-png",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Tools => "SVG workbench",
            Self::Inspector => "Inspect SVG",
            Self::Optimizer => "Optimize SVG",
            Self::Png => "SVG to PNG",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Preview,
    Code,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Prepare,
    Export,
    Import,
    Copy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
    pub kind: Kind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Svg,
    Png,
}
pub enum Intent {
    Open {
        confirm_replacement: bool,
    },
    Paste {
        confirm_replacement: bool,
    },
    Prepare {
        ticket: Ticket,
        route: Route,
        source: Arc<str>,
        filename: String,
        options: Options,
    },
    Cancel(Ticket),
    Copy {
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
}
pub struct PreparedView {
    pub handle: u64,
    pub svg: Arc<str>,
    pub inspection: Inspection,
    pub dimensions: Dimensions,
    pub diagnostics: Vec<String>,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub svg_filename: String,
    pub png_filename: String,
}
pub struct ResultView {
    pub source: Ticket,
    pub data: PreparedView,
    pub texture: egui::TextureHandle,
}
pub struct State {
    pub route: Route,
    pub view: View,
    pub source: String,
    pub filename: String,
    pub options: Options,
    pub background: PreviewBackground,
    pub custom_width_enabled: bool,
    pub custom_width: String,
    pub result: Option<ResultView>,
    pub job: Option<Ticket>,
    pub cancelling: bool,
    pub error: Option<Error>,
    pub notice: Option<String>,
    pub confirm_clear: bool,
    pub dirty: bool,
    instance: u64,
    revision: u64,
    generation: u64,
    exhausted: bool,
}
impl State {
    pub fn new(instance: u64, route: Route) -> Self {
        Self {
            route,
            view: if route == Route::Optimizer {
                View::Code
            } else {
                View::Preview
            },
            source: String::new(),
            filename: "image.svg".into(),
            options: Options::default(),
            background: PreviewBackground::Transparent,
            custom_width_enabled: false,
            custom_width: String::new(),
            result: None,
            job: None,
            cancelling: false,
            error: None,
            notice: None,
            confirm_clear: false,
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
            || !self.source.is_empty()
            || self.job.is_some()
            || self.options != Options::default()
            || self.custom_width_enabled
            || !self.custom_width.is_empty()
    }
    pub fn begin_host(&mut self, kind: Kind) -> Option<Ticket> {
        self.ticket(kind)
    }
    pub fn finish_host(&mut self, ticket: Ticket) -> bool {
        self.retire(ticket).unwrap_or(false)
    }
    pub fn select_route(&mut self, route: Route) {
        self.route = route;
    }
    pub fn changed(&mut self) {
        self.dirty = true;
        self.error = None;
        self.notice = None;
        if let Some(next) = self.revision.checked_add(1) {
            self.revision = next;
        } else {
            self.exhausted = true;
            self.result = None;
            self.error = Some(Error::new(
                "generation-limit",
                "Close and reopen this SVG workspace before making more changes.",
            ));
        }
    }
    pub fn replace_source(&mut self, source: String, filename: String) -> Result<(), Error> {
        if source.len() > svg_core::MAX_SOURCE_BYTES {
            return Err(Error::new(
                "source-limit",
                "SVG source exceeds the 1 MiB input limit.",
            ));
        }
        if self.job.is_some() {
            return Err(Error::new(
                "busy",
                "Cancel the current operation before replacing the SVG.",
            ));
        }
        self.source = source;
        self.filename = filename;
        self.changed();
        Ok(())
    }
    pub fn current(&self) -> bool {
        self.result.as_ref().is_some_and(|r| {
            r.source.instance == self.instance && r.source.revision == self.revision
        }) && self.error.is_none()
    }
    pub fn export_enabled(&self) -> bool {
        self.current() && self.job.is_none() && !self.confirm_clear
    }
    fn ticket(&mut self, kind: Kind) -> Option<Ticket> {
        if self.exhausted {
            self.error = Some(Error::new(
                "generation-limit",
                "Close and reopen this SVG workspace before starting another operation.",
            ));
            return None;
        }
        if self.job.is_some() {
            return None;
        }
        let Some(next) = self.generation.checked_add(1) else {
            self.exhausted = true;
            self.error = Some(Error::new(
                "generation-limit",
                "Close and reopen this SVG workspace before starting another operation.",
            ));
            return None;
        };
        self.generation = next;
        let t = Ticket {
            instance: self.instance,
            revision: self.revision,
            generation: next,
            kind,
        };
        self.job = Some(t);
        self.cancelling = false;
        Some(t)
    }
    pub fn request(&mut self) -> Option<Intent> {
        if self.job.is_some() || self.confirm_clear {
            return None;
        }
        self.error = None;
        self.notice = None;
        if self.source.trim().is_empty() {
            self.error = Some(Error::new(
                "empty-source",
                "Paste SVG source or open an SVG file to begin.",
            ));
            return None;
        }
        if self.source.len() > svg_core::MAX_SOURCE_BYTES {
            self.error = Some(Error::new(
                "source-limit",
                "SVG source exceeds the 1 MiB input limit.",
            ));
            return None;
        }
        let mut options = self.options.clone();
        options.preview_background = PreviewBackground::Transparent;
        options.custom_width = if self.custom_width_enabled {
            match self.custom_width.trim().parse::<u32>() {
                Ok(n) if (1..=svg_core::MAX_EDGE).contains(&n) => Some(n),
                _ => {
                    self.error = Some(Error::new(
                        "invalid-dimensions",
                        "Custom width must be an integer from 1 to 16,384.",
                    ));
                    return None;
                }
            }
        } else {
            None
        };
        if let Err(error) = options.validate() {
            self.error = Some(error);
            return None;
        }
        let ticket = self.ticket(Kind::Prepare)?;
        Some(Intent::Prepare {
            ticket,
            route: self.route,
            source: Arc::from(self.source.as_str()),
            filename: self.filename.clone(),
            options,
        })
    }
    fn retire(&mut self, t: Ticket) -> Option<bool> {
        if self.job != Some(t) {
            return None;
        }
        let publish =
            !self.cancelling && t.instance == self.instance && t.revision == self.revision;
        self.job = None;
        self.cancelling = false;
        Some(publish)
    }
    pub fn accept(
        &mut self,
        ctx: &egui::Context,
        t: Ticket,
        result: Result<PreparedView, Error>,
    ) -> bool {
        if t.kind != Kind::Prepare {
            return false;
        }
        let Some(current) = self.retire(t) else {
            return false;
        };
        if !current {
            return false;
        }
        match result {
            Err(e) => {
                self.error = Some(e);
                false
            }
            Ok(mut data) => {
                let valid = data.width > 0
                    && data.height > 0
                    && data.width <= PREVIEW_EDGE
                    && data.height <= PREVIEW_EDGE
                    && data.rgba.len() == data.width as usize * data.height as usize * 4
                    && data.svg.len() <= svg_core::MAX_OUTPUT_BYTES;
                if !valid {
                    self.error = Some(Error::new(
                        "preview-limit",
                        "The preview exceeded its bounded image or source budget.",
                    ));
                    return false;
                }
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [data.width as usize, data.height as usize],
                    &data.rgba,
                );
                let texture = ctx.load_texture(
                    format!("svg-preview-{}-{}", t.instance, t.generation),
                    image,
                    egui::TextureOptions::LINEAR,
                );
                data.rgba = Vec::new();
                self.result = Some(ResultView {
                    source: t,
                    data,
                    texture,
                });
                self.error = None;
                true
            }
        }
    }
    pub fn cancel(&mut self) -> Option<Intent> {
        let t = self.job?;
        if self.cancelling {
            return None;
        }
        self.cancelling = true;
        Some(Intent::Cancel(t))
    }
    pub fn cancelled(&mut self, t: Ticket) -> bool {
        if self.job != Some(t) {
            return false;
        }
        let same = t.revision == self.revision;
        self.job = None;
        self.cancelling = false;
        if same {
            self.notice = Some("Operation cancelled. Your SVG and options are kept.".into());
        }
        true
    }
    pub fn copy(&self) -> Option<Intent> {
        if !self.export_enabled() {
            return None;
        }
        let r = self.result.as_ref()?;
        Some(Intent::Copy {
            source: r.source,
            text: Arc::clone(&r.data.svg),
        })
    }
    pub fn save(&mut self, format: Format) -> Option<Intent> {
        if !self.export_enabled() {
            return None;
        }
        let r = self.result.as_ref()?;
        let (source, handle, filename) = (
            r.source,
            r.data.handle,
            if format == Format::Svg {
                r.data.svg_filename.clone()
            } else {
                r.data.png_filename.clone()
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
    pub fn finish_export(&mut self, t: Ticket, result: Result<bool, Error>) -> bool {
        if t.kind != Kind::Export {
            return false;
        }
        let Some(current) = self.retire(t) else {
            return false;
        };
        if !current {
            return false;
        }
        match result {
            Ok(saved) => {
                self.notice = Some(
                    if saved {
                        "Saved."
                    } else {
                        "Save cancelled. Your SVG is kept."
                    }
                    .into(),
                )
            }
            Err(e) => self.notice = Some(e.message),
        }
        true
    }
    pub fn clear(&mut self) -> bool {
        if self.job.is_some() {
            return false;
        }
        self.source.clear();
        self.filename = "image.svg".into();
        self.result = None;
        self.confirm_clear = false;
        self.changed();
        self.dirty = false;
        true
    }
}
pub fn bounded_text(text: &str) -> &str {
    let mut n = text.len().min(CODE_PREVIEW_BYTES);
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    &text[..n]
}

#[cfg(test)]
mod counter_tests {
    use super::*;
    #[test]
    fn exhausted_identity_never_silently_reuses_a_ticket() {
        let mut s = State::new(1, Route::Tools);
        s.source = "<svg/>".into();
        s.generation = u64::MAX;
        assert!(s.request().is_none());
        assert_eq!(s.error.as_ref().unwrap().class, "generation-limit");
        assert!(s.job.is_none());
        s.generation = 0;
        s.changed();
        assert!(s.request().is_none());
        let mut r = State::new(2, Route::Tools);
        r.source = "<svg/>".into();
        r.revision = u64::MAX;
        r.changed();
        assert!(r.request().is_none());
        assert_eq!(r.error.as_ref().unwrap().class, "generation-limit");
    }
}
