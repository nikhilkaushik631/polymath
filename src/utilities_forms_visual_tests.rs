//! Opt-in GPU evidence, separate from behavior tests and human visual approval.
//! Included as a child of utilities_forms_tests.rs. No native windows or panels.
#![cfg(target_os = "macos")]
use super::*;
use image::ImageEncoder;
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const IMAGE_BUDGET: usize = 92 * 1024 * 1024;
const RUN_BUDGET: usize = 96 * 1024 * 1024;
const MAX_VIEWS: usize = 12;
const TIME_LIMIT: Duration = Duration::from_secs(15 * 60);

struct Evidence {
    dir: PathBuf,
    started: Instant,
    image_bytes: usize,
    // One prior retained frame only; secret output is never cached.
    previous_image: Option<(image::RgbaImage, Value)>,
    manifest: Value,
}
impl Evidence {
    fn check_time(&self) -> Result<(), String> {
        if self.started.elapsed() > TIME_LIMIT {
            Err("Visual capture exceeded its 15-minute deadline; coverage is incomplete.".into())
        } else {
            Ok(())
        }
    }
    fn image(&mut self, name: &str, image: image::RgbaImage) -> Result<Value, String> {
        self.check_time()?;
        if u64::from(image.width()) * u64::from(image.height()) > 5_000_000 {
            return Err("Rendered frame exceeds the five-million-pixel limit.".into());
        }
        if let Some((previous, metadata)) = &self.previous_image {
            if identical_pixels(previous, &image) {
                let mut reused = metadata.clone();
                reused["reused_identical_frame"] = json!(true);
                return Ok(reused);
            }
        }
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new_with_quality(
            &mut bytes,
            image::codecs::png::CompressionType::Best,
            image::codecs::png::FilterType::Adaptive,
        )
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("PNG encoding failed: {e}"))?;
        if self.image_bytes.saturating_add(bytes.len()) > IMAGE_BUDGET {
            return Err(
                "Visual capture reached its 92 MiB image budget; coverage is incomplete.".into(),
            );
        }
        let path = self.dir.join(name);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut f| f.write_all(&bytes))
            .map_err(|e| format!("New evidence image: {e}"))?;
        self.image_bytes += bytes.len();
        let metadata = json!({"file":name,"sha256":sha256(&path)?,"bytes":bytes.len(),"width":image.width(),"height":image.height(),"reused_identical_frame":false});
        self.previous_image = Some((image, metadata.clone()));
        Ok(metadata)
    }
    fn report(&mut self) -> Result<(), String> {
        self.manifest["elapsed_seconds"] = json!(self.started.elapsed().as_secs_f64());
        self.manifest["image_bytes"] = json!(self.image_bytes);
        let bytes = serde_json::to_vec_pretty(&self.manifest).map_err(|e| e.to_string())?;
        let html = index_html(&self.manifest);
        if self.image_bytes + bytes.len() + html.len() > RUN_BUDGET {
            return Err("Manifest and images exceed the 96 MiB total-run cap.".into());
        }
        // This directory was exclusively created for this run; only our two
        // live index files are replaced. Screenshot paths always use create_new.
        fs::write(self.dir.join("manifest.json"), bytes).map_err(|e| e.to_string())?;
        fs::write(self.dir.join("index.html"), html).map_err(|e| e.to_string())?;
        Ok(())
    }
}
fn identical_pixels(first: &image::RgbaImage, second: &image::RgbaImage) -> bool {
    first.dimensions() == second.dimensions() && first.as_raw() == second.as_raw()
}
fn sha256(path: &Path) -> Result<String, String> {
    let output = std::process::Command::new("/usr/bin/shasum")
        .args(["-a", "256"])
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() || output.stdout.len() > 8192 {
        return Err("The local SHA-256 command failed.".into());
    }
    let text = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let hash = text.split_whitespace().next().unwrap_or("");
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid SHA-256 receipt.".into());
    }
    Ok(hash.to_owned())
}
fn identities() -> Result<Value, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut values = serde_json::Map::new();
    for name in [
        "Cargo.lock",
        "Cargo.toml",
        "DESIGN.md",
        "src/utilities.rs",
        "src/utilities_dashboard.rs",
        "src/utilities_form_style.rs",
        "src/utilities_reuse.rs",
        "src/ui_kit.rs",
        "src/utilities_tests.rs",
        "src/utilities_forms_tests.rs",
        "src/utilities_forms_visual_tests.rs",
        "crates/local-tools/src/lib.rs",
        "crates/local-tools/src/numbers.rs",
    ] {
        values.insert(name.into(), json!(sha256(&root.join(name))?));
    }
    Ok(Value::Object(values))
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn index_html(manifest: &Value) -> String {
    let mut html = String::from(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src 'self'; style-src 'unsafe-inline'\"><title>Polymath form evidence</title><style>body{font:15px system-ui;margin:24px;background:#eee;color:#222}section{margin:24px 0;padding:16px;background:white}h2{font-size:18px}.views{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px}figure{margin:0}img{max-width:100%;height:auto;border:1px solid #aaa}figcaption{margin:6px 0}a{color:#125b8a}</style><h1>Rendered form evidence</h1><p>GPU captures of synthetic fixtures. Contact-sheet thumbnails are for triage; open each full-resolution image for typography and clipping review. Human review remains pending. Native windows, file dialogs and embedded HTML previews are not covered.</p>",
    );
    if let Some(rows) = manifest["cases"].as_array() {
        for row in rows {
            let id = row["id"].as_str().unwrap_or("unknown");
            let profile = row["profile"].as_str().unwrap_or("unknown");
            html.push_str(&format!(
                "<section><h2>{} · {}</h2><p>{}</p><div class=\"views\">",
                escape(id),
                escape(profile),
                escape(row["status"].as_str().unwrap_or("pending"))
            ));
            if let Some(views) = row["views"].as_array() {
                for view in views {
                    let anchor = escape(view["anchor"].as_str().unwrap_or("view"));
                    if let Some(file) = view["image"]["file"].as_str() {
                        let file = escape(file);
                        html.push_str(&format!("<figure><a href=\"{file}\"><img loading=\"lazy\" src=\"{file}\" alt=\"{anchor}\"></a><figcaption>{anchor}</figcaption></figure>"));
                    } else {
                        html.push_str(&format!(
                            "<p>{anchor}: screenshot intentionally not retained.</p>"
                        ));
                    }
                }
            }
            html.push_str("</div></section>");
        }
    }
    html
}
fn sensitive(tool: &core::Tool) -> bool {
    tool.category == "Security"
        || tool
            .fields
            .iter()
            .any(|f| matches!(f.kind, FieldKind::Secret))
        || [
            "password",
            "token",
            "private-key",
            "key-generator",
            "random-string",
            "pin-generator",
        ]
        .iter()
        .any(|part| tool.id.contains(part))
}
fn safe_fixture_check(id: &str, case: &Value, state: &Value, output: &str, secret: bool) {
    if !secret {
        check_fixture_result(id, case, state, output);
        return;
    }
    // Avoid assert_eq diagnostics printing a generated key/token on mismatch.
    let expected = &case["expected"];
    if let Some(extension) = case
        .get("expectedExtension")
        .or_else(|| expected.get("extension"))
    {
        assert!(
            &state["extension"] == extension,
            "secret-bearing result extension mismatch"
        );
    }
    let kind = expected
        .get("type")
        .or_else(|| expected.get("kind"))
        .and_then(Value::as_str);
    let exact = case
        .get("expectedEquals")
        .and_then(Value::as_str)
        .or_else(|| {
            if kind == Some("exact") {
                expected["text"].as_str()
            } else {
                None
            }
        });
    if let Some(exact) = exact {
        assert!(output == exact, "secret-bearing result mismatch");
    }
    if let Some(expected_json) = case.get("expectedJson").or_else(|| {
        if kind == Some("json") {
            expected.get("value")
        } else {
            None
        }
    }) {
        let actual = serde_json::from_str::<Value>(output);
        assert!(
            actual.as_ref().is_ok_and(|value| value == expected_json),
            "secret-bearing JSON mismatch"
        );
    }
}
fn rectangle(rect: egui::Rect) -> Value {
    json!({"min":[rect.min.x,rect.min.y],"max":[rect.max.x,rect.max.y]})
}
fn capture(
    evidence: &mut Evidence,
    harness: &mut Harness<'_, Fixture>,
    row: &mut Value,
    anchor: &str,
    retain: bool,
) -> Result<(), String> {
    evidence.check_time()?;
    let count = row["views"].as_array().ok_or("Missing views array")?.len();
    if count >= MAX_VIEWS {
        return Err("Form exceeded 12 rendered views; coverage incomplete.".into());
    }
    let image = harness
        .render()
        .map_err(|e| format!("GPU render failed: {e}"))?;
    let sample_step = (image.as_raw().len() / 4 / 4096).max(1);
    let colors: BTreeSet<_> = image
        .pixels()
        .step_by(sample_step)
        .map(|pixel| pixel.0)
        .collect();
    if colors.len() < 4 || !colors.iter().any(|pixel| pixel[3] != 0) {
        return Err("GPU frame is blank or has too few distinct colors.".into());
    }
    let id = row["id"].as_str().ok_or("Missing tool ID")?;
    let mut entry = json!({
        "anchor":anchor,"rendered":true,"retained":retain,
        "form_clip":rectangle(region_clip(harness,id,"utility-form-clip")?),
        "body_clip":rectangle(region_clip(harness,id,"utility-body-clip")?),
        "footer_clip":rectangle(region_clip(harness,id,"utility-footer-clip")?),
        "content_rect":rectangle(harness.ctx.content_rect()),
        "pixels_per_point":harness.ctx.pixels_per_point(),"zoom_factor":harness.ctx.zoom_factor(),
        "ui_pass":harness.ctx.cumulative_pass_nr(),"width":image.width(),"height":image.height(),
    });
    if let Some(clip) = harness
        .ctx
        .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique(("utility-result-clip", id))))
    {
        let clip = clip.intersect(region_clip(harness, id, "utility-body-clip")?);
        let visible = clip.is_finite() && clip.width() > 0.0 && clip.height() > 0.0;
        entry["result_clip"] = if visible {
            rectangle(clip)
        } else {
            Value::Null
        };
        entry["result_viewport_visible"] = json!(visible);
    }
    if retain {
        let id = row["id"].as_str().ok_or("Missing tool ID")?;
        let profile = row["profile"].as_str().ok_or("Missing profile")?;
        entry["image"] = evidence.image(&format!("{profile}-{id}-{count:02}.png"), image)?;
    } else {
        evidence.previous_image = None;
        entry["reason"] = json!(
            "Secret-bearing output rendered and discarded without saving pixels, text or a result hash."
        );
    }
    row["views"]
        .as_array_mut()
        .ok_or("Missing views array")?
        .push(entry);
    Ok(())
}
fn result_clip(harness: &Harness<'_, Fixture>, id: &str) -> Result<egui::Rect, String> {
    let clip = region_clip(harness, id, "utility-result-clip")?.intersect(region_clip(
        harness,
        id,
        "utility-body-clip",
    )?);
    if !clip.is_finite() || clip.width() <= 0.0 || clip.height() <= 0.0 {
        return Err("Result viewport has no visible area inside the body.".into());
    }
    Ok(clip)
}
fn region_clip(
    harness: &Harness<'_, Fixture>,
    id: &str,
    region: &str,
) -> Result<egui::Rect, String> {
    let rect = harness
        .ctx
        .data(|data| data.get_temp::<egui::Rect>(egui::Id::unique((region, id))))
        .ok_or_else(|| format!("Missing actual layout geometry: {region}"))?;
    let rect = rect.intersect(harness.ctx.content_rect());
    if !rect.is_finite() || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Err(format!("Invalid actual layout geometry: {region}"));
    }
    Ok(rect)
}
fn checked_visibility(
    rect: egui::Rect,
    clip: egui::Rect,
    tall_editor: bool,
) -> Result<Value, String> {
    let visible = rect.intersect(clip);
    let fully_visible = clip.expand(0.5).contains_rect(rect);
    let horizontal_fit = rect.left() >= clip.left() - 0.5 && rect.right() <= clip.right() + 0.5;
    // A bounded viewport may show part of a genuinely tall multiline editor.
    // Smaller controls must fit completely; "some pixels inside the window"
    // is not visibility, especially underneath a persistent footer.
    let useful_tall_view = tall_editor
        && horizontal_fit
        && visible.width() >= rect.width().min(100.0)
        && visible.height() >= 80.0;
    if !rect.is_finite()
        || rect.width() <= 0.0
        || rect.height() <= 0.0
        || !(fully_visible || useful_tall_view)
    {
        return Err(format!(
            "Control is clipped or has no useful actual visible area after scrolling: bounds={rect:?}, clip={clip:?}, visible={visible:?}"
        ));
    }
    Ok(
        json!({"bounds":rectangle(rect),"visible_bounds":rectangle(visible),"clip":rectangle(clip),"fully_visible":fully_visible}),
    )
}
fn reveal_label(
    harness: &mut Harness<'_, Fixture>,
    id: &str,
    label: &str,
    role: Role,
    tall_editor: bool,
) -> Result<Value, String> {
    let node = harness
        .query_by_role_and_label(role, label)
        .ok_or_else(|| format!("Missing form control: {label}"))?;
    node.scroll_to_me();
    harness.run_steps(4);
    let rect = harness.get_by_role_and_label(role, label).rect();
    checked_visibility(
        rect,
        region_clip(harness, id, "utility-form-clip")?,
        tall_editor,
    )
    .map_err(|error| format!("{label}: {error}"))
}

