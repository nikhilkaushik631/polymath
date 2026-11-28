//! Renderer-independent page placement from Writer's original print canvas.
//! GPUI retains a bounded raster cache and paints only visible page elements.
use super::{EditorView, Engine};
use crate::theme::Palette;
use gpui::{prelude::*, *};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::Arc,
};

const PX_PER_PT: f32 = 1.25 * 96.0 / 72.0;
const GAP: f32 = 25.0;

#[derive(Clone)]
struct RulerDrag {
    key: &'static str,
    horizontal: bool,
    scale: f32,
    body: [f32; 4],
    page: [f32; 2],
    indent: f32,
    rtl: bool,
    first: bool,
}

#[derive(Clone, Debug)]
struct Geometry {
    pages: Vec<[f32; 4]>,
    width: f32,
    height: f32,
    scale: f32,
}

fn geometry(
    sizes: &[(f32, f32)],
    view: &wordcraft_engine::ViewState,
    width: f32,
    height: f32,
) -> Geometry {
    let width = width.max(1.0);
    let height = height.max(1.0);
    let max_w = sizes.iter().map(|p| p.0).fold(72.0_f32, f32::max);
    let max_h = sizes.iter().map(|p| p.1).fold(72.0_f32, f32::max);
    let print = view.mode == wordcraft_engine::layout::ViewMode::Print;
    let mut scale = view.zoom.clamp(0.1, 5.0) * PX_PER_PT;
    if print {
        scale = match view.fit.as_str() {
            "pageWidth" => ((width - 2.0 * GAP - 20.0) / max_w).clamp(0.1, 6.0),
            "onePage" => ((height - 2.0 * GAP) / max_h)
                .min((width - 2.0 * GAP) / max_w)
                .clamp(0.05, 6.0),
            "multiplePages" => ((height - 2.0 * GAP) / max_h)
                .min((width - 3.0 * GAP) / (2.0 * max_w))
                .clamp(0.05, 6.0),
            _ => scale,
        };
        if view.read_mode {
            scale = ((height - 2.0 * GAP) / max_h)
                .min((width - 3.0 * GAP) / (2.0 * max_w))
                .clamp(0.05, 6.0);
        }
    }
    if !scale.is_finite() {
        scale = PX_PER_PT;
    }
    let columns = if view.read_mode {
        2
    } else if !print || matches!(view.fit.as_str(), "onePage" | "pageWidth") {
        1
    } else {
        (((width - GAP) / (max_w * scale + GAP)).floor().max(1.0) as usize)
            .max(if view.multi_page { 2 } else { 1 })
            .min(sizes.len().max(1))
    };
    let row_width = columns as f32 * max_w * scale + (columns - 1) as f32 * GAP;
    let content_width = (row_width + 2.0 * GAP).max(width);
    let mut pages = Vec::with_capacity(sizes.len());
    let mut top = GAP;
    for row in sizes.chunks(columns) {
        let mut left = (content_width - row_width) / 2.0;
        let mut row_height = 0.0_f32;
        for &(w, h) in row {
            pages.push([
                left + (max_w - w).max(0.0) * scale / 2.0,
                top,
                w * scale,
                h * scale,
            ]);
            row_height = row_height.max(h * scale);
            left += max_w * scale + GAP;
        }
        top += row_height + GAP;
    }
    Geometry {
        pages,
        width: content_width,
        height: top.max(height),
        scale,
    }
}

