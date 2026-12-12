//! Bounded, deterministic asset previews. Native full-size export is a separate workflow.
use crate::{MAX_OUTPUT_BYTES, Output, Parameters, Tool};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::ImageEncoder;
use polymath_asset_tools::{BackgroundOptions, CssNoiseOptions, PlaceholderOptions, Request};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

const MAX_INPUT: usize = polymath_asset_tools::MAX_MODEL_BYTES;
const MAX_PNG: usize = MAX_OUTPUT_BYTES / 4 * 3;
const OUTPUT_ERROR: &str = "The asset preview result exceeds 4 MiB. Choose a smaller previewEdge or shorten placeholder text.";

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "css-noise-generator",
        name: "CSS Noise Generator",
        category: "Design",
        description: "Build a grain overlay with a rendered preview and matching CSS.",
        input_label: "Asset preview settings (JSON)",
        input_hint: r##"{"options":{"color":"#4D6FFF","grain":80,"detail":3,"strength":45},"previewEdge":128}"##,
        fields: &[],
    },
    Tool {
        id: "noise-texture-generator",
        name: "Noise Texture Generator",
        category: "Design",
        description: "Create fourteen background styles with colors, geometry and a repeatable texture seed.",
        input_label: "Asset preview settings (JSON)",
        input_hint: r##"{"options":{"mode":"noise","width":1920,"height":1080,"seed":7},"previewEdge":128}"##,
        fields: &[],
    },
    Tool {
        id: "placeholder-image",
        name: "Placeholder Image Generator",
        category: "Design",
        description: "Create sized placeholder artwork with fitted text, patterns and outlined SVG.",
        input_label: "Asset preview settings (JSON)",
        input_hint: r##"{"options":{"width":1200,"height":630,"text":"Preview","pattern":"cross","format":"PNG"},"previewEdge":128}"##,
        fields: &[],
    },
];

fn preview_default() -> u32 {
    128
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Envelope<T> {
    #[serde(default)]
    options: T,
    #[serde(default = "preview_default")]
    preview_edge: u32,
}

fn parse<T: DeserializeOwned + Serialize + Default>(input: &str) -> Result<(Value, u32), String> {
    // Deserialize typed options first: duplicate keys must not disappear through Value.
    let envelope: Envelope<T> = serde_json::from_str(input).map_err(|_| {
        "Use an object with options and previewEdge; settings must have unique documented keys and supported values.".to_owned()
    })?;
    let options = serde_json::to_value(envelope.options)
        .map_err(|_| "Unable to normalize asset settings.".to_owned())?;
    Ok((options, envelope.preview_edge))
}

struct BoundedPng(Vec<u8>);
impl Write for BoundedPng {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.0.len().saturating_add(bytes.len()) > MAX_PNG {
            return Err(io::Error::other(OUTPUT_ERROR));
        }
        self.0
            .try_reserve(bytes.len())
            .map_err(|_| io::Error::other("Not enough memory for the preview."))?;
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if !params.is_empty() {
        return Err("Asset options belong in the JSON preview request.".into());
    }
    if input.len() > MAX_INPUT {
        return Err("Asset preview settings exceed the 64 KiB input budget.".into());
    }
    let (options, edge) = match id {
        "css-noise-generator" => parse::<CssNoiseOptions>(input)?,
        "noise-texture-generator" => parse::<BackgroundOptions>(input)?,
        "placeholder-image" => parse::<PlaceholderOptions>(input)?,
        _ => return Err("This asset tool is unavailable.".into()),
    };
    if !(1..=polymath_asset_tools::MAX_PREVIEW_EDGE).contains(&edge) {
        return Err("previewEdge must be an integer from 1 through 1024.".into());
    }
    let request =
        Request::parse(id, &options).map_err(|e| format!("{}: {}", e.class, e.message))?;
    let requested_format = match &request {
        Request::CssNoise(_) => Some("CSS"),
        Request::Background(_) => None,
        Request::Placeholder(o) => Some(match o.format {
            polymath_asset_tools::Format::Png => "PNG",
            polymath_asset_tools::Format::Jpg => "JPG",
            polymath_asset_tools::Format::WebP => "WebP",
            polymath_asset_tools::Format::Svg => "SVG",
        }),
    };
    let control = || false;
    let prepared = polymath_asset_tools::prepare(&request, &control)
        .map_err(|e| format!("{}: {}", e.class, e.message))?;
    let raster = prepared
        .preview(edge, &control)
        .map_err(|e| format!("{}: {}", e.class, e.message))?;
    let mut png = BoundedPng(Vec::new());
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(
            &raster.rgba,
            raster.width,
            raster.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|_| OUTPUT_ERROR.to_owned())?;
    let svg_data_uri = if prepared.svg.is_some() {
        Some(
            prepared
                .copy_data_uri()
                .map_err(|_| OUTPUT_ERROR.to_owned())?,
        )
    } else {
        None
    };
    let output = json!({
        "tool": id,
        "operation": "preview",
        "width": prepared.width,
        "height": prepared.height,
        "options": options,
        "requestedFormat": requested_format,
        "preview": {
            "format": "PNG",
            "mime": "image/png",
            "width": raster.width,
            "height": raster.height,
            "alpha": "straight",
            "jpegMatteApplied": false,
            "rgbaSha256": format!("{:x}", Sha256::digest(&raster.rgba)),
            "bytesBase64": STANDARD.encode(&png.0),
        },
        "css": prepared.css,
        "svg": prepared.svg,
        "svgDataUri": svg_data_uri,
        "notes": prepared.notes,
    });
    // Includes Base64 expansion, escaped vector text, metadata and JSON whitespace.
    Output::json(&output).map_err(|_| OUTPUT_ERROR.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_png_budget_rejects_before_base64_expansion() {
        let mut writer = BoundedPng(Vec::new());
        writer.write_all(&vec![0; MAX_PNG]).unwrap();
        assert!(writer.write_all(&[1]).is_err());
        assert_eq!(writer.0.len(), MAX_PNG);
        assert!(STANDARD.encode(&writer.0).len() <= MAX_OUTPUT_BYTES);
    }

    #[test]
    fn final_serialized_budget_counts_escaped_vector_text_and_metadata() {
        let value = json!({"svg": "\"".repeat(MAX_OUTPUT_BYTES / 2), "preview": {"format":"PNG"}});
        assert!(Output::json(&value).is_err());
        assert!(OUTPUT_ERROR.contains("previewEdge"));
    }
}
