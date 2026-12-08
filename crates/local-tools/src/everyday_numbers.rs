//! Exact, bounded everyday arithmetic. No tariff lookup, recommendations or files.
use crate::{Field, FieldKind, MAX_INPUT_BYTES, Output, Parameters, Tool, parameter};
use serde_json::json;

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
    Tool {
        input_label: "Signed whole number",
        input_hint: "1001",
        ..tool(
            "number-to-words",
            "Number to Words",
            "Write a signed whole number in lowercase English short-scale words. Choose American or British placement of ‘and’.",
            &[Field {
                key: "style",
                label: "English style",
                default: "American",
                kind: FieldKind::Choice(&["American", "British"]),
            }],
        )
    },
    tool(
        "electricity-cost-calculator",
        "Electricity Cost Calculator",
        "Calculate energy and cost from a constant load, daily usage and your supplied tariff. Fixed charges and changing tariffs are excluded.",
        &[
            number("watts", "Power (watts)", "1500"),
            number("hours", "Hours per day", "2.5"),
            number("days", "Number of days", "30"),
            number("price", "Price per kWh", "0.20"),
        ],
    ),
    tool(
        "fuel-cost-calculator",
        "Fuel Cost Calculator",
        "Calculate trip fuel and cost using your supplied distance, consumption and price. Choose the consumption unit explicitly.",
        &[
            number("distance", "Distance (kilometres)", "350"),
            number("efficiency", "Consumption or efficiency", "6.8"),
            Field {
                key: "basis",
                label: "Consumption unit",
                default: "Litres per 100 km",
                kind: FieldKind::Choice(&["Litres per 100 km", "Kilometres per litre"]),
            },
            number("price", "Price per litre", "1.75"),
        ],
    ),
    tool(
        "pace-calculator",
        "Running Pace Calculator",
        "Calculate average pace and speed from elapsed time and distance. The selected unit applies to both the distance and result.",
        &[
            Field {
                key: "duration",
                label: "Elapsed time (H:MM:SS)",
                default: "0:25:00",
                kind: FieldKind::Text,
            },
            number("distance", "Distance", "5"),
            Field {
                key: "unit",
                label: "Distance unit",
                default: "Kilometres",
                kind: FieldKind::Choice(&["Kilometres", "Miles"]),
            },
        ],
    ),
];

