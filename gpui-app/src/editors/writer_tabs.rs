//! Original Tabs dialog: edit a draft, apply its delta as one engine undo step.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::TextInput,
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use wordcraft_engine::doc::props::{TabAlign, TabLeader, TabStop};

pub(super) struct TabsDialog {
    stops: Vec<TabStop>,
    basis: Vec<TabStop>,
    cleared: Vec<f32>,
    clear_all: bool,
    selected: Option<usize>,
    align: TabAlign,
    leader: TabLeader,
    position: Entity<TextInput>,
    default: Entity<TextInput>,
    basis_default: f32,
}
fn parse_inches(text: &str, minimum: f32) -> Result<f32, String> {
    let points = text
        .trim()
        .trim_end_matches('"')
        .parse::<f32>()
        .ok()
        .map(|v| v * 72.0)
        .filter(|v| v.is_finite() && *v >= minimum && *v <= 1584.0);
    points.ok_or_else(|| format!("Enter inches between {:.3} and 22.", minimum / 72.0))
}
fn delta(
    stops: &[TabStop],
    basis: &[TabStop],
    clear_all: bool,
    default: f32,
    basis_default: f32,
) -> Option<Value> {
    let mut params = serde_json::Map::new();
    if clear_all {
        params.insert("clearAll".into(), json!(true));
        if !stops.is_empty() {
            params.insert("set".into(), json!(stops));
        }
    } else {
        let set: Vec<_> = stops.iter().filter(|stop| !basis.contains(stop)).collect();
        let clear: Vec<_> = basis
            .iter()
            .filter(|old| !stops.iter().any(|s| (s.pos - old.pos).abs() < 0.5))
            .map(|s| s.pos)
            .collect();
        if !set.is_empty() {
            params.insert("set".into(), json!(set));
        }
        if !clear.is_empty() {
            params.insert("clear".into(), json!(clear));
        }
    }
    if (default - basis_default).abs() > 0.0001 {
        params.insert("default".into(), json!(default));
    }
    (!params.is_empty()).then_some(Value::Object(params))
}
impl TabsDialog {
    fn set(&mut self, cx: &App) -> Result<(), String> {
        let pos = parse_inches(self.position.read(cx).text(), -1584.0)?;
        if self.stops.len() >= 64 && !self.stops.iter().any(|s| (s.pos - pos).abs() < 0.5) {
            return Err("A paragraph can have at most 64 tab stops.".into());
        }
        self.stops.retain(|s| (s.pos - pos).abs() >= 0.5);
        self.cleared.retain(|s| (*s - pos).abs() >= 0.5);
        self.stops.push(TabStop {
            pos,
            align: self.align,
            leader: self.leader,
        });
        self.stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
        self.selected = self.stops.iter().position(|s| (s.pos - pos).abs() < 0.5);
        Ok(())
    }
}
impl TabsDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        for field in [&self.position, &self.default] {
            field.update(cx, |input, cx| input.set_dark(dark, cx));
        }
    }
}

