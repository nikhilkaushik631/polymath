//! Original Writer Styles gallery, pane and four-level style inspector.
use super::{EditorView, Engine, writer_style_preview::StylePreview};
use crate::{
    components::{ButtonVariant, button},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
};
use wordcraft_engine::doc::StyleKind;

#[derive(Default)]
pub(super) struct StylesUi {
    start: usize,
    context_style: Option<String>,
    revision: Option<u64>,
    fingerprint: u64,
    previews: HashMap<String, Entity<StylePreview>>,
}
impl EditorView {
    pub(super) fn writer_style_gallery(
        &mut self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Engine::Writer(editor) = &self.engine else {
            return div().into_any_element();
        };
        if self.writer_styles.revision != Some(editor.session.rev()) {
            let data = serde_json::to_vec(&(
                &editor.session.doc.styles,
                &editor.session.doc.numbering,
                &editor.session.doc.settings.theme_colors,
            ))
            .unwrap_or_default();
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            data.hash(&mut hasher);
            let fingerprint = hasher.finish();
            if fingerprint != self.writer_styles.fingerprint {
                self.writer_styles.previews.clear();
                self.writer_styles.fingerprint = fingerprint;
            }
            self.writer_styles.revision = Some(editor.session.rev());
        }
        let list: Vec<_> = editor
            .session
            .doc
            .styles
            .gallery()
            .iter()
            .map(|style| (style.id.clone(), style.name.clone()))
            .collect();
        let current = wordcraft_engine::cmd::format::state(&editor.session)
            .get("style")
            .and_then(Value::as_str)
            .unwrap_or("Normal")
            .to_owned();
        self.writer_styles.start = self.writer_styles.start.min(list.len().saturating_sub(1));
        let mut gallery = div()
            .flex()
            .gap(scaled(2.))
            .h(scaled(74.))
            .w(scaled(474.))
            .p(scaled(2.))
            .border_1()
            .border_color(p.line)
            .rounded(scaled(4.));
        for (index, (id, name)) in list
            .iter()
            .skip(self.writer_styles.start)
            .take(6)
            .enumerate()
        {
            let preview = self
                .writer_styles
                .previews
                .entry(id.clone())
                .or_insert_with(|| {
                    let document = editor.session.doc.clone();
                    let id = id.clone();
                    cx.new(|cx| StylePreview::new(document, id, "paragraph".into(), true, cx))
                })
                .clone();
            let id = id.clone();
            let active = id == current;
            gallery = gallery.child(
                div()
                    .id(("writer-style-tile", index))
                    .w(scaled(74.))
                    .h_full()
                    .flex_shrink_0()
                    .px(scaled(2.))
                    .py(scaled(3.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .border_1()
                    .border_color(if active { p.accent } else { p.line })
                    .rounded(scaled(3.))
                    .when(active, |v| v.bg(p.hover))
                    .hover(|v| v.bg(p.hover))
                    .child(preview)
                    .child(
                        div()
                            .text_size(scaled(10.5))
                            .text_ellipsis()
                            .child(name.clone()),
                    )
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.ribbon_action("para.style", json!({"style":id}), w, cx)
                    })),
            );
        }
        let can_previous = self.writer_styles.start > 0;
        let can_next = self.writer_styles.start + 6 < list.len();
        gallery
            .child(div().flex_1().min_w_0())
            .child(
                div()
                    .w(scaled(16.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .child(
                        button("style-gallery-up", "▴", p, ButtonVariant::Ghost)
                            .p_0()
                            .h(scaled(22.))
                            .opacity(if can_previous { 1. } else { 0.4 })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if can_previous {
                                    this.writer_styles.start =
                                        this.writer_styles.start.saturating_sub(6);
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        button("style-gallery-down", "▾", p, ButtonVariant::Ghost)
                            .p_0()
                            .h(scaled(22.))
                            .opacity(if can_next { 1. } else { 0.4 })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if can_next {
                                    this.writer_styles.start += 6;
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        button("style-gallery-more", "⋯", p, ButtonVariant::Ghost)
                            .p_0()
                            .h(scaled(22.))
                            .tooltip(move |_, cx| crate::components::tooltip("Styles Pane", p, cx))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.ribbon_action("view.stylesPane", json!({"value":true}), w, cx)
                            })),
                    ),
            )
            .into_any_element()
    }
    pub(super) fn writer_styles_panel(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Engine::Writer(editor) = &self.engine else {
            return div().into_any_element();
        };
        let state = wordcraft_engine::cmd::format::state(&editor.session);
        let current = state["style"].as_str().unwrap_or("Normal").to_owned();
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Styles"))
                    .child(
                        button("styles-pane-close", "×", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, w, cx| {
                                this.ribbon_action("view.stylesPane", json!({"value":false}), w, cx)
                            }),
                        ),
                    ),
            )
            .child(div().text_size(scaled(11.)).child(format!(
                "Current style: {}",
                state["styleName"].as_str().unwrap_or(&current)
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(scaled(3.))
                    .child(
                        button("pane-style-new", "New Style…", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, w, cx| {
                                let base = match &this.engine {
                                    Engine::Writer(e) => {
                                        wordcraft_engine::cmd::format::state(&e.session)["style"]
                                            .as_str()
                                            .unwrap_or("Normal")
                                            .to_owned()
                                    }
                                    _ => "Normal".into(),
                                };
                                this.writer_open_new_style(base, false, w, cx);
                            }),
                        ),
                    )
                    .child(
                        button(
                            "pane-style-update",
                            "Update to Match",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.ribbon_action("styles.updateToMatch", json!({}), w, cx)
                        })),
                    )
                    .child(
                        button("pane-style-clear", "Clear", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, w, cx| {
                                this.ribbon_action("format.clear", json!({}), w, cx)
                            }),
                        ),
                    ),
            )
            .child(
                button(
                    "pane-styles-manage",
                    "Manage Styles…",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.writer_open_styles(String::new(), false, cx)),
                ),
            )
            .child(
                button(
                    "pane-styles-inspector",
                    "Style Inspector",
                    p,
                    if editor.session.view.style_inspector {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(|this, _, w, cx| {
                    this.ribbon_action("styles.inspector", json!({}), w, cx)
                })),
            );
        let mut styles: Vec<_> = editor
            .session
            .doc
            .styles
            .styles
            .iter()
            .filter(|style| !style.hidden && style.kind != StyleKind::Table)
            .collect();
        styles.sort_by_key(|style| style.name.to_lowercase());
        for (index, style) in styles.into_iter().enumerate() {
            let id = style.id.clone();
            let context_id = id.clone();
            body =
                body.child(
                    div()
                        .id(("style-pane-item", index))
                        .w_full()
                        .p(scaled(5.))
                        .rounded(scaled(3.))
                        .flex()
                        .justify_between()
                        .when(id == current, |v| v.bg(p.hover))
                        .hover(|v| v.bg(p.hover))
                        .child(div().min_w_0().text_ellipsis().child(style.name.clone()))
                        .child(div().text_color(p.muted).child(
                            if style.kind == StyleKind::Character {
                                "a"
                            } else {
                                "¶"
                            },
                        ))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.ribbon_action("para.style", json!({"style":id}), w, cx)
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, _, _, cx| {
                                this.writer_styles.context_style = Some(context_id.clone());
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                );
            if self.writer_styles.context_style.as_deref() == Some(style.id.as_str()) {
                let modify = style.id.clone();
                let update = style.id.clone();
                let delete = style.id.clone();
                let builtin = style.builtin;
                body = body.child(
                    div()
                        .w_full()
                        .p(scaled(4.))
                        .border_1()
                        .border_color(p.line)
                        .bg(p.surface)
                        .flex()
                        .flex_col()
                        .child(
                            button(
                                ("pane-style-modify", index),
                                "Modify…",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, w, cx| {
                                    this.writer_styles.context_style = None;
                                    this.writer_open_modify_style(&modify, false, w, cx);
                                },
                            )),
                        )
                        .child(
                            button(
                                ("pane-style-match", index),
                                "Update to Match Selection",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, w, cx| {
                                    this.writer_styles.context_style = None;
                                    this.ribbon_action(
                                        "styles.updateToMatch",
                                        json!({"style":update}),
                                        w,
                                        cx,
                                    );
                                },
                            )),
                        )
                        .child(
                            button(
                                ("pane-style-delete", index),
                                "Delete",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .opacity(if builtin { 0.4 } else { 1. })
                            .on_click(cx.listener(
                                move |this, _, w, cx| {
                                    this.writer_styles.context_style = None;
                                    if !builtin {
                                        this.ribbon_action(
                                            "styles.delete",
                                            json!({"style":delete}),
                                            w,
                                            cx,
                                        );
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
        }
        body.into_any_element()
    }
    pub(super) fn writer_style_inspector(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Engine::Writer(editor) = &self.engine else {
            return div().into_any_element();
        };
        let data = wordcraft_engine::cmd::inspector::inspect(&editor.session);
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.)).child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Style Inspector"),
                )
                .child(
                    button("inspector-close", "×", p, ButtonVariant::Ghost).on_click(cx.listener(
                        |this, _, w, cx| {
                            this.ribbon_action("styles.inspector", json!({"value":false}), w, cx)
                        },
                    )),
                ),
        );
        for (key, title, levels) in [
            (
                "paragraph",
                "Paragraph",
                ["paragraphStyle", "paragraphFormatting"],
            ),
            (
                "character",
                "Characters",
                ["characterStyle", "characterFormatting"],
            ),
        ] {
            let item = &data[key];
            let style = item["styleName"].as_str().unwrap_or("None").to_owned();
            let direct = item["direct"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .take(64)
                        .map(|v| describe(v["prop"].as_str().unwrap_or(""), &v["value"]))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let mut section = div()
                .w_full()
                .p(scaled(8.))
                .border_1()
                .border_color(p.line)
                .rounded(scaled(8.))
                .flex()
                .flex_col()
                .gap(scaled(6.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title));
            for (index, (caption, value, disabled)) in [
                (
                    "Style",
                    style.clone(),
                    if key == "paragraph" {
                        style == "Normal" && item["style"] == "Normal"
                    } else {
                        item["styleName"].is_null()
                    },
                ),
                (
                    "Direct formatting",
                    if direct.is_empty() {
                        "None".into()
                    } else {
                        direct.clone()
                    },
                    direct.is_empty(),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let level = levels[index];
                section = section
                    .child(
                        div()
                            .text_size(scaled(11.))
                            .text_color(p.muted)
                            .child(caption),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(scaled(4.))
                            .items_start()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(if disabled { p.muted } else { p.ink })
                                    .child(value),
                            )
                            .child(
                                button(level, "×", p, ButtonVariant::Ghost)
                                    .opacity(if disabled { 0.35 } else { 1. })
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        if !disabled {
                                            this.ribbon_action(
                                                "styles.inspectorClear",
                                                json!({"level":level}),
                                                w,
                                                cx,
                                            );
                                        }
                                    })),
                            ),
                    );
            }
            body = body.child(section);
        }
        body.child(
            div()
                .flex()
                .flex_wrap()
                .gap(scaled(4.))
                .child(
                    button("inspector-clear-all", "Clear All", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, w, cx| {
                            this.ribbon_action("format.clear", json!({}), w, cx)
                        }),
                    ),
                )
                .child(
                    button(
                        "inspector-styles-pane",
                        "Styles Pane",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.ribbon_action("view.stylesPane", json!({"value":true}), w, cx)
                    })),
                ),
        )
        .into_any_element()
    }
}

