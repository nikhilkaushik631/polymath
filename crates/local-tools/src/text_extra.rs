//! Bounded Unicode presentation transforms; no fonts, networking or document mutation.
use crate::{
    Field, FieldKind, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter,
};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const fn choice(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    values: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Choice(values),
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
        category: "Text",
        input_label: "Text",
        input_hint: "Paste text to transform locally",
        fields,
    }
}

pub static TOOLS: &[Tool] = &[
    tool(
        "cursive-text-generator",
        "Cursive Text Generator",
        "Convert ASCII letters to regular or bold Unicode script; other characters stay unchanged. These symbols may render or read aloud differently from ordinary letters.",
        &[choice("weight", "Weight", "Regular", &["Regular", "Bold"])],
    ),
    tool(
        "fancy-text-generator",
        "Fancy Text Generator",
        "Style ASCII text with script, double-struck, Fraktur, monospace or fullwidth Unicode symbols. Unsupported characters remain unchanged; appearance and pronunciation depend on the font and reader.",
        &[choice(
            "style",
            "Style",
            "Double-struck",
            &[
                "Script",
                "Bold script",
                "Double-struck",
                "Fraktur",
                "Monospace",
                "Fullwidth",
            ],
        )],
    ),
    tool(
        "fancy-to-plain-text",
        "Fancy Text to Plain Text",
        "Remove supported mathematical, circled and fullwidth styling, optionally decoding small caps to lowercase. Unicode NFKC also folds ligatures and superscripts; this can change meaning and is not reversible.",
        &[
            choice(
                "mode",
                "Normalization",
                "Supported styles",
                &["Supported styles", "Unicode NFKC"],
            ),
            choice("small_caps", "Decode small caps", "No", &["No", "Yes"]),
        ],
    ),
    tool(
        "small-caps-text",
        "Small Caps Text",
        "Approximate small caps using Unicode letters, preserving Q/q, X/x and unsupported characters. All ASCII letters loses case distinctions; Lowercase only keeps capitals unchanged.",
        &[choice(
            "letters",
            "Letters to transform",
            "All ASCII letters",
            &["All ASCII letters", "Lowercase only"],
        )],
    ),
    tool(
        "upside-down-text",
        "Upside Down Text",
        "Turn lowercase letters and paired punctuation, optionally reversing each line while keeping text clusters together. Other characters stay unchanged; new cluster boundaries can make reversal non-reversible.",
        &[choice(
            "order",
            "Character order",
            "Reverse and turn",
            &["Reverse and turn", "Turn only"],
        )],
    ),
];

const SMALL_CAPS: [char; 26] = [
    'ᴀ', 'ʙ', 'ᴄ', 'ᴅ', 'ᴇ', 'ꜰ', 'ɢ', 'ʜ', 'ɪ', 'ᴊ', 'ᴋ', 'ʟ', 'ᴍ', 'ɴ', 'ᴏ', 'ᴘ', 'q', 'ʀ', 'ꜱ',
    'ᴛ', 'ᴜ', 'ᴠ', 'ᴡ', 'x', 'ʏ', 'ᴢ',
];

fn push(out: &mut String, value: &str) -> Result<(), String> {
    if out.len().saturating_add(value.len()) > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit.".into());
    }
    out.push_str(value);
    Ok(())
}

fn push_char(out: &mut String, value: char) -> Result<(), String> {
    push(out, value.encode_utf8(&mut [0; 4]))
}

fn validate(id: &str, input: &str, params: &Parameters) -> Result<(), String> {
    let selected = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This Unicode text tool is unavailable.")?;
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Use at most 1 MiB across input and options.".into());
    }
    if params
        .keys()
        .any(|key| !selected.fields.iter().any(|field| field.key == key))
    {
        return Err("This Unicode tool does not recognize one of the supplied options.".into());
    }
    for field in selected.fields {
        if let FieldKind::Choice(values) = field.kind
            && !values.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    Ok(())
}

