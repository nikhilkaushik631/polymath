//! Retained Sheets view; original controls are migrated here.
use super::*;
use crate::components::icon;
#[path = "sheets_comments.rs"]
mod comments;
#[path = "sheets_dialogs.rs"]
mod dialogs;
#[path = "sheets_dropdowns.rs"]
mod dropdowns;
#[path = "sheets_formula.rs"]
mod formula;
#[path = "sheets_gestures.rs"]
mod gestures;
#[path = "sheets_icons.rs"]
mod sheet_icons;
use gridcraft_engine::{
    core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef},
    model::{HAlign, LineIndex, VAlign, Visibility},
};

#[derive(Clone)]
struct SheetMenuItem {
    label: String,
    command: String,
    params: Value,
}
fn item(label: &str, command: &str, params: Value) -> SheetMenuItem {
    SheetMenuItem {
        label: label.into(),
        command: command.into(),
        params,
    }
}
fn sheet_command_icon(command: &str) -> Option<sheet_icons::Icon> {
    use sheet_icons::Icon::*;
    Some(
        match command
            .strip_prefix("dialog:")
            .or_else(|| command.strip_prefix("info:"))
            .unwrap_or(command)
        {
            "edit.copy" => Copy,
            "edit.cut" => Cut,
            "edit.paste" => Paste,
            "edit.formatPainter" => Brush,
            "edit.undo" => Undo,
            "edit.redo" => Redo,
            "home.bold" => Bold,
            "home.italic" => Italic,
            "home.underline" => Underline,
            "home.alignTop" => AlignTop,
            "home.alignMiddle" => AlignMiddle,
            "home.alignBottom" => AlignBottom,
            "home.alignLeft" => AlignLeft,
            "home.alignCenter" => AlignCenter,
            "home.alignRight" => AlignRight,
            "home.wrapText" => Wrap,
            "home.mergeCenter" => Merge,
            "home.accounting" => Currency,
            "home.percent" => Percent,
            "home.comma" => Comma,
            "home.increaseDecimal" => DecInc,
            "home.decreaseDecimal" => DecDec,
            "formulas.autoSum" => Sum,
            "edit.find" | "edit.replace" | "edit.goTo" => Find,
            "formulas.insertFunction" => Function,
            "formulas.nameManager" | "formulas.defineName" => Name,
            "formulas.calculateNow" | "formulas.calculateSheet" => Calc,
            "data.sortAscending" => SortAsc,
            "data.sortDescending" => SortDesc,
            "data.filter" | "data.clearFilter" => Filter,
            "review.newComment"
            | "review.replyComment"
            | "review.resolveComment"
            | "review.deleteComment" => Comment,
            "review.newNote" | "review.showNote" => Note,
            "review.protectSheet" | "review.unprotectSheet" | "review.protectWorkbook" => Lock,
            "review.workbookStatistics" => Book,
            "review.checkAccessibility" => Check,
            "automate.recordActions" | "automate.runScript" | "automate.allScripts" => Script,
            "view.freezePanes"
            | "view.freezeTopRow"
            | "view.freezeFirstColumn"
            | "view.unfreezePanes" => Freeze,
            "view.gridlines" => Gridlines,
            "view.zoomToSelection" => Zoom,
            "insert.link" => Link,
            "insert.chart" => Chart,
            "insert.table" => Table,
            "draw.pen" => Pen,
            "draw.eraser" => Eraser,
            _ => return None,
        },
    )
}
struct SheetGeometry {
    rows: LineIndex,
    cols: LineIndex,
    z: f32,
    header: [f32; 2],
    freeze: (u32, u32),
    scroll: [f32; 2],
}
impl SheetGeometry {
    fn new(sheet: &gridcraft_engine::model::Sheet, scroll: [f32; 2]) -> Self {
        let zoom = (sheet.zoom as f32 / 100.).clamp(0.1, 4.);
        Self {
            rows: LineIndex::new(&sheet.rows, sheet.default_row_height, MAX_ROWS),
            cols: LineIndex::new(&sheet.cols, sheet.default_col_width, MAX_COLS),
            z: zoom * 0.8 * crate::theme::UI_SCALE,
            header: if sheet.show_headings {
                [
                    42. * crate::theme::UI_SCALE,
                    21. * zoom.max(0.75) * crate::theme::UI_SCALE,
                ]
            } else {
                [0., 0.]
            },
            freeze: sheet.freeze.unwrap_or((0, 0)),
            scroll,
        }
    }
    fn x(&self, col: u32) -> f32 {
        self.header[0] + self.cols.start(col) as f32 * self.z
            - if col >= self.freeze.1 {
                self.scroll[0] * self.z
            } else {
                0.
            }
    }
    fn y(&self, row: u32) -> f32 {
        self.header[1] + self.rows.start(row) as f32 * self.z
            - if row >= self.freeze.0 {
                self.scroll[1] * self.z
            } else {
                0.
            }
    }
    fn sheet_point(&self, x: f32, y: f32) -> [f32; 2] {
        let mut x = ((x - self.header[0]) / self.z).max(0.);
        let mut y = ((y - self.header[1]) / self.z).max(0.);
        if x >= self.cols.start(self.freeze.1) as f32 {
            x += self.scroll[0];
        }
        if y >= self.rows.start(self.freeze.0) as f32 {
            y += self.scroll[1];
        }
        [x, y]
    }
    fn at(&self, x: f32, y: f32) -> CellRef {
        let mut x = ((x - self.header[0]) / self.z).max(0.);
        let mut y = ((y - self.header[1]) / self.z).max(0.);
        if x >= self.cols.start(self.freeze.1) as f32 {
            x += self.scroll[0]
        };
        if y >= self.rows.start(self.freeze.0) as f32 {
            y += self.scroll[1]
        };
        CellRef::new(self.rows.at(y as f64), self.cols.at(x as f64))
    }
}
// Bound work by visible cells, even when imported row/column sizes are tiny.
fn visible_axis(
    index: &LineIndex,
    frozen: u32,
    scroll: f32,
    extent: f32,
    zoom: f32,
    max: u32,
) -> Vec<u32> {
    let first = index.at(index.start(frozen) + scroll as f64).max(frozen);
    let last = index
        .at(index.start(frozen) + scroll as f64 + (extent / zoom).max(0.) as f64)
        .saturating_add(2)
        .min(max);
    (first..last)
        .take(180)
        .chain((0..frozen.min(max)).take(180))
        .collect()
}

struct ObjectDrag {
    kind: String,
    id: u32,
    start: Point<Pixels>,
    delta: Point<Pixels>,
    anchor: gridcraft_engine::model::Anchor,
}

