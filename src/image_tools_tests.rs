//! File-only synthetic fixtures and egui checks; no native dialogs or user files.
use super::*;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::time::{Duration, Instant};

struct Fixture {
    tools: ImageTools,
    dark: bool,
    mobile: bool,
}
impl eframe::App for Fixture {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.tools.tick(ctx);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.tools.show(ui, frame, self.dark, self.mobile);
    }
}
fn fixture(width: f32, height: f32, dark: bool) -> Harness<'static, Fixture> {
    let mut h = Harness::builder()
        .with_size(vec2(width, height))
        .build_eframe(move |_| Fixture {
            tools: ImageTools::default(),
            dark,
            mobile: width < 600.0,
        });
    h.ctx.set_visuals(ui_kit::host_visuals(dark));
    egui_extras::install_image_loaders(&h.ctx);
    crate::home_fonts::add_indic_system_fallbacks(&h.ctx);
    h.run_steps(3);
    h
}
fn finish(h: &mut Harness<'_, Fixture>) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while h.state().tools.is_busy() {
        assert!(Instant::now() < deadline, "Image worker timed out");
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(2));
    }
    h.run_steps(3);
}
struct Files(PathBuf);
impl Files {
    fn new() -> Self {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let path = std::env::temp_dir().join(format!(
            "polymath-image-tools-ui-{:x}",
            u64::from_ne_bytes(nonce)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn source(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        let mut image = image::RgbaImage::new(12, 8);
        for (x, y, p) in image.enumerate_pixels_mut() {
            *p = image::Rgba([x as u8 * 20, y as u8 * 30, 60, if x < 3 { 0 } else { 255 }]);
        }
        image.save(&path).unwrap();
        path
    }
    fn spatial_source(&self) -> PathBuf {
        let path = self.0.join("synthetic-spatial-alpha.png");
        let mut image = image::RgbaImage::new(128, 96);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let color = if x.abs_diff(64).pow(2) + y.abs_diff(48).pow(2) < 25 * 25 {
                [236, 156, 48]
            } else if (x / 16 + y / 16) % 2 == 0 {
                [34, 117, 138]
            } else {
                [222, 230, 234]
            };
            let alpha = if x < 8 {
                0
            } else if x < 24 {
                128
            } else {
                255
            };
            *pixel = image::Rgba([color[0], color[1], color[2], alpha]);
        }
        image.save(&path).unwrap();
        path
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn all_thirty_two_image_forms_keep_actions_reachable_and_preserve_sources() {
    let ids: std::collections::BTreeSet<_> = PRESETS.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 32);
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        for preset in PRESETS {
            h.state_mut().tools = ImageTools::default();
            h.state_mut().tools.select(preset.id).unwrap();
            h.state_mut()
                .tools
                .add_paths(vec![PathBuf::from("synthetic.png")])
                .unwrap();
            h.run_steps(3);
            for label in [
                "All image tools",
                "Add images…",
                if matches!(preset.kind, Kind::Metadata | Kind::Dimensions) {
                    "Inspect image"
                } else {
                    "Preview changes"
                },
            ] {
                h.get_by_role_and_label(Role::Button, label).scroll_to_me();
                h.run_steps(4);
                let rect = h.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    h.ctx.content_rect().expand(0.5).contains_rect(rect),
                    "{} {label}: {rect:?}",
                    preset.id
                );
            }
            assert_eq!(
                h.state().tools.queue[0].path,
                PathBuf::from("synthetic.png")
            );
            assert!(!h.state().tools.is_busy());
        }
    }
}
#[test]
fn library_cards_filter_and_open_without_losing_queue_or_dimension_drafts() {
    for (width, height, dark) in [(1100.0, 780.0, false), (360.0, 640.0, true)] {
        let mut h = fixture(width, height, dark);
        h.state_mut().tools.width = 640;
        h.state_mut().tools.height = 480;
        h.state_mut()
            .tools
            .add_paths(vec![PathBuf::from("keep.png")])
            .unwrap();
        h.get_by_role_and_label(Role::Button, "Transform").click();
        h.run_steps(3);
        assert_eq!(h.state().tools.library_group, "Transform");
        assert!(
            h.query_by_role_and_label(Role::Button, "JPEG to PNG")
                .is_none()
        );
        h.state_mut().tools.query = "not-a-real-task".into();
        h.run_steps(3);
        assert!(h.query_by_label("No image tools found").is_some());
        h.get_by_role_and_label(Role::Button, "Clear filters")
            .click();
        h.run_steps(3);
        h.state_mut().tools.query = "jpeg png".into();
        h.run_steps(3);
        let card = h.get_by_role_and_label(Role::Button, "JPEG to PNG");
        card.scroll_to_me();
        h.run_steps(4);
        let card = h.get_by_role_and_label(Role::Button, "JPEG to PNG");
        assert!(
            card.rect().height() >= 70.0,
            "The whole card must be the button"
        );
        card.click();
        h.run_steps(3);
        assert_eq!(PRESETS[h.state().tools.selected.unwrap()].id, "jpg-to-png");
        assert_eq!(h.state().tools.queue[0].path, PathBuf::from("keep.png"));
        assert_eq!((h.state().tools.width, h.state().tools.height), (640, 480));
        assert!(!h.state().tools.is_busy());
    }
}

#[test]
fn metadata_summary_uses_recorded_fields_and_exact_report_remains_read_only() {
    let files = Files::new();
    let mut h = fixture(1100.0, 780.0, false);
    h.state_mut().tools.select("image-metadata").unwrap();
    h.state_mut()
        .tools
        .add_paths(vec![files.source("metadata.png")])
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    h.state_mut()
        .tools
        .preview
        .as_mut()
        .unwrap()
        .metadata
        .details = serde_json::json!({
        "model":"Synthetic camera", "iso":200, "title":"Synthetic title", "gps":null
    });
    let expected = metadata_json(&h.state().tools.preview.as_ref().unwrap().metadata, false);
    let sections = presentation::metadata_sections(&expected);
    let capture = &sections
        .iter()
        .find(|(name, _)| *name == "Capture")
        .unwrap()
        .1;
    assert!(capture.contains(&("Camera model", "Synthetic camera".into())));
    assert!(capture.contains(&("ISO", "200".into())));
    assert!(!sections.iter().any(|(name, _)| *name == "Location"));
    h.run_steps(3);
    h.get_by_label("Full metadata report").scroll_to_me();
    h.run_steps(4);
    h.get_by_label("Full metadata report").click();
    h.run_steps(4);
    let report = h.get_by_role_and_label(Role::MultilineTextInput, "Metadata report");
    assert_eq!(
        report.value().as_deref(),
        Some(serde_json::to_string_pretty(&expected).unwrap().as_str())
    );
    assert!(report.accesskit_node().data().is_read_only());
}

#[test]
fn single_image_queue_is_compact_and_preview_selectors_switch_without_reprocessing() {
    let files = Files::new();
    let mut h = fixture(360.0, 640.0, true);
    h.state_mut().tools.select("image-resize").unwrap();
    h.state_mut()
        .tools
        .add_paths(vec![files.source("preview.png")])
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    assert!(h.query_by_role_and_label(Role::Button, "Move up").is_none());
    assert!(
        h.query_by_role_and_label(Role::Button, "Move down")
            .is_none()
    );
    assert!(
        h.query_by_role_and_label(Role::Button, "Clear queue")
            .is_none()
    );
    assert!(h.state().tools.preview_view == PreviewView::Result);
    assert!(h.query_by_label("Result preview").is_some());
    assert!(h.query_by_label("Original preview").is_none());
    for (label, view) in [
        ("Original", PreviewView::Original),
        ("Compare", PreviewView::Compare),
        ("Result", PreviewView::Result),
    ] {
        h.get_by_role_and_label(Role::Button, label).scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, label).click();
        h.run_steps(3);
        assert!(h.state().tools.preview_view == view);
        assert!(!h.state().tools.is_busy());
        assert!(h.state().tools.preview.as_ref().unwrap().after.is_some());
    }
    h.state_mut().tools.select("image-crop").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"width":6,"height":4}))
        .unwrap();
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    assert!(h.state().tools.preview_view == PreviewView::Original);
    h.get_by_role_and_label(Role::Button, "Result")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Button, "Result").click();
    h.run_steps(3);
    assert!(h.query_by_label("Original preview").is_none());
    assert!(h.query_by_label("Result preview").is_some());
}

