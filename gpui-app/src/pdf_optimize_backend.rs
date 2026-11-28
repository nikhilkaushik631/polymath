//! Copy-only PDF optimization. Jobs own their snapshot and never mutate the retained session.
use super::*;
use pdfcraft_engine::{Hidden, optimize::Settings, optimizer::OptimizeJob};

impl PdfDocument {
    pub fn optimization_job(
        &self,
        settings: &Settings,
        discard: &[Hidden],
    ) -> Result<(OptimizeJob, String, usize), String> {
        let doc = self
            .session
            .get(self.id)
            .ok_or("The PDF session has closed")?;
        self.session
            .optimize_job(self.id, settings, discard)
            .map(|job| (job, doc.name.clone(), doc.bytes.len()))
            .map_err(|error| error.to_string())
    }
    pub fn space_audit(&self) -> Vec<pdfcraft_engine::optimize::SpaceUse> {
        self.session
            .get(self.id)
            .map(|doc| doc.audit_space())
            .unwrap_or_default()
    }
    pub fn save_optimized_copy(path: &Path, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The optimized copy exceeds the 128 MB output limit".into());
        }
        write_new_file(path, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optimizing_and_cancelling_keep_the_original_session_unchanged() {
        let session = Session::new();
        let bytes = session
            .convert_to_pdf(
                "source.txt",
                &Arc::new(b"Keep this original PDF text".to_vec()),
            )
            .unwrap()
            .1;
        let doc = PdfDocument::from_bytes("source.pdf", (*bytes).clone(), None).unwrap();
        let generation = doc.generation();
        let (job, _, before) = doc.optimization_job(&Settings::default(), &[]).unwrap();
        let (optimized, _) = job.run(|_| true).unwrap();
        let reopened = PdfDocument::from_bytes("copy.pdf", (*optimized).clone(), None).unwrap();
        assert_eq!(reopened.info().pages.len(), 1);
        assert!(before > 0);
        let (job, _, _) = doc.optimization_job(&Settings::default(), &[]).unwrap();
        assert!(matches!(
            job.run(|_| false),
            Err(pdfcraft_engine::EditError::Cancelled)
        ));
        assert_eq!(doc.generation(), generation);
        assert!(!doc.dirty());
        assert!(!doc.can_undo());
        assert!(!doc.space_audit().is_empty());
    }
}
