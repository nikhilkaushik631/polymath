//! Public-API acceptance fixtures shared with the manual tool-testing guide.
//! No clipboard, document files, network, or application UI is accessed.

use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use polymath_local_tools::{Parameters, run, tools};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Catalogue {
    schema_version: u32,
    scope: Vec<String>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    input: String,
    options: Parameters,
    expected: Expected,
    check: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Expected {
    Exact {
        extension: String,
        text: String,
    },
    Json {
        value: Value,
    },
    JsonFields {
        fields: BTreeMap<String, Value>,
    },
    RandomLines {
        count: usize,
        length: usize,
        alphabet: String,
    },
    EncodedLines {
        count: usize,
        bytes: usize,
        encoding: String,
    },
    Uuid {
        count: usize,
    },
    AesEnvelope {
        plaintext: String,
        decoded_bytes: usize,
    },
}

fn catalogue() -> Catalogue {
    serde_json::from_str(include_str!(
        "../../../docs/testing/utilities-text-security.json"
    ))
    .expect("documented acceptance catalogue must be valid JSON")
}

#[test]
fn documented_text_security_subset_has_one_fixture_per_tool() {
    let catalogue = catalogue();
    assert_eq!(catalogue.schema_version, 1);
    assert_eq!(catalogue.scope, ["Text", "Security"]);
    let registered: BTreeSet<_> = tools()
        .filter(|tool| matches!(tool.category, "Text" | "Security"))
        .map(|tool| tool.id)
        .collect();
    let documented: BTreeSet<_> = catalogue
        .cases
        .iter()
        .map(|case| case.id.as_str())
        .collect();
    assert_eq!(documented.len(), catalogue.cases.len(), "duplicate case ID");
    assert_eq!(
        catalogue.cases.len(),
        73,
        "preserve the documented text/security subset"
    );
    assert!(
        documented.is_subset(&registered),
        "text/security fixtures must name registered tools in those categories"
    );
    for case in catalogue.cases {
        assert!(
            !case.check.trim().is_empty(),
            "{} needs manual steps",
            case.id
        );
    }
}

fn lines<'a>(case: &Case, output: &'a str, count: usize) -> Vec<&'a str> {
    let lines: Vec<_> = output.lines().collect();
    assert_eq!(lines.len(), count, "{} result count", case.id);
    assert_eq!(lines.join("\n"), output, "{} line separators", case.id);
    lines
}

#[test]
fn documented_positive_cases_pass_through_the_public_api() {
    let uuid =
        regex::Regex::new(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
            .expect("UUID fixture pattern");
    for case in catalogue().cases {
        let output = run(&case.id, &case.input, &case.options)
            .unwrap_or_else(|error| panic!("{} fixture failed: {error}", case.id));
        let expected_extension = match &case.expected {
            Expected::Exact { extension, .. } => extension.as_str(),
            Expected::Json { .. } | Expected::JsonFields { .. } => "json",
            _ => "txt",
        };
        assert_eq!(
            output.extension, expected_extension,
            "{} extension",
            case.id
        );
        match &case.expected {
            Expected::Exact { text, .. } => {
                assert_eq!(&output.text, text, "{} full result", case.id);
            }
            Expected::Json { value } => {
                let actual: Value = serde_json::from_str(&output.text)
                    .unwrap_or_else(|error| panic!("{} invalid JSON: {error}", case.id));
                assert_eq!(&actual, value, "{} JSON result", case.id);
            }
            Expected::JsonFields { fields } => {
                assert!(!fields.is_empty(), "{} needs JSON assertions", case.id);
                let actual: Value = serde_json::from_str(&output.text)
                    .unwrap_or_else(|error| panic!("{} invalid JSON: {error}", case.id));
                for (pointer, expected) in fields {
                    assert_eq!(
                        actual.pointer(pointer),
                        Some(expected),
                        "{} field {pointer}",
                        case.id
                    );
                }
            }
            Expected::RandomLines {
                count,
                length,
                alphabet,
            } => {
                for line in lines(&case, &output.text, *count) {
                    assert_eq!(line.chars().count(), *length, "{} character count", case.id);
                    assert!(
                        line.chars().all(|character| alphabet.contains(character)),
                        "{} output contains a character outside its alphabet",
                        case.id
                    );
                }
            }
            Expected::EncodedLines {
                count,
                bytes,
                encoding,
            } => {
                for line in lines(&case, &output.text, *count) {
                    if encoding == "Hex" {
                        assert_eq!(line.len(), bytes * 2, "{} hex length", case.id);
                        assert!(
                            line.bytes()
                                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
                            "{} lowercase hex alphabet",
                            case.id
                        );
                    } else {
                        let engine = match encoding.as_str() {
                            "Base64" => &STANDARD,
                            "Base64URL" => &URL_SAFE_NO_PAD,
                            _ => panic!("{} unsupported fixture encoding", case.id),
                        };
                        let decoded = engine
                            .decode(line)
                            .unwrap_or_else(|error| panic!("{} encoding: {error}", case.id));
                        assert_eq!(decoded.len(), *bytes, "{} decoded length", case.id);
                        assert_eq!(engine.encode(decoded), line, "{} canonical form", case.id);
                    }
                }
            }
            Expected::Uuid { count } => {
                for line in lines(&case, &output.text, *count) {
                    assert!(uuid.is_match(line), "{} UUID version/variant", case.id);
                }
            }
            Expected::AesEnvelope {
                plaintext,
                decoded_bytes,
            } => {
                let payload = output
                    .text
                    .strip_prefix("polymath:v1:aes256gcm:")
                    .expect("documented AES envelope version and algorithm");
                let decoded = STANDARD.decode(payload).expect("canonical envelope Base64");
                assert_eq!(decoded.len(), *decoded_bytes, "nonce + ciphertext + tag");
                assert_eq!(STANDARD.encode(decoded), payload);
                let reopened = run("decrypt-text", &output.text, &case.options)
                    .expect("fresh encryption must authenticate and decrypt");
                assert_eq!(reopened.extension, "txt");
                assert_eq!(&reopened.text, plaintext, "{} round trip", case.id);
            }
        }
        // Names only; do not print generated passwords, keys, or plaintext.
        eprintln!("catalogue fixture passed: {}", case.id);
    }
}
