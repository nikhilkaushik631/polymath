//! Native, bounded utility operations. No networking or implicit filesystem access.

use std::collections::BTreeMap;

mod asset_workspaces;
mod business;
mod business_metrics;
mod code_generators;
mod data;
mod design_generators;
mod developer;
mod developer_ids_time;
mod developer_references;
mod developer_workflows;
pub mod documents;
mod everyday_helpers;
mod everyday_numbers;
mod file_workspaces;
mod financial_math;
mod html_text;
mod icons;
mod markdown_links;
mod markup_formatters;
mod mock_data;
mod network_extra;
mod network_random;
mod numbers;
mod qr_scanner;
mod request_tools;
mod request_workspaces;
mod security;
mod social;
mod sql_sources;
mod statistics;
mod structured_formatters;
mod svg;
mod text;
mod text_codecs;
mod text_extra;
pub mod time_computations;
pub mod time_timing;
pub mod time_workspaces;
pub mod tool_scope;
mod xml;
mod yaml_sources;

pub use icons::is_tool as is_icon_tool;
/// Bounded data-only file automation; native files use the streaming crate API.
pub use polymath_file_tools::run_inline as file_run_inline;
pub use svg::{is_tool as is_svg_tool, validate_source as validate_svg_source};
pub use time_workspaces::time_run_request;

pub use code_generators::{CodeArtifact, MAX_CODE_EDGE, MAX_CODE_PIXELS};
pub use developer_ids_time::{
    RegexLibraryEntry, UuidInspection, inspect_uuid, regex_library, timestamp_convert,
};
pub use developer_references::{MAX_MIME_PREFIX_BYTES, inspect_mime_bytes};
pub use developer_workflows::{
    GitignoreTemplate, cron_current_utc, gitignore_templates, supported_timezone_ids,
    validate_cron_timezone,
};
pub use markup_formatters::{
    MAX_MARKUP_INPUT_BYTES, MAX_MARKUP_OUTPUT_BYTES, MarkupResult, format_markup,
};
pub use structured_formatters::{
    MAX_STRUCTURED_INPUT_BYTES, MAX_STRUCTURED_OUTPUT_BYTES, STRUCTURED_SQL_DIALECTS,
    format_structured,
};

/// Shared source-workbench worker entry point; result metadata stays outside exports.
pub fn format_source(id: &str, input: &str, params: &Parameters) -> Result<MarkupResult, String> {
    if structured_formatters::TOOLS
        .iter()
        .any(|tool| tool.id == id)
    {
        format_structured(id, input, params)
    } else {
        format_markup(id, input, params)
    }
}

pub use qr_scanner::{
    MAX_SCAN_BYTES, MAX_SCAN_CODES, MAX_SCAN_EDGE, MAX_SCAN_PIXELS, SCAN_PREVIEW_EDGE,
    ScanDiagnostic, ScanImage, ScanPoint, ScanResult, ScanSegment, ScannedCode, scan_gray,
    scan_image_bytes, scan_rgba,
};

pub type Parameters = BTreeMap<String, String>;
pub const MAX_INPUT_BYTES: usize = 1024 * 1024;
pub const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug)]
pub enum FieldKind {
    Text,
    Secret,
    Multiline,
    Number,
    Choice(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    pub kind: FieldKind,
}

#[derive(Clone, Copy, Debug)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub input_label: &'static str,
    pub input_hint: &'static str,
    pub fields: &'static [Field],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub text: String,
    pub extension: &'static str,
}

impl Output {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            extension: "txt",
        }
    }
    pub fn json(value: &serde_json::Value) -> Result<Self, String> {
        struct BoundedJson(Vec<u8>);
        impl std::io::Write for BoundedJson {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                if self.0.len().saturating_add(bytes.len()) > MAX_OUTPUT_BYTES {
                    return Err(std::io::Error::other("Result exceeds the 4 MiB limit."));
                }
                self.0.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut writer = BoundedJson(Vec::new());
        serde_json::to_writer_pretty(&mut writer, value).map_err(|error| error.to_string())?;
        let text = String::from_utf8(writer.0).map_err(|error| error.to_string())?;
        Ok(Self {
            text,
            extension: "json",
        })
    }
}

