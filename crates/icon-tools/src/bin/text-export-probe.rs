//! Verification-only: consume a separately supervised native frame; no subprocess spawning.
use polymath_icon_tools as core;
use std::io::{Cursor, Read, Write};
struct NoText;
impl core::TextRasterizer for NoText {
    fn rasterize(
        &self,
        _: &core::TextSource,
        _: &dyn core::Control,
    ) -> core::Result<core::GlyphRaster> {
        Err(core::Error {
            class: "unexpected-render".into(),
            message: "Supply already rendered text.".into(),
        })
    }
}
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 || args[1].len() > 4096 {
        return Err("Usage: text-export-probe SOURCE_JSON NEW_ZIP_PATH".into());
    }
    let source: core::TextSource = serde_json::from_str(&args[1]).map_err(|e| e.to_string())?;
    source.validate().map_err(|e| e.message)?;
    let mut bytes = Vec::new();
    std::io::stdin()
        .lock()
        .take(core::MAX_TEXT_FRAME_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let glyph =
        core::decode_text_frame(&bytes).map_err(|e| format!("{}: {}", e.class, e.message))?;
    let opts = core::Options::for_route(core::Route::TextFavicon);
    let prepared = core::prepare(
        core::Route::TextFavicon,
        core::Source::RenderedText { source, glyph },
        opts,
        &NoText,
        &|| false,
    )
    .map_err(|e| e.message)?;
    let bytes = prepared
        .write_package(Cursor::new(Vec::new()), &|| false)
        .map_err(|e| e.message)?
        .into_inner();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[2])
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    println!(
        "{}",
        serde_json::json!({"bytes":bytes.len(),"entries":prepared.entries().len(),"renderer":prepared.text_renderer,"notes":prepared.notes})
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
