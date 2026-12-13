//! Validated typed configuration shared by native controls and authenticated automation.
use super::*;

#[derive(serde::Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Configuration {
    width: Option<u32>,
    height: Option<u32>,
    x: Option<u32>,
    y: Option<u32>,
    fit: Option<bool>,
    percent_mode: Option<bool>,
    percent: Option<f64>,
    convert_resize: Option<bool>,
    straighten: Option<bool>,
    degrees: Option<f64>,
    rotation: Option<usize>,
    rotate_flip: Option<usize>,
    vertical: Option<bool>,
    crop_ratio: Option<usize>,
    ratio_width: Option<u32>,
    ratio_height: Option<u32>,
    watermark: Option<String>,
    watermark_size: Option<u32>,
    watermark_margin: Option<u32>,
    watermark_position: Option<usize>,
    watermark_color: Option<[u8; 4]>,
    format: Option<String>,
    quality: Option<u8>,
    webp_lossless: Option<bool>,
    jpeg_background: Option<[u8; 3]>,
    archive: Option<bool>,
    threshold_cutoff: Option<u8>,
    posterize_levels: Option<u16>,
    solarize_cutoff: Option<u8>,
    blur_radius: Option<u8>,
    pixel_block_size: Option<u16>,
    effect_strength: Option<u8>,
    gamma_hundredths: Option<u16>,
    hue_degrees: Option<i16>,
    vignette_size: Option<u8>,
    grain_amount: Option<u8>,
    grain_seed: Option<u32>,
    sketch_strength: Option<u8>,
    halftone_size: Option<u8>,
    shadow_color: Option<[u8; 3]>,
    highlight_color: Option<[u8; 3]>,
    tint_color: Option<[u8; 3]>,
}
impl ImageTools {
    pub fn configure(&mut self, value: serde_json::Value) -> Result<(), String> {
        if self
            .selected
            .is_some_and(|index| !polymath_local_tools::tool_scope::is_enabled(PRESETS[index].id))
        {
            return Err("This image tool was removed from your tool selection.".into());
        }
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        if !value.is_object() || serde_json::to_vec(&value).map_err(|e| e.to_string())?.len() > 8192
        {
            return Err("Image options must be a JSON object of at most 8 KiB.".into());
        }
        let c: Configuration =
            serde_json::from_value(value).map_err(|e| format!("Invalid image option: {e}"))?;
        for (name, value, min, max) in [
            ("width", c.width, 1, 16000),
            ("height", c.height, 1, 16000),
            ("x", c.x, 0, 16000),
            ("y", c.y, 0, 16000),
            ("ratio_width", c.ratio_width, 1, 10000),
            ("ratio_height", c.ratio_height, 1, 10000),
            ("watermark_size", c.watermark_size, 8, 256),
            ("watermark_margin", c.watermark_margin, 0, 1000),
        ] {
            if value.is_some_and(|v| v < min || v > max) {
                return Err(format!("{name} must be between {min} and {max}."));
            }
        }
        for (name, value, max) in [
            ("rotation", c.rotation, 2),
            ("rotate_flip", c.rotate_flip, 2),
            ("crop_ratio", c.crop_ratio, 4),
            ("watermark_position", c.watermark_position, 4),
        ] {
            if value.is_some_and(|v| v > max) {
                return Err(format!("{name} is not a supported choice."));
            }
        }
        if c.percent
            .is_some_and(|v| !v.is_finite() || !(0.1..=1000.0).contains(&v))
        {
            return Err("percent must be between 0.1 and 1000.".into());
        }
        if c.degrees
            .is_some_and(|v| !v.is_finite() || !(-180.0..=180.0).contains(&v))
        {
            return Err("degrees must be between -180 and 180.".into());
        }
        if c.posterize_levels.is_some_and(|v| !(2..=256).contains(&v)) {
            return Err("posterize_levels must be between 2 and 256.".into());
        }
        if c.blur_radius.is_some_and(|v| !(1..=40).contains(&v)) {
            return Err("blur_radius must be between 1 and 40 pixels.".into());
        }
        if c.pixel_block_size.is_some_and(|v| !(2..=80).contains(&v)) {
            return Err("pixel_block_size must be between 2 and 80 pixels.".into());
        }
        if c.effect_strength.is_some_and(|v| v > 100) {
            return Err("effect_strength must be between 0 and 100 percent.".into());
        }
        if c.gamma_hundredths.is_some_and(|v| !(20..=300).contains(&v)) {
            return Err("gamma_hundredths must be between 20 and 300.".into());
        }
        if c.hue_degrees.is_some_and(|v| !(-180..=180).contains(&v)) {
            return Err("hue_degrees must be between -180 and 180.".into());
        }
        if c.vignette_size.is_some_and(|v| !(10..=100).contains(&v)) {
            return Err("vignette_size must be between 10 and 100.".into());
        }
        if c.grain_amount.is_some_and(|v| !(1..=100).contains(&v)) {
            return Err("grain_amount must be between 1 and 100.".into());
        }
        if c.sketch_strength.is_some_and(|v| !(1..=10).contains(&v)) {
            return Err("sketch_strength must be between 1 and 10.".into());
        }
        if c.halftone_size.is_some_and(|v| !(4..=40).contains(&v)) {
            return Err("halftone_size must be between 4 and 40.".into());
        }
        if c.quality.is_some_and(|v| !(1..=100).contains(&v)) {
            return Err("quality must be between 1 and 100.".into());
        }
        if c.watermark.as_ref().is_some_and(|v| {
            v.is_empty() || v.len() > 256 || !v.bytes().all(|b| (32..=126).contains(&b))
        }) {
            return Err("watermark must contain 1–256 printable ASCII bytes.".into());
        }
        let format = match c.format.as_deref() {
            None => None,
            Some("png" | "PNG") => Some(core::OutputFormat::Png),
            Some("jpeg" | "jpg" | "JPEG") => Some(core::OutputFormat::Jpeg),
            Some("webp" | "WebP") => Some(core::OutputFormat::WebP),
            Some("avif" | "AVIF") => Some(core::OutputFormat::Avif),
            _ => return Err("format must be png, jpeg, webp or avif.".into()),
        };
        if let (Some(format), Some(required)) =
            (format, self.selected.and_then(|i| PRESETS[i].format))
        {
            if format != required {
                return Err("This conversion preset has a fixed output format.".into());
            }
        }
        // All validation precedes any mutation; rejected requests preserve options/results.
        macro_rules! apply {($($name:ident),*)=>{$(if let Some(value)=c.$name{self.$name=value;})*};}
        apply!(
            width,
            height,
            x,
            y,
            fit,
            percent_mode,
            percent,
            convert_resize,
            straighten,
            degrees,
            rotation,
            rotate_flip,
            vertical,
            crop_ratio,
            ratio_width,
            ratio_height,
            watermark,
            watermark_size,
            watermark_margin,
            watermark_position,
            watermark_color,
            archive,
            threshold_cutoff,
            posterize_levels,
            solarize_cutoff,
            blur_radius,
            pixel_block_size,
            gamma_hundredths,
            hue_degrees,
            vignette_size,
            grain_amount,
            grain_seed,
            sketch_strength,
            halftone_size,
            shadow_color,
            highlight_color,
            tint_color
        );
        // Synchronize hex drafts even when automation reapplies the same color.
        if c.shadow_color.is_some() {
            self.shadow_hex = color_hex(self.shadow_color);
        }
        if c.highlight_color.is_some() {
            self.highlight_hex = color_hex(self.highlight_color);
        }
        if c.tint_color.is_some() {
            self.tint_hex = color_hex(self.tint_color);
        }
        if let Some(value) = c.effect_strength {
            self.options.effect_strength = value;
        }
        if let Some(format) = format {
            self.options.format = format;
        }
        if let Some(value) = c.quality {
            self.options.jpeg_quality = value;
        }
        if let Some(value) = c.webp_lossless {
            self.options.webp_lossless = value;
        }
        if let Some(value) = c.jpeg_background {
            self.options.jpeg_background = value;
        }
        self.invalidate();
        self.notice = None;
        Ok(())
    }
}
