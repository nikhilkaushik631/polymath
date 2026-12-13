//! Dashboard navigation and scratch-work safety through the real egui controls.
//! No WindowServer input, native webviews, filesystem dialogs or tool-wide rerun.
use super::*;
use std::collections::BTreeSet;

fn click_dashboard_button(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible_control(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(3);
}

#[test]
fn dashboard_browse_validates_category_and_preserves_pending_work() {
    let mut state = Utilities::default();
    state.select("sort-lines").unwrap();
    state
        .set_input(
            "alpha\nbeta".into(),
            [("order".into(), "Descending".into())].into(),
        )
        .unwrap();
    state.sessions.get_mut("sort-lines").unwrap().error = Some("Keep this diagnostic".into());
    let revision = state.sessions["sort-lines"].revision;
    let (_sender, receiver) = mpsc::channel();
    state.job = Some(Job {
        tool: "sort-lines",
        revision,
        receiver,
    });
    state.query = "draft query".into();
    state.favorites_only = true;
    state.recent_only = true;
    let recent = state.preferences.recent.clone();

    assert!(state.browse("Unknown category").is_err());
    assert_eq!(state.selected, Some("sort-lines"));
    assert_eq!(state.query, "draft query");
    state.browse("Text").unwrap();
    assert!(state.selected.is_none());
    assert_eq!(state.category, "Text");
    assert!(state.query.is_empty());
    assert!(!state.favorites_only && !state.recent_only);
    let session = &state.sessions["sort-lines"];
    assert_eq!(session.input, "alpha\nbeta");
    assert_eq!(session.parameters["order"], "Descending");
    assert_eq!(session.error.as_deref(), Some("Keep this diagnostic"));
    assert_eq!(session.revision, revision);
    assert!(session.unsaved);
    assert_eq!(state.job.as_ref().unwrap().tool, "sort-lines");
    assert_eq!(state.preferences.recent, recent);
    state.browse("").unwrap();
    assert!(state.category.is_empty() && state.job.is_some());
}

#[test]
fn dashboard_categories_are_real_and_launch_the_selected_tool() {
    let mut harness = fixture(1100.0, 780.0, false, false);
    assert!(harness.query_by_label("Tool library").is_some());
    assert!(
        harness
            .query_by_label(&format!(
                "{} tools · local processing; HTTP sends on request",
                core::tools().count()
            ))
            .is_some()
    );
    let categories: BTreeSet<_> = core::tools().map(|tool| tool.category).collect();
    assert_eq!(
        categories,
        [
            "Files",
            "Text",
            "Data",
            "Developer",
            "Calculators",
            "Design",
            "Images",
            "Security",
            "Business"
        ]
        .into_iter()
        .collect()
    );
    for category in &categories {
        visible_control(
            &mut harness,
            Role::Button,
            if *category == "Images" {
                "Image tools"
            } else {
                category
            },
        );
    }
    click_dashboard_button(&mut harness, "Text");
    assert_eq!(harness.state().utilities.category, "Text");
    assert!(harness.state().utilities.selected.is_none());
    assert!(harness.state().utilities.sessions.is_empty());
    let tool = core::find("uppercase").unwrap();
    click_dashboard_button(&mut harness, tool.name);
    assert_eq!(harness.state().utilities.selected, Some(tool.id));
    assert!(harness.state().utilities.job.is_none());
    assert!(harness.state().utilities.sessions[tool.id].output.is_none());
}

#[test]
fn dashboard_desktop_uses_one_navigation_and_keeps_categories_near_search() {
    for dark in [false, true] {
        for zoom in [1.0, 1.25] {
            let mut harness = fixture(1100.0, 780.0, false, dark);
            harness.ctx.set_zoom_factor(zoom);
            harness.run_steps(1);
            harness.set_size(vec2(1100.0, 780.0));
            harness.run_steps(3);
            assert!(harness.query_by_label("Favorites only").is_none());
            assert!(harness.query_by_label("Recent tools").is_none());
            assert!(harness.query_by_label("Work with files").is_none());
            for label in [
                "Favorites",
                "Recently used",
                "PDF Tools",
                "Images",
                "Image tools",
                if cfg!(target_os = "android") {
                    "Video"
                } else {
                    "Media tools"
                },
                "Compress",
            ] {
                assert!(
                    harness
                        .query_by_role_and_label(Role::Button, label)
                        .is_some(),
                    "Missing navigation button: {label}"
                );
            }
            let title = harness.get_by_label("Tool library").rect();
            let search = harness
                .get_by_role_and_label(Role::TextInput, "Search tools")
                .rect();
            assert!(
                search.left() > title.right(),
                "Wide search belongs beside the title"
            );
            assert!(harness.ctx.content_rect().contains_rect(search));
            let first = harness
                .get_by_role_and_label(Role::Button, "Browse Files")
                .rect();
            let second = harness
                .get_by_role_and_label(Role::Button, "Browse Text")
                .rect();
            let category_heading = harness.get_by_label("Browse categories").rect();
            // The first viewport includes the document launcher as well as categories.
            // Measure adjacency to that real content, not an obsolete absolute y offset.
            #[cfg(not(target_os = "android"))]
            {
                let documents = harness
                    .get_by_role_and_label(
                        Role::Button,
                        "Business documents\nInvoices, quotes, receipts and shipping documents",
                    )
                    .rect();
                assert!(
                    documents.top() >= search.bottom(),
                    "Document launcher must follow search: {documents:?}, {search:?}"
                );
                assert!(
                    documents.bottom() <= category_heading.top(),
                    "Categories must follow the document launcher: {documents:?}, {category_heading:?}"
                );
                assert!(harness.ctx.content_rect().contains_rect(documents));
            }
            let gap = first.top() - category_heading.bottom();
            assert!(
                gap >= 0.0 && gap <= category_heading.height() * 1.5,
                "Category cards must sit directly beneath their heading: gap={gap}, heading={category_heading:?}, card={first:?}"
            );
            assert!(
                harness.ctx.content_rect().contains_rect(first),
                "First Files category card must be fully visible without scrolling: {first:?}"
            );
            assert!(
                harness.ctx.content_rect().contains_rect(second),
                "Second Text category card must be fully visible without scrolling: {second:?}"
            );
            assert!(
                (first.top() - second.top()).abs() < 0.5,
                "First category row must align"
            );
            assert!((first.height() - second.height()).abs() < 0.5);
        }
    }
}

#[test]
fn dashboard_search_retains_focus_and_typing_across_header_and_rail_breakpoints() {
    let mut harness = fixture(1100.0, 780.0, false, false);
    harness
        .get_by_role_and_label(Role::TextInput, "Search tools")
        .focus();
    harness.run_steps(2);
    harness.event(egui::Event::Text("upper".into()));
    harness.run_steps(3);
    let search_id = harness
        .get_by_role_and_label(Role::TextInput, "Search tools")
        .accesskit_node()
        .id();
    for (width, appended, expected) in [
        (840.0, "case", "uppercase"),
        (640.0, " text", "uppercase text"),
        (1100.0, " ", "uppercase text "),
    ] {
        harness.set_size(vec2(width, 780.0));
        harness.run_steps(4);
        let search = harness.get_by_role_and_label(Role::TextInput, "Search tools");
        assert_eq!(search.accesskit_node().id(), search_id);
        assert!(
            search.is_focused(),
            "Search focus must survive resizing to {width}"
        );
        harness.event(egui::Event::Text(appended.into()));
        harness.run_steps(3);
        assert_eq!(harness.state().utilities.query, expected);
    }
}

#[test]
fn dashboard_search_combines_tokens_and_category_and_recovers_from_no_match() {
    let mut harness = fixture(1000.0, 760.0, false, true);
    harness.state_mut().utilities.browse("Text").unwrap();
    harness.state_mut().utilities.query = "  UPPERCASE   text  ".into();
    harness.run_steps(3);
    let name = core::find("uppercase").unwrap().name;
    assert!(
        harness
            .query_by_role_and_label(Role::Button, name)
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, core::find("length-converter").unwrap().name)
            .is_none()
    );
    harness.state_mut().utilities.category = "Business".into();
    harness.run_steps(3);
    assert!(harness.query_by_label("No tools found").is_some());
    assert!(
        harness
            .query_by_role_and_label(Role::Button, name)
            .is_none()
    );
    click_dashboard_button(&mut harness, "Clear filters");
    let state = &harness.state().utilities;
    assert!(state.query.is_empty() && state.category.is_empty());
    assert!(!state.favorites_only && !state.recent_only);
    assert!(state.selected.is_none() && state.sessions.is_empty());
    assert!(harness.query_by_label("No tools found").is_none());
}

