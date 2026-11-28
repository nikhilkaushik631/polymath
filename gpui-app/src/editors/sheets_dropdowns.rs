//! Original header filter and in-cell validation lists. Values load off the UI thread.
use super::*;
use gridcraft_engine::model::{AutoFilter, Validation, ValidationKind, Workbook};

#[derive(Clone)]
pub(super) enum DropdownKind {
    Filter { range: RangeRef, column: u32 },
    Validation { cell: CellRef, rule: Validation },
}
pub(super) struct Dropdown {
    kind: DropdownKind,
    snapshot: Arc<Workbook>,
    serial: u64,
    anchor: Point<Pixels>,
    preferred_width: Pixels,
    values: Vec<(String, bool)>,
    rows: ListState,
    focus: FocusHandle,
    pending_focus: bool,
    loading: bool,
    error: Option<String>,
}
actions!(sheets_dropdowns, [CloseDropdown]);
pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        CloseDropdown,
        Some("SheetsDropdown"),
    )]);
}

fn collect_values(workbook: &Workbook, sheet: usize, kind: &DropdownKind) -> Vec<(String, bool)> {
    match kind {
        DropdownKind::Filter { range, column } => {
            // A table need not have an active worksheet criterion yet. This
            // read-only snapshot supplies its range without dirtying the document.
            let mut snapshot = workbook.clone();
            if let Some(sheet) = snapshot.sheet_mut(sheet) {
                if sheet
                    .autofilter
                    .as_ref()
                    .is_none_or(|filter| filter.range != *range)
                {
                    sheet.autofilter = Some(AutoFilter {
                        range: *range,
                        criteria: Vec::new(),
                    });
                }
            }
            gridcraft_engine::cmd::data::filter_values(&snapshot, sheet, *column)
        }
        DropdownKind::Validation { rule, .. } => {
            gridcraft_engine::cmd::data::list_items(workbook, sheet, rule)
                .into_iter()
                .map(|value| (value, true))
                .collect()
        }
    }
}
fn filter_params(range: RangeRef, column: u32, values: &[(String, bool)], clear: bool) -> Value {
    let column = gridcraft_engine::core::col_to_letters(column);
    if clear || values.iter().all(|(_, checked)| *checked) {
        return json!({"range":range.a1(),"column":column,"clear":true});
    }
    let blanks = values
        .iter()
        .any(|(value, checked)| value == "(Blanks)" && *checked);
    let values = values
        .iter()
        .filter(|(value, checked)| *checked && value != "(Blanks)")
        .map(|(value, _)| value.clone())
        .collect::<Vec<_>>();
    json!({"range":range.a1(),"column":column,"values":values,"blanks":blanks})
}
impl EditorView {
    pub(super) fn open_sheet_dropdown(
        &mut self,
        kind: DropdownKind,
        anchor: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if !self.sheet_commit_draft(cx) {
            return;
        }
        if self.sheet_ui.dropdown_worker {
            self.status = "The previous list is still loading. Try again when it finishes.".into();
            cx.notify();
            return;
        }
        let Engine::Sheets(editor) = &self.engine else {
            return;
        };
        let Some(doc) = editor.session.active() else {
            return;
        };
        let snapshot = doc.wb.clone();
        let sheet = snapshot.active_sheet;
        let preferred_width = match &kind {
            DropdownKind::Filter { .. } => scaled(230.),
            DropdownKind::Validation { cell, .. } => snapshot
                .active()
                .map(|sheet| {
                    px(sheet.col_width(cell.col)
                        * SheetGeometry::new(sheet, self.sheet_ui.scroll).z)
                    .max(scaled(100.))
                })
                .unwrap_or(scaled(100.)),
        };
        self.sheet_ui.dropdown_serial = self.sheet_ui.dropdown_serial.wrapping_add(1);
        let serial = self.sheet_ui.dropdown_serial;
        self.sheet_ui.dropdown = Some(Dropdown {
            kind: kind.clone(),
            snapshot: snapshot.clone(),
            serial,
            anchor,
            preferred_width,
            values: Vec::new(),
            rows: ListState::new(0, ListAlignment::Top, scaled(100.)),
            focus: cx.focus_handle().tab_stop(true),
            pending_focus: true,
            loading: true,
            error: None,
        });
        self.sheet_ui.dropdown_worker = true;
        self.sheet_ui.menu = None;
        self.sheet_ui.drag = false;
        self.sheet_ui.in_cell = false;
        self.status.clear();
        let work = cx
            .background_executor()
            .spawn(async move { collect_values(&snapshot, sheet, &kind) });
        cx.spawn(async move |this, cx| {
            let values = work.await;
            let _ = this.update(cx, |view, cx| {
                view.sheet_ui.dropdown_worker = false;
                let current = match &view.engine {
                    Engine::Sheets(editor) => editor.session.active().map(|doc| doc.wb.clone()),
                    _ => None,
                };
                if let Some(dropdown) = view
                    .sheet_ui
                    .dropdown
                    .as_mut()
                    .filter(|d| d.serial == serial)
                {
                    dropdown.loading = false;
                    if current
                        .as_ref()
                        .is_some_and(|snapshot| Arc::ptr_eq(snapshot, &dropdown.snapshot))
                    {
                        dropdown.rows.reset(values.len());
                        dropdown.values = values;
                    } else {
                        dropdown.error = Some(
                            "The workbook changed. Reopen this list to load its current values."
                                .into(),
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn current_sheet_dropdown(&mut self, cx: &mut Context<Self>) -> bool {
        let current = match &self.engine {
            Engine::Sheets(editor) => editor.session.active().map(|doc| &doc.wb),
            _ => None,
        };
        let Some(dropdown) = &mut self.sheet_ui.dropdown else {
            return false;
        };
        if dropdown.loading || dropdown.error.is_some() {
            return false;
        }
        if current.is_none_or(|snapshot| !Arc::ptr_eq(snapshot, &dropdown.snapshot)) {
            dropdown.error =
                Some("The workbook changed. Reopen this list to load its current values.".into());
            cx.notify();
            return false;
        }
        true
    }
    pub(super) fn close_sheet_dropdown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet_ui.dropdown = None;
        window.focus(&self.sheet_ui.focus);
        cx.notify();
    }
    fn apply_sheet_filter(&mut self, clear: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.current_sheet_dropdown(cx) {
            return;
        }
        let Some(dropdown) = &self.sheet_ui.dropdown else {
            return;
        };
        let DropdownKind::Filter { range, column } = dropdown.kind else {
            return;
        };
        let params = filter_params(range, column, &dropdown.values, clear);
        self.sheet_run("data.filterBy", params, cx);
        if self.status.is_empty() {
            self.close_sheet_dropdown(window, cx);
        }
    }
    fn sort_sheet_dropdown(
        &mut self,
        ascending: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.current_sheet_dropdown(cx) {
            return;
        }
        let Some(dropdown) = &self.sheet_ui.dropdown else {
            return;
        };
        let DropdownKind::Filter { range, column } = dropdown.kind else {
            return;
        };
        self.sheet_run(
            if ascending {
                "data.sortAscending"
            } else {
                "data.sortDescending"
            },
            json!({"range":range.a1(),"column":gridcraft_engine::core::col_to_letters(column)}),
            cx,
        );
        if self.status.is_empty() {
            self.close_sheet_dropdown(window, cx);
        }
    }
    fn choose_sheet_list_value(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.current_sheet_dropdown(cx) {
            return;
        }
        let Some(dropdown) = &self.sheet_ui.dropdown else {
            return;
        };
        let DropdownKind::Validation { cell, .. } = dropdown.kind else {
            return;
        };
        let Some((value, _)) = dropdown.values.get(index) else {
            return;
        };
        self.sheet_run("cell.set", json!({"cell":cell.a1(),"input":value}), cx);
        if self.status.is_empty() {
            self.close_sheet_dropdown(window, cx);
        }
    }
    pub(super) fn sheet_dropdown(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dropdown = self.sheet_ui.dropdown.as_mut()?;
        if dropdown.pending_focus {
            window.focus(&dropdown.focus);
            dropdown.pending_focus = false;
        }
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let body = self.sheet_ui.body_bounds.get();
        let pad = scaled(12.);
        let width = dropdown
            .preferred_width
            .min((body.size.width - pad * 2.).max(px(1.)));
        let max_height = (body.size.height - pad * 2.).max(px(1.));
        let x = (dropdown.anchor.x - body.left())
            .max(pad)
            .min((body.size.width - width - pad).max(pad));
        let desired = scaled(if matches!(dropdown.kind, DropdownKind::Filter { .. }) {
            360.
        } else {
            220.
        })
        .min(max_height);
        let y = (dropdown.anchor.y - body.top() + scaled(2.))
            .max(pad)
            .min((body.size.height - desired - pad).max(pad));
        let filter = matches!(dropdown.kind, DropdownKind::Filter { .. });
        let loaded = !dropdown.loading && dropdown.error.is_none();
        let all = dropdown.values.iter().all(|(_, checked)| *checked);
        let rows = dropdown.rows.clone();
        let count = dropdown.values.len();
        let mut panel = div()
            .id("sheet-value-dropdown")
            .absolute()
            .left(x)
            .top(y)
            .w(width)
            .max_h(max_height)
            .flex()
            .flex_col()
            .gap(scaled(4.))
            .p(scaled(6.))
            .min_w_0()
            .overflow_y_scroll()
            .border_1()
            .border_color(p.line)
            .bg(p.surface)
            .shadow_md()
            .track_focus(&dropdown.focus)
            .key_context("SheetsDropdown")
            .on_action(cx.listener(|v, _: &CloseDropdown, w, cx| {
                v.close_sheet_dropdown(w, cx);
                cx.stop_propagation();
            }))
            .on_mouse_down_out(cx.listener(|v, event: &MouseDownEvent, w, cx| {
                if event.button == MouseButton::Left {
                    v.close_sheet_dropdown(w, cx);
                    cx.stop_propagation();
                }
            }));
        if filter {
            panel = panel
                .child(
                    button(
                        "sheet-filter-sort-up",
                        "↑  Sort Ascending",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(|v, _, w, cx| v.sort_sheet_dropdown(true, w, cx))),
                )
                .child(
                    button(
                        "sheet-filter-sort-down",
                        "↓  Sort Descending",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(|v, _, w, cx| v.sort_sheet_dropdown(false, w, cx))),
                )
                .child(
                    div()
                        .px(scaled(6.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Filter"),
                );
        }
        if let Some(error) = dropdown.error.clone() {
            panel = panel.child(div().whitespace_normal().child(error));
        } else if dropdown.loading {
            panel = panel.child(div().child("Loading values…"));
        } else {
            if filter {
                panel = panel.child(
                    div()
                        .id("sheet-filter-select-all")
                        .px(scaled(6.))
                        .py(scaled(4.))
                        .cursor_pointer()
                        .child(format!("{} (Select All)", if all { "☑" } else { "☐" }))
                        .on_click(cx.listener(move |v, _, _, cx| {
                            if let Some(dropdown) = &mut v.sheet_ui.dropdown {
                                for (_, checked) in &mut dropdown.values {
                                    *checked = !all;
                                }
                                cx.notify();
                            }
                        })),
                );
            }
            let list_height = scaled((count.min(10).max(1) * 24) as f32)
                .min((max_height - scaled(if filter { 155. } else { 16. })).max(scaled(40.)));
            panel = panel.child(
                list(
                    rows,
                    cx.processor(move |v, index: usize, _, cx| {
                        let Some((value, checked)) = v
                            .sheet_ui
                            .dropdown
                            .as_ref()
                            .and_then(|d| d.values.get(index))
                            .cloned()
                        else {
                            return div().into_any_element();
                        };
                        div()
                            .id(("sheet-list-value", index))
                            .min_h(scaled(24.))
                            .px(scaled(6.))
                            .py(scaled(3.))
                            .w_full()
                            .min_w_0()
                            .whitespace_normal()
                            .cursor_pointer()
                            .child(if filter {
                                format!("{} {value}", if checked { "☑" } else { "☐" })
                            } else {
                                value
                            })
                            .on_click(cx.listener(move |v, _, w, cx| {
                                if filter {
                                    if let Some((_, checked)) = v
                                        .sheet_ui
                                        .dropdown
                                        .as_mut()
                                        .and_then(|d| d.values.get_mut(index))
                                    {
                                        *checked = !*checked;
                                        cx.notify();
                                    }
                                } else {
                                    v.choose_sheet_list_value(index, w, cx);
                                }
                            }))
                            .into_any_element()
                    }),
                )
                .h(list_height)
                .flex_shrink_0(),
            );
            if count == 0 {
                panel = panel.child(div().text_color(p.muted).child("No list values."));
            }
        }
        if filter {
            panel = panel.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(scaled(4.))
                    .child(
                        button(
                            "sheet-filter-clear",
                            "Clear Filter",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(move |v, _, w, cx| {
                            if loaded {
                                v.apply_sheet_filter(true, w, cx);
                            }
                        })),
                    )
                    .child(
                        button("sheet-filter-apply", "Apply", p, ButtonVariant::Primary).on_click(
                            cx.listener(move |v, _, w, cx| {
                                if loaded {
                                    v.apply_sheet_filter(false, w, cx);
                                }
                            }),
                        ),
                    ),
            );
        }
        Some(panel.into_any_element())
    }
    pub(super) fn sheet_dropdown_buttons(
        &self,
        g: &SheetGeometry,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Engine::Sheets(editor) = &self.engine else {
            return Vec::new();
        };
        let Some(doc) = editor.session.active() else {
            return Vec::new();
        };
        let Some(sheet) = doc.wb.active() else {
            return Vec::new();
        };
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let origin = self.sheet_ui.bounds.get().origin;
        let mut buttons = Vec::new();
        let mut headers = std::collections::BTreeMap::new();
        let columns = visible_axis(
            &g.cols,
            g.freeze.1,
            self.sheet_ui.scroll[0],
            width,
            g.z,
            MAX_COLS,
        );
        if let Some(filter) = &sheet.autofilter {
            for column in columns.iter().copied().filter(|column| {
                *column >= filter.range.start.col && *column <= filter.range.end.col
            }) {
                headers.insert(
                    CellRef::new(filter.range.start.row, column),
                    (
                        filter.range,
                        filter
                            .criteria
                            .iter()
                            .any(|(offset, _)| filter.range.start.col + offset == column),
                    ),
                );
            }
        }
        for table in &sheet.tables {
            if table.header_row && table.filter_button {
                for column in columns.iter().copied().filter(|column| {
                    *column >= table.range.start.col && *column <= table.range.end.col
                }) {
                    headers
                        .entry(CellRef::new(table.range.start.row, column))
                        .or_insert((table.range, false));
                }
            }
        }
        for (cell, (range, active)) in headers {
            let edge = (sheet.row_height(cell.row) * g.z - 4.).clamp(10., 18.);
            let x = g.x(cell.col) + sheet.col_width(cell.col) * g.z - edge - 2.;
            let y = g.y(cell.row) + sheet.row_height(cell.row) * g.z - edge - 2.;
            let min_x = if cell.col >= g.freeze.1 {
                g.header[0] + g.cols.start(g.freeze.1) as f32 * g.z
            } else {
                g.header[0]
            };
            let min_y = if cell.row >= g.freeze.0 {
                g.header[1] + g.rows.start(g.freeze.0) as f32 * g.z
            } else {
                g.header[1]
            };
            if x < min_x || y < min_y || x + edge > width || y + edge > height {
                continue;
            }
            buttons.push(
                div()
                    .id(SharedString::from(format!("sheet-filter-{}", cell.a1())))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .size(px(edge))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(sheet_icons::element(
                        if active {
                            sheet_icons::Icon::Filter
                        } else {
                            sheet_icons::Icon::Chevron
                        },
                        p.ink,
                        edge / 1.25 - 3.,
                    ))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |v, _, _, cx| {
                            v.open_sheet_dropdown(
                                DropdownKind::Filter {
                                    range,
                                    column: cell.col,
                                },
                                origin + point(px(x + edge) - scaled(230.), px(y + edge)),
                                cx,
                            );
                            cx.stop_propagation();
                        }),
                    )
                    .into_any_element(),
            );
        }
        if !self.sheet_ui.in_cell
            && let Some(rule) = sheet.validations.iter().find(|rule| {
                rule.kind == ValidationKind::List
                    && rule.in_cell_dropdown
                    && rule
                        .ranges
                        .iter()
                        .any(|range| range.contains(doc.selection.active))
            })
        {
            let cell = doc.selection.active;
            let rule = rule.clone();
            let anchor_x = g.x(cell.col);
            let edge = (sheet.row_height(cell.row) * g.z).clamp(14., 22.);
            let x = g.x(cell.col) + sheet.col_width(cell.col) * g.z + 1.;
            let y = g.y(cell.row) + sheet.row_height(cell.row) * g.z - edge;
            let min_x = if cell.col >= g.freeze.1 {
                g.header[0] + g.cols.start(g.freeze.1) as f32 * g.z
            } else {
                g.header[0]
            };
            let min_y = if cell.row >= g.freeze.0 {
                g.header[1] + g.rows.start(g.freeze.0) as f32 * g.z
            } else {
                g.header[1]
            };
            if x >= min_x && y >= min_y && x + edge <= width && y + edge <= height {
                buttons.push(
                    div()
                        .id("sheet-validation-arrow")
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .size(px(edge))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(sheet_icons::element(sheet_icons::Icon::Chevron, p.ink, 12.))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |v, _, _, cx| {
                                v.open_sheet_dropdown(
                                    DropdownKind::Validation {
                                        cell,
                                        rule: rule.clone(),
                                    },
                                    origin + point(px(anchor_x), px(y + edge)),
                                    cx,
                                );
                                cx.stop_propagation();
                            }),
                        )
                        .into_any_element(),
                );
            }
        }
        buttons
    }
}

#[cfg(test)]
mod tests {
    use super::{DropdownKind, collect_values, filter_params};
    use gridcraft_engine::{
        Session,
        core::{CellRef, RangeRef},
        model::{Validation, ValidationKind},
    };
    use serde_json::json;
    #[::core::prelude::v1::test]
    fn opening_table_values_is_read_only_and_filter_parameters_keep_blanks() {
        let mut session = Session::new();
        session.new_workbook();
        session
            .execute(
                "range.setValues",
                json!({"range":"A1:A4","values":[["Header"],["Keep"],["Hide"],[null]]}),
            )
            .unwrap();
        session
            .execute("insert.table", json!({"range":"A1:A4","header":true}))
            .unwrap();
        let before = session.active().unwrap().wb.clone();
        let history = session.active().unwrap().undo.len();
        let range = RangeRef::parse("A1:A4").unwrap();
        let mut values = collect_values(&before, 0, &DropdownKind::Filter { range, column: 0 });
        assert!(values.iter().any(|(value, _)| value == "(Blanks)"));
        assert!(std::sync::Arc::ptr_eq(
            &session.active().unwrap().wb,
            &before
        ));
        assert_eq!(session.active().unwrap().undo.len(), history);
        for (value, checked) in &mut values {
            *checked = value == "Keep" || value == "(Blanks)";
        }
        let params = filter_params(range, 0, &values, false);
        assert_eq!(params["values"], json!(["Keep"]));
        assert_eq!(params["blanks"], true);
        session.execute("data.filterBy", params).unwrap();
        assert!(
            session
                .active()
                .unwrap()
                .wb
                .active()
                .unwrap()
                .rows
                .get(&2)
                .is_some_and(|row| row.hidden)
        );
        session.execute("edit.undo", json!({})).unwrap();
        assert!(std::sync::Arc::ptr_eq(
            &session.active().unwrap().wb,
            &before
        ));
    }
    #[::core::prelude::v1::test]
    fn validation_list_uses_the_original_literal_and_range_evaluator() {
        let mut session = Session::new();
        session.new_workbook();
        session
            .execute(
                "range.setValues",
                json!({"range":"B1:B2","values":[["Red"],["Blue"]]}),
            )
            .unwrap();
        let workbook = &session.active().unwrap().wb;
        for source in ["\"Red,Blue\"", "=$B$1:$B$2"] {
            let rule = Validation {
                kind: ValidationKind::List,
                f1: source.into(),
                ranges: vec![RangeRef::cell(CellRef::default())],
                ..Default::default()
            };
            assert_eq!(
                collect_values(
                    workbook,
                    0,
                    &DropdownKind::Validation {
                        cell: CellRef::default(),
                        rule
                    }
                ),
                vec![("Red".into(), true), ("Blue".into(), true)]
            );
        }
    }
}
