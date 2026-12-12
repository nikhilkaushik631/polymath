//! Native component behavior only; no user files, platform dialogs or system clipboard.
use super::*;

const ROUTES: [(&str, &str, &str); 4] = [
    ("html-formatter", "HTML source", "Format HTML"),
    ("html-minifier", "HTML source", "Minify HTML"),
    ("css-formatter", "CSS source", "Format CSS"),
    ("css-minifier", "CSS source", "Minify CSS"),
];

fn native_context(harness: &mut Harness<'_, Fixture>) {
    crate::ui_kit::apply_app_theme(&harness.ctx, harness.state().dark);
    // Match the app's on-demand system fallback; do not suppress missing-glyph
    // checks or replace the Unicode fixture with an ASCII-only approximation.
    static SYSTEM_FONTS: std::sync::OnceLock<
        std::sync::Arc<egui_system_font_provider::SystemFontProvider>,
    > = std::sync::OnceLock::new();
    harness.ctx.add_font_provider(
        SYSTEM_FONTS
            .get_or_init(|| {
                std::sync::Arc::new(egui_system_font_provider::SystemFontProvider::new())
            })
            .clone(),
    );
    harness.run_steps(1);
}

fn markup_fixture(width: f32, height: f32, mobile: bool, dark: bool) -> Harness<'static, Fixture> {
    let mut harness = super::fixture(width, height, mobile, dark);
    native_context(&mut harness);
    harness
}

fn select(harness: &mut Harness<'_, Fixture>, id: &str) {
    harness.state_mut().utilities.select(id).unwrap();
    harness.run_steps(4);
}

fn set_input(harness: &mut Harness<'_, Fixture>, input: &str, parameters: Parameters) {
    harness
        .state_mut()
        .utilities
        .set_input(input.into(), parameters)
        .unwrap();
    harness.run_steps(4);
}

fn activate(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(2);
    finish_job(harness);
}

fn copied(harness: &Harness<'_, Fixture>) -> String {
    harness
        .ctx
        .data(|data| data.get_temp::<String>(egui::Id::unique("markup-formatters-exact-copy")))
        .expect("actual explicit copy action")
}

fn assert_disabled(harness: &Harness<'_, Fixture>, label: &str) {
    assert!(
        harness
            .get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .is_disabled(),
        "{label} must be unavailable for an absent or stale result"
    );
}

fn checked_rect(
    harness: &mut Harness<'_, Fixture>,
    role: Role,
    label: &str,
    scroll: bool,
) -> egui::Rect {
    if scroll {
        harness.get_by_role_and_label(role, label).scroll_to_me();
        harness.run_steps(4);
    }
    let rect = harness.get_by_role_and_label(role, label).rect();
    let bounds = harness.ctx.content_rect();
    if !bounds.expand(0.5).contains_rect(rect) {
        if let Some(directory) = std::env::var_os("POLYMATH_MARKUP_FAILURE_DIR") {
            let directory = std::path::PathBuf::from(directory);
            if directory.is_absolute() && std::fs::create_dir_all(&directory).is_ok() {
                let safe: String = label
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect();
                let path = directory.join(format!("visibility-{}-{safe}.png", std::process::id()));
                if !path.exists() {
                    if let Ok(image) = harness.render() {
                        let _ = image.save(path);
                    }
                }
            }
        }
    }
    assert!(
        bounds.expand(0.5).contains_rect(rect),
        "{label}: {rect:?} outside {bounds:?}"
    );
    rect
}

#[test]
fn markup_initial_inputs_actions_fit_all_routes_light_dark_narrow_at_125_percent() {
    for (width, height, mobile, dark) in [
        (1280.0, 820.0, false, false),
        (1280.0, 820.0, false, true),
        (390.0, 780.0, true, false),
        (390.0, 780.0, true, true),
    ] {
        for (id, label, action) in ROUTES {
            let mut harness = markup_fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            select(&mut harness, id);
            checked_rect(&mut harness, Role::MultilineTextInput, label, false);
            checked_rect(&mut harness, Role::Button, action, false);
            for label in ["HTML", "CSS", "Beautify", "Minify", "Open", "Clear source"] {
                checked_rect(&mut harness, Role::Button, label, false);
            }
            assert_disabled(&harness, "Copy result");
            assert_disabled(&harness, "Save result");
            assert!(harness.state().utilities.current_input().is_empty());
        }
    }
}

