//! Compatible v1 whiteboard data and geometry extracted from src/whiteboard.rs.
//! Rendering and event handling are independent of the legacy egui frontend.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
pub(crate) const MAX_OBJECTS: usize = 3_000;
pub(crate) const MAX_POINTS: usize = 20_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum InkStyle {
    Pencil,
    #[default]
    Pen,
    Marker,
    Brush,
    Highlighter,
}

impl InkStyle {
    pub(crate) const ALL: [Self; 5] = [
        Self::Pencil,
        Self::Pen,
        Self::Marker,
        Self::Brush,
        Self::Highlighter,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Pencil => "Pencil",
            Self::Pen => "Pen",
            Self::Marker => "Marker",
            Self::Brush => "Brush",
            Self::Highlighter => "Highlighter",
        }
    }

    pub(crate) fn stroke(self, size: f32) -> (f32, u8) {
        match self {
            Self::Pencil => ((size * 0.55).max(1.0), 210),
            Self::Pen => (size, 255),
            Self::Marker => ((size * 2.8).max(7.0), 185),
            Self::Brush => ((size * 2.0).max(4.0), 235),
            Self::Highlighter => ((size * 4.0).max(12.0), 75),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    Select,
    Ink(InkStyle),
    Eraser,
    Shape(ShapeKind),
    Note,
    Hand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShapeKind {
    Line,
    Rectangle,
    Ellipse,
    ArrowLine,
    Arrow,
    RoundedRectangle,
    Curve,
    Triangle,
    Pentagon,
    Diamond,
    Capsule,
    Parallelogram,
    RightTriangle,
    Hexagon,
    Star,
    Callout,
}

impl ShapeKind {
    pub(crate) const ALL: [Self; 16] = [
        Self::Line,
        Self::Rectangle,
        Self::ArrowLine,
        Self::Arrow,
        Self::Ellipse,
        Self::RoundedRectangle,
        Self::Curve,
        Self::Triangle,
        Self::Pentagon,
        Self::Diamond,
        Self::Capsule,
        Self::Parallelogram,
        Self::RightTriangle,
        Self::Hexagon,
        Self::Star,
        Self::Callout,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Line => "Line",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
            Self::ArrowLine => "Arrow line",
            Self::Arrow => "Arrow",
            Self::RoundedRectangle => "Round rect",
            Self::Curve => "Curve",
            Self::Triangle => "Triangle",
            Self::Pentagon => "Pentagon",
            Self::Diamond => "Diamond",
            Self::Capsule => "Capsule",
            Self::Parallelogram => "Parallelogram",
            Self::RightTriangle => "Right triangle",
            Self::Hexagon => "Hexagon",
            Self::Star => "Star",
            Self::Callout => "Callout",
        }
    }

    pub(crate) fn is_open(self) -> bool {
        matches!(self, Self::Line | Self::ArrowLine | Self::Curve)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum Kind {
    Ink {
        points: Vec<[f32; 2]>,
        color: [u8; 3],
        width: f32,
        opacity: u8,
        #[serde(default)]
        style: InkStyle,
    },
    Shape {
        shape: ShapeKind,
        size: [f32; 2],
        color: [u8; 3],
        width: f32,
        filled: bool,
    },
    Note {
        text: String,
        size: [f32; 2],
    },
    Image {
        data: String,
        mime: String,
        size: [f32; 2],
    },
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Object {
    pub(crate) id: u64,
    pub(crate) position: [f32; 2],
    pub(crate) rotation: f32,
    #[serde(default)]
    pub(crate) flip_x: bool,
    #[serde(default)]
    pub(crate) flip_y: bool,
    pub(crate) kind: Kind,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Board {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) objects: Vec<Object>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct BoardFile {
    pub(crate) version: u32,
    pub(crate) next_id: u64,
    pub(crate) active: u64,
    pub(crate) boards: Vec<Board>,
}

impl Default for BoardFile {
    fn default() -> Self {
        Self {
            version: 1,
            next_id: 2,
            active: 1,
            boards: vec![Board {
                id: 1,
                title: "Untitled board".into(),
                objects: Vec::new(),
            }],
        }
    }
}

pub(crate) fn rotate(point: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
}

pub(crate) fn constrained_square(start: [f32; 2], end: [f32; 2]) -> [f32; 2] {
    let edge = (end[0] - start[0]).abs().max((end[1] - start[1]).abs());
    [
        start[0] + edge.copysign(end[0] - start[0]),
        start[1] + edge.copysign(end[1] - start[1]),
    ]
}

pub(crate) fn constrained_line(start: [f32; 2], end: [f32; 2]) -> [f32; 2] {
    let delta = vec2(end[0] - start[0], end[1] - start[1]);
    let snapped = (delta.y.atan2(delta.x) / std::f32::consts::FRAC_PI_4).round()
        * std::f32::consts::FRAC_PI_4;
    let length = delta.length();
    [
        start[0] + length * snapped.cos(),
        start[1] + length * snapped.sin(),
    ]
}

pub(crate) fn arrow_head(end: Vec2) -> [Vec2; 3] {
    let length = end.length();
    if length < 0.001 {
        return [end; 3];
    }
    let direction = end / length;
    let side = vec2(-direction.y, direction.x);
    let head = (length * 0.28).clamp(4.0, 18.0).min(length * 0.8);
    let base = end - direction * head;
    [base + side * head * 0.48, end, base - side * head * 0.48]
}

pub(crate) fn rounded_points(size: [f32; 2], radius: f32) -> Vec<Vec2> {
    let (w, h) = (size[0], size[1]);
    let r = radius.min(w / 2.0).min(h / 2.0);
    if r < 0.5 {
        return vec![vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, h), vec2(0.0, h)];
    }
    let mut points = Vec::with_capacity(36);
    for (cx, cy, start) in [
        (w - r, r, -std::f32::consts::FRAC_PI_2),
        (w - r, h - r, 0.0),
        (r, h - r, std::f32::consts::FRAC_PI_2),
        (r, r, std::f32::consts::PI),
    ] {
        for step in 0..=8 {
            let angle = start + step as f32 * std::f32::consts::FRAC_PI_2 / 8.0;
            points.push(vec2(cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    points
}

pub(crate) fn shape_points(shape: ShapeKind, size: [f32; 2]) -> Vec<Vec2> {
    let (w, h) = (size[0], size[1]);
    match shape {
        ShapeKind::Line | ShapeKind::ArrowLine => vec![Vec2::ZERO, vec2(w, h)],
        ShapeKind::Curve => {
            let end = vec2(w, h);
            let length = end.length();
            let bend = if length > 0.001 {
                vec2(-h, w) / length * length.min(300.0) * 0.32
            } else {
                Vec2::ZERO
            };
            let control = end * 0.5 + bend;
            (0..=32)
                .map(|step| {
                    let t = step as f32 / 32.0;
                    control * (2.0 * (1.0 - t) * t) + end * t * t
                })
                .collect()
        }
        ShapeKind::Rectangle => {
            vec![vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, h), vec2(0.0, h)]
        }
        ShapeKind::Ellipse => (0..48)
            .map(|step| {
                let angle = step as f32 * std::f32::consts::TAU / 48.0;
                vec2(w / 2.0 * (1.0 + angle.cos()), h / 2.0 * (1.0 + angle.sin()))
            })
            .collect(),
        ShapeKind::RoundedRectangle => rounded_points(size, w.min(h).min(100.0) * 0.18),
        ShapeKind::Capsule => rounded_points(size, w.min(h) / 2.0),
        ShapeKind::Arrow => vec![
            vec2(0.0, h * 0.34),
            vec2(w * 0.59, h * 0.34),
            vec2(w * 0.59, 0.0),
            vec2(w, h * 0.5),
            vec2(w * 0.59, h),
            vec2(w * 0.59, h * 0.66),
            vec2(0.0, h * 0.66),
        ],
        ShapeKind::Triangle => vec![vec2(w / 2.0, 0.0), vec2(w, h), vec2(0.0, h)],
        ShapeKind::Pentagon => (0..5)
            .map(|step| {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + step as f32 * std::f32::consts::TAU / 5.0;
                vec2(w / 2.0 * (1.0 + angle.cos()), h / 2.0 * (1.0 + angle.sin()))
            })
            .collect(),
        ShapeKind::Diamond => vec![
            vec2(w / 2.0, 0.0),
            vec2(w, h / 2.0),
            vec2(w / 2.0, h),
            vec2(0.0, h / 2.0),
        ],
        ShapeKind::Parallelogram => vec![
            vec2(w * 0.25, 0.0),
            vec2(w, 0.0),
            vec2(w * 0.75, h),
            vec2(0.0, h),
        ],
        ShapeKind::RightTriangle => vec![vec2(0.0, 0.0), vec2(w, h), vec2(0.0, h)],
        ShapeKind::Hexagon => vec![
            vec2(w * 0.25, 0.0),
            vec2(w * 0.75, 0.0),
            vec2(w, h * 0.5),
            vec2(w * 0.75, h),
            vec2(w * 0.25, h),
            vec2(0.0, h * 0.5),
        ],
        ShapeKind::Star => (0..10)
            .map(|step| {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + step as f32 * std::f32::consts::TAU / 10.0;
                let radius = if step % 2 == 0 { 0.5 } else { 0.22 };
                vec2(
                    w * (0.5 + radius * angle.cos()),
                    h * (0.5 + radius * angle.sin()),
                )
            })
            .collect(),
        ShapeKind::Callout => vec![
            vec2(0.0, 0.0),
            vec2(w, 0.0),
            vec2(w, h * 0.76),
            vec2(w * 0.55, h * 0.76),
            vec2(w * 0.35, h),
            vec2(w * 0.35, h * 0.76),
            vec2(0.0, h * 0.76),
        ],
    }
}

pub(crate) fn shape_bounds(shape: ShapeKind, size: [f32; 2]) -> [f32; 4] {
    let mut points = shape_points(shape, size);
    if shape == ShapeKind::ArrowLine {
        points.extend(arrow_head(vec2(size[0], size[1])));
    }
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for point in points {
        bounds[0] = bounds[0].min(point.x);
        bounds[1] = bounds[1].min(point.y);
        bounds[2] = bounds[2].max(point.x);
        bounds[3] = bounds[3].max(point.y);
    }
    bounds
}

impl Object {
    pub(crate) fn valid(&self) -> bool {
        self.position
            .iter()
            .all(|n| n.is_finite() && n.abs() < 1_000_000.0)
            && self.rotation.is_finite()
            && match &self.kind {
                Kind::Ink { points, width, .. } => {
                    points.len() <= MAX_POINTS
                        && width.is_finite()
                        && *width > 0.0
                        && points
                            .iter()
                            .all(|p| p.iter().all(|n| n.is_finite() && n.abs() < 1_000_000.0))
                }
                Kind::Shape {
                    shape, size, width, ..
                } => {
                    width.is_finite()
                        && *width > 0.0
                        && size.iter().all(|n| {
                            n.is_finite() && (shape.is_open() || *n >= 0.0) && n.abs() < 1_000_000.0
                        })
                }
                Kind::Note { text, size } => {
                    text.len() < 32_000
                        && size
                            .iter()
                            .all(|n| n.is_finite() && *n > 0.0 && *n < 1_000_000.0)
                }
                Kind::Image { data, mime, size } => {
                    data.len() < 7 * 1024 * 1024
                        && data.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
                        })
                        && matches!(mime.as_str(), "image/png" | "image/jpeg" | "image/webp")
                        && valid_embedded_image(data)
                        && size
                            .iter()
                            .all(|n| n.is_finite() && *n > 0.0 && *n < 6_000.0)
                }
            }
    }
    pub(crate) fn local_point(&self, point: Vec2) -> Vec2 {
        let pivot = self.pivot();
        let rotated = rotate(
            point - vec2(self.position[0], self.position[1]) - pivot,
            -self.rotation,
        );
        vec2(
            rotated.x * if self.flip_x { -1.0 } else { 1.0 },
            rotated.y * if self.flip_y { -1.0 } else { 1.0 },
        ) + pivot
    }
    pub(crate) fn hit(&self, point: Vec2) -> bool {
        self.hit_with_radius(point, 5.0)
    }
    pub(crate) fn hit_with_radius(&self, point: Vec2, radius: f32) -> bool {
        let point = self.local_point(point);
        match &self.kind {
            Kind::Ink { points, width, .. } => {
                points.windows(2).any(|pair| {
                    distance_segment(
                        point,
                        vec2(pair[0][0], pair[0][1]),
                        vec2(pair[1][0], pair[1][1]),
                    ) <= radius + width / 2.0
                }) || points
                    .first()
                    .is_some_and(|p| (point - vec2(p[0], p[1])).length() <= radius + width / 2.0)
            }
            Kind::Shape {
                shape, size, width, ..
            } if shape.is_open() => {
                let points = shape_points(*shape, *size);
                let close_to_path = points.windows(2).any(|segment| {
                    distance_segment(point, segment[0], segment[1]) <= radius + width / 2.0
                });
                if *shape == ShapeKind::ArrowLine {
                    let head = arrow_head(vec2(size[0], size[1]));
                    close_to_path
                        || head.windows(2).any(|segment| {
                            distance_segment(point, segment[0], segment[1]) <= radius + width / 2.0
                        })
                } else {
                    close_to_path
                }
            }
            Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => {
                let (x0, x1) = (0.0_f32.min(size[0]), 0.0_f32.max(size[0]));
                let (y0, y1) = (0.0_f32.min(size[1]), 0.0_f32.max(size[1]));
                point.x >= x0 - radius
                    && point.y >= y0 - radius
                    && point.x <= x1 + radius
                    && point.y <= y1 + radius
            }
        }
    }
    pub(crate) fn local_bounds(&self) -> [f32; 4] {
        match &self.kind {
            Kind::Ink { points, .. } => {
                let mut b = [0.0_f32; 4];
                for point in points {
                    b[0] = b[0].min(point[0]);
                    b[1] = b[1].min(point[1]);
                    b[2] = b[2].max(point[0]);
                    b[3] = b[3].max(point[1]);
                }
                b
            }
            Kind::Shape { shape, size, .. } if shape.is_open() => shape_bounds(*shape, *size),
            Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => [
                0.0_f32.min(size[0]),
                0.0_f32.min(size[1]),
                0.0_f32.max(size[0]),
                0.0_f32.max(size[1]),
            ],
        }
    }
    pub(crate) fn pivot(&self) -> Vec2 {
        let b = self.local_bounds();
        vec2((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0)
    }
    pub(crate) fn world_point(&self, local: Vec2) -> Vec2 {
        let pivot = self.pivot();
        let relative = local - pivot;
        let flipped = vec2(
            relative.x * if self.flip_x { -1.0 } else { 1.0 },
            relative.y * if self.flip_y { -1.0 } else { 1.0 },
        );
        vec2(self.position[0], self.position[1]) + pivot + rotate(flipped, self.rotation)
    }
    pub(crate) fn world_bounds(&self) -> [f32; 4] {
        let local = self.local_bounds();
        let corners = [
            vec2(local[0], local[1]),
            vec2(local[2], local[1]),
            vec2(local[2], local[3]),
            vec2(local[0], local[3]),
        ];
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        for corner in corners {
            let p = self.world_point(corner);
            bounds[0] = bounds[0].min(p.x);
            bounds[1] = bounds[1].min(p.y);
            bounds[2] = bounds[2].max(p.x);
            bounds[3] = bounds[3].max(p.y);
        }
        bounds
    }
    pub(crate) fn write_svg(&self, out: &mut String) {
        let angle = self.rotation.to_degrees();
        let pivot = self.pivot();
        out.push_str(&format!(
            "<g transform=\"translate({} {}) rotate({angle}) scale({} {}) translate({} {})\">",
            self.position[0] + pivot.x,
            self.position[1] + pivot.y,
            if self.flip_x { -1 } else { 1 },
            if self.flip_y { -1 } else { 1 },
            -pivot.x,
            -pivot.y
        ));
        match &self.kind {
            Kind::Ink {
                points,
                color,
                width,
                opacity,
                style,
            } => {
                if let Some(first) = points.first() {
                    let color = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
                    if points.len() == 1 {
                        out.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{color}\" opacity=\"{}\"/>", first[0], first[1], width / 2.0, *opacity as f32 / 255.0));
                    } else {
                        let cap = if matches!(style, InkStyle::Marker | InkStyle::Highlighter) {
                            "square"
                        } else {
                            "round"
                        };
                        out.push_str(&format!("<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"round\" opacity=\"{}\" points=\"", *opacity as f32 / 255.0));
                        for p in points {
                            out.push_str(&format!("{},{} ", p[0], p[1]));
                        }
                        out.push_str("\"/>");
                    }
                }
            }
            Kind::Shape {
                shape,
                size,
                color,
                width,
                filled,
            } => {
                let color = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
                let fill = if *filled { color.as_str() } else { "none" };
                match shape {
                    ShapeKind::Line => out.push_str(&format!("<line x1=\"0\" y1=\"0\" x2=\"{}\" y2=\"{}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1])),
                    ShapeKind::Rectangle => out.push_str(&format!("<rect width=\"{}\" height=\"{}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1])),
                    ShapeKind::Ellipse => out.push_str(&format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0]/2.0, size[1]/2.0, size[0]/2.0, size[1]/2.0)),
                    ShapeKind::RoundedRectangle | ShapeKind::Capsule => {
                        let radius = if *shape == ShapeKind::Capsule {
                            size[0].min(size[1]) / 2.0
                        } else {
                            size[0].min(size[1]).min(100.0) * 0.18
                        };
                        out.push_str(&format!("<rect width=\"{}\" height=\"{}\" rx=\"{radius}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1]));
                    }
                    ShapeKind::ArrowLine => {
                        let head = arrow_head(vec2(size[0], size[1]));
                        out.push_str(&format!("<path d=\"M 0 0 L {} {} M {} {} L {} {} L {} {}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", size[0], size[1], head[0].x, head[0].y, head[1].x, head[1].y, head[2].x, head[2].y));
                    }
                    ShapeKind::Curve | ShapeKind::Arrow | ShapeKind::Triangle | ShapeKind::Pentagon | ShapeKind::Diamond | ShapeKind::Parallelogram | ShapeKind::RightTriangle | ShapeKind::Hexagon | ShapeKind::Star | ShapeKind::Callout => {
                        let points = shape_points(*shape, *size);
                        let points = points.iter().map(|point| format!("{},{}", point.x, point.y)).collect::<Vec<_>>().join(" ");
                        if shape.is_open() {
                            out.push_str(&format!("<polyline points=\"{points}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"));
                        } else {
                            out.push_str(&format!("<polygon points=\"{points}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linejoin=\"round\"/>"));
                        }
                    }
                }
            }
            Kind::Note { text, size } => {
                out.push_str(&format!("<rect width=\"{}\" height=\"{}\" rx=\"8\" fill=\"#fff3cc\" stroke=\"#dbc98a\"/>", size[0], size[1]));
                for (line, text) in text.lines().take(8).enumerate() {
                    out.push_str(&format!("<text x=\"12\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#263038\">{}</text>", 23 + line * 18, xml_escape(text)));
                }
            }
            Kind::Image { data, mime, size } => {
                out.push_str(&format!(
                    "<image width=\"{}\" height=\"{}\" href=\"data:{mime};base64,{data}\"/>",
                    size[0], size[1]
                ));
            }
        }
        out.push_str("</g>");
    }
}

pub(crate) fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub(crate) fn distance_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let length = ab.length_sq();
    if length <= f32::EPSILON {
        return (point - a).length();
    }
    let t = ((point - a).dot(ab) / length).clamp(0.0, 1.0);
    (point - (a + ab * t)).length()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vec2 {
    pub(crate) x: f32,
    pub(crate) y: f32,
}
pub(crate) fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}
impl Vec2 {
    pub(crate) const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub(crate) fn length(self) -> f32 {
        self.length_sq().sqrt()
    }
    pub(crate) fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    pub(crate) fn dot(self, v: Self) -> f32 {
        self.x * v.x + self.y * v.y
    }
}
impl std::ops::Add for Vec2 {
    type Output = Self;
    fn add(self, v: Self) -> Self {
        vec2(self.x + v.x, self.y + v.y)
    }
}
impl std::ops::Sub for Vec2 {
    type Output = Self;
    fn sub(self, v: Self) -> Self {
        vec2(self.x - v.x, self.y - v.y)
    }
}
impl std::ops::Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, v: f32) -> Self {
        vec2(self.x * v, self.y * v)
    }
}
impl std::ops::Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, v: f32) -> Self {
        vec2(self.x / v, self.y / v)
    }
}
impl BoardFile {
    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        let file = fs::File::open(path).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        file.take(32 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 32 * 1024 * 1024 {
            return Err("Whiteboards exceed 32 MiB".into());
        }
        let mut data: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let mut ids = std::collections::HashSet::new();
        if data.version != 1
            || data.boards.is_empty()
            || data.boards.len() > 100
            || !data.boards.iter().all(|b| {
                b.title.len() <= 200
                    && b.objects.len() <= MAX_OBJECTS
                    && ids.insert(b.id)
                    && b.objects.iter().all(|o| o.valid() && ids.insert(o.id))
            })
        {
            return Err("Unsupported or invalid whiteboard data; source preserved".into());
        }
        if !data.boards.iter().any(|b| b.id == data.active) {
            data.active = data.boards[0].id;
        }
        data.next_id = data
            .next_id
            .max(ids.into_iter().max().unwrap_or(0).saturating_add(1));
        Ok(data)
    }
    pub(crate) fn save(&self, path: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() > 32 * 1024 * 1024 {
            return Err("Whiteboards exceed 32 MiB".into());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp).map_err(|e| e.to_string())?;
        let result = file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .and_then(|_| fs::rename(&tmp, path));
        if let Err(e) = result {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        Ok(())
    }
    pub(crate) fn board(&self) -> Option<&Board> {
        self.boards.iter().find(|b| b.id == self.active)
    }
    pub(crate) fn board_mut(&mut self) -> Option<&mut Board> {
        self.boards.iter_mut().find(|b| b.id == self.active)
    }
}
pub(crate) fn svg(board: &Board, viewport: [f32; 4], selected: &[u64]) -> String {
    let [x, y, w, h] = viewport;
    let mut output = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{x} {y} {w} {h}\"><rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"white\"/>",
        w, h
    );
    for object in &board.objects {
        object.write_svg(&mut output);
        if selected.contains(&object.id) {
            let [a, b, c, d] = object.world_bounds();
            output.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#2a5f7e\" stroke-width=\"1.5\" stroke-dasharray=\"5 3\"/>",a-3.0,b-3.0,c-a+6.0,d-b+6.0));
        }
    }
    output.push_str("</svg>");
    output
}

fn valid_embedded_image(data: &str) -> bool {
    use base64::Engine as _;
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else {
        return false;
    };
    let Ok(reader) = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()
    else {
        return false;
    };
    reader.into_dimensions().is_ok_and(|(w, h)| {
        w > 0 && h > 0 && w <= 32768 && h <= 32768 && u64::from(w) * u64::from(h) <= 32_000_000
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_board_schema_roundtrip_preserves_all_shapes_and_transforms() {
        let mut data = BoardFile::default();
        for (i, shape) in ShapeKind::ALL.iter().enumerate() {
            data.boards[0].objects.push(Object {
                id: i as u64 + 2,
                position: [12.0, 24.0],
                rotation: 0.75,
                flip_x: true,
                flip_y: false,
                kind: Kind::Shape {
                    shape: *shape,
                    size: [120.0, 75.0],
                    color: [42, 95, 126],
                    width: 3.0,
                    filled: true,
                },
            });
        }
        let path = std::env::temp_dir().join(format!("gpui-board-{}.json", std::process::id()));
        data.save(&path).unwrap();
        let reopened = BoardFile::read(&path).unwrap();
        assert_eq!(reopened.boards[0].objects.len(), 16);
        assert!(reopened.next_id > 17);
        assert_eq!(
            serde_json::to_value(&data.boards).unwrap(),
            serde_json::to_value(&reopened.boards).unwrap()
        );
        let svg = svg(&reopened.boards[0], [-640.0, -360.0, 1280.0, 720.0], &[]);
        assert!(svg.contains("rotate("));
        assert!(svg.contains("scale(-1 1)"));
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn invalid_saved_board_remains_unchanged() {
        let path =
            std::env::temp_dir().join(format!("gpui-board-invalid-{}.json", std::process::id()));
        let bytes = b"{broken user data";
        std::fs::write(&path, bytes).unwrap();
        assert!(BoardFile::read(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn rotated_hit_test_and_xml_escaping_keep_existing_semantics() {
        let object = Object {
            id: 2,
            position: [10.0, 20.0],
            rotation: std::f32::consts::FRAC_PI_2,
            flip_x: true,
            flip_y: false,
            kind: Kind::Note {
                text: "<script>&quoted".into(),
                size: [100.0, 50.0],
            },
        };
        assert!(object.hit(object.world_point(vec2(50.0, 25.0))));
        let mut out = String::new();
        object.write_svg(&mut out);
        assert!(out.contains("&lt;script&gt;&amp;quoted"));
        assert!(!out.contains("<script>"));
    }
}
