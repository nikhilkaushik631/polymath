//! Wrapped native text input; single-line inputs keep their existing renderer.
use super::*;
use gpui::{TextAlign, WrappedLine};

#[derive(Clone)]
pub(super) struct WrappedInput {
    lines: Vec<WrappedLine>,
    starts: Vec<usize>,
    tops: Vec<Pixels>,
    pub(super) line_height: Pixels,
    pub(super) height: Pixels,
    len: usize,
}
impl WrappedInput {
    pub(super) fn position(&self, index: usize) -> Option<Point<Pixels>> {
        for (i, line) in self.lines.iter().enumerate() {
            let start = self.starts[i];
            if index <= start + line.len() {
                let at = line
                    .position_for_index(index.saturating_sub(start), self.line_height)
                    .unwrap_or(point(px(0.), px(0.)));
                return Some(point(at.x, at.y + self.tops[i]));
            }
        }
        None
    }
    pub(super) fn index(&self, p: Point<Pixels>) -> usize {
        if p.y < px(0.) {
            return 0;
        }
        for (i, line) in self.lines.iter().enumerate() {
            if p.y < self.tops[i] + line.size(self.line_height).height {
                let local = point(p.x, p.y - self.tops[i]);
                let index = line
                    .closest_index_for_position(local, self.line_height)
                    .unwrap_or_else(|index| index);
                return (self.starts[i] + index).min(self.len);
            }
        }
        self.len
    }
}
pub(super) struct MultilineElement {
    pub(super) input: Entity<TextInput>,
}
pub(super) struct MultilinePaint {
    layout: WrappedInput,
    selection: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
    scroll_y: Pixels,
}
impl IntoElement for MultilineElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for MultilineElement {
    type RequestLayoutState = ();
    type PrepaintState = MultilinePaint;
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> MultilinePaint {
        let input = self.input.read(cx);
        let style = window.text_style();
        let display = if input.content.is_empty() {
            input.placeholder.clone()
        } else {
            input.content.clone()
        };
        let color = if input.content.is_empty() {
            if input.dark {
                rgb(0xacacac).into()
            } else {
                rgb(0x666666).into()
            }
        } else {
            style.color
        };
        let run = TextRun {
            len: display.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let colors = if input.content.is_empty() {
            &[][..]
        } else {
            input.highlights.as_slice()
        };
        let runs = highlighted_runs(&display, run, colors, input.marked_range.clone());

        let lines = window
            .text_system()
            .shape_text(
                display,
                style.font_size.to_pixels(window.rem_size()),
                &runs,
                Some(bounds.size.width.max(px(1.))),
                None,
            )
            .unwrap_or_default()
            .into_vec();
        let line_height = window.line_height();
        let mut starts = Vec::new();
        let mut tops = Vec::new();
        let mut offset = 0;
        let mut height = px(0.);
        for line in &lines {
            starts.push(offset);
            tops.push(height);
            offset += line.len() + 1;
            height += line.size(line_height).height;
        }
        let layout = WrappedInput {
            lines,
            starts,
            tops,
            line_height,
            height,
            len: input.content.len(),
        };
        let caret = layout
            .position(input.cursor_offset())
            .unwrap_or(point(px(0.), px(0.)));
        let mut scroll_y = input.scroll_y;
        if input.multiline_follow && input.focus_handle.is_focused(window) {
            if caret.y < scroll_y {
                scroll_y = caret.y;
            }
            if caret.y + line_height > scroll_y + bounds.size.height {
                scroll_y = caret.y + line_height - bounds.size.height;
            }
        }
        scroll_y = scroll_y
            .max(px(0.))
            .min((height - bounds.size.height).max(px(0.)));
        let mut selection = Vec::new();
        if !input.selected_range.is_empty() {
            for (i, line) in layout.lines.iter().enumerate() {
                let global = layout.starts[i];
                let mut breaks = vec![0];
                breaks.extend(
                    line.wrap_boundaries
                        .iter()
                        .map(|b| line.unwrapped_layout.runs[b.run_ix].glyphs[b.glyph_ix].index),
                );
                breaks.push(line.len());
                for (row, span) in breaks.windows(2).enumerate() {
                    let a = input.selected_range.start.max(global + span[0]);
                    let b = input.selected_range.end.min(global + span[1]);
                    let newline_selected = row + 1 == breaks.len() - 1
                        && input.selected_range.end > global + line.len()
                        && input.selected_range.start <= global + line.len();
                    if a < b || newline_selected {
                        let baseline = line.unwrapped_layout.x_for_index(span[0]);
                        let x1 = line
                            .unwrapped_layout
                            .x_for_index(a.saturating_sub(global).min(span[1]))
                            - baseline;
                        let x2 = if newline_selected {
                            bounds.size.width
                        } else {
                            line.unwrapped_layout.x_for_index(b.saturating_sub(global)) - baseline
                        };
                        let y = layout.tops[i] + line_height * row - scroll_y;
                        if y + line_height >= px(0.) && y < bounds.size.height {
                            selection.push(fill(
                                Bounds::new(
                                    point(bounds.left() + x1, bounds.top() + y),
                                    size((x2 - x1).max(px(2.)), line_height),
                                ),
                                rgba(0x497acc45),
                            ));
                        }
                    }
                }
            }
        }
        let cursor = if input.selected_range.is_empty() {
            Some(fill(
                Bounds::new(
                    point(bounds.left() + caret.x, bounds.top() + caret.y - scroll_y),
                    size(px(2.), line_height),
                ),
                color,
            ))
        } else {
            None
        };
        MultilinePaint {
            layout,
            selection,
            cursor,
            scroll_y,
        }
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut MultilinePaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        for selection in prepaint.selection.drain(..) {
            window.paint_quad(selection);
        }
        for (i, line) in prepaint.layout.lines.iter().enumerate() {
            let y = prepaint.layout.tops[i] - prepaint.scroll_y;
            if y + line.size(prepaint.layout.line_height).height < px(0.) || y > bounds.size.height
            {
                continue;
            }
            let _ = line.paint(
                point(bounds.left(), bounds.top() + y),
                prepaint.layout.line_height,
                TextAlign::Left,
                Some(bounds),
                window,
                cx,
            );
        }
        if focus.is_focused(window) {
            if let Some(cursor) = prepaint.cursor.take() {
                window.paint_quad(cursor);
            }
        }
        let layout = prepaint.layout.clone();
        let scroll_y = prepaint.scroll_y;
        self.input.update(cx, |input, _| {
            input.wrapped = Some(layout);
            input.last_bounds = Some(bounds);
            input.scroll_y = scroll_y;
            input.multiline_follow = false;
        });
    }
}
