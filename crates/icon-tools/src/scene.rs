//! Checked immutable normalized pixels. Wire metadata is separate from raw RGBA.
use crate::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum SceneKind {
    Image,
    Text {
        source: TextSource,
        renderer: String,
    },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneInfo {
    pub width: u32,
    pub height: u32,
    pub source_aspect: f64,
    pub kind: SceneKind,
    pub notes: Vec<String>,
}
impl SceneInfo {
    pub fn validate(&self) -> Result<()> {
        if self.width == 0
            || self.height == 0
            || self.width > MAX_MASTER_EDGE
            || self.height > MAX_MASTER_EDGE
            || !self.source_aspect.is_finite()
            || !(1e-12..=1e12).contains(&self.source_aspect)
        {
            return Err(error(
                "scene",
                "Invalid normalized icon dimensions or source aspect ratio.",
            ));
        }
        if self.notes.len() > 16 || self.notes.iter().any(|s| s.len() > 1024) {
            return Err(error("scene", "Icon scene notes exceeded their bounds."));
        }
        if let SceneKind::Text { source, renderer } = &self.kind {
            source.validate()?;
            if renderer.is_empty() || renderer.len() > 256 {
                return Err(error("scene", "Invalid text renderer metadata."));
            }
        }
        Ok(())
    }
    pub fn rgba_bytes(&self) -> Result<usize> {
        self.validate()?;
        Ok(self.width as usize * self.height as usize * 4)
    }
}
#[derive(Clone, Debug)]
pub struct Scene {
    info: SceneInfo,
    pixels: Arc<Raster>,
}
impl Scene {
    pub fn from_normalized(info: SceneInfo, rgba: Vec<u8>) -> Result<Self> {
        if info.rgba_bytes()? != rgba.len() {
            return Err(error(
                "scene",
                "Normalized icon pixels do not match the scene header.",
            ));
        }
        if matches!(info.kind, SceneKind::Text { .. }) && !rgba.chunks_exact(4).any(|p| p[3] != 0) {
            return Err(error(
                "missing-glyph",
                "The selected text produced no visible glyphs.",
            ));
        }
        let pixels = Arc::new(Raster::new(info.width, info.height, rgba)?);
        Ok(Self { info, pixels })
    }
    pub fn from_source(
        source: Source,
        text_renderer: &dyn TextRasterizer,
        control: &dyn Control,
    ) -> Result<Self> {
        check(control)?;
        let source = match source {
            Source::Text(t) => {
                t.validate()?;
                let glyph = text_renderer.rasterize(&t, control)?;
                Source::RenderedText { source: t, glyph }
            }
            other => other,
        };
        let (raster, kind, notes) = match source {
            Source::Image(r) => (
                Raster::new(r.width, r.height, r.rgba)?,
                SceneKind::Image,
                vec![],
            ),
            Source::RenderedText { source, glyph } => {
                source.validate()?;
                if glyph.raster.width > MAX_MASTER_EDGE || glyph.raster.height > MAX_MASTER_EDGE {
                    return Err(error(
                        "text-renderer",
                        "Text renderer exceeded its 1,024-pixel bounds.",
                    ));
                }
                let r = Raster::new(glyph.raster.width, glyph.raster.height, glyph.raster.rgba)?;
                (
                    r,
                    SceneKind::Text {
                        source,
                        renderer: glyph.renderer,
                    },
                    glyph.notes,
                )
            }
            Source::Text(_) => return Err(error("text-renderer", "Text source was not rendered.")),
        };
        let source_aspect = f64::from(raster.width) / f64::from(raster.height);
        let r = crate::raster::normalize(raster, control)?;
        Self::from_normalized(
            SceneInfo {
                width: r.width,
                height: r.height,
                source_aspect,
                kind,
                notes,
            },
            r.rgba,
        )
    }
    pub fn info(&self) -> &SceneInfo {
        &self.info
    }
    pub fn raster(&self) -> &Raster {
        &self.pixels
    }
    /// Preserve the original geometry from a bounded SVG rendering phase.
    pub fn with_image_aspect(&self, aspect: f64) -> Result<Self> {
        if !matches!(self.info.kind, SceneKind::Image) {
            return Err(error(
                "scene",
                "Only image scenes have an external intrinsic aspect ratio.",
            ));
        }
        let mut info = self.info.clone();
        info.source_aspect = aspect;
        info.validate()?;
        Ok(Self {
            info,
            pixels: Arc::clone(&self.pixels),
        })
    }
    pub fn with_notes(&self, notes: Vec<String>) -> Result<Self> {
        let mut info = self.info.clone();
        info.notes = notes;
        info.validate()?;
        Ok(Self {
            info,
            pixels: Arc::clone(&self.pixels),
        })
    }
}
pub fn prepare_scene(
    route: Route,
    scene: Scene,
    options: Options,
    control: &dyn Control,
) -> Result<Prepared> {
    check(control)?;
    options.validate()?;
    scene.info.validate()?;
    let text_renderer = match &scene.info.kind {
        SceneKind::Text { renderer, .. } => Some(renderer.clone()),
        _ => None,
    };
    let entries = crate::package::entries(route, &options);
    let (manifest, snippet) = if matches!(route, Route::Favicon | Route::TextFavicon) {
        (
            Some(crate::package::manifest(&options)?),
            Some(crate::package::snippet().into()),
        )
    } else {
        (None, None)
    };
    let mut notes = scene.info.notes.clone();
    notes.push("Icon colors are treated as 8-bit sRGB; embedded profiles and source metadata are not copied.".into());
    Ok(Prepared {
        route,
        options,
        notes,
        text_renderer,
        manifest,
        snippet,
        master: Arc::clone(&scene.pixels),
        source_aspect: scene.info.source_aspect,
        text: matches!(scene.info.kind, SceneKind::Text { .. }),
        entries,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    struct NoText;
    impl TextRasterizer for NoText {
        fn rasterize(&self, _: &TextSource, _: &dyn Control) -> Result<GlyphRaster> {
            Err(error("unexpected", "No text rendering expected."))
        }
    }
    #[test]
    fn normalized_thin_source_preserves_original_aspect_and_shared_pixels() {
        let image = Raster::new(16384, 2, [255, 0, 0, 255].repeat(32768)).unwrap();
        let scene = Scene::from_source(Source::Image(image), &NoText, &|| false).unwrap();
        assert_eq!(scene.raster().width, 1024);
        assert_eq!(scene.raster().height, 1);
        assert_eq!(scene.info().source_aspect, 8192.);
        let clone = scene.clone();
        assert!(Arc::ptr_eq(&scene.pixels, &clone.pixels));
        let copied =
            Scene::from_normalized(scene.info().clone(), scene.raster().rgba.clone()).unwrap();
        let o = Options::for_route(Route::ImageToIco);
        let a = prepare_scene(Route::ImageToIco, scene, o.clone(), &|| false)
            .unwrap()
            .preview(32, &|| false)
            .unwrap();
        let b = prepare_scene(Route::ImageToIco, copied, o, &|| false)
            .unwrap()
            .preview(32, &|| false)
            .unwrap();
        assert_eq!(a.rgba, b.rgba);
    }
    #[test]
    fn normalized_scene_rejects_unchecked_metadata_and_truncated_pixels() {
        let mut info = SceneInfo {
            width: 1,
            height: 1,
            source_aspect: 1.,
            kind: SceneKind::Image,
            notes: vec![],
        };
        assert!(Scene::from_normalized(info.clone(), vec![0; 3]).is_err());
        info.source_aspect = f64::NAN;
        assert!(Scene::from_normalized(info.clone(), vec![0; 4]).is_err());
        info.source_aspect = 1.;
        info.width = 1025;
        assert!(Scene::from_normalized(info, vec![]).is_err());
    }
    #[test]
    fn transferred_text_scene_keeps_background_policy() {
        let g = GlyphRaster {
            raster: Raster::new(2, 1, [255, 0, 0, 255].repeat(2)).unwrap(),
            renderer: "fixture".into(),
            notes: vec![],
        };
        let t = TextSource::default();
        let scene = Scene::from_source(
            Source::RenderedText {
                source: t,
                glyph: g,
            },
            &NoText,
            &|| false,
        )
        .unwrap();
        let mut o = Options::for_route(Route::Favicon);
        o.shape = Shape::Square;
        let r = prepare_scene(Route::Favicon, scene, o, &|| false)
            .unwrap()
            .preview(16, &|| false)
            .unwrap();
        assert_eq!(&r.rgba[..4], &[255, 216, 77, 255]);
    }
}
