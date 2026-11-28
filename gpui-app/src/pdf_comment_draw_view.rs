//! Original Draw quick-tool gestures. Prepared separately from the built canvas slice.
use super::*;
use crate::pdf::{
    comment_drawing,
    comment_preferences::{CommentTool, GROUPS},
};
use gpui::{Bounds, Pixels, Point};
#[path = "pdf_comment_draw_controls.rs"]
mod controls;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DrawPopup {
    Tools,
    Color,
    Opacity,
    Width,
}
#[derive(Default)]
pub(super) struct Drawing {
    pub tool: Option<CommentTool>,
    pub popup: Option<DrawPopup>,
    pub popup_y: f32,
    stage: Rc<std::cell::Cell<Bounds<Pixels>>>,
    slider: Option<(DrawPopup, Bounds<Pixels>)>,
    focus: Option<FocusHandle>,
    pending_focus: bool,
    number: Option<Entity<TextInput>>,
    subscriptions: Vec<gpui::Subscription>,
    page: Option<usize>,
    points: Vec<[f64; 2]>,
    hover: Option<[f64; 2]>,
    dragging: bool,
}
impl Drawing {
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        if self.pending_focus {
            if let Some(focus) = &self.focus {
                window.focus(focus);
            }
            self.pending_focus = false;
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        if let Some(input) = &self.number {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }

    pub(super) fn pending(&self) -> bool {
        !self.points.is_empty()
    }
    pub(super) fn dragging(&self) -> bool {
        self.dragging || self.pending()
    }
    pub(super) fn inspect(&self) -> serde_json::Value {
        let bounds = self.stage.get();
        serde_json::json!({
            "tool": self.tool.map(|tool| tool.command()),
            "popup": self.popup.map(|popup| match popup {DrawPopup::Tools=>"tools",DrawPopup::Color=>"color",DrawPopup::Opacity=>"opacity",DrawPopup::Width=>"width"}),
            "page": self.page,
            "points": self.points.len(),
            "pending": self.pending(),
            "stage": [f32::from(bounds.left()), f32::from(bounds.top()), f32::from(bounds.size.width), f32::from(bounds.size.height)],
        })
    }
    pub(super) fn close_popup(&mut self) {
        self.popup = None;
        self.slider = None;
        self.focus = None;
        self.pending_focus = false;
        self.number = None;
        self.subscriptions.clear();
    }
    pub(super) fn cancel(&mut self) {
        self.page = None;
        self.points.clear();
        self.hover = None;
        self.dragging = false;
    }
    pub(super) fn complete(&mut self, pinned: bool) {
        self.cancel();
        if !pinned {
            self.tool = None;
            self.close_popup();
        }
    }
}
#[derive(Clone)]
pub(in crate::pdf_view) struct DrawPreview {
    tool: CommentTool,
    points: Vec<[f32; 2]>,
    style: pdfcraft_engine::Style,
    user_unit: f32,
}
impl PdfView {
    pub(in crate::pdf_view) fn cancel_drawing_tool(&mut self) {
        self.comments.drawing.cancel();
        self.comments.drawing.close_popup();
        self.comments.drawing.tool = None;
        self.comments.pointer_claimed = false;
    }
    pub(in crate::pdf_view) fn select_draw_tool(
        &mut self,
        tool: CommentTool,
        cx: &mut Context<Self>,
    ) {
        if !self.editable {
            self.notice = Some("This PDF does not allow comment edits.".into());
            cx.notify();
            return;
        }
        if self.busy
            || self.comments.dirty
            || self.comments.editing.is_some()
            || self.comments.properties.is_some()
            || self.comments.summary.is_some()
            || self.form_editor.has_properties()
        {
            self.notice = Some("Apply or cancel the current draft before changing tools.".into());
            cx.notify();
            return;
        }
        if !GROUPS[2].contains(&tool) {
            return;
        }
        self.comments.cancel_gesture();
        self.comments.drawing.cancel();
        self.comments.drawing.tool = Some(tool);
        self.comments.pointer_claimed = false;
        self.comments.drawing.close_popup();
        self.advanced_focus = true;
        self.comments.preferences.group_tool[2] = tool;
        self.hand = false;
        self.ink = false;
        self.forms = false;
        self.selection = None;
        self.selecting = false;
        self.notice = None;
        cx.emit(CommentPreferencesChanged(self.comments.preferences.clone()));
        cx.notify();
    }
    pub(in crate::pdf_view) fn draw_tool(&self) -> Option<CommentTool> {
        self.comments.drawing.tool
    }
    fn drawing_user_point(&self, position: Point<Pixels>, clamp: bool) -> Option<[f64; 2]> {
        let bounds = (*self.canvas_bounds.borrow())?;
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return None;
        }
        let position = if clamp {
            point(
                position.x.max(bounds.left()).min(bounds.right() - px(0.01)),
                position.y.max(bounds.top()).min(bounds.bottom() - px(0.01)),
            )
        } else {
            position
        };
        let at = self.view_point(position)?;
        Some(
            self.info
                .pages
                .get(self.page)?
                .view_to_user(at[0], at[1])
                .map(f64::from),
        )
    }
    fn drawing_screen_distance(&self, a: [f64; 2], b: [f64; 2]) -> f32 {
        let Some(page) = self.info.pages.get(self.page) else {
            return f32::INFINITY;
        };
        let Some(bounds) = *self.canvas_bounds.borrow() else {
            return f32::INFINITY;
        };
        let a = page.user_to_view(a[0] as f32, a[1] as f32);
        let b = page.user_to_view(b[0] as f32, b[1] as f32);
        let width = if self.view_rotation % 180 == 0 {
            page.width
        } else {
            page.height
        };
        (a[0] - b[0]).hypot(a[1] - b[1]) * f32::from(bounds.size.width) / width.max(0.001)
    }
    pub(in crate::pdf_view) fn draw_pointer_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(tool) = self.draw_tool() else {
            return false;
        };
        if self.busy || !self.editable {
            return true;
        }
        let Some(at) = self.drawing_user_point(event.position, false) else {
            return false;
        };
        if self
            .comments
            .drawing
            .page
            .is_some_and(|page| page != self.page)
        {
            self.notice = Some("Finish the drawing on its page, or press Escape to cancel.".into());
            cx.notify();
            return true;
        }
        self.comments.selected = None;
        self.selection = None;
        self.selecting = false;
        self.comments.drawing.page = Some(self.page);
        if tool.clicks_points() {
            let points = &self.comments.drawing.points;
            let closes = points.len() >= 3
                && tool != CommentTool::PolyLine
                && self.drawing_screen_distance(points[0], at) <= f32::from(scaled(6.));
            let repeat = points.last().is_some_and(|last| {
                self.drawing_screen_distance(*last, at) < f32::from(scaled(2.))
            });
            if closes {
                self.finish_drawing(cx);
                return true;
            }
            let points = &mut self.comments.drawing.points;
            if !repeat && points.len() < comment_drawing::MAX_POINTS {
                points.push(at);
            }
            if event.click_count >= 2 {
                self.finish_drawing(cx);
            }
        } else {
            let drawing = &mut self.comments.drawing;
            drawing.points = vec![at];
            drawing.dragging = true;
            drawing.hover = None;
        }
        cx.notify();
        true
    }
    pub(in crate::pdf_view) fn draw_pointer_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(tool) = self.draw_tool() else {
            return false;
        };
        if self.busy || self.comments.drawing.page != Some(self.page) {
            return true;
        }
        let Some(at) = self.drawing_user_point(event.position, true) else {
            return true;
        };
        let drawing = &mut self.comments.drawing;
        if drawing.dragging {
            if matches!(tool, CommentTool::Ink | CommentTool::Eraser) {
                if drawing.points.len() < comment_drawing::MAX_POINTS
                    && drawing
                        .points
                        .last()
                        .is_none_or(|last| (last[0] - at[0]).hypot(last[1] - at[1]) >= 0.25)
                {
                    drawing.points.push(at);
                }
            } else {
                drawing.points.truncate(1);
                drawing.points.push(at);
            }
        } else if tool.clicks_points() && !drawing.points.is_empty() {
            drawing.hover = Some(at);
        }
        cx.notify();
        true
    }
    pub(in crate::pdf_view) fn draw_pointer_up(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(tool) = self.draw_tool() else {
            return false;
        };
        if self.busy || !self.comments.drawing.dragging {
            return true;
        }
        if let Some(at) = self.drawing_user_point(position, true) {
            if matches!(tool, CommentTool::Ink | CommentTool::Eraser) {
                if self.comments.drawing.points.len() < comment_drawing::MAX_POINTS {
                    self.comments.drawing.points.push(at);
                }
            } else {
                self.comments.drawing.points.truncate(1);
                self.comments.drawing.points.push(at);
            }
        }
        self.comments.drawing.dragging = false;
        self.finish_drawing(cx);
        true
    }
    fn finish_drawing(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let (Some(tool), Some(page)) = (self.draw_tool(), self.comments.drawing.page) else {
            return;
        };
        let points = &self.comments.drawing.points;
        let edit = if tool == CommentTool::Eraser {
            let Some(info) = self.info.pages.get(page) else {
                return;
            };
            let Some(bounds) = *self.canvas_bounds.borrow() else {
                return;
            };
            let crop_width = if (info.rotation + self.view_rotation) % 180 == 0 {
                info.crop[2] - info.crop[0]
            } else {
                info.crop[3] - info.crop[1]
            };
            let scale = f32::from(bounds.size.width) / crop_width.max(0.001);
            let radius = (f64::from(f32::from(scaled(6.)) / scale)).max(1.);
            comment_drawing::erase_ink(&self.info.annotations, page, points, radius)
        } else {
            comment_drawing::drawn_shape(tool, points).map(|shape| {
                Edit::AddAnnotation(NewAnnotation {
                    page,
                    shape,
                    style: self.comments.preferences.style(tool),
                    contents: String::new(),
                    author: self.comments.preferences.author.clone(),
                })
            })
        };
        if let Some(edit) = edit {
            self.comment_operation(move |document| document.apply(edit), Completed::Drawing, cx);
        } else {
            self.comments.drawing.cancel();
            cx.notify();
        }
    }
    pub(in crate::pdf_view) fn draw_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draw_tool().is_none() || self.busy {
            return false;
        }
        match event.keystroke.key.as_str() {
            "escape" => {
                self.comments.drawing.cancel();
                self.comments.drawing.close_popup();
                self.comments.drawing.tool = None;
            }
            "enter" if self.comments.drawing.pending() => self.finish_drawing(cx),
            _ => return false,
        }
        cx.stop_propagation();
        cx.notify();
        true
    }
    pub(in crate::pdf_view) fn drawing_preview(&self, page: usize) -> Option<DrawPreview> {
        let drawing = &self.comments.drawing;
        if drawing.page != Some(page) {
            return None;
        }
        let tool = drawing.tool?;
        let info = self.info.pages.get(page)?;
        let mut points = drawing.points.clone();
        if let Some(hover) = drawing.hover {
            points.push(hover);
        }
        let width = if info.rotation % 180 == 0 {
            info.crop[2] - info.crop[0]
        } else {
            info.crop[3] - info.crop[1]
        };
        Some(DrawPreview {
            tool,
            points: points
                .into_iter()
                .map(|p| info.user_to_view(p[0] as f32, p[1] as f32))
                .collect(),
            style: self.comments.preferences.style(tool),
            user_unit: info.width / width.max(0.001),
        })
    }
}
pub(in crate::pdf_view) fn paint_drawing(
    preview: &Option<DrawPreview>,
    map: impl Fn([f32; 2]) -> Point<Pixels>,
    view_scale: f32,
    window: &mut Window,
) {
    let Some(preview) = preview else {
        return;
    };
    let points: Vec<_> = preview.points.iter().map(|p| map(*p)).collect();
    let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
        return;
    };
    let width = if preview.tool == CommentTool::Eraser {
        f32::from(scaled(12.))
    } else {
        (preview.style.width as f32 * preview.user_unit * view_scale).max(1.)
    };
    let channel = |v: f64| (v.clamp(0., 1.) * 255.).round() as u32;
    let mut color: gpui::Hsla = gpui::rgb(
        channel(preview.style.color[0]) << 16
            | channel(preview.style.color[1]) << 8
            | channel(preview.style.color[2]),
    )
    .into();
    if preview.tool == CommentTool::Eraser {
        color = gpui::rgb(0x808080).into();
    }
    let mut path = gpui::PathBuilder::stroke(px(width));
    if matches!(preview.tool, CommentTool::Rectangle | CommentTool::Oval) {
        let left = first.x.min(last.x);
        let right = first.x.max(last.x);
        let top = first.y.min(last.y);
        let bottom = first.y.max(last.y);
        if preview.tool == CommentTool::Rectangle {
            path.move_to(point(left, top));
            path.line_to(point(right, top));
            path.line_to(point(right, bottom));
            path.line_to(point(left, bottom));
            path.close();
        } else {
            let cx = (left + right) / 2.;
            let cy = (top + bottom) / 2.;
            let rx = (right - left) / 2.;
            let ry = (bottom - top) / 2.;
            let k = 0.5522848;
            path.move_to(point(right, cy));
            path.cubic_bezier_to(
                point(cx, bottom),
                point(right, cy + ry * k),
                point(cx + rx * k, bottom),
            );
            path.cubic_bezier_to(
                point(left, cy),
                point(cx - rx * k, bottom),
                point(left, cy + ry * k),
            );
            path.cubic_bezier_to(
                point(cx, top),
                point(left, cy - ry * k),
                point(cx - rx * k, top),
            );
            path.cubic_bezier_to(
                point(right, cy),
                point(cx + rx * k, top),
                point(right, cy - ry * k),
            );
            path.close();
        }
    } else {
        path.move_to(first);
        for point in points.iter().skip(1) {
            path.line_to(*point);
        }
        if matches!(preview.tool, CommentTool::Polygon | CommentTool::Cloud) && points.len() >= 3 {
            window.paint_quad(
                gpui::outline(
                    Bounds::new(
                        first - point(scaled(5.), scaled(5.)),
                        size(scaled(10.), scaled(10.)),
                    ),
                    gpui::rgb(0x1473e6),
                    gpui::BorderStyle::Solid,
                )
                .corner_radii(scaled(5.)),
            );
        }
        if preview.tool == CommentTool::Arrow {
            let dx = f32::from(last.x - first.x);
            let dy = f32::from(last.y - first.y);
            let length = dx.hypot(dy);
            if length > 1. {
                let head = (6. + 3. * preview.style.width as f32) * preview.user_unit * view_scale;
                let ux = -dx / length;
                let uy = -dy / length;
                for angle in [0.52f32, -0.52] {
                    path.move_to(last);
                    path.line_to(
                        last + point(
                            px((ux * angle.cos() - uy * angle.sin()) * head),
                            px((ux * angle.sin() + uy * angle.cos()) * head),
                        ),
                    );
                }
            }
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(
            path,
            color.opacity(if preview.tool == CommentTool::Eraser {
                0.35
            } else {
                preview.style.opacity as f32
            }),
        );
    }
}
