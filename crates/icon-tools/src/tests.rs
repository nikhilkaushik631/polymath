use super::*;
use std::io::{Cursor, Read};
struct NoText;
impl TextRasterizer for NoText {
    fn rasterize(&self, _: &TextSource, _: &dyn Control) -> Result<GlyphRaster> {
        Err(error(
            "unavailable",
            "No text renderer in this image-only test.",
        ))
    }
}
fn solid(rgba: [u8; 4]) -> Raster {
    Raster::new(4, 4, rgba.repeat(16)).unwrap()
}
fn prepared(route: Route, mut options: Options) -> Prepared {
    options.shape = Shape::Square;
    prepare(
        route,
        Source::Image(solid([255, 0, 0, 255])),
        options,
        &NoText,
        &|| false,
    )
    .unwrap()
}
fn pixel(r: &Raster, x: u32, y: u32) -> &[u8] {
    let p = ((y * r.width + x) * 4) as usize;
    &r.rgba[p..p + 4]
}
#[test]
fn ico_has_sorted_png_frames_and_real_256_header() {
    let mut o = Options::for_route(Route::ImageToIco);
    o.sizes = vec![256, 16, 48, 24, 128, 32, 64];
    let p = prepared(Route::ImageToIco, o);
    let mut bytes = Vec::new();
    p.write_ico(&mut bytes, &|| false).unwrap();
    assert_eq!(&bytes[..6], &[0, 0, 1, 0, 7, 0]);
    let mut next = 6 + 7 * 16;
    for (i, n) in [16u32, 24, 32, 48, 64, 128, 256].into_iter().enumerate() {
        let e = &bytes[6 + i * 16..6 + (i + 1) * 16];
        assert_eq!(
            (e[0], e[1]),
            if n == 256 { (0, 0) } else { (n as u8, n as u8) }
        );
        assert_eq!(&e[4..8], &[1, 0, 32, 0]);
        let len = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        assert_eq!(offset, next);
        next += len;
        let decoded = image::load_from_memory(&bytes[offset..next])
            .unwrap()
            .into_rgba8();
        assert_eq!(decoded.dimensions(), (n, n));
        assert!(decoded.pixels().all(|p| p.0 == [255, 0, 0, 255]));
    }
    assert_eq!(next, bytes.len());
}
#[test]
fn empty_ico_selection_is_editable_but_writes_nothing() {
    let mut o = Options::for_route(Route::ImageToIco);
    o.sizes.clear();
    let p = prepared(Route::ImageToIco, o);
    assert!(!p.can_export());
    let mut out = Vec::new();
    assert_eq!(
        p.write_ico(&mut out, &|| false).unwrap_err().class,
        "no-sizes"
    );
    assert!(out.is_empty());
}
#[test]
fn contains_wide_image_instead_of_stretching() {
    let row = [[255, 0, 0, 255]; 4]
        .concat()
        .into_iter()
        .chain([[0, 0, 255, 255]; 4].concat())
        .collect::<Vec<_>>();
    let src = Raster::new(8, 4, row.repeat(4)).unwrap();
    let mut o = Options::for_route(Route::ImageToIco);
    o.shape = Shape::Square;
    let p = prepare(Route::ImageToIco, Source::Image(src), o, &NoText, &|| false).unwrap();
    let r = p.preview(32, &|| false).unwrap();
    assert_eq!(pixel(&r, 16, 0), [0, 0, 0, 0]);
    assert_eq!(pixel(&r, 8, 16), [255, 0, 0, 255]);
    assert_eq!(pixel(&r, 24, 16), [0, 0, 255, 255]);
    assert_eq!(pixel(&r, 16, 31), [0, 0, 0, 0]);
}
#[test]
fn opaque_entry_preview_differs_from_ordinary_and_mattes_alpha_over_white() {
    let mut o = Options::for_route(Route::AppIcon);
    o.shape = Shape::Circle;
    o.background = "#1234".into();
    let p = prepare(
        Route::AppIcon,
        Source::Image(solid([0, 0, 0, 0])),
        o,
        &NoText,
        &|| false,
    )
    .unwrap();
    let ios = p.preview_entry(0, 32, &|| false).unwrap();
    assert!(ios.rgba.chunks_exact(4).all(|p| p == [192, 196, 201, 255]));
    let android = p.preview_entry(13, 32, &|| false).unwrap();
    assert!(android.rgba.iter().all(|b| *b == 0));
}
#[test]
fn package_members_and_manifest_references_are_exact() {
    let p = prepared(Route::Favicon, Options::for_route(Route::Favicon));
    let out = p
        .write_package(Cursor::new(Vec::new()), &|| false)
        .unwrap()
        .into_inner();
    let mut zip = zip::ZipArchive::new(Cursor::new(out)).unwrap();
    assert_eq!(zip.len(), 10);
    let names = zip.file_names().map(str::to_owned).collect::<Vec<_>>();
    for n in [
        "favicon.ico",
        "favicon-16x16.png",
        "favicon-32x32.png",
        "favicon-48x48.png",
        "apple-touch-icon.png",
        "android-chrome-192x192.png",
        "android-chrome-512x512.png",
        "maskable-512x512.png",
        "site.webmanifest",
        "favicon-snippet.html",
    ] {
        assert!(names.iter().any(|s| s == n));
    }
    let mut text = String::new();
    zip.by_name("site.webmanifest")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(manifest["display"], "standalone");
    assert!(manifest.get("start_url").is_none());
    for icon in manifest["icons"].as_array().unwrap() {
        assert!(names.iter().any(|n|Some(n.as_str())==icon["src"].as_str().and_then(|s|s.strip_prefix('/'))));
    }
    text.clear();
    zip.by_name("favicon-snippet.html")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, format!("{}\n", p.snippet.unwrap()));
}
#[test]
fn app_package_has_nineteen_png_members_without_invented_metadata() {
    let p = prepared(Route::AppIcon, Options::for_route(Route::AppIcon));
    assert_eq!(p.entries().len(), 19);
    assert_eq!(p.entries()[0].path, "ios/AppIcon-1024.png");
    assert_eq!(p.entries()[18].path, "android/play-store-512.png");
    assert!(p.entries().iter().all(|e| e.kind == EntryKind::Png));
    assert!(
        p.entries()[..13]
            .iter()
            .all(|e| e.variant == Variant::Opaque)
    );
}
#[test]
fn text_limit_counts_extended_graphemes_and_rejects_controls() {
    let mut t = TextSource::default();
    t.text = "👨‍👩‍👧‍👦🇮🇳👍🏽🚀".into();
    assert!(t.validate().is_ok());
    t.text.push('A');
    assert!(t.validate().is_err());
    t.text = "A\n".into();
    assert!(t.validate().is_err());
    t.text = "    ".into();
    assert!(t.validate().is_err());
}
#[test]
fn cancellation_during_rows_prevents_complete_output() {
    let p = prepared(Route::AppIcon, Options::for_route(Route::AppIcon));
    let calls = std::cell::Cell::new(0usize);
    let stop = || {
        calls.set(calls.get() + 1);
        calls.get() > 12
    };
    assert_eq!(p.preview(256, &stop).unwrap_err().class, "cancelled");
    assert!(calls.get() > 12);
    let mut out = Vec::new();
    assert_eq!(
        p.write_ico(&mut out, &|| true).unwrap_err().class,
        "output-kind"
    );
    assert!(out.is_empty());
}
#[test]
fn invalid_raster_decode_and_options_fail_before_package_work() {
    assert_eq!(
        decode_image(b"not png", &|| false).err().unwrap().class,
        "image-format"
    );
    assert!(Raster::new(16385, 1, vec![]).is_err());
    assert!(Raster::new(4, 4, vec![0; 63]).is_err());
    let mut o = Options::for_route(Route::ImageToIco);
    o.sizes = vec![16, 16];
    assert!(o.validate().is_err());
    o.sizes = vec![17];
    assert!(o.validate().is_err());
    o.sizes = vec![16];
    o.padding_percent = 31;
    assert!(o.validate().is_err());
}