pub fn tools() -> impl Iterator<Item = &'static Tool> {
    text::TOOLS
        .iter()
        .chain(data::TOOLS)
        .chain(numbers::TOOLS)
        .chain(security::TOOLS)
        .chain(developer::TOOLS)
        .chain(network_random::TOOLS)
        .chain(statistics::TOOLS)
        .chain(business::TOOLS)
        .chain(text_extra::TOOLS)
        .chain(mock_data::TOOLS)
        .chain(xml::TOOLS)
        .chain(everyday_numbers::TOOLS)
        .chain(everyday_helpers::TOOLS)
        .chain(network_extra::TOOLS)
        .chain(design_generators::TOOLS)
        .chain(text_codecs::TOOLS)
        .chain(business_metrics::TOOLS)
        .chain(financial_math::TOOLS)
        .chain(request_tools::TOOLS)
        .chain(html_text::TOOLS)
        .chain(markdown_links::TOOLS)
        .chain(social::TOOLS)
        .chain(developer_references::TOOLS)
        .chain(developer_workflows::TOOLS)
        .chain(developer_ids_time::TOOLS)
        .chain(markup_formatters::TOOLS)
        .chain(structured_formatters::TOOLS)
        .chain(time_workspaces::TOOLS)
        .chain(file_workspaces::TOOLS)
        .chain(request_workspaces::TOOLS)
        .chain(asset_workspaces::TOOLS)
        .chain(svg::TOOLS)
        .chain(icons::TOOLS)
        .chain(code_generators::TOOLS)
        .chain(qr_scanner::TOOLS)
}

pub fn find(id: &str) -> Option<&'static Tool> {
    tools().find(|tool| tool.id == id)
}

