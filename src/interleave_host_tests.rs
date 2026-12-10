//! Raw eframe input routing regressions. These do not simulate Finder or OS drag delivery.
#![cfg(not(target_arch = "wasm32"))]

use crate::{Polymath, Workspace, services};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
struct FileDrop(PathBuf);
impl egui::DroppedFile for FileDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

struct Fixtures(PathBuf);
impl Fixtures {
    fn new() -> Self {
        let mut random = [0_u8; 8];
        getrandom::fill(&mut random).unwrap();
        let suffix: String = random.iter().map(|n| format!("{n:02x}")).collect();
        let path = std::env::temp_dir().join(format!("polymath-interleave-host-{suffix}"));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn pdf(&self, name: &str) -> PathBuf {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(200.0, 300.0, 1)
            .unwrap();
        let path = self.0.join(name);
        std::fs::write(&path, bytes.as_slice()).unwrap();
        path
    }
}
impl Drop for Fixtures {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn harness() -> egui_kittest::Harness<'static, Polymath> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|cc| {
            services::install_runtime(&cc.egui_ctx).unwrap();
            Polymath::new(
                &cc.egui_ctx,
                #[cfg(target_os = "macos")]
                Default::default(),
            )
        })
}

fn drop_files(harness: &mut egui_kittest::Harness<'_, Polymath>, files: &[PathBuf]) {
    let input = harness.input_mut();
    input
        .events
        .push(egui::Event::PointerMoved(egui::pos2(400.0, 350.0)));
    input.dropped_files = files
        .iter()
        .map(|path| Arc::new(FileDrop(path.clone())) as egui::DroppedFileHandle)
        .collect();
    // build_eframe's step invokes Polymath::raw_input_hook before the actual UI pass.
    harness.run_steps(3);
}

fn reader_state(harness: &mut egui_kittest::Harness<'_, Polymath>) -> serde_json::Value {
    let (request, reply) =
        craft::automation::ControlRequest::new("ui.state", serde_json::json!({}));
    harness.state().pdf_control.send(request).unwrap();
    for _ in 0..10 {
        harness.step();
        if let Ok(value) = reply.try_recv() {
            assert_eq!(value["ok"], true, "{value}");
            return value["result"].clone();
        }
    }
    panic!("Reader state did not answer after ten UI passes");
}

#[test]
fn raw_file_drop_stages_front_and_back_without_opening_reader_tabs() {
    let fixture = Fixtures::new();
    let fronts = fixture.pdf("fronts.pdf");
    let backs = fixture.pdf("backs.pdf");
    let front_before = std::fs::read(&fronts).unwrap();
    let back_before = std::fs::read(&backs).unwrap();
    let mut harness = harness();
    let ctx = harness.ctx.clone();
    harness.state_mut().activate(Workspace::Tools, &ctx);
    assert!(harness.state_mut().reader.execute(&ctx, "page.interleave"));
    harness.run_steps(3);
    assert!(harness.state().reader.combine_showing());
    drop_files(&mut harness, &[fronts.clone(), backs.clone()]);
    let state = reader_state(&mut harness);
    assert_eq!(
        state["combine"]["files"],
        serde_json::json!(["fronts.pdf", "backs.pdf"])
    );
    assert_eq!(state["combine"]["interleave"], true);
    assert_eq!(state["documents"], serde_json::json!([]));
    assert_eq!(state["pending_opens"], serde_json::json!([]));
    assert!(harness.state().reader.views.is_empty());
    assert!(
        harness
            .state_mut()
            .reader
            .set_option(&ctx, "combine-view", "list")
            .is_ok()
    );
    harness.run_steps(3);
    let list_state = reader_state(&mut harness);
    assert_eq!(
        list_state["combine"]["files"],
        serde_json::json!(["fronts.pdf", "backs.pdf"])
    );
    assert_eq!(list_state["documents"], serde_json::json!([]));
    assert_eq!(std::fs::read(fronts).unwrap(), front_before);
    assert_eq!(std::fs::read(backs).unwrap(), back_before);
}

#[test]
fn raw_file_drop_in_regular_reader_opens_a_document_instead_of_staging() {
    let fixture = Fixtures::new();
    let ordinary = fixture.pdf("ordinary.pdf");
    let mut harness = harness();
    let ctx = harness.ctx.clone();
    harness.state_mut().activate(Workspace::Reader, &ctx);
    harness.run_steps(2);
    drop_files(&mut harness, &[ordinary.clone()]);
    // Native file intake may complete in a background job; pump a bounded number of passes.
    for _ in 0..40 {
        if !harness.state().reader.views.is_empty() {
            break;
        }
        harness.step();
        std::thread::yield_now();
    }
    let state = reader_state(&mut harness);
    assert_eq!(state["documents"].as_array().unwrap().len(), 1, "{state}");
    assert_eq!(state["documents"][0]["name"], "ordinary.pdf");
    assert_eq!(state["combine"]["files"], serde_json::json!([]));
    assert_eq!(harness.state().active, Workspace::Reader);
    assert_eq!(harness.state().reader.session.docs().len(), 1);
}
