//! Bounded, finite floating-point statistics. No implicit missing-value coercion.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::json;

const MAX_VALUES: usize = 10_000;
const MISSING: Field = Field {
    key: "missing",
    label: "Blank fields",
    default: "Reject blanks",
    kind: FieldKind::Choice(&["Reject blanks", "Skip blank fields"]),
};
const METHOD: Field = Field {
    key: "method",
    label: "Quantile method",
    default: "Linear (type 7)",
    kind: FieldKind::Choice(&["Linear (type 7)", "Nearest rank"]),
};
const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Calculators",
        description,
        input_label: "Numeric observations",
        input_hint: "Numbers separated by spaces, commas, semicolons or newlines; at most 10,000. Calculations use approximate 64-bit floating point.",
        fields,
    }
}

pub static TOOLS: &[Tool] = &[
    tool(
        "percentile-calculator",
        "Percentile Calculator",
        "Find a percentile using linear type-7 interpolation at (n−1)p, or nearest rank ceil(np). At 0%/100%, return the minimum/maximum. Invalid values are never skipped.",
        &[
            Field {
                key: "percentile",
                label: "Percentile (0–100)",
                default: "50",
                kind: FieldKind::Number,
            },
            METHOD,
            MISSING,
        ],
    ),
    tool(
        "standard-deviation",
        "Standard Deviation Calculator",
        "Calculate population deviation (divide by n) or sample deviation (divide by n−1) with centered, scaled arithmetic. Sample deviation requires two observations.",
        &[
            Field {
                key: "basis",
                label: "Deviation basis",
                default: "Population",
                kind: FieldKind::Choice(&["Population", "Sample"]),
            },
            MISSING,
        ],
    ),
    tool(
        "statistics-calculator",
        "Statistics Calculator",
        "Summarize count, sum, mean, median, quartiles, range, modes, variance and deviation. Median averages the middle pair; the selected quantile method applies to quartiles. Singleton sample statistics are null. Overflow and variance underflow produce explicit errors.",
        &[METHOD, MISSING],
    ),
];

fn number(text: &str) -> Result<f64, String> {
    let value: f64 = text
        .parse()
        .map_err(|_| "Each nonblank token must be a decimal number; labels and missing-value markers are not accepted.".to_owned())?;
    if !value.is_finite() {
        return Err("Every observation must be finite and within the 64-bit numeric range.".into());
    }
    // A tiny nonzero decimal must not silently become a zero observation.
    if value == 0.0
        && text
            .split(['e', 'E'])
            .next()
            .is_some_and(|mantissa| mantissa.bytes().any(|c| matches!(c, b'1'..=b'9')))
    {
        return Err("An observation is too small to represent as a nonzero 64-bit number.".into());
    }
    Ok(if value == 0.0 { 0.0 } else { value })
}

fn observations(input: &str, params: &Parameters) -> Result<(Vec<f64>, usize), String> {
    if input.len() > crate::MAX_INPUT_BYTES {
        return Err("Input exceeds the 1 MiB limit.".into());
    }
    let skip = match parameter(params, "missing", "Reject blanks") {
        "Reject blanks" => false,
        "Skip blank fields" => true,
        _ => return Err("Choose a valid blank-field policy.".into()),
    };
    // One final line ending terminates the last record; additional empty lines
    // are missing fields. CRLF is one separator, not an empty intervening field.
    let normalized = input.replace("\r\n", "\n");
    let input = normalized
        .strip_suffix('\n')
        .or_else(|| normalized.strip_suffix('\r'))
        .unwrap_or(&normalized);
    let mut values = Vec::new();
    let mut skipped = 0;
    for field in input.split([',', ';', '\n', '\r']) {
        if field.trim().is_empty() {
            if !skip {
                return Err(
                    "A blank field was found. Enter its value or choose Skip blank fields.".into(),
                );
            }
            skipped += 1;
            continue;
        }
        for token in field.split_whitespace() {
            if values.len() == MAX_VALUES {
                return Err("Use at most 10,000 observations.".into());
            }
            values.push(number(token)?);
        }
    }
    if values.is_empty() {
        return Err("Enter at least one numeric observation.".into());
    }
    values.sort_by(f64::total_cmp);
    Ok((values, skipped))
}

