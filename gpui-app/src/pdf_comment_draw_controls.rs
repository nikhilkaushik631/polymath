//! Original Draw flyout, pin and style controls. Child of retained Draw state.
use super::*;
use crate::pdf::comment_preferences::CommentTool;

const COLORS: [(&str, [f64; 3]); 10] = [
    ("Yellow", [1., 0.94, 0.]),
    ("Orange", [1., 0.54, 0.]),
    ("Red", [0.89, 0.13, 0.13]),
    ("Pink", [1., 0.37, 0.64]),
    ("Purple", [0.54, 0.25, 0.82]),
    ("Blue", [0., 0.47, 0.84]),
    ("Light blue", [0.36, 0.75, 0.98]),
    ("Green", [0.18, 0.62, 0.36]),
    ("Gray", [0.5, 0.5, 0.5]),
    ("Black", [0., 0., 0.]),
];
fn rgb(color: [f64; 3]) -> gpui::Hsla {
    let channel = |v: f64| (v.clamp(0., 1.) * 255.).round() as u32;
    gpui::rgb(channel(color[0]) << 16 | channel(color[1]) << 8 | channel(color[2])).into()
}
impl PdfView {
    pub(in crate::pdf_view) fn cancel_draw_action(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.comments.drawing.popup.is_some() {
            self.comments.drawing.close_popup();
        } else if self.draw_tool().is_some() {
            self.cancel_drawing_tool();
        } else {
            cx.propagate();
            return;
        }
        window.focus(&self.focus);
        cx.stop_propagation();
        cx.notify();
    }
    pub(in crate::pdf_view) fn cycle_draw_focus(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(input), Some(popup)) =
            (&self.comments.drawing.number, &self.comments.drawing.focus)
        else {
            cx.propagate();
            return;
        };
        let field = input.focus_handle(cx);
        if field.is_focused(window) {
            window.focus(popup);
        } else {
            window.focus(&field);
        }
        cx.stop_propagation();
    }

    pub(in crate::pdf_view) fn measure_draw_stage(&self) -> AnyElement {
        let stage = self.comments.drawing.stage.clone();
        canvas(move |bounds, _, _| stage.set(bounds), |_, (), _, _| {})
            .absolute()
            .inset_0()
            .size_full()
            .into_any_element()
    }
    fn open_draw_popup(
        &mut self,
        popup: DrawPopup,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.comments.drawing.popup == Some(popup) {
            self.comments.drawing.close_popup();
            self.advanced_focus = true;
            cx.notify();
            return;
        }
        self.advanced_focus = false;
        let drawing = &mut self.comments.drawing;
        drawing.close_popup();
        drawing.popup = Some(popup);
        drawing.popup_y =
            f32::from(position.y - drawing.stage.get().top()) - f32::from(scaled(16.));
        drawing.slider = None;
        drawing.number = None;
        drawing.subscriptions.clear();
        drawing.focus = Some(cx.focus_handle().tab_stop(true));
        drawing.pending_focus = drawing.popup.is_some();
        if drawing.popup.is_some() && matches!(popup, DrawPopup::Opacity | DrawPopup::Width) {
            if let Some(tool) = drawing.tool {
                let style = self.comments.preferences.style(tool);
                let value = if popup == DrawPopup::Opacity {
                    style.opacity * 100.
                } else {
                    style.width
                };
                let input = cx.new(|cx| TextInput::new(&value.to_string(), self.dark, cx));
                let changed = cx.subscribe(&input, move |this, input, _: &InputChanged, cx| {
                    let value = input
                        .read(cx)
                        .text()
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite());
                    if let Some(value) = value {
                        if popup == DrawPopup::Opacity {
                            this.comments.preferences.set_opacity(tool, value / 100.);
                        } else {
                            this.comments.preferences.set_width(tool, value);
                        }
                        cx.emit(CommentPreferencesChanged(this.comments.preferences.clone()));
                        cx.notify();
                    }
                });
                let submitted = cx.subscribe(&input, |this, _, _: &Submitted, cx| {
                    this.sync_draw_number(cx);
                    this.comments.drawing.pending_focus = true;
                    cx.notify();
                });
                self.comments.drawing.subscriptions = vec![changed, submitted];
                self.comments.drawing.number = Some(input);
            }
        }
        cx.notify();
    }
    pub(in crate::pdf_view) fn draw_group_button(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let current = self.comments.preferences.group_tool[2];
        let active = self.draw_tool().is_some();
        pdf_icon_button("pdf-draw-group", current.icon(), 32., active, p)
            .relative()
            .tooltip(move |_, cx| ui::tooltip(current.label(), p, cx))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let mut path = gpui::PathBuilder::fill();
                        path.move_to(point(
                            bounds.right() - scaled(4.),
                            bounds.bottom() - scaled(4.),
                        ));
                        path.line_to(point(
                            bounds.right() - scaled(9.),
                            bounds.bottom() - scaled(4.),
                        ));
                        path.line_to(point(
                            bounds.right() - scaled(4.),
                            bounds.bottom() - scaled(9.),
                        ));
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, if active { p.accent } else { p.muted });
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                if this.draw_tool().is_some() {
                    this.open_draw_popup(DrawPopup::Tools, event.position(), cx);
                } else {
                    this.select_draw_tool(current, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.open_draw_popup(DrawPopup::Tools, event.position, cx);
                    cx.stop_propagation();
                }),
            )
            .into_any_element()
    }
    pub(in crate::pdf_view) fn drawing_style_controls(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(tool) = self.draw_tool() else {
            return div().into_any_element();
        };
        let style = self.comments.preferences.style(tool);
        div()
            .flex()
            .flex_col()
            .gap(scaled(2.))
            .child(
                pdf_icon_button(
                    "pdf-draw-pin",
                    "pin",
                    32.,
                    self.comments.preferences.pinned,
                    p,
                )
                .tooltip(move |_, cx| ui::tooltip("Keep tool selected", p, cx))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.comments.preferences.pinned = !this.comments.preferences.pinned;
                    cx.emit(CommentPreferencesChanged(this.comments.preferences.clone()));
                    cx.notify();
                })),
            )
            .child(
                div()
                    .id("pdf-draw-color")
                    .size(scaled(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .size(scaled(18.))
                            .rounded_full()
                            .border_1()
                            .border_color(p.line)
                            .bg(rgb(style.color)),
                    )
                    .tooltip(move |_, cx| ui::tooltip("Colour", p, cx))
                    .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                        this.open_draw_popup(DrawPopup::Color, event.position(), cx)
                    })),
            )
            .child(
                pdf_icon_button("pdf-draw-opacity", "blend", 32., false, p)
                    .tooltip(move |_, cx| ui::tooltip("Opacity", p, cx))
                    .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                        this.open_draw_popup(DrawPopup::Opacity, event.position(), cx)
                    })),
            )
            .child(
                pdf_icon_button("pdf-draw-width", "sliders-horizontal", 32., false, p)
                    .tooltip(move |_, cx| ui::tooltip("Line thickness", p, cx))
                    .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                        this.open_draw_popup(DrawPopup::Width, event.position(), cx)
                    })),
            )
            .into_any_element()
    }
    pub(in crate::pdf_view) fn sync_draw_number(&mut self, cx: &mut Context<Self>) {
        let (Some(tool), Some(kind)) = (self.draw_tool(), self.comments.drawing.popup) else {
            return;
        };
        let style = self.comments.preferences.style(tool);
        let value = if kind == DrawPopup::Opacity {
            style.opacity * 100.
        } else {
            style.width
        };
        if let Some(input) = &self.comments.drawing.number {
            input.update(cx, |input, cx| input.set_text(&value.to_string(), cx));
        }
    }
    fn draw_popup_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "escape" {
            self.comments.drawing.close_popup();
            window.focus(&self.focus);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        let (Some(tool), Some(kind)) = (self.draw_tool(), self.comments.drawing.popup) else {
            return;
        };
        let style = self.comments.preferences.style(tool);
        let (value, min, max, step) = match kind {
            DrawPopup::Opacity => (style.opacity * 100., 10., 100., 5.),
            DrawPopup::Width => (style.width, 0.5, 12., 0.5),
            _ => return,
        };
        let next = match event.keystroke.key.as_str() {
            "left" | "down" => value - step,
            "right" | "up" => value + step,
            "home" => min,
            "end" => max,
            _ => return,
        };
        if kind == DrawPopup::Opacity {
            self.comments.preferences.set_opacity(tool, next / 100.);
        } else {
            self.comments.preferences.set_width(tool, next);
        }
        self.sync_draw_number(cx);
        cx.emit(CommentPreferencesChanged(self.comments.preferences.clone()));
        cx.stop_propagation();
        cx.notify();
    }
    fn draw_slider_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some((kind, bounds)) = self.comments.drawing.slider else {
            return;
        };
        let Some(tool) = self.draw_tool() else {
            return;
        };
        let width = f32::from(bounds.size.width);
        if !width.is_finite() || width <= 0. {
            return;
        }
        let fraction = (f32::from(position.x - bounds.left()) / width).clamp(0., 1.);
        match kind {
            DrawPopup::Opacity => self.comments.preferences.set_opacity(
                tool,
                f64::from(((10. + fraction * 90.) / 5.).round() * 5. / 100.),
            ),
            DrawPopup::Width => self
                .comments
                .preferences
                .set_width(tool, f64::from(((0.5 + fraction * 11.5) * 2.).round() / 2.)),
            _ => return,
        }
        self.sync_draw_number(cx);
        cx.emit(CommentPreferencesChanged(self.comments.preferences.clone()));
        cx.notify();
    }
    fn draw_slider(&self, kind: DrawPopup, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(tool) = self.draw_tool() else {
            return div().into_any_element();
        };
        let style = self.comments.preferences.style(tool);
        let (value, min, max, step, suffix) = if kind == DrawPopup::Opacity {
            (style.opacity * 100., 10., 100., 5., "%")
        } else {
            (style.width, 0.5, 12., 0.5, "pt")
        };
        let fraction = ((value - min) / (max - min)).clamp(0., 1.) as f32;
        let bounds = Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
        let painting = bounds.clone();
        div()
            .id("pdf-draw-slider")
            .tab_index(0)
            .flex()
            .items_center()
            .gap(scaled(6.))
            .w_full()
            .min_w_0()
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.comments.drawing.slider.is_some() {
                    this.draw_slider_at(event.position, cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.comments.drawing.slider = None;
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.comments.drawing.slider = None;
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => value - step,
                    "right" | "up" => value + step,
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                if kind == DrawPopup::Opacity {
                    this.comments.preferences.set_opacity(tool, next / 100.);
                } else {
                    this.comments.preferences.set_width(tool, next);
                }
                cx.emit(CommentPreferencesChanged(this.comments.preferences.clone()));
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div()
                    .id("pdf-draw-slider-track")
                    .flex_1()
                    .min_w_0()
                    .h(scaled(28.))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                            if let Some(focus) = &this.comments.drawing.focus {
                                window.focus(focus);
                            }
                            this.comments.drawing.slider = Some((kind, bounds.get()));
                            this.draw_slider_at(event.position, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| painting.set(bounds),
                            move |bounds, (), window, _| {
                                let y = bounds.top() + bounds.size.height / 2.;
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(bounds.left(), y - scaled(1.5)),
                                        size(bounds.size.width, scaled(3.)),
                                    ),
                                    p.line,
                                ));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(bounds.left(), y - scaled(1.5)),
                                        size(bounds.size.width * fraction, scaled(3.)),
                                    ),
                                    p.accent,
                                ));
                                window.paint_quad(
                                    fill(
                                        Bounds::new(
                                            point(
                                                bounds.left() + bounds.size.width * fraction
                                                    - scaled(5.),
                                                y - scaled(5.),
                                            ),
                                            size(scaled(10.), scaled(10.)),
                                        ),
                                        p.accent,
                                    )
                                    .corner_radii(scaled(5.)),
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
            .when_some(self.comments.drawing.number.clone(), |row, input| {
                row.child(div().w(scaled(40.)).child(input))
            })
            .child(div().text_size(scaled(11.)).child(suffix))
            .into_any_element()
    }
    pub(in crate::pdf_view) fn drawing_popup(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(popup) = self.comments.drawing.popup else {
            return div().into_any_element();
        };
        let p = self.palette();
        let stage = self.comments.drawing.stage.get();
        let pad = f32::from(scaled(14.));
        let left = f32::from(scaled(58.));
        let available = (f32::from(stage.size.width) - left - pad).max(1.);
        let desired = if popup == DrawPopup::Tools {
            f32::from(scaled(
                GROUPS[2].len() as f32 * 28. + GROUPS[2].len().saturating_sub(1) as f32 * 2. + 12.,
            )) + 2.
        } else {
            f32::from(scaled(90.))
        };
        let height = (f32::from(stage.size.height) - 2. * pad).max(1.);
        let top = self
            .comments
            .drawing
            .popup_y
            .max(pad)
            .min((f32::from(stage.size.height) - pad - desired.min(height)).max(pad));
        let mut menu = div()
            .id("pdf-draw-popup")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(available.min(f32::from(scaled(180.)))))
            .max_h(px((f32::from(stage.size.height) - top - pad).max(1.)))
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .p(scaled(6.))
            .gap(scaled(2.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .rounded(scaled(6.))
            .shadow_lg()
            .on_mouse_down_out(
                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    if event.button != MouseButton::Left {
                        return;
                    }
                    this.comments.drawing.close_popup();
                    window.focus(&this.focus);
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        if let Some(focus) = &self.comments.drawing.focus {
            menu = menu.track_focus(focus);
        }
        menu = menu.key_context("PdfDrawPopup").on_key_down(cx.listener(
            |this, event: &gpui::KeyDownEvent, window, cx| this.draw_popup_key(event, window, cx),
        ));
        match popup {
            DrawPopup::Tools => {
                for tool in GROUPS[2] {
                    let tool = *tool;
                    menu = menu.child(
                        ui::button(
                            SharedString::from(format!("pdf-draw-tool-{}", tool.command())),
                            "",
                            p,
                            ButtonVariant::Ghost,
                        )
                        .h(scaled(28.))
                        .w_full()
                        .min_w_0()
                        .justify_start()
                        .px(scaled(6.))
                        .child(ui::icon(tool.icon(), p.ink, 16.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(scaled(13.))
                                .child(tool.label()),
                        )
                        .when(self.draw_tool() == Some(tool), |row| {
                            row.child(ui::icon("check", p.accent, 14.))
                        })
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.select_draw_tool(tool, cx)),
                        ),
                    );
                }
            }
            DrawPopup::Color => {
                if let Some(tool) = self.draw_tool() {
                    let current = self.comments.preferences.style(tool).color;
                    let mut swatches = div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(6.))
                        .w(scaled(134.))
                        .max_w_full();
                    for (index, (label, color)) in COLORS.into_iter().enumerate() {
                        swatches = swatches.child(
                            div()
                                .id(("pdf-draw-swatch", index))
                                .size(scaled(22.))
                                .flex_shrink_0()
                                .rounded_full()
                                .border_1()
                                .border_color(if current == color {
                                    p.accent
                                } else {
                                    gpui::transparent_black()
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(
                                    div()
                                        .size(scaled(18.))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(p.line)
                                        .bg(rgb(color)),
                                )
                                .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.comments.preferences.set_color(tool, color);
                                    this.comments.drawing.close_popup();
                                    this.advanced_focus = true;
                                    cx.emit(CommentPreferencesChanged(
                                        this.comments.preferences.clone(),
                                    ));
                                    cx.notify();
                                })),
                        );
                    }
                    menu = menu.child(swatches);
                }
            }
            DrawPopup::Opacity | DrawPopup::Width => {
                menu = menu
                    .child(ui::caption(
                        if popup == DrawPopup::Opacity {
                            "Opacity"
                        } else {
                            "Line thickness"
                        },
                        p,
                    ))
                    .child(self.draw_slider(popup, p, cx));
            }
        }
        menu.into_any_element()
    }
}
