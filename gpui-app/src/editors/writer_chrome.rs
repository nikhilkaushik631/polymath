//! Writer chrome follows writer/crates/ui-egui/src/{chrome,ribbon,widgets}.rs.
use super::{
    EditorRedo, EditorSave, EditorSaveAs, EditorUndo, EditorView, Engine, writer_canvas::WriterKey,
};
use crate::{
    editors::vector_icons::writer_icon,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use serde_json::json;

fn small(id: &'static str, icon: &str, label: &str, p: Palette) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .h(scaled(26.0))
        .px(scaled(4.0))
        .gap(scaled(3.0))
        .rounded(scaled(5.0))
        .hover(move |s| s.bg(p.hover))
        .child(writer_icon(icon, p.muted, p.accent, 18.0))
        .when(!label.is_empty(), |v| v.child(label.to_owned()))
}
fn group(label: &str, body: Div, p: Palette) -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .h(scaled(96.0))
        .px(scaled(7.0))
        .border_r_1()
        .border_color(p.line)
        .child(body.h(scaled(78.0)))
        .child(
            div()
                .h(scaled(18.0))
                .text_size(scaled(11.0))
                .text_color(p.muted)
                .text_center()
                .child(label.to_owned()),
        )
}
impl EditorView {
    pub(super) fn ribbon_action(
        &mut self,
        id: &str,
        params: serde_json::Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.command(id, params, cx);
        window.focus(&self.writer_focus);
    }
    pub(super) fn render_writer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.writer_popup_refocus
            && (self.writer_popup.is_none()
                || matches!(
                    self.writer_popup,
                    Some(super::writer_controls::WriterPopup::Styles(
                        super::writer_styles::StylesDialog::Manage { .. }
                    ))
                ))
        {
            self.writer_popup_refocus = false;
            window.focus(&self.writer_focus);
        }
        let p = Palette::new(self.dark, WorkspaceAccent::Writer);
        let compact = f32::from(window.bounds().size.width) < 860.0;
        let autosave_on = self.writer_autosaves();
        let Engine::Writer(editor) = &mut self.engine else {
            return div().into_any_element();
        };
        let state = wordcraft_engine::cmd::format::state(&editor.session);
        let mut available_tabs = vec![
            "File",
            "Home",
            "Insert",
            "Draw",
            "Design",
            "Layout",
            "References",
            "Mailings",
            "Review",
            "View",
            "Zotero",
            "Help",
        ];
        if editor.session.sel.focus.path.cell().is_some() {
            available_tabs.extend(["Table Design", "Table Layout"]);
        }
        match wordcraft_engine::cmd::objects::selected(&editor.session) {
            Some((_, wordcraft_engine::doc::para::InlineObject::Image { .. })) => {
                available_tabs.push("Picture Format")
            }
            Some((_, wordcraft_engine::doc::para::InlineObject::Shape { .. })) => {
                available_tabs.push("Shape Format")
            }
            _ => {}
        }
        if editor.session.math.is_some() {
            available_tabs.push("Equation");
        }
        if !available_tabs.contains(&self.ribbon_tab.as_str()) {
            self.ribbon_tab = "Home".into();
        }
        let title = editor
            .session
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Document".into());
        let words = editor.session.word_count();
        let zoom = editor.session.view.zoom;
        let titlebar = div()
            .relative()
            .flex()
            .items_center()
            .h(scaled(38.0))
            .flex_shrink_0()
            .px(scaled(8.0))
            .gap(scaled(5.0))
            .bg(if self.dark {
                rgb(0x232323)
            } else {
                rgb(0xfafafa)
            })
            .child(div().text_color(p.muted).child("AutoSave"))
            .child(
                div()
                    .id("writer-autosave")
                    .tab_index(0)
                    .on_click(cx.listener(|v, _, _, cx| {
                        if v.writer_autosave_eligible() {
                            v.command("file.autosave", json!({}), cx);
                        } else {
                            v.save_as(cx);
                        }
                    }))
                    .bg(if autosave_on { p.accent } else { p.surface })
                    .w(scaled(30.0))
                    .h(scaled(16.0))
                    .rounded_full()
                    .border_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .mt(scaled(2.0))
                            .ml(scaled(if autosave_on { 16.0 } else { 2.0 }))
                            .size(scaled(10.0))
                            .rounded_full()
                            .bg(p.muted),
                    ),
            )
            .child(
                small("writer-save", "save", "", p).on_click(cx.listener(|v, _, _, cx| v.save(cx))),
            )
            .child(
                div()
                    .id("writer-save-as")
                    .px(scaled(9.0))
                    .py(scaled(2.0))
                    .rounded(scaled(8.0))
                    .border_1()
                    .border_color(p.line)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Save As")
                    .on_click(cx.listener(|v, _, _, cx| v.save_as(cx))),
            )
            .child(small("writer-undo", "undo", "", p).on_click(
                cx.listener(|v, _, w, cx| v.ribbon_action("edit.undo", json!({}), w, cx)),
            ))
            .child(small("writer-redo", "redo", "", p).on_click(
                cx.listener(|v, _, w, cx| v.ribbon_action("edit.redo", json!({}), w, cx)),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_center()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!(
                        "{title} — {}",
                        if self.dirty() { "Edited" } else { "Saved" }
                    )),
            )
            .when(!compact, |bar| {
                bar.child(div().w(scaled(250.0)).child(self.writer_search.clone()))
            })
            .when(compact, |bar| {
                bar.child(
                    small("writer-command-search", "search", "", p)
                        .on_click(cx.listener(|v, _, _, cx| v.writer_command_search("Home", cx))),
                )
            });
        let mut tabs = div()
            .id("writer-tabs")
            .overflow_x_scroll()
            .flex()
            .items_center()
            .h(scaled(30.0))
            .flex_shrink_0()
            .px(scaled(8.0))
            .border_b_1()
            .border_color(p.line)
            .bg(p.surface);
        for tab in available_tabs {
            let active = self.ribbon_tab == tab;
            tabs = tabs.child(
                div()
                    .id(tab)
                    .flex_shrink_0()
                    .h_full()
                    .px(scaled(9.0))
                    .flex()
                    .items_center()
                    .text_size(scaled(13.0))
                    .text_color(if active { p.accent } else { p.ink })
                    .border_b_2()
                    .border_color(if active { p.accent } else { p.surface })
                    .child(tab)
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.ribbon_tab = tab.into();
                        cx.notify();
                    })),
            );
        }
        let clipboard = div()
            .flex()
            .items_start()
            .gap(scaled(3.0))
            .child(
                div()
                    .id("paste-big")
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .w(scaled(50.0))
                    .h_full()
                    .child(writer_icon("paste", p.muted, p.accent, 32.0))
                    .child("Paste ▾")
                    .on_click(cx.listener(|v, _, w, cx| {
                        let text = cx
                            .read_from_clipboard()
                            .and_then(|i| i.text())
                            .unwrap_or_default();
                        v.ribbon_action("edit.paste", json!({"text":text}), w, cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(small("writer-cut", "cut", "Cut", p).on_click(cx.listener(
                        |v, _, w, cx| {
                            v.writer_key(
                                &WriterKey {
                                    id: "edit.cut".into(),
                                    extend: false,
                                },
                                cx,
                            );
                            w.focus(&v.writer_focus);
                        },
                    )))
                    .child(
                        small("writer-copy", "copy", "Copy", p).on_click(cx.listener(
                            |v, _, w, cx| {
                                v.writer_key(
                                    &WriterKey {
                                        id: "edit.copy".into(),
                                        extend: false,
                                    },
                                    cx,
                                );
                                w.focus(&v.writer_focus);
                            },
                        )),
                    )
                    .child(
                        small("writer-painter", "painter", "Format", p).on_click(cx.listener(
                            |v, _, w, cx| v.ribbon_action("edit.formatPainter", json!({}), w, cx),
                        )),
                    ),
            );
        let font = state["font"].as_str().unwrap_or("Calibri").to_owned();
        let font_size = state["size"].as_f64().unwrap_or(11.0);
        if !self.writer_font.focus_handle(cx).is_focused(window) {
            self.writer_font.update(cx, |v, cx| v.set_text(&font, cx));
        }
        if !self.writer_size.focus_handle(cx).is_focused(window) {
            self.writer_size
                .update(cx, |v, cx| v.set_text(&format!("{font_size}"), cx));
        }
        let font_top =
            div()
                .flex()
                .gap(scaled(3.0))
                .child(
                    div()
                        .w(scaled(150.0))
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(8.0))
                        .overflow_hidden()
                        .child(self.writer_font.clone()),
                )
                .child(
                    div()
                        .w(scaled(52.0))
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(8.0))
                        .overflow_hidden()
                        .child(self.writer_size.clone()),
                )
                .child(small("font-grow", "grow", "", p).on_click(
                    cx.listener(|v, _, w, cx| v.ribbon_action("format.growFont", json!({}), w, cx)),
                ))
                .child(small("font-shrink", "shrink", "", p).on_click(cx.listener(
                    |v, _, w, cx| v.ribbon_action("format.shrinkFont", json!({}), w, cx),
                )))
                .child(small("font-case", "case", "", p).on_click(
                    cx.listener(|v, _, w, cx| v.writer_control("format.changeCase", w, cx)),
                ))
                .child(small("font-clear", "clear", "", p).on_click(
                    cx.listener(|v, _, w, cx| v.ribbon_action("format.clear", json!({}), w, cx)),
                ));
        let mut font_bottom = div().flex().gap(scaled(2.0));
        for (id, icon, key) in [
            ("format.bold", "bold", "bold"),
            ("format.italic", "italic", "italic"),
            ("format.underline", "underline", "underline"),
            ("format.strikethrough", "strike", "strike"),
            ("format.subscript", "subscript", "subscript"),
            ("format.superscript", "superscript", "superscript"),
            ("format.border", "charborder", "border"),
        ] {
            let selected = state[key].as_bool().unwrap_or(false);
            font_bottom = font_bottom.child(
                small(id, icon, "", p)
                    .when(selected, |v| {
                        v.bg(p.hover).border_1().border_color(p.accent)
                    })
                    .on_click(
                        cx.listener(move |v, _, w, cx| v.ribbon_action(id, json!({}), w, cx)),
                    ),
            );
        }
        for (id, icon) in [
            ("format.effectsMenu", "effects"),
            ("format.highlight", "highlight"),
            ("format.color", "fontcolor"),
        ] {
            font_bottom = font_bottom.child(
                small(id, icon, "", p)
                    .on_click(cx.listener(move |v, _, w, cx| v.writer_control(id, w, cx))),
            );
        }
        let mut paragraph_top = div().flex().gap(scaled(2.0));
        for (id, icon) in [
            ("para.bullets", "bullets"),
            ("para.numbering", "numbering"),
            ("para.multilevel", "multilevel"),
            ("para.outdent", "outdent"),
            ("para.indent", "indent"),
            ("para.sort", "sort"),
            ("view.marks", "marks"),
        ] {
            paragraph_top =
                paragraph_top.child(small(id, icon, "", p).on_click(
                    cx.listener(move |v, _, w, cx| v.ribbon_action(id, json!({}), w, cx)),
                ));
        }
        let mut paragraph_bottom = div().flex().gap(scaled(2.0));
        for (align, icon) in [
            ("left", "alignLeft"),
            ("center", "alignCenter"),
            ("right", "alignRight"),
            ("justify", "justify"),
        ] {
            paragraph_bottom =
                paragraph_bottom.child(small(icon, icon, "", p).on_click(cx.listener(
                    move |v, _, w, cx| v.ribbon_action("para.align", json!({"value":align}), w, cx),
                )));
        }
        for (id, icon) in [
            ("para.lineSpacing", "lineSpacing"),
            ("para.shading", "shading"),
            ("para.borders", "borders"),
        ] {
            paragraph_bottom = paragraph_bottom.child(
                small(id, icon, "", p)
                    .on_click(cx.listener(move |v, _, w, cx| v.writer_control(id, w, cx))),
            );
        }
        let styles = self.writer_style_gallery(p, cx);
        let groups = div()
            .flex()
            .child(group("Clipboard", clipboard, p))
            .child(
                group(
                    "Font",
                    div()
                        .flex()
                        .flex_col()
                        .gap(scaled(3.0))
                        .child(font_top)
                        .child(font_bottom),
                    p,
                )
                .child(
                    small("home-font-dialog", "launcher", "", p)
                        .absolute()
                        .right(scaled(2.))
                        .bottom_0()
                        .w(scaled(18.))
                        .h(scaled(18.))
                        .p_0()
                        .tooltip(move |_, cx| crate::components::tooltip("Font Dialog", p, cx))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.writer_open_font(window, cx)),
                        ),
                ),
            )
            .child(
                group(
                    "Paragraph",
                    div()
                        .flex()
                        .flex_col()
                        .gap(scaled(3.0))
                        .child(paragraph_top)
                        .child(paragraph_bottom),
                    p,
                )
                .child(
                    small("home-paragraph-dialog", "launcher", "", p)
                        .absolute()
                        .right(scaled(2.))
                        .bottom_0()
                        .w(scaled(18.))
                        .h(scaled(18.))
                        .p_0()
                        .tooltip(move |_, cx| {
                            crate::components::tooltip("Paragraph Settings", p, cx)
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.writer_open_paragraph(false, window, cx)
                        })),
                ),
            )
            .child(
                group("Styles", div().child(styles), p).child(
                    small("home-styles-pane", "launcher", "", p)
                        .absolute()
                        .right(scaled(2.))
                        .bottom_0()
                        .w(scaled(18.))
                        .h(scaled(18.))
                        .p_0()
                        .tooltip(move |_, cx| crate::components::tooltip("Styles Pane", p, cx))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ribbon_action("view.stylesPane", json!({"value":true}), window, cx)
                        })),
                ),
            )
            .child(group(
                "Editing",
                div()
                    .flex()
                    .flex_col()
                    .child(
                        small("home-find", "find", "Find ▾", p).on_click(cx.listener(
                            |this, _, window, cx| this.writer_control("ui.findMenu", window, cx),
                        )),
                    )
                    .child(small("home-replace", "replace", "Replace", p).on_click(
                        cx.listener(|this, _, window, cx| this.writer_open_find(true, window, cx)),
                    ))
                    .child(
                        small("home-select", "select", "Select ▾", p).on_click(cx.listener(
                            |this, _, window, cx| this.writer_control("ui.selectMenu", window, cx),
                        )),
                    ),
                p,
            ));
        let groups = if self.ribbon_tab == "Home" {
            groups
        } else {
            self.writer_other_ribbon(p, cx)
        };
        let ribbon = div()
            .id("writer-ribbon")
            .flex()
            .h(scaled(106.0))
            .flex_shrink_0()
            .overflow_x_scroll()
            .px(scaled(8.0))
            .py(scaled(5.0))
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(groups.flex_shrink_0());
        let workspace = self.writer_page_workspace(p, window, cx);
        let workspace = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(workspace)
            .children(self.writer_side_panels(p, cx));
        let status = div()
            .id("writer-status")
            .overflow_x_scroll()
            .flex()
            .items_center()
            .h(scaled(26.0))
            .flex_shrink_0()
            .px(scaled(10.0))
            .gap(scaled(12.0))
            .border_t_1()
            .border_color(p.line)
            .bg(p.surface)
            .text_size(scaled(12.0))
            .text_color(p.muted)
            .child(
                div()
                    .id("writer-go-to-page")
                    .flex_shrink_0()
                    .child(format!("Page {} of {}", self.page + 1, self.pages))
                    .on_click(cx.listener(|v, _, w, cx| v.writer_control("edit.goto", w, cx))),
            )
            .child(format!("{words} words"))
            .child("English (United States)")
            .child(div().flex_1())
            .child(self.status.clone())
            .child(small("writer-zoom-out", "zoomOut", "−", p).on_click(
                cx.listener(|v, _, w, cx| v.ribbon_action("view.zoomOut", json!({}), w, cx)),
            ))
            .child(format!("{:.0}%", zoom * 100.0))
            .child(small("writer-zoom-in", "zoomIn", "+", p).on_click(
                cx.listener(|v, _, w, cx| v.ribbon_action("view.zoomIn", json!({}), w, cx)),
            ));
        let popup = self.writer_popup_view(p, cx);
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .text_size(scaled(13.0))
            .text_color(p.ink)
            .key_context("PolymathEditor WriterCanvas")
            .track_focus(&self.writer_focus)
            .on_action(cx.listener(|v, key: &WriterKey, window, cx| {
                if matches!(key.id.as_str(), "edit.find" | "edit.replace") {
                    v.writer_open_find(key.id == "edit.replace", window, cx);
                } else if key.id == "insert.field" {
                    v.writer_open_field(window, cx);
                } else if key.id == "canvas.cancel"
                    && matches!(
                        v.writer_popup,
                        Some(super::writer_controls::WriterPopup::Styles(_))
                    )
                {
                    v.writer_cancel_style(cx);
                } else if key.id == "canvas.cancel" && v.writer_popup.is_some() {
                    v.writer_popup = None;
                    v.writer_form_subscriptions.clear();
                    window.focus(&v.writer_focus);
                    cx.notify();
                } else {
                    v.writer_key(key, cx);
                }
                cx.stop_propagation();
            }))
            .on_action(
                cx.listener(|v, _: &EditorUndo, _, cx| v.command("edit.undo", json!({}), cx)),
            )
            .on_action(
                cx.listener(|v, _: &EditorRedo, _, cx| v.command("edit.redo", json!({}), cx)),
            )
            .on_action(cx.listener(|v, _: &EditorSave, _, cx| v.save(cx)))
            .on_action(cx.listener(|v, _: &EditorSaveAs, _, cx| v.save_as(cx)))
            .child(titlebar)
            .child(tabs)
            .child(ribbon)
            .child(workspace)
            .child(status)
            .children(popup)
            .into_any_element()
    }
}
