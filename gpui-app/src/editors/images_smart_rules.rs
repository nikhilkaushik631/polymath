//! Original Smart Album rule defaults and structural edits, independent of GPUI.
use lightcraft_engine::catalog::rules::{Kind, field_kind, ops_for};
use lightcraft_engine::catalog::{Rule, RuleSet};
use serde_json::{Value, json};

/// A sensible starting value for `field` / `op`.
pub(super) fn default_value(field: &str, op: &str) -> Value {
    match (field_kind(field), op) {
        (_, "isEmpty" | "isNotEmpty") => Value::Null,
        (Some(Kind::Date), "inLast" | "notInLast") => json!({"n": 30, "unit": "days"}),
        // this year (the catalog's clock): a date that means something, not an empty one that
        // matches nothing ("is") or every date ("between")
        (Some(Kind::Date), "between") => {
            let year = this_year();
            json!([format!("{year}-01"), format!("{year}-12")])
        }
        (Some(Kind::Date), _) => json!(this_year()),
        (Some(Kind::Number), "between") if field == "shutterSpeed" => json!(["1/1000", "1/125"]),
        (Some(Kind::Number), _) if field == "shutterSpeed" => json!("1/250"),
        (Some(Kind::Number), "between") => json!([0, 0]),
        (Some(Kind::Number), _) => json!(if field == "rating" { 3 } else { 0 }),
        (Some(Kind::Choice(c)), _) => json!(c.first().map_or("", |c| c.0)),
        (Some(Kind::Bool), _) => json!(true),
        // picked from the list
        (Some(Kind::Album), _) => Value::Null,
        _ => json!(""),
    }
}

/// The current year, `2026`.
fn this_year() -> String {
    lightcraft_engine::catalog::rules::now()
        .get(..4)
        .unwrap_or("2026")
        .to_string()
}

/// A new rule (Rating ≥ 3).
pub(super) fn new_rule() -> Rule {
    Rule::Field {
        field: "rating".into(),
        op: "gte".into(),
        value: json!(3),
    }
}

pub(super) fn group_mut<'a>(rules: &'a mut RuleSet, path: &[usize]) -> Option<&'a mut RuleSet> {
    let Some((&first, rest)) = path.split_first() else {
        return Some(rules);
    };
    match rules.rules.get_mut(first)? {
        Rule::Group { group } => group_mut(group, rest),
        _ => None,
    }
}
pub(super) fn rule_mut<'a>(rules: &'a mut RuleSet, path: &[usize]) -> Option<&'a mut Rule> {
    let (&last, parent) = path.split_last()?;
    group_mut(rules, parent)?.rules.get_mut(last)
}
pub(super) fn change_field(rule: &mut Rule, id: &str) {
    let Rule::Field { field, op, value } = rule else {
        return;
    };
    *field = id.to_owned();
    let ops = ops_for(field_kind(id).unwrap_or(Kind::Text));
    if !ops.iter().any(|candidate| candidate.0 == op.as_str()) {
        *op = ops.first().map_or("is", |candidate| candidate.0).to_owned();
    }
    *value = default_value(field, op);
}
pub(super) fn change_operator(rule: &mut Rule, id: &str) {
    let Rule::Field { field, op, value } = rule else {
        return;
    };
    if op == id {
        return;
    }
    let special = |value: &str| {
        matches!(
            value,
            "between" | "inLast" | "notInLast" | "isEmpty" | "isNotEmpty"
        )
    };
    let reset = special(op) || special(id);
    *op = id.to_owned();
    if reset {
        *value = default_value(field, op);
    }
}

