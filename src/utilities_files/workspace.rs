//! Original native file workspace component. Paint performs no file, clipboard,
//! network, device or clock access. Host handles every emitted intent.
use super::model::*;
use egui::{Align, Color32, FontId, RichText, Ui, vec2};
use polymath_file_tools as core;

pub struct Theme {
    pub surface: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub error: Color32,
    pub body: FontId,
    pub heading: FontId,
    pub mono: FontId,
}
pub struct Frame {
    pub narrow: bool,
    pub exports_busy: bool,
    pub allow_paste_shortcut: bool,
}
#[derive(Default)]
struct Actions {
    intents: Vec<Intent>,
    run: Option<Operation>,
    changed: bool,
    retry_filter: bool,
}
fn prose(ui: &mut Ui, text: impl Into<String>, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.body.clone()).color(t.muted)).wrap());
    });
}
fn title(ui: &mut Ui, text: impl Into<String>, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(text).font(t.heading.clone()).color(t.ink)).wrap());
    });
}
fn button(ui: &mut Ui, text: &str, primary: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
    let mut b = egui::Button::new(RichText::new(text).font(t.body.clone()).color(if primary {
        t.on_accent
    } else {
        t.ink
    }))
    .min_size(vec2(0.0, if f.narrow { 44.0 } else { 34.0 }))
    .wrap();
    b = if primary {
        b.fill(t.accent)
    } else {
        b.fill(t.surface).stroke(egui::Stroke::new(1.0, t.outline))
    };
    let r = ui.add_enabled(enabled, b);
    if r.has_focus() {
        ui.painter().rect_stroke(
            r.rect.expand(2.0),
            5.0,
            egui::Stroke::new(2.0, t.accent),
            egui::StrokeKind::Outside,
        );
    }
    r.clicked()
}
fn choice(ui: &mut Ui, label: &str, selected: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
    let r = ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(t.ink))
            .fill(t.surface)
            .stroke(egui::Stroke::new(
                if selected { 2.0 } else { 1.0 },
                if selected { t.accent } else { t.outline },
            ))
            .min_size(vec2(0.0, if f.narrow { 44.0 } else { 34.0 }))
            .wrap(),
    );
    if r.has_focus() {
        ui.painter().rect_stroke(
            r.rect.expand(2.0),
            5.0,
            egui::Stroke::new(2.0, t.accent),
            egui::StrokeKind::Outside,
        );
    }
    r.clicked()
}
fn field(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut String,
    limit: usize,
    secret: bool,
    t: &Theme,
    f: &Frame,
) -> bool {
    let label = ui.label(RichText::new(label).font(t.body.clone()).color(t.ink));
    let inputs_enabled = !ui.data(|d| {
        d.get_temp::<bool>(egui::Id::unique("file-work-busy"))
            .unwrap_or(false)
    });
    let r = ui
        .add_enabled(
            inputs_enabled,
            egui::TextEdit::singleline(value)
                .id_salt(id)
                .password(secret)
                .char_limit(limit)
                .font(t.body.clone())
                .desired_width(f32::INFINITY)
                .min_size(vec2(0.0, if f.narrow { 40.0 } else { 30.0 })),
        )
        .labelled_by(label.id);
    ui.painter().rect_stroke(
        r.rect,
        4.0,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    r.changed()
}
fn checkbox(
    ui: &mut Ui,
    value: &mut bool,
    label: &str,
    enabled: bool,
    t: &Theme,
    f: &Frame,
) -> bool {
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
        ui.spacing_mut().interact_size.y = if f.narrow { 44.0 } else { 34.0 };
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        ui.add_enabled(enabled, egui::Checkbox::new(value, label))
            .on_hover_text(label)
            .changed()
    })
    .inner
}
fn exact(ui: &mut Ui, label: &str, value: &str, copy: bool, a: &mut Actions, t: &Theme, f: &Frame) {
    prose(ui, label, t);
    ui.add(
        egui::Label::new(RichText::new(value).font(t.mono.clone()).color(t.ink))
            .wrap()
            .selectable(true),
    );
    if copy && button(ui, &format!("Copy {label}"), false, !f.exports_busy, t, f) {
        a.intents.push(Intent::Copy(value.into()));
    }
}
fn file_info(ui: &mut Ui, file: &SelectedFile, t: &Theme) {
    title(ui, &file.name, t);
    prose(
        ui,
        format!(
            "{} bytes{}",
            file.logical_bytes,
            if file.directory { " · folder" } else { "" }
        ),
        t,
    );
    if let Some(error) = &file.issue {
        ui.add(egui::Label::new(RichText::new(error).color(t.error)).wrap());
    }
}
fn pick_button(
    ui: &mut Ui,
    label: &str,
    target: SelectionTarget,
    folder: bool,
    append: bool,
    enabled: bool,
    a: &mut Actions,
    t: &Theme,
    f: &Frame,
) {
    if button(ui, label, false, enabled, t, f) {
        a.intents.push(Intent::Pick {
            target,
            folder,
            append,
        });
    }
}
fn batch_inputs(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame, folders: bool) {
    ui.horizontal_wrapped(|ui| {
        pick_button(
            ui,
            "Add files",
            SelectionTarget::Batch,
            false,
            true,
            !s.busy(),
            a,
            t,
            f,
        );
        if folders {
            pick_button(
                ui,
                "Add folder",
                SelectionTarget::Batch,
                true,
                true,
                !s.busy(),
                a,
                t,
                f,
            );
        }
        if button(ui, "Paste files", false, !s.busy(), t, f) {
            a.intents.push(Intent::PasteFiles {
                target: SelectionTarget::Batch,
            });
        }
        if button(
            ui,
            "Clear selection",
            false,
            !s.busy() && !s.files.is_empty(),
            t,
            f,
        ) {
            s.confirmation = Some(Confirmation::Clear);
        }
    });
    if s.files.is_empty() {
        egui::Frame::new()
            .fill(t.surface)
            .stroke(egui::Stroke::new(1.0, t.outline))
            .inner_margin(14.0)
            .show(ui, |ui| {
                title(ui, "Choose files to get started", t);
                prose(
                    ui,
                    "Drop selected local files here, or use Add files. Nothing is uploaded.",
                    t,
                );
            });
        return;
    }
    prose(
        ui,
        format!("{} selected · original files stay unchanged", s.files.len()),
        t,
    );
    let height = if f.narrow { 92.0 } else { 66.0 };
    egui::ScrollArea::vertical()
        .id_salt("file-selection")
        .max_height(if f.narrow { 205.0 } else { 265.0 })
        .show_rows(ui, height, s.files.len().min(MAX_FILES), |ui, range| {
            for index in range {
                let file = &s.files[index];
                ui.push_id(file.id.0, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Label::new(RichText::new(&file.name).color(t.ink)).truncate());
                        prose(ui, format!("{} bytes", file.logical_bytes), t);
                        if button(ui, "Remove", false, !s.busy(), t, f) {
                            a.intents.push(Intent::Remove(file.id));
                        }
                    });
                    if let Some(error) = &file.issue {
                        prose(ui, error, t);
                    }
                    ui.separator();
                });
            }
        });
}
fn slot(
    ui: &mut Ui,
    label: &str,
    file: Option<&SelectedFile>,
    target: SelectionTarget,
    busy: bool,
    a: &mut Actions,
    t: &Theme,
    f: &Frame,
) {
    title(ui, label, t);
    if let Some(file) = file {
        file_info(ui, file, t);
    } else {
        prose(ui, "No file selected", t);
    }
    pick_button(
        ui,
        &format!(
            "{} {label}",
            if file.is_some() { "Change" } else { "Choose" }
        ),
        target,
        false,
        false,
        !busy,
        a,
        t,
        f,
    );
}
fn progress(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    if let Some((ticket, p)) = &mut s.job {
        ui.separator();
        title(ui, &p.phase, t);
        if let Some(total) = p.total.filter(|v| *v > 0) {
            let ratio = (p.processed.min(total) as f64 / total as f64) as f32;
            prose(ui, format!("{} / {} bytes", p.processed, total), t);
            ui.add(egui::ProgressBar::new(ratio).fill(t.accent));
        } else {
            prose(
                ui,
                format!(
                    "{} bytes processed · {} discovered",
                    p.processed, p.discovered
                ),
                t,
            );
        }
        if p.cancelling {
            prose(
                ui,
                "Cancelling after the current read… Inputs will be kept.",
                t,
            );
        } else if button(ui, "Cancel", false, true, t, f) {
            p.cancelling = true;
            a.intents.push(Intent::Cancel(*ticket));
        }
        prose(
            ui,
            "An unavailable external filesystem can delay an individual read; cancellation is cooperative.",
            t,
        );
    }
}
fn confirmation(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    if let Some(confirm) = s.confirmation {
        egui::Frame::new()
            .fill(t.surface)
            .stroke(egui::Stroke::new(1.0, t.outline))
            .inner_margin(12.0)
            .show(ui, |ui| {
                title(ui, "Discard this selection or draft?", t);
                prose(
                    ui,
                    "Original files are unchanged. Keep the current work or explicitly clear it.",
                    t,
                );
                ui.horizontal_wrapped(|ui| {
                    if button(ui, "Keep work", false, true, t, f) {
                        s.confirmation = None;
                    }
                    if button(ui, "Clear work", true, !s.busy(), t, f) {
                        a.intents.push(Intent::Clear(confirm));
                        s.confirmation = None;
                    }
                });
            });
    }
}
fn hash_style(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    ui.horizontal_wrapped(|ui| {
        for (value, label) in [(Encoding::Hex, "Hex"), (Encoding::Base64, "Base64")] {
            if choice(ui, label, s.hash.encoding == value, true, t, f) {
                s.hash.encoding = value;
            }
        }
        checkbox(
            ui,
            &mut s.hash.uppercase,
            "Uppercase",
            s.hash.encoding == Encoding::Hex,
            t,
            f,
        );
    });
    egui::CollapsingHeader::new("Verify an expected checksum").show(ui,|ui|{ui.horizontal_wrapped(|ui|{for (i,label) in ["SHA-256","SHA-384","SHA-512","SHA-1"].iter().enumerate(){if choice(ui,label,s.hash.algorithm==i,true,t,f){s.hash.algorithm=i;}}});field(ui,"expected-digest","Expected hash",&mut s.hash.expected,4096,false,t,f);prose(ui,"Hex ignores letter case; Base64 is case-sensitive. Verification belongs to the selected algorithm and each file.",t);});
}
fn digests(
    ui: &mut Ui,
    result: &core::streams::HashResult,
    hash: &HashDraft,
    a: &mut Actions,
    t: &Theme,
    f: &Frame,
) {
    for (index, key) in ["sha256", "sha384", "sha512", "sha1"].iter().enumerate() {
        if let Some(digest) = result.digests.get(*key) {
            let name = ["SHA-256", "SHA-384", "SHA-512", "SHA-1 · legacy"][index];
            let encoding = if hash.encoding == Encoding::Hex {
                "Hex"
            } else {
                "Base64"
            };
            match core::streams::display_digest(digest, encoding, hash.uppercase) {
                Ok(value) => {
                    ui.horizontal_wrapped(|ui| {
                        prose(ui, name, t);
                        if button(ui, &format!("Copy {name}"), false, !f.exports_busy, t, f) {
                            a.intents.push(Intent::Copy(value.clone()));
                        }
                    });
                    ui.add(
                        egui::Label::new(RichText::new(value).font(t.mono.clone()).color(t.ink))
                            .wrap()
                            .selectable(true),
                    );
                }
                Err(error) => prose(ui, error.message, t),
            }
            if index == hash.algorithm && !hash.expected.is_empty() {
                match core::streams::verify_digest(key, digest, &hash.expected) {
                    Ok(check) => prose(
                        ui,
                        if check.matches == Some(true) {
                            "Match"
                        } else if check.matches == Some(false) {
                            "Does not match"
                        } else {
                            "Enter an expected checksum"
                        },
                        t,
                    ),
                    Err(error) => {
                        ui.add(
                            egui::Label::new(RichText::new(error.message).color(t.error)).wrap(),
                        );
                    }
                }
            }
            ui.add_space(8.0);
        }
    }
}
fn hashes(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    if !f.narrow && ui.available_width() >= 760.0 {
        ui.columns(2, |columns| {
            hash_setup(&mut columns[0], s, a, t, f);
            hash_results(&mut columns[1], s, a, t, f);
        });
    } else {
        hash_setup(ui, s, a, t, f);
        ui.separator();
        hash_results(ui, s, a, t, f);
    }
}
fn hash_setup(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    title(ui, "Source & options", t);
    let busy = s.busy();
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [(HashMode::Files, "Files"), (HashMode::Text, "Text")] {
            if choice(ui, label, s.hash.mode == mode, !s.busy(), t, f) {
                s.switch_hash(mode);
            }
        }
    });
    if s.hash.mode == HashMode::Files {
        batch_inputs(ui, s, a, t, f, false);
        if button(
            ui,
            "Hash files",
            true,
            !s.busy() && !s.files.is_empty(),
            t,
            f,
        ) {
            a.run = Some(Operation::HashFiles {
                files: s.files.iter().map(|f| f.id).collect(),
            });
        }
    } else {
        let label = ui.label("UTF-8 text");
        let response = egui::ScrollArea::vertical()
            .id_salt("hash-source")
            .max_height(150.0)
            .show(ui, |ui| {
                ui.add_enabled(
                    !s.busy(),
                    egui::TextEdit::multiline(&mut s.hash.text)
                        .id_salt("hash-text")
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .char_limit(MAX_TEXT)
                        .font(t.mono.clone()),
                )
                .labelled_by(label.id)
            })
            .inner;
        ui.painter().rect_stroke(
            response.rect,
            4.0,
            egui::Stroke::new(
                1.0,
                if response.has_focus() {
                    t.accent
                } else {
                    t.outline
                },
            ),
            egui::StrokeKind::Inside,
        );
        a.changed |= response.changed();
        a.changed |= checkbox(ui, &mut s.hash.hmac, "HMAC with secret key", !busy, t, f);
        if s.hash.hmac {
            a.changed |= field(
                ui,
                "hmac-secret",
                "Secret UTF-8 key",
                &mut s.hash.secret,
                65536,
                true,
                t,
                f,
            );
            prose(
                ui,
                "The secret stays in this transient draft and is excluded from exports and inspection.",
                t,
            );
        }
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                "Hash text",
                true,
                !s.busy() && (!s.hash.hmac || !s.hash.secret.is_empty()),
                t,
                f,
            ) {
                a.run = Some(Operation::HashText {
                    text: s.hash.text.clone(),
                    key: s.hash.hmac.then(|| s.hash.secret.clone()),
                });
            }
            if button(ui, "Clear text", false, !s.busy(), t, f) {
                s.confirmation = Some(Confirmation::HashText);
            }
        });
        if s.hash.hmac && s.hash.secret.is_empty() {
            prose(ui, "Enter a secret key to calculate HMAC.", t);
        }
    }
    hash_style(ui, s, t, f);
}
fn hash_results(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    title(ui, "Checksums", t);
    match (&s.hash.mode, &s.result) {
        (HashMode::Text, Some(ResultSet::TextHash(result))) => {
            digests(ui, result, &s.hash, a, t, f)
        }
        (HashMode::Files, Some(ResultSet::Hashes(rows))) => {
            let complete = rows.iter().filter(|r| r.result.is_ok()).count();
            prose(
                ui,
                format!("{complete} complete · {} failed", rows.len() - complete),
                t,
            );
            if button(
                ui,
                &format!("Save SHA256SUMS ({complete} complete)"),
                false,
                complete > 0 && !f.exports_busy,
                t,
                f,
            ) {
                a.intents.push(Intent::Save(Export::Checksums));
            }
            prose(ui, "SHA-256 · LF records · failed files excluded", t);
            // A bounded selector expands one digest group instead of 400k widgets.
            egui::ScrollArea::vertical()
                .id_salt("hash-results")
                .max_height(if f.narrow { 150.0 } else { 108.0 })
                .show_rows(
                    ui,
                    if f.narrow { 50.0 } else { 36.0 },
                    rows.len(),
                    |ui, range| {
                        for index in range {
                            let row = &rows[index];
                            let name = s
                                .file_index
                                .get(&row.file)
                                .and_then(|index| s.files.get(*index))
                                .map_or("Selected file", |f| f.name.as_str());
                            if choice(ui, name, s.hash.expanded == Some(row.file), true, t, f) {
                                s.hash.expanded = Some(row.file);
                            }
                        }
                    },
                );
            let selected = s
                .hash
                .expanded
                .and_then(|id| rows.iter().find(|r| r.file == id))
                .or_else(|| rows.last());
            if let Some(row) = selected {
                match &row.result {
                    Ok(result) => {
                        if f.narrow {
                            // There are exactly four bounded digests. Let the outer
                            // workspace reveal their Copy controls instead of an
                            // inner scroller consuming keyboard/accessibility reveal
                            // requests while its viewport is still below the screen.
                            digests(ui, result, &s.hash, a, t, f);
                        } else {
                            let height = (ui.clip_rect().bottom() - ui.cursor().top() - 18.0)
                                .clamp(180.0, 540.0);
                            egui::ScrollArea::vertical()
                                .id_salt("hash-digests")
                                .max_height(height)
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                )
                                .show(ui, |ui| digests(ui, result, &s.hash, a, t, f));
                        }
                    }
                    Err(error) => {
                        prose(ui, error, t);
                        if button(ui, "Retry selected file", false, !s.busy(), t, f) {
                            a.run = Some(Operation::HashFiles {
                                files: vec![row.file],
                            });
                        }
                    }
                }
            }
        }
        _ => prose(ui, "Calculate to see checksums for the current source.", t),
    }
}
fn compare(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    if !f.narrow && ui.available_width() > 640.0 {
        ui.columns(2, |cols| {
            slot(
                &mut cols[0],
                "File A",
                s.compare_a.as_ref(),
                SelectionTarget::CompareA,
                s.busy(),
                a,
                t,
                f,
            );
            slot(
                &mut cols[1],
                "File B",
                s.compare_b.as_ref(),
                SelectionTarget::CompareB,
                s.busy(),
                a,
                t,
                f,
            );
        });
    } else {
        slot(
            ui,
            "File A",
            s.compare_a.as_ref(),
            SelectionTarget::CompareA,
            s.busy(),
            a,
            t,
            f,
        );
        ui.separator();
        slot(
            ui,
            "File B",
            s.compare_b.as_ref(),
            SelectionTarget::CompareB,
            s.busy(),
            a,
            t,
            f,
        );
    }
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            "Compare files",
            true,
            !s.busy() && s.compare_a.is_some() && s.compare_b.is_some(),
            t,
            f,
        ) {
            if let (Some(a_file), Some(b_file)) = (&s.compare_a, &s.compare_b) {
                a.run = Some(Operation::Compare {
                    a: a_file.id,
                    b: b_file.id,
                });
            }
        }
        if button(ui, "Reset comparison", false, !s.busy(), t, f) {
            s.confirmation = Some(Confirmation::Clear);
        }
    });
    if let Some(ResultSet::Compare(result)) = &s.result {
        ui.separator();
        title(
            ui,
            if result.equal {
                "Identical bytes"
            } else {
                "Different bytes"
            },
            t,
        );
        prose(
            ui,
            format!(
                "A: {} bytes · B: {} bytes · {} differing {}",
                result.size_a,
                result.size_b,
                result.differing_bytes,
                if result.differing_bytes == 1 {
                    "byte"
                } else {
                    "bytes"
                }
            ),
            t,
        );
        if let Some(offset) = result.first_difference {
            exact(
                ui,
                "First differing offset",
                &format!("{offset} · 0x{offset:x}"),
                true,
                a,
                t,
                f,
            );
        }
        exact(ui, "SHA-256 A", &result.sha256_a, true, a, t, f);
        exact(ui, "SHA-256 B", &result.sha256_b, true, a, t, f);
        if let Some(context) = &result.context {
            title(ui, format!("Byte context at 0x{:x}", context.start), t);
            exact(ui, "A bytes", &context.a_hex, false, a, t, f);
            exact(ui, "B bytes", &context.b_hex, false, a, t, f);
        }
        ui.horizontal_wrapped(|ui|{if button(ui,"Copy report",false,!f.exports_busy,t,f){a.intents.push(Intent::Copy(format!("{}\nA bytes: {}\nB bytes: {}\nDiffering bytes: {}\nFirst offset: {}\nSHA-256 A: {}\nSHA-256 B: {}",if result.equal{"Identical bytes"}else{"Different bytes"},result.size_a,result.size_b,result.differing_bytes,result.first_difference.map_or("none".into(),|v|v.to_string()),result.sha256_a,result.sha256_b)));}if button(ui,"Save report",false,!f.exports_busy,t,f){a.intents.push(Intent::Save(Export::CompareReport));}});
    }
}
fn filter_status(ui: &mut Ui, s: &State, kind: FilterKind, a: &mut Actions, t: &Theme, f: &Frame) {
    if let Some(error) = s.filter_error_for(kind) {
        title(ui, "Could not filter these rows", t);
        ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(error).color(t.error)).wrap());
        });
        if button(ui, "Retry filter", false, !s.busy(), t, f) {
            a.retry_filter = true;
        }
    } else if s
        .filter_request
        .as_ref()
        .is_some_and(|request| request.kind == kind)
        && !s.filtered_ready(kind)
        && s.filter_error.is_none()
    {
        prose(ui, "Filtering rows…", t);
    }
}
fn metadata(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    batch_inputs(ui, s, a, t, f, true);
    prose(
        ui,
        "Logical file bytes, not allocated disk space. Classification uses metadata/extensions only; file contents are not read.",
        t,
    );
    if button(
        ui,
        "Analyse selection",
        true,
        !s.busy() && !s.files.is_empty(),
        t,
        f,
    ) {
        a.run = Some(Operation::Metadata {
            files: s.files.iter().map(|f| f.id).collect(),
        });
    }
    if let Some(ResultSet::Metadata(report)) = &s.result {
        let summary = &report.summary;
        ui.separator();
        title(ui, format!("{} logical bytes", summary.total_bytes), t);
        prose(
            ui,
            format!(
                "{} {} · {} empty {} · {} skipped · {} {}",
                summary.file_count,
                if summary.file_count == 1 {
                    "file"
                } else {
                    "files"
                },
                report.empty_directories,
                if report.empty_directories == 1 {
                    "folder"
                } else {
                    "folders"
                },
                report.skipped,
                report.errors.len(),
                if report.errors.len() == 1 {
                    "error"
                } else {
                    "errors"
                }
            ),
            t,
        );
        if let Some(name) = &summary.largest {
            prose(ui, format!("Largest: {name}"), t);
        }
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (SummaryMode::Largest, "Largest files"),
                (SummaryMode::Type, "By type"),
                (SummaryMode::Folder, "By folder"),
            ] {
                if choice(ui, label, s.summary == mode, true, t, f) {
                    s.summary = mode;
                }
            }
        });
        field(
            ui,
            "metadata-search",
            "Filter displayed rows",
            &mut s.search,
            256,
            false,
            t,
            f,
        );
        filter_status(ui, s, FilterKind::Metadata(s.summary), a, t, f);
        if s.summary == SummaryMode::Largest {
            let visible = if s.search.is_empty() {
                summary.largest_files.len()
            } else if s.filtered_ready(FilterKind::Metadata(s.summary)) {
                s.filtered_metadata.len()
            } else {
                0
            };
            prose(
                ui,
                format!(
                    "{visible} displayed · {} files total{}",
                    summary.file_count,
                    if summary.largest_list_truncated {
                        " · bounded largest-file preview"
                    } else {
                        ""
                    }
                ),
                t,
            );
            egui::ScrollArea::vertical()
                .id_salt("metadata-rows")
                .max_height(360.0)
                .show_rows(
                    ui,
                    if f.narrow { 72.0 } else { 48.0 },
                    visible,
                    |ui, range| {
                        for position in range {
                            let index = if s.search.is_empty() {
                                position
                            } else {
                                s.filtered_metadata[position]
                            };
                            if let Some(row) = summary.largest_files.get(index) {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&row.path)
                                            .font(t.heading.clone())
                                            .color(t.ink),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&row.path);
                                prose(
                                    ui,
                                    format!(
                                        "{} bytes · {}",
                                        row.size,
                                        core::metadata::share(row.size, summary.total_bytes)
                                    ),
                                    t,
                                );
                                ui.separator();
                            }
                        }
                    },
                );
        } else {
            let groups = if s.summary == SummaryMode::Type {
                &summary.types
            } else {
                &summary.folders
            };
            if s.summary == SummaryMode::Folder {
                prose(
                    ui,
                    "Folders group the first two parent components; loose files use (top level).",
                    t,
                );
            }
            egui::ScrollArea::vertical()
                .id_salt("metadata-groups")
                .max_height(360.0)
                .show_rows(
                    ui,
                    if f.narrow { 90.0 } else { 70.0 },
                    if s.search.is_empty() {
                        groups.len()
                    } else if s.filtered_ready(FilterKind::Metadata(s.summary)) {
                        s.filtered_metadata.len()
                    } else {
                        0
                    },
                    |ui, range| {
                        for position in range {
                            let index = if s.search.is_empty() {
                                position
                            } else {
                                s.filtered_metadata[position]
                            };
                            let group = &groups[index];
                            title(ui, &group.name, t);
                            prose(
                                ui,
                                format!(
                                    "{} {} · {} bytes · {}",
                                    group.count,
                                    if group.count == 1 { "file" } else { "files" },
                                    group.bytes,
                                    group.share
                                ),
                                t,
                            );
                            let ratio = if summary.total_bytes == 0 {
                                0.0
                            } else {
                                (group.bytes as f64 / summary.total_bytes as f64) as f32
                            };
                            ui.add(egui::ProgressBar::new(ratio).fill(t.accent));
                        }
                    },
                );
        }
        if !report.errors.is_empty() {
            egui::CollapsingHeader::new(format!(
                "{} scan {}",
                report.errors.len(),
                if report.errors.len() == 1 {
                    "error"
                } else {
                    "errors"
                }
            ))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(150.0).show_rows(
                    ui,
                    35.0,
                    report.errors.len(),
                    |ui, range| {
                        for i in range {
                            prose(ui, &report.errors[i], t);
                        }
                    },
                );
            });
        }
        ui.horizontal_wrapped(|ui| {
            if button(ui, "Copy summary", false, !f.exports_busy, t, f) {
                a.intents.push(Intent::Copy(format!(
                    "Logical bytes: {}\nFiles: {}\nSkipped: {}\nErrors: {}",
                    summary.total_bytes,
                    summary.file_count,
                    report.skipped,
                    report.errors.len()
                )));
            }
            if button(ui, "Save report", false, !f.exports_busy, t, f) {
                a.intents.push(Intent::Save(Export::MetadataReport));
            }
        });
    }
}
fn parse_endpoint(text: &str, size: u64) -> Result<u64, String> {
    let text = text.trim();
    let value = if let Some(hex) = text.strip_prefix("0x") {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Use a complete hexadecimal offset.".into());
        }
        u64::from_str_radix(hex, 16)
    } else {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Use a complete decimal offset or 0x hexadecimal value.".into());
        }
        text.parse::<u64>()
    }
    .map_err(|_| "Offset exceeds u64.".to_owned())?;
    if value > size {
        return Err("Offset exceeds the selected file.".into());
    }
    Ok(value)
}
fn hex_view(ui: &mut Ui, s: &mut State, a: &mut Actions, t: &Theme, f: &Frame) {
    let busy = s.busy();
    if let Some(file) = &s.hex_file {
        file_info(ui, file, t);
        ui.horizontal_wrapped(|ui| {
            pick_button(
                ui,
                "Change file",
                SelectionTarget::Hex,
                false,
                false,
                !busy,
                a,
                t,
                f,
            );
            if button(ui, "Close file", false, !busy, t, f) {
                s.confirmation = Some(Confirmation::CloseHex);
            }
        });
    } else {
        pick_button(
            ui,
            "Choose file",
            SelectionTarget::Hex,
            false,
            false,
            !busy,
            a,
            t,
            f,
        );
        prose(
            ui,
            "Read-only paged bytes. Large files are opened through bounded windows, not loaded completely.",
            t,
        );
        return;
    }
    let file = s.hex_file.as_ref().map(|v| (v.id, v.logical_bytes));
    let Some((id, size)) = file else {
        return;
    };
    field(
        ui,
        "hex-jump",
        "Go to offset",
        &mut s.hex.jump,
        32,
        false,
        t,
        f,
    );
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Go", true, !busy, t, f) {
            match core::hex::parse_offset(&s.hex.jump, size) {
                Ok(offset) => {
                    a.run = Some(Operation::HexOpen {
                        file: id,
                        offset,
                        length: MAX_PREVIEW_ROWS * s.hex.bytes_per_row,
                    })
                }
                Err(error) => s.error = Some(error.message),
            }
        }
        for width in [8, 16, 32] {
            if choice(
                ui,
                &format!("{width} bytes"),
                s.hex.bytes_per_row == width,
                !busy,
                t,
                f,
            ) {
                s.hex.bytes_per_row = width;
            }
        }
    });
    field(
        ui,
        "hex-search",
        "Search bytes",
        &mut s.hex.query,
        65536,
        false,
        t,
        f,
    );
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [
            (SearchMode::Auto, "Auto"),
            (SearchMode::Hex, "Hex"),
            (SearchMode::Text, "Text"),
        ] {
            if choice(ui, label, s.hex.mode == mode, !busy, t, f) {
                s.hex.mode = mode;
            }
        }
        if button(ui, "Search", false, !busy, t, f) {
            s.hex.hit = 0;
            a.run = Some(Operation::HexSearch {
                file: id,
                query: s.hex.query.clone(),
                mode: s.hex.mode,
                start: 0,
            });
        }
    });
    prose(
        ui,
        "Auto: paired hex takes priority; Text is exact case-sensitive UTF-8. An empty search clears matches.",
        t,
    );
    if let Some(ResultSet::Hex(result)) = &s.result {
        if let Some(search) = &result.search {
            prose(
                ui,
                format!(
                    "{}{} matches in this search page",
                    search.offsets.len(),
                    if search.truncated { "+" } else { "" }
                ),
                t,
            );
            ui.horizontal_wrapped(|ui| {
                let n = search.offsets.len();
                for (previous, label) in [(true, "Previous match"), (false, "Next match")] {
                    if button(ui, label, false, n > 0 && !busy, t, f) {
                        s.hex.hit = if previous {
                            (s.hex.hit + n - 1) % n
                        } else {
                            (s.hex.hit + 1) % n
                        };
                        if let Some(offset) = search.offsets.get(s.hex.hit) {
                            a.run = Some(Operation::HexOpen {
                                file: id,
                                offset: *offset,
                                length: MAX_PREVIEW_ROWS * s.hex.bytes_per_row,
                            });
                        }
                    }
                }
                if let Some(start) = search.next_start {
                    if button(ui, "Continue search", false, !busy, t, f) {
                        a.run = Some(Operation::HexSearch {
                            file: id,
                            query: s.hex.query.clone(),
                            mode: s.hex.mode,
                            start,
                        });
                    }
                }
            });
        }
        let window = &result.window;
        title(
            ui,
            format!(
                "Bytes {}–{} of {}",
                window.offset,
                window.offset.saturating_add(window.bytes.len() as u64),
                window.size
            ),
            t,
        );
        prose(
            ui,
            "Offset     hexadecimal bytes     ASCII — horizontally scroll the grid when needed.",
            t,
        );
        let mut focus_requested = false;
        let width = s.hex.bytes_per_row;
        let rows = window.bytes.len().div_ceil(width).min(MAX_PREVIEW_ROWS);
        egui::ScrollArea::both()
            .id_salt("hex-grid")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .max_height(if f.narrow { 230.0 } else { 380.0 })
            .show_rows(ui, 28.0, rows, |ui, range| {
                for row in range {
                    let start = row * width;
                    let end = (start + width).min(window.bytes.len());
                    let bytes = &window.bytes[start..end];
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{:08x}", window.offset + start as u64))
                                .font(t.mono.clone())
                                .color(t.muted),
                        );
                        for (i, byte) in bytes.iter().enumerate() {
                            let offset = window.offset + (start + i) as u64;
                            let selected = result.selected == Some(offset);
                            let r = ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{byte:02x}"))
                                        .font(t.mono.clone())
                                        .color(if selected { t.accent } else { t.ink }),
                                )
                                .sense(egui::Sense::CLICK),
                            );
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    true,
                                    format!("Byte {offset}: {byte:02x}"),
                                )
                            });
                            if selected {
                                ui.painter().rect_stroke(
                                    r.rect,
                                    2.0,
                                    egui::Stroke::new(1.0, t.accent),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if r.clicked() {
                                focus_requested = true;
                                a.run = Some(Operation::HexInspect { file: id, offset });
                            }
                        }
                        let ascii: String = bytes
                            .iter()
                            .map(|v| {
                                if (32..=126).contains(v) {
                                    char::from(*v)
                                } else {
                                    '.'
                                }
                            })
                            .collect();
                        ui.label(RichText::new(ascii).font(t.mono.clone()).color(t.muted));
                    });
                }
            });
        let focus = ui
            .push_id("hex-keyboard-control", |ui| {
                ui.add(egui::Button::new("Navigate bytes with arrow keys"))
            })
            .inner;
        if focus.clicked() || focus_requested {
            focus.request_focus();
        }
        if ui.memory(|m| m.has_focus(focus.id)) && !busy {
            let current = result.selected.unwrap_or(window.offset);
            let mut next = None;
            for (key, delta) in [
                (egui::Key::ArrowLeft, -1i128),
                (egui::Key::ArrowRight, 1),
                (egui::Key::ArrowUp, -(width as i128)),
                (egui::Key::ArrowDown, width as i128),
                (egui::Key::PageUp, -((width * MAX_PREVIEW_ROWS) as i128)),
                (egui::Key::PageDown, (width * MAX_PREVIEW_ROWS) as i128),
            ] {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                    let moved =
                        (current as i128 + delta).clamp(0, size.saturating_sub(1) as i128) as u64;
                    next = Some(moved);
                }
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Home)) {
                next = Some(current / width as u64 * width as u64);
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::End)) {
                next = Some(
                    (current / width as u64 * width as u64 + (width - 1) as u64)
                        .min(size.saturating_sub(1)),
                );
            }
            if let Some(offset) = next {
                a.run = Some(Operation::HexInspect { file: id, offset });
            }
        }
        ui.horizontal_wrapped(|ui| {
            let span = (width * MAX_PREVIEW_ROWS) as u64;
            if button(ui, "Previous page", false, !busy && window.offset > 0, t, f) {
                a.run = Some(Operation::HexOpen {
                    file: id,
                    offset: window.offset.saturating_sub(span),
                    length: span as usize,
                });
            }
            let next = window.offset.saturating_add(window.bytes.len() as u64);
            if button(ui, "Next page", false, !busy && next < size, t, f) {
                a.run = Some(Operation::HexOpen {
                    file: id,
                    offset: next,
                    length: span as usize,
                });
            }
        });
        egui::CollapsingHeader::new("Selected byte inspector").default_open(!f.narrow).show(ui,|ui|{if let Some(offset)=result.selected{prose(ui,format!("Selected offset: {offset} · 0x{offset:x}"),t);}for field in &result.inspector{exact(ui,field.label,&field.exact,true,a,t,f);}prose(ui,"Only widths present in the remaining bytes are shown; missing bytes are never padded.",t);});
        egui::CollapsingHeader::new("Save hex dump").show(ui,|ui|{ui.horizontal_wrapped(|ui|{for(scope,label)in[(DumpScope::Page,"Current page"),(DumpScope::Range,"Range"),(DumpScope::Full,"Entire file")]{if choice(ui,label,s.hex.dump==scope,true,t,f){s.hex.dump=scope;}}});if s.hex.dump==DumpScope::Range{field(ui,"dump-start","Start offset (inclusive)",&mut s.hex.range_start,32,false,t,f);field(ui,"dump-end","End offset (exclusive)",&mut s.hex.range_end,32,false,t,f);}
            let range=match s.hex.dump{DumpScope::Page=>Ok((window.offset,window.offset+window.bytes.len()as u64)),DumpScope::Full=>Ok((0,size)),DumpScope::Range=>parse_endpoint(&s.hex.range_start,size).and_then(|start|parse_endpoint(&s.hex.range_end,size).and_then(|end|if end<start{Err("End must not precede start.".into())}else{Ok((start,end))}))};
            match range{Ok((start,end))=>{match core::hex::dump_upper_bound(end-start,width){Ok(estimated)=>prose(ui,format!("At most {estimated} output bytes. Save streams to a new destination and can be cancelled.",),t),Err(error)=>prose(ui,error.message,t)}if button(ui,"Choose destination and save dump",true,!busy&&!f.exports_busy,t,f){a.intents.push(Intent::Save(Export::HexDump{file:id,start,end,width}));}},Err(error)=>prose(ui,error,t)}
        });
    } else if button(ui, "Open byte preview", true, !busy, t, f) {
        a.run = Some(Operation::HexOpen {
            file: id,
            offset: 0,
            length: MAX_PREVIEW_ROWS * s.hex.bytes_per_row,
        });
    }
}
fn zip_workspace(
    ui: &mut Ui,
    s: &mut State,
    a: &mut Actions,
    t: &Theme,
    f: &Frame,
    external_export_busy: bool,
) {
    let busy = s.busy();
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [(ZipMode::Create, "Create"), (ZipMode::Extract, "Extract")] {
            if choice(ui, label, s.zip.mode == mode, !busy, t, f) && s.zip.mode != mode {
                s.switch_zip(mode);
            }
        }
    });
    if s.zip.mode == ZipMode::Create {
        a.changed |= field(
            ui,
            "zip-name",
            "Archive name",
            &mut s.zip.name,
            200,
            false,
            t,
            f,
        );
        batch_inputs(ui, s, a, t, f, true);
        title(ui, "Compression", t);
        ui.horizontal_wrapped(|ui| {
            for (level, label) in [(0, "Store"), (1, "Fast"), (6, "Balanced"), (9, "Smallest")] {
                if choice(ui, label, s.zip.level == level, !busy, t, f) {
                    s.zip.level = level;
                    a.changed = true;
                }
            }
        });
        prose(
            ui,
            "Relative folder structure and empty files are preserved. Duplicate or unsafe member names must be resolved before writing. Large members use ZIP64.",
            t,
        );
        if button(
            ui,
            "Choose destination and create ZIP",
            true,
            !busy && !external_export_busy && !s.files.is_empty() && !s.zip.name.trim().is_empty(),
            t,
            f,
        ) {
            a.run = Some(Operation::CreateZip {
                files: s.files.iter().map(|v| v.id).collect(),
                name: s.zip.name.clone(),
                level: s.zip.level,
            });
        }
    } else {
        if let Some(file) = &s.archive_file {
            file_info(ui, file, t);
        }
        ui.horizontal_wrapped(|ui| {
            pick_button(
                ui,
                if s.archive_file.is_some() {
                    "Change ZIP"
                } else {
                    "Choose ZIP"
                },
                SelectionTarget::Archive,
                false,
                false,
                !busy,
                a,
                t,
                f,
            );
            if button(
                ui,
                "Close ZIP",
                false,
                !busy && s.archive_file.is_some(),
                t,
                f,
            ) {
                s.confirmation = Some(Confirmation::CloseArchive);
            }
        });
        if !matches!(s.result, Some(ResultSet::Archive(_))) {
            if let Some(file) = &s.archive_file {
                if button(ui, "Inspect ZIP contents", true, !busy, t, f) {
                    a.run = Some(Operation::ArchiveOpen { file: file.id });
                }
            }
        }
        field(
            ui,
            "zip-filter",
            "Filter member names",
            &mut s.zip.filter,
            256,
            false,
            t,
            f,
        );
        filter_status(ui, s, FilterKind::Archive, a, t, f);
        if let Some(ResultSet::Archive(entries)) = &s.result {
            let visible = if s.zip.filter.is_empty() {
                entries.len()
            } else if s.filtered_ready(FilterKind::Archive) {
                s.filtered_archive.len()
            } else {
                0
            };
            prose(
                ui,
                format!(
                    "{} selected · {visible} visible · {} entries total",
                    s.zip.selected.len(),
                    entries.len()
                ),
                t,
            );
            ui.horizontal_wrapped(|ui| {
                if button(ui, "Select all", false, !busy, t, f) {
                    s.zip.selected = entries
                        .iter()
                        .filter(|e| !e.encrypted && e.unavailable.is_none())
                        .map(|e| e.index)
                        .collect();
                    s.zip.selected_bytes = entries
                        .iter()
                        .filter(|e| s.zip.selected.contains(&e.index))
                        .try_fold(0u64, |n, e| n.checked_add(e.size));
                }
                if button(ui, "Clear selection", false, !busy, t, f) {
                    s.zip.selected.clear();
                    s.zip.selected_bytes = Some(0);
                }
            });
            prose(
                ui,
                "Filtering does not change selection. Unsupported or unsafe entries cannot be extracted.",
                t,
            );
            egui::ScrollArea::vertical()
                .id_salt("zip-members")
                .max_height(if f.narrow { 260.0 } else { 390.0 })
                .show_rows(
                    ui,
                    if f.narrow { 110.0 } else { 80.0 },
                    visible,
                    |ui, range| {
                        for position in range {
                            let index = if s.zip.filter.is_empty() {
                                position
                            } else {
                                s.filtered_archive[position]
                            };
                            if let Some(entry) = entries.get(index) {
                                ui.push_id(entry.index, |ui| {
                                    let available = !entry.encrypted && entry.unavailable.is_none();
                                    let mut selected = s.zip.selected.contains(&entry.index);
                                    if checkbox(ui, &mut selected, &entry.path, available, t, f) {
                                        if selected && s.zip.selected.insert(entry.index) {
                                            s.zip.selected_bytes = s
                                                .zip
                                                .selected_bytes
                                                .and_then(|n| n.checked_add(entry.size));
                                        } else if !selected && s.zip.selected.remove(&entry.index) {
                                            s.zip.selected_bytes = s
                                                .zip
                                                .selected_bytes
                                                .and_then(|n| n.checked_sub(entry.size));
                                        }
                                    }
                                    prose(
                                        ui,
                                        format!(
                                            "{} bytes · packed {} · method {} · {}",
                                            entry.size,
                                            entry.compressed_size,
                                            entry.method,
                                            entry.modified.as_deref().unwrap_or("date unavailable")
                                        ),
                                        t,
                                    );
                                    if entry.encrypted {
                                        prose(
                                            ui,
                                            "Encrypted — password extraction is not supported.",
                                            t,
                                        );
                                    }
                                    if let Some(error) = &entry.unavailable {
                                        prose(ui, &error.message, t);
                                    }
                                    ui.separator();
                                });
                            }
                        }
                    },
                );
            let bytes = s.selected_bytes();
            prose(
                ui,
                match bytes {
                    Some(n) => {
                        format!("{n} declared bytes selected; expansion is checked while reading.")
                    }
                    None => "Selected byte count overflow; choose fewer entries.".into(),
                },
                t,
            );
            ui.horizontal_wrapped(|ui| {
                for (output, label) in [
                    (ExtractionOutput::Folder, "Save to folder"),
                    (ExtractionOutput::Zip, "As ZIP"),
                ] {
                    if choice(ui, label, s.zip.output == output, !busy, t, f) {
                        s.zip.output = output;
                    }
                }
            });
            egui::CollapsingHeader::new("Extraction limits").show(ui,|ui|{field(ui,"zip-budget","Maximum expanded bytes",&mut s.zip.expansion_budget,20,false,t,f);prose(ui,"Explicit total expansion budget, not a per-file opening cap. A new destination is required; traversal, unsafe links, CRC failures and collisions stop publication.",t);});
            let budget = s
                .zip
                .expansion_budget
                .parse::<u64>()
                .ok()
                .filter(|v| *v > 0);
            let enabled = !busy
                && !external_export_busy
                && !s.zip.selected.is_empty()
                && bytes.is_some()
                && budget.is_some();
            let label = if s.zip.output == ExtractionOutput::Folder {
                format!("Extract {} entries", s.zip.selected.len())
            } else {
                format!("Save {} selected entries as ZIP", s.zip.selected.len())
            };
            if button(ui, &label, true, enabled, t, f) {
                if let (Some(file), Some(budget)) = (&s.archive_file, budget) {
                    a.run = Some(Operation::Extract {
                        file: file.id,
                        members: s.zip.selected.iter().copied().collect(),
                        output: s.zip.output,
                        budget,
                    });
                }
            }
        }
    }
    if let Some(report) = &s.publication {
        ui.separator();
        title(ui, "Output created", t);
        exact(ui, "Destination", &report.destination, true, a, t, f);
        if let Some(warning) = &report.warning {
            title(ui, "Created with a storage warning", t);
            prose(ui, warning, t);
        }
        prose(
            ui,
            format!(
                "{} bytes · {} complete · {} failed · {} skipped",
                report.bytes, report.complete, report.failed, report.skipped
            ),
            t,
        );
    }
}
/// Theme and fonts are injected from native ui_kit/form_style by the host.
/// The parent provides the outer vertical scroll viewport and fixed tool header.
pub fn show(ui: &mut Ui, s: &mut State, frame: &Frame, theme: &Theme) -> Vec<Intent> {
    let mut a = Actions::default();
    let external_export_busy = frame.exports_busy;
    let effective_frame = Frame {
        narrow: frame.narrow,
        exports_busy: frame.exports_busy || s.busy() || s.error.is_some(),
        allow_paste_shortcut: frame.allow_paste_shortcut,
    };
    let frame = &effective_frame;
    ui.set_max_width(ui.available_width());
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("file-work-busy"), s.busy()));
    if frame.allow_paste_shortcut && ui.memory(|m| m.focused().is_none()) && !s.busy() {
        let paste = ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::V));
        if paste {
            let target = match s.route {
                Route::Hex => SelectionTarget::Hex,
                Route::Compare => SelectionTarget::CompareA,
                Route::Zip if s.zip.mode == ZipMode::Extract => SelectionTarget::Archive,
                _ => SelectionTarget::Batch,
            };
            a.intents.push(Intent::PasteFiles { target });
        }
    }
    let status_key = (
        s.current_ticket(),
        s.busy(),
        s.job.as_ref().is_some_and(|(_, p)| p.cancelling),
        s.error.clone(),
        s.notice.clone(),
    );
    let status_id = ui.id().with(("file-leading-status", s.instance));
    let previous = ui.data_mut(|data| {
        data.get_temp::<(Ticket, bool, bool, Option<String>, Option<String>)>(status_id)
    });
    let status = ui.scope(|ui| {
        progress(ui, s, &mut a, theme, frame);
        if let Some(error) = &s.error {
            title(ui, "Unable to complete this step", theme);
            ui.add(egui::Label::new(RichText::new(error).color(theme.error)).wrap());
            ui.separator();
        }
        if let Some(notice) = &s.notice {
            prose(ui, notice, theme);
        }
    });
    if previous.as_ref() != Some(&status_key)
        && (s.busy() || s.error.is_some() || s.notice.is_some())
    {
        ui.scroll_to_rect(status.response.rect, Some(egui::Align::TOP));
    }
    ui.data_mut(|data| data.insert_temp(status_id, status_key));
    confirmation(ui, s, &mut a, theme, frame);
    ui.add_enabled_ui(s.confirmation.is_none(), |ui| match s.route {
        Route::Hash => hashes(ui, s, &mut a, theme, frame),
        Route::Compare => compare(ui, s, &mut a, theme, frame),
        Route::Size | Route::Folder => metadata(ui, s, &mut a, theme, frame),
        Route::Hex => hex_view(ui, s, &mut a, theme, frame),
        Route::Zip => zip_workspace(ui, s, &mut a, theme, frame, external_export_busy),
    });
    if a.changed {
        if let Err(error) = s.changed() {
            s.error = Some(error);
        }
        a.intents
            .retain(|intent| !matches!(intent, Intent::Copy(_) | Intent::Save(_)));
    }
    if let Some(operation) = a.run.take() {
        let valid = match &operation {
            Operation::HashText { text, key } => {
                text.len() <= MAX_TEXT && key.as_ref().is_none_or(|k| k.len() <= 65536)
            }
            _ => true,
        };
        if !valid {
            s.error = Some("Text must fit 1 MiB and the secret key 64 KiB of UTF-8.".into());
            return a.intents;
        }
        match s.begin() {
            Ok(ticket) => a.intents.push(Intent::Start { ticket, operation }),
            Err(error) => s.error = Some(error),
        }
    }
    if a.retry_filter {
        s.retry_filter();
    }
    let filter_kind = match s.route {
        Route::Size | Route::Folder => Some(FilterKind::Metadata(s.summary)),
        Route::Zip if s.zip.mode == ZipMode::Extract => Some(FilterKind::Archive),
        _ => None,
    };
    if let Some(kind) = filter_kind {
        match s.ensure_filter(kind) {
            Ok(Some(request)) => a.intents.push(match kind {
                FilterKind::Archive => Intent::FilterArchive(request),
                FilterKind::Metadata(_) => Intent::FilterMetadata(request),
            }),
            Ok(None) => {}
            Err(error) => s.error = Some(error),
        }
    }
    a.intents
}
