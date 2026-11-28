//! Only enumerate folders explicitly selected by the user. Never recurse.
use crate::documents::FileKind;
use std::path::{Path, PathBuf};
#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub kind: FileKind,
    pub modified: Option<std::time::SystemTime>,
}
pub fn scan(folder: &Path) -> Result<Vec<Entry>, String> {
    let mut result = Vec::new();
    for entry in std::fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .take(5001)
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
            continue;
        }
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let kind = FileKind::for_path(&path);
        if kind != FileKind::Unsupported {
            result.push(Entry {
                path,
                name: entry.file_name().to_string_lossy().into_owned(),
                kind,
                modified: entry.metadata().ok().and_then(|m| m.modified().ok()),
            });
        }
        if result.len() >= 5000 {
            break;
        }
    }
    result.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(result)
}
