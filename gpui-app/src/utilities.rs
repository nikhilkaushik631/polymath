//! Local utility adapters. Run open/extract/compress on a bounded background worker.
//! Archive extraction preserves the stable app's path, link and duplicate exclusions.
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[path = "../../src/compress_engine.rs"]
pub mod compression;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    relative: Option<PathBuf>,
    pub directory: bool,
    pub regular: bool,
}
impl Entry {
    pub fn extractable(&self) -> bool {
        self.relative.is_some() && (self.directory || self.regular)
    }
}
#[derive(Debug)]
pub enum Progress {
    Item(usize, usize),
}
#[derive(Clone, Debug)]
pub struct Archive {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
}
impl Archive {
    pub fn open(path: &Path) -> Result<Self, String> {
        if !path.is_file() {
            return Err("Choose an existing archive.".into());
        }
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        let entries = list_entries(&path)?;
        Ok(Self { path, entries })
    }
    /// Empty selection explicitly means all safe entries.
    pub fn selected(&self, indices: &[usize]) -> Vec<Entry> {
        let folders: Vec<_> = indices
            .iter()
            .filter_map(|i| self.entries.get(*i))
            .filter(|e| e.directory && e.extractable())
            .filter_map(|e| e.relative.as_ref())
            .collect();
        self.entries
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                e.extractable()
                    && (indices.is_empty()
                        || indices.contains(i)
                        || e.relative
                            .as_ref()
                            .is_some_and(|p| folders.iter().any(|f| p.starts_with(f))))
            })
            .map(|(_, e)| e.clone())
            .collect()
    }
    pub fn extract(
        &self,
        destination: &Path,
        indices: &[usize],
        cancel: &AtomicBool,
        progress: &mpsc::Sender<Progress>,
    ) -> Result<PathBuf, String> {
        if !destination.is_dir() {
            return Err("Choose an existing destination folder.".into());
        }
        let entries = self.selected(indices);
        if entries.is_empty() {
            return Err("No safe files are selected.".into());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Extraction cancelled.".into());
        }
        extract_entries(&self.path, destination, &entries, cancel, progress)
    }
}

fn listing_output(archive: &Path, mode: &str) -> Result<Vec<u8>, String> {
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let mut child = Command::new("/usr/bin/bsdtar")
        .arg(mode)
        .arg(archive)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not run macOS archive reader: {error}"))?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Archive reader did not return a listing.".into());
    };
    let mut bytes = Vec::new();
    if let Err(error) = stdout.take(MAX_BYTES + 1).read_to_end(&mut bytes) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("Could not read archive listing: {error}"));
    }
    if bytes.len() as u64 > MAX_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Archive has too many entries to list.".into());
    }
    let status = child
        .wait()
        .map_err(|error| format!("Archive reader stopped: {error}"))?;
    if !status.success() {
        return Err("This archive is damaged, password protected, or unsupported.".into());
    }
    Ok(bytes)
}

fn list_entries(archive: &Path) -> Result<Vec<Entry>, String> {
    let list = listing_output(archive, "-tf")?;
    let verbose = listing_output(archive, "-tvf")?;
    let names =
        String::from_utf8(list).map_err(|_| "Archive has names that are not UTF-8.".to_owned())?;
    let types = String::from_utf8(verbose)
        .map_err(|_| "Archive entry details are not UTF-8.".to_owned())?;
    let names: Vec<_> = names.lines().collect();
    let types: Vec<_> = types.lines().collect();
    if names.len() != types.len() || names.len() > 20_000 {
        return Err("Archive has too many entries or an unsupported listing.".into());
    }
    let mut entries: Vec<Entry> = names
        .into_iter()
        .zip(types)
        .map(|(name, detail)| {
            let kind = detail.chars().next().unwrap_or('?');
            Entry {
                name: name.to_owned(),
                relative: safe_relative(name),
                directory: kind == 'd' || name.ends_with('/'),
                regular: kind == '-',
            }
        })
        .collect();
    let mut seen = HashSet::new();
    let mut duplicates = HashSet::new();
    for entry in &entries {
        if let Some(path) = &entry.relative
            && !seen.insert(path.clone())
        {
            duplicates.insert(path.clone());
        }
    }
    for entry in &mut entries {
        if entry
            .relative
            .as_ref()
            .is_some_and(|path| duplicates.contains(path))
        {
            entry.relative = None;
        }
    }
    Ok(entries)
}

