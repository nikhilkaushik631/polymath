//! Registered source-candidate text codecs; core/native acceptance pending.
//! No files, network, evaluation or additional dependencies.
use crate::{Field, FieldKind, MAX_INPUT_BYTES, Output, Parameters, Tool, parameter};

const MAX_CODEC_INPUT_BYTES: usize = 64 * 1024;
const MAX_CODEC_OUTPUT_BYTES: usize = 1024 * 1024;
const DIRECTIONS: &[Field] = &[Field {
    key: "direction",
    label: "Direction",
    default: "Encode",
    kind: FieldKind::Choice(&["Encode", "Decode"]),
}];

const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    input_label: &'static str,
    input_hint: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        description,
        category: "Developer",
        input_label,
        input_hint,
        fields,
    }
}

pub static TOOLS: &[Tool] = &[
    tool(
        "ascii-converter",
        "ASCII Code Converter",
        "Convert 7-bit ASCII text to decimal codes or back. Codes use spaces; non-ASCII text is rejected. Input limit: 64 KiB.",
        "ASCII text or decimal codes",
        "Hi! or 72 105 33",
        DIRECTIONS,
    ),
    tool(
        "binary-converter",
        "Binary Text Converter",
        "Convert text to UTF-8 bytes written as eight binary digits, separated by spaces. Decoding requires valid UTF-8. Input limit: 64 KiB.",
        "Text or binary UTF-8 bytes",
        "é or 11000011 10101001",
        DIRECTIONS,
    ),
    tool(
        "octal-converter",
        "Octal Text Converter",
        "Convert text to UTF-8 bytes written as three octal digits, separated by spaces. Decoding requires valid UTF-8. Input limit: 64 KiB.",
        "Text or octal UTF-8 bytes",
        "é or 303 251",
        DIRECTIONS,
    ),
    tool(
        "unicode-converter",
        "Unicode Escape Converter",
        "Convert text to four-digit UTF-16 escapes or decode escapes within literal text. Emoji use surrogate pairs; unknown or incomplete escapes are rejected. Input limit: 64 KiB.",
        "Text or Unicode escapes (without enclosing quotes)",
        r"A🌍 or \u0041\ud83c\udf0d",
        DIRECTIONS,
    ),
    tool(
        "morse-code",
        "Morse Code Translator",
        "Translate A–Z and 0–9 using spaces between letters and / between words. Decoded text is uppercase; repeated whitespace collapses. Punctuation and audio are unsupported. Input limit: 64 KiB.",
        "Letters and digits, or Morse code",
        "SOS 123 or ... --- ... / .---- ..--- ...--",
        DIRECTIONS,
    ),
    tool(
        "rot13",
        "ROT13",
        "Rotate ASCII letters by 13, preserving other characters. Apply twice to restore the original. This is not encryption. Input limit: 64 KiB.",
        "Text",
        "Hello, 世界!",
        &[],
    ),
];

#[derive(Default)]
struct BoundedText(String);

impl BoundedText {
    fn push(&mut self, value: &str) -> Result<(), String> {
        if self.0.len().saturating_add(value.len()) > MAX_CODEC_OUTPUT_BYTES {
            return Err("Result exceeds the 1 MiB codec output limit.".into());
        }
        self.0.push_str(value);
        Ok(())
    }

    fn character(&mut self, value: char) -> Result<(), String> {
        self.push(value.encode_utf8(&mut [0; 4]))
    }
}

fn encode_bytes(id: &str, input: &str) -> Result<String, String> {
    if id == "ascii-converter" && !input.is_ascii() {
        return Err("ASCII encoding accepts only characters with codes 0–127. Use UTF-8 binary or octal for other text.".into());
    }
    let mut result = BoundedText::default();
    for (index, byte) in input.bytes().enumerate() {
        if index != 0 {
            result.push(" ")?;
        }
        let token = match id {
            "ascii-converter" => byte.to_string(),
            "binary-converter" => format!("{byte:08b}"),
            "octal-converter" => format!("{byte:03o}"),
            _ => return Err("Unknown byte codec.".into()),
        };
        result.push(&token)?;
    }
    Ok(result.0)
}

