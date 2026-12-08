//! Local IP arithmetic and bounded sampling. No DNS, networking, or deterministic user seeds.
use crate::{Field, FieldKind, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter};
use serde_json::json;
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const MAX_COUNT: usize = 1_000;
const MAX_ENTRIES: usize = 10_000;
const COUNT: Field = Field {
    key: "count",
    label: "Number of results (1–1,000)",
    default: "1",
    kind: FieldKind::Number,
};

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "ip-converter",
        name: "IPv4 decimal converter",
        category: "Developer",
        description: "Convert IPv4 addresses and unsigned 32-bit decimal integers locally. No hostname lookup.",
        input_label: "IPv4 address or decimal integer",
        input_hint: "192.0.2.1",
        fields: &[Field {
            key: "mode",
            label: "Direction",
            default: "IPv4 to unsigned decimal",
            kind: FieldKind::Choice(&["IPv4 to unsigned decimal", "Unsigned decimal to IPv4"]),
        }],
    },
    Tool {
        id: "subnet-calculator",
        name: "Subnet calculator",
        category: "Developer",
        description: "Summarize an IPv4 or IPv6 CIDR range without listing addresses. First/last include all addresses, not only usable hosts.",
        input_label: "IP address with prefix length",
        input_hint: "192.0.2.129/25 or 2001:db8::1/64",
        fields: &[],
    },
    Tool {
        id: "random-picker",
        name: "Random picker",
        category: "Text",
        description: "Pick lines with OS randomness; output is a JSON string array. Blank lines and spaces are entries; a final newline is not an extra entry. CRLF and LF are line endings.",
        input_label: "Entries, one per line",
        input_hint: "alpha\nbeta\ngamma",
        fields: &[
            COUNT,
            Field {
                key: "replacement",
                label: "Allow the same entry again",
                default: "No",
                kind: FieldKind::Choice(&["No", "Yes"]),
            },
            Field {
                key: "duplicates",
                label: "Duplicate lines",
                default: "Distinct entries",
                kind: FieldKind::Choice(&["Distinct entries", "Distinct values"]),
            },
        ],
    },
    Tool {
        id: "random-number",
        name: "Random integer generator",
        category: "Calculators",
        description: "Generate unbiased signed 64-bit integers with inclusive bounds and OS randomness. Repeated values are allowed.",
        input_label: "",
        input_hint: "",
        fields: &[
            Field {
                key: "minimum",
                label: "Minimum (inclusive)",
                default: "1",
                kind: FieldKind::Number,
            },
            Field {
                key: "maximum",
                label: "Maximum (inclusive)",
                default: "100",
                kind: FieldKind::Number,
            },
            COUNT,
        ],
    },
    Tool {
        id: "dice-roller",
        name: "Dice and coin roller",
        category: "Calculators",
        description: "Roll fair dice or flip coins using OS randomness. Dice allow 2–1,000,000 sides; the sides field is ignored for coins.",
        input_label: "",
        input_hint: "",
        fields: &[
            Field {
                key: "mode",
                label: "Roll",
                default: "Dice",
                kind: FieldKind::Choice(&["Dice", "Coin"]),
            },
            Field {
                key: "sides",
                label: "Sides per die",
                default: "6",
                kind: FieldKind::Number,
            },
            COUNT,
        ],
    },
];

fn count(params: &Parameters) -> Result<usize, String> {
    let count = parameter(params, "count", "1")
        .trim()
        .parse::<usize>()
        .map_err(|_| "Number of results must be a whole number from 1 to 1,000.")?;
    if !(1..=MAX_COUNT).contains(&count) {
        return Err("Use between 1 and 1,000 results.".into());
    }
    Ok(count)
}

/// Keep only an evenly divisible prefix of the 2^64 outcomes; modulo is then unbiased.
/// `width == 2^64` represents the full signed i64 range without overflowing u64.
fn uniform_below(
    width: u128,
    draw: &mut impl FnMut() -> Result<u64, String>,
) -> Result<u64, String> {
    let population = 1_u128 << 64;
    if width == 0 || width > population {
        return Err("Random range is outside the supported 64-bit domain.".into());
    }
    if width == 1 {
        return Ok(0);
    }
    let limit = population - population % width;
    // Every valid range accepts at least half the outcomes. A cap also bounds injected failures.
    for _ in 0..128 {
        let value = u128::from(draw()?);
        if value < limit {
            return Ok((value % width) as u64);
        }
    }
    Err("Random source repeatedly produced rejected samples. Try again.".into())
}

