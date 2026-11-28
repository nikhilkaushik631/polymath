//! GPUI presentation of the existing Video Studio preview/inspector/timeline.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct TimelineDrag {
    id: u64,
    edge: i8,
    origin: gpui::Pixels,
    pixels_per_second: f64,
    start: f64,
    end: f64,
}
use gpui::{AnyElement, Div};

fn label(text: impl Into<gpui::SharedString>, p: Palette) -> Div {
    let text: gpui::SharedString = text.into();
    div()
        .text_size(scaled(10.0))
        .text_color(p.muted)
        .child(text)
}
fn field(name: &'static str, input: &Entity<TextInput>, p: Palette) -> Div {
    components::column()
        .gap(scaled(4.0))
        .w(scaled(112.0))
        .child(label(name, p))
        .child(input.clone())
}
fn timecode(seconds: f64) -> String {
    let value = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}.{:02}",
        value / 360000,
        (value / 6000) % 60,
        (value / 100) % 60,
        value % 100
    )
}

fn trim_after_drag(start: f64, end: f64, duration: f64, delta: f64, edge: i8) -> (f64, f64) {
    if edge < 0 {
        ((start + delta).clamp(0.0, (end - MIN_TRIM).max(0.0)), end)
    } else {
        (
            start,
            (end + delta).clamp(start + MIN_TRIM, duration.max(start + MIN_TRIM)),
        )
    }
}
impl VideoView {
    fn begin_timeline_drag(&mut self, id: u64, edge: i8, x: gpui::Pixels, cx: &mut Context<Self>) {
        if self.timeline.job.is_some() {
            return;
        }
        let Some(bounds) = self.ruler_bounds.get() else {
            return;
        };
        let Some(clip) = self.timeline.clips.iter().find(|clip| clip.id == id) else {
            return;
        };
        let pixels_per_second =
            f64::from(f32::from(bounds.size.width)) / self.timeline.total_length().max(0.001);
        if pixels_per_second <= 0.0 {
            return;
        }
        self.timeline_drag = Some(TimelineDrag {
            id,
            edge,
            origin: x,
            pixels_per_second,
            start: clip.start,
            end: clip.end,
        });
        self.timeline.pause_preview();
        self.timeline.select_clip(id);
        self.sync_fields(cx);
        cx.notify();
    }

    fn drag_timeline(&mut self, x: gpui::Pixels, cx: &mut Context<Self>) {
        let Some(drag) = self.timeline_drag else {
            return;
        };
        if drag.edge == 0 || self.timeline.job.is_some() {
            return;
        }
        let Some(index) = self
            .timeline
            .clips
            .iter()
            .position(|clip| clip.id == drag.id)
        else {
            self.timeline_drag = None;
            return;
        };
        let Some(probe) = &self.timeline.clips[index].probe else {
            return;
        };
        let delta = f64::from(f32::from(x - drag.origin)) / drag.pixels_per_second;
        let (start, end) = trim_after_drag(drag.start, drag.end, probe.duration, delta, drag.edge);
        self.act(
            move |timeline| timeline.set_clip_trim(index, start, end),
            cx,
        );
    }

    fn end_timeline_drag(&mut self, x: gpui::Pixels, cx: &mut Context<Self>) {
        self.drag_timeline(x, cx);
        let Some(drag) = self.timeline_drag.take() else {
            return;
        };
        if drag.edge != 0 || (x - drag.origin).abs() < scaled(4.0) {
            return;
        }
        let Some(bounds) = self.ruler_bounds.get() else {
            return;
        };
        let Some(from) = self
            .timeline
            .clips
            .iter()
            .position(|clip| clip.id == drag.id)
        else {
            return;
        };
        let time = f64::from(f32::from(x - bounds.origin.x)) / drag.pixels_per_second;
        let destination = self
            .timeline
            .clips
            .iter()
            .enumerate()
            .position(|(index, clip)| {
                time < self.timeline.clip_timeline_start(index) + clip.length() * 0.5
            })
            .unwrap_or(self.timeline.clips.len());
        let insertion = if destination > from {
            destination - 1
        } else {
            destination
        };
        self.act(move |timeline| timeline.move_clip(from, insertion), cx);
    }

