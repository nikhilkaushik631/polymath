//! Original local asset generation core. No ambient I/O or system-font lookup.
pub mod model;
mod scene;
#[cfg(feature = "native-webp")]
pub mod webp_bridge;
use image::ImageEncoder;
pub use model::*;
use std::io::Write;
const FONT: &[u8] = include_bytes!("../../../../reader/assets/fonts/Inter-SemiBold.ttf");
const STRIP_ROWS: u32 = 64;
#[derive(Debug)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
pub struct Prepared {
    pub width: u32,
    pub height: u32,
    pub css: Option<String>,
    pub svg: Option<String>,
    pub notes: Vec<String>,
    request: Request,
    tree: Option<resvg::usvg::Tree>,
    straight_background: Option<[u8; 4]>,
}
pub fn prepare(request: &Request, control: &dyn Control) -> Result<Prepared, Error> {
    checkpoint(control)?;
    request.validate()?;
    let (w, h) = request.dimensions();
    let mut notes = Vec::new();
    let (source, css) = match request {
        Request::CssNoise(o) => {
            let (svg, css) = scene::css_noise(o)?;
            (Some(svg), Some(css))
        }
        Request::Background(o) => {
            let svg = scene::background(o)?;
            let css = if o.mode.css() {
                svg.as_ref().map(|s|format!("background-image: url(\"{}\");\nbackground-size: 100% 100%;\nbackground-repeat: no-repeat;",scene::data_uri(s)))
            } else {
                None
            };
            if matches!(o.mode, BackgroundMode::Checker | BackgroundMode::Triangles) {
                notes.push("Weight is retained but has no effect for this style.".into());
            }
            if o.mode == BackgroundMode::Mesh {
                notes.push("Mesh uses seven seeded soft radial ellipses; this is an original renderer, not a reference pixel match.".into());
            }
            if matches!(o.mode, BackgroundMode::Noise | BackgroundMode::Triangles) {
                notes.push("A deterministic Polymath seed defines this texture; other generators may produce different pixels.".into());
            }
            (svg, css)
        }
        Request::Placeholder(o) => {
            let face = ttf_parser::Face::parse(FONT, 0)
                .map_err(|_| Error::render("The bundled font could not be read."))?;
            let (svg, n) = scene::placeholder(o, &face)?;
            notes.extend(n);
            (Some(svg), None)
        }
    };
    checkpoint(control)?;
    let mut tree = source.as_ref().map(|svg| parse_tree(svg)).transpose()?;
    let svg = if matches!(request, Request::Placeholder(_)) {
        tree.as_ref()
            .map(|t| t.to_string(&resvg::usvg::WriteOptions::default()))
    } else {
        None
    };
    // Keep the exact original background in straight-alpha form. Only foreground
    // coverage passes through the premultiplied vector renderer; untouched pixels
    // retain all source RGBA bytes, including RGB under zero alpha.
    let straight_background = if let Request::Placeholder(options) = request {
        let face = ttf_parser::Face::parse(FONT, 0)
            .map_err(|_| Error::render("The bundled font could not be read."))?;
        let (foreground, _) = scene::placeholder_layer(options, &face, false)?;
        tree = Some(parse_tree(&foreground)?);
        Some(resolve_color(&options.background)?)
    } else {
        None
    };
    if css.as_ref().is_some_and(|s| s.len() > MAX_INLINE_BYTES)
        || svg.as_ref().is_some_and(|s| s.len() > MAX_INLINE_BYTES)
    {
        return Err(Error::render(
            "The generated vector text exceeds the 4 MiB output budget. Shorten the text.",
        ));
    }
    if matches!(request, Request::Placeholder(_) | Request::Background(_)) {
        notes.push("JPEG composites transparent pixels onto black. PNG, SVG and WebP retain supported alpha.".into());
    }
    checkpoint(control)?;
    Ok(Prepared {
        width: w,
        height: h,
        css,
        svg,
        notes,
        request: request.clone(),
        tree,
        straight_background,
    })
}
fn parse_tree(svg: &str) -> Result<resvg::usvg::Tree, Error> {
    let mut opts = resvg::usvg::Options::default();
    opts.font_family = "Inter".into();
    opts.fontdb_mut().load_font_data(FONT.to_vec());
    opts.fontdb_mut().set_sans_serif_family("Inter");
    opts.image_href_resolver = resvg::usvg::ImageHrefResolver {
        resolve_data: Box::new(|_, _, _| None),
        resolve_string: Box::new(|_, _| None),
    };
    resvg::usvg::Tree::from_str(svg, &opts)
        .map_err(|_| Error::render("Could not prepare generated image geometry."))
}
impl Prepared {
    pub fn copy_svg(&self) -> Result<&str, Error> {
        self.svg
            .as_deref()
            .ok_or_else(|| Error::invalid("format", "This tool does not expose SVG export."))
    }
    pub fn copy_data_uri(&self) -> Result<String, Error> {
        let uri = scene::data_uri(self.copy_svg()?);
        if uri.len() > MAX_INLINE_BYTES {
            return Err(Error::render(
                "SVG data URI exceeds the 4 MiB copy budget. Save SVG instead.",
            ));
        }
        Ok(uri)
    }
    pub fn filename(&self, format: Format) -> String {
        format!(
            "{}-{}x{}.{}",
            if matches!(self.request, Request::Placeholder(_)) {
                "placeholder"
            } else {
                "background"
            },
            self.width,
            self.height,
            format.extension()
        )
    }
    pub fn preview(&self, max_edge: u32, c: &dyn Control) -> Result<Raster, Error> {
        if !(1..=MAX_PREVIEW_EDGE).contains(&max_edge) {
            return Err(Error::invalid(
                "preview",
                "Preview edge must be 1–1024 pixels.",
            ));
        }
        let ratio = (f64::from(max_edge) / f64::from(self.width.max(self.height))).min(1.);
        let w = (f64::from(self.width) * ratio).round().max(1.) as u32;
        let h = (f64::from(self.height) * ratio).round().max(1.) as u32;
        self.raster(w, h, c)
    }
    pub fn full_raster(&self, c: &dyn Control) -> Result<Raster, Error> {
        self.raster(self.width, self.height, c)
    }
    fn raster(&self, width: u32, height: u32, c: &dyn Control) -> Result<Raster, Error> {
        checkpoint(c)?;
        if (self.width, self.height) != self.request.dimensions()
            || width == 0
            || height == 0
            || width > MAX_EDGE
            || height > MAX_EDGE
            || u64::from(width) * u64::from(height) > MAX_PIXELS
        {
            return Err(Error::invalid(
                "dimensions",
                "Prepared image dimensions are invalid.",
            ));
        }
        let count = usize::try_from(u64::from(width) * u64::from(height) * 4)
            .map_err(|_| Error::render("Image allocation exceeds this platform."))?;
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(count).map_err(|_| {
            Error::render("Not enough memory for this image. Choose smaller dimensions.")
        })?;
        rgba.resize(count, 0);
        if let Request::Background(o) = &self.request {
            if matches!(
                o.mode,
                BackgroundMode::Noise | BackgroundMode::Triangles | BackgroundMode::Solid
            ) {
                let colors = o
                    .colors
                    .iter()
                    .map(|s| resolve_color(s))
                    .collect::<Result<Vec<_>, _>>()?;
                for y in 0..height {
                    checkpoint(c)?;
                    let sy = ((u64::from(y) * u64::from(o.height)) / u64::from(height)) as u32;
                    for x in 0..width {
                        let sx = ((u64::from(x) * u64::from(o.width)) / u64::from(width)) as u32;
                        let pixel = match o.mode {
                            BackgroundMode::Noise => {
                                let index = u64::from(sy) * u64::from(o.width) + u64::from(sx);
                                let offset = (scene::unit(o.seed, index) * 2. - 1.)
                                    * (255. * f64::from(o.weight) / 100.);
                                let mut p = colors[0];
                                for channel in &mut p[..3] {
                                    *channel =
                                        (f64::from(*channel) + offset).round().clamp(0., 255.)
                                            as u8;
                                }
                                p
                            }
                            BackgroundMode::Triangles => {
                                let s = u32::from(o.scale);
                                let cx = sx / s;
                                let cy = sy / s;
                                let cell =
                                    u64::from(cy) * u64::from(o.width.div_ceil(s)) + u64::from(cx);
                                let tri = u64::from((sx % s) + (sy % s) + 1 >= s);
                                let index =
                                    scene::mix(o.seed ^ (cell * 2 + tri)) % (colors.len() as u64);
                                colors[index as usize]
                            }
                            _ => colors[0],
                        };
                        let i = (y as usize * width as usize + x as usize) * 4;
                        rgba[i..i + 4].copy_from_slice(&pixel);
                    }
                    c.progress(u64::from(y + 1), u64::from(height));
                }
                checkpoint(c)?;
                return Ok(Raster {
                    width,
                    height,
                    rgba,
                });
            }
        }
        let tree = self
            .tree
            .as_ref()
            .ok_or_else(|| Error::render("The prepared scene is missing."))?;
        if matches!(&self.request, Request::Background(o) if matches!(o.mode, BackgroundMode::Stripes | BackgroundMode::Diagonal))
        {
            // Raster clipping of a long diagonal at strip boundaries changes fixed-point
            // edge coverage. Render each bounded polygon into one owned RGBA canvas,
            // checking cancellation between polygons; no second full-size allocation.
            let mut canvas = resvg::tiny_skia::PixmapMut::from_bytes(&mut rgba, width, height)
                .ok_or_else(|| Error::render("Could not borrow the image canvas."))?;
            let scale = resvg::tiny_skia::Transform::from_scale(
                width as f32 / self.width as f32,
                height as f32 / self.height as f32,
            );
            let nodes = tree.root().children();
            for (index, node) in nodes.iter().enumerate() {
                checkpoint(c)?;
                if let Some(bounds) = node.abs_layer_bounding_box() {
                    resvg::render_node(
                        node,
                        scale.pre_translate(bounds.x(), bounds.y()),
                        &mut canvas,
                    );
                }
                c.progress((index + 1) as u64, nodes.len() as u64);
            }
            for row in rgba.chunks_exact_mut(width as usize * 4) {
                checkpoint(c)?;
                for pixel in row.chunks_exact_mut(4) {
                    let a = u32::from(pixel[3]);
                    if a > 0 {
                        for channel in &mut pixel[..3] {
                            *channel = ((u32::from(*channel) * 255 + a / 2) / a).min(255) as u8;
                        }
                    }
                }
            }
            checkpoint(c)?;
            return Ok(Raster {
                width,
                height,
                rgba,
            });
        }
        // Grain is a fixed 240px tile: render its bounded filter once to avoid seams.
        let strip = if matches!(self.request, Request::CssNoise(_)) {
            height
        } else {
            STRIP_ROWS
        };
        for y in (0..height).step_by(strip as usize) {
            checkpoint(c)?;
            let rows = strip.min(height - y);
            let mut pix = resvg::tiny_skia::Pixmap::new(width, rows)
                .ok_or_else(|| Error::render("Could not allocate a bounded render strip."))?;
            resvg::render(
                tree,
                resvg::tiny_skia::Transform::from_row(
                    width as f32 / self.width as f32,
                    0.,
                    0.,
                    height as f32 / self.height as f32,
                    0.,
                    -(y as f32),
                ),
                &mut pix.as_mut(),
            );
            let start = y as usize * width as usize * 4;
            for (src, dst) in pix
                .data()
                .chunks_exact(4)
                .zip(rgba[start..start + rows as usize * width as usize * 4].chunks_exact_mut(4))
            {
                if let Some(background) = self.straight_background {
                    dst.copy_from_slice(&compose_straight_background(
                        background,
                        [src[0], src[1], src[2], src[3]],
                    ));
                    continue;
                }
                let a = u32::from(src[3]);
                dst[3] = src[3];
                if a > 0 {
                    for i in 0..3 {
                        dst[i] = ((u32::from(src[i]) * 255 + a / 2) / a).min(255) as u8;
                    }
                }
            }
            c.progress(u64::from(y + rows), u64::from(height));
        }
        checkpoint(c)?;
        Ok(Raster {
            width,
            height,
            rgba,
        })
    }
    /// The caller writes to an owned private stage, discarding it on any error/cancellation.
    /// WebP uses the host's existing quality-90 encoder; no silently substituted format.
    pub fn encode(
        &self,
        format: Format,
        c: &dyn Control,
        writer: &mut dyn Write,
        webp: Option<&dyn WebpEncoder>,
    ) -> Result<(), Error> {
        checkpoint(c)?;
        match &self.request {
            Request::CssNoise(_) => {
                return Err(Error::invalid(
                    "format",
                    "CSS noise exposes Copy CSS, not image downloads.",
                ));
            }
            Request::Background(_) if !matches!(format, Format::Png | Format::Jpg) => {
                return Err(Error::invalid(
                    "format",
                    "Background downloads support PNG and JPG.",
                ));
            }
            _ => {}
        }
        let mut sink = CheckedWriter {
            inner: writer,
            control: c,
            written: 0,
            limit: 300_000_000,
        };
        if format == Format::Svg {
            sink.write_all(self.copy_svg()?.as_bytes())
                .map_err(|_| export_error(c, "Could not write SVG."))?;
            return checkpoint(c);
        }
        let raster = self.full_raster(c)?;
        checkpoint(c)?;
        match format {
            Format::Png => image::codecs::png::PngEncoder::new(&mut sink)
                .write_image(
                    &raster.rgba,
                    raster.width,
                    raster.height,
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|_| export_error(c, "Could not encode PNG."))?,
            Format::Jpg => {
                let count = raster.rgba.len() / 4 * 3;
                let mut rgb = Vec::new();
                rgb.try_reserve_exact(count)
                    .map_err(|_| Error::render("Not enough memory to composite JPEG."))?;
                for (i, p) in raster.rgba.chunks_exact(4).enumerate() {
                    if i % (self.width as usize) == 0 {
                        checkpoint(c)?
                    }
                    for ch in &p[..3] {
                        rgb.push(((u16::from(*ch) * u16::from(p[3]) + 127) / 255) as u8)
                    }
                }
                let quality = if matches!(self.request, Request::Background(_)) {
                    92
                } else {
                    90
                };
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut sink, quality)
                    .encode(
                        &rgb,
                        raster.width,
                        raster.height,
                        image::ExtendedColorType::Rgb8,
                    )
                    .map_err(|_| export_error(c, "Could not encode JPEG."))?;
            }
            Format::WebP => webp
                .ok_or_else(|| Error::render("The quality-90 WebP host encoder is not connected."))?
                .encode(raster, 90, &mut sink, c)?,
            Format::Svg => {}
        }
        checkpoint(c)?;
        Ok(())
    }
}
fn export_error(control: &dyn Control, message: &str) -> Error {
    match checkpoint(control) {
        Err(error) => error,
        Ok(()) => Error::render(message),
    }
}
/// Source-over composition preserving straight background bytes when coverage is zero.
/// Foreground channels are the vector renderer's premultiplied 8-bit appearance.
fn compose_straight_background(background: [u8; 4], foreground: [u8; 4]) -> [u8; 4] {
    let alpha = u32::from(foreground[3]);
    if alpha == 0 {
        return background;
    }
    let bg_alpha = u32::from(background[3]);
    let denominator = alpha * 255 + bg_alpha * (255 - alpha);
    let mut output = [0u8; 4];
    output[3] = ((denominator + 127) / 255) as u8;
    for channel in 0..3 {
        let numerator = u32::from(foreground[channel]) * 255 * 255
            + u32::from(background[channel]) * bg_alpha * (255 - alpha);
        output[channel] = ((numerator + denominator / 2) / denominator).min(255) as u8;
    }
    output
}
pub trait WebpEncoder {
    fn encode(
        &self,
        raster: Raster,
        quality: u8,
        writer: &mut dyn Write,
        control: &dyn Control,
    ) -> Result<(), Error>;
}
struct CheckedWriter<'a> {
    inner: &'a mut dyn Write,
    control: &'a dyn Control,
    written: u64,
    limit: u64,
}
impl Write for CheckedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.control.cancelled() {
            return Err(std::io::Error::other("Asset export cancelled"));
        }
        let next = self
            .written
            .checked_add(bytes.len() as u64)
            .filter(|n| *n <= self.limit)
            .ok_or_else(|| std::io::Error::other("Encoded asset exceeds output budget"))?;
        self.inner.write_all(bytes)?;
        self.written = next;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
#[cfg(test)]
mod tests;
