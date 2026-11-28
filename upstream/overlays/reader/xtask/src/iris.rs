//! Reproducible local assets and macOS packaging for Iris Reader. No network requests.

use anyhow::{Context, Result, bail};
use std::{fs, path::Path, process::Command};

const APP_ID: &str = "local.iris.reader";

fn run(command: &mut Command) -> Result<()> {
    let status = command.status().context("starting packaging tool")?;
    if !status.success() {
        bail!("packaging tool exited with {status}");
    }
    Ok(())
}

pub fn icons(_args: &[String]) -> Result<()> {
    let root = crate::gates::root();
    let dir = root.join("assets/app-icon");
    let tree = resvg::usvg::Tree::from_data(&fs::read(dir.join("iris-reader.svg"))?, &resvg::usvg::Options::default())?;
    let render = |size: u32, mac: bool, output: &Path| -> Result<Vec<u8>> {
        let mut image = resvg::tiny_skia::Pixmap::new(size, size).context("allocating icon pixels")?;
        let (scale, offset) = if mac { (size as f32 * 824.0 / (1024.0 * 512.0), size as f32 * 100.0 / 1024.0) } else { (size as f32 / 512.0, 0.0) };
        let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(offset, offset);
        resvg::render(&tree, transform, &mut image.as_mut());
        let png = image.encode_png()?;
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(output, &png)?;
        Ok(png)
    };
    render(1024, true, &dir.join("iris-reader-1024.png"))?;
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        render(size, false, &dir.join(format!("hicolor/{size}x{size}/apps/{APP_ID}.png")))?;
    }
    let scalable = dir.join("hicolor/scalable/apps");
    fs::create_dir_all(&scalable)?;
    fs::copy(dir.join("iris-reader.svg"), scalable.join(format!("{APP_ID}.svg")))?;

    let work = root.join("target/iris-icons");
    fs::create_dir_all(&work)?;
    let sizes = [16_u32, 24, 32, 48, 64, 128, 256];
    let mut images = Vec::new();
    for size in sizes {
        images.push(render(size, false, &work.join(format!("{size}.png")))?);
    }
    let mut ico = Vec::new();
    ico.extend_from_slice(&[0, 0, 1, 0]);
    ico.extend_from_slice(&u16::try_from(images.len())?.to_le_bytes());
    let mut offset = u32::try_from(6 + 16 * images.len())?;
    for (size, image) in sizes.into_iter().zip(&images) {
        // ICO stores 256-pixel dimensions as zero.
        let dimension = u8::try_from(size % 256)?;
        ico.extend_from_slice(&[dimension, dimension, 0, 0, 1, 0, 32, 0]);
        let len = u32::try_from(image.len())?;
        ico.extend_from_slice(&len.to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset = offset.checked_add(len).context("icon file exceeds its format's size limit")?;
    }
    for image in images {
        ico.extend_from_slice(&image);
    }
    fs::write(dir.join("iris-reader.ico"), ico)?;
    if cfg!(target_os = "macos") {
        let set = work.join("IrisReader.iconset");
        fs::create_dir_all(&set)?;
        for size in [16, 32, 128, 256, 512] {
            render(size, true, &set.join(format!("icon_{size}x{size}.png")))?;
            render(size * 2, true, &set.join(format!("icon_{size}x{size}@2x.png")))?;
        }
        run(Command::new("iconutil").arg("-c").arg("icns").arg("-o").arg(dir.join("iris-reader.icns")).arg(set))?;
    }
    println!("Iris Reader icons: {}", dir.display());
    Ok(())
}

pub fn bundle(_args: &[String]) -> Result<()> {
    if !cfg!(target_os = "macos") {
        bail!("iris-bundle requires macOS");
    }
    let root = crate::gates::root();
    let target = std::env::var_os("CARGO_TARGET_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| root.join("target"));
    let binary = target.join("release/iris-reader");
    if !binary.is_file() {
        bail!("build the app first: cargo build --release -p iris-reader -p iris-reader-cli");
    }
    let models = root.join("assets/models");
    for file in ["text-detection.rten", "text-recognition.rten", "ATTRIBUTION.txt"] {
        if !models.join(file).is_file() {
            bail!("OCR models missing; fetch them during setup with cargo xtask models");
        }
    }
    let app = root.join("dist/Iris Reader.app");
    let macos = app.join("Contents/MacOS");
    let resources = app.join("Contents/Resources");
    fs::create_dir_all(&macos)?;
    fs::create_dir_all(resources.join("models"))?;
    fs::copy(binary, macos.join("Iris Reader"))?;
    fs::copy(root.join("assets/app-icon/iris-reader.icns"), resources.join("IrisReader.icns"))?;
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md"] {
        fs::copy(root.join(name), resources.join(name))?;
    }
    for entry in fs::read_dir(&models)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_none_or(|ext| ext != "part") {
            fs::copy(entry.path(), resources.join("models").join(entry.file_name()))?;
        }
    }
    let manifest: toml::Value = toml::from_str(&fs::read_to_string(root.join("Cargo.toml"))?)?;
    let version = manifest
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .context("workspace version")?;
    let plist = fs::read_to_string(root.join("packaging/macos/Info.plist.in"))?
        .replace("@VERSION@", version)
        .replace("@SHORT_VERSION@", version.split('-').next().unwrap_or(version))
        .replace("@BUILD_SHA@", "local");
    fs::write(app.join("Contents/Info.plist"), plist)?;
    fs::write(app.join("Contents/PkgInfo"), b"APPL????")?;
    run(Command::new("plutil").arg("-lint").arg(app.join("Contents/Info.plist")))?;
    for path in [macos.join("Iris Reader"), app.clone()] {
        run(Command::new("codesign")
            .args(["--force", "--sign", "-", "--timestamp=none", "--options", "runtime", "--entitlements"])
            .arg(root.join("packaging/macos/entitlements.plist"))
            .arg(path))?;
    }
    run(Command::new("codesign").args(["--verify", "--strict", "--deep"]).arg(&app))?;
    println!("Open {}", app.display());
    Ok(())
}
