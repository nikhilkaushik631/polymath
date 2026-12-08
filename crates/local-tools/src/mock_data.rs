//! Strict, bounded synthetic data generation. No files, network or executable templates.
use crate::{
    Field, FieldKind, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES, Output, Parameters, Tool, parameter,
};
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;
use std::fmt;
use std::io::Write;

const MAX_FIELDS: usize = 64;
const MAX_ROWS: usize = 1_000;
const RESERVED: &str = "$serde_json::private::Number";
const ROWS: Field = Field {
    key: "rows",
    label: "Rows (1–1,000)",
    default: "10",
    kind: FieldKind::Number,
};
const HINT: &str = r#"[{"name":"id","type":"sequence","start":1,"step":1},{"name":"label","type":"string","value":"sample"}]"#;

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "mock-json",
        name: "Mock JSON Generator",
        category: "Developer",
        description: "Generate sample rows from a field schema, using exact integer sequences, text, booleans, nulls or random integers. Columns follow your schema order.",
        input_label: "Field descriptors (JSON array)",
        input_hint: HINT,
        fields: &[ROWS],
    },
    Tool {
        id: "mock-csv",
        name: "Mock CSV Generator",
        category: "Developer",
        description: "Generate a sample table from a field schema. Formula protection adds an apostrophe to risky text cells; choose Preserve text to keep their original values.",
        input_label: "Field descriptors (JSON array)",
        input_hint: HINT,
        fields: &[
            ROWS,
            Field {
                key: "delimiter",
                label: "Delimiter",
                default: "Comma",
                kind: FieldKind::Choice(&["Comma", "Tab", "Semicolon"]),
            },
            Field {
                key: "null",
                label: "Null cell text (empty allowed)",
                default: "",
                kind: FieldKind::Text,
            },
            Field {
                key: "formula",
                label: "Spreadsheet formula handling",
                default: "Prefix formulas",
                kind: FieldKind::Choice(&["Prefix formulas", "Preserve text"]),
            },
        ],
    },
];

#[derive(Debug)]
enum Literal {
    String(String),
    Boolean(bool),
    Null,
}
impl<'de> Deserialize<'de> for Literal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Scalar;
        impl Visitor<'_> for Scalar {
            type Value = Literal;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string, boolean or null; numeric fields use sequence/random_integer")
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Literal, E> {
                if value.len() > 16 * 1024 {
                    return Err(E::custom("A literal string must fit within 16 KiB."));
                }
                Ok(Literal::String(value.to_owned()))
            }
            fn visit_string<E: de::Error>(self, value: String) -> Result<Literal, E> {
                if value.len() > 16 * 1024 {
                    return Err(E::custom("A literal string must fit within 16 KiB."));
                }
                Ok(Literal::String(value))
            }
            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Literal, E> {
                Ok(Literal::Boolean(value))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Literal, E> {
                Ok(Literal::Null)
            }
        }
        deserializer.deserialize_any(Scalar)
    }
}