    fn sync_title(&mut self, cx: &mut Context<Self>) {
        if let Some(title) = self
            .timeline
            .selected_text
            .and_then(|index| self.timeline.texts.get(index))
        {
            self.title
                .update(cx, |input, cx| input.set_text(&title.text, cx));
            self.title_start.update(cx, |input, cx| {
                input.set_text(&format!("{:.2}", title.start), cx)
            });
            self.title_end.update(cx, |input, cx| {
                input.set_text(&format!("{:.2}", title.end), cx)
            });
            self.title_size
                .update(cx, |input, cx| input.set_text(&title.size.to_string(), cx));
        }
    }
    fn apply_title(&mut self, cx: &mut Context<Self>) {
        let text = self.title.read(cx).text().to_owned();
        let start = self.title_start.read(cx).text().parse::<f64>();
        let end = self.title_end.read(cx).text().parse::<f64>();
        let size = self.title_size.read(cx).text().parse::<u32>();
        self.act(
            move |timeline| {
                let start = start.map_err(|_| "Enter a valid title start time.")?;
                let end = end.map_err(|_| "Enter a valid title end time.")?;
                let size = size.map_err(|_| "Enter a title size from 16 to 96.")?;
                let index = timeline.selected_text.ok_or("Select a title.")?;
                timeline.update_title(index, text, start, end, size)
            },
            cx,
        );
    }
    fn apply_audio(&mut self, cx: &mut Context<Self>) {
        let start = self.audio_start.read(cx).text().parse::<f64>();
        let gain = self.audio_gain.read(cx).text().parse::<f32>();
        self.act(
            move |timeline| {
                let start = start.map_err(|_| "Enter a valid audio start time.")?;
                let gain = gain.map_err(|_| "Enter a level from 0 to 1.")?;
                timeline.update_selected_audio(start, gain)
            },
            cx,
        );
    }
    fn apply_transition(&mut self, kind: TransitionKind, cx: &mut Context<Self>) {
        let duration = self.transition_duration.read(cx).text().parse::<f64>();
        self.act(
            move |timeline| {
                timeline.set_transition(
                    timeline.selected_boundary,
                    kind,
                    duration.map_err(|_| "Enter a transition duration in seconds.")?,
                )
            },
            cx,
        );
    }
    fn trim_controls(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        components::column()
            .gap(scaled(8.0))
            .child(
                components::row()
                    .child(field("IN · seconds", &self.trim_start, p))
                    .child(field("OUT · seconds", &self.trim_end, p)),
            )
            .child(
                components::button(
                    "video-apply-trim",
                    "Apply trim",
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    let start = this.trim_start.read(cx).text().parse::<f64>();
                    let end = this.trim_end.read(cx).text().parse::<f64>();
                    this.act(
                        move |t| {
                            t.trim_selected(
                                start.map_err(|_| "Enter a valid in point.")?,
                                end.map_err(|_| "Enter a valid out point.")?,
                            )
                        },
                        cx,
                    );
                })),
            )
    }
    fn inspector(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut body = components::column().gap(scaled(10.0));
        match self.inspector_panel {
            1 => {
                body = body
                    .child(label("TRANSITIONS", p))
                    .child("Choose a cut, then an effect. The transition overlaps both clips.");
                if self.timeline.transitions.is_empty() {
                    return body.child("Add or split a video clip to create a cut.");
                }
                self.timeline.selected_boundary = self
                    .timeline
                    .selected_boundary
                    .min(self.timeline.transitions.len() - 1);
                for index in 0..self.timeline.transitions.len() {
                    body = body.child(
                        components::button(
                            ("transition-boundary", index),
                            format!("Between clips {} and {}", index + 1, index + 2),
                            p,
                            if index == self.timeline.selected_boundary {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.timeline.selected_boundary = index;
                            let duration = this.timeline.transitions[index].duration;
                            this.transition_duration.update(cx, |input, cx| {
                                input.set_text(&format!("{duration:.1}"), cx)
                            });
                            cx.notify();
                        })),
                    );
                }
                body = body.child(label("EFFECT", p));
                let selected = self.timeline.transitions[self.timeline.selected_boundary].kind;
                body = body.child(components::row().flex_wrap().children(
                    TransitionKind::ALL.iter().enumerate().map(|(index, kind)| {
                        let kind = *kind;
                        components::button(
                            ("transition-effect", index),
                            kind.label(),
                            p,
                            if selected == kind {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.apply_transition(kind, cx)),
                        )
                    }),
                ));
                if selected != TransitionKind::Cut {
                    body = body
                        .child(field("DURATION · seconds", &self.transition_duration, p))
                        .child(
                            components::button(
                                "transition-apply-duration",
                                "Apply duration",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.apply_transition(selected, cx),
                            )),
                        );
                }
            }
            2 => {
                body = body
                    .child(label("TEXT OVERLAYS", p))
                    .child("Place a title over the video for a chosen time range.")
                    .child(
                        components::button(
                            "video-add-title",
                            "+ Add text at playhead",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.act(
                                |t| {
                                    let total = t.total_video_length();
                                    let start = t.playhead.min((total - 0.25).max(0.0));
                                    t.add_text_overlay(
                                        "Your text".into(),
                                        start,
                                        (start + 3.0).min(total),
                                    )
                                },
                                cx,
                            );
                            this.sync_title(cx);
                        })),
                    );
                for (index, overlay) in self.timeline.texts.iter().enumerate() {
                    body = body.child(
                        components::button(
                            ("title-select", index),
                            format!("Title {} · {}", index + 1, overlay.text),
                            p,
                            if self.timeline.selected_text == Some(index) {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.timeline.selected_text = Some(index);
                            this.sync_title(cx);
                            cx.notify();
                        })),
                    );
                }
                if self
                    .timeline
                    .selected_text
                    .is_some_and(|index| index < self.timeline.texts.len())
                {
                    body = body
                        .child(label("TEXT", p))
                        .child(self.title.clone())
                        .child(
                            components::row()
                                .child(field("FROM · seconds", &self.title_start, p))
                                .child(field("TO · seconds", &self.title_end, p)),
                        )
                        .child(field("SIZE · 16–96", &self.title_size, p));
                    body = body
                        .child(
                            components::row().flex_wrap().children(
                                [
                                    TextPlacement::Top,
                                    TextPlacement::Center,
                                    TextPlacement::Bottom,
                                ]
                                .into_iter()
                                .enumerate()
                                .map(|(index, placement)| {
                                    components::button(
                                        ("title-placement", index),
                                        placement.label(),
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.act(
                                                move |t| {
                                                    let title = t
                                                        .selected_text
                                                        .and_then(|index| t.texts.get_mut(index))
                                                        .ok_or("Select a title.")?;
                                                    title.placement = placement;
                                                    t.dirty = true;
                                                    Ok(())
                                                },
                                                cx,
                                            );
                                        },
                                    ))
                                }),
                            ),
                        )
                        .child(
                            components::button(
                                "title-apply",
                                "Apply title",
                                p,
                                ButtonVariant::Primary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.apply_title(cx))),
                        )
                        .child(
                            components::button(
                                "title-delete",
                                "Delete title",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.act(
                                    |t| {
                                        let index = t.selected_text.ok_or("Select a title.")?;
                                        if index >= t.texts.len() {
                                            return Err("Title is unavailable.".into());
                                        }
                                        t.texts.remove(index);
                                        t.selected_text = t.texts.len().checked_sub(1);
                                        t.dirty = true;
                                        Ok(())
                                    },
                                    cx,
                                );
                                this.sync_title(cx);
                            })),
                        );
                } else {
                    body = body.child("No text on this cut yet.");
                }
            }
            _ => {
                body = body.child(label("CLIP PROPERTIES", p));
                let selected = self.timeline.selected_index();
                let selected_label = selected.map_or("Choose clip".into(), |index| {
                    format!(
                        "Clip {} · {}",
                        index + 1,
                        self.timeline.clips[index].filename()
                    )
                });
                body = body.child(label("SELECT CLIP", p)).child(
                    components::button(
                        "video-clip-menu",
                        selected_label,
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.menu = if this.menu == Some("clips") {
                            None
                        } else {
                            Some("clips")
                        };
                        cx.notify();
                    })),
                );
                if self.menu == Some("clips") {
                    for (index, clip) in self.timeline.clips.iter().enumerate() {
                        let id = clip.id;
                        body = body.child(
                            components::button(
                                ("video-choose-clip", index),
                                clip.filename(),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.timeline.select_clip(id);
                                    this.menu = None;
                                    this.sync_fields(cx);
                                    cx.notify();
                                },
                            )),
                        );
                    }
                }
                if selected.is_some() && self.timeline.selected_audio.is_none() {
                    body = body
                        .child(self.trim_controls(p, cx))
                        .child(
                            components::row()
                                .flex_wrap()
                                .child(
                                    components::button(
                                        "video-move-left",
                                        "Move left",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.act(
                                                |t| {
                                                    let i = t
                                                        .selected_index()
                                                        .ok_or("Select a clip.")?;
                                                    t.move_clip(i, i.saturating_sub(1))
                                                },
                                                cx,
                                            )
                                        },
                                    )),
                                )
                                .child(
                                    components::button(
                                        "video-move-right",
                                        "Move right",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.act(
                                                |t| {
                                                    let i = t
                                                        .selected_index()
                                                        .ok_or("Select a clip.")?;
                                                    t.move_clip(i, (i + 1).min(t.clips.len() - 1))
                                                },
                                                cx,
                                            )
                                        },
                                    )),
                                ),
                        )
                        .child(
                            components::button(
                                "video-remove-clip",
                                "Remove clip",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.act(Timeline::delete_selected, cx)
                                }),
                            ),
                        );
                }
                body = body.child(label("AUDIO", p));
                for (index, audio) in self.timeline.audios.iter().enumerate() {
                    let id = audio.id;
                    body = body.child(
                        components::button(
                            ("video-choose-audio", index),
                            audio.filename(),
                            p,
                            if self.timeline.selected_audio == Some(id) {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.timeline.select_audio(id);
                            this.sync_fields(cx);
                            cx.notify();
                        })),
                    );
                }
                if self.timeline.selected_audio.is_some() {
                    body =
                        body.child(field("START · timeline seconds", &self.audio_start, p))
                            .child(self.trim_controls(p, cx))
                            .child(field("LEVEL · 0–1", &self.audio_gain, p))
                            .child(
                                components::button(
                                    "video-audio-apply",
                                    "Apply audio",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.apply_audio(cx))),
                            )
                            .child(
                                components::button(
                                    "video-audio-remove",
                                    "Remove audio",
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| this.act(Timeline::delete_selected, cx),
                                )),
                            );
                }
                body = body
                    .child(
                        components::button(
                            "video-add-audio",
                            "Add audio",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.pick(true, cx))),
                    )
                    .child(
                        components::button(
                            "video-source-audio",
                            if self.timeline.mute_original {
                                "☑ Mute source audio"
                            } else {
                                "☐ Mute source audio"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.act(
                                |t| {
                                    t.set_mute_original(!t.mute_original);
                                    Ok(())
                                },
                                cx,
                            )
                        })),
                    )
                    .child(label("EXPORT", p));
                body = body
                    .child(
                        components::row().flex_wrap().children(
                            [
                                Quality::Original,
                                Quality::High,
                                Quality::Balanced,
                                Quality::Small,
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(index, quality)| {
                                components::button(
                                    ("video-quality", index),
                                    quality.label(),
                                    p,
                                    if self.timeline.quality == quality {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.act(
                                            move |t| {
                                                t.set_quality(quality);
                                                Ok(())
                                            },
                                            cx,
                                        )
                                    },
                                ))
                            }),
                        ),
                    )
                    .child(
                        components::button(
                            "video-destination",
                            if self.timeline.output.is_some() {
                                "Change destination"
                            } else {
                                "Choose destination"
                            },
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.choose_output(cx))),
                    );
                if let Some(path) = &self.timeline.output {
                    body = body.child(label(path.display().to_string(), p));
                }
            }
        }
        body
    }
    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.timeline.playback.playing_or_preparing() {
            self.timeline.pause_preview();
        } else {
            self.frame_time = None;
            self.notice = self.timeline.play_preview().err().unwrap_or_default();
        }
        cx.notify();
    }
    pub fn seek_by(&mut self, seconds: f64, cx: &mut Context<Self>) {
        self.act(
            move |timeline| timeline.seek((timeline.playhead + seconds).max(0.0)),
            cx,
        );
    }
    fn preview(&mut self, height: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let stage_height = (height - 105.0).max(190.0);
        let mut stage = div()
            .relative()
            .h(scaled(stage_height))
            .w_full()
            .rounded(scaled(8.0))
            .overflow_hidden()
            .bg(gpui::rgb(0x0d1216))
            .flex()
            .items_center()
            .justify_center();
        if let Some(image) = self.image.clone() {
            stage = stage.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                        let _ = window.paint_image(fitted, Default::default(), image, 0, false);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        } else {
            stage = stage.child(div().text_color(gpui::rgb(0xa9b4bb)).child(
                if self.timeline.clips.is_empty() {
                    "AUDIO-ONLY CUT"
                } else {
                    "Preparing preview…"
                },
            ));
        }
        if self.still_frame {
            for title in self.timeline.texts.iter().filter(|title| {
                self.timeline.playhead >= title.start && self.timeline.playhead <= title.end
            }) {
                let top = match title.placement {
                    TextPlacement::Top => 0.13,
                    TextPlacement::Center => 0.5,
                    TextPlacement::Bottom => 0.87,
                };
                stage = stage.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(scaled(stage_height * top - 16.0))
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .px(scaled(10.0))
                                .py(scaled(6.0))
                                .rounded(scaled(5.0))
                                .bg(gpui::rgba(0x000000b9))
                                .text_color(gpui::rgb(0xffffff))
                                .text_size(scaled(
                                    (title.size as f32 * stage_height / 720.0).clamp(16.0, 54.0),
                                ))
                                .child(title.text.clone()),
                        ),
                );
            }
        }
        let playing = self.timeline.playback.playing_or_preparing();
        let duration = self.timeline.total_length().max(0.001);
        let ratio = (self.timeline.playhead / duration).clamp(0.0, 1.0) as f32;
        let bounds = std::rc::Rc::new(std::cell::Cell::new(None::<gpui::Bounds<gpui::Pixels>>));
        let click_bounds = bounds.clone();
        let drag_bounds = bounds.clone();
        let seek = div()
            .id("cut-preview-seek")
            .h(scaled(24.0))
            .w_full()
            .cursor_pointer()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    if let Some(bounds) = click_bounds.get() {
                        let ratio = ((event.position.x - bounds.origin.x) / bounds.size.width)
                            .clamp(0.0, 1.0);
                        this.act(move |t| t.seek(f64::from(ratio) * t.total_length()), cx);
                    }
                }),
            )
            .on_mouse_move(
                cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                    if event.pressed_button == Some(gpui::MouseButton::Left) {
                        if let Some(bounds) = drag_bounds.get() {
                            let ratio = ((event.position.x - bounds.origin.x) / bounds.size.width)
                                .clamp(0.0, 1.0);
                            this.act(move |t| t.seek(f64::from(ratio) * t.total_length()), cx);
                        }
                    }
                }),
            )
            .child(
                canvas(
                    move |value, _, _| bounds.set(Some(value)),
                    move |bounds, (), window, _| {
                        let track = gpui::Bounds::new(
                            gpui::point(bounds.origin.x, bounds.center().y - scaled(2.0)),
                            gpui::size(bounds.size.width, scaled(4.0)),
                        );
                        window.paint_quad(gpui::fill(track, p.hover));
                        window.paint_quad(gpui::fill(
                            gpui::Bounds::new(
                                track.origin,
                                gpui::size(track.size.width * ratio, track.size.height),
                            ),
                            p.accent,
                        ));
                    },
                )
                .size_full(),
            );
        components::surface(p)
            .p(scaled(12.0))
            .h(scaled(height))
            .gap(scaled(8.0))
            .child(label("CUT PREVIEW", p))
            .child(stage)
            .child(
                components::row()
                    .justify_between()
                    .child(
                        components::button(
                            "video-play",
                            if playing { "Pause" } else { "Play" },
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle(cx))),
                    )
                    .child(label(
                        format!(
                            "{} / {}",
                            timecode(self.timeline.playhead),
                            timecode(duration)
                        ),
                        p,
                    )),
            )
            .child(seek)
    }
    fn timeline_view(&mut self, width: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let duration = self.timeline.total_length().max(0.001);
        let content_width = (width - 28.0).max(240.0) * self.timeline_zoom;
        let ruler_bounds = self.ruler_bounds.clone();
        let progress = (self.timeline.playhead / duration).clamp(0.0, 1.0) as f32;
        let ruler = div()
            .id("video-ruler")
            .h(scaled(30.0))
            .w_full()
            .cursor_pointer()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.scrub(event.position.x, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(gpui::MouseButton::Left) {
                    this.scrub(event.position.x, cx);
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| ruler_bounds.set(Some(bounds)),
                    move |bounds, (), window, _| {
                        window.paint_quad(gpui::fill(bounds, p.hover));
                        for tick in 0..=10 {
                            let x = bounds.origin.x + bounds.size.width * (tick as f32 / 10.0);
                            window.paint_quad(gpui::fill(
                                gpui::Bounds::new(
                                    gpui::point(x, bounds.origin.y + scaled(14.0)),
                                    gpui::size(scaled(1.0), scaled(16.0)),
                                ),
                                p.muted,
                            ));
                        }
                        window.paint_quad(gpui::fill(
                            gpui::Bounds::new(
                                gpui::point(
                                    bounds.origin.x + bounds.size.width * progress,
                                    bounds.origin.y,
                                ),
                                gpui::size(scaled(2.0), bounds.size.height),
                            ),
                            p.accent,
                        ));
                    },
                )
                .size_full(),
            );
        let mut videos = div().relative().h(scaled(62.0)).w_full().bg(p.hover);
        for (index, clip) in self.timeline.clips.iter().enumerate() {
            let id = clip.id;
            let start =
                self.timeline.clip_timeline_start(index) / duration * f64::from(content_width);
            let length = clip.length() / duration * f64::from(content_width);
            let selected =
                self.timeline.selected == Some(id) && self.timeline.selected_audio.is_none();
            videos = videos.child(
                components::button(
                    ("timeline-video", index),
                    clip.filename(),
                    p,
                    if selected {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                )
                .absolute()
                .left(scaled(start as f32))
                .top(scaled(4.0))
                .w(scaled((length as f32 - 3.0).max(24.0)))
                .h(scaled(54.0))
                .overflow_hidden()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                        this.begin_timeline_drag(id, 0, event.position.x, cx);
                    }),
                )
                .children([-1_i8, 1].into_iter().map(|edge| {
                    div()
                        .id(("video-trim-edge", index * 2 + usize::from(edge > 0)))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(scaled(11.0))
                        .bg(p.accent)
                        .cursor_col_resize()
                        .when(edge < 0, |handle| handle.left_0())
                        .when(edge > 0, |handle| handle.right_0())
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                                this.begin_timeline_drag(id, edge, event.position.x, cx);
                                cx.stop_propagation();
                            }),
                        )
                })),
            );
        }
        let mut audio = div().relative().h(scaled(48.0)).w_full().bg(p.hover);
        for (index, track) in self.timeline.audios.iter().enumerate() {
            let id = track.id;
            audio = audio.child(
                components::button(
                    ("timeline-audio", index),
                    track.filename(),
                    p,
                    if self.timeline.selected_audio == Some(id) {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                )
                .absolute()
                .left(scaled((track.start / duration) as f32 * content_width))
                .top(scaled(4.0))
                .w(scaled(
                    ((track.length() / duration) as f32 * content_width - 3.0).max(24.0),
                ))
                .h(scaled(40.0))
                .overflow_hidden()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.timeline.select_audio(id);
                    this.sync_fields(cx);
                    cx.notify();
                })),
            );
        }
        let mut titles = div().relative().h(scaled(34.0)).w_full().bg(p.hover);
        for (index, title) in self.timeline.texts.iter().enumerate() {
            titles = titles.child(
                components::button(
                    ("timeline-title", index),
                    title.text.clone(),
                    p,
                    ButtonVariant::Ghost,
                )
                .absolute()
                .left(scaled((title.start / duration) as f32 * content_width))
                .w(scaled(
                    (((title.end - title.start) / duration) as f32 * content_width - 3.0).max(24.0),
                ))
                .h(scaled(30.0))
                .overflow_hidden()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.timeline.selected_text = Some(index);
                    this.inspector_panel = 2;
                    this.inspector_open = true;
                    this.sync_title(cx);
                    cx.notify();
                })),
            );
        }
        components::surface(p)
            .p(scaled(14.0))
            .gap(scaled(10.0))
            .child(
                components::row()
                    .flex_wrap()
                    .justify_between()
                    .child(label(
                        format!(
                            "TIMELINE · {} / {}",
                            timecode(self.timeline.playhead),
                            timecode(duration)
                        ),
                        p,
                    ))
                    .child(
                        components::row()
                            .flex_wrap()
                            .child(
                                components::button(
                                    "video-split",
                                    "Split at playhead",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| this.act(Timeline::split_selected, cx),
                                )),
                            )
                            .child(
                                components::button(
                                    "video-delete",
                                    "Delete segment",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| this.act(Timeline::delete_selected, cx),
                                )),
                            )
                            .child(
                                components::button(
                                    "video-zoom-in",
                                    "+",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.timeline_zoom = (this.timeline_zoom * 1.3).min(64.0);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                components::button(
                                    "video-zoom-out",
                                    "−",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.timeline_zoom = (this.timeline_zoom / 1.3).max(1.0);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                components::button(
                                    "video-zoom-fit",
                                    "Fit",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.timeline_zoom = 1.0;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .child(
                div()
                    .id("video-timeline-horizontal")
                    .w_full()
                    .overflow_x_scroll()
                    .on_scroll_wheel(cx.listener(|this, event: &gpui::ScrollWheelEvent, _, cx| {
                        let delta = event.delta.pixel_delta(scaled(16.0));
                        if this.timeline_drag.is_none()
                            && !event.modifiers.control
                            && delta.x.abs() > gpui::px(0.5)
                        {
                            if let Some(bounds) = this
                                .ruler_bounds
                                .get()
                                .filter(|bounds| bounds.size.width > gpui::px(0.0))
                            {
                                let seconds = -f64::from(delta.x / bounds.size.width)
                                    * this.timeline.total_length();
                                this.seek_by(seconds, cx);
                                cx.stop_propagation();
                            }
                        }
                    }))
                    .child(
                        components::column()
                            .w(scaled(content_width))
                            .gap(scaled(7.0))
                            .child(ruler)
                            .child(label("VIDEO", p))
                            .child(videos)
                            .child(label("AUDIO", p))
                            .child(audio)
                            .when(!self.timeline.texts.is_empty(), |view| {
                                view.child(label("TEXT OVERLAYS", p)).child(titles)
                            }),
                    ),
            )
            .child(label(
                "Click or drag the seek bar · ← / → seek 10 s · Drag clip edges to trim",
                p,
            ))
    }
    pub(super) fn render_populated(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Video);
        let width = (f32::from(window.viewport_size().width) / 1.25 - 44.0).max(280.0);
        let height = (f32::from(window.viewport_size().height) / 1.25 - 82.0).max(300.0);
        let top_height = (height * 0.60).clamp(320.0, 620.0);
        let mut actions = components::row()
            .flex_wrap()
            .child(
                components::button(
                    "video-export",
                    if self.timeline.clips.is_empty() {
                        "Export audio"
                    } else {
                        "Export video"
                    },
                    p,
                    ButtonVariant::Primary,
                )
                .on_click(cx.listener(|this, _, _, cx| this.export(cx))),
            )
            .child(
                components::button("video-add", "Add videos", p, ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| this.pick(false, cx))),
            );
        for (index, name) in ["Properties", "Transitions", "Text"]
            .into_iter()
            .enumerate()
        {
            actions = actions.child(
                components::button(
                    ("video-inspector", index),
                    name,
                    p,
                    if self.inspector_open && self.inspector_panel == index as u8 {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.inspector_open =
                        !(index == 0 && this.inspector_open && this.inspector_panel == 0);
                    this.inspector_panel = index as u8;
                    this.menu = None;
                    this.sync_fields(cx);
                    this.sync_title(cx);
                    cx.notify();
                })),
            );
        }
        actions = actions.child(
            components::button(
                "video-close",
                if self.timeline.clips.is_empty() {
                    "Close audio"
                } else {
                    "Close video"
                },
                p,
                ButtonVariant::Ghost,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                if this.timeline.job.is_none() {
                    this.discard(cx);
                }
            })),
        );
        let heading = components::column()
            .gap(scaled(4.0))
            .child(label("VIDEO STUDIO", p))
            .child(
                div()
                    .text_size(scaled(26.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("Your cut"),
            );
        let mut body = components::column()
            .w(scaled(width))
            .px(scaled(0.0))
            .gap(scaled(14.0))
            .child(
                components::row()
                    .flex_wrap()
                    .justify_between()
                    .child(heading)
                    .child(actions),
            );
        let preview = self.preview(top_height, p, cx);
        if self.inspector_open {
            let inspector = self.inspector(p, cx);
            if width >= 850.0 {
                body = body.child(
                    components::row()
                        .items_start()
                        .gap(scaled(12.0))
                        .child(div().flex_1().min_w_0().child(preview))
                        .child(
                            div()
                                .id(("video-inspector-scroll", self.inspector_panel as usize))
                                .w(scaled(286.0))
                                .h(scaled(top_height))
                                .overflow_y_scroll()
                                .p(scaled(14.0))
                                .bg(p.surface)
                                .rounded(scaled(12.0))
                                .border_1()
                                .border_color(p.line)
                                .child(inspector),
                        ),
                );
            } else {
                body = body
                    .child(preview)
                    .child(components::surface(p).p(scaled(14.0)).child(inspector));
            }
        } else {
            body = body.child(preview);
        }
        body = body.child(self.timeline_view(width, p, cx));
        if self.loading {
            body = body.child("Inspecting local clips…");
        }
        if self.timeline.playback.state() == "preparing" {
            body = body.child(format!(
                "Preparing cut playback · {:.0}%",
                self.timeline.playback.progress() * 100.0
            ));
        }
        if let Some(error) = self.timeline.playback.error() {
            body = body.child(div().text_color(p.danger).child(error.to_owned()));
        }
        if let Some(status) = &self.timeline.export_status {
            body = body.child(
                components::row()
                    .flex_wrap()
                    .child(format!(
                        "{} · {:.0}%",
                        status.phase.label(),
                        status.fraction * 100.0
                    ))
                    .when(self.timeline.job.is_some(), |row| {
                        row.child(
                            components::button(
                                "video-cancel-export",
                                "Cancel export",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                        )
                    }),
            );
            if let Some(error) = &status.error {
                body = body.child(div().text_color(p.danger).child(error.clone()));
            }
            if let Some(path) = &status.output {
                let path = path.clone();
                body = body.child(
                    components::button(
                        "video-reveal-output",
                        "Show exported file",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(move |_, _, cx| cx.reveal_path(&path)),
                );
            }
        }
        if !self.notice.is_empty() {
            body = body.child(div().text_color(p.danger).child(self.notice.clone()));
        }
        div()
            .id("video-workspace-populated")
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(gpui::MouseButton::Left) {
                    this.drag_timeline(event.position.x, cx);
                } else {
                    this.timeline_drag = None;
                }
            }))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    this.end_timeline_drag(event.position.x, cx);
                }),
            )
            .on_mouse_up_out(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    this.end_timeline_drag(event.position.x, cx);
                }),
            )
            .overflow_y_scroll()
            .bg(p.canvas)
            .text_color(p.ink)
            .px(scaled(22.0))
            .py(scaled(16.0))
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::trim_after_drag;

    #[test]
    fn edge_drag_keeps_source_bounds_and_minimum_clip_length() {
        assert_eq!(trim_after_drag(2.0, 8.0, 10.0, -20.0, -1), (0.0, 8.0));
        assert_eq!(trim_after_drag(2.0, 8.0, 10.0, 20.0, -1), (7.75, 8.0));
        assert_eq!(trim_after_drag(2.0, 8.0, 10.0, -20.0, 1), (2.0, 2.25));
        assert_eq!(trim_after_drag(2.0, 8.0, 10.0, 20.0, 1), (2.0, 10.0));
        assert_eq!(trim_after_drag(2.0, 8.0, 10.0, 1.5, -1), (3.5, 8.0));
    }
}
