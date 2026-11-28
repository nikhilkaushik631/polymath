// Adapted from GPUI 0.2.2 examples/input.rs, Copyright Zed Industries.
// Apache-2.0; see resources/licenses/GPUI-APACHE.txt.
use std::ops::Range;
#[path = "input_multiline.rs"]
mod multiline;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla, KeyBinding, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ShapedLine, SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window, actions, div,
    fill, point, prelude::*, px, relative, rgb, rgba, size,
};
use unicode_segmentation::*;

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Submit,
        Up,
        Down,
        SelectUp,
        SelectDown,
        SelectHome,
        SelectEnd,
        InputUndo,
        InputRedo,
    ]
);

#[derive(Clone)]
struct InputSnapshot {
    content: SharedString,
    selection: Range<usize>,
    reversed: bool,
}

pub struct TextInput {
    dark: bool,
    masked: bool,
    multiline: bool,
    single_line_metrics: Option<(Pixels, Pixels)>,
    highlights: Vec<(Range<usize>, Hsla)>,
    multiline_follow: bool,
    wrapped: Option<multiline::WrappedInput>,
    scroll_y: Pixels,
    blur_subscription: Option<gpui::Subscription>,
    undo: Vec<InputSnapshot>,
    redo: Vec<InputSnapshot>,
    last_edit: Option<(std::time::Instant, usize)>,
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    scroll_x: Pixels,
    is_selecting: bool,
}

