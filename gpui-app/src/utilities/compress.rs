//! Same queue and presentation as the existing Compress workspace.
use super::compression::{self, Preset, ResultFile};
use crate::{
    components::{self, ButtonVariant},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{Context, FontWeight, PathPromptOptions, Render, Window, div, prelude::*};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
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
pub struct CompressView {
    dark: bool,
    items: Vec<Item>,
    preset: Preset,
    folder: Option<PathBuf>,
    busy: bool,
    cancel: Arc<AtomicBool>,
    notice: String,
}
impl CompressView {
    pub fn new(dark: bool) -> Self {
        Self {
            dark,
            items: Vec::new(),
            preset: Preset::Balanced,
            folder: None,
            busy: false,
            cancel: Arc::new(AtomicBool::new(false)),
            notice: String::new(),
        }
    }
    pub fn has_running(&self) -> bool {
        self.busy
    }
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.cancel();
            self.notice = "Stopping compression…".into();
            cx.notify();
        }
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            cx.notify();
        }
    }
    pub fn add(&mut self, path: PathBuf) -> Result<(), String> {
        if self.busy {
            return Err("Wait for the current compression to finish".into());
        }
        let file = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !file.file_type().is_file() || compression::kind(&path).is_none() {
            return Err("Choose a supported regular local file".into());
        }
        if !self.items.iter().any(|i| i.path == path) {
            self.items.push(Item {
                path,
                size: file.len(),
                status: Status::Ready,
            });
        }
        Ok(())
    }
    fn choose(&mut self, folder: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: !folder,
            prompt: Some(
                if folder {
                    "Save copies here"
                } else {
                    "Add files"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                let _ = this.update(cx, |this, cx| {
                    if folder {
                        this.folder = paths.into_iter().next();
                    } else {
                        let mut errors = Vec::new();
                        for path in paths {
                            if let Err(e) = this.add(path) {
                                errors.push(e);
                            }
                        }
                        this.notice = errors.join("\n");
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
    fn start(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let paths = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| matches!(i.status, Status::Ready | Status::Failed(_)))
            .map(|(i, item)| (i, item.path.clone()))
            .collect::<Vec<_>>();
        if paths.is_empty() {
            self.notice = "Add a file, or clear finished results before running again.".into();
            cx.notify();
            return;
        }
        self.busy = true;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let folder = self.folder.clone();
        let preset = self.preset;
        let (tx, rx) = mpsc::channel();
        cx.background_executor()
            .spawn(async move {
                for (index, path) in paths {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = tx.send(Event::Started(index));
                    let result = compression::compress(&path, folder.as_deref(), preset, &cancel);
                    let _ = tx.send(Event::Finished(index, result));
                }
                let _ = tx.send(Event::Complete);
            })
            .detach();
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(std::time::Duration::from_millis(100)).await;
                let mut events = Vec::new();
                while let Ok(event) = rx.try_recv() {
                    events.push(event);
                }
                let result = this.update(cx, |this, cx| {
                    for event in events {
                        match event {
                            Event::Started(i) => {
                                if let Some(item) = this.items.get_mut(i) {
                                    item.status = Status::Working;
                                }
                            }
                            Event::Finished(i, result) => {
                                if let Some(item) = this.items.get_mut(i) {
                                    item.status = match result {
                                        Ok(file) => Status::Done(file),
                                        Err(e) => Status::Failed(e),
                                    };
                                }
                            }
                            Event::Complete => this.busy = false,
                        }
                    }
                    cx.notify();
                    this.busy
                });
                if !matches!(result, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }
}
impl Drop for CompressView {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Render for CompressView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Compress);
        let small = |text: &'static str| {
            div()
                .text_size(scaled(10.0))
                .text_color(p.muted)
                .child(text)
        };
        let mut content=components::column().gap(scaled(0.0)).px(scaled(30.0)).py(scaled(24.0)).bg(p.canvas).text_color(p.ink)
            .child(div().text_size(scaled(10.0)).text_color(p.accent).child("FILE UTILITIES  /  COMPRESS"))
            .child(components::row().mt(scaled(7.0)).justify_between().flex_wrap()
                .child(components::column().gap(scaled(7.0)).child(div().text_size(scaled(30.0)).font_weight(FontWeight::SEMIBOLD).child("Compress files")).child(div().text_color(p.muted).child("Compress several files in one pass. Every result is a separate copy.")))
                .child(components::button("compress-add","+  Add files",p,ButtonVariant::Primary).rounded(scaled(2.0)).min_w(scaled(125.0)).on_click(cx.listener(|this,_,_,cx|this.choose(false,cx)))));
        let mut quality = components::row().flex_wrap().child(small("QUALITY"));
        for (index, preset) in Preset::ALL.into_iter().enumerate() {
            quality = quality.child(
                components::button(
                    ("compress-quality", index),
                    preset.label(),
                    p,
                    ButtonVariant::Secondary,
                )
                .rounded(scaled(2.0))
                .h(scaled(30.0))
                .bg(if self.preset == preset {
                    if self.dark {
                        gpui::rgb(0x263b3e).into()
                    } else {
                        gpui::rgb(0xe1eff1).into()
                    }
                } else {
                    p.surface
                })
                .border_color(if self.preset == preset {
                    p.accent
                } else {
                    p.line
                })
                .text_color(if self.preset == preset {
                    p.accent
                } else {
                    p.ink
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.busy {
                        this.preset = preset;
                        cx.notify();
                    }
                })),
            );
        }
        quality = quality
            .child(
                div()
                    .h(scaled(30.0))
                    .w(scaled(1.0))
                    .mx(scaled(5.0))
                    .bg(p.line),
            )
            .child(small("SAVE COPIES"))
            .child(
                components::button(
                    "compress-folder",
                    if self.folder.is_some() {
                        "Chosen folder…"
                    } else {
                        "Beside originals…"
                    },
                    p,
                    ButtonVariant::Secondary,
                )
                .rounded(scaled(2.0))
                .h(scaled(30.0))
                .on_click(cx.listener(|this, _, _, cx| this.choose(true, cx))),
            );
        if self.folder.is_some() {
            quality = quality.child(
                components::button("compress-folder-reset", "Reset", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.busy {
                            this.folder = None;
                            cx.notify();
                        }
                    })),
            );
        }
        content = content.child(
            components::surface(p)
                .mt(scaled(23.0))
                .p(scaled(16.0))
                .gap(scaled(8.0))
                .child(quality)
                .child(div().text_size(scaled(11.5)).text_color(p.muted).child(
                    match self.preset {
                        Preset::High => "Keep more detail · larger output",
                        Preset::Balanced => "A good balance of size and quality for sharing",
                        Preset::Small => "Prioritize the smallest practical file",
                    },
                )),
        );
        if !self.items.is_empty() {
            content = content.child(
                components::row()
                    .mt(scaled(13.0))
                    .child(
                        components::button(
                            "compress-run",
                            if self.busy {
                                "Cancel compression"
                            } else {
                                "Compress queued files"
                            },
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.busy {
                                this.cancel.store(true, Ordering::Relaxed);
                            } else {
                                this.start(cx);
                            }
                        })),
                    )
                    .child(
                        components::button(
                            "compress-clear",
                            "Clear list",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.busy {
                                this.items.clear();
                                this.notice.clear();
                                cx.notify();
                            }
                        })),
                    ),
            );
        }
        if !self.notice.is_empty() {
            content = content.child(
                div()
                    .mt(scaled(8.0))
                    .text_color(p.muted)
                    .child(self.notice.clone()),
            );
        }
        content = content.child(
            components::row()
                .mt(scaled(21.0))
                .mb(scaled(9.0))
                .child(
                    div()
                        .text_size(scaled(19.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child("Your files"),
                )
                .when(!self.items.is_empty(), |row| {
                    row.child(format!(
                        "{} files  ·  {} original",
                        self.items.len(),
                        size(self.items.iter().map(|i| i.size).sum())
                    ))
                }),
        );
        if self.items.is_empty() {
            content = content.child(
                components::surface(p)
                    .p(scaled(24.0))
                    .gap(scaled(5.0))
                    .child(
                        div()
                            .text_size(scaled(17.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Build a compression queue"),
                    )
                    .child(div().text_color(p.muted).child(
                        "Add PDFs, Office files, images, audio or video with the button above.",
                    )),
            );
        } else {
            let mut list = components::surface(p).p(scaled(12.0));
            for (index, item) in self.items.iter().enumerate() {
                let name = item
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let label = match &item.status {
                    Status::Ready => "Ready".into(),
                    Status::Working => "Compressing".into(),
                    Status::Done(file) => format!(
                        "{} · {:.0}% smaller ↗",
                        size(file.after),
                        100.0 * (1.0 - file.after as f64 / file.before.max(1) as f64)
                    ),
                    Status::Failed(_) => "Needs attention".into(),
                };
                let result_path = match &item.status {
                    Status::Done(file) => Some(file.path.clone()),
                    _ => None,
                };
                let status = if let Some(path) = result_path {
                    components::button(("compress-result", index), label, p, ButtonVariant::Ghost)
                        .on_click(move |_, _, cx| cx.reveal_path(&path))
                        .into_any_element()
                } else {
                    div().child(label).into_any_element()
                };
                list = list.child(
                    components::row()
                        .justify_between()
                        .child(
                            components::column().gap(scaled(3.0)).child(name).child(
                                div()
                                    .text_color(p.muted)
                                    .text_size(scaled(11.0))
                                    .child(format!(
                                        "{} · {}",
                                        compression::kind(&item.path).map_or("File", |k| k.label()),
                                        size(item.size)
                                    )),
                            ),
                        )
                        .child(
                            components::row().child(status).child(
                                components::button(
                                    ("compress-remove", index),
                                    "×",
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if !this.busy && index < this.items.len() {
                                            this.items.remove(index);
                                            cx.notify();
                                        }
                                    },
                                )),
                            ),
                        ),
                );
                if let Status::Failed(error) = &item.status {
                    list = list.child(div().text_color(p.muted).child(error.clone()));
                }
            }
            content = content.child(list);
        }
        content=content.child(div().mt(scaled(15.0)).text_size(scaled(11.5)).text_color(p.muted).child("Originals are kept. Polymath saves a separate copy only when it can make the file smaller."));
        div()
            .id("compress-workspace")
            .size_full()
            .overflow_y_scroll()
            .bg(p.canvas)
            .child(content)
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
