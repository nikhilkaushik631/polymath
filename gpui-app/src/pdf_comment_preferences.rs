//! Renderer-free original Reader comment tools and application-wide preferences.
//! Tool groups/defaults follow reader/crates/ui-egui/src/comments.rs.
use pdfcraft_engine::{LineEnding, Markup, NoteIcon, Shape, Style};
use pdfcraft_render::Annotation;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommentTool {
    Note,
    TextBox,
    Highlight,
    Underline,
    StrikeOut,
    Squiggly,
    Ink,
    Line,
    Arrow,
    Rectangle,
    Oval,
    Polygon,
    PolyLine,
    Cloud,
    Callout,
    Caret,
    ReplaceText,
    Attach,
    Eraser,
}

/// The quick-bar flyout groups, in Acrobat's order: Comment ▸, Highlight ▸, Draw ▸.
pub const GROUPS: [&[CommentTool]; 3] = [
    &[
        CommentTool::Note,
        CommentTool::TextBox,
        CommentTool::Callout,
        CommentTool::Attach,
    ],
    &[
        CommentTool::Highlight,
        CommentTool::Underline,
        CommentTool::StrikeOut,
        CommentTool::Squiggly,
        CommentTool::Caret,
        CommentTool::ReplaceText,
    ],
    &[
        CommentTool::Ink,
        CommentTool::Line,
        CommentTool::Arrow,
        CommentTool::Rectangle,
        CommentTool::Oval,
        CommentTool::PolyLine,
        CommentTool::Polygon,
        CommentTool::Cloud,
        CommentTool::Eraser,
    ],
];

pub const ALL: [CommentTool; 19] = [
    CommentTool::Eraser,
    CommentTool::ReplaceText,
    CommentTool::Attach,
    CommentTool::Polygon,
    CommentTool::PolyLine,
    CommentTool::Cloud,
    CommentTool::Callout,
    CommentTool::Caret,
    CommentTool::Note,
    CommentTool::TextBox,
    CommentTool::Highlight,
    CommentTool::Underline,
    CommentTool::StrikeOut,
    CommentTool::Squiggly,
    CommentTool::Ink,
    CommentTool::Line,
    CommentTool::Arrow,
    CommentTool::Rectangle,
    CommentTool::Oval,
];

