//! Bounded idle-time persistence for the separate GPUI Images catalog.
use super::*;
use std::time::{Duration, Instant};

pub(super) struct AutosaveState {
    pub enabled: bool,
    pub pending: bool,
    observed_revision: (u64, u64),
    changed_at: Instant,
    attempted_revision: Option<(u64, u64)>,
    paused: bool,
}
impl Default for AutosaveState {
    fn default() -> Self {
        Self {
            enabled: false,
            pending: false,
            observed_revision: (0, 0),
            changed_at: Instant::now(),
            attempted_revision: None,
            paused: false,
        }
    }
}
impl ImagesView {
    pub(super) fn start_autosave(&mut self, cx: &mut Context<Self>) {
        if !self.editor.is_workspace() || !ImagesEditor::can_persist_workspace() {
            return;
        }
        self.autosave.enabled = true;
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(Duration::from_millis(250)).await;
                if this.update(cx, |this, cx| this.autosave_tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }
    pub(super) fn pause_autosave(&mut self) {
        self.autosave.paused = true;
        self.autosave.pending = false;
        self.autosave.observed_revision = (
            self.editor.session.catalog.revision,
            self.editor.session.presets.generation(),
        );
    }
    fn autosave_tick(&mut self, cx: &mut Context<Self>) {
        if !self.autosave.enabled || self.loading_catalog || self.library_load_error.is_some() {
            return;
        }
        let revision = (
            self.editor.session.catalog.revision,
            self.editor.session.presets.generation(),
        );
        if revision != self.autosave.observed_revision {
            self.autosave.observed_revision = revision;
            self.autosave.changed_at = Instant::now();
            self.autosave.attempted_revision = None;
            self.autosave.paused = false;
            self.autosave.pending = self.editor.dirty();
            cx.notify();
        }
        if self.autosave.paused
            || !self.autosave.pending
            || self.autosave.attempted_revision == Some(revision)
            || self.importing
            || self.processing
            || self.saving
            || self.editor.session.interaction.is_some()
            || self.autosave.changed_at.elapsed() < Duration::from_millis(700)
        {
            return;
        }
        if !self.editor.dirty() {
            self.autosave.pending = false;
            cx.notify();
            return;
        }
        self.autosave.attempted_revision = Some(revision);
        self.autosave.pending = false;
        self.save_adjustments_with_feedback(false, cx);
    }
}
