//! Original Whiteboard library, toolbar and inspector structure in GPUI.
use super::*;
use crate::components::icon;

pub(super) fn control(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .tab_index(0)
        .px(scaled(8.0))
        .h(scaled(28.0))
        .rounded(scaled(5.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(scaled(12.0))
        .hover(move |s| s.bg(p.hover))
        .child(label)
}
fn glyph(id: &'static str, name: &'static str, p: Palette) -> Stateful<Div> {
    control(id, "", p)
        .w(scaled(30.0))
        .child(icon(name, p.ink, 17.0))
}
impl WhiteboardView {
    pub(super) fn commit_note(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.commit_properties(cx) {
            return false;
        }
        if !self.note_dirty {
            return true;
        }
        let Some((board_id, object_id)) = self.note_target else {
            self.note_dirty = false;
            return true;
        };
        let text = self.note_input.read(cx).text().to_owned();
        if text.len() >= 32_000 {
            self.status = "Notes must be shorter than 32,000 bytes.".into();
            cx.notify();
            return false;
        }
        let old = self
            .data
            .boards
            .iter()
            .find(|b| b.id == board_id)
            .and_then(|b| b.objects.iter().find(|o| o.id == object_id))
            .and_then(|o| match &o.kind {
                Kind::Note { text, .. } => Some(text.clone()),
                _ => None,
            });
        let Some(old) = old else {
            self.status = "The note being edited is no longer available.".into();
            cx.notify();
            return false;
        };
        self.note_dirty = false;
        if old != text {
            self.remember();
            if let Some(object) = self
                .data
                .boards
                .iter_mut()
                .find(|b| b.id == board_id)
                .and_then(|b| b.objects.iter_mut().find(|o| o.id == object_id))
            {
                if let Kind::Note { text: body, .. } = &mut object.kind {
                    *body = text;
                }
            }
            self.edited(cx);
        }
        true
    }
    pub(super) fn sync_note(&mut self, cx: &mut Context<Self>) {
        self.sync_properties(cx);
        if self.note_dirty {
            return;
        }
        let note = self
            .selected
            .first()
            .filter(|_| self.selected.len() == 1)
            .and_then(|id| self.data.board()?.objects.iter().find(|o| o.id == *id))
            .and_then(|o| match &o.kind {
                Kind::Note { text, .. } => Some((o.id, text.clone())),
                _ => None,
            });
        if let Some((id, text)) = note {
            let changed_target = self.note_target != Some((self.data.active, id));
            self.note_target = Some((self.data.active, id));
            self.note_input.update(cx, |input, cx| {
                input.set_text(&text, cx);
                if changed_target {
                    input.clear_history();
                }
            });
        } else {
            self.note_target = None;
        }
    }
    pub(super) fn erase_at(&mut self, point: model::Vec2) {
        let hit = self
            .data
            .board()
            .and_then(|b| {
                b.objects
                    .iter()
                    .rev()
                    .find(|o| o.hit_with_radius(point, 9.0 / self.zoom))
            })
            .map(|o| o.id);
        if let Some(id) = hit {
            if !self.drag_changed {
                self.remember();
                self.drag_changed = true;
            }
            if let Some(board) = self.data.board_mut() {
                board.objects.retain(|o| o.id != id);
            }
            self.selected.retain(|n| *n != id);
        }
    }
    pub(super) fn new_board(&mut self, cx: &mut Context<Self>) {
        if self.renaming {
            self.rename_board(cx);
        }
        if !self.commit_note(cx) {
            return;
        }
        if self.loading || self.blocked || self.data.boards.len() >= 100 {
            return;
        }
        let id = self.data.next_id;
        let Some(next) = id.checked_add(1) else {
            return;
        };
        self.undo.clear();
        self.redo.clear();
        self.renaming = false;
        self.rename_target = None;
        self.has_saved_boards = true;
        self.data.next_id = next;
        self.data.active = id;
        self.data.boards.push(Board {
            id,
            title: format!("Board {}", self.data.boards.len() + 1),
            objects: Vec::new(),
        });
        self.library_open = false;
        self.selected.clear();
        self.sync_note(cx);
        self.pan = vec2(-640.0, -360.0);
        self.zoom = 1.0;
        self.edited(cx);
    }
    pub(super) fn open_board(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.renaming {
            self.rename_board(cx);
        }
        if !self.commit_note(cx) {
            return;
        }
        if !self.data.boards.iter().any(|b| b.id == id) {
            return;
        }
        if self.data.active != id {
            self.undo.clear();
            self.redo.clear();
            self.pan = vec2(-640.0, -360.0);
            self.zoom = 1.0;
        }
        self.renaming = false;
        self.rename_target = None;
        self.show_board_actions = false;
        self.data.active = id;
        self.library_open = false;
        self.selected.clear();
        self.sync_note(cx);
        self.draft.clear();
        self.refresh(cx);
        self.save(cx);
        cx.notify();
    }
    pub(super) fn rename_board(&mut self, cx: &mut Context<Self>) {
        if self.renaming {
            self.rename_changed(cx);
            if let Some(id) = self.rename_target {
                if let Some(board) = self.data.boards.iter_mut().find(|b| b.id == id) {
                    if board.title.trim().is_empty() {
                        board.title = "Untitled board".into();
                        self.edited(cx);
                    }
                }
            }
            self.renaming = false;
            self.rename_target = None;
            self.save(cx);
        } else {
            let title = self
                .data
                .board()
                .map(|b| b.title.clone())
                .unwrap_or_default();
            self.text.update(cx, |v, cx| {
                v.set_text(&title, cx);
                v.clear_history();
            });
            self.rename_target = Some(self.data.active);
            self.rename_edited = false;
            self.renaming = true;
            self.sidebar_open = true;
        }
        cx.notify();
    }
    pub(super) fn rename_changed(&mut self, cx: &mut Context<Self>) {
        if !self.renaming {
            return;
        }
        let Some(id) = self.rename_target else {
            return;
        };
        let raw = self.text.read(cx).text().to_owned();
        let title = library::bounded_title(&raw);
        if title != raw {
            self.text.update(cx, |v, cx| v.set_text(&title, cx));
        }
        if self
            .data
            .boards
            .iter()
            .find(|b| b.id == id)
            .is_some_and(|b| b.title != title)
        {
            if !self.rename_edited {
                self.remember();
                self.rename_edited = true;
            }
            if let Some(board) = self.data.boards.iter_mut().find(|b| b.id == id) {
                board.title = title;
            }
            self.edited(cx);
        }
    }
    fn fit_board(&mut self, cx: &mut Context<Self>) {
        let mut bounds = None::<[f32; 4]>;
        if let Some(board) = self.data.board() {
            for o in &board.objects {
                let b = o.world_bounds();
                bounds = Some(
                    bounds
                        .map(|r| {
                            [
                                r[0].min(b[0]),
                                r[1].min(b[1]),
                                r[2].max(b[2]),
                                r[3].max(b[3]),
                            ]
                        })
                        .unwrap_or(b),
                );
            }
        }
        let b = bounds.unwrap_or([-640.0, -360.0, 640.0, 360.0]);
        let area = self.bounds.get();
        let w = f32::from(area.size.width);
        let h = f32::from(area.size.height);
        self.zoom = ((w - 80.0) / (b[2] - b[0]).max(1.0))
            .min((h - 80.0) / (b[3] - b[1]).max(1.0))
            .clamp(0.1, 4.0);
        self.pan = vec2(
            (b[0] + b[2] - w / self.zoom) / 2.0,
            (b[1] + b[3] - h / self.zoom) / 2.0,
        );
        self.refresh(cx);
        cx.notify();
    }
    fn import_image(&mut self, cx: &mut Context<Self>) {
        if self.importing || self.blocked {
            return;
        }
        self.importing = true;
        let board = self.data.active;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Add image".into()),
        });
        cx.spawn(async move |this, cx| {
            let path = match picker.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let Some(path) = path else {
                let _ = this.update(cx, |v, cx| {
                    v.importing = false;
                    cx.notify();
                });
                return;
            };
            let task = cx.background_executor().spawn(async move {
                use base64::Engine as _;
                use std::io::Read;
                let mut bytes = Vec::new();
                std::fs::File::open(path)
                    .map_err(|e| e.to_string())?
                    .take(5 * 1024 * 1024 + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| e.to_string())?;
                if bytes.len() > 5 * 1024 * 1024 {
                    return Err("Choose an image no larger than 5 MiB.".to_owned());
                }
                let format = image::guess_format(&bytes).map_err(|e| e.to_string())?;
                let mime = match format {
                    image::ImageFormat::Png => "image/png",
                    image::ImageFormat::Jpeg => "image/jpeg",
                    image::ImageFormat::WebP => "image/webp",
                    _ => return Err("Choose a PNG, JPEG or WebP image.".into()),
                };
                let (w, h) = image::ImageReader::with_format(std::io::Cursor::new(&bytes), format)
                    .into_dimensions()
                    .map_err(|e| e.to_string())?;
                if w == 0
                    || h == 0
                    || w > 32768
                    || h > 32768
                    || u64::from(w) * u64::from(h) > 32_000_000
                {
                    return Err("Image dimensions exceed the board limit.".into());
                }
                let scale = (640.0 / w as f32).min(480.0 / h as f32).min(1.0);
                Ok(Kind::Image {
                    data: base64::engine::general_purpose::STANDARD.encode(bytes),
                    mime: mime.into(),
                    size: [w as f32 * scale, h as f32 * scale],
                })
            });
            let result = task.await;
            let _ =
                this.update(cx, |v, cx| {
                    v.importing = false;
                    match result {
                        Ok(kind) if v.data.active == board => {
                            let bounds = v.bounds.get();
                            let center = v.world(bounds.center());
                            v.add_object([center.x - 160.0, center.y - 120.0], kind, cx);
                            v.tool = Tool::Select;
                        }
                        Ok(_) => v.status =
                            "The active board changed; add the image again to the intended board."
                                .into(),
                        Err(error) => v.status = error,
                    }
                    cx.notify();
                });
        })
        .detach();
    }
    pub(super) fn duplicate_selection(&mut self, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        let copies = self
            .data
            .board()
            .map(|b| {
                b.objects
                    .iter()
                    .filter(|o| self.selected.contains(&o.id))
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if copies.is_empty() {
            return;
        }
        self.remember();
        self.selected.clear();
        for mut object in copies {
            let id = self.data.next_id;
            let Some(next) = id.checked_add(1) else {
                break;
            };
            self.data.next_id = next;
            object.id = id;
            object.position[0] += 24.0;
            object.position[1] += 24.0;
            if let Some(board) = self.data.board_mut() {
                if board.objects.len() >= MAX_OBJECTS {
                    break;
                }
                board.objects.push(object);
                self.selected.push(id);
            }
        }
        self.edited(cx);
    }
    pub(super) fn handle_points(&self, object: &Object) -> [model::Vec2; 5] {
        let b = object.local_bounds();
        let mx = (b[0] + b[2]) / 2.0;
        [
            object.world_point(vec2(b[0], b[1])),
            object.world_point(vec2(b[2], b[1])),
            object.world_point(vec2(b[2], b[3])),
            object.world_point(vec2(b[0], b[3])),
            object.world_point(vec2(mx, b[1] - 24.0 / self.zoom)),
        ]
    }
    pub(super) fn hit_handle(&self, p: model::Vec2) -> Option<HandleDrag> {
        for object in self
            .data
            .board()?
            .objects
            .iter()
            .rev()
            .filter(|o| self.selected.contains(&o.id))
        {
            for (index, point) in self.handle_points(object).into_iter().enumerate() {
                if (point - p).length() < 8.0 / self.zoom {
                    return Some(if index == 4 {
                        HandleDrag::Rotate(object.clone())
                    } else {
                        HandleDrag::Resize(object.clone(), index)
                    });
                }
            }
        }
        None
    }
    pub(super) fn move_handle(
        &mut self,
        start: model::Vec2,
        p: model::Vec2,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.handle_drag.clone() else {
            return;
        };
        if (p - start).length() < 0.5 && !self.drag_changed {
            return;
        }
        if !self.drag_changed {
            self.remember();
            self.drag_changed = true;
        }
        let mut next = match &drag {
            HandleDrag::Rotate(o) | HandleDrag::Resize(o, _) => o.clone(),
        };
        match drag {
            HandleDrag::Rotate(old) => {
                let center = old.world_point(old.pivot());
                next.rotation = old.rotation + (p.y - center.y).atan2(p.x - center.x)
                    - (start.y - center.y).atan2(start.x - center.x);
            }
            HandleDrag::Resize(old, corner) => {
                let b = old.local_bounds();
                let local = old.local_point(p);
                let left = corner == 0 || corner == 3;
                let top = corner < 2;
                let sx = (if left { b[2] - local.x } else { local.x - b[0] }).max(3.0)
                    / (b[2] - b[0]).max(1.0);
                let sy = (if top { b[3] - local.y } else { local.y - b[1] }).max(3.0)
                    / (b[3] - b[1]).max(1.0);
                let anchor = old.world_point(vec2(
                    if left { b[2] } else { b[0] },
                    if top { b[3] } else { b[1] },
                ));
                match &mut next.kind {
                    Kind::Ink { points, .. } => {
                        for q in points {
                            q[0] *= sx;
                            q[1] *= sy;
                        }
                    }
                    Kind::Shape { size, .. }
                    | Kind::Note { size, .. }
                    | Kind::Image { size, .. } => {
                        size[0] = (size[0] * sx).clamp(-5000.0, 5000.0);
                        size[1] = (size[1] * sy).clamp(-5000.0, 5000.0);
                    }
                }
                let n = next.local_bounds();
                let after = next.world_point(vec2(
                    if left { n[2] } else { n[0] },
                    if top { n[3] } else { n[1] },
                ));
                next.position[0] += anchor.x - after.x;
                next.position[1] += anchor.y - after.y;
            }
        }
        if next.valid() {
            if let Some(board) = self.data.board_mut() {
                if let Some(object) = board.objects.iter_mut().find(|o| o.id == next.id) {
                    *object = next;
                }
            }
        }
        self.refresh(cx);
        cx.notify();
    }
    pub(super) fn render_board(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if std::mem::take(&mut self.rename_restore_focus) {
            window.focus(&self.focus);
        }
        self.last_canvas_focus = self.focus.is_focused(window);
        let p = Palette::new(self.dark, WorkspaceAccent::Whiteboard);
        if self.library_open {
            return self.original_board_library(p, cx);
        }
        let title = self
            .data
            .board()
            .map(|b| b.title.clone())
            .unwrap_or_else(|| "Untitled board".into());
        let header = div()
            .id("board-header")
            .overflow_x_scroll()
            .flex()
            .items_center()
            .gap(scaled(6.0))
            .px(scaled(14.0))
            .h(scaled(46.0))
            .flex_shrink_0()
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(
                control("all-boards", "All boards", p).on_click(cx.listener(|v, _, _, cx| {
                    if !v.commit_note(cx) {
                        return;
                    }
                    if v.renaming {
                        v.rename_board(cx);
                    }
                    v.library_open = true;
                    v.save(cx);
                    cx.notify();
                })),
            )
            .child(
                glyph("board-sidebar", "panel-left", p).on_click(cx.listener(|v, _, _, cx| {
                    v.sidebar_open = !v.sidebar_open;
                    cx.notify();
                })),
            )
            .child(
                div()
                    .min_w(scaled(120.0))
                    .flex_1()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(scaled(10.0))
                            .text_color(p.accent)
                            .child("WHITEBOARD"),
                    )
                    .child(div().truncate().child(title)),
            )
            .child(control("rename-board", "Rename", p).on_click(cx.listener(
                |v, _, window, cx| {
                    if !v.renaming {
                        v.rename_board(cx);
                    }
                    window.focus(&v.text.focus_handle(cx));
                },
            )))
            .child(
                div()
                    .text_size(scaled(11.0))
                    .text_color(p.muted)
                    .child(if self.saving {
                        "Saving…"
                    } else if self.dirty() {
                        "Unsaved changes"
                    } else {
                        "Saved on this Mac"
                    }),
            )
            .child(
                glyph("board-undo", "undo-2", p)
                    .on_click(cx.listener(|v, _, _, cx| v.history(false, cx))),
            )
            .child(
                glyph("board-redo", "redo-2", p)
                    .on_click(cx.listener(|v, _, _, cx| v.history(true, cx))),
            )
            .child(
                control("save-board", "Save board", p).on_click(cx.listener(|v, _, _, cx| {
                    if v.commit_note(cx) {
                        v.save(cx);
                    }
                })),
            )
            .child(
                control(
                    "add-image",
                    if self.importing {
                        "Adding…"
                    } else {
                        "Add image"
                    },
                    p,
                )
                .bg(p.hover)
                .on_click(cx.listener(|v, _, _, cx| v.import_image(cx))),
            )
            .child(
                control("board-export", "Export", p).on_click(cx.listener(|v, _, _, cx| {
                    v.show_export = !v.show_export;
                    v.show_custom_color = false;
                    v.show_pens = false;
                    v.show_shapes = false;
                    v.show_board_actions = false;
                    cx.notify();
                })),
            );
        let mut tools = div()
            .id("board-tools")
            .flex()
            .items_center()
            .gap(scaled(6.0))
            .px(scaled(14.0))
            .h(scaled(44.0))
            .flex_shrink_0()
            .overflow_x_scroll()
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(
                div()
                    .text_size(scaled(10.0))
                    .text_color(p.muted)
                    .child("TOOLS"),
            );
        for (id, name, label, tool) in [
            ("select", "mouse-pointer-2", "", Tool::Select),
            ("hand", "hand", "", Tool::Hand),
            ("pen", "pencil", "Pen", Tool::Ink(InkStyle::Pen)),
            ("eraser", "eraser", "", Tool::Eraser),
            (
                "shapes",
                "square",
                "Shapes",
                Tool::Shape(ShapeKind::Rectangle),
            ),
            ("note", "sticky-note", "", Tool::Note),
        ] {
            let active = self.tool == tool || (id == "pen" && matches!(self.tool, Tool::Ink(_)));
            let label = if id == "pen" {
                if let Tool::Ink(style) = self.tool {
                    style.label()
                } else {
                    label
                }
            } else {
                label
            };
            tools = tools.child(
                control(id, label, p)
                    .flex_shrink_0()
                    .gap(scaled(5.0))
                    .bg(if active { p.hover } else { p.surface })
                    .child(icon(name, p.ink, 17.0))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if !v.commit_note(cx) {
                            return;
                        }
                        v.show_custom_color = false;
                        v.show_export = false;
                        v.show_board_actions = false;
                        if id == "pen" {
                            v.show_pens = !v.show_pens;
                            if !matches!(v.tool, Tool::Ink(_)) {
                                v.tool = tool;
                            }
                            v.show_shapes = false;
                        } else {
                            v.tool = tool;
                            v.show_pens = false;
                            if id == "shapes" {
                                v.show_shapes = !v.show_shapes;
                            } else {
                                v.show_shapes = false;
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        tools = tools.child(
            div()
                .ml(scaled(12.0))
                .text_size(scaled(10.0))
                .text_color(p.muted)
                .child("COLOR"),
        );
        for (i, color) in [
            [33, 39, 47],
            [39, 111, 171],
            [198, 69, 63],
            [46, 130, 91],
            [224, 157, 48],
            [139, 85, 173],
        ]
        .into_iter()
        .enumerate()
        {
            let rgbv =
                (u32::from(color[0]) << 16) | (u32::from(color[1]) << 8) | u32::from(color[2]);
            tools = tools.child(
                div()
                    .id(("ink-color", i))
                    .tab_index(0)
                    .size(scaled(22.0))
                    .flex_shrink_0()
                    .rounded_full()
                    .border_2()
                    .border_color(if self.color == color {
                        p.accent
                    } else {
                        p.surface
                    })
                    .bg(rgb(rgbv))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.color = color;
                        v.show_custom_color = false;
                        cx.notify();
                    })),
            );
        }
        tools = tools
            .child(
                glyph("custom-color", "palette", p).on_click(cx.listener(|v, _, _, cx| {
                    v.show_custom_color = !v.show_custom_color;
                    v.show_pens = false;
                    v.show_shapes = false;
                    v.show_export = false;
                    v.show_board_actions = false;
                    if v.show_custom_color {
                        let color = v.color;
                        v.custom_color
                            .update(cx, |picker, cx| picker.set_color(color, cx));
                    }
                    cx.notify();
                })),
            )
            .child(
                div()
                    .ml(scaled(10.0))
                    .text_size(scaled(10.0))
                    .text_color(p.muted)
                    .child("SIZE"),
            )
            .child(self.board_slider(
                "stroke-width",
                sliders::SliderKind::Stroke,
                self.stroke_width,
                95.0,
                p,
                cx,
            ))
            .child(format!("{:.0} px", self.stroke_width));
        if matches!(self.tool,Tool::Shape(shape) if !shape.is_open()) {
            tools = tools.child(
                control(
                    "shape-fill",
                    if self.shape_filled {
                        "☑ Fill"
                    } else {
                        "☐ Fill"
                    },
                    p,
                )
                .on_click(cx.listener(|v, _, _, cx| {
                    v.shape_filled = !v.shape_filled;
                    cx.notify();
                })),
            );
        }
        let mut sidebar = div()
            .w(scaled(232.0))
            .flex_shrink_0()
            .border_r_1()
            .border_color(p.line)
            .bg(p.surface)
            .p(scaled(13.0))
            .flex()
            .flex_col()
            .gap(scaled(8.0));
        sidebar = sidebar.child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(scaled(10.0))
                        .text_color(p.muted)
                        .child(format!("BOARDS {}", self.data.boards.len())),
                )
                .child(glyph("board-actions", "ellipsis", p).on_click(cx.listener(
                    |v, _, _, cx| {
                        v.show_board_actions = !v.show_board_actions;
                        v.show_custom_color = false;
                        v.show_pens = false;
                        v.show_shapes = false;
                        v.show_export = false;
                        cx.notify();
                    },
                )))
                .child(
                    glyph("add-board", "plus", p)
                        .on_click(cx.listener(|v, _, _, cx| v.new_board(cx))),
                ),
        );
        for board in &self.data.boards {
            let id = board.id;
            sidebar = sidebar.child(
                control(("board", id), board.title.clone(), p)
                    .justify_start()
                    .bg(if id == self.data.active {
                        p.hover
                    } else {
                        p.surface
                    })
                    .on_click(cx.listener(move |v, _, _, cx| v.open_board(id, cx))),
            );
        }
        if self.renaming {
            sidebar = sidebar
                .child(
                    div()
                        .mt(scaled(7.0))
                        .text_size(scaled(10.0))
                        .text_color(p.muted)
                        .child("RENAME BOARD"),
                )
                .child(self.text.clone())
                .child(control("rename-done", "Done", p).on_click(cx.listener(
                    |v, _, window, cx| {
                        v.rename_board(cx);
                        window.focus(&v.focus);
                    },
                )));
        }
        sidebar = sidebar.child(
            div()
                .mt(scaled(12.0))
                .pt(scaled(12.0))
                .border_t_1()
                .border_color(p.line)
                .text_size(scaled(10.0))
                .text_color(p.muted)
                .child("INSPECTOR"),
        );
        sidebar = sidebar.child(self.object_inspector(p, cx));
        if self.note_target.is_some() {
            sidebar = sidebar
                .child(div().text_size(scaled(12.0)).child("Note text"))
                .child(
                    div()
                        .h(scaled(160.0))
                        .w_full()
                        .child(self.note_input.clone()),
                );
        }
        let bounds = self.bounds.clone();
        let entity = cx.entity().downgrade();
        let image = self.image.clone();
        let mut area = div()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .bg(p.canvas)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::up))
            .on_scroll_wheel(cx.listener(|v, e: &ScrollWheelEvent, _, cx| {
                let delta = e.delta.pixel_delta(px(16.0));
                v.pan = v.pan - vec2(f32::from(delta.x) / v.zoom, f32::from(delta.y) / v.zoom);
                v.refresh(cx);
                cx.notify();
            }))
            .child(
                canvas(
                    move |b, _, cx| {
                        if bounds.get() != b {
                            bounds.set(b);
                            let _ = entity.update(cx, |v, cx| v.refresh(cx));
                        }
                    },
                    move |b, (), window, _| {
                        if let Some(image) = image {
                            let _ = window.paint_image(b, Default::default(), image, 0, false);
                        }
                    },
                )
                .size_full(),
            );
        if self.data.board().is_some_and(|b| b.objects.is_empty()) && self.draft.is_empty() {
            area = area.child(
                div()
                    .absolute()
                    .inset_0()
                    .px(scaled(18.0))
                    .text_center()
                    .justify_center()
                    .text_color(p.muted)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(scaled(8.0))
                    .child(
                        div()
                            .text_size(scaled(18.0))
                            .text_color(rgb(0x7b7b7b))
                            .child("Start with a sketch"),
                    )
                    .child(
                        div()
                            .text_size(scaled(12.0))
                            .text_color(rgb(0x999999))
                            .child("Choose Pen, Shapes or a Sticky note above"),
                    ),
            );
        }
        let narrow_canvas = self.bounds.get().size.width < scaled(650.0);
        let hint = if self.selected.len() > 1 {
            "Drag selection to move · Delete to remove all selected objects"
        } else if !self.selected.is_empty() {
            "Drag object to move · Drag corners to resize · Drag round handle to rotate"
        } else if self.tool == Tool::Hand {
            "Click an object to select · Drag empty canvas to pan"
        } else {
            "Drag empty canvas to select objects · Scroll to pan"
        };
        area = area
            .child(
                div()
                    .absolute()
                    .bottom(scaled(if narrow_canvas { 64.0 } else { 14.0 }))
                    .left(scaled(18.0))
                    .right(scaled(if narrow_canvas { 18.0 } else { 220.0 }))
                    .whitespace_normal()
                    .text_size(scaled(11.0))
                    .text_color(rgb(0x696969))
                    .child(hint),
            )
            .child(
                div()
                    .id("board-zoom-controls")
                    .absolute()
                    .bottom(scaled(14.0))
                    .right(scaled(18.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .p(scaled(4.0))
                    .flex()
                    .items_center()
                    .rounded(scaled(10.0))
                    .border_1()
                    .border_color(p.line)
                    .bg(p.surface)
                    .child(
                        control("zoom-out", "−", p).on_click(cx.listener(|v, _, _, cx| {
                            v.zoom = (v.zoom / 1.25).max(0.1);
                            v.refresh(cx);
                            cx.stop_propagation();
                        })),
                    )
                    .child(
                        control("zoom-reset", format!("{}%", (self.zoom * 100.0) as u32), p)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.zoom = 1.0;
                                v.refresh(cx);
                                cx.stop_propagation();
                            })),
                    )
                    .child(
                        control("zoom-in", "+", p).on_click(cx.listener(|v, _, _, cx| {
                            v.zoom = (v.zoom * 1.25).min(4.0);
                            v.refresh(cx);
                            cx.stop_propagation();
                        })),
                    )
                    .child(
                        control("zoom-fit", "Fit", p).on_click(cx.listener(|v, _, _, cx| {
                            v.fit_board(cx);
                            cx.stop_propagation();
                        })),
                    ),
            );
        let mut root = div()
            .relative()
            .key_context("Whiteboard")
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if v.slider_drag.is_some() {
                    v.move_board_slider(e.position, cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, _| v.slider_drag = None),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, _, _, _| v.slider_drag = None),
            )
            .on_action(cx.listener(|v, _: &BoardUndo, _, cx| {
                v.history(false, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &BoardRedo, _, cx| {
                v.history(true, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &BoardDelete, _, cx| {
                v.delete(cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &BoardSave, _, cx| {
                if v.commit_note(cx) {
                    v.save(cx);
                }
                cx.stop_propagation();
            }))
            .flex()
            .flex_col()
            .size_full()
            .text_color(p.ink)
            .bg(p.canvas)
            .child(header)
            .child(tools)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .when(self.sidebar_open, |row| {
                        row.child(
                            div()
                                .id("board-inspector-scroll")
                                .bg(p.surface)
                                .h_full()
                                .overflow_y_scroll()
                                .child(sidebar),
                        )
                    })
                    .child(area),
            );
        if let Some(actions) = self.board_action_popup(p, cx) {
            root = root.child(actions);
        }
        if self.show_custom_color {
            root = root.child(
                div()
                    .absolute()
                    .occlude()
                    .top(scaled(92.0))
                    .right(scaled(16.0))
                    .p(scaled(12.0))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(8.0))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .mb(scaled(8.0))
                            .child("Custom color")
                            .child(control("close-custom-color", "Close", p).on_click(
                                cx.listener(|v, _, _, cx| {
                                    v.show_custom_color = false;
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(self.custom_color.clone()),
            );
        }
        if self.show_pens {
            let mut menu = div()
                .occlude()
                .absolute()
                .top(scaled(92.0))
                .left(scaled(100.0))
                .w(scaled(180.0))
                .p(scaled(8.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(8.0))
                .flex()
                .flex_col();
            for (i, style) in InkStyle::ALL.into_iter().enumerate() {
                menu = menu.child(
                    control(("ink-style", i), style.label(), p)
                        .justify_start()
                        .on_click(cx.listener(move |v, _, window, cx| {
                            v.tool = Tool::Ink(style);
                            v.show_pens = false;
                            window.focus(&v.focus);
                            cx.notify();
                        })),
                );
            }
            root = root.child(menu);
        }
        if self.show_shapes {
            let mut palette = div()
                .occlude()
                .absolute()
                .top(scaled(92.0))
                .left(scaled(140.0))
                .w(scaled(350.0))
                .p(scaled(10.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(8.0))
                .flex()
                .flex_wrap()
                .gap(scaled(5.0));
            for (i, shape) in ShapeKind::ALL.into_iter().enumerate() {
                palette = palette.child(control(("shape", i), shape.label(), p).on_click(
                    cx.listener(move |v, _, _, cx| {
                        v.tool = Tool::Shape(shape);
                        v.show_shapes = false;
                        cx.notify();
                    }),
                ));
            }
            root = root.child(palette);
        }
        if self.show_export {
            root = root.child(
                div()
                    .occlude()
                    .absolute()
                    .top(scaled(44.0))
                    .right(scaled(14.0))
                    .p(scaled(8.0))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .flex()
                    .flex_col()
                    .child(control("export-png", "PNG image", p).on_click(cx.listener(
                        |v, _, window, cx| {
                            window.focus(&v.focus);
                            v.show_export = false;
                            v.export(true, window, cx);
                        },
                    )))
                    .child(control("export-svg", "SVG image", p).on_click(cx.listener(
                        |v, _, window, cx| {
                            window.focus(&v.focus);
                            v.show_export = false;
                            v.export(false, window, cx);
                        },
                    ))),
            );
        }
        if !self.status.is_empty() {
            root = root.child(
                div()
                    .absolute()
                    .bottom(scaled(4.0))
                    .left(scaled(16.0))
                    .text_size(scaled(12.0))
                    .bg(p.surface)
                    .child(self.status.clone()),
            );
        }
        root.into_any_element()
    }
}
