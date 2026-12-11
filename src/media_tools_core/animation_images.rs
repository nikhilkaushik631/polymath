use super::*;
use lightcraft_codecs::{self as codecs, DecodeOptions, Format, Header};
const MAX_STILL_BYTES: u64 = 32 * 1024 * 1024;
#[derive(Default)]
struct PixelBudget {
    decoded: u64,
}
impl PixelBudget {
    fn charge(&mut self, width: u32, height: u32) -> Result<(), String> {
        let next = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| self.decoded.checked_add(pixels))
            .filter(|total| *total <= MAX_WORK_PIXELS)
            .ok_or("Still sources exceed one billion decoded pixels.")?;
        self.decoded = next;
        Ok(())
    }
}
fn header(bytes: &[u8]) -> Result<Header, String> {
    let format = codecs::sniff(bytes).ok_or("Choose a PNG, JPEG or WebP still image.")?;
    if !matches!(format, Format::Png | Format::Jpeg | Format::WebP) {
        return Err("GIF creation accepts PNG, JPEG and WebP still images.".into());
    }
    // Animation chunks are structural; never mistake an embedded byte string
    // in compressed image data for an animation marker.
    let (mut at, overhead) = match format {
        Format::Png => (8_usize, 12_usize),
        Format::WebP => (12, 8),
        _ => (bytes.len(), 0),
    };
    while overhead != 0 && at + overhead <= bytes.len() {
        let raw: [u8; 4] = bytes[at..at + 4]
            .try_into()
            .map_err(|_| "Invalid image chunk.")?;
        let (n, kind) = if format == Format::Png {
            (u32::from_be_bytes(raw) as usize, &bytes[at + 4..at + 8])
        } else {
            (
                u32::from_le_bytes(
                    bytes[at + 4..at + 8]
                        .try_into()
                        .map_err(|_| "Invalid WebP chunk.")?,
                ) as usize,
                &bytes[at..at + 4],
            )
        };
        if kind == b"acTL" || kind == b"ANIM" || kind == b"ANMF" {
            return Err("Animated input is not a still image; extract its frames first.".into());
        }
        at = at
            .checked_add(overhead)
            .and_then(|v| v.checked_add(n))
            .and_then(|v| v.checked_add(if format == Format::WebP { n % 2 } else { 0 }))
            .ok_or("Image chunk overflow.")?;
        if at > bytes.len() {
            return Err("Truncated image chunk.".into());
        }
    }
    let h = codecs::read_header(bytes).map_err(|e| format!("Cannot inspect still image: {e}"))?;
    if h.width == 0
        || h.height == 0
        || h.width > 16384
        || h.height > 16384
        || u64::from(h.width) * u64::from(h.height) > 16_000_000
        || !(1..=8).contains(&h.orientation)
    {
        return Err("Still image exceeds 16 million pixels, has invalid orientation, or exceeds 16,384 pixels per edge.".into());
    }
    Ok(h)
}
fn oriented(h: &Header) -> (u32, u32) {
    if h.orientation >= 5 {
        (h.height, h.width)
    } else {
        (h.width, h.height)
    }
}
pub(super) fn summary(
    paths: &[PathBuf],
    o: &GifMakeOptions,
    g: &Guard<'_>,
) -> Result<AnimationSummary, String> {
    let mut first = None;
    let mut total = 0_u64;
    for path in paths {
        let bytes = read_local(path, MAX_STILL_BYTES, g)?;
        let h = header(&bytes)?;
        g.check()?;
        total = total
            .checked_add(u64::from(h.width) * u64::from(h.height))
            .ok_or("Source pixel count overflowed.")?;
        if total > MAX_WORK_PIXELS {
            return Err("Still sources exceed one billion decoded pixels.".into());
        }
        if first.is_none() {
            first = Some(oriented(&h));
        }
    }
    let (w, h) = if o.width == 0 {
        let (w, h) = first.ok_or("Add at least one image.")?;
        let scale = (4096.0 / f64::from(w.max(h)))
            .min((4_000_000.0 / (f64::from(w) * f64::from(h))).sqrt())
            .min(1.0);
        (
            (w as f64 * scale).floor().max(1.0) as u32,
            (h as f64 * scale).floor().max(1.0) as u32,
        )
    } else {
        (o.width, o.height)
    };
    canvas(w, h)?;
    work_budget(w, h, paths.len())?;
    Ok(AnimationSummary {
        width: w,
        height: h,
        frame_count: paths.len(),
        duration_cs: paths.len() as u64 * u64::from(o.delay_ms / 10),
        loop_forever: o.loop_forever,
        source_count: paths.len(),
    })
}
fn source_xy(x: u32, y: u32, w: u32, h: u32, orientation: u16) -> (u32, u32) {
    match orientation {
        2 => (w - 1 - x, y),
        3 => (w - 1 - x, h - 1 - y),
        4 => (x, h - 1 - y),
        5 => (y, x),
        6 => (y, h - 1 - x),
        7 => (w - 1 - y, h - 1 - x),
        8 => (w - 1 - y, x),
        _ => (x, y),
    }
}
fn render(
    path: &Path,
    o: &GifMakeOptions,
    s: &AnimationSummary,
    g: &Guard<'_>,
    budget: &mut PixelBudget,
) -> Result<Vec<u8>, String> {
    let bytes = read_local(path, MAX_STILL_BYTES, g)?;
    let expected = header(&bytes)?;
    // Count the exact immutable bytes about to be decoded, not only the prior
    // summary: another application can replace a path between these reads.
    budget.charge(expected.width, expected.height)?;
    let decoded = codecs::decode(
        &bytes,
        DecodeOptions {
            max_size: None,
            max_pixels: 16_000_000,
        },
    )
    .map_err(|e| format!("Cannot decode still image: {e}"))?;
    g.check()?;
    if decoded.width != expected.width
        || decoded.height != expected.height
        || decoded.orientation != expected.orientation
    {
        return Err("Decoded dimensions/orientation disagree with the still header.".into());
    }
    if decoded.icc.as_ref().is_some_and(|v| v.len() > 1024 * 1024)
        || decoded.exif.as_ref().is_some_and(|v| v.len() > 1024 * 1024)
        || decoded.xmp.as_ref().is_some_and(|v| v.len() > 1024 * 1024)
    {
        return Err("Embedded still-image metadata exceeds 1 MiB.".into());
    }
    let pixels = decoded.to_srgb8();
    drop(decoded);
    drop(bytes);
    g.check()?;
    let (sw, sh) = oriented(&expected);
    let scale = match o.fit {
        GifFit::Fit => (s.width as f64 / sw as f64).min(s.height as f64 / sh as f64),
        GifFit::Fill => (s.width as f64 / sw as f64).max(s.height as f64 / sh as f64),
    };
    let left = (s.width as f64 - sw as f64 * scale) / 2.0;
    let top = (s.height as f64 - sh as f64 * scale) / 2.0;
    let mut out = vec![0; s.width as usize * s.height as usize * 4];
    for y in 0..s.height {
        g.check()?;
        for x in 0..s.width {
            let target =
                &mut out[((y * s.width + x) * 4) as usize..((y * s.width + x) * 4 + 4) as usize];
            target[3] = 255;
            let ux = (x as f64 + 0.5 - left) / scale;
            let uy = (y as f64 + 0.5 - top) / scale;
            if o.fit == GifFit::Fit && (ux < 0.0 || uy < 0.0 || ux >= sw as f64 || uy >= sh as f64)
            {
                target[..3].copy_from_slice(&o.background);
                continue;
            }
            let sx = (ux - 0.5).clamp(0.0, (sw - 1) as f64);
            let sy = (uy - 0.5).clamp(0.0, (sh - 1) as f64);
            let x0 = sx.floor() as u32;
            let y0 = sy.floor() as u32;
            let fx = sx - x0 as f64;
            let fy = sy - y0 as f64;
            let mut rgb = [0.0; 3];
            for (xx, yy, weight) in [
                (x0, y0, (1.0 - fx) * (1.0 - fy)),
                ((x0 + 1).min(sw - 1), y0, fx * (1.0 - fy)),
                (x0, (y0 + 1).min(sh - 1), (1.0 - fx) * fy),
                ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1), fx * fy),
            ] {
                let (a, b) = source_xy(
                    xx,
                    yy,
                    expected.width,
                    expected.height,
                    expected.orientation,
                );
                let p = pixels.data[b as usize * pixels.width + a as usize];
                let alpha = p[3] as f64 / 255.0;
                for c in 0..3 {
                    rgb[c] +=
                        weight * (p[c] as f64 * alpha + o.background[c] as f64 * (1.0 - alpha));
                }
            }
            for c in 0..3 {
                target[c] = rgb[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Ok(out)
}
pub(super) fn encode(
    paths: &[PathBuf],
    o: &GifMakeOptions,
    s: &AnimationSummary,
    count: usize,
    path: &Path,
    g: &Guard<'_>,
) -> Result<(), String> {
    if count == 0 || count > s.frame_count {
        return Err("Choose at least one animation frame.".into());
    }
    let mut writer = gif::writer(path, s, o.quality, g)?;
    let mut budget = PixelBudget::default();
    for source in paths.iter().take(count) {
        g.check()?;
        let pixels = render(source, o, s, g, &mut budget)?;
        gif::append(
            &mut writer,
            s,
            pixels,
            (o.delay_ms / 10) as u16,
            o.quality,
            g,
        )?;
    }
    let mut file = writer.finish().map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    g.check()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fitting_composites_transparency_before_sampling_and_preserves_source() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let source = work.0.join("alpha.png");
        let rgba = [255, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 0, 0, 0, 255, 255];
        let mut bytes = Vec::new();
        write_png(&mut bytes, 2, 2, &rgba).unwrap();
        fs::write(&source, &bytes).unwrap();
        let cancel = AtomicBool::new(false);
        let g = Guard::new(&cancel);
        let o = GifMakeOptions {
            width: 4,
            height: 2,
            background: [0, 255, 0],
            ..Default::default()
        };
        let s = summary(std::slice::from_ref(&source), &o, &g).unwrap();
        let pixels = render(&source, &o, &s, &g, &mut PixelBudget::default()).unwrap();
        assert_eq!(&pixels[0..4], &[0, 255, 0, 255]);
        assert_eq!(&pixels[4..8], &[0, 255, 0, 255]);
        assert_eq!(&pixels[8..12], &[0, 0, 255, 255]);
        assert_eq!(&pixels[12..16], &[0, 255, 0, 255]);
        assert_eq!(fs::read(source).unwrap(), bytes);
    }

    #[test]
    fn each_actual_decode_consumes_the_remaining_source_pixel_budget() {
        let work = WorkDir::create(&std::env::temp_dir()).unwrap();
        let source = work.0.join("tiny.png");
        let mut bytes = Vec::new();
        write_png(&mut bytes, 2, 2, &[20, 40, 60, 255].repeat(4)).unwrap();
        fs::write(&source, &bytes).unwrap();
        let cancel = AtomicBool::new(false);
        let g = Guard::new(&cancel);
        let options = GifMakeOptions::default();
        let s = summary(std::slice::from_ref(&source), &options, &g).unwrap();
        // Simulate previous frames consuming all but six pixels. No large
        // fixture/allocation is necessary to exercise the render-time guard.
        let mut budget = PixelBudget {
            decoded: MAX_WORK_PIXELS - 6,
        };
        assert!(render(&source, &options, &s, &g, &mut budget).is_ok());
        assert!(
            render(&source, &options, &s, &g, &mut budget)
                .unwrap_err()
                .contains("billion")
        );
        assert_eq!(budget.decoded, MAX_WORK_PIXELS - 2);
        assert_eq!(fs::read(source).unwrap(), bytes);
    }
}
