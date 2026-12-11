//! One explicit, in-memory PDF preview. Never rasterize every page or write a
//! temporary document, and never show a previous draft as the current preview.
use crate::{business_document_render, ui_kit};
use polymath_local_tools::documents::Draft;
use std::sync::{Arc, mpsc};

const MAX_PAGES: usize = 64;
const MAX_RASTER_BYTES: usize = 8 * 1024 * 1024;

struct Page {
    bytes: Arc<Vec<u8>>,
    number: usize,
    count: usize,
    image: egui::ColorImage,
}

struct Ready {
    bytes: Arc<Vec<u8>>,
    number: usize,
    count: usize,
    texture: egui::TextureHandle,
}

#[derive(Default)]
pub(crate) struct DocumentPreview {
    source: Option<Draft>,
    ready: Option<Ready>,
    receiver: Option<mpsc::Receiver<Result<Page, String>>>,
    error: Option<String>,
    details: bool,
    fit_width: bool,
    reset_scroll: bool,
}

impl DocumentPreview {
    pub fn is_busy(&self) -> bool {
        self.receiver.is_some()
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("Preview stopped. Your editable draft is preserved.".into())
            }
        };
        self.receiver = None;
        match result {
            Ok(page) => {
                self.reset_scroll = true;
                self.ready = Some(Ready {
                    bytes: page.bytes,
                    number: page.number,
                    count: page.count,
                    texture: ctx.load_texture(
                        "business-document-page",
                        page.image,
                        egui::TextureOptions::LINEAR,
                    ),
                });
            }
            Err(error) => self.error = Some(error),
        }
        ctx.request_repaint();
    }

    fn sync(&mut self, draft: &Draft) {
        if self.source.as_ref().is_some_and(|source| source != draft) {
            // An in-flight result still belongs to source and is discarded on
            // the next sync; only one worker may exist, even after navigation.
            self.ready = None;
            self.error = None;
            if !self.is_busy() {
                self.source = None;
            }
        }
    }

    fn request(&mut self, ctx: &egui::Context, draft: &Draft, page: usize) {
        if self.is_busy() {
            return;
        }
        self.sync(draft);
        let bytes = self.ready.as_ref().map(|ready| ready.bytes.clone());
        let draft = draft.clone();
        self.source = Some(draft.clone());
        self.error = None;
        let (sender, receiver) = mpsc::channel();
        self.receiver = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let bytes = match bytes {
                    Some(bytes) => bytes,
                    None => Arc::new(business_document_render::pdf_bytes(&draft.validate()?)?),
                };
                render_page(bytes, page)
            })();
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }

    /// Returns true when the caller should show the selectable content review.
    pub fn show(&mut self, ui: &mut egui::Ui, draft: &Draft, busy: bool, dark: bool) -> bool {
        self.sync(draft);
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.details, false, "Page preview");
            ui.selectable_value(&mut self.details, true, "Details");
        });
        ui.add_space(8.0);
        if self.details {
            return true;
        }
        if self.is_busy() {
            ui.label("Preparing page locally…");
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if self.ready.is_none() {
            ui.label(egui::RichText::new("A4 · Portrait").font(crate::home_fonts::heading(16.0)));
            ui.label(
                "Check the page layout before exporting. The preview uses your generated PDF.",
            );
            if ui
                .add_enabled(
                    !busy && !self.is_busy(),
                    egui::Button::new("Generate preview"),
                )
                .clicked()
            {
                self.request(ui.ctx(), draft, 0);
            }
            return false;
        }
        let mut next = None;
        if let Some(ready) = &self.ready {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !busy && !self.is_busy() && ready.number > 0,
                        egui::Button::new("Previous page"),
                    )
                    .clicked()
                {
                    next = Some(ready.number - 1);
                }
                ui.label(format!("Page {} of {}", ready.number + 1, ready.count));
                if ui
                    .add_enabled(
                        !busy && !self.is_busy() && ready.number + 1 < ready.count,
                        egui::Button::new("Next page"),
                    )
                    .clicked()
                {
                    next = Some(ready.number + 1);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("A4 · Portrait")
                        .small()
                        .color(ui_kit::chrome(dark).muted),
                );
                ui.selectable_value(&mut self.fit_width, false, "Fit page");
                ui.selectable_value(&mut self.fit_width, true, "Fit width");
            });
            let aspect = ready.texture.size_vec2();
            let label = format!("Generated PDF page {} of {}", ready.number + 1, ready.count);
            egui::Frame::new()
                .fill(ui_kit::chrome(dark).hover)
                .inner_margin(8)
                .show(ui, |ui| {
                    if self.fit_width {
                        let mut scroll = egui::ScrollArea::vertical()
                            .id_salt("business-pdf-page")
                            .auto_shrink([false, false]);
                        if self.reset_scroll {
                            scroll = scroll.vertical_scroll_offset(0.0);
                            self.reset_scroll = false;
                        }
                        scroll.show(ui, |ui| {
                            let width = ui.available_width().max(1.0);
                            ui.add(
                                egui::Image::new((ready.texture.id(), aspect * (width / aspect.x)))
                                    .alt_text(&label),
                            );
                        });
                    } else {
                        let available = ui.available_size().max(egui::vec2(1.0, 1.0));
                        let scale = (available.x / aspect.x)
                            .min(available.y / aspect.y)
                            .max(0.001);
                        ui.vertical_centered(|ui| {
                            ui.add(
                                egui::Image::new((ready.texture.id(), aspect * scale))
                                    .alt_text(&label),
                            );
                        });
                    }
                });
        }
        if let Some(page) = next {
            self.request(ui.ctx(), draft, page)
        }
        false
    }
}

