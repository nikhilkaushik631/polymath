//! Controller checks use synthetic inputs and private temporary output only; no network or OS clipboard.
use super::*;

fn drain(service: &mut Service) {
    let ctx = egui::Context::default();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while service.busy() {
        service.tick(&ctx);
        assert!(
            std::time::Instant::now() < deadline,
            "bounded local worker did not retire"
        );
        std::thread::yield_now();
    }
}
fn queued_import(service: &mut Service, command: &str) -> OfflineTask {
    let state = service.state.as_mut().unwrap();
    state.import_text = command.into();
    match state.begin_import().unwrap() {
        Intent::Import { ticket, command } => OfflineTask::Import { ticket, command },
        _ => unreachable!(),
    }
}
#[test]
fn shared_family_retains_dirty_work_and_reset_never_touches_other_routes() {
    let mut service = Service::default();
    service.prepare("http-client").unwrap();
    service.state.as_mut().unwrap().request.url =
        "https://example.invalid/private?token=synthetic".into();
    service.state.as_mut().unwrap().changed();
    service.prepare("curl-converter").unwrap();
    service.release("http-client");
    assert!(service.has_work("curl-converter") && service.has_work("http-client"));
    assert_eq!(
        service.state.as_ref().unwrap().request.url,
        "https://example.invalid/private?token=synthetic"
    );
    let inspect = service.inspect("curl-converter").unwrap().to_string();
    assert!(!inspect.contains("synthetic") && !inspect.contains("example.invalid"));
    service.reset("unrelated").unwrap();
    assert!(service.has_any_work());
    service.reset("http-client").unwrap();
    assert!(!service.has_any_work());
    assert!(!service.network.busy());
}
#[test]
fn repeated_prepare_does_not_reopen_cancelled_import() {
    let mut service = Service::default();
    service.prepare("curl-converter").unwrap();
    service.state.as_mut().unwrap().cancel_import();
    service.prepare("curl-converter").unwrap();
    assert!(!service.state.as_ref().unwrap().import_open);
    service.prepare("http-client").unwrap();
    service.prepare("curl-converter").unwrap();
    assert!(service.state.as_ref().unwrap().import_open);
}
#[test]
fn local_queue_coalesces_and_preserves_explicit_import_without_network_authority() {
    let mut service = Service::default();
    service.prepare("curl-converter").unwrap();
    let ctx = egui::Context::default();
    let first = queued_import(&mut service, "curl https://example.invalid/first");
    service.queue_offline(first, &ctx);
    let last = queued_import(&mut service, "curl https://example.invalid/last");
    service.queue_offline(last, &ctx);
    let state = service.state.as_mut().unwrap();
    if let Intent::Generate {
        ticket,
        request,
        target,
    } = state.begin_generate().unwrap()
    {
        service.queue_offline(
            OfflineTask::Generate {
                ticket,
                request,
                target,
            },
            &ctx,
        );
    }
    assert!(matches!(service.pending, Some(OfflineTask::Import { .. })));
    drain(&mut service);
    assert_eq!(
        service.state.as_ref().unwrap().request.url,
        "https://example.invalid/last"
    );
    assert!(service.state.as_ref().unwrap().needs_code);
    assert!(!service.network.busy() && service.network_ticket.is_none());
}
#[test]
fn shutdown_discards_queued_drafts_but_keeps_busy_until_active_worker_terminal() {
    let mut service = Service::default();
    service.prepare("curl-converter").unwrap();
    let ctx = egui::Context::default();
    let first = queued_import(&mut service, "curl https://example.invalid/first");
    service.queue_offline(first, &ctx);
    let last = queued_import(&mut service, "curl https://example.invalid/last");
    service.queue_offline(last, &ctx);
    service.shutdown();
    assert!(service.pending.is_none());
    assert!(service.busy());
    assert!(service.prepare("http-client").is_err());
    drain(&mut service);
    assert_eq!(
        service.state.as_ref().unwrap().request.url,
        "https://example.invalid/"
    );
    assert!(!service.network.busy());
}
#[test]
fn local_generation_keeps_complete_code_notes_and_cannot_send() {
    let mut service = Service::default();
    service.prepare("curl-converter").unwrap();
    let state = service.state.as_mut().unwrap();
    state.target = "python".into();
    if let Intent::Generate {
        ticket,
        request,
        target,
    } = state.begin_generate().unwrap()
    {
        service.queue_offline(
            OfflineTask::Generate {
                ticket,
                request,
                target,
            },
            &egui::Context::default(),
        );
    }
    drain(&mut service);
    let state = service.state.as_ref().unwrap();
    let code = state.code.as_ref().unwrap();
    assert_eq!(code.extension, "py");
    assert!(code.text.contains("http.client") && !code.notes.is_empty() && state.code_current());
    assert!(state.sending.is_none() && state.response.is_none());
}
fn raw_response() -> transport::Response {
    transport::Response {
        metadata: transport::ResponseMetadata {
            ticket: transport::Ticket {
                instance: 1,
                revision: 0,
                generation: 1,
            },
            status: 200,
            status_text: "OK".into(),
            headers: vec![transport::Header {
                name: "x-raw".into(),
                value_base64: STANDARD.encode([102, 128, 255]),
            }],
            encoded_bytes: 2,
            received_bytes_total: 2,
            decoded_bytes: 2,
            elapsed_ms: 3,
            redirects_followed: 0,
            content_encoding: "identity".into(),
            notes: vec![],
        },
        body: vec![0, 255],
    }
}
#[test]
fn response_adapter_preserves_raw_header_bytes_and_rejects_invalid_base64() {
    let response = response_from_transport(raw_response()).unwrap();
    assert_eq!(&*response.headers[0].value, &[102, 128, 255]);
    assert!(response.text_headers().is_none());
    assert_eq!(&*response.body, &[0, 255]);
    let mut invalid = raw_response();
    invalid.metadata.headers[0].value_base64 = "not base64".into();
    assert!(response_from_transport(invalid).is_err());
}
#[test]
fn output_publication_is_exact_new_file_only_and_cancel_does_not_publish() {
    let temp = tempfile::tempdir().unwrap();
    // macOS temp_dir() starts at /var, a symlink. Canonicalize this owned fixture
    // only; production native paths still pass the strict component-by-component
    // O_NOFOLLOW guard without following a user-selected symlink.
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("synthetic-response.bin");
    let bytes = b"\xef\xbb\xbf{\"count\":9007199254740993}\r\n\0\xff";
    let result = save_new_file(path.clone(), bytes, &file_io::PublicationGate::new(1)).unwrap();
    assert!(matches!(result, ExportReply::Saved { .. }));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let error = save_new_file(
        path.clone(),
        b"replacement",
        &file_io::PublicationGate::new(2),
    )
    .err()
    .unwrap();
    assert!(error.contains("already exists"));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let cancelled = file_io::PublicationGate::new(3);
    cancelled.cancel().unwrap();
    let cancelled_path = root.join("cancelled.bin");
    assert!(save_new_file(cancelled_path.clone(), bytes, &cancelled).is_err());
    assert!(!cancelled_path.exists());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    let linked_parent = root.join("selected-symlink");
    std::os::unix::fs::symlink(&root, &linked_parent).unwrap();
    assert!(
        save_new_file(
            linked_parent.join("must-not-exist.bin"),
            bytes,
            &file_io::PublicationGate::new(4)
        )
        .is_err()
    );
    assert!(!root.join("must-not-exist.bin").exists());
    std::fs::remove_file(&linked_parent).unwrap();
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
}

