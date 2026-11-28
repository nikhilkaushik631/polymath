//! Local PDF handoff to the system print viewer, matching the original app.
//! Call on a worker: filesystem cleanup and viewer launch can block.
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const PREFIX: &str = "polymath-gpui-print-";
const KEEP: Duration = Duration::from_secs(3600);

pub fn print_pdf(bytes: &[u8]) -> Result<(), String> {
    let directory = std::env::temp_dir();
    remove_stale(&directory, SystemTime::now());
    print_with(&directory, bytes, open_viewer)
}

fn print_with(
    directory: &Path,
    bytes: &[u8],
    open: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if !bytes.starts_with(b"%PDF") || bytes.len() > 128 * 1024 * 1024 {
        return Err("The print output is not a PDF within the 128 MB limit".into());
    }
    let path = write_temp(directory, bytes)?;
    open(&path).inspect_err(|_| {
        let _ = std::fs::remove_file(&path);
    })
}

fn write_temp(directory: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    for _ in 0..16 {
        let serial = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(
            "{PREFIX}{}-{stamp}-{serial}.pdf",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Could not prepare print output: {error}")),
        };
        if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(format!("Could not prepare print output: {error}"));
        }
        return Ok(path);
    }
    Err("Could not create a unique print output file".into())
}

fn remove_stale(directory: &Path, now: SystemTime) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with(PREFIX) || !name.ends_with(".pdf") {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_file()
            && metadata
                .modified()
                .ok()
                .and_then(|time| now.duration_since(time).ok())
                .is_some_and(|age| age >= KEEP)
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn open_viewer(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("/usr/bin/open")
        .arg("-a")
        .arg("Preview")
        .arg(path)
        .status();
    #[cfg(not(target_os = "macos"))]
    let status = std::process::Command::new("xdg-open").arg(path).status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("Could not open the print viewer ({status})")),
        Err(error) => Err(format!("Could not open the print viewer: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn print_handoff_uses_private_unique_files_and_cleans_failed_launch() {
        let directory =
            std::env::temp_dir().join(format!("polymath-print-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let mut opened = None;
        print_with(&directory, b"%PDF-1.7\n", |path| {
            assert_eq!(std::fs::read(path).unwrap(), b"%PDF-1.7\n");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(
                    std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                    0o600
                );
            }
            opened = Some(path.to_owned());
            Ok(())
        })
        .unwrap();
        assert!(
            print_with(&directory, b"%PDF-1.7\n", |_| Err(
                "viewer unavailable".into()
            ))
            .is_err()
        );
        let first = opened.unwrap();
        let other = directory.join("unrelated.pdf");
        std::fs::write(&other, b"retain").unwrap();
        remove_stale(
            &directory,
            SystemTime::now() + KEEP + Duration::from_secs(1),
        );
        assert!(!first.exists());
        assert!(other.exists());
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
        std::fs::remove_file(other).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
