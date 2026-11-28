//! Touch shell shared by Android and the explicit desktop mobile preview.
//! Sessions stay in `Polymath`; navigation never replaces an editor or its undo history.
use crate::{Polymath, Workspace, ui_kit};
use egui::{Button, Frame, Margin, RichText, ScrollArea, Vec2};
use std::path::Path;

const MOBILE_KEY: &str = "polymath.mobile";

#[derive(Default)]
pub(crate) struct MobileState {
    pub enabled: bool,
    sheet: Option<Sheet>,
    search: String,
    #[cfg(target_os = "android")]
    last_save: Option<std::time::Instant>,
    #[cfg(target_os = "android")]
    folder: Option<std::path::PathBuf>,
    #[cfg(target_os = "android")]
    export_job: Option<std::sync::mpsc::Receiver<Result<serde_json::Value, String>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    Workspaces,
    Files,
    Settings,
}

pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new(MOBILE_KEY))
            .unwrap_or(false)
    })
}

impl Polymath {
    pub(crate) fn enable_mobile(&mut self, ctx: &egui::Context) {
        self.mobile.enabled = true;
        ctx.data_mut(|data| data.insert_temp(egui::Id::new(MOBILE_KEY), true));
        ctx.set_zoom_factor(1.0);
        let _ = self.writer.run("view.webLayout", serde_json::json!({}));
    }

