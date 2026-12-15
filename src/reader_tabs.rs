//! One visible tab strip for every file opened in Reader. PDF documents retain the Reader
//! engine's save and recovery path; read-only previews keep their live viewer state in memory.

use crate::{
    Polymath, Workspace, archive_view, epub_view, home_fonts, image_view, media_view, source_view,
};
use eframe::App as _;
use egui::{Align, Color32, Layout, RichText, Stroke, vec2};
use pdfcraft_engine::DocId;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabId {
    Pdf(DocId),
    Preview(u64),
    Restored(u64),
}

#[cfg(all(test, target_os = "macos"))]
#[allow(clippy::expect_used)]
mod html_split_tests {
    use super::*;

    #[test]
    fn html_preview_closes_split_without_closing_either_file() {
        let ctx = egui::Context::default();
        crate::services::install_runtime(&ctx).expect("test runtime");
        let mut app = Polymath::new(&ctx, Default::default());
        let dir = std::env::temp_dir().join(format!("polymath-html-split-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("fixture directory");
        let html = dir.join("slides.html");
        let note = dir.join("notes.txt");
        std::fs::write(&html, "<html><body><h1>Synthetic slides</h1></body></html>")
            .expect("HTML fixture");
        std::fs::write(&note, "Synthetic comparison notes").expect("text fixture");
        app.open_in_reader(&html.to_string_lossy(), &ctx)
            .expect("HTML tab");
        let html_id = app.active_reader_tab().expect("HTML tab id");
        app.open_in_reader(&note.to_string_lossy(), &ctx)
            .expect("notes tab");
        let note_id = app.active_reader_tab().expect("notes tab id");
        assert!(app.select_reader_tab(html_id, &ctx));
        assert!(app.set_reader_secondary_tab(Some(note_id), &ctx));
        let source = app.source.as_mut().expect("active source");
        source.html.as_mut().expect("HTML state").open(&source.path);
        app.close_split_for_html_preview(&ctx);
        assert!(app.reader_secondary_tab.is_none());
        assert_eq!(app.reader_tabs().len(), 2);
        assert_eq!(app.active_reader_tab(), Some(html_id));
        assert!(!app.set_reader_secondary_tab(Some(note_id), &ctx));
        app.source
            .as_mut()
            .expect("source")
            .html
            .as_mut()
            .expect("HTML")
            .preview = false;
        assert!(app.set_reader_secondary_tab(Some(note_id), &ctx));
        let state = app
            .source
            .as_mut()
            .expect("source")
            .html
            .as_mut()
            .expect("HTML");
        state.preview = true;
        state.presenting = true;
        assert!(app.select_reader_tab(note_id, &ctx));
        assert!(app.select_reader_tab(html_id, &ctx));
        let state = app
            .source
            .as_ref()
            .expect("returned source")
            .html
            .as_ref()
            .expect("HTML");
        assert!(
            state.preview,
            "tab switches retain the preview and slide position"
        );
        assert!(
            !state.presenting,
            "returning to a tab must not restart its presentation"
        );
        assert!(state.document.is_some());
        assert_eq!(
            std::fs::read_to_string(&note).expect("original notes"),
            "Synthetic comparison notes"
        );
        std::fs::remove_dir_all(dir).expect("fixture cleanup");
    }
}

impl TabId {
    pub(crate) fn key(self) -> String {
        match self {
            Self::Pdf(id) => format!("pdf:{}", id.0),
            Self::Preview(id) => format!("preview:{id}"),
            Self::Restored(id) => format!("restored:{id}"),
        }
    }

    pub(crate) fn parse(key: &str) -> Option<Self> {
        let (kind, id) = key.split_once(':')?;
        let id = id.parse::<u64>().ok()?;
        match kind {
            "pdf" => Some(Self::Pdf(DocId(id))),
            "preview" => Some(Self::Preview(id)),
            "restored" => Some(Self::Restored(id)),
            _ => None,
        }
    }
}

pub(crate) enum Preview {
    Source(source_view::SourceFile),
    Media(media_view::MediaView),
    Image(image_view::ImageView),
    Archive(archive_view::ArchiveView),
    Epub(epub_view::EpubView),
}

impl Preview {
    fn path(&self) -> &str {
        match self {
            Self::Source(file) => &file.path,
            Self::Media(file) => &file.path,
            Self::Image(file) => &file.path,
            Self::Archive(file) => &file.path,
            Self::Epub(file) => &file.path,
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Self::Source(_) => "Source",
            Self::Media(_) => "Media",
            Self::Image(_) => "Image",
            Self::Archive(_) => "Archive",
            Self::Epub(_) => "EPUB",
        }
    }
}

pub(crate) struct PreviewSlot {
    pub(crate) id: u64,
    pub(crate) preview: Preview,
}

pub(crate) struct RestoredTab {
    pub(crate) id: u64,
    pub(crate) path: String,
}

#[derive(Clone)]
pub(crate) struct TabInfo {
    pub id: TabId,
    pub title: String,
    pub kind: &'static str,
    pub path: Option<String>,
    pub active: bool,
    pub dirty: bool,
}

impl TabInfo {
    fn json(&self) -> Value {
        json!({"id":self.id.key(),"title":self.title,"kind":self.kind,"path":self.path,"active":self.active,"dirty":self.dirty})
    }
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(path)
        .to_owned()
}

fn compact_tab_title(title: &str) -> String {
    const MAX_CHARS: usize = 36;
    let title: String = title
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    if title.chars().count() <= MAX_CHARS {
        return title;
    }
    let suffix = Path::new(&title)
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| extension.chars().count() <= 7)
        .map(|extension| format!(".{extension}"))
        .unwrap_or_default();
    let prefix_len = MAX_CHARS.saturating_sub(suffix.chars().count() + 1);
    format!(
        "{}…{suffix}",
        title.chars().take(prefix_len).collect::<String>()
    )
}

impl Polymath {
    fn active_preview_path(&self) -> Option<&str> {
        self.source
            .as_ref()
            .map(|file| file.path.as_str())
            .or_else(|| self.media.as_ref().map(|file| file.path.as_str()))
            .or_else(|| self.image_preview.as_ref().map(|file| file.path.as_str()))
            .or_else(|| self.archive_preview.as_ref().map(|file| file.path.as_str()))
            .or_else(|| self.epub_preview.as_ref().map(|file| file.path.as_str()))
    }

