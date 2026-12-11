//! Native reference results. The host owns queries, jobs, files and full exports.
//! This leaf only lays out an immutable result and returns explicit copy requests.
use egui::{Color32, RichText, Stroke, vec2};
use serde_json::Value;

const PAGE_SIZE: usize = 12;

pub(crate) fn supports(id: &str) -> bool {
    matches!(
        id,
        "ascii-table" | "http-status" | "http-headers-reference" | "mime-lookup"
    )
}

#[derive(Clone, Copy)]
pub(crate) struct Style {
    pub ink: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub surface: Color32,
    pub accent: Color32,
    pub mobile: bool,
}

#[derive(Default)]
pub(crate) struct State {
    pub raw: bool,
    page: usize,
    source: String,
    document: Option<Result<Document, String>>,
}

struct Column {
    key: String,
    label: String,
}

struct Document {
    columns: Vec<Column>,
    rows: Vec<Value>,
    total: usize,
    source: String,
    notes: Vec<String>,
    detection: Option<Value>,
}

impl State {
    fn prepare(&mut self, source: &str) {
        if self.document.is_some() && self.source == source {
            return;
        }
        self.source = source.to_owned();
        self.document = Some(Document::parse(source));
        self.page = 0;
    }

    /// Keep presentation controls separate from the exported reference data.
    #[cfg(test)]
    pub(crate) fn view_switch(&mut self, ui: &mut egui::Ui, style: Style) {
        ui.horizontal_wrapped(|ui| {
            self.view_buttons(ui, style);
            ui.label(
                RichText::new("Copy and Save include every match")
                    .small()
                    .color(style.muted),
            );
        });
    }