    pub(crate) fn mobile_chrome(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) -> bool {
        let ctx = ui.ctx().clone();
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-tools-open"), false));
        ctx.set_zoom_factor(1.0);
        ui.spacing_mut().interact_size = Vec2::new(48.0, 48.0);
        ui.spacing_mut().button_padding = Vec2::new(12.0, 10.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        let colors = ui_kit::chrome(self.dark);
        let accent = self.active.accent(self.dark);
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if self.mobile.sheet.take().is_none() && self.active != Workspace::Home {
                self.next = Some(Workspace::Home);
            }
        }
        egui::Panel::top("mobile_header")
            .frame(
                Frame::NONE
                    .fill(colors.surface)
                    .inner_margin(Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.active == Workspace::Home {
                        ui.add(
                            egui::Image::new(egui::include_image!("../assets/icons/polymath.svg"))
                                .fit_to_exact_size(Vec2::splat(28.0)),
                        );
                        ui.label(RichText::new("Polymath").size(22.0).strong());
                    } else {
                        if ui
                            .add_sized([48.0, 48.0], Button::new("Home").frame(false))
                            .clicked()
                        {
                            self.next = Some(Workspace::Home);
                        }
                        ui.label(
                            RichText::new(self.active.label())
                                .size(18.0)
                                .strong()
                                .color(accent),
                        );
                        if self.dirty(self.active) {
                            ui.label(RichText::new("•").color(accent));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("More", |ui| {
                            if ui
                                .add_sized([140.0, 48.0], Button::new("Open a file"))
                                .clicked()
                            {
                                self.pick(false, frame, &ctx);
                                ui.close();
                            }
                            if self.active == Workspace::Reader {
                                if let Some(path) = self.editable_reader_path() {
                                    let edit_label = match Workspace::for_path(Path::new(&path)) {
                                        Ok(Workspace::Images) => "Edit image",
                                        Ok(Workspace::Sheets) => "Edit spreadsheet",
                                        Ok(Workspace::Slides) => "Edit presentation",
                                        _ => "Edit document",
                                    };
                                    if ui
                                        .add_sized([140.0, 48.0], Button::new(edit_label))
                                        .clicked()
                                    {
                                        if let Err(error) = self.open_for_edit(&path, &ctx) {
                                            self.notice = Some(error);
                                        }
                                        ui.close();
                                    }
                                }
                            }
                            #[cfg(target_os = "android")]
                            if matches!(
                                self.active,
                                Workspace::Reader
                                    | Workspace::Writer
                                    | Workspace::Sheets
                                    | Workspace::Slides
                            ) && ui
                                .add_enabled(
                                    self.mobile.export_job.is_none(),
                                    Button::new("Export a copy").min_size(Vec2::new(140.0, 48.0)),
                                )
                                .clicked()
                            {
                                self.android_export(&ctx);
                                ui.close();
                            }
                        });
                    });
                });
            });
        egui::Panel::bottom("mobile_navigation")
            .frame(
                Frame::NONE
                    .fill(colors.surface)
                    .inner_margin(Margin::symmetric(8, 4)),
            )
            .show(ui, |ui| {
                let width = ((ui.available_width() - 24.0) / 4.0).max(48.0);
                ui.horizontal(|ui| {
                    for (label, sheet) in [
                        ("Home", None),
                        ("Files", Some(Sheet::Files)),
                        ("Workspaces", Some(Sheet::Workspaces)),
                        ("Settings", Some(Sheet::Settings)),
                    ] {
                        let selected = self.mobile.sheet == sheet
                            && (sheet.is_some() || self.active == Workspace::Home);
                        if ui
                            .add_sized(
                                [width, 52.0],
                                Button::new(RichText::new(label).size(12.0)).selected(selected),
                            )
                            .clicked()
                        {
                            self.mobile.search.clear();
                            if sheet.is_none() {
                                self.next = Some(Workspace::Home);
                            }
                            self.mobile.sheet = if self.mobile.sheet == sheet {
                                None
                            } else {
                                sheet
                            };
                        }
                    }
                });
            });
        let sheet_visible = self.mobile.sheet.is_some();
        if let Some(sheet) = self.mobile.sheet {
            let height = ui.available_height().min(560.0).max(0.0);
            egui::Panel::bottom("mobile_sheet").exact_size(height)
                .frame(Frame::NONE.fill(colors.surface).inner_margin(16))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(match sheet { Sheet::Workspaces => "Your workspaces", Sheet::Files => "Your files", Sheet::Settings => "Settings" });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([56.0, 48.0], Button::new("Done").frame(false)).clicked() {
                                self.mobile.sheet = None;
                            }
                        });
                    });
                    ScrollArea::vertical().id_salt("mobile_sheet_scroll").auto_shrink([false, false]).show(ui, |ui| {
                        match sheet {
                            Sheet::Workspaces => self.mobile_workspaces(ui),
                            Sheet::Files => {
                                #[cfg(target_os = "android")]
                                self.android_files_ui(ui);
                                #[cfg(not(target_os = "android"))]
                                self.mobile_recents(ui);
                            },
                            Sheet::Settings => {
                                ui.label(RichText::new("Appearance").strong());
                                ui.horizontal(|ui| {
                                    for (label, dark) in [("Light", false), ("Dark", true)] {
                                        if ui.add_sized([100.0, 48.0], Button::new(label).selected(self.dark == dark)).clicked() {
                                            self.set_dark(dark, &ctx);
                                        }
                                    }
                                });
                                ui.add_space(16.0);
                                if ui.checkbox(&mut self.home_state.reduce_motion, "Reduce motion").changed() {
                                    self.save_preferences();
                                }
                                ui.separator();
                                ui.label("Your files stay on this device. Opening a workspace keeps your other documents and undo history.");
                                ui.add_space(12.0);
                                ui.label(format!("Polymath {}", env!("CARGO_PKG_VERSION")));
                            }
                        }
                    });
                });
        }
        sheet_visible
    }

    pub(crate) fn mobile_home(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(ui_kit::chrome(self.dark).canvas)
                    .inner_margin(20),
            )
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt("mobile_home_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(12.0);
                        ui.label(RichText::new("Your workspace").size(28.0).strong());
                        ui.add_space(10.0);
                        ui.label("Documents, books and creative tools. Saved on your device.");
                        ui.add_space(20.0);
                        let width = ui.available_width();
                        if ui
                            .add_sized([width, 52.0], Button::new("Open a file"))
                            .clicked()
                        {
                            self.pick(false, frame, &ui.ctx().clone());
                        }
                        ui.add_space(24.0);
                        ui.heading("Workspaces");
                        ui.add_space(8.0);
                        self.mobile_workspaces(ui);
                        ui.add_space(24.0);
                        ui.heading("Continue working");
                        ui.add_space(8.0);
                        self.mobile_recents(ui);
                    });
            });
    }

    fn mobile_workspaces(&mut self, ui: &mut egui::Ui) {
        for (workspace, detail) in [
            (Workspace::Reader, "PDFs, books, audio and video"),
            (Workspace::Writer, "Documents and notes"),
            (Workspace::Sheets, "Spreadsheets and calculations"),
            (Workspace::Slides, "Presentations"),
            (Workspace::Images, "Photos and image editing"),
            (Workspace::Whiteboard, "Draw, arrange and think"),
            (Workspace::Tools, "Edit and organize PDFs"),
            (
                Workspace::Video,
                if cfg!(target_os = "android") {
                    "Timeline · preview and export unavailable"
                } else {
                    "Trim and assemble clips"
                },
            ),
            (Workspace::Compress, "Make smaller copies"),
        ] {
            let accent = workspace.accent(self.dark);
            let response = ui.add_sized(
                [ui.available_width(), 64.0],
                Button::image_and_text(
                    egui::Image::new(workspace.icon())
                        .fit_to_exact_size(Vec2::splat(24.0))
                        .tint(accent),
                    RichText::new(format!("{}\n{detail}", workspace.label())).size(15.0),
                )
                .frame(false)
                .right_text("›"),
            );
            if response.clicked() {
                self.next = Some(workspace);
                self.mobile.sheet = None;
            }
            ui.separator();
        }
    }

    fn mobile_recents(&mut self, ui: &mut egui::Ui) {
        if self.recent.is_empty() {
            ui.label("Files you open will appear here.");
            return;
        }
        ui.add_sized(
            [ui.available_width(), 48.0],
            egui::TextEdit::singleline(&mut self.mobile.search).hint_text("Find a recent file"),
        );
        let query = self.mobile.search.to_lowercase();
        let files: Vec<_> = self
            .recent
            .iter()
            .filter(|path| {
                Path::new(path)
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().to_lowercase().contains(&query))
            })
            .cloned()
            .collect();
        if files.is_empty() {
            ui.label(if self.recent.is_empty() {
                "Files you open will appear here."
            } else {
                "No matching files."
            });
        }
        for path in files {
            let name = Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            if ui
                .add_sized(
                    [ui.available_width(), 56.0],
                    Button::new(name.as_ref()).frame(false),
                )
                .clicked()
            {
                if let Err(error) = self.open(&path, &ui.ctx().clone()) {
                    self.notice = Some(error);
                }
                self.mobile.sheet = None;
            }
            ui.separator();
        }
    }
}

