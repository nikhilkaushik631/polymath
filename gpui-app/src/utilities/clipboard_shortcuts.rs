//! Original Reader, Clipboard History and Read selection shortcut settings.
use super::*;
use gpui::{Entity, FocusHandle, KeyDownEvent, Keystroke};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shortcut {
    Reader,
    Clipboard,
    ReadAloud,
}

fn from_keystroke(key: &Keystroke) -> Option<String> {
    let key_name = key.key.to_ascii_lowercase();
    let modifiers = key.modifiers;
    if !(modifiers.platform || modifiers.alt || modifiers.control)
        || key_name.len() != 1
        || !key_name.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return None;
    }
    let mut parts = Vec::new();
    if modifiers.control {
        parts.push("ctrl");
    }
    if modifiers.alt {
        parts.push("option");
    }
    if modifiers.shift {
        parts.push("shift");
    }
    if modifiers.platform {
        parts.push("cmd");
    }
    parts.push(&key_name);
    Some(parts.join("+"))
}

pub(super) fn valid_shortcut(shortcut: &str) -> bool {
    let parts: Vec<_> = shortcut.split('+').collect();
    let Some((&key, modifiers)) = parts.split_last() else {
        return false;
    };
    if key.len() != 1
        || !key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return false;
    }
    let mut last = 0;
    for modifier in modifiers {
        let rank = match *modifier {
            "ctrl" => 1,
            "option" => 2,
            "shift" => 3,
            "cmd" => 4,
            _ => return false,
        };
        if rank <= last {
            return false;
        }
        last = rank;
    }
    modifiers
        .iter()
        .any(|m| matches!(*m, "ctrl" | "option" | "cmd"))
}

pub(super) fn reader_shortcut_allowed(shortcut: &str) -> bool {
    if !valid_shortcut(shortcut) {
        return false;
    }
    let parts: Vec<_> = shortcut.split('+').collect();
    let Some((&letter, modifiers)) = parts.split_last() else {
        return false;
    };
    if !letter.bytes().all(|b| b.is_ascii_lowercase()) {
        return false;
    }
    if modifiers.contains(&"cmd") && matches!(letter, "o" | "q") {
        return false;
    }
    !(modifiers.len() == 1
        && modifiers[0] == "cmd"
        && matches!(
            letter,
            "a" | "c" | "f" | "n" | "p" | "s" | "v" | "w" | "x" | "z"
        ))
}

impl ClipboardView {
    fn change_shortcut(
        &mut self,
        kind: Shortcut,
        value: String,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if !valid_shortcut(&value) || (kind == Shortcut::Reader && !reader_shortcut_allowed(&value))
        {
            return Err("That key is reserved for editing or navigation.".into());
        }
        for (other, existing) in [
            (Shortcut::Reader, &self.helper.reader_shortcut),
            (Shortcut::Clipboard, &self.helper.shortcut),
            (Shortcut::ReadAloud, &self.helper.read_aloud_shortcut),
        ] {
            if other != kind && existing == &value {
                return Err("That key is already used by another shortcut.".into());
            }
        }
        match kind {
            Shortcut::Reader => self.helper.set_reader_shortcut(value),
            Shortcut::Clipboard => self.helper.set_shortcut(value),
            Shortcut::ReadAloud => self.helper.set_read_aloud_shortcut(value),
        }
        // Choosing a global shortcut is explicit activation; viewing settings is not.
        self.shortcuts_enabled = true;
        self.helper.start();
        self.preferences_changed(cx);
        cx.notify();
        Ok(())
    }
}

