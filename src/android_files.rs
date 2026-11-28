//! In-app USB/MTP browsing. Device I/O runs in an isolated, cancellable worker.
use serde::Deserialize;
use std::{
    ffi::OsString,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const ROOT: u32 = u32::MAX;
const UNSUPPORTED: &str = "Android USB transfer is unavailable in this build.";

fn supported() -> bool {
    cfg!(target_os = "macos")
}

fn unavailable_ui(ui: &mut egui::Ui, dark: bool) {
    ui.painter().rect_filled(
        ui.available_rect_before_wrap(),
        0.0,
        crate::ui_kit::chrome(dark).canvas,
    );
    egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
        ui.heading("Android files");
        ui.add_space(10.0);
        ui.label(egui::RichText::new(UNSUPPORTED).strong());
        ui.label("The integrated USB transfer helper is currently included only in the macOS app.");
        if cfg!(target_os = "windows") {
            ui.add_space(8.0);
            ui.label("Copy files from your phone with Windows File Explorer, then open those files in Polymath.");
        }
    });
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Record {
    Device {
        bus: u32,
        number: u32,
        name: String,
    },
    Identity {
        serial: String,
    },
    Storage {
        id: u32,
        name: String,
        free: u64,
        writable: bool,
    },
    Entry {
        id: u32,
        name: String,
        size: u64,
        folder: bool,
    },
    Progress {
        percent: u32,
    },
    Error {
        message: String,
    },
    Done,
}
enum Event {
    Progress(u32),
    Finished(Result<Vec<Record>, String>),
}
enum Operation {
    Devices,
    Connect(usize),
    Folder(usize, Vec<(u32, String)>),
    Copy,
}
struct Job {
    rx: mpsc::Receiver<Event>,
    cancel: Arc<AtomicBool>,
    operation: Operation,
}
#[derive(Default)]
pub struct AndroidFiles {
    devices: Vec<Record>,
    storages: Vec<Record>,
    entries: Vec<Record>,
    device: Option<usize>,
    storage: Option<usize>,
    serial: String,
    folders: Vec<(u32, String)>,
    selected: Option<usize>,
    job: Option<Job>,
    picker: Option<(bool, mpsc::Receiver<Option<PathBuf>>)>,
    notice: String,
    percent: u32,
}
impl Drop for AndroidFiles {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn helper_path() -> Option<PathBuf> {
    if !supported() {
        return None;
    }
    let bundled = std::env::current_exe()
        .ok()?
        .parent()?
        .join("PolymathAndroid");
    if bundled.is_file() {
        return Some(bundled);
    }
    let development =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("artifacts/android-build/PolymathAndroid");
    development.is_file().then_some(development)
}
fn safe_name(name: &str) -> bool {
    !name.is_empty() && !matches!(name, "." | "..") && !name.contains(['/', '\\', '\0'])
}
fn publish_download(temporary: &Path, destination: &Path) -> Result<(), String> {
    // Both files are on the destination volume. hard_link is atomic and refuses
    // an existing destination, including a symlink; never truncate a user's file.
    std::fs::hard_link(temporary, destination)
        .map_err(|e| format!("Could not save the copy (existing files are kept): {e}"))
}
fn run(
    helper: &Path,
    args: &[OsString],
    cancel: &AtomicBool,
    tx: &mpsc::Sender<Event>,
) -> Result<Vec<Record>, String> {
    let mut child = Command::new(helper)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start Android file access: {e}"))?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Android worker did not provide an output channel.".into());
    };
    let (lines_tx, lines_rx) = mpsc::sync_channel(128);
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if lines_tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut records = Vec::new();
    let mut done = false;
    let mut last_activity = Instant::now();
    let result = (|| {
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Copy/access cancelled. If copying to the phone, a partial file may remain there; inspect it before retrying.".into());
            }
            if last_activity.elapsed() > Duration::from_secs(90) {
                return Err("Phone stopped responding. Reconnect it and refresh. An interrupted upload may leave a partial file on the phone.".into());
            }
            match lines_rx.recv_timeout(Duration::from_millis(50)) {
                Ok(line) => {
                    let line = line.map_err(|e| e.to_string())?;
                    if line.len() > 65536 {
                        return Err("Phone returned an oversized response.".into());
                    }
                    let record: Record = serde_json::from_str(&line)
                        .map_err(|_| "Invalid response from Android file access.")?;
                    last_activity = Instant::now();
                    match record {
                        Record::Progress { percent } => {
                            let _ = tx.send(Event::Progress(percent.min(100)));
                        }
                        Record::Error { message } => return Err(message),
                        Record::Done => done = true,
                        record => {
                            records.push(record);
                            if records.len() > 10000 {
                                return Err("Too many folder entries.".into());
                            }
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        // EOF alone does not establish process completion. Poll so cancellation
        // and the same timeout still apply while libmtp releases the USB device.
        loop {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                return if status.success() && done {
                    Ok(records)
                } else {
                    Err(
                        "Android access stopped unexpectedly. Unlock and reconnect the phone."
                            .into(),
                    )
                };
            }
            if cancel.load(Ordering::Relaxed) || last_activity.elapsed() > Duration::from_secs(90) {
                return Err(
                    "Android access was interrupted. Check the phone before retrying a copy."
                        .into(),
                );
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    drop(lines_rx);
    let _ = reader.join();
    result
}

impl AndroidFiles {
    pub fn busy(&self) -> bool {
        self.job.is_some() || self.picker.is_some()
    }
    pub fn cancel(&self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
    fn start(
        &mut self,
        operation: Operation,
        args: Vec<OsString>,
        download: Option<(PathBuf, String, u64)>,
        ctx: &egui::Context,
    ) {
        if !supported() {
            self.notice = UNSUPPORTED.into();
            return;
        }
        if self.busy() {
            return;
        }
        let Some(helper) = helper_path() else {
            self.notice = "Android file access is missing from this build. Use a Polymath build with Android support.".into();
            return;
        };
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Polymath Android files".into())
            .spawn(move || {
                let result = if let Some((folder, name, size)) = download {
                    download_copy(&helper, args, &folder, &name, size, &stop, &tx)
                } else {
                    run(&helper, &args, &stop, &tx)
                };
                let _ = tx.send(Event::Finished(result));
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.job = Some(Job {
                    rx,
                    cancel,
                    operation,
                });
                self.percent = 0;
                self.notice = "Accessing phone…".into();
            }
            Err(e) => self.notice = format!("Could not start Android file access: {e}"),
        }
    }
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some((upload, rx)) = &self.picker {
            match rx.try_recv() {
                Ok(path) => {
                    let upload = *upload;
                    self.picker = None;
                    if let Some(path) = path {
                        self.copy(upload, path, ctx);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.picker = None;
                    self.notice = "File selection closed.".into();
                }
                _ => {}
            }
        }
        let mut finished = None;
        if let Some(job) = &self.job {
            loop {
                match job.rx.try_recv() {
                    Ok(Event::Progress(p)) => self.percent = p,
                    Ok(Event::Finished(result)) => {
                        finished = Some(result);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        finished = Some(Err(
                            "Android access stopped unexpectedly. Refresh to reconnect.".into(),
                        ));
                        break;
                    }
                }
            }
        }
        if let Some(result) = finished {
            let Some(job) = self.job.take() else {
                return;
            };
            match result {
                Err(e) => self.notice = e,
                Ok(records) => {
                    self.notice.clear();
                    match job.operation {
                        Operation::Devices => {
                            self.devices = records;
                            self.device = None;
                            self.storage = None;
                            self.storages.clear();
                            self.entries.clear();
                            self.folders.clear();
                            self.selected = None;
                            if self.devices.is_empty() {
                                self.notice = "No phone found. Connect a USB data cable, unlock your phone and choose File transfer.".into();
                            }
                        }
                        Operation::Connect(index) => {
                            self.serial = records
                                .iter()
                                .find_map(|r| {
                                    if let Record::Identity { serial } = r {
                                        Some(serial.clone())
                                    } else {
                                        None
                                    }
                                })
                                .unwrap_or_default();
                            self.storages = records
                                .into_iter()
                                .filter(|r| matches!(r, Record::Storage { .. }))
                                .collect();
                            self.device = Some(index);
                            self.storage = None;
                            self.entries.clear();
                            self.folders.clear();
                            self.selected = None;
                            if self.storages.is_empty() {
                                self.notice =
                                    "No storage available. Unlock the phone and allow file access."
                                        .into();
                            }
                        }
                        Operation::Folder(storage, folders) => {
                            self.storage = Some(storage);
                            self.folders = folders;
                            self.entries = records;
                            self.selected = None;
                            self.entries.sort_by_key(|r| {
                                if let Record::Entry { name, folder, .. } = r {
                                    (!folder, name.to_lowercase())
                                } else {
                                    (true, String::new())
                                }
                            });
                        }
                        Operation::Copy => {
                            self.notice =
                                "Copy complete. Refresh to see changes on the phone.".into();
                        }
                    }
                }
            }
        }
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
    fn args(&self, op: &str) -> Option<Vec<OsString>> {
        let Record::Device { bus, number, .. } = self.devices.get(self.device?)? else {
            return None;
        };
        Some(vec![
            op.into(),
            bus.to_string().into(),
            number.to_string().into(),
            self.serial.clone().into(),
        ])
    }
    fn folder(&mut self, index: usize, folders: Vec<(u32, String)>, ctx: &egui::Context) {
        let Some(mut args) = self.args("list") else {
            return;
        };
        let Some(Record::Storage { id, .. }) = self.storages.get(index) else {
            return;
        };
        args.extend([
            id.to_string().into(),
            folders.last().map_or(ROOT, |f| f.0).to_string().into(),
        ]);
        self.start(Operation::Folder(index, folders), args, None, ctx);
    }
    fn choose(&mut self, upload: bool, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let wake = ctx.clone();
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title(if upload {
                "Copy a file to this phone folder"
            } else {
                "Save phone file in this folder"
            });
        match std::thread::Builder::new()
            .name("Android copy location".into())
            .spawn(move || {
                let path = if upload {
                    pollster::block_on(dialog.pick_file())
                } else {
                    pollster::block_on(dialog.pick_folder())
                }
                .map(|file| file.path().to_path_buf());
                let _ = tx.send(path);
                wake.request_repaint();
            }) {
            Ok(_) => self.picker = Some((upload, rx)),
            Err(e) => self.notice = format!("Could not open file selection: {e}"),
        }
    }
    fn copy(&mut self, upload: bool, path: PathBuf, ctx: &egui::Context) {
        let Some(mut args) = self.args(if upload { "upload" } else { "download" }) else {
            return;
        };
        let Some(Record::Storage { id, .. }) = self.storage.and_then(|i| self.storages.get(i))
        else {
            return;
        };
        args.extend([
            id.to_string().into(),
            self.folders.last().map_or(ROOT, |f| f.0).to_string().into(),
        ]);
        if upload {
            let Some(name) = path
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|n| safe_name(n))
            else {
                self.notice = "Choose a file with a valid UTF-8 filename.".into();
                return;
            };
            args.extend([path.as_os_str().to_owned(), name.into()]);
            self.start(Operation::Copy, args, None, ctx);
        } else if let Some(Record::Entry {
            id,
            name,
            size,
            folder: false,
        }) = self.selected.and_then(|i| self.entries.get(i))
        {
            if !safe_name(name) {
                self.notice = "The phone supplied an invalid filename.".into();
                return;
            }
            args.push(id.to_string().into());
            self.start(
                Operation::Copy,
                args,
                Some((path, name.clone(), *size)),
                ctx,
            );
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        if !supported() {
            unavailable_ui(ui, dark);
            return;
        }
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        ui.painter().rect_filled(
            ui.available_rect_before_wrap(),
            0.0,
            crate::ui_kit::chrome(dark).canvas,
        );
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            ui.heading("Android files");
            ui.label("Connect and unlock your phone, then choose File transfer in its USB options.");
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!self.busy(), egui::Button::new("Refresh devices")).clicked() { self.start(Operation::Devices, vec!["devices".into()], None, &ctx); }
                if self.job.is_some() { ui.spinner(); ui.label(format!("{}%", self.percent)); if ui.button("Cancel").clicked() { self.cancel(); } }
            });
            if !self.notice.is_empty() { ui.add_space(6.0); ui.label(&self.notice); }
            ui.add_space(10.0);
            ui.add_enabled_ui(!self.busy(), |ui| {
                let devices: Vec<_> = self.devices.iter().enumerate().filter_map(|(i, r)| if let Record::Device { bus, number, name } = r { Some((i, *bus, *number, name.clone())) } else { None }).collect();
                ui.horizontal_wrapped(|ui| {
                    for (i, bus, number, name) in devices { if ui.selectable_label(self.device == Some(i), name).clicked() { self.start(Operation::Connect(i), vec!["storage".into(), bus.to_string().into(), number.to_string().into()], None, &ctx); } }
                });
                let stores: Vec<_> = self.storages.iter().enumerate().filter_map(|(i, r)| if let Record::Storage { name, free, writable, .. } = r { Some((i, format!("{name} · {:.1} GB free{}", *free as f64 / 1e9, if *writable { "" } else { " · Read-only" }))) } else { None }).collect();
                ui.horizontal_wrapped(|ui| { for (i, name) in stores { if ui.selectable_label(self.storage == Some(i), name).clicked() { self.folder(i, Vec::new(), &ctx); } } });
                if let Some(storage) = self.storage {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if ui.add_enabled(!self.folders.is_empty(), egui::Button::new("Up")).clicked() { let mut f = self.folders.clone(); f.pop(); self.folder(storage, f, &ctx); }
                        if ui.button("Refresh folder").clicked() { self.folder(storage, self.folders.clone(), &ctx); }
                        let writable = matches!(self.storages.get(storage), Some(Record::Storage { writable: true, .. }));
                        if ui.add_enabled(writable, egui::Button::new("Copy to phone")).clicked() { self.choose(true, frame, &ctx); }
                        let file = matches!(self.selected.and_then(|i| self.entries.get(i)), Some(Record::Entry { folder: false, .. }));
                        if ui.add_enabled(file, egui::Button::new("Save to Mac")).clicked() { self.choose(false, frame, &ctx); }
                    });
                    ui.label(format!("/{}", self.folders.iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join("/")));
                    ui.label(egui::RichText::new("Select a file to save it. Open folders with a double-click. Existing files are kept.").small());
                    ui.separator();
                    if self.entries.is_empty() { ui.label("This folder is empty."); }
                    let mut open = None;
                    egui::ScrollArea::vertical().id_salt("android-files").auto_shrink([false, false]).show_rows(ui, 30.0, self.entries.len(), |ui, range| {
                        for i in range {
                            let Record::Entry { id, name, size, folder } = &self.entries[i] else { continue; };
                            let label = if *folder { format!("▸  {name}  / ") } else { format!("    {name}  ·  {:.1} KB", *size as f64 / 1024.0) };
                            let response = ui.selectable_label(self.selected == Some(i), label);
                            if response.clicked() { self.selected = Some(i); }
                            if *folder && (response.double_clicked() || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)))) { open = Some((*id, name.clone())); }
                        }
                    });
                    if let Some(folder) = open { let mut folders = self.folders.clone(); folders.push(folder); self.folder(storage, folders, &ctx); }
                } else if self.devices.is_empty() {
                    ui.add_space(20.0);
                    ui.label(egui::RichText::new("Your phone’s folders will appear here.").color(crate::ui_kit::chrome(dark).muted));
                    ui.label("Use Refresh devices after connecting. USB debugging is not required.");
                }
            });
        });
    }
}

