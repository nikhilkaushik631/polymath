//! Local cryptographic utilities. Standards: RFC 6238 (TOTP), RFC 7518/8725
//! (JWS algorithms and verification), RFC 9562 §5.4 (random UUIDs).
//! Cryptographic primitives come from RustCrypto; randomness comes from the OS.

use crate::{
    Field, FieldKind, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter,
};
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use hmac::{Hmac, Mac};
use regex::RegexBuilder;
use serde::{
    Deserialize,
    de::{self, MapAccess, Visitor},
};
use serde_json::{Map, Value, json};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};
use std::{
    collections::BTreeSet,
    fmt,
    fmt::Write,
    time::{SystemTime, UNIX_EPOCH},
};

const fn tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    input_label: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Security",
        description,
        input_label,
        input_hint: "Enter text to process locally",
        fields,
    }
}

const COUNT: Field = Field {
    key: "count",
    label: "Number to generate",
    default: "1",
    kind: FieldKind::Number,
};
const LENGTH: Field = Field {
    key: "length",
    label: "Characters per result",
    default: "24",
    kind: FieldKind::Number,
};
const BYTES: Field = Field {
    key: "bytes",
    label: "Random bytes per result",
    default: "32",
    kind: FieldKind::Number,
};
const ALGORITHM: Field = Field {
    key: "algorithm",
    label: "HMAC algorithm",
    default: "HS256",
    kind: FieldKind::Choice(&["HS256", "HS384", "HS512"]),
};
const KEY: Field = Field {
    key: "key",
    label: "Secret key",
    default: "",
    kind: FieldKind::Secret,
};
const KEY_FORMAT: Field = Field {
    key: "key_format",
    label: "Key encoding",
    default: "Base64",
    kind: FieldKind::Choice(&["Base64", "UTF-8", "Hex"]),
};
const NOW: Field = Field {
    key: "time",
    label: "Unix seconds (blank uses current time)",
    default: "",
    kind: FieldKind::Number,
};
const KEY_FIELDS: &[Field] = &[Field {
    key: "key",
    label: "32-byte key encoded as Base64",
    default: "",
    kind: FieldKind::Secret,
}];

pub static TOOLS: &[Tool] = &[
    tool(
        "hash-generator",
        "Text Hash",
        "Hash the exact UTF-8 input. SHA-1 is offered only for legacy checksums, not security-sensitive uses.",
        "Text to hash",
        &[Field {
            key: "algorithm",
            label: "Algorithm",
            default: "SHA-256",
            kind: FieldKind::Choice(&["SHA-256", "SHA-384", "SHA-512", "SHA-1 (legacy)"]),
        }],
    ),
    tool(
        "jwt-decoder",
        "JWT Decoder",
        "Decode a three-part JWT header and payload locally. Decoding does not verify its signature or establish trust.",
        "JWT",
        &[],
    ),
    tool(
        "jwt-generator",
        "JWT Signer",
        "Sign JSON claims with HS256, HS384 or HS512. Use a random key at least as long as the hash output; claims are not encrypted.",
        "Claims as a JSON object",
        &[ALGORITHM, KEY_FORMAT, KEY],
    ),
    tool(
        "jwt-inspect",
        "JWT Inspector",
        "Verify a pinned HMAC algorithm and inspect expiry, not-before, issuer and audience separately. This is not an authentication decision.",
        "JWT",
        &[
            ALGORITHM,
            KEY_FORMAT,
            KEY,
            NOW,
            Field {
                key: "issuer",
                label: "Expected issuer (optional)",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "audience",
                label: "Expected audience (optional)",
                default: "",
                kind: FieldKind::Text,
            },
        ],
    ),
    tool(
        "uuid-generator",
        "UUID Generator",
        "Generate random version-4 UUIDs using operating-system entropy.",
        "",
        &[COUNT],
    ),
    tool(
        "totp-generator",
        "One-Time Code",
        "Generate an RFC 6238 TOTP code from a Base32 secret. The result is a snapshot; run again for a new time window.",
        "",
        &[
            Field {
                key: "secret",
                label: "Base32 secret (at least 16 decoded bytes)",
                default: "",
                kind: FieldKind::Secret,
            },
            Field {
                key: "algorithm",
                label: "HMAC hash",
                default: "SHA-1",
                kind: FieldKind::Choice(&["SHA-1", "SHA-256", "SHA-512"]),
            },
            Field {
                key: "digits",
                label: "Code digits",
                default: "6",
                kind: FieldKind::Choice(&["6", "7", "8"]),
            },
            Field {
                key: "period",
                label: "Time step in seconds",
                default: "30",
                kind: FieldKind::Number,
            },
            NOW,
        ],
    ),
    tool(
        "password-generator",
        "Password Generator",
        "Generate passwords by uniformly sampling your selected alphabet. Character classes are allowed, not guaranteed in every result.",
        "",
        &[
            LENGTH,
            COUNT,
            Field {
                key: "alphabet",
                label: "Characters",
                default: "Letters, digits & symbols",
                kind: FieldKind::Choice(&[
                    "Letters, digits & symbols",
                    "Letters & digits",
                    "Unambiguous",
                ]),
            },
        ],
    ),
    tool(
        "pin-generator",
        "PIN Generator",
        "Generate unbiased numeric PINs. Leading zeros are preserved.",
        "",
        &[
            Field {
                key: "length",
                label: "Digits per PIN",
                default: "6",
                kind: FieldKind::Number,
            },
            COUNT,
        ],
    ),
    tool(
        "random-base64",
        "Random Base64",
        "Encode fresh operating-system random bytes as padded Base64.",
        "",
        &[BYTES, COUNT],
    ),
    tool(
        "random-hex",
        "Random Hex",
        "Encode fresh operating-system random bytes as lowercase hexadecimal.",
        "",
        &[BYTES, COUNT],
    ),
    tool(
        "random-string",
        "Random String",
        "Generate strings with unbiased sampling from distinct characters in your alphabet. Control characters are rejected.",
        "",
        &[
            LENGTH,
            COUNT,
            Field {
                key: "alphabet",
                label: "Allowed characters",
                default: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                kind: FieldKind::Text,
            },
        ],
    ),
    tool(
        "secret-generator",
        "Secret Key Generator",
        "Generate a cryptographic key from 16–4096 random bytes. Use 32 bytes and Base64 for Encrypt Text.",
        "",
        &[
            BYTES,
            COUNT,
            Field {
                key: "encoding",
                label: "Encoding",
                default: "Base64",
                kind: FieldKind::Choice(&["Base64", "Base64URL", "Hex"]),
            },
        ],
    ),
    tool(
        "text-redactor",
        "Redact Text",
        "Replace exact terms or matching patterns in text. Review the output: this is not a document/PDF redaction tool or a guarantee that all personal data was found.",
        "Text to redact",
        &[
            Field {
                key: "mode",
                label: "Match",
                default: "Literal terms",
                kind: FieldKind::Choice(&["Literal terms", "Regex pattern", "Email addresses"]),
            },
            Field {
                key: "pattern",
                label: "Terms (one per line) or regex pattern",
                default: "",
                kind: FieldKind::Multiline,
            },
            Field {
                key: "case",
                label: "Comparison",
                default: "Case-sensitive",
                kind: FieldKind::Choice(&["Case-sensitive", "Ignore case"]),
            },
            Field {
                key: "replacement",
                label: "Replacement",
                default: "[REDACTED]",
                kind: FieldKind::Text,
            },
        ],
    ),
    tool(
        "encrypt-text",
        "Encrypt Text",
        "Encrypt up to 750 KiB of UTF-8 text with AES-256-GCM and a fresh random nonce. Keep your separate 32-byte key; the versioned envelope contains no recovery key.",
        "Plaintext",
        KEY_FIELDS,
    ),
    tool(
        "decrypt-text",
        "Decrypt Text",
        "Authenticate and decrypt a Polymath AES-256-GCM v1 envelope. Any wrong key or modified envelope is rejected.",
        "Encrypted envelope",
        KEY_FIELDS,
    ),
];

