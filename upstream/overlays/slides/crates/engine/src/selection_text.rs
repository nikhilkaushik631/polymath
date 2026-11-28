//! Read-only selection text for local narration.
use crate::Session;
use deckcraft_model::text::TextBody;

impl Session {
    /// Selected text or selected shapes' text, bounded by Unicode scalar values.
    /// Never changes selection, clipboard, document revision or undo.
    pub fn selected_text(&self, max_chars: usize) -> String {
        let mut out = String::new();
        let mut remaining = max_chars.min(1_000_000);
        let Some(st) = self.active() else { return out };
        if let Some(selection) = &st.selection.text {
            if let Some(body) = crate::cmd::text::body_of(st, selection) {
                let (a, b) = selection.ordered();
                append_body(&mut out, body, a, b, &mut remaining);
            }
            return out;
        }
        for id in &st.selection.shapes {
            if remaining == 0 {
                break;
            }
            let Some(shape) = st.shape(*id) else { continue };
            if let Some(body) = &shape.text {
                if !out.is_empty() {
                    append(&mut out, "\n", &mut remaining);
                }
                append_body(&mut out, body, (0, 0), (usize::MAX, usize::MAX), &mut remaining);
            }
            if let deckcraft_model::ShapeKind::Table(table) = &shape.kind {
                let range = crate::cmd::table::selected_range(st.selection.cells, *id, table);
                for (r, row) in table.rows.iter().enumerate() {
                    for (c, cell) in row.cells.iter().enumerate() {
                        if remaining == 0 {
                            return out;
                        }
                        if cell.is_covered() || !crate::cmd::table::in_range(range, r, c) {
                            continue;
                        }
                        if !out.is_empty() {
                            append(&mut out, "\n", &mut remaining);
                        }
                        append_body(&mut out, &cell.text, (0, 0), (usize::MAX, usize::MAX), &mut remaining);
                    }
                }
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
fn append_body(out: &mut String, body: &TextBody, a: (usize, usize), b: (usize, usize), remaining: &mut usize) {
    for (pi, p) in body.paragraphs.iter().enumerate().skip(a.0).take(b.0.saturating_sub(a.0).saturating_add(1)) {
        if *remaining == 0 {
            return;
        }
        if pi != a.0 {
            append(out, "\n", remaining);
        }
        let from = if pi == a.0 { a.1 } else { 0 };
        let to = if pi == b.0 { b.1 } else { usize::MAX };
        for ch in p.runs.iter().flat_map(|r| r.content().chars()).skip(from).take(to.saturating_sub(from)).take(*remaining) {
            out.push(ch);
            *remaining -= 1;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn selected_text_preserves_unicode_clipboard_and_document() {
        let mut s = Session::with_new();
        let id = s.execute("shape.insert", &json!({"preset":"rect", "rect":[20,20,200,80]})).unwrap()["id"].as_u64().unwrap();
        s.execute("text.edit", &json!({"id":id})).unwrap();
        s.execute("text.insert", &json!({"text":"αβγ delta"})).unwrap();
        s.execute("edit.selectAll", &json!({})).unwrap();
        s.clipboard.plain = "keep clipboard".into();
        let revision = s.doc().unwrap().revision;
        assert_eq!(s.selected_text(2), "αβ");
        assert_eq!(s.selected_text(99), "αβγ delta");
        assert_eq!(s.clipboard.plain, "keep clipboard");
        assert_eq!(s.doc().unwrap().revision, revision);
    }
}
