//! Actual Watermark/Background page-range controls over a synthetic PDF.
//! Headless egui and optional GPU checks only; no native window or document writes.
use craft::pages::ui::PageRangeOptions;
use craft::pages::{PageRange, PageScope, Subset};
use craft::ui::dialog::dialog_id;
use craft::ui::patterns::form_dialogs::{FieldValue, HostedParamDialog};
use eframe::App;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use pdfcraft_ui_egui::PdfCraftApp;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
enum Kind {
    Watermark,
    Background,
}
impl Kind {
    fn command(self) -> &'static str {
        match self {
            Self::Watermark => "edit.watermark",
            Self::Background => "edit.background",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::Watermark => "marks.watermark",
            Self::Background => "marks.background",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Watermark => "Add Watermark",
            Self::Background => "Add Background",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Watermark => "watermark",
            Self::Background => "background",
        }
    }
}
struct Fixture {
    reader: PdfCraftApp,
    kind: Kind,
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
fn fixture(kind: Kind, width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_context_setup(crate::home_fonts::install)
        .build_eframe(move |cc| {
            crate::services::install_runtime(&cc.egui_ctx).expect("runtime");
            let mut reader = PdfCraftApp::new_in_host(&cc.egui_ctx, None);
            reader.host_tabs = false;
            reader.host_tools_workspace = true;
            reader.host_read_only = false;
            let bytes = reader
                .session
                .create_blank(200.0, 300.0, 4)
                .expect("synthetic PDF");
            reader
                .open_bytes(
                    &cc.egui_ctx,
                    "Page range fixture.pdf",
                    None,
                    bytes.as_ref().clone(),
                )
                .expect("memory PDF");
            reader.activate_in_host(&cc.egui_ctx);
            reader
                .set_option(&cc.egui_ctx, "theme", if dark { "dark" } else { "light" })
                .unwrap();
            Fixture { reader, kind, dark }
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
    harness.state_mut().reader.run_command(&ctx, kind.command());
    let dialog = harness
        .state_mut()
        .reader
        .dialogs
        .get_mut_by_id::<HostedParamDialog>(dialog_id(kind.key()))
        .expect("marks dialog");
    dialog.set_field(
        "range",
        PageRangeOptions::field_value(&PageRange {
            scope: PageScope::Range,
            from: 2,
            to: Some(4),
            subset: Subset::All,
        }),
    );
    if matches!(kind, Kind::Watermark) {
        dialog.set_field("wm.text", FieldValue::Text("LAYOUT TEST".into()));
    }
    harness.run_steps(8);
    harness
}
fn control<'a>(
    harness: &'a Harness<'_, Fixture>,
    role: Role,
    label: &'a str,
) -> egui_kittest::Node<'a> {
    harness
        .get_by_role_and_label(Role::Dialog, harness.state().kind.title())
        .get_by_role_and_label(role, label)
}
fn rectangle(rect: egui::Rect) -> Value {
    json!({"min":[rect.min.x,rect.min.y],"max":[rect.max.x,rect.max.y]})
}

/// Check the field's actual painted text, not its AX bounds alone: a numeric
/// input's internal text clip is intentionally smaller than the full spinbox.
fn geometry(harness: &Harness<'_, Fixture>, role: Role, label: &str) -> Value {
    fn visit(shape: &egui::Shape, clip: egui::Rect, rect: egui::Rect, painted: &mut Vec<Value>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    visit(shape, clip, rect, painted);
                }
            }
            egui::Shape::Text(text) => {
                let bounds = text.galley.rect.translate(text.pos.to_vec2());
                if rect.contains(bounds.center()) && !text.galley.text().is_empty() {
                    painted.push(json!({"text":text.galley.text(),"bounds":rectangle(bounds),"clip":rectangle(clip),
                        "fully_painted":clip.expand(0.5).contains_rect(bounds)}));
                }
            }
            _ => {}
        }
    }
    let rect = control(harness, role, label).rect();
    let modal = harness
        .get_by_role_and_label(Role::Dialog, harness.state().kind.title())
        .rect();
    let viewport = harness.ctx.content_rect();
    let mut painted = Vec::new();
    for shape in &harness.output().shapes {
        visit(
            &shape.shape,
            shape.clip_rect.intersect(viewport),
            rect,
            &mut painted,
        );
    }
    let fits = rect.is_finite()
        && rect.width() > 0.0
        && rect.height() > 0.0
        && viewport.intersect(modal).expand(0.5).contains_rect(rect)
        && !painted.is_empty()
        && painted.iter().all(|text| text["fully_painted"] == true);
    json!({"label":label,"rect":rectangle(rect),"modal":rectangle(modal),"viewport":rectangle(viewport),"painted_text":painted,"fits":fits})
}
fn reveal(harness: &mut Harness<'_, Fixture>, role: Role, label: &str) -> Value {
    control(harness, role, label).scroll_to_me();
    let mut last = None;
    let mut stable = 0;
    for pass in 0..32 {
        harness.run_steps(1);
        let rect = control(harness, role, label).rect();
        stable = if last == Some(rect) { stable + 1 } else { 0 };
        last = Some(rect);
        let evidence = geometry(harness, role, label);
        if stable >= 2 && evidence["fits"] == true {
            return evidence;
        }
        if pass == 15 {
            control(harness, role, label).scroll_to_me();
        }
    }
    geometry(harness, role, label)
}
fn exercise(kind: Kind) {
    for (width, height, dark) in [(960.0, 760.0, false), (360.0, 640.0, true)] {
        let mut harness = fixture(kind, width, height, dark);
        let (_, id) = harness.state().reader.active_ids().unwrap();
        let generation = harness
            .state()
            .reader
            .session
            .get(id)
            .unwrap()
            .edit_generation();
        let mut checks = Vec::new();
        for (role, label) in [
            (Role::SpinButton, "Pages from"),
            (Role::SpinButton, "to"),
            (Role::ComboBox, "Subset"),
            (Role::Button, "Cancel"),
            (Role::Button, "OK"),
        ] {
            checks.push(reveal(&mut harness, role, label));
        }
        assert!(
            checks.iter().all(|check| check["fits"] == true),
            "{}: {}",
            kind.name(),
            serde_json::to_string_pretty(&checks).unwrap()
        );
        let evidence = reveal(&mut harness, Role::ComboBox, "Subset");
        assert_eq!(evidence["fits"], true);
        control(&harness, Role::ComboBox, "Subset").click();
        harness.run_steps(3);
        harness.get_by_label("Odd pages only").click();
        harness.run_steps(4);
        let fields = harness
            .state()
            .reader
            .dialogs
            .get_by_id::<HostedParamDialog>(dialog_id(kind.key()))
            .unwrap()
            .fields();
        let range = PageRangeOptions::value(fields, "range").unwrap();
        assert_eq!(range.scope, PageScope::Range);
        assert_eq!(range.from, 2);
        assert_eq!(range.to, Some(4));
        assert_eq!(range.subset, Subset::Odd);
        assert_eq!(range.pages(4, 0, &[]), vec![2]);
        reveal(&mut harness, Role::Button, "Cancel");
        control(&harness, Role::Button, "Cancel").click();
        harness.run_steps(4);
        let doc = harness.state().reader.session.get(id).unwrap();
        assert_eq!(doc.edit_generation(), generation);
        assert!(!doc.dirty);
    }
}
#[test]
fn watermark_page_range_fits_and_subset_preserves_range() {
    exercise(Kind::Watermark);
}
#[test]
fn background_page_range_fits_and_subset_preserves_range() {
    exercise(Kind::Background);
}