// Neumaier summation retains low-order contributions through cancellation.
fn sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut total: f64 = 0.0;
    let mut correction = 0.0;
    for value in values {
        let next = total + value;
        correction += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    total + correction
}

fn scaled_total(values: &[f64]) -> (f64, f64) {
    let scale = values.iter().map(|v| v.abs()).fold(0.0, f64::max);
    if scale == 0.0 {
        (0.0, 0.0)
    } else if scale <= f64::MAX / values.len() as f64 {
        let total = sum(values.iter().copied());
        (total, total / values.len() as f64)
    } else {
        let normalized = sum(values.iter().map(|v| *v / scale));
        (
            normalized * scale,
            (normalized / values.len() as f64) * scale,
        )
    }
}

fn finite(value: f64, label: &str) -> Result<f64, String> {
    if value.is_finite() {
        Ok(if value == 0.0 { 0.0 } else { value })
    } else {
        Err(format!(
            "{label} exceeds the finite 64-bit numeric range. Use smaller magnitudes or the standalone percentile/deviation tool."
        ))
    }
}

#[derive(Clone, Copy)]
enum Method {
    Linear,
    Nearest,
}
impl Method {
    fn parse(params: &Parameters) -> Result<Self, String> {
        match parameter(params, "method", "Linear (type 7)") {
            "Linear (type 7)" => Ok(Self::Linear),
            "Nearest rank" => Ok(Self::Nearest),
            _ => Err("Choose a valid quantile method.".into()),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear (type 7)",
            Self::Nearest => "Nearest rank",
        }
    }
}

fn interpolate(a: f64, b: f64, weight: f64) -> f64 {
    if weight == 0.0 {
        return a;
    }
    if weight == 1.0 {
        return b;
    }
    if a.is_sign_negative() == b.is_sign_negative() {
        a + (b - a) * weight
    } else {
        a * (1.0 - weight) + b * weight
    }
}

// Compute ceil(n * decimal_percent / 100) without rounding the rank boundary
// through binary64. The coefficient has at most 4096 digits and n <= 10,000;
// multiplying by n adds at most five digits. No epsilon snapping is used.
fn nearest_rank(count: usize, text: &str) -> Result<usize, String> {
    if count == 0 || count > MAX_VALUES || text.len() > 4096 {
        return Err(
            "Nearest rank requires 1–10,000 observations and a percentile of at most 4096 bytes."
                .into(),
        );
    }
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let negative = mantissa.starts_with('-');
    let mantissa = mantissa.strip_prefix(['+', '-']).unwrap_or(mantissa);
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.len() + fraction.len() == 0
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|d| d.is_ascii_digit())
        || exponent
            .strip_prefix(['+', '-'])
            .unwrap_or(exponent)
            .is_empty()
        || !exponent
            .strip_prefix(['+', '-'])
            .unwrap_or(exponent)
            .bytes()
            .all(|d| d.is_ascii_digit())
    {
        return Err("Enter a decimal percentile, optionally using scientific notation.".into());
    }
    let digits = whole
        .bytes()
        .chain(fraction.bytes())
        .map(|d| d - b'0')
        .collect::<Vec<_>>();
    if digits.iter().all(|d| *d == 0) {
        return Ok(1);
    }
    if negative {
        return Err("Percentile must be between 0 and 100.".into());
    }
    let exponent: i64 = exponent
        .parse()
        .map_err(|_| "Percentile exponent is outside the supported range.")?;
    let power = exponent
        .checked_sub(fraction.len() as i64 + 2)
        .ok_or("Percentile exponent is outside the supported range.")?;
    let mut carry = 0_u32;
    let mut product = Vec::with_capacity(digits.len() + 5);
    for digit in digits.into_iter().rev() {
        let value = u32::from(digit)
            .checked_mul(count as u32)
            .and_then(|v| v.checked_add(carry))
            .ok_or("Percentile arithmetic overflow.")?;
        product.push((value % 10) as u8);
        carry = value / 10;
    }
    while carry != 0 {
        product.push((carry % 10) as u8);
        carry /= 10;
    }
    while product.last() == Some(&0) {
        product.pop();
    }
    product.reverse();
    let point = (product.len() as i64)
        .checked_add(power)
        .ok_or("Percentile exponent is outside the supported range.")?;
    if point <= 0 {
        return Ok(1);
    }
    if point > 5 {
        return Err("Percentile must be between 0 and 100.".into());
    }
    let mut rank = 0_usize;
    for index in 0..point as usize {
        rank = rank
            .checked_mul(10)
            .and_then(|v| v.checked_add(usize::from(product.get(index).copied().unwrap_or(0))))
            .ok_or("Percentile arithmetic overflow.")?;
    }
    if product.iter().skip(point as usize).any(|d| *d != 0) {
        rank = rank
            .checked_add(1)
            .ok_or("Percentile arithmetic overflow.")?;
    }
    if rank > count {
        return Err("Percentile must be between 0 and 100.".into());
    }
    Ok(rank.max(1))
}

