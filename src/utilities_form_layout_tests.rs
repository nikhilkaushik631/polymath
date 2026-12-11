//! Layout regressions use egui accessibility, without native input or clipboard access.
use super::*;

fn clip(harness: &Harness<'_, Fixture>, kind: &str, tool: &str) -> egui::Rect {
    harness
        .ctx
        .data(|data| data.get_temp(egui::Id::unique((kind, tool))))
        .expect("tool region is recorded")
}

#[test]
fn empty_design_results_leave_narrow_inputs_room_without_disabled_export_rows() {
    for id in [
        "palette-generator",
        "css-blob-generator",
        "mesh-gradient-generator",
        "css-button-generator",
    ] {
        let mut harness = fixture(360.0, 640.0, true, true);
        harness.state_mut().utilities.select(id).unwrap();
        harness.run_steps(4);
        let body = clip(&harness, "utility-body-clip", id);
        let form = clip(&harness, "utility-form-clip", id);
        let notice = clip(&harness, "utility-design-panel", id);
        assert!(
            notice.height() <= 80.0,
            "empty result must remain a compact notice: {id} {notice:?}"
        );
        assert!(form.height() >= body.height() - 82.0);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Copy result")
                .is_none()
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Save result")
                .is_none()
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Splitter, "Resize panel")
                .is_none()
        );
        assert!(!harness.state().utilities.design_preview_visible);
        assert!(harness.state().utilities.design_canvas.is_none());
        if id == "mesh-gradient-generator" {
            let input = harness
                .get_by_role_and_label(Role::MultilineTextInput, "Color and position, one per line")
                .rect();
            assert!(
                form.expand(0.5).contains_rect(input),
                "the initial mesh editor must fit the expanded form: {input:?} {form:?}"
            );
        }
        let run = harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .rect();
        assert!(clip(&harness, "utility-footer-clip", id).contains_rect(run));
    }
}

#[test]
fn design_results_resize_without_moving_footer_or_losing_drafts_and_collapse_when_stale() {
    let id = "mesh-gradient-generator";
    let mut harness = fixture(360.0, 640.0, true, true);
    harness.state_mut().utilities.select(id).unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let before = &harness.state().utilities.sessions[id];
    let (input, params, output) = (
        before.input.clone(),
        before.parameters.clone(),
        before.output.clone(),
    );
    let initial_panel = clip(&harness, "utility-design-panel", id);
    let initial_form = clip(&harness, "utility-form-clip", id);
    let initial_footer = clip(&harness, "utility-footer-clip", id);
    assert!(harness.state().utilities.design_preview_visible);
    harness
        .get_by_role_and_label(Role::Splitter, "Resize panel")
        .decrement_accesskit();
    harness.run_steps(4);
    let panel = clip(&harness, "utility-design-panel", id);
    let form = clip(&harness, "utility-form-clip", id);
    assert!(panel.height() < initial_panel.height() - 20.0);
    assert!(form.height() > initial_form.height() + 20.0);
    assert_eq!(clip(&harness, "utility-footer-clip", id), initial_footer);
    let canvas = harness
        .state()
        .utilities
        .design_canvas
        .expect("fixed preview rectangle");
    assert!(panel.contains_rect(canvas));
    assert!(canvas.height() > 40.0);
    assert!(!canvas.intersects(form));
    assert!(!canvas.intersects(initial_footer));
    visible_control(&mut harness, Role::TextInput, "Opaque base HEX");
    harness
        .get_by_role_and_label(Role::TextInput, "Opaque base HEX")
        .focus();
    harness.run_steps(2);
    let focused = harness.ctx.memory(|memory| memory.focused());
    harness
        .get_by_role_and_label(Role::Splitter, "Resize panel")
        .increment_accesskit();
    harness.run_steps(4);
    assert_eq!(harness.ctx.memory(|memory| memory.focused()), focused);
    let session = &harness.state().utilities.sessions[id];
    assert_eq!(session.input, input);
    assert_eq!(session.parameters, params);
    assert_eq!(session.output, output);
    let expanded = clip(&harness, "utility-design-panel", id);
    harness.get_by_label("Code").click();
    harness.run_steps(3);
    harness
        .state_mut()
        .utilities
        .set_input(
            input.clone(),
            Parameters::from([("base".into(), "#123456".into())]),
        )
        .unwrap();
    harness.run_steps(4);
    assert!(harness.state().utilities.design_view == DesignView::Code);
    assert!(clip(&harness, "utility-design-panel", id).height() <= 80.0);
    assert!(
        harness
            .query_by_label("Inputs changed. Run tool again to update the preview and code.")
            .is_some()
    );
    assert!(!harness.state().utilities.design_preview_visible);
    assert!(harness.state().utilities.design_canvas.is_none());
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    assert!(
        (clip(&harness, "utility-design-panel", id).height() - expanded.height()).abs() < 1.0,
        "editing must not overwrite the remembered result height"
    );
    visible_control(&mut harness, Role::Button, "Copy result");
    visible_control(&mut harness, Role::Button, "Save result");
    assert_eq!(
        harness.state().utilities.sessions[id].parameters["base"],
        "#123456"
    );
}

