//! Stateless presentation hints. Drafts and complete results stay with Utilities.
use super::*;

/// Reuse the host's bundled weights without changing editor font definitions.
pub(super) fn weighted(
    ui: &egui::Ui,
    text: impl Into<String>,
    size: f32,
    semibold: bool,
) -> RichText {
    let text = RichText::new(text).size(size);
    if crate::home_fonts::ready(ui.ctx()) {
        text.font(if semibold {
            crate::home_fonts::heading(size)
        } else {
            crate::home_fonts::medium(size)
        })
    } else if semibold {
        text.strong()
    } else {
        text
    }
}

/// Shared form chrome; no tool state or generated values are changed here.
pub(super) fn secondary_button(
    ui: &mut egui::Ui,
    label: &str,
    dark: bool,
    mobile: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let text = weighted(ui, label, if mobile { 14.0 } else { 12.0 }, false).color(colors.ink);
    let icon = match label {
        "Copy result" | "Copy words" => Some("copy"),
        "Save result" | "Save PNG" | "Save SVG" => Some("file-down"),
        "Use as input" => Some("rotate-ccw"),
        "Import text file" => Some("file-input"),
        _ => None,
    };
    let button = if let Some(icon) = icon {
        egui::Button::image_and_text(crate::icons::image(icon, 14.0, colors.muted), text)
    } else {
        egui::Button::new(text)
    };
    let response = ui.add(
        button
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(colors.surface)
            .stroke(egui::Stroke::new(1.0, colors.line))
            .corner_radius(6)
            .min_size(vec2(0.0, if mobile { 48.0 } else { 36.0 })),
    );
    input_outline(ui, &response, dark);
    response
}

/// Header actions retain accessible names and touch targets without a large desktop row.
pub(super) fn header_button(
    ui: &mut egui::Ui,
    label: &str,
    dark: bool,
    mobile: bool,
    enabled: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let icon = match label {
        "All utilities" => "chevron-left",
        "Add favorite" | "Remove favorite" => "star",
        _ => "rotate-ccw",
    };
    let tint = if label == "Remove favorite" {
        Workspace::Utilities.accent(dark)
    } else {
        colors.muted
    };
    let response = ui.add_enabled(
        enabled,
        egui::Button::image_and_text(
            crate::icons::image(icon, 14.0, tint),
            weighted(ui, label, if mobile { 14.0 } else { 12.0 }, false).color(tint),
        )
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::NONE)
        .corner_radius(6)
        .min_size(vec2(0.0, if mobile { 48.0 } else { 32.0 })),
    );
    if response.has_focus() {
        input_outline(ui, &response, dark);
    }
    response
}

pub(super) fn tool_heading(ui: &mut egui::Ui, tool: &Tool, dark: bool) {
    let colors = ui_kit::chrome(dark);
    if reference::supports(tool.id) || codes::supports(tool.id) {
        ui.add(egui::Label::new(weighted(ui, tool.name, 18.0, true).color(colors.ink)).wrap())
            .on_hover_text(tool.description);
        if codes::supports(tool.id) && ui.available_width() < 500.0 {
            return;
        }
        let summary = tool
            .description
            .split_once(". ")
            .map_or(tool.description, |(first, _)| first);
        ui.add(egui::Label::new(RichText::new(summary).size(12.0).color(colors.muted)).wrap());
        return;
    }
    let (category, icon) = match tool.category {
        "Text" => ("Text & writing", "type"),
        "Data" => ("Structured data", "rows-3"),
        "Developer" => ("Code & web", "code-xml"),
        "Calculators" => ("Math & conversions", "ruler"),
        "Design" => ("Design", "palette"),
        "Security" => ("Security & privacy", "shield-check"),
        "Business" => ("Business & money", "tag"),
        other => (other, "wrench"),
    };
    ui.horizontal_top(|ui| {
        let (rect, badge) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
        badge.on_hover_text(category);
        ui.painter().rect_filled(
            rect,
            8,
            Workspace::Utilities
                .accent(dark)
                .gamma_multiply(if dark { 0.16 } else { 0.08 }),
        );
        crate::icons::paint(ui, rect, icon, 18.0, Workspace::Utilities.accent(dark));
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.add(egui::Label::new(weighted(ui, tool.name, 20.0, true).color(colors.ink)).wrap());
        });
    });
    let summary = tool
        .description
        .split_once(". ")
        .map(|(first, _)| first)
        .unwrap_or(tool.description);
    ui.add(egui::Label::new(RichText::new(summary).size(12.0).color(colors.muted)).wrap());
    if summary.len() < tool.description.len() {
        ui.collapsing("About this tool", |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(tool.description)
                        .size(12.0)
                        .color(colors.muted),
                )
                .wrap(),
            );
        });
    }
}

