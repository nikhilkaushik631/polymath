//! Local image QR scanning. Explicit user actions own every file, clipboard and camera read.
use super::{form_style, preview};
use egui::{RichText, vec2};
use polymath_local_tools::{self as core, ScanImage, ScanResult};
use std::{
    io::Read,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

pub(super) const MAX_SOURCES: usize = 32;
// A cancelled decode may still be finishing one bounded image. Serialize the
// next file/clipboard worker without blocking the UI or applying stale results.
static IMAGE_WORKER: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(super) struct EntryData {
    pub source: String,
    pub image: Result<ScanImage, String>,
}

struct Entry {
    source: String,
    result: Option<ScanResult>,
    error: Option<String>,
    texture: Option<egui::TextureHandle>,
}

enum Completion {
    Entry(u64, EntryData),
    Finished(u64),
    Failed(u64, String),
}
struct Work {
    receiver: mpsc::Receiver<Completion>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Work {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(super) struct State {
    entries: Vec<Entry>,
    selected: usize,
    generation: u64,
    work: Option<Work>,
    camera: Option<crate::qr_camera::Camera>,
    live_preview: Option<egui::TextureHandle>,
    camera_payload: Vec<String>,
    pub notice: Option<String>,
    pub error: Option<String>,
}

pub(super) enum Action {
    OpenFiles,
    Paste,
    PastePixels(Arc<egui::ColorImage>),
    StartCamera,
    StopCamera,
    Cancel,
    Copy(String),
    OpenLink(String),
}

impl State {
    pub fn busy(&self) -> bool {
        self.work.is_some()
    }
    pub fn has_work(&self) -> bool {
        self.work.is_some() || !self.entries.is_empty()
    }
    pub fn stop_camera(&mut self) {
        if let Some(mut camera) = self.camera.take() {
            camera.stop();
        }
        self.live_preview = None;
        self.camera_payload.clear();
    }
    pub fn cancel(&mut self) {
        self.work = None;
        self.generation = self.generation.wrapping_add(1);
        self.notice = Some("Scanning cancelled. Previous results were kept.".into());
    }
    pub fn start_camera(&mut self) {
        self.error = None;
        match crate::qr_camera::Camera::start(None) {
            Ok(camera) => {
                self.camera = Some(camera);
                self.notice = Some("Starting camera…".into());
            }
            Err(error) => self.error = Some(error),
        }
    }
    pub(super) fn worker(
        &mut self,
        ctx: &egui::Context,
        operation: impl FnOnce(&AtomicBool, &mut dyn FnMut(EntryData)) + Send + 'static,
    ) {
        if self.work.is_some() {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let wake = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.error = None;
        self.notice = Some("Scanning images locally…".into());
        let result = std::thread::Builder::new()
            .name("Polymath QR scan".into())
            .spawn(move || {
                // Recover a historical poisoned lock, while catching this operation's
                // unwind before the serialization guard is dropped.
                let _guard = IMAGE_WORKER.lock().unwrap_or_else(|poisoned| {
                    IMAGE_WORKER.clear_poison();
                    poisoned.into_inner()
                });
                if !worker_cancel.load(Ordering::Relaxed) {
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        operation(&worker_cancel, &mut |entry| {
                            if !worker_cancel.load(Ordering::Relaxed) {
                                let _ = sender.send(Completion::Entry(generation, entry));
                                wake.request_repaint();
                            }
                        });
                    }));
                    if result.is_err() && !worker_cancel.load(Ordering::Relaxed) {
                        let _ = sender.send(Completion::Failed(generation,
                            "Image scanning stopped unexpectedly. Previous results were kept; try another image.".into()));
                    }
                }
                let _ = sender.send(Completion::Finished(generation));
                wake.request_repaint();
            });
        match result {
            Ok(_) => self.work = Some(Work { receiver, cancel }),
            Err(error) => {
                self.error = Some(format!("Could not start scanning: {error}"));
                self.notice = None;
            }
        }
    }
    pub fn scan_files(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) -> Result<(), String> {
        self.check_capacity(files.len())?;
        self.stop_camera();
        self.worker(ctx, move |cancel, emit| scan_paths(files, cancel, emit));
        Ok(())
    }
    fn check_capacity(&self, count: usize) -> Result<(), String> {
        if self.busy() {
            return Err("Wait for this scan or choose Cancel scan.".into());
        }
        if count == 0 {
            return Err("Choose one or more image files.".into());
        }
        if count > MAX_SOURCES.saturating_sub(self.entries.len()) {
            return Err(format!(
                "Keep up to {MAX_SOURCES} image results in this tool. Copy the results you need, then reset before adding more."
            ));
        }
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    pub fn choose_files(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if let Err(error) = self.check_capacity(1) {
            self.error = Some(error);
            return;
        }
        self.stop_camera();
        let remaining = MAX_SOURCES - self.entries.len();
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Scan QR codes from images")
            .add_filter(
                "Images",
                &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "avif",
                ],
            );
        self.worker(ctx, move |cancel, emit| {
            let Some(files) = pollster::block_on(dialog.pick_files()) else { return; };
            if cancel.load(Ordering::Relaxed) { return; }
            if files.len() > remaining {
                emit(EntryData { source: "Selected images".into(), image: Err(format!("Choose at most {remaining} images for this batch. Existing results were kept.")) });
                return;
            }
            scan_paths(files.into_iter().map(|file| file.path().to_owned()).collect(), cancel, emit);
        });
    }
    #[cfg(target_os = "android")]
    pub fn choose_files(&mut self, _ctx: &egui::Context, _frame: &eframe::Frame) {
        self.error = Some("Image scanning is being prepared for the Android file picker.".into());
    }
    pub fn paste(&mut self, ctx: &egui::Context) {
        if let Err(error) = self.check_capacity(1) {
            self.error = Some(error);
            return;
        }
        self.stop_camera();
        self.worker(ctx, |cancel, emit| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            emit(EntryData {
                source: "Clipboard image".into(),
                image: clipboard_image(),
            });
        });
    }
    pub fn paste_pixels(&mut self, ctx: &egui::Context, image: Arc<egui::ColorImage>) {
        if let Err(error) = self.check_capacity(1) {
            self.error = Some(error);
            return;
        }
        self.stop_camera();
        self.worker(ctx, move |_, emit| {
            let result = (|| {
                let width =
                    u32::try_from(image.width()).map_err(|_| "Clipboard image is too wide.")?;
                let height =
                    u32::try_from(image.height()).map_err(|_| "Clipboard image is too tall.")?;
                if width == 0
                    || height == 0
                    || width > core::MAX_SCAN_EDGE
                    || height > core::MAX_SCAN_EDGE
                    || u64::from(width) * u64::from(height) > core::MAX_SCAN_PIXELS
                {
                    return Err("Clipboard image exceeds the scanner pixel limit.".into());
                }
                if image.pixels.len() != width as usize * height as usize {
                    return Err("Clipboard image pixels are incomplete.".into());
                }
                let rgba = image
                    .pixels
                    .iter()
                    .flat_map(egui::Color32::to_srgba_unmultiplied)
                    .collect();
                core::scan_rgba(width, height, rgba)
            })();
            emit(EntryData {
                source: "Clipboard image".into(),
                image: result,
            });
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        loop {
            let message = self.work.as_ref().map(|work| work.receiver.try_recv());
            match message {
                Some(Ok(Completion::Entry(generation, entry))) if generation == self.generation => {
                    self.append(ctx, entry)
                }
                Some(Ok(Completion::Finished(generation))) if generation == self.generation => {
                    self.work = None;
                    self.notice = self
                        .error
                        .is_none()
                        .then(|| "Ready. Images and results stay on this device.".into());
                    break;
                }
                Some(Ok(Completion::Failed(generation, error)))
                    if generation == self.generation =>
                {
                    self.error = Some(error);
                    self.notice = None;
                }
                Some(Err(mpsc::TryRecvError::Disconnected)) => {
                    self.work = None;
                    self.error = Some("Scanning stopped before completing.".into());
                    break;
                }
                Some(Ok(_)) => continue,
                _ => break,
            }
        }
        for _ in 0..4 {
            let event = self.camera.as_mut().and_then(|camera| camera.poll());
            match event {
                Some(crate::qr_camera::CameraEvent::Frame(image)) => self.camera_frame(ctx, image),
                Some(crate::qr_camera::CameraEvent::Status(status)) => self.notice = Some(status),
                Some(crate::qr_camera::CameraEvent::Error(error)) => {
                    self.error = Some(error);
                    self.stop_camera();
                    break;
                }
                Some(crate::qr_camera::CameraEvent::Devices(_)) => {}
                None => break,
            }
        }
        if self.camera.is_some() || self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    pub(super) fn camera_frame(&mut self, ctx: &egui::Context, image: ScanImage) {
        self.live_preview = image_texture(ctx, &image, "qr-live");
        self.notice = Some(
            if image.result.codes.is_empty() {
                "Camera active. Point it at a QR code."
            } else {
                "QR code captured. Keep scanning or stop the camera."
            }
            .into(),
        );
        if image.result.codes.is_empty() {
            return;
        }
        let mut payloads: Vec<_> = image
            .result
            .codes
            .iter()
            .map(|code| code.payload_base64.clone())
            .collect();
        payloads.sort_unstable();
        if payloads == self.camera_payload {
            return;
        }
        self.camera_payload = payloads;
        if self.entries.len() >= MAX_SOURCES {
            self.stop_camera();
            self.error = Some(
                "Result history is full. Copy the results you need, then reset to continue.".into(),
            );
            return;
        }
        self.entries.push(Entry {
            source: "Camera".into(),
            result: Some(image.result),
            error: None,
            texture: None,
        });
        self.selected = self.entries.len() - 1;
    }
    pub(super) fn append(&mut self, ctx: &egui::Context, entry: EntryData) {
        if self.entries.len() >= MAX_SOURCES {
            return;
        }
        let (result, error, texture) = match entry.image {
            Ok(image) => {
                let texture = image_texture(ctx, &image, "qr-source");
                (Some(image.result), None, texture)
            }
            Err(error) => (None, Some(error), None),
        };
        self.entries.push(Entry {
            source: entry.source,
            result,
            error,
            texture,
        });
        self.selected = self.entries.len() - 1;
    }
    pub fn automation_result(&mut self, result: ScanResult) {
        if self.entries.len() >= MAX_SOURCES {
            return;
        }
        self.entries.push(Entry {
            source: "Supplied image".into(),
            result: Some(result),
            error: None,
            texture: None,
        });
        self.selected = self.entries.len() - 1;
    }
    pub fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"running":self.busy(),"cameraActive":self.camera.is_some(),"sources":self.entries.iter().map(|entry| serde_json::json!({"source":entry.source,"result":entry.result,"error":entry.error})).collect::<Vec<_>>()})
    }
    pub fn show(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) -> Vec<Action> {
        let colors = crate::ui_kit::chrome(dark);
        let error_color = crate::ui_kit::theme(dark, crate::Workspace::Utilities)
            .palette
            .destructive;
        let mut actions = Vec::new();
        if !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().memory(|memory| memory.top_modal_layer().is_some())
        {
            let (pixels, paste) = ui.input_mut(|input| {
                let index = input
                    .events
                    .iter()
                    .position(|event| matches!(event, egui::Event::PasteImage(_)));
                let pixels = index.and_then(|index| match input.events.remove(index) {
                    egui::Event::PasteImage(image) => Some(image),
                    _ => None,
                });
                let paste = input.consume_key(egui::Modifiers::COMMAND, egui::Key::V);
                (pixels, paste)
            });
            if !self.busy() {
                if let Some(image) = pixels {
                    actions.push(Action::PastePixels(image));
                } else if paste {
                    actions.push(Action::Paste);
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!self.busy(), |ui| {
                if form_style::secondary_button(ui, "Open images", dark, mobile).clicked() {
                    actions.push(Action::OpenFiles);
                }
                if form_style::secondary_button(ui, "Paste image", dark, mobile)
                    .on_hover_text("Paste an image from the clipboard (⌘V / Ctrl+V)")
                    .clicked()
                {
                    actions.push(Action::Paste);
                }
                if self.camera.is_none()
                    && form_style::secondary_button(ui, "Use camera", dark, mobile).clicked()
                {
                    actions.push(Action::StartCamera);
                }
            });
            if self.camera.is_some()
                && form_style::secondary_button(ui, "Stop camera", dark, mobile).clicked()
            {
                actions.push(Action::StopCamera);
            }
            if self.busy()
                && form_style::secondary_button(ui, "Cancel scan", dark, mobile).clicked()
            {
                actions.push(Action::Cancel);
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Drop images here · PNG, JPEG, WebP, GIF, BMP, TIFF or AVIF · Up to 32 images",
            )
            .size(12.0)
            .color(colors.muted),
        );
        if let Some(error) = &self.error {
            ui.colored_label(error_color, preview(error));
        }
        if let Some(notice) = &self.notice {
            ui.label(RichText::new(notice).color(colors.muted));
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_salt("qr-scanner-workspace").auto_shrink([false, false]).show(ui, |ui| {
            if let Some(texture) = &self.live_preview {
                ui.label(form_style::weighted(ui, "Camera preview", 13.0, true));
                fitted_image(ui, texture, 200.0);
                ui.label(RichText::new("Hold a QR code steady inside the frame. Stop camera when finished.").small().color(colors.muted));
                ui.separator();
            }
            if self.entries.is_empty() {
                ui.add_space(24.0);
                ui.label(form_style::weighted(ui, "Scan a QR code from an image", 18.0, true));
                ui.label("Choose files, paste an image, or explicitly start the camera. Results appear here; links only open when you choose Open link.");
                return;
            }
            ui.label(form_style::weighted(ui, &format!("Results · {} {}", self.entries.len(), if self.entries.len() == 1 { "source" } else { "sources" }), 15.0, true));
            for index in (0..self.entries.len()).rev() {
                let entry = &self.entries[index];
                let count = entry.result.as_ref().map_or(0, |result| result.codes.len());
                let label = format!("{} · {}", entry.source, if count == 1 { "1 code".into() } else { format!("{count} codes") });
                if ui.add(egui::Button::new(RichText::new(label).strong()).selected(self.selected == index).wrap().min_size(vec2(ui.available_width(), if mobile { 48.0 } else { 36.0 }))).clicked() { self.selected = index; }
                if self.selected == index {
                    egui::Frame::new().fill(colors.surface).corner_radius(8).inner_margin(12).show(ui, |ui| {
                        if let Some(texture) = &entry.texture { fitted_image(ui, texture, if mobile { 180.0 } else { 240.0 }); }
                        if let Some(error) = &entry.error { ui.colored_label(error_color, preview(error)); }
                        if let Some(result) = &entry.result {
                            if result.codes.is_empty() { ui.label(if result.status == "undecodable" { "A code was found but could not be decoded. Try a clearer image with the full code visible." } else { "No QR code found. Try a clearer image or another source." }); }
                            for note in &result.notes { ui.label(RichText::new(note).small().color(colors.muted)); }
                            for (code_index, code) in result.codes.iter().enumerate() {
                                let kind = content_kind(code.text.as_deref());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(form_style::weighted(ui, &format!("{} · Code {}", kind, code_index + 1), 13.0, true));
                                    let copy_label = if code.text.is_some() { "Copy content" } else { "Copy Base64" };
                                    if form_style::secondary_button(ui, copy_label, dark, mobile).clicked() { actions.push(Action::Copy(code.text.clone().unwrap_or_else(|| code.payload_base64.clone()))); }
                                    if let Some(link) = code.text.as_deref().and_then(safe_link) {
                                        if form_style::secondary_button(ui, "Open link", dark, mobile).clicked() { actions.push(Action::OpenLink(link)); }
                                    }
                                });
                                if code.text.is_none() { ui.label("Binary payload · Base64 preserves the exact decoded bytes."); }
                                let content = code.text.as_deref().unwrap_or(&code.payload_base64);
                                let mut excerpt = preview(content);
                                let payload_view = egui::ScrollArea::vertical()
                                    .id_salt(("qr-scanner-payload", index, code_index))
                                    .max_height(144.0).auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.add(egui::TextEdit::multiline(&mut excerpt).interactive(false).desired_rows(3).desired_width(f32::INFINITY));
                                    });
                                #[cfg(test)]
                                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::unique(("qr-scanner-payload-clip", index, code_index)), payload_view.inner_rect));
                                #[cfg(not(test))]
                                let _ = payload_view;
                                if content.len() > super::PREVIEW_BYTES { ui.label("Preview shortened. Copy retains the complete payload."); }
                                ui.collapsing(format!("Details · code {}", code_index + 1), |ui| {
                                    ui.label(format!("QR version {} · Correction {} · {} bytes", code.version, code.ecc, code.byte_length));
                                    for note in &code.notes { ui.label(note); }
                                });
                                ui.add_space(8.0);
                            }
                        }
                    });
                } else if let Some(result) = &entry.result {
                    ui.horizontal_wrapped(|ui| {
                        for (code_index, code) in result.codes.iter().enumerate() {
                            if form_style::secondary_button(ui, &format!("Copy code {}", code_index + 1), dark, mobile).clicked() { actions.push(Action::Copy(code.text.clone().unwrap_or_else(|| code.payload_base64.clone()))); }
                        }
                    });
                }
                ui.add_space(8.0);
            }
        });
        actions
    }
}

