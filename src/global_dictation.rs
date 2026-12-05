//! Local desktop hold-to-dictate companion. No service starts until enabled.
use egui::Context;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub(crate) struct GlobalTranscript {
    pub text: String,
    pub pasted: bool,
    pub copied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DictationPhase {
    Off,
    Starting,
    Ready,
    InputMonitoring,
    Accessibility,
    Listening,
    Transcribing,
    Copied,
    Error,
}

pub(crate) struct GlobalDictation {
    pub enabled: bool,
    pub shortcut: String,
    pub status: String,
    child: Option<Child>,
    lines: Option<Receiver<String>>,
    sent_language: String,
}

pub(crate) fn default_shortcut() -> &'static str {
    if cfg!(target_os = "windows") {
        "ctrl+shift+space"
    } else {
        "cmd+option"
    }
}

pub(crate) fn shortcut_allowed(shortcut: &str) -> bool {
    if cfg!(target_os = "windows") {
        matches!(
            shortcut,
            "ctrl+shift+space" | "ctrl+option+space" | "option+shift+space"
        )
    } else {
        matches!(
            shortcut,
            "cmd+option" | "ctrl+option" | "ctrl+shift" | "option+shift" | "cmd+shift"
        )
    }
}

fn helper_path() -> Option<std::path::PathBuf> {
    let helper = if cfg!(target_os = "windows") {
        "PolymathWindowsDictation.exe"
    } else {
        "PolymathGlobalDictation"
    };
    if let Some(path) =
        std::env::var_os("POLYMATH_GLOBAL_DICTATION_HELPER").map(std::path::PathBuf::from)
    {
        return path.is_file().then_some(path);
    }
    #[cfg(target_os = "windows")]
    if let Some(path) = std::env::var_os("POLYMATH_WINDOWS_HELPER_DIR")
        .map(std::path::PathBuf::from)
        .map(|path| path.join(helper))
        .filter(|path| path.is_file())
    {
        return Some(path);
    }
    std::env::current_exe()
        .ok()
        .map(|path| path.with_file_name(helper))
        .filter(|path| path.is_file())
}

impl Default for GlobalDictation {
    fn default() -> Self {
        Self {
            enabled: false,
            shortcut: default_shortcut().into(),
            status: "Off".into(),
            child: None,
            lines: None,
            sent_language: String::new(),
        }
    }
}

impl GlobalDictation {
    pub(crate) fn supported(ctx: &Context) -> bool {
        crate::voice::available_in_ui(ctx)
            && (!cfg!(target_os = "windows") || helper_path().is_some())
    }

    pub fn running(&self) -> bool {
        self.enabled && self.child.is_some()
    }

