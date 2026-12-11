//! Read only a bounded prefix of a user-selected file for local type inspection.
use polymath_local_tools::{MAX_MIME_PREFIX_BYTES, Output, inspect_mime_bytes};
use std::{fs::OpenOptions, io::Read, path::Path};

pub(crate) fn read_mime_file(path: &Path) -> Result<Output, String> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A dropped FIFO must not block the worker waiting for a writer.
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options
        .open(path)
        .map_err(|error| format!("Could not open the selected file: {error}"))?;
    let metadata = file
        .metadata()
        .map_err(|error| format!("Could not inspect the selected file: {error}"))?;
    if !metadata.is_file() {
        return Err("Choose a regular file to inspect its type.".into());
    }
    let mut prefix = Vec::with_capacity(metadata.len().min(MAX_MIME_PREFIX_BYTES as u64) as usize);
    file.take(MAX_MIME_PREFIX_BYTES as u64)
        .read_to_end(&mut prefix)
        .map_err(|error| format!("Could not read the file header: {error}"))?;
    let filename = path.file_name().unwrap_or_default().to_string_lossy();
    inspect_mime_bytes(&prefix, &filename, metadata.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    struct Fixture(std::path::PathBuf);
    impl Fixture {
        fn new() -> Self {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir()
                .join(format!("polymath-mime-file-{}-{stamp}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn mime_file_inspection_reads_large_sparse_file_without_altering_it() {
        let dir = Fixture::new();
        let path = dir.0.join("renamed.txt");
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(b"%PDF-1.7\n").unwrap();
        file.set_len(513 * 1024 * 1024).unwrap();
        drop(file);
        let before = fs::metadata(&path).unwrap();
        let output = read_mime_file(&path).unwrap();
        assert_eq!(output.extension, "json");
        assert!(output.text.contains("application/pdf"), "{}", output.text);
        assert_eq!(fs::metadata(&path).unwrap().len(), before.len());
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            before.modified().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert!(before.blocks() * 512 < 1024 * 1024);
            assert_eq!(fs::metadata(&path).unwrap().blocks(), before.blocks());
        }
    }

    #[test]
    fn mime_file_inspection_rejects_directories_and_missing_paths() {
        let dir = Fixture::new();
        assert!(read_mime_file(&dir.0).is_err());
        assert!(read_mime_file(&dir.0.join("missing.png")).is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mime_file_inspection_rejects_fifo_without_waiting_for_a_writer() {
        let dir = Fixture::new();
        let path = dir.0.join("pipe.pdf");
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let start = std::time::Instant::now();
        assert!(read_mime_file(&path).unwrap_err().contains("regular file"));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }
}
