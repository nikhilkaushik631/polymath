//! Original, bounded icon geometry and packages. Host owns input and publication.
mod model;
mod native;
mod package;
mod raster;
mod scene;
pub use model::*;
pub use native::{MAX_TEXT_FRAME_BYTES, decode_text_frame};
pub use package::{EntryKind, EntrySpec, Variant};
pub use raster::{DecodedImage, decode_image};
pub use scene::{Scene, SceneInfo, SceneKind, prepare_scene};
use std::io::{Seek, Write};

pub const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_INPUT_PIXELS: u64 = 16_000_000;
pub const MAX_INPUT_EDGE: u32 = 16_384;
pub const MAX_MASTER_EDGE: u32 = 1024;
pub const MAX_PREVIEW_EDGE: u32 = 640;
pub const MAX_ENTRY_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_PACKAGE_BYTES: u64 = 32 * 1024 * 1024;
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Error {
    pub class: String,
    pub message: String,
}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn error(class: &str, message: &str) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
    }
}
pub trait Control {
    fn cancelled(&self) -> bool;
}
impl<F: Fn() -> bool> Control for F {
    fn cancelled(&self) -> bool {
        self()
    }
}
pub(crate) fn check(control: &dyn Control) -> Result<()> {
    if control.cancelled() {
        Err(error("cancelled", "Icon operation cancelled."))
    } else {
        Ok(())
    }
}
#[derive(Debug, Clone)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
impl Raster {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self> {
        if width == 0
            || height == 0
            || width > MAX_INPUT_EDGE
            || height > MAX_INPUT_EDGE
            || u64::from(width) * u64::from(height) > MAX_INPUT_PIXELS
        {
            return Err(error(
                "pixel-limit",
                "Icon source exceeds 16 million pixels or a 16,384-pixel edge.",
            ));
        }
        if u64::from(width) * u64::from(height) * 4 != rgba.len() as u64 {
            return Err(error(
                "invalid-raster",
                "Icon pixels do not match their dimensions.",
            ));
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }
}
pub enum Source {
    Image(Raster),
    Text(TextSource),
    RenderedText {
        source: TextSource,
        glyph: GlyphRaster,
    },
}
pub struct GlyphRaster {
    pub raster: Raster,
    pub renderer: String,
    pub notes: Vec<String>,
}
pub trait TextRasterizer {
    fn rasterize(&self, source: &TextSource, control: &dyn Control) -> Result<GlyphRaster>;
}
pub struct Prepared {
    pub route: Route,
    pub options: Options,
    pub notes: Vec<String>,
    pub text_renderer: Option<String>,
    pub manifest: Option<String>,
    pub snippet: Option<String>,
    master: std::sync::Arc<Raster>,
    source_aspect: f64,
    text: bool,
    entries: Vec<EntrySpec>,
}
pub fn prepare(
    route: Route,
    source: Source,
    options: Options,
    text_renderer: &dyn TextRasterizer,
    control: &dyn Control,
) -> Result<Prepared> {
    let scene = Scene::from_source(source, text_renderer, control)?;
    prepare_scene(route, scene, options, control)
}

impl Prepared {
    pub fn entries(&self) -> &[EntrySpec] {
        &self.entries
    }
    pub fn can_export(&self) -> bool {
        self.route != Route::ImageToIco || !self.options.sizes.is_empty()
    }
    pub fn preview(&self, edge: u32, control: &dyn Control) -> Result<Raster> {
        if edge == 0 || edge > MAX_PREVIEW_EDGE {
            return Err(error("preview-limit", "Preview edge must be 1 to 640."));
        }
        raster::render(
            &self.master,
            self.source_aspect,
            self.text,
            &self.options,
            edge,
            Variant::Ordinary,
            control,
        )
    }
    pub fn preview_entry(
        &self,
        index: usize,
        max_edge: u32,
        control: &dyn Control,
    ) -> Result<Raster> {
        if max_edge == 0 || max_edge > MAX_PREVIEW_EDGE {
            return Err(error("preview-limit", "Preview edge must be 1 to 640."));
        }
        let entry = self
            .entries
            .get(index)
            .ok_or_else(|| error("entry", "Choose an existing icon output."))?;
        let edge = entry
            .edge
            .ok_or_else(|| error("entry", "This output is text metadata, not an image."))?
            .min(max_edge);
        raster::render(
            &self.master,
            self.source_aspect,
            self.text,
            &self.options,
            edge,
            entry.variant,
            control,
        )
    }
    pub fn render_entry(&self, index: usize, control: &dyn Control) -> Result<Raster> {
        let entry = self
            .entries
            .get(index)
            .ok_or_else(|| error("entry", "Choose an existing icon output."))?;
        let edge = entry
            .edge
            .ok_or_else(|| error("entry", "This output is text metadata, not an image."))?;
        raster::render(
            &self.master,
            self.source_aspect,
            self.text,
            &self.options,
            edge,
            entry.variant,
            control,
        )
    }
    pub fn write_ico(&self, writer: impl Write, control: &dyn Control) -> Result<()> {
        package::ico(self, writer, control)
    }
    pub fn write_package<W: Write + Seek>(&self, writer: W, control: &dyn Control) -> Result<W> {
        package::zip(self, writer, control)
    }
}
#[cfg(test)]
mod tests;
