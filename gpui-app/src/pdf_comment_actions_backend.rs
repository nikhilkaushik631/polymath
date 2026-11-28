//! Original Hide All and Comments-only summary operations.
//! View-only visibility and a separate unsaved summary preserve source history.
use super::PdfDocument;
use pdfcraft_engine::SummarySort;

impl PdfDocument {
    pub fn comments_hidden(&self) -> bool {
        self.session
            .get(self.id)
            .is_some_and(|document| document.comments_hidden())
    }
    pub fn set_comments_hidden(&mut self, hidden: bool) -> Result<(), String> {
        if self.session.get(self.id).is_none() {
            return Err("The PDF session is no longer available".into());
        }
        self.session.set_hide_comments(self.id, hidden);
        self.refresh_info()
    }
    pub fn create_comment_summary(&self, sort: SummarySort) -> Result<(String, Self), String> {
        let document = self
            .session
            .get(self.id)
            .ok_or("The PDF session is no longer available")?;
        let stem = std::path::Path::new(&document.name)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Document".into());
        let name = format!("Summary of comments on {stem}.pdf");
        let bytes = self
            .session
            .summarize_comments(self.id, sort)
            .map_err(|error| error.to_string())?;
        let summary = Self::from_created(&name, bytes)?;
        Ok((name, summary))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcraft_engine::{Edit, NewAnnotation, Shape, Style};
    #[test]
    fn hiding_comments_changes_raster_without_editing_source_and_summary_is_unsaved() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(300., 500., 1)
            .unwrap();
        let mut document =
            PdfDocument::from_bytes("Review.pdf", bytes.as_ref().clone(), None).unwrap();
        let shape = Shape::Rectangle {
            rect: [80., 80., 120., 120.],
        };
        document
            .apply(Edit::AddAnnotation(NewAnnotation {
                page: 0,
                shape,
                style: Style {
                    color: [1., 0., 0.],
                    opacity: 1.,
                    width: 2.,
                    fill: Some([1., 0., 0.]),
                },
                contents: "Native summary evidence".into(),
                author: "Reviewer".into(),
            }))
            .unwrap();
        let dirty = document.dirty();
        let generation = document.generation();
        let before = document.render_page(0, 1.).unwrap();
        let painted = before.pixels.get_pixel(100, 400).0;
        assert!(painted[0] > 200 && painted[1] < 40);
        document.set_comments_hidden(true).unwrap();
        assert!(document.comments_hidden());
        assert!(document.generation() > generation);
        assert_eq!(document.dirty(), dirty);
        assert_eq!(
            document
                .render_page(0, 1.)
                .unwrap()
                .pixels
                .get_pixel(100, 400)
                .0,
            [255, 255, 255, 255]
        );
        document.set_comments_hidden(false).unwrap();
        assert!(
            document
                .render_page(0, 1.)
                .unwrap()
                .pixels
                .get_pixel(100, 400)
                .0[1]
                < 40
        );
        let (name, mut summary) = document
            .create_comment_summary(SummarySort::Author)
            .unwrap();
        assert_eq!(name, "Summary of comments on Review.pdf");
        assert!(summary.dirty());
        assert!(summary.source.is_none());
        assert!(
            summary
                .page_text(0)
                .unwrap()
                .plain_text()
                .contains("Native summary evidence")
        );
        document.undo().unwrap();
        assert!(
            document.info.annotations.is_empty(),
            "Hide/show and summary do not add undo steps to the original"
        );
    }
}
