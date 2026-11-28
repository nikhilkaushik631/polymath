//! Original user presets and built-in favorites in the separate GPUI library snapshot.
use lightcraft_engine::{Session, develop::Preset};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub(in crate::editors) struct PresetState {
    #[serde(default)]
    user: Vec<Preset>,
    #[serde(default)]
    favorites: Vec<String>,
    #[serde(default)]
    profiles: Vec<lightcraft_engine::cmd::lut_profiles::LutProfile>,
    #[serde(default)]
    profile_favorites: Vec<String>,
    #[serde(default)]
    profile_recent: Vec<String>,
}
impl PresetState {
    pub fn capture(session: &Session) -> Self {
        Self {
            user: session
                .presets
                .iter()
                .filter(|preset| !preset.builtin)
                .cloned()
                .collect(),
            favorites: session
                .presets
                .iter()
                .filter(|preset| preset.builtin && preset.favorite)
                .map(|preset| preset.id.clone())
                .collect(),
            profiles: session.lut_profiles.clone(),
            profile_favorites: session.profile_favorites.clone(),
            profile_recent: session.profile_recent.clone(),
        }
    }
    pub fn apply(&self, session: &mut Session) {
        session.presets.retain(|preset| preset.builtin);
        for preset in &mut session.presets {
            preset.favorite = self.favorites.contains(&preset.id);
        }
        let mut ids: HashSet<String> = session
            .presets
            .iter()
            .map(|preset| preset.id.clone())
            .collect();
        session.lut_profiles = self.profiles.clone();
        session.profile_favorites = self.profile_favorites.clone();
        session.profile_recent = self.profile_recent.clone();
        lightcraft_engine::cmd::lut_profiles::register_all(session);
        for preset in &self.user {
            if !preset.builtin && ids.insert(preset.id.clone()) {
                session.presets.push(preset.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ImagesEditor, SavedAdjustments, workspace_catalog};
    use lightcraft_engine::catalog::{Op, Photo, PhotoId, Source};
    use serde_json::json;
    use std::sync::atomic::AtomicBool;

    fn editor() -> ImagesEditor {
        let mut editor = ImagesEditor::empty();
        let photo = Photo::new(
            PhotoId(1),
            Source::File {
                path: "/synthetic/presets/photo.png".into(),
            },
            "photo.png",
            "png",
            16,
            12,
            "2026-11-12T10:00:00Z",
        );
        editor
            .session
            .catalog
            .apply(Op::AddPhoto {
                photo: Box::new(photo),
            })
            .unwrap();
        editor
            .command("library.select", json!({"ids":[1],"active":1}))
            .unwrap();
        let saved = editor.saved_snapshot();
        editor.mark_saved(&saved);
        editor
    }
    #[test]
    fn private_preset_snapshot_keeps_groups_favorites_dirty_and_discard_semantics() {
        let mut editor = editor();
        assert!(!editor.dirty());
        let revision = editor.session.catalog.revision;
        let id = editor
            .command(
                "preset.create",
                json!({"name":"Synthetic preset","group":"Synthetic group","groups":["light"]}),
            )
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let builtin = editor
            .session
            .presets
            .iter()
            .find(|preset| preset.builtin)
            .unwrap()
            .id
            .clone();
        editor
            .command("preset.favorite", json!({"id":builtin}))
            .unwrap();
        assert_eq!(editor.session.catalog.revision, revision);
        assert!(
            editor.dirty(),
            "preset-only edits must be tracked without a photo revision"
        );
        let snapshot = editor.saved_snapshot();
        let root =
            std::env::temp_dir().join(format!("gpui-private-presets-{}", std::process::id()));
        let file = root.join("library.json");
        workspace_catalog::save_to(
            &file,
            &serde_json::to_vec(&snapshot).unwrap(),
            &AtomicBool::new(false),
        )
        .unwrap();
        let saved: SavedAdjustments =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let mut restored = ImagesEditor::empty();
        restored.session.catalog = saved.catalog.clone();
        restored.session.selection = saved.selection.clone();
        saved.presets.apply(&mut restored.session);
        restored.mark_saved(&saved);
        assert!(!restored.dirty());
        assert!(
            restored
                .session
                .presets
                .iter()
                .any(|preset| preset.id == id && preset.group == "Synthetic group")
        );
        assert!(
            restored
                .session
                .presets
                .iter()
                .any(|preset| preset.id == builtin && preset.favorite)
        );
        restored
            .command("preset.rename", json!({"id":id,"name":"Uncommitted"}))
            .unwrap();
        assert!(restored.dirty());
        restored.discard();
        assert!(!restored.dirty());
        assert!(
            restored
                .session
                .presets
                .iter()
                .any(|preset| preset.id == id && preset.name == "Synthetic preset")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn older_snapshots_and_late_preset_write_completion_keep_pending_changes() {
        let mut editor = editor();
        let id = editor
            .command("preset.create", json!({"name":"First"}))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let in_flight = editor.saved_snapshot();
        editor
            .command("preset.rename", json!({"id":id,"name":"Later"}))
            .unwrap();
        editor.mark_saved(&in_flight);
        assert!(editor.dirty());
        let current = editor.saved_snapshot();
        editor.mark_saved(&current);
        assert!(!editor.dirty());
        let mut legacy = serde_json::to_value(&current).unwrap();
        legacy.as_object_mut().unwrap().remove("presets");
        let legacy: SavedAdjustments = serde_json::from_value(legacy).unwrap();
        let mut session = ImagesEditor::native_session();
        legacy.presets.apply(&mut session);
        assert!(session.presets.iter().all(|preset| preset.builtin));
    }
}
