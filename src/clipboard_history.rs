//! Mac Clipboard History and platform global Reader/read-aloud shortcuts.
//! The Windows actions helper never observes or stores the clipboard.
use egui::Context;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

fn windows_actions_helper() -> Option<std::path::PathBuf> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    std::env::var_os("POLYMATH_WINDOWS_HELPER_DIR")
        .map(std::path::PathBuf::from)
        .into_iter()
        .chain(
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(ToOwned::to_owned)),
        )
        .map(|directory| directory.join("PolymathWindowsActions.exe"))
        .find(|path| path.is_file())
}

pub(crate) struct ClipboardHistory {
    pub enabled: bool,
    pub shortcut: String,
    pub read_aloud_shortcut: String,
    pub reader_shortcut: String,
    pub status: String,
    pub read_aloud_status: String,
    pub reader_status: String,
    pub recording_shortcut: bool,
    pub recording_read_aloud_shortcut: bool,
    child: Option<Child>,
    lines: Option<Receiver<String>>,
    reading_state: Option<Value>,
    restart_at: Option<Instant>,
    restart_window: Option<Instant>,
    restart_count: u8,
}

pub(crate) enum ClipboardAction {
    OpenApp,
    OpenReader,
    QuitApp,
    ReadSelection(String),
    StopReading,
}

impl Default for ClipboardHistory {
    fn default() -> Self {
        Self {
            enabled: !cfg!(target_os = "windows"),
            shortcut: Self::default_shortcut().into(),
            read_aloud_shortcut: Self::default_read_aloud_shortcut().into(),
            reader_shortcut: "ctrl+r".into(),
            status: "Starting…".into(),
            read_aloud_status: "Starting…".into(),
            reader_status: "Starting…".into(),
            recording_shortcut: false,
            recording_read_aloud_shortcut: false,
            child: None,
            lines: None,
            reading_state: None,
            restart_at: None,
            restart_window: None,
            restart_count: 0,
        }
    }
}

