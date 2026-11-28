// Original slide-show animated-picture controls; mounted with the GIF playback slice.
impl SlideShow {
    fn tick_gifs(&mut self, cx: &mut Context<Self>) {
        if self.busy || !self.media_visible || self.state.ended || self.blank.is_some() {
            return;
        }
        let frames = self.media.borrow_mut().gifs(
            &self.doc,
            self.state.slide,
            super::slides_media_now(),
            &self.gif_paused,
        );
        let buttons_changed = frames
            .iter()
            .map(|g| (g.id, g.paused))
            .ne(self.gifs.iter().map(|g| (g.id, g.paused)));
        let key = frames.iter().map(|g| (g.id, g.frame)).collect::<Vec<_>>();
        if key != self.gif_key {
            self.gif_key = key;
            self.gif_times = frames.iter().map(|g| (g.id, g.t)).collect();
            self.rendered = None;
            self.generation = self.generation.wrapping_add(1);
            cx.notify();
        }
        self.gifs = frames;
        if buttons_changed {
            cx.notify();
        }
    }

    fn toggle_gif_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        if self.pen || self.state.ended || self.blank.is_some() {
            return false;
        }
        let fit = self.bounds.get();
        let scale = f32::from(fit.size.width) / self.doc.slide_size.width.max(1.) as f32;
        let id = self
            .gifs
            .iter()
            .rev()
            .find(|g| {
                let rect = Bounds::new(
                    fit.origin + point(px(g.rect.x as f32 * scale), px(g.rect.y as f32 * scale)),
                    size(px(g.rect.w as f32 * scale), px(g.rect.h as f32 * scale)),
                );
                super::slides_gif_button_bounds(rect).contains(&position)
            })
            .map(|g| g.id);
        let Some(id) = id else {
            return false;
        };
        if !self.gif_paused.remove(&id) {
            self.gif_paused.insert(id);
        }
        self.tick_gifs(cx);
        cx.notify();
        true
    }
}