pub fn parameter<'a>(params: &'a Parameters, key: &str, default: &'a str) -> &'a str {
    params.get(key).map(String::as_str).unwrap_or(default)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = find(id).ok_or_else(|| "This tool is unavailable.".to_owned())?;
    if params
        .keys()
        .any(|key| !tool.fields.iter().any(|field| field.key == key))
    {
        return Err("This utility does not recognize one of the supplied options.".into());
    }
    let size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Input is too large. Use at most 1 MiB across the input and options.".into());
    }
    for field in tool.fields {
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&parameter(params, field.key, field.default))
        {
            return Err(format!("Choose a valid value for {}.", field.label));
        }
    }
    let result = if icons::is_tool(id) {
        icons::run(id, input, params)
    } else if svg::is_tool(id) {
        svg::run(id, input, params)
    } else if text::TOOLS.iter().any(|t| t.id == id) {
        text::run(id, input, params)
    } else if data::TOOLS.iter().any(|t| t.id == id) {
        data::run(id, input, params)
    } else if numbers::TOOLS.iter().any(|t| t.id == id) {
        numbers::run(id, input, params)
    } else if developer::TOOLS.iter().any(|t| t.id == id) {
        developer::run(id, input, params)
    } else if network_random::TOOLS.iter().any(|t| t.id == id) {
        network_random::run(id, input, params)
    } else if statistics::TOOLS.iter().any(|t| t.id == id) {
        statistics::run(id, input, params)
    } else if business::TOOLS.iter().any(|t| t.id == id) {
        business::run(id, input, params)
    } else if text_extra::TOOLS.iter().any(|t| t.id == id) {
        text_extra::run(id, input, params)
    } else if mock_data::TOOLS.iter().any(|t| t.id == id) {
        mock_data::run(id, input, params)
    } else if everyday_helpers::TOOLS.iter().any(|t| t.id == id) {
        everyday_helpers::run(id, input, params)
    } else if everyday_numbers::TOOLS.iter().any(|t| t.id == id) {
        everyday_numbers::run(id, input, params)
    } else if network_extra::TOOLS.iter().any(|t| t.id == id) {
        network_extra::run(id, input, params)
    } else if xml::TOOLS.iter().any(|t| t.id == id) {
        xml::run(id, input, params)
    } else if design_generators::TOOLS.iter().any(|t| t.id == id) {
        design_generators::run(id, input, params)
    } else if text_codecs::TOOLS.iter().any(|t| t.id == id) {
        text_codecs::run(id, input, params)
    } else if business_metrics::TOOLS.iter().any(|t| t.id == id) {
        business_metrics::run(id, input, params)
    } else if financial_math::TOOLS.iter().any(|t| t.id == id) {
        financial_math::run(id, input, params)
    } else if request_tools::TOOLS.iter().any(|t| t.id == id) {
        request_tools::run(id, input, params)
    } else if markdown_links::TOOLS.iter().any(|t| t.id == id) {
        markdown_links::run(id, input, params)
    } else if social::TOOLS.iter().any(|t| t.id == id) {
        social::run(id, input, params)
    } else if html_text::TOOLS.iter().any(|t| t.id == id) {
        html_text::run(id, input, params)
    } else if qr_scanner::TOOLS.iter().any(|t| t.id == id) {
        qr_scanner::run(id, input, params)
    } else if code_generators::TOOLS.iter().any(|t| t.id == id) {
        code_generators::run(id, input, params)
    } else if developer_ids_time::TOOLS.iter().any(|t| t.id == id) {
        developer_ids_time::run(id, input, params)
    } else if asset_workspaces::TOOLS.iter().any(|t| t.id == id) {
        asset_workspaces::run(id, input, params)
    } else if request_workspaces::TOOLS.iter().any(|t| t.id == id) {
        request_workspaces::run(id, input, params)
    } else if file_workspaces::TOOLS.iter().any(|t| t.id == id) {
        file_workspaces::run(id, input, params)
    } else if time_workspaces::TOOLS.iter().any(|t| t.id == id) {
        time_workspaces::run(id, input, params)
    } else if structured_formatters::TOOLS.iter().any(|t| t.id == id) {
        structured_formatters::run(id, input, params)
    } else if markup_formatters::TOOLS.iter().any(|t| t.id == id) {
        markup_formatters::run(id, input, params)
    } else if developer_workflows::TOOLS.iter().any(|t| t.id == id) {
        developer_workflows::run(id, input, params)
    } else if developer_references::TOOLS.iter().any(|t| t.id == id) {
        developer_references::run(id, input, params)
    } else {
        security::run(id, input, params)
    }?;
    if result.text.len() > MAX_OUTPUT_BYTES {
        return Err("Result exceeds the 4 MiB limit. Use a smaller input.".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_has_unique_ids_and_valid_choice_defaults() {
        let mut ids = std::collections::BTreeSet::new();
        for tool in tools() {
            assert!(ids.insert(tool.id), "Duplicate tool: {}", tool.id);
            assert!(!tool.name.is_empty());
            for field in tool.fields {
                if let FieldKind::Choice(choices) = field.kind {
                    assert!(
                        choices.contains(&field.default),
                        "{}: {}",
                        tool.id,
                        field.key
                    );
                }
            }
        }
    }
    #[test]
    fn rejects_unknown_tools_and_oversized_inputs() {
        assert!(run("unknown", "", &Parameters::new()).is_err());
        if let Some(tool) = tools().next() {
            assert!(
                run(
                    tool.id,
                    &"x".repeat(MAX_INPUT_BYTES + 1),
                    &Parameters::new()
                )
                .is_err()
            );
        }
    }

    #[test]
    fn malformed_and_unicode_inputs_never_panic() {
        for tool in tools() {
            for input in [
                "",
                "\0",
                "{broken}",
                "NaN",
                "1e999",
                "é👨‍👩‍👦\r\n",
                "a,\"unterminated",
            ] {
                let result = std::panic::catch_unwind(|| run(tool.id, input, &Parameters::new()));
                assert!(result.is_ok(), "{} panicked for {input:?}", tool.id);
                if let Ok(Ok(output)) = result {
                    assert!(output.text.len() <= MAX_OUTPUT_BYTES);
                }
            }
        }
    }
}
