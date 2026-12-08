use crate::{Polymath, Workspace};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Preferences {
    dark: bool,
    reduce_motion: Option<bool>,
    recent: Vec<String>,
    #[serde(deserialize_with = "crate::local_folders::deserialize")]
    folders: Vec<String>,
    reader: String,
    reading_memory: crate::reader_memory::ReaderMemory,
    writer: wordcraft_ui_egui::prefs::Prefs,
    sheets: gridcraft_ui_egui::UiState,
    slides: deckcraft_ui_egui::UiState,
    images: Option<lightcraft_ui_egui::state::UiState>,
    voice_language: String,
    global_dictation: bool,
    #[serde(default = "dictation_shortcut_default")]
    dictation_shortcut: String,
    #[serde(default = "clipboard_enabled_default")]
    clipboard_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    windows_global_dictation_opt_in: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    windows_actions_version: Option<u8>,
    #[serde(default = "clipboard_shortcut_default")]
    clipboard_shortcut: String,
    #[serde(default = "read_aloud_shortcut_default")]
    read_aloud_shortcut: String,
    #[serde(default = "reader_shortcut_default")]
    reader_shortcut: String,
    narration_voice: String,
    #[serde(default = "narration_rate_default")]
    narration_rate: u32,
    open_tabs: OpenTabs,
    utilities: crate::utilities::Preferences,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct OpenTabs {
    pub(crate) workspace: Workspace,
    pub(crate) reader: Vec<String>,
    pub(crate) reader_active: Option<String>,
    pub(crate) writer: Vec<String>,
    pub(crate) writer_active: Option<String>,
    pub(crate) sheets: Vec<String>,
    pub(crate) sheets_active: Option<String>,
    pub(crate) slides: Vec<String>,
    pub(crate) slides_active: Option<String>,
    pub(crate) images: Vec<u64>,
    pub(crate) images_active: Option<u64>,
}

fn clipboard_enabled_default() -> bool {
    !cfg!(target_os = "windows")
}

fn global_dictation_opt_in(legacy: bool, windows: Option<bool>) -> bool {
    if cfg!(target_os = "windows") {
        windows.unwrap_or(false)
    } else {
        legacy
    }
}

fn restored_read_aloud_shortcut(shortcut: &str, windows_actions_version: Option<u8>) -> String {
    if shortcut.is_empty()
        || (cfg!(target_os = "windows")
            && windows_actions_version.is_none()
            && shortcut == "ctrl+option+r")
    {
        read_aloud_shortcut_default()
    } else {
        shortcut.to_owned()
    }
}

#[cfg(all(test, target_os = "windows"))]
mod windows_opt_in_tests {
    use super::{global_dictation_opt_in, restored_read_aloud_shortcut};

    #[test]
    fn legacy_flags_cannot_enable_windows_microphone_capture() {
        assert!(!global_dictation_opt_in(true, None));
        assert!(!global_dictation_opt_in(false, None));
        assert!(global_dictation_opt_in(false, Some(true)));
        assert!(!global_dictation_opt_in(true, Some(false)));
    }

    #[test]
    fn old_read_aloud_default_migrates_once_without_replacing_custom_keys() {
        assert_eq!(
            restored_read_aloud_shortcut("ctrl+option+r", None),
            "ctrl+option+shift+r"
        );
        assert_eq!(
            restored_read_aloud_shortcut("ctrl+option+s", None),
            "ctrl+option+s"
        );
        assert_eq!(
            restored_read_aloud_shortcut("ctrl+option+r", Some(1)),
            "ctrl+option+r"
        );
        assert_eq!(
            restored_read_aloud_shortcut("", None),
            "ctrl+option+shift+r"
        );
    }
}

fn clipboard_shortcut_default() -> String {
    if cfg!(target_os = "windows") {
        "ctrl+option+shift+v".into()
    } else {
        "cmd+w".into()
    }
}
fn read_aloud_shortcut_default() -> String {
    crate::clipboard_history::ClipboardHistory::default_read_aloud_shortcut().into()
}
fn reader_shortcut_default() -> String {
    "ctrl+r".into()
}
fn dictation_shortcut_default() -> String {
    crate::global_dictation::default_shortcut().into()
}
fn narration_rate_default() -> u32 {
    190
}
fn path() -> Option<PathBuf> {
    if cfg!(test) || std::env::var_os("POLYMATH_NO_PREFS").is_some() {
        return None;
    }
    if let Some(path) = std::env::var_os("POLYMATH_PREFS_PATH") {
        return Some(PathBuf::from(path));
    }
    crate::platform_paths::data_dir().map(|p| p.join("preferences.json"))
}
impl Polymath {
    /// Remove paths that no longer name files from every Recent list. Favorites
    /// stay separate so an offline volume can be reconnected later.
    pub(crate) fn prune_missing_recent(&mut self) -> bool {
        let mut changed = false;
        let mut keep = |path: &str| {
            let exists = Path::new(path).is_file();
            changed |= !exists;
            exists
        };
        self.recent.retain(|path| keep(path));
        self.reader.recent.retain(|file| keep(&file.path));
        self.writer.ui.recent.retain(|path| keep(path));
        self.sheets.ui.recent.retain(|path| keep(path));
        self.slides.ui.recent.retain(|path| keep(path));
        changed
    }

    pub(crate) fn load_preferences(&mut self) {
        let Some(path) = path() else {
            return;
        };
        let Some(p) = fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Preferences>(&b).ok())
        else {
            return;
        };
        self.dark = p.dark;
        self.utilities.restore_preferences(p.utilities);
        if let Some(reduce_motion) = p.reduce_motion {
            self.home_state.reduce_motion = reduce_motion;
        }
        self.recent = p.recent.into_iter().take(16).collect();
        self.open_tabs_to_restore = p.open_tabs;
        self.folders = p.folders;
        self.reader.restore(&p.reader);
        self.reading_memory = p.reading_memory.load();
        self.writer.apply_prefs(p.writer);
        self.sheets.ui = p.sheets;
        self.slides.ui = p.slides;
        if let Some(images) = p.images {
            self.images.ui = images;
            self.images.ui.left_width = self.images.ui.left_width.max(200.0);
            self.images.ui.right_width = self.images.ui.right_width.max(250.0);
        }
        if crate::voice::Voice::languages()
            .iter()
            .any(|(_, code)| *code == p.voice_language)
        {
            self.voice.language = p.voice_language;
        }
        self.global_dictation.enabled =
            global_dictation_opt_in(p.global_dictation, p.windows_global_dictation_opt_in);
        self.global_dictation.shortcut =
            if crate::global_dictation::shortcut_allowed(&p.dictation_shortcut) {
                p.dictation_shortcut
            } else {
                dictation_shortcut_default()
            };
        self.clipboard_history.enabled = if cfg!(target_os = "windows") {
            false
        } else {
            p.clipboard_enabled
        };
        self.clipboard_history.shortcut = if p.clipboard_shortcut.is_empty()
            || (cfg!(target_os = "windows") && p.clipboard_shortcut.contains("cmd"))
        {
            clipboard_shortcut_default()
        } else {
            p.clipboard_shortcut
        };
        self.clipboard_history.read_aloud_shortcut =
            restored_read_aloud_shortcut(&p.read_aloud_shortcut, p.windows_actions_version);
        // 0.7.6 only supported an in-app ⌘R. Upgrade that default to the
        // requested global ⌃R without changing other saved custom keys.
        let requested_reader_shortcut = if p.reader_shortcut == "cmd+r" {
            reader_shortcut_default()
        } else if crate::settings::reader_shortcut_allowed(&p.reader_shortcut) {
            p.reader_shortcut
        } else {
            reader_shortcut_default()
        };
        self.reader_shortcut = [
            requested_reader_shortcut.as_str(),
            "ctrl+r",
            "ctrl+shift+r",
            "ctrl+option+shift+r",
        ]
        .into_iter()
        .find(|shortcut| {
            (!crate::clipboard_history::ClipboardHistory::supported()
                || *shortcut != self.clipboard_history.shortcut)
                && *shortcut != self.clipboard_history.read_aloud_shortcut
        })
        .unwrap_or("ctrl+r")
        .to_owned();
        self.clipboard_history.reader_shortcut = self.reader_shortcut.clone();
        // Migrate only the former Pocket name; installed macOS voices keep their names.
        let narration_voice = if p.narration_voice == "Samantha (Pocket Fast)" {
            crate::voice::POCKET_VOICE.to_owned()
        } else {
            p.narration_voice
        };
        if self
            .voice
            .voices
            .iter()
            .any(|(name, _)| name == &narration_voice)
            || crate::voicebox::profile_id(&narration_voice).is_some()
        {
            self.voice.voice = narration_voice;
        }
        self.voice.rate_wpm = p.narration_rate.clamp(140, 260);
    }
    pub(crate) fn save_preferences(&self) {
        let Some(path) = path() else {
            return;
        };
        let p = Preferences {
            dark: self.dark,
            reduce_motion: Some(self.home_state.reduce_motion),
            recent: self.recent.clone(),
            folders: self.folders.clone(),
            reader: self.reader.persist(),
            reading_memory: self
                .reading_memory
                .snapshot(&self.reader, &self.office_previews),
            writer: self.writer.prefs(),
            sheets: self.sheets.ui.clone(),
            slides: self.slides.ui.clone(),
            images: Some(self.images.ui.clone()),
            voice_language: self.voice.language.clone(),
            global_dictation: self.global_dictation.enabled,
            dictation_shortcut: self.global_dictation.shortcut.clone(),
            clipboard_enabled: self.clipboard_history.enabled,
            windows_global_dictation_opt_in: cfg!(target_os = "windows")
                .then_some(self.global_dictation.enabled),
            windows_actions_version: cfg!(target_os = "windows").then_some(1),
            clipboard_shortcut: self.clipboard_history.shortcut.clone(),
            read_aloud_shortcut: self.clipboard_history.read_aloud_shortcut.clone(),
            reader_shortcut: self.reader_shortcut.clone(),
            narration_voice: self.voice.voice.clone(),
            narration_rate: self.voice.rate_wpm,
            open_tabs: self.open_tabs_snapshot(),
            utilities: self.utilities.preferences.clone(),
        };
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let temp = path.with_extension(format!("{}.tmp", std::process::id()));
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temp)?;
            file.write_all(&serde_json::to_vec_pretty(&p)?)?;
            file.sync_all()?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!("Polymath preferences could not be saved: {e}");
        }
    }
}
