//! Synthetic scanner states. These tests never start a camera or read the real clipboard.
use super::*;

fn sample_image() -> core::ScanImage {
    let output = core::run(
        "qr-generator",
        "https://example.com/scan?a=1&b=2",
        &Parameters::new(),
    )
    .unwrap();
    core::scan_image_bytes(&code_export::png_bytes(&output.text).unwrap()).unwrap()
}
fn scanner_state(harness: &mut Harness<'_, Fixture>, case: &str) {
    harness.state_mut().utilities.select("qr-scanner").unwrap();
    let ctx = harness.ctx.clone();
    let state = &mut harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("qr-scanner")
        .unwrap()
        .scanner;
    match case {
        "result" => state.append(
            &ctx,
            scanner::EntryData {
                source: "Sample QR.png".into(),
                image: Ok(sample_image()),
            },
        ),
        "no-code" => state.append(
            &ctx,
            scanner::EntryData {
                source: "Plain image.png".into(),
                image: Ok(core::scan_rgba(16, 16, vec![255; 16 * 16 * 4]).unwrap()),
            },
        ),
        "error" => state.append(
            &ctx,
            scanner::EntryData {
                source: "Damaged image.png".into(),
                image: Err("This image could not be decoded. Try another image file.".into()),
            },
        ),
        "binary" => {
            let mut image = sample_image();
            image.result.codes[0].text = None;
            image.result.codes[0].payload_base64 = "AAECAwQF".repeat(5000);
            image.result.codes[0].byte_length = 30000;
            state.append(
                &ctx,
                scanner::EntryData {
                    source: "Synthetic binary QR.png".into(),
                    image: Ok(image),
                },
            );
        }
        _ => {}
    }
    harness.run_steps(5);
}

#[test]
fn scanner_native_workspace_has_image_actions_without_a_base64_editor() {
    for (width, height, mobile, dark) in [(1280.0, 820.0, false, false), (390.0, 780.0, true, true)]
    {
        let mut harness = fixture(width, height, mobile, dark);
        scanner_state(&mut harness, "empty");
        for label in ["Open images", "Paste image", "Use camera"] {
            visible_control(&mut harness, Role::Button, label);
        }
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, "Input")
                .is_none()
        );
        assert!(harness.query_by_role(Role::MultilineTextInput).is_none());
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Run tool")
                .is_none()
        );
        assert_eq!(
            harness.state().utilities.inspect()["scanner"]["cameraActive"],
            false
        );
    }
}

#[test]
fn scanner_results_offer_exact_copy_and_only_explicit_safe_web_links() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    scanner_state(&mut harness, "result");
    visible_control(&mut harness, Role::Button, "Copy content");
    visible_control(&mut harness, Role::Button, "Open link");
    assert!(!harness.state().utilities.is_busy());
    for input in [
        "file:///tmp/secret",
        "javascript:alert(1)",
        "data:text/html,test",
        "https://user:pass@example.com",
        "https://example.com\n",
        " https://example.com",
    ] {
        assert!(scanner::safe_link(input).is_none(), "{input}");
    }
    assert_eq!(
        scanner::safe_link("https://example.com/a?x=1&y=2").as_deref(),
        Some("https://example.com/a?x=1&y=2")
    );
    let ctx = harness.ctx.clone();
    let mut image = sample_image();
    image.result.codes[0].text = None;
    image.result.codes[0].payload_base64 = "AAEC/w==".into();
    harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("qr-scanner")
        .unwrap()
        .scanner
        .append(
            &ctx,
            scanner::EntryData {
                source: "Binary.png".into(),
                image: Ok(image),
            },
        );
    harness.run_steps(4);
    visible_control(&mut harness, Role::Button, "Copy Base64");
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Open link")
            .is_none()
    );
}

#[test]
fn scanner_camera_duplicates_and_no_code_frames_preserve_file_results_on_stop() {
    let ctx = egui::Context::default();
    let mut state = scanner::State::default();
    state.append(
        &ctx,
        scanner::EntryData {
            source: "File.png".into(),
            image: Ok(sample_image()),
        },
    );
    let image = sample_image();
    state.camera_frame(&ctx, image.clone());
    state.camera_frame(&ctx, image);
    state.camera_frame(
        &ctx,
        core::scan_rgba(16, 16, vec![255; 16 * 16 * 4]).unwrap(),
    );
    assert_eq!(state.inspect()["sources"].as_array().unwrap().len(), 2);
    state.stop_camera();
    assert_eq!(state.inspect()["sources"][0]["source"], "File.png");
    assert_eq!(state.inspect()["sources"][1]["source"], "Camera");
    assert_eq!(state.inspect()["cameraActive"], false);
}