    /// Inline controls let the host share one result toolbar with Copy/Save.
    pub(crate) fn view_buttons(&mut self, ui: &mut egui::Ui, style: Style) {
        for (label, raw) in [("Entries", false), ("JSON", true)] {
            let response = ui.add(
                egui::Button::new(label)
                    .selected(self.raw == raw)
                    .min_size(vec2(64.0, if style.mobile { 48.0 } else { 34.0 })),
            );
            if response.clicked() {
                self.raw = raw;
            }
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        tool: &str,
        source: &str,
        style: Style,
        busy: bool,
    ) -> Option<String> {
        self.prepare(source);
        let Some(document) = self.document.as_ref() else {
            return None;
        };
        let document = match document {
            Ok(document) => document,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error);
                ui.label("Use JSON to inspect the complete result.");
                return None;
            }
        };
        let count = document.rows.len();
        let pages = count.div_ceil(PAGE_SIZE).max(1);
        self.page = self.page.min(pages - 1);
        let start = self.page * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(count);
        let summary = if count == 0 {
            "No matching entries".to_owned()
        } else if count == 1 {
            "1 matching entry".to_owned()
        } else {
            format!("{count} matching entries")
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(summary).size(15.0).strong().color(style.ink));
            if document.total > count {
                ui.label(
                    RichText::new(format!("of {} in this reference", document.total))
                        .color(style.muted),
                );
            }
        });
        if !document.source.is_empty() {
            ui.add(
                egui::Label::new(
                    RichText::new(&document.source)
                        .size(12.0)
                        .color(style.muted),
                )
                .wrap(),
            );
        }
        if let Some(detection) = &document.detection {
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "File: {}",
                        visible_text(detection["fileName"].as_str().unwrap_or("Selected file"))
                    ))
                    .strong()
                    .color(style.ink),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "{} bytes total · {} bytes inspected",
                        value_text(&detection["fileBytes"]),
                        value_text(&detection["inspectedBytes"])
                    ))
                    .small()
                    .color(style.muted),
                )
                .wrap(),
            );
            let detected = detection["mediaType"].as_str().unwrap_or("Not identified");
            let method = detection["method"].as_str().unwrap_or("unknown");
            let result_label = if method == "text-heuristic" {
                "Content hint"
            } else {
                "Content result"
            };
            ui.add(
                egui::Label::new(
                    RichText::new(format!("{result_label}: {detected}"))
                        .strong()
                        .color(style.ink),
                )
                .wrap()
                .selectable(true),
            );
            let method_label = match method {
                "signature" => "Signature check",
                "parsed-text" => "Parsed text",
                "text-heuristic" => "Text pattern",
                "empty" => "Empty file",
                _ => "No recognized pattern",
            };
            let confidence = detection["confidence"]
                .as_str()
                .unwrap_or("not established");
            ui.add(
                egui::Label::new(
                    RichText::new(format!("Method: {method_label} · Confidence: {confidence}"))
                        .small()
                        .color(style.muted),
                )
                .wrap(),
            );
            if detection["prefixOnly"].as_bool() == Some(true) {
                ui.add(egui::Label::new(RichText::new("Only the file prefix was inspected; this does not validate the complete file.").small().color(style.muted)).wrap());
            }
            if detection["extensionConflict"].as_bool() == Some(true) {
                ui.add(egui::Label::new(RichText::new("The filename extension suggests a different type from the detected content.").color(ui.visuals().warn_fg_color)).wrap());
            }
        }
        if count == 0 {
            ui.add_space(8.0);
            ui.add(egui::Label::new("Try a shorter query, change the lookup mode or clear the filters. An empty search browses the local reference.").wrap());
        }
        if pages > 1 {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if button(ui, "Previous entries", style, !busy && self.page > 0).clicked() {
                    self.page -= 1;
                }
                ui.label(
                    RichText::new(format!("{}–{end} of {count}", start + 1))
                        .monospace()
                        .color(style.muted),
                );
                if button(ui, "Next entries", style, !busy && self.page + 1 < pages).clicked() {
                    self.page += 1;
                }
            });
        }
        let mut copy = None;
        // Bound widget work without an inner wheel-scrolling region. The host's
        // form scroll owns gestures and reveals each detail's focused controls.
        ui.add_space(8.0);
        for (index, row) in document.rows.iter().enumerate().take(end).skip(start) {
            ui.push_id((tool, index), |ui| {
                ui.separator();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(0, 8))
                    .show(ui, |ui| {
                        let title = row_title(tool, row);
                        let subtitle = row_subtitle(tool, row);
                        ui.horizontal_top(|ui| {
                            if tool == "ascii-table" || tool == "http-status" {
                                let code = value_text(
                                    &row[if tool == "ascii-table" {
                                        "decimal"
                                    } else {
                                        "code"
                                    }],
                                );
                                let width = if style.mobile { 42.0 } else { 50.0 };
                                let response = ui.add_sized(
                                    [width, 30.0],
                                    egui::Label::new(
                                        RichText::new(code)
                                            .monospace()
                                            .size(16.0)
                                            .strong()
                                            .color(style.accent),
                                    ),
                                );
                                response.on_hover_text("Decimal code");
                            }
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width().max(0.0));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&title).size(14.0).strong().color(style.ink),
                                    )
                                    .wrap(),
                                );
                                if !subtitle.is_empty() && subtitle != title {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(subtitle).size(12.5).color(style.muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                        });
                        if tool == "http-headers-reference"
                            && let Some(description) = row["description"].as_str()
                            && !description.is_empty()
                        {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(description).size(13.0).color(style.ink),
                                )
                                .wrap(),
                            );
                        }
                        if tool == "ascii-table" {
                            ui.horizontal_wrapped(|ui| {
                                for (key, label) in
                                    [("hex", "Hex"), ("octal", "Oct"), ("binary", "Bin")]
                                {
                                    ui.label(
                                        RichText::new(format!("{label} {}", value_text(&row[key])))
                                            .monospace()
                                            .size(12.0)
                                            .color(style.muted),
                                    );
                                    ui.add_space(8.0);
                                }
                            });
                        }
                        if tool == "http-headers-reference"
                            && let (Some(name), Some(example)) =
                                (row["name"].as_str(), row["example"].as_str())
                            && !example.is_empty()
                        {
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(style.surface)
                                .inner_margin(8)
                                .corner_radius(4)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("{name}: {example}"))
                                                .monospace()
                                                .size(12.0)
                                                .color(style.ink),
                                        )
                                        .wrap()
                                        .selectable(true),
                                    );
                                });
                        }
                        let identity = row_identity(tool, row);
                        ui.add_space(4.0);
                        if let Some((label, accessible, value)) = primary_copy(tool, row) {
                            let response = button(ui, label, style, !busy);
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, !busy, &accessible)
                            });
                            if response.on_hover_text(&accessible).clicked() {
                                copy = Some(value);
                            }
                        }
                        let header = egui::CollapsingHeader::new("Details")
                            .id_salt((tool, &identity, "details"))
                            .show(ui, |ui| {
                                for column in &document.columns {
                                    let value = &row[&column.key];
                                    ui.add_space(4.0);
                                    if detail_row(ui, column, value, &identity, style, busy) {
                                        copy = Some(value_text(value));
                                    }
                                }
                            });
                        header.header_response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::DisclosureTriangle,
                                ui.is_enabled(),
                                format!("Details: {identity}"),
                            )
                        });
                        if header.header_response.has_focus() {
                            ui.painter().rect_stroke(
                                header.header_response.rect.expand(2.0),
                                4,
                                Stroke::new(1.5, style.accent),
                                egui::StrokeKind::Inside,
                            );
                        }
                    });
            });
        }
        if !document.notes.is_empty() {
            ui.add_space(8.0);
            ui.collapsing("Reference notes", |ui| {
                for note in &document.notes {
                    ui.add(
                        egui::Label::new(RichText::new(note).size(12.0).color(style.muted)).wrap(),
                    );
                }
            });
        }
        copy
    }
}

