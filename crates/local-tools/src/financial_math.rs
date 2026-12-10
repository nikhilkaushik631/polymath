//! Bounded supplied-rate arithmetic scenarios; registered source, acceptance pending.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::{Value, json};

const LIMIT: f64 = 1_000_000_000_000.0;
const ASSUMPTIONS: &str = "One currency throughout. Supplied rates remain constant; no tax, fees, inflation, market data or provider-specific rounding is inferred. These are mathematical scenarios, not forecasts.";
const ROUNDING: &str = "IEEE-754 arithmetic; format displayed amounts to 2 decimals and rates/years to 6 decimals. Formatting rounds the represented binary value to nearest, ties to even; a mathematical decimal half-cent may lie above or below the binary value and round differently. Target status uses exact supplied decimal inputs. Very small displayed values may round to zero. Results above 1 trillion or nonfinite results are rejected. Nonzero monthly scenarios require finite intermediate compounding factors; all-zero scenarios remain zero.";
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
        category: "Calculators",
        input_label: "",
        input_hint: "",
        fields,
    }
}
pub static TOOLS: &[Tool] = &[
    tool(
        "simple-interest",
        "Simple Interest",
        "Calculate principal plus noncompounding interest from a supplied annual percentage and term in years.",
        &[
            number("principal", "Principal (currency units)", "1000"),
            number("rate", "Annual rate (%)", "5"),
            number("years", "Years (0–100)", "3"),
        ],
    ),
    tool(
        "compound-interest",
        "Compound Interest",
        "Compound a supplied nominal annual rate at an explicit frequency. No contributions or withdrawals.",
        &[
            number("principal", "Principal (currency units)", "1000"),
            number("rate", "Nominal annual rate (%)", "5"),
            number("years", "Whole years (0–100)", "3"),
            Field {
                key: "frequency",
                label: "Compounds per year",
                default: "Monthly",
                kind: FieldKind::Choice(&[
                    "Annual",
                    "Semiannual",
                    "Quarterly",
                    "Monthly",
                    "Daily (365)",
                ]),
            },
        ],
    ),
    tool(
        "cagr-calculator",
        "Compound Annual Growth Rate",
        "Find the equivalent annual compound rate between positive starting and ending values. No intermediate cash flows.",
        &[
            number("start", "Starting value (positive)", "1000"),
            number("end", "Ending value (positive)", "1331"),
            number("years", "Years (0.01–100)", "3"),
        ],
    ),
    tool(
        "inflation-calculator",
        "Inflation Scenario",
        "Show future equivalent cost and future purchasing power from one supplied constant annual inflation rate. Negative rates model deflation.",
        &[
            number("amount", "Amount in today's currency", "1000"),
            number("rate", "Annual inflation rate (%)", "3"),
            number("years", "Whole years (0–100)", "10"),
        ],
    ),
    tool(
        "rule-of-72",
        "Rule of 72",
        "Compare the 72/rate doubling-time approximation with the logarithmic answer for annual compounding. No contributions.",
        &[number("rate", "Positive annual rate (%)", "6")],
    ),
    tool(
        "savings-goal",
        "Savings Goal",
        "Estimate the monthly contribution needed for a target by a fixed month. Shows projected balance using the rounded contribution; provider rounding is excluded.",
        &[
            number("current", "Current savings", "1000"),
            number("target", "Target balance", "10000"),
            number("rate", "Nominal annual rate (%)", "5"),
            number("months", "Whole months (1–1200)", "60"),
            Field {
                key: "timing",
                label: "Contribution timing",
                default: "End of month",
                kind: FieldKind::Choice(&["End of month", "Start of month"]),
            },
        ],
    ),
    tool(
        "sip-calculator",
        "Regular Monthly Investment",
        "Project equal monthly contributions at a supplied nominal annual rate, compounded monthly. Assumes no initial balance.",
        &[
            number("monthly", "Monthly contribution", "100"),
            number("rate", "Nominal annual rate (%)", "5"),
            number("months", "Whole months (1–1200)", "60"),
            Field {
                key: "timing",
                label: "Contribution timing",
                default: "End of month",
                kind: FieldKind::Choice(&["End of month", "Start of month"]),
            },
        ],
    ),
];

