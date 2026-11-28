//! Virtual original Import candidate grid; two bounded preview jobs at a time.
use super::*;
impl ImagesView {
    fn import_thumbnail(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.import_dialog else {
            return;
        };
        if dialog.pending.len() >= 2
            || dialog.thumbnails.contains_key(&index)
            || dialog.pending.contains(&index)
            || dialog.failed.contains(&index)
        {
            return;
        }
        let Some(candidate) = dialog.review.candidates.get(index).cloned() else {
            return;
        };
        if candidate.error.is_some() {
            return;
        }
        let generation = dialog.generation;
        dialog.pending.insert(index);
        let task = ImagesEditor::work(move || {
            let mut session = ImagesEditor::native_session();
            session.media.set_budget(32 * 1024 * 1024);
            let image = session
                .candidate_thumb_job(&candidate, 180, index as u64)
                .ok_or("This photo has no preview")?
                .run()
                .rendered?
                .image;
            let mut rgba = image::RgbaImage::from_raw(
                image.width as u32,
                image.height as u32,
                image.data.into_iter().flatten().collect(),
            )
            .ok_or("Invalid preview dimensions")?;
            for pixel in rgba.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.import_dialog
                    && dialog.generation == generation
                {
                    dialog.pending.remove(&index);
                    match result {
                        Ok(image) => {
                            if dialog.thumbnails.len() >= 128 {
                                dialog.thumbnails.clear();
                            }
                            dialog.thumbnails.insert(index, image);
                        }
                        Err(_) => {
                            dialog.failed.insert(index);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn import_candidate(&mut self, index: usize, p: Palette, cx: &mut Context<Self>) -> Div {
        self.import_thumbnail(index, cx);
        let Some(dialog) = &self.import_dialog else {
            return div();
        };
        let Some(candidate) = dialog.review.candidates.get(index) else {
            return div();
        };
        let checked = dialog.review.checked.get(index).copied().unwrap_or(false);
        let importable = dialog.review.importable(index);
        let mut preview = div().w(scaled(116.)).h(scaled(100.)).relative().bg(p.hover);
        if let Some(image) = dialog.thumbnails.get(&index).cloned() {
            preview = preview.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                        let _ = window.paint_image(fitted, Default::default(), image, 0, false);
                    },
                )
                .size_full(),
            );
        }
        preview = preview.child(
            div()
                .absolute()
                .left(scaled(3.))
                .top(scaled(3.))
                .bg(p.surface)
                .text_color(if importable { p.ink } else { p.muted })
                .child(if checked { "☑" } else { "☐" }),
        );
        let detail = candidate.error.clone().unwrap_or_else(|| {
            if dialog.failed.contains(&index) {
                return "Preview unavailable".into();
            }
            if dialog.review.is_trashed(index) {
                "Recently Deleted".into()
            } else if candidate.duplicate.is_some() {
                "Already in library".into()
            } else {
                format!("{} × {}", candidate.width, candidate.height)
            }
        });
        div().w(scaled(122.)).h(scaled(148.)).child(
            button(
                ("images-import-candidate", index),
                "",
                p,
                if checked {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                },
            )
            .p(scaled(2.))
            .h_auto()
            .flex_col()
            .gap(scaled(3.))
            .child(preview)
            .child(
                div()
                    .w(scaled(116.))
                    .truncate()
                    .text_size(scaled(10.))
                    .child(candidate.name.clone()),
            )
            .child(
                div()
                    .w(scaled(116.))
                    .truncate()
                    .text_color(p.muted)
                    .text_size(scaled(9.))
                    .child(detail),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if let Some(dialog) = &mut this.import_dialog {
                    dialog.review.click(index, event.modifiers().shift);
                }
                cx.notify();
            })),
        )
    }
    pub(super) fn import_grid(
        &mut self,
        width: f32,
        height: f32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = self
            .import_dialog
            .as_ref()
            .map_or(0, |dialog| dialog.review.candidates.len());
        let columns = (width / f32::from(scaled(122.))).floor().max(1.) as usize;
        uniform_list(
            "images-import-grid",
            count.div_ceil(columns),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|row| {
                        components::row().h(scaled(148.)).items_start().children(
                            (row * columns..((row + 1) * columns).min(count))
                                .map(|index| this.import_candidate(index, p, cx))
                                .collect::<Vec<_>>(),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .h(px(height))
        .flex_shrink_0()
        .w_full()
        .into_any_element()
    }
}
