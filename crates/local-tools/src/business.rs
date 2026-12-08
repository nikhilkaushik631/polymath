//! Local arithmetic with exact decimal inputs; no currency rates, tax rules or advice.
use crate::{Field, FieldKind, Output, Parameters, Tool};
use serde_json::json;

const MONEY_MAX: i128 = 100_000_000_000_000; // 1 trillion currency units, in cents.
const COUNT_MAX: i128 = 1_000_000_000_000;
const RATE_SCALE: i128 = 1_000_000; // Percent with four decimal places.
const ROUNDING: &str = "Exact decimal inputs; round half away from zero only at the stated output precision. Monetary inputs have at most 2 decimal places and a maximum of 1000000000000.00. One common currency; no taxes or fees are inferred.";
const fn number(key: &'static str, label: &'static str, default: &'static str) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Number,
    }
}
const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Business",
        description,
        input_label: "",
        input_hint: "",
        fields,
    }
}
pub static TOOLS: &[Tool] = &[
    tool(
        "discount-calculator",
        "Discount Calculator",
        "Apply a percentage discount and see the savings and final price, rounded to cents.",
        &[
            number("price", "Original price", "100.00"),
            number("rate", "Discount (%)", "20"),
        ],
    ),
    tool(
        "tip-calculator",
        "Tip Calculator",
        "Calculate a tip and the total bill, rounded to cents.",
        &[
            number("bill", "Bill amount", "100.00"),
            number("rate", "Tip (%)", "15"),
        ],
    ),
    tool(
        "split-bill",
        "Split Bill Calculator",
        "Split a total into cent-valued shares without losing money to rounding. Any remainder is distributed one extra cent per person.",
        &[
            number("total", "Total to split", "100.00"),
            number("people", "Number of people", "3"),
        ],
    ),
    tool(
        "unit-price",
        "Unit Price Comparison",
        "Compare prices using the same currency and quantity unit. The cheaper option is determined before display rounding.",
        &[
            number("price_a", "Price A", "10.00"),
            number("quantity_a", "Quantity A (same unit as B)", "2"),
            number("price_b", "Price B", "12.00"),
            number("quantity_b", "Quantity B", "3"),
        ],
    ),
    tool(
        "commission-calculator",
        "Commission Calculator",
        "Calculate a flat percentage commission and the sales amount remaining after it.",
        &[
            number("sales", "Sales amount", "1000.00"),
            number("rate", "Commission (%)", "5"),
        ],
    ),
    tool(
        "markup-calculator",
        "Markup Calculator",
        "Add a percentage of cost to find the selling price. The markup is based on cost.",
        &[
            number("cost", "Cost", "80.00"),
            number("rate", "Markup on cost (%)", "25"),
        ],
    ),
    tool(
        "profit-margin",
        "Profit Margin Calculator",
        "Calculate profit, margin as a percentage of revenue, and markup as a percentage of cost. A zero denominator gives an undefined percentage.",
        &[
            number("revenue", "Revenue", "100.00"),
            number("cost", "Cost", "80.00"),
        ],
    ),
    tool(
        "break-even-calculator",
        "Break-even Calculator",
        "Find the whole units needed to cover fixed costs, rounded upward. Selling price must exceed variable cost per unit.",
        &[
            number("fixed", "Fixed cost", "1000.00"),
            number("price", "Selling price per unit", "25.00"),
            number("variable", "Variable cost per unit", "10.00"),
        ],
    ),
    tool(
        "cpc-calculator",
        "Cost per Click Calculator",
        "Divide campaign spend by clicks to find the average cost per click.",
        &[
            number("spend", "Campaign spend", "125.00"),
            number("clicks", "Clicks", "200"),
        ],
    ),
    tool(
        "cpm-calculator",
        "Cost per Thousand Impressions",
        "Calculate campaign spend per thousand impressions.",
        &[
            number("spend", "Campaign spend", "125.00"),
            number("impressions", "Impressions", "50000"),
        ],
    ),
];

