//! Verification-only exporter. Inputs are authored tiny fixtures, never native UI authorization.
use core::{
    Control, GlyphRaster, Options, Raster, Route, Shape, Source, TextRasterizer, TextSource,
};
use polymath_icon_tools as core;
use std::io::{Cursor, Write};
use std::path::Path;
struct NoText;
impl TextRasterizer for NoText {
    fn rasterize(&self, _: &TextSource, _: &dyn Control) -> core::Result<GlyphRaster> {
        Err(core::Error {
            class: "text-unavailable".into(),
            message: "Use the separately supervised native text helper.".into(),
        })
    }
}
fn run(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        return Err("Choose a new verification output directory.".into());
    }
    std::fs::create_dir(dir).map_err(|e| e.to_string())?;
    let mut outputs = Vec::new();
    for name in [
        "website-package",
        "ico-default",
        "ico-all-sizes",
        "app-package",
        "contain-not-stretch",
        "circle-clear-corners",
        "transparent-input",
    ] {
        let route = match name {
            "website-package" => Route::Favicon,
            "app-package" => Route::AppIcon,
            _ => Route::ImageToIco,
        };
        let wide = matches!(
            name,
            "website-package" | "app-package" | "contain-not-stretch"
        );
        let (w, h) = if wide { (8, 4) } else { (4, 4) };
        let mut rgba = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                rgba.extend_from_slice(if name == "transparent-input" {
                    &[0, 0, 0, 0]
                } else if wide && x >= 4 {
                    &[0, 0, 255, 255]
                } else {
                    &[255, 0, 0, 255]
                });
            }
        }
        let mut opts = Options::for_route(route);
        opts.shape = if name == "circle-clear-corners" {
            Shape::Circle
        } else {
            Shape::Square
        };
        opts.site_name = "Synthetic".into();
        if name == "ico-all-sizes" {
            opts.sizes = vec![16, 24, 32, 48, 64, 128, 256];
        } else if matches!(name, "contain-not-stretch" | "circle-clear-corners") {
            opts.sizes = vec![32];
        } else if name == "transparent-input" {
            opts.sizes = vec![16];
        }
        let p = core::prepare(
            route,
            Source::Image(Raster::new(w, h, rgba).map_err(|e| e.message)?),
            opts,
            &NoText,
            &|| false,
        )
        .map_err(|e| e.message)?;
        let (bytes, extension) = if route == Route::ImageToIco {
            let mut v = Vec::new();
            p.write_ico(&mut v, &|| false).map_err(|e| e.message)?;
            (v, "ico")
        } else {
            (
                p.write_package(Cursor::new(Vec::new()), &|| false)
                    .map_err(|e| e.message)?
                    .into_inner(),
                "zip",
            )
        };
        let file = format!("{name}.{extension}");
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(&file))
            .map_err(|e| e.to_string())?;
        out.write_all(&bytes).map_err(|e| e.to_string())?;
        outputs.push(serde_json::json!({"case":name,"file":file,"bytes":bytes.len()}));
    }
    let manifest=serde_json::to_vec_pretty(&serde_json::json!({"outputs":outputs,"textAndNativeDecode":"pending separate native helper and importer gates"})).map_err(|e|e.to_string())?;
    std::fs::write(dir.join("manifest.json"), manifest).map_err(|e| e.to_string())?;
    Ok(())
}
fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    if args.len() != 2 {
        eprintln!("Usage: icon-probe NEW_OUTPUT_DIRECTORY");
        std::process::exit(2);
    }
    if let Err(e) = run(Path::new(&args[1])) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
