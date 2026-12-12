//! Lightweight interaction tests for the native Utilities workspace.
//! No document engines, user files, platform dialogs or external services are opened.
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::time::{Duration, Instant};

struct Fixture {
    utilities: Utilities,
    mobile: bool,
    dark: bool,
}

impl eframe::App for Fixture {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.utilities.tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.utilities.show(ui, frame, self.dark, self.mobile);
    }
}

fn fixture(width: f32, height: f32, mobile: bool, dark: bool) -> Harness<'static, Fixture> {
    let mut harness = Harness::builder()
        .with_size(vec2(width, height))
        .with_context_setup(crate::home_fonts::install)
        .build_eframe(move |_| Fixture {
            utilities: Utilities::default(),
            mobile,
            dark,
        });
    egui_extras::install_image_loaders(&harness.ctx);
    crate::home_fonts::add_indic_system_fallbacks(&harness.ctx);
    harness.run_steps(3);
    harness
}

fn visible_control(harness: &mut Harness<'_, Fixture>, role: Role, label: &str) -> egui::Rect {
    harness.get_by_role_and_label(role, label).scroll_to_me();
    harness.run_steps(4);
    let rect = harness.get_by_role_and_label(role, label).rect();
    let bounds = harness.ctx.content_rect();
    assert!(
        bounds.expand(0.5).contains_rect(rect),
        "{label} should scroll into {bounds:?}, got {rect:?}"
    );
    rect
}

fn finish_job(harness: &mut Harness<'_, Fixture>) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        harness.run_steps(1);
        if !harness.state().utilities.is_busy() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "bounded local tool did not finish"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    harness.run_steps(3);
}

#[test]
fn search_select_run_and_copy_use_real_selectable_output() {
    let mut harness = fixture(960.0, 760.0, false, false);
    let count_label = format!(
        "{} tools · local processing; HTTP sends on request",
        core::tools().count()
    );
    assert!(harness.query_by_label(&count_label).is_some());
    assert!(harness.query_by_label("Coming soon").is_none());
    harness
        .get_by_role_and_label(Role::TextInput, "Search tools")
        .focus();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::TextInput, "Search tools")
        .type_text("uppercase");
    harness.run_steps(3);
    let tool_name = core::find("uppercase").expect("uppercase utility").name;
    harness
        .get_by_role_and_label(Role::Button, tool_name)
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().utilities.selected, Some("uppercase"));
    assert!(
        harness
            .query_by_role_and_label(
                Role::Button,
                core::find("length-converter").expect("length utility").name,
            )
            .is_none(),
        "search should filter unrelated catalogue entries"
    );
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Input")
        .focus();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Input")
        .type_text("Polymath café");
    harness.run_steps(3);
    assert_eq!(
        harness.state().utilities.sessions["uppercase"].input,
        "Polymath café"
    );
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    assert_eq!(
        harness.state().utilities.inspect()["output"],
        "POLYMATH CAFÉ"
    );
    visible_control(&mut harness, Role::MultilineTextInput, "Result");
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    assert_eq!(result.value().as_deref(), Some("POLYMATH CAFÉ"));
    assert!(result.accesskit_node().data().is_read_only());
    result.focus();
    harness.run_steps(2);
    // A result must remain a real selectable text field, not a painted label.
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(2);
    harness.event(egui::Event::Copy);
    harness.run_steps(1);
    assert!(
        harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| {
                matches!(command, egui::OutputCommand::CopyText(text) if text == "POLYMATH CAFÉ")
            }),
        "keyboard selection should copy the actual transformed result"
    );
    visible_control(&mut harness, Role::Button, "Copy result");
    harness
        .get_by_role_and_label(Role::Button, "Copy result")
        .click();
    harness.run_steps(3);
    assert!(
        harness.state().utilities.has_unsaved_work(),
        "copying the result must not make the original scratch input evictable"
    );
    assert_eq!(
        harness.state().utilities.sessions["uppercase"].input,
        "Polymath café"
    );
    assert_eq!(
        harness.state().utilities.sessions["uppercase"]
            .note
            .as_deref(),
        Some("Result copied.")
    );
}