struct Entropy {
    bytes: [u8; 256],
    cursor: usize,
}
impl Entropy {
    fn new() -> Self {
        Self {
            bytes: [0; 256],
            cursor: 256,
        }
    }
    fn draw(&mut self) -> Result<u64, String> {
        if self.cursor == self.bytes.len() {
            getrandom::fill(&mut self.bytes)
                .map_err(|_| "OS randomness is unavailable; no result was generated.")?;
            self.cursor = 0;
        }
        let mut value = [0; 8];
        value.copy_from_slice(&self.bytes[self.cursor..self.cursor + 8]);
        self.cursor += 8;
        Ok(u64::from_le_bytes(value))
    }
}

fn ipv4(input: &str, params: &Parameters) -> Result<Output, String> {
    let input = input.trim();
    match parameter(params, "mode", "IPv4 to unsigned decimal") {
        "IPv4 to unsigned decimal" => {
            let address = input
                .parse::<Ipv4Addr>()
                .map_err(|_| "Enter a dotted-decimal IPv4 address, for example 192.0.2.1.")?;
            Ok(Output::text(u32::from(address).to_string()))
        }
        "Unsigned decimal to IPv4" => {
            if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("Enter unsigned decimal digits from 0 to 4294967295.".into());
            }
            let value = input
                .parse::<u32>()
                .map_err(|_| "IPv4 decimal values must be between 0 and 4294967295.")?;
            Ok(Output::text(Ipv4Addr::from(value).to_string()))
        }
        _ => Err("Choose an IPv4 conversion direction.".into()),
    }
}

fn subnet(input: &str) -> Result<Output, String> {
    let (address, prefix) = input
        .trim()
        .split_once('/')
        .ok_or("Enter an IP address followed by /prefix length.")?;
    let address = address.parse::<IpAddr>().map_err(
        |_| "Enter a valid IPv4 or IPv6 address; hostnames and zone identifiers are not supported.",
    )?;
    if prefix.is_empty() || !prefix.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("The prefix must be a nonnegative decimal integer.".into());
    }
    let prefix = prefix
        .parse::<u32>()
        .map_err(|_| "Prefix length is out of range.")?;
    let (family, network, netmask, first, last, hosts) = match address {
        IpAddr::V4(address) => {
            if prefix > 32 {
                return Err("IPv4 prefix length must be 0–32.".into());
            }
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            let first = u32::from(address) & mask;
            let last = first | !mask;
            (
                "IPv4",
                format!("{}/{}", Ipv4Addr::from(first), prefix),
                Ipv4Addr::from(mask).to_string(),
                Ipv4Addr::from(first).to_string(),
                Ipv4Addr::from(last).to_string(),
                (1_u64 << (32 - prefix)).to_string(),
            )
        }
        IpAddr::V6(address) => {
            if prefix > 128 {
                return Err("IPv6 prefix length must be 0–128.".into());
            }
            let mask = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - prefix)
            };
            let first = u128::from(address) & mask;
            let last = first | !mask;
            let hosts = if prefix == 0 {
                "340282366920938463463374607431768211456".into()
            } else {
                (1_u128 << (128 - prefix)).to_string()
            };
            (
                "IPv6",
                format!("{}/{}", Ipv6Addr::from(first), prefix),
                Ipv6Addr::from(mask).to_string(),
                Ipv6Addr::from(first).to_string(),
                Ipv6Addr::from(last).to_string(),
                hosts,
            )
        }
    };
    Output::json(
        &json!({"family":family,"network":network,"netmask":netmask,"first":first,"last":last,"address_count":hosts}),
    )
}

