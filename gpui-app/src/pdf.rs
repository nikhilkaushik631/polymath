//! Retained PDF engine sessions. All parsing, rendering and edits run on workers.
//! No GPUI types live here, and opening a file never writes to its source.
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use image::RgbaImage;
use pdfcraft_engine::{DocId, Edit, Session};
use pdfcraft_render::{DocInfo, PageText, RenderRequest, RenderedPage, RequestKind};

#[path = "pdf_combine_backend.rs"]
mod combine_backend;
pub use combine_backend::CombineSource;

#[path = "pdf_operations.rs"]
mod operations;
pub use operations::{PdfSource, SplitPlan, parse_pages};

#[path = "pdf_forms_backend.rs"]
mod forms_backend;
pub use forms_backend::{FieldDraft, FieldTab, FieldTool};

#[path = "pdf_form_data_backend.rs"]
mod form_data_backend;

#[path = "pdf_comment_actions_backend.rs"]
mod comment_actions_backend;

#[path = "pdf_comment_drawing.rs"]
pub(crate) mod comment_drawing;
#[path = "pdf_comment_preferences.rs"]
pub(crate) mod comment_preferences;
#[path = "pdf_comments_backend.rs"]
pub(crate) mod comments_backend;

#[path = "pdf_print_backend.rs"]
pub(crate) mod print_backend;

#[path = "pdf_optimize_backend.rs"]
mod optimize_backend;

pub const MAX_PDF_BYTES: u64 = 128 * 1024 * 1024;
const MAX_RENDER_PIXELS: f32 = 4_000_000.0;
const MAX_RENDER_SIDE: f32 = 3000.0;
const RENDER_TIMEOUT: Duration = Duration::from_secs(25);

#[derive(Clone, Debug)]
pub struct PdfPage {
    pub page: usize,
    pub generation: u64,
    /// Actual raster scale, which may be lower than requested to fit the budget.
    pub scale: f32,
    pub pixels: Arc<RgbaImage>,
    pub text: Arc<PageText>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SearchMatch {
    pub page: usize,
    pub glyphs: std::ops::Range<usize>,
    pub rectangles: Vec<[f32; 4]>,
    pub text: String,
}

#[derive(Clone, Copy, Debug)]
pub enum PdfExport {
    Text,
    Png,
    PagePdf,
    Docx,
    Html,
    Rtf,
    Attachment(usize),
}

pub struct PdfDocument {
    session: Session,
    id: DocId,
    info: DocInfo,
    source: Option<PathBuf>,
    request_tag: u64,
}

impl std::fmt::Debug for PdfDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfDocument")
            .field("pages", &self.info.pages.len())
            .field("dirty", &self.dirty())
            .field("generation", &self.generation())
            .finish()
    }
}

impl PdfDocument {
    pub fn open(path: &Path, password: Option<&str>) -> Result<Self, String> {
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        let bytes = read_bounded(&path, MAX_PDF_BYTES)?;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy();
        let mut document = Self::from_bytes(&name, bytes, password)?;
        document.source = Some(path);
        Ok(document)
    }