const ENVELOPE_PREFIX: &str = "polymath:v1:aes256gcm:";
// Leave room for Base64, nonce/tag and key options within the shared 1 MiB input
// limit, so every accepted plaintext can be decrypted by this same tool.
const MAX_PLAINTEXT_BYTES: usize = 750 * 1024;
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{}:,.?";

fn limit_input(input: &str, params: &Parameters) -> Result<(), String> {
    let size = params
        .values()
        .try_fold(input.len(), |n, v| n.checked_add(v.len()));
    if size.is_none_or(|n| n > MAX_INPUT_BYTES) {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    Ok(())
}

fn integer(
    params: &Parameters,
    name: &str,
    default: &str,
    min: usize,
    max: usize,
) -> Result<usize, String> {
    let value = parameter(params, name, default)
        .parse::<usize>()
        .map_err(|_| format!("{name} must be a whole number from {min} to {max}."))?;
    if !(min..=max).contains(&value) {
        return Err(format!("{name} must be between {min} and {max}."));
    }
    Ok(value)
}

fn current_time(params: &Parameters) -> Result<u64, String> {
    let supplied = parameter(params, "time", "").trim();
    if supplied.is_empty() {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|time| time.as_secs())
            .map_err(|_| "System clock is before the Unix epoch.".into())
    } else {
        supplied
            .parse::<u64>()
            .map_err(|_| "Unix time must be a nonnegative whole number of seconds.".into())
    }
}

fn entropy(bytes: &mut [u8]) -> Result<(), String> {
    getrandom::fill(bytes)
        .map_err(|_| "Operating-system random generation failed. No result was generated.".into())
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    if !input.len().is_multiple_of(2) || !input.is_ascii() {
        return Err("Hex keys need an even number of hexadecimal digits.".into());
    }
    input
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let hi = (pair[0] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid hexadecimal key.".to_owned())?;
            let lo = (pair[1] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid hexadecimal key.".to_owned())?;
            Ok((hi * 16 + lo) as u8)
        })
        .collect()
}

fn decode_key(params: &Parameters) -> Result<Vec<u8>, String> {
    let input = parameter(params, "key", "");
    if input.len() > 8192 {
        return Err("Use a key of at most 8192 encoded bytes.".into());
    }
    match parameter(params, "key_format", "Base64") {
        "Base64" => STANDARD
            .decode(input.trim())
            .map_err(|_| "Invalid padded Base64 key.".into()),
        "Hex" => decode_hex(input.trim()),
        "UTF-8" => Ok(input.as_bytes().to_vec()),
        _ => Err("Choose Base64, Hex or UTF-8 key encoding.".into()),
    }
}

// Rejection sampling avoids modulo bias, including for alphabets whose length
// does not divide 256. A deterministic fill callback makes the boundary testable.
fn sample_with(
    alphabet: &[char],
    length: usize,
    count: usize,
    mut fill: impl FnMut(&mut [u8]) -> Result<(), String>,
) -> Result<String, String> {
    if !(2..=256).contains(&alphabet.len()) || length == 0 || count == 0 {
        return Err("Choose 2–256 distinct characters and positive lengths.".into());
    }
    let total = length
        .checked_mul(count)
        .filter(|n| *n <= 65_536)
        .ok_or_else(|| "Generate at most 65,536 characters at a time.".to_owned())?;
    let accept_below = 256 - 256 % alphabet.len();
    let mut result = String::with_capacity(total + count - 1);
    let mut written = 0;
    let mut draws = 0usize;
    let mut random = [0u8; 256];
    while written < total {
        fill(&mut random)?;
        for byte in random {
            draws += 1;
            if draws > total * 32 + 256 {
                return Err("Random sampling could not finish. Try generating again.".into());
            }
            if (byte as usize) < accept_below {
                if written > 0 && written % length == 0 {
                    result.push('\n');
                }
                result.push(alphabet[byte as usize % alphabet.len()]);
                written += 1;
                if written == total {
                    break;
                }
            }
        }
    }
    Ok(result)
}

