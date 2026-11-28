//! Original object inspector controls backed by the retained Whiteboard model.
use super::*;
use crate::editors::input::Submitted;

pub(super) struct InspectorState {
    inputs: [Entity<TextInput>; 5],
    pending: [bool; 5],
    target: Option<(u64, u64)>,
    _subscriptions: Vec<Subscription>,
}
impl InspectorState {
    pub(super) fn new(dark: bool, cx: &mut Context<WhiteboardView>) -> Self {
        let inputs = std::array::from_fn(|_| cx.new(|cx| TextInput::new("", dark, cx)));
        let mut subscriptions = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            subscriptions.push(cx.subscribe(input, move |v, _, _: &Changed, cx| {
                if v.inspector.target.is_some() {
                    v.inspector.pending[index] = true;
                    cx.notify();
                }
            }));
            subscriptions.push(cx.subscribe(input, |v, _, _: &Submitted, cx| {
                v.commit_properties(cx);
            }));
            subscriptions.push(cx.subscribe(input, |v, _, _: &Blurred, cx| {
                v.commit_properties(cx);
            }));
        }
        Self {
            inputs,
            pending: [false; 5],
            target: None,
            _subscriptions: subscriptions,
        }
    }
    pub(super) fn dirty(&self) -> bool {
        self.pending.iter().any(|n| *n)
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<WhiteboardView>) {
        for input in &self.inputs {
            input.update(cx, |v, cx| v.set_dark(dark, cx));
        }
    }
}
impl WhiteboardView {
    pub(super) fn sync_properties(&mut self, cx: &mut Context<Self>) {
        if self.inspector.dirty() {
            return;
        }
        let object = self
            .selected
            .first()
            .filter(|_| self.selected.len() == 1)
            .and_then(|id| self.data.board()?.objects.iter().find(|o| o.id == *id))
            .cloned();
        let target = object.as_ref().map(|o| (self.data.active, o.id));
        let changed_target = self.inspector.target != target;
        self.inspector.target = target;
        if let Some(object) = object {
            let size = match object.kind {
                Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => {
                    size
                }
                _ => [0.0; 2],
            };
            let values = [
                object.position[0],
                object.position[1],
                size[0],
                size[1],
                (object.rotation.to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
            ];
            for (input, value) in self.inspector.inputs.iter().zip(values) {
                input.update(cx, |v, cx| {
                    v.set_text(&format!("{value:.1}"), cx);
                    if changed_target {
                        v.clear_history();
                    }
                });
            }
        }
    }
    pub(super) fn commit_properties(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.inspector.dirty() {
            return true;
        }
        let Some((board_id, object_id)) = self.inspector.target else {
            return false;
        };
        let Some(mut object) = self
            .data
            .boards
            .iter()
            .find(|b| b.id == board_id)
            .and_then(|b| b.objects.iter().find(|o| o.id == object_id))
            .cloned()
        else {
            self.status = "The object being edited is no longer available.".into();
            cx.notify();
            return false;
        };
        for index in 0..5 {
            if !self.inspector.pending[index] {
                continue;
            }
            let value = self.inspector.inputs[index]
                .read(cx)
                .text()
                .trim()
                .parse::<f32>();
            let Ok(value) = value else {
                self.status = "Enter a number for the object property.".into();
                cx.notify();
                return false;
            };
            if !value.is_finite()
                || (index < 2 && value.abs() >= 1_000_000.0)
                || ((2..4).contains(&index) && !(8.0..6_000.0).contains(&value))
                || (index == 4 && !(-180.0..=180.0).contains(&value))
            {
                self.status = "Use finite coordinates, sizes from 8 to 5,999, and rotation from −180° to 180°.".into();
                cx.notify();
                return false;
            }
            match index {
                0 | 1 => object.position[index] = value,
                2 | 3 => match &mut object.kind {
                    Kind::Shape { size, .. }
                    | Kind::Note { size, .. }
                    | Kind::Image { size, .. } => size[index - 2] = value,
                    _ => {}
                },
                _ => object.rotation = value.to_radians(),
            }
        }
        if !object.valid() {
            self.status = "These properties cannot be applied to this object.".into();
            cx.notify();
            return false;
        }
        self.remember();
        if let Some(current) = self
            .data
            .boards
            .iter_mut()
            .find(|b| b.id == board_id)
            .and_then(|b| b.objects.iter_mut().find(|o| o.id == object_id))
        {
            *current = object;
        }
        self.inspector.pending = [false; 5];
        self.status.clear();
        self.sync_properties(cx);
        self.edited(cx);
        true
    }
    fn change_objects(&mut self, change: impl Fn(&mut Object), cx: &mut Context<Self>) {
        if self.selected.is_empty() || !self.commit_note(cx) {
            return;
        }
        self.remember();
        if let Some(board) = self.data.board_mut() {
            for object in &mut board.objects {
                if self.selected.contains(&object.id) {
                    change(object);
                }
            }
        }
        self.sync_properties(cx);
        self.edited(cx);
    }
    fn bring_front(&mut self, cx: &mut Context<Self>) {
        if self.selected.is_empty() || !self.commit_note(cx) {
            return;
        }
        self.remember();
        if let Some(board) = self.data.board_mut() {
            let mut selected = Vec::new();
            board.objects.retain(|o| {
                if self.selected.contains(&o.id) {
                    selected.push(o.clone());
                    false
                } else {
                    true
                }
            });
            board.objects.extend(selected);
        }
        self.edited(cx);
    }
    pub(super) fn object_inspector(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let heading = |text: &'static str| {
            div()
                .mt(scaled(8.0))
                .text_size(scaled(10.0))
                .text_color(p.muted)
                .child(text)
        };
        let mut root = div().flex().flex_col().gap(scaled(6.0));
        let object = self
            .selected
            .first()
            .and_then(|id| self.data.board()?.objects.iter().find(|o| o.id == *id));
        let Some(object) = object else {
            return root.child(div().text_size(scaled(12.0)).text_color(p.muted).child(
                "Select an object to edit it. Use the arrow tool, then click an item on the board.",
            ));
        };
        let single = self.selected.len() == 1;
        let title = if single {
            match &object.kind {
                Kind::Ink { style, .. } => style.label(),
                Kind::Shape { shape, .. } => shape.label(),
                Kind::Note { .. } => "Sticky note",
                Kind::Image { .. } => "Image",
            }
            .to_owned()
        } else {
            format!("{} objects", self.selected.len())
        };
        root = root.child(div().text_size(scaled(14.0)).child(title));
        if single {
            root = root
                .child(heading("POSITION"))
                .child(self.property_row(0, "X", 1, "Y", p));
            if matches!(object.kind, Kind::Note { .. } | Kind::Image { .. })
                || matches!(object.kind, Kind::Shape {shape,..} if !shape.is_open())
            {
                root = root
                    .child(heading("SIZE"))
                    .child(self.property_row(2, "W", 3, "H", p));
            }
            root = root.child(heading("ROTATION")).child(
                div()
                    .flex()
                    .items_center()
                    .gap(scaled(8.0))
                    .child(self.board_slider(
                        "object-rotation",
                        sliders::SliderKind::Rotation {
                            board: self.data.active,
                            object: object.id,
                        },
                        (object.rotation.to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
                        122.0,
                        p,
                        cx,
                    ))
                    .child(
                        div()
                            .w(scaled(76.0))
                            .child(self.inspector.inputs[4].clone()),
                    ),
            );
            let mut row = div().flex().gap(scaled(6.0));
            for (id, label, degrees) in [
                ("rotate-left", "−90°", -90.0_f32),
                ("rotate-right", "+90°", 90.0),
            ] {
                row = row.child(chrome::control(id, label, p).flex_1().on_click(cx.listener(
                    move |v, _, _, cx| v.change_objects(|o| o.rotation += degrees.to_radians(), cx),
                )));
            }
            root = root.child(row);
            if !matches!(object.kind, Kind::Note { .. }) {
                let mut row = div().flex().gap(scaled(6.0));
                for (id, label, horizontal) in [
                    ("flip-x", "Horizontal", true),
                    ("flip-y", "Vertical", false),
                ] {
                    row = row.child(chrome::control(id, label, p).flex_1().on_click(cx.listener(
                        move |v, _, _, cx| {
                            v.change_objects(
                                |o| {
                                    if horizontal {
                                        o.flip_x = !o.flip_x
                                    } else {
                                        o.flip_y = !o.flip_y
                                    }
                                },
                                cx,
                            )
                        },
                    )));
                }
                root = root.child(heading("FLIP")).child(row);
            }
            if matches!(object.kind, Kind::Ink { .. } | Kind::Shape { .. }) {
                root = root.child(heading("APPEARANCE")).child(
                    chrome::control("recolor", "Apply selected color", p).on_click(cx.listener(
                        |v, _, _, cx| {
                            let color = v.color;
                            v.change_objects(
                                |o| match &mut o.kind {
                                    Kind::Ink { color: c, .. } | Kind::Shape { color: c, .. } => {
                                        *c = color
                                    }
                                    _ => {}
                                },
                                cx,
                            );
                        },
                    )),
                );
                if let Kind::Shape { shape, filled, .. } = object.kind {
                    if !shape.is_open() {
                        root = root.child(
                            chrome::control(
                                "fill-shape",
                                if filled {
                                    "☑ Fill shape"
                                } else {
                                    "☐ Fill shape"
                                },
                                p,
                            )
                            .justify_start()
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.change_objects(
                                    |o| {
                                        if let Kind::Shape { filled, .. } = &mut o.kind {
                                            *filled = !*filled;
                                        }
                                    },
                                    cx,
                                );
                            })),
                        );
                    }
                }
            }
        }
        root.child(heading("ARRANGE"))
            .child(
                chrome::control("duplicate", "Duplicate", p)
                    .on_click(cx.listener(|v, _, _, cx| v.duplicate_selection(cx))),
            )
            .child(
                chrome::control("bring-front", "Bring front", p)
                    .on_click(cx.listener(|v, _, _, cx| v.bring_front(cx))),
            )
            .child(
                chrome::control("delete", "Delete", p)
                    .text_color(p.danger)
                    .on_click(cx.listener(|v, _, _, cx| v.delete(cx))),
            )
    }
    fn property_row(
        &self,
        a: usize,
        a_label: &'static str,
        b: usize,
        b_label: &'static str,
        p: Palette,
    ) -> Div {
        let field = |index: usize, label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap(scaled(3.0))
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(scaled(11.0))
                        .text_color(p.muted)
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(self.inspector.inputs[index].clone()),
                )
        };
        div()
            .flex()
            .gap(scaled(6.0))
            .child(field(a, a_label))
            .child(field(b, b_label))
    }
}
