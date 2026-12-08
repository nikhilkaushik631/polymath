//! Exact local IP representations/range arithmetic and text-only branch names.
use crate::{Field, FieldKind, MAX_INPUT_BYTES, Output, Parameters, Tool, parameter};
use serde_json::json;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const FULL_IPV6_COUNT: &str = "340282366920938463463374607431768211456";
const PREFIXES: &[&str] = &[
    "feature", "fix", "chore", "docs", "refactor", "test", "None",
];
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "ip-range-to-cidr",
        name: "IP Range to CIDR",
        category: "Developer",
        description: "Cover an inclusive IPv4 or IPv6 range with the smallest ascending list of CIDR blocks. No addresses are enumerated or contacted.",
        input_label: "",
        input_hint: "",
        fields: &[
            Field {
                key: "start",
                label: "First IP address (inclusive)",
                default: "192.0.2.1",
                kind: FieldKind::Text,
            },
            Field {
                key: "end",
                label: "Last IP address (inclusive)",
                default: "192.0.2.6",
                kind: FieldKind::Text,
            },
        ],
    },
    Tool {
        id: "cidr-splitter",
        name: "Subnet Splitter",
        category: "Developer",
        description: "Split a canonical network into equal-sized child networks, up to 4,096 results. Host bits must already be zero.",
        input_label: "IPv4 or IPv6 network",
        input_hint: "192.0.2.0/24 or 2001:db8::/32",
        fields: &[Field {
            key: "prefix",
            label: "Child prefix length",
            default: "26",
            kind: FieldKind::Number,
        }],
    },
    Tool {
        id: "ipv6-calculator",
        name: "IPv6 Inspector",
        category: "Developer",
        description: "Inspect compressed, expanded, integer and reverse-DNS representations of an IPv6 address. No DNS lookup or routing inference.",
        input_label: "IPv6 address",
        input_hint: "2001:db8::1",
        fields: &[],
    },
    Tool {
        id: "git-branch-name",
        name: "Git Branch Name Generator",
        category: "Developer",
        description: "Turn an ASCII title into a lowercase branch name, up to 128 bytes. Produces text only; never creates or renames a branch.",
        input_label: "Branch title (ASCII)",
        input_hint: "Fix reader zoom!",
        fields: &[Field {
            key: "prefix",
            label: "Branch prefix",
            default: "feature",
            kind: FieldKind::Choice(PREFIXES),
        }],
    },
];

