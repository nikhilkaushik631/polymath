//! Original print control groups, with bounded scrolling at narrow window sizes.
use super::*;
use model::{Binding, BookletSubset, Content, Orientation, PAPERS, PageOrder, SizeMode, Subset};

impl PdfView {
    fn print_choice<T: Clone + PartialEq + 'static, F: Fn(&mut PrintDraft, T) + Clone + 'static>(
        &self,
        key: impl Into<String>,
        label: &str,
        current: T,
        choices: Vec<(T, String)>,
        set: F,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        let key = key.into();
        let Some(dialog) = &self.print_dialog else {
            return div().into_any_element();
        };
        let selected = choices
            .iter()
            .find(|(value, _)| *value == current)
            .map(|(_, name)| name.clone())
            .unwrap_or_default();
        let open = dialog.choice.as_deref() == Some(key.as_str());
        let toggle = key.clone();
        let mut control = div()
            .flex()
            .flex_col()
            .gap(scaled(4.))
            .min_w_0()
            .child(ui::caption(label.to_owned(), p))
            .child(
                ui::button(
                    SharedString::from(format!("print-choice-{key}")),
                    format!("{selected} ▾"),
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.busy {
                        if let Some(dialog) = &mut this.print_dialog {
                            dialog.choice = if dialog.choice.as_ref() == Some(&toggle) {
                                None
                            } else {
                                Some(toggle.clone())
                            };
                        }
                        cx.notify();
                    }
                })),
            );
        if open {
            let mut menu = div()
                .id(SharedString::from(format!("print-choice-menu-{key}")))
                .flex()
                .flex_col()
                .max_h(scaled(160.))
                .overflow_y_scroll()
                .bg(p.canvas)
                .border_1()
                .border_color(p.line)
                .rounded(scaled(6.));
            for (index, (value, name)) in choices.into_iter().enumerate() {
                let set = set.clone();
                let active = value == current;
                menu = menu.child(
                    ui::button(
                        SharedString::from(format!("print-option-{key}-{index}")),
                        name,
                        p,
                        if active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_print(|draft| set(draft, value.clone()), cx)
                    })),
                );
            }
            control = control.child(menu);
        }
        control.into_any_element()
    }
    fn print_toggle(
        &self,
        key: &'static str,
        label: &str,
        value: bool,
        set: fn(&mut PrintDraft, bool),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        ui::button(
            key,
            format!("{} {label}", if value { "☑" } else { "☐" }),
            self.palette(),
            ButtonVariant::Ghost,
        )
        .on_click(
            cx.listener(move |this, _, _, cx| this.change_print(|draft| set(draft, !value), cx)),
        )
        .into_any_element()
    }
    fn print_number(&self, key: &'static str, label: &str) -> AnyElement {
        let mut row = div()
            .flex()
            .flex_col()
            .gap(scaled(4.))
            .w(scaled(115.))
            .min_w_0()
            .child(ui::caption(label.to_owned(), self.palette()));
        if let Some(input) = self
            .print_dialog
            .as_ref()
            .and_then(|dialog| dialog.inputs.get(key))
        {
            row = row.child(input.clone());
        }
        row.into_any_element()
    }
    fn print_radio<T: Copy + PartialEq + 'static>(
        &self,
        key: &'static str,
        options: &[(T, &'static str)],
        current: T,
        set: fn(&mut PrintDraft, T),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        let mut row = div().flex().flex_wrap().gap(scaled(4.));
        for (index, (value, label)) in options.iter().enumerate() {
            let value = *value;
            row = row.child(
                ui::button(
                    (key, index),
                    *label,
                    p,
                    if current == value {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_print(|draft| set(draft, value), cx)
                })),
            );
        }
        row.into_any_element()
    }
    pub(in crate::pdf_view) fn print_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(dialog) = &self.print_dialog else {
            return div().into_any_element();
        };
        let d = &dialog.draft;
        let p = self.palette();
        let narrow = f32::from(window.viewport_size().width) < 1000.;
        macro_rules! choices {
            ($items:expr) => {
                $items
                    .into_iter()
                    .map(|(value, label)| (value, label.to_string()))
                    .collect()
            };
        }
        let mut settings = div().flex().flex_col().gap(scaled(10.)).min_w_0().flex_1();
        let mut printers = d
            .printers
            .iter()
            .map(|printer| {
                (
                    Some(printer.name.clone()),
                    format!(
                        "{}{}",
                        printer.name,
                        if printer.default { " (default)" } else { "" }
                    ),
                )
            })
            .collect::<Vec<_>>();
        printers.push((None, "Save as PDF".into()));
        settings = settings.child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap(scaled(8.))
                .child(self.print_choice(
                    "printer",
                    "Printer",
                    d.printer.clone(),
                    printers,
                    |d, value| {
                        d.printer = value;
                        d.show_driver_options = false;
                    },
                    cx,
                ))
                .child(
                    ui::button(
                        "print-properties",
                        "Properties…",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .opacity(if d.printer.is_some() { 1. } else { 0.4 })
                    .on_click(cx.listener(|this, _, _, cx| this.print_options(cx))),
                ),
        );
        if dialog.printers_loading {
            settings = settings.child(ui::caption("Finding printers…", p));
        }
        if dialog.properties_loading {
            settings = settings.child(ui::caption("Reading printer properties…", p));
        }
        if d.show_driver_options {
            let mut driver = div()
                .flex()
                .flex_col()
                .gap(scaled(6.))
                .p(scaled(10.))
                .bg(p.canvas)
                .rounded(scaled(6.))
                .child(
                    div()
                        .text_size(scaled(13.))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child("Printer properties"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(6.))
                        .child(
                            ui::button(
                                "print-driver-reset",
                                "Reset to printer defaults",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.change_print(|d| d.driver_choices.clear(), cx)
                            })),
                        )
                        .child(
                            ui::button("print-driver-done", "Done", p, ButtonVariant::Secondary)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.change_print(|d| d.show_driver_options = false, cx)
                                })),
                        ),
                );
            if let Some((_, options)) = &d.driver_options {
                if options.is_empty() {
                    driver = driver.child(ui::caption(
                        "This printer offers no settings of its own.",
                        p,
                    ));
                }
                let mut group = "";
                for option in options {
                    if option.group != group {
                        group = &option.group;
                        if !group.is_empty() {
                            driver = driver.child(ui::caption(group.to_owned(), p));
                        }
                    }
                    let current = d
                        .driver_choices
                        .get(&option.key)
                        .cloned()
                        .unwrap_or_else(|| option.default.clone());
                    let key = option.key.clone();
                    let default = option.default.clone();
                    driver = driver.child(self.print_choice(
                        format!("driver-{}", option.key),
                        &option.label,
                        current,
                        option.choices.clone(),
                        move |d, value| {
                            if value == default {
                                d.driver_choices.remove(&key);
                            } else {
                                d.driver_choices.insert(key.clone(), value);
                            }
                        },
                        cx,
                    ));
                }
            }
            settings = settings.child(driver);
        }
        settings = settings
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .gap(scaled(8.))
                    .child(self.print_number("copies", "Copies"))
                    .child(self.print_toggle(
                        "print-collate",
                        "Collate",
                        d.collate,
                        |d, v| d.collate = v,
                        cx,
                    ))
                    .child(self.print_toggle(
                        "print-gray",
                        "Print in grayscale",
                        d.grayscale,
                        |d, v| d.grayscale = v,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(scaled(8.))
                    .child(self.print_choice(
                        "duplex",
                        "Two-sided",
                        d.duplex,
                        choices!([
                            (spool::Duplex::Off, "Off"),
                            (spool::Duplex::LongEdge, "Flip on long edge"),
                            (spool::Duplex::ShortEdge, "Flip on short edge")
                        ]),
                        |d, v| d.duplex = v,
                        cx,
                    ))
                    .child(
                        self.print_choice(
                            "paper",
                            "Paper",
                            d.paper,
                            PAPERS
                                .iter()
                                .enumerate()
                                .map(|(index, (name, _))| (index, (*name).to_owned()))
                                .collect(),
                            |d, v| d.paper = v,
                            cx,
                        ),
                    ),
            )
            .child(print_section("Pages to Print", p))
            .child(self.print_radio(
                "print-which",
                &[
                    (Which::All, "All"),
                    (Which::Current, "Current page"),
                    (Which::Range, "Pages"),
                ],
                d.which,
                |d, v| d.which = v,
                cx,
            ));
        if d.which == Which::Range {
            if let Some(input) = dialog.inputs.get("range") {
                settings = settings.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(scaled(4.))
                        .child(ui::caption("Page numbers or labels, for example 1–3, 5", p))
                        .child(input.clone()),
                );
            }
        }
        if !d.selected.is_empty() {
            settings = settings.child(self.print_radio(
                "print-selected",
                &[(Which::Selected, "Selected pages")],
                d.which,
                |d, v| d.which = v,
                cx,
            ));
        }
        settings = settings
            .child(self.print_choice(
                "subset",
                "More options",
                d.subset,
                choices!([
                    (Subset::All, "All pages in range"),
                    (Subset::Odd, "Odd pages only"),
                    (Subset::Even, "Even pages only")
                ]),
                |d, v| d.subset = v,
                cx,
            ))
            .child(self.print_toggle(
                "print-reverse",
                "Reverse pages",
                d.reverse,
                |d, v| d.reverse = v,
                cx,
            ))
            .child(print_section("Page Sizing & Handling", p))
            .child(self.print_radio(
                "print-handling",
                &[
                    (Handling::Size, "Size"),
                    (Handling::Poster, "Poster"),
                    (Handling::Multiple, "Multiple"),
                    (Handling::Booklet, "Booklet"),
                ],
                d.handling,
                |d, v| d.handling = v,
                cx,
            ));
        match d.handling {
            Handling::Size => {
                settings = settings.child(self.print_radio(
                    "print-size",
                    &[
                        (SizeMode::Fit, "Fit"),
                        (SizeMode::Actual, "Actual size"),
                        (SizeMode::Shrink, "Shrink oversized pages"),
                        (SizeMode::Custom(100.), "Custom scale"),
                    ],
                    if matches!(d.size, SizeMode::Custom(_)) {
                        SizeMode::Custom(100.)
                    } else {
                        d.size
                    },
                    |d, v| d.size = v,
                    cx,
                ));
                if matches!(d.size, SizeMode::Custom(_)) {
                    settings = settings.child(self.print_number("custom", "Custom scale (%)"));
                }
            }
            Handling::Poster => {
                settings = settings
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(10.))
                            .child(self.print_number("poster", "Tile scale (%)"))
                            .child(self.print_number("overlap", "Overlap (pt)")),
                    )
                    .child(self.print_toggle(
                        "print-cut-marks",
                        "Cut marks",
                        d.cut_marks,
                        |d, v| d.cut_marks = v,
                        cx,
                    ));
            }
            Handling::Multiple => {
                settings = settings
                    .child(
                        self.print_choice(
                            "per-sheet",
                            "Pages per sheet",
                            d.per_sheet,
                            [2, 4, 6, 9, 16]
                                .into_iter()
                                .map(|n| (n, n.to_string()))
                                .collect(),
                            |d, v| d.per_sheet = v,
                            cx,
                        ),
                    )
                    .child(self.print_choice(
                        "page-order",
                        "Page order",
                        d.order,
                        choices!([
                            (PageOrder::Horizontal, "Horizontal"),
                            (PageOrder::HorizontalReversed, "Horizontal reversed"),
                            (PageOrder::Vertical, "Vertical"),
                            (PageOrder::VerticalReversed, "Vertical reversed"),
                            (PageOrder::CutStack, "Cut and stack")
                        ]),
                        |d, v| d.order = v,
                        cx,
                    ))
                    .child(self.print_toggle(
                        "print-border",
                        "Print page border",
                        d.border,
                        |d, v| d.border = v,
                        cx,
                    ))
                    .child(self.print_toggle(
                        "print-rotate",
                        "Auto-rotate pages",
                        d.auto_rotate,
                        |d, v| d.auto_rotate = v,
                        cx,
                    ));
                if d.order == PageOrder::CutStack {
                    settings=settings.child(ui::caption("Print single-sided. Keep sheets in order, cut at the marks, then stack piles left to right, top to bottom.",p));
                }
            }
            Handling::Booklet => {
                settings = settings
                    .child(self.print_choice(
                        "booklet-subset",
                        "Booklet subset",
                        d.booklet_subset,
                        choices!([
                            (BookletSubset::BothSides, "Both sides"),
                            (BookletSubset::FrontOnly, "Front side only"),
                            (BookletSubset::BackOnly, "Back side only")
                        ]),
                        |d, v| d.booklet_subset = v,
                        cx,
                    ))
                    .child(self.print_choice(
                        "binding",
                        "Binding",
                        d.binding,
                        choices!([(Binding::Left, "Left"), (Binding::Right, "Right")]),
                        |d, v| d.binding = v,
                        cx,
                    ));
            }
        }
        settings = settings
            .child(ui::caption("Orientation", p))
            .child(self.print_radio(
                "print-orientation",
                &[
                    (Orientation::Auto, "Auto portrait/landscape"),
                    (Orientation::Portrait, "Portrait"),
                    (Orientation::Landscape, "Landscape"),
                ],
                d.orientation,
                |d, v| d.orientation = v,
                cx,
            ))
            .child(self.print_choice(
                "content",
                "Comments & Forms",
                d.content,
                choices!([
                    (Content::Document, "Document"),
                    (Content::DocumentAndMarkups, "Document and markups"),
                    (Content::DocumentAndStamps, "Document and stamps"),
                    (Content::FormFieldsOnly, "Form fields only")
                ]),
                |d, v| d.content = v,
                cx,
            ));
        let mut preview = div()
            .flex()
            .flex_col()
            .gap(scaled(8.))
            .flex_shrink_0()
            .max_w_full()
            .w(scaled(320.));
        let mut paper = div()
            .flex()
            .items_center()
            .justify_center()
            .h(scaled(380.))
            .flex_shrink_0()
            .w_full()
            .p(scaled(12.))
            .bg(p.canvas)
            .rounded(scaled(6.));
        paper = if let Some(image) = &dialog.preview {
            paper.child(
                gpui::img(image.clone())
                    .w_full()
                    .h(scaled(356.))
                    .object_fit(ObjectFit::Contain),
            )
        } else {
            paper.child(ui::caption(
                if dialog.rendering {
                    "Preparing preview…"
                } else {
                    "Preview unavailable"
                },
                p,
            ))
        };
        preview = preview
            .child(paper)
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap(scaled(8.))
                    .child(
                        ui::button("print-preview-prev", "‹", p, ButtonVariant::Ghost)
                            .opacity(if d.sheet > 0 { 1. } else { 0.4 })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(dialog) = &mut this.print_dialog {
                                    dialog.draft.sheet = dialog.draft.sheet.saturating_sub(1);
                                }
                                this.refresh_print_preview(cx);
                            })),
                    )
                    .child(format!(
                        "{} / {}",
                        if dialog.sheet_count == 0 {
                            0
                        } else {
                            d.sheet + 1
                        },
                        dialog.sheet_count
                    ))
                    .child(
                        ui::button("print-preview-next", "›", p, ButtonVariant::Ghost)
                            .opacity(if d.sheet + 1 < dialog.sheet_count {
                                1.
                            } else {
                                0.4
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(dialog) = &mut this.print_dialog {
                                    dialog.draft.sheet = (dialog.draft.sheet + 1)
                                        .min(dialog.sheet_count.saturating_sub(1));
                                }
                                this.refresh_print_preview(cx);
                            })),
                    ),
            )
            .child(ui::caption(
                format!(
                    "Paper: {:.2} × {:.2} inches",
                    PAPERS[d.paper.min(PAPERS.len() - 1)].1.0 / 72.,
                    PAPERS[d.paper.min(PAPERS.len() - 1)].1.1 / 72.
                ),
                p,
            ));
        let mut body = div()
            .id("pdf-print-body")
            .flex()
            .items_start()
            .min_h_0()
            .overflow_y_scroll()
            .gap(scaled(12.));
        if narrow {
            body = body.flex_col();
            settings = settings.flex_none().w_full();
        }
        body = body.child(settings).child(preview);
        let mut card = div()
            .flex()
            .flex_col()
            .w(scaled(856.))
            .max_w_full()
            .max_h_full()
            .min_h_0()
            .p(scaled(18.))
            .gap(scaled(12.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .rounded(scaled(8.))
            .shadow_lg()
            .child(
                div()
                    .text_size(scaled(18.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .flex_shrink_0()
                    .child("Print"),
            )
            .child(body);
        if let Some(error) = &dialog.error {
            card = card.child(ui::caption(error.clone(), p));
        }
        if self.busy {
            card = card.child(ui::caption("Preparing print output…", p));
        }
        let valid = !self.busy && dialog.sheet_count > 0;
        card = card.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .flex_shrink_0()
                .child(
                    ui::button("print-cancel", "Cancel", p, ButtonVariant::Secondary)
                        .opacity(if self.busy { 0.4 } else { 1. })
                        .on_click(
                            cx.listener(|this, _, window, cx| this.close_print_dialog(window, cx)),
                        ),
                )
                .child(
                    ui::button(
                        "print-submit",
                        if d.printer.is_some() {
                            "Print"
                        } else {
                            "Save as PDF"
                        },
                        p,
                        ButtonVariant::Primary,
                    )
                    .opacity(if valid { 1. } else { 0.4 })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if valid {
                            this.submit_print(cx)
                        }
                    })),
                ),
        );
        div()
            .id("pdf-print-backdrop")
            .key_context("PdfPrint")
            .track_focus(&dialog.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(gpui::black().opacity(0.25))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_print_dialog(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(card)
            .into_any_element()
    }
}

fn print_section(label: &str, p: Palette) -> gpui::Div {
    div()
        .text_size(scaled(10.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(p.muted)
        .child(label.to_uppercase())
}