#[test]
fn phone_catalogue_and_parameter_forms_fit_and_scroll() {
    for (width, height) in [
        (320.0, 568.0),
        (360.0, 640.0),
        (412.0, 850.0),
        (320.0, 320.0),
    ] {
        for dark in [false, true] {
            let mut harness = fixture(width, height, true, dark);
            let search = visible_control(&mut harness, Role::TextInput, "Search tools");
            assert!(search.height() >= 48.0, "search target: {search:?}");
            harness
                .state_mut()
                .utilities
                .select("responsive-font-calculator")
                .expect("registered calculator");
            harness
                .state_mut()
                .utilities
                .set_input("16".into(), Parameters::new())
                .expect("bounded input");
            harness.run_steps(4);
            for label in [
                "Maximum size (px)",
                "Minimum viewport (px)",
                "Maximum viewport (px)",
                "Root font size (px)",
            ] {
                let rect = visible_control(&mut harness, Role::TextInput, label);
                assert!(rect.height() >= 48.0, "phone parameter {label}: {rect:?}");
                assert!(rect.width() >= 120.0, "usable input width: {rect:?}");
            }
            let run = visible_control(&mut harness, Role::Button, "Run tool");
            assert!(run.height() >= 48.0, "run target: {run:?}");
            harness
                .get_by_role_and_label(Role::Button, "Run tool")
                .click();
            harness.run_steps(1);
            finish_job(&mut harness);
            assert!(
                harness.state().utilities.inspect()["output"]
                    .as_str()
                    .expect("calculated result")
                    .contains("320 px viewport: 16 px text")
            );
            for label in ["Copy result", "Save result"] {
                let rect = visible_control(&mut harness, Role::Button, label);
                assert!(rect.height() >= 48.0, "phone action {label}: {rect:?}");
            }
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Use as input")
                    .is_none(),
                "a font-size report is not a valid numeric input"
            );
            visible_control(&mut harness, Role::Button, "All utilities");
            harness
                .get_by_role_and_label(Role::Button, "All utilities")
                .click();
            harness.run_steps(3);
            assert!(harness.state().utilities.selected.is_none());
            assert!(harness.state().utilities.has_unsaved_work());
            visible_control(&mut harness, Role::TextInput, "Search tools");
        }
    }
}

#[test]
fn favorite_navigation_keeps_inputs_results_and_serializes_only_tool_preferences() {
    let mut harness = fixture(360.0, 640.0, true, true);
    harness
        .state_mut()
        .utilities
        .select("lowercase")
        .expect("tool");
    harness
        .state_mut()
        .utilities
        .set_input("KEEP THIS PRIVATE".into(), Parameters::new())
        .expect("input");
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Add favorite")
        .click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().utilities.preferences.favorites,
        ["lowercase"]
    );
    assert!(harness.state_mut().utilities.take_preferences_changed());
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    visible_control(&mut harness, Role::Button, "All utilities");
    harness
        .get_by_role_and_label(Role::Button, "All utilities")
        .click();
    harness.run_steps(3);
    harness.get_by_label("Favorites only").click();
    harness.run_steps(3);
    let tool_name = core::find("lowercase").expect("tool").name;
    visible_control(&mut harness, Role::Button, tool_name);
    harness
        .get_by_role_and_label(Role::Button, tool_name)
        .click();
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions["lowercase"];
    assert_eq!(session.input, "KEEP THIS PRIVATE");
    assert_eq!(
        session.output.as_ref().expect("result").text,
        "keep this private"
    );
    assert!(session.unsaved);
    let persisted =
        serde_json::to_string(&harness.state().utilities.preferences).expect("preferences");
    assert!(persisted.contains("lowercase"));
    assert!(!persisted.to_ascii_lowercase().contains("private"));
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Remove favorite")
            .is_some()
    );
}