fn styled(ch: char, style: &str) -> char {
    // Unicode's script, Fraktur and double-struck ranges have intentional gaps:
    // those letters already existed in the Letterlike Symbols block.
    let exception = match (style, ch) {
        ("Script", 'B') => Some('ℬ'),
        ("Script", 'E') => Some('ℰ'),
        ("Script", 'F') => Some('ℱ'),
        ("Script", 'H') => Some('ℋ'),
        ("Script", 'I') => Some('ℐ'),
        ("Script", 'L') => Some('ℒ'),
        ("Script", 'M') => Some('ℳ'),
        ("Script", 'R') => Some('ℛ'),
        ("Script", 'e') => Some('ℯ'),
        ("Script", 'g') => Some('ℊ'),
        ("Script", 'o') => Some('ℴ'),
        ("Fraktur", 'C') => Some('ℭ'),
        ("Fraktur", 'H') => Some('ℌ'),
        ("Fraktur", 'I') => Some('ℑ'),
        ("Fraktur", 'R') => Some('ℜ'),
        ("Fraktur", 'Z') => Some('ℨ'),
        ("Double-struck", 'C') => Some('ℂ'),
        ("Double-struck", 'H') => Some('ℍ'),
        ("Double-struck", 'N') => Some('ℕ'),
        ("Double-struck", 'P') => Some('ℙ'),
        ("Double-struck", 'Q') => Some('ℚ'),
        ("Double-struck", 'R') => Some('ℝ'),
        ("Double-struck", 'Z') => Some('ℤ'),
        _ => None,
    };
    if let Some(mapped) = exception {
        return mapped;
    }
    let code = match (style, ch) {
        ("Script", 'A'..='Z') => Some(0x1D49C + ch as u32 - 'A' as u32),
        ("Script", 'a'..='z') => Some(0x1D4B6 + ch as u32 - 'a' as u32),
        ("Bold script", 'A'..='Z') => Some(0x1D4D0 + ch as u32 - 'A' as u32),
        ("Bold script", 'a'..='z') => Some(0x1D4EA + ch as u32 - 'a' as u32),
        ("Fraktur", 'A'..='Z') => Some(0x1D504 + ch as u32 - 'A' as u32),
        ("Fraktur", 'a'..='z') => Some(0x1D51E + ch as u32 - 'a' as u32),
        ("Double-struck", 'A'..='Z') => Some(0x1D538 + ch as u32 - 'A' as u32),
        ("Double-struck", 'a'..='z') => Some(0x1D552 + ch as u32 - 'a' as u32),
        ("Double-struck", '0'..='9') => Some(0x1D7D8 + ch as u32 - '0' as u32),
        ("Monospace", 'A'..='Z') => Some(0x1D670 + ch as u32 - 'A' as u32),
        ("Monospace", 'a'..='z') => Some(0x1D68A + ch as u32 - 'a' as u32),
        ("Monospace", '0'..='9') => Some(0x1D7F6 + ch as u32 - '0' as u32),
        ("Fullwidth", '!'..='~') => Some(ch as u32 + 0xFEE0),
        _ => None,
    };
    code.and_then(char::from_u32).unwrap_or(ch)
}

fn supported_style(ch: char) -> bool {
    matches!(ch as u32, 0x1D400..=0x1D7FF | 0xFF01..=0xFF5E | 0x24B6..=0x24E9 | 0x2460..=0x2473 | 0x24EA | 0x3000)
        || "ℬℰℱℋℐℒℳℛℯℊℴℭℌℑℜℨℂℍℕℙℚℝℤℎ".contains(ch)
}

fn plain(input: &str, params: &Parameters) -> Result<String, String> {
    let mut out = String::new();
    let decode_caps = parameter(params, "small_caps", "No") == "Yes";
    let decode_cap = |ch: char| {
        if decode_caps && !ch.is_ascii() {
            SMALL_CAPS
                .iter()
                .position(|mapped| *mapped == ch)
                .and_then(|index| char::from_u32('a' as u32 + index as u32))
                .unwrap_or(ch)
        } else {
            ch
        }
    };
    if parameter(params, "mode", "Supported styles") == "Unicode NFKC" {
        // Stream normalization so compatibility expansion cannot allocate an
        // unbounded intermediate String before the output limit is enforced.
        for ch in input.chars().map(decode_cap).nfkc() {
            push_char(&mut out, ch)?;
        }
    } else {
        for ch in input.chars().map(decode_cap) {
            if supported_style(ch) {
                for plain in std::iter::once(ch).nfkc() {
                    push_char(&mut out, plain)?;
                }
            } else {
                push_char(&mut out, ch)?;
            }
        }
    }
    Ok(out)
}

