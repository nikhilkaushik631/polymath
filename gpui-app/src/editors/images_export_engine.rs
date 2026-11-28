//! Original export options and placement, isolated from the native dialog.
use super::ImagesEditor;
use lightcraft_engine::{
    Selection,
    catalog::Catalog,
    export::{Destination, ExportOptions},
};
use serde_json::Value;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Default)]
pub(super) struct ExportProgress {
    pub completed: usize,
    pub total: usize,
    pub file: String,
}
pub(super) struct ExportResult {
    pub files: Vec<Value>,
    pub postprocess: Option<Value>,
    pub cancelled: bool,
}

pub(super) fn run(
    catalog: Catalog,
    selection: Selection,
    options: ExportOptions,
    destination: Destination,
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<ExportProgress>>,
) -> Result<ExportResult, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("Image export cancelled.".into());
    }
    let mut session = ImagesEditor::native_session();
    session.catalog = catalog;
    session.selection = selection;
    let ids = if session.selection.ids.is_empty() {
        session.active().into_iter().collect()
    } else {
        session.selection.ids.clone()
    };
    if ids.is_empty() {
        return Err("Select a photo to export.".into());
    }
    let after = session.after_export(&options)?;
    let prepared = lightcraft_engine::export::prepare_batch(&mut session, &ids, &options)?;
    if let Ok(mut state) = progress.lock() {
        state.total = prepared.len();
    }
    // Keep shader compilation on the retained 8 MiB native worker. The engine's
    // multi-photo lanes use platform-default stacks, which failed in Naga on macOS.
    // Preparation fixes sequence names before this serial placement; all original
    // conflict and source-path guards remain in the original placer.
    let mut files = Vec::new();
    for item in prepared {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let completed = files.len();
        let batch = lightcraft_engine::export::run_batch(
            vec![item],
            &options,
            &destination,
            &mut |path, bytes| {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Image export cancelled.".into());
                }
                lightcraft_engine::export::write_file(path, bytes)
            },
            &|path| std::path::Path::new(path).exists(),
            false,
            &mut |_, file| {
                if let Ok(mut state) = progress.lock() {
                    state.completed = completed;
                    state.file = file.to_owned();
                }
                !cancel.load(Ordering::Relaxed)
            },
        )?;
        files.extend(batch);
        if let Ok(mut state) = progress.lock() {
            state.completed = files.len();
        }
    }
    let cancelled = cancel.load(Ordering::Relaxed);
    // This is a no-op unless the original, explicitly selected post-export
    // service was available before export began.
    let postprocess = after.run(&files, cancelled);
    Ok(ExportResult {
        files,
        postprocess,
        cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lightcraft_engine::export::{Conflict, ExportFormat, Resize};
    #[test]
    fn export_options_resize_write_and_preserve_original_and_existing_files() {
        let root =
            std::env::temp_dir().join(format!("gpui-image-export-options-{}", std::process::id()));
        std::fs::create_dir_all(root.join("out")).unwrap();
        let source = root.join("source.png");
        image::RgbaImage::from_pixel(32, 24, image::Rgba([48, 96, 144, 255]))
            .save(&source)
            .unwrap();
        let original = std::fs::read(&source).unwrap();
        let folder = root.clone();
        let (send, receive) = std::sync::mpsc::channel();
        let _work = ImagesEditor::work(move || {
            let result = (|| {
                let editor = ImagesEditor::open(&source)?;
                let options = ExportOptions {
                    format: ExportFormat::Png,
                    resize: Some(Resize::long_edge(16)),
                    naming: "result".into(),
                    ..Default::default()
                };
                let destination = Destination {
                    dir: folder.join("out").to_string_lossy().into_owned(),
                    exact: None,
                };
                let first = run(
                    editor.session.catalog.clone(),
                    editor.session.selection.clone(),
                    options.clone(),
                    destination.clone(),
                    Arc::new(AtomicBool::new(false)),
                    Arc::new(Mutex::new(ExportProgress::default())),
                )?;
                let second = run(
                    editor.session.catalog.clone(),
                    editor.session.selection.clone(),
                    options,
                    destination,
                    Arc::new(AtomicBool::new(false)),
                    Arc::new(Mutex::new(ExportProgress::default())),
                )?;
                let protected = run(
                    editor.session.catalog.clone(),
                    editor.session.selection.clone(),
                    ExportOptions {
                        format: ExportFormat::Png,
                        conflict: Conflict::Overwrite,
                        ..Default::default()
                    },
                    Destination {
                        dir: folder.to_string_lossy().into_owned(),
                        exact: None,
                    },
                    Arc::new(AtomicBool::new(false)),
                    Arc::new(Mutex::new(ExportProgress::default())),
                )?;
                Ok::<_, String>((first.files, second.files, protected.files))
            })();
            let _ = send.send(result);
            Ok(())
        });
        let (first, second, protected) = receive
            .recv_timeout(std::time::Duration::from_secs(90))
            .unwrap()
            .unwrap();
        let output = first[0]["path"].as_str().unwrap();
        assert_eq!(image::image_dimensions(output).unwrap(), (16, 12));
        assert_ne!(first[0]["path"], second[0]["path"]);
        assert!(protected[0].get("error").is_some(), "{protected:?}");
        assert_eq!(std::fs::read(root.join("source.png")).unwrap(), original);
        std::fs::remove_dir_all(root).unwrap();
    }
}