#[test]
fn editing_input_invalidates_old_result_and_clear_requires_confirmation() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("uppercase")
        .expect("tool");
    harness
        .state_mut()
        .utilities
        .set_input("first".into(), Parameters::new())
        .expect("input");
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    assert_eq!(harness.state().utilities.inspect()["output"], "FIRST");
    visible_control(&mut harness, Role::MultilineTextInput, "Input");
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Input")
        .focus();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Input")
        .type_text(" second");
    harness.run_steps(3);
    assert!(
        harness.state().utilities.sessions["uppercase"]
            .output
            .is_none()
    );
    assert!(harness.state().utilities.has_unsaved_work());
    harness
        .get_by_role_and_label(Role::Button, "Reset tool")
        .click();
    harness.run_steps(3);
    assert!(
        !harness.state().utilities.sessions["uppercase"]
            .input
            .is_empty()
    );
    visible_control(&mut harness, Role::Button, "Keep work");
    harness
        .get_by_role_and_label(Role::Button, "Keep work")
        .click();
    harness.run_steps(3);
    assert!(
        !harness.state().utilities.sessions["uppercase"]
            .input
            .is_empty()
    );
    visible_control(&mut harness, Role::Button, "Reset tool");
    harness
        .get_by_role_and_label(Role::Button, "Reset tool")
        .click();
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Clear tool");
    harness
        .get_by_role_and_label(Role::Button, "Clear tool")
        .click();
    harness.run_steps(3);
    assert!(
        harness.state().utilities.sessions["uppercase"]
            .input
            .is_empty()
    );
    assert!(!harness.state().utilities.has_unsaved_work());
}

#[test]
fn changing_tool_state_cannot_receive_stale_background_result() {
    let mut state = Utilities::default();
    state.select("uppercase").expect("tool");
    state
        .set_input("old input".into(), Parameters::new())
        .expect("input");
    let old_revision = state.sessions["uppercase"].revision;
    let (sender, receiver) = mpsc::channel();
    state.job = Some(Job {
        tool: "uppercase",
        revision: old_revision,
        receiver,
    });
    state
        .set_input("new input".into(), Parameters::new())
        .expect("input");
    sender
        .send(Ok(Some(Event::Output(Output::text("OLD INPUT")))))
        .expect("result");
    state.tick(&egui::Context::default());
    assert!(!state.is_busy());
    assert_eq!(state.sessions["uppercase"].input, "new input");
    assert!(state.sessions["uppercase"].output.is_none());
    assert!(state.has_unsaved_work());
}

#[test]
fn unicode_preview_stops_at_a_complete_character_and_copy_retains_full_output() {
    for bytes_before_emoji in 0..4 {
        let prefix = "a".repeat(PREVIEW_BYTES - bytes_before_emoji);
        let source = format!("{prefix}🧩tail");
        let excerpt = preview(&source);
        assert!(excerpt.len() <= PREVIEW_BYTES);
        assert!(source.starts_with(excerpt));
        assert!(source.is_char_boundary(excerpt.len()));
        let next = source[excerpt.len()..]
            .chars()
            .next()
            .expect("truncated tail");
        assert!(
            excerpt.len() + next.len_utf8() > PREVIEW_BYTES,
            "preview should keep the longest complete UTF-8 prefix"
        );
    }
    assert_eq!(preview("short café"), "short café");
    assert_eq!(preview(""), "");

    // Exercise the complete pipeline: a short preview must never become the
    // actual input to the worker or the content of the Copy result action.
    let source = format!("{}🧩tail", "a".repeat(PREVIEW_BYTES - 1));
    let expected = source.to_uppercase();
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("uppercase")
        .expect("tool");
    harness
        .state_mut()
        .utilities
        .set_input(source.clone(), Parameters::new())
        .expect("bounded Unicode input");
    harness.run_steps(3);
    let input = harness.get_by_role_and_label(Role::MultilineTextInput, "Input");
    assert!(input.accesskit_node().data().is_read_only());
    assert_eq!(input.value().as_deref(), Some(preview(&source)));
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    assert_eq!(
        harness.state().utilities.sessions["uppercase"]
            .output
            .as_ref()
            .expect("complete result")
            .text,
        expected
    );
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    assert_eq!(result.value().as_deref(), Some(preview(&expected)));
    visible_control(&mut harness, Role::Button, "Copy result");
    harness
        .get_by_role_and_label(Role::Button, "Copy result")
        .click();
    harness.run_steps(1);
    assert!(
        harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| {
                matches!(command, egui::OutputCommand::CopyText(text) if text == &expected)
            }),
        "Copy result must include the tail beyond the preview limit"
    );
    assert_eq!(
        harness.state().utilities.sessions["uppercase"].input,
        source
    );
    assert!(harness.state().utilities.has_unsaved_work());
}

