//! Original mask pins, linear/radial handles, and one-interaction component drags.
use super::*;
use lightcraft_engine::develop::{DevelopSettings, MaskShape};
use lightcraft_geom::Point as SourcePoint;

#[derive(Clone)]
pub(super) struct MaskDrag {
    mask: u32,
    component: usize,
    handle: u8,
    shape: MaskShape,
    press: SourcePoint,
    long_norm: (f64, f64),
}
#[derive(Clone)]
pub(super) struct MaskCanvas {
    settings: Arc<DevelopSettings>,
    width: f64,
    height: f64,
    active: Option<u32>,
    pins: bool,
    brush: Option<(Point<Pixels>, f64, f64)>,
}
impl MaskCanvas {
    fn screen(&self, at: SourcePoint, bounds: Bounds<Pixels>) -> Option<Point<Pixels>> {
        let at = super::geometry::output_point(
            self.settings.crop.geometry,
            self.width,
            self.height,
            self.settings.crop.flip_h,
            self.settings.crop.flip_v,
            [at.x, at.y],
        )?;
        Some(point(
            bounds.left() + bounds.size.width * at[0] as f32,
            bounds.top() + bounds.size.height * at[1] as f32,
        ))
    }
    fn source(&self, at: Point<Pixels>, bounds: Bounds<Pixels>) -> SourcePoint {
        let x = f64::from((at.x - bounds.left()) / bounds.size.width);
        let y = f64::from((at.y - bounds.top()) / bounds.size.height);
        let source = self
            .settings
            .crop
            .geometry
            .output_to_source(self.width, self.height, 1., 1.)
            .apply(SourcePoint::new(
                if self.settings.crop.flip_h { 1. - x } else { x },
                if self.settings.crop.flip_v { 1. - y } else { y },
            ));
        SourcePoint::new(source.x / self.width, source.y / self.height)
    }
    fn long_norm(&self) -> (f64, f64) {
        let long = self.width.max(self.height);
        (long / self.width, long / self.height)
    }
    fn radial_point(
        &self,
        center: SourcePoint,
        rx: f64,
        ry: f64,
        rotation: f64,
        angle: f64,
    ) -> SourcePoint {
        let (sin, cos) = rotation.to_radians().sin_cos();
        let (x, y) = (rx * angle.cos(), ry * angle.sin());
        let long = self.long_norm();
        SourcePoint::new(
            center.x + (x * cos - y * sin) * long.0,
            center.y + (x * sin + y * cos) * long.1,
        )
    }
    fn grips(&self, bounds: Bounds<Pixels>) -> Vec<(u32, usize, u8, Point<Pixels>)> {
        let mut grips = Vec::new();
        for mask in &self.settings.masks {
            for (index, component) in mask.components.iter().enumerate() {
                if Some(mask.id) == self.active {
                    match &component.shape {
                        MaskShape::Linear { start, end } => {
                            for (handle, at) in [*start, *end].into_iter().enumerate() {
                                if let Some(at) = self.screen(at, bounds) {
                                    grips.push((mask.id, index, handle as u8 + 1, at));
                                }
                            }
                        }
                        MaskShape::Radial {
                            center,
                            rx,
                            ry,
                            angle,
                            ..
                        } => {
                            for handle in 0..4 {
                                let at = self.radial_point(
                                    *center,
                                    *rx,
                                    *ry,
                                    *angle,
                                    handle as f64 * std::f64::consts::FRAC_PI_2,
                                );
                                if let Some(at) = self.screen(at, bounds) {
                                    grips.push((mask.id, index, handle + 1, at));
                                }
                            }
                            let at = self.radial_point(*center, *rx + 0.08, 0., *angle, 0.);
                            if let Some(at) = self.screen(at, bounds) {
                                grips.push((mask.id, index, 5, at));
                            }
                        }
                        _ => {}
                    }
                }
                if self.pins
                    && let Some(at) = super::mask_geometry::component_pin(&component.shape)
                        .and_then(|at| self.screen(at, bounds))
                {
                    grips.push((mask.id, index, 0, at));
                }
            }
        }
        grips
    }
    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for mask in &self.settings.masks {
                if Some(mask.id) != self.active {
                    continue;
                }
                for component in &mask.components {
                    match &component.shape {
                        MaskShape::Linear { start, end } => {
                            if let (Some(start), Some(end)) =
                                (self.screen(*start, bounds), self.screen(*end, bounds))
                            {
                                let dx = f32::from(end.x - start.x);
                                let dy = f32::from(end.y - start.y);
                                let len = dx.hypot(dy).max(1e-6);
                                let perpendicular =
                                    point(px(-dy / len * 3000.), px(dx / len * 3000.));
                                line(
                                    start - perpendicular,
                                    start + perpendicular,
                                    rgba(0xffffffe6),
                                    window,
                                );
                                line(
                                    end - perpendicular,
                                    end + perpendicular,
                                    rgba(0xffffff6e),
                                    window,
                                );
                            }
                        }
                        MaskShape::Radial {
                            center,
                            rx,
                            ry,
                            angle,
                            ..
                        } => {
                            let mut path = PathBuilder::stroke(scaled(1.5));
                            for index in 0..=64 {
                                let at = self.radial_point(
                                    *center,
                                    *rx,
                                    *ry,
                                    *angle,
                                    index as f64 / 64. * std::f64::consts::TAU,
                                );
                                if let Some(at) = self.screen(at, bounds) {
                                    if index == 0 {
                                        path.move_to(at);
                                    } else {
                                        path.line_to(at);
                                    }
                                }
                            }
                            path.close();
                            if let Ok(path) = path.build() {
                                window.paint_path(path, rgba(0xffffffe6));
                            }
                            if let (Some(start), Some(end)) = (
                                self.screen(
                                    self.radial_point(*center, *rx, 0., *angle, 0.),
                                    bounds,
                                ),
                                self.screen(
                                    self.radial_point(*center, *rx + 0.08, 0., *angle, 0.),
                                    bounds,
                                ),
                            ) {
                                line(start, end, rgba(0xffffffc8), window);
                            }
                        }
                        MaskShape::Object { hint, exclude, .. } => {
                            for (points, color) in [(hint, rgb(0x28c85a)), (exclude, rgb(0xe63c3c))]
                            {
                                for at in points {
                                    if let Some(at) = self.screen(*at, bounds) {
                                        circle(at, scaled(5.), Some(color), window);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            for (mask, _, handle, at) in self.grips(bounds) {
                circle(
                    at,
                    scaled(if handle == 0 {
                        6.
                    } else if handle == 5 {
                        4.
                    } else {
                        5.
                    }),
                    (handle == 0).then_some(if Some(mask) == self.active {
                        rgb(0x0165dd)
                    } else {
                        rgb(0xc8c8c8)
                    }),
                    window,
                );
            }
            if let Some((at, size, feather)) = self.brush
                && bounds.contains(&at)
            {
                let origin = self.screen(SourcePoint::new(0., 0.), bounds);
                let x = self.screen(SourcePoint::new(1., 0.), bounds);
                let y = self.screen(SourcePoint::new(0., 1.), bounds);
                if let (Some(origin), Some(x), Some(y)) = (origin, x, y) {
                    let distance = |point: Point<Pixels>| {
                        f32::from(point.x - origin.x).hypot(f32::from(point.y - origin.y))
                    };
                    let radius = px(distance(x).max(distance(y)) * size as f32);
                    circle(at, radius, None, window);
                    circle(
                        at,
                        radius * (1. - feather as f32 / 100.).max(0.05),
                        None,
                        window,
                    );
                }
            }
        });
    }
}
fn line(start: Point<Pixels>, end: Point<Pixels>, color: Rgba, window: &mut Window) {
    let mut path = PathBuilder::stroke(scaled(1.));
    path.move_to(start);
    path.line_to(end);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn circle(at: Point<Pixels>, radius: Pixels, color: Option<Rgba>, window: &mut Window) {
    if let Some(color) = color {
        let mut quad = fill(
            Bounds::new(at - point(radius, radius), size(radius * 2., radius * 2.)),
            color,
        );
        quad.corner_radii = radius.into();
        window.paint_quad(quad);
    }
    let mut path = PathBuilder::stroke(scaled(1.5));
    for index in 0..=32 {
        let angle = index as f32 / 32. * std::f32::consts::TAU;
        let p = at + point(radius * angle.cos(), radius * angle.sin());
        if index == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, gpui::white());
    }
}
impl ImagesView {
    pub(super) fn mask_canvas(&self) -> Option<MaskCanvas> {
        if self.right != Some(ImagePanel::Masking) {
            return None;
        }
        let id = self.editor.session.active()?;
        let photo = self.editor.session.catalog.photo(id)?;
        let settings = self.editor.session.develop_of(id)?;
        let (width, height) = if settings.orientation.swaps_axes() {
            (photo.height as f64, photo.width as f64)
        } else {
            (photo.width as f64, photo.height as f64)
        };
        if width <= 0. || height <= 0. {
            return None;
        }
        Some(MaskCanvas {
            settings,
            width,
            height,
            active: self.editor.session.active_mask,
            pins: self.masking.pins,
            brush: self
                .masking
                .cursor
                .filter(|_| self.tool == Some("brush"))
                .map(|at| (at, self.masking.brush_size, self.masking.brush_feather)),
        })
    }
    pub(super) fn begin_mask_drag(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.importing || self.processing {
            return true;
        }
        // The original brush gesture paints even over a pin; geometric tools grab handles.
        if self.tool == Some("brush") {
            return false;
        }
        let (Some(overlay), Some(bounds)) = (self.mask_canvas(), self.canvas_bounds.get()) else {
            return false;
        };
        let distance =
            |at: Point<Pixels>| f32::from(at.x - position.x).hypot(f32::from(at.y - position.y));
        let at = overlay.source(position, bounds);
        let hit = overlay
            .grips(bounds)
            .into_iter()
            .filter(|grip| distance(grip.3) < f32::from(scaled(10.)))
            .min_by(|a, b| {
                (Some(a.0) != overlay.active)
                    .cmp(&(Some(b.0) != overlay.active))
                    .then_with(|| distance(a.3).total_cmp(&distance(b.3)))
            })
            .map(|(mask, component, handle, _)| (mask, component, handle))
            .or_else(|| {
                let mask = overlay
                    .settings
                    .masks
                    .iter()
                    .find(|mask| Some(mask.id) == overlay.active)?;
                if let Some(index) = mask.components.iter().position(|component| {
                    super::mask_geometry::radial_body_contains(
                        &component.shape,
                        at,
                        overlay.long_norm(),
                    )
                }) {
                    return Some((mask.id, index, 0));
                }
                matches!(mask.components.first()?.shape, MaskShape::Linear { .. })
                    .then_some((mask.id, 0, 0))
            });
        let Some((mask, component, handle)) = hit else {
            return false;
        };
        let Some(shape) = overlay
            .settings
            .masks
            .iter()
            .find(|candidate| candidate.id == mask)
            .and_then(|mask| mask.components.get(component))
            .map(|component| component.shape.clone())
        else {
            return false;
        };
        self.select_mask_component(mask, component, cx);
        self.command("develop.beginInteraction", json!({"label":"Edit Mask"}), cx);
        self.masking.drag = Some(MaskDrag {
            mask,
            component,
            handle,
            shape,
            press: at,
            long_norm: overlay.long_norm(),
        });
        true
    }
    pub(super) fn move_mask_drag(
        &mut self,
        position: Point<Pixels>,
        alt: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(drag) = self.masking.drag.clone() else {
            return false;
        };
        let (Some(overlay), Some(bounds)) = (self.mask_canvas(), self.canvas_bounds.get()) else {
            return true;
        };
        let at = overlay.source(position, bounds);
        let delta = SourcePoint::new(at.x - drag.press.x, at.y - drag.press.y);
        let shape = super::mask_geometry::moved_shape(
            &drag.shape,
            drag.handle,
            delta,
            at,
            drag.long_norm,
            alt,
        );
        self.command(
            "mask.update",
            json!({"id":drag.mask,"component":drag.component,"shape":shape}),
            cx,
        );
        true
    }
    pub(super) fn end_mask_drag(&mut self, cx: &mut Context<Self>) -> bool {
        if self.masking.drag.take().is_none() {
            return false;
        }
        self.command("develop.endInteraction", json!({}), cx);
        true
    }
}
