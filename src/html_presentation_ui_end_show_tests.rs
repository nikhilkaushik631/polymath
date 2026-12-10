//! Real egui button interaction; native WindowServer/fullscreen animation stays
//! covered by the separate Mac acceptance harness.
use super::*;
use egui_kittest::{Harness, kittest::Queryable};

struct Fixture {
    state: HtmlPreviewState,
    viewer: HtmlViewer,
}

#[test]
fn clicking_end_show_restores_prior_fullscreen_and_keeps_the_preview_open() {
    for fullscreen_before in [false, true] {
        let document = Arc::new(
            HtmlPresentation::from_generated(crate::utilities_design_preview::HtmlPreview {
                html: "<html><head><meta http-equiv=\"Content-Security-Policy\" content=\"script-src 'none'\"></head><body>End Show fixture</body></html>".into(),
                width: 640.0,
                height: 360.0,
            })
            .expect("static generated document"),
        );
        let mut harness = Harness::builder()
            .with_size(egui::vec2(900.0, 600.0))
            .build_ui_state(
                |ui, fixture: &mut Fixture| {
                    begin_frame(ui.ctx());
                    ui.horizontal(|ui| {
                        controls(ui, &mut fixture.state, "synthetic-end-show.html", false);
                    });
                    fixture
                        .viewer
                        .fullscreen(ui.ctx(), Some(&mut fixture.state));
                },
                Fixture {
                    state: HtmlPreviewState {
                        preview: true,
                        document: Some(Arc::clone(&document)),
                        ..Default::default()
                    },
                    viewer: HtmlViewer::default(),
                },
            );
        harness
            .input_mut()
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = Some(fullscreen_before);
        harness.step();
        harness.get_by_label("Present").click();
        harness.step();
        assert!(harness.state().state.presenting);

        // Acknowledge the asynchronous OS transition without invoking WindowServer.
        harness
            .input_mut()
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = Some(true);
        harness.step();
        assert!(harness.state().viewer.fullscreen_seen);
        harness.get_by_label("End Show").click();
        harness.step();

        let fixture = harness.state();
        assert!(!fixture.state.presenting, "the real button ends the show");
        assert!(
            fixture.state.preview,
            "ending the show retains Reader preview"
        );
        assert_eq!(fixture.state.slide, 0);
        assert!(Arc::ptr_eq(
            fixture.state.document.as_ref().expect("document retained"),
            &document
        ));
        assert!(!fixture.viewer.presentation_active);
        assert!(!fixture.viewer.focus_presentation);
        let commands = &harness.output().viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(
            commands.iter().any(|command| matches!(
                command,
                egui::ViewportCommand::Fullscreen(value) if *value == fullscreen_before
            )),
            "restore the fullscreen state from before Present"
        );
        assert!(
            commands.iter().all(|command| !matches!(
                command,
                egui::ViewportCommand::Close | egui::ViewportCommand::Minimized(true)
            )),
            "End Show must not close or minimize the application"
        );

        harness.step();
        assert!(harness.query_by_label("Present").is_some());
        assert!(harness.query_by_label("End Show").is_none());
    }
}