#[test]
fn long_request_body_scroll_keeps_run_inside_its_persistent_footer() {
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(width, height, mobile, mobile);
        let body = "synthetic request line\n".repeat(1000);
        harness
            .state_mut()
            .utilities
            .select("curl-generator")
            .unwrap();
        harness
            .state_mut()
            .utilities
            .set_input(
                "https://example.com/".into(),
                Parameters::from([
                    ("method".into(), "POST".into()),
                    ("body".into(), body.clone()),
                ]),
            )
            .unwrap();
        harness.run_steps(4);
        let run_before = harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .rect();
        let body_label = "Raw text body (POST, PUT, PATCH, DELETE or OPTIONS)";
        // A long editor's full content rectangle is intentionally larger than its
        // viewport. Reveal the editor, then the following result heading, rather
        // than requiring all 1,000 lines to fit on screen simultaneously.
        harness
            .get_by_role_and_label(Role::MultilineTextInput, body_label)
            .scroll_to_me();
        harness.run_steps(4);
        harness.get_by_label("Result").scroll_to_me();
        harness.run_steps(4);
        let result_heading = harness.get_by_label("Result").rect();
        let body_clip = clip(&harness, "utility-body-clip", "curl-generator");
        assert!(body_clip.expand(0.5).contains_rect(result_heading));
        let footer = clip(&harness, "utility-footer-clip", "curl-generator");
        let run = harness.get_by_role_and_label(Role::Button, "Run tool");
        assert!(footer.expand(0.5).contains_rect(run.rect()));
        assert!(harness.ctx.content_rect().contains_rect(run.rect()));
        assert!((run.rect().top() - run_before.top()).abs() < 0.5);
        assert!(!body_clip.intersects(run.rect()));
        run.click();
        harness.run_steps(1);
        finish_job(&mut harness);
        let session = &harness.state().utilities.sessions["curl-generator"];
        assert_eq!(session.parameters["body"], body);
        assert!(session.error.is_none());
        assert_eq!(
            session.output.as_ref().unwrap(),
            &core::run("curl-generator", &session.input, &session.parameters).unwrap()
        );
    }
}

#[test]
fn paired_options_align_editors_when_one_label_wraps() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    harness.ctx.set_zoom_factor(1.25);
    // Real desktop result columns give numeric fields a narrow paired width.
    // Exercise the actual13pt semibold labels, not a different global test font.
    harness
        .state_mut()
        .utilities
        .select("roi-calculator")
        .unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    harness.run_steps(4);
    let long_label = "Final total value, including principal";
    let short_label = "Initial investment cost";
    visible_control(&mut harness, Role::TextInput, long_label);
    let first = harness
        .get_by_role_and_label(Role::TextInput, long_label)
        .rect();
    let second = harness
        .get_by_role_and_label(Role::TextInput, short_label)
        .rect();
    assert!(
        second.left() > first.right(),
        "the fields must actually be paired"
    );
    assert!(
        (first.top() - second.top()).abs() <= 0.5,
        "paired editor tops differ: {first:?}, {second:?}"
    );
    assert!((first.height() - second.height()).abs() <= 0.5);
    // Get the visible label rather than the equally labelled editor.
    let label = harness
        .get_by_role_and_label(Role::Label, long_label)
        .rect();
    assert!(
        label.height()
            > harness
                .get_by_role_and_label(Role::Label, short_label)
                .rect()
                .height()
                + 1.0,
        "fixture must exercise a wrapped label next to a single-line label: {label:?}"
    );
    assert!(label.bottom() <= first.top());
}