    pub(crate) fn active_reader_tab(&self) -> Option<TabId> {
        if self.active_preview_path().is_some() {
            return self.active_preview_id.map(TabId::Preview);
        }
        self.reader.active_ids().map(|(_, id)| TabId::Pdf(id))
    }

    fn take_active_preview(&mut self, ctx: &egui::Context) -> Option<PreviewSlot> {
        let id = self.active_preview_id.take()?;
        let preview = if let Some(mut file) = self.source.take() {
            if let Some(state) = &mut file.html {
                state.end_show();
            }
            self.html_viewer.hide();
            Preview::Source(file)
        } else if let Some(mut file) = self.media.take() {
            file.pause();
            if file.fullscreen {
                let _ = file.set_fullscreen(ctx, false);
            }
            Preview::Media(file)
        } else if let Some(mut file) = self.image_preview.take() {
            if file.fullscreen {
                file.set_fullscreen(ctx, false);
            }
            Preview::Image(file)
        } else if let Some(mut file) = self.epub_preview.take() {
            if file.fullscreen {
                file.set_fullscreen(ctx, false);
            }
            Preview::Epub(file)
        } else if let Some(file) = self.archive_preview.take() {
            Preview::Archive(file)
        } else {
            return None;
        };
        Some(PreviewSlot { id, preview })
    }

    pub(crate) fn stash_reader_preview(&mut self, ctx: &egui::Context) {
        if let Some(slot) = self.take_active_preview(ctx) {
            self.inactive_reader_previews.push(slot);
        }
    }

    fn activate_preview_slot(&mut self, slot: PreviewSlot, ctx: &egui::Context) {
        self.active_preview_id = Some(slot.id);
        match slot.preview {
            Preview::Source(file) => self.source = Some(file),
            Preview::Media(file) => self.media = Some(file),
            Preview::Image(file) => self.image_preview = Some(file),
            Preview::Archive(file) => self.archive_preview = Some(file),
            Preview::Epub(file) => self.epub_preview = Some(file),
        }
        if self.active == Workspace::Reader {
            home_fonts::install(ctx);
            self.home_theme(ctx);
        } else {
            self.activate(Workspace::Reader, ctx);
        }
        if matches!(self.reader_secondary_tab, Some(TabId::Pdf(_))) {
            self.reader.activate_in_host(ctx);
        }
        ctx.request_repaint();
    }

    pub(crate) fn open_reader_preview(&mut self, preview: Preview, ctx: &egui::Context) {
        let path = preview.path().to_owned();
        if let Some(id) = self.find_reader_tab_by_path(&path) {
            let _ = self.select_reader_tab(id, ctx);
            return;
        }
        self.stash_reader_preview(ctx);
        let id = self.next_reader_preview_id;
        self.next_reader_preview_id = self.next_reader_preview_id.saturating_add(1);
        self.reader_tab_order.push(TabId::Preview(id));
        self.activate_preview_slot(PreviewSlot { id, preview }, ctx);
    }

    pub(crate) fn find_reader_tab_by_path(&self, path: &str) -> Option<TabId> {
        if let Some(tab) = self
            .restored_reader_tabs
            .iter()
            .find(|tab| tab.path == path)
        {
            return Some(TabId::Restored(tab.id));
        }
        if self.active_preview_path() == Some(path) {
            return self.active_preview_id.map(TabId::Preview);
        }
        if let Some(slot) = self
            .inactive_reader_previews
            .iter()
            .find(|slot| slot.preview.path() == path)
        {
            return Some(TabId::Preview(slot.id));
        }
        self.reader.views.iter().find_map(|view| {
            let doc = self.reader.session.get(view.id)?;
            let open_path = self
                .office_previews
                .get(&view.id)
                .map(String::as_str)
                .or(doc.path.as_deref());
            (open_path == Some(path)).then_some(TabId::Pdf(view.id))
        })
    }

    pub(crate) fn select_reader_path(&mut self, path: &str, ctx: &egui::Context) -> bool {
        self.find_reader_tab_by_path(path)
            .is_some_and(|id| self.select_reader_tab(id, ctx))
    }

