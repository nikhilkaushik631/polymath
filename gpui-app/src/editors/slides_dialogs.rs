// Original Deckcraft Set Up Slide Show and Custom Show dialogs.
// UI reference: slides/crates/ui-egui/src/dialogs.rs (MIT OR Apache-2.0).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlideDialogKind {
    Setup,
    Custom,
    Table,
    Hyperlink,
    HeaderFooter,
    SmartArt,
    Equation,
    Outline,
    Symbol,
    Comment,
    Spelling,
    Accessibility,
    Language,
    Paragraph,
    RenameShape,
    RenameLayout,
    RenameSection,
    AltText,
    ChartData,
    SlideSize,
    Trim,
}
struct SlideDialog {
    kind: SlideDialogKind,
    paragraph: Option<SlideParagraphDraft>,
    chart: Option<SlideChartDraft>,
    trim: Vec<Entity<TextInput>>,
    settings: deckcraft_engine::model::ShowSettings,
    results: Vec<Value>,
    options: Value,
    name: Entity<TextInput>,
    slides: Entity<TextInput>,
    focus: FocusHandle,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}
impl EditorView {
    fn open_slide_dialog(
        &mut self,
        kind: SlideDialogKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Slides(editor) = &mut self.engine else {
            return;
        };
        let Some(active) = editor.session.active() else {
            return;
        };
        let size = active.doc.slide_size;
        let chart = if kind == SlideDialogKind::ChartData {
            active
                .selected_shapes()
                .into_iter()
                .find_map(|shape| match &shape.kind {
                    deckcraft_engine::model::ShapeKind::Chart(chart) => {
                        Some(SlideChartDraft::new(shape.id, chart, self.dark, cx))
                    }
                    _ => None,
                })
        } else {
            None
        };
        let settings = active.doc.show.clone();
        let header_footer = active.doc.header_footer.clone();
        let alt_text = active
            .selected_shapes()
            .first()
            .map(|shape| shape.descr.clone())
            .unwrap_or_default();
        let options = match kind {
            SlideDialogKind::Hyperlink => {
                json!({"mode":"url", "slide":0, "url":"https://", "email":""})
            }
            SlideDialogKind::HeaderFooter => {
                serde_json::to_value(&header_footer).unwrap_or_default()
            }
            SlideDialogKind::SmartArt => json!({"kind":"process"}),
            _ => json!({}),
        };
        let results = match kind {
            SlideDialogKind::Spelling => editor.command("review.spelling", json!({})),
            SlideDialogKind::Accessibility => editor.command("review.accessibility", json!({})),
            _ => Ok(Value::Null),
        }
        .unwrap_or(Value::Null)
        .as_array()
        .cloned()
        .unwrap_or_default();
        let name = cx.new(|cx| {
            let mut input = TextInput::new(
                match kind {
                    SlideDialogKind::AltText => &alt_text,
                    SlideDialogKind::Custom => "Custom Show 1",
                    SlideDialogKind::Table => "5",
                    SlideDialogKind::Hyperlink => "https://",
                    SlideDialogKind::HeaderFooter => &header_footer.date_text,
                    SlideDialogKind::SmartArt => "Plan\nBuild\nLaunch",
                    _ => "",
                },
                self.dark,
                cx,
            );
            if matches!(
                kind,
                SlideDialogKind::Comment
                    | SlideDialogKind::SmartArt
                    | SlideDialogKind::Outline
                    | SlideDialogKind::AltText
                    | SlideDialogKind::SlideSize
            ) {
                input.set_multiline(true, cx);
                if kind == SlideDialogKind::Comment {
                    input.set_placeholder("Start a conversation", cx);
                }
            }
            input
        });
        let slides = cx.new(|cx| {
            TextInput::new(
                if kind == SlideDialogKind::Table {
                    "2"
                } else if kind == SlideDialogKind::HeaderFooter {
                    &header_footer.footer_text
                } else if kind == SlideDialogKind::Hyperlink {
                    ""
                } else {
                    "1"
                },
                self.dark,
                cx,
            )
        });
        if kind == SlideDialogKind::SlideSize {
            name.update(cx, |input, cx| {
                input.set_text(&format!("{:.2}", size.width / 72.), cx)
            });
            slides.update(cx, |input, cx| {
                input.set_text(&format!("{:.2}", size.height / 72.), cx)
            });
        }
        let trim = if kind == SlideDialogKind::Trim {
            (0..4)
                .map(|_| cx.new(|cx| TextInput::new("0", self.dark, cx)))
                .collect::<Vec<_>>()
        } else {
            vec![]
        };
        let paragraph =
            (kind == SlideDialogKind::Paragraph).then(|| SlideParagraphDraft::new(self.dark, cx));
        let focus = cx.focus_handle();
        let mut subscriptions = Vec::new();
        for input in [&name, &slides]
            .into_iter()
            .chain(paragraph.iter().flat_map(|p| p.fields.iter()))
            .chain(trim.iter())
            .chain(chart.iter().flat_map(|c| c.cells.iter().flatten()))
        {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this, _, _: &Submitted, window, cx| {
                    this.submit_slide_dialog(window, cx);
                },
            ));
        }
        if let Some(paragraph) = &paragraph {
            window.focus(&paragraph.fields[0].focus_handle(cx));
        } else if matches!(
            kind,
            SlideDialogKind::Custom
                | SlideDialogKind::Comment
                | SlideDialogKind::Table
                | SlideDialogKind::Hyperlink
                | SlideDialogKind::HeaderFooter
                | SlideDialogKind::SmartArt
                | SlideDialogKind::Equation
                | SlideDialogKind::Outline
                | SlideDialogKind::RenameShape
                | SlideDialogKind::RenameLayout
                | SlideDialogKind::RenameSection
                | SlideDialogKind::AltText
                | SlideDialogKind::SlideSize
        ) {
            window.focus(&name.read(cx).focus_handle(cx));
        } else {
            window.focus(&focus);
        }
        // A double-click may still be dispatching against the previous paint tree.
        // Restore the new dialog's initial focus after its input has been mounted.
        let initial_focus = if let Some(paragraph) = &paragraph {
            paragraph.fields[0].focus_handle(cx)
        } else if matches!(
            kind,
            SlideDialogKind::Custom
                | SlideDialogKind::Comment
                | SlideDialogKind::Table
                | SlideDialogKind::Hyperlink
                | SlideDialogKind::HeaderFooter
                | SlideDialogKind::SmartArt
                | SlideDialogKind::Equation
                | SlideDialogKind::Outline
                | SlideDialogKind::RenameShape
                | SlideDialogKind::RenameLayout
                | SlideDialogKind::RenameSection
                | SlideDialogKind::AltText
                | SlideDialogKind::SlideSize
        ) {
            name.focus_handle(cx)
        } else {
            focus.clone()
        };
        let initial_focus = chart
            .as_ref()
            .and_then(|chart| chart.cells.first())
            .and_then(|row| row.first())
            .or_else(|| trim.first())
            .map(|field| field.focus_handle(cx))
            .unwrap_or(initial_focus);
        window.on_next_frame(move |window, _| window.focus(&initial_focus));
        self.slides_ui.menu = None;
        self.slides_ui.table_picker = false;
        self.slides_ui.dialog = Some(SlideDialog {
            kind,
            paragraph,
            chart,
            trim,
            settings,
            results,
            options,
            name,
            slides,
            focus,
            error: None,
            _subscriptions: subscriptions,
        });
        cx.notify();
    }
    fn close_slide_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.slides_ui.dialog = None;
        window.focus(&self.writer_focus);
        cx.notify();
    }
    fn submit_slide_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = &self.slides_ui.dialog else {
            return;
        };
        let kind = dialog.kind;
        let (command, params) = match kind {
            SlideDialogKind::ChartData => {
                let Some(chart) = &dialog.chart else {
                    self.close_slide_dialog(window, cx);
                    return;
                };
                ("chart.data", chart.params(cx))
            }
            SlideDialogKind::SlideSize | SlideDialogKind::Trim => {
                let fields = if kind == SlideDialogKind::SlideSize {
                    vec![&dialog.name, &dialog.slides]
                } else {
                    dialog.trim.iter().collect()
                };
                let values = fields
                    .iter()
                    .map(|field| {
                        field
                            .read(cx)
                            .text()
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .filter(|v| v.is_finite() && *v >= 0. && *v <= 1_000_000.)
                    })
                    .collect::<Option<Vec<_>>>();
                let valid = values.as_ref().is_some_and(|values| {
                    kind != SlideDialogKind::SlideSize || values.iter().all(|v| *v > 0.)
                });
                if !valid {
                    if let Some(d) = &mut self.slides_ui.dialog {
                        d.error =
                            Some("Enter valid positive dimensions or non-negative times.".into());
                    }
                    cx.notify();
                    return;
                }
                let values = values.unwrap_or_default();
                if kind == SlideDialogKind::SlideSize {
                    (
                        "design.slideSize",
                        json!({"w":values[0]*72.,"h":values[1]*72.,"scale":if dialog.options["maximize"].as_bool().unwrap_or(false){"maximize"}else{"ensureFit"}}),
                    )
                } else {
                    (
                        "media.options",
                        json!({"trimStart":(values[0]*1000.)as u64,"trimEnd":(values[1]*1000.)as u64,"fadeIn":(values[2]*1000.)as u64,"fadeOut":(values[3]*1000.)as u64}),
                    )
                }
            }
            SlideDialogKind::AltText => (
                "shape.altText",
                json!({"text":dialog.name.read(cx).text(),"decorative":dialog.options["decorative"].as_bool().unwrap_or(false)}),
            ),
            SlideDialogKind::RenameSection => (
                "section.rename",
                json!({"index":dialog.options["index"],"name":dialog.name.read(cx).text()}),
            ),
            SlideDialogKind::RenameLayout => (
                "master.renameLayout",
                json!({"name":dialog.name.read(cx).text()}),
            ),
            SlideDialogKind::RenameShape => (
                "shape.rename",
                json!({"id":dialog.options["id"], "name":dialog.name.read(cx).text()}),
            ),
            SlideDialogKind::Paragraph => {
                let result = dialog
                    .paragraph
                    .as_ref()
                    .ok_or_else(|| "Paragraph fields are unavailable.".to_owned())
                    .and_then(|draft| draft.params(cx));
                match result {
                    Ok(params) => ("format.paragraph", params),
                    Err(error) => {
                        if let Some(dialog) = &mut self.slides_ui.dialog {
                            dialog.error = Some(error);
                        }
                        cx.notify();
                        return;
                    }
                }
            }
            SlideDialogKind::Outline => (
                "slide.fromOutline",
                json!({"text":dialog.name.read(cx).text()}),
            ),
            SlideDialogKind::Equation => {
                let text = dialog.name.read(cx).text().trim().to_owned();
                if text.is_empty() {
                    return;
                }
                self.insert_slide_equation(&text, cx);
                self.close_slide_dialog(window, cx);
                return;
            }
            SlideDialogKind::Symbol => {
                self.close_slide_dialog(window, cx);
                return;
            }
            SlideDialogKind::Hyperlink => {
                let address = dialog.name.read(cx).text().trim();
                let tip = dialog.slides.read(cx).text();
                let params = match dialog.options["mode"].as_str() {
                    Some("slide") => json!({"slide":dialog.options["slide"],"tooltip":tip}),
                    Some("email") => json!({"url":format!("mailto:{address}"),"tooltip":tip}),
                    _ => json!({"url":address,"tooltip":tip}),
                };
                ("insert.hyperlink", params)
            }
            SlideDialogKind::HeaderFooter => {
                let mut params = dialog.options.clone();
                params["all"] = json!(dialog.options["all"].as_bool().unwrap_or(false));
                params["dateText"] = json!(dialog.name.read(cx).text());
                params["footerText"] = json!(dialog.slides.read(cx).text());
                ("design.headerFooter", params)
            }
            SlideDialogKind::SmartArt => (
                "insert.smartArt",
                json!({
                    "kind":dialog.options["kind"],
                    "items":dialog.name.read(cx).text().lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>()
                }),
            ),
            SlideDialogKind::Table => {
                match table_params(dialog.name.read(cx).text(), dialog.slides.read(cx).text()) {
                    Ok(params) => ("insert.table", params),
                    Err(error) => {
                        if let Some(dialog) = &mut self.slides_ui.dialog {
                            dialog.error = Some(error);
                        }
                        cx.notify();
                        return;
                    }
                }
            }
            SlideDialogKind::Comment => {
                let text = dialog.name.read(cx).text().trim().to_owned();
                if text.is_empty() {
                    return;
                }
                ("comment.add", json!({"text":text}))
            }
            SlideDialogKind::Spelling
            | SlideDialogKind::Accessibility
            | SlideDialogKind::Language => {
                self.close_slide_dialog(window, cx);
                return;
            }
            SlideDialogKind::Setup => {
                let s = &dialog.settings;
                (
                    "show.setup",
                    json!({"type":s.show_type, "loop":s.loop_until_esc,
                    "noNarration":s.without_narration, "noAnimation":s.without_animation,
                    "useTimings":s.use_timings}),
                )
            }
            SlideDialogKind::Custom => {
                let count = match &self.engine {
                    Engine::Slides(editor) => {
                        editor.session.active().map_or(0, |s| s.doc.slides.len())
                    }
                    _ => 0,
                };
                match custom_show_params(
                    dialog.name.read(cx).text(),
                    dialog.slides.read(cx).text(),
                    count,
                ) {
                    Ok(params) => ("show.customShow", params),
                    Err(error) => {
                        if let Some(dialog) = &mut self.slides_ui.dialog {
                            dialog.error = Some(error);
                        }
                        cx.notify();
                        return;
                    }
                }
            }
        };
        match self.execute(command, params, cx) {
            Ok(_) => {
                if kind == SlideDialogKind::Comment {
                    self.slides_ui.format.pane = None;
                    self.slides_ui.show_comments = true;
                    self.slides_ui.show_animation = false;
                    self.slides_ui.show_selection = false;
                }
                self.close_slide_dialog(window, cx);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.slides_ui.dialog {
                    dialog.error = Some(error);
                }
                cx.notify();
            }
        }
    }
    fn slides_dialog(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.slides_ui.dialog.as_ref()?;
        let custom = dialog.kind == SlideDialogKind::Custom;
        let mut content = ui::column().gap(scaled(8.));
        if matches!(
            dialog.kind,
            SlideDialogKind::Hyperlink
                | SlideDialogKind::HeaderFooter
                | SlideDialogKind::SmartArt
                | SlideDialogKind::Equation
                | SlideDialogKind::Outline
                | SlideDialogKind::Symbol
        ) {
            content = self.slides_insert_dialog_content(dialog, p, cx);
        } else if dialog.kind == SlideDialogKind::ChartData {
            content = self.slides_chart_dialog_content(dialog, p, cx);
        } else if dialog.kind == SlideDialogKind::SlideSize {
            content = self.slides_size_dialog_content(dialog, p, cx);
        } else if dialog.kind == SlideDialogKind::Trim {
            for (label, field) in [
                "Start time (s):",
                "End trim (s):",
                "Fade in (s):",
                "Fade out (s):",
            ]
            .iter()
            .zip(&dialog.trim)
            {
                content = content.child(ui::caption(*label, p)).child(field.clone());
            }
        } else if dialog.kind == SlideDialogKind::AltText {
            let decorative = dialog.options["decorative"].as_bool().unwrap_or(false);
            content = content.child("How would you describe this object and its context to someone who is blind or has low vision?")
                .child(div().h(scaled(112.)).child(dialog.name.clone()))
                .child(button("slide-alt-decorative", "", p, ButtonVariant::Ghost)
                    .child(slides_icon(if decorative { "check" } else { "square" }, p.ink, 14.))
                    .child("Mark as decorative")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(dialog) = &mut this.slides_ui.dialog { dialog.options["decorative"] = json!(!decorative); }
                        cx.notify();
                    })));
        } else if custom {
            if let Engine::Slides(editor) = &self.engine {
                if let Some(active) = editor.session.active() {
                    for (index, show) in active.doc.custom_shows.iter().enumerate() {
                        let name = show.name.clone();
                        content = content.child(
                            ui::row()
                                .child(div().flex_1().child(format!(
                                    "{} ({} slides)",
                                    show.name,
                                    show.slides.len()
                                )))
                                .child(
                                    button(
                                        ("slide-custom-delete", index),
                                        "Delete",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.command(
                                                "show.customShow",
                                                json!({"name":name,"delete":true}),
                                                cx,
                                            );
                                        },
                                    )),
                                ),
                        );
                    }
                }
            }
            content = content
                .child(ui::caption("New show name:", p))
                .child(dialog.name.clone())
                .child(ui::caption("Slides (e.g. 1,3,5):", p))
                .child(dialog.slides.clone());
        } else if dialog.kind == SlideDialogKind::Paragraph {
            if let Some(paragraph) = &dialog.paragraph {
                content = content.child(paragraph.body(p));
            }
        } else if matches!(
            dialog.kind,
            SlideDialogKind::RenameShape
                | SlideDialogKind::RenameLayout
                | SlideDialogKind::RenameSection
        ) {
            content = content
                .child(ui::caption("Name", p))
                .child(dialog.name.clone());
        } else if dialog.kind == SlideDialogKind::Table {
            content = content
                .child(ui::caption("Number of columns:", p))
                .child(dialog.name.clone())
                .child(ui::caption("Number of rows:", p))
                .child(dialog.slides.clone());
        } else if dialog.kind == SlideDialogKind::Comment {
            content = content.child(div().h(scaled(120.)).child(dialog.name.clone()));
        } else if matches!(
            dialog.kind,
            SlideDialogKind::Spelling | SlideDialogKind::Accessibility
        ) {
            if dialog.results.is_empty() {
                content = content.child(if dialog.kind == SlideDialogKind::Spelling {
                    "The spelling check is complete. No issues found."
                } else { "No accessibility issues found. People with disabilities should not have difficulty reading this document." });
            }
            for (index, item) in dialog.results.iter().enumerate() {
                let slide = item["slide"].as_u64().unwrap_or(0);
                let shape = item.get("shape").cloned();
                let description = if dialog.kind == SlideDialogKind::Spelling {
                    format!(
                        "Slide {}: “{}”",
                        slide + 1,
                        item["word"].as_str().unwrap_or("")
                    )
                } else {
                    format!(
                        "Slide {}: {}{}",
                        slide + 1,
                        item["issue"].as_str().unwrap_or(""),
                        item["name"]
                            .as_str()
                            .map(|name| format!(" — {name}"))
                            .unwrap_or_default()
                    )
                };
                content = content.child(
                    ui::row()
                        .w_full()
                        .child(div().flex_1().min_w_0().child(description))
                        .child(
                            button(("slide-review-go", index), "Go to", p, ButtonVariant::Ghost)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.command("slide.go", json!({"index":slide}), cx);
                                    if let Some(shape) = &shape {
                                        this.command("edit.select", json!({"ids":[shape]}), cx);
                                    }
                                })),
                        ),
                );
            }
        } else if dialog.kind == SlideDialogKind::Language {
            content = content.child("Mark selected text as:");
            for (index, language) in [
                "English (United States)",
                "English (United Kingdom)",
                "Español",
                "Français",
                "Deutsch",
                "Italiano",
                "Português",
                "日本語",
                "中文",
                "العربية",
            ]
            .into_iter()
            .enumerate()
            {
                // The original language dialog only displays its language selection.
                content = content.child(
                    button(
                        ("slide-language", index),
                        language,
                        p,
                        if index == 0 {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .justify_start(),
                );
            }
        } else {
            content = content.child(ui::section_header("Show type", p));
            for (index, (label, value)) in [
                ("Presented by a speaker (full screen)", "speaker"),
                ("Browsed by an individual (window)", "browsed"),
                ("Browsed at a kiosk (full screen)", "kiosk"),
            ]
            .into_iter()
            .enumerate()
            {
                let selected = dialog.settings.show_type == value;
                content = content.child(
                    button(("slide-show-type", index), "", p, ButtonVariant::Ghost)
                        .justify_start()
                        .child(ui::icon(
                            if selected { "circle-dot" } else { "circle" },
                            p.ink,
                            16.,
                        ))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(dialog) = &mut this.slides_ui.dialog {
                                dialog.settings.show_type = value.into();
                            }
                            cx.notify();
                        })),
                );
            }
            for (index, (label, selected)) in [
                (
                    "Loop continuously until 'Esc'",
                    dialog.settings.loop_until_esc,
                ),
                ("Show without narration", dialog.settings.without_narration),
                ("Show without animation", dialog.settings.without_animation),
                ("Use timings, if present", dialog.settings.use_timings),
            ]
            .into_iter()
            .enumerate()
            {
                content = content.child(
                    button(("slide-show-option", index), "", p, ButtonVariant::Ghost)
                        .justify_start()
                        .child(ui::icon(
                            if selected { "check" } else { "square" },
                            p.ink,
                            16.,
                        ))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(dialog) = &mut this.slides_ui.dialog {
                                let value = match index {
                                    0 => &mut dialog.settings.loop_until_esc,
                                    1 => &mut dialog.settings.without_narration,
                                    2 => &mut dialog.settings.without_animation,
                                    _ => &mut dialog.settings.use_timings,
                                };
                                *value = !*value;
                            }
                            cx.notify();
                        })),
                );
            }
        }
        if let Some(error) = &dialog.error {
            content = content.child(ui::caption(error.clone(), p));
        }
        let width = (f32::from(window.viewport_size().width) - 32.).clamp(240., 575.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .p(scaled(16.))
                .bg(gpui::black().opacity(0.2))
                .key_context("PolymathSlideDialog")
                .tab_group()
                .track_focus(&dialog.focus)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => this.close_slide_dialog(window, cx),
                        "enter" => this.submit_slide_dialog(window, cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                }))
                .child(
                    ui::column()
                        .w(px(width))
                        .max_w_full()
                        .max_h_full()
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_lg()
                        .child(ui::section_header(
                            match dialog.kind {
                                SlideDialogKind::Custom => "Custom Shows",
                                SlideDialogKind::Table => "Insert Table",
                                SlideDialogKind::Hyperlink => "Insert Hyperlink",
                                SlideDialogKind::HeaderFooter => "Header and Footer",
                                SlideDialogKind::SmartArt => "Choose a SmartArt Graphic",
                                SlideDialogKind::Equation => "Equation",
                                SlideDialogKind::Outline => "Slides from Outline",
                                SlideDialogKind::Symbol => "Symbol",
                                SlideDialogKind::Setup => "Set Up Slide Show",
                                SlideDialogKind::Comment => "New Comment",
                                SlideDialogKind::Spelling => "Spelling",
                                SlideDialogKind::Accessibility => "Accessibility Checker",
                                SlideDialogKind::Language => "Language",
                                SlideDialogKind::Paragraph => "Paragraph",
                                SlideDialogKind::RenameShape => "Rename",
                                SlideDialogKind::RenameLayout => "Rename Layout",
                                SlideDialogKind::RenameSection => "Rename Section",
                                SlideDialogKind::AltText => "Alt Text",
                                SlideDialogKind::ChartData => "Edit Data",
                                SlideDialogKind::SlideSize => "Slide Size",
                                SlideDialogKind::Trim => "Trim",
                            },
                            p,
                        ))
                        .child(
                            div()
                                .id("slide-dialog-content")
                                .w_full()
                                .min_w_0()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(content.w_full()),
                        )
                        .child(
                            ui::row()
                                .justify_end()
                                .when(dialog.kind == SlideDialogKind::HeaderFooter, |row| {
                                    row.child(
                                        button(
                                            "slide-footer-all",
                                            "Apply to All",
                                            p,
                                            ButtonVariant::Secondary,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                if let Some(d) = &mut this.slides_ui.dialog {
                                                    d.options["all"] = json!(true);
                                                }
                                                this.submit_slide_dialog(window, cx);
                                            }),
                                        ),
                                    )
                                })
                                .child(
                                    button(
                                        "slide-dialog-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.close_slide_dialog(window, cx),
                                    )),
                                )
                                .child(
                                    button(
                                        "slide-dialog-submit",
                                        match dialog.kind {
                                            SlideDialogKind::Custom => "Create",
                                            SlideDialogKind::RenameShape
                                            | SlideDialogKind::RenameLayout
                                            | SlideDialogKind::RenameSection => "Rename",
                                            SlideDialogKind::Table
                                            | SlideDialogKind::SmartArt
                                            | SlideDialogKind::Equation
                                            | SlideDialogKind::Outline => "Insert",
                                            SlideDialogKind::HeaderFooter => "Apply",
                                            SlideDialogKind::Symbol => "Close",
                                            SlideDialogKind::Comment => "Post",
                                            SlideDialogKind::Spelling
                                            | SlideDialogKind::Accessibility => "Close",
                                            _ => "OK",
                                        },
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.submit_slide_dialog(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
fn custom_show_params(name: &str, slides: &str, count: usize) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a show name.".into());
    }
    let indices = slides
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<usize>()
                .ok()
                .filter(|index| *index > 0 && *index <= count)
                .map(|index| index - 1)
                .ok_or_else(|| {
                    format!("Enter slide numbers from 1 to {count}, separated by commas.")
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"name":name,"slides":indices}))
}
#[cfg(test)]
mod dialog_tests {
    use super::{custom_show_params, json};
    #[test]
    fn custom_show_preserves_requested_order_and_rejects_out_of_bounds() {
        assert_eq!(
            custom_show_params(" Short ", "3,1,3", 3).unwrap(),
            json!({"name":"Short","slides":[2,0,2]})
        );
        for value in ["", "0", "4", "1,no", "1,"] {
            assert!(custom_show_params("Short", value, 3).is_err());
        }
        assert!(custom_show_params(" ", "1", 3).is_err());
    }
}
