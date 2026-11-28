//! Composable native elements shared by the GPUI workspaces.
//!
//! Controls deliberately return concrete GPUI elements: callers can append
//! children and application listeners without rebuilding their appearance.
use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*};

use crate::theme::{
    BODY_SIZE, CAPTION_SIZE, CONTROL_HEIGHT, Palette, SECTION_SIZE, TITLE_SIZE, scaled,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
}

/// A keyboard-reachable control. GPUI synthesizes click events for Enter and
/// Space on a focused element, so callers use one `.on_click(...)` listener.
/// The root view binds Tab/Shift-Tab to window.focus_next/focus_prev.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    palette: Palette,
    variant: ButtonVariant,
) -> Stateful<Div> {
    let label = label.into();
    let (background, foreground, border, hover, focus) = match variant {
        ButtonVariant::Primary => (
            palette.accent,
            palette.accent_ink,
            palette.accent,
            palette.accent.opacity(0.88),
            palette.accent_ink,
        ),
        ButtonVariant::Secondary => (
            palette.surface,
            palette.ink,
            palette.line,
            palette.hover,
            palette.accent,
        ),
        ButtonVariant::Ghost => (
            palette.canvas.opacity(0.0),
            palette.ink,
            palette.line.opacity(0.0),
            palette.hover,
            palette.accent,
        ),
    };
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .h(scaled(CONTROL_HEIGHT))
        .px(scaled(12.0))
        .gap(scaled(6.0))
        .rounded(scaled(8.0))
        .border_2()
        .border_color(border)
        .bg(background)
        .text_color(foreground)
        .text_size(scaled(BODY_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .active(move |style| style.bg(hover).border_color(focus))
        .focus(move |style| style.border_color(focus))
        .when(!label.is_empty(), |button| button.child(label))
}

/// Noninteractive explanatory action state. It cannot acquire focus or run
/// click handlers accidentally; render a real button when the action is ready.
pub fn disabled_button(label: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(scaled(CONTROL_HEIGHT))
        .px(scaled(12.0))
        .rounded(scaled(8.0))
        .bg(palette.hover)
        .text_color(palette.muted)
        .text_size(scaled(BODY_SIZE))
        .child(label.into())
}

pub fn row() -> Div {
    div().flex().items_center().gap(scaled(8.0)).min_w_0()
}

pub fn column() -> Div {
    div().flex().flex_col().gap(scaled(12.0)).min_w_0()
}

pub fn surface(palette: Palette) -> Div {
    column()
        .bg(palette.surface)
        .text_color(palette.ink)
        .border_1()
        .border_color(palette.line)
        .rounded(scaled(12.0))
        .p(scaled(20.0))
}

/// A structural header; document canvases live below it in a flex-growing pane.
pub fn toolbar(palette: Palette) -> Div {
    row()
        .w_full()
        .flex_shrink_0()
        .justify_between()
        .px(scaled(16.0))
        .py(scaled(8.0))
        .border_b_1()
        .border_color(palette.line)
        .bg(palette.surface)
        .text_color(palette.ink)
}

pub fn title(text: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .text_size(scaled(TITLE_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.ink)
        .child(text.into())
}

pub fn section_header(text: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .text_size(scaled(SECTION_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.ink)
        .child(text.into())
}

pub fn caption(text: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .text_size(scaled(CAPTION_SIZE))
        .text_color(palette.muted)
        .child(text.into())
}

pub fn badge(text: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .flex_shrink_0()
        .px(scaled(6.0))
        .py(scaled(3.0))
        .rounded(scaled(5.0))
        .bg(palette
            .accent
            .opacity(if palette.dark { 0.12 } else { 0.08 }))
        .text_color(palette.accent)
        .text_size(scaled(CAPTION_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

/// The host app supplies one meaningful action as a final `.child(...)`.
pub fn empty_state(
    heading: impl Into<SharedString>,
    explanation: impl Into<SharedString>,
    palette: Palette,
) -> Div {
    column()
        .max_w(scaled(520.0))
        .p(scaled(24.0))
        .child(section_header(heading, palette))
        .child(
            div()
                .text_size(scaled(BODY_SIZE))
                .text_color(palette.muted)
                .child(explanation.into()),
        )
}

/// A toolbar/document split with a child that can shrink and scroll. This
/// prevents long content from forcing fixed chrome out of a small window.
pub fn workspace(palette: Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .bg(palette.canvas)
        .text_color(palette.ink)
        .text_size(scaled(BODY_SIZE))
}

/// The same embedded SVG assets used by the existing application.
pub fn icon(name: impl Into<gpui::SharedString>, color: gpui::Hsla, edge: f32) -> gpui::Svg {
    let name = name.into();
    gpui::svg()
        .path(format!("icons/{name}.svg"))
        .size(scaled(edge))
        .text_color(color)
}

struct Hint {
    text: SharedString,
    palette: Palette,
}
impl gpui::Render for Hint {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .max_w(scaled(280.0))
            .px(scaled(9.0))
            .py(scaled(6.0))
            .bg(self.palette.surface)
            .text_color(self.palette.ink)
            .border_1()
            .border_color(self.palette.line)
            .rounded(scaled(6.0))
            .text_size(scaled(11.0))
            .child(self.text.clone())
    }
}
pub fn tooltip(
    text: impl Into<SharedString>,
    palette: Palette,
    cx: &mut gpui::App,
) -> gpui::AnyView {
    let text = text.into();
    cx.new(|_| Hint { text, palette }).into()
}
