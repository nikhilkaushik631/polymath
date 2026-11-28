//! Bounded selection text for narration; never changes the clipboard or workbook.
use crate::{Session, core::CellRef};

impl Session {
    /// Visible selected cell values, separated by tabs and newlines. `max_chars`
    /// bounds output by Unicode scalar values; callers can request one extra
    /// character to detect that a narration limit was exceeded.
    pub fn selected_text(&self, max_chars: usize) -> String {
        let mut remaining = max_chars.min(1_000_000);
        let mut out = String::new();
        let Some(doc) = self.active() else { return out };
        let Some(sheet) = doc.wb.active() else { return out };
        let Some(used) = sheet.used_range() else { return out };
        for range in &doc.selection.ranges {
            let Some(range) = range.intersection(&used) else { continue };
            for row in range.start.row..=range.end.row {
                if remaining == 0 {
                    return out;
                }
                if sheet.is_row_hidden(row) {
                    continue;
                }
                for col in range.start.col..=range.end.col {
                    if remaining == 0 {
                        return out;
                    }
                    if col != range.start.col {
                        append(&mut out, "\t", &mut remaining);
                    }
                    // Text cells can be large; borrow their value before bounding
                    // it rather than cloning the entire cell into a temporary.
                    let cell = CellRef::new(row, col);
                    if let gridcraft_core::Value::Text(text) = sheet.value(cell) {
                        append(&mut out, &text, &mut remaining);
                    } else {
                        append(&mut out, &crate::display::value_text(&doc.wb, sheet, cell), &mut remaining);
                    }
                }
                append(&mut out, "\n", &mut remaining);
            }
        }
        out
    }
}

fn append(out: &mut String, text: &str, remaining: &mut usize) {
    for ch in text.chars().take(*remaining) {
        out.push(ch);
        *remaining -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn selected_text_is_bounded_unicode_and_does_not_replace_clipboard() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("cell.set", json!({"cell":"A1", "input":"αβγ"})).unwrap();
        s.execute("cell.set", json!({"cell":"B1", "input":"42"})).unwrap();
        s.execute("edit.copy", json!({"range":"B1"})).unwrap();
        s.execute("selection.set", json!({"range":"A1:B1"})).unwrap();
        let before = serde_json::to_value(&s.doc().unwrap().wb).unwrap();
        assert_eq!(s.selected_text(2), "αβ");
        assert_eq!(s.selected_text(20), "αβγ\t42\n");
        assert_eq!(s.selected_text(0), "");
        assert_eq!(s.clipboard.as_ref().unwrap().text, "42\n");
        assert_eq!(serde_json::to_value(&s.doc().unwrap().wb).unwrap(), before);
    }
}
