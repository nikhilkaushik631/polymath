// Original Slides insertion dialogs, adapted from ui-egui/dialogs.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
impl EditorView {
    fn slides_insert_dialog_content(
        &self,
        dialog: &SlideDialog,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut content = ui::column().gap(scaled(8.));
        match dialog.kind {
            SlideDialogKind::Outline => {
                content = content.child("Paste or type an outline. Unindented lines become slide titles; tab-indented lines become bullets.")
                    .child(div().h(scaled(200.)).child(dialog.name.clone()));
            }
            SlideDialogKind::Hyperlink => {
                let mode = dialog.options["mode"].as_str().unwrap_or("url");
                let mut modes = ui::row().flex_wrap();
                for (value, label) in [
                    ("url", "Web Page or File"),
                    ("slide", "This Document"),
                    ("email", "Email Address"),
                ] {
                    modes = modes.child(
                        button(
                            value,
                            label,
                            p,
                            if mode == value {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(d) = &mut this.slides_ui.dialog {
                                let current =
                                    d.options["mode"].as_str().unwrap_or("url").to_owned();
                                if current != "slide" {
                                    d.options[&current] = json!(d.name.read(cx).text());
                                }
                                if value != "slide" {
                                    let text = d.options[value].as_str().unwrap_or("").to_owned();
                                    d.name.update(cx, |input, cx| {
                                        input.set_text(&text, cx);
                                        input.clear_history();
                                    });
                                }
                                d.options["mode"] = json!(value);
                            }
                            cx.notify();
                        })),
                    );
                }
                content = content.child(modes);
                if mode == "slide" {
                    if let Engine::Slides(e) = &self.engine {
                        if let Some(active) = e.session.active() {
                            let mut slides = ui::column().gap(scaled(2.));
                            for (i, slide) in active.doc.slides.iter().enumerate() {
                                slides = slides.child(
                                    button(
                                        ("hyperlink-slide", i),
                                        format!("{}. {}", i + 1, slide.title()),
                                        p,
                                        if dialog.options["slide"].as_u64() == Some(i as u64) {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                    )
                                    .justify_start()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(d) = &mut this.slides_ui.dialog {
                                                d.options["slide"] = json!(i);
                                            }
                                            cx.notify();
                                        },
                                    )),
                                );
                            }
                            content = content.child(
                                div()
                                    .id("hyperlink-slides")
                                    .max_h(scaled(180.))
                                    .overflow_y_scroll()
                                    .child(slides),
                            );
                        }
                    }
                } else {
                    content = content
                        .child(ui::caption(
                            if mode == "email" {
                                "Email address:"
                            } else {
                                "Address:"
                            },
                            p,
                        ))
                        .child(dialog.name.clone());
                }
                content = content
                    .child(ui::caption("ScreenTip:", p))
                    .child(dialog.slides.clone());
            }
            SlideDialogKind::HeaderFooter => {
                for (key, label) in [
                    ("date", "Date and time"),
                    ("slideNumber", "Slide number"),
                    ("footer", "Footer"),
                    ("hideOnTitle", "Don't show on title slide"),
                ] {
                    let selected = dialog.options[key].as_bool().unwrap_or(false);
                    content = content.child(
                        button(key, "", p, ButtonVariant::Ghost)
                            .justify_start()
                            .child(ui::icon(
                                if selected { "check" } else { "square" },
                                p.ink,
                                16.,
                            ))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(d) = &mut this.slides_ui.dialog {
                                    d.options[key] = json!(!selected);
                                }
                                cx.notify();
                            })),
                    );
                    if key == "date" {
                        content = content
                            .child(ui::caption("Fixed date (empty = update automatically):", p))
                            .child(dialog.name.clone());
                    } else if key == "footer" {
                        content = content
                            .child(ui::caption("Footer text:", p))
                            .child(dialog.slides.clone());
                    }
                }
            }
            SlideDialogKind::SmartArt => {
                content = content.child("Pick a graphic; type one item per line.");
                let mut kinds = ui::row().flex_wrap();
                for (kind, label) in [
                    ("list", "Basic List"),
                    ("process", "Basic Process"),
                    ("cycle", "Basic Cycle"),
                    ("hierarchy", "Hierarchy"),
                    ("pyramid", "Pyramid"),
                    ("matrix", "Matrix"),
                ] {
                    kinds = kinds.child(
                        button(
                            kind,
                            label,
                            p,
                            if dialog.options["kind"].as_str() == Some(kind) {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(d) = &mut this.slides_ui.dialog {
                                d.options["kind"] = json!(kind);
                            }
                            cx.notify();
                        })),
                    );
                }
                content = content
                    .child(kinds)
                    .child(div().h(scaled(140.)).child(dialog.name.clone()));
            }
            SlideDialogKind::Equation => {
                content = content
                    .child(
                        "Type an equation in linear form (e.g. a^2+b^2=c^2, x=(-b±√(b^2-4ac))/2a).",
                    )
                    .child(dialog.name.clone());
            }
            SlideDialogKind::Symbol => {
                content = content.child("Click a symbol to insert it at the insertion point.");
                for (g, chars) in [
                    ("Punctuation", "–—‘’“”…•·§¶†‡‰′″‹›«»¡¿"),
                    ("Currency", "$€£¥¢₹₩₽₺₿"),
                    ("Math", "±×÷≠≈≤≥∞√∑∏∫∂∆∇∈∉∩∪⊂⊃∀∃¬∧∨⇒⇔°′"),
                    ("Greek", "αβγδεζηθικλμνξοπρστυφχψωΓΔΘΛΞΠΣΦΨΩ"),
                    ("Arrows", "←↑→↓↔↕⇐⇑⇒⇓↖↗↘↙⟵⟶"),
                    ("Shapes", "■□▪▫▲△▶▷▼▽◀◁◆◇○●◎★☆✓✔✗✘♠♣♥♦"),
                ] {
                    content = content.child(ui::section_header(g, p));
                    let mut symbols = ui::row().flex_wrap().gap(scaled(2.));
                    for (i, c) in chars.chars().enumerate() {
                        symbols = symbols.child(
                            button((g, i), c.to_string(), p, ButtonVariant::Ghost)
                                .w(scaled(30.))
                                .h(scaled(30.))
                                .p_0()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Engine::Slides(e) = &this.engine {
                                        if e.session
                                            .active()
                                            .is_some_and(|s| s.selection.text.is_none())
                                        {
                                            this.command("text.edit", json!({}), cx);
                                        }
                                    }
                                    this.command(
                                        "insert.symbol",
                                        json!({"text":c.to_string()}),
                                        cx,
                                    );
                                })),
                        );
                    }
                    content = content.child(symbols);
                }
            }
            _ => {}
        }
        content
    }
    fn insert_slide_equation(&mut self, text: &str, cx: &mut Context<Self>) {
        let size = match &self.engine {
            Engine::Slides(e) => e.session.active().map(|s| s.doc.slide_size),
            _ => None,
        };
        let Some(size) = size else {
            return;
        };
        for (command, params) in [
            (
                "insert.textBox",
                json!({"rect":[size.width/2.-150.,size.height/2.-25.,300,50],"text":pretty_equation(text)}),
            ),
            ("text.exit", json!({})),
            ("format.font", json!({"family":"Liberation Serif"})),
            ("format.italic", json!({"on":true})),
            ("format.size", json!({"size":28})),
        ] {
            if let Err(error) = self.execute(command, params, cx) {
                self.status = error;
                break;
            }
        }
    }
}

fn pretty_equation(s: &str) -> String {
    let sup = |c: char| match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        'n' => 'ⁿ',
        'i' => 'ⁱ',
        '+' => '⁺',
        '-' => '⁻',
        _ => c,
    };
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '^' => {
                while let Some(&n) = chars.peek() {
                    if n.is_ascii_alphanumeric() || n == '+' || n == '-' {
                        out.push(sup(n));
                        chars.next();
                        if !n.is_ascii_digit() {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            '*' => out.push('·'),
            _ => out.push(c),
        }
    }
    out.replace("sqrt", "√")
        .replace("<=", "≤")
        .replace(">=", "≥")
        .replace("!=", "≠")
        .replace("pi", "π")
        .replace("+-", "±")
}
