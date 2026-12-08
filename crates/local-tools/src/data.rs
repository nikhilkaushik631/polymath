use crate::{Field, FieldKind, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

const MAX_CELLS: usize = 200_000;
const MAX_COLUMNS: usize = 2_048;
const MAX_NODES: usize = 20_000;
const DELIMITERS: &[&str] = &["Comma", "Tab", "Semicolon", "Pipe"];
const DELIMITER: Field = Field {
    key: "delimiter",
    label: "Input delimiter",
    default: "Comma",
    kind: FieldKind::Choice(DELIMITERS),
};
const TABLE: Field = Field {
    key: "table",
    label: "SQL table name",
    default: "records",
    kind: FieldKind::Text,
};
const OUTPUT_DELIMITER: Field = Field {
    key: "output_delimiter",
    label: "Output delimiter",
    default: "Comma",
    kind: FieldKind::Choice(DELIMITERS),
};
const INDENT: Field = Field {
    key: "indent",
    label: "Indentation",
    default: "2 spaces",
    kind: FieldKind::Choice(&["2 spaces", "4 spaces", "Tab"]),
};

const fn json_tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Data",
        description,
        input_label: "JSON input",
        input_hint: "Paste JSON to process locally",
        fields,
    }
}

const fn csv_tool(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Data",
        description,
        input_label: "Delimited text",
        input_hint: "First row: unique column names. Following rows: values.",
        fields,
    }
}

pub static TOOLS: &[Tool] = &[
    json_tool(
        "json-formatter",
        "JSON Formatter",
        "Format JSON with selectable indentation. Object keys are ordered alphabetically.",
        &[INDENT],
    ),
    json_tool(
        "json-minifier",
        "JSON Minifier",
        "Remove unnecessary whitespace while preserving JSON values.",
        &[],
    ),
    json_tool(
        "json-validator",
        "JSON Validator",
        "Check JSON syntax and show its root type and size.",
        &[],
    ),
    json_tool(
        "json-sort-keys",
        "Sort JSON Keys",
        "Sort object keys recursively, retaining array order.",
        &[INDENT],
    ),
    Tool {
        id: "json-escape",
        name: "JSON Escape",
        category: "Data",
        description: "Encode literal text as a quoted JSON string, including control characters.",
        input_label: "Text to quote",
        input_hint: "Paste literal text",
        fields: &[],
    },
    json_tool(
        "json-unescape",
        "JSON Unescape",
        "Decode one quoted JSON string into literal text.",
        &[],
    ),
    json_tool(
        "json-flatten",
        "Flatten JSON",
        "Flatten object properties to JSON Pointer keys. Arrays remain intact for an unambiguous round trip.",
        &[],
    ),
    json_tool(
        "json-unflatten",
        "Unflatten JSON",
        "Rebuild objects from JSON Pointer keys. Rejects overlapping or conflicting paths.",
        &[],
    ),
    json_tool(
        "json-path",
        "JSON Path Query",
        "Query properties, array indices and wildcards. Supports $.name, $[0], $['name'] and $[*]; no filters or recursive descent.",
        &[Field {
            key: "path",
            label: "JSON path",
            default: "$",
            kind: FieldKind::Text,
        }],
    ),
    json_tool(
        "json-schema",
        "JSON Schema Generator",
        "Infer a Draft 2020-12 schema from an example. All observed object properties are required; review it before use.",
        &[],
    ),
    json_tool(
        "json-diff",
        "JSON Diff",
        "Compare JSON values and produce an RFC 6902 patch from the input to the revised value. Changed arrays are replaced as a whole.",
        &[Field {
            key: "revised",
            label: "Revised JSON",
            default: "{}",
            kind: FieldKind::Multiline,
        }],
    ),
    json_tool(
        "json-to-typescript",
        "JSON to TypeScript",
        "Infer a TypeScript type from JSON examples. Arrays become unions of observed element types.",
        &[Field {
            key: "type_name",
            label: "Type name",
            default: "RecordData",
            kind: FieldKind::Text,
        }],
    ),
    json_tool(
        "json-to-csv",
        "JSON to CSV",
        "Convert an array of objects to a table. Missing values and null become empty cells; nested values become JSON text.",
        &[OUTPUT_DELIMITER],
    ),
    json_tool(
        "json-to-sql",
        "JSON to SQL INSERT",
        "Generate ANSI SQL inserts from an array of objects. Missing values become NULL; nested objects and arrays are rejected.",
        &[TABLE],
    ),
    csv_tool(
        "csv-formatter",
        "CSV Formatter",
        "Parse and rewrite a table with consistent quoting and LF line endings.",
        &[DELIMITER],
    ),
    csv_tool(
        "csv-validator",
        "CSV Validator",
        "Validate quoting, equal row lengths and unique, nonempty column names.",
        &[DELIMITER],
    ),
    csv_tool(
        "csv-analyzer",
        "CSV Analyzer",
        "Report row counts, missing cells, distinct values and text lengths by column. No type coercion is applied.",
        &[DELIMITER],
    ),
    csv_tool(
        "csv-missing",
        "Missing Value Analyzer",
        "Count empty and whitespace-only cells by column and list affected data-row numbers.",
        &[DELIMITER],
    ),
    csv_tool(
        "csv-cleaner",
        "CSV Cleaner",
        "Trim cell edges, remove empty rows or remove repeated rows while preserving the first occurrence.",
        &[
            DELIMITER,
            Field {
                key: "trim",
                label: "Trim cell edges",
                default: "Yes",
                kind: FieldKind::Choice(&["Yes", "No"]),
            },
            Field {
                key: "empty",
                label: "Remove empty rows",
                default: "Yes",
                kind: FieldKind::Choice(&["Yes", "No"]),
            },
            Field {
                key: "deduplicate",
                label: "Remove duplicate rows",
                default: "No",
                kind: FieldKind::Choice(&["Yes", "No"]),
            },
        ],
    ),
    csv_tool(
        "csv-delimiter-converter",
        "CSV Delimiter Converter",
        "Change a table's delimiter without splitting quoted fields or embedded line breaks.",
        &[DELIMITER, OUTPUT_DELIMITER],
    ),
    csv_tool(
        "csv-to-json",
        "CSV to JSON",
        "Convert each table row into an object. Cell values remain strings, preserving leading zeroes and identifiers.",
        &[DELIMITER],
    ),
    csv_tool(
        "csv-to-tsv",
        "CSV to TSV",
        "Convert comma-separated data to tab-separated data with quoted multiline cells preserved.",
        &[],
    ),
    csv_tool(
        "tsv-to-csv",
        "TSV to CSV",
        "Convert tab-separated data to comma-separated data with quoted multiline cells preserved.",
        &[],
    ),
    csv_tool(
        "csv-duplicates",
        "Duplicate Row Finder",
        "Compare complete rows exactly. Choose all duplicate rows, repeated copies, unique rows or a deduplicated table.",
        &[
            DELIMITER,
            Field {
                key: "mode",
                label: "Rows to return",
                default: "All duplicates",
                kind: FieldKind::Choice(&[
                    "All duplicates",
                    "Repeated copies",
                    "Unique only",
                    "Deduplicate",
                ]),
            },
        ],
    ),
    csv_tool(
        "csv-sort-filter",
        "Sort and Filter Data",
        "Filter one column by a literal substring, then sort as text or exact JSON decimals. Empty column name selects the first column; numeric exponents are limited to ±100,000.",
        &[
            DELIMITER,
            Field {
                key: "column",
                label: "Column name",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "contains",
                label: "Keep rows containing (empty keeps all)",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "case",
                label: "Match case",
                default: "Yes",
                kind: FieldKind::Choice(&["Yes", "No"]),
            },
            Field {
                key: "order",
                label: "Sort order",
                default: "Ascending",
                kind: FieldKind::Choice(&["Original", "Ascending", "Descending"]),
            },
            Field {
                key: "comparison",
                label: "Compare as",
                default: "Text",
                kind: FieldKind::Choice(&["Text", "Number"]),
            },
        ],
    ),
    csv_tool(
        "csv-split-column",
        "Column Splitter",
        "Split a column on a literal separator. The final part retains the remainder; missing parts become empty cells.",
        &[
            DELIMITER,
            Field {
                key: "column",
                label: "Column name (empty selects first)",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "separator",
                label: "Split separator",
                default: " ",
                kind: FieldKind::Text,
            },
            Field {
                key: "parts",
                label: "Number of parts (2–64)",
                default: "2",
                kind: FieldKind::Number,
            },
        ],
    ),
    csv_tool(
        "csv-merge-columns",
        "Column Merger",
        "Join selected columns in the supplied order. Use [] to select the first two columns.",
        &[
            DELIMITER,
            Field {
                key: "columns",
                label: "Column names as a JSON array",
                default: "[]",
                kind: FieldKind::Text,
            },
            Field {
                key: "separator",
                label: "Join separator",
                default: " ",
                kind: FieldKind::Text,
            },
            Field {
                key: "name",
                label: "New column name",
                default: "merged",
                kind: FieldKind::Text,
            },
            Field {
                key: "remove",
                label: "Remove original columns",
                default: "Yes",
                kind: FieldKind::Choice(&["Yes", "No"]),
            },
        ],
    ),
    csv_tool(
        "csv-to-sql",
        "CSV to SQL INSERT",
        "Generate ANSI SQL inserts with quoted identifiers. Every CSV cell is a text literal, including empty cells.",
        &[DELIMITER, TABLE],
    ),
    csv_tool(
        "sql-insert-generator",
        "SQL INSERT Generator",
        "Build ANSI SQL statements from a table with column headers. Strings and identifiers are escaped separately.",
        &[DELIMITER, TABLE],
    ),
    Tool {
        id: "sql-in-clause",
        name: "SQL IN Clause Generator",
        category: "Developer",
        description: "Build an IN clause from one value per line. Text is SQL-escaped; numeric mode accepts JSON numbers only.",
        input_label: "Values, one per line",
        input_hint: "One value per line",
        fields: &[Field {
            key: "kind",
            label: "Value type",
            default: "Text",
            kind: FieldKind::Choice(&["Text", "Number"]),
        }],
    },
];