fn pick(
    input: &str,
    params: &Parameters,
    draw: &mut impl FnMut() -> Result<u64, String>,
) -> Result<Output, String> {
    let count = count(params)?;
    let replace = match parameter(params, "replacement", "No") {
        "No" => false,
        "Yes" => true,
        _ => return Err("Choose Yes or No for replacement.".into()),
    };
    let distinct = match parameter(params, "duplicates", "Distinct entries") {
        "Distinct entries" => false,
        "Distinct values" => true,
        _ => return Err("Choose a duplicate-line policy.".into()),
    };
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, line) in input.lines().enumerate() {
        if index >= MAX_ENTRIES {
            return Err("Use at most 10,000 input lines.".into());
        }
        if !distinct || seen.insert(line) {
            entries.push(line);
        }
    }
    if entries.is_empty() {
        return Err("Enter at least one line to pick from.".into());
    }
    if !replace && count > entries.len() {
        return Err(
            "Without replacement, the count cannot exceed the number of eligible entries.".into(),
        );
    }
    // Count JSON escaping before sampling/allocation. Reserve quotes and pretty-print overhead.
    let escaped_bytes = |line: &&str| {
        line.chars()
            .map(|ch| match ch {
                '"' | '\\' | '\n' | '\r' | '\t' | '\u{0008}' | '\u{000c}' => 2,
                ch if ch <= '\u{001f}' => 6,
                ch => ch.len_utf8(),
            })
            .sum::<usize>()
    };
    let bytes = if replace {
        entries
            .iter()
            .map(escaped_bytes)
            .max()
            .unwrap_or(0)
            .saturating_mul(count)
    } else {
        entries.iter().map(escaped_bytes).sum::<usize>()
    };
    if bytes.saturating_add(count * 8 + 4) > MAX_OUTPUT_BYTES {
        return Err(
            "Potential escaped output exceeds 4 MiB. Use shorter entries or fewer results.".into(),
        );
    }
    let mut picked = Vec::with_capacity(count);
    for index in 0..count {
        if replace {
            let chosen = uniform_below(entries.len() as u128, draw)? as usize;
            picked.push(entries[chosen]);
        } else {
            let chosen = index + uniform_below((entries.len() - index) as u128, draw)? as usize;
            entries.swap(index, chosen);
            picked.push(entries[index]);
        }
    }
    Output::json(&json!(picked))
}

fn random_numbers(
    params: &Parameters,
    draw: &mut impl FnMut() -> Result<u64, String>,
) -> Result<Output, String> {
    let count = count(params)?;
    let min = parameter(params, "minimum", "1")
        .trim()
        .parse::<i64>()
        .map_err(|_| "Minimum must be a signed 64-bit integer.")?;
    let max = parameter(params, "maximum", "100")
        .trim()
        .parse::<i64>()
        .map_err(|_| "Maximum must be a signed 64-bit integer.")?;
    if min > max {
        return Err("Minimum must not exceed maximum.".into());
    }
    let width = (i128::from(max) - i128::from(min) + 1) as u128;
    let mut output = String::with_capacity(count * 21);
    for index in 0..count {
        if index > 0 {
            output.push('\n');
        }
        let value = i128::from(min) + i128::from(uniform_below(width, draw)?);
        output.push_str(&value.to_string());
    }
    Ok(Output::text(output))
}