#[test]
fn markup_narrow_result_keeps_readable_height_and_notes_below_editor() {
    for dark in [false, true] {
        let mut harness = markup_fixture(390.0, 780.0, true, dark);
        harness.ctx.set_zoom_factor(1.25);
        harness.run_steps(1);
        harness.set_size(vec2(390.0, 780.0));
        select(&mut harness, "css-formatter");
        set_input(
            &mut harness,
            ".notice{color:teal;padding:8px 12px}",
            Parameters::new(),
        );
        activate(&mut harness, "Format CSS");
        let result = checked_rect(&mut harness, Role::MultilineTextInput, "Result", true);
        let viewport = harness
            .ctx
            .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("markup-result-clip")))
            .expect("rendered result viewport");
        assert!(
            (128.0..=210.5).contains(&viewport.height()),
            "Result must retain a bounded, usable viewport: {viewport:?}"
        );
        assert!(
            viewport.expand(0.5).contains_rect(result),
            "All four short result lines must remain visible: {result:?} in {viewport:?}"
        );
        let details = harness.get_by_label("Formatting details").rect();
        assert!(
            details.top() >= result.bottom(),
            "Details must follow the editor rather than overlap it"
        );
        assert_eq!(
            harness.state().utilities.current_input(),
            ".notice{color:teal;padding:8px 12px}"
        );
    }
}

#[test]
fn markup_language_switch_and_external_language_replacement_preserve_drafts() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "html-formatter");
    let html = "<p>original é 😀</p>";
    set_input(&mut harness, html, Parameters::new());
    activate(&mut harness, "4 spaces");
    activate(&mut harness, "CSS");
    set_input(&mut harness, "a{color:red}", Parameters::new());
    activate(&mut harness, "Tab");
    activate(&mut harness, "HTML");
    assert_eq!(harness.state().utilities.current_input(), html);
    assert_eq!(
        harness.state().utilities.sessions["html-formatter"].parameters["indent"],
        "4"
    );
    // API replacement explicitly chooses CSS. The old cached CSS must not overwrite it.
    set_input(
        &mut harness,
        "b{color:blue}",
        Parameters::from([("language".into(), "CSS".into())]),
    );
    assert_eq!(harness.state().utilities.current_input(), "b{color:blue}");
    activate(&mut harness, "HTML");
    assert_eq!(harness.state().utilities.current_input(), html);
    activate(&mut harness, "CSS");
    assert_eq!(harness.state().utilities.current_input(), "b{color:blue}");
    assert!(harness.state().utilities.has_unsaved_work());
}

#[test]
fn markup_hidden_option_only_draft_remains_unsaved_after_empty_copy() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "html-formatter");
    activate(&mut harness, "CSS");
    activate(&mut harness, "4 spaces");
    activate(&mut harness, "HTML");
    activate(&mut harness, "Format HTML");
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), "");
    assert!(
        harness.state().utilities.sessions["html-formatter"]
            .markup_formatters
            .has_draft_work()
    );
    assert!(harness.state().utilities.has_unsaved_work());
    activate(&mut harness, "CSS");
    assert_eq!(
        harness.state().utilities.sessions["html-formatter"].parameters["indent"],
        "4"
    );
}