fn decimal(raw: &str, precision: u32, maximum: i128, label: &str) -> Result<i128, String> {
    let text = raw.trim();
    if text.is_empty() || text.len() > 64 {
        return Err(format!("{label}: enter a nonnegative decimal number."));
    }
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > precision as usize
        || (text.contains('.') && (fraction.is_empty() || precision == 0))
    {
        return Err(format!(
            "{label}: use digits and at most {precision} decimal places; no signs, separators or exponents."
        ));
    }
    let scale = 10_i128.pow(precision);
    let whole: i128 = whole
        .parse()
        .map_err(|_| format!("{label}: number is too large."))?;
    let fraction_value: i128 = if fraction.is_empty() {
        0
    } else {
        fraction
            .parse()
            .map_err(|_| format!("{label}: invalid decimal."))?
    };
    let fractional = fraction_value
        .checked_mul(10_i128.pow(precision - fraction.len() as u32))
        .ok_or("Decimal overflow.")?;
    let value = whole
        .checked_mul(scale)
        .and_then(|v| v.checked_add(fractional))
        .ok_or_else(|| format!("{label}: number is too large."))?;
    if value > maximum {
        return Err(format!(
            "{label}: exceeds the maximum {}.",
            fixed(maximum, precision)
        ));
    }
    Ok(value)
}
fn fixed(value: i128, precision: u32) -> String {
    let sign = if value < 0 { "-" } else { "" };
    // All values originate from capped decimals/checked arithmetic, never i128::MIN.
    let value = value.unsigned_abs();
    let scale = 10_u128.pow(precision);
    if precision == 0 {
        format!("{sign}{value}")
    } else {
        format!(
            "{sign}{}.{:0width$}",
            value / scale,
            value % scale,
            width = precision as usize
        )
    }
}
fn mul(a: i128, b: i128) -> Result<i128, String> {
    a.checked_mul(b)
        .ok_or_else(|| "Calculation exceeds the integer range.".into())
}
fn add(a: i128, b: i128) -> Result<i128, String> {
    a.checked_add(b)
        .ok_or_else(|| "Calculation exceeds the integer range.".into())
}
fn rounded(numerator: i128, denominator: i128) -> Result<i128, String> {
    if denominator <= 0 {
        return Err("The divisor must be positive.".into());
    }
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let threshold = denominator / 2 + denominator % 2;
    if remainder.unsigned_abs() >= threshold as u128 {
        add(quotient, if numerator < 0 { -1 } else { 1 })
    } else {
        Ok(quotient)
    }
}
fn option(
    tool: &Tool,
    params: &Parameters,
    key: &str,
    precision: u32,
    maximum: i128,
) -> Result<i128, String> {
    let field = tool
        .fields
        .iter()
        .find(|f| f.key == key)
        .ok_or("Unknown calculation field.")?;
    decimal(
        params.get(key).map(String::as_str).unwrap_or(field.default),
        precision,
        maximum,
        field.label,
    )
}
fn positive(value: i128, label: &str) -> Result<i128, String> {
    if value == 0 {
        Err(format!("{label} must be greater than zero."))
    } else {
        Ok(value)
    }
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|t| t.id == id)
        .ok_or("Unknown business utility.")?;
    if !input.trim().is_empty() {
        return Err(
            "Use the labelled options for this calculator; no text input is needed.".into(),
        );
    }
    if input.len() > crate::MAX_INPUT_BYTES
        || params
            .iter()
            .any(|(k, v)| !tool.fields.iter().any(|f| f.key == k) || v.len() > 4096)
    {
        return Err("Unknown option or oversized input.".into());
    }
    let money = |key| option(tool, params, key, 2, MONEY_MAX);
    let count = |key| positive(option(tool, params, key, 0, COUNT_MAX)?, key);
    let result = match id {
        "discount-calculator"
        | "tip-calculator"
        | "commission-calculator"
        | "markup-calculator" => {
            let key = match id {
                "discount-calculator" => "price",
                "tip-calculator" => "bill",
                "commission-calculator" => "sales",
                _ => "cost",
            };
            let base = money(key)?;
            let rate = option(
                tool,
                params,
                "rate",
                4,
                if id == "markup-calculator" {
                    100_000_000
                } else {
                    RATE_SCALE
                },
            )?;
            let adjustment = rounded(mul(base, rate)?, RATE_SCALE)?;
            let mut result =
                json!({"base": fixed(base,2), "rate_percent":fixed(rate,4), "rounding":ROUNDING});
            let (amount_key, total_key, total, formula) = match id {
                "discount-calculator" => (
                    "savings",
                    "final_price",
                    base - adjustment,
                    "savings = round(price × rate / 100, 2); final_price = price − savings",
                ),
                "tip-calculator" => (
                    "tip",
                    "total",
                    add(base, adjustment)?,
                    "tip = round(bill × rate / 100, 2); total = bill + tip",
                ),
                "commission-calculator" => (
                    "commission",
                    "remainder",
                    base - adjustment,
                    "commission = round(sales × rate / 100, 2); remainder = sales − commission",
                ),
                _ => (
                    "markup",
                    "selling_price",
                    add(base, adjustment)?,
                    "markup = round(cost × rate / 100, 2); selling_price = cost + markup",
                ),
            };
            result[amount_key] = json!(fixed(adjustment, 2));
            result[total_key] = json!(fixed(total, 2));
            result["formula"] = json!(formula);
            result
        }
        "split-bill" => {
            let total = money("total")?;
            let people = positive(
                option(tool, params, "people", 0, 1_000_000)?,
                "Number of people",
            )?;
            let low = total / people;
            let remainder = total % people;
            json!({"total":fixed(total,2),"people":people as u64,
                "lower_share":fixed(low,2),"people_paying_lower_share":(people-remainder) as u64,
                "higher_share":if remainder==0 {serde_json::Value::Null} else {json!(fixed(low+1,2))},
                "people_paying_higher_share":remainder as u64,
                "allocation":"The first people_paying_higher_share people pay the higher share; everyone else pays the lower share. The shares sum exactly to total.","rounding":ROUNDING})
        }
        "unit-price" => {
            let a = money("price_a")?;
            let b = money("price_b")?;
            let qa = positive(
                option(tool, params, "quantity_a", 4, 10_000_000_000_000)?,
                "Quantity A",
            )?;
            let qb = positive(
                option(tool, params, "quantity_b", 4, 10_000_000_000_000)?,
                "Quantity B",
            )?;
            let comparison = mul(a, qb)?.cmp(&mul(b, qa)?);
            json!({"unit_price_a":fixed(rounded(mul(a,1_000_000)?,qa)?,4),"unit_price_b":fixed(rounded(mul(b,1_000_000)?,qb)?,4),
                "lower_unit_price":match comparison {std::cmp::Ordering::Less=>"A",std::cmp::Ordering::Greater=>"B",std::cmp::Ordering::Equal=>"Equal"},
                "formula":"unit price = price / quantity; comparison uses exact fractions before rounding", "rounding":ROUNDING})
        }
        "profit-margin" => {
            let revenue = money("revenue")?;
            let cost = money("cost")?;
            let profit = revenue - cost;
            let percent = |denominator| -> Result<serde_json::Value, String> {
                if denominator == 0 {
                    Ok(serde_json::Value::Null)
                } else {
                    Ok(json!(fixed(
                        rounded(mul(profit, RATE_SCALE)?, denominator)?,
                        4
                    )))
                }
            };
            json!({"profit":fixed(profit,2),"margin_percent":percent(revenue)?,"markup_percent":percent(cost)?,"formula":"profit = revenue − cost; margin = profit / revenue × 100; markup = profit / cost × 100; zero-denominator percentage = null","rounding":ROUNDING})
        }
        "break-even-calculator" => {
            let fixed_cost = money("fixed")?;
            let price = money("price")?;
            let variable = money("variable")?;
            if price <= variable {
                return Err(
                    "Selling price must exceed variable cost for a positive contribution per unit."
                        .into(),
                );
            }
            let contribution = price - variable;
            let units = fixed_cost / contribution + i128::from(fixed_cost % contribution != 0);
            json!({"contribution_per_unit":fixed(contribution,2),"whole_units":units as u64,"revenue_at_break_even":fixed(mul(units,price)?,2),"surplus_at_break_even":fixed(mul(units,contribution)?-fixed_cost,2),"formula":"whole units = ceiling(fixed cost / (price − variable cost)); surplus = units × contribution − fixed cost","rounding":ROUNDING})
        }
        "cpc-calculator" | "cpm-calculator" => {
            let spend = money("spend")?;
            let is_cpc = id == "cpc-calculator";
            let events = count(if is_cpc { "clicks" } else { "impressions" })?;
            let units = rounded(mul(spend, if is_cpc { 100 } else { 100_000 })?, events)?;
            let mut result = json!({"spend":fixed(spend,2),"events":events as u64,"formula":if is_cpc {"CPC = spend / clicks"} else {"CPM = spend × 1000 / impressions"},"rounding":ROUNDING});
            result[if is_cpc {
                "cost_per_click"
            } else {
                "cost_per_thousand_impressions"
            }] = json!(fixed(units, 4));
            result
        }
        _ => return Err("Unknown business utility.".into()),
    };
    Output::json(&result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }
    fn result(id: &str, values: &[(&str, &str)]) -> serde_json::Value {
        serde_json::from_str(&run(id, "", &params(values)).expect("valid example").text)
            .expect("JSON result")
    }

    #[test]
    fn documented_examples_cover_every_tool() {
        let catalogue: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-business.json"
        ))
        .expect("catalogue");
        let mut ids = BTreeSet::new();
        for case in catalogue["cases"].as_array().expect("cases") {
            let id = case["id"].as_str().expect("id");
            assert!(ids.insert(id), "duplicate {id}");
            let parameters: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let output =
                crate::run(id, case["input"].as_str().expect("input"), &parameters).expect(id);
            assert_eq!(output.extension, "json");
            let actual: serde_json::Value = serde_json::from_str(&output.text).expect("result");
            for (key, value) in case["expectedFields"].as_object().expect("expected fields") {
                assert_eq!(&actual[key], value, "{id}: {key}");
            }
        }
        assert_eq!(ids, TOOLS.iter().map(|tool| tool.id).collect());
    }
    #[test]
    fn rejects_malformed_and_out_of_range_decimals_and_counts() {
        for value in [
            "",
            "NaN",
            "inf",
            "-1",
            "+1",
            "1e2",
            "1,000",
            ".5",
            "1.",
            "1.001",
            "1..0",
            "１２",
            "1000000000000.01",
        ] {
            assert!(
                run("tip-calculator", "", &params(&[("bill", value)])).is_err(),
                "{value}"
            );
        }
        for value in ["0", "-1", "1.5", "1.0", "1000001"] {
            assert!(run("split-bill", "", &params(&[("people", value)])).is_err());
        }
        assert!(run("discount-calculator", "", &params(&[("rate", "100.0001")])).is_err());
        assert!(run("markup-calculator", "", &params(&[("rate", "10000.0001")])).is_err());
        assert!(run("tip-calculator", "ignored", &Parameters::new()).is_err());
        assert!(run("tip-calculator", "", &params(&[("unknown", "1")])).is_err());
        assert!(run("unit-price", "", &params(&[("quantity_a", "0")])).is_err());
        assert!(run("cpc-calculator", "", &params(&[("clicks", "0")])).is_err());
        assert!(
            run(
                "break-even-calculator",
                "",
                &params(&[("price", "10"), ("variable", "10")])
            )
            .is_err()
        );
    }
    #[test]
    fn money_rounding_is_decimal_and_conserves_totals() {
        let tip = result("tip-calculator", &[("bill", "0.05"), ("rate", "10")]);
        assert_eq!(tip["tip"], "0.01");
        assert_eq!(tip["total"], "0.06");
        let discount = result("discount-calculator", &[("price", "0.05"), ("rate", "10")]);
        assert_eq!(discount["savings"], "0.01");
        assert_eq!(discount["final_price"], "0.04");
        assert_eq!(rounded(-1, 2).expect("round"), -1);
        assert_eq!(rounded(1, 3).expect("round"), 0);
        assert!(mul(i128::MAX, 2).is_err());
        assert!(rounded(1, 0).is_err());
        for (total, people) in [
            (0, 3),
            (1, 3),
            (100, 3),
            (101, 1000),
            (100_000_000_000_000, 1_000_000),
        ] {
            let value = result(
                "split-bill",
                &[("total", &fixed(total, 2)), ("people", &people.to_string())],
            );
            let lower = decimal(
                value["lower_share"].as_str().expect("lower"),
                2,
                MONEY_MAX,
                "lower",
            )
            .expect("amount");
            let high_count = value["people_paying_higher_share"].as_i64().expect("count") as i128;
            let low_count = value["people_paying_lower_share"].as_i64().expect("count") as i128;
            assert_eq!(low_count + high_count, people);
            assert_eq!(lower * low_count + (lower + 1) * high_count, total);
        }
    }
    #[test]
    fn ratios_keep_exact_order_and_handle_losses_and_zero_denominators() {
        let compared = result(
            "unit-price",
            &[
                ("price_a", "1.00"),
                ("quantity_a", "10000"),
                ("price_b", "1.00"),
                ("quantity_b", "10001"),
            ],
        );
        assert_eq!(compared["unit_price_a"], compared["unit_price_b"]);
        assert_eq!(compared["lower_unit_price"], "B");
        let loss = result("profit-margin", &[("revenue", "80"), ("cost", "100")]);
        assert_eq!(loss["profit"], "-20.00");
        assert_eq!(loss["margin_percent"], "-25.0000");
        let zero = result("profit-margin", &[("revenue", "0"), ("cost", "0")]);
        assert!(zero["margin_percent"].is_null());
        assert!(zero["markup_percent"].is_null());
        assert_eq!(
            result("break-even-calculator", &[("fixed", "0")])["whole_units"],
            0
        );
        assert_eq!(
            result("cpc-calculator", &[("spend", "0.01"), ("clicks", "200")])["cost_per_click"],
            "0.0001"
        );
    }
    #[test]
    fn maximum_inputs_stay_exact_without_float_or_unbounded_allocations() {
        assert_eq!(
            result(
                "markup-calculator",
                &[("cost", "1000000000000"), ("rate", "10000")]
            )["selling_price"],
            "101000000000000.00"
        );
        assert_eq!(
            result(
                "break-even-calculator",
                &[
                    ("fixed", "1000000000000"),
                    ("price", "1000000000000"),
                    ("variable", "999999999999.99")
                ]
            )["whole_units"],
            100_000_000_000_000_u64
        );
        assert_eq!(
            result(
                "unit-price",
                &[("price_a", "1000000000000"), ("quantity_a", "0.0001")]
            )["unit_price_a"],
            "10000000000000000.0000"
        );
    }
}
