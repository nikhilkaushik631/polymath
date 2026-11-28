//! Original comment property edit semantics, independent of the renderer.
use super::PdfDocument;
use pdfcraft_engine::{CommentProps, Edit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropsTab {
    Appearance,
    General,
    ReviewHistory,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropsDraft {
    pub page: usize,
    pub index: usize,
    pub tab: PropsTab,
    pub original: CommentProps,
    pub edited: CommentProps,
}

pub fn edits(d: &PropsDraft) -> Vec<Edit> {
    let (o, e) = (&d.original, &d.edited);
    let mut out = Vec::new();
    // A locked comment refuses other changes: unlock first, lock last.
    if o.locked && !e.locked {
        out.push(Edit::LockAnnotation {
            page: d.page,
            index: d.index,
            locked: false,
        });
    }
    let color = (e.color != o.color).then_some(e.color).flatten();
    let opacity = ((e.opacity - o.opacity).abs() > 1e-6).then_some(e.opacity);
    let width = (e.width != o.width).then_some(e.width).flatten();
    let endings = (e.endings != o.endings)
        .then(|| e.endings.clone())
        .flatten();
    if e.restylable
        && (color.is_some() || opacity.is_some() || width.is_some() || endings.is_some())
    {
        out.push(Edit::StyleAnnotation {
            page: d.page,
            index: d.index,
            color,
            opacity,
            width,
            endings,
        });
    }
    let author = (e.author != o.author).then(|| e.author.clone());
    let subject = (e.subject != o.subject).then(|| e.subject.clone());
    let icon = (e.icon != o.icon).then_some(e.icon).flatten();
    if author.is_some() || subject.is_some() || icon.is_some() {
        out.push(Edit::SetAnnotationInfo {
            page: d.page,
            index: d.index,
            author,
            subject,
            icon,
        });
    }
    if !o.locked && e.locked {
        out.push(Edit::LockAnnotation {
            page: d.page,
            index: d.index,
            locked: true,
        });
    }
    out
}

impl PdfDocument {
    pub fn comment_properties(&self, page: usize, index: usize) -> Result<PropsDraft, String> {
        let props = self
            .session
            .get(self.id)
            .and_then(|doc| doc.comment_props(page, index))
            .ok_or("This comment is no longer available")?;
        Ok(PropsDraft {
            page,
            index,
            tab: PropsTab::Appearance,
            original: props.clone(),
            edited: props,
        })
    }
    pub fn apply_comment_properties(&mut self, draft: &PropsDraft) -> Result<(), String> {
        if self.comment_properties(draft.page, draft.index)?.original != draft.original {
            return Err(
                "This comment changed while Properties was open. Reopen Properties to continue."
                    .into(),
            );
        }
        let p = &draft.edited;
        if !p.opacity.is_finite() || !(0.0..=1.0).contains(&p.opacity) {
            return Err("Opacity must be between 0 and 100 percent".into());
        }
        if p.width
            .is_some_and(|width| !width.is_finite() || !(0.0..=1000.0).contains(&width))
        {
            return Err("Line thickness must be between 0 and 1000 points".into());
        }
        if p.color.is_some_and(|color| {
            color
                .into_iter()
                .any(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
        }) {
            return Err("Comment colors must contain finite values between zero and one".into());
        }
        if p.author.len() > 16_384 || p.subject.len() > 16_384 {
            return Err("Author and subject must each fit within 16,384 bytes".into());
        }
        let changes = edits(draft);
        if changes.is_empty() {
            return Ok(());
        }
        if draft.original.locked && p.locked {
            return Err("Unlock this comment before changing its properties".into());
        }
        self.apply(Edit::Batch {
            label: "Change comment properties".into(),
            edits: changes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcraft_engine::{NewAnnotation, NoteIcon, Shape, Style};
    #[test]
    fn rotated_cropped_markup_preserves_reading_order_and_shared_defaults_in_saved_pdf() {
        use crate::pdf::comment_preferences::{CommentPreferences, CommentTool};
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(400., 500., 1)
            .unwrap();
        let mut document =
            PdfDocument::from_bytes("Rotation.pdf", bytes.as_ref().clone(), None).unwrap();
        document
            .apply(Edit::SetPageBox {
                pages: vec![0],
                which: pdfcraft_engine::PageBox::Crop,
                spec: pdfcraft_engine::BoxSpec::Rect([20., 30., 320., 430.]),
            })
            .unwrap();
        document
            .apply(Edit::RotatePages {
                pages: vec![0],
                degrees: 90,
            })
            .unwrap();
        let quad = document.info().pages[0].view_rect_to_quad([40., 50., 160., 70.]);
        let expected = [70., 70., 70., 190., 90., 70., 90., 190.];
        for i in 0..8 {
            assert!((quad[i] - expected[i]).abs() < 0.001);
        }
        let mut prefs = CommentPreferences::default();
        prefs.author = "Native reviewer".into();
        prefs.adopt_properties(CommentTool::Highlight, Some([0.1, 0.7, 0.2]), 0.45, None);
        let shape = Shape::TextMarkup {
            kind: pdfcraft_engine::Markup::Highlight,
            quads: vec![quad],
        };
        document
            .apply(Edit::AddAnnotation(NewAnnotation {
                page: 0,
                style: prefs.style_for_shape(&shape),
                shape,
                contents: "Rotated reading order".into(),
                author: prefs.author,
            }))
            .unwrap();
        let saved = document.session.save_bytes(document.id).unwrap();
        let reopened = PdfDocument::from_bytes("Saved.pdf", saved.as_ref().clone(), None).unwrap();
        let annotation = &reopened.info().annotations[0];
        assert_eq!(annotation.author.as_deref(), Some("Native reviewer"));
        for i in 0..8 {
            assert!((annotation.quads[0][i] as f64 - expected[i]).abs() < 0.001);
        }
        let props = reopened
            .comment_properties(0, annotation.index)
            .unwrap()
            .original;
        assert!((props.opacity - 0.45).abs() < 0.001);
        for (actual, expected) in props.color.unwrap().into_iter().zip([0.1, 0.7, 0.2]) {
            assert!((actual - expected).abs() < 0.001);
        }
        document.undo().unwrap();
        assert!(document.info().annotations.is_empty());
        assert_eq!(document.info().pages[0].rotation, 90);
        assert_eq!(document.info().pages[0].crop, [20., 30., 320., 430.]);
    }
    #[test]
    fn comment_properties_apply_atomically_and_unlock_before_other_changes() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(300.0, 500.0, 1)
            .unwrap();
        let mut doc =
            PdfDocument::from_bytes("comments.pdf", bytes.as_ref().clone(), None).unwrap();
        doc.apply(Edit::AddAnnotation(NewAnnotation {
            page: 0,
            shape: Shape::Note {
                at: [50.0, 450.0],
                icon: NoteIcon::Comment,
            },
            style: Style::default(),
            contents: "Original note".into(),
            author: "Original author".into(),
        }))
        .unwrap();
        let index = doc
            .info()
            .annotations
            .iter()
            .find(|a| a.subtype == "Text")
            .unwrap()
            .index;
        let mut draft = doc.comment_properties(0, index).unwrap();
        draft.edited.author = "Review author".into();
        draft.edited.subject = "Proof".into();
        draft.edited.locked = true;
        doc.apply_comment_properties(&draft).unwrap();
        let locked = doc.comment_properties(0, index).unwrap();
        assert!(locked.edited.locked);
        assert_eq!(locked.edited.author, "Review author");
        let mut unlocked = locked.clone();
        unlocked.edited.locked = false;
        unlocked.edited.subject = "Corrected proof".into();
        doc.apply_comment_properties(&unlocked).unwrap();
        assert!(!doc.comment_properties(0, index).unwrap().edited.locked);
        doc.undo().unwrap();
        assert_eq!(
            doc.comment_properties(0, index).unwrap().edited,
            locked.edited
        );
        let mut invalid = locked;
        invalid.edited.opacity = f64::NAN;
        assert!(doc.apply_comment_properties(&invalid).is_err());
        assert_eq!(
            doc.comment_properties(0, index).unwrap().edited.subject,
            "Proof"
        );
    }
    #[test]
    fn comment_threads_status_and_checkmarks_survive_serialization_and_property_undo() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(300.0, 500.0, 1)
            .unwrap();
        let mut doc = PdfDocument::from_bytes("review.pdf", bytes.as_ref().clone(), None).unwrap();
        doc.apply(Edit::AddAnnotation(NewAnnotation {
            page: 0,
            shape: Shape::Note {
                at: [50., 450.],
                icon: NoteIcon::Comment,
            },
            style: Style::default(),
            contents: "Review this paragraph".into(),
            author: "Reviewer".into(),
        }))
        .unwrap();
        let root = doc
            .info
            .annotations
            .iter()
            .find(|a| a.subtype == "Text")
            .unwrap()
            .clone();
        let index = root.index;
        doc.apply(Edit::ReplyToAnnotation {
            page: 0,
            index,
            text: "Updated paragraph".into(),
            author: "Editor".into(),
        })
        .unwrap();
        doc.apply(Edit::SetAnnotationStatus {
            page: 0,
            index,
            state: pdfcraft_engine::ReviewState::Accepted,
            author: "Reviewer".into(),
        })
        .unwrap();
        doc.apply(Edit::MarkAnnotation {
            page: 0,
            index,
            marked: true,
            author: "Reviewer".into(),
        })
        .unwrap();
        let mut properties = doc.comment_properties(0, index).unwrap();
        properties.edited.subject = "Final proof".into();
        properties.edited.color = Some([0.0, 0.47, 0.84]);
        properties.edited.locked = true;
        doc.apply_comment_properties(&properties).unwrap();
        doc.undo().unwrap();
        assert_eq!(
            doc.comment_properties(0, index).unwrap().edited,
            properties.original
        );
        doc.redo().unwrap();
        let bytes = doc.session.save_bytes(doc.id).unwrap();
        let reopened =
            PdfDocument::from_bytes("saved-review.pdf", bytes.as_ref().clone(), None).unwrap();
        let root = reopened
            .info
            .annotations
            .iter()
            .find(|a| a.in_reply_to.is_none() && a.subtype == "Text")
            .unwrap();
        assert!(root.locked);
        let replies = reopened
            .info
            .annotations
            .iter()
            .filter(|a| a.in_reply_to == root.name && a.in_reply_to.is_some())
            .collect::<Vec<_>>();
        assert!(
            replies
                .iter()
                .any(|a| a.contents.as_deref() == Some("Updated paragraph")
                    && a.author.as_deref() == Some("Editor"))
        );
        assert!(
            replies
                .iter()
                .any(|a| a.state.as_deref() == Some("Accepted"))
        );
        assert!(
            replies
                .iter()
                .any(|a| a.is_mark() && a.state.as_deref() == Some("Marked"))
        );
        assert_eq!(
            reopened
                .comment_properties(0, root.index)
                .unwrap()
                .edited
                .subject,
            "Final proof"
        );
    }
}