#[test]
fn dashboard_favorites_and_recent_filters_never_execute_or_replace_drafts() {
    let mut harness = fixture(1000.0, 760.0, false, false);
    let state = &mut harness.state_mut().utilities;
    state.select("uppercase").unwrap();
    state
        .set_input("private scratch".into(), Parameters::new())
        .unwrap();
    state.select("lowercase").unwrap();
    state.select("uppercase").unwrap();
    state.preferences.favorites = vec!["lowercase".into()];
    state.browse("").unwrap();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Favorites")
        .click();
    harness.run_steps(3);
    let upper = core::find("uppercase").unwrap().name;
    let lower = core::find("lowercase").unwrap().name;
    assert!(
        harness
            .query_by_role_and_label(Role::Button, lower)
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, upper)
            .is_none()
    );
    harness
        .get_by_role_and_label(Role::Button, "Overview")
        .click();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Recently used")
        .click();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, upper)
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, lower)
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, core::find("length-converter").unwrap().name)
            .is_none()
    );
    let state = &harness.state().utilities;
    assert_eq!(state.preferences.recent, ["uppercase", "lowercase"]);
    assert_eq!(state.sessions["uppercase"].input, "private scratch");
    assert!(state.sessions["uppercase"].output.is_none());
    assert!(state.job.is_none() && state.selected.is_none());
}

