//! Native counterpart of Writer ui-egui/{objects,frame}.rs.
//! A gesture previews a frame; its drop is one retained-engine command.
use super::{EditorView, Engine};
use crate::theme::Palette;
use gpui::*;
use serde_json::json;
use wordcraft_engine::{
    doc::{
        Pos, StoryRef,
        para::{InlineObject, OBJ},
    },
    layout::hit::ObjectHit,
};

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
#[derive(Clone, Copy, PartialEq)]
enum Grab {
    Move,
    Resize([i8; 2]),
    Rotate,
}
pub(super) struct ObjectDrag {
    object: ObjectHit,
    grab: Grab,
    press: Point<Pixels>,
    start_bounds: Bounds<Pixels>,
    to_page: usize,
    rect: [f32; 4],
    degrees: f32,
    min: f32,
    picture: bool,
    moved: bool,
}
#[derive(Clone)]
pub(super) struct ObjectFrame {
    rect: [f32; 4],
    degrees: f32,
    handles: bool,
    preview: bool,
}

fn turn(point: [f32; 2], center: [f32; 2], degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let x = point[0] - center[0];
    let y = point[1] - center[1];
    [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos]
}
fn handle(rect: [f32; 4], which: [i8; 2], degrees: f32) -> [f32; 2] {
    turn(
        [
            rect[0] + rect[2] * (which[0] as f32 + 1.0) / 2.0,
            rect[1] + rect[3] * (which[1] as f32 + 1.0) / 2.0,
        ],
        [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
        degrees,
    )
}
fn rotation_handle(rect: [f32; 4], degrees: f32, gap: f32) -> [f32; 2] {
    turn(
        [rect[0] + rect[2] / 2.0, rect[1] - gap],
        [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
        degrees,
    )
}
fn resized(
    rect: [f32; 4],
    degrees: f32,
    grab: [i8; 2],
    delta: [f32; 2],
    min: f32,
    aspect: bool,
) -> [f32; 4] {
    let delta = turn(delta, [0.0, 0.0], -degrees);
    let [mut x, mut y, w, h] = rect;
    let mut right = x + w;
    let mut bottom = y + h;
    match grab[0] {
        -1 => x = (x + delta[0]).min(right - min),
        1 => right = (right + delta[0]).max(x + min),
        _ => {}
    }
    match grab[1] {
        -1 => y = (y + delta[1]).min(bottom - min),
        1 => bottom = (bottom + delta[1]).max(y + min),
        _ => {}
    }
    if aspect && grab[0] != 0 && grab[1] != 0 && w > 0.0 && h > 0.0 {
        let kx = (right - x) / w;
        let ky = (bottom - y) / h;
        let factor = (if (kx - 1.0).abs() >= (ky - 1.0).abs() {
            kx
        } else {
            ky
        })
        .max(min / w)
        .max(min / h);
        if grab[0] < 0 {
            x = right - w * factor;
        } else {
            right = x + w * factor;
        }
        if grab[1] < 0 {
            y = bottom - h * factor;
        } else {
            bottom = y + h * factor;
        }
    }
    let next = [x, y, right - x, bottom - y];
    let opposite = [-grab[0], -grab[1]];
    let before = handle(rect, opposite, degrees);
    let after = handle(next, opposite, degrees);
    [
        next[0] + before[0] - after[0],
        next[1] + before[1] - after[1],
        next[2],
        next[3],
    ]
}

impl EditorView {
    pub(super) fn enter_writer_text_box(&mut self, cx: &mut Context<Self>) -> bool {
        let Engine::Writer(editor) = &self.engine else {
            return false;
        };
        let Some((
            _,
            InlineObject::Shape {
                story: Some(part), ..
            },
        )) = wordcraft_engine::cmd::objects::object_selection(&editor.session)
        else {
            return false;
        };
        if !editor
            .session
            .doc
            .parts
            .get(part)
            .is_some_and(|p| p.kind == wordcraft_engine::doc::PartKind::TextBox)
        {
            return false;
        }
        let end = editor.session.doc.end_of(StoryRef::Part(*part));
        self.command("caret.set", json!({"pos":end}), cx);
        true
    }
    pub(super) fn writer_object_key(
        &mut self,
        id: &str,
        extend: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if id == "text.newParagraph" && self.enter_writer_text_box(cx) {
            return true;
        }
        if extend {
            return false;
        }
        let Engine::Writer(editor) = &self.engine else {
            return false;
        };
        if !wordcraft_engine::cmd::objects::object_selection(&editor.session)
            .is_some_and(|(_, o)| o.is_floating())
        {
            return false;
        }
        let (dx, dy) = match id {
            "caret.left" => (-6.0, 0.0),
            "caret.right" => (6.0, 0.0),
            "caret.up" => (0.0, -6.0),
            "caret.down" => (0.0, 6.0),
            _ => return false,
        };
        self.command("arrange.nudge", json!({"dx":dx,"dy":dy}), cx);
        true
    }
    fn active_writer_object(&self) -> Option<(ObjectHit, bool)> {
        let Engine::Writer(editor) = &self.engine else {
            return None;
        };
        let layout = self.writer_layout.as_ref()?;
        if let Some((pos, object)) =
            wordcraft_engine::cmd::objects::object_selection(&editor.session)
        {
            return layout
                .object(&pos, self.page)
                .map(|hit| (hit, matches!(object, InlineObject::Graphic { .. })));
        }
        if let StoryRef::Part(part) = editor.session.sel.focus.story {
            return layout.text_box(part, self.page).map(|hit| (hit, false));
        }
        None
    }
    pub(super) fn writer_object_frame(&self, page: usize) -> Option<ObjectFrame> {
        if let Some(drag) = &self.writer_object_drag {
            if drag.to_page == page {
                return Some(ObjectFrame {
                    rect: drag.rect,
                    degrees: drag.degrees,
                    handles: true,
                    preview: drag.moved,
                });
            }
        }
        let (hit, fixed) = self.active_writer_object()?;
        (hit.page == page).then_some(ObjectFrame {
            rect: [hit.rect.x, hit.rect.y, hit.rect.w, hit.rect.h],
            degrees: hit.spin.deg,
            handles: !fixed && hit.story == StoryRef::Body,
            preview: false,
        })
    }
    pub(super) fn writer_object_down(
        &mut self,
        position: Point<Pixels>,
        clicks: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let Engine::Writer(editor) = &self.engine else {
            return false;
        };
        if editor.session.view.read_mode
            || editor.session.view.draw.mode != wordcraft_engine::cmd::draw::DrawMode::Select
        {
            return false;
        }
        let Some(layout) = &self.writer_layout else {
            return false;
        };
        let Some(page) = layout.pages.get(self.page) else {
            return false;
        };
        let bounds = self.writer_bounds.get();
        let scale = f32::from(bounds.size.width) / page.w;
        if scale <= 0.0 || !scale.is_finite() {
            return false;
        }
        let point = [
            f32::from(position.x - bounds.left()) / scale,
            f32::from(position.y - bounds.top()) / scale,
        ];
        let distance = |p: [f32; 2]| (p[0] - point[0]).hypot(p[1] - point[1]) * scale;
        let active = self.active_writer_object();
        let grabbed = active
            .as_ref()
            .filter(|(o, fixed)| o.page == self.page && !fixed && o.story == StoryRef::Body)
            .and_then(|(o, _)| {
                let rect = [o.rect.x, o.rect.y, o.rect.w, o.rect.h];
                if distance(rotation_handle(rect, o.spin.deg, 22.0 / scale)) <= 8.0 {
                    return Some((o.clone(), Grab::Rotate));
                }
                HANDLES
                    .into_iter()
                    .filter(|h| {
                        (h[0] != 0 || o.rect.w * scale >= 40.0)
                            && (h[1] != 0 || o.rect.h * scale >= 40.0)
                    })
                    .find(|h| distance(handle(rect, *h, o.spin.deg)) <= 8.0)
                    .map(|h| (o.clone(), Grab::Resize(h)))
            })
            .or_else(|| {
                layout
                    .object_at(self.page, point[0], point[1], 5.0 / scale)
                    .filter(|o| o.story == StoryRef::Body)
                    .map(|o| (o, Grab::Move))
            });
        let Some((object, grab)) = grabbed else {
            return false;
        };
        if clicks >= 2 {
            if let Some(part) = object.text_box {
                let end = editor.session.doc.end_of(StoryRef::Part(part));
                self.command("caret.set", json!({"pos":end}), cx);
                return true;
            }
        }
        let pos = object.pos();
        let end = Pos {
            off: pos.off + OBJ.len_utf8(),
            ..pos.clone()
        };
        self.command("select.range", json!({"anchor":pos,"focus":end}), cx);
        if let Engine::Writer(editor) = &self.engine {
            if let Some((_, selected)) =
                wordcraft_engine::cmd::objects::object_selection(&editor.session)
            {
                if !matches!(selected, InlineObject::Graphic { .. })
                    && (grab != Grab::Move || object.path.depth() == 0)
                {
                    let rect = [object.rect.x, object.rect.y, object.rect.w, object.rect.h];
                    let degrees = object.spin.deg;
                    self.writer_object_drag = Some(ObjectDrag {
                        to_page: object.page,
                        object,
                        grab,
                        press: position,
                        start_bounds: bounds,
                        rect,
                        degrees,
                        min: wordcraft_engine::cmd::objects::min_size(selected),
                        picture: matches!(selected, InlineObject::Image { .. }),
                        moved: false,
                    });
                }
            }
        }
        self.writer_drag = false;
        cx.notify();
        true
    }
    pub(super) fn writer_object_move(
        &mut self,
        position: Point<Pixels>,
        shift: bool,
        target_page: usize,
        target_bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(drag) = &mut self.writer_object_drag else {
            return false;
        };
        let Some(page) = self
            .writer_layout
            .as_ref()
            .and_then(|l| l.pages.get(drag.object.page))
        else {
            return true;
        };
        let scale = f32::from(drag.start_bounds.size.width) / page.w;
        let delta = [
            f32::from(position.x - drag.press.x),
            f32::from(position.y - drag.press.y),
        ];
        if !drag.moved && delta[0].hypot(delta[1]) < 3.0 {
            return true;
        }
        drag.moved = true;
        let original = [
            drag.object.rect.x,
            drag.object.rect.y,
            drag.object.rect.w,
            drag.object.rect.h,
        ];
        match drag.grab {
            Grab::Move => {
                let grab = [
                    f32::from(drag.press.x - drag.start_bounds.left()) / scale - original[0],
                    f32::from(drag.press.y - drag.start_bounds.top()) / scale - original[1],
                ];
                drag.rect[0] = f32::from(position.x - target_bounds.left()) / scale - grab[0];
                drag.rect[1] = f32::from(position.y - target_bounds.top()) / scale - grab[1];
                drag.to_page = target_page;
            }
            Grab::Resize(handle) => {
                drag.rect = resized(
                    original,
                    drag.object.spin.deg,
                    handle,
                    [delta[0] / scale, delta[1] / scale],
                    drag.min,
                    drag.picture != shift,
                )
            }
            Grab::Rotate => {
                let bounds = drag.start_bounds;
                let center = [
                    f32::from(bounds.left()) + (original[0] + original[2] / 2.0) * scale,
                    f32::from(bounds.top()) + (original[1] + original[3] / 2.0) * scale,
                ];
                let degrees = (f32::from(position.y) - center[1])
                    .atan2(f32::from(position.x) - center[0])
                    .to_degrees()
                    + 90.0;
                let step = if shift { 15.0 } else { 1.0 };
                drag.degrees = ((degrees / step).round() * step).rem_euclid(360.0);
            }
        }
        cx.notify();
        true
    }
    pub(super) fn writer_object_up(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.writer_object_drag.take() else {
            return false;
        };
        if drag.moved {
            let [x, y, w, h] = drag.rect;
            match drag.grab {
                Grab::Rotate => {
                    self.command("arrange.rotation", json!({"degrees":drag.degrees}), cx)
                }
                Grab::Move => self.command(
                    "arrange.bounds",
                    json!({"page":drag.to_page,"x":x,"y":y}),
                    cx,
                ),
                Grab::Resize(_) if drag.object.floating() && drag.object.path.depth() == 0 => self
                    .command(
                        "arrange.bounds",
                        json!({"page":drag.object.page,"x":x,"y":y,"width":w,"height":h}),
                        cx,
                    ),
                _ => self.command("arrange.bounds", json!({"width":w,"height":h}), cx),
            }
        }
        cx.notify();
        true
    }
}
pub(super) fn paint(
    frame: ObjectFrame,
    bounds: Bounds<Pixels>,
    scale: f32,
    p: Palette,
    window: &mut Window,
) {
    let to_screen = |p: [f32; 2]| {
        point(
            bounds.left() + px(p[0] * scale),
            bounds.top() + px(p[1] * scale),
        )
    };
    let mut outline = PathBuilder::stroke(px(1.25));
    for (index, h) in [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]]
        .into_iter()
        .enumerate()
    {
        let p = to_screen(handle(frame.rect, h, frame.degrees));
        if index == 0 {
            outline.move_to(p);
        } else {
            outline.line_to(p);
        }
    }
    if let Ok(outline) = outline.build() {
        window.paint_path(outline, p.accent);
    }
    if !frame.handles {
        return;
    }
    let rotate = to_screen(rotation_handle(frame.rect, frame.degrees, 22.0 / scale));
    let top = to_screen(handle(frame.rect, [0, -1], frame.degrees));
    let mut stem = PathBuilder::stroke(px(1.0));
    stem.move_to(top);
    stem.line_to(rotate);
    if let Ok(stem) = stem.build() {
        window.paint_path(stem, p.accent);
    }
    let mut points = HANDLES
        .into_iter()
        .filter(|h| {
            (h[0] != 0 || frame.rect[2] * scale >= 40.0)
                && (h[1] != 0 || frame.rect[3] * scale >= 40.0)
        })
        .map(|h| to_screen(handle(frame.rect, h, frame.degrees)))
        .collect::<Vec<_>>();
    points.push(rotate);
    for at in points {
        window.paint_quad(quad(
            Bounds::new(at - point(px(4.5), px(4.5)), size(px(9.0), px(9.0))),
            px(4.5),
            if frame.preview { p.hover } else { p.surface },
            px(1.25),
            p.accent,
            BorderStyle::Solid,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::{handle, resized};
    #[test]
    fn object_resize_keeps_rotated_opposite_edge_and_picture_ratio() {
        let original = [100.0, 50.0, 200.0, 100.0];
        let changed = resized(original, 90.0, [1, 0], [0.0, 40.0], 4.0, false);
        assert!((changed[2] - 240.0).abs() < 0.001);
        let before = handle(original, [-1, 0], 90.0);
        let after = handle(changed, [-1, 0], 90.0);
        assert!((before[0] - after[0]).hypot(before[1] - after[1]) < 0.001);
        let changed = resized(original, 0.0, [1, 1], [100.0, 0.0], 4.0, true);
        assert_eq!(changed, [100.0, 50.0, 300.0, 150.0]);
    }
}
