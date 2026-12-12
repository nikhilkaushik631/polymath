use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::io::{Cursor, Read, Seek, SeekFrom};

fn contains(actual: &Value, expected: &Value, context: &str) {
    match expected {
        Value::Object(fields) => {
            for (k, v) in fields {
                contains(&actual[k], v, &format!("{context}/{k}"));
            }
        }
        Value::Array(values) => {
            let actual = actual
                .as_array()
                .unwrap_or_else(|| panic!("Expected array at {context}"));
            assert_eq!(actual.len(), values.len(), "{context} length");
            for (index, (a, e)) in actual.iter().zip(values).enumerate() {
                contains(a, e, &format!("{context}/{index}"));
            }
        }
        _ => assert_eq!(actual, expected, "{context}"),
    }
}
#[test]
fn independent_frozen_payloads_and_rejection_classes() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../docs/testing/file-tools-fixtures.json"
    ))
    .unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let id = case["tool"].as_str().unwrap();
        let actual = fixture_adapter::run(id, &case["request"])
            .unwrap_or_else(|e| panic!("{id}/{name}: {e}"));
        if id == "zip-create" {
            let bytes = STANDARD
                .decode(actual["zipBase64"].as_str().unwrap())
                .unwrap();
            let mut archive =
                archive::Archive::open(Cursor::new(bytes), &mut Uninterrupted).unwrap();
            assert_eq!(
                json!(
                    archive
                        .entries()
                        .iter()
                        .map(|e| &e.path)
                        .collect::<Vec<_>>()
                ),
                case["expected"]["names"]
            );
            let selection = archive
                .prepare_selection(
                    &(0..archive.entries().len()).collect::<Vec<_>>(),
                    1024 * 1024,
                )
                .unwrap();
            for index in 0..archive.entries().len() {
                let member = archive.entries()[index].clone();
                let mut data = Vec::new();
                if member.directory {
                    assert_eq!(member.method, 0);
                } else {
                    assert_eq!(json!(member.method), case["expected"]["memberMethod"]);
                    archive
                        .extract_file(&selection, index, &mut data, &mut Uninterrupted)
                        .unwrap();
                }
                let hash = streams::hash_reader(
                    &mut Cursor::new(&data),
                    data.len() as u64,
                    None,
                    &mut Uninterrupted,
                )
                .unwrap();
                assert_eq!(
                    json!(hash.digests["sha256"].hex),
                    case["expected"]["contentSha256"][index]
                );
            }
        } else {
            contains(&actual, &case["expected"], name);
        }
    }
    for case in fixture["rejections"].as_array().unwrap() {
        let error =
            fixture_adapter::run(case["tool"].as_str().unwrap(), &case["request"]).unwrap_err();
        assert_eq!(json!(error.class), case["errorClass"], "{}", case["name"]);
    }
}
#[test]
fn independent_boundary_payloads_are_not_generated_from_implementation() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../docs/testing/file-tools-boundary-fixtures.json"
    ))
    .unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let result = fixture_adapter::run(case["tool"].as_str().unwrap(), &case["request"]);
        if let Some(class) = case["expected"]["rejectClass"].as_str() {
            assert_eq!(result.unwrap_err().class, class, "{}", case["name"]);
        } else {
            contains(
                &result.unwrap(),
                &case["expected"],
                case["name"].as_str().unwrap(),
            );
        }
    }
}
struct ShortReader {
    inner: Cursor<Vec<u8>>,
    chunk: usize,
    interrupt: bool,
    max_requested: usize,
}
impl Read for ShortReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.max_requested = self.max_requested.max(buffer.len());
        if self.interrupt {
            self.interrupt = false;
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let count = buffer.len().min(self.chunk);
        self.inner.read(&mut buffer[..count])
    }
}
fn short(bytes: &[u8], chunk: usize) -> ShortReader {
    ShortReader {
        inner: Cursor::new(bytes.to_vec()),
        chunk,
        interrupt: true,
        max_requested: 0,
    }
}
#[test]
fn compare_matches_absolute_offsets_with_independently_short_reads() {
    let (mut a, mut b) = (short(b"abcdef", 1), short(b"aBcDeFtail", 3));
    let result = streams::compare_readers(&mut a, 6, &mut b, 10, &mut Uninterrupted).unwrap();
    assert_eq!(result.differing_bytes, 7);
    assert_eq!(result.first_difference, Some(1));
    assert_eq!(
        result.sha256_a,
        "bef57ec7f53a6d40beb640a780a639c83bc29ac8a9816f1fc6c5c6dcd93c4721"
    );
    assert!(a.max_requested <= BUFFER_BYTES && b.max_requested <= BUFFER_BYTES);
}
#[test]
fn hash_short_interrupted_reads_and_changed_input_are_explicit() {
    let mut reader = short(b"abc", 1);
    let result = streams::hash_reader(&mut reader, 3, None, &mut Uninterrupted).unwrap();
    assert_eq!(
        result.digests["sha256"].hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    for observed in [2, 4, 513 * 1024 * 1024] {
        assert_eq!(
            streams::hash_reader(&mut Cursor::new(b"abc"), observed, None, &mut Uninterrupted)
                .unwrap_err()
                .class,
            "changed-input"
        );
    }
}
struct CancelAfter {
    checks: usize,
    remaining: usize,
}
impl Control for CancelAfter {
    fn check(&mut self) -> Result<()> {
        self.checks += 1;
        if self.remaining == 0 {
            Err(error("cancelled", "Cancelled by fixture."))
        } else {
            self.remaining -= 1;
            Ok(())
        }
    }
    fn progress(&mut self, _: u64, _: Option<u64>) {}
}
#[test]
fn cancellation_prevents_further_stream_consumption() {
    let mut reader = Cursor::new(vec![1u8; BUFFER_BYTES * 3]);
    let mut cancel = CancelAfter {
        checks: 0,
        remaining: 1,
    };
    assert_eq!(
        streams::hash_reader(&mut reader, (BUFFER_BYTES * 3) as u64, None, &mut cancel)
            .unwrap_err()
            .class,
        "cancelled"
    );
    assert_eq!(reader.position(), BUFFER_BYTES as u64);
    assert_eq!(cancel.checks, 2);
}
#[test]
fn pagination_preserves_overlapping_matches_and_rejects_invalid_pattern() {
    let bytes = b"aaaaa";
    let first = hex::search(&mut Cursor::new(bytes), 5, b"aa", 0, 2, &mut Uninterrupted).unwrap();
    assert_eq!(first.offsets, [0, 1]);
    assert!(first.truncated);
    assert_eq!(first.next_start, Some(2));
    let second = hex::search(&mut Cursor::new(bytes), 5, b"aa", 2, 2, &mut Uninterrupted).unwrap();
    assert_eq!(second.offsets, [2, 3]);
    assert!(!second.truncated);
    assert_eq!(
        hex::parse_search("é", "Hex").unwrap_err().class,
        "invalid-pattern"
    );
    assert_eq!(hex::parse_search(" é ", "Auto").unwrap(), " é ".as_bytes());
}
struct VirtualFile {
    size: u64,
    position: u64,
}
impl Read for VirtualFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = (self.size.saturating_sub(self.position)).min(buf.len() as u64) as usize;
        for (i, b) in buf[..n].iter_mut().enumerate() {
            *b = (self.position + i as u64) as u8;
        }
        self.position += n as u64;
        Ok(n)
    }
}
impl Seek for VirtualFile {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        let next = match from {
            SeekFrom::Start(n) => n as i128,
            SeekFrom::End(n) => self.size as i128 + n as i128,
            SeekFrom::Current(n) => self.position as i128 + n as i128,
        };
        self.position = u64::try_from(next).map_err(|_| std::io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}
#[test]
fn hex_window_and_range_export_work_beyond_four_gib_without_large_allocation() {
    let mut file = VirtualFile {
        size: 5 * 1024 * 1024 * 1024,
        position: 0,
    };
    let at = 4 * 1024 * 1024 * 1024 + 5;
    let w = hex::window(
        &mut file,
        5 * 1024 * 1024 * 1024,
        at,
        16,
        &mut Uninterrupted,
    )
    .unwrap();
    assert_eq!(w.bytes, (5u8..21).collect::<Vec<_>>());
    let mut out = Vec::new();
    hex::write_dump(
        &mut file,
        &mut out,
        5 * 1024 * 1024 * 1024,
        at,
        16,
        16,
        &mut Uninterrupted,
    )
    .unwrap();
    assert!(
        String::from_utf8(out)
            .unwrap()
            .starts_with("100000005  05 06")
    );
    assert!(
        hex::window(
            &mut file,
            5 * 1024 * 1024 * 1024,
            at,
            MAX_WINDOW_BYTES + 1,
            &mut Uninterrupted
        )
        .is_err()
    );
}
#[test]
fn inspector_preserves_int64_and_nonfinite_float_without_json_coercion() {
    let result = hex::inspect(&i64::MAX.to_le_bytes()).unwrap();
    assert_eq!(result["int64LE"], i64::MAX.to_string());
    assert_eq!(
        hex::inspect(&f64::NAN.to_le_bytes()).unwrap()["float64LE"],
        "NaN"
    );
    assert_eq!(
        hex::inspect(&f32::INFINITY.to_le_bytes()).unwrap()["float32LE"],
        "Infinity"
    );
    assert!(hex::inspect(&[1]).unwrap()["int16LE"].is_null());
}
#[test]
fn comparison_context_crosses_chunk_boundary_with_bounded_window() {
    let a = vec![b'a'; BUFFER_BYTES + 30];
    let mut b = a.clone();
    b[BUFFER_BYTES] = b'b';
    let result = streams::compare_readers(
        &mut Cursor::new(&a),
        a.len() as u64,
        &mut Cursor::new(&b),
        b.len() as u64,
        &mut Uninterrupted,
    )
    .unwrap();
    let context = result.context.unwrap();
    assert_eq!(context.start, BUFFER_BYTES as u64 - 16);
    assert_eq!(context.a_hex.len(), 66);
    assert_eq!(&context.b_hex[32..34], "62");
}
#[test]
fn metadata_empty_ties_totals_and_table_limit_are_exact() {
    let empty = metadata::summarize(Vec::new(), &mut Uninterrupted).unwrap();
    assert_eq!(empty.total_bytes, 0);
    assert!(empty.largest.is_none());
    let entries = (0..201).rev().map(|i| metadata::Entry {
        path: format!("{i:03}.txt"),
        size: 1,
        mime: String::new(),
    });
    let result = metadata::summarize(entries, &mut Uninterrupted).unwrap();
    assert_eq!(result.file_count, 201);
    assert_eq!(result.largest_files.len(), 200);
    assert!(result.largest_list_truncated);
    assert_eq!(result.largest.as_deref(), Some("000.txt"));
    assert_eq!(metadata::share(1, 3), "33.3%");
    assert_eq!(metadata::share(0, 0), "0.0%");
}
struct Sources(Vec<Vec<u8>>);
impl archive::Sources for Sources {
    type Reader = Cursor<Vec<u8>>;
    fn open(&mut self, index: usize) -> Result<Self::Reader> {
        Ok(Cursor::new(self.0[index].clone()))
    }
}
fn zip_one(name: &str, bytes: &[u8]) -> Vec<u8> {
    archive::create(
        Cursor::new(Vec::new()),
        &[archive::Member {
            path: name.into(),
            size: bytes.len() as u64,
            directory: false,
        }],
        &mut Sources(vec![bytes.to_vec()]),
        6,
        &mut Uninterrupted,
    )
    .unwrap()
    .into_inner()
}
#[test]
fn zip_selection_budget_and_identity_precede_output_writes() {
    let a = archive::Archive::open(Cursor::new(zip_one("a", b"abc")), &mut Uninterrupted).unwrap();
    assert_eq!(
        a.prepare_selection(&[0], 2).unwrap_err().class,
        "expansion-budget"
    );
    let selection = a.prepare_selection(&[0], 3).unwrap();
    let mut b =
        archive::Archive::open(Cursor::new(zip_one("b", b"12345")), &mut Uninterrupted).unwrap();
    let mut output = Vec::new();
    assert!(
        b.extract_file(&selection, 0, &mut output, &mut Uninterrupted)
            .is_err()
    );
    assert!(output.is_empty());
}
#[test]
fn repack_uses_only_explicit_selection_and_preserves_bytes() {
    let entries = [
        archive::Member {
            path: "a".into(),
            size: 3,
            directory: false,
        },
        archive::Member {
            path: "b".into(),
            size: 4,
            directory: false,
        },
    ];
    let bytes = archive::create(
        Cursor::new(Vec::new()),
        &entries,
        &mut Sources(vec![b"abc".to_vec(), b"keep".to_vec()]),
        0,
        &mut Uninterrupted,
    )
    .unwrap()
    .into_inner();
    let mut zip = archive::Archive::open(Cursor::new(bytes), &mut Uninterrupted).unwrap();
    let selection = zip.prepare_selection(&[1], 4).unwrap();
    let repacked = zip
        .as_zip(&selection, Cursor::new(Vec::new()), 9, &mut Uninterrupted)
        .unwrap()
        .into_inner();
    let mut zip = archive::Archive::open(Cursor::new(repacked), &mut Uninterrupted).unwrap();
    assert_eq!(zip.entries().len(), 1);
    assert_eq!(zip.entries()[0].path, "b");
    let selection = zip.prepare_selection(&[0], 4).unwrap();
    let mut bytes = Vec::new();
    zip.extract_file(&selection, 0, &mut bytes, &mut Uninterrupted)
        .unwrap();
    assert_eq!(bytes, b"keep");
}
#[test]
fn archive_rejects_file_parent_and_duplicate_before_opening_sources() {
    let entries = [
        archive::Member {
            path: "a".into(),
            size: 0,
            directory: false,
        },
        archive::Member {
            path: "a/b".into(),
            size: 0,
            directory: false,
        },
    ];
    assert_eq!(
        archive::validate_manifest(&entries).unwrap_err().class,
        "duplicate-path"
    );
    assert_eq!(
        archive::safe_member("a/../b", false).unwrap_err().class,
        "unsafe-path"
    );
}

#[test]
fn cancellation_guard_stops_library_internal_reads_and_seeks() {
    let flag = CancelFlag::default();
    let mut reader = CancelReader::new(Cursor::new(b"abc"), flag.clone());
    let mut one = [0u8; 1];
    assert_eq!(reader.read(&mut one).unwrap(), 1);
    assert_eq!(one[0], b'a');
    flag.cancel();
    assert!(
        reader
            .read(&mut one)
            .unwrap_err()
            .to_string()
            .contains("cancelled")
    );
    assert!(
        reader
            .seek(SeekFrom::Start(0))
            .unwrap_err()
            .to_string()
            .contains("cancelled")
    );
    assert_eq!(reader.into_inner().position(), 1);
}
#[test]
fn metadata_typescript_fallback_and_explicit_video_mime_are_distinct() {
    assert_eq!(metadata::classify("source.ts", ""), "Code");
    assert_eq!(metadata::classify("transport.ts", "video/mp2t"), "Video");
}
