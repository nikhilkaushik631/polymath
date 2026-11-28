//! GPUI IME offsets for the presentation engine's paragraph/character positions.
use super::{EditorView, Engine};
use gpui::*;
use serde_json::json;
use std::ops::Range;

fn byte_offset(text: &str, pos: (usize, usize)) -> usize {
    let mut offset = 0;
    for (index, line) in text.split('\n').enumerate() {
        if index == pos.0 {
            return offset
                + line
                    .char_indices()
                    .nth(pos.1)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
        }
        offset += line.len() + 1;
    }
    text.len()
}
fn position(text: &str, offset: usize) -> (usize, usize) {
    let mut start = 0;
    for (index, line) in text.split('\n').enumerate() {
        if offset <= start + line.len() {
            return (
                index,
                line.char_indices()
                    .take_while(|(i, _)| start + i < offset)
                    .count(),
            );
        }
        start += line.len() + 1;
    }
    let count = text.split('\n').count();
    (
        count.saturating_sub(1),
        text.rsplit('\n').next().unwrap_or("").chars().count(),
    )
}
fn from_utf16(text: &str, offset: usize) -> usize {
    let mut count = 0;
    for (index, ch) in text.char_indices() {
        if count >= offset {
            return index;
        }
        count += ch.len_utf16();
    }
    text.len()
}
impl EditorView {
    pub(super) fn slides_input_text(&self) -> String {
        let Engine::Slides(e) = &self.engine else {
            return String::new();
        };
        e.session
            .active()
            .and_then(|d| {
                d.selection
                    .text
                    .as_ref()
                    .and_then(|t| deckcraft_engine::cmd::text::body_of(d, t))
            })
            .map(|b| b.text())
            .unwrap_or_default()
    }
    pub(super) fn slides_input_selection(&self) -> Option<(Range<usize>, bool)> {
        let Engine::Slides(e) = &self.engine else {
            return None;
        };
        let t = e.session.active()?.selection.text.as_ref()?;
        let text = self.slides_input_text();
        let a = byte_offset(&text, t.anchor);
        let b = byte_offset(&text, t.caret);
        Some((a.min(b)..a.max(b), a > b))
    }
    pub(super) fn slides_input_replace(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let old = self.slides_input_text();
        let range = range
            .map(|r| from_utf16(&old, r.start)..from_utf16(&old, r.end))
            .or(self.writer_marked.take());
        let Engine::Slides(e) = &mut self.engine else {
            return false;
        };
        let result = (|| {
            if e.session
                .active()
                .is_some_and(|d| d.selection.text.is_none())
            {
                e.command(
                    "text.edit",
                    json!({"id":self.shape.ok_or("Select a text object first")?,"end":true}),
                )?;
            }
            if let Some(range) = range {
                e.command(
                    "text.select",
                    json!({"anchor":position(&old,range.start),"caret":position(&old,range.end)}),
                )?;
            }
            e.command("text.insert", json!({"text":text}))?;
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            self.status = error;
            cx.notify();
            return false;
        }
        self.focus_revision = self.focus_revision.wrapping_add(1);
        self.refresh_input(cx);
        self.render_document(cx);
        cx.notify();
        true
    }
    pub(super) fn slides_input_mark(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) {
        let old = self.slides_input_text();
        let start = range
            .as_ref()
            .map(|r| from_utf16(&old, r.start))
            .or_else(|| self.writer_marked.as_ref().map(|r| r.start))
            .or_else(|| self.slides_input_selection().map(|(r, _)| r.start))
            .unwrap_or(0);
        if !self.slides_input_replace(range, text, cx) {
            return;
        }
        self.writer_marked = (!text.is_empty()).then_some(start..start + text.len());
        let current = self.slides_input_text();
        if let (Some(range), Engine::Slides(e)) = (selected, &mut self.engine) {
            let a = position(&current, start + from_utf16(text, range.start));
            let b = position(&current, start + from_utf16(text, range.end));
            if let Err(error) = e.command("text.select", json!({"anchor":a,"caret":b})) {
                self.status = error;
            }
        }
        cx.notify();
    }
    pub(super) fn slides_input_bounds(&self, range: Range<usize>) -> Option<Bounds<Pixels>> {
        let Engine::Slides(e) = &self.engine else {
            return None;
        };
        let d = e.session.active()?;
        let t = d.selection.text.as_ref()?;
        let layout = deckcraft_engine::cmd::text::layout_for(d, t)?;
        let offset = from_utf16(&self.slides_input_text(), range.start);
        let (paragraph, ch) = position(&self.slides_input_text(), offset);
        let mut at = layout.hit(deckcraft_engine::geom::Point::new(0.0, 0.0));
        at.para = paragraph;
        at.ch = ch;
        let (x, top, bottom) = layout.caret(at)?;
        let shape = d.shape(t.shape)?;
        let xfrm = deckcraft_engine::cmd::xfrm_of(&d.doc, &d.selection, shape);
        let text_rect = deckcraft_engine::render::shape_geometry(shape, xfrm.w, xfrm.h).text_rect;
        let transform =
            deckcraft_engine::render::text_transform(xfrm.affine(), text_rect, layout.rotation);
        let a = transform * deckcraft_engine::geom::Point::new(x, top);
        let b = transform * deckcraft_engine::geom::Point::new(x, bottom);
        let scale = f32::from(self.slides_bounds.size.width) / d.doc.slide_size.width as f32;
        Some(Bounds::new(
            point(
                self.slides_bounds.left() + px(a.x.min(b.x) as f32 * scale),
                self.slides_bounds.top() + px(a.y.min(b.y) as f32 * scale),
            ),
            size(
                px(((a.x - b.x).abs() as f32 * scale).max(2.0)),
                px(((a.y - b.y).abs() as f32 * scale).max(2.0)),
            ),
        ))
    }
    pub(super) fn slides_input_hit(&self, p: Point<Pixels>) -> Option<usize> {
        let Engine::Slides(e) = &self.engine else {
            return None;
        };
        let d = e.session.active()?;
        let t = d.selection.text.as_ref()?;
        let layout = deckcraft_engine::cmd::text::layout_for(d, t)?;
        let shape = d.shape(t.shape)?;
        let xfrm = deckcraft_engine::cmd::xfrm_of(&d.doc, &d.selection, shape);
        let text_rect = deckcraft_engine::render::shape_geometry(shape, xfrm.w, xfrm.h).text_rect;
        let transform =
            deckcraft_engine::render::text_transform(xfrm.affine(), text_rect, layout.rotation);
        let scale = f32::from(self.slides_bounds.size.width) / d.doc.slide_size.width as f32;
        if scale <= 0.0 {
            return None;
        }
        let local = transform.inverse()
            * deckcraft_engine::geom::Point::new(
                (f32::from(p.x - self.slides_bounds.left()) / scale) as f64,
                (f32::from(p.y - self.slides_bounds.top()) / scale) as f64,
            );
        let pos = layout.hit(local);
        let text = self.slides_input_text();
        Some(
            text[..byte_offset(&text, (pos.para, pos.ch))]
                .encode_utf16()
                .count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{byte_offset, from_utf16, position};
    #[::core::prelude::v1::test]
    fn presentation_input_positions_preserve_unicode_paragraph_boundaries() {
        let text = "A😀\nनमस्ते\n終";
        for (byte, _) in text
            .char_indices()
            .chain(std::iter::once((text.len(), '\0')))
        {
            assert_eq!(byte_offset(text, position(text, byte)), byte);
            assert_eq!(from_utf16(text, text[..byte].encode_utf16().count()), byte);
        }
    }
}
