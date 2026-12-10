//! Headless Reader dialog regression; only a contributor-original in-memory PDF.
//! Accessibility actions are egui actions, not native macOS input. GPU captures
//! are opt-in and do not establish native dialog or file-picker acceptance.
use craft::ui::dialog::dialog_id;
use craft::ui::patterns::form_dialogs::HostedParamDialog;
use eframe::App;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};

const BOXES: [&str; 6] = [
    "Left Header Text",
    "Center Header Text",
    "Right Header Text",
    "Left Footer Text",
    "Center Footer Text",
    "Right Footer Text",
];
const ACTIONS: [&str; 4] = ["Insert Page Number", "Insert Date", "Cancel", "OK"];

struct Fixture {
    reader: pdfcraft_ui_egui::PdfCraftApp,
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

fn fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_context_setup(crate::home_fonts::install)
        .build_eframe(move |cc| {
            crate::services::install_runtime(&cc.egui_ctx).expect("test runtime");
            let mut reader = pdfcraft_ui_egui::PdfCraftApp::new_in_host(&cc.egui_ctx, None);
            reader.host_tabs = false;
            reader.host_tools_workspace = true;
            reader.host_read_only = false;
            let bytes = reader
                .session
                .create_blank(200.0, 300.0, 2)
                .expect("synthetic PDF");
            reader
                .open_bytes(
                    &cc.egui_ctx,
                    "Dialog layout fixture.pdf",
                    None,
                    bytes.as_ref().clone(),
                )
                .expect("in-memory PDF");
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
    // Match existing capture harnesses: dimensions are logical content points
    // after setting app scale; the receipt records the actual viewport and PPP.
    harness.set_size(egui::vec2(width, height));
    harness.set_render_cursor(false);
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .reader
        .run_command(&ctx, "edit.header_footer");
    harness.run_steps(8);
    harness
}

fn dialog<'a>(harness: &'a Harness<'_, Fixture>) -> &'a HostedParamDialog {
    harness
        .state()
        .reader
        .dialogs
        .get_by_id(dialog_id("marks.header_footer"))
        .expect("Header/Footer dialog open")
}

fn rectangle(rect: egui::Rect) -> Value {
    json!({"min":[rect.min.x,rect.min.y],"max":[rect.max.x,rect.max.y]})
}

fn control_geometry(harness: &Harness<'_, Fixture>, role: Role, label: &str) -> Value {
    let node = harness.get_by_role_and_label(role, label);
    let rect = node.rect();
    let viewport = harness.ctx.content_rect();
    json!({"label":label,"rect":rectangle(rect),"viewport":rectangle(viewport),
        "fully_in_viewport":rect.is_finite() && rect.width()>0.0 && rect.height()>0.0 && viewport.expand(0.5).contains_rect(rect)})
}

fn reachable(harness: &mut Harness<'_, Fixture>, role: Role, label: &str) -> Value {
    harness.get_by_role_and_label(role, label).scroll_to_me();
    harness.run_steps(4);
    control_geometry(harness, role, label)
}

fn assert_form_reachable(width: f32, height: f32, dark: bool) {
    let mut harness = fixture(width, height, dark);
    let mut geometry = Vec::new();
    for label in BOXES {
        geometry.push(reachable(&mut harness, Role::MultilineTextInput, label));
    }
    for label in ACTIONS {
        geometry.push(reachable(&mut harness, Role::Button, label));
    }
    assert!(
        geometry.iter().all(|row| row["fully_in_viewport"] == true),
        "Every field and action must fit after vertical scrolling: {}",
        serde_json::to_string_pretty(&geometry).unwrap()
    );
}

#[test]
fn header_footer_desktop_fields_and_actions_fit_at_125_percent() {
    assert_form_reachable(960.0, 760.0, false);
}

#[test]
fn header_footer_narrow_fields_and_actions_fit_at_125_percent() {
    assert_form_reachable(360.0, 640.0, true);
}

#[test]
fn resizing_header_footer_preserves_all_drafts_and_the_insertion_target() {
    let mut harness = fixture(1200.0, 800.0, false);
    for (index, label) in BOXES.into_iter().enumerate() {
        reachable(&mut harness, Role::MultilineTextInput, label);
        harness
            .get_by_role_and_label(Role::MultilineTextInput, label)
            .focus();
        harness.run_steps(2);
        harness
            .get_by_role_and_label(Role::MultilineTextInput, label)
            .type_text(&format!("Draft {index}"));
        harness.run_steps(3);
    }
    let target = 2;
    reachable(&mut harness, Role::MultilineTextInput, BOXES[target]);
    harness
        .get_by_role_and_label(Role::MultilineTextInput, BOXES[target])
        .focus();
    harness.run_steps(3);
    let focus = harness.ctx.memory(|memory| memory.focused());
    assert!(focus.is_some(), "the selected editor has keyboard focus");
    for size in [egui::vec2(360.0, 640.0), egui::vec2(1200.0, 800.0)] {
        harness.set_size(size);
        harness.run_steps(5);
        assert_eq!(
            dialog(&harness).fields().int("hf.focused"),
            Some(target as i64),
            "resize must retain the insertion target"
        );
        assert_eq!(
            harness.ctx.memory(|memory| memory.focused()),
            focus,
            "responsive columns must not replace the focused editor identity"
        );
        for index in 0..6 {
            assert_eq!(
                dialog(&harness).fields().text(&format!("hf.text.{index}")),
                Some(format!("Draft {index}").as_str()),
                "resize must preserve every draft"
            );
        }
    }
    reachable(&mut harness, Role::Button, "Insert Page Number");
    harness
        .get_by_role_and_label(Role::Button, "Insert Page Number")
        .click();
    harness.run_steps(4);
    for index in 0..6 {
        let prefix = format!("Draft {index}");
        let current = dialog(&harness)
            .fields()
            .text(&format!("hf.text.{index}"))
            .unwrap_or_default();
        if index == target {
            assert!(current.starts_with(&prefix) && current.len() > prefix.len());
        } else {
            assert_eq!(current, prefix);
        }
    }
}

#[test]
fn insertion_follows_each_focused_box_and_cancel_preserves_the_pdf() {
    let mut harness = fixture(960.0, 760.0, false);
    let (_, id) = harness.state().reader.active_ids().expect("active PDF");
    let before = harness.state().reader.session.get(id).expect("PDF");
    let generation = before.edit_generation();
    let dirty = before.dirty;
    for (index, label) in BOXES.into_iter().enumerate() {
        reachable(&mut harness, Role::MultilineTextInput, label);
        harness
            .get_by_role_and_label(Role::MultilineTextInput, label)
            .focus();
        harness.run_steps(3);
        assert_eq!(
            dialog(&harness).fields().int("hf.focused"),
            Some(index as i64),
            "{label}: insertion focus"
        );
        let before: Vec<String> = (0..6)
            .map(|k| {
                dialog(&harness)
                    .fields()
                    .text(&format!("hf.text.{k}"))
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        for action in ["Insert Page Number", "Insert Date"] {
            let key = format!("hf.text.{index}");
            let previous = dialog(&harness)
                .fields()
                .text(&key)
                .unwrap_or_default()
                .to_owned();
            reachable(&mut harness, Role::Button, action);
            harness.get_by_role_and_label(Role::Button, action).click();
            harness.run_steps(4);
            let current = dialog(&harness).fields().text(&key).unwrap_or_default();
            assert!(
                current.starts_with(&previous) && current.len() > previous.len(),
                "{label}: {action} must append its own token to the selected box"
            );
        }
        for (k, prior) in before.iter().enumerate() {
            let current = dialog(&harness)
                .fields()
                .text(&format!("hf.text.{k}"))
                .unwrap_or_default();
            if k == index {
                assert!(
                    current.starts_with(prior) && current.len() > prior.len(),
                    "{label}: inserted tokens"
                );
            } else {
                assert_eq!(current, prior, "{label}: another box must not change");
            }
        }
    }
    reachable(&mut harness, Role::Button, "Cancel");
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    harness.run_steps(4);
    assert!(
        harness
            .state()
            .reader
            .dialogs
            .get_by_id::<HostedParamDialog>(dialog_id("marks.header_footer"))
            .is_none()
    );
    let after = harness.state().reader.session.get(id).expect("same PDF");
    assert_eq!(after.edit_generation(), generation);
    assert_eq!(after.dirty, dirty);
    assert!(after.path.is_none(), "no fixture is written to disk");
}

#[test]
#[ignore = "Explicit bounded GPU diagnostic; inspect images before visual acceptance"]
fn render_header_footer_desktop_and_narrow_diagnostics() {
    use std::path::PathBuf;
    let output = std::env::var_os("POLYMATH_PDF_DIALOG_CAPTURE_DIR")
        .map(PathBuf::from)
        .expect("set a fresh absolute capture directory");
    assert!(output.is_absolute());
    std::fs::create_dir_all(output.parent().expect("capture parent")).unwrap();
    std::fs::create_dir(&output).expect("fresh directory, preserving previous evidence");
    let started = std::time::Instant::now();
    let mut captures = Vec::new();
    let mut bytes = 0;
    for (profile, width, height, dark) in [
        ("desktop-light", 960.0, 760.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        let mut harness = fixture(width, height, dark);
        for (anchor, role, label) in [
            ("header-left", Role::MultilineTextInput, BOXES[0]),
            ("header-right", Role::MultilineTextInput, BOXES[2]),
            ("footer-right", Role::MultilineTextInput, BOXES[5]),
            ("actions", Role::Button, "OK"),
        ] {
            assert!(started.elapsed() < std::time::Duration::from_secs(90));
            let geometry = reachable(&mut harness, role, label);
            let image = harness.render().expect("headless GPU render");
            let path = output.join(format!("{profile}-{anchor}.png"));
            image.save(&path).expect("PNG");
            let size = std::fs::metadata(&path).unwrap().len();
            bytes += size;
            assert!(bytes <= 12 * 1024 * 1024, "eight-PNG budget");
            let hash = std::process::Command::new("/usr/bin/shasum")
                .args(["-a", "256"])
                .arg(&path)
                .output()
                .expect("local hash");
            assert!(hash.status.success());
            let hash = String::from_utf8(hash.stdout)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .to_owned();
            captures.push(json!({"profile":profile,"anchor":anchor,"path":path,"sha256":hash,"bytes":size,
                "width":image.width(),"height":image.height(),"geometry":geometry,
                "zoom_factor":harness.ctx.zoom_factor(),"pixels_per_point":harness.ctx.pixels_per_point()}));
        }
    }
    std::fs::write(output.join("manifest.json"), serde_json::to_vec_pretty(&json!({
        "status":"diagnostic_capture_pending_review","scope":"Synthetic Reader Header/Footer dialog; headless GPU and egui actions only; no native input, no file exports",
        "captures":captures,"total_png_bytes":bytes
    })).unwrap()).unwrap();
}