#[derive(Debug)]
enum Kind {
    Sequence { start: i64, step: i64 },
    String(String),
    Boolean(bool),
    Null,
    Random { minimum: i64, maximum: i64 },
}
#[derive(Debug)]
struct Descriptor {
    name: String,
    kind: Kind,
}
impl<'de> Deserialize<'de> for Descriptor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DescriptorVisitor;
        impl<'de> Visitor<'de> for DescriptorVisitor {
            type Value = Descriptor;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a field descriptor object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Descriptor, A::Error> {
                let mut seen = BTreeSet::new();
                let (mut name, mut kind, mut literal) = (None, None, None);
                let (mut start, mut step, mut minimum, mut maximum) = (None, None, None, None);
                while let Some(key) = map.next_key::<String>()? {
                    if !seen.insert(key.clone()) {
                        return Err(de::Error::custom(
                            "Duplicate descriptor properties are unsupported.",
                        ));
                    }
                    match key.as_str() {
                        "name" => name = Some(map.next_value::<String>()?),
                        "type" => kind = Some(map.next_value::<String>()?),
                        "value" => literal = Some(map.next_value::<Literal>()?),
                        "start" => start = Some(map.next_value::<i64>()?),
                        "step" => step = Some(map.next_value::<i64>()?),
                        "minimum" => minimum = Some(map.next_value::<i64>()?),
                        "maximum" => maximum = Some(map.next_value::<i64>()?),
                        _ => {
                            return Err(de::Error::custom(
                                "Unknown descriptor property; only name, type and the chosen type's options are accepted.",
                            ));
                        }
                    }
                }
                let name = name.ok_or_else(|| de::Error::missing_field("name"))?;
                if name.trim().is_empty() || name.len() > 256 || name == RESERVED {
                    return Err(de::Error::custom(
                        "Field names must be nonblank, at most 256 UTF-8 bytes, and not the reserved JSON number property.",
                    ));
                }
                let kind = kind.ok_or_else(|| de::Error::missing_field("type"))?;
                let allowed: &[&str] = match kind.as_str() {
                    "sequence" => &["name", "type", "start", "step"],
                    "string" | "boolean" => &["name", "type", "value"],
                    "null" => &["name", "type"],
                    "random_integer" => &["name", "type", "minimum", "maximum"],
                    _ => {
                        return Err(de::Error::custom(
                            "Choose sequence, string, boolean, null or random_integer for each field type.",
                        ));
                    }
                };
                if seen.iter().any(|key| !allowed.contains(&key.as_str())) {
                    return Err(de::Error::custom(
                        "A descriptor has an option that does not apply to its type.",
                    ));
                }
                let kind = match kind.as_str() {
                    "sequence" => Kind::Sequence {
                        start: start.ok_or_else(|| de::Error::missing_field("start"))?,
                        step: step.ok_or_else(|| de::Error::missing_field("step"))?,
                    },
                    "string" => match literal {
                        Some(Literal::String(value)) => Kind::String(value),
                        _ => {
                            return Err(de::Error::custom(
                                "A string field requires a string value.",
                            ));
                        }
                    },
                    "boolean" => match literal {
                        Some(Literal::Boolean(value)) => Kind::Boolean(value),
                        _ => {
                            return Err(de::Error::custom(
                                "A boolean field requires a boolean value.",
                            ));
                        }
                    },
                    "null" => Kind::Null,
                    "random_integer" => {
                        let minimum = minimum.ok_or_else(|| de::Error::missing_field("minimum"))?;
                        let maximum = maximum.ok_or_else(|| de::Error::missing_field("maximum"))?;
                        if minimum > maximum {
                            return Err(de::Error::custom(
                                "Random minimum must not exceed maximum.",
                            ));
                        }
                        Kind::Random { minimum, maximum }
                    }
                    _ => return Err(de::Error::custom("Unsupported field type.")),
                };
                Ok(Descriptor { name, kind })
            }
        }
        deserializer.deserialize_map(DescriptorVisitor)
    }
}
struct Schema(Vec<Descriptor>);
impl<'de> Deserialize<'de> for Schema {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> Visitor<'de> for Fields {
            type Value = Schema;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an array of 1–64 field descriptors")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Schema, A::Error> {
                let mut fields = Vec::new();
                let mut names = BTreeSet::new();
                while let Some(field) = seq.next_element::<Descriptor>()? {
                    if fields.len() == MAX_FIELDS {
                        return Err(de::Error::custom("Use at most 64 field descriptors."));
                    }
                    if !names.insert(field.name.clone()) {
                        return Err(de::Error::custom("Field names must be unique."));
                    }
                    fields.push(field);
                }
                if fields.is_empty() {
                    return Err(de::Error::custom("Provide at least one field descriptor."));
                }
                Ok(Schema(fields))
            }
        }
        deserializer.deserialize_seq(Fields)
    }
}

