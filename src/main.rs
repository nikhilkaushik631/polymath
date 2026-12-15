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
#[cfg(not(target_os = "android"))]
mod android_files;
#[cfg(any(target_os = "android", test))]
mod android_voice;
mod archive_view;
mod audio;
mod audiobook;
mod automation;
#[cfg(not(target_os = "android"))]
mod business_document_chrome;
#[cfg(not(target_os = "android"))]
mod business_document_preview;
#[cfg(not(target_os = "android"))]
mod business_document_render;
#[cfg(not(target_os = "android"))]
mod business_documents;
mod clipboard_history;
mod compress_engine;
mod compress_view;
mod control;
mod editor_tabs;
mod epub_document;
mod epub_view;
mod external_tools;
mod file_dialogs;
mod global_dictation;
mod home;
mod home_fonts;
mod home_view;
mod html_presentation;
mod html_presentation_ui;
mod icon_data;
mod icons;
#[cfg(not(target_os = "android"))]
mod image_tools;
#[cfg(not(target_os = "android"))]
mod image_tools_core;
mod image_tools_host;
mod image_view;
#[cfg(test)]
mod interleave_host_tests;
mod latex;
mod latex_ui;
mod local_folders;
#[cfg(target_os = "macos")]
mod macos_window;
mod media_queue;
#[cfg(not(target_os = "android"))]
mod media_tools;
#[cfg(not(target_os = "android"))]
mod media_tools_core;
mod media_tools_host;
mod media_view;
mod mobile;
mod mobile_forms;
mod office_preview;
#[cfg(test)]
mod pdf_dialog_layout_tests;
#[cfg(test)]
mod pdf_properties_layout_tests;
mod pdf_tool_catalogue;
mod pdf_tools_dashboard;
#[cfg(test)]
mod pdf_watermark_layout_tests;
mod platform_paths;
mod qr_camera;
mod reader_memory;
mod reader_tabs;
mod services;
mod settings;
mod source_view;
mod storage;
mod theme_button;
mod ui_kit;
mod utilities;
mod utilities_design_preview;
#[cfg(target_os = "macos")]
mod utilities_icons_decoder;
#[cfg(not(target_os = "android"))]
mod utilities_regex_worker;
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
    captured: Option<Receiver<std::sync::Arc<egui::ColorImage>>>,
}
struct Polymath {
    mobile: mobile::MobileState,
    reader: pdfcraft_ui_egui::PdfCraftApp,
    source: Option<source_view::SourceFile>,
    html_viewer: html_presentation_ui::HtmlViewer,
    latex: latex::Compiler,
    latex_ready: Option<latex::CompiledPdf>,
    latex_previews: HashMap<pdfcraft_engine::DocId, String>,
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
    office_jobs: office_preview::Previews,
    office_focus: Option<(String, Option<reader_tabs::TabId>)>,
    writer: wordcraft_ui_egui::WordApp,
    pending_editor_close: Option<(editor_tabs::Target, String)>,
    sheets: gridcraft_ui_egui::SheetApp,
    slides: deckcraft_ui_egui::SlideApp,
    images: lightcraft_ui_egui::LightcraftApp,
    #[cfg(not(target_os = "android"))]
    image_tools: image_tools::ImageTools,
    #[cfg(not(target_os = "android"))]
    image_tools_visible: bool,
    image_tabs: Vec<lightcraft_engine::catalog::PhotoId>,
    images_error: Option<String>,
    video_editor: video_editor::VideoEditor,
    #[cfg(not(target_os = "android"))]
    media_tools: media_tools::MediaTools,
    #[cfg(not(target_os = "android"))]
    media_tools_visible: bool,
    compressor: compress_view::CompressView,
    utilities: utilities::Utilities,
    pdf_tools: pdf_tools_dashboard::PdfToolsDashboard,
    #[cfg(not(target_os = "android"))]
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
    audiobook: audiobook::Audiobook,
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
    pdf_control: Sender<craft::automation::ControlRequest>,
    writer_control: Sender<craft::automation::ControlRequest>,
    images_control: Sender<lightcraft_ui_egui::control::ControlRequest>,
    editor_pending: Vec<(Receiver<Value>, Sender<Value>, Instant)>,
    shots: Vec<Shot>,
    #[cfg(target_os = "macos")]
    apple: fmv_macos_events::Inbox,
}
impl Polymath {
    fn close_main_window(&mut self, ctx: &egui::Context) -> bool {
        self.video_editor.stop_preview();
        self.html_viewer.hide();
        if cfg!(target_os = "macos")
            && (self.clipboard_history.menu_bar_available() || self.global_dictation.running())
        {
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
        #[cfg(target_os = "windows")]
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        #[cfg(target_os = "macos")]
        macos_window::show_later();
    }

    fn utilities_interaction_allowed(&self, ctx: &egui::Context) -> bool {
        self.active == Workspace::Utilities
            && ctx.viewport_id() == egui::ViewportId::ROOT
            && ctx.input(|input| input.viewport().focused.unwrap_or(false))
            && !self.voice.panel_open
            && !self.ai.visible
            && self.notice.is_none()
            && self.external_link.is_none()
            && self.pending_editor_close.is_none()
            && !self.quit_requested
            && self.picker.is_none()
            && !self.recording_reader_shortcut
            && !self.clipboard_history.recording_shortcut
            && !self.clipboard_history.recording_read_aloud_shortcut
            && !ctx.memory(|memory| memory.top_modal_layer().is_some())
    }

    fn time_shortcuts_allowed(&self, ctx: &egui::Context) -> bool {
        self.utilities_interaction_allowed(ctx) && !egui::Popup::is_any_open(ctx)
    }

    fn reader_narration_available(&self) -> bool {
        if self.active != Workspace::Reader {
            return false;
        }
        if let Some(source) = &self.source {
            return source.speech_text().is_some();
        }
        if let Some(book) = &self.epub_preview {
            return book.speech_text().is_some();
        }
        self.media.is_none()
            && self.image_preview.is_none()
            && self.archive_preview.is_none()
            && self.reader.active_ids().is_some()
            && self
                .reader
                .active
                .and_then(|index| self.reader.views.get(index))
                .is_some_and(|view| view.has_readable_page_text(view.current()))
    }

    fn start_reader_narration(&mut self, ctx: &egui::Context) {
        if !voice::narration_available_in_ui(ctx) || !self.reader_narration_available() {
            return;
        }
        let text = self
            .source
            .as_ref()
            .and_then(|source| source.speech_text())
            .or_else(|| {
                self.epub_preview
                    .as_ref()
                    .and_then(|book| book.speech_text())
            });
        if let Some(text) = text {
            self.voice
                .narration
                .start_text(&text, &self.voice.voice, self.voice.rate_wpm);
        } else if let Some((index, id)) = self.reader.active_ids()
            && let Some(doc) = self.reader.session.docs().iter().find(|doc| doc.id == id)
        {
            self.voice.narration.start(
                doc.export_source(),
                self.reader.views[index].current(),
                &self.voice.voice,
                self.voice.rate_wpm,
            );
        }
        ctx.request_repaint();
    }

    fn selected_text_speech(&mut self, ctx: &egui::Context, allow_pdf_selection: bool) {
        if cfg!(target_os = "android")
            || !voice::narration_available_in_ui(ctx)
            || self.voice.panel_open
            || self.voice.voice.is_empty()
        {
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

    fn attach_native_window(&mut self, cc: &eframe::CreationContext<'_>) {
        if let Some(window) = cc.winit_window().cloned() {
            // Query at each show start so hot-plugging a display takes effect.
            self.slides.services.displays = Some(Box::new(move || {
                connected_display_count(window.available_monitors())
            }));
        }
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
        let reader_recovery = if cfg!(test) || std::env::var_os("POLYMATH_NO_PREFS").is_some() {
            None
        } else {
            platform_paths::data_dir().map(|p| p.join("recovery/reader"))
        };
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new_in_host(ctx, reader_recovery);
        reader.host_tabs = true;
        reader.os_key_store_ids = cfg!(target_os = "macos");
        reader.host_external_links = true;
        let (pdf_control, pdf_requests) = std::sync::mpsc::channel();
        reader.attach_control(craft::automation::ControlChannel::new(pdf_requests), None);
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
        let (images_control, images_requests) = std::sync::mpsc::channel();
        let mut images =
            lightcraft_ui_egui::LightcraftApp::new(image_session, services::images(ctx))
                .with_control(images_requests);
        images.embedded_host = true;
        images.ui.left_width = 200.0;
        images.ui.right_width = 250.0;
        let (writer_control, writer_requests) = std::sync::mpsc::channel();
        let mut writer = wordcraft_ui_egui::WordApp::new(
            wordcraft_engine::Session::new(wordcraft_doc::Document::new()),
            services::writer(&hook),
        )
        .with_host(hook)
        .with_control(craft::automation::ControlChannel::new(writer_requests));
        writer.host_external_links = true;
        writer.use_host_file_tabs();
        let mut sheets = gridcraft_ui_egui::SheetApp::new(
            gridcraft_engine::Session::new(),
            services::sheets(ctx),
        );
        sheets.host_external_links = true;
        sheets.embedded_host = true;
        sheets.ui.interface_scale = 125;
        let mut slides = deckcraft_ui_egui::SlideApp::new(
            deckcraft_engine::Session::new(),
            services::slides(ctx),
        );
        slides.host_external_links = true;
        slides.embedded_host = true;
        // Present opens the audience's slide-only view. Notes and elapsed time
        // belong to the explicitly enabled Presenter View, not the default.
        slides.ui.presenter_view = false;
        let mut app = Self {
            mobile: mobile::MobileState::default(),
            reader,
            source: None,
            html_viewer: html_presentation_ui::HtmlViewer::default(),
            latex: latex::Compiler::default(),
            latex_ready: None,
            latex_previews: HashMap::new(),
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
            office_jobs: office_preview::Previews::default(),
            office_focus: None,
            writer,
            pending_editor_close: None,
            sheets,
            slides,
            images,
            #[cfg(not(target_os = "android"))]
            image_tools: image_tools::ImageTools::default(),
            #[cfg(not(target_os = "android"))]
            image_tools_visible: false,
            image_tabs: Vec::new(),
            images_error,
            video_editor: video_editor::VideoEditor::new(),
            #[cfg(not(target_os = "android"))]
            media_tools: media_tools::MediaTools::default(),
            #[cfg(not(target_os = "android"))]
            media_tools_visible: false,
            compressor: compress_view::CompressView::default(),
            utilities: utilities::Utilities::default(),
            pdf_tools: pdf_tools_dashboard::PdfToolsDashboard::default(),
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
            #[cfg(not(target_os = "android"))]
            android_files: android_files::AndroidFiles::default(),
            notice: None,
            external_link: None,
            voice: voice::Voice::default(),
            audiobook: audiobook::Audiobook::default(),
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
            writer_control,
            images_control,
            editor_pending: vec![],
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
        if cfg!(any(target_os = "macos", target_os = "windows"))
            && app.global_dictation.enabled
            && std::env::var_os("POLYMATH_NO_PREFS").is_none()
            && !cfg!(test)
        {
            app.global_dictation
                .set_enabled(true, ctx, &app.voice.language);
        }
        if clipboard_history::ClipboardHistory::global_actions_supported()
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
            Workspace::Writer => self.writer.has_unsaved_documents_in_host(),
            Workspace::Sheets => {
                self.sheets.editor.is_some()
                    || self.sheets.text_box_editor.is_some()
                    || self.sheets.session.documents().iter().any(|d| d.is_dirty())
            }
            Workspace::Slides => self.slides.session.documents().iter().any(|d| d.is_dirty()),
            Workspace::Images => {
                self.image_tools_has_work()
                    || self.images.session.unsaved().is_some()
                    || !self
                        .images
                        .session
                        .activity
                        .running_cancellable()
                        .is_empty()
            }
            Workspace::Video => {
                self.media_tools_has_work()
                    || self.video_editor.has_unsaved_work()
                    || self.video_editor.has_export_running()
            }
            Workspace::Compress => self.compressor.has_running(),
            Workspace::Utilities => self.utilities.has_unsaved_work(),
            Workspace::Whiteboard => self.whiteboard.has_unsaved_work(),
            Workspace::Android => self.desktop_transfer_busy(),
        }
    }
    fn desktop_transfer_busy(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            self.android_files.busy()
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }
    fn dirty_workspaces(&self) -> Vec<Workspace> {
        Workspace::ALL
            .into_iter()
            .filter(|w| self.dirty(*w))
            .collect()
    }
    fn activate(&mut self, w: Workspace, ctx: &egui::Context) {
        let w = if (self.mobile.enabled || !cfg!(target_os = "macos")) && w == Workspace::Android {
            Workspace::Home
        } else {
            w
        };
        if self.active == w {
            return;
        }
        if self.active == Workspace::Utilities {
            self.utilities.suspend();
        }
        if self.active == Workspace::Video {
            self.video_editor.stop_preview();
            self.stop_media_tool_playback();
        }
        self.pending_editor_close = None;
        if self.active == Workspace::Reader && w != Workspace::Reader {
            if let Some(state) = self.source.as_mut().and_then(|source| source.html.as_mut()) {
                state.end_show();
            }
            self.html_viewer.hide();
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
                | Workspace::Utilities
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
                    self.reader.activate_in_host(ctx);
                }
            }
            Workspace::Tools => {
                self.pdf_tools.browse();
                self.reader.host_read_only = false;
                self.reader.host_tabs = false;
                self.reader.host_tools_workspace = true;
                self.reader.mode = pdfcraft_ui_egui::Mode::AllTools;
                self.reader.default_mode = pdfcraft_ui_egui::Mode::AllTools;
                self.reader.left = pdfcraft_ui_egui::LeftPanel::AllTools;
                self.reader.set_left_open(true);
                self.reader.all_tools_expanded = true;
                self.reader.activate_in_host(ctx);
            }
            Workspace::Writer => self.writer.activate_in_host(ctx),
            Workspace::Sheets => self.sheets.activate_in_host(),
            Workspace::Slides => self.slides.activate_in_host(),
            Workspace::Images => self.images.activate_in_host(ctx),
            Workspace::Video => {
                home_fonts::install(ctx);
                self.home_theme(ctx);
            }
            Workspace::Compress | Workspace::Utilities => {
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
        use craft::theme::ModeChoice as P;
        use deckcraft_ui_egui::theme::Brightness as S;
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
            | Workspace::Utilities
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
        ui_kit::apply_app_theme(ctx, self.dark);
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
            self.pdf_tools.hide();
            self.reader.open_recent(path);
            self.reader.mode = pdfcraft_ui_egui::Mode::Edit;
            self.reader.default_mode = pdfcraft_ui_egui::Mode::Edit;
            self.reader.left = pdfcraft_ui_egui::LeftPanel::Tool("edit");
            self.reader.set_left_open(true);
            self.reader.choose_right_panel(None);
            self.sync_reader_tabs();
            self.recent.retain(|recent| recent != path);
            self.recent.insert(0, path.to_owned());
            self.recent.truncate(16);
            return Ok(json!({"workspace":"tools","requested":path}));
        }
        if workspace::is_video_path(Path::new(path)) {
            self.video_editor.add_clip_path(path.into(), ctx)?;
            self.show_video_timeline();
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
            Some(media_view::MediaView::open_for_playback(p)?)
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
                    self.reader.activate_in_host(ctx);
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
                    self.show_photo_editor();
                    lightcraft_ui_egui::import::start_paths(&mut self.images, vec![path.into()])?;
                    self.images.ui.view = lightcraft_ui_egui::state::ViewMode::Detail;
                }
                Workspace::Tools => {
                    self.reader.open_recent(path);
                    self.reader.mode = pdfcraft_ui_egui::Mode::Edit;
                    self.reader.default_mode = pdfcraft_ui_egui::Mode::Edit;
                    self.reader.left = pdfcraft_ui_egui::LeftPanel::Tool("edit");
                    self.reader.set_left_open(true);
                    self.reader.choose_right_panel(None);
                    self.sync_reader_tabs();
                }
                Workspace::Home
                | Workspace::Reader
                | Workspace::Video
                | Workspace::Compress
                | Workspace::Utilities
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
        self.office_focus = None;
        let file = Path::new(path);
        if !file.is_file() {
            self.recent.retain(|item| item != path);
            return Err(format!("File not found: {path}"));
        }
        if self.select_reader_path(path, ctx) {
            if let Some(media) = &mut self.media {
                media.play_audio_when_ready();
            }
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
                | "ppt"
                | "pot"
                | "pps"
                | "deckcraft"
                | "slidecraft"
        ) {
            self.office_jobs.enqueue(path)?;
            self.office_focus = Some((path.to_owned(), self.active_reader_tab()));
            self.activate(Workspace::Reader, ctx);
            ctx.request_repaint();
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
    fn finish_office_preview(
        &mut self,
        path: &str,
        pdf: Vec<u8>,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        let file = Path::new(path);
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Document");
        self.stash_reader_preview(ctx);
        self.reader.host_read_only = true;
        self.reader.host_tabs = true;
        self.reader
            .open_bytes(ctx, &format!("{name} · preview.pdf"), None, pdf)?;
        let (index, id) = self
            .reader
            .active_ids()
            .ok_or("The office preview did not open")?;
        if let Some(view) = self.reader.views.get_mut(index) {
            view.host_slide_preview = Workspace::for_path(file) == Ok(Workspace::Slides);
            if view.host_slide_preview {
                view.view.fit = craft::pages::Fit::Page;
            }
        }
        self.office_previews.insert(id, path.to_owned());
        self.sync_reader_tabs();
        if self.active == Workspace::Reader {
            self.reader.activate_in_host(ctx);
        } else {
            self.activate(Workspace::Reader, ctx);
        }
        Ok(())
    }

    fn poll_office_preview(&mut self, ctx: &egui::Context) {
        let Some((path, result)) = self.office_jobs.poll(ctx) else {
            return;
        };
        let workspace = self.active;
        let tab = self.active_reader_tab();
        let focus = workspace == Workspace::Reader
            && self
                .office_focus
                .as_ref()
                .is_some_and(|(requested, previous)| requested == &path && *previous == tab);
        if let Err(error) = result.and_then(|pdf| self.finish_office_preview(&path, pdf, ctx)) {
            self.notice = Some(format!(
                "{}: {error}",
                Path::new(&path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
            ));
        }
        if !focus {
            if let Some(tab) = tab {
                self.select_reader_tab(tab, ctx);
            }
            self.activate(workspace, ctx);
        }
        if self
            .office_focus
            .as_ref()
            .is_some_and(|(requested, _)| requested == &path)
        {
            self.office_focus = None;
        }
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
        #[cfg(not(target_os = "android"))]
        if !folder && self.active == Workspace::Images && self.image_tools_visible {
            if let Err(error) = self.image_tools.pick_files(frame, ctx) {
                self.notice = Some(error);
            }
            return;
        }
        #[cfg(not(target_os = "android"))]
        if !folder && self.active == Workspace::Video && self.media_tools_visible {
            if let Err(error) = self.media_tools.pick_files(frame, ctx) {
                self.notice = Some(error);
            }
            return;
        }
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
        #[cfg(not(target_os = "android"))]
        if self.active == Workspace::Images && self.image_tools_visible {
            if let Err(error) = self.image_tools.pick_files(frame, ctx) {
                self.notice = Some(error);
            }
            return;
        }
        #[cfg(not(target_os = "android"))]
        if self.active == Workspace::Video && self.media_tools_visible {
            if let Err(error) = self.media_tools.pick_files(frame, ctx) {
                self.notice = Some(error);
            }
            return;
        }
        const WRITER: &[&str] = &[
            "docx", "docm", "dotx", "dotm", "doc", "dot", "odt", "rtf", "md", "txt",
        ];
        const SHEETS: &[&str] = &["xlsx", "xlsm", "xltx", "xltm", "xlsb", "ods", "csv", "tsv"];
        const SLIDES: &[&str] = &[
            "pptx",
            "potx",
            "ppsx",
            "ppt",
            "pot",
            "pps",
            "deckcraft",
            "slidecraft",
        ];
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
        json!({"application":"Polymath","officePreviews":self.office_jobs.paths().collect::<Vec<_>>(),"latex":self.latex.inspect(),"workspace":self.active,"dark":self.dark,"dirtyWorkspaces":self.dirty_workspaces(),"quitConfirmation":self.quit_requested,"localFolders":self.folders,"recent":self.recent,"readerTabs":self.reader_tabs_json(),"source":self.source.as_ref().map(|file| json!({"path":file.path,"language":file.language,"lines":file.line_count()})),"imagePreview":self.image_preview.as_ref().map(|image| image.inspect()),"epubPreview":self.epub_preview.as_ref().map(|epub| epub.inspect()),"archivePreview":self.archive_preview.as_ref().map(|archive| archive.inspect()),"media":self.media.as_ref().map(|media| media.inspect()),"videoEditor":self.video_editor.inspect(),"editors":{"reader":self.reader.session.docs().len(),"writer":1,"sheets":self.sheets.session.documents().len(),"slides":self.slides.session.documents().len(),"images":self.images.session.catalog.len(),"video":self.video_editor.inspect()["clipCount"]},"imagesError":self.images_error})
    }
    fn reader_content_ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if self.mobile.enabled {
            let capture = self
                .source
                .as_ref()
                .is_some_and(|source| source.touch_select)
                || self
                    .epub_preview
                    .as_ref()
                    .is_some_and(|book| book.selection_enabled());
            if capture && let Some(path) = self.current_reader_path() {
                let previous = ui.ctx().data_mut(|data| {
                    data.remove_temp::<(String, String)>(egui::Id::new("phone-document-selection"))
                });
                if let Some((selected_path, text)) = previous {
                    if selected_path == path {
                        if let Some(book) = &mut self.epub_preview {
                            book.set_selected_text(text);
                        } else {
                            ui.ctx().data_mut(|data| {
                                data.insert_temp(
                                    egui::Id::new("phone-document-selection"),
                                    (selected_path, text),
                                )
                            });
                        }
                    }
                }
            }
        }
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
        #[cfg(target_os = "android")]
        self.android_back_input(ctx, raw);
        polymath_mobile_ui::touch::filter(ctx, raw);
        if !self.force_quit {
            let mut close_requested = false;
            // Auxiliary windows (including Presenter View) own their close events.
            // Closing one must never enter the main window's hide/quit path.
            if let Some(viewport) = raw.viewports.get_mut(&egui::ViewportId::ROOT) {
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
        // Combine owns its drop target: let Reader's veil add the scans to its
        // staged list instead of opening separate document tabs in the host.
        let host_drops = if self.active == Workspace::Tools && self.reader.combine_showing() {
            Vec::new()
        } else {
            std::mem::take(&mut raw.dropped_files)
        };
        if self.active == Workspace::Utilities && self.utilities.file_target_active() {
            if !host_drops.is_empty() {
                if let Err(error) = self.utilities.accept_utility_files(
                    ctx,
                    host_drops
                        .iter()
                        .map(|file| file.path().to_path_buf())
                        .collect(),
                ) {
                    self.notice = Some(error);
                }
            }
        } else if self.active == Workspace::Utilities && self.utilities.scanner_target_active() {
            if !host_drops.is_empty()
                && let Err(error) = self.utilities.accept_scan_files(
                    ctx,
                    host_drops
                        .iter()
                        .map(|file| file.path().to_path_buf())
                        .collect(),
                )
            {
                self.notice = Some(error);
            }
        } else if self.active == Workspace::Utilities && self.utilities.mime_file_target_active() {
            let result = match host_drops.as_slice() {
                [] => Ok(()),
                [file] => self
                    .utilities
                    .accept_mime_file(ctx, file.path().to_path_buf()),
                _ => Err("Drop one file at a time to inspect its content type.".into()),
            };
            if let Err(error) = result {
                self.notice = Some(error);
            }
        } else {
            for f in host_drops {
                if let Some(path) = f.path().to_str() {
                    let result = if self.active == Workspace::Images
                        && self.image_tools_are_visible()
                    {
                        self.add_image_tool_paths(vec![path.into()])
                    } else if self.active == Workspace::Video && self.media_tools_are_visible() {
                        self.add_media_tool_paths(vec![path.into()])
                    } else if self.active == Workspace::Compress {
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
        self.reader.host_frame_input = if self.mobile.enabled {
            Some(mobile_forms::adapt_reader)
        } else {
            None
        };
        let reader_input = self.active == Workspace::Reader
            && ((self.source.is_none()
                && self.media.is_none()
                && self.image_preview.is_none()
                && self.archive_preview.is_none()
                && self.epub_preview.is_none())
                || matches!(self.reader_secondary_tab, Some(reader_tabs::TabId::Pdf(id))
                if self.reader.views.iter().any(|view| view.id == id)));
        if !reader_input
            && !matches!(
                self.active,
                Workspace::Tools | Workspace::Writer | Workspace::Sheets | Workspace::Slides
            )
        {
            craft::ui::shell::embed::before_input(ctx, |_| {
                let root = craft::ui::runtime::env::RootEnv::new()
                    .scale(craft::ui::runtime::env::Scale::new(
                        if self.mobile.enabled { 1.0 } else { 1.25 },
                    ))
                    .mode(if self.dark {
                        craft::theme::Mode::Dark
                    } else {
                        craft::theme::Mode::Light
                    });
                mobile_forms::adapt(
                    ctx,
                    self.active,
                    self.dark,
                    craft::ui::runtime::frame::FrameInput::new(root),
                )
            });
        }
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
            Workspace::Writer => craft::ui::shell::embed::before_input(ctx, |out| {
                mobile_forms::adapt(
                    ctx,
                    Workspace::Writer,
                    self.dark,
                    self.writer.frame_input(out),
                )
            }),
            Workspace::Sheets => {
                self.sheets.raw_input_hook(ctx, raw);
                craft::ui::shell::embed::before_input(ctx, |out| {
                    mobile_forms::adapt(
                        ctx,
                        Workspace::Sheets,
                        self.dark,
                        self.sheets.frame_input(out),
                    )
                });
            }
            Workspace::Slides => {
                self.slides.raw_input_hook(ctx, raw);
                craft::ui::shell::embed::before_input(ctx, |out| {
                    mobile_forms::adapt(
                        ctx,
                        Workspace::Slides,
                        self.dark,
                        self.slides.frame_input(out),
                    )
                });
            }
            Workspace::Images if !self.image_tools_are_visible() => {
                self.images.raw_input_hook(ctx, raw)
            }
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
        self.poll_latex(ctx);
        self.poll_office_preview(ctx);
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
        // Native child input can arrive without an egui paint pass.
        if self.active == Workspace::Utilities {
            self.html_viewer
                .poll_state(ctx, self.utilities.preview_state_mut());
        } else {
            self.html_viewer.poll(ctx, self.source.as_mut());
        }
        self.poll_control(ctx, frame);
        // Opening is asynchronous and must finish even after selecting another preview/editor.
        let reader_visible = self.active == Workspace::Tools
            || self.active == Workspace::Reader
                && ((self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && self.archive_preview.is_none()
                    && self.epub_preview.is_none())
                    || matches!(self.reader_secondary_tab, Some(reader_tabs::TabId::Pdf(id))
                    if self.reader.views.iter().any(|view| view.id == id)));
        if !reader_visible && self.reader.open_pending() {
            self.reader.poll_open_in_host(ctx);
            self.sync_reader_tabs();
        }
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
            Workspace::Compress | Workspace::Utilities => {}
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
        self.utilities.set_time_host_state(
            self.active == Workspace::Utilities,
            self.time_shortcuts_allowed(ctx),
        );
        self.utilities.set_icon_host_state(
            self.active == Workspace::Utilities,
            self.utilities_interaction_allowed(ctx),
        );
        self.utilities.tick(ctx);
        #[cfg(not(target_os = "android"))]
        self.image_tools.tick(ctx);
        #[cfg(not(target_os = "android"))]
        self.media_tools.tick(ctx);
        if self.utilities.take_preferences_changed() {
            self.save_preferences();
        }
        self.video_editor.tick(
            ctx,
            self.active == Workspace::Video && !self.media_tools_are_visible(),
        );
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
            } else if result.copied {
                "Global dictation copied to the clipboard. Paste it where you want it.".into()
            } else {
                "Dictation is ready for review in Voice settings; the focused app changed.".into()
            };
        }
        self.ai.poll(ctx);
        self.audiobook.poll(ctx);
        self.global_dictation.sync_language(&self.voice.language);
        for action in self.clipboard_history.poll(ctx) {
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
                Some(self.reader.theme_preference == craft::theme::ModeChoice::Dark)
            }
            Workspace::Tools => {
                Some(self.reader.theme_preference == craft::theme::ModeChoice::Dark)
            }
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
        #[cfg(not(target_os = "android"))]
        self.android_files.poll(ctx);
        if self.quit_requested {
            #[cfg(not(target_os = "android"))]
            self.android_files.cancel();
            self.video_editor.stop_preview();
        }
        if self.quit_requested && self.dirty_workspaces().is_empty() {
            self.force_quit = true;
        }
        if self.force_quit {
            self.audiobook.cancel();
            self.utilities.shutdown_background_workers();
        }
        if self.force_quit
            && (self.desktop_transfer_busy()
                || self.audiobook.busy()
                || self.utilities.background_workers_busy())
        {
            #[cfg(not(target_os = "android"))]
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
        if self.force_quit
            && !self.desktop_transfer_busy()
            && !self.audiobook.busy()
            && !self.utilities.background_workers_busy()
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            craft_quit::quit();
        }
        self.dialogs.show(frame, self.writer.dialog_host_mut());

        self.collect_shots(ctx);
        // Complete the shared runtime lifecycle even while the native window is hidden.
        // Every root close uses Polymath's combined unsaved-work guard, never one editor's.
        craft::ui::shell::embed::logic(ctx, || {
            if self.force_quit
                && !self.desktop_transfer_busy()
                && !self.audiobook.busy()
                && !self.utilities.background_workers_busy()
            {
                return craft::ui::shell::embed::CloseDecision::Close;
            }
            if !self.quit_requested {
                self.close_main_window(ctx);
            }
            craft::ui::shell::embed::CloseDecision::Hold
        });
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        craft::ui::shell::embed::before_ui(ui.ctx(), frame);
        html_presentation_ui::begin_frame(ui.ctx());
        ui.ctx().data_mut(|data| {
            data.remove::<(String, egui::Rect)>(egui::Id::new("phone-selection-target"));
        });
        // Workspace activation runs after the root Ui is created. Adopt its new
        // style so we never pair the previous editor's font names with Home fonts.
        ui.set_style(ui.ctx().global_style());
        // An editor may install a context style; host chrome owns its contrast.
        *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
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
            polymath_mobile_ui::apply_scroll_style(ui);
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
                    .map(|view| view.current())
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
                && (self.reader.full_screen()
                    && self.source.is_none()
                    && self.media.is_none()
                    && self.image_preview.is_none()
                    && (self.archive_preview.is_none() && self.epub_preview.is_none())
                    || self
                        .source
                        .as_ref()
                        .is_some_and(|source| source.html_presenting())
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
        if full_screen && self.mobile.enabled {
            self.mobile_narration_status(ui);
        }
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
        if !full_screen && let Some(path) = self.office_jobs.paths().next() {
            egui::Panel::top("office-preview-progress").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add(
                        egui::Label::new(format!(
                            "Opening {}…",
                            Path::new(path)
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                        ))
                        .truncate(),
                    );
                });
            });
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
                Workspace::Tools if self.mobile.enabled => {
                    self.reader.ui(ui, frame);
                    self.selected_text_speech(ui.ctx(), true);
                }
                Workspace::Tools => self.pdf_tools_ui(ui, frame),
                Workspace::Writer => {
                    self.writer.ui(ui);
                }
                Workspace::Sheets => self.sheets.ui(ui),
                Workspace::Slides => self.slides.ui(ui),
                Workspace::Images => {
                    if self.image_tools_content_ui(ui, frame) {
                        // Tools own this pane; the photo editor and its drafts stay in memory.
                    } else if let Some(error) = &self.images_error {
                        ui.heading("Images library unavailable");
                        ui.label(error);
                    } else {
                        // Images still uses legacy egui dialog keys; the shared
                        // host routes Escape to claims before those widgets run.
                        let ctx = ui.ctx().clone();
                        let owner = egui::Id::new("polymath-images-dialog-escape");
                        let escape = craft::keymap::Chord::plain(craft::keymap::Key::Escape);
                        let claimed = craft::ui::runtime::keys::take_claimed(&ctx, owner, escape);
                        let owns_escape = self.images.ui.dialog.is_some()
                            && !self.voice.panel_open
                            && !self.ai.visible
                            && self.notice.is_none()
                            && self.external_link.is_none()
                            && self.pending_editor_close.is_none()
                            && !self.quit_requested
                            && lightcraft_ui_egui::dialogs::dialog_owns_host_input(
                                &self.images,
                                &ctx,
                            );
                        let host_overlay_after_images = self.voice.panel_open
                            || self.ai.visible
                            || self.notice.is_some()
                            || self.external_link.is_some()
                            || self.pending_editor_close.is_some()
                            || self.quit_requested;
                        if self.images.ui.dialog.is_some()
                            && (owns_escape || host_overlay_after_images)
                        {
                            craft::ui::runtime::keys::capture(&ctx, owner, escape);
                        }
                        if owns_escape && claimed {
                            lightcraft_ui_egui::dialogs::forward_host_escape(&ctx);
                        }
                        self.images.ui(ui);
                        if claimed && !owns_escape {
                            // A higher host modal may have appeared since the
                            // previous capture. Deliver its press only after
                            // Images, so the covered dialog cannot close first.
                            lightcraft_ui_egui::dialogs::forward_host_escape(&ctx);
                        }
                    }
                }
                Workspace::Video => {
                    if !self.media_tools_content_ui(ui, frame) {
                        self.video_editor.show(ui, frame, self.dark);
                    }
                }
                Workspace::Compress => self.compressor.show(ui, frame, self.dark),
                Workspace::Utilities => {
                    self.utilities
                        .set_time_host_state(true, self.time_shortcuts_allowed(ui.ctx()));
                    self.utilities
                        .set_icon_host_state(true, self.utilities_interaction_allowed(ui.ctx()));
                    self.utilities
                        .show(ui, frame, self.dark, self.mobile.enabled);
                    #[cfg(not(target_os = "android"))]
                    if let Some(document) = self.utilities.take_business_document() {
                        self.writer.session.add_document(document);
                        self.writer.session.dirty = true;
                        self.writer.logic(ui.ctx());
                        self.activate(Workspace::Writer, ui.ctx());
                    }
                    if let Some(workspace) = self.utilities.take_workspace_request() {
                        self.activate(workspace, ui.ctx());
                        #[cfg(not(target_os = "android"))]
                        if workspace == Workspace::Images {
                            self.image_tools_visible = true;
                        }
                        #[cfg(not(target_os = "android"))]
                        if workspace == Workspace::Video {
                            self.video_editor.stop_preview();
                            self.media_tools_visible = true;
                        }
                    }
                }
                Workspace::Whiteboard => self.whiteboard.show(ui, frame, self.dark),
                Workspace::Android => {
                    #[cfg(not(target_os = "android"))]
                    self.android_files.show(ui, frame, self.dark);
                }
            });
        }
        // Settings is a host modal, including when fullscreen hides the header.
        // The phone's inline Settings sheet does not set voice.panel_open.
        self.settings_window(ui.ctx(), frame);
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
                    *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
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
                    ui.with_layout(
                        if polymath_mobile_ui::enabled(ui.ctx()) {
                            egui::Layout::top_down_justified(egui::Align::Min)
                        } else {
                            egui::Layout::right_to_left(egui::Align::Center)
                        },
                        |ui| {
                            polymath_mobile_ui::apply_control_style(ui);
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
                        },
                    );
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
        if self.quit_requested && !self.force_quit && self.mobile.enabled {
            let dark = self.dark;
            let workspaces = self.dirty_workspaces();
            let mut review = None;
            let mut keep = false;
            let mut discard = false;
            let dismissed = ui_kit::mobile_action_sheet(
                ui.ctx(),
                egui::Id::new("phone-quit"),
                "Unsaved work",
                None,
                dark,
                |ui| {
                    ui.label("Review your changes before leaving Polymath.");
                    if self.utilities.has_retained_timer() {
                        ui.label("Quitting stops the timer and discards its progress and laps.");
                    }
                    for workspace in workspaces {
                        if ui_kit::mobile_action_row(
                            ui,
                            &format!("Review {}", workspace.label()),
                            "file-text",
                            Some("Save your changes in this workspace"),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            review = Some(workspace);
                        }
                    }
                    ui.separator();
                    keep =
                        ui_kit::mobile_action_row(ui, "Keep working", "pencil", None, false, dark)
                            .clicked();
                    discard = ui_kit::mobile_action_row(
                        ui,
                        "Quit without saving",
                        "x",
                        Some("Discard unsaved changes"),
                        false,
                        dark,
                    )
                    .clicked();
                },
            );
            if let Some(workspace) = review {
                if workspace == Workspace::Utilities {
                    self.utilities.review_retained_timer();
                }
                self.next = Some(workspace);
            }
            if dismissed || keep || review.is_some() {
                self.quit_requested = false;
            }
            if discard {
                self.force_quit = true;
                ui.ctx().request_repaint();
            }
        }
        if self.quit_requested && !self.force_quit && !self.mobile.enabled {
            let colors = ui_kit::chrome(self.dark);
            let danger = if self.dark {
                egui::Color32::from_rgb(245, 153, 132)
            } else {
                egui::Color32::from_rgb(163, 53, 42)
            };
            egui::Modal::new(egui::Id::new("polymath-quit"))
                .frame(ui_kit::modal_frame(self.dark))
                .show(ui.ctx(), |ui| {
                    *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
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
                    if self.utilities.has_retained_timer() {
                        ui.label("Quitting stops the timer and discards its progress and laps.");
                        ui.add_space(8.0);
                    }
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
                            if w == Workspace::Utilities {
                                self.utilities.review_retained_timer();
                            }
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
                    ui.with_layout(
                        if polymath_mobile_ui::enabled(ui.ctx()) {
                            egui::Layout::top_down_justified(egui::Align::Min)
                        } else {
                            egui::Layout::right_to_left(egui::Align::Center)
                        },
                        |ui| {
                            polymath_mobile_ui::apply_control_style(ui);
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
                        },
                    );
                });
        }
        if let Some(message) = self.notice.clone() {
            let colors = ui_kit::chrome(self.dark);
            let missing = message.strip_prefix("File not found: ");
            let modal = egui::Modal::new(egui::Id::new("polymath-notice"))
                .frame(ui_kit::modal_frame(self.dark)).show(ui.ctx(), |ui| {
                    *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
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
                    ui.with_layout(if polymath_mobile_ui::enabled(ui.ctx()) { egui::Layout::top_down_justified(egui::Align::Min) } else { egui::Layout::right_to_left(egui::Align::Center) }, |ui| {
                        polymath_mobile_ui::apply_control_style(ui);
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
        self.dialogs.show(frame, self.writer.dialog_host_mut());
        let html_allowed = !self.voice.panel_open
            && !self.ai.visible
            && self.notice.is_none()
            && self.external_link.is_none()
            && self.pending_editor_close.is_none()
            && !self.quit_requested
            && self.picker.is_none();
        if self.active == Workspace::Utilities {
            let key = self
                .utilities
                .preview_key()
                .map(str::to_owned)
                .unwrap_or_default();
            self.html_viewer.sync_state(
                ui.ctx(),
                frame,
                &key,
                self.utilities.preview_state_mut(),
                html_allowed,
            );
        } else {
            self.html_viewer.sync(
                ui.ctx(),
                frame,
                self.source.as_mut(),
                html_allowed
                    && self.active == Workspace::Reader
                    && self.reader_secondary_tab.is_none(),
            );
        }
        let title = format!("Polymath — {}", self.active.label());
        // Viewport commands request another repaint in egui 0.37. Sending the
        // same title every frame keeps the whole editor drawing while idle.
        // Account for an embedded editor's title command in this pass as well
        // as the native title, so the host still owns the application name.
        let current_title = ui
            .ctx()
            .viewport(|viewport| {
                viewport.commands.iter().rev().find_map(|command| {
                    if let egui::ViewportCommand::Title(title) = command {
                        Some(title.clone())
                    } else {
                        None
                    }
                })
            })
            .or_else(|| ui.ctx().input(|input| input.viewport().title.clone()));
        if current_title.as_deref() != Some(title.as_str()) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(title));
        }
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
            services::install_runtime(&cc.egui_ctx)?;
            let mut app = Polymath::new(&cc.egui_ctx);
            app.attach_native_window(cc);
            app.enable_mobile(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    // Private data-only subprocess; handle before initializing AppKit or any UI.
    if std::env::args().nth(1).as_deref() == Some("--utility-regex-worker") {
        if std::env::args().count() == 2 {
            utilities_regex_worker::serve();
        }
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    if std::env::args().nth(1).as_deref() == Some(polymath_request_host::WORKER_FLAG) {
        if std::env::args().count() != 2 || polymath_request_host::serve_child().is_err() {
            std::process::exit(1);
        }
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    if std::env::args().nth(1).as_deref() == Some(polymath_svg_host::WORKER_FLAG) {
        if std::env::args().count() != 2
            || polymath_svg_host::serve(std::io::stdin().lock(), std::io::stdout().lock()).is_err()
        {
            std::process::exit(1);
        }
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    if std::env::args().nth(1).as_deref() == Some(polymath_icon_host::WORKER_FLAG) {
        if std::env::args().count() != 2
            || polymath_icon_host::serve_with_decoder(
                std::io::stdin().lock(),
                std::io::stdout().lock(),
                Some(&utilities_icons_decoder::decode_avif),
            )
            .is_err()
        {
            std::process::exit(1);
        }
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    macos_window::configure_window_policy();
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
        // Keep window/egui persistence beside the selected application data.
        // Native acceptance runs use a fresh private directory; loading the
        // normal app's saved fullscreen state would contaminate those runs.
        persistence_path: std::env::var_os("POLYMATH_DATA_DIR")
            .map(|path| std::path::PathBuf::from(path).join("eframe.ron")),
        persist_window: std::env::var_os("POLYMATH_NO_PREFS").is_none(),
        ..Default::default()
    };
    eframe::run_native(
        "Polymath",
        options,
        Box::new(move |cc| {
            services::install_runtime(&cc.egui_ctx)?;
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
            app.attach_native_window(cc);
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

// A backend may report the same monitor more than once. Zero means it could
// not enumerate displays; preserve the engine's unknown-display fallback then.
fn connected_display_count<T: Ord>(monitors: impl Iterator<Item = T>) -> Option<usize> {
    let count = monitors.collect::<std::collections::BTreeSet<_>>().len();
    (count > 0).then_some(count)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    fn app(ctx: &egui::Context) -> Polymath {
        services::install_runtime(ctx).expect("install test UI runtime");
        Polymath::new(
            ctx,
            #[cfg(target_os = "macos")]
            Default::default(),
        )
    }
    #[test]
    fn latex_preview_recompile_keeps_source_and_replaces_clean_pdf() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        let ctx = harness.ctx.clone();
        let path =
            std::env::temp_dir().join(format!("polymath-latex-preview-{}.tex", std::process::id()));
        let source = "\\documentclass{article}\n\\begin{document}Unchanged source.\\end{document}";
        std::fs::write(&path, source).expect("write LaTeX fixture");
        let path_text = path.to_string_lossy().into_owned();
        harness
            .state_mut()
            .open_in_reader(&path_text, &ctx)
            .expect("open source");
        harness.run_steps(2);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Compile PDF")
                .is_some()
        );
        assert!(
            !harness.state().latex.running(),
            "opening source must not execute it"
        );
        let source_id = harness.state().active_reader_tab().expect("source tab");
        let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R /PageMode /UseOutlines /Outlines 4 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\n4 0 obj << /Type /Outlines /First 5 0 R /Last 5 0 R /Count 1 >> endobj\n5 0 obj << /Title (Section) /Parent 4 0 R /Dest [3 0 R /Fit] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
        for _ in 0..2 {
            // Preview opening overrides even a visible navigation pane, without
            // saving a new default for how ordinary PDFs open their panels.
            harness.state_mut().reader.set_left_open(true);
            harness
                .state_mut()
                .reader
                .choose_right_panel(Some(pdfcraft_ui_egui::RightPanel::Bookmarks));
            assert_eq!(
                pdfcraft_ui_egui::side_panels::state(&harness.state().reader)["side_panel"],
                "Bookmarks"
            );
            let panel_preference = harness.state().reader.right_panel_closed;
            let comments_preference = harness.state().reader.comments_panel_closed;
            harness.state_mut().latex_ready = Some(latex::CompiledPdf {
                source: path.clone(),
                pdf: pdf.to_vec(),
                log: "Fixture compilation completed.".into(),
            });
            harness
                .state_mut()
                .show_latex_pdf(&path_text, &ctx)
                .expect("show compiled PDF");
            harness.state_mut().poll_latex(&ctx);
            harness.run_steps(2);
            assert!(!harness.state().reader.left_open());
            // Closed navigation panels retain a rail icon in the dock layout;
            // test whether the content pane is expanded, not icon membership.
            let panels = pdfcraft_ui_egui::side_panels::state(&harness.state().reader);
            assert_eq!(
                panels["side_open"], false,
                "compiled preview must leave room for the PDF canvas"
            );
            assert!(panels["side_panel"].is_null());
            assert_eq!(harness.state().reader.right_panel_closed, panel_preference);
            assert_eq!(
                harness.state().reader.comments_panel_closed,
                comments_preference
            );
            assert!(matches!(
                harness.state().reader.views[0].view.fit,
                craft::pages::Fit::Page
            ));
            assert_eq!(harness.state().active_reader_tab(), Some(source_id));
            assert_eq!(
                harness.state().reader.views.len(),
                1,
                "recompile replaces the old clean preview"
            );
            assert_eq!(harness.state().reader_tabs().len(), 2);
            assert_eq!(
                harness.state().find_reader_tab_by_path(&path_text),
                Some(source_id)
            );
            assert!(matches!(
                harness.state().reader_secondary_tab,
                Some(reader_tabs::TabId::Pdf(_))
            ));
            assert_eq!(
                harness
                    .state()
                    .source
                    .as_ref()
                    .expect("source retained")
                    .text,
                source
            );
        }
        let edited_id = *harness
            .state()
            .latex_previews
            .keys()
            .next()
            .expect("compiled document");
        harness
            .state_mut()
            .reader
            .session
            .apply(
                edited_id,
                pdfcraft_engine::Edit::RotatePages {
                    pages: vec![0],
                    degrees: 90,
                },
            )
            .expect("edit prior result");
        assert!(
            harness
                .state()
                .reader
                .session
                .get(edited_id)
                .expect("edited PDF")
                .dirty
        );
        harness.state_mut().latex_ready = Some(latex::CompiledPdf {
            source: path.clone(),
            pdf: pdf.to_vec(),
            log: "New result.".into(),
        });
        harness
            .state_mut()
            .show_latex_pdf(&path_text, &ctx)
            .expect("recompile after editing old result");
        assert_eq!(
            harness.state().reader.views.len(),
            2,
            "edited prior result must remain open"
        );
        assert!(
            harness
                .state()
                .reader
                .session
                .get(edited_id)
                .expect("edited result retained")
                .dirty
        );
        assert!(!harness.state().latex_previews.contains_key(&edited_id));
        let result_id = harness
            .state()
            .reader_secondary_tab
            .expect("compiled PDF split");
        assert!(harness.state_mut().close_reader_tab(result_id, &ctx));
        assert!(harness.state_mut().select_reader_tab(source_id, &ctx));
        harness.state_mut().poll_latex(&ctx);
        assert!(
            !harness
                .state()
                .source
                .as_ref()
                .expect("source remains")
                .latex
                .as_ref()
                .expect("LaTeX controls")
                .preview_ready
        );
        assert_eq!(std::fs::read_to_string(&path).expect("read source"), source);
        std::fs::remove_file(path).expect("remove source fixture");
    }

    #[test]
    fn latex_save_pdf_uses_save_picker_and_keeps_source_unchanged() {
        use craft::host::{Host, PickKind, Picked, ScriptedFiles, Wake};
        use craft::platform::{clipboard::Clipboard, open::FileIntake, watch::FileWatch};
        use std::sync::Arc;

        let files = Arc::new(ScriptedFiles::held());
        let host = Arc::new(
            Host::builder(pdfcraft_ui_egui::APP_INFO)
                .files(files.clone())
                .build(),
        );
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.reader = pdfcraft_ui_egui::PdfCraftApp::with_host(
                    host,
                    pdfcraft_ui_egui::AppServices::new(
                        Wake::none(),
                        Clipboard::new(craft::platform::clipboard::SystemClipboard::new()),
                        None,
                        None,
                        FileIntake::new(Wake::none()).0,
                        FileWatch::new(Wake::none()).inline(),
                    ),
                );
                app
            });
        let ctx = harness.ctx.clone();
        let source = "\\documentclass{article}\n\\begin{document}Keep source.\\end{document}";
        let path =
            std::env::temp_dir().join(format!("polymath-latex-save-{}.tex", std::process::id()));
        std::fs::write(&path, source).expect("write source fixture");
        let path_text = path.to_string_lossy().into_owned();
        harness
            .state_mut()
            .open_in_reader(&path_text, &ctx)
            .expect("open source");
        let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
        harness.state_mut().latex_ready = Some(latex::CompiledPdf {
            source: path.clone(),
            pdf: pdf.to_vec(),
            log: String::new(),
        });
        harness
            .state_mut()
            .show_latex_pdf(&path_text, &ctx)
            .expect("show compiled preview");
        assert!(
            harness.state().source.is_some(),
            "save begins from the source split"
        );
        harness
            .state_mut()
            .save_latex_pdf(&path_text, &ctx)
            .expect("start Save PDF");
        assert!(
            harness.state().source.is_none(),
            "save must activate the PDF"
        );
        let requests = files.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].kind, PickKind::Save);
        assert_eq!(files.open(), 1, "save waits for the picker response");
        let destination = path.with_extension("pdf");
        assert!(
            files
                .answer(Picked::Saved {
                    path: destination.clone(),
                    file_type: None,
                })
                .is_some()
        );
        harness.run_steps(4);
        let saved = files
            .file(&destination)
            .expect("PDF written through host save flow");
        assert!(saved.starts_with(b"%PDF-"));
        let (_, id) = harness.state().reader.active_ids().expect("PDF active");
        assert_eq!(
            harness
                .state()
                .reader
                .session
                .get(id)
                .expect("saved PDF")
                .path
                .as_deref(),
            destination.to_str()
        );
        assert_eq!(std::fs::read_to_string(&path).expect("read source"), source);
        std::fs::remove_file(path).expect("remove source fixture");
    }

    #[test]
    fn mobile_redirects_desktop_transfer_workspace_without_losing_documents() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.writer
            .run(
                "text.insert",
                serde_json::json!({"text": "Keep this document"}),
            )
            .unwrap();
        let writer_id = app.writer.session.document_id();
        app.active = Workspace::Android;
        app.enable_mobile(&ctx);
        assert_eq!(app.active, Workspace::Home);
        app.activate(Workspace::Android, &ctx);
        assert_eq!(app.active, Workspace::Home);
        assert_eq!(app.writer.session.document_id(), writer_id);
        assert!(app.writer.session.dirty);
        assert!(!app.desktop_transfer_busy());
    }

    #[test]
    fn mobile_reader_file_menu_switches_and_closes_without_clipping_controls() {
        let dir =
            std::env::temp_dir().join(format!("polymath-phone-reader-tabs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("phone Reader fixtures");
        let first = dir.join("First document with a long descriptive filename.txt");
        let second = dir.join("Second document.txt");
        std::fs::write(&first, "First preserved document").unwrap();
        std::fs::write(&second, "Second preserved document").unwrap();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.open(first.to_str().unwrap(), &cc.egui_ctx).unwrap();
                app.open(second.to_str().unwrap(), &cc.egui_ctx).unwrap();
                app
            });
        harness.run_steps(5);
        let picker = harness.get_by_role_and_label(Role::Button, "Open files: Second document.txt");
        assert!(
            picker.rect().width() >= 200.0,
            "filename must retain most of the strip"
        );
        assert!(harness.ctx.content_rect().contains_rect(picker.rect()));
        picker.click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(
                Role::Button,
                "First document with a long descriptive filename.txt",
            )
            .click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().current_reader_path().as_deref(),
            first.to_str()
        );
        harness
            .get_by_role_and_label(Role::Button, "File actions")
            .click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Close current file")
            .scroll_to_me();
        harness.run_steps(3);
        let close = harness.get_by_role_and_label(Role::Button, "Close current file");
        assert!(harness.ctx.content_rect().contains_rect(close.rect()));
        assert!(close.rect().width() >= 48.0 && close.rect().height() >= 48.0);
        close.click();
        harness.run_steps(3);
        assert_eq!(harness.state().reader_tabs().len(), 1);
        assert_eq!(
            harness.state().current_reader_path().as_deref(),
            second.to_str()
        );
        let open = harness.get_by_role_and_label(Role::Button, "Open file");
        assert!(harness.ctx.content_rect().contains_rect(open.rect()));
        assert_eq!(
            std::fs::read_to_string(first).unwrap(),
            "First preserved document"
        );
        drop(harness);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn mobile_reader_fits_the_usable_width_and_finger_scroll_preserves_the_document() {
        let bytes = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 /MediaBox [0 0 300 1200] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\n4 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
        for width in [360.0, 412.0] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(width, 520.0))
                .build_eframe(|cc| {
                    let mut app = app(&cc.egui_ctx);
                    app.enable_mobile(&cc.egui_ctx);
                    app.reader
                        .open_bytes(&cc.egui_ctx, "Tall reading pages.pdf", None, bytes.to_vec())
                        .unwrap();
                    app.activate(Workspace::Reader, &cc.egui_ctx);
                    app
                });
            harness.run_steps(6);
            let view = &harness.state().reader.views[0];
            let viewport = view.viewport_rect();
            let page = view.visible_page_rects()[0].1;
            assert!(
                page.width() > viewport.width() * 0.85,
                "phone pages must fill their actual reading width"
            );
            assert!(page.width() <= viewport.width());
            assert_eq!(view.fit(), pdfcraft_ui_egui::canvas::Fit::Width);
            assert!(view.view.continuous);
            let before = view.view.offset.1;
            let at = viewport.center();
            for (phase, point) in [
                (egui::TouchPhase::Start, at),
                (egui::TouchPhase::Move, at - egui::vec2(0.0, 80.0)),
                (egui::TouchPhase::End, at - egui::vec2(0.0, 80.0)),
            ] {
                harness.event(egui::Event::PointerMoved(point));
                harness.event(egui::Event::Touch {
                    device_id: egui::TouchDeviceId(0),
                    id: egui::TouchId(1),
                    phase,
                    pos: point,
                    force: None,
                });
                if phase != egui::TouchPhase::Move {
                    harness.event(egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed: phase == egui::TouchPhase::Start,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                harness.run_steps(1);
            }
            harness.run_steps(3);
            let view = &harness.state().reader.views[0];
            assert!(
                view.view.offset.1 > before + 40.0,
                "finger movement must scroll the PDF"
            );
            assert!(view.session.text.selection.is_none());
            assert!(!harness.state().reader.session.get(view.id).unwrap().dirty);
            let chosen_zoom = view.zoom() * 1.25;
            let view = &mut harness.state_mut().reader.views[0];
            view.view.fit = pdfcraft_ui_egui::canvas::Fit::None;
            view.view.zoom = chosen_zoom;
            harness.run_steps(4);
            assert!(
                (harness.state().reader.views[0].zoom() - chosen_zoom).abs() < 0.001,
                "later paints must retain the user's explicit zoom"
            );
        }
    }

    #[test]
    fn mobile_more_sheet_dismisses_before_navigation_and_preserves_draft() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.activate(Workspace::Writer, &cc.egui_ctx);
                app.writer
                    .run("text.insert", serde_json::json!({"text":"Keep this draft"}))
                    .unwrap();
                app
            });
        harness.run_steps(5);
        let document = harness.state().writer.session.document_id();
        for dismiss in ["Done", "Escape"] {
            harness
                .get_by_role_and_label(Role::Button, "Workspace actions")
                .click();
            harness.run_steps(4);
            let open = harness
                .get_by_role_and_label(Role::Button, "Open a file")
                .rect();
            assert!(open.height() >= 48.0);
            assert!(harness.ctx.content_rect().contains_rect(open));
            if dismiss == "Done" {
                harness.get_by_role_and_label(Role::Button, "Done").click();
            } else {
                harness.key_press(egui::Key::Escape);
            }
            harness.run_steps(4);
            assert_eq!(harness.state().active, Workspace::Writer);
            assert_eq!(harness.state().writer.session.document_id(), document);
            assert_eq!(harness.state().writer.session.word_count(), 3);
            assert!(harness.state().writer.session.dirty);
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Open a file")
                    .is_none()
            );
        }
    }

    #[test]
    fn reference_mime_drop_routes_to_inspection_and_multiple_files_are_atomic() {
        #[derive(Debug)]
        struct HeaderOnlyDrop(std::path::PathBuf);
        impl egui::DroppedFile for HeaderOnlyDrop {
            fn path(&self) -> &std::path::Path {
                &self.0
            }
            fn bytes(&self) -> Result<Vec<u8>, String> {
                panic!("MIME inspection must not request whole dropped-file bytes")
            }
        }
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.activate(Workspace::Utilities, &ctx);
        app.utilities.select("mime-lookup").unwrap();
        let mut raw = egui::RawInput::default();
        raw.dropped_files = vec![
            std::sync::Arc::new(HeaderOnlyDrop("/synthetic/a.pdf".into())),
            std::sync::Arc::new(HeaderOnlyDrop("/synthetic/b.pdf".into())),
        ];
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert!(raw.dropped_files.is_empty());
        assert!(!app.utilities.is_busy());
        assert!(app.notice.as_deref().unwrap().contains("one file"));
        assert!(app.reader.active.is_none());
        assert_eq!(app.active, Workspace::Utilities);

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "polymath-reference-drop-{}-{stamp}.txt",
            std::process::id()
        ));
        std::fs::write(&path, b"%PDF-1.7\n").unwrap();
        raw.dropped_files = vec![std::sync::Arc::new(HeaderOnlyDrop(path.clone()))];
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        let start = std::time::Instant::now();
        while app.utilities.is_busy() {
            app.utilities.tick(&ctx);
            assert!(start.elapsed() < std::time::Duration::from_secs(5));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        std::fs::remove_file(path).unwrap();
        let state = app.utilities.inspect();
        assert!(state["error"].is_null(), "{state}");
        let result: serde_json::Value =
            serde_json::from_str(state["output"].as_str().unwrap()).unwrap();
        assert_eq!(result["detection"]["mediaType"], "application/pdf");
        assert!(app.reader.active.is_none());
        assert_eq!(app.active, Workspace::Utilities);
    }

    #[test]
    fn mobile_empty_pdf_tools_uses_top_of_available_workspace() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.activate(Workspace::Tools, &cc.egui_ctx);
                app
            });
        harness.run_steps(5);
        assert!(harness.state().reader.active.is_none());
        let export = harness.get_by_label("Export a PDF");
        assert!(
            export.rect().top() < 180.0,
            "catalog must start near the workspace heading"
        );
        assert!(harness.ctx.content_rect().contains_rect(export.rect()));
        assert!(
            export.rect().height() >= 48.0,
            "PDF tool rows must be 48-point touch targets"
        );
    }

