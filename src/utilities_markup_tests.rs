//! Real shared-form actions for local markup extraction; no browser or file panel.
use super::*;

fn choose(harness: &mut Harness<'_, Fixture>, id: &str, key: &str, value: &str) {
    let label = core::find(id)
        .unwrap()
        .fields
        .iter()
        .find(|field| field.key == key)
        .unwrap()
        .label;
    visible_control(harness, Role::ComboBox, label);
    harness.get_by_role_and_label(Role::ComboBox, label).click();
    harness.run_steps(2);
    let popup_layer = harness
        .ctx
        .memory(|memory| memory.areas().top_layer_id(egui::Order::Foreground))
        .expect("the option menu must have a foreground area");
    assert!(
        egui::Popup::is_id_open(&harness.ctx, popup_layer.id),
        "foreground area must be the open option popup"
    );
    let popup_rect = harness
        .ctx
        .memory(|memory| memory.area_rect(popup_layer.id))
        .expect("open option popup must have bounds");
    let options: Vec<_> = harness
        .query_all_by_role_and_label(Role::Button, value)
        .filter(|node| {
            popup_rect.contains(node.rect().center())
                && harness.ctx.layer_id_at(node.rect().center()) == Some(popup_layer)
                && !node.accesskit_node().is_disabled()
        })
        .collect();
    assert_eq!(
        options.len(),
        1,
        "expected one enabled {value} option inside {popup_rect:?}, excluding workspace navigation"
    );
    options[0].click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().utilities.sessions[id].parameters[key],
        value
    );
}

fn run(harness: &mut Harness<'_, Fixture>, id: &str, expected: &str) {
    visible_control(harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(harness);
    let session = &harness.state().utilities.sessions[id];
    assert!(session.error.is_none(), "{id}: {:?}", session.error);
    assert_eq!(session.output.as_ref().unwrap().text, expected);
    assert_eq!(session.output.as_ref().unwrap().extension, "txt");
}

fn copy_and_reset(harness: &mut Harness<'_, Fixture>, id: &str, expected: &str) {
    let before = harness.state().utilities.sessions[id].output.clone();
    let input = harness.state().utilities.sessions[id].input.clone();
    let parameters = harness.state().utilities.sessions[id].parameters.clone();
    for label in ["Copy result", "Save result"] {
        visible_control(harness, Role::Button, label);
        assert!(
            !harness
                .get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .is_disabled(),
            "{id}: {label} should be enabled"
        );
    }
    visible_control(harness, Role::Button, "Copy result");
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
                matches!(command, egui::OutputCommand::CopyText(text) if text == expected)
            })
    );
    let session = &harness.state().utilities.sessions[id];
    assert_eq!(session.input, input);
    assert_eq!(session.parameters, parameters);
    assert_eq!(session.output, before);
    visible_control(harness, Role::Button, "Reset tool");
    harness
        .get_by_role_and_label(Role::Button, "Reset tool")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().utilities.sessions[id].output, before);
    visible_control(harness, Role::Button, "Keep work");
    harness
        .get_by_role_and_label(Role::Button, "Keep work")
        .click();
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions[id];
    assert_eq!(session.input, input);
    assert_eq!(session.parameters, parameters);
    assert_eq!(session.output, before);
    visible_control(harness, Role::Button, "Reset tool");
    harness
        .get_by_role_and_label(Role::Button, "Reset tool")
        .click();
    harness.run_steps(3);
    visible_control(harness, Role::Button, "Clear tool");
    harness
        .get_by_role_and_label(Role::Button, "Clear tool")
        .click();
    harness.run_steps(3);
    let session = &harness.state().utilities.sessions[id];
    assert!(session.input.is_empty());
    assert!(session.output.is_none());
    assert!(session.error.is_none());
    assert_eq!(harness.state().utilities.selected, Some(id));
    for field in core::find(id).unwrap().fields {
        assert_eq!(session.parameters[field.key], field.default);
    }
}

