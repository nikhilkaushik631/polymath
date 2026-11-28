//! Writer equation input stays in the engine's structured-math editing session.
use super::{EditorView, Engine, writer_canvas::WriterKey};
use gpui::*;
use serde_json::json;
use std::ops::Range;

pub(super) struct Composition {
    pub text: String,
    pub selected: Range<usize>,
}
impl EditorView {
    pub(super) fn writer_in_equation(&self) -> bool {
        matches!(&self.engine,Engine::Writer(e) if e.session.math.is_some())
    }
    pub(super) fn writer_equation_key(&mut self, key: &WriterKey, cx: &mut Context<Self>) -> bool {
        if !self.writer_in_equation() {
            return false;
        }
        if matches!(&self.engine, Engine::Writer(e) if e.session.view.read_mode) {
            return false;
        }
        if key.id != "canvas.cancel" && self.writer_math_mark.is_some() {
            self.writer_equation_unmark(cx);
            if self.writer_math_mark.is_some() {
                return true;
            }
        }
        let (id, params) = match key.id.as_str() {
            "caret.left" => ("equation.move", json!({"dir":"left"})),
            "caret.right" => ("equation.move", json!({"dir":"right"})),
            "caret.up" => ("equation.move", json!({"dir":"up"})),
            "caret.down" => ("equation.move", json!({"dir":"down"})),
            "caret.home" => ("equation.move", json!({"dir":"home"})),
            "caret.end" => ("equation.move", json!({"dir":"end"})),
            "text.tab" | "text.backTab" => (
                "equation.move",
                json!({"dir":if key.id == "text.backTab" {"prev"}else{"next"}}),
            ),
            "text.backspace" => ("equation.backspace", json!({})),
            "text.delete" => ("equation.delete", json!({})),
            "text.newParagraph" => ("equation.enter", json!({})),
            "canvas.cancel" => ("equation.exit", json!({})),
            "edit.paste" => {
                let text = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .unwrap_or_default();
                ("equation.type", json!({"text":text}))
            }
            _ => return false,
        };
        self.writer_math_mark = None;
        self.command(id, params, cx);
        true
    }
    pub(super) fn writer_equation_insert(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        if !self.writer_in_equation() {
            return false;
        }
        self.writer_math_mark = None;
        if let Err(error) = self.execute("equation.type", json!({"text":text}), cx) {
            self.status = error;
            let end = text.encode_utf16().count();
            self.writer_math_mark = Some(Composition {
                text: text.to_owned(),
                selected: end..end,
            });
        } else {
            self.status.clear();
        }
        cx.notify();
        true
    }
    pub(super) fn writer_equation_mark(
        &mut self,
        text: &str,
        selected: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.writer_in_equation() {
            return false;
        }
        let length = text.encode_utf16().count();
        let selected = selected.unwrap_or(length..length);
        self.writer_math_mark = Some(Composition {
            text: text.to_owned(),
            selected: selected.start.min(length)..selected.end.min(length),
        });
        cx.notify();
        true
    }
    pub(super) fn writer_equation_unmark(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.writer_in_equation() {
            self.writer_math_mark = None;
            return false;
        }
        if let Some(mark) = self.writer_math_mark.take() {
            if let Err(error) = self.execute("equation.type", json!({"text":&mark.text}), cx) {
                self.status = error;
                self.writer_math_mark = Some(mark);
            } else {
                self.status.clear();
            }
            cx.notify();
        }
        true
    }
    pub(super) fn writer_equation_caret(&self) -> Option<wordcraft_engine::layout::hit::Caret> {
        let Engine::Writer(editor) = &self.engine else {
            return None;
        };
        let math = editor.session.math.as_ref()?;
        let layout = self.writer_layout.as_ref()?;
        let (page, x, baseline, shape) = layout.equation_geom(&math.at, self.page)?;
        let slot = shape.slot(&math.pos.path, math.pos.off)?;
        Some(wordcraft_engine::layout::hit::Caret {
            page,
            x: x + slot.x,
            top: baseline - slot.y - slot.a,
            height: slot.a + slot.d,
            width: 0.0,
        })
    }
    pub(super) fn writer_equation_pointer(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        self.writer_equation_unmark(cx);
        if self.writer_math_mark.is_some() {
            return true;
        }
        let Some(layout) = self.writer_layout.as_ref() else {
            return false;
        };
        let Some(page) = layout.pages.get(self.page) else {
            return false;
        };
        let bounds = self.writer_bounds.get();
        let scale = f32::from(bounds.size.width) / page.w;
        if !scale.is_finite() || scale <= 0.0 {
            return false;
        }
        let (x, y) = (
            f32::from(position.x - bounds.left()) / scale,
            f32::from(position.y - bounds.top()) / scale,
        );
        let story = layout
            .story_at(self.page, x, y)
            .unwrap_or(wordcraft_engine::doc::StoryRef::Body);
        let Some((at, inside)) = layout.equation_hit(self.page, x, y, story) else {
            return false;
        };
        if let Engine::Writer(editor) = &mut self.engine {
            editor.session.sel = wordcraft_engine::Selection::caret(at);
        }
        self.writer_math_mark = None;
        self.command("equation.edit", json!({"pos":inside}), cx);
        true
    }
    pub(super) fn writer_header_double_click(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        if matches!(&self.engine, Engine::Writer(editor) if editor.session.view.read_mode) {
            return false;
        }
        let Some(layout) = self.writer_layout.as_ref() else {
            return false;
        };
        let Some(page) = layout.pages.get(self.page) else {
            return false;
        };
        let bounds = self.writer_bounds.get();
        let scale = f32::from(bounds.size.width) / page.w;
        if !scale.is_finite() || scale <= 0.0 {
            return false;
        }
        let y = f32::from(position.y - bounds.top()) / scale;
        let Engine::Writer(editor) = &self.engine else {
            return false;
        };
        let story = editor.session.sel.focus.story;
        if let Some((_, header)) = layout.header_footer_at(self.page, y) {
            if story == wordcraft_engine::doc::StoryRef::Body {
                self.command(
                    if header {
                        "insert.editHeader"
                    } else {
                        "insert.editFooter"
                    },
                    json!({}),
                    cx,
                );
                self.writer_hit(position, false, cx);
                self.writer_drag = false;
                return true;
            }
        } else if let wordcraft_engine::doc::StoryRef::Part(part) = story {
            if editor.session.doc.parts.get(&part).is_some_and(|p| {
                matches!(
                    p.kind,
                    wordcraft_engine::doc::PartKind::Header
                        | wordcraft_engine::doc::PartKind::Footer
                )
            }) {
                self.command("insert.closeHeader", json!({}), cx);
                self.writer_hit(position, false, cx);
                return true;
            }
        }
        false
    }
}