    pub fn display_shortcut(&self) -> &'static str {
        match self.shortcut.as_str() {
            "ctrl+shift+space" => "Ctrl + Shift + Space",
            "ctrl+option+space" => "Ctrl + Alt + Space",
            "option+shift+space" => "Alt + Shift + Space",
            "ctrl+option" => "⌃ + ⌥",
            "ctrl+shift" => "⌃ + ⇧",
            "option+shift" => "⌥ + ⇧",
            "cmd+shift" => "⌘ + ⇧",
            _ => "⌘ + ⌥",
        }
    }

    pub fn phase(&self) -> DictationPhase {
        if !self.enabled {
            return DictationPhase::Off;
        }
        match self.status.as_str() {
            status if status.starts_with("Allow Input Monitoring") => {
                DictationPhase::InputMonitoring
            }
            status if status.starts_with("Allow Accessibility") => DictationPhase::Accessibility,
            status if status.starts_with("Shortcut ready · allow Accessibility") => {
                DictationPhase::Accessibility
            }
            status if status.starts_with("Starting") => DictationPhase::Starting,
            status if status.starts_with("Listening") => DictationPhase::Listening,
            status if status.starts_with("Transcribing") => DictationPhase::Transcribing,
            status if status.starts_with("Ready") || status.starts_with("Inserted") => {
                DictationPhase::Ready
            }
            status if status.starts_with("Transcript copied") => DictationPhase::Copied,
            _ => DictationPhase::Error,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool, ctx: &Context, language: &str) {
        if enabled && !Self::supported(ctx) {
            self.enabled = false;
            self.status = if crate::mobile::enabled(ctx) {
                "Dictation is not available in the Android preview.".into()
            } else if cfg!(target_os = "windows") && crate::voice::supported() {
                "The Windows global dictation helper is missing.".into()
            } else {
                crate::voice::unavailable_reason().into()
            };
            return;
        }
        self.enabled = enabled;
        if !enabled {
            self.stop();
            self.status = "Off".into();
            return;
        }
        if self.child.is_some() {
            self.sync_language(language);
            return;
        }
        let Some(helper) = helper_path() else {
            self.status = "Global dictation helper is missing from this installation.".into();
            return;
        };
        let mut command = Command::new(helper);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt as _;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
            if let Some(directory) = std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(ToOwned::to_owned))
            {
                command.env("POLYMATH_WINDOWS_APP_DIR", directory);
            }
        }
        if !shortcut_allowed(&self.shortcut) {
            self.shortcut = default_shortcut().into();
        }
        command
            .arg(language)
            .arg(std::process::id().to_string())
            .arg(&self.shortcut);
        if cfg!(target_os = "macos")
            && std::env::var_os("POLYMATH_GLOBAL_DICTATION_TEST_HOTKEY").is_some()
        {
            command.arg("--test-hotkey");
        }
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            self.status = "Could not start global dictation helper.".into();
            return;
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            self.status = "Global dictation helper did not open its status channel.".into();
            return;
        };
        let (tx, rx) = mpsc::channel();
        let wake = ctx.clone();
        if std::thread::Builder::new()
            .name("Polymath global dictation status".into())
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
            self.status = "Could not watch global dictation status.".into();
            return;
        }
        self.child = Some(child);
        self.lines = Some(rx);
        self.sent_language = language.into();
        self.status = "Starting global dictation…".into();
    }

    pub fn sync_language(&mut self, language: &str) {
        if self.sent_language == language {
            return;
        }
        if let Some(input) = self.child.as_mut().and_then(|child| child.stdin.as_mut()) {
            let line = json!({"language":language}).to_string() + "\n";
            if input.write_all(line.as_bytes()).is_ok() {
                self.sent_language = language.into();
            }
        }
    }

    pub fn sync_shortcut(&mut self) {
        if let Some(input) = self.child.as_mut().and_then(|child| child.stdin.as_mut()) {
            let line = json!({"shortcut":self.shortcut}).to_string() + "\n";
            let _ = input.write_all(line.as_bytes());
            let _ = input.flush();
        }
    }

    pub fn poll(&mut self) -> Option<GlobalTranscript> {
        let mut transcript = None;
        if let Some(lines) = &self.lines {
            while let Ok(line) = lines.try_recv() {
                if let Some(event) = parse_event(&line) {
                    match event {
                        Event::Status(status) => self.status = status,
                        Event::Transcript(result) => transcript = Some(result),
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
            if self.enabled {
                self.status = "Global shortcut stopped. Turn it off and on again to retry.".into();
            }
        }
        transcript
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            if let Some(input) = child.stdin.as_mut() {
                let _ = input.write_all(b"{\"quit\":true}\n");
                let _ = input.flush();
            }
            let retries = if cfg!(target_os = "windows") { 75 } else { 10 };
            for _ in 0..retries {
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

impl Drop for GlobalDictation {
    fn drop(&mut self) {
        self.stop();
    }
}

enum Event {
    Status(String),
    Transcript(GlobalTranscript),
}

fn parse_event(line: &str) -> Option<Event> {
    let value: Value = serde_json::from_str(line).ok()?;
    let text = value.get("text")?.as_str()?.to_owned();
    match value.get("kind")?.as_str()? {
        "status" => Some(Event::Status(text)),
        "transcript" => {
            let pasted = value.get("pasted")?.as_bool()?;
            let copied = value
                .get("copied")
                .and_then(Value::as_bool)
                .unwrap_or(!pasted);
            Some(Event::Transcript(GlobalTranscript {
                text,
                pasted,
                copied,
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_preview_rejects_global_dictation_before_starting_a_helper() {
        let ctx = Context::default();
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("polymath.mobile"), true));
        let mut dictation = GlobalDictation::default();
        dictation.set_enabled(true, &ctx, "en");
        assert!(!dictation.enabled);
        assert!(!dictation.running());
        assert!(dictation.status.contains("not available"));
    }

    #[test]
    fn status_and_transcript_messages_are_distinct() {
        assert!(matches!(
            parse_event(r#"{"kind":"status","text":"Ready"}"#),
            Some(Event::Status(status)) if status == "Ready"
        ));
        assert!(matches!(
            parse_event(r#"{"kind":"transcript","text":"नमस्ते","pasted":true}"#),
            Some(Event::Transcript(GlobalTranscript { text, pasted: true, copied: false })) if text == "नमस्ते"
        ));
        assert!(matches!(
            parse_event(r#"{"kind":"transcript","text":"review","pasted":false,"copied":false}"#),
            Some(Event::Transcript(GlobalTranscript {
                pasted: false,
                copied: false,
                ..
            }))
        ));
        assert!(matches!(
            parse_event(r#"{"kind":"transcript","text":"copy","pasted":false}"#),
            Some(Event::Transcript(GlobalTranscript {
                pasted: false,
                copied: true,
                ..
            }))
        ));
        assert!(parse_event("not json").is_none());
    }

    #[test]
    fn denied_input_monitoring_is_not_reported_as_ready() {
        let mut dictation = GlobalDictation::default();
        dictation.enabled = true;
        dictation.status = "Allow Input Monitoring for Polymath in macOS Privacy & Security, then turn this setting off and on again.".into();
        assert_eq!(dictation.phase(), DictationPhase::InputMonitoring);
        dictation.status = "Ready · hold ⌘ + ⌥ in any app".into();
        assert_eq!(dictation.phase(), DictationPhase::Ready);
        dictation.status =
            "Allow Accessibility for Polymath in macOS Privacy & Security, then check access here."
                .into();
        assert_eq!(dictation.phase(), DictationPhase::Accessibility);
    }
}