fn safe_relative(name: &str) -> Option<PathBuf> {
    if name.is_empty()
        || name.chars().any(char::is_control)
        || name.contains(['*', '?', '[', ']', '\\', ':'])
    {
        return None;
    }
    let mut result = PathBuf::new();
    for component in Path::new(name).components() {
        match component {
            Component::Normal(part) => result.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!result.as_os_str().is_empty()).then_some(result)
}

fn extract_entries(
    archive: &Path,
    destination: &Path,
    entries: &[Entry],
    cancel: &AtomicBool,
    progress: &mpsc::Sender<Progress>,
) -> Result<PathBuf, String> {
    let stem = archive
        .file_stem()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("Archive");
    let mut output = None;
    for number in 1..=1000 {
        let name = if number == 1 {
            format!("{stem} extracted")
        } else {
            format!("{stem} extracted {number}")
        };
        let path = destination.join(name);
        match fs::create_dir(&path) {
            Ok(()) => {
                output = Some(path);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("Could not create extraction folder: {error}")),
        }
    }
    let root = output.ok_or_else(|| "Could not find a free extraction folder name.".to_owned())?;
    let mut total_bytes = 0u64;
    for (index, entry) in entries.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(format!(
                "Extraction cancelled. Partial files remain in {}",
                root.display()
            ));
        }
        let relative = entry
            .relative
            .as_ref()
            .ok_or_else(|| "An unsafe archive path was selected.".to_owned())?;
        let target = root.join(relative);
        if entry.directory {
            fs::create_dir_all(&target).map_err(|error| {
                format!("Could not create folder {}: {error}", target.display())
            })?;
        } else if entry.regular {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    format!("Could not create folder {}: {error}", parent.display())
                })?;
            }
            let mut child = Command::new("/usr/bin/bsdtar")
                .arg("-xOf")
                .arg(archive)
                .arg("--")
                .arg(&entry.name)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|error| format!("Could not extract {}: {error}", entry.name))?;
            let Some(mut stdout) = child.stdout.take() else {
                return Err("Extractor did not return file data.".into());
            };
            let mut file = match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
            {
                Ok(file) => file,
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("Could not create {}: {error}", target.display()));
                }
            };
            let result = (|| -> Result<(), String> {
                let mut buffer = [0u8; 64 * 1024];
                let mut file_bytes = 0u64;
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        let _ = child.kill();
                        return Err("Extraction cancelled.".into());
                    }
                    let count = stdout
                        .read(&mut buffer)
                        .map_err(|error| error.to_string())?;
                    if count == 0 {
                        break;
                    }
                    file_bytes += count as u64;
                    total_bytes += count as u64;
                    if file_bytes > 2 * 1024 * 1024 * 1024 || total_bytes > 8 * 1024 * 1024 * 1024 {
                        return Err("Archive exceeds the extraction size limit (2 GiB per file, 8 GiB total).".into());
                    }
                    file.write_all(&buffer[..count])
                        .map_err(|error| error.to_string())?;
                }
                let status = child.wait().map_err(|error| error.to_string())?;
                if !status.success() {
                    return Err(format!(
                        "Could not extract {}. The archive may be damaged or password protected.",
                        entry.name
                    ));
                }
                Ok(())
            })();
            if let Err(error) = result {
                let _ = child.kill();
                let _ = child.wait();
                drop(file);
                let _ = fs::remove_file(&target);
                return Err(format!(
                    "{error} Partial files remain in {}",
                    root.display()
                ));
            }
        }
        let _ = progress.send(Progress::Item(index + 1, entries.len()));
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_expands_folders_and_excludes_links() {
        let archive = Archive {
            path: PathBuf::from("fixture.zip"),
            entries: vec![
                Entry {
                    name: "folder/".into(),
                    relative: safe_relative("folder/"),
                    directory: true,
                    regular: false,
                },
                Entry {
                    name: "folder/a.txt".into(),
                    relative: safe_relative("folder/a.txt"),
                    directory: false,
                    regular: true,
                },
                Entry {
                    name: "folder/link".into(),
                    relative: safe_relative("folder/link"),
                    directory: false,
                    regular: false,
                },
                Entry {
                    name: "other.txt".into(),
                    relative: safe_relative("other.txt"),
                    directory: false,
                    regular: true,
                },
            ],
        };
        assert_eq!(archive.selected(&[0]).len(), 2);
        assert_eq!(archive.selected(&[]).len(), 3);
        assert!(archive.selected(&[2]).is_empty());
        assert!(archive.selected(&[99]).is_empty());
    }

    #[test]
    fn rejects_traversal_and_archive_globs() {
        for path in ["../bad", "/absolute", "a/../../bad", "a*.txt", "a\\bad", ""] {
            assert!(safe_relative(path).is_none(), "{path}");
        }
        assert_eq!(safe_relative("./a/b.txt"), Some(PathBuf::from("a/b.txt")));
    }

    #[test]
    fn lists_and_extracts_nested_zip_to_a_new_folder() {
        let root = std::env::temp_dir().join(format!(
            "polymath-archive-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos()),
        ));
        let source = root.join("source");
        let nested = source.join("nested");
        assert!(fs::create_dir_all(&nested).is_ok());
        assert!(fs::write(nested.join("note.txt"), b"from archive").is_ok());
        let archive = root.join("sample.zip");
        let status = Command::new("/usr/bin/zip")
            .current_dir(&source)
            .arg("-qr")
            .arg(&archive)
            .arg("nested")
            .status();
        assert!(status.is_ok_and(|status| status.success()));
        let entries = list_entries(&archive);
        assert!(entries.is_ok());
        let entries = entries.unwrap_or_default();
        assert!(
            entries
                .iter()
                .any(|entry| entry.name == "nested/note.txt" && entry.extractable())
        );
        let (tx, _) = mpsc::channel();
        let output = extract_entries(&archive, &root, &entries, &AtomicBool::new(false), &tx);
        assert!(output.is_ok());
        let content = output
            .ok()
            .and_then(|folder| fs::read(folder.join("nested/note.txt")).ok());
        assert_eq!(content.as_deref(), Some(b"from archive".as_slice()));
        let _ = fs::remove_dir_all(root);
    }
}

