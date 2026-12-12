//! Data-only adapter: no execution, native paths or endpoint authority.
use crate::{
    GeneratedCode, Request, Target,
    model::{Result, error},
};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};

pub const MAX_INLINE_INPUT: usize = 1024 * 1024;
pub const MAX_INLINE_OUTPUT: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "camelCase", deny_unknown_fields)]
enum Operation {
    Import { command: String },
    Validate { request: Request },
    Generate { request: Request, target: Target },
}
#[derive(Serialize)]
#[serde(tag = "operation", rename_all = "camelCase")]
enum ResultData {
    Import { request: Request },
    Validate { valid: bool },
    Generate { code: GeneratedCode },
}
struct BoundedJson {
    bytes: Vec<u8>,
    exceeded: bool,
    allocation_failed: bool,
}
impl Write for BoundedJson {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(required) = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .filter(|n| *n <= MAX_INLINE_OUTPUT)
        else {
            self.exceeded = true;
            return Err(io::Error::other("Bounded JSON output limit"));
        };
        if required > self.bytes.capacity() {
            let target = self
                .bytes
                .capacity()
                .max(4096)
                .saturating_mul(2)
                .max(required)
                .min(MAX_INLINE_OUTPUT);
            if self
                .bytes
                .try_reserve_exact(target - self.bytes.len())
                .is_err()
            {
                self.allocation_failed = true;
                return Err(io::Error::other("Bounded JSON allocation"));
            }
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn encode(value: &impl Serialize) -> Result<String> {
    let mut writer = BoundedJson {
        bytes: Vec::new(),
        exceeded: false,
        allocation_failed: false,
    };
    if serde_json::to_writer(&mut writer, value).is_err() {
        return Err(if writer.exceeded {
            error(
                "output-limit",
                "Encoded request result exceeds 4 MiB. No truncated result is available.",
            )
        } else if writer.allocation_failed {
            error("memory", "Could not retain the bounded request result.")
        } else {
            error("serialization", "Could not encode the request result.")
        });
    }
    String::from_utf8(writer.bytes)
        .map_err(|_| error("serialization", "Could not encode the request result."))
}
/// Both registered route IDs share offline operations. This function cannot Send.
/// Host network authority must never be inferred from this JSON schema.
pub fn run_inline(id: &str, input: &str) -> Result<String> {
    if !matches!(id, "http-client" | "curl-converter") {
        return Err(error(
            "unknown-tool",
            "Choose HTTP Client or cURL Converter.",
        ));
    }
    if input.len() > MAX_INLINE_INPUT {
        return Err(error(
            "resource-limit",
            "Offline request JSON exceeds 1 MiB.",
        ));
    }
    let operation:Operation=serde_json::from_str(input).map_err(|_|error("invalid-input","Choose import, validate or generate with its required fields. Network execution is unavailable in this API."))?;
    let result = match operation {
        Operation::Import { command } => ResultData::Import {
            request: crate::parse_curl(&command)?,
        },
        Operation::Validate { request } => {
            crate::validate(&request)?;
            ResultData::Validate { valid: true }
        }
        Operation::Generate { request, target } => ResultData::Generate {
            code: crate::generate(&request, target)?,
        },
    };
    encode(&result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use serde_json::{Value, json};
    #[test]
    fn independent_inline_literals_and_rejections() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/inline-adapter.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let output =
                run_inline(case["id"].as_str().unwrap(), &case["input"].to_string()).unwrap();
            let value: Value = serde_json::from_str(&output).unwrap();
            for (pointer, expected) in case["expectedFields"].as_object().unwrap() {
                assert_eq!(
                    value.pointer(pointer),
                    Some(expected),
                    "{} {pointer}",
                    case["name"]
                );
            }
            for snippet in case["sourceContains"].as_array().into_iter().flatten() {
                assert!(
                    value["code"]["text"]
                        .as_str()
                        .unwrap()
                        .contains(snippet.as_str().unwrap()),
                    "{}",
                    case["name"]
                );
            }
        }
        for case in fixture["invalidCases"].as_array().unwrap() {
            let output = run_inline(case["id"].as_str().unwrap(), &case["input"].to_string());
            assert_eq!(
                output.err().unwrap().class,
                case["errorClass"].as_str().unwrap(),
                "{}",
                case["name"]
            );
        }
    }
    #[test]
    fn bounded_writer_preserves_prefix_and_never_crosses_limit() {
        let mut writer = BoundedJson {
            bytes: vec![b'x'; MAX_INLINE_OUTPUT - 1],
            exceeded: false,
            allocation_failed: false,
        };
        writer.write_all(b"a").unwrap();
        assert_eq!(writer.bytes.len(), MAX_INLINE_OUTPUT);
        assert!(writer.write_all(b"b").is_err());
        assert!(writer.exceeded);
        assert_eq!(writer.bytes.last(), Some(&b'a'));
        assert_eq!(writer.bytes.len(), MAX_INLINE_OUTPUT);
    }
    #[test]
    fn serialized_input_is_bounded_before_parsing() {
        assert_eq!(
            run_inline("http-client", &" ".repeat(MAX_INLINE_INPUT + 1))
                .err()
                .unwrap()
                .class,
            "resource-limit"
        );
    }
    #[test]
    fn generated_source_can_fit_while_escaped_json_explicitly_exceeds_transport_cap() {
        let mut request = crate::parse_curl("curl -X POST https://example.invalid").unwrap();
        request.body.mode = "text".into();
        request.body.base64 = STANDARD.encode(vec![255; 720000]);
        let source = crate::generate(&request, Target::Curl).unwrap();
        assert!(source.text.len() < crate::model::MAX_CODE);
        let input = json!({"operation":"generate","target":"curl","request":request}).to_string();
        assert!(input.len() < MAX_INLINE_INPUT);
        assert_eq!(
            run_inline("curl-converter", &input).err().unwrap().class,
            "output-limit"
        );
    }
    #[test]
    fn adapter_diagnostics_do_not_echo_unknown_secret_fields() {
        let input = r#"{"operation":"send","Authorization":"unique-synthetic-secret"}"#;
        let error = run_inline("http-client", input).err().unwrap();
        assert!(
            !serde_json::to_string(&error)
                .unwrap()
                .contains("unique-synthetic-secret")
        );
    }
}