#[test]
fn invalid_or_oversized_merged_options_leave_the_existing_session_unchanged() {
    let mut state = Utilities::default();
    state
        .select("find-replace")
        .expect("tool with text options");
    // Keep 100 bytes of the shared budget available after a valid 4096-byte
    // single-line option and the default "All" scope are counted.
    let original = "a".repeat(core::MAX_INPUT_BYTES - 4096 - 3 - 100);
    state
        .set_input(
            original.clone(),
            Parameters::from([("find".into(), "x".repeat(4096))]),
        )
        .expect("input plus first option fit the shared budget");
    let previous_revision = state.sessions["find-replace"].revision;
    let previous_parameters = state.sessions["find-replace"].parameters.clone();
    let attempts = [
        (
            "replacement input".into(),
            Parameters::from([("not_a_field".into(), "ignored?".into())]),
        ),
        // Only 200 new bytes are supplied, but merging the retained options
        // makes the full request exceed its 1 MiB budget.
        (
            original.clone(),
            Parameters::from([("replacement".into(), "y".repeat(200))]),
        ),
        (
            "small".into(),
            Parameters::from([("find".into(), "x".repeat(4097))]),
        ),
        (
            "small".into(),
            Parameters::from([("replacement".into(), "x".repeat(PREVIEW_BYTES + 1))]),
        ),
        // Count UTF-8 bytes, not Unicode scalar values.
        ("é".repeat(core::MAX_INPUT_BYTES / 2 + 1), Parameters::new()),
    ];
    for (input, options) in attempts {
        assert!(state.set_input(input, options).is_err());
        assert_eq!(state.sessions["find-replace"].input, original);
        assert_eq!(
            state.sessions["find-replace"].parameters,
            previous_parameters
        );
        assert_eq!(state.sessions["find-replace"].revision, previous_revision);
        assert!(state.has_unsaved_work());
    }
}

#[test]
fn bounded_text_uses_utf8_bytes_and_character_indices_without_partial_insertion() {
    use egui::TextBuffer;
    use egui::text::CharIndex;
    let mut value = "AéZ".to_owned();
    let mut buffer = BoundedText {
        text: &mut value,
        limit: 6,
        rejected: false,
    };
    assert_eq!(buffer.insert_text("🧩", CharIndex(1)), 0);
    assert!(buffer.rejected);
    assert_eq!(buffer.as_str(), "AéZ");
    buffer.rejected = false;
    assert_eq!(buffer.insert_text("Ω", CharIndex(2)), 1);
    assert_eq!(buffer.as_str(), "AéΩZ");
    assert!(!buffer.rejected);
    buffer.delete_char_range(CharIndex(1)..CharIndex(2));
    assert_eq!(buffer.as_str(), "AΩZ");
    assert_eq!(buffer.insert_text("éa", CharIndex(1)), 0);
    assert_eq!(
        buffer.as_str(),
        "AΩZ",
        "never insert only the fitting prefix"
    );
    assert!(buffer.rejected);
}

#[test]
fn oversized_paste_restores_selected_input_and_keeps_its_result() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("uppercase")
        .expect("tool");
    harness
        .state_mut()
        .utilities
        .set_input("keep café".into(), Parameters::new())
        .expect("input");
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let revision = harness.state().utilities.sessions["uppercase"].revision;
    visible_control(&mut harness, Role::MultilineTextInput, "Input");
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Input")
        .focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(2);
    harness.event(egui::Event::Paste("🧩".repeat(PREVIEW_BYTES / 4 + 1)));
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions["uppercase"];
    assert_eq!(
        session.input, "keep café",
        "failed paste must restore deleted selection"
    );
    assert_eq!(
        session.output.as_ref().expect("prior result").text,
        "KEEP CAFÉ"
    );
    assert_eq!(session.revision, revision);
    assert!(
        session
            .error
            .as_deref()
            .expect("paste error")
            .contains("previous input was kept")
    );
    assert!(session.unsaved);
}