struct BoundedWriter(Vec<u8>);

impl Write for BoundedWriter {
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

fn finish(writer: BoundedWriter, extension: &'static str) -> Result<Output, String> {
    String::from_utf8(writer.0)
        .map(|text| Output { text, extension })
        .map_err(|error| error.to_string())
}

fn json_output(value: &Value, indent: Option<&[u8]>) -> Result<Output, String> {
    let mut writer = BoundedWriter(Vec::new());
    if let Some(indent) = indent {
        let formatter = serde_json::ser::PrettyFormatter::with_indent(indent);
        let mut serializer = serde_json::Serializer::with_formatter(&mut writer, formatter);
        serde::Serialize::serialize(value, &mut serializer).map_err(|error| error.to_string())?;
    } else {
        serde_json::to_writer(&mut writer, value).map_err(|error| error.to_string())?;
    }
    finish(writer, "json")
}

fn parse_json(input: &str) -> Result<Value, String> {
    // Validate syntax before scanning string boundaries, without Value's
    // arbitrary-precision number sentinel interpreting a user object.
    serde_json::from_str::<serde::de::IgnoredAny>(input)
        .map_err(|error| format!("Invalid JSON: {error}"))?;
    // serde_json keeps the final value of duplicate keys. Reject them explicitly
    // rather than silently changing ambiguous source during a conversion.
    let bytes = input.as_bytes();
    let mut stack: Vec<Option<(BTreeSet<String>, bool)>> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => stack.push(Some((BTreeSet::new(), true))),
            b'[' => stack.push(None),
            b'}' | b']' => {
                stack.pop();
            }
            b':' => {
                if let Some(Some((_, key))) = stack.last_mut() {
                    *key = false;
                }
            }
            b',' => {
                if let Some(Some((_, key))) = stack.last_mut() {
                    *key = true;
                }
            }
            b'"' => {
                let start = index;
                index += 1;
                while index < bytes.len() {
                    if bytes[index] == b'\\' {
                        index += 2;
                        continue;
                    }
                    if bytes[index] == b'"' {
                        break;
                    }
                    index += 1;
                }
                if let Some(Some((seen, true))) = stack.last_mut() {
                    let key = serde_json::from_str::<String>(&input[start..=index])
                        .map_err(|e| e.to_string())?;
                    if key == "$serde_json::private::Number" {
                        return Err("Unsupported JSON property: $serde_json::private::Number is reserved by the number parser; the input was not converted.".into());
                    }
                    if !seen.insert(key.clone()) {
                        return Err(format!("Duplicate JSON property: {key}"));
                    }
                }
            }
            _ => {}
        }
        index += 1;
    }
    // Explicitly sort even if another workspace dependency enables serde_json's
    // preserve_order feature through Cargo feature unification.
    let mut value: Value =
        serde_json::from_str(input).map_err(|error| format!("Invalid JSON: {error}"))?;
    value.sort_all_objects();
    Ok(value)
}

