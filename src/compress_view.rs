//! Batch compression workspace. The UI never runs encoders on the render thread.
use crate::compress_engine::{self, Preset, ResultFile};
use egui::{Align, Color32, Layout, RichText, Stroke, vec2};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

enum Status {
    Ready,
    Working,
    Done(ResultFile),
    Failed(String),
}

struct Item {
    path: PathBuf,
    size: u64,
    status: Status,
}

enum Event {
    Started(usize),
    Finished(usize, Result<ResultFile, String>),
    Complete,
}

enum Picked {
    Files(Option<Vec<PathBuf>>),
    Folder(Option<PathBuf>),
}

pub struct CompressView {
    items: Vec<Item>,
    preset: Preset,
    folder: Option<PathBuf>,
    picker: Option<mpsc::Receiver<Picked>>,
    worker: Option<mpsc::Receiver<Event>>,
    cancel: Arc<AtomicBool>,
    note: Option<String>,
    completed: Vec<PathBuf>,
}

impl Default for CompressView {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            preset: Preset::Balanced,
            folder: None,
            picker: None,
            worker: None,
            cancel: Arc::new(AtomicBool::new(false)),
            note: None,
            completed: Vec::new(),
        }
    }
}

impl CompressView {
    pub fn add(&mut self, path: PathBuf) -> Result<(), String> {
        if self.worker.is_some() {
            return Err("Wait for the current compression to finish".into());
        }
        let file = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !file.file_type().is_file() {
            return Err("Choose a regular local file".into());
        }
        if compress_engine::kind(&path).is_none() {
            return Err(format!(
                "{} is not a supported compression format",
                path.display()
            ));
        }
        if cfg!(target_os = "android")
            && matches!(
                compress_engine::kind(&path),
                Some(compress_engine::Kind::Audio | compress_engine::Kind::Video)
            )
        {
            return Err("Audio and video compression are unavailable on Android. Choose a PDF, Office document or image, or compress this file on desktop.".into());
        }
        if !self.items.iter().any(|item| item.path == path) {
            self.items.push(Item {
                path,
                size: file.len(),
                status: Status::Ready,
            });
        }
        Ok(())
    }
    pub fn has_running(&self) -> bool {
        self.worker.is_some()
    }
    pub fn take_completed(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.completed)
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        if let Some(picker) = &self.picker {
            match picker.try_recv() {
                Ok(Picked::Files(Some(paths))) => {
                    self.picker = None;
                    let mut errors = Vec::new();
                    for path in paths {
                        if let Err(error) = self.add(path) {
                            errors.push(error);
                        }
                    }
                    if !errors.is_empty() {
                        self.note = Some(errors.join("\n"));
                    }
                }
                Ok(Picked::Folder(Some(folder))) => {
                    self.picker = None;
                    self.folder = Some(folder);
                }
                Ok(_) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.picker = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(worker) = &self.worker {
            loop {
                match worker.try_recv() {
                    Ok(Event::Started(index)) => {
                        if let Some(item) = self.items.get_mut(index) {
                            item.status = Status::Working;
                        }
                        ctx.request_repaint();
                    }
                    Ok(Event::Finished(index, result)) => {
                        if let Some(item) = self.items.get_mut(index) {
                            item.status = match result {
                                Ok(file) => {
                                    self.completed.push(file.path.clone());
                                    Status::Done(file)
                                }
                                Err(error) => Status::Failed(error),
                            };
                        }
                        ctx.request_repaint();
                    }
                    Ok(Event::Complete) | Err(mpsc::TryRecvError::Disconnected) => {
                        self.worker = None;
                        ctx.request_repaint();
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
        }
    }

    pub fn pick_files(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.picker.is_some() || self.worker.is_some() {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Add files to Compress")
            .add_filter("Compressible files", compress_engine::EXTENSIONS);
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Compress file picker".into())
            .spawn(move || {
                let files = pollster::block_on(dialog.pick_files()).map(|files| {
                    files
                        .into_iter()
                        .map(|file| file.path().to_path_buf())
                        .collect()
                });
                let _ = sender.send(Picked::Files(files));
                wake.request_repaint();
            }) {
            Ok(_) => self.picker = Some(receiver),
            Err(error) => self.note = Some(error.to_string()),
        }
    }
    fn pick_folder(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.picker.is_some() || self.worker.is_some() {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Choose where compressed copies go");
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Compress folder picker".into())
            .spawn(move || {
                let folder =
                    pollster::block_on(dialog.pick_folder()).map(|file| file.path().to_path_buf());
                let _ = sender.send(Picked::Folder(folder));
                wake.request_repaint();
            }) {
            Ok(_) => self.picker = Some(receiver),
            Err(error) => self.note = Some(error.to_string()),
        }
    }

    fn start(&mut self, ctx: &egui::Context) {
        if self.worker.is_some() {
            return;
        }
        let paths: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| matches!(item.status, Status::Ready | Status::Failed(_)))
            .map(|(index, item)| (index, item.path.clone()))
            .collect();
        if paths.is_empty() {
            self.note = Some("Add a file, or clear finished results before running again.".into());
            return;
        }
        for (index, _) in &paths {
            self.items[*index].status = Status::Ready;
        }
        let folder = self.folder.clone();
        let preset = self.preset;
        let (sender, receiver) = mpsc::channel();
        self.cancel.store(false, Ordering::Relaxed);
        let cancel = self.cancel.clone();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Polymath compressor".into())
            .spawn(move || {
                for (index, path) in paths {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = sender.send(Event::Started(index));
                    wake.request_repaint();
                    let result =
                        compress_engine::compress(&path, folder.as_deref(), preset, &cancel);
                    let _ = sender.send(Event::Finished(index, result));
                    wake.request_repaint();
                }
                let _ = sender.send(Event::Complete);
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.worker = Some(receiver);
                self.note = None;
            }
            Err(error) => self.note = Some(error.to_string()),
        }
    }

    fn show_mobile(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let ctx = ui.ctx().clone();
        let chrome = crate::ui_kit::chrome(dark);
        let sheet_id = egui::Id::new("compress-quality-sheet");
        let mut quality_open = ctx.data(|data| data.get_temp::<bool>(sheet_id).unwrap_or(false));
        polymath_mobile_ui::apply_scroll_style(ui);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(chrome.canvas).inner_margin(16))
            .show(ui, |ui| {
                polymath_mobile_ui::apply_control_style(ui);
                egui::ScrollArea::vertical()
                    .id_salt("compress-phone-page")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("Compress files").size(28.0).strong());
                        ui.label(
                            RichText::new("Smaller copies. Your originals stay unchanged.")
                                .color(chrome.muted),
                        );
                        ui.add_space(16.0);
                        ui.add_enabled_ui(self.worker.is_none() && self.picker.is_none(), |ui| {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                "Add files",
                                "plus",
                                Some("PDFs, Office documents and images"),
                                false,
                                dark,
                            )
                            .clicked()
                            {
                                self.pick_files(frame, &ctx);
                            }
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                "Quality",
                                "sliders-horizontal",
                                Some(self.preset.label()),
                                false,
                                dark,
                            )
                            .clicked()
                            {
                                quality_open = true;
                            }
                            let folder =
                                self.folder.as_ref().map(|path| path.display().to_string());
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                "Save copies",
                                "folder",
                                Some(folder.as_deref().unwrap_or("Beside originals")),
                                false,
                                dark,
                            )
                            .clicked()
                            {
                                self.pick_folder(frame, &ctx);
                            }
                            if self.folder.is_some()
                                && crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Use original folder",
                                    "rotate-ccw",
                                    None,
                                    false,
                                    dark,
                                )
                                .clicked()
                            {
                                self.folder = None;
                            }
                        });
                        if !self.items.is_empty() {
                            ui.add_space(12.0);
                            if self.worker.is_some() {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Cancel compression",
                                    "x",
                                    Some("The current copy may need a moment to stop"),
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    self.cancel.store(true, Ordering::Relaxed);
                                }
                            } else {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Compress queued files",
                                    "minimize",
                                    None,
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    self.start(&ctx);
                                }
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Clear list",
                                    "trash-2",
                                    None,
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    self.items.clear();
                                    self.note = None;
                                }
                            }
                        }
                        if let Some(note) = &self.note {
                            ui.add_space(8.0);
                            ui.label(RichText::new(note).color(chrome.muted));
                        }
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new(format!("Your files · {}", self.items.len()))
                                .size(18.0)
                                .strong(),
                        );
                        if self.items.is_empty() {
                            ui.label("Add a file above to begin.");
                        }
                        let mut remove = None;
                        for (index, item) in self.items.iter().enumerate() {
                            ui.add_space(8.0);
                            ui.separator();
                            let name = item
                                .path
                                .file_name()
                                .map_or_else(|| "File".into(), |name| name.to_string_lossy());
                            ui.add(egui::Label::new(RichText::new(name.as_ref()).strong()).wrap());
                            ui.label(RichText::new(size(item.size)).color(chrome.muted));
                            match &item.status {
                                Status::Ready => {
                                    ui.label("Ready");
                                }
                                Status::Working => {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label("Compressing…");
                                    });
                                }
                                Status::Done(file) => {
                                    let saved = 100.0
                                        * (1.0 - file.after as f64 / file.before.max(1) as f64);
                                    ui.label(format!(
                                        "{} · {:.0}% smaller",
                                        size(file.after),
                                        saved
                                    ));
                                    if !cfg!(target_os = "android")
                                        && crate::ui_kit::mobile_action_row(
                                            ui,
                                            "Show saved copy",
                                            "folder-open",
                                            None,
                                            false,
                                            dark,
                                        )
                                        .clicked()
                                    {
                                        if let Some(parent) = file.path.parent() {
                                            let _ = open::that(parent);
                                        }
                                    }
                                }
                                Status::Failed(error) => {
                                    ui.label(
                                        RichText::new(format!("Needs attention: {error}"))
                                            .color(chrome.muted),
                                    );
                                }
                            }
                            ui.add_enabled_ui(self.worker.is_none(), |ui| {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    "Remove from queue",
                                    "x",
                                    None,
                                    false,
                                    dark,
                                )
                                .clicked()
                                {
                                    remove = Some(index);
                                }
                            });
                        }
                        if let Some(index) = remove {
                            self.items.remove(index);
                        }
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("A separate copy is saved only when it is smaller.")
                                .small()
                                .color(chrome.muted),
                        );
                    });
            });
        if quality_open {
            let mut selected = None;
            let dismissed = crate::ui_kit::mobile_action_sheet(
                &ctx,
                sheet_id.with("modal"),
                "Compression quality",
                None,
                dark,
                |ui| {
                    ui.add_enabled_ui(self.worker.is_none(), |ui| {
                        for preset in Preset::ALL {
                            let detail = match preset {
                                Preset::High => "Keep more detail; larger output",
                                Preset::Balanced => "Balance size and quality for sharing",
                                Preset::Small => "Prioritize the smallest practical file",
                            };
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                preset.label(),
                                "sliders-horizontal",
                                Some(detail),
                                self.preset == preset,
                                dark,
                            )
                            .clicked()
                            {
                                selected = Some(preset);
                            }
                        }
                    });
                },
            );
            if let Some(preset) = selected {
                self.preset = preset;
                quality_open = false;
            }
            quality_open &= !dismissed;
        }
        ctx.data_mut(|data| data.insert_temp(sheet_id, quality_open));
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        if crate::mobile::enabled(ui.ctx()) {
            self.show_mobile(ui, frame, dark);
            return;
        }
        let chrome = crate::ui_kit::chrome(dark);
        let accent = crate::workspace::Workspace::Compress.accent(dark);
        let accent_ink = if dark { Color32::BLACK } else { Color32::WHITE };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(chrome.canvas).inner_margin(0)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("compress-scroll").auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(if crate::mobile::enabled(ui.ctx()) { 12 } else { 30 }, 24)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("FILE UTILITIES  /  COMPRESS").size(10.0).strong().color(accent));
                    ui.add_space(7.0);
                    if crate::mobile::enabled(ui.ctx()) {
                        ui.label(RichText::new("Compress files").size(30.0).strong().color(chrome.ink));
                        ui.label(RichText::new("Make smaller copies. Your originals stay unchanged.").size(13.0).color(chrome.muted));
                        ui.add_space(10.0);
                        if ui.add_enabled(self.worker.is_none(), egui::Button::new(RichText::new("+  Add files").color(accent_ink)).fill(accent).min_size(vec2(ui.available_width(), 48.0))).clicked() { self.pick_files(frame, ui.ctx()); }
                    } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Compress files").size(30.0).strong().color(chrome.ink));
                            ui.label(RichText::new("Compress several files in one pass. Every result is a separate copy.").size(13.0).color(chrome.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add_enabled(self.worker.is_none(), egui::Button::new(RichText::new("+  Add files").color(accent_ink)).fill(accent).min_size(vec2(126.0, 38.0))).clicked() { self.pick_files(frame, ui.ctx()); }
                        });
                    });
                    }
                    ui.add_space(23.0);
                    egui::Frame::new().fill(chrome.surface).stroke(Stroke::new(1.0, chrome.line)).corner_radius(12).inner_margin(16).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("QUALITY").size(10.0).strong().color(chrome.muted));
                            for preset in Preset::ALL {
                                let selected = self.preset == preset;
                                let fill = if selected {
                                    if dark { Color32::from_rgb(38, 59, 62) } else { Color32::from_rgb(225, 239, 241) }
                                } else { chrome.surface };
                                let ink = if selected { accent } else { chrome.ink };
                                if ui.add_enabled(self.worker.is_none(), egui::Button::new(RichText::new(preset.label()).color(ink)).fill(fill).stroke(Stroke::new(1.0, if selected { accent } else { chrome.line }))).clicked() { self.preset = preset; }
                            }
                            ui.separator();
                            ui.label(RichText::new("SAVE COPIES").size(10.0).strong().color(chrome.muted));
                            if ui.add_enabled(self.worker.is_none(), egui::Button::new(if self.folder.is_some() { "Chosen folder…" } else { "Beside originals…" })).on_hover_text(self.folder.as_ref().map_or("Choose an output folder", |folder| folder.to_str().unwrap_or("Chosen folder"))).clicked() { self.pick_folder(frame, ui.ctx()); }
                            if self.folder.is_some() && ui.add_enabled(self.worker.is_none(), egui::Button::new("Reset")).clicked() { self.folder = None; }
                        });
                        ui.add_space(8.0);
                        ui.label(RichText::new(match self.preset {
                            Preset::High => "Keep more detail · larger output",
                            Preset::Balanced => "A good balance of size and quality for sharing",
                            Preset::Small => "Prioritize the smallest practical file",
                        }).size(11.5).color(chrome.muted));
                    });
                    if !self.items.is_empty() {
                        ui.add_space(13.0);
                        ui.horizontal_wrapped(|ui| {
                            if self.worker.is_some() {
                                if ui.button("Cancel compression").clicked() { self.cancel.store(true, Ordering::Relaxed); }
                                ui.spinner();
                            } else if ui.add(egui::Button::new(RichText::new("Compress queued files").color(accent_ink)).fill(accent).min_size(vec2(175.0, 36.0))).clicked() {
                                self.start(ui.ctx());
                            }
                            if ui.add_enabled(self.worker.is_none(), egui::Button::new("Clear list")).clicked() { self.items.clear(); self.note = None; }
                        });
                    }
                    if let Some(note) = &self.note { ui.add_space(8.0); ui.colored_label(chrome.muted, note); }
                    ui.add_space(21.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Your files").size(19.0).strong());
                        if !self.items.is_empty() {
                            let total = self.items.iter().map(|item| item.size).sum();
                            ui.label(RichText::new(format!("{} files  ·  {} original", self.items.len(), size(total))).color(chrome.muted));
                        }
                    });
                    ui.add_space(9.0);
                    if self.items.is_empty() {
                        egui::Frame::new().fill(chrome.surface).stroke(Stroke::new(1.0, chrome.line)).corner_radius(12).inner_margin(24).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("Build a compression queue").size(17.0).strong().color(chrome.ink));
                            ui.add_space(5.0);
                            ui.label(RichText::new(if cfg!(target_os = "android") { "Add PDFs, Office files or images with the button above." } else { "Add PDFs, Office files, images, audio or video with the button above." }).color(chrome.muted));
                        });
                    } else {
                        egui::Frame::new().fill(chrome.surface).stroke(Stroke::new(1.0, chrome.line)).corner_radius(12).inner_margin(12).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let mut remove = None;
                            for (index, item) in self.items.iter().enumerate() {
                                if index > 0 { ui.separator(); }
                                ui.horizontal_wrapped(|ui| {
                                    let label = item.path.file_name().map_or_else(|| item.path.display().to_string(), |name| name.to_string_lossy().into_owned());
                                    let kind = compress_engine::kind(&item.path).map_or("File", |kind| kind.label());
                                    ui.vertical(|ui| {
                                        ui.add(egui::Label::new(RichText::new(&label).strong()).truncate()).on_hover_text(item.path.display().to_string());
                                        ui.label(RichText::new(format!("{kind}  ·  {}", size(item.size))).color(chrome.muted).small());
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.add_enabled(self.worker.is_none(), egui::Button::new("×")).on_hover_text("Remove from queue").clicked() { remove = Some(index); }
                                        match &item.status {
                                            Status::Ready => { ui.label(RichText::new("Ready").color(chrome.muted)); }
                                            Status::Working => { ui.spinner(); ui.label("Compressing"); }
                                            Status::Done(file) => {
                                                let saved = 100.0 * (1.0 - file.after as f64 / file.before.max(1) as f64);
                                                if ui.button(format!("{}  ·  {:.0}% smaller  ↗", size(file.after), saved)).on_hover_text(file.path.display().to_string()).clicked() {
                                                    if let Some(parent) = file.path.parent() { let _ = open::that(parent); }
                                                }
                                            }
                                            Status::Failed(error) => { ui.colored_label(Color32::from_rgb(225, 143, 128), "Needs attention").on_hover_text(error); }
                                        }
                                    });
                                });
                                if let Status::Failed(error) = &item.status { ui.label(RichText::new(error).small().color(chrome.muted)); }
                            }
                            if let Some(index) = remove { self.items.remove(index); }
                        });
                    }
                    ui.add_space(15.0);
                    ui.label(RichText::new("Originals are kept. Polymath saves a separate copy only when it can make the file smaller.").size(11.5).color(chrome.muted));
                });
            });
        });
    }
}

fn size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes >= 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else if bytes >= 1_000 {
        format!("{:.0} KB", bytes as f64 / 1_000.0)
    } else {
        format!("{bytes} B")
    }
}
