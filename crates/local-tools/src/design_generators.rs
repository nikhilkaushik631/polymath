//! Bounded, deterministic design generators. Outputs are data, never executed here.
//! The host must render only verified generated results, and keep copy/save explicit.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::json;
use std::fmt::Write;

const MAX_INPUT: usize = 4096;
const MAX_OUTPUT: usize = 64 * 1024;
const MODES: &[&str] = &[
    "Complementary",
    "Triadic",
    "Analogous",
    "Monochrome",
    "Seeded",
];

const fn field(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    kind: FieldKind,
) -> Field {
    Field {
        key,
        label,
        default,
        kind,
    }
}
const fn number(key: &'static str, label: &'static str, default: &'static str) -> Field {
    field(key, label, default, FieldKind::Number)
}
const fn color(key: &'static str, label: &'static str, default: &'static str) -> Field {
    field(key, label, default, FieldKind::Text)
}
const fn choice(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    values: &'static [&'static str],
) -> Field {
    field(key, label, default, FieldKind::Choice(values))
}
const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    input_label: &'static str,
    input_hint: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Design",
        description,
        input_label,
        input_hint,
        fields,
    }
}

pub const TOOLS: &[Tool] = &[
    tool(
        "palette-generator",
        "Color palette",
        "Generate HSL harmonies or a reproducible seeded palette. Seeded keeps your base first, then uses 65% saturation and 55% lightness; it is not cryptographic randomness.",
        "Base HEX color",
        "#336699",
        &[
            choice("mode", "Palette", "Complementary", MODES),
            number("seed", "Seed (Seeded only, unsigned 64-bit integer)", "0"),
            number("count", "Colors (Seeded only, 2–12)", "5"),
        ],
    ),
    tool(
        "css-blob-generator",
        "Organic rounded shape",
        "Generate an asymmetric elliptical border radius. Enter four horizontal then four vertical percentages; CSS proportionally normalizes overlapping corners.",
        "Eight corner percentages",
        "40,60,70,30,30,40,60,70",
        &[
            number("width", "Width (32–1024 px)", "320"),
            number("height", "Height (32–1024 px)", "240"),
            color("fill", "Fill HEX", "#336699"),
        ],
    ),
    tool(
        "css-pattern-generator",
        "Repeating CSS pattern",
        "Generate stripes, dots or a checkerboard. Thickness is stripe width or dot diameter; checkerboard ignores thickness. Angle applies only to stripes.",
        "Foreground HEX",
        "#336699",
        &[
            color("background", "Background HEX", "#ffffff"),
            choice(
                "pattern",
                "Pattern",
                "Stripes",
                &["Stripes", "Dots", "Checkerboard"],
            ),
            number("cell", "Tile size (4–128 px)", "16"),
            number("thickness", "Thickness (1 px to half a tile)", "4"),
            number("angle", "Stripe angle (−360–360 degrees)", "45"),
        ],
    ),
    tool(
        "mesh-gradient-generator",
        "Layered mesh background",
        "Blend 2–6 radial color layers over an opaque base. Each line is HEX x y with percentage coordinates; the first line is frontmost. This is layered radial blending, not mesh interpolation.",
        "Color and position, one per line",
        "#ff0000 0 0\n#0000ff 100 100",
        &[
            color("base", "Opaque base HEX", "#ffffff"),
            number("spread", "Ellipse spread (10–150%)", "65"),
        ],
    ),
    tool(
        "css-button-generator",
        "CSS button states",
        "Generate default, hover, keyboard focus and disabled button rules. User-selected colors are retained; check their contrast before use.",
        "Background HEX",
        "#336699",
        &[
            color("foreground", "Text HEX", "#ffffff"),
            color("hover", "Hover background HEX", "#24486b"),
            color("focus", "Focus ring HEX", "#005fcc"),
            number("padding_x", "Horizontal padding (0–64 px)", "20"),
            number("padding_y", "Vertical padding (0–32 px)", "10"),
            number("radius", "Corner radius (0–64 px)", "8"),
            number("font_size", "Font size (10–48 px)", "16"),
        ],
    ),
    tool(
        "glassmorphism-generator",
        "Translucent panel",
        "Generate a translucent, blurred panel with an opaque fallback. Backdrop blur needs browser support and a visible backdrop; the fallback is always included.",
        "Tint HEX",
        "#ffffff",
        &[
            number("opacity", "Tint opacity (0–1)", "0.25"),
            number("blur", "Backdrop blur (0–40 px)", "12"),
            number("border_opacity", "White border opacity (0–1)", "0.3"),
            number("radius", "Corner radius (0–64 px)", "16"),
            color("fallback", "Opaque fallback HEX", "#e8edf2"),
        ],
    ),
    tool(
        "neumorphism-generator",
        "Paired surface lighting",
        "Generate raised or inset paired shadows. Light and shade mix encoded sRGB channels toward white and black; this is a styling recipe, not physical lighting.",
        "Surface HEX",
        "#808080",
        &[
            choice("mode", "Surface", "Raised", &["Raised", "Inset"]),
            choice("light", "Light direction", "NW", &["NW", "NE", "SW", "SE"]),
            number("distance", "Shadow distance (0–32 px)", "8"),
            number("blur", "Shadow blur (0–64 px)", "16"),
            number("intensity", "Light and shade intensity (0–0.5)", "0.25"),
            number("radius", "Corner radius (0–64 px)", "16"),
        ],
    ),
    tool(
        "neo-brutalism-generator",
        "Hard-edge panel",
        "Generate a bordered panel and matching action with a hard shadow, visible keyboard focus and pressed state. Reduced-motion preference removes the animated transition.",
        "Panel fill HEX",
        "#ffdc57",
        &[
            color("border", "Border HEX", "#202020"),
            color("foreground", "Text HEX", "#202020"),
            color("shadow", "Shadow HEX", "#202020"),
            number("border_width", "Border width (1–12 px)", "3"),
            number("shadow_x", "Horizontal shadow (−32–32 px)", "6"),
            number("shadow_y", "Vertical shadow (−32–32 px)", "6"),
            number("radius", "Corner radius (0–24 px)", "0"),
            number("padding", "Padding (0–48 px)", "20"),
        ],
    ),
];

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This design tool is unavailable.")?;
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT) {
        return Err("Design input and options must fit within 4 KiB.".into());
    }
    for (key, value) in params {
        if !tool.fields.iter().any(|field| field.key == key) {
            return Err("This design tool does not recognize one of the supplied options.".into());
        }
        if value.len() > 64 {
            return Err("Each design option must fit within 64 bytes.".into());
        }
    }
    for field in tool.fields {
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    let output = match id {
        "palette-generator" => palette(input, params)?,
        "css-blob-generator" => blob(input, params)?,
        "css-pattern-generator" => pattern(input, params)?,
        "mesh-gradient-generator" => mesh(input, params)?,
        "css-button-generator" => button(input, params)?,
        "glassmorphism-generator" => glass(input, params)?,
        "neumorphism-generator" => neumorphism(input, params)?,
        "neo-brutalism-generator" => hard_edge(input, params)?,
        _ => return Err("This design tool is unavailable.".into()),
    };
    if output.text.len() > MAX_OUTPUT {
        return Err("Generated design exceeds the 64 KiB result limit.".into());
    }
    Ok(output)
}