#[test]
fn scanner_failed_and_no_code_sources_do_not_erase_previous_results_or_drafts() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    scanner_state(&mut harness, "result");
    scanner_state(&mut harness, "error");
    scanner_state(&mut harness, "no-code");
    let before = harness.state().utilities.inspect()["scanner"]["sources"].clone();
    assert_eq!(before.as_array().unwrap().len(), 3);
    assert!(!before[0]["result"]["codes"].as_array().unwrap().is_empty());
    harness.state_mut().utilities.browse("Design").unwrap();
    harness.state_mut().utilities.select("qr-scanner").unwrap();
    assert_eq!(
        harness.state().utilities.inspect()["scanner"]["sources"],
        before
    );
    assert!(harness.state().utilities.has_unsaved_work());
    harness.state_mut().utilities.suspend();
    assert_eq!(
        harness.state().utilities.inspect()["scanner"]["sources"],
        before
    );
}

#[test]
fn scanner_files_are_bounded_regular_files_and_cancel_discards_worker_results() {
    struct TemporaryDirectory(std::path::PathBuf);
    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).unwrap();
    let suffix: String = random.iter().map(|n| format!("{n:02x}")).collect();
    let directory =
        TemporaryDirectory(std::env::temp_dir().join(format!("polymath-scanner-test-{suffix}")));
    std::fs::create_dir(&directory.0).unwrap();
    assert!(
        scanner::scan_file(directory.0.as_path())
            .unwrap_err()
            .contains("regular")
    );
    let oversized = directory.0.as_path().join("oversized.png");
    std::fs::File::create(&oversized)
        .unwrap()
        .set_len(core::MAX_SCAN_BYTES as u64 + 1)
        .unwrap();
    assert!(
        scanner::scan_file(&oversized)
            .unwrap_err()
            .contains("32 MiB")
    );
    let corrupt = directory.0.as_path().join("corrupt.png");
    std::fs::write(&corrupt, b"not an image").unwrap();
    assert!(scanner::scan_file(&corrupt).is_err());
    let ctx = egui::Context::default();
    let mut state = scanner::State::default();
    state.scan_files(&ctx, vec![corrupt]).unwrap();
    state.cancel();
    for _ in 0..5 {
        state.tick(&ctx);
    }
    assert_eq!(state.inspect()["sources"].as_array().unwrap().len(), 0);
    assert!(!state.busy());
    assert!(
        state
            .scan_files(&ctx, vec![oversized; scanner::MAX_SOURCES + 1])
            .is_err()
    );
}

#[test]
#[ignore = "Bounded synthetic GPU scanner review; no real camera, clipboard or native picker"]
fn scanner_capture_empty_results_failures_and_binary() {
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_SCANNER_CAPTURE_DIR").expect("fresh capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite evidence");
    let start = Instant::now();
    let mut rows = Vec::new();
    let mut total = 0;
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ] {
        for case in ["empty", "result", "no-code", "error", "binary"] {
            assert!(start.elapsed() < Duration::from_secs(180));
            let mut harness = fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            harness.set_render_cursor(false);
            scanner_state(&mut harness, case);
            if case == "result" {
                visible_control(&mut harness, Role::Button, "Copy content");
            }
            if case == "binary" {
                visible_control(&mut harness, Role::Button, "Copy Base64");
            }
            let file = format!("{profile}-{case}.png");
            harness.render().unwrap().save(out.join(&file)).unwrap();
            let bytes = std::fs::metadata(out.join(&file)).unwrap().len();
            total += bytes;
            assert!(total < 32 * 1024 * 1024);
            rows.push(serde_json::json!({"file":file,"bytes":bytes,"profile":profile,"case":case}));
        }
    }
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","bytes":total,"captures":rows,"scope":"20 synthetic native component states at125%; camera and clipboard never opened; binary payload is synthetic UI stress data."})).unwrap()).unwrap();
}

#[test]
fn scanner_avif_adapter_and_preview_keep_bounds_and_aspect_ratio() {
    let avif =
        include_bytes!("../../lightcraft/crates/codecs/tests/fixtures/quad-444-gbr-lossless.avif");
    let image = scanner::scan_host_bytes(avif).unwrap();
    assert_eq!(image.result.image_format.as_deref(), Some("AVIF"));
    assert_eq!((image.preview_width, image.preview_height), (33, 17));
    for (width, height) in [(0, 1), (8193, 1), (8192, 8192), (4001, 4000)] {
        assert!(scanner::validate_avif_dimensions(width, height).is_err());
    }
    assert!(scanner::validate_avif_dimensions(4000, 4000).is_ok());
    for (width, height) in [(1200u32, 600u32), (600, 1200)] {
        let image =
            core::scan_rgba(width, height, vec![255; (width * height * 4) as usize]).unwrap();
        assert_eq!(image.preview_width * height, image.preview_height * width);
        assert_eq!(
            image.preview_width.max(image.preview_height),
            core::SCAN_PREVIEW_EDGE
        );
        assert_eq!(
            image.preview_rgba.len(),
            (image.preview_width * image.preview_height * 4) as usize
        );
    }
}

