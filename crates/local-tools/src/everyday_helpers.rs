//! Four local calendar, currency-wording, time and supplied-rate tax tools. Local supplied-input arithmetic only.
//! No clock, locale, exchange-rate, tax-rate, filesystem or network lookup.
use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};
use serde_json::json;

const MONEY_MAX: u64 = 99_999_999_999_999; // 999,999,999,999.99 in cents.
const RATE_SCALE: u128 = 1_000_000; // Percent supplied with four fractional digits.
const AGE_RULE: &str = "Completed birthdays use the selected Feb 29 rule. From the last birthday, take up to 11 whole months (clamp to the destination month's last day), then remaining calendar days. Date intervals exclude the as-of date; no time of day or timezone is used.";
const TAX_RULE: &str = "Exact integer arithmetic. Round tax half up to cents once. Exclusive: tax = net × rate / 100; gross = net + tax. Inclusive: tax = gross × rate / (100 + rate); net = gross - tax. No legal rates, exemptions, multi-rate invoices or jurisdiction-specific rounding are inferred.";

const fn field(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    kind: FieldKind,
) -> Field {
    Field {
        key,
        label,
        default,
        kind,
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
        "age-calculator",
        "Age Calculator",
        "Calculate calendar age on an explicit date, with a selectable Feb 29 birthday rule. Dates use the Gregorian calendar.",
        &[
            field(
                "birth",
                "Birth date (YYYY-MM-DD)",
                "2000-01-01",
                FieldKind::Text,
            ),
            field(
                "as_of",
                "As-of date (YYYY-MM-DD)",
                "2026-01-01",
                FieldKind::Text,
            ),
            field(
                "leap_day",
                "Feb 29 in non-leap years",
                "February 28",
                FieldKind::Choice(&["February 28", "March 1"]),
            ),
        ],
    ),
    tool(
        "amount-in-words",
        "Amount in Words",
        "Write a nonnegative cheque amount in English, including currency units and exact hundredths. Choose international or Indian grouping; no currency conversion.",
        &[
            field(
                "amount",
                "Amount (up to 2 decimal places)",
                "1234.56",
                FieldKind::Number,
            ),
            field(
                "numbering",
                "Number grouping",
                "International",
                FieldKind::Choice(&["International", "Indian"]),
            ),
            field(
                "currency",
                "Currency labels",
                "INR",
                FieldKind::Choice(&["INR", "USD", "GBP", "EUR"]),
            ),
        ],
    ),
    tool(
        "time-calculator",
        "Time Calculator",
        "Compare or shift 24-hour clock times, or add/subtract signed durations. Whole seconds only; no timezone, daylight-saving or leap-second adjustment.",
        &[
            field(
                "operation",
                "Operation",
                "Clock difference",
                FieldKind::Choice(&[
                    "Clock difference",
                    "Shift clock",
                    "Add durations",
                    "Subtract durations",
                ]),
            ),
            field(
                "first",
                "First time or duration (H:MM:SS)",
                "08:00:00",
                FieldKind::Text,
            ),
            field(
                "second",
                "Second time or duration (H:MM:SS)",
                "09:30:00",
                FieldKind::Text,
            ),
            field(
                "clock_day",
                "Clock difference rule",
                "Same day",
                FieldKind::Choice(&["Same day", "Next occurrence"]),
            ),
        ],
    ),
    tool(
        "vat-calculator",
        "VAT / GST / Sales Tax",
        "Add a supplied tax rate to a net amount or extract tax from a gross amount. Uses exact decimals and conserves net + tax = gross.",
        &[
            field(
                "amount",
                "Amount (up to 2 decimal places)",
                "100.00",
                FieldKind::Number,
            ),
            field("rate", "Tax rate (%)", "20", FieldKind::Number),
            field(
                "basis",
                "Amount includes tax?",
                "Exclusive (net)",
                FieldKind::Choice(&["Exclusive (net)", "Inclusive (gross)"]),
            ),
        ],
    ),
];