#[test]
fn prepared_preview_is_bounded_but_copy_payload_keeps_exact_full_bytes() {
    let mut text = "é".repeat(model::PREVIEW_BYTES);
    text.push_str("\r\n尾");
    let bytes: Arc<[u8]> = Arc::from(text.as_bytes());
    let preview = model::BodyPreview::prepare(&bytes);
    assert!(preview.utf8 && preview.truncated);
    assert!(preview.text.len() <= model::PREVIEW_BYTES && text.starts_with(&preview.text));
    assert_eq!(
        CopyPayload::Bytes {
            bytes: bytes.clone(),
            base64: false
        }
        .into_text()
        .unwrap(),
        text
    );
    let encoded = CopyPayload::Bytes {
        bytes: bytes.clone(),
        base64: true,
    }
    .into_text()
    .unwrap();
    assert_eq!(STANDARD.decode(encoded).unwrap().as_slice(), &*bytes);
    let mut invalid = bytes.to_vec();
    invalid.push(255);
    let preview = model::BodyPreview::prepare(&invalid);
    assert!(!preview.utf8 && preview.truncated);
    assert!(preview.text.len() <= model::PREVIEW_BYTES);
    assert!(
        CopyPayload::Bytes {
            bytes: Arc::from(invalid),
            base64: false
        }
        .into_text()
        .is_err()
    );
}
#[test]
fn response_preparation_is_a_retained_job_and_shutdown_rejects_its_result() {
    let mut service = Service::default();
    service.prepare("http-client").unwrap();
    let ticket = match service.state.as_mut().unwrap().begin_send().unwrap() {
        Intent::Send { ticket, .. } => ticket,
        _ => unreachable!(),
    };
    service.start_response(ticket, raw_response(), &egui::Context::default());
    assert!(service.busy() && service.response_job.is_some());
    assert!(service.reset("curl-converter").is_err());
    service.shutdown();
    drain(&mut service);
    let state = service.state.as_ref().unwrap();
    assert!(state.response.is_none() && state.sending.is_none());
    assert!(!service.busy());
}
