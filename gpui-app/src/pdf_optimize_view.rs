//! Original PDF Optimizer tabs, copy-only asynchronous jobs, progress and cancellation.
use super::*;
use gpui::{AnyElement, App};
use pdfcraft_engine::{
    Hidden,
    optimize::{Compression, QUALITIES, Settings, SpaceUse},
    optimizer::OptimizeStage,
};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Images,
    Objects,
    UserData,
    CleanUp,
}
struct CopyOutput {
    bytes: Arc<Vec<u8>>,
    name: String,
    before: usize,
    detail: String,
}
pub(super) struct Optimizer {
    focus: FocusHandle,
    focus_pending: bool,
    tab: Tab,
    settings: Settings,
    discard: Vec<Hidden>,
    inputs: [Entity<TextInput>; 4],
    audit: Option<Vec<SpaceUse>>,
    error: Option<String>,
    stage: Arc<Mutex<OptimizeStage>>,
    cancel: Arc<AtomicBool>,
    output: Option<CopyOutput>,
}
impl Optimizer {
    fn new(dark: bool, cx: &mut Context<PdfView>) -> Self {
        Self {
            focus: cx.focus_handle(),
            focus_pending: true,
            tab: Tab::Images,
            settings: Settings::default(),
            discard: vec![],
            inputs: ["150", "225", "150", "225"]
                .map(|text| cx.new(|cx| TextInput::new(text, dark, cx))),
            audit: None,
            error: None,
            stage: Arc::default(),
            cancel: Arc::new(AtomicBool::new(false)),
            output: None,
        }
    }
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        if self.focus_pending {
            window.focus(&self.focus);
            self.focus_pending = false;
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        for input in &self.inputs {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    pub(super) fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    fn settings(&self, cx: &App) -> Result<Settings, String> {
        let mut settings = self.settings.clone();
        for (index, image) in [&mut settings.color, &mut settings.gray]
            .into_iter()
            .enumerate()
        {
            if !image.downsample {
                continue;
            }
            let parse = |i: usize| {
                self.inputs[i]
                    .read(cx)
                    .text()
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite() && (9.0..=2400.0).contains(value))
                    .ok_or_else(|| "Enter a resolution between 9 and 2400 ppi".to_owned())
            };
            image.target_ppi = parse(index * 2)?;
            image.above_ppi = parse(index * 2 + 1)?.max(image.target_ppi);
        }
        Ok(settings)
    }
}
impl PdfView {
    pub(super) fn open_optimizer(&mut self, reduce: bool, cx: &mut Context<Self>) {
        if self.busy || self.field_dirty {
            self.notice = Some("Finish the current operation and apply form changes first".into());
            cx.notify();
            return;
        }
        self.optimizer = Some(Optimizer::new(self.dark, cx));
        self.advanced_dialog = None;
        if reduce {
            self.run_optimizer(true, cx);
        }
        cx.notify();
    }
    fn run_optimizer(&mut self, reduce: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(draft) = &mut self.optimizer else {
            return;
        };
        let settings = match draft.settings(cx) {
            Ok(settings) => settings,
            Err(error) => {
                draft.error = Some(error);
                cx.notify();
                return;
            }
        };
        let discard = draft.discard.clone();
        draft.focus_pending = true;
        draft.error = None;
        draft.cancel.store(false, Ordering::Relaxed);
        let cancel = draft.cancel.clone();
        let stage = draft.stage.clone();
        let session = self.session.clone();
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        let finished = Arc::new(AtomicBool::new(false));
        let done = finished.clone();
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            while !done.load(Ordering::Relaxed) {
                executor.timer(Duration::from_millis(100)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        let task = cx.background_executor().spawn(async move {
            let result = (|| {
                let (job, name, before) = session
                    .lock()
                    .map_err(|_| "The PDF session could not be accessed".to_owned())?
                    .optimization_job(&settings, &discard)?;
                let (bytes, report) = job
                    .run(|current| {
                        if let Ok(mut value) = stage.lock() {
                            *value = current;
                        }
                        !cancel.load(Ordering::Relaxed)
                    })
                    .map_err(|error| error.to_string())?;
                if bytes.len() as u64 > crate::pdf::MAX_PDF_BYTES {
                    return Err("The optimized copy exceeds the 128 MB output limit".into());
                }
                let stem = std::path::Path::new(&name)
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy();
                let images = report.optimize.images_resampled + report.optimize.images_recompressed;
                let discarded: usize = report.discarded.iter().map(|(_, count)| count).sum();
                Ok::<_, String>(CopyOutput {
                    bytes,
                    name: format!(
                        "{stem} ({}).pdf",
                        if reduce { "reduced" } else { "optimized" }
                    ),
                    before,
                    detail: format!("{images} images optimized; {discarded} items discarded"),
                })
            })();
            finished.store(true, Ordering::Relaxed);
            result
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if let Some(draft) = &mut this.optimizer {
                    match result {
                        Ok(output) => draft.output = Some(output),
                        Err(error) => {
                            draft.error = Some(if draft.cancel.load(Ordering::Relaxed) {
                                "Optimization cancelled; no copy was saved".into()
                            } else {
                                error
                            })
                        }
                    }
                }
                cx.emit(Changed);
                cx.notify();
                if this
                    .optimizer
                    .as_ref()
                    .is_some_and(|draft| draft.output.is_some())
                {
                    this.save_optimizer(cx);
                }
                if this.pending {
                    this.load_page(cx);
                }
            });
        })
        .detach();
    }
    fn save_optimizer(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(output) = self
            .optimizer
            .as_ref()
            .and_then(|draft| draft.output.as_ref())
        else {
            return;
        };
        let bytes = output.bytes.clone();
        let before = output.before;
        let detail = output.detail.clone();
        let directory = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let receiver = cx.prompt_for_new_path(&directory, Some(&output.name));
        // Retain the finished copy if the picker is cancelled or writing fails.
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        cx.spawn(async move |this,cx|{
            let chosen=receiver.await;
            let result=match chosen {
                Ok(Ok(Some(path)))=>{
                    let destination=path.display().to_string();
                    let after=bytes.len();
                    let result=cx.background_executor().spawn(async move {PdfDocument::save_optimized_copy(&path,&bytes)}).await;
                    result.map(|()|Some(format!("Saved {destination}: {before} → {after} bytes ({:.0}% smaller); {detail}",100.0*(1.0-after as f64/before.max(1) as f64))))
                }
                Ok(Err(error))=>Err(error.to_string()),
                _=>Ok(None),
            };
            let _=this.update(cx,|this,cx|{
                this.busy=false;
                match result {
                    Ok(Some(notice))=>{this.optimizer=None;this.notice=Some(notice);this.advanced_focus=true;}
                    Ok(None)=>{},
                    Err(error)=>if let Some(draft)=&mut this.optimizer{draft.error=Some(error)},
                }
                cx.emit(Changed);cx.notify();
            });
        }).detach();
    }
    fn optimizer_audit(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.emit(Changed);
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            session
                .lock()
                .map(|doc| doc.space_audit())
                .map_err(|_| "The PDF session could not be accessed".to_owned())
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if let Some(draft) = &mut this.optimizer {
                    match result {
                        Ok(rows) => draft.audit = Some(rows),
                        Err(error) => draft.error = Some(error),
                    }
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn optimizer_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(draft) = &self.optimizer else {
            return div().into_any_element();
        };
        let p = self.palette();
        let mut body = div()
            .id("pdf-optimizer-body")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll()
            .gap(scaled(10.));
        let mut actions = div().flex().flex_wrap().justify_end().gap(scaled(8.));
        if self.busy {
            let stage = draft.stage.lock().map(|v| *v).unwrap_or_default();
            let label = if draft.output.is_some() {
                "Saving the optimized copy…".into()
            } else if draft.cancel.load(Ordering::Relaxed) {
                "Cancelling…".into()
            } else {
                stage_label(stage)
            };
            body = body.child(label).child(
                div().h(scaled(5.)).w_full().bg(p.line).child(
                    div()
                        .h_full()
                        .w(gpui::relative(stage.fraction()))
                        .bg(p.accent),
                ),
            );
            if draft.output.is_none() && !draft.cancel.load(Ordering::Relaxed) {
                actions = actions.child(
                    ui::button("optimize-cancel-run", "Cancel", p, ButtonVariant::Secondary)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(draft) = &this.optimizer {
                                draft.cancel();
                            }
                            cx.notify();
                        })),
                );
            }
        } else if let Some(rows) = &draft.audit {
            body = body.child("Space Audit");
            for row in rows.iter().filter(|row| row.bytes > 0) {
                body = body.child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(scaled(12.))
                        .child(row.category.label())
                        .child(format!("{} bytes   {:.2}%", row.bytes, row.percent)),
                );
            }
            body = body.child(format!(
                "Total: {} bytes",
                rows.iter().map(|row| row.bytes).sum::<u64>()
            ));
            actions = actions.child(
                ui::button("optimize-audit-close", "OK", p, ButtonVariant::Primary).on_click(
                    cx.listener(|this, _, _, cx| {
                        if let Some(draft) = &mut this.optimizer {
                            draft.audit = None;
                        }
                        cx.notify();
                    }),
                ),
            );
        } else {
            if let Some(output) = &draft.output {
                body = body
                    .child(format!("{} → {} bytes", output.before, output.bytes.len()))
                    .child(output.detail.clone())
                    .child(ui::caption(
                        "The original document is unchanged. Save this copy to a new destination.",
                        p,
                    ));
            } else {
                let mut tabs = div().flex().flex_wrap().gap(scaled(4.));
                for (tab, label) in [
                    (Tab::Images, "Images"),
                    (Tab::Objects, "Discard Objects"),
                    (Tab::UserData, "Discard User Data"),
                    (Tab::CleanUp, "Clean Up"),
                ] {
                    tabs = tabs.child(
                        ui::button(
                            SharedString::from(format!("optimize-tab-{label}")),
                            label,
                            p,
                            if draft.tab == tab {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(draft) = &mut this.optimizer {
                                draft.tab = tab;
                            }
                            cx.notify();
                        })),
                    );
                }
                body = body.child(tabs);
                match draft.tab {
                    Tab::Images => {
                        for (index, label, image) in [
                            (0, "Color Images", draft.settings.color),
                            (1, "Grayscale Images", draft.settings.gray),
                        ] {
                            body = body
                                .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(label))
                                .child(self.optimizer_toggle(
                                    if index == 0 { "color" } else { "gray" },
                                    "Bicubic downsampling",
                                    image.downsample,
                                    cx,
                                ));
                            if image.downsample {
                                body = body.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(scaled(8.))
                                        .child(
                                            div()
                                                .w(scaled(150.))
                                                .child(ui::caption("To (ppi)", p))
                                                .child(draft.inputs[index * 2].clone()),
                                        )
                                        .child(
                                            div()
                                                .w(scaled(150.))
                                                .child(ui::caption("For images above (ppi)", p))
                                                .child(draft.inputs[index * 2 + 1].clone()),
                                        ),
                                );
                            }
                            let mut choices = div()
                                .flex()
                                .flex_wrap()
                                .gap(scaled(4.))
                                .child(ui::caption("Compression", p));
                            for (value, label) in [
                                (Compression::Jpeg(60), "JPEG"),
                                (Compression::Flate, "ZIP"),
                                (Compression::Retain, "Retain existing"),
                            ] {
                                let selected = std::mem::discriminant(&image.compression)
                                    == std::mem::discriminant(&value);
                                choices = choices.child(
                                    ui::button(
                                        SharedString::from(format!(
                                            "optimize-compression-{index}-{label}"
                                        )),
                                        label,
                                        p,
                                        if selected {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(draft) = &mut this.optimizer {
                                                let image = if index == 0 {
                                                    &mut draft.settings.color
                                                } else {
                                                    &mut draft.settings.gray
                                                };
                                                image.compression = value;
                                            }
                                            cx.notify();
                                        },
                                    )),
                                );
                            }
                            body = body.child(choices);
                            if let Compression::Jpeg(current) = image.compression {
                                let mut quality = div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(scaled(4.))
                                    .child(ui::caption("Quality", p));
                                for (label, value) in QUALITIES {
                                    quality = quality.child(
                                        ui::button(
                                            SharedString::from(format!(
                                                "optimize-quality-{index}-{value}"
                                            )),
                                            label,
                                            p,
                                            if current == value {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                if let Some(draft) = &mut this.optimizer {
                                                    let image = if index == 0 {
                                                        &mut draft.settings.color
                                                    } else {
                                                        &mut draft.settings.gray
                                                    };
                                                    image.compression = Compression::Jpeg(value);
                                                }
                                                cx.notify();
                                            }),
                                        ),
                                    );
                                }
                                body = body.child(quality);
                            }
                        }
                        body=body.child(ui::caption("Each image is measured where pages draw it; an image is replaced only if the result is smaller.",p));
                    }
                    Tab::Objects => {
                        for (key, label, enabled) in [
                            (
                                "alternate",
                                "Discard alternate images",
                                draft.settings.discard_alternate_images,
                            ),
                            (
                                "thumbnails",
                                "Discard embedded page thumbnails",
                                draft.settings.discard_thumbnails,
                            ),
                            ("tags", "Discard document tags", draft.settings.discard_tags),
                            (
                                "print",
                                "Discard embedded print settings",
                                draft.settings.discard_print_settings,
                            ),
                        ] {
                            body = body.child(self.optimizer_toggle(key, label, enabled, cx));
                        }
                        for (hidden, label) in [
                            (
                                Hidden::LinksActionsScripts,
                                "Discard all links, actions and JavaScript",
                            ),
                            (Hidden::Bookmarks, "Discard bookmarks"),
                            (Hidden::FormFields, "Flatten form fields"),
                            (Hidden::HiddenLayers, "Discard hidden layer content"),
                        ] {
                            body = body.child(self.optimizer_discard(hidden, label, cx));
                        }
                    }
                    Tab::UserData => {
                        for (hidden, label) in [
                            (
                                Hidden::Comments,
                                "Discard all comments, forms and multimedia",
                            ),
                            (
                                Hidden::Metadata,
                                "Discard document information and metadata",
                            ),
                            (
                                Hidden::Attachments,
                                "Discard all object data (file attachments)",
                            ),
                            (
                                Hidden::PrivateData,
                                "Discard private data of other applications",
                            ),
                            (Hidden::HiddenText, "Discard hidden text"),
                        ] {
                            body = body.child(self.optimizer_discard(hidden, label, cx));
                        }
                    }
                    Tab::CleanUp => {
                        for (key, label, enabled) in [
                            (
                                "flate",
                                "Use Flate to encode streams that are not encoded",
                                draft.settings.flate_unencoded,
                            ),
                            (
                                "links",
                                "Remove invalid links and bookmarks",
                                draft.settings.remove_invalid_links,
                            ),
                            (
                                "destinations",
                                "Remove unreferenced named destinations",
                                draft.settings.remove_unreferenced_dests,
                            ),
                        ] {
                            body = body.child(self.optimizer_toggle(key, label, enabled, cx));
                        }
                        body = body
                            .child(ui::caption(
                                "✓ Compress document structure (object streams)",
                                p,
                            ))
                            .child(ui::caption(
                                "✓ Remove unused objects and merge identical ones",
                                p,
                            ));
                    }
                }
            }
            if let Some(error) = &draft.error {
                body = body.child(div().text_color(p.danger).child(error.clone()));
            }
            if draft.output.is_none() {
                actions = actions.child(
                    ui::button(
                        "optimize-audit",
                        "Audit space usage…",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.optimizer_audit(cx))),
                );
            }
            actions = actions
                .child(
                    ui::button("optimize-close", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.optimizer = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    ui::button(
                        "optimize-apply",
                        if draft.output.is_some() {
                            "Save Copy…"
                        } else {
                            "OK"
                        },
                        p,
                        ButtonVariant::Primary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this
                            .optimizer
                            .as_ref()
                            .is_some_and(|draft| draft.output.is_some())
                        {
                            this.save_optimizer(cx);
                        } else {
                            this.run_optimizer(false, cx);
                        }
                    })),
                );
        }
        div()
            .id("pdf-optimizer-backdrop")
            .key_context("PdfOptimizer")
            .track_focus(&draft.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(gpui::black().opacity(0.25))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.busy {
                    this.optimizer = None;
                    window.focus(&this.focus);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(scaled(14.))
                    .w(scaled(590.))
                    .max_w_full()
                    .max_h_full()
                    .min_h_0()
                    .p(scaled(18.))
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(8.))
                    .bg(p.surface)
                    .shadow_lg()
                    .child(
                        div()
                            .text_size(scaled(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("PDF Optimizer"),
                    )
                    .child(body)
                    .child(actions),
            )
            .into_any_element()
    }
    fn optimizer_toggle(
        &self,
        key: &'static str,
        label: &'static str,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        ui::button(
            SharedString::from(format!("optimize-toggle-{key}")),
            format!("{} {label}", if enabled { "☑" } else { "☐" }),
            p,
            ButtonVariant::Ghost,
        )
        .h_auto()
        .min_h(scaled(30.))
        .w_full()
        .min_w_0()
        .justify_start()
        .py(scaled(5.))
        .whitespace_normal()
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(draft) = &mut this.optimizer {
                let value = match key {
                    "color" => &mut draft.settings.color.downsample,
                    "gray" => &mut draft.settings.gray.downsample,
                    "alternate" => &mut draft.settings.discard_alternate_images,
                    "thumbnails" => &mut draft.settings.discard_thumbnails,
                    "tags" => &mut draft.settings.discard_tags,
                    "print" => &mut draft.settings.discard_print_settings,
                    "flate" => &mut draft.settings.flate_unencoded,
                    "links" => &mut draft.settings.remove_invalid_links,
                    _ => &mut draft.settings.remove_unreferenced_dests,
                };
                *value = !*value;
            }
            cx.notify();
        }))
        .into_any_element()
    }
    fn optimizer_discard(
        &self,
        hidden: Hidden,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let enabled = self
            .optimizer
            .as_ref()
            .is_some_and(|draft| draft.discard.contains(&hidden));
        ui::button(
            SharedString::from(format!("optimize-discard-{label}")),
            format!("{} {label}", if enabled { "☑" } else { "☐" }),
            self.palette(),
            ButtonVariant::Ghost,
        )
        .h_auto()
        .min_h(scaled(30.))
        .w_full()
        .min_w_0()
        .justify_start()
        .py(scaled(5.))
        .whitespace_normal()
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(draft) = &mut this.optimizer {
                if draft.discard.contains(&hidden) {
                    draft.discard.retain(|item| *item != hidden);
                } else {
                    draft.discard.push(hidden);
                }
            }
            cx.notify();
        }))
        .into_any_element()
    }
}
fn stage_label(stage: OptimizeStage) -> String {
    match stage {
        OptimizeStage::Discarding => "Optimizing… removing user data".into(),
        OptimizeStage::Images { done, total } => format!(
            "Optimizing… image {} of {}",
            (done + 1).min(total.max(1)),
            total.max(1)
        ),
        OptimizeStage::CleaningUp => "Optimizing… cleaning up".into(),
        OptimizeStage::Merging => "Optimizing… merging identical objects".into(),
        OptimizeStage::Writing => "Optimizing… writing the copy".into(),
    }
}
