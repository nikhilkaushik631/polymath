//! Social workflow behavior through the real native form components.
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
    let layer = harness
        .ctx
        .memory(|m| m.areas().top_layer_id(egui::Order::Foreground))
        .unwrap();
    assert!(egui::Popup::is_id_open(&harness.ctx, layer.id));
    let bounds = harness.ctx.memory(|m| m.area_rect(layer.id)).unwrap();
    let options: Vec<_> = harness
        .query_all_by_role_and_label(Role::Button, value)
        .filter(|node| {
            bounds.contains(node.rect().center())
                && harness.ctx.layer_id_at(node.rect().center()) == Some(layer)
                && !node.accesskit_node().is_disabled()
        })
        .collect();
    assert_eq!(options.len(), 1, "unique enabled option in popup: {value}");
    options[0].click();
    harness.run_steps(3);
}

fn run(harness: &mut Harness<'_, Fixture>) {
    visible_control(harness, Role::Button, "Run tool");
    harness
        .get_by_role_and_label(Role::Button, "Run tool")
        .click();
    harness.run_steps(1);
    finish_job(harness);
}

#[test]
fn thread_pages_copy_complete_numbered_posts_and_keep_custom_limit_draft() {
    const ID: &str = "thread-splitter";
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(width, height, mobile, mobile);
        harness.state_mut().utilities.select(ID).unwrap();
        harness.state_mut().utilities.set_input(
            "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon".into(),
            Parameters::from([("limit".into(),"20".into())])).unwrap();
        harness.run_steps(3);
        let limit_label = core::find(ID)
            .unwrap()
            .fields
            .iter()
            .find(|f| f.key == "limit")
            .unwrap()
            .label;
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, limit_label)
                .is_none()
        );
        choose(&mut harness, ID, "platform", "Custom");
        visible_control(&mut harness, Role::TextInput, limit_label);
        assert_eq!(
            harness
                .get_by_role_and_label(Role::TextInput, limit_label)
                .value()
                .as_deref(),
            Some("20")
        );
        choose(&mut harness, ID, "platform", "X");
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, limit_label)
                .is_none()
        );
        choose(&mut harness, ID, "platform", "Custom");
        assert_eq!(
            harness.state().utilities.sessions[ID].parameters["limit"],
            "20"
        );
        run(&mut harness);
        let session = &harness.state().utilities.sessions[ID];
        assert!(session.error.is_none(), "{:?}", session.error);
        let output = session.output.clone().unwrap();
        let input = session.input.clone();
        let params = session.parameters.clone();
        let unsaved = session.unsaved;
        let json: serde_json::Value = serde_json::from_str(&output.text).unwrap();
        assert!(json["count"].as_u64().unwrap() >= 4);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Copy post 4")
                .is_none()
        );
        visible_control(&mut harness, Role::Button, "Next posts");
        harness
            .get_by_role_and_label(Role::Button, "Next posts")
            .click();
        harness.run_steps(3);
        let rect = visible_control(&mut harness, Role::Button, "Copy post 4");
        assert!(rect.height() >= if mobile { 48.0 } else { 36.0 });
        harness
            .get_by_role_and_label(Role::Button, "Copy post 4")
            .click();
        harness.run_steps(1);
        let post = json["posts"][3]["text"].as_str().unwrap();
        assert!(post.ends_with(&format!("4/{}", json["count"].as_u64().unwrap())));
        assert!(
            harness
                .output()
                .platform_output
                .commands
                .iter()
                .any(|command| matches!(command,egui::OutputCommand::CopyText(text) if text==post))
        );
        let session = &harness.state().utilities.sessions[ID];
        assert_eq!(session.output.as_ref(), Some(&output));
        assert_eq!(session.input, input);
        assert_eq!(session.parameters, params);
        assert_eq!(session.unsaved, unsaved);
        assert_eq!(session.note.as_deref(), Some("Post 4 copied."));
        // The copy notice is rendered above the result on the next frame.
        // Observe that layout before targeting subsequent accessibility nodes.
        harness.run_steps(3);
        assert!(harness.query_by_label("Post 4 copied.").is_some());
        for label in ["Copy result", "Save result"] {
            let rect = visible_control(&mut harness, Role::Button, label);
            let body = harness.ctx.data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::unique(("utility-body-clip", ID)))
                    .expect("clipped tool body")
            });
            assert!(
                body.expand(0.5).contains_rect(rect),
                "{label} must stay above the Run footer: {rect:?} in {body:?}"
            );
        }
        // A different result must reset the cached page rather than leave an empty page two.
        harness
            .state_mut()
            .utilities
            .set_input("Short replacement".into(), Parameters::new())
            .unwrap();
        harness.run_steps(3);
        run(&mut harness);
        visible_control(&mut harness, Role::Button, "Copy post 1");
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Copy post 4")
                .is_none()
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Next posts")
                .is_none()
        );
    }
}

