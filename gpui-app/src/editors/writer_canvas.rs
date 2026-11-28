//! Native document input maps directly to the retained Writer engine selection.
use super::{EditorView, Engine};
use gpui::*;
use serde_json::json;
use std::ops::Range;

#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(no_json)]
pub struct WriterKey {
    pub id: String,
    pub extend: bool,
}
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        WriterKey {
            id: "canvas.cancel".into(),
            extend: false,
        },
        Some("WriterDialog"),
    )]);
    for (key, id, extend) in [
        ("backspace", "text.backspace", false),
        ("delete", "text.delete", false),
        ("enter", "text.newParagraph", false),
        ("shift-enter", "text.lineBreak", false),
        ("escape", "canvas.cancel", false),
        ("tab", "text.tab", false),
        ("shift-tab", "text.backTab", false),
        ("left", "caret.left", false),
        ("right", "caret.right", false),
        ("up", "caret.up", false),
        ("down", "caret.down", false),
        ("pageup", "caret.pageUp", false),
        ("pagedown", "caret.pageDown", false),
        ("shift-left", "caret.left", true),
        ("shift-right", "caret.right", true),
        ("shift-up", "caret.up", true),
        ("shift-down", "caret.down", true),
        ("cmd-left", "caret.home", false),
        ("cmd-right", "caret.end", false),
        ("cmd-a", "select.all", false),
        ("cmd-c", "edit.copy", false),
        ("cmd-x", "edit.cut", false),
        ("cmd-v", "edit.paste", false),
        ("cmd-b", "format.bold", false),
        ("cmd-i", "format.italic", false),
        ("cmd-u", "format.underline", false),
        ("cmd-f", "edit.find", false),
        ("cmd-f9", "insert.field", false),
        ("cmd-h", "edit.replace", false),
        ("cmd-g", "edit.findNext", false),
        ("cmd-shift-g", "edit.findPrevious", false),
        ("f3", "edit.findNext", false),
    ] {
        cx.bind_keys([KeyBinding::new(
            key,
            WriterKey {
                id: id.into(),
                extend,
            },
            Some("WriterCanvas && !PolymathTextInput && !WriterDialog"),
        )]);
    }
}
fn byte(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (index, ch) in text.char_indices() {
        if units >= offset {
            return index;
        }
        units += ch.len_utf16();
    }
    text.len()
}
fn units(text: &str, offset: usize) -> usize {
    text.char_indices()
        .take_while(|(index, _)| *index < offset)
        .map(|(_, c)| c.len_utf16())
        .sum()
}
impl EditorView {
    fn writer_page_point(&self, position: Point<Pixels>) -> Option<[f32; 2]> {
        let page = self.writer_layout.as_ref()?.pages.get(self.page)?;
        let bounds = self.writer_bounds.get();
        let scale = f32::from(bounds.size.width) / page.w;
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        Some([
            (f32::from(position.x - bounds.left()) / scale).clamp(0.0, page.w),
            (f32::from(position.y - bounds.top()) / scale).clamp(0.0, page.h),
        ])
    }
    pub(super) fn writer_pointer(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        use wordcraft_engine::cmd::draw::DrawMode;
        let Engine::Writer(e) = &self.engine else {
            return;
        };
        if e.session.view.read_mode {
            self.writer_hit(position, extend, cx);
            return;
        }
        match e.session.view.draw.mode {
            DrawMode::Pen(_) => {
                if let Some(point) = self.writer_page_point(position) {
                    if self.writer_ink.len() < 5000
                        && self
                            .writer_ink
                            .last()
                            .is_none_or(|p| (p[0] - point[0]).hypot(p[1] - point[1]) >= 0.5)
                    {
                        self.writer_ink.push(point);
                        cx.notify();
                    }
                }
            }
            DrawMode::Eraser => {
                if let Some([x, y]) = self.writer_page_point(position) {
                    if let Engine::Writer(e) = &mut self.engine {
                        if e.command("draw.erase", json!({"page":self.page,"x":x,"y":y}))
                            .is_ok()
                        {
                            self.render_document(cx);
                            cx.notify();
                        }
                    }
                }
            }
            DrawMode::Select => self.writer_hit(position, extend, cx),
        }
    }
    pub(super) fn writer_pointer_up(&mut self, cx: &mut Context<Self>) {
        if matches!(&self.engine, Engine::Writer(editor) if editor.session.view.read_mode) {
            self.writer_drag = false;
            self.writer_ink.clear();
            return;
        }
        if self.writer_object_up(cx) {
            return;
        }
        self.writer_drag = false;
        if !self.writer_ink.is_empty() {
            let points = std::mem::take(&mut self.writer_ink);
            self.command("draw.stroke", json!({"page":self.page,"points":points}), cx);
        } else if matches!(&self.engine, Engine::Writer(e) if e.session.painter.is_some() && !e.session.sel.is_collapsed())
        {
            self.command("edit.pasteFormat", json!({}), cx);
        }
    }
    fn paragraph_text(&self) -> String {
        if self.writer_in_equation() {
            return self
                .writer_math_mark
                .as_ref()
                .map(|mark| mark.text.clone())
                .unwrap_or_default();
        }
        match &self.engine {
            Engine::Slides(_) => self.slides_input_text(),
            Engine::Writer(e) => e
                .session
                .doc
                .para_at(&e.session.sel.focus)
                .map(|p| p.text.to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }
    pub(super) fn writer_key(&mut self, key: &WriterKey, cx: &mut Context<Self>) {
        if self.writer_equation_key(key, cx) {
            return;
        }
        if key.id == "canvas.cancel" {
            self.writer_object_drag = None;
            self.writer_drag = false;
            self.writer_ink.clear();
            cx.notify();
            return;
        }
        if let Engine::Writer(e) = &self.engine {
            if e.session.view.read_mode
                && !key.id.starts_with("caret.")
                && !key.id.starts_with("select.")
                && key.id != "edit.copy"
            {
                self.status = "Switch to Print Layout to edit this document".into();
                cx.notify();
                return;
            }
        }
        if self.writer_object_key(&key.id, key.extend, cx) {
            return;
        }
        let mut params = json!({"extend":key.extend});
        if key.id == "edit.paste" {
            if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text()) {
                params = json!({"text":text});
            }
        }
        self.command(&key.id, params, cx);
        if matches!(key.id.as_str(), "edit.copy" | "edit.cut") {
            if let Engine::Writer(e) = &self.engine {
                cx.write_to_clipboard(ClipboardItem::new_string(e.session.clipboard_text.clone()));
            }
        }
        self.focus_revision = self.focus_revision.wrapping_add(1);
    }
    pub(super) fn writer_hit(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        self.writer_equation_unmark(cx);
        if self.writer_math_mark.is_some() {
            return;
        }
        let Some(layout) = self.writer_layout.as_ref() else {
            return;
        };
        let bounds = self.writer_bounds.get();
        let Some(page) = layout.pages.get(self.page) else {
            return;
        };
        let scale = f32::from(bounds.size.width) / page.w;
        let x = f32::from(position.x - bounds.origin.x) / scale;
        let y = f32::from(position.y - bounds.origin.y) / scale;
        let hit_story = layout
            .story_at(self.page, x, y)
            .unwrap_or(wordcraft_engine::doc::StoryRef::Body);
        let story = match &self.engine {
            Engine::Writer(editor) => match editor.session.sel.focus.story {
                wordcraft_engine::doc::StoryRef::Part(id)
                    if editor.session.doc.parts.get(&id).is_some_and(|part| {
                        matches!(
                            part.kind,
                            wordcraft_engine::doc::PartKind::Header
                                | wordcraft_engine::doc::PartKind::Footer
                        )
                    }) =>
                {
                    editor.session.sel.focus.story
                }
                _ => hit_story,
            },
            _ => hit_story,
        };
        let Some(pos) = layout.hit(self.page, x, y, story) else {
            return;
        };
        if let Engine::Writer(e) = &mut self.engine {
            let anchor = if extend {
                e.session.sel.anchor.clone()
            } else {
                pos.clone()
            };
            e.session.page_hint = self.page;
            if let Err(error) = e.select(anchor, pos) {
                self.status = error;
            }
        }
        self.focus_revision = self.focus_revision.wrapping_add(1);
        cx.notify();
    }
}
impl EntityInputHandler for EditorView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text = self.paragraph_text();
        let range = byte(&text, range.start)..byte(&text, range.end);
        *actual = Some(units(&text, range.start)..units(&text, range.end));
        Some(text[range].into())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if self.writer_in_equation() {
            return Some(UTF16Selection {
                range: self
                    .writer_math_mark
                    .as_ref()
                    .map(|mark| mark.selected.clone())
                    .unwrap_or(0..0),
                reversed: false,
            });
        }
        if matches!(self.engine, Engine::Sheets(_)) {
            return Some(UTF16Selection {
                range: 0..0,
                reversed: false,
            });
        }
        if matches!(self.engine, Engine::Slides(_)) {
            let text = self.slides_input_text();
            let (range, reversed) = self.slides_input_selection()?;
            return Some(UTF16Selection {
                range: units(&text, range.start)..units(&text, range.end),
                reversed,
            });
        }
        let Engine::Writer(e) = &self.engine else {
            return None;
        };
        let text = self.paragraph_text();
        let a = if e.session.sel.anchor.path == e.session.sel.focus.path {
            e.session.sel.anchor.off
        } else {
            0
        };
        let b = e.session.sel.focus.off;
        Some(UTF16Selection {
            range: units(&text, a.min(b))..units(&text, a.max(b)),
            reversed: a > b,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        if self.writer_in_equation() {
            return self
                .writer_math_mark
                .as_ref()
                .map(|mark| 0..mark.text.encode_utf16().count());
        }
        let text = self.paragraph_text();
        self.writer_marked
            .as_ref()
            .map(|r| units(&text, r.start)..units(&text, r.end))
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.writer_equation_unmark(cx) {
            return;
        }
        self.writer_marked = None;
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.engine, Engine::Sheets(_)) {
            self.sheet_input_replace(range, text, window, cx);
            return;
        }
        if matches!(self.engine, Engine::Slides(_)) {
            self.slides_input_replace(range, text, cx);
            return;
        }
        if matches!(&self.engine, Engine::Writer(e) if e.session.view.read_mode) {
            return;
        }
        if self.writer_equation_insert(text, cx) {
            return;
        }
        self.enter_writer_text_box(cx);
        let old = self.paragraph_text();
        let range = range
            .map(|r| byte(&old, r.start)..byte(&old, r.end))
            .or(self.writer_marked.take());
        if let Engine::Writer(e) = &mut self.engine {
            if let Some(range) = range {
                let mut a = e.session.sel.focus.clone();
                let mut b = a.clone();
                a.off = range.start;
                b.off = range.end;
                if let Err(error) = e.select(a, b) {
                    self.status = error;
                    return;
                }
            }
            if let Err(error) = e.insert(text) {
                self.status = error;
                return;
            }
        }
        self.focus_revision = self.focus_revision.wrapping_add(1);
        self.render_document(cx);
        cx.notify();
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.engine, Engine::Sheets(_)) {
            self.sheet_input_mark(range, text, selected, window, cx);
            return;
        }
        if matches!(self.engine, Engine::Slides(_)) {
            self.slides_input_mark(range, text, selected, cx);
            return;
        }
        if matches!(&self.engine, Engine::Writer(e) if e.session.view.read_mode) {
            return;
        }
        if self.writer_equation_mark(text, selected.clone(), cx) {
            return;
        }
        let old = self.paragraph_text();
        let start = range
            .as_ref()
            .map(|r| byte(&old, r.start))
            .or_else(|| self.writer_marked.as_ref().map(|r| r.start))
            .unwrap_or_else(|| match &self.engine {
                Engine::Writer(e) => e.session.sel.ordered().0.off,
                _ => 0,
            });
        self.replace_text_in_range(range, text, window, cx);
        self.writer_marked = (!text.is_empty()).then_some(start..start + text.len());
        if let (Some(range), Engine::Writer(e)) = (selected, &mut self.engine) {
            let mut a = e.session.sel.focus.clone();
            let mut b = a.clone();
            a.off = start + byte(text, range.start);
            b.off = start + byte(text, range.end);
            let _ = e.select(a, b);
        }
        cx.notify();
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if matches!(self.engine, Engine::Sheets(_)) {
            return Some(self.sheet_input_bounds());
        }
        if matches!(self.engine, Engine::Slides(_)) {
            return self.slides_input_bounds(range);
        }
        let Engine::Writer(e) = &self.engine else {
            return None;
        };
        let text = self.paragraph_text();
        let mut pos = e.session.sel.focus.clone();
        pos.off = byte(&text, range.start);
        let layout = self.writer_layout.as_ref()?;
        let caret = self
            .writer_equation_caret()
            .or_else(|| layout.caret_on(&pos, self.page))?;
        let page = layout.pages.get(self.page)?;
        let b = self.writer_bounds.get();
        let scale = f32::from(b.size.width) / page.w;
        Some(Bounds::new(
            point(
                b.left() + px(caret.x * scale),
                b.top() + px(caret.top * scale),
            ),
            size(px(2.0), px(caret.height * scale)),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        if matches!(self.engine, Engine::Slides(_)) {
            return self.slides_input_hit(p);
        }
        if self.writer_in_equation() {
            return Some(
                self.writer_math_mark
                    .as_ref()
                    .map(|mark| mark.text.encode_utf16().count())
                    .unwrap_or(0),
            );
        }
        let layout = self.writer_layout.as_ref()?;
        let page = layout.pages.get(self.page)?;
        let b = self.writer_bounds.get();
        let scale = f32::from(b.size.width) / page.w;
        let story = match &self.engine {
            Engine::Writer(editor) => editor.session.sel.focus.story,
            _ => wordcraft_engine::doc::StoryRef::Body,
        };
        let pos = layout.hit(
            self.page,
            f32::from(p.x - b.left()) / scale,
            f32::from(p.y - b.top()) / scale,
            story,
        )?;
        let Engine::Writer(e) = &self.engine else {
            return None;
        };
        let text = e.session.doc.para_at(&pos)?.text.as_str();
        Some(units(text, pos.off))
    }
}