fn random_characters(id: &str, params: &Parameters) -> Result<String, String> {
    let (default, min, max) = if id == "pin-generator" {
        ("6", 4, 32)
    } else if id == "password-generator" {
        ("24", 8, 1024)
    } else {
        ("24", 1, 4096)
    };
    let length = integer(params, "length", default, min, max)?;
    let count = integer(params, "count", "1", 1, 100)?;
    let input = match id {
        "pin-generator" => DIGITS.to_owned(),
        "password-generator" => match parameter(params, "alphabet", "Letters, digits & symbols") {
            "Letters, digits & symbols" => format!("{LOWER}{UPPER}{DIGITS}{SYMBOLS}"),
            "Letters & digits" => format!("{LOWER}{UPPER}{DIGITS}"),
            "Unambiguous" => "abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789".into(),
            _ => return Err("Choose a listed password alphabet.".into()),
        },
        _ => parameter(
            params,
            "alphabet",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
        )
        .to_owned(),
    };
    let mut seen = BTreeSet::new();
    let alphabet: Vec<char> = input.chars().filter(|ch| seen.insert(*ch)).collect();
    if alphabet.iter().any(|ch| ch.is_control()) {
        return Err("The alphabet cannot contain control characters or line breaks.".into());
    }
    sample_with(&alphabet, length, count, entropy)
}

fn random_bytes(id: &str, params: &Parameters) -> Result<String, String> {
    let bytes = integer(
        params,
        "bytes",
        "32",
        if id == "secret-generator" { 16 } else { 1 },
        4096,
    )?;
    let count = integer(params, "count", "1", 1, 100)?;
    if bytes * count > 65_536 {
        return Err("Generate at most 65,536 random bytes at a time.".into());
    }
    let encoding = match id {
        "random-hex" => "Hex",
        "random-base64" => "Base64",
        _ => parameter(params, "encoding", "Base64"),
    };
    let mut outputs = Vec::with_capacity(count);
    for _ in 0..count {
        let mut buffer = vec![0u8; bytes];
        entropy(&mut buffer)?;
        outputs.push(match encoding {
            "Base64" => STANDARD.encode(&buffer),
            "Base64URL" => URL_SAFE_NO_PAD.encode(&buffer),
            "Hex" => hex(&buffer),
            _ => return Err("Unknown key encoding.".into()),
        });
    }
    Ok(outputs.join("\n"))
}

fn uuid_from_random(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{}-{}-{}-{}-{}",
        hex(&bytes[..4]),
        hex(&bytes[4..6]),
        hex(&bytes[6..8]),
        hex(&bytes[8..10]),
        hex(&bytes[10..])
    )
}

fn hash(input: &str, algorithm: &str) -> Result<String, String> {
    Ok(match algorithm {
        "SHA-256" => hex(&Sha256::digest(input.as_bytes())),
        "SHA-384" => hex(&Sha384::digest(input.as_bytes())),
        "SHA-512" => hex(&Sha512::digest(input.as_bytes())),
        "SHA-1 (legacy)" => hex(&Sha1::digest(input.as_bytes())),
        _ => return Err("Choose a supported hash algorithm.".into()),
    })
}

fn hmac_bytes(algorithm: &str, key: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    macro_rules! calculate {
        ($digest:ty) => {{
            let mut mac = <Hmac<$digest> as Mac>::new_from_slice(key)
                .map_err(|_| "Invalid HMAC key.".to_owned())?;
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }};
    }
    Ok(match algorithm {
        "HS256" | "SHA-256" => calculate!(Sha256),
        "HS384" => calculate!(Sha384),
        "HS512" | "SHA-512" => calculate!(Sha512),
        "SHA-1" => calculate!(Sha1),
        _ => return Err("Unsupported HMAC algorithm.".into()),
    })
}

fn hmac_verify(
    algorithm: &str,
    key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<bool, String> {
    macro_rules! verify {
        ($digest:ty) => {{
            let mut mac = <Hmac<$digest> as Mac>::new_from_slice(key)
                .map_err(|_| "Invalid HMAC key.".to_owned())?;
            mac.update(message);
            mac.verify_slice(signature).is_ok()
        }};
    }
    Ok(match algorithm {
        "HS256" => verify!(Sha256),
        "HS384" => verify!(Sha384),
        "HS512" => verify!(Sha512),
        _ => return Err("Only HS256, HS384 and HS512 can be verified.".into()),
    })
}

fn jwt_key(params: &Parameters) -> Result<Vec<u8>, String> {
    let required = match parameter(params, "algorithm", "HS256") {
        "HS256" => 32,
        "HS384" => 48,
        "HS512" => 64,
        _ => return Err("Choose HS256, HS384 or HS512.".into()),
    };
    let key = decode_key(params)?;
    if key.len() < required {
        return Err(format!(
            "This HMAC algorithm requires a random key of at least {required} decoded bytes."
        ));
    }
    Ok(key)
}

// Reject duplicate top-level header/claim members. Accepting the last duplicate
// can make a decoded token disagree with another consumer's interpretation.
struct UniqueObject(Map<String, Value>);
impl<'de> Deserialize<'de> for UniqueObject {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = UniqueObject;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a JSON object with unique member names")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                let mut object = Map::new();
                while let Some((key, value)) = access.next_entry::<String, Value>()? {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom("duplicate JSON member name"));
                    }
                    object.insert(key, value);
                }
                Ok(UniqueObject(object))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