pub(super) fn section_heading(ui: &mut egui::Ui, label: &str, dark: bool) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    ui.horizontal(|ui| {
        ui.add(crate::icons::image(
            match label {
                "Result" => "file-check",
                "Options" => "sliders-horizontal",
                _ => "text-cursor-input",
            },
            16.0,
            Workspace::Utilities.accent(dark),
        ));
        ui.label(weighted(ui, label, 15.0, true).color(colors.ink))
    })
    .inner
}

pub(super) fn input_font(ui: &egui::Ui, tool: &Tool) -> egui::FontId {
    if tool.category == "Text" && !matches!(tool.id, "markdown-link-extractor" | "strip-html-tags")
    {
        egui::TextStyle::Body.resolve(ui.style())
    } else {
        egui::TextStyle::Monospace.resolve(ui.style())
    }
}

pub(super) fn output_font(ui: &egui::Ui, tool: &Tool, output: &Output) -> egui::FontId {
    if output.extension == "txt" && tool.category == "Text" {
        egui::TextStyle::Body.resolve(ui.style())
    } else {
        egui::TextStyle::Monospace.resolve(ui.style())
    }
}

pub(super) fn single_line_input(tool: &Tool) -> bool {
    if tool.input_label.is_empty() {
        return false;
    }
    if reference::supports(tool.id) {
        return true;
    }
    match tool.category {
        "Calculators" => !matches!(
            tool.id,
            "average-calculator"
                | "weighted-average"
                | "gcd-lcm"
                | "percentile-calculator"
                | "standard-deviation"
                | "statistics-calculator"
        ),
        "Design" => tool.id != "mesh-gradient-generator",
        _ => matches!(
            tool.id,
            "query-string-parser"
                | "url-parser"
                | "utm-builder"
                | "utm-cleaner"
                | "semver-parser"
                | "semver-calculator"
                | "chmod-calculator"
                | "conventional-commit"
                | "git-branch-name"
                | "curl-generator"
                | "fetch-generator"
                | "axios-generator"
                | "httpie-generator"
                | "github-url-parser"
                | "url-cleaner"
                | "ip-converter"
                | "subnet-calculator"
                | "cidr-splitter"
                | "ipv6-calculator"
        ),
    }
}

pub(super) fn input_rows(tool: &Tool, mobile: bool) -> usize {
    if single_line_input(tool) {
        1
    } else if mobile {
        5
    } else {
        8
    }
}

pub(super) fn field_visible(tool: &Tool, key: &str, params: &Parameters) -> bool {
    match (tool.id, key) {
        ("thread-splitter", "limit") => core::parameter(params, "platform", "X") == "Custom",
        ("semver-calculator", "other") => {
            core::parameter(params, "operation", "Bump patch") == "Compare precedence"
        }
        ("time-calculator", "clock_day") => {
            core::parameter(params, "operation", "Clock difference") == "Clock difference"
        }
        _ => true,
    }
}

