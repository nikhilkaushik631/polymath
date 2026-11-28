//! Original Before/After layouts; both images retain the current crop and zoom.
use super::*;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum CompareMode {
    #[default]
    Off,
    Original,
    SideBySide,
    TopBottom,
    Split,
    SplitTopBottom,
}
pub(super) struct CompareState {
    pub mode: CompareMode,
    pub held: bool,
    pub before: Option<Arc<RenderImage>>,
    pub divider: f32,
    pub dragging: bool,
    pub bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
}
impl Default for CompareState {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            held: false,
            before: None,
            divider: 0.5,
            dragging: false,
            bounds: Default::default(),
        }
    }
}
impl CompareState {
    pub fn effective(&self) -> CompareMode {
        if self.held {
            CompareMode::Original
        } else {
            self.mode
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct CompareGeometry {
    pub after: Bounds<Pixels>,
    pub before: Bounds<Pixels>,
    pub before_clip: Option<Bounds<Pixels>>,
    pub after_clip: Bounds<Pixels>,
    pub line: Option<(Point<Pixels>, Point<Pixels>)>,
}
fn fitted(area: Bounds<Pixels>, image_size: Size<DevicePixels>, zoom: f32) -> Bounds<Pixels> {
    let fit = ObjectFit::Contain.get_bounds(area, image_size);
    let size = size(fit.size.width * zoom, fit.size.height * zoom);
    Bounds::new(
        fit.center() - point(size.width / 2., size.height / 2.),
        size,
    )
}
pub(super) fn geometry(
    panel: Bounds<Pixels>,
    image_size: Size<DevicePixels>,
    zoom: f32,
    mode: CompareMode,
    divider: f32,
) -> CompareGeometry {
    let split = divider.clamp(0., 1.);
    let (before_panel, after_panel) = match mode {
        CompareMode::SideBySide => {
            let width = (panel.size.width / 2. - scaled(6.)).max(px(1.));
            (
                Bounds::new(panel.origin, size(width, panel.size.height)),
                Bounds::new(
                    point(panel.center().x + scaled(6.), panel.top()),
                    size(width, panel.size.height),
                ),
            )
        }
        CompareMode::TopBottom => {
            let height = (panel.size.height / 2. - scaled(14.)).max(px(1.));
            (
                Bounds::new(panel.origin, size(panel.size.width, height)),
                Bounds::new(
                    point(panel.left(), panel.center().y + scaled(14.)),
                    size(panel.size.width, height),
                ),
            )
        }
        _ => (panel, panel),
    };
    let after = fitted(after_panel, image_size, zoom);
    let before = fitted(before_panel, image_size, zoom);
    let (before_clip, line) = match mode {
        CompareMode::Off => (None, None),
        CompareMode::Split => {
            let x = after.left() + after.size.width * split;
            (
                Some(Bounds::new(
                    panel.origin,
                    size((x - panel.left()).max(px(0.)), panel.size.height),
                )),
                Some((point(x, after.top()), point(x, after.bottom()))),
            )
        }
        CompareMode::SplitTopBottom => {
            let y = after.top() + after.size.height * split;
            (
                Some(Bounds::new(
                    panel.origin,
                    size(panel.size.width, (y - panel.top()).max(px(0.))),
                )),
                Some((point(after.left(), y), point(after.right(), y))),
            )
        }
        _ => (Some(before_panel), None),
    };
    CompareGeometry {
        after,
        before,
        before_clip,
        after_clip: after_panel,
        line,
    }
}
pub(super) fn paint(
    geometry: CompareGeometry,
    mode: CompareMode,
    after: Arc<RenderImage>,
    before: Option<Arc<RenderImage>>,
    window: &mut Window,
    p: Palette,
    cx: &mut App,
) {
    if mode != CompareMode::Original || before.is_none() {
        window.with_content_mask(
            Some(ContentMask {
                bounds: geometry.after_clip,
            }),
            |window| {
                let _ = window.paint_image(geometry.after, Default::default(), after, 0, false);
            },
        );
    }
    if let (Some(before), Some(bounds)) = (before, geometry.before_clip) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let _ = window.paint_image(geometry.before, Default::default(), before, 0, false);
        });
    }
    let mut label = |text: &'static str, at: Point<Pixels>, color: Hsla| {
        let run = TextRun {
            len: text.len(),
            font: font("Inter"),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(text.into(), scaled(12.), &[run], None);
        let _ = shaped.paint(at, scaled(16.), window, cx);
    };
    if matches!(mode, CompareMode::SideBySide | CompareMode::TopBottom) {
        if let Some(pane) = geometry.before_clip {
            let at = point(
                geometry.before.left().max(pane.left()) + scaled(2.),
                (geometry.before.bottom() + scaled(6.)).min(pane.bottom() - scaled(16.)),
            );
            label("Before", at, p.muted);
        }
        let pane = geometry.after_clip;
        let at = point(
            geometry.after.left().max(pane.left()) + scaled(2.),
            (geometry.after.bottom() + scaled(6.)).min(pane.bottom() - scaled(16.)),
        );
        label("After", at, p.muted);
    } else if mode == CompareMode::Original {
        label(
            "Before",
            geometry.before.origin + point(scaled(8.), scaled(6.)),
            p.ink,
        );
    }
    if let Some((start, end)) = geometry.line {
        let mut line = PathBuilder::stroke(scaled(1.5));
        line.move_to(start);
        line.line_to(end);
        if let Ok(line) = line.build() {
            window.paint_path(line, gpui::white());
        }
    }
}
impl ImagesView {
    pub(super) fn toggle_compare(&mut self, mode: CompareMode, cx: &mut Context<Self>) {
        self.compare.mode = if self.compare.mode == mode {
            CompareMode::Off
        } else {
            mode
        };
        self.compare.held = false;
        self.library = false;
        self.refresh(cx);
        cx.notify();
    }
    pub(super) fn begin_compare_drag(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(bounds) = self.canvas_bounds.get() else {
            return false;
        };
        let distance = match self.compare.effective() {
            CompareMode::Split => {
                (position.x - (bounds.left() + bounds.size.width * self.compare.divider)).abs()
            }
            CompareMode::SplitTopBottom => {
                (position.y - (bounds.top() + bounds.size.height * self.compare.divider)).abs()
            }
            _ => return false,
        };
        if distance > scaled(8.) || !bounds.contains(&position) {
            return false;
        }
        self.compare.dragging = true;
        cx.notify();
        true
    }
    pub(super) fn move_compare_drag(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.compare.dragging {
            return false;
        }
        let Some(bounds) = self.canvas_bounds.get() else {
            return false;
        };
        let ratio = match self.compare.effective() {
            CompareMode::Split => (position.x - bounds.left()) / bounds.size.width,
            CompareMode::SplitTopBottom => (position.y - bounds.top()) / bounds.size.height,
            _ => return false,
        };
        self.compare.divider = ratio.clamp(0., 1.);
        cx.notify();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::{CompareMode, geometry};
    use gpui::{Bounds, DevicePixels, point, px, size};
    #[test]
    fn compare_split_preserves_alignment_and_side_by_side_has_separate_panes() {
        let panel = Bounds::new(point(px(0.), px(0.)), size(px(800.), px(600.)));
        let image = size(DevicePixels(640), DevicePixels(480));
        let split = geometry(panel, image, 1., CompareMode::Split, 0.25);
        assert_eq!(split.before, split.after);
        assert_eq!(split.line.unwrap().0.x, px(200.));
        let sides = geometry(panel, image, 1., CompareMode::SideBySide, 0.5);
        assert!(sides.before.right() < sides.after.left());
        assert_eq!(sides.before.size, sides.after.size);
    }
}

pub(super) struct ComparisonPreview {
    pub after: Arc<RenderImage>,
    pub before: Option<Arc<RenderImage>>,
    pub histogram: [Vec<u32>; 3],
}
pub(super) fn render_preview(
    catalog: lightcraft_engine::catalog::Catalog,
    selection: lightcraft_engine::Selection,
    before_settings: std::collections::HashMap<
        lightcraft_engine::catalog::PhotoId,
        Arc<lightcraft_engine::develop::DevelopSettings>,
    >,
    need_before: bool,
    overlay: lightcraft_engine::pipeline::Overlay,
) -> Result<ComparisonPreview, String> {
    render_preview_look(
        catalog,
        selection,
        before_settings,
        need_before,
        overlay,
        None,
    )
}
pub(super) fn render_preview_look(
    catalog: lightcraft_engine::catalog::Catalog,
    selection: lightcraft_engine::Selection,
    before_settings: std::collections::HashMap<
        lightcraft_engine::catalog::PhotoId,
        Arc<lightcraft_engine::develop::DevelopSettings>,
    >,
    need_before: bool,
    overlay: lightcraft_engine::pipeline::Overlay,
    hover: Option<Arc<lightcraft_engine::develop::DevelopSettings>>,
) -> Result<ComparisonPreview, String> {
    let mut session = ImagesEditor::native_session();
    session.catalog = catalog;
    session.selection = selection;
    session.before = before_settings;
    let id = session.active().ok_or("No selected image")?;
    let after = if let Some(settings) = hover {
        rgba_look(&mut session, id, &settings)?
    } else {
        rgba_preview(&mut session, id, false, overlay)?
    };
    let mut histogram: [Vec<u32>; 3] = std::array::from_fn(|_| vec![0; 128]);
    for pixel in after.pixels() {
        for channel in 0..3 {
            histogram[channel][usize::from(pixel.0[channel]) / 2] += 1;
        }
    }
    let before = if need_before {
        Some(upload(rgba_preview(
            &mut session,
            id,
            true,
            lightcraft_engine::pipeline::Overlay::None,
        )?))
    } else {
        None
    };
    Ok(ComparisonPreview {
        after: upload(after),
        before,
        histogram,
    })
}
fn rgba_look(
    session: &mut lightcraft_engine::Session,
    id: lightcraft_engine::catalog::PhotoId,
    settings: &lightcraft_engine::develop::DevelopSettings,
) -> Result<image::RgbaImage, String> {
    let pixels = session
        .preview_job(id, 1800, 1800, true, settings)
        .ok_or("No selected image")?
        .run()
        .rendered?
        .image;
    image::RgbaImage::from_raw(
        pixels.width as u32,
        pixels.height as u32,
        pixels.data.into_iter().flatten().collect(),
    )
    .ok_or_else(|| "Invalid preview dimensions".into())
}
fn rgba_preview(
    session: &mut lightcraft_engine::Session,
    id: lightcraft_engine::catalog::PhotoId,
    before: bool,
    overlay: lightcraft_engine::pipeline::Overlay,
) -> Result<image::RgbaImage, String> {
    let pixels = session
        .render_job(id, 1800, 1800, before, true)
        .ok_or("No selected image")?
        .with_overlay(overlay)
        .run()
        .rendered?
        .image;
    image::RgbaImage::from_raw(
        pixels.width as u32,
        pixels.height as u32,
        pixels.data.into_iter().flatten().collect(),
    )
    .ok_or_else(|| "Invalid image dimensions".into())
}
fn upload(mut image: image::RgbaImage) -> Arc<RenderImage> {
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(image)]))
}

