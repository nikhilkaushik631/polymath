//! Retained forms for the original Organize Pages and Protect workflows.
use super::*;
use crate::pdf::{PdfSource, SplitPlan, parse_pages};
use gpui::{AnyElement, App, FontWeight, PathPromptOptions, Subscription};
use pdfcraft_engine::{Algorithm, BoxSpec, Changes, PageBox, Printing, Protection};

struct ToolField {
    key: &'static str,
    label: &'static str,
    input: Entity<TextInput>,
    advanced: bool,
}
struct ToolChoice {
    key: &'static str,
    label: &'static str,
    value: String,
    options: Vec<(&'static str, &'static str)>,
    advanced: bool,
}
pub(super) struct AdvancedDialog {
    command: String,
    title: &'static str,
    fields: Vec<ToolField>,
    choices: Vec<ToolChoice>,
    source: Option<PdfSource>,
    boxes: Option<[[f64; 4]; 5]>,
    generation: u64,
    advanced: bool,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}
impl AdvancedDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        for field in &self.fields {
            field.input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    pub(super) fn focus(&self, window: &mut Window, cx: &App) {
        if let Some(field) = self.fields.first() {
            window.focus(&field.input.focus_handle(cx));
        }
    }
    fn text(&self, key: &str, cx: &App) -> String {
        self.fields
            .iter()
            .find(|field| field.key == key)
            .map(|field| field.input.read(cx).text().to_owned())
            .unwrap_or_default()
    }
    fn choice(&self, key: &str) -> &str {
        self.choices
            .iter()
            .find(|choice| choice.key == key)
            .map(|choice| choice.value.as_str())
            .unwrap_or("")
    }
    fn number(&self, key: &str, cx: &App) -> Result<f64, String> {
        let number = self
            .text(key, cx)
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("Enter a number for {key}"))?;
        if !number.is_finite() {
            return Err("Enter finite numeric values".into());
        }
        Ok(number)
    }
    fn pages(&self, count: usize, cx: &App) -> Result<Vec<usize>, String> {
        parse_pages(&self.text("pages", cx), count)
    }
    fn margins(&self, cx: &App) -> Result<[f64; 4], String> {
        let unit = match self.choice("unit") {
            "in" => 72.,
            "mm" => 72. / 25.4,
            _ => 1.,
        };
        let mut out = [0.; 4];
        for (i, key) in ["left", "bottom", "right", "top"].iter().enumerate() {
            out[i] = self.number(key, cx)? * unit;
        }
        Ok(out)
    }
    fn operation(&self, count: usize, cx: &App) -> Result<AdvancedOperation, String> {
        match self.command.as_str() {
            "page.crop" => {
                let which = match self.choice("box") {
                    "media" => PageBox::Media,
                    "trim" => PageBox::Trim,
                    "bleed" => PageBox::Bleed,
                    "art" => PageBox::Art,
                    _ => PageBox::Crop,
                };
                let margins = self.margins(cx)?;
                let spec = if margins.iter().all(|v| *v == 0.) && which != PageBox::Media {
                    BoxSpec::Remove
                } else {
                    BoxSpec::Margins(margins)
                };
                Ok(AdvancedOperation::Edit(Edit::SetPageBox {
                    pages: self.pages(count, cx)?,
                    which,
                    spec,
                }))
            }
            "protect.password" => {
                let password = self.text("password", cx);
                if password.is_empty() {
                    return Err("Type a password".into());
                }
                if password != self.text("confirm", cx) {
                    return Err("The passwords do not match".into());
                }
                let mut protection = Protection::default();
                if self.choice("purpose") == "editing" {
                    protection.permissions_password = Some(password);
                } else {
                    protection.open_password = Some(password);
                }
                protection.algorithm = match self.choice("compatibility") {
                    "aes128" => Algorithm::Aes128,
                    "rc4128" => Algorithm::Rc4_128,
                    "rc440" => Algorithm::Rc4_40,
                    _ => Algorithm::Aes256,
                };
                protection.printing = match self.choice("printing") {
                    "none" => Printing::None,
                    "low" => Printing::Low,
                    _ => Printing::High,
                };
                protection.changes = match self.choice("changes") {
                    "pages" => Changes::Pages,
                    "forms" => Changes::FillSign,
                    "comments" => Changes::CommentFillSign,
                    "any" => Changes::AnyExceptExtract,
                    _ => Changes::None,
                };
                protection.copy = self.choice("copy") == "yes";
                protection.accessibility = self.choice("accessibility") != "no";
                protection.encrypt_metadata = self.choice("metadata") != "no"
                    || matches!(protection.algorithm, Algorithm::Rc4_40 | Algorithm::Rc4_128);
                Ok(AdvancedOperation::Edit(Edit::Protect(protection)))
            }
            "page.replace" => {
                let source = self.source.as_ref().ok_or("Choose a replacement PDF")?;
                let pages = self.pages(count, cx)?;
                let start = self
                    .text("source_start", cx)
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "Enter the first replacement page".to_string())?;
                if start == 0 || start > source.pages || pages.len() > source.pages - start + 1 {
                    return Err("The replacement file does not have enough pages".into());
                }
                Ok(AdvancedOperation::Edit(Edit::ReplacePages {
                    src_pages: (start - 1..start - 1 + pages.len()).collect(),
                    pages,
                    name: source.name.clone(),
                    bytes: source.bytes.clone(),
                }))
            }
            "page.split" => {
                let plan = match self.choice("mode") {
                    "size" => {
                        let mb = self.number("megabytes", cx)?;
                        if !(0.05..=2000.).contains(&mb) {
                            return Err("Choose a file size between 0.05 and 2000 MB".into());
                        }
                        SplitPlan::Size((mb * 1_048_576.) as usize)
                    }
                    "bookmarks" => SplitPlan::Bookmarks,
                    "before" => SplitPlan::Before(
                        self.pages(count, cx)?
                            .into_iter()
                            .filter(|page| *page > 0)
                            .collect(),
                    ),
                    _ => {
                        let n = self
                            .text("every", cx)
                            .trim()
                            .parse::<usize>()
                            .map_err(|_| "Enter a whole number of pages per file".to_string())?;
                        if n == 0 {
                            return Err("Pages per file must be at least 1".into());
                        }
                        SplitPlan::Pages(n)
                    }
                };
                Ok(AdvancedOperation::Split(plan))
            }
            _ => Err("This dialog has no operation".into()),
        }
    }
}
enum AdvancedOperation {
    Edit(Edit),
    Split(SplitPlan),
}

