//! Native rendering of the original Writer style preview recipes.
use gpui::RenderImage;
use std::sync::Arc;
use wordcraft_engine::{
    doc::{Block, CharProps, Document, Paragraph, Table},
    layout, render,
};

/// Produces the same page fragment as ui-egui/previews.rs without linking egui.
/// Call on a worker: style/font layout and rasterization must not block the GPUI event loop.
pub(super) fn style_image(
    base: &Document,
    id: &str,
    kind: &str,
    gallery: bool,
) -> Option<Arc<RenderImage>> {
    let (width, height, margin) = if gallery {
        (220., 30., 1.)
    } else if kind == "table" {
        (376., 56., 4.)
    } else {
        (376., 32., 4.)
    };
    let block = if gallery {
        let mut paragraph = Paragraph::with_text("AaBbCcDd", CharProps::default()).styled(id);
        paragraph.props.space_before = Some(0.);
        paragraph.props.align = Some(wordcraft_engine::doc::Align::Left);
        let first = base.styles.resolve_para(&paragraph.props).indent_first;
        paragraph.props.indent_left = Some(if first.is_finite() {
            (-first).max(0.)
        } else {
            0.
        });
        paragraph.props.borders = None;
        paragraph.props.shading = None;
        Block::Para(paragraph)
    } else {
        match kind {
            "table" => {
                let mut table = Table::new(3, 4, width - 4.);
                table.props.style = Some(id.to_owned());
                for (row_index, row) in table.rows.iter_mut().enumerate() {
                    for (column_index, cell) in row.cells.iter_mut().enumerate() {
                        let text = match (row_index, column_index) {
                            (0, c) => ["", "A", "B", "C"].get(c).copied().unwrap_or(""),
                            (_, 0) => "Row",
                            _ => "1",
                        };
                        cell.blocks = vec![Arc::new(Block::Para(Paragraph::with_text(
                            text,
                            CharProps::default(),
                        )))];
                    }
                }
                Block::Table(table)
            }
            "character" => Block::Para(Paragraph::with_text(
                "AaBbCcYyZz",
                CharProps {
                    style: Some(id.to_owned()),
                    ..Default::default()
                },
            )),
            _ => {
                let mut paragraph =
                    Paragraph::with_text("AaBbCcYyZz", CharProps::default()).styled(id);
                paragraph.props.space_before = Some(0.);
                paragraph.props.indent_left = Some(0.);
                paragraph.props.indent_first = Some(0.);
                paragraph.props.numbering = None;
                Block::Para(paragraph)
            }
        }
    };
    let mut document = Document::new();
    document.styles = base.styles.clone();
    document.numbering = base.numbering.clone();
    document.body = vec![Arc::new(block)];
    document.last_section.page_w = width + 2. * margin;
    document.last_section.page_h = 2000.;
    document.last_section.margin_left = margin;
    document.last_section.margin_right = margin;
    document.last_section.margin_top = margin;
    document.last_section.margin_bottom = 0.;
    let layout = layout::layout(
        &document,
        &mut layout::LayoutCache::new(),
        &Default::default(),
    );
    let page = layout.pages.first()?;
    let options = render::RenderOptions {
        text_darkening: cfg!(target_os = "macos"),
        ..Default::default()
    };
    // Two backing pixels per point keep the original 125% tile sharp on Retina.
    let image = render::render_area(
        &document,
        page,
        0.,
        0.,
        width + 2. * margin,
        height + margin,
        2.5,
        &options,
    );
    let mut pixels = image::RgbaImage::from_raw(image.width, image.height, image.to_straight())?;
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

/// Retained preview entity keeps raster work off the event loop and cannot publish
/// a stale image into a newly selected style's preview entity.
pub(super) struct StylePreview {
    image: Option<Arc<RenderImage>>,
    gallery: bool,
    table: bool,
}
impl StylePreview {
    pub(super) fn new(
        document: Document,
        id: String,
        kind: String,
        gallery: bool,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let table = kind == "table";
        let task = cx
            .background_executor()
            .spawn(async move { style_image(&document, &id, &kind, gallery) });
        cx.spawn(async move |this, cx| {
            let image = task.await;
            let _ = this.update(cx, |this, cx| {
                this.image = image;
                cx.notify();
            });
        })
        .detach();
        Self {
            image: None,
            gallery,
            table,
        }
    }
}
impl gpui::Render for StylePreview {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use crate::theme::scaled;
        use gpui::{div, img, prelude::*, rgb};
        let (width, height) = if self.gallery {
            (68., 32.)
        } else {
            (388., if self.table { 64. } else { 40. })
        };
        let mut view = div()
            .w(scaled(width))
            .h(scaled(height))
            .overflow_hidden()
            .bg(rgb(0xffffff));
        if let Some(image) = &self.image {
            view = view.child(
                img(image.clone())
                    .w(scaled(if self.gallery { 222. } else { 384. }))
                    .h(scaled(if self.gallery {
                        31.
                    } else if self.table {
                        60.
                    } else {
                        36.
                    })),
            );
        }
        view
    }
}