#[test]
fn nested_result_accessibility_scroll_reveals_the_outer_form_viewport() {
    let mut harness = fixture(960.0, 480.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("totp-generator")
        .expect("tool");
    // Isolate scrolling from the engine/job: the option-rich form puts a short,
    // selectable result below the window even though its own scroll area fits it.
    harness
        .state_mut()
        .utilities
        .sessions
        .get_mut("totp-generator")
        .expect("session")
        .output = Some(Output::text("Synthetic scroll result"));
    harness.run_steps(3);
    let before = harness
        .get_by_role_and_label(Role::MultilineTextInput, "Result")
        .rect();
    assert!(
        before.bottom() > harness.ctx.content_rect().bottom(),
        "fixture must start outside the viewport"
    );
    let after = visible_control(&mut harness, Role::MultilineTextInput, "Result");
    assert!(
        after.height() <= 160.0,
        "short output keeps a bounded viewport"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MultilineTextInput, "Result")
            .value()
            .as_deref(),
        Some("Synthetic scroll result")
    );
}

#[test]
fn copying_or_saving_does_not_make_nondefault_secret_options_evictable() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("totp-generator")
        .expect("tool");
    // Public RFC 6238 test secret, not a user credential.
    harness
        .state_mut()
        .utilities
        .set_input(
            String::new(),
            Parameters::from([
                ("secret".into(), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into()),
                ("time".into(), "59".into()),
                ("digits".into(), "8".into()),
            ]),
        )
        .expect("test vector");
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    assert!(
        harness.state().utilities.inspect()["output"]
            .as_str()
            .expect("code")
            .contains("94287082")
    );
    visible_control(&mut harness, Role::MultilineTextInput, "Result");
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Result")
        .focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run_steps(2);
    harness.event(egui::Event::Copy);
    harness.run_steps(1);
    assert!(
        !harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| { matches!(command, egui::OutputCommand::CopyText(_)) }),
        "security selection copy must bypass the ordinary OS clipboard route"
    );
    finish_job(&mut harness);
    assert_eq!(
        harness.state().utilities.sessions["totp-generator"]
            .note
            .as_deref(),
        Some("Copied. Clipboard-history exclusion requested.")
    );
    assert!(harness.state().utilities.has_unsaved_work());

    visible_control(&mut harness, Role::Button, "Copy result");
    harness
        .get_by_role_and_label(Role::Button, "Copy result")
        .click();
    harness.run_steps(1);
    assert!(
        !harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| { matches!(command, egui::OutputCommand::CopyText(_)) }),
        "security Copy result must bypass the ordinary OS clipboard route"
    );
    finish_job(&mut harness);
    assert_eq!(
        harness.state().utilities.sessions["totp-generator"]
            .note
            .as_deref(),
        Some("Copied. Clipboard-history exclusion requested.")
    );
    assert!(
        harness.state().utilities.sessions["totp-generator"]
            .input
            .is_empty()
    );
    assert!(harness.state().utilities.has_unsaved_work());

    let revision = harness.state().utilities.sessions["totp-generator"].revision;
    let (sender, receiver) = mpsc::channel();
    harness.state_mut().utilities.job = Some(Job {
        tool: "totp-generator",
        revision,
        receiver,
    });
    sender
        .send(Ok(Some(Event::Saved)))
        .expect("save completion");
    harness.run_steps(3);
    assert!(
        harness.state().utilities.has_unsaved_work(),
        "saving output does not save secret options"
    );
    assert_eq!(
        harness.state().utilities.sessions["totp-generator"]
            .note
            .as_deref(),
        Some("Result saved.")
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Import text file")
            .is_none()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::MultilineTextInput, "Input is unused")
            .is_none()
    );
    visible_control(&mut harness, Role::Button, "Reset tool");
    harness
        .get_by_role_and_label(Role::Button, "Reset tool")
        .click();
    harness.run_steps(3);
    assert!(
        harness.state().utilities.has_unsaved_work(),
        "reset requires explicit confirmation"
    );
    visible_control(&mut harness, Role::Button, "Clear tool");
    harness
        .get_by_role_and_label(Role::Button, "Clear tool")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().utilities.selected, Some("totp-generator"));
    assert!(!harness.state().utilities.has_unsaved_work());
    let cleared = &harness.state().utilities.sessions["totp-generator"];
    assert!(cleared.input.is_empty());
    assert!(cleared.output.is_none());
    assert!(cleared.error.is_none());
    for field in core::find("totp-generator").expect("tool").fields {
        assert_eq!(
            cleared.parameters[field.key], field.default,
            "reset option {}",
            field.key
        );
    }
}

