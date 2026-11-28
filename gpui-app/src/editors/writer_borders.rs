//! Original Writer Borders and Shading draft model from ui-egui/dialogs_para.rs.
//! Native controls are mounted only once the full window is ready.
use serde::Serialize;
use serde_json::{Value, json};
use wordcraft_engine::doc::props::{Border, BorderStyle, Borders, Rgb};

/// A border setting: the presets on the left of the Borders and Page Border tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Setting {
    None,
    Box,
    /// A box with heavier bottom and right lines.
    Shadow,
    /// A box with heavier top and left lines.
    ThreeD,
    Custom,
}

/// Border lines as the dialog edits them: one style, colour and width for the chosen sides.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineForm {
    pub setting: Setting,
    pub style: BorderStyle,
    /// `RRGGBB`, empty for automatic.
    pub color: String,
    pub width: f32,
    /// Top, bottom, left, right, between.
    pub sides: [bool; 5],
}

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;
const BETWEEN: usize = 4;

const STYLES: [(BorderStyle, &str); 8] = [
    (BorderStyle::Single, "Single"),
    (BorderStyle::Dotted, "Dotted"),
    (BorderStyle::Dashed, "Dashed"),
    (BorderStyle::DotDash, "Dot dash"),
    (BorderStyle::Double, "Double"),
    (BorderStyle::Triple, "Triple"),
    (BorderStyle::Thick, "Thick"),
    (BorderStyle::Wave, "Wave"),
];

const WIDTHS: [f32; 9] = [0.25, 0.5, 0.75, 1.0, 1.5, 2.25, 3.0, 4.5, 6.0];

impl LineForm {
    fn read(b: Option<&Borders>) -> LineForm {
        let side = |x: Option<Border>| x.filter(Border::is_visible);
        let s = b
            .map(|b| {
                [
                    side(b.top),
                    side(b.bottom),
                    side(b.left),
                    side(b.right),
                    side(b.between),
                ]
            })
            .unwrap_or_default();
        let on = s.map(|x| x.is_some());
        let first = s.iter().flatten().next().copied();
        let w = |i: usize| s.get(i).copied().flatten().map(|x| x.width).unwrap_or(0.0);
        let four = on[TOP] && on[BOTTOM] && on[LEFT] && on[RIGHT] && !on[BETWEEN];
        let setting = if first.is_none() {
            Setting::None
        } else if four && w(TOP) == w(LEFT) && w(BOTTOM) == w(RIGHT) && w(BOTTOM) > w(TOP) {
            Setting::Shadow
        } else if four && w(TOP) == w(LEFT) && w(BOTTOM) == w(RIGHT) && w(TOP) > w(BOTTOM) {
            Setting::ThreeD
        } else if four && w(TOP) == w(BOTTOM) && w(LEFT) == w(RIGHT) && w(TOP) == w(LEFT) {
            Setting::Box
        } else {
            Setting::Custom
        };
        // The base width of a heavier-sided preset is the lighter side's.
        let width = match setting {
            Setting::Shadow => w(TOP),
            Setting::ThreeD => w(BOTTOM),
            _ => first.map(|f| f.width).unwrap_or(0.5),
        };
        LineForm {
            setting,
            style: first.map(|f| f.style).unwrap_or(BorderStyle::Single),
            color: first
                .and_then(|f| f.color)
                .map(Rgb::hex)
                .unwrap_or_default(),
            width: if width > 0.0 { width } else { 0.5 },
            sides: on,
        }
    }

    fn apply_setting(&mut self, s: Setting) {
        self.setting = s;
        match s {
            Setting::None => self.sides = [false; 5],
            Setting::Box | Setting::Shadow | Setting::ThreeD => {
                self.sides = [true, true, true, true, false]
            }
            Setting::Custom if !self.sides.iter().any(|x| *x) => {
                self.sides = [true, true, true, true, false]
            }
            Setting::Custom => {}
        }
    }

    fn toggle(&mut self, side: usize) {
        if let Some(x) = self.sides.get_mut(side) {
            *x = !*x;
        }
        self.setting = if self.sides.iter().any(|x| *x) {
            Setting::Custom
        } else {
            Setting::None
        };
    }

