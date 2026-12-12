//! Shared descriptors and plaintext result adapters for YAML and SQL workspaces.
//! Inputs are source/data only: no rendering, execution, filesystem or network.
use crate::{Field, FieldKind, MarkupResult, Output, Parameters, Tool};

pub const MAX_STRUCTURED_INPUT_BYTES: usize = 256 * 1024;
pub const MAX_STRUCTURED_OUTPUT_BYTES: usize = 1024 * 1024;

/// Stable API values paired with user-facing names. The native picker shows names
/// while automation and saved drafts retain the stable identifiers.
pub const STRUCTURED_SQL_DIALECTS: &[(&str, &str)] = &[
    ("sql", "Standard SQL"),
    ("postgresql", "PostgreSQL"),
    ("mysql", "MySQL"),
    ("mariadb", "MariaDB"),
    ("sqlite", "SQLite"),
    ("transactsql", "SQL Server (T-SQL)"),
    ("plsql", "Oracle PL/SQL"),
    ("bigquery", "BigQuery"),
    ("snowflake", "Snowflake"),
    ("redshift", "Amazon Redshift"),
    ("spark", "Spark SQL"),
    ("duckdb", "DuckDB"),
    ("trino", "Trino / Presto"),
];
const DIALECT_IDS: &[&str] = &[
    "sql",
    "postgresql",
    "mysql",
    "mariadb",
    "sqlite",
    "transactsql",
    "plsql",
    "bigquery",
    "snowflake",
    "redshift",
    "spark",
    "duckdb",
    "trino",
];
const fn yaml_fields(operation: &'static str) -> [Field; 3] {
    [
        Field {
            key: "operation",
            label: "Operation",
            default: operation,
            kind: FieldKind::Choice(&["Format YAML", "YAML to JSON", "JSON to YAML"]),
        },
        Field {
            key: "indent",
            label: "Indentation",
            default: "2",
            kind: FieldKind::Choice(&["2", "4"]),
        },
        Field {
            key: "sort_keys",
            label: "Sort YAML keys",
            default: "false",
            kind: FieldKind::Choice(&["false", "true"]),
        },
    ]
}
const fn sql_fields(mode: &'static str) -> [Field; 6] {
    [
        Field {
            key: "dialect",
            label: "SQL dialect",
            default: "sql",
            kind: FieldKind::Choice(DIALECT_IDS),
        },
        Field {
            key: "mode",
            label: "Operation",
            default: mode,
            kind: FieldKind::Choice(&["Format", "Minify"]),
        },
        Field {
            key: "keyword_case",
            label: "Keyword case",
            default: "Upper",
            kind: FieldKind::Choice(&["Upper", "Lower", "Preserve"]),
        },
        Field {
            key: "indent_width",
            label: "Indent width",
            default: "2",
            kind: FieldKind::Number,
        },
        Field {
            key: "tabs",
            label: "Use tabs",
            default: "false",
            kind: FieldKind::Choice(&["false", "true"]),
        },
        Field {
            key: "dense_operators",
            label: "Compact operators",
            default: "false",
            kind: FieldKind::Choice(&["false", "true"]),
        },
    ]
}
static YAML_FORMAT_FIELDS: [Field; 3] = yaml_fields("Format YAML");
static YAML_JSON_FIELDS: [Field; 3] = yaml_fields("YAML to JSON");
static SQL_FORMAT_FIELDS: [Field; 6] = sql_fields("Format");
static SQL_MINIFY_FIELDS: [Field; 6] = sql_fields("Minify");

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "yaml-formatter",
        name: "YAML Formatter",
        category: "Data",
        description: "Format YAML data or convert YAML and JSON with exact numeric spelling, multiple documents and optional key sorting. Comments and source style are not retained.",
        input_label: "YAML or JSON source",
        input_hint: "Paste source or open a local UTF-8 file",
        fields: &YAML_FORMAT_FIELDS,
    },
    Tool {
        id: "yaml-json",
        name: "YAML / JSON Converter",
        category: "Data",
        description: "Convert local YAML and JSON while preserving string types and exact numbers. Aliases expand within checked limits; duplicate or nonstring keys are rejected.",
        input_label: "YAML or JSON source",
        input_hint: "Paste source or open a local UTF-8 file",
        fields: &YAML_JSON_FIELDS,
    },
    Tool {
        id: "sql-formatter",
        name: "SQL Formatter",
        category: "Developer",
        description: "Format or conservatively minify SQL source with explicit dialect, case and indentation controls. SQL is never connected to a database or executed.",
        input_label: "SQL source",
        input_hint: "Paste SQL or open a local UTF-8 file",
        fields: &SQL_FORMAT_FIELDS,
    },
    Tool {
        id: "sql-minifier",
        name: "SQL Minifier",
        category: "Developer",
        description: "Reduce SQL layout while protecting literals, identifiers and meaningful comments. Dialect policies are lexical checks, not complete server grammar validation.",
        input_label: "SQL source",
        input_hint: "Paste SQL or open a local UTF-8 file",
        fields: &SQL_MINIFY_FIELDS,
    },
];