#[test]
fn semver_other_version_disappears_and_returns_without_losing_its_draft() {
    let mut harness = fixture(960.0, 760.0, false, true);
    harness
        .state_mut()
        .utilities
        .select("semver-calculator")
        .unwrap();
    harness
        .state_mut()
        .utilities
        .set_input(
            "1.2.3".into(),
            Parameters::from([
                ("operation".into(), "Compare precedence".into()),
                ("other".into(), "2.4.6-beta.1".into()),
            ]),
        )
        .unwrap();
    harness.run_steps(4);
    let label = "Other version (comparison only)";
    visible_control(&mut harness, Role::TextInput, label);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, label)
            .value()
            .as_deref(),
        Some("2.4.6-beta.1")
    );
    for operation in ["Bump patch", "Compare precedence"] {
        // set_input merges declared options just like restoring a draft; only
        // the operation changes, never resupplying the other-version value.
        harness
            .state_mut()
            .utilities
            .set_input(
                "1.2.3".into(),
                Parameters::from([("operation".into(), operation.into())]),
            )
            .unwrap();
        harness.run_steps(4);
        let editor = harness.query_by_role_and_label(Role::TextInput, label);
        if operation == "Compare precedence" {
            assert_eq!(
                editor
                    .expect("comparison editor restored")
                    .value()
                    .as_deref(),
                Some("2.4.6-beta.1")
            );
        } else {
            assert!(
                editor.is_none(),
                "bump mode hides the comparison-only field"
            );
        }
        assert_eq!(
            harness.state().utilities.sessions["semver-calculator"].parameters["other"],
            "2.4.6-beta.1"
        );
    }
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let session = &harness.state().utilities.sessions["semver-calculator"];
    assert_eq!(
        session.output.as_ref().unwrap(),
        &core::run("semver-calculator", "1.2.3", &session.parameters).unwrap()
    );
}

#[test]
fn compact_query_parser_keeps_import_and_processes_the_complete_large_input() {
    let mut harness = fixture(960.0, 760.0, false, false);
    harness
        .state_mut()
        .utilities
        .select("query-string-parser")
        .unwrap();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Query string")
            .is_some(),
        "the ordinary query editor is compact"
    );
    visible_control(&mut harness, Role::Button, "Import text file");
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Import text file")
            .accesskit_node()
            .data()
            .is_disabled()
    );
    let payload = "a".repeat(PREVIEW_BYTES + 1024);
    let source = format!("payload={payload}&last=tail%20retained");
    assert!(source.len() > PREVIEW_BYTES && source.len() <= core::MAX_INPUT_BYTES);
    let imported = source.clone();
    let ctx = harness.ctx.clone();
    // Complete the existing worker path, without opening a native file panel.
    harness
        .state_mut()
        .utilities
        .spawn(&ctx, "query-string-parser", move || {
            Ok(Some(Event::Imported(imported)))
        });
    finish_job(&mut harness);
    assert_eq!(harness.state().utilities.current_input(), source);
    let input = harness.get_by_role_and_label(Role::MultilineTextInput, "Query string");
    assert!(input.accesskit_node().data().is_read_only());
    assert_eq!(input.value().as_deref(), Some(preview(&source)));
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let session = &harness.state().utilities.sessions["query-string-parser"];
    assert!(session.error.is_none());
    let output = session.output.as_ref().unwrap().text.clone();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&output).unwrap(),
        serde_json::json!([["payload", payload], ["last", "tail retained"]]),
        "the final pair beyond the editor preview must be decoded too"
    );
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
                matches!(command, egui::OutputCommand::CopyText(text) if text == &output)
            }),
        "Copy result must include the complete parsed query"
    );
    assert_eq!(harness.state().utilities.current_input(), source);
    assert!(harness.state().utilities.has_unsaved_work());
}

#[test]
fn result_reuse_is_offered_only_for_a_compatible_next_input() {
    let mut harness = fixture(960.0, 760.0, false, false);
    for (id, input, parameters) in [
        (
            "area-converter",
            "2",
            Parameters::from([
                ("from".into(), "hectare".into()),
                ("to".into(), "m²".into()),
            ]),
        ),
        ("curl-generator", "https://example.com/", Parameters::new()),
        ("uppercase", "Keep café", Parameters::new()),
    ] {
        harness.state_mut().utilities.select(id).unwrap();
        harness
            .state_mut()
            .utilities
            .set_input(input.into(), parameters.clone())
            .unwrap();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .click();
        harness.run_steps(1);
        finish_job(&mut harness);
        assert!(harness.state().utilities.sessions[id].error.is_none());
        if id == "uppercase" {
            visible_control(&mut harness, Role::Button, "Use as input");
            harness
                .get_by_role_and_label(Role::Button, "Use as input")
                .click();
            harness.run_steps(3);
            assert_eq!(harness.state().utilities.current_input(), "KEEP CAFÉ");
            assert!(harness.state().utilities.sessions[id].output.is_none());
        } else {
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Use as input")
                    .is_none(),
                "{id}: output requires a different input representation"
            );
            assert_eq!(harness.state().utilities.current_input(), input);
        }
    }
}

