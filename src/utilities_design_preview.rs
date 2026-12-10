//! Generated Design previews, independent of window or native-child ownership.
//!
//! Build once after a successful result (and again on width/theme changes), then
//! let the host own clipping, focus and overlays. Long previews scroll inside
//! their fixed native viewport. Never load this as
//! imported user HTML: real demo buttons and exact CSS must be retained.
use crate::ui_kit;
use egui::{Color32, RichText, Stroke, Vec2};
use polymath_local_tools::{self as core, Output, Parameters};
use serde::Deserialize;

const MAX_CSS_BYTES: usize = 64 * 1024;
const MAX_HTML_BYTES: usize = 96 * 1024;
const MAX_PALETTE_BYTES: usize = 16 * 1024;
const MAX_PREVIEW_HEIGHT: f32 = 1280.0;
const CSS_IDS: &[&str] = &[
    "css-blob-generator",
    "css-pattern-generator",
    "mesh-gradient-generator",
    "css-button-generator",
    "glassmorphism-generator",
    "neumorphism-generator",
    "neo-brutalism-generator",
];

pub(crate) enum Preview {
    Palette(Palette),
    Html(HtmlPreview),
}

pub(crate) struct HtmlPreview {
    pub html: String,
    /// CSS-pixel content dimensions; the child scrolls within its fixed host stage.
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Palette {
    mode: String,
    base: String,
    seed: Option<String>,
    colors: Vec<Swatch>,
}

#[derive(Clone, Debug)]
struct Swatch {
    hex: String,
    rgb: [u8; 3],
    hsl: [f64; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPalette {
    mode: String,
    base: String,
    seed: Option<String>,
    colors: Vec<RawSwatch>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSwatch {
    hex: String,
    rgb: [u8; 3],
    hsl: [f64; 3],
}

pub(crate) fn supported(id: &str) -> bool {
    id == "palette-generator" || CSS_IDS.contains(&id)
}

/// Recompute the small pure operation and require the exact completed output.
/// This generic Output cannot otherwise prove which tool/options produced it.
/// No files, clipboard, webview, network or application preferences are touched.
pub(crate) fn prepare(
    id: &str,
    input: &str,
    parameters: &Parameters,
    result: &Output,
    width: f32,
    dark: bool,
) -> Result<Preview, String> {
    if !supported(id) {
        return Err("This tool has no Design preview.".into());
    }
    let verified = core::run(id, input, parameters)?;
    if &verified != result {
        return Err("Run the tool again before previewing its current options.".into());
    }
    from_verified(id, result, width, dark)
}

fn from_verified(id: &str, result: &Output, width: f32, dark: bool) -> Result<Preview, String> {
    if id == "palette-generator" {
        if result.extension != "json" {
            return Err("Palette preview requires JSON output.".into());
        }
        return parse_palette(&result.text).map(Preview::Palette);
    }
    if !CSS_IDS.contains(&id) || result.extension != "css" {
        return Err("CSS preview requires a supported Design generator.".into());
    }
    css_document(id, &result.text, width, dark).map(Preview::Html)
}

fn canonical_hex(raw: &str) -> Option<[u8; 3]> {
    let bytes = raw.as_bytes();
    if bytes.len() != 7
        || bytes[0] != b'#'
        || !bytes[1..]
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    {
        return None;
    }
    Some([
        u8::from_str_radix(&raw[1..3], 16).ok()?,
        u8::from_str_radix(&raw[3..5], 16).ok()?,
        u8::from_str_radix(&raw[5..7], 16).ok()?,
    ])
}

fn expected_hsl(color: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = color.map(|value| f64::from(value) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.0;
    if delta == 0.0 {
        return [0.0, 0.0, light * 100.0];
    }
    let hue = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    } * 60.0;
    [
        hue,
        delta / (1.0 - (2.0 * light - 1.0).abs()) * 100.0,
        light * 100.0,
    ]
}

pub(crate) fn parse_palette(text: &str) -> Result<Palette, String> {
    if text.len() > MAX_PALETTE_BYTES {
        return Err("Palette preview exceeds 16 KiB.".into());
    }
    let raw: RawPalette =
        serde_json::from_str(text).map_err(|_| "Palette JSON has an invalid schema.")?;
    if canonical_hex(&raw.base).is_none() {
        return Err("Palette base is not canonical HEX.".into());
    }
    let count = raw.colors.len();
    let valid_count = match raw.mode.as_str() {
        "Complementary" => count == 2,
        "Triadic" => count == 3,
        "Analogous" | "Monochrome" => count == 5,
        "Seeded" => (2..=12).contains(&count),
        _ => false,
    };
    if !valid_count {
        return Err("Palette mode or color count is invalid.".into());
    }
    if raw.mode == "Seeded" {
        let seed = raw
            .seed
            .as_deref()
            .ok_or("Seeded palette is missing its seed.")?;
        let value = seed
            .parse::<u64>()
            .map_err(|_| "Palette seed is invalid.")?;
        if seed != value.to_string() {
            return Err("Palette seed is not canonical.".into());
        }
    } else if raw.seed.is_some() {
        return Err("Only a seeded palette can contain a seed.".into());
    }
    let mut colors = Vec::with_capacity(count);
    for color in raw.colors {
        if canonical_hex(&color.hex) != Some(color.rgb) {
            return Err("Palette HEX and RGB values disagree.".into());
        }
        if !color.hsl.iter().all(|v| v.is_finite())
            || !(0.0..360.0).contains(&color.hsl[0])
            || !(0.0..=100.0).contains(&color.hsl[1])
            || !(0.0..=100.0).contains(&color.hsl[2])
            || color
                .hsl
                .iter()
                .zip(expected_hsl(color.rgb))
                .any(|(actual, expected)| (actual - expected).abs() > 0.000_000_51)
        {
            return Err("Palette HSL values are invalid or disagree with RGB.".into());
        }
        colors.push(Swatch {
            hex: color.hex,
            rgb: color.rgb,
            hsl: color.hsl,
        });
    }
    let base_index = match raw.mode.as_str() {
        "Complementary" | "Triadic" | "Seeded" => Some(0),
        "Analogous" => Some(2),
        _ => None,
    };
    if base_index.is_some_and(|index| colors[index].hex != raw.base) {
        return Err("Palette base is not in its declared position.".into());
    }
    Ok(Palette {
        mode: raw.mode,
        base: raw.base,
        seed: raw.seed,
        colors,
    })
}

/// Native swatches have textual equivalents and no independent scrolling surface.
/// Selection/copy uses ordinary egui labels; colors never become application buttons.
pub(crate) fn show_palette(ui: &mut egui::Ui, palette: &Palette, dark: bool) {
    let chrome = ui_kit::chrome(dark);
    ui.label(RichText::new(format!("{} · Base {}", palette.mode, palette.base)).color(chrome.ink));
    if let Some(seed) = &palette.seed {
        ui.label(
            RichText::new(format!("Seed {seed} · Reproducible color choices"))
                .small()
                .color(chrome.muted),
        );
    }
    ui.add_space(8.0);
    let available = ui.available_width().max(1.0);
    let columns = ((available / 132.0).floor() as usize).clamp(1, 6);
    let gap = 12.0;
    let width = ((available - gap * (columns - 1) as f32) / columns as f32).max(1.0);
    for (row, chunk) in palette.colors.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (column, swatch) in chunk.iter().enumerate() {
                ui.allocate_ui_with_layout(
                    Vec2::new(width, 120.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(width);
                        let index = row * columns + column + 1;
                        ui.label(
                            RichText::new(format!("Color {index}"))
                                .small()
                                .color(chrome.muted),
                        );
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(width, 48.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            6,
                            Color32::from_rgb(swatch.rgb[0], swatch.rgb[1], swatch.rgb[2]),
                        );
                        ui.painter().rect_stroke(
                            rect,
                            6,
                            Stroke::new(1.0, chrome.line),
                            egui::StrokeKind::Inside,
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Label,
                                true,
                                format!("Color {index}: {}", swatch.hex),
                            )
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(&swatch.hex).monospace().color(chrome.ink),
                            )
                            .selectable(true),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "RGB {}, {}, {}",
                                    swatch.rgb[0], swatch.rgb[1], swatch.rgb[2]
                                ))
                                .small()
                                .color(chrome.muted),
                            )
                            .wrap()
                            .selectable(true),
                        );
                        response.on_hover_text(format!(
                            "HSL {:.2}°, {:.2}%, {:.2}%",
                            swatch.hsl[0], swatch.hsl[1], swatch.hsl[2]
                        ));
                    },
                );
            }
        });
        ui.add_space(8.0);
    }
}