/// Text fields retain invalid input so the original checker can mark it, rather than silently
/// clamping or discarding a user's rule. Choice/bool/album values use their original pickers.
pub(super) fn text_values(rule: &Rule) -> Vec<String> {
    let Rule::Field { op, value, .. } = rule else {
        return vec![];
    };
    let text = |value: &Value| match value {
        Value::String(value) => value.clone(),
        Value::Null => String::new(),
        value => value.to_string(),
    };
    match op.as_str() {
        "isEmpty" | "isNotEmpty" => vec![],
        "between" => (0..2)
            .map(|index| text(value.get(index).unwrap_or(&Value::Null)))
            .collect(),
        "inLast" | "notInLast" => vec![text(value.get("n").unwrap_or(value))],
        _ => vec![text(value)],
    }
}
pub(super) fn set_text_values(rule: &mut Rule, fields: &[String]) {
    let Rule::Field { field, op, value } = rule else {
        return;
    };
    let parse = |text: &str| {
        if field_kind(field) == Some(Kind::Number) && field != "shutterSpeed" {
            if let Ok(value) = text.parse::<i64>() {
                return json!(value);
            }
            if let Ok(value) = text.parse::<f64>()
                && value.is_finite()
            {
                return json!(value);
            }
        }
        json!(text)
    };
    match op.as_str() {
        "isEmpty" | "isNotEmpty" => {}
        "between" if fields.len() == 2 => *value = json!([parse(&fields[0]), parse(&fields[1])]),
        "inLast" | "notInLast" if !fields.is_empty() => {
            let n = fields[0]
                .parse::<i64>()
                .map_or_else(|_| json!(fields[0]), |n| json!(n));
            let unit = value
                .get("unit")
                .and_then(Value::as_str)
                .unwrap_or("days")
                .to_owned();
            *value = json!({"n": n, "unit": unit});
        }
        _ if !fields.is_empty() => *value = parse(&fields[0]),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{change_field, change_operator, group_mut, new_rule};
    use lightcraft_engine::catalog::{Match, Rule, RuleSet};
    use serde_json::json;
    #[test]
    fn original_rule_changes_preserve_ordinary_values_and_reset_special_shapes() {
        let mut rule = new_rule();
        change_operator(&mut rule, "lte");
        assert!(matches!(&rule, Rule::Field { value, .. } if *value == json!(3)));
        change_operator(&mut rule, "between");
        assert!(matches!(&rule, Rule::Field { value, .. } if *value == json!([0,0])));
        change_field(&mut rule, "shutterSpeed");
        assert!(matches!(&rule, Rule::Field { value, .. } if *value == json!(["1/1000","1/125"])));
        let mut rules = RuleSet {
            mode: Match::All,
            rules: vec![Rule::Group {
                group: RuleSet {
                    mode: Match::Any,
                    rules: vec![rule],
                },
            }],
        };
        assert_eq!(group_mut(&mut rules, &[0]).unwrap().mode, Match::Any);
        assert!(group_mut(&mut rules, &[0, 0]).is_none());
    }
}

#[cfg(test)]
mod value_tests {
    use super::{set_text_values, text_values};
    use lightcraft_engine::catalog::Rule;
    use serde_json::json;
    #[test]
    fn typed_ranges_preserve_shutter_fractions_dates_and_invalid_numbers() {
        let mut shutter = Rule::Field {
            field: "shutterSpeed".into(),
            op: "between".into(),
            value: json!(["1/1000", "1/125"]),
        };
        set_text_values(&mut shutter, &["1/500".into(), "1/60".into()]);
        assert_eq!(text_values(&shutter), vec!["1/500", "1/60"]);
        let mut rating = Rule::Field {
            field: "rating".into(),
            op: "gte".into(),
            value: json!(3),
        };
        set_text_values(&mut rating, &["invalid".into()]);
        assert!(matches!(&rating, Rule::Field { value, .. } if *value == json!("invalid")));
        set_text_values(&mut rating, &["9".into()]);
        assert!(matches!(&rating, Rule::Field { value, .. } if *value == json!(9)));
        let mut date = Rule::Field {
            field: "captureTime".into(),
            op: "inLast".into(),
            value: json!({"n":30,"unit":"months"}),
        };
        set_text_values(&mut date, &["6".into()]);
        assert!(
            matches!(&date, Rule::Field { value, .. } if *value == json!({"n":6,"unit":"months"}))
        );
    }
}