    pub fn from_bytes(name: &str, bytes: Vec<u8>, password: Option<&str>) -> Result<Self, String> {
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The PDF exceeds the 128 MB preview limit".into());
        }
        let mut session = Session::new();
        let id = session
            .open(name, None, Arc::new(bytes), password)
            .map_err(|e| e.to_string())?;
        let info = session
            .get(id)
            .ok_or("The PDF session did not retain the document")?
            .info
            .clone();
        if info.pages.is_empty() {
            return Err("The PDF has no displayable pages".into());
        }
        Ok(Self {
            session,
            id,
            info,
            source: None,
            request_tag: 0,
        })
    }

    pub fn info(&self) -> &DocInfo {
        &self.info
    }
    pub fn form_fields(&self) -> Arc<Vec<pdfcraft_engine::FormField>> {
        self.session
            .get(self.id)
            .map(|document| document.form.clone())
            .unwrap_or_default()
    }
    pub fn signatures(&self) -> Arc<Vec<pdfcraft_engine::SignatureInfo>> {
        self.session
            .get(self.id)
            .map(|document| document.signatures.clone())
            .unwrap_or_default()
    }
    pub fn set_layer_visible(&mut self, layer: usize, visible: bool) -> Result<(), String> {
        if layer >= self.info.layers.len() {
            return Err("This layer no longer exists".into());
        }
        self.session.set_layer_visible(self.id, layer, visible);
        self.refresh_info()
    }
    pub fn narration_source(&self) -> Option<pdfcraft_engine::export::ExportSource> {
        self.session
            .get(self.id)
            .map(|document| document.export_source())
    }
    pub fn print_bytes(&self) -> Result<Vec<u8>, String> {
        let settings = pdfcraft_engine::print::Settings {
            pages: (0..self.info.pages.len()).collect(),
            ..Default::default()
        };
        self.session
            .print_pdf(self.id, &settings)
            .map_err(|error| error.to_string())
    }
    pub fn dirty(&self) -> bool {
        self.session.get(self.id).is_some_and(|d| d.dirty)
    }
    pub fn generation(&self) -> u64 {
        self.session.get(self.id).map_or(0, |d| d.edit_generation())
    }
    pub fn can_undo(&self) -> bool {
        self.session
            .get(self.id)
            .is_some_and(|d| d.can_undo().is_some())
    }
    pub fn can_redo(&self) -> bool {
        self.session
            .get(self.id)
            .is_some_and(|d| d.can_redo().is_some())
    }

    pub fn render_page(&mut self, page: usize, requested_scale: f32) -> Result<PdfPage, String> {
        let info = self
            .info
            .pages
            .get(page)
            .ok_or("This page does not exist")?;
        let scale = bounded_scale(info.width, info.height, requested_scale)?;
        let rendered = self.request(page, RequestKind::Pixels, scale)?;
        let pixels = RgbaImage::from_raw(rendered.width, rendered.height, rendered.rgba.to_vec())
            .ok_or("The PDF renderer returned an invalid pixel buffer")?;
        let mut warnings = rendered
            .warnings
            .iter()
            .map(|w| format!("{w:?}"))
            .collect::<Vec<_>>();
        let text = match self.page_text(page) {
            Ok(text) => text,
            Err(error) => {
                warnings.push(format!("Text extraction: {error}"));
                Arc::new(PageText::default())
            }
        };
        Ok(PdfPage {
            page,
            generation: self.generation(),
            scale,
            pixels: Arc::new(pixels),
            text,
            warnings,
        })
    }

    pub fn thumbnail(&mut self, page: usize) -> Result<RgbaImage, String> {
        let info = self
            .info
            .pages
            .get(page)
            .ok_or("This page does not exist")?;
        let scale = bounded_scale(
            info.width,
            info.height,
            (180.0 / info.width).min(220.0 / info.height),
        )?;
        let rendered = self.request(page, RequestKind::Pixels, scale)?;
        RgbaImage::from_raw(rendered.width, rendered.height, rendered.rgba.to_vec())
            .ok_or_else(|| "The PDF renderer returned an invalid thumbnail".into())
    }

    pub fn page_text(&mut self, page: usize) -> Result<Arc<PageText>, String> {
        self.request(page, RequestKind::Text, 1.0)?
            .text
            .ok_or_else(|| "The PDF renderer returned no text layer".into())
    }

    /// Search a page at a time so the host can show progress and cancel between pages.
    pub fn search_page(
        &mut self,
        page: usize,
        query: &str,
        case_sensitive: bool,
        whole_words: bool,
    ) -> Result<Vec<SearchMatch>, String> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        if query.len() > 4096 {
            return Err("Search text is limited to 4,096 bytes".into());
        }
        let text = self.page_text(page)?;
        Ok(text
            .find_opts(query, case_sensitive, whole_words)
            .into_iter()
            .take(10_000)
            .map(|glyphs| SearchMatch {
                page,
                rectangles: text.line_rects(glyphs.clone()),
                text: text.text_of(glyphs.clone()),
                glyphs,
            })
            .collect())
    }

    fn request(
        &mut self,
        page: usize,
        kind: RequestKind,
        scale: f32,
    ) -> Result<RenderedPage, String> {
        if page >= self.info.pages.len() {
            return Err("This page does not exist".into());
        }
        self.request_tag = self
            .request_tag
            .checked_add(1)
            .ok_or("PDF request counter exhausted")?;
        let tag = self.request_tag;
        let document = self
            .session
            .get(self.id)
            .ok_or("The PDF session has closed")?;
        // At most one requested page and one returned raster belong to this adapter.
        // The engine pool has its own malformed-input watchdog and result budget.
        while document.renderer.try_recv().is_some() {}
        document.renderer.set_queue(vec![RenderRequest {
            page,
            kind,
            scale,
            tag,
            tile: None,
        }]);
        let start = Instant::now();
        loop {
            if let Some(result) = document.renderer.try_recv() {
                if result.request.tag != tag {
                    continue;
                }
                if let Some(error) = &result.error {
                    return Err(error.clone());
                }
                if kind == RequestKind::Pixels
                    && (u64::from(result.width) * u64::from(result.height) > 4_010_000
                        || result.width > 3001
                        || result.height > 3001)
                {
                    return Err("The PDF raster exceeded its preview budget".into());
                }
                return Ok(result);
            }
            if start.elapsed() > RENDER_TIMEOUT {
                document.renderer.set_queue(Vec::new());
                return Err("The PDF page took too long to render".into());
            }
            std::thread::sleep(Duration::from_millis(4));
        }
    }

    pub fn apply(&mut self, edit: Edit) -> Result<(), String> {
        self.session
            .apply(self.id, edit)
            .map_err(|e| e.to_string())?;
        self.refresh_info()
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.session.undo(self.id).map_err(|e| e.to_string())?;
        self.refresh_info()
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.session.redo(self.id).map_err(|e| e.to_string())?;
        self.refresh_info()
    }
    fn refresh_info(&mut self) -> Result<(), String> {
        self.info = self
            .session
            .get(self.id)
            .ok_or("The PDF session has closed")?
            .info
            .clone();
        Ok(())
    }

    pub fn recognize_page(&mut self, page: usize) -> Result<(), String> {
        let info = self
            .info
            .pages
            .get(page)
            .ok_or("This page does not exist")?;
        let scale = bounded_scale(info.width, info.height, 144.0 / 72.0)?;
        if scale < 1.0 {
            return Err("This page is too large for the local OCR memory budget".into());
        }
        let found = self.session.recognize_text(
            self.id,
            &[page],
            pdfcraft_engine::ocr::OcrSettings {
                dpi: scale * 72.0,
                ..Default::default()
            },
        )?;
        self.refresh_info()?;
        if found.iter().all(|page| page.words.is_empty()) {
            return Err(found
                .iter()
                .filter_map(|page| page.skipped.clone())
                .collect::<Vec<_>>()
                .join("; "));
        }
        Ok(())
    }

    pub fn export_copy(
        &mut self,
        path: &Path,
        format: PdfExport,
        page: usize,
    ) -> Result<(), String> {
        let bytes = match format {
            PdfExport::Text => {
                let mut text = String::new();
                for page in 0..self.info.pages.len() {
                    if !text.is_empty() {
                        text.push_str("\n\u{c}\n");
                    }
                    text.push_str(&self.page_text(page)?.plain_text());
                    if text.len() > 32 * 1024 * 1024 {
                        return Err("Text export exceeds the 32 MB limit".into());
                    }
                }
                text.into_bytes()
            }
            PdfExport::Png => {
                let page = self.render_page(page, 2.0)?;
                pdfcraft_engine::export::encode_png(
                    page.pixels.width(),
                    page.pixels.height(),
                    page.pixels.as_raw(),
                )?
            }
            PdfExport::PagePdf => self
                .session
                .extract(self.id, &[page])
                .map_err(|e| e.to_string())?
                .as_ref()
                .clone(),
            PdfExport::Docx | PdfExport::Html | PdfExport::Rtf => {
                let doc = self
                    .session
                    .get(self.id)
                    .ok_or("The PDF session has closed")?;
                let format = match format {
                    PdfExport::Docx => pdfcraft_engine::compare::OfficeFormat::Docx,
                    PdfExport::Html => pdfcraft_engine::compare::OfficeFormat::Html,
                    _ => pdfcraft_engine::compare::OfficeFormat::Rtf,
                };
                doc.export_office(format)
            }
            PdfExport::Attachment(index) => {
                let doc = self
                    .session
                    .get(self.id)
                    .ok_or("The PDF session has closed")?;
                let attachment = doc
                    .info
                    .attachments
                    .get(index)
                    .ok_or("This attachment no longer exists")?;
                if attachment
                    .size
                    .is_some_and(|size| size as u64 > MAX_PDF_BYTES)
                {
                    return Err("The attachment exceeds the 128 MB output limit".into());
                }
                pdfcraft_render::attachment_data(&doc.bytes, doc.password.as_deref(), attachment)?
            }
        };
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The exported file exceeds the 128 MB output limit".into());
        }
        write_new_file(path, &bytes)
    }

    /// Save to a new destination. Existing files, including the original, are never replaced.
    /// Failed writes retain the engine's dirty state; callers can offer another destination.
    pub fn save_copy(&mut self, path: &Path) -> Result<(), String> {
        if path
            .extension()
            .and_then(|s| s.to_str())
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("pdf"))
        {
            return Err("Choose a filename ending in .pdf".into());
        }
        if self
            .source
            .as_ref()
            .is_some_and(|source| path.canonicalize().ok().as_ref() == Some(source))
        {
            return Err("Choose a new filename to preserve the original PDF".into());
        }
        let bytes = self
            .session
            .save_bytes(self.id)
            .map_err(|e| e.to_string())?;
        write_new_file(path, &bytes)?;
        self.session
            .mark_saved(self.id, bytes, Some(path.to_string_lossy().into_owned()))
            .map_err(|e| e.to_string())?;
        self.refresh_info()
    }
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Could not create {}: {e}", path.display()))?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(format!("Could not save file: {error}"));
    }
    Ok(())
}

