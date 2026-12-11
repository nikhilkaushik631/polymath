//! Bounded, one-file-at-a-time image tools. Sources are never edited.
//! Outputs are static 8-bit sRGB; EXIF orientation is baked into pixels and source
//! EXIF/XMP/ICC are omitted. PNG/WebP retain alpha; JPEG composites explicitly.
use lightcraft_codecs::{self as codecs, DecodeOptions, EncodeImage, EncodeMeta, Format};
use lightcraft_raster::Rgba8;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

#[path = "image_tools_core/effects.rs"]
mod effects;
#[path = "image_tools_core/spatial.rs"]
mod spatial;
#[path = "image_tools_core/tonal.rs"]
mod tonal;
#[path = "image_tools_core/watermark.rs"]
mod watermark;

pub const MAX_INPUT_BYTES: u64 = 32 * 1024 * 1024;
pub const MAX_PIXELS: u64 = 16_000_000;
pub const MAX_BATCH_INPUTS: usize = 64;
pub const MAX_EDGE: u32 = 16_384;
const MAX_OUTPUT_BYTES: usize = 128 * 1024 * 1024;
const MAX_METADATA_BYTES: usize = 1024 * 1024;
const PREVIEW_EDGE: u32 = 320;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    Png,
    Jpeg,
    WebP,
    Avif,
}
impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Avif => "avif",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeMode {
    Fit,
    Exact,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResizeSpec {
    pub width: u32,
    pub height: u32,
    pub mode: ResizeMode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    Clockwise90,
    HalfTurn,
    Clockwise270,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flip {
    Horizontal,
    Vertical,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatermarkPosition {
    TopLeft,
    TopRight,
    Center,
    BottomLeft,
    BottomRight,
}
#[derive(Clone, Debug)]
pub struct Watermark {
    pub text: String,
    pub font_size: u32,
    pub color: [u8; 4],
    pub position: WatermarkPosition,
    pub margin: u32,
}
#[derive(Clone, Debug)]
pub enum Operation {
    Convert,
    ResizePercent {
        percent: f64,
    },
    RotateAngle {
        degrees: f64,
    },
    Resize {
        width: u32,
        height: u32,
        mode: ResizeMode,
    },
    Crop {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    CropRatio {
        numerator: u32,
        denominator: u32,
    },
    Rotate(Rotation),
    Flip(Flip),
    Watermark(Watermark),
    /// Encoded-sRGB weighted luma: (2126R + 7152G + 722B + 5000) / 10000.
    Grayscale,
    /// Each RGB channel becomes 255 - channel; alpha is unchanged.
    Invert,
    /// White where the rounded weighted luma is at least the cutoff, else black.
    Threshold {
        cutoff: u8,
    },
    /// Nearest of 2–256 evenly spaced values per RGB channel, endpoints included.
    Posterize {
        levels: u16,
    },
    /// Invert only RGB channels at least the cutoff; zero inverts every channel.
    Solarize {
        cutoff: u8,
    },
    /// Separable Gaussian, radius 1–40, sigma=max(radius/3, 0.5), clamped edges.
    Blur {
        radius: u8,
    },
    /// Sobel magnitude / 4 on encoded-sRGB luma, preserving center alpha.
    EdgeDetection,
    /// Neutral-gray directional relief from a zero-sum 3×3 luma kernel.
    Emboss,
    /// Top-left anchored, alpha-weighted block averages, block size 2–80.
    Pixelate {
        block_size: u16,
    },
    /// Cross-shaped 3×3 sharpening, preserving center alpha.
    Sharpen,
    Sepia,
    Duotone {
        shadows: [u8; 3],
        highlights: [u8; 3],
    },
    Colorize {
        color: [u8; 3],
    },
    Gamma {
        hundredths: u16,
    },
    HueShift {
        degrees: i16,
    },
    Vignette {
        size: u8,
    },
    FilmGrain {
        amount: u8,
        seed: u32,
    },
    PencilSketch {
        line_strength: u8,
    },
    Halftone {
        dot_size: u8,
    },
    Inspect,
    RemoveMetadata,
}
#[derive(Clone, Debug)]
pub struct Options {
    pub operation: Operation,
    pub format: OutputFormat,
    pub jpeg_quality: u8,
    pub jpeg_background: [u8; 3],
    pub webp_lossless: bool,
    pub convert_resize: Option<ResizeSpec>,
    pub flip: Option<Flip>,
    /// 0–100 premultiplied blend for pixel effects; unrelated operations ignore it.
    pub effect_strength: u8,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            operation: Operation::Convert,
            format: OutputFormat::Png,
            jpeg_quality: 90,
            jpeg_background: [255; 3],
            webp_lossless: true,
            convert_resize: None,
            flip: None,
            effect_strength: 100,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Preview {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct Metadata {
    pub source_width: u32,
    pub source_height: u32,
    pub oriented_width: u32,
    pub oriented_height: u32,
    pub format: String,
    pub bit_depth: u8,
    pub has_alpha: bool,
    pub orientation: u16,
    pub exif_bytes: usize,
    pub xmp_bytes: usize,
    pub icc_bytes: usize,
    pub file_bytes: u64,
    /// Actual camera, exposure, dates, GPS and descriptive metadata; remains local.
    pub details: serde_json::Value,
    pub aspect_ratio: String,
    pub megapixels: f64,
}
#[derive(Clone, Debug)]
pub struct Processed {
    pub output: Option<Vec<u8>>,
    pub format: Option<OutputFormat>,
    pub preview: Preview,
    pub metadata: Metadata,
    pub output_width: u32,
    pub output_height: u32,
    pub warnings: Vec<String>,
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("Image operation cancelled.".into())
    } else {
        Ok(())
    }
}
fn dimensions(width: u32, height: u32) -> Result<usize, String> {
    let pixels = u64::from(width) * u64::from(height);
    if width == 0 || height == 0 || width > MAX_EDGE || height > MAX_EDGE || pixels > MAX_PIXELS {
        return Err(format!(
            "Use dimensions from 1 to {MAX_EDGE} pixels, with at most 16 million pixels."
        ));
    }
    usize::try_from(pixels).map_err(|_| "Image dimensions exceed this device's capacity.".into())
}
fn allocate(width: u32, height: u32) -> Result<Rgba8, String> {
    let size = dimensions(width, height)?;
    let mut data = Vec::new();
    data.try_reserve_exact(size)
        .map_err(|_| "Not enough memory for this image.".to_owned())?;
    data.resize(size, [0; 4]);
    Ok(Rgba8 {
        width: width as usize,
        height: height as usize,
        data,
    })
}
fn read_source(path: &Path, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
    cancelled(cancel)?;
    if !fs::metadata(path)
        .map_err(|e| format!("Cannot inspect image: {e}"))?
        .is_file()
    {
        return Err("Choose a regular image file.".into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let mut file = options
        .open(path)
        .map_err(|e| format!("Cannot open image: {e}"))?;
    let metadata = file
        .metadata()
        .map_err(|e| format!("Cannot inspect image: {e}"))?;
    if !metadata.is_file() || metadata.len() > MAX_INPUT_BYTES {
        return Err("Choose a regular image file no larger than 32 MiB.".into());
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(metadata.len() as usize)
        .map_err(|_| "Not enough memory to read this image.".to_owned())?;
    let mut chunk = [0_u8; 64 * 1024];
    loop {
        cancelled(cancel)?;
        let n = file
            .read(&mut chunk)
            .map_err(|e| format!("Cannot read image: {e}"))?;
        if n == 0 {
            break;
        }
        if bytes.len() + n > MAX_INPUT_BYTES as usize {
            return Err("Image grew beyond the 32 MiB input limit.".into());
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
    Ok(bytes)
}

/// Validate, decode and process exactly one image. No paths are written here.
pub fn process_file(
    path: &Path,
    options: &Options,
    cancel: &AtomicBool,
) -> Result<Processed, String> {
    let bytes = read_source(path, cancel)?;
    process_bytes(&bytes, options, cancel)
}
/// Both previews derive from one bounded file read, even if another application
/// changes the source path while the preview job is running. Decoding is serial.
pub fn process_file_preview_pair(
    path: &Path,
    options: &Options,
    cancel: &AtomicBool,
) -> Result<(Preview, Processed), String> {
    let bytes = read_source(path, cancel)?;
    let original = process_bytes(
        &bytes,
        &Options {
            operation: Operation::Inspect,
            ..Default::default()
        },
        cancel,
    )?;
    let processed = process_bytes(&bytes, options, cancel)?;
    Ok((original.preview, processed))
}

fn process_bytes(
    bytes: &[u8],
    options: &Options,
    cancel: &AtomicBool,
) -> Result<Processed, String> {
    cancelled(cancel)?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err("Image exceeds the 32 MiB input limit.".into());
    }
    if !(1..=100).contains(&options.jpeg_quality) {
        return Err("JPEG quality must be between 1 and 100.".into());
    }
    if let Some(resize) = options.convert_resize {
        dimensions(resize.width, resize.height)?;
    }
    // Validate effect parameters before any decoder work or pixel mutation.
    effects::validate(&options.operation)?;
    effects::validate_strength(options.effect_strength)?;
    // Validate requested allocation bounds before decoding the input.
    match &options.operation {
        Operation::Resize { width, height, .. } | Operation::Crop { width, height, .. } => {
            dimensions(*width, *height)?;
        }
        Operation::CropRatio {
            numerator,
            denominator,
        } if *numerator == 0
            || *denominator == 0
            || *numerator > 10_000
            || *denominator > 10_000 =>
        {
            return Err("Crop ratio parts must be between 1 and 10000.".into());
        }
        Operation::Watermark(mark) => watermark::validate(mark)?,
        Operation::ResizePercent { percent }
            if !percent.is_finite() || !(0.1..=1000.0).contains(percent) =>
        {
            return Err("Resize percentage must be between 0.1 and 1000.".into());
        }
        Operation::RotateAngle { degrees }
            if !degrees.is_finite() || !(-180.0..=180.0).contains(degrees) =>
        {
            return Err("Straighten angle must be between -180 and 180 degrees clockwise.".into());
        }
        _ => {}
    }
    let format =
        codecs::sniff(bytes).ok_or("Unrecognized image. Choose PNG, JPEG, WebP, BMP or AVIF.")?;
    let name = match format {
        Format::Png => "PNG",
        Format::Jpeg => "JPEG",
        Format::WebP => "WebP",
        Format::Bmp => "BMP",
        Format::Avif => "AVIF",
        _ => return Err("This tool accepts static PNG, JPEG, WebP, BMP and AVIF files.".into()),
    };
    reject_animation(bytes, format)?;
    let decode_options = DecodeOptions {
        max_size: None,
        max_pixels: if format == Format::Avif {
            4_000_000
        } else {
            MAX_PIXELS
        },
    };
    let decoded = if format == Format::Avif {
        codecs::decode_avif_bounded(bytes, decode_options, 512 * 1024 * 1024)
    } else {
        codecs::decode(bytes, decode_options)
    }
    .map_err(|e| format!("Cannot decode image: {e}"))?;
    dimensions(decoded.width, decoded.height)?;
    dimensions(decoded.source_width, decoded.source_height)?;
    cancelled(cancel)?;
    let exif_bytes = decoded.exif.as_ref().map_or(0, Vec::len);
    let xmp_bytes = decoded.xmp.as_ref().map_or(0, String::len);
    let icc_bytes = decoded.icc.as_ref().map_or(0, Vec::len);
    if [exif_bytes, xmp_bytes, icc_bytes]
        .into_iter()
        .any(|n| n > MAX_METADATA_BYTES)
    {
        return Err("An embedded metadata block exceeds the 1 MiB inspection limit.".into());
    }
    let embedded = lightcraft_meta::embedded(bytes);
    if embedded
        .iptc
        .as_ref()
        .is_some_and(|v| v.len() > MAX_METADATA_BYTES)
    {
        return Err("Embedded IPTC exceeds the 1 MiB metadata limit.".into());
    }
    if let Some(exif) = &embedded.exif {
        if exif.len() > MAX_METADATA_BYTES {
            return Err("Embedded EXIF exceeds 1 MiB.".into());
        }
        lightcraft_meta::try_read_exif(exif)
            .map_err(|e| format!("EXIF metadata is malformed or exceeds parser limits: {e}"))?;
    }
    if let Some(xmp) = &embedded.xmp {
        if xmp.len() > MAX_METADATA_BYTES {
            return Err("Embedded XMP exceeds 1 MiB.".into());
        }
        lightcraft_meta::parse_xmp(xmp).map_err(|e| format!("XMP metadata is malformed: {e}"))?;
    }
    drop(embedded);
    let details = serde_json::to_value(lightcraft_meta::extract(bytes))
        .map_err(|e| format!("Cannot inspect metadata: {e}"))?;
    if serde_json::to_vec(&details)
        .map_err(|e| e.to_string())?
        .len()
        > 256 * 1024
    {
        return Err("Image metadata report exceeds 256 KiB.".into());
    }
    let mut raster = decoded.to_srgb8();
    cancelled(cancel)?;
    let orientation = decoded.orientation;
    let mut metadata = Metadata {
        source_width: decoded.source_width,
        source_height: decoded.source_height,
        oriented_width: decoded.width,
        oriented_height: decoded.height,
        format: name.into(),
        bit_depth: decoded.bit_depth,
        has_alpha: decoded.has_alpha,
        orientation,
        exif_bytes,
        xmp_bytes,
        icc_bytes,
        file_bytes: bytes.len() as u64,
        details,
        aspect_ratio: String::new(),
        megapixels: 0.0,
    };
    drop(decoded);
    if !(1..=8).contains(&orientation) {
        return Err("Image contains an invalid EXIF orientation.".into());
    }
    if orientation != 1 {
        raster = orient(&raster, orientation, cancel)?;
    }
    metadata.oriented_width = raster.width as u32;
    metadata.oriented_height = raster.height as u32;
    let mut a = metadata.oriented_width;
    let mut b = metadata.oriented_height;
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    metadata.aspect_ratio = format!(
        "{}:{}",
        metadata.oriented_width / a,
        metadata.oriented_height / a
    );
    metadata.megapixels = (raster.width as f64 * raster.height as f64) / 1_000_000.0;
    match &options.operation {
        Operation::Resize {
            width,
            height,
            mode,
        } => {
            let (w, h) = if *mode == ResizeMode::Fit {
                fit(
                    raster.width as u32,
                    raster.height as u32,
                    *width,
                    *height,
                    true,
                )
            } else {
                (*width, *height)
            };
            raster = resize(&raster, w, h, cancel)?;
        }
        Operation::ResizePercent { percent } => {
            let w = (raster.width as f64 * percent / 100.0).round().max(1.0) as u32;
            let h = (raster.height as f64 * percent / 100.0).round().max(1.0) as u32;
            raster = resize(&raster, w, h, cancel)?;
        }
        Operation::RotateAngle { degrees } => raster = rotate_angle(&raster, *degrees, cancel)?,
        Operation::Crop {
            x,
            y,
            width,
            height,
        } => raster = crop(&raster, *x, *y, *width, *height, cancel)?,
        Operation::CropRatio {
            numerator,
            denominator,
        } => {
            let w = raster.width as u64;
            let h = raster.height as u64;
            let (cw, ch) = if w * u64::from(*denominator) > h * u64::from(*numerator) {
                (
                    (h * u64::from(*numerator) / u64::from(*denominator)).max(1),
                    h,
                )
            } else {
                (
                    w,
                    (w * u64::from(*denominator) / u64::from(*numerator)).max(1),
                )
            };
            raster = crop(
                &raster,
                ((w - cw) / 2) as u32,
                ((h - ch) / 2) as u32,
                cw as u32,
                ch as u32,
                cancel,
            )?;
        }
        Operation::Rotate(rotation) => {
            raster = orient(
                &raster,
                match rotation {
                    Rotation::Clockwise90 => 6,
                    Rotation::HalfTurn => 3,
                    Rotation::Clockwise270 => 8,
                },
                cancel,
            )?
        }
        Operation::Flip(flip) => {
            raster = orient(
                &raster,
                if *flip == Flip::Horizontal { 2 } else { 4 },
                cancel,
            )?
        }
        Operation::Watermark(mark) => watermark::draw(&mut raster, mark, cancel)?,
        Operation::Grayscale
        | Operation::Invert
        | Operation::Threshold { .. }
        | Operation::Posterize { .. }
        | Operation::Solarize { .. }
        | Operation::Blur { .. }
        | Operation::EdgeDetection
        | Operation::Emboss
        | Operation::Pixelate { .. }
        | Operation::Sharpen
        | Operation::Sepia
        | Operation::Duotone { .. }
        | Operation::Colorize { .. }
        | Operation::Gamma { .. }
        | Operation::HueShift { .. }
        | Operation::Vignette { .. }
        | Operation::FilmGrain { .. }
        | Operation::PencilSketch { .. }
        | Operation::Halftone { .. } => effects::apply_with_strength(
            &mut raster,
            &options.operation,
            options.effect_strength,
            cancel,
        )?,
        Operation::Convert | Operation::Inspect | Operation::RemoveMetadata => {}
    }
    if matches!(options.operation, Operation::Convert)
        && let Some(spec) = options.convert_resize
    {
        let (w, h) = if spec.mode == ResizeMode::Fit {
            fit(
                raster.width as u32,
                raster.height as u32,
                spec.width,
                spec.height,
                true,
            )
        } else {
            (spec.width, spec.height)
        };
        raster = resize(&raster, w, h, cancel)?;
    }
    if !matches!(options.operation, Operation::Inspect)
        && let Some(flip) = options.flip
    {
        raster = orient(
            &raster,
            if flip == Flip::Horizontal { 2 } else { 4 },
            cancel,
        )?;
    }
    cancelled(cancel)?;
    let inspection = matches!(options.operation, Operation::Inspect);
    let mut warnings = Vec::new();
    if !inspection {
        warnings.push("Export pixels are quantized to 8-bit sRGB, orientation is baked in, and source EXIF, XMP, ICC and other metadata are omitted. AVIF stores these quantized pixels in its 10-bit container. HDR/wide-gamut colors are clipped; this is not lossless metadata editing.".into());
        if options.format == OutputFormat::Jpeg {
            warnings.push("JPEG is lossy and cannot store transparency; transparent pixels use the chosen background.".into());
            for row in raster.data.chunks_mut(raster.width) {
                cancelled(cancel)?;
                for pixel in row {
                    let alpha = u32::from(pixel[3]);
                    for c in 0..3 {
                        pixel[c] = ((u32::from(pixel[c]) * alpha
                            + u32::from(options.jpeg_background[c]) * (255 - alpha)
                            + 127)
                            / 255) as u8;
                    }
                    pixel[3] = 255;
                }
            }
        }
    }
    let output = if inspection {
        None
    } else {
        if options.format == OutputFormat::Avif && raster.data.len() > 4_000_000 {
            return Err("AVIF export is limited to 4 million pixels on this device.".into());
        }
        let encoded = encode(&raster, options)?;
        if encoded.len() > MAX_OUTPUT_BYTES {
            return Err("Encoded image exceeds the 128 MiB output limit.".into());
        }
        Some(encoded)
    };
    // Preview the actual lossy output, not the pre-encode raster. Release its
    // large original pixels before decoding the encoded buffer, keeping stages serial.
    if !inspection
        && (options.format == OutputFormat::Jpeg
            || options.format == OutputFormat::Avif
            || (options.format == OutputFormat::WebP && !options.webp_lossless))
    {
        let bytes = output.as_deref().ok_or("Encoded output is missing.")?;
        let decode_options = DecodeOptions {
            max_size: None,
            max_pixels: if options.format == OutputFormat::Avif {
                4_000_000
            } else {
                MAX_PIXELS
            },
        };
        raster.data.clear();
        raster.data.shrink_to_fit();
        cancelled(cancel)?;
        let decoded = if options.format == OutputFormat::Avif {
            codecs::decode_avif_bounded(bytes, decode_options, 512 * 1024 * 1024)
        } else {
            codecs::decode(bytes, decode_options)
        }
        .map_err(|e| format!("Cannot verify encoded preview: {e}"))?;
        raster = decoded.to_srgb8();
    }
    let (pw, ph) = fit(
        raster.width as u32,
        raster.height as u32,
        PREVIEW_EDGE,
        PREVIEW_EDGE,
        false,
    );
    let preview_raster = resize(&raster, pw, ph, cancel)?;
    let preview = Preview {
        width: pw,
        height: ph,
        rgba: preview_raster
            .data
            .iter()
            .flat_map(|p| p.iter().copied())
            .collect(),
    };
    cancelled(cancel)?;
    Ok(Processed {
        output,
        format: (!inspection).then_some(options.format),
        preview,
        metadata,
        output_width: raster.width as u32,
        output_height: raster.height as u32,
        warnings,
    })
}
fn encode(raster: &Rgba8, options: &Options) -> Result<Vec<u8>, String> {
    let image = EncodeImage::rgba8(raster);
    let meta = EncodeMeta::default();
    match options.format {
        OutputFormat::Png => codecs::encode_png(&image, &meta),
        OutputFormat::WebP if options.webp_lossless => codecs::encode_webp_lossless(&image, &meta),
        OutputFormat::WebP => codecs::encode_webp_lossy(&image, options.jpeg_quality, &meta),
        OutputFormat::Avif => codecs::encode_avif(&image, options.jpeg_quality, 8, &meta),
        OutputFormat::Jpeg => codecs::encode_jpeg(
            &image,
            options.jpeg_quality,
            codecs::ChromaSubsampling::S444,
            &meta,
        ),
    }
    .map_err(|e| format!("Cannot encode image: {e}"))
}
fn fit(w: u32, h: u32, max_w: u32, max_h: u32, upscale: bool) -> (u32, u32) {
    if !upscale && w <= max_w && h <= max_h {
        return (w, h);
    }
    if u64::from(w) * u64::from(max_h) > u64::from(h) * u64::from(max_w) {
        (
            max_w,
            ((u64::from(h) * u64::from(max_w) / u64::from(w)).max(1)) as u32,
        )
    } else {
        (
            ((u64::from(w) * u64::from(max_h) / u64::from(h)).max(1)) as u32,
            max_h,
        )
    }
}
fn crop(src: &Rgba8, x: u32, y: u32, w: u32, h: u32, cancel: &AtomicBool) -> Result<Rgba8, String> {
    let right = x.checked_add(w).ok_or("Crop coordinates overflow.")?;
    let bottom = y.checked_add(h).ok_or("Crop coordinates overflow.")?;
    if right > src.width as u32 || bottom > src.height as u32 {
        return Err("Crop rectangle must fit inside the oriented image.".into());
    }
    let mut out = allocate(w, h)?;
    for row in 0..h as usize {
        cancelled(cancel)?;
        let start = (y as usize + row) * src.width + x as usize;
        out.data[row * w as usize..(row + 1) * w as usize]
            .copy_from_slice(&src.data[start..start + w as usize]);
    }
    Ok(out)
}
/// EXIF transform mapping from output coordinates to stored source coordinates.
fn orient(src: &Rgba8, orientation: u16, cancel: &AtomicBool) -> Result<Rgba8, String> {
    let swapped = orientation >= 5;
    let (w, h) = if swapped {
        (src.height, src.width)
    } else {
        (src.width, src.height)
    };
    let mut out = allocate(w as u32, h as u32)?;
    for y in 0..h {
        cancelled(cancel)?;
        for x in 0..w {
            let (sx, sy) = match orientation {
                1 => (x, y),
                2 => (src.width - 1 - x, y),
                3 => (src.width - 1 - x, src.height - 1 - y),
                4 => (x, src.height - 1 - y),
                5 => (y, x),
                6 => (y, src.height - 1 - x),
                7 => (src.width - 1 - y, src.height - 1 - x),
                8 => (src.width - 1 - y, x),
                _ => return Err("Invalid orientation.".into()),
            };
            out.data[y * w + x] = src.data[sy * src.width + sx];
        }
    }
    Ok(out)
}
/// Bilinear interpolation in premultiplied sRGB prevents transparent colors bleeding
/// into visible edges. Alpha is unassociated again for the exported raster.
fn resize(src: &Rgba8, w: u32, h: u32, cancel: &AtomicBool) -> Result<Rgba8, String> {
    if src.width == w as usize && src.height == h as usize {
        cancelled(cancel)?;
        return Ok(src.clone());
    }
    let mut out = allocate(w, h)?;
    for y in 0..h as usize {
        cancelled(cancel)?;
        let fy = (((y as f64 + 0.5) * src.height as f64 / h as f64) - 0.5)
            .clamp(0.0, (src.height - 1) as f64);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(src.height - 1);
        let ty = fy - y0 as f64;
        for x in 0..w as usize {
            let fx = (((x as f64 + 0.5) * src.width as f64 / w as f64) - 0.5)
                .clamp(0.0, (src.width - 1) as f64);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(src.width - 1);
            let tx = fx - x0 as f64;
            let samples = [
                (x0, y0, (1.0 - tx) * (1.0 - ty)),
                (x1, y0, tx * (1.0 - ty)),
                (x0, y1, (1.0 - tx) * ty),
                (x1, y1, tx * ty),
            ];
            let mut sum = [0.0; 4];
            for (sx, sy, weight) in samples {
                let p = src.data[sy * src.width + sx];
                let a = f64::from(p[3]) / 255.0;
                for c in 0..3 {
                    sum[c] += f64::from(p[c]) * a * weight;
                }
                sum[3] += a * weight;
            }
            let mut p = [0; 4];
            if sum[3] > 0.0 {
                for c in 0..3 {
                    p[c] = (sum[c] / sum[3]).round().clamp(0.0, 255.0) as u8;
                }
            }
            p[3] = (sum[3] * 255.0).round().clamp(0.0, 255.0) as u8;
            out.data[y * w as usize + x] = p;
        }
    }
    Ok(out)
}
/// Arbitrary clockwise rotation expands the canvas; uncovered corners are transparent.
fn rotate_angle(src: &Rgba8, degrees: f64, cancel: &AtomicBool) -> Result<Rgba8, String> {
    if degrees == 0.0 {
        return Ok(src.clone());
    }
    if degrees == 90.0 {
        return orient(src, 6, cancel);
    }
    if degrees == -90.0 {
        return orient(src, 8, cancel);
    }
    if degrees.abs() == 180.0 {
        return orient(src, 3, cancel);
    }
    let radians = degrees.to_radians();
    let (sin, cos) = radians.sin_cos();
    let w = (src.width as f64 * cos.abs() + src.height as f64 * sin.abs()).ceil() as u32;
    let h = (src.width as f64 * sin.abs() + src.height as f64 * cos.abs()).ceil() as u32;
    let mut out = allocate(w, h)?;
    for y in 0..h as usize {
        cancelled(cancel)?;
        for x in 0..w as usize {
            let dx = x as f64 + 0.5 - f64::from(w) / 2.0;
            let dy = y as f64 + 0.5 - f64::from(h) / 2.0;
            let sx = cos * dx + sin * dy + src.width as f64 / 2.0 - 0.5;
            let sy = -sin * dx + cos * dy + src.height as f64 / 2.0 - 0.5;
            // Outside samples are transparent, including partial coverage at the edge.
            let x0 = sx.floor() as i64;
            let y0 = sy.floor() as i64;
            let tx = sx - x0 as f64;
            let ty = sy - y0 as f64;
            let mut sum = [0.0; 4];
            for (px, py, weight) in [
                (x0, y0, (1.0 - tx) * (1.0 - ty)),
                (x0 + 1, y0, tx * (1.0 - ty)),
                (x0, y0 + 1, (1.0 - tx) * ty),
                (x0 + 1, y0 + 1, tx * ty),
            ] {
                if px < 0 || py < 0 || px >= src.width as i64 || py >= src.height as i64 {
                    continue;
                }
                let p = src.data[py as usize * src.width + px as usize];
                let alpha = f64::from(p[3]) / 255.0;
                for c in 0..3 {
                    sum[c] += f64::from(p[c]) * alpha * weight;
                }
                sum[3] += alpha * weight;
            }
            let mut pixel = [0; 4];
            if sum[3] > 0.0 {
                for c in 0..3 {
                    pixel[c] = (sum[c] / sum[3]).round().clamp(0.0, 255.0) as u8;
                }
            }
            pixel[3] = (sum[3] * 255.0).round().clamp(0.0, 255.0) as u8;
            out.data[y * w as usize + x] = pixel;
        }
    }
    Ok(out)
}

fn reject_animation(bytes: &[u8], format: Format) -> Result<(), String> {
    let (mut at, header) = match format {
        Format::Png => (8, 12),
        Format::WebP => (12, 8),
        _ => return Ok(()),
    };
    while at + header <= bytes.len() {
        let raw: [u8; 4] = bytes[at..at + 4]
            .try_into()
            .map_err(|_| "Malformed image chunk.")?;
        let (length, kind) = if format == Format::Png {
            (u32::from_be_bytes(raw) as usize, &bytes[at + 4..at + 8])
        } else {
            (
                u32::from_le_bytes(
                    bytes[at + 4..at + 8]
                        .try_into()
                        .map_err(|_| "Malformed image chunk.")?,
                ) as usize,
                &bytes[at..at + 4],
            )
        };
        if kind == b"acTL" || kind == b"ANIM" || kind == b"ANMF" {
            return Err("Animated images are not supported by these static-image tools.".into());
        }
        let advance = header
            + length
            + if format == Format::WebP {
                length % 2
            } else {
                0
            };
        at = at
            .checked_add(advance)
            .ok_or("Image chunk size overflow.")?;
        if at > bytes.len() {
            return Err("Truncated image chunk.".into());
        }
    }
    Ok(())
}

static EXPORT_SEQUENCE: AtomicU64 = AtomicU64::new(0);
/// Publish a complete sibling temporary file with an atomic no-clobber hard link.
/// Existing destinations (including symlinks) and source paths remain untouched.
/// Cancellation before publication leaves no output. Once linked, success is returned.
pub fn publish_new(
    source: &Path,
    destination: &Path,
    bytes: &[u8],
    cancel: &AtomicBool,
) -> Result<(), String> {
    cancelled(cancel)?;
    if bytes.is_empty() || bytes.len() > MAX_OUTPUT_BYTES {
        return Err("Output is empty or exceeds 128 MiB.".into());
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("Choose an output folder.")?;
    let parent = fs::canonicalize(parent).map_err(|e| format!("Cannot open output folder: {e}"))?;
    let name = destination
        .file_name()
        .ok_or("Choose an output filename.")?;
    let target = parent.join(name);
    let source =
        fs::canonicalize(source).map_err(|e| format!("Cannot resolve source image: {e}"))?;
    if target == source || fs::symlink_metadata(&target).is_ok() {
        return Err("Choose a new output filename; existing files are never replaced.".into());
    }
    let mut temporary = None;
    for _ in 0..16 {
        let path = parent.join(format!(
            ".polymath-image-{}-{}.tmp",
            std::process::id(),
            EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => {
                temporary = Some((path, file));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Cannot create output: {e}")),
        }
    }
    let (path, mut file) = temporary.ok_or("Cannot reserve an output file.")?;
    let result = (|| {
        for chunk in bytes.chunks(64 * 1024) {
            cancelled(cancel)?;
            file.write_all(chunk)
                .map_err(|e| format!("Cannot write output: {e}"))?;
        }
        file.sync_all()
            .map_err(|e| format!("Cannot finish output: {e}"))?;
        cancelled(cancel)?;
        fs::hard_link(&path, &target)
            .map_err(|e| format!("Cannot publish a new output (nothing was replaced): {e}"))?;
        Ok(())
    })();
    drop(file);
    let _ = fs::remove_file(&path);
    result
}

/// Publish a completed ZIP without loading it into memory. The caller owns and
/// removes the private stage file on success/failure. A same-folder hard link
/// provides atomic visibility and refuses every existing destination.
pub fn publish_staged_new(
    staging: &Path,
    destination: &Path,
    sources: &[PathBuf],
    cancel: &AtomicBool,
) -> Result<(), String> {
    cancelled(cancel)?;
    if sources.is_empty() || sources.len() > MAX_BATCH_INPUTS {
        return Err("Choose 1–64 source images.".into());
    }
    let stage_meta =
        fs::symlink_metadata(staging).map_err(|e| format!("Cannot inspect staged archive: {e}"))?;
    if !stage_meta.file_type().is_file()
        || stage_meta.len() == 0
        || stage_meta.len() > 256 * 1024 * 1024
    {
        return Err("Archive must be a regular file between 1 byte and 256 MiB.".into());
    }
    let staged = fs::canonicalize(staging).map_err(|e| e.to_string())?;
    let parent = fs::canonicalize(destination.parent().ok_or("Choose an output folder.")?)
        .map_err(|e| e.to_string())?;
    if staged.parent() != Some(parent.as_path()) {
        return Err("Stage the archive in its output folder.".into());
    }
    let target = parent.join(
        destination
            .file_name()
            .ok_or("Choose an archive filename.")?,
    );
    if target == staged || fs::symlink_metadata(&target).is_ok() {
        return Err("Choose a new archive filename; existing files are never replaced.".into());
    }
    for source in sources {
        if fs::canonicalize(source).map_err(|e| e.to_string())? == target {
            return Err("The archive cannot replace a source image.".into());
        }
    }
    // Caller keeps exclusive ownership of the private stage until publication.
    let file = OpenOptions::new()
        .read(true)
        .open(&staged)
        .map_err(|e| e.to_string())?;
    file.sync_all()
        .map_err(|e| format!("Cannot finish archive: {e}"))?;
    cancelled(cancel)?;
    fs::hard_link(&staged, &target)
        .map_err(|e| format!("Cannot publish a new archive (nothing was replaced): {e}"))
}

#[cfg(test)]
#[path = "image_tools_core/spatial_tests.rs"]
mod spatial_tests;
#[cfg(test)]
#[path = "image_tools_core/tests.rs"]
mod tests;
#[cfg(test)]
#[path = "image_tools_core/tonal_tests.rs"]
mod tonal_tests;