fn delimiter(value: &str) -> Result<u8, String> {
    match value {
        "Comma" => Ok(b','),
        "Tab" => Ok(b'\t'),
        "Semicolon" => Ok(b';'),
        "Pipe" => Ok(b'|'),
        _ => Err("Choose Comma, Tab, Semicolon or Pipe.".into()),
    }
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn pointer_part(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

fn pointer_decode(key: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = key.chars();
    while let Some(c) = chars.next() {
        if c == '~' {
            result.push(match chars.next() {
                Some('0') => '~',
                Some('1') => '/',
                _ => return Err("JSON Pointer escapes must be ~0 or ~1.".into()),
            });
        } else {
            result.push(c);
        }
    }
    Ok(result)
}

fn visit_node(budget: &mut usize) -> Result<(), String> {
    *budget += 1;
    if *budget > MAX_NODES {
        Err("This operation supports at most 20,000 JSON nodes.".into())
    } else {
        Ok(())
    }
}

fn flatten(
    value: &Value,
    path: &str,
    depth: usize,
    out: &mut Map<String, Value>,
    budget: &mut usize,
    bytes: &mut usize,
) -> Result<(), String> {
    if depth > 64 {
        return Err("Flatten supports at most 64 path segments.".into());
    }
    visit_node(budget)?;
    if let Value::Object(object) = value
        && !object.is_empty()
    {
        for (key, value) in object {
            let child = format!("{path}/{}", pointer_part(key));
            if child.len() > MAX_OUTPUT_BYTES {
                return Err("Flattened path is too large.".into());
            }
            flatten(value, &child, depth + 1, out, budget, bytes)?;
        }
    } else {
        *bytes = bytes.saturating_add(path.len());
        if *bytes > MAX_OUTPUT_BYTES {
            return Err("Flattened paths exceed the 4 MiB limit.".into());
        }
        out.insert(path.to_owned(), value.clone());
    }
    Ok(())
}

fn unflatten(value: Value) -> Result<Value, String> {
    let Value::Object(entries) = value else {
        return Err("Enter an object whose keys are JSON Pointers.".into());
    };
    if let Some(root) = entries.get("") {
        if entries.len() != 1 {
            return Err("The root pointer cannot be combined with other paths.".into());
        }
        return Ok(root.clone());
    }
    let mut result = Value::Object(Map::new());
    let mut leaves = BTreeSet::new();
    for (path, value) in entries {
        if !path.starts_with('/') {
            return Err("Each path must start with /, or be the empty root pointer.".into());
        }
        let parts = path[1..]
            .split('/')
            .map(pointer_decode)
            .collect::<Result<Vec<_>, _>>()?;
        if parts.len() > 64 {
            return Err("Unflatten supports at most 64 path segments.".into());
        }
        let mut current = &mut result;
        let mut prefix = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            prefix.push(part.clone());
            if leaves.contains(&prefix) {
                return Err(format!("Conflicting flattened path: {path}"));
            }
            let Value::Object(object) = current else {
                return Err(format!("Conflicting flattened path: {path}"));
            };
            if index + 1 == parts.len() {
                if object.contains_key(part) {
                    return Err(format!("Overlapping flattened path: {path}"));
                }
                object.insert(part.clone(), value.clone());
                leaves.insert(prefix.clone());
                break;
            }
            current = object
                .entry(part.clone())
                .or_insert_with(|| Value::Object(Map::new()));
        }
    }
    Ok(result)
}

enum PathStep {
    Key(String),
    Index(usize),
    Wildcard,
}

fn path_steps(path: &str) -> Result<Vec<PathStep>, String> {
    let mut rest = path
        .trim()
        .strip_prefix('$')
        .ok_or("A JSON path must start with $.")?;
    let mut steps = Vec::new();
    while !rest.is_empty() {
        if steps.len() >= 64 {
            return Err("Use at most 64 path segments.".into());
        }
        if let Some(next) = rest.strip_prefix('.') {
            let end = next.find(['.', '[']).unwrap_or(next.len());
            let key = &next[..end];
            if key.is_empty() || key.chars().any(char::is_whitespace) {
                return Err("Use bracket quotes for special property names; recursive descent is not supported.".into());
            }
            steps.push(if key == "*" {
                PathStep::Wildcard
            } else {
                PathStep::Key(key.to_owned())
            });
            rest = &next[end..];
        } else if let Some(next) = rest.strip_prefix('[') {
            if next.starts_with(['\'', '"']) {
                let quote = next.as_bytes()[0];
                let mut escaped = false;
                let mut close = None;
                for (i, byte) in next.bytes().enumerate().skip(1) {
                    if escaped {
                        escaped = false;
                        continue;
                    }
                    if byte == b'\\' {
                        escaped = true;
                        continue;
                    }
                    if byte == quote {
                        close = Some(i);
                        break;
                    }
                }
                let close = close.ok_or("Unclosed quoted property name.")?;
                let literal = &next[..=close];
                let key = if quote == b'"' {
                    serde_json::from_str::<String>(literal).map_err(|e| e.to_string())?
                } else {
                    let mut key = String::new();
                    let mut chars = literal[1..literal.len() - 1].chars();
                    while let Some(c) = chars.next() {
                        if c == '\\' {
                            match chars.next() {
                                Some(c @ ('\'' | '\\')) => key.push(c),
                                _ => return Err("Single-quoted properties accept only escaped quotes and backslashes. Use JSON double quotes for other escapes.".into()),
                            }
                        } else {
                            key.push(c);
                        }
                    }
                    key
                };
                rest = next[close + 1..]
                    .strip_prefix(']')
                    .ok_or("Expected ] after the property name.")?;
                steps.push(PathStep::Key(key));
            } else {
                let end = next.find(']').ok_or("Missing ] in JSON path.")?;
                let index = &next[..end];
                steps.push(if index == "*" { PathStep::Wildcard } else { PathStep::Index(index.parse::<usize>().map_err(|_| "Use a nonnegative array index or *; filters and slices are not supported.")?) });
                rest = &next[end + 1..];
            }
        } else {
            return Err("Expected a .property or [index] path segment.".into());
        }
    }
    Ok(steps)
}

fn query<'a>(value: &'a Value, path: &str) -> Result<Vec<&'a Value>, String> {
    let mut matches = vec![value];
    for step in path_steps(path)? {
        let mut next = Vec::new();
        for value in matches {
            match &step {
                PathStep::Key(key) => {
                    if let Some(value) = value.as_object().and_then(|o| o.get(key)) {
                        next.push(value);
                    }
                }
                PathStep::Index(index) => {
                    if let Some(value) = value.as_array().and_then(|a| a.get(*index)) {
                        next.push(value);
                    }
                }
                PathStep::Wildcard => match value {
                    Value::Array(values) => next.extend(values),
                    Value::Object(values) => next.extend(values.values()),
                    _ => {}
                },
            }
            if next.len() > MAX_NODES {
                return Err("The query matched more than 20,000 values.".into());
            }
        }
        matches = next;
    }
    Ok(matches)
}

fn schema(value: &Value, budget: &mut usize) -> Result<Value, String> {
    visit_node(budget)?;
    match value {
        Value::Object(object) => {
            let mut properties = Map::new();
            for (key, value) in object {
                properties.insert(key.clone(), schema(value, budget)?);
            }
            Ok(
                json!({"type":"object", "properties":properties, "required":object.keys().collect::<Vec<_>>()}),
            )
        }
        Value::Array(array) => {
            let mut variants = Vec::new();
            for item in array {
                let item = schema(item, budget)?;
                if !variants.contains(&item) {
                    variants.push(item);
                }
                if variants.len() > 256 {
                    return Err(
                        "More than 256 distinct array schemas; use a representative sample.".into(),
                    );
                }
            }
            let items = match variants.len() {
                0 => json!({}),
                1 => variants.remove(0),
                _ => json!({"anyOf":variants}),
            };
            Ok(json!({"type":"array","items":items}))
        }
        _ => Ok(json!({"type":json_type(value)})),
    }
}

fn diff(
    before: &Value,
    after: &Value,
    path: &str,
    result: &mut Vec<Value>,
    budget: &mut usize,
    path_bytes: &mut usize,
) -> Result<(), String> {
    visit_node(budget)?;
    if before == after {
        return Ok(());
    }
    if let (Value::Object(before), Value::Object(after)) = (before, after) {
        for key in before.keys().filter(|key| !after.contains_key(*key)) {
            let next = format!("{path}/{}", pointer_part(key));
            count_path_bytes(path_bytes, next.len())?;
            result.push(json!({"op":"remove","path":next}));
        }
        for (key, value) in after {
            let next = format!("{path}/{}", pointer_part(key));
            if let Some(before) = before.get(key) {
                diff(before, value, &next, result, budget, path_bytes)?;
            } else {
                count_path_bytes(path_bytes, next.len())?;
                result.push(json!({"op":"add","path":next,"value":value}));
            }
        }
    } else {
        count_path_bytes(path_bytes, path.len())?;
        result.push(json!({"op":"replace","path":path,"value":after}));
    }
    if result.len() > MAX_NODES {
        return Err("Diff has more than 20,000 changes.".into());
    }
    Ok(())
}