fn bounded_scale(width: f32, height: f32, requested: f32) -> Result<f32, String> {
    if !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || !requested.is_finite()
        || requested <= 0.0
    {
        return Err("The PDF page has invalid dimensions or zoom".into());
    }
    let cap = ((f64::from(MAX_RENDER_PIXELS) / (f64::from(width) * f64::from(height))).sqrt()
        as f32)
        .min(MAX_RENDER_SIDE / width.max(height));
    // Leave room for the renderer's pixel rounding at both edges.
    Ok(requested.min(cap * 0.999))
}

pub(crate) fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() {
        return Err("Choose a regular document file".into());
    }
    if metadata.len() > limit {
        return Err(format!(
            "This document exceeds the {} MB preview limit",
            limit / 1024 / 1024
        ));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("The document grew beyond its preview limit".into());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raster_budget_limits_extreme_zoom_and_rejects_invalid_geometry() {
        for (w, h) in [
            (612.0, 792.0),
            (100_000.0, 1.0),
            (1.0, 100_000.0),
            (1e20, 1e20),
        ] {
            let scale = bounded_scale(w, h, 100.0).unwrap();
            assert!(scale > 0.0);
            assert!(w * scale <= MAX_RENDER_SIDE);
            assert!(h * scale <= MAX_RENDER_SIDE);
            assert!(
                (f64::from(w) * f64::from(scale)) * (f64::from(h) * f64::from(scale))
                    <= f64::from(MAX_RENDER_PIXELS)
            );
        }
        assert!(bounded_scale(f32::NAN, 100.0, 1.0).is_err());
        assert!(bounded_scale(100.0, 100.0, 0.0).is_err());
    }

    #[test]
    fn pdf_edits_undo_save_reopen_preserve_source_and_reject_overwrite() {
        let folder = std::env::temp_dir().join(format!(
            "polymath-gpui-pdf-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&folder).unwrap();
        let source = folder.join("original.pdf");
        let copy = folder.join("rotated.pdf");
        let engine = Session::new();
        let bytes = engine.create_blank(300.0, 500.0, 2).unwrap();
        std::fs::write(&source, bytes.as_slice()).unwrap();
        let mut document = PdfDocument::open(&source, None).unwrap();
        assert_eq!(document.info().pages.len(), 2);
        document
            .apply(Edit::RotatePages {
                pages: vec![0],
                degrees: 90,
            })
            .unwrap();
        assert!(document.dirty());
        assert_eq!(document.info().pages[0].rotation, 90);
        document.undo().unwrap();
        assert_eq!(document.info().pages[0].rotation, 0);
        document.redo().unwrap();
        assert_eq!(document.info().pages[0].rotation, 90);
        assert!(document.save_copy(&source).is_err());
        assert!(document.dirty());
        document
            .apply(Edit::AddField {
                page: 0,
                rect: [20.0, 230.0, 120.0, 250.0],
                kind: pdfcraft_engine::NewField::Text { multiline: false },
                name: Some("name".into()),
            })
            .unwrap();
        document
            .apply(Edit::SetFieldValue {
                name: "name".into(),
                value: pdfcraft_engine::FieldValue::Text("Ada".into()),
            })
            .unwrap();
        assert_eq!(document.form_fields()[0].value, vec!["Ada"]);
        document.undo().unwrap();
        assert!(document.form_fields()[0].value.is_empty());
        document.redo().unwrap();
        assert_eq!(document.form_fields()[0].value, vec!["Ada"]);
        document.save_copy(&copy).unwrap();
        assert!(!document.dirty());
        let reopened = PdfDocument::open(&copy, None).unwrap();
        assert_eq!(reopened.info().pages[0].rotation, 90);
        assert_eq!(reopened.form_fields()[0].value, vec!["Ada"]);
        assert_eq!(std::fs::read(&source).unwrap(), *bytes);
        drop(reopened);
        drop(document);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn renders_real_pdf_and_extracts_searchable_text() {
        let bytes = Session::new()
            .create_from_text("Search fixture", "GPUI preserves searchable document text.")
            .unwrap();
        let mut document =
            PdfDocument::from_bytes("fixture.pdf", bytes.as_ref().clone(), None).unwrap();
        let page = document.render_page(0, 1.0).unwrap();
        assert!(page.pixels.width() > 0);
        assert!(page.text.plain_text().contains("searchable"));
        assert_eq!(
            document
                .search_page(0, "SEARCHABLE", false, true)
                .unwrap()
                .len(),
            1
        );
        assert!(document.render_page(usize::MAX, 1.0).is_err());
    }
}
