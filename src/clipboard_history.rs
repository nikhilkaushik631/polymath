//! Bounded local Clipboard History companion and global shortcut.
use egui::Context;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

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
            enabled: true,
            shortcut: "cmd+w".into(),
            read_aloud_shortcut: "ctrl+option+r".into(),
            reader_shortcut: "ctrl+r".into(),
            status: "Starting…".into(),
            read_aloud_status: "Starting…".into(),
            reader_status: "Starting…".into(),
            recording_shortcut: false,
            recording_read_aloud_shortcut: false,
            child: None,
            lines: None,
            reading_state: None,
        }
    }
}

impl ClipboardHistory {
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

    pub(crate) fn format_shortcut(shortcut: &str) -> String {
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
        if self.child.is_some() {
            return;
        }
        let helper = std::env::var_os("POLYMATH_CLIPBOARD_HELPER")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .map(|exe| exe.with_file_name("PolymathGlobalDictation"))
            });
        let Some(helper) = helper.filter(|path| path.is_file()) else {
            self.status = "Clipboard helper is missing from this installation.".into();
            self.read_aloud_status = "Read-aloud helper is missing from this installation.".into();
            self.reader_status = "Reader shortcut helper is missing from this installation.".into();
            return;
        };
        let child = Command::new(helper)
            .arg("--clipboard")
            .arg(std::process::id().to_string())
            .arg(&self.shortcut)
            .arg(if self.enabled { "enabled" } else { "paused" })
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

    pub fn poll(&mut self) -> Vec<ClipboardAction> {
        let mut actions = Vec::new();
        if let Some(lines) = &self.lines {
            while let Ok(line) = lines.try_recv() {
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
                                actions.push(ClipboardAction::ReadSelection(text.to_owned()));
                            }
                        }
                        Some("stopReading") => actions.push(ClipboardAction::StopReading),
                        _ => {}
                    }
                }
            }
        }
        if self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok())
            .flatten()
            .is_some()
        {
            self.child = None;
            self.lines = None;
            self.status = "Menu bar helper stopped. Restart Polymath to retry.".into();
            self.read_aloud_status =
                "Read-aloud shortcut stopped. Restart Polymath to retry.".into();
            self.reader_status = "Reader shortcut stopped. Restart Polymath to retry.".into();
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
        assert_eq!(history.display_shortcut(), "⌘W");
        assert_eq!(history.display_read_aloud_shortcut(), "⌃⌥R");
        history.shortcut = "ctrl+option+shift+v".into();
        assert_eq!(history.display_shortcut(), "⌃⌥⇧V");
        history.read_aloud_shortcut = "cmd+shift+u".into();
        assert_eq!(history.display_read_aloud_shortcut(), "⌘⇧U");
    }

    #[test]
    fn forwards_menu_bar_read_and_stop_actions() {
        let (tx, rx) = mpsc::channel();
        tx.send(r#"{"kind":"readSelection","text":"Read this passage"}"#.into())
            .unwrap();
        tx.send(r#"{"kind":"stopReading"}"#.into()).unwrap();
        let mut history = ClipboardHistory::default();
        history.lines = Some(rx);
        let actions = history.poll();
        assert!(
            matches!(&actions[0], ClipboardAction::ReadSelection(text) if text == "Read this passage")
        );
        assert!(matches!(&actions[1], ClipboardAction::StopReading));
    }
}