fn decimal(raw: &str, label: &str, min: f64, max: f64) -> Result<f64, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 64 {
        return Err(format!("Enter a number for {label}."));
    }
    let value = raw
        .parse::<f64>()
        .map_err(|_| format!("Enter a number without units for {label}."))?;
    if !value.is_finite() || value < min || value > max {
        return Err(format!(
            "{label} must be between {} and {}.",
            num(min),
            num(max)
        ));
    }
    Ok(value)
}
fn option(
    params: &Parameters,
    key: &str,
    default: &str,
    min: f64,
    max: f64,
) -> Result<f64, String> {
    decimal(parameter(params, key, default), key, min, max)
}
fn integer(raw: &str, label: &str, min: u64, max: u64) -> Result<u64, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 64 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Enter an unsigned integer for {label}."));
    }
    let value = raw
        .parse::<u64>()
        .map_err(|_| format!("{label} is outside the integer range."))?;
    if value < min || value > max {
        return Err(format!("{label} must be between {min} and {max}."));
    }
    Ok(value)
}
fn num(value: f64) -> String {
    let mut text = format!("{value:.6}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" { "0".into() } else { text }
}
fn rgb(raw: &str) -> Result<[u8; 3], String> {
    let raw = raw.trim();
    let hex = raw
        .strip_prefix('#')
        .ok_or("Use an opaque HEX color beginning with #.")?;
    if !matches!(hex.len(), 3 | 6) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Use an opaque HEX color such as #369 or #336699.".into());
    }
    let full = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex.into()
    };
    let mut channels = [0; 3];
    for (index, value) in channels.iter_mut().enumerate() {
        *value = u8::from_str_radix(&full[index * 2..index * 2 + 2], 16)
            .map_err(|_| "Invalid HEX color.")?;
    }
    Ok(channels)
}
fn hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}
fn color_option(params: &Parameters, key: &str, default: &str) -> Result<[u8; 3], String> {
    rgb(parameter(params, key, default))
}
fn rgba(color: [u8; 3], alpha: f64) -> String {
    format!(
        "rgba({}, {}, {}, {})",
        color[0],
        color[1],
        color[2],
        num(alpha)
    )
}
fn css(text: String) -> Output {
    Output {
        text,
        extension: "css",
    }
}
fn hsl(color: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = color.map(|channel| f64::from(channel) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.0;
    if delta == 0.0 {
        return [0.0, 0.0, light];
    }
    let hue = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    } * 60.0;
    let saturation = delta / (1.0 - (2.0 * light - 1.0).abs());
    [hue, saturation, light]
}
fn from_hsl(hue: f64, saturation: f64, light: f64) -> [u8; 3] {
    let hue = hue.rem_euclid(360.0) / 60.0;
    let chroma = (1.0 - (2.0 * light - 1.0).abs()) * saturation;
    let x = chroma * (1.0 - (hue.rem_euclid(2.0) - 1.0).abs());
    let value = match hue as u8 {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    value.map(|channel| {
        ((channel + light - chroma / 2.0) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8
    })
}
fn rounded(value: f64) -> f64 {
    let value = (value * 1_000_000.0).round() / 1_000_000.0;
    if value == 0.0 { 0.0 } else { value }
}
// SplitMix64, a deterministic noncryptographic sequence used only for color choice.
fn next_seed(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}
fn palette(input: &str, params: &Parameters) -> Result<Output, String> {
    let base = rgb(input)?;
    let [hue, saturation, light] = hsl(base);
    let mode = parameter(params, "mode", "Complementary");
    let mut seed_value = None;
    let colors: Vec<[u8; 3]> = match mode {
        "Complementary" => vec![base, from_hsl(hue + 180.0, saturation, light)],
        "Triadic" => vec![
            base,
            from_hsl(hue + 120.0, saturation, light),
            from_hsl(hue + 240.0, saturation, light),
        ],
        "Analogous" => [-60.0, -30.0, 0.0, 30.0, 60.0]
            .iter()
            .map(|offset| from_hsl(hue + offset, saturation, light))
            .collect(),
        "Monochrome" => [0.1, 0.3, 0.5, 0.7, 0.9]
            .iter()
            .map(|level| from_hsl(hue, saturation, *level))
            .collect(),
        "Seeded" => {
            let seed = integer(parameter(params, "seed", "0"), "seed", 0, u64::MAX)?;
            let count = integer(parameter(params, "count", "5"), "count", 2, 12)?;
            seed_value = Some(seed.to_string());
            let mut state = seed;
            let mut colors = Vec::with_capacity(count as usize);
            colors.push(base);
            for _ in 1..count {
                let fraction = (next_seed(&mut state) >> 11) as f64 / 9_007_199_254_740_992.0;
                colors.push(from_hsl(hue + fraction * 360.0, 0.65, 0.55));
            }
            colors
        }
        _ => return Err("Choose a valid palette.".into()),
    };
    let mut value = json!({"mode": mode, "base": hex(base), "colors": colors.iter().map(|color| {
        let [h, s, l] = hsl(*color);
        json!({"hex": hex(*color), "rgb": color, "hsl": [rounded(h), rounded(s * 100.0), rounded(l * 100.0)]})
    }).collect::<Vec<_>>()});
    if let Some(seed) = seed_value {
        value["seed"] = json!(seed);
    }
    Output::json(&value)
}
fn blob(input: &str, params: &Parameters) -> Result<Output, String> {
    let parts = input.split(',').collect::<Vec<_>>();
    if parts.len() != 8 {
        return Err("Enter exactly eight comma-separated corner percentages.".into());
    }
    let values = parts
        .iter()
        .map(|part| decimal(part, "corner percentage", 0.0, 100.0))
        .collect::<Result<Vec<_>, _>>()?;
    let width = option(params, "width", "320", 32.0, 1024.0)?;
    let height = option(params, "height", "240", 32.0, 1024.0)?;
    let fill = hex(color_option(params, "fill", "#336699")?);
    let radii = values
        .iter()
        .map(|value| format!("{}%", num(*value)))
        .collect::<Vec<_>>();
    Ok(css(format!(
        ".polymath-blob {{\n  width: {}px;\n  height: {}px;\n  background: {fill};\n  border-radius: {} / {};\n}}\n",
        num(width),
        num(height),
        radii[..4].join(" "),
        radii[4..].join(" ")
    )))
}
fn pattern(input: &str, params: &Parameters) -> Result<Output, String> {
    let foreground = hex(rgb(input)?);
    let background = hex(color_option(params, "background", "#ffffff")?);
    let cell = option(params, "cell", "16", 4.0, 128.0)?;
    let image = match parameter(params, "pattern", "Stripes") {
        "Stripes" => {
            let thickness = option(params, "thickness", "4", 1.0, cell / 2.0)?;
            let angle = option(params, "angle", "45", -360.0, 360.0)?;
            format!(
                "repeating-linear-gradient({}deg, {foreground} 0px, {foreground} {}px, transparent {}px, transparent {}px)",
                num(angle),
                num(thickness),
                num(thickness),
                num(cell)
            )
        }
        "Dots" => {
            let radius = option(params, "thickness", "4", 1.0, cell / 2.0)? / 2.0;
            format!(
                "radial-gradient(circle at center, {foreground} 0px, {foreground} {}px, transparent {}px)",
                num(radius),
                num(radius)
            )
        }
        "Checkerboard" => format!(
            "conic-gradient(from 90deg, {foreground} 0% 25%, {background} 25% 50%, {foreground} 50% 75%, {background} 75% 100%)"
        ),
        _ => return Err("Choose a valid pattern.".into()),
    };
    // Stripes run across the whole surface: a square tile would introduce seams
    // at arbitrary angles. Their period is supplied to repeating-linear-gradient.
    let size = if parameter(params, "pattern", "Stripes") == "Stripes" {
        "auto".into()
    } else {
        format!("{}px {}px", num(cell), num(cell))
    };
    Ok(css(format!(
        ".polymath-pattern {{\n  background-color: {background};\n  background-image: {image};\n  background-size: {size};\n  background-repeat: repeat;\n}}\n"
    )))
}
fn mesh(input: &str, params: &Parameters) -> Result<Output, String> {
    let lines = input.trim().lines().collect::<Vec<_>>();
    if !(2..=6).contains(&lines.len()) {
        return Err("Enter 2–6 color-position lines.".into());
    }
    let base = hex(color_option(params, "base", "#ffffff")?);
    let spread = option(params, "spread", "65", 10.0, 150.0)?;
    let mut layers = Vec::with_capacity(lines.len());
    for line in lines {
        let pieces = line.split_whitespace().collect::<Vec<_>>();
        if pieces.len() != 3 {
            return Err(
                "Each mesh line must contain HEX x y, with numeric percentage coordinates.".into(),
            );
        }
        let color = rgb(pieces[0])?;
        let x = decimal(pieces[1], "horizontal position", 0.0, 100.0)?;
        let y = decimal(pieces[2], "vertical position", 0.0, 100.0)?;
        layers.push(format!(
            "radial-gradient(ellipse {}% {}% at {}% {}%, {} 0%, {} 100%)",
            num(spread),
            num(spread),
            num(x),
            num(y),
            hex(color),
            rgba(color, 0.0)
        ));
    }
    Ok(css(format!(
        ".polymath-mesh {{\n  background-color: {base};\n  background-image: {};\n  background-repeat: no-repeat;\n}}\n",
        layers.join(",\n    ")
    )))
}
fn button(input: &str, params: &Parameters) -> Result<Output, String> {
    let background = hex(rgb(input)?);
    let foreground = hex(color_option(params, "foreground", "#ffffff")?);
    let hover = hex(color_option(params, "hover", "#24486b")?);
    let focus = hex(color_option(params, "focus", "#005fcc")?);
    let px = option(params, "padding_x", "20", 0.0, 64.0)?;
    let py = option(params, "padding_y", "10", 0.0, 32.0)?;
    let radius = option(params, "radius", "8", 0.0, 64.0)?;
    let font = option(params, "font_size", "16", 10.0, 48.0)?;
    Ok(css(format!(
        ".polymath-button {{\n  background: {background};\n  color: {foreground};\n  border: 1px solid transparent;\n  border-radius: {}px;\n  padding: {}px {}px;\n  font-family: inherit;\n  font-size: {}px;\n  line-height: 1.25;\n  cursor: pointer;\n}}\n.polymath-button:hover:not(:disabled) {{\n  background: {hover};\n}}\n.polymath-button:focus-visible {{\n  outline: 3px solid {focus};\n  outline-offset: 3px;\n}}\n.polymath-button:disabled {{\n  opacity: 0.5;\n  cursor: not-allowed;\n}}\n",
        num(radius),
        num(py),
        num(px),
        num(font)
    )))
}
fn glass(input: &str, params: &Parameters) -> Result<Output, String> {
    let tint = rgb(input)?;
    let opacity = option(params, "opacity", "0.25", 0.0, 1.0)?;
    let blur = option(params, "blur", "12", 0.0, 40.0)?;
    let border = option(params, "border_opacity", "0.3", 0.0, 1.0)?;
    let radius = option(params, "radius", "16", 0.0, 64.0)?;
    let fallback = hex(color_option(params, "fallback", "#e8edf2")?);
    Ok(css(format!(
        ".polymath-glass {{\n  background: {fallback};\n  border: 1px solid {};\n  border-radius: {}px;\n}}\n@supports ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))) {{\n  .polymath-glass {{\n    background: {};\n    -webkit-backdrop-filter: blur({}px);\n    backdrop-filter: blur({}px);\n  }}\n}}\n",
        rgba([255, 255, 255], border),
        num(radius),
        rgba(tint, opacity),
        num(blur),
        num(blur)
    )))
}
fn neumorphism(input: &str, params: &Parameters) -> Result<Output, String> {
    let surface = rgb(input)?;
    let distance = option(params, "distance", "8", 0.0, 32.0)?;
    let blur = option(params, "blur", "16", 0.0, 64.0)?;
    let intensity = option(params, "intensity", "0.25", 0.0, 0.5)?;
    let radius = option(params, "radius", "16", 0.0, 64.0)?;
    let light_color = hex(surface
        .map(|value| (f64::from(value) + (255.0 - f64::from(value)) * intensity).round() as u8));
    let dark_color = hex(surface.map(|value| (f64::from(value) * (1.0 - intensity)).round() as u8));
    let (x, y) = match parameter(params, "light", "NW") {
        "NW" => (-distance, -distance),
        "NE" => (distance, -distance),
        "SW" => (-distance, distance),
        "SE" => (distance, distance),
        _ => return Err("Choose a valid light direction.".into()),
    };
    let inset = match parameter(params, "mode", "Raised") {
        "Raised" => "",
        "Inset" => "inset ",
        _ => return Err("Choose a valid surface mode.".into()),
    };
    Ok(css(format!(
        ".polymath-neumorphism {{\n  background: {};\n  border-radius: {}px;\n  box-shadow: {inset}{}px {}px {}px {light_color},\n    {inset}{}px {}px {}px {dark_color};\n}}\n",
        hex(surface),
        num(radius),
        num(x),
        num(y),
        num(blur),
        num(-x),
        num(-y),
        num(blur)
    )))
}
fn hard_edge(input: &str, params: &Parameters) -> Result<Output, String> {
    let fill = hex(rgb(input)?);
    let border = hex(color_option(params, "border", "#202020")?);
    let foreground = hex(color_option(params, "foreground", "#202020")?);
    let shadow = hex(color_option(params, "shadow", "#202020")?);
    let width = option(params, "border_width", "3", 1.0, 12.0)?;
    let x = option(params, "shadow_x", "6", -32.0, 32.0)?;
    let y = option(params, "shadow_y", "6", -32.0, 32.0)?;
    let radius = option(params, "radius", "0", 0.0, 24.0)?;
    let padding = option(params, "padding", "20", 0.0, 48.0)?;
    let mut output = format!(
        ".polymath-panel,\n.polymath-panel-action {{\n  background: {fill};\n  color: {foreground};\n  border: {}px solid {border};\n  border-radius: {}px;\n  padding: {}px;\n  box-shadow: {}px {}px 0px {shadow};\n}}\n.polymath-panel-action {{\n  font: inherit;\n  font-weight: 700;\n  cursor: pointer;\n  transition: transform 120ms ease, box-shadow 120ms ease;\n}}\n.polymath-panel-action:focus-visible {{\n  outline: 3px solid {border};\n  outline-offset: 3px;\n}}\n",
        num(width),
        num(radius),
        num(padding),
        num(x),
        num(y)
    );
    write!(output, ".polymath-panel-action:active {{\n  transform: translate({}px, {}px);\n  box-shadow: 0px 0px 0px {shadow};\n}}\n@media (prefers-reduced-motion: reduce) {{\n  .polymath-panel-action {{\n    transition: none;\n  }}\n}}\n", num(x), num(y)).map_err(|_| "Could not format the generated panel.")?;
    Ok(css(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }
    fn execute(id: &str, input: &str, values: &[(&str, &str)]) -> Output {
        run(id, input, &params(values)).expect("synthetic design should succeed")
    }
    fn bad(id: &str, input: &str, values: &[(&str, &str)]) {
        assert!(
            run(id, input, &params(values)).is_err(),
            "{id} should reject invalid input"
        );
    }

    #[test]
    fn harmony_order_gray_convention_and_color_roundtrip() {
        let value: serde_json::Value = serde_json::from_str(
            &execute("palette-generator", "#f00", &[("mode", "Triadic")]).text,
        )
        .unwrap();
        let colors: Vec<_> = value["colors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|color| color["hex"].as_str().unwrap())
            .collect();
        assert_eq!(colors, ["#ff0000", "#00ff00", "#0000ff"]);
        for r in [0, 1, 64, 128, 254, 255] {
            for g in [0, 64, 128, 255] {
                for b in [0, 64, 128, 255] {
                    let color = [r, g, b];
                    let [h, s, l] = hsl(color);
                    assert_eq!(from_hsl(h, s, l), color);
                }
            }
        }
        assert_eq!(hsl([128; 3])[..2], [0.0, 0.0]);
        assert_eq!(hex(from_hsl(-60.0, 1.0, 0.5)), "#ff00ff");
    }

    #[test]
    fn seeded_palette_is_reproducible_bounded_and_uses_all_u64_seeds() {
        let mut seed = 0;
        assert_eq!(next_seed(&mut seed), 0xe220a8397b1dcdaf);
        let one = execute(
            "palette-generator",
            "#000",
            &[
                ("mode", "Seeded"),
                ("seed", "18446744073709551615"),
                ("count", "12"),
            ],
        );
        assert_eq!(
            one,
            execute(
                "palette-generator",
                "#000",
                &[
                    ("mode", "Seeded"),
                    ("seed", "18446744073709551615"),
                    ("count", "12")
                ]
            )
        );
        let value: serde_json::Value = serde_json::from_str(&one.text).unwrap();
        assert_eq!(value["seed"], "18446744073709551615");
        assert_eq!(value["colors"].as_array().unwrap().len(), 12);
        assert_eq!(value["colors"][0]["hex"], "#000000");
        assert_ne!(value["colors"][1]["hex"], "#000000");
        for value in ["-1", "1.5", "NaN", "18446744073709551616"] {
            bad(
                "palette-generator",
                "#fff",
                &[("mode", "Seeded"), ("seed", value)],
            );
        }
        for count in ["1", "13", "2.5"] {
            bad(
                "palette-generator",
                "#fff",
                &[("mode", "Seeded"), ("count", count)],
            );
        }
        for mode in ["Complementary", "Triadic", "Analogous", "Monochrome"] {
            assert!(
                run(
                    "palette-generator",
                    "#fff",
                    &params(&[
                        ("mode", mode),
                        ("seed", "not active"),
                        ("count", "not active")
                    ])
                )
                .is_ok()
            );
        }
    }

    #[test]
    fn all_generators_reject_unknown_fields_choices_and_resource_abuse() {
        let ids: BTreeSet<_> = TOOLS.iter().map(|tool| tool.id).collect();
        assert_eq!(ids.len(), 8);
        for tool in TOOLS {
            bad(tool.id, tool.input_hint, &[("unknown", "1")]);
            bad(tool.id, &"x".repeat(MAX_INPUT + 1), &[]);
            if let Some(field) = tool.fields.first() {
                bad(tool.id, tool.input_hint, &[(field.key, &"1".repeat(65))]);
            }
            for field in tool.fields {
                if matches!(field.kind, FieldKind::Choice(_)) {
                    bad(tool.id, tool.input_hint, &[(field.key, "invalid")]);
                }
            }
            let output = execute(tool.id, tool.input_hint, &[]);
            assert!(output.text.len() < MAX_OUTPUT);
            assert!(!output.text.contains("NaN") && !output.text.contains("inf"));
            assert_eq!(output, execute(tool.id, tool.input_hint, &[]));
        }
        bad("not-a-tool", "#fff", &[]);
    }

    #[test]
    fn color_and_numeric_injection_is_rejected_without_echoing_payload() {
        for input in [
            "red",
            "fff",
            "#ffff",
            "#ffffff00",
            "#fff;url(https://invalid)",
            "#🦀🦀🦀",
            "",
        ] {
            bad("palette-generator", input, &[]);
            bad("css-button-generator", input, &[]);
        }
        for value in [
            "NaN",
            "inf",
            "-inf",
            "10px",
            "calc(2)",
            "1;display:none",
            "",
        ] {
            bad("css-button-generator", "#123", &[("radius", value)]);
        }
        let payload = "#fff;url(https://synthetic.invalid)";
        let error = run(
            "css-button-generator",
            "#123",
            &params(&[("hover", payload)]),
        )
        .unwrap_err();
        assert!(!error.contains(payload));
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(1.2345678), "1.234568");
    }

    #[test]
    fn blob_preserves_elliptical_corners_and_checks_dimensions() {
        let output = execute("css-blob-generator", "40,60,70,30,30,40,60,70", &[]);
        assert!(
            output
                .text
                .contains("border-radius: 40% 60% 70% 30% / 30% 40% 60% 70%;")
        );
        for input in [
            "1,2,3,4,5,6,7",
            "1,2,3,4,5,6,7,8,9",
            "101,0,0,0,0,0,0,0",
            "0,0,0,0,-1,0,0,0",
        ] {
            bad("css-blob-generator", input, &[]);
        }
        for value in ["31.999", "1024.001", "NaN"] {
            bad("css-blob-generator", "0,0,0,0,0,0,0,0", &[("width", value)]);
        }
        assert!(
            execute(
                "css-blob-generator",
                "100,100,100,100,100,100,100,100",
                &[("width", "32"), ("height", "1024")]
            )
            .text
            .contains("100% 100% 100% 100% / 100% 100% 100% 100%")
        );
    }

    #[test]
    fn patterns_have_correct_period_without_diagonal_tile_seams() {
        let stripes = execute(
            "css-pattern-generator",
            "#123",
            &[("angle", "-360"), ("cell", "4"), ("thickness", "2")],
        );
        assert!(stripes.text.contains("transparent 4px)"));
        assert!(stripes.text.contains("background-size: auto;"));
        let dots = execute(
            "css-pattern-generator",
            "#123",
            &[
                ("pattern", "Dots"),
                ("thickness", "4"),
                ("angle", "inactive"),
            ],
        );
        assert!(dots.text.contains("#112233 2px, transparent 2px)"));
        let checker = execute(
            "css-pattern-generator",
            "#000",
            &[
                ("pattern", "Checkerboard"),
                ("angle", "inactive"),
                ("thickness", "inactive"),
            ],
        );
        assert!(
            checker
                .text
                .contains("#000000 0% 25%, #ffffff 25% 50%, #000000 50% 75%, #ffffff 75% 100%")
        );
        for value in ["0", "8.001", "NaN"] {
            bad("css-pattern-generator", "#123", &[("thickness", value)]);
        }
        bad("css-pattern-generator", "#123", &[("cell", "3")]);
        bad("css-pattern-generator", "#123", &[("cell", "129")]);
    }

    #[test]
    fn mesh_preserves_front_to_back_order_and_rejects_malformed_rows() {
        let output = execute(
            "mesh-gradient-generator",
            "#f00 0 0\n#00f 100 100",
            &[("spread", "150")],
        );
        assert!(output.text.find("#ff0000 0%").unwrap() < output.text.find("#0000ff 0%").unwrap());
        assert!(output.text.contains("ellipse 150% 150% at 100% 100%"));
        for input in [
            "#f00 0 0",
            "#f00 0 0\n\n#00f 0 0",
            "#f00 0\n#00f 0 0",
            "#f00 NaN 0\n#00f 0 0",
            "#f00 101 0\n#00f 0 0",
            "#f00 0 0 extra\n#00f 0 0",
        ] {
            bad("mesh-gradient-generator", input, &[]);
        }
        bad(
            "mesh-gradient-generator",
            &std::iter::repeat_n("#fff 0 0", 7)
                .collect::<Vec<_>>()
                .join("\n"),
            &[],
        );
        assert!(
            run(
                "mesh-gradient-generator",
                &std::iter::repeat_n("#fff 0 0", 6)
                    .collect::<Vec<_>>()
                    .join("\n"),
                &params(&[("spread", "10")])
            )
            .is_ok()
        );
    }

    #[test]
    fn button_states_focus_and_disabled_are_present_at_size_boundaries() {
        let output = execute(
            "css-button-generator",
            "#ABC",
            &[
                ("padding_x", "0"),
                ("padding_y", "32"),
                ("radius", "64"),
                ("font_size", "48"),
            ],
        );
        for phrase in [
            "background: #aabbcc;",
            ":hover:not(:disabled)",
            ":focus-visible",
            "outline-offset: 3px",
            ":disabled",
            "padding: 32px 0px;",
            "font-size: 48px;",
        ] {
            assert!(output.text.contains(phrase));
        }
        for (key, value) in [
            ("padding_x", "65"),
            ("padding_y", "33"),
            ("radius", "-1"),
            ("font_size", "9"),
        ] {
            bad("css-button-generator", "#fff", &[(key, value)]);
        }
    }

    #[test]
    fn translucent_panel_keeps_fallback_before_supported_effect_and_bounds() {
        let output = execute(
            "glassmorphism-generator",
            "#369",
            &[("opacity", "0"), ("blur", "40"), ("border_opacity", "1")],
        );
        assert!(
            output.text.find("background: #e8edf2;").unwrap()
                < output.text.find("@supports").unwrap()
        );
        assert!(output.text.contains("background: rgba(51, 102, 153, 0);"));
        assert!(output.text.contains("-webkit-backdrop-filter: blur(40px)"));
        for (key, value) in [
            ("opacity", "-0.01"),
            ("opacity", "1.01"),
            ("blur", "41"),
            ("border_opacity", "2"),
            ("radius", "65"),
        ] {
            bad("glassmorphism-generator", "#fff", &[(key, value)]);
        }
    }

    #[test]
    fn paired_shadows_mix_channels_and_flip_both_offsets() {
        let output = execute("neumorphism-generator", "#808080", &[]);
        assert!(
            output
                .text
                .contains("-8px -8px 16px #a0a0a0,\n    8px 8px 16px #606060")
        );
        for (light, first, second) in [
            ("NE", "8px -8px", "-8px 8px"),
            ("SW", "-8px 8px", "8px -8px"),
            ("SE", "8px 8px", "-8px -8px"),
        ] {
            let output = execute(
                "neumorphism-generator",
                "#808080",
                &[("mode", "Inset"), ("light", light)],
            );
            assert!(output.text.contains(&format!("inset {first} 16px #a0a0a0")));
            assert!(
                output
                    .text
                    .contains(&format!("inset {second} 16px #606060"))
            );
        }
        let zero = execute(
            "neumorphism-generator",
            "#fff",
            &[("distance", "0"), ("intensity", "0"), ("blur", "0")],
        );
        assert!(!zero.text.contains("-0px"));
        assert!(zero.text.contains("0px 0px 0px #ffffff"));
        bad("neumorphism-generator", "#fff", &[("intensity", "0.5001")]);
        bad("neumorphism-generator", "#fff", &[("distance", "33")]);
    }

    #[test]
    fn hard_edge_pressed_vector_and_reduced_motion_match_exported_shadow() {
        let output = execute(
            "neo-brutalism-generator",
            "#fff",
            &[
                ("shadow_x", "-32"),
                ("shadow_y", "0"),
                ("border_width", "12"),
                ("padding", "48"),
            ],
        );
        for phrase in [
            "box-shadow: -32px 0px 0px",
            "transform: translate(-32px, 0px);",
            "box-shadow: 0px 0px 0px",
            "prefers-reduced-motion: reduce",
            "transition: none;",
            ":focus-visible",
            "border: 12px solid",
        ] {
            assert!(output.text.contains(phrase));
        }
        for (key, value) in [
            ("border_width", "0"),
            ("border_width", "13"),
            ("shadow_x", "-33"),
            ("shadow_y", "33"),
            ("radius", "25"),
            ("padding", "49"),
        ] {
            bad("neo-brutalism-generator", "#fff", &[(key, value)]);
        }
    }

    #[test]
    fn shared_catalogue_matches_generated_outputs_and_covers_all_eight_ids() {
        let catalogue: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-design-generators.json"
        ))
        .expect("valid shared fixture JSON");
        assert_eq!(catalogue["schemaVersion"], 1);
        let cases = catalogue["cases"].as_array().unwrap();
        let mut covered = BTreeSet::new();
        for case in cases {
            let id = case["id"].as_str().unwrap();
            covered.insert(id);
            let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
            let output = run(id, case["input"].as_str().unwrap(), &params).unwrap();
            match case["expected"]["type"].as_str().unwrap() {
                "exact" => {
                    assert_eq!(
                        output.extension,
                        case["expected"]["extension"].as_str().unwrap(),
                        "{id}"
                    );
                    assert_eq!(
                        output.text,
                        case["expected"]["text"].as_str().unwrap(),
                        "{id}"
                    );
                }
                "json" => {
                    assert_eq!(output.extension, "json");
                    let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
                    assert_eq!(value, case["expected"]["value"], "{id}");
                }
                _ => panic!("Unsupported shared assertion"),
            }
        }
        assert_eq!(covered, TOOLS.iter().map(|tool| tool.id).collect());
    }
}