#[test]
fn desktop_dashboard_return_retains_nondefault_options_and_completed_result() {
    let mut harness = fixture(1100.0, 780.0, false, false);
    harness.state_mut().utilities.browse("Text").unwrap();
    harness.state_mut().utilities.query = "sort lines".into();
    harness.state_mut().utilities.select("sort-lines").unwrap();
    harness
        .state_mut()
        .utilities
        .set_input(
            "alpha\nbeta".into(),
            [("order".into(), "Descending".into())].into(),
        )
        .unwrap();
    harness.run_steps(3);
    click_dashboard_button(&mut harness, "Run tool");
    finish_job(&mut harness);
    let expected = harness.state().utilities.sessions["sort-lines"]
        .output
        .clone()
        .unwrap();
    assert_eq!(expected.text, "beta\nalpha");
    click_dashboard_button(&mut harness, "All utilities");
    assert!(harness.state().utilities.selected.is_none());
    assert_eq!(harness.state().utilities.category, "Text");
    assert_eq!(harness.state().utilities.query, "sort lines");
    click_dashboard_button(&mut harness, core::find("sort-lines").unwrap().name);
    let session = &harness.state().utilities.sessions["sort-lines"];
    assert_eq!(session.input, "alpha\nbeta");
    assert_eq!(session.parameters["order"], "Descending");
    assert_eq!(session.output.as_ref(), Some(&expected));
    assert!(session.unsaved && harness.state().utilities.job.is_none());
}

#[test]
fn narrow_dashboard_wraps_categories_and_supports_search_and_keyboard_launch() {
    for (mobile, dark) in [(false, false), (true, true)] {
        let mut harness = fixture(360.0, 640.0, mobile, dark);
        for category in [
            "Files",
            "Text",
            "Data",
            "Developer",
            "Calculators",
            "Design",
            "Images",
            "Security",
            "Business",
        ] {
            let rect = visible_control(&mut harness, Role::Button, &format!("Browse {category}"));
            assert!(rect.width() >= 40.0, "{category}: unusable width {rect:?}");
            if mobile {
                assert!(rect.height() >= 48.0, "{category}: touch height {rect:?}");
            }
        }
        visible_control(&mut harness, Role::TextInput, "Search tools");
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        harness.run_steps(3);
        harness.event(egui::Event::Text("uppercase".into()));
        harness.run_steps(3);
        assert_eq!(
            harness.state().utilities.query,
            "uppercase",
            "Cmd+K must focus search"
        );
        for category in [
            "Files",
            "Text",
            "Data",
            "Developer",
            "Calculators",
            "Design",
            "Images",
            "Security",
            "Business",
        ] {
            visible_control(
                &mut harness,
                Role::Button,
                if category == "Images" {
                    "Image tools"
                } else {
                    category
                },
            );
        }
        let name = core::find("uppercase").unwrap().name;
        visible_control(&mut harness, Role::Button, name);
        harness.get_by_role_and_label(Role::Button, name).focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Space);
        harness.run_steps(3);
        assert_eq!(harness.state().utilities.selected, Some("uppercase"));
        visible_control(&mut harness, Role::Button, "All utilities");
        assert!(harness.state().utilities.job.is_none());
    }
}