fn exercise(
    evidence: &mut Evidence,
    harness: &mut Harness<'_, Fixture>,
    row: &mut Value,
    case: &Value,
) -> Result<(), String> {
    let id = row["id"].as_str().ok_or("Missing ID")?.to_owned();
    let tool = core::find(&id).ok_or("Missing registered tool")?;
    let secret = sensitive(tool);
    // Keep the same Context/renderer/font atlas; clear only synthetic tool state,
    // scroll/focus/widget memory. No user preferences or documents are accessed.
    harness.state_mut().utilities = Utilities::default();
    harness.ctx.memory_mut(|memory| {
        memory.data.clear();
        if let Some(id) = memory.focused() {
            memory.surrender_focus(id);
        }
    });
    harness.state_mut().utilities.select(&id)?;
    let options = case
        .get("parameters")
        .or_else(|| case.get("options"))
        .ok_or("Fixture options missing")?;
    let parameters: core::Parameters =
        serde_json::from_value(options.clone()).map_err(|e| e.to_string())?;
    harness.state_mut().utilities.set_input(
        case["input"]
            .as_str()
            .ok_or("Fixture input missing")?
            .into(),
        parameters.clone(),
    )?;
    harness.run_steps(4);
    let back_rect = visible_control(harness, Role::Button, "All utilities");
    checked_visibility(
        back_rect,
        region_clip(harness, &id, "utility-form-clip")?,
        false,
    )?;
    capture(evidence, harness, row, "form-top", true)?;
    if !tool.input_label.is_empty() {
        row["input_control"] = reveal_label(
            harness,
            &id,
            codes::input_label(tool, &parameters),
            if if codes::supports(tool.id) {
                !codes::multiline(tool.id, &parameters)
            } else {
                form_style::single_line_input(tool)
            } {
                Role::TextInput
            } else {
                Role::MultilineTextInput
            },
            if codes::supports(tool.id) {
                codes::multiline(tool.id, &parameters)
            } else {
                !form_style::single_line_input(tool)
            },
        )?;
        capture(evidence, harness, row, "primary-input", true)?;
    }
    let mut fields = Vec::new();
    for field in tool.fields {
        evidence.check_time()?;
        let label = form_style::field_label(tool, field, &parameters);
        if !design_field_visible(tool.id, field.key, &parameters)
            || !form_style::field_visible(tool, field.key, &parameters)
            || (codes::supports(tool.id)
                && field.key != codes::selector(tool.id)
                && !codes::field_visible(tool.id, field.key, &parameters))
        {
            fields.push(
                json!({"key":field.key,"label":label,"status":"hidden_by_current_fixture_options"}),
            );
            continue;
        }
        let role = match field.kind {
            FieldKind::Choice(_) => Role::ComboBox,
            FieldKind::Multiline => Role::MultilineTextInput,
            FieldKind::Secret => Role::PasswordInput,
            FieldKind::Text | FieldKind::Number => Role::TextInput,
        };
        let before = harness
            .query_by_role_and_label(role, label)
            .ok_or_else(|| format!("Missing field: {}", label))?
            .rect();
        let clip = region_clip(harness, &id, "utility-form-clip")?;
        let already_visible = clip.expand(0.5).contains_rect(before);
        let visibility = if already_visible {
            checked_visibility(before, clip, false)?
        } else {
            reveal_label(
                harness,
                &id,
                label,
                role,
                matches!(field.kind, FieldKind::Multiline),
            )?
        };
        // Existing top/input/preceding-field image may already show this field;
        // capture each new scroll position, not hundreds of identical frames.
        if !already_visible {
            capture(
                evidence,
                harness,
                row,
                &format!("field:{}", field.key),
                true,
            )?;
        }
        fields.push(json!({"key":field.key,"label":label,"status":if visibility["fully_visible"]==true {"fully_visible"}else{"partially_visible_tall_editor"},"visibility":visibility,"view_index":row["views"].as_array().ok_or("Missing views")?.len()-1}));
    }
    row["fields"] = json!(fields);
    let run_rect = visible_control(harness, Role::Button, run_label(&id));
    row["run_control"] = checked_visibility(
        run_rect,
        region_clip(harness, &id, "utility-footer-clip")?,
        false,
    )?;
    capture(evidence, harness, row, "run-action", true)?;
    harness
        .get_by_role_and_label(Role::Button, run_label(&id))
        .click();
    harness.run_steps(1);
    finish_job(harness);
    let state = harness.state().utilities.inspect();
    if !state["error"].is_null() {
        return Err("UI worker reported an error; output withheld.".into());
    }
    let output = state["output"].as_str().ok_or("Run produced no output")?;
    if output.is_empty() {
        return Err("Positive fixture produced empty output.".into());
    }
    if state["selected"].as_str() != Some(id.as_str()) {
        return Err("Run changed the selected tool.".into());
    }
    safe_fixture_check(&id, case, &state, output, secret);
    if codes::supports(&id) {
        for label in ["Save PNG", "Save SVG"] {
            let rect = visible_control(harness, Role::Button, label);
            checked_visibility(rect, region_clip(harness, &id, "utility-body-clip")?, false)?;
            if harness
                .get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .is_disabled()
            {
                return Err(format!("{label} is disabled after success"));
            }
        }
        capture(evidence, harness, row, "code-preview-and-exports", !secret)?;
        row["engine_check"] = json!(
            "passed: real UI Generate code and PNG/SVG action reachability; image decoding verified separately"
        );
        row["status"] = json!("rendered_pending_human_review");
        return Ok(());
    }
    if design_generator(&id) {
        let label = if id == "palette-generator" {
            "JSON"
        } else {
            "Code"
        };
        harness.get_by_label(label).click();
        harness.run_steps(3);
        row["native_preview"] =
            json!("unverified: code/JSON panel only; no embedded native WebView capture");
    }
    if let Some(overview) = harness.query_by_role_and_label(Role::Label, "Overview") {
        overview.scroll_to_me();
        harness.run_steps(4);
        let rect = harness
            .get_by_role_and_label(Role::Label, "Overview")
            .rect();
        row["overview_heading"] =
            checked_visibility(rect, region_clip(harness, &id, "utility-body-clip")?, false)?;
        capture(evidence, harness, row, "result-overview", !secret)?;
        row["overview_scope"] = json!(
            "Overview heading and currently visible rows; long summaries may continue below this capture."
        );
    }
    if reference::supports(&id) {
        visible_control(harness, Role::Button, "JSON");
        harness.get_by_role_and_label(Role::Button, "JSON").click();
        harness.run_steps(3);
    }
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "Result")
        .scroll_to_me();
    harness.run_steps(4);
    let result = harness.get_by_role_and_label(Role::MultilineTextInput, "Result");
    if !result.accesskit_node().data().is_read_only() {
        return Err("Result is not read-only selectable text.".into());
    }
    let result_rect = result.rect();
    let result_value = result.value();
    let viewport = result_clip(harness, &id)?;
    row["result_bounds"] = rectangle(result_rect);
    row["result_viewport"] = rectangle(viewport);
    capture(evidence, harness, row, "result", !secret)?;
    row["result_visibility"] = checked_visibility(result_rect, viewport, true)?;
    row["result_capture_scope"] = json!(if row["result_visibility"]["fully_visible"] == true {
        "Entire preview editor fits the actual nested output viewport; output may still be application-truncated."
    } else {
        "Partial preview editor inside the actual nested output viewport; output beginning and end are not both verified visually."
    });
    let expected = if design_generator(&id) {
        output
    } else {
        preview(output)
    };
    if result_value.as_deref() != Some(expected) {
        return Err("Visible result does not match worker output; output withheld.".into());
    }
    for label in ["Copy result", "Save result"] {
        let rect = visible_control(harness, Role::Button, label);
        checked_visibility(rect, region_clip(harness, &id, "utility-body-clip")?, false)?;
        if harness
            .get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .is_disabled()
        {
            return Err(format!("{label} is disabled after success"));
        }
    }
    capture(evidence, harness, row, "result-actions", !secret)?;
    row["engine_check"] =
        json!("passed: real UI Run, result/fixture checks and result-action reachability");
    row["secret_output_policy"] = json!(if secret {
        "not retained"
    } else {
        "synthetic nonsecret fixture result retained"
    });
    row["status"] = json!("rendered_pending_human_review");
    Ok(())
}

