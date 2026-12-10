//! Actual Reader Properties action rows, using tiny synthetic PDFs only.
//! Headless egui actions do not establish native input or file-picker acceptance.
use craft::ui::dialog::dialog_id;
use craft::ui::patterns::form_dialogs::HostedParamDialog;
use eframe::App;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use pdfcraft_engine::{Edit, Protection, Session};
use pdfcraft_ui_egui::{PdfCraftApp, PropsTab};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
enum Document {
    Revisions,
    Restricted,
}

/// No files are saved: mark_saved only rebases an in-memory byte sequence.
fn synthetic_pdf(kind: Document) -> Vec<u8> {
    let mut session = Session::new();
    let blank = session
        .create_blank(200.0, 300.0, 1)
        .expect("synthetic PDF");
    let id = session
        .open("Properties fixture.pdf", None, blank, None)
        .expect("open synthetic PDF");
    match kind {
        Document::Revisions => {
            for revision in 1..=12 {
                session
                    .apply(
                        id,
                        Edit::SetInfo {
                            key: "Title".into(),
                            value: format!("Revision {revision}"),
                        },
                    )
                    .expect("metadata edit");
                let bytes = session.save_bytes(id).expect("incremental bytes");
                session
                    .mark_saved(id, bytes, None)
                    .expect("in-memory rebase");
            }
            assert_eq!(session.get(id).unwrap().revision_ends().len(), 13);
        }
        Document::Restricted => {
            session
                .apply(
                    id,
                    Edit::Protect(Protection {
                        permissions_password: Some("synthetic-layout-owner".into()),
                        ..Protection::default()
                    }),
                )
                .expect("synthetic protection");
        }
    }
    let bytes = session.save_bytes(id).expect("fixture bytes");
    assert!(bytes.len() < 128 * 1024, "bounded synthetic fixture");
    bytes.as_ref().clone()
}

struct Fixture {
    reader: PdfCraftApp,
    dark: bool,
}

impl App for Fixture {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.reader.raw_input_hook(ctx, input);
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.reader.logic(ctx, frame);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        *ui.visuals_mut() = crate::ui_kit::host_visuals(self.dark);
        self.reader.ui(ui, frame);
    }
}

fn fixture(kind: Document, width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let bytes = synthetic_pdf(kind);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_context_setup(crate::home_fonts::install)
        .build_eframe(move |cc| {
            crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
            let mut reader = PdfCraftApp::new_in_host(&cc.egui_ctx, None);
            reader.host_tabs = false;
            reader.host_tools_workspace = true;
            reader.host_read_only = false;
            reader
                .open_bytes(&cc.egui_ctx, "Properties fixture.pdf", None, bytes)
                .expect("open in memory");
            reader.activate_in_host(&cc.egui_ctx);
            reader
                .set_option(&cc.egui_ctx, "theme", if dark { "dark" } else { "light" })
                .expect("theme");
            Fixture { reader, dark }
        });
    static SYSTEM_FONTS: OnceLock<Arc<egui_system_font_provider::SystemFontProvider>> =
        OnceLock::new();
    harness.ctx.add_font_provider(
        SYSTEM_FONTS
            .get_or_init(|| Arc::new(egui_system_font_provider::SystemFontProvider::new()))
            .clone(),
    );
    crate::home_fonts::add_indic_system_fallbacks(&harness.ctx);
    egui_extras::install_image_loaders(&harness.ctx);
    harness.ctx.set_zoom_factor(1.25);
    harness.run_steps(2);
    harness.set_size(egui::vec2(width, height));
    harness.set_render_cursor(false);
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .reader
        .run_command(&ctx, "file.properties");
    let tab = match kind {
        Document::Revisions => PropsTab::Advanced,
        Document::Restricted => PropsTab::Security,
    };
    harness
        .state_mut()
        .reader
        .dialogs
        .get_mut_by_id::<HostedParamDialog>(dialog_id("file.properties"))
        .expect("Properties dialog")
        .set_tab(tab.index());
    harness.run_steps(8);
    harness
}

fn button<'a>(harness: &'a Harness<'_, Fixture>, label: &'a str) -> egui_kittest::Node<'a> {
    harness
        .get_by_role_and_label(Role::Dialog, "Document Properties")
        .get_by_role_and_label(Role::Button, label)
}

