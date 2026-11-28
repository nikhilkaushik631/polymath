//! Original retouch pins and drags, mapped through the current crop and flips.
use super::*;
use lightcraft_engine::develop::DevelopSettings;

#[derive(Clone)]
pub(super) struct RetouchOverlay {
    settings: Arc<DevelopSettings>,
    width: f64,
    height: f64,
    panel: Option<ImagePanel>,
    spot: Option<usize>,
    eye: usize,
}
impl RetouchOverlay {
    fn screen(&self, p: [f64; 2], bounds: Bounds<Pixels>) -> Option<Point<Pixels>> {
        let p = super::geometry::output_point(
            self.settings.crop.geometry,
            self.width,
            self.height,
            self.settings.crop.flip_h,
            self.settings.crop.flip_v,
            p,
        )?;
        Some(point(
            bounds.origin.x + bounds.size.width * p[0] as f32,
            bounds.origin.y + bounds.size.height * p[1] as f32,
        ))
    }
    fn grips(&self, bounds: Bounds<Pixels>) -> Vec<(usize, bool, Point<Pixels>, f32)> {
        let long = f32::from(bounds.size.width).max(f32::from(bounds.size.height));
        let mut grips = Vec::new();
        for (index, spot) in self.settings.spots.iter().enumerate() {
            let Some(first) = spot.points.first() else {
                continue;
            };
            if let Some(target) = self.screen([first.x, first.y], bounds) {
                grips.push((index, false, target, (spot.size as f32 * long).max(8.0)));
            }
            if self.spot == Some(index)
                && let Some(offset) = spot.source_offset
                && let Some(source) = self.screen([first.x + offset.x, first.y + offset.y], bounds)
            {
                grips.push((index, true, source, (spot.size as f32 * long).max(8.0)));
            }
        }
        grips
    }
    fn hit_spot(&self, position: Point<Pixels>, bounds: Bounds<Pixels>) -> Option<(usize, bool)> {
        let distance = |point: Point<Pixels>| {
            (f32::from(point.x - position.x).powi(2) + f32::from(point.y - position.y).powi(2))
                .sqrt()
        };
        self.grips(bounds)
            .into_iter()
            .filter(|(_, _, center, radius)| distance(*center) < *radius)
            .min_by(|a, b| {
                (Some(a.0) != self.spot)
                    .cmp(&(Some(b.0) != self.spot))
                    .then_with(|| distance(a.2).total_cmp(&distance(b.2)))
            })
            .map(|(index, source, _, _)| (index, source))
    }
    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let long = f32::from(bounds.size.width).max(f32::from(bounds.size.height));
        if self.panel == Some(ImagePanel::Remove) {
            for (index, spot) in self.settings.spots.iter().enumerate() {
                let selected = self.spot == Some(index);
                let radius = px(spot.size as f32 * long);
                for at in spot
                    .points
                    .iter()
                    .step_by(spot.points.len().div_ceil(200).max(1))
                {
                    if let Some(center) = self.screen([at.x, at.y], bounds) {
                        ellipse(
                            center,
                            size(radius, radius),
                            if selected { 1.5 } else { 1.0 },
                            rgba(if selected { 0xffffffe6 } else { 0xffffff96 }),
                            window,
                        );
                    }
                }
                if selected
                    && let (Some(first), Some(offset)) = (spot.points.first(), spot.source_offset)
                    && let (Some(target), Some(source)) = (
                        self.screen([first.x, first.y], bounds),
                        self.screen([first.x + offset.x, first.y + offset.y], bounds),
                    )
                {
                    ellipse(source, size(radius, radius), 1.0, rgba(0xffffffaa), window);
                    let mut path = PathBuilder::stroke(px(1.0));
                    path.move_to(source);
                    path.line_to(target);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, rgba(0xffffffcc));
                    }
                }
            }
            for (index, source, center, _) in self.grips(bounds) {
                if !source {
                    ellipse(
                        center,
                        size(px(4.0), px(4.0)),
                        if self.spot == Some(index) { 2.0 } else { 1.0 },
                        rgba(0xffffffff),
                        window,
                    );
                }
            }
        } else if self.panel == Some(ImagePanel::RedEye) {
            for (index, eye) in self.settings.red_eye.iter().enumerate() {
                if let Some(center) = self.screen([eye.center.x, eye.center.y], bounds) {
                    ellipse(
                        center,
                        size(px(eye.rx as f32 * long), px(eye.ry as f32 * long)),
                        if self.eye == index { 1.5 } else { 1.0 },
                        rgba(0xffffffcc),
                        window,
                    );
                }
            }
        }
    }
}
fn ellipse(
    center: Point<Pixels>,
    radii: Size<Pixels>,
    width: f32,
    color: Rgba,
    window: &mut Window,
) {
    let mut path = PathBuilder::stroke(px(width));
    for index in 0..=40 {
        let angle = index as f32 / 40.0 * std::f32::consts::TAU;
        let position = center + point(radii.width * angle.cos(), radii.height * angle.sin());
        if index == 0 {
            path.move_to(position);
        } else {
            path.line_to(position);
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
impl ImagesView {
    pub(super) fn retouch_overlay(&self) -> Option<RetouchOverlay> {
        let id = self.editor.session.active()?;
        let photo = self.editor.session.catalog.photo(id)?;
        let settings = self.editor.session.develop_of(id)?;
        let (width, height) = if settings.orientation.swaps_axes() {
            (photo.height as f64, photo.width as f64)
        } else {
            (photo.width as f64, photo.height as f64)
        };
        Some(RetouchOverlay {
            settings,
            width,
            height,
            panel: self.right,
            spot: self.editor.session.active_spot,
            eye: self.retouch.eye,
        })
    }
    fn source_position(&self, position: Point<Pixels>) -> Option<[f64; 2]> {
        let output = self.point_on_image(position)?;
        let overlay = self.retouch_overlay()?;
        Some(super::geometry::source_point(
            overlay.settings.crop.geometry,
            overlay.width,
            overlay.height,
            overlay.settings.crop.flip_h,
            overlay.settings.crop.flip_v,
            output,
        ))
    }
    pub(super) fn begin_retouch_drag(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.processing || self.importing {
            return true;
        }
        let Some(overlay) = self.retouch_overlay() else {
            return false;
        };
        let Some(bounds) = self.canvas_bounds.get() else {
            return false;
        };
        if self.right == Some(ImagePanel::Remove)
            && let Some((index, source)) = overlay.hit_spot(position, bounds)
            && let Some(at) = self.source_position(position)
        {
            self.command("spot.select", json!({"index":index}), cx);
            self.command("develop.beginInteraction", json!({"label":"Edit Spot"}), cx);
            self.retouch.spot_drag = Some((index, source, at));
            return true;
        }
        false
    }
    pub(super) fn move_retouch_drag(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((index, source, previous)) = self.retouch.spot_drag else {
            return false;
        };
        if let Some(at) = self.source_position(position) {
            let delta = [at[0] - previous[0], at[1] - previous[1]];
            if delta != [0.0, 0.0] {
                self.command(
                    "spot.update",
                    json!({"index":index,if source{"moveSource"}else{"move"}:delta}),
                    cx,
                );
                self.retouch.spot_drag = Some((index, source, at));
            }
        }
        true
    }
    pub(super) fn end_retouch_drag(&mut self, cx: &mut Context<Self>) -> bool {
        if self.retouch.spot_drag.take().is_some() {
            self.command("develop.endInteraction", json!({}), cx);
            true
        } else {
            false
        }
    }
}