fn quantile(sorted: &[f64], percentile: f64, method: Method) -> Result<f64, String> {
    let fraction = percentile / 100.0;
    let value = match method {
        Method::Nearest => sorted[nearest_rank(sorted.len(), &percentile.to_string())? - 1],
        Method::Linear => {
            let position = (sorted.len() - 1) as f64 * fraction;
            let low = position.floor() as usize;
            let high = (low + 1).min(sorted.len() - 1);
            interpolate(sorted[low], sorted[high], position - low as f64)
        }
    };
    finite(value, "Quantile")
}

struct Moments {
    mean: f64,
    scale: f64,
    squared: f64,
    count: usize,
}
impl Moments {
    fn of(sorted: &[f64]) -> Result<Self, String> {
        let anchor = sorted[sorted.len() / 2];
        let max_delta = sorted
            .iter()
            .map(|v| (*v - anchor).abs())
            .fold(0.0, f64::max);
        let direct = max_delta.is_finite();
        let scale = if direct {
            max_delta
        } else {
            sorted.iter().map(|v| v.abs()).fold(0.0, f64::max)
        };
        if scale == 0.0 {
            return Ok(Self {
                mean: anchor,
                scale,
                squared: 0.0,
                count: sorted.len(),
            });
        }
        // Subtract before scaling for close observations with a large common
        // offset; switch to normalized subtraction only when that overflows.
        let normalized = |value: f64| {
            if direct {
                (value - anchor) / scale
            } else {
                value / scale - anchor / scale
            }
        };
        let shift = sum(sorted.iter().map(|value| normalized(*value))) / sorted.len() as f64;
        let mean = if sorted[0].is_sign_negative() != sorted[sorted.len() - 1].is_sign_negative() {
            // A common anchor can erase small residuals across cancellation
            // (e.g. -1e16, 1, 1e16). Sum original values for the reported mean.
            scaled_total(sorted).1
        } else if direct {
            anchor + shift * scale
        } else {
            (anchor / scale + shift) * scale
        };
        let squared = sum(sorted.iter().map(|value| {
            let delta = normalized(*value) - shift;
            delta * delta
        }));
        Ok(Self {
            mean: finite(mean, "Mean")?,
            scale,
            squared,
            count: sorted.len(),
        })
    }
    fn deviation(&self, sample: bool) -> Result<f64, String> {
        if sample && self.count < 2 {
            return Err("Sample deviation requires at least two observations.".into());
        }
        let divisor = self.count - usize::from(sample);
        let value = (self.squared / divisor as f64).sqrt() * self.scale;
        if value == 0.0 && self.squared > 0.0 {
            return Err(
                "Standard deviation is too small to represent as a nonzero 64-bit number.".into(),
            );
        }
        finite(value, "Standard deviation")
    }
}

