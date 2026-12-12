//! SVG metadata only. Parsing and rendering require the isolated desktop worker.
use crate::{Field, FieldKind, Output, Parameters, Tool};

pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;
pub const ISOLATED_DESKTOP_REQUIRED: &str =
    "isolated-desktop-required: SVG processing requires the isolated Polymath desktop worker.";

const FIELDS: &[Field] = &[
    Field {
        key: "options",
        label: "SVG options (JSON)",
        default: "{}",
        kind: FieldKind::Multiline,
    },
    Field {
        key: "preview_edge",
        label: "Preview maximum edge (1–640 px)",
        default: "128",
        kind: FieldKind::Number,
    },
];

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "svg-tools",
        name: "SVG Viewer",
        category: "Design",
        description: "Preview SVG artwork and inspect its cleaned source in an isolated local worker.",
        input_label: "SVG source",
        input_hint: r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><rect width="8" height="4" fill="red"/></svg>"#,
        fields: FIELDS,
    },
    Tool {
        id: "svg-inspector",
        name: "SVG Inspector",
        category: "Design",
        description: "Inspect SVG dimensions, element counts, path operations and cleanup diagnostics.",
        input_label: "SVG source",
        input_hint: r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><path d="M0 0L8 0L8 4Z"/></svg>"#,
        fields: FIELDS,
    },
    Tool {
        id: "svg-optimizer",
        name: "SVG Optimizer",
        category: "Design",
        description: "Adjust SVG cleanup and numeric precision while reviewing source and rendered artwork.",
        input_label: "SVG source",
        input_hint: r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><!-- note --><rect width="8" height="4"/></svg>"#,
        fields: FIELDS,
    },
    Tool {
        id: "svg-to-png",
        name: "SVG to PNG",
        category: "Design",
        description: "Render SVG to PNG with a scale or custom width, preserving transparent pixels.",
        input_label: "SVG source",
        input_hint: r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><rect width="8" height="4" fill="red"/></svg>"#,
        fields: FIELDS,
    },
];

pub fn is_tool(id: &str) -> bool {
    TOOLS.iter().any(|tool| tool.id == id)
}

/// Checks source size only; it never parses XML, CSS, images or SVG geometry.
pub fn validate_source(input: &str) -> Result<(), String> {
    if input.len() > MAX_SOURCE_BYTES {
        return Err("SVG source exceeds the 1 MiB input limit.".into());
    }
    if input.trim().is_empty() {
        return Err("Enter SVG source before updating the preview.".into());
    }
    Ok(())
}

pub fn run(id: &str, _input: &str, _params: &Parameters) -> Result<Output, String> {
    if !is_tool(id) {
        return Err("Unknown SVG tool.".into());
    }
    Err(ISOLATED_DESKTOP_REQUIRED.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_routes_never_process_svg_in_process() {
        for tool in TOOLS {
            assert!(is_tool(tool.id));
            assert_eq!(tool.category, "Design");
            assert_eq!(tool.fields.len(), 2);
            assert_eq!(
                run(tool.id, tool.input_hint, &Parameters::new()).unwrap_err(),
                ISOLATED_DESKTOP_REQUIRED
            );
            assert_eq!(
                run(tool.id, "not XML", &Parameters::new()).unwrap_err(),
                ISOLATED_DESKTOP_REQUIRED
            );
        }
        assert!(!is_tool("svg-unknown"));
    }

    #[test]
    fn source_size_validation_does_not_claim_xml_validation() {
        assert!(validate_source("not XML").is_ok());
        assert!(validate_source("  ").is_err());
        assert!(validate_source(&"x".repeat(MAX_SOURCE_BYTES)).is_ok());
        assert!(validate_source(&"x".repeat(MAX_SOURCE_BYTES + 1)).is_err());
    }
}