#[test]
fn effect_sliders_are_keyboard_adjustable_and_independent_drafts_survive_switches() {
    let files = Files::new();
    let mut h = fixture(360.0, 640.0, true);
    h.state_mut().tools.select("threshold-image").unwrap();
    h.state_mut()
        .tools
        .add_paths(vec![files.source("effects.png")])
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    h.get_by_role_and_label(Role::Slider, "Brightness cutoff (0–255)")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Slider, "Brightness cutoff (0–255)")
        .focus();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert!(h.state().tools.threshold_cutoff > 128);
    assert!(
        h.state().tools.preview.as_ref().unwrap().after.is_none(),
        "Changed controls must invalidate the old result"
    );
    assert!(
        !h.state().tools.is_busy(),
        "Changes require explicit Preview changes"
    );
    let threshold = h.state().tools.threshold_cutoff;
    h.state_mut().tools.select("solarize-image").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"solarize_cutoff":91}))
        .unwrap();
    h.run_steps(3);
    assert!(
        h.query_by_role_and_label(Role::Slider, "Channel cutoff (0–255)")
            .is_some()
    );
    assert!(
        h.query_by_role_and_label(Role::Slider, "Brightness cutoff (0–255)")
            .is_none()
    );
    h.state_mut().tools.select("posterize-image").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"posterize_levels":7}))
        .unwrap();
    h.run_steps(3);
    assert!(
        h.query_by_role_and_label(Role::Slider, "Levels per channel (2–256)")
            .is_some()
    );
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    let previous = h
        .state()
        .tools
        .preview
        .as_ref()
        .unwrap()
        .after
        .as_ref()
        .unwrap()
        .id();
    for invalid in [
        serde_json::json!({"posterize_levels":1,"width":17}),
        serde_json::json!({"threshold_cutoff":256}),
        serde_json::json!({"solarize_cutoff":-1}),
    ] {
        assert!(h.state_mut().tools.configure(invalid).is_err());
        assert_eq!(
            h.state()
                .tools
                .preview
                .as_ref()
                .unwrap()
                .after
                .as_ref()
                .unwrap()
                .id(),
            previous
        );
        assert_eq!(h.state().tools.posterize_levels, 7);
    }
    h.state_mut().tools.select("threshold-image").unwrap();
    assert_eq!(h.state().tools.threshold_cutoff, threshold);
    assert_eq!(h.state().tools.solarize_cutoff, 91);
    assert!(
        matches!(h.state().tools.prepared().operation,core::Operation::Threshold{cutoff} if cutoff==threshold)
    );
}

