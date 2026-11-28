//! Native GPUI whiteboard using the existing version-1 object format.
#[path = "whiteboard_chrome.rs"]
mod chrome;
#[path = "whiteboard_color.rs"]
mod color_picker;
#[path = "whiteboard_inspector.rs"]
mod inspector;
#[path = "whiteboard_library.rs"]
mod library;
#[path = "whiteboard_model.rs"]
mod model;
#[path = "whiteboard_sliders.rs"]
mod sliders;
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Blurred, Changed, Submitted, TextInput},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use model::{
    Board, BoardFile, InkStyle, Kind, MAX_OBJECTS, MAX_POINTS, Object, ShapeKind, Tool, vec2,
};
use std::{cell::Cell, path::PathBuf, rc::Rc, sync::Arc};

actions!(
    polymath_whiteboard,
    [BoardUndo, BoardRedo, BoardDelete, BoardSave]
);
#[derive(Clone)]
enum HandleDrag {
    Resize(Object, usize),
    Rotate(Object),
}
pub struct WhiteboardView {
    data: BoardFile,
    undo: Vec<BoardFile>,
    redo: Vec<BoardFile>,
    dark: bool,
    tool: Tool,
    selected: Vec<u64>,
    draft: Vec<[f32; 2]>,
    drag_start: Option<model::Vec2>,
    drag_objects: Vec<Object>,
    drag_changed: bool,
    pan: model::Vec2,
    zoom: f32,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    image: Option<Arc<RenderImage>>,
    rendering: bool,
    render_again: bool,
    revision: u64,
    saved: u64,
    saving: bool,
    save_again: bool,
    path: Option<PathBuf>,
    loading: bool,
    blocked: bool,
    status: String,
    text: Entity<TextInput>,
    note_input: Entity<TextInput>,
    inspector: inspector::InspectorState,
    note_target: Option<(u64, u64)>,
    note_dirty: bool,
    _note_subscriptions: Vec<Subscription>,
    focus: FocusHandle,
    last_canvas_focus: bool,
    show_shapes: bool,
    show_pens: bool,
    library_open: bool,
    sidebar_open: bool,
    renaming: bool,
    rename_target: Option<u64>,
    rename_edited: bool,
    rename_restore_focus: bool,
    has_saved_boards: bool,
    show_board_actions: bool,
    delete_pending: bool,
    custom_color: Entity<color_picker::ColorPicker>,
    show_custom_color: bool,
    shape_filled: bool,
    slider_drag: Option<sliders::SliderDrag>,
    _control_subscriptions: Vec<Subscription>,
    show_export: bool,
    color: [u8; 3],
    stroke_width: f32,
    importing: bool,
    marquee: Option<[f32; 4]>,
    handle_drag: Option<HandleDrag>,
}
impl WhiteboardView {
    pub fn load(dark: bool, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([
            KeyBinding::new("cmd-z", BoardUndo, Some("Whiteboard")),
            KeyBinding::new("cmd-shift-z", BoardRedo, Some("Whiteboard")),
            KeyBinding::new("backspace", BoardDelete, Some("Whiteboard")),
            KeyBinding::new("cmd-s", BoardSave, Some("Whiteboard")),
        ]);
        let path = if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
            None
        } else {
            std::env::var_os("HOME").map(|h| {
                PathBuf::from(h).join("Library/Application Support/Polymath/gpui-whiteboards.json")
            })
        };
        let legacy = path.as_ref().map(|p| p.with_file_name("whiteboards.json"));
        let note_input = cx.new(|cx| {
            let mut input = TextInput::new("", dark, cx);
            input.set_multiline(true, cx);
            input.set_placeholder("Write a note…", cx);
            input
        });
        let note_subscriptions = vec![
            cx.subscribe(&note_input, |v, _, _: &Changed, cx| {
                if v.note_target.is_some() {
                    v.note_dirty = true;
                    cx.notify();
                }
            }),
            cx.subscribe(&note_input, |v, _, _: &Blurred, cx| {
                v.commit_note(cx);
            }),
        ];
        let text = cx.new(|cx| TextInput::new("", dark, cx));
        let custom_color = cx.new(|cx| color_picker::ColorPicker::new([33, 39, 47], dark, cx));
        let control_subscriptions = vec![
            cx.subscribe(&text, |v, _, _: &Changed, cx| v.rename_changed(cx)),
            cx.subscribe(&text, |v, _, _: &Submitted, cx| {
                if v.renaming {
                    v.rename_board(cx);
                    v.rename_restore_focus = true;
                }
            }),
            cx.subscribe(
                &custom_color,
                |v, _, event: &color_picker::ColorChanged, cx| {
                    v.color = event.0;
                    cx.notify();
                },
            ),
        ];
        let mut view = Self {
            data: BoardFile::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            dark,
            tool: Tool::Ink(InkStyle::Pen),
            selected: Vec::new(),
            draft: Vec::new(),
            drag_start: None,
            drag_objects: Vec::new(),
            drag_changed: false,
            pan: vec2(-640.0, -360.0),
            zoom: 1.0,
            bounds: Rc::new(Cell::new(Bounds::default())),
            image: None,
            rendering: false,
            render_again: false,
            revision: 0,
            saved: 0,
            saving: false,
            save_again: false,
            path: path.clone(),
            loading: true,
            blocked: false,
            status: String::new(),
            text,
            note_input,
            inspector: inspector::InspectorState::new(dark, cx),
            note_target: None,
            note_dirty: false,
            _note_subscriptions: note_subscriptions,
            focus: cx.focus_handle(),
            last_canvas_focus: false,
            show_shapes: false,
            show_pens: false,
            library_open: true,
            sidebar_open: true,
            renaming: false,
            rename_target: None,
            rename_edited: false,
            rename_restore_focus: false,
            has_saved_boards: false,
            show_board_actions: false,
            delete_pending: false,
            custom_color,
            show_custom_color: false,
            shape_filled: false,
            slider_drag: None,
            _control_subscriptions: control_subscriptions,
            show_export: false,
            color: [33, 39, 47],
            stroke_width: 3.0,
            importing: false,
            marquee: None,
            handle_drag: None,
        };
        let task = cx.background_executor().spawn(async move {
            let selected = path
                .filter(|p| p.exists())
                .or_else(|| legacy.filter(|p| p.exists()));
            selected.map(|p| BoardFile::read(&p)).transpose()
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.loading = false;
                match result {
                    Ok(Some(data)) => {
                        v.data = data;
                        v.has_saved_boards = true;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        v.blocked = true;
                        v.status = e;
                    }
                }
                v.refresh(cx);
                cx.notify();
            });
        })
        .detach();
        view.refresh(cx);
        view
    }
    pub fn dirty(&self) -> bool {
        self.revision != self.saved
            || !self.draft.is_empty()
            || self.note_dirty
            || self.inspector.dirty()
    }
    /// Read-only state for the authenticated, explicitly enabled local bridge.
    pub fn inspect(&self) -> serde_json::Value {
        serde_json::json!({
            "workspace":"whiteboard", "board":self.data.active,
            "objects":self.data.board().map(|b|b.objects.iter().map(|o|o.id).collect::<Vec<_>>()).unwrap_or_default(),
            "objectCount":self.data.board().map(|b|b.objects.len()).unwrap_or(0),
            "selected":self.selected, "undoDepth":self.undo.len(), "redoDepth":self.redo.len(),
            "undoObjectCounts":self.undo.iter().map(|d|d.board().map(|b|b.objects.len()).unwrap_or(0)).collect::<Vec<_>>(),
            "revision":self.revision, "savedRevision":self.saved, "dirty":self.dirty(),
            "canvasFocused":self.last_canvas_focus, "draftPoints":self.draft.len(),
            "dragging":self.drag_start.is_some(), "noteDraft":self.note_dirty,
            "propertyDraft":self.inspector.dirty(), "libraryOpen":self.library_open,
            "notice":self.status
        })
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        self.text.update(cx, |v, cx| v.set_dark(dark, cx));
        self.note_input.update(cx, |v, cx| v.set_dark(dark, cx));
        self.inspector.set_dark(dark, cx);
        self.custom_color.update(cx, |v, cx| v.set_dark(dark, cx));
        self.refresh(cx);
        cx.notify();
    }
    fn remember(&mut self) {
        self.undo.push(self.data.clone());
        if self.undo.len() > 16 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    fn edited(&mut self, cx: &mut Context<Self>) {
        self.revision = self.revision.saturating_add(1);
        self.refresh(cx);
        self.save(cx);
        cx.notify();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.blocked || self.loading {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        if self.saving {
            self.save_again = true;
            return;
        }
        self.saving = true;
        let data = self.data.clone();
        let revision = self.revision;
        let task = cx
            .background_executor()
            .spawn(async move { data.save(&path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.saving = false;
                match result {
                    Ok(()) => v.saved = revision,
                    Err(e) => v.status = e,
                };
                if std::mem::take(&mut v.save_again) {
                    v.save(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn viewport(&self) -> [f32; 4] {
        let bounds = self.bounds.get();
        [
            self.pan.x,
            self.pan.y,
            (f32::from(bounds.size.width) / self.zoom).max(1.0),
            (f32::from(bounds.size.height) / self.zoom).max(1.0),
        ]
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.rendering {
            self.render_again = true;
            return;
        }
        let Some(mut board) = self.data.board().cloned() else {
            return;
        };
        if !self.draft.is_empty() {
            if let Some(object) = self.draft_object() {
                board.objects.push(object);
            }
        }
        let mut svg = model::svg(&board, self.viewport(), &self.selected);
        let [vx, vy, vw, vh] = self.viewport();
        let bg = "#FFFFFF"; // Original board stays white in both chrome themes.
        let dot = "#E6E6E6";
        svg = svg.replacen("fill=\"white\"/>", &format!("fill=\"{bg}\"/><defs><pattern id=\"board-dots\" width=\"24\" height=\"24\" patternUnits=\"userSpaceOnUse\"><circle cx=\"0\" cy=\"0\" r=\"0.7\" fill=\"{dot}\"/></pattern></defs><rect x=\"{vx}\" y=\"{vy}\" width=\"{vw}\" height=\"{vh}\" fill=\"url(#board-dots)\"/>"), 1);
        let mut overlay = String::new();
        for object in board
            .objects
            .iter()
            .filter(|o| self.selected.contains(&o.id))
        {
            for point in self.handle_points(object) {
                overlay.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"white\" stroke=\"#86552E\" stroke-width=\"{}\"/>",point.x,point.y,4.0/self.zoom,1.0/self.zoom));
            }
        }
        if let Some([x, y, right, bottom]) = self.marquee {
            overlay.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" fill=\"#86552E\" fill-opacity=\"0.1\" stroke=\"#86552E\" stroke-width=\"{}\"/>",right-x,bottom-y,1.0/self.zoom));
        }
        svg = svg.replace("</svg>", &format!("{overlay}</svg>"));
        self.rendering = true;
        let task = cx
            .background_executor()
            .spawn(async move { rasterize(&svg, 2400.0, 1800.0) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.rendering = false;
                if !v.render_again {
                    match result {
                        Ok(mut pixels) => {
                            for p in pixels.pixels_mut() {
                                p.0.swap(0, 2);
                            }
                            v.image =
                                Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])));
                        }
                        Err(e) => v.status = e,
                    }
                }
                if std::mem::take(&mut v.render_again) {
                    v.refresh(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn world(&self, p: Point<Pixels>) -> model::Vec2 {
        let b = self.bounds.get();
        vec2(
            f32::from(p.x - b.origin.x) / self.zoom + self.pan.x,
            f32::from(p.y - b.origin.y) / self.zoom + self.pan.y,
        )
    }
    fn down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        if self.loading || self.blocked {
            return;
        }
        if !self.commit_note(cx) {
            return;
        }
        let focus_note = self.tool == Tool::Note;
        let p = self.world(event.position);
        self.drag_start = Some(p);
        self.drag_changed = false;
        if matches!(self.tool, Tool::Select | Tool::Hand) {
            if let Some(drag) = self.hit_handle(p) {
                self.handle_drag = Some(drag);
                return;
            }
        }
        match self.tool {
            Tool::Select | Tool::Hand => {
                let hit = self
                    .data
                    .board()
                    .and_then(|b| b.objects.iter().rev().find(|o| o.hit(p)))
                    .map(|o| o.id);
                if let Some(id) = hit {
                    if event.modifiers.shift {
                        if self.selected.contains(&id) {
                            self.selected.retain(|x| *x != id);
                        } else {
                            self.selected.push(id);
                        }
                    } else if !self.selected.contains(&id) {
                        self.selected = vec![id];
                    }
                    self.drag_objects = self
                        .data
                        .board()
                        .map(|b| {
                            b.objects
                                .iter()
                                .filter(|o| self.selected.contains(&o.id))
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();
                } else {
                    if !event.modifiers.shift {
                        self.selected.clear();
                    }
                    self.drag_objects.clear();
                    self.marquee = (self.tool == Tool::Select).then_some([p.x, p.y, p.x, p.y]);
                }
            }
            Tool::Eraser => self.erase_at(p),
            Tool::Note => {
                let id = self.data.next_id;
                self.add_object(
                    [p.x, p.y],
                    Kind::Note {
                        text: String::new(),
                        size: [180.0, 110.0],
                    },
                    cx,
                );
                if self.data.next_id != id {
                    self.selected = vec![id];
                }
                self.tool = Tool::Select;
                self.sidebar_open = true;
            }
            _ => self.draft = vec![[p.x, p.y]],
        }
        self.sync_note(cx);
        if focus_note {
            window.focus(&self.note_input.focus_handle(cx));
        }
        self.refresh(cx);
        cx.notify();
    }
    fn moved(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(start) = self.drag_start else {
            return;
        };
        let p = self.world(event.position);
        if self.handle_drag.is_some() {
            self.move_handle(start, p, cx);
            return;
        }
        match self.tool {
            Tool::Hand if self.drag_objects.is_empty() => {
                self.pan = self.pan - (p - start);
            }
            Tool::Select | Tool::Hand => {
                if self.marquee.is_some() {
                    self.marquee = Some([
                        start.x.min(p.x),
                        start.y.min(p.y),
                        start.x.max(p.x),
                        start.y.max(p.y),
                    ]);
                    self.refresh(cx);
                    cx.notify();
                    return;
                }
                if (p - start).length() < 0.5 && !self.drag_changed {
                    return;
                }
                if !self.drag_changed && !self.drag_objects.is_empty() {
                    self.remember();
                    self.drag_changed = true;
                }
                if let Some(board) = self.data.board_mut() {
                    for object in &mut board.objects {
                        if let Some(initial) = self.drag_objects.iter().find(|i| i.id == object.id)
                        {
                            object.position = [
                                initial.position[0] + p.x - start.x,
                                initial.position[1] + p.y - start.y,
                            ];
                        }
                    }
                }
            }
            Tool::Ink(_) => {
                if self.draft.len() < MAX_POINTS {
                    self.draft.push([p.x, p.y]);
                }
            }
            Tool::Shape(shape) => {
                let p = if event.modifiers.shift {
                    if matches!(shape, ShapeKind::Line | ShapeKind::ArrowLine) {
                        let q = model::constrained_line([start.x, start.y], [p.x, p.y]);
                        vec2(q[0], q[1])
                    } else {
                        let q = model::constrained_square([start.x, start.y], [p.x, p.y]);
                        vec2(q[0], q[1])
                    }
                } else {
                    p
                };
                if self.draft.len() == 1 {
                    self.draft.push([p.x, p.y]);
                } else if let Some(last) = self.draft.last_mut() {
                    *last = [p.x, p.y];
                }
            }
            Tool::Eraser => self.erase_at(p),
            _ => {}
        }
        self.refresh(cx);
        cx.notify();
    }
    fn up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.drag_start.take().is_none() {
            return;
        }
        if let Some(r) = self.marquee.take() {
            if let Some(board) = self.data.board() {
                for object in &board.objects {
                    let b = object.world_bounds();
                    if b[0] <= r[2]
                        && b[2] >= r[0]
                        && b[1] <= r[3]
                        && b[3] >= r[1]
                        && !self.selected.contains(&object.id)
                    {
                        self.selected.push(object.id);
                    }
                }
            }
        }
        self.handle_drag = None;
        if let Some(object) = self.draft_object() {
            self.add_object(object.position, object.kind, cx);
        }
        self.draft.clear();
        self.drag_objects.clear();
        if self.drag_changed {
            self.drag_changed = false;
            self.edited(cx);
        }
        self.sync_note(cx);
        self.refresh(cx);
        cx.notify();
    }
    fn draft_object(&self) -> Option<Object> {
        let start = *self.draft.first()?;
        let end = *self.draft.last()?;
        let (position, kind) = match self.tool {
            Tool::Ink(style) => {
                let (width, opacity) = style.stroke(self.stroke_width);
                (
                    start,
                    Kind::Ink {
                        points: self
                            .draft
                            .iter()
                            .map(|p| [p[0] - start[0], p[1] - start[1]])
                            .collect(),
                        color: self.color,
                        width,
                        opacity,
                        style,
                    },
                )
            }
            Tool::Shape(shape) => {
                let (position, size) = if shape.is_open() {
                    (start, [end[0] - start[0], end[1] - start[1]])
                } else {
                    (
                        [start[0].min(end[0]), start[1].min(end[1])],
                        [(end[0] - start[0]).abs(), (end[1] - start[1]).abs()],
                    )
                };
                (
                    position,
                    Kind::Shape {
                        shape,
                        size,
                        color: self.color,
                        width: self.stroke_width,
                        filled: self.shape_filled,
                    },
                )
            }
            _ => return None,
        };
        Some(Object {
            id: 0,
            position,
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind,
        })
    }
    fn add_object(&mut self, position: [f32; 2], kind: Kind, cx: &mut Context<Self>) {
        if self
            .data
            .board()
            .is_none_or(|b| b.objects.len() >= MAX_OBJECTS)
        {
            self.status = "This board has reached its object limit".into();
            return;
        }
        let id = self.data.next_id;
        let Some(next) = id.checked_add(1) else {
            return;
        };
        self.remember();
        self.data.next_id = next;
        if let Some(board) = self.data.board_mut() {
            board.objects.push(Object {
                id,
                position,
                rotation: 0.0,
                flip_x: false,
                flip_y: false,
                kind,
            });
        }
        self.edited(cx);
    }
    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        let next = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(next) = next {
            let old = std::mem::replace(&mut self.data, next);
            if redo {
                self.undo.push(old)
            } else {
                self.redo.push(old)
            }
            self.selected.clear();
            self.sync_note(cx);
            self.edited(cx);
        }
    }
    fn delete(&mut self, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        if self.selected.is_empty() {
            return;
        }
        self.remember();
        if let Some(b) = self.data.board_mut() {
            b.objects.retain(|o| !self.selected.contains(&o.id));
        }
        self.selected.clear();
        self.sync_note(cx);
        self.edited(cx);
    }
    fn rotate_selection(&mut self, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            return;
        }
        self.remember();
        if let Some(b) = self.data.board_mut() {
            for o in &mut b.objects {
                if self.selected.contains(&o.id) {
                    o.rotation += std::f32::consts::FRAC_PI_4;
                }
            }
        }
        self.edited(cx);
    }
    fn resize_selection(&mut self, factor: f32, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            return;
        }
        self.remember();
        if let Some(board) = self.data.board_mut() {
            for o in &mut board.objects {
                if !self.selected.contains(&o.id) {
                    continue;
                }
                match &mut o.kind {
                    Kind::Ink { points, width, .. } => {
                        for p in points {
                            p[0] *= factor;
                            p[1] *= factor;
                        }
                        *width *= factor;
                    }
                    Kind::Shape { size, .. }
                    | Kind::Note { size, .. }
                    | Kind::Image { size, .. } => {
                        size[0] = (size[0] * factor).clamp(-5000.0, 5000.0);
                        size[1] = (size[1] * factor).clamp(-5000.0, 5000.0);
                    }
                }
            }
        }
        self.edited(cx);
    }
    fn flip_selection(&mut self, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            return;
        }
        self.remember();
        if let Some(b) = self.data.board_mut() {
            for o in &mut b.objects {
                if self.selected.contains(&o.id) {
                    o.flip_x = !o.flip_x;
                }
            }
        }
        self.edited(cx);
    }
    fn export(&mut self, png: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        let Some(board) = self.data.board().cloned() else {
            return;
        };
        let picker = cx.prompt_for_new_path(
            std::path::Path::new("."),
            Some(if png {
                "Whiteboard.png"
            } else {
                "Whiteboard.svg"
            }),
        );
        let window = window.window_handle();
        let focus = self.focus.clone();
        cx.spawn(async move |this, cx| {
            let selected = picker.await;
            // AppKit owns keyboard focus while the native save sheet is open.
            // Restore the canvas only after the sheet has completed.
            let _ = window.update(cx, |_, window, _| {
                window.activate_window();
                window.focus(&focus);
            });
            let Ok(Ok(Some(path))) = selected else {
                return;
            };
            let task = cx.background_executor().spawn(async move {
                let mut b = [-640.0_f32, -360.0_f32, 640.0_f32, 360.0_f32];
                for o in &board.objects {
                    let r = o.world_bounds();
                    b = [
                        b[0].min(r[0] - 40.0),
                        b[1].min(r[1] - 40.0),
                        b[2].max(r[2] + 40.0),
                        b[3].max(r[3] + 40.0),
                    ];
                }
                let svg = model::svg(&board, [b[0], b[1], b[2] - b[0], b[3] - b[1]], &[]);
                let bytes = if png {
                    let image = rasterize(&svg, 4096.0, 4096.0)?;
                    let mut cursor = std::io::Cursor::new(Vec::new());
                    image
                        .write_to(&mut cursor, image::ImageFormat::Png)
                        .map_err(|e| e.to_string())?;
                    cursor.into_inner()
                } else {
                    svg.into_bytes()
                };
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .map_err(|e| e.to_string())?;
                use std::io::Write;
                file.write_all(&bytes)
                    .and_then(|_| file.sync_all())
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(path)
            });
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.status = match result {
                    Ok(p) => format!("Exported {}", p.display()),
                    Err(e) => e,
                };
                cx.notify();
            });
        })
        .detach();
    }
}
fn rasterize(svg: &str, max_w: f32, max_h: f32) -> Result<image::RgbaImage, String> {
    static FONTS: std::sync::OnceLock<Arc<resvg::usvg::fontdb::Database>> =
        std::sync::OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_system_fonts();
        Arc::new(db)
    });
    let mut options = resvg::usvg::Options::default();
    options.fontdb = fonts.clone();
    let tree = resvg::usvg::Tree::from_str(svg, &options).map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = (max_w / size.width()).min(max_h / size.height()).min(1.0);
    let (w, h) = (
        (size.width() * scale).ceil().max(1.0) as u32,
        (size.height() * scale).ceil().max(1.0) as u32,
    );
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).ok_or("Canvas allocation failed")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut bytes = pixmap.data().to_vec();
    for p in bytes.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    image::RgbaImage::from_raw(w, h, bytes).ok_or_else(|| "Canvas dimensions invalid".into())
}
impl Render for WhiteboardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_board(window, cx)
    }
}
