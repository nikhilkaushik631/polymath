//! Sequential export and bounded archive staging.
use super::*;
#[allow(clippy::too_many_arguments)]
pub(super) fn export_queue(
    tx: &mpsc::SyncSender<Event>,
    cancel: &AtomicBool,
    paths: &[PathBuf],
    options: &core::Options,
    destination: &Path,
    source: Option<&str>,
    id: &str,
    kind: Kind,
    batch: bool,
) {
    let ext = if matches!(kind, Kind::Metadata | Kind::Dimensions) {
        "json"
    } else {
        options.format.extension()
    };
    for (index, path) in paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(Event::Failed {
                index: None,
                error: "Cancelled. Completed copies are kept; remaining images were not processed."
                    .into(),
            });
            break;
        }
        if tx.send(Event::Started(index)).is_err() {
            return;
        }
        let result = (|| {
            let processed = core::process_file(path, &options, &cancel)?;
            validate_source(source, &processed.metadata)?;
            let bytes = match processed.output {
                Some(bytes) => bytes,
                None => serde_json::to_vec_pretty(&metadata_json(
                    &processed.metadata,
                    kind == Kind::Dimensions,
                ))
                .map_err(|e| e.to_string())?,
            };
            let target = if batch {
                available_name(&destination, path, id, ext)?
            } else {
                destination.to_path_buf()
            };
            if !batch
                && !target
                    .extension()
                    .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(ext))
            {
                return Err(format!("Choose a filename ending in .{ext}."));
            }
            core::publish_new(path, &target, &bytes, &cancel)?;
            Ok::<_, String>((target, processed.warnings))
        })();
        let event = match result {
            Ok((path, warnings)) => Event::Saved {
                index,
                path,
                warnings,
            },
            Err(error) => Event::Failed {
                index: Some(index),
                error,
            },
        };
        if tx.send(event).is_err() {
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    tx: &mpsc::SyncSender<Event>,
    cancel: &AtomicBool,
    paths: &[PathBuf],
    options: &core::Options,
    destination: &Path,
    source: Option<&str>,
    id: &str,
    kind: Kind,
    batch: bool,
    archive: bool,
) {
    if !archive {
        export_queue(
            tx,
            cancel,
            paths,
            options,
            destination,
            source,
            id,
            kind,
            batch,
        );
        return;
    }
    if let Err(error) = zip_queue(tx, cancel, paths, options, destination, source, id, kind) {
        let _ = tx.send(Event::Failed { index: None, error });
    }
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn zip_queue(
    tx: &mpsc::SyncSender<Event>,
    cancel: &AtomicBool,
    paths: &[PathBuf],
    options: &core::Options,
    destination: &Path,
    source: Option<&str>,
    id: &str,
    kind: Kind,
) -> Result<(), String> {
    use std::io::Write;
    if !destination
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
    {
        return Err("Choose a filename ending in .zip.".into());
    }
    let parent = destination.parent().ok_or("Choose a destination folder.")?;
    let mut random = [0u8; 12];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let nonce = random
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let stage_path = parent.join(format!(".polymath-images-{nonce}.tmp"));
    let mut open = std::fs::OpenOptions::new();
    open.write(true).read(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    let file = open
        .open(&stage_path)
        .map_err(|e| format!("Could not stage ZIP: {e}"))?;
    let stage = Stage(stage_path);
    let mut writer = zip::ZipWriter::new(file);
    let mut names = std::collections::BTreeSet::new();
    let mut completed = Vec::new();
    let mut budget = 0usize;
    let ext = if matches!(kind, Kind::Metadata | Kind::Dimensions) {
        "json"
    } else {
        options.format.extension()
    };
    for (index, path) in paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(
                "Cancelled. The unfinished ZIP was removed; no archive was published.".into(),
            );
        }
        tx.send(Event::Started(index))
            .map_err(|_| "Image task closed.")?;
        let processed = match core::process_file(path, options, cancel).and_then(|p| {
            validate_source(source, &p.metadata)?;
            Ok(p)
        }) {
            Ok(value) => value,
            Err(error) => {
                let _ = tx.send(Event::Failed {
                    index: Some(index),
                    error,
                });
                continue;
            }
        };
        let bytes = match processed.output {
            Some(bytes) => bytes,
            None => serde_json::to_vec_pretty(&metadata_json(
                &processed.metadata,
                kind == Kind::Dimensions,
            ))
            .map_err(|e| e.to_string())?,
        };
        budget = budget
            .checked_add(bytes.len())
            .ok_or("ZIP size exceeded.")?;
        if budget > 255 * 1024 * 1024 {
            return Err(
                "The ZIP exceeds the 256 MiB limit. Export copies to a folder instead.".into(),
            );
        }
        let stem = safe_stem(path);
        let mut name = format!("{stem}-{id}.{ext}");
        let mut suffix = 1;
        while !names.insert(name.clone()) {
            name = format!("{stem}-{id}-{suffix}.{ext}");
            suffix += 1;
        }
        writer
            .start_file(
                name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored),
            )
            .map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
        completed.push((index, processed.warnings));
    }
    if completed.is_empty() {
        return Err("No images could be exported. No ZIP was published.".into());
    }
    let file = writer.finish().map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    core::publish_staged_new(&stage.0, destination, paths, cancel)?;
    for (index, warnings) in completed {
        tx.send(Event::Saved {
            index,
            path: destination.to_path_buf(),
            warnings,
        })
        .map_err(|_| "Image task closed.")?;
    }
    Ok(())
}