pub struct ClipboardShortcuts {
    clipboard: Entity<ClipboardView>,
    dark: bool,
    recording: Option<Shortcut>,
    warning: String,
    focus: FocusHandle,
}
impl ClipboardShortcuts {
    pub fn new(clipboard: Entity<ClipboardView>, dark: bool, cx: &mut Context<Self>) -> Self {
        cx.observe(&clipboard, |_, _, cx| cx.notify()).detach();
        Self {
            clipboard,
            dark,
            recording: None,
            warning: String::new(),
            focus: cx.focus_handle(),
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            cx.notify();
        }
    }
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }
    pub fn cancel_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording.take().is_some() {
            self.warning.clear();
            cx.notify();
        }
    }
    fn record(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(kind) = self.recording else { return };
        cx.stop_propagation();
        if event.keystroke.key == "escape" {
            self.cancel_recording(cx);
            return;
        }
        let Some(value) = from_keystroke(&event.keystroke) else {
            return;
        };
        match self
            .clipboard
            .update(cx, |view, cx| view.change_shortcut(kind, value, cx))
        {
            Ok(()) => {
                self.recording = None;
                self.warning.clear();
            }
            Err(error) => self.warning = error,
        }
        cx.notify();
    }
}
impl Render for ClipboardShortcuts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let view = self.clipboard.read(cx);
        let cards = [
            (
                Shortcut::Reader,
                "Open Reader",
                "Open Reader from any app, even when the window is closed. ⌘1 works inside Polymath.",
                view.helper.reader_shortcut.clone(),
                view.helper.reader_status.clone(),
            ),
            (
                Shortcut::Clipboard,
                "Clipboard History",
                "Open your saved clips over any app.",
                view.helper.shortcut.clone(),
                String::new(),
            ),
            (
                Shortcut::ReadAloud,
                "Read selection aloud",
                "Select text in Polymath or another app, then press the shortcut. The menu bar keeps it available when the window is closed.",
                view.helper.read_aloud_shortcut.clone(),
                view.helper.read_aloud_status.clone(),
            ),
        ];
        let mut body = components::column().w_full().gap(scaled(12.0));
        for (index, (kind, title, description, shortcut, status)) in cards.into_iter().enumerate() {
            let recording = self.recording == Some(kind);
            let mut card = components::surface(p)
                .child(components::section_header(title, p))
                .child(components::caption(description, p))
                .child(
                    components::row()
                        .child(components::badge(
                            bridge::ClipboardHistory::format_shortcut(&shortcut),
                            p,
                        ))
                        .child(
                            components::button(
                                ("record-global-shortcut", index),
                                if recording {
                                    "Press shortcut…"
                                } else {
                                    "Change"
                                },
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.recording = if this.recording == Some(kind) {
                                        None
                                    } else {
                                        Some(kind)
                                    };
                                    this.warning.clear();
                                    window.focus(&this.focus);
                                    cx.notify();
                                },
                            )),
                        ),
                );
            if recording {
                card = card.child(components::caption(if kind == Shortcut::Reader {
                    "Press modifiers with a letter. Common edit keys are reserved; Esc cancels."
                } else {
                    "Press ⌘, ⌥ or ⌃ with a letter or number, using a different key from the other shortcuts. Esc cancels."
                }, p));
                if !self.warning.is_empty() {
                    card = card.child(div().text_color(p.danger).child(self.warning.clone()));
                }
            }
            if !status.is_empty() {
                card = card.child(components::caption(status, p));
            }
            body = body.child(card);
        }
        body.id("global-shortcut-settings")
            .track_focus(&self.focus)
            .key_context(if self.is_recording() {
                "PolymathShortcutRecording"
            } else {
                "PolymathShortcuts"
            })
            .on_key_down(cx.listener(|this, event, _, cx| this.record(event, cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_gpui_preferences_do_not_grant_global_shortcut_consent() {
        let old = r#"{"enabled":false,"shortcut":"cmd+w","read_aloud_shortcut":"ctrl+option+r","reader_shortcut":"ctrl+r"}"#;
        let mut prefs: ClipboardPreferences = serde_json::from_str(old).unwrap();
        assert!(!prefs.enabled);
        assert!(!prefs.shortcuts_enabled);
        prefs.shortcuts_enabled = true;
        let restored: ClipboardPreferences =
            serde_json::from_value(serde_json::to_value(&prefs).unwrap()).unwrap();
        assert!(restored.shortcuts_enabled);
        assert!(
            !restored.enabled,
            "Global shortcut consent must not enable capture"
        );
    }
    #[test]
    fn global_shortcuts_retain_canonical_modifiers_and_reader_reservations() {
        for good in ["ctrl+r", "ctrl+option+r", "shift+cmd+k", "option+1"] {
            assert!(valid_shortcut(good), "{good}");
        }
        for bad in [
            "r",
            "shift+r",
            "cmd+ctrl+r",
            "ctrl+ctrl+r",
            "cmd+escape",
            "cmd+R",
        ] {
            assert!(!valid_shortcut(bad), "{bad}");
        }
        for reserved in [
            "cmd+w",
            "cmd+q",
            "shift+cmd+q",
            "cmd+o",
            "cmd+s",
            "option+1",
        ] {
            assert!(!reader_shortcut_allowed(reserved), "{reserved}");
        }
        assert!(reader_shortcut_allowed("ctrl+r"));
        assert!(reader_shortcut_allowed("shift+cmd+k"));
    }
}
