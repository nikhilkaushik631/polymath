//! Independent segmented fixtures exercise the patched parser directly, before
//! the application preflight, without ever materializing logical archive sizes.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use std::io::{self, Read, Seek, SeekFrom};

struct Segmented {
    length: u64,
    at: u64,
    segments: Vec<(u64, Vec<u8>)>,
    read_bytes: u64,
    max_request: usize,
}
impl Segmented {
    fn from_case(case: &Value) -> Self {
        Self {
            length: case["logicalLength"].as_str().unwrap().parse().unwrap(),
            at: 0,
            segments: case["segments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|segment| {
                    (
                        segment["offset"].as_str().unwrap().parse().unwrap(),
                        STANDARD
                            .decode(segment["base64"].as_str().unwrap())
                            .unwrap(),
                    )
                })
                .collect(),
            read_bytes: 0,
            max_request: 0,
        }
    }
}
impl Read for Segmented {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.max_request = self.max_request.max(buffer.len());
        if buffer.len() > 1024 * 1024 || self.read_bytes > 2 * 1024 * 1024 {
            return Err(io::Error::other(
                "Fixture parser exceeded bounded read work",
            ));
        }
        let count = (self.length.saturating_sub(self.at)).min(buffer.len() as u64) as usize;
        buffer[..count].fill(0);
        let end = self.at + count as u64;
        for (start, bytes) in &self.segments {
            let source_end = *start + bytes.len() as u64;
            let overlap_start = self.at.max(*start);
            let overlap_end = end.min(source_end);
            if overlap_start < overlap_end {
                let dst = (overlap_start - self.at) as usize;
                let src = (overlap_start - *start) as usize;
                let length = (overlap_end - overlap_start) as usize;
                buffer[dst..dst + length].copy_from_slice(&bytes[src..src + length]);
            }
        }
        self.at = end;
        self.read_bytes += count as u64;
        Ok(count)
    }
}
impl Seek for Segmented {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let value = match from {
            SeekFrom::Start(v) => i128::from(v),
            SeekFrom::Current(v) => i128::from(self.at) + i128::from(v),
            SeekFrom::End(v) => i128::from(self.length) + i128::from(v),
        };
        self.at = u64::try_from(value).map_err(|_| io::Error::other("Fixture seek overflow"))?;
        Ok(self.at)
    }
}
fn fixtures() -> Value {
    serde_json::from_str(include_str!(
        "../../../docs/testing/file-tools-zip-parser-fixtures.json"
    ))
    .unwrap()
}
fn config(case: &Value) -> zip::read::Config {
    zip::read::Config {
        archive_offset: zip::read::ArchiveOffset::Known(0),
        max_files: Some(case["maxFiles"].as_u64().unwrap() as usize),
        max_directory_bytes: case["maxDirectoryBytes"].as_u64(),
        strict_end_record: Some(case["strictEndRecord"].as_str().unwrap().parse().unwrap()),
    }
}
#[test]
fn independent_parser_limits_precede_allocation_and_fallback() {
    let only = std::env::var("POLYMATH_ZIP_FIXTURE").ok();
    let mut exercised = 0;
    for case in fixtures()["cases"].as_array().unwrap() {
        if only
            .as_deref()
            .is_some_and(|name| case["name"].as_str() != Some(name))
        {
            continue;
        }
        exercised += 1;
        let mut reader = Segmented::from_case(case);
        let result = zip::ZipArchive::with_config(config(case), &mut reader);
        let expected = case["expected"].as_str().unwrap();
        if expected == "accept-one-file" {
            assert_eq!(result.unwrap().len(), 1, "{}", case["name"]);
        } else {
            let message = match result {
                Ok(_) => panic!("Accepted hostile parser fixture {}", case["name"]),
                Err(error) => error.to_string(),
            };
            assert!(!message.contains("Fixture parser exceeded"), "{message}");
            if case["name"] == "malformed-latest-must-not-fallback" {
                assert!(
                    message.contains("AES encryption without AES extra"),
                    "{message}"
                );
                assert!(
                    !message.contains("entry limit"),
                    "must not attempt earlier archive"
                );
            }
            if case["name"] == "repeated-zip64-extra-linear-or-reject" {
                assert!(message.contains("Duplicate ZIP64"), "{message}");
            }
            if case["name"] == "entry-extra-exceeds-declared-directory" {
                assert!(message.contains("fields exceed"), "{message}");
            }
            if case["name"] == "zip64-required-value-missing" {
                assert!(
                    message.contains("omits required size or offset"),
                    "{message}"
                );
            }
        }
        assert!(reader.read_bytes <= 2 * 1024 * 1024);
        assert!(reader.max_request <= 65_535);
    }
    assert_eq!(exercised, if only.is_some() { 1 } else { 8 });
}
#[test]
fn default_compatibility_mode_retains_earlier_footer_fallback() {
    let data = fixtures();
    let case = data["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "malformed-latest-must-not-fallback")
        .unwrap();
    let archive = zip::ZipArchive::new(Segmented::from_case(case)).unwrap();
    assert_eq!(archive.len(), 2);
}
#[test]
fn strict_preflight_rejects_ambiguous_eof_consistent_footers() {
    let data = fixtures();
    let case = data["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "pinned-footer-not-fake-comment-footer")
        .unwrap();
    let error =
        archive::preflight(&mut Segmented::from_case(case), &mut Uninterrupted).unwrap_err();
    assert_eq!(error.class, "invalid-archive");
    assert!(error.message.contains("Ambiguous ZIP"));
}
