//! Original Images library/detail layout and editing gestures.
use super::*;

impl ImagesView {
    fn toggle_pixel_zoom(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.zoom != 1.0 {
            self.zoom = 1.0;
        } else if let Some(bounds) = self.canvas_bounds.get()
            && let Some(id) = self.editor.session.active()
            && let Some(photo) = self.editor.session.catalog.photo(id)
            && let Some(settings) = self.editor.session.develop_of(id)
        {
            let (width, _) = lightcraft_engine::pipeline::native_output_size(
                photo.width as usize,
                photo.height as usize,
                &settings,
            );
            let displayed = f32::from(bounds.size.width) * window.scale_factor();
            if displayed > 0.0 {
                self.zoom = (width as f32 / displayed).clamp(0.05, 32.0);
            }
        }
        cx.notify();
    }
    fn action(&mut self, action: &str, cx: &mut Context<Self>) {
        if (self.importing || self.processing)
            && !matches!(
                action,
                "library" | "detail" | "sidebar" | "panels" | "shortcuts" | "about"
            )
        {
            return;
        }
        self.menu = None;
        match action {
            "import" => self.import_photos(cx),
            "about" => self.open_about(cx),
            "create-preset" => self.open_preset_dialog(presets_state::PresetAction::Create, cx),
            "import-presets" => self.import_presets(cx),
            "export-presets" => self.export_presets(None, cx),
            "history" => self.show_panel(ImagePanel::History, cx),
            "new-album" => self.open_album_dialog("new", None, cx),
            "new-folder" => self.open_album_dialog("folder", None, cx),
            "new-smart-album" => self.open_album_dialog("smart-rules", None, cx),
            "smart-album-from-filter" => self.open_album_dialog("smart", None, cx),
            "save" => self.save_adjustments(cx),
            "export" => self.open_export(cx),
            "export-png" => self.export_png(cx),
            "undo" => {
                self.end_slider(cx);
                self.status = self.editor.undo().err().unwrap_or_default();
                self.thumbnails.clear();
                self.refresh(cx);
            }
            "redo" => {
                self.status = self.editor.redo().err().unwrap_or_default();
                self.thumbnails.clear();
                self.refresh(cx);
            }
            "library" => self.library = true,
            "detail" => self.library = false,
            "filmstrip" => self.filmstrip_visible = !self.filmstrip_visible,
            "before-after" => self.toggle_compare(compare::CompareMode::SideBySide, cx),
            "before-after-split" => self.toggle_compare(compare::CompareMode::Split, cx),
            "before-after-top-bottom" => self.toggle_compare(compare::CompareMode::TopBottom, cx),
            "before-after-split-top-bottom" => {
                self.toggle_compare(compare::CompareMode::SplitTopBottom, cx)
            }
            "original" => self.toggle_compare(compare::CompareMode::Original, cx),
            "sidebar" => self.left_open = !self.left_open,
            "panels" => {
                let was_masking = self.right == Some(ImagePanel::Masking);
                self.right = None;
                self.presets.open = false;
                self.tool = None;
                if was_masking {
                    self.refresh(cx);
                }
            }
            "shortcuts" => {
                self.status =
                    "G · library  E · edit  C · crop  M · masking  Space · fit/100%  ⌘Z · undo"
                        .into()
            }
            command => self.command(command, json!({}), cx),
        }
        cx.notify();
    }
    pub(super) fn point_on_image(&self, position: Point<Pixels>) -> Option<[f64; 2]> {
        let bounds = self.canvas_bounds.get()?;
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return None;
        }
        Some([
            f64::from(((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0)),
            f64::from(((position.y - bounds.origin.y) / bounds.size.height).clamp(0.0, 1.0)),
        ])
    }
    fn image_gesture_end(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.compare.dragging) {
            cx.notify();
            return;
        }
        if self.end_mask_drag(cx) {
            return;
        }
        if self.end_retouch_drag(cx) {
            return;
        }
        if self.gesture.is_empty() {
            return;
        }
        let points = std::mem::take(&mut self.gesture);
        let Some(tool) = self.tool else { return };
        let Some(id) = self.editor.session.active() else {
            return;
        };
        let settings = self.editor.session.develop_of(id).unwrap_or_default();
        let Some(photo) = self.editor.session.catalog.photo(id) else {
            return;
        };
        let (w, h) = if settings.orientation.swaps_axes() {
            (photo.height as f64, photo.width as f64)
        } else {
            (photo.width as f64, photo.height as f64)
        };
        if w == 0.0 || h == 0.0 {
            return;
        }
        let normalized = |point| {
            super::geometry::source_point(
                settings.crop.geometry,
                w,
                h,
                settings.crop.flip_h,
                settings.crop.flip_v,
                point,
            )
        };
        let first = points[0];
        let last = points[points.len() - 1];
        match tool {
            "crop" => {
                if let Some(rect) = super::geometry::crop_drag(
                    settings.crop.geometry.rect,
                    settings.crop.flip_h,
                    settings.crop.flip_v,
                    first,
                    last,
                ) {
                    self.command("crop.set", json!({"rect":rect}), cx);
                }
                self.tool = None;
            }
            "brush" => {
                let points: Vec<_> = points.into_iter().map(normalized).collect();
                self.command("mask.brushStroke", self.masking.brush_params(points), cx);
            }
            "linear" => {
                let a = normalized(first);
                let b = normalized(last);
                self.command("mask.update",json!({"component":self.masking.component,"shape":{"kind":"linear","start":{"x":a[0],"y":a[1]},"end":{"x":b[0],"y":b[1]}}}),cx);
            }
            "radial" => {
                let a = normalized(first);
                let b = normalized(last);
                self.command("mask.update",json!({"component":self.masking.component,"shape":{"kind":"radial","center":{"x":a[0],"y":a[1]},"rx":((a[0]-b[0]).abs()*w/w.max(h)).max(0.01),"ry":((a[1]-b[1]).abs()*h/w.max(h)).max(0.01),"angle":0.0,"feather":50.0,"invert":false}}),cx);
            }
            "colorRange" => {
                let p = normalized(last);
                self.command("mask.sampleColor", json!({"x":p[0],"y":p[1],"add":self.masking.add_sample,"component":self.masking.component}), cx);
            }
            "object" => {
                let p = normalized(last);
                self.background_command(
                    "mask.objectPoint",
                    json!({"x":p[0],"y":p[1],"exclude":self.masking.exclude_object}),
                    cx,
                );
            }
            "remove" | "heal" | "clone" | "fill" => {
                let points: Vec<_> = points.into_iter().map(normalized).collect();
                self.background_command("spot.add", json!({"mode":tool,"points":points,"size":self.retouch.size,"feather":self.retouch.feather,"opacity":self.retouch.opacity}), cx);
            }
            "redeye" => {
                let a = normalized(first);
                let b = normalized(last);
                let long = w.max(h);
                let rx = (a[0] - b[0]).abs() * w / long / 2.0;
                let ry = (a[1] - b[1]).abs() * h / long / 2.0;
                if rx > 0.002 && ry > 0.002 {
                    self.retouch.eye = settings.red_eye.len();
                    self.command("redeye.add",json!({"center":[(a[0]+b[0])/2.0,(a[1]+b[1])/2.0],"rx":rx,"ry":ry,"pet":self.retouch.pet}),cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }
    fn photo_canvas(&mut self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let image = self.image.clone();
        let bounds = self.canvas_bounds.clone();
        let zoom = self.zoom;
        let before = self.compare.before.clone();
        let compare_mode = if self.hovered_settings().is_some() {
            compare::CompareMode::Off
        } else {
            self.compare.effective()
        };
        let divider = self.compare.divider;
        let compare_bounds = self.compare.bounds.clone();
        let gesture = self.gesture.clone();
        let tool = self.tool;
        let overlay = self.retouch_overlay();
        let mask_canvas = self.mask_canvas();
        let hover_label = self
            .variants
            .hover
            .as_ref()
            .filter(|look| Some(look.photo) == self.editor.session.active())
            .map(|look| look.label.clone());
        div()
            .id("images-photo")
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(p.canvas)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus);
                    if this
                        .canvas_bounds
                        .get()
                        .is_none_or(|bounds| !bounds.contains(&event.position))
                    {
                        return;
                    }
                    if this.begin_compare_drag(event.position, cx) {
                        return;
                    }
                    if this.compare.effective() == compare::CompareMode::Original {
                        return;
                    }
                    if this.begin_retouch_drag(event.position, cx) {
                        return;
                    }
                    if this.begin_mask_drag(event.position, cx) {
                        return;
                    }
                    this.masking.brush_alt = event.modifiers.alt;
                    this.masking.add_sample = event.modifiers.shift;
                    this.masking.exclude_object = event.modifiers.alt;
                    if this.tool.is_some() {
                        if let Some(point) = this.point_on_image(event.position) {
                            this.gesture = vec![point];
                            cx.notify();
                        }
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.right == Some(ImagePanel::Masking) && this.tool == Some("brush") {
                    this.masking.cursor = Some(event.position);
                    this.masking.brush_alt = event.modifiers.alt;
                    cx.notify();
                }
                if this.masking.drag.is_some() {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left)
                    && this.move_compare_drag(event.position, cx)
                {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left)
                    && this.move_retouch_drag(event.position, cx)
                {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) && !this.gesture.is_empty() {
                    if let Some(point) = this.point_on_image(event.position) {
                        if matches!(
                            this.tool,
                            Some("brush" | "remove" | "heal" | "clone" | "fill")
                        ) {
                            if this.gesture.len() < 10000 {
                                this.gesture.push(point);
                            }
                        } else {
                            this.gesture.truncate(1);
                            this.gesture.push(point);
                        }
                        cx.notify();
                    }
                }
            }))
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                if event.modifiers.control {
                    let delta = f32::from(event.delta.pixel_delta(scaled(16.0)).y);
                    this.zoom = (this.zoom * (-delta * 0.004).exp()).clamp(0.05, 32.0);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(
                canvas(
                    move |panel, _, _| {
                        let geometry = image.as_ref().map(|image| {
                            compare::geometry(panel, image.size(0), zoom, compare_mode, divider)
                        });
                        bounds.set(geometry.map(|geometry| geometry.after));
                        compare_bounds.set(Some(panel));
                        (image.clone(), geometry, before.clone())
                    },
                    move |_, (image, geometry, before), window, cx| {
                        if let (Some(image), Some(geometry)) = (image, geometry) {
                            compare::paint(geometry, compare_mode, image, before, window, p, cx);
                            if compare_mode == compare::CompareMode::Original {
                                return;
                            }
                            let fitted = geometry.after;
                            if let Some(overlay) = &overlay {
                                overlay.paint(fitted, window);
                            }
                            if let Some(mask_canvas) = &mask_canvas {
                                mask_canvas.paint(fitted, window);
                            }
                            if gesture.len() > 1 {
                                let a = gesture[0];
                                let b = gesture[gesture.len() - 1];
                                let rect = Bounds::new(
                                    point(
                                        fitted.origin.x + fitted.size.width * a[0].min(b[0]) as f32,
                                        fitted.origin.y
                                            + fitted.size.height * a[1].min(b[1]) as f32,
                                    ),
                                    size(
                                        fitted.size.width * (a[0] - b[0]).abs() as f32,
                                        fitted.size.height * (a[1] - b[1]).abs() as f32,
                                    ),
                                );
                                let mut quad = fill(
                                    rect,
                                    p.accent.opacity(if tool == Some("crop") {
                                        0.05
                                    } else {
                                        0.18
                                    }),
                                );
                                quad.border_widths = scaled(1.0).into();
                                quad.border_color = p.accent;
                                window.paint_quad(quad);
                            }
                        }
                    },
                )
                .size_full(),
            )
            .children(hover_label.map(|label| {
                div()
                    .absolute()
                    .left(scaled(12.))
                    .bottom(scaled(12.))
                    .px(scaled(8.))
                    .py(scaled(4.))
                    .text_size(scaled(11.))
                    .text_color(p.ink)
                    .bg(p.surface.opacity(0.9))
                    .rounded(scaled(4.))
                    .child(label)
            }))
            .into_any_element()
    }
}
impl Render for ImagesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let zoom_label = if self.zoom == 1.0 {
            "Fit".to_owned()
        } else if let Some(bounds) = self.canvas_bounds.get()
            && let Some(id) = self.editor.session.active()
            && let Some(photo) = self.editor.session.catalog.photo(id)
            && let Some(settings) = self.editor.session.develop_of(id)
        {
            let (native_width, _) = lightcraft_engine::pipeline::native_output_size(
                photo.width as usize,
                photo.height as usize,
                &settings,
            );
            format!(
                "{:.0}%",
                f64::from(f32::from(bounds.size.width) * window.scale_factor())
                    / native_width.max(1.0)
                    * 100.0
            )
        } else {
            "Zoom".to_owned()
        };
        let width = f32::from(window.viewport_size().width) / 1.25;
        let left_width = if self.left_open { 200.0 } else { 0.0 };
        let right_width = if self.right.is_some() { 250.0 } else { 0.0 };
        let mut top = components::row()
            .w_full()
            .flex_shrink_0()
            .flex_wrap()
            .px(scaled(10.0))
            .py(scaled(5.0))
            .gap(scaled(4.0))
            .bg(p.surface);
        top = top.child(
            button("images-sidebar", "☰", p, ButtonVariant::Ghost)
                .on_click(cx.listener(|this, _, _, cx| this.action("sidebar", cx))),
        );
        for (index, menu) in ["File", "Edit", "View", "Photo", "Window", "Help"]
            .into_iter()
            .enumerate()
        {
            top = top.child(
                button(("image-menu", index), menu, p, ButtonVariant::Ghost)
                    .px(scaled(7.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.menu = if this.menu == Some(menu) {
                            None
                        } else {
                            Some(menu)
                        };
                        cx.notify();
                    })),
            );
        }
        top = top
            .child(
                div()
                    .flex_1()
                    .min_w(scaled(150.0))
                    .max_w(scaled(640.0))
                    .child(self.query.clone()),
            )
            .child(
                button("image-import", "Import", p, ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| this.import_photos(cx))),
            )
            .child(
                button("image-export", "Export", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.open_export(cx))),
            );
        let mut layout = components::column()
            .key_context("ImagesEditor")
            .track_focus(&self.focus)
            .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
                this.import_paths(files.paths().to_vec(), cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &ImageUndo, _, cx| this.action("undo", cx)))
            .on_action(cx.listener(|this, _: &ImageSelectAll, _, cx| this.select_all_photos(cx)))
            .on_action(cx.listener(|this, _: &ImageSidebar, _, cx| this.action("sidebar", cx)))
            .on_action(cx.listener(|this, _: &ImageCompare, _, cx| this.action("before-after", cx)))
            .on_action(cx.listener(|this, _: &ImageCompareSplit, _, cx| {
                this.action("before-after-split", cx)
            }))
            .on_action(cx.listener(|this, _: &ImageCompareTopBottom, _, cx| {
                this.action("before-after-top-bottom", cx)
            }))
            .on_action(cx.listener(|this, _: &ImageCompareSplitTopBottom, _, cx| {
                this.action("before-after-split-top-bottom", cx)
            }))
            .on_action(cx.listener(|this, _: &ImageOriginal, _, cx| this.action("original", cx)))
            .on_action(cx.listener(|this, _: &ImageRedo, _, cx| this.action("redo", cx)))
            .on_action(cx.listener(|this, _: &ImageSave, _, cx| this.action("save", cx)))
            .on_action(cx.listener(|this, _: &ImageExport, _, cx| this.action("export", cx)))
            .on_action(cx.listener(|this, _: &ImageImport, _, cx| this.action("import", cx)))
            .on_action(cx.listener(|this, _: &ImageGrid, _, cx| this.action("library", cx)))
            .on_action(cx.listener(|this, _: &ImageDetail, _, cx| {
                this.library = false;
                let was_masking = this.right == Some(ImagePanel::Masking);
                this.right = Some(ImagePanel::Edit);
                this.tool = None;
                if was_masking {
                    this.refresh(cx);
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImageCrop, _, cx| {
                this.library = false;
                let was_masking = this.right == Some(ImagePanel::Masking);
                this.right = Some(ImagePanel::Crop);
                this.tool = Some("crop");
                if was_masking {
                    this.refresh(cx);
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImageMask, _, cx| {
                this.library = false;
                this.right = Some(ImagePanel::Masking);
                this.tool = None;
                this.refresh(cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImageMaskOverlay, _, cx| {
                if this.right == Some(ImagePanel::Masking) {
                    this.masking.overlay = !this.masking.overlay;
                    this.refresh(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ImageMaskOverlayMode, _, cx| {
                if this.right == Some(ImagePanel::Masking) {
                    this.masking.view = this.masking.view.next();
                    this.refresh(cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &ImageRemove, _, cx| this.show_panel(ImagePanel::Remove, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ImageHistory, _, cx| {
                    this.show_panel(ImagePanel::History, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &ImagePresets, _, cx| {
                    this.show_panel(ImagePanel::Presets, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ImageVersions, _, cx| {
                this.show_panel(ImagePanel::Versions, cx)
            }))
            .on_action(
                cx.listener(|this, _: &ImageInfo, _, cx| this.show_panel(ImagePanel::Info, cx)),
            )
            .on_action(cx.listener(|this, _: &ImageKeywords, _, cx| {
                this.show_panel(ImagePanel::Keywords, cx)
            }))
            .on_action(cx.listener(|this, _: &ImageVisualizeSpots, _, cx| {
                if this.right == Some(ImagePanel::Remove) {
                    this.retouch.visualize = !this.retouch.visualize;
                    this.refresh(cx);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &ImageRefreshSpot, _, cx| {
                if this.right == Some(ImagePanel::Remove)
                    && this.editor.session.active_spot.is_some()
                {
                    this.background_command("spot.refreshSource", json!({}), cx);
                } else {
                    this.action("filmstrip", cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &ImageDelete, _, cx| match this.right {
                    Some(ImagePanel::Remove) if this.editor.session.active_spot.is_some() => {
                        this.command("spot.delete", json!({}), cx)
                    }
                    Some(ImagePanel::Masking) if this.editor.session.active_mask.is_some() => {
                        this.command("mask.delete", json!({}), cx)
                    }
                    Some(ImagePanel::RedEye) => {
                        this.command("redeye.delete", json!({"index":this.retouch.eye}), cx)
                    }
                    _ => this.command("photo.delete", json!({}), cx),
                }),
            )
            .on_action(
                cx.listener(|this, _: &ImageFit, window, cx| this.toggle_pixel_zoom(window, cx)),
            )
            .size_full()
            .min_h_0()
            .gap(scaled(0.0))
            .bg(p.canvas)
            .text_color(p.ink)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.masking.cursor.is_some()
                    && this
                        .canvas_bounds
                        .get()
                        .is_none_or(|bounds| !bounds.contains(&event.position))
                {
                    this.masking.cursor = None;
                    cx.notify();
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    if this.move_mask_drag(event.position, event.modifiers.alt, cx) {
                        return;
                    }
                    this.move_compare_drag(event.position, cx);
                    this.move_slider(event.position.x, cx);
                    this.move_curve(event, cx);
                    this.move_mask_range(event.position.x, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, _, cx| {
                    this.masking.brush_alt = event.modifiers.alt;
                    this.end_slider(cx);
                    this.end_curve(cx);
                    this.end_mask_range(cx);
                    this.image_gesture_end(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, _, cx| {
                    this.masking.brush_alt = event.modifiers.alt;
                    this.end_slider(cx);
                    this.end_curve(cx);
                    this.end_mask_range(cx);
                    this.image_gesture_end(cx);
                }),
            )
            .child(top);
        if let Some(menu) = self.menu {
            let items: &[(&str, &str)] = match menu {
                "File" => &[
                    ("Import photos…", "import"),
                    ("New Album…", "new-album"),
                    ("New Folder…", "new-folder"),
                    ("New Smart Album…", "new-smart-album"),
                    ("New Smart Album from Filter…", "smart-album-from-filter"),
                    ("Create Preset…", "create-preset"),
                    ("Import Profiles & Presets…", "import-presets"),
                    ("Export Presets…", "export-presets"),
                    ("Save adjustments", "save"),
                    ("Export…", "export"),
                    ("Export PNG…", "export-png"),
                ],
                "Edit" => &[
                    ("Undo", "undo"),
                    ("Redo", "redo"),
                    ("Reset edits", "develop.reset"),
                ],
                "View" => &[
                    ("Photo Grid", "library"),
                    ("Detail", "detail"),
                    ("My Photos sidebar", "sidebar"),
                    ("Filmstrip", "filmstrip"),
                    ("Compare Before and After", "before-after"),
                    ("Before/After Split", "before-after-split"),
                    ("Before/After Top/Bottom", "before-after-top-bottom"),
                    (
                        "Before/After Split Top/Bottom",
                        "before-after-split-top-bottom",
                    ),
                    ("Show Original", "original"),
                    (
                        "Copy After’s Settings to Before",
                        "beforeAfter.copyAfterToBefore",
                    ),
                    (
                        "Copy Before’s Settings to After",
                        "beforeAfter.copyBeforeToAfter",
                    ),
                    ("Swap Before and After Settings", "beforeAfter.swap"),
                    ("Reset Before to Import State", "beforeAfter.resetBefore"),
                ],
                "Photo" => &[
                    ("Auto Settings", "develop.auto"),
                    ("Black & White", "develop.treatment"),
                    ("Rotate Left", "photo.rotateLeft"),
                    ("Rotate Right", "photo.rotateRight"),
                    ("Delete Photo", "photo.delete"),
                    ("Restore Photo", "photo.restore"),
                ],
                "Window" => &[
                    ("History", "history"),
                    ("Hide edit tools", "panels"),
                    ("My Photos sidebar", "sidebar"),
                ],
                _ => &[
                    ("Keyboard shortcuts", "shortcuts"),
                    ("About Images", "about"),
                ],
            };
            layout = layout.child(
                components::row()
                    .flex_wrap()
                    .px(scaled(12.0))
                    .py(scaled(6.0))
                    .bg(p.surface)
                    .children(items.iter().enumerate().map(|(index, (label, action))| {
                        button(
                            ("images-menu-action", index),
                            *label,
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.action(action, cx)))
                    })),
            );
        }
        let mut content = div().flex().flex_1().min_h_0().min_w_0();
        if self.left_open {
            content = content.child(self.library_sidebar(p, cx));
        }
        let centre = if self.library {
            self.library_panel((width - left_width - right_width - 58.0).max(200.0), p, cx)
        } else {
            self.photo_canvas(p, cx)
        };
        let mut middle = components::column()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .gap(scaled(0.0))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .p(scaled(12.0))
                    .child(centre),
            );
        if !self.library && self.filmstrip_visible {
            middle = middle.child(self.filmstrip(p, cx));
        }
        let mut bottom = components::row()
            .w_full()
            .flex_wrap()
            .flex_shrink_0()
            .justify_between()
            .px(scaled(12.0))
            .py(scaled(6.0))
            .bg(p.surface)
            .child(
                components::row()
                    .child(
                        button("images-grid", "Photo Grid", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.action("library", cx))),
                    )
                    .child(
                        button("images-detail", "Detail", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.action("detail", cx))),
                    )
                    .child(format!(
                        "{} photos",
                        self.editor.session.catalog.photos().count()
                    )),
            );
        if self.editor.session.active().is_some() {
            bottom = bottom.child(
                components::row()
                    .flex_wrap()
                    .children((0..=5).map(|rating| {
                        button(
                            ("images-rate", rating),
                            if rating == 0 {
                                "☆".into()
                            } else {
                                "★".repeat(rating)
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .px(scaled(3.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.command("photo.rate", json!({"rating":rating}), cx)
                        }))
                    }))
                    .child(
                        button("images-fit", zoom_label, p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, window, cx| this.toggle_pixel_zoom(window, cx)),
                        ),
                    ),
            );
        }
        middle = middle.child(bottom);
        content = content.child(middle);
        if self.presets.open {
            content = content.child(
                div()
                    .w(scaled(250.))
                    .h_full()
                    .flex_shrink_0()
                    .child(self.preset_panel(p, cx)),
            );
        }
        if self.right.is_some() {
            content = content.child(
                div()
                    .w(scaled(250.0))
                    .h_full()
                    .flex_shrink_0()
                    .border_l_1()
                    .border_color(p.line)
                    .child(self.inspector(p, window, cx)),
            );
        }
        let tools = self.tool_strip(p, cx);
        layout = layout.child(content.child(tools));
        if self.importing
            || self.processing
            || self.rendering
            || self.has_running_write()
            || !self.status.is_empty()
        {
            layout = layout.child(
                components::row()
                    .flex_shrink_0()
                    .px(scaled(12.0))
                    .py(scaled(5.0))
                    .text_size(scaled(11.0))
                    .child(
                        div().flex_1().min_w_0().child(
                            if self
                                .save_cancel
                                .iter()
                                .chain(self.export_cancel.iter())
                                .chain(self.import_cancel.iter())
                                .any(|cancel| cancel.load(Ordering::Relaxed))
                            {
                                "Cancelling…".to_owned()
                            } else if self.saving {
                                "Saving adjustments…".to_owned()
                            } else if self.export_cancel.is_some() {
                                self.export_progress_text()
                            } else if self.autosave.pending {
                                "Changes waiting to save…".to_owned()
                            } else if self.loading_catalog {
                                "Loading library…".to_owned()
                            } else if self.importing {
                                self.import_status()
                            } else if !self.status.is_empty() {
                                self.status.clone()
                            } else {
                                "Rendering…".to_owned()
                            },
                        ),
                    )
                    .when(
                        self.import_recovery.is_some() && self.import_cancel.is_none(),
                        |row| {
                            row.child(
                                button(
                                    "images-import-recover",
                                    "Retry Recovery",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.retry_import_recovery(cx)),
                                ),
                            )
                        },
                    )
                    .when(self.has_running_write(), |row| {
                        row.child(
                            button("image-cancel-write", "Cancel", p, ButtonVariant::Secondary)
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_writes(cx))),
                        )
                    })
                    .when(
                        !self.rendering
                            && (self.preview_failed || !self.thumbnail_failed.is_empty()),
                        |row| {
                            row.child(
                                button(
                                    "image-retry-render",
                                    "Retry preview",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.thumbnail_failed.clear();
                                        this.status.clear();
                                        this.refresh(cx);
                                    },
                                )),
                            )
                        },
                    ),
            );
        }
        layout
            .relative()
            .children(self.export_dialog_element(window, cx))
            .children(self.album_dialog_element(window, cx))
            .children(self.smart_dialog_element(window, cx))
            .children(self.preset_dialog_element(window, cx))
            .children(self.version_dialog_element(window, cx))
            .children(self.about_element(window, cx))
            .children(self.import_dialog_element(window, cx))
    }
}