/// Keep field keys stable while explaining how each operation interprets them.
pub(super) fn field_label<'a>(tool: &Tool, field: &'a core::Field, params: &Parameters) -> &'a str {
    if tool.id == "time-calculator" {
        match (
            core::parameter(params, "operation", "Clock difference"),
            field.key,
        ) {
            ("Clock difference" | "Shift clock", "first") => {
                return "Start clock (H:MM:SS, 0–23 hours)";
            }
            ("Clock difference", "second") => return "End clock (H:MM:SS, 0–23 hours)",
            ("Shift clock", "second") => return "Signed offset (H:MM:SS)",
            ("Add durations" | "Subtract durations", "first") => {
                return "First signed duration (H:MM:SS)";
            }
            ("Add durations" | "Subtract durations", "second") => {
                return "Second signed duration (H:MM:SS)";
            }
            _ => {}
        }
    }
    field.label
}

fn primary_metric(id: &str) -> Option<&'static str> {
    Some(match id {
        "simple-interest" | "compound-interest" | "sip-calculator" => "final_balance",
        "cagr-calculator" => "cagr_percent",
        "inflation-calculator" => "future_equivalent_cost",
        "rule-of-72" => "approximate_doubling_years",
        "savings-goal" => "monthly_contribution_estimate",
        "conversion-rate" => "conversion_percent",
        "ctr-calculator" => "ctr_percent",
        "revenue-calculator" => "gross_revenue",
        "roas-calculator" => "roas_percent",
        "roi-calculator" => "roi_percent",
        "salary-calculator" => "annual_gross",
        "freelance-rate-calculator" => "required_hourly_rate",
        "age-calculator" => "years",
        "amount-in-words" => "words",
        "time-calculator" => "duration",
        "vat-calculator" => "tax",
        _ => return None,
    })
}

