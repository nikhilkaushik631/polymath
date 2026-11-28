// Original Slides format/background controls, ported from ui-egui/{panes,widgets,fillui}.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
use deckcraft_engine::model::style::{Gradient, GradientShape, GradientStop};
use deckcraft_engine::model::{ColorRef, Fill};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
struct SlideFormatAction {
    command: &'static str,
    params: Value,
    pointer: String,
    anchor: Value,
    scale: f64,
    offset: f64,
    color_alpha: Option<f64>,
}
impl SlideFormatAction {
    fn with_value(&self, value: Value) -> Value {
        let mut value = value;
        if let Some(number) = value.as_f64() {
            let number = number * self.scale + self.offset;
            value = if self.pointer.ends_with("/alpha") {
                json!(number.round() as i64)
            } else {
                json!(number)
            };
        }
        if let Some(alpha) = self.color_alpha {
            if let Some(rgb) = value.as_str() {
                value = json!({"rgb":rgb});
            }
            if let Some(object) = value.as_object_mut() {
                object.insert("alpha".into(), json!((alpha * 100000.).round() as i32));
            }
        }
        let mut params = self.params.clone();
        if let Some(slot) = params.pointer_mut(&self.pointer) {
            *slot = value;
        }
        params
    }
}
struct SlideNumberField {
    input: Entity<TextInput>,
    action: SlideFormatAction,
    multiplier: f64,
    min: f64,
    max: f64,
    _subscriptions: Vec<Subscription>,
}
struct SlideColorPopup {
    action: SlideFormatAction,
    none: Option<&'static str>,
    hex: Entity<TextInput>,
    error: Option<String>,
    _subscription: Subscription,
}
struct SlideFormatDrag {
    id: &'static str,
    action: SlideFormatAction,
    bounds: Bounds<Pixels>,
    min: f64,
    max: f64,
    value: f64,
}
#[derive(Default)]
struct SlideFormatState {
    pane: Option<&'static str>,
    quick_styles: bool,
    tab: usize,
    stop: usize,
    fields: HashMap<&'static str, SlideNumberField>,
    color: Option<SlideColorPopup>,
    drag: Option<SlideFormatDrag>,
    alt: Option<(Entity<TextInput>, SlideFormatAction, Subscription)>,
}
impl EditorView {
    fn slides_format_anchor(&self) -> Value {
        match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .map(|s| json!([s.uid, s.revision, s.selection]))
                .unwrap_or_default(),
            _ => Value::Null,
        }
    }
    fn slides_format_action(
        &self,
        command: &'static str,
        params: Value,
        pointer: &str,
    ) -> SlideFormatAction {
        SlideFormatAction {
            command,
            params,
            pointer: pointer.into(),
            anchor: self.slides_format_anchor(),
            scale: 1.,
            offset: 0.,
            color_alpha: None,
        }
    }
    fn apply_slides_format(
        &mut self,
        action: &SlideFormatAction,
        value: Value,
        cx: &mut Context<Self>,
    ) {
        if action.anchor != self.slides_format_anchor() {
            self.status = "The selection changed. Choose the formatting control again.".into();
            cx.notify();
            return;
        }
        self.command(action.command, action.with_value(value), cx);
    }
    fn slides_format_choice(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on: bool,
        command: &'static str,
        params: Value,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(id, label, p, ButtonVariant::Ghost)
            .h(scaled(25.))
            .py_0()
            .px(scaled(5.))
            .text_size(scaled(12.))
            .when(on, |b| b.bg(p.accent.opacity(0.12)))
            .on_click(cx.listener(move |this, _, _, cx| this.command(command, params.clone(), cx)))
    }
    fn slides_format_number(
        &mut self,
        id: &'static str,
        label: &'static str,
        value: f64,
        step: f64,
        min: f64,
        max: f64,
        multiplier: f64,
        action: SlideFormatAction,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if !self.slides_ui.format.fields.contains_key(id) {
            let input = cx.new(|cx| TextInput::new(&format!("{value:.2}"), self.dark, cx));
            let subscriptions = vec![cx.subscribe(&input, move |this, _, _: &Submitted, cx| {
                this.submit_slides_format_number(id, cx)
            })];
            self.slides_ui.format.fields.insert(
                id,
                SlideNumberField {
                    input,
                    action: action.clone(),
                    multiplier,
                    min,
                    max,
                    _subscriptions: subscriptions,
                },
            );
        }
        let Some(field) = self.slides_ui.format.fields.get_mut(id) else {
            return div();
        };
        if !field.input.focus_handle(cx).is_focused(window) {
            field.action = action.clone();
            field.multiplier = multiplier;
            field.min = min;
            field.max = max;
            field.input.update(cx, |input, cx| {
                input.set_text(&format!("{value:.2}"), cx);
            });
        }
        let mut row = ui::row()
            .w_full()
            .gap(scaled(4.))
            .child(
                div()
                    .w(scaled(82.))
                    .flex_shrink_0()
                    .text_size(scaled(12.))
                    .child(label),
            )
            .child(div().w(scaled(66.)).child(field.input.clone()));
        for (sign, delta) in [("−", -step), ("+", step)] {
            let action = action.clone();
            row = row.child(
                button(
                    SharedString::from(format!("{id}-{sign}")),
                    sign,
                    p,
                    ButtonVariant::Ghost,
                )
                .size(scaled(20.))
                .p_0()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_slides_format(
                        &action,
                        json!((value + delta).clamp(min, max) * multiplier),
                        cx,
                    );
                })),
            );
        }
        row
    }
    fn submit_slides_format_number(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let Some(field) = self.slides_ui.format.fields.get(id) else {
            return;
        };
        let value = field
            .input
            .read(cx)
            .text()
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= field.min && *v <= field.max);
        let Some(value) = value else {
            self.status = format!("Enter a number from {} to {}.", field.min, field.max);
            cx.notify();
            return;
        };
        let (action, value) = (field.action.clone(), value * field.multiplier);
        self.apply_slides_format(&action, json!(value), cx);
        if self.status.is_empty() {
            let anchor = self.slides_format_anchor();
            if let Some(field) = self.slides_ui.format.fields.get_mut(id) {
                field.action.anchor = anchor;
                field.action.params = action.with_value(json!(value));
            }
        }
    }
    fn slides_color_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: SlideFormatAction,
        none: Option<&'static str>,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        ui::row()
            .w_full()
            .justify_between()
            .child(ui::caption(label, p))
            .child(
                button(id, "Color ▾", p, ButtonVariant::Ghost)
                    .h(scaled(23.))
                    .py_0()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hex = cx.new(|cx| {
                            let mut input = TextInput::new("", this.dark, cx);
                            input.set_placeholder("RRGGBB", cx);
                            input
                        });
                        let subscription = cx.subscribe(&hex, |this, _, _: &Submitted, cx| {
                            this.submit_slides_color(cx)
                        });
                        this.slides_ui.format.color = Some(SlideColorPopup {
                            action: action.clone(),
                            none,
                            hex,
                            error: None,
                            _subscription: subscription,
                        });
                        cx.notify();
                    })),
            )
    }
    fn open_slides_color(
        &mut self,
        action: SlideFormatAction,
        none: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let hex = cx.new(|cx| {
            let mut input = TextInput::new("", self.dark, cx);
            input.set_placeholder("RRGGBB", cx);
            input
        });
        let subscription = cx.subscribe(&hex, |this, _, _: &Submitted, cx| {
            this.submit_slides_color(cx)
        });
        self.slides_ui.format.color = Some(SlideColorPopup {
            action,
            none,
            hex,
            error: None,
            _subscription: subscription,
        });
        cx.notify();
    }
    fn submit_slides_color(&mut self, cx: &mut Context<Self>) {
        let Some(popup) = &self.slides_ui.format.color else {
            return;
        };
        let Some(color) = deckcraft_color::Rgba::from_hex(popup.hex.read(cx).text()) else {
            if let Some(popup) = &mut self.slides_ui.format.color {
                popup.error = Some("Enter a hexadecimal color such as 276FAB.".into());
            }
            cx.notify();
            return;
        };
        let action = popup.action.clone();
        self.slides_ui.format.color = None;
        self.apply_slides_format(&action, slides_fill::cref_param(&ColorRef::rgb(color)), cx);
    }
    fn slides_color_popup(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let popup = self.slides_ui.format.color.as_ref()?;
        let scheme = self.slides_format_scheme();
        let slots = [
            SchemeSlot::Lt1,
            SchemeSlot::Dk1,
            SchemeSlot::Lt2,
            SchemeSlot::Dk2,
            SchemeSlot::Accent1,
            SchemeSlot::Accent2,
            SchemeSlot::Accent3,
            SchemeSlot::Accent4,
            SchemeSlot::Accent5,
            SchemeSlot::Accent6,
        ];
        let mut content = ui::column()
            .gap(scaled(3.))
            .child(ui::caption("Theme Colors", p));
        for row in 0..6 {
            let mut line = ui::row().gap(scaled(3.));
            for (index, slot) in slots.into_iter().enumerate() {
                let alias = match slot {
                    SchemeSlot::Lt1 => SchemeSlot::Bg1,
                    SchemeSlot::Dk1 => SchemeSlot::Tx1,
                    SchemeSlot::Lt2 => SchemeSlot::Bg2,
                    SchemeSlot::Dk2 => SchemeSlot::Tx2,
                    s => s,
                };
                let mut value = ColorRef::scheme(alias);
                let tip = if row == 0 {
                    slot.label()
                } else {
                    let variants = deckcraft_color::theme_variants(scheme.get(slot));
                    value.mods = variants[row - 1].0.clone();
                    variants[row - 1].1
                };
                let action = popup.action.clone();
                let resolved = value.resolve(&scheme, None);
                line = line.child(
                    button(
                        ("slide-color", row * 10 + index),
                        "",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .size(scaled(18.))
                    .p_0()
                    .rounded(scaled(2.))
                    .border_1()
                    .border_color(p.line)
                    .bg(color(resolved))
                    .tooltip(move |_, cx| ui::tooltip(tip, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slides_ui.format.color = None;
                        this.apply_slides_format(&action, slides_fill::cref_param(&value), cx);
                    })),
                );
            }
            content = content.child(line);
        }
        let mut standard = ui::row().gap(scaled(3.));
        for (index, (rgb, name)) in deckcraft_color::STANDARD_COLORS.into_iter().enumerate() {
            let action = popup.action.clone();
            standard = standard.child(
                button(("slide-standard-color", index), "", p, ButtonVariant::Ghost)
                    .size(scaled(18.))
                    .p_0()
                    .rounded(scaled(2.))
                    .border_1()
                    .border_color(p.line)
                    .bg(color(rgb))
                    .tooltip(move |_, cx| ui::tooltip(name, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.slides_ui.format.color = None;
                        this.apply_slides_format(&action, json!(format!("#{}", rgb.hex())), cx);
                    })),
            );
        }
        content = content
            .child(ui::caption("Standard Colors", p))
            .child(standard);
        if popup.action.command == "shape.line" {
            for label in ["Weight", "Dashes", "Arrows"] {
                content = content.child(
                    button(label, format!("{label} ▸"), p, ButtonVariant::Ghost)
                        .h(scaled(24.))
                        .py_0()
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.slides_ui.format.color = None;
                            this.slides_effect_menu(label, cx);
                        })),
                );
            }
        }
        if let Some(label) = popup.none {
            let action = popup.action.clone();
            content = content.child(
                button("slide-color-none", label, p, ButtonVariant::Ghost).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.slides_ui.format.color = None;
                        if action.anchor == this.slides_format_anchor() {
                            this.command(
                                action.command,
                                if matches!(
                                    action.command,
                                    "format.textOutline" | "format.highlight"
                                ) {
                                    json!({"color":null})
                                } else {
                                    json!({"none":true})
                                },
                                cx,
                            );
                        }
                    },
                )),
            );
        }
        content = content.child(
            ui::row()
                .child(ui::caption("More Colors… #", p))
                .child(div().w(scaled(85.)).child(popup.hex.clone())),
        );
        if let Some(error) = &popup.error {
            content = content.child(ui::caption(error.clone(), p));
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.slides_ui.format.color = None;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(
                    content
                        .id("slide-color-popup")
                        .key_context("PolymathSlideColor")
                        .absolute()
                        .top(scaled(180.))
                        .right(px(16.))
                        .w(scaled(238.))
                        .max_h(px((f32::from(window.viewport_size().height)
                            - f32::from(scaled(180.))
                            - 20.)
                            .max(100.)))
                        .overflow_y_scroll()
                        .p(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .shadow_md()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
    fn slides_format_scheme(&self) -> deckcraft_color::ColorScheme {
        match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|s| s.doc.masters.first())
                .map(|m| m.scheme())
                .unwrap_or_else(|| deckcraft_engine::model::Theme::default().colors),
            _ => deckcraft_engine::model::Theme::default().colors,
        }
    }
    fn slides_format_slider(
        &self,
        id: &'static str,
        label: &'static str,
        value: f64,
        min: f64,
        max: f64,
        action: SlideFormatAction,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = self
            .slides_ui
            .format
            .drag
            .as_ref()
            .filter(|d| d.id == id)
            .map(|d| d.value)
            .unwrap_or(value);
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let paint = bounds.clone();
        let fraction = ((value - min) / (max - min)).clamp(0., 1.) as f32;
        ui::column()
            .gap_0()
            .child(
                ui::row()
                    .justify_between()
                    .child(ui::caption(label, p))
                    .child(ui::caption(format!("{value:.1}"), p)),
            )
            .child(
                div()
                    .id(id)
                    .w_full()
                    .h(scaled(22.))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                            this.slides_ui.format.drag = Some(SlideFormatDrag {
                                id,
                                action: action.clone(),
                                bounds: bounds.get(),
                                min,
                                max,
                                value,
                            });
                            this.move_slides_format_slider(e.position, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        canvas(
                            move |b, _, _| {
                                paint.set(b);
                            },
                            move |b, (), window, _| {
                                let y = b.top() + b.size.height / 2.;
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(b.left(), y - px(1.)),
                                        size(b.size.width, px(2.)),
                                    ),
                                    p.line,
                                ));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(b.left(), y - px(1.)),
                                        size(b.size.width * fraction, px(2.)),
                                    ),
                                    p.accent,
                                ));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(
                                            b.left() + b.size.width * fraction - px(4.),
                                            y - px(4.),
                                        ),
                                        size(px(8.), px(8.)),
                                    ),
                                    p.accent,
                                ));
                            },
                        )
                        .size_full(),
                    ),
            )
    }
    fn move_slides_format_slider(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(d) = &mut self.slides_ui.format.drag {
            let f = (f32::from(position.x - d.bounds.left())
                / f32::from(d.bounds.size.width).max(1.))
            .clamp(0., 1.) as f64;
            d.value = d.min + (d.max - d.min) * f;
            cx.notify();
        }
    }
    fn finish_slides_format_slider(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.slides_ui.format.drag.take() {
            self.apply_slides_format(&d.action, json!(d.value), cx);
            cx.notify();
        }
    }
}