pub(super) struct PageState {
    scroll: ScrollHandle,
    viewport: Bounds<Pixels>,
    images: BTreeMap<usize, Arc<RenderImage>>,
    pending: BTreeSet<usize>,
    generation: u64,
    follow_caret: bool,
    ruler_drag: Option<RulerDrag>,
    ruler_tab_bounds: Rc<RefCell<BTreeMap<usize, Bounds<Pixels>>>>,
    pub(super) last_tab_click: Option<(usize, usize)>,
}
impl Default for PageState {
    fn default() -> Self {
        Self {
            scroll: ScrollHandle::new(),
            viewport: Bounds::default(),
            images: BTreeMap::new(),
            pending: BTreeSet::new(),
            generation: 0,
            follow_caret: true,
            ruler_drag: None,
            ruler_tab_bounds: Rc::new(RefCell::new(BTreeMap::new())),
            last_tab_click: None,
        }
    }
}
impl PageState {
    pub(super) fn tab_inspection(&self) -> serde_json::Value {
        serde_json::json!({"lastClick":self.last_tab_click,"bounds":self.ruler_tab_bounds.borrow().iter().map(|(index,b)|serde_json::json!({"index":index,"x":f32::from(b.left()),"y":f32::from(b.top()),"width":f32::from(b.size.width),"height":f32::from(b.size.height)})).collect::<Vec<_>>()})
    }
    pub(super) fn reset(&mut self, page: usize, image: Arc<RenderImage>) {
        self.ruler_tab_bounds.borrow_mut().clear();
        self.generation = self.generation.wrapping_add(1);
        self.pending.clear();
        self.images.clear();
        self.images.insert(page, image);
        self.follow_caret = true;
    }
}

