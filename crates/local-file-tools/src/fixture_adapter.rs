//! Bounded synthetic-fixture bridge only. Native files use streaming typed APIs.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::io::Cursor;
const MAX_FIXTURE_BYTES: usize = 1024 * 1024;
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| error("invalid-fixture", format!("Missing text {key}.")))
}
fn decode(v: &Value, key: &str) -> Result<Vec<u8>> {
    let v = text(v, key)?;
    if v.len() > MAX_FIXTURE_BYTES {
        return Err(error("resource-limit", "Synthetic fixture exceeds 1 MiB."));
    }
    STANDARD
        .decode(v)
        .map_err(|_| error("invalid-fixture", "Invalid Base64 fixture."))
}
fn decimal(v: &Value) -> Result<u64> {
    let v = v.as_str().ok_or_else(|| {
        error(
            "invalid-fixture",
            "Exact metadata sizes must be decimal strings.",
        )
    })?;
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error("invalid-fixture", "Invalid decimal size."));
    }
    v.parse()
        .map_err(|_| error("size-overflow", "Size exceeds u64."))
}
fn value<T: Serialize>(v: T) -> Result<Value> {
    serde_json::to_value(v).map_err(|e| error("serialization", e.to_string()))
}
pub fn run(id: &str, request: &Value) -> Result<Value> {
    // This bridge is not a production file-ingestion interface.
    let mut control = Uninterrupted;
    match id {
        "file-hash" => {
            if request["hmac"] == true && request["key"] == "" {
                return Err(error("missing-key", "Enter an HMAC secret key."));
            }
            if let Some(files) = request["files"].as_array() {
                if files.len() > 1000 {
                    return Err(error("resource-limit", "Too many synthetic files."));
                }
                let mut text = String::new();
                for file in files {
                    let bytes = decode(file, "bytesBase64")?;
                    let result = streams::hash_reader(
                        &mut Cursor::new(&bytes),
                        bytes.len() as u64,
                        None,
                        &mut control,
                    )?;
                    text.push_str(&streams::checksum_record(
                        self::text(file, "name")?,
                        &result.digests["sha256"].hex,
                    )?);
                }
                return Ok(json!({"checksumText":text}));
            }
            if request.get("filename").is_some() {
                return Ok(
                    json!({"checksumText":streams::checksum_record(text(request,"filename")?,text(request,"sha256")?)?}),
                );
            }
            if request.get("digestHex").is_some() {
                let encoded = text(request, "digestHex")?;
                let raw = hex::parse_search(encoded, "Hex")?;
                let digest = streams::EncodedDigest {
                    hex: encoded.into(),
                    base64: STANDARD.encode(raw),
                };
                let algorithm = text(request, "algorithm")?
                    .to_ascii_lowercase()
                    .replace('-', "");
                return Ok(
                    json!({"match":streams::verify_digest(&algorithm,&digest,text(request,"expected")?)?.matches}),
                );
            }
            let keyed = request.get("keyBase64").is_some();
            let bytes = decode(
                request,
                if keyed {
                    "textBytesBase64"
                } else {
                    "bytesBase64"
                },
            )?;
            let key = if keyed {
                Some(decode(request, "keyBase64")?)
            } else {
                None
            };
            let result = streams::hash_reader(
                &mut Cursor::new(&bytes),
                bytes.len() as u64,
                key.as_deref(),
                &mut control,
            )?;
            if keyed {
                // The independent HMAC oracle records hexadecimal strings,
                // while the reusable typed API also retains Base64 display.
                let digests = result
                    .digests
                    .into_iter()
                    .map(|(name, digest)| (name, digest.hex))
                    .collect::<std::collections::BTreeMap<_, _>>();
                Ok(json!({"digests":digests}))
            } else {
                value(result)
            }
        }
        "file-compare" => {
            let a = decode(request, "aBase64")?;
            let b = decode(request, "bBase64")?;
            value(streams::compare_readers(
                &mut Cursor::new(&a),
                a.len() as u64,
                &mut Cursor::new(&b),
                b.len() as u64,
                &mut control,
            )?)
        }
        "hex-viewer" => {
            if let Some(query) = request["query"].as_str() {
                let result = hex::parse_search(query, text(request, "mode")?);
                return Ok(match result {
                    Ok(v) => {
                        json!({"bytesBase64":if v.is_empty(){Value::Null}else{json!(STANDARD.encode(v))},"invalid":false,"empty":query.is_empty()})
                    }
                    Err(e) if e.class == "invalid-pattern" => {
                        json!({"bytesBase64":Value::Null,"invalid":true,"empty":false})
                    }
                    Err(e) => return Err(e),
                });
            }
            if request["offset"].is_string() {
                return Ok(
                    json!({"offset":hex::parse_offset(text(request,"offset")?,decimal(&request["size"])?)?}),
                );
            }
            let bytes = decode(request, "bytesBase64")?;
            if request.get("needleBase64").is_some() {
                let needle = decode(request, "needleBase64")?;
                return value(hex::search(
                    &mut Cursor::new(&bytes),
                    bytes.len() as u64,
                    &needle,
                    0,
                    1000,
                    &mut control,
                )?);
            }
            if let Some(at) = request["offset"].as_u64() {
                let at = usize::try_from(at)
                    .map_err(|_| error("invalid-offset", "Offset exceeds address space."))?;
                return hex::inspect(
                    bytes
                        .get(at..)
                        .ok_or_else(|| error("invalid-offset", "Offset exceeds fixture."))?,
                );
            }
            let width = request["rowBytes"].as_u64().unwrap_or(16);
            let width = usize::try_from(width)
                .map_err(|_| error("invalid-option", "Invalid row width."))?;
            let mut output = Vec::new();
            hex::write_dump(
                &mut Cursor::new(&bytes),
                &mut output,
                bytes.len() as u64,
                0,
                bytes.len() as u64,
                width,
                &mut control,
            )?;
            Ok(
                json!({"dump":String::from_utf8(output).map_err(|_|error("serialization","Hex dump unexpectedly contains non-UTF8."))?}),
            )
        }
        "file-size-analyzer" | "folder-inspector" => {
            if let Some(sizes) = request["sizes"].as_array() {
                let mut total = 0;
                for size in sizes {
                    total = add(total, decimal(size)?)?;
                }
                return Ok(json!({"totalBytes":total.to_string()}));
            }
            let rows = request["entries"]
                .as_array()
                .ok_or_else(|| error("invalid-fixture", "Missing metadata entries."))?;
            if rows.len() > MAX_ENTRIES {
                return Err(error("resource-limit", "Too many metadata entries."));
            }
            let entries = rows
                .iter()
                .map(|v| {
                    Ok(metadata::Entry {
                        path: text(v, "path")?.into(),
                        size: decimal(&v["size"])?,
                        mime: v["mime"].as_str().unwrap_or("").into(),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            value(metadata::summarize(entries, &mut control)?)
        }
        "zip-create" => {
            if let Some(member) = request["member"].as_str() {
                archive::safe_member(member, member.ends_with('/'))?;
                return Ok(json!({"valid":true}));
            }
            if let Some(members) = request["members"].as_array() {
                let entries = members
                    .iter()
                    .map(|v| {
                        let path = v
                            .as_str()
                            .ok_or_else(|| error("invalid-fixture", "Invalid member name."))?;
                        Ok(archive::Member {
                            path: path.into(),
                            directory: path.ends_with('/'),
                            size: 0,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                archive::validate_manifest(&entries)?;
                return Ok(json!({"valid":true}));
            }
            if request["action"] == "Extract" {
                let bytes = decode(request, "zipBase64")?;
                let archive = archive::Archive::open(Cursor::new(bytes), &mut control)?;
                let indices = (0..archive.entries().len()).collect::<Vec<_>>();
                archive.prepare_selection(&indices, u64::MAX)?;
                return Ok(json!({"entries":archive.entries()}));
            }
            let rows = request["entries"]
                .as_array()
                .ok_or_else(|| error("invalid-fixture", "Missing ZIP entries."))?;
            if rows.len() > 1000 {
                return Err(error("resource-limit", "Too many synthetic ZIP entries."));
            }
            let mut entries = Vec::new();
            let mut contents = Vec::new();
            let mut total = 0usize;
            for v in rows {
                let directory = v["directory"] == true;
                let bytes = if directory {
                    Vec::new()
                } else {
                    decode(v, "bytesBase64")?
                };
                total = total
                    .checked_add(bytes.len())
                    .ok_or_else(|| error("resource-limit", "Fixture size overflow."))?;
                if total > MAX_FIXTURE_BYTES {
                    return Err(error("resource-limit", "ZIP fixture data exceeds 1 MiB."));
                }
                entries.push(archive::Member {
                    path: text(v, "path")?.into(),
                    size: bytes.len() as u64,
                    directory,
                });
                contents.push(bytes);
            }
            struct Inputs(Vec<Vec<u8>>);
            impl archive::Sources for Inputs {
                type Reader = Cursor<Vec<u8>>;
                fn open(&mut self, index: usize) -> Result<Self::Reader> {
                    let bytes = self
                        .0
                        .get(index)
                        .ok_or_else(|| error("invalid-fixture", "Missing ZIP input."))?;
                    Ok(Cursor::new(bytes.clone()))
                }
            }
            let level = u8::try_from(request["level"].as_u64().unwrap_or(6))
                .map_err(|_| error("invalid-option", "Invalid compression level."))?;
            let output = archive::create(
                Cursor::new(Vec::new()),
                &entries,
                &mut Inputs(contents),
                level,
                &mut control,
            )?
            .into_inner();
            Ok(
                json!({"zipBase64":STANDARD.encode(output),"names":entries.iter().map(|e|&e.path).collect::<Vec<_>>()}),
            )
        }
        _ => Err(error("unknown-tool", "Unknown file fixture route.")),
    }
}
