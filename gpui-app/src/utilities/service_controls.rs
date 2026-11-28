//! Original Voice settings tabs and explicit local speech controls.
use super::*;
use gpui::{Div, MouseButton, MouseDownEvent, MouseMoveEvent, canvas};

impl ServicesView {
    fn global_dictation_controls(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        use global_dictation::DictationPhase;
        let phase = self.global_dictation.phase();
        let mut panel = components::column()
            .p(scaled(16.0))
            .rounded(scaled(12.0))
            .border_1()
            .border_color(p.accent.opacity(0.35))
            .bg(p.accent.opacity(0.06))
            .child(
                components::row()
                    .flex_wrap()
                    .justify_between()
                    .child(components::section_header("Dictate anywhere", p))
                    .child(
                        components::button(
                            "global-dictation-enable",
                            if self.global_dictation.enabled {
                                "Disable shortcut"
                            } else {
                                "Enable shortcut"
                            },
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.global_dictation
                                .set_enabled(!this.global_dictation.enabled, &this.voice.language);
                            this.global_preferences_changed(cx);
                        })),
                    ),
            )
            .child(
                components::row()
                    .flex_wrap()
                    .child(self.global_dictation.display_shortcut())
                    .child("Hold · speak · release")
                    .child(
                        components::button(
                            "global-dictation-shortcut",
                            "Change",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.shortcut_menu = !this.shortcut_menu;
                            cx.notify();
                        })),
                    ),
            )
            .child(components::caption(self.global_dictation.status.clone(), p));
        if self.shortcut_menu {
            panel = panel.child(
                components::column().gap(scaled(2.0)).children(
                    [
                        ("cmd+option", "⌘ + ⌥"),
                        ("ctrl+option", "⌃ + ⌥"),
                        ("ctrl+shift", "⌃ + ⇧"),
                        ("option+shift", "⌥ + ⇧"),
                        ("cmd+shift", "⌘ + ⇧"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (value, label))| {
                        components::button(
                            ("global-dictation-shortcut-option", index),
                            label,
                            p,
                            if self.global_dictation.shortcut == value {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.global_dictation.shortcut = value.into();
                            this.global_dictation.sync_shortcut();
                            this.shortcut_menu = false;
                            this.global_preferences_changed(cx);
                        }))
                    }),
                ),
            );
        }
        if matches!(
            phase,
            DictationPhase::InputMonitoring | DictationPhase::Accessibility | DictationPhase::Error
        ) {
            panel = panel.child(
                components::button(
                    "global-dictation-check",
                    "Check access",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.global_dictation
                        .set_enabled(false, &this.voice.language);
                    this.global_dictation
                        .set_enabled(true, &this.voice.language);
                    this.global_preferences_changed(cx);
                })),
            );
        }
        if !self.voice.last_transcript.is_empty() {
            panel = panel
                .child(components::caption("Last transcript", p))
                .child(
                    div()
                        .id("global-dictation-transcript")
                        .max_h(scaled(120.0))
                        .overflow_y_scroll()
                        .child(self.voice.last_transcript.clone()),
                );
        }
        panel
    }
    fn set_pace_from_pointer(&mut self, x: gpui::Pixels, cx: &mut Context<Self>) {
        if let Some(bounds) = self
            .pace_bounds
            .get()
            .filter(|b| b.size.width > gpui::px(0.0))
        {
            let ratio = ((x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0);
            let pace = 140 + (ratio * 120.0).round() as u32;
            if pace != self.voice.rate_wpm {
                self.voice.rate_wpm = pace;
                self.preferences_changed(cx);
            }
        }
    }
    pub(super) fn voice_controls(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut panel = components::surface(p).w_full().min_w_0();
        if self.voice.settings_read_aloud {
            panel = panel
                .child(components::section_header("Read aloud", p))
                .child(components::caption(
                    "Choose a voice for documents, selections and text.",
                    p,
                ))
                .child("Reading voice")
                .child(
                    components::button(
                        "voice-choice",
                        format!("{}  ▾", self.voice.voice),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.voice_menu = !this.voice_menu;
                        cx.notify();
                    })),
                );
            if self.voice_menu {
                let choices = self
                    .voice
                    .voices
                    .iter()
                    .map(|(name, language)| (name.clone(), format!("{name} · {language}")))
                    .chain(self.voice.voicebox.profiles.iter().map(|profile| {
                        (
                            format!("voicebox:{}", profile.id),
                            format!("{} · Cloned · {}", profile.name, profile.language),
                        )
                    }));
                panel = panel.child(
                    div()
                        .id("voice-choices")
                        .w_full()
                        .max_h(scaled(250.0))
                        .overflow_y_scroll()
                        .child(components::column().gap(scaled(2.0)).children(
                            choices.enumerate().map(|(index, (value, label))| {
                                components::button(
                                    ("voice-option", index),
                                    label,
                                    p,
                                    if self.voice.voice == value {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .w_full()
                                .justify_start()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.voice.voice = value.clone();
                                        this.voice_menu = false;
                                        this.preferences_changed(cx);
                                    },
                                ))
                            }),
                        )),
                );
            }
            if self.voice.voice == voice::POCKET_VOICE {
                panel = panel.child(components::caption("Fast local playback · 0.85× pace", p));
            } else if !self.voice.voice.starts_with("voicebox:") {
                let bounds = self.pace_bounds.clone();
                let ratio = (self.voice.rate_wpm.clamp(140, 260) - 140) as f32 / 120.0;
                panel = panel
                    .child(format!("Reading pace · {} words/min", self.voice.rate_wpm))
                    .child(
                        div()
                            .id("voice-pace-slider")
                            .tab_index(0)
                            .h(scaled(30.0))
                            .w_full()
                            .cursor_pointer()
                            .focus(move |style| style.border_2().border_color(p.accent))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                    this.set_pace_from_pointer(event.position.x, cx)
                                }),
                            )
                            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    this.set_pace_from_pointer(event.position.x, cx);
                                }
                            }))
                            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                                let next = match event.keystroke.key.as_str() {
                                    "left" | "down" => {
                                        this.voice.rate_wpm.saturating_sub(5).max(140)
                                    }
                                    "right" | "up" => (this.voice.rate_wpm + 5).min(260),
                                    _ => return,
                                };
                                this.voice.rate_wpm = next;
                                this.preferences_changed(cx);
                                cx.stop_propagation();
                            }))
                            .child(
                                canvas(
                                    move |value, _, _| bounds.set(Some(value)),
                                    move |bounds, (), window, _| {
                                        let track = gpui::Bounds::new(
                                            gpui::point(
                                                bounds.origin.x,
                                                bounds.center().y - scaled(2.0),
                                            ),
                                            gpui::size(bounds.size.width, scaled(4.0)),
                                        );
                                        window.paint_quad(gpui::fill(track, p.line));
                                        window.paint_quad(gpui::fill(
                                            gpui::Bounds::new(
                                                track.origin,
                                                gpui::size(
                                                    track.size.width * ratio,
                                                    track.size.height,
                                                ),
                                            ),
                                            p.accent,
                                        ));
                                        let thumb = gpui::Bounds::new(
                                            gpui::point(
                                                bounds.origin.x + bounds.size.width * ratio
                                                    - scaled(4.0),
                                                bounds.center().y - scaled(7.0),
                                            ),
                                            gpui::size(scaled(8.0), scaled(14.0)),
                                        );
                                        window.paint_quad(gpui::fill(thumb, p.accent));
                                    },
                                )
                                .size_full(),
                            ),
                    );
            }
            panel = panel
                .child(components::caption(
                    if self.read_pdf_available {
                        "Read the open PDF from the current page."
                    } else {
                        "Open a PDF in Reader to read a document."
                    },
                    p,
                ))
                .when(self.read_pdf_available, |panel| {
                    panel.child(
                        components::button("voice-read-pdf", "Read PDF", p, ButtonVariant::Primary)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(ReadPdf))),
                    )
                })
                .when(!self.read_pdf_available, |panel| {
                    panel.child(components::disabled_button("Read PDF", p))
                })
                .child("Text to speech")
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex_shrink_0()
                        .child(self.text.clone()),
                )
                .child(
                    components::row()
                        .flex_wrap()
                        .child(
                            components::button(
                                "voice-read",
                                "Speak text",
                                p,
                                ButtonVariant::Primary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.text.read(cx).text().to_owned();
                                if !text.trim().is_empty() {
                                    this.read_text(&text, cx);
                                }
                            })),
                        )
                        .child(
                            components::button(
                                "voice-stop",
                                "Stop reading",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                        ),
                )
                .child(components::caption(self.voice.narration.status.clone(), p));
        } else {
            panel = panel
                .child(self.global_dictation_controls(p, cx))
                .child(components::section_header("Dictation", p))
                .child(components::caption(
                    "Speak naturally. Your words are transcribed on this Mac.",
                    p,
                ))
                .child("Spoken language")
                .child(
                    components::button(
                        "voice-language",
                        format!("{}  ▾", self.voice.language),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.language_menu = !this.language_menu;
                        cx.notify();
                    })),
                );
            if self.language_menu {
                panel = panel.child(
                    div()
                        .id("voice-languages")
                        .max_h(scaled(250.0))
                        .overflow_y_scroll()
                        .child(components::column().gap(scaled(2.0)).children(
                            voice::Voice::languages().iter().enumerate().map(
                                |(index, (label, value))| {
                                    components::button(
                                        ("voice-language-option", index),
                                        *label,
                                        p,
                                        if self.voice.language == *value {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                    )
                                    .justify_start()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.voice.language = (*value).to_owned();
                                            this.language_menu = false;
                                            this.preferences_changed(cx);
                                        },
                                    ))
                                },
                            ),
                        )),
                );
            }
            panel = panel
                .child(
                    components::row()
                        .flex_wrap()
                        .child(
                            components::button(
                                "voice-record",
                                if self.voice.recording() {
                                    "Finish dictation"
                                } else {
                                    "Start dictation"
                                },
                                p,
                                ButtonVariant::Primary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let result = if this.voice.recording() {
                                    this.voice.stop_dictation()
                                } else {
                                    this.voice.start_dictation(this.target.0, this.target.1)
                                };
                                if let Err(error) = result {
                                    this.notice = error;
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            components::button(
                                "voice-stop",
                                "Cancel dictation",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                        ),
                )
                .child("Transcript")
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex_shrink_0()
                        .child(self.text.clone()),
                )
                .child(components::caption(self.voice.notice.clone(), p));
        }
        panel
    }
}
