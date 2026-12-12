//! Data-only request registry adapter. Native Send is separate UI authority.
use crate::{Output, Parameters, Tool};
pub static TOOLS: &[Tool] = &[
    Tool {
        id: "http-client",
        name: "HTTP Client",
        category: "Developer",
        description: "Send HTTP requests and inspect status, headers and response content.",
        input_label: "Offline request operation (JSON)",
        input_hint: r#"{"operation":"import","command":"curl https://example.invalid/"}"#,
        fields: &[],
    },
    Tool {
        id: "curl-converter",
        name: "cURL Converter",
        category: "Developer",
        description: "Import a literal cURL request and generate source for eight clients without executing it.",
        input_label: "Offline request operation (JSON)",
        input_hint: r#"{"operation":"import","command":"curl -X POST --data-raw 'hello' https://example.invalid/"}"#,
        fields: &[],
    },
];
pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if !params.is_empty() {
        return Err("Options belong in the tagged offline request operation.".into());
    }
    let text = polymath_request_tools::run_inline(id, input).map_err(|error| match error.span {
        Some(span) => format!(
            "{}: {} (bytes {}..{})",
            error.class, error.message, span.start, span.end
        ),
        None => format!("{}: {}", error.class, error.message),
    })?;
    Ok(Output {
        text,
        extension: "json",
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_offline_routes_work_without_network_operations() {
        for tool in TOOLS {
            let value = run(tool.id, tool.input_hint, &Parameters::new()).unwrap();
            assert_eq!(value.extension, "json");
            let result: serde_json::Value = serde_json::from_str(&value.text).unwrap();
            assert_eq!(result["operation"], "import");
        }
        assert!(
            run(
                "http-client",
                r#"{"operation":"send","url":"https://example.invalid/"}"#,
                &Parameters::new()
            )
            .is_err()
        );
    }
    #[test]
    fn external_parameters_and_native_paths_reject() {
        let mut parameters = Parameters::new();
        parameters.insert("send".into(), "true".into());
        assert!(run("http-client", TOOLS[0].input_hint, &parameters).is_err());
        assert!(run("curl-converter",r#"{"operation":"import","command":"curl https://example.invalid/","path":"/private/synthetic"}"#,&Parameters::new()).is_err());
    }
}