fn download_copy(
    helper: &Path,
    mut args: Vec<OsString>,
    folder: &Path,
    name: &str,
    size: u64,
    cancel: &AtomicBool,
    tx: &mpsc::Sender<Event>,
) -> Result<Vec<Record>, String> {
    if !safe_name(name) {
        return Err("Invalid filename from phone.".into());
    }
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let staging = folder.join(format!(".polymath-android-{token}"));
    std::fs::create_dir(&staging)
        .map_err(|e| format!("Cannot create a copy in this folder: {e}"))?;
    let temporary = staging.join("copy");
    args.extend([
        temporary.as_os_str().to_owned(),
        name.into(),
        size.to_string().into(),
    ]);
    let result = (|| {
        let records = run(helper, &args, cancel, tx)?;
        if cancel.load(Ordering::Relaxed) {
            return Err("Copy cancelled.".into());
        }
        if std::fs::metadata(&temporary)
            .map_err(|e| e.to_string())?
            .len()
            != size
        {
            return Err("The copied file was incomplete. No destination file was changed.".into());
        }
        publish_download(&temporary, &folder.join(name))?;
        Ok(records)
    })();
    let _ = std::fs::remove_file(temporary);
    let _ = std::fs::remove_dir(staging);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_transfer_view_explains_limit_without_dead_controls() {
        use egui_kittest::{Harness, kittest::Queryable};
        let mut harness = Harness::builder()
            .with_size(egui::vec2(420.0, 320.0))
            .build_ui(|ui| unavailable_ui(ui, false));
        harness.run_steps(3);
        assert!(harness.query_by_label(UNSUPPORTED).is_some());
        assert_eq!(
            harness
                .query_all_by_role(egui::accesskit::Role::Button)
                .count(),
            0
        );
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn unsupported_transfer_rejects_work_before_resolving_a_helper() {
        let mut files = AndroidFiles::default();
        files.start(
            Operation::Devices,
            vec!["devices".into()],
            None,
            &egui::Context::default(),
        );
        assert_eq!(files.notice, UNSUPPORTED);
        assert!(!files.busy());
        assert!(helper_path().is_none());
    }
    #[cfg(unix)]
    #[test]
    fn failed_or_cancelled_worker_is_never_reported_as_a_success() {
        use std::os::unix::fs::PermissionsExt;
        let root =
            std::env::temp_dir().join(format!("polymath-android-worker-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let helper = root.join("worker");
        let (tx, _rx) = mpsc::channel();
        let cancel = AtomicBool::new(false);
        for body in [
            "printf '%s\\n' '{\"kind\":\"done\"}'; exit 1",
            "exit 0",
            "printf 'invalid json\\n'",
        ] {
            std::fs::write(&helper, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
            assert!(run(&helper, &[], &cancel, &tx).is_err());
        }
        std::fs::write(&helper, "#!/bin/sh\nexec /bin/sleep 10\n").unwrap();
        cancel.store(true, Ordering::Relaxed);
        let started = Instant::now();
        assert!(run(&helper, &[], &cancel, &tx).is_err());
        assert!(started.elapsed() < Duration::from_secs(3));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn phone_names_cannot_escape_destination() {
        for name in ["", ".", "..", "../notes", "/notes", "dir\\notes", "a\0b"] {
            assert!(!safe_name(name));
        }
        assert!(safe_name("Raphael – passage 1.wav"));
    }
    #[test]
    fn publishing_a_copy_never_overwrites_existing_data() {
        let root =
            std::env::temp_dir().join(format!("polymath-android-publish-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let source = root.join("temporary");
        let destination = root.join("document");
        std::fs::write(&source, b"phone copy").unwrap();
        std::fs::write(&destination, b"existing document").unwrap();
        assert!(publish_download(&source, &destination).is_err());
        assert_eq!(std::fs::read(&destination).unwrap(), b"existing document");
        let fresh = root.join("fresh");
        publish_download(&source, &fresh).unwrap();
        assert_eq!(std::fs::read(&fresh).unwrap(), b"phone copy");
        std::fs::remove_dir_all(root).unwrap();
    }
}