impl PdfView {
    pub(super) fn start_advanced(&mut self, command: &str, cx: &mut Context<Self>) {
        if self.busy || self.field_dirty {
            self.notice = Some("Finish the current operation and apply form changes first".into());
            cx.notify();
            return;
        }
        if !self.editable {
            self.notice = Some("Open the original PDF to change pages or security".into());
            cx.notify();
            return;
        }
        if command == "protect.remove" {
            self.perform_advanced(
                |document| {
                    document
                        .apply(Edit::RemoveProtection)
                        .map(|_| Some("Security will be removed from the saved copy".into()))
                },
                true,
                cx,
            );
            return;
        }
        if command == "page.replace" {
            let prompt = cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Choose replacement PDF".into()),
            });
            cx.spawn(async move |this, cx| {
                if let Ok(Ok(Some(paths))) = prompt.await {
                    if let Some(path) = paths.into_iter().next() {
                        let _ = this.update(cx, |this, cx| {
                            this.prepare_advanced("page.replace".into(), Some(path), cx)
                        });
                    }
                }
            })
            .detach();
        } else if command == "page.crop" {
            self.prepare_advanced(command.into(), None, cx);
        } else {
            self.show_advanced(command, None, None, cx);
        }
    }
    fn prepare_advanced(&mut self, command: String, path: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        let session = self.session.clone();
        let page = self.page;
        let generation = self.generation;
        let task = cx.background_executor().spawn(async move {
            let document = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_string())?;
            let source = path
                .map(|path| document.load_page_source(&path))
                .transpose()?;
            let boxes = document.page_boxes().get(page).copied();
            Ok::<_, String>((source, boxes))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if generation != this.generation {
                    this.notice = Some("The document changed; open this tool again".into());
                } else {
                    match result {
                        Ok((source, boxes)) => this.show_advanced(&command, source, boxes, cx),
                        Err(error) => this.notice = Some(error),
                    }
                }
                if this.pending {
                    this.pending = false;
                    this.load_page(cx);
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn show_advanced(
        &mut self,
        command: &str,
        source: Option<PdfSource>,
        boxes: Option<[[f64; 4]; 5]>,
        cx: &mut Context<Self>,
    ) {
        let mut fields = Vec::new();
        let mut choices = Vec::new();
        let mut field = |key, label, value: &str, masked, advanced| {
            let input = cx.new(|cx| {
                let mut input = TextInput::new(value, self.dark, cx);
                input.set_masked(masked, cx);
                input
            });
            fields.push(ToolField {
                key,
                label,
                input,
                advanced,
            });
        };
        let mut choice =
            |key, label, value: &str, options: &[(&'static str, &'static str)], advanced| {
                choices.push(ToolChoice {
                    key,
                    label,
                    value: value.into(),
                    options: options.to_vec(),
                    advanced,
                });
            };
        let title = match command {
            "page.crop" => {
                choice(
                    "box",
                    "Apply to",
                    "crop",
                    &[
                        ("crop", "CropBox"),
                        ("trim", "TrimBox"),
                        ("bleed", "BleedBox"),
                        ("art", "ArtBox"),
                        ("media", "MediaBox"),
                    ],
                    false,
                );
                choice(
                    "unit",
                    "Units",
                    "in",
                    &[("in", "Inches"), ("pt", "Points"), ("mm", "Millimetres")],
                    false,
                );
                let margins = boxes
                    .map(|b| {
                        [
                            b[1][0] - b[0][0],
                            b[1][1] - b[0][1],
                            b[0][2] - b[1][2],
                            b[0][3] - b[1][3],
                        ]
                    })
                    .unwrap_or_default();
                for ((key, label), value) in [
                    ("left", "Left"),
                    ("bottom", "Bottom"),
                    ("right", "Right"),
                    ("top", "Top"),
                ]
                .into_iter()
                .zip(margins)
                {
                    field(key, label, &format!("{:.3}", value / 72.), false, false);
                }
                field("pages", "Page range (all, 1, 3-5)", "all", false, false);
                "Set Page Boxes"
            }
            "protect.password" => {
                choice(
                    "purpose",
                    "Require a password for",
                    "viewing",
                    &[("viewing", "Viewing"), ("editing", "Editing")],
                    false,
                );
                field("password", "Type password", "", true, false);
                field("confirm", "Retype password", "", true, false);
                choice(
                    "compatibility",
                    "Compatibility",
                    "aes256",
                    &[
                        ("aes256", "Acrobat X and later (AES-256)"),
                        ("aes128", "Acrobat 7 and later (AES-128)"),
                        ("rc4128", "Acrobat 5 and later (RC4-128)"),
                        ("rc440", "Acrobat 3 and later (RC4-40)"),
                    ],
                    true,
                );
                choice(
                    "metadata",
                    "Encrypt metadata",
                    "yes",
                    &[("yes", "All document contents"), ("no", "Except metadata")],
                    true,
                );
                choice(
                    "printing",
                    "Printing allowed",
                    "high",
                    &[
                        ("none", "None"),
                        ("low", "Low resolution"),
                        ("high", "High resolution"),
                    ],
                    true,
                );
                choice(
                    "changes",
                    "Changes allowed",
                    "none",
                    &[
                        ("none", "None"),
                        ("pages", "Insert, delete, rotate pages"),
                        ("forms", "Fill forms and sign"),
                        ("comments", "Comments, forms and signing"),
                        ("any", "Any except extracting pages"),
                    ],
                    true,
                );
                choice(
                    "copy",
                    "Enable copying",
                    "no",
                    &[("yes", "Yes"), ("no", "No")],
                    true,
                );
                choice(
                    "accessibility",
                    "Screen reader text access",
                    "yes",
                    &[("yes", "Yes"), ("no", "No")],
                    true,
                );
                "Protect Using Password"
            }
            "page.replace" => {
                field(
                    "pages",
                    "Original pages to replace",
                    &(self.page + 1).to_string(),
                    false,
                    false,
                );
                field("source_start", "Replacement first page", "1", false, false);
                "Replace Pages"
            }
            "page.split" => {
                choice(
                    "mode",
                    "Split by",
                    "pages",
                    &[
                        ("pages", "Number of pages"),
                        ("size", "File size"),
                        ("bookmarks", "Top-level bookmarks"),
                        ("before", "Before selected pages"),
                    ],
                    false,
                );
                field("every", "Pages per file", "1", false, false);
                field("megabytes", "At most (MB)", "10", false, false);
                field(
                    "pages",
                    "Start a new file before pages",
                    &(self.page + 1).max(2).to_string(),
                    false,
                    false,
                );
                "Split Document"
            }
            _ => return,
        };
        let subscriptions = fields
            .iter()
            .flat_map(|field| {
                [
                    cx.subscribe(&field.input, |this, _, _: &Submitted, cx| {
                        this.submit_advanced(cx)
                    }),
                    cx.subscribe(&field.input, |_, _, _: &InputChanged, cx| cx.notify()),
                ]
            })
            .collect();
        self.advanced_dialog = Some(AdvancedDialog {
            command: command.into(),
            title,
            fields,
            choices,
            source,
            boxes,
            generation: self.generation,
            advanced: false,
            error: None,
            _subscriptions: subscriptions,
        });
        self.advanced_focus = true;
        cx.notify();
    }
    fn set_advanced_choice(&mut self, key: &str, value: &str, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.advanced_dialog else {
            return;
        };
        if key == "unit" || key == "box" {
            let old = match dialog.choice("unit") {
                "in" => 72.,
                "mm" => 72. / 25.4,
                _ => 1.,
            };
            let new = if key == "unit" {
                match value {
                    "in" => 72.,
                    "mm" => 72. / 25.4,
                    _ => 1.,
                }
            } else {
                old
            };
            let seed = if key == "box" {
                dialog.boxes.map(|boxes| {
                    let i = match value {
                        "media" => 0,
                        "bleed" => 2,
                        "trim" => 3,
                        "art" => 4,
                        _ => 1,
                    };
                    let m = boxes[0];
                    let b = boxes[i];
                    [b[0] - m[0], b[1] - m[1], m[2] - b[2], m[3] - b[3]]
                })
            } else {
                None
            };
            for (i, field_key) in ["left", "bottom", "right", "top"].iter().enumerate() {
                if let Some(field) = dialog.fields.iter().find(|field| &field.key == field_key) {
                    let value = seed.map(|seed| seed[i]).unwrap_or_else(|| {
                        field.input.read(cx).text().parse::<f64>().unwrap_or(0.) * old
                    }) / new;
                    field
                        .input
                        .update(cx, |input, cx| input.set_text(&format!("{value:.3}"), cx));
                }
            }
        }
        if let Some(choice) = dialog.choices.iter_mut().find(|choice| choice.key == key) {
            choice.value = value.into();
        }
        cx.notify();
    }
    fn submit_advanced(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(dialog) = &self.advanced_dialog else {
            return;
        };
        if dialog.generation != self.generation {
            self.notice = Some("The document changed; open this tool again".into());
            self.advanced_dialog = None;
            cx.notify();
            return;
        }
        let action = match dialog.operation(self.info.pages.len(), cx) {
            Ok(action) => action,
            Err(error) => {
                if let Some(dialog) = &mut self.advanced_dialog {
                    dialog.error = Some(error);
                }
                cx.notify();
                return;
            }
        };
        match action {
            AdvancedOperation::Edit(edit) => {
                self.perform_advanced(move |document| document.apply(edit).map(|_| None), true, cx)
            }
            AdvancedOperation::Split(plan) => {
                let prompt = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some("Choose a folder for the split files".into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = prompt.await {
                        if let Some(folder) = paths.into_iter().next() {
                            let _ = this.update(cx, |this, cx| {
                                this.perform_advanced(
                                    move |document| {
                                        document.split_to_folder(plan, &folder).map(|paths| {
                                            Some(format!(
                                                "Saved {} split files to {}",
                                                paths.len(),
                                                folder.display()
                                            ))
                                        })
                                    },
                                    false,
                                    cx,
                                )
                            });
                        }
                    }
                })
                .detach();
            }
        }
    }
    fn perform_advanced(
        &mut self,
        operation: impl FnOnce(&mut PdfDocument) -> Result<Option<String>, String> + Send + 'static,
        mutation: bool,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.mutation = mutation;
        cx.emit(Changed);
        cx.notify();
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            let mut doc = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_string())?;
            let result = operation(&mut doc);
            Ok::<_, String>((Snapshot::read(&doc), result))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.mutation = false;
                this.pending = false;
                let result = match result {
                    Ok((snapshot, result)) => {
                        this.apply_snapshot(snapshot);
                        result
                    }
                    Err(error) => Err(error),
                };
                match result {
                    Ok(notice) => {
                        this.advanced_dialog = None;
                        this.advanced_focus = true;
                        this.notice = notice;
                    }
                    Err(error) => {
                        if let Some(dialog) = &mut this.advanced_dialog {
                            dialog.error = Some(error);
                        } else {
                            this.notice = Some(error);
                        }
                    }
                }
                cx.emit(Changed);
                this.load_page(cx);
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn advanced_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(dialog) = &self.advanced_dialog else {
            return div().into_any_element();
        };
        let p = self.palette();
        let mut body = div()
            .id("pdf-advanced-fields")
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .min_h_0()
            .overflow_y_scroll();
        if let Some(source) = &dialog.source {
            body = body.child(ui::caption(
                format!("Replacement: {} ({} pages)", source.name, source.pages),
                p,
            ));
        }
        for choice in &dialog.choices {
            if choice.advanced && !dialog.advanced {
                continue;
            }
            if dialog.command == "protect.password"
                && dialog.choice("purpose") == "viewing"
                && matches!(
                    choice.key,
                    "printing" | "changes" | "copy" | "accessibility"
                )
            {
                continue;
            }
            let mut options = div().flex().flex_wrap().gap(scaled(5.));
            for (value, label) in &choice.options {
                let selected = choice.value == *value;
                let key = choice.key;
                let value = *value;
                options = options.child(
                    div()
                        .id(SharedString::from(format!("pdf-choice-{key}-{value}")))
                        .flex()
                        .items_center()
                        .gap(scaled(5.))
                        .px(scaled(7.))
                        .py(scaled(4.))
                        .rounded(scaled(4.))
                        .cursor_pointer()
                        .bg(if selected {
                            p.accent.opacity(0.12)
                        } else {
                            p.canvas
                        })
                        .border_1()
                        .border_color(if selected { p.accent } else { p.line })
                        .text_size(scaled(11.5))
                        .child(if selected { "●" } else { "○" })
                        .child(*label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_advanced_choice(key, value, cx)
                        })),
                );
            }
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(scaled(4.))
                    .child(ui::caption(choice.label, p))
                    .child(options),
            );
        }
        for field in &dialog.fields {
            if field.advanced && !dialog.advanced {
                continue;
            }
            if dialog.command == "page.split"
                && match field.key {
                    "every" => dialog.choice("mode") != "pages",
                    "megabytes" => dialog.choice("mode") != "size",
                    "pages" => dialog.choice("mode") != "before",
                    _ => false,
                }
            {
                continue;
            }
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(scaled(4.))
                    .child(ui::caption(field.label, p))
                    .child(
                        div()
                            .border_1()
                            .border_color(p.line)
                            .rounded(scaled(4.))
                            .child(field.input.clone()),
                    ),
            );
        }
        if dialog.command == "page.crop" {
            if let (Some(boxes), Ok(margins)) = (dialog.boxes, dialog.margins(cx)) {
                let media = boxes[0];
                let w = (media[2] - media[0]).max(1.);
                let h = (media[3] - media[1]).max(1.);
                body = body.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let zoom = (f64::from(f32::from(bounds.size.width)) / w)
                                .min(f64::from(f32::from(bounds.size.height)) / h);
                            let page_size = size(px((w * zoom) as f32), px((h * zoom) as f32));
                            let origin = bounds.origin
                                + point(
                                    (bounds.size.width - page_size.width) / 2.,
                                    (bounds.size.height - page_size.height) / 2.,
                                );
                            window.paint_quad(fill(
                                gpui::Bounds::new(origin, page_size),
                                gpui::white(),
                            ));
                            let crop = gpui::Bounds::new(
                                origin
                                    + point(
                                        px((margins[0] * zoom) as f32),
                                        px((margins[3] * zoom) as f32),
                                    ),
                                size(
                                    px(((w - margins[0] - margins[2]).max(0.) * zoom) as f32),
                                    px(((h - margins[1] - margins[3]).max(0.) * zoom) as f32),
                                ),
                            );
                            window.with_content_mask(
                                Some(gpui::ContentMask { bounds }),
                                |window| {
                                    window.paint_quad(gpui::outline(
                                        crop,
                                        p.accent,
                                        gpui::BorderStyle::Solid,
                                    ));
                                },
                            );
                        },
                    )
                    .w_full()
                    .h(scaled(140.))
                    .flex_shrink_0(),
                );
            }
        }
        if dialog.command == "protect.password" {
            let password = dialog.text("password", cx);
            let classes = [
                password.chars().any(char::is_lowercase),
                password.chars().any(char::is_uppercase),
                password.chars().any(|c| c.is_ascii_digit()),
                password.chars().any(|c| !c.is_alphanumeric()),
            ]
            .into_iter()
            .filter(|b| *b)
            .count();
            if !password.is_empty() {
                body = body.child(ui::caption(
                    format!(
                        "Password strength: {}",
                        if password.chars().count() >= 12 && classes >= 3 {
                            "Strong"
                        } else if password.chars().count() >= 8 && classes >= 2 {
                            "Medium"
                        } else {
                            "Weak"
                        }
                    ),
                    p,
                ));
            }
            body=body.child(ui::button("pdf-protection-advanced",if dialog.advanced{"Hide Advanced Options"}else{"Advanced Options"},p,ButtonVariant::Ghost).on_click(cx.listener(|this,_,_,cx|{if let Some(dialog)=&mut this.advanced_dialog{dialog.advanced=!dialog.advanced;}cx.notify();})))
                .child(ui::caption(if dialog.choice("purpose")=="viewing"{"Anyone opening the saved PDF will need this password."}else{"The PDF opens without a password; this password is needed to change its restrictions."},p));
        }
        if dialog.command == "page.replace" {
            body=body.child(ui::caption("Only page content changes. Original links, comments, form fields and bookmarks stay.",p));
        }
        if let Some(error) = &dialog.error {
            body = body.child(div().text_color(p.danger).child(error.clone()));
        }
        let mut actions = div().flex().justify_end().gap(scaled(8.));
        if !self.busy {
            actions = actions
                .child(
                    ui::button("pdf-advanced-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.advanced_dialog = None;
                            window.focus(&this.focus);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    ui::button(
                        "pdf-advanced-apply",
                        if dialog.command == "page.split" {
                            "Split…"
                        } else {
                            "Apply"
                        },
                        p,
                        ButtonVariant::Primary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.submit_advanced(cx))),
                );
        } else {
            actions = actions.child(ui::caption("Working…", p));
        }
        div()
            .id("pdf-advanced-backdrop")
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
                    this.advanced_dialog = None;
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
                    .w(scaled(490.))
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
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(dialog.title),
                    )
                    .child(body)
                    .child(actions),
            )
            .into_any_element()
    }
}