// With serde_json's arbitrary_precision feature, Value uses this member name
// internally to deserialize large numbers. Reject user-supplied keys before
// constructing any Value, including nested objects inside arrays. Scanning
// string tokens first distinguishes real keys from serde's synthetic number
// representation, so ordinary large numeric claims remain exact.
fn reject_reserved_json_keys(input: &[u8]) -> Result<(), String> {
    let mut index = 0;
    while index < input.len() {
        if input[index] != b'"' {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        loop {
            match input.get(index) {
                Some(b'\\') => index += 2,
                Some(b'"') => {
                    index += 1;
                    break;
                }
                Some(_) => index += 1,
                None => return Err("Enter a valid JSON object.".into()),
            }
        }
        let mut next = index;
        while input
            .get(next)
            .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
        {
            next += 1;
        }
        if input.get(next) == Some(&b':') {
            // Decoding as String cannot invoke Value's special number visitor.
            // It also catches Unicode-escaped spellings of the reserved key.
            let key: String = serde_json::from_slice(&input[start..index])
                .map_err(|_| "Enter a valid JSON object.".to_owned())?;
            if key == "$serde_json::private::Number" {
                return Err("JWT JSON contains an unsupported reserved member name.".into());
            }
        }
    }
    Ok(())
}

fn object(input: &[u8]) -> Result<Value, String> {
    reject_reserved_json_keys(input)?;
    serde_json::from_slice::<UniqueObject>(input)
        .map(|value| Value::Object(value.0))
        .map_err(|_| "Enter a valid JSON object with unique top-level member names.".into())
}

struct Jwt<'a> {
    signing_input: &'a str,
    header: Value,
    claims: Value,
    signature: Vec<u8>,
}
fn parse_jwt(input: &str) -> Result<Jwt<'_>, String> {
    let input = input.trim();
    if input.len() > 256 * 1024 {
        return Err("Use a token of at most 256 KiB.".into());
    }
    let mut parts = input.split('.');
    let header = parts
        .next()
        .ok_or_else(|| "JWT needs three segments.".to_owned())?;
    let payload = parts
        .next()
        .ok_or_else(|| "JWT needs three segments.".to_owned())?;
    let signature = parts
        .next()
        .ok_or_else(|| "JWT needs three segments.".to_owned())?;
    if parts.next().is_some() || header.is_empty() || payload.is_empty() {
        return Err("JWT needs exactly three compact segments with a header and payload.".into());
    }
    if header.len() > 16 * 1024 {
        return Err("JWT header exceeds 16 KiB.".into());
    }
    let header = object(
        &URL_SAFE_NO_PAD
            .decode(header)
            .map_err(|_| "Invalid JWT header Base64URL.".to_owned())?,
    )?;
    let claims = object(
        &URL_SAFE_NO_PAD
            .decode(payload)
            .map_err(|_| "Invalid JWT payload Base64URL.".to_owned())?,
    )?;
    let signature = URL_SAFE_NO_PAD
        .decode(signature)
        .map_err(|_| "Invalid JWT signature Base64URL.".to_owned())?;
    let end = input
        .rfind('.')
        .ok_or_else(|| "JWT needs a signature segment.".to_owned())?;
    Ok(Jwt {
        signing_input: &input[..end],
        header,
        claims,
        signature,
    })
}

fn jwt_sign(input: &str, params: &Parameters) -> Result<String, String> {
    if input.len() > 128 * 1024 {
        return Err("Use at most 128 KiB of JWT claims.".into());
    }
    let claims = object(input.as_bytes())?;
    let key = jwt_key(params)?;
    let algorithm = parameter(params, "algorithm", "HS256");
    let header = json!({"alg":algorithm,"typ":"JWT"});
    let header =
        serde_json::to_vec(&header).map_err(|_| "Could not encode JWT header.".to_owned())?;
    let claims =
        serde_json::to_vec(&claims).map_err(|_| "Could not encode JWT claims.".to_owned())?;
    let signing = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header),
        URL_SAFE_NO_PAD.encode(claims)
    );
    let signature = hmac_bytes(algorithm, &key, signing.as_bytes())?;
    Ok(format!("{signing}.{}", URL_SAFE_NO_PAD.encode(signature)))
}

fn time_claim(claims: &Value, name: &str, now: u64) -> Value {
    match claims.get(name) {
        None => json!({"status":"missing"}),
        Some(value) => match value.as_u64() {
            None => json!({"status":"invalid","reason":"Expected nonnegative whole Unix seconds"}),
            Some(value) => {
                let status = match name {
                    "exp" if now >= value => "expired",
                    "nbf" if now < value => "not_yet_valid",
                    "iat" if now < value => "in_future",
                    _ => "within_time_constraint",
                };
                json!({"status":status,"unix_seconds":value})
            }
        },
    }
}

fn jwt_inspect(input: &str, params: &Parameters) -> Result<Output, String> {
    let jwt = parse_jwt(input)?;
    let algorithm = parameter(params, "algorithm", "HS256");
    let key = jwt_key(params)?;
    if jwt.header.get("alg").and_then(Value::as_str) != Some(algorithm) {
        return Err("Token algorithm does not match the selected verification algorithm. Only the selected HS algorithm is allowed.".into());
    }
    if jwt.header.get("crit").is_some() || jwt.header.get("b64").is_some() {
        return Err(
            "JWT critical extensions and alternate payload encodings are unsupported.".into(),
        );
    }
    let verified = hmac_verify(
        algorithm,
        &key,
        jwt.signing_input.as_bytes(),
        &jwt.signature,
    )?;
    let now = current_time(params)?;
    let issuer = parameter(params, "issuer", "");
    let audience = parameter(params, "audience", "");
    let issuer_check = if issuer.is_empty() {
        "not_checked"
    } else if jwt.claims.get("iss").and_then(Value::as_str) == Some(issuer) {
        "matches"
    } else {
        "mismatch"
    };
    let audience_check = if audience.is_empty() {
        "not_checked"
    } else {
        match jwt.claims.get("aud") {
            Some(Value::String(value)) if value == audience => "matches",
            Some(Value::Array(values))
                if values.iter().all(Value::is_string)
                    && values.iter().any(|value| value.as_str() == Some(audience)) =>
            {
                "matches"
            }
            _ => "mismatch",
        }
    };
    Output::json(&json!({
        "signature_verified": verified,
        "selected_algorithm": algorithm,
        "checked_at_unix_seconds":now,
        "expiration":time_claim(&jwt.claims,"exp",now),
        "not_before":time_claim(&jwt.claims,"nbf",now),
        "issued_at":time_claim(&jwt.claims,"iat",now),
        "expected_issuer":issuer_check,
        "expected_audience":audience_check,
        "header":jwt.header,
        "claims":jwt.claims,
        "notice":"Inspection only. A signature match does not authorize access. Missing or unchecked claims require your application's policy; failed signatures mean all claims are untrusted."
    }))
}