impl ClipboardHistory {
    pub(crate) fn default_shortcut() -> &'static str {
        if cfg!(target_os = "windows") {
            "ctrl+option+shift+v"
        } else {
            "cmd+d"
        }
    }

    pub(crate) fn restored_shortcut(shortcut: &str) -> String {
        if shortcut.is_empty()
            || (cfg!(target_os = "macos") && shortcut == "cmd+w")
            || (cfg!(target_os = "windows") && shortcut.contains("cmd"))
        {
            Self::default_shortcut().into()
        } else {
            shortcut.into()
        }
    }

    pub(crate) fn default_read_aloud_shortcut() -> &'static str {
        if cfg!(target_os = "windows") {
            "ctrl+option+shift+r"
        } else {
            "ctrl+option+r"
        }
    }

    pub(crate) fn supported() -> bool {
        cfg!(target_os = "macos")
    }

    pub(crate) fn global_actions_supported() -> bool {
        cfg!(target_os = "macos")
            || (cfg!(target_os = "windows") && windows_actions_helper().is_some())
    }

    pub(crate) fn update_reading(&mut self, state: Value) {
        if self.reading_state.as_ref() != Some(&state) {
            self.send(json!({"reading":state}));
            self.reading_state = Some(state);
        }
    }

    pub fn menu_bar_available(&self) -> bool {
        self.child.is_some()
    }

    pub fn display_shortcut(&self) -> String {
        Self::format_shortcut(&self.shortcut)
    }

    pub fn display_read_aloud_shortcut(&self) -> String {
        Self::format_shortcut(&self.read_aloud_shortcut)
    }

    pub(crate) fn global_shortcut_allowed(shortcut: &str) -> bool {
        let parts: Vec<_> = shortcut.split('+').collect();
        let Some((&key, modifiers)) = parts.split_last() else {
            return false;
        };
        if key.len() != 1
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        {
            return false;
        }
        let mut last_rank = 0;
        for modifier in modifiers {
            let rank = match *modifier {
                "ctrl" => 1,
                "option" => 2,
                "shift" => 3,
                "cmd" if !cfg!(target_os = "windows") => 4,
                _ => return false,
            };
            if rank <= last_rank {
                return false;
            }
            last_rank = rank;
        }
        if cfg!(target_os = "windows") {
            modifiers.len() >= 2
                && !(modifiers == ["ctrl", "shift"] && "0123456789acfloptnrsvwxyz".contains(key))
        } else {
            modifiers
                .iter()
                .any(|modifier| matches!(*modifier, "ctrl" | "option" | "cmd"))
        }
    }

    pub(crate) fn format_shortcut(shortcut: &str) -> String {
        if cfg!(target_os = "windows") {
            return shortcut
                .split('+')
                .map(|part| match part {
                    "ctrl" => "Ctrl".into(),
                    "option" => "Alt".into(),
                    "shift" => "Shift".into(),
                    "cmd" => "Win".into(),
                    key => key.to_ascii_uppercase(),
                })
                .collect::<Vec<String>>()
                .join(" + ");
        }
        let mut display = String::new();
        let parts: Vec<_> = shortcut.split('+').collect();
        for part in parts.iter().take(parts.len().saturating_sub(1)) {
            display.push_str(match *part {
                "ctrl" => "⌃",
                "option" => "⌥",
                "shift" => "⇧",
                "cmd" => "⌘",
                _ => "",
            });
        }
        if let Some(key) = parts.last() {
            display.push_str(&key.to_ascii_uppercase());
        }
        display
    }

    pub fn set_enabled(&mut self, enabled: bool, ctx: &Context) {
        self.enabled = enabled;
        self.start(ctx);
        self.send(json!({"capture":enabled}));
        if !enabled {
            self.status = "Paused".into();
        }
    }

    pub fn start(&mut self, ctx: &Context) {
        self.restart_at = None;
        if self.child.is_some() {
            return;
        }
        let helper = if cfg!(target_os = "windows") {
            windows_actions_helper()
        } else {
            std::env::var_os("POLYMATH_CLIPBOARD_HELPER")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::current_exe()
                        .ok()
                        .map(|exe| exe.with_file_name("PolymathGlobalDictation"))
                })
        };
        let Some(helper) = helper.filter(|path| path.is_file()) else {
            self.status = "Clipboard helper is missing from this installation.".into();
            self.read_aloud_status = "Read-aloud helper is missing from this installation.".into();
            self.reader_status = "Reader shortcut helper is missing from this installation.".into();
            return;
        };
        let mut command = Command::new(helper);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt as _;
            command.creation_flags(0x0800_0000);
            command.arg("--actions").arg(std::process::id().to_string());
        }
        #[cfg(not(target_os = "windows"))]
        command
            .arg("--clipboard")
            .arg(std::process::id().to_string())
            .arg(&self.shortcut)
            .arg(if self.enabled { "enabled" } else { "paused" });
        let child = command
            .arg(&self.read_aloud_shortcut)
            .arg(&self.reader_shortcut)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            self.status = "Could not start Clipboard History.".into();
            self.read_aloud_status = "Could not start the read-aloud shortcut.".into();
            self.reader_status = "Could not start the Reader shortcut.".into();
            return;
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            self.status = "Clipboard helper did not open its status channel.".into();
            return;
        };
        let (tx, rx) = mpsc::channel();
        let wake = ctx.clone();
        if std::thread::Builder::new()
            .name("Polymath clipboard status".into())
            .spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if tx.send(line).is_err() {
                        break;
                    }
                    wake.request_repaint();
                }
                drop(tx);
                wake.request_repaint();
            })
            .is_err()
        {
            let _ = child.kill();
            let _ = child.wait();
            self.status = "Could not watch Clipboard History status.".into();
            return;
        }
        self.child = Some(child);
        self.reading_state = None;
        self.lines = Some(rx);
        self.status = "Starting…".into();
    }

    pub fn set_shortcut(&mut self, shortcut: String) {
        self.shortcut = shortcut;
        self.send(json!({"shortcut":self.shortcut}));
    }

    pub fn set_read_aloud_shortcut(&mut self, shortcut: String) {
        self.read_aloud_shortcut = shortcut;
        self.send(json!({"readShortcut":self.read_aloud_shortcut}));
    }

    pub fn set_reader_shortcut(&mut self, shortcut: String) {
        self.reader_shortcut = shortcut;
        self.send(json!({"readerShortcut":self.reader_shortcut}));
    }

    pub fn show(&mut self, ctx: &Context) {
        self.start(ctx);
        self.send(json!({"show":true}));
    }

    pub fn poll(&mut self, ctx: &Context) -> Vec<ClipboardAction> {
        if let Some(deadline) = self.restart_at {
            if Instant::now() >= deadline {
                self.start(ctx);
            } else {
                ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
            }
        }
        let mut actions = Vec::new();
        let mut disconnected = false;
        if let Some(lines) = &self.lines {
            loop {
                let line = match lines.try_recv() {
                    Ok(line) => line,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                };
                if let Ok(value) = serde_json::from_str::<Value>(&line) {
                    match value.get("kind").and_then(Value::as_str) {
                        Some("status") => {
                            if let Some(status) = value.get("text").and_then(Value::as_str) {
                                self.status = status.to_owned();
                            }
                        }
                        Some("readHotkeyStatus") => {
                            if let Some(status) = value.get("text").and_then(Value::as_str) {
                                self.read_aloud_status = status.to_owned();
                            }
                        }
                        Some("readerHotkeyStatus") => {
                            if let Some(status) = value.get("text").and_then(Value::as_str) {
                                self.reader_status = status.to_owned();
                            }
                        }
                        Some("openApp") => actions.push(ClipboardAction::OpenApp),
                        Some("openReader") => actions.push(ClipboardAction::OpenReader),
                        Some("quitApp") => actions.push(ClipboardAction::QuitApp),
                        Some("readSelection") => {
                            if let Some(text) = value.get("text").and_then(Value::as_str) {
                                self.restart_count = 0;
                                self.restart_window = None;
                                actions.push(ClipboardAction::ReadSelection(text.to_owned()));
                            }
                        }
                        Some("stopReading") => actions.push(ClipboardAction::StopReading),
                        _ => {}
                    }
                }
            }
        }
        if let Some(exit) = self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok())
            .flatten()
        {
            self.child = None;
            self.lines = None;
            self.status = if cfg!(target_os = "windows") {
                "Global actions helper stopped. Restart Polymath to retry."
            } else {
                "Menu bar helper stopped. Restart Polymath to retry."
            }
            .into();
            self.read_aloud_status =
                "Read-aloud shortcut stopped. Restart Polymath to retry.".into();
            self.reader_status = "Reader shortcut stopped. Restart Polymath to retry.".into();
            if cfg!(target_os = "windows") && exit.code() == Some(75) {
                let now = Instant::now();
                if self
                    .restart_window
                    .is_none_or(|start| now.duration_since(start) >= Duration::from_secs(60))
                {
                    self.restart_window = Some(now);
                    self.restart_count = 0;
                }
                if self.restart_count < 3 {
                    self.restart_count += 1;
                    self.restart_at = Some(now + Duration::from_millis(250));
                    self.read_aloud_status = "The text-selection provider timed out. Restarting shortcuts; try selecting text in another app.".into();
                    self.reader_status = "Restarting global shortcuts…".into();
                    ctx.request_repaint_after(Duration::from_millis(250));
                } else {
                    self.read_aloud_status = "Text-selection providers repeatedly timed out. Restart Polymath to retry global shortcuts.".into();
                }
            }
        }
        if disconnected && self.child.is_some() {
            // EOF can wake the UI just before Windows reports process exit.
            // Keep the exit/restart handoff moving when the app is otherwise idle.
            ctx.request_repaint_after(Duration::from_millis(25));
        }
        actions
    }

    fn send(&mut self, value: Value) {
        if let Some(input) = self.child.as_mut().and_then(|child| child.stdin.as_mut()) {
            let _ = input.write_all((value.to_string() + "\n").as_bytes());
            let _ = input.flush();
        }
    }

    fn stop(&mut self) {
        self.restart_at = None;
        if let Some(mut child) = self.child.take() {
            if let Some(input) = child.stdin.as_mut() {
                let _ = input.write_all(b"{\"quit\":true}\n");
                let _ = input.flush();
            }
            for _ in 0..10 {
                if child.try_wait().ok().flatten().is_some() {
                    self.lines = None;
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        self.lines = None;
    }

    pub(crate) fn shutdown(&mut self) {
        self.stop();
    }
}

impl Drop for ClipboardHistory {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_shortcuts_for_settings() {
        let mut history = ClipboardHistory::default();
        if cfg!(target_os = "windows") {
            assert!(!history.enabled);
            assert_eq!(
                history.display_read_aloud_shortcut(),
                "Ctrl + Alt + Shift + R"
            );
            history.shortcut = "ctrl+option+shift+v".into();
            assert_eq!(history.display_shortcut(), "Ctrl + Alt + Shift + V");
            assert!(ClipboardHistory::global_shortcut_allowed("ctrl+option+r"));
            assert!(!ClipboardHistory::global_shortcut_allowed("ctrl+r"));
            assert!(!ClipboardHistory::global_shortcut_allowed("cmd+shift+r"));
            assert!(!ClipboardHistory::global_shortcut_allowed("ctrl+shift+r"));
            assert!(ClipboardHistory::global_shortcut_allowed("ctrl+shift+b"));
            return;
        }
        assert_eq!(history.display_shortcut(), "⌘D");
        assert_eq!(history.display_read_aloud_shortcut(), "⌃⌥R");
        history.shortcut = "ctrl+option+shift+v".into();
        assert_eq!(history.display_shortcut(), "⌃⌥⇧V");
        history.read_aloud_shortcut = "cmd+shift+u".into();
        assert_eq!(history.display_read_aloud_shortcut(), "⌘⇧U");
    }

    #[test]
    fn restores_clipboard_shortcut_without_overwriting_custom_keys() {
        assert_eq!(
            ClipboardHistory::restored_shortcut(""),
            ClipboardHistory::default_shortcut()
        );
        assert_eq!(
            ClipboardHistory::restored_shortcut("ctrl+option+v"),
            "ctrl+option+v"
        );
        if cfg!(target_os = "macos") {
            assert_eq!(ClipboardHistory::restored_shortcut("cmd+w"), "cmd+d");
            assert_eq!(ClipboardHistory::restored_shortcut("cmd+d"), "cmd+d");
            assert_eq!(
                ClipboardHistory::restored_shortcut("cmd+shift+v"),
                "cmd+shift+v"
            );
        }
    }

    #[test]
    fn forwards_menu_bar_read_and_stop_actions() {
        let (tx, rx) = mpsc::channel();
        tx.send(r#"{"kind":"readSelection","text":"Read this passage"}"#.into())
            .unwrap();
        tx.send(r#"{"kind":"stopReading"}"#.into()).unwrap();
        let mut history = ClipboardHistory::default();
        history.lines = Some(rx);
        let actions = history.poll(&Context::default());
        assert!(
            matches!(&actions[0], ClipboardAction::ReadSelection(text) if text == "Read this passage")
        );
        assert!(matches!(&actions[1], ClipboardAction::StopReading));
    }
}
