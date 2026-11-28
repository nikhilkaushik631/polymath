//! Polymath: document and image editors in one native window.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]
mod ai;
mod android_files;
mod archive_view;
mod audio;
mod automation;
mod clipboard_history;
mod compress_engine;
mod compress_view;
mod control;
mod editor_tabs;
mod epub_document;
mod epub_view;
mod file_dialogs;
mod global_dictation;
mod home;
mod home_fonts;
mod home_view;
mod image_view;
mod local_folders;
#[cfg(target_os = "macos")]
mod macos_window;
mod media_queue;
mod media_view;
mod mobile;
mod office_preview;
mod platform_paths;
mod print;
mod reader_memory;
mod reader_tabs;
mod services;
mod settings;
mod source_view;
mod storage;
mod theme_button;
mod ui_kit;
mod video_editor;
mod video_pipeline;
mod video_preview;
mod voice;
mod voicebox;
mod whiteboard;
mod workspace;
use eframe::App as _;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::Path,
    sync::mpsc::{Receiver, Sender},
    time::Instant,
};
use workspace::Workspace;

struct Shot {
    reply: Sender<Value>,
    path: Option<String>,
    after: u32,
    started: Instant,
    issued: bool,
}
struct Polymath {
    mobile: mobile::MobileState,
    reader: pdfcraft_ui_egui::PdfCraftApp,
    source: Option<source_view::SourceFile>,
    media: Option<media_view::MediaView>,
    image_preview: Option<image_view::ImageView>,
    archive_preview: Option<archive_view::ArchiveView>,
    epub_preview: Option<epub_view::EpubView>,
    active_preview_id: Option<u64>,
    inactive_reader_previews: Vec<reader_tabs::PreviewSlot>,
    restored_reader_tabs: Vec<reader_tabs::RestoredTab>,
    reader_tab_order: Vec<reader_tabs::TabId>,
    reader_secondary_tab: Option<reader_tabs::TabId>,
    next_reader_preview_id: u64,
    office_previews: HashMap<pdfcraft_engine::DocId, String>,
    writer: wordcraft_ui_egui::WordApp,
    writer_inactive: Vec<editor_tabs::WriterSlot>,
    writer_tab_order: Vec<u64>,
    writer_active_id: u64,
    next_writer_tab_id: u64,
    pending_editor_close: Option<(editor_tabs::Target, String)>,
    sheets: gridcraft_ui_egui::SheetApp,
    slides: deckcraft_ui_egui::SlideApp,
    images: lightcraft_ui_egui::LightcraftApp,
    image_tabs: Vec<lightcraft_engine::catalog::PhotoId>,
    images_error: Option<String>,
    video_editor: video_editor::VideoEditor,
    compressor: compress_view::CompressView,
    android_files: android_files::AndroidFiles,
    whiteboard: whiteboard::Whiteboard,
    active: Workspace,
    next: Option<Workspace>,
    dark: bool,
    recent: Vec<String>,
    recent_checked_at: Instant,
    reading_memory: reader_memory::ReaderMemory,
    reading_memory_dirty: bool,
    reading_memory_saved_at: Instant,
    open_tabs_to_restore: storage::OpenTabs,
    editor_recent_snapshots: [Vec<String>; 4],
    folders: Vec<String>,
    listing: local_folders::LocalFolders,
    home_state: home_view::HomeState,
    notice: Option<String>,
    external_link: Option<String>,
    voice: voice::Voice,
    ai: ai::AiAssistant,
    global_dictation: global_dictation::GlobalDictation,
    clipboard_history: clipboard_history::ClipboardHistory,
    reader_shortcut: String,
    recording_reader_shortcut: bool,
    reader_shortcut_warning: String,
    settings_page: settings::Page,
    settings_scroll_key: Option<(settings::Page, bool)>,
    default_apps: settings::DefaultApps,
    format_filter: String,
    quit_requested: bool,
    force_quit: bool,
    #[cfg(target_os = "macos")]
    native_quit_scheduled: bool,
    dialogs: file_dialogs::Launcher,
    picker: Option<(bool, bool, Receiver<Option<String>>)>,
    server: Option<control::Server>,
    pdf_control: pdfcraft_ui_egui::control::ControlClient,
    pdf_pending: Vec<(
        Receiver<pdfcraft_ui_egui::control::Reply>,
        Sender<Value>,
        Instant,
    )>,
    shots: Vec<Shot>,
    #[cfg(target_os = "macos")]
    apple: fmv_macos_events::Inbox,
}
impl Polymath {
    fn close_main_window(&mut self, ctx: &egui::Context) -> bool {
        self.video_editor.stop_preview();
        if self.clipboard_history.menu_bar_available() || self.global_dictation.running() {
            #[cfg(target_os = "macos")]
            macos_window::hide_later();
            #[cfg(not(target_os = "macos"))]
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            true
        } else {
            self.quit_requested = true;
            ctx.request_repaint();
            false
        }
    }

    fn show_main_window(ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        #[cfg(target_os = "macos")]
        macos_window::show_later();
    }