pub fn format_structured(
    id: &str,
    input: &str,
    parameters: &Parameters,
) -> Result<MarkupResult, String> {
    if input.len() > MAX_STRUCTURED_INPUT_BYTES {
        return Err("Keep source within 256 KiB of UTF-8 text.".into());
    }
    if parameters.values().any(|value| value.len() > 128) {
        return Err("Formatting options must fit within 128 bytes each.".into());
    }
    let result = match id {
        "yaml-formatter" | "yaml-json" => {
            let converted = crate::yaml_sources::convert(id, input, parameters)?;
            let mut notes: Vec<String> = converted.notes.into_iter().map(str::to_owned).collect();
            notes.push("Scalar rules use JSON-compatible true, false, null and exact JSON numbers. Other plain values such as yes, on and dates stay strings.".into());
            notes.push(match converted.documents {
                0 => "Empty input; no documents processed.".into(),
                1 => "1 document processed.".into(),
                count => format!("{count} documents processed."),
            });
            MarkupResult {
                output: Output {
                    text: converted.text,
                    extension: converted.extension,
                },
                notes,
            }
        }
        "sql-formatter" | "sql-minifier" => {
            let options = crate::sql_sources::Options::for_route(id, parameters)?;
            let formatted = crate::sql_sources::format_sql(input, &options)?;
            MarkupResult {
                output: Output {
                    text: formatted.text,
                    extension: "sql",
                },
                notes: formatted.notes,
            }
        }
        _ => return Err("Unknown structured formatting tool.".into()),
    };
    if result.output.text.len() > MAX_STRUCTURED_OUTPUT_BYTES {
        return Err("Converted output exceeds 1 MiB.".into());
    }
    Ok(result)
}
pub fn run(id: &str, input: &str, parameters: &Parameters) -> Result<Output, String> {
    format_structured(id, input, parameters).map(|result| result.output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yaml_adapter_keeps_exact_export_separate_from_schema_and_document_notes() {
        let output = format_structured(
            "yaml-json",
            "a: 9007199254740993\n---\nb: yes\n",
            &Parameters::new(),
        )
        .expect("convert");
        assert_eq!(output.output.extension, "json");
        assert_eq!(
            output.output.text,
            "[\n  {\n    \"a\": 9007199254740993\n  },\n  {\n    \"b\": \"yes\"\n  }\n]"
        );
        assert!(
            output
                .notes
                .iter()
                .any(|note| note == "2 documents processed.")
        );
        assert!(output.notes.iter().any(|note| note.contains("comments")));
        assert!(!output.output.text.contains("documents processed"));
    }
    #[test]
    fn source_and_option_limits_reject_before_parser_dispatch() {
        let source = "x".repeat(MAX_STRUCTURED_INPUT_BYTES + 1);
        assert!(
            format_structured("yaml-json", &source, &Parameters::new())
                .expect_err("source bound")
                .contains("256 KiB")
        );
        let parameters = Parameters::from([("dialect".into(), "x".repeat(129))]);
        assert!(
            format_structured("sql-formatter", "SELECT 1", &parameters)
                .expect_err("option bound")
                .contains("128 bytes")
        );
    }
}
