//! Exact-decimal business metrics. No rates, taxes, files or advice.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::json;

const MONEY_MAX: i128 = 100_000_000_000_000; // 1 trillion units in cents.
const COUNT_MAX: i128 = 1_000_000_000_000;
const ASSUMPTIONS: &str = "Use one currency and one matching measurement period. Exact decimal inputs; no taxes, fees, exchange rates or inflation are inferred. These are arithmetic scenarios, not take-home pay or investment forecasts.";
const ROUNDING: &str = "Amounts: 2 decimal places; percentages: 4; ratios and annual billable hours: 6. Round half away from zero only for display. Required freelance hourly rate is rounded upward to the next cent.";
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
        description,
        category: "Business",
        input_label: "",
        input_hint: "",
        fields,
    }
}
pub static TOOLS: &[Tool] = &[
    tool(
        "conversion-rate",
        "Conversion Rate Calculator",
        "Find the percentage of unique visitors who converted in the same period. Count each converted visitor once; conversions cannot exceed visitors.",
        &[
            number("converted", "Unique converted visitors", "25"),
            number("visitors", "Total unique visitors", "1000"),
        ],
    ),
    tool(
        "ctr-calculator",
        "Click-through Rate Calculator",
        "Divide counted clicks by impressions in the same period. Multiple clicks per impression can produce a rate above 100%; this is not a unique-user probability.",
        &[
            number("clicks", "Counted clicks", "50"),
            number("impressions", "Impressions", "10000"),
        ],
    ),
    tool(
        "freelance-rate-calculator",
        "Freelance Rate Calculator",
        "Cover a supplied annual income target and business costs over your billable hours. The required hourly rate rounds upward to cents. No tax, demand or market rate is inferred.",
        &[
            number("income", "Annual income target before tax", "60000.00"),
            number("costs", "Annual business costs", "12000.00"),
            number("hours", "Working hours per week (0.01–168)", "40"),
            number("weeks", "Working weeks per year (1–52)", "48"),
            number("billable", "Billable share of working hours (%)", "75"),
        ],
    ),
    tool(
        "salary-calculator",
        "Hourly and Annual Pay Calculator",
        "Convert gross hourly or annual pay using your supplied paid hours and weeks. Monthly is annual / 12; weekly is annual / supplied paid weeks. No overtime premium, deductions or take-home pay calculation.",
        &[
            number("amount", "Gross pay amount", "25.00"),
            Field {
                key: "basis",
                label: "Amount is",
                default: "Hourly",
                kind: FieldKind::Choice(&["Hourly", "Annual"]),
            },
            number("hours", "Paid hours per week (0.01–168)", "40"),
            number("weeks", "Paid weeks per year (1–52)", "52"),
        ],
    ),
    tool(
        "revenue-calculator",
        "Revenue Calculator",
        "Multiply one unit price by a whole quantity to estimate gross revenue. This is not profit; returns, discounts and taxes are not inferred.",
        &[
            number("price", "Price per unit", "19.99"),
            number("units", "Whole units sold", "250"),
        ],
    ),
    tool(
        "roas-calculator",
        "Return on Ad Spend",
        "Divide attributable revenue by ad spend for the same campaign and period. Shows a revenue multiple and percentage; ROAS does not subtract costs or measure profit.",
        &[
            number("revenue", "Revenue attributed to the campaign", "10000.00"),
            number("spend", "Ad spend", "2500.00"),
        ],
    ),
    tool(
        "roi-calculator",
        "Return on Investment",
        "Subtract initial cost from the final total value including returned principal, then divide by initial cost. Losses are negative. This simple return is not annualized and excludes unentered fees and cash flows.",
        &[
            number(
                "value",
                "Final total value, including principal",
                "12500.00",
            ),
            number("cost", "Initial investment cost", "10000.00"),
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

fn ratio(numerator: i128, denominator: i128, precision: u32) -> Result<String, String> {
    Ok(fixed(
        rounded(mul(numerator, 10_i128.pow(precision))?, denominator)?,
        precision,
    ))
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown business metric.")?;
    if input.len() > 64
        || params.values().any(|value| value.len() > 64)
        || params
            .keys()
            .any(|key| !tool.fields.iter().any(|field| field.key == key))
    {
        return Err("Use the declared fields only, with at most 64 bytes per field.".into());
    }
    if !input.trim().is_empty() {
        return Err(
            "Use the labelled numeric options; this calculator needs no text input.".into(),
        );
    }
    for field in tool.fields {
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    let money = |key| option(tool, params, key, 2, MONEY_MAX);
    let count = |key| option(tool, params, key, 0, COUNT_MAX);
    let schedule = || -> Result<(i128, i128), String> {
        Ok((
            positive(option(tool, params, "hours", 2, 16_800)?, "Hours per week")?,
            positive(option(tool, params, "weeks", 0, 52)?, "Weeks per year")?,
        ))
    };
    let mut result = match id {
        "conversion-rate" => {
            let converted = count("converted")?;
            let visitors = positive(count("visitors")?, "Total unique visitors")?;
            if converted > visitors {
                return Err(
                    "Unique converted visitors cannot exceed total unique visitors.".into(),
                );
            }
            json!({"converted_visitors":converted as u64,"visitors":visitors as u64,
                "conversion_ratio":ratio(converted,visitors,6)?,"conversion_percent":ratio(mul(converted,100)?,visitors,4)?,
                "formula":"conversion percent = unique converted visitors / total unique visitors × 100"})
        }
        "ctr-calculator" => {
            let clicks = count("clicks")?;
            let impressions = positive(count("impressions")?, "Impressions")?;
            json!({"clicks":clicks as u64,"impressions":impressions as u64,
                "clicks_per_impression":ratio(clicks,impressions,6)?,"ctr_percent":ratio(mul(clicks,100)?,impressions,4)?,
                "formula":"CTR percent = counted clicks / impressions × 100; repeated clicks may exceed 100%"})
        }
        "revenue-calculator" => {
            let price = money("price")?;
            let units = count("units")?;
            json!({"price_per_unit":fixed(price,2),"units":units as u64,"gross_revenue":fixed(mul(price,units)?,2),
                "formula":"gross revenue = price per unit × whole units sold"})
        }
        "roas-calculator" => {
            let revenue = money("revenue")?;
            let spend = positive(money("spend")?, "Ad spend")?;
            json!({"attributed_revenue":fixed(revenue,2),"ad_spend":fixed(spend,2),
                "revenue_multiple":ratio(revenue,spend,6)?,"roas_percent":ratio(mul(revenue,100)?,spend,4)?,
                "formula":"ROAS = attributable revenue / ad spend; percent = ROAS × 100; costs are not subtracted"})
        }
        "roi-calculator" => {
            let value = money("value")?;
            let cost = positive(money("cost")?, "Initial investment cost")?;
            let gain = value
                .checked_sub(cost)
                .ok_or("Gain exceeds the integer range.")?;
            json!({"final_value":fixed(value,2),"initial_cost":fixed(cost,2),"net_gain":fixed(gain,2),
                "roi_ratio":ratio(gain,cost,6)?,"roi_percent":ratio(mul(gain,100)?,cost,4)?,
                "formula":"net gain = final total value − initial cost; ROI percent = net gain / initial cost × 100; not annualized"})
        }
        "salary-calculator" => {
            let amount = money("amount")?;
            let (hours, weeks) = schedule()?;
            let yearly_hours = mul(hours, weeks)?; // Hundredths of one hour.
            let basis = parameter(params, "basis", "Hourly");
            let (annual_n, annual_d) = if basis == "Hourly" {
                (mul(amount, yearly_hours)?, 100)
            } else {
                (amount, 1)
            };
            json!({"basis":basis,"input_amount":fixed(amount,2),"paid_hours_per_week":fixed(hours,2),"paid_weeks_per_year":weeks as u64,
                "paid_hours_per_year":fixed(yearly_hours,2),"annual_gross":fixed(rounded(annual_n,annual_d)?,2),
                "monthly_gross":fixed(rounded(annual_n,mul(annual_d,12)?)?,2),
                "weekly_gross":fixed(rounded(annual_n,mul(annual_d,weeks)?)?,2),
                "hourly_gross":fixed(rounded(mul(annual_n,100)?,mul(annual_d,yearly_hours)?)?,2),
                "formula":"annual = hourly × paid hours/week × paid weeks/year; hourly = annual / paid hours/year; monthly = annual / 12; weekly = annual / paid weeks/year; derive each from the unrounded amount"})
        }
        "freelance-rate-calculator" => {
            let income = money("income")?;
            let costs = money("costs")?;
            let target = add(income, costs)?;
            let (hours, weeks) = schedule()?;
            let billable = positive(
                option(tool, params, "billable", 2, 10_000)?,
                "Billable share",
            )?;
            // Hours are hundredths; percent is hundredths of a percent: /1,000,000 hours.
            let billable_n = mul(mul(hours, weeks)?, billable)?;
            let rate_n = mul(target, 1_000_000)?;
            let rate = add(rate_n / billable_n, i128::from(rate_n % billable_n != 0))?;
            json!({"annual_income_target":fixed(income,2),"annual_business_costs":fixed(costs,2),"annual_revenue_target":fixed(target,2),
                "working_hours_per_week":fixed(hours,2),"working_weeks_per_year":weeks as u64,"billable_percent":fixed(billable,2),
                "billable_hours_per_year":ratio(billable_n,1_000_000,6)?,"required_hourly_rate":fixed(rate,2),
                "annual_revenue_at_rate":fixed(rounded(mul(rate,billable_n)?,1_000_000)?,2),
                "formula":"billable hours/year = hours/week × weeks/year × billable percent / 100; required hourly rate = ceiling-to-cent((income target + costs) / billable hours/year)"})
        }
        _ => return Err("Unknown business metric.".into()),
    };
    result["assumptions"] = json!(ASSUMPTIONS);
    result["rounding"] = json!(ROUNDING);
    let output = Output::json(&result)?;
    if output.text.len() > 16 * 1024 {
        return Err("Business metric result exceeds 16 KiB.".into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn parameters(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }
    fn result(id: &str, values: &[(&str, &str)]) -> serde_json::Value {
        serde_json::from_str(&run(id, "", &parameters(values)).unwrap().text).unwrap()
    }
    fn bad(id: &str, values: &[(&str, &str)]) {
        let error = run(id, "", &parameters(values)).unwrap_err();
        assert!(!error.is_empty() && error.len() < 512);
    }

    #[test]
    fn business_metrics_shared_exact_fixtures_cover_all_seven_contracts() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-business-metrics.json"
        ))
        .unwrap();
        let cases = fixtures["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 25);
        let mut ids = BTreeSet::new();
        for case in cases {
            let id = case["id"].as_str().unwrap();
            ids.insert(id);
            let params: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
            let output = run(id, case["input"].as_str().unwrap(), &params).unwrap();
            assert_eq!(output.extension, "json");
            let value: serde_json::Value = serde_json::from_str(&output.text).unwrap();
            assert_eq!(value, case["expectedJson"], "{id}");
            assert!(output.text.len() < 16 * 1024);
            assert_eq!(output, run(id, "", &params).unwrap());
        }
        assert_eq!(ids, TOOLS.iter().map(|tool| tool.id).collect());
    }

    #[test]
    fn exact_rounding_keeps_signed_ties_and_rejects_bad_divisors() {
        assert_eq!(rounded(1, 2).unwrap(), 1);
        assert_eq!(rounded(-1, 2).unwrap(), -1);
        assert_eq!(rounded(-1, 3).unwrap(), 0);
        assert_eq!(rounded(5, 3).unwrap(), 2);
        assert_eq!(ratio(-1, 2_000_000, 6).unwrap(), "-0.000001");
        assert_eq!(fixed(0, 4), "0.0000");
        assert!(rounded(1, 0).is_err());
        assert!(rounded(1, -1).is_err());
        assert!(mul(i128::MAX, 2).is_err());
        assert!(add(i128::MAX, 1).is_err());
    }

    #[test]
    fn zero_denominators_never_become_infinity_or_a_misleading_zero() {
        for (id, key) in [
            ("conversion-rate", "visitors"),
            ("ctr-calculator", "impressions"),
            ("roas-calculator", "spend"),
            ("roi-calculator", "cost"),
            ("salary-calculator", "hours"),
            ("salary-calculator", "weeks"),
            ("freelance-rate-calculator", "hours"),
            ("freelance-rate-calculator", "weeks"),
            ("freelance-rate-calculator", "billable"),
        ] {
            bad(id, &[(key, "0")]);
        }
    }

    #[test]
    fn malformed_nonfinite_and_oversized_inputs_are_rejected_directly() {
        for tool in TOOLS {
            assert!(run(tool.id, "unexpected input", &Parameters::new()).is_err());
            assert!(run(tool.id, &" ".repeat(65), &Parameters::new()).is_err());
            assert!(run(tool.id, "", &parameters(&[("unknown", "1")])).is_err());
            for field in tool.fields {
                if matches!(field.kind, FieldKind::Number) {
                    for value in [
                        "", "NaN", "Infinity", "-1", "+1", "1e3", "1,000", ".5", "1.", "１", "1\n2",
                    ] {
                        bad(tool.id, &[(field.key, value)]);
                    }
                    bad(tool.id, &[(field.key, &"0".repeat(65))]);
                }
            }
        }
        assert!(run("missing", "", &Parameters::new()).is_err());
        bad("salary-calculator", &[("basis", "Monthly")]);
    }

    #[test]
    fn count_currency_schedule_and_conversion_boundaries_are_explicit() {
        bad(
            "conversion-rate",
            &[("converted", "1001"), ("visitors", "1000")],
        );
        bad("conversion-rate", &[("converted", "1.0")]);
        bad("ctr-calculator", &[("clicks", "1000000000001")]);
        bad("revenue-calculator", &[("price", "1000000000000.01")]);
        bad("revenue-calculator", &[("price", "0.001")]);
        bad("revenue-calculator", &[("units", "1.5")]);
        for id in ["salary-calculator", "freelance-rate-calculator"] {
            bad(id, &[("hours", "168.01")]);
            bad(id, &[("hours", "0.001")]);
            bad(id, &[("weeks", "53")]);
            bad(id, &[("weeks", "1.5")]);
            assert!(run(id, "", &parameters(&[("hours", "168"), ("weeks", "52")])).is_ok());
        }
        bad("freelance-rate-calculator", &[("billable", "100.01")]);
        bad("freelance-rate-calculator", &[("billable", "0.001")]);
        assert_eq!(
            result("ctr-calculator", &[("clicks", "3"), ("impressions", "2")])["ctr_percent"],
            "150.0000"
        );
        assert_eq!(
            result("roi-calculator", &[("value", "0"), ("cost", "0.01")])["roi_percent"],
            "-100.0000"
        );
    }

    #[test]
    fn salary_uses_the_unrounded_schedule_for_each_result() {
        let value = result(
            "salary-calculator",
            &[("amount", "0.01"), ("hours", "0.50"), ("weeks", "1")],
        );
        assert_eq!(value["annual_gross"], "0.01");
        assert_eq!(value["hourly_gross"], "0.01"); // Reusing rounded annual would yield 0.02.
        let value = result(
            "salary-calculator",
            &[
                ("amount", "1.00"),
                ("basis", "Annual"),
                ("hours", "3"),
                ("weeks", "1"),
            ],
        );
        assert_eq!(value["hourly_gross"], "0.33");
        assert_eq!(value["monthly_gross"], "0.08");
        assert_eq!(value["weekly_gross"], "1.00");
    }

    #[test]
    fn freelance_cent_ceiling_covers_target_and_one_lower_cent_does_not() {
        for target in (0..=1000).step_by(37) {
            for hours in ["0.01", "3", "37.50"] {
                let income = target.to_string();
                let params = parameters(&[
                    ("income", &income),
                    ("costs", "0"),
                    ("hours", hours),
                    ("weeks", "1"),
                    ("billable", "75"),
                ]);
                let value: serde_json::Value = serde_json::from_str(
                    &run("freelance-rate-calculator", "", &params).unwrap().text,
                )
                .unwrap();
                let rate = decimal(
                    value["required_hourly_rate"].as_str().unwrap(),
                    2,
                    i128::MAX,
                    "rate",
                )
                .unwrap();
                let hours100 = decimal(hours, 2, 16_800, "hours").unwrap();
                let billable_n = hours100 * 7500;
                let required = i128::from(target) * 100 * 1_000_000;
                assert!(rate * billable_n >= required);
                if rate > 0 {
                    assert!((rate - 1) * billable_n < required);
                }
            }
        }
        let tiny = result(
            "freelance-rate-calculator",
            &[
                ("income", "1"),
                ("costs", "0"),
                ("hours", "0.01"),
                ("weeks", "1"),
                ("billable", "0.01"),
            ],
        );
        assert_eq!(tiny["billable_hours_per_year"], "0.000001");
        assert_eq!(tiny["required_hourly_rate"], "1000000.00");
    }

    #[test]
    fn all_defaults_are_valid_and_formulas_assumptions_are_always_present() {
        let mut ids = BTreeSet::new();
        for tool in TOOLS {
            assert!(ids.insert(tool.id));
            assert_eq!(tool.category, "Business");
            assert!(tool.input_label.is_empty());
            let value = result(tool.id, &[]);
            assert_eq!(value["assumptions"], ASSUMPTIONS);
            assert_eq!(value["rounding"], ROUNDING);
            assert!(!value["formula"].as_str().unwrap().is_empty());
        }
    }
}