struct Bounded(Vec<u8>);
impl Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.0.len().saturating_add(bytes.len()) > MAX_OUTPUT_BYTES {
            return Err(std::io::Error::other(
                "Result exceeds the 4 MiB limit; reduce rows or literal sizes.",
            ));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Bounded {
    fn text(self) -> Result<String, String> {
        String::from_utf8(self.0).map_err(|_| "Generated output is not valid UTF-8.".into())
    }
    fn raw(&mut self, value: &[u8]) -> Result<(), String> {
        self.write_all(value).map_err(|error| error.to_string())
    }
    fn json<T: serde::Serialize + ?Sized>(&mut self, value: &T) -> Result<(), String> {
        serde_json::to_writer(self, value).map_err(|error| error.to_string())
    }
}

struct Entropy {
    buffer: [u8; 256],
    offset: usize,
}
impl Entropy {
    fn new() -> Self {
        Self {
            buffer: [0; 256],
            offset: 256,
        }
    }
    fn draw(&mut self) -> Result<u64, String> {
        if self.offset == self.buffer.len() {
            getrandom::fill(&mut self.buffer)
                .map_err(|_| "OS randomness is unavailable; no output generated.".to_owned())?;
            self.offset = 0;
        }
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&self.buffer[self.offset..self.offset + 8]);
        self.offset += 8;
        Ok(u64::from_le_bytes(bytes))
    }
}
fn sample(
    minimum: i64,
    maximum: i64,
    draw: &mut impl FnMut() -> Result<u64, String>,
) -> Result<i64, String> {
    let width = (i128::from(maximum) - i128::from(minimum) + 1) as u128;
    if width == 1 {
        return Ok(minimum);
    }
    let population = 1_u128 << 64;
    let limit = population - population % width;
    for _ in 0..128 {
        let value = u128::from(draw()?);
        if value < limit {
            return i64::try_from(i128::from(minimum) + (value % width) as i128)
                .map_err(|_| "Random result is outside the integer range.".into());
        }
    }
    Err("OS randomness repeatedly produced rejected samples; try again.".into())
}
fn integer(kind: &Kind, row: usize, entropy: &mut Entropy) -> Result<Option<i64>, String> {
    match kind {
        Kind::Sequence { start, step } => {
            i64::try_from(i128::from(*start) + i128::from(*step) * row as i128)
                .map(Some)
                .map_err(|_| "A generated sequence exceeds the signed 64-bit range.".into())
        }
        Kind::Random { minimum, maximum } => {
            sample(*minimum, *maximum, &mut || entropy.draw()).map(Some)
        }
        _ => Ok(None),
    }
}
fn csv_text(value: &str, protect: bool) -> String {
    let first = value.chars().next();
    let risk = first.is_some_and(|c| c.is_control())
        || value
            .trim_start_matches(char::is_whitespace)
            .starts_with(['=', '+', '-', '@']);
    if protect && risk {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

pub fn run(id: &str, input: &str, params: &Parameters) -> Result<Output, String> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.id == id)
        .ok_or("This mock-data generator is unavailable.")?;
    let input_size = params
        .values()
        .try_fold(input.len(), |size, value| size.checked_add(value.len()));
    if input_size.is_none_or(|size| size > MAX_INPUT_BYTES) {
        return Err("Input and options must fit within 1 MiB.".into());
    }
    for (key, value) in params {
        let field = tool
            .fields
            .iter()
            .find(|field| field.key == key)
            .ok_or("Unknown generator option.")?;
        if value.len() > 4096 {
            return Err("Generator options must fit within 4 KiB each.".into());
        }
        if let FieldKind::Choice(choices) = field.kind
            && !choices.contains(&value.as_str())
        {
            return Err(format!("Choose a valid {}.", field.label));
        }
    }
    let rows = parameter(params, "rows", "10")
        .parse::<usize>()
        .map_err(|_| "Rows must be an integer from 1 to 1,000.".to_owned())?;
    if !(1..=MAX_ROWS).contains(&rows) {
        return Err("Use 1–1,000 rows.".into());
    }
    // Typed visitors reject duplicate and unknown decoded keys before interpreting descriptors.
    // Generic Value parsing is intentionally avoided (including arbitrary_precision sentinel objects).
    let Schema(fields) = serde_json::from_str::<Schema>(input)
        .map_err(|error| format!("Invalid generator schema: {error}"))?;
    for field in &fields {
        if let Kind::Sequence { start, step } = field.kind {
            i64::try_from(i128::from(start) + i128::from(step) * (rows - 1) as i128).map_err(
                |_| {
                    "A sequence endpoint exceeds the signed 64-bit range; reduce rows or step."
                        .to_owned()
                },
            )?;
        }
    }
    let mut entropy = Entropy::new();
    let mut output = Bounded(Vec::new());
    if id == "mock-json" {
        output.raw(b"[\n")?;
        for row in 0..rows {
            if row != 0 {
                output.raw(b",\n")?;
            }
            output.raw(b"  {")?;
            for (column, field) in fields.iter().enumerate() {
                if column != 0 {
                    output.raw(b",")?;
                }
                output.raw(b"\n    ")?;
                output.json(&field.name)?;
                output.raw(b": ")?;
                if let Some(value) = integer(&field.kind, row, &mut entropy)? {
                    output.json(&value)?;
                } else {
                    match &field.kind {
                        Kind::String(value) => output.json(value)?,
                        Kind::Boolean(value) => output.json(value)?,
                        Kind::Null => output.raw(b"null")?,
                        _ => return Err("Unsupported generator field.".into()),
                    }
                }
            }
            output.raw(b"\n  }")?;
        }
        output.raw(b"\n]")?;
        Ok(Output {
            text: output.text()?,
            extension: "json",
        })
    } else {
        let delimiter = match parameter(params, "delimiter", "Comma") {
            "Comma" => b',',
            "Tab" => b'\t',
            "Semicolon" => b';',
            _ => return Err("Choose a supported delimiter.".into()),
        };
        let protect = parameter(params, "formula", "Prefix formulas") == "Prefix formulas";
        let null = csv_text(parameter(params, "null", ""), protect);
        let mut writer = csv::WriterBuilder::new()
            .delimiter(delimiter)
            .terminator(csv::Terminator::Any(b'\n'))
            .from_writer(&mut output);
        let header: Vec<_> = fields
            .iter()
            .map(|field| csv_text(&field.name, protect))
            .collect();
        if header.iter().collect::<BTreeSet<_>>().len() != header.len() {
            return Err("Formula handling would make column names identical; rename the fields or choose Preserve text.".into());
        }
        writer
            .write_record(&header)
            .map_err(|error| error.to_string())?;
        for row in 0..rows {
            let mut record = Vec::with_capacity(fields.len());
            for field in &fields {
                record.push(
                    if let Some(value) = integer(&field.kind, row, &mut entropy)? {
                        value.to_string()
                    } else {
                        match &field.kind {
                            Kind::String(value) => csv_text(value, protect),
                            Kind::Boolean(value) => value.to_string(),
                            Kind::Null => null.clone(),
                            _ => return Err("Unsupported generator field.".into()),
                        }
                    },
                );
            }
            writer
                .write_record(&record)
                .map_err(|error| error.to_string())?;
        }
        writer.flush().map_err(|error| error.to_string())?;
        drop(writer);
        Ok(Output {
            text: output.text()?,
            extension: if delimiter == b'\t' { "tsv" } else { "csv" },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    #[test]
    fn documented_mock_fixtures_match_complete_output() {
        let fixtures: Value = serde_json::from_str(include_str!(
            "../../../docs/testing/utilities-mock-data.json"
        ))
        .expect("fixture JSON");
        for case in fixtures["cases"].as_array().expect("cases") {
            let p: Parameters =
                serde_json::from_value(case["parameters"].clone()).expect("parameters");
            let result = crate::run(
                case["id"].as_str().expect("id"),
                case["input"].as_str().expect("input"),
                &p,
            )
            .expect("valid fixture");
            assert_eq!(
                result.extension,
                case["expectedExtension"].as_str().expect("extension")
            );
            if let Some(expected) = case.get("expectedJson") {
                assert_eq!(
                    &serde_json::from_str::<Value>(&result.text).expect("JSON output"),
                    expected
                );
            }
            if let Some(expected) = case.get("expectedEquals") {
                assert_eq!(result.text, expected.as_str().expect("exact text"));
            }
        }
    }
    #[test]
    fn rejects_duplicate_reserved_unknown_and_mistyped_schema_properties() {
        for input in [
            r#"[{"name":"a","name":"b","type":"null"}]"#,
            r#"[{"name":"a","na\u006de":"b","type":"null"}]"#,
            r#"[{"name":"a","type":"null","type":"string","value":"x"}]"#,
            r#"[{"name":"a","type":"null"},{"name":"a","type":"null"}]"#,
            r#"[{"name":"$serde_json::private::Number","type":"null"}]"#,
            r#"[{"name":"\u0024serde_json::private::Number","type":"null"}]"#,
            r#"[{"name":"a","type":"string","value":{"$serde_json::private::Number":"123"}}]"#,
            r#"[{"name":"a","type":"null","$serde_json::private::Number":"123"}]"#,
            r#"[{"name":"a","type":"null","value":null}]"#,
            r#"[{"name":"a","type":"boolean","value":"true"}]"#,
            r#"[{"name":"a","type":"string","value":false}]"#,
            r#"[{"name":"a","type":"sequence","start":1.0,"step":1}]"#,
            r#"[{"name":"a","type":"sequence","start":1}]"#,
            r#"[{"name":"a","type":"random_integer","minimum":2,"maximum":1}]"#,
            r#"[{"name":"a","type":"unknown"}]"#,
            r#"[{"name":"  ","type":"null"}]"#,
            "[]",
            "{}",
            "[null]",
        ] {
            assert!(
                run("mock-json", input, &Parameters::new()).is_err(),
                "accepted {input}"
            );
        }
        // Reserved spelling is safe as a string value, never interpreted as an object.
        assert!(
            run(
                "mock-json",
                r#"[{"name":"a","type":"string","value":"$serde_json::private::Number"}]"#,
                &params(&[("rows", "1")])
            )
            .is_ok()
        );
    }
    #[test]
    fn exact_integer_endpoints_order_and_overflow_are_explicit() {
        let schema = r#"[{"name":"z","type":"sequence","start":9223372036854775807,"step":-1},{"name":"a","type":"sequence","start":-9223372036854775808,"step":0}]"#;
        let result =
            run("mock-json", schema, &params(&[("rows", "2")])).expect("exact integer rows");
        let v: Value = serde_json::from_str(&result.text).expect("valid JSON");
        assert_eq!(v[0]["z"], json!(i64::MAX));
        assert_eq!(v[1]["z"], json!(i64::MAX - 1));
        assert_eq!(v[1]["a"], json!(i64::MIN));
        assert!(result.text.find("\"z\"") < result.text.find("\"a\""));
        let overflow = schema.replace("\"step\":-1", "\"step\":1");
        assert!(run("mock-json", &overflow, &params(&[("rows", "2")])).is_err());
        assert!(
            run(
                "mock-json",
                &schema.replace("9223372036854775807", "9223372036854775808"),
                &Parameters::new()
            )
            .is_err()
        );
    }
    #[test]
    fn csv_formula_handling_is_explicit_and_integer_fields_are_unmodified() {
        for value in [
            "=1+1",
            "+SUM(A1)",
            "-2+3",
            "@SUM(A1)",
            "\ttext",
            "\rtext",
            "\ntext",
            "  =1",
            "\u{2003}=1",
        ] {
            assert_eq!(csv_text(value, true), format!("'{value}"));
            assert_eq!(csv_text(value, false), value);
        }
        for value in ["001", "ordinary", "quote\"here", "", " café "] {
            assert_eq!(csv_text(value, true), value);
        }
        let out=run("mock-csv",r#"[{"name":"=header","type":"sequence","start":-5,"step":0},{"name":"nil","type":"null"}]"#,&params(&[("rows","1"),("null","=NULL")])).expect("safe CSV");
        assert_eq!(out.text, "'=header,nil\n-5,'=NULL\n");
        let collision = r#"[{"name":"=a","type":"null"},{"name":"'=a","type":"null"}]"#;
        assert!(run("mock-csv", collision, &params(&[("rows", "1")])).is_err());
        assert!(
            run(
                "mock-csv",
                collision,
                &params(&[("rows", "1"), ("formula", "Preserve text")])
            )
            .is_ok()
        );
    }
    #[test]
    fn bounded_schema_rows_and_writer_reject_expansion_without_partial_success() {
        let schema = r#"[{"name":"a","type":"null"}]"#;
        for rows in ["0", "1001", "-1", "1.5", "184467440737095516160"] {
            assert!(run("mock-json", schema, &params(&[("rows", rows)])).is_err());
        }
        let mut fields = Vec::new();
        for i in 0..64 {
            fields.push(json!({"name":format!("f{i}"),"type":"null"}));
        }
        assert!(
            run(
                "mock-json",
                &serde_json::to_string(&fields).expect("schema"),
                &params(&[("rows", "1")])
            )
            .is_ok()
        );
        fields.push(json!({"name":"extra","type":"null"}));
        assert!(
            run(
                "mock-json",
                &serde_json::to_string(&fields).expect("schema"),
                &params(&[("rows", "1")])
            )
            .is_err()
        );
        let expanded =
            json!([{"name":"large","type":"string","value":"x".repeat(16*1024)}]).to_string();
        for id in ["mock-json", "mock-csv"] {
            assert!(run(id, &expanded, &params(&[("rows", "1000")])).is_err());
        }
        let too_long =
            json!([{"name":"large","type":"string","value":"x".repeat(16*1024+1)}]).to_string();
        assert!(run("mock-json", &too_long, &params(&[("rows", "1")])).is_err());
        assert!(run("mock-json", schema, &params(&[("delimiter", "Comma")])).is_err());
        assert!(run("mock-csv", schema, &params(&[("formula", "unsafe")])).is_err());
        let mut writer = Bounded(vec![b'x'; MAX_OUTPUT_BYTES - 1]);
        assert!(writer.write_all(b"yz").is_err());
        assert_eq!(writer.0.len(), MAX_OUTPUT_BYTES - 1);
    }
    #[test]
    fn randomness_handles_full_integer_domain_rejection_and_failures() {
        assert_eq!(
            sample(i64::MIN, i64::MAX, &mut || Ok(0)).expect("minimum"),
            i64::MIN
        );
        assert_eq!(
            sample(i64::MIN, i64::MAX, &mut || Ok(u64::MAX)).expect("maximum"),
            i64::MAX
        );
        assert_eq!(
            sample(7, 7, &mut || Err("not called".into())).expect("constant"),
            7
        );
        assert_eq!(sample(-5, 5, &mut || Ok(0)).expect("negative minimum"), -5);
        assert!(sample(0, 2, &mut || Ok(u64::MAX)).is_err());
        assert!(sample(0, 2, &mut || Err("entropy failed".into())).is_err());
        let schema = r#"[{"name":"roll","type":"random_integer","minimum":-10,"maximum":10}]"#;
        let out = run("mock-json", schema, &params(&[("rows", "1000")])).expect("OS randomness");
        let values: Value = serde_json::from_str(&out.text).expect("JSON");
        assert_eq!(values.as_array().expect("rows").len(), 1000);
        assert!(
            values
                .as_array()
                .expect("rows")
                .iter()
                .all(|row| (-10..=10).contains(&row["roll"].as_i64().expect("integer")))
        );
    }
}
