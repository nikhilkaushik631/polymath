//! Original formula point mode, reference colours and function assistance.
use super::*;
#[path = "sheets_formula_model.rs"]
pub(super) mod model;

#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(no_json)]
pub(super) struct FormulaKey {
    pub key: String,
    pub shift: bool,
}
pub(super) fn bind_keys(cx: &mut App) {
    for key in ["up", "down", "left", "right", "tab", "escape", "f4"] {
        cx.bind_keys([KeyBinding::new(
            key,
            FormulaKey {
                key: key.into(),
                shift: false,
            },
            Some("SheetsFormulaEditor > PolymathTextInput"),
        )]);
        if matches!(key, "up" | "down" | "left" | "right" | "tab") {
            cx.bind_keys([KeyBinding::new(
                &format!("shift-{key}"),
                FormulaKey {
                    key: key.into(),
                    shift: true,
                },
                Some("SheetsFormulaEditor > PolymathTextInput"),
            )]);
        }
    }
}

pub(super) fn measure(
    target: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    cx: &Context<EditorView>,
) -> AnyElement {
    let owner = cx.entity().downgrade();
    canvas(
        move |bounds, _, cx| {
            if bounds.size.width > px(1.)
                && bounds.size.height > px(1.)
                && target.replace(bounds) != bounds
            {
                let _ = owner.update(cx, |_, cx| cx.notify());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
    .into_any_element()
}

fn functions() -> &'static Vec<Value> {
    static FUNCTIONS: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    FUNCTIONS.get_or_init(gridcraft_engine::cmd::formulas::function_list)
}
fn names() -> &'static Vec<String> {
    static NAMES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        functions()
            .iter()
            .filter_map(|v| v["name"].as_str().map(str::to_owned))
            .collect()
    })
}