fn turned(ch: char) -> char {
    const PAIRS: &[(char, char)] = &[
        ('a', 'ɐ'),
        ('b', 'q'),
        ('c', 'ɔ'),
        ('d', 'p'),
        ('e', 'ǝ'),
        ('f', 'ɟ'),
        ('g', 'ƃ'),
        ('h', 'ɥ'),
        ('i', 'ᴉ'),
        ('j', 'ɾ'),
        ('k', 'ʞ'),
        ('l', 'ꞁ'),
        ('m', 'ɯ'),
        ('n', 'u'),
        ('r', 'ɹ'),
        ('t', 'ʇ'),
        ('v', 'ʌ'),
        ('w', 'ʍ'),
        ('y', 'ʎ'),
        ('!', '¡'),
        ('?', '¿'),
        ('(', ')'),
        ('[', ']'),
        ('{', '}'),
    ];
    for &(a, b) in PAIRS {
        if ch == a {
            return b;
        }
        if ch == b {
            return a;
        }
    }
    ch
}

fn upside_down(input: &str, reverse: bool) -> Result<String, String> {
    let mut out = String::new();
    for segment in input.split_inclusive('\n') {
        let (line, ending) = if let Some(line) = segment.strip_suffix("\r\n") {
            (line, "\r\n")
        } else if let Some(line) = segment.strip_suffix('\n') {
            (line, "\n")
        } else {
            (segment, "")
        };
        // Bare CR is not a supported line ending and must not move into a LF
        // boundary, accidentally forming CRLF and altering line structure.
        if line.contains('\r') {
            return Err(
                "Use LF or CRLF line endings; bare carriage returns are not supported.".into(),
            );
        }
        let mut append = |grapheme: &str| -> Result<(), String> {
            for ch in grapheme.chars() {
                push_char(&mut out, turned(ch))?;
            }
            Ok(())
        };
        if reverse {
            for grapheme in line.graphemes(true).rev() {
                append(grapheme)?;
            }
        } else {
            for grapheme in line.graphemes(true) {
                append(grapheme)?;
            }
        }
        push(&mut out, ending)?;
    }
    Ok(out)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    validate(id, input, params)?;
    if id == "fancy-to-plain-text" {
        return plain(input, params).map(Output::text);
    }
    if id == "upside-down-text" {
        return upside_down(
            input,
            parameter(params, "order", "Reverse and turn") == "Reverse and turn",
        )
        .map(Output::text);
    }
    let style = if id == "cursive-text-generator" {
        if parameter(params, "weight", "Regular") == "Bold" {
            "Bold script"
        } else {
            "Script"
        }
    } else {
        parameter(params, "style", "Double-struck")
    };
    let all_caps = parameter(params, "letters", "All ASCII letters") == "All ASCII letters";
    let mut out = String::new();
    for ch in input.chars() {
        let mapped = if id == "small-caps-text" {
            if (ch.is_ascii_lowercase() || (all_caps && ch.is_ascii_uppercase()))
                && !matches!(ch, 'Q' | 'q' | 'X' | 'x')
            {
                SMALL_CAPS[(ch.to_ascii_lowercase() as u8 - b'a') as usize]
            } else {
                ch
            }
        } else {
            styled(ch, style)
        };
        push_char(&mut out, mapped)?;
    }
    Ok(Output::text(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeSet;

    fn options(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }
    fn result(id: &str, input: &str, values: &[(&str, &str)]) -> String {
        run(id, input, &options(values))
            .expect("Unicode transformation")
            .text
    }

    #[test]
    fn catalogue_examples_cover_exactly_this_module() {
        let document: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-text-extra.json"
        ))
        .expect("fixture JSON");
        let mut covered = BTreeSet::new();
        for case in document["cases"].as_array().expect("cases") {
            let id = case["id"].as_str().expect("id");
            covered.insert(id);
            let params = serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let actual = crate::run(id, case["input"].as_str().expect("input"), &params)
                .expect("fixture result");
            assert_eq!(
                actual.text,
                case["expected"].as_str().expect("expected"),
                "{id}"
            );
            assert_eq!(actual.extension, "txt");
        }
        assert_eq!(covered, TOOLS.iter().map(|tool| tool.id).collect());
    }

    #[test]
    fn every_ascii_style_round_trips_without_unassigned_gap_characters() {
        let input =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!? é中👩‍💻e\u{301}";
        for style in [
            "Script",
            "Bold script",
            "Double-struck",
            "Fraktur",
            "Monospace",
            "Fullwidth",
        ] {
            let output = result("fancy-text-generator", input, &[("style", style)]);
            assert_eq!(
                result("fancy-to-plain-text", &output, &[]),
                input,
                "{style}"
            );
            assert!(output.contains("é中👩‍💻"));
        }
        assert_eq!(
            result("cursive-text-generator", "BEFHILMRego", &[]),
            "ℬℰℱℋℐℒℳℛℯℊℴ"
        );
        assert_eq!(result("fancy-text-generator", "CHNPQRZ", &[]), "ℂℍℕℙℚℝℤ");
        assert_eq!(
            result("fancy-text-generator", "CHIRZ", &[("style", "Fraktur")]),
            "ℭℌℑℜℨ"
        );
    }

    #[test]
    fn normalization_is_explicit_and_small_caps_decoding_is_opt_in() {
        assert_eq!(result("fancy-to-plain-text", "⑩⑳", &[]), "1020");
        let input = "ﬃ²① ℬ𝐀ℎ Ａ\u{3000}e\u{301} ᴀé中";
        assert_eq!(
            result("fancy-to-plain-text", input, &[]),
            "ﬃ²1 BAh A e\u{301} ᴀé中"
        );
        assert_eq!(
            result("fancy-to-plain-text", input, &[("mode", "Unicode NFKC")]),
            "ffi21 BAh A é ᴀé中"
        );
        assert_eq!(
            result("fancy-to-plain-text", "ᴀʙ Qx", &[("small_caps", "Yes")]),
            "ab Qx"
        );
        assert_eq!(result("small-caps-text", "AbQqXxé中", &[]), "ᴀʙQqXxé中");
        assert_eq!(
            result(
                "small-caps-text",
                "AbQqXxé中",
                &[("letters", "Lowercase only")]
            ),
            "AʙQqXxé中"
        );
    }

    #[test]
    fn turned_text_preserves_clusters_line_endings_and_unsupported_text() {
        let input = "ab 👩‍💻a\u{301}\r\n(c)?\né中A1";
        let output = result("upside-down-text", input, &[]);
        assert_eq!(output, "ɐ\u{301}👩‍💻 qɐ\r\n¿(ɔ)\n1A中é");
        assert_eq!(result("upside-down-text", &output, &[]), input);
        assert_eq!(
            result("upside-down-text", "ab\n", &[("order", "Turn only")]),
            "ɐq\n"
        );
        assert_eq!(result("upside-down-text", "\r\n\n", &[]), "\r\n\n");
        assert!(run("upside-down-text", "a\rb", &Parameters::new()).is_err());
        // A leading standalone mark can attach to its new preceding character.
        // Preserve every scalar, but do not promise a reversible resegmentation.
        let leading = result("upside-down-text", "\u{301}a", &[]);
        assert_eq!(leading, "ɐ\u{301}");
        assert_eq!(result("upside-down-text", &leading, &[]), "a\u{301}");
    }

    #[test]
    fn errors_and_expansions_are_bounded() {
        assert!(run("unknown", "", &Parameters::new()).is_err());
        assert!(run("small-caps-text", "a", &options(&[("letters", "unknown")])).is_err());
        assert!(run("small-caps-text", "a", &options(&[("style", "Script")])).is_err());
        assert!(
            run(
                "fancy-text-generator",
                &"a".repeat(MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
        // U+FDFA expands to a long Arabic compatibility phrase under NFKC.
        assert!(
            run(
                "fancy-to-plain-text",
                &"ﷺ".repeat(200_000),
                &options(&[("mode", "Unicode NFKC")])
            )
            .is_err()
        );
        assert_eq!(result("cursive-text-generator", "", &[]), "");
        let mut full = "a".repeat(MAX_OUTPUT_BYTES);
        assert!(push(&mut full, "b").is_err());
        assert_eq!(full.len(), MAX_OUTPUT_BYTES);
    }
}
