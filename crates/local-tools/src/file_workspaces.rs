//! File-tool registry adapter. Automation supplies data, never native paths.
use crate::{Output, Parameters, Tool};

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "file-hash",
        name: "File Hash",
        category: "Files",
        description: "Calculate checksums, verify a hash, or authenticate text with HMAC.",
        input_label: "Inline hash request (JSON)",
        input_hint: r#"{"operation":"hash","source":{"kind":"text","text":"abc"}}"#,
        fields: &[],
    },
    Tool {
        id: "file-compare",
        name: "File Compare",
        category: "Files",
        description: "Compare every byte and locate differences between two files.",
        input_label: "Inline comparison request (JSON)",
        input_hint: r#"{"operation":"compare","leftBase64":"YWJj","rightBase64":"YWJk"}"#,
        fields: &[],
    },
    Tool {
        id: "file-size-analyzer",
        name: "File Size Analyzer",
        category: "Files",
        description: "Find large files and compare their sizes by file type or folder.",
        input_label: "File metadata request (JSON)",
        input_hint: r#"{"operation":"summarize","entries":[{"path":"notes.txt","size":"123"}]}"#,
        fields: &[],
    },
    Tool {
        id: "folder-inspector",
        name: "Folder Inspector",
        category: "Files",
        description: "Explore folder contents, file categories, and logical storage totals.",
        input_label: "Folder metadata request (JSON)",
        input_hint: r#"{"operation":"summarize","entries":[{"path":"project/notes.txt","size":"123"}]}"#,
        fields: &[],
    },
    Tool {
        id: "hex-viewer",
        name: "Hex Viewer",
        category: "Files",
        description: "Browse and search bytes, inspect numeric values, and export a hex dump.",
        input_label: "Inline byte request (JSON)",
        input_hint: r#"{"operation":"window","bytesBase64":"YWJj","length":3,"rowBytes":16}"#,
        fields: &[],
    },
    Tool {
        id: "zip-create",
        name: "ZIP Archive",
        category: "Files",
        description: "Create ZIP archives, inspect their contents, and extract selected entries.",
        input_label: "Inline archive request (JSON)",
        input_hint: r#"{"operation":"create","entries":[{"path":"notes.txt","bytesBase64":"YWJj"}],"level":6}"#,
        fields: &[],
    },
];

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if !params.is_empty() {
        return Err("File-tool options belong in the tagged JSON request.".into());
    }
    let value = polymath_file_tools::run_inline(id, input)
        .map_err(|error| format!("{}: {}", error.class, error.message))?;
    // The core has already bounded compact JSON to 1 MiB. Preserve that encoding
    // instead of expanding it through the general pretty-printed Output helper.
    let text = serde_json::to_string(&value)
        .map_err(|_| "Unable to encode the file-tool result.".to_owned())?;
    if text.len() > polymath_file_tools::inline::MAX_INLINE_OUTPUT {
        return Err("resource-limit: Inline result exceeds 1 MiB.".into());
    }
    Ok(Output {
        text,
        extension: "json",
    })
}

#[cfg(test)]
mod tests {
    use crate::{Parameters, find, run};
    use serde_json::{Value, json};

    fn call(id: &str, input: Value) -> Value {
        let output = run(id, &input.to_string(), &Parameters::new()).unwrap();
        assert_eq!(output.extension, "json");
        assert!(output.text.len() <= polymath_file_tools::inline::MAX_INLINE_OUTPUT);
        serde_json::from_str(&output.text).unwrap()
    }

    #[test]
    fn all_six_file_routes_have_working_typed_examples() {
        for tool in super::TOOLS {
            assert_eq!(find(tool.id).unwrap().category, "Files");
            let output = run(tool.id, tool.input_hint, &Parameters::new()).unwrap();
            assert_eq!(output.extension, "json");
            assert!(serde_json::from_str::<Value>(&output.text).is_ok());
        }
    }