#[test]
fn desktop_result_columns_keep_full_height_inputs_footer_and_drafts_separate() {
    for id in ["mesh-gradient-generator", "uppercase"] {
        // 1280x900 native points at the application's standard125% zoom.
        let mut harness = fixture(1280.0, 900.0, false, false);
        harness.ctx.set_zoom_factor(1.25);
        harness.state_mut().utilities.select(id).unwrap();
        if id == "uppercase" {
            harness
                .state_mut()
                .utilities
                .set_input("A readable result".into(), Parameters::new())
                .unwrap();
        }
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .click();
        harness.run_steps(1);
        finish_job(&mut harness);
        let panel = clip(&harness, "utility-result-panel", id);
        let body = clip(&harness, "utility-body-clip", id);
        let form = clip(&harness, "utility-form-clip", id);
        let footer = clip(&harness, "utility-footer-clip", id);
        assert!(
            form.right() <= panel.left() + 1.0,
            "Inputs belong beside results: {form:?} {panel:?}"
        );
        assert!(
            form.height() >= body.height() - 2.0,
            "Inputs keep the full height"
        );
        assert!(panel.height() >= body.height() - 2.0);
        assert!(
            panel.bottom() <= footer.top() + 0.5,
            "Result panel must not extend into footer: {panel:?} {footer:?}"
        );
        assert!(
            footer.contains_rect(
                harness
                    .get_by_role_and_label(Role::Button, "Run tool")
                    .rect()
            )
        );
        let title = harness.get_by_label(core::find(id).unwrap().name).rect();
        assert!(
            title.bottom() < body.top(),
            "Wide tool title belongs above both panes"
        );
        if id == "uppercase" {
            let input = harness
                .get_by_role_and_label(Role::MultilineTextInput, "Input")
                .rect();
            assert!(
                input.right() <= panel.left() - 12.0,
                "Input needs breathing room beside the resize divider: {input:?} {panel:?}"
            );
            let input_label = harness.get_by_role_and_label(Role::Label, "Input").rect();
            let result_label = harness.get_by_role_and_label(Role::Label, "Result").rect();
            assert!(
                (input_label.top() - result_label.top()).abs() <= 2.0,
                "Input and Result headings must align below the shared title"
            );
        }
        let session = &harness.state().utilities.sessions[id];
        let saved = (
            session.input.clone(),
            session.parameters.clone(),
            session.output.clone(),
        );
        let result_edge = egui::pos2(panel.left(), panel.center().y);
        let candidates: Vec<_> = harness
            .query_all_by_role_and_label(Role::Splitter, "Resize panel")
            .filter(|node| node.rect().expand(4.0).contains(result_edge))
            .collect();
        assert_eq!(
            candidates.len(),
            1,
            "Exactly one splitter must cover result edge {result_edge:?}"
        );
        candidates[0].increment_accesskit();
        drop(candidates);
        harness.run_steps(4);
        let resized = clip(&harness, "utility-result-panel", id);
        assert!((resized.width() - panel.width()).abs() > 1.0);
        assert_eq!(clip(&harness, "utility-footer-clip", id), footer);
        let session = &harness.state().utilities.sessions[id];
        assert_eq!(
            (
                session.input.clone(),
                session.parameters.clone(),
                session.output.clone()
            ),
            saved
        );
        if id == "mesh-gradient-generator" {
            let canvas = harness
                .state()
                .utilities
                .design_canvas
                .expect("Fixed native preview canvas");
            assert!(resized.contains_rect(canvas));
            assert!(!canvas.intersects(clip(&harness, "utility-form-clip", id)));
            assert!(!canvas.intersects(footer));
        } else {
            visible_control(&mut harness, Role::Button, "Copy result");
            visible_control(&mut harness, Role::Button, "Save result");
            assert_eq!(
                harness
                    .get_by_role_and_label(Role::MultilineTextInput, "Result")
                    .value()
                    .as_deref(),
                Some("A READABLE RESULT")
            );
        }
    }
}