fn render_page(bytes: Arc<Vec<u8>>, number: usize) -> Result<Page, String> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("Preview PDF exceeds 32 MiB.".into());
    }
    let mut renderer = pdfcraft_render::PageRenderer::new(
        bytes.clone(),
        pdfcraft_render::RenderConfig {
            reject_oversize: true,
            max_raster_bytes: Some(MAX_RASTER_BYTES),
            ..Default::default()
        },
    );
    let count = renderer.page_count();
    if count == 0 || count > MAX_PAGES || number >= count {
        return Err(
            "Preview supports documents of 1–64 pages. Reduce the document length and try again."
                .into(),
        );
    }
    let page = renderer.render(pdfcraft_render::RenderRequest {
        page: number,
        scale: 2.0,
        tag: pdfcraft_render::PRINT_TAG,
        preview: false,
        ..Default::default()
    });
    if let Some(error) = page.error {
        return Err(error);
    }
    if !page.warnings.is_empty() {
        return Err("The PDF renderer could not show all content faithfully. Open the PDF in Reader to inspect it.".into());
    }
    if page.width == 0 || page.height == 0 || page.rgba.len() > MAX_RASTER_BYTES {
        return Err("Preview exceeded its page image limit.".into());
    }
    Ok(Page {
        bytes,
        number,
        count,
        image: egui::ColorImage::from_rgba_premultiplied(
            [page.width as usize, page.height as usize],
            &page.rgba,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoice() -> Draft {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/business_documents.json"))
                .unwrap();
        Draft::from_json(&fixture["cases"][0]["draft"].to_string()).unwrap()
    }

    #[test]
    fn business_preview_renders_exported_a4_and_rejects_invalid_page() {
        let bytes =
            Arc::new(business_document_render::pdf_bytes(&invoice().validate().unwrap()).unwrap());
        let page = render_page(bytes.clone(), 0).unwrap();
        assert_eq!(page.count, 1);
        assert!(Arc::ptr_eq(&page.bytes, &bytes));
        assert!(
            (page.image.size[0] as f32 / page.image.size[1] as f32 - 595.28 / 841.89).abs() < 0.002
        );
        assert!(page.image.pixels.iter().any(|pixel| pixel.r() < 120));
        assert!(render_page(bytes, 1).is_err());
    }

    #[test]
    fn business_preview_discards_late_result_for_changed_draft() {
        let original = invoice();
        let mut edited = original.clone();
        edited.header.number = "NEW-DRAFT".into();
        let mut preview = DocumentPreview {
            source: Some(original.clone()),
            ..Default::default()
        };
        let (sender, receiver) = mpsc::channel();
        preview.receiver = Some(receiver);
        preview.sync(&edited);
        assert!(preview.is_busy());
        let bytes =
            Arc::new(business_document_render::pdf_bytes(&original.validate().unwrap()).unwrap());
        sender.send(Ok(render_page(bytes, 0).unwrap())).unwrap();
        preview.tick(&egui::Context::default());
        preview.sync(&edited);
        assert!(preview.ready.is_none());
        assert!(preview.source.is_none());
    }
}