fn count_path_bytes(total: &mut usize, amount: usize) -> Result<(), String> {
    *total = total.saturating_add(amount);
    if *total > MAX_OUTPUT_BYTES {
        Err("Diff paths exceed the 4 MiB limit.".into())
    } else {
        Ok(())
    }
}

fn typescript(value: &Value, budget: &mut usize) -> Result<String, String> {
    visit_node(budget)?;
    let result = match value {
        Value::Null => "null".into(),
        Value::Bool(_) => "boolean".into(),
        Value::Number(_) => "number".into(),
        Value::String(_) => "string".into(),
        Value::Array(values) => {
            let mut variants = BTreeSet::new();
            for value in values {
                variants.insert(typescript(value, budget)?);
                if variants.len() > 256 {
                    return Err(
                        "More than 256 distinct element types; use a representative sample.".into(),
                    );
                }
            }
            if variants.is_empty() {
                "unknown[]".into()
            } else {
                format!(
                    "Array<{}>",
                    variants.into_iter().collect::<Vec<_>>().join(" | ")
                )
            }
        }
        Value::Object(object) => {
            let mut fields = String::from("{ ");
            for (key, value) in object {
                let quoted = serde_json::to_string(key).map_err(|e| e.to_string())?;
                let field = format!("{quoted}: {}; ", typescript(value, budget)?);
                if fields.len().saturating_add(field.len()) > MAX_OUTPUT_BYTES {
                    return Err("Generated type is too large.".into());
                }
                fields.push_str(&field);
            }
            fields.push('}');
            fields
        }
    };
    if result.len() > MAX_OUTPUT_BYTES {
        return Err("Generated type is too large.".into());
    }
    Ok(result)
}

#[derive(Debug)]
struct Table {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn check_headers(headers: &[String]) -> Result<(), String> {
    if headers.is_empty() || headers.len() > MAX_COLUMNS {
        return Err("Use between 1 and 2,048 columns.".into());
    }
    let mut seen = BTreeSet::new();
    for header in headers {
        if header.trim().is_empty() {
            return Err("Column names must not be empty.".into());
        }
        if !seen.insert(header) {
            return Err(format!("Duplicate column name: {header}"));
        }
    }
    Ok(())
}

// csv's parser intentionally accepts malformed quotes. Validate them first so
// utility transformations do not silently repair or discard the user's bytes.
fn check_csv_quotes(input: &str, delimiter: u8) -> Result<(), String> {
    enum State {
        Start,
        Plain,
        Quoted,
        Closed,
    }
    let mut state = State::Start;
    let bytes = input.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        state = match state {
            State::Start => match byte {
                b'"' => State::Quoted,
                b'\r' | b'\n' => State::Start,
                _ if byte == delimiter => State::Start,
                _ => State::Plain,
            },
            State::Plain => match byte {
                b'"' => {
                    return Err(
                        "A quote inside an unquoted field must be escaped in a quoted field."
                            .into(),
                    );
                }
                b'\r' | b'\n' => State::Start,
                _ if byte == delimiter => State::Start,
                _ => State::Plain,
            },
            State::Quoted => {
                if byte == b'"' {
                    State::Closed
                } else {
                    State::Quoted
                }
            }
            State::Closed => match byte {
                b'"' => State::Quoted,
                b'\r' | b'\n' => State::Start,
                _ if byte == delimiter => State::Start,
                _ => return Err("Unexpected text after a closing CSV quote.".into()),
            },
        };
        index += 1;
    }
    if matches!(state, State::Quoted) {
        return Err("Unclosed quoted CSV field.".into());
    }
    Ok(())
}

fn read_table(input: &str, delimiter: u8) -> Result<Table, String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    check_csv_quotes(input, delimiter)?;
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(false)
        .from_reader(input.as_bytes());
    let headers = reader
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    check_headers(&headers)?;
    let mut rows = Vec::new();
    for row in reader.records() {
        let row = row.map_err(|e| format!("Invalid table: {e}"))?;
        if (rows.len() + 2).saturating_mul(headers.len()) > MAX_CELLS {
            return Err("Use at most 200,000 cells, including headers.".into());
        }
        rows.push(row.iter().map(str::to_owned).collect());
    }
    Ok(Table { headers, rows })
}

fn write_table(table: &Table, delimiter: u8) -> Result<Output, String> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .terminator(csv::Terminator::Any(b'\n'))
        .from_writer(BoundedWriter(Vec::new()));
    writer
        .write_record(&table.headers)
        .map_err(|e| e.to_string())?;
    for row in &table.rows {
        writer.write_record(row).map_err(|e| e.to_string())?;
    }
    let writer = writer.into_inner().map_err(|e| e.to_string())?;
    finish(writer, if delimiter == b'\t' { "tsv" } else { "csv" })
}

fn column_index(table: &Table, name: &str) -> Result<usize, String> {
    if name.is_empty() {
        return Ok(0);
    }
    table
        .headers
        .iter()
        .position(|h| h == name)
        .ok_or_else(|| format!("Column not found: {name}"))
}

struct Decimal {
    negative: bool,
    digits: String,
    magnitude: i64,
}

impl Decimal {
    fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        if !parse_json(text)?.is_number() {
            return Err(format!("Not a decimal number: {text}"));
        }
        let negative = text.starts_with('-');
        let text = text.strip_prefix('-').unwrap_or(text);
        let (mantissa, exponent) = if let Some((left, right)) = text.split_once(['e', 'E']) {
            let exponent = right
                .parse::<i64>()
                .map_err(|_| "Numeric sort exponents must be between -100,000 and 100,000.")?;
            if !(-100_000..=100_000).contains(&exponent) {
                return Err("Numeric sort exponents must be between -100,000 and 100,000.".into());
            }
            (left, exponent)
        } else {
            (text, 0)
        };
        let fraction = mantissa.split_once('.').map_or(0, |(_, right)| right.len()) as i64;
        let digits = mantissa.chars().filter(|c| *c != '.').collect::<String>();
        let significant = digits.trim_start_matches('0');
        if significant.is_empty() {
            return Ok(Self {
                negative: false,
                digits: String::new(),
                magnitude: 0,
            });
        }
        Ok(Self {
            negative,
            magnitude: significant.len() as i64 + exponent - fraction,
            digits: significant.trim_end_matches('0').to_owned(),
        })
    }

    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self.digits.is_empty(), other.digits.is_empty()) {
            (true, true) => return Ordering::Equal,
            (true, false) => {
                return if other.negative {
                    Ordering::Greater
                } else {
                    Ordering::Less
                };
            }
            (false, true) => {
                return if self.negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            _ => {}
        }
        if self.negative != other.negative {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let magnitude = self.magnitude.cmp(&other.magnitude);
        let ordering = if magnitude == Ordering::Equal {
            let count = self.digits.len().max(other.digits.len());
            self.digits
                .bytes()
                .chain(std::iter::repeat(b'0'))
                .take(count)
                .cmp(
                    other
                        .digits
                        .bytes()
                        .chain(std::iter::repeat(b'0'))
                        .take(count),
                )
        } else {
            magnitude
        };
        if self.negative {
            ordering.reverse()
        } else {
            ordering
        }
    }
}

