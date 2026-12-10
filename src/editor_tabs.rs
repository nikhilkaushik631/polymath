//! File tabs for the editing workspaces. Sheets and Slides already own multiple
//! live documents; Writer now uses the upstream multi-document session as well.

use crate::{Polymath, Workspace};
use egui::{RichText, vec2};
use lightcraft_engine::catalog::PhotoId;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Writer(u64),
    Sheets(usize),
    Slides(usize),
    Images(PhotoId),
}

struct Tab {
    target: Target,
    title: String,
    path: Option<String>,
    active: bool,
    dirty: bool,
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
        .to_owned()
}

impl Polymath {
    pub(crate) fn observe_image_tab(&mut self) {
        if self.active == Workspace::Images
            && let Some(id) = self.images.session.active()
            && !self.image_tabs.contains(&id)
        {
            self.image_tabs.push(id);
        }
    }

    fn editor_tabs(&self) -> Vec<Tab> {
        match self.active {
            Workspace::Writer => self
                .writer
                .session
                .documents()
                .into_iter()
                .map(|doc| {
                    let path = doc.path.map(|path| path.to_string_lossy().into_owned());
                    Tab {
                        target: Target::Writer(doc.id),
                        title: path.as_deref().map(name).unwrap_or(doc.title),
                        path,
                        active: doc.active,
                        dirty: self.writer.document_unsaved_in_host(doc.id),
                    }
                })
                .collect(),
            Workspace::Sheets => self
                .sheets
                .session
                .documents()
                .iter()
                .enumerate()
                .map(|(index, doc)| Tab {
                    target: Target::Sheets(index),
                    title: doc.display_title(),
                    path: doc.path.clone(),
                    active: index == self.sheets.session.active_index(),
                    dirty: doc.is_dirty()
                        || (index == self.sheets.session.active_index()
                            && (self.sheets.editor.is_some()
                                || self.sheets.text_box_editor.is_some())),
                })
                .collect(),
            Workspace::Slides => self
                .slides
                .session
                .documents()
                .iter()
                .enumerate()
                .map(|(index, doc)| Tab {
                    target: Target::Slides(index),
                    title: doc
                        .path
                        .as_deref()
                        .map(name)
                        .unwrap_or_else(|| doc.title.clone()),
                    path: doc.path.clone(),
                    active: Some(index) == self.slides.session.active_index(),
                    dirty: doc.is_dirty(),
                })
                .collect(),
            Workspace::Images => self
                .image_tabs
                .iter()
                .filter_map(|id| {
                    let photo = self.images.session.catalog.photo(*id)?;
                    let path = match &photo.source {
                        lightcraft_engine::catalog::Source::File { path } => Some(path.clone()),
                        lightcraft_engine::catalog::Source::Demo { .. } => None,
                    };
                    Some(Tab {
                        target: Target::Images(*id),
                        title: photo.file_name.clone(),
                        path,
                        active: self.images.session.active() == Some(*id),
                        dirty: false,
                    })
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn editor_tabs_json(&self) -> Value {
        json!({
            "workspace": self.active,
            "tabs": self.editor_tabs().into_iter().map(|tab| json!({
                "title": tab.title,
                "path": tab.path,
                "active": tab.active,
                "dirty": tab.dirty,
            })).collect::<Vec<_>>(),
        })
    }

    pub(crate) fn select_editor_tab_path(&mut self, path: &str) -> bool {
        let Some(target) = self
            .editor_tabs()
            .into_iter()
            .find(|tab| tab.path.as_deref() == Some(path))
            .map(|tab| tab.target)
        else {
            return false;
        };
        self.select_editor_tab(target);
        true
    }

    pub(crate) fn close_editor_tab_path(&mut self, path: &str) -> bool {
        let Some(tab) = self
            .editor_tabs()
            .into_iter()
            .find(|tab| tab.path.as_deref() == Some(path))
        else {
            return false;
        };
        if tab.dirty {
            return false;
        }
        self.close_editor_tab(tab.target, false);
        true
    }

    fn select_editor_tab(&mut self, target: Target) {
        match target {
            Target::Writer(id) => {
                if let Err(error) = self.writer.run("view.switchWindows", json!({"id": id})) {
                    self.notice = Some(error);
                }
            }
            Target::Sheets(index) => self.sheets.session.set_active(index),
            Target::Slides(index) => self.slides.session.set_active(index),
            Target::Images(id) => {
                if self.images.session.catalog.photo(id).is_some() {
                    self.images.session.selection = lightcraft_engine::Selection::single(id);
                    self.images.ui.view = lightcraft_ui_egui::state::ViewMode::Detail;
                }
            }
        }
    }

    fn close_editor_tab(&mut self, target: Target, discard_changes: bool) {
        match target {
            Target::Writer(id) => {
                if let Err(error) = self.writer.close_document_in_host(id, discard_changes) {
                    self.notice = Some(error);
                }
            }
            Target::Sheets(index) => {
                if self
                    .sheets
                    .session
                    .documents()
                    .get(index)
                    .is_some_and(|doc| discard_changes || !doc.is_dirty())
                {
                    self.sheets.session.close_document(index);
                }
            }
            Target::Slides(index) => {
                if self
                    .slides
                    .session
                    .documents()
                    .get(index)
                    .is_some_and(|doc| discard_changes || !doc.is_dirty())
                {
                    self.slides.session.close_document(index);
                }
            }
            Target::Images(id) => {
                self.image_tabs.retain(|tab| *tab != id);
                if self.images.session.active() == Some(id) {
                    if let Some(next) = self.image_tabs.last().copied() {
                        self.images.session.selection = lightcraft_engine::Selection::single(next);
                    } else {
                        self.images.session.selection = Default::default();
                        self.images.ui.view = lightcraft_ui_egui::state::ViewMode::PhotoGrid;
                    }
                }
            }
        }
    }

    pub(crate) fn open_writer_tab(
        &mut self,
        path: &str,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        let existing = self
            .writer
            .session
            .documents()
            .into_iter()
            .find(|doc| doc.path.as_deref() == Some(Path::new(path)));
        if let Some(doc) = existing {
            self.writer
                .run("view.switchWindows", json!({"id": doc.id}))?;
        } else {
            self.writer.run("file.open", json!({"path": path}))?;
        }
        self.writer.ui.backstage = false;
        self.activate(Workspace::Writer, ctx);
        Ok(())
    }

    pub(crate) fn editor_tabs_ui(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        if self.active == Workspace::Images && self.image_tools_are_visible() {
            return;
        }
        self.observe_image_tab();
        let tabs = self.editor_tabs();
        if !matches!(
            self.active,
            Workspace::Writer | Workspace::Sheets | Workspace::Slides | Workspace::Images
        ) {
            return;
        }
        let chrome = crate::ui_kit::chrome(self.dark);
        let accent = self.active.accent(self.dark);
        let reveal_active = ui.ctx().data_mut(|data| {
            let key = egui::Id::new("polymath-editor-visible-tab");
            let current = (
                self.active,
                tabs.iter().position(|tab| tab.active),
                tabs.len(),
                ui.available_width().round() as i32,
            );
            let previous = data.get_temp::<(Workspace, Option<usize>, usize, i32)>(key);
            data.insert_temp(key, current);
            previous != Some(current)
        });
        let mut selected = None;
        let mut closed = None;
        let mut open = false;
        egui::Panel::top("polymath-editor-tabs")
            .exact_size(if crate::mobile::enabled(ui.ctx()) {
                58.0
            } else {
                38.0
            })
            .frame(
                egui::Frame::NONE
                    .fill(chrome.canvas)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                let items: Vec<_> = tabs
                    .iter()
                    .map(|tab| crate::ui_kit::FileTab {
                        title: &tab.title,
                        tooltip: tab.path.as_deref().unwrap_or(&tab.title),
                        icon: egui::Image::new(self.active.icon())
                            .fit_to_exact_size(vec2(14.0, 14.0))
                            .tint(if tab.active { accent } else { chrome.muted }),
                        active: tab.active,
                        dirty: tab.dirty,
                        dark: self.dark,
                        accent,
                    })
                    .collect();
                let response = crate::ui_kit::file_tab_strip(
                    ui,
                    "editor-open-files",
                    &items,
                    reveal_active,
                    self.dark,
                );
                selected = response.selected.map(|index| tabs[index].target);
                closed = response.closed.map(|index| {
                    let tab = &tabs[index];
                    (tab.target, tab.title.clone(), tab.dirty)
                });
                open = response.open;
            });
        if let Some(target) = selected {
            self.select_editor_tab(target);
        }
        if let Some((target, title, dirty)) = closed {
            if dirty {
                self.pending_editor_close = Some((target, title));
            } else {
                self.close_editor_tab(target, false);
            }
        }
        if open {
            self.pick_for_editor(frame, &ui.ctx().clone());
        }
        if let Some((target, title)) = self.pending_editor_close.clone() {
            if crate::mobile::enabled(ui.ctx()) {
                let mut discard = false;
                let mut keep = false;
                let dismissed = crate::ui_kit::mobile_action_sheet(
                    ui.ctx(),
                    egui::Id::new("phone-unsaved-file"),
                    "Unsaved changes",
                    Some(&title),
                    self.dark,
                    |ui| {
                        ui.label(
                            "Save this file in the editor before closing, or discard its changes.",
                        );
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Keep editing",
                            "pencil",
                            None,
                            false,
                            self.dark,
                        )
                        .clicked()
                        {
                            keep = true;
                        }
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Discard and close",
                            "x",
                            Some("Unsaved changes will be lost"),
                            false,
                            self.dark,
                        )
                        .clicked()
                        {
                            discard = true;
                        }
                    },
                );
                if discard {
                    self.close_editor_tab(target, true);
                }
                if dismissed || keep || discard {
                    self.pending_editor_close = None;
                }
                return;
            }
            let mut discard = false;
            let mut cancel = ui.ctx().input(|input| input.key_pressed(egui::Key::Escape));
            egui::Modal::new(egui::Id::new("polymath-close-editor-file"))
                .frame(crate::ui_kit::modal_frame(self.dark))
                .show(ui.ctx(), |ui| {
                    ui.set_width(
                        390.0_f32.min((ui.ctx().content_rect().width() - 64.0).max(160.0)),
                    );
                    ui.label(RichText::new("Unsaved changes").size(18.0).strong());
                    ui.add_space(5.0);
                    ui.label(format!(
                        "Save {title} in the editor before closing, or discard its changes."
                    ));
                    ui.add_space(15.0);
                    ui.with_layout(
                        if polymath_mobile_ui::enabled(ui.ctx()) {
                            egui::Layout::top_down_justified(egui::Align::Min)
                        } else {
                            egui::Layout::right_to_left(egui::Align::Center)
                        },
                        |ui| {
                            polymath_mobile_ui::apply_control_style(ui);
                            if ui.button("Discard and close").clicked() {
                                discard = true;
                            }
                            if ui.button("Keep editing").clicked() {
                                cancel = true;
                            }
                        },
                    );
                });
            if discard {
                self.close_editor_tab(target, true);
                self.pending_editor_close = None;
            } else if cancel {
                self.pending_editor_close = None;
            }
        }
    }

    pub(crate) fn open_tabs_snapshot(&self) -> crate::storage::OpenTabs {
        let reader = self.reader_tabs();
        let writer = self
            .writer
            .session
            .documents()
            .into_iter()
            .filter_map(|doc| doc.path.map(|path| path.to_string_lossy().into_owned()))
            .collect();
        let sheets = self
            .sheets
            .session
            .documents()
            .iter()
            .filter_map(|doc| doc.path.clone())
            .collect();
        let slides = self
            .slides
            .session
            .documents()
            .iter()
            .filter_map(|doc| doc.path.clone())
            .collect();
        crate::storage::OpenTabs {
            workspace: self.active,
            reader: reader.iter().filter_map(|tab| tab.path.clone()).collect(),
            reader_active: reader
                .iter()
                .find(|tab| tab.active)
                .and_then(|tab| tab.path.clone()),
            writer,
            writer_active: self
                .writer
                .session
                .path
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned()),
            sheets,
            sheets_active: self
                .sheets
                .session
                .active()
                .and_then(|doc| doc.path.clone()),
            slides,
            slides_active: self
                .slides
                .session
                .active()
                .and_then(|doc| doc.path.clone()),
            images: self.image_tabs.iter().map(|id| id.0).collect(),
            images_active: self.images.session.active().map(|id| id.0),
        }
    }