    #[test]
    fn mobile_pdf_tools_open_scroll_and_return_with_and_without_a_document() {
        let path = std::env::temp_dir().join(format!(
            "polymath-mobile-tool-details-{}.pdf",
            std::process::id()
        ));
        std::fs::write(&path, b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 300 400] >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF").unwrap();
        for with_document in [false, true] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(360.0, 520.0))
                .build_eframe(|cc| {
                    let mut app = app(&cc.egui_ctx);
                    app.enable_mobile(&cc.egui_ctx);
                    if with_document {
                        app.open(path.to_str().unwrap(), &cc.egui_ctx).unwrap();
                    } else {
                        app.activate(Workspace::Tools, &cc.egui_ctx);
                    }
                    app
                });
            if with_document {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                while harness.state().reader.active.is_none() {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "PDF opening timed out"
                    );
                    harness.run_steps(1);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                let ctx = harness.ctx.clone();
                harness.state_mut().activate(Workspace::Tools, &ctx);
            }
            harness.run_steps(5);
            let document_id = harness.state().active_reader_tab();
            for (catalog, tool, marker) in [
                ("Export a PDF", "export", "Microsoft Word (.docx)"),
                ("Edit a PDF", "edit", "Modify page"),
                ("Create a PDF", "create", "Single file"),
                ("Add comments", "comment", "Sticky note"),
            ] {
                // Real catalog hit targets drive the same route as phone taps.
                harness.get_by_label(catalog).scroll_to_me();
                harness.run_steps(3);
                harness.get_by_label(catalog).click();
                harness.run_steps(4);
                assert_eq!(
                    harness.state().reader.left,
                    pdfcraft_ui_egui::LeftPanel::Tool(tool)
                );
                assert!(
                    harness.query_all_by_label(marker).next().is_some(),
                    "{catalog} detail missing"
                );
                if tool == "export" {
                    let command = harness.get_by_label(marker).rect();
                    assert!(command.height() >= 48.0);
                    assert!(
                        command.top() < harness.ctx.content_rect().center().y,
                        "Export commands should use the dedicated tools workspace"
                    );
                }
                // Scroll the actual detail body, then ensure its fixed navigation
                // remains usable rather than disappearing with the list.
                harness.event(egui::Event::PointerMoved(egui::pos2(180.0, 370.0)));
                harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -260.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                });
                harness.run_steps(4);
                harness.get_by_role_and_label(Role::Button, "Back").click();
                harness.run_steps(4);
                assert_eq!(
                    harness.state().reader.left,
                    pdfcraft_ui_egui::LeftPanel::AllTools
                );
                assert_eq!(harness.state().active_reader_tab(), document_id);
            }
            if with_document {
                harness.get_by_label("Edit a PDF").scroll_to_me();
                harness.run_steps(3);
                harness.get_by_label("Edit a PDF").click();
                harness.run_steps(4);
                harness.get_by_role_and_label(Role::Button, "Done").click();
                harness.run_steps(3);
                assert!(
                    harness
                        .query_by_role_and_label(Role::Button, "Done")
                        .is_none()
                );
                assert_eq!(harness.state().active_reader_tab(), document_id);
            }
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn mobile_writer_canvas_keeps_tools_and_scroll_controls_operable() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.writer
                    .run(
                        "text.insert",
                        serde_json::json!({"text": "Phone toolbar check"}),
                    )
                    .expect("write test document");
                app.activate(Workspace::Writer, &cc.egui_ctx);
                app
            });
        harness.run_steps(5);
        let viewport = harness.ctx.content_rect();
        for label in ["Tools", "Scroll"] {
            let button = harness.get_by_role_and_label(Role::Button, label);
            assert!(
                viewport.contains_rect(button.rect()),
                "{label} escaped the phone viewport"
            );
        }
        // A canvas drawn over the bar can leave accessible nodes behind. Real
        // pointer clicks must still reach the controls after the canvas renders.
        harness
            .get_by_role_and_label(Role::Button, "Scroll")
            .click();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Select")
                .is_some()
        );
        assert!(!polymath_mobile_ui::scroll_mode(&harness.ctx, "writer"));
        let select = harness.get_by_role_and_label(Role::Button, "Select");
        assert!(viewport.contains_rect(select.rect()));
        assert!(select.rect().height() >= 48.0);
        select.click();
        harness.run_steps(3);
        assert!(polymath_mobile_ui::scroll_mode(&harness.ctx, "writer"));
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Scroll")
                .is_some()
        );
        harness.get_by_role_and_label(Role::Button, "Tools").click();
        harness.run_steps(3);
        harness.get_by_role_and_label(Role::Button, "Done").click();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Done")
                .is_none()
        );
        assert_eq!(harness.state().active, Workspace::Writer);
    }

    #[test]
    fn mobile_images_settings_escape_closes_only_the_top_dialog() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.activate(Workspace::Images, &cc.egui_ctx);
                app
            });
        harness.run_steps(6);
        if let Some(skip) = harness.query_by_role_and_label(Role::Button, "Skip") {
            skip.click();
            harness.run_steps(4);
        }
        let before = serde_json::to_value(&harness.state().images.ui.settings).unwrap();
        harness
            .state_mut()
            .images
            .run("app.settings", serde_json::json!({"tab":"interface"}))
            .unwrap();
        harness.run_steps(6);
        assert!(harness.state().images.ui.dialog.is_some());
        // The notice appears after the Images dialog has claimed Escape.
        harness.state_mut().notice = Some("Phone dialog priority check".into());
        harness.run_steps(3);
        harness.key_press(egui::Key::Escape);
        harness.run_steps(4);
        assert!(
            harness.state().notice.is_none(),
            "Escape dismisses the higher host notice"
        );
        assert!(
            harness.state().images.ui.dialog.is_some(),
            "the covered Images dialog stays open"
        );
        harness.run_steps(3);
        harness.key_press(egui::Key::Escape);
        harness.run_steps(4);
        assert!(
            harness.state().images.ui.dialog.is_none(),
            "one Escape closes Images Settings"
        );
        assert_eq!(harness.state().active, Workspace::Images);
        assert_eq!(
            serde_json::to_value(&harness.state().images.ui.settings).unwrap(),
            before
        );
    }

    #[test]
    fn mobile_images_tools_stay_operable_above_a_short_photo_canvas() {
        let dir = std::env::temp_dir().join(format!(
            "polymath-phone-image-tools-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("phone image fixture directory");
        let photo = dir.join("Phone image.png");
        std::fs::write(&photo, include_bytes!("../assets/icons/polymath-1024.png"))
            .expect("phone image fixture");
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 520.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.open_for_edit(photo.to_str().unwrap(), &cc.egui_ctx)
                    .expect("import phone image");
                app.images.ui.right = lightcraft_ui_egui::state::RightPanel::Edit;
                app.images.ui.filmstrip = true;
                app
            });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while harness.state().images.session.active().is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "image import timed out"
            );
            harness.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        harness.run_steps(5);
        // First-run onboarding is scheduled after startup; dismiss the actual
        // modal before testing controls behind it, as the native runner does.
        if let Some(skip) = harness.query_by_role_and_label(Role::Button, "Skip") {
            skip.click();
            harness.run_steps(3);
        }
        let active_photo = harness.state().images.session.active();
        harness.get_by_role_and_label(Role::Button, "Tools").click();
        harness.run_steps(3);
        let done = harness.get_by_role_and_label(Role::Button, "Done");
        assert!(harness.ctx.content_rect().contains_rect(done.rect()));
        done.click();
        harness.run_steps(3);
        assert!(
            !harness
                .ctx
                .data(|d| d.get_temp::<bool>(egui::Id::new("mobile-tools-open")))
                .unwrap_or(false),
            "Done must close the command drawer"
        );
        assert!(harness.query_by_label("Image tools").is_none());
        // Closing the drawer restores the selected inspector. Its separate Done
        // action is intentionally visible and must remain usable above the photo.
        assert!(harness.query_by_label("Adjust photo").is_some());
        let inspector_done = harness.get_by_role_and_label(Role::Button, "Done");
        assert!(
            harness
                .ctx
                .content_rect()
                .contains_rect(inspector_done.rect())
        );
        assert!(inspector_done.rect().height() >= 48.0);
        assert_eq!(harness.state().active, Workspace::Images);
        assert_eq!(
            harness.state().images.ui.right,
            lightcraft_ui_egui::state::RightPanel::Edit,
            "closing Tools must preserve the selected photo inspector"
        );
        assert_eq!(harness.state().images.session.active(), active_photo);
        inspector_done.click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().images.ui.right,
            lightcraft_ui_egui::state::RightPanel::None
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Done")
                .is_none()
        );
        assert_eq!(harness.state().images.session.active(), active_photo);
        drop(harness);
        std::fs::remove_dir_all(dir).expect("remove phone image fixture");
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
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        let ctx = harness.ctx.clone();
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
            harness
                .state_mut()
                .open(path, &ctx)
                .expect("open in Reader");
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while harness.state().current_reader_path().as_deref() != Some(path.as_str()) {
                assert!(
                    std::time::Instant::now() < deadline,
                    "Reader did not finish opening {path}"
                );
                harness.run_steps(1);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(harness.state().active, Workspace::Reader);
        }
        let app = harness.state_mut();
        app.sync_reader_tabs();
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
    fn explicit_pdf_edit_keeps_edit_tools_after_async_open() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        let ctx = harness.ctx.clone();
        let path = std::env::temp_dir().join(format!(
            "polymath-edit-open-{}-{}.pdf",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let bytes = pdfcraft_engine::Session::default()
            .create_blank(300.0, 400.0, 1)
            .unwrap();
        std::fs::write(&path, bytes.as_slice()).unwrap();
        let path = path.to_string_lossy().into_owned();
        harness.state_mut().open_for_edit(&path, &ctx).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while harness.state().reader.open_pending() {
            assert!(
                std::time::Instant::now() < deadline,
                "PDF edit open did not complete"
            );
            harness.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        harness.run_steps(2);
        assert_eq!(harness.state().active, Workspace::Tools);
        assert_eq!(
            harness.state().current_reader_path().as_deref(),
            Some(path.as_str())
        );
        assert_eq!(harness.state().reader.mode, pdfcraft_ui_egui::Mode::Edit);
        assert_eq!(
            harness.state().reader.left,
            pdfcraft_ui_egui::LeftPanel::Tool("edit")
        );
        assert!(!harness.state().reader.host_read_only);
        harness.state_mut().activate(Workspace::Reader, &ctx);
        assert_eq!(
            harness.state().reader.default_mode,
            pdfcraft_ui_egui::Mode::Read
        );
        harness.state_mut().activate(Workspace::Tools, &ctx);
        assert_eq!(
            harness.state().reader.default_mode,
            pdfcraft_ui_egui::Mode::AllTools
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reader_pending_open_finishes_after_switching_workspace() {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(1200.0, 800.0))
            .build_eframe(|cc| app(&cc.egui_ctx));
        let ctx = harness.ctx.clone();
        let path = std::env::temp_dir().join(format!(
            "polymath-background-open-{}-{}.pdf",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let bytes = pdfcraft_engine::Session::default()
            .create_blank(300.0, 400.0, 1)
            .unwrap();
        std::fs::write(&path, bytes.as_slice()).unwrap();
        let path = path.to_string_lossy().into_owned();
        harness.state_mut().open(&path, &ctx).unwrap();
        harness.state_mut().activate(Workspace::Home, &ctx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while harness.state().find_reader_tab_by_path(&path).is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "background PDF open did not complete"
            );
            harness.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            harness.state().active,
            Workspace::Home,
            "completion must not steal the workspace"
        );
        harness.state_mut().activate(Workspace::Reader, &ctx);
        assert_eq!(
            harness.state().current_reader_path().as_deref(),
            Some(path.as_str())
        );
        std::fs::remove_file(path).unwrap();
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
            .open_bytes(&ctx, "temporary.pdf", None, pdf.to_vec())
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
    fn slides_presenter_uses_current_distinct_native_display_count() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        assert!(
            !app.slides.ui.presenter_view,
            "Present defaults to slide-only view"
        );
        app.slides
            .run("file.new", serde_json::json!({}))
            .expect("new deck");
        app.slides.ui.presenter_view = true;
        let monitors = std::rc::Rc::new(std::cell::RefCell::new(vec![1_u8]));
        let current = monitors.clone();
        app.slides.services.displays = Some(Box::new(move || {
            connected_display_count(current.borrow().iter().copied())
        }));
        for (connected, presenter) in [
            (vec![1, 1], false), // Duplicate handles are one display.
            (vec![1, 2], true),
            (vec![], true),   // Enumeration unavailable: preserve upstream behavior.
            (vec![2], false), // Disconnecting is seen by the next show.
        ] {
            *monitors.borrow_mut() = connected;
            app.slides.start_show(0, false);
            assert_eq!(app.slides.show.as_ref().expect("show").presenter, presenter);
        }
        app.slides.ui.presenter_view = false;
        *monitors.borrow_mut() = vec![1, 2];
        app.slides.start_show(0, false);
        assert!(!app.slides.show.as_ref().expect("show").presenter);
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
            let mut output = ctx.run_ui(input, |ui| {
                deckcraft_ui_egui::show::ui(&mut slides, ui);
            });
            output.textures_delta.clear();
            slides.show.is_some()
        };
        assert!(frame(false), "wait for the native fullscreen animation");
        assert!(frame(true), "continue while fullscreen");
        assert!(!frame(false), "native Escape must return to the editor");
    }

    #[test]
    fn presentation_fullscreen_fits_one_slide_and_restores_reader_view() {
        use pdfcraft_ui_egui::canvas::{Fit, PageDisplay};
        let ctx = egui::Context::default();
        let mut reader = app(&ctx).reader;
        reader.host_read_only = true;
        let bytes = reader.session.create_blank(960.0, 540.0, 3).unwrap();
        reader
            .open_bytes(&ctx, "slides-preview.pdf", None, bytes.as_ref().clone())
            .unwrap();
        let index = reader.active.unwrap();
        let view = &mut reader.views[index];
        view.host_slide_preview = true;
        view.view.display = PageDisplay::TwoUp;
        view.view.continuous = true;
        view.view.fit = Fit::None;
        view.view.zoom = 1.4;
        view.go_to_page(1);
        reader.set_full_screen(true);
        reader.set_full_screen(true);
        let view = &mut reader.views[index];
        assert_eq!(view.view.fit, Fit::Page);
        assert_eq!(view.view.display, PageDisplay::Single);
        assert!(!view.view.continuous);
        view.go_to_page(2);
        reader.observe_host_fullscreen(Some(false));
        assert!(reader.full_screen(), "wait for the native entry animation");
        reader.observe_host_fullscreen(Some(true));
        reader.observe_host_fullscreen(None);
        assert!(
            reader.full_screen(),
            "an unknown native state is not an exit"
        );
        reader.observe_host_fullscreen(Some(false));
        assert!(
            !reader.full_screen(),
            "native Escape must restore the reading view"
        );
        let view = &reader.views[index];
        assert_eq!(
            (view.view.display, view.view.fit, view.current()),
            (PageDisplay::TwoUp, Fit::None, 2)
        );
        assert!(view.view.continuous);
        assert_eq!(view.view.zoom, 1.4);
        assert!(!reader.session.get(view.id).unwrap().dirty);
        reader.views[index].host_slide_preview = false;
        reader.set_full_screen(true);
        assert!(
            reader.views[index].view.continuous,
            "ordinary PDFs keep their scrolling layout"
        );
        reader.set_full_screen(false);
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
    fn presenter_viewport_close_does_not_close_the_application() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.writer
            .execute("text.insert", json!({"text":"Unsaved"}))
            .expect("insert");
        let presenter = egui::ViewportId::from_hash_of("deckcraft_presenter");
        for viewport_id in [egui::ViewportId::ROOT, presenter] {
            let mut raw = egui::RawInput {
                viewport_id,
                ..Default::default()
            };
            raw.viewports
                .entry(presenter)
                .or_default()
                .events
                .push(egui::ViewportEvent::Close);
            eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
            assert!(
                !app.quit_requested,
                "a child close must not request app quit"
            );
            assert!(!app.force_quit);
            assert!(
                raw.viewports[&presenter]
                    .events
                    .contains(&egui::ViewportEvent::Close)
            );
            assert_eq!(app.writer.session.word_count(), 1);
        }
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
        assert_eq!(app.reader_shortcut, "ctrl+r");
        let mut raw = egui::RawInput::default();
        raw.events
            .push(key_event(egui::Key::R, egui::Modifiers::CTRL));
        eframe::App::raw_input_hook(&mut app, &ctx, &mut raw);
        assert_eq!(app.next, Some(Workspace::Reader));
        assert!(raw.events.is_empty());

        app.next = None;
        app.reader_shortcut = "ctrl+option+k".into();
        let mut raw = egui::RawInput::default();
        raw.events
            .push(key_event(egui::Key::R, egui::Modifiers::CTRL));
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
    fn phone_selection_gesture(
        harness: &mut egui_kittest::Harness<'_, Polymath>,
        from: egui::Pos2,
        to: egui::Pos2,
    ) {
        let points = [
            (egui::TouchPhase::Start, from),
            (egui::TouchPhase::Move, from.lerp(to, 0.35)),
            (egui::TouchPhase::Move, from.lerp(to, 0.7)),
            (egui::TouchPhase::Move, to),
            (egui::TouchPhase::End, to),
        ];
        for (phase, pos) in points {
            harness.event(egui::Event::Touch {
                device_id: egui::TouchDeviceId(0),
                id: egui::TouchId(1),
                phase,
                pos,
                force: None,
            });
            if matches!(phase, egui::TouchPhase::Start | egui::TouchPhase::Move) {
                harness.event(egui::Event::PointerMoved(pos));
            }
            if phase != egui::TouchPhase::Move {
                harness.event(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: phase == egui::TouchPhase::Start,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            if phase == egui::TouchPhase::End {
                harness.event(egui::Event::PointerGone);
            }
            harness.run_steps(1);
            if harness.state().source.is_none() {
                let app = harness.state();
                let view = &app.reader.views[0];
                eprintln!(
                    "PDF touch {phase:?} at {pos:?}: tool={:?}, scroll={}, selected={:?}, raw_selection={:?}, viewport={:?}, pointer={:?}",
                    app.reader.quick_tool,
                    polymath_mobile_ui::scroll_mode(&harness.ctx, "reader"),
                    view.selected_text(),
                    view.session.text.selection,
                    view.viewport_rect(),
                    harness.ctx.input(|input| (
                        input.pointer.latest_pos(),
                        input.pointer.interact_pos(),
                        input.pointer.any_down(),
                        input.events.clone()
                    ))
                );
            }
        }
        harness.run_steps(3);
    }

    #[test]
    fn phone_source_touch_selection_reaches_read_aloud_and_ignores_modal_text() {
        let directory =
            std::env::temp_dir().join(format!("polymath-source-selection-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("Morning reading with a long descriptive filename.txt");
        let content = "Morning light makes reading easy.\nThe original text must remain unchanged.";
        std::fs::write(&path, content).unwrap();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 640.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.open(path.to_str().unwrap(), &cc.egui_ctx).unwrap();
                app
            });
        harness.set_size(egui::vec2(360.0, 640.0));
        harness.run_steps(5);
        assert!((harness.ctx.content_rect().width() - 360.0).abs() < 1.0);
        harness
            .get_by_role_and_label(Role::Button, "Read aloud")
            .click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Select text")
            .click();
        harness.run_steps(3);
        assert!(harness.state().source.as_ref().unwrap().touch_select);
        let text = harness
            .get_by_label("Morning light makes reading easy.")
            .rect();
        phone_selection_gesture(
            &mut harness,
            egui::pos2(text.left() + 1.0, text.center().y),
            egui::pos2(text.left() + 104.0, text.center().y),
        );
        let selected = harness
            .state()
            .mobile_selected_reader_text(&harness.ctx)
            .expect("a finger drag selects source text");
        assert!(
            !selected.trim().is_empty() && content.contains(selected.trim()),
            "selected original text: {selected:?}"
        );
        harness
            .get_by_role_and_label(Role::Button, "Read aloud")
            .click();
        harness.run_steps(3);
        let action = harness.get_by_role_and_label(Role::Button, "Read selection");
        action.scroll_to_me();
        harness.run_steps(3);
        let action = harness
            .get_by_role_and_label(Role::Button, "Read selection")
            .rect();
        assert!(harness.ctx.content_rect().contains_rect(action));
        assert!(action.height() >= 48.0);
        let heading = harness.get_by_label("READ ALOUD").rect();
        phone_selection_gesture(
            &mut harness,
            heading.left_center() + egui::vec2(1.0, 0.0),
            heading.right_center() - egui::vec2(1.0, 0.0),
        );
        assert_eq!(
            harness
                .state()
                .mobile_selected_reader_text(&harness.ctx)
                .as_deref(),
            Some(selected.as_str()),
            "modal text must never replace document selection"
        );
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Read aloud")
            .click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Scroll text")
            .scroll_to_me();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Scroll text")
            .click();
        harness.run_steps(3);
        assert!(
            harness
                .state()
                .mobile_selected_reader_text(&harness.ctx)
                .is_none()
        );
        assert_eq!(harness.state().source.as_ref().unwrap().text, content);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn phone_read_aloud_requires_text_in_the_current_file() {
        let directory = std::env::temp_dir().join(format!(
            "polymath-narration-eligibility-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let text = directory.join("Readable.txt");
        let blank = directory.join("Blank.txt");
        let video = directory.join("Unavailable video.mp4");
        std::fs::write(&text, "A short readable document.").unwrap();
        std::fs::write(&blank, " \n\t ").unwrap();
        std::fs::write(&video, []).unwrap();
        let image =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons/polymath-1024.png");
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 760.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.open(text.to_str().unwrap(), &cc.egui_ctx).unwrap();
                app
            });
        harness.run_steps(5);
        assert!(harness.state().reader_narration_available());
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Read aloud")
                .is_some()
        );
        for path in [&blank, &image, &video] {
            let ctx = harness.ctx.clone();
            harness
                .state_mut()
                .open(path.to_str().unwrap(), &ctx)
                .unwrap();
            harness.run_steps(5);
            assert!(
                !harness.state().reader_narration_available(),
                "{}",
                path.display()
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Read aloud")
                    .is_none()
            );
            harness
                .get_by_role_and_label(Role::Button, "File actions")
                .click();
            harness.run_steps(3);
            assert!(harness.query_by_label("READ ALOUD").is_none());
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Read selection")
                    .is_none()
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Preview Raphael")
                    .is_none()
            );
            harness.key_press(egui::Key::Escape);
            harness.run_steps(3);
        }
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn phone_blank_pdf_has_no_read_aloud_action_after_text_loading() {
        let bytes = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 760.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.reader
                    .open_bytes(&cc.egui_ctx, "Blank.pdf", None, bytes.to_vec())
                    .unwrap();
                app.activate(Workspace::Reader, &cc.egui_ctx);
                app
            });
        for _ in 0..60 {
            harness.run_steps(1);
            if harness.state().reader.views[0].has_page_text(0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            harness.state().reader.views[0].has_page_text(0),
            "wait for an actual empty text layer"
        );
        assert!(!harness.state().reader_narration_available());
        harness
            .get_by_role_and_label(Role::Button, "File actions")
            .click();
        harness.run_steps(3);
        assert!(harness.query_by_label("READ ALOUD").is_none());
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Read page aloud")
                .is_none()
        );
    }

    #[test]
    fn phone_pdf_touch_selects_word_and_exposes_read_selection() {
        let content = "BT /F1 14 Tf 20 150 Td (The quick brown fox) Tj ET";
        let bytes = format!(
            "%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n4 0 obj << /Length {} >> stream\n{content}\nendstream endobj\n5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF",
            content.len()
        );
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 760.0))
            .build_eframe(|cc| {
                let mut app = app(&cc.egui_ctx);
                app.enable_mobile(&cc.egui_ctx);
                app.reader
                    .open_bytes(
                        &cc.egui_ctx,
                        "Converted office document.pdf",
                        None,
                        bytes.into_bytes(),
                    )
                    .unwrap();
                app.activate(Workspace::Reader, &cc.egui_ctx);
                app
            });
        harness.set_size(egui::vec2(360.0, 760.0));
        for _ in 0..60 {
            harness.run_steps(1);
            if harness.state().reader.views[0]
                .glyph_screen_pos(0, 5)
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let select = harness.get_by_role_and_label(Role::Button, "Select");
        eprintln!(
            "PDF Select node before click: {select:?}, rect={:?}, content={:?}, active={:?}",
            select.rect(),
            harness.ctx.content_rect(),
            harness.state().reader.active
        );
        assert!(
            harness.ctx.content_rect().contains_rect(select.rect()),
            "Select must be visible before pointer interaction"
        );
        select.click();
        harness.run_steps(3);
        eprintln!(
            "PDF Select node after click: {:?}",
            harness.get_by_role_and_label(Role::Button, "Select")
        );
        assert!(
            !polymath_mobile_ui::scroll_mode(&harness.ctx, "reader"),
            "Select must disable the reading gesture interceptor"
        );
        assert_eq!(
            harness.state().reader.quick_tool,
            pdfcraft_ui_egui::QuickTool::Select
        );
        let point = harness.state().reader.views[0]
            .glyph_screen_pos(0, 5)
            .expect("PDF text is rendered");
        phone_selection_gesture(&mut harness, point, point);
        assert_eq!(
            harness.state().reader.views[0].selected_text().as_deref(),
            Some("quick")
        );
        let actions = harness.get_by_role_and_label(Role::Button, "File actions");
        assert!(
            harness.ctx.content_rect().contains_rect(actions.rect()),
            "File actions must stay visible while selecting PDF text"
        );
        actions.click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Read selection")
            .scroll_to_me();
        harness.run_steps(3);
        let selection_action = harness
            .get_by_role_and_label(Role::Button, "Read selection")
            .rect();
        assert!(selection_action.height() >= 48.0);
        assert!(harness.ctx.content_rect().contains_rect(selection_action));
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        let ctx = harness.ctx.clone();
        let pdf_tab = harness.state().active_reader_tab().unwrap();
        let image =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons/polymath-1024.png");
        harness
            .state_mut()
            .open(image.to_str().unwrap(), &ctx)
            .unwrap();
        harness.run_steps(3);
        assert_eq!(
            harness.state().reader.views[0].selected_text().as_deref(),
            Some("quick"),
            "switching tabs preserves the PDF selection"
        );
        assert!(
            harness.state().mobile_selected_reader_text(&ctx).is_none(),
            "an image must not narrate the hidden PDF selection"
        );
        assert!(!harness.state().reader_narration_available());
        harness
            .get_by_role_and_label(Role::Button, "File actions")
            .click();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Read selection")
                .is_none()
        );
        assert!(harness.query_by_label("READ ALOUD").is_none());
        harness.key_press(egui::Key::Escape);
        harness.run_steps(3);
        assert!(harness.state_mut().select_reader_tab(pdf_tab, &ctx));
        harness.run_steps(3);
        harness.get_by_role_and_label(Role::Button, "Done").click();
        harness.run_steps(3);
        assert!(harness.state().reader.views[0].selected_text().is_none());
        assert!(polymath_mobile_ui::scroll_mode(&harness.ctx, "reader"));
    }
}