#[test]
fn consecutive_frame_dedup_requires_equal_dimensions_and_every_pixel() {
    let first = image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
    assert!(identical_pixels(&first, &first.clone()));
    let same_bytes_different_shape =
        image::RgbaImage::from_raw(1, 4, first.as_raw().clone()).expect("same pixel count");
    assert!(!identical_pixels(&first, &same_bytes_different_shape));
    let mut changed = first.clone();
    changed.get_pixel_mut(1, 1).0[3] = 254;
    assert!(!identical_pixels(&first, &changed));
}

#[test]
fn geometry_checks_reject_footer_occlusion_and_label_partial_editors() {
    let body = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(360.0, 568.0));
    let footer_control =
        egui::Rect::from_min_max(egui::pos2(16.0, 590.0), egui::pos2(140.0, 638.0));
    assert!(checked_visibility(footer_control, body, false).is_err());
    let partly_hidden_field =
        egui::Rect::from_min_max(egui::pos2(16.0, 550.0), egui::pos2(340.0, 590.0));
    assert!(checked_visibility(partly_hidden_field, body, false).is_err());
    let tall = egui::Rect::from_min_max(egui::pos2(16.0, -100.0), egui::pos2(340.0, 400.0));
    let partial = checked_visibility(tall, body, true).expect("usable tall editor portion");
    assert_eq!(partial["fully_visible"], false);
    assert!(checked_visibility(tall, body, false).is_err());
    let too_wide = egui::Rect::from_min_max(egui::pos2(-10.0, 0.0), egui::pos2(400.0, 700.0));
    assert!(checked_visibility(too_wide, body, true).is_err());
    let output = egui::Rect::from_min_max(egui::pos2(16.0, 100.0), egui::pos2(340.0, 500.0));
    assert_eq!(
        checked_visibility(output, body, true).expect("body fits")["fully_visible"],
        true
    );
    let nested = egui::Rect::from_min_max(egui::pos2(16.0, 220.0), egui::pos2(340.0, 400.0));
    let partial = checked_visibility(output, nested.intersect(body), true)
        .expect("useful nested output viewport");
    assert_eq!(partial["fully_visible"], false);
    assert_eq!(partial["visible_bounds"], rectangle(nested));
}