fn decimal(raw: &str, precision: u32, maximum: u64) -> Result<u64, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 32 {
        return Err("Enter a decimal number of at most 32 bytes.".into());
    }
    let (whole, fraction) = raw.split_once('.').unwrap_or((raw, ""));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > precision as usize
        || (raw.contains('.') && fraction.is_empty())
    {
        return Err(format!(
            "Use nonnegative digits with at most {precision} decimal places, without signs, separators or exponents."
        ));
    }
    let whole: u64 = whole
        .parse()
        .map_err(|_| "Number exceeds the supported range.")?;
    let fraction: u64 = if fraction.is_empty() {
        0
    } else {
        fraction
            .parse::<u64>()
            .map_err(|_| "Invalid decimal fraction.")?
            * 10_u64.pow(precision - fraction.len() as u32)
    };
    whole
        .checked_mul(10_u64.pow(precision))
        .and_then(|n| n.checked_add(fraction))
        .filter(|n| *n <= maximum)
        .ok_or_else(|| "Number exceeds the supported range.".into())
}
fn fixed(value: u128, precision: u32) -> String {
    let scale = 10_u128.pow(precision);
    format!(
        "{}.{:0width$}",
        value / scale,
        value % scale,
        width = precision as usize
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Date {
    year: i32,
    month: i32,
    day: i32,
}
fn leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
fn month_days(year: i32, month: i32) -> i32 {
    match month {
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
impl Date {
    fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        if raw.len() != 10
            || !raw.bytes().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            })
        {
            return Err("Use a Gregorian date in YYYY-MM-DD format, years 0001–9999.".into());
        }
        let year = raw[..4].parse::<i32>().map_err(|_| "Invalid year.")?;
        let month = raw[5..7].parse::<i32>().map_err(|_| "Invalid month.")?;
        let day = raw[8..].parse::<i32>().map_err(|_| "Invalid day.")?;
        if !(1..=9999).contains(&year)
            || !(1..=12).contains(&month)
            || !(1..=month_days(year, month)).contains(&day)
        {
            return Err("That Gregorian date does not exist.".into());
        }
        Ok(Self { year, month, day })
    }
    fn label(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    fn ordinal(self) -> i32 {
        let y = self.year - 1;
        365 * y + y / 4 - y / 100
            + y / 400
            + (1..self.month)
                .map(|m| month_days(self.year, m))
                .sum::<i32>()
            + self.day
            - 1
    }
    fn birthday(self, year: i32, march: bool) -> Self {
        if self.month == 2 && self.day == 29 && !leap(year) {
            if march {
                Self {
                    year,
                    month: 3,
                    day: 1,
                }
            } else {
                Self {
                    year,
                    month: 2,
                    day: 28,
                }
            }
        } else {
            Self { year, ..self }
        }
    }
    fn add_months(self, count: i32) -> Self {
        let index = self.year * 12 + self.month - 1 + count;
        let year = index / 12;
        let month = index % 12 + 1;
        Self {
            year,
            month,
            day: self.day.min(month_days(year, month)),
        }
    }
}
fn age(p: &Parameters) -> Result<serde_json::Value, String> {
    let birth = Date::parse(parameter(p, "birth", "2000-01-01"))?;
    let as_of = Date::parse(parameter(p, "as_of", "2026-01-01"))?;
    if as_of < birth {
        return Err("The as-of date cannot precede the birth date.".into());
    }
    let policy = parameter(p, "leap_day", "February 28");
    let march = policy == "March 1";
    let mut years = as_of.year - birth.year;
    if birth.birthday(as_of.year, march) > as_of {
        years -= 1;
    }
    let anniversary = birth.birthday(birth.year + years, march);
    let months = (0..=11)
        .rev()
        .find(|m| anniversary.add_months(*m) <= as_of)
        .unwrap_or(0);
    let days = as_of.ordinal() - anniversary.add_months(months).ordinal();
    let total = as_of.ordinal() - birth.ordinal();
    Ok(
        json!({"birth_date":birth.label(),"as_of_date":as_of.label(),"leap_day_rule":policy,"years":years,"months":months,"days":days,"total_days":total,"completed_weeks":total/7,"remaining_days_after_weeks":total%7,"calendar_rule":AGE_RULE}),
    )
}

fn below_thousand(n: u64) -> String {
    const SMALL: [&str; 20] = [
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
    let tail = n % 100;
    let remainder = if tail < 20 {
        SMALL[tail as usize].to_owned()
    } else if tail % 10 == 0 {
        TENS[(tail / 10) as usize].to_owned()
    } else {
        format!(
            "{}-{}",
            TENS[(tail / 10) as usize],
            SMALL[(tail % 10) as usize]
        )
    };
    if n < 100 {
        remainder
    } else if tail == 0 {
        format!("{} hundred", SMALL[(n / 100) as usize])
    } else {
        format!("{} hundred {remainder}", SMALL[(n / 100) as usize])
    }
}
fn words(mut n: u64, indian: bool) -> String {
    if n < 1000 {
        return below_thousand(n);
    }
    let groups: &[(u64, &str)] = if indian {
        &[(10_000_000, "crore"), (100_000, "lakh"), (1000, "thousand")]
    } else {
        &[
            (1_000_000_000, "billion"),
            (1_000_000, "million"),
            (1000, "thousand"),
        ]
    };
    let mut result = Vec::new();
    for &(scale, label) in groups {
        if n >= scale {
            result.push(format!("{} {label}", words(n / scale, indian)));
            n %= scale;
        }
    }
    if n != 0 {
        result.push(below_thousand(n));
    }
    result.join(" ")
}
fn cheque(p: &Parameters) -> Result<serde_json::Value, String> {
    let cents = decimal(parameter(p, "amount", "1234.56"), 2, MONEY_MAX)?;
    let currency = parameter(p, "currency", "INR");
    let numbering = parameter(p, "numbering", "International");
    let (major_one, major_many, minor_one, minor_many) = match currency {
        "INR" => ("rupee", "rupees", "paisa", "paise"),
        "USD" => ("US dollar", "US dollars", "cent", "cents"),
        "GBP" => ("pound sterling", "pounds sterling", "penny", "pence"),
        "EUR" => ("euro", "euros", "cent", "cents"),
        _ => return Err("Unsupported currency labels.".into()),
    };
    let major = cents / 100;
    let minor = cents % 100;
    let phrase = format!(
        "{} {} and {} {} only",
        words(major, numbering == "Indian"),
        if major == 1 { major_one } else { major_many },
        words(minor, false),
        if minor == 1 { minor_one } else { minor_many }
    );
    Ok(
        json!({"amount":fixed(cents.into(),2),"currency":currency,"numbering":numbering,"words":phrase,"convention":"English words with hyphenated tens; no 'and' within whole-number groups. Major and minor units are always written, including zero. Hundredths are exact; no rounding or currency conversion. Indian grouping uses crore, lakh and thousand."}),
    )
}

fn seconds(raw: &str, clock: bool) -> Result<i64, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 16 {
        return Err("Enter H:MM:SS within 16 bytes.".into());
    }
    let (negative, unsigned) = if !clock {
        raw.strip_prefix('-').map_or((false, raw), |s| (true, s))
    } else {
        (false, raw)
    };
    let parts: Vec<&str> = unsigned.split(':').collect();
    if parts.len() != 3
        || parts[0].is_empty()
        || parts[0].len() > 6
        || parts[1].len() != 2
        || parts[2].len() != 2
        || !parts.iter().all(|s| s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("Use H:MM:SS; minutes and seconds need two digits. A leading minus is allowed only for durations.".into());
    }
    let h = parts[0].parse::<i64>().map_err(|_| "Invalid hours.")?;
    let m = parts[1].parse::<i64>().map_err(|_| "Invalid minutes.")?;
    let s = parts[2].parse::<i64>().map_err(|_| "Invalid seconds.")?;
    if m > 59 || s > 59 || h > if clock { 23 } else { 999_999 } {
        return Err(
            "Clock hours must be 0–23, duration hours 0–999999, and minutes/seconds 0–59.".into(),
        );
    }
    let result = h * 3600 + m * 60 + s;
    Ok(if negative { -result } else { result })
}
fn duration_label(seconds: i64) -> String {
    let n = seconds.unsigned_abs();
    format!(
        "{}{:02}:{:02}:{:02}",
        if seconds < 0 { "-" } else { "" },
        n / 3600,
        n / 60 % 60,
        n % 60
    )
}
fn time(p: &Parameters) -> Result<serde_json::Value, String> {
    let operation = parameter(p, "operation", "Clock difference");
    let first = parameter(p, "first", "08:00:00");
    let second = parameter(p, "second", "09:30:00");
    let rule = parameter(p, "clock_day", "Same day");
    match operation {
        "Clock difference" => {
            let start = seconds(first, true)?;
            let end = seconds(second, true)?;
            let mut difference = end - start;
            let wrapped = rule == "Next occurrence" && difference < 0;
            if wrapped {
                difference += 86_400;
            }
            Ok(
                json!({"operation":operation,"start":duration_label(start),"end":duration_label(end),"clock_day_rule":rule,"end_day_offset":i32::from(wrapped),"duration":duration_label(difference),"total_seconds":difference,"convention":"Same day returns end minus start, which may be negative. Next occurrence adds one day only when end precedes start; equal clocks mean zero. Clock times have no date or timezone."}),
            )
        }
        "Shift clock" => {
            let start = seconds(first, true)?;
            let offset = seconds(second, false)?;
            let sum = start + offset;
            Ok(
                json!({"operation":operation,"start":duration_label(start),"offset":duration_label(offset),"clock":duration_label(sum.rem_euclid(86_400)),"day_offset":sum.div_euclid(86_400),"offset_seconds":offset,"convention":"First is a 24-hour clock; second is a signed duration. Day offset is relative to the starting day. No date, timezone or daylight-saving adjustment."}),
            )
        }
        "Add durations" | "Subtract durations" => {
            let a = seconds(first, false)?;
            let b = seconds(second, false)?;
            let total = if operation == "Add durations" {
                a + b
            } else {
                a - b
            };
            Ok(
                json!({"operation":operation,"first":duration_label(a),"second":duration_label(b),"duration":duration_label(total),"total_seconds":total,"convention":"Signed durations with unlimited day rollover within the input bound of 999999:59:59 each. Subtract means first minus second. Whole seconds only."}),
            )
        }
        _ => Err("Choose a supported time operation.".into()),
    }
}
fn tax(p: &Parameters) -> Result<serde_json::Value, String> {
    let amount = u128::from(decimal(parameter(p, "amount", "100.00"), 2, MONEY_MAX)?);
    let rate = u128::from(decimal(parameter(p, "rate", "20"), 4, 10_000_000)?); // 0–1000%.
    let basis = parameter(p, "basis", "Exclusive (net)");
    let divisor = if basis == "Inclusive (gross)" {
        RATE_SCALE + rate
    } else {
        RATE_SCALE
    };
    // amount <= 1e14 and rate <= 1e7: numerator < 1e21, far below u128.
    let numerator = amount * rate;
    let tax = numerator / divisor + u128::from(numerator % divisor >= divisor / 2 + divisor % 2);
    let (net, gross) = if basis == "Inclusive (gross)" {
        (amount - tax, amount)
    } else {
        (amount, amount + tax)
    };
    Ok(
        json!({"basis":basis,"rate_percent":fixed(rate,4),"net":fixed(net,2),"tax":fixed(tax,2),"gross":fixed(gross,2),"rounding":TAX_RULE}),
    )
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|t| t.id == id)
        .ok_or("Unknown everyday helper.")?;
    if input.len() > 1024 || !input.trim().is_empty() {
        return Err("Use the labelled fields; no primary text input is needed.".into());
    }
    if params.len() > tool.fields.len() {
        return Err("Too many options.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|f| f.key == key)
            .ok_or("Unknown helper option.")?;
        if value.len() > 128 {
            return Err("Each option must fit within 128 bytes.".into());
        }
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err(format!("Choose a valid {}.", field.label));
        }
    }
    let value = match id {
        "age-calculator" => age(params),
        "amount-in-words" => cheque(params),
        "time-calculator" => time(params),
        "vat-calculator" => tax(params),
        _ => Err("Unknown everyday helper.".into()),
    }?;
    let output = Output::json(&value)?;
    if output.text.len() > 8192 {
        return Err("Result exceeds the 8 KiB limit.".into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn result(id: &str, values: &[(&str, &str)]) -> serde_json::Value {
        let p = values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        serde_json::from_str(&run(id, "", &p).expect("valid helper input").text)
            .expect("JSON output")
    }
    fn invalid(id: &str, values: &[(&str, &str)]) {
        let p = values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert!(run(id, "", &p).is_err(), "{id}: {values:?}");
    }
    #[test]
    fn age_leap_birthday_policy_and_month_end_are_explicit() {
        let feb = result(
            "age-calculator",
            &[("birth", "2000-02-29"), ("as_of", "2023-02-28")],
        );
        assert_eq!(
            (
                feb["years"].as_i64(),
                feb["months"].as_i64(),
                feb["days"].as_i64()
            ),
            (Some(23), Some(0), Some(0))
        );
        let march = result(
            "age-calculator",
            &[
                ("birth", "2000-02-29"),
                ("as_of", "2023-02-28"),
                ("leap_day", "March 1"),
            ],
        );
        assert_eq!(
            (
                march["years"].as_i64(),
                march["months"].as_i64(),
                march["days"].as_i64()
            ),
            (Some(22), Some(11), Some(27))
        );
        let end = result(
            "age-calculator",
            &[("birth", "2023-01-31"), ("as_of", "2023-03-30")],
        );
        assert_eq!(end["months"], 1);
        assert_eq!(end["days"], 30);
        let zero = result(
            "age-calculator",
            &[
                ("birth", "2024-02-29"),
                ("as_of", "2024-02-29"),
                ("leap_day", "March 1"),
            ],
        );
        assert_eq!(zero["total_days"], 0);
        assert_eq!(zero["years"], 0);
    }
    #[test]
    fn age_leap_anniversary_can_leave_31_actual_days() {
        let age = result(
            "age-calculator",
            &[
                ("birth", "2000-02-29"),
                ("as_of", "2024-02-28"),
                ("leap_day", "February 28"),
            ],
        );
        // The last birthday was 2023-02-28. Eleven clamped months reach
        // 2024-01-28; the actual remaining interval is 31 days. The next
        // birthday is 2024-02-29, so this is not 24 completed years.
        assert_eq!(age["years"], 23);
        assert_eq!(age["months"], 11);
        assert_eq!(age["days"], 31);
        let anniversary = Date::parse("2023-02-28").expect("anniversary");
        let as_of = Date::parse("2024-02-28").expect("as-of date");
        assert_eq!(anniversary.add_months(11).ordinal() + 31, as_of.ordinal());
    }
    #[test]
    fn age_century_and_supported_date_endpoints() {
        let span = result(
            "age-calculator",
            &[("birth", "0001-01-01"), ("as_of", "9999-12-31")],
        );
        assert_eq!(span["total_days"], 3_652_058);
        assert_eq!(span["years"], 9998);
        assert_eq!(span["months"], 11);
        assert_eq!(span["days"], 30);
        for bad in [
            "0000-01-01",
            "1900-02-29",
            "2100-02-29",
            "2024-04-31",
            "2024-2-01",
            "２０２４-02-01",
        ] {
            invalid("age-calculator", &[("birth", bad)]);
        }
        invalid(
            "age-calculator",
            &[("birth", "2026-01-02"), ("as_of", "2026-01-01")],
        );
        assert_eq!(
            Date::parse("2000-03-01").expect("date").ordinal()
                - Date::parse("2000-02-28").expect("date").ordinal(),
            2
        );
        assert_eq!(
            Date::parse("1900-03-01").expect("date").ordinal()
                - Date::parse("1900-02-28").expect("date").ordinal(),
            1
        );
    }
    #[test]
    fn cheque_groups_and_currency_units_are_not_integer_word_aliases() {
        let international = result(
            "amount-in-words",
            &[("amount", "12345678.01"), ("currency", "USD")],
        );
        assert_eq!(
            international["words"],
            "twelve million three hundred forty-five thousand six hundred seventy-eight US dollars and one cent only"
        );
        let indian = result(
            "amount-in-words",
            &[("amount", "12345678.01"), ("numbering", "Indian")],
        );
        assert_eq!(
            indian["words"],
            "one crore twenty-three lakh forty-five thousand six hundred seventy-eight rupees and one paisa only"
        );
        assert_eq!(
            result(
                "amount-in-words",
                &[("amount", "1.01"), ("currency", "GBP")]
            )["words"],
            "one pound sterling and one penny only"
        );
        assert_eq!(
            result("amount-in-words", &[("amount", "0"), ("currency", "EUR")])["words"],
            "zero euros and zero cents only"
        );
        assert!(
            words(MONEY_MAX / 100, true)
                .starts_with("ninety-nine thousand nine hundred ninety-nine crore")
        );
        assert_eq!(
            result("amount-in-words", &[("amount", "999999999999.99")])["amount"],
            "999999999999.99"
        );
    }
    #[test]
    fn money_rejects_excess_precision_signs_and_overflow() {
        for bad in [
            "",
            ".1",
            "1.",
            "-1",
            "+1",
            "1e3",
            "1,000",
            "0.001",
            "1000000000000",
            "18446744073709551615",
            "NaN",
        ] {
            invalid("amount-in-words", &[("amount", bad)]);
            invalid("vat-calculator", &[("amount", bad)]);
        }
        for bad in ["1000.0001", "1.00001", "-1", "NaN"] {
            invalid("vat-calculator", &[("rate", bad)]);
        }
    }
    #[test]
    fn clock_difference_rollover_and_equal_clock_semantics() {
        let same = result(
            "time-calculator",
            &[("first", "23:59:59"), ("second", "00:00:00")],
        );
        assert_eq!(same["total_seconds"], -86399);
        assert_eq!(same["end_day_offset"], 0);
        let next = result(
            "time-calculator",
            &[
                ("first", "23:59:59"),
                ("second", "00:00:00"),
                ("clock_day", "Next occurrence"),
            ],
        );
        assert_eq!(next["total_seconds"], 1);
        assert_eq!(next["end_day_offset"], 1);
        let equal = result(
            "time-calculator",
            &[
                ("first", "00:00:00"),
                ("second", "00:00:00"),
                ("clock_day", "Next occurrence"),
            ],
        );
        assert_eq!(equal["total_seconds"], 0);
        assert_eq!(equal["end_day_offset"], 0);
    }
    #[test]
    fn shift_clock_handles_negative_and_multiple_days() {
        let back = result(
            "time-calculator",
            &[
                ("operation", "Shift clock"),
                ("first", "00:00:00"),
                ("second", "-00:00:01"),
            ],
        );
        assert_eq!(back["clock"], "23:59:59");
        assert_eq!(back["day_offset"], -1);
        let next = result(
            "time-calculator",
            &[
                ("operation", "Shift clock"),
                ("first", "23:30:00"),
                ("second", "49:00:00"),
            ],
        );
        assert_eq!(next["clock"], "00:30:00");
        assert_eq!(next["day_offset"], 3);
    }
    #[test]
    fn signed_duration_arithmetic_preserves_seconds_and_bounds() {
        let sum = result(
            "time-calculator",
            &[
                ("operation", "Add durations"),
                ("first", "-00:30:00"),
                ("second", "00:45:00"),
            ],
        );
        assert_eq!(sum["duration"], "00:15:00");
        assert_eq!(sum["total_seconds"], 900);
        let difference = result(
            "time-calculator",
            &[
                ("operation", "Subtract durations"),
                ("first", "999999:59:59"),
                ("second", "-999999:59:59"),
            ],
        );
        assert_eq!(difference["duration"], "1999999:59:58");
        assert_eq!(difference["total_seconds"], 7_199_999_998_i64);
        for bad in [
            "",
            "1:2:03",
            "1:00",
            "24:00:00",
            "-01:00:00",
            "00:00:60",
            "+01:00:00",
        ] {
            invalid("time-calculator", &[("first", bad)]);
        }
        invalid(
            "time-calculator",
            &[("operation", "Add durations"), ("first", "1000000:00:00")],
        );
    }
    #[test]
    fn vat_rounds_half_up_and_conserves_inclusive_and_exclusive_totals() {
        let exclusive = result("vat-calculator", &[("amount", "0.05"), ("rate", "10")]);
        assert_eq!(exclusive["net"], "0.05");
        assert_eq!(exclusive["tax"], "0.01");
        assert_eq!(exclusive["gross"], "0.06");
        let inclusive = result(
            "vat-calculator",
            &[
                ("amount", "0.03"),
                ("rate", "100"),
                ("basis", "Inclusive (gross)"),
            ],
        );
        assert_eq!(inclusive["net"], "0.01");
        assert_eq!(inclusive["tax"], "0.02");
        assert_eq!(inclusive["gross"], "0.03");
        for cents in 0..=250_u64 {
            for rate in [0, 1, 50000, 175000, 1000000, 10000000] {
                for inclusive in [false, true] {
                    let p = [
                        ("amount", fixed(cents.into(), 2)),
                        ("rate", fixed(rate, 4)),
                        (
                            "basis",
                            if inclusive {
                                "Inclusive (gross)"
                            } else {
                                "Exclusive (net)"
                            }
                            .to_owned(),
                        ),
                    ]
                    .into_iter()
                    .map(|(k, v)| (k.to_owned(), v))
                    .collect();
                    let out = tax(&p).expect("bounded tax");
                    let parse = |k: &str| {
                        decimal(out[k].as_str().expect("amount string"), 2, u64::MAX)
                            .expect("decimal")
                    };
                    assert_eq!(parse("net") + parse("tax"), parse("gross"));
                }
            }
        }
        let max = result(
            "vat-calculator",
            &[("amount", "999999999999.99"), ("rate", "1000")],
        );
        assert_eq!(max["tax"], "9999999999999.90");
        assert_eq!(max["gross"], "10999999999999.89");
    }
    #[test]
    fn vat_tiny_inclusive_rate_rounds_an_odd_denominator_correctly() {
        // 0.0001% gives denominator 1,000,001 in cents. The numerator
        // 500,000 is below the half-cent boundary; 500,001 is above it.
        for (gross, expected_tax, expected_net) in [
            ("5000.00", "0.00", "5000.00"),
            ("5000.01", "0.01", "5000.00"),
        ] {
            let value = result(
                "vat-calculator",
                &[
                    ("amount", gross),
                    ("rate", "0.0001"),
                    ("basis", "Inclusive (gross)"),
                ],
            );
            assert_eq!(value["tax"], expected_tax);
            assert_eq!(value["net"], expected_net);
            assert_eq!(value["gross"], gross);
        }
    }
    #[test]
    fn all_helpers_have_bounded_valid_defaults_and_reject_unknown_options() {
        for tool in TOOLS {
            assert!(
                run(tool.id, "", &Parameters::new())
                    .expect("default")
                    .text
                    .len()
                    < 8192
            );
            invalid(tool.id, &[("unknown", "x")]);
            assert!(run(tool.id, "not used", &Parameters::new()).is_err());
            let p = [(tool.fields[0].key.to_owned(), " ".repeat(129))]
                .into_iter()
                .collect();
            assert!(run(tool.id, "", &p).is_err());
            for f in tool.fields {
                if matches!(f.kind, FieldKind::Choice(_)) {
                    invalid(tool.id, &[(f.key, "invalid")]);
                }
            }
        }
    }
}