#[test]
fn cancelling_import_replacement_preserves_input_result_and_options() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("find-replace")
        .expect("tool");
    harness
        .state_mut()
        .utilities
        .set_input(
            "keep café".into(),
            Parameters::from([
                ("find".into(), "café".into()),
                ("replacement".into(), "tea".into()),
            ]),
        )
        .expect("scratch input");
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let before = &harness.state().utilities.sessions["find-replace"];
    let revision = before.revision;
    let parameters = before.parameters.clone();
    let result = before.output.as_ref().expect("result").text.clone();
    assert_eq!(result, "keep tea");

    visible_control(&mut harness, Role::Button, "Import text file");
    harness
        .get_by_role_and_label(Role::Button, "Import text file")
        .click();
    harness.run_steps(3);
    let confirming = &harness.state().utilities.sessions["find-replace"];
    assert!(confirming.confirm_import);
    assert_eq!(confirming.input, "keep café");
    assert_eq!(
        confirming.output.as_ref().expect("retained result").text,
        result
    );
    assert_eq!(confirming.parameters, parameters);
    assert_eq!(confirming.revision, revision);
    assert!(
        !harness.state().utilities.is_busy(),
        "confirmation must precede the picker"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Choose replacement file")
            .is_some()
    );

    visible_control(&mut harness, Role::Button, "Keep current input");
    harness
        .get_by_role_and_label(Role::Button, "Keep current input")
        .click();
    harness.run_steps(3);
    let retained = &harness.state().utilities.sessions["find-replace"];
    assert!(!retained.confirm_import);
    assert_eq!(retained.input, "keep café");
    assert_eq!(
        retained.output.as_ref().expect("retained result").text,
        result
    );
    assert_eq!(retained.parameters, parameters);
    assert_eq!(retained.revision, revision);
    assert!(retained.unsaved);
    assert!(!harness.state().utilities.is_busy());
}

#[test]
fn short_phone_catalogue_scrolls_filters_and_results_into_reach() {
    for dark in [false, true] {
        let mut harness = fixture(320.0, 200.0, true, dark);
        let search = visible_control(&mut harness, Role::TextInput, "Search tools");
        assert!(search.height() >= 48.0);
        harness
            .get_by_role_and_label(Role::TextInput, "Search tools")
            .focus();
        harness.run_steps(2);
        harness
            .get_by_role_and_label(Role::TextInput, "Search tools")
            .type_text("uppercase");
        harness.run_steps(3);
        let name = core::find("uppercase").expect("uppercase tool").name;
        let button = visible_control(&mut harness, Role::Button, name);
        assert!(
            button.height() >= 48.0,
            "short layouts retain a touch-sized target"
        );
        assert!(button.width() <= 320.0);
        harness.get_by_role_and_label(Role::Button, name).click();
        harness.run_steps(3);
        assert_eq!(harness.state().utilities.selected, Some("uppercase"));
    }
}