pub struct Changed {
    pub range: Range<usize>,
    pub text: String,
}
pub struct Submitted;
pub struct Blurred;
impl gpui::EventEmitter<Blurred> for TextInput {}
pub struct SelectionChanged {
    pub range: Range<usize>,
}
impl gpui::EventEmitter<SelectionChanged> for TextInput {}
impl gpui::EventEmitter<Changed> for TextInput {}
impl gpui::EventEmitter<Submitted> for TextInput {}
impl TextInput {
    pub fn new(content: &str, dark: bool, cx: &mut Context<Self>) -> Self {
        Self {
            dark,
            masked: false,
            multiline: false,
            single_line_metrics: None,
            highlights: Vec::new(),
            multiline_follow: true,
            wrapped: None,
            scroll_y: px(0.0),
            blur_subscription: None,
            undo: Vec::new(),
            redo: Vec::new(),
            last_edit: None,
            focus_handle: cx.focus_handle().tab_stop(true).tab_index(0),
            content: content.to_owned().into(),
            placeholder: "Type here…".into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            scroll_x: px(0.0),
            is_selecting: false,
        }
    }
    fn snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            content: self.content.clone(),
            selection: self.selected_range.clone(),
            reversed: self.selection_reversed,
        }
    }
    fn record_edit(&mut self, range: &Range<usize>, text: &str) {
        if self.masked {
            return;
        } // Never retain previous password versions.
        if self.marked_range.is_some() {
            return;
        } // One undo group per IME composition.
        let adjacent = range.is_empty()
            && !text.is_empty()
            && !text.contains('\n')
            && self.last_edit.is_some_and(|(time, end)| {
                end == range.start && time.elapsed() < std::time::Duration::from_secs(1)
            });
        if !adjacent {
            self.undo.push(self.snapshot());
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last_edit = (range.is_empty() && !text.is_empty() && !text.contains('\n'))
            .then_some((std::time::Instant::now(), range.start + text.len()));
    }
    fn restore_snapshot(&mut self, snapshot: InputSnapshot, cx: &mut Context<Self>) {
        cx.emit(Changed {
            range: 0..self.content.len(),
            text: snapshot.content.to_string(),
        });
        self.content = snapshot.content;
        self.selected_range = snapshot.selection;
        self.selection_reversed = snapshot.reversed;
        self.marked_range = None;
        self.last_edit = None;
        self.multiline_follow = true;
        cx.notify();
    }
    fn undo_input(&mut self, _: &InputUndo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.undo.pop() {
            self.redo.push(self.snapshot());
            self.restore_snapshot(snapshot, cx);
        }
        cx.stop_propagation();
    }
    fn redo_input(&mut self, _: &InputRedo, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.restore_snapshot(snapshot, cx);
        }
        cx.stop_propagation();
    }
    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        self.masked = masked;
        if masked {
            self.multiline = false;
            self.undo.clear();
            self.redo.clear();
            self.last_edit = None;
        }
        self.last_layout = None;
        cx.notify();
    }
    pub fn set_multiline(&mut self, multiline: bool, cx: &mut Context<Self>) {
        self.multiline = multiline && !self.masked;
        self.wrapped = None;
        self.scroll_y = px(0.0);
        cx.notify();
    }
    pub fn set_placeholder(&mut self, text: &str, cx: &mut Context<Self>) {
        self.placeholder = text.to_owned().into();
        cx.notify();
    }
    fn display_text(&self) -> SharedString {
        if self.masked {
            "*".repeat(self.content.chars().count()).into()
        } else {
            self.content.clone()
        }
    }
    fn display_offset(&self, byte: usize) -> usize {
        if self.masked {
            self.content[..byte.min(self.content.len())].chars().count()
        } else {
            byte
        }
    }
    fn raw_offset(&self, display: usize) -> usize {
        if self.masked {
            self.content
                .char_indices()
                .nth(display)
                .map(|(byte, _)| byte)
                .unwrap_or(self.content.len())
        } else {
            display
        }
    }
    /// Optional syntax/reference colors, indexed by UTF-8 bytes. Later ranges win
    /// overlaps. Masked values and placeholders never display these decorations.
    pub fn set_highlights(&mut self, ranges: Vec<(Range<usize>, Hsla)>, cx: &mut Context<Self>) {
        let ranges = ranges
            .into_iter()
            .filter_map(|(range, color)| {
                let start = clamp_byte(&self.content, range.start);
                let end = clamp_byte(&self.content, range.end);
                (start < end).then_some((start..end, color))
            })
            .collect::<Vec<_>>();
        if self.highlights != ranges {
            self.highlights = ranges;
            self.last_layout = None;
            self.wrapped = None;
            cx.notify();
        }
    }
    /// Compact spreadsheet editing: (actual row height, font size), in GPUI pixels.
    /// None restores the existing 38px field and 17px text. Multiline is unaffected.
    pub fn set_single_line_metrics(
        &mut self,
        metrics: Option<(Pixels, Pixels)>,
        cx: &mut Context<Self>,
    ) {
        let metrics = metrics
            .filter(|(height, font)| f32::from(*height).is_finite() && f32::from(*font).is_finite())
            .map(|(height, font)| (height.max(px(1.)), font.max(px(1.))));
        if self.single_line_metrics != metrics {
            self.single_line_metrics = metrics;
            self.last_layout = None;
            cx.notify();
        }
    }
    pub fn selection_bytes(&self) -> Range<usize> {
        self.selected_range.clone()
    }
    pub fn cursor_byte(&self) -> usize {
        self.cursor_offset()
    }
    /// Moving the selection must not cancel an active IME composition. A reversed
    /// range retains that selection direction; offsets clamp to UTF-8 boundaries.
    pub fn set_selection_bytes(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> bool {
        if self.marked_range.is_some() {
            return false;
        }
        let start = clamp_byte(&self.content, range.start);
        let end = clamp_byte(&self.content, range.end);
        self.selected_range = start.min(end)..start.max(end);
        self.selection_reversed = start > end;
        self.last_edit = None;
        self.multiline_follow = true;
        cx.emit(SelectionChanged {
            range: self.selected_range.clone(),
        });
        cx.notify();
        true
    }
    pub fn text(&self) -> &str {
        &self.content
    }
    /// End the local undo session when an input is rebound to another object.
    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.last_edit = None;
    }
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.content.as_ref() == text {
            return;
        }
        self.reset();
        self.content = text.to_owned().into();
        cx.notify();
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        cx.notify();
    }
    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        } else {
            cx.emit(Submitted);
        }
        cx.stop_propagation();
    }
    fn vertical(&mut self, down: bool, select: bool, cx: &mut Context<Self>) {
        if !self.multiline {
            cx.stop_propagation();
            return;
        }
        let Some(layout) = &self.wrapped else {
            return;
        };
        let Some(mut position) = layout.position(self.cursor_offset()) else {
            return;
        };
        position.y += layout.line_height * if down { 1.0 } else { -1.0 };
        position.y += layout.line_height * 0.5;
        let target = layout.index(position);
        if select {
            self.select_to(target, cx);
        } else {
            self.move_to(target, cx);
        }
        cx.stop_propagation();
    }
    fn up(&mut self, _: &Up, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(false, false, cx);
    }
    fn down(&mut self, _: &Down, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(true, false, cx);
    }
    fn select_up(&mut self, _: &SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(false, true, cx);
    }
    fn select_down(&mut self, _: &SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(true, true, cx);
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn line_edge(&self, end: bool) -> usize {
        if self.multiline {
            if let Some(layout) = &self.wrapped {
                if let Some(at) = layout.position(self.cursor_offset()) {
                    return layout.index(point(
                        if end { Pixels::MAX } else { px(0.0) },
                        at.y + layout.line_height * 0.5,
                    ));
                }
            }
        }
        if end { self.content.len() } else { 0 }
    }
    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_edge(false), cx);
        cx.stop_propagation();
    }
    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_edge(true), cx);
        cx.stop_propagation();
    }
    fn select_home(&mut self, _: &SelectHome, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.line_edge(false), cx);
        cx.stop_propagation();
    }
    fn select_end(&mut self, _: &SelectEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.line_edge(true), cx);
        cx.stop_propagation();
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.select_to(self.next_boundary(self.cursor_offset()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.is_selecting = true;

        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                text.replace("\r\n", "\n")
            } else {
                text.replace("\n", " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.masked {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }
    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.masked {
            self.replace_text_in_range(None, "", window, cx);
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        let offset = clamp_byte(&self.content, offset);
        self.last_edit = None;
        self.multiline_follow = true;
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        cx.emit(SelectionChanged {
            range: self.selected_range.clone(),
        });
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.multiline {
            return self
                .wrapped
                .as_ref()
                .zip(self.last_bounds)
                .map(|(layout, bounds)| {
                    layout.index(point(
                        position.x - bounds.left(),
                        position.y - bounds.top() + self.scroll_y,
                    ))
                })
                .unwrap_or(0)
                .min(self.content.len());
        }
        if self.content.is_empty() {
            return 0;
        }

        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        let mut index = self
            .raw_offset(line.closest_index_for_x(position.x - bounds.left() + self.scroll_x))
            .min(self.content.len());
        while !self.content.is_char_boundary(index) {
            index -= 1;
        }
        index
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        let offset = clamp_byte(&self.content, offset);
        self.last_edit = None;
        self.multiline_follow = true;
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        cx.emit(SelectionChanged {
            range: self.selected_range.clone(),
        });
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        utf8_offset(&self.content, offset)
    }
    fn offset_to_utf16(&self, offset: usize) -> usize {
        utf16_offset(&self.content, offset)
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn reset(&mut self) {
        self.content = "".into();
        self.highlights.clear();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_layout = None;
        self.last_bounds = None;
        self.scroll_x = px(0.0);
        self.undo.clear();
        self.redo.clear();
        self.last_edit = None;
        self.scroll_y = px(0.0);
        self.wrapped = None;
        self.is_selecting = false;
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.record_edit(&range, new_text);
        self.multiline_follow = true;
        cx.emit(Changed {
            range: range.clone(),
            text: new_text.to_owned(),
        });
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.marked_range.take();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.record_edit(&range, new_text);
        self.multiline_follow = true;
        cx.emit(Changed {
            range: range.clone(),
            text: new_text.to_owned(),
        });
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.selected_range = new_selected_range_utf16
            .as_ref()
            .map(|r| {
                let offset = |n| {
                    let mut u = 0;
                    let mut b = 0;
                    for ch in new_text.chars() {
                        if u >= n {
                            break;
                        }
                        u += ch.len_utf16();
                        b += ch.len_utf8();
                    }
                    b
                };
                range.start + offset(r.start)..range.start + offset(r.end)
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());

        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        if self.multiline {
            let layout = self.wrapped.as_ref()?;
            let at = layout.position(range.start)?;
            return Some(Bounds::new(
                point(bounds.left() + at.x, bounds.top() + at.y - self.scroll_y),
                size(px(2.0), layout.line_height),
            ));
        }
        let last_layout = self.last_layout.as_ref()?;
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(self.display_offset(range.start))
                    - self.scroll_x,
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(self.display_offset(range.end))
                    - self.scroll_x,
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        if self.multiline {
            let bounds = self.last_bounds?;
            let layout = self.wrapped.as_ref()?;
            let index = layout.index(gpui::point(
                point.x - bounds.left(),
                point.y - bounds.top() + self.scroll_y,
            ));
            return Some(self.offset_to_utf16(index));
        }
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;

        if last_layout.text != self.display_text() {
            return None;
        }
        let utf8_index = self.raw_offset(last_layout.index_for_x(line_point.x + self.scroll_x)?);
        Some(self.offset_to_utf16(utf8_index))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
    scroll_x: Pixels,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let content = input.display_text();
        let selected_range = input.display_offset(input.selected_range.start)
            ..input.display_offset(input.selected_range.end);
        let cursor = input.display_offset(input.cursor_offset());
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (
                input.placeholder.clone(),
                if input.dark {
                    rgb(0xacacac).into()
                } else {
                    rgb(0x666666).into()
                },
            )
        } else {
            (content, style.color)
        };

        let run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let marked = input
            .marked_range
            .as_ref()
            .map(|range| input.display_offset(range.start)..input.display_offset(range.end));
        let highlights = if input.masked || input.content.is_empty() {
            &[][..]
        } else {
            input.highlights.as_slice()
        };
        let runs = highlighted_runs(&display_text, run, highlights, marked);

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = line.x_for_index(cursor);
        let mut scroll_x = input.scroll_x;
        if input.focus_handle.is_focused(window) {
            if cursor_pos < scroll_x {
                scroll_x = cursor_pos;
            }
            if cursor_pos - scroll_x > bounds.size.width - px(3.0) {
                scroll_x = (cursor_pos - bounds.size.width + px(3.0)).max(px(0.0));
            }
        }
        scroll_x = scroll_x.min((line.width - bounds.size.width + px(3.0)).max(px(0.0)));
        let (selection, cursor) = if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos - scroll_x, bounds.top()),
                        size(px(2.), bounds.bottom() - bounds.top()),
                    ),
                    gpui::blue(),
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start) - scroll_x,
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end) - scroll_x,
                            bounds.bottom(),
                        ),
                    ),
                    rgba(0x3311ff30),
                )),
                None,
            )
        };
        PrepaintState {
            line: Some(line),
            cursor,
            selection,
            scroll_x,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection)
        }
        let Some(line) = prepaint.line.take() else {
            return;
        };
        let _ = line.paint(
            point(bounds.left() - prepaint.scroll_x, bounds.top()),
            window.line_height(),
            window,
            cx,
        );

        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }

        self.input.update(cx, |input, _cx| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
            input.scroll_x = prepaint.scroll_x;
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.blur_subscription.is_none() {
            self.blur_subscription =
                Some(cx.on_blur(&self.focus_handle.clone(), window, |_, _, cx| {
                    cx.emit(Blurred)
                }));
        }
        let (height, font_size, padding, line_height) = if !self.multiline {
            if let Some((height, font_size)) = self.single_line_metrics {
                let padding = (height / 4.).min(px(2.));
                (
                    height,
                    font_size,
                    padding,
                    (height - padding * 2.).max(px(1.)),
                )
            } else {
                (px(38.), px(17.), px(4.), px(30.))
            }
        } else {
            (px(38.), px(17.), px(4.), px(30.))
        };
        div()
            .flex()
            .key_context("PolymathTextInput")
            .track_focus(&self.focus_handle(cx))
            .tab_index(0)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::undo_input))
            .on_action(cx.listener(Self::redo_input))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_scroll_wheel(cx.listener(|v, event: &gpui::ScrollWheelEvent, _, cx| {
                if v.multiline {
                    let delta = event.delta.pixel_delta(px(30.0));
                    let height = v.wrapped.as_ref().map(|l| l.height).unwrap_or(px(0.));
                    let visible = v.last_bounds.map(|b| b.size.height).unwrap_or(px(0.));
                    v.scroll_y = (v.scroll_y - delta.y)
                        .max(px(0.))
                        .min((height - visible).max(px(0.)));
                    v.multiline_follow = false;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .w_full()
            .min_w_0()
            .when(!self.multiline, |v| {
                v.h(height).min_h(height).flex_shrink_0()
            })
            .when(self.multiline, |v| v.h_full().min_h(px(60.0)))
            .overflow_hidden()
            .text_color(if self.dark {
                rgb(0xeeeeee)
            } else {
                rgb(0x222222)
            })
            .bg(if self.dark {
                rgb(0x252525)
            } else {
                rgb(0xffffff)
            })
            .line_height(line_height)
            .text_size(font_size)
            .child(
                div()
                    .when(!self.multiline, |v| v.h(height))
                    .when(self.multiline, |v| v.h_full())
                    .w_full()
                    .p(padding)
                    .bg(if self.dark {
                        rgb(0x252525)
                    } else {
                        rgb(0xffffff)
                    })
                    .when(!self.multiline, |v| {
                        v.child(TextElement { input: cx.entity() })
                    })
                    .when(self.multiline, |v| {
                        v.child(multiline::MultilineElement { input: cx.entity() })
                    }),
            )
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

pub fn bind_keys(cx: &mut App) {
    super::view::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some("PolymathTextInput")),
        KeyBinding::new("cmd-z", InputUndo, Some("PolymathTextInput")),
        KeyBinding::new("cmd-shift-z", InputRedo, Some("PolymathTextInput")),
        KeyBinding::new("delete", Delete, Some("PolymathTextInput")),
        KeyBinding::new("left", Left, Some("PolymathTextInput")),
        KeyBinding::new("right", Right, Some("PolymathTextInput")),
        KeyBinding::new("shift-left", SelectLeft, Some("PolymathTextInput")),
        KeyBinding::new("shift-right", SelectRight, Some("PolymathTextInput")),
        KeyBinding::new("cmd-a", SelectAll, Some("PolymathTextInput")),
        KeyBinding::new("cmd-v", Paste, Some("PolymathTextInput")),
        KeyBinding::new("cmd-c", Copy, Some("PolymathTextInput")),
        KeyBinding::new("cmd-x", Cut, Some("PolymathTextInput")),
        KeyBinding::new("home", Home, Some("PolymathTextInput")),
        KeyBinding::new("end", End, Some("PolymathTextInput")),
        KeyBinding::new("cmd-left", Home, Some("PolymathTextInput")),
        KeyBinding::new("cmd-right", End, Some("PolymathTextInput")),
        KeyBinding::new("cmd-shift-left", SelectHome, Some("PolymathTextInput")),
        KeyBinding::new("cmd-shift-right", SelectEnd, Some("PolymathTextInput")),
        KeyBinding::new("shift-home", SelectHome, Some("PolymathTextInput")),
        KeyBinding::new("shift-end", SelectEnd, Some("PolymathTextInput")),
        KeyBinding::new("enter", Submit, Some("PolymathTextInput")),
        KeyBinding::new("up", Up, Some("PolymathTextInput")),
        KeyBinding::new("down", Down, Some("PolymathTextInput")),
        KeyBinding::new("shift-up", SelectUp, Some("PolymathTextInput")),
        KeyBinding::new("shift-down", SelectDown, Some("PolymathTextInput")),
    ]);
}

/// Split syntax colors and IME underlining at common UTF-8 boundaries; text
/// shaping, hit-testing and selection still share exactly the same byte offsets.
fn highlighted_runs(
    text: &str,
    base: TextRun,
    colors: &[(Range<usize>, Hsla)],
    marked: Option<Range<usize>>,
) -> Vec<TextRun> {
    let marked = marked.map(|range| clamp_byte(text, range.start)..clamp_byte(text, range.end));
    let colors = colors
        .iter()
        .map(|(range, color)| {
            (
                clamp_byte(text, range.start)..clamp_byte(text, range.end),
                *color,
            )
        })
        .collect::<Vec<_>>();
    let mut boundaries = vec![0, text.len()];
    for (range, _) in &colors {
        boundaries.extend([range.start, range.end]);
    }
    if let Some(range) = &marked {
        boundaries.extend([range.start, range.end]);
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    let mut runs = Vec::new();
    for pair in boundaries.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        if start == end {
            continue;
        }
        let mut run = base.clone();
        run.len = end - start;
        if let Some((_, color)) = colors
            .iter()
            .rev()
            .find(|(range, _)| range.contains(&start))
        {
            run.color = *color;
        }
        if marked.as_ref().is_some_and(|range| range.contains(&start)) {
            run.underline = Some(UnderlineStyle {
                color: Some(base.color),
                thickness: px(1.),
                wavy: false,
            });
        }
        runs.push(run);
    }
    if runs.is_empty() {
        runs.push(base);
    }
    runs
}

fn clamp_byte(text: &str, offset: usize) -> usize {
    let mut byte = offset.min(text.len());
    while !text.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

fn utf8_offset(text: &str, offset: usize) -> usize {
    let mut bytes = 0;
    let mut units = 0;
    for ch in text.chars() {
        if units >= offset {
            break;
        }
        units += ch.len_utf16();
        bytes += ch.len_utf8();
    }
    bytes
}
fn utf16_offset(text: &str, offset: usize) -> usize {
    let mut bytes = 0;
    let mut units = 0;
    for ch in text.chars() {
        if bytes >= offset {
            break;
        }
        units += ch.len_utf16();
        bytes += ch.len_utf8();
    }
    units
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn syntax_colors_preserve_utf8_offsets_and_ime_underlining() {
        let text = "A😀+B1";
        let base = TextRun {
            len: text.len(),
            font: gpui::font("Arial"),
            color: rgb(0x222222).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let red: Hsla = rgb(0xaa2222).into();
        let blue: Hsla = rgb(0x2222aa).into();
        let runs = highlighted_runs(text, base.clone(), &[(1..5, red), (6..8, blue)], Some(3..7));
        assert_eq!(runs.iter().map(|run| run.len).sum::<usize>(), text.len());
        assert_eq!(
            runs.iter().map(|run| run.len).collect::<Vec<_>>(),
            vec![1, 4, 1, 1, 1]
        );
        assert_eq!(runs[1].color, red);
        assert_eq!(runs[3].color, blue);
        assert_eq!(runs[4].color, blue);
        assert_eq!(
            runs.iter()
                .map(|run| run.underline.is_some())
                .collect::<Vec<_>>(),
            vec![false, true, true, true, false]
        );
        let mut byte = 0;
        for run in runs {
            assert!(text.is_char_boundary(byte));
            byte += run.len;
            assert!(text.is_char_boundary(byte));
        }
        let overlap = highlighted_runs(text, base, &[(0..usize::MAX, red), (6..8, blue)], None);
        assert_eq!(overlap.last().unwrap().color, blue);
        assert_eq!(overlap.iter().map(|run| run.len).sum::<usize>(), text.len());
    }
    #[test]
    fn native_utf16_ranges_round_trip_combining_and_surrogate_text() {
        let text = "A😀e\u{301}世界";
        for (byte, _) in text
            .char_indices()
            .chain(std::iter::once((text.len(), ' ')))
        {
            assert_eq!(utf8_offset(text, utf16_offset(text, byte)), byte);
        }
        assert_eq!(utf8_offset(text, 2), 5); // Interior surrogate clamps to a valid UTF-8 boundary.
        assert_eq!(utf8_offset(text, usize::MAX), text.len());
        assert_eq!(utf16_offset(text, usize::MAX), text.encode_utf16().count());
        let graphemes = text.graphemes(true).collect::<Vec<_>>();
        assert_eq!(graphemes, vec!["A", "😀", "e\u{301}", "世", "界"]);
    }
}
