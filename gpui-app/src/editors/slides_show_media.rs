use super::super::slides_media_host::{self, MediaHost, Owner};
impl SlideShow {
    pub fn set_media_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.media_visible = visible;
        if !visible {
            self.media
                .borrow_mut()
                .set_output(Some(crate::media::audio_output()));
            self.media_slide = None;
        }
        cx.notify();
    }
    fn tick_media(&mut self, cx: &mut Context<Self>) {
        if !self.media_visible {
            return;
        }
        let current = (!self.state.ended).then_some(self.state.slide);
        let mut host = self.media.borrow_mut();
        if self.media_slide != current {
            self.media_slide = current;
            let keep = if current.is_some() {
                host.ids()
                    .into_iter()
                    .filter(|id| {
                        slides_media_host::find_clip(&self.doc, *id)
                            .is_some_and(|clip| clip.play_across_slides)
                    })
                    .collect::<Vec<_>>()
            } else {
                vec![]
            };
            for id in host.ids() {
                if !keep.contains(&id) {
                    host.stop(id);
                }
            }
            if let Some(index) = current {
                for (id, _, clip) in slides_media_host::slide_media(&self.doc, index) {
                    if clip.autoplay && !keep.contains(&id) {
                        host.play(&self.doc, id, &clip, None, Owner::Show);
                    }
                }
            }
        }
        let active = host.tick_status(super::slides_media_now(), &mut self.media_status);
        let hidden = slides_media_host::slide_media(&self.doc, self.state.slide)
            .into_iter()
            .filter(|(id, _, clip)| {
                clip.hide_while_not_playing
                    && !host
                        .status(*id)
                        .is_some_and(|s| s.state != deckcraft_media::PlayState::Ended)
            })
            .map(|(id, _, _)| id)
            .collect::<Vec<_>>();
        if hidden != self.hidden_media {
            self.hidden_media = hidden;
            self.rendered = None;
            self.generation = self.generation.wrapping_add(1);
        }
        if active {
            cx.notify();
        }
    }
    fn toggle_media_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        if self.state.ended || self.blank.is_some() {
            return false;
        }
        let bounds = self.bounds.get();
        let k = f32::from(bounds.size.width) / self.doc.slide_size.width.max(1.) as f32;
        for (id, x, clip) in slides_media_host::slide_media(&self.doc, self.state.slide)
            .into_iter()
            .rev()
        {
            let rect = Bounds::new(
                bounds.origin + point(px(x.x as f32 * k), px(x.y as f32 * k)),
                size(px(x.w as f32 * k), px(x.h as f32 * k)),
            );
            if rect.contains(&position) {
                self.media
                    .borrow_mut()
                    .toggle(&self.doc, id, &clip, Owner::Show);
                self.tick_media(cx);
                cx.notify();
                return true;
            }
        }
        false
    }
    fn media_frames(&self) -> Vec<(deckcraft_engine::geom::Xfrm, Arc<RenderImage>)> {
        let host = self.media.borrow();
        slides_media_host::slide_media(&self.doc, self.state.slide)
            .into_iter()
            .filter_map(|(id, mut rect, clip)| {
                let texture = host.texture(id)?.clone();
                if clip.full_screen && host.is_playing(id) {
                    rect.x = 0.;
                    rect.y = 0.;
                    rect.w = self.doc.slide_size.width;
                    rect.h = self.doc.slide_size.height;
                }
                Some((rect, texture))
            })
            .collect()
    }
}
