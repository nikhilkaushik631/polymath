//! Retained engine sessions. Views borrow these adapters; changing the visible
//! workspace never reconstructs a document or drops its native undo history.
pub mod images;
pub mod images_view;
pub mod input;
pub mod sheets;
pub mod slides;
pub mod view;
pub mod writer;

use std::io::{Read, Write};
use std::path::Path;

pub(super) fn read_document(path: &Path) -> Result<Vec<u8>, String> {
    const LIMIT: u64 = 256 * 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("This editor accepts files up to 256 MiB.".into());
    }
    Ok(bytes)
}

/// Save As publishes a new file only. Never truncate a user file, including a
/// destination created between the picker returning and serialization finishing.
pub(super) fn write_copy(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(error.to_string());
    }
    Ok(())
}

/// Version observed before serialization. Refuse to replace a destination changed
/// by another writer while the background save was preparing its bytes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct SaveStamp {
    len: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64),
}
impl SaveStamp {
    pub(super) fn read(path: &Path) -> Result<Self, String> {
        let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("The save destination is not a regular file.".into());
        }
        Ok(Self {
            len: meta.len(),
            modified: meta.modified().map_err(|e| e.to_string())?,
            #[cfg(unix)]
            identity: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino())
            },
        })
    }
}

/// Explicit Save uses a sibling temporary file and a single atomic rename, so a
/// serialization/write failure never truncates the current document.
pub(super) fn replace_document(path: &Path, bytes: &[u8], stamp: &SaveStamp) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path.parent().ok_or("The document has no parent folder.")?;
    let permissions = std::fs::metadata(path)
        .map_err(|e| e.to_string())?
        .permissions();
    let (temp, mut file) = loop {
        let candidate = parent.join(format!(
            ".polymath-save-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    };
    let result = (|| {
        file.set_permissions(permissions)
            .map_err(|e| e.to_string())?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())?;
        if &SaveStamp::read(path)? != stamp {
            return Err("The file changed while saving. Use Save As to keep both versions.".into());
        }
        std::fs::rename(&temp, path).map_err(|e| e.to_string())
    })();
    drop(file);
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod save_tests {
    use super::{SaveStamp, replace_document, write_copy};
    #[test]
    fn current_path_save_is_atomic_and_rejects_changed_destinations() {
        let dir = std::env::temp_dir().join(format!("polymath-save-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("document.json");
        write_copy(&path, b"original").unwrap();
        let original = SaveStamp::read(&path).unwrap();
        replace_document(&path, b"updated", &original).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"updated");
        assert!(replace_document(&path, b"stale", &original).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"updated");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert!(write_copy(&path, b"copy").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

pub mod vector_icons;
mod writer_icons;