// Formatting labels follow the original Style Inspector.
fn describe(prop: &str, v: &Value) -> String {
    let label = match prop {
        "font" => "Font",
        "size" => "Size",
        "bold" => "Bold",
        "italic" => "Italic",
        "underline" => "Underline",
        "underlineColor" => "Underline color",
        "strike" => "Strikethrough",
        "doubleStrike" => "Double strikethrough",
        "color" => "Font color",
        "highlight" => "Highlight",
        "shading" => "Shading",
        "vertAlign" => "Position",
        "caps" => "All caps",
        "smallCaps" => "Small caps",
        "hidden" => "Hidden",
        "spacing" => "Character spacing",
        "scale" => "Scale",
        "position" => "Raised/lowered",
        "outline" => "Outline",
        "shadow" => "Shadow",
        "emboss" => "Emboss",
        "engrave" => "Engrave",
        "align" => "Alignment",
        "indentLeft" => "Left indent",
        "indentRight" => "Right indent",
        "indentFirst" => "First line",
        "spaceBefore" => "Space before",
        "spaceAfter" => "Space after",
        "lineSpacing" => "Line spacing",
        "contextualSpacing" => "Don't add space between paragraphs of the same style",
        "keepNext" => "Keep with next",
        "keepLines" => "Keep lines together",
        "pageBreakBefore" => "Page break before",
        "widowControl" => "Widow/Orphan control",
        "outlineLevel" => "Outline level",
        "tabs" => "Tabs",
        "borders" => "Borders",
        "suppressHyphens" => "Don't hyphenate",
        "suppressLineNumbers" => "Suppress line numbers",
        "bidi" => "Right-to-left",
        "dropCap" => "Drop cap",
        "style" => "Style",
        "numbering" => "Numbering",
        "lang" => "Language",
        other => other,
    };
    let label = label;
    let pt = |x: f64| format!("{} pt", trim_num(x));
    let hex = |c: &Value| -> Option<String> {
        let a = c.as_array()?;
        let ch = |i: usize| a.get(i).and_then(Value::as_u64).unwrap_or(0).min(255);
        Some(format!("#{:02X}{:02X}{:02X}", ch(0), ch(1), ch(2)))
    };
    let value = match (prop, v) {
        (_, Value::Bool(true)) => return label.to_string(),
        (_, Value::Bool(false)) => return format!("Not {label}"),
        ("scale", Value::Number(n)) => format!("{}%", trim_num(n.as_f64().unwrap_or(100.0))),
        ("outlineLevel", Value::Number(n)) => match n.as_u64().unwrap_or(9) {
            l @ 0..=8 => format!("Level {}", l + 1),
            _ => "Body Text".to_string(),
        },
        ("dropCap", Value::Number(n)) => format!("{n} lines"),
        (_, Value::Number(n)) => pt(n.as_f64().unwrap_or(0.0)),
        ("align", Value::String(s)) => (match s.as_str() {
            "center" => "Centered",
            "right" => "Right",
            "justify" => "Justified",
            "distribute" => "Distributed",
            _ => "Left",
        })
        .to_string(),
        ("color", Value::String(_)) => "Automatic".to_string(),
        ("color", Value::Object(o)) => o.get("Rgb").and_then(hex).unwrap_or_default(),
        (_, Value::Array(_)) if prop != "tabs" => hex(v).unwrap_or_default(),
        ("lineSpacing", Value::Object(o)) => {
            let x = o.get("value").and_then(Value::as_f64).unwrap_or(1.0);
            match o.get("rule").and_then(Value::as_str) {
                Some("atLeast") => format!("At least {}", pt(x)),
                Some("exactly") => format!("Exactly {}", pt(x)),
                _ => format!("{} lines", trim_num(x)),
            }
        }
        (_, Value::String(s)) => camel_words(s),
        _ => return label.to_string(),
    };
    format!("{label}: {value}")
}

/// `1.50` → `1.5`, `12.0` → `12`.
fn trim_num(x: f64) -> String {
    let s = format!("{:.2}", if x.is_finite() { x } else { 0.0 });
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `dotDash` → `Dot dash` (enum values from the document model).
fn camel_words(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for (i, c) in s.chars().take(64).enumerate() {
        if i == 0 {
            out.extend(c.to_uppercase());
        } else if c.is_uppercase() {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