fn theme_hex(color: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
}
fn fmt(value: f32) -> String {
    format!("{value:.4}")
}

fn validate_css(css: &str) -> Result<(), String> {
    if css.is_empty() || css.len() > MAX_CSS_BYTES || !css.ends_with('\n') {
        return Err("Generated CSS is empty, oversized or incomplete.".into());
    }
    // All core-generated declarations use this small alphabet. In particular,
    // markup, escapes, comments, quoted URLs and arbitrary imported resources fail.
    if !css
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" #-.%{}():;,@/\n".contains(&b))
    {
        return Err("Generated CSS contains unsupported characters.".into());
    }
    let lower = css.to_ascii_lowercase();
    if ["url(", "@import", "expression(", "@font-face"]
        .iter()
        .any(|word| lower.contains(word))
    {
        return Err("Preview CSS cannot reference resources or executable expressions.".into());
    }
    Ok(())
}

/// Extract a known generated rule body to demonstrate a state with identical
/// declarations. The original export stylesheet remains embedded verbatim once.
fn rule_body<'a>(css: &'a str, selector: &str) -> Result<&'a str, String> {
    let marker = format!("{selector} {{\n");
    let mut matches = css
        .match_indices(&marker)
        .filter(|(position, _)| *position == 0 || css.as_bytes()[*position - 1] == b'\n');
    let start = matches
        .next()
        .ok_or("Expected generated CSS rule is missing.")?
        .0
        + marker.len();
    if matches.next().is_some() {
        return Err("Generated CSS has duplicate state rules.".into());
    }
    let end = css[start..]
        .find("}\n")
        .ok_or("Generated CSS rule is incomplete.")?
        + start;
    let body = &css[start..end];
    if body.contains('{') || body.contains('}') {
        return Err("Nested CSS cannot be used as a demo state.".into());
    }
    Ok(body)
}
fn alias(css: &str, selector: &str, demo_selector: &str) -> Result<String, String> {
    Ok(format!(
        "{demo_selector} {{\n{}}}\n",
        rule_body(css, selector)?
    ))
}
fn declaration<'a>(css: &'a str, name: &str) -> Result<&'a str, String> {
    let marker = format!("  {name}: ");
    let start = css
        .find(&marker)
        .ok_or("Generated CSS dimension is missing.")?
        + marker.len();
    let end = css[start..]
        .find(';')
        .ok_or("Generated CSS declaration is incomplete.")?
        + start;
    Ok(&css[start..end])
}
fn pixels(css: &str, name: &str, min: f32, max: f32) -> Result<f32, String> {
    let value = declaration(css, name)?
        .strip_suffix("px")
        .ok_or("Expected generated pixel dimension.")?
        .parse::<f32>()
        .map_err(|_| "Invalid generated pixel dimension.")?;
    if !value.is_finite() || value < min || value > max {
        return Err("Generated preview dimension is outside bounds.".into());
    }
    Ok(value)
}