    pub(crate) fn select_reader_tab(&mut self, id: TabId, ctx: &egui::Context) -> bool {
        let previous_primary = self.active_reader_tab();
        let swap_split = self.reader_secondary_tab == Some(id);
        match id {
            TabId::Restored(id) => {
                let Some(index) = self
                    .restored_reader_tabs
                    .iter()
                    .position(|tab| tab.id == id)
                else {
                    return false;
                };
                let path = self.restored_reader_tabs.remove(index).path;
                let order = self
                    .reader_tab_order
                    .iter()
                    .position(|tab| *tab == TabId::Restored(id))
                    .unwrap_or(self.reader_tab_order.len());
                self.reader_tab_order
                    .retain(|tab| *tab != TabId::Restored(id));
                match self.open_in_reader(&path, ctx) {
                    Ok(_) => {
                        if let Some(opened) = self.find_reader_tab_by_path(&path) {
                            self.reader_tab_order.retain(|tab| *tab != opened);
                            self.reader_tab_order
                                .insert(order.min(self.reader_tab_order.len()), opened);
                        }
                    }
                    Err(error) => self.notice = Some(error),
                }
                ctx.request_repaint();
                return true;
            }
            TabId::Pdf(id) => {
                let Some(index) = self.reader.views.iter().position(|view| view.id == id) else {
                    return false;
                };
                self.stash_reader_preview(ctx);
                self.reader.active = Some(index);
                if self.active == Workspace::Reader {
                    self.reader.activate_in_host(ctx);
                } else {
                    self.activate(Workspace::Reader, ctx);
                }
            }
            TabId::Preview(id) => {
                if self.active_preview_id == Some(id) {
                    if self.active != Workspace::Reader {
                        self.activate(Workspace::Reader, ctx);
                    }
                    return true;
                }
                let Some(index) = self
                    .inactive_reader_previews
                    .iter()
                    .position(|slot| slot.id == id)
                else {
                    return false;
                };
                self.stash_reader_preview(ctx);
                let slot = self.inactive_reader_previews.remove(index);
                self.activate_preview_slot(slot, ctx);
            }
        }
        if swap_split {
            self.reader_secondary_tab = previous_primary.filter(|previous| *previous != id);
        }
        ctx.request_repaint();
        true
    }

    pub(crate) fn set_reader_secondary_tab(
        &mut self,
        id: Option<TabId>,
        ctx: &egui::Context,
    ) -> bool {
        self.sync_reader_tabs();
        if id.is_some()
            && self
                .source
                .as_ref()
                .is_some_and(source_view::SourceFile::html_previewing)
        {
            return false;
        }
        if let Some(id) = id
            && (matches!(id, TabId::Restored(_))
                || Some(id) == self.active_reader_tab()
                || !self.reader_tab_order.contains(&id))
        {
            return false;
        }
        self.reader_secondary_tab = id;
        ctx.request_repaint();
        true
    }

    /// Native HTML occupies one reading canvas; keep both tabs when entering preview.
    fn close_split_for_html_preview(&mut self, ctx: &egui::Context) {
        if self.reader_secondary_tab.is_some()
            && self
                .source
                .as_ref()
                .is_some_and(source_view::SourceFile::html_previewing)
        {
            self.reader_secondary_tab = None;
            ctx.request_repaint();
        }
    }

    pub(crate) fn sync_reader_tabs(&mut self) {
        let mut live: Vec<TabId> = self
            .reader
            .views
            .iter()
            .map(|view| TabId::Pdf(view.id))
            .collect();
        live.extend(
            self.inactive_reader_previews
                .iter()
                .map(|slot| TabId::Preview(slot.id)),
        );
        if let Some(id) = self.active_preview_id {
            live.push(TabId::Preview(id));
        }
        live.extend(
            self.restored_reader_tabs
                .iter()
                .map(|tab| TabId::Restored(tab.id)),
        );
        self.reader_tab_order.retain(|id| live.contains(id));
        if self
            .reader_secondary_tab
            .is_some_and(|id| !live.contains(&id) || Some(id) == self.active_reader_tab())
        {
            self.reader_secondary_tab = None;
        }
        for id in live {
            if !self.reader_tab_order.contains(&id) {
                self.reader_tab_order.push(id);
            }
        }
        self.office_previews
            .retain(|id, _| self.reader.views.iter().any(|view| view.id == *id));
        self.latex_previews
            .retain(|id, _| self.reader.views.iter().any(|view| view.id == *id));
    }

