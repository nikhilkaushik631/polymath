//! Explicit photo import and bounded library/filmstrip rendering.
use super::*;
use lightcraft_engine::catalog::PhotoId;

impl ImagesView {
    pub fn open_path(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        if self.importing || self.saving || self.processing || self.import_dialog.is_some() {
            self.pending_open.push_back(path);
            return;
        }
        if let Some(id) = self.editor.photo_at_path(&path) {
            self.source_for_photo(id);
            self.select_photo(id, true, cx);
            return;
        }
        self.start_import(vec![path], true, true, cx);
    }
    pub(super) fn process_pending_open(&mut self, cx: &mut Context<Self>) {
        while !self.importing && !self.saving && !self.processing && self.import_dialog.is_none() {
            let Some(path) = self.pending_open.pop_front() else {
                break;
            };
            self.open_path(path, cx);
        }
    }
    pub(super) fn import_photos(&mut self, cx: &mut Context<Self>) {
        if self.importing || self.saving || self.processing {
            return;
        }
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: true,
            prompt: Some("Import photos".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| this.import_paths(paths, cx));
        })
        .detach();
    }
    pub(super) fn import_paths(&mut self, paths: Vec<std::path::PathBuf>, cx: &mut Context<Self>) {
        self.begin_import_review(paths, cx);
    }
    fn start_import(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        local: bool,
        detail: bool,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.saving || self.processing || paths.is_empty() {
            return;
        }
        self.importing = true;
        let catalog = self.editor.session.catalog.clone();
        let task =
            ImagesEditor::work(move || ImagesEditor::prepare_import_mode(catalog, paths, local));
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.importing = false;
                match result {
                    Ok(imported) => {
                        this.editor.apply_import(imported);
                        this.thumbnails.clear();
                        this.thumbnail_failed.clear();
                        this.status = this.library_load_error.clone().unwrap_or_default();
                        this.library = !detail;
                        this.source_for_active();
                        this.zoom = 1.0;
                        this.refresh(cx);
                    }
                    Err(error) => this.status = error,
                }
                this.process_pending_open(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn select_photo(&mut self, id: u64, detail: bool, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        self.command("library.select", json!({"ids":[id],"active":id}), cx);
        self.library = !detail;
        self.zoom = 1.0;
        cx.notify();
    }
    fn thumbnail(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.thumbnails.contains_key(&id)
            || self.thumbnail_pending.contains(&id)
            || self.thumbnail_failed.contains(&id)
            || self.thumbnail_pending.len() >= 2
        {
            return;
        }
        self.thumbnail_pending.insert(id);
        let catalog = self.editor.session.catalog.clone();
        let revision = catalog.revision;
        let task = ImagesEditor::work(move || {
            let mut session = ImagesEditor::native_session();
            session.catalog = catalog;
            session.media.set_budget(32 * 1024 * 1024);
            let pixels = session.render_now(PhotoId(id), 240, 180)?.image;
            let mut rgba = image::RgbaImage::from_raw(
                pixels.width as u32,
                pixels.height as u32,
                pixels.data.into_iter().flatten().collect(),
            )
            .ok_or("Invalid image dimensions")?;
            for pixel in rgba.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok::<_, String>(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.thumbnail_pending.remove(&id);
                if this.editor.session.catalog.revision == revision {
                    match result {
                        Ok(image) => {
                            if this.thumbnails.len() >= 128 {
                                this.thumbnails.clear();
                            }
                            this.thumbnails.insert(id, image);
                        }
                        Err(error) => {
                            this.thumbnail_failed.insert(id);
                            this.status = error;
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn tile(&mut self, id: u64, edge: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        self.thumbnail(id, cx);
        let Some(photo) = self.editor.session.catalog.photo(PhotoId(id)) else {
            return div();
        };
        let filename = photo.file_name.clone();
        let rating = photo.rating;
        let selected = self.editor.session.selection.contains(PhotoId(id));
        let mut thumb = div()
            .w(scaled(edge))
            .h(scaled(edge * 0.72))
            .relative()
            .overflow_hidden()
            .bg(p.hover);
        if let Some(image) = self.thumbnails.get(&id).cloned() {
            thumb = thumb.child(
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
        div().w(scaled(edge + 12.0)).p(scaled(6.0)).child(
            button(
                ("image-tile", id as usize),
                "",
                p,
                if selected {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                },
            )
            .h_auto()
            .p(scaled(4.0))
            .flex_col()
            .gap(scaled(4.0))
            .child(thumb)
            .child(
                div()
                    .w(scaled(edge))
                    .truncate()
                    .text_size(scaled(11.0))
                    .line_height(scaled(14.0))
                    .child(filename),
            )
            .when(rating > 0, |tile| {
                tile.child(
                    div()
                        .text_size(scaled(11.0))
                        .line_height(scaled(12.0))
                        .text_color(p.muted)
                        .child("★".repeat(rating as usize)),
                )
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                window.focus(&this.focus);
                this.click_photo(id, event.click_count() == 2, event.modifiers(), cx);
            })),
        )
    }
    pub(super) fn library_panel(
        &mut self,
        width: f32,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self.query.read(cx).text().to_owned();
        self.editor.session.filter.text = query.clone();
        let ids: Vec<u64> = self
            .editor
            .session
            .visible_cloned()
            .into_iter()
            .map(|id| id.0)
            .collect();
        if ids.is_empty() {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(scaled(10.0))
                .child(components::section_header(
                    if query.is_empty() {
                        "No photos in this library"
                    } else {
                        "No matching photos"
                    },
                    p,
                ))
                .child(components::caption(
                    if query.is_empty() {
                        "Import photos from File, or drag them into this window"
                    } else {
                        "Try another search."
                    },
                    p,
                ))
                .child(
                    button(
                        "image-empty-import",
                        "Import photos…",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.import_photos(cx))),
                )
                .into_any_element();
        }
        let columns = ((width / 215.0).floor() as usize).max(1);
        let rows = ids.len().div_ceil(columns);
        uniform_list(
            "images-library-grid",
            rows,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|row| {
                        let mut line = div().flex().h(scaled(190.0)).gap(scaled(4.0));
                        for id in ids.iter().skip(row * columns).take(columns) {
                            line = line.child(this.tile(*id, 190.0, p, cx));
                        }
                        line
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .size_full()
        .into_any_element()
    }
    pub(super) fn filmstrip(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        self.editor.session.filter.text = self.query.read(cx).text().to_owned();
        let ids: Vec<u64> = self
            .editor
            .session
            .visible_cloned()
            .into_iter()
            .map(|id| id.0)
            .collect();
        let pitch = scaled(112.0);
        let offset = (-f32::from(self.filmstrip_scroll.offset().x)).max(0.0);
        let viewport = f32::from(self.filmstrip_scroll.bounds().size.width).max(1000.0);
        let first = (offset / f32::from(pitch)).floor() as usize;
        let count = (viewport / f32::from(pitch)).ceil() as usize + 2;
        let mut row = div().relative().w(pitch * ids.len() as f32).h_full();
        for (index, id) in ids.into_iter().enumerate().skip(first).take(count) {
            row = row.child(
                div()
                    .absolute()
                    .left(pitch * index as f32)
                    .top_0()
                    .child(self.tile(id, 96.0, p, cx)),
            );
        }
        div()
            .id("images-filmstrip")
            .w_full()
            .h(scaled(128.0))
            .min_h(scaled(128.0))
            .max_h(scaled(128.0))
            .flex_shrink_0()
            .overflow_x_scroll()
            .overflow_y_hidden()
            .track_scroll(&self.filmstrip_scroll)
            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
            .bg(p.surface)
            .child(row)
            .into_any_element()
    }
}
