//! Real-component tests. Accessibility actions here are headless egui actions,
//! not native macOS input or proof of the installed application's behavior.
use super::*;
use egui::{accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Fixture {
    documents: BusinessDocuments,
    dark: bool,
}

impl eframe::App for Fixture {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.documents.tick(ctx);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui_kit::chrome(self.dark).canvas)
                    .inner_margin(16),
            )
            .show(ui, |ui| {
                *ui.visuals_mut() = ui_kit::host_visuals(self.dark);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.spacing_mut().interact_size.y = 34.0;
                ui.spacing_mut().button_padding = vec2(12.0, 8.0);
                for (style, size) in [
                    (egui::TextStyle::Body, 13.0),
                    (egui::TextStyle::Button, 13.0),
                    (egui::TextStyle::Small, 11.0),
                    (egui::TextStyle::Heading, 18.0),
                ] {
                    ui.style_mut()
                        .text_styles
                        .insert(style, egui::FontId::proportional(size));
                }
                self.documents.show(ui, frame, self.dark);
            });
    }
}

fn invoice() -> Draft {
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/business_documents.json")).unwrap();
    Draft::from_json(&serde_json::to_string(&fixtures["cases"][0]["draft"]).unwrap()).unwrap()
}

fn fixture(width: f32, height: f32, dark: bool, draft: Option<Draft>) -> Harness<'static, Fixture> {
    let mut documents = BusinessDocuments::default();
    if let Some(draft) = draft {
        documents.install(draft);
    }
    let mut harness = Harness::builder()
        .with_size(vec2(width, height))
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .with_context_setup(|ctx| {
            crate::home_fonts::install(ctx);
            ctx.set_zoom_factor(1.25);
        })
        .build_eframe(move |_| Fixture { documents, dark });
    egui_extras::install_image_loaders(&harness.ctx);
    harness.set_size(vec2(width, height));
    harness.set_render_cursor(false);
    harness.run_steps(4);
    harness
}

fn visible(harness: &mut Harness<'_, Fixture>, role: Role, label: &str) -> egui::Rect {
    harness.get_by_role_and_label(role, label).scroll_to_me();
    harness.run_steps(4);
    let rect = harness.get_by_role_and_label(role, label).rect();
    assert!(
        harness.ctx.content_rect().expand(0.5).contains_rect(rect),
        "{label}: {rect:?} outside {:?}",
        harness.ctx.content_rect()
    );
    rect
}

fn click(harness: &mut Harness<'_, Fixture>, label: &str) {
    visible(harness, Role::Button, label);
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_steps(4);
}

fn finish_preview(harness: &mut Harness<'_, Fixture>) {
    let started = std::time::Instant::now();
    while harness.state().documents.is_busy() {
        assert!(started.elapsed().as_secs() < 15, "preview deadline");
        std::thread::sleep(std::time::Duration::from_millis(10));
        harness.run_steps(2);
    }
    harness.run_steps(4);
}

#[test]
fn business_component_pdf_preview_fits_and_invalidates_after_edit() {
    for (width, height, dark) in [(1100.0, 780.0, false), (420.0, 760.0, true)] {
        let mut harness = fixture(width, height, dark, Some(invoice()));
        if width < 820.0 {
            harness.get_by_label("Review").click();
            harness.run_steps(4);
        }
        click(&mut harness, "Generate preview");
        finish_preview(&mut harness);
        assert!(harness.query_by_label("Page 1 of 1").is_some());
        let image = harness.get_by_label("Generated PDF page 1 of 1");
        assert!(harness.ctx.content_rect().contains_rect(image.rect()));
        let footer_top = harness
            .get_by_role_and_label(Role::Button, "Save draft")
            .rect()
            .top();
        assert!(
            image.rect().bottom() < footer_top,
            "page must fit above footer"
        );
        let aspect = image.rect().width() / image.rect().height();
        assert!((aspect - 595.28 / 841.89).abs() < 0.002);
        if width < 820.0 {
            harness.get_by_label("Edit").click();
            harness.run_steps(4);
        }
        replace_reference(&mut harness, "CHANGED-AFTER-PREVIEW");
        if width < 820.0 {
            harness.get_by_label("Review").click();
            harness.run_steps(4);
        }
        assert!(
            harness
                .query_by_label("Generated PDF page 1 of 1")
                .is_none()
        );
        visible(&mut harness, Role::Button, "Generate preview");
    }
}