#[test]
fn desktop_tab_order_reaches_inputs_then_result_actions_then_run() {
    let mut harness = fixture(1280.0, 900.0, false, false);
    harness.ctx.set_zoom_factor(1.25);
    harness.state_mut().utilities.select("uppercase").unwrap();
    harness
        .state_mut()
        .utilities
        .set_input("Keyboard workflow".into(), Parameters::new())
        .unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "All utilities")
        .focus();
    harness.run_steps(2);
    let input_label = core::find("uppercase").unwrap().input_label;
    let mut input_seen = false;
    let mut copy_seen = false;
    let mut run_seen = false;
    for _ in 0..24 {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(2);
        if harness
            .get_by_role_and_label(Role::MultilineTextInput, input_label)
            .is_focused()
        {
            input_seen = true;
        }
        if harness
            .get_by_role_and_label(Role::Button, "Copy result")
            .is_focused()
        {
            assert!(input_seen, "Input must precede result actions");
            copy_seen = true;
        }
        if harness
            .get_by_role_and_label(Role::Button, "Run tool")
            .is_focused()
        {
            assert!(copy_seen, "Result actions must precede the pinned footer");
            run_seen = true;
            break;
        }
    }
    assert!(
        input_seen && copy_seen && run_seen,
        "All three regions must be keyboard reachable"
    );
}

#[test]
fn mobile_design_copy_and_save_preserve_touch_height() {
    let mut harness = fixture(360.0, 640.0, true, true);
    harness
        .state_mut()
        .utilities
        .select("palette-generator")
        .unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    for label in ["Copy result", "Save result"] {
        assert!(
            harness
                .get_by_role_and_label(Role::Button, label)
                .rect()
                .height()
                >= 48.0,
            "{label} needs a48pt touch target"
        );
    }
}

#[test]
fn narrow_header_wraps_whole_actions_without_expanding_parameter_width() {
    for width in [320.0, 360.0] {
        let mut harness = fixture(width, 568.0, true, false);
        harness
            .state_mut()
            .utilities
            .select("clamp-generator")
            .unwrap();
        harness.run_steps(4);
        for name in ["All utilities", "Add favorite", "Reset tool"] {
            let rect = harness.get_by_role_and_label(Role::Button, name).rect();
            assert!(
                rect.left() >= 0.0 && rect.right() <= width,
                "{name} must stay inside{width}: {rect:?}"
            );
            assert!(rect.height() >= 48.0);
        }
        let input = visible_control(&mut harness, Role::TextInput, "Maximum size (px)");
        assert!(
            input.left() >= 0.0 && input.right() <= width,
            "A header must not expand later fields: {input:?}"
        );
    }
}

#[test]
fn standard_result_controls_keep_identity_after_copy_notice_and_layout_resize() {
    let mut harness = fixture(360.0, 640.0, false, false);
    harness.state_mut().utilities.select("uppercase").unwrap();
    harness
        .state_mut()
        .utilities
        .set_input("Keep this result".into(), Parameters::new())
        .unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    visible_control(&mut harness, Role::Button, "Copy result");
    let copy_id = harness
        .get_by_role_and_label(Role::Button, "Copy result")
        .accesskit_node()
        .id();
    let save_id = harness
        .get_by_role_and_label(Role::Button, "Save result")
        .accesskit_node()
        .id();
    harness
        .get_by_role_and_label(Role::Button, "Copy result")
        .click();
    harness.run_steps(5);
    assert_eq!(
        harness.state().utilities.sessions["uppercase"]
            .note
            .as_deref(),
        Some("Result copied.")
    );
    for width in [360.0, 1280.0, 360.0] {
        harness.set_size(vec2(width, 640.0));
        harness.run_steps(4);
        assert_eq!(
            harness
                .get_by_role_and_label(Role::Button, "Copy result")
                .accesskit_node()
                .id(),
            copy_id
        );
        assert_eq!(
            harness
                .get_by_role_and_label(Role::Button, "Save result")
                .accesskit_node()
                .id(),
            save_id
        );
        assert_eq!(
            harness.state().utilities.sessions["uppercase"]
                .output
                .as_ref()
                .unwrap()
                .text,
            "KEEP THIS RESULT"
        );
    }
}
