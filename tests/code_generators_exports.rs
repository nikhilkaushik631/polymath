//! Export the real core/host results for an independent barcode decoder.
#![allow(dead_code)]
#[path = "../src/utilities_code_export.rs"]
mod utilities_code_export;

use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let fixture = PathBuf::from(args.next().ok_or("Missing fixture path")?);
    let destination = PathBuf::from(args.next().ok_or("Missing output directory")?);
    fs::create_dir(&destination)?;
    let catalogue: serde_json::Value = serde_json::from_slice(&fs::read(fixture)?)?;
    let cases = catalogue["cases"].as_array().ok_or("Missing cases")?;
    if cases.len() > 128 {
        return Err("Fixture bound exceeded".into());
    }
    let mut records = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().ok_or("Missing ID")?;
        let parameters: polymath_local_tools::Parameters =
            serde_json::from_value(case["parameters"].clone())?;
        let output = polymath_local_tools::run(
            id,
            case["input"].as_str().ok_or("Missing input")?,
            &parameters,
        )?;
        let png = utilities_code_export::png_bytes(&output.text)?;
        let svg = utilities_code_export::svg_bytes(&output.text)?;
        fs::write(destination.join(format!("{index:03}.png")), &png)?;
        fs::write(destination.join(format!("{index:03}.svg")), &svg)?;
        // No system fonts: exported SVG must remain self-contained after sharing.
        let tree = resvg::usvg::Tree::from_data(&svg, &resvg::usvg::Options::default())?;
        let size = tree.size().to_int_size();
        let mut pixels = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
            .ok_or("SVG raster allocation")?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::identity(),
            &mut pixels.as_mut(),
        );
        pixels.save_png(destination.join(format!("{index:03}-svg.png")))?;
        let value: serde_json::Value = serde_json::from_str(&output.text)?;
        for (pointer, expected) in case["expected"]["fields"]
            .as_object()
            .ok_or("Missing expectations")?
        {
            if value.pointer(pointer) != Some(expected) {
                return Err(format!("Case {index} {id} differs at {pointer}").into());
            }
        }
        records.push(
            serde_json::json!({"case":index,"id":id,"width":size.width(),"height":size.height(),
            "payload":value["payload"],"pngBytes":png.len(),"svgBytes":svg.len()}),
        );
    }
    fs::write(
        destination.join("exports.json"),
        serde_json::to_vec_pretty(&records)?,
    )?;
    println!("Exported {} independently specified cases", records.len());
    Ok(())
}