#[test]
fn business_component_pdf_preview_navigates_pages_and_scrolls_at_fit_width() {
    let mut draft = invoice();
    if let Body::Commercial(body) = &mut draft.body {
        let item = body.items[0].clone();
        body.items = (1..=35)
            .map(|n| {
                let mut item = item.clone();
                item.id = n.to_string();
                item.description = format!("Ordered item {n}");
                item
            })
            .collect();
    }
    let bytes = business_document_render::pdf_bytes(&draft.validate().unwrap()).unwrap();
    let count = pdfcraft_render::PageRenderer::new(std::sync::Arc::new(bytes), Default::default())
        .page_count();
    assert!(count > 1);
    let mut harness = fixture(1100.0, 780.0, false, Some(draft));
    click(&mut harness, "Generate preview");
    finish_preview(&mut harness);
    click(&mut harness, "Next page");
    finish_preview(&mut harness);
    assert!(
        harness
            .query_by_label(&format!("Page 2 of {count}"))
            .is_some()
    );
    click(&mut harness, "Previous page");
    finish_preview(&mut harness);
    harness.get_by_label("Fit width").click();
    harness.run_steps(4);
    let label = format!("Generated PDF page 1 of {count}");
    let before = harness.get_by_label(&label).rect();
    let footer_top = harness
        .get_by_role_and_label(Role::Button, "Export PDF")
        .rect()
        .top();
    assert!(
        before.bottom() > footer_top + 100.0,
        "fit-width page must extend beyond the available preview height"
    );
    let pointer = before.intersect(harness.ctx.content_rect()).center();
    harness.input_mut().events.extend([
        egui::Event::PointerMoved(pointer),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -180.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    harness.run_steps(8);
    assert!(
        harness.get_by_label(&label).rect().top() < before.top() - 40.0,
        "wheel must scroll the page"
    );
    click(&mut harness, "Next page");
    finish_preview(&mut harness);
    assert!(
        harness
            .get_by_label(&format!("Generated PDF page 2 of {count}"))
            .rect()
            .top()
            >= before.top() - 1.0,
        "new page must start at the top, not inherit the previous page's scroll offset"
    );
    click(&mut harness, "Previous page");
    finish_preview(&mut harness);
    assert!(harness.get_by_label(&label).rect().top() >= before.top() - 1.0);
    visible(&mut harness, Role::Button, "Export PDF");
    harness.get_by_label("Fit page").click();
    harness.run_steps(4);
    assert!(
        harness
            .ctx
            .content_rect()
            .contains_rect(harness.get_by_label(&label).rect())
    );
}

#[test]
fn business_component_document_library_cards_are_actionable_and_preserve_drafts() {
    for (width, dark) in [(1100.0, false), (420.0, true)] {
        let mut harness = fixture(width, 780.0, dark, None);
        for kind in DocumentKind::ALL
            .into_iter()
            .filter(|kind| polymath_local_tools::tool_scope::is_enabled(kind.id()))
        {
            click(&mut harness, kind.title());
            assert_eq!(harness.state().documents.selected, Some(kind));
            click(&mut harness, "Document types");
        }
        click(&mut harness, "Invoice");
        replace_reference(&mut harness, "MY-DRAFT");
        click(&mut harness, "Document types");
        click(&mut harness, "Invoice");
        assert_eq!(
            harness
                .state()
                .documents
                .drafts
                .iter()
                .find(|s| s.draft.kind() == DocumentKind::Invoice)
                .unwrap()
                .draft
                .header
                .number,
            "MY-DRAFT"
        );
    }
}

fn footer_geometry(harness: &Harness<'_, Fixture>) -> serde_json::Value {
    const ACTIONS: [&str; 4] = [
        "Undo last edit",
        "Save draft",
        "Open in Writer",
        "Export PDF",
    ];
    let top = ACTIONS
        .iter()
        .map(|label| {
            harness
                .get_by_role_and_label(Role::Button, label)
                .rect()
                .top()
        })
        .fold(f32::INFINITY, f32::min);
    let viewport = harness.ctx.content_rect();
    let footer = egui::Rect::from_min_max(egui::pos2(viewport.left(), top - 4.0), viewport.max);
    let mut overlapping = Vec::new();
    let mut action_paint = Vec::new();
    fn visit(
        shape: &egui::Shape,
        clip: egui::Rect,
        footer: egui::Rect,
        overlapping: &mut Vec<String>,
        action_paint: &mut Vec<serde_json::Value>,
    ) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    visit(shape, clip, footer, overlapping, action_paint);
                }
            }
            egui::Shape::Text(text) => {
                let label = text.galley.text();
                let bounds = text.galley.rect.translate(text.pos.to_vec2());
                if ACTIONS.contains(&label) {
                    action_paint.push(serde_json::json!({"label":label,"fully_painted":clip.expand(0.5).contains_rect(bounds)}));
                } else if !["Edit", "Review", "Draft", "Unsaved draft"].contains(&label)
                    && !label.is_empty()
                    && bounds.intersect(clip).intersect(footer).is_positive()
                {
                    overlapping.push(label.to_owned());
                }
            }
            _ => {}
        }
    }
    for shape in &harness.output().shapes {
        visit(
            &shape.shape,
            shape.clip_rect.intersect(viewport),
            footer,
            &mut overlapping,
            &mut action_paint,
        );
    }
    serde_json::json!({"body_text_over_footer":overlapping,"actions":action_paint})
}