/// Run explicitly with --ignored --exact and --test-threads=1. Set a NEW absolute
/// POLYMATH_FORMS_VISUAL_DIR; optionally comma-separated POLYMATH_FORMS_VISUAL_IDS
/// (1–128 unique registered IDs). Omit IDs to enumerate all 283; dedicated
/// workflows are explicitly reported as unexercised. Never writes baselines.
#[test]
#[ignore = "Explicit GPU evidence capture; needs fresh output directory and serialized runner"]
fn rendered_registered_forms_desktop_light_and_narrow_dark() {
    let cases = first_cases();
    let selection = std::env::var("POLYMATH_FORMS_VISUAL_IDS").ok();
    let ids: Vec<String> = if let Some(selection) = selection {
        let ids: Vec<_> = selection
            .split(',')
            .map(str::trim)
            .map(str::to_owned)
            .collect();
        assert!(
            !ids.is_empty() && ids.len() <= 128,
            "Subset must contain 1–128 IDs"
        );
        assert!(
            ids.iter().all(|id| cases.contains_key(id)),
            "Subset contains an unknown/empty ID"
        );
        assert_eq!(
            ids.iter().collect::<BTreeSet<_>>().len(),
            ids.len(),
            "Duplicate subset ID"
        );
        ids
    } else {
        cases.keys().cloned().collect()
    };
    let dir = PathBuf::from(
        std::env::var_os("POLYMATH_FORMS_VISUAL_DIR")
            .expect("Set POLYMATH_FORMS_VISUAL_DIR to a new absolute directory"),
    );
    assert!(dir.is_absolute(), "Evidence directory must be absolute");
    fs::create_dir(&dir).expect("Evidence directory must not already exist; parent must exist");
    let mut evidence = Evidence {
        dir,
        started: Instant::now(),
        image_bytes: 0,
        previous_image: None,
        manifest: json!({
            "schema_version":1,"status":"in_progress","registered_ids":283,"selected_ids":ids,
            "expected_cases":ids.len()*2,"image_budget_bytes":IMAGE_BUDGET,"total_budget_bytes":RUN_BUDGET,
            "deadline_seconds":TIME_LIMIT.as_secs(),"maximum_views_per_case":MAX_VIEWS,
            "image_storage":"Each anchor is rendered; consecutive retained frames with identical dimensions and every RGBA byte reuse one PNG. Only one prior frame is cached, and secret result pixels are never retained.",
            "renderer":"egui_kittest Harness::render, existing WgpuTestRenderer/PREDICTABLE; no WindowServer presentation",
            "source_sha256":identities().expect("source identities"),
            "test_executable_sha256":sha256(&std::env::current_exe().expect("test executable")).expect("test executable identity"),
            "scope":"Synthetic fixture state; real GPU pixels and UI Run. Not native OS input, all option combinations, error states, file export, native HTML previews or human visual approval.",
            "cases":ids.iter().flat_map(|id|["desktop-light","narrow-dark"].map(|profile|json!({"id":id,"profile":profile,"status":"pending","human_review":"pending","views":[]}))).collect::<Vec<_>>()
        }),
    };
    evidence.report().expect("initial evidence manifest");
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<(), String> {
            for (profile, width, height, mobile, dark) in [
                ("desktop-light", 960.0, 760.0, false, false),
                ("narrow-dark", 360.0, 640.0, true, true),
            ] {
                // One GPU renderer per profile. Apply 125% zoom, then restore
                // logical dimensions explicitly; this harness is not a native
                // integration that adjusts raw coordinates after zoom changes.
                let mut harness = fixture(width, height, mobile, dark);
                harness.ctx.set_zoom_factor(1.25);
                harness.ctx.set_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                });
                harness.run_steps(1);
                harness.set_size(vec2(width, height));
                harness.set_render_cursor(false);
                harness.ctx.add_font_provider(std::sync::Arc::new(
                    egui_system_font_provider::SystemFontProvider::new(),
                ));
                harness.run_steps(4);
                let logical = harness.ctx.content_rect().size();
                if (logical.x - width).abs() > 0.5 || (logical.y - height).abs() > 0.5 {
                    return Err(
                        "Harness content dimensions differ from the declared profile.".into(),
                    );
                }
                for id in &ids {
                    evidence.check_time()?;
                    let index = evidence.manifest["cases"]
                        .as_array()
                        .ok_or("Missing cases")?
                        .iter()
                        .position(|row| row["id"] == *id && row["profile"] == profile)
                        .ok_or("Missing planned case")?;
                    let mut row = evidence.manifest["cases"][index].clone();
                    if matches!(
                        id.as_str(),
                        "qr-scanner"
                            | "git-commands"
                            | "gitignore-generator"
                            | "cron-helper"
                            | "nanoid-generator"
                            | "regex-library"
                            | "timestamp-converter"
                            | "css-formatter"
                            | "css-minifier"
                            | "html-formatter"
                            | "html-minifier"
                            | "yaml-formatter"
                            | "yaml-json"
                            | "sql-formatter"
                            | "sql-minifier"
                            | "timezone-converter"
                            | "world-clock"
                            | "relative-time"
                            | "countdown-timer"
                            | "stopwatch"
                            | "file-hash"
                            | "file-compare"
                            | "file-size-analyzer"
                            | "folder-inspector"
                            | "hex-viewer"
                            | "zip-create"
                            | "http-client"
                            | "curl-converter"
                            | "css-noise-generator"
                            | "noise-texture-generator"
                            | "placeholder-image"
                            | "svg-tools"
                            | "svg-inspector"
                            | "svg-optimizer"
                            | "svg-to-png"
                    ) {
                        row["status"] = json!("dedicated_workflow_not_exercised");
                        row["reason"] = json!(
                            "Scanner, Developer, time, file, request, SVG and image-generation workflows require dedicated control/preview tests and captures; generic field-widget inspection does not cover them."
                        );
                        evidence.manifest["cases"][index] = row;
                        evidence.report()?;
                        continue;
                    }
                    row["status"] = json!("running");
                    evidence.manifest["cases"][index] = row.clone();
                    evidence.report()?;
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        exercise(&mut evidence, &mut harness, &mut row, &cases[id])
                    }));
                    let error = match result {
                    Ok(Ok(())) => None,
                    Ok(Err(error)) => Some(error),
                    Err(_) => Some("Harness assertion/panic; details intentionally excluded from artifact metadata.".into()),
                };
                    if let Some(error) = error {
                        row["status"] = json!("failed");
                        row["error"] = json!(error);
                        evidence.manifest["cases"][index] = row;
                        evidence.report()?;
                        return Err(format!("{id}/{profile} incomplete; see manifest"));
                    }
                    evidence.manifest["cases"][index] = row;
                    evidence.report()?;
                }
            }
            if evidence.manifest["source_sha256"] != identities()? {
                return Err("Source changed during capture; evidence cannot be accepted.".into());
            }
            Ok(())
        },
    ));
    let error = match outcome {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(error),
        Err(_) => Some("Capture setup/renderer panic; run incomplete.".to_owned()),
    };
    if let Some(error) = &error {
        evidence.manifest["status"] = json!("incomplete");
        evidence.manifest["error"] = json!(error);
        for row in evidence.manifest["cases"].as_array_mut().expect("cases") {
            if row["status"] == "pending" || row["status"] == "running" {
                row["status"] = json!("not_completed_due_to_run_failure");
            }
        }
    } else {
        evidence.manifest["status"] = json!("rendered_pending_human_review");
    }
    evidence.report().expect("final evidence manifest");
    assert!(
        error.is_none(),
        "Visual evidence incomplete: {}",
        error.unwrap_or_default()
    );
}
