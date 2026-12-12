//! Original bounded model; no filesystem, network, clocks or randomness.
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub const MAX_MODEL_BYTES: usize = 65_536;
pub const MAX_TEXT_BYTES: usize = 8192;
pub const MAX_EDGE: u32 = 8000;
pub const MAX_PIXELS: u64 = 64_000_000;
pub const MAX_PREVIEW_EDGE: u32 = 1024;
pub const MAX_INLINE_BYTES: usize = 4 * 1024 * 1024;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Error {
    pub class: &'static str,
    pub message: String,
    pub field: Option<String>,
}
impl Error {
    pub fn invalid(field: &str, message: &str) -> Self {
        Self {
            class: "invalid-options",
            message: message.into(),
            field: Some(field.into()),
        }
    }
    pub fn render(message: &str) -> Self {
        Self {
            class: "render",
            message: message.into(),
            field: None,
        }
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}
pub trait Control {
    fn cancelled(&self) -> bool;
    fn progress(&self, _done: u64, _total: u64) {}
}
impl<F: Fn() -> bool> Control for F {
    fn cancelled(&self) -> bool {
        self()
    }
}
pub fn checkpoint(c: &dyn Control) -> Result<(), Error> {
    if c.cancelled() {
        Err(Error {
            class: "cancelled",
            message: "Asset generation cancelled.".into(),
            field: None,
        })
    } else {
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundMode {
    Solid,
    Linear,
    Radial,
    Mesh,
    Noise,
    Dots,
    Grid,
    Stripes,
    Diagonal,
    Checker,
    Waves,
    Zigzag,
    Triangles,
    Circles,
}
impl BackgroundMode {
    pub fn css(self) -> bool {
        matches!(
            self,
            Self::Solid
                | Self::Linear
                | Self::Radial
                | Self::Dots
                | Self::Grid
                | Self::Stripes
                | Self::Diagonal
                | Self::Checker
        )
    }
    pub fn shuffle(self) -> bool {
        matches!(self, Self::Mesh | Self::Noise | Self::Triangles)
    }
    pub fn weight_active(self) -> bool {
        matches!(
            self,
            Self::Noise
                | Self::Dots
                | Self::Grid
                | Self::Stripes
                | Self::Diagonal
                | Self::Waves
                | Self::Zigzag
                | Self::Circles
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    None,
    Cross,
    Grid,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    #[serde(rename = "PNG")]
    Png,
    #[serde(rename = "JPG")]
    Jpg,
    #[serde(rename = "WebP")]
    WebP,
    #[serde(rename = "SVG")]
    Svg,
}
impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::WebP => "webp",
            Self::Svg => "svg",
        }
    }
    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpg => "image/jpeg",
            Self::WebP => "image/webp",
            Self::Svg => "image/svg+xml",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CssNoiseOptions {
    pub color: String,
    pub grain: u16,
    pub detail: u8,
    pub strength: u8,
}
impl Default for CssNoiseOptions {
    fn default() -> Self {
        Self {
            color: "#4D6FFF".into(),
            grain: 80,
            detail: 3,
            strength: 45,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BackgroundOptions {
    pub mode: BackgroundMode,
    pub width: u32,
    pub height: u32,
    pub colors: Vec<String>,
    pub scale: u16,
    pub weight: u8,
    pub angle: u16,
    pub seed: u64,
}
impl Default for BackgroundOptions {
    fn default() -> Self {
        Self {
            mode: BackgroundMode::Noise,
            width: 1920,
            height: 1080,
            colors: ["#4D6FFF", "#FFD84D", "#FF6B5E", "#111111"]
                .map(String::from)
                .to_vec(),
            scale: 48,
            weight: 30,
            angle: 135,
            seed: 7,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlaceholderOptions {
    pub width: u32,
    pub height: u32,
    pub text: String,
    pub background: String,
    pub foreground: String,
    pub pattern: Pattern,
    pub format: Format,
}
impl Default for PlaceholderOptions {
    fn default() -> Self {
        Self {
            width: 1200,
            height: 630,
            text: String::new(),
            background: "#E5E5E5".into(),
            foreground: "#555555".into(),
            pattern: Pattern::Cross,
            format: Format::Png,
        }
    }
}
#[derive(Debug, Clone)]
pub enum Request {
    CssNoise(CssNoiseOptions),
    Background(BackgroundOptions),
    Placeholder(PlaceholderOptions),
}
impl Request {
    pub fn parse(id: &str, value: &Value) -> Result<Self, Error> {
        // Bounded recursive estimate prevents first allocating an arbitrarily large serialization.
        fn size(v: &Value, depth: usize, n: &mut usize) -> bool {
            if depth > 8 {
                return false;
            }
            *n = n.saturating_add(8);
            match v {
                Value::String(s) => *n = n.saturating_add(s.len().saturating_mul(6)),
                Value::Array(a) => {
                    for v in a {
                        if !size(v, depth + 1, n) {
                            return false;
                        }
                    }
                }
                Value::Object(o) => {
                    for (k, v) in o {
                        *n = n.saturating_add(k.len().saturating_mul(6));
                        if !size(v, depth + 1, n) {
                            return false;
                        }
                    }
                }
                _ => {}
            }
            *n <= MAX_MODEL_BYTES
        }
        if !size(value, 0, &mut 0) {
            return Err(Error::invalid(
                "model",
                "Asset settings exceed the bounded model size.",
            ));
        }
        let parse_error = |_| {
            Error::invalid(
                "model",
                "Use the documented settings, integer values and supported choices.",
            )
        };
        let request = match id {
            "css-noise-generator" => {
                Self::CssNoise(serde_json::from_value(value.clone()).map_err(parse_error)?)
            }
            "noise-texture-generator" => {
                Self::Background(serde_json::from_value(value.clone()).map_err(parse_error)?)
            }
            "placeholder-image" => {
                Self::Placeholder(serde_json::from_value(value.clone()).map_err(parse_error)?)
            }
            _ => return Err(Error::invalid("tool", "Unknown generated-asset tool.")),
        };
        request.validate()?;
        Ok(request)
    }
    pub fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::CssNoise(_) => (240, 240),
            Self::Background(o) => (o.width, o.height),
            Self::Placeholder(o) => (o.width, o.height),
        }
    }
    pub fn validate(&self) -> Result<(), Error> {
        let (w, h) = self.dimensions();
        let min = if matches!(self, Self::Background(_)) {
            16
        } else {
            1
        };
        if !(min..=MAX_EDGE).contains(&w)
            || !(min..=MAX_EDGE).contains(&h)
            || u64::from(w) * u64::from(h) > MAX_PIXELS
        {
            return Err(Error::invalid(
                "dimensions",
                "Dimensions must be supported integers through 8000 pixels and at most 64 million pixels.",
            ));
        }
        match self {
            Self::CssNoise(o) => {
                resolve_color(&o.color)?;
                if !(20..=200).contains(&o.grain)
                    || !(1..=6).contains(&o.detail)
                    || !(5..=100).contains(&o.strength)
                {
                    return Err(Error::invalid(
                        "noise",
                        "Grain must be 20–200, detail 1–6 and strength 5–100%.",
                    ));
                }
            }
            Self::Background(o) => {
                if !(2..=6).contains(&o.colors.len()) {
                    return Err(Error::invalid("colors", "Choose two through six colors."));
                }
                for c in &o.colors {
                    resolve_color(c)?;
                }
                if !(8..=200).contains(&o.scale) || !(5..=100).contains(&o.weight) || o.angle > 360
                {
                    return Err(Error::invalid(
                        "pattern",
                        "Scale must be 8–200, weight 5–100% and angle 0–360°.",
                    ));
                }
            }
            Self::Placeholder(o) => {
                for c in [&o.background, &o.foreground] {
                    if !c.starts_with('#') {
                        return Err(Error::invalid(
                            "color",
                            "Placeholder colors use HEX3, HEX4, HEX6 or HEX8.",
                        ));
                    }
                    resolve_color(c)?;
                }
                if o.text.len() > MAX_TEXT_BYTES
                    || o.text
                        .replace("\r\n", "\n")
                        .replace('\r', "\n")
                        .split('\n')
                        .count()
                        > 64
                    || o.text.chars().any(|c| {
                        !(c == '\n' || c == '\t' || c == '\r' || c >= ' ')
                            || matches!(c, '\u{fffe}' | '\u{ffff}')
                    })
                {
                    return Err(Error::invalid(
                        "text",
                        "Text must fit 8 KiB and 64 lines and contain valid XML text characters.",
                    ));
                }
            }
        }
        Ok(())
    }
}
pub fn resolve_color(value: &str) -> Result<[u8; 4], Error> {
    let s = value.trim();
    if s.len() > 32 || s.is_empty() {
        return Err(Error::invalid(
            "color",
            "Enter a supported HEX or named color.",
        ));
    }
    if let Some(h) = s.strip_prefix('#') {
        if !matches!(h.len(), 3 | 4 | 6 | 8) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::invalid("color", "Use HEX3, HEX4, HEX6 or HEX8."));
        }
    } else if !s.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(Error::invalid(
            "color",
            "Only named colors and HEX colors are accepted; CSS expressions are not supported.",
        ));
    }
    let c: svgtypes::Color = s
        .parse()
        .map_err(|_| Error::invalid("color", "This named or HEX color is not supported."))?;
    Ok([c.red, c.green, c.blue, c.alpha])
}
