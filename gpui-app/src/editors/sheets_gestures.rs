//! Original selection-border movement and AutoFill handle, backed by engine commands.
use super::*;
#[derive(Clone, Copy)]
pub(super) enum RangeDrag {
    Fill {
        source: RangeRef,
        target: RangeRef,
    },
    Move {
        source: RangeRef,
        anchor: CellRef,
        target: RangeRef,
    },
}
impl RangeDrag {
    pub(super) fn target(self) -> RangeRef {
        match self {
            Self::Fill { target, .. } | Self::Move { target, .. } => target,
        }
    }
    fn update(&mut self, cell: CellRef) {
        match self {
            Self::Fill { source, target } => *target = fill_target(*source, cell),
            Self::Move {
                source,
                anchor,
                target,
            } => {
                let dr = (cell.row as i64 - anchor.row as i64).clamp(
                    -(source.start.row as i64),
                    MAX_ROWS as i64 - 1 - source.end.row as i64,
                );
                let dc = (cell.col as i64 - anchor.col as i64).clamp(
                    -(source.start.col as i64),
                    MAX_COLS as i64 - 1 - source.end.col as i64,
                );
                *target = RangeRef::new(
                    source.start.offset_clamped(dr, dc),
                    source.end.offset_clamped(dr, dc),
                );
            }
        }
    }
}
impl EditorView {
    pub(super) fn sheet_range_pointer(
        &mut self,
        cell: CellRef,
        x: f32,
        y: f32,
        g: &SheetGeometry,
        down: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(drag) = &mut self.sheet_ui.range_drag {
            drag.update(cell);
            cx.notify();
            return true;
        }
        if !down || self.draft || self.sheet_ui.in_cell {
            return false;
        }
        let Engine::Sheets(editor) = &self.engine else {
            return false;
        };
        let Some(doc) = editor.session.active() else {
            return false;
        };
        let Some(sheet) = doc.wb.active() else {
            return false;
        };
        let source = doc.selection.current();
        let left = g.x(source.start.col);
        let top = g.y(source.start.row);
        let right = g.x(source.end.col) + sheet.col_width(source.end.col) * g.z;
        let bottom = g.y(source.end.row) + sheet.row_height(source.end.row) * g.z;
        let handle = (x - right).abs() <= 5. && (y - bottom).abs() <= 5.;
        let border = x >= left - 3.
            && x <= right + 3.
            && y >= top - 3.
            && y <= bottom + 3.
            && ((x - left).abs() <= 3.
                || (x - right).abs() <= 3.
                || (y - top).abs() <= 3.
                || (y - bottom).abs() <= 3.);
        self.sheet_ui.range_drag = if handle {
            Some(RangeDrag::Fill {
                source,
                target: source,
            })
        } else if border {
            Some(RangeDrag::Move {
                source,
                anchor: cell,
                target: source,
            })
        } else {
            None
        };
        self.sheet_ui.range_drag.is_some()
    }
    pub(super) fn finish_sheet_range_drag(&mut self, copy: bool, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.sheet_ui.range_drag.take() else {
            return false;
        };
        self.sheet_ui.drag = false;
        match drag {
            RangeDrag::Fill{source,target} if source!=target=>self.sheet_run("edit.autoFill",json!({"source":source.a1(),"target":target.a1(),"mode":if copy{"copy"}else{"series"}}),cx),
            RangeDrag::Move{source,target,..} if source!=target=>{
                // Keep the engine clipboard: system text would discard formulas,
                // styles, validation and the atomic move/undo semantics.
                let result=self.execute("edit.cut",json!({"range":source.a1()}),cx).and_then(|_|self.execute("edit.paste",json!({"at":target.start.a1()}),cx));
                self.status=result.err().unwrap_or_default();
            }
            _=>{}
        }
        cx.notify();
        true
    }
}
fn fill_target(src: RangeRef, cell: CellRef) -> RangeRef {
    let below = cell.row as i64 - src.end.row as i64;
    let above = src.start.row as i64 - cell.row as i64;
    let right = cell.col as i64 - src.end.col as i64;
    let left = src.start.col as i64 - cell.col as i64;
    if below.max(above) <= 0 && right.max(left) <= 0 {
        return src;
    }
    if below.max(above) >= right.max(left) {
        if below > 0 {
            RangeRef::new(src.start, CellRef::new(cell.row, src.end.col))
        } else {
            RangeRef::new(CellRef::new(cell.row, src.start.col), src.end)
        }
    } else if right > 0 {
        RangeRef::new(src.start, CellRef::new(src.end.row, cell.col))
    } else {
        RangeRef::new(CellRef::new(src.start.row, cell.col), src.end)
    }
}
#[cfg(test)]
mod tests {
    use super::{RangeDrag, fill_target};
    use gridcraft_engine::core::{CellRef, MAX_COLS, RangeRef};
    #[::core::prelude::v1::test]
    fn range_drag_extends_one_axis_and_clamps_whole_block() {
        let source = RangeRef::new(CellRef::new(1, 1), CellRef::new(2, 2));
        assert_eq!(fill_target(source, CellRef::new(8, 3)).a1(), "B2:C9");
        let mut drag = RangeDrag::Move {
            source,
            anchor: source.start,
            target: source,
        };
        drag.update(CellRef::new(0, MAX_COLS - 1));
        assert_eq!(drag.target().width(), 2);
        assert_eq!(drag.target().end.col, MAX_COLS - 1);
        assert_eq!(drag.target().start.row, 0);
    }
    #[::core::prelude::v1::test]
    fn native_range_move_retains_formula_style_and_one_undo() {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        session
            .execute("cell.set", serde_json::json!({"cell":"A1","input":"=1+2"}))
            .unwrap();
        session
            .execute("home.bold", serde_json::json!({"range":"A1"}))
            .unwrap();
        let before = session.active().unwrap().wb.clone();
        session
            .execute("edit.cut", serde_json::json!({"range":"A1"}))
            .unwrap();
        session
            .execute("edit.paste", serde_json::json!({"at":"C3"}))
            .unwrap();
        let sheet = session.active().unwrap().wb.active().unwrap();
        assert_eq!(
            sheet.style_id(CellRef::new(2, 2)),
            before.active().unwrap().style_id(CellRef::default())
        );
        assert_eq!(
            sheet.value(CellRef::new(2, 2)),
            gridcraft_engine::core::Value::Number(3.)
        );
        session.execute("edit.undo", serde_json::json!({})).unwrap();
        assert_eq!(
            session
                .active()
                .unwrap()
                .wb
                .active()
                .unwrap()
                .value(CellRef::default()),
            gridcraft_engine::core::Value::Number(3.)
        );
        assert_eq!(
            session
                .active()
                .unwrap()
                .wb
                .active()
                .unwrap()
                .value(CellRef::new(2, 2)),
            gridcraft_engine::core::Value::Empty
        );
    }
}
