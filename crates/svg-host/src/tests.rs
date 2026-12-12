use super::*;
use crate::protocol::*;
use std::{
    io::{Cursor, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
fn input() -> Input {
    Input {
        ticket: Ticket {
            instance: 1,
            revision: 2,
            generation: 3,
        },
        route: "svg-tools".into(),
        source: "<svg width=\"1\" height=\"1\"/>".into(),
        options: svg_core::Options {
            scale: 1,
            ..Default::default()
        },
        operation: Operation::Prepare { preview_edge: 8 },
    }
}
fn metadata() -> Metadata {
    let source = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    Metadata {
        ticket: input().ticket,
        body_kind: BodyKind::Rgba,
        body_width: 1,
        body_height: 1,
        svg_sha256: sha256(source.as_bytes()),
        svg: Some(source.into()),
        dimensions: Dimensions {
            intrinsic_width: 1.,
            intrinsic_height: 1.,
            png_width: 1,
            png_height: 1,
        },
        inspection: Inspection {
            source_bytes: input().source.len(),
            optimized_bytes: source.len(),
            original_elements: 1,
            optimized_elements: 1,
            element_counts: std::collections::BTreeMap::from([("svg".into(), 1)]),
            path_operations: 0,
            embedded_image_bytes: 0,
        },
        diagnostics: vec![],
    }
}
fn response(value: &Metadata) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut stream = Stream::new(&mut bytes).unwrap();
    stream.metadata(value).unwrap();
    stream.write_all(&[10, 20, 30, 255]).unwrap();
    stream.complete().unwrap();
    bytes
}
#[test]
fn exact_binary_protocol_and_ticket_are_validated() {
    let bytes = response(&metadata());
    let got = read_response(Cursor::new(&bytes), Vec::new(), &input(), &|| false).unwrap();
    assert_eq!(got.output, [10, 20, 30, 255]);
    assert_eq!(got.bytes, 4);
    let mut changed = input();
    changed.ticket.generation += 1;
    assert!(read_response(Cursor::new(&bytes), Vec::new(), &changed, &|| false).is_err());
}
#[test]
fn tampered_body_trailing_bytes_and_short_frames_reject() {
    let bytes = response(&metadata());
    let pos = bytes
        .windows(4)
        .position(|v| v == [10, 20, 30, 255])
        .unwrap();
    let mut changed = bytes.clone();
    changed[pos] = 11;
    assert!(read_response(Cursor::new(changed), Vec::new(), &input(), &|| false).is_err());
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(read_response(Cursor::new(extra), Vec::new(), &input(), &|| false).is_err());
    for length in [0, 7, 12, bytes.len() - 1] {
        assert!(
            read_response(Cursor::new(&bytes[..length]), Vec::new(), &input(), &|| {
                false
            })
            .is_err()
        );
    }
}
#[test]
fn oversized_frame_is_rejected_before_payload_allocation() {
    let mut bytes = b"PMSVG1\r\n".to_vec();
    bytes.push(1);
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        read_response(Cursor::new(bytes), Vec::new(), &input(), &|| false)
            .err()
            .unwrap()
            .class,
        "protocol-limit"
    );
}
struct OwnedStage {
    dropped: Arc<AtomicBool>,
    bytes: Vec<u8>,
}
impl Drop for OwnedStage {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Release);
    }
}
impl Write for OwnedStage {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[test]
fn failed_terminal_discards_partial_owned_staging_capability() {
    let mut bytes = Vec::new();
    let mut stream = Stream::new(&mut bytes).unwrap();
    stream.metadata(&metadata()).unwrap();
    stream.write_all(&[1, 2]).unwrap();
    stream.failed(error("cancelled", "cancelled")).unwrap();
    let dropped = Arc::new(AtomicBool::new(false));
    let stage = OwnedStage {
        dropped: Arc::clone(&dropped),
        bytes: vec![],
    };
    assert_eq!(
        read_response(Cursor::new(bytes), stage, &input(), &|| false)
            .err()
            .unwrap()
            .class,
        "cancelled"
    );
    assert!(dropped.load(Ordering::Acquire));
}
#[test]
fn child_serve_retains_exact_svg_and_literal_transparency() {
    let request = request(&input()).unwrap();
    let mut wire = Vec::new();
    serve(Cursor::new(request), &mut wire).unwrap();
    let got = read_response(Cursor::new(wire), Vec::new(), &input(), &|| false).unwrap();
    assert_eq!(got.output, [0, 0, 0, 0]);
    assert!(
        got.metadata
            .svg
            .unwrap()
            .contains("http://www.w3.org/2000/svg")
    );
}
#[test]
fn png_export_requires_previous_exact_svg_digest() {
    let mut req = input();
    req.operation = Operation::Png {
        expected_svg_sha256: "0".repeat(64),
    };
    let mut wire = Vec::new();
    serve(Cursor::new(request(&req).unwrap()), &mut wire).unwrap();
    assert_eq!(
        read_response(Cursor::new(wire), Vec::new(), &req, &|| false)
            .err()
            .unwrap()
            .class,
        "stale"
    );
}
#[test]
fn serialization_budget_and_unknown_fields_are_explicit() {
    let mut raw = serde_json::to_value(input()).unwrap();
    raw["nativePath"] = serde_json::json!("/synthetic/never-opened");
    assert_eq!(
        read_input(Cursor::new(serde_json::to_vec(&raw).unwrap()))
            .err()
            .unwrap()
            .class,
        "request"
    );
    let mut invalid = input();
    invalid.source = "x".repeat(svg_core::MAX_SOURCE_BYTES + 1);
    assert_eq!(request(&invalid).err().unwrap().class, "source-limit");
}

#[test]
fn invalid_inspection_rejects_before_any_output_is_written() {
    for change in 0..3 {
        let mut meta = metadata();
        match change {
            0 => meta.inspection.source_bytes += 1,
            1 => meta.inspection.optimized_bytes += 1,
            _ => meta
                .inspection
                .element_counts
                .insert("svg".into(), 2)
                .map(|_| ())
                .unwrap(),
        }
        let wire = response(&meta);
        let mut sink = Vec::new();
        assert!(read_response(Cursor::new(wire), &mut sink, &input(), &|| false).is_err());
        assert!(sink.is_empty());
    }
}
