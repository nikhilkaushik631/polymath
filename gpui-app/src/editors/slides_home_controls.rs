// Original Home Clipboard/Paragraph groups and the Paragraph options draft.
// Source: slides/crates/ui-egui/src/{ribbon,dialogs}.rs (MIT OR Apache-2.0).
struct SlideParagraphDraft {
    fields: [Entity<TextInput>; 5],
}
impl SlideParagraphDraft {
    fn new(dark: bool, cx: &mut Context<EditorView>) -> Self {
        Self {
            fields: std::array::from_fn(|index| {
                cx.new(|cx| TextInput::new(if index == 4 { "1.0" } else { "0" }, dark, cx))
            }),
        }
    }
    fn params(&self, cx: &App) -> Result<Value, String> {
        let values = std::array::from_fn(|index| self.fields[index].read(cx).text());
        slide_paragraph_params(values)
    }
    fn body(&self, p: Palette) -> Div {
        let mut body = ui::column().w_full().gap(scaled(8.));
        for (label, input) in [
            "Before text (in):",
            "Special — hanging (in):",
            "Spacing before (pt):",
            "Spacing after (pt):",
            "Line spacing (lines):",
        ]
        .into_iter()
        .zip(&self.fields)
        {
            body = body.child(
                ui::row()
                    .w_full()
                    .gap(scaled(10.))
                    .child(ui::caption(label, p).w(scaled(210.)))
                    .child(div().flex_1().min_w_0().child(input.clone())),
            );
        }
        body
    }
}
fn slide_paragraph_params(text: [&str; 5]) -> Result<Value, String> {
    let mut values = [0.; 5];
    for (index, text) in text.into_iter().enumerate() {
        values[index] = text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| "Enter a finite number in every paragraph field.".to_owned())?;
    }
    let indent = values[0] * 72.;
    let hanging = -values[1] * 72.;
    if !indent.is_finite() || !hanging.is_finite() {
        return Err("The indentation is too large.".into());
    }
    Ok(
        json!({"indentLeft":indent,"indentFirst":hanging,"spaceBefore":values[2],"spaceAfter":values[3],"lineSpacing":values[4]}),
    )
}
impl EditorView {
    fn slide_home_enabled(&self, id: &str) -> bool {
        matches!(&self.engine,Engine::Slides(editor)if deckcraft_engine::find_command(id).is_some_and(|command|(command.enabled)(&editor.session).is_ok()))
    }
    fn slide_home_icon(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        active: bool,
        params: Value,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let enabled = self.slide_home_enabled(id);
        button(id, "", p, ButtonVariant::Ghost)
            .w(scaled(25.))
            .h(scaled(25.))
            .p_0()
            .rounded(scaled(3.))
            .when(active, |b| b.bg(p.accent.opacity(0.12)))
            .opacity(if enabled { 1. } else { 0.4 })
            .child(slides_icon(icon, p.ink, 16.))
            .tooltip(move |_, cx| ui::tooltip(label, p, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if enabled {
                    this.slide_action(id, params.clone(), cx);
                }
            }))
    }
    fn slide_home_menu(
        &self,
        id: &'static str,
        title: &'static str,
        icon: &'static str,
        enabled: bool,
        choices: Vec<(String, &'static str, Value)>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(id, "", p, ButtonVariant::Ghost)
            .w(scaled(25.))
            .h(scaled(25.))
            .p_0()
            .rounded(scaled(3.))
            .opacity(if enabled { 1. } else { 0.4 })
            .child(slides_icon(icon, p.ink, 15.))
            .tooltip(move |_, cx| ui::tooltip(title, p, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if enabled {
                    this.slides_ui.menu = Some(SlideMenu {
                        title,
                        choices: choices.clone(),
                    });
                    cx.notify();
                }
            }))
    }
    fn slides_clipboard_group(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let paste_enabled = self.slide_home_enabled("edit.paste");
        let painter_enabled = self.slide_home_enabled("format.painter");
        let painter_active =
            matches!(&self.engine,Engine::Slides(editor)if editor.session.painter.is_some());
        let paste = ui::row()
            .gap_0()
            .child(
                self.show_start_button("home-paste", "Paste", "paste", p)
                    .opacity(if paste_enabled { 1. } else { 0.4 })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if paste_enabled {
                            this.slide_action("edit.paste", json!({}), cx);
                        }
                    })),
            )
            .child(
                self.slide_home_menu(
                    "home-paste-menu",
                    "Paste",
                    "chevron-down",
                    paste_enabled,
                    vec![
                        ("Paste".into(), "edit.paste", json!({})),
                        (
                            "Paste and Match Formatting".into(),
                            "edit.pasteText",
                            json!({}),
                        ),
                        ("Paste Formatting".into(), "format.painterApply", json!({})),
                    ],
                    p,
                    cx,
                )
                .w(scaled(14.))
                .h(scaled(53.)),
            );
        let mut tools = ui::column().gap_0();
        for (id, label, icon) in [("edit.cut", "Cut", "cut"), ("edit.copy", "Copy", "copy")] {
            let enabled = self.slide_home_enabled(id);
            tools = tools.child(
                button(id, "", p, ButtonVariant::Ghost)
                    .h(scaled(19.))
                    .px(scaled(4.))
                    .gap(scaled(5.))
                    .justify_start()
                    .opacity(if enabled { 1. } else { 0.4 })
                    .child(slides_icon(icon, p.ink, 14.))
                    .child(div().text_size(scaled(11.)).child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if enabled {
                            this.slide_action(id, json!({}), cx);
                        }
                    })),
            );
        }
        tools = tools.child(
            button("home-format-painter", "", p, ButtonVariant::Ghost)
                .h(scaled(19.))
                .px(scaled(4.))
                .gap(scaled(5.))
                .justify_start()
                .opacity(if painter_enabled { 1. } else { 0.4 })
                .when(painter_active, |b| b.bg(p.accent.opacity(0.12)))
                .child(slides_icon("format-painter", p.ink, 14.))
                .child(div().text_size(scaled(11.)).child("Format"))
                .tooltip(move |_, cx| {
                    ui::tooltip("Format Painter (double-click to keep it on)", p, cx)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        if !painter_enabled {
                            return;
                        }
                        if event.click_count >= 2 {
                            this.command("format.painter", json!({"sticky":true}), cx);
                        } else if let Engine::Slides(editor) = &mut this.engine {
                            if editor.session.painter.is_some() {
                                editor.session.painter = None;
                                cx.notify();
                            } else {
                                this.command("format.painter", json!({}), cx);
                            }
                        }
                        cx.stop_propagation();
                    }),
                ),
        );
        slide_home_group(
            "Clipboard",
            ui::row().gap(scaled(3.)).child(paste).child(tools),
            p,
        )
    }
    fn slides_paragraph_group(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let state = match &mut self.engine {
            Engine::Slides(editor) => editor
                .command("format.state", json!({}))
                .unwrap_or(Value::Null),
            _ => Value::Null,
        };
        let enabled = self.slide_home_enabled("format.bullets");
        let mut bullets = vec![("None".into(), "format.bullets", json!({"on":false}))];
        bullets.extend(
            ["•", "○", "■", "□", "◆", "➢", "✓", "–", "★"]
                .into_iter()
                .map(|ch| {
                    (
                        format!("{ch}  Bullet"),
                        "format.bullets",
                        json!({"on":true,"char":ch}),
                    )
                }),
        );
        let mut numbering = vec![("None".into(), "format.numbering", json!({"on":false}))];
        numbering.extend(
            [
                ("1. 2. 3.", "arabicPeriod"),
                ("1) 2) 3)", "arabicParenR"),
                ("I. II. III.", "romanUcPeriod"),
                ("i. ii. iii.", "romanLcPeriod"),
                ("A. B. C.", "alphaUcPeriod"),
                ("a) b) c)", "alphaLcParenR"),
                ("a. b. c.", "alphaLcPeriod"),
            ]
            .into_iter()
            .map(|(label, scheme)| {
                (
                    label.into(),
                    "format.numbering",
                    json!({"on":true,"scheme":scheme}),
                )
            }),
        );
        let mut spacing = [1., 1.5, 2., 2.5, 3.]
            .into_iter()
            .map(|value| {
                (
                    format!("{value:.1}"),
                    "format.lineSpacing",
                    json!({"lines":value}),
                )
            })
            .collect::<Vec<_>>();
        spacing.push(("Line Spacing Options…".into(), "ui.paragraph", json!({})));
        let top = ui::row()
            .gap(scaled(1.))
            .child(self.slide_home_icon(
                "format.bullets",
                "Bullets",
                "bullets",
                state["bullets"].as_bool().unwrap_or(false),
                json!({}),
                p,
                cx,
            ))
            .child(
                self.slide_home_menu(
                    "home-bullets-menu",
                    "Bullets",
                    "chevron-down",
                    enabled,
                    bullets,
                    p,
                    cx,
                )
                .w(scaled(12.)),
            )
            .child(self.slide_home_icon(
                "format.numbering",
                "Numbering",
                "numbering",
                state["numbering"].as_bool().unwrap_or(false),
                json!({}),
                p,
                cx,
            ))
            .child(
                self.slide_home_menu(
                    "home-numbering-menu",
                    "Numbering",
                    "chevron-down",
                    enabled,
                    numbering,
                    p,
                    cx,
                )
                .w(scaled(12.)),
            )
            .child(self.slide_home_icon(
                "format.outdent",
                "Decrease List Level",
                "decrease-indent",
                false,
                json!({}),
                p,
                cx,
            ))
            .child(self.slide_home_icon(
                "format.indent",
                "Increase List Level",
                "increase-indent",
                false,
                json!({}),
                p,
                cx,
            ))
            .child(self.slide_home_menu(
                "home-line-spacing",
                "Line Spacing",
                "line-spacing",
                enabled,
                spacing,
                p,
                cx,
            ))
            .child(
                self.slide_home_menu(
                    "home-columns",
                    "Columns",
                    "columns",
                    enabled,
                    (1..=3)
                        .map(|count| {
                            (
                                format!("{count} Column{}", if count > 1 { "s" } else { "" }),
                                "format.columns",
                                json!({"count":count,"spacing":18}),
                            )
                        })
                        .collect(),
                    p,
                    cx,
                ),
            );
        let mut bottom = ui::row().gap(scaled(1.));
        let alignment = state["align"].as_str().unwrap_or("");
        for (id, label, icon, value) in [
            ("format.alignLeft", "Align Left", "align-left", "l"),
            ("format.alignCenter", "Center", "align-center", "ctr"),
            ("format.alignRight", "Align Right", "align-right", "r"),
            ("format.justify", "Justify", "justify", "just"),
        ] {
            bottom = bottom.child(self.slide_home_icon(
                id,
                label,
                icon,
                alignment == value,
                json!({}),
                p,
                cx,
            ));
        }
        bottom = bottom
            .child(
                self.slide_home_menu(
                    "home-text-direction",
                    "Text Direction",
                    "text-direction",
                    enabled,
                    [
                        ("Horizontal", "horizontal"),
                        ("Rotate all text 90°", "rotate90"),
                        ("Rotate all text 270°", "rotate270"),
                        ("Stacked", "stacked"),
                    ]
                    .into_iter()
                    .map(|(label, dir)| (label.into(), "format.direction", json!({"dir":dir})))
                    .collect(),
                    p,
                    cx,
                ),
            )
            .child(
                self.slide_home_menu(
                    "home-text-anchor",
                    "Align Text",
                    "align-text",
                    enabled,
                    [("Top", "top"), ("Middle", "middle"), ("Bottom", "bottom")]
                        .into_iter()
                        .map(|(label, anchor)| {
                            (label.into(), "format.anchor", json!({"anchor":anchor}))
                        })
                        .collect(),
                    p,
                    cx,
                ),
            );
        slide_home_group(
            "Paragraph",
            ui::column().gap(scaled(3.)).child(top).child(bottom),
            p,
        )
    }
    fn slides_home_action(
        &mut self,
        command: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if command != "ui.paragraph" {
            return false;
        }
        self.open_slide_dialog(SlideDialogKind::Paragraph, window, cx);
        true
    }
}
fn slide_home_group(label: &'static str, controls: impl IntoElement, p: Palette) -> Div {
    ui::column()
        .flex_shrink_0()
        .gap(scaled(5.))
        .pr(scaled(12.))
        .border_r_1()
        .border_color(p.line)
        .child(controls)
        .child(
            div()
                .text_center()
                .text_size(scaled(10.))
                .text_color(p.muted)
                .child(label),
        )
}
#[cfg(test)]
mod home_tests {
    use super::slide_paragraph_params;
    #[test]
    fn paragraph_dialog_converts_inches_without_changing_spacing_units() {
        let params = slide_paragraph_params(["1.25", "0.5", "6", "12", "1.5"]).unwrap();
        assert_eq!(params["indentLeft"], 90.);
        assert_eq!(params["indentFirst"], -36.);
        assert_eq!(params["spaceBefore"], 6.);
        assert_eq!(params["spaceAfter"], 12.);
        assert_eq!(params["lineSpacing"], 1.5);
        for bad in ["NaN", "inf", "1e309", "no"] {
            assert!(slide_paragraph_params([bad, "0", "0", "0", "1"]).is_err());
        }
    }
}