fn table_json(table: &Table) -> Result<Output, String> {
    let mut writer = BoundedWriter(Vec::new());
    writer.write_all(b"[\n").map_err(|e| e.to_string())?;
    for (index, row) in table.rows.iter().enumerate() {
        if index > 0 {
            writer.write_all(b",\n").map_err(|e| e.to_string())?;
        }
        // Serialize one row at a time. Repeating very long headers across many
        // rows must hit the output cap before constructing a huge JSON value.
        let object = table
            .headers
            .iter()
            .zip(row.iter())
            .collect::<BTreeMap<_, _>>();
        serde_json::to_writer(&mut writer, &object).map_err(|e| e.to_string())?;
    }
    writer.write_all(b"\n]\n").map_err(|e| e.to_string())?;
    finish(writer, "json")
}

fn analyze(table: &Table, missing_only: bool) -> Value {
    let columns = table.headers.iter().enumerate().map(|(index, name)| {
        let values = table.rows.iter().map(|row| row[index].as_str()).collect::<Vec<_>>();
        let missing = values.iter().enumerate().filter(|(_, value)| value.trim().is_empty()).map(|(row, _)| row + 1).collect::<Vec<_>>();
        if missing_only { json!({"column":name,"missing":missing.len(),"data_rows":missing}) }
        else {
            let distinct = values.iter().collect::<BTreeSet<_>>().len();
            let lengths = values.iter().map(|s| s.chars().count()).collect::<Vec<_>>();
            json!({"column":name,"missing":missing.len(),"distinct":distinct,"min_characters":lengths.iter().min(),"max_characters":lengths.iter().max()})
        }
    }).collect::<Vec<_>>();
    json!({"rows":table.rows.len(),"column_count":table.headers.len(),"columns":columns})
}

type JsonRows<'a> = (Vec<String>, Vec<&'a Map<String, Value>>);

fn json_rows(value: &Value) -> Result<JsonRows<'_>, String> {
    let array = value.as_array().ok_or("Enter a JSON array of objects.")?;
    let mut headers = BTreeSet::new();
    let mut rows = Vec::new();
    for value in array {
        let object = value
            .as_object()
            .ok_or("Every array entry must be an object.")?;
        headers.extend(object.keys().cloned());
        if headers.len() > MAX_COLUMNS
            || (array.len() + 1).saturating_mul(headers.len()) > MAX_CELLS
        {
            return Err("Use at most 2,048 columns and 200,000 cells.".into());
        }
        rows.push(object);
    }
    let headers = headers.into_iter().collect::<Vec<_>>();
    check_headers(&headers)?;
    Ok((headers, rows))
}

fn sql_identifier(value: &str) -> Result<String, String> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err("SQL identifiers must be nonempty and contain no control characters.".into());
    }
    Ok(format!("\"{}\"", value.replace('"', "\"\"")))
}

fn sql_text(value: &str) -> Result<String, String> {
    if value.contains('\0') {
        return Err("SQL text literals cannot contain a NUL character.".into());
    }
    Ok(format!("'{}'", value.replace('\'', "''")))
}

fn sql_value(value: &Value) -> Result<String, String> {
    match value {
        Value::Null => Ok("NULL".into()),
        Value::Bool(true) => Ok("TRUE".into()),
        Value::Bool(false) => Ok("FALSE".into()),
        Value::Number(number) => Ok(number.to_string()),
        Value::String(text) => sql_text(text),
        _ => Err(
            "SQL conversion accepts scalar cells only; flatten nested objects or arrays first."
                .into(),
        ),
    }
}

fn sql_insert<'a>(
    headers: &[String],
    rows: impl Iterator<Item = Vec<&'a Value>>,
    table: &str,
) -> Result<Output, String> {
    let table = sql_identifier(table)?;
    let columns = headers
        .iter()
        .map(|s| sql_identifier(s))
        .collect::<Result<Vec<_>, _>>()?
        .join(", ");
    let mut writer = BoundedWriter(Vec::new());
    for row in rows {
        let values = row
            .into_iter()
            .map(sql_value)
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        writeln!(writer, "INSERT INTO {table} ({columns}) VALUES ({values});")
            .map_err(|e| e.to_string())?;
    }
    finish(writer, "sql")
}

