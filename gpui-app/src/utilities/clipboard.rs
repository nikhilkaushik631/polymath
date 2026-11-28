//! GPUI clipboard library. Stable history is read-only during preview; mutations
//! and explicit native capture use a separate directory with the same schema.
#[path = "clipboard_bridge.rs"]
pub mod bridge;
#[path = "clipboard_shortcuts.rs"]
pub mod shortcuts;
use crate::{
    components::{self, ButtonVariant},
    editors::input::TextInput,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{ClipboardItem, Context, Image, ImageFormat, Render, Window, div, prelude::*};
use serde::{Deserialize, Serialize};
pub use shortcuts::ClipboardShortcuts;
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub text: Option<String>,
    pub files: Option<Vec<String>>,
    pub image_name: Option<String>,
    pub source: String,
    pub copied_at: String,
    pub pinned: bool,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}
fn base_folder() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support/Polymath")
}
pub fn history_folder() -> PathBuf {
    if let Some(folder) = std::env::var_os("POLYMATH_GPUI_CLIPBOARD_DIR") {
        return PathBuf::from(folder);
    }
    if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
        return std::env::temp_dir()
            .join(format!("polymath-gpui-clipboard-qa-{}", std::process::id()));
    }
    base_folder().join("GPUI Preview/Clipboard History")
}
fn legacy_folder() -> PathBuf {
    if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some()
        || std::env::var_os("POLYMATH_GPUI_CLIPBOARD_DIR").is_some()
    {
        return history_folder();
    }
    base_folder().join("Clipboard History")
}
fn bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("Clipboard data exceeds its size limit.".into());
    }
    Ok(bytes)
}
fn safe_image(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(parts.next(), Some(Component::Normal(_)))
        && parts.next().is_none()
        && name.ends_with(".png")
}
fn read_history(folder: &Path) -> Result<Vec<Clip>, String> {
    let path = folder.join("history.json");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = bounded(&path, 32 * 1024 * 1024)?;
    let clips: Vec<Clip> = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Clipboard history is unreadable: {e}"))?;
    if clips.len() > 400 {
        return Err("Clipboard history exceeds 400 entries.".into());
    }
    Ok(clips)
}
fn save_history(folder: &Path, clips: &[Clip]) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
    }
    let path = folder.join(format!(".history-{}.tmp", std::process::id()));
    let data = serde_json::to_vec(clips).map_err(|e| e.to_string())?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| e.to_string())?;
    let result = file
        .write_all(&data)
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&path, folder.join("history.json")))
        .map_err(|e| e.to_string());
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}
fn initialize_private() -> Result<(), String> {
    let folder = history_folder();
    if folder.join("history.json").exists() {
        return Ok(());
    }
    let old = legacy_folder();
    let clips = read_history(&old)?;
    fs::create_dir_all(folder.join("Images")).map_err(|e| e.to_string())?;
    for clip in &clips {
        if let Some(name) = clip.image_name.as_deref().filter(|name| safe_image(name)) {
            let path = old.join("Images").join(name);
            if path.exists() {
                let bytes = bounded(&path, 8 * 1024 * 1024)?;
                let dest = folder.join("Images").join(name);
                if !dest.exists() {
                    let mut options = fs::OpenOptions::new();
                    options.create_new(true).write(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::OpenOptionsExt;
                        options.mode(0o600);
                    }
                    let mut file = options.open(dest).map_err(|e| e.to_string())?;
                    file.write_all(&bytes).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    save_history(&folder, &clips)
}

pub struct HelperAction(pub bridge::ClipboardAction);
impl gpui::EventEmitter<HelperAction> for ClipboardView {}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ClipboardPreferences {
    pub enabled: bool,
    #[serde(default)]
    pub shortcuts_enabled: bool,
    pub shortcut: String,
    pub read_aloud_shortcut: String,
    pub reader_shortcut: String,
}
pub struct PreferencesChanged(pub ClipboardPreferences);
impl gpui::EventEmitter<PreferencesChanged> for ClipboardView {}
pub struct ClipboardView {
    dark: bool,
    clips: Vec<Clip>,
    notice: String,
    query: gpui::Entity<TextInput>,
    helper: bridge::ClipboardHistory,
    loading: bool,
    filter: &'static str,
    selected: Option<String>,
    shortcuts_enabled: bool,
}
impl ClipboardView {
    pub fn new(dark: bool, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| TextInput::new("", dark, cx));
        cx.subscribe(&query, |_, _, _: &crate::editors::input::Changed, cx| {
            cx.notify()
        })
        .detach();
        let mut helper = bridge::ClipboardHistory::default();
        if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_none()
            && let Ok(bytes) = bounded(&base_folder().join("preferences.json"), 4 * 1024 * 1024)
        {
            if let Ok(prefs) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                if let Some(s) = prefs["clipboard_shortcut"].as_str() {
                    helper.shortcut = s.into();
                }
                if let Some(s) = prefs["read_aloud_shortcut"].as_str() {
                    helper.read_aloud_shortcut = s.into();
                }
                if let Some(s) = prefs["reader_shortcut"].as_str() {
                    helper.reader_shortcut = s.into();
                }
            }
        }
        // Preview capture remains paused until explicit Enable, even when stable prefs enable it.
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(500)).await;
                if this
                    .update(cx, |this, cx| {
                        let status = (
                            this.helper.status.clone(),
                            this.helper.reader_status.clone(),
                            this.helper.read_aloud_status.clone(),
                        );
                        for action in this.helper.poll() {
                            cx.emit(HelperAction(action));
                        }
                        if status
                            != (
                                this.helper.status.clone(),
                                this.helper.reader_status.clone(),
                                this.helper.read_aloud_status.clone(),
                            )
                        {
                            cx.notify();
                        }
                        if this.helper.enabled {
                            if let Ok(clips) = read_history(&history_folder()) {
                                if clips != this.clips {
                                    this.clips = clips;
                                    cx.notify();
                                }
                            }
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let folder = if history_folder().join("history.json").exists() {
            history_folder()
        } else {
            legacy_folder()
        };
        let (clips, notice) = match read_history(&folder) {
            Ok(clips) => (clips, String::new()),
            Err(e) => (Vec::new(), e),
        };
        Self {
            dark,
            clips,
            notice,
            query,
            helper,
            loading: false,
            filter: "All",
            selected: None,
            shortcuts_enabled: false,
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            self.query.update(cx, |input, cx| input.set_dark(dark, cx));
            cx.notify();
        }
    }
    pub fn update_reading(&mut self, state: serde_json::Value) {
        self.helper.update_reading(state);
    }
    /// Stop the native companion for app shutdown without changing saved consent.
    pub fn shutdown(&mut self, cx: &mut Context<Self>) {
        self.helper.shutdown();
        cx.notify();
    }
    pub fn preferences(&self) -> ClipboardPreferences {
        ClipboardPreferences {
            enabled: self.helper.enabled,
            shortcuts_enabled: self.shortcuts_enabled,
            shortcut: self.helper.shortcut.clone(),
            read_aloud_shortcut: self.helper.read_aloud_shortcut.clone(),
            reader_shortcut: self.helper.reader_shortcut.clone(),
        }
    }
    /// Apply only preferences saved by this GPUI application. Construction never
    /// imports capture consent from the legacy application.
    pub fn apply_preferences(&mut self, prefs: ClipboardPreferences, cx: &mut Context<Self>) {
        if shortcuts::valid_shortcut(&prefs.shortcut)
            && shortcuts::valid_shortcut(&prefs.read_aloud_shortcut)
            && shortcuts::reader_shortcut_allowed(&prefs.reader_shortcut)
            && prefs.shortcut != prefs.read_aloud_shortcut
            && prefs.shortcut != prefs.reader_shortcut
            && prefs.read_aloud_shortcut != prefs.reader_shortcut
        {
            self.helper.set_shortcut(prefs.shortcut);
            self.helper
                .set_read_aloud_shortcut(prefs.read_aloud_shortcut);
            self.helper.set_reader_shortcut(prefs.reader_shortcut);
            if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_none() {
                self.shortcuts_enabled = prefs.shortcuts_enabled;
                if self.shortcuts_enabled {
                    self.helper.start();
                }
            }
        }
        if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_none() {
            self.set_capture_enabled(prefs.enabled, cx);
        }
        cx.notify();
    }
    fn preferences_changed(&self, cx: &mut Context<Self>) {
        cx.emit(PreferencesChanged(self.preferences()));
    }
    pub fn capture_enabled(&self) -> bool {
        self.helper.enabled
    }
    pub fn capture_status(&self) -> &str {
        &self.helper.status
    }
    pub fn set_capture_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.helper.enabled != enabled {
            self.enable(cx);
        }
    }
    fn enable(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        if self.helper.enabled {
            self.helper.set_enabled(false);
            self.preferences_changed(cx);
            cx.notify();
            return;
        }
        self.loading = true;
        let task = cx
            .background_executor()
            .spawn(async { initialize_private() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(()) => {
                        this.helper.set_enabled(true);
                        this.clips = read_history(&history_folder()).unwrap_or_default();
                        this.preferences_changed(cx);
                    }
                    Err(e) => this.notice = e,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn show_popup(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        let task = cx
            .background_executor()
            .spawn(async { initialize_private() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(()) => this.helper.show(),
                    Err(error) => this.notice = error,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn mutate(&mut self, id: Option<String>, delete: bool, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        let capture = self.helper.enabled;
        let running = self.helper.menu_bar_available();
        self.helper.shutdown();
        let task = cx.background_executor().spawn(async move {
            initialize_private()?;
            let folder = history_folder();
            let mut clips = read_history(&folder)?;
            let old_images = clips
                .iter()
                .filter_map(|clip| clip.image_name.clone())
                .collect::<Vec<_>>();
            if let Some(id) = id {
                let pins = clips.iter().filter(|c| c.pinned).count();
                if let Some(index) = clips.iter().position(|c| c.id == id) {
                    if delete {
                        clips.remove(index);
                    } else {
                        if !clips[index].pinned && pins >= 100 {
                            return Err("Keep up to 100 pinned clips.".into());
                        }
                        clips[index].pinned = !clips[index].pinned;
                        clips.sort_by_key(|c| !c.pinned);
                    }
                }
            } else {
                clips.retain(|c| c.pinned);
            }
            save_history(&folder, &clips)?;
            for name in old_images {
                if safe_image(&name)
                    && !clips
                        .iter()
                        .any(|clip| clip.image_name.as_deref() == Some(&name))
                {
                    let _ = fs::remove_file(folder.join("Images").join(name));
                }
            }
            Ok::<_, String>(clips)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(clips) => this.clips = clips,
                    Err(e) => this.notice = e,
                }
                if running {
                    this.helper.enabled = capture;
                    this.helper.start();
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn restore(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(clip) = self.clips.get(index) else {
            return;
        };
        match clip.kind.as_str() {
            "Text" => {
                if let Some(text) = &clip.text {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                }
            }
            "Images" => {
                if let Some(name) = clip.image_name.as_deref().filter(|name| safe_image(name)) {
                    let folder = if history_folder().join("history.json").exists() {
                        history_folder()
                    } else {
                        legacy_folder()
                    };
                    match bounded(&folder.join("Images").join(name), 8 * 1024 * 1024) {
                        Ok(bytes) => cx.write_to_clipboard(ClipboardItem::new_image(
                            &Image::from_bytes(ImageFormat::Png, bytes),
                        )),
                        Err(e) => self.notice = e,
                    }
                }
            }
            "Files" => {
                if self.loading {
                    return;
                }
                let id = clip.id.clone();
                self.loading = true;
                let task = cx.background_executor().spawn(async move {
                    initialize_private()?;
                    restore_files(&id)
                });
                cx.spawn(async move |this, cx| {
                    let result = task.await;
                    let _ = this.update(cx, |this, cx| {
                        this.loading = false;
                        this.notice =
                            result.map_or_else(|error| error, |()| "Copied files.".into());
                        cx.notify();
                    });
                })
                .detach();
            }
            _ => self.notice = "This clipboard item is unsupported.".into(),
        }
        cx.notify();
    }
}
#[path = "clipboard_view.rs"]
mod view;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swift_schema_round_trip_preserves_optional_and_unknown_fields() {
        let text = r#"[{"id":"fixture","kind":"Text","title":"Hello","text":"Hello there","source":"Test","copiedAt":"2026-11-11T00:00:00Z","pinned":true,"futureField":7}]"#;
        let clips: Vec<Clip> = serde_json::from_str(text).unwrap();
        let result = serde_json::to_value(&clips).unwrap();
        assert_eq!(result[0]["copiedAt"], "2026-11-11T00:00:00Z");
        assert_eq!(result[0]["futureField"], 7);
        assert!(clips[0].pinned);
    }
    #[test]
    fn clipboard_images_cannot_escape_the_image_folder() {
        for name in [
            "../private.png",
            "/tmp/image.png",
            "a/b.png",
            ".",
            "image.jpg",
        ] {
            assert!(!safe_image(name));
        }
        assert!(safe_image("one.png"));
    }
}

/// The bundled Swift helper preserves NSPasteboard file URL types, which
/// GPUI's string/image-only clipboard API cannot represent.
fn restore_files(id: &str) -> Result<(), String> {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let executable = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name("PolymathGlobalDictation");
    let mut child = Command::new(executable)
        .arg("--clipboard-restore")
        .arg(id)
        .env("POLYMATH_CLIPBOARD_DIR", history_folder())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not copy files: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(())
                } else {
                    Err("These files are unavailable or could not be copied.".into())
                };
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Could not copy files: {error}"));
            }
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Copying files timed out.".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
        }
    }
}