#[test]
fn markup_result_is_readonly_selectable_and_exact_copy_has_no_added_bytes() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "html-minifier");
    let source = "\u{feff}<pre>é\r\n 😀 </pre> tail  ";
    set_input(&mut harness, source, Parameters::new());
    activate(&mut harness, "Minify HTML");
    let output = harness.state().utilities.sessions["html-minifier"]
        .output
        .as_ref()
        .unwrap()
        .text
        .clone();
    assert_eq!(
        output, source,
        "protected content, BOM and trailing text are exact"
    );
    checked_rect(&mut harness, Role::MultilineTextInput, "Result", true);
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    assert!(result.accesskit_node().data().is_read_only());
    assert_eq!(result.value().as_deref(), Some(source));
    result.focus();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(1);
    harness.event(egui::Event::Copy);
    harness.run_steps(1);
    assert!(
        harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| {
                matches!(command, egui::OutputCommand::CopyText(text) if text == source)
            }),
        "native text selection must copy the complete readonly source"
    );
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), source);
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Save result")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn markup_large_unicode_preview_is_bounded_but_copy_retains_complete_output() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "html-minifier");
    // The emoji starts one byte before the byte limit, so a byte-naive slice
    // would split its UTF-8 encoding. Protected text makes the golden exact.
    let source = format!("<pre>{}😀尾</pre>", "a".repeat(PREVIEW_BYTES - 6));
    assert_eq!(source.find('😀'), Some(PREVIEW_BYTES - 1));
    set_input(&mut harness, &source, Parameters::new());
    activate(&mut harness, "Minify HTML");
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    assert!(result.accesskit_node().data().is_read_only());
    let visible = result.value().expect("readonly preview");
    assert_eq!(visible.len(), PREVIEW_BYTES - 1);
    assert_eq!(visible, source[..PREVIEW_BYTES - 1]);
    assert!(std::str::from_utf8(visible.as_bytes()).is_ok());
    assert!(harness.query_by_label("Showing the first 16 KiB at a complete character boundary. Copy and Save retain the complete result.").is_some());
    activate(&mut harness, "Copy result");
    assert_eq!(copied(&harness), source);
    assert_eq!(
        harness.state().utilities.sessions["html-minifier"]
            .output
            .as_ref()
            .unwrap()
            .text,
        source
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Save result")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn markup_option_edit_failure_clear_and_import_cancel_preserve_work_safely() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "css-formatter");
    set_input(&mut harness, "a{color:red}", Parameters::new());
    activate(&mut harness, "Format CSS");
    activate(&mut harness, "Open");
    assert!(harness.state().utilities.sessions["css-formatter"].confirm_import);
    activate(&mut harness, "Keep current input");
    activate(&mut harness, "Copy result");
    let previous = copied(&harness);
    activate(&mut harness, "4 spaces");
    assert_disabled(&harness, "Copy result");
    assert_disabled(&harness, "Save result");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MultilineTextInput, "Result")
            .value()
            .as_deref(),
        Some(previous.as_str())
    );
    activate(&mut harness, "Minify");
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "4 spaces")
            .is_none()
    );
    activate(&mut harness, "Beautify");
    assert_eq!(
        harness.state().utilities.sessions["css-formatter"].parameters["indent"],
        "4"
    );
    set_input(&mut harness, "a{color:'unterminated}", Parameters::new());
    activate(&mut harness, "Format CSS");
    assert!(
        harness.state().utilities.sessions["css-formatter"]
            .error
            .is_some()
    );
    assert_disabled(&harness, "Copy result");
    let invalid = harness.state().utilities.current_input().to_owned();
    activate(&mut harness, "Clear source");
    activate(&mut harness, "Keep source");
    assert_eq!(harness.state().utilities.current_input(), invalid);
    activate(&mut harness, "Clear source");
    activate(&mut harness, "Clear this source");
    assert!(harness.state().utilities.current_input().is_empty());
    assert_disabled(&harness, "Save result");
}