#[test]
fn markdown_filter_and_duplicate_choices_change_real_run_and_preserve_reset_cancel() {
    const ID: &str = "markdown-link-extractor";
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(width, height, mobile, mobile);
        harness.state_mut().utilities.select(ID).unwrap();
        harness.run_steps(3);
        let input_label = core::find(ID).unwrap().input_label;
        visible_control(&mut harness, Role::MultilineTextInput, input_label);
        harness
            .get_by_role_and_label(Role::MultilineTextInput, input_label)
            .focus();
        harness.run_steps(1);
        harness.get_by_role_and_label(Role::MultilineTextInput, input_label)
            .type_text("[One](https://example.com/a)\n![Picture](photo.png)\n[Again](https://example.com/a)");
        harness.run_steps(3);
        choose(&mut harness, ID, "format", "URL lines");
        choose(&mut harness, ID, "duplicates", "Unique destination");
        run(&mut harness, ID, "https://example.com/a\nphoto.png");
        choose(&mut harness, ID, "filter", "Images");
        assert!(
            harness.state().utilities.sessions[ID].output.is_none(),
            "changed filter must invalidate the old result"
        );
        run(&mut harness, ID, "photo.png");
        copy_and_reset(&mut harness, ID, "photo.png");
    }
}

#[test]
fn html_spacing_and_alt_text_choices_copy_plain_text_and_reset_safely() {
    const ID: &str = "strip-html-tags";
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(width, height, mobile, mobile);
        harness.state_mut().utilities.select(ID).unwrap();
        harness.run_steps(3);
        let input_label = core::find(ID).unwrap().input_label;
        visible_control(&mut harness, Role::MultilineTextInput, input_label);
        harness
            .get_by_role_and_label(Role::MultilineTextInput, input_label)
            .focus();
        harness.run_steps(1);
        harness.get_by_role_and_label(Role::MultilineTextInput, input_label)
            .type_text("<p>Hello <b>world</b>.</p><p>Next &amp; last.</p><img alt=\" A bird\"><script>unwanted()</script>");
        harness.run_steps(3);
        choose(&mut harness, ID, "whitespace", "Single line");
        choose(&mut harness, ID, "images", "Omit");
        run(&mut harness, ID, "Hello world. Next & last.");
        choose(&mut harness, ID, "whitespace", "Readable lines");
        assert!(harness.state().utilities.sessions[ID].output.is_none());
        run(&mut harness, ID, "Hello world.\nNext & last.");
        copy_and_reset(&mut harness, ID, "Hello world.\nNext & last.");
    }
}

#[test]
fn narrow_markdown_json_overview_wraps_destinations_without_browser_actions() {
    const ID: &str = "markdown-link-extractor";
    let mut harness = fixture(360.0, 640.0, true, true);
    harness.state_mut().utilities.select(ID).unwrap();
    harness.state_mut().utilities.set_input(
        "[Long destination](https://example.com/a/long/path/that/needs/several/lines/in/a/narrow/preview)\n[Inert](javascript:alert)\n[Third](third)\n[Fourth](fourth)\n\n[unused]: /source".into(),
        Parameters::new(),
    ).unwrap();
    harness.run_steps(3);
    visible_control(&mut harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(&mut harness);
    let output = harness.state().utilities.sessions[ID]
        .output
        .clone()
        .unwrap();
    visible_control(
        &mut harness,
        Role::Label,
        "4 extracted items · 1 reference definition",
    );
    let destination =
        "https://example.com/a/long/path/that/needs/several/lines/in/a/narrow/preview";
    let rect = visible_control(&mut harness, Role::Label, destination);
    assert!(
        rect.height() > 20.0,
        "long destination should wrap: {rect:?}"
    );
    visible_control(&mut harness, Role::Label, "javascript:alert");
    assert!(
        harness.query_by_role(Role::Link).is_none(),
        "overview must not expose clickable URLs"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Label, "Fourth")
            .is_none(),
        "preview stops after three entries"
    );
    assert!(
        !harness
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| matches!(command, egui::OutputCommand::OpenUrl(_)))
    );
    assert_eq!(
        harness.state().utilities.sessions[ID].output.as_ref(),
        Some(&output)
    );
}
