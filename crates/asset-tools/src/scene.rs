//! Original SVG scenes. Only validated values and escaped text enter markup.
use crate::model::*;
use std::fmt::Write as _;
pub fn number(v: f64) -> String {
    let s = format!("{v:0.8}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}
pub fn paint(c: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
pub fn opacity(c: [u8; 4]) -> String {
    number(f64::from(c[3]) / 255.)
}
pub fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
        .replace('\r', "&#13;")
}
pub fn data_uri(svg: &str) -> String {
    let mut s = String::from("data:image/svg+xml;charset=utf-8,");
    for b in svg.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            s.push(char::from(b));
        } else {
            let _ = write!(s, "%{b:02X}");
        }
    }
    s
}
pub fn start(w: u32, h: u32) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
    )
}
fn rect(c: [u8; 4], w: u32, h: u32) -> String {
    format!(
        r#"<rect width="{w}" height="{h}" fill="{}" fill-opacity="{}"/>"#,
        paint(c),
        opacity(c)
    )
}
pub fn mix(mut v: u64) -> u64 {
    v = v.wrapping_add(0x9e3779b97f4a7c15);
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}
pub fn unit(seed: u64, index: u64) -> f64 {
    (mix(seed ^ index) >> 11) as f64 / (1u64 << 53) as f64
}
pub fn css_noise(o: &CssNoiseOptions) -> Result<(String, String), Error> {
    let c = resolve_color(&o.color)?;
    let mut tile = start(240, 240);
    tile.push_str(&format!(r#"<defs><filter id="grain" filterUnits="userSpaceOnUse" x="0" y="0" width="240" height="240"><feTurbulence type="fractalNoise" baseFrequency="{}" numOctaves="{}" seed="0" stitchTiles="stitch"/><feColorMatrix type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 {} 0"/></filter></defs><rect width="240" height="240" filter="url(#grain)"/></svg>"#,number(f64::from(o.grain)/100.),o.detail,number(f64::from(o.strength)/100.)));
    let css = format!(
        "background-color: #{:02x}{:02x}{:02x}{:02x};\nbackground-image: url(\"{}\");",
        c[0],
        c[1],
        c[2],
        c[3],
        data_uri(&tile)
    );
    let mut scene = start(240, 240);
    scene.push_str(&rect(c, 240, 240));
    scene.push_str(
        tile.strip_prefix(&start(240, 240))
            .ok_or_else(|| Error::render("Could not assemble grain scene."))?,
    );
    Ok((scene, css))
}
pub fn background(o: &BackgroundOptions) -> Result<Option<String>, Error> {
    use BackgroundMode::*;
    if matches!(o.mode, Noise | Triangles) {
        return Ok(None);
    }
    let colors = o
        .colors
        .iter()
        .map(|c| resolve_color(c))
        .collect::<Result<Vec<_>, _>>()?;
    let mut svg = start(o.width, o.height);
    svg.push_str(&rect(colors[0], o.width, o.height));
    let w = f64::from(o.width);
    let h = f64::from(o.height);
    let s = f64::from(o.scale);
    let weight = f64::from(o.weight) / 100.;
    let stroke = s * weight / 2.;
    let fg = colors[1];
    let fill = paint(fg);
    let alpha = opacity(fg);
    match o.mode {
        Solid => {}
        Linear | Radial => {
            let mut stops = String::new();
            for (i, c) in colors.iter().enumerate() {
                let _ = write!(
                    stops,
                    r#"<stop offset="{}" stop-color="{}" stop-opacity="{}"/>"#,
                    number(i as f64 / (colors.len() - 1) as f64),
                    paint(*c),
                    opacity(*c)
                );
            }
            let gradient = if o.mode == Linear {
                let a = f64::from(o.angle).to_radians();
                let (dx, dy) = (a.sin(), -a.cos());
                let half = (dx.abs() * w + dy.abs() * h) / 2.;
                format!(
                    r#"<linearGradient id="color" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}">{stops}</linearGradient>"#,
                    number(w / 2. - dx * half),
                    number(h / 2. - dy * half),
                    number(w / 2. + dx * half),
                    number(h / 2. + dy * half)
                )
            } else {
                format!(
                    r#"<radialGradient id="color" gradientUnits="userSpaceOnUse" cx="{}" cy="{}" r="{}">{stops}</radialGradient>"#,
                    number(w / 2.),
                    number(h / 2.),
                    number(w.hypot(h) / 2.)
                )
            };
            // Gradients define the entire image, rather than compositing onto an extra base.
            svg = start(o.width, o.height);
            let _ = write!(
                svg,
                r#"<defs>{gradient}</defs><rect width="{}" height="{}" fill="url(#color)"/>"#,
                o.width, o.height
            );
        }
        Mesh => {
            for i in 0..7u64 {
                let c = colors[1 + i as usize % (colors.len() - 1)];
                let cx = unit(o.seed, i * 4) * w;
                let cy = unit(o.seed, i * 4 + 1) * h;
                let rx = (0.25 + 0.35 * unit(o.seed, i * 4 + 2)) * w;
                let ry = (0.25 + 0.35 * unit(o.seed, i * 4 + 3)) * h;
                let _ = write!(
                    svg,
                    r#"<defs><radialGradient id="mesh{i}"><stop stop-color="{}" stop-opacity="{}"/><stop offset="1" stop-color="{}" stop-opacity="0"/></radialGradient></defs><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="url(#mesh{i})"/>"#,
                    paint(c),
                    number(0.65 * f64::from(c[3]) / 255.),
                    paint(c),
                    number(cx),
                    number(cy),
                    number(rx),
                    number(ry)
                );
            }
        }
        Stripes | Diagonal => {
            // Direct vectors avoid raster-pattern resampling overshoot after rotation.
            let angle = f64::from(if o.mode == Diagonal { 45 } else { o.angle }).to_radians();
            let (dx, dy) = (angle.cos(), angle.sin());
            let projections = [0., w * dx, h * dy, w * dx + h * dy];
            let low = projections.iter().copied().fold(f64::INFINITY, f64::min);
            let high = projections
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let extent = w.hypot(h) + s;
            for k in (low / s).floor() as i32 - 1..=(high / s).ceil() as i32 + 1 {
                let left = f64::from(k) * s;
                let right = left + s * weight;
                let mut points = String::new();
                for (u, v) in [
                    (left, -extent),
                    (right, -extent),
                    (right, extent),
                    (left, extent),
                ] {
                    let _ = write!(
                        points,
                        "{}{},{}",
                        if points.is_empty() { "" } else { " " },
                        number(u * dx - v * dy),
                        number(u * dy + v * dx)
                    );
                }
                let _ = write!(
                    svg,
                    r#"<polygon points="{points}" fill="{fill}" fill-opacity="{alpha}"/>"#
                );
            }
        }
        Dots | Grid | Checker | Waves | Zigzag | Circles => {
            let mut body = String::new();
            let mut pw = s;
            let mut ph = s;
            let transform = String::new();
            match o.mode {
                Dots => {
                    let _ = write!(
                        body,
                        r#"<circle cx="{}" cy="{}" r="{}" fill="{fill}" fill-opacity="{alpha}"/>"#,
                        number(s / 2.),
                        number(s / 2.),
                        number((s * weight / 2.).max(1.))
                    );
                }
                Grid => {
                    let _ = write!(
                        body,
                        r#"<path d="M0 0H{s}V{s}H0Z" fill="none" stroke="{fill}" stroke-opacity="{alpha}" stroke-width="{}"/>"#,
                        number(stroke)
                    );
                }
                Checker => {
                    pw = 2. * s;
                    ph = 2. * s;
                    let _ = write!(
                        body,
                        r#"<path d="M0 0H{s}V{s}H0Z M{s} {s}H{pw}V{ph}H{s}Z" fill="{fill}" fill-opacity="{alpha}"/>"#
                    );
                }
                Waves => {
                    let mut points = String::new();
                    for i in 0..=64 {
                        let x = s * f64::from(i) / 64.;
                        let y = s / 2.
                            + s / 4. * (2. * std::f64::consts::PI * f64::from(i) / 64.).sin();
                        let _ = write!(
                            points,
                            "{}{},{}",
                            if i == 0 { "" } else { " " },
                            number(x),
                            number(y)
                        );
                    }
                    let _ = write!(
                        body,
                        r#"<polyline points="{points}" fill="none" stroke-linejoin="round" stroke="{fill}" stroke-opacity="{alpha}" stroke-width="{}"/>"#,
                        number(stroke)
                    );
                }
                Zigzag => {
                    pw = 2. * s;
                    let _ = write!(
                        body,
                        r#"<path d="M0 {}L{} 0L{s} {}L{} {s}L{pw} {}" fill="none" stroke-linejoin="round" stroke="{fill}" stroke-opacity="{alpha}" stroke-width="{}"/>"#,
                        number(s / 2.),
                        number(s / 2.),
                        number(s / 2.),
                        number(1.5 * s),
                        number(s / 2.),
                        number(stroke)
                    );
                }
                Circles => {
                    let _ = write!(
                        body,
                        r#"<circle cx="{}" cy="{}" r="{}" fill="none" stroke-linejoin="round" stroke="{fill}" stroke-opacity="{alpha}" stroke-width="{}"/>"#,
                        number(s / 2.),
                        number(s / 2.),
                        number(0.35 * s),
                        number(stroke)
                    );
                }
                _ => {}
            }
            let _ = write!(
                svg,
                r#"<defs><pattern id="pattern" patternUnits="userSpaceOnUse" width="{}" height="{}"{transform}>{body}</pattern></defs><rect width="{}" height="{}" fill="url(#pattern)"/>"#,
                number(pw),
                number(ph),
                o.width,
                o.height
            );
        }
        Noise | Triangles => {}
    }
    svg.push_str("</svg>");
    Ok(Some(svg))
}
pub fn placeholder(
    o: &PlaceholderOptions,
    font: &ttf_parser::Face<'_>,
) -> Result<(String, Vec<String>), Error> {
    placeholder_layer(o, font, true)
}
pub fn placeholder_layer(
    o: &PlaceholderOptions,
    font: &ttf_parser::Face<'_>,
    include_background: bool,
) -> Result<(String, Vec<String>), Error> {
    let bg = resolve_color(&o.background)?;
    let fg = resolve_color(&o.foreground)?;
    let mut svg = start(o.width, o.height);
    if include_background {
        svg.push_str(&rect(bg, o.width, o.height));
    }
    let w = f64::from(o.width);
    let h = f64::from(o.height);
    let fill = paint(fg);
    let alpha = f64::from(fg[3]) / 255.;
    match o.pattern {
        Pattern::None => {}
        Pattern::Cross => {
            let _ = write!(
                svg,
                r#"<path d="M0 0L{w} {h}M{w} 0L0 {h}" stroke="{fill}" stroke-opacity="{}" stroke-width="{}"/>"#,
                number(alpha * 0.25),
                number((w.min(h) / 200.).round().max(1.))
            );
        }
        Pattern::Grid => {
            let _ = write!(
                svg,
                r#"<defs><pattern id="grid" patternUnits="userSpaceOnUse" width="20" height="20"><path d="M0 20V0H20" fill="none" stroke="{fill}" stroke-opacity="{}"/></pattern></defs><rect width="{w}" height="{h}" fill="url(#grid)"/>"#,
                number(alpha * 0.15)
            );
        }
    }
    let shown = if o.text.is_empty() {
        format!("{} × {}", o.width, o.height)
    } else {
        o.text.replace("\r\n", "\n").replace('\r', "\n")
    };
    let lines = shown.split('\n').collect::<Vec<_>>();
    let mut missing = false;
    let max_advance = lines
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| {
                    let glyph = font.glyph_index(c);
                    if glyph.is_none() && !c.is_whitespace() {
                        missing = true;
                    }
                    glyph
                        .and_then(|g| font.glyph_hor_advance(g))
                        .map(f64::from)
                        .unwrap_or(f64::from(font.units_per_em()) * 0.6)
                })
                .sum::<f64>()
        })
        .fold(0., f64::max)
        / f64::from(font.units_per_em());
    let font_size = (if max_advance > 0. {
        w * 0.9 / max_advance
    } else {
        f64::INFINITY
    })
    .min(h * 0.8 / (lines.len() as f64 * 1.2))
    .min(h / 3.)
    .max(0.01);
    for (i, line) in lines.iter().enumerate() {
        let y = h / 2. + (i as f64 - (lines.len() - 1) as f64 / 2.) * font_size * 1.2;
        let _ = write!(
            svg,
            r#"<text x="{}" y="{}" text-anchor="middle" dominant-baseline="central" xml:space="preserve" font-family="Inter" font-weight="600" font-size="{}" fill="{fill}" fill-opacity="{}">{}</text>"#,
            number(w / 2.),
            number(y),
            number(font_size),
            number(alpha),
            xml(line)
        );
    }
    svg.push_str("</svg>");
    let mut notes=vec!["Text uses bundled Inter, fitted to the image; SVG exports outline glyphs and need no installed font.".into()];
    if missing {
        notes.push("Some characters are unavailable in bundled Inter and may appear as missing-glyph boxes. Emoji and non-Latin script coverage is limited.".into());
    }
    Ok((svg, notes))
}
