//! Bounded SVG preview for the original side-by-side Source/Preview view.
use gpui::RenderImage;
use std::sync::{Arc, OnceLock};

pub(super) fn render(text: &str) -> Result<Arc<RenderImage>, String> {
    static FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    let mut options = resvg::usvg::Options::default();
    options.fontdb = FONTS
        .get_or_init(|| {
            let mut fonts = resvg::usvg::fontdb::Database::new();
            fonts.load_system_fonts();
            Arc::new(fonts)
        })
        .clone();
    // Inline data stays supported; previewing a source file does not follow
    // arbitrary external image references or initiate network requests.
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let tree = resvg::usvg::Tree::from_str(text, &options).map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = (1600.0 / size.width().max(size.height())).min(2.0);
    let width = (size.width() * scale).round().clamp(1.0, 1600.0) as u32;
    let height = (size.height() * scale).round().clamp(1.0, 1600.0) as u32;
    let mut pixels =
        resvg::tiny_skia::Pixmap::new(width, height).ok_or("SVG preview is too large")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    let mut bytes = pixels.take();
    for pixel in bytes.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha > 0 && alpha < 255 {
            for c in &mut pixel[..3] {
                *c = ((u32::from(*c) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
        pixel.swap(0, 2);
    }
    let rgba =
        image::RgbaImage::from_raw(width, height, bytes).ok_or("Invalid SVG preview pixels")?;
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

#[cfg(test)]
mod tests {
    #[test]
    fn oversized_svg_preview_is_bounded_and_preserves_aspect_ratio() {
        let image=super::render(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="50000"><rect width="100000" height="50000" fill="red"/></svg>"#).unwrap();
        assert_eq!(u32::from(image.size(0).width), 1600);
        assert_eq!(u32::from(image.size(0).height), 800);
    }
}