    fn selected_text_speech(&mut self, ctx: &egui::Context, allow_pdf_selection: bool) {
        if self.voice.panel_open || self.voice.voice.is_empty() {
            return;
        }
        let selected = allow_pdf_selection
            .then(|| {
                self.reader
                    .active
                    .and_then(|index| self.reader.views.get(index))
                    .and_then(|view| view.selected_text())
            })
            .flatten();
        if selected.is_none() || self.voice.narration.busy() {
            return;
        }
        let palette = ui_kit::chrome(self.dark);
        egui::Area::new(egui::Id::new("polymath-read-selection"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -28.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(palette.surface)
                    .stroke(egui::Stroke::new(1.0, palette.line))
                    .corner_radius(9)
                    .inner_margin(egui::Margin::symmetric(9, 7))
                    .shadow(egui::Shadow::default())
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(text) = selected.as_deref()
                                && ui.button("▶ Read selection aloud").clicked()
                            {
                                self.voice.narration.start_text(
                                    text,
                                    &self.voice.voice,
                                    self.voice.rate_wpm,
                                );
                            }
                        });
                    });
            });
    }

    fn new(
        ctx: &egui::Context,
        #[cfg(target_os = "macos")] apple: fmv_macos_events::Inbox,
    ) -> Self {
        egui_extras::install_image_loaders(ctx);
        home_fonts::install(ctx);
        ctx.set_zoom_factor(if mobile::enabled(ctx) { 1.0 } else { 1.25 });
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let (hook, dialogs) = file_dialogs::hook(ctx);
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new();
        reader.os_key_store_ids = cfg!(target_os = "macos");
        reader.host_external_links = true;
        let pdf_control = reader.attach_control(ctx);
        let mut image_session = lightcraft_engine::Session::new()
            .with_fs()
            .with_system_clock();
        let images_error = if cfg!(test) || std::env::var_os("POLYMATH_NO_PREFS").is_some() {
            None
        } else if let Some(data) = platform_paths::data_dir() {
            let library = data.join("Images Library");
            image_session
                .open_library(&library, false)
                .err()
                .map(|error| {
                    format!(
                        "Could not open the Images library at {}: {error}",
                        library.display()
                    )
                })
        } else {
            Some("Could not locate your home folder for the Images library.".into())
        };
        let mut images =
            lightcraft_ui_egui::LightcraftApp::new(image_session, services::images(ctx));
        images.embedded_host = true;
        images.ui.left_width = 200.0;
        images.ui.right_width = 250.0;
        let mut writer = wordcraft_ui_egui::WordApp::new(
            wordcraft_engine::Session::new(wordcraft_doc::Document::new()),
            services::writer(hook),
        );
        writer.host_external_links = true;
        writer.host_file_tabs = true;
        let mut sheets = gridcraft_ui_egui::SheetApp::new(
            gridcraft_engine::Session::new(),
            services::sheets(ctx),
        );
        sheets.host_external_links = true;
        sheets.embedded_host = true;
        let mut slides = deckcraft_ui_egui::SlideApp::new(
            deckcraft_engine::Session::new(),
            services::slides(ctx),
        );
        slides.host_external_links = true;
        slides.embedded_host = true;
        let mut app = Self {
            mobile: mobile::MobileState::default(),
            reader,
            source: None,
            media: None,
            image_preview: None,
            archive_preview: None,
            epub_preview: None,
            active_preview_id: None,
            inactive_reader_previews: Vec::new(),
            restored_reader_tabs: Vec::new(),
            reader_tab_order: Vec::new(),
            reader_secondary_tab: None,
            next_reader_preview_id: 1,
            office_previews: HashMap::new(),
            writer,
            writer_inactive: Vec::new(),
            writer_tab_order: Vec::new(),
            writer_active_id: 1,
            next_writer_tab_id: 2,
            pending_editor_close: None,
            sheets,
            slides,
            images,
            image_tabs: Vec::new(),
            images_error,
            video_editor: video_editor::VideoEditor::new(),
            compressor: compress_view::CompressView::default(),
            whiteboard: whiteboard::Whiteboard::default(),
            active: Workspace::Home,
            next: None,
            dark: false,
            recent: vec![],
            recent_checked_at: Instant::now(),
            reading_memory: reader_memory::ReaderMemory::default(),
            reading_memory_dirty: false,
            reading_memory_saved_at: Instant::now(),
            open_tabs_to_restore: storage::OpenTabs::default(),
            editor_recent_snapshots: Default::default(),
            folders: vec![],
            listing: Default::default(),
            home_state: home_view::HomeState {
                reduce_motion: home::system_reduce_motion(),
                ..Default::default()
            },
            android_files: android_files::AndroidFiles::default(),
            notice: None,
            external_link: None,
            voice: voice::Voice::default(),
            ai: ai::AiAssistant::default(),
            global_dictation: global_dictation::GlobalDictation::default(),
            clipboard_history: clipboard_history::ClipboardHistory::default(),
            reader_shortcut: "ctrl+r".into(),
            recording_reader_shortcut: false,
            reader_shortcut_warning: String::new(),
            settings_page: settings::Page::default(),
            settings_scroll_key: None,
            default_apps: settings::DefaultApps::default(),
            format_filter: String::new(),
            quit_requested: false,
            force_quit: false,
            #[cfg(target_os = "macos")]
            native_quit_scheduled: false,
            dialogs,
            picker: None,
            server: None,
            pdf_control,
            pdf_pending: vec![],
            shots: vec![],
            #[cfg(target_os = "macos")]
            apple,
        };
        if !cfg!(test) {
            app.load_preferences();
            app.whiteboard.load();
            if std::env::var_os("POLYMATH_NO_PREFS").is_none()
                && let Some(data) = platform_paths::data_dir()
            {
                let recovery = data.join("recovery");
                app.reader
                    .enable_recovery(pdfcraft_ui_egui::RecoveryStore::new(
                        recovery.join("reader"),
                    ));
                app.slides.session.recovery_dir = Some(recovery.join("slides"));
                if let Err(e) = app.slides.session.execute("file.recovery.open", &json!({})) {
                    app.notice = Some(format!("Presentation recovery: {e}"));
                }
            }
        }
        let recent_pruned = app.prune_missing_recent();
        app.sync_editor_recent(false);
        if recent_pruned {
            app.save_preferences();
        }
        app.apply_theme();
        app.home_theme(ctx);
        app.restore_open_tabs(ctx);
        if cfg!(target_os = "macos") && app.global_dictation.enabled {
            app.global_dictation
                .set_enabled(true, ctx, &app.voice.language);
        }
        if cfg!(target_os = "macos")
            && std::env::var_os("POLYMATH_NO_PREFS").is_none()
            && !cfg!(test)
        {
            app.clipboard_history.start(ctx);
        }
        app
    }

    fn queue_external_link(&mut self, address: String) {
        match pdfcraft_engine::links::document_url(&address) {
            Ok(address) => self.external_link = Some(address),
            Err(error) => self.notice = Some(format!("This document link cannot open: {error}")),
        }
    }
    fn dirty(&self, w: Workspace) -> bool {
        match w {
            Workspace::Home => false,
            Workspace::Reader => self.reader.first_dirty().is_some(),
            Workspace::Tools => false,
            Workspace::Writer => {
                self.writer.session.dirty
                    || self.writer_inactive.iter().any(|slot| slot.session.dirty)
            }
            Workspace::Sheets => {
                self.sheets.editor.is_some()
                    || self.sheets.text_box_editor.is_some()
                    || self.sheets.session.documents().iter().any(|d| d.is_dirty())
            }
            Workspace::Slides => self.slides.session.documents().iter().any(|d| d.is_dirty()),
            Workspace::Images => {
                self.images.session.unsaved().is_some()
                    || !self
                        .images
                        .session
                        .activity
                        .running_cancellable()
                        .is_empty()
            }
            Workspace::Video => {
                self.video_editor.has_unsaved_work() || self.video_editor.has_export_running()
            }
            Workspace::Compress => self.compressor.has_running(),
            Workspace::Whiteboard => self.whiteboard.has_unsaved_work(),
            Workspace::Android => self.android_files.busy(),
        }
    }
    fn dirty_workspaces(&self) -> Vec<Workspace> {
        Workspace::ALL
            .into_iter()
            .filter(|w| self.dirty(*w))
            .collect()
    }
    fn activate(&mut self, w: Workspace, ctx: &egui::Context) {
        if self.active == w {
            return;
        }
        if self.active == Workspace::Video {
            self.video_editor.stop_preview();
        }
        self.pending_editor_close = None;
        if self.active == Workspace::Reader && w != Workspace::Reader {
            if let Some(media) = &mut self.media {
                media.pause();
                if media.fullscreen {
                    let _ = media.set_fullscreen(ctx, false);
                }
            }
            if let Some(image) = &mut self.image_preview
                && image.fullscreen
            {
                image.set_fullscreen(ctx, false);
            }
            if let Some(epub) = &mut self.epub_preview
                && epub.fullscreen
            {
                epub.set_fullscreen(ctx, false);
            }
        }
        self.active = w;
        if matches!(
            w,
            Workspace::Home
                | Workspace::Reader
                | Workspace::Tools
                | Workspace::Sheets
                | Workspace::Images
                | Workspace::Video
                | Workspace::Compress
                | Workspace::Whiteboard
                | Workspace::Android
        ) {
            ctx.set_zoom_factor(if mobile::enabled(ctx) { 1.0 } else { 1.25 });
        }
        ctx.all_styles_mut(|style| *style = egui::Style::default());
        // Each editor installs its own named fonts. Reinstall only on activation, never rebuild sessions.
        match w {
            Workspace::Home => {
                home_fonts::install(ctx);
                self.home_theme(ctx);
            }
            Workspace::Reader => {
                self.reader.host_read_only = true;
                self.reader.host_tabs = true;
                self.reader.host_tools_workspace = false;
                self.reader.mode = pdfcraft_ui_egui::Mode::Read;
                self.reader.default_mode = pdfcraft_ui_egui::Mode::Read;
                if self.source.is_some()
                    || self.media.is_some()
                    || self.image_preview.is_some()
                    || (self.archive_preview.is_some() || self.epub_preview.is_some())
                {
                    home_fonts::install(ctx);
                    self.home_theme(ctx);
                } else {
                    self.reader.activate_in_host();
                }
            }
            Workspace::Tools => {
                self.reader.host_read_only = false;
                self.reader.host_tabs = false;
                self.reader.host_tools_workspace = true;
                self.reader.mode = pdfcraft_ui_egui::Mode::AllTools;
                self.reader.default_mode = pdfcraft_ui_egui::Mode::AllTools;
                self.reader.left = pdfcraft_ui_egui::LeftPanel::AllTools;
                self.reader.left_open = true;
                self.reader.all_tools_expanded = true;
                self.reader.activate_in_host();
            }
            Workspace::Writer => self.writer.activate_in_host(),
            Workspace::Sheets => self.sheets.activate_in_host(),
            Workspace::Slides => self.slides.activate_in_host(),
            Workspace::Images => self.images.activate_in_host(ctx),
            Workspace::Video => {
                home_fonts::install(ctx);
                self.home_theme(ctx);
            }
            Workspace::Compress => {
                home_fonts::install(ctx);
                self.home_theme(ctx);
            }
            Workspace::Whiteboard | Workspace::Android => {
                home_fonts::install(ctx);
                self.home_theme(ctx);
            }
        }
        ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        ctx.request_repaint();
    }
    fn apply_theme(&mut self) {
        use deckcraft_ui_egui::theme::Brightness as S;
        use pdfcraft_ui_egui::theme::ThemePreference as P;
        use wordcraft_ui_egui::theme::Appearance as W;
        self.reader
            .set_theme_preference(if self.dark { P::Dark } else { P::Light });
        self.writer.ui.theme = if self.dark { W::Dark } else { W::Light };
        self.sheets.ui.dark = self.dark;
        self.sheets.ui.system_theme = false;
        self.slides.ui.brightness = if self.dark { S::Dark } else { S::Light };
        self.images.ui.settings.select_theme(if self.dark {
            lightcraft_ui_egui::theme::ThemeKind::Charcoal
        } else {
            lightcraft_ui_egui::theme::ThemeKind::Paper
        });
        self.slides.activate_in_host();
    }
    fn set_dark(&mut self, dark: bool, ctx: &egui::Context) {
        self.dark = dark;
        self.apply_theme();
        match self.active {
            Workspace::Home
            | Workspace::Video
            | Workspace::Compress
            | Workspace::Whiteboard
            | Workspace::Android => self.home_theme(ctx),
            Workspace::Reader
                if self.source.is_some()
                    || self.media.is_some()
                    || self.image_preview.is_some()
                    || (self.archive_preview.is_some() || self.epub_preview.is_some()) =>
            {
                self.home_theme(ctx)
            }
            Workspace::Images => self.images.sync_theme(ctx),
            _ => {}
        }
        ctx.request_repaint();
    }
    fn home_theme(&self, ctx: &egui::Context) {
        let chrome = ui_kit::chrome(self.dark);
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        let mut style = egui::Style {
            visuals: if self.dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            },
            ..Default::default()
        };
        style.visuals.override_text_color = Some(chrome.ink);
        style.visuals.weak_text_color = Some(chrome.muted);
        style.visuals.panel_fill = chrome.canvas;
        style.visuals.window_fill = chrome.surface;
        style.visuals.widgets.inactive.weak_bg_fill = chrome.surface;
        style.visuals.widgets.hovered.weak_bg_fill = chrome.hover;
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, chrome.line);
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, chrome.line);
        style.visuals.selection.bg_fill =
            egui::Color32::from_gray(if self.dark { 80 } else { 210 });
        style.visuals.selection.stroke = egui::Stroke::new(1.0, style.visuals.text_color());
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));
        ctx.set_style_of(
            if self.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            },
            style,
        );
    }
    fn open(&mut self, path: &str, ctx: &egui::Context) -> Result<Value, String> {
        // Every ordinary open enters a visible Reader tab. Editing is an explicit handoff.
        self.open_in_reader(path, ctx)
    }
    fn open_recent_or_prune(&mut self, path: &str, ctx: &egui::Context) -> Result<(), String> {
        if self.recent.iter().any(|recent| recent == path) && !Path::new(path).is_file() {
            if self.prune_missing_recent() {
                self.sync_editor_recent(false);
                self.save_preferences();
            }
            return Ok(());
        }
        self.open(path, ctx).map(|_| ())
    }
    fn open_for_edit(&mut self, path: &str, ctx: &egui::Context) -> Result<Value, String> {
        if archive_view::is_archive(Path::new(path)) || epub_view::is_epub(Path::new(path)) {
            return self.open_in_reader(path, ctx);
        }
        if Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
        {
            if !Path::new(path).is_file() {
                return Err(format!("File not found: {path}"));
            }
            self.activate(Workspace::Tools, ctx);
            self.reader.open_recent(path);
            self.reader.mode = pdfcraft_ui_egui::Mode::Edit;
            self.reader.left = pdfcraft_ui_egui::LeftPanel::Tool("edit");
            self.reader.left_open = true;
            self.reader.right = None;
            self.sync_reader_tabs();
            self.recent.retain(|recent| recent != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"tools","requested":path}));
        }
        if workspace::is_video_path(Path::new(path)) {
            self.video_editor.add_clip_path(path.into(), ctx)?;
            self.activate(Workspace::Video, ctx);
            self.recent.retain(|recent| recent != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"video","requested":path}));
        }
        self.open_routed(path, ctx, true)
    }

    fn present_slides(
        &mut self,
        path: &str,
        from: usize,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        if Workspace::for_path(Path::new(path)) != Ok(Workspace::Slides) {
            return Err("Open a presentation to start a slide show.".into());
        }
        self.open_for_edit(path, ctx)?;
        self.slides.start_show(from, false);
        Ok(())
    }
    fn open_routed(
        &mut self,
        path: &str,
        ctx: &egui::Context,
        edit: bool,
    ) -> Result<Value, String> {
        let p = Path::new(path);
        if archive_view::is_archive(p) || epub_view::is_epub(p) {
            return self.open_in_reader(path, ctx);
        }
        if !p.is_file() {
            self.recent.retain(|item| item != path);
            return Err(format!("File not found: {path}"));
        }
        let route = Workspace::for_path(p);
        let is_source = p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            workspace::SOURCE_EXTENSIONS
                .iter()
                .any(|known| e.eq_ignore_ascii_case(known))
        });
        let is_media = p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            workspace::MEDIA_EXTENSIONS
                .iter()
                .any(|known| e.eq_ignore_ascii_case(known))
        });
        let image_preview = if !edit && matches!(&route, Ok(Workspace::Images)) {
            Some(image_view::ImageView::open(p)?)
        } else {
            None
        };
        let text_preview = !edit
            && p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("txt"));
        let source = if !is_media && (is_source || route.is_err() || text_preview) {
            Some(source_view::SourceFile::load(p)?)
        } else {
            None
        };
        let w = if source.is_some() || image_preview.is_some() {
            Workspace::Reader
        } else {
            route?
        };
        let media = if is_media {
            Some(media_view::MediaView::open(p)?)
        } else {
            None
        };
        if w == Workspace::Images
            && let Some(error) = &self.images_error
        {
            return Err(error.clone());
        }
        if w == Workspace::Reader {
            if let Some(source) = source {
                self.open_reader_preview(reader_tabs::Preview::Source(source), ctx);
            } else if let Some(media) = media {
                self.open_reader_preview(reader_tabs::Preview::Media(media), ctx);
            } else if let Some(image) = image_preview {
                self.open_reader_preview(reader_tabs::Preview::Image(image), ctx);
            } else {
                self.stash_reader_preview(ctx);
                self.activate(Workspace::Reader, ctx);
                if self.active == Workspace::Reader {
                    self.reader.activate_in_host();
                }
                self.reader.open_path(path);
                self.sync_reader_tabs();
            }
        } else {
            // Switching to an editor retains all other open Reader and editor state.
            self.activate(w, ctx);
            match w {
                Workspace::Writer => {
                    self.open_writer_tab(path, ctx)?;
                }
                Workspace::Sheets => {
                    self.sheets.run("file.open", json!({"path":path}))?;
                }
                Workspace::Slides => self.slides.open_path(path)?,
                Workspace::Images => {
                    lightcraft_ui_egui::import::start_paths(&mut self.images, vec![path.into()])?;
                    self.images.ui.view = lightcraft_ui_egui::state::ViewMode::Detail;
                }
                Workspace::Tools => {
                    self.reader.open_recent(path);
                    self.reader.mode = pdfcraft_ui_egui::Mode::Edit;
                    self.reader.left = pdfcraft_ui_egui::LeftPanel::Tool("edit");
                    self.reader.left_open = true;
                    self.reader.right = None;
                    self.sync_reader_tabs();
                }
                Workspace::Home
                | Workspace::Reader
                | Workspace::Video
                | Workspace::Compress
                | Workspace::Whiteboard
                | Workspace::Android => {}
            }
        }
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.into());
        self.recent.truncate(16);
        Ok(json!({"workspace":w,"requested":path}))
    }
    fn open_in_reader(&mut self, path: &str, ctx: &egui::Context) -> Result<Value, String> {
        let file = Path::new(path);
        if !file.is_file() {
            self.recent.retain(|item| item != path);
            return Err(format!("File not found: {path}"));
        }
        if self.select_reader_path(path, ctx) {
            self.recent.retain(|item| item != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"reader","requested":path,"readOnly":true}));
        }
        if epub_view::is_epub(file) {
            let preview = epub_view::EpubView::open(file, ctx)?;
            self.open_reader_preview(reader_tabs::Preview::Epub(preview), ctx);
            self.recent.retain(|item| item != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"reader","requested":path,"readOnly":true}));
        }
        if archive_view::is_archive(file) {
            let preview = archive_view::ArchiveView::open(file, ctx)?;
            self.open_reader_preview(reader_tabs::Preview::Archive(preview), ctx);
            self.recent.retain(|item| item != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"reader","requested":path,"readOnly":true}));
        }
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "pdf" {
            let mut opened = self.open_routed(path, ctx, false)?;
            opened["readOnly"] = json!(true);
            return Ok(opened);
        }
        if workspace::MEDIA_EXTENSIONS.contains(&ext.as_str()) {
            let mut opened = self.open_routed(path, ctx, false)?;
            opened["readOnly"] = json!(true);
            return Ok(opened);
        }
        if Workspace::for_path(file) == Ok(Workspace::Images) {
            let mut opened = self.open_routed(path, ctx, false)?;
            opened["readOnly"] = json!(true);
            return Ok(opened);
        }
        if matches!(
            ext.as_str(),
            "docx"
                | "docm"
                | "dotx"
                | "dotm"
                | "doc"
                | "dot"
                | "odt"
                | "rtf"
                | "xlsx"
                | "xlsm"
                | "xltx"
                | "xltm"
                | "xlsb"
                | "ods"
                | "pptx"
                | "potx"
                | "ppsx"
                | "deckcraft"
        ) {
            let pdf = office_preview::pdf_bytes(file)?;
            let name = file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Document");
            self.stash_reader_preview(ctx);
            self.reader.host_read_only = true;
            self.reader.host_tabs = true;
            self.reader
                .open_bytes(&format!("{name} · preview.pdf"), None, pdf)?;
            let (index, id) = self
                .reader
                .active_ids()
                .ok_or("The office preview did not open")?;
            if let Some(view) = self.reader.views.get_mut(index) {
                view.presentation = Workspace::for_path(file) == Ok(Workspace::Slides);
            }
            self.office_previews.insert(id, path.to_owned());
            self.sync_reader_tabs();
            if self.active == Workspace::Reader {
                self.reader.activate_in_host();
            } else {
                self.activate(Workspace::Reader, ctx);
            }
        } else {
            self.open_reader_preview(
                reader_tabs::Preview::Source(source_view::SourceFile::load(file)?),
                ctx,
            );
        }
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(16);
        Ok(json!({"workspace":"reader","requested":path,"readOnly":true}))
    }
    /// The embedded editors can open and save files without going through Polymath's Open action.
    /// Bring those paths into Home without changing the order of already recorded activity.
    fn sync_editor_recent(&mut self, promote_changes: bool) {
        let lists = [
            self.reader
                .recent
                .iter()
                .map(|file| file.path.clone())
                .collect::<Vec<_>>(),
            self.writer.ui.recent.clone(),
            self.sheets.ui.recent.clone(),
            self.slides.ui.recent.clone(),
        ];
        for (index, paths) in lists.into_iter().enumerate() {
            let previous = &self.editor_recent_snapshots[index];
            if promote_changes && previous == &paths {
                continue;
            }
            let changed = previous.first() != paths.first();
            self.editor_recent_snapshots[index] = paths.clone();
            for path in paths {
                if Path::new(&path).is_file() && !self.recent.contains(&path) {
                    self.recent.push(path);
                }
            }
            if promote_changes
                && changed
                && let Some(path) = self.editor_recent_snapshots[index].first()
                && Path::new(path).is_file()
            {
                self.recent.retain(|recent| recent != path);
                self.recent.insert(0, path.clone());
            }
        }
        self.recent.truncate(16);
    }
    fn editable_reader_path(&self) -> Option<String> {
        if let Some(image) = &self.image_preview {
            return Some(image.path.clone());
        }
        self.active_office_preview_path()
            .map(str::to_owned)
            .or_else(|| {
                self.source.as_ref().and_then(|source| {
                    let path = Path::new(&source.path);
                    matches!(
                        Workspace::for_path(path),
                        Ok(Workspace::Writer | Workspace::Sheets | Workspace::Slides)
                    )
                    .then(|| source.path.clone())
                })
            })
    }
    fn current_reader_path(&self) -> Option<String> {
        if let Some(epub) = &self.epub_preview {
            return Some(epub.path.clone());
        }
        if let Some(archive) = &self.archive_preview {
            return Some(archive.path.clone());
        }
        if let Some(image) = &self.image_preview {
            return Some(image.path.clone());
        }
        if let Some(media) = &self.media {
            return Some(media.path.clone());
        }
        if let Some(source) = &self.source {
            return Some(source.path.clone());
        }
        let (_, id) = self.reader.active_ids()?;
        self.office_previews
            .get(&id)
            .cloned()
            .or_else(|| self.reader.session.get(id).and_then(|doc| doc.path.clone()))
    }
    fn active_office_preview_path(&self) -> Option<&str> {
        if self.source.is_some()
            || self.media.is_some()
            || self.image_preview.is_some()
            || (self.archive_preview.is_some() || self.epub_preview.is_some())
        {
            return None;
        }
        let (_, id) = self.reader.active_ids()?;
        self.office_previews.get(&id).map(String::as_str)
    }
    fn pick(&mut self, folder: bool, frame: &eframe::Frame, ctx: &egui::Context) {
        self.pick_filtered(folder, frame, ctx, workspace::EXTENSIONS);
    }
    fn pick_filtered(
        &mut self,
        folder: bool,
        frame: &eframe::Frame,
        ctx: &egui::Context,
        extensions: &'static [&'static str],
    ) {
        self.pick_filtered_with_mode(folder, frame, ctx, extensions, false);
    }
    fn pick_for_editor(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        const WRITER: &[&str] = &[
            "docx", "docm", "dotx", "dotm", "doc", "dot", "odt", "rtf", "md", "txt",
        ];
        const SHEETS: &[&str] = &["xlsx", "xlsm", "xltx", "xltm", "xlsb", "ods", "csv", "tsv"];
        const SLIDES: &[&str] = &["pptx", "potx", "ppsx", "deckcraft"];
        let extensions = match self.active {
            Workspace::Writer => WRITER,
            Workspace::Sheets => SHEETS,
            Workspace::Slides => SLIDES,
            Workspace::Images => workspace::IMAGE_EXTENSIONS,
            _ => return,
        };
        self.pick_filtered_with_mode(false, frame, ctx, extensions, true);
    }
    fn pick_filtered_with_mode(
        &mut self,
        folder: bool,
        frame: &eframe::Frame,
        ctx: &egui::Context,
        extensions: &'static [&'static str],
        edit: bool,
    ) {
        if self.picker.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title(if folder {
                "Choose a folder for Polymath"
            } else {
                "Open in Polymath"
            });
        let wake = ctx.clone();
        let future: std::pin::Pin<
            Box<dyn std::future::Future<Output = Option<rfd::FileHandle>> + Send>,
        > = if folder {
            Box::pin(dialog.pick_folder())
        } else {
            Box::pin(
                dialog
                    .add_filter("Supported files", extensions)
                    .add_filter("All files", &["*"])
                    .pick_file(),
            )
        };
        match std::thread::Builder::new()
            .name("Polymath file picker".into())
            .spawn(move || {
                let _ = tx.send(
                    pollster::block_on(future).map(|f| f.path().to_string_lossy().into_owned()),
                );
                wake.request_repaint();
            }) {
            Ok(_) => self.picker = Some((folder, edit, rx)),
            Err(e) => self.notice = Some(e.to_string()),
        }
    }
    fn poll_picker(&mut self, ctx: &egui::Context) {
        let answer = self
            .picker
            .as_ref()
            .and_then(|(folder, edit, rx)| match rx.try_recv() {
                Ok(v) => Some((*folder, *edit, v)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some((*folder, *edit, None)),
                _ => None,
            });
        if let Some((folder, edit, path)) = answer {
            self.picker = None;
            if let Some(path) = path {
                let result = if folder {
                    local_folders::add(&mut self.folders, path).map(|_| ())
                } else if edit {
                    self.open_for_edit(&path, ctx).map(|_| ())
                } else {
                    self.open(&path, ctx).map(|_| ())
                };
                if let Err(e) = result {
                    self.notice = Some(e);
                }
            }
        }
    }
    fn summary(&self) -> Value {
        json!({"application":"Polymath","workspace":self.active,"dark":self.dark,"dirtyWorkspaces":self.dirty_workspaces(),"quitConfirmation":self.quit_requested,"localFolders":self.folders,"recent":self.recent,"readerTabs":self.reader_tabs_json(),"source":self.source.as_ref().map(|file| json!({"path":file.path,"language":file.language,"lines":file.line_count()})),"imagePreview":self.image_preview.as_ref().map(|image| image.inspect()),"epubPreview":self.epub_preview.as_ref().map(|epub| epub.inspect()),"archivePreview":self.archive_preview.as_ref().map(|archive| archive.inspect()),"media":self.media.as_ref().map(|media| media.inspect()),"videoEditor":self.video_editor.inspect(),"editors":{"reader":self.reader.session.docs().len(),"writer":1,"sheets":self.sheets.session.documents().len(),"slides":self.slides.session.documents().len(),"images":self.images.session.catalog.len(),"video":self.video_editor.inspect()["clipCount"]},"imagesError":self.images_error})
    }
    fn reader_content_ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if let Some(source) = &mut self.source {
            source_view::show(ui, source, self.dark);
            if let Some(text) = source.take_read_aloud_request() {
                self.voice
                    .narration
                    .start_text(&text, &self.voice.voice, self.voice.rate_wpm);
            }
            self.selected_text_speech(ui.ctx(), false);
        } else if let Some(media) = &mut self.media {
            media.show(ui, self.dark);
        } else if let Some(image) = &mut self.image_preview {
            let path = image.path.clone();
            if image.show(ui, self.dark)
                && let Err(error) = self.open_for_edit(&path, ui.ctx())
            {
                self.notice = Some(error);
            }
        } else if let Some(epub) = &mut self.epub_preview {
            epub.show(
                ui,
                self.dark,
                !self.voice.panel_open
                    && !self.ai.visible
                    && self.notice.is_none()
                    && self.external_link.is_none()
                    && !self.quit_requested
                    && self.picker.is_none(),
            );
        } else if let Some(archive) = &mut self.archive_preview {
            archive.show(ui, frame, self.dark);
        } else if self.reader.active.is_none() {
            self.reader_landing(ui, frame);
        } else {
            self.reader.ui(ui, frame);
            self.selected_text_speech(ui.ctx(), true);
        }
    }
}
impl eframe::App for Polymath {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if !self.force_quit {
            let mut close_requested = false;
            for viewport in raw.viewports.values_mut() {
                viewport.events.retain(|e| {
                    if matches!(e, egui::ViewportEvent::Close) {
                        close_requested = true;
                        false
                    } else {
                        true
                    }
                });
            }
            if close_requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.close_main_window(ctx);
            }
            if self.quit_requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }
        let mut switch = None;
        let mut open = false;
        let recording_shortcut = self.recording_reader_shortcut
            || self.clipboard_history.recording_shortcut
            || self.clipboard_history.recording_read_aloud_shortcut;
        raw.events.retain(|e| {
            if recording_shortcut {
                return true;
            }
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = e
                && modifiers.command
            {
                match key {
                    egui::Key::Q => {
                        self.quit_requested = true;
                        return false;
                    }
                    egui::Key::O => {
                        open = true;
                        return false;
                    }
                    egui::Key::Comma => {
                        self.voice.panel_open = true;
                        return false;
                    }
                    egui::Key::Num0 => switch = Some(Workspace::Home),
                    egui::Key::Num1 => switch = Some(Workspace::Reader),
                    egui::Key::Num2 => switch = Some(Workspace::Writer),
                    egui::Key::Num3 => switch = Some(Workspace::Sheets),
                    egui::Key::Num4 => switch = Some(Workspace::Slides),
                    egui::Key::Num5 => switch = Some(Workspace::Images),
                    egui::Key::Num6 => switch = Some(Workspace::Tools),
                    egui::Key::Num7 => switch = Some(Workspace::Video),
                    egui::Key::Num8 => switch = Some(Workspace::Compress),
                    egui::Key::Num9 => switch = Some(Workspace::Whiteboard),
                    _ => {}
                }
                if switch.is_some() {
                    return false;
                }
            }
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = e
                && settings::shortcut_from_key(*key, *modifiers)
                    .is_some_and(|shortcut| shortcut == self.reader_shortcut)
            {
                switch = Some(Workspace::Reader);
                return false;
            }
            true
        });
        if let Some(w) = switch {
            self.next = Some(w);
        }
        if open {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("polymath-open"), true));
        }
        for f in std::mem::take(&mut raw.dropped_files) {
            if let Some(path) = f.path().to_str() {
                let result = if self.active == Workspace::Compress {
                    self.compressor.add(std::path::PathBuf::from(path))
                } else if self.active == Workspace::Whiteboard {
                    self.whiteboard.add_image_path(std::path::Path::new(path))
                } else {
                    self.open(path, ctx).map(|_| ())
                };
                if let Err(error) = result {
                    self.notice = Some(error);
                }
            }
        }
        if let Some(result) = self.voice.poll(ctx) {
            if result.workspace == self.active {
                if let Some(focus) = result.focus {
                    ctx.memory_mut(|memory| memory.request_focus(focus));
                    raw.events.push(egui::Event::Paste(result.text));
                    self.voice.notice =
                        "Transcript sent to the selected field. A copy is in Voice settings."
                            .into();
                } else if self.active != Workspace::Home {
                    // Canvas editors can hold their own selection without an egui text field.
                    // Let them receive Paste as ordinary editor input.
                    ctx.memory_mut(|memory| {
                        if let Some(id) = memory.focused() {
                            memory.surrender_focus(id);
                        }
                    });
                    raw.events.push(egui::Event::Paste(result.text));
                    self.voice.notice =
                        "Transcript sent to the current editor. A copy is in Voice settings."
                            .into();
                } else {
                    self.voice.panel_open = true;
                    self.voice.notice =
                        "No text field was selected. Copy the transcript from Voice settings."
                            .into();
                }
            } else {
                self.voice.panel_open = true;
                self.voice.notice = "The workspace changed during dictation. Copy the transcript from Voice settings.".into();
            }
        }
        voice::request_repaint(ctx, &self.voice);
        match self.active {
            Workspace::Reader
                if self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && (self.archive_preview.is_none() && self.epub_preview.is_none()) =>
            {
                self.reader.raw_input_hook(ctx, raw)
            }
            Workspace::Reader => {
                if let Some(reader_tabs::TabId::Pdf(id)) = self.reader_secondary_tab
                    && let Some(index) = self.reader.views.iter().position(|view| view.id == id)
                {
                    let previous = self.reader.active;
                    self.reader.active = Some(index);
                    self.reader.raw_input_hook(ctx, raw);
                    self.reader.active = previous;
                }
            }
            Workspace::Tools => self.reader.raw_input_hook(ctx, raw),
            Workspace::Writer => self.writer.raw_input_hook(raw),
            Workspace::Sheets => self.sheets.raw_input_hook(raw),
            Workspace::Slides => self.slides.raw_input_hook(raw),
            Workspace::Images => self.images.raw_input_hook(raw),
            _ => {}
        }
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(target_os = "android")]
        self.android_tick(ctx);
        #[cfg(target_os = "macos")]
        for event in self.apple.drain() {
            match event {
                fmv_macos_events::Event::Open(paths) => {
                    let has_paths = !paths.is_empty();
                    for p in paths {
                        if let Some(p) = p.to_str()
                            && let Err(e) = self.open(p, ctx)
                        {
                            self.notice = Some(e);
                        }
                    }
                    if has_paths {
                        Self::show_main_window(ctx);
                    }
                }
                fmv_macos_events::Event::Quit => self.quit_requested = true,
            }
        }
        if let Some(w) = self.next.take() {
            self.activate(w, ctx);
        }
        self.poll_picker(ctx);
        if ctx
            .data_mut(|d| d.remove_temp::<bool>(egui::Id::new("polymath-open")))
            .unwrap_or(false)
        {
            if self.active == Workspace::Compress {
                self.compressor.pick_files(frame, ctx);
            } else {
                self.pick(false, frame, ctx);
            }
        }
        self.poll_control(ctx, frame);
        match self.active {
            Workspace::Home => {}
            Workspace::Reader
                if self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && (self.archive_preview.is_none() && self.epub_preview.is_none()) =>
            {
                self.reader.logic(ctx, frame)
            }
            Workspace::Reader => {
                if let Some(reader_tabs::TabId::Pdf(id)) = self.reader_secondary_tab
                    && let Some(index) = self.reader.views.iter().position(|view| view.id == id)
                {
                    let previous = self.reader.active;
                    self.reader.active = Some(index);
                    self.reader.logic(ctx, frame);
                    self.reader.active = previous;
                }
            }
            Workspace::Tools => self.reader.logic(ctx, frame),
            Workspace::Writer => self.writer.logic(ctx),
            Workspace::Sheets => self.sheets.logic(ctx),
            Workspace::Slides => self.slides.logic(ctx),
            Workspace::Images => self.images.logic(ctx),
            Workspace::Video => {}
            Workspace::Compress => {}
            Workspace::Whiteboard | Workspace::Android => {}
        }
        if self.active == Workspace::Reader {
            if let Some(media) = &mut self.media {
                media.tick(ctx);
            }
            if let Some(image) = &mut self.image_preview {
                image.tick(ctx);
            }
            if let Some(reader_tabs::TabId::Preview(id)) = self.reader_secondary_tab
                && let Some(slot) = self
                    .inactive_reader_previews
                    .iter_mut()
                    .find(|slot| slot.id == id)
            {
                match &mut slot.preview {
                    reader_tabs::Preview::Media(media) => media.tick(ctx),
                    reader_tabs::Preview::Image(image) => image.tick(ctx),
                    _ => {}
                }
            }
        }
        self.video_editor.tick(ctx, self.active == Workspace::Video);
        self.compressor.tick(ctx);
        self.whiteboard.tick(ctx);
        for path in self.compressor.take_completed() {
            if let Some(path) = path.to_str() {
                self.recent.retain(|recent| recent != path);
                self.recent.insert(0, path.to_owned());
                self.recent.truncate(16);
                self.save_preferences();
            }
        }
        if let Some(result) = self.global_dictation.poll() {
            self.voice.last_transcript = result.text;
            self.voice.notice = if result.pasted {
                "Global dictation inserted in the focused app.".into()
            } else {
                "Global dictation copied to the clipboard. Paste it where you want it.".into()
            };
        }
        self.ai.poll(ctx);
        self.global_dictation.sync_language(&self.voice.language);
        for action in self.clipboard_history.poll() {
            match action {
                clipboard_history::ClipboardAction::OpenApp => {
                    Self::show_main_window(ctx);
                }
                clipboard_history::ClipboardAction::OpenReader => {
                    self.activate(Workspace::Reader, ctx);
                    Self::show_main_window(ctx);
                }
                clipboard_history::ClipboardAction::QuitApp => {
                    Self::show_main_window(ctx);
                    self.quit_requested = true;
                }
                clipboard_history::ClipboardAction::ReadSelection(text) => {
                    self.voice
                        .narration
                        .start_text(&text, &self.voice.voice, self.voice.rate_wpm);
                    ctx.request_repaint();
                }
                clipboard_history::ClipboardAction::StopReading => {
                    self.voice.narration.stop();
                    ctx.request_repaint();
                }
            }
        }
        let reading_label = if let Some(profile) = voicebox::profile_id(&self.voice.voice) {
            self.voice
                .voicebox
                .profiles
                .iter()
                .find(|voice| voice.id == profile)
                .map(|voice| voice.name.as_str())
                .unwrap_or("Cloned voice")
        } else {
            &self.voice.voice
        };
        self.clipboard_history.update_reading(
            self.voice
                .narration
                .hud_state(reading_label, self.home_state.reduce_motion),
        );
        if self
            .reading_memory
            .sync(&mut self.reader, &self.office_previews)
        {
            self.reading_memory_dirty = true;
        }
        if self.reading_memory_dirty && self.reading_memory_saved_at.elapsed().as_secs_f32() >= 2.0
        {
            self.save_preferences();
            self.reading_memory_dirty = false;
            self.reading_memory_saved_at = Instant::now();
        }
        self.sync_editor_recent(true);
        if self.recent_checked_at.elapsed().as_secs() >= 3 {
            self.recent_checked_at = Instant::now();
            if self.prune_missing_recent() {
                // Keep the editor history snapshots aligned so an old entry
                // cannot be promoted as fresh activity on the next frame.
                self.sync_editor_recent(false);
                self.save_preferences();
            }
        }
        if let Some(path) = self.video_editor.take_exported_path()
            && let Some(path) = path.to_str()
        {
            self.recent.retain(|recent| recent != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            self.save_preferences();
        }
        home_fonts::add_indic_system_fallbacks(ctx);
        // Editor appearance controls feed the shared palette as well as the top-bar toggle.
        let chosen_dark = match self.active {
            Workspace::Reader
                if self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && (self.archive_preview.is_none() && self.epub_preview.is_none()) =>
            {
                Some(self.reader.theme == pdfcraft_ui_egui::theme::ThemeKind::Dark)
            }
            Workspace::Tools => Some(self.reader.theme == pdfcraft_ui_egui::theme::ThemeKind::Dark),
            Workspace::Writer => match self.writer.ui.theme {
                wordcraft_ui_egui::theme::Appearance::Light => Some(false),
                wordcraft_ui_egui::theme::Appearance::Dark => Some(true),
                wordcraft_ui_egui::theme::Appearance::System => None,
            },
            Workspace::Sheets if !self.sheets.ui.system_theme => Some(self.sheets.ui.dark),
            Workspace::Slides => {
                Some(self.slides.ui.brightness == deckcraft_ui_egui::theme::Brightness::Dark)
            }
            Workspace::Images => Some(self.images.ui.settings.theme(None).is_dark()),
            _ => None,
        };
        if let Some(dark) = chosen_dark
            && dark != self.dark
        {
            self.set_dark(dark, ctx);
        }
        if self.writer.quit_requested {
            self.writer.quit_requested = false;
            self.quit_requested = true;
        }
        self.android_files.poll(ctx);
        if self.quit_requested {
            self.android_files.cancel();
            self.video_editor.stop_preview();
        }
        if self.quit_requested && self.dirty_workspaces().is_empty() {
            self.force_quit = true;
        }
        if self.force_quit && self.android_files.busy() {
            self.android_files.cancel();
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else if self.force_quit {
            #[cfg(target_os = "macos")]
            if !self.native_quit_scheduled {
                self.native_quit_scheduled = craft_quit::quit();
            }
            #[cfg(target_os = "android")]
            {
                // Keep the native event loop alive when leaving the task. Finishing
                // GameActivity cannot restart that loop in the same Android process.
                self.android_save_work();
                if let Some(root) = polymath_android_platform::files_dir() {
                    if let Err(error) = std::fs::write(root.join("background-request"), b"") {
                        self.notice = Some(format!("Could not background the app: {error}"));
                    }
                }
                self.force_quit = false;
                self.quit_requested = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            #[cfg(not(any(target_os = "macos", target_os = "android")))]
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.quit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        #[cfg(target_os = "macos")]
        craft_quit::on_close_request(ctx);
        self.dialogs.show(frame);
        self.collect_shots(ctx);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // egui's root UI spans the entire viewport, including Android system bars.
        // Lay out the mobile shell inside the live content insets (also updated by IME).
        let mut phone_ui;
        let ui = if self.mobile.enabled {
            let content = ui.ctx().content_rect();
            phone_ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("phone_content")
                    .max_rect(content),
            );
            phone_ui.set_clip_rect(content);
            &mut phone_ui
        } else {
            ui
        };
        if self.mobile.enabled {
            ui.painter()
                .rect_filled(ui.max_rect(), 0.0, ui_kit::chrome(self.dark).canvas);
        }
        if self.active == Workspace::Reader
            && ui.ctx().input(|input| input.key_pressed(egui::Key::F5))
            && let Some(path) = self.editable_reader_path()
            && Workspace::for_path(Path::new(&path)) == Ok(Workspace::Slides)
        {
            let from = if ui.ctx().input(|input| input.modifiers.shift) {
                self.reader
                    .active
                    .and_then(|index| self.reader.views.get(index))
                    .map(|view| view.current)
                    .unwrap_or(0)
            } else {
                0
            };
            if let Err(error) = self.present_slides(&path, from, ui.ctx()) {
                self.notice = Some(error);
            }
        }
        let full_screen = (self.active == Workspace::Slides && self.slides.show.is_some())
            || self.active == Workspace::Reader
                && (self.reader.full_screen
                    && self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && (self.archive_preview.is_none() && self.epub_preview.is_none())
                    || self.media.as_ref().is_some_and(|media| media.fullscreen)
                    || self
                        .epub_preview
                        .as_ref()
                        .is_some_and(|epub| epub.fullscreen)
                    || self
                        .image_preview
                        .as_ref()
                        .is_some_and(|image| image.fullscreen));
        let mut navigation_sheet = false;
        if !full_screen {
            if self.mobile.enabled {
                navigation_sheet = self.mobile_chrome(ui, frame);
            } else {
                self.bar(ui, frame);
            }
            if !navigation_sheet && self.active == Workspace::Reader {
                if self.reader_tabs_ui(ui) {
                    self.pick(false, frame, &ui.ctx().clone());
                }
            } else if !navigation_sheet
                && matches!(
                    self.active,
                    Workspace::Writer | Workspace::Sheets | Workspace::Slides | Workspace::Images
                )
            {
                self.editor_tabs_ui(ui, frame);
            }
        }
        // Do not let a hidden editor's floating controls escape its zero-height
        // canvas and cover the phone navigation sheet.
        if !navigation_sheet
            && self.active == Workspace::Reader
            && self.reader_secondary_tab.is_some()
            && !full_screen
        {
            ui.push_id(self.active.label(), |ui| self.reader_split_ui(ui, frame));
        } else if !navigation_sheet {
            ui.push_id(self.active.label(), |ui| match self.active {
                Workspace::Home if self.mobile.enabled => self.mobile_home(ui, frame),
                Workspace::Home => self.home(ui, frame),
                Workspace::Reader => self.reader_content_ui(ui, frame),
                Workspace::Tools => {
                    self.reader.ui(ui, frame);
                    self.selected_text_speech(ui.ctx(), true);
                }
                Workspace::Writer => {
                    self.writer.ui(ui);
                    self.collect_writer_replacements();
                }
                Workspace::Sheets => self.sheets.ui(ui),
                Workspace::Slides => self.slides.ui(ui),
                Workspace::Images => {
                    if let Some(error) = &self.images_error {
                        ui.heading("Images library unavailable");
                        ui.label(error);
                    } else {
                        self.images.ui(ui);
                    }
                }
                Workspace::Video => self.video_editor.show(ui, frame, self.dark),
                Workspace::Compress => self.compressor.show(ui, frame, self.dark),
                Workspace::Whiteboard => self.whiteboard.show(ui, frame, self.dark),
                Workspace::Android => self.android_files.show(ui, frame, self.dark),
            });
        }
        self.ai_window(ui.ctx());
        let requested = match self.active {
            Workspace::Writer => self.writer.external_url_requested.take(),
            Workspace::Sheets => self.sheets.external_url_requested.take(),
            Workspace::Slides => self.slides.external_url_requested.take(),
            _ => None,
        };
        if let Some(address) = requested {
            self.queue_external_link(address);
        }
        if let Some(address) = self.external_link.clone() {
            let colors = ui_kit::chrome(self.dark);
            let accent = Workspace::Reader.accent(self.dark);
            let email = address
                .get(..7)
                .is_some_and(|s| s.eq_ignore_ascii_case("mailto:"));
            let action = if email {
                "Open email app"
            } else {
                "Open in browser"
            };
            let mut decision = None;
            let modal = egui::Modal::new(egui::Id::new("polymath-external-link"))
                .frame(ui_kit::modal_frame(self.dark))
                .show(ui.ctx(), |ui| {
                    ui.set_width(
                        440.0_f32.min((ui.ctx().content_rect().width() - 64.0).max(160.0)),
                    );
                    ui.visuals_mut().override_text_color = Some(colors.ink);
                    ui.label(
                        egui::RichText::new("Open document link?")
                            .size(18.0)
                            .strong(),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new(if email {
                            "Continue in your default email app."
                        } else {
                            "Continue in your default browser."
                        })
                        .size(13.0)
                        .color(colors.muted),
                    );
                    ui.add_space(12.0);
                    if let Some(host) = pdfcraft_engine::links::display_host(&address) {
                        ui.label(egui::RichText::new(host.ascii).size(14.0).strong());
                        if host.mixed_scripts {
                            ui.colored_label(
                                if self.dark {
                                    egui::Color32::from_rgb(245, 153, 132)
                                } else {
                                    egui::Color32::from_rgb(160, 55, 40)
                                },
                                "This address mixes letters from different alphabets.",
                            );
                        }
                    }
                    egui::Frame::new()
                        .fill(colors.canvas)
                        .stroke(egui::Stroke::new(1.0, colors.line))
                        .corner_radius(8)
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(85.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&address).monospace().size(11.5),
                                        )
                                        .wrap()
                                        .selectable(true),
                                    );
                                });
                        });
                    ui.add_space(14.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new(action).color(
                                    if self.dark {
                                        egui::Color32::BLACK
                                    } else {
                                        egui::Color32::WHITE
                                    },
                                ))
                                .fill(accent)
                                .corner_radius(7)
                                .min_size(egui::vec2(108.0, 34.0)),
                            )
                            .clicked()
                        {
                            decision = Some(true);
                        }
                        if ui.button("Copy address").clicked() {
                            ui.ctx().copy_text(address.clone());
                            decision = Some(false);
                        }
                        if ui.button("Cancel").clicked() {
                            decision = Some(false);
                        }
                    });
                });
            if decision.is_none() && modal.should_close() {
                decision = Some(false);
            }
            if let Some(open) = decision {
                self.external_link = None;
                if open {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(address));
                }
            }
        }
        if self.quit_requested && !self.force_quit {
            let colors = ui_kit::chrome(self.dark);
            let danger = if self.dark {
                egui::Color32::from_rgb(245, 153, 132)
            } else {
                egui::Color32::from_rgb(163, 53, 42)
            };
            egui::Modal::new(egui::Id::new("polymath-quit"))
                .frame(ui_kit::modal_frame(self.dark))
                .show(ui.ctx(), |ui| {
                    for font in ui.style_mut().text_styles.values_mut() {
                        font.family = egui::FontFamily::Proportional;
                    }
                    ui.visuals_mut().override_text_color = Some(colors.ink);
                    ui.set_width(
                        420.0_f32.min((ui.ctx().content_rect().width() - 64.0).max(160.0)),
                    );
                    ui.label(egui::RichText::new("Unsaved work").size(18.0).strong());
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Review these workspaces before quitting.")
                            .size(13.0)
                            .color(colors.muted),
                    );
                    ui.add_space(12.0);
                    for w in self.dirty_workspaces() {
                        let icon =
                            egui::Image::new(w.icon()).fit_to_exact_size(egui::vec2(16.0, 16.0));
                        if ui
                            .add(
                                egui::Button::image_and_text(icon, format!("Review {}", w.label()))
                                    .min_size(egui::vec2(ui.available_width(), 34.0)),
                            )
                            .clicked()
                        {
                            self.quit_requested = false;
                            self.next = Some(w);
                        }
                    }
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Quitting without saving discards those changes.")
                            .size(12.0)
                            .color(colors.muted),
                    );
                    ui.add_space(13.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("Quit without saving").color(
                                        if self.dark {
                                            egui::Color32::BLACK
                                        } else {
                                            egui::Color32::WHITE
                                        },
                                    ),
                                )
                                .fill(danger)
                                .corner_radius(7)
                                .min_size(egui::vec2(150.0, 34.0)),
                            )
                            .clicked()
                        {
                            self.force_quit = true;
                            ui.ctx().request_repaint();
                        }
                        if ui.button("Keep working").clicked() {
                            self.quit_requested = false;
                        }
                    });
                });
        }
        if let Some(message) = self.notice.clone() {
            let colors = ui_kit::chrome(self.dark);
            let missing = message.strip_prefix("File not found: ");
            let modal = egui::Modal::new(egui::Id::new("polymath-notice"))
                .frame(ui_kit::modal_frame(self.dark)).show(ui.ctx(), |ui| {
                ui.set_width(420.0_f32.min((ui.ctx().content_rect().width() - 64.0).max(160.0)));
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(if missing.is_some() { "File unavailable" } else if message == "A copy was exported." { "Export complete" } else if message == "Export cancelled." { "Export cancelled" } else { "Couldn't complete the action" })
                        .size(18.0).strong().color(colors.ink));
                    ui.add_space(8.0);
                    if let Some(path) = missing {
                        ui.label(egui::RichText::new("The file may have moved or been deleted. It has been removed from Recent files.").size(13.0).color(colors.muted));
                        ui.add_space(12.0);
                        egui::Frame::NONE.fill(colors.canvas).stroke(egui::Stroke::new(1.0, colors.line))
                            .corner_radius(9).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                                ui.add(egui::Label::new(egui::RichText::new(path).size(12.0).color(colors.ink)).wrap().selectable(true));
                            });
                    } else {
                        ui.add(egui::Label::new(egui::RichText::new(&message).size(13.0).color(colors.muted)).wrap());
                    }
                    ui.add_space(16.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("Dismiss").color(colors.surface)).fill(colors.ink).stroke(egui::Stroke::NONE))
                            .on_hover_text("Close this notice").clicked() {
                            self.notice = None;
                        }
                    });
                });
            });
            if modal.should_close() {
                self.notice = None;
            }
        }
        self.issue_shots(ui.ctx());
        self.dialogs.show(frame);
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Title(format!(
                "Polymath — {}",
                self.active.label()
            )));
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_preferences();
        self.whiteboard.save();
        self.clipboard_history.shutdown();
        self.global_dictation.shutdown();
        self.reader.shutdown_recovery();
        if let Err(error) = self.images.session.close_library() {
            eprintln!("Polymath Images library could not be saved: {error}");
        }
        let _ = self.images.shutdown(std::time::Duration::from_secs(2));
    }
}