#[test]
fn effect_catalogue_launches_named_cards_and_maps_each_operation_without_exporting() {
    let mut h = fixture(1100.0, 780.0, false);
    h.get_by_role_and_label(Role::Button, "Effects").click();
    h.run_steps(3);
    assert!(
        h.query_by_role_and_label(Role::Button, "JPEG to PNG")
            .is_none()
    );
    for (id, name) in [
        ("grayscale-image", "Grayscale image"),
        ("invert-image", "Invert image"),
        ("threshold-image", "Threshold image"),
        ("posterize-image", "Posterize image"),
        ("solarize-image", "Solarize image"),
        ("blur-image", "Blur image"),
        ("edge-detection", "Edge detection"),
        ("emboss-image", "Emboss image"),
        ("pixel-art-maker", "Pixelate image"),
        ("sharpen-image", "Sharpen image"),
    ] {
        h.get_by_role_and_label(Role::Button, name).scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, name).click();
        h.run_steps(3);
        assert_eq!(PRESETS[h.state().tools.selected.unwrap()].id, id);
        let operation = h.state().tools.prepared().operation;
        assert!(match (id, operation) {
            ("grayscale-image", core::Operation::Grayscale)
            | ("invert-image", core::Operation::Invert) => true,
            ("threshold-image", core::Operation::Threshold { cutoff: 128 })
            | ("solarize-image", core::Operation::Solarize { cutoff: 128 }) => true,
            ("posterize-image", core::Operation::Posterize { levels: 4 }) => true,
            ("blur-image", core::Operation::Blur { radius: 6 })
            | ("edge-detection", core::Operation::EdgeDetection)
            | ("emboss-image", core::Operation::Emboss)
            | ("pixel-art-maker", core::Operation::Pixelate { block_size: 12 })
            | ("sharpen-image", core::Operation::Sharpen) => true,
            _ => false,
        });
        assert!(!h.state().tools.is_busy());
        assert!(h.state().tools.queue.is_empty());
        h.get_by_role_and_label(Role::Button, "All image tools")
            .scroll_to_me();
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, "All image tools")
            .click();
        h.run_steps(3);
    }
}

