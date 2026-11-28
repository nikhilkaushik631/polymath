use deckcraft_engine::Session;
use serde_json::{Value, json};
use std::path::Path;

pub struct SlidesEditor {
    pub session: Session,
    pub source_path: Option<std::path::PathBuf>,
}
impl SlidesEditor {
    pub fn new_document() -> Result<Self, String> {
        let mut editor = Self {
            session: Session::new(),
            source_path: None,
        };
        editor.command("file.new", json!({}))?;
        Ok(editor)
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        let bytes = super::read_document(path)?;
        let name = path.to_string_lossy();
        let doc = deckcraft_engine::cmd::file::open_presentation(&name, &bytes)
            .map_err(|e| e.to_string())?;
        let mut session = Session::new();
        deckcraft_engine::cmd::file::add_opened(&mut session, &name, None, doc);
        Ok(Self {
            session,
            source_path: Some(path.to_owned()),
        })
    }
    pub fn dirty(&self) -> bool {
        self.session.active().is_some_and(|d| d.is_dirty())
    }
    pub fn command(&mut self, id: &str, params: Value) -> Result<Value, String> {
        self.session.execute(id, &params).map_err(|e| e.to_string())
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.command("edit.undo", json!({})).map(|_| ())
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.command("edit.redo", json!({})).map(|_| ())
    }
    pub fn save_copy(&mut self, path: &Path) -> Result<(), String> {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(
            ext.as_str(),
            "pptx" | "potx" | "ppsx" | "deckcraft" | "pdf" | "txt" | "md"
        ) {
            return Err("Choose .pptx, .deckcraft, .pdf, .txt, or .md for this export.".into());
        }
        let doc = self.session.doc().map_err(|e| e.to_string())?;
        let format = deckcraft_engine::cmd::file::format_for_path(&path.to_string_lossy());
        let bytes =
            deckcraft_engine::cmd::file::save_bytes(&doc.doc, format).map_err(|e| e.to_string())?;
        super::write_copy(path, &bytes)?;
        if matches!(format, "pptx" | "deckcraft") {
            let doc = self.session.doc_mut().map_err(|e| e.to_string())?;
            doc.saved_doc = doc.doc.clone();
            doc.path = Some(path.to_string_lossy().into_owned());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slide_edit_undo_and_native_roundtrip() {
        let mut editor = SlidesEditor::new_document().unwrap();
        let count = editor.session.doc().unwrap().doc.slides.len();
        editor
            .command("slide.new", json!({"title": "GPUI"}))
            .unwrap();
        assert_eq!(editor.session.doc().unwrap().doc.slides.len(), count + 1);
        editor.undo().unwrap();
        assert_eq!(editor.session.doc().unwrap().doc.slides.len(), count);
        editor.redo().unwrap();
        let path =
            std::env::temp_dir().join(format!("gpui-slides-{}.deckcraft", std::process::id()));
        editor.save_copy(&path).unwrap();
        assert!(!editor.dirty());
        assert_eq!(
            SlidesEditor::open(&path)
                .unwrap()
                .session
                .doc()
                .unwrap()
                .doc
                .slides
                .len(),
            count + 1
        );
        assert!(editor.save_copy(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