    pub(crate) fn reader_tabs(&self) -> Vec<TabInfo> {
        let active = self.active_reader_tab();
        self.reader_tab_order
            .iter()
            .filter_map(|id| match id {
                TabId::Pdf(id) => {
                    let doc = self.reader.session.get(*id)?;
                    let path = self
                        .office_previews
                        .get(id)
                        .cloned()
                        .or_else(|| doc.path.clone());
                    let title = path
                        .as_deref()
                        .map(file_name)
                        .unwrap_or_else(|| doc.display_name());
                    Some(TabInfo {
                        id: TabId::Pdf(*id),
                        title,
                        kind: if self.latex_previews.contains_key(id) {
                            "LaTeX PDF"
                        } else if self.office_previews.contains_key(id) {
                            "Preview"
                        } else {
                            "PDF"
                        },
                        path,
                        active: active == Some(TabId::Pdf(*id)),
                        dirty: doc.dirty,
                    })
                }
                TabId::Preview(id) => {
                    let (path, kind) = if self.active_preview_id == Some(*id) {
                        if let Some(file) = &self.source {
                            (file.path.as_str(), "Source")
                        } else if let Some(file) = &self.media {
                            (file.path.as_str(), "Media")
                        } else if let Some(file) = &self.image_preview {
                            (file.path.as_str(), "Image")
                        } else if let Some(file) = &self.epub_preview {
                            (file.path.as_str(), "EPUB")
                        } else if let Some(file) = &self.archive_preview {
                            (file.path.as_str(), "Archive")
                        } else {
                            return None;
                        }
                    } else {
                        let slot = self
                            .inactive_reader_previews
                            .iter()
                            .find(|slot| slot.id == *id)?;
                        (slot.preview.path(), slot.preview.kind())
                    };
                    Some(TabInfo {
                        id: TabId::Preview(*id),
                        title: file_name(path),
                        kind,
                        path: Some(path.to_owned()),
                        active: active == Some(TabId::Preview(*id)),
                        dirty: false,
                    })
                }
                TabId::Restored(id) => {
                    let path = self
                        .restored_reader_tabs
                        .iter()
                        .find(|tab| tab.id == *id)?
                        .path
                        .clone();
                    Some(TabInfo {
                        id: TabId::Restored(*id),
                        title: file_name(&path),
                        kind: "Preview",
                        path: Some(path),
                        active: false,
                        dirty: false,
                    })
                }
            })
            .collect()
    }

    pub(crate) fn reader_tabs_json(&self) -> Value {
        json!({"tabs":self.reader_tabs().iter().map(TabInfo::json).collect::<Vec<_>>(),"active":self.active_reader_tab().map(TabId::key),"secondary":self.reader_secondary_tab.map(TabId::key)})
    }

    pub(crate) fn restore_reader_tabs(
        &mut self,
        paths: Vec<String>,
        selected: Option<&str>,
        ctx: &egui::Context,
    ) {
        for path in paths {
            if !Path::new(&path).is_file() || self.find_reader_tab_by_path(&path).is_some() {
                continue;
            }
            let id = self.next_reader_preview_id;
            self.next_reader_preview_id = self.next_reader_preview_id.saturating_add(1);
            self.restored_reader_tabs.push(RestoredTab { id, path });
            self.reader_tab_order.push(TabId::Restored(id));
        }
        if let Some(path) = selected
            && let Some(id) = self.find_reader_tab_by_path(path)
        {
            let _ = self.select_reader_tab(id, ctx);
            // Restoring a session is not an explicit request to start sound.
            if let Some(media) = &mut self.media {
                media.pause();
            }
        }
    }

    /// A confirmed save/discard can close the last PDF while preview tabs are still open.
    /// Keep one of those tabs in view when the PDF save prompt has finished.
    pub(crate) fn ensure_reader_tab(&mut self, ctx: &egui::Context) {
        self.sync_reader_tabs();
        if self.active_reader_tab().is_none()
            && !self.reader.close_pending()
            && !self.reader.open_pending()
        {
            if let Some(id) = self.reader_tab_order.first().copied() {
                let _ = self.select_reader_tab(id, ctx);
            }
        }
    }

    pub(crate) fn close_reader_tab(&mut self, id: TabId, ctx: &egui::Context) -> bool {
        self.sync_reader_tabs();
        let next = self
            .reader_tab_order
            .iter()
            .position(|tab| *tab == id)
            .and_then(|index| {
                self.reader_tab_order
                    .get(index + 1)
                    .or_else(|| {
                        index
                            .checked_sub(1)
                            .and_then(|previous| self.reader_tab_order.get(previous))
                    })
                    .copied()
            });
        match id {
            TabId::Restored(id) => {
                self.restored_reader_tabs.retain(|tab| tab.id != id);
                self.reader_tab_order
                    .retain(|tab| *tab != TabId::Restored(id));
            }
            TabId::Pdf(id) => {
                let Some(index) = self.reader.views.iter().position(|view| view.id == id) else {
                    return false;
                };
                let _ = self.select_reader_tab(TabId::Pdf(id), ctx);
                self.reader.request_close_tab(ctx, index);
                if !self.reader.close_pending() {
                    if let Some(next) = next.filter(|next| *next != TabId::Pdf(id)) {
                        let _ = self.select_reader_tab(next, ctx);
                    }
                }
            }
            TabId::Preview(id) => {
                if self.active_preview_id == Some(id) {
                    let _ = self.take_active_preview(ctx);
                    self.reader_tab_order
                        .retain(|tab| *tab != TabId::Preview(id));
                    if let Some(next) = next.filter(|next| *next != TabId::Preview(id)) {
                        let _ = self.select_reader_tab(next, ctx);
                    } else if self.active == Workspace::Reader {
                        home_fonts::install(ctx);
                        self.home_theme(ctx);
                    }
                } else if let Some(index) = self
                    .inactive_reader_previews
                    .iter()
                    .position(|slot| slot.id == id)
                {
                    self.inactive_reader_previews.remove(index);
                    self.reader_tab_order
                        .retain(|tab| *tab != TabId::Preview(id));
                } else {
                    return false;
                }
            }
        }
        self.sync_reader_tabs();
        ctx.request_repaint();
        true
    }