    pub(crate) fn restore_open_tabs(&mut self, ctx: &egui::Context) {
        let saved = std::mem::take(&mut self.open_tabs_to_restore);
        self.restore_reader_tabs(saved.reader, saved.reader_active.as_deref(), ctx);
        for path in &saved.writer {
            if Path::new(path).is_file()
                && let Err(error) = self.open_writer_tab(path, ctx)
            {
                eprintln!("Could not restore Writer tab {}: {error}", path);
            }
        }
        if let Some(path) = saved.writer_active.as_deref()
            && let Some(doc) = self
                .writer
                .session
                .documents()
                .into_iter()
                .find(|doc| doc.path.as_deref() == Some(Path::new(path)))
        {
            self.select_editor_tab(Target::Writer(doc.id));
        }
        for path in &saved.sheets {
            if Path::new(path).is_file()
                && !self
                    .sheets
                    .session
                    .documents()
                    .iter()
                    .any(|doc| doc.path.as_deref() == Some(path))
            {
                self.sheets.open_path(path);
            }
        }
        if let Some(path) = saved.sheets_active.as_deref()
            && let Some(index) = self
                .sheets
                .session
                .documents()
                .iter()
                .position(|doc| doc.path.as_deref() == Some(path))
        {
            self.sheets.session.set_active(index);
        }
        for path in &saved.slides {
            if Path::new(path).is_file()
                && !self
                    .slides
                    .session
                    .documents()
                    .iter()
                    .any(|doc| doc.path.as_deref() == Some(path))
                && let Err(error) = self.slides.open_path(path)
            {
                eprintln!("Could not restore Slides tab {}: {error}", path);
            }
        }
        if let Some(path) = saved.slides_active.as_deref()
            && let Some(index) = self
                .slides
                .session
                .documents()
                .iter()
                .position(|doc| doc.path.as_deref() == Some(path))
        {
            self.slides.session.set_active(index);
        }
        self.image_tabs = saved
            .images
            .into_iter()
            .map(PhotoId)
            .filter(|id| self.images.session.catalog.photo(*id).is_some())
            .collect();
        if let Some(id) = saved.images_active.map(PhotoId)
            && self.image_tabs.contains(&id)
        {
            self.images.session.selection = lightcraft_engine::Selection::single(id);
            self.images.ui.view = lightcraft_ui_egui::state::ViewMode::Detail;
        }
        if self.active != saved.workspace {
            self.activate(saved.workspace, ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_tabs_preserve_independent_documents_and_undo() {
        let ctx = egui::Context::default();
        crate::services::install_runtime(&ctx).unwrap();
        let mut app = Polymath::new(
            &ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        );
        app.activate(Workspace::Writer, &ctx);
        app.writer
            .run("text.insert", json!({"text": "First unsaved draft"}))
            .unwrap();
        let first = app.writer.session.document_id();
        let first_undo = app.writer.session.undo_depth();
        app.writer.run("file.new", json!({})).unwrap();
        let second = app.writer.session.document_id();
        assert_ne!(first, second);
        app.writer
            .run("text.insert", json!({"text": "Second draft"}))
            .unwrap();
        assert_eq!(app.editor_tabs().len(), 2);
        assert_eq!(app.editor_tabs().iter().filter(|tab| tab.active).count(), 1);

        app.select_editor_tab(Target::Writer(first));
        assert_eq!(app.writer.session.word_count(), 3);
        assert_eq!(app.writer.session.undo_depth(), first_undo);
        app.select_editor_tab(Target::Writer(second));
        assert_eq!(app.writer.session.word_count(), 2);
        app.writer.run("edit.undo", json!({})).unwrap();
        assert_eq!(app.writer.session.word_count(), 0);
        app.select_editor_tab(Target::Writer(first));
        assert_eq!(app.writer.session.word_count(), 3);
        assert_eq!(app.writer.session.undo_depth(), first_undo);

        // Closing a background document must not replace the active draft or its history.
        app.close_editor_tab(Target::Writer(second), true);
        assert_eq!(app.writer.session.document_id(), first);
        assert_eq!(app.editor_tabs().len(), 1);
        app.writer.run("edit.undo", json!({})).unwrap();
        assert_eq!(app.writer.session.word_count(), 0);
    }

    #[test]
    fn dirty_writer_tab_stays_open_until_discard_is_explicit() {
        let ctx = egui::Context::default();
        crate::services::install_runtime(&ctx).unwrap();
        let mut app = Polymath::new(
            &ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        );
        let path = std::path::PathBuf::from("/tmp/polymath-unsaved-note.md");
        app.writer.session.path = Some(path.clone());
        app.writer.session.dirty = true;
        app.activate(Workspace::Writer, &ctx);

        assert!(!app.close_editor_tab_path(path.to_str().unwrap()));
        assert!(app.writer.session.dirty);
        assert_eq!(app.editor_tabs().len(), 1);

        let discarded = app.writer.session.document_id();
        app.close_editor_tab(Target::Writer(discarded), true);
        assert!(!app.writer.session.is_open(discarded));
        assert!(app.writer.session.path.is_none());
        assert!(!app.writer.session.dirty);
        assert_eq!(
            app.editor_tabs().len(),
            1,
            "Writer leaves a fresh blank document"
        );
    }
}
