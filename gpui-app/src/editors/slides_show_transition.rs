//! Retained transition snapshots; the original animation engine supplies all geometry.
use super::*;

#[derive(Clone)]
pub(super) struct Transition {
    pub from: Option<usize>,
    pub old: Option<Arc<render::Image>>,
    pub new: Option<Arc<render::Image>>,
    pub new_step: Option<usize>,
    pub kind: String,
    pub option: String,
    pub duration: Duration,
    pub start: Option<Instant>,
}
impl Transition {
    pub fn new(
        doc: &Presentation,
        index: usize,
        from: Option<usize>,
        old: Option<Arc<render::Image>>,
    ) -> Option<Self> {
        if doc.show.without_animation {
            return None;
        }
        let transition = doc.slides.get(index)?.transition.as_ref()?;
        if transition.kind == "none" || transition.duration_ms == 0 {
            return None;
        }
        Some(Self {
            from,
            old,
            new: None,
            new_step: None,
            kind: transition.kind.clone(),
            option: transition.option.clone(),
            duration: Duration::from_millis(u64::from(transition.duration_ms)),
            start: None,
        })
    }
    pub fn progress(&self) -> f64 {
        self.start
            .map(|start| {
                (start.elapsed().as_secs_f64() / self.duration.as_secs_f64().max(0.001))
                    .clamp(0., 1.)
            })
            .unwrap_or(0.)
    }
    pub fn render(
        &self,
        doc: &Presentation,
        index: usize,
        new: &render::Image,
        progress: f64,
        timeline: &deckcraft_anim::Timeline,
        gif_times: &[(deckcraft_engine::model::ShapeId, f64)],
    ) -> render::Image {
        if self.kind == "morph" {
            if let Some((from, a, b)) = self
                .from
                .and_then(|from| Some((from, doc.slides.get(from)?, doc.slides.get(index)?)))
            {
                let hidden = |id| {
                    let state = timeline.state(id, None, 0, 0.);
                    !state.visible || state.opacity <= 0.
                };
                let frame = deckcraft_anim::morph_frame(doc, a, b, progress, &hidden);
                let state = |id| ShapeState {
                    opacity: frame.opacity_of(id),
                    ..Default::default()
                };
                let text = frame
                    .text
                    .iter()
                    .map(|x| render::TextMorph {
                        old: x.old,
                        new: x.new,
                        from: x.from,
                        to: x.to,
                        chars: x.chars,
                        t: frame.mix,
                    })
                    .collect::<Vec<_>>();
                let paths = frame
                    .paths
                    .iter()
                    .map(|x| render::PathMorph {
                        id: x.id,
                        from: x.from.clone(),
                        from_box: x.from_box,
                        to_box: x.to_box,
                        t: frame.mix,
                    })
                    .collect::<Vec<_>>();
                return render::render_blend(
                    doc,
                    from,
                    index,
                    frame.mix,
                    &frame.shapes,
                    &text,
                    &paths,
                    &RenderOpts {
                        scale: f64::from(new.width) / doc.slide_size.width.max(1.),
                        size: Some((new.width, new.height)),
                        state: Some(&state),
                        gif_times,
                        ..Default::default()
                    },
                );
            }
        }
        transition_compositor::compose(self.old.as_deref(), new, &self.kind, &self.option, progress)
            .unwrap_or_else(|| new.clone())
    }
}