#[test]
fn spatial_effect_controls_are_keyboard_editable_and_invalid_configuration_is_atomic() {
    let files = Files::new();
    let mut h = fixture(360.0, 640.0, true);
    h.state_mut().tools.select("blur-image").unwrap();
    h.state_mut()
        .tools
        .add_paths(vec![files.spatial_source()])
        .unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"effect_strength":50,"blur_radius":6,"pixel_block_size":12}))
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().tools.start_preview(&ctx).unwrap();
    finish(&mut h);
    let before_options = h.state().tools.option_key();
    let before_result = h
        .state()
        .tools
        .preview
        .as_ref()
        .unwrap()
        .after
        .as_ref()
        .unwrap()
        .id();
    for invalid in [
        serde_json::json!({"effect_strength":101,"width":17}),
        serde_json::json!({"effect_strength":-1}),
        serde_json::json!({"blur_radius":0,"effect_strength":12}),
        serde_json::json!({"blur_radius":41}),
        serde_json::json!({"pixel_block_size":1,"blur_radius":2}),
        serde_json::json!({"pixel_block_size":81}),
    ] {
        assert!(h.state_mut().tools.configure(invalid).is_err());
        assert_eq!(h.state().tools.option_key(), before_options);
        assert_eq!(
            h.state()
                .tools
                .preview
                .as_ref()
                .unwrap()
                .after
                .as_ref()
                .unwrap()
                .id(),
            before_result
        );
    }
    for (label, before) in [("Gaussian radius (px)", 6), ("Strength (%)", 50)] {
        h.get_by_role_and_label(Role::Slider, label).scroll_to_me();
        h.run_steps(4);
        let slider = h.get_by_role_and_label(Role::Slider, label);
        assert!(h.ctx.content_rect().contains_rect(slider.rect()));
        slider.focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(3);
        let actual = if label.starts_with("Gaussian") {
            h.state().tools.blur_radius
        } else {
            h.state().tools.options.effect_strength
        };
        assert!(actual > before);
        assert!(h.state().tools.preview.as_ref().unwrap().after.is_none());
        assert!(!h.state().tools.is_busy());
    }
    h.state_mut().tools.select("pixel-art-maker").unwrap();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Slider, "Block size (px)")
        .scroll_to_me();
    h.run_steps(4);
    h.get_by_role_and_label(Role::Slider, "Block size (px)")
        .focus();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert!(h.state().tools.pixel_block_size > 12);
    assert!(h.state().tools.options.effect_strength > 50);
}