/// Paint clips retain the modal body's real scroll bounds, unlike an AX rect
/// alone, which may extend beneath the fixed dialog footer.
fn painted_clip(
    harness: &Harness<'_, Fixture>,
    label: &str,
    rect: egui::Rect,
) -> Option<egui::Rect> {
    fn visit(
        shape: &egui::Shape,
        clip: egui::Rect,
        label: &str,
        rect: egui::Rect,
        found: &mut Option<egui::Rect>,
    ) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    visit(shape, clip, label, rect, found);
                }
            }
            egui::Shape::Text(text)
                if text.galley.text() == label
                    && rect.intersects(text.galley.rect.translate(text.pos.to_vec2())) =>
            {
                *found = Some(found.map_or(clip, |prior| prior.intersect(clip)));
            }
            _ => {}
        }
    }
    let mut found = None;
    for shape in &harness.output().shapes {
        visit(&shape.shape, shape.clip_rect, label, rect, &mut found);
    }
    found
}

fn reveal_button(
    harness: &mut Harness<'_, Fixture>,
    label: &str,
) -> (egui::Rect, Option<egui::Rect>, bool) {
    button(harness, label).scroll_to_me();
    let mut previous = None;
    let mut stable = 0;
    for pass in 0..32 {
        harness.run_steps(1);
        let rect = button(harness, label).rect();
        let clip = painted_clip(harness, label, rect).map(|clip| {
            clip.intersect(harness.ctx.content_rect()).intersect(
                harness
                    .get_by_role_and_label(Role::Dialog, "Document Properties")
                    .rect(),
            )
        });
        stable = if previous == Some(rect) {
            stable + 1
        } else {
            0
        };
        previous = Some(rect);
        let fits = rect.is_finite()
            && rect.width() > 0.0
            && rect.height() > 0.0
            && clip.is_some_and(|clip| clip.expand(0.5).contains_rect(rect));
        if fits && stable >= 2 {
            return (rect, clip, true);
        }
        // A changed dialog measurement can invalidate an early reveal target.
        // Retry once after settling; never move the widget or loosen its bounds.
        if pass == 15 {
            button(harness, label).scroll_to_me();
        }
    }
    let rect = button(harness, label).rect();
    (rect, painted_clip(harness, label, rect), false)
}

fn reachable_button(harness: &mut Harness<'_, Fixture>, label: &str) -> egui::Rect {
    let (rect, clip, fits) = reveal_button(harness, label);
    let viewport = harness.ctx.content_rect();
    assert!(
        fits,
        "{label} must fit its actual painted modal clip after bounded scrolling/settling: rect={rect:?}, clip={clip:?}, viewport={viewport:?}"
    );
    rect
}

#[test]
fn twelve_revision_actions_are_reachable_and_open_the_requested_revision() {
    for (width, height, dark) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(Document::Revisions, width, height, dark);
        let (_, original) = harness.state().reader.active_ids().unwrap();
        let original_bytes = harness
            .state()
            .reader
            .session
            .get(original)
            .unwrap()
            .bytes
            .clone();
        for revision in (1..=12).rev() {
            reachable_button(&mut harness, &format!("View revision {revision}"));
        }
        button(&harness, "View revision 1").click();
        harness.run_steps(8);
        let (_, opened) = harness.state().reader.active_ids().unwrap();
        assert_ne!(opened, original, "View revision opens a separate document");
        let old = harness.state().reader.session.get(opened).unwrap();
        assert!(old.name.contains("revision 1"));
        assert!(
            old.info.title.is_none(),
            "oldest revision predates the synthetic titles"
        );
        let source = harness.state().reader.session.get(original).unwrap();
        assert_eq!(source.bytes.as_slice(), original_bytes.as_slice());
        assert_eq!(source.info.title.as_deref(), Some("Revision 12"));
        assert!(!source.dirty);
    }
}

#[test]
fn restricted_security_actions_are_reachable_without_changing_protection() {
    for (width, height, dark) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(Document::Restricted, width, height, dark);
        let (_, id) = harness.state().reader.active_ids().unwrap();
        let before = harness.state().reader.session.get(id).unwrap();
        assert!(before.can_unlock());
        assert!(!before.allows_security_change());
        let generation = before.edit_generation();
        for label in [
            "Unlock…",
            "Change settings…",
            "Remove security",
            "Cancel",
            "OK",
        ] {
            reachable_button(&mut harness, label);
        }
        button(&harness, "Cancel").click();
        harness.run_steps(4);
        let after = harness.state().reader.session.get(id).unwrap();
        assert_eq!(after.edit_generation(), generation);
        assert!(after.can_unlock());
        assert!(!after.allows_security_change());
        assert!(!after.dirty);
    }
}

fn assert_painted_button(harness: &Harness<'_, Fixture>, label: &str) {
    let rect = button(harness, label).rect();
    let clip = painted_clip(harness, label, rect).map(|clip| {
        clip.intersect(harness.ctx.content_rect()).intersect(
            harness
                .get_by_role_and_label(Role::Dialog, "Document Properties")
                .rect(),
        )
    });
    assert!(
        clip.is_some_and(|clip| clip.expand(0.5).contains_rect(rect)),
        "{label} must be fully painted: rect={rect:?}, clip={clip:?}"
    );
}

