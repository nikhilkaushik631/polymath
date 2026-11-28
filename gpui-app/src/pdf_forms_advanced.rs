//! Format, Validate, Calculate and Actions tabs from the original Prepare Form dialog.
//! This module is mounted under pdf_forms_view so the common dialog owns all drafts/focus.
use super::*;
use pdfcraft_engine::FieldTrigger;
use pdfcraft_engine::form_scripts::{
    CalcOp, Calculate, DATE_PRESETS, Format, TIME_PRESETS, Validate, format_value,
};

const SEPARATORS: [&str; 5] = ["1,234.56", "1234.56", "1.234,56", "1234,56", "1'234.56"];
const NEGATIVES: [&str; 4] = [
    "-1,234.01",
    "1,234.01 (red)",
    "(1,234.01)",
    "(1,234.01) (red)",
];
const SPECIALS: [&str; 5] = [
    "Zip Code",
    "Zip Code + 4",
    "Phone Number",
    "Social Security Number",
    "Arbitrary Mask",
];
const ACTIONS: [&str; 8] = [
    "Run a JavaScript",
    "Open a web link",
    "Reset a form",
    "Execute a menu item",
    "Go to a page view",
    "Show a field",
    "Hide a field",
    "Submit a form",
];

pub(super) fn initial_inputs(draft: &FieldDraft) -> Vec<(&'static str, String, bool)> {
    let decimals = match &draft.format {
        Format::Number { decimals, .. } | Format::Percent { decimals, .. } => *decimals,
        _ => 2,
    };
    let date = match &draft.format {
        Format::Date(pattern) => pattern.clone(),
        _ => "mm/dd/yyyy".into(),
    };
    let time = match &draft.format {
        Format::Time(pattern) => pattern.clone(),
        _ => "HH:MM".into(),
    };
    let mask = match &draft.format {
        Format::Mask(pattern) => pattern.clone(),
        _ => "999-999".into(),
    };
    let (min, max) = match draft.validate {
        Validate::Range { min, max } => (min.unwrap_or(0.), max.unwrap_or(100.)),
        _ => (0., 100.),
    };
    let notation = match &draft.calculate {
        Calculate::Notation(text) => text.clone(),
        _ => String::new(),
    };
    vec![
        ("decimals", decimals.to_string(), false),
        ("date", date, false),
        ("time", time, false),
        ("mask", mask, false),
        ("minimum", min.to_string(), false),
        ("maximum", max.to_string(), false),
        ("notation", notation, true),
        ("action", String::new(), true),
    ]
}
pub(super) fn read_inputs(
    properties: &Properties,
    draft: &mut FieldDraft,
    cx: &App,
) -> Result<(), String> {
    let number = |key: &str| {
        properties
            .text(key, cx)
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("Enter a finite value for {key}"))
    };
    match &mut draft.format {
        Format::Number { decimals, .. } | Format::Percent { decimals, .. } => {
            *decimals = properties
                .text("decimals", cx)
                .trim()
                .parse::<u8>()
                .ok()
                .filter(|n| *n <= 10)
                .ok_or("Choose between 0 and 10 decimal places")?;
        }
        Format::Date(pattern) => *pattern = properties.text("date", cx),
        Format::Time(pattern) => *pattern = properties.text("time", cx),
        Format::Mask(pattern) => *pattern = properties.text("mask", cx),
        _ => {}
    }
    if let Validate::Range { min, max } = &mut draft.validate {
        if min.is_some() {
            *min = Some(number("minimum")?);
        }
        if max.is_some() {
            *max = Some(number("maximum")?);
        }
        if min.zip(*max).is_some_and(|(min, max)| min > max) {
            return Err("The minimum must not exceed the maximum".into());
        }
    }
    if let Calculate::Notation(text) = &mut draft.calculate {
        *text = properties.text("notation", cx);
    }
    Ok(())
}
impl PdfView {
    fn property_multiline(&self, key: &'static str, label: &'static str, p: Palette) -> AnyElement {
        let Some(input) = self
            .form_editor
            .properties
            .as_ref()
            .and_then(|properties| properties.fields.get(key))
        else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .gap(scaled(4.))
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .child(ui::caption(label, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(scaled(100.))
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .border_1()
                    .border_color(p.line)
                    .child(input.clone()),
            )
            .into_any_element()
    }
    pub(super) fn advanced_property_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(properties) = &self.form_editor.properties else {
            return div().into_any_element();
        };
        let draft = &properties.draft;
        let p = self.palette();
        let mut body = div().flex().flex_col().gap(scaled(9.)).w_full().min_w_0();
        match draft.tab {
            FieldTab::Format => {
                body = body.child(ui::caption("Select format category", p));
                let mut categories = div().flex().flex_wrap().gap(scaled(4.));
                for (index, label) in ["None", "Number", "Percentage", "Date", "Time", "Special"]
                    .into_iter()
                    .enumerate()
                {
                    let selected = match draft.format {
                        Format::None => 0,
                        Format::Number { .. } => 1,
                        Format::Percent { .. } => 2,
                        Format::Date(_) => 3,
                        Format::Time(_) => 4,
                        _ => 5,
                    } == index;
                    categories = categories.child(self.property_option(
                        ("field-format", index),
                        label,
                        selected,
                        move |draft| {
                            draft.format = match index {
                                0 => Format::None,
                                1 => Format::Number {
                                    decimals: 2,
                                    sep: 0,
                                    neg: 0,
                                    currency: String::new(),
                                    prepend: true,
                                },
                                2 => Format::Percent {
                                    decimals: 2,
                                    sep: 0,
                                },
                                3 => Format::Date("mm/dd/yyyy".into()),
                                4 => Format::Time("HH:MM".into()),
                                _ => Format::Special(0),
                            }
                        },
                        cx,
                    ));
                }
                body = body.child(categories);
                match &draft.format {
                    Format::None => {
                        body = body.child(ui::caption("The value is shown as typed.", p))
                    }
                    Format::Number {
                        sep,
                        neg,
                        currency,
                        prepend,
                        ..
                    } => {
                        body = body
                            .child(self.property_input("decimals", "Decimal places", p))
                            .child(self.format_separator(*sep, cx));
                        let mut currencies = div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(4.))
                            .child(ui::caption("Currency symbol", p));
                        for (index, value) in
                            ["", "$", "€", "£", "¥", "CHF "].into_iter().enumerate()
                        {
                            currencies = currencies.child(self.property_option(
                                ("field-currency", index),
                                if value.is_empty() { "None" } else { value },
                                currency == value,
                                move |draft| {
                                    if let Format::Number { currency, .. } = &mut draft.format {
                                        *currency = value.into();
                                    }
                                },
                                cx,
                            ));
                        }
                        body = body.child(currencies).child(self.property_toggle(
                            "currency-before",
                            "Before the number",
                            *prepend,
                            |draft| {
                                if let Format::Number { prepend, .. } = &mut draft.format {
                                    *prepend = !*prepend;
                                }
                            },
                            cx,
                        ));
                        let mut negatives = div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(4.))
                            .child(ui::caption("Negative number style", p));
                        for (index, label) in NEGATIVES.into_iter().enumerate() {
                            negatives = negatives.child(self.property_option(
                                ("field-negative", index),
                                label,
                                *neg == index as u8,
                                move |draft| {
                                    if let Format::Number { neg, .. } = &mut draft.format {
                                        *neg = index as u8;
                                    }
                                },
                                cx,
                            ));
                        }
                        body = body.child(negatives);
                    }
                    Format::Percent { sep, .. } => {
                        body = body
                            .child(self.property_input("decimals", "Decimal places", p))
                            .child(self.format_separator(*sep, cx))
                    }
                    Format::Date(_) | Format::Time(_) => {
                        let time = matches!(draft.format, Format::Time(_));
                        let key = if time { "time" } else { "date" };
                        let presets: Vec<&'static str> = if time {
                            TIME_PRESETS.to_vec()
                        } else {
                            DATE_PRESETS
                                .iter()
                                .copied()
                                .chain(["m/d/yyyy", "mm/dd/yyyy", "yyyy-mm-dd", "dd/mm/yyyy"])
                                .collect()
                        };
                        let mut choices = div().flex().flex_wrap().gap(scaled(4.));
                        for (index, value) in presets.into_iter().enumerate() {
                            choices = choices.child(
                                ui::button(
                                    ("field-date-preset", index),
                                    value,
                                    p,
                                    if properties.text(key, cx) == value {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(input) = this
                                            .form_editor
                                            .properties
                                            .as_ref()
                                            .and_then(|properties| properties.fields.get(key))
                                        {
                                            input.update(cx, |input, cx| input.set_text(value, cx));
                                        }
                                        cx.notify();
                                    },
                                )),
                            );
                        }
                        body = body
                            .child(ui::caption("Format", p))
                            .child(choices)
                            .child(self.property_input(key, "Custom", p));
                    }
                    Format::Special(_) | Format::Mask(_) => {
                        let mut choices = div().flex().flex_wrap().gap(scaled(4.));
                        for (index, label) in SPECIALS.into_iter().enumerate() {
                            let selected = match draft.format {
                                Format::Special(n) => n as usize == index,
                                Format::Mask(_) => index == 4,
                                _ => false,
                            };
                            choices = choices.child(self.property_option(
                                ("field-special", index),
                                label,
                                selected,
                                move |draft| {
                                    draft.format = if index == 4 {
                                        Format::Mask("999-999".into())
                                    } else {
                                        Format::Special(index as u8)
                                    }
                                },
                                cx,
                            ));
                        }
                        body = body.child(choices);
                        if matches!(draft.format, Format::Mask(_)) {
                            body = body.child(self.property_input("mask", "Mask", p)).child(
                                ui::caption(
                                    "9 digit, A letter, O letter or digit, X any character",
                                    p,
                                ),
                            );
                        }
                    }
                }
                if let Ok(mut current) = properties.read_values(cx) {
                    if read_inputs(properties, &mut current, cx).is_ok() {
                        let sample = match current.format {
                            Format::Number { .. } | Format::Percent { .. } => "-1234.5",
                            Format::Date(_) => "10/1/2026",
                            Format::Time(_) => "14:05",
                            Format::Special(2) => "5551234567",
                            Format::Special(_) => "123456789",
                            _ => "",
                        };
                        if !sample.is_empty() {
                            body = body.child(ui::caption(
                                format!("Example: {}", format_value(&current.format, sample)),
                                p,
                            ));
                        }
                    }
                }
            }
            FieldTab::Validate => {
                let ranged = matches!(draft.validate, Validate::Range { .. });
                body = body
                    .child(self.property_option(
                        "field-validate-none",
                        "Field value is not validated",
                        !ranged,
                        |draft| draft.validate = Validate::None,
                        cx,
                    ))
                    .child(self.property_option(
                        "field-validate-range",
                        "Field value is in range",
                        ranged,
                        |draft| {
                            draft.validate = Validate::Range {
                                min: Some(0.),
                                max: Some(100.),
                            }
                        },
                        cx,
                    ));
                if let Validate::Range { min, max } = draft.validate {
                    body = body.child(self.property_toggle(
                        "minimum-enabled",
                        "From",
                        min.is_some(),
                        |draft| {
                            if let Validate::Range { min, .. } = &mut draft.validate {
                                *min = if min.is_some() { None } else { Some(0.) };
                            }
                        },
                        cx,
                    ));
                    if min.is_some() {
                        body = body.child(self.property_input("minimum", "Minimum", p));
                    }
                    body = body.child(self.property_toggle(
                        "maximum-enabled",
                        "To",
                        max.is_some(),
                        |draft| {
                            if let Validate::Range { max, .. } = &mut draft.validate {
                                *max = if max.is_some() { None } else { Some(100.) };
                            }
                        },
                        cx,
                    ));
                    if max.is_some() {
                        body = body.child(self.property_input("maximum", "Maximum", p));
                    }
                }
            }
            FieldTab::Calculate => {
                body = body
                    .child(self.property_option(
                        "field-calc-none",
                        "Value is not calculated",
                        draft.calculate == Calculate::None,
                        |draft| draft.calculate = Calculate::None,
                        cx,
                    ))
                    .child(self.property_option(
                        "field-calc-simple",
                        "Value is the",
                        matches!(draft.calculate, Calculate::Simple { .. }),
                        |draft| {
                            draft.calculate = Calculate::Simple {
                                op: CalcOp::Sum,
                                fields: Vec::new(),
                            }
                        },
                        cx,
                    ));
                if let Calculate::Simple { op, fields } = &draft.calculate {
                    let mut operations = div().flex().flex_wrap().gap(scaled(4.));
                    for (index, value) in CalcOp::ALL.into_iter().enumerate() {
                        operations = operations.child(self.property_option(
                            ("field-calc-op", index),
                            value.label(),
                            *op == value,
                            move |draft| {
                                if let Calculate::Simple { op, .. } = &mut draft.calculate {
                                    *op = value;
                                }
                            },
                            cx,
                        ));
                    }
                    body = body
                        .child(operations)
                        .child(ui::caption("of the following fields:", p));
                    let mut names = div()
                        .id("field-calc-fields")
                        .flex()
                        .flex_col()
                        .max_h(scaled(150.))
                        .overflow_y_scroll();
                    for (index, name) in draft.others.iter().enumerate() {
                        let name = name.clone();
                        let selected = fields.contains(&name);
                        names = names.child(self.property_option(
                            ("field-calc-source", index),
                            format!("{} {name}", if selected { "☑" } else { "☐" }),
                            selected,
                            move |draft| {
                                if let Calculate::Simple { fields, .. } = &mut draft.calculate {
                                    if fields.contains(&name) {
                                        fields.retain(|item| item != &name);
                                    } else {
                                        fields.push(name.clone());
                                    }
                                }
                            },
                            cx,
                        ));
                    }
                    body = body.child(names);
                }
                body = body.child(self.property_option(
                    "field-calc-notation",
                    "Simplified field notation",
                    matches!(draft.calculate, Calculate::Notation(_)),
                    |draft| draft.calculate = Calculate::Notation(String::new()),
                    cx,
                ));
                if matches!(draft.calculate, Calculate::Notation(_)) {
                    body=body.child(self.property_multiline("notation","Expression",p)).child(ui::caption("Field names with + - * / and parentheses; put \\ before spaces in names.",p));
                }
            }
            FieldTab::Actions => {
                body = body
                    .child(ui::section_header("Add an Action", p))
                    .child(ui::caption("Select Trigger", p));
                let mut triggers = div().flex().flex_wrap().gap(scaled(4.));
                for (index, trigger) in FieldTrigger::ALL.into_iter().enumerate() {
                    triggers = triggers.child(self.property_option(
                        ("field-action-trigger", index),
                        trigger.label(),
                        draft.new_action.trigger == trigger,
                        move |draft| draft.new_action.trigger = trigger,
                        cx,
                    ));
                }
                body = body.child(triggers).child(ui::caption("Select Action", p));
                let mut kinds = div().flex().flex_wrap().gap(scaled(4.));
                for (index, label) in ACTIONS.into_iter().enumerate() {
                    kinds = kinds.child(self.property_option(
                        ("field-action-kind", index),
                        label,
                        draft.new_action.kind == index,
                        move |draft| draft.new_action.kind = index,
                        cx,
                    ));
                }
                body = body.child(kinds).child(self.property_multiline(
                    "action",
                    if draft.new_action.kind == 0 {
                        "Script"
                    } else {
                        "Value"
                    },
                    p,
                ));
                let hint = match draft.new_action.kind {
                    0 => "JavaScript",
                    1 => "https://…",
                    2 => "Fields to reset (comma-separated; empty: all)",
                    3 => "Print, NextPage, PrevPage, FirstPage or LastPage",
                    4 => "Page number",
                    5 | 6 => "Field names (comma-separated)",
                    _ => "URL to submit to",
                };
                body = body
                    .child(ui::caption(hint, p))
                    .child(
                        ui::button("field-action-add", "Add", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(properties) = &mut this.form_editor.properties {
                                    properties.draft.new_action.text =
                                        properties.text("action", cx);
                                    match properties.draft.new_action.action() {
                                        Ok(action) => {
                                            let trigger = properties.draft.new_action.trigger;
                                            properties
                                                .draft
                                                .actions
                                                .retain(|(old, _)| *old != trigger);
                                            properties.draft.actions.push((trigger, action));
                                            properties.draft.actions.sort_by_key(|(trigger, _)| {
                                                FieldTrigger::ALL
                                                    .iter()
                                                    .position(|value| value == trigger)
                                            });
                                            properties.dirty = true;
                                            if let Some(input) = properties.fields.get("action") {
                                                input
                                                    .update(cx, |input, cx| input.set_text("", cx));
                                            }
                                        }
                                        Err(error) => properties.error = Some(error),
                                    }
                                }
                                cx.emit(Changed);
                                cx.notify();
                            })),
                    )
                    .child(ui::section_header("Actions", p));
                if draft.actions.is_empty() {
                    body = body.child(ui::caption("No actions", p));
                }
                for (index, (trigger, action)) in draft.actions.iter().enumerate() {
                    body = body.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(scaled(6.))
                            .child(div().flex_1().min_w_0().child(format!(
                                "{}: {}",
                                trigger.label(),
                                action.describe()
                            )))
                            .child(self.property_option(
                                ("field-action-delete", index),
                                "Delete",
                                false,
                                move |draft| {
                                    if index < draft.actions.len() {
                                        draft.actions.remove(index);
                                    }
                                },
                                cx,
                            )),
                    );
                }
            }
            _ => {}
        }
        body.into_any_element()
    }
    fn format_separator(&self, current: u8, cx: &mut Context<Self>) -> AnyElement {
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap(scaled(4.))
            .child(ui::caption("Separator style", self.palette()));
        for (index, label) in SEPARATORS.into_iter().enumerate() {
            row = row.child(self.property_option(
                ("field-separator", index),
                label,
                current == index as u8,
                move |draft| match &mut draft.format {
                    Format::Number { sep, .. } | Format::Percent { sep, .. } => *sep = index as u8,
                    _ => {}
                },
                cx,
            ));
        }
        row.into_any_element()
    }
}