fn detail_row(
    ui: &mut egui::Ui,
    column: &Column,
    value: &Value,
    identity: &str,
    style: Style,
    busy: bool,
) -> bool {
    let raw = value_text(value);
    let shown = visible_text(&raw);
    let can_copy = !value.is_null() && !raw.is_empty();
    let width = ui.available_width();
    let copy_width = 56.0;
    let gap = 8.0;
    let narrow = style.mobile || width < 480.0;
    let mut copied = false;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        if narrow {
            let value_width = (width - copy_width - gap).max(40.0);
            ui.allocate_ui_with_layout(
                vec2(value_width, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(value_width);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&column.label)
                                .size(12.0)
                                .strong()
                                .color(style.muted),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(if shown.is_empty() {
                                "Not listed"
                            } else {
                                &shown
                            })
                            .size(13.0)
                            .color(style.ink),
                        )
                        .wrap()
                        .selectable(true),
                    );
                },
            );
        } else {
            let label_width = 112.0;
            ui.allocate_ui_with_layout(
                vec2(label_width, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(label_width);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&column.label)
                                .size(12.0)
                                .strong()
                                .color(style.muted),
                        )
                        .wrap(),
                    );
                },
            );
            let value_width = (width - label_width - copy_width - 2.0 * gap).max(40.0);
            ui.allocate_ui_with_layout(
                vec2(value_width, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(value_width);
                    ui.add(
                        egui::Label::new(
                            RichText::new(if shown.is_empty() {
                                "Not listed"
                            } else {
                                &shown
                            })
                            .size(13.0)
                            .color(style.ink),
                        )
                        .wrap()
                        .selectable(true),
                    );
                },
            );
        }
        if can_copy {
            ui.allocate_ui_with_layout(
                vec2(copy_width, 0.0),
                egui::Layout::right_to_left(egui::Align::Min),
                |ui| {
                    ui.set_min_width(copy_width);
                    let label = format!("Copy {} for {identity}", column.label);
                    let response = button(ui, "Copy", style, !busy);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, !busy, &label)
                    });
                    copied = response.on_hover_text(&label).clicked();
                },
            );
        }
    });
    copied
}