impl EditorView {
    pub(super) fn writer_open_tabs(&mut self, cx: &mut Context<Self>) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let Some(para) = editor.session.doc.para_at(&editor.session.sel.focus) else {
            return;
        };
        let resolved = editor.session.doc.styles.resolve_para(&para.props);
        let stops: Vec<_> = resolved
            .tabs
            .iter()
            .copied()
            .filter(|t| t.align != TabAlign::Clear && t.pos.is_finite())
            .take(64)
            .collect();
        let first = stops.first().copied();
        let default = editor.session.doc.settings.default_tab;
        let position = cx.new(|cx| {
            TextInput::new(
                &format!("{:.3}", first.map(|s| s.pos).unwrap_or(0.0) / 72.0),
                self.dark,
                cx,
            )
        });
        let default_input =
            cx.new(|cx| TextInput::new(&format!("{:.3}", default / 72.0), self.dark, cx));
        self.writer_popup = Some(WriterPopup::Tabs(TabsDialog {
            basis: stops.clone(),
            stops,
            cleared: Vec::new(),
            clear_all: false,
            selected: first.map(|_| 0),
            align: first.map(|s| s.align).unwrap_or_default(),
            leader: first.map(|s| s.leader).unwrap_or_default(),
            position,
            default: default_input,
            basis_default: default,
        }));
        self.writer_form_subscriptions.clear();
        cx.notify();
    }
    fn writer_tabs_action(&mut self, action: &str, cx: &mut Context<Self>) {
        let Some(WriterPopup::Tabs(form)) = &mut self.writer_popup else {
            return;
        };
        let result = (|| -> Result<Option<Value>, String> {
            match action {
                "set" => form.set(cx)?,
                "clear" => {
                    let pos = parse_inches(form.position.read(cx).text(), -1584.0)?;
                    let index = form
                        .selected
                        .filter(|i| *i < form.stops.len())
                        .or_else(|| form.stops.iter().position(|s| (s.pos - pos).abs() < 0.5));
                    if let Some(index) = index {
                        form.cleared.push(form.stops.remove(index).pos);
                    }
                    form.selected = None;
                }
                "clearAll" => {
                    form.cleared.extend(form.stops.drain(..).map(|s| s.pos));
                    form.clear_all = true;
                    form.selected = None;
                }
                "apply" => {
                    let pos = parse_inches(form.position.read(cx).text(), -1584.0)?;
                    let default_text = form.default.read(cx).text();
                    let default = if default_text == format!("{:.3}", form.basis_default / 72.0) {
                        form.basis_default
                    } else {
                        parse_inches(default_text, 1.0)?
                    };
                    if form.selected.is_none()
                        && !form.clear_all
                        && pos > 0.0
                        && form.cleared.iter().all(|s| (*s - pos).abs() >= 0.5)
                        && form.stops.iter().all(|s| (s.pos - pos).abs() >= 0.5)
                    {
                        form.set(cx)?;
                    }
                    return Ok(delta(
                        &form.stops,
                        &form.basis,
                        form.clear_all,
                        default,
                        form.basis_default,
                    ));
                }
                _ => {}
            }
            Ok(None)
        })();
        match result {
            Err(error) => self.status = error,
            Ok(params) => {
                self.status.clear();
                if action == "apply" {
                    if let Some(params) = params {
                        if let Err(error) = self.execute("para.tabs", params, cx) {
                            self.status = error;
                            cx.notify();
                            return;
                        }
                    }
                    self.writer_popup = None;
                    self.writer_popup_refocus = true;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn writer_tabs_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Tabs(form)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let mut stops = div()
            .id("writer-tabs-list")
            .h(scaled(96.0))
            .overflow_y_scroll()
            .border_1()
            .border_color(p.line)
            .flex()
            .flex_col();
        for (index, stop) in form.stops.iter().enumerate() {
            stops = stops.child(
                button(
                    ("writer-tab-stop", index),
                    format!("{:.2}\"", stop.pos / 72.0),
                    p,
                    ButtonVariant::Ghost,
                )
                .bg(if form.selected == Some(index) {
                    p.hover
                } else {
                    p.surface
                })
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(WriterPopup::Tabs(f)) = &mut v.writer_popup {
                        if let Some(stop) = f.stops.get(index).copied() {
                            f.selected = Some(index);
                            f.align = stop.align;
                            f.leader = stop.leader;
                            f.position.update(cx, |input, cx| {
                                input.set_text(&format!("{:.3}", stop.pos / 72.0), cx)
                            });
                        }
                    }
                    cx.notify();
                })),
            );
        }
        let mut align = div().flex().flex_wrap().gap(scaled(3.0));
        for (value, label) in [
            (TabAlign::Left, "Left"),
            (TabAlign::Center, "Center"),
            (TabAlign::Right, "Right"),
            (TabAlign::Decimal, "Decimal"),
            (TabAlign::Bar, "Bar"),
        ] {
            align = align.child(
                button(
                    SharedString::from(format!("tab-align-{label}")),
                    format!("{} {label}", if form.align == value { "●" } else { "○" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(WriterPopup::Tabs(f)) = &mut v.writer_popup {
                        f.align = value;
                    }
                    cx.notify();
                })),
            );
        }
        let mut leader = div().flex().flex_wrap().gap(scaled(3.0));
        for (value, label) in [
            (TabLeader::None, "None"),
            (TabLeader::Dot, "1 ……"),
            (TabLeader::Hyphen, "2 ------"),
            (TabLeader::Underscore, "3 ______"),
            (TabLeader::MiddleDot, "4 ······"),
        ] {
            leader = leader.child(
                button(
                    SharedString::from(format!("tab-leader-{label}")),
                    format!("{} {label}", if form.leader == value { "●" } else { "○" }),
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(WriterPopup::Tabs(f)) = &mut v.writer_popup {
                        f.leader = value;
                    }
                    cx.notify();
                })),
            );
        }
        let cleared = if form.clear_all {
            "All".into()
        } else {
            form.cleared
                .iter()
                .map(|v| format!("{:.2}\"", v / 72.0))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let fields = div()
            .flex()
            .gap(scaled(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(scaled(6.0))
                    .child("Tab stop position (inches):")
                    .child(form.position.clone())
                    .child(stops),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(scaled(6.0))
                    .child("Default tab stops (inches):")
                    .child(form.default.clone())
                    .child("Tab stops to be cleared:")
                    .child(div().text_color(p.muted).child(cleared)),
            );
        let mut actions = div().flex().gap(scaled(6.0));
        for (id, label) in [
            ("set", "Set"),
            ("clear", "Clear"),
            ("clearAll", "Clear All"),
            ("apply", "OK"),
        ] {
            actions = actions.child(
                button(
                    SharedString::from(format!("tabs-action-{id}")),
                    label,
                    p,
                    if id == "apply" {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                )
                .on_click(cx.listener(move |v, _, w, cx| {
                    v.writer_tabs_action(id, cx);
                    if v.writer_popup.is_none() {
                        w.focus(&v.writer_focus);
                    }
                })),
            );
        }
        actions = actions.child(
            button("tabs-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(cx.listener(
                |v, _, w, cx| {
                    v.writer_popup = None;
                    w.focus(&v.writer_focus);
                    cx.notify();
                },
            )),
        );
        div()
            .flex()
            .flex_col()
            .gap(scaled(10.0))
            .child(fields)
            .child("Alignment")
            .child(align)
            .child("Leader")
            .child(leader)
            .child(actions)
            .into_any_element()
    }
}
#[cfg(test)]
mod tests {
    use super::{delta, parse_inches};
    use wordcraft_engine::doc::props::{TabAlign, TabLeader, TabStop};
    #[test]
    fn tab_dialog_delta_retains_unedited_stops_and_clears_inherited_positions() {
        let a = TabStop {
            pos: 36.0,
            align: TabAlign::Left,
            leader: TabLeader::None,
        };
        let b = TabStop {
            pos: 72.0,
            align: TabAlign::Right,
            leader: TabLeader::Dot,
        };
        assert!(delta(&[a, b], &[a, b], false, 36.0, 36.0).is_none());
        let change = delta(&[b], &[a, b], false, 36.0, 36.0).unwrap();
        assert_eq!(change["clear"], serde_json::json!([36.0]));
        assert!(change.get("set").is_none());
        let change = delta(&[a], &[b], true, 72.0, 36.0).unwrap();
        assert_eq!(change["clearAll"], true);
        assert_eq!(change["default"], 72.0);
    }
    #[test]
    fn tab_position_validation_rejects_nonfinite_and_out_of_range_values() {
        assert_eq!(parse_inches("0.5\"", 1.0).unwrap(), 36.0);
        for text in ["NaN", "inf", "-1", "23"] {
            assert!(parse_inches(text, 1.0).is_err());
        }
    }
}