pub(super) struct SheetsUi {
    dialog: Option<dialogs::SheetDialog>,
    dialog_focus: bool,
    comments: bool,
    comments_list: ListState,
    tab: String,
    collapsed: bool,
    address: Entity<TextInput>,
    font: Entity<TextInput>,
    size: Entity<TextInput>,
    focus: FocusHandle,
    scroll: [f32; 2],
    bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    drag: bool,
    anchor: gridcraft_engine::core::CellRef,
    in_cell: bool,
    subscriptions: Vec<Subscription>,
    focus_grid: bool,
    formula_expanded: bool,
    formula: Option<formula::model::EditState>,
    reference_anchor: CellRef,
    body_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    formula_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    range_drag: Option<gestures::RangeDrag>,
    dropdown: Option<dropdowns::Dropdown>,
    dropdown_serial: u64,
    dropdown_worker: bool,
    menu: Option<(String, Vec<SheetMenuItem>)>,
    resize: Option<(bool, u32, f32, f32)>,
    chart_snapshot: Option<Arc<gridcraft_engine::model::Workbook>>,
    chart_cache: std::collections::HashMap<u32, Arc<Vec<gridcraft_chart::Prim>>>,
    chart_pending: std::collections::HashSet<u32>,
    chart_workers: usize,
    stroke: Vec<[f32; 2]>,
    selected_object: Option<(String, u32)>,
    object_drag: Option<ObjectDrag>,
}
impl SheetsUi {
    pub(super) fn new(dark: bool, cx: &mut Context<EditorView>) -> Self {
        formula::bind_keys(cx);
        dropdowns::bind_keys(cx);
        let address = cx.new(|cx| TextInput::new("A1", dark, cx));
        let font = cx.new(|cx| TextInput::new("Calibri", dark, cx));
        let size = cx.new(|cx| TextInput::new("11", dark, cx));
        let subscriptions = vec![
            cx.subscribe(&address, |view, input, _: &Submitted, cx| {
                let address = input.read(cx).text().trim().to_owned();
                view.sheet_run("edit.goTo", json!({"reference":address}), cx);
                view.sheet_ui.focus_grid = true;
            }),
            cx.subscribe(&font, |view, input, _: &Submitted, cx| {
                let name = input.read(cx).text().trim().to_owned();
                if !name.is_empty() {
                    view.sheet_run("home.fontName", json!({"name":name}), cx);
                }
            }),
            cx.subscribe(&size, |view, input, _: &Submitted, cx| {
                if let Ok(size) = input.read(cx).text().trim().parse::<f32>() {
                    view.sheet_run("home.fontSize", json!({"size":size}), cx);
                }
            }),
        ];
        Self {
            dialog: None,
            dialog_focus: false,
            comments: false,
            comments_list: ListState::new(0, ListAlignment::Top, px(300.)),
            tab: "Home".into(),
            collapsed: false,
            address,
            font,
            size,
            focus: cx.focus_handle(),
            scroll: [0.0, 0.0],
            bounds: Default::default(),
            drag: false,
            anchor: Default::default(),
            in_cell: false,
            subscriptions,
            focus_grid: false,
            formula_expanded: false,
            formula: None,
            reference_anchor: CellRef::default(),
            body_bounds: Default::default(),
            formula_bounds: Default::default(),
            range_drag: None,
            dropdown: None,
            dropdown_serial: 0,
            dropdown_worker: false,
            menu: None,
            resize: None,
            chart_snapshot: None,
            chart_cache: Default::default(),
            chart_pending: Default::default(),
            chart_workers: 0,
            stroke: Vec::new(),
            selected_object: None,
            object_drag: None,
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<EditorView>) {
        if let Some(dialog) = &mut self.dialog {
            dialog.set_dark(dark, cx);
        }
        for input in [&self.address, &self.font, &self.size] {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}

impl EditorView {
    pub(super) fn sheet_geometry_inspect(&self) -> Value {
        let bounds = self.sheet_ui.bounds.get();
        let mut value = json!({"bounds":[f32::from(bounds.origin.x),f32::from(bounds.origin.y),f32::from(bounds.size.width),f32::from(bounds.size.height)],"scroll":self.sheet_ui.scroll,"inCell":self.sheet_ui.in_cell,"draft":self.draft,"formula":self.sheet_ui.formula.as_ref().map(|edit|json!({"text":edit.text,"caretByte":edit.byte_caret(),"point":edit.point,"suggestions":edit.autocomplete,"selectedSuggestion":edit.ac_index}))});
        if let Engine::Sheets(editor) = &self.engine
            && let Some(doc) = editor.session.active()
            && let Some(sheet) = doc.wb.active()
        {
            let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
            value["selection"] = json!(doc.selection.a1());
            value["active"] = json!(doc.selection.active.a1());
            value["header"] = json!(g.header);
            value["scale"] = json!(g.z);
            value["defaultRowHeight"] = json!(sheet.default_row_height);
            value["defaultColWidth"] = json!(sheet.default_col_width);
            let active = doc.selection.active;
            value["activeBounds"] = json!([
                g.x(active.col),
                g.y(active.row),
                sheet.col_width(active.col) * g.z,
                sheet.row_height(active.row) * g.z
            ]);
        }
        value
    }
    pub(super) fn sync_sheet_selection(&mut self, cx: &mut Context<Self>) {
        let Engine::Sheets(editor) = &self.engine else {
            return;
        };
        let Some(doc) = editor.session.active() else {
            return;
        };
        self.cell = doc.selection.active.a1();
        let address = doc.selection.a1();
        self.sheet_ui
            .address
            .update(cx, |input, cx| input.set_text(&address, cx));
        if let Some(sheet) = doc.wb.active() {
            let style = doc.wb.styles.get(sheet.style_id(doc.selection.active));
            self.sheet_ui
                .font
                .update(cx, |input, cx| input.set_text(&style.font.name, cx));
            self.sheet_ui.size.update(cx, |input, cx| {
                input.set_text(&style.font.size.to_string(), cx)
            });
        }
    }
    pub(super) fn sheet_input_replace(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let initial = !self.sheet_ui.in_cell;
        if initial {
            self.input.update(cx, |input, cx| input.set_text("", cx));
        }
        self.sheet_ui.in_cell = true;
        self.input.update(cx, |input, cx| {
            input.replace_text_in_range(if initial { None } else { range }, text, window, cx)
        });
        self.draft = true;
        window.focus(&self.input.focus_handle(cx));
        cx.notify();
    }
    pub(super) fn sheet_input_mark(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        selected: Option<std::ops::Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let initial = !self.sheet_ui.in_cell;
        if initial {
            self.input.update(cx, |input, cx| input.set_text("", cx));
        }
        self.sheet_ui.in_cell = true;
        self.input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(
                if initial { None } else { range },
                text,
                selected,
                window,
                cx,
            )
        });
        self.draft = true;
        window.focus(&self.input.focus_handle(cx));
        cx.notify();
    }
    pub(super) fn sheet_input_bounds(&self) -> Bounds<Pixels> {
        self.sheet_ui.bounds.get()
    }
    pub(super) fn sheet_commit_draft(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.draft {
            return true;
        }
        let text = self.input.read(cx).text().to_owned();
        let in_cell = self.sheet_ui.in_cell;
        self.apply(cx);
        if !self.status.is_empty() {
            self.input.update(cx, |input, cx| input.set_text(&text, cx));
            self.draft = true;
            self.sheet_ui.in_cell = in_cell;
            cx.notify();
            return false;
        }
        true
    }
    pub(super) fn sheet_submitted(&mut self, cx: &mut Context<Self>) {
        if !self.sheet_commit_draft(cx) {
            return;
        }
        self.sheet_ui.in_cell = false;
        self.sheet_move(1, 0, false, cx);
        self.sheet_ui.focus_grid = true;
        cx.notify();
    }
    fn sheet_run(&mut self, id: &str, mut params: Value, cx: &mut Context<Self>) {
        if !self.sheet_commit_draft(cx) {
            return;
        }
        if id == "pane:comments" {
            self.sheet_ui.comments = !self.sheet_ui.comments;
            cx.notify();
            return;
        }
        if let Some(command) = id.strip_prefix("dialog:") {
            self.sheet_open_dialog(command, cx);
            return;
        }
        if let Some(command) = id.strip_prefix("info:") {
            self.sheet_info_dialog(command, cx);
            return;
        }
        if id == "edit.formatPainter" {
            if let Engine::Sheets(editor) = &mut self.engine {
                if editor.session.format_painter.take().is_some() {
                    cx.notify();
                    return;
                }
            }
        }
        if id.starts_with("chart.") {
            if let Some((kind, id)) = &self.sheet_ui.selected_object {
                if kind == "chart" {
                    params["chart"] = json!(id);
                }
            }
        }
        if matches!(id, "edit.copy" | "edit.cut") {
            match self.execute(id, params, cx) {
                Ok(result) => {
                    if let Some(text) = result["text"].as_str() {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
                    }
                }
                Err(error) => self.status = error,
            }
        } else if id == "edit.paste" {
            let text = cx.read_from_clipboard().and_then(|item| item.text());
            self.command(
                id,
                text.map(|text| json!({"text":text})).unwrap_or(params),
                cx,
            );
        } else {
            self.command(id, params, cx);
        }
        self.sheet_ui.menu = None;
        self.sync_sheet_selection(cx);
        self.refresh_input(cx);
        if matches!(id, "sheet.activate" | "sheet.next" | "sheet.previous") {
            self.sheet_ui.scroll = [0., 0.];
        }
        cx.notify();
    }
    fn sheet_select(&mut self, cell: CellRef, extend: bool, cx: &mut Context<Self>) {
        if !self.sheet_commit_draft(cx) {
            return;
        }
        self.sheet_ui.in_cell = false;
        if !extend {
            self.sheet_ui.anchor = cell;
        }
        let range = RangeRef::new(self.sheet_ui.anchor, cell);
        self.sheet_run(
            "selection.set",
            json!({"range":range.a1(),"active":cell.a1()}),
            cx,
        );
    }
    fn sheet_move(&mut self, dr: i64, dc: i64, extend: bool, cx: &mut Context<Self>) {
        let current = CellRef::parse(&self.cell).unwrap_or_default();
        let next = current.offset_clamped(dr, dc);
        self.sheet_select(next, extend, cx);
        if let Engine::Sheets(editor) = &self.engine {
            if let Some(sheet) = editor.session.active().and_then(|doc| doc.wb.active()) {
                let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
                let bounds = self.sheet_ui.bounds.get();
                let x = g.x(next.col);
                let y = g.y(next.row);
                let fw = g.cols.start(g.freeze.1) as f32 * g.z + g.header[0];
                let fh = g.rows.start(g.freeze.0) as f32 * g.z + g.header[1];
                if next.col >= g.freeze.1 {
                    if x < fw {
                        self.sheet_ui.scroll[0] -= (fw - x) / g.z;
                    }
                    if x + sheet.col_width(next.col) * g.z > f32::from(bounds.size.width) {
                        self.sheet_ui.scroll[0] += (x + sheet.col_width(next.col) * g.z
                            - f32::from(bounds.size.width))
                            / g.z;
                    }
                }
                if next.row >= g.freeze.0 {
                    if y < fh {
                        self.sheet_ui.scroll[1] -= (fh - y) / g.z;
                    }
                    if y + sheet.row_height(next.row) * g.z > f32::from(bounds.size.height) {
                        self.sheet_ui.scroll[1] += (y + sheet.row_height(next.row) * g.z
                            - f32::from(bounds.size.height))
                            / g.z;
                    }
                }
                self.sheet_ui.scroll[0] = self.sheet_ui.scroll[0].max(0.);
                self.sheet_ui.scroll[1] = self.sheet_ui.scroll[1].max(0.);
            }
        }
    }
    fn sheet_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.sheet_ui.focus.is_focused(window) {
            return;
        }
        let key = &event.keystroke;
        let shift = key.modifiers.shift;
        if key.modifiers.platform {
            let command = match key.key.as_str() {
                "c" => "edit.copy",
                "x" => "edit.cut",
                "v" => "edit.paste",
                "b" => "home.bold",
                "i" => "home.italic",
                "u" => "home.underline",
                "d" => "edit.fillDown",
                "r" => "edit.fillRight",
                "f" => "dialog:edit.find",
                "h" => "dialog:edit.replace",
                "g" => "dialog:edit.goTo",
                _ => return,
            };
            self.sheet_run(command, json!({}), cx);
            cx.stop_propagation();
            return;
        }
        match key.key.as_str() {
            "up" => self.sheet_move(-1, 0, shift, cx),
            "down" => self.sheet_move(1, 0, shift, cx),
            "left" => self.sheet_move(0, -1, shift, cx),
            "right" => self.sheet_move(0, 1, shift, cx),
            "tab" => self.sheet_move(0, if shift { -1 } else { 1 }, false, cx),
            "enter" => self.sheet_move(if shift { -1 } else { 1 }, 0, false, cx),
            "pageup" => self.sheet_move(-25, 0, shift, cx),
            "pagedown" => self.sheet_move(25, 0, shift, cx),
            "home" => self.sheet_select(CellRef::default(), shift, cx),
            "backspace" | "delete" => {
                if let Some((kind, id)) = self.sheet_ui.selected_object.take() {
                    self.sheet_run("object.delete", json!({"kind":kind,"id":id}), cx);
                } else {
                    self.sheet_run("edit.clearContents", json!({}), cx);
                }
            }
            "escape" => {
                self.refresh_input(cx);
                self.sheet_ui.in_cell = false;
                self.sheet_ui.menu = None;
                self.sheet_ui.range_drag = None;
                self.sheet_ui.drag = false;
            }
            "f2" => {
                self.sheet_ui.in_cell = true;
                window.focus(&self.input.focus_handle(cx));
            }
            // Printable text belongs to the platform input handler. Physical
            // key labels do not represent Unicode text or IME composition.
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
    fn sheet_pointer(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        down: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Sheets(editor) = &self.engine else {
            return;
        };
        let Some(sheet) = editor.session.active().and_then(|doc| doc.wb.active()) else {
            return;
        };
        let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
        let origin = self.sheet_ui.bounds.get().origin;
        let x = f32::from(position.x - origin.x);
        let y = f32::from(position.y - origin.y);
        let cell = g.at(x, y);
        if x >= g.header[0]
            && y >= g.header[1]
            && self.sheet_point_formula(cell, down, extend, window, cx)
        {
            return;
        }
        if x >= g.header[0]
            && y >= g.header[1]
            && self.sheet_range_pointer(cell, x, y, &g, down, cx)
        {
            return;
        }
        let Engine::Sheets(editor) = &self.engine else {
            return;
        };
        let Some(sheet) = editor.session.active().and_then(|doc| doc.wb.active()) else {
            return;
        };
        if down
            && y < g.header[1]
            && x >= g.header[0]
            && (x - g.x(cell.col) - sheet.col_width(cell.col) * g.z).abs() < 5.
        {
            self.sheet_ui.resize = Some((true, cell.col, x, sheet.col_width(cell.col)));
            return;
        }
        if down
            && x < g.header[0]
            && y >= g.header[1]
            && (y - g.y(cell.row) - sheet.row_height(cell.row) * g.z).abs() < 5.
        {
            self.sheet_ui.resize = Some((false, cell.row, y, sheet.row_height(cell.row)));
            return;
        }
        if x < g.header[0] || y < g.header[1] {
            let range = if x < g.header[0] && y < g.header[1] {
                RangeRef::new(CellRef::default(), CellRef::new(MAX_ROWS - 1, MAX_COLS - 1))
            } else if x < g.header[0] {
                RangeRef::new(
                    CellRef::new(cell.row, 0),
                    CellRef::new(cell.row, MAX_COLS - 1),
                )
            } else {
                RangeRef::new(
                    CellRef::new(0, cell.col),
                    CellRef::new(MAX_ROWS - 1, cell.col),
                )
            };
            self.sheet_run("selection.set", json!({"range":range.a1()}), cx);
        } else {
            self.sheet_select(cell, extend, cx);
        }
    }
    fn sheet_ink_point(&self, position: Point<Pixels>) -> Option<[f32; 2]> {
        let Engine::Sheets(editor) = &self.engine else {
            return None;
        };
        let sheet = editor.session.active()?.wb.active()?;
        let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
        let origin = self.sheet_ui.bounds.get().origin;
        Some(g.sheet_point(
            f32::from(position.x - origin.x),
            f32::from(position.y - origin.y),
        ))
    }
    fn sheet_pointer_up(&mut self, position: Point<Pixels>, copy: bool, cx: &mut Context<Self>) {
        if self.finish_sheet_range_drag(copy, cx) {
            return;
        }
        let apply_format = self.sheet_ui.drag && self.sheet_ui.resize.is_none();
        self.sheet_ui.drag = false;
        if apply_format {
            let range = match &self.engine {
                Engine::Sheets(editor) if editor.session.format_painter.is_some() => {
                    editor.session.active().map(|doc| doc.selection.a1())
                }
                _ => None,
            };
            if let Some(range) = range {
                self.command("edit.formatPainter", json!({"apply":range}), cx);
            }
        }
        if let Some(drag) = self.sheet_ui.object_drag.take() {
            if f32::from(drag.delta.x).abs() + f32::from(drag.delta.y).abs() > 1. {
                let zoom = match &self.engine {
                    Engine::Sheets(editor) => editor
                        .session
                        .active()
                        .and_then(|doc| doc.wb.active())
                        .map(|sheet| SheetGeometry::new(sheet, self.sheet_ui.scroll).z)
                        .unwrap_or(1.),
                    _ => 1.,
                };
                self.sheet_run("object.move",json!({"kind":drag.kind,"id":drag.id,"dx":drag.anchor.dx+f32::from(drag.delta.x)/zoom,"dy":drag.anchor.dy+f32::from(drag.delta.y)/zoom}),cx);
            }
        }
        if !self.sheet_ui.stroke.is_empty() {
            let points = std::mem::take(&mut self.sheet_ui.stroke);
            if points.len() > 1 {
                self.sheet_run("draw.stroke", json!({"points":points}), cx);
            } else {
                cx.notify();
            }
        }
        if let Some((column, index, start, original)) = self.sheet_ui.resize.take() {
            let origin = self.sheet_ui.bounds.get().origin;
            let coordinate = if column {
                f32::from(position.x - origin.x)
            } else {
                f32::from(position.y - origin.y)
            };
            let zoom = if let Engine::Sheets(editor) = &self.engine {
                editor
                    .session
                    .active()
                    .and_then(|doc| doc.wb.active())
                    .map(|s| SheetGeometry::new(s, self.sheet_ui.scroll).z)
                    .unwrap_or(1.)
            } else {
                1.
            };
            let size = (original + (coordinate - start) / zoom).clamp(4., 1000.);
            if column {
                let name = gridcraft_engine::core::col_to_letters(index);
                self.sheet_run(
                    "home.columnWidth",
                    json!({"cols":format!("{name}:{name}"),"width":size}),
                    cx,
                );
            } else {
                self.sheet_run(
                    "home.rowHeight",
                    json!({"rows":format!("{}:{}",index+1,index+1),"height":size}),
                    cx,
                );
            }
        }
    }
    fn sheet_grid(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let Engine::Sheets(editor) = &self.engine else {
            return div().into_any_element();
        };
        let Some(doc) = editor.session.active() else {
            return div().into_any_element();
        };
        let Some(sheet) = doc.wb.active() else {
            return div().into_any_element();
        };
        let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
        let bounds = self.sheet_ui.bounds.get();
        let width = f32::from(bounds.size.width).max(640.);
        let height = f32::from(bounds.size.height).max(300.);
        let rows = visible_axis(
            &g.rows,
            g.freeze.0,
            self.sheet_ui.scroll[1],
            height,
            g.z,
            MAX_ROWS,
        );
        let cols = visible_axis(
            &g.cols,
            g.freeze.1,
            self.sheet_ui.scroll[0],
            width,
            g.z,
            MAX_COLS,
        );
        let fw = g.header[0] + g.cols.start(g.freeze.1) as f32 * g.z;
        let fh = g.header[1] + g.rows.start(g.freeze.0) as f32 * g.z;
        let mut cells = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden();
        let mut rendered = std::collections::HashSet::new();
        let mut conditional = gridcraft_engine::cf::CfCache::new();
        if self
            .sheet_ui
            .chart_snapshot
            .as_ref()
            .is_none_or(|snapshot| !Arc::ptr_eq(snapshot, &doc.wb))
        {
            self.sheet_ui.chart_snapshot = Some(doc.wb.clone());
            self.sheet_ui.chart_cache.clear();
            self.sheet_ui.chart_pending.clear();
        }
        let mut chart_jobs = Vec::new();
        for &row in &rows {
            for &col in &cols {
                if sheet.row_height(row) <= 0. || sheet.col_width(col) <= 0. {
                    continue;
                }
                let at = CellRef::new(row, col);
                let range = sheet.merge_at(at).unwrap_or(RangeRef::cell(at));
                if !rendered.insert(range.start) {
                    continue;
                }
                let x = g.x(range.start.col);
                let y = g.y(range.start.row);
                let w =
                    (g.cols.start(range.end.col + 1) - g.cols.start(range.start.col)) as f32 * g.z;
                let h =
                    (g.rows.start(range.end.row + 1) - g.rows.start(range.start.row)) as f32 * g.z;
                let left = x.max(if col >= g.freeze.1 { fw } else { g.header[0] });
                let top = y.max(if row >= g.freeze.0 { fh } else { g.header[1] });
                if x + w <= left || y + h <= top || left >= width || top >= height {
                    continue;
                }
                let mut style = sheet
                    .table_at(range.start)
                    .map(|table| {
                        gridcraft_engine::tables::table_cell_style(
                            &doc.wb,
                            doc.wb.active_sheet,
                            table,
                            range.start,
                        )
                    })
                    .unwrap_or_else(|| doc.wb.styles.get(sheet.style_id(range.start)).clone());
                let conditional_look = conditional.look(&doc.wb, doc.wb.active_sheet, range.start);
                if let Some(look) = &conditional_look {
                    if let Some(patch) = &look.style {
                        use gridcraft_engine::model::{Color, PatternType, Underline};
                        if patch.fill.pattern != PatternType::None {
                            style.fill = patch.fill;
                        }
                        if patch.font.color != Color::Auto {
                            style.font.color = patch.font.color;
                        }
                        style.font.bold |= patch.font.bold;
                        style.font.italic |= patch.font.italic;
                        if patch.font.underline != Underline::None {
                            style.font.underline = patch.font.underline;
                        }
                        style.font.strike |= patch.font.strike;
                        for (target, source) in [
                            (&mut style.borders.left, patch.borders.left),
                            (&mut style.borders.right, patch.borders.right),
                            (&mut style.borders.top, patch.borders.top),
                            (&mut style.borders.bottom, patch.borders.bottom),
                        ] {
                            if !source.is_none() {
                                *target = source;
                            }
                        }
                        if patch.num_fmt.as_str() != "General" {
                            style.num_fmt = patch.num_fmt.clone();
                        }
                    }
                    if let Some([r, g, b]) = look.scale_fill {
                        style.fill = gridcraft_engine::model::Fill::solid(
                            gridcraft_engine::model::Color::rgb(r, g, b),
                        );
                    }
                }
                let color = |c: gridcraft_engine::model::Color, fallback: Hsla| {
                    c.resolve(&doc.wb.theme)
                        .map(|[r, g, b]| {
                            rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32).into()
                        })
                        .unwrap_or(fallback)
                };
                let active = range.contains(doc.selection.active);
                let selected = doc.selection.contains(range.start);
                let bg = if selected && !active {
                    p.accent.opacity(0.12)
                } else {
                    color(style.fill.fg, p.surface)
                };
                let mut cell = div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px((x + w - left).min(width - left)))
                    .h(px((y + h - top).min(height - top)))
                    .bg(bg)
                    .overflow_hidden()
                    .flex()
                    .px(px(3.))
                    .text_size(px((style.font.size * g.z).max(6.)))
                    .font_family(SharedString::from(style.font.name.clone()))
                    .text_color(color(style.font.color, p.ink));
                if sheet.show_gridlines {
                    cell = cell.border_b_1().border_r_1().border_color(p.line);
                }
                if active {
                    cell = cell.border_2().border_color(p.accent);
                }
                if style.font.bold {
                    cell = cell.font_weight(FontWeight::BOLD);
                }
                if style.font.italic {
                    cell = cell.italic();
                }
                cell = match style.align.h {
                    HAlign::Center | HAlign::CenterAcross => cell.justify_center(),
                    HAlign::Right => cell.justify_end(),
                    HAlign::General
                        if matches!(
                            sheet.value(range.start),
                            gridcraft_engine::core::Value::Number(_)
                        ) =>
                    {
                        cell.justify_end()
                    }
                    _ => cell.justify_start(),
                };
                cell = match style.align.v {
                    VAlign::Top => cell.items_start(),
                    VAlign::Center => cell.items_center(),
                    _ => cell.items_end(),
                };
                for (side, border) in [
                    (0, style.borders.left),
                    (1, style.borders.right),
                    (2, style.borders.top),
                    (3, style.borders.bottom),
                ] {
                    if !border.is_none() {
                        let thickness = match border.style {
                            gridcraft_engine::model::BorderStyle::Thick => 3.,
                            gridcraft_engine::model::BorderStyle::Medium => 2.,
                            _ => 1.,
                        };
                        let line = div().absolute().bg(color(border.color, p.ink));
                        cell = cell.child(match side {
                            0 => line.left_0().top_0().bottom_0().w(px(thickness)),
                            1 => line.right_0().top_0().bottom_0().w(px(thickness)),
                            2 => line.left_0().right_0().top_0().h(px(thickness)),
                            _ => line.left_0().right_0().bottom_0().h(px(thickness)),
                        });
                    }
                }
                if let Some((fraction, [r, g, b], _)) =
                    conditional_look.as_ref().and_then(|look| look.bar)
                {
                    cell = cell.child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(2.))
                            .bottom(px(2.))
                            .w(px((w - 2.) * fraction))
                            .bg(
                                color(gridcraft_engine::model::Color::rgb(r, g, b), p.accent)
                                    .opacity(0.3),
                            ),
                    );
                }
                if !conditional_look
                    .as_ref()
                    .is_some_and(|look| look.hide_value)
                {
                    cell = cell.child(gridcraft_engine::display::cell_text(
                        &doc.wb,
                        sheet,
                        range.start,
                    ));
                }
                cells = cells.child(cell);
            }
        }
        let mut objects = Vec::new();
        for chart in sheet.charts.iter().take(256) {
            let a = &chart.anchor;
            let x = g.x(a.cell.col) + a.dx * g.z;
            let y = g.y(a.cell.row) + a.dy * g.z;
            if x + a.width * g.z < g.header[0]
                || y + a.height * g.z < g.header[1]
                || x > width
                || y > height
            {
                continue;
            }
            if !self.sheet_ui.chart_cache.contains_key(&chart.id)
                && !self.sheet_ui.chart_pending.contains(&chart.id)
                && self.sheet_ui.chart_workers + chart_jobs.len() < 2
            {
                self.sheet_ui.chart_pending.insert(chart.id);
                chart_jobs.push((doc.wb.clone(), doc.wb.active_sheet, chart.clone()));
            }
            objects.push((
                "chart".to_string(),
                chart.id,
                a.clone(),
                self.sheet_ui.chart_cache.get(&chart.id).cloned(),
            ));
            if objects.len() >= 8 {
                break;
            }
        }
        for shape in sheet.shapes.iter().take(4096) {
            let a = &shape.anchor;
            let x = g.x(a.cell.col) + a.dx * g.z;
            let y = g.y(a.cell.row) + a.dy * g.z;
            if x + a.width * g.z < g.header[0]
                || y + a.height * g.z < g.header[1]
                || x > width
                || y > height
            {
                continue;
            }
            objects.push((
                "shape".to_string(),
                shape.id,
                a.clone(),
                Some(Arc::new(sheet_shape_primitives(shape, &doc.wb.theme))),
            ));
            if objects.len() >= 128 {
                break;
            }
        }
        for (kind, id, anchor, primitives) in objects {
            let delta = self
                .sheet_ui
                .object_drag
                .as_ref()
                .filter(|drag| drag.id == id && drag.kind == kind)
                .map(|drag| drag.delta)
                .unwrap_or_default();
            let x = g.x(anchor.cell.col) + anchor.dx * g.z + f32::from(delta.x);
            let y = g.y(anchor.cell.row) + anchor.dy * g.z + f32::from(delta.y);
            let selected = self
                .sheet_ui
                .selected_object
                .as_ref()
                .is_some_and(|object| object == &(kind.clone(), id));
            let is_chart = kind == "chart";
            let zoom = g.z;
            let object_kind = kind.clone();
            let pointer_anchor = anchor.clone();
            let mut object=div().id(SharedString::from(format!("sheet-object-{kind}-{id}"))).absolute().left(px(x)).top(px(y))
                .w(px(anchor.width.max(2.)*g.z)).h(px(anchor.height.max(2.)*g.z)).border_1().border_color(if selected {p.accent}else{p.line.opacity(0.)})
                .on_mouse_down(MouseButton::Left,cx.listener(move|view,event:&MouseDownEvent,window,cx|{
                    let erasing=matches!(&view.engine,Engine::Sheets(editor) if editor.session.draw_tool=="eraser");
                    if matches!(&view.engine,Engine::Sheets(editor) if editor.session.draw_tool=="pen") {return;}
                    let is_ink=matches!(&view.engine,Engine::Sheets(editor) if editor.session.active().and_then(|doc|doc.wb.active()).is_some_and(|sheet|sheet.shapes.iter().any(|shape|shape.id==id && shape.kind==gridcraft_engine::model::ShapeKind::Ink)));
                    if erasing && object_kind=="shape" && is_ink {view.sheet_run("object.delete",json!({"kind":"shape","id":id}),cx);cx.stop_propagation();return;}
                    view.sheet_ui.selected_object=Some((object_kind.clone(),id));
                    view.sheet_ui.object_drag=Some(ObjectDrag{kind:object_kind.clone(),id,start:event.position,delta:point(px(0.),px(0.)),anchor:pointer_anchor.clone()});
                    window.focus(&view.sheet_ui.focus);cx.stop_propagation();cx.notify();
                }));
            if let Some(primitives) = primitives {
                object = object.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, cx| {
                            paint_sheet_primitives(&primitives, bounds, zoom, window, cx)
                        },
                    )
                    .size_full(),
                );
            } else if is_chart {
                object = object.bg(white()).child(
                    div()
                        .p(scaled(12.))
                        .text_color(p.muted)
                        .child("Rendering chart…"),
                );
            }
            cells = cells.child(object);
        }
        if self.sheet_ui.stroke.len() > 1 {
            let points = self
                .sheet_ui
                .stroke
                .iter()
                .map(|[x, y]| {
                    [
                        (g.header[0] + x * g.z
                            - if *x >= g.cols.start(g.freeze.1) as f32 {
                                self.sheet_ui.scroll[0] * g.z
                            } else {
                                0.
                            }),
                        (g.header[1] + y * g.z
                            - if *y >= g.rows.start(g.freeze.0) as f32 {
                                self.sheet_ui.scroll[1] * g.z
                            } else {
                                0.
                            }),
                    ]
                })
                .collect::<Vec<_>>();
            let color = gridcraft_engine::model::Color::from_hex(&editor.session.draw_color)
                .and_then(|color| color.resolve(&doc.wb.theme))
                .unwrap_or([31, 95, 201]);
            let thickness = editor.session.draw_width.max(1.) * g.z;
            cells = cells.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        sheet_path(
                            &points,
                            false,
                            None,
                            Some(([color[0], color[1], color[2], 255], thickness)),
                            bounds.origin,
                            1.,
                            window,
                        )
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        }
        if sheet.show_headings {
            for &col in &cols {
                let x = g
                    .x(col)
                    .max(if col >= g.freeze.1 { fw } else { g.header[0] });
                let right = g.x(col) + sheet.col_width(col) * g.z;
                if right <= x || x >= width {
                    continue;
                }
                cells = cells.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top_0()
                        .w(px(right - x))
                        .h(px(g.header[1]))
                        .bg(
                            if doc.selection.current().start.col <= col
                                && doc.selection.current().end.col >= col
                            {
                                p.hover
                            } else {
                                p.canvas
                            },
                        )
                        .border_r_1()
                        .border_b_1()
                        .border_color(p.line)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(scaled(11.))
                        .child(gridcraft_engine::core::col_to_letters(col)),
                );
            }
            for &row in &rows {
                let y = g
                    .y(row)
                    .max(if row >= g.freeze.0 { fh } else { g.header[1] });
                let bottom = g.y(row) + sheet.row_height(row) * g.z;
                if bottom <= y || y >= height {
                    continue;
                }
                cells = cells.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(y))
                        .w(px(g.header[0]))
                        .h(px(bottom - y))
                        .bg(
                            if doc.selection.current().start.row <= row
                                && doc.selection.current().end.row >= row
                            {
                                p.hover
                            } else {
                                p.canvas
                            },
                        )
                        .border_r_1()
                        .border_b_1()
                        .border_color(p.line)
                        .flex()
                        .items_center()
                        .justify_end()
                        .pr(px(6.))
                        .text_size(scaled(11.))
                        .child((row + 1).to_string()),
                );
            }
            cells = cells.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(g.header[0]))
                    .h(px(g.header[1]))
                    .bg(p.canvas)
                    .border_r_1()
                    .border_b_1()
                    .border_color(p.line),
            );
        }
        if g.freeze.1 > 0 {
            cells = cells.child(
                div()
                    .absolute()
                    .left(px(fw))
                    .top(px(g.header[1]))
                    .bottom_0()
                    .w(px(2.))
                    .bg(p.muted),
            );
        }
        if g.freeze.0 > 0 {
            cells = cells.child(
                div()
                    .absolute()
                    .top(px(fh))
                    .left(px(g.header[0]))
                    .right_0()
                    .h(px(2.))
                    .bg(p.muted),
            );
        }
        if let Some(edit) = self
            .sheet_ui
            .formula
            .as_ref()
            .filter(|edit| edit.is_formula())
        {
            for (_, _, range, name, color) in formula::model::formula_refs(&edit.text) {
                if name
                    .as_ref()
                    .is_some_and(|name| !name.eq_ignore_ascii_case(&sheet.name))
                {
                    continue;
                }
                let left = g.x(range.start.col).max(g.header[0]);
                let top = g.y(range.start.row).max(g.header[1]);
                let right = (g.x(range.end.col) + sheet.col_width(range.end.col) * g.z).min(width);
                let bottom =
                    (g.y(range.end.row) + sheet.row_height(range.end.row) * g.z).min(height);
                if right > left && bottom > top {
                    cells = cells.child(
                        div()
                            .absolute()
                            .left(px(left))
                            .top(px(top))
                            .w(px(right - left))
                            .h(px(bottom - top))
                            .border_2()
                            .border_color(rgb(formula::model::REF_COLORS[color])),
                    );
                }
            }
        }
        if !self.sheet_ui.in_cell && !self.draft {
            let range = self
                .sheet_ui
                .range_drag
                .map(|drag| drag.target())
                .unwrap_or(doc.selection.current());
            let left = g.x(range.start.col).max(g.header[0]);
            let top = g.y(range.start.row).max(g.header[1]);
            let right = g.x(range.end.col) + sheet.col_width(range.end.col) * g.z;
            let bottom = g.y(range.end.row) + sheet.row_height(range.end.row) * g.z;
            if left < width && top < height && right > left && bottom > top {
                cells = cells.child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px((right - left).min(width - left)))
                        .h(px((bottom - top).min(height - top)))
                        .border_2()
                        .border_color(p.accent),
                );
                if right < width && bottom < height {
                    cells = cells.child(
                        div()
                            .absolute()
                            .left(px(right - 3.5))
                            .top(px(bottom - 3.5))
                            .size(px(7.))
                            .bg(p.accent),
                    );
                }
            }
        }
        if self.sheet_ui.in_cell {
            let active = sheet
                .merge_at(doc.selection.active)
                .map(|range| range.start)
                .unwrap_or(doc.selection.active);
            let x = g.x(active.col).max(g.header[0]);
            let y = g.y(active.row).max(g.header[1]);
            if x < width && y < height {
                // The native text field is an overlay; a default-height cell must
                // not crop its caret or consume clicks on neighboring cells.
                cells = cells.child(
                    div()
                        .id("sheet-inline-editor")
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px((sheet.col_width(active.col) * g.z)
                            .max(12.)
                            .min(width - x)))
                        .h(px((sheet.row_height(active.row) * g.z).max(12.)))
                        .bg(p.surface)
                        .border_2()
                        .border_color(p.accent)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(formula::measure(self.sheet_ui.formula_bounds.clone(), cx))
                        .child(self.input.clone()),
                );
            }
        }
        for button in self.sheet_dropdown_buttons(&g, width, height, cx) {
            cells = cells.child(button);
        }
        for (workbook, sheet, chart) in chart_jobs {
            self.request_sheet_chart(workbook, sheet, chart, cx);
        }
        let measured = self.sheet_ui.bounds.clone();
        let owner = cx.entity().downgrade();
        let input_owner = cx.entity();
        let input_focus = self.sheet_ui.focus.clone();
        div()
            .id("sheet-grid")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .bg(p.surface)
            .track_focus(&self.sheet_ui.focus)
            .key_context("PolymathEditor")
            .on_key_down(cx.listener(Self::sheet_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, e: &MouseDownEvent, window, cx| {
                    let pen=matches!(&view.engine,Engine::Sheets(editor) if editor.session.draw_tool=="pen");
                    if pen {if let Some(point)=view.sheet_ink_point(e.position) {view.sheet_ui.stroke=vec![point];cx.notify();}return;}
                    view.sheet_ui.selected_object=None;
                    view.sheet_ui.drag = true;
                    view.sheet_pointer(e.position, e.modifiers.shift, true, window, cx);
                    if view.sheet_ui.formula.as_ref().is_some_and(|f|f.point.is_some()) {
                        // track_focus installs a default mouse handler after ours;
                        // keep the explicit formula-field focus after pointing.
                        window.prevent_default();cx.stop_propagation();return;
                    }
                    window.focus(&view.sheet_ui.focus);
                    if view.sheet_ui.range_drag.is_some() {return;}
                    if e.click_count == 2 {
                        view.sheet_ui.in_cell = true;
                        view.sheet_ui.drag = false;
                        window.focus(&view.input.focus_handle(cx));
                        window.prevent_default();
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|view, e: &MouseMoveEvent, window, cx| {
                if let Some(drag)=&mut view.sheet_ui.object_drag {drag.delta=e.position-drag.start;cx.notify();return;}
                if !view.sheet_ui.stroke.is_empty() {
                    if let Some(point)=view.sheet_ink_point(e.position) {
                        let distant=view.sheet_ui.stroke.last().is_none_or(|last|(last[0]-point[0]).hypot(last[1]-point[1])>0.5);
                        if distant && view.sheet_ui.stroke.len()<20_000 {view.sheet_ui.stroke.push(point);cx.notify();}
                    }
                    return;
                }
                if view.sheet_ui.drag && view.sheet_ui.resize.is_none() {
                    view.sheet_pointer(e.position, true, false, window, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, e: &MouseUpEvent, _, cx| view.sheet_pointer_up(e.position, e.modifiers.platform, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, e: &MouseUpEvent, _, cx| view.sheet_pointer_up(e.position, e.modifiers.platform, cx)),
            )
            .on_scroll_wheel(cx.listener(|view, e: &ScrollWheelEvent, _, cx| {
                let delta = e.delta.pixel_delta(px(20.));
                if let Engine::Sheets(editor) = &view.engine {
                    if let Some(sheet) = editor.session.active().and_then(|doc| doc.wb.active()) {
                        let g = SheetGeometry::new(sheet, view.sheet_ui.scroll);
                        view.sheet_ui.scroll[0] = (view.sheet_ui.scroll[0]
                            - f32::from(delta.x) / g.z)
                            .clamp(0., g.cols.start(MAX_COLS - 1) as f32);
                        view.sheet_ui.scroll[1] = (view.sheet_ui.scroll[1]
                            - f32::from(delta.y) / g.z)
                            .clamp(0., g.rows.start(MAX_ROWS - 1) as f32);
                    }
                }
                cx.notify();
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let old = measured.replace(bounds);
                        if old.size != bounds.size {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        }
                    },
                    move |bounds, (), window, cx| {
                        window.handle_input(
                            &input_focus,
                            ElementInputHandler::new(bounds, input_owner.clone()),
                            cx,
                        );
                    },
                )
                .size_full(),
            )
            .child(cells)
            .into_any_element()
    }
    fn request_sheet_chart(
        &mut self,
        workbook: Arc<gridcraft_engine::model::Workbook>,
        sheet: usize,
        chart: gridcraft_engine::model::Chart,
        cx: &mut Context<Self>,
    ) {
        self.sheet_ui.chart_workers += 1;
        let id = chart.id;
        let snapshot = workbook.clone();
        let task = cx.background_executor().spawn(async move {
            let data = gridcraft_chart::resolve(&workbook, sheet, &chart);
            let mut primitives = gridcraft_chart::render(
                &chart,
                &data,
                chart.anchor.width.clamp(20., 4096.),
                chart.anchor.height.clamp(20., 4096.),
                &gridcraft_chart::ApproxMeasure,
            );
            primitives.truncate(100_000);
            Arc::new(primitives)
        });
        cx.spawn(async move |this, cx| {
            let primitives = task.await;
            let _ = this.update(cx, |view, cx| {
                view.sheet_ui.chart_workers = view.sheet_ui.chart_workers.saturating_sub(1);
                if view
                    .sheet_ui
                    .chart_snapshot
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &snapshot))
                {
                    view.sheet_ui.chart_pending.remove(&id);
                    if view.sheet_ui.chart_cache.len() >= 8 {
                        if let Some(key) = view.sheet_ui.chart_cache.keys().next().copied() {
                            view.sheet_ui.chart_cache.remove(&key);
                        }
                    }
                    view.sheet_ui.chart_cache.insert(id, primitives);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn sheet_button(
        &self,
        label: &str,
        command: &str,
        params: Value,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let id = command.to_string();
        let active = match &self.engine {
            Engine::Sheets(editor) => editor.session.active().is_some_and(|doc| {
                if command == "edit.formatPainter" {
                    return editor.session.format_painter.is_some();
                }
                let Some(sheet) = doc.wb.active() else {
                    return false;
                };
                let style = doc.wb.styles.get(sheet.style_id(doc.selection.active));
                match command {
                    "home.bold" => style.font.bold,
                    "home.italic" => style.font.italic,
                    "home.underline" => {
                        style.font.underline != gridcraft_engine::model::Underline::None
                    }
                    "home.wrapText" => style.align.wrap,
                    _ => false,
                }
            }),
            _ => false,
        };
        div()
            .id(SharedString::from(format!("sheet-{command}-{label}")))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(scaled(25.))
            .px(scaled(6.))
            .rounded(scaled(4.))
            .text_size(scaled(11.5))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .when(active, |control| control.bg(p.accent.opacity(0.16)))
            .gap(scaled(5.))
            .when_some(sheet_command_icon(command), |control, glyph| {
                control.child(sheet_icons::element(glyph, p.ink, 16.))
            })
            .when(
                !matches!(
                    command,
                    "home.bold"
                        | "home.italic"
                        | "home.underline"
                        | "home.alignTop"
                        | "home.alignMiddle"
                        | "home.alignBottom"
                        | "home.alignLeft"
                        | "home.alignCenter"
                        | "home.alignRight"
                        | "home.accounting"
                        | "home.percent"
                        | "home.comma"
                        | "home.increaseDecimal"
                        | "home.decreaseDecimal"
                ),
                |control| control.child(label.to_owned()),
            )
            .tooltip({
                let label = label.to_string();
                move |_, cx| crate::components::tooltip(label.clone(), p, cx)
            })
            .on_click(cx.listener(move |view, _, window, cx| {
                view.sheet_run(&id, params.clone(), cx);
                if view.sheet_ui.dialog.is_none() {
                    window.focus(&view.sheet_ui.focus);
                }
            }))
    }
    fn sheet_menu_button(
        &self,
        label: &str,
        items: Vec<SheetMenuItem>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let title = label.to_string();
        div()
            .id(SharedString::from(format!("sheet-menu-{label}")))
            .flex()
            .items_center()
            .gap(scaled(4.))
            .h(scaled(25.))
            .px(scaled(6.))
            .rounded(scaled(4.))
            .text_size(scaled(11.5))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .child(label.to_owned())
            .child(icon("chevron-down", p.muted, 10.))
            .on_click(cx.listener(move |view, _, window, cx| {
                window.focus(&view.sheet_ui.focus);
                view.sheet_ui.menu = if view
                    .sheet_ui
                    .menu
                    .as_ref()
                    .is_some_and(|(name, _)| name == &title)
                {
                    None
                } else {
                    Some((title.clone(), items.clone()))
                };
                cx.notify();
            }))
    }
    fn sheet_ribbon(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        let group = |label: &str, body: Div| {
            div()
                .flex()
                .flex_col()
                .justify_between()
                .flex_shrink_0()
                .h(scaled(82.))
                .px(scaled(8.))
                .border_r_1()
                .border_color(p.line)
                .child(body)
                .child(
                    div()
                        .text_size(scaled(10.))
                        .text_color(p.muted)
                        .text_center()
                        .child(label.to_owned()),
                )
        };
        let row = || div().flex().items_center().gap(scaled(2.));
        let column = || div().flex().flex_col().gap(scaled(2.));
        let mut ribbon = div()
            .id("sheets-ribbon-content")
            .flex()
            .items_center()
            .min_w_0()
            .h(scaled(92.))
            .px(scaled(8.))
            .overflow_x_scroll()
            .bg(p.canvas);
        if self.sheet_ui.tab == "Home" {
            ribbon = ribbon
                .child(group(
                    "Clipboard",
                    row()
                        .child(
                            column()
                                .child(self.sheet_button("Paste", "edit.paste", json!({}), cx))
                                .child(self.sheet_menu_button(
                                    "Paste Special",
                                    vec![
                                        item(
                                            "Values",
                                            "edit.pasteSpecial",
                                            json!({"what":"values"}),
                                        ),
                                        item(
                                            "Formulas",
                                            "edit.pasteSpecial",
                                            json!({"what":"formulas"}),
                                        ),
                                        item(
                                            "Formatting",
                                            "edit.pasteSpecial",
                                            json!({"what":"formats"}),
                                        ),
                                        item(
                                            "Transpose",
                                            "edit.pasteSpecial",
                                            json!({"what":"all","transpose":true}),
                                        ),
                                    ],
                                    cx,
                                )),
                        )
                        .child(
                            column()
                                .child(
                                    row()
                                        .child(self.sheet_button("Cut", "edit.cut", json!({}), cx))
                                        .child(self.sheet_button(
                                            "Copy",
                                            "edit.copy",
                                            json!({}),
                                            cx,
                                        )),
                                )
                                .child(self.sheet_button(
                                    "Format Painter",
                                    "edit.formatPainter",
                                    json!({}),
                                    cx,
                                )),
                        ),
                ))
                .child(group(
                    "Font",
                    column()
                        .child(
                            row()
                                .child(div().w(scaled(112.)).child(self.sheet_ui.font.clone()))
                                .child(div().w(scaled(42.)).child(self.sheet_ui.size.clone()))
                                .child(self.sheet_button(
                                    "A+",
                                    "home.increaseFontSize",
                                    json!({}),
                                    cx,
                                ))
                                .child(self.sheet_button(
                                    "A−",
                                    "home.decreaseFontSize",
                                    json!({}),
                                    cx,
                                )),
                        )
                        .child(
                            row()
                                .child(self.sheet_button("B", "home.bold", json!({}), cx))
                                .child(self.sheet_button("I", "home.italic", json!({}), cx))
                                .child(self.sheet_button("U", "home.underline", json!({}), cx))
                                .child(
                                    self.sheet_menu_button(
                                        "Borders",
                                        ["none", "all", "outside", "bottom", "thickOutside"]
                                            .into_iter()
                                            .map(|preset| {
                                                item(
                                                    preset,
                                                    "home.borders",
                                                    json!({"preset":preset}),
                                                )
                                            })
                                            .collect(),
                                        cx,
                                    ),
                                )
                                .child(
                                    self.sheet_menu_button(
                                        "Fill",
                                        [
                                            "none", "#FFFF00", "#E2F0D9", "#DDEBF7", "#FCE4D6",
                                            "#FFFFFF",
                                        ]
                                        .into_iter()
                                        .map(|color| {
                                            item(color, "home.fillColor", json!({"color":color}))
                                        })
                                        .collect(),
                                        cx,
                                    ),
                                )
                                .child(
                                    self.sheet_menu_button(
                                        "Color",
                                        [
                                            "auto", "#000000", "#FFFFFF", "#C00000", "#0070C0",
                                            "#548235",
                                        ]
                                        .into_iter()
                                        .map(|color| {
                                            item(color, "home.fontColor", json!({"color":color}))
                                        })
                                        .collect(),
                                        cx,
                                    ),
                                ),
                        ),
                ))
                .child(group(
                    "Alignment",
                    column()
                        .child(
                            row()
                                .child(self.sheet_button("Top", "home.alignTop", json!({}), cx))
                                .child(self.sheet_button(
                                    "Middle",
                                    "home.alignMiddle",
                                    json!({}),
                                    cx,
                                ))
                                .child(self.sheet_button(
                                    "Bottom",
                                    "home.alignBottom",
                                    json!({}),
                                    cx,
                                ))
                                .child(self.sheet_button(
                                    "Wrap Text",
                                    "home.wrapText",
                                    json!({}),
                                    cx,
                                )),
                        )
                        .child(
                            row()
                                .child(self.sheet_button("Left", "home.alignLeft", json!({}), cx))
                                .child(self.sheet_button(
                                    "Center",
                                    "home.alignCenter",
                                    json!({}),
                                    cx,
                                ))
                                .child(self.sheet_button("Right", "home.alignRight", json!({}), cx))
                                .child(self.sheet_menu_button(
                                    "Merge & Center",
                                    vec![
                                        item("Merge & Center", "home.mergeCenter", json!({})),
                                        item("Merge Across", "home.mergeAcross", json!({})),
                                        item("Merge Cells", "home.mergeCells", json!({})),
                                        item("Unmerge Cells", "home.unmergeCells", json!({})),
                                    ],
                                    cx,
                                )),
                        ),
                ))
                .child(group(
                    "Number",
                    column()
                        .child(
                            self.sheet_menu_button(
                                "Number Format",
                                [
                                    "General",
                                    "Number",
                                    "Currency",
                                    "Accounting",
                                    "Short Date",
                                    "Long Date",
                                    "Time",
                                    "Percentage",
                                    "Fraction",
                                    "Scientific",
                                    "Text",
                                ]
                                .into_iter()
                                .map(|format| {
                                    item(format, "home.numberFormat", json!({"format":format}))
                                })
                                .collect(),
                                cx,
                            ),
                        )
                        .child(
                            row()
                                .child(self.sheet_button("$", "home.accounting", json!({}), cx))
                                .child(self.sheet_button("%", "home.percent", json!({}), cx))
                                .child(self.sheet_button(",", "home.comma", json!({}), cx))
                                .child(self.sheet_button(
                                    ".00+",
                                    "home.increaseDecimal",
                                    json!({}),
                                    cx,
                                ))
                                .child(self.sheet_button(
                                    ".0−",
                                    "home.decreaseDecimal",
                                    json!({}),
                                    cx,
                                )),
                        ),
                ))
                .child(group(
                    "Styles",
                    column()
                        .child(
                            self.sheet_menu_button(
                                "Format as Table",
                                [
                                    "TableStyleMedium2",
                                    "TableStyleMedium4",
                                    "TableStyleMedium9",
                                    "TableStyleLight1",
                                ]
                                .into_iter()
                                .map(|style| {
                                    item(style, "home.formatAsTable", json!({"style":style}))
                                })
                                .collect(),
                                cx,
                            ),
                        )
                        .child(
                            self.sheet_menu_button(
                                "Cell Styles",
                                [
                                    "Normal",
                                    "Good",
                                    "Bad",
                                    "Neutral",
                                    "Title",
                                    "Heading 1",
                                    "Total",
                                ]
                                .into_iter()
                                .map(|name| item(name, "home.cellStyle", json!({"name":name})))
                                .collect(),
                                cx,
                            ),
                        ),
                ))
                .child(group(
                    "Cells",
                    column()
                        .child(
                            row()
                                .child(self.sheet_menu_button(
                                    "Insert",
                                    vec![
                                        item("Insert Sheet Rows", "home.insertRows", json!({})),
                                        item(
                                            "Insert Sheet Columns",
                                            "home.insertColumns",
                                            json!({}),
                                        ),
                                        item("Insert Sheet", "home.insertSheet", json!({})),
                                    ],
                                    cx,
                                ))
                                .child(self.sheet_menu_button(
                                    "Delete",
                                    vec![
                                        item("Delete Sheet Rows", "home.deleteRows", json!({})),
                                        item(
                                            "Delete Sheet Columns",
                                            "home.deleteColumns",
                                            json!({}),
                                        ),
                                        item("Delete Sheet", "home.deleteSheet", json!({})),
                                    ],
                                    cx,
                                )),
                        )
                        .child(self.sheet_menu_button(
                            "Format",
                            vec![
                                item("Row Height…", "dialog:home.rowHeight", json!({})),
                                item("Column Width…", "dialog:home.columnWidth", json!({})),
                                item("Rename Sheet…", "dialog:sheet.rename", json!({})),
                                item("Move or Copy Sheet…", "dialog:sheet.move", json!({})),
                                item("AutoFit Row Height", "home.autofitRowHeight", json!({})),
                                item("AutoFit Column Width", "home.autofitColumnWidth", json!({})),
                                item("Hide Rows", "home.hideRows", json!({})),
                                item("Unhide Rows", "home.unhideRows", json!({})),
                                item("Hide Columns", "home.hideColumns", json!({})),
                                item("Unhide Columns", "home.unhideColumns", json!({})),
                            ],
                            cx,
                        )),
                ))
                .child(group(
                    "Editing",
                    column()
                        .child(
                            row()
                                .child(self.sheet_menu_button(
                                    "Find & Select",
                                    vec![
                                        item("Find…", "dialog:edit.find", json!({})),
                                        item("Replace…", "dialog:edit.replace", json!({})),
                                        item("Go To…", "dialog:edit.goTo", json!({})),
                                        item(
                                            "Formulas",
                                            "edit.goToSpecial",
                                            json!({"kind":"formulas"}),
                                        ),
                                        item(
                                            "Blanks",
                                            "edit.goToSpecial",
                                            json!({"kind":"blanks"}),
                                        ),
                                    ],
                                    cx,
                                ))
                                .child(
                                    self.sheet_menu_button(
                                        "AutoSum",
                                        ["SUM", "AVERAGE", "COUNT", "MAX", "MIN"]
                                            .into_iter()
                                            .map(|function| {
                                                item(
                                                    function,
                                                    "formulas.autoSum",
                                                    json!({"function":function}),
                                                )
                                            })
                                            .collect(),
                                        cx,
                                    ),
                                )
                                .child(self.sheet_menu_button(
                                    "Fill",
                                    vec![
                                        item("Down", "edit.fillDown", json!({})),
                                        item("Right", "edit.fillRight", json!({})),
                                        item("Up", "edit.fillUp", json!({})),
                                        item("Left", "edit.fillLeft", json!({})),
                                    ],
                                    cx,
                                )),
                        )
                        .child(
                            row()
                                .child(self.sheet_menu_button(
                                    "Clear",
                                    vec![
                                        item("Clear All", "edit.clearAll", json!({})),
                                        item("Clear Contents", "edit.clearContents", json!({})),
                                        item("Clear Formats", "edit.clearFormats", json!({})),
                                    ],
                                    cx,
                                ))
                                .child(self.sheet_menu_button(
                                    "Sort & Filter",
                                    vec![
                                        item("Sort A to Z", "data.sortAscending", json!({})),
                                        item("Sort Z to A", "data.sortDescending", json!({})),
                                        item("Filter", "data.filter", json!({})),
                                    ],
                                    cx,
                                )),
                        ),
                ));
        } else {
            let groups: Vec<(&str, Vec<SheetMenuItem>)> = match self.sheet_ui.tab.as_str() {
                "File" => vec![],
                "Draw" => vec![
                    (
                        "Tools",
                        vec![
                            item("Select Objects", "draw.lasso", json!({})),
                            item(
                                "Pen Blue",
                                "draw.pen",
                                json!({"on":true,"color":"#1F5FC9","width":2}),
                            ),
                            item(
                                "Pen Black",
                                "draw.pen",
                                json!({"on":true,"color":"#000000","width":2}),
                            ),
                            item(
                                "Pen Red",
                                "draw.pen",
                                json!({"on":true,"color":"#D13B2F","width":2}),
                            ),
                            item(
                                "Highlighter",
                                "draw.pen",
                                json!({"on":true,"color":"#F2E33A","width":12}),
                            ),
                            item("Eraser", "draw.eraser", json!({})),
                        ],
                    ),
                    (
                        "Convert",
                        vec![item("Ink to Shape", "draw.inkToShape", json!({}))],
                    ),
                ],
                "Chart Design" => vec![
                    (
                        "Chart Layouts",
                        vec![
                            item("Chart Titles…", "dialog:chart.set", json!({})),
                            item(
                                "Show Legend",
                                "chart.addElement",
                                json!({"element":"legend"}),
                            ),
                            item(
                                "Data Labels",
                                "chart.addElement",
                                json!({"element":"dataLabels"}),
                            ),
                            item(
                                "Gridlines",
                                "chart.addElement",
                                json!({"element":"gridlines"}),
                            ),
                            item("Quick Layout", "chart.quickLayout", json!({"layout":1})),
                        ],
                    ),
                    (
                        "Data",
                        vec![
                            item("Select Data…", "dialog:chart.selectData", json!({})),
                            item("Switch Row/Column", "chart.switchRowColumn", json!({})),
                        ],
                    ),
                    (
                        "Chart Styles",
                        vec![
                            item(
                                "Colorful",
                                "chart.changeColors",
                                json!({"palette":"colorful"}),
                            ),
                            item(
                                "Monochrome",
                                "chart.changeColors",
                                json!({"palette":"monochrome"}),
                            ),
                        ],
                    ),
                    (
                        "Type",
                        ["column", "bar", "line", "pie", "area", "scatter"]
                            .into_iter()
                            .map(|kind| item(kind, "chart.changeType", json!({"type":kind})))
                            .collect(),
                    ),
                ],
                "Table Design" => vec![
                    (
                        "Table Style Options",
                        vec![
                            item("Header Row", "table.headerRow", json!({})),
                            item("Total Row", "table.totalRow", json!({})),
                            item("Banded Rows", "table.bandedRows", json!({})),
                            item("Banded Columns", "table.bandedColumns", json!({})),
                            item("First Column", "table.firstColumn", json!({})),
                            item("Last Column", "table.lastColumn", json!({})),
                        ],
                    ),
                    (
                        "Tools",
                        vec![
                            item("Rename Table…", "dialog:table.rename", json!({})),
                            item("Convert to Range", "table.convertToRange", json!({})),
                            item("Remove Duplicates", "data.removeDuplicates", json!({})),
                        ],
                    ),
                ],
                "Insert" => vec![
                    (
                        "Links",
                        vec![item("Link…", "dialog:insert.link", json!({}))],
                    ),
                    ("Tables", vec![item("Table", "insert.table", json!({}))]),
                    (
                        "Charts",
                        vec![
                            item("Column Chart", "insert.chart", json!({"type":"column"})),
                            item("Line Chart", "insert.chart", json!({"type":"line"})),
                            item("Pie Chart", "insert.chart", json!({"type":"pie"})),
                        ],
                    ),
                ],
                "Page Layout" => vec![
                    (
                        "Page Setup",
                        vec![
                            item(
                                "Portrait",
                                "pageLayout.orientation",
                                json!({"orientation":"portrait"}),
                            ),
                            item(
                                "Landscape",
                                "pageLayout.orientation",
                                json!({"orientation":"landscape"}),
                            ),
                            item("A4", "pageLayout.size", json!({"paper":"A4"})),
                            item("Letter", "pageLayout.size", json!({"paper":"Letter"})),
                            item(
                                "Normal Margins",
                                "pageLayout.margins",
                                json!({"preset":"normal"}),
                            ),
                            item(
                                "Narrow Margins",
                                "pageLayout.margins",
                                json!({"preset":"narrow"}),
                            ),
                        ],
                    ),
                    (
                        "Print Area",
                        vec![
                            item("Set Print Area", "pageLayout.printArea", json!({})),
                            item(
                                "Clear Print Area",
                                "pageLayout.printArea",
                                json!({"clear":true}),
                            ),
                            item("Print Gridlines", "pageLayout.printGridlines", json!({})),
                            item("Print Headings", "pageLayout.printHeadings", json!({})),
                        ],
                    ),
                ],
                "Formulas" => vec![
                    (
                        "Defined Names",
                        vec![
                            item("Name Manager", "info:formulas.nameManager", json!({})),
                            item("Define Name…", "dialog:formulas.defineName", json!({})),
                            item(
                                "Insert Function…",
                                "dialog:formulas.insertFunction",
                                json!({}),
                            ),
                        ],
                    ),
                    (
                        "Function Library",
                        ["SUM", "AVERAGE", "COUNT", "MAX", "MIN"]
                            .into_iter()
                            .map(|function| {
                                item(function, "formulas.autoSum", json!({"function":function}))
                            })
                            .collect(),
                    ),
                    (
                        "Formula Auditing",
                        vec![item("Show Formulas", "formulas.showFormulas", json!({}))],
                    ),
                    (
                        "Calculation",
                        vec![
                            item("Calculate Now", "formulas.calculateNow", json!({})),
                            item("Calculate Sheet", "formulas.calculateSheet", json!({})),
                        ],
                    ),
                ],
                "Data" => vec![(
                    "Sort & Filter",
                    vec![
                        item("Sort A to Z", "data.sortAscending", json!({})),
                        item("Sort Z to A", "data.sortDescending", json!({})),
                        item("Filter", "data.filter", json!({})),
                        item("Clear Filter", "data.clearFilter", json!({})),
                        item("Reapply", "data.reapply", json!({})),
                    ],
                )],
                "Review" => vec![
                    (
                        "Proofing",
                        vec![
                            item(
                                "Workbook Statistics",
                                "info:review.workbookStatistics",
                                json!({}),
                            ),
                            item(
                                "Check Accessibility",
                                "info:review.checkAccessibility",
                                json!({}),
                            ),
                        ],
                    ),
                    (
                        "Comments",
                        vec![
                            item("Show Comments", "pane:comments", json!({})),
                            item("New Comment", "dialog:review.newComment", json!({})),
                            item("Reply", "dialog:review.replyComment", json!({})),
                            item("Resolve Thread", "review.resolveComment", json!({})),
                            item("Delete Comment", "review.deleteComment", json!({})),
                        ],
                    ),
                    (
                        "Notes",
                        vec![
                            item("New Note", "dialog:review.newNote", json!({})),
                            item("Show/Hide Note", "review.showNote", json!({})),
                        ],
                    ),
                    (
                        "Protect",
                        vec![
                            item("Protect Sheet…", "dialog:review.protectSheet", json!({})),
                            item(
                                "Unprotect Sheet…",
                                "dialog:review.unprotectSheet",
                                json!({}),
                            ),
                            item("Protect Workbook", "review.protectWorkbook", json!({})),
                        ],
                    ),
                ],
                "Automate" => vec![(
                    "Scripting Tools",
                    vec![
                        item("Record Actions", "automate.recordActions", json!({})),
                        item(
                            "Stop Recording…",
                            "dialog:automate.recordActions",
                            json!({}),
                        ),
                        item("All Scripts", "info:automate.allScripts", json!({})),
                        item("Run Script…", "dialog:automate.runScript", json!({})),
                    ],
                )],
                "View" => vec![
                    (
                        "Show",
                        vec![
                            item("Gridlines", "view.gridlines", json!({})),
                            item("Headings", "view.headings", json!({})),
                            item("Show Zeros", "view.showZeros", json!({})),
                        ],
                    ),
                    (
                        "Zoom",
                        vec![
                            item("100%", "view.zoom", json!({"percent":100})),
                            item(
                                "Zoom to Selection",
                                "view.zoomToSelection",
                                json!({"viewWidth":f32::from(self.sheet_ui.bounds.get().size.width),"viewHeight":f32::from(self.sheet_ui.bounds.get().size.height)}),
                            ),
                        ],
                    ),
                    (
                        "Window",
                        vec![
                            item("Freeze Panes", "view.freezePanes", json!({})),
                            item("Freeze Top Row", "view.freezeTopRow", json!({})),
                            item("Freeze First Column", "view.freezeFirstColumn", json!({})),
                            item("Unfreeze Panes", "view.unfreezePanes", json!({})),
                        ],
                    ),
                ],
                _ => vec![],
            };
            if self.sheet_ui.tab == "File" {
                ribbon = ribbon
                    .child(
                        button("sheet-new", "New", p, ButtonVariant::Ghost).on_click(cx.listener(
                            |_, _, _, cx| cx.emit(EditorRequested::New(EditorKind::Sheets)),
                        )),
                    )
                    .child(
                        button("sheet-open", "Open…", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(EditorRequested::Open))),
                    )
                    .child(
                        button("sheet-save-as", "Save As…", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|v, _, _, cx| v.save_as(cx))),
                    );
            }
            for (name, items) in groups {
                let mut body = column();
                for chunk in items.chunks(3) {
                    let mut controls = row();
                    for entry in chunk {
                        controls = controls.child(self.sheet_button(
                            &entry.label,
                            &entry.command,
                            entry.params.clone(),
                            cx,
                        ));
                    }
                    body = body.child(controls);
                }
                ribbon = ribbon.child(group(name, body));
            }
        }
        ribbon.into_any_element()
    }
    pub(super) fn render_sheets(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.sync_sheet_formula(window, cx);
        let metrics = if self.sheet_ui.in_cell {
            match &self.engine {
                Engine::Sheets(editor) => editor.session.active().and_then(|doc| {
                    doc.wb.active().map(|sheet| {
                        let g = SheetGeometry::new(sheet, self.sheet_ui.scroll);
                        let style = doc.wb.styles.get(sheet.style_id(doc.selection.active));
                        (
                            px((sheet.row_height(doc.selection.active.row) * g.z - 4.).max(12.)),
                            px(style.font.size * g.z),
                        )
                    })
                }),
                _ => None,
            }
        } else {
            None
        };
        self.input
            .update(cx, |v, cx| v.set_single_line_metrics(metrics, cx));
        let p = Palette::new(self.dark, WorkspaceAccent::Sheets);
        if self.sheet_ui.dialog_focus {
            if let Some(dialog) = &self.sheet_ui.dialog {
                dialog.focus(window, cx);
            }
            self.sheet_ui.dialog_focus = false;
        }
        if self.sheet_ui.focus_grid && self.sheet_ui.dialog.is_none() {
            window.focus(&self.sheet_ui.focus);
            self.sheet_ui.focus_grid = false;
        }
        let title = if let Engine::Sheets(editor) = &self.engine {
            editor
                .source_path
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Workbook".into())
        } else {
            "Workbook".into()
        };
        let quick = div()
            .flex()
            .items_center()
            .h(scaled(38.))
            .flex_shrink_0()
            .px(scaled(10.))
            .gap(scaled(5.))
            .border_b_1()
            .border_color(p.line)
            .child(self.sheet_button("Undo", "edit.undo", json!({}), cx))
            .child(self.sheet_button("Redo", "edit.redo", json!({}), cx))
            .child(
                div()
                    .id("sheet-save")
                    .cursor_pointer()
                    .px(scaled(8.))
                    .child("Save As…")
                    .on_click(cx.listener(|v, _, _, cx| v.save_as(cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .child(format!("{title}{}", if self.dirty() { " •" } else { "" })),
            )
            .child(
                div()
                    .id("sheet-collapse")
                    .cursor_pointer()
                    .px(scaled(8.))
                    .child(if self.sheet_ui.collapsed {
                        "Expand ribbon"
                    } else {
                        "Collapse ribbon"
                    })
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.sheet_ui.collapsed = !v.sheet_ui.collapsed;
                        cx.notify();
                    })),
            );
        let mut tabs = div()
            .id("sheet-ribbon-tabs")
            .flex()
            .items_center()
            .h(scaled(34.))
            .flex_shrink_0()
            .px(scaled(8.))
            .overflow_x_scroll()
            .border_b_1()
            .border_color(p.line);
        let mut ribbon_tabs = vec![
            "File",
            "Home",
            "Insert",
            "Draw",
            "Page Layout",
            "Formulas",
            "Data",
            "Review",
            "View",
            "Automate",
        ];
        if self
            .sheet_ui
            .selected_object
            .as_ref()
            .is_some_and(|(kind, _)| kind == "chart")
        {
            ribbon_tabs.push("Chart Design");
        }
        if matches!(&self.engine,Engine::Sheets(editor) if editor.session.active().is_some_and(|doc|doc.wb.active().is_some_and(|sheet|sheet.table_at(doc.selection.active).is_some())))
        {
            ribbon_tabs.push("Table Design");
        }
        for name in ribbon_tabs {
            let active = self.sheet_ui.tab == name;
            tabs = tabs.child(
                div()
                    .id(SharedString::from(format!("sheet-tab-{name}")))
                    .h_full()
                    .flex()
                    .items_center()
                    .px(scaled(12.))
                    .flex_shrink_0()
                    .cursor_pointer()
                    .text_size(scaled(13.5))
                    .border_b_2()
                    .border_color(if active { p.accent } else { p.canvas })
                    .text_color(if active { p.accent } else { p.ink })
                    .hover(move |s| s.bg(p.hover))
                    .child(name)
                    .on_click(cx.listener(move |v, _, window, cx| {
                        window.focus(&v.sheet_ui.focus);
                        v.sheet_ui.tab = name.into();
                        v.sheet_ui.menu = None;
                        v.sheet_ui.collapsed = false;
                        cx.notify();
                    })),
            );
        }
        let input = if self.sheet_ui.in_cell {
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(self.input.read(cx).text().to_owned())
                .into_any_element()
        } else {
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(formula::measure(self.sheet_ui.formula_bounds.clone(), cx))
                .child(self.input.clone())
                .into_any_element()
        };
        let formula = div()
            .flex()
            .items_center()
            .gap(scaled(4.))
            .h(scaled(if self.sheet_ui.formula_expanded {
                72.
            } else {
                36.
            }))
            .flex_shrink_0()
            .px(scaled(8.))
            .border_b_1()
            .border_color(p.line)
            .child(
                div()
                    .w(scaled(118.))
                    .flex_shrink_0()
                    .child(self.sheet_ui.address.clone()),
            )
            .child(
                div()
                    .id("sheet-cancel")
                    .w(scaled(22.))
                    .cursor_pointer()
                    .child("×")
                    .on_click(cx.listener(|v, _, w, cx| {
                        v.refresh_input(cx);
                        v.sheet_ui.in_cell = false;
                        w.focus(&v.sheet_ui.focus);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("sheet-enter")
                    .w(scaled(22.))
                    .cursor_pointer()
                    .child("✓")
                    .on_click(cx.listener(|v, _, w, cx| {
                        if !v.sheet_commit_draft(cx) {
                            return;
                        }
                        v.sheet_ui.in_cell = false;
                        w.focus(&v.sheet_ui.focus);
                        cx.notify();
                    })),
            )
            .child(
                self.sheet_menu_button(
                    "fx",
                    ["SUM", "AVERAGE", "COUNT", "MAX", "MIN"]
                        .into_iter()
                        .map(|function| {
                            item(function, "formulas.autoSum", json!({"function":function}))
                        })
                        .collect(),
                    cx,
                ),
            )
            .child(input)
            .child(
                div()
                    .id("sheet-formula-expand")
                    .w(scaled(20.))
                    .cursor_pointer()
                    .child(icon(
                        if self.sheet_ui.formula_expanded {
                            "chevron-up"
                        } else {
                            "chevron-down"
                        },
                        p.muted,
                        14.,
                    ))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.sheet_ui.formula_expanded = !v.sheet_ui.formula_expanded;
                        cx.notify();
                    })),
            );
        let mut sheet_tabs = div()
            .id("sheet-bottom-tabs")
            .flex()
            .items_center()
            .h(scaled(32.))
            .flex_shrink_0()
            .min_w_0()
            .overflow_x_scroll()
            .px(scaled(8.))
            .border_t_1()
            .border_color(p.line)
            .child(self.sheet_button("‹", "sheet.previous", json!({}), cx))
            .child(self.sheet_button("›", "sheet.next", json!({}), cx));
        let mut stats = String::new();
        let mut zoom = 100u16;
        if let Engine::Sheets(editor) = &self.engine {
            if let Some(doc) = editor.session.active() {
                if let Some(sheet) = doc.wb.active() {
                    zoom = sheet.zoom;
                    let selection = gridcraft_engine::display::stats(sheet, &doc.selection.ranges);
                    if selection.count > 1 {
                        stats = format!(
                            "Average: {}   Count: {}   Sum: {}",
                            selection
                                .average
                                .map(|n| format!("{n:.2}"))
                                .unwrap_or_else(|| "—".into()),
                            selection.count,
                            selection.sum
                        );
                    }
                }
                for (index, sheet) in doc
                    .wb
                    .sheets
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.visibility == Visibility::Visible)
                {
                    let active = index == doc.wb.active_sheet;
                    sheet_tabs = sheet_tabs.child(
                        div()
                            .id(("sheet-name", index))
                            .flex()
                            .items_center()
                            .h_full()
                            .px(scaled(16.))
                            .flex_shrink_0()
                            .border_b_2()
                            .border_color(if active { p.accent } else { p.canvas })
                            .bg(if active { p.surface } else { p.canvas })
                            .text_color(if active { p.accent } else { p.ink })
                            .cursor_pointer()
                            .child(sheet.name.clone())
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |v, _, window, cx| {
                                    v.sheet_run("sheet.activate", json!({"sheet":index}), cx);
                                    if !v.status.is_empty() {
                                        return;
                                    }
                                    let mut entries = vec![
                                        item("Insert Sheet", "home.insertSheet", json!({})),
                                        item("Delete Sheet", "home.deleteSheet", json!({})),
                                        item("Rename…", "dialog:sheet.rename", json!({})),
                                        item("Move or Copy…", "dialog:sheet.move", json!({})),
                                        item("Hide", "sheet.hide", json!({})),
                                        item(
                                            "Protect Sheet…",
                                            "dialog:review.protectSheet",
                                            json!({}),
                                        ),
                                        item(
                                            "Tab Color — Green",
                                            "sheet.tabColor",
                                            json!({"color":"#217346"}),
                                        ),
                                        item(
                                            "Tab Color — None",
                                            "sheet.tabColor",
                                            json!({"color":"none"}),
                                        ),
                                    ];
                                    if let Engine::Sheets(editor) = &v.engine {
                                        if let Some(doc) = editor.session.active() {
                                            for (i, sheet) in
                                                doc.wb.sheets.iter().enumerate().filter(
                                                    |(_, sheet)| {
                                                        sheet.visibility != Visibility::Visible
                                                    },
                                                )
                                            {
                                                entries.push(item(
                                                    &format!("Unhide {}", sheet.name),
                                                    "sheet.unhide",
                                                    json!({"sheet":i}),
                                                ));
                                            }
                                        }
                                    }
                                    v.sheet_ui.menu = Some(("Sheet".into(), entries));
                                    window.focus(&v.sheet_ui.focus);
                                    cx.notify();
                                }),
                            )
                            .on_click(cx.listener(move |v, event: &ClickEvent, _, cx| {
                                v.sheet_run("sheet.activate", json!({"sheet":index}), cx);
                                if event.click_count() == 2 {
                                    v.sheet_run("dialog:sheet.rename", json!({}), cx);
                                }
                            })),
                    );
                }
            }
        }
        sheet_tabs = sheet_tabs.child(self.sheet_button("+", "home.insertSheet", json!({}), cx));
        let status = div()
            .flex()
            .items_center()
            .gap(scaled(8.))
            .h(scaled(26.))
            .flex_shrink_0()
            .px(scaled(10.))
            .text_size(scaled(11.))
            .border_t_1()
            .border_color(p.line)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(if self.status.is_empty() {
                        if self.draft {
                            "Enter".into()
                        } else {
                            "Ready".into()
                        }
                    } else {
                        self.status.clone()
                    }),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(stats),
            )
            .child(self.sheet_button(
                "−",
                "view.zoom",
                json!({"percent":zoom.saturating_sub(10).max(10)}),
                cx,
            ))
            .child(format!("{zoom}%"))
            .child(self.sheet_button("+", "view.zoom", json!({"percent":(zoom+10).min(400)}), cx));
        let mut grid = div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(self.sheet_grid(cx));
        if self.sheet_ui.comments {
            grid = grid.child(self.sheet_comments_pane(cx));
        }
        let mut body = div()
            .relative()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(p.canvas)
            .text_color(p.ink)
            .text_size(scaled(13.))
            .key_context("PolymathEditor")
            .on_action(cx.listener(|v, _: &EditorUndo, _, cx| {
                v.sheet_run("edit.undo", json!({}), cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &EditorRedo, _, cx| {
                v.sheet_run("edit.redo", json!({}), cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &EditorSave, _, cx| {
                v.save(cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|v, _: &EditorSaveAs, _, cx| {
                v.save_as(cx);
                cx.stop_propagation();
            }))
            .key_context("PolymathEditor SheetsFormulaEditor")
            .on_action(cx.listener(|v, a: &formula::FormulaKey, w, cx| {
                if !v.sheet_formula_command(&a.key, a.shift, w, cx) {
                    cx.propagate();
                }
            }))
            .child(formula::measure(self.sheet_ui.body_bounds.clone(), cx))
            .child(quick)
            .child(tabs);
        if !self.sheet_ui.collapsed {
            body = body.child(self.sheet_ribbon(cx));
        }
        body = body
            .child(formula)
            .child(grid)
            .child(sheet_tabs)
            .child(status);
        if let Some((title, items)) = &self.sheet_ui.menu {
            let mut menu = div()
                .id("sheet-popup")
                .absolute()
                .left(scaled(12.))
                .top(scaled(if self.sheet_ui.collapsed { 76. } else { 166. }))
                .w(scaled(260.))
                .max_h(scaled(340.))
                .overflow_y_scroll()
                .p(scaled(8.))
                .rounded(scaled(6.))
                .border_1()
                .border_color(p.line)
                .bg(p.surface)
                .shadow_md()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .px(scaled(6.))
                        .py(scaled(5.))
                        .child(title.clone())
                        .child(
                            div()
                                .id("sheet-popup-close")
                                .cursor_pointer()
                                .child("×")
                                .on_click(cx.listener(|v, _, _, cx| {
                                    v.sheet_ui.menu = None;
                                    cx.notify();
                                })),
                        ),
                );
            for entry in items {
                menu = menu.child(
                    self.sheet_button(&entry.label, &entry.command, entry.params.clone(), cx)
                        .w_full()
                        .justify_start(),
                );
            }
            body = body.child(menu);
        }
        if let Some(assistance) = self.sheet_formula_assistance(cx) {
            body = body.child(assistance);
        }
        if let Some(dropdown) = self.sheet_dropdown(window, cx) {
            body = body.child(dropdown);
        }
        if self.sheet_ui.dialog.is_some() {
            body = body.child(self.render_sheet_dialog(cx));
        }
        body.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{SheetGeometry, visible_axis};
    use gridcraft_engine::{
        core::{CellRef, MAX_ROWS},
        model::LineIndex,
    };
    use serde_json::json;
    #[::core::prelude::v1::test]
    fn sheet_geometry_keeps_frozen_rows_and_columns_fixed() {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        session
            .execute("view.freezePanes", json!({"cell":"C3"}))
            .unwrap();
        let sheet = session.active().unwrap().wb.active().unwrap();
        let before = SheetGeometry::new(sheet, [0., 0.]);
        let after = SheetGeometry::new(sheet, [100., 200.]);
        assert_eq!(
            before.sheet_point(before.header[0] + 10., before.header[1] + 10.),
            after.sheet_point(after.header[0] + 10., after.header[1] + 10.)
        );
        assert_eq!(before.x(0), after.x(0));
        assert_eq!(before.y(1), after.y(1));
        assert_eq!(before.x(4) - after.x(4), 100. * after.z);
        assert_eq!(before.y(20) - after.y(20), 200. * after.z);
        let target = CellRef::new(20, 4);
        assert_eq!(after.at(after.x(4) + 1., after.y(20) + 1.), target);
    }
    #[::core::prelude::v1::test]
    fn visible_sheet_axis_is_bounded_for_tiny_imported_sizes() {
        let index = LineIndex::new(&Default::default(), 0.001, MAX_ROWS);
        assert!(visible_axis(&index, 100_000, 0., 900., 1., MAX_ROWS).len() <= 360);
    }
}

fn sheet_rgba(c: gridcraft_chart::Rgba) -> Hsla {
    rgba(((c[0] as u32) << 24) | ((c[1] as u32) << 16) | ((c[2] as u32) << 8) | c[3] as u32).into()
}
fn sheet_path(
    points: &[[f32; 2]],
    closed: bool,
    fill_color: Option<gridcraft_chart::Rgba>,
    stroke: Option<(gridcraft_chart::Rgba, f32)>,
    origin: Point<Pixels>,
    zoom: f32,
    window: &mut Window,
) {
    if points.is_empty() {
        return;
    }
    for (color, width) in fill_color
        .map(|c| (c, None))
        .into_iter()
        .chain(stroke.map(|(c, w)| (c, Some(w))))
    {
        let mut path = width
            .map(|w| PathBuilder::stroke(px(w * zoom)))
            .unwrap_or_else(PathBuilder::fill);
        for (index, [x, y]) in points.iter().enumerate() {
            let point = origin + point(px(x * zoom), px(y * zoom));
            if index == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
        if closed {
            path.close();
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, sheet_rgba(color));
        }
    }
}
fn paint_sheet_primitives(
    primitives: &[gridcraft_chart::Prim],
    bounds: Bounds<Pixels>,
    zoom: f32,
    window: &mut Window,
    cx: &mut App,
) {
    use gridcraft_chart::Prim;
    for primitive in primitives {
        match primitive {
            Prim::Rect {
                x,
                y,
                w,
                h,
                fill,
                stroke,
                ..
            } => sheet_path(
                &[[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]],
                true,
                *fill,
                *stroke,
                bounds.origin,
                zoom,
                window,
            ),
            Prim::Line {
                pts, color, width, ..
            } => sheet_path(
                pts,
                false,
                None,
                Some((*color, *width)),
                bounds.origin,
                zoom,
                window,
            ),
            Prim::Polygon { pts, fill, stroke } => {
                sheet_path(pts, true, Some(*fill), *stroke, bounds.origin, zoom, window)
            }
            Prim::Circle {
                cx,
                cy,
                r,
                fill,
                stroke,
            } => {
                let pts = (0..64)
                    .map(|i| {
                        let a = i as f32 * std::f32::consts::TAU / 64.;
                        [cx + r * a.cos(), cy + r * a.sin()]
                    })
                    .collect::<Vec<_>>();
                sheet_path(&pts, true, *fill, *stroke, bounds.origin, zoom, window);
            }
            Prim::Wedge {
                cx,
                cy,
                r_outer,
                r_inner,
                a0,
                a1,
                fill,
                stroke,
            } => {
                let steps = (((a1 - a0).abs() * 32.).ceil() as usize).clamp(2, 256);
                let mut pts = (0..=steps)
                    .map(|i| {
                        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
                        [cx + r_outer * a.sin(), cy - r_outer * a.cos()]
                    })
                    .collect::<Vec<_>>();
                if *r_inner > 0. {
                    pts.extend((0..=steps).rev().map(|i| {
                        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
                        [cx + r_inner * a.sin(), cy - r_inner * a.cos()]
                    }));
                } else {
                    pts.push([*cx, *cy]);
                }
                sheet_path(
                    &pts,
                    true,
                    Some(*fill),
                    *stroke,
                    bounds.origin,
                    zoom,
                    window,
                );
            }
            Prim::Text {
                x,
                y,
                text,
                size: font_size,
                color,
                bold,
                align,
                valign,
                rotation: _,
            } => {
                let mut font = gpui::font("Calibri");
                if *bold {
                    font.weight = FontWeight::BOLD;
                }
                let run = TextRun {
                    len: text.len(),
                    font,
                    color: sheet_rgba(*color),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line = window.text_system().shape_line(
                    text.clone().into(),
                    px(font_size * zoom),
                    &[run],
                    None,
                );
                let x = px(x * zoom)
                    - match align {
                        gridcraft_chart::HAlign::Left => px(0.),
                        gridcraft_chart::HAlign::Center => line.width / 2.,
                        gridcraft_chart::HAlign::Right => line.width,
                    };
                let height = px(font_size * zoom * 1.2);
                let y = px(y * zoom)
                    - match valign {
                        gridcraft_chart::VAlign::Top => px(0.),
                        gridcraft_chart::VAlign::Middle => height / 2.,
                        gridcraft_chart::VAlign::Bottom => height,
                    };
                let _ = line.paint(bounds.origin + point(x, y), height, window, cx);
            }
        }
    }
}
fn sheet_shape_primitives(
    shape: &gridcraft_engine::model::Shape,
    theme: &gridcraft_engine::model::Theme,
) -> Vec<gridcraft_chart::Prim> {
    use gridcraft_chart::{HAlign, Prim, VAlign};
    use gridcraft_engine::model::ShapeKind;
    let color =
        |c: gridcraft_engine::model::Color| c.resolve(theme).map(|[r, g, b]| [r, g, b, 255]);
    let fill = color(shape.fill);
    let stroke = color(shape.line).map(|c| (c, 1.));
    let w = shape.anchor.width;
    let h = shape.anchor.height;
    let mut primitives = match shape.kind {
        ShapeKind::Ink => vec![Prim::Line {
            pts: gridcraft_engine::cmd::draw::ink_points(shape),
            color: color(shape.line).unwrap_or([31, 95, 201, 255]),
            width: gridcraft_engine::cmd::draw::ink_width(shape),
            dash: false,
        }],
        ShapeKind::Line | ShapeKind::Arrow => vec![Prim::Line {
            pts: vec![[0., 0.], [w, h]],
            color: color(shape.line).unwrap_or([0, 0, 0, 255]),
            width: 1.,
            dash: false,
        }],
        ShapeKind::Ellipse => {
            let pts = (0..64)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 64.;
                    [w / 2. + w / 2. * a.cos(), h / 2. + h / 2. * a.sin()]
                })
                .collect();
            vec![Prim::Polygon {
                pts,
                fill: fill.unwrap_or([255, 255, 255, 0]),
                stroke,
            }]
        }
        ShapeKind::Triangle => vec![Prim::Polygon {
            pts: vec![[w / 2., 0.], [w, h], [0., h]],
            fill: fill.unwrap_or([255, 255, 255, 0]),
            stroke,
        }],
        _ => vec![Prim::Rect {
            x: 0.,
            y: 0.,
            w,
            h,
            fill,
            stroke,
            radius: if shape.kind == ShapeKind::RoundedRectangle {
                8.
            } else {
                0.
            },
        }],
    };
    if !shape.text.is_empty() && !matches!(shape.kind, ShapeKind::Ink | ShapeKind::Icon) {
        primitives.push(Prim::Text {
            x: w / 2.,
            y: h / 2.,
            text: shape.text.clone(),
            size: 11.,
            color: [25, 25, 25, 255],
            bold: false,
            align: HAlign::Center,
            valign: VAlign::Middle,
            rotation: 0.,
        });
    }
    primitives
}