#[test]
fn spatial_effects_preview_export_reopen_and_keep_sources_unchanged() {
    let files = Files::new();
    let source = files.spatial_source();
    let original = std::fs::read(&source).unwrap();
    for id in [
        "blur-image",
        "edge-detection",
        "emboss-image",
        "pixel-art-maker",
        "sharpen-image",
    ] {
        let mut h = fixture(1100.0, 780.0, false);
        h.state_mut().tools.select(id).unwrap();
        h.state_mut().tools.add_paths(vec![source.clone()]).unwrap();
        let ctx = h.ctx.clone();
        h.state_mut().tools.start_preview(&ctx).unwrap();
        finish(&mut h);
        assert!(
            h.state().tools.preview.as_ref().unwrap().after.is_some(),
            "{id}"
        );
        let output = files.0.join(format!("{id}.png"));
        h.state_mut()
            .tools
            .start_export(output.clone(), &ctx)
            .unwrap();
        finish(&mut h);
        let pixels = image::open(&output).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (128, 96));
        let before = image::load_from_memory(&original).unwrap().to_rgba8();
        assert_ne!(pixels, before, "{id} must perform its image operation");
        assert_eq!(std::fs::read(&source).unwrap(), original);
        let exported = std::fs::read(&output).unwrap();
        h.state_mut()
            .tools
            .start_export(output.clone(), &ctx)
            .unwrap();
        finish(&mut h);
        assert_ne!(
            h.state().tools.queue[0].status,
            "Saved",
            "existing destination must be refused"
        );
        assert_eq!(std::fs::read(output).unwrap(), exported);
    }
}