    #[test]
    fn hash_and_compare_dispatch_preserve_known_bytes() {
        let hash = call(
            "file-hash",
            json!({"operation":"hash","source":{"kind":"text","text":"abc"}}),
        );
        assert_eq!(
            hash["digests"]["sha256"]["hex"],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let compared = call(
            "file-compare",
            json!({"operation":"compare","leftBase64":"YWJj","rightBase64":"YVhjZA=="}),
        );
        assert_eq!(compared["differingBytes"], 2);
        assert_eq!(compared["firstDifference"], 1);
    }

    #[test]
    fn metadata_routes_use_labels_and_exact_large_integer_sizes() {
        for id in ["file-size-analyzer", "folder-inspector"] {
            let summary = call(
                id,
                json!({"operation":"summarize","entries":[{"path":"unopened/example.bin","size":"9007199254740993"}]}),
            );
            assert_eq!(summary["totalBytes"], "9007199254740993");
            assert_eq!(summary["fileCount"], 1);
        }
    }

    #[test]
    fn hex_dispatch_keeps_overlapping_matches() {
        let result = call(
            "hex-viewer",
            json!({"operation":"search","bytesBase64":"YWFhYWE=","query":"aa","mode":"Text","limit":2}),
        );
        assert_eq!(result["offsets"], json!([0, 1]));
    }

    #[test]
    fn zip_dispatch_exposes_selected_extraction_not_just_creation() {
        // Independent Python zipfile fixture, not produced by this encoder.
        let archive = "UEsDBBQAAAAAAAAAIQAAAAAAAAAAAAAAAAAHAAAAZm9sZGVyL1BLAwQUAAAAAAAAACEAwkEkNQMAAAADAAAAEAAAAGZvbGRlci9oZWxsby50eHRhYmNQSwMEFAAAAAAAAAAhAHL922wCAAAAAgAAAAkAAABvdGhlci5iaW4A/1BLAQIUAxQAAAAAAAAAIQAAAAAAAAAAAAAAAAAHAAAAAAAAAAAAAADtQQAAAABmb2xkZXIvUEsBAhQDFAAAAAAAAAAhAMJBJDUDAAAAAwAAABAAAAAAAAAAAAAAAKSBJQAAAGZvbGRlci9oZWxsby50eHRQSwECFAMUAAAAAAAAACEAcv3bbAIAAAACAAAACQAAAAAAAAAAAAAApIFWAAAAb3RoZXIuYmluUEsFBgAAAAADAAMAqgAAAH8AAAAAAA==";
        let result = call(
            "zip-create",
            json!({"operation":"extract","archiveBase64":archive,"indices":[1],"expandedBudget":"3"}),
        );
        assert_eq!(
            result,
            json!({"files":[{"path":"folder/hello.txt","directory":false,"bytesBase64":"YWJj"}],"expandedBytes":"3"})
        );
    }

    #[test]
    fn registry_rejects_native_paths_wrong_operations_and_external_options() {
        for (id, input) in [
            (
                "file-hash",
                r#"{"operation":"hash","source":{"kind":"file","path":"/etc/passwd"}}"#,
            ),
            (
                "file-compare",
                r#"{"operation":"hash","source":{"kind":"text","text":"abc"}}"#,
            ),
            (
                "hex-viewer",
                r#"{"operation":"inspect","bytesBase64":"AA==","path":"/etc/passwd"}"#,
            ),
        ] {
            assert!(run(id, input, &Parameters::new()).is_err());
        }
        let params = Parameters::from([("path".into(), "/etc/passwd".into())]);
        assert!(run("file-hash", super::TOOLS[0].input_hint, &params).is_err());
    }

    #[test]
    fn inline_and_registry_budgets_fail_without_partial_results() {
        let input = json!({"operation":"hash","source":{"kind":"text","text":"a".repeat(polymath_file_tools::inline::MAX_INLINE_DECODED+1)}}).to_string();
        assert!(
            run("file-hash", &input, &Parameters::new())
                .unwrap_err()
                .starts_with("resource-limit:")
        );
        assert!(
            run(
                "file-hash",
                &" ".repeat(crate::MAX_INPUT_BYTES + 1),
                &Parameters::new()
            )
            .is_err()
        );
    }
}