// Deliberately exclude exponents, grouping, NaN, infinity and excessive precision.
fn decimal(raw: &str, decimals: usize, min: f64, max: f64, name: &str) -> Result<f64, String> {
    let raw = raw.trim();
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if raw.is_empty()
        || raw.len() > 64
        || whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !fraction.bytes().all(|c| c.is_ascii_digit())
        || fraction.len() > decimals
        || (digits.contains('.') && (fraction.is_empty() || decimals == 0))
    {
        return Err(format!(
            "{name}: use decimal digits with at most {decimals} decimal places; no separators or exponents."
        ));
    }
    let value: f64 = raw
        .parse()
        .map_err(|_| format!("{name}: invalid decimal."))?;
    if !value.is_finite() || !(min..=max).contains(&value) {
        return Err(format!("{name}: enter a value from {min} through {max}."));
    }
    Ok(if value == 0.0 { 0.0 } else { value })
}
fn fixed(value: f64, places: usize) -> Result<String, String> {
    if !value.is_finite() || value.abs() > LIMIT {
        return Err(
            "Calculated result exceeds the finite 1 trillion limit; reduce the values or term."
                .into(),
        );
    }
    // Do not display signed zero for tiny negative growth or rates.
    let value = if value.abs() < 0.5 * 10_f64.powi(-(places as i32)) {
        0.0
    } else {
        value
    };
    Ok(format!("{value:.places$}"))
}
// Zero capital or payments remain exactly zero even if an unused multiplier
// exceeds f64. Positive amounts still fail the displayed-result bound.
fn scale_amount(amount: f64, factor: f64) -> f64 {
    if amount == 0.0 { 0.0 } else { amount * factor }
}
/// Parse a bounded decimal into exact fixed-scale units after normal input validation.
fn decimal_units(raw: &str, places: u32) -> Result<i64, String> {
    let raw = raw.trim();
    if raw.len() > 64 || places > 6 {
        return Err("Exact comparison input exceeds its bound.".into());
    }
    let negative = raw.starts_with('-');
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !fraction.bytes().all(|c| c.is_ascii_digit())
        || fraction.len() > places as usize
    {
        return Err("Invalid exact comparison decimal.".into());
    }
    let whole: i64 = whole
        .parse()
        .map_err(|_| "Exact comparison amount is too large.")?;
    let fraction_value: i64 = if fraction.is_empty() {
        0
    } else {
        fraction
            .parse()
            .map_err(|_| "Invalid exact comparison fraction.")?
    };
    let value = whole
        .checked_mul(10_i64.pow(places))
        .and_then(|n| n.checked_add(fraction_value * 10_i64.pow(places - fraction.len() as u32)))
        .ok_or("Exact comparison amount is too large.")?;
    Ok(if negative { -value } else { value })
}

