//! Renderer-free original drawing completion and eraser batching.
//! Prepared for the next quick-tool slice; not mounted in the current build.
use super::comment_preferences::CommentTool;
use pdfcraft_engine::{Edit, LineEnding, Shape};
use pdfcraft_render::Annotation;

pub const MAX_POINTS: usize = 8192;

/// Preserve the original two-point slip threshold and tool-specific shape data.
pub fn drawn_shape(tool: CommentTool, points: &[[f64; 2]]) -> Option<Shape> {
    if points.len() > MAX_POINTS || !points.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    let (first, last) = (*points.first()?, *points.last()?);
    let far = (first[0] - last[0]).hypot(first[1] - last[1]) >= 2.;
    let rect = [
        first[0].min(last[0]),
        first[1].min(last[1]),
        first[0].max(last[0]),
        first[1].max(last[1]),
    ];
    let big = rect[2] - rect[0] >= 2. && rect[3] - rect[1] >= 2.;
    match tool {
        CommentTool::Ink if points.len() >= 2 => Some(Shape::Ink {
            strokes: vec![points.to_vec()],
        }),
        CommentTool::Line | CommentTool::Arrow if far => Some(Shape::Line {
            from: first,
            to: last,
            start: LineEnding::None,
            end: if tool == CommentTool::Arrow {
                LineEnding::OpenArrow
            } else {
                LineEnding::None
            },
        }),
        CommentTool::Rectangle if big => Some(Shape::Rectangle { rect }),
        CommentTool::Oval if big => Some(Shape::Oval { rect }),
        CommentTool::Polygon | CommentTool::Cloud if points.len() >= 3 => Some(Shape::Polygon {
            vertices: points.to_vec(),
            cloud: tool == CommentTool::Cloud,
        }),
        CommentTool::PolyLine if points.len() >= 2 => Some(Shape::PolyLine {
            vertices: points.to_vec(),
            start: LineEnding::None,
            end: LineEnding::None,
        }),
        _ => None,
    }
}

/// Erase eligible ink in descending annotation order, as one undo step. The
/// caller converts the original six-screen-pixel brush radius into user space.
pub fn erase_ink(
    annotations: &[Annotation],
    page: usize,
    path: &[[f64; 2]],
    radius: f64,
) -> Option<Edit> {
    if path.is_empty()
        || path.len() > MAX_POINTS
        || !radius.is_finite()
        || radius <= 0.
        || !path.iter().flatten().all(|v| v.is_finite())
    {
        return None;
    }
    let bounds = path.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ]
        },
    );
    let mut hits: Vec<_> = annotations
        .iter()
        .filter(|a| a.page == page && a.subtype == "Ink" && !a.locked && a.in_reply_to.is_none())
        .filter(|a| {
            let r = a.rect;
            f64::from(r[0]) <= bounds[2] + radius
                && f64::from(r[2]) >= bounds[0] - radius
                && f64::from(r[1]) <= bounds[3] + radius
                && f64::from(r[3]) >= bounds[1] - radius
        })
        .map(|a| a.index)
        .collect();
    hits.sort_unstable_by(|a, b| b.cmp(a));
    hits.dedup();
    if hits.is_empty() {
        return None;
    }
    Some(Edit::Batch {
        label: "Erase".into(),
        edits: hits
            .into_iter()
            .map(|index| Edit::EraseInk {
                page,
                index,
                path: path.to_vec(),
                radius,
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::{CommentTool, drawn_shape, erase_ink};
    use crate::pdf::PdfDocument;
    use pdfcraft_engine::{Edit, NewAnnotation, Shape, Style};
    #[test]
    fn completed_drawings_and_eraser_preserve_locked_ink_and_atomic_history() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(300., 400., 1)
            .unwrap();
        let mut document =
            PdfDocument::from_bytes("Drawings.pdf", bytes.as_ref().clone(), None).unwrap();
        for x in [40., 80., 120.] {
            let shape = drawn_shape(CommentTool::Ink, &[[x, 100.], [x, 200.]]).unwrap();
            document
                .apply(Edit::AddAnnotation(NewAnnotation {
                    page: 0,
                    style: Style::default_for(&shape),
                    shape,
                    contents: format!("Stroke {x}"),
                    author: "Drawing reviewer".into(),
                }))
                .unwrap();
        }
        document
            .apply(Edit::LockAnnotation {
                page: 0,
                index: 1,
                locked: true,
            })
            .unwrap();
        let edit = erase_ink(
            &document.info().annotations,
            0,
            &[[20., 150.], [150., 150.]],
            60.,
        )
        .unwrap();
        match &edit {
            Edit::Batch { edits, .. } => {
                assert_eq!(edits.len(), 2);
                assert!(matches!(edits[0], Edit::EraseInk { index: 2, .. }));
                assert!(matches!(edits[1], Edit::EraseInk { index: 0, .. }));
            }
            _ => panic!("Eraser must be one undo step"),
        }
        document.apply(edit).unwrap();
        assert_eq!(document.info().annotations.len(), 1);
        assert!(document.info().annotations[0].locked);
        document.undo().unwrap();
        assert_eq!(document.info().annotations.len(), 3);
        assert!(
            document
                .info()
                .annotations
                .iter()
                .any(|a| a.locked && a.contents.as_deref() == Some("Stroke 80"))
        );
        assert!(drawn_shape(CommentTool::Rectangle, &[[10., 10.], [10.5, 11.]]).is_none());
        assert!(drawn_shape(CommentTool::Rectangle, &[[f64::NAN, 10.], [20., 20.]]).is_none());
        assert!(matches!(
            drawn_shape(CommentTool::Cloud, &[[10., 10.], [80., 10.], [30., 70.]]),
            Some(Shape::Polygon { cloud: true, .. })
        ));
    }
}
