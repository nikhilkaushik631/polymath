//! Original floating comment composer edit construction. Unmounted next-slice draft.
use super::comment_preferences::{CommentPreferences, CommentTool};
use pdfcraft_engine::{Edit, LineEnding, NewAnnotation, NoteIcon, Shape};

#[derive(Clone, Debug)]
pub enum ComposerKind {
    Note,
    TextBox,
    Callout { point: [f64; 2] },
    Caret,
    Replace { quads: Vec<[f64; 8]> },
    Edit { index: usize },
}
impl ComposerKind {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Note => "Sticky note",
            Self::TextBox => "Text box",
            Self::Callout { .. } => "Callout",
            Self::Caret => "Inserted text",
            Self::Replace { .. } => "Replacement text",
            Self::Edit { .. } => "Edit comment",
        }
    }
    pub fn placeholder(&self) -> &'static str {
        match self {
            Self::TextBox | Self::Callout { .. } => "Type text",
            Self::Caret => "Text to insert",
            Self::Replace { .. } => "Replacement text",
            _ => "Add a comment",
        }
    }
}

/// Original text metrics: 40–300 pt width, 2 pt inset, 1.2 line spacing.
/// The annotation hangs from the chosen user-space top-left corner.
pub fn text_box_rect(at: [f64; 2], text: &str, font_size: f64) -> [f64; 4] {
    use pdfcraft_engine::annot_text::{text_width, wrap};
    let longest = text
        .lines()
        .map(|line| text_width(line, font_size))
        .fold(0., f64::max);
    let width = (longest + 8.).clamp(40., 300.);
    let lines = wrap(text, font_size, width - 4.).len().max(1);
    let height = lines as f64 * font_size * 1.2 + 6.;
    [at[0], at[1] - height, at[0] + width, at[1]]
}

pub fn command(
    page: usize,
    at: [f64; 2],
    kind: &ComposerKind,
    text: &str,
    preferences: &CommentPreferences,
) -> Result<Edit, String> {
    if !at.iter().all(|v| v.is_finite()) {
        return Err("The comment position is invalid.".into());
    }
    if text.len() > 1024 * 1024 {
        return Err("Keep a comment below 1 MB of text.".into());
    }
    if text.trim().is_empty() && !matches!(kind, ComposerKind::Edit { .. }) {
        return Err("Enter text before posting this comment.".into());
    }
    let text = text.trim_end().to_owned();
    let (tool, shape) = match kind {
        ComposerKind::Edit { index } => {
            return Ok(Edit::SetAnnotationContents {
                page,
                index: *index,
                text,
            });
        }
        ComposerKind::Replace { quads } => {
            if quads.is_empty()
                || quads.len() > 16_384
                || !quads.iter().flatten().all(|v| v.is_finite())
            {
                return Err("Select a valid text range to replace.".into());
            }
            return Ok(Edit::ReplaceText {
                page,
                quads: quads.clone(),
                text,
                author: preferences.author.clone(),
                strike: preferences.style(CommentTool::ReplaceText),
                caret: preferences.style(CommentTool::Caret),
            });
        }
        ComposerKind::Note => (
            CommentTool::Note,
            Shape::Note {
                at,
                icon: NoteIcon::Comment,
            },
        ),
        ComposerKind::TextBox => (
            CommentTool::TextBox,
            Shape::TextBox {
                rect: text_box_rect(at, &text, 12.),
                font_size: 12.,
            },
        ),
        ComposerKind::Callout { point } => {
            if !point.iter().all(|v| v.is_finite()) {
                return Err("The callout arrow position is invalid.".into());
            }
            let rect = text_box_rect(at, &text, 10.);
            let side = if point[0] < rect[0] {
                rect[0]
            } else if point[0] > rect[2] {
                rect[2]
            } else {
                (rect[0] + rect[2]) / 2.
            };
            (
                CommentTool::Callout,
                Shape::Callout {
                    rect,
                    knee: [(point[0] + side) / 2., (rect[1] + rect[3]) / 2.],
                    point: *point,
                    font_size: 10.,
                    ending: LineEnding::OpenArrow,
                },
            )
        }
        ComposerKind::Caret => (
            CommentTool::Caret,
            Shape::Caret {
                rect: [at[0] - 4., at[1] - 8., at[0] + 4., at[1]],
            },
        ),
    };
    Ok(Edit::AddAnnotation(NewAnnotation {
        page,
        shape,
        style: preferences.style(tool),
        contents: text,
        author: preferences.author.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::{CommentPreferences, CommentTool, ComposerKind, command};
    use crate::pdf::PdfDocument;
    #[test]
    fn original_composer_creates_real_callout_and_text_box_with_atomic_history() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(400., 500., 1)
            .unwrap();
        let mut doc =
            PdfDocument::from_bytes("Composer.pdf", bytes.as_ref().clone(), None).unwrap();
        let mut preferences = CommentPreferences {
            author: "Composer reviewer".into(),
            ..Default::default()
        };
        preferences.set_color(CommentTool::Callout, [0., 0.47, 0.84]);
        preferences.set_opacity(CommentTool::Callout, 0.45);
        doc.apply(
            command(
                0,
                [120., 400.],
                &ComposerKind::Callout { point: [50., 350.] },
                "First line\nSecond line  ",
                &preferences,
            )
            .unwrap(),
        )
        .unwrap();
        let info = doc.info();
        let callout = &info.annotations[0];
        assert_eq!(callout.subtype, "FreeText");
        assert_eq!(callout.intent.as_deref(), Some("FreeTextCallout"));
        assert_eq!(callout.contents.as_deref(), Some("First line\nSecond line"));
        assert_eq!(callout.author.as_deref(), Some("Composer reviewer"));
        assert!(callout.rect[0] <= 120. && callout.rect[3] >= 400.);
        doc.apply(
            command(
                0,
                [100., 300.],
                &ComposerKind::TextBox,
                "Paragraph\nSecond paragraph",
                &preferences,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(doc.info().annotations.len(), 2);
        doc.undo().unwrap();
        assert_eq!(doc.info().annotations.len(), 1);
        assert_eq!(
            doc.info().annotations[0].intent.as_deref(),
            Some("FreeTextCallout")
        );
        assert!(command(0, [f64::NAN, 0.], &ComposerKind::Note, "Note", &preferences).is_err());
        assert!(command(0, [10., 20.], &ComposerKind::Note, "  ", &preferences).is_err());
    }
}
