//! Two-file scan interleaving; explicit new output and bounded reads.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::sync::Arc;

use pdfcraft_engine::interleave::{InterleaveOptions, MAX_INTERLEAVE_RANGE_BYTES, MAX_INTERLEAVE_SOURCE_BYTES};
use pdfcraft_engine::{CombineSource, FieldConflicts};
use serde_json::{Value, json};

use crate::error::{Result, ToolError, failed};
use crate::{Args, Automation};

fn read_source(path: &Path) -> Result<Arc<Vec<u8>>> {
    // Reject special files before open: opening a FIFO just to inspect its descriptor can
    // block indefinitely. Check the descriptor again to detect a changed regular file.
    let metadata = std::fs::metadata(path).map_err(failed)?;
    if !metadata.is_file() {
        return Err(ToolError::InvalidArgs("Interleave sources must be regular PDF files".into()));
    }
    if metadata.len() > MAX_INTERLEAVE_SOURCE_BYTES as u64 {
        return Err(ToolError::InvalidArgs("Interleave sources must not exceed 128 MiB each".into()));
    }
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        // Nonblocking open closes the type-check/open race for a path replaced by a FIFO.
        let descriptor = open(path, OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK, Mode::empty()).map_err(failed)?;
        std::fs::File::from(descriptor)
    };
    #[cfg(not(unix))]
    let file = std::fs::File::open(path).map_err(failed)?;
    let metadata = file.metadata().map_err(failed)?;
    if !metadata.is_file() {
        return Err(ToolError::InvalidArgs("Interleave sources must be regular PDF files".into()));
    }
    let limit = MAX_INTERLEAVE_SOURCE_BYTES as u64;
    if metadata.len() > limit {
        return Err(ToolError::InvalidArgs("Interleave sources must not exceed 128 MiB each".into()));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).map_err(failed)?;
    if bytes.len() > MAX_INTERLEAVE_SOURCE_BYTES {
        return Err(ToolError::InvalidArgs("Interleave sources must not exceed 128 MiB each".into()));
    }
    Ok(Arc::new(bytes))
}

/// Stage and sync a completed output, then publish only if the destination is still unused.
fn write_new_output(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent).map_err(failed)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(failed)?;
    temporary.write_all(bytes).map_err(failed)?;
    temporary.as_file().sync_all().map_err(failed)?;
    temporary.persist_noclobber(path).map_err(|error| failed(format!("{}: {}", path.display(), error.error)))?;
    Ok(())
}

impl Automation {
    pub(crate) fn doc_interleave(&mut self, args: &Args) -> Result<Value> {
        let should_open = args.opt_bool("open")?.unwrap_or(args.opt_str("out")?.is_none());
        let fronts = self.resolve(args.str("fronts")?, false)?;
        let backs = self.resolve(args.str("backs")?, false)?;
        // Refuse source replacement and existing destinations before doing expensive work.
        // Canonical resolution also handles a source selected through a symlink under --root.
        if let Some(out) = args.opt_str("out")? {
            let out = self.resolve(out, true)?;
            if out == fronts || out == backs || out.exists() {
                return Err(ToolError::InvalidArgs("Choose a new output file; interleaving never replaces a source or existing file".into()));
            }
        }
        let options = InterleaveOptions {
            reverse_back: args.opt_bool("reverse_back")?.unwrap_or(false),
            append_remainder: args.opt_bool("append_remainder")?.unwrap_or(false),
        };
        let field_conflicts = match args.opt_str("field_conflicts")? {
            None | Some("rename") => FieldConflicts::Rename,
            Some("merge") => FieldConflicts::Merge,
            _ => return Err(ToolError::InvalidArgs("field_conflicts must be rename or merge".into())),
        };
        let range = |key| -> Result<Option<String>> {
            let range = args.opt_str(key)?;
            if range.is_some_and(|r| r.len() > MAX_INTERLEAVE_RANGE_BYTES) {
                return Err(ToolError::InvalidArgs(format!("{key} must not exceed 4096 bytes")));
            }
            Ok(range.map(str::to_owned))
        };
        let front_range = range("front_pages")?;
        let back_range = range("back_pages")?;
        let name = |path: &Path| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Scan".into());
        let sources: [CombineSource; 2] = [(name(&fronts), read_source(&fronts)?, front_range), (name(&backs), read_source(&backs)?, back_range)];
        let passwords = [args.opt_str("front_password")?, args.opt_str("back_password")?];
        let combined = self.session.interleave_reporting(&sources, &passwords, options, field_conflicts)?;
        let output = args.opt_str("out")?.map(|out| self.resolve(out, true)).transpose()?;
        if let Some(path) = &output {
            write_new_output(path, &combined.bytes)?;
        }
        let mut forwarded = args.0.as_object().cloned().ok_or_else(|| ToolError::InvalidArgs("Arguments must be an object".into()))?;
        forwarded.remove("out");
        forwarded.insert("open".into(), json!(should_open));
        let mut result = self.deliver(&Args(&Value::Object(forwarded)), "Interleaved scans", combined.bytes)?;
        if let Some(path) = output {
            result["path"] = json!(path.to_string_lossy());
        }
        result["renamed_fields"] = json!(combined.renamed_fields);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleave_publication_does_not_clobber_a_late_destination() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.pdf");
        assert!(!path.exists());
        std::fs::write(&path, b"arrived while interleaving").unwrap();
        assert!(write_new_output(&path, b"new PDF").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"arrived while interleaving");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1, "staging file is removed");
    }

    #[cfg(unix)]
    #[test]
    fn interleave_refuses_fifo_without_waiting_for_a_writer() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("scan.pdf");
        // rustix has no mkfifo/mkfifoat on macOS; the fixture uses the system utility.
        assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
        let error = read_source(&fifo).unwrap_err();
        assert!(error.to_string().contains("regular PDF files"));
    }
}