    pub(crate) fn reader_split_ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.close_split_for_html_preview(ui.ctx());
        let Some(secondary) = self.reader_secondary_tab else {
            self.reader_content_ui(ui, frame);
            return;
        };
        let tabs = self.reader_tabs();
        let primary = self.active_reader_tab();
        let chrome = crate::ui_kit::chrome(self.dark);
        let accent = Workspace::Reader.accent(self.dark);
        let available = ui.available_width();
        let max_width = (available - 280.0).max(280.0);
        let mut selected = None;
        let mut close_split = false;
        let mut edit_image = None;
        let mut expand_secondary = false;
        let mut read_request = None;
        let mut activate_html_preview = false;

        egui::Panel::right("polymath-reader-split")
            .resizable(true)
            .default_size((available * 0.5).clamp(280.0, max_width))
            .size_range(280.0..=max_width)
            .frame(
                egui::Frame::NONE
                    .fill(chrome.canvas)
                    .stroke(Stroke::new(1.0, chrome.line)),
            )
            .show(ui, |ui| {
                egui::Frame::NONE
                    .fill(chrome.surface)
                    .inner_margin(egui::Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), 24.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new("SIDE BY SIDE")
                                        .size(10.0)
                                        .strong()
                                        .color(chrome.muted),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let close = ui.add(
                                        egui::Button::image(crate::icons::image(
                                            "x",
                                            15.0,
                                            chrome.muted,
                                        ))
                                        .frame(false),
                                    );
                                    close_split = close.on_hover_text("Close split view").clicked();
                                });
                            },
                        );
                        egui::ScrollArea::horizontal()
                            .id_salt("reader-secondary-tabs")
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for tab in tabs.iter().filter(|tab| Some(tab.id) != primary) {
                                        let active = tab.id == secondary;
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(compact_tab_title(&tab.title))
                                                        .size(11.5)
                                                        .color(if active {
                                                            accent
                                                        } else {
                                                            chrome.muted
                                                        }),
                                                )
                                                .selected(active)
                                                .fill(if active {
                                                    chrome.canvas
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .stroke(Stroke::NONE)
                                                .corner_radius(6),
                                            )
                                            .on_hover_text(
                                                tab.path.as_deref().unwrap_or(&tab.title),
                                            )
                                            .clicked()
                                        {
                                            selected = Some(tab.id);
                                        }
                                    }
                                });
                            });
                    });

                ui.push_id(
                    ("reader-secondary", secondary.key()),
                    |ui| match secondary {
                        TabId::Restored(_) => {}
                        TabId::Pdf(id) => {
                            if let Some(index) =
                                self.reader.views.iter().position(|view| view.id == id)
                            {
                                let previous = self.reader.active;
                                self.reader.active = Some(index);
                                self.reader.ui(ui, frame);
                                expand_secondary = self.reader.full_screen();
                                self.reader.active = previous;
                            }
                        }
                        TabId::Preview(id) => {
                            if let Some(slot) = self
                                .inactive_reader_previews
                                .iter_mut()
                                .find(|slot| slot.id == id)
                            {
                                match &mut slot.preview {
                                    Preview::Source(file) => {
                                        file.toolbar_in_tab = false;
                                        file.html_secondary = true;
                                        source_view::show(ui, file, self.dark);
                                        file.html_secondary = false;
                                        if let Some(state) = &mut file.html
                                            && state.activate_in_primary
                                        {
                                            state.activate_in_primary = false;
                                            activate_html_preview = true;
                                            expand_secondary = true;
                                        }
                                        read_request = file.take_read_aloud_request();
                                    }
                                    Preview::Media(file) => {
                                        file.show(ui, self.dark);
                                        expand_secondary = file.fullscreen;
                                    }
                                    Preview::Image(file) => {
                                        if file.show(ui, self.dark) {
                                            edit_image = Some(file.path.clone());
                                        }
                                        expand_secondary = file.fullscreen;
                                    }
                                    Preview::Archive(file) => file.show(ui, frame, self.dark),
                                    Preview::Epub(file) => {
                                        file.show(
                                            ui,
                                            self.dark,
                                            !self.voice.panel_open
                                                && !self.ai.visible
                                                && self.notice.is_none()
                                                && self.external_link.is_none()
                                                && !self.quit_requested
                                                && self.picker.is_none(),
                                        );
                                        expand_secondary = file.fullscreen;
                                    }
                                }
                            }
                        }
                    },
                );
            });

        if let Some(text) = read_request {
            self.voice
                .narration
                .start_text(&text, &self.voice.voice, self.voice.rate_wpm);
        }

        let ctx = ui.ctx().clone();
        if close_split {
            let _ = self.set_reader_secondary_tab(None, &ctx);
        } else if let Some(id) = selected {
            let _ = self.set_reader_secondary_tab(Some(id), &ctx);
        } else if expand_secondary {
            let _ = self.select_reader_tab(secondary, &ctx);
            if activate_html_preview {
                self.reader_secondary_tab = None;
                if let Some(source) = &mut self.source
                    && let Some(state) = &mut source.html
                {
                    state.open(&source.path);
                }
                ctx.request_repaint();
            }
        }
        if let Some(path) = edit_image
            && let Err(error) = self.open_for_edit(&path, &ctx)
        {
            self.notice = Some(error);
        }
        self.reader_content_ui(ui, frame);
        self.close_split_for_html_preview(&ctx);
    }

    fn mobile_reader_tabs_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let tabs = self.reader_tabs();
        let Some(active) = tabs.iter().find(|tab| tab.active).or_else(|| tabs.first()) else {
            return false;
        };
        let active_id = active.id;
        let colors = crate::ui_kit::chrome(self.dark);
        let accent = Workspace::Reader.accent(self.dark);
        let path = self.current_reader_path();
        let is_pdf = active.kind == "PDF"
            || path.as_deref().is_some_and(|path| {
                Path::new(path)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
            });
        let can_read_aloud = self.reader_narration_available();
        let ctx = ui.ctx().clone();
        let sheet_id = egui::Id::new("polymath-reader-phone-actions");
        let mut sheet = ctx.data(|data| data.get_temp::<u8>(sheet_id).unwrap_or(0));
        let mut selected = None;
        let mut closed = None;
        let mut open = false;
        let mut split = false;
        if let Some(source) = self.source.as_mut() {
            source.toolbar_in_tab = false;
        }
        egui::Panel::top("polymath-reader-tabs")
            .exact_size(if is_pdf { 52.0 } else { 108.0 })
            .frame(
                egui::Frame::NONE
                    .fill(colors.surface)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                // Reserve only this row's 48-point controls; a centered row
                // consumes the entire panel and pushes quick actions underneath the reader.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let title_width = (ui.available_width() - 104.0).max(48.0);
                    let title = if active.dirty {
                        format!("{} •", active.title)
                    } else {
                        active.title.clone()
                    };
                    let picker = ui.add_sized(
                        [title_width, 48.0],
                        egui::Button::image_and_text(
                            crate::icons::image("chevron-down", 16.0, accent),
                            RichText::new(title).size(14.0).color(colors.ink),
                        )
                        .fill(colors.hover)
                        .stroke(Stroke::NONE)
                        .corner_radius(10)
                        .truncate(),
                    );
                    picker.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            format!("Open files: {}", active.title),
                        )
                    });
                    if picker.clicked() {
                        sheet = 1;
                    }
                    let add = ui.add_sized(
                        [48.0, 48.0],
                        egui::Button::image(crate::icons::image("plus", 21.0, colors.ink))
                            .frame(false),
                    );
                    add.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Open file")
                    });
                    open = add.clicked();
                    let more = ui.add_sized(
                        [48.0, 48.0],
                        egui::Button::image(crate::icons::image("ellipsis", 21.0, colors.ink))
                            .frame(false),
                    );
                    more.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "File actions")
                    });
                    if more.clicked() {
                        sheet = 2;
                    }
                });
                // PDFs already have Select / Find / Fit in their document toolbar.
                // Editing and narration remain together in File actions.
                if is_pdf {
                    return;
                }
                ui.horizontal(|ui| {
                    let kind = path.as_deref().and_then(|path| {
                        if crate::workspace::is_video_path(Path::new(path)) {
                            Some(Workspace::Video)
                        } else {
                            Workspace::for_path(Path::new(path)).ok()
                        }
                    });
                    let editable = is_pdf
                        || matches!(
                            kind,
                            Some(
                                Workspace::Writer
                                    | Workspace::Sheets
                                    | Workspace::Slides
                                    | Workspace::Images
                                    | Workspace::Video
                            )
                        );
                    let selectable = self
                        .source
                        .as_ref()
                        .is_some_and(|source| source.speech_text().is_some());
                    let slots = usize::from(can_read_aloud)
                        + usize::from(editable)
                        + usize::from(selectable)
                        + usize::from(kind == Some(Workspace::Slides));
                    if slots == 0 {
                        return;
                    }
                    let width = (ui.available_width() - (slots - 1) as f32 * 8.0) / slots as f32;
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if editable
                        && ui
                            .add_sized([width, 48.0], egui::Button::new("Edit").truncate())
                            .clicked()
                        && let Some(path) = path.as_deref()
                        && let Err(error) = self.open_for_edit(path, &ctx)
                    {
                        self.notice = Some(error);
                    }
                    if selectable && let Some(source) = &mut self.source {
                        if ui
                            .add_sized(
                                [width, 48.0],
                                egui::Button::new(if source.touch_select {
                                    "Scroll"
                                } else {
                                    "Select"
                                })
                                .selected(source.touch_select)
                                .truncate(),
                            )
                            .clicked()
                        {
                            source.touch_select = !source.touch_select;
                            ctx.data_mut(|data| {
                                data.remove::<(String, String)>(egui::Id::new(
                                    "phone-document-selection",
                                ));
                            });
                        }
                    }
                    if kind == Some(Workspace::Slides)
                        && ui
                            .add_sized([width, 48.0], egui::Button::new("Slideshow").truncate())
                            .clicked()
                        && let Some(path) = path.as_deref()
                        && let Err(error) = self.present_slides(path, 0, &ctx)
                    {
                        self.notice = Some(error);
                    }
                    if can_read_aloud
                        && ui
                            .add_sized([width, 48.0], egui::Button::new("Read aloud").truncate())
                            .clicked()
                    {
                        sheet = 2;
                    }
                });
            });
        if sheet == 1 {
            let title = format!("Open files · {}", tabs.len());
            let dismissed = crate::ui_kit::mobile_action_sheet(
                &ctx,
                sheet_id.with("files"),
                &title,
                None,
                self.dark,
                |ui| {
                    for tab in &tabs {
                        let detail = if tab.dirty {
                            format!("{} · Unsaved changes", tab.kind)
                        } else {
                            tab.kind.to_owned()
                        };
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            &tab.title,
                            "file-text",
                            Some(&detail),
                            tab.active,
                            self.dark,
                        )
                        .clicked()
                        {
                            selected = Some(tab.id);
                        }
                    }
                },
            );
            if dismissed || selected.is_some() {
                sheet = 0;
            }
        } else if sheet == 2 {
            let mut performed = false;
            let dismissed = crate::ui_kit::mobile_action_sheet(
                &ctx,
                sheet_id.with("actions"),
                "File actions",
                Some(&active.title),
                self.dark,
                |ui| {
                    performed |= self.mobile_file_actions(ui);
                    ui.separator();
                    if let Some(path) = path.as_ref() {
                        let favorite = self.reading_memory.is_favorite(path);
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            if favorite {
                                "Remove from Favorites"
                            } else {
                                "Add to Favorites"
                            },
                            "star",
                            None,
                            favorite,
                            self.dark,
                        )
                        .clicked()
                        {
                            self.reading_memory.toggle_favorite(path);
                            self.save_preferences();
                            performed = true;
                        }
                        if crate::compress_engine::kind(Path::new(path)).is_some()
                            && crate::ui_kit::mobile_action_row(
                                ui,
                                "Compress file",
                                "minimize",
                                None,
                                false,
                                self.dark,
                            )
                            .clicked()
                        {
                            match self.compressor.add(path.into()) {
                                Ok(()) => self.next = Some(Workspace::Compress),
                                Err(error) => self.notice = Some(error),
                            }
                            performed = true;
                        }
                    }
                    let split_open = self.reader_secondary_tab.is_some();
                    // Comparison remains available, with a reason when there is only
                    // one tab. Every action shares the same icon/text alignment.
                    if ui
                        .add_enabled_ui(tabs.len() > 1, |ui| {
                            crate::ui_kit::mobile_action_row(
                                ui,
                                if split_open {
                                    "Close side-by-side view"
                                } else {
                                    "Show side by side"
                                },
                                "columns-2",
                                Some(if tabs.len() > 1 {
                                    "Compare two open files"
                                } else {
                                    "Open another file to compare"
                                }),
                                split_open,
                                self.dark,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        split = true;
                        performed = true;
                    }
                    ui.separator();
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        "Close current file",
                        "x",
                        Some("Keep the file on your device"),
                        false,
                        self.dark,
                    )
                    .clicked()
                    {
                        closed = Some(active_id);
                        performed = true;
                    }
                },
            );
            if dismissed || performed {
                sheet = 0;
            }
        }
        ctx.data_mut(|data| data.insert_temp(sheet_id, sheet));
        if let Some(id) = closed {
            let _ = self.close_reader_tab(id, &ctx);
        } else if let Some(id) = selected {
            let _ = self.select_reader_tab(id, &ctx);
        }
        if split {
            let secondary = if self.reader_secondary_tab.is_some() {
                None
            } else {
                tabs.iter()
                    .rev()
                    .find(|tab| tab.id != active_id)
                    .map(|tab| tab.id)
            };
            let _ = self.set_reader_secondary_tab(secondary, &ctx);
        }
        open
    }

    pub(crate) fn reader_tabs_ui(&mut self, ui: &mut egui::Ui) -> bool {
        self.ensure_reader_tab(ui.ctx());
        if crate::mobile::enabled(ui.ctx()) {
            return self.mobile_reader_tabs_ui(ui);
        }
        let tabs = self.reader_tabs();
        if tabs.is_empty() {
            return false;
        }
        let dark = self.dark;
        let chrome = crate::ui_kit::chrome(dark);
        let accent = Workspace::Reader.accent(dark);
        // Only reveal when selection changes. Repeating scroll_to_me every frame would
        // prevent someone from scrolling back to an earlier tab in a long strip.
        let active_id = self.active_reader_tab();
        let strip_width = ui.available_width().round() as i32;
        let reveal_active = ui.ctx().data_mut(|data| {
            let key = egui::Id::new("polymath-reader-last-visible-tab");
            let current = (active_id, strip_width);
            let previous = data.get_temp::<(Option<TabId>, i32)>(key);
            data.insert_temp(key, current);
            previous != Some(current)
        });
        let integrated_source = self.source.is_some()
            && !self
                .source
                .as_ref()
                .is_some_and(source_view::SourceFile::has_markdown)
            && self.reader_secondary_tab.is_none()
            && ui.available_width() >= 740.0;
        if let Some(source) = self.source.as_mut() {
            source.toolbar_in_tab = integrated_source;
        }
        let file_path = self.current_reader_path();
        let can_compress = file_path
            .as_ref()
            .is_some_and(|path| crate::compress_engine::kind(std::path::Path::new(path)).is_some());
        let action_size = if crate::mobile::enabled(ui.ctx()) {
            48.0
        } else {
            30.0
        };
        let file_actions_width = if file_path.is_some() {
            action_size + 8.0
        } else {
            0.0
        } + if can_compress { action_size + 8.0 } else { 0.0 };
        let tab_strip_width = if integrated_source {
            let content_width = tabs
                .iter()
                .map(|tab| {
                    (compact_tab_title(&tab.title).chars().count() as f32 * 7.3).max(78.0) + 63.0
                })
                .sum::<f32>()
                + tabs.len() as f32 * 5.0
                + 38.0;
            content_width.min((ui.available_width() - 420.0 - file_actions_width).max(200.0))
        } else {
            ui.available_width() - 86.0 - file_actions_width
        };
        let mut selected = None;
        let mut closed = None;
        let mut open_requested = false;
        let mut split_requested = false;
        egui::Panel::top("polymath-reader-tabs")
            .exact_size(if crate::mobile::enabled(ui.ctx()) {
                58.0
            } else {
                40.0
            })
            .frame(
                egui::Frame::NONE
                    .fill(chrome.canvas)
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.allocate_ui_with_layout(
                        vec2(tab_strip_width.min(ui.available_width()), 32.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if !integrated_source {
                                ui.set_min_width(tab_strip_width.min(ui.available_width()));
                            }
                            let items: Vec<_> = tabs
                                .iter()
                                .map(|tab| {
                                    let icon_name = match tab.kind {
                                        _ if tab.path.as_ref().is_some_and(|path| {
                                            Workspace::for_path(std::path::Path::new(path))
                                                == Ok(Workspace::Slides)
                                        }) =>
                                        {
                                            "presentation"
                                        }
                                        "Source" => "file-code",
                                        "Image" => "image",
                                        "Media"
                                            if tab.path.as_ref().is_some_and(|path| {
                                                !crate::workspace::is_video_path(
                                                    std::path::Path::new(path),
                                                )
                                            }) =>
                                        {
                                            "headphones"
                                        }
                                        "Media" => "film",
                                        "EPUB" => "book-open",
                                        _ => "file-text",
                                    };
                                    let tint = if tab.active { accent } else { chrome.muted };
                                    let icon = if tab.kind == "Archive" {
                                        archive_view::icon(14.0, tint)
                                    } else {
                                        crate::icons::image(icon_name, 14.0, tint)
                                    };
                                    crate::ui_kit::FileTab {
                                        title: &tab.title,
                                        tooltip: tab.path.as_deref().unwrap_or(&tab.title),
                                        icon,
                                        active: tab.active,
                                        dirty: tab.dirty,
                                        dark,
                                        accent,
                                    }
                                })
                                .collect();
                            let response = crate::ui_kit::file_tab_strip(
                                ui,
                                "reader-open-files",
                                &items,
                                reveal_active,
                                dark,
                            );
                            selected = response.selected.map(|index| tabs[index].id);
                            closed = response.closed.map(|index| tabs[index].id);
                            open_requested = response.open;
                        },
                    );
                    crate::ui_kit::toolbar_separator(ui, dark);
                    if let Some(path) = file_path.as_ref() {
                        let favorite = self.reading_memory.is_favorite(path);
                        if crate::theme_button::icon(
                            ui,
                            "star",
                            if favorite {
                                "Remove from Favorites"
                            } else {
                                "Add to Favorites"
                            },
                            dark,
                            favorite,
                            accent,
                        )
                        .clicked()
                        {
                            self.reading_memory.toggle_favorite(path);
                            self.save_preferences();
                        }
                        if can_compress {
                            let response = ui.add(
                                egui::Button::image(
                                    egui::Image::new(Workspace::Compress.icon())
                                        .fit_to_exact_size(vec2(16.0, 16.0))
                                        .tint(chrome.muted),
                                )
                                .frame(false)
                                .min_size(vec2(action_size, action_size)),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    true,
                                    "Compress file",
                                )
                            });
                            if response
                                .on_hover_text("Compress this file · keep the original")
                                .clicked()
                            {
                                match self.compressor.add(std::path::PathBuf::from(path)) {
                                    Ok(()) => self.next = Some(Workspace::Compress),
                                    Err(error) => self.notice = Some(error),
                                }
                            }
                        }
                    }
                    let html_previewing = self
                        .source
                        .as_ref()
                        .is_some_and(source_view::SourceFile::html_previewing);
                    let split_label = if self.reader_secondary_tab.is_some() {
                        "Close side-by-side view"
                    } else if html_previewing {
                        "Return to Source to use side-by-side view"
                    } else {
                        "Show another tab side by side"
                    };
                    let response = ui.add_enabled(
                        tabs.len() > 1 && (!html_previewing || self.reader_secondary_tab.is_some()),
                        egui::Button::image(crate::icons::image(
                            "columns-2",
                            17.0,
                            if self.reader_secondary_tab.is_some() {
                                accent
                            } else {
                                chrome.muted
                            },
                        ))
                        .frame(false)
                        .min_size(vec2(action_size, action_size)),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, split_label)
                    });
                    split_requested = response.on_hover_text(split_label).clicked();
                    if integrated_source {
                        ui.separator();
                        if let Some(source) = self.source.as_mut() {
                            source_view::tab_toolbar(ui, source, dark);
                        }
                    }
                });
            });
        let ctx = ui.ctx().clone();
        if let Some(id) = closed {
            let _ = self.close_reader_tab(id, &ctx);
        } else if let Some(id) = selected {
            let _ = self.select_reader_tab(id, &ctx);
        }
        if split_requested {
            if self.reader_secondary_tab.is_some() {
                let _ = self.set_reader_secondary_tab(None, &ctx);
            } else if let Some(id) = tabs
                .iter()
                .rev()
                .find(|tab| Some(tab.id) != active_id)
                .map(|tab| tab.id)
            {
                let _ = self.set_reader_secondary_tab(Some(id), &ctx);
            }
        }
        self.close_split_for_html_preview(&ctx);
        open_requested
    }
}