#[test]
fn markup_byte_bounds_and_metrics_use_utf8_not_character_count() {
    assert_eq!(
        markup_formatters::byte_metrics("é😀".len(), "é".len(), true),
        "6 bytes → 2 bytes · 66.7% smaller"
    );
    assert_eq!(
        markup_formatters::byte_metrics(2, 3, true),
        "2 bytes → 3 bytes · 50.0% larger"
    );
    // Equal byte counts do not prove identical content (e.g. SQL keyword case).
    assert_eq!(
        markup_formatters::byte_metrics(6, 6, true),
        "6 bytes → 6 bytes · Same size"
    );
    assert_eq!(
        markup_formatters::byte_metrics(0, 0, true),
        "0 bytes → 0 bytes"
    );
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "css-minifier");
    set_input(&mut harness, "a{}", Parameters::new());
    let too_large = "é".repeat(core::MAX_MARKUP_INPUT_BYTES / 2 + 1);
    assert!(
        harness
            .state_mut()
            .utilities
            .set_input(too_large.clone(), Parameters::new())
            .is_err()
    );
    assert_eq!(harness.state().utilities.current_input(), "a{}");
    checked_rect(&mut harness, Role::MultilineTextInput, "CSS source", true);
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "CSS source")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(1);
    harness.event(egui::Event::Paste(too_large));
    harness.run_steps(3);
    assert_eq!(
        harness.state().utilities.current_input(),
        "a{}",
        "oversized replace-paste must restore selection deletion"
    );
}

