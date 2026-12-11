//! Shared, bounded rendering of generated code artifacts. No file or network access.
//! The same SVG geometry supplies the native preview, PNG and standalone SVG.
use image::ImageEncoder;
use serde_json::Value;

const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;
const MAX_EDGE: u32 = 8192;
const MAX_PIXELS: u64 = 64 * 1024 * 1024;

pub(crate) struct Artifact {
    pub width: u32,
    pub height: u32,
    pub payload: String,
    pub kind: String,
    pub symbology: String,
    pub notes: Vec<String>,
    pub qr_version: Option<u64>,
    pub modules: Option<usize>,
    svg: String,
}

impl Artifact {
    pub(crate) fn parse(source: &str) -> Result<Self, String> {
        if source.len() > MAX_SOURCE_BYTES {
            return Err("The generated code is too large to preview. Shorten the content.".into());
        }
        let value: Value = serde_json::from_str(source)
            .map_err(|_| "Generate the code again before exporting.".to_owned())?;
        let width = dimension(&value, "width")?;
        let height = dimension(&value, "height")?;
        if u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err("Choose a smaller module size before exporting this code.".into());
        }
        let kind = value["kind"].as_str().unwrap_or_default();
        if !matches!(kind, "qr" | "barcode") || value["schemaVersion"].as_u64() != Some(1) {
            return Err("This code result is not supported. Generate it again.".into());
        }
        let svg = value["svg"]
            .as_str()
            .ok_or("The code result has no image.")?;
        validate_svg(svg)?;
        Ok(Self {
            width,
            height,
            payload: value["payload"].as_str().unwrap_or_default().to_owned(),
            kind: kind.to_owned(),
            symbology: value["symbology"].as_str().unwrap_or_default().to_owned(),
            notes: value["notes"]
                .as_array()
                .map(|notes| {
                    notes
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            qr_version: value["qrVersion"].as_u64(),
            modules: value["rows"].as_array().map(Vec::len),
            svg: svg.to_owned(),
        })
    }

    fn tree(&self) -> Result<resvg::usvg::Tree, String> {
        let mut options = resvg::usvg::Options::default();
        // Barcode labels use only the bundled font. No system-font scan or href resolver.
        options.font_family = "Inter".into();
        options
            .fontdb_mut()
            .load_font_data(include_bytes!("../../reader/assets/fonts/Inter-Regular.ttf").to_vec());
        options.fontdb_mut().set_sans_serif_family("Inter");
        options.fontdb_mut().set_monospace_family("Inter");
        options.image_href_resolver = resvg::usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        };
        let tree = resvg::usvg::Tree::from_str(&self.svg, &options)
            .map_err(|_| "Could not render this code. Generate it again.".to_owned())?;
        if (tree.size().width() - self.width as f32).abs() > 0.01
            || (tree.size().height() - self.height as f32).abs() > 0.01
        {
            return Err("The code dimensions do not match its image.".into());
        }
        Ok(tree)
    }

    pub(crate) fn preview(&self, max_side: u32) -> Result<resvg::tiny_skia::Pixmap, String> {
        let max_side = max_side.clamp(32, 1024);
        let scale = (max_side as f32 / self.width.max(self.height) as f32).min(1.0);
        let width = (self.width as f32 * scale).round().max(1.0) as u32;
        let height = (self.height as f32 * scale).round().max(1.0) as u32;
        self.raster(width, height)
    }

    fn raster(&self, width: u32, height: u32) -> Result<resvg::tiny_skia::Pixmap, String> {
        let tree = self.tree()?;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
            .ok_or("Not enough memory for the code image. Choose a smaller module size.")?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(
                width as f32 / self.width as f32,
                height as f32 / self.height as f32,
            ),
            &mut pixmap.as_mut(),
        );
        Ok(pixmap)
    }
}

fn dimension(value: &Value, key: &str) -> Result<u32, String> {
    value[key]
        .as_u64()
        .filter(|v| (1..=u64::from(MAX_EDGE)).contains(v))
        .map(|v| v as u32)
        .ok_or_else(|| "Choose a smaller module size before exporting this code.".into())
}

fn validate_svg(svg: &str) -> Result<(), String> {
    let xml =
        roxmltree::Document::parse(svg).map_err(|_| "The generated code image is invalid.")?;
    if xml.root_element().tag_name().name() != "svg" {
        return Err("The generated code image is invalid.".into());
    }
    for node in xml.descendants().filter(|node| node.is_element()) {
        if !matches!(
            node.tag_name().name(),
            "svg" | "g" | "path" | "rect" | "circle" | "text" | "title" | "desc"
        ) || node.attributes().any(|a| {
            a.name().starts_with("on")
                || matches!(a.name(), "href" | "style")
                || a.value().contains("url(")
        }) {
            return Err("Code images may contain only local shapes and labels.".into());
        }
    }
    Ok(())
}

pub(crate) fn png_bytes(source: &str) -> Result<Vec<u8>, String> {
    let artifact = Artifact::parse(source)?;
    let pixmap = artifact.raster(artifact.width, artifact.height)?;
    // Generated codes always have an opaque background, so premultiplication
    // does not change their bytes. Encode by borrowing, avoiding a second RGBA copy.
    if pixmap.data().chunks_exact(4).any(|pixel| pixel[3] != 255) {
        return Err("Choose an opaque background before exporting the code.".into());
    }
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            pixmap.data(),
            artifact.width,
            artifact.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|error| format!("Could not encode the code image: {error}"))?;
    Ok(bytes)
}

pub(crate) fn svg_bytes(source: &str) -> Result<Vec<u8>, String> {
    let artifact = Artifact::parse(source)?;
    // Outline barcode text with the bundled font so saved SVGs have no font dependency.
    Ok(artifact
        .tree()?
        .to_string(&resvg::usvg::WriteOptions::default())
        .into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_export_rejects_external_resources_and_oversized_dimensions() {
        let source = |svg: &str, width: u32| {
            serde_json::json!({"schemaVersion":1,"kind":"qr","width":width,"height":1,"svg":svg})
                .to_string()
        };
        for svg in [
            "<svg><image href=\"file:///private/file\"/></svg>",
            "<svg><script>1</script></svg>",
            "<svg><rect fill=\"url(file:///private/file)\"/></svg>",
        ] {
            assert!(Artifact::parse(&source(svg, 1)).is_err());
        }
        assert!(Artifact::parse(&source("<svg/>", 8193)).is_err());
    }
}