#[test]
#[ignore = "Bounded GPU review of overview and nine categories; inspect retained images"]
fn rendered_utilities_workspace_categories() {
    use std::{path::PathBuf, time::Instant};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(
        std::env::var_os("POLYMATH_UTILITIES_CAPTURE_DIR").expect("fresh capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir_all(out.parent().expect("parent")).unwrap();
    std::fs::create_dir(&out).expect("never overwrite evidence");
    let hash = |path: &std::path::Path| {
        let output = std::process::Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned()
    };
    let started = Instant::now();
    let mut captures = Vec::new();
    let mut total = 0;
    for (profile, width, height, mobile, dark) in [
        ("desktop-light", 1100.0, 780.0, false, false),
        ("narrow-dark", 360.0, 640.0, true, true),
    ] {
        let mut harness = fixture(width, height, mobile, dark);
        egui_extras::install_image_loaders(&harness.ctx);
        harness.ctx.set_zoom_factor(1.25);
        harness.ctx.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        harness.run_steps(1);
        harness.set_size(vec2(width, height));
        harness.set_render_cursor(false);
        for category in [
            "",
            "Files",
            "Text",
            "Data",
            "Developer",
            "Calculators",
            "Design",
            "Images",
            "Security",
            "Business",
        ] {
            assert!(
                started.elapsed().as_secs() < 180,
                "bounded capture deadline"
            );
            harness.state_mut().utilities.browse(category).unwrap();
            harness.run_steps(4);
            if !category.is_empty() {
                let tool = core::tools()
                    .filter(|tool| tool.category == category)
                    .min_by_key(|tool| tool.name)
                    .unwrap();
                visible_control(&mut harness, Role::Button, tool.name);
            }
            let image = harness.render().expect("GPU image");
            let name = format!(
                "{profile}-{}.png",
                if category.is_empty() {
                    "overview"
                } else {
                    category
                }
            );
            let path = out.join(&name);
            image.save(&path).unwrap();
            let bytes = std::fs::metadata(&path).unwrap().len();
            total += bytes;
            assert!(total < 16 * 1024 * 1024, "16 MiB capture budget");
            captures.push(serde_json::json!({"file":name,"sha256":hash(&path),"bytes":bytes,"profile":profile,"category":category,"human_review":"pending"}));
        }
    }
    assert_eq!(
        captures.len(),
        20,
        "overview plus nine categories in two profiles"
    );
    std::fs::write(out.join("manifest.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "status":"rendered_pending_human_review", "captures":captures,"bytes":total,
        "source_sha256":hash(&root.join("src/utilities_dashboard.rs")),
        "scope":"Overview and first visible category tools at 125%; headless GPU, no native OS input or every card/scroll position."
    })).unwrap()).unwrap();
}

