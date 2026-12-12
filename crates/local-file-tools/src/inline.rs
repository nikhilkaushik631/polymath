//! Bounded inline automation API. No path is opened and no output is published.
//! Native selected files use the streaming APIs directly, without these size caps.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Cursor, Seek, SeekFrom, Write};

pub const MAX_INLINE_INPUT: usize = 1024 * 1024;
pub const MAX_INLINE_DECODED: usize = 768 * 1024;
pub const MAX_INLINE_OUTPUT: usize = 1024 * 1024;

fn default_hex() -> String {
    "Hex".into()
}
fn default_auto() -> String {
    "Auto".into()
}
fn zero() -> String {
    "0".into()
}
fn default_window() -> usize {
    1024
}
fn default_row() -> usize {
    16
}
fn default_matches() -> usize {
    1000
}
fn default_level() -> u8 {
    6
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum Source {
    Text { text: String },
    Bytes { base64: String },
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Verify {
    algorithm: String,
    expected: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Hash {
    source: Source,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    verify: Option<Verify>,
    #[serde(default = "default_hex")]
    encoding: String,
    #[serde(default)]
    uppercase: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Compare {
    left_base64: String,
    right_base64: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry {
    path: String,
    size: String,
    #[serde(default)]
    mime: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Summarize {
    entries: Vec<Entry>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Window {
    bytes_base64: String,
    #[serde(default = "zero")]
    offset: String,
    #[serde(default = "default_window")]
    length: usize,
    #[serde(default = "default_row")]
    row_bytes: usize,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Search {
    bytes_base64: String,
    query: String,
    #[serde(default = "default_auto")]
    mode: String,
    #[serde(default = "zero")]
    start: String,
    #[serde(default = "default_matches")]
    limit: usize,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Inspect {
    bytes_base64: String,
    #[serde(default = "zero")]
    offset: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Dump {
    bytes_base64: String,
    #[serde(default = "zero")]
    start: String,
    #[serde(default)]
    length: Option<String>,
    #[serde(default = "default_row")]
    row_bytes: usize,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Member {
    path: String,
    #[serde(default)]
    directory: bool,
    #[serde(default)]
    bytes_base64: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Create {
    entries: Vec<Member>,
    #[serde(default = "default_level")]
    level: u8,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct List {
    archive_base64: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Extract {
    archive_base64: String,
    indices: Vec<usize>,
    expanded_budget: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Repack {
    archive_base64: String,
    indices: Vec<usize>,
    expanded_budget: String,
    #[serde(default = "default_level")]
    level: u8,
}
#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "kebab-case")]
enum Request {
    Hash(Hash),
    Compare(Compare),
    Summarize(Summarize),
    Window(Window),
    Search(Search),
    Inspect(Inspect),
    Dump(Dump),
    Create(Create),
    List(List),
    Extract(Extract),
    Repack(Repack),
}

fn resource(message: &str) -> Error {
    error("resource-limit", message)
}
fn decimal(text: &str) -> Result<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error(
            "invalid-input",
            "Byte counts must be unsigned decimal strings.",
        ));
    }
    text.parse()
        .map_err(|_| error("size-overflow", "Byte count exceeds u64."))
}
#[derive(Default)]
struct Budget {
    used: usize,
}
impl Budget {
    fn charge(&mut self, bytes: usize) -> Result<()> {
        let used = self
            .used
            .checked_add(bytes)
            .filter(|v| *v <= MAX_INLINE_DECODED)
            .ok_or_else(|| {
                resource(
                    "Inline decoded data exceeds 768 KiB; use native file input for larger files.",
                )
            })?;
        self.used = used;
        Ok(())
    }
    fn decode(&mut self, encoded: &str) -> Result<Vec<u8>> {
        if !encoded.len().is_multiple_of(4) {
            return Err(error(
                "invalid-input",
                "Use canonical padded Base64 without whitespace.",
            ));
        }
        let padding = if encoded.ends_with("==") {
            2
        } else if encoded.ends_with('=') {
            1
        } else {
            0
        };
        let length = encoded
            .len()
            .checked_div(4)
            .and_then(|v| v.checked_mul(3))
            .and_then(|v| v.checked_sub(padding))
            .ok_or_else(|| error("invalid-input", "Invalid Base64 length."))?;
        self.charge(length)?;
        let data = STANDARD
            .decode(encoded)
            .map_err(|_| error("invalid-input", "Invalid canonical Base64."))?;
        if data.len() != length {
            return Err(error(
                "invalid-input",
                "Inconsistent decoded Base64 length.",
            ));
        }
        Ok(data)
    }
}
fn json_value(value: impl Serialize) -> Result<Value> {
    serde_json::to_value(value).map_err(|e| error("serialization", e.to_string()))
}
struct CountOutput {
    used: usize,
}
impl Write for CountOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.used = self
            .used
            .checked_add(bytes.len())
            .filter(|v| *v <= MAX_INLINE_OUTPUT)
            .ok_or_else(|| std::io::Error::other("Inline result exceeds 1 MiB."))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
struct BoundedOutput {
    bytes: Cursor<Vec<u8>>,
    limit: usize,
    exceeded: Arc<AtomicBool>,
}
impl BoundedOutput {
    fn new(limit: usize) -> (Self, Arc<AtomicBool>) {
        let exceeded = Arc::new(AtomicBool::new(false));
        (
            Self {
                bytes: Cursor::new(Vec::new()),
                limit,
                exceeded: exceeded.clone(),
            },
            exceeded,
        )
    }
    fn reject(&self) -> std::io::Error {
        self.exceeded.store(true, Ordering::Release);
        std::io::Error::other("Inline output exceeds its bounded buffer.")
    }
    fn finish(self) -> Vec<u8> {
        self.bytes.into_inner()
    }
}
impl Write for BoundedOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self
            .bytes
            .position()
            .checked_add(bytes.len() as u64)
            .is_none_or(|v| v > self.limit as u64)
        {
            return Err(self.reject());
        }
        self.bytes.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Seek for BoundedOutput {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        let position = match from {
            SeekFrom::Start(v) => i128::from(v),
            SeekFrom::Current(v) => i128::from(self.bytes.position()) + i128::from(v),
            SeekFrom::End(v) => self.bytes.get_ref().len() as i128 + i128::from(v),
        };
        if position < 0 || position > self.limit as i128 {
            return Err(self.reject());
        }
        self.bytes.seek(SeekFrom::Start(position as u64))
    }
}
fn output_error(error: Error, exceeded: &AtomicBool) -> Error {
    if exceeded.load(Ordering::Acquire) {
        resource("Inline output exceeds its budget; use native export for larger output.")
    } else {
        error
    }
}
struct Inputs(Vec<Option<Vec<u8>>>);
impl archive::Sources for Inputs {
    type Reader = Cursor<Vec<u8>>;
    fn open(&mut self, index: usize) -> Result<Self::Reader> {
        self.0
            .get_mut(index)
            .and_then(Option::take)
            .map(Cursor::new)
            .ok_or_else(|| {
                error(
                    "invalid-input",
                    "Inline ZIP member is missing or already consumed.",
                )
            })
    }
}
fn checked_selection<R: Read + Seek>(
    archive: &archive::Archive<R>,
    indices: &[usize],
    requested: &str,
    budget: &mut Budget,
) -> Result<archive::Selection> {
    let requested = decimal(requested)?;
    if requested > MAX_INLINE_DECODED as u64 {
        return Err(resource(
            "Inline expanded-byte budget must not exceed 768 KiB.",
        ));
    }
    let selection = archive.prepare_selection(indices, requested)?;
    budget.charge(
        usize::try_from(selection.expanded_bytes)
            .map_err(|_| resource("Expanded size exceeds address space."))?,
    )?;
    Ok(selection)
}

/// Parse one explicitly tagged request, run it without filesystem access, and
/// return a complete bounded JSON value. No partial report survives an error.
pub fn run_inline(id: &str, input: &str) -> Result<Value> {
    if input.len() > MAX_INLINE_INPUT {
        return Err(resource(
            "Inline JSON exceeds 1 MiB; use native file input for larger files.",
        ));
    }
    if ![
        "file-hash",
        "file-compare",
        "file-size-analyzer",
        "folder-inspector",
        "hex-viewer",
        "zip-create",
    ]
    .contains(&id)
    {
        return Err(error("unknown-tool", "Unknown inline file tool."));
    }
    let request: Request = serde_json::from_str(input)
        .map_err(|e| error("invalid-input", format!("Invalid inline request: {e}")))?;
    let mut budget = Budget::default();
    let mut control = Uninterrupted;
    let output = match (id, request) {
        ("file-hash", Request::Hash(request)) => {
            let bytes = match request.source {
                Source::Text { text } => {
                    budget.charge(text.len())?;
                    text.into_bytes()
                }
                Source::Bytes { base64 } => {
                    if request.key.is_some() {
                        return Err(error(
                            "invalid-option",
                            "HMAC is available only for a text source.",
                        ));
                    }
                    budget.decode(&base64)?
                }
            };
            if let Some(key) = &request.key {
                budget.charge(key.len())?;
            }
            let result = streams::hash_reader(
                &mut Cursor::new(&bytes),
                bytes.len() as u64,
                request.key.as_ref().map(|key| key.as_bytes()),
                &mut control,
            )?;
            let displayed = result
                .digests
                .iter()
                .map(|(name, digest)| {
                    Ok((
                        name.clone(),
                        streams::display_digest(digest, &request.encoding, request.uppercase)?,
                    ))
                })
                .collect::<Result<std::collections::BTreeMap<_, _>>>()?;
            let verification = request
                .verify
                .map(|verify| {
                    let algorithm = verify.algorithm.to_ascii_lowercase().replace('-', "");
                    let digest = result.digests.get(&algorithm).ok_or_else(|| {
                        error("invalid-option", "Unsupported verification algorithm.")
                    })?;
                    streams::verify_digest(&algorithm, digest, &verify.expected)
                })
                .transpose()?;
            json!({"size":result.size,"digests":result.digests,"display":displayed,"encoding":request.encoding,"verification":verification})
        }
        ("file-compare", Request::Compare(request)) => {
            let left = budget.decode(&request.left_base64)?;
            let right = budget.decode(&request.right_base64)?;
            json_value(streams::compare_readers(
                &mut Cursor::new(&left),
                left.len() as u64,
                &mut Cursor::new(&right),
                right.len() as u64,
                &mut control,
            )?)?
        }
        ("file-size-analyzer" | "folder-inspector", Request::Summarize(request)) => {
            let entries = request
                .entries
                .into_iter()
                .map(|e| {
                    Ok(metadata::Entry {
                        path: e.path,
                        size: decimal(&e.size)?,
                        mime: e.mime,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            json_value(metadata::summarize(entries, &mut control)?)?
        }
        ("hex-viewer", Request::Window(request)) => {
            let bytes = budget.decode(&request.bytes_base64)?;
            let offset = decimal(&request.offset)?;
            let width = hex::row_width(request.row_bytes)?;
            let window = hex::window(
                &mut Cursor::new(&bytes),
                bytes.len() as u64,
                offset,
                request.length,
                &mut control,
            )?;
            let rows = window
                .bytes
                .chunks(width)
                .enumerate()
                .map(|(i, row)| hex::dump_row(offset + i as u64 * width as u64, row, width))
                .collect::<Result<Vec<_>>>()?;
            json!({"offset":offset,"size":bytes.len(),"bytesBase64":STANDARD.encode(&window.bytes),"rows":rows})
        }
        ("hex-viewer", Request::Search(request)) => {
            let bytes = budget.decode(&request.bytes_base64)?;
            let pattern = hex::parse_search(&request.query, &request.mode)?;
            json_value(hex::search(
                &mut Cursor::new(&bytes),
                bytes.len() as u64,
                &pattern,
                decimal(&request.start)?,
                request.limit,
                &mut control,
            )?)?
        }
        ("hex-viewer", Request::Inspect(request)) => {
            let bytes = budget.decode(&request.bytes_base64)?;
            let offset = decimal(&request.offset)?;
            let offset = usize::try_from(offset)
                .map_err(|_| error("invalid-offset", "Offset exceeds address space."))?;
            hex::inspect(
                bytes
                    .get(offset..)
                    .ok_or_else(|| error("invalid-offset", "Offset exceeds inline data."))?,
            )?
        }
        ("hex-viewer", Request::Dump(request)) => {
            let bytes = budget.decode(&request.bytes_base64)?;
            let start = decimal(&request.start)?;
            let length = request
                .length
                .as_deref()
                .map(decimal)
                .transpose()?
                .unwrap_or_else(|| (bytes.len() as u64).saturating_sub(start));
            let (mut output, exceeded) = BoundedOutput::new(MAX_INLINE_OUTPUT);
            hex::write_dump(
                &mut Cursor::new(&bytes),
                &mut output,
                bytes.len() as u64,
                start,
                length,
                request.row_bytes,
                &mut control,
            )
            .map_err(|e| output_error(e, &exceeded))?;
            json!({"text":String::from_utf8(output.finish()).map_err(|_|error("serialization","Hex output was not UTF-8."))?,"extension":"txt"})
        }
        ("zip-create", Request::Create(request)) => {
            if request.entries.len() > MAX_ENTRIES {
                return Err(resource("Too many inline ZIP entries."));
            }
            let mut members = Vec::with_capacity(request.entries.len());
            let mut sources = Vec::with_capacity(request.entries.len());
            for entry in request.entries {
                let bytes =
                    if entry.directory {
                        if entry.bytes_base64.as_deref().is_some_and(|s| !s.is_empty()) {
                            return Err(error(
                                "invalid-input",
                                "Directory entries cannot carry file content.",
                            ));
                        }
                        Vec::new()
                    } else {
                        budget.decode(entry.bytes_base64.as_deref().ok_or_else(|| {
                            error("invalid-input", "File entry needs bytesBase64.")
                        })?)?
                    };
                members.push(archive::Member {
                    path: entry.path,
                    size: bytes.len() as u64,
                    directory: entry.directory,
                });
                sources.push(Some(bytes));
            }
            let (output, exceeded) = BoundedOutput::new(MAX_INLINE_DECODED);
            let output = archive::create(
                output,
                &members,
                &mut Inputs(sources),
                request.level,
                &mut control,
            )
            .map_err(|e| output_error(e, &exceeded))?;
            json!({"archiveBase64":STANDARD.encode(output.finish()),"extension":"zip","entryCount":members.len()})
        }
        ("zip-create", Request::List(request)) => {
            let bytes = budget.decode(&request.archive_base64)?;
            let archive = archive::Archive::open(Cursor::new(bytes), &mut control)?;
            json!({"entries":archive.entries()})
        }
        ("zip-create", Request::Extract(request)) => {
            let bytes = budget.decode(&request.archive_base64)?;
            let mut archive = archive::Archive::open(Cursor::new(bytes), &mut control)?;
            let selection = checked_selection(
                &archive,
                &request.indices,
                &request.expanded_budget,
                &mut budget,
            )?;
            let mut files = Vec::with_capacity(selection.indices().len());
            for &index in selection.indices() {
                let member = archive.entries()[index].clone();
                if member.directory {
                    files.push(json!({"path":member.path,"directory":true}));
                    continue;
                }
                let (mut output, exceeded) = BoundedOutput::new(member.size as usize);
                archive
                    .extract_file(&selection, index, &mut output, &mut control)
                    .map_err(|e| output_error(e, &exceeded))?;
                files.push(json!({"path":member.path,"directory":false,"bytesBase64":STANDARD.encode(output.finish())}));
            }
            json!({"files":files,"expandedBytes":selection.expanded_bytes.to_string()})
        }
        ("zip-create", Request::Repack(request)) => {
            let bytes = budget.decode(&request.archive_base64)?;
            let mut archive = archive::Archive::open(Cursor::new(bytes), &mut control)?;
            let selection = checked_selection(
                &archive,
                &request.indices,
                &request.expanded_budget,
                &mut budget,
            )?;
            let (output, exceeded) = BoundedOutput::new(MAX_INLINE_DECODED);
            let output = archive
                .as_zip(&selection, output, request.level, &mut control)
                .map_err(|e| output_error(e, &exceeded))?;
            json!({"archiveBase64":STANDARD.encode(output.finish()),"extension":"zip","entryCount":selection.indices().len()})
        }
        _ => {
            return Err(error(
                "invalid-option",
                "Operation is not available for this tool.",
            ));
        }
    };
    serde_json::to_writer(&mut CountOutput { used: 0 }, &output).map_err(|_| {
        resource("Inline JSON result exceeds 1 MiB; request a smaller range or use native export.")
    })?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent Python standard-library zipfile fixture; never built with our encoder.
    const STORED_ZIP: &str = "UEsDBBQAAAAAAAAAIQAAAAAAAAAAAAAAAAAHAAAAZm9sZGVyL1BLAwQUAAAAAAAAACEAwkEkNQMAAAADAAAAEAAAAGZvbGRlci9oZWxsby50eHRhYmNQSwMEFAAAAAAAAAAhAHL922wCAAAAAgAAAAkAAABvdGhlci5iaW4A/1BLAQIUAxQAAAAAAAAAIQAAAAAAAAAAAAAAAAAHAAAAAAAAAAAAAADtQQAAAABmb2xkZXIvUEsBAhQDFAAAAAAAAAAhAMJBJDUDAAAAAwAAABAAAAAAAAAAAAAAAKSBJQAAAGZvbGRlci9oZWxsby50eHRQSwECFAMUAAAAAAAAACEAcv3bbAIAAAACAAAACQAAAAAAAAAAAAAApIFWAAAAb3RoZXIuYmluUEsFBgAAAAADAAMAqgAAAH8AAAAAAA==";
    fn call(id: &str, value: Value) -> Result<Value> {
        run_inline(id, &value.to_string())
    }
    #[test]
    fn text_hash_display_and_verification_are_exact() {
        let result=call("file-hash",json!({"operation":"hash","source":{"kind":"text","text":"abc"},"encoding":"Hex","uppercase":true,"verify":{"algorithm":"SHA-256","expected":"sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"}})).unwrap();
        assert_eq!(
            result["digests"]["sha256"]["hex"],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            result["display"]["sha256"],
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        );
        assert_eq!(result["verification"]["matches"], true);
    }
    #[test]
    fn hmac_uses_text_key_and_rejects_binary_mode_or_empty_key() {
        let result=call("file-hash",json!({"operation":"hash","source":{"kind":"text","text":"The quick brown fox jumps over the lazy dog"},"key":"key"})).unwrap();
        assert_eq!(
            result["digests"]["sha256"]["hex"],
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        );
        assert_eq!(
            call(
                "file-hash",
                json!({"operation":"hash","source":{"kind":"bytes","base64":"YWJj"},"key":"key"})
            )
            .unwrap_err()
            .class,
            "invalid-option"
        );
        assert_eq!(
            call(
                "file-hash",
                json!({"operation":"hash","source":{"kind":"text","text":"abc"},"key":""})
            )
            .unwrap_err()
            .class,
            "missing-key"
        );
    }
    #[test]
    fn compare_and_metadata_keep_exact_counts_and_do_not_open_labels() {
        let result = call(
            "file-compare",
            json!({"operation":"compare","leftBase64":"YWJj","rightBase64":"YVhjZA=="}),
        )
        .unwrap();
        assert_eq!(result["differingBytes"], 2);
        assert_eq!(result["firstDifference"], 1);
        for id in ["file-size-analyzer", "folder-inspector"] {
            let result=call(id,json!({"operation":"summarize","entries":[{"path":"not-opened/large.bin","size":"9007199254740993"},{"path":"not-opened/small.txt","size":"7"}]})).unwrap();
            assert_eq!(result["totalBytes"], "9007199254741000");
            assert_eq!(result["fileCount"], 2);
        }
    }
    #[test]
    fn hex_operations_keep_overlaps_ranges_and_exact_int64() {
        let result=call("hex-viewer",json!({"operation":"search","bytesBase64":"YWFhYWE=","query":"aa","mode":"Text","limit":2})).unwrap();
        assert_eq!(result["offsets"], json!([0, 1]));
        assert_eq!(result["nextStart"], 2);
        let result=call("hex-viewer",json!({"operation":"window","bytesBase64":"YWJjZA==","offset":"1","length":2,"rowBytes":8})).unwrap();
        assert_eq!(result["bytesBase64"], "YmM=");
        assert_eq!(result["offset"], 1);
        let result = call(
            "hex-viewer",
            json!({"operation":"inspect","bytesBase64":"/////////38="}),
        )
        .unwrap();
        assert_eq!(result["int64LE"], "9223372036854775807");
        let result = call(
            "hex-viewer",
            json!({"operation":"dump","bytesBase64":"YWJj","start":"1","length":"1","rowBytes":8}),
        )
        .unwrap();
        assert!(result["text"].as_str().unwrap().starts_with("00000001  62"));
        assert!(!result["text"].as_str().unwrap().ends_with('\n'));
    }
    #[test]
    fn archive_listing_and_selected_extraction_use_independent_zip_bytes() {
        let listed = call(
            "zip-create",
            json!({"operation":"list","archiveBase64":STORED_ZIP}),
        )
        .unwrap();
        assert_eq!(listed["entries"].as_array().unwrap().len(), 3);
        let extracted=call("zip-create",json!({"operation":"extract","archiveBase64":STORED_ZIP,"indices":[1],"expandedBudget":"3"})).unwrap();
        assert_eq!(
            extracted,
            json!({"files":[{"path":"folder/hello.txt","directory":false,"bytesBase64":"YWJj"}],"expandedBytes":"3"})
        );
        assert_eq!(call("zip-create",json!({"operation":"extract","archiveBase64":STORED_ZIP,"indices":[1],"expandedBudget":"2"})).unwrap_err().class,"expansion-budget");
        assert_eq!(call("zip-create",json!({"operation":"extract","archiveBase64":STORED_ZIP,"indices":[1,1],"expandedBudget":"10"})).unwrap_err().class,"duplicate-path");
    }
    #[test]
    fn create_and_repack_have_bounded_complete_archive_results() {
        let created=call("zip-create",json!({"operation":"create","entries":[{"path":"a.txt","bytesBase64":"YWJj"}],"level":0})).unwrap();
        assert_eq!(created["entryCount"], 1);
        assert_eq!(created["extension"], "zip");
        let repacked=call("zip-create",json!({"operation":"repack","archiveBase64":STORED_ZIP,"indices":[2],"expandedBudget":"2","level":6})).unwrap();
        assert_eq!(repacked["entryCount"], 1);
        // These output bytes are independently reopened by the external Python gate.
        assert!(
            repacked["archiveBase64"]
                .as_str()
                .unwrap()
                .starts_with("UEsDB")
        );
    }
    #[test]
    fn malformed_unknown_duplicate_and_cross_route_fields_are_rejected() {
        for request in [
            r#"{"operation":"compare","leftBase64":"","rightBase64":"","path":"/etc/passwd"}"#,
            r#"{"operation":"compare","leftBase64":"","leftBase64":"","rightBase64":""}"#,
            r#"{"operation":"hash","source":{"kind":"file","path":"/etc/passwd"}}"#,
        ] {
            assert_eq!(
                run_inline("file-compare", request).unwrap_err().class,
                "invalid-input"
            );
        }
        assert_eq!(
            call(
                "file-compare",
                json!({"operation":"list","archiveBase64":""})
            )
            .unwrap_err()
            .class,
            "invalid-option"
        );
        assert_eq!(
            call(
                "zip-create",
                json!({"operation":"create","entries":[{"path":"../escape","bytesBase64":""}]})
            )
            .unwrap_err()
            .class,
            "unsafe-path"
        );
    }
    #[test]
    fn input_decoded_and_output_limits_return_only_errors() {
        assert_eq!(
            run_inline("file-hash", &" ".repeat(MAX_INLINE_INPUT + 1))
                .unwrap_err()
                .class,
            "resource-limit"
        );
        let oversized = json!({"operation":"hash","source":{"kind":"text","text":"a".repeat(MAX_INLINE_DECODED+1)}});
        assert!(oversized.to_string().len() < MAX_INLINE_INPUT);
        assert_eq!(
            call("file-hash", oversized).unwrap_err().class,
            "resource-limit"
        );
        let source = STANDARD.encode(vec![0u8; 300 * 1024]);
        assert_eq!(
            call(
                "hex-viewer",
                json!({"operation":"dump","bytesBase64":source,"rowBytes":8})
            )
            .unwrap_err()
            .class,
            "resource-limit"
        );
        assert_eq!(call("zip-create",json!({"operation":"extract","archiveBase64":STORED_ZIP,"indices":[1],"expandedBudget":"786433"})).unwrap_err().class,"resource-limit");
    }
    #[test]
    fn bounded_writer_does_not_mutate_after_rejected_seek_or_write() {
        let (mut writer, flag) = BoundedOutput::new(3);
        writer.write_all(b"abc").unwrap();
        assert!(writer.write_all(b"d").is_err());
        assert!(writer.seek(SeekFrom::Start(4)).is_err());
        assert!(flag.load(Ordering::Acquire));
        assert_eq!(writer.finish(), b"abc");
    }
    #[test]
    fn reader_queries_single_shared_host_gate_without_flag_propagation() {
        let gate = Arc::new(AtomicBool::new(false));
        let query = gate.clone();
        let mut reader =
            CancelReader::with_cancel(Cursor::new(b"abc"), move || query.load(Ordering::Acquire));
        let mut byte = [0u8];
        reader.read_exact(&mut byte).unwrap();
        gate.store(true, Ordering::Release);
        assert!(reader.read(&mut byte).is_err());
        assert_eq!(reader.into_inner().position(), 1);
    }
}