fn fitted_image(ui: &mut egui::Ui, texture: &egui::TextureHandle, height: f32) {
    let size = texture.size_vec2();
    let scale = (ui.available_width() / size.x)
        .min(height / size.y)
        .min(1.0);
    ui.add(
        egui::Image::new(texture)
            .fit_to_exact_size(size * scale)
            .alt_text("Image being scanned for QR codes"),
    );
}
fn image_texture(
    ctx: &egui::Context,
    image: &ScanImage,
    name: &str,
) -> Option<egui::TextureHandle> {
    let expected = (image.preview_width as usize)
        .checked_mul(image.preview_height as usize)?
        .checked_mul(4)?;
    if image.preview_width == 0
        || image.preview_height == 0
        || image.preview_width > core::SCAN_PREVIEW_EDGE
        || image.preview_height > core::SCAN_PREVIEW_EDGE
        || expected != image.preview_rgba.len()
    {
        return None;
    }
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(
            [image.preview_width as usize, image.preview_height as usize],
            &image.preview_rgba,
        ),
        egui::TextureOptions::LINEAR,
    ))
}
fn scan_paths(files: Vec<PathBuf>, cancel: &AtomicBool, emit: &mut dyn FnMut(EntryData)) {
    for path in files {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let source = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        emit(EntryData {
            source,
            image: scan_file(&path),
        });
    }
}
pub(super) fn scan_file(path: &std::path::Path) -> Result<ScanImage, String> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Open safely even if the pathname changes to a FIFO or symlink.
        options.custom_flags(
            (rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOFOLLOW).bits() as i32,
        );
    }
    #[cfg(not(unix))]
    {
        if !std::fs::symlink_metadata(path)
            .map_err(|error| error.to_string())?
            .file_type()
            .is_file()
        {
            return Err("Choose a regular image file, not a folder or link.".into());
        }
    }
    let file = options
        .open(path)
        .map_err(|error| format!("Cannot open this image: {error}"))?;
    // Validate the opened handle, never a prior pathname snapshot.
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() {
        return Err("Choose a regular image file.".into());
    }
    if metadata.len() > core::MAX_SCAN_BYTES as u64 {
        return Err("Choose an image no larger than 32 MiB.".into());
    }
    let mut bytes = Vec::new();
    file.take(core::MAX_SCAN_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > core::MAX_SCAN_BYTES {
        return Err("This image exceeds the 32 MiB scan limit.".into());
    }
    scan_host_bytes(&bytes)
}
pub(super) fn scan_host_bytes(bytes: &[u8]) -> Result<ScanImage, String> {
    if bytes.len() > core::MAX_SCAN_BYTES {
        return Err("This image exceeds the 32 MiB scan limit.".into());
    }
    if lightcraft_codecs::sniff(bytes) != Some(lightcraft_codecs::Format::Avif) {
        return core::scan_image_bytes(bytes);
    }
    let header = lightcraft_codecs::read_header(bytes).map_err(|error| error.to_string())?;
    validate_avif_dimensions(header.width, header.height)?;
    let decoded = lightcraft_codecs::decode_avif_bounded(
        bytes,
        lightcraft_codecs::DecodeOptions {
            max_size: None,
            max_pixels: core::MAX_SCAN_PIXELS,
        },
        256 * 1024 * 1024,
    )
    .map_err(|error| error.to_string())?;
    // The decoder applies AVIF container orientation before producing these pixels.
    validate_avif_dimensions(decoded.width, decoded.height)?;
    let rgba = decoded.to_srgb8();
    drop(decoded);
    let width =
        u32::try_from(rgba.width).map_err(|_| "Decoded AVIF width exceeds the scan limit.")?;
    let height =
        u32::try_from(rgba.height).map_err(|_| "Decoded AVIF height exceeds the scan limit.")?;
    let pixels = rgba.data.into_iter().flatten().collect();
    let mut image = core::scan_rgba(width, height, pixels)?;
    image.result.image_format = Some("AVIF".into());
    image
        .result
        .notes
        .push("AVIF primary image only; animation frames are not scanned.".into());
    Ok(image)
}
pub(super) fn validate_avif_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0
        || height == 0
        || width > core::MAX_SCAN_EDGE
        || height > core::MAX_SCAN_EDGE
        || u64::from(width) * u64::from(height) > core::MAX_SCAN_PIXELS
    {
        return Err(
            "Choose an AVIF image within 8192 pixels per edge and 16 million pixels.".into(),
        );
    }
    Ok(())
}
fn clipboard_image() -> Result<ScanImage, String> {
    #[cfg(not(target_os = "android"))]
    {
        let mut clipboard = arboard::Clipboard::new().map_err(|error| error.to_string())?;
        let image = clipboard.get_image().map_err(|_| {
            "The clipboard does not contain an image. Copy an image or choose Open images."
                .to_owned()
        })?;
        let width = u32::try_from(image.width).map_err(|_| "Clipboard image is too wide.")?;
        let height = u32::try_from(image.height).map_err(|_| "Clipboard image is too tall.")?;
        core::scan_rgba(width, height, image.bytes.into_owned())
    }
    #[cfg(target_os = "android")]
    Err("Image clipboard scanning is not available on this platform yet.".into())
}
pub(super) fn safe_link(text: &str) -> Option<String> {
    if text.trim() != text || text.chars().any(char::is_control) {
        return None;
    }
    let url = url::Url::parse(text).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none())
    .then(|| text.to_owned())
}
fn content_kind(text: Option<&str>) -> &'static str {
    match text {
        None => "Binary",
        Some(text) if safe_link(text).is_some() => "Web link",
        Some(text) if text.starts_with("WIFI:") => "WiFi network",
        Some(text) if text.starts_with("BEGIN:VCARD") => "Contact",
        Some(text) if text.starts_with("mailto:") => "Email",
        Some(text) if text.starts_with("tel:") => "Phone",
        Some(text) if text.starts_with("sms:") || text.starts_with("SMSTO:") => "Message",
        Some(text) if text.starts_with("geo:") => "Location",
        Some(_) => "Text",
    }
}