#[test]
fn business_component_footer_paint_is_clear_and_actions_fully_visible() {
    for (width, height, dark) in [
        (1100.0, 780.0, false),
        (980.0, 760.0, true),
        (420.0, 760.0, false),
        (420.0, 760.0, true),
    ] {
        let harness = fixture(width, height, dark, Some(invoice()));
        let geometry = footer_geometry(&harness);
        assert!(
            geometry["body_text_over_footer"]
                .as_array()
                .unwrap()
                .is_empty(),
            "{width}x{height}: {geometry}"
        );
        let actions = geometry["actions"].as_array().unwrap();
        assert_eq!(actions.len(), 4, "{geometry}");
        assert!(
            actions.iter().all(|action| action["fully_painted"] == true),
            "{width}x{height}: {geometry}"
        );
    }
}

#[test]
fn business_component_search_finds_specific_document_jobs() {
    for kind in DocumentKind::ALL
        .into_iter()
        .filter(|kind| polymath_local_tools::tool_scope::is_enabled(kind.id()))
    {
        assert!(BusinessDocuments::search_matches(kind.id()).contains(&kind));
        assert!(BusinessDocuments::search_matches(kind.title()).contains(&kind));
    }
    assert_eq!(
        BusinessDocuments::search_matches("shipping invoice"),
        Vec::<DocumentKind>::new()
    );
    assert_eq!(
        BusinessDocuments::search_matches("PAYMENT RECEIPT"),
        Vec::<DocumentKind>::new()
    );
    assert_eq!(BusinessDocuments::search_matches(" \t ").len(), 1);
}

#[test]
fn rejected_business_tools_cannot_create_drafts_or_replace_current_work() {
    let mut state = BusinessDocuments::default();
    state.install(invoice());
    state.drafts[0].dirty = true;
    let before = state.drafts[0].draft.clone();
    for kind in DocumentKind::ALL
        .into_iter()
        .filter(|kind| !polymath_local_tools::tool_scope::is_enabled(kind.id()))
    {
        assert!(BusinessDocuments::search_matches(kind.id()).is_empty());
        state.select(kind);
        assert_eq!(state.selected, Some(DocumentKind::Invoice));
        assert_eq!(state.drafts.len(), 1);
        assert_eq!(state.drafts[0].draft, before);
        assert!(state.drafts[0].dirty);
        assert_eq!(
            state.error.as_deref(),
            Some("This tool was removed by your tool selection.")
        );
    }
}