impl EditorView {
    fn move_writer_ruler(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = self.writer_pages.ruler_drag.clone() else {
            return;
        };
        let bounds = self.writer_bounds.get();
        let at = if drag.horizontal {
            f32::from(position.x - bounds.left())
        } else {
            f32::from(position.y - bounds.top())
        } / drag.scale;
        let [left, top, width, height] = drag.body;
        let (command, value) = match drag.key {
            "left" => (
                "layout.margins",
                at.clamp(0.0, (left + width - 72.0).max(0.0)),
            ),
            "right" => (
                "layout.margins",
                (drag.page[0] - at).clamp(0.0, (drag.page[0] - left - 72.0).max(0.0)),
            ),
            "top" => (
                "layout.margins",
                at.clamp(0.0, (top + height - 72.0).max(0.0)),
            ),
            "bottom" => (
                "layout.margins",
                (drag.page[1] - at).clamp(0.0, (drag.page[1] - top - 72.0).max(0.0)),
            ),
            key => {
                let from_start = if drag.rtl {
                    left + width - at
                } else {
                    at - left
                };
                (
                    "para.indents",
                    match key {
                        "indentLeft" => from_start.clamp(-left, width - 18.0),
                        "firstLine" => from_start - drag.indent,
                        _ => width - from_start,
                    },
                )
            }
        };
        if !drag.first {
            if let Engine::Writer(editor) = &mut self.engine {
                editor.session.join_next_undo();
            }
        }
        if let Some(state) = &mut self.writer_pages.ruler_drag {
            state.first = false;
        }
        let key = match drag.key {
            "indentLeft" => "left",
            "indentRight" => "right",
            key => key,
        };
        self.command(
            command,
            serde_json::json!({key:(value/4.5).round()*4.5}),
            cx,
        );
    }
    fn writer_ruler(
        &self,
        horizontal: bool,
        geometry: &Geometry,
        offset: Point<Pixels>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let base = div()
            .relative()
            .overflow_hidden()
            .flex_shrink_0()
            .bg(p.canvas)
            .when(horizontal, |v| v.h(px(25.0)).flex_1().min_w_0())
            .when(!horizontal, |v| v.w(px(25.0)).h_full())
            .on_mouse_move(cx.listener(|v, event: &MouseMoveEvent, _, cx| {
                v.move_writer_ruler(event.position, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, cx| {
                    v.writer_pages.ruler_drag = None;
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, _, _, cx| {
                    v.writer_pages.ruler_drag = None;
                    cx.notify();
                }),
            );
        let Some(layout) = &self.writer_layout else {
            return base;
        };
        let Some(page) = layout.pages.get(self.page) else {
            return base;
        };
        let Some(rect) = geometry.pages.get(self.page) else {
            return base;
        };
        let Engine::Writer(editor) = &self.engine else {
            return base;
        };
        let para = editor
            .session
            .doc
            .para_at(&editor.session.sel.focus)
            .map(|p| editor.session.doc.styles.resolve_para(&p.props));
        let scale = geometry.scale;
        let start = if horizontal {
            rect[0] + f32::from(offset.x)
        } else {
            rect[1] + f32::from(offset.y)
        };
        let extent = if horizontal { page.w } else { page.h };
        let origin = if horizontal { page.body.x } else { page.body.y };
        let body_end = origin + if horizontal { page.body.w } else { page.body.h };
        let margin = p.hover;
        let face = p.surface;
        let ink = p.muted;
        let mut root = base.child(
            canvas(
                |_, _, _| (),
                move |b, (), window, cx| {
                    let bar = if horizontal {
                        Bounds::new(
                            point(b.left() + px(start), b.top() + px(4.0)),
                            size(px(extent * scale), px(18.0)),
                        )
                    } else {
                        Bounds::new(
                            point(b.left() + px(4.0), b.top() + px(start)),
                            size(px(18.0), px(extent * scale)),
                        )
                    };
                    window.paint_quad(fill(bar, margin));
                    let text_area = if horizontal {
                        Bounds::new(
                            point(b.left() + px(start + origin * scale), bar.top()),
                            size(px((body_end - origin) * scale), bar.size.height),
                        )
                    } else {
                        Bounds::new(
                            point(bar.left(), b.top() + px(start + origin * scale)),
                            size(bar.size.width, px((body_end - origin) * scale)),
                        )
                    };
                    window.paint_quad(fill(text_area, face));
                    let first = -(origin / 9.0).ceil() as i32;
                    for tick in first..2000 {
                        let at = origin + tick as f32 * 9.0;
                        if at > extent {
                            break;
                        }
                        if at < 0.0 {
                            continue;
                        }
                        let coordinate = start + at * scale;
                        let visible = if horizontal {
                            f32::from(b.size.width)
                        } else {
                            f32::from(b.size.height)
                        };
                        if coordinate < -12.0 || coordinate > visible + 12.0 {
                            continue;
                        }
                        if tick % 8 == 0 && tick != 0 {
                            let text = (tick / 8).abs().to_string();
                            let run = TextRun {
                                len: text.len(),
                                font: font("Inter"),
                                color: ink,
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            };
                            let line = window.text_system().shape_line(
                                text.into(),
                                px(11.0),
                                &[run],
                                None,
                            );
                            let at = if horizontal {
                                point(
                                    b.left() + px(coordinate) - line.width / 2.0,
                                    b.top() + px(5.0),
                                )
                            } else {
                                point(
                                    b.left() + px(12.5) - line.width / 2.0,
                                    b.top() + px(coordinate - 7.0),
                                )
                            };
                            let _ = line.paint(at, px(15.0), window, cx);
                        } else if tick % 8 != 0 && (scale * 9.0 > 4.0 || tick % 2 == 0) {
                            let len = if tick % 4 == 0 {
                                6.0
                            } else if tick % 2 == 0 {
                                4.0
                            } else {
                                2.0
                            };
                            let mark = if horizontal {
                                Bounds::new(
                                    point(
                                        b.left() + px(coordinate),
                                        b.top() + px(12.5 - len / 2.0),
                                    ),
                                    size(px(1.0), px(len)),
                                )
                            } else {
                                Bounds::new(
                                    point(
                                        b.left() + px(12.5 - len / 2.0),
                                        b.top() + px(coordinate),
                                    ),
                                    size(px(len), px(1.0)),
                                )
                            };
                            window.paint_quad(fill(mark, ink));
                        }
                    }
                },
            )
            .size_full(),
        );
        let mut handles = if horizontal {
            vec![("left", origin, false), ("right", body_end, false)]
        } else {
            vec![("top", origin, false), ("bottom", body_end, false)]
        };
        if horizontal {
            if let Some(para) = &para {
                let from_start = |distance: f32| {
                    if para.bidi {
                        page.body.x + page.body.w - distance
                    } else {
                        page.body.x + distance
                    }
                };
                for (index, tab) in para.tabs.iter().enumerate() {
                    let at = start + from_start(tab.pos) * scale;
                    let marker_bounds = self.writer_pages.ruler_tab_bounds.clone();
                    root = root.child(
                        div()
                            .id(("writer-ruler-tab", index))
                            .absolute()
                            .left(px(at - 4.0))
                            .bottom(px(0.0))
                            .w(px(9.0))
                            .h(px(13.0))
                            .text_size(px(12.0))
                            .line_height(px(13.0))
                            .text_color(p.ink)
                            .cursor(CursorStyle::PointingHand)
                            .child(if para.bidi { "┘" } else { "└" })
                            .child(
                                canvas(
                                    move |b, _, _| {
                                        marker_bounds.borrow_mut().insert(index, b);
                                    },
                                    |_, (), _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |v, event: &MouseDownEvent, _, cx| {
                                    v.writer_pages.last_tab_click =
                                        Some((index, event.click_count));
                                    if event.click_count == 2 {
                                        v.writer_open_tabs(cx);
                                    }
                                    cx.stop_propagation();
                                }),
                            ),
                    );
                }
                handles.extend([
                    ("indentLeft", from_start(para.indent_left), true),
                    (
                        "firstLine",
                        from_start(para.indent_left + para.indent_first),
                        true,
                    ),
                    (
                        "indentRight",
                        from_start(page.body.w - para.indent_right),
                        true,
                    ),
                ]);
            }
        }
        for (key, at, indent) in handles {
            let drag = RulerDrag {
                key,
                horizontal,
                scale,
                body: [page.body.x, page.body.y, page.body.w, page.body.h],
                page: [page.w, page.h],
                indent: para.as_ref().map(|p| p.indent_left).unwrap_or(0.0),
                rtl: para.as_ref().is_some_and(|p| p.bidi),
                first: true,
            };
            root = root.child(
                div()
                    .id(SharedString::from(format!("writer-ruler-{key}")))
                    .absolute()
                    .when(horizontal, |v| {
                        v.left(px(start + at * scale - 5.0))
                            .top(px(if key == "firstLine" {
                                0.0
                            } else if indent {
                                13.0
                            } else {
                                0.0
                            }))
                            .w(px(10.0))
                            .h(px(if indent { 12.0 } else { 25.0 }))
                    })
                    .when(!horizontal, |v| {
                        v.top(px(start + at * scale - 5.0))
                            .left(px(0.0))
                            .w(px(25.0))
                            .h(px(10.0))
                    })
                    .cursor(if horizontal {
                        CursorStyle::ResizeLeftRight
                    } else {
                        CursorStyle::ResizeUpDown
                    })
                    .text_size(px(11.0))
                    .text_color(p.ink)
                    .when(indent, |v| {
                        v.child(if key == "firstLine" { "▼" } else { "▲" })
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |v, _, window, cx| {
                            v.writer_pages.ruler_drag = Some(drag.clone());
                            window.focus(&v.writer_focus);
                            cx.stop_propagation();
                        }),
                    ),
            );
        }
        root
    }
    fn request_writer_pages(
        &mut self,
        visible: &[usize],
        display_scale: f32,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(layout) = &self.writer_layout else {
            return;
        };
        self.writer_pages
            .images
            .retain(|page, _| visible.contains(page) || *page == self.page);
        for &index in visible {
            if self.writer_pages.images.contains_key(&index)
                || self.writer_pages.pending.contains(&index)
                || self.writer_pages.pending.len() >= 4
            {
                continue;
            }
            let Some(page) = layout.pages.get(index).cloned() else {
                continue;
            };
            let doc = editor.session.doc.clone();
            let options = super::writer_display::options(
                &doc,
                layout,
                &editor.session.sel.focus,
                editor.session.page_hint,
                &editor.session.view,
            );
            let generation = self.writer_pages.generation;
            self.writer_pages.pending.insert(index);
            let task = cx.background_executor().spawn(async move {
                let scale = (1800.0 / page.w.max(page.h))
                    .min(display_scale * 2.0)
                    .clamp(0.05, 1.5);

                let png =
                    wordcraft_engine::render::render_page(&doc, &page, scale, &options).to_png();
                let mut rgba = image::load_from_memory(&png)
                    .map_err(|e| e.to_string())?
                    .into_rgba8();
                for pixel in rgba.pixels_mut() {
                    pixel.0.swap(0, 2);
                }
                Ok::<_, String>(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
            });
            cx.spawn(async move |this, cx| {
                let result = task.await;
                let _ = this.update(cx, |v, cx| {
                    if v.writer_pages.generation != generation {
                        return;
                    }
                    v.writer_pages.pending.remove(&index);
                    match result {
                        Ok(image) => {
                            v.writer_pages.images.insert(index, image);
                        }
                        Err(error) => v.status = error,
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }
    pub(super) fn writer_page_workspace(
        &mut self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(layout) = self.writer_layout.clone() else {
            return div().flex_1().min_h_0();
        };
        let Engine::Writer(editor) = &mut self.engine else {
            return div();
        };
        let find_marks = editor
            .session
            .find_highlights()
            .iter()
            .take(5000)
            .cloned()
            .collect::<Vec<_>>();
        let view = editor.session.view.clone();
        let focus_pos = editor.session.sel.focus.clone();
        let anchor = editor.session.sel.anchor.clone();
        let doc = editor.session.doc.clone();
        let ink_settings = if view.read_mode {
            None
        } else {
            view.draw.mode.pen().map(|tool| view.draw.settings(tool))
        };
        let viewport = self.writer_pages.viewport;
        let width = if viewport.size.width > px(1.0) {
            f32::from(viewport.size.width)
        } else {
            f32::from(window.bounds().size.width)
        };
        let height = if viewport.size.height > px(1.0) {
            f32::from(viewport.size.height)
        } else {
            (f32::from(window.bounds().size.height) - 320.0).max(100.0)
        };
        let sizes = layout.pages.iter().map(|p| (p.w, p.h)).collect::<Vec<_>>();
        let geometry = geometry(&sizes, &view, width, height);
        if !view.fit.is_empty() || view.read_mode {
            if let Engine::Writer(editor) = &mut self.engine {
                editor.session.view.zoom = (geometry.scale / PX_PER_PT).clamp(0.1, 5.0);
            }
        }
        let caret = self
            .writer_equation_caret()
            .or_else(|| layout.caret_on(&focus_pos, self.page));
        let scroll = self.writer_pages.scroll.clone();
        let mut offset = scroll.offset();
        if self.writer_pages.follow_caret {
            self.writer_pages.follow_caret = false;
            if let Some(caret) = caret.as_ref() {
                if let Some(rect) = geometry.pages.get(caret.page) {
                    let left = rect[0] + caret.x * geometry.scale;
                    let top = rect[1] + caret.top * geometry.scale;
                    let bottom = top + caret.height * geometry.scale;
                    if top + f32::from(offset.y) < 20.0 {
                        offset.y = px(20.0 - top);
                    }
                    if bottom + f32::from(offset.y) > height - 20.0 {
                        offset.y = px(height - 20.0 - bottom);
                    }
                    if left + f32::from(offset.x) < 20.0 {
                        offset.x = px(20.0 - left);
                    }
                    if left + f32::from(offset.x) > width - 20.0 {
                        offset.x = px(width - 20.0 - left);
                    }
                    offset.x = offset
                        .x
                        .clamp(px(-(geometry.width - width).max(0.0)), px(0.0));
                    offset.y = offset
                        .y
                        .clamp(px(-(geometry.height - height).max(0.0)), px(0.0));
                    scroll.set_offset(offset);
                }
            }
        }
        let visible = geometry
            .pages
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r[0] + r[2] + f32::from(offset.x) >= -GAP
                    && r[0] + f32::from(offset.x) <= width + GAP
                    && r[1] + r[3] + f32::from(offset.y) >= -GAP
                    && r[1] + f32::from(offset.y) <= height + GAP
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        self.request_writer_pages(&visible, geometry.scale, cx);
        let mut content = div()
            .relative()
            .w(px(geometry.width))
            .h(px(geometry.height))
            .flex_shrink_0();
        for index in visible {
            let rect = geometry.pages[index];
            let scale = geometry.scale;
            let image = self.writer_pages.images.get(&index).cloned();
            let object_frame = self.writer_object_frame(index);
            let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
            let click_bounds = bounds.clone();
            let drag_bounds = bounds.clone();
            let paint_bounds = bounds;
            let active_bounds = self.writer_bounds.clone();
            let active = self.page == index;
            let focus = self.writer_focus.clone();
            let caret = caret.as_ref().filter(|c| c.page == index).cloned();
            let composition =
                caret.and_then(|_| self.writer_math_mark.as_ref().map(|mark| mark.text.clone()));
            let selection = if anchor != focus_pos {
                layout
                    .selection_rects(&doc, &anchor, &focus_pos, index)
                    .into_iter()
                    .filter(|(p, _)| *p == index)
                    .map(|(_, r)| r)
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let highlights = find_marks
                .iter()
                .flat_map(|(start, end)| layout.selection_rects(&doc, start, end, index))
                .filter(|(page, _)| *page == index)
                .map(|(_, rect)| rect)
                .collect::<Vec<_>>();
            let ink = if active {
                self.writer_ink.clone()
            } else {
                Vec::new()
            };
            let ink_settings = ink_settings.clone();
            let body = layout.pages[index].body;
            let grid = view.gridlines;
            let find_color = if self.dark {
                rgba(0xc8a80070)
            } else {
                rgba(0xffe03d90)
            };
            content = content.child(
                div()
                    .id(("writer-paper", index))
                    .absolute()
                    .left(px(rect[0]))
                    .top(px(rect[1]))
                    .w(px(rect[2]))
                    .h(px(rect[3]))
                    .bg(if view.dark_mode {
                        rgb(0x202020)
                    } else {
                        rgb(0xffffff)
                    })
                    .border_1()
                    .border_color(p.line)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |v, event: &MouseDownEvent, window, cx| {
                            v.page = index;
                            v.writer_bounds.set(click_bounds.get());
                            if let Engine::Writer(editor) = &mut v.engine {
                                editor.session.page_hint = index;
                            }
                            window.focus(&v.writer_focus);
                            if v.writer_object_down(event.position, event.click_count, cx) { return; }
                            if (event.modifiers.platform || event.modifiers.control) && v.writer_follow_link(event.position, cx) { return; }
                            if event.click_count == 2 && v.writer_header_double_click(event.position, cx) { return; }
                            if !event.modifiers.shift && v.writer_equation_pointer(event.position, cx) { return; }
                            v.writer_drag = true;
                            v.writer_pointer(event.position, event.modifiers.shift, cx);
                            if event.click_count == 2 { v.command("select.word", serde_json::json!({}), cx); }
                            if event.click_count >= 3 { v.command("select.paragraph", serde_json::json!({}), cx); }
                        }),
                    )
                    .on_mouse_move(cx.listener(move |v, event: &MouseMoveEvent, _, cx| {
                        if v.writer_object_move(event.position, event.modifiers.shift, index, drag_bounds.get(), cx) { return; }
                        if v.writer_drag {
                            if matches!(&v.engine, Engine::Writer(e) if e.session.view.read_mode || e.session.view.draw.mode == wordcraft_engine::cmd::draw::DrawMode::Select) {
                                v.page = index;
                                v.writer_bounds.set(drag_bounds.get());
                            }
                            v.writer_pointer(event.position, true, cx);
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|v, _, _, cx| v.writer_pointer_up(cx)),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|v, _, _, cx| v.writer_pointer_up(cx)),
                    )
                    .child(
                        canvas(
                            move |b, _, _| {
                                paint_bounds.set(b);
                                if active {
                                    active_bounds.set(b);
                                }
                            },
                            move |b, (), window, cx| {
                                if let Some(image) = image {
                                    let _ =
                                        window.paint_image(b, Default::default(), image, 0, false);
                                }
                                if grid {
                                    let step = 18.0 * scale;
                                    if step >= 4.0 {
                                        let mut x = body.x * scale;
                                        while x < (body.x + body.w) * scale {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(
                                                        b.left() + px(x),
                                                        b.top() + px(body.y * scale),
                                                    ),
                                                    size(px(0.5), px(body.h * scale)),
                                                ),
                                                rgba(0x88888833),
                                            ));
                                            x += step;
                                        }
                                        let mut y = body.y * scale;
                                        while y < (body.y + body.h) * scale {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(
                                                        b.left() + px(body.x * scale),
                                                        b.top() + px(y),
                                                    ),
                                                    size(px(body.w * scale), px(0.5)),
                                                ),
                                                rgba(0x88888833),
                                            ));
                                            y += step;
                                        }
                                    }
                                }
                                for r in highlights {
                                    window.paint_quad(fill(
                                        Bounds::new(point(b.left() + px(r.x * scale), b.top() + px(r.y * scale)), size(px(r.w * scale), px(r.h * scale))),
                                        find_color,
                                    ));
                                }
                                for r in selection {
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(
                                                b.left() + px(r.x * scale),
                                                b.top() + px(r.y * scale),
                                            ),
                                            size(px(r.w * scale), px(r.h * scale)),
                                        ),
                                        rgba(0x2b6f7a55),
                                    ));
                                }
                                if let Some(settings) = ink_settings {
                                    if let Some(start) = ink.first() {
                                        let mut path = PathBuilder::stroke(px((settings.width
                                            * scale)
                                            .max(1.0)));
                                        path.move_to(point(
                                            b.left() + px(start[0] * scale),
                                            b.top() + px(start[1] * scale),
                                        ));
                                        for q in ink.iter().skip(1) {
                                            path.line_to(point(
                                                b.left() + px(q[0] * scale),
                                                b.top() + px(q[1] * scale),
                                            ));
                                        }
                                        if let Ok(path) = path.build() {
                                            let c = settings.color;
                                            window.paint_path(
                                                path,
                                                rgb(((c.0 as u32) << 16)
                                                    | ((c.1 as u32) << 8)
                                                    | c.2 as u32),
                                            );
                                        }
                                    }
                                }
                                if let (Some(text),Some(caret)) = (composition,caret) {
                                    let line_height=px((caret.height*scale).max(16.0));
                                    let run=TextRun {len:text.len(),font:font("Inter"),color:p.ink,background_color:None,underline:Some(UnderlineStyle{thickness:px(1.0),color:Some(p.ink),wavy:false}),strikethrough:None};
                                    let line=window.text_system().shape_line(text.into(),line_height*0.8,&[run],None);
                                    let origin=point(b.left()+px(caret.x*scale),b.top()+px(caret.top*scale));
                                    window.paint_quad(fill(Bounds::new(origin,size(line.width,line_height)),p.surface));
                                    let _=line.paint(origin,line_height,window,cx);
                                }
                                if focus.is_focused(window) {
                                    if let Some(caret) = caret {
                                        window.paint_quad(fill(
                                            Bounds::new(
                                                point(
                                                    b.left() + px(caret.x * scale),
                                                    b.top() + px(caret.top * scale),
                                                ),
                                                size(px(1.5), px(caret.height * scale)),
                                            ),
                                            if view.dark_mode { white() } else { black() },
                                        ));
                                    }
                                }
                                if let Some(frame) = object_frame { super::writer_objects::paint(frame, b, scale, p, window); }
                                let _ = cx;
                            },
                        )
                        .size_full(),
                    ),
            );
        }
        let entity = cx.entity();
        let measure = entity.downgrade();
        let focus = self.writer_focus.clone();
        let viewport_element = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .bg(if self.dark {
                rgb(0x161616)
            } else {
                rgb(0xededed)
            })
            .child(
                div()
                    .id("writer-page-scroll")
                    .size_full()
                    .overflow_scroll()
                    .track_scroll(&scroll)
                    .on_scroll_wheel(cx.listener(|v, event: &ScrollWheelEvent, _, cx| {
                        if event.modifiers.platform || event.modifiers.control {
                            let delta = f32::from(event.delta.pixel_delta(px(20.0)).y);
                            if let Engine::Writer(editor) = &v.engine {
                                let zoom =
                                    (editor.session.view.zoom * (delta * 0.005).exp() * 100.0)
                                        .clamp(10.0, 500.0);
                                v.command("view.zoom", serde_json::json!({"value":zoom}), cx);
                            }
                            cx.stop_propagation();
                        }
                        cx.notify();
                    }))
                    .child(content),
            )
            .child(
                canvas(
                    move |b, _, cx| {
                        let _ = measure.update(cx, |v, cx| {
                            if v.writer_pages.viewport != b {
                                v.writer_pages.viewport = b;
                                // Layout measurement happens during prepaint. Defer the
                                // invalidation until this frame is committed so the first
                                // visible page uses the measured ruler gutter/viewport,
                                // before a user's first pointer gesture.
                                let entity = cx.weak_entity();
                                cx.defer(move |cx| {
                                    let _ = entity.update(cx, |_, cx| cx.notify());
                                });
                            }
                        });
                    },
                    move |b, (), window, cx| {
                        window.handle_input(&focus, ElementInputHandler::new(b, entity), cx);
                    },
                )
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .size_full(),
            );
        if view.ruler && view.mode == wordcraft_engine::layout::ViewMode::Print && !view.read_mode {
            let horizontal = self.writer_ruler(true, &geometry, offset, p, cx);
            let vertical = self.writer_ruler(false, &geometry, offset, p, cx);
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(
                    div()
                        .flex()
                        .h(px(25.0))
                        .flex_shrink_0()
                        .child(div().w(px(25.0)).bg(p.canvas))
                        .child(horizontal),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .child(vertical)
                        .child(viewport_element),
                )
        } else {
            viewport_element
        }
    }
}

#[cfg(test)]
mod tests {
    use super::geometry;
    #[test]
    fn page_width_and_one_page_fit_use_available_viewport() {
        let mut view = wordcraft_engine::ViewState::default();
        view.fit = "pageWidth".into();
        let g = geometry(&[(612.0, 792.0); 3], &view, 800.0, 500.0);
        assert!((g.pages[0][2] - 730.0).abs() < 0.01);
        assert!(g.pages[1][1] > g.pages[0][1]);
        view.fit = "onePage".into();
        let g = geometry(&[(612.0, 792.0); 3], &view, 800.0, 500.0);
        assert!(g.pages[0][1] + g.pages[0][3] <= 500.0);
    }
    #[test]
    fn multiple_pages_and_read_mode_place_original_two_page_rows() {
        let mut view = wordcraft_engine::ViewState::default();
        view.fit = "multiplePages".into();
        view.multi_page = true;
        let g = geometry(&[(612.0, 792.0); 3], &view, 1000.0, 800.0);
        assert_eq!(g.pages[0][1], g.pages[1][1]);
        assert!(g.pages[2][1] > g.pages[1][1]);
        view.read_mode = true;
        let g = geometry(&[(612.0, 792.0); 3], &view, 1000.0, 800.0);
        assert_eq!(g.pages[0][1], g.pages[1][1]);
    }
}