#[test]
fn configuration_rejection_is_atomic_and_ratio_units_do_not_replace_resize_pixels() {
    let mut tools = ImageTools::default();
    tools.select("image-resize").unwrap();
    tools
        .configure(serde_json::json!({"width":640,"height":480}))
        .unwrap();
    let before = tools.option_key();
    assert!(
        tools
            .configure(serde_json::json!({"width":999,"unknown":1}))
            .is_err()
    );
    assert_eq!(tools.option_key(), before);
    assert!(
        tools
            .configure(serde_json::json!({"width":999,"quality":0}))
            .is_err()
    );
    assert_eq!(tools.option_key(), before);
    tools.select("batch-crop").unwrap();
    assert!(matches!(
        tools.prepared().operation,
        core::Operation::CropRatio {
            numerator: 4,
            denominator: 3
        }
    ));
    tools.select("image-resize").unwrap();
    assert!(matches!(
        tools.prepared().operation,
        core::Operation::Resize {
            width: 640,
            height: 480,
            ..
        }
    ));
    tools.select("jpg-to-png").unwrap();
    assert!(
        tools
            .configure(serde_json::json!({"format":"JPEG"}))
            .is_err()
    );
}
#[test]
fn preview_then_export_preserves_source_and_rejects_destination_collision() {
    let files = Files::new();
    let source = files.source("alpha.png");
    let original = std::fs::read(&source).unwrap();
    let output = files.0.join("result.png");
    let mut h = fixture(1100.0, 780.0, false);
    h.state_mut().tools.select("image-resize").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"width":6,"height":4,"fit":false,"format":"PNG"}))
        .unwrap();
    h.state_mut().tools.add_paths(vec![source.clone()]).unwrap();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Preview changes")
        .click();
    h.run_steps(1);
    finish(&mut h);
    let p = h.state().tools.preview.as_ref().unwrap();
    assert_eq!((p.width, p.height), (6, 4));
    assert!(p.after.is_some());
    assert_eq!(p.before.size(), [12, 8]);
    let ctx = h.ctx.clone();
    h.state_mut()
        .tools
        .start_export(output.clone(), &ctx)
        .unwrap();
    finish(&mut h);
    let saved = std::fs::read(&output).unwrap();
    assert_eq!(image::image_dimensions(&output).unwrap(), (6, 4));
    h.state_mut()
        .tools
        .start_export(output.clone(), &ctx)
        .unwrap();
    finish(&mut h);
    assert_eq!(std::fs::read(&output).unwrap(), saved);
    assert_eq!(std::fs::read(source).unwrap(), original);
    assert_ne!(h.state().tools.queue[0].status, "Saved");
}
#[test]
fn queue_limit_and_busy_mutations_are_rejected_without_losing_existing_paths() {
    let mut tools = ImageTools::default();
    tools.add_paths(vec![PathBuf::from("keep.png")]).unwrap();
    assert!(
        tools
            .add_paths((0..64).map(|i| PathBuf::from(format!("{i}.png"))).collect())
            .is_err()
    );
    assert_eq!(tools.queue.len(), 1);
    let (_tx, rx) = mpsc::channel();
    tools.job = Some(Job {
        receiver: rx,
        cancel: Arc::new(AtomicBool::new(false)),
    });
    assert!(tools.clear_queue().is_err());
    assert!(tools.select("image-flip").is_err());
    assert!(tools.configure(serde_json::json!({"width":4})).is_err());
    assert_eq!(tools.queue[0].path, PathBuf::from("keep.png"));
    tools.cancel();
    assert!(tools.job.as_ref().unwrap().cancel.load(Ordering::Relaxed));
}
#[test]
fn output_stem_respects_byte_budget_and_zip_staging_preserves_existing_files() {
    let stem = safe_stem(Path::new(&format!("{}.png", "🙂".repeat(60))));
    assert!(stem.len() <= 160);
    assert!(!stem.is_empty());
    let files = Files::new();
    let a = files.source("a.png");
    let b = files.source("b.png");
    let original = std::fs::read(&a).unwrap();
    let archive = files.0.join("copies.zip");
    let mut h = fixture(1000.0, 760.0, false);
    h.state_mut().tools.select("batch-convert").unwrap();
    h.state_mut()
        .tools
        .configure(serde_json::json!({"archive":true,"format":"PNG"}))
        .unwrap();
    h.state_mut().tools.add_paths(vec![a.clone(), b]).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut()
        .tools
        .start_export(archive.clone(), &ctx)
        .unwrap();
    finish(&mut h);
    let zip = zip::ZipArchive::new(std::fs::File::open(&archive).unwrap()).unwrap();
    assert_eq!(zip.len(), 2);
    assert_eq!(std::fs::read(a).unwrap(), original);
    assert!(std::fs::read_dir(&files.0).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".polymath-images")
    }));
}

#[test]
#[ignore = "GPU evidence: root runs serially with bounded synthetic files"]
fn rendered_image_library_and_representative_forms() {
    capture_tools(&[
        "library",
        "image-convert",
        "image-resize",
        "image-crop",
        "image-metadata",
    ]);
}

#[test]
#[ignore = "GPU evidence: root runs serially with bounded synthetic files"]
fn rendered_image_effect_forms_and_previews() {
    capture_tools(&[
        "grayscale-image",
        "invert-image",
        "threshold-image",
        "posterize-image",
        "solarize-image",
    ]);
}

#[test]
#[ignore = "GPU evidence: root runs serially with bounded synthetic files"]
fn rendered_image_spatial_forms_and_previews() {
    capture_tools(&[
        "blur-image",
        "edge-detection",
        "emboss-image",
        "pixel-art-maker",
        "sharpen-image",
    ]);
}

