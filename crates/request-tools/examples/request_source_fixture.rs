// Development-only bounded source fixture adapter; not a native app command.
use polymath_request_tools::{Request, Target, generate, parse_curl, validate};
use serde_json::{Value, json};
use std::io::{Read, Write};
fn main() {
    let mut bytes = Vec::new();
    let mut input = std::io::stdin().take(2 * 1024 * 1024 + 1);
    let result = (|| -> Result<Value, String> {
        input
            .read_to_end(&mut bytes)
            .map_err(|_| "probe-read".to_string())?;
        if bytes.len() > 2 * 1024 * 1024 {
            return Err("resource-limit".into());
        }
        let value: Value =
            serde_json::from_slice(&bytes).map_err(|_| "invalid-json".to_string())?;
        let answer = match value["action"].as_str() {
            Some("parse") => parse_curl(value["command"].as_str().ok_or("invalid-command")?)
                .and_then(|v| {
                    serde_json::to_value(v).map_err(|_| polymath_request_tools::Error {
                        class: "serialization".into(),
                        message: "Encoding failed".into(),
                        span: None,
                    })
                }),
            Some("generate") => {
                let request: Request = serde_json::from_value(value["request"].clone())
                    .map_err(|_| "invalid-model".to_string())?;
                let target: Target = serde_json::from_value(value["target"].clone())
                    .map_err(|_| "invalid-target".to_string())?;
                generate(&request, target).and_then(|v| {
                    serde_json::to_value(v).map_err(|_| polymath_request_tools::Error {
                        class: "serialization".into(),
                        message: "Encoding failed".into(),
                        span: None,
                    })
                })
            }
            Some("validate") => {
                let request: Request = serde_json::from_value(value["request"].clone())
                    .map_err(|_| "invalid-model".to_string())?;
                validate(&request).map(|_| json!({"valid":true}))
            }
            _ => return Err("invalid-action".into()),
        };
        Ok(match answer {
            Ok(v) => json!({"ok":v}),
            Err(e) => json!({"error":e}),
        })
    })();
    let value = result
        .unwrap_or_else(|class| json!({"error":{"class":class,"message":"Probe input rejected"}}));
    if let Ok(data) = serde_json::to_vec(&value) {
        let _ = std::io::stdout().write_all(&data);
    }
}