#[test]
#[ignore = "Bounded headless GPU diagnostic; inspect images before visual acceptance"]
fn render_watermark_and_background_range_diagnostics() {
    use std::path::{Path, PathBuf};
    fn hash(path: &Path) -> String {
        let result = std::process::Command::new("/usr/bin/shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
            .unwrap();
        assert!(result.status.success());
        String::from_utf8(result.stdout)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned()
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::var_os("POLYMATH_PDF_WATERMARK_CAPTURE_DIR")
        .map(PathBuf::from)
        .expect("fresh absolute output directory");
    assert!(out.is_absolute());
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::create_dir(&out).expect("preserve prior captures");
    let started = std::time::Instant::now();
    let mut captures = Vec::new();
    let mut bytes = 0u64;
    for (profile, width, height, dark) in [
        ("desktop-light", 960.0, 760.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        for kind in [Kind::Watermark, Kind::Background] {
            assert!(started.elapsed() < std::time::Duration::from_secs(90));
            let mut harness = fixture(kind, width, height, dark);
            let geometry = reveal(&mut harness, Role::ComboBox, "Subset");
            let image = harness.render().expect("headless GPU render");
            let path = out.join(format!("{profile}-{}.png", kind.name()));
            image.save(&path).unwrap();
            let size = std::fs::metadata(&path).unwrap().len();
            bytes += size;
            assert!(bytes <= 12 * 1024 * 1024);
            captures.push(json!({"profile":profile,"dialog":kind.name(),"geometry":geometry,"path":path,"sha256":hash(&path),"bytes":size,
                "width":image.width(),"height":image.height(),"zoom_factor":harness.ctx.zoom_factor(),"pixels_per_point":harness.ctx.pixels_per_point()}));
        }
    }
    let failures = captures
        .iter()
        .filter(|capture| capture["geometry"]["fits"] != true)
        .count();
    let receipt = json!({"status":if failures==0 {"rendered_pending_review"} else {"rendered_with_bounds_failures"},"geometry_failures":failures,
        "scope":"Synthetic Reader Watermark/Background page-range controls; headless egui/WGPU only, no native input or PDF export",
        "captures":captures,"total_png_bytes":bytes,"source_sha256":{"marks":hash(&root.join("../reader/crates/ui-egui/src/dialogs/marks_ui.rs")),"harness":hash(&root.join("src/pdf_watermark_layout_tests.rs"))}});
    std::fs::write(
        out.join("manifest.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}