fn base32_secret(input: &str) -> Result<Vec<u8>, String> {
    if input.len() > 4096 {
        return Err("Base32 secret is too long.".into());
    }
    let compact: String = input
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    let unpadded = compact.trim_end_matches('=');
    let len = unpadded.len();
    if unpadded.contains('=')
        || !matches!(len % 8, 0 | 2 | 4 | 5 | 7)
        || compact.len() != len && compact.len() != len.div_ceil(8) * 8
    {
        return Err("Invalid Base32 secret length or padding.".into());
    }
    let mut out = Vec::with_capacity(len * 5 / 8);
    let mut buffer = 0u16;
    let mut bits = 0;
    for byte in unpadded.bytes() {
        let value = match byte.to_ascii_uppercase() {
            b'A'..=b'Z' => byte.to_ascii_uppercase() - b'A',
            b'2'..=b'7' => byte - b'2' + 26,
            _ => return Err("Base32 secrets use A–Z and 2–7.".into()),
        };
        buffer = (buffer << 5) | value as u16;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
        buffer &= (1u16 << bits) - 1;
    }
    if buffer != 0 {
        return Err("Base32 secret has nonzero trailing bits.".into());
    }
    if !(16..=1024).contains(&out.len()) {
        return Err("Use a TOTP secret containing 16–1024 decoded bytes.".into());
    }
    Ok(out)
}

fn totp(
    secret: &[u8],
    algorithm: &str,
    timestamp: u64,
    period: u64,
    digits: u32,
) -> Result<String, String> {
    if period == 0
        || !(6..=8).contains(&digits)
        || !matches!(algorithm, "SHA-1" | "SHA-256" | "SHA-512")
    {
        return Err("Invalid TOTP configuration.".into());
    }
    let digest = hmac_bytes(algorithm, secret, &(timestamp / period).to_be_bytes())?;
    let offset = usize::from(
        digest
            .last()
            .copied()
            .ok_or_else(|| "TOTP digest is empty.".to_owned())?
            & 15,
    );
    let slice = digest
        .get(offset..offset + 4)
        .ok_or_else(|| "TOTP digest is incomplete.".to_owned())?;
    let code = (u32::from(slice[0] & 127) << 24)
        | (u32::from(slice[1]) << 16)
        | (u32::from(slice[2]) << 8)
        | u32::from(slice[3]);
    Ok(format!(
        "{:0width$}",
        code % 10u32.pow(digits),
        width = digits as usize
    ))
}

fn aes_key(params: &Parameters) -> Result<[u8; 32], String> {
    let value = parameter(params, "key", "").trim();
    if value.len() > 128 {
        return Err("Use a Base64-encoded 32-byte key.".into());
    }
    let bytes = STANDARD
        .decode(value)
        .map_err(|_| "Use a valid padded Base64-encoded 32-byte key.".to_owned())?;
    bytes.try_into().map_err(|_| "AES-256-GCM requires exactly 32 decoded key bytes; use Secret Key Generator with 32 bytes and Base64.".into())
}

fn encrypt_with_nonce(input: &[u8], key: &[u8; 32], nonce: [u8; 12]) -> Result<String, String> {
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid encryption key.".to_owned())?;
    let ciphertext = cipher
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: input,
                aad: ENVELOPE_PREFIX.as_bytes(),
            },
        )
        .map_err(|_| "Encryption failed.".to_owned())?;
    let mut bytes = Vec::with_capacity(12 + ciphertext.len());
    bytes.extend_from_slice(&nonce);
    bytes.extend_from_slice(&ciphertext);
    Ok(format!("{ENVELOPE_PREFIX}{}", STANDARD.encode(bytes)))
}

fn decrypt(input: &str, key: &[u8; 32]) -> Result<String, String> {
    let payload = input
        .trim()
        .strip_prefix(ENVELOPE_PREFIX)
        .ok_or_else(|| "Use a Polymath AES-256-GCM v1 envelope.".to_owned())?;
    let bytes = STANDARD
        .decode(payload)
        .map_err(|_| "Invalid encrypted envelope encoding.".to_owned())?;
    if bytes.len() < 28 {
        return Err("Encrypted envelope is incomplete.".into());
    }
    let nonce: [u8; 12] = bytes[..12]
        .try_into()
        .map_err(|_| "Invalid encryption nonce.".to_owned())?;
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid decryption key.".to_owned())?;
    let plaintext = cipher
        .decrypt(
            &Nonce::from(nonce),
            Payload {
                msg: &bytes[12..],
                aad: ENVELOPE_PREFIX.as_bytes(),
            },
        )
        .map_err(|_| {
            "Authentication failed: the key is wrong or the envelope was modified.".to_owned()
        })?;
    String::from_utf8(plaintext)
        .map_err(|_| "Authenticated plaintext is not valid UTF-8 text.".into())
}