fn capture_tools(ids: &[&str]) {
    let output = std::env::var_os("POLYMATH_IMAGE_TOOLS_CAPTURE_DIR")
        .map(PathBuf::from)
        .expect("explicit evidence directory");
    assert!(!output.exists(), "Use a new evidence directory");
    std::fs::create_dir_all(&output).unwrap();
    let files = Files::new();
    let source = if ids.contains(&"blur-image") {
        files.spatial_source()
    } else {
        files.source("synthetic-alpha.png")
    };
    let mut rows = Vec::new();
    let mut total = 0u64;
    for (profile, width, height, dark) in [
        ("desktop-light", 1100.0, 780.0, false),
        ("narrow-dark", 360.0, 640.0, true),
    ] {
        let mut h = fixture(width, height, dark);
        h.ctx.set_zoom_factor(1.25);
        h.run_steps(3);
        for &id in ids {
            h.state_mut().tools = ImageTools::default();
            h.ctx.memory_mut(|m| m.data.clear());
            if id != "library" {
                h.state_mut().tools.select(id).unwrap();
                h.state_mut()
                    .tools
                    .configure(serde_json::json!({"width":6,"height":4}))
                    .unwrap();
                h.state_mut().tools.add_paths(vec![source.clone()]).unwrap();
                let ctx = h.ctx.clone();
                h.state_mut().tools.start_preview(&ctx).unwrap();
                finish(&mut h);
                assert!(
                    h.state().tools.notice.is_none(),
                    "{} {:?}",
                    id,
                    h.state().tools.notice
                );
            }
            h.run_steps(3);
            let anchors: &[&str] = match id {
                "library" => &["top"],
                "image-metadata" => &["top", "information", "report"],
                _ => &["top", "original", "result"],
            };
            for anchor in anchors {
                match *anchor {
                    "original" | "result" => {
                        let selector = if *anchor == "original" {
                            "Original"
                        } else {
                            "Result"
                        };
                        h.get_by_role_and_label(Role::Button, selector)
                            .scroll_to_me();
                        h.run_steps(4);
                        h.get_by_role_and_label(Role::Button, selector).click();
                        h.run_steps(3);
                        let label = if *anchor == "original" {
                            "Original preview"
                        } else {
                            "Result preview"
                        };
                        h.get_by_label(label).scroll_to_me();
                        h.run_steps(4);
                        assert!(
                            h.ctx
                                .content_rect()
                                .contains_rect(h.get_by_label(label).rect())
                        );
                    }
                    "information" => {
                        h.get_by_label("Image information").scroll_to_me();
                        h.run_steps(4);
                    }
                    "report" => {
                        h.get_by_label("Full metadata report").scroll_to_me();
                        h.run_steps(4);
                        h.get_by_label("Full metadata report").click();
                        h.run_steps(4);
                        h.get_by_role_and_label(Role::MultilineTextInput, "Metadata report")
                            .scroll_to_me();
                        h.run_steps(4);
                        let clip = h
                            .ctx
                            .data(|data| {
                                data.get_temp::<egui::Rect>(egui::Id::unique(
                                    "image-metadata-report-clip",
                                ))
                            })
                            .expect("Report viewport recorded");
                        let text = h
                            .get_by_role_and_label(Role::MultilineTextInput, "Metadata report")
                            .rect();
                        let visible = clip.intersect(text).intersect(h.ctx.content_rect());
                        assert!(
                            visible.height() >= 120.0 && visible.width() >= 140.0,
                            "Report text must be visibly captured, got {visible:?}"
                        );
                    }
                    _ => {}
                }
                let name = format!("{profile}-{id}-{anchor}.png");
                let image = h.render().unwrap();
                image.save(output.join(&name)).unwrap();
                let bytes = std::fs::metadata(output.join(&name)).unwrap().len();
                total += bytes;
                assert!(total < 16 * 1024 * 1024);
                rows.push(serde_json::json!({"profile":profile,"tool":id,"anchor":anchor,"file":name,"bytes":bytes,"human_review":"pending"}));
            }
        }
    }
    std::fs::write(output.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Synthetic GPU layouts, no native input/pickers or package acceptance","captures":rows,"bytes":total})).unwrap()).unwrap();
}
