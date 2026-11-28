//! Original crop gesture lifecycle; mounted together with the uncropped canvas.
use super::*;
use super::{
    crop_geometry::{CropMap, straighten_angle},
    crop_guides::CropOverlay,
};
use lightcraft_engine::catalog::PhotoId;
use lightcraft_geom::{Point as CropPoint, Rect};

#[derive(Default)]
pub(super) struct CropUi {
    pub overlay: CropOverlay,
    pub orient: u8,
    pub aspect_open: bool,
    pub custom: Option<[Entity<TextInput>; 2]>,
    pub drag: Option<CropDrag>,
}
#[derive(Clone)]
pub(super) struct CropDrag {
    photo: PhotoId,
    pub map: CropMap,
    pub bounds: Bounds<Pixels>,
    pub cursor: Point<Pixels>,
    pub kind: CropGesture,
}
#[derive(Clone)]
pub(super) enum CropGesture {
    Handle {
        index: usize,
        from: CropPoint,
        start: Rect,
        angle: f64,
    },
    Rotate {
        angle: f64,
        a0: f64,
    },
    Straighten {
        from: [f64; 2],
        held: bool,
    },
    Guide {
        from: [f64; 2],
    },
}
fn normalized(at: Point<Pixels>, bounds: Bounds<Pixels>) -> [f64; 2] {
    [
        f64::from((at.x - bounds.left()) / bounds.size.width),
        f64::from((at.y - bounds.top()) / bounds.size.height),
    ]
}
fn displayed(at: [f64; 2], bounds: Bounds<Pixels>) -> Point<Pixels> {
    point(
        bounds.left() + bounds.size.width * at[0] as f32,
        bounds.top() + bounds.size.height * at[1] as f32,
    )
}
impl ImagesView {
    pub(super) fn crop_map(&self) -> Option<CropMap> {
        if self.right != Some(ImagePanel::Crop) {
            return None;
        }
        let id = self.editor.session.active()?;
        Some(CropMap::new(
            self.editor.session.catalog.photo(id)?,
            &self.editor.session.develop_of(id)?,
        ))
    }
    pub(super) fn begin_crop_drag(
        &mut self,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.right != Some(ImagePanel::Crop) {
            return false;
        }
        if self.processing || self.importing {
            return true;
        }
        let Some(bounds) = self
            .canvas_bounds
            .get()
            .filter(|bounds| bounds.size.width > px(0.) && bounds.size.height > px(0.))
        else {
            return true;
        };
        let Some(photo) = self.editor.session.active() else {
            return true;
        };
        let Some(map) = self.crop_map() else {
            return true;
        };
        self.end_crop_drag(cx);
        self.end_slider(cx);
        let at = normalized(event.position, bounds);
        let straighten = event.modifiers.platform || self.tool == Some("straighten");
        let kind = if straighten {
            if event.click_count == 2 && self.tool == Some("straighten") {
                self.tool = None;
                self.background_command("crop.autoStraighten", json!({}), cx);
                return true;
            }
            CropGesture::Straighten {
                from: at,
                held: event.modifiers.platform,
            }
        } else if self.tool == Some("guidedUpright") {
            CropGesture::Guide { from: at }
        } else {
            let near = map.handles().iter().position(|point| {
                let point = displayed(*point, bounds);
                let (dx, dy) = (
                    f64::from(point.x - event.position.x),
                    f64::from(point.y - event.position.y),
                );
                dx.hypot(dy) < f64::from(scaled(12.))
            });
            if event.click_count == 2 && near.is_none() && map.contains(at) {
                self.crop_done(cx);
                return true;
            }
            if let Err(error) = self
                .editor
                .command("develop.beginInteraction", json!({"label":"Crop"}))
            {
                self.status = error;
                cx.notify();
                return true;
            }
            if let Some(index) = near.or_else(|| map.contains(at).then_some(8)) {
                CropGesture::Handle {
                    index,
                    from: map.straight(at, map.crop.angle),
                    start: map.crop.rect,
                    angle: map.crop.angle,
                }
            } else {
                let center = bounds.center();
                CropGesture::Rotate {
                    angle: map.crop.angle,
                    a0: f64::from(event.position.y - center.y)
                        .atan2(f64::from(event.position.x - center.x)),
                }
            }
        };
        self.crop.drag = Some(CropDrag {
            photo,
            map,
            bounds,
            cursor: event.position,
            kind,
        });
        cx.notify();
        true
    }
    pub(super) fn move_crop_drag(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut drag) = self.crop.drag.clone() else {
            return false;
        };
        if self.editor.session.active() != Some(drag.photo) {
            self.end_crop_drag(cx);
            return true;
        }
        drag.cursor = event.position;
        let at = normalized(event.position, drag.bounds);
        match drag.kind {
            CropGesture::Handle {
                index,
                from,
                start,
                angle,
            } => {
                let to = drag.map.straight(at, angle);
                self.command("crop.drag",json!({"handle":index,"from":[from.x,from.y],"to":[to.x,to.y],"start":[start.x0,start.y0,start.x1,start.y1],"keepRatio":event.modifiers.shift}),cx);
            }
            CropGesture::Rotate { angle, a0 } => {
                let center = drag.bounds.center();
                let a = f64::from(event.position.y - center.y)
                    .atan2(f64::from(event.position.x - center.x));
                let angle =
                    ((angle + (a - a0).to_degrees()).clamp(-45., 45.) * 100.).round() / 100.;
                self.command("crop.straighten", json!({"angle":angle}), cx);
            }
            CropGesture::Straighten { .. } | CropGesture::Guide { .. } => {}
        }
        self.crop.drag = Some(drag);
        cx.notify();
        true
    }
    pub(super) fn end_crop_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.crop.drag.take() else {
            return false;
        };
        if self.editor.session.active() != Some(drag.photo) {
            let _ = self.editor.command("develop.endInteraction", json!({}));
            cx.notify();
            return true;
        }
        let to = normalized(drag.cursor, drag.bounds);
        match drag.kind {
            CropGesture::Handle { .. } | CropGesture::Rotate { .. } => {
                if let Err(error) = self.editor.command("develop.endInteraction", json!({})) {
                    self.status = error;
                }
            }
            CropGesture::Straighten { from, held } => {
                if let Some(angle) = straighten_angle(
                    from,
                    to,
                    f64::from(drag.bounds.size.width),
                    f64::from(drag.bounds.size.height),
                ) {
                    self.command("crop.straighten", json!({"angle":angle}), cx);
                }
                if !held {
                    self.tool = None;
                }
            }
            CropGesture::Guide { from } => {
                let (a, b) = (drag.map.oriented(from), drag.map.oriented(to));
                if a.dist(b) > 0.02 {
                    let (a, b) = (
                        drag.map.frame.transformed_to_corrected(a),
                        drag.map.frame.transformed_to_corrected(b),
                    );
                    self.command(
                        "geometry.guides",
                        json!({"guides":[[a.x,a.y,b.x,b.y]],"add":true}),
                        cx,
                    );
                }
            }
        }
        cx.notify();
        true
    }
    pub(super) fn crop_done(&mut self, cx: &mut Context<Self>) {
        self.end_crop_drag(cx);
        self.end_slider(cx);
        self.tool = None;
        self.right = Some(ImagePanel::Edit);
        self.crop.aspect_open = false;
        self.refresh(cx);
        cx.notify();
    }
}
