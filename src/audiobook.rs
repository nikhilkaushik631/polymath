//! Local Voicebox story assembly. No synthesis, downloads, or remote endpoints.
use egui::{Button, RichText, ScrollArea};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    future::Future,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const PAGE: usize = 50;
const MAX_AUDIO: u64 = 512 * 1024 * 1024;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Deserialize)]
struct Story {
    id: String,
    name: String,
    #[serde(default)]
    item_count: usize,
}
#[derive(Clone, Deserialize)]
struct Clip {
    id: String,
    generation_id: String,
    text: String,
    profile_name: String,
    duration: f64,
    start_time_ms: u64,
}
#[derive(Clone, Deserialize)]
struct Detail {
    id: String,
    name: String,
    items: Vec<Clip>,
}
#[derive(Clone, Deserialize)]
struct Generation {
    id: String,
    text: String,
    profile_name: String,
    status: String,
    audio_path: Option<String>,
    duration: Option<f64>,
}
#[derive(Deserialize)]
struct History {
    items: Vec<Generation>,
    total: usize,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum Format {
    #[default]
    Wav,
    Mp3,
    M4b,
}
impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::Mp3 => "mp3",
            Self::M4b => "m4b",
        }
    }
}
enum Action {
    Refresh,
    History(usize),
    Select(String),
    Create(String),
    Add(String),
    Remove(String),
    Reorder(usize, usize),
    Export {
        id: String,
        name: String,
        story: bool,
        format: Format,
        chapters: bool,
    },
}
enum Reply {
    Library {
        stories: Vec<Story>,
        history: History,
        detail: Option<Detail>,
    },
    History(History, usize),
    Detail(Detail),
    Saved(PathBuf),
    Cancelled,
}
struct Job {
    receiver: mpsc::Receiver<Result<Reply, String>>,
    cancel: Arc<AtomicBool>,
    bytes: Arc<AtomicU64>,
    export: bool,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
#[derive(Default)]
pub(crate) struct Audiobook {
    stories: Vec<Story>,
    history: Vec<Generation>,
    history_offset: usize,
    history_total: usize,
    selected: Option<Detail>,
    name: String,
    format: Format,
    chapters: bool,
    job: Option<Job>,
    notice: String,
    loaded: bool,
}
impl Audiobook {
    /// Call within the host's settings card; no runtime starts until Refresh/Create.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui) {
        self.poll(ui.ctx());
        let mobile = polymath_mobile_ui::enabled(ui.ctx());
        if mobile {
            ui.spacing_mut().interact_size.y = 48.0;
        }
        ui.label(
            "Arrange completed voice recordings into an audiobook. Files stay on this device.",
        );
        let busy = self.job.is_some();
        let mut action = None;
        if cfg!(target_os = "android") {
            ui.label("Audiobook assembly requires the desktop local voice engine.");
        }
        ui.add_enabled_ui(!busy && !cfg!(target_os = "android"), |ui| {
            if ui.button(if self.loaded { "Refresh library" } else { "Load local library" }).clicked() {
                action = Some(Action::Refresh);
            }
            ui.add_space(8.0);
            let label = ui.label("New story name");
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(ui.available_width()).char_limit(100))
                .labelled_by(label.id);
            if ui.add_enabled(!self.name.trim().is_empty(), Button::new("Create story")).clicked() {
                action = Some(Action::Create(self.name.trim().to_owned()));
            }
            ui.separator();
            ui.label(RichText::new("Stories").strong());
            if self.loaded && self.stories.is_empty() { ui.label("No stories yet. Create one, then add recordings below."); }
            ScrollArea::vertical().id_salt("audiobook-stories").max_height(160.0).show(ui, |ui| {
                for story in &self.stories {
                    let selected = self.selected.as_ref().is_some_and(|s| s.id == story.id);
                    let title = format!("{} · {} clips", story.name, story.item_count);
                    if ui.add_sized([ui.available_width(), if mobile {48.0} else {32.0}], Button::new(title).selected(selected).wrap()).clicked() {
                        action = Some(Action::Select(story.id.clone()));
                    }
                }
            });
            if let Some(story) = &self.selected {
                ui.separator();
                ui.label(RichText::new(&story.name).strong());
                ui.label("Reordering resets clip timing with 0.2-second gaps.");
                let unique = unique_generations(&story.items);
                if !unique { ui.label("Move controls are unavailable when a recording appears more than once. Remove repeated clips to reorder."); }
                ScrollArea::vertical().id_salt("audiobook-clips").max_height(220.0).show(ui, |ui| {
                    for (index, clip) in story.items.iter().enumerate() {
                        ui.push_id(&clip.id, |ui| {
                            ui.label(format!("{}. {} · {:.1}s · starts {:.1}s", index + 1, clip.profile_name, clip.duration, clip.start_time_ms as f64 / 1000.0));
                            ui.label(short_text(&clip.text));
                            ui.horizontal_wrapped(|ui| {
                                if ui.add_enabled(unique && index > 0, Button::new("Move up")).clicked() {
                                    action = Some(Action::Reorder(index, index - 1));
                                }
                                if ui.add_enabled(unique && index + 1 < story.items.len(), Button::new("Move down")).clicked() {
                                    action = Some(Action::Reorder(index, index + 1));
                                }
                                if ui.button("Remove from story").clicked() { action = Some(Action::Remove(clip.id.clone())); }
                            });
                            ui.separator();
                        });
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Export format");
                    for (format, label) in [(Format::Wav, "WAV"), (Format::Mp3, "MP3"), (Format::M4b, "M4B")] {
                        ui.selectable_value(&mut self.format, format, label);
                    }
                });
                ui.add_enabled(self.format != Format::Wav, egui::Checkbox::new(&mut self.chapters, "One chapter per clip"));
                if ui.add_enabled(!story.items.is_empty(), Button::new("Export audiobook…")).clicked() {
                    action = Some(Action::Export { id: story.id.clone(), name: story.name.clone(), story: true, format: self.format, chapters: self.chapters });
                }
                ui.small("MP3 and M4B use the local engine's FFmpeg. Export limit: 512 MB.");
            }
            ui.separator();
            ui.label(RichText::new("Completed recordings").strong());
            if self.loaded && self.history.is_empty() { ui.label("No completed audio on this history page. Create recordings in Voicebox, or check another page."); }
            ScrollArea::vertical().id_salt("audiobook-history").max_height(240.0).show(ui, |ui| {
                for generation in &self.history {
                    ui.push_id(&generation.id, |ui| {
                        ui.label(format!("{} · {:.1}s", generation.profile_name, generation.duration.unwrap_or(0.0)));
                        ui.label(short_text(&generation.text));
                        ui.horizontal_wrapped(|ui| {
                            let already_added = self.selected.as_ref().is_some_and(|s| s.items.iter().any(|i| i.generation_id == generation.id));
                            if ui.add_enabled(self.selected.is_some() && !already_added, Button::new(if already_added { "Added" } else { "Add to story" })).clicked() {
                                action = Some(Action::Add(generation.id.clone()));
                            }
                            for (format, label) in [(Format::Wav, "Save WAV…"), (Format::Mp3, "Save MP3…")] {
                                if ui.button(label).clicked() {
                                    action = Some(Action::Export { id: generation.id.clone(), name: short_text(&generation.text), story: false, format, chapters: false });
                                }
                            }
                        });
                        ui.separator();
                    });
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.history_offset > 0, Button::new("Newer recordings")).clicked() {
                    action = Some(Action::History(self.history_offset.saturating_sub(PAGE)));
                }
                if ui.add_enabled(self.history_offset.saturating_add(PAGE) < self.history_total, Button::new("Older recordings")).clicked() {
                    action = Some(Action::History(self.history_offset.saturating_add(PAGE)));
                }
            });
        });
        if let Some(job) = &self.job {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(if job.export {
                    format!(
                        "Preparing export · {:.1} MB",
                        job.bytes.load(Ordering::Relaxed) as f64 / 1_048_576.0
                    )
                } else {
                    "Updating local library…".into()
                });
                if job.export && ui.button("Cancel export").clicked() {
                    job.cancel.store(true, Ordering::Relaxed);
                    self.notice =
                        "Cancelling export. If the save dialog is open, dismiss it to finish."
                            .into();
                }
            });
        }
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
        if let Some(action) = action {
            self.start(action, ui.ctx());
        }
    }
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(200));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("The audiobook worker stopped. Refresh the library to retry.".into())
            }
        };
        self.job = None;
        self.notice = match result {
            Ok(Reply::Library {
                stories,
                history,
                detail,
            }) => {
                self.stories = stories;
                self.apply_history(history, 0);
                self.selected = detail;
                self.loaded = true;
                "Library updated.".into()
            }
            Ok(Reply::History(history, offset)) => {
                self.apply_history(history, offset);
                "Recordings updated.".into()
            }
            Ok(Reply::Detail(detail)) => {
                self.selected = Some(detail);
                "Story selected.".into()
            }
            Ok(Reply::Saved(path)) => format!("Saved {}", path.display()),
            Ok(Reply::Cancelled) => "Export cancelled. No output was published.".into(),
            Err(error) => format!("Audiobook action failed: {error}"),
        };
    }
    fn apply_history(&mut self, history: History, offset: usize) {
        self.history = history.items.into_iter().filter(has_audio).collect();
        self.history_total = history.total;
        self.history_offset = offset;
    }
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub(crate) fn cancel(&self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
    fn start(&mut self, action: Action, ctx: &egui::Context) {
        if self.job.is_some() {
            return;
        }
        let selected = self.selected.clone();
        let export = matches!(action, Action::Export { .. });
        let cancel = Arc::new(AtomicBool::new(false));
        let bytes = Arc::new(AtomicU64::new(0));
        let (tx, receiver) = mpsc::channel();
        let wake = ctx.clone();
        let stopped = cancel.clone();
        let progress = bytes.clone();
        let spawned = std::thread::Builder::new()
            .name("audiobook-local".into())
            .spawn(move || {
                let result = perform(action, selected, &stopped, &progress);
                let _ = tx.send(result);
                wake.request_repaint();
            });
        match spawned {
            Ok(_) => {
                self.notice.clear();
                self.job = Some(Job {
                    receiver,
                    cancel,
                    bytes,
                    export,
                });
            }
            Err(error) => self.notice = format!("Could not start audiobook action: {error}"),
        }
    }
}
fn short_text(text: &str) -> String {
    let mut result: String = text.chars().take(180).collect();
    if text.chars().count() > 180 {
        result.push('…');
    }
    result
}
fn has_audio(item: &Generation) -> bool {
    item.status == "completed"
        && item
            .audio_path
            .as_ref()
            .is_some_and(|p| !p.trim().is_empty())
}
fn segment(id: &str) -> Result<&str, String> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err(
            "The local engine returned an invalid recording or story ID. Refresh the library."
                .into(),
        );
    }
    Ok(id)
}
fn unique_generations(items: &[Clip]) -> bool {
    let mut ids = std::collections::HashSet::new();
    items.iter().all(|item| ids.insert(&item.generation_id))
}
fn reordered(items: &[Clip], from: usize, to: usize) -> Result<Value, String> {
    if from >= items.len() || to >= items.len() || !unique_generations(items) {
        return Err("This clip order cannot be changed safely. Refresh the story.".into());
    }
    let mut ids: Vec<_> = items.iter().map(|i| i.generation_id.clone()).collect();
    ids.swap(from, to);
    Ok(json!({"generation_ids": ids}))
}
fn parsed<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value)
        .map_err(|e| format!("The local engine returned an unexpected response: {e}"))
}
fn library(selected: Option<&str>) -> Result<Reply, String> {
    let stories: Vec<Story> = parsed(crate::voicebox::request_json("GET", "/stories", None)?)?;
    let history = parsed(crate::voicebox::request_json(
        "GET",
        "/history?limit=50&offset=0",
        None,
    )?)?;
    let detail = if let Some(id) = selected.filter(|id| stories.iter().any(|s| s.id == *id)) {
        Some(parsed(crate::voicebox::request_json(
            "GET",
            &format!("/stories/{}", segment(id)?),
            None,
        )?)?)
    } else {
        None
    };
    Ok(Reply::Library {
        stories,
        history,
        detail,
    })
}
fn perform(
    action: Action,
    selected: Option<Detail>,
    cancel: &AtomicBool,
    progress: &AtomicU64,
) -> Result<Reply, String> {
    use crate::voicebox::request_json;
    match action {
        Action::Refresh => library(selected.as_ref().map(|s| s.id.as_str())),
        Action::History(offset) => Ok(Reply::History(
            parsed(request_json(
                "GET",
                &format!("/history?limit={PAGE}&offset={offset}"),
                None,
            )?)?,
            offset,
        )),
        Action::Select(id) => Ok(Reply::Detail(parsed(request_json(
            "GET",
            &format!("/stories/{}", segment(&id)?),
            None,
        )?)?)),
        Action::Create(name) => {
            if name.trim().is_empty() || name.chars().count() > 100 {
                return Err("Enter a story name of 1–100 characters.".into());
            }
            let story: Story = parsed(request_json(
                "POST",
                "/stories",
                Some(&json!({"name":name, "description":null})),
            )?)?;
            library(Some(&story.id))
        }
        Action::Export {
            id,
            name,
            story,
            format,
            chapters,
        } => {
            let endpoint = export_endpoint(&id, story, format, chapters)?;
            export(&endpoint, &name, format, cancel, progress)
        }
        mutation => {
            let story = selected.ok_or("Select a story first.")?;
            let root = format!("/stories/{}", segment(&story.id)?);
            match mutation {
                Action::Add(id) => {
                    segment(&id)?;
                    request_json(
                        "POST",
                        &format!("{root}/items"),
                        Some(&json!({"generation_id":id})),
                    )?;
                }
                Action::Remove(id) => {
                    request_json("DELETE", &format!("{root}/items/{}", segment(&id)?), None)?;
                }
                Action::Reorder(from, to) => {
                    request_json(
                        "PUT",
                        &format!("{root}/items/reorder"),
                        Some(&reordered(&story.items, from, to)?),
                    )?;
                }
                _ => return Err("Unsupported story action.".into()),
            }
            library(Some(&story.id)).map_err(|e| format!("The story changed, but refresh failed: {e}. Refresh the library before editing again."))
        }
    }
}
fn export_endpoint(
    id: &str,
    story: bool,
    format: Format,
    chapters: bool,
) -> Result<String, String> {
    segment(id)?;
    if !story && format == Format::M4b {
        return Err("M4B export requires a story.".into());
    }
    let kind = if story { "stories" } else { "history" };
    let chapters = if story && chapters && format != Format::Wav {
        "auto"
    } else {
        "none"
    };
    Ok(format!(
        "/{kind}/{id}/export-audio?format={}&chapters={chapters}",
        format.extension()
    ))
}
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn scratch(directory: &Path) -> Result<(Scratch, File), String> {
    for _ in 0..20 {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = directory.join(format!(
            ".polymath-audio-{}-{stamp}-{id}.part",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((Scratch(path), file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Cannot create audio staging file: {error}")),
        }
    }
    Err("Could not create a unique audio staging file.".into())
}
fn export(
    endpoint: &str,
    name: &str,
    format: Format,
    cancel: &AtomicBool,
    progress: &AtomicU64,
) -> Result<Reply, String> {
    let base = crate::voicebox::local_base_url()?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(Reply::Cancelled);
    }
    let (download, file) = scratch(&std::env::temp_dir())?;
    drop(file);
    let curl = if cfg!(target_os = "windows") {
        "curl.exe"
    } else {
        "/usr/bin/curl"
    };
    let mut child = Command::new(curl)
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--noproxy",
            "*",
            "--proto",
            "=http",
            "--connect-timeout",
            "2",
            "--max-time",
            "300",
            "--max-filesize",
            &MAX_AUDIO.to_string(),
            "--output",
        ])
        .arg(&download.0)
        .arg(format!("{base}{endpoint}"))
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Cannot start local audio export: {e}"))?;
    let started = Instant::now();
    loop {
        let size = fs::metadata(&download.0).map(|m| m.len()).unwrap_or(0);
        progress.store(size, Ordering::Relaxed);
        let cancelled = cancel.load(Ordering::Relaxed);
        if cancelled || size > MAX_AUDIO || started.elapsed() > Duration::from_secs(305) {
            let _ = child.kill();
            let _ = child.wait();
            return if cancelled {
                Ok(Reply::Cancelled)
            } else {
                Err("Export exceeded the 512 MB or five-minute limit. Split this story into smaller parts.".into())
            };
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut detail = String::new();
                    if let Some(stderr) = child.stderr.take() {
                        let _ = stderr.take(4096).read_to_string(&mut detail);
                    }
                    return Err(format!(
                        "Local audio export failed. Check the story audio and local FFmpeg, then retry. {}",
                        detail.trim()
                    ));
                }
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.to_string());
            }
        }
    }
    let size = fs::metadata(&download.0).map_err(|e| e.to_string())?.len();
    if size == 0 || size > MAX_AUDIO {
        return Err("The exported audio was empty or exceeded 512 MB.".into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Ok(Reply::Cancelled);
    }
    let stem: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(70)
        .collect();
    let stem = if stem.trim().is_empty() {
        "audiobook"
    } else {
        stem.trim()
    };
    let filename = format!("{stem}.{}", format.extension());
    let picker = rfd::AsyncFileDialog::new()
        .set_title("Save audiobook audio")
        .set_file_name(filename)
        .add_filter("Audio", &[format.extension()])
        .save_file();
    let picked = wait_for_picker(picker, cancel).flatten();
    let Some(picked) = picked else {
        return Ok(Reply::Cancelled);
    };
    if cancel.load(Ordering::Relaxed) {
        return Ok(Reply::Cancelled);
    }
    let destination = picked.path();
    if let Err(error) = publish(&download.0, destination, cancel) {
        return if cancel.load(Ordering::Relaxed) {
            Ok(Reply::Cancelled)
        } else {
            Err(error)
        };
    }
    Ok(Reply::Saved(destination.to_path_buf()))
}
// Dropping rfd's async result does not publish a selected path. The platform
// owns its panel until dismissal; cancellation must never hold app shutdown.
fn wait_for_picker<F: Future>(future: F, cancel: &AtomicBool) -> Option<F::Output> {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        if let std::task::Poll::Ready(result) = future.as_mut().poll(&mut context) {
            return Some(result);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
fn publish(source: &Path, destination: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let parent = destination.parent().ok_or("Choose a destination folder.")?;
    let (staged, mut file) = scratch(parent)?;
    let mut input = File::open(source).map_err(|e| e.to_string())?;
    copy_bounded(&mut input, &mut file, cancel, MAX_AUDIO)?;
    file.sync_all()
        .map_err(|e| format!("Could not flush audio: {e}"))?;
    drop(file);
    if cancel.load(Ordering::Relaxed) {
        return Err("Export cancelled before publishing.".into());
    }
    fs::rename(&staged.0, destination).map_err(|e| {
        format!("Could not publish the audio. Choose an unused filename and retry: {e}")
    })
}
fn copy_bounded(
    input: &mut impl Read,
    output: &mut impl Write,
    cancel: &AtomicBool,
    limit: u64,
) -> Result<u64, String> {
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Export cancelled before publishing.".into());
        }
        let count = input.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 {
            return Ok(total);
        }
        total += count as u64;
        if total > limit {
            return Err("The audio exceeds the export size limit.".into());
        }
        output
            .write_all(&buffer[..count])
            .map_err(|e| e.to_string())?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phone_card_names_its_input_and_keeps_library_controls_in_bounds() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        for loaded in [false, true] {
            let mut book = Audiobook {
                loaded,
                ..Default::default()
            };
            if loaded {
                book.stories.push(Story {
                    id: "story".into(),
                    name: "Chapter plan".into(),
                    item_count: 2,
                });
            }
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(360.0, 800.0))
                .build_ui_state(
                    |ui, book: &mut Audiobook| {
                        ui.ctx().data_mut(|data| {
                            data.insert_temp(egui::Id::new("polymath.mobile"), true)
                        });
                        ScrollArea::vertical().show(ui, |ui| book.ui(ui));
                    },
                    book,
                );
            harness.run_steps(3);
            let viewport = harness.ctx.content_rect();
            let field = harness.get_by_role_and_label(Role::TextInput, "New story name");
            assert!(viewport.contains_rect(field.rect()));
            field.click();
            harness.run_steps(2);
            let field = harness.get_by_role_and_label(Role::TextInput, "New story name");
            assert!(
                field.is_focused(),
                "The story name must accept pointer focus"
            );
            field.type_text("A local story");
            harness.run_steps(3);
            assert_eq!(harness.state().name, "A local story");
            let load = if loaded {
                "Refresh library"
            } else {
                "Load local library"
            };
            for label in [load, "Create story"] {
                let rect = harness.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    viewport.contains_rect(rect),
                    "{label} escaped the phone viewport"
                );
            }
            if loaded {
                let rect = harness
                    .get_by_role_and_label(Role::Button, "Chapter plan · 2 clips")
                    .rect();
                assert!(viewport.contains_rect(rect));
            }
            assert!(
                !harness.state().busy(),
                "Rendering or editing a name must not start the local runtime"
            );
        }
    }
    #[test]
    fn history_only_offers_completed_generations_with_audio() {
        let history: History = parsed(json!({"total":4,"items":[
            {"id":"a","text":"a","profile_name":"Voice","status":"completed","audio_path":"audio/a.wav"},
            {"id":"b","text":"b","profile_name":"Voice","status":"failed","audio_path":"audio/b.wav"},
            {"id":"c","text":"c","profile_name":"Voice","status":"completed","audio_path":null},
            {"id":"d","text":"d","profile_name":"Voice","status":"completed","audio_path":""}
        ]})).expect("history");
        let mut book = Audiobook::default();
        book.apply_history(history, 50);
        assert_eq!(book.history.len(), 1);
        assert_eq!(book.history[0].id, "a");
        assert_eq!(book.history_total, 4);
        assert_eq!(book.history_offset, 50);
    }
    #[test]
    fn exports_keep_ids_inside_the_local_api_and_limit_formats() {
        assert!(export_endpoint("../profiles", true, Format::Wav, false).is_err());
        assert!(export_endpoint("id?url=remote", true, Format::Mp3, true).is_err());
        assert!(export_endpoint("id", false, Format::M4b, true).is_err());
        assert_eq!(
            export_endpoint("story-id", true, Format::M4b, true).expect("endpoint"),
            "/stories/story-id/export-audio?format=m4b&chapters=auto"
        );
    }
    #[test]
    fn reorder_uses_generation_ids_and_rejects_duplicate_clips() {
        let clip = |id: &str, generation: &str| Clip {
            id: id.into(),
            generation_id: generation.into(),
            text: String::new(),
            profile_name: String::new(),
            duration: 1.0,
            start_time_ms: 0,
        };
        let mut clips = vec![clip("item-a", "gen-a"), clip("item-b", "gen-b")];
        assert_eq!(
            reordered(&clips, 0, 1).expect("order"),
            json!({"generation_ids":["gen-b","gen-a"]})
        );
        clips.push(clip("duplicate", "gen-a"));
        assert!(reordered(&clips, 0, 1).is_err());
    }
    #[test]
    fn copying_checks_cancellation_and_limit_before_writing() {
        let cancel = AtomicBool::new(false);
        let mut output = Vec::new();
        assert!(copy_bounded(&mut &b"too large"[..], &mut output, &cancel, 3).is_err());
        assert!(output.is_empty());
        cancel.store(true, Ordering::Relaxed);
        assert!(copy_bounded(&mut &b"audio"[..], &mut output, &cancel, 100).is_err());
        assert!(output.is_empty());
    }
    #[test]
    fn cancelled_publish_preserves_an_existing_destination() {
        let (source, mut input) = scratch(&std::env::temp_dir()).expect("source");
        input.write_all(b"new audio").expect("source audio");
        drop(input);
        let (destination, mut previous) = scratch(&std::env::temp_dir()).expect("destination");
        previous
            .write_all(b"previous audio")
            .expect("existing audio");
        drop(previous);
        let cancel = AtomicBool::new(true);
        assert!(publish(&source.0, &destination.0, &cancel).is_err());
        assert_eq!(
            fs::read(&destination.0).expect("preserved destination"),
            b"previous audio"
        );
        assert_eq!(fs::read(&source.0).expect("preserved source"), b"new audio");
        fs::remove_file(&destination.0).expect("empty output path");
        cancel.store(false, Ordering::Relaxed);
        publish(&source.0, &destination.0, &cancel).expect("publish complete audio");
        assert_eq!(
            fs::read(&destination.0).expect("published audio"),
            b"new audio"
        );
    }
    #[test]
    fn cancel_releases_a_picker_that_never_returns() {
        assert!(wait_for_picker(std::future::pending::<()>(), &AtomicBool::new(true)).is_none());
    }
}
