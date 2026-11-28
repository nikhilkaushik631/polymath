//! Retained original Reader print dialog; printer I/O and imposed preview run on workers.
use super::*;
use crate::pdf::print_backend::{self as model, Handling, PrintDraft, Which, print, spool};
use gpui::{AnyElement, App, Subscription};
use std::{collections::BTreeMap, sync::atomic::AtomicU64, time::Duration};
#[path = "pdf_print_controls.rs"]
mod controls;

thread_local! {
    static PREFERENCES: RefCell<PrintDraft> = RefCell::new(PrintDraft::default());
}
static NEXT_DIALOG: AtomicU64 = AtomicU64::new(1);

pub(super) struct PrintDialog {
    id: u64,
    draft: PrintDraft,
    inputs: BTreeMap<&'static str, Entity<TextInput>>,
    _subscriptions: Vec<Subscription>,
    focus: FocusHandle,
    focus_pending: bool,
    choice: Option<String>,
    printers_loading: bool,
    destination_touched: bool,
    properties_loading: bool,
    error: Option<String>,
    revision: u64,
    rendering: bool,
    cancel: Arc<AtomicBool>,
    preview: Option<Arc<RenderImage>>,
    preview_document: Option<Arc<Mutex<PdfDocument>>>,
    preview_settings: Option<print::Settings>,
    sheet_count: usize,
}
impl Drop for PrintDialog {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl PrintDialog {
    fn new(dark: bool, page: usize, cx: &mut Context<PdfView>) -> Self {
        let mut draft = PREFERENCES.with(|saved| saved.borrow().clone());
        draft.current_page = page;
        draft.sheet = 0;
        draft.selected.clear();
        if draft.which == Which::Selected {
            draft.which = Which::All;
        }
        draft.show_driver_options = false;
        let mut inputs = BTreeMap::new();
        let mut subscriptions = Vec::new();
        for (key, value) in [
            ("copies", draft.copies.to_string()),
            ("range", draft.range.clone()),
            ("custom", draft.custom_scale.to_string()),
            ("poster", draft.poster_scale.to_string()),
            ("overlap", draft.overlap.to_string()),
        ] {
            let input = cx.new(|cx| TextInput::new(&value, dark, cx));
            subscriptions.push(cx.subscribe(&input, |this, _, _: &InputChanged, cx| {
                this.refresh_print_preview(cx)
            }));
            inputs.insert(key, input);
        }
        Self {
            id: NEXT_DIALOG.fetch_add(1, Ordering::Relaxed),
            draft,
            inputs,
            _subscriptions: subscriptions,
            focus: cx.focus_handle(),
            focus_pending: true,
            choice: None,
            printers_loading: true,
            destination_touched: false,
            properties_loading: false,
            error: None,
            revision: 0,
            rendering: false,
            cancel: Arc::new(AtomicBool::new(false)),
            preview: None,
            preview_document: None,
            preview_settings: None,
            sheet_count: 0,
        }
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        for input in self.inputs.values() {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        if self.focus_pending {
            window.focus(&self.focus);
            self.focus_pending = false;
        }
    }
    fn values(&self, cx: &App) -> Result<PrintDraft, String> {
        let text = |key: &str| {
            self.inputs
                .get(key)
                .map(|input| input.read(cx).text())
                .unwrap_or("")
        };
        let number = |key: &str, name: &str| {
            text(key)
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("Enter a number for {name}"))
        };
        let mut draft = self.draft.clone();
        draft.copies = text("copies")
            .trim()
            .parse()
            .map_err(|_| "Enter copies between 1 and 999")?;
        draft.range = text("range").into();
        if draft.handling == Handling::Size && matches!(draft.size, model::SizeMode::Custom(_)) {
            draft.custom_scale = number("custom", "Custom scale")?;
        }
        if draft.handling == Handling::Poster {
            draft.poster_scale = number("poster", "Tile scale")?;
            draft.overlap = number("overlap", "Overlap")?;
        }
        Ok(draft)
    }
}

impl PdfView {
    pub(super) fn open_print_dialog(&mut self, cx: &mut Context<Self>) {
        if self.comments.has_draft() {
            self.notice = Some("Post, apply, or cancel comment drafts before printing".into());
            cx.notify();
            return;
        }
        if self.busy || self.form_editor.has_properties() {
            self.notice = Some(
                "Finish the current operation and apply form properties before printing.".into(),
            );
            cx.notify();
            return;
        }
        if self.field_dirty {
            self.apply_field(cx);
            let executor = cx.background_executor().clone();
            cx.spawn(async move |this, cx| {
                for _ in 0..300 {
                    executor.timer(Duration::from_millis(100)).await;
                    let ready = this
                        .update(cx, |this, cx| {
                            if this.busy || this.field_pending {
                                return false;
                            }
                            if !this.field_dirty {
                                this.open_print_dialog(cx);
                            }
                            true
                        })
                        .unwrap_or(true);
                    if ready {
                        break;
                    }
                }
            })
            .detach();
            return;
        }
        if self.print_dialog.is_some() {
            return;
        }
        let draft = PrintDialog::new(self.dark, self.page, cx);
        let id = draft.id;
        self.print_dialog = Some(draft);
        self.refresh_print_preview(cx);
        let task = cx.background_executor().spawn(async { spool::printers() });
        cx.spawn(async move |this, cx| {
            let printers = task.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.print_dialog {
                    if dialog.id != id {
                        return;
                    }
                    dialog.printers_loading = false;
                    if !dialog.destination_touched
                        && dialog
                            .draft
                            .printer
                            .as_ref()
                            .is_none_or(|name| !printers.iter().any(|p| &p.name == name))
                    {
                        dialog.draft.printer = printers
                            .iter()
                            .find(|p| p.default)
                            .or(printers.first())
                            .map(|p| p.name.clone());
                    }
                    dialog.draft.printers = printers;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn close_print_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(dialog) = self.print_dialog.take() {
            let saved = dialog.values(cx).unwrap_or_else(|_| dialog.draft.clone());
            PREFERENCES.with(|preferences| *preferences.borrow_mut() = saved);
        }
        window.focus(&self.focus);
        cx.notify();
    }
    fn change_print(&mut self, change: impl FnOnce(&mut PrintDraft), cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(dialog) = &mut self.print_dialog {
            if dialog.choice.as_deref() == Some("printer") {
                dialog.destination_touched = true;
            }
            change(&mut dialog.draft);
            dialog.choice = None;
            dialog.draft.sheet = 0;
        }
        self.refresh_print_preview(cx);
    }
    fn print_options(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.print_dialog else {
            return;
        };
        let Some(printer) = dialog.draft.printer.clone() else {
            return;
        };
        if dialog.properties_loading {
            return;
        }
        if dialog
            .draft
            .driver_options
            .as_ref()
            .is_some_and(|(name, _)| name == &printer)
        {
            dialog.draft.show_driver_options = !dialog.draft.show_driver_options;
            cx.notify();
            return;
        }
        let id = dialog.id;
        dialog.properties_loading = true;
        let task = cx.background_executor().spawn(async move {
            let options = spool::printer_options(&printer);
            (printer, options)
        });
        cx.spawn(async move |this, cx| {
            let (printer, options) = task.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.print_dialog {
                    if dialog.id != id {
                        return;
                    }
                    dialog.properties_loading = false;
                    if dialog.draft.printer.as_ref() == Some(&printer) {
                        dialog.draft.driver_options = Some((printer, options));
                        dialog.draft.driver_choices.clear();
                        dialog.draft.show_driver_options = true;
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn refresh_print_preview(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.print_dialog else {
            return;
        };
        dialog.revision = dialog.revision.wrapping_add(1);
        dialog.cancel.store(true, Ordering::Relaxed);
        dialog.preview = None;
        dialog.error = None;
        if dialog.rendering {
            cx.notify();
            return;
        }
        let sizes = self
            .info
            .pages
            .iter()
            .map(|p| (f64::from(p.width), f64::from(p.height)))
            .collect::<Vec<_>>();
        let labels = self
            .info
            .pages
            .iter()
            .map(|p| p.label.clone())
            .collect::<Vec<_>>();
        let (values, settings, sheets) = match dialog.values(cx).and_then(|values| {
            values
                .validate(&sizes, &labels)
                .map(|(settings, sheets)| (values, settings, sheets))
        }) {
            Ok(value) => value,
            Err(error) => {
                dialog.error = Some(error);
                dialog.sheet_count = 0;
                cx.notify();
                return;
            }
        };
        let sheet = values.sheet.min(sheets.len().saturating_sub(1));
        dialog.draft.sheet = sheet;
        dialog.sheet_count = sheets.len();
        let retained = if dialog.preview_settings.as_ref() == Some(&settings) {
            dialog.preview_document.clone()
        } else {
            None
        };
        let session = self.session.clone();
        let id = dialog.id;
        let revision = dialog.revision;
        dialog.cancel = Arc::new(AtomicBool::new(false));
        let cancel = dialog.cancel.clone();
        dialog.rendering = true;
        let executor = cx.background_executor().clone();
        let request_settings = settings.clone();
        let task = cx.background_executor().spawn(async move {
            executor.timer(Duration::from_millis(180)).await;
            if cancel.load(Ordering::Relaxed) {
                return Err("Preview superseded".to_owned());
            }
            let document = if let Some(document) = retained {
                document
            } else {
                let bytes = session
                    .lock()
                    .map_err(|_| "Could not access PDF")?
                    .print_with_settings(&request_settings)?;
                if cancel.load(Ordering::Relaxed) {
                    return Err("Preview superseded".to_owned());
                }
                Arc::new(Mutex::new(PdfDocument::from_bytes(
                    "Print preview.pdf",
                    bytes,
                    None,
                )?))
            };
            let mut locked = document
                .lock()
                .map_err(|_| "Could not access print preview")?;
            let page = locked
                .info()
                .pages
                .get(sheet)
                .ok_or("Print sheet is no longer available")?;
            let scale = (740.0 / page.width)
                .min(860.0 / page.height)
                .clamp(0.01, 4.0);
            let raster = locked.render_page(sheet, scale)?;
            drop(locked);
            let mut pixels = (*raster.pixels).clone();
            for pixel in pixels.pixels_mut() {
                if values.grayscale {
                    let gray = (0.2126 * f32::from(pixel[0])
                        + 0.7152 * f32::from(pixel[1])
                        + 0.0722 * f32::from(pixel[2]))
                    .round() as u8;
                    pixel[0] = gray;
                    pixel[1] = gray;
                    pixel[2] = gray;
                }
                pixel.0.swap(0, 2);
            }
            if cancel.load(Ordering::Relaxed) {
                return Err("Preview superseded".to_owned());
            }
            Ok((
                document,
                Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
            ))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                let Some(dialog) = &mut this.print_dialog else {
                    return;
                };
                if dialog.id != id {
                    return;
                }
                dialog.rendering = false;
                if dialog.revision != revision {
                    this.refresh_print_preview(cx);
                    return;
                }
                match result {
                    Ok((document, image)) => {
                        dialog.preview_document = Some(document);
                        dialog.preview_settings = Some(settings);
                        dialog.preview = Some(image)
                    }
                    Err(error) => dialog.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn submit_print(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(dialog) = &self.print_dialog else {
            return;
        };
        let sizes = self
            .info
            .pages
            .iter()
            .map(|p| (f64::from(p.width), f64::from(p.height)))
            .collect::<Vec<_>>();
        let labels = self
            .info
            .pages
            .iter()
            .map(|p| p.label.clone())
            .collect::<Vec<_>>();
        let values = match dialog.values(cx).and_then(|value| {
            value
                .validate(&sizes, &labels)
                .map(|(settings, _)| (value, settings))
        }) {
            Ok(values) => values,
            Err(error) => {
                if let Some(dialog) = &mut self.print_dialog {
                    dialog.error = Some(error);
                }
                cx.notify();
                return;
            }
        };
        let (draft, settings) = values;
        let id = dialog.id;
        let title = self
            .info
            .title
            .clone()
            .unwrap_or_else(|| "Polymath document".into());
        let job = draft.job(&title);
        let picker = if draft.printer.is_none() {
            let directory = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default();
            Some(cx.prompt_for_new_path(&directory, Some("Document (print).pdf")))
        } else {
            None
        };
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        let session = self.session.clone();
        cx.spawn(async move |this, cx| {
            let destination = match picker {
                Some(receiver) => match receiver.await {
                    Ok(Ok(Some(path))) => Some(path),
                    Ok(Err(error)) => {
                        let _ = this.update(cx, |this, cx| {
                            this.busy = false;
                            if let Some(dialog) = &mut this.print_dialog {
                                dialog.error = Some(error.to_string());
                            }
                            cx.emit(Changed);
                            cx.notify();
                        });
                        return;
                    }
                    _ => {
                        let _ = this.update(cx, |this, cx| {
                            this.busy = false;
                            cx.emit(Changed);
                            cx.notify();
                        });
                        return;
                    }
                },
                None => None,
            };
            let task = cx.background_executor().spawn(async move {
                let bytes = session
                    .lock()
                    .map_err(|_| "Could not access PDF")?
                    .print_with_settings(&settings)?;
                if let Some(path) = destination {
                    PdfDocument::save_print_copy(&path, &bytes)?;
                    Ok(format!("Saved print-ready PDF to {}", path.display()))
                } else {
                    spool::submit(&bytes, &job)
                        .map(|message| {
                            if message.is_empty() {
                                "Sent to printer".into()
                            } else {
                                message
                            }
                        })
                        .map_err(|e| e.to_string())
                }
            });
            let result: Result<String, String> = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if this
                    .print_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.id == id)
                {
                    match result {
                        Ok(notice) => {
                            PREFERENCES.with(|saved| *saved.borrow_mut() = draft);
                            this.print_dialog = None;
                            this.notice = Some(notice);
                            this.advanced_focus = true;
                        }
                        Err(error) => {
                            if let Some(dialog) = &mut this.print_dialog {
                                dialog.error = Some(error)
                            }
                        }
                    }
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
}