#[test]
fn business_component_switching_preserves_draft_review_and_undo() {
    let mut state = BusinessDocuments::default();
    let draft = invoice();
    state.install(draft.clone());
    state.drafts[0].dirty = true;
    state.drafts[0].undo = Some(draft.clone());
    state.drafts[0].review = Some(draft.validate());
    for kind in DocumentKind::ALL
        .into_iter()
        .filter(|kind| *kind != DocumentKind::Invoice)
    {
        state.install(Draft::new(kind));
    }
    state.select(DocumentKind::Invoice);
    let session = state
        .drafts
        .iter()
        .find(|session| session.draft.kind() == DocumentKind::Invoice)
        .unwrap();
    assert_eq!(session.draft, draft);
    assert!(session.dirty);
    assert_eq!(session.undo, Some(draft));
    assert!(matches!(session.review, Some(Ok(_))));
    assert!(state.has_unsaved_work());
    assert_eq!(state.drafts.len(), 10);
}

#[test]
fn business_component_loading_requires_confirmation_and_cancel_preserves_work() {
    let mut state = BusinessDocuments::default();
    let original = invoice();
    state.install(original.clone());
    state.drafts[0].dirty = true;
    let mut replacement = original.clone();
    replacement.header.number = "REPLACEMENT".into();
    let (sender, receiver) = mpsc::channel();
    state.job = Some(Job {
        kind: DocumentKind::Invoice,
        receiver,
    });
    sender
        .send(Ok(Some(Event::Loaded(replacement.clone()))))
        .unwrap();
    state.tick(&egui::Context::default());
    assert_eq!(state.pending, Some(replacement));
    assert_eq!(state.drafts[0].draft, original);
    let mut harness = fixture(980.0, 760.0, false, None);
    harness.state_mut().documents = state;
    harness.run_steps(3);
    click(&mut harness, "Keep current draft");
    assert!(harness.state().documents.pending.is_none());
    assert_eq!(harness.state().documents.drafts[0].draft, original);
    assert!(harness.state().documents.has_unsaved_work());
}

#[test]
fn business_component_named_fields_edit_and_undo_through_accessibility() {
    let mut harness = fixture(980.0, 760.0, false, Some(invoice()));
    visible(&mut harness, Role::TextInput, "Number / reference");
    let field = harness.get_by_role_and_label(Role::TextInput, "Number / reference");
    assert_eq!(field.value().as_deref(), Some("TEST-001"));
    field.focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .type_text("INV-EDITED");
    harness.run_steps(4);
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "INV-EDITED"
    );
    assert!(harness.state().documents.drafts[0].dirty);
    assert_eq!(
        harness.state().documents.drafts[0]
            .undo
            .as_ref()
            .unwrap()
            .header
            .number,
        "TEST-001"
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Undo last edit")
            .accesskit_node()
            .is_disabled()
    );
    click(&mut harness, "Undo last edit");
    let pointer_restored = harness.state().documents.drafts[0].draft.header.number == "TEST-001";
    if !pointer_restored {
        eprintln!(
            "Undo pointer diagnostic: rect={:?}, undo-present={}, content={:?}",
            harness
                .get_by_role_and_label(Role::Button, "Undo last edit")
                .rect(),
            harness.state().documents.drafts[0].undo.is_some(),
            harness.ctx.content_rect()
        );
        harness
            .get_by_role_and_label(Role::Button, "Undo last edit")
            .click_accesskit();
        harness.run_steps(4);
        eprintln!(
            "Undo direct accessibility diagnostic: number={}, undo-present={}",
            harness.state().documents.drafts[0].draft.header.number,
            harness.state().documents.drafts[0].undo.is_some()
        );
    }
    assert!(
        pointer_restored,
        "Undo must work through the visible pointer target, independently of direct accessibility activation"
    );
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "TEST-001"
    );
}

fn replace_reference(harness: &mut Harness<'_, Fixture>, value: &str) {
    visible(harness, Role::TextInput, "Number / reference");
    harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .type_text(value);
    harness.run_steps(4);
}

