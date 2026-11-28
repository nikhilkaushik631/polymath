//! Original annotation selection/move/resize gestures, before text selection.
//! Retained geometry is shared with both single and continuous/facing page canvases.
use super::*;
use pdfcraft_render::PageInfo;

const HANDLES: [[i8; 2]; 8] = [
    [-1, -1],
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
];
#[derive(Clone)]
pub(super) struct Gesture {
    page: usize,
    index: usize,
    original: Annotation,
    from: [f32; 2],
    to: [f32; 2],
    rect: [f32; 4],
    screen_from: gpui::Point<gpui::Pixels>,
    screen_to: gpui::Point<gpui::Pixels>,
    handle: Option<[i8; 2]>,
}
#[derive(Clone)]
pub(in crate::pdf_view) struct Overlay {
    rect: [f32; 4],
    handles: bool,
    markup_rects: Vec<[f32; 4]>,
}
fn is_markup(annotation: &Annotation) -> bool {
    matches!(
        annotation.subtype.as_str(),
        "Highlight" | "Underline" | "StrikeOut" | "Squiggly"
    )
}
fn resizable(annotation: &Annotation) -> bool {
    matches!(
        annotation.subtype.as_str(),
        "Square" | "Circle" | "FreeText" | "Stamp"
    ) && annotation.intent.as_deref() != Some("FreeTextCallout")
}
fn rect_to_view(page: &PageInfo, rect: [f32; 4]) -> [f32; 4] {
    let a = page.user_to_view(rect[0], rect[1]);
    let b = page.user_to_view(rect[2], rect[3]);
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[0].max(b[0]),
        a[1].max(b[1]),
    ]
}
fn handle_position(rect: [f32; 4], handle: [i8; 2]) -> [f32; 2] {
    let coordinate = |lower, upper, handle| match handle {
        -1 => lower,
        0 => (lower + upper) / 2.,
        _ => upper,
    };
    [
        coordinate(rect[0], rect[2], handle[0]),
        coordinate(rect[1], rect[3], handle[1]),
    ]
}
fn screen_to_view(
    page: &PageInfo,
    rotation: u16,
    bounds: [f32; 4],
    position: [f32; 2],
) -> Option<[f32; 2]> {
    if !bounds.iter().chain(position.iter()).all(|v| v.is_finite())
        || bounds[2] <= 0.
        || bounds[3] <= 0.
        || !page.width.is_finite()
        || !page.height.is_finite()
        || page.width <= 0.
        || page.height <= 0.
    {
        return None;
    }
    let (width, height) = if rotation % 180 == 0 {
        (page.width, page.height)
    } else {
        (page.height, page.width)
    };
    let x = (position[0] - bounds[0]) / bounds[2] * width;
    let y = (position[1] - bounds[1]) / bounds[3] * height;
    let point = match rotation {
        90 => [y, page.height - x],
        180 => [page.width - x, page.height - y],
        270 => [page.width - y, x],
        _ => [x, y],
    };
    point.iter().all(|v| v.is_finite()).then_some(point)
}
fn preview(gesture: &Gesture) -> [f32; 4] {
    let delta = [
        gesture.to[0] - gesture.from[0],
        gesture.to[1] - gesture.from[1],
    ];
    let mut rect = gesture.rect;
    if let Some(handle) = gesture.handle {
        if handle[0] < 0 {
            rect[0] += delta[0];
        } else if handle[0] > 0 {
            rect[2] += delta[0];
        }
        if handle[1] < 0 {
            rect[1] += delta[1];
        } else if handle[1] > 0 {
            rect[3] += delta[1];
        }
        [
            rect[0].min(rect[2]),
            rect[1].min(rect[3]),
            rect[0].max(rect[2]),
            rect[1].max(rect[3]),
        ]
    } else {
        [
            rect[0] + delta[0],
            rect[1] + delta[1],
            rect[2] + delta[0],
            rect[3] + delta[1],
        ]
    }
}
impl PdfView {
    fn comment_view_scale(&self) -> f32 {
        let Some(bounds) = *self.canvas_bounds.borrow() else {
            return 1.0;
        };
        let Some(page) = self.info.pages.get(self.page) else {
            return 1.0;
        };
        let width = if self.view_rotation % 180 == 0 {
            page.width
        } else {
            page.height
        };
        let scale = f32::from(bounds.size.width) / width;
        if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        }
    }
    fn unbounded_comment_point(&self, position: gpui::Point<gpui::Pixels>) -> Option<[f32; 2]> {
        let bounds = *self.canvas_bounds.borrow();
        let bounds = bounds?;
        let page = self.info.pages.get(self.page)?;
        screen_to_view(
            page,
            self.view_rotation,
            [
                bounds.origin.x.into(),
                bounds.origin.y.into(),
                bounds.size.width.into(),
                bounds.size.height.into(),
            ],
            [position.x.into(), position.y.into()],
        )
    }
    fn comment_hit(&self, at: [f32; 2], tolerance: f32) -> Option<&Annotation> {
        let page = self.info.pages.get(self.page)?;
        let contains = |r: [f32; 4]| {
            at[0] >= r[0] - tolerance
                && at[0] <= r[2] + tolerance
                && at[1] >= r[1] - tolerance
                && at[1] <= r[3] + tolerance
        };
        self.info
            .annotations
            .iter()
            .rev()
            .filter(|a| a.page == self.page && a.in_reply_to.is_none() && a.subtype != "Popup")
            .find(|a| {
                if is_markup(a) && !a.quads.is_empty() {
                    a.quads.iter().any(|quad| {
                        let xs = [quad[0], quad[2], quad[4], quad[6]];
                        let ys = [quad[1], quad[3], quad[5], quad[7]];
                        contains(rect_to_view(
                            page,
                            [
                                xs.into_iter().fold(f32::INFINITY, f32::min),
                                ys.into_iter().fold(f32::INFINITY, f32::min),
                                xs.into_iter().fold(f32::NEG_INFINITY, f32::max),
                                ys.into_iter().fold(f32::NEG_INFINITY, f32::max),
                            ],
                        ))
                    })
                } else {
                    contains(rect_to_view(page, a.rect))
                }
            })
    }
    pub(in crate::pdf_view) fn comment_pointer_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draw_pointer_down(event, cx) {
            return true;
        }
        if self.comments.hidden || self.hand || self.ink || self.busy {
            return false;
        }
        let Some(at) = self.view_point(event.position) else {
            return false;
        };
        let Some(page) = self.info.pages.get(self.page) else {
            return false;
        };
        let scale = self.comment_view_scale();
        let selected = self
            .comments
            .selected
            .and_then(|(page, index)| {
                self.info
                    .annotations
                    .iter()
                    .find(|a| a.page == page && a.index == index)
            })
            .filter(|a| a.page == self.page);
        let handle = selected
            .filter(|a| self.editable && !a.locked && resizable(a))
            .and_then(|a| {
                let rect = rect_to_view(page, a.rect);
                HANDLES
                    .into_iter()
                    .find(|handle| {
                        let p = handle_position(rect, *handle);
                        (p[0] - at[0]).hypot(p[1] - at[1]) * scale <= f32::from(scaled(7.))
                    })
                    .map(|handle| (a.clone(), handle))
            });
        let hit = handle
            .as_ref()
            .map(|(a, _)| a.clone())
            .or_else(|| self.comment_hit(at, f32::from(scaled(3.)) / scale).cloned());
        let Some(annotation) = hit else {
            self.comments.pointer_claimed = false;
            if !self.comments.has_draft() {
                self.comments.selected = None;
                self.comments.gesture = None;
                cx.notify();
            }
            return false;
        };
        self.comments.pointer_claimed = true;
        if self.comments.has_draft() {
            self.notice=Some("Post, apply, or cancel the current comment draft before selecting or moving another comment".into());
            cx.notify();
            return true;
        }
        self.comments.selected = Some((annotation.page, annotation.index));
        self.comments.menu = false;
        self.comments.status_menu = false;
        self.selection = None;
        self.selecting = false;
        if self.editable && event.click_count >= 2 {
            self.comments.gesture = None;
            self.other_panel = Some("Comments");
            self.outline = false;
            self.forms = false;
            self.edit_comment(annotation.page, annotation.index, window, cx);
            cx.notify();
            return true;
        }
        if self.editable && !annotation.locked && !is_markup(&annotation) {
            self.comments.gesture = Some(Gesture {
                page: annotation.page,
                index: annotation.index,
                original: annotation.clone(),
                from: at,
                to: at,
                rect: rect_to_view(page, annotation.rect),
                screen_from: event.position,
                screen_to: event.position,
                handle: handle.map(|(_, h)| h),
            });
        }
        cx.notify();
        // A click selects existing markup, but a drag over its text must still
        // start the Reader's normal text selection (the original Select tool).
        !is_markup(&annotation)
    }
    pub(in crate::pdf_view) fn comment_pointer_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draw_pointer_move(event, cx) {
            return true;
        }
        if self.comments.gesture.is_none() {
            return self.comments.pointer_claimed && !self.selecting;
        }
        let Some(at) = self.unbounded_comment_point(event.position) else {
            return true;
        };
        if let Some(gesture) = &mut self.comments.gesture {
            gesture.to = at;
            gesture.screen_to = event.position;
        }
        cx.notify();
        true
    }
    pub(in crate::pdf_view) fn comment_pointer_up(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draw_pointer_up(position, cx) {
            return true;
        }
        let at = self.unbounded_comment_point(position);
        let claimed = std::mem::take(&mut self.comments.pointer_claimed);
        let Some(mut gesture) = self.comments.gesture.take() else {
            if claimed && self.selecting && self.selection.is_some_and(|(a, b)| a != b) {
                self.comments.selected = None;
                return false;
            }
            if claimed {
                self.selecting = false;
            }
            return claimed;
        };
        if let Some(at) = at {
            gesture.to = at;
            gesture.screen_to = position;
        }
        let dx = f32::from(gesture.screen_to.x - gesture.screen_from.x);
        let dy = f32::from(gesture.screen_to.y - gesture.screen_from.y);
        if dx.hypot(dy) < f32::from(scaled(2.)) {
            cx.notify();
            return true;
        }
        let Some(page) = self.info.pages.get(gesture.page) else {
            return true;
        };
        let edit = if gesture.handle.is_some() {
            let rect = preview(&gesture);
            let scale = self.comment_view_scale();
            if (rect[2] - rect[0]) * scale < f32::from(scaled(4.))
                || (rect[3] - rect[1]) * scale < f32::from(scaled(4.))
            {
                cx.notify();
                return true;
            }
            Edit::ResizeAnnotation {
                page: gesture.page,
                index: gesture.index,
                rect: page.view_rect_to_user(rect).map(f64::from),
            }
        } else {
            let start = page.view_to_user(gesture.from[0], gesture.from[1]);
            let end = page.view_to_user(gesture.to[0], gesture.to[1]);
            Edit::MoveAnnotation {
                page: gesture.page,
                index: gesture.index,
                dx: f64::from(end[0] - start[0]),
                dy: f64::from(end[1] - start[1]),
            }
        };
        let original = gesture.original;
        self.comment_operation(
            move |document| {
                if !document.info().annotations.iter().any(|annotation| {
                    annotation.page == original.page
                        && annotation.index == original.index
                        && annotation.name == original.name
                        && annotation.rect == original.rect
                        && annotation.subtype == original.subtype
                        && annotation.contents == original.contents
                }) {
                    return Err(
                        "This comment changed while dragging. Select it again to continue.".into(),
                    );
                }
                document.apply(edit)
            },
            Completed::None,
            cx,
        );
        true
    }
    pub(in crate::pdf_view) fn comment_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.draw_key(event, cx) {
            return true;
        }
        if self.busy {
            return false;
        }
        match event.keystroke.key.as_str() {
            "escape" if self.comments.gesture.is_some() => {
                self.comments.gesture = None;
            }
            "backspace" | "delete"
                if self.comments.selected.is_some() && !self.comments.has_draft() =>
            {
                let Some((page, index)) = self.comments.selected else {
                    return false;
                };
                if self
                    .info
                    .annotations
                    .iter()
                    .any(|a| a.page == page && a.index == index && a.locked)
                {
                    cx.stop_propagation();
                    return true;
                }
                self.comment_operation(
                    move |document| document.apply(Edit::DeleteAnnotation { page, index }),
                    Completed::Delete(page, index),
                    cx,
                );
            }
            _ => return false,
        }
        cx.stop_propagation();
        cx.notify();
        true
    }
    pub(in crate::pdf_view) fn comment_overlay(&self, page: usize) -> Option<Overlay> {
        if self.comments.hidden {
            return None;
        }
        let (selected, index) = self.comments.selected?;
        if selected != page {
            return None;
        }
        let annotation = self
            .info
            .annotations
            .iter()
            .find(|a| a.page == page && a.index == index)?;
        let page_info = self.info.pages.get(page)?;
        let rect = self
            .comments
            .gesture
            .as_ref()
            .filter(|gesture| gesture.page == page && gesture.index == index)
            .map(preview)
            .unwrap_or_else(|| rect_to_view(page_info, annotation.rect));
        let markup_rects = if is_markup(annotation) {
            annotation
                .quads
                .iter()
                .map(|quad| {
                    let xs = [quad[0], quad[2], quad[4], quad[6]];
                    let ys = [quad[1], quad[3], quad[5], quad[7]];
                    rect_to_view(
                        page_info,
                        [
                            xs.into_iter().fold(f32::INFINITY, f32::min),
                            ys.into_iter().fold(f32::INFINITY, f32::min),
                            xs.into_iter().fold(f32::NEG_INFINITY, f32::max),
                            ys.into_iter().fold(f32::NEG_INFINITY, f32::max),
                        ],
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(Overlay {
            rect,
            handles: self.editable && !annotation.locked && resizable(annotation),
            markup_rects,
        })
    }
}
pub(in crate::pdf_view) fn paint_overlay(
    overlay: &Option<Overlay>,
    map: impl Fn([f32; 2]) -> gpui::Point<gpui::Pixels>,
    window: &mut Window,
) {
    let Some(overlay) = overlay else {
        return;
    };
    let screen_bounds = |rect: [f32; 4]| {
        let a = map([rect[0], rect[1]]);
        let b = map([rect[2], rect[3]]);
        gpui::Bounds::new(
            point(a.x.min(b.x), a.y.min(b.y)),
            size((a.x - b.x).abs(), (a.y - b.y).abs()),
        )
        .dilate(scaled(2.))
    };
    if !overlay.markup_rects.is_empty() {
        for rect in &overlay.markup_rects {
            window.paint_quad(
                gpui::outline(
                    screen_bounds(*rect),
                    gpui::rgb(0x1473e6),
                    gpui::BorderStyle::Solid,
                )
                .border_widths(scaled(1.)),
            );
        }
        return;
    }
    let bounds = screen_bounds(overlay.rect);
    window.paint_quad(
        gpui::outline(bounds, gpui::rgb(0x1473e6), gpui::BorderStyle::Solid)
            .border_widths(scaled(1.)),
    );
    if overlay.handles {
        let rect = [
            f32::from(bounds.left()),
            f32::from(bounds.top()),
            f32::from(bounds.right()),
            f32::from(bounds.bottom()),
        ];
        for handle in HANDLES {
            let at = handle_position(rect, handle);
            window.paint_quad(
                fill(
                    gpui::Bounds::new(
                        point(px(at[0]) - scaled(4.5), px(at[1]) - scaled(4.5)),
                        size(scaled(9.), scaled(9.)),
                    ),
                    gpui::white(),
                )
                .corner_radii(scaled(4.5))
                .border_widths(scaled(1.))
                .border_color(gpui::rgb(0x1473e6)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PageInfo, rect_to_view, screen_to_view};

    #[test]
    fn cropped_page_pointer_deltas_follow_combined_document_and_view_rotation() {
        // A non-square crop with nonzero origin, displayed at 2 pixels per point.
        // These screen fractions and user-space deltas are independent expected
        // values for a +10px/+20px pointer drag at each combined rotation.
        let fractions = [[0.25, 0.375], [0.625, 0.25], [0.75, 0.625], [0.375, 0.75]];
        let deltas = [[5., -10.], [10., 5.], [-5., 10.], [-10., -5.]];
        for native in [0u16, 90, 180, 270] {
            let page = PageInfo {
                width: if native % 180 == 0 { 200. } else { 400. },
                height: if native % 180 == 0 { 400. } else { 200. },
                label: "1".into(),
                crop: [20., 30., 220., 430.],
                rotation: native,
            };
            for display in [0u16, 90, 180, 270] {
                let turn = usize::from((native + display) % 360 / 90);
                let bounds = if turn % 2 == 0 {
                    [90., 140., 400., 800.]
                } else {
                    [90., 140., 800., 400.]
                };
                let at = [
                    bounds[0] + fractions[turn][0] * bounds[2],
                    bounds[1] + fractions[turn][1] * bounds[3],
                ];
                let from = screen_to_view(&page, display, bounds, at).unwrap();
                let to =
                    screen_to_view(&page, display, bounds, [at[0] + 10., at[1] + 20.]).unwrap();
                let a = page.view_to_user(from[0], from[1]);
                let b = page.view_to_user(to[0], to[1]);
                for axis in 0..2 {
                    assert!((a[axis] - [70., 280.][axis]).abs() < 0.001);
                    assert!((b[axis] - a[axis] - deltas[turn][axis]).abs() < 0.001);
                }
                let user_rect = [50., 80., 130., 170.];
                let restored = page.view_rect_to_user(rect_to_view(&page, user_rect));
                for i in 0..4 {
                    assert!((restored[i] - user_rect[i]).abs() < 0.001);
                }
                assert!(screen_to_view(&page, display, [0., 0., 0., 100.], at).is_none());
                assert!(screen_to_view(&page, display, bounds, [f32::NAN, 50.]).is_none());
            }
        }
    }
}
