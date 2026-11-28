use gridcraft_engine::{DocState, Session};
use serde_json::{Value, json};
use std::path::Path;

pub struct SheetsEditor {
    pub session: Session,
    pub warnings: Vec<String>,
    pub source_path: Option<std::path::PathBuf>,
}

impl SheetsEditor {
    pub fn new_document() -> Self {
        let mut session = Session::new();
        session.new_workbook();
        Self {
            session,
            warnings: Vec::new(),
            source_path: None,
        }
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        let bytes = super::read_document(path)?;
        let name = path.to_string_lossy();
        let (wb, warnings) =
            gridcraft_engine::io::open_bytes(&name, &bytes).map_err(|e| e.to_string())?;
        let mut session = Session::new();
        // No original save target: macro/template/import originals must always
        // pass through an explicit Save As instead of silently losing features.
        session.add_document(DocState::new(wb, None, name.into_owned()));
        Ok(Self {
            session,
            warnings,
            source_path: Some(path.to_owned()),
        })
    }
    pub fn dirty(&self) -> bool {
        self.session.active().is_some_and(|d| d.is_dirty())
    }
    pub fn command(&mut self, id: &str, params: Value) -> Result<Value, String> {
        self.session.execute(id, params).map_err(|e| e.to_string())
    }
    pub fn cell(&mut self, address: &str) -> Result<Value, String> {
        self.command("cell.get", json!({"cell": address}))
    }
    pub fn set_cell(&mut self, address: &str, input: &str) -> Result<(), String> {
        self.command("cell.set", json!({"cell": address, "input": input}))
            .map(|_| ())
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.command("edit.undo", json!({})).map(|_| ())
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.command("edit.redo", json!({})).map(|_| ())
    }
    pub fn save_copy(&mut self, path: &Path) -> Result<(), String> {
        let doc = self.session.doc().map_err(|e| e.to_string())?;
        let bytes = gridcraft_engine::io::save_bytes(&doc.wb, &path.to_string_lossy())
            .map_err(|e| e.to_string())?;
        super::write_copy(path, &bytes)?;
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "xlsx" | "json") {
            let doc = self.session.doc_mut().map_err(|e| e.to_string())?;
            doc.saved = doc.wb.clone();
            doc.path = Some(path.to_string_lossy().into_owned());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_undo_save_and_reopen_use_the_retained_engine() {
        let mut editor = SheetsEditor::new_document();
        editor.set_cell("A1", "21").unwrap();
        editor.set_cell("B1", "=A1*2").unwrap();
        assert_eq!(editor.cell("B1").unwrap()["text"], "42");
        editor.set_cell("A1", "7").unwrap();
        assert_eq!(editor.cell("B1").unwrap()["text"], "14");
        editor.undo().unwrap();
        assert_eq!(editor.cell("B1").unwrap()["text"], "42");
        editor.redo().unwrap();
        let path = std::env::temp_dir().join(format!("gpui-sheets-{}.xlsx", std::process::id()));
        editor.save_copy(&path).unwrap();
        assert!(!editor.dirty());
        let mut reopened = SheetsEditor::open(&path).unwrap();
        assert_eq!(reopened.cell("B1").unwrap()["text"], "14");
        assert!(editor.save_copy(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