/// Entry called by the minimal Android host; all application code remains safe Rust.
#[cfg(target_os = "android")]
pub fn run_android(android: android_activity::AndroidApp) -> Result<(), String> {
    let files = android
        .internal_data_path()
        .ok_or("Android did not provide private storage")?;
    polymath_android_platform::initialize(files)?;
    let options = eframe::NativeOptions {
        android_app: Some(android),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Polymath",
        options,
        Box::new(move |cc| {
            let mut app = Polymath::new(&cc.egui_ctx);
            app.enable_mobile(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    let mut mobile_preview = false;
    let mut control_path = None;
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mobile-preview" => mobile_preview = true,
            "--control" => control_path = args.next().map(std::path::PathBuf::from),
            "--version" => {
                println!("Polymath {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" => {
                println!(
                    "Polymath [--mobile-preview] [--control <new-private-endpoint.json>] [files…]\nOne local window for PDFs, documents, spreadsheets, presentations and images."
                );
                return Ok(());
            }
            _ if arg.starts_with('-') => {
                eprintln!("Unknown option: {arg}");
                return Ok(());
            }
            _ => files.push(arg),
        }
    }
    #[cfg(target_os = "macos")]
    let (_registration, inbox) = fmv_macos_events::Registration::install();
    #[cfg(target_os = "macos")]
    let _reopen_registration = polymath_macos_reopen::Registration::install();
    #[cfg(target_os = "macos")]
    let reopen_registration = &_reopen_registration;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Polymath")
        .with_inner_size(if mobile_preview {
            [412.0, 850.0]
        } else {
            [1440.0, 900.0]
        })
        .with_min_inner_size(if mobile_preview {
            [320.0, 480.0]
        } else {
            [980.0, 650.0]
        })
        .with_app_id("local.polymath.app")
        .with_drag_and_drop(true);
    if let Ok(icon) =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/icons/polymath-1024.png"))
    {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Polymath",
        options,
        Box::new(move |cc| {
            #[cfg(target_os = "macos")]
            {
                let wake = cc.egui_ctx.clone();
                inbox.set_wake(move || wake.request_repaint());
                let wake = cc.egui_ctx.clone();
                reopen_registration.set_wake(move || {
                    Polymath::show_main_window(&wake);
                    wake.request_repaint();
                });
            }
            let mut app = Polymath::new(
                &cc.egui_ctx,
                #[cfg(target_os = "macos")]
                inbox,
            );
            if mobile_preview {
                app.enable_mobile(&cc.egui_ctx);
            }
            if let Some(path) = control_path {
                match control::start(path, cc.egui_ctx.clone()) {
                    Ok(s) => app.server = Some(s),
                    Err(e) => app.notice = Some(format!("Agent control was not started: {e}")),
                }
            }
            for path in files {
                if let Err(e) = app.open(&path, &cc.egui_ctx) {
                    app.notice = Some(e);
                }
            }
            #[cfg(target_os = "macos")]
            macos_window::show_later();
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    fn app(ctx: &egui::Context) -> Polymath {
        Polymath::new(
            ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        )
    }
    #[test]
    fn document_link_requests_accept_web_addresses_and_reject_local_files() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.queue_external_link("https://example.org/guide".into());
        assert_eq!(
            app.external_link.as_deref(),
            Some("https://example.org/guide")
        );
        app.external_link = None;
        app.queue_external_link("file:///private/notes.txt".into());
        assert!(app.external_link.is_none());
        assert!(app.notice.is_some());
    }
    #[test]
    fn reader_first_open_keeps_switchable_and_closable_file_tabs() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let dir = std::env::temp_dir().join(format!(
            "polymath-reader-tabs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        let note = dir.join("notes.md");
        let table = dir.join("budget.csv");
        let pdf = dir.join("book.pdf");
        std::fs::write(&note, "# Notes\nKeep this tab open.").expect("markdown");
        std::fs::write(&table, "Name,Amount\nPaper,12\n").expect("csv");
        std::fs::write(&pdf, b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF").expect("pdf");
        let note = note.to_string_lossy().into_owned();
        let table = table.to_string_lossy().into_owned();
        let pdf = pdf.to_string_lossy().into_owned();
        for path in [&note, &table, &pdf] {
            app.open(path, &ctx).expect("open in Reader");
            assert_eq!(app.active, Workspace::Reader);
            assert_eq!(app.current_reader_path().as_deref(), Some(path.as_str()));
        }
        assert_eq!(app.reader_tabs().len(), 3);
        assert_eq!(app.reader_tabs().iter().filter(|tab| tab.active).count(), 1);
        let note_id = app.find_reader_tab_by_path(&note).expect("note tab");
        let pdf_id = app.find_reader_tab_by_path(&pdf).expect("pdf tab");
        assert!(app.set_reader_secondary_tab(Some(note_id), &ctx));
        assert_eq!(app.reader_secondary_tab, Some(note_id));
        assert!(!app.set_reader_secondary_tab(Some(pdf_id), &ctx));
        assert!(app.select_reader_path(&note, &ctx));
        assert_eq!(app.current_reader_path().as_deref(), Some(note.as_str()));
        assert_eq!(app.reader_secondary_tab, Some(pdf_id));
        assert!(app.set_reader_secondary_tab(None, &ctx));
        assert!(app.select_reader_path(&table, &ctx));
        assert_eq!(app.current_reader_path().as_deref(), Some(table.as_str()));
        assert!(app.close_reader_tab(note_id, &ctx));
        assert_eq!(app.reader_tabs().len(), 2);
        assert!(!app.select_reader_path(&note, &ctx));
        assert!(app.close_reader_item(&ctx));
        assert_eq!(app.reader_tabs().len(), 1);
        assert_eq!(app.current_reader_path().as_deref(), Some(pdf.as_str()));
        std::fs::remove_dir_all(dir).expect("remove scratch directory");
    }
    #[test]
    fn missing_recent_file_is_pruned_on_open() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let path = format!("/missing/polymath-{}-not-here.pdf", std::process::id());
        app.recent.push(path.clone());
        assert!(app.open(&path, &ctx).is_err());
        assert!(!app.recent.contains(&path));
    }
    #[test]
    fn missing_recent_click_silently_prunes_every_history() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let missing = format!("/missing/polymath-{}-moved.pdf", std::process::id());
        let existing =
            std::env::temp_dir().join(format!("polymath-recent-existing-{}", std::process::id()));
        std::fs::write(&existing, b"file").expect("create existing file");
        let existing = existing.to_string_lossy().into_owned();
        app.recent.extend([missing.clone(), existing.clone()]);
        app.reader.recent.push(pdfcraft_ui_egui::RecentFile {
            name: "moved.pdf".into(),
            path: missing.clone(),
            pages: 1,
            size: 0,
        });
        app.writer.ui.recent.push(missing.clone());
        app.sheets.ui.recent.push(missing.clone());
        app.slides.ui.recent.push(missing.clone());

        assert!(app.open_recent_or_prune(&missing, &ctx).is_ok());
        assert_eq!(app.recent, [existing.clone()]);
        assert!(app.reader.recent.is_empty());
        assert!(app.writer.ui.recent.is_empty());
        assert!(app.sheets.ui.recent.is_empty());
        assert!(app.slides.ui.recent.is_empty());
        assert!(app.notice.is_none());
        std::fs::remove_file(existing).expect("remove existing file");
    }
    #[test]
    fn reader_selects_remaining_preview_after_confirmed_pdf_close() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let dir = std::env::temp_dir().join(format!(
            "polymath-reader-close-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        let note = dir.join("remaining.txt");
        std::fs::write(&note, "Keep reading").expect("text fixture");
        let note = note.to_string_lossy().into_owned();
        app.open(&note, &ctx).expect("open text");
        let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
        app.stash_reader_preview(&ctx);
        app.reader
            .open_bytes("temporary.pdf", None, pdf.to_vec())
            .expect("open PDF");
        app.sync_reader_tabs();
        assert!(matches!(
            app.active_reader_tab(),
            Some(reader_tabs::TabId::Pdf(_))
        ));
        let index = app.reader.active.expect("active PDF");
        app.reader.close_tab(index); // The save prompt resolves through this same Reader close path.
        app.ensure_reader_tab(&ctx);
        assert_eq!(app.current_reader_path().as_deref(), Some(note.as_str()));
        assert_eq!(app.reader_tabs().len(), 1);
        std::fs::remove_dir_all(dir).expect("remove scratch directory");
    }
    #[test]
    fn slideshow_ends_when_native_fullscreen_exits_but_waits_for_entry() {
        let ctx = egui::Context::default();
        let mut slides = app(&ctx).slides;
        slides
            .run("file.new", serde_json::json!({}))
            .expect("new deck");
        slides.start_show(0, false);
        slides.show.as_mut().expect("show").presenter = false;
        let mut frame = |fullscreen: bool| {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .expect("root")
                .fullscreen = Some(fullscreen);
            let _ = ctx.run_ui(input, |ui| {
                deckcraft_ui_egui::show::ui(&mut slides, ui);
            });
            slides.show.is_some()
        };
        assert!(frame(false), "wait for the native fullscreen animation");
        assert!(frame(true), "continue while fullscreen");
        assert!(!frame(false), "native Escape must return to the editor");
    }

    #[test]
    fn presentation_fullscreen_fits_one_slide_and_restores_reader_view() {
        use pdfcraft_ui_egui::canvas::{Fit, PageLayout};
        let ctx = egui::Context::default();
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new();
        let bytes = reader.session.create_blank(960.0, 540.0, 3).unwrap();
        reader
            .open_bytes("slides-preview.pdf", None, bytes.as_ref().clone())
            .unwrap();
        let index = reader.active.unwrap();
        let view = &mut reader.views[index];
        view.presentation = true;
        view.set_layout(PageLayout::TwoUp);
        view.set_zoom(1.4);
        view.go_to_page(1);

        reader.set_full_screen(&ctx, true);
        reader.set_full_screen(&ctx, true); // Repeated requests must not replace the saved view.
        let view = &mut reader.views[index];
        assert_eq!(
            (view.layout, view.fit, view.current),
            (PageLayout::Single, Fit::Page, 1)
        );
        view.step_page(true);
        assert_eq!(view.current, 2);
        reader.set_full_screen(&ctx, false);
        let view = &reader.views[index];
        assert_eq!(
            (view.layout, view.fit, view.current),
            (PageLayout::TwoUp, Fit::None, 2)
        );
        assert_eq!(view.zoom, 1.4);
        assert!(!reader.session.get(view.id).unwrap().dirty);

        reader.views[index].presentation = false;
        reader.set_full_screen(&ctx, true);
        assert_eq!(
            reader.views[index].layout,
            PageLayout::TwoUp,
            "ordinary PDFs keep their reading layout"
        );
        reader.set_full_screen(&ctx, false);
    }

    #[test]
    fn editor_histories_and_new_saves_appear_in_home_recent() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let dir = std::env::temp_dir().join(format!("polymath-home-recent-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create scratch folder");
        let names = [
            "already-open.pdf",
            "draft.docx",
            "budget.csv",
            "slides.pptx",
            "new.docx",
        ];
        let paths = names.map(|name| dir.join(name).to_string_lossy().into_owned());
        for path in &paths {
            std::fs::write(path, b"test").expect("create synthetic file");
        }
        app.recent.push(paths[0].clone());
        app.reader.recent.push(pdfcraft_ui_egui::RecentFile {
            name: names[0].into(),
            path: paths[0].clone(),
            pages: 1,
            size: 4,
        });
        app.writer.ui.recent.push(paths[1].clone());
        app.sheets.ui.recent.push(paths[2].clone());
        app.slides.ui.recent.push(paths[3].clone());
        app.sync_editor_recent(false);
        assert_eq!(
            app.recent,
            paths[..4],
            "the existing Home order stays first and each editor adds its files"
        );

        app.writer.ui.recent.insert(0, paths[4].clone());
        app.sync_editor_recent(true);
        assert_eq!(
            app.recent.first(),
            Some(&paths[4]),
            "a newly saved document reaches the top of Home"
        );
        app.sync_editor_recent(true);
        assert_eq!(
            app.recent.iter().filter(|path| *path == &paths[4]).count(),
            1
        );
        std::fs::remove_dir_all(dir).expect("remove synthetic files");
    }
    #[test]
    fn workspace_switches_preserve_three_documents_and_undo() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        assert!(
            app.writer
                .execute("text.insert", json!({"text":"Keep this draft."}))
                .is_ok()
        );
        app.sheets.session.new_workbook();
        assert!(
            app.sheets
                .run("cell.set", json!({"cell":"A1","input":"42"}))
                .is_ok()
        );
        assert!(app.slides.run("file.new", json!({})).is_ok());
        assert!(app.slides.run("slide.new", json!({})).is_ok());
        let words = app.writer.session.word_count();
        let undo = app.writer.session.undo_depth();
        let sheet = app
            .sheets
            .session
            .run("cell.get", json!({"cell":"A1"}))
            .expect("read cell");
        let slides = app
            .slides
            .session
            .execute("document.inspect", &json!({}))
            .expect("inspect deck");
        for _ in 0..3 {
            for w in Workspace::ALL {
                app.activate(w, &ctx);
            }
        }
        assert_eq!(app.writer.session.word_count(), words);
        assert_eq!(app.writer.session.undo_depth(), undo);
        assert_eq!(
            app.sheets
                .session
                .run("cell.get", json!({"cell":"A1"}))
                .expect("read retained cell"),
            sheet
        );
        assert_eq!(
            app.slides
                .session
                .execute("document.inspect", &json!({}))
                .expect("retained deck"),
            slides
        );
        assert!(app.dirty_workspaces().contains(&Workspace::Writer));
        assert!(app.dirty_workspaces().contains(&Workspace::Sheets));
        assert!(app.dirty_workspaces().contains(&Workspace::Slides));
        assert!(app.writer.session.undo());
        assert_eq!(app.writer.session.word_count(), 0);
    }
    #[test]
    fn native_close_is_guarded_when_menu_bar_is_unavailable() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.writer
            .execute("text.insert", json!({"text":"Unsaved"}))
            .expect("insert");
        assert_eq!(app.active, Workspace::Home);
        let mut raw = egui::RawInput::default();
        raw.viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .events
            .push(egui::ViewportEvent::Close);
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert!(app.quit_requested);
        assert!(!app.force_quit);
        assert!(
            raw.viewports
                .values()
                .all(|v| !v.events.contains(&egui::ViewportEvent::Close))
        );
        assert_eq!(app.writer.session.word_count(), 1);
    }

    #[test]
    fn reader_shortcut_uses_saved_key_and_releases_previous_key() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let key_event = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut raw = egui::RawInput::default();
        raw.events
            .push(key_event(egui::Key::R, egui::Modifiers::COMMAND));
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert_eq!(app.next, Some(Workspace::Reader));
        assert!(raw.events.is_empty());

        app.next = None;
        app.reader_shortcut = "ctrl+option+k".into();
        let mut raw = egui::RawInput::default();
        raw.events
            .push(key_event(egui::Key::R, egui::Modifiers::COMMAND));
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert_eq!(app.next, None);
        assert_eq!(raw.events.len(), 1);

        let mut raw = egui::RawInput::default();
        raw.events.push(key_event(
            egui::Key::K,
            egui::Modifiers {
                ctrl: true,
                alt: true,
                ..Default::default()
            },
        ));
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert_eq!(app.next, Some(Workspace::Reader));
        assert!(raw.events.is_empty());
    }
    #[test]
    fn all_editor_fonts_survive_repeated_real_ui_passes() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        harness.run_steps(4);
        for w in [
            Workspace::Writer,
            Workspace::Sheets,
            Workspace::Slides,
            Workspace::Reader,
            Workspace::Home,
            Workspace::Writer,
            Workspace::Sheets,
            Workspace::Home,
        ] {
            harness.state_mut().next = Some(w);
            harness.run_steps(5);
            assert_eq!(harness.state().active, w);
        }
    }
    #[test]
    fn settings_gear_collects_app_preferences() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        harness.run_steps(4);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Switch to dark mode")
                .is_none()
        );
        harness
            .get_by_role_and_label(Role::Button, "Settings")
            .click();
        harness.run_steps(3);
        assert!(harness.state().voice.panel_open);
        let light = harness.get_by_role_and_label(Role::Button, "Light").rect();
        let dark = harness.get_by_role_and_label(Role::Button, "Dark").rect();
        let done = harness.get_by_role_and_label(Role::Button, "Done").rect();
        let voice = harness.get_by_role_and_label(Role::Button, "Voice").rect();
        let viewport = harness.ctx.content_rect();
        for rect in [light, dark, done, voice] {
            assert!(
                viewport.contains_rect(rect),
                "Settings control escaped the viewport: {rect:?}"
            );
        }
        assert!(light.right() <= dark.left());
        assert!(done.bottom() < light.top());
        assert!(voice.right() < light.left());
        harness.get_by_role_and_label(Role::Button, "Dark").click();
        harness.run_steps(3);
        assert!(harness.state().dark);
        harness.get_by_role_and_label(Role::Button, "Light").click();
        harness.run_steps(3);
        assert!(!harness.state().dark);
        harness.get_by_role_and_label(Role::Button, "Voice").click();
        harness.run_steps(2);
        assert_eq!(harness.state().settings_page, settings::Page::Voice);
        harness
            .get_by_role_and_label(Role::Button, "Files & privacy")
            .click();
        harness.run_steps(2);
        assert_eq!(harness.state().settings_page, settings::Page::Files);
        harness
            .get_by_role_and_label(Role::Button, "Info & defaults")
            .click();
        harness.run_steps(2);
        assert_eq!(harness.state().settings_page, settings::Page::Info);
    }

    #[test]
    fn toolbar_mic_appears_only_in_text_editing_workspaces() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        for (workspace, expected) in [
            (Workspace::Home, false),
            (Workspace::Reader, false),
            (Workspace::Writer, true),
            (Workspace::Sheets, true),
            (Workspace::Slides, true),
            (Workspace::Tools, true),
            (Workspace::Images, false),
            (Workspace::Video, false),
        ] {
            harness.state_mut().next = Some(workspace);
            harness.run_steps(5);
            assert_eq!(harness.state().active, workspace);
            assert_eq!(
                harness
                    .query_by_role_and_label(Role::Button, "Dictate into the selected text field")
                    .is_some(),
                expected,
                "mic visibility in {workspace:?}"
            );
        }
    }
}
