//! GPUI host shell. Documents are loaded off the UI thread and remain read-only.
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

use gpui::{
    ClipboardItem, Context, Entity, ExternalPaths, FocusHandle, FontWeight, KeyBinding,
    ListHorizontalSizingBehavior, ObjectFit, PathPromptOptions, Render, RenderImage, SharedString,
    UniformListScrollHandle, Window, actions, canvas, div, prelude::*, px, uniform_list,
};

#[path = "home_view.rs"]
mod home_view;
#[path = "reader_home.rs"]
mod reader_home;
#[path = "settings_view.rs"]
mod settings_view;
#[path = "tools_landing.rs"]
mod tools_landing;

use crate::{
    components::{self as ui, ButtonVariant},
    documents::{CloseResult, DocumentContent, DocumentStore, FileKind, PreparedDocument, TabId},
    theme::{Palette, SETTINGS_WIDTH, SIDEBAR_WIDTH, WorkspaceAccent, scaled},
};

actions!(
    polymath,
    [
        OpenFile,
        GoHome,
        ShowSettings,
        CloseTab,
        Quit,
        FocusNext,
        FocusPrevious,
        CopyDocument,
        ToggleOutline,
        ToggleMedia,
        SeekBack,
        SeekForward,
        Escape
    ]
);

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct VoicePreferences {
    voice: String,
    rate_wpm: u32,
    language: String,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Preferences {
    dark: bool,
    reduce_motion: bool,
    voice_settings: Option<VoicePreferences>,
    clipboard_settings: Option<crate::utilities::clipboard::ClipboardPreferences>,
    pdf_comment_preferences: crate::pdf_view::CommentPreferences,
    global_dictation_enabled: bool,
    global_dictation_shortcut: Option<String>,
    recents: Vec<PathBuf>,
    folders: Vec<PathBuf>,
    favorites: Vec<PathBuf>,
    reading_positions: HashMap<PathBuf, crate::pdf_view::PdfReadingPosition>,
}

fn preferences_path() -> Option<PathBuf> {
    if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
        return None;
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home).join("Library/Application Support/Polymath/gpui-preview.json")
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Utility {
    PdfCombine,
    Compress,
    Video,
    Whiteboard,
    Services,
    Clipboard,
}

pub struct Shell {
    focus: FocusHandle,
    brand: Option<Arc<RenderImage>>,
    server: Option<crate::control::Server>,
    tools_mode: bool,
    pending_tool_group: Option<String>,
    combine: Option<Entity<crate::pdf_view::CombineView>>,
    services: Option<Entity<crate::utilities::services::ServicesView>>,
    clipboard: Option<Entity<crate::utilities::clipboard::ClipboardView>>,
    clipboard_shortcuts: Option<Entity<crate::utilities::clipboard::ClipboardShortcuts>>,
    services_target: Option<(Entity<crate::editors::view::EditorView>, Option<u64>)>,
    library: Vec<crate::library::Entry>,
    library_loading: bool,
    library_kind: Option<FileKind>,
    library_limit: usize,
    selected_folder: Option<PathBuf>,
    library_search: Entity<crate::editors::input::TextInput>,
    documents: DocumentStore,
    lines: HashMap<TabId, Arc<Vec<SharedString>>>,
    source_mode: HashSet<TabId>,
    source_views: HashMap<TabId, Entity<crate::source_view::SourceView>>,
    images: HashMap<TabId, Arc<RenderImage>>,
    image_views: HashMap<TabId, Entity<crate::image_view::ImageView>>,
    epub_views: HashMap<TabId, Entity<crate::epub_view::EpubView>>,
    image_workspace: Option<Entity<crate::editors::images_view::ImagesView>>,
    images_active: bool,
    password_views: HashMap<TabId, Entity<crate::pdf_password::PasswordView>>,
    pdf_views: HashMap<TabId, Entity<crate::pdf_view::PdfView>>,
    pending_pdf_focus: Option<TabId>,
    media_views: HashMap<TabId, Entity<crate::media::MediaView>>,
    archive_views: HashMap<TabId, Entity<crate::utilities::ArchiveView>>,
    compress: Option<Entity<crate::utilities::CompressView>>,
    whiteboard: Option<Entity<crate::whiteboard::WhiteboardView>>,
    video: Option<Entity<crate::utilities::video::VideoView>>,
    utility: Option<Utility>,
    editors: Vec<(String, Entity<crate::editors::view::EditorView>)>,
    active_editor: Option<usize>,
    subscriptions: Vec<gpui::Subscription>,
    preferences: Preferences,
    home: bool,
    settings: bool,
    settings_page: usize,
    outline: bool,
    loading: bool,
    quit_pending: bool,
    notice: Option<String>,
    scrolls: HashMap<TabId, UniformListScrollHandle>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::editors::input::bind_keys(cx);
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(150)).await;
                if this
                    .update(cx, |this, cx| {
                        if this.quit_pending {
                            if !this.jobs_running(cx) {
                                cx.quit();
                            }
                            return;
                        }
                        this.poll_control(cx);
                        if !this.loading {
                            let events = cx.global::<crate::bootstrap::NativeOpens>().0.clone();
                            let paths = events
                                .lock()
                                .ok()
                                .map(|mut queue| std::mem::take(&mut *queue))
                                .unwrap_or_default();
                            if !paths.is_empty() {
                                this.open_paths(paths, cx);
                                cx.activate(true);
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
        cx.bind_keys([
            KeyBinding::new("cmd-o", OpenFile, Some("!PolymathShortcutRecording")),
            KeyBinding::new("cmd-1", GoHome, Some("!PolymathShortcutRecording")),
            KeyBinding::new("cmd-0", GoHome, Some("!PolymathShortcutRecording")),
            KeyBinding::new("cmd-,", ShowSettings, Some("!PolymathShortcutRecording")),
            KeyBinding::new("cmd-w", CloseTab, Some("!PolymathShortcutRecording")),
            KeyBinding::new("cmd-q", Quit, Some("!PolymathShortcutRecording")),
            KeyBinding::new("tab", FocusNext, Some("!PolymathShortcutRecording")),
            KeyBinding::new(
                "shift-tab",
                FocusPrevious,
                Some("!PolymathShortcutRecording"),
            ),
            KeyBinding::new(
                "cmd-shift-c",
                CopyDocument,
                Some("!PolymathShortcutRecording"),
            ),
            KeyBinding::new(
                "cmd-shift-o",
                ToggleOutline,
                Some("!PolymathShortcutRecording"),
            ),
            KeyBinding::new(
                "space",
                ToggleMedia,
                Some("ReaderMedia && !PolymathTextInput"),
            ),
            KeyBinding::new("left", SeekBack, Some("ReaderMedia && !PolymathTextInput")),
            KeyBinding::new(
                "right",
                SeekForward,
                Some("ReaderMedia && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "space",
                ToggleMedia,
                Some("VideoTimeline && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "left",
                SeekBack,
                Some("VideoTimeline && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "right",
                SeekForward,
                Some("VideoTimeline && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "escape",
                Escape,
                Some("PolymathShell && !PolymathShortcutRecording && !PolymathSlideShow"),
            ),
        ]);
        // AppKit derives menu key equivalents from the bindings present at creation.
        cx.set_menus(vec![
            gpui::Menu {
                name: "Polymath".into(),
                items: vec![
                    gpui::MenuItem::action("Settings", ShowSettings),
                    gpui::MenuItem::separator(),
                    gpui::MenuItem::os_submenu("Services", gpui::SystemMenuType::Services),
                    gpui::MenuItem::separator(),
                    gpui::MenuItem::action("Quit Polymath", Quit),
                ],
            },
            gpui::Menu {
                name: "File".into(),
                items: vec![
                    gpui::MenuItem::action("Open", OpenFile),
                    gpui::MenuItem::action("Close", CloseTab),
                ],
            },
            gpui::Menu {
                name: "View".into(),
                items: vec![gpui::MenuItem::action("Home", GoHome)],
            },
        ]);
        let focus = cx.focus_handle();
        window.focus(&focus);
        let owner = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            owner
                .update(cx, |this, cx| {
                    this.quit(&Quit, window, cx);
                    false
                })
                .unwrap_or(true)
        });
        let preferences: Preferences = preferences_path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut view = Self {
            focus,
            server: None,
            brand: image::load_from_memory(include_bytes!("../../assets/icons/polymath-1024.png"))
                .ok()
                .map(|image| {
                    let mut pixels = image.thumbnail(64, 64).to_rgba8();
                    for pixel in pixels.pixels_mut() {
                        pixel.0.swap(0, 2);
                    }
                    Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
                }),
            tools_mode: false,
            pending_tool_group: None,
            combine: None,
            services: None,
            clipboard: None,
            clipboard_shortcuts: None,
            services_target: None,
            library: Vec::new(),
            library_loading: false,
            library_kind: None,
            library_limit: 100,
            selected_folder: None,
            library_search: cx
                .new(|cx| crate::editors::input::TextInput::new("", preferences.dark, cx)),
            documents: DocumentStore::default(),
            lines: HashMap::new(),
            source_mode: HashSet::new(),
            source_views: HashMap::new(),
            images: HashMap::new(),
            image_views: HashMap::new(),
            epub_views: HashMap::new(),
            image_workspace: None,
            images_active: false,
            password_views: HashMap::new(),
            pdf_views: HashMap::new(),
            pending_pdf_focus: None,
            media_views: HashMap::new(),
            archive_views: HashMap::new(),
            compress: None,
            video: None,
            whiteboard: None,
            utility: None,
            editors: Vec::new(),
            active_editor: None,
            subscriptions: Vec::new(),
            preferences,
            home: true,
            settings: false,
            settings_page: 0,
            outline: false,
            loading: false,
            quit_pending: false,
            notice: None,
            scrolls: HashMap::new(),
        };
        // Explicit local diagnostics for close/quit, Find, Escape and F4; never log typed text.
        if std::env::var_os("POLYMATH_GPUI_KEY_DIAGNOSTICS").is_some() {
            view.subscriptions
                .push(cx.intercept_keystrokes(|event, _, _| {
                    if matches!(event.keystroke.key.as_str(), "escape" | "f4")
                        || (event.keystroke.modifiers.platform
                            && matches!(event.keystroke.key.as_str(), "w" | "q" | "f" | "h" | "g"))
                    {
                        eprintln!(
                            "close-shortcut received key={} contexts={:?}",
                            event.keystroke.key, event.context_stack
                        );
                    }
                }));
            view.subscriptions
                .push(cx.observe_keystrokes(|_, event, _, _| {
                    if matches!(event.keystroke.key.as_str(), "escape" | "f4")
                        || (event.keystroke.modifiers.platform
                            && matches!(event.keystroke.key.as_str(), "w" | "q" | "f" | "h" | "g"))
                    {
                        eprintln!(
                            "close-shortcut resolved key={} action={:?}",
                            event.keystroke.key,
                            event.action.as_ref().map(|a| a.name())
                        );
                    }
                }));
        }
        let mut paths = Vec::new();
        let mut workspace = None;
        let mut arguments = std::env::args_os().skip(1);
        while let Some(argument) = arguments.next() {
            if argument == "--control" {
                if let Some(path) = arguments.next() {
                    match crate::control::start(PathBuf::from(path)) {
                        Ok(server) => view.server = Some(server),
                        Err(error) => {
                            view.notice = Some(format!("Agent control could not start: {error}"))
                        }
                    }
                }
                continue;
            }
            if argument == "--workspace" {
                workspace = arguments.next().and_then(|s| s.into_string().ok());
                continue;
            }

            if argument == "--dark" {
                view.preferences.dark = true;
            } else if argument == "--light" {
                view.preferences.dark = false;
            } else if argument == "--settings" {
                view.settings = true;
            } else {
                paths.push(PathBuf::from(argument));
            }
        }
        view.subscriptions.push(cx.subscribe(
            &view.library_search,
            |_, _, _: &crate::editors::input::Changed, cx| cx.notify(),
        ));
        match workspace.as_deref() {
            Some("reader") => {
                view.home = false;
                if !paths.is_empty() {
                    view.open_paths(paths, cx);
                }
            }
            Some("writer") => view.open_editor(
                crate::editors::view::EditorKind::Writer,
                paths.into_iter().next(),
                cx,
            ),
            Some("sheets") => view.open_editor(
                crate::editors::view::EditorKind::Sheets,
                paths.into_iter().next(),
                cx,
            ),
            Some("slides") => view.open_editor(
                crate::editors::view::EditorKind::Slides,
                paths.into_iter().next(),
                cx,
            ),
            Some("images") => {
                if let Some(path) = paths.into_iter().next() {
                    view.open_image_editor(path, cx);
                } else {
                    view.show_images(cx);
                }
            }
            Some("tools") | Some("pdf-tools") => {
                view.tools_mode = true;
                view.home = false;
                if !paths.is_empty() {
                    view.open_paths(paths, cx);
                }
            }
            Some("services") => view.show_services(cx),
            Some("clipboard") => view.show_clipboard(cx),
            Some("whiteboard") => view.show_whiteboard(cx),
            Some("video") => view.show_video(paths.into_iter().next(), cx),
            Some("compress") => {
                view.compress =
                    Some(cx.new(|_| crate::utilities::CompressView::new(view.preferences.dark)));
                view.utility = Some(Utility::Compress);
                view.home = false;
            }
            _ => {
                if !paths.is_empty() {
                    view.open_paths(paths, cx);
                }
            }
        }
        if view
            .preferences
            .clipboard_settings
            .as_ref()
            .is_some_and(|prefs| prefs.enabled || prefs.shortcuts_enabled)
        {
            view.ensure_clipboard(cx);
        }
        if view.preferences.global_dictation_enabled {
            view.ensure_services(cx);
        }
        view
    }

    fn poll_control(&mut self, cx: &mut Context<Self>) {
        use serde_json::json;
        while let Some(request) = self
            .server
            .as_ref()
            .and_then(|s| s.requests.try_recv().ok())
        {
            if request.cancelled.load(std::sync::atomic::Ordering::Relaxed)
                || std::time::Instant::now() >= request.expires
            {
                continue;
            }
            let params = &request.params;
            let result: Result<serde_json::Value, String> = (|| match request.method.as_str() {
                "app.inspect" => Ok(
                    json!({"workspace":self.workspace_identity(cx).1,"dark":self.preferences.dark,"loading":self.loading,"dirty":self.has_dirty(cx),"readerTabs":self.documents.tabs().len(),"editorTabs":self.editors.len()}),
                ),
                "app.activate" => {
                    cx.activate(true);
                    if params["raiseWindow"].as_bool() == Some(true) {
                        for window in cx.windows() {
                            let _ = window.update(cx, |_, window, _| {
                                if params["windowTitle"]
                                    .as_str()
                                    .is_none_or(|title| window.window_title() == title)
                                {
                                    window.activate_window();
                                }
                            });
                        }
                    }
                    Ok(json!({"activated":true}))
                }
                "app.theme" => {
                    self.set_theme(params["dark"].as_bool().ok_or("Provide dark")?, cx);
                    Ok(json!({"dark":self.preferences.dark}))
                }
                "app.open" => {
                    let path = PathBuf::from(params["path"].as_str().ok_or("Provide path")?);
                    if self.loading {
                        return Err("A file is already opening".into());
                    }
                    self.open_paths(vec![path], cx);
                    Ok(json!({"state":"loading","workspace":"reader"}))
                }
                "app.workspace" => {
                    let name = params["workspace"].as_str().ok_or("Provide workspace")?;
                    match name {
                        "home" => {
                            self.home = true;
                            self.utility = None;
                        }
                        "reader" | "tools" => {
                            self.home = false;
                            self.utility = None;
                            self.active_editor = None;
                            self.images_active = false;
                            self.tools_mode = name == "tools";
                        }
                        "writer" | "sheets" | "slides" => {
                            if let Some(i) = self.editors.iter().rposition(|(_, v)| {
                                v.read(cx).inspect()["workspace"].as_str() == Some(name)
                            }) {
                                self.home = false;
                                self.utility = None;
                                self.active_editor = Some(i);
                                self.images_active = false;
                            } else {
                                let kind = match name {
                                    "writer" => crate::editors::view::EditorKind::Writer,
                                    "sheets" => crate::editors::view::EditorKind::Sheets,
                                    _ => crate::editors::view::EditorKind::Slides,
                                };
                                self.open_editor(kind, None, cx);
                            }
                        }
                        "images" => self.show_images(cx),
                        "video" => self.show_video(None, cx),
                        "whiteboard" => self.show_whiteboard(cx),
                        _ => return Err("Unknown workspace".into()),
                    }
                    cx.notify();
                    Ok(json!({"workspace":name}))
                }
                "presentation.inspect" => self
                    .editors
                    .iter()
                    .rev()
                    .find(|(_, v)| v.read(cx).inspect()["workspace"].as_str() == Some("slides"))
                    .map(|(_, v)| v.read(cx).inspect_presentation(cx))
                    .ok_or_else(|| "Open Slides first".into()),
                "document.inspect" if params["workspace"].as_str() == Some("epub") => self
                    .documents
                    .active()
                    .and_then(|tab| self.epub_views.get(&tab.id))
                    .map(|v| v.read(cx).inspect())
                    .ok_or_else(|| "Open an EPUB first".into()),
                "document.inspect" if params["workspace"].as_str() == Some("pdf") => self
                    .documents
                    .active()
                    .and_then(|tab| self.pdf_views.get(&tab.id))
                    .map(|view| view.read(cx).inspect_geometry())
                    .ok_or_else(|| "Open a PDF first".into()),
                "document.inspect" if params["workspace"].as_str() == Some("whiteboard") => self
                    .whiteboard
                    .as_ref()
                    .map(|view| view.read(cx).inspect())
                    .ok_or_else(|| "Open the Whiteboard workspace first".into()),
                "engine.commands" | "document.inspect" | "engine.execute" => {
                    let workspace = params["workspace"].as_str();
                    let view = self
                        .editors
                        .iter()
                        .rev()
                        .find(|(_, v)| {
                            workspace.is_none_or(|w| {
                                v.read(cx).inspect()["workspace"].as_str() == Some(w)
                            })
                        })
                        .map(|(_, v)| v.clone())
                        .ok_or("Open the requested editor first")?;
                    match request.method.as_str() {
                        "engine.commands" => Ok(json!(view.read(cx).commands())),
                        "document.inspect" => Ok(view.read(cx).inspect()),
                        _ => view.update(cx, |v, cx| {
                            v.execute(
                                params["command"].as_str().unwrap_or(""),
                                params.get("params").cloned().unwrap_or(json!({})),
                                cx,
                            )
                        }),
                    }
                }
                "app.quit" => {
                    if self.has_dirty(cx) {
                        return Err("Unsaved work remains".into());
                    }
                    self.remember_reading_positions(cx);
                    self.begin_quit(cx);
                    Ok(json!({"quitting":true}))
                }
                _ => Err(format!(
                    "Unsupported GPUI control method: {}",
                    request.method
                )),
            })();
            let _ = request.reply.send(match result {
                Ok(v) => crate::control::ok(v),
                Err(e) => crate::control::error(e),
            });
        }
    }

    fn has_dirty(&self, cx: &gpui::App) -> bool {
        self.combine
            .as_ref()
            .is_some_and(|view| view.read(cx).busy())
            || self
                .compress
                .as_ref()
                .is_some_and(|v| v.read(cx).has_running())
            || !self.documents.dirty_tabs().is_empty()
            || self.whiteboard.as_ref().is_some_and(|v| v.read(cx).dirty())
            || self
                .video
                .as_ref()
                .is_some_and(|v| v.read(cx).has_unsaved_work())
            || self
                .image_workspace
                .as_ref()
                .is_some_and(|view| view.read(cx).dirty())
            || self.editors.iter().any(|(_, view)| view.read(cx).dirty())
            || self.pdf_views.values().any(|view| view.read(cx).dirty())
    }

    fn show_whiteboard(&mut self, cx: &mut Context<Self>) {
        if self.whiteboard.is_none() {
            self.whiteboard = Some(
                cx.new(|cx| crate::whiteboard::WhiteboardView::load(self.preferences.dark, cx)),
            );
        }
        self.utility = Some(Utility::Whiteboard);
        self.active_editor = None;
        self.images_active = false;
        self.home = false;
        self.settings = false;
        cx.notify();
    }
    fn show_video(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.video.is_none() {
            self.video = Some(
                cx.new(|cx| crate::utilities::video::VideoView::new(self.preferences.dark, cx)),
            );
        }
        if let (Some(view), Some(path)) = (&self.video, path) {
            view.update(cx, |v, cx| v.add_paths(vec![path], false, cx));
        }
        self.utility = Some(Utility::Video);
        self.active_editor = None;
        self.images_active = false;
        self.home = false;
        self.settings = false;
        cx.notify();
    }

    fn show_images(&mut self, cx: &mut Context<Self>) {
        if self.image_workspace.is_none() {
            let view = cx.new(|cx| {
                crate::editors::images_view::ImagesView::workspace(self.preferences.dark, cx)
            });
            self.subscriptions
                .push(cx.observe(&view, |_, _, cx| cx.notify()));
            self.image_workspace = Some(view);
        }
        self.images_active = true;
        self.active_editor = None;
        self.utility = None;
        self.home = false;
        self.settings = false;
        cx.notify();
    }

    fn open_image_editor(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.show_images(cx);
        if let Some(view) = &self.image_workspace {
            view.update(cx, |view, cx| view.open_path(path, cx));
        }
    }

    fn open_editor(
        &mut self,
        kind: crate::editors::view::EditorKind,
        path: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = &path {
            let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
            if let Some(index) = self
                .editors
                .iter()
                .position(|(_, view)| view.read(cx).document_path().as_ref() == Some(&canonical))
            {
                self.active_editor = Some(index);
                self.images_active = false;
                self.utility = None;
                self.home = false;
                self.settings = false;
                cx.notify();
                return;
            }
        }
        if self.loading {
            return;
        }
        self.loading = true;
        let title = path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| {
                match kind {
                    crate::editors::view::EditorKind::Writer => "Untitled document",
                    crate::editors::view::EditorKind::Sheets => "Untitled workbook",
                    crate::editors::view::EditorKind::Slides => "Untitled presentation",
                }
                .into()
            });
        enum Prepared {
            Writer(crate::editors::writer::WriterEditor),
            Sheets(crate::editors::sheets::SheetsEditor),
            Slides(crate::editors::slides::SlidesEditor),
        }
        let task = cx.background_executor().spawn(async move {
            use crate::editors::{
                sheets::SheetsEditor, slides::SlidesEditor, view::EditorKind, writer::WriterEditor,
            };
            Ok::<_, String>(match kind {
                EditorKind::Writer => Prepared::Writer(match path {
                    Some(path) => WriterEditor::open(&path)?,
                    None => WriterEditor::new_document(),
                }),
                EditorKind::Sheets => Prepared::Sheets(match path {
                    Some(path) => SheetsEditor::open(&path)?,
                    None => SheetsEditor::new_document(),
                }),
                EditorKind::Slides => Prepared::Slides(match path {
                    Some(path) => SlidesEditor::open(&path)?,
                    None => SlidesEditor::new_document()?,
                }),
            })
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(prepared) => {
                        let view = cx.new(|cx| match prepared {
                            Prepared::Writer(e) => crate::editors::view::EditorView::from_writer(
                                e,
                                this.preferences.dark,
                                cx,
                            ),
                            Prepared::Sheets(e) => crate::editors::view::EditorView::from_sheets(
                                e,
                                this.preferences.dark,
                                cx,
                            ),
                            Prepared::Slides(e) => crate::editors::view::EditorView::from_slides(
                                e,
                                this.preferences.dark,
                                cx,
                            ),
                        });
                        this.subscriptions
                            .push(cx.observe(&view, |_, _, cx| cx.notify()));
                        this.subscriptions.push(cx.subscribe(
                            &view,
                            move |this, _, event: &crate::editors::view::EditorRequested, cx| {
                                match event {
                                    crate::editors::view::EditorRequested::New(kind) => {
                                        this.open_editor(*kind, None, cx)
                                    }
                                    crate::editors::view::EditorRequested::Open => {
                                        this.prompt_editor_file(kind, cx)
                                    }
                                }
                            },
                        ));
                        this.images_active = false;
                        this.active_editor = Some(this.editors.len());
                        this.editors.push((title, view));
                        this.home = false;
                        this.settings = false;
                        this.utility = None;
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn workspace_identity(&self, cx: &gpui::App) -> (&'static str, &'static str, WorkspaceAccent) {
        if self.home {
            return ("Home", "home", WorkspaceAccent::Home);
        }
        match self.utility {
            Some(Utility::Video) => return ("Video", "video", WorkspaceAccent::Video),
            Some(Utility::Compress) => return ("Compress", "compress", WorkspaceAccent::Compress),
            Some(Utility::Whiteboard) => {
                return ("Whiteboard", "whiteboard", WorkspaceAccent::Whiteboard);
            }
            _ => {}
        }
        if self.images_active {
            return ("Images", "images", WorkspaceAccent::Images);
        }
        if let Some(index) = self.active_editor {
            match self.editors[index].1.read(cx).inspect()["workspace"].as_str() {
                Some("writer") => return ("Writer", "writer", WorkspaceAccent::Writer),
                Some("sheets") => return ("Sheets", "sheets", WorkspaceAccent::Sheets),
                Some("slides") => return ("Slides", "slides", WorkspaceAccent::Slides),
                _ => {}
            }
        }
        if self.tools_mode {
            ("PDF Tools", "tools", WorkspaceAccent::Tools)
        } else {
            ("Reader", "reader", WorkspaceAccent::Reader)
        }
    }
    fn open_created_pdf(&mut self, event: &crate::pdf_view::Created, cx: &mut Context<Self>) {
        match self.documents.insert_generated(
            event.name.clone(),
            DocumentContent::Pdf(event.document.clone()),
        ) {
            Ok(id) => {
                let view = cx.new(|cx| {
                    crate::pdf_view::PdfView::new(event.document.clone(), self.preferences.dark, cx)
                });
                self.subscriptions.push(cx.subscribe(
                    &view,
                    move |this, view, _: &crate::pdf_view::Changed, cx| {
                        this.documents
                            .mark_dirty(id, view.read(cx).dirty() || view.read(cx).busy());
                        cx.notify();
                    },
                ));
                self.subscribe_pdf_creation(&view, cx);
                self.pdf_views.insert(id, view);
                self.pending_pdf_focus = Some(id);
                self.home = false;
                self.utility = None;
                self.active_editor = None;
                self.images_active = false;
                cx.notify();
            }
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }
    fn subscribe_pdf_creation(
        &mut self,
        view: &Entity<crate::pdf_view::PdfView>,
        cx: &mut Context<Self>,
    ) {
        view.update(cx, |view, cx| {
            view.set_comment_preferences(self.preferences.pdf_comment_preferences.clone(), cx);
        });
        self.subscriptions.push(cx.subscribe(
            view,
            |this, source, event: &crate::pdf_view::CommentPreferencesChanged, cx| {
                this.preferences.pdf_comment_preferences = event.0.clone();
                for view in this.pdf_views.values() {
                    if view.entity_id() != source.entity_id() {
                        view.update(cx, |view, cx| {
                            view.set_comment_preferences(event.0.clone(), cx);
                        });
                    }
                }
                this.save_preferences();
            },
        ));
        self.subscriptions.push(
            cx.subscribe(view, |this, _, event: &crate::pdf_view::Created, cx| {
                this.open_created_pdf(event, cx)
            }),
        );
        self.subscriptions.push(cx.subscribe(
            view,
            |this, _, _: &crate::pdf_view::CombineRequested, cx| this.show_combine(cx),
        ));
    }
    fn show_combine(&mut self, cx: &mut Context<Self>) {
        if self.combine.is_none() {
            let view = cx.new(|cx| crate::pdf_view::CombineView::new(self.preferences.dark, cx));
            self.subscriptions.push(
                cx.subscribe(&view, |this, _, event: &crate::pdf_view::Created, cx| {
                    this.open_created_pdf(event, cx)
                }),
            );
            self.subscriptions
                .push(cx.observe(&view, |_, _, cx| cx.notify()));
            self.combine = Some(view);
        }
        self.pending_tool_group = Some("combine".into());
        self.tools_mode = true;
        self.utility = Some(Utility::PdfCombine);
        self.active_editor = None;
        self.images_active = false;
        self.home = false;
        cx.notify();
    }
    fn ensure_clipboard(&mut self, cx: &mut Context<Self>) {
        if self.clipboard.is_none() {
            let view = cx.new(|cx| {
                crate::utilities::clipboard::ClipboardView::new(self.preferences.dark, cx)
            });
            self.subscriptions.push(cx.subscribe(
                &view,
                |this, _, event: &crate::utilities::clipboard::HelperAction, cx| {
                    use crate::utilities::clipboard::bridge::ClipboardAction;
                    match &event.0 {
                        ClipboardAction::OpenApp => cx.activate(true),
                        ClipboardAction::OpenReader => {
                            this.home = false;
                            this.utility = None;
                            this.active_editor = None;
                            this.images_active = false;
                            cx.activate(true);
                        }
                        ClipboardAction::QuitApp => {
                            if this.has_dirty(cx) {
                                this.notice =
                                    Some("Save or discard open work before quitting.".into());
                                cx.activate(true);
                            } else {
                                this.begin_quit(cx);
                            }
                        }
                        ClipboardAction::ReadSelection(text) => {
                            this.ensure_services(cx);
                            if let Some(view) = &this.services {
                                view.update(cx, |v, cx| v.read_text(text, cx));
                            }
                        }
                        ClipboardAction::StopReading => {
                            if let Some(view) = &this.services {
                                view.update(cx, |v, cx| v.stop(cx));
                            }
                        }
                    }
                    cx.notify();
                },
            ));
            self.subscriptions.push(cx.subscribe(
                &view,
                |this, _, event: &crate::utilities::clipboard::PreferencesChanged, _| {
                    this.preferences.clipboard_settings = Some(event.0.clone());
                    this.save_preferences();
                },
            ));
            if let Some(preferences) = self.preferences.clipboard_settings.clone() {
                view.update(cx, |view, cx| view.apply_preferences(preferences, cx));
            }
            self.clipboard_shortcuts = Some(cx.new(|cx| {
                crate::utilities::clipboard::ClipboardShortcuts::new(
                    view.clone(),
                    self.preferences.dark,
                    cx,
                )
            }));
            self.clipboard = Some(view);
        }
    }
    fn show_clipboard(&mut self, cx: &mut Context<Self>) {
        self.ensure_clipboard(cx);
        self.utility = Some(Utility::Clipboard);
        self.home = false;
        cx.notify();
    }
    fn ensure_services(&mut self, cx: &mut Context<Self>) {
        if self.services.is_none() {
            let view = cx.new(|cx| {
                let mut view =
                    crate::utilities::services::ServicesView::new(self.preferences.dark, cx);
                if let Some(preferences) = &self.preferences.voice_settings {
                    view.voice.voice = preferences.voice.clone();
                    view.voice.rate_wpm = preferences.rate_wpm.clamp(140, 260);
                    view.voice.language = preferences.language.clone();
                }
                if let Some(shortcut) = &self.preferences.global_dictation_shortcut {
                    view.global_dictation.shortcut = shortcut.clone();
                }
                if self.preferences.global_dictation_enabled {
                    view.global_dictation
                        .set_enabled(true, &view.voice.language);
                }
                view
            });
            self.subscriptions.push(cx.subscribe(
                &view,
                |this, _, event: &crate::utilities::services::GlobalPreferencesChanged, cx| {
                    this.preferences.global_dictation_enabled = event.enabled;
                    this.preferences.global_dictation_shortcut = Some(event.shortcut.clone());
                    this.save_preferences();
                    cx.notify();
                },
            ));
            self.subscriptions.push(cx.subscribe(&view, |this, services, _: &crate::utilities::services::ReadPdf, cx| {
                let source = this.documents.active()
                    .and_then(|tab| this.pdf_views.get(&tab.id))
                    .and_then(|pdf| pdf.read(cx).narration_source());
                if let Some((source, page)) = source {
                    services.update(cx, |v, cx| {
                        v.voice.narration.start(source, page, &v.voice.voice, v.voice.rate_wpm);
                        cx.notify();
                    });
                } else {
                    this.notice = Some("The PDF is busy. Try Read PDF again when the current operation finishes.".into());
                }
                cx.notify();
            }));
            self.subscriptions.push(cx.subscribe(
                &view,
                |this, _, event: &crate::utilities::services::PreferencesChanged, cx| {
                    this.preferences.voice_settings = Some(VoicePreferences {
                        voice: event.voice.clone(),
                        rate_wpm: event.rate_wpm,
                        language: event.language.clone(),
                    });
                    this.save_preferences();
                    cx.notify();
                },
            ));
            self.subscriptions.push(cx.subscribe(&view,|this,_,event:&crate::utilities::services::Dictated,cx|{
                if let Some((view,token))=&this.services_target{
                    if !this.home && this.active_editor.is_some_and(|i|this.editors[i].1.entity_id()==view.entity_id()) && view.entity_id().as_u64()==event.document && token==&event.focus && view.read(cx).focus_token()==*token{
                        this.notice=view.update(cx,|v,cx|v.insert_text(&event.text,cx)).err();
                    }else{this.notice=Some("The insertion point changed. Your transcription remains in Voice so you can copy it.".into());}
                }cx.notify();
            }));
            self.subscriptions.push(cx.subscribe(
                &view,
                |this, _, event: &crate::utilities::services::Generated, cx| {
                    if let Some((view, token)) = &this.services_target {
                        if this
                            .editors
                            .iter()
                            .any(|(_, v)| v.entity_id() == view.entity_id())
                            && view.read(cx).focus_token() == *token
                        {
                            this.notice = view
                                .update(cx, |v, cx| v.insert_text(&event.text, cx))
                                .err();
                        } else {
                            this.notice = Some(
                                "Select the insertion point again before inserting this response."
                                    .into(),
                            );
                        }
                    } else {
                        this.notice = Some("Open an editor to insert this response.".into());
                    }
                    cx.notify();
                },
            ));
            self.subscriptions
                .push(cx.observe(&view, |_, _, cx| cx.notify()));
            self.services = Some(view);
        }
    }
    fn show_services(&mut self, cx: &mut Context<Self>) {
        self.ensure_services(cx);
        self.services_target = self.active_editor.map(|i| {
            let v = self.editors[i].1.clone();
            let token = v.read(cx).focus_token();
            (v, token)
        });
        let text = if let Some((view, _)) = &self.services_target {
            let selected = view.read(cx).selected_text();
            if selected.is_empty() {
                view.read(cx).readable_text()
            } else {
                selected
            }
        } else {
            self.documents
                .active()
                .map(|tab| match &tab.content {
                    DocumentContent::Text(t) | DocumentContent::Markdown { text: t, .. } => {
                        t.chars().take(100_000).collect::<String>()
                    }
                    _ => self
                        .pdf_views
                        .get(&tab.id)
                        .map(|v| v.read(cx).readable_text())
                        .unwrap_or_default(),
                })
                .unwrap_or_default()
        };
        let pdf_available = self.active_editor.is_none()
            && self
                .documents
                .active()
                .is_some_and(|tab| self.pdf_views.contains_key(&tab.id));
        if let Some(view) = &self.services {
            view.update(cx, |v, cx| {
                v.set_pdf_available(pdf_available, cx);
                v.set_text(&text, cx);
                let target = self
                    .services_target
                    .as_ref()
                    .map(|(v, t)| (v.entity_id().as_u64(), *t))
                    .unwrap_or((0, None));
                v.set_target(target.0, target.1);
            });
        }
        self.utility = Some(Utility::Services);
        self.home = false;
        cx.notify();
    }

    fn palette(&self) -> Palette {
        Palette::new(
            self.preferences.dark,
            if self.home {
                WorkspaceAccent::Home
            } else {
                WorkspaceAccent::Reader
            },
        )
    }

    fn remember_reading_positions(&mut self, cx: &gpui::App) {
        for tab in self.documents.tabs().iter().filter(|tab| !tab.generated) {
            if let Some(view) = self.pdf_views.get(&tab.id) {
                self.preferences
                    .reading_positions
                    .insert(tab.path.clone(), view.read(cx).reading_position());
            }
        }
        self.preferences.reading_positions.retain(|path, _| {
            self.preferences.recents.contains(path) || self.preferences.favorites.contains(path)
        });
        self.save_preferences();
    }

    fn save_preferences(&mut self) {
        if std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_some() {
            return;
        }
        let result = (|| -> Result<(), String> {
            let path =
                preferences_path().ok_or("The application preferences folder is unavailable.")?;
            let parent = path.parent().ok_or("Invalid preferences location.")?;
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            let bytes = serde_json::to_vec_pretty(&self.preferences).map_err(|e| e.to_string())?;
            let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
            std::fs::rename(temporary, path).map_err(|e| e.to_string())
        })();
        if let Err(error) = result {
            self.notice = Some(format!("Could not save appearance: {error}"));
        }
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| {
                        if !this.preferences.folders.contains(&path) {
                            this.preferences.folders.push(path.clone());
                            this.save_preferences();
                        }
                        this.scan_folder(path, cx);
                    });
                }
            }
        })
        .detach();
    }
    fn scan_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.selected_folder = Some(path.clone());
        self.library_limit = 100;
        self.library.clear();
        self.library_loading = true;
        let requested = path.clone();
        let task = cx
            .background_executor()
            .spawn(async move { crate::library::scan(&path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.selected_folder.as_ref() != Some(&requested) {
                    return;
                }
                this.library_loading = false;
                match result {
                    Ok(entries) => this.library = entries,
                    Err(error) => {
                        this.library.clear();
                        this.notice = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn prompt_editor_file(
        &mut self,
        kind: crate::editors::view::EditorKind,
        cx: &mut Context<Self>,
    ) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                if let Some(path) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| this.open_editor(kind, Some(path), cx));
                }
            }
        })
        .detach();
    }

    fn open_file(&mut self, _: &OpenFile, _: &mut Window, cx: &mut Context<Self>) {
        if !self.home && self.utility.is_none() && self.active_editor.is_some() {
            let kind = match self.workspace_identity(cx).1 {
                "sheets" => crate::editors::view::EditorKind::Sheets,
                "slides" => crate::editors::view::EditorKind::Slides,
                _ => crate::editors::view::EditorKind::Writer,
            };
            self.prompt_editor_file(kind, cx);
            return;
        }
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Open".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                let _ = this.update(cx, |this, cx| this.open_paths(paths, cx));
            }
        })
        .detach();
    }

    fn open_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.len() > 32 {
            self.notice = Some("Open up to 32 files at a time.".into());
            cx.notify();
            return;
        }
        if self.loading {
            self.notice = Some("A file is still opening. Try again when it finishes.".into());
            cx.notify();
            return;
        }
        self.loading = true;
        self.notice = None;
        let task = cx.background_executor().spawn(async move {
            paths
                .into_iter()
                .map(|path| {
                    let document = PreparedDocument::load(&path)?;
                    let lines = match &document.content {
                        DocumentContent::Text(text) | DocumentContent::Markdown { text, .. } => {
                            text.lines().map(str::to_owned).collect()
                        }
                        _ => Vec::new(),
                    };
                    let image = match &document.content {
                        DocumentContent::Image { pixels, .. } => {
                            let mut bgra = pixels.as_ref().clone();
                            for pixel in bgra.pixels_mut() {
                                pixel.0.swap(0, 2);
                            }
                            Some(Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])))
                        }
                        _ => None,
                    };
                    Ok::<_, String>((document, lines, image))
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let results = task.await;
            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                let mut errors = Vec::new();
                for result in results {
                    match result {
                        Ok((document, lines, image)) => {
                        let content = document.content.clone();
                        let editable_pdf = document.kind == crate::documents::FileKind::Pdf;
                        let kind = document.kind;
                        let path = document.path.clone();
                        match this.documents.insert(document) {
                            Ok(id) => {
                                let existing_pdf = this.pdf_views.contains_key(&id);
                                this.preferences.recents.retain(|p|p!=&path);
                                this.preferences.recents.insert(0,path.clone());this.preferences.recents.truncate(100);
                                match content {
                                    DocumentContent::Epub(opened) => {
                                        if !this.epub_views.contains_key(&id) {
                                            let view = cx.new(|cx| crate::epub_view::EpubView::new(path.clone(), opened, this.preferences.dark, cx));
                                            this.subscriptions.push(cx.subscribe(&view, |_, _, _: &crate::epub_view::Changed, cx| cx.notify()));
                                            this.epub_views.insert(id, view);
                                        }
                                        this.pending_pdf_focus = Some(id);
                                    }
                                    DocumentContent::Markdown {text, pdf} => {
                                        this.source_views.entry(id).or_insert_with(|| cx.new(|cx| crate::source_view::SourceView::new(text, kind, b',', "md", this.preferences.dark, cx)));
                                        this.pdf_views.entry(id).or_insert_with(|| cx.new(|cx| { let mut view=crate::pdf_view::PdfView::new(pdf,this.preferences.dark,cx);view.set_editable(false,cx);view }));
                                    }
                                    DocumentContent::Text(text) => {
                                        let delimiter = if path.extension().is_some_and(|s| s == "tsv") { b'\t' } else { b',' };
                                        this.source_views.entry(id).or_insert_with(|| cx.new(|cx| crate::source_view::SourceView::new(text, kind, delimiter, path.extension().and_then(|s|s.to_str()).unwrap_or(""), this.preferences.dark, cx)));
                                    }
                                    DocumentContent::LockedPdf => {
                                        if !this.password_views.contains_key(&id) {
                                            let view = cx.new(|cx| crate::pdf_password::PasswordView::new(path.clone(), this.preferences.dark, cx));
                                            this.subscriptions.push(cx.subscribe(&view, move |this, _, unlocked: &crate::pdf_password::Unlocked, cx| {
                                                let saved_position = this.documents.tabs().iter().find(|tab| tab.id == id)
                                                    .and_then(|tab| this.preferences.reading_positions.get(&tab.path)).cloned();
                                                let view = cx.new(|cx| {
                                                    let mut view = crate::pdf_view::PdfView::new(unlocked.session.clone(), this.preferences.dark, cx);
                                                    if let Some(position) = saved_position { view.restore_position(position, cx); }
                                                    view.set_tools_mode(this.tools_mode,cx);
                                                    if this.tools_mode {if let Some(group)=&this.pending_tool_group {view.select_tool_group(group,cx);}}
                                                    view
                                                });
                                                this.subscriptions.push(cx.subscribe(&view, move |this, view, _: &crate::pdf_view::Changed, cx| {
                                                    this.documents.mark_dirty(id, view.read(cx).dirty() || view.read(cx).busy()); cx.notify();
                                                }));
                                                this.subscribe_pdf_creation(&view,cx);
                                                this.pdf_views.insert(id, view);
                                                this.password_views.remove(&id);
                                                cx.notify();
                                            }));
                                            this.password_views.insert(id, view);
                                        }
                                    }
                                    DocumentContent::Pdf(session) => {
                                        if !this.pdf_views.contains_key(&id) {
                                            let view = cx.new(|cx| {
                                                let mut view = crate::pdf_view::PdfView::new(session, this.preferences.dark, cx);
                                                view.set_editable(editable_pdf, cx);
                                                view.set_tools_mode(this.tools_mode,cx);
                                                if editable_pdf && this.tools_mode {if let Some(group)=&this.pending_tool_group {view.select_tool_group(group,cx);}}
                                                view
                                            });
                                            this.subscriptions.push(cx.subscribe(&view, move |this, view, _: &crate::pdf_view::Changed, cx| {
                                                this.documents.mark_dirty(id, view.read(cx).dirty() || view.read(cx).busy());
                                                cx.notify();
                                            }));
                                            this.subscribe_pdf_creation(&view,cx);
                                            this.pdf_views.insert(id, view);
                                        }
                                    }
                                    DocumentContent::Archive(archive) => { this.archive_views.entry(id).or_insert_with(|| cx.new(|_| crate::utilities::ArchiveView::new(archive, this.preferences.dark))); }
                                    DocumentContent::Media => {
                                        if !this.media_views.contains_key(&id) {
                                            match crate::media::MediaSession::open(&path) {
                                                Ok(session) => { this.media_views.insert(id, cx.new(|cx| crate::media::MediaView::from_session(session, this.preferences.dark, cx))); }
                                                Err(error) => errors.push(error),
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                                if !existing_pdf {
                                    if let (Some(view), Some(position)) = (this.pdf_views.get(&id), this.preferences.reading_positions.get(&path).cloned()) {
                                        view.update(cx, |view,cx| view.restore_position(position,cx));
                                    }
                                }
                                if let Some(image) = image {
                                    if let Some(tab) = this.documents.active() {
                                        if let DocumentContent::Image { original_size, bytes, .. } = &tab.content {
                                            let view = cx.new(|cx| crate::image_view::ImageView::new(image.clone(), *original_size, *bytes, this.preferences.dark, cx));
                                            this.subscriptions.push(cx.subscribe(&view, |_, _, _: &crate::image_view::Changed, cx| cx.notify()));
                                            this.image_views.entry(id).or_insert(view);
                                        }
                                    }
                                    this.images.entry(id).or_insert(image);
                                }
                                this.scrolls
                                    .entry(id)
                                    .or_insert_with(UniformListScrollHandle::new);
                                this.lines.entry(id).or_insert_with(|| {
                                    Arc::new(lines.into_iter().map(SharedString::from).collect())
                                });
                                this.home = false;
                                this.utility = None;
                                this.active_editor = None;
                                this.images_active = false;
                                this.settings = false;
                            }
                            Err(error) => errors.push(error),
                        }},
                        Err(error) => errors.push(error),
                    }
                }
                this.save_preferences();
                this.notice = (!errors.is_empty()).then(|| errors.join("\n"));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn close_tab_id(&mut self, id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_reading_positions(cx);
        if let Some(view) = self.epub_views.get(&id) {
            view.update(cx, |view, cx| view.set_fullscreen(false, window, cx));
        }
        if self
            .pdf_views
            .get(&id)
            .is_some_and(|view| view.read(cx).busy())
        {
            self.notice = Some("Finish the current PDF operation before closing.".into());
            cx.notify();
            return;
        }
        if self
            .pdf_views
            .get(&id)
            .is_some_and(|view| view.read(cx).dirty())
            || self.documents.dirty_tabs().contains(&id)
        {
            let prompt = window.prompt(
                gpui::PromptLevel::Warning,
                "Close without saving?",
                Some("Unsaved changes in this document will be discarded."),
                &["Keep editing", "Discard changes"],
                cx,
            );
            cx.spawn(async move |this, cx| {
                if prompt.await == Ok(1) {
                    let _ = this.update(cx, |this, cx| {
                        if this.pdf_views.get(&id).is_some_and(|v| v.read(cx).busy()) {
                            return;
                        }
                        this.documents.discard_and_close(id);
                        this.remove_tab_views(id);
                        cx.notify();
                    });
                }
            })
            .detach();
        } else if self.documents.close(id) == CloseResult::Closed {
            self.remove_tab_views(id);
        }
        cx.notify();
    }

    fn remove_tab_views(&mut self, id: TabId) {
        self.lines.remove(&id);
        self.source_views.remove(&id);
        self.images.remove(&id);
        self.image_views.remove(&id);
        self.epub_views.remove(&id);
        self.scrolls.remove(&id);
        self.pdf_views.remove(&id);
        self.password_views.remove(&id);
        self.media_views.remove(&id);
        self.archive_views.remove(&id);
    }

    fn close_tab(&mut self, _: &CloseTab, window: &mut Window, cx: &mut Context<Self>) {
        if std::env::var_os("POLYMATH_GPUI_KEY_DIAGNOSTICS").is_some() {
            eprintln!("close-shortcut entered CloseTab");
        }
        if self.settings {
            self.settings = false;
            cx.notify();
        } else if self.utility.is_some() {
            self.go_home(&GoHome, window, cx);
        } else if self.images_active {
            // Images is one retained library, like the original workspace. Leaving
            // it must preserve every photo's adjustments and the shared undo history.
            self.go_home(&GoHome, window, cx);
        } else if let Some(index) = self.active_editor {
            if self.editors[index].1.read(cx).has_running_write() {
                self.notice = Some("Finish the current save or export before closing.".into());
                cx.notify();
                return;
            }
            if self.editors[index].1.read(cx).dirty() {
                let entity = self.editors[index].1.entity_id();
                let prompt = window.prompt(
                    gpui::PromptLevel::Warning,
                    "Close without saving?",
                    Some("Unsaved changes in this document will be discarded."),
                    &["Keep editing", "Discard changes"],
                    cx,
                );
                cx.spawn(async move |this, cx| {
                    if prompt.await == Ok(1) {
                        let _ = this.update(cx, |this, cx| {
                            if this.editors.iter().any(|(_, view)| {
                                view.entity_id() == entity && view.read(cx).has_running_write()
                            }) {
                                return;
                            }
                            this.editors.retain(|(_, view)| view.entity_id() != entity);
                            this.active_editor = (!this.editors.is_empty()).then_some(0);
                            cx.notify();
                        });
                    }
                })
                .detach();
            } else {
                self.editors.remove(index);
                self.active_editor = (!self.editors.is_empty())
                    .then_some(index.min(self.editors.len().saturating_sub(1)));
            }
            cx.notify();
        } else if let Some(tab) = self.documents.active() {
            self.close_tab_id(tab.id, window, cx);
        } else {
            window.remove_window();
        }
    }

    fn jobs_running(&self, cx: &gpui::App) -> bool {
        self.editors
            .iter()
            .any(|(_, view)| view.read(cx).has_running_write())
            || self.pdf_views.values().any(|view| view.read(cx).busy())
            || self
                .image_workspace
                .as_ref()
                .is_some_and(|view| view.read(cx).has_running_write())
            || self
                .compress
                .as_ref()
                .is_some_and(|v| v.read(cx).has_running())
            || self
                .video
                .as_ref()
                .is_some_and(|v| v.read(cx).has_export_running())
    }

    fn begin_quit(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.image_workspace {
            view.update(cx, |view, cx| view.cancel_writes(cx));
        }
        if let Some(view) = &self.clipboard {
            view.update(cx, |view, cx| view.shutdown(cx));
        }
        for view in self.media_views.values() {
            view.update(cx, |v, cx| v.pause(cx));
        }
        if let Some(view) = &self.services {
            view.update(cx, |v, cx| v.shutdown(cx));
        }
        if let Some(view) = &self.compress {
            view.update(cx, |v, cx| v.stop(cx));
        }
        if let Some(view) = &self.video {
            view.update(cx, |v, cx| v.stop(cx));
        }
        self.quit_pending = true;
        if self.jobs_running(cx) {
            self.notice = Some("Waiting for pending work before quitting…".into());
            cx.notify();
        } else {
            cx.quit();
        }
    }

    fn quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_reading_positions(cx);
        if !self.has_dirty(cx) {
            self.begin_quit(cx);
        } else {
            let prompt=window.prompt(gpui::PromptLevel::Warning,"Unsaved work is still open",Some("Save changed documents before quitting. Pending saves finish before the app closes."), &["Keep editing","Discard and quit"],cx);
            cx.spawn(async move |this, cx| {
                if prompt.await == Ok(1) {
                    let _ = this.update(cx, |this, cx| this.begin_quit(cx));
                }
            })
            .detach();
        }
    }

    fn copy_document(&mut self, _: &CopyDocument, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.documents.active() {
            if let DocumentContent::Text(text) | DocumentContent::Markdown { text, .. } =
                &tab.content
            {
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                self.notice = Some("Document text copied.".into());
                cx.notify();
            }
        }
    }

    fn go_home(&mut self, _: &GoHome, _: &mut Window, cx: &mut Context<Self>) {
        self.remember_reading_positions(cx);
        self.home = true;
        self.utility = None;
        self.settings = false;
        cx.notify();
    }

    fn show_settings(&mut self, _: &ShowSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.settings = !self.settings;
        cx.notify();
    }

    fn toggle_outline(&mut self, _: &ToggleOutline, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self
            .documents
            .active()
            .and_then(|tab| self.source_views.get(&tab.id))
        {
            view.update(cx, |view, cx| view.toggle_outline(cx));
        } else {
            self.outline = !self.outline;
        }
        cx.notify();
    }

    fn render_reader(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let p = self.palette();
        let Some(active) = self.documents.active() else {
            return if self.tools_mode {
                self.render_tools_landing(window, cx)
            } else {
                self.render_reader_home(window, cx)
            };
        };
        if self.tools_mode && active.kind != FileKind::Pdf {
            return self.render_tools_landing(window, cx);
        }
        if window.is_fullscreen() {
            if let Some(view) = self.media_views.get(&active.id) {
                return div().size_full().child(view.clone()).into_any_element();
            }
        }
        let mut tabs = ui::row().gap(scaled(4.0));
        for tab in self.documents.tabs() {
            let id = tab.id;
            tabs = tabs
                .child(
                    ui::button(
                        ("tab", id.0),
                        tab.title.clone(),
                        p,
                        if id == active.id {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .max_w(scaled(200.0))
                    .overflow_hidden()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.documents.select(id);
                        cx.notify();
                    })),
                )
                .child(
                    ui::button(("close-tab", id.0), "×", p, ButtonVariant::Ghost).on_click(
                        cx.listener(move |this, _, window, cx| this.close_tab_id(id, window, cx)),
                    ),
                );
        }
        let tab_strip = div()
            .id("tab-strip")
            .w_full()
            .flex_shrink_0()
            .overflow_x_scroll()
            .px(scaled(12.0))
            .py(scaled(6.0))
            .border_b_1()
            .border_color(p.line)
            .child(tabs);
        let mut reader = ui::workspace(p).child(tab_strip);
        let editor_kind = match active.kind {
            crate::documents::FileKind::Writer
            | crate::documents::FileKind::Markdown
            | crate::documents::FileKind::Text => Some(crate::editors::view::EditorKind::Writer),
            crate::documents::FileKind::Sheets | crate::documents::FileKind::Table => {
                Some(crate::editors::view::EditorKind::Sheets)
            }
            crate::documents::FileKind::Slides => Some(crate::editors::view::EditorKind::Slides),
            _ => None,
        };
        if let Some(kind) = editor_kind {
            let path = active.path.clone();
            reader = reader.child(
                ui::toolbar(p)
                    .child(ui::caption(active.kind.label(), p))
                    .child(
                        ui::button("edit-original", "Edit", p, ButtonVariant::Secondary).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.open_editor(kind, Some(path.clone()), cx)
                            }),
                        ),
                    ),
            );
        }
        match &active.content {
            DocumentContent::Markdown { .. } => {
                let id = active.id;
                reader = reader.child(
                    ui::toolbar(p).child(ui::badge("Markdown", p)).child(
                        ui::button(
                            "markdown-mode",
                            if self.source_mode.contains(&id) {
                                "Preview"
                            } else {
                                "Source and Find"
                            },
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.source_mode.remove(&id) {
                                this.source_mode.insert(id);
                            }
                            cx.notify();
                        })),
                    ),
                );
                if self.source_mode.contains(&id) {
                    if let Some(view) = self.source_views.get(&id) {
                        reader =
                            reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                    }
                } else if let Some(view) = self.pdf_views.get(&id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Epub(_) => {
                if let Some(view) = self.epub_views.get(&active.id) {
                    if view.read(cx).fullscreen() {
                        return div().size_full().child(view.clone()).into_any_element();
                    }
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::LockedPdf => {
                if let Some(view) = self.pdf_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                } else if let Some(view) = self.password_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Pdf(_) => {
                if let Some(view) = self.pdf_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Archive(_) => {
                if let Some(view) = self.archive_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Media => {
                if active.kind == crate::documents::FileKind::Video {
                    let path = active.path.clone();
                    reader = reader.child(
                        ui::toolbar(p).child(ui::badge("Reader", p)).child(
                            ui::button("edit-video", "Edit video", p, ButtonVariant::Secondary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_video(Some(path.clone()), cx)
                                })),
                        ),
                    );
                }
                if let Some(view) = self.media_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Text(_) => {
                if let Some(view) = self.source_views.get(&active.id) {
                    reader = reader.child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
            DocumentContent::Image { .. } => {
                if let Some(view) = self.image_views.get(&active.id) {
                    if view.read(cx).fullscreen() {
                        return div().size_full().child(view.clone()).into_any_element();
                    }
                    let path = active.path.clone();
                    reader = reader
                        .child(
                            ui::toolbar(p).child(ui::badge("Read only", p)).child(
                                ui::button(
                                    "edit-image",
                                    "Edit in Images",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| this.open_image_editor(path.clone(), cx),
                                )),
                            ),
                        )
                        .child(div().flex_1().min_h_0().min_w_0().child(view.clone()));
                }
            }
        }
        reader.into_any_element()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(id) = self.pending_pdf_focus.take() {
            let owner = cx.weak_entity();
            window.on_next_frame(move |window, cx| {
                let _ = owner.update(cx, |this, cx| {
                    if !this.home
                        && this.utility.is_none()
                        && this.active_editor.is_none()
                        && this.documents.active().is_some_and(|tab| tab.id == id)
                    {
                        if let Some(view) = this.pdf_views.get(&id) {
                            view.update(cx, |view, cx| view.focus(window, cx));
                        }
                        if let Some(view) = this.epub_views.get(&id) {
                            view.read(cx).focus(window);
                        }
                    }
                });
            });
        }

        if !self.settings || self.settings_page != 3 {
            if let Some(view) = &self.clipboard_shortcuts {
                if view.read(cx).is_recording() {
                    view.update(cx, |view, cx| view.cancel_recording(cx));
                }
            }
        }
        for (index, (_, editor)) in self.editors.iter().enumerate() {
            if self.home
                || self.utility.is_some()
                || self.images_active
                || self.active_editor != Some(index)
            {
                editor.update(cx, |editor, cx| editor.end_slides_show(window, cx));
            }
        }
        let p = self.palette();
        let presenting_slides = !self.home
            && self.utility.is_none()
            && !self.images_active
            && self
                .active_editor
                .is_some_and(|index| self.editors[index].1.read(cx).presenting_slides(cx));
        if let (Some(services), Some(clipboard)) = (&self.services, &self.clipboard) {
            let state = services
                .read(cx)
                .voice
                .narration
                .hud_state("Read aloud", self.preferences.reduce_motion);
            clipboard.update(cx, |v, _| v.update_reading(state));
        }
        for view in self.pdf_views.values() {
            view.update(cx, |v, cx| v.set_tools_mode(self.tools_mode, cx));
        }
        let video_visible = !self.home && !self.settings && self.utility == Some(Utility::Video);
        if let Some(view) = &self.video {
            view.update(cx, |v, cx| v.set_active(video_visible, cx));
        }
        let visible = if self.home
            || self.settings
            || self.utility.is_some()
            || self.active_editor.is_some()
            || self.images_active
        {
            None
        } else {
            self.documents.active().map(|tab| tab.id)
        };
        for (id, view) in &self.epub_views {
            view.update(cx, |view, cx| {
                view.set_dark(self.preferences.dark, cx);
                if Some(*id) != visible && !self.settings {
                    view.set_fullscreen(false, window, cx);
                }
            });
        }
        for (id, view) in &self.media_views {
            view.update(cx, |view, cx| {
                view.set_active(Some(*id) == visible, cx);
                view.set_dark(self.preferences.dark, cx);
            });
        }
        let body = if self.home {
            self.render_home(window, cx)
        } else if self.utility == Some(Utility::PdfCombine) {
            self.render_tools_landing(window, cx)
        } else if self.utility == Some(Utility::Services) {
            div()
                .size_full()
                .children(self.services.clone())
                .into_any_element()
        } else if self.utility == Some(Utility::Clipboard) {
            div()
                .size_full()
                .children(self.clipboard.clone())
                .into_any_element()
        } else if self.utility == Some(Utility::Whiteboard) {
            div()
                .size_full()
                .children(self.whiteboard.clone())
                .into_any_element()
        } else if self.utility == Some(Utility::Video) {
            div()
                .size_full()
                .children(self.video.clone())
                .into_any_element()
        } else if self.utility == Some(Utility::Compress) {
            div()
                .size_full()
                .children(self.compress.clone())
                .into_any_element()
        } else if self.images_active {
            div()
                .size_full()
                .children(self.image_workspace.clone())
                .into_any_element()
        } else if let Some(index) = self.active_editor {
            let mut tabs = ui::row().flex_wrap().p(scaled(8.0));
            for (i, (_, view)) in self.editors.iter().enumerate() {
                let title = view.read(cx).document_title();
                tabs = tabs.child(
                    ui::button(
                        ("editor-tab", i),
                        format!("{}{}", title, if view.read(cx).dirty() { " •" } else { "" }),
                        p,
                        if i == index {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_editor = Some(i);
                        cx.notify();
                    })),
                );
            }
            div()
                .size_full()
                .flex()
                .flex_col()
                .when(!presenting_slides, |view| view.child(tabs))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(self.editors[index].1.clone()),
                )
                .into_any_element()
        } else {
            self.render_reader(window, cx)
        };
        let (label, icon_name, tone) = self.workspace_identity(cx);
        let accent = Palette::new(self.preferences.dark, tone).accent;
        let compact_header = f32::from(window.viewport_size().width) < 800.0;
        let mut leading = ui::row().gap(scaled(if compact_header { 4.0 } else { 8.0 }));
        if let Some(brand) = &self.brand {
            leading = leading.child(gpui::img(brand.clone()).size(scaled(28.0)));
        }
        leading = leading.when(!compact_header, |v| {
            v.child(
                div()
                    .text_size(scaled(17.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Polymath"),
            )
            .child(div().w(px(1.0)).h(scaled(36.0)).mx(scaled(9.0)).bg(p.line))
        });
        if !self.home {
            leading = leading.child(
                ui::button("home", "", p, ButtonVariant::Ghost)
                    .gap(scaled(6.0))
                    .child(ui::icon("home", p.ink, 16.0))
                    .when(!compact_header, |v| v.child("Home"))
                    .tooltip(move |_, cx| ui::tooltip("Home · ⌘1", p, cx))
                    .on_click(cx.listener(|this, _, window, cx| this.go_home(&GoHome, window, cx))),
            );
        }
        leading = leading.child(
            ui::row()
                .gap(scaled(6.0))
                .h(scaled(34.0))
                .px(scaled(10.0))
                .rounded(scaled(8.0))
                .border_1()
                .border_color(accent.opacity(0.48))
                .bg(accent.opacity(if p.dark { 0.15 } else { 0.10 }))
                .child(ui::icon(icon_name, accent, 16.0))
                .child(
                    div()
                        .text_size(scaled(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .child(label),
                ),
        );
        if label == "Reader" {
            if let Some(tab) = self.documents.active().filter(|tab| !tab.generated) {
                let path = tab.path.clone();
                let favorite = self.preferences.favorites.contains(&path);
                leading = leading.child(
                    ui::button("reader-favorite", "", p, ButtonVariant::Ghost)
                        .w(scaled(34.0))
                        .px_0()
                        .child(ui::icon(
                            "star",
                            if favorite { accent } else { p.muted },
                            18.0,
                        ))
                        .tooltip(move |_, cx| {
                            ui::tooltip(
                                if favorite {
                                    "Remove from Favorites"
                                } else {
                                    "Add to Favorites"
                                },
                                p,
                                cx,
                            )
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.preferences.favorites.contains(&path) {
                                this.preferences.favorites.retain(|p| p != &path);
                            } else {
                                this.preferences.favorites.push(path.clone());
                            }
                            this.save_preferences();
                            cx.notify();
                        })),
                );
            }
        }
        let icon_button = |id: &'static str, name: &'static str| {
            ui::button(id, "", p, ButtonVariant::Ghost)
                .w(scaled(34.0))
                .px_0()
                .child(ui::icon(name, p.ink, 18.0))
                .tooltip(move |_, cx| {
                    ui::tooltip(
                        match id {
                            "ask-ai" => "Ask AI",
                            "dictation" => "Dictation",
                            "clipboard" => "Clipboard History",
                            "settings" => "Settings · ⌘,",
                            _ => id,
                        },
                        p,
                        cx,
                    )
                })
        };
        let mut trailing =
            ui::row()
                .flex_shrink_0()
                .gap(scaled(if compact_header { 4.0 } else { 8.0 }));
        if !self.home {
            trailing = trailing.child(
                ui::button("open", "Open", p, ButtonVariant::Secondary)
                    .h(scaled(32.0))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_file(&OpenFile, window, cx)),
                    ),
            );
        }
        if matches!(label, "Reader" | "PDF Tools" | "Writer") {
            trailing = trailing.child(
                icon_button("ask-ai", "sparkles")
                    .on_click(cx.listener(|this, _, _, cx| this.show_services(cx))),
            );
        }
        if matches!(label, "Writer" | "Sheets" | "Slides" | "PDF Tools") {
            trailing = trailing.child(
                icon_button("dictation", "mic")
                    .on_click(cx.listener(|this, _, _, cx| this.show_services(cx))),
            );
        }
        trailing = trailing
            .child(
                icon_button("clipboard", "copy")
                    .on_click(cx.listener(|this, _, _, cx| this.show_clipboard(cx))),
            )
            .child(icon_button("settings", "settings").on_click(
                cx.listener(|this, _, window, cx| this.show_settings(&ShowSettings, window, cx)),
            ));
        let header = ui::row()
            .w_full()
            .h(scaled(48.0))
            .flex_shrink_0()
            .px(scaled(12.0))
            .py(scaled(5.0))
            .justify_between()
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(leading)
            .child(trailing);
        for (index, (_, editor)) in self.editors.iter().enumerate() {
            let visible = !self.home
                && !self.settings
                && self.utility.is_none()
                && !self.images_active
                && self.active_editor == Some(index);
            editor.update(cx, |editor, cx| editor.set_visible(visible, cx));
        }
        let media_active = !self.home
            && !self.settings
            && self.utility.is_none()
            && self.active_editor.is_none()
            && !self.images_active
            && self
                .documents
                .active()
                .is_some_and(|tab| self.media_views.contains_key(&tab.id));
        let mut root = ui::workspace(p)
            .id("polymath-shell")
            .key_context("PolymathShell")
            .tab_group()
            .when(media_active, |v| v.key_context("PolymathShell ReaderMedia"))
            .when(
                !self.home && !self.settings && self.utility == Some(Utility::Video),
                |v| v.key_context("PolymathShell VideoTimeline"),
            )
            .track_focus(&self.focus)
            .font_family("Inter")
            .on_action(cx.listener(Self::open_file))
            .on_action(cx.listener(Self::go_home))
            .on_action(cx.listener(Self::show_settings))
            .on_action(cx.listener(Self::close_tab))
            .on_action(cx.listener(Self::quit))
            .on_action(cx.listener(Self::copy_document))
            .on_action(cx.listener(Self::toggle_outline))
            .on_action(cx.listener(|this, _: &ToggleMedia, _, cx| {
                if this.utility == Some(Utility::Video) {
                    if let Some(view) = &this.video {
                        view.update(cx, |v, cx| v.toggle(cx));
                    }
                    return;
                }
                if this.home
                    || this.utility.is_some()
                    || this.active_editor.is_some()
                    || this.images_active
                {
                    return;
                }
                if let Some(view) = this
                    .documents
                    .active()
                    .and_then(|tab| this.media_views.get(&tab.id))
                {
                    view.update(cx, |v, cx| v.toggle(cx));
                }
            }))
            .on_action(cx.listener(|this, _: &SeekBack, _, cx| {
                if this.utility == Some(Utility::Video) {
                    if let Some(view) = &this.video {
                        view.update(cx, |v, cx| v.seek_by(-10.0, cx));
                    }
                    return;
                }
                if this.home
                    || this.utility.is_some()
                    || this.active_editor.is_some()
                    || this.images_active
                {
                    return;
                }
                if let Some(view) = this
                    .documents
                    .active()
                    .and_then(|tab| this.media_views.get(&tab.id))
                {
                    view.update(cx, |v, cx| v.seek_by(-5.0, cx));
                }
            }))
            .on_action(cx.listener(|this, _: &SeekForward, _, cx| {
                if this.utility == Some(Utility::Video) {
                    if let Some(view) = &this.video {
                        view.update(cx, |v, cx| v.seek_by(10.0, cx));
                    }
                    return;
                }
                if this.home
                    || this.utility.is_some()
                    || this.active_editor.is_some()
                    || this.images_active
                {
                    return;
                }
                if let Some(view) = this
                    .documents
                    .active()
                    .and_then(|tab| this.media_views.get(&tab.id))
                {
                    view.update(cx, |v, cx| v.seek_by(5.0, cx));
                }
            }))
            .on_action(cx.listener(|this, _: &Escape, window, cx| {
                if this.settings {
                    this.settings = false;
                    cx.notify();
                } else if window.is_fullscreen() {
                    window.toggle_fullscreen();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|_, _: &FocusNext, window, _| window.focus_next()))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, _| window.focus_prev()))
            .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
                this.open_paths(files.paths().to_vec(), cx)
            }))
            .when(
                !(!self.home
                    && !self.settings
                    && self.active_editor.is_none()
                    && !self.images_active
                    && self
                        .documents
                        .active()
                        .and_then(|tab| self.image_views.get(&tab.id))
                        .is_some_and(|view| view.read(cx).fullscreen())
                    || (!self.home
                        && !self.settings
                        && self.utility.is_none()
                        && self.active_editor.is_none()
                        && !self.images_active
                        && self
                            .documents
                            .active()
                            .and_then(|tab| self.epub_views.get(&tab.id))
                            .is_some_and(|view| view.read(cx).fullscreen()))),
                |root| {
                    root.when(
                        !presenting_slides && !(media_active && window.is_fullscreen()),
                        |root| root.child(header),
                    )
                },
            );
        if self.loading {
            root = root.child(
                div()
                    .px(scaled(20.0))
                    .py(scaled(8.0))
                    .child("Opening files…"),
            );
        }
        if let Some(notice) = &self.notice {
            root = root.child(
                ui::toolbar(p)
                    .child(div().flex_1().child(notice.clone()))
                    .child(
                        ui::button("dismiss-notice", "Dismiss", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.notice = None;
                                cx.notify();
                            }),
                        ),
                    ),
            );
        }
        let mut root = root.child(div().flex_1().min_h_0().min_w_0().child(body));
        if self.settings {
            root = root.child(self.render_settings(window, cx));
        }
        root
    }
}