fn css_document(id: &str, css: &str, width: f32, dark: bool) -> Result<HtmlPreview, String> {
    if !CSS_IDS.contains(&id) {
        return Err("Unsupported Design CSS preview.".into());
    }
    validate_css(css)?;
    if !width.is_finite() || !(160.0..=2048.0).contains(&width) {
        return Err("Preview width must be 160–2048 CSS pixels.".into());
    }
    // A 320px layout scales as one surface at exceptionally narrow host widths;
    // the generated CSS geometry remains intact; taller content scrolls vertically.
    let layout_width = width.max(320.0).min(1024.0);
    let scale = (width / layout_width).min(1.0);
    let mut extra = String::new();
    let (title, note, markup, layout_height) = match id {
        "css-blob-generator" => {
            let w = pixels(css, "width", 32.0, 1024.0)?;
            let h = pixels(css, "height", 32.0, 1024.0)?;
            let factor = ((layout_width - 48.0) / w).min(280.0 / h).min(1.0);
            // Fit the unchanged generated element as a single vector viewport.
            // A fixed 280px shape can exceed the host's resizable result pane;
            // flex leaves its actual remaining height after wrapping labels.
            extra.push_str(&format!(r#"
body {{ min-height:0; }}
.preview-root.demo-fit-viewport {{ width:100%; height:100vh; min-height:180px; transform:none; display:flex; flex-direction:column; }}
.demo-fit-viewport > .demo-title,.demo-fit-viewport > .demo-note {{ flex-shrink:0; }}
.demo-fit-stage {{ display:flex; align-items:center; justify-content:center; flex:1 1 0; min-height:32px; margin:0 0 12px; }}
.demo-fit-stage svg {{ display:block; width:100%; height:100%; max-width:{w}px; max-height:{h}px; }}
.demo-fit-viewport > .demo-note:last-child {{ margin-bottom:0; }}
"#));
            let markup = format!("<div class=\"demo-fit-stage\"><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" preserveAspectRatio=\"xMidYMid meet\" role=\"img\" aria-label=\"Generated organic shape\"><foreignObject width=\"{}\" height=\"{}\"><div xmlns=\"http://www.w3.org/1999/xhtml\" class=\"polymath-blob\"></div></foreignObject></svg></div><p class=\"demo-note\">{} × {} CSS px · Fitted preview</p>", fmt(w),fmt(h),fmt(w),fmt(h),fmt(w),fmt(h));
            ("Organic rounded shape", "Elliptical corners use the exported CSS normalization.", markup, h * factor + 140.0)
        }
        "css-pattern-generator" => ("Repeating pattern", "The pattern is rendered from the exported CSS at its stated pixel pitch.", "<div class=\"polymath-pattern demo-field\" aria-label=\"Generated repeating pattern\"></div>".into(), 340.0),
        "mesh-gradient-generator" => ("Layered mesh", "The first supplied radial layer is frontmost, over the opaque base.", "<div class=\"polymath-mesh demo-field\" aria-label=\"Generated layered radial background\"></div>".into(), 340.0),
        "css-button-generator" => {
            extra.push_str(&alias(css, ".polymath-button:hover:not(:disabled)", ".polymath-button.demo-hover")?);
            extra.push_str(&alias(css, ".polymath-button:focus-visible", ".polymath-button.demo-focus")?);
            let markup = "<div class=\"demo-grid\"><div class=\"demo-item\"><p>Default</p><button type=\"button\" class=\"polymath-button\">Demo</button></div><div class=\"demo-item\"><p>Hover</p><button type=\"button\" class=\"polymath-button demo-hover\">Demo</button></div><div class=\"demo-item\"><p>Keyboard focus</p><button type=\"button\" class=\"polymath-button demo-focus\">Demo</button></div><div class=\"demo-item\"><p>Disabled</p><button type=\"button\" class=\"polymath-button\" disabled>Demo</button></div></div>".into();
            let font = pixels(css, "font-size", 10.0, 48.0)?;
            let padding = declaration(css, "padding")?.split_whitespace().next()
                .and_then(|value| value.strip_suffix("px")).and_then(|value| value.parse::<f32>().ok())
                .filter(|value| value.is_finite() && (0.0..=32.0).contains(value))
                .ok_or("Invalid button preview padding.")?;
            let row_height = (font * 1.25 + padding * 2.0 + 64.0).max(160.0);
            let rows = if layout_width < 600.0 { 4.0 } else { 2.0 };
            ("Button states", "Static state samples share the exported declarations. Demo buttons perform no action.", markup, 160.0 + row_height * rows + (rows - 1.0) * 16.0)
        }
        "glassmorphism-generator" => {
            extra.push_str(&alias(css, ".polymath-glass", ".demo-glass-fallback")?);
            let markup = "<div class=\"demo-grid\"><div><p class=\"demo-caption\">Backdrop effect when supported</p><div class=\"demo-backdrop\"><div class=\"polymath-glass demo-glass-size\"></div></div></div><div><p class=\"demo-caption\">Opaque fallback</p><div class=\"demo-backdrop\"><div class=\"demo-glass-fallback demo-glass-size\"></div></div></div></div>".into();
            ("Translucent panel", "The local backdrop makes blur visible. The second panel uses the exact exported fallback rule.", markup, if layout_width < 600.0 { 684.0 } else { 414.0 })
        }
        "neumorphism-generator" => {
            let surface = declaration(css, "background")?;
            if canonical_hex(surface).is_none() { return Err("Lighting preview requires an opaque surface color.".into()); }
            extra.push_str(&format!(".demo-lighting {{ background: {surface}; }}\n"));
            // Reserve enough canvas for the maximum supported blur and offset,
            // then scale the whole context so the exported shadows stay intact.
            let natural_width = 432.0;
            let natural_height = 412.0;
            let factor = ((layout_width - 48.0) / natural_width).min(280.0 / natural_height).min(1.0);
            let markup = format!("<div class=\"demo-center\"><div style=\"width:{}px;height:{}px;position:relative\"><div class=\"demo-lighting\" style=\"transform:scale({});transform-origin:top left\"><div class=\"polymath-neumorphism demo-lighting-size\"></div></div></div></div>", fmt(natural_width * factor), fmt(natural_height * factor), fmt(factor));
            ("Paired surface lighting", "The sample and surrounding surface use the same exported background; the complete shadow canvas is fitted into this preview.", markup, natural_height * factor + 160.0)
        }
        "neo-brutalism-generator" => {
            extra.push_str(&alias(css, ".polymath-panel-action:focus-visible", ".polymath-panel-action.demo-focus")?);
            extra.push_str(&alias(css, ".polymath-panel-action:active", ".polymath-panel-action.demo-pressed")?);
            let markup = "<div class=\"demo-panel-area\"><div class=\"polymath-panel\">Panel</div></div><div class=\"demo-grid\"><div class=\"demo-panel-area\"><p>Default action</p><button type=\"button\" class=\"polymath-panel-action\">Demo</button></div><div class=\"demo-panel-area\"><p>Keyboard focus</p><button type=\"button\" class=\"polymath-panel-action demo-focus\">Demo</button></div><div class=\"demo-panel-area\"><p>Pressed</p><button type=\"button\" class=\"polymath-panel-action demo-pressed\">Demo</button></div></div>".into();
            let padding = pixels(css, "padding", 0.0, 48.0)?;
            let border = declaration(css, "border")?.split_whitespace().next()
                .and_then(|value| value.strip_suffix("px")).and_then(|value| value.parse::<f32>().ok())
                .filter(|value| value.is_finite() && (1.0..=12.0).contains(value))
                .ok_or("Invalid panel preview border.")?;
            let box_height = 20.0 + 2.0 * (padding + border);
            let rows = if layout_width < 600.0 { 3.0 } else { 2.0 };
            ("Hard-edge panel", "The pressed sample uses the exported translation and shadow. Demo actions do nothing.", markup, 160.0 + box_height + 72.0 + rows * (box_height + 108.0) + (rows - 1.0) * 16.0)
        }
        _ => return Err("Unsupported Design CSS preview.".into()),
    };
    let chrome = ui_kit::chrome(dark);
    let background = theme_hex(chrome.canvas);
    let surface = theme_hex(chrome.surface);
    let ink = theme_hex(chrome.ink);
    let muted = theme_hex(chrome.muted);
    let rule = theme_hex(chrome.line);
    let height = (layout_height * scale).ceil();
    let fit_class = if id == "css-blob-generator" {
        " demo-fit-viewport"
    } else {
        ""
    };
    let html = format!(
        r#"<!doctype html>
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'none'; connect-src 'none'; img-src 'none'; font-src 'none'; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'">
<title>{title} — generated preview</title>
<style id="generated-css">{css}</style>
<style id="preview-layout">
html {{ margin:0; width:100%; min-height:100%; overflow-x:hidden; overflow-y:auto; background:{background}; color:{ink}; font:14px/1.4 system-ui,sans-serif; }}
body {{ margin:0; width:100%; min-height:{height}px; }}
.preview-root {{ width:{layout_width}px; height:{layout_height}px; box-sizing:border-box; padding:16px; transform:scale({scale}); transform-origin:top left; }}
.demo-title {{ margin:0 0 8px; font-size:17px; font-weight:600; }}
.demo-note {{ margin:0 0 16px; color:{muted}; line-height:1.4; }}
.demo-center {{ display:flex; justify-content:center; margin:16px 0; }}
.demo-field {{ width:100%; height:240px; border:1px solid {rule}; box-sizing:border-box; }}
.demo-grid {{ display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:16px; }}
.demo-item {{ min-height:160px; padding:12px 4px; box-sizing:border-box; }}
.demo-item p,.demo-caption {{ margin:0 0 18px; color:{muted}; }}
.demo-backdrop {{ padding:24px; height:216px; box-sizing:border-box; background:repeating-linear-gradient(35deg,#dd9d49 0px,#dd9d49 35px,#287a94 35px,#287a94 70px); }}
.demo-glass-size {{ width:100%; height:100%; box-sizing:border-box; }}
.demo-lighting {{ padding:136px; width:432px; height:412px; display:flex; justify-content:center; align-items:center; box-sizing:border-box; }}
.demo-lighting-size {{ width:160px; height:140px; flex-shrink:0; }}
.demo-panel-area {{ padding:36px; background:{surface}; }}
.demo-panel-area p {{ margin:0 0 16px; color:{muted}; }}
@media (max-width:599px) {{ .demo-grid {{ grid-template-columns:1fr; }} }}
{extra}</style></head><body><main class="preview-root{fit_class}" tabindex="-1"><h1 class="demo-title">{title}</h1><p class="demo-note">{note}</p>{markup}</main></body></html>
"#
    );
    if html.len() > MAX_HTML_BYTES || height > MAX_PREVIEW_HEIGHT {
        return Err("Generated preview exceeds its size budget.".into());
    }
    Ok(HtmlPreview {
        html,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn fixtures() -> Value {
        serde_json::from_str(include_str!(
            "../docs/testing/utilities-design-generators.json"
        ))
        .expect("shared design fixtures")
    }
    fn triadic() -> Value {
        json!({"mode":"Triadic", "base":"#ff0000", "colors":[
            {"hex":"#ff0000", "rgb":[255,0,0], "hsl":[0,100,50]},
            {"hex":"#00ff00", "rgb":[0,255,0], "hsl":[120,100,50]},
            {"hex":"#0000ff", "rgb":[0,0,255], "hsl":[240,100,50]}
        ]})
    }

    #[test]
    fn parses_every_shared_palette_and_preserves_order_and_seed() {
        let catalogue = fixtures();
        let mut count = 0;
        for case in catalogue["cases"].as_array().unwrap() {
            if case["id"] != "palette-generator" {
                continue;
            }
            let palette = parse_palette(&case["expected"]["value"].to_string()).unwrap();
            assert_eq!(
                palette.colors[0].hex,
                case["expected"]["value"]["colors"][0]["hex"]
            );
            count += 1;
        }
        assert_eq!(count, 6);
        assert_eq!(
            parse_palette(&triadic().to_string()).unwrap().colors.len(),
            3
        );
    }

    #[test]
    fn palette_schema_rejects_inconsistent_unknown_duplicate_and_nonfinite_data() {
        let mut variants = Vec::new();
        let mut bad = triadic();
        bad["unknown"] = json!(true);
        variants.push(bad);
        let mut bad = triadic();
        bad["colors"][0]["rgb"] = json!([256, 0, 0]);
        variants.push(bad);
        let mut bad = triadic();
        bad["colors"][0]["hex"] = json!("#FF0000");
        variants.push(bad);
        let mut bad = triadic();
        bad["colors"][0]["hsl"] = json!([0, 99, 50]);
        variants.push(bad);
        let mut bad = triadic();
        bad["colors"][0]["hsl"] = json!([360, 100, 50]);
        variants.push(bad);
        let mut bad = triadic();
        bad["seed"] = json!("0");
        variants.push(bad);
        let mut bad = triadic();
        bad["base"] = json!("#00ff00");
        variants.push(bad);
        let mut bad = triadic();
        bad["colors"].as_array_mut().unwrap().pop();
        variants.push(bad);
        for bad in variants {
            assert!(parse_palette(&bad.to_string()).is_err());
        }
        assert!(parse_palette("{\"mode\":\"Triadic\",\"mode\":\"Triadic\"}").is_err());
        assert!(parse_palette(&triadic().to_string().replace("100", "NaN")).is_err());
        assert!(parse_palette(&" ".repeat(MAX_PALETTE_BYTES + 1)).is_err());
    }

    #[test]
    fn seeded_palette_has_canonical_u64_seed_and_at_most_twelve_swatches() {
        let mut value = triadic();
        value["mode"] = json!("Seeded");
        value["seed"] = json!(u64::MAX.to_string());
        assert!(parse_palette(&value.to_string()).is_ok());
        for seed in ["-1", "01", "18446744073709551616", "1.5", ""] {
            value["seed"] = json!(seed);
            assert!(parse_palette(&value.to_string()).is_err());
        }
        value["seed"] = json!("0");
        value["colors"] = json!(vec![triadic()["colors"][0].clone(); 13]);
        assert!(parse_palette(&value.to_string()).is_err());
        value["colors"] = json!(vec![triadic()["colors"][0].clone(); 12]);
        assert!(parse_palette(&value.to_string()).is_ok());
    }

    #[test]
    fn all_css_templates_embed_the_exact_export_once_and_have_no_active_resources() {
        let catalogue = fixtures();
        let mut ids = std::collections::BTreeSet::new();
        for case in catalogue["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            if id == "palette-generator" {
                continue;
            }
            let css = case["expected"]["text"].as_str().unwrap();
            for dark in [false, true] {
                for width in [160.0, 320.0, 1024.0, 2048.0] {
                    let preview = css_document(id, css, width, dark).unwrap();
                    assert_eq!(preview.width, width);
                    assert!(preview.height > 0.0 && preview.height <= MAX_PREVIEW_HEIGHT);
                    assert!(preview.html.len() < MAX_HTML_BYTES);
                    let start = preview.html.find("<style id=\"generated-css\">").unwrap()
                        + "<style id=\"generated-css\">".len();
                    let end = preview.html[start..].find("</style>").unwrap() + start;
                    assert_eq!(&preview.html[start..end], css);
                    assert_eq!(preview.html.matches("id=\"generated-css\"").count(), 1);
                    for forbidden in [
                        "<script", "<iframe", "<form", "<link", "src=", "href=", "onclick=",
                    ] {
                        assert!(!preview.html.contains(forbidden), "{id}: {forbidden}");
                    }
                    assert!(preview.html.contains("script-src 'none'"));
                    assert!(preview.html.contains("overflow-y:auto"));
                    assert!(preview.html.contains("tabindex=\"-1\""));
                }
            }
            ids.insert(id);
        }
        assert_eq!(ids, CSS_IDS.iter().copied().collect());
    }

    #[test]
    fn forced_demo_states_reuse_exact_declarations_instead_of_approximate_effects() {
        let catalogue = fixtures();
        for (id, selector, demo) in [
            (
                "css-button-generator",
                ".polymath-button:hover:not(:disabled)",
                ".polymath-button.demo-hover",
            ),
            (
                "css-button-generator",
                ".polymath-button:focus-visible",
                ".polymath-button.demo-focus",
            ),
            (
                "glassmorphism-generator",
                ".polymath-glass",
                ".demo-glass-fallback",
            ),
            (
                "neo-brutalism-generator",
                ".polymath-panel-action:active",
                ".polymath-panel-action.demo-pressed",
            ),
        ] {
            let case = catalogue["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["id"] == id)
                .unwrap();
            let css = case["expected"]["text"].as_str().unwrap();
            let preview = css_document(id, css, 640.0, false).unwrap();
            assert!(preview.html.contains(&format!(
                "{demo} {{\n{}}}\n",
                rule_body(css, selector).unwrap()
            )));
        }
    }

    #[test]
    fn blob_uses_remaining_viewport_without_changing_export_geometry_or_scroll_policy() {
        let catalogue = fixtures();
        for case in catalogue["cases"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|case| case["id"] == "css-blob-generator")
        {
            let css = case["expected"]["text"].as_str().unwrap();
            let w = pixels(css, "width", 32.0, 1024.0).unwrap();
            let h = pixels(css, "height", 32.0, 1024.0).unwrap();
            for width in [160.0, 320.0, 1024.0] {
                let preview = css_document("css-blob-generator", css, width, false).unwrap();
                assert!(
                    preview
                        .html
                        .contains("class=\"preview-root demo-fit-viewport\"")
                );
                assert!(
                    preview
                        .html
                        .contains(&format!("viewBox=\"0 0 {} {}\"", fmt(w), fmt(h)))
                );
                assert!(preview.html.contains(&format!(
                    "<foreignObject width=\"{}\" height=\"{}\">",
                    fmt(w),
                    fmt(h)
                )));
                assert!(
                    preview
                        .html
                        .contains("preserveAspectRatio=\"xMidYMid meet\"")
                );
                assert!(
                    preview
                        .html
                        .contains("height:100vh; min-height:180px; transform:none; display:flex")
                );
                assert!(preview.html.contains("flex:1 1 0; min-height:32px"));
                assert!(preview.html.contains("overflow-y:auto"));
                assert!(!preview.html.contains("style=\"transform:scale("));
                assert!(
                    preview
                        .html
                        .contains(&format!("<style id=\"generated-css\">{css}</style>"))
                );
            }
        }
        let button = catalogue["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["id"] == "css-button-generator")
            .unwrap();
        let button = css_document(
            "css-button-generator",
            button["expected"]["text"].as_str().unwrap(),
            320.0,
            false,
        )
        .unwrap();
        assert!(!button.html.contains("demo-fit-viewport"));
        assert!(button.html.contains("overflow-y:auto"));
    }

    #[test]
    fn unsupported_output_injection_and_preview_dimensions_fail_closed() {
        for bad in [
            "x{background:url(x);}\n",
            "@import x;\n",
            "x{color:red}</style><script>x</script>\n",
            "x{color:r\\65 d}\n",
            "/*comment*/x{}\n",
            "",
        ] {
            assert!(validate_css(bad).is_err());
        }
        assert!(validate_css(&"x".repeat(MAX_CSS_BYTES + 1)).is_err());
        assert!(!supported("css-shadow"));
        assert!(
            prepare(
                "css-shadow",
                "0",
                &Parameters::new(),
                &Output::text(""),
                640.0,
                false
            )
            .is_err()
        );
        assert!(from_verified("css-button-generator", &Output::text(""), 640.0, false).is_err());
        for width in [f32::NAN, f32::INFINITY, 0.0, 159.0, 2049.0] {
            assert!(
                css_document(
                    "css-pattern-generator",
                    ".polymath-pattern {}\n",
                    width,
                    false
                )
                .is_err()
            );
        }
        assert!(rule_body(".x {\n.x {\n}\n}\n", ".x").is_err());
    }
}
