//! Original text watermark composition using the existing licensed Manrope font.
use super::*;

pub(super) fn validate(mark: &Watermark) -> Result<(), String> {
    if mark.text.trim().is_empty()
        || mark.text.len() > 256
        || !mark.text.bytes().all(|b| (32..=126).contains(&b))
    {
        return Err(
            "Watermark text must contain 1–256 printable English characters on one line.".into(),
        );
    }
    if !(2..=512).contains(&mark.font_size) || mark.margin > MAX_EDGE {
        return Err(
            "Use a watermark font size from 2 to 512 pixels and a margin up to 16384 pixels."
                .into(),
        );
    }
    if mark.color[3] == 0 {
        return Err("Choose a visible watermark opacity.".into());
    }
    Ok(())
}
pub(super) fn draw(image: &mut Rgba8, mark: &Watermark, cancel: &AtomicBool) -> Result<(), String> {
    validate(mark)?;
    cancelled(cancel)?;
    let text = mark
        .text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;");
    let mut options = resvg::usvg::Options::default();
    options.font_family = "Manrope".into();
    options
        .fontdb_mut()
        .load_font_data(include_bytes!("../../assets/fonts/Manrope-Regular.ttf").to_vec());
    // Only owned SVG markup is parsed: user text is XML-escaped, with no scripts,
    // external resources, CSS or paths accepted from the image or text field.
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\"><text x=\"0\" y=\"{}\" font-family=\"Manrope\" font-size=\"{}\" fill=\"#{:02x}{:02x}{:02x}\" fill-opacity=\"{}\">{}</text></svg>",
        image.width,
        image.height,
        mark.font_size,
        mark.font_size,
        mark.color[0],
        mark.color[1],
        mark.color[2],
        f64::from(mark.color[3]) / 255.0,
        text
    );
    let tree = resvg::usvg::Tree::from_str(&svg, &options)
        .map_err(|e| format!("Cannot shape watermark text: {e}"))?;
    let bounds = tree.root().abs_bounding_box();
    let w = bounds.width().ceil() as u32;
    let h = bounds.height().ceil() as u32;
    dimensions(w, h)?;
    let margin = if mark.position == WatermarkPosition::Center {
        0
    } else {
        mark.margin
    };
    if u64::from(w) + 2 * u64::from(margin) > image.width as u64
        || u64::from(h) + 2 * u64::from(margin) > image.height as u64
    {
        return Err("The watermark does not fit. Reduce its text, font size or margin.".into());
    }
    let mut overlay =
        resvg::tiny_skia::Pixmap::new(w, h).ok_or("Not enough memory for the watermark.")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_translate(-bounds.x(), -bounds.y()),
        &mut overlay.as_mut(),
    );
    let (left, top) = match mark.position {
        WatermarkPosition::TopLeft => (margin, margin),
        WatermarkPosition::TopRight => (image.width as u32 - w - margin, margin),
        WatermarkPosition::Center => ((image.width as u32 - w) / 2, (image.height as u32 - h) / 2),
        WatermarkPosition::BottomLeft => (margin, image.height as u32 - h - margin),
        WatermarkPosition::BottomRight => (
            image.width as u32 - w - margin,
            image.height as u32 - h - margin,
        ),
    };
    for y in 0..h as usize {
        cancelled(cancel)?;
        for x in 0..w as usize {
            let src = overlay.pixels()[y * w as usize + x];
            let a = f64::from(src.alpha()) / 255.0;
            if a == 0.0 {
                continue;
            }
            let dest = &mut image.data[(top as usize + y) * image.width + left as usize + x];
            let da = f64::from(dest[3]) / 255.0;
            let out_alpha = a + da * (1.0 - a);
            for (c, value) in [src.red(), src.green(), src.blue()].into_iter().enumerate() {
                dest[c] = ((f64::from(value) + f64::from(dest[c]) * da * (1.0 - a)) / out_alpha)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
            dest[3] = (out_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    Ok(())
}
