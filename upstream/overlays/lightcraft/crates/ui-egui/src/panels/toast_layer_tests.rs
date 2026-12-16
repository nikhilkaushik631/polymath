//! The HUD toast is drawn below an open dialog, not over it (#5596).
use super::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(20);

// Scenario: a toast shown while the export dialog is open sits under the dialog, above its backdrop
#[test]
fn a_toast_is_drawn_below_an_open_dialog_and_above_its_backdrop() {
    for kind in [crate::theme::ThemeKind::Silver, crate::theme::ThemeKind::Charcoal] {
        check_toast_layers(kind);
    }
}

fn check_toast_layers(kind: crate::theme::ThemeKind) {
    let services = crate::Services { png: None, ..Default::default() };
    let mut app = LightcraftApp::new(lightcraft_engine::Session::with_demo(), services);
    app.ui.settings.select_theme(kind);
    app.ui.settings.gpu = false;
    app.ui.view = crate::state::ViewMode::Detail;
    app.ui.filmstrip = true;
    let mut h = crate::headless::Headless::new(app, [1200.0, 800.0], 1.0);
    assert!(h.settle(Duration::from_secs(120)), "demo renders before inspection");
    assert_eq!(crate::theme::current(&h.view.ctx), Some(kind));
    optional_capture(&mut h, &format!("images-{}-filmstrip", kind.id()));
    h.app.run("dialog.export", json!({})).unwrap();
    if let Some(crate::state::Dialog::Export { dir, .. }) = &mut h.app.ui.dialog {
        *dir = "/tmp/polymath-demo-output".into();
    }
    h.step();
    h.step();
    h.settle(T);
    let ctx = h.view.ctx.clone();
    h.app.toast_for(&ctx, "Saved", 600.0);
    h.step();
    h.step();
    let toast_area = egui::LayerId::new(egui::Order::Middle, toast_id());
    let backdrop = egui::LayerId::new(egui::Order::Middle, egui::Id::unique("dialog-dim"));
    let visible = |ctx: &egui::Context, layer: egui::LayerId| ctx.memory(|m| m.areas().visible_last_frame(&layer));
    assert!(visible(&ctx, backdrop), "the export dialog dims the window");
    assert!(visible(&ctx, toast_area), "the toast is drawn in the middle order");
    let top_middle = ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle));
    let dialog = egui::LayerId::new(egui::Order::Middle, egui::Id::unique("lightcraft-dialog"));
    assert_eq!(ctx.memory(|memory| memory.top_modal_layer()), Some(dialog), "assert the actual export dialog layer");
    assert_eq!(top_middle, Some(dialog), "the Middle-order dialog stays above the toast");
    optional_capture(&mut h, &format!("images-{}-toast-dialog", kind.id()));
    // with the dialog closed the toast is back on the foreground, above Lights Out
    h.request("ui.key", json!({"key": "Escape"}), T);
    assert!(
        h.step_until(T, |h| h.app.ui.dialog.is_none() && !visible(&h.view.ctx, toast_area)),
        "the toast leaves the middle order once the dialog closes"
    );
}

/// Optional local inspection artifact; no image snapshots are generated on ordinary test runs.
fn optional_capture(h: &mut crate::headless::Headless, name: &str) {
    let Some(path) = std::env::var_os("POLYMATH_UPSTREAM_SCREENSHOTS") else { return };
    let pixels = h.snapshot(T);
    let image = lightcraft_raster::Rgba8 {
        width: pixels.size[0],
        height: pixels.size[1],
        data: pixels.pixels.iter().map(|color| color.to_srgba_unmultiplied()).collect(),
    };
    let png = lightcraft_codecs::encode_png(&lightcraft_codecs::EncodeImage::rgba8(&image), &lightcraft_codecs::EncodeMeta::default()).unwrap();
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(std::path::Path::new(&path).join(format!("{name}.png")), png).unwrap();
}