#[test]
fn plain_social_option_changes_run_and_copy_exact_readable_results() {
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        for (id, input, choices, expected) in [
            (
                "caption-formatter",
                "  Hello   world  ",
                vec![("collapse_spaces", "No")],
                "Hello   world",
            ),
            (
                "line-break-formatter",
                "First\n\nSecond",
                vec![("keep_blank_lines", "No")],
                "First\n\nSecond",
            ),
            (
                "hashtag-formatter",
                "Travel\nsummer vibes",
                vec![
                    ("case", "Lowercase"),
                    ("sort", "Yes"),
                    ("format", "One per line"),
                ],
                "#summervibes\n#travel",
            ),
        ] {
            let mut harness = fixture(width, height, mobile, mobile);
            harness.state_mut().utilities.select(id).unwrap();
            harness
                .state_mut()
                .utilities
                .set_input(input.into(), Parameters::new())
                .unwrap();
            harness.run_steps(3);
            for (key, value) in choices {
                choose(&mut harness, id, key, value);
            }
            run(&mut harness);
            let session = &harness.state().utilities.sessions[id];
            assert!(session.error.is_none(), "{id}: {:?}", session.error);
            let output = session.output.clone().unwrap();
            let params = session.parameters.clone();
            assert_eq!(output.extension, "txt");
            assert_eq!(output.text, expected);
            let result = visible_control(&mut harness, Role::MultilineTextInput, "Result");
            assert!(result.width() >= 100.0);
            assert!(
                harness
                    .get_by_role_and_label(Role::MultilineTextInput, "Result")
                    .accesskit_node()
                    .data()
                    .is_read_only()
            );
            visible_control(&mut harness, Role::Button, "Copy result");
            harness
                .get_by_role_and_label(Role::Button, "Copy result")
                .click();
            harness.run_steps(1);
            assert!(harness.output().platform_output.commands.iter().any(
                |command| matches!(command,egui::OutputCommand::CopyText(text) if text==expected)
            ));
            let session = &harness.state().utilities.sessions[id];
            assert_eq!(session.input, input);
            assert_eq!(session.parameters, params);
            assert_eq!(session.output.as_ref(), Some(&output));
            visible_control(&mut harness, Role::Button, "Save result");
            assert!(
                !harness
                    .get_by_role_and_label(Role::Button, "Save result")
                    .accesskit_node()
                    .is_disabled()
            );
        }
    }
}

#[test]
fn thread_post_preview_stays_visible_and_bounded_inside_scrolled_results() {
    for (width, height, mobile) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        for input in ["Hello".to_owned(), "Readable post text. ".repeat(120)] {
            let mut harness = fixture(width, height, mobile, mobile);
            harness
                .state_mut()
                .utilities
                .select("thread-splitter")
                .unwrap();
            harness
                .state_mut()
                .utilities
                .set_input(
                    input.clone(),
                    Parameters::from([
                        ("platform".into(), "Custom".into()),
                        ("limit".into(), "10000".into()),
                        ("numbering".into(), "None".into()),
                    ]),
                )
                .unwrap();
            harness.run_steps(3);
            run(&mut harness);
            harness
                .get_by_role_and_label(Role::Label, &input)
                .scroll_to_me();
            harness.run_steps(4);
            let text = harness.get_by_role_and_label(Role::Label, &input).rect();
            let viewport = harness.ctx.data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::unique(("utility-thread-post-clip", 1usize)))
                    .expect("post viewport")
            });
            assert!(
                viewport.width() >= 100.0 && (12.0..=160.5).contains(&viewport.height()),
                "Post preview must have a visible bounded viewport at {width}pt with {} input bytes: {viewport:?}",
                input.len()
            );
            assert!(
                text.intersect(viewport).height() >= 12.0,
                "Actual selectable post text must be visible at {width}pt with {} input bytes: {text:?} in {viewport:?}",
                input.len()
            );
            if input == "Hello" {
                assert!(
                    viewport.expand(0.5).contains_rect(text),
                    "A short post must be fully readable, not just intersect its viewport"
                );
            } else {
                assert!(
                    viewport.height() >= 32.0,
                    "Long posts retain a usable scrolling preview"
                );
            }
            assert!(harness.query_by_label("1 post · limit 10000").is_some());
            let body = harness.ctx.data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::unique((
                    "utility-body-clip",
                    "thread-splitter",
                )))
                .expect("tool body")
            });
            assert!(body.expand(0.5).contains_rect(viewport));
            visible_control(&mut harness, Role::Button, "Copy post 1");
            harness
                .get_by_role_and_label(Role::Button, "Copy post 1")
                .click();
            harness.run_steps(1);
            assert!(harness.output().platform_output.commands.iter().any(
                |command| matches!(command, egui::OutputCommand::CopyText(text) if text == &input)
            ));
        }
    }
}