fn transform_table(
    id: &str,
    mut table: Table,
    params: &Parameters,
    source_delimiter: u8,
) -> Result<Output, String> {
    match id {
        "csv-validator" => {
            return json_output(
                &json!({"valid":true,"rows":table.rows.len(),"columns":table.headers}),
                Some(b"  "),
            );
        }
        "csv-analyzer" | "csv-missing" => {
            return json_output(&analyze(&table, id == "csv-missing"), Some(b"  "));
        }
        "csv-to-json" => {
            return table_json(&table);
        }
        "csv-to-sql" | "sql-insert-generator" => {
            let values = table
                .rows
                .iter()
                .map(|row| row.iter().cloned().map(Value::String).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            return sql_insert(
                &table.headers,
                values.iter().map(|row| row.iter().collect()),
                parameter(params, "table", "records"),
            );
        }
        "csv-cleaner" => {
            if parameter(params, "trim", "Yes") == "Yes" {
                for header in &mut table.headers {
                    *header = header.trim().to_owned();
                }
                check_headers(&table.headers)?;
                for row in &mut table.rows {
                    for cell in row {
                        *cell = cell.trim().to_owned();
                    }
                }
            }
            if parameter(params, "empty", "Yes") == "Yes" {
                table
                    .rows
                    .retain(|row| row.iter().any(|cell| !cell.trim().is_empty()));
            }
            if parameter(params, "deduplicate", "No") == "Yes" {
                let mut seen = BTreeSet::new();
                table.rows.retain(|row| seen.insert(row.clone()));
            }
        }
        "csv-duplicates" => {
            let mut counts = BTreeMap::new();
            for row in &table.rows {
                *counts.entry(row.clone()).or_insert(0usize) += 1;
            }
            let mut seen = BTreeSet::new();
            let mode = parameter(params, "mode", "All duplicates");
            table.rows.retain(|row| match mode {
                "All duplicates" => counts.get(row).copied().unwrap_or(0) > 1,
                "Unique only" => counts.get(row).copied().unwrap_or(0) == 1,
                "Repeated copies" => !seen.insert(row.clone()),
                _ => seen.insert(row.clone()),
            });
        }
        "csv-sort-filter" => {
            let index = column_index(&table, parameter(params, "column", ""))?;
            let needle = parameter(params, "contains", "");
            if parameter(params, "case", "Yes") == "Yes" {
                table.rows.retain(|row| row[index].contains(needle));
            } else {
                let needle = needle.to_lowercase();
                table
                    .rows
                    .retain(|row| row[index].to_lowercase().contains(&needle));
            }
            let order = parameter(params, "order", "Ascending");
            if order != "Original" {
                if parameter(params, "comparison", "Text") == "Number" {
                    let mut numeric = Vec::new();
                    for row in table.rows {
                        let number = Decimal::parse(&row[index])?;
                        numeric.push((number, row));
                    }
                    numeric.sort_by(|a, b| {
                        if order == "Descending" {
                            b.0.cmp(&a.0)
                        } else {
                            a.0.cmp(&b.0)
                        }
                    });
                    table.rows = numeric.into_iter().map(|(_, row)| row).collect();
                } else {
                    table.rows.sort_by(|a, b| {
                        if order == "Descending" {
                            b[index].cmp(&a[index])
                        } else {
                            a[index].cmp(&b[index])
                        }
                    });
                }
            }
        }
        "csv-split-column" => {
            let index = column_index(&table, parameter(params, "column", ""))?;
            let separator = parameter(params, "separator", " ");
            if separator.is_empty() {
                return Err("Enter a nonempty split separator.".into());
            }
            let parts = parameter(params, "parts", "2")
                .parse::<usize>()
                .map_err(|_| "Number of parts must be an integer from 2 to 64.")?;
            if !(2..=64).contains(&parts) {
                return Err("Use between 2 and 64 parts.".into());
            }
            if (table.rows.len() + 1).saturating_mul(table.headers.len() + parts - 1) > MAX_CELLS {
                return Err("Splitting would exceed 200,000 cells.".into());
            }
            if table.headers[index].len().saturating_mul(parts) > MAX_OUTPUT_BYTES {
                return Err("Generated column names would be too large.".into());
            }
            let names = (1..=parts)
                .map(|n| format!("{}_{n}", table.headers[index]))
                .collect::<Vec<_>>();
            table.headers.splice(index..=index, names);
            check_headers(&table.headers)?;
            for row in &mut table.rows {
                let mut values = row[index]
                    .splitn(parts, separator)
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                values.resize(parts, String::new());
                row.splice(index..=index, values);
            }
        }
        "csv-merge-columns" => {
            let names = serde_json::from_str::<Vec<String>>(parameter(params, "columns", "[]"))
                .map_err(|_| "Enter column names as a JSON array of strings.")?;
            if names.iter().any(String::is_empty) {
                return Err(
                    "Select column names explicitly, or use [] for the first two columns.".into(),
                );
            }
            let indices = if names.is_empty() {
                (0..table.headers.len().min(2)).collect::<Vec<_>>()
            } else {
                names
                    .iter()
                    .map(|name| column_index(&table, name))
                    .collect::<Result<Vec<_>, _>>()?
            };
            if indices.len() < 2 || indices.iter().collect::<BTreeSet<_>>().len() != indices.len() {
                return Err("Select at least two different columns.".into());
            }
            let name = parameter(params, "name", "merged").to_owned();
            let remove = parameter(params, "remove", "Yes") == "Yes";
            let separator = parameter(params, "separator", " ");
            let added = separator
                .len()
                .saturating_mul(indices.len() - 1)
                .saturating_mul(table.rows.len());
            if added > MAX_OUTPUT_BYTES {
                return Err("The join separator would make the result too large.".into());
            }
            let keep = (0..table.headers.len())
                .filter(|i| !remove || !indices.contains(i))
                .collect::<Vec<_>>();
            let mut headers = keep
                .iter()
                .map(|i| table.headers[*i].clone())
                .collect::<Vec<_>>();
            headers.push(name);
            check_headers(&headers)?;
            let mut total = 0usize;
            let mut rows = Vec::new();
            for row in table.rows {
                let joined = indices
                    .iter()
                    .map(|i| row[*i].as_str())
                    .collect::<Vec<_>>()
                    .join(separator);
                let mut next = keep.iter().map(|i| row[*i].clone()).collect::<Vec<_>>();
                total = total
                    .saturating_add(joined.len())
                    .saturating_add(next.iter().map(String::len).sum::<usize>());
                if total > MAX_OUTPUT_BYTES {
                    return Err("Merged table exceeds the 4 MiB limit.".into());
                }
                next.push(joined);
                rows.push(next);
            }
            table = Table { headers, rows };
        }
        _ => {}
    }
    let output_delimiter = match id {
        "csv-to-tsv" => b'\t',
        "tsv-to-csv" => b',',
        "csv-delimiter-converter" => delimiter(parameter(params, "output_delimiter", "Comma"))?,
        _ => source_delimiter,
    };
    write_table(&table, output_delimiter)
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    if id == "json-escape" {
        return json_output(&Value::String(input.to_owned()), None);
    }
    if id == "sql-in-clause" {
        if input.is_empty() {
            return Err("Enter at least one value.".into());
        }
        let mut writer = BoundedWriter(Vec::new());
        writer.write_all(b"IN (").map_err(|e| e.to_string())?;
        for (index, line) in input.lines().enumerate() {
            if index > 0 {
                writer.write_all(b", ").map_err(|e| e.to_string())?;
            }
            let value = if parameter(params, "kind", "Text") == "Number" {
                let value = parse_json(line.trim())?;
                if !value.is_number() {
                    return Err(format!("Line {} is not a JSON number.", index + 1));
                }
                value.to_string()
            } else {
                sql_text(line)?
            };
            writer
                .write_all(value.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        writer.write_all(b")").map_err(|e| e.to_string())?;
        return finish(writer, "sql");
    }
    if id.starts_with("csv-") || matches!(id, "tsv-to-csv" | "sql-insert-generator") {
        let source_delimiter = if id == "tsv-to-csv" {
            b'\t'
        } else if id == "csv-to-tsv" {
            b','
        } else {
            delimiter(parameter(params, "delimiter", "Comma"))?
        };
        return transform_table(
            id,
            read_table(input, source_delimiter)?,
            params,
            source_delimiter,
        );
    }
    let value = parse_json(input)?;
    let indent: &[u8] = match parameter(params, "indent", "2 spaces") {
        "4 spaces" => b"    ",
        "Tab" => b"\t",
        _ => b"  ",
    };
    match id {
        "json-formatter" | "json-sort-keys" => json_output(&value, Some(indent)),
        "json-minifier" => json_output(&value, None),
        "json-validator" => json_output(
            &json!({"valid":true,"root_type":json_type(&value),"input_bytes":input.len()}),
            Some(b"  "),
        ),
        "json-unescape" => match value {
            Value::String(text) => Ok(Output::text(text)),
            _ => Err("Enter one quoted JSON string, not an object or array.".into()),
        },
        "json-flatten" => {
            let mut map = Map::new();
            flatten(&value, "", 0, &mut map, &mut 0, &mut 0)?;
            json_output(&Value::Object(map), Some(b"  "))
        }
        "json-unflatten" => json_output(&unflatten(value)?, Some(b"  ")),
        "json-path" => {
            let result = query(&value, parameter(params, "path", "$"))?;
            json_output(
                &Value::Array(result.into_iter().cloned().collect()),
                Some(b"  "),
            )
        }
        "json-schema" => {
            let mut result = schema(&value, &mut 0)?;
            if let Value::Object(object) = &mut result {
                object.insert(
                    "$schema".into(),
                    Value::String("https://json-schema.org/draft/2020-12/schema".into()),
                );
            }
            json_output(&result, Some(b"  "))
        }
        "json-diff" => {
            let revised = parse_json(parameter(params, "revised", "{}"))?;
            let mut result = Vec::new();
            diff(&value, &revised, "", &mut result, &mut 0, &mut 0)?;
            json_output(&Value::Array(result), Some(b"  "))
        }
        "json-to-typescript" => {
            let name = parameter(params, "type_name", "RecordData");
            let mut chars = name.chars();
            if !chars
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
                || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
            {
                return Err(
                    "Use an ASCII TypeScript identifier, starting with a letter, _ or $.".into(),
                );
            }
            if [
                "string",
                "number",
                "boolean",
                "null",
                "undefined",
                "any",
                "never",
                "unknown",
                "type",
                "interface",
                "class",
                "default",
                "export",
                "import",
                "const",
                "let",
                "var",
                "break",
                "case",
                "catch",
                "continue",
                "debugger",
                "delete",
                "do",
                "else",
                "enum",
                "extends",
                "false",
                "finally",
                "for",
                "function",
                "if",
                "in",
                "instanceof",
                "new",
                "return",
                "super",
                "switch",
                "this",
                "throw",
                "true",
                "try",
                "typeof",
                "void",
                "while",
                "with",
                "yield",
                "await",
                "implements",
                "package",
                "private",
                "protected",
                "public",
                "static",
            ]
            .contains(&name)
            {
                return Err("Choose a type name that is not a reserved word.".into());
            }
            Ok(Output {
                text: format!("export type {name} = {};\n", typescript(&value, &mut 0)?),
                extension: "ts",
            })
        }
        "json-to-csv" => {
            let (headers, rows) = json_rows(&value)?;
            let rows = rows
                .into_iter()
                .map(|row| {
                    headers
                        .iter()
                        .map(|key| match row.get(key) {
                            None | Some(Value::Null) => String::new(),
                            Some(Value::String(text)) => text.clone(),
                            Some(value) => value.to_string(),
                        })
                        .collect()
                })
                .collect();
            write_table(
                &Table { headers, rows },
                delimiter(parameter(params, "output_delimiter", "Comma"))?,
            )
        }
        "json-to-sql" => {
            let (headers, rows) = json_rows(&value)?;
            sql_insert(
                &headers,
                rows.into_iter().map(|row| {
                    headers
                        .iter()
                        .map(|key| row.get(key).unwrap_or(&Value::Null))
                        .collect()
                }),
                parameter(params, "table", "records"),
            )
        }
        _ => Err("This data tool is unavailable.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn result(id: &str, input: &str, fields: &[(&str, &str)]) -> String {
        run(id, input, &params(fields))
            .expect("tool should succeed")
            .text
    }

    #[test]
    fn json_format_preserves_large_numbers_and_control_characters() {
        let input = r#"{"big":123456789012345678901234567890,"s":"line\n\u0000"}"#;
        let out = result("json-formatter", input, &[]);
        assert!(out.contains("123456789012345678901234567890"));
        assert_eq!(
            parse_json(input).expect("JSON"),
            parse_json(&out).expect("JSON")
        );
        assert_eq!(
            result(
                "json-unescape",
                &result("json-escape", "a\n\"b\0", &[]),
                &[]
            ),
            "a\n\"b\0"
        );
    }

    #[test]
    fn pointer_flatten_round_trip_preserves_numeric_keys_arrays_and_empty_objects() {
        let input = r#"{"0":{"a/b":{"~":[]}},"empty":{},"arr":[{"nested":1}],"":true}"#;
        let flat = result("json-flatten", input, &[]);
        assert!(flat.contains("/0/a~1b/~0"));
        assert_eq!(
            parse_json(&result("json-unflatten", &flat, &[])).expect("JSON"),
            parse_json(input).expect("JSON")
        );
        assert!(
            run(
                "json-unflatten",
                r#"{"/a":{},"/a/b":1}"#,
                &Parameters::new()
            )
            .is_err()
        );
        assert!(run("json-unflatten", r#"{"/a~2b":1}"#, &Parameters::new()).is_err());
    }

    #[test]
    fn path_query_supports_special_properties_and_rejects_unsupported_syntax() {
        let input = r#"{"a.b":[{"x":1},{"x":2}],"a]b":3}"#;
        assert_eq!(
            parse_json(&result("json-path", input, &[("path", "$['a.b'][*].x")])).expect("JSON"),
            json!([1, 2])
        );
        assert_eq!(
            parse_json(&result("json-path", input, &[("path", "$[\"a]b\"]")])).expect("JSON"),
            json!([3])
        );
        assert!(run("json-path", input, &params(&[("path", "$..x")])).is_err());
        assert!(run("json-path", input, &params(&[("path", "$[?(@.x)]")])).is_err());
    }

    #[test]
    fn csv_round_trip_preserves_quoted_delimiters_newlines_and_identifiers() {
        let input = "id,note\r\n001,\"a,b\nline \"\"two\"\"\"\r\n";
        let tsv = result("csv-to-tsv", input, &[]);
        let back = result("tsv-to-csv", &tsv, &[]);
        assert_eq!(
            read_table(&back, b',').expect("table").rows,
            read_table(input, b',').expect("table").rows
        );
        let json = parse_json(&result("csv-to-json", input, &[])).expect("JSON");
        assert_eq!(json[0]["id"], "001");
        assert_eq!(json[0]["note"], "a,b\nline \"two\"");
    }

    #[test]
    fn csv_rejects_ambiguous_headers_broken_quotes_and_ragged_records() {
        for input in [
            "a,a\n1,2",
            "a,\n1,2",
            "a,b\n1",
            "a\n\"unterminated",
            "a\n\"quoted\"tail",
            "a\nnot\"quoted",
        ] {
            assert!(
                run("csv-validator", input, &Parameters::new()).is_err(),
                "{input:?}"
            );
        }
        assert!(run("csv-validator", "a,b\n\"a\"\"b\",c", &Parameters::new()).is_ok());
    }

    #[test]
    fn csv_transformations_do_not_mutate_the_source_or_discard_split_remainders() {
        let input = "person,score\nAda Lovelace Byron,10\nGrace Hopper,2\n";
        let split = result("csv-split-column", input, &[("column", "person")]);
        let split = read_table(&split, b',').expect("table");
        assert_eq!(split.rows[0], vec!["Ada", "Lovelace Byron", "10"]);
        let sorted = result(
            "csv-sort-filter",
            input,
            &[("column", "score"), ("comparison", "Number")],
        );
        assert_eq!(
            read_table(&sorted, b',').expect("table").rows[0][0],
            "Grace Hopper"
        );
        assert!(input.starts_with("person,score\nAda"));
        let merged = result(
            "csv-merge-columns",
            "first,last,age\nAda,Lovelace,36\n",
            &[("columns", r#"["first","last"]"#)],
        );
        assert_eq!(
            read_table(&merged, b',').expect("table").rows[0],
            vec!["36", "Ada Lovelace"]
        );
    }

    #[test]
    fn duplicate_modes_and_missing_data_are_explicit() {
        let input = "a,b\nx,1\nx,1\ny,\n";
        assert_eq!(
            read_table(&result("csv-duplicates", input, &[]), b',')
                .expect("table")
                .rows
                .len(),
            2
        );
        assert_eq!(
            read_table(
                &result("csv-duplicates", input, &[("mode", "Repeated copies")]),
                b','
            )
            .expect("table")
            .rows
            .len(),
            1
        );
        let missing = parse_json(&result("csv-missing", input, &[])).expect("JSON");
        assert_eq!(missing["columns"][1]["data_rows"], json!([3]));
    }

    #[test]
    fn sql_quotes_values_and_identifiers_without_guessing_csv_types() {
        let sql = result(
            "csv-to-sql",
            "name,id\nO'Brien,001\n",
            &[("table", "odd\"table")],
        );
        assert_eq!(
            sql,
            "INSERT INTO \"odd\"\"table\" (\"name\", \"id\") VALUES ('O''Brien', '001');\n"
        );
        let sql = result("json-to-sql", r#"[{"a":null,"b":true,"c":2}]"#, &[]);
        assert!(sql.contains("VALUES (NULL, TRUE, 2)"));
        assert!(run("json-to-sql", r#"[{"a":[]}]"#, &Parameters::new()).is_err());
        assert!(
            run(
                "sql-in-clause",
                "1; DROP TABLE x",
                &params(&[("kind", "Number")])
            )
            .is_err()
        );
    }

    #[test]
    fn schema_typescript_and_diff_handle_structural_changes() {
        let schema =
            parse_json(&result("json-schema", r#"[{"id":1},{"id":"a"}]"#, &[])).expect("JSON");
        assert_eq!(
            schema["items"]["anyOf"].as_array().expect("variants").len(),
            2
        );
        let ts = result("json-to-typescript", r#"{"odd-key":[1,"a"]}"#, &[]);
        assert!(ts.contains("\"odd-key\": Array<number | string>"));
        let patch = parse_json(&result(
            "json-diff",
            r#"{"a/b":1,"old":2,"arr":[1,2]}"#,
            &[("revised", r#"{"a/b":3,"arr":[]}"#)],
        ))
        .expect("patch");
        assert!(
            patch
                .as_array()
                .expect("array")
                .contains(&json!({"op":"replace","path":"/a~1b","value":3}))
        );
        assert!(
            patch
                .as_array()
                .expect("array")
                .contains(&json!({"op":"replace","path":"/arr","value":[]}))
        );
    }

    #[test]
    fn bounded_output_and_expansive_options_are_rejected() {
        let mut writer = BoundedWriter(Vec::new());
        assert!(writer.write_all(&vec![b'x'; MAX_OUTPUT_BYTES]).is_ok());
        assert!(writer.write_all(b"x").is_err());
        assert!(run("csv-split-column", "a\nx", &params(&[("parts", "1000000")])).is_err());
        let separator = "x".repeat(MAX_OUTPUT_BYTES / 2 + 1);
        assert!(
            run(
                "csv-merge-columns",
                "a,b\nx,y\nx,y",
                &params(&[("separator", &separator)])
            )
            .is_err()
        );
    }

    #[test]
    fn numeric_sort_uses_decimal_precision_instead_of_floating_point() {
        let input = "n\n9007199254740993\n9007199254740992\n-1e-400\n0\n-0\n1e-400\n";
        let output = result("csv-sort-filter", input, &[("comparison", "Number")]);
        let values = read_table(&output, b',').expect("table").rows;
        assert_eq!(
            values.into_iter().flatten().collect::<Vec<_>>(),
            vec![
                "-1e-400",
                "0",
                "-0",
                "1e-400",
                "9007199254740992",
                "9007199254740993"
            ]
        );
        assert_eq!(
            Decimal::parse("1.20")
                .expect("decimal")
                .cmp(&Decimal::parse("12e-1").expect("decimal")),
            std::cmp::Ordering::Equal
        );
    }

    #[test]
    fn duplicate_json_properties_and_reserved_type_names_are_rejected() {
        for input in [r#"{"x":1,"x":2}"#, r#"[{"a":0,"\u0061":1}]"#] {
            assert!(run("json-formatter", input, &Parameters::new()).is_err());
        }
        assert!(
            run(
                "json-formatter",
                r#"{"a":{"a":1},"b":{"a":2}}"#,
                &Parameters::new()
            )
            .is_ok()
        );
        assert!(run("json-to-typescript", "{}", &params(&[("type_name", "for")])).is_err());
    }

    #[test]
    fn public_json_tools_reject_reserved_number_properties_without_conversion() {
        for input in [
            r#"{"$serde_json::private::Number":"123"}"#,
            r#"{"nested":[{"$serde_json::private::Number":"123"}]}"#,
            r#"{"\u0024serde_json::private::Number":"123"}"#,
            r#"{"nested":{"$serde_json::private::\u004eumber":"123"}}"#,
            r#"{"$serde_json::private::Number":"not a number"}"#,
            r#"{"first":true,"$serde_json::private::Number":"123"}"#,
        ] {
            for id in ["json-minifier", "json-formatter", "json-validator"] {
                let error = crate::run(id, input, &Parameters::new())
                    .expect_err("reserved properties must not change into numbers");
                assert!(error.contains("Unsupported JSON property"), "{error}");
            }
        }
        let input =
            r#"{"literal":"$serde_json::private::Number","number":123456789012345678901234567890}"#;
        let output = crate::run("json-minifier", input, &Parameters::new())
            .expect("a string value is not a reserved property");
        assert_eq!(output.text, input);
    }

    #[test]
    fn public_flatten_and_unflatten_share_the_64_segment_round_trip_limit() {
        for depth in [0, 1, 63, 64, 65] {
            // Slashes and tildes in a property are escaped inside one segment.
            let mut input = "42".to_owned();
            for _ in 0..depth {
                input = format!(r#"{{"a/~":{input}}}"#);
            }
            let flat = crate::run("json-flatten", &input, &Parameters::new());
            if depth > 64 {
                assert!(
                    flat.expect_err("65 segments must fail")
                        .contains("64 path segments")
                );
            } else {
                let restored = crate::run(
                    "json-unflatten",
                    &flat.expect("bounded flatten").text,
                    &Parameters::new(),
                )
                .expect("every accepted flattened depth can be restored");
                assert_eq!(parse_json(&restored.text), parse_json(&input));
            }
        }
        let pointer = "/a".repeat(65);
        let input = format!(r#"{{"{pointer}":42}}"#);
        let error = crate::run("json-unflatten", &input, &Parameters::new())
            .expect_err("65 segments must also fail when supplied directly");
        assert!(error.contains("64 path segments"));
    }

    #[test]
    fn repeated_long_headers_hit_output_limit_without_expanding_all_rows() {
        let input = format!("{}\n{}", "header".repeat(12_000), "x\n".repeat(100));
        assert!(run("csv-to-json", &input, &Parameters::new()).is_err());
        let key = "a".repeat(100_000);
        let before = json!({key.clone(): (0..50).map(|n|(n.to_string(),Value::Bool(false))).collect::<Map<_,_>>()});
        let after =
            json!({key: (0..50).map(|n|(n.to_string(),Value::Bool(true))).collect::<Map<_,_>>()});
        assert!(
            run(
                "json-diff",
                &before.to_string(),
                &params(&[("revised", &after.to_string())])
            )
            .is_err()
        );
    }
}