impl EditorView {
    pub(super) fn sync_sheet_formula(&mut self, window: &Window, cx: &mut Context<Self>) {
        let editing =
            self.draft || self.sheet_ui.in_cell || self.input.focus_handle(cx).is_focused(window);
        if !editing {
            self.sheet_ui.formula = None;
            self.input
                .update(cx, |v, cx| v.set_highlights(Vec::new(), cx));
            return;
        }
        let Engine::Sheets(editor) = &self.engine else {
            return;
        };
        let Some(doc) = editor.session.active() else {
            return;
        };
        let input = self.input.read(cx);
        let text = input.text().to_owned();
        let caret = input.cursor_byte();
        let edit = self.sheet_ui.formula.get_or_insert_with(|| {
            model::EditState::new(
                doc.wb.active_sheet,
                doc.selection.active,
                text.clone(),
                true,
                !self.sheet_ui.in_cell,
            )
        });
        if edit.cell != doc.selection.active || edit.sheet != doc.wb.active_sheet {
            *edit = model::EditState::new(
                doc.wb.active_sheet,
                doc.selection.active,
                text.clone(),
                true,
                !self.sheet_ui.in_cell,
            );
        }
        if edit.text != text {
            edit.point = None;
            edit.point_cell = None;
        }
        edit.text = text;
        edit.caret = edit.text[..caret].chars().count();
        edit.update_autocomplete(names());
        let ranges = if edit.is_formula() {
            model::formula_refs(&edit.text)
                .into_iter()
                .map(|(a, b, _, _, color)| (a..b, rgb(model::REF_COLORS[color]).into()))
                .collect()
        } else {
            Vec::new()
        };
        self.input
            .update(cx, |input, cx| input.set_highlights(ranges, cx));
    }
    /// Apply a programmatic formula edit through the native input's edit/history path.
    fn apply_sheet_formula(
        &mut self,
        next: model::EditState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let old = self.input.read(cx).text().to_owned();
        let (range, replacement) = edit_difference(&old, &next.text);
        let accepted = self.input.update(cx, |input, cx| {
            if !input.set_selection_bytes(range, cx) {
                return false;
            }
            if old != next.text {
                input.replace_text_in_range(None, &replacement, window, cx);
            }
            let caret = next.byte_caret();
            input.set_selection_bytes(caret..caret, cx)
        });
        if accepted {
            self.sheet_ui.formula = Some(next);
            self.draft = true;
            window.focus(&self.input.focus_handle(cx));
            cx.notify();
        }
        accepted
    }
    pub(super) fn sheet_point_formula(
        &mut self,
        cell: CellRef,
        down: bool,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.sync_sheet_formula(window, cx);
        let Some(mut edit) = self.sheet_ui.formula.clone().filter(|e| e.can_point()) else {
            return false;
        };
        if down && (!extend || edit.point.is_none()) {
            self.sheet_ui.reference_anchor = if extend {
                edit.point_cell.unwrap_or(edit.cell)
            } else {
                cell
            };
        }
        let reference = RangeRef::new(self.sheet_ui.reference_anchor, cell).a1();
        edit.insert_ref(&reference);
        edit.point_cell = Some(cell);
        self.apply_sheet_formula(edit, window, cx)
    }
    pub(super) fn sheet_formula_command(
        &mut self,
        key: &str,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.input.focus_handle(cx).is_focused(window) || self.sheet_ui.dialog.is_some() {
            return false;
        }
        self.sync_sheet_formula(window, cx);
        let Some(mut edit) = self.sheet_ui.formula.clone() else {
            return false;
        };
        let mut handled = true;
        match key {
            "f4" => {
                model::cycle_anchor(&mut edit);
                self.apply_sheet_formula(edit, window, cx);
            }
            "up" | "down" if !edit.autocomplete.is_empty() => {
                let count = edit.autocomplete.len();
                edit.ac_index = if key == "up" {
                    (edit.ac_index + count - 1) % count
                } else {
                    (edit.ac_index + 1) % count
                };
                self.sheet_ui.formula = Some(edit);
                cx.notify();
            }
            "tab" if !edit.autocomplete.is_empty() => {
                edit.accept_autocomplete();
                self.apply_sheet_formula(edit, window, cx);
            }
            "up" | "down" | "left" | "right" if edit.can_point() => {
                let from = edit.point_cell.unwrap_or(edit.cell);
                let (dr, dc) = match key {
                    "up" => (-1, 0),
                    "down" => (1, 0),
                    "left" => (0, -1),
                    _ => (0, 1),
                };
                let cell = CellRef::new(
                    (from.row as i64 + dr).clamp(0, MAX_ROWS as i64 - 1) as u32,
                    (from.col as i64 + dc).clamp(0, MAX_COLS as i64 - 1) as u32,
                );
                self.sheet_point_formula(cell, true, shift, window, cx);
            }
            "escape" => {
                self.refresh_input(cx);
                self.sheet_ui.in_cell = false;
                self.sheet_ui.formula = None;
                self.sheet_ui.drag = false;
                window.focus(&self.sheet_ui.focus);
                cx.notify();
            }
            "tab" => {
                if self.sheet_commit_draft(cx) {
                    self.sheet_ui.in_cell = false;
                    self.sheet_move(0, if shift { -1 } else { 1 }, false, cx);
                    window.focus(&self.sheet_ui.focus);
                }
            }
            _ => handled = false,
        }
        if handled {
            cx.stop_propagation();
        }
        handled
    }
    pub(super) fn sheet_formula_assistance(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let edit = self
            .sheet_ui
            .formula
            .as_ref()
            .filter(|edit| edit.is_formula())?;
        if edit.autocomplete.is_empty() && edit.current_function().is_none() {
            return None;
        }
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let body = self.sheet_ui.body_bounds.get();
        let anchor = self.sheet_ui.formula_bounds.get();
        if body.size.width <= scaled(30.) || anchor.size.width <= px(1.) {
            return None;
        }
        let width = scaled(400.).min(body.size.width - scaled(24.));
        let left = (anchor.left() - body.left())
            .max(scaled(12.))
            .min(body.size.width - width - scaled(12.));
        let below = anchor.bottom() - body.top() + scaled(4.);
        let available = (body.size.height - below - scaled(12.)).max(px(0.));
        let height = scaled(230.).min(if available >= scaled(100.) {
            available
        } else {
            (anchor.top() - body.top() - scaled(16.)).max(scaled(40.))
        });
        let top = if available >= scaled(100.) {
            below
        } else {
            (anchor.top() - body.top() - height - scaled(4.)).max(scaled(12.))
        };
        let mut popup = div()
            .id("sheet-formula-assistance")
            .absolute()
            .left(left)
            .top(top)
            .w(width)
            .max_h(height)
            .overflow_y_scroll()
            .p(scaled(6.))
            .border_1()
            .border_color(p.line)
            .bg(p.surface)
            .shadow_md();
        for (index, name) in edit.autocomplete.iter().enumerate() {
            let selected = index == edit.ac_index;
            popup = popup.child(
                div()
                    .id(("sheet-function-completion", index))
                    .px(scaled(8.))
                    .py(scaled(4.))
                    .bg(if selected { p.canvas } else { p.surface })
                    .cursor_pointer()
                    .child(name.clone())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |v, _, w, cx| {
                            if let Some(mut edit) = v.sheet_ui.formula.clone() {
                                edit.ac_index = index;
                                edit.accept_autocomplete();
                                v.apply_sheet_formula(edit, w, cx);
                            }
                            w.prevent_default();
                            cx.stop_propagation();
                        }),
                    ),
            );
        }
        if let Some((name, arg)) = edit.current_function() {
            if let Some(info) = functions()
                .iter()
                .find(|f| f["name"].as_str() == Some(name.as_str()))
            {
                popup = popup
                    .child(
                        div()
                            .px(scaled(8.))
                            .py(scaled(4.))
                            .whitespace_normal()
                            .child(info["signature"].as_str().unwrap_or(&name).to_owned()),
                    )
                    .child(
                        div()
                            .px(scaled(8.))
                            .text_color(p.muted)
                            .text_size(scaled(11.))
                            .child(format!("Argument {}", arg + 1)),
                    );
            }
        }
        Some(popup.into_any_element())
    }
}

/// Minimal UTF-8 edit so completion/point insertion preserves local input undo.
fn edit_difference(old: &str, new: &str) -> (std::ops::Range<usize>, String) {
    let prefix = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    let suffix = old[prefix..]
        .chars()
        .rev()
        .zip(new[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    (
        prefix..old.len() - suffix,
        new[prefix..new.len() - suffix].to_owned(),
    )
}
#[cfg(test)]
mod tests {
    #[::core::prelude::v1::test]
    fn native_formula_replacement_keeps_unicode_boundaries() {
        assert_eq!(
            super::edit_difference("=IF(\"你好\",A1)", "=IF(\"你好\",$A$1)"),
            (13..14, "$A$".into())
        );
    }
}