fn readable_key(key: &str) -> String {
    let spaced = key
        .split('_')
        .map(|word| match word {
            "roi" => "ROI",
            "roas" => "ROAS",
            "cagr" => "CAGR",
            "ctr" => "CTR",
            "cpc" => "CPC",
            "cpm" => "CPM",
            "percent" => "(%)",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn valid_words(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 512 && !text.chars().any(char::is_control)
}

/// Copy only the generated phrase; the complete JSON result remains separate.
pub(super) fn copyable_words(tool: &Tool, output: &Output) -> Option<String> {
    if tool.id != "amount-in-words" || output.extension != "json" || output.text.len() > 64 * 1024 {
        return None;
    }
    let serde_json::Value::Object(values) = serde_json::from_str(&output.text).ok()? else {
        return None;
    };
    let text = values.get("words")?.as_str()?;
    valid_words(text).then(|| text.to_owned())
}

fn summary_rows(tool: &Tool, output: &Output) -> Vec<(String, String)> {
    if !matches!(tool.category, "Calculators" | "Business")
        || output.extension != "json"
        || output.text.len() > 64 * 1024
    {
        return Vec::new();
    }
    let Ok(serde_json::Value::Object(values)) = serde_json::from_str(&output.text) else {
        return Vec::new();
    };
    let mut values: Vec<_> = values.into_iter().collect();
    values.sort_by_key(|(key, _)| usize::from(Some(key.as_str()) != primary_metric(tool.id)));
    values
        .into_iter()
        .filter_map(|(key, value)| {
            if key.is_empty()
                || key.len() > 96
                || matches!(
                    key.as_str(),
                    "formula"
                        | "formulas"
                        | "assumptions"
                        | "rounding"
                        | "limitation"
                        | "limitations"
                        | "convention"
                        | "calendar_rule"
                )
            {
                return None;
            }
            let text = match value {
                serde_json::Value::Number(number) => number.to_string(),
                serde_json::Value::Bool(flag) => if flag { "Yes" } else { "No" }.to_owned(),
                serde_json::Value::String(text)
                    if tool.id == "amount-in-words" && key == "words" =>
                {
                    if !valid_words(&text) {
                        return None;
                    }
                    text
                }
                serde_json::Value::String(text)
                    if !text.is_empty() && text.len() <= 160 && !text.contains(['\n', '\r']) =>
                {
                    text
                }
                _ => return None,
            };
            Some((readable_key(&key), text))
        })
        .take(12)
        .collect()
}

#[derive(Debug, PartialEq)]
struct MarkdownOverview {
    count: usize,
    references: usize,
    rows: Vec<(String, String)>,
}

fn excerpt(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut result: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        result.push('…');
    }
    result
}

fn markdown_overview(tool: &Tool, output: &Output) -> Option<MarkdownOverview> {
    if tool.id != "markdown-link-extractor"
        || output.extension != "json"
        || output.text.len() > 64 * 1024
    {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(&output.text).ok()?;
    let items = value.get("items")?.as_array()?;
    let references = value.get("reference_definitions")?.as_array()?.len();
    if value.get("count")?.as_u64()? != items.len() as u64 {
        return None;
    }
    let rows = items
        .iter()
        .take(3)
        .map(|item| {
            let text = item.get("text")?.as_str()?;
            let kind = item.get("kind")?.as_str()?;
            let text = if text.is_empty() {
                if kind == "image" { "Image" } else { "Link" }
            } else {
                text
            };
            Some((
                excerpt(text, 96),
                excerpt(item.get("destination")?.as_str()?, 192),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(MarkdownOverview {
        count: items.len(),
        references,
        rows,
    })
}

fn markdown_overview_ui(ui: &mut egui::Ui, overview: MarkdownOverview, dark: bool) {
    let colors = ui_kit::chrome(dark);
    ui.add(
        egui::Label::new(
            weighted(
                ui,
                format!(
                    "{} extracted {} · {} reference {}",
                    overview.count,
                    if overview.count == 1 { "item" } else { "items" },
                    overview.references,
                    if overview.references == 1 {
                        "definition"
                    } else {
                        "definitions"
                    }
                ),
                13.0,
                true,
            )
            .color(colors.ink),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    for (label, destination) in overview.rows {
        ui.add(
            egui::Label::new(weighted(ui, label, 13.0, false).color(colors.ink))
                .wrap()
                .selectable(true),
        );
        // Destinations are selectable text, never browser actions or live links.
        ui.add(
            egui::Label::new(RichText::new(destination).monospace().color(colors.muted))
                .wrap()
                .selectable(true),
        );
        ui.add_space(4.0);
    }
    ui.add(
        egui::Label::new(
            RichText::new("Up to 3 shortened entries shown. Complete JSON is below.")
                .small()
                .color(colors.muted),
        )
        .wrap(),
    );
    ui.add_space(8.0);
}

#[derive(Debug, serde::Deserialize)]
struct ThreadPost {
    index: usize,
    text: String,
    count: usize,
}

#[derive(Debug, serde::Deserialize)]
struct ThreadOverview {
    count: usize,
    limit: usize,
    counting: String,
    posts: Vec<ThreadPost>,
}

#[derive(Clone)]
struct ThreadPreviewState {
    source: std::sync::Arc<str>,
    model: Option<std::sync::Arc<ThreadOverview>>,
    page: usize,
}

fn parse_thread_overview(output: &Output) -> Option<ThreadOverview> {
    if output.extension != "json" || output.text.len() > core::MAX_OUTPUT_BYTES {
        return None;
    }
    let model: ThreadOverview = serde_json::from_str(&output.text).ok()?;
    if model.count != model.posts.len()
        || model.posts.len() > 1000
        || (model.counting.is_empty()
            || model.counting.len() > 120
            || model.counting.chars().any(char::is_control))
        || model.limit == 0
        || model.posts.iter().enumerate().any(|(i, post)| {
            post.index != i + 1 || post.count > model.limit || post.text.is_empty()
        })
    {
        return None;
    }
    Some(model)
}

fn thread_page_button(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    dark: bool,
    mobile: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let response = ui.add_enabled(
        enabled,
        egui::Button::new(weighted(ui, label, 13.0, false).color(colors.ink))
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(colors.surface)
            .stroke(egui::Stroke::new(1.0, colors.line))
            .corner_radius(6)
            .min_size(vec2(0.0, if mobile { 48.0 } else { 36.0 })),
    );
    input_outline(ui, &response, dark);
    response
}

/// One transient cache, never preferences. Copy keeps the numbered post exact.
/// Every page contains at most three bounded scroll views; full JSON stays below.
pub(super) fn thread_overview(
    ui: &mut egui::Ui,
    tool: &Tool,
    output: Option<&Output>,
    dark: bool,
    mobile: bool,
    busy: bool,
) -> Option<usize> {
    let cache_id = egui::Id::unique("utility-thread-overview");
    let Some(output) = output.filter(|output| {
        tool.id == "thread-splitter"
            && output.extension == "json"
            && output.text.len() <= core::MAX_OUTPUT_BYTES
    }) else {
        ui.ctx()
            .data_mut(|data| data.remove::<ThreadPreviewState>(cache_id));
        return None;
    };
    let mut state = ui
        .ctx()
        .data(|data| data.get_temp::<ThreadPreviewState>(cache_id))
        .filter(|state| {
            state.source.len() == output.text.len() && state.source.as_ref() == output.text
        })
        .unwrap_or_else(|| ThreadPreviewState {
            source: std::sync::Arc::from(output.text.as_str()),
            model: parse_thread_overview(output).map(std::sync::Arc::new),
            page: 0,
        });
    let Some(model) = state.model.as_ref() else {
        ui.ctx().data_mut(|data| data.insert_temp(cache_id, state));
        return None;
    };
    let colors = ui_kit::chrome(dark);
    ui.add(
        egui::Label::new(
            weighted(
                ui,
                format!(
                    "{} {} · limit {}",
                    model.count,
                    if model.count == 1 { "post" } else { "posts" },
                    model.limit
                ),
                13.0,
                true,
            )
            .color(colors.ink),
        )
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            RichText::new(format!(
                "Counting: {}. Counts include numbering.",
                model.counting
            ))
            .small()
            .color(colors.muted),
        )
        .wrap(),
    );
    let pages = model.posts.len().div_ceil(3).max(1);
    state.page = state.page.min(pages - 1);
    if pages > 1 {
        ui.horizontal_wrapped(|ui| {
            if thread_page_button(ui, "Previous posts", state.page > 0, dark, mobile).clicked() {
                state.page -= 1;
            }
            if thread_page_button(ui, "Next posts", state.page + 1 < pages, dark, mobile).clicked()
            {
                state.page += 1;
            }
        });
        ui.label(
            RichText::new(format!("Page {} of {pages}", state.page + 1))
                .small()
                .color(colors.muted),
        );
    }
    let mut copied = None;
    for post in model.posts.iter().skip(state.page * 3).take(3) {
        ui.add_space(6.0);
        ui.separator();
        ui.add(
            egui::Label::new(
                weighted(
                    ui,
                    format!("Post {} · {} / {}", post.index, post.count, model.limit),
                    13.0,
                    true,
                )
                .color(colors.ink),
            )
            .wrap(),
        );
        let post_view = egui::ScrollArea::vertical()
            .id_salt(("thread-post", post.index))
            .max_height(160.0)
            // The post may begin below the outer form's visible viewport.
            // Keep a nonzero viewport so egui lays out its selectable text.
            .min_scrolled_height(32.0)
            .show(ui, |ui| {
                // Widget creation consumes AccessKit's request. Capture it before
                // adding this label; the nested scroller then handles the text,
                // while the outer form must also reveal the post's viewport.
                let label_id = ui.next_auto_id();
                let reveal_post = ui.input(|input| {
                    input.has_accesskit_action_request(
                        label_id,
                        egui::accesskit::Action::ScrollIntoView,
                    )
                });
                ui.add(
                    egui::Label::new(RichText::new(&post.text).color(colors.ink))
                        .wrap()
                        .selectable(true),
                );
                reveal_post
            });
        if post_view.inner {
            ui.scroll_to_rect_animation(
                post_view.inner_rect,
                Some(egui::Align::Center),
                egui::style::ScrollAnimation::none(),
            );
        }
        #[cfg(test)]
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::unique(("utility-thread-post-clip", post.index)),
                post_view.inner_rect.intersect(ui.clip_rect()),
            )
        });
        if thread_page_button(
            ui,
            &format!("Copy post {}", post.index),
            !busy,
            dark,
            mobile,
        )
        .clicked()
        {
            ui.ctx().copy_text(post.text.clone());
            copied = Some(post.index);
        }
    }
    ui.add_space(6.0);
    ui.add(egui::Label::new(RichText::new("Post previews scroll when needed. Copy a post for its complete text; Copy result and Save result keep the complete JSON.").small().color(colors.muted)).wrap());
    ui.add_space(8.0);
    ui.ctx().data_mut(|data| data.insert_temp(cache_id, state));
    copied
}

/// A short read-only overview; the caller must retain the complete raw result.
pub(super) fn result_overview(ui: &mut egui::Ui, tool: &Tool, output: &Output, dark: bool) -> bool {
    if let Some(overview) = markdown_overview(tool, output) {
        markdown_overview_ui(ui, overview, dark);
        return true;
    }
    let rows = summary_rows(tool, output);
    if rows.is_empty() {
        return false;
    }
    let colors = ui_kit::chrome(dark);
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 18.0;
        ui.spacing_mut().item_spacing.y = 4.0;
        let primary = primary_metric(tool.id).map(readable_key);
        for (label, value) in rows {
            if (tool.id == "amount-in-words" && label == "Words")
                || primary.as_ref() == Some(&label)
            {
                ui.label(RichText::new(label).color(colors.muted));
                ui.add(
                    egui::Label::new(weighted(ui, value, 24.0, true).color(colors.ink))
                        .wrap()
                        .selectable(true)
                        .halign(egui::Align::Min),
                );
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                continue;
            }
            ui.columns(2, |columns| {
                columns[0].label(RichText::new(&label).color(colors.muted));
                columns[1].add(
                    egui::Label::new(RichText::new(value).strong().color(colors.ink))
                        .wrap()
                        .selectable(true),
                );
            });
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Complete values and calculation notes are included below.")
                .small()
                .color(colors.muted),
        );
    });
    ui.add_space(8.0);
    true
}

fn input_color(tool: &Tool, input: &str) -> Option<egui::Color32> {
    if !matches!(
        tool.id,
        "color-tools"
            | "contrast-checker"
            | "gradient-generator"
            | "palette-generator"
            | "css-pattern-generator"
            | "css-button-generator"
            | "glassmorphism-generator"
            | "neumorphism-generator"
            | "neo-brutalism-generator"
    ) {
        return None;
    }
    let raw = input.trim();
    let hex = raw.strip_prefix('#').unwrap_or(raw);
    if !matches!(hex.len(), 3 | 6) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex.to_owned()
    };
    Some(egui::Color32::from_rgb(
        u8::from_str_radix(&full[0..2], 16).ok()?,
        u8::from_str_radix(&full[2..4], 16).ok()?,
        u8::from_str_radix(&full[4..6], 16).ok()?,
    ))
}

pub(super) fn input_swatch(ui: &mut egui::Ui, tool: &Tool, input: &str, dark: bool) {
    let Some(color) = input_color(tool, input) else {
        return;
    };
    let colors = ui_kit::chrome(dark);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(32.0, 24.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 4.0, colors.line);
        ui.painter().rect_filled(rect.shrink(1.0), 3.0, color);
        ui.label(
            RichText::new(format!(
                "#{:02X}{:02X}{:02X}",
                color.r(),
                color.g(),
                color.b()
            ))
            .monospace()
            .color(colors.muted),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(id: &str) -> &'static Tool {
        core::find(id).expect("registered tool")
    }

    #[test]
    fn markdown_overview_is_bounded_inert_data_and_preserves_complete_json() {
        let output = Output::json(&serde_json::json!({
            "count":4, "items":(0..4).map(|i| serde_json::json!({
                "kind":"link", "text":format!("Item {i}"),
                "destination":if i == 0 { "javascript:alert".to_owned() } else { "é".repeat(300) }
            })).collect::<Vec<_>>(), "reference_definitions":[{"label":"source"}]
        }))
        .unwrap();
        let before = output.clone();
        let summary = markdown_overview(tool("markdown-link-extractor"), &output).unwrap();
        assert_eq!(
            (summary.count, summary.references, summary.rows.len()),
            (4, 1, 3)
        );
        assert_eq!(
            summary.rows[0],
            ("Item 0".into(), "javascript:alert".into())
        );
        assert_eq!(summary.rows[1].1.chars().count(), 193);
        assert!(summary.rows[1].1.ends_with('…'));
        assert_eq!(output, before);
        for invalid in [
            Output::text("https://example.com"),
            Output {
                text: " ".repeat(64 * 1024 + 1),
                extension: "json",
            },
            Output::json(&serde_json::json!({"count":2,"items":[],"reference_definitions":[]}))
                .unwrap(),
        ] {
            assert!(markdown_overview(tool("markdown-link-extractor"), &invalid).is_none());
        }
        assert!(markdown_overview(tool("strip-html-tags"), &output).is_none());
    }

    #[test]
    fn thread_overview_accepts_bounded_large_results_and_rejects_inconsistent_posts() {
        let output = Output::json(&serde_json::json!({"count":100,"limit":1000,
            "counting":"Unicode grapheme clusters", "posts":(1..=100).map(|index|
                serde_json::json!({"index":index,"body":"not retained by preview", "text":"a".repeat(1000),"count":1000,"graphemes":1000})).collect::<Vec<_>>()
        })).unwrap();
        assert!(output.text.len() > 64 * 1024);
        let before = output.clone();
        let model = parse_thread_overview(&output).unwrap();
        assert_eq!(model.posts.len(), 100);
        assert_eq!(model.posts[99].index, 100);
        assert_eq!(output, before);
        for value in [
            serde_json::json!({"count":2,"limit":20,"counting":"Unicode grapheme clusters","posts":[]}),
            serde_json::json!({"count":1,"limit":20,"counting":"Unicode grapheme clusters","posts":[{"index":2,"text":"x","count":1,"graphemes":1}]}),
            serde_json::json!({"count":1,"limit":20,"counting":"Unicode grapheme clusters","posts":[{"index":1,"text":"x","count":21,"graphemes":1}]}),
        ] {
            assert!(parse_thread_overview(&Output::json(&value).unwrap()).is_none());
        }
        assert!(parse_thread_overview(&Output::text("plain thread")).is_none());
        assert!(
            parse_thread_overview(&Output {
                text: " ".repeat(core::MAX_OUTPUT_BYTES + 1),
                extension: "json"
            })
            .is_none()
        );
    }

    #[test]
    fn compact_inputs_preserve_multiline_data_and_mesh_layers() {
        for id in [
            "curl-generator",
            "semver-calculator",
            "color-tools",
            "length-converter",
        ] {
            assert!(single_line_input(tool(id)), "{id}");
            assert_eq!(input_rows(tool(id), false), 1);
        }
        for id in [
            "statistics-calculator",
            "weighted-average",
            "query-string-builder",
            "mesh-gradient-generator",
            "unicode-converter",
        ] {
            assert!(!single_line_input(tool(id)), "{id}");
            assert!(input_rows(tool(id), true) > 1);
        }
    }

    #[test]
    fn comparison_visibility_does_not_modify_the_other_version() {
        let mut params = Parameters::from([("other".into(), "2.4.6".into())]);
        assert!(!field_visible(tool("semver-calculator"), "other", &params));
        params.insert("operation".into(), "Compare precedence".into());
        assert!(field_visible(tool("semver-calculator"), "other", &params));
        assert!(field_visible(
            tool("semver-calculator"),
            "operation",
            &params
        ));
        assert_eq!(params["other"], "2.4.6");
    }

    #[test]
    fn everyday_overviews_prioritize_the_answer_and_keep_notes_in_raw_output() {
        for (id, key) in [
            ("age-calculator", "Years"),
            ("amount-in-words", "Words"),
            ("time-calculator", "Duration"),
            ("vat-calculator", "Tax"),
        ] {
            let output = core::run(id, "", &Parameters::new()).unwrap();
            let original = output.clone();
            let rows = summary_rows(tool(id), &output);
            assert_eq!(rows.first().map(|row| row.0.as_str()), Some(key));
            assert!(!rows.iter().any(|(label, _)| matches!(
                label.as_str(),
                "Convention" | "Calendar rule" | "Rounding"
            )));
            assert_eq!(output, original);
        }
    }

    #[test]
    fn copyable_words_and_overview_retain_long_phrases_with_bounded_json_guards() {
        let tool = tool("amount-in-words");
        let output = core::run(
            tool.id,
            "",
            &Parameters::from([
                ("amount".into(), "999999999999.99".into()),
                ("currency".into(), "GBP".into()),
            ]),
        )
        .unwrap();
        let words = copyable_words(tool, &output).expect("maximum supported phrase");
        assert!(words.len() > 160 && words.len() <= 512);
        assert_eq!(
            summary_rows(tool, &output).first(),
            Some(&("Words".into(), words))
        );
        for value in [
            serde_json::json!(null),
            serde_json::json!(1),
            serde_json::json!(""),
            serde_json::json!("   "),
            serde_json::json!("one\nrupee"),
            serde_json::json!("one\u{0}rupee"),
            serde_json::json!("x".repeat(513)),
        ] {
            assert!(
                copyable_words(
                    tool,
                    &Output::json(&serde_json::json!({"words":value})).unwrap()
                )
                .is_none()
            );
        }
        for output in [
            Output::text(r#"{"words":"one rupee"}"#),
            Output {
                text: "not JSON".into(),
                extension: "json",
            },
            Output {
                text: " ".repeat(64 * 1024 + 1),
                extension: "json",
            },
            Output::json(&serde_json::json!(["words", "one rupee"])).unwrap(),
        ] {
            assert!(copyable_words(tool, &output).is_none());
        }
        assert!(copyable_words(core::find("vat-calculator").unwrap(), &output).is_none());
    }

    #[test]
    fn overview_is_bounded_scalar_only_and_preserves_the_raw_contract() {
        let output = Output { text: r#"{"balance":"12.3400","target_reached":false,"months":12,"formula":"x","assumptions":"y","rounding":"z","limitation":"w","schedule":[1,2],"missing":null}"#.into(), extension: "json" };
        let before = output.clone();
        let rows = summary_rows(tool("savings-goal"), &output);
        assert_eq!(
            rows,
            vec![
                ("Balance".into(), "12.3400".into()),
                ("Months".into(), "12".into()),
                ("Target reached".into(), "No".into())
            ]
        );
        assert_eq!(output, before);
        assert!(summary_rows(tool("curl-generator"), &output).is_empty());
        let oversized = Output {
            text: " ".repeat(64 * 1024 + 1),
            extension: "json",
        };
        assert!(summary_rows(tool("savings-goal"), &oversized).is_empty());
        let many =
            serde_json::Value::Object((0..20).map(|i| (format!("value_{i}"), i.into())).collect());
        assert_eq!(
            summary_rows(tool("savings-goal"), &Output::json(&many).unwrap()).len(),
            12
        );
        for text in ["not JSON", "[1,2,3]", r#"{"details":{"value":2}}"#] {
            assert!(
                summary_rows(
                    tool("savings-goal"),
                    &Output {
                        text: text.into(),
                        extension: "json"
                    }
                )
                .is_empty()
            );
        }
    }

    #[test]
    fn swatches_require_recognized_color_inputs_and_opaque_hex() {
        assert_eq!(
            input_color(tool("color-tools"), "#369"),
            Some(egui::Color32::from_rgb(51, 102, 153))
        );
        assert_eq!(
            input_color(tool("palette-generator"), "336699"),
            Some(egui::Color32::from_rgb(51, 102, 153))
        );
        for input in ["#12345678", "rgb(0,0,0)", "#ééé", "invalid"] {
            assert!(input_color(tool("color-tools"), input).is_none());
        }
        assert!(input_color(tool("css-shadow"), "#369").is_none());
    }
}
