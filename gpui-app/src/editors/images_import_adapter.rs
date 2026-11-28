//! Review import/recovery bridge. UI jobs retain their cancellation token until handoff ends.
use super::*;
use std::sync::atomic::AtomicBool;

pub(in crate::editors) struct ImportConfiguration {
    pub presets: lightcraft_engine::presets::PresetList,
    pub metadata: Vec<lightcraft_engine::cmd::metadata::MetadataPreset>,
}
pub(in crate::editors) struct ReviewImport {
    imported: ImportedImages,
    pub saved: Option<SavedAdjustments>,
    pub response: Value,
}
impl ImagesEditor {
    pub(in crate::editors) fn import_configuration(&self) -> ImportConfiguration {
        ImportConfiguration {
            presets: self.session.presets.clone(),
            metadata: self.session.metadata_presets.clone(),
        }
    }
    pub(in crate::editors) fn catalog_path() -> Result<Option<PathBuf>, String> {
        workspace_catalog::path()
    }
    pub(in crate::editors) fn recover_import() -> Result<Option<SavedAdjustments>, String> {
        let Some(path) = workspace_catalog::path()? else {
            return Ok(None);
        };
        let root = path
            .parent()
            .ok_or("The Images catalog folder is unavailable")?;
        import_transaction::recover(root, &path)
    }
    pub(in crate::editors) fn apply_recovered_import(&mut self, saved: &SavedAdjustments) {
        self.workspace = true;
        self.session.catalog = saved.catalog.clone();
        self.session.selection = saved.selection.clone();
        self.session.export_presets = saved.export_presets.clone();
        self.session.last_export = saved.last_export.clone();
        saved.presets.apply(&mut self.session);
        self.session.redo.clear();
        self.mark_saved(saved);
    }
    pub(in crate::editors) fn reviewed_import(
        baseline: SavedAdjustments,
        config: ImportConfiguration,
        params: Value,
        catalog_path: Option<PathBuf>,
        cancel: &AtomicBool,
    ) -> Result<ReviewImport, String> {
        if let Some(path) = catalog_path {
            let root = path
                .parent()
                .ok_or("The Images catalog folder is unavailable")?;
            let mut staged = import_transaction::stage_configured(
                root,
                baseline,
                &params,
                cancel,
                Some(config),
            )?;
            // Once commit may have moved sources, even a requested cancellation must finish
            // the durable catalog handoff. The UI keeps this worker in its quit wait set.
            let saved = staged.handoff(&path)?;
            let imported = Self::imported_session(staged.session);
            Ok(ReviewImport {
                imported,
                saved: Some(saved),
                response: staged.response,
            })
        } else {
            if params["mode"].as_str().is_some_and(|mode| mode != "add") {
                return Err("Copy and Move require a persistent Images library.".into());
            }
            super::write::check(cancel)?;
            let mut session = Self::native_session();
            baseline.presets.apply(&mut session);
            session.catalog = baseline.catalog;
            session.selection = baseline.selection;
            session.presets = config.presets;
            session.metadata_presets = config.metadata;
            let response = session
                .execute("library.import", &params)
                .map_err(|error| error.to_string())?;
            Ok(ReviewImport {
                imported: Self::imported_session(session),
                saved: None,
                response,
            })
        }
    }
    fn imported_session(session: Session) -> ImportedImages {
        let anchor = session
            .active()
            .and_then(|id| session.catalog.photo(id))
            .and_then(|photo| match &photo.source {
                lightcraft_engine::catalog::Source::File { path } => {
                    std::fs::canonicalize(path).ok().and_then(|path| {
                        std::fs::metadata(&path)
                            .ok()
                            .map(|metadata| (path, metadata.len()))
                    })
                }
                _ => None,
            });
        ImportedImages {
            catalog: session.catalog,
            selection: session.selection,
            undo: session.undo,
            anchor,
        }
    }
    pub(in crate::editors) fn apply_reviewed_import(&mut self, result: ReviewImport) -> Value {
        self.apply_import(result.imported);
        if let Some(saved) = result.saved {
            self.workspace = true;
            self.mark_saved(&saved);
        }
        result.response
    }
}

#[cfg(test)]
mod tests {
    use super::ImagesEditor;
    use serde_json::json;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn reviewed_copy_keeps_prior_edits_and_undo_while_persisting_album_and_keywords() {
        let root =
            std::env::temp_dir().join(format!("gpui-reviewed-import-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let first = root.join("first.png");
        let second = root.join("second.png");
        image::RgbaImage::from_pixel(16, 12, image::Rgba([48, 96, 144, 255]))
            .save(&first)
            .unwrap();
        image::RgbaImage::from_pixel(16, 12, image::Rgba([144, 96, 48, 255]))
            .save(&second)
            .unwrap();
        let original = std::fs::read(&second).unwrap();
        let mut editor = ImagesEditor::empty();
        let imported =
            ImagesEditor::prepare_import(editor.session.catalog.clone(), vec![first]).unwrap();
        editor.apply_import(imported);
        let first_id = editor.session.active().unwrap();
        editor
            .command(
                "develop.set",
                json!({"control":"light.exposure","value":0.7}),
            )
            .unwrap();
        let previous = editor.session.develop_of(first_id).unwrap();
        let undo_count = editor.session.undo.len();
        let destination = root.join("Copies");
        let catalog = root.join("private/library.json");
        let result = ImagesEditor::reviewed_import(
            editor.saved_snapshot(),
            editor.import_configuration(),
            json!({
                "paths":[second],"mode":"copy","destination":destination,"organize":"flat",
                "albumName":"Reviewed photos","keywords":["reviewed"]
            }),
            Some(catalog.clone()),
            &AtomicBool::new(false),
        )
        .unwrap();
        editor.apply_reviewed_import(result);
        assert!(!editor.dirty());
        assert_eq!(editor.session.catalog.photos().count(), 2);
        assert_eq!(editor.session.undo.len(), undo_count + 1);
        assert_eq!(editor.session.develop_of(first_id).unwrap(), previous);
        let second_id = editor.session.active().unwrap();
        assert_ne!(first_id, second_id);
        assert!(
            editor
                .session
                .catalog
                .photo(second_id)
                .unwrap()
                .meta
                .keywords
                .contains(&"reviewed".into())
        );
        assert!(
            editor
                .session
                .catalog
                .albums()
                .any(|album| album.name == "Reviewed photos")
        );
        assert_eq!(std::fs::read(&second).unwrap(), original);
        assert_eq!(
            std::fs::read(destination.join("second.png")).unwrap(),
            original
        );
        assert!(catalog.exists());
        editor.undo().unwrap();
        assert_eq!(editor.session.catalog.photos().count(), 1);
        assert_eq!(editor.session.develop_of(first_id).unwrap(), previous);
        assert!(editor.dirty());
        editor.redo().unwrap();
        assert_eq!(editor.session.catalog.photos().count(), 2);
        std::fs::remove_dir_all(root).unwrap();
    }
}
