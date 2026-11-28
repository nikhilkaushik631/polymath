//! Bounded worker adapters around original preset/profile import and preset serialization.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(in crate::editors) struct PresetImport {
    state: preset_store::PresetState,
    pub response: Value,
}
impl ImagesEditor {
    pub(in crate::editors) fn preset_state(&self) -> preset_store::PresetState {
        preset_store::PresetState::capture(&self.session)
    }
    pub(in crate::editors) fn prepare_preset_import(
        state: preset_store::PresetState,
        paths: Vec<PathBuf>,
        cancel: &AtomicBool,
    ) -> Result<PresetImport, String> {
        write::check(cancel)?;
        let mut session = Self::native_session();
        // The original profile importer makes durable .cube copies inside this private store.
        // Its catalog stays empty; the authoritative GPUI catalog is never opened here.
        let root = workspace_catalog::path()?
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| {
                std::env::temp_dir().join(format!("polymath-gpui-presets-{}", std::process::id()))
            });
        session
            .open_library(root.join("preset-store"), false)
            .map_err(|error| error.to_string())?;
        state.apply(&mut session);
        let mut presets = vec![];
        let mut profiles = vec![];
        let mut failed = vec![];
        let mut skipped = 0u64;
        for path in paths {
            write::check(cancel)?;
            let lower = path.to_string_lossy().to_ascii_lowercase();
            if lower.ends_with(".cube") || lower.ends_with(".zip") || path.is_dir() {
                match session.execute("profile.import", &json!({"paths":[path]})) {
                    Ok(value) => {
                        profiles.extend(value["imported"].as_array().cloned().unwrap_or_default());
                        failed.extend(value["failed"].as_array().cloned().unwrap_or_default());
                    }
                    Err(error) => failed.push(json!([path, error.to_string()])),
                }
            }
            write::check(cancel)?;
            if !lower.ends_with(".cube") {
                match session.execute("preset.import", &json!({"paths":[path]})) {
                    Ok(value) => {
                        presets.extend(value["imported"].as_array().cloned().unwrap_or_default());
                        skipped += value["skipped"].as_u64().unwrap_or(0);
                        failed.extend(value["failed"].as_array().cloned().unwrap_or_default());
                    }
                    Err(error) => failed.push(json!([path, error.to_string()])),
                }
            }
        }
        write::check(cancel)?;
        Ok(PresetImport {
            state: preset_store::PresetState::capture(&session),
            response: json!({"imported":presets,"profiles":profiles,"failed":failed,"skipped":skipped}),
        })
    }
    pub(in crate::editors) fn apply_preset_import(&mut self, result: PresetImport) -> Value {
        result.state.apply(&mut self.session);
        result.response
    }
    pub(in crate::editors) fn export_preset_data(
        &self,
        group: Option<&str>,
    ) -> Result<Vec<lightcraft_engine::develop::Preset>, String> {
        let presets: Vec<_> = self
            .session
            .presets
            .iter()
            .filter(|preset| group.map_or(!preset.builtin, |group| preset.group == group))
            .cloned()
            .collect();
        if presets.is_empty() {
            Err("No presets to export. Create a preset first.".into())
        } else {
            Ok(presets)
        }
    }
    pub(in crate::editors) fn preset_protected_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<_> = self
            .session
            .catalog
            .photos()
            .filter_map(|photo| match &photo.source {
                lightcraft_engine::catalog::Source::File { path } => Some(PathBuf::from(path)),
                _ => None,
            })
            .collect();
        paths.extend(
            self.session
                .lut_profiles
                .iter()
                .map(|profile| PathBuf::from(&profile.file)),
        );
        paths
    }
    pub(in crate::editors) fn write_preset_export(
        mut path: PathBuf,
        presets: Vec<lightcraft_engine::develop::Preset>,
        sources: Vec<PathBuf>,
        cancel: &AtomicBool,
    ) -> Result<PathBuf, String> {
        write::check(cancel)?;
        if path.extension().is_none() {
            path.set_extension(lightcraft_engine::presets::LCPRESET_EXT);
        }
        let destination = path.canonicalize().unwrap_or_else(|_| path.clone());
        for source in sources {
            write::check(cancel)?;
            if source == path
                || source
                    .canonicalize()
                    .is_ok_and(|source| source == destination)
            {
                return Err(
                    "Choose a preset file that does not replace an original photo or profile."
                        .into(),
                );
            }
        }
        let bytes = lightcraft_engine::presets::to_lcpreset(&presets).into_bytes();
        let parent = path
            .parent()
            .ok_or("The preset destination has no folder")?;
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let temp = path.with_extension(format!(
            "{}.{}.preset-tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        write::copy(&temp, &bytes, cancel)?;
        if let Err(error) = write::check(cancel)
            .and_then(|_| std::fs::rename(&temp, &path).map_err(|error| error.to_string()))
        {
            let _ = std::fs::remove_file(temp);
            return Err(error);
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::super::ImagesEditor;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn preset_export_is_reimportable_and_preserves_protected_or_cancelled_destinations() {
        let editor = ImagesEditor::empty();
        let mut preset = editor.session.presets.iter().next().unwrap().clone();
        preset.id = "user.synthetic-export".into();
        preset.name = "Synthetic export".into();
        preset.group = "Synthetic group".into();
        preset.builtin = false;
        let root = std::env::temp_dir().join(format!("gpui-preset-export-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("original.png");
        std::fs::write(&source, b"unchanged synthetic photo").unwrap();
        let cancel = AtomicBool::new(false);
        assert!(
            ImagesEditor::write_preset_export(
                source.clone(),
                vec![preset.clone()],
                vec![source.clone()],
                &cancel
            )
            .is_err()
        );
        assert_eq!(
            std::fs::read(&source).unwrap(),
            b"unchanged synthetic photo"
        );
        let cancelled = root.join("cancelled.lcpreset");
        std::fs::write(&cancelled, b"existing preset").unwrap();
        assert!(
            ImagesEditor::write_preset_export(
                cancelled.clone(),
                vec![preset.clone()],
                vec![],
                &AtomicBool::new(true)
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&cancelled).unwrap(), b"existing preset");
        let exported = ImagesEditor::write_preset_export(
            root.join("roundtrip"),
            vec![preset.clone()],
            vec![source],
            &cancel,
        )
        .unwrap();
        assert_eq!(exported.extension().unwrap(), "lcpreset");
        let mut imported = ImagesEditor::native_session();
        let report = imported
            .execute(
                "preset.import",
                &serde_json::json!({"paths":[exported.clone()]}),
            )
            .unwrap();
        assert_eq!(report["imported"].as_array().unwrap().len(), 1);
        assert!(
            imported
                .presets
                .iter()
                .any(|p| !p.builtin && p.name == preset.name && p.settings == preset.settings)
        );
        let duplicate = imported
            .execute("preset.import", &serde_json::json!({"paths":[exported]}))
            .unwrap();
        assert_eq!(duplicate["imported"].as_array().unwrap().len(), 0);
        assert_eq!(duplicate["skipped"].as_u64(), Some(1));
        std::fs::remove_dir_all(root).unwrap();
    }
}