fn decode_bytes(id: &str, input: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    for token in input.split_ascii_whitespace() {
        let (radix, valid) = match id {
            "ascii-converter" => (
                10,
                (1..=3).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_digit()),
            ),
            "binary-converter" => (
                2,
                token.len() == 8 && token.bytes().all(|b| matches!(b, b'0' | b'1')),
            ),
            "octal-converter" => (
                8,
                token.len() == 3 && token.bytes().all(|b| matches!(b, b'0'..=b'7')),
            ),
            _ => return Err("Unknown byte codec.".into()),
        };
        if !valid {
            return Err(match id {
                "ascii-converter" => {
                    "Use decimal codes of 1–3 ASCII digits, separated by ASCII whitespace."
                }
                "binary-converter" => {
                    "Use exactly eight binary digits per byte, separated by ASCII whitespace."
                }
                _ => "Use exactly three octal digits per byte, separated by ASCII whitespace.",
            }
            .into());
        }
        let byte = u8::from_str_radix(token, radix)
            .map_err(|_| "Each encoded byte must be in the range 0–255.".to_owned())?;
        if id == "ascii-converter" && byte > 127 {
            return Err("ASCII codes must be in the range 0–127.".into());
        }
        if bytes.len() >= MAX_CODEC_OUTPUT_BYTES {
            return Err("Result exceeds the 1 MiB codec output limit.".into());
        }
        bytes.push(byte);
    }
    String::from_utf8(bytes).map_err(|_| "Encoded bytes do not form valid UTF-8 text.".into())
}

fn encode_unicode(input: &str) -> Result<String, String> {
    let mut result = BoundedText::default();
    for unit in input.encode_utf16() {
        result.push(&format!("\\u{unit:04x}"))?;
    }
    Ok(result.0)
}

fn hex_unit(chars: &mut std::str::Chars<'_>) -> Result<u16, String> {
    let mut unit = 0_u16;
    for _ in 0..4 {
        let next = chars
            .next()
            .ok_or("Unicode escapes need exactly four hexadecimal digits.")?;
        if !next.is_ascii_hexdigit() {
            return Err("Unicode escapes need exactly four ASCII hexadecimal digits.".into());
        }
        let digit = next.to_digit(16).ok_or("Invalid hexadecimal digit.")?;
        unit = unit * 16 + digit as u16;
    }
    Ok(unit)
}

fn decode_unicode(input: &str) -> Result<String, String> {
    let mut chars = input.chars();
    let mut result = BoundedText::default();
    while let Some(value) = chars.next() {
        if value != '\\' {
            result.character(value)?;
            continue;
        }
        let escaped = match chars.next().ok_or("A trailing backslash is not a complete escape.")? {
            '\\' => '\\',
            '"' => '"',
            '/' => '/',
            'b' => '\u{0008}',
            'f' => '\u{000c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let first = hex_unit(&mut chars)?;
                let scalar = match first {
                    0xd800..=0xdbff => {
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err("A high surrogate must be followed immediately by a low-surrogate Unicode escape.".into());
                        }
                        let low = hex_unit(&mut chars)?;
                        if !(0xdc00..=0xdfff).contains(&low) {
                            return Err("A high surrogate must be followed by a low surrogate.".into());
                        }
                        0x10000 + ((u32::from(first) - 0xd800) << 10) + u32::from(low) - 0xdc00
                    }
                    0xdc00..=0xdfff => return Err("A low surrogate requires a preceding high surrogate.".into()),
                    _ => u32::from(first),
                };
                char::from_u32(scalar).ok_or("Escape is outside the Unicode scalar range.")?
            }
            _ => return Err("Unknown escape. Use four-digit \\uXXXX escapes or standard backslash, quote, slash, b, f, n, r and t escapes.".into()),
        };
        result.character(escaped)?;
    }
    Ok(result.0)
}