#[test]
fn markup_reset_invalidates_delayed_worker_and_clears_both_drafts() {
    let mut harness = markup_fixture(1100.0, 880.0, false, false);
    select(&mut harness, "html-formatter");
    set_input(&mut harness, "<p>keep</p>", Parameters::new());
    activate(&mut harness, "CSS");
    set_input(&mut harness, "a{}", Parameters::new());
    let tool = core::find("html-formatter").unwrap();
    let old_revision = harness.state().utilities.sessions[tool.id].revision;
    let (sender, receiver) = mpsc::channel();
    harness.state_mut().utilities.job = Some(Job {
        tool: tool.id,
        revision: old_revision,
        receiver,
    });
    Utilities::clear_session(
        harness
            .state_mut()
            .utilities
            .sessions
            .get_mut(tool.id)
            .unwrap(),
        tool,
    );
    sender
        .send(Ok(Some(Event::MarkupOutput {
            output: Output {
                text: "late result".into(),
                extension: "html",
            },
            notes: vec![],
            source_bytes: 0,
        })))
        .unwrap();
    harness.run_steps(3);
    assert!(harness.state().utilities.sessions[tool.id].output.is_none());
    assert!(
        !harness.state().utilities.sessions[tool.id]
            .markup_formatters
            .has_draft_work()
    );
    assert!(!harness.state().utilities.has_unsaved_work());
    activate(&mut harness, "CSS");
    assert!(harness.state().utilities.current_input().is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn markup_file_import_rejects_fifo_without_writer_and_preserves_regular_symlink_bytes() {
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).unwrap();
    let suffix: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let directory = std::env::temp_dir().join(format!("polymath-markup-import-{suffix}"));
    std::fs::create_dir(&directory).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(directory.clone());
    let fifo = directory.join("source.html");
    // rustix::mkfifoat is unavailable on Apple targets. Reuse the repository's
    // safe system utility approach rather than adding unsafe code or a dependency.
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let (sender, receiver) = mpsc::channel();
    let pipe = fifo.clone();
    let worker = std::thread::spawn(move || {
        let _ = sender.send(read_input_with_limit(
            &pipe,
            core::MAX_MARKUP_INPUT_BYTES,
            true,
        ));
    });
    let result = receiver.recv_timeout(Duration::from_secs(1));
    if result.is_err() {
        // Release an accidentally blocking reader before failing, if one exists.
        use std::os::unix::fs::OpenOptionsExt;
        let _ = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
            .open(&fifo);
    }
    assert!(
        result
            .expect("FIFO import must not wait for a writer")
            .unwrap_err()
            .contains("regular")
    );
    worker.join().unwrap();
    let target = directory.join("target.css");
    let expected = "\u{feff}a{--value: é\r\n 😀;}";
    std::fs::write(&target, expected.as_bytes()).unwrap();
    let link = directory.join("chosen.css");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(
        read_input_with_limit(&link, core::MAX_MARKUP_INPUT_BYTES, true).unwrap(),
        expected
    );
    assert_eq!(std::fs::read(&target).unwrap(), expected.as_bytes());
}

#[test]
#[ignore = "Dedicated markup GPU capture; synthetic component data only"]
fn markup_capture_workspaces_and_errors() {
    const CASES: [&str; 13] = [
        "html-formatter-initial",
        "html-minifier-initial",
        "css-formatter-initial",
        "css-minifier-initial",
        "html-result",
        "css-result",
        "html-minify-result",
        "css-minify-result",
        "error",
        "stale",
        "empty",
        "long-source",
        "comments",
    ];
    let filter = std::env::var("POLYMATH_MARKUP_CAPTURE_CASE").ok();
    if let Some(case) = filter.as_deref() {
        assert!(CASES.contains(&case), "unknown/empty capture case");
    }
    let out = std::path::PathBuf::from(
        std::env::var_os("POLYMATH_MARKUP_CAPTURE_DIR").expect("fresh capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite evidence");
    let start = Instant::now();
    let mut rows = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1280.0, 820.0, false, false),
        ("desktop-dark", 1280.0, 820.0, false, true),
        ("narrow-light", 390.0, 780.0, true, false),
        ("narrow-dark", 390.0, 780.0, true, true),
    ] {
        for case in CASES {
            if filter.as_deref().is_some_and(|value| value != case) {
                continue;
            }
            assert!(start.elapsed() < Duration::from_secs(480));
            let mut harness = markup_fixture(width, height, mobile, dark);
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(vec2(width, height));
            harness.set_render_cursor(false);
            if let Some(id) = case.strip_suffix("-initial") {
                select(&mut harness, id);
            } else {
                let id = match case {
                    "css-result" | "comments" | "error" | "stale" => "css-formatter",
                    "css-minify-result" => "css-minifier",
                    "html-minify-result" => "html-minifier",
                    _ => "html-formatter",
                };
                select(&mut harness, id);
                let source = match case {
                    "css-result" | "css-minify-result" | "stale" => {
                        ".notice{color:teal;padding:8px 12px}"
                    }
                    "comments" => "/*! License retained */\n/* ordinary note */\na{color:teal}",
                    "error" => "a{color:'unterminated}",
                    "empty" => "",
                    _ => {
                        "<section><h2>Local source</h2><p>Keep <em>meaningful</em> spacing.</p></section>"
                    }
                };
                let long = "<p>Bounded source stays editable; no scripts or resources run.</p>\n"
                    .repeat(100);
                set_input(
                    &mut harness,
                    if case == "long-source" { &long } else { source },
                    Parameters::new(),
                );
                let run = markup_formatters::run_label(
                    &harness.state().utilities.sessions[id].parameters,
                );
                activate(&mut harness, &run);
                if case == "stale" {
                    activate(&mut harness, "4 spaces");
                }
                if case != "error" && case != "long-source" && !mobile {
                    checked_rect(&mut harness, Role::MultilineTextInput, "Result", false);
                }
                if (mobile || case == "long-source") && case != "error" {
                    checked_rect(&mut harness, Role::Button, "Copy result", true);
                }
            }
            let name = format!("{profile}-{case}.png");
            harness.render().unwrap().save(out.join(&name)).unwrap();
            let size = std::fs::metadata(out.join(&name)).unwrap().len();
            bytes += size;
            assert!(bytes < 48 * 1024 * 1024);
            rows.push(serde_json::json!({"file":name,"profile":profile,"case":case,"bytes":size}));
        }
    }
    assert_eq!(rows.len(), if filter.is_some() { 4 } else { 52 });
    std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","captures":rows,"bytes":bytes,"scale":1.25,"selectedCase":filter,"scope":"Synthetic native components only. No OS picker, system clipboard or native save acceptance."})).unwrap()).unwrap();
}