use crate::{
    components::{self, ButtonVariant},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{Context, PathPromptOptions, Render, Window, div, prelude::*, uniform_list};
use std::sync::Arc;

pub struct ArchiveView {
    archive: Arc<Archive>,
    selected: HashSet<usize>,
    query: Option<gpui::Entity<crate::editors::input::TextInput>>,
    visible: Vec<usize>,
    dark: bool,
    notice: String,
    busy: bool,
    cancel: Arc<AtomicBool>,
}
impl ArchiveView {
    /// Load Archive::open on a worker before mounting this view.
    pub fn new(archive: Archive, dark: bool) -> Self {
        let visible = (0..archive.entries.len()).collect();
        Self {
            archive: Arc::new(archive),
            query: None,
            visible,
            selected: HashSet::new(),
            dark,
            notice: String::new(),
            busy: false,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            if let Some(query) = &self.query {
                query.update(cx, |input, cx| input.set_dark(dark, cx));
            }
            cx.notify();
        }
    }
    fn choose_destination(&mut self, all: bool, cx: &mut Context<Self>) {
        if !all && self.selected.is_empty() {
            return;
        }
        if self.busy {
            return;
        }
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Extract here".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                if let Some(destination) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| this.extract(destination, all, cx));
                }
            }
        })
        .detach();
    }
    fn extract(&mut self, destination: PathBuf, all: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.notice = "Extracting…".into();
        self.cancel = Arc::new(AtomicBool::new(false));
        let archive = self.archive.clone();
        let selected: Vec<_> = if all {
            Vec::new()
        } else {
            self.selected.iter().copied().collect()
        };
        let cancel = self.cancel.clone();
        let (tx, rx) = mpsc::channel();
        let task = cx
            .background_executor()
            .spawn(async move { archive.extract(&destination, &selected, &cancel, &tx) });
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(100)).await;
                let mut current = None;
                while let Ok(Progress::Item(done, total)) = rx.try_recv() {
                    current = Some((done, total));
                }
                let result = this.update(cx, |this, cx| {
                    if let Some((done, total)) = current {
                        this.notice = format!("Extracting {done} of {total}");
                        cx.notify();
                    }
                    this.busy
                });
                if !matches!(result, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.notice = match result {
                    Ok(path) => format!("Extracted to {}", path.display()),
                    Err(error) => error,
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
impl Drop for ArchiveView {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Render for ArchiveView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        if self.query.is_none() {
            let dark = self.dark;
            let query = cx.new(|cx| crate::editors::input::TextInput::new("", dark, cx));
            cx.subscribe(
                &query,
                |this, input, _: &crate::editors::input::Changed, cx| {
                    let query = input.read(cx).text().to_lowercase();
                    this.visible = this
                        .archive
                        .entries
                        .iter()
                        .enumerate()
                        .filter(|(_, entry)| entry.name.to_lowercase().contains(&query))
                        .map(|(index, _)| index)
                        .collect();
                    cx.notify();
                },
            )
            .detach();
            self.query = Some(query);
        }
        let selected_count = if self.selected.is_empty() {
            0
        } else {
            self.archive
                .selected(&self.selected.iter().copied().collect::<Vec<_>>())
                .len()
        };
        components::column()
            .size_full()
            .p(scaled(20.0))
            .bg(p.canvas)
            .text_color(p.ink)
            .child(
                components::row()
                    .flex_wrap()
                    .child(format!(
                        "{} entries · {} selected",
                        self.archive.entries.len(),
                        self.selected.len()
                    ))
                    .child(
                        components::button(
                            "archive-extract",
                            "Extract all…",
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.choose_destination(true, cx))),
                    )
                    .child(
                        components::button(
                            "archive-extract-selected",
                            format!("Extract selected ({selected_count})…"),
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.choose_destination(false, cx))),
                    )
                    .child(
                        components::button("archive-cancel", "Cancel", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, _| {
                                this.cancel.store(true, Ordering::Relaxed)
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(scaled(11.5))
                    .text_color(p.muted)
                    .child("Search archive"),
            )
            .children(self.query.clone())
            .child(self.notice.clone())
            .child(
                uniform_list(
                    "archive-entries",
                    self.visible.len(),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|visible_index| {
                                let index = this.visible[visible_index];
                                let entry = &this.archive.entries[index];
                                let usable = entry.extractable();
                                let label = format!(
                                    "{} {}{}",
                                    if this.selected.contains(&index) {
                                        "✓"
                                    } else {
                                        "·"
                                    },
                                    entry.name,
                                    if usable { "" } else { " (excluded)" }
                                );
                                div()
                                    .id(index)
                                    .h(scaled(34.0))
                                    .px(scaled(10.0))
                                    .flex()
                                    .items_center()
                                    .bg(if this.selected.contains(&index) {
                                        p.hover
                                    } else {
                                        p.surface
                                    })
                                    .text_color(if usable { p.ink } else { p.muted })
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if usable && !this.busy {
                                            if !this.selected.remove(&index) {
                                                this.selected.insert(index);
                                            }
                                            cx.notify();
                                        }
                                    }))
                            })
                            .collect()
                    }),
                )
                .flex_1()
                .w_full(),
            )
    }
}

mod compress;
pub use compress::CompressView;

/// Video timeline and existing export/preview pipeline.
pub mod video;

pub mod services;

pub mod clipboard;
