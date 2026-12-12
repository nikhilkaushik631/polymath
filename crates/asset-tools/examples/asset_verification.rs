//! Verification-only synthetic exporter/resource child. Never part of native UI.
use polymath_asset_tools as core;
use serde_json::{Value, json};
use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
fn save(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut f = OpenOptions::new().create_new(true).write(true).open(path)?;
    f.write_all(bytes)?;
    Ok(())
}
fn request(id: &str, v: Value) -> Result<core::Request, Box<dyn Error>> {
    Ok(core::Request::parse(id, &v)?)
}
fn webp() -> Option<&'static dyn core::WebpEncoder> {
    #[cfg(feature = "native-webp")]
    {
        static ENCODER: core::webp_bridge::NativeWebp = core::webp_bridge::NativeWebp;
        Some(&ENCODER)
    }
    #[cfg(not(feature = "native-webp"))]
    {
        None
    }
}
fn encoded(
    prepared: &core::Prepared,
    format: core::Format,
    path: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    prepared.encode(format, &|| false, &mut file, webp())?;
    Ok(())
}
fn css_scene(css: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let start = css
        .find("data:image/svg+xml;charset=utf-8,")
        .ok_or("No canonical SVG URI")?
        + "data:image/svg+xml;charset=utf-8,".len();
    let end = css[start..].find('"').ok_or("No URI closing quote")? + start;
    let b = css[start..end].as_bytes();
    let mut decoded = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = std::str::from_utf8(b.get(i + 1..i + 3).ok_or("Truncated escape")?)?;
            decoded.push(u8::from_str_radix(hex, 16)?);
            i += 3;
        } else {
            decoded.push(b[i]);
            i += 1;
        }
    }
    Ok(decoded)
}
fn export(out: &Path) -> Result<Value, Box<dyn Error>> {
    if webp().is_none() {
        return Err(
            "Build this verification exporter with native-webp; no codec substitution is allowed."
                .into(),
        );
    }
    fs::create_dir(out)?;
    let fixtures: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/native-geometry-fixtures.json"
    ))?;
    let mut outputs = Vec::new();
    for case in fixtures["cases"]
        .as_array()
        .ok_or("Fixture cases missing")?
    {
        let name = case["name"].as_str().ok_or("Fixture name missing")?;
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("Unexpected synthetic name".into());
        }
        let prepared = core::prepare(
            &request("noise-texture-generator", case["parameters"].clone())?,
            &|| false,
        )?;
        let png = format!("{name}.png");
        let jpg = format!("{name}.jpg");
        encoded(&prepared, core::Format::Png, &out.join(&png))?;
        encoded(&prepared, core::Format::Jpg, &out.join(&jpg))?;
        let mut row = json!({"case":name,"png":png,"jpg":jpg});
        if let Some(css) = &prepared.css {
            let css_name = format!("{name}.css");
            let svg_name = format!("{name}.svg");
            save(&out.join(&css_name), css.as_bytes())?;
            save(&out.join(&svg_name), &css_scene(css)?)?;
            row["css"] = json!(css_name);
            row["svg"] = json!(svg_name);
        }
        outputs.push(row);
    }
    let mut placeholder = Vec::new();
    for (name, color, rgba) in [
        ("placeholder-opaque", "#204060", [32, 64, 96, 255]),
        ("placeholder-alpha", "#1234", [17, 34, 51, 68]),
    ] {
        let prepared = core::prepare(
            &request(
                "placeholder-image",
                json!({"width":32,"height":24,"text":" ","pattern":"none","background":color}),
            )?,
            &|| false,
        )?;
        let mut row = json!({"name":name,"size":[32,24],"rgba":rgba});
        for (key, format) in [
            ("png", core::Format::Png),
            ("jpg", core::Format::Jpg),
            ("webp", core::Format::WebP),
            ("svg", core::Format::Svg),
        ] {
            let file = format!("{name}.{}", format.extension());
            encoded(&prepared, format, &out.join(&file))?;
            row[key] = json!(file);
        }
        let uri = format!("{name}.uri.txt");
        save(&out.join(&uri), prepared.copy_data_uri()?.as_bytes())?;
        row["dataUri"] = json!(uri);
        placeholder.push(row);
    }
    let manifest = json!({"schemaVersion":1,"outputs":outputs,"placeholderSolidOutputs":placeholder,"scope":"Synthetic independent export gate only; no native publication"});
    save(
        &out.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)?.as_bytes(),
    )?;
    Ok(
        json!({"status":"generated","manifest":out.join("manifest.json"),"modeOutputs":14,"placeholderOutputs":2}),
    )
}
struct CancelAfter {
    flag: AtomicBool,
    done: u64,
}
impl core::Control for CancelAfter {
    fn cancelled(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }
    fn progress(&self, done: u64, _: u64) {
        if self.done != 0 && done >= self.done {
            self.flag.store(true, Ordering::Relaxed)
        }
    }
}
fn resource(args: &[String]) -> Result<Value, Box<dyn Error>> {
    let mode = args.first().ok_or("Missing raster mode")?;
    let edge: u32 = args.get(1).ok_or("Missing edge")?.parse()?;
    let cancel: u64 = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(0);
    let request = request(
        "noise-texture-generator",
        json!({"mode":mode,"width":edge,"height":edge,"scale":8}),
    )?;
    let prepared = core::prepare(&request, &|| false)?;
    let control = CancelAfter {
        flag: AtomicBool::new(false),
        done: cancel,
    };
    let output = prepared.full_raster(&control);
    if cancel > 0 {
        return match output {
            Err(e) if e.class == "cancelled" => {
                Ok(json!({"status":"cancelled","mode":mode,"edge":edge}))
            }
            Err(e) => Err(e.into()),
            Ok(_) => Err("Expected active cancellation, but raster finished".into()),
        };
    }
    let raster = output?;
    Ok(json!({"status":"passed","mode":mode,"edge":edge,"rgbaBytes":raster.rgba.len()}))
}
fn codec(args: &[String]) -> Result<Value, Box<dyn Error>> {
    let format = match args.first().map(String::as_str) {
        Some("png") => core::Format::Png,
        Some("jpg") => core::Format::Jpg,
        Some("webp") => core::Format::WebP,
        _ => return Err("Expected png/jpg/webp".into()),
    };
    let edge: u32 = args.get(1).ok_or("Missing edge")?.parse()?;
    let prepared = core::prepare(
        &request(
            "placeholder-image",
            json!({"width":edge,"height":edge,"text":" ","pattern":"none","background":"#1234"}),
        )?,
        &|| false,
    )?;
    prepared.encode(format, &|| false, &mut std::io::sink(), webp())?;
    Ok(json!({"status":"passed","format":format.extension(),"edge":edge}))
}
fn png_pixels(raster: &core::Raster, path: &Path) -> Result<(), Box<dyn Error>> {
    use image::ImageEncoder;
    let file = OpenOptions::new().create_new(true).write(true).open(path)?;
    image::codecs::png::PngEncoder::new(file).write_image(
        &raster.rgba,
        raster.width,
        raster.height,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}
fn rendered_generated_svg(source: &str) -> Result<core::Raster, Box<dyn Error>> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(source, &options)?;
    let mut pix = resvg::tiny_skia::Pixmap::new(240, 240).ok_or("Small pixmap failed")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pix.as_mut(),
    );
    let mut rgba = pix.take();
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha != 0 {
            for channel in &mut pixel[..3] {
                *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    Ok(core::Raster {
        width: 240,
        height: 240,
        rgba,
    })
}
fn grain_export(out: &Path) -> Result<Value, Box<dyn Error>> {
    fs::create_dir(out)?;
    let cases: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/css-noise-independent-scenes.json"
    ))?;
    let mut outputs = Vec::new();
    for case in cases.as_array().ok_or("Missing grain cases")? {
        let name = case["name"].as_str().ok_or("Missing grain name")?;
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("Unexpected synthetic grain name".into());
        }
        for (suffix, color) in [
            ("transparent", "#00000000"),
            ("opaque", "#4D6FFF"),
            ("alpha", "#1234"),
        ] {
            let parameters = json!({"grain":case["grain"],"detail":case["detail"],"strength":case["strength"],"color":color});
            let prepared = core::prepare(
                &request("css-noise-generator", parameters.clone())?,
                &|| false,
            )?;
            let native = prepared.preview(240, &|| false)?;
            let css = prepared.css.as_ref().ok_or("Missing grain CSS")?;
            let tile = String::from_utf8(css_scene(css)?)?;
            let resolved = core::resolve_color(color)?;
            // Reconstruct the CSS paint order independently from the copied tile and
            // the resolved background, without using the prepared native scene tree.
            let at = tile.find('>').ok_or("Missing SVG root")? + 1;
            let background = format!(
                r##"<rect width="240" height="240" fill="#{:02x}{:02x}{:02x}" fill-opacity="{}"/>"##,
                resolved[0],
                resolved[1],
                resolved[2],
                f64::from(resolved[3]) / 255.
            );
            let composed = format!("{}{}{}", &tile[..at], background, &tile[at..]);
            let tile_render = rendered_generated_svg(&tile)?;
            let composed_render = rendered_generated_svg(&composed)?;
            let stem = format!("{name}-{suffix}");
            let native_name = format!("{stem}-native.png");
            let tile_name = format!("{stem}-tile.png");
            let composite_name = format!("{stem}-css-composite.png");
            let css_name = format!("{stem}.css");
            let svg_name = format!("{stem}-tile.svg");
            png_pixels(&native, &out.join(&native_name))?;
            png_pixels(&tile_render, &out.join(&tile_name))?;
            png_pixels(&composed_render, &out.join(&composite_name))?;
            save(&out.join(&css_name), css.as_bytes())?;
            save(&out.join(&svg_name), tile.as_bytes())?;
            outputs.push(json!({"case":name,"background":suffix,"rgba":resolved,"parameters":parameters,
                "preview":native_name,"tile":tile_name,"composite":composite_name,"css":css_name,"svg":svg_name}));
        }
    }
    save(
        &out.join("manifest.json"),
        serde_json::to_string_pretty(&json!({"schemaVersion":1,"outputs":outputs}))?.as_bytes(),
    )?;
    Ok(
        json!({"status":"generated","cases":5,"backgroundsPerCase":3,"manifest":out.join("manifest.json")}),
    )
}
fn run() -> Result<Value, Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str){Some("export")if args.len()==2=>export(&PathBuf::from(&args[1])),Some("grain-export")if args.len()==2=>grain_export(&PathBuf::from(&args[1])),Some("raster")=>resource(&args[1..]),Some("codec")=>codec(&args[1..]),_=>Err("Usage: asset-core-probe export NEW_DIRECTORY | grain-export NEW_DIRECTORY | raster MODE EDGE CANCEL_AFTER | codec FORMAT EDGE".into())}
}
fn main() {
    match run() {
        Ok(value) => println!("{value}"),
        Err(error) => {
            eprintln!("Asset verification failed: {error}");
            std::process::exit(1)
        }
    }
}