const MORSE: &[(char, &str)] = &[
    ('A', ".-"),
    ('B', "-..."),
    ('C', "-.-."),
    ('D', "-.."),
    ('E', "."),
    ('F', "..-."),
    ('G', "--."),
    ('H', "...."),
    ('I', ".."),
    ('J', ".---"),
    ('K', "-.-"),
    ('L', ".-.."),
    ('M', "--"),
    ('N', "-."),
    ('O', "---"),
    ('P', ".--."),
    ('Q', "--.-"),
    ('R', ".-."),
    ('S', "..."),
    ('T', "-"),
    ('U', "..-"),
    ('V', "...-"),
    ('W', ".--"),
    ('X', "-..-"),
    ('Y', "-.--"),
    ('Z', "--.."),
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
];

fn encode_morse(input: &str) -> Result<String, String> {
    let mut result = BoundedText::default();
    for (word_index, word) in input.split_ascii_whitespace().enumerate() {
        if word_index != 0 {
            result.push(" / ")?;
        }
        for (letter_index, letter) in word.chars().enumerate() {
            let (_, code) = MORSE.iter().find(|(key, _)| *key == letter.to_ascii_uppercase())
                .ok_or("Morse encoding supports only ASCII letters A–Z, digits 0–9 and ASCII whitespace.")?;
            if letter_index != 0 {
                result.push(" ")?;
            }
            result.push(code)?;
        }
    }
    Ok(result.0)
}

fn decode_morse(input: &str) -> Result<String, String> {
    let mut result = BoundedText::default();
    let mut after_separator = false;
    for token in input.split_ascii_whitespace() {
        if token == "/" {
            if result.0.is_empty() || after_separator {
                return Err("Place one / between Morse words, with spaces on either side.".into());
            }
            result.push(" ")?;
            after_separator = true;
        } else {
            let (letter, _) = MORSE.iter().find(|(_, code)| *code == token)
                .ok_or("Unknown Morse letter. Use dots and dashes separated by spaces, with / between words.")?;
            result.character(*letter)?;
            after_separator = false;
        }
    }
    if after_separator {
        return Err("A Morse word separator must be followed by a letter or digit.".into());
    }
    Ok(result.0)
}

