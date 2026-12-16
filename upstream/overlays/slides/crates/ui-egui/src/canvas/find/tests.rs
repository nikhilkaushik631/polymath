use deckcraft_engine::Session;
use serde_json::json;

#[test]
fn find_uses_wrapped_geometry_and_abstains_for_displayed_fields() {
    use deckcraft_geom::Xfrm;
    use deckcraft_model::text::{Run, RunKind, TextBody};
    use deckcraft_model::{Shape, ShapeId};
    use deckcraft_text::Pos;

    let mut session = Session::with_new();
    session.execute("slide.new", &json!({"layout": "blank"})).unwrap();
    let state = session.active_mut().unwrap();
    let doc = std::sync::Arc::make_mut(&mut state.doc);
    let id = ShapeId(doc.alloc_id().unwrap());
    let slide = std::sync::Arc::make_mut(&mut doc.slides[state.selection.slide]);
    let mut body = TextBody::from_text("Juniper Juniper Juniper");
    body.body.wrap = Some(true);
    slide.shapes.push(Shape { id, xfrm: Some(Xfrm { w: 85.0, h: 180.0, ..Default::default() }), text: Some(body), ..Default::default() });
    let mut target = deckcraft_engine::TextSel { shape: id, anchor: (0, 0), caret: (0, 23), cell: None, notes: false, line_end: None };
    let (layout, _) = super::find_frame(state, &target).unwrap();
    let rects = layout.selection_rects(Pos { para: 0, ch: 0 }, Pos { para: 0, ch: 23 });
    assert!(rects.len() > 1 && rects.last().unwrap().y0 > rects[0].y0);

    let doc = std::sync::Arc::make_mut(&mut state.doc);
    let slide = std::sync::Arc::make_mut(&mut doc.slides[state.selection.slide]);
    let mut field = Run::with("‹#›", Default::default());
    field.kind = RunKind::Field { field: "slidenum".into() };
    let runs = &mut slide.shapes.last_mut().unwrap().text.as_mut().unwrap().paragraphs[0].runs;
    runs.insert(0, field);
    target.anchor = (0, 3);
    target.caret = (0, 10);
    assert!(super::find_frame(state, &target).is_none(), "stored field text is not a displayed character range");
}

/// Search decorates the current word without entering text editing or dirtying the deck.
#[test]
fn find_highlight_tracks_matches_and_dialog_lifetime() {
    use crate::{Services, SlideApp};
    use egui::{Color32, Event, Key, Rect, Shape, accesskit::Role};
    use egui_kittest::kittest::Queryable;

    fn painted(h: &egui_kittest::Harness<'_, SlideApp>) -> Vec<Rect> {
        fn collect(shape: &Shape, color: Color32, output: &mut Vec<Rect>) {
            match shape {
                Shape::Path(path) if path.fill == color => output.push(shape.visual_bounding_rect()),
                Shape::Mesh(mesh) if mesh.vertices.iter().any(|v| v.color == color) => output.push(shape.visual_bounding_rect()),
                Shape::Vec(children) => children.iter().for_each(|shape| collect(shape, color, output)),
                _ => {}
            }
        }
        let color = crate::theme::Tokens::get(&h.ctx).text_selection;
        let mut output = Vec::new();
        for clipped in &h.output().shapes {
            collect(&clipped.shape, color, &mut output);
        }
        output
    }

    for dark in [false, true] {
        let mut session = Session::with_new();
        session.execute("slide.new", &json!({"layout": "blank"})).unwrap();
        let first_slide = session.active().unwrap().selection.slide;
        session.execute("insert.textBox", &json!({"rect": [90, 90, 480, 95], "text": "é Juniper beta Juniper"})).unwrap();
        session.execute("slide.new", &json!({"layout": "blank"})).unwrap();
        let second_slide = session.active().unwrap().selection.slide;
        session.execute("insert.textBox", &json!({"rect": [90, 90, 480, 95], "text": "Juniper"})).unwrap();
        session.execute("slide.go", &json!({"index": first_slide})).unwrap();
        let original = session.active().unwrap().doc.clone();
        let mut app = SlideApp::new(session, Services::default());
        app.ui.brightness = if dark { crate::theme::Brightness::Dark } else { crate::theme::Brightness::Light };
        let mut h = egui_kittest::Harness::builder()
            .with_context_setup(crate::framework::install_headless)
            .with_size(egui::vec2(1200.0, 800.0))
            .build_ui_state(
                |ui, app: &mut SlideApp| {
                    app.logic(ui.ctx());
                    app.ui(ui);
                },
                app,
            );
        h.state_mut().run("app.find", json!({})).unwrap();
        h.run_steps(3);
        h.get_by_role_and_label(Role::TextInput, "Find what:").click();
        h.run_steps(2);
        h.event(Event::Text("Juniper".into()));
        h.run_steps(2);
        assert!(painted(&h).is_empty());
        let mut previous = None;
        for (slide, start) in [(first_slide, 2), (first_slide, 15), (second_slide, 0)] {
            h.key_press(Key::Enter);
            h.run_steps(3);
            let state = h.state().session.active().unwrap();
            assert_eq!(state.selection.slide, slide);
            assert!(state.selection.text.is_none());
            assert!(h.get_by_role_and_label(Role::TextInput, "Find what:").is_focused());
            let target = crate::dialogs::highlighted_target(h.state()).unwrap();
            assert_eq!((target.anchor, target.caret), ((0, start), (0, start + 7)));
            let marks = painted(&h);
            assert_eq!(marks.len(), 1);
            if start == 15 {
                assert!(marks[0].left() > previous.unwrap());
            }
            previous = Some(marks[0].right());
        }
        assert_eq!(*h.state().session.active().unwrap().doc, *original);
        {
            let next = h.get_by_role_and_label(Role::Button, "Find Next").rect();
            let mut actions = h.query_all_by_role_and_label(Role::Button, "Close").filter(|button| button.rect().center().y >= next.center().y);
            let close = actions.next().expect("Find has a Close action");
            assert!(actions.next().is_none(), "one Close action below Find Next");
            close.click();
        }
        h.run_steps(3);
        assert!(crate::dialogs::highlighted_target(h.state()).is_none());
        assert!(painted(&h).is_empty());
    }
}