#[test]
fn request_generator_selection_and_copy_button_use_sensitive_clipboard_without_losing_draft() {
    let mut harness = fixture(960.0, 760.0, false, false);
    let id = "curl-generator";
    let input = "https://example.com/api?draft=1";
    harness
        .state_mut()
        .utilities
        .select(id)
        .expect("request tool");
    harness
        .state_mut()
        .utilities
        .set_input(
            input.into(),
            Parameters::from([
                ("method".into(), "POST".into()),
                (
                    "headers".into(),
                    r#"{"Authorization":"Bearer synthetic-test-only"}"#.into(),
                ),
                ("body".into(), "unsaved request body".into()),
            ]),
        )
        .expect("synthetic request");
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let before = harness.state().utilities.inspect();
    let output = before["output"].as_str().expect("generated cURL command");
    assert!(output.starts_with("curl --globoff"));
    assert!(output.contains("Authorization: Bearer synthetic-test-only"));
    assert!(output.contains("unsaved request body"));
    let parameters = harness.state().utilities.sessions[id].parameters.clone();
    let revision = harness.state().utilities.sessions[id].revision;

    for keyboard in [true, false] {
        // A fresh completion note proves this action used the asynchronous
        // sensitive route; test builds stub its OS clipboard write.
        harness
            .state_mut()
            .utilities
            .sessions
            .get_mut(id)
            .unwrap()
            .note = None;
        if keyboard {
            visible_control(&mut harness, Role::MultilineTextInput, "Result");
            harness
                .get_by_role_and_label(Role::MultilineTextInput, "Result")
                .focus();
            harness.run_steps(2);
            harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
            harness.run_steps(2);
            harness.event(egui::Event::Copy);
        } else {
            visible_control(&mut harness, Role::Button, "Copy result");
            harness
                .get_by_role_and_label(Role::Button, "Copy result")
                .click();
        }
        harness.run_steps(1);
        assert!(
            !harness
                .output()
                .platform_output
                .commands
                .iter()
                .any(|command| { matches!(command, egui::OutputCommand::CopyText(_)) }),
            "request copy must never use the ordinary clipboard; keyboard={keyboard}"
        );
        finish_job(&mut harness);
        let session = &harness.state().utilities.sessions[id];
        assert_eq!(
            session.note.as_deref(),
            Some("Copied. Clipboard-history exclusion requested.")
        );
        assert_eq!(session.input, input);
        assert_eq!(session.parameters, parameters);
        assert_eq!(session.revision, revision);
        assert!(session.unsaved);
        assert!(harness.state().utilities.has_unsaved_work());
        assert_eq!(
            harness.state().utilities.inspect()["output"],
            before["output"]
        );
    }
}

#[test]
fn financial_and_request_oversize_rejection_keeps_completed_result_and_draft_atomically() {
    for (id, input, options, input_limit, option, option_limit) in [
        (
            "savings-goal",
            "",
            Parameters::from([("current".into(), "2500".into())]),
            64,
            "target",
            64,
        ),
        (
            "curl-generator",
            "https://example.com/keep",
            Parameters::from([
                ("method".into(), "POST".into()),
                ("body".into(), "keep this body".into()),
            ]),
            16 * 1024,
            "body",
            64 * 1024,
        ),
    ] {
        let mut harness = fixture(960.0, 760.0, false, false);
        harness
            .state_mut()
            .utilities
            .select(id)
            .expect("registered tool");
        harness
            .state_mut()
            .utilities
            .set_input(input.into(), options)
            .expect("valid draft");
        harness.run_steps(3);
        visible_control(&mut harness, Role::Button, "Run tool");
        harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .click();
        harness.run_steps(1);
        finish_job(&mut harness);
        let before = harness.state().utilities.inspect();
        assert!(before["error"].is_null());
        assert!(
            before["output"]
                .as_str()
                .is_some_and(|text| !text.is_empty())
        );
        let parameters = harness.state().utilities.sessions[id].parameters.clone();
        let revision = harness.state().utilities.sessions[id].revision;
        for (attempt, options) in [
            ("é".repeat(input_limit / 2 + 1), Parameters::new()),
            (
                "replacement".into(),
                Parameters::from([(option.into(), "é".repeat(option_limit / 2 + 1))]),
            ),
        ] {
            assert!(
                harness
                    .state_mut()
                    .utilities
                    .set_input(attempt, options)
                    .is_err(),
                "{id}"
            );
            let session = &harness.state().utilities.sessions[id];
            assert_eq!(session.input, input, "{id}: original input");
            assert_eq!(session.parameters, parameters, "{id}: merged options");
            assert_eq!(session.revision, revision, "{id}: revision");
            assert!(session.unsaved, "{id}: unsaved work");
            assert_eq!(
                harness.state().utilities.inspect(),
                before,
                "{id}: completed result and status"
            );
        }
    }
}