    /// The width of `side` under the setting (Shadow and 3-D double their heavier sides).
    fn side_width(&self, side: usize) -> f32 {
        let heavy = match self.setting {
            Setting::Shadow => side == BOTTOM || side == RIGHT,
            Setting::ThreeD => side == TOP || side == LEFT,
            _ => false,
        };
        let w = self.width.clamp(0.25, 6.0);
        if heavy { (w * 2.0).min(6.0) } else { w }
    }

    fn border(&self, side: usize) -> Border {
        Border {
            style: self.style,
            width: self.side_width(side),
            color: Rgb::parse(&self.color),
            space: 0.0,
        }
    }

    /// The `sides` parameter of `para.borders` / `design.pageBorders`.
    fn sides_param(&self) -> Value {
        let mut m = serde_json::Map::new();
        for (i, k) in ["top", "bottom", "left", "right", "between"]
            .into_iter()
            .enumerate()
        {
            if self.sides.get(i).copied().unwrap_or(false) {
                let mut side = json!({"style": self.style.ooxml(), "width": self.side_width(i)});
                if Rgb::parse(&self.color).is_some() {
                    side["color"] = json!(self.color);
                }
                m.insert(k.into(), side);
            }
        }
        Value::Object(m)
    }
}

/// The Borders and Shading dialog's fields.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BordersForm {
    /// 0 Borders, 1 Page Border, 2 Shading.
    pub tab: u8,
    pub para: LineForm,
    /// Borders apply to the selected text (a character border) instead of the paragraphs.
    pub to_text: bool,
    pub page: LineForm,
    /// Page borders apply to the whole document instead of this section.
    pub whole_doc: bool,
    /// Fill `RRGGBB`, empty for none.
    pub fill: String,
    pub fill_to_text: bool,
    #[serde(skip)]
    basis: Option<Box<BordersForm>>,
}

impl BordersForm {
    pub fn read(s: &wordcraft_engine::Session, tab: u8) -> Option<BordersForm> {
        let rp = s
            .doc
            .para_at(&s.sel.focus)
            .map(|p| s.doc.styles.resolve_para(&p.props))?;
        let sect = wordcraft_engine::cmd::page::sect(s);
        let mut f = BordersForm {
            tab: tab.min(2),
            para: LineForm::read(rp.borders.as_ref()),
            to_text: false,
            page: LineForm::read(sect.page_borders.as_ref()),
            whole_doc: true,
            fill: rp.shading.map(Rgb::hex).unwrap_or_default(),
            fill_to_text: false,
            basis: None,
        };
        f.page.sides[BETWEEN] = false;
        f.basis = Some(Box::new(f.clone()));
        Some(f)
    }

    /// The commands OK runs, in order: only the parts that changed.
    pub fn commands(&self) -> Vec<(&'static str, Value)> {
        let Some(b) = self.basis.as_deref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if self.para != b.para || self.to_text != b.to_text {
            if self.to_text {
                let first = [TOP, LEFT, BOTTOM, RIGHT]
                    .into_iter()
                    .find(|i| self.para.sides.get(*i).copied().unwrap_or(false));
                let border = match first {
                    Some(i) => self.para.border(i),
                    None => Border {
                        style: BorderStyle::None,
                        width: 0.0,
                        color: None,
                        space: 0.0,
                    },
                };
                out.push(("format.set", json!({"props": {"border": border}})));
            } else {
                out.push(("para.borders", json!({"sides": self.para.sides_param()})));
            }
        }
        if self.page != b.page || self.whole_doc != b.whole_doc {
            let apply = if self.whole_doc {
                "document"
            } else {
                "section"
            };
            out.push((
                "design.pageBorders",
                json!({"sides": self.page.sides_param(), "applyTo": apply}),
            ));
        }
        if self.fill != b.fill || self.fill_to_text != b.fill_to_text {
            let color = Rgb::parse(&self.fill)
                .map(|c| json!(c.hex()))
                .unwrap_or(Value::Null);
            out.push((
                if self.fill_to_text {
                    "format.shading"
                } else {
                    "para.shading"
                },
                json!({"color": color}),
            ));
        }
        out
    }

