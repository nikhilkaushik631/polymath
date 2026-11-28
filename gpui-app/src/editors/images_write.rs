//! Cancellable publication of new image output; existing destinations are untouched.
use std::{
    io::Write,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) fn check(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("Image write cancelled.".into())
    } else {
        Ok(())
    }
}
pub(crate) fn copy(path: &Path, bytes: &[u8], cancel: &AtomicBool) -> Result<(), String> {
    check(cancel)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let result = (|| {
        for chunk in bytes.chunks(64 * 1024) {
            check(cancel)?;
            file.write_all(chunk).map_err(|e| e.to_string())?;
        }
        file.sync_all().map_err(|e| e.to_string())?;
        check(cancel)
    })();
    drop(file);
    if result.is_err() {
        let _ = std::fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_image_copy_preserves_existing_files_and_creates_no_output() {
        let root = std::env::temp_dir().join(format!("gpui-image-cancel-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let existing = root.join("existing.png");
        let output = root.join("new.png");
        std::fs::write(&existing, b"original").unwrap();
        assert!(copy(&output, b"new", &AtomicBool::new(true)).is_err());
        assert!(!output.exists());
        assert!(copy(&existing, b"replacement", &AtomicBool::new(false)).is_err());
        assert_eq!(std::fs::read(&existing).unwrap(), b"original");
        std::fs::remove_dir_all(root).unwrap();
    }
}