#[test]
fn request_form_paste_accepts_exact_url_and_body_limits_and_rejects_overflow() {
    for (label, parameter, limit, width, mobile) in [
        (
            "Raw text body (POST, PUT, PATCH, DELETE or OPTIONS)",
            Some("body"),
            64 * 1024,
            960.0,
            false,
        ),
        ("HTTP(S) URL", None, 16 * 1024, 360.0, true),
    ] {
        let mut harness = fixture(width, 760.0, mobile, mobile);
        harness
            .state_mut()
            .utilities
            .select("curl-generator")
            .expect("request tool");
        harness
            .state_mut()
            .utilities
            .set_input(
                "https://example.com/".into(),
                Parameters::from([("method".into(), "POST".into())]),
            )
            .expect("initial draft");
        harness.run_steps(3);
        let role = if parameter.is_some() {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        };
        visible_control(&mut harness, role, label);
        harness.get_by_role_and_label(role, label).focus();
        harness.run_steps(2);
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.run_steps(2);
        let exact = if parameter.is_some() {
            "é".repeat(limit / 2)
        } else {
            let prefix = "https://example.com/";
            format!("{prefix}{}", "a".repeat(limit - prefix.len()))
        };
        assert_eq!(exact.len(), limit);
        harness.event(egui::Event::Paste(exact.clone()));
        harness.run_steps(3);
        let session = &harness.state().utilities.sessions["curl-generator"];
        let value = parameter.map_or(&session.input, |key| &session.parameters[key]);
        assert_eq!(
            value, &exact,
            "exact byte limit must remain editable: {label}"
        );
        assert!(session.error.is_none());
        let revision = session.revision;
        let parameters = session.parameters.clone();
        let input = session.input.clone();
        // Keep keyboard focus in the same real editor; replacing its selection
        // must restore the whole previous value if the new paste is too large.
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.run_steps(2);
        harness.event(egui::Event::Paste("é".repeat((limit + 1024) / 2)));
        harness.run_steps(3);
        let session = &harness.state().utilities.sessions["curl-generator"];
        assert_eq!(
            session.parameters, parameters,
            "overflow must preserve options: {label}"
        );
        assert_eq!(
            session.input, input,
            "overflow must preserve input: {label}"
        );
        assert_eq!(session.revision, revision);
        assert!(
            session.error.is_some(),
            "overflow needs visible feedback: {label}"
        );
        assert!(session.unsaved);
    }
}

#[path = "utilities_forms_tests.rs"]
mod all_forms;

#[path = "utilities_dashboard_tests.rs"]
mod dashboard;

#[path = "utilities_form_layout_tests.rs"]
mod form_layout;

#[path = "utilities_everyday_helpers_tests.rs"]
mod everyday_helpers;

#[path = "utilities_markup_tests.rs"]
mod markup;

#[path = "utilities_social_tests.rs"]
mod social;

#[path = "utilities_reference_host_tests.rs"]
mod reference_host;

#[path = "utilities_codes_host_tests.rs"]
mod codes_host;

#[path = "utilities_scanner_tests.rs"]
mod scanner_host;

#[path = "utilities_developer_tests.rs"]
mod developer_host;

#[path = "utilities_ids_time_tests.rs"]
mod ids_time_host;

#[path = "utilities_markup_formatters_tests.rs"]
mod markup_formatters_host;

#[path = "utilities_structured_formatters_tests.rs"]
mod structured_formatters_host;

#[path = "utilities_time_tests.rs"]
mod time_workspaces_host;

#[cfg(target_os = "macos")]
#[path = "utilities_files_host_tests.rs"]
mod file_workspaces_host;

#[cfg(target_os = "macos")]
#[path = "utilities_requests_host_tests.rs"]
mod request_workspaces_host;

#[cfg(target_os = "macos")]
#[path = "utilities_assets_host_tests.rs"]
mod asset_workspaces_host;

#[cfg(target_os = "macos")]
#[path = "utilities_svg_host_tests.rs"]
mod svg_workspaces_host;

#[cfg(target_os = "macos")]
#[path = "utilities_icons_host_tests.rs"]
mod icons_workspaces_host;
