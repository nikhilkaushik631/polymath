use crate::{
    Control, MAX_ENTRY_BYTES, MAX_PACKAGE_BYTES, Options, Prepared, Raster, Result, Route, check,
    color, error, raster,
};
use image::ImageEncoder;
use serde::{Deserialize, Serialize};
use std::io::{self, Seek, SeekFrom, Write};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {
    Ordinary,
    Opaque,
    Maskable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryKind {
    Png,
    Ico,
    Manifest,
    Html,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EntrySpec {
    pub path: String,
    pub kind: EntryKind,
    pub edge: Option<u32>,
    pub variant: Variant,
}
fn png_entry(path: impl Into<String>, edge: u32, variant: Variant) -> EntrySpec {
    EntrySpec {
        path: path.into(),
        kind: EntryKind::Png,
        edge: Some(edge),
        variant,
    }
}
pub(crate) fn entries(route: Route, options: &Options) -> Vec<EntrySpec> {
    if route == Route::ImageToIco {
        return vec![EntrySpec {
            path: "favicon.ico".into(),
            kind: EntryKind::Ico,
            edge: options.sizes.iter().copied().max().map(u32::from),
            variant: Variant::Ordinary,
        }];
    }
    if route == Route::AppIcon {
        let mut all = Vec::new();
        for n in [1024, 180, 167, 152, 120, 87, 80, 76, 60, 58, 40, 29, 20] {
            all.push(png_entry(
                format!("ios/AppIcon-{n}.png"),
                n,
                Variant::Opaque,
            ));
        }
        for (name, n) in [
            ("mdpi", 48),
            ("hdpi", 72),
            ("xhdpi", 96),
            ("xxhdpi", 144),
            ("xxxhdpi", 192),
        ] {
            all.push(png_entry(
                format!("android/mipmap-{name}/ic_launcher.png"),
                n,
                Variant::Ordinary,
            ));
        }
        all.push(png_entry(
            "android/play-store-512.png",
            512,
            Variant::Ordinary,
        ));
        return all;
    }
    vec![
        EntrySpec {
            path: "favicon.ico".into(),
            kind: EntryKind::Ico,
            edge: Some(48),
            variant: Variant::Ordinary,
        },
        png_entry("favicon-16x16.png", 16, Variant::Ordinary),
        png_entry("favicon-32x32.png", 32, Variant::Ordinary),
        png_entry("favicon-48x48.png", 48, Variant::Ordinary),
        png_entry("apple-touch-icon.png", 180, Variant::Opaque),
        png_entry("android-chrome-192x192.png", 192, Variant::Ordinary),
        png_entry("android-chrome-512x512.png", 512, Variant::Ordinary),
        png_entry("maskable-512x512.png", 512, Variant::Maskable),
        EntrySpec {
            path: "site.webmanifest".into(),
            kind: EntryKind::Manifest,
            edge: None,
            variant: Variant::Ordinary,
        },
        EntrySpec {
            path: "favicon-snippet.html".into(),
            kind: EntryKind::Html,
            edge: None,
            variant: Variant::Ordinary,
        },
    ]
}
pub(crate) fn manifest(options: &Options) -> Result<String> {
    let rgba = color(&options.background)?;
    let background = if rgba[3] == 255 {
        format!("#{:02X}{:02X}{:02X}", rgba[0], rgba[1], rgba[2])
    } else {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            rgba[0], rgba[1], rgba[2], rgba[3]
        )
    };
    let value = serde_json::json!({"name":options.site_name,"short_name":options.site_name,"display":"standalone","theme_color":background,"background_color":background,"icons":[{"src":"/android-chrome-192x192.png","sizes":"192x192","type":"image/png"},{"src":"/android-chrome-512x512.png","sizes":"512x512","type":"image/png"},{"src":"/maskable-512x512.png","sizes":"512x512","type":"image/png","purpose":"maskable"}]});
    let mut text = serde_json::to_string_pretty(&value)
        .map_err(|_| error("manifest", "Could not serialize the web manifest."))?;
    text.push('\n');
    Ok(text)
}
pub(crate) fn snippet() -> &'static str {
    "<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"48x48\">\n<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"/favicon-32x32.png\">\n<link rel=\"icon\" type=\"image/png\" sizes=\"16x16\" href=\"/favicon-16x16.png\">\n<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">\n<link rel=\"manifest\" href=\"/site.webmanifest\">"
}
struct Budget<'a, W> {
    inner: W,
    position: u64,
    extent: u64,
    limit: u64,
    control: &'a dyn Control,
    exceeded: bool,
}
impl<'a, W> Budget<'a, W> {
    fn new(inner: W, limit: u64, control: &'a dyn Control) -> Self {
        Self {
            inner,
            position: 0,
            extent: 0,
            limit,
            control,
            exceeded: false,
        }
    }
}
impl<W: Write> Write for Budget<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.control.cancelled() {
            return Err(io::Error::other("cancelled"));
        }
        let end = self
            .position
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| io::Error::other("limit"))?;
        if end > self.limit {
            self.exceeded = true;
            return Err(io::Error::other("limit"));
        }
        let wrote = self.inner.write(bytes)?;
        self.position += wrote as u64;
        self.extent = self.extent.max(self.position);
        Ok(wrote)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.control.cancelled() {
            return Err(io::Error::other("cancelled"));
        }
        self.inner.flush()
    }
}
impl<W: Seek> Seek for Budget<'_, W> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        if self.control.cancelled() {
            return Err(io::Error::other("cancelled"));
        }
        let target = match from {
            SeekFrom::Start(n) => i128::from(n),
            SeekFrom::Current(n) => i128::from(self.position) + i128::from(n),
            SeekFrom::End(n) => i128::from(self.extent) + i128::from(n),
        };
        if !(0..=i128::from(self.limit)).contains(&target) {
            self.exceeded = true;
            return Err(io::Error::other("limit"));
        }
        let actual = self.inner.seek(SeekFrom::Start(target as u64))?;
        if actual != target as u64 {
            return Err(io::Error::other("position"));
        }
        self.position = actual;
        Ok(actual)
    }
}
fn failure(control: &dyn Control, limit: bool) -> crate::Error {
    if control.cancelled() {
        error("cancelled", "Icon operation cancelled.")
    } else if limit {
        error(
            "output-limit",
            "Icon output exceeded its bounded byte limit.",
        )
    } else {
        error(
            "write",
            "Could not encode or write the complete icon output.",
        )
    }
}
fn png_bytes(image: &Raster, control: &dyn Control) -> Result<Vec<u8>> {
    check(control)?;
    let mut budget = Budget::new(Vec::new(), MAX_ENTRY_BYTES as u64, control);
    image::codecs::png::PngEncoder::new(&mut budget)
        .write_image(
            &image.rgba,
            image.width,
            image.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|_| failure(control, budget.exceeded))?;
    check(control)?;
    Ok(budget.inner)
}
pub(crate) fn ico(prepared: &Prepared, writer: impl Write, control: &dyn Control) -> Result<()> {
    if prepared.route == Route::AppIcon {
        return Err(error(
            "output-kind",
            "App icon packages do not contain an ICO file.",
        ));
    }
    let mut sizes = if prepared.route == Route::ImageToIco {
        prepared.options.sizes.clone()
    } else {
        vec![16, 32, 48]
    };
    sizes.sort_unstable();
    if sizes.is_empty() {
        return Err(error(
            "no-sizes",
            "Select at least one ICO size before exporting.",
        ));
    }
    check(control)?;
    let mut frames = Vec::new();
    let mut total = 6u32 + 16 * sizes.len() as u32;
    for size in &sizes {
        check(control)?;
        let image = raster::render(
            &prepared.master,
            prepared.source_aspect,
            prepared.text,
            &prepared.options,
            u32::from(*size),
            Variant::Ordinary,
            control,
        )?;
        let png = png_bytes(&image, control)?;
        total = total
            .checked_add(
                u32::try_from(png.len())
                    .map_err(|_| error("output-limit", "ICO frame is too large."))?,
            )
            .ok_or_else(|| error("output-limit", "ICO offsets overflow."))?;
        if total as usize > MAX_ENTRY_BYTES {
            return Err(error("output-limit", "ICO exceeds 8 MiB."));
        }
        frames.push(png);
    }
    let mut out = Budget::new(writer, MAX_ENTRY_BYTES as u64, control);
    let mut header = Vec::with_capacity(6 + 16 * sizes.len());
    header.extend_from_slice(&[0, 0, 1, 0]);
    header.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6u32 + 16 * sizes.len() as u32;
    for (size, frame) in sizes.iter().zip(&frames) {
        let side = if *size == 256 { 0 } else { *size as u8 };
        header.extend_from_slice(&[side, side, 0, 0]);
        header.extend_from_slice(&1u16.to_le_bytes());
        header.extend_from_slice(&32u16.to_le_bytes());
        header.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        header.extend_from_slice(&offset.to_le_bytes());
        offset = offset
            .checked_add(frame.len() as u32)
            .ok_or_else(|| error("output-limit", "ICO offsets overflow."))?;
    }
    out.write_all(&header)
        .map_err(|_| failure(control, out.exceeded))?;
    for frame in frames {
        for chunk in frame.chunks(64 * 1024) {
            out.write_all(chunk)
                .map_err(|_| failure(control, out.exceeded))?;
        }
    }
    out.flush().map_err(|_| failure(control, out.exceeded))?;
    check(control)
}
pub(crate) fn zip<W: Write + Seek>(
    prepared: &Prepared,
    mut writer: W,
    control: &dyn Control,
) -> Result<W> {
    if prepared.route == Route::ImageToIco {
        return Err(error("output-kind", "Use ICO export for this workspace."));
    }
    check(control)?;
    if writer
        .stream_position()
        .map_err(|_| failure(control, false))?
        != 0
    {
        return Err(error(
            "write",
            "Icon archive requires an empty new-output stage.",
        ));
    }
    let budget = Budget::new(writer, MAX_PACKAGE_BYTES, control);
    let mut zip = zip::ZipWriter::new(budget);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(0o644);
    for (index, entry) in prepared.entries.iter().enumerate() {
        check(control)?;
        zip.start_file(&entry.path, options)
            .map_err(|_| failure(control, false))?;
        let bytes = match entry.kind {
            EntryKind::Png => png_bytes(&prepared.render_entry(index, control)?, control)?,
            EntryKind::Ico => {
                let mut out = Vec::new();
                ico(prepared, &mut out, control)?;
                out
            }
            EntryKind::Manifest => prepared
                .manifest
                .as_ref()
                .ok_or_else(|| error("manifest", "Missing manifest."))?
                .as_bytes()
                .to_vec(),
            EntryKind::Html => {
                let mut s = prepared
                    .snippet
                    .as_ref()
                    .ok_or_else(|| error("manifest", "Missing installation markup."))?
                    .clone();
                s.push('\n');
                s.into_bytes()
            }
        };
        for chunk in bytes.chunks(64 * 1024) {
            zip.write_all(chunk).map_err(|_| failure(control, false))?;
        }
    }
    check(control)?;
    let mut budget = zip.finish().map_err(|_| failure(control, false))?;
    budget
        .flush()
        .map_err(|_| failure(control, budget.exceeded))?;
    check(control)?;
    Ok(budget.inner)
}