    /// Apply the changed parts through the retained engine, sharing one undo step.
    pub fn apply(&self, session: &mut wordcraft_engine::Session) -> Result<(), String> {
        for (index, (id, params)) in self.commands().into_iter().enumerate() {
            if index > 0 {
                session.join_next_undo();
            }
            session
                .run(id, &params)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};

pub(super) struct BordersDialog {
    form: BordersForm,
    colors: [Entity<TextInput>; 3],
    menu: Option<&'static str>,
    error: String,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}
impl BordersDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in &self.colors {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
    fn line(&self) -> &LineForm {
        if self.form.tab == 1 {
            &self.form.page
        } else {
            &self.form.para
        }
    }
    fn line_mut(&mut self) -> &mut LineForm {
        if self.form.tab == 1 {
            &mut self.form.page
        } else {
            &mut self.form.para
        }
    }
}
impl EditorView {
    pub(super) fn writer_open_borders(&mut self, tab: u8, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(form) = BordersForm::read(&editor.session, tab) else {
            return;
        };
        let colors = [
            form.para.color.clone(),
            form.page.color.clone(),
            form.fill.clone(),
        ]
        .map(|text| cx.new(|cx| TextInput::new(&text, self.dark, cx)));
        self.writer_form_subscriptions.clear();
        for (index, input) in colors.iter().enumerate() {
            self.writer_form_subscriptions.push(cx.subscribe(
                input,
                move |this, entity, _: &Changed, cx| {
                    let text = entity.read(cx).text().to_owned();
                    if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                        match index {
                            0 => dialog.form.para.color = text,
                            1 => dialog.form.page.color = text,
                            _ => dialog.form.fill = text,
                        }
                    }
                    cx.notify();
                },
            ));
        }
        self.writer_popup = Some(WriterPopup::Borders(BordersDialog {
            form,
            colors,
            menu: None,
            error: String::new(),
            bounds: Rc::new(Cell::new(Bounds::default())),
        }));
        cx.notify();
    }
    fn writer_apply_borders(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Borders(dialog)) = &mut self.writer_popup else {
            return;
        };
        for color in [
            &dialog.form.para.color,
            &dialog.form.page.color,
            &dialog.form.fill,
        ] {
            if !color.trim().is_empty() && Rgb::parse(color).is_none() {
                dialog.error =
                    "Enter a hex color such as 276FAB, or leave it blank for automatic/no fill."
                        .into();
                cx.notify();
                return;
            }
        }
        let form = dialog.form.clone();
        let result = match &mut self.engine {
            Engine::Writer(editor) => form.apply(&mut editor.session),
            _ => return,
        };
        if let Err(error) = result {
            if let Some(WriterPopup::Borders(dialog)) = &mut self.writer_popup {
                dialog.error = error;
            }
        } else {
            self.writer_popup = None;
            self.writer_popup_refocus = true;
            self.writer_form_subscriptions.clear();
            self.render_document(cx);
        }
        cx.notify();
    }
    pub(super) fn writer_borders_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Borders(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let form = &dialog.form;
        let mut tabs = div().flex().flex_wrap().gap(scaled(4.));
        for (index, label) in ["Borders", "Page Border", "Shading"]
            .into_iter()
            .enumerate()
        {
            tabs = tabs.child(
                button(
                    ("borders-tab", index),
                    label,
                    p,
                    if form.tab as usize == index {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                        dialog.form.tab = index as u8;
                        dialog.menu = None;
                    }
                    cx.notify();
                })),
            );
        }
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .child(tabs);
        if form.tab < 2 {
            let line = dialog.line();
            let mut settings = div()
                .w(scaled(90.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(scaled(3.))
                .child("Setting:");
            for (index, (setting, label)) in [
                (Setting::None, "None"),
                (Setting::Box, "Box"),
                (Setting::Shadow, "Shadow"),
                (Setting::ThreeD, "3-D"),
                (Setting::Custom, "Custom"),
            ]
            .into_iter()
            .enumerate()
            {
                settings = settings.child(
                    button(
                        ("border-setting", index),
                        format!(
                            "{} {label}",
                            if line.setting == setting {
                                "◉"
                            } else {
                                "○"
                            }
                        ),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.line_mut().apply_setting(setting);
                        }
                        cx.notify();
                    })),
                );
            }
            let style_name = STYLES
                .iter()
                .find(|(style, _)| *style == line.style)
                .map(|(_, name)| *name)
                .unwrap_or("Single");
            let mut controls = div()
                .w(scaled(135.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(scaled(5.))
                .child("Style:")
                .child(
                    button(
                        "border-style-menu",
                        format!("{style_name} ▾"),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.menu = if dialog.menu == Some("style") {
                                None
                            } else {
                                Some("style")
                            };
                        }
                        cx.notify();
                    })),
                );
            if dialog.menu == Some("style") {
                for (index, (style, label)) in STYLES.into_iter().enumerate() {
                    controls = controls.child(
                        button(("border-style", index), label, p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                                    dialog.line_mut().style = style;
                                    dialog.menu = None;
                                }
                                cx.notify();
                            })),
                    );
                }
            }
            controls = controls
                .child("Color:")
                .child(self.writer_borders_color(form.tab as usize, p, cx))
                .child("Width:")
                .child(
                    button(
                        "border-width-menu",
                        format!("{} pt ▾", line.width),
                        p,
                        ButtonVariant::Secondary,
                    )
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.menu = if dialog.menu == Some("width") {
                                None
                            } else {
                                Some("width")
                            };
                        }
                        cx.notify();
                    })),
                );
            if dialog.menu == Some("width") {
                for (index, width) in WIDTHS.into_iter().enumerate() {
                    controls = controls.child(
                        button(
                            ("border-width", index),
                            format!("{width} pt"),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .justify_start()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                                dialog.line_mut().width = width;
                                dialog.menu = None;
                            }
                            cx.notify();
                        })),
                    );
                }
            }
            let mut preview = div()
                .flex_1()
                .min_w(scaled(180.))
                .flex()
                .flex_col()
                .gap(scaled(6.))
                .child("Preview")
                .child(self.writer_border_preview(p, cx));
            let mut sides = div().w_full().flex().flex_wrap().gap(scaled(3.));
            for (side, label) in [
                (TOP, "Top"),
                (BOTTOM, "Bottom"),
                (LEFT, "Left"),
                (RIGHT, "Right"),
                (BETWEEN, "Between"),
            ] {
                if side == BETWEEN && (form.tab == 1 || form.to_text) {
                    continue;
                }
                sides = sides.child(
                    button(
                        ("border-side", side),
                        label,
                        p,
                        if line.sides[side] {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.line_mut().toggle(side);
                        }
                        cx.notify();
                    })),
                );
            }
            preview = preview.child(sides);
            body = body.child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(scaled(10.))
                    .child(settings)
                    .child(controls)
                    .child(preview),
            );
        } else {
            body = body
                .child("Fill")
                .child(
                    div()
                        .w(scaled(180.))
                        .child(self.writer_borders_color(2, p, cx)),
                )
                .child(self.writer_border_preview(p, cx));
        }
        let selected = match form.tab {
            1 => !form.whole_doc,
            2 => form.fill_to_text,
            _ => form.to_text,
        };
        let labels = if form.tab == 1 {
            ["Whole document", "This section"]
        } else {
            ["Paragraph", "Text"]
        };
        let mut targets = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(scaled(5.))
            .child("Apply to:");
        for (index, label) in labels.into_iter().enumerate() {
            targets = targets.child(
                button(
                    ("border-target", index),
                    format!(
                        "{} {label}",
                        if selected == (index == 1) {
                            "◉"
                        } else {
                            "○"
                        }
                    ),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                        match dialog.form.tab {
                            1 => dialog.form.whole_doc = index == 0,
                            2 => dialog.form.fill_to_text = index == 1,
                            _ => dialog.form.to_text = index == 1,
                        }
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(targets);
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.accent).child(dialog.error.clone()));
        }
        body.child(
            div()
                .w_full()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("borders-ok", "OK", p, ButtonVariant::Primary).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.writer_apply_borders(cx);
                            if this.writer_popup.is_none() {
                                window.focus(&this.writer_focus);
                            }
                        },
                    )),
                )
                .child(
                    button("borders-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.writer_popup = None;
                            this.writer_form_subscriptions.clear();
                            window.focus(&this.writer_focus);
                            cx.notify();
                        }),
                    ),
                ),
        )
        .into_any_element()
    }
}