#[test]
fn scanner_explicit_pasted_pixels_scan_without_reading_system_clipboard() {
    let ctx = egui::Context::default();
    let mut state = scanner::State::default();
    let image = std::sync::Arc::new(egui::ColorImage::filled([32, 16], egui::Color32::WHITE));
    state.paste_pixels(&ctx, image);
    let deadline = Instant::now() + Duration::from_secs(3);
    while state.busy() {
        state.tick(&ctx);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    let data = state.inspect();
    assert_eq!(data["sources"][0]["source"], "Clipboard image");
    assert_eq!(data["sources"][0]["result"]["status"], "no-code");
}

#[test]
fn scanner_worker_panic_reports_error_and_next_scan_still_completes() {
    fn finish(state: &mut scanner::State, ctx: &egui::Context) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while state.busy() {
            state.tick(ctx);
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let ctx = egui::Context::default();
    let mut state = scanner::State::default();
    state.append(
        &ctx,
        scanner::EntryData {
            source: "Preserved.png".into(),
            image: Ok(sample_image()),
        },
    );
    state.worker(&ctx, |_, _| panic!("synthetic decoder panic"));
    finish(&mut state, &ctx);
    assert!(state.error.as_deref().unwrap().contains("unexpectedly"));
    assert!(state.notice.is_none());
    assert_eq!(state.inspect()["sources"].as_array().unwrap().len(), 1);
    state.paste_pixels(
        &ctx,
        std::sync::Arc::new(egui::ColorImage::filled([16, 16], egui::Color32::WHITE)),
    );
    finish(&mut state, &ctx);
    assert!(state.error.is_none());
    assert_eq!(state.inspect()["sources"].as_array().unwrap().len(), 2);
}

#[cfg(target_os = "macos")]
#[test]
fn scanner_open_rejects_fifo_and_symbolic_link_without_reading_targets() {
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).unwrap();
    let suffix: String = random.iter().map(|n| format!("{n:02x}")).collect();
    let directory = std::env::temp_dir().join(format!("polymath-scanner-open-{suffix}"));
    std::fs::create_dir(&directory).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(directory.clone());
    let fifo = directory.join("pipe.png");
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let start = Instant::now();
    assert!(scanner::scan_file(&fifo).unwrap_err().contains("regular"));
    assert!(start.elapsed() < Duration::from_secs(1));
    let target = directory.join("target.png");
    std::fs::write(&target, b"untouched").unwrap();
    let link = directory.join("link.png");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(scanner::scan_file(&link).is_err());
    assert_eq!(std::fs::read(target).unwrap(), b"untouched");
}

#[test]
fn scanner_camera_deduplicates_same_codes_in_different_detection_order() {
    let ctx = egui::Context::default();
    let mut state = scanner::State::default();
    let mut image = sample_image();
    let mut second = image.result.codes[0].clone();
    second.payload_base64 = "U2Vjb25k".into();
    second.text = Some("Second".into());
    image.result.codes.push(second);
    state.camera_frame(&ctx, image.clone());
    image.result.codes.reverse();
    state.camera_frame(&ctx, image);
    assert_eq!(state.inspect()["sources"].as_array().unwrap().len(), 1);
}

#[test]
fn scanner_long_payload_keeps_preview_bounded_and_details_and_history_reachable() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        let mut harness = fixture(width, height, mobile, dark);
        harness.ctx.set_zoom_factor(1.25);
        harness.run_steps(1);
        harness.set_size(vec2(width, height));
        scanner_state(&mut harness, "result");
        scanner_state(&mut harness, "binary");
        visible_control(&mut harness, Role::Button, "Copy Base64");
        let clip = harness
            .ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::unique((
                    "qr-scanner-payload-clip",
                    1usize,
                    0usize,
                )))
            })
            .unwrap();
        assert!(clip.height() <= 144.5 && clip.height() > 0.0, "{clip:?}");
        harness.get_by_label("Details · code 1").scroll_to_me();
        harness.run_steps(4);
        let details = harness.get_by_label("Details · code 1").rect();
        assert!(
            harness
                .ctx
                .content_rect()
                .expand(0.5)
                .contains_rect(details)
        );
        visible_control(&mut harness, Role::Button, "Copy code 1");
        assert_eq!(harness.state().utilities.inspect()["scanner"]["sources"][1]["result"]["codes"][0]["payloadBase64"].as_str().unwrap().len(), 40000);
    }
}