#[cfg(target_os = "android")]
impl Polymath {
    pub(crate) fn android_tick(&mut self, ctx: &egui::Context) {
        let Some(root) = polymath_android_platform::files_dir() else {
            return;
        };
        let incoming = root.join("open-document.json");
        if incoming.is_file() {
            if let Ok(bytes) = std::fs::read(&incoming) {
                if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    if let Some(path) = value["path"].as_str() {
                        if let Ok(path) = Path::new(path).canonicalize() {
                            if root
                                .join("Documents")
                                .canonicalize()
                                .is_ok_and(|library| path.starts_with(library))
                            {
                                if let Err(error) = self.open(&path.to_string_lossy(), ctx) {
                                    self.notice = Some(error);
                                }
                            }
                        }
                    }
                }
            }
            let _ = std::fs::remove_file(incoming);
        }
        let back = root.join("back-request.json");
        if back.is_file() {
            let _ = std::fs::remove_file(back);
            if self.notice.take().is_some() || self.external_link.take().is_some() {
                // Dismiss the modal before changing the document behind it.
            } else if self.pending_editor_close.take().is_some() || self.quit_requested {
                self.quit_requested = false;
            } else if self.mobile.sheet.take().is_some() {
                // Navigation sheets are the topmost app surface.
            } else if ctx
                .data(|d| d.get_temp::<bool>(egui::Id::new("mobile-tools-open")))
                .unwrap_or(false)
            {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("mobile-close-tools"), true));
            } else if self.active == Workspace::Slides && self.slides.show.is_some() {
                let _ = self.slides.run("show.end", serde_json::json!({}));
            } else if self.active == Workspace::Reader
                && (self.reader.full_screen
                    || self.epub_preview.as_ref().is_some_and(|v| v.fullscreen)
                    || self.image_preview.as_ref().is_some_and(|v| v.fullscreen)
                    || self.media.as_ref().is_some_and(|v| v.fullscreen))
            {
                self.reader.full_screen = false;
                if let Some(v) = &mut self.epub_preview {
                    v.set_fullscreen(ctx, false);
                }
                if let Some(v) = &mut self.image_preview {
                    v.set_fullscreen(ctx, false);
                }
                if let Some(v) = &mut self.media {
                    let _ = v.set_fullscreen(ctx, false);
                }
            } else if self.active != Workspace::Home {
                self.next = Some(Workspace::Home);
            } else {
                self.quit_requested = true;
            }
        }

        if let Some(job) = &self.mobile.export_job {
            if let Ok(result) = job.try_recv() {
                self.mobile.export_job = None;
                self.notice = Some(match result {
                    Ok(serde_json::Value::Bool(true)) => "A copy was exported.".into(),
                    Ok(_) => "Export cancelled.".into(),
                    Err(error) => error,
                });
            }
        }
        let save_request = root.join("save-request.json");
        if save_request.is_file()
            || self
                .mobile
                .last_save
                .is_none_or(|last| last.elapsed().as_secs() >= 3)
        {
            let _ = std::fs::remove_file(save_request);
            self.mobile.last_save = Some(std::time::Instant::now());
            self.android_save_work();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    pub(crate) fn android_save_work(&mut self) {
        use serde_json::json;
        let Some(root) = polymath_android_platform::files_dir() else {
            return;
        };
        let documents = root.join("Documents");
        if let Err(error) = std::fs::create_dir_all(&documents) {
            self.notice = Some(error.to_string());
            return;
        }
        let path_for = |label: &str, extension: &str| {
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|t| t.as_millis())
                .unwrap_or_default();
            documents.join(format!("{label}-{time}.{extension}"))
        };
        if self.writer.session.dirty {
            let path = self
                .writer
                .session
                .path
                .clone()
                .unwrap_or_else(|| path_for("Document", "docx"));
            if let Err(error) = self.writer.session.run("file.save", &json!({"path": path})) {
                self.notice = Some(format!("Could not save document: {error}"));
            }
        }
        for slot in &mut self.writer_inactive {
            if slot.session.dirty {
                let path = slot
                    .session
                    .path
                    .clone()
                    .unwrap_or_else(|| path_for(&format!("Document-{}", slot.id), "docx"));
                if let Err(error) = slot.session.run("file.save", &json!({"path": path})) {
                    self.notice = Some(format!("Could not save document: {error}"));
                }
            }
        }
        let selected = self.sheets.session.active_index();
        for index in 0..self.sheets.session.documents().len() {
            self.sheets.session.set_active(index);
            if let Some(doc) = self.sheets.session.active().filter(|d| d.is_dirty()) {
                let path = doc
                    .path
                    .clone()
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| path_for(&format!("Workbook-{index}"), "xlsx"));
                if let Err(error) = self.sheets.session.run("file.save", json!({"path":path})) {
                    self.notice = Some(format!("Could not save spreadsheet: {error}"));
                }
            }
        }
        self.sheets.session.set_active(selected);
        let selected = self.slides.session.active_index();
        for index in 0..self.slides.session.documents().len() {
            self.slides.session.set_active(index);
            if let Some(doc) = self.slides.session.active().filter(|d| d.is_dirty()) {
                let path = doc
                    .path
                    .clone()
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| path_for(&format!("Presentation-{index}"), "pptx"));
                if let Err(error) = self
                    .slides
                    .session
                    .execute("file.save", &json!({"path":path}))
                {
                    self.notice = Some(format!("Could not save presentation: {error}"));
                }
            }
        }
        if let Some(selected) = selected {
            self.slides.session.set_active(selected);
        }
        if self.whiteboard.has_unsaved_work() {
            self.whiteboard.save();
        }
        self.save_preferences();
    }

    fn android_export(&mut self, ctx: &egui::Context) {
        self.android_save_work();
        if self.dirty(self.active) {
            self.notice = Some("Save this workspace's changes before exporting a copy.".into());
            return;
        }
        let path = match self.active {
            Workspace::Writer => self.writer.session.path.clone(),
            Workspace::Sheets => self
                .sheets
                .session
                .active()
                .and_then(|doc| doc.path.clone())
                .map(Into::into),
            Workspace::Slides => self
                .slides
                .session
                .active()
                .and_then(|doc| doc.path.clone())
                .map(Into::into),
            Workspace::Reader => self
                .reader_tabs()
                .into_iter()
                .find(|tab| tab.active)
                .and_then(|tab| tab.path)
                .map(Into::into),
            _ => None,
        };
        let Some(path) = path else {
            self.notice = Some("Use this workspace's Export action to create a file first.".into());
            return;
        };
        self.android_export_path(path, ctx);
    }

    fn android_export_path(&mut self, path: std::path::PathBuf, ctx: &egui::Context) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Android export".into())
            .spawn(move || {
                let result =
                    polymath_android_platform::request("export", serde_json::json!({"path":path}));
                let _ = sender.send(result);
                wake.request_repaint();
            }) {
            Ok(_) => self.mobile.export_job = Some(receiver),
            Err(error) => self.notice = Some(format!("Could not start export: {error}")),
        }
    }
    fn android_files_ui(&mut self, ui: &mut egui::Ui) {
        let Some(root) = polymath_android_platform::files_dir().map(|p| p.join("Documents")) else {
            return;
        };
        let folder = self
            .mobile
            .folder
            .clone()
            .filter(|p| p.starts_with(&root) && p.is_dir())
            .unwrap_or_else(|| root.clone());
        ui.label("Saved in Polymath on this device");
        if folder != root
            && ui
                .add_sized([ui.available_width(), 48.0], Button::new("Parent folder"))
                .clicked()
        {
            self.mobile.folder = folder.parent().map(Path::to_path_buf);
        }
        ui.add_sized(
            [ui.available_width(), 48.0],
            egui::TextEdit::singleline(&mut self.mobile.search).hint_text("Find a file"),
        );
        let query = self.mobile.search.to_lowercase();
        let mut entries: Vec<_> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| !t.is_symlink()))
            .take(2000)
            .collect();
        entries.sort_by_key(|e| {
            (
                !e.path().is_dir(),
                e.file_name().to_string_lossy().to_lowercase(),
            )
        });
        if entries.is_empty() {
            ui.label("Import a file or create a document to get started.");
        }
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().contains(&query) {
                continue;
            }
            let path = entry.path();
            let directory = path.is_dir();
            let label = if directory {
                format!("Folder: {name}")
            } else {
                name
            };
            ui.horizontal(|ui| {
                let width = (ui.available_width() - if directory { 0.0 } else { 64.0 }).max(60.0);
                if ui
                    .add_sized([width, 56.0], Button::new(label).truncate().frame(false))
                    .clicked()
                {
                    if directory {
                        self.mobile.folder = Some(path.clone());
                    } else {
                        if let Err(error) = self.open(&path.to_string_lossy(), &ui.ctx().clone()) {
                            self.notice = Some(error);
                        }
                        self.mobile.sheet = None;
                    }
                }
                if !directory {
                    ui.menu_button("More", |ui| {
                        if ui
                            .add_enabled(
                                self.mobile.export_job.is_none(),
                                Button::new("Export a copy"),
                            )
                            .clicked()
                        {
                            self.android_export_path(path, ui.ctx());
                            ui.close();
                        }
                    });
                }
            });
            ui.separator();
        }
    }
}