impl CommentTool {
    pub fn command(self) -> &'static str {
        match self {
            Self::Note => "comment.note",
            Self::TextBox => "comment.freetext",
            Self::Highlight => "comment.highlight",
            Self::Underline => "comment.underline",
            Self::StrikeOut => "comment.strikeout",
            Self::Squiggly => "comment.squiggly",
            Self::Ink => "comment.ink",
            Self::Line => "comment.line",
            Self::Arrow => "comment.arrow",
            Self::Rectangle => "comment.square",
            Self::Oval => "comment.circle",
            Self::Polygon => "comment.polygon",
            Self::PolyLine => "comment.polyline",
            Self::Cloud => "comment.cloud",
            Self::Callout => "comment.callout",
            Self::Caret => "comment.caret",
            Self::ReplaceText => "comment.replace",
            Self::Attach => "comment.attach",
            Self::Eraser => "comment.eraser",
        }
    }

    pub fn from_command(id: &str) -> Option<Self> {
        ALL.into_iter().find(|t| t.command() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "Add a sticky note",
            Self::TextBox => "Add a text box",
            Self::Highlight => "Highlight",
            Self::Underline => "Underline",
            Self::StrikeOut => "Strikethrough",
            Self::Squiggly => "Squiggly underline",
            Self::Ink => "Draw",
            Self::Line => "Line",
            Self::Arrow => "Arrow",
            Self::Rectangle => "Rectangle",
            Self::Oval => "Oval",
            Self::Polygon => "Polygon",
            Self::PolyLine => "Connected lines",
            Self::Cloud => "Cloud",
            Self::Callout => "Add a callout",
            Self::Caret => "Insert text",
            Self::ReplaceText => "Replace text",
            Self::Attach => "Attach file",
            Self::Eraser => "Eraser",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Note => "message-square-plus",
            Self::TextBox => "type",
            Self::Highlight => "highlighter",
            Self::Underline => "underline",
            Self::StrikeOut => "strikethrough",
            Self::Squiggly => "spline",
            Self::Ink => "pencil",
            Self::Line => "minus",
            Self::Arrow => "move-right",
            Self::Rectangle => "square",
            Self::Oval => "circle",
            Self::Polygon => "pentagon",
            Self::PolyLine => "spline",
            Self::Cloud => "cloud",
            Self::Callout => "message-square-quote",
            Self::Caret => "text-cursor-input",
            Self::ReplaceText => "replace",
            Self::Attach => "paperclip",
            Self::Eraser => "eraser",
        }
    }

    pub fn group(self) -> usize {
        GROUPS.iter().position(|g| g.contains(&self)).unwrap_or(0)
    }

    pub fn markup(self) -> Option<Markup> {
        match self {
            Self::Highlight => Some(Markup::Highlight),
            Self::Underline => Some(Markup::Underline),
            Self::StrikeOut => Some(Markup::StrikeOut),
            Self::Squiggly => Some(Markup::Squiggly),
            _ => None,
        }
    }

    /// Tools that draw with a drag gesture.
    pub fn draws(self) -> bool {
        matches!(
            self,
            Self::Ink | Self::Line | Self::Arrow | Self::Rectangle | Self::Oval | Self::Eraser
        )
    }

    /// Tools that place points one click at a time (double-click or Enter finishes).
    pub fn clicks_points(self) -> bool {
        matches!(self, Self::Polygon | Self::PolyLine | Self::Cloud)
    }

    /// Whether the line-thickness control applies.
    pub fn has_width(self) -> bool {
        self.draws() || self.clicks_points()
    }

    /// A placeholder shape of this kind (for per-tool default styles).
    pub fn sample(self) -> Shape {
        match self {
            Self::Note => Shape::Note {
                at: [0.0; 2],
                icon: NoteIcon::Comment,
            },
            Self::TextBox => Shape::TextBox {
                rect: [0.0; 4],
                font_size: 12.0,
            },
            Self::Highlight | Self::Underline | Self::StrikeOut | Self::Squiggly => {
                Shape::TextMarkup {
                    kind: self.markup().unwrap_or(Markup::Highlight),
                    quads: Vec::new(),
                }
            }
            Self::Ink => Shape::Ink {
                strokes: Vec::new(),
            },
            Self::Line => Shape::Line {
                from: [0.0; 2],
                to: [0.0; 2],
                start: LineEnding::None,
                end: LineEnding::None,
            },
            Self::Arrow => Shape::Line {
                from: [0.0; 2],
                to: [0.0; 2],
                start: LineEnding::None,
                end: LineEnding::OpenArrow,
            },
            Self::Rectangle => Shape::Rectangle { rect: [0.0; 4] },
            Self::Oval => Shape::Oval { rect: [0.0; 4] },
            Self::Polygon => Shape::Polygon {
                vertices: Vec::new(),
                cloud: false,
            },
            Self::Cloud => Shape::Polygon {
                vertices: Vec::new(),
                cloud: true,
            },
            Self::PolyLine => Shape::PolyLine {
                vertices: Vec::new(),
                start: LineEnding::None,
                end: LineEnding::None,
            },
            Self::Callout => Shape::Callout {
                rect: [0.0; 4],
                knee: [0.0; 2],
                point: [0.0; 2],
                font_size: 10.0,
                ending: LineEnding::OpenArrow,
            },
            Self::Caret => Shape::Caret { rect: [0.0; 4] },
            Self::ReplaceText => Shape::TextMarkup {
                kind: Markup::StrikeOut,
                quads: Vec::new(),
            },
            Self::Eraser => Shape::Ink {
                strokes: Vec::new(),
            },
            Self::Attach => Shape::Attachment {
                at: [0.0; 2],
                icon: pdfcraft_engine::AttachIcon::PushPin,
                file: String::new(),
                data: Vec::new(),
            },
        }
    }
}