fn ip(input: &str) -> Result<(u32, u128), String> {
    if input.len() > 128 {
        return Err("An IP address must fit within 128 bytes.".into());
    }
    match input.trim().parse::<IpAddr>() {
        Ok(IpAddr::V4(value)) => Ok((32, u128::from(u32::from(value)))),
        Ok(IpAddr::V6(value)) => Ok((128, u128::from(value))),
        Err(_) => Err(
            "Enter an IPv4 or IPv6 address without a hostname, port, zone ID or CIDR suffix."
                .into(),
        ),
    }
}
// Use hexadecimal compression even for mapped addresses; embedded IPv4 is reported separately.
fn compressed(address: Ipv6Addr) -> String {
    let segments = address.segments();
    let (mut best_start, mut best_length) = (0, 0);
    let mut index = 0;
    while index < segments.len() {
        if segments[index] != 0 {
            index += 1;
            continue;
        }
        let start = index;
        while index < segments.len() && segments[index] == 0 {
            index += 1;
        }
        if index - start > best_length {
            best_start = start;
            best_length = index - start;
        }
    }
    let parts: Vec<_> = segments.iter().map(|value| format!("{value:x}")).collect();
    if best_length < 2 {
        return parts.join(":");
    }
    format!(
        "{}::{}",
        parts[..best_start].join(":"),
        parts[best_start + best_length..].join(":")
    )
}
fn address(bits: u32, value: u128) -> Result<String, String> {
    match bits {
        32 => Ok(
            Ipv4Addr::from(u32::try_from(value).map_err(|_| "IPv4 arithmetic overflow.")?)
                .to_string(),
        ),
        128 => Ok(compressed(Ipv6Addr::from(value))),
        _ => Err("Unsupported IP family.".into()),
    }
}
fn prefix(input: &str, bits: u32) -> Result<u32, String> {
    if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("Prefix length must contain decimal digits only.".into());
    }
    let value: u32 = input
        .parse()
        .map_err(|_| "Prefix length is out of range.")?;
    if value > bits {
        return Err(format!(
            "Prefix length must be within 0–{bits} for this IP family."
        ));
    }
    Ok(value)
}
fn range_cover(bits: u32, first: u128, last: u128) -> Result<Vec<String>, String> {
    if first > last {
        return Err("The first address must not follow the last address.".into());
    }
    let mut current = first;
    let mut blocks = Vec::new();
    loop {
        if blocks.len() == 256 {
            return Err("The range requires more than 256 CIDR blocks.".into());
        }
        let remaining_minus_one = last
            .checked_sub(current)
            .ok_or("Invalid range arithmetic.")?;
        let remaining_power = match remaining_minus_one.checked_add(1) {
            Some(count) => 127 - count.leading_zeros(),
            None => 128,
        };
        let host_bits = current.trailing_zeros().min(bits).min(remaining_power);
        blocks.push(format!("{}/{}", address(bits, current)?, bits - host_bits));
        if host_bits == 128 {
            break;
        }
        let block_last = current
            .checked_add((1_u128 << host_bits) - 1)
            .ok_or("CIDR endpoint overflow.")?;
        if block_last == last {
            break;
        }
        current = block_last.checked_add(1).ok_or("CIDR endpoint overflow.")?;
    }
    Ok(blocks)
}
fn range(params: &Parameters) -> Result<Output, String> {
    let (bits, first) = ip(parameter(params, "start", "192.0.2.1"))?;
    let (end_bits, last) = ip(parameter(params, "end", "192.0.2.6"))?;
    if bits != end_bits {
        return Err("Both range endpoints must use the same IP family.".into());
    }
    if first > last {
        return Err("The first address must not follow the last address.".into());
    }
    let count = (last - first)
        .checked_add(1)
        .map(|value| value.to_string())
        .unwrap_or_else(|| FULL_IPV6_COUNT.to_owned());
    let blocks = range_cover(bits, first, last)?;
    Output::json(
        &json!({"family":if bits==32 {"IPv4"} else {"IPv6"},"start":address(bits,first)?,"end":address(bits,last)?,"address_count":count,"cidrs":blocks}),
    )
}
fn split(input: &str, params: &Parameters) -> Result<Output, String> {
    let (base, parent) = input
        .trim()
        .split_once('/')
        .ok_or("Enter a network address followed by /prefix.")?;
    let (bits, base) = ip(base)?;
    let parent = prefix(parent, bits)?;
    let child = prefix(parameter(params, "prefix", "26"), bits)?;
    if child < parent {
        return Err("The child prefix must be at least the parent prefix.".into());
    }
    let host_bits = bits - parent;
    let mask = if host_bits == 128 {
        0
    } else {
        u128::MAX << host_bits
    };
    if base & mask != base {
        return Err("Host bits must be zero; enter the canonical network address.".into());
    }
    let growth = child - parent;
    if growth > 12 {
        return Err(
            "Splitting would exceed 4,096 child networks; use a smaller child prefix.".into(),
        );
    }
    let count = 1_usize << growth;
    let child_host_bits = bits - child;
    let mut children = Vec::with_capacity(count);
    // IPv6 /0 is the only network with 2^128 addresses; it has no finite u128 stride.
    if child_host_bits == 128 {
        children.push("::/0".to_owned());
    } else {
        let stride = 1_u128 << child_host_bits;
        for index in 0..count {
            let offset = (index as u128)
                .checked_mul(stride)
                .ok_or("Child network offset overflow.")?;
            let value = base
                .checked_add(offset)
                .ok_or("Child network address overflow.")?;
            children.push(format!("{}/{child}", address(bits, value)?));
        }
    }
    Output::json(&json!(children))
}
fn inspect(input: &str) -> Result<Output, String> {
    let (bits, value) = ip(input)?;
    if bits != 128 {
        return Err("Enter an IPv6 address; bare IPv4 input is unsupported.".into());
    }
    let address = Ipv6Addr::from(value);
    let hexadecimal = format!("{value:032x}");
    let reverse = format!(
        "{}.ip6.arpa",
        hexadecimal
            .chars()
            .rev()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(".")
    );
    let expanded = address
        .segments()
        .iter()
        .map(|value| format!("{value:04x}"))
        .collect::<Vec<_>>()
        .join(":");
    Output::json(
        &json!({"compressed":compressed(address),"expanded":expanded,"decimal":value.to_string(),"hexadecimal":hexadecimal,"reverse_dns":reverse,"mapped_ipv4":address.to_ipv4_mapped().map(|ip| ip.to_string())}),
    )
}
fn branch(input: &str, params: &Parameters) -> Result<Output, String> {
    if !input.is_ascii() {
        return Err(
            "Use an ASCII title; non-ASCII text is not transliterated or discarded.".into(),
        );
    }
    let prefix = parameter(params, "prefix", "feature");
    if !PREFIXES.contains(&prefix) {
        return Err("Choose a supported branch prefix.".into());
    }
    let prefix_length = if prefix == "None" {
        0
    } else {
        prefix.len() + 1
    };
    let mut slug = String::new();
    let mut separator = false;
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(char::from(byte.to_ascii_lowercase()));
            if prefix_length + slug.len() > 128 {
                return Err(
                    "The generated branch name would exceed 128 bytes; shorten the title.".into(),
                );
            }
            separator = false;
        } else {
            separator = true;
        }
    }
    if slug.is_empty() {
        return Err("The title must contain at least one ASCII letter or digit.".into());
    }
    Ok(Output::text(if prefix == "None" {
        slug
    } else {
        format!("{prefix}/{slug}")
    }))
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This network/text utility is unavailable.")?;
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|field| field.key == key)
            .ok_or("Unknown tool option.")?;
        if value.len() > 4096 {
            return Err("Each option must fit within 4 KiB.".into());
        }
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err(format!("Choose a valid {}.", field.label));
        }
    }
    match id {
        "ip-range-to-cidr" => {
            if !input.is_empty() {
                return Err("Enter addresses in the first/last address fields; this tool does not accept separate input text.".into());
            }
            range(params)
        }
        "cidr-splitter" => split(input, params),
        "ipv6-calculator" => inspect(input),
        "git-branch-name" => branch(input, params),
        _ => Err("This tool is unavailable.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn result(id: &str, input: &str, options: &[(&str, &str)]) -> Value {
        serde_json::from_str(&run(id, input, &params(options)).expect("valid input").text)
            .expect("JSON output")
    }
    #[test]
    fn shared_network_fixtures_match_public_output() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-network-extra.json"
        ))
        .expect("fixture JSON");
        for case in fixture["cases"].as_array().expect("cases") {
            let options: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("options");
            let output = crate::run(
                case["id"].as_str().expect("id"),
                case["input"].as_str().expect("input"),
                &options,
            )
            .expect("valid fixture");
            assert_eq!(
                output.extension,
                case["expectedExtension"].as_str().expect("extension")
            );
            if let Some(expected) = case.get("expectedJson") {
                assert_eq!(
                    &serde_json::from_str::<Value>(&output.text).expect("JSON"),
                    expected
                );
            }
            if let Some(expected) = case.get("expectedEquals") {
                assert_eq!(output.text, expected.as_str().expect("text"));
            }
        }
    }
    #[test]
    fn range_endpoints_and_entire_domains_are_exact() {
        assert_eq!(
            range_cover(32, 0, u32::MAX.into()).expect("v4 full"),
            ["0.0.0.0/0"]
        );
        assert_eq!(range_cover(128, 0, u128::MAX).expect("v6 full"), ["::/0"]);
        assert_eq!(
            range_cover(128, u128::MAX, u128::MAX).expect("last"),
            ["ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff/128"]
        );
        let full = result(
            "ip-range-to-cidr",
            "",
            &[
                ("start", "::"),
                ("end", "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"),
            ],
        );
        assert_eq!(full["address_count"], FULL_IPV6_COUNT);
        let v4 = result(
            "ip-range-to-cidr",
            "",
            &[("start", "0.0.0.0"), ("end", "255.255.255.255")],
        );
        assert_eq!(v4["address_count"], "4294967296");
        assert!(
            run(
                "ip-range-to-cidr",
                "",
                &params(&[("start", "::1"), ("end", "192.0.2.1")])
            )
            .is_err()
        );
        assert!(
            run(
                "ip-range-to-cidr",
                "",
                &params(&[("start", "::2"), ("end", "::1")])
            )
            .is_err()
        );
        assert!(
            range_cover(128, 1, u128::MAX - 1)
                .expect("worst bounded range")
                .len()
                <= 256
        );
    }
    #[test]
    fn small_range_blocks_have_no_overlap_gaps_or_unmerged_siblings() {
        for first in 0_u128..64 {
            for last in first..128 {
                let blocks = range_cover(32, first, last).expect("range");
                let mut cursor = first;
                let mut previous = None;
                for block in blocks {
                    let (base, p) = block.split_once('/').expect("CIDR");
                    let (_, base) = ip(base).expect("IP");
                    let p = prefix(p, 32).expect("prefix");
                    let size = 1_u128 << (32 - p);
                    assert_eq!(base, cursor);
                    assert_eq!(base % size, 0);
                    if let Some((prev_base, prev_size)) = previous {
                        assert!(
                            !(prev_size == size && prev_base % (size * 2) == 0),
                            "adjacent sibling blocks should merge"
                        );
                    }
                    cursor += size;
                    previous = Some((base, size));
                }
                assert_eq!(cursor, last + 1);
            }
        }
    }
    #[test]
    fn splitter_handles_zero_prefix_endpoints_and_child_count_before_allocation() {
        assert_eq!(
            result("cidr-splitter", "::/0", &[("prefix", "0")]),
            json!(["::/0"])
        );
        assert_eq!(
            result("cidr-splitter", "0.0.0.0/0", &[("prefix", "0")]),
            json!(["0.0.0.0/0"])
        );
        assert_eq!(
            result("cidr-splitter", "255.255.255.255/32", &[("prefix", "32")]),
            json!(["255.255.255.255/32"])
        );
        assert_eq!(
            result(
                "cidr-splitter",
                "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff/128",
                &[("prefix", "128")]
            ),
            json!(["ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff/128"])
        );
        let children = result("cidr-splitter", "::/0", &[("prefix", "12")]);
        let children = children.as_array().expect("children");
        assert_eq!(children.len(), 4096);
        assert_eq!(children[0], "::/12");
        assert_eq!(children[4095], "fff0::/12");
        assert!(run("cidr-splitter", "::/0", &params(&[("prefix", "13")])).is_err());
        for (network, p) in [
            ("192.0.2.1/24", "26"),
            ("2001:db8::1/64", "66"),
            ("192.0.2.0/24", "23"),
            ("::/0", "129"),
            ("0.0.0.0/0", "33"),
            ("::/64", "+65"),
        ] {
            assert!(run("cidr-splitter", network, &params(&[("prefix", p)])).is_err());
        }
    }
    #[test]
    fn ipv6_compression_mapping_reverse_dns_and_invalid_inputs() {
        assert_eq!(compressed(Ipv6Addr::UNSPECIFIED), "::");
        assert_eq!(
            compressed("2001:0:0:1:0:0:1:1".parse().expect("v6")),
            "2001::1:0:0:1:1"
        );
        assert_eq!(
            compressed("2001:db8:0:1:2:3:4:5".parse().expect("v6")),
            "2001:db8:0:1:2:3:4:5"
        );
        assert!(result("ipv6-calculator", "::1", &[])["mapped_ipv4"].is_null());
        assert!(result("ipv6-calculator", "::192.0.2.1", &[])["mapped_ipv4"].is_null());
        assert_eq!(
            result("ipv6-calculator", "::ffff:192.0.2.1", &[])["mapped_ipv4"],
            "192.0.2.1"
        );
        let maximum = result(
            "ipv6-calculator",
            "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
            &[],
        );
        assert_eq!(maximum["decimal"], u128::MAX.to_string());
        assert_eq!(
            maximum["reverse_dns"],
            format!("{}.ip6.arpa", vec!["f"; 32].join("."))
        );
        for input in [
            "192.0.2.1",
            "fe80::1%en0",
            "[::1]:80",
            "::1/128",
            "example.com",
            "",
        ] {
            assert!(run("ipv6-calculator", input, &Parameters::new()).is_err());
        }
    }
    #[test]
    fn branch_generation_preserves_contract_and_rejects_invalid_or_long_names() {
        assert_eq!(
            run(
                "git-branch-name",
                " --Fix..reader@{Zoom}.lock\\test\nagain-- ",
                &params(&[("prefix", "None")])
            )
            .expect("slug")
            .text,
            "fix-reader-zoom-lock-test-again"
        );
        for input in ["", "...---@@@", "é", "日本語", "a🌍"] {
            assert!(run("git-branch-name", input, &Parameters::new()).is_err());
        }
        let exact = "a".repeat(128);
        assert_eq!(
            run("git-branch-name", &exact, &params(&[("prefix", "None")]))
                .expect("128")
                .text,
            exact
        );
        assert!(
            run(
                "git-branch-name",
                &"a".repeat(129),
                &params(&[("prefix", "None")])
            )
            .is_err()
        );
        assert_eq!(
            run("git-branch-name", &"a".repeat(120), &Parameters::new())
                .expect("prefix boundary")
                .text
                .len(),
            128
        );
        assert!(run("git-branch-name", &"a".repeat(121), &Parameters::new()).is_err());
        assert!(run("git-branch-name", "valid", &params(&[("prefix", "../bad")])).is_err());
        assert!(run("ipv6-calculator", "::1", &params(&[("unknown", "x")])).is_err());
        assert!(
            run(
                "git-branch-name",
                &"a".repeat(MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
    }
}
