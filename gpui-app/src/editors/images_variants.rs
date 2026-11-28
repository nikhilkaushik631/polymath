//! Bounded original variant thumbnails and temporary loupe looks. No catalog commits.
use super::*;
use lightcraft_engine::{catalog::PhotoId, develop::DevelopSettings};

#[derive(Default)]
pub(super) struct Variants {
    images: BTreeMap<u128, Arc<RenderImage>>,
    pending: BTreeSet<u128>,
    failed: BTreeSet<u128>,
    pub hover: Option<HoverLook>,
}
#[derive(Clone)]
pub(super) struct HoverLook {
    pub photo: PhotoId,
    pub key: String,
    pub label: String,
    pub settings: Arc<DevelopSettings>,
}
impl ImagesView {
    pub(super) fn variant_thumbnail(
        &mut self,
        settings: Arc<DevelopSettings>,
        cx: &mut Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        let id = self.editor.session.active()?;
        let photo = self.editor.session.catalog.photo(id)?;
        let key = lightcraft_engine::Session::variant_key(photo, &settings, 160).0;
        if let Some(image) = self.variants.images.get(&key) {
            return Some(image.clone());
        }
        if self.variants.pending.len() >= 2
            || self.variants.pending.contains(&key)
            || self.variants.failed.contains(&key)
        {
            return None;
        }
        self.variants.pending.insert(key);
        let catalog = self.editor.session.catalog.clone();
        let task = ImagesEditor::work(move || {
            let mut session = ImagesEditor::native_session();
            session.catalog = catalog;
            session.media.set_budget(32 * 1024 * 1024);
            let pixels = session
                .variant_job(id, &settings, 160)
                .ok_or("The version photo is no longer available")?
                .run()
                .rendered?
                .image;
            let mut rgba = image::RgbaImage::from_raw(
                pixels.width as u32,
                pixels.height as u32,
                pixels.data.into_iter().flatten().collect(),
            )
            .ok_or("Invalid variant dimensions")?;
            for pixel in rgba.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.variants.pending.remove(&key);
                match result {
                    Ok(image) => {
                        if this.variants.images.len() >= 128 {
                            this.variants.images.clear();
                        }
                        this.variants.images.insert(key, image);
                    }
                    Err(error) => {
                        if this.variants.failed.len() >= 128 {
                            this.variants.failed.clear();
                        }
                        this.variants.failed.insert(key);
                        this.status = error;
                    }
                }
                cx.notify();
            });
        })
        .detach();
        None
    }
    pub(super) fn hover_look(
        &mut self,
        key: String,
        label: String,
        settings: Arc<DevelopSettings>,
        over: bool,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.processing {
            return;
        }
        let Some(photo) = self.editor.session.active() else {
            return;
        };
        if over {
            if self.variants.hover.as_ref().is_some_and(|look| {
                look.photo == photo && look.key == key && look.settings == settings
            }) {
                return;
            }
            self.variants.hover = Some(HoverLook {
                photo,
                key,
                label,
                settings,
            });
        } else if self
            .variants
            .hover
            .as_ref()
            .is_some_and(|look| look.key == key)
        {
            self.variants.hover = None;
        } else {
            return;
        }
        self.refresh(cx);
        cx.notify();
    }
    pub(super) fn hovered_settings(&self) -> Option<Arc<DevelopSettings>> {
        self.variants
            .hover
            .as_ref()
            .filter(|look| Some(look.photo) == self.editor.session.active())
            .map(|look| look.settings.clone())
    }
}
