use crate::{
    protocol::{self, Header, Operation, Request},
    types::*,
    worker,
};
use icon_core::{Options, Raster, Route, Scene, Source};
use std::{io::Cursor, sync::Arc};
fn ticket() -> Ticket {
    Ticket {
        instance: 1,
        revision: 2,
        generation: 3,
    }
}
fn scene() -> Scene {
    Scene::from_source(
        Source::Image(Raster::new(2, 1, [255, 0, 0, 255, 0, 0, 255, 255].to_vec()).unwrap()),
        &NoText,
        &|| false,
    )
    .unwrap()
}
fn prepared_request() -> Request {
    let s = scene();
    let mut o = Options::for_route(Route::ImageToIco);
    o.shape = icon_core::Shape::Square;
    let b = s.raster().rgba.clone();
    Request {
        header: Header {
            ticket: ticket(),
            operation: Operation::Prepare {
                route: Route::ImageToIco,
                options: o,
                scene: s.info().clone(),
                edge: 16,
            },
            body_bytes: b.len(),
        },
        body: b.into(),
    }
}
fn wire(r: &Request) -> Vec<u8> {
    let (mut p, b) = r.parts().unwrap();
    p.extend_from_slice(&b);
    p
}
fn served(r: &Request) -> Vec<u8> {
    let mut out = Vec::new();
    worker::serve(Cursor::new(wire(r)), &mut out).unwrap();
    out
}
#[test]
fn actual_worker_preserves_scene_preview_and_export_header() {
    let r = prepared_request();
    let out = served(&r);
    let received = protocol::read_response(Cursor::new(out), Vec::new(), &r, &|| false).unwrap();
    assert_eq!((received.header.width, received.header.height), (16, 16));
    assert_eq!(&received.output[..4], &[0, 0, 0, 0]);
    let metadata = received.header.prepared.unwrap();
    assert_eq!(metadata.entries.len(), 1);
    let s = scene();
    let export = Request {
        header: Header {
            ticket: ticket(),
            operation: Operation::Export {
                route: Route::ImageToIco,
                options: metadata.options,
                scene: s.info().clone(),
                format: ExportFormat::Ico,
                expected_digest: metadata.recipe_sha256,
            },
            body_bytes: s.raster().rgba.len(),
        },
        body: s.raster().rgba.clone().into(),
    };
    let e = protocol::read_response(Cursor::new(served(&export)), Vec::new(), &export, &|| false)
        .unwrap();
    assert_eq!(&e.output[..6], &[0, 0, 1, 0, 3, 0]);
}
#[test]
fn every_truncated_response_and_stale_ticket_is_rejected() {
    let r = prepared_request();
    let bytes = served(&r);
    for n in 0..bytes.len() {
        assert!(
            protocol::read_response(Cursor::new(&bytes[..n]), Vec::new(), &r, &|| false).is_err()
        );
    }
    let mut stale = r.clone();
    stale.header.ticket.generation += 1;
    assert_eq!(
        protocol::read_response(Cursor::new(&bytes), Vec::new(), &stale, &|| false)
            .err()
            .unwrap()
            .class,
        "stale"
    );
    let mut extra = bytes;
    extra.push(0);
    assert!(protocol::read_response(Cursor::new(extra), Vec::new(), &r, &|| false).is_err());
}
#[test]
fn wrong_recipe_digest_is_rejected_without_successful_artifact() {
    let s = scene();
    let o = Options::for_route(Route::Favicon);
    let r = Request {
        header: Header {
            ticket: ticket(),
            operation: Operation::Export {
                route: Route::Favicon,
                options: o,
                scene: s.info().clone(),
                format: ExportFormat::Package,
                expected_digest: "0".repeat(64),
            },
            body_bytes: s.raster().rgba.len(),
        },
        body: s.raster().rgba.clone().into(),
    };
    let result = protocol::read_response(Cursor::new(served(&r)), Vec::new(), &r, &|| false);
    assert_eq!(result.err().unwrap().class, "stale");
}
#[test]
fn request_header_limits_apply_before_reading_a_body() {
    let r = prepared_request();
    let (mut prefix, _) = r.parts().unwrap();
    let n = u32::from_le_bytes(prefix[8..12].try_into().unwrap()) as usize;
    let mut h: serde_json::Value = serde_json::from_slice(&prefix[12..12 + n]).unwrap();
    h["bodyBytes"] = serde_json::json!(u64::MAX);
    let raw = serde_json::to_vec(&h).unwrap();
    prefix.truncate(8);
    prefix.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    prefix.extend(raw);
    assert!(protocol::read_request(Cursor::new(prefix)).is_err());
}
#[test]
fn avif_is_dispatched_only_to_explicit_owned_decoder_and_notes_are_preserved() {
    let bytes = b"\0\0\0\x18ftypavif\0\0\0\0avif".to_vec();
    let r = Request {
        header: Header {
            ticket: ticket(),
            operation: Operation::Decode,
            body_bytes: bytes.len(),
        },
        body: bytes.into(),
    };
    let mut out = Vec::new();
    let decoder = |_: &[u8]| Raster::new(1, 1, vec![1, 2, 3, 255]);
    worker::serve_with_decoder(Cursor::new(wire(&r)), &mut out, Some(&decoder)).unwrap();
    let received = protocol::read_response(Cursor::new(out), Vec::new(), &r, &|| false).unwrap();
    assert_eq!(received.output, [1, 2, 3, 255]);
    assert!(received.header.scene.unwrap().notes[0].contains("primary image only"));
    let e = protocol::read_response(Cursor::new(served(&r)), Vec::new(), &r, &|| false)
        .err()
        .unwrap();
    assert_eq!(e.class, "image-format");
}
#[test]
fn pre_cancelled_operations_do_not_launch_missing_executable() {
    let exe = Executables {
        icon: "/synthetic/absent-icon".into(),
        text: "/synthetic/absent-text".into(),
    };
    let r = crate::prepare_owned(
        ticket(),
        Route::Favicon,
        NativeSource::Scene(scene()),
        Options::for_route(Route::Favicon),
        128,
        &exe,
        Arc::new(|| true),
    );
    assert_eq!(r.err().unwrap().class, "cancelled");
}
#[test]
fn member_preview_rejects_nonmembers_and_keeps_opaque_variants() {
    let s = scene();
    let o = Options::for_route(Route::AppIcon);
    let m = describe(Route::AppIcon, &s, &o).unwrap();
    assert_eq!(
        protocol::preview_edge(Route::AppIcon, &o, &m.entries, PreviewTarget::Entry(0)).unwrap(),
        640
    );
    assert_eq!(m.entries[0].variant, icon_core::Variant::Opaque);
    assert!(
        protocol::preview_edge(Route::AppIcon, &o, &m.entries, PreviewTarget::IcoFrame(32))
            .is_err()
    );
    assert!(
        protocol::preview_edge(
            Route::AppIcon,
            &o,
            &m.entries,
            PreviewTarget::Appearance(96)
        )
        .is_err()
    );
}