fn decimal(raw: &str, precision: u32, maximum: i128, label: &str) -> Result<i128, String> {
    let text = raw.trim();
    if text.is_empty() || text.len() > 64 {
        return Err(format!(
            "{label}: enter a decimal number of at most 64 bytes."
        ));
    }
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !fraction.bytes().all(|c| c.is_ascii_digit())
        || fraction.len() > precision as usize
        || (text.contains('.') && (fraction.is_empty() || precision == 0))
    {
        return Err(format!(
            "{label}: use nonnegative digits with at most {precision} decimal places; no signs, separators or exponents."
        ));
    }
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
    let tail = mul(
        fraction_value,
        10_i128.pow(precision - fraction.len() as u32),
    )?;
    let value = mul(whole, 10_i128.pow(precision))?
        .checked_add(tail)
        .ok_or("Decimal overflow.")?;
    if value > maximum {
        return Err(format!(
            "{label}: maximum is {}.",
            fixed(maximum, precision)
        ));
    }
    Ok(value)
}
fn fixed(value: i128, precision: u32) -> String {
    let sign = if value < 0 { "-" } else { "" };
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
fn rounded(n: i128, d: i128) -> Result<i128, String> {
    if n < 0 || d <= 0 {
        return Err("Calculation requires a nonnegative numerator and positive divisor.".into());
    }
    let q = n / d;
    let r = n % d;
    q.checked_add(i128::from(r >= d / 2 + d % 2))
        .ok_or_else(|| "Rounded result exceeds the integer range.".into())
}
fn positive(value: i128, label: &str) -> Result<i128, String> {
    if value == 0 {
        Err(format!("{label} must be greater than zero."))
    } else {
        Ok(value)
    }
}
fn option(
    tool: &Tool,
    params: &Parameters,
    key: &str,
    precision: u32,
    max: i128,
) -> Result<i128, String> {
    let field = tool
        .fields
        .iter()
        .find(|f| f.key == key)
        .ok_or("Unknown numeric field.")?;
    decimal(
        parameter(params, key, field.default),
        precision,
        max,
        field.label,
    )
}
fn group_words(n: u16, british: bool) -> String {
    const ONES: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let remainder = n % 100;
    let mut out = if n >= 100 {
        format!("{} hundred", ONES[(n / 100) as usize])
    } else {
        String::new()
    };
    if remainder > 0 {
        if !out.is_empty() {
            out.push_str(if british { " and " } else { " " });
        }
        if remainder < 20 {
            out.push_str(ONES[remainder as usize]);
        } else {
            out.push_str(TENS[(remainder / 10) as usize]);
            if !remainder.is_multiple_of(10) {
                out.push('-');
                out.push_str(ONES[(remainder % 10) as usize]);
            }
        }
    }
    out
}
fn words(input: &str, british: bool) -> Result<String, String> {
    let text = input.trim();
    let digits = text.strip_prefix('-').unwrap_or(text);
    if input.len() > 64 || digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return Err(
            "Enter a signed 64-bit whole number using digits and an optional leading minus.".into(),
        );
    }
    let value: i64 = text
        .parse()
        .map_err(|_| "Number is outside the signed 64-bit range.".to_owned())?;
    if value == 0 {
        return Ok("zero".into());
    }
    let mut remaining = value.unsigned_abs();
    const SCALES: [&str; 7] = [
        "",
        "thousand",
        "million",
        "billion",
        "trillion",
        "quadrillion",
        "quintillion",
    ];
    let mut groups = Vec::with_capacity(7);
    let mut scale = 0;
    while remaining != 0 {
        let group = (remaining % 1000) as u16;
        if group != 0 {
            let mut word = group_words(group, british);
            if scale != 0 {
                word.push(' ');
                word.push_str(SCALES[scale]);
            }
            groups.push((scale, group, word));
        }
        remaining /= 1000;
        scale += 1;
    }
    groups.reverse();
    let mut out = if value < 0 {
        "minus ".to_owned()
    } else {
        String::new()
    };
    for (i, (scale, group, word)) in groups.iter().enumerate() {
        if i > 0 {
            out.push_str(if british && *scale == 0 && *group < 100 {
                " and "
            } else {
                " "
            });
        }
        out.push_str(word);
    }
    if out.len() > 512 {
        return Err("Word output exceeds 512 bytes.".into());
    }
    Ok(out)
}
fn duration(raw: &str) -> Result<i128, String> {
    let parts: Vec<_> = raw.trim().split(':').collect();
    if parts.len() != 3
        || parts[0].is_empty()
        || parts[0].len() > 4
        || parts[1].len() != 2
        || parts[2].len() != 2
        || parts.iter().any(|p| !p.bytes().all(|c| c.is_ascii_digit()))
    {
        return Err(
            "Use H:MM:SS with whole seconds, two-digit minutes/seconds and hours from 0 to 9999."
                .into(),
        );
    }
    let h = decimal(parts[0], 0, 9999, "Hours")?;
    let m = decimal(parts[1], 0, 59, "Minutes")?;
    let s = decimal(parts[2], 0, 59, "Seconds")?;
    positive(h * 3600 + m * 60 + s, "Elapsed time")
}
fn clock(seconds: i128) -> String {
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|t| t.id == id)
        .ok_or("Unknown everyday calculator.")?;
    if params
        .values()
        .try_fold(input.len(), |n, v| n.checked_add(v.len()))
        .is_none_or(|n| n > MAX_INPUT_BYTES)
    {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|f| f.key == key)
            .ok_or("Unknown calculator option.")?;
        if value.len() > 4096 {
            return Err("Each option must fit within 4 KiB.".into());
        }
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err(format!("Choose a valid {}.", field.label));
        }
    }
    if id == "number-to-words" {
        return words(input, parameter(params, "style", "American") == "British").map(Output::text);
    }
    if !input.trim().is_empty() {
        return Err(
            "Use the labelled fields; this calculator does not need primary text input.".into(),
        );
    }
    let rounding = "Exact decimal arithmetic. Round half away from zero only at output precision; cost uses the unrounded physical quantity. Currency is whatever common unit you supply.";
    let result = match id {
        "electricity-cost-calculator" => {
            let watts = option(tool, params, "watts", 3, 1_000_000_000_000)?;
            let hours = option(tool, params, "hours", 4, 240_000)?;
            let days = positive(option(tool, params, "days", 0, 3660)?, "Number of days")?;
            let price = option(tool, params, "price", 4, 10_000_000_000)?;
            let numerator = mul(mul(watts, hours)?, days)?;
            let denominator = 10_000_000_000_i128;
            let energy = rounded(mul(numerator, 1_000_000)?, denominator)?;
            let cost = rounded(mul(numerator, price)?, mul(denominator, 100)?)?;
            json!({"energy_kwh":fixed(energy,6),"cost":fixed(cost,2),"formula":"kWh = watts × hours per day × days / 1000; cost = exact kWh × supplied price per kWh","rounding":rounding})
        }
        "fuel-cost-calculator" => {
            let distance = option(tool, params, "distance", 3, 1_000_000_000_000)?;
            let efficiency = positive(
                option(tool, params, "efficiency", 3, 1_000_000)?,
                "Consumption or efficiency",
            )?;
            let price = option(tool, params, "price", 4, 10_000_000_000)?;
            let basis = parameter(params, "basis", "Litres per 100 km");
            let (numerator, denominator) = if basis == "Litres per 100 km" {
                (mul(distance, efficiency)?, 100_000_000)
            } else {
                (distance, efficiency)
            };
            let litres = rounded(mul(numerator, 1_000_000)?, denominator)?;
            let cost = rounded(mul(numerator, price)?, mul(denominator, 100)?)?;
            json!({"fuel_litres":fixed(litres,6),"cost":fixed(cost,2),"basis":basis,"formula":if basis=="Litres per 100 km"{"litres = distance in km × consumption / 100; cost = exact litres × supplied price per litre"}else{"litres = distance in km / efficiency in km per litre; cost = exact litres × supplied price per litre"},"rounding":rounding})
        }
        "pace-calculator" => {
            let seconds = duration(parameter(params, "duration", "0:25:00"))?;
            let distance = positive(
                option(tool, params, "distance", 3, 1_000_000_000)?,
                "Distance",
            )?;
            let pace = rounded(mul(seconds, 1000)?, distance)?;
            let speed = rounded(mul(distance, 36_000_000)?, mul(seconds, 1000)?)?;
            let miles = parameter(params, "unit", "Kilometres") == "Miles";
            json!({"duration":clock(seconds),"pace":clock(pace),"pace_unit":if miles{"per mile"}else{"per kilometre"},"speed":fixed(speed,4),"speed_unit":if miles{"mi/h"}else{"km/h"},"formula":"pace = elapsed seconds / distance; speed = distance × 3600 / elapsed seconds","rounding":"Exact decimal arithmetic; pace rounds half up to a whole second and speed to four decimals. Choosing a unit reinterprets the supplied distance; it does not convert it."})
        }
        _ => return Err("Unknown everyday calculator.".into()),
    };
    Output::json(&result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn params(p: &[(&str, &str)]) -> Parameters {
        p.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }
    fn result(id: &str, p: &[(&str, &str)]) -> serde_json::Value {
        serde_json::from_str(&run(id, "", &params(p)).expect("calculation").text).expect("JSON")
    }
    #[test]
    fn shared_fixtures_cover_all_four_operations() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-everyday-numbers.json"
        ))
        .expect("fixtures");
        let mut ids = BTreeSet::new();
        for case in fixtures["cases"].as_array().expect("cases") {
            let id = case["id"].as_str().expect("id");
            ids.insert(id);
            let options = serde_json::from_value(case["parameters"].clone()).expect("options");
            let out = crate::run(id, case["input"].as_str().expect("input"), &options).expect(id);
            assert_eq!(
                out.extension,
                case["expectedExtension"].as_str().expect("extension")
            );
            if let Some(expected) = case.get("expectedEquals") {
                assert_eq!(out.text, expected.as_str().expect("text"));
            }
            if let Some(fields) = case["expectedFields"].as_object() {
                let actual: serde_json::Value = serde_json::from_str(&out.text).expect("JSON");
                for (k, v) in fields {
                    assert_eq!(&actual[k], v, "{id}: {k}");
                }
            }
        }
        assert_eq!(ids, TOOLS.iter().map(|t| t.id).collect());
    }
    #[test]
    fn words_handle_groups_styles_and_signed_endpoints() {
        for (input, american, british) in [
            ("0", "zero", "zero"),
            ("-0", "zero", "zero"),
            ("21", "twenty-one", "twenty-one"),
            ("100", "one hundred", "one hundred"),
            ("101", "one hundred one", "one hundred and one"),
            ("1001", "one thousand one", "one thousand and one"),
            ("1000001", "one million one", "one million and one"),
            (
                "1001000",
                "one million one thousand",
                "one million one thousand",
            ),
            (
                "-1200456",
                "minus one million two hundred thousand four hundred fifty-six",
                "minus one million two hundred thousand four hundred and fifty-six",
            ),
        ] {
            assert_eq!(words(input, false).expect("words"), american);
            assert_eq!(words(input, true).expect("words"), british);
        }
        assert_eq!(
            words("-9223372036854775808", false).expect("minimum"),
            "minus nine quintillion two hundred twenty-three quadrillion three hundred seventy-two trillion thirty-six billion eight hundred fifty-four million seven hundred seventy-five thousand eight hundred eight"
        );
        assert_eq!(
            words("9223372036854775807", false).expect("maximum"),
            "nine quintillion two hundred twenty-three quadrillion three hundred seventy-two trillion thirty-six billion eight hundred fifty-four million seven hundred seventy-five thousand eight hundred seven"
        );
        for input in [
            "",
            "-",
            "+1",
            "1.0",
            "1,000",
            "1e3",
            "１２",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert!(words(input, false).is_err(), "{input}");
        }
        assert!(words(&format!("{}1", " ".repeat(64)), false).is_err());
    }
    #[test]
    fn cost_rounding_uses_exact_unrounded_consumption() {
        let e = result(
            "electricity-cost-calculator",
            &[
                ("watts", "0.001"),
                ("hours", "0.0050"),
                ("days", "1"),
                ("price", "1000000"),
            ],
        );
        assert_eq!(e["energy_kwh"], "0.000000");
        assert_eq!(e["cost"], "0.01");
        let f = result(
            "fuel-cost-calculator",
            &[
                ("distance", "0.001"),
                ("efficiency", "1000"),
                ("basis", "Kilometres per litre"),
                ("price", "5000"),
            ],
        );
        assert_eq!(f["fuel_litres"], "0.000001");
        assert_eq!(f["cost"], "0.01");
        let f = result(
            "fuel-cost-calculator",
            &[
                ("distance", "0.001"),
                ("efficiency", "0.001"),
                ("price", "1000000"),
            ],
        );
        assert_eq!(f["fuel_litres"], "0.000000");
        assert_eq!(f["cost"], "0.01");
        // 1/3 litre is displayed rounded, but at 15000 per litre the exact cost is 5000.
        let f = result(
            "fuel-cost-calculator",
            &[
                ("distance", "1"),
                ("efficiency", "3"),
                ("basis", "Kilometres per litre"),
                ("price", "15000"),
            ],
        );
        assert_eq!(f["fuel_litres"], "0.333333");
        assert_eq!(f["cost"], "5000.00");
        assert_eq!(rounded(5, 2).expect("tie"), 3);
        assert_eq!(rounded(4, 3).expect("fraction"), 1);
        assert!(mul(i128::MAX, 2).is_err());
        assert!(rounded(1, 0).is_err());
    }
    #[test]
    fn pace_rounds_with_carry_and_units_are_explicit() {
        let p = result(
            "pace-calculator",
            &[("duration", "0:01:59"), ("distance", "2")],
        );
        assert_eq!(p["pace"], "0:01:00");
        let p = result(
            "pace-calculator",
            &[("duration", "1:59:59"), ("distance", "2")],
        );
        assert_eq!(p["pace"], "1:00:00");
        let p = result(
            "pace-calculator",
            &[
                ("duration", "0:10:00"),
                ("distance", "1"),
                ("unit", "Miles"),
            ],
        );
        assert_eq!(p["pace"], "0:10:00");
        assert_eq!(p["speed"], "6.0000");
        assert_eq!(p["speed_unit"], "mi/h");
        let p = result(
            "pace-calculator",
            &[("duration", "9999:59:59"), ("distance", "0.001")],
        );
        assert_eq!(p["pace"], "9999999:43:20");
        for time in [
            "0:00:00",
            "1:60:00",
            "1:00:60",
            "10000:00:00",
            "1:1:00",
            "1:00:00.5",
            "-1:00:00",
            "",
        ] {
            assert!(duration(time).is_err(), "{time}");
        }
    }
    #[test]
    fn caps_zero_cases_and_invalid_options_are_checked() {
        assert_eq!(
            result("electricity-cost-calculator", &[("watts", "0")])["cost"],
            "0.00"
        );
        assert_eq!(
            result("fuel-cost-calculator", &[("distance", "0")])["fuel_litres"],
            "0.000000"
        );
        for (id, key, value) in [
            ("electricity-cost-calculator", "hours", "24.0001"),
            ("electricity-cost-calculator", "days", "0"),
            ("fuel-cost-calculator", "efficiency", "0"),
            ("pace-calculator", "distance", "0"),
            ("fuel-cost-calculator", "price", "1.23456"),
            ("electricity-cost-calculator", "watts", "-1"),
            ("electricity-cost-calculator", "hours", "1e2"),
            ("fuel-cost-calculator", "basis", "mpg"),
        ] {
            assert!(
                run(id, "", &params(&[(key, value)])).is_err(),
                "{id} {key} {value}"
            );
        }
        assert!(run("fuel-cost-calculator", "", &params(&[("extra", "1")])).is_err());
        assert!(run("pace-calculator", "ignored", &Parameters::new()).is_err());
        assert_eq!(
            result(
                "electricity-cost-calculator",
                &[
                    ("watts", "1000000000"),
                    ("hours", "24"),
                    ("days", "3660"),
                    ("price", "1000000")
                ]
            )["cost"],
            "87840000000000000.00"
        );
        assert_eq!(
            result(
                "fuel-cost-calculator",
                &[
                    ("distance", "1000000000"),
                    ("efficiency", "0.001"),
                    ("basis", "Kilometres per litre"),
                    ("price", "1000000")
                ]
            )["cost"],
            "1000000000000000000.00"
        );
    }
}