#[test]
fn narrow_revision_actions_are_reachable_by_pointer_wheel() {
    let mut harness = fixture(Document::Revisions, 360.0, 640.0, true);
    let label = "View revision 1";
    for _ in 0..12 {
        let rect = button(&harness, label).rect();
        if painted_clip(&harness, label, rect).is_some_and(|clip| {
            clip.intersect(harness.ctx.content_rect())
                .expand(0.5)
                .contains_rect(rect)
        }) {
            break;
        }
        let modal = harness
            .get_by_role_and_label(Role::Dialog, "Document Properties")
            .rect();
        harness.input_mut().events.extend([
            egui::Event::PointerMoved(modal.center()),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -100.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        harness.run_steps(5);
    }
    assert_painted_button(&harness, label);
}

#[test]
fn narrow_revision_actions_reveal_on_keyboard_focus() {
    let mut harness = fixture(Document::Revisions, 360.0, 640.0, true);
    button(&harness, "View revision 1").focus();
    harness.run_steps(16);
    assert!(button(&harness, "View revision 1").is_focused());
    assert_painted_button(&harness, "View revision 1");
}

#[test]
#[ignore = "Explicit bounded headless GPU capture; inspect PNGs before visual acceptance"]
fn render_properties_revision_and_security_actions() {
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};
    fn hash(path: &Path) -> String {
        let output = std::process::Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
            .expect("local hash");
        assert!(output.status.success());
        let value = String::from_utf8(output.stdout).unwrap();
        let value = value.split_whitespace().next().expect("hash");
        assert_eq!(value.len(), 64);
        value.to_owned()
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = std::env::var_os("POLYMATH_PDF_PROPERTIES_CAPTURE_DIR")
        .map(PathBuf::from)
        .expect("set a fresh absolute capture directory");
    assert!(output.is_absolute());
    std::fs::create_dir_all(output.parent().expect("parent")).unwrap();
    std::fs::create_dir(&output).expect("fresh directory; preserve earlier evidence");
    let started = Instant::now();
    let mut captures = Vec::new();
    let mut total_bytes = 0u64;
    for (profile, width, height, dark) in [
        ("desktop-light", 960.0, 760.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        for (document, anchor, label) in [
            (Document::Revisions, "revisions", "View revision 1"),
            (Document::Restricted, "security", "Remove security"),
        ] {
            assert!(started.elapsed() < Duration::from_secs(90));
            let mut harness = fixture(document, width, height, dark);
            let (rect, clip, fits) = reveal_button(&mut harness, label);
            let image = harness.render().expect("headless GPU render");
            let path = output.join(format!("{profile}-{anchor}.png"));
            image.save(&path).expect("PNG");
            let bytes = std::fs::metadata(&path).unwrap().len();
            total_bytes += bytes;
            assert!(total_bytes <= 12 * 1024 * 1024, "four-PNG budget");
            let viewport = harness.ctx.content_rect();
            captures.push(serde_json::json!({
                "profile":profile,"anchor":anchor,"label":label,"path":path,"sha256":hash(&path),"bytes":bytes,
                "width":image.width(),"height":image.height(),
                "control_rect":{"min":[rect.min.x,rect.min.y],"max":[rect.max.x,rect.max.y]},
                "paint_clip":clip.map(|clip| serde_json::json!({"min":[clip.min.x,clip.min.y],"max":[clip.max.x,clip.max.y]})),
                "fully_visible_after_settling":fits,
                "viewport":{"min":[viewport.min.x,viewport.min.y],"max":[viewport.max.x,viewport.max.y]},
                "zoom_factor":harness.ctx.zoom_factor(),"pixels_per_point":harness.ctx.pixels_per_point()
            }));
        }
    }
    let failures = captures
        .iter()
        .filter(|row| row["fully_visible_after_settling"] != true)
        .count();
    let receipt = serde_json::json!({
        "status":if failures == 0 { "rendered_pending_review" } else { "rendered_with_bounds_failures" },
        "geometry_failures":failures,
        "scope":"Four actual Reader Properties dialog anchors over synthetic PDFs; headless egui/WGPU only, no native window input or file export",
        "captures":captures,"total_png_bytes":total_bytes,
        "source_sha256":{
            "reader_properties":hash(&root.join("../reader/crates/ui-egui/src/dialogs/properties.rs")),
            "harness":hash(&root.join("src/pdf_properties_layout_tests.rs"))
        }
    });
    std::fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}
