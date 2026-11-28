//! Separate GPUI Images catalog. Loading reads one catalog, never scans folders.
//! The legacy Lightcraft catalog and original photo paths are never rewritten.
use lightcraft_engine::{Selection, catalog::Catalog};
use serde::Deserialize;
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

#[derive(Deserialize)]
pub(super) struct WorkspaceSnapshot {
    pub version: u32,
    pub catalog: Catalog,
    pub selection: Selection,
    #[serde(default)]
    pub export_presets: Vec<lightcraft_engine::export::ExportPreset>,
    #[serde(default)]
    pub last_export: Option<serde_json::Value>,
    #[serde(default)]
    pub presets: super::preset_store::PresetState,
}

pub(super) fn path() -> Result<Option<PathBuf>, String> {
    if let Some(folder) = std::env::var_os("POLYMATH_GPUI_IMAGES_DIR") {
        let folder = PathBuf::from(folder);
        if !folder.is_absolute() {
            return Err("The Images catalog folder must be an absolute path.".into());
        }
        return Ok(Some(folder.join("library.json")));
    }
    if cfg!(test) || std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
        return Ok(None);
    }
    Ok(std::env::var_os("HOME").map(|home| {
        PathBuf::from(home).join("Library/Application Support/Polymath/gpui-images/library.json")
    }))
}

pub(super) fn load() -> Result<Option<WorkspaceSnapshot>, String> {
    let Some(path) = path()? else { return Ok(None) };
    load_from(&path)
}

fn load_from(path: &Path) -> Result<Option<WorkspaceSnapshot>, String> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not open the Images library: {error}")),
    };
    let mut bytes = Vec::new();
    file.take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("The saved Images library exceeds 32 MiB.".into());
    }
    let snapshot: WorkspaceSnapshot = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Could not read the saved Images library: {e}"))?;
    if snapshot.version != 1 {
        return Err("This Images library version is not supported.".into());
    }
    Ok(Some(snapshot))
}

pub(super) fn save_bytes(bytes: &[u8], cancel: &AtomicBool) -> Result<(), String> {
    let path = path()?.ok_or("Images library persistence is disabled for this session.")?;
    save_to(&path, bytes, cancel)
}

pub(super) fn save_to(path: &Path, bytes: &[u8], cancel: &AtomicBool) -> Result<(), String> {
    super::write::check(cancel)?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("The Images library exceeds 32 MiB.".into());
    }
    let parent = path
        .parent()
        .ok_or("The Images catalog has no parent folder")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let temporary = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    super::write::copy(&temporary, bytes, cancel)?;
    if let Err(error) = super::write::check(cancel)
        .and_then(|_| std::fs::rename(&temporary, path).map_err(|e| e.to_string()))
    {
        let _ = std::fs::remove_file(temporary);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_catalog_roundtrip_and_cancel_keep_the_saved_library() {
        let folder =
            std::env::temp_dir().join(format!("gpui-images-workspace-{}", std::process::id()));
        let path = folder.join("library.json");
        let session = lightcraft_engine::Session::new();
        let bytes=serde_json::to_vec(&serde_json::json!({"version":1,"catalog":session.catalog,"selection":session.selection})).unwrap();
        save_to(&path, &bytes, &AtomicBool::new(false)).unwrap();
        let snapshot = load_from(&path).unwrap().unwrap();
        assert!(snapshot.catalog.photos().next().is_none());
        assert!(save_to(&path, b"invalid replacement", &AtomicBool::new(true)).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