#[test]
fn image_category_is_distinct_from_images_workspace_and_contains_all_four_icon_tools() {
    let mut h = fixture(1100.0, 780.0, false, false);
    click_dashboard_button(&mut h, "Image tools");
    assert_eq!(h.state().utilities.category, "Images");
    assert!(h.state().utilities.selected.is_none());
    assert!(h.state().utilities.requested_workspace.is_none());
    let ids: BTreeSet<_> = core::tools()
        .filter(|tool| tool.category == "Images")
        .map(|tool| tool.id)
        .collect();
    assert_eq!(
        ids,
        [
            "favicon-generator",
            "image-to-ico",
            "text-favicon",
            "app-icon-generator"
        ]
        .into_iter()
        .collect()
    );
    for id in ids {
        visible_control(&mut h, Role::Button, core::find(id).unwrap().name);
    }
    click_dashboard_button(&mut h, "Images");
    assert_eq!(
        h.state_mut().utilities.take_workspace_request(),
        Some(Workspace::Images)
    );
    assert_eq!(
        h.state().utilities.category,
        "Images",
        "workspace navigation must not rewrite the category draft"
    );
    assert!(h.state().utilities.sessions.is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn continue_working_includes_native_icon_draft_without_exposing_its_content() {
    let mut h = fixture(1100.0, 820.0, false, false);
    h.state_mut().utilities.set_time_host_state(true, true);
    h.state_mut().utilities.select("text-favicon").unwrap();
    h.run_steps(4);
    visible_control(&mut h, Role::TextInput, "Letter or emoji");
    h.get_by_role_and_label(Role::TextInput, "Letter or emoji")
        .focus();
    h.run_steps(1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("K9xQ".into()));
    h.run_steps(3);
    assert_eq!(
        h.state()
            .utilities
            .icon_service
            .test_state()
            .unwrap()
            .text
            .text,
        "K9xQ"
    );
    let tool = core::find("text-favicon").unwrap();
    let session = &h.state().utilities.sessions[tool.id];
    assert!(
        !session.has_input_work(tool),
        "this must exercise the dedicated service draft"
    );
    assert!(session.output.is_none() && session.error.is_none());
    h.state_mut().utilities.browse("").unwrap();
    h.run_steps(4);
    assert!(h.query_by_label("Continue working").is_some());
    assert!(
        h.query_by_label("K9xQ").is_none(),
        "the dashboard displays tool metadata, never artwork content"
    );
    visible_control(&mut h, Role::Button, tool.name);
    click_dashboard_button(&mut h, tool.name);
    assert_eq!(h.state().utilities.selected, Some(tool.id));
    assert_eq!(
        h.state()
            .utilities
            .icon_service
            .test_state()
            .unwrap()
            .text
            .text,
        "K9xQ"
    );
    assert!(
        !h.state().utilities.is_busy(),
        "returning to a draft must not generate or export"
    );
}

#[test]
fn utilities_redesign_selected_tool_star_and_card_rail_have_independent_actions() {
    let tool = available_tool("json-formatter").unwrap();
    for (width, mobile) in [(1100.0, false), (412.0, true)] {
        for dark in [false, true] {
            let mut harness = fixture(width, 850.0, mobile, dark);
            let add = format!("Add {} to favorites", tool.name);
            let remove = format!("Remove {} from favorites", tool.name);
            visible_control(&mut harness, Role::Button, &add);
            harness.get_by_role_and_label(Role::Button, &add).click();
            harness.run_steps(3);
            assert!(harness.state().utilities.selected.is_none());
            assert!(harness.state().utilities.sessions.is_empty());
            assert_eq!(harness.state().utilities.preferences.favorites, [tool.id]);
            assert!(harness.state().utilities.preferences_changed);
            assert_eq!(
                harness
                    .query_all_by_role_and_label(Role::Button, tool.name)
                    .count(),
                1
            );

            // Keyboard activation of the independent star also must not launch.
            harness.get_by_role_and_label(Role::Button, &remove).focus();
            harness.run_steps(2);
            harness.key_press(egui::Key::Space);
            harness.run_steps(3);
            assert!(harness.state().utilities.preferences.favorites.is_empty());
            assert!(harness.state().utilities.selected.is_none());

            let card = visible_control(&mut harness, Role::Button, tool.name);
            let star = harness.get_by_role_and_label(Role::Button, &add).rect();
            let rail = egui::pos2(star.center().x, (star.bottom() + card.bottom()) * 0.5);
            assert!(rail.y > star.bottom() && rail.y < card.bottom());
            assert!(harness.ctx.content_rect().contains(rail));
            harness.event(egui::Event::PointerMoved(rail));
            for pressed in [true, false] {
                harness.event(egui::Event::PointerButton {
                    pos: rail,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            harness.run_steps(3);
            assert_eq!(harness.state().utilities.selected, Some(tool.id));
            assert!(harness.state().utilities.preferences.favorites.is_empty());
            assert!(harness.state().utilities.job.is_none());
            assert!(harness.state().utilities.sessions[tool.id].output.is_none());
        }
    }
}

#[cfg(not(target_os = "android"))]
#[test]
fn utilities_redesign_invoice_search_keeps_enabled_document_route_without_rejected_generators() {
    for dark in [false, true] {
        let mut harness = fixture(1100.0, 780.0, false, dark);
        let state = &mut harness.state_mut().utilities;
        state.select("json-formatter").unwrap();
        state
            .set_input(r#"{"retained":true}"#.into(), Parameters::new())
            .unwrap();
        state.browse("").unwrap();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::TextInput, "Search tools")
            .focus();
        harness.run_steps(2);
        harness.event(egui::Event::Text("invoice".into()));
        harness.run_steps(3);
        assert!(harness.query_by_label("No tools found").is_none());
        assert_eq!(
            harness
                .query_all_by_role_and_label(Role::Button, "Invoice · Documents")
                .count(),
            1,
        );
        for rejected in ["Time invoice · Documents", "Proforma invoice · Documents"] {
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, rejected)
                    .is_none()
            );
        }
        click_dashboard_button(&mut harness, "Invoice · Documents");
        assert!(harness.state().utilities.business_documents_visible);
        assert!(harness.state().utilities.selected.is_none());
        assert_eq!(
            harness.state().utilities.sessions["json-formatter"].input,
            r#"{"retained":true}"#
        );
        assert!(harness.state().utilities.sessions["json-formatter"].unsaved);
        assert!(harness.state().utilities.job.is_none());
    }
}

#[cfg(not(target_os = "android"))]
#[test]
fn utilities_redesign_sidebar_keeps_categories_and_workspaces_reachable_at_125_percent() {
    for dark in [false, true] {
        for (height, compact) in [(560.0, true), (900.0, false)] {
            let mut h = fixture(1100.0, height, false, dark);
            h.ctx.set_zoom_factor(1.25);
            h.set_size(vec2(1100.0, height));
            h.run_steps(4);
            h.state_mut().utilities.select("json-formatter").unwrap();
            h.state_mut()
                .utilities
                .set_input("{\"keep\":true}".into(), Parameters::new())
                .unwrap();
            h.state_mut().utilities.browse("").unwrap();
            h.run_steps(3);
            let footer_label = if compact { "Workspaces" } else { "Compress" };
            let footer = h.get_by_role_and_label(Role::Button, footer_label).rect();
            assert!(h.ctx.content_rect().contains_rect(footer));
            for label in ["Overview", "Favorites", "Recently used"] {
                assert!(
                    h.ctx
                        .content_rect()
                        .contains_rect(h.get_by_role_and_label(Role::Button, label).rect())
                );
            }
            for category in ["Business", "Security", "Data"] {
                click_dashboard_button(&mut h, category);
                assert_eq!(h.state().utilities.category, category);
                assert_eq!(
                    h.get_by_role_and_label(Role::Button, category)
                        .accesskit_node()
                        .toggled(),
                    Some(egui::accesskit::Toggled::True)
                );
                let after = h.get_by_role_and_label(Role::Button, footer_label).rect();
                assert!(
                    (footer.top() - after.top()).abs() < 1.0,
                    "Category scrolling moved workspace navigation"
                );
            }
            if compact {
                h.get_by_role_and_label(Role::Button, "Workspaces").focus();
                h.run_steps(2);
                h.key_press(egui::Key::Space);
                h.run_steps(3);
                for label in [
                    "Documents",
                    "PDF Tools",
                    "Images",
                    "Media tools",
                    "Compress",
                ] {
                    assert!(
                        h.get_by_role_and_label(Role::Button, label).rect().width() <= 210.0,
                        "Workspace menu expanded over the tool canvas"
                    );
                    assert!(
                        h.ctx
                            .content_rect()
                            .contains_rect(h.get_by_role_and_label(Role::Button, label).rect())
                    );
                }
                h.key_press(egui::Key::Escape);
                h.run_steps(3);
                assert!(
                    h.query_by_role_and_label(Role::Button, "Compress")
                        .is_none()
                );
            }
            for (label, workspace) in [
                ("PDF Tools", Workspace::Tools),
                ("Images", Workspace::Images),
                ("Media tools", Workspace::Video),
                ("Compress", Workspace::Compress),
            ] {
                if compact {
                    click_dashboard_button(&mut h, "Workspaces");
                }
                click_dashboard_button(&mut h, label);
                assert_eq!(
                    h.state_mut().utilities.take_workspace_request(),
                    Some(workspace)
                );
                assert!(h.state().utilities.job.is_none());
                assert_eq!(
                    h.state().utilities.sessions["json-formatter"].input,
                    "{\"keep\":true}"
                );
            }
            if compact {
                click_dashboard_button(&mut h, "Workspaces");
            }
            click_dashboard_button(&mut h, "Documents");
            assert!(h.state().utilities.business_documents_visible);
            assert!(h.state().utilities.sessions["json-formatter"].unsaved);
        }
    }
}
