use serde_json::{Value, json};
use std::path::Path;
use wordcraft_engine::{
    Session,
    doc::{Document, Pos, StoryRef},
};

pub struct WriterEditor {
    pub session: Session,
}

impl WriterEditor {
    pub fn new_document() -> Self {
        Self {
            session: Session::new(Document::from_text("")),
        }
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let bytes = super::read_document(path)?;
        let doc = wordcraft_engine::io::open_bytes(&path.to_string_lossy(), &bytes)?;
        let mut session = Session::new(doc);
        session.path = Some(path.to_owned());
        Ok(Self { session })
    }

    pub fn text(&self) -> String {
        self.session.doc.plain_text(StoryRef::Body)
    }
    pub fn dirty(&self) -> bool {
        self.session.dirty
    }
    pub fn command(&mut self, id: &str, params: Value) -> Result<Value, String> {
        self.session.run(id, &params).map_err(|e| e.to_string())
    }
    pub fn insert(&mut self, text: &str) -> Result<(), String> {
        let command = if self.session.math.is_some() {
            "equation.type"
        } else {
            "text.insert"
        };
        self.command(command, json!({"text": text, "raw": true}))
            .map(|_| ())
    }
    /// Engine positions use UTF-8 byte offsets, not GPUI's UTF-16 input offsets.
    pub fn select(&mut self, anchor: Pos, focus: Pos) -> Result<(), String> {
        self.command("select.range", json!({"anchor": anchor, "focus": focus}))
            .map(|_| ())
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.command("edit.undo", json!({})).map(|_| ())
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.command("edit.redo", json!({})).map(|_| ())
    }
    /// Editable native, Word, ODT and RTF saves clear the dirty marker.
    /// Text/PDF and other export formats remain copies of the retained document.
    pub fn save_copy(&mut self, path: &Path) -> Result<(), String> {
        let name = path.to_string_lossy();
        self.session.stamp_save();
        let bytes = wordcraft_engine::io::save_bytes_with(
            &name,
            &self.session.doc,
            self.session
                .password
                .as_ref()
                .map(wordcraft_engine::io::Password::as_str),
        )?;
        super::write_copy(path, &bytes)?;
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "json" | "odt" | "rtf")
            || wordcraft_engine::io::is_word_package(&ext)
        {
            self.session.path = Some(path.to_owned());
            self.session.dirty = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_insertion_and_undo_stay_inside_an_active_equation() {
        let mut editor = WriterEditor::new_document();
        editor
            .command("insert.equation", json!({"linear":"x"}))
            .unwrap();
        let at = editor.session.math.as_ref().unwrap().at.clone();
        editor.insert("+y").unwrap();
        assert!(editor.session.math.is_some());
        let paragraph = editor.session.doc.para_at(&at).unwrap();
        assert_eq!(
            paragraph.text.to_string(),
            wordcraft_engine::doc::para::OBJ.to_string()
        );
        assert!(
            paragraph
                .object_at(at.off)
                .unwrap()
                .plain_text()
                .contains('y')
        );
        editor.undo().unwrap();
        let paragraph = editor.session.doc.para_at(&at).unwrap();
        assert!(
            !paragraph
                .object_at(at.off)
                .unwrap()
                .plain_text()
                .contains('y')
        );
    }
    #[test]
    fn writer_selection_unicode_undo_and_native_roundtrip() {
        let mut editor = WriterEditor::new_document();
        editor.insert("Hello 世界").unwrap();
        editor.session.close_typing();
        editor.select(Pos::body(0, 6), Pos::body(0, 12)).unwrap();
        editor.insert("GPUI").unwrap();
        assert_eq!(editor.text(), "Hello GPUI");
        editor.undo().unwrap();
        assert_eq!(editor.text(), "Hello 世界");
        editor.redo().unwrap();
        let path = std::env::temp_dir().join(format!("gpui-writer-{}.json", std::process::id()));
        editor.save_copy(&path).unwrap();
        assert!(!editor.dirty());
        assert_eq!(WriterEditor::open(&path).unwrap().text(), "Hello GPUI");
        assert!(editor.save_copy(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
