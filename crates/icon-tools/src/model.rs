use crate::{Result, error};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Favicon,
    ImageToIco,
    TextFavicon,
    AppIcon,
}
impl Route {
    pub fn parse(id: &str) -> Result<Self> {
        match id {
            "favicon-generator" => Ok(Self::Favicon),
            "image-to-ico" => Ok(Self::ImageToIco),
            "text-favicon" => Ok(Self::TextFavicon),
            "app-icon-generator" => Ok(Self::AppIcon),
            _ => Err(error("route", "Unknown icon workspace.")),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Favicon => "favicon-generator",
            Self::ImageToIco => "image-to-ico",
            Self::TextFavicon => "text-favicon",
            Self::AppIcon => "app-icon-generator",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Square,
    Rounded,
    Circle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Options {
    pub shape: Shape,
    pub padding_percent: u8,
    pub fill_background: bool,
    pub background: String,
    pub site_name: String,
    pub sizes: Vec<u16>,
}
impl Options {
    pub fn for_route(route: Route) -> Self {
        Self {
            shape: Shape::Rounded,
            padding_percent: if route == Route::TextFavicon { 6 } else { 0 },
            fill_background: false,
            background: "#FFD84D".into(),
            site_name: "My site".into(),
            sizes: vec![16, 32, 48],
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.padding_percent > 30 {
            return Err(error(
                "padding",
                "Padding must be an integer from 0 to 30 percent.",
            ));
        }
        color(&self.background)?;
        if self.site_name.len() > 256 || self.site_name.chars().any(char::is_control) {
            return Err(error(
                "site-name",
                "Site name must be at most 256 UTF-8 bytes without control characters.",
            ));
        }
        if self.sizes.len() > 7
            || self
                .sizes
                .iter()
                .any(|s| ![16, 24, 32, 48, 64, 128, 256].contains(s))
        {
            return Err(error(
                "sizes",
                "Choose ICO sizes from 16, 24, 32, 48, 64, 128 and 256.",
            ));
        }
        let mut unique = self.sizes.clone();
        unique.sort_unstable();
        unique.dedup();
        if unique.len() != self.sizes.len() {
            return Err(error("sizes", "ICO sizes must not contain duplicates."));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextSource {
    pub text: String,
    pub weight: u16,
    pub color: String,
}
impl Default for TextSource {
    fn default() -> Self {
        Self {
            text: "E".into(),
            weight: 800,
            color: "#111111".into(),
        }
    }
}
impl TextSource {
    pub fn validate(&self) -> Result<()> {
        if self.text.trim().is_empty()
            || self.text.len() > 256
            || self.text.chars().any(char::is_control)
            || self.text.graphemes(true).count() > 4
        {
            return Err(error(
                "text",
                "Use one to four grapheme clusters, at most 256 UTF-8 bytes, without control characters.",
            ));
        }
        if ![400, 500, 600, 700, 800, 900].contains(&self.weight) {
            return Err(error(
                "weight",
                "Text weight must be 400, 500, 600, 700, 800 or 900.",
            ));
        }
        color(&self.color)?;
        Ok(())
    }
}
pub fn color(source: &str) -> Result<[u8; 4]> {
    let raw = source
        .strip_prefix('#')
        .ok_or_else(|| error("color", "Use a hexadecimal color beginning with #."))?;
    fn digit(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let mut out = [0, 0, 0, 255];
    let bytes = raw.as_bytes();
    let bad = || error("color", "Use #RGB, #RGBA, #RRGGBB or #RRGGBBAA.");
    match bytes.len() {
        3 | 4 => {
            for (i, b) in bytes.iter().enumerate() {
                out[i] = digit(*b).ok_or_else(bad)? * 17;
            }
        }
        6 | 8 => {
            for (i, p) in bytes.chunks_exact(2).enumerate() {
                out[i] = digit(p[0]).ok_or_else(bad)? * 16 + digit(p[1]).ok_or_else(bad)?;
            }
        }
        _ => return Err(bad()),
    }
    Ok(out)
}