fn dice(
    params: &Parameters,
    draw: &mut impl FnMut() -> Result<u64, String>,
) -> Result<Output, String> {
    let count = count(params)?;
    match parameter(params, "mode", "Dice") {
        "Dice" => {
            let sides = parameter(params, "sides", "6")
                .trim()
                .parse::<u64>()
                .map_err(|_| "Sides must be a whole number from 2 to 1,000,000.")?;
            if !(2..=1_000_000).contains(&sides) {
                return Err("Dice need between 2 and 1,000,000 sides.".into());
            }
            let mut rolls = Vec::with_capacity(count);
            let mut total = 0_u64;
            for _ in 0..count {
                let value = uniform_below(u128::from(sides), draw)? + 1;
                rolls.push(value);
                total += value;
            }
            Output::json(&json!({"rolls":rolls,"total":total}))
        }
        "Coin" => {
            let mut flips = Vec::with_capacity(count);
            let mut heads = 0;
            for _ in 0..count {
                let head = uniform_below(2, draw)? == 0;
                heads += usize::from(head);
                flips.push(if head { "Heads" } else { "Tails" });
            }
            Output::json(&json!({"flips":flips,"heads":heads,"tails":count-heads}))
        }
        _ => Err("Choose Dice or Coin.".into()),
    }
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let mut entropy = Entropy::new();
    match id {
        "ip-converter" => ipv4(input, params),
        "subnet-calculator" => subnet(input),
        "random-picker" => pick(input, params, &mut || entropy.draw()),
        "random-number" => random_numbers(params, &mut || entropy.draw()),
        "dice-roller" => dice(params, &mut || entropy.draw()),
        _ => Err("This local IP/random tool is unavailable.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }
    fn parsed(output: Output) -> Value {
        serde_json::from_str(&output.text).expect("JSON result")
    }

    #[test]
    fn ipv4_decimal_round_trips_and_rejects_wrong_family_or_overflow() {
        let modes = params(&[("mode", "Unsigned decimal to IPv4")]);
        for (address, number) in [
            ("0.0.0.0", "0"),
            ("192.0.2.1", "3221225985"),
            ("255.255.255.255", "4294967295"),
        ] {
            assert_eq!(
                run("ip-converter", address, &Parameters::new())
                    .expect("IPv4")
                    .text,
                number
            );
            assert_eq!(
                run("ip-converter", number, &modes).expect("decimal").text,
                address
            );
        }
        for value in ["-1", "+1", "4294967296", "1.2", ""] {
            assert!(run("ip-converter", value, &modes).is_err());
        }
        for value in ["::1", "example.com", "192.0.2.256", "192.000.2.1"] {
            assert!(run("ip-converter", value, &Parameters::new()).is_err());
        }
    }

    #[test]
    fn subnet_summaries_cover_entire_ipv4_and_ipv6_ranges_exactly() {
        let result = parsed(subnet("192.0.2.129/25").expect("CIDR"));
        assert_eq!(
            result,
            json!({"family":"IPv4","network":"192.0.2.128/25","netmask":"255.255.255.128","first":"192.0.2.128","last":"192.0.2.255","address_count":"128"})
        );
        for (cidr, count, first, last) in [
            ("192.0.2.1/0", "4294967296", "0.0.0.0", "255.255.255.255"),
            ("192.0.2.1/31", "2", "192.0.2.0", "192.0.2.1"),
            ("192.0.2.1/32", "1", "192.0.2.1", "192.0.2.1"),
            (
                "2001:db8::1234/64",
                "18446744073709551616",
                "2001:db8::",
                "2001:db8::ffff:ffff:ffff:ffff",
            ),
            (
                "::1/0",
                "340282366920938463463374607431768211456",
                "::",
                "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
            ),
            ("::1/128", "1", "::1", "::1"),
        ] {
            let value = parsed(subnet(cidr).expect("valid CIDR"));
            assert_eq!(value["address_count"], count, "{cidr}");
            assert_eq!(value["first"], first, "{cidr}");
            assert_eq!(value["last"], last, "{cidr}");
        }
        for input in [
            "192.0.2.1/33",
            "::/129",
            "::/-1",
            "::/+1",
            "::/1/2",
            "fe80::1%en0/64",
            "::/",
            "localhost/24",
        ] {
            assert!(subnet(input).is_err(), "{input}");
        }
    }

    #[test]
    fn rejection_sampling_discards_biased_tail_and_bounds_failures() {
        let mut samples = [u64::MAX, 8].into_iter();
        assert_eq!(
            uniform_below(6, &mut || Ok(samples.next().expect("two draws"))).expect("sample"),
            2
        );
        assert_eq!(samples.next(), None);
        // Every outcome occurs twice among these twelve accepted samples.
        let mut counts = [0; 6];
        for draw in 0..12 {
            counts[uniform_below(6, &mut || Ok(draw)).expect("sample") as usize] += 1;
        }
        assert_eq!(counts, [2; 6]);
        assert_eq!(
            uniform_below(1_u128 << 64, &mut || Ok(u64::MAX)).expect("full range"),
            u64::MAX
        );
        assert_eq!(
            uniform_below(1, &mut || Err("must not draw".into())).expect("fixed"),
            0
        );
        assert!(uniform_below(6, &mut || Ok(u64::MAX)).is_err());
        assert!(uniform_below(6, &mut || Err("entropy unavailable".into())).is_err());
        assert!(uniform_below(0, &mut || Ok(0)).is_err());
    }

    #[test]
    fn integer_sampling_includes_both_signed_endpoints_without_overflow() {
        let range = params(&[
            ("minimum", "-9223372036854775808"),
            ("maximum", "9223372036854775807"),
        ]);
        assert_eq!(
            random_numbers(&range, &mut || Ok(0)).expect("minimum").text,
            i64::MIN.to_string()
        );
        assert_eq!(
            random_numbers(&range, &mut || Ok(u64::MAX))
                .expect("maximum")
                .text,
            i64::MAX.to_string()
        );
        assert_eq!(
            random_numbers(
                &params(&[("minimum", "7"), ("maximum", "7"), ("count", "3")]),
                &mut || Err("no entropy needed".into())
            )
            .expect("constant")
            .text,
            "7\n7\n7"
        );
        assert!(
            random_numbers(&params(&[("minimum", "2"), ("maximum", "1")]), &mut || Ok(
                0
            ))
            .is_err()
        );
        assert!(
            random_numbers(&params(&[("maximum", "9223372036854775808")]), &mut || Ok(
                0
            ))
            .is_err()
        );
    }

    #[test]
    fn picker_preserves_multiplicity_empty_entries_and_line_contents() {
        let picked = parsed(
            pick("a\r\na\r\nb\r\n", &params(&[("count", "3")]), &mut || Ok(0)).expect("entries"),
        );
        assert_eq!(picked, json!(["a", "a", "b"]));
        assert_eq!(
            parsed(
                pick("  a  \n\nb\n", &params(&[("count", "3")]), &mut || Ok(0))
                    .expect("blank line")
            ),
            json!(["  a  ", "", "b"])
        );
        assert_eq!(
            parsed(
                pick(
                    "a\na\nb",
                    &params(&[("count", "2"), ("duplicates", "Distinct values")]),
                    &mut || Ok(0)
                )
                .expect("distinct")
            ),
            json!(["a", "b"])
        );
        assert!(
            pick(
                "a\na\nb",
                &params(&[("count", "3"), ("duplicates", "Distinct values")]),
                &mut || Ok(0)
            )
            .is_err()
        );
        assert_eq!(
            parsed(
                pick(
                    "one",
                    &params(&[("count", "3"), ("replacement", "Yes")]),
                    &mut || Ok(0)
                )
                .expect("replacement")
            ),
            json!(["one", "one", "one"])
        );
        assert!(pick("", &Parameters::new(), &mut || Ok(0)).is_err());
        assert!(
            pick(
                &"x\n".repeat(MAX_ENTRIES + 1),
                &Parameters::new(),
                &mut || Ok(0)
            )
            .is_err()
        );
        assert!(
            pick(
                &"🧩".repeat(2000),
                &params(&[("count", "1000"), ("replacement", "Yes")]),
                &mut || panic!("oversized output must fail before entropy")
            )
            .is_err()
        );
    }

    #[test]
    fn dice_and_coins_return_consistent_structures_and_validate_bounds() {
        assert_eq!(
            parsed(dice(&params(&[("count", "2")]), &mut || Ok(0)).expect("dice")),
            json!({"rolls":[1,1],"total":2})
        );
        let mut draws = [0, 1, 0].into_iter();
        assert_eq!(
            parsed(
                dice(&params(&[("mode", "Coin"), ("count", "3")]), &mut || Ok(
                    draws.next().expect("three flips")
                ))
                .expect("coin")
            ),
            json!({"flips":["Heads","Tails","Heads"],"heads":2,"tails":1})
        );
        for invalid in ["0", "1001", "-1", "1.5", "18446744073709551616"] {
            assert!(dice(&params(&[("count", invalid)]), &mut || Ok(0)).is_err());
        }
        for invalid in ["1", "1000001", "-1"] {
            assert!(dice(&params(&[("sides", invalid)]), &mut || Ok(0)).is_err());
        }
        let maximum = parsed(
            dice(
                &params(&[("sides", "1000000"), ("count", "1000")]),
                &mut || Ok(999999),
            )
            .expect("bounded total"),
        );
        assert_eq!(maximum["total"], 1_000_000_000_u64);
    }

    #[test]
    fn documented_fixtures_cover_every_tool_and_check_real_results() {
        let catalogue: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-network-random.json"
        ))
        .expect("fixtures");
        let mut covered = BTreeSet::new();
        for case in catalogue["cases"].as_array().expect("cases") {
            let id = case["id"].as_str().expect("ID");
            covered.insert(id);
            let parameters: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let output = crate::run(id, case["input"].as_str().expect("input"), &parameters)
                .expect("public tool result");
            assert_eq!(
                output.extension,
                case["expectedExtension"].as_str().expect("extension"),
                "{id}"
            );
            if let Some(text) = case["expectedEquals"].as_str() {
                assert_eq!(output.text, text, "{id}");
            }
            if let Some(expected) = case.get("expectedJson") {
                assert_eq!(parsed(output.clone()), *expected, "{id}");
            }
            if let Some(expected) = case.get("expectedMultiset") {
                let mut actual: Vec<String> =
                    serde_json::from_str(&output.text).expect("picked strings");
                let mut expected: Vec<String> =
                    serde_json::from_value(expected.clone()).expect("expected strings");
                actual.sort();
                expected.sort();
                assert_eq!(actual, expected, "{id}");
            }
            if let Some(check) = case.get("expectedDice") {
                let value = parsed(output);
                let rolls = value["rolls"].as_array().expect("dice array");
                assert_eq!(rolls.len() as u64, check["count"].as_u64().expect("count"));
                let sides = check["sides"].as_u64().expect("sides");
                let rolls = rolls
                    .iter()
                    .map(|roll| roll.as_u64().expect("integer roll"))
                    .collect::<Vec<_>>();
                assert!(rolls.iter().all(|roll| (1..=sides).contains(roll)));
                assert_eq!(value["total"], rolls.iter().sum::<u64>());
            }
        }
        assert_eq!(covered, TOOLS.iter().map(|tool| tool.id).collect());
    }
}
