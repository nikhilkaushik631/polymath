//! Durable private import handoff. Move uses the original engine's journal-before-unlink
//! contract; the separate GPUI snapshot is replaced only after that journal is complete.
//! This module is prepared but not mounted until its recovery and UI lifecycle are integrated.
use super::{ImagesEditor, SavedAdjustments};
use lightcraft_engine::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

const DIRECTORY: &str = "pending-import";
const FORMAT: &str = "Polymath GPUI import transaction v1";
#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    phase: Phase,
    baseline: SavedAdjustments,
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Starting,
    Importing,
    Committed,
}

/// A journal-backed result. Dropping it before handoff leaves recovery evidence in place.
pub(super) struct StagedImport {
    pub session: Session,
    pub response: Value,
    folder: PathBuf,
    manifest: Manifest,
}
fn read_manifest(folder: &Path) -> Result<Manifest, String> {
    let file = std::fs::File::open(folder.join("transaction.json")).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("The pending import manifest is too large".into());
    }
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if manifest.format != FORMAT {
        return Err("Unknown pending Images import; its files were preserved".into());
    }
    Ok(manifest)
}
fn write_manifest(folder: &Path, manifest: &Manifest) -> Result<(), String> {
    let path = folder.join("transaction.json");
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let temporary = folder.join(format!(
        "transaction.{}.{}.next",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let bytes = serde_json::to_vec(manifest).map_err(|e| e.to_string())?;
    super::write::copy(&temporary, &bytes, &AtomicBool::new(false))?;
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}
/// Resolve the existing ancestor before comparing paths, including destinations reached
/// through a symlink. Transaction cleanup must never contain an imported original.
fn checked_destination(destination: &Path, pending: &Path) -> Result<(), String> {
    if !destination.is_absolute()
        || destination
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return Err(
            "Choose an absolute import destination without parent-directory components".into(),
        );
    }
    let mut ancestor = destination;
    let mut missing = Vec::new();
    while !ancestor.try_exists().map_err(|error| error.to_string())? {
        missing.push(ancestor.file_name().ok_or("Invalid import destination")?);
        ancestor = ancestor.parent().ok_or("Invalid import destination")?;
    }
    let mut resolved = std::fs::canonicalize(ancestor).map_err(|error| error.to_string())?;
    for name in missing.iter().rev() {
        resolved.push(name);
    }
    let pending = std::fs::canonicalize(pending).map_err(|error| error.to_string())?;
    if resolved.starts_with(pending) {
        return Err("Choose an import destination outside the pending transaction folder".into());
    }
    Ok(())
}
fn snapshot(session: &Session, baseline: &SavedAdjustments) -> SavedAdjustments {
    let mut saved = baseline.clone();
    saved.workspace = true;
    saved.catalog = session.catalog.clone();
    saved.selection = session.selection.clone();
    saved.export_presets = session.export_presets.clone();
    saved.last_export = session.last_export.clone();
    saved.presets = super::preset_store::PresetState::capture(session);
    // Keep the source UI generation for an in-memory handoff. Recovered snapshots use zero
    // and compare their persisted state once when adopted by the host.
    saved
}
/// All writes are under the explicitly selected GPUI catalog root. No legacy library opens.
/// The baseline includes unsaved edits from immediately before the import.
pub(super) fn stage(
    root: &Path,
    baseline: SavedAdjustments,
    params: &Value,
    cancel: &AtomicBool,
) -> Result<StagedImport, String> {
    stage_configured(root, baseline, params, cancel, None)
}
pub(super) fn stage_configured(
    root: &Path,
    baseline: SavedAdjustments,
    params: &Value,
    cancel: &AtomicBool,
    configuration: Option<super::import_adapter::ImportConfiguration>,
) -> Result<StagedImport, String> {
    super::write::check(cancel)?;
    if !root.is_absolute() {
        return Err("The GPUI Images import folder must be absolute".into());
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let folder = root.join(DIRECTORY);
    std::fs::create_dir(&folder).map_err(|e| {
        format!("The pending Images import must be recovered before another import: {e}")
    })?;
    let mut manifest = Manifest {
        format: FORMAT.into(),
        phase: Phase::Starting,
        baseline,
    };
    write_manifest(&folder, &manifest)?;
    let mut session = ImagesEditor::native_session();
    session
        .open_library(folder.join("journal"), false)
        .map_err(|e| e.to_string())?;
    session.catalog = manifest.baseline.catalog.clone();
    session.selection = manifest.baseline.selection.clone();
    session.export_presets = manifest.baseline.export_presets.clone();
    session.last_export = manifest.baseline.last_export.clone();
    manifest.baseline.presets.apply(&mut session);
    if let Some(configuration) = configuration {
        session.presets = configuration.presets;
        session.metadata_presets = configuration.metadata;
    }
    session.forget_local_days = 0;
    session.xmp.auto_write = false;
    session.save_prefs().map_err(|e| e.to_string())?;
    session.compact_library().map_err(|e| e.to_string())?;
    session.save_view();
    manifest.phase = Phase::Importing;
    write_manifest(&folder, &manifest)?;
    super::write::check(cancel)?;
    // The original engine verifies copies, durably appends catalog records, and only
    // then removes explicitly selected Move sources. Its structured report retains partial failures.
    let mut params = params.clone();
    if matches!(params["mode"].as_str(), Some("copy" | "move"))
        && params.get("destination").is_none()
    {
        params["destination"] = serde_json::json!(root.join("Originals"));
    }
    if let Some(destination) = params["destination"].as_str() {
        checked_destination(Path::new(destination), &folder)?;
    }
    let request = lightcraft_engine::cmd::library::import_params(&session, &params)
        .map_err(|e| e.to_string())?;
    let mut job = lightcraft_engine::import::ImportJob::new(&mut session, request.opts)
        .map_err(|e| e.to_string())?;
    let prepared = job.prepare(&request.paths, cancel);
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        prepared.rollback();
        return Err("Import cancelled; original files were kept".into());
    }
    let now = job.now().to_owned();
    let undo_start = session.undo.len();
    let response = session
        .execute_fn("library.import", |session| {
            let report =
                lightcraft_engine::import::commit_prepared(session, &job.opts, &now, prepared)?;
            let response = lightcraft_engine::cmd::library::import_batch_done(
                session,
                report,
                request.album,
                request.album_name.as_deref(),
            )?;
            session.merge_undo(
                session.undo.len().saturating_sub(undo_start),
                "Import Photos",
            );
            if let Some(id) = ["imported", "restored"].iter().find_map(|key| {
                response[*key]
                    .as_array()
                    .and_then(|ids| ids.first())
                    .and_then(Value::as_u64)
            }) {
                session.selection =
                    lightcraft_engine::Selection::single(lightcraft_engine::catalog::PhotoId(id));
            }
            Ok(response)
        })
        .map_err(|e| e.to_string())?;
    session.close_library().map_err(|e| e.to_string())?;
    session.library = None;
    Ok(StagedImport {
        session,
        response,
        folder,
        manifest,
    })
}
impl StagedImport {
    /// Do not return control to editable UI until both the workspace and commit marker land.
    /// If this fails, the UI must keep its recovery-required state and expose Retry Recovery.
    pub(super) fn handoff(&mut self, catalog_path: &Path) -> Result<SavedAdjustments, String> {
        let saved = snapshot(&self.session, &self.manifest.baseline);
        let bytes = serde_json::to_vec(&saved).map_err(|e| e.to_string())?;
        super::workspace_catalog::save_to(catalog_path, &bytes, &AtomicBool::new(false))?;
        self.manifest.phase = Phase::Committed;
        write_manifest(&self.folder, &self.manifest)?;
        // A failed cleanup is harmless: the committed marker prevents stale recovery.
        let _ = std::fs::remove_dir_all(&self.folder);
        Ok(saved)
    }
}
/// Runs before ordinary workspace loading and before any new import. Invalid or damaged
/// recovery material is retained and reported; it never overwrites the last saved catalog.
pub(super) fn recover(
    root: &Path,
    catalog_path: &Path,
) -> Result<Option<SavedAdjustments>, String> {
    let folder = root.join(DIRECTORY);
    if !folder.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    // A process can stop after reserving the transaction directory but before its
    // first manifest is published. No source operation has started at that point.
    // Remove only an actually empty reservation; unknown recovery material stays intact.
    if !folder
        .join("transaction.json")
        .try_exists()
        .map_err(|error| error.to_string())?
        && std::fs::read_dir(&folder)
            .map_err(|error| error.to_string())?
            .next()
            .is_none()
    {
        std::fs::remove_dir(&folder).map_err(|error| error.to_string())?;
        return Ok(None);
    }
    let mut manifest = read_manifest(&folder)?;
    if manifest.phase == Phase::Committed {
        let _ = std::fs::remove_dir_all(folder);
        return Ok(None);
    }
    let saved = if manifest.phase == Phase::Starting {
        // The Importing marker is synced before any source operation starts.
        manifest.baseline.clone()
    } else {
        let mut session = ImagesEditor::native_session();
        let report = session
            .open_library(folder.join("journal"), false)
            .map_err(|e| e.to_string())?;
        if report.created
            || report.failed > 0
            || report.damaged.is_some()
            || report.torn_bytes > 0
            || report.torn_fragments > 0
        {
            return Err(
                "The pending Images import journal is incomplete; its files were preserved".into(),
            );
        }
        let saved = snapshot(&session, &manifest.baseline);
        session.close_library().map_err(|e| e.to_string())?;
        session.library = None;
        saved
    };
    super::workspace_catalog::save_to(
        catalog_path,
        &serde_json::to_vec(&saved).map_err(|e| e.to_string())?,
        &AtomicBool::new(false),
    )?;
    manifest.phase = Phase::Committed;
    write_manifest(&folder, &manifest)?;
    let _ = std::fs::remove_dir_all(folder);
    Ok(Some(saved))
}

#[cfg(test)]
mod tests {
    use super::{ImagesEditor, checked_destination, recover, stage};
    use serde_json::json;
    use std::sync::atomic::AtomicBool;
    #[test]
    fn interruption_before_first_manifest_does_not_block_or_overwrite_the_saved_library() {
        let root = std::env::temp_dir().join(format!(
            "gpui-import-empty-reservation-{}",
            std::process::id()
        ));
        let pending = root.join("pending-import");
        std::fs::create_dir_all(&pending).unwrap();
        let catalog = root.join("library.json");
        std::fs::write(&catalog, b"last saved library").unwrap();
        assert!(recover(&root, &catalog).unwrap().is_none());
        assert!(!pending.exists());
        assert_eq!(std::fs::read(&catalog).unwrap(), b"last saved library");
        std::fs::create_dir_all(&pending).unwrap();
        std::fs::write(pending.join("unrecognized"), b"preserve").unwrap();
        assert!(recover(&root, &catalog).is_err());
        assert_eq!(
            std::fs::read(pending.join("unrecognized")).unwrap(),
            b"preserve"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn import_destination_cannot_resolve_inside_the_temporary_journal() {
        let root =
            std::env::temp_dir().join(format!("gpui-import-destination-{}", std::process::id()));
        let pending = root.join("pending-import");
        std::fs::create_dir_all(&pending).unwrap();
        let alias = root.join("alias");
        std::os::unix::fs::symlink(&pending, &alias).unwrap();
        assert!(checked_destination(&alias.join("new/photos"), &pending).is_err());
        assert!(checked_destination(&root.join("Originals"), &pending).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn damaged_import_recovery_preserves_the_last_saved_catalog_and_pending_evidence() {
        let root = std::env::temp_dir().join(format!("gpui-import-damaged-{}", std::process::id()));
        let pending = root.join("pending-import");
        std::fs::create_dir_all(&pending).unwrap();
        let catalog = root.join("library.json");
        std::fs::write(&catalog, b"last saved catalog").unwrap();
        std::fs::write(pending.join("transaction.json"), b"{incomplete").unwrap();
        assert!(recover(&root, &catalog).is_err());
        assert_eq!(std::fs::read(&catalog).unwrap(), b"last saved catalog");
        assert_eq!(
            std::fs::read(pending.join("transaction.json")).unwrap(),
            b"{incomplete"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn move_records_survive_interruption_before_gpui_snapshot_handoff() {
        let root =
            std::env::temp_dir().join(format!("gpui-import-recovery-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("selected.png");
        image::RgbaImage::from_pixel(16, 12, image::Rgba([48, 96, 144, 255]))
            .save(&source)
            .unwrap();
        let original = std::fs::read(&source).unwrap();
        let private = root.join("private");
        let staged = stage(
            &private,
            ImagesEditor::empty().saved_snapshot(),
            &json!({"paths":[source],"mode":"move","organize":"flat"}),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!source.exists());
        let target = private.join("Originals/selected.png");
        assert_eq!(std::fs::read(&target).unwrap(), original);
        assert!(!private.join("library.json").exists());
        drop(staged); // The process could stop here; only the engine journal is durable.
        let saved = recover(&private, &private.join("library.json"))
            .unwrap()
            .unwrap();
        assert_eq!(saved.catalog.photos().count(), 1);
        let photo = saved
            .catalog
            .photo(saved.selection.active.unwrap())
            .unwrap();
        assert!(
            matches!(&photo.source,lightcraft_engine::catalog::Source::File{path} if std::fs::canonicalize(path).unwrap()==std::fs::canonicalize(&target).unwrap())
        );
        assert_eq!(std::fs::read(&target).unwrap(), original);
        assert!(private.join("library.json").exists());
        assert!(
            recover(&private, &private.join("library.json"))
                .unwrap()
                .is_none()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
