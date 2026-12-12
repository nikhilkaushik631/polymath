//! Original bounded SVG workbench. No filesystem/network/ambient font access.
mod css;
mod numbers;
mod references;
mod resources;
mod xml;
use image::ImageEncoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

pub const ROUTES: [&str; 4] = ["svg-tools", "svg-inspector", "svg-optimizer", "svg-to-png"];
pub const SVG_NS: &str = "http://www.w3.org/2000/svg";
pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;
pub const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_NODES: usize = 20_000;
pub const MAX_DEPTH: usize = 128;
pub const MAX_PATH_OPERATIONS: usize = 100_000;
pub const MAX_EDGE: u32 = 16_384;
pub const MAX_PIXELS: u64 = 16_000_000;
const FONT: &[u8] = include_bytes!("../../../../reader/assets/fonts/Inter-SemiBold.ttf");
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Error {
    pub class: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}
impl Error {
    pub fn new(class: &str, message: &str) -> Self {
        Self {
            class: class.into(),
            message: message.into(),
            line: None,
            column: None,
        }
    }
    pub(crate) fn geometry() -> Self {
        Self::new(
            "invalid-geometry",
            "SVG geometry has malformed or unsupported numeric values.",
        )
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for Error {}
pub trait Control: Send + Sync {
    fn cancelled(&self) -> bool;
}
impl<F: Fn() -> bool + Send + Sync> Control for F {
    fn cancelled(&self) -> bool {
        self()
    }
}
fn checkpoint(control: &dyn Control) -> Result<()> {
    if control.cancelled() {
        Err(Error::new("cancelled", "SVG work was cancelled."))
    } else {
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Precision {
    Off,
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2")]
    Two,
    #[default]
    #[serde(rename = "3")]
    Three,
    #[serde(rename = "5")]
    Five,
}
impl Precision {
    pub fn digits(self) -> Option<u8> {
        match self {
            Self::Off => None,
            Self::One => Some(1),
            Self::Two => Some(2),
            Self::Three => Some(3),
            Self::Five => Some(5),
        }
    }
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum PreviewBackground {
    #[default]
    Transparent,
    Light,
    Dark,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Options {
    pub remove_comments: bool,
    pub remove_metadata: bool,
    pub remove_title_desc: bool,
    pub remove_editor_data: bool,
    pub remove_empty_groups: bool,
    pub collapse_whitespace: bool,
    pub remove_dimensions: bool,
    pub precision: Precision,
    pub scale: u8,
    pub custom_width: Option<u32>,
    pub preview_background: PreviewBackground,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            remove_comments: true,
            remove_metadata: true,
            remove_title_desc: false,
            remove_editor_data: true,
            remove_empty_groups: true,
            collapse_whitespace: true,
            remove_dimensions: false,
            precision: Precision::Three,
            scale: 2,
            custom_width: None,
            preview_background: PreviewBackground::Transparent,
        }
    }
}
impl Options {
    pub fn parse(value: &serde_json::Value) -> Result<Self> {
        if let Some(width) = value.get("customWidth").filter(|v| !v.is_null()) {
            if !width
                .as_u64()
                .is_some_and(|n| n > 0 && n <= u64::from(MAX_EDGE))
            {
                return Err(Error::new(
                    "invalid-dimensions",
                    "Custom width must be an integer from 1 to 16,384.",
                ));
            }
        }
        let options: Self = serde_json::from_value(value.clone()).map_err(|_| {
            Error::new(
                "invalid-options",
                "An SVG option is unknown or has an invalid value.",
            )
        })?;
        options.validate()?;
        Ok(options)
    }
    pub fn validate(&self) -> Result<()> {
        if !matches!(self.scale, 1 | 2 | 3 | 4 | 8) {
            return Err(Error::new(
                "invalid-options",
                "PNG scale must be 1, 2, 3, 4 or 8.",
            ));
        }
        if self.custom_width.is_some_and(|w| w == 0 || w > MAX_EDGE) {
            return Err(Error::new(
                "invalid-dimensions",
                "Custom width must be an integer from 1 to 16,384.",
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub source_bytes: usize,
    pub optimized_bytes: usize,
    pub original_elements: usize,
    pub optimized_elements: usize,
    pub element_counts: BTreeMap<String, usize>,
    pub path_operations: usize,
    pub embedded_image_bytes: usize,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dimensions {
    pub intrinsic_width: f64,
    pub intrinsic_height: f64,
    pub png_width: u32,
    pub png_height: u32,
}
#[derive(Debug, Clone)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
pub struct Prepared {
    pub optimized_svg: String,
    pub inspection: Inspection,
    pub diagnostics: Vec<String>,
    pub dimensions: Dimensions,
    pub options: Options,
    tree: resvg::usvg::Tree,
}
pub fn initial_view(route: &str) -> Result<&'static str> {
    if !ROUTES.contains(&route) {
        return Err(Error::new("unknown-tool", "Unknown SVG workbench."));
    }
    Ok(if route == "svg-optimizer" {
        "Code"
    } else {
        "Preview"
    })
}
fn size(w: f64, h: f64) -> Result<(u32, u32)> {
    if !w.is_finite()
        || !h.is_finite()
        || w <= 0.
        || h <= 0.
        || w.round() > f64::from(MAX_EDGE)
        || h.round() > f64::from(MAX_EDGE)
    {
        return Err(Error::new(
            "invalid-dimensions",
            "PNG edges must fit within 16,384 pixels.",
        ));
    }
    let width = (w.round() as u32).max(1);
    let height = (h.round() as u32).max(1);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(Error::new(
            "pixel-limit",
            "PNG output exceeds 16 million pixels. Reduce scale or custom width.",
        ));
    }
    Ok((width, height))
}
pub fn prepare(
    route: &str,
    source: &str,
    options: &Options,
    control: &dyn Control,
) -> Result<Prepared> {
    initial_view(route)?;
    options.validate()?;
    checkpoint(control)?;
    let mut clean = xml::sanitize(source, options, control)?;
    let (width, height) = if let Some(w) = options.custom_width {
        size(f64::from(w), f64::from(w) * clean.height / clean.width)?
    } else {
        size(
            clean.width * f64::from(options.scale),
            clean.height * f64::from(options.scale),
        )?
    };
    // Fix the raster viewport explicitly; optimized SVG retains its own responsive source semantics.
    let doc = roxmltree::Document::parse(&clean.text)
        .map_err(|_| Error::new("invalid-xml", "Could not parse sanitized SVG."))?;
    let root = doc.root_element();
    let mut replacements: Vec<_> = root
        .attributes()
        .filter(|a| a.namespace().is_none() && matches!(a.name(), "width" | "height"))
        .map(|a| (a.range(), String::new()))
        .collect();
    let open_end = clean.text[root.range().start + 1..]
        .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .map(|i| root.range().start + 1 + i)
        .ok_or_else(|| Error::new("invalid-xml", "Missing SVG root name."))?;
    replacements.push((
        open_end..open_end,
        format!(" width=\"{}\" height=\"{}\"", clean.width, clean.height),
    ));
    replacements.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    let mut scene = clean.text.clone();
    for (range, value) in replacements {
        scene.replace_range(range, &value);
    }
    let mut opts = resvg::usvg::Options::default();
    opts.dpi = 96.;
    opts.font_family = "Inter".into();
    opts.fontdb_mut().load_font_data(FONT.to_vec());
    opts.fontdb_mut().set_sans_serif_family("Inter");
    opts.fontdb_mut().set_serif_family("Inter");
    opts.fontdb_mut().set_monospace_family("Inter");
    opts.image_href_resolver = resvg::usvg::ImageHrefResolver {
        resolve_string: Box::new(|_, _| None),
        resolve_data: Box::new(|mime, data, _| match mime {
            "image/png" => Some(resvg::usvg::ImageKind::PNG(data)),
            "image/jpeg" | "image/jpg" => Some(resvg::usvg::ImageKind::JPEG(data)),
            "image/webp" => Some(resvg::usvg::ImageKind::WEBP(data)),
            _ => None,
        }),
    };
    if doc.descendants().any(|n| n.has_tag_name((SVG_NS, "text"))) {
        let face = ttf_parser::Face::parse(FONT, 0)
            .map_err(|_| Error::new("font", "Bundled font could not be read."))?;
        if doc
            .descendants()
            .filter(|n| n.is_text() && n.ancestors().any(|a| a.has_tag_name((SVG_NS, "text"))))
            .filter_map(|n| n.text())
            .flat_map(str::chars)
            .any(|c| !c.is_control() && !c.is_whitespace() && face.glyph_index(c).is_none())
        {
            clean.diagnostics.push("Some text contains glyphs missing from bundled Inter; SVG text is retained, but the raster may show missing glyphs.".into());
        }
    }
    checkpoint(control)?;
    let tree = resvg::usvg::Tree::from_str(&scene, &opts).map_err(|_| {
        Error::new(
            "render",
            "The sanitized SVG could not be prepared by the local renderer.",
        )
    })?;
    checkpoint(control)?;
    clean.diagnostics.push("PNG uses the same sanitized SVG scene. Preview background choices do not change exported transparency.".into());
    Ok(Prepared {
        optimized_svg: clean.text,
        inspection: clean.inspection,
        diagnostics: clean.diagnostics,
        dimensions: Dimensions {
            intrinsic_width: clean.width,
            intrinsic_height: clean.height,
            png_width: width,
            png_height: height,
        },
        options: options.clone(),
        tree,
    })
}
impl Prepared {
    pub fn preview(&self, max_edge: u32, control: &dyn Control) -> Result<Raster> {
        if max_edge == 0 || max_edge > 1024 {
            return Err(Error::new(
                "preview-limit",
                "Preview edge must be 1 to 1,024 pixels.",
            ));
        }
        let ratio = (f64::from(max_edge)
            / self
                .dimensions
                .intrinsic_width
                .max(self.dimensions.intrinsic_height))
        .min(1.);
        let (w, h) = size(
            self.dimensions.intrinsic_width * ratio,
            self.dimensions.intrinsic_height * ratio,
        )?;
        self.raster(w, h, control)
    }
    pub fn full_raster(&self, control: &dyn Control) -> Result<Raster> {
        self.raster(
            self.dimensions.png_width,
            self.dimensions.png_height,
            control,
        )
    }
    fn raster(&self, width: u32, height: u32, control: &dyn Control) -> Result<Raster> {
        checkpoint(control)?;
        resources::validate(&self.tree, width, height)?;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or_else(|| {
            Error::new("allocation", "Could not allocate the bounded SVG raster.")
        })?;
        let transform = resvg::tiny_skia::Transform::from_scale(
            width as f32 / self.tree.size().width(),
            height as f32 / self.tree.size().height(),
        );
        // Renderer is synchronous. Cancellation discards its output; the host must isolate hostile work.
        resvg::render(&self.tree, transform, &mut pixmap.as_mut());
        checkpoint(control)?;
        let mut rgba = pixmap.take();
        for row in rgba.chunks_mut(width as usize * 4) {
            checkpoint(control)?;
            for p in row.chunks_exact_mut(4) {
                let a = u32::from(p[3]);
                if a == 0 {
                    p[..3].fill(0);
                } else if a < 255 {
                    for c in &mut p[..3] {
                        *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                    }
                }
            }
        }
        Ok(Raster {
            width,
            height,
            rgba,
        })
    }
    pub fn encode_png(&self, writer: &mut dyn Write, control: &dyn Control) -> Result<()> {
        let raster = self.full_raster(control)?;
        let mut sink = BoundedWriter {
            writer,
            control,
            written: 0,
        };
        image::codecs::png::PngEncoder::new(&mut sink)
            .write_image(
                &raster.rgba,
                raster.width,
                raster.height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|_| {
                if control.cancelled() {
                    Error::new("cancelled", "PNG export was cancelled.")
                } else {
                    Error::new("write", "Could not encode or write the bounded PNG output.")
                }
            })?;
        checkpoint(control)
    }
    pub fn filename(&self, original: &str, png: bool) -> String {
        let leaf = original.rsplit(['/', '\\']).next().unwrap_or("image");
        let stem = if leaf.to_ascii_lowercase().ends_with(".svg") {
            &leaf[..leaf.len() - 4]
        } else {
            leaf
        };
        let stem: String = stem.chars().filter(|c| !c.is_control()).take(120).collect();
        let stem = if stem.trim().is_empty() {
            "image"
        } else {
            stem.trim()
        };
        if png {
            format!(
                "{stem}@{}x.png",
                self.dimensions.png_width as f64 / self.dimensions.intrinsic_width
            )
        } else {
            format!("{stem}.min.svg")
        }
    }
}
struct BoundedWriter<'a> {
    writer: &'a mut dyn Write,
    control: &'a dyn Control,
    written: usize,
}
impl Write for BoundedWriter<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.control.cancelled() {
            return Err(io::Error::new(io::ErrorKind::Other, "cancelled"));
        }
        if self.written.saturating_add(data.len()) > 80 * 1024 * 1024 {
            return Err(io::Error::other("PNG output limit"));
        }
        let n = self.writer.write(data)?;
        self.written += n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}
#[cfg(test)]
mod tests;