pub fn tool_for(a: &Annotation) -> Option<CommentTool> {
    Some(match (a.subtype.as_str(), a.intent.as_deref()) {
        ("Text", _) => CommentTool::Note,
        ("FreeText", Some("FreeTextCallout")) => CommentTool::Callout,
        ("FreeText", Some("FreeTextTypeWriter")) => return None,
        ("FreeText", _) => CommentTool::TextBox,
        ("Highlight", _) => CommentTool::Highlight,
        ("Underline", _) => CommentTool::Underline,
        ("StrikeOut", _) => CommentTool::StrikeOut,
        ("Squiggly", _) => CommentTool::Squiggly,
        ("Ink", _) => CommentTool::Ink,
        ("Line", _) => CommentTool::Line,
        ("Square", _) => CommentTool::Rectangle,
        ("Circle", _) => CommentTool::Oval,
        ("Polygon", Some("PolygonCloud")) => CommentTool::Cloud,
        ("Polygon", _) => CommentTool::Polygon,
        ("PolyLine", _) => CommentTool::PolyLine,
        ("Caret", _) => CommentTool::Caret,
        ("FileAttachment", _) => CommentTool::Attach,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommentStyle {
    pub color: [f64; 3],
    pub opacity: f64,
    pub width: f64,
    pub fill: Option<[f64; 3]>,
}
impl From<Style> for CommentStyle {
    fn from(style: Style) -> Self {
        Self {
            color: style.color,
            opacity: style.opacity,
            width: style.width,
            fill: style.fill,
        }
    }
}
impl CommentStyle {
    fn normalized(&self, fallback: Style) -> Style {
        let color = |candidate: [f64; 3], fallback: [f64; 3]| {
            if candidate.iter().all(|v| v.is_finite()) {
                candidate.map(|v| v.clamp(0., 1.))
            } else {
                fallback
            }
        };
        Style {
            color: color(self.color, fallback.color),
            opacity: if self.opacity.is_finite() {
                self.opacity.clamp(0., 1.)
            } else {
                fallback.opacity
            },
            width: if self.width.is_finite() {
                self.width.clamp(0., 1000.)
            } else {
                fallback.width
            },
            fill: self
                .fill
                .map(|fill| color(fill, fallback.fill.unwrap_or(fallback.color))),
        }
    }
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CommentPreferences {
    pub author: String,
    pub styles: BTreeMap<String, CommentStyle>,
    pub pinned: bool,
    pub group_tool: [CommentTool; 3],
}
impl Default for CommentPreferences {
    fn default() -> Self {
        Self {
            author: ["USER", "USERNAME", "LOGNAME"]
                .into_iter()
                .find_map(|name| std::env::var(name).ok().filter(|v| !v.trim().is_empty()))
                .unwrap_or_default(),
            styles: ALL
                .into_iter()
                .map(|tool| {
                    (
                        tool.command().into(),
                        Style::default_for(&tool.sample()).into(),
                    )
                })
                .collect(),
            pinned: false,
            group_tool: [CommentTool::Note, CommentTool::Highlight, CommentTool::Ink],
        }
    }
}
impl CommentPreferences {
    pub fn normalized(mut self) -> Self {
        self.author = self.author.chars().take(1024).collect();
        self.styles = ALL
            .into_iter()
            .map(|tool| (tool.command().into(), self.style(tool).into()))
            .collect();
        for (index, group) in GROUPS.iter().enumerate() {
            if !group.contains(&self.group_tool[index]) {
                self.group_tool[index] = group[0];
            }
        }
        self
    }
    pub fn style(&self, tool: CommentTool) -> Style {
        let default = Style::default_for(&tool.sample());
        self.styles
            .get(tool.command())
            .map(|value| value.normalized(default.clone()))
            .unwrap_or(default)
    }
    pub fn set_style(&mut self, tool: CommentTool, style: Style) {
        let normalized = CommentStyle::from(style).normalized(Style::default_for(&tool.sample()));
        self.styles.insert(tool.command().into(), normalized.into());
    }
    pub fn set_color(&mut self, tool: CommentTool, color: [f64; 3]) {
        let mut style = self.style(tool);
        style.color = color;
        self.set_style(tool, style);
    }
    pub fn set_width(&mut self, tool: CommentTool, width: f64) {
        let mut style = self.style(tool);
        style.width = width.clamp(0.5, 12.);
        self.set_style(tool, style);
    }
    pub fn set_opacity(&mut self, tool: CommentTool, opacity: f64) {
        let mut style = self.style(tool);
        style.opacity = if opacity.is_finite() {
            opacity.clamp(0.1, 1.)
        } else {
            1.
        };
        self.set_style(tool, style);
    }
    pub fn adopt_properties(
        &mut self,
        tool: CommentTool,
        color: Option<[f64; 3]>,
        opacity: f64,
        width: Option<f64>,
    ) {
        let mut style = self.style(tool);
        if let Some(color) = color {
            style.color = color;
        }
        style.opacity = opacity;
        if let Some(width) = width {
            style.width = width;
        }
        self.set_style(tool, style);
    }
    pub fn style_for_shape(&self, shape: &Shape) -> Style {
        let tool = match shape {
            Shape::Note { .. } => Some(CommentTool::Note),
            Shape::TextBox { .. } => Some(CommentTool::TextBox),
            Shape::TextMarkup { kind, .. } => Some(match kind {
                Markup::Highlight => CommentTool::Highlight,
                Markup::Underline => CommentTool::Underline,
                Markup::StrikeOut => CommentTool::StrikeOut,
                Markup::Squiggly => CommentTool::Squiggly,
            }),
            Shape::Ink { .. } => Some(CommentTool::Ink),
            Shape::Line { end, .. } => Some(if *end == LineEnding::OpenArrow {
                CommentTool::Arrow
            } else {
                CommentTool::Line
            }),
            Shape::Rectangle { .. } => Some(CommentTool::Rectangle),
            Shape::Oval { .. } => Some(CommentTool::Oval),
            Shape::Polygon { cloud, .. } => Some(if *cloud {
                CommentTool::Cloud
            } else {
                CommentTool::Polygon
            }),
            Shape::PolyLine { .. } => Some(CommentTool::PolyLine),
            Shape::Callout { .. } => Some(CommentTool::Callout),
            Shape::Caret { .. } => Some(CommentTool::Caret),
            Shape::Attachment { .. } => Some(CommentTool::Attach),
            _ => None,
        };
        tool.map(|tool| self.style(tool))
            .unwrap_or_else(|| Style::default_for(shape))
    }
}
#[cfg(test)]
mod tests {
    use super::{CommentPreferences, CommentTool};
    #[test]
    fn comment_defaults_round_trip_keep_tools_independent_and_validate_persisted_values() {
        let mut prefs = CommentPreferences::default();
        let note_before = prefs.style(CommentTool::Note);
        prefs.adopt_properties(
            CommentTool::Rectangle,
            Some([0.1, 0.2, 0.3]),
            0.4,
            Some(3.5),
        );
        prefs.author = "Review author".into();
        prefs.pinned = true;
        prefs.group_tool[2] = CommentTool::Rectangle;
        let serialized = serde_json::to_string(&prefs).unwrap();
        let mut reopened: CommentPreferences = serde_json::from_str(&serialized).unwrap();
        assert_eq!(reopened.style(CommentTool::Note), note_before);
        let rectangle = reopened.style_for_shape(&CommentTool::Rectangle.sample());
        assert_eq!(rectangle.color, [0.1, 0.2, 0.3]);
        assert_eq!(rectangle.opacity, 0.4);
        assert_eq!(rectangle.width, 3.5);
        assert_eq!(reopened.author, "Review author");
        assert!(reopened.pinned);
        reopened.styles.get_mut("comment.square").unwrap().width = f64::NAN;
        reopened.group_tool[0] = CommentTool::Eraser;
        let safe = reopened.normalized();
        assert_eq!(safe.style(CommentTool::Rectangle).width, 2.);
        assert_eq!(safe.group_tool[0], CommentTool::Note);
        assert_eq!(safe.style(CommentTool::Note), note_before);
    }
}
