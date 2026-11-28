//! Original year/month/day calendar choices for Smart Album date rules.
use super::smart_date::{PickedDate, Precision, View, WEEKDAY_SHORT, in_bounds, month_grid, step};
use super::smart_state::Picker;
use super::*;
use lightcraft_engine::catalog::Rule;

impl ImagesView {
    pub(super) fn open_smart_date(
        &mut self,
        path: Vec<usize>,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog) = &mut self.smart_dialog else {
            return;
        };
        let picker = Picker::Date(path.clone(), index);
        if dialog.picker.as_ref() == Some(&picker) {
            dialog.picker = None;
            cx.notify();
            return;
        }
        let current = dialog
            .inputs
            .get(&path)
            .and_then(|inputs| inputs.get(index))
            .and_then(|input| PickedDate::parse(input.read(cx).text()));
        let today =
            PickedDate::parse(&(self.editor.session.clock)()).unwrap_or(PickedDate::year(2026));
        dialog.date_view = Some(View::open(
            current.unwrap_or(today),
            current
                .map(|date| date.precision())
                .unwrap_or(Precision::Day),
        ));
        dialog.picker = Some(picker);
        cx.notify();
    }
    pub(super) fn smart_date_choices(
        &self,
        path: &[usize],
        index: usize,
        p: Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.smart_dialog.as_ref()?;
        let view = dialog.date_view?;
        let mut rules = dialog.read_rules(cx);
        let rule = smart_rules::rule_mut(&mut rules, path)?;
        let (min, max) = match rule {
            Rule::Field { op, value, .. } if op == "between" => {
                let other = value
                    .get(1usize.saturating_sub(index))
                    .and_then(Value::as_str)
                    .and_then(PickedDate::parse);
                if index == 0 {
                    (None, other)
                } else {
                    (other, None)
                }
            }
            _ => (None, None),
        };
        let selected = dialog
            .inputs
            .get(path)
            .and_then(|inputs| inputs.get(index))
            .and_then(|input| PickedDate::parse(input.read(cx).text()));
        let mut body = components::column()
            .gap(scaled(6.))
            .p(scaled(10.))
            .border_1()
            .border_color(p.line)
            .rounded(scaled(4.));
        let mut precision = components::row().gap(scaled(4.));
        for (number, value) in Precision::ALL.into_iter().enumerate() {
            precision = precision.child(
                button(
                    ("smart-date-precision", number),
                    value.label(),
                    p,
                    if value == view.precision {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(view) = this
                        .smart_dialog
                        .as_mut()
                        .and_then(|dialog| dialog.date_view.as_mut())
                    {
                        view.precision = value;
                    }
                    cx.notify();
                })),
            );
        }
        let label = match view.precision {
            Precision::Day => format!("{} {:04}", month_name(view.month), view.year),
            Precision::Month => format!("{:04}", view.year),
            Precision::Year => format!(
                "{:04}–{:04}",
                view.year.div_euclid(12) * 12,
                (view.year.div_euclid(12) * 12 + 11).min(9999)
            ),
        };
        body = body.child(precision).child(
            components::row()
                .gap(scaled(8.))
                .child(
                    button("smart-date-prev", "‹", p, ButtonVariant::Ghost).on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(view) = this
                                .smart_dialog
                                .as_mut()
                                .and_then(|dialog| dialog.date_view.as_mut())
                            {
                                *view = step(*view, false);
                            }
                            cx.notify();
                        },
                    )),
                )
                .child(div().flex_1().text_center().child(label))
                .child(
                    button("smart-date-next", "›", p, ButtonVariant::Ghost).on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(view) = this
                                .smart_dialog
                                .as_mut()
                                .and_then(|dialog| dialog.date_view.as_mut())
                            {
                                *view = step(*view, true);
                            }
                            cx.notify();
                        },
                    )),
                ),
        );
        let (columns, cells): (usize, Vec<Option<PickedDate>>) = match view.precision {
            Precision::Day => {
                body = body.child(components::row().children(WEEKDAY_SHORT.into_iter().map(
                    |day| {
                        div()
                            .flex_1()
                            .text_center()
                            .text_size(scaled(10.))
                            .text_color(p.muted)
                            .child(day)
                    },
                )));
                (
                    7,
                    month_grid(view.year, view.month)
                        .into_iter()
                        .map(|day| {
                            day.map(|day| PickedDate {
                                year: view.year,
                                month: Some(view.month),
                                day: Some(day),
                            })
                        })
                        .collect(),
                )
            }
            Precision::Month => (
                3,
                (1..=12)
                    .map(|month| {
                        Some(PickedDate {
                            year: view.year,
                            month: Some(month),
                            day: None,
                        })
                    })
                    .collect(),
            ),
            Precision::Year => (
                3,
                (view.year.div_euclid(12) * 12..view.year.div_euclid(12) * 12 + 12)
                    .map(|year| (0..=9999).contains(&year).then(|| PickedDate::year(year)))
                    .collect(),
            ),
        };
        for (row, cells) in cells.chunks(columns).enumerate() {
            let mut line = components::row().gap(scaled(3.));
            for (column, date) in cells.iter().enumerate() {
                if let Some(date) = *date {
                    let disabled = !in_bounds(&date, min.as_ref(), max.as_ref());
                    let label = match view.precision {
                        Precision::Day => date.day.unwrap_or(1).to_string(),
                        Precision::Month => month_name(date.month.unwrap_or(1)).into(),
                        Precision::Year => date.year.to_string(),
                    };
                    let path = path.to_vec();
                    line = line.child(
                        button(
                            ("smart-date-cell", row * columns + column),
                            label,
                            p,
                            if selected == Some(date) {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .flex_1()
                        .min_w_0()
                        .when(disabled, |button| button.opacity(0.35))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                if disabled {
                                    return;
                                }
                                if let Some(dialog) = &mut this.smart_dialog {
                                    if let Some(input) = dialog
                                        .inputs
                                        .get(&path)
                                        .and_then(|inputs| inputs.get(index))
                                    {
                                        input.update(cx, |input, cx| {
                                            input.set_text(&date.iso(), cx)
                                        });
                                        window.focus(&input.read(cx).focus_handle(cx));
                                    }
                                    dialog.picker = None;
                                    dialog.cache = None;
                                }
                                cx.notify();
                            },
                        )),
                    );
                } else {
                    line = line.child(div().flex_1().min_w_0());
                }
            }
            body = body.child(line);
        }
        Some(div().max_w(scaled(330.)).child(body).into_any_element())
    }
}
fn month_name(month: u8) -> &'static str {
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]
    .get(month.saturating_sub(1) as usize)
    .copied()
    .unwrap_or("")
}