fn variance(deviation: f64) -> Result<f64, String> {
    let result = finite(deviation * deviation, "Variance")?;
    if deviation != 0.0 && result == 0.0 {
        return Err("Variance is too small to represent as a nonzero 64-bit number; use Standard Deviation instead.".into());
    }
    Ok(result)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if !TOOLS.iter().any(|tool| tool.id == id) {
        return Err("This statistical tool is unavailable.".into());
    }
    let (values, skipped) = observations(input, params)?;
    if id == "percentile-calculator" {
        let decimal = parameter(params, "percentile", "50").trim();
        let percentile = number(decimal)?;
        if !(0.0..=100.0).contains(&percentile) {
            return Err("Percentile must be between 0 and 100.".into());
        }
        let method = Method::parse(params)?;
        let rank = nearest_rank(values.len(), decimal)?;
        let value = match method {
            Method::Nearest => values[rank - 1],
            Method::Linear => quantile(&values, percentile, method)?,
        };
        return Output::json(
            &json!({"count":values.len(), "skipped_blank_fields":skipped, "percentile":percentile, "percentile_decimal":decimal, "method":method.label(), "value":value}),
        );
    }
    let moments = Moments::of(&values)?;
    if id == "standard-deviation" {
        let basis = parameter(params, "basis", "Population");
        let sample = match basis {
            "Population" => false,
            "Sample" => true,
            _ => return Err("Choose Population or Sample.".into()),
        };
        return Output::json(
            &json!({"count":values.len(), "skipped_blank_fields":skipped, "basis":basis, "mean":moments.mean, "standard_deviation":moments.deviation(sample)?}),
        );
    }
    let method = Method::parse(params)?;
    let total = scaled_total(&values).0;
    let population = moments.deviation(false)?;
    let sample = (values.len() > 1)
        .then(|| moments.deviation(true))
        .transpose()?;
    let mut modes = Vec::new();
    let mut frequency = 1;
    let mut start = 0;
    while start < values.len() {
        let mut end = start + 1;
        while end < values.len() && values[end] == values[start] {
            end += 1;
        }
        let count = end - start;
        if count > frequency {
            frequency = count;
            modes.clear();
        }
        if count == frequency && count > 1 {
            modes.push(values[start]);
        }
        start = end;
    }
    Output::json(&json!({
        "count":values.len(), "skipped_blank_fields":skipped,
        "sum":finite(total,"Sum")?, "mean":moments.mean,
        "minimum":values[0], "maximum":values[values.len()-1],
        "range":finite(values[values.len()-1]-values[0],"Range")?,
        "median":quantile(&values,50.0,Method::Linear)?,
        "first_quartile":quantile(&values,25.0,method)?, "third_quartile":quantile(&values,75.0,method)?,
        "quantile_method":method.label(), "modes":modes, "mode_frequency":frequency,
        "population_variance":variance(population)?, "population_standard_deviation":population,
        "sample_variance":sample.map(variance).transpose()?, "sample_standard_deviation":sample
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeSet;

    fn parameters(options: &[(&str, &str)]) -> Parameters {
        options
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }
    fn result(id: &str, input: &str, options: &[(&str, &str)]) -> Value {
        let output = run(id, input, &parameters(options)).expect("statistical operation");
        assert_eq!(output.extension, "json");
        serde_json::from_str(&output.text).expect("valid JSON output")
    }
    fn near(actual: f64, expected: f64) {
        if expected == 0.0 {
            assert_eq!(actual, 0.0);
        } else {
            assert!(
                (actual - expected).abs() <= expected.abs() * 1e-12,
                "{actual} != {expected}"
            );
        }
    }
    fn compare(actual: &Value, expected: &Value) {
        match (actual, expected) {
            (Value::Number(a), Value::Number(b)) => near(
                a.as_f64().expect("numeric result"),
                b.as_f64().expect("numeric expectation"),
            ),
            (Value::Object(a), Value::Object(b)) => {
                assert_eq!(a.len(), b.len());
                for (key, value) in b {
                    compare(a.get(key).expect("expected output key"), value);
                }
            }
            (Value::Array(a), Value::Array(b)) => {
                assert_eq!(a.len(), b.len());
                for (a, b) in a.iter().zip(b) {
                    compare(a, b);
                }
            }
            _ => assert_eq!(actual, expected),
        }
    }

    #[test]
    fn shared_statistical_examples_cover_all_three_tools() {
        let document: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-statistics.json"
        ))
        .expect("fixture catalogue");
        let mut ids = BTreeSet::new();
        for case in document["cases"].as_array().expect("cases") {
            let id = case["id"].as_str().expect("tool id");
            ids.insert(id);
            let input = case["input"].as_str().expect("input");
            let options: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("options");
            let output = crate::run(id, input, &options).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(
                output.extension,
                case["extension"].as_str().expect("extension")
            );
            let actual: Value = serde_json::from_str(&output.text).expect("JSON");
            compare(&actual, &case["expected"]);
        }
        assert_eq!(
            ids,
            TOOLS.iter().map(|tool| tool.id).collect::<BTreeSet<_>>()
        );
    }

    #[test]
    fn quantile_methods_boundaries_and_singletons_are_explicit() {
        for method in ["Linear (type 7)", "Nearest rank"] {
            for (p, expected) in [("0", -10.0), ("100", 30.0)] {
                near(
                    result(
                        "percentile-calculator",
                        "30,-10,20,0",
                        &[("percentile", p), ("method", method)],
                    )["value"]
                        .as_f64()
                        .expect("value"),
                    expected,
                );
            }
            near(
                result(
                    "percentile-calculator",
                    "7",
                    &[("percentile", "25"), ("method", method)],
                )["value"]
                    .as_f64()
                    .expect("value"),
                7.0,
            );
        }
        for p in ["-1", "101", "NaN"] {
            assert!(
                run(
                    "percentile-calculator",
                    "1,2",
                    &parameters(&[("percentile", p)])
                )
                .is_err()
            );
        }
        assert!(
            run(
                "percentile-calculator",
                "1,2",
                &parameters(&[("method", "Unknown")])
            )
            .is_err()
        );
    }

    #[test]
    fn public_nearest_rank_uses_exact_decimal_boundaries_without_epsilon_snapping() {
        for (count, percentile, expected) in [
            (100, "7", 7.0),
            (100, "14", 14.0),
            (100, "28", 28.0),
            (100, "56", 56.0),
            (100, "7.000000000000001", 8.0),
            (100, "7.00000000000000001", 8.0),
            (100, "6.999999999999999", 7.0),
            (100, "+0.7e1", 7.0),
            (10_000, ".07", 7.0),
            (10_000, "7e-2", 7.0),
            (10_000, "0.07000000000000001", 8.0),
            (100, "100", 100.0),
            (100, "0", 1.0),
        ] {
            let input = (1..=count)
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let output = crate::run(
                "percentile-calculator",
                &input,
                &parameters(&[("percentile", percentile), ("method", "Nearest rank")]),
            )
            .expect("valid exact percentile");
            let value: Value = serde_json::from_str(&output.text).expect("JSON output");
            assert_eq!(
                value["value"].as_f64(),
                Some(expected),
                "n={count}, p={percentile}"
            );
            assert_eq!(value["percentile_decimal"], percentile);
        }
        // This is above 100 even though parsing as f64 rounds it to 100.
        assert!(
            crate::run(
                "percentile-calculator",
                "1,2,3",
                &parameters(&[
                    ("percentile", "100.000000000000001"),
                    ("method", "Nearest rank")
                ]),
            )
            .is_err()
        );
    }

    #[test]
    fn missing_policy_skips_only_blank_fields_and_accepts_line_terminators() {
        assert!(run("standard-deviation", "1,,3", &Parameters::new()).is_err());
        let report = result(
            "standard-deviation",
            "1,,3",
            &[("missing", "Skip blank fields")],
        );
        assert_eq!(report["count"], 2);
        assert_eq!(report["skipped_blank_fields"], 1);
        assert_eq!(
            result("standard-deviation", "1\r\n2\r\n3\r\n", &[])["count"],
            3
        );
        assert!(run("standard-deviation", "1\n\n", &Parameters::new()).is_err());
        for bad in [
            "1,NA,3",
            "1,null,3",
            "1,NaN,3",
            "1,inf,3",
            "1,1e999,3",
            "1,1e-999,3",
            "",
            ",,",
        ] {
            assert!(
                run(
                    "standard-deviation",
                    bad,
                    &parameters(&[("missing", "Skip blank fields")])
                )
                .is_err(),
                "accepted {bad}"
            );
        }
        assert!(
            run(
                "standard-deviation",
                &"1,".repeat(MAX_VALUES),
                &parameters(&[("missing", "Skip blank fields")])
            )
            .is_ok()
        );
        assert!(
            run(
                "standard-deviation",
                &"1,".repeat(MAX_VALUES + 1),
                &parameters(&[("missing", "Skip blank fields")])
            )
            .is_err()
        );
    }

    #[test]
    fn singleton_and_repeated_value_sample_semantics_are_not_invented() {
        assert!(
            run(
                "standard-deviation",
                "9",
                &parameters(&[("basis", "Sample")])
            )
            .is_err()
        );
        let single = result("statistics-calculator", "9", &[]);
        assert!(single["sample_variance"].is_null());
        assert!(single["sample_standard_deviation"].is_null());
        assert_eq!(single["population_variance"], 0.0);
        assert_eq!(single["modes"], json!([]));
        assert_eq!(
            result("statistics-calculator", "2,2,3,3", &[])["modes"],
            json!([2.0, 3.0])
        );
        assert_eq!(
            result("standard-deviation", "4,4,4", &[("basis", "Sample")])["standard_deviation"],
            0.0
        );
        // Match the usual median convention even if quartiles use nearest rank.
        assert_eq!(
            result(
                "statistics-calculator",
                "1,2,3,4",
                &[("method", "Nearest rank")]
            )["median"],
            2.5
        );
    }

    #[test]
    fn centered_arithmetic_retains_small_spreads_and_cancellation_residuals() {
        let report = result(
            "standard-deviation",
            "10000000000000000,10000000000000002,10000000000000004",
            &[("basis", "Sample")],
        );
        assert_eq!(report["mean"].as_f64(), Some(10_000_000_000_000_002.0));
        near(
            report["standard_deviation"].as_f64().expect("deviation"),
            2.0,
        );
        let report = result(
            "statistics-calculator",
            "-10000000000000000,1,10000000000000000",
            &[],
        );
        near(report["sum"].as_f64().expect("sum"), 1.0);
        near(report["mean"].as_f64().expect("mean"), 1.0 / 3.0);
    }

    #[test]
    fn extreme_magnitudes_do_not_overflow_intermediate_squares_or_interpolation() {
        let report = result("standard-deviation", "-1e308,1e308", &[]);
        near(
            report["standard_deviation"].as_f64().expect("deviation"),
            1e308,
        );
        near(report["mean"].as_f64().expect("mean"), 0.0);
        assert_eq!(
            result("standard-deviation", "1e308,1e308", &[])["standard_deviation"],
            0.0
        );
        assert_eq!(
            result("percentile-calculator", "-1.7e308,1.7e308", &[])["value"],
            0.0
        );
        near(
            result("standard-deviation", "-1e-300,1e-300", &[])["standard_deviation"]
                .as_f64()
                .expect("tiny deviation"),
            1e-300,
        );
        assert!(
            run(
                "standard-deviation",
                "-1.7e308,1.7e308",
                &parameters(&[("basis", "Sample")])
            )
            .is_err()
        );
        for input in ["1e308,1e308", "-1e308,1e308", "-1e-300,1e-300"] {
            assert!(
                run("statistics-calculator", input, &Parameters::new()).is_err(),
                "summary must report unrepresentable sum/range/variance: {input}"
            );
        }
    }
}