fn redact(input: &str, params: &Parameters) -> Result<String, String> {
    let mode = parameter(params, "mode", "Literal terms");
    let pattern = parameter(params, "pattern", "");
    if pattern.len() > 8192 {
        return Err("Use at most 8 KiB of redaction terms or pattern.".into());
    }
    let expression = match mode {
        "Email addresses" => {
            r"[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+".into()
        }
        "Regex pattern" => {
            if pattern.is_empty() {
                return Err("Enter a nonempty regex pattern.".into());
            }
            pattern.to_owned()
        }
        "Literal terms" => {
            let mut terms: Vec<&str> = pattern.lines().filter(|term| !term.is_empty()).collect();
            if terms.is_empty() || terms.len() > 128 {
                return Err("Enter 1–128 literal terms, one per line.".into());
            }
            terms.sort_by_key(|term| std::cmp::Reverse(term.len()));
            terms
                .iter()
                .map(|term| regex::escape(term))
                .collect::<Vec<_>>()
                .join("|")
        }
        _ => return Err("Choose a supported redaction mode.".into()),
    };
    let re = RegexBuilder::new(&expression)
        .case_insensitive(parameter(params, "case", "Case-sensitive") == "Ignore case")
        .size_limit(2 * 1024 * 1024)
        .dfa_size_limit(2 * 1024 * 1024)
        .build()
        .map_err(|_| "Invalid or too complex redaction pattern.".to_owned())?;
    if re.is_match("") {
        return Err("The pattern must not match empty text.".into());
    }
    let replacement = parameter(params, "replacement", "[REDACTED]");
    let mut result = String::new();
    let mut end = 0;
    for (count, found) in re.find_iter(input).enumerate() {
        if found.is_empty() {
            return Err(
                "The pattern matched an empty span; choose a pattern that removes actual text."
                    .into(),
            );
        }
        if count >= 10_000 {
            return Err("More than 10,000 matches. Redact a smaller section.".into());
        }
        if result
            .len()
            .checked_add(found.start() - end)
            .and_then(|n| n.checked_add(replacement.len()))
            .is_none_or(|n| n > MAX_OUTPUT_BYTES)
        {
            return Err("Redacted output exceeds 4 MiB.".into());
        }
        result.push_str(&input[end..found.start()]);
        result.push_str(replacement);
        end = found.end();
    }
    if result.len() + input.len() - end > MAX_OUTPUT_BYTES {
        return Err("Redacted output exceeds 4 MiB.".into());
    }
    result.push_str(&input[end..]);
    Ok(result)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    limit_input(input, params)?;
    let result = match id {
        "hash-generator" => hash(input, parameter(params, "algorithm", "SHA-256"))?,
        "jwt-decoder" => {
            let jwt = parse_jwt(input)?;
            return Output::json(
                &json!({"header":jwt.header,"claims":jwt.claims,"signature_verified":false,"signature_bytes":jwt.signature.len(),"notice":"Decoded only. Header and claims are untrusted; no signature, time, issuer or audience checks were performed."}),
            );
        }
        "jwt-generator" => jwt_sign(input, params)?,
        "jwt-inspect" => return jwt_inspect(input, params),
        "uuid-generator" => {
            let count = integer(params, "count", "1", 1, 1000)?;
            let mut results = Vec::with_capacity(count);
            for _ in 0..count {
                let mut bytes = [0u8; 16];
                entropy(&mut bytes)?;
                results.push(uuid_from_random(bytes));
            }
            results.join("\n")
        }
        "totp-generator" => {
            let secret = base32_secret(parameter(params, "secret", ""))?;
            let period = integer(params, "period", "30", 1, 3600)? as u64;
            let digits = integer(params, "digits", "6", 6, 8)? as u32;
            let timestamp = current_time(params)?;
            let algorithm = parameter(params, "algorithm", "SHA-1");
            let code = totp(&secret, algorithm, timestamp, period, digits)?;
            return Output::json(
                &json!({"code":code,"unix_seconds":timestamp,"seconds_remaining":period-timestamp%period,"period_seconds":period,"algorithm":algorithm,"notice":"Snapshot only. Run again after the time window changes."}),
            );
        }
        "password-generator" | "pin-generator" | "random-string" => random_characters(id, params)?,
        "random-base64" | "random-hex" | "secret-generator" => random_bytes(id, params)?,
        "text-redactor" => redact(input, params)?,
        "encrypt-text" => {
            if input.len() > MAX_PLAINTEXT_BYTES {
                return Err("Use at most 750 KiB of plaintext so the encrypted envelope can be reopened within the input limit.".into());
            }
            let key = aes_key(params)?;
            let mut nonce = [0u8; 12];
            entropy(&mut nonce)?;
            encrypt_with_nonce(input.as_bytes(), &key, nonce)?
        }
        "decrypt-text" => decrypt(input, &aes_key(params)?)?,
        _ => return Err("Unknown security tool.".into()),
    };
    if result.len() > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit.".into());
    }
    Ok(Output::text(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params(entries: &[(&str, &str)]) -> Parameters {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn fixture_key() -> String {
        STANDARD.encode([0x0b; 64])
    }
    #[test]
    fn digest_and_hmac_match_known_answers() {
        assert_eq!(
            hash("abc", "SHA-256").expect("hash"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // RFC 4231 section 4.2 test case 1.
        let key = [0x0b; 20];
        assert_eq!(
            hex(&hmac_bytes("HS256", &key, b"Hi There").expect("HMAC")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        assert_eq!(
            hex(&hmac_bytes("HS384", &key, b"Hi There").expect("HMAC")),
            "afd03944d84895626b0825f4ab46907f15f9dadbe4101ec682aa034c7cebc59cfaea9ea9076ede7f4af152e8b2fa9cb6"
        );
        assert_eq!(
            hex(&hmac_bytes("HS512", &key, b"Hi There").expect("HMAC")),
            "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cdedaa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854"
        );
    }
    #[test]
    fn totp_matches_rfc6238_including_leading_zero_and_large_time() {
        let sha1 = b"12345678901234567890";
        let sha256 = b"12345678901234567890123456789012";
        let sha512 = b"1234567890123456789012345678901234567890123456789012345678901234";
        let vectors = [
            (59, ["94287082", "46119246", "90693936"]),
            (1111111109, ["07081804", "68084774", "25091201"]),
            (1111111111, ["14050471", "67062674", "99943326"]),
            (1234567890, ["89005924", "91819424", "93441116"]),
            (2000000000, ["69279037", "90698825", "38618901"]),
            (20000000000, ["65353130", "77737706", "47863826"]),
        ];
        for (timestamp, expected) in vectors {
            for (i, (algorithm, key)) in [
                ("SHA-1", sha1.as_slice()),
                ("SHA-256", sha256.as_slice()),
                ("SHA-512", sha512.as_slice()),
            ]
            .iter()
            .enumerate()
            {
                assert_eq!(
                    totp(key, algorithm, timestamp, 30, 8).expect("TOTP"),
                    expected[i]
                );
            }
        }
        assert_eq!(
            totp(sha1, "SHA-1", 1111111109, 30, 6).expect("TOTP"),
            "081804"
        );
        assert!(totp(sha1, "SHA-1", 0, 0, 6).is_err());
    }
    #[test]
    fn totp_secret_decoding_rejects_weak_or_noncanonical_inputs() {
        assert_eq!(
            base32_secret("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").expect("Base32"),
            b"12345678901234567890"
        );
        assert!(base32_secret("MY======").is_err());
        assert!(base32_secret("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ=").is_err());
        assert!(base32_secret("not!base32").is_err());
    }
    #[test]
    fn jwt_checks_algorithm_signature_and_claims_independently() {
        let key = fixture_key();
        for algorithm in ["HS256", "HS384", "HS512"] {
            let mut options = params(&[
                ("key", &key),
                ("algorithm", algorithm),
                ("time", "100"),
                ("issuer", "test"),
                ("audience", "polymath"),
            ]);
            let token = jwt_sign(
                r#"{"exp":100,"nbf":50,"iss":"test","aud":["polymath","other"]}"#,
                &options,
            )
            .expect("sign");
            let output = jwt_inspect(&token, &options).expect("inspect");
            let value: Value = serde_json::from_str(&output.text).expect("JSON");
            assert_eq!(value["signature_verified"], true);
            assert_eq!(value["expiration"]["status"], "expired");
            assert_eq!(value["expected_audience"], "matches");
            options.insert("key".into(), STANDARD.encode([0x22; 64]));
            let wrong: Value =
                serde_json::from_str(&jwt_inspect(&token, &options).expect("inspect").text)
                    .expect("JSON");
            assert_eq!(wrong["signature_verified"], false);
            options.insert(
                "algorithm".into(),
                if algorithm == "HS256" {
                    "HS512"
                } else {
                    "HS256"
                }
                .into(),
            );
            assert!(jwt_inspect(&token, &options).is_err());
        }
    }
    #[test]
    fn jwt_never_promotes_decode_into_verification_or_accepts_none() {
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"none"}"#);
        let payload = URL_SAFE_NO_PAD.encode(br#"{"sub":"fixture"}"#);
        let token = format!("{header}.{payload}.");
        let output = run("jwt-decoder", &token, &Parameters::new()).expect("decode");
        let value: Value = serde_json::from_str(&output.text).expect("JSON");
        assert_eq!(value["signature_verified"], false);
        assert!(jwt_inspect(&token, &params(&[("key", &fixture_key())])).is_err());
        assert!(jwt_sign("{}", &params(&[("key", "short"), ("key_format", "UTF-8")])).is_err());
        assert!(object(br#"{"alg":"none","alg":"HS256"}"#).is_err());
        assert!(object(br#"{"exp":1,"exp":999}"#).is_err());
    }

    #[test]
    fn jwt_rejects_reserved_number_keys_at_every_depth_before_value_parsing() {
        let options = params(&[("key", &fixture_key())]);
        let good_header = br#"{"alg":"HS256"}"#;
        let good_claims = br#"{"sub":"fixture"}"#;
        for input in [
            r#"{"$serde_json::private::Number":"123"}"#,
            r#"{"exp":{"$serde_json::private::Number":"123"}}"#,
            r#"{"custom":[{"nested":{"$serde_json::private::Number":"123"}}]}"#,
            r#"{"custom":[{"\u0024serde_json::private::Number":"123"}]}"#,
            r#"{"custom":{"$serde_json::private::\u004eumber":"123"}}"#,
        ] {
            assert!(object(input.as_bytes()).is_err(), "reserved key accepted");
            assert!(jwt_sign(input, &options).is_err(), "claims were signed");
            for (header, claims) in [
                (good_header.as_slice(), input.as_bytes()),
                (input.as_bytes(), good_claims.as_slice()),
            ] {
                let token = format!(
                    "{}.{}.{}",
                    URL_SAFE_NO_PAD.encode(header),
                    URL_SAFE_NO_PAD.encode(claims),
                    URL_SAFE_NO_PAD.encode([0_u8; 32]),
                );
                assert!(run("jwt-decoder", &token, &Parameters::new()).is_err());
                assert!(jwt_inspect(&token, &options).is_err());
            }
        }
    }

    #[test]
    fn jwt_reserved_key_preflight_preserves_strings_and_exact_large_numbers() {
        let source = r#"{"sub":"$serde_json::private::Number","custom":"{\"$serde_json::private::Number\":\"123\"}","quote":"\\\"","big":900719925474099312345678901234567890}"#;
        let value = object(source.as_bytes()).expect("ordinary JSON claims");
        assert_eq!(value["sub"], "$serde_json::private::Number");
        assert_eq!(
            value["big"].to_string(),
            "900719925474099312345678901234567890"
        );
        assert_eq!(value["custom"], r#"{"$serde_json::private::Number":"123"}"#);
        let options = params(&[("key", &fixture_key())]);
        let token = jwt_sign(source, &options).expect("sign exact claims");
        assert_eq!(parse_jwt(&token).expect("parse exact claims").claims, value);
        for invalid in [
            b"\"unterminated".as_slice(),
            b"\"trailing\\",
            b"{\"bad\\uZZZZ\":0}",
        ] {
            assert!(object(invalid).is_err());
        }
    }
    #[test]
    fn jwt_rejects_unknown_critical_extensions_even_with_valid_mac() {
        let key = fixture_key();
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","crit":["custom"]}"#);
        let body = URL_SAFE_NO_PAD.encode(b"{}");
        let signing = format!("{header}.{body}");
        let mac = hmac_bytes("HS256", &[0x0b; 64], signing.as_bytes()).expect("HMAC");
        assert!(
            jwt_inspect(
                &format!("{signing}.{}", URL_SAFE_NO_PAD.encode(mac)),
                &params(&[("key", &key)])
            )
            .is_err()
        );
    }
    #[test]
    fn uuid_sets_only_version_and_variant_bits() {
        assert_eq!(
            uuid_from_random([0; 16]),
            "00000000-0000-4000-8000-000000000000"
        );
        assert_eq!(
            uuid_from_random([255; 16]),
            "ffffffff-ffff-4fff-bfff-ffffffffffff"
        );
    }
    #[test]
    fn rejection_sampler_is_unbiased_and_handles_entropy_failure() {
        let alphabet: Vec<char> = "0123456789".chars().collect();
        let output = sample_with(&alphabet, 250, 1, |bytes| {
            for (index, byte) in bytes.iter_mut().enumerate() {
                *byte = index as u8;
            }
            Ok(())
        })
        .expect("sample");
        for digit in '0'..='9' {
            assert_eq!(output.chars().filter(|ch| *ch == digit).count(), 25);
        }
        let pin = sample_with(&alphabet, 6, 1, |bytes| {
            bytes.fill(0);
            Ok(())
        })
        .expect("PIN");
        assert_eq!(pin, "000000");
        assert!(sample_with(&alphabet, 6, 1, |_| Err("test entropy failure".into())).is_err());
        assert!(
            sample_with(&alphabet, 6, 1, |bytes| {
                bytes.fill(255);
                Ok(())
            })
            .is_err()
        );
    }
    #[test]
    fn aes_envelope_authenticates_nonce_ciphertext_and_version() {
        let key = [0x42; 32];
        let envelope = encrypt_with_nonce("नमस्ते 🌍".as_bytes(), &key, [0x11; 12]).expect("encrypt");
        assert_eq!(decrypt(&envelope, &key).expect("decrypt"), "नमस्ते 🌍");
        assert!(decrypt(&envelope, &[0x43; 32]).is_err());
        let encoded = envelope.strip_prefix(ENVELOPE_PREFIX).expect("prefix");
        let bytes = STANDARD.decode(encoded).expect("Base64");
        for index in [0, 12, bytes.len() - 1] {
            let mut changed = bytes.clone();
            changed[index] ^= 1;
            assert!(
                decrypt(
                    &format!("{ENVELOPE_PREFIX}{}", STANDARD.encode(changed)),
                    &key
                )
                .is_err()
            );
        }
        assert!(decrypt(&envelope.replacen(":v1:", ":v2:", 1), &key).is_err());
        assert!(aes_key(&params(&[("key", &STANDARD.encode([0; 31]))])).is_err());
    }
    #[test]
    fn encryption_boundary_round_trips_through_shared_input_limits() {
        let options = params(&[("key", &STANDARD.encode([0x5a; 32]))]);
        let plaintext = "x".repeat(MAX_PLAINTEXT_BYTES);
        let encrypted = crate::run("encrypt-text", &plaintext, &options).expect("encrypt boundary");
        assert!(encrypted.text.len() + options["key"].len() < MAX_INPUT_BYTES);
        let decrypted =
            crate::run("decrypt-text", &encrypted.text, &options).expect("decrypt boundary");
        assert_eq!(decrypted.text, plaintext);
        assert!(
            crate::run(
                "encrypt-text",
                &"x".repeat(MAX_PLAINTEXT_BYTES + 1),
                &options
            )
            .is_err()
        );
    }

    #[test]
    fn key_errors_do_not_echo_secret_material_or_supply_default_keys() {
        let secret = "private-key-not-base64";
        let options = params(&[("key", secret)]);
        for id in ["encrypt-text", "decrypt-text", "jwt-generator"] {
            let error = run(id, "{}", &options).expect_err("invalid key");
            assert!(!error.contains(secret));
            assert!(run(id, "{}", &Parameters::new()).is_err());
        }
    }

    #[test]
    fn jwt_claim_findings_do_not_conflate_signature_with_expiry_or_audience() {
        let key = fixture_key();
        let options = params(&[
            ("key", &key),
            ("time", "100"),
            ("issuer", "expected"),
            ("audience", "expected"),
        ]);
        let token = jwt_sign(
            r#"{"exp":"200","nbf":200,"iss":"other","aud":["expected",7]}"#,
            &options,
        )
        .expect("sign fixture");
        let output = jwt_inspect(&token, &options).expect("inspect");
        let value: Value = serde_json::from_str(&output.text).expect("JSON");
        assert_eq!(value["signature_verified"], true);
        assert_eq!(value["expiration"]["status"], "invalid");
        assert_eq!(value["not_before"]["status"], "not_yet_valid");
        assert_eq!(value["issued_at"]["status"], "missing");
        assert_eq!(value["expected_issuer"], "mismatch");
        assert_eq!(value["expected_audience"], "mismatch");
    }

    #[test]
    fn redaction_replaces_literal_text_without_regex_replacement_expansion() {
        let options = params(&[("pattern", "Ann\nAnna"), ("replacement", "$1")]);
        assert_eq!(
            redact("Anna and Ann", &options).expect("redact"),
            "$1 and $1"
        );
        assert!(
            redact(
                "test",
                &params(&[("mode", "Regex pattern"), ("pattern", ".*")])
            )
            .is_err()
        );
        assert!(
            redact(
                "test",
                &params(&[("mode", "Regex pattern"), ("pattern", r"\b")])
            )
            .is_err()
        );
        let options = params(&[
            ("pattern", "secret"),
            ("replacement", "x"),
            ("case", "Ignore case"),
        ]);
        assert_eq!(redact("SECRET", &options).expect("redact"), "x");
    }
}