#[test]
fn business_component_field_history_and_cursor_stay_with_each_document_kind() {
    let mut harness = fixture(980.0, 760.0, false, Some(invoice()));
    replace_reference(&mut harness, "INV-EDITED");
    let invoice_accessibility_id = harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .accesskit_node()
        .id();
    let invoice_editor_id = harness
        .ctx
        .memory(|memory| memory.focused())
        .expect("focused invoice field");
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    let cursor = egui::text_edit::TextEditState::load(&harness.ctx, invoice_editor_id)
        .unwrap()
        .cursor
        .char_range()
        .unwrap();
    let undo_before_switch = serde_json::to_value(
        egui::text_edit::TextEditState::load(&harness.ctx, invoice_editor_id)
            .unwrap()
            .undoer(),
    )
    .unwrap();

    // Existing saved documents retain their editor and undo isolation even
    // when their creation tool has been removed from the catalogue.
    harness
        .state_mut()
        .documents
        .install(Draft::new(DocumentKind::Quote));
    harness.run_steps(4);
    let quote_id = harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .accesskit_node()
        .id();
    assert_ne!(
        invoice_accessibility_id, quote_id,
        "different documents must not share text state"
    );
    replace_reference(&mut harness, "QUOTE-ONLY");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run_steps(4);
    let quote = harness
        .state()
        .documents
        .drafts
        .iter()
        .find(|session| session.draft.kind() == DocumentKind::Quote)
        .unwrap();
    assert_eq!(
        quote.draft.header.number, "",
        "quote keyboard undo must restore its own initial value"
    );

    harness.state_mut().documents.select(DocumentKind::Invoice);
    harness.run_steps(4);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Number / reference")
            .accesskit_node()
            .id(),
        invoice_accessibility_id
    );
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "INV-EDITED"
    );
    assert_eq!(
        egui::text_edit::TextEditState::load(&harness.ctx, invoice_editor_id)
            .unwrap()
            .cursor
            .char_range(),
        Some(cursor),
        "returning to a draft preserves its caret/selection"
    );
    assert_eq!(
        serde_json::to_value(
            egui::text_edit::TextEditState::load(&harness.ctx, invoice_editor_id)
                .unwrap()
                .undoer(),
        )
        .unwrap(),
        undo_before_switch,
        "switching documents preserves the complete undo/redo stack"
    );
    harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .focus();
    harness.run_steps(2);
    // egui's text Undoer includes cursor/selection snapshots, so an arrow-key
    // change can be undone before the text replacement. Exercise actual keys
    // and allow those two cursor moves, while forbidding another draft's text.
    for _ in 0..3 {
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        harness.run_steps(4);
        let number = &harness.state().documents.drafts[0].draft.header.number;
        assert!(number == "INV-EDITED" || number == "TEST-001");
        if number == "TEST-001" {
            break;
        }
    }
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "TEST-001",
        "invoice retains its own keyboard undo history"
    );
}

#[test]
fn business_component_opening_replacement_resets_text_undo_history() {
    let mut harness = fixture(980.0, 760.0, false, Some(invoice()));
    replace_reference(&mut harness, "OLD-UNSAVED-INVOICE");
    let old_id = harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .accesskit_node()
        .id();
    let mut loaded = invoice();
    loaded.header.number = "NEW-SAVED-INVOICE".into();
    // The native load confirmation was covered separately. Here its accepted
    // install path must reset widget history, not only replace model strings.
    harness.state_mut().documents.install(loaded.clone());
    harness.run_steps(4);
    let new_id = harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .accesskit_node()
        .id();
    assert_ne!(
        old_id, new_id,
        "a newly opened file gets fresh text editor state"
    );
    harness
        .get_by_role_and_label(Role::TextInput, "Number / reference")
        .focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run_steps(4);
    assert_eq!(
        harness.state().documents.drafts[0].draft,
        loaded,
        "old file content cannot be resurrected by Undo"
    );
    replace_reference(&mut harness, "NEW-EDIT");
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run_steps(4);
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "NEW-SAVED-INVOICE"
    );
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    harness.run_steps(4);
    assert_eq!(
        harness.state().documents.drafts[0].draft.header.number,
        "NEW-SAVED-INVOICE"
    );
}