#[cfg(test)]
mod pixel_tests {
    use super::{ImagesEditor, rgba_look, rgba_preview};
    use serde_json::json;
    #[test]
    fn hovering_a_version_renders_its_look_without_changing_edits_or_undo() {
        let path =
            std::env::temp_dir().join(format!("gpui-version-hover-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(32, 24, image::Rgba([48, 96, 144, 255]))
            .save(&path)
            .unwrap();
        let original = std::fs::read(&path).unwrap();
        let input = path.clone();
        let (send, receive) = std::sync::mpsc::channel();
        let _work = ImagesEditor::work(move || {
            let result = (|| {
                let mut editor = ImagesEditor::open(&input)?;
                editor.command("crop.set", json!({"rect":[0.25,0.0,0.75,1.0]}))?;
                let id = editor.session.active().ok_or("No photo")?;
                let catalog = editor.session.catalog.clone();
                let undo = editor.session.undo.len();
                let mut look = (*editor.session.develop_of(id).ok_or("No settings")?).clone();
                look.treatment = lightcraft_engine::develop::Treatment::Bw;
                let preview = rgba_look(&mut editor.session, id, &look)?;
                assert_eq!(editor.session.catalog, catalog);
                assert_eq!(editor.session.undo.len(), undo);
                let after = rgba_preview(
                    &mut editor.session,
                    id,
                    false,
                    lightcraft_engine::pipeline::Overlay::None,
                )?;
                Ok::<_, String>((
                    preview.dimensions(),
                    after.dimensions(),
                    preview
                        .get_pixel(preview.width() / 2, preview.height() / 2)
                        .0,
                    after.get_pixel(after.width() / 2, after.height() / 2).0,
                ))
            })();
            let _ = send.send(result);
            Ok(())
        });
        let (preview_size, after_size, preview, after) = receive
            .recv_timeout(std::time::Duration::from_secs(60))
            .unwrap()
            .unwrap();
        assert_eq!(preview_size, after_size);
        assert!(preview_size.0 < preview_size.1);
        assert!(preview[0].abs_diff(preview[1]) < 2 && preview[1].abs_diff(preview[2]) < 2);
        assert!(after[2] > after[0] + 30);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn original_before_render_keeps_current_crop_and_original_pixels() {
        let path =
            std::env::temp_dir().join(format!("gpui-before-after-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(32, 24, image::Rgba([48, 96, 144, 255]))
            .save(&path)
            .unwrap();
        let source = std::fs::read(&path).unwrap();
        let input = path.clone();
        let (send, receive) = std::sync::mpsc::channel();
        let _work = ImagesEditor::work(move || {
            let result = (|| {
                let mut editor = ImagesEditor::open(&input)?;
                editor.command("develop.treatment", json!({"bw":true}))?;
                editor.command("crop.set", json!({"rect":[0.25,0.0,0.75,1.0]}))?;
                let id = editor.session.active().ok_or("No image")?;
                let after = rgba_preview(
                    &mut editor.session,
                    id,
                    false,
                    lightcraft_engine::pipeline::Overlay::None,
                )?;
                let before = rgba_preview(
                    &mut editor.session,
                    id,
                    true,
                    lightcraft_engine::pipeline::Overlay::None,
                )?;
                Ok::<_, String>((
                    after.dimensions(),
                    before.dimensions(),
                    after.get_pixel(after.width() / 2, after.height() / 2).0,
                    before.get_pixel(before.width() / 2, before.height() / 2).0,
                ))
            })();
            let _ = send.send(result);
            Ok(())
        });
        let (after_size, before_size, after, before) = receive
            .recv_timeout(std::time::Duration::from_secs(60))
            .unwrap()
            .unwrap();
        assert_eq!(after_size, before_size);
        assert!(after_size.0 < after_size.1);
        assert!(after[0].abs_diff(after[1]) < 2 && after[1].abs_diff(after[2]) < 2);
        assert!(before[2] > before[0] + 30);
        assert_eq!(std::fs::read(&path).unwrap(), source);
        std::fs::remove_file(path).unwrap();
    }
}