fn rot13(input: &str) -> Result<String, String> {
    let mut result = BoundedText::default();
    for value in input.chars() {
        let rotated = match value {
            'A'..='Z' => char::from(b'A' + (value as u8 - b'A' + 13) % 26),
            'a'..='z' => char::from(b'a' + (value as u8 - b'a' + 13) % 26),
            _ => value,
        };
        result.character(rotated)?;
    }
    Ok(result.0)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("Unknown text codec.")?;
    if params
        .keys()
        .any(|key| !tool.fields.iter().any(|field| field.key == key))
    {
        return Err("This text codec does not recognize one of the supplied options.".into());
    }
    if input.len() > MAX_CODEC_INPUT_BYTES || params.values().any(|value| value.len() > 64) {
        return Err("Use at most 64 KiB of input and 64 bytes per option.".into());
    }
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Combined input and options exceed the shared 1 MiB limit.".into());
    }
    let encode = match parameter(params, "direction", "Encode") {
        "Encode" => true,
        "Decode" => false,
        _ => return Err("Choose Encode or Decode.".into()),
    };
    let text = match id {
        "ascii-converter" | "binary-converter" | "octal-converter" => {
            if encode {
                encode_bytes(id, input)?
            } else {
                decode_bytes(id, input)?
            }
        }
        "unicode-converter" => {
            if encode {
                encode_unicode(input)?
            } else {
                decode_unicode(input)?
            }
        }
        "morse-code" => {
            if encode {
                encode_morse(input)?
            } else {
                decode_morse(input)?
            }
        }
        "rot13" => rot13(input)?,
        _ => return Err("Unknown text codec.".into()),
    };
    Ok(Output::text(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(id: &str, input: &str, direction: &str) -> Result<String, String> {
        let params = if id == "rot13" {
            Parameters::new()
        } else {
            Parameters::from([("direction".into(), direction.into())])
        };
        run(id, input, &params).map(|output| output.text)
    }

    #[test]
    fn text_codecs_shared_golden_fixtures_match_exact_bytes() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-text-codecs.json"
        ))
        .expect("valid fixture JSON");
        let mut ids = std::collections::BTreeSet::new();
        for case in fixtures["cases"].as_array().expect("fixture cases") {
            let id = case["id"].as_str().expect("ID");
            let params = serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let actual =
                run(id, case["input"].as_str().expect("input"), &params).expect("valid fixture");
            assert_eq!(
                actual.text,
                case["expected"].as_str().expect("expected"),
                "{id}"
            );
            assert_eq!(actual.extension, "txt");
            ids.insert(id);
        }
        assert_eq!(ids.len(), TOOLS.len());
    }

    #[test]
    fn text_codecs_ascii_roundtrip_covers_all_seven_bit_values() {
        let input: String = (0..=127).map(char::from).collect();
        let encoded = result("ascii-converter", &input, "Encode").expect("encode");
        assert_eq!(encoded.split(' ').count(), 128);
        assert_eq!(
            result("ascii-converter", &encoded, "Decode").expect("decode"),
            input
        );
        for bad in ["é", "世界", "🌍", "\u{80}"] {
            assert!(result("ascii-converter", bad, "Encode").is_err());
        }
        for bad in [
            "128",
            "256",
            "-1",
            "+65",
            "0065",
            "0x41",
            "65,66",
            "６５",
            "65\u{a0}66",
        ] {
            assert!(result("ascii-converter", bad, "Decode").is_err(), "{bad}");
        }
    }

    #[test]
    fn text_codecs_unicode_roundtrips_preserve_boundaries_and_combining_text() {
        let input = "\0\u{7f}\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff} e\u{301}🌍\r\n";
        for id in ["binary-converter", "octal-converter", "unicode-converter"] {
            let encoded = result(id, input, "Encode").expect("encode");
            assert_eq!(
                result(id, &encoded, "Decode").expect("decode"),
                input,
                "{id}"
            );
            assert_eq!(result(id, input, "Encode").expect("repeat"), encoded);
        }
    }

    #[test]
    fn text_codecs_reject_malformed_utf8_byte_sequences() {
        let invalid: &[&[u8]] = &[
            &[0x80],
            &[0xc0, 0xaf],
            &[0xc3],
            &[0xed, 0xa0, 0x80],
            &[0xf0, 0x80, 0x80, 0xaf],
            &[0xf4, 0x90, 0x80, 0x80],
            &[0xff],
        ];
        for bytes in invalid {
            for id in ["binary-converter", "octal-converter"] {
                let encoded = bytes
                    .iter()
                    .map(|byte| {
                        if id == "binary-converter" {
                            format!("{byte:08b}")
                        } else {
                            format!("{byte:03o}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                assert!(result(id, &encoded, "Decode").is_err(), "{id}");
            }
        }
        for token in [
            "1",
            "0100000",
            "001000001",
            "0b01000001",
            "01000002",
            "01000001,01000010",
        ] {
            assert!(result("binary-converter", token, "Decode").is_err());
        }
        for token in ["1", "01", "0101", "400", "777", "108", "+41", "0o101"] {
            assert!(result("octal-converter", token, "Decode").is_err());
        }
    }

    #[test]
    fn text_codecs_unicode_surrogates_and_escapes_are_strict() {
        for bad in [
            r"\",
            r"\u",
            r"\u123",
            r"\uZZZZ",
            r"\u１２３４",
            r"\u{41}",
            r"\U00000041",
            r"\x41",
            r"\q",
            r"\ud800",
            r"\udc00",
            r"\ud800 \udc00",
            r"\ud800\u0041",
            r"\ud800\ud800",
            r"\udc00\ud800",
        ] {
            assert!(result("unicode-converter", bad, "Decode").is_err(), "{bad}");
        }
        assert_eq!(
            result("unicode-converter", r"\ud800\udc00", "Decode").expect("pair"),
            "\u{10000}"
        );
        assert_eq!(
            result("unicode-converter", r"\udbff\udfff", "Decode").expect("pair"),
            "\u{10ffff}"
        );
        assert_eq!(
            result("unicode-converter", r#"\\\"\/\b\f\n\r\t"#, "Decode").expect("escapes"),
            "\\\"/\u{8}\u{c}\n\r\t"
        );
        assert_eq!(
            result("unicode-converter", r"\u00411", "Decode").expect("literal suffix"),
            "A1"
        );
    }

    #[test]
    fn text_codecs_morse_alphabet_roundtrip_and_rejections() {
        let input = "abcdefghijklmnopqrstuvwxyz 0123456789";
        let encoded = result("morse-code", input, "Encode").expect("encode");
        assert_eq!(
            result("morse-code", &encoded, "Decode").expect("decode"),
            input.to_ascii_uppercase()
        );
        assert_eq!(
            result("morse-code", "  a\t\r\n b  ", "Encode").expect("spaces"),
            ".- / -..."
        );
        let codes: std::collections::BTreeSet<_> = MORSE.iter().map(|(_, code)| code).collect();
        assert_eq!(codes.len(), 36);
        for bad in ["hello!", "é", "🌍", "a\u{a0}b", "/"] {
            assert!(result("morse-code", bad, "Encode").is_err());
        }
        for bad in [
            "/ .-",
            ".- /",
            ".- / / -...",
            "......",
            "...---...",
            ".-/-...",
            "•—",
            "A",
        ] {
            assert!(result("morse-code", bad, "Decode").is_err(), "{bad}");
        }
    }

    #[test]
    fn text_codecs_rot13_is_an_involution_without_unicode_normalization() {
        let input = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz 0123\r\n e\u{301}世界🌍";
        let once = result("rot13", input, "Encode").expect("first");
        assert_eq!(result("rot13", &once, "Encode").expect("second"), input);
        assert!(once.ends_with(" r\u{301}世界🌍"));
    }

    #[test]
    fn text_codecs_empty_input_bounds_and_options_are_checked() {
        for tool in TOOLS {
            for direction in ["Encode", "Decode"] {
                assert_eq!(result(tool.id, "", direction).expect("empty"), "");
            }
            assert!(
                run(
                    tool.id,
                    &"a".repeat(MAX_CODEC_INPUT_BYTES + 1),
                    &Parameters::new()
                )
                .is_err()
            );
            assert!(
                run(
                    tool.id,
                    "",
                    &Parameters::from([("unknown".into(), "1".into())])
                )
                .is_err()
            );
            let largest = result(tool.id, &"a".repeat(MAX_CODEC_INPUT_BYTES), "Encode")
                .expect("input boundary");
            assert!(largest.len() <= MAX_CODEC_OUTPUT_BYTES);
        }
        for id in [
            "ascii-converter",
            "binary-converter",
            "octal-converter",
            "morse-code",
        ] {
            assert_eq!(result(id, " \t\r\n", "Decode").expect("empty tokens"), "");
        }
        assert!(result("ascii-converter", "A", "encode").is_err());
        assert!(
            run(
                "ascii-converter",
                "A",
                &Parameters::from([("direction".into(), "a".repeat(65))])
            )
            .is_err()
        );
        assert!(
            run(
                "rot13",
                "A",
                &Parameters::from([("direction".into(), "Encode".into())])
            )
            .is_err()
        );
        assert!(run("unknown", "", &Parameters::new()).is_err());
        let mut output = BoundedText("a".repeat(MAX_CODEC_OUTPUT_BYTES));
        assert!(output.character('a').is_err());
        assert_eq!(output.0.len(), MAX_CODEC_OUTPUT_BYTES);
    }
}