#[test]
fn business_component_remove_and_undo_restore_item_contents_and_identity() {
    let mut draft = invoice();
    if let Body::Commercial(body) = &mut draft.body {
        body.items.truncate(1);
    }
    let original = draft.clone();
    let mut harness = fixture(980.0, 760.0, false, Some(draft));
    click(&mut harness, "Remove");
    let Body::Commercial(body) = &harness.state().documents.drafts[0].draft.body else {
        panic!("invoice")
    };
    assert!(body.items.is_empty());
    assert_eq!(
        harness.state().documents.drafts[0].undo.as_ref(),
        Some(&original)
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Undo last edit")
            .accesskit_node()
            .is_disabled()
    );
    click(&mut harness, "Undo last edit");
    assert_eq!(harness.state().documents.drafts[0].draft, original);
    assert!(harness.state().documents.drafts[0].dirty);
}

#[test]
fn business_component_narrow_review_and_actions_stay_inside_viewport() {
    for dark in [false, true] {
        let mut harness = fixture(420.0, 760.0, dark, Some(invoice()));
        for label in [
            "Save draft",
            "Open in Writer",
            "Export PDF",
            "Undo last edit",
        ] {
            visible(&mut harness, Role::Button, label);
        }
        let node = harness.get_by_label("Review");
        assert!(harness.ctx.content_rect().contains_rect(node.rect()));
        node.click();
        harness.run_steps(4);
        assert!(harness.state().documents.review_only);
        assert!(harness.query_by_label("Document review").is_some());
        assert!(
            harness
                .query_by_role_and_label(Role::TextInput, "Number / reference")
                .is_none()
        );
        harness.get_by_label("Edit").click();
        harness.run_steps(4);
        assert!(!harness.state().documents.review_only);
        visible(&mut harness, Role::TextInput, "Number / reference");
        assert_eq!(harness.state().documents.drafts[0].draft, invoice());
    }
}

#[test]
fn business_component_all_document_types_have_bounded_fields_and_actions() {
    for (width, height, dark) in [(1100.0, 780.0, false), (420.0, 760.0, true)] {
        let mut harness = fixture(width, height, dark, None);
        for kind in DocumentKind::ALL {
            // Existing document files remain editable for every stored kind.
            harness.state_mut().documents.install(Draft::new(kind));
            harness.run_steps(4);
            for label in ["Number / reference", "Issue date · YYYY-MM-DD"] {
                visible(&mut harness, Role::TextInput, label);
            }
            for label in [
                "All utilities",
                "Document types",
                "Open draft",
                "Save draft",
                "Open in Writer",
                "Export PDF",
            ] {
                visible(&mut harness, Role::Button, label);
            }
            assert!(!harness.state().documents.is_busy());
        }
    }
}