fn button(ui: &mut egui::Ui, label: &str, style: Style, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).size(12.0).color(style.ink))
            .fill(style.surface)
            .stroke(Stroke::new(1.0, style.line))
            .corner_radius(6)
            .wrap_mode(egui::TextWrapMode::Wrap)
            .min_size(vec2(0.0, if style.mobile { 48.0 } else { 34.0 })),
    )
}

impl Document {
    fn parse(source: &str) -> Result<Self, String> {
        if source.len() > 4 * 1024 * 1024 {
            return Err("This reference result exceeds the preview limit.".into());
        }
        let value: Value =
            serde_json::from_str(source).map_err(|_| "The reference result is not valid JSON.")?;
        let columns = value["columns"]
            .as_array()
            .ok_or("The reference result has no columns.")?;
        if columns.is_empty() || columns.len() > 16 {
            return Err("The reference result has an unsupported column layout.".into());
        }
        let columns = columns
            .iter()
            .map(|column| {
                Ok(Column {
                    key: column["key"]
                        .as_str()
                        .ok_or("A reference column has no key.")?
                        .to_owned(),
                    label: column["label"]
                        .as_str()
                        .ok_or("A reference column has no label.")?
                        .to_owned(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let rows = value["rows"]
            .as_array()
            .ok_or("The reference result has no rows.")?;
        if rows.len() > 10_000 || rows.iter().any(|row| !row.is_object()) {
            return Err("The reference result has an unsupported row layout.".into());
        }
        let count = value["count"]
            .as_u64()
            .ok_or("The reference result has no match count.")?;
        if count != rows.len() as u64 {
            return Err("The reference match count does not match its rows.".into());
        }
        let total = value["total"].as_u64().unwrap_or(count).max(count) as usize;
        let label = value["source"]["label"]
            .as_str()
            .unwrap_or("Local reference");
        let date = value["source"]["retrieved"].as_str().unwrap_or("");
        let source = if date.is_empty() {
            label.to_owned()
        } else {
            format!("{label} · snapshot {date}")
        };
        let notes = value["notes"]
            .as_array()
            .map(|notes| {
                notes
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let detection = value
            .get("detection")
            .filter(|value| value.is_object())
            .cloned();
        Ok(Self {
            columns,
            rows: rows.clone(),
            total,
            source,
            notes,
            detection,
        })
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(values) => values.iter().map(value_text).collect::<Vec<_>>().join(", "),
        _ => value.to_string(),
    }
}

fn visible_text(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                format!("U+{:04X}", u32::from(character))
            } else {
                character.to_string()
            }
        })
        .collect()
}

fn row_identity(tool: &str, row: &Value) -> String {
    let key = match tool {
        "ascii-table" => "decimal",
        "http-status" => "code",
        "http-headers-reference" => "name",
        _ => "media_type",
    };
    visible_text(&value_text(&row[key]))
}

fn row_title(tool: &str, row: &Value) -> String {
    let key = if tool == "mime-lookup" {
        "media_type"
    } else {
        "name"
    };
    let value = visible_text(&value_text(&row[key]));
    if value.is_empty() {
        row_identity(tool, row)
    } else {
        value
    }
}

fn row_subtitle(tool: &str, row: &Value) -> String {
    let keys: &[&str] = match tool {
        "ascii-table" | "http-status" => &["description"],
        "http-headers-reference" => &["category", "direction", "status"],
        _ => &["description", "extensions"],
    };
    keys.iter()
        .map(|key| visible_text(&value_text(&row[*key])))
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn primary_copy(tool: &str, row: &Value) -> Option<(&'static str, String, String)> {
    let identity = row_identity(tool, row);
    match tool {
        "ascii-table"
            if row["decimal"]
                .as_u64()
                .is_some_and(|code| (32..=126).contains(&code)) =>
        {
            Some((
                "Copy character",
                format!("Copy character {identity}"),
                value_text(&row["value"]),
            ))
        }
        "http-status" => Some((
            "Copy code",
            format!("Copy code {identity}"),
            value_text(&row["code"]),
        )),
        "http-headers-reference" => {
            let name = row["name"].as_str()?;
            let example = row["example"].as_str().unwrap_or("");
            if example.is_empty() {
                Some((
                    "Copy name",
                    format!("Copy field name {name}"),
                    name.to_owned(),
                ))
            } else {
                Some((
                    "Copy header",
                    format!("Copy header {name}"),
                    format!("{name}: {example}"),
                ))
            }
        }
        "mime-lookup" => {
            let media_type = row["media_type"].as_str()?;
            media_type.contains('/').then(|| {
                (
                    "Copy type",
                    format!("Copy type {media_type}"),
                    media_type.to_owned(),
                )
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };
    use polymath_local_tools::{self as core, Parameters};

    struct Fixture {
        tool: &'static str,
        output: String,
        view: State,
        copied: Option<String>,
        dark: bool,
        mobile: bool,
    }

    fn fixture(
        tool: &'static str,
        output: String,
        width: f32,
        dark: bool,
    ) -> Harness<'static, Fixture> {
        let mut harness = Harness::builder()
            .with_size(vec2(width, 720.0))
            .with_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            })
            .with_context_setup(|ctx| {
                crate::home_fonts::install(ctx);
                ctx.set_zoom_factor(1.25);
            })
            .build_ui_state(
                |ui, fixture: &mut Fixture| {
                    // Exact host neutral palette; the production host supplies these
                    // through Style. This harness tests the leaf, not host chrome.
                    let gray = Color32::from_gray;
                    let style = Style {
                        ink: gray(if fixture.dark { 240 } else { 25 }),
                        muted: gray(if fixture.dark { 172 } else { 102 }),
                        line: gray(if fixture.dark { 62 } else { 218 }),
                        surface: gray(if fixture.dark { 35 } else { 255 }),
                        accent: if fixture.dark {
                            Color32::from_rgb(107, 193, 215)
                        } else {
                            Color32::from_rgb(7, 102, 128)
                        },
                        mobile: fixture.mobile,
                    };
                    egui::Frame::new()
                        .inner_margin(16)
                        .fill(gray(if fixture.dark { 22 } else { 250 }))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.heading(
                                        core::find(fixture.tool)
                                            .expect("registered reference")
                                            .name,
                                    );
                                    ui.add_space(12.0);
                                    fixture.view.view_switch(ui, style);
                                    ui.add_space(12.0);
                                    if !fixture.view.raw {
                                        if let Some(text) = fixture.view.show(
                                            ui,
                                            fixture.tool,
                                            &fixture.output,
                                            style,
                                            false,
                                        ) {
                                            fixture.copied = Some(text);
                                        }
                                    } else {
                                        ui.label(
                                            "Full JSON remains owned by the host result editor.",
                                        );
                                    }
                                });
                        });
                },
                Fixture {
                    tool,
                    output,
                    view: State::default(),
                    copied: None,
                    dark,
                    mobile: width < 500.0,
                },
            );
        harness.set_size(vec2(width, 720.0));
        harness.set_render_cursor(false);
        harness.run_steps(4);
        harness
    }

    fn output(tool: &str, input: &str, parameters: &[(&str, &str)]) -> String {
        core::run(
            tool,
            input,
            &Parameters::from_iter(
                parameters
                    .iter()
                    .map(|(key, value)| (key.to_string(), value.to_string())),
            ),
        )
        .expect("reference fixture")
        .text
    }

    fn click(harness: &mut Harness<'_, Fixture>, label: &str) {
        harness.get_by_label(label).scroll_to_me();
        harness.run_steps(3);
        harness.get_by_label(label).click();
        harness.run_steps(3);
    }

    #[test]
    fn reference_malformed_records_are_rejected_without_partial_rows() {
        for value in [
            "not JSON",
            r#"{"columns":[],"rows":[]}"#,
            r#"{"columns":[{"key":"name","label":"Name"}],"rows":["wrong"],"count":1}"#,
            r#"{"columns":[{"key":"name","label":"Name"}],"rows":[],"count":3}"#,
        ] {
            assert!(Document::parse(value).is_err());
        }
    }

    #[test]
    fn reference_control_characters_are_visible_but_copy_values_are_exact() {
        let value = Value::String("\0\n\u{7f}".into());
        assert_eq!(visible_text(&value_text(&value)), "U+0000U+000AU+007F");
        assert_eq!(value_text(&value), "\0\n\u{7f}");
    }

    #[test]
    fn reference_changed_results_reset_page_without_changing_requested_view() {
        let json = r#"{"columns":[{"key":"name","label":"Name"}],"rows":[],"count":0,"total":128}"#;
        let mut state = State {
            raw: true,
            page: 7,
            ..Default::default()
        };
        state.prepare(json);
        assert_eq!(state.page, 0);
        assert!(state.raw);
        state.page = 2;
        state.prepare(json);
        assert_eq!(state.page, 2);
        state.prepare(&json.replace("128", "129"));
        assert_eq!(state.page, 0);
        assert!(state.raw);
    }

    #[test]
    fn reference_pagination_reaches_last_ascii_entry_and_disables_forward_action() {
        let mut harness = fixture("ascii-table", output("ascii-table", "", &[]), 800.0, false);
        assert!(harness.query_by_label("128 matching entries").is_some());
        for _ in 0..10 {
            click(&mut harness, "Next entries");
        }
        assert_eq!(harness.state().view.page, 10);
        assert!(
            harness
                .get_by_role_and_label(Role::Button, "Next entries")
                .accesskit_node()
                .is_disabled()
        );
        assert!(harness.query_by_label("Details: 127").is_some());
        click(&mut harness, "Previous entries");
        assert_eq!(harness.state().view.page, 9);
        harness.state_mut().output = output("ascii-table", "65", &[("query_kind", "Decimal")]);
        harness.run_steps(3);
        assert_eq!(harness.state().view.page, 0);
        assert!(harness.query_by_label("1 matching entry").is_some());
        assert!(harness.query_by_label("Next entries").is_none());
    }

    #[test]
    fn reference_details_copy_character_exactly_and_json_toggle_preserves_result() {
        for (width, dark) in [(960.0, false), (360.0, true)] {
            let source = output("ascii-table", "A", &[("query_kind", "Character")]);
            let mut harness = fixture("ascii-table", source.clone(), width, dark);
            click(&mut harness, "Details: 65");
            let value: Value = serde_json::from_str(&source).unwrap();
            let column = value["columns"]
                .as_array()
                .unwrap()
                .iter()
                .find(|column| column["key"] == "character")
                .unwrap();
            let label = format!("Copy {} for 65", column["label"].as_str().unwrap());
            click(&mut harness, &label);
            assert_eq!(harness.state().copied.as_deref(), Some("A"));
            assert_eq!(harness.state().output, source);
            click(&mut harness, "JSON");
            assert!(harness.state().view.raw);
            click(&mut harness, "Entries");
            assert!(!harness.state().view.raw);
            assert_eq!(harness.state().output, source);
        }
    }

    #[test]
    fn reference_primary_copy_uses_complete_headers_and_actual_printable_characters() {
        let source = output("http-headers-reference", "Content-Type", &[]);
        let mut harness = fixture("http-headers-reference", source, 360.0, true);
        click(&mut harness, "Copy header Content-Type");
        assert_eq!(
            harness.state().copied.as_deref(),
            Some("Content-Type: text/plain; charset=utf-8")
        );
        let source = output("ascii-table", " ", &[("query_kind", "Character")]);
        let mut harness = fixture("ascii-table", source, 360.0, true);
        click(&mut harness, "Copy character 32");
        assert_eq!(harness.state().copied.as_deref(), Some(" "));
        let value: Value =
            serde_json::from_str(&output("ascii-table", "0", &[("query_kind", "Decimal")]))
                .unwrap();
        assert!(primary_copy("ascii-table", &value["rows"][0]).is_none());
    }

    #[test]
    fn reference_page_navigation_works_from_keyboard_focus() {
        let mut harness = fixture("ascii-table", output("ascii-table", "", &[]), 960.0, false);
        harness
            .get_by_role_and_label(Role::Button, "Next entries")
            .focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert_eq!(harness.state().view.page, 1);
    }

    #[test]
    fn reference_empty_and_malformed_results_explain_recovery() {
        let mut harness = fixture(
            "http-status",
            output("http-status", "unmatched-synthetic-reference", &[]),
            360.0,
            true,
        );
        assert!(harness.query_by_label("No matching entries").is_some());
        assert!(harness.query_by_label("Next entries").is_none());
        harness.state_mut().output = "not-json".into();
        harness.run_steps(3);
        assert!(
            harness
                .query_by_label("The reference result is not valid JSON.")
                .is_some()
        );
        assert!(
            harness
                .query_by_label("Use JSON to inspect the complete result.")
                .is_some()
        );
    }

    #[test]
    fn reference_file_conflict_is_visible_and_never_relabelled_as_extension_detection() {
        let result = core::inspect_mime_bytes(b"%PDF-1.7\n", "synthetic.png", 80_000).unwrap();
        let harness = fixture("mime-lookup", result.text, 360.0, true);
        assert!(
            harness
                .query_by_label("Content result: application/pdf")
                .is_some()
        );
        assert!(
            harness
                .query_by_label(
                    "The filename extension suggests a different type from the detected content."
                )
                .is_some()
        );
        assert!(
            harness
                .query_by_label(
                    "Only the file prefix was inspected; this does not validate the complete file."
                )
                .is_some()
        );
    }

    #[test]
    fn reference_text_pattern_is_presented_as_a_hint_with_its_confidence() {
        let bytes = b"A short local note.";
        let result = core::inspect_mime_bytes(bytes, "sample", bytes.len() as u64).unwrap();
        let value: Value = serde_json::from_str(&result.text).unwrap();
        assert_eq!(value["detection"]["method"], "text-heuristic");
        let harness = fixture("mime-lookup", result.text, 360.0, true);
        assert!(harness.query_by_label("Content hint: text/plain").is_some());
        let confidence = value["detection"]["confidence"].as_str().unwrap();
        assert!(
            harness
                .query_by_label(&format!("Method: Text pattern · Confidence: {confidence}"))
                .is_some()
        );
    }

    #[test]
    fn reference_details_keep_long_types_and_compact_copy_actions_inside_the_viewport() {
        for (tool, query, params) in [
            ("ascii-table", "A", vec![("query_kind", "Character")]),
            ("http-status", "404", vec![]),
            ("http-headers-reference", "Content-Security-Policy", vec![]),
            (
                "mime-lookup",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                vec![],
            ),
        ] {
            let source = output(tool, query, &params);
            let value: Value = serde_json::from_str(&source).unwrap();
            let first = value["rows"].as_array().unwrap().first().unwrap();
            for (width, dark) in [(960.0, false), (360.0, true)] {
                let mut harness = fixture(tool, source.clone(), width, dark);
                click(
                    &mut harness,
                    &format!("Details: {}", row_identity(tool, first)),
                );
                let identity = row_identity(tool, first);
                let columns = value["columns"].as_array().unwrap();
                let copy_positions: Vec<f32> = columns
                    .iter()
                    .take(2)
                    .map(|column| {
                        let label =
                            format!("Copy {} for {identity}", column["label"].as_str().unwrap());
                        harness
                            .get_by_role_and_label(Role::Button, label.as_str())
                            .rect()
                            .left()
                    })
                    .collect();
                assert!(
                    (copy_positions[0] - copy_positions[1]).abs() < 0.5,
                    "{tool} {width}: detail copy actions must share one column: {copy_positions:?}"
                );
                let bounds = harness.ctx.content_rect();
                for role in [Role::Button, Role::Label, Role::DisclosureTriangle] {
                    for node in harness.query_all_by_role(role) {
                        let rect = node.rect();
                        assert!(
                            rect.left() >= bounds.left() - 0.5
                                && rect.right() <= bounds.right() + 0.5,
                            "{tool} {width}: horizontal overflow for {role:?}: {rect:?} versus {bounds:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "Explicit bounded GPU reference component captures; no native app or file dialogs"]
    fn reference_capture_four_tools_and_recovery_states() {
        use std::{path::PathBuf, time::Instant};
        let out = PathBuf::from(
            std::env::var_os("POLYMATH_REFERENCE_CAPTURE_DIR").expect("fresh capture directory"),
        );
        assert!(out.is_absolute());
        std::fs::create_dir(&out).expect("capture evidence must be new");
        let started = Instant::now();
        let mut images = Vec::new();
        let mut bytes = 0;
        for (id, query, parameters) in [
            ("ascii-table", "A", vec![("query_kind", "Character")]),
            ("http-status", "404", vec![]),
            ("http-headers-reference", "Content-Type", vec![]),
            ("mime-lookup", "image/png", vec![]),
        ] {
            for (width, dark, profile) in [
                (960.0, false, "desktop-light"),
                (360.0, true, "narrow-dark"),
            ] {
                let source = output(id, query, &parameters);
                let mut harness = fixture(id, source.clone(), width, dark);
                let value: Value = serde_json::from_str(&source).unwrap();
                let first = value["rows"]
                    .as_array()
                    .unwrap()
                    .first()
                    .expect("at least one matching reference");
                let identity = row_identity(id, first);
                click(&mut harness, &format!("Details: {identity}"));
                // Captures start at the real result header; further detail fields
                // scroll normally and are covered by exact-copy behavioral checks.
                harness
                    .get_by_label(core::find(id).unwrap().name)
                    .scroll_to_me();
                harness.run_steps(3);
                let name = format!("{id}-{profile}.png");
                let path = out.join(&name);
                harness.render().expect("GPU render").save(&path).unwrap();
                let size = std::fs::metadata(&path).unwrap().len();
                bytes += size;
                images.push(serde_json::json!({"file":name,"bytes":size,"tool":id,"profile":profile,"query":query,"count":value["count"],"pixels_per_point":harness.ctx.pixels_per_point(),"review":"pending"}));
                assert!(bytes < 12 * 1024 * 1024, "bounded capture storage");
                assert!(started.elapsed().as_secs() < 90, "bounded capture time");
            }
        }
        for (name, source) in [
            (
                "empty",
                output("mime-lookup", "synthetic-no-such-mime", &[]),
            ),
            ("invalid-result", "not-json".into()),
            (
                "file-conflict",
                core::inspect_mime_bytes(b"%PDF-1.7\n", "synthetic.png", 80_000)
                    .unwrap()
                    .text,
            ),
        ] {
            let mut harness = fixture("mime-lookup", source, 360.0, true);
            let name = format!("mime-lookup-{name}-narrow-dark.png");
            let path = out.join(&name);
            harness
                .render()
                .expect("GPU recovery render")
                .save(&path)
                .unwrap();
            let size = std::fs::metadata(&path).unwrap().len();
            bytes += size;
            images.push(serde_json::json!({"file":name,"bytes":size,"review":"pending"}));
            assert!(bytes < 12 * 1024 * 1024, "bounded capture storage");
        }
        std::fs::write(out.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"rendered_pending_review","scope":"Actual reference result leaf with actual core outputs in a GPU harness at125%; excludes full host query forms, native OS input and file pickers.","captures":images,"bytes":bytes})).unwrap()).unwrap();
    }
}