#[test]
fn full_feature_protocol_preserves_fractional_aspect_through_all_render_stages() {
    for aspect in [2.0, 1.5, 1.0 / 3.0] {
        let s = scene().with_image_aspect(aspect).unwrap();
        let mut options = Options::for_route(Route::ImageToIco);
        options.sizes = vec![16];
        let ticket = Ticket {
            instance: u64::MAX,
            revision: u64::MAX - 1,
            generation: u64::MAX,
        };
        let metadata = describe(Route::ImageToIco, &s, &options).unwrap();
        let operations = [
            Operation::Prepare {
                route: Route::ImageToIco,
                options: options.clone(),
                scene: s.info().clone(),
                edge: 16,
            },
            Operation::Preview {
                route: Route::ImageToIco,
                options: options.clone(),
                scene: s.info().clone(),
                target: PreviewTarget::IcoFrame(16),
                expected_digest: metadata.recipe_sha256.clone(),
            },
            Operation::Export {
                route: Route::ImageToIco,
                options: options.clone(),
                scene: s.info().clone(),
                format: ExportFormat::Ico,
                expected_digest: metadata.recipe_sha256.clone(),
            },
        ];
        for operation in operations {
            let export = matches!(operation, Operation::Export { .. });
            let request = Request {
                header: Header {
                    ticket,
                    operation,
                    body_bytes: s.raster().rgba.len(),
                },
                body: s.raster().rgba.clone().into(),
            };
            let decoded = protocol::read_request(Cursor::new(wire(&request))).unwrap();
            let decoded_scene = match decoded.header.operation {
                Operation::Prepare { scene, .. }
                | Operation::Preview { scene, .. }
                | Operation::Export { scene, .. } => scene,
                _ => panic!("wrong operation"),
            };
            assert_eq!(decoded_scene.source_aspect.to_bits(), aspect.to_bits());
            let result = protocol::read_response(
                Cursor::new(served(&request)),
                Vec::new(),
                &request,
                &|| false,
            )
            .unwrap();
            assert_eq!(result.header.ticket, ticket);
            assert_eq!(result.header.prepared.as_ref(), Some(&metadata));
            if export {
                assert_eq!(&result.output[..6], &[0, 0, 1, 0, 1, 0]);
            } else {
                assert_eq!(result.output.len(), 16 * 16 * 4);
            }
        }
    }
}

#[test]
fn external_operation_wire_rejects_duplicate_unknown_and_wrong_typed_fields() {
    let request = prepared_request();
    let (prefix, body) = request.parts().unwrap();
    let original = std::str::from_utf8(&prefix[12..]).unwrap();
    let malformed = [
        original.replacen("\"prepare\":{", "\"unknown\":{", 1),
        original.replacen("\"prepare\":{", "\"prepare\":{\"extra\":0,", 1),
        original.replacen("\"edge\":16", "\"edge\":16,\"edge\":16", 1),
        original.replacen("\"edge\":16", "\"edge\":\"16\"", 1),
        original.replacen("\"sourceAspect\":2.0", "\"sourceAspect\":\"2.0\"", 1),
        original.replacen("\"sourceAspect\":2.0", "\"sourceAspect\":null", 1),
        original.replacen("\"sourceAspect\":2.0", "\"sourceAspect\":true", 1),
        original.replacen(
            "\"sourceAspect\":2.0",
            "\"sourceAspect\":{\"$serde_json::private::Number\":\"2.0\"}",
            1,
        ),
        original.replacen(
            "\"sourceAspect\":2.0",
            "\"sourceAspect\":2.0,\"sourceAspect\":2.0",
            1,
        ),
        original.replacen("\"bodyBytes\":", "\"unknown\":0,\"bodyBytes\":", 1),
    ];
    for raw in malformed {
        assert_ne!(raw, original, "malformed test did not alter its input");
        let mut bytes = prefix[..8].to_vec();
        bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        bytes.extend_from_slice(raw.as_bytes());
        bytes.extend_from_slice(&body);
        assert!(protocol::read_request(Cursor::new(bytes)).is_err());
    }
    let mut old_version = wire(&request);
    old_version[..8].copy_from_slice(b"PMICO1\r\n");
    assert!(protocol::read_request(Cursor::new(old_version)).is_err());
}
