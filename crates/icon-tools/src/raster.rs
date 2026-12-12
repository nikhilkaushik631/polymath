use crate::{
    Control, MAX_INPUT_BYTES, MAX_INPUT_EDGE, MAX_INPUT_PIXELS, MAX_MASTER_EDGE, Options, Raster,
    Result, Shape, check, color, error, package::Variant,
};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::io::Cursor;
pub struct DecodedImage {
    pub raster: Raster,
    pub format: String,
    pub notes: Vec<String>,
}
pub fn decode_image(bytes: &[u8], control: &dyn Control) -> Result<DecodedImage> {
    check(control)?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(error("input-limit", "Image input exceeds 32 MiB."));
    }
    let format=image::guess_format(bytes).map_err(|_|error("image-format","Choose a supported PNG, JPEG, WebP, GIF, BMP or TIFF image; SVG and AVIF use the native adapters."))?;
    if !matches!(
        format,
        ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::WebP
            | ImageFormat::Gif
            | ImageFormat::Bmp
            | ImageFormat::Tiff
    ) {
        return Err(error(
            "image-format",
            "This raster decoder does not support the selected image format.",
        ));
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_INPUT_EDGE);
    limits.max_image_height = Some(MAX_INPUT_EDGE);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .map_err(|_| error("invalid-image", "Could not read the image header."))?;
    let (w, h) = decoder.dimensions();
    if w == 0
        || h == 0
        || u64::from(w) * u64::from(h) > MAX_INPUT_PIXELS
        || decoder.total_bytes() > 128 * 1024 * 1024
    {
        return Err(error(
            "pixel-limit",
            "Decoded image exceeds the bounded 16-million-pixel input.",
        ));
    }
    let orientation = decoder
        .orientation()
        .map_err(|_| error("invalid-image", "Could not read image orientation."))?;
    check(control)?;
    let mut image = DynamicImage::from_decoder(decoder)
        .map_err(|_| error("invalid-image", "Could not decode the image."))?;
    check(control)?;
    image.apply_orientation(orientation);
    let image = image.into_rgba8();
    check(control)?;
    let raster = Raster::new(image.width(), image.height(), image.into_raw())?;
    let mut notes=vec!["Image colors are treated as 8-bit sRGB; embedded color profiles and HDR metadata are not preserved.".into()];
    if matches!(format, ImageFormat::Gif | ImageFormat::WebP) {
        notes.push("Only the first image frame is used.".into());
    }
    Ok(DecodedImage {
        raster,
        format: format!("{format:?}"),
        notes,
    })
}
fn at(src: &Raster, x: u32, y: u32) -> [f64; 4] {
    let i = (y as usize * src.width as usize + x as usize) * 4;
    let a = f64::from(src.rgba[i + 3]) / 255.;
    [
        f64::from(src.rgba[i]) * a,
        f64::from(src.rgba[i + 1]) * a,
        f64::from(src.rgba[i + 2]) * a,
        a,
    ]
}
fn straight(p: [f64; 4]) -> [u8; 4] {
    let a = (p[3] * 255.).round().clamp(0., 255.) as u8;
    if a == 0 {
        return [0; 4];
    }
    [
        (p[0] / p[3]).round().clamp(0., 255.) as u8,
        (p[1] / p[3]).round().clamp(0., 255.) as u8,
        (p[2] / p[3]).round().clamp(0., 255.) as u8,
        a,
    ]
}
fn area(src: &Raster, x0: f64, y0: f64, x1: f64, y1: f64) -> [f64; 4] {
    let mut total = [0.; 4];
    let weight = (x1 - x0) * (y1 - y0);
    if weight <= 0. {
        return total;
    }
    for y in (y0.floor().max(0.) as u32)..(y1.ceil() as u32).min(src.height) {
        let wy = (y1.min(f64::from(y) + 1.) - y0.max(f64::from(y))).max(0.);
        for x in (x0.floor().max(0.) as u32)..(x1.ceil() as u32).min(src.width) {
            let w = wy * (x1.min(f64::from(x) + 1.) - x0.max(f64::from(x))).max(0.);
            let p = at(src, x, y);
            for i in 0..4 {
                total[i] += p[i] * w;
            }
        }
    }
    for v in &mut total {
        *v /= weight;
    }
    total
}
fn bilinear(src: &Raster, x: f64, y: f64) -> [f64; 4] {
    let x = x.clamp(0., f64::from(src.width - 1));
    let y = y.clamp(0., f64::from(src.height - 1));
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let dx = x - f64::from(x0);
    let dy = y - f64::from(y0);
    let mut out = [0.; 4];
    for (xx, wx) in [(x0, 1. - dx), ((x0 + 1).min(src.width - 1), dx)] {
        for (yy, wy) in [(y0, 1. - dy), ((y0 + 1).min(src.height - 1), dy)] {
            let p = at(src, xx, yy);
            for i in 0..4 {
                out[i] += p[i] * wx * wy;
            }
        }
    }
    out
}
pub(crate) fn normalize(src: Raster, control: &dyn Control) -> Result<Raster> {
    if src.width.max(src.height) <= MAX_MASTER_EDGE {
        return Ok(src);
    }
    let scale = f64::from(MAX_MASTER_EDGE) / f64::from(src.width.max(src.height));
    let w = (f64::from(src.width) * scale).round().max(1.) as u32;
    let h = (f64::from(src.height) * scale).round().max(1.) as u32;
    let mut rgba = vec![0; w as usize * h as usize * 4];
    for y in 0..h {
        check(control)?;
        for x in 0..w {
            let p = straight(area(
                &src,
                f64::from(x) * f64::from(src.width) / f64::from(w),
                f64::from(y) * f64::from(src.height) / f64::from(h),
                f64::from(x + 1) * f64::from(src.width) / f64::from(w),
                f64::from(y + 1) * f64::from(src.height) / f64::from(h),
            ));
            let i = (y as usize * w as usize + x as usize) * 4;
            rgba[i..i + 4].copy_from_slice(&p);
        }
    }
    Raster::new(w, h, rgba)
}
fn inside(shape: Shape, x: f64, y: f64, n: f64) -> bool {
    match shape {
        Shape::Square => true,
        Shape::Circle => (x - n / 2.).powi(2) + (y - n / 2.).powi(2) <= (n / 2.).powi(2),
        Shape::Rounded => {
            let r = n * 0.2;
            let cx = x.clamp(r, n - r);
            let cy = y.clamp(r, n - r);
            (x - cx).powi(2) + (y - cy).powi(2) <= r * r
        }
    }
}
fn coverage(shape: Shape, x: u32, y: u32, n: u32) -> f64 {
    if shape == Shape::Square {
        return 1.;
    }
    let mut count = 0;
    for sy in 0..4 {
        for sx in 0..4 {
            if inside(
                shape,
                f64::from(x) + (f64::from(sx) + 0.5) / 4.,
                f64::from(y) + (f64::from(sy) + 0.5) / 4.,
                f64::from(n),
            ) {
                count += 1;
            }
        }
    }
    f64::from(count) / 16.
}
pub(crate) fn render(
    src: &Raster,
    aspect: f64,
    text: bool,
    options: &Options,
    n: u32,
    variant: Variant,
    control: &dyn Control,
) -> Result<Raster> {
    if n == 0 || n > MAX_MASTER_EDGE {
        return Err(error(
            "output-limit",
            "Icon output edge must be 1 to 1,024.",
        ));
    }
    check(control)?;
    let opaque = variant != Variant::Ordinary;
    let shape = if opaque { Shape::Square } else { options.shape };
    let bg = color(&options.background)?;
    let bg = if opaque {
        let a = u32::from(bg[3]);
        [
            ((u32::from(bg[0]) * a + 255 * (255 - a) + 127) / 255) as u8,
            ((u32::from(bg[1]) * a + 255 * (255 - a) + 127) / 255) as u8,
            ((u32::from(bg[2]) * a + 255 * (255 - a) + 127) / 255) as u8,
            255,
        ]
    } else if options.fill_background || text {
        bg
    } else {
        [0; 4]
    };
    let bg_a = f64::from(bg[3]) / 255.;
    let bg_p = [
        f64::from(bg[0]) * bg_a,
        f64::from(bg[1]) * bg_a,
        f64::from(bg[2]) * bg_a,
        bg_a,
    ];
    let room = f64::from(n) * (1. - 2. * f64::from(options.padding_percent) / 100.);
    let (mut w, mut h) = if aspect >= 1. {
        (room, room / aspect)
    } else {
        (room * aspect, room)
    };
    if variant == Variant::Maskable {
        let scale = (0.8 * f64::from(n) / w.hypot(h)).min(1.);
        w *= scale;
        h *= scale;
    }
    let left = (f64::from(n) - w) / 2.;
    let top = (f64::from(n) - h) / 2.;
    let mut rgba = vec![0; n as usize * n as usize * 4];
    for y in 0..n {
        check(control)?;
        for x in 0..n {
            let (x0, y0, x1, y1) = (
                f64::from(x).max(left),
                f64::from(y).max(top),
                (f64::from(x) + 1.).min(left + w),
                (f64::from(y) + 1.).min(top + h),
            );
            let mut p = [0.; 4];
            if x1 > x0 && y1 > y0 {
                let content_coverage = (x1 - x0) * (y1 - y0);
                p = if w < f64::from(src.width) || h < f64::from(src.height) {
                    area(
                        src,
                        (x0 - left) * f64::from(src.width) / w,
                        (y0 - top) * f64::from(src.height) / h,
                        (x1 - left) * f64::from(src.width) / w,
                        (y1 - top) * f64::from(src.height) / h,
                    )
                } else {
                    bilinear(
                        src,
                        ((x0 + x1) / 2. - left) * f64::from(src.width) / w - 0.5,
                        ((y0 + y1) / 2. - top) * f64::from(src.height) / h - 0.5,
                    )
                };
                for c in &mut p {
                    *c *= content_coverage;
                }
            }
            let remain = 1. - p[3];
            for i in 0..4 {
                p[i] += bg_p[i] * remain;
            }
            let clip = coverage(shape, x, y, n);
            for v in &mut p {
                *v *= clip;
            }
            let pixel = straight(p);
            let i = (y as usize * n as usize + x as usize) * 4;
            rgba[i..i + 4].copy_from_slice(&pixel);
        }
    }
    Raster::new(n, n, rgba)
}
