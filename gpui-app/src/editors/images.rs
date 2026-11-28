//! Nondestructive Images session. Loading this adapter never opens or modifies
//! the user's persistent Lightcraft library and never enables automatic XMP.
use lightcraft_engine::{Session, catalog::Catalog};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
#[path = "images_preset_store.rs"]
mod preset_store;
#[path = "images_worker.rs"]
mod worker;
#[path = "images_catalog.rs"]
mod workspace_catalog;
#[path = "images_write.rs"]
pub(super) mod write;

pub struct ImagesEditor {
    pub session: Session,
    initial: Catalog,
    source: PathBuf,
    source_len: u64,
    initial_selection: lightcraft_engine::Selection,
    initial_export_presets: Vec<lightcraft_engine::export::ExportPreset>,
    initial_last_export: Option<Value>,
    initial_presets: preset_store::PresetState,
    initial_preset_generation: u64,
    workspace: bool,
}
pub(super) struct ImportedImages {
    catalog: Catalog,
    selection: lightcraft_engine::Selection,
    undo: Vec<lightcraft_engine::UndoEntry>,
    anchor: Option<(PathBuf, u64)>,
}
impl ImagesEditor {
    pub(crate) fn work<T: Send + 'static>(
        operation: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> impl std::future::Future<Output = Result<T, String>> + Send {
        worker::spawn(operation)
    }
    /// Install the original local file decoders for every preview/export worker.
    /// Hook construction itself performs no reads and starts no native service.
    pub(super) fn native_session() -> Session {
        let mut session = Session::new().with_fs().with_system_clock();
        session.xmp.auto_write = false;
        session.media.set_budget(128 * 1024 * 1024);
        session
    }
    /// Empty library for the Images workspace. No directories or catalogs are read.
    pub fn empty() -> Self {
        let mut session = Self::native_session();
        session.xmp.auto_write = false;
        session.media.set_budget(128 * 1024 * 1024);
        Self {
            initial: session.catalog.clone(),
            initial_selection: session.selection.clone(),
            initial_export_presets: Vec::new(),
            initial_last_export: None,
            initial_presets: preset_store::PresetState::capture(&session),
            initial_preset_generation: session.presets.generation(),
            session,
            source: PathBuf::new(),
            source_len: 0,
            workspace: true,
        }
    }
    pub(super) fn load_workspace() -> Result<Self, String> {
        Self::recover_import().map_err(|error| format!("Import recovery required: {error}"))?;
        let Some(saved) = workspace_catalog::load()? else {
            return Ok(Self::empty());
        };
        let mut editor = Self::empty();
        editor.session.catalog = saved.catalog;
        editor.session.selection = saved.selection;
        editor.session.export_presets = saved.export_presets;
        editor.session.last_export = saved.last_export;
        saved.presets.apply(&mut editor.session);
        editor.initial_presets = saved.presets;
        editor.initial_preset_generation = editor.session.presets.generation();
        editor.initial_export_presets = editor.session.export_presets.clone();
        editor.initial_last_export = editor.session.last_export.clone();
        editor
            .session
            .selection
            .ids
            .retain(|id| editor.session.catalog.photo(*id).is_some());
        if editor
            .session
            .selection
            .active
            .is_some_and(|id| editor.session.catalog.photo(id).is_none())
        {
            editor.session.selection.active = editor.session.selection.ids.first().copied();
        }
        editor.initial = editor.session.catalog.clone();
        editor.initial_selection = editor.session.selection.clone();
        Ok(editor)
    }
    pub(super) fn active_path(&self) -> Option<&Path> {
        let photo = self.session.catalog.photo(self.session.active()?)?;
        match &photo.source {
            lightcraft_engine::catalog::Source::File { path } => Some(Path::new(path)),
            _ => None,
        }
    }
    pub(super) fn photo_at_path(&self, path: &Path) -> Option<u64> {
        self.session
            .catalog
            .photos()
            .find_map(|photo| match &photo.source {
                lightcraft_engine::catalog::Source::File { path: source }
                    if !photo.deleted && Path::new(source) == path =>
                {
                    Some(photo.id.0)
                }
                _ => None,
            })
    }
    /// Call on a worker: metadata probing and decoding can block.
    pub fn open(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if !metadata.is_file() {
            return Err("Choose an image file.".into());
        }
        let source = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
        let mut session = Self::native_session();
        session.xmp.auto_write = false;
        session.media.set_budget(128 * 1024 * 1024);
        let report = session
            .execute(
                "library.import",
                &json!({
                    "paths": [path.to_string_lossy()], "mode": "add", "local": true
                }),
            )
            .map_err(|e| e.to_string())?;
        if session.active().is_none() {
            return Err(format!("The image could not be opened: {report}"));
        }
        if let Some(cache) = adjustments_path(&source) {
            if cache.exists() {
                let bytes = super::read_document(&cache)?;
                let saved: SavedAdjustments = serde_json::from_slice(&bytes)
                    .map_err(|e| format!("Saved image adjustments cannot be read: {e}"))?;
                if saved.version != 1
                    || saved.source != source
                    || saved.source_len != metadata.len()
                {
                    return Err(
                        "Saved adjustments do not match this image; existing files were preserved"
                            .into(),
                    );
                }
                session.catalog = saved.catalog;
                session.selection = saved.selection;
                saved.presets.apply(&mut session);
            }
        }
        let initial = session.catalog.clone();
        let initial_selection = session.selection.clone();
        let initial_presets = preset_store::PresetState::capture(&session);
        let initial_preset_generation = session.presets.generation();
        Ok(Self {
            session,
            initial,
            source,
            source_len: metadata.len(),
            initial_selection,
            initial_export_presets: Vec::new(),
            initial_last_export: None,
            initial_presets,
            initial_preset_generation,
            workspace: false,
        })
    }
    pub fn saved_snapshot(&self) -> SavedAdjustments {
        SavedAdjustments {
            version: 1,
            source: self.source.clone(),
            source_len: self.source_len,
            catalog: self.session.catalog.clone(),
            selection: self.session.selection.clone(),
            workspace: self.workspace,
            export_presets: self.session.export_presets.clone(),
            last_export: self.session.last_export.clone(),
            presets: preset_store::PresetState::capture(&self.session),
            preset_generation: self.session.presets.generation(),
        }
    }
    pub fn mark_saved(&mut self, snapshot: &SavedAdjustments) {
        self.initial = snapshot.catalog.clone();
        self.initial_selection = snapshot.selection.clone();
        self.initial_export_presets = snapshot.export_presets.clone();
        self.initial_last_export = snapshot.last_export.clone();
        self.initial_presets = snapshot.presets.clone();
        self.initial_preset_generation = if snapshot.preset_generation == 0
            && preset_store::PresetState::capture(&self.session) == snapshot.presets
        {
            self.session.presets.generation()
        } else {
            snapshot.preset_generation
        };
    }
    pub fn discard(&mut self) {
        self.session.catalog = self.initial.clone();
        self.session.selection = self.initial_selection.clone();
        self.session.export_presets = self.initial_export_presets.clone();
        self.session.last_export = self.initial_last_export.clone();
        self.initial_presets.apply(&mut self.session);
        self.initial_preset_generation = self.session.presets.generation();
        self.session.undo.clear();
        self.session.redo.clear();
    }
    pub fn dirty(&self) -> bool {
        let mut current = self.session.catalog.clone();
        current.revision = self.initial.revision;
        current != self.initial
            || self.session.export_presets != self.initial_export_presets
            || self.session.last_export != self.initial_last_export
            || self.session.presets.generation() != self.initial_preset_generation
    }
    pub fn source_path(&self) -> &Path {
        &self.source
    }
    pub(super) fn is_workspace(&self) -> bool {
        self.workspace
    }
    pub(super) fn can_persist_workspace() -> bool {
        workspace_catalog::path().is_ok_and(|path| path.is_some())
    }
    pub(super) fn prepare_import(
        catalog: Catalog,
        paths: Vec<PathBuf>,
    ) -> Result<ImportedImages, String> {
        Self::prepare_import_mode(catalog, paths, false)
    }
    pub(super) fn prepare_import_mode(
        catalog: Catalog,
        paths: Vec<PathBuf>,
        local: bool,
    ) -> Result<ImportedImages, String> {
        if paths.is_empty() {
            return Err("Choose photos to import.".into());
        }
        // The native picker/drop explicitly supplies these folders. Use the
        // original bounded walker; never enumerate neighbors of an opened file.
        let named: Vec<String> = paths
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let (expanded, truncated) = lightcraft_engine::import::expand_within(
            &named,
            None,
            lightcraft_engine::walk::Limits::default(),
        );
        if truncated {
            return Err(
                "The selected folders exceed the import scan limit. Choose a smaller folder."
                    .into(),
            );
        }
        let paths: Vec<PathBuf> = expanded.into_iter().map(PathBuf::from).collect();
        if paths.is_empty() {
            return Err("No supported photos were found in the selected folders.".into());
        }
        for path in &paths {
            let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
            if !metadata.is_file() {
                return Err("Choose image files.".into());
            }
        }
        let mut session = Self::native_session();
        session.xmp.auto_write = false;
        session.media.set_budget(128 * 1024 * 1024);
        session.catalog = catalog;
        let report = session
            .execute(
                "library.import",
                &json!({"paths":paths, "mode":"add", "local":local}),
            )
            .map_err(|e| e.to_string())?;
        if session.active().is_none()
            && let Some(id) = report["duplicates"]
                .as_array()
                .and_then(|items| items.first())
                .and_then(|item| item["existing"].as_u64())
        {
            session
                .execute("library.select", &json!({"ids":[id],"active":id}))
                .map_err(|e| e.to_string())?;
        }
        let selected = session
            .active()
            .and_then(|id| session.catalog.photo(id))
            .ok_or_else(|| format!("No photos were imported: {report}"))?;
        let anchor = match &selected.source {
            lightcraft_engine::catalog::Source::File { path } => {
                let path = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
                let length = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
                Some((path, length))
            }
            _ => None,
        };
        Ok(ImportedImages {
            catalog: session.catalog,
            selection: session.selection,
            undo: session.undo,
            anchor,
        })
    }
    pub(super) fn apply_import(&mut self, imported: ImportedImages) {
        self.session.catalog = imported.catalog;
        self.session.selection = imported.selection;
        if !imported.undo.is_empty() {
            self.session.redo.clear();
        }
        self.session.undo.extend(imported.undo);
        if self.source.as_os_str().is_empty() {
            if let Some((path, len)) = imported.anchor {
                self.source = path;
                self.source_len = len;
            }
        }
    }
    pub fn command(&mut self, id: &str, params: Value) -> Result<Value, String> {
        let result = self.session.execute(id, &params).map_err(|e| e.to_string());
        if result.is_ok()
            && matches!(
                id,
                "profile.favorite"
                    | "profile.import"
                    | "profile.deleteImported"
                    | "develop.profile"
            )
        {
            // Profile preferences share the private preset persistence epoch; actual photo
            // changes still use the original catalog revision and undo mechanism.
            let _ = self.session.presets.iter_mut();
        }
        result
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.session
            .undo_step()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.session
            .redo_step()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    /// Bounded preview, returned in straight RGBA for GPUI's upload conversion.
    /// Rendering and exports must run on the session's worker, never in Render.
    pub fn preview(&mut self, edge: usize) -> Result<image::RgbaImage, String> {
        let id = self.session.active().ok_or("No selected image")?;
        let edge = edge.clamp(1, 2400);
        let rendered = self.session.render_now(id, edge, edge)?;
        let pixels = rendered.image;
        let width = u32::try_from(pixels.width).map_err(|_| "Image width overflow")?;
        let height = u32::try_from(pixels.height).map_err(|_| "Image height overflow")?;
        image::RgbaImage::from_raw(width, height, pixels.data.into_iter().flatten().collect())
            .ok_or_else(|| "Image renderer returned inconsistent dimensions".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_presets_are_dirty_persisted_and_restored_without_catalog_edits() {
        let mut editor = ImagesEditor::empty();
        let baseline = editor.saved_snapshot();
        editor
            .command(
                "export.savePreset",
                json!({"name":"Portable PNG","params":{"format":"png","ppi":180}}),
            )
            .unwrap();
        assert!(editor.dirty());
        editor.session.last_export = Some(json!({"format":"png","dir":"/synthetic/export"}));
        let snapshot = editor.saved_snapshot();
        let encoded = serde_json::to_vec(&snapshot).unwrap();
        let restored: SavedAdjustments = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(restored.export_presets[0].name, "Portable PNG");
        assert_eq!(restored.last_export.as_ref().unwrap()["format"], "png");
        editor.mark_saved(&snapshot);
        assert!(!editor.dirty());
        editor
            .command("export.deletePreset", json!({"name":"Portable PNG"}))
            .unwrap();
        assert!(editor.dirty());
        editor.discard();
        assert_eq!(editor.session.export_presets.len(), 1);
        editor.mark_saved(&baseline);
        editor.discard();
        assert!(editor.session.export_presets.is_empty());
        assert!(editor.session.last_export.is_none());
        let mut legacy = serde_json::to_value(&snapshot).unwrap();
        legacy.as_object_mut().unwrap().remove("export_presets");
        legacy.as_object_mut().unwrap().remove("last_export");
        let old: SavedAdjustments = serde_json::from_value(legacy).unwrap();
        assert!(old.export_presets.is_empty());
    }
    #[test]
    fn shared_library_keeps_edits_undo_and_selection_across_open_and_failed_import() {
        let folder =
            std::env::temp_dir().join(format!("gpui-images-shared-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let first = folder.join("first.png");
        let second = folder.join("second.png");
        image::RgbaImage::from_pixel(16, 12, image::Rgba([48, 96, 144, 255]))
            .save(&first)
            .unwrap();
        image::RgbaImage::from_pixel(16, 12, image::Rgba([144, 96, 48, 255]))
            .save(&second)
            .unwrap();
        let sources = [
            std::fs::read(&first).unwrap(),
            std::fs::read(&second).unwrap(),
        ];
        let mut editor = ImagesEditor::empty();
        let import = ImagesEditor::prepare_import_mode(
            editor.session.catalog.clone(),
            vec![first.clone()],
            true,
        )
        .unwrap();
        editor.apply_import(import);
        let first_id = editor.session.active().unwrap();
        let original_develop = editor.session.develop_of(first_id).unwrap();
        editor
            .command(
                "develop.set",
                json!({"control":"light.exposure","value":0.7}),
            )
            .unwrap();
        let edited_develop = editor.session.develop_of(first_id).unwrap();
        let undo_count = editor.session.undo.len();
        let import = ImagesEditor::prepare_import_mode(
            editor.session.catalog.clone(),
            vec![second.clone()],
            true,
        )
        .unwrap();
        editor.apply_import(import);
        let second_id = editor.session.active().unwrap();
        assert_ne!(first_id, second_id);
        assert_eq!(editor.session.catalog.photos().count(), 2);
        assert_eq!(editor.session.develop_of(first_id).unwrap(), edited_develop);
        assert!(editor.session.undo.len() > undo_count);
        let before_failure = editor.session.catalog.clone();
        assert!(
            ImagesEditor::prepare_import_mode(
                before_failure.clone(),
                vec![folder.join("missing.png")],
                true
            )
            .is_err()
        );
        assert_eq!(editor.session.catalog, before_failure);
        assert_eq!(editor.session.active(), Some(second_id));
        editor
            .command(
                "library.select",
                json!({"ids":[first_id.0],"active":first_id.0}),
            )
            .unwrap();
        editor.undo().unwrap(); // Original engine history first undoes the second import.
        assert_eq!(editor.session.develop_of(first_id).unwrap(), edited_develop);
        editor.undo().unwrap();
        assert_eq!(
            editor.session.develop_of(first_id).unwrap(),
            original_develop
        );
        let redo_count = editor.session.redo.len();
        let duplicate = ImagesEditor::prepare_import_mode(
            editor.session.catalog.clone(),
            vec![first.clone()],
            true,
        )
        .unwrap();
        editor.apply_import(duplicate);
        assert_eq!(editor.session.active(), Some(first_id));
        assert_eq!(
            editor.session.redo.len(),
            redo_count,
            "Opening an existing photo must preserve redo"
        );
        editor.redo().unwrap();
        assert_eq!(editor.session.develop_of(first_id).unwrap(), edited_develop);
        assert_eq!(std::fs::read(first).unwrap(), sources[0]);
        assert_eq!(std::fs::read(second).unwrap(), sources[1]);
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn original_engine_import_accepts_a_camera_sized_photo_above_32_megapixels() {
        let path = std::env::temp_dir().join(format!(
            "gpui-image-high-resolution-{}.png",
            std::process::id()
        ));
        // A small compressed fixture with real 48 MP dimensions; importing probes it,
        // while subsequent preview/render work keeps the engine's own limits and proxies.
        image::GrayImage::from_pixel(8000, 6000, image::Luma([96]))
            .save(&path)
            .unwrap();
        let source = std::fs::read(&path).unwrap();
        let editor = ImagesEditor::open(&path).unwrap();
        let id = editor.session.active().unwrap();
        let photo = editor.session.catalog.photo(id).unwrap();
        assert_eq!((photo.width, photo.height), (8000, 6000));
        let mut library = ImagesEditor::empty();
        let imported = ImagesEditor::prepare_import_mode(
            library.session.catalog.clone(),
            vec![path.clone()],
            false,
        )
        .unwrap();
        library.apply_import(imported);
        assert_eq!(library.session.catalog.photos().count(), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn image_worker_renders_a_photo_without_using_the_platform_dispatch_stack() {
        let path =
            std::env::temp_dir().join(format!("gpui-image-worker-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(640, 480, image::Rgba([48, 96, 144, 255]))
            .save(&path)
            .unwrap();
        let source = path.clone();
        let (send, receive) = std::sync::mpsc::channel();
        let _work = ImagesEditor::work(move || {
            let result = (|| {
                let mut editor = ImagesEditor::open(&source)?;
                let image = editor.preview(640)?;
                Ok::<_, String>((
                    std::thread::current().name().unwrap_or_default().to_owned(),
                    image.dimensions(),
                    image.get_pixel(image.width() / 2, image.height() / 2).0,
                ))
            })();
            let _ = send.send(result);
            Ok(())
        });
        let (thread, dimensions, color) = receive
            .recv_timeout(std::time::Duration::from_secs(60))
            .unwrap()
            .unwrap();
        assert!(thread.starts_with("Polymath image worker "));
        assert_eq!(dimensions, (640, 480));
        assert!(color[2] > color[0] + 20, "{color:?}");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn native_image_session_decodes_preview_and_export_and_preserves_source() {
        let path =
            std::env::temp_dir().join(format!("gpui-image-pixels-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(16, 12, image::Rgba([48, 96, 144, 255]))
            .save(&path)
            .unwrap();
        let original = std::fs::read(&path).unwrap();
        let mut editor = ImagesEditor::open(&path).unwrap();
        let preview = editor.preview(64).unwrap();
        assert!(preview.width() > 0 && preview.width() <= 64);
        let color = preview
            .get_pixel(preview.width() / 2, preview.height() / 2)
            .0;
        assert!(
            color[2] > color[0] + 20,
            "Decoded preview must retain the blue fixture: {color:?}"
        );
        editor
            .command("develop.treatment", json!({"bw":true}))
            .unwrap();
        let mut worker = ImagesEditor::native_session();
        worker.catalog = editor.session.catalog.clone();
        worker.selection = editor.session.selection.clone();
        let id = worker.active().unwrap();
        let exported = worker
            .render_export(
                id,
                16,
                12,
                lightcraft_engine::pipeline::OutputSpace::Srgb,
                lightcraft_engine::pipeline::OutputDepth::U8,
            )
            .unwrap()
            .image;
        assert_eq!((exported.width, exported.height), (16, 12));
        for pixel in &exported.data {
            assert!(
                pixel[0].abs_diff(pixel[1]) <= 2 && pixel[1].abs_diff(pixel[2]) <= 2,
                "Monochrome export: {pixel:?}"
            );
        }
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn image_adjustment_undo_preserves_original_bytes() {
        let path =
            std::env::temp_dir().join(format!("gpui-image-editor-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(12, 8, image::Rgba([96, 120, 150, 255]))
            .save(&path)
            .unwrap();
        let original = std::fs::read(&path).unwrap();
        let mut editor = ImagesEditor::open(&path).unwrap();
        assert!(!editor.dirty());
        editor
            .command(
                "develop.adjust",
                json!({"control":"light.exposure","delta":0.5}),
            )
            .unwrap();
        assert!(editor.dirty());
        editor.undo().unwrap();
        assert!(!editor.dirty());
        editor.redo().unwrap();
        assert!(editor.dirty());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn imported_photo_slider_drag_is_one_undo_and_keeps_source_bytes() {
        let path = std::env::temp_dir().join(format!(
            "gpui-image-import-interaction-{}.png",
            std::process::id()
        ));
        image::RgbaImage::from_pixel(16, 12, image::Rgba([48, 96, 144, 255]))
            .save(&path)
            .unwrap();
        let original = std::fs::read(&path).unwrap();
        let mut editor = ImagesEditor::empty();
        let imported =
            ImagesEditor::prepare_import(editor.session.catalog.clone(), vec![path.clone()])
                .unwrap();
        editor.apply_import(imported);
        let active = editor.session.active().unwrap();
        let before = editor.session.develop_of(active).unwrap();
        let undo_count = editor.session.undo.len();
        editor
            .command("develop.beginInteraction", json!({"label":"Exposure"}))
            .unwrap();
        for value in [0.3, 0.7, 1.1] {
            editor
                .command(
                    "develop.set",
                    json!({"control":"light.exposure","value":value}),
                )
                .unwrap();
        }
        editor.command("develop.endInteraction", json!({})).unwrap();
        assert_eq!(editor.session.undo.len(), undo_count + 1);
        editor.undo().unwrap();
        assert_eq!(editor.session.develop_of(active).unwrap(), before);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_file(path).unwrap();
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedAdjustments {
    version: u32,
    source: PathBuf,
    source_len: u64,
    catalog: Catalog,
    selection: lightcraft_engine::Selection,
    #[serde(default)]
    workspace: bool,
    #[serde(default)]
    export_presets: Vec<lightcraft_engine::export::ExportPreset>,
    #[serde(default)]
    last_export: Option<Value>,
    #[serde(default)]
    presets: preset_store::PresetState,
    #[serde(skip)]
    preset_generation: u64,
}
fn adjustments_path(source: &Path) -> Option<PathBuf> {
    if cfg!(test) || std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
        return None;
    }
    let mut hash = 14695981039346656037_u64;
    for byte in source.as_os_str().as_encoded_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(1099511628211);
    }
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join("Library/Application Support/Polymath/gpui-image-edits")
            .join(format!("{hash:016x}.json"))
    })
}
impl SavedAdjustments {
    pub fn save(&self) -> Result<(), String> {
        self.save_cancellable(&std::sync::atomic::AtomicBool::new(false))
    }
    pub(super) fn save_cancellable(
        &self,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<(), String> {
        write::check(cancel)?;
        if self.workspace {
            let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
            return workspace_catalog::save_bytes(&bytes, cancel);
        }
        let path = adjustments_path(&self.source)
            .ok_or("Image adjustment persistence is disabled for this session")?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() > 32 * 1024 * 1024 {
            return Err("Image adjustment data exceeds 32 MiB".into());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let temp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        write::copy(&temp, &bytes, cancel)?;
        if let Err(error) = write::check(cancel) {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        if let Err(error) = std::fs::rename(&temp, &path) {
            let _ = std::fs::remove_file(temp);
            return Err(error.to_string());
        }
        Ok(())
    }
}

#[path = "images_import_adapter.rs"]
mod import_adapter;
#[path = "images_import_transaction.rs"]
mod import_transaction;

#[path = "images_preset_adapter.rs"]
mod preset_adapter;
