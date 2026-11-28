//! Small SVG drawing backend for the original Polymath vector icon artwork.
use gpui::{prelude::*, *};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};
#[derive(Clone, Copy)]
pub struct Color32(u8, u8, u8, u8);
impl Color32 {
    pub const TRANSPARENT: Self = Self(0, 0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255, 255);
    pub fn from_gray(n: u8) -> Self {
        Self(n, n, n, 255)
    }
    pub fn from_rgba_unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(r, g, b, a)
    }
    pub fn linear_multiply(self, n: f32) -> Self {
        Self(
            self.0,
            self.1,
            self.2,
            (self.3 as f32 * n).clamp(0.0, 255.0) as u8,
        )
    }
    fn css(self) -> String {
        format!(
            "rgba({},{},{},{})",
            self.0,
            self.1,
            self.2,
            self.3 as f32 / 255.0
        )
    }
}
#[derive(Clone, Copy)]
pub struct Pos2 {
    pub x: f32,
    pub y: f32,
}
pub fn pos2(x: f32, y: f32) -> Pos2 {
    Pos2 { x, y }
}
pub fn vec2(x: f32, y: f32) -> Pos2 {
    pos2(x, y)
}
impl std::ops::Sub for Pos2 {
    type Output = Self;
    fn sub(self, p: Self) -> Self {
        pos2(self.x - p.x, self.y - p.y)
    }
}
impl std::ops::Add for Pos2 {
    type Output = Self;
    fn add(self, p: Self) -> Self {
        pos2(self.x + p.x, self.y + p.y)
    }
}
impl std::ops::Mul<f32> for Pos2 {
    type Output = Self;
    fn mul(self, n: f32) -> Self {
        pos2(self.x * n, self.y * n)
    }
}
#[derive(Clone, Copy)]
pub struct Rect {
    pub min: Pos2,
    pub max: Pos2,
}
impl Rect {
    pub fn from_min_max(min: Pos2, max: Pos2) -> Self {
        Self { min, max }
    }
    pub fn from_min_size(min: Pos2, size: Pos2) -> Self {
        Self {
            min,
            max: min + size,
        }
    }
    pub fn center(self) -> Pos2 {
        (self.min + self.max) * 0.5
    }
    pub fn size(self) -> Pos2 {
        self.max - self.min
    }
    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }
    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }
    pub fn shrink(self, n: f32) -> Self {
        Self {
            min: self.min + vec2(n, n),
            max: self.max - vec2(n, n),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Stroke {
    width: f32,
    color: Color32,
}
impl Stroke {
    pub const NONE: Self = Self {
        width: 0.0,
        color: Color32::TRANSPARENT,
    };
    pub fn new(width: f32, color: Color32) -> Self {
        Self { width, color }
    }
}
pub enum StrokeKind {
    Middle,
}
#[allow(non_camel_case_types)]
pub enum Align2 {
    CENTER_CENTER,
}
pub struct FontId {
    size: f32,
    bold: bool,
}
impl FontId {
    pub fn proportional(size: f32) -> Self {
        Self { size, bold: false }
    }
    pub fn semibold(size: f32) -> Self {
        Self { size, bold: true }
    }
}
pub struct Shape {
    points: Vec<Pos2>,
    stroke: Stroke,
    fill: Color32,
    closed: bool,
}
impl Shape {
    pub fn line(points: Vec<Pos2>, stroke: Stroke) -> Self {
        Self {
            points,
            stroke,
            fill: Color32::TRANSPARENT,
            closed: false,
        }
    }
    pub fn closed_line(points: Vec<Pos2>, stroke: Stroke) -> Self {
        Self {
            points,
            stroke,
            fill: Color32::TRANSPARENT,
            closed: true,
        }
    }
    pub fn convex_polygon(points: Vec<Pos2>, fill: Color32, stroke: Stroke) -> Self {
        Self {
            points,
            stroke,
            fill,
            closed: true,
        }
    }
}
pub struct Painter {
    svg: RefCell<String>,
}
impl Painter {
    fn new() -> Self {
        Self {
            svg: RefCell::new(String::new()),
        }
    }
    pub fn add(&self, s: Shape) {
        let points = s
            .points
            .iter()
            .map(|p| format!("{},{}", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" ");
        self.svg.borrow_mut().push_str(&format!("<{} points=\"{points}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",if s.closed{"polygon"}else{"polyline"},s.fill.css(),s.stroke.color.css(),s.stroke.width));
    }
    pub fn rect_stroke(&self, r: Rect, radius: f32, stroke: Stroke, _: StrokeKind) {
        self.svg.borrow_mut().push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{radius}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",r.min.x,r.min.y,r.width(),r.height(),stroke.color.css(),stroke.width));
    }
    pub fn rect_filled(&self, r: Rect, radius: f32, c: Color32) {
        self.svg.borrow_mut().push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{radius}\" fill=\"{}\"/>",
            r.min.x,
            r.min.y,
            r.width(),
            r.height(),
            c.css()
        ));
    }
    pub fn circle_stroke(&self, p: Pos2, r: f32, s: Stroke) {
        self.svg.borrow_mut().push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{r}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",p.x,p.y,s.color.css(),s.width));
    }
    pub fn circle_filled(&self, p: Pos2, r: f32, c: Color32) {
        self.svg.borrow_mut().push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{r}\" fill=\"{}\"/>",
            p.x,
            p.y,
            c.css()
        ));
    }
    pub fn text(&self, p: Pos2, _: Align2, text: impl AsRef<str>, font: FontId, c: Color32) {
        let text = text
            .as_ref()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        self.svg.borrow_mut().push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"{}\" dominant-baseline=\"central\" text-anchor=\"middle\" fill=\"{}\">{text}</text>",p.x,p.y,font.size,if font.bold{600}else{400},c.css()));
    }
}
pub fn writer_icon(name: &str, ink: gpui::Hsla, accent: gpui::Hsla, edge: f32) -> AnyElement {
    let to_color = |c: gpui::Hsla| {
        let c: gpui::Rgba = c.into();
        Color32(
            (c.r * 255.0) as u8,
            (c.g * 255.0) as u8,
            (c.b * 255.0) as u8,
            (c.a * 255.0) as u8,
        )
    };
    let c = to_color(ink);
    let a = to_color(accent);
    let key = format!("{name}-{}-{}", c.css(), a.css());
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<RenderImage>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(image) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return gpui::img(image)
            .size(crate::theme::scaled(edge))
            .into_any_element();
    }
    let painter = Painter::new();
    super::writer_icons::paint(
        &painter,
        Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0, 20.0)),
        name,
        c,
        a,
    );
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\" viewBox=\"0 0 20 20\">{}</svg>",
        painter.svg.into_inner()
    );
    static FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    let mut options = resvg::usvg::Options::default();
    options.fontdb = FONTS
        .get_or_init(|| {
            let mut fonts = resvg::usvg::fontdb::Database::new();
            fonts.load_font_data(
                include_bytes!("../../../../reader/assets/fonts/Inter-Regular.ttf").to_vec(),
            );
            fonts.load_font_data(
                include_bytes!("../../../../reader/assets/fonts/Inter-SemiBold.ttf").to_vec(),
            );
            Arc::new(fonts)
        })
        .clone();
    if let Ok(tree) = resvg::usvg::Tree::from_str(&svg, &options) {
        if let Some(mut pixels) = resvg::tiny_skia::Pixmap::new(40, 40) {
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::identity(),
                &mut pixels.as_mut(),
            );
            let mut bytes = pixels.data().to_vec();
            for p in bytes.chunks_exact_mut(4) {
                let alpha = p[3] as u32;
                if alpha > 0 && alpha < 255 {
                    for c in &mut p[..3] {
                        *c = ((*c as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
                    }
                }
                p.swap(0, 2);
            }
            if let Some(image) = image::RgbaImage::from_raw(40, 40, bytes) {
                let image = Arc::new(RenderImage::new(vec![image::Frame::new(image)]));
                if let Ok(mut cache) = cache.lock() {
                    cache.insert(key, image.clone());
                }
                return gpui::img(image)
                    .size(crate::theme::scaled(edge))
                    .into_any_element();
            }
        }
    }
    div().size(crate::theme::scaled(edge)).into_any_element()
}