#[test]
#[ignore = "Explicit bounded component GPU review; no native window or file dialogs"]
fn business_component_capture_four_profiles() {
    use std::{path::PathBuf, time::Instant};
    let out = PathBuf::from(
        std::env::var_os("POLYMATH_BUSINESS_CAPTURE_DIR").expect("fresh capture directory"),
    );
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite capture evidence");
    let started = Instant::now();
    let mut captures = Vec::new();
    let mut total = 0u64;
    for (profile, width, height, dark, review) in [
        ("wide-light", 1100.0, 780.0, false, false),
        ("wide-dark", 1100.0, 780.0, true, false),
        ("narrow-light-edit", 420.0, 760.0, false, false),
        ("narrow-dark-review", 420.0, 760.0, true, true),
    ] {
        assert!(started.elapsed().as_secs() < 60, "capture deadline");
        let mut harness = fixture(width, height, dark, Some(invoice()));
        harness.state_mut().documents.review_only = review;
        harness.run_steps(4);
        assert_eq!(
            harness.state().documents.selected,
            Some(DocumentKind::Invoice)
        );
        assert_eq!(harness.ctx.theme() == egui::Theme::Dark, dark);
        assert!(harness.query_all_by_label("Invoice").next().is_some());
        if review {
            assert!(harness.query_by_label("Document review").is_some());
        }
        if width >= 820.0 || review {
            click(&mut harness, "Generate preview");
            finish_preview(&mut harness);
            assert!(harness.query_by_label("Page 1 of 1").is_some());
        }
        let image = harness.render().expect("GPU render");
        let name = format!("{profile}.png");
        let path = out.join(&name);
        image.save(&path).unwrap();
        let bytes = std::fs::metadata(&path).unwrap().len();
        total += bytes;
        assert!(total <= 8 * 1024 * 1024, "8 MiB image budget");
        captures.push(serde_json::json!({"file":name,"bytes":bytes,"requested_size":[width,height],"content_rect":format!("{:?}",harness.ctx.content_rect()),"pixels_per_point":harness.ctx.pixels_per_point(),"dark":dark,"review_only":review,"footer_geometry":footer_geometry(&harness),"review":"pending"}));
    }
    for (name, width, dark) in [
        ("library-light.png", 1100.0, false),
        ("library-narrow-dark.png", 420.0, true),
    ] {
        let mut harness = fixture(width, 780.0, dark, None);
        let path = out.join(name);
        harness
            .render()
            .expect("library GPU render")
            .save(&path)
            .unwrap();
        let bytes = std::fs::metadata(&path).unwrap().len();
        total += bytes;
        assert!(total <= 8 * 1024 * 1024, "8 MiB image budget");
        captures
            .push(serde_json::json!({"file":name,"bytes":bytes,"dark":dark,"review":"pending"}));
    }
    std::fs::write(out.join("manifest.json"), serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","scope":"Actual Business Documents component in an egui GPU harness at125%; no host navigation, installed app, system file dialogs, PDF pagination or package acceptance.","captures":captures,"bytes":total})).unwrap()).unwrap();
}

#[test]
#[ignore = "Explicit bounded synthetic PDF evidence; inspect extracted text and page geometry separately"]
fn business_component_export_ten_kinds_and_long_invoice() {
    use std::{collections::BTreeSet, path::PathBuf, time::Instant};
    let out =
        PathBuf::from(std::env::var_os("POLYMATH_BUSINESS_PDF_DIR").expect("fresh PDF directory"));
    assert!(out.is_absolute());
    std::fs::create_dir(&out).expect("never overwrite evidence");
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/business_documents.json")).unwrap();
    let mut ids = BTreeSet::new();
    let mut drafts = Vec::new();
    for case in fixtures["cases"].as_array().unwrap() {
        if case.get("expected").is_none() {
            continue;
        }
        let Ok(draft) = Draft::from_json(&serde_json::to_string(&case["draft"]).unwrap()) else {
            continue;
        };
        if draft.validate().is_ok() && ids.insert(draft.kind().id()) {
            drafts.push((
                draft.kind().id().to_string(),
                case["id"].as_str().unwrap().to_string(),
                draft,
            ));
        }
    }
    assert_eq!(drafts.len(), 10, "positive fixture for every document kind");
    let mut long = invoice();
    long.header.number = "MULTIPAGE-200".into();
    if let Body::Commercial(body) = &mut long.body {
        body.items = (1..=200)
            .map(|number| Item {
                id: number.to_string(),
                description: format!(
                    "Line {number:03}: Synthetic document verification item, kept in source order."
                ),
                quantity: "1".into(),
                unit_price: "1.00".into(),
            })
            .collect();
    }
    drafts.push((
        "invoice-200-rows".into(),
        "synthetic-200-rows-at-1.00".into(),
        long,
    ));
    let started = Instant::now();
    let mut total = 0u64;
    let mut results = Vec::new();
    for (name, fixture_id, draft) in drafts {
        assert!(started.elapsed().as_secs() < 90, "PDF evidence deadline");
        let before = draft.clone();
        let document = draft.validate().unwrap();
        let bytes = business_document_render::pdf_bytes(&document).unwrap();
        assert_eq!(draft, before, "export must not mutate source");
        total += bytes.len() as u64;
        assert!(total <= 32 * 1024 * 1024, "32 MiB PDF evidence budget");
        let filename = format!("{name}.pdf");
        std::fs::write(out.join(&filename), &bytes).unwrap();
        results.push(serde_json::json!({"id":name,"fixture_id":fixture_id,"file":filename,"bytes":bytes.len(),"strict_export":"passed","page_text_and_geometry_review":"pending"}));
    }
    std::fs::write(out.join("manifest.json"), serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic PDFs from actual core+Writer adapter. No native Save/Open panels or installed app.","status":"exported_pending_independent_review","bytes":total,"documents":results})).unwrap()).unwrap();
}