fn preview_edges(target: usize) -> [[[f32; 2]; 2]; 5] {
    let (left, top, right, bottom) = match target {
        2 => (10., 10., 170., 110.),
        1 => (22., 22., 22. + 136. * 0.62, 36.),
        _ => (22., 22., 158., 66.),
    };
    [
        [[left, top], [right, top]],
        [[left, bottom], [right, bottom]],
        [[left, top], [left, bottom]],
        [[right, top], [right, bottom]],
        [[left, (top + bottom) * 0.5], [right, (top + bottom) * 0.5]],
    ]
}
fn border_preview_line(
    bounds: Bounds<Pixels>,
    points: &[[f32; 2]],
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let Some(first) = points.first() else { return };
    let at = |point: [f32; 2]| {
        gpui::point(
            bounds.left() + scaled(point[0]),
            bounds.top() + scaled(point[1]),
        )
    };
    let mut path = PathBuilder::stroke(scaled(width));
    path.move_to(at(*first));
    for point in points.iter().skip(1) {
        path.line_to(at(*point));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
fn paint_preview_border(
    bounds: Bounds<Pixels>,
    [a, b]: [[f32; 2]; 2],
    style: BorderStyle,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    let width = (width * 1.2).clamp(1., 6.);
    let length = (b[0] - a[0]).hypot(b[1] - a[1]);
    if length <= 0. {
        return;
    }
    let direction = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
    let normal = [-direction[1], direction[0]];
    let at = |distance: f32, offset: f32| {
        [
            a[0] + direction[0] * distance + normal[0] * offset,
            a[1] + direction[1] * distance + normal[1] * offset,
        ]
    };
    match style {
        BorderStyle::None => {}
        BorderStyle::Double | BorderStyle::Triple => {
            let n = if style == BorderStyle::Double { 2 } else { 3 };
            for i in 0..n {
                let offset = (i as f32 - (n as f32 - 1.) / 2.) * 3.;
                border_preview_line(
                    bounds,
                    &[at(0., offset), at(length, offset)],
                    1.,
                    color,
                    window,
                );
            }
        }
        BorderStyle::Dotted | BorderStyle::Dashed | BorderStyle::DotDash => {
            let mut distance = 0.;
            let mut index = 0;
            while distance < length && index < 400 {
                let dash = if style == BorderStyle::Dotted
                    || (style == BorderStyle::DotDash && index % 2 == 1)
                {
                    width
                } else {
                    width * 4.
                };
                let gap = if style == BorderStyle::Dotted {
                    width * 1.5
                } else {
                    width * 2.
                };
                border_preview_line(
                    bounds,
                    &[at(distance, 0.), at((distance + dash).min(length), 0.)],
                    width,
                    color,
                    window,
                );
                distance += dash + gap;
                index += 1;
            }
        }
        BorderStyle::Wave => {
            let n = (length / 4.).ceil().clamp(1., 400.) as usize;
            let points = (0..=n)
                .map(|i| {
                    at(
                        length * i as f32 / n as f32,
                        if i % 2 == 0 { -1.5 } else { 1.5 },
                    )
                })
                .collect::<Vec<_>>();
            border_preview_line(bounds, &points, 1., color, window);
        }
        BorderStyle::Single | BorderStyle::Thick => border_preview_line(
            bounds,
            &[a, b],
            if style == BorderStyle::Thick {
                (width * 1.5).min(6.)
            } else {
                width
            },
            color,
            window,
        ),
    }
}
impl EditorView {
    fn writer_border_preview(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Borders(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let form = &dialog.form;
        let target = if form.tab == 1 {
            2
        } else if (form.tab == 0 && form.to_text) || (form.tab == 2 && form.fill_to_text) {
            1
        } else {
            0
        };
        let line = if form.tab == 2 {
            LineForm::read(None)
        } else {
            dialog.line().clone()
        };
        let shaded = if form.tab == 1 {
            None
        } else {
            Rgb::parse(&form.fill)
        };
        let stored = dialog.bounds.clone();
        let hit = dialog.bounds.clone();
        let interactive = form.tab < 2;
        div()
            .id("borders-preview")
            .w(scaled(180.))
            .h(scaled(120.))
            .flex_shrink_0()
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if !interactive {
                        return;
                    }
                    let bounds = hit.get();
                    if !bounds.contains(&event.position) {
                        return;
                    }
                    let scale = f32::from(scaled(1.));
                    let point = [
                        f32::from(event.position.x - bounds.left()) / scale,
                        f32::from(event.position.y - bounds.top()) / scale,
                    ];
                    let nearest = preview_edges(target)
                        .into_iter()
                        .enumerate()
                        .filter(|(index, _)| *index != BETWEEN || target == 0)
                        .filter_map(|(index, [a, b])| {
                            let dx = b[0] - a[0];
                            let dy = b[1] - a[1];
                            let len = dx * dx + dy * dy;
                            let t = if len > 0. {
                                ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / len
                            } else {
                                0.
                            }
                            .clamp(0., 1.);
                            let distance =
                                (point[0] - a[0] - t * dx).hypot(point[1] - a[1] - t * dy);
                            (distance < 14.).then_some((index, distance))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((side, _)) = nearest {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.line_mut().toggle(side);
                        }
                        cx.notify();
                    }
                    cx.stop_propagation();
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| stored.set(bounds),
                    move |bounds, (), window, _| {
                        let rect = |x: f32, y: f32, w: f32, h: f32| {
                            Bounds::new(
                                point(bounds.left() + scaled(x), bounds.top() + scaled(y)),
                                size(scaled(w), scaled(h)),
                            )
                        };
                        let edges = preview_edges(target);
                        if let Some(Rgb(r, g, b)) = shaded {
                            let a = edges[0][0];
                            let btm = edges[1][1];
                            window.paint_quad(fill(
                                rect(a[0], a[1], btm[0] - a[0], btm[1] - a[1]),
                                rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)),
                            ));
                        }
                        for (start, count, last) in [(28., 4, 0.6), (76., 3, 0.4)] {
                            for row in 0..count {
                                let w = 128. * if row + 1 == count { last } else { 1. };
                                window.paint_quad(fill(
                                    rect(26., start + row as f32 * 9., w, 4.),
                                    p.muted.opacity(0.45),
                                ));
                            }
                        }
                        let color: Hsla = Rgb::parse(&line.color)
                            .map(|Rgb(r, g, b)| {
                                rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
                                    .into()
                            })
                            .unwrap_or(p.ink);
                        for (side, edge) in edges.into_iter().enumerate() {
                            if line.sides[side] && (side != BETWEEN || target == 0) {
                                paint_preview_border(
                                    bounds,
                                    edge,
                                    line.style,
                                    line.side_width(side),
                                    color,
                                    window,
                                );
                            }
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}

impl EditorView {
    fn writer_borders_color(&self, slot: usize, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Borders(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let text = dialog.colors[slot].read(cx).text();
        let current = if text.trim().is_empty() {
            if slot == 2 { "No Color" } else { "Automatic" }
        } else {
            text
        };
        let mut root = div().w_full().flex().flex_col().gap(scaled(4.)).child(
            button(
                ("border-color-menu", slot),
                format!("{current} ▾"),
                p,
                ButtonVariant::Secondary,
            )
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                    dialog.menu = if dialog.menu == Some("color") {
                        None
                    } else {
                        Some("color")
                    };
                }
                cx.notify();
            })),
        );
        if dialog.menu == Some("color") {
            let mut colors = if let Engine::Writer(editor) = &self.engine {
                editor.session.doc.settings.theme_colors.clone()
            } else {
                Vec::new()
            };
            colors.extend([
                Rgb(0, 0, 0),
                Rgb(255, 255, 255),
                Rgb(192, 0, 0),
                Rgb(255, 192, 0),
                Rgb(255, 255, 0),
                Rgb(146, 208, 80),
                Rgb(0, 176, 80),
                Rgb(0, 176, 240),
                Rgb(0, 112, 192),
                Rgb(112, 48, 160),
            ]);
            let mut palette = div().w_full().flex().flex_wrap().gap(scaled(3.));
            for (index, color) in colors.into_iter().enumerate() {
                let hex = color.hex();
                let label = hex.clone();
                let rgb = gpui::rgb(
                    (u32::from(color.0) << 16) | (u32::from(color.1) << 8) | u32::from(color.2),
                );
                palette = palette.child(
                    button(("border-swatch", index), "", p, ButtonVariant::Ghost)
                        .p_0()
                        .w(scaled(19.))
                        .h(scaled(19.))
                        .bg(rgb)
                        .border_1()
                        .border_color(p.line)
                        .tooltip(move |_, cx| crate::components::tooltip(label.clone(), p, cx))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                                dialog.colors[slot]
                                    .update(cx, |input, cx| input.set_text(&hex, cx));
                                match slot {
                                    0 => dialog.form.para.color = hex.clone(),
                                    1 => dialog.form.page.color = hex.clone(),
                                    _ => dialog.form.fill = hex.clone(),
                                }
                                dialog.menu = None;
                            }
                            cx.notify();
                        })),
                );
            }
            root = root
                .child(palette)
                .child(dialog.colors[slot].clone())
                .child(
                    button(
                        "border-auto-color",
                        if slot == 2 { "No Color" } else { "Automatic" },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(WriterPopup::Borders(dialog)) = &mut this.writer_popup {
                            dialog.colors[slot].update(cx, |input, cx| input.set_text("", cx));
                            match slot {
                                0 => dialog.form.para.color.clear(),
                                1 => dialog.form.page.color.clear(),
                                _ => dialog.form.fill.clear(),
                            }
                            dialog.menu = None;
                        }
                        cx.notify();
                    })),
                );
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{BOTTOM, BorderStyle, BordersForm, Setting, TOP};
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn borders_dialog_preserves_untouched_styles_and_groups_changed_tabs_into_one_undo() {
        let mut session = Session::new(Document::from_text("Borders proof"));
        let before = session.doc.clone();
        let mut form = BordersForm::read(&session, 0).unwrap();
        assert!(form.commands().is_empty());
        form.para.apply_setting(Setting::Shadow);
        form.para.width = 1.5;
        form.para.style = BorderStyle::Double;
        form.page.apply_setting(Setting::Box);
        form.fill = "276FAB".into();
        assert_eq!(form.para.side_width(TOP), 1.5);
        assert_eq!(form.para.side_width(BOTTOM), 3.);
        assert_eq!(form.commands().len(), 3);
        form.apply(&mut session).unwrap();
        let para = session.doc.para_at(&session.sel.focus).unwrap();
        assert!(para.props.borders.as_ref().unwrap().bottom.is_some());
        assert_eq!(para.props.shading.unwrap().hex(), "276FAB");
        session.run("edit.undo", &json!({})).unwrap();
        assert_eq!(
            serde_json::to_value(&session.doc).unwrap(),
            serde_json::to_value(&before).unwrap()
        );
    }
    #[test]
    fn clearing_border_sides_emits_explicit_empty_sides() {
        let mut session = Session::new(Document::from_text("Clear border"));
        session.run("para.borders", &json!({"kind":"all"})).unwrap();
        let mut form = BordersForm::read(&session, 0).unwrap();
        form.para.apply_setting(Setting::None);
        assert_eq!(form.commands()[0].1, json!({"sides":{}}));
    }
}