/// Exact target status, independent of floating-point projection/display rounding.
/// Compare cents × (1_200_000_000 + rate-millionths)^months against target cents
/// × 1_200_000_000^months. At most 1200 factors below 2^32 and two initial limbs
/// require at most 1202 u32 limbs per side (under 10 KiB total limb storage).
fn reaches_target_exact(
    current: &str,
    target: &str,
    rate: &str,
    months: u32,
) -> Result<bool, String> {
    let current = decimal_units(current, 2)?;
    let target = decimal_units(target, 2)?;
    let rate = decimal_units(rate, 6)?;
    if !(0..=100_000_000_000_000).contains(&current)
        || !(0..=100_000_000_000_000).contains(&target)
        || !(-99_000_000..=1_000_000_000).contains(&rate)
        || !(1..=1200).contains(&months)
    {
        return Err("Exact comparison inputs exceed supported bounds.".into());
    }
    if target == 0 {
        return Ok(true);
    }
    if current == 0 {
        return Ok(false);
    }
    if rate == 0 {
        return Ok(current >= target);
    }
    fn limbs(value: i64) -> Vec<u32> {
        let value = value as u64;
        let mut result = Vec::with_capacity(1202);
        result.push(value as u32);
        if value >> 32 != 0 {
            result.push((value >> 32) as u32);
        }
        result
    }
    fn multiply(value: &mut Vec<u32>, factor: u32) {
        let mut carry = 0_u64;
        for digit in value.iter_mut() {
            // u32 × u32 + carry <= u64::MAX; no intermediate can overflow.
            let product = u64::from(*digit) * u64::from(factor) + carry;
            *digit = product as u32;
            carry = product >> 32;
        }
        if carry != 0 {
            value.push(carry as u32);
        }
    }
    let mut left = limbs(current);
    let mut right = limbs(target);
    let factor = (1_200_000_000_i64 + rate) as u32;
    for _ in 0..months {
        multiply(&mut left, factor);
        multiply(&mut right, 1_200_000_000);
    }
    Ok(left
        .len()
        .cmp(&right.len())
        .then_with(|| left.iter().rev().cmp(right.iter().rev()))
        != std::cmp::Ordering::Less)
}
fn frequency(value: &str) -> Result<u32, String> {
    match value {
        "Annual" => Ok(1),
        "Semiannual" => Ok(2),
        "Quarterly" => Ok(4),
        "Monthly" => Ok(12),
        "Daily (365)" => Ok(365),
        _ => Err("Choose a listed compounding frequency.".into()),
    }
}
fn timing(value: &str) -> Result<bool, String> {
    match value {
        "End of month" => Ok(false),
        "Start of month" => Ok(true),
        _ => Err("Choose Start of month or End of month.".into()),
    }
}
/// Monthly factors without subtracting nearly equal powers when rates approach zero.
fn monthly_factors(rate: f64, months: u32, start: bool) -> (f64, f64) {
    let r = rate / 1200.0;
    let exponent = f64::from(months) * r.ln_1p();
    let growth = exponent.exp();
    let payments = if r == 0.0 {
        f64::from(months)
    } else {
        exponent.exp_m1() / r
    };
    (growth, payments * if start { 1.0 + r } else { 1.0 })
}
pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let spec = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown supplied-rate calculator.")?;
    if input.len() > 64 || !input.trim().is_empty() {
        return Err(
            "Use the named fields; primary input must be empty and at most 64 bytes.".into(),
        );
    }
    if params.len() > spec.fields.len()
        || params
            .iter()
            .any(|(k, v)| v.len() > 64 || !spec.fields.iter().any(|f| f.key == k))
    {
        return Err("Unknown option or option exceeds 64 bytes.".into());
    }
    let value = |key: &str| -> &str {
        parameter(
            params,
            key,
            spec.fields
                .iter()
                .find(|f| f.key == key)
                .map_or("", |f| f.default),
        )
    };
    let number = |key: &str, decimals, min, max| decimal(value(key), decimals, min, max, key);
    let money = |key| number(key, 2, 0.0, LIMIT);
    let rate = || number("rate", 6, -99.0, 1000.0);
    let mut result = match id {
        "simple-interest" => {
            let principal = money("principal")?;
            let rate = number("rate", 6, 0.0, 1000.0)?;
            let years = number("years", 2, 0.0, 100.0)?;
            let interest = principal * (rate / 100.0) * years;
            json!({"principal":fixed(principal,2)?,"annual_rate_percent":fixed(rate,6)?,"years":fixed(years,6)?,
                "interest":fixed(interest,2)?,"final_balance":fixed(principal+interest,2)?,"formula":"interest = principal × annual rate / 100 × years; final balance = principal + interest"})
        }
        "compound-interest" => {
            let principal = money("principal")?;
            let rate = rate()?;
            let years = number("years", 0, 0.0, 100.0)? as u32;
            let frequency = frequency(value("frequency"))?;
            let exponent =
                f64::from(years * frequency) * (rate / (100.0 * f64::from(frequency))).ln_1p();
            let final_balance = scale_amount(principal, exponent.exp());
            json!({"principal":fixed(principal,2)?,"nominal_annual_rate_percent":fixed(rate,6)?,"years":years,"compounds_per_year":frequency,
                "interest":fixed(scale_amount(principal,exponent.exp_m1()),2)?,"final_balance":fixed(final_balance,2)?,"formula":"final balance = principal × (1 + annual rate / (100 × compounds per year)) ^ (years × compounds per year)"})
        }
        "cagr-calculator" => {
            let start = number("start", 2, 0.01, LIMIT)?;
            let end = number("end", 2, 0.01, LIMIT)?;
            let years = number("years", 2, 0.01, 100.0)?;
            let cagr = ((end / start).ln() / years).exp_m1() * 100.0;
            json!({"starting_value":fixed(start,2)?,"ending_value":fixed(end,2)?,"years":fixed(years,6)?,"cagr_percent":fixed(cagr,6)?,
                "total_change_percent":fixed((end-start)/start*100.0,6)?,"formula":"CAGR percent = ((ending value / starting value) ^ (1 / years) − 1) × 100"})
        }
        "inflation-calculator" => {
            let amount = money("amount")?;
            let rate = rate()?;
            let years = number("years", 0, 0.0, 100.0)? as u32;
            let factor = (f64::from(years) * (rate / 100.0).ln_1p()).exp();
            json!({"amount_today":fixed(amount,2)?,"annual_inflation_percent":fixed(rate,6)?,"years":years,
                "future_equivalent_cost":fixed(amount*factor,2)?,"future_purchasing_power_in_today_units":fixed(amount/factor,2)?,
                "formula":"factor = (1 + annual inflation / 100) ^ years; future cost = amount × factor; purchasing power = amount / factor"})
        }
        "rule-of-72" => {
            let rate = number("rate", 6, 0.000001, 1000.0)?;
            let approximate = 72.0 / rate;
            let exact = std::f64::consts::LN_2 / (rate / 100.0).ln_1p();
            json!({"annual_rate_percent":fixed(rate,6)?,"approximate_doubling_years":fixed(approximate,6)?,"annual_compound_doubling_years":fixed(exact,6)?,
                "approximation_error_years":fixed(approximate-exact,6)?,"formula":"Rule of 72 years = 72 / annual rate percent; annual compound years = ln(2) / ln(1 + annual rate / 100)",
                "limitation":"The 72/rate estimate is approximate; the logarithmic comparison assumes annual compounding and no cash flows."})
        }
        "savings-goal" | "sip-calculator" => {
            let rate = rate()?;
            let months = number("months", 0, 1.0, 1200.0)? as u32;
            let start = timing(value("timing"))?;
            let amount = money(if id == "sip-calculator" {
                "monthly"
            } else {
                "current"
            })?;
            let target = if id == "savings-goal" {
                money("target")?
            } else {
                0.0
            };
            let (growth, payments) = monthly_factors(rate, months, start);
            // A nonzero scenario requires finite intermediate factors. The all-zero
            // scenario needs no multiplier and remains exactly zero at any valid term.
            if (amount != 0.0 || target != 0.0)
                && (!growth.is_finite() || !payments.is_finite() || payments <= 0.0)
            {
                return Err("Nonzero scenarios require finite compounding factors; reduce the rate or term.".into());
            }
            if id == "sip-calculator" {
                let monthly = amount;
                let contributed = monthly * f64::from(months);
                let balance = scale_amount(monthly, payments);
                json!({"monthly_contribution":fixed(monthly,2)?,"nominal_annual_rate_percent":fixed(rate,6)?,"months":months,"timing":value("timing"),
                    "total_contributions":fixed(contributed,2)?,"investment_growth":fixed(balance-contributed,2)?,"final_balance":fixed(balance,2)?,
                    "formula":"r = annual rate / 1200; factor = ((1 + r) ^ months − 1) / r (months when r = 0), × (1 + r) for start-of-month payments; final balance = monthly contribution × factor"})
            } else {
                let current = amount;
                let future_current = scale_amount(current, growth);
                let needed = ((target - future_current) / payments).max(0.0);
                let displayed = fixed(needed, 2)?;
                let rounded: f64 = displayed
                    .parse()
                    .map_err(|_| "Unable to round contribution.")?;
                let projected = future_current + scale_amount(rounded, payments);
                json!({"current_savings":fixed(current,2)?,"target_balance":fixed(target,2)?,"nominal_annual_rate_percent":fixed(rate,6)?,"months":months,"timing":value("timing"),
                    "future_current_savings":fixed(future_current,2)?,"target_reached_without_contributions":reaches_target_exact(value("current"),value("target"),value("rate"),months)?,"monthly_contribution_estimate":displayed,"projected_balance_with_rounded_contribution":fixed(projected,2)?,
                    "shortfall_with_rounded_contribution":fixed((target-projected).max(0.0),2)?,
                    "formula":"r = annual rate / 1200; growth = (1 + r) ^ months; payment factor = (growth − 1) / r (months when r = 0), × (1 + r) for start-of-month payments; required payment = max(0, (target − current × growth) / payment factor)",
                    "limitation":"The monthly estimate is rounded to the nearest cent and can leave the reported shortfall, even when it rounds to zero. The target-reached flag compares the supplied decimal amounts and rate exactly over the whole monthly term, independently of floating-point display rounding. Contribution and balance estimates still use IEEE-754 arithmetic."})
            }
        }
        _ => return Err("Unknown supplied-rate calculator.".into()),
    };
    result["assumptions"] = Value::String(ASSUMPTIONS.into());
    result["rounding"] = Value::String(ROUNDING.into());
    let output = Output::json(&result)?;
    if output.text.len() > 16 * 1024 {
        return Err("Result exceeds 16 KiB.".into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn params(pairs: &[(&str, &str)]) -> Parameters {
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }
    fn result(id: &str, pairs: &[(&str, &str)]) -> Value {
        serde_json::from_str(&run(id, "", &params(pairs)).unwrap().text).unwrap()
    }
    #[test]
    fn financial_math_shared_full_result_fixtures_cover_all_seven_tools() {
        let fixtures: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-financial-math.json"
        ))
        .unwrap();
        let cases = fixtures["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 37);
        let mut ids = BTreeSet::new();
        for case in cases {
            let id = case["id"].as_str().unwrap();
            ids.insert(id);
            let p: Parameters = serde_json::from_value(case["parameters"].clone()).unwrap();
            let output = run(id, case["input"].as_str().unwrap(), &p).unwrap();
            assert_eq!(output.extension, "json");
            assert_eq!(
                serde_json::from_str::<Value>(&output.text).unwrap(),
                case["expectedJson"],
                "{id}"
            );
            assert_eq!(output, run(id, "", &p).unwrap());
        }
        assert_eq!(ids, TOOLS.iter().map(|t| t.id).collect());
    }
    #[test]
    fn financial_math_rejects_malformed_nonfinite_unknown_and_oversized_input() {
        for t in TOOLS {
            for field in t
                .fields
                .iter()
                .filter(|field| matches!(field.kind, FieldKind::Number))
            {
                for invalid in [
                    "NaN",
                    "inf",
                    "1e2",
                    "+1",
                    ".5",
                    "1.",
                    "1,000",
                    "１２",
                    "1.1234567",
                ] {
                    assert!(
                        run(t.id, "", &params(&[(field.key, invalid)])).is_err(),
                        "{} {invalid}",
                        t.id
                    );
                }
            }
            assert!(run(t.id, "x", &Parameters::new()).is_err());
            assert!(run(t.id, &" ".repeat(65), &Parameters::new()).is_err());
            assert!(run(t.id, "", &params(&[("unknown", "1")])).is_err());
            assert!(run(t.id, "", &params(&[("rate", &"0".repeat(65))])).is_err());
        }
    }
    #[test]
    fn financial_math_domain_boundaries_and_invalid_choices_are_explicit() {
        for pairs in [
            vec![("start", "0")],
            vec![("end", "0")],
            vec![("years", "0")],
        ] {
            assert!(run("cagr-calculator", "", &params(&pairs)).is_err());
        }
        assert!(run("rule-of-72", "", &params(&[("rate", "0")])).is_err());
        assert!(run("simple-interest", "", &params(&[("rate", "-1")])).is_err());
        for id in [
            "compound-interest",
            "inflation-calculator",
            "savings-goal",
            "sip-calculator",
        ] {
            assert!(run(id, "", &params(&[("rate", "-100")])).is_err());
            assert!(run(id, "", &params(&[("rate", "1000.000001")])).is_err());
        }
        assert!(
            run(
                "compound-interest",
                "",
                &params(&[("frequency", "Continuous")])
            )
            .is_err()
        );
        assert!(run("compound-interest", "", &params(&[("years", "1.5")])).is_err());
        for id in ["savings-goal", "sip-calculator"] {
            for month in ["0", "1201", "1.5"] {
                assert!(run(id, "", &params(&[("months", month)])).is_err());
            }
            assert!(run(id, "", &params(&[("timing", "Sometimes")])).is_err());
        }
    }
    #[test]
    fn financial_math_rejects_result_overflow_and_excessive_amounts() {
        assert!(
            run(
                "compound-interest",
                "",
                &params(&[("rate", "1000"), ("years", "100")])
            )
            .is_err()
        );
        assert!(
            run(
                "inflation-calculator",
                "",
                &params(&[("rate", "-99"), ("years", "100")])
            )
            .is_err()
        );
        assert!(
            run(
                "cagr-calculator",
                "",
                &params(&[
                    ("start", "0.01"),
                    ("end", "1000000000000"),
                    ("years", "0.01")
                ])
            )
            .is_err()
        );
        assert!(
            run(
                "simple-interest",
                "",
                &params(&[("principal", "1000000000000.01")])
            )
            .is_err()
        );
        assert!(
            run(
                "sip-calculator",
                "",
                &params(&[("monthly", "1000000000000"), ("months", "2"), ("rate", "0")])
            )
            .is_err()
        );
    }
    #[test]
    fn financial_math_monthly_factors_match_independent_cashflow_recurrence() {
        for rate in [-99.0, -12.0, 0.0, 0.000001, 5.0, 1000.0] {
            for months in [1, 2, 12, 120] {
                for start in [false, true] {
                    let r = rate / 1200.0;
                    let mut balance = 0.0;
                    for _ in 0..months {
                        if start {
                            balance += 1.0;
                        }
                        balance *= 1.0 + r;
                        if !start {
                            balance += 1.0;
                        }
                    }
                    let (_, factor) = monthly_factors(rate, months, start);
                    assert!(
                        (factor - balance).abs() <= balance.abs().max(1.0) * 2e-12,
                        "{rate} {months} {start}"
                    );
                }
            }
        }
    }
    #[test]
    fn financial_math_savings_reports_rounding_shortfall_and_reached_goal() {
        let v = result(
            "savings-goal",
            &[
                ("current", "0"),
                ("target", "100"),
                ("rate", "0"),
                ("months", "3"),
            ],
        );
        assert_eq!(v["monthly_contribution_estimate"], "33.33");
        assert_eq!(v["shortfall_with_rounded_contribution"], "0.01");
        let v = result(
            "savings-goal",
            &[
                ("current", "200"),
                ("target", "100"),
                ("rate", "0"),
                ("months", "3"),
            ],
        );
        assert_eq!(v["monthly_contribution_estimate"], "0.00");
        assert_eq!(v["projected_balance_with_rounded_contribution"], "200.00");
    }
    #[test]
    fn financial_math_zero_capital_and_cashflows_do_not_overflow_unused_factors() {
        for frequency in ["Annual", "Monthly", "Daily (365)"] {
            let value = result(
                "compound-interest",
                &[
                    ("principal", "0"),
                    ("rate", "1000"),
                    ("years", "100"),
                    ("frequency", frequency),
                ],
            );
            assert_eq!(value["final_balance"], "0.00");
            assert_eq!(value["interest"], "0.00");
        }
        for rate in ["-99", "1000"] {
            let value = result(
                "inflation-calculator",
                &[("amount", "0"), ("rate", rate), ("years", "100")],
            );
            assert_eq!(value["future_equivalent_cost"], "0.00");
            assert_eq!(value["future_purchasing_power_in_today_units"], "0.00");
        }
        let value = result(
            "sip-calculator",
            &[("monthly", "0"), ("rate", "1000"), ("months", "1200")],
        );
        assert_eq!(value["final_balance"], "0.00");
        let value = result(
            "savings-goal",
            &[
                ("current", "0"),
                ("target", "0"),
                ("rate", "1000"),
                ("months", "1200"),
            ],
        );
        assert_eq!(value["projected_balance_with_rounded_contribution"], "0.00");
        assert_eq!(value["target_reached_without_contributions"], true);
        let error = run(
            "savings-goal",
            "",
            &params(&[
                ("current", "0"),
                ("target", "100"),
                ("rate", "1000"),
                ("months", "1200"),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("finite compounding factors"));
    }
    #[test]
    fn financial_math_savings_goal_accounts_for_losses_and_rounding_to_zero() {
        let value = result(
            "savings-goal",
            &[
                ("current", "100"),
                ("target", "100"),
                ("rate", "-12"),
                ("months", "12"),
            ],
        );
        assert_eq!(value["target_reached_without_contributions"], false);
        assert_ne!(value["monthly_contribution_estimate"], "0.00");
        let value = result(
            "savings-goal",
            &[
                ("current", "0"),
                ("target", "0.01"),
                ("rate", "0"),
                ("months", "1200"),
            ],
        );
        assert_eq!(value["target_reached_without_contributions"], false);
        assert_eq!(value["monthly_contribution_estimate"], "0.00");
        assert_eq!(value["shortfall_with_rounded_contribution"], "0.01");
        let value = result(
            "savings-goal",
            &[
                ("current", "100"),
                ("target", "100"),
                ("rate", "0"),
                ("months", "12"),
            ],
        );
        assert_eq!(value["target_reached_without_contributions"], true);
        assert_eq!(value["monthly_contribution_estimate"], "0.00");
    }
    #[test]
    fn financial_math_exact_target_comparison_preserves_large_equalities_and_neighbors() {
        for (current, target, rate, months) in [
            ("0.75", "0.90", "240", 1),
            ("100000000", "115000000", "180", 1),
            ("1000000000", "930000000", "-84", 1),
            ("500000000000", "465000000000", "-84", 1),
            ("100000000", "121000000", "120", 2),
        ] {
            assert!(reaches_target_exact(current, target, rate, months).unwrap());
            let units = decimal_units(target, 2).unwrap() + 1;
            let neighbor = format!("{}.{:02}", units / 100, units % 100);
            assert!(!reaches_target_exact(current, &neighbor, rate, months).unwrap());
        }
        assert!(!reaches_target_exact("0.75", "0.90", "239.999999", 1).unwrap());
        assert!(reaches_target_exact("0", "0", "1000", 1200).unwrap());
        assert!(!reaches_target_exact("0", "0.01", "1000", 1200).unwrap());
        assert!(reaches_target_exact("0.01", "1000000000000", "1000", 1200).unwrap());
        assert!(!reaches_target_exact("1000000000000", "0.01", "-99", 1200).unwrap());
        assert!(reaches_target_exact("1", "1", "0", 1200).unwrap());
        assert!(reaches_target_exact("1", "1", "0", 1201).is_err());
        let equality = result(
            "savings-goal",
            &[
                ("current", "100000000"),
                ("target", "115000000"),
                ("rate", "180"),
                ("months", "1"),
            ],
        );
        assert_eq!(equality["target_reached_without_contributions"], true);
        let short = result(
            "savings-goal",
            &[
                ("current", "100000000"),
                ("target", "115000000.01"),
                ("rate", "180"),
                ("months", "1"),
            ],
        );
        assert_eq!(short["target_reached_without_contributions"], false);
    }
    #[test]
    fn financial_math_binary_cent_rounding_is_explicit_not_decimal_ledger_rounding() {
        // Exactly representable binary half ties use ties-to-even.
        assert_eq!(fixed(0.125, 2).unwrap(), "0.12");
        assert_eq!(fixed(0.375, 2).unwrap(), "0.38");
        // The binary f64 for mathematical decimal 0.005 is slightly above its tie.
        let value = result(
            "simple-interest",
            &[("principal", "1.00"), ("rate", "0.5"), ("years", "1")],
        );
        assert_eq!(value["interest"], "0.01");
        assert!(
            value["rounding"]
                .as_str()
                .unwrap()
                .contains("represented binary value")
        );
    }
    #[test]
    fn financial_math_defaults_and_extreme_terms_remain_bounded() {
        for t in TOOLS {
            assert!(run(t.id, "", &Parameters::new()).unwrap().text.len() < 16 * 1024);
        }
        for id in ["savings-goal", "sip-calculator"] {
            assert!(run(id, "", &params(&[("rate", "0"), ("months", "1200")])).is_ok());
        }
        assert_eq!(
            result("simple-interest", &[("years", "0")])["final_balance"],
            "1000.00"
        );
        assert_eq!(
            result("compound-interest", &[("years", "0")])["final_balance"],
            "1000.00"
        );
    }
}
