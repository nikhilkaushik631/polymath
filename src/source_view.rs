//! Read-only source and plain-text viewing inside Reader. Opening never executes files.
//! The explicit LaTeX compile action is handed to the host’s bounded local compiler.
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, FontId, Layout, RichText, Stroke, TextWrapMode, vec2};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabViewer};
use egui_extras::syntax_highlighting::{self, CodeTheme};
use egui_extras::{Column, TableBuilder};
use std::{
    fs,
    hash::{Hash, Hasher},
    path::Path,
    sync::Arc,
};
use wordcraft_formats::model::{FBlock, Flow, Inline, Kind, Para};

const MAX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum SourcePane {
    Document,
    Outline,
}

struct Symbol {
    line: usize,
    label: String,
}

struct SvgPreview {
    uri: String,
    bytes: Arc<[u8]>,
}

struct DelimitedTable {
    intro: Vec<Vec<String>>,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    widths: Vec<f32>,
    visible_rows: Vec<usize>,
}

#[derive(Clone, Copy)]
pub(crate) enum LatexAction {
    Compile,
    Cancel,
    Preview,
    SavePdf,
}

#[derive(Default)]
pub(crate) struct LatexSourceState {
    pub running: bool,
    pub blocked: bool,
    pub preview_ready: bool,
    pub message: String,
    pub log: String,
    pub action: Option<LatexAction>,
}

pub struct SourceFile {
    pub path: String,
    pub(crate) html: Option<crate::html_presentation_ui::HtmlPreviewState>,
    pub(crate) html_secondary: bool,
    pub(crate) latex: Option<LatexSourceState>,
    pub(crate) touch_select: bool,
    pub language: String,
    pub text: String,
    lines: Vec<String>,
    symbols: Vec<Symbol>,
    svg: Option<SvgPreview>,
    table: Option<DelimitedTable>,
    markdown: Option<Flow>,
    render_markdown: bool,
    render_svg: bool,
    read_aloud_request: Option<String>,
    dock: DockState<SourcePane>,
    show_outline: bool,
    pub query: String,
    last_query: String,
    jump_to_line: Option<usize>,
    pub(crate) toolbar_in_tab: bool,
}

impl SourceFile {
    pub fn load(path: &Path) -> Result<Self, String> {
        let metadata =
            fs::metadata(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
        if !metadata.is_file() {
            return Err(format!("{} is not a file", path.display()));
        }
        if metadata.len() > MAX_SOURCE_BYTES {
            return Err(format!(
                "{} is over the 16 MB source-view limit",
                path.display()
            ));
        }
        let bytes =
            fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
        let text = decode_text(&bytes)?;
        let lines: Vec<String> = text
            .split('\n')
            .map(|line| line.trim_end_matches('\r').to_owned())
            .collect();
        let language = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("text")
            .to_ascii_uppercase();
        let symbols = collect_symbols(&lines, &language);
        let svg = if language == "SVG" {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            text.hash(&mut hasher);
            Some(SvgPreview {
                uri: format!("bytes://polymath-svg-{:016x}.svg", hasher.finish()),
                bytes: Arc::from(text.as_bytes()),
            })
        } else {
            None
        };
        let table = if language == "CSV" || language == "TSV" {
            Some(DelimitedTable::parse(&text, language == "TSV")?)
        } else {
            None
        };
        let markdown = (language == "MD" || language == "MARKDOWN")
            .then(|| wordcraft_formats::markdown::parse(&text));
        let mut dock = DockState::new(vec![SourcePane::Document]);
        if !symbols.is_empty() {
            dock.main_surface_mut()
                .split_right(NodeIndex::root(), 0.81, vec![SourcePane::Outline]);
        }
        Ok(Self {
            path: path.to_string_lossy().into_owned(),
            html: (cfg!(target_os = "macos") && matches!(language.as_str(), "HTML" | "HTM"))
                .then(crate::html_presentation_ui::HtmlPreviewState::default),
            html_secondary: false,
            latex: crate::latex::is_source(path).then(LatexSourceState::default),
            touch_select: false,
            language,
            text,
            lines,
            symbols,
            svg,
            table,
            render_markdown: markdown.is_some(),
            render_svg: true,
            read_aloud_request: None,
            markdown,
            dock,
            show_outline: false,
            query: String::new(),
            last_query: String::new(),
            jump_to_line: None,
            toolbar_in_tab: false,
        })
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub(crate) fn html_presenting(&self) -> bool {
        self.html
            .as_ref()
            .is_some_and(|state| state.preview && state.presenting)
    }

    pub(crate) fn html_previewing(&self) -> bool {
        self.html.as_ref().is_some_and(|state| state.preview)
    }

    pub(crate) fn has_markdown(&self) -> bool {
        self.markdown.is_some()
    }

    /// Rendered Markdown or plain source text; visual SVG previews are not narrated.
    pub(crate) fn speech_text(&self) -> Option<String> {
        if self.svg.is_some() {
            return None;
        }
        let text = self
            .markdown
            .as_ref()
            .map(markdown_speech_text)
            .unwrap_or_else(|| self.text.clone());
        (!text.trim().is_empty()).then_some(text)
    }

    pub(crate) fn take_read_aloud_request(&mut self) -> Option<String> {
        self.read_aloud_request.take()
    }

    /// Queue a read-only jump for the next rendered frame. Lines are one-based.
    pub(crate) fn go_to_line(&mut self, line: usize) -> Result<(), String> {
        if line == 0 || line > self.lines.len() {
            return Err(format!("line must be between 1 and {}", self.lines.len()));
        }
        self.jump_to_line = Some(line - 1);
        Ok(())
    }
}

impl DelimitedTable {
    fn parse(text: &str, tsv: bool) -> Result<Self, String> {
        let delimiter = if tsv { b'\t' } else { b',' };
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(false)
            .flexible(true)
            .from_reader(text.as_bytes());
        let records = reader
            .records()
            .map(|record| {
                record
                    .map(|record| record.iter().map(str::to_owned).collect::<Vec<_>>())
                    .map_err(|error| format!("Could not parse the table: {error}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if records.is_empty() {
            return Ok(Self {
                intro: Vec::new(),
                headers: Vec::new(),
                rows: Vec::new(),
                widths: Vec::new(),
                visible_rows: Vec::new(),
            });
        }
        // Exports sometimes start with a few metadata lines before the real
        // header. Pick the first row with the widest schema in the opening
        // sample, keeping those metadata lines visible above the table.
        let widest = records.iter().take(32).map(Vec::len).max().unwrap_or(1);
        let header_index = records
            .iter()
            .take(32)
            .position(|row| row.len() == widest)
            .unwrap_or(0);
        let intro = records[..header_index].to_vec();
        let mut headers = records[header_index].clone();
        let rows = records[header_index + 1..].to_vec();
        let columns = records.iter().map(Vec::len).max().unwrap_or(1).min(256);
        headers.truncate(columns);
        headers.resize_with(columns, String::new);
        for (index, header) in headers.iter_mut().enumerate() {
            if header.trim().is_empty() {
                *header = format!("Column {}", index + 1);
            }
        }
        let mut widths = headers
            .iter()
            .map(|header| 16.0 + header.chars().count() as f32 * 7.5)
            .collect::<Vec<_>>();
        for row in &rows {
            for (index, value) in row.iter().take(columns).enumerate() {
                widths[index] = widths[index].max(18.0 + value.chars().count() as f32 * 7.1);
            }
        }
        for width in &mut widths {
            *width = width.clamp(108.0, 340.0);
        }
        let visible_rows = (0..rows.len()).collect();
        Ok(Self {
            intro,
            headers,
            rows,
            widths,
            visible_rows,
        })
    }

    fn filter(&mut self, query: &str) {
        let needle = query.trim().to_lowercase();
        self.visible_rows = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                (needle.is_empty() || row.iter().any(|cell| cell.to_lowercase().contains(&needle)))
                    .then_some(index)
            })
            .collect();
    }
}

fn collect_symbols(lines: &[String], language: &str) -> Vec<Symbol> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(line, value)| {
            let trimmed = value.trim_start();
            let label = if language == "MD" || language == "MARKDOWN" {
                trimmed
                    .starts_with('#')
                    .then_some(trimmed.trim_start_matches('#').trim())
                    .filter(|heading| !heading.is_empty())
            } else if matches!(
                language,
                "PY" | "RS"
                    | "JS"
                    | "JSX"
                    | "TS"
                    | "TSX"
                    | "C"
                    | "H"
                    | "CPP"
                    | "JAVA"
                    | "GO"
                    | "SWIFT"
            ) {
                let declaration = trimmed
                    .strip_prefix("export default ")
                    .or_else(|| trimmed.strip_prefix("export "))
                    .unwrap_or(trimmed);
                let declaration = declaration
                    .strip_prefix("pub(crate) ")
                    .or_else(|| declaration.strip_prefix("pub "))
                    .unwrap_or(declaration);
                let declaration = declaration.strip_prefix("async ").unwrap_or(declaration);
                [
                    "fn ",
                    "def ",
                    "class ",
                    "struct ",
                    "enum ",
                    "interface ",
                    "function ",
                    "impl ",
                    "trait ",
                ]
                .iter()
                .any(|prefix| declaration.starts_with(prefix))
                .then_some(declaration)
            } else {
                None
            };
            label.map(|label| Symbol {
                line,
                label: label.chars().take(90).collect(),
            })
        })
        .collect()
}

fn decode_text(bytes: &[u8]) -> Result<String, String> {
    let text = if let Some(rest) = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]) {
        std::str::from_utf8(rest)
            .map(str::to_owned)
            .map_err(|_| "The file is not valid UTF-8 text".to_owned())?
    } else if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        decode_utf16(rest, true)?
    } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
        decode_utf16(rest, false)?
    } else {
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| "The file is not UTF-8 or UTF-16 text".to_owned())?
    };
    if text.contains('\0') {
        return Err("This looks like a binary file, not source text".into());
    }
    Ok(text)
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("The UTF-16 file has an incomplete final character".into());
    }
    let units = bytes.chunks_exact(2).map(|pair| {
        let pair = [pair[0], pair[1]];
        if little_endian {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }
    });
    String::from_utf16(&units.collect::<Vec<_>>())
        .map_err(|_| "The file contains invalid UTF-16 text".into())
}

fn source_selection_sense(ui: &egui::Ui) -> egui::Sense {
    if ui.ctx().data(|data| {
        data.get_temp::<bool>(egui::Id::new("source-touch-select"))
            .unwrap_or(false)
    }) {
        // egui Labels otherwise disable drag selection after detecting touch.
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::hover()
    }
}

fn source_scroll_input(ui: &egui::Ui) -> egui::scroll_area::ScrollSource {
    if crate::mobile::enabled(ui.ctx())
        && ui.ctx().data(|data| {
            data.get_temp::<bool>(egui::Id::new("source-touch-select"))
                .unwrap_or(false)
        })
        && let Some(path) = ui
            .ctx()
            .data(|data| data.get_temp::<String>(egui::Id::new("source-selection-path")))
    {
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                egui::Id::new("phone-selection-target"),
                (path, ui.available_rect_before_wrap()),
            )
        });
    }
    source_scroll_flags(ui)
}

// Nested table scrollers use the same gesture policy without replacing the
// document viewport used to attribute settled text selection.
fn source_scroll_flags(ui: &egui::Ui) -> egui::scroll_area::ScrollSource {
    if ui.ctx().data(|data| {
        data.get_temp::<bool>(egui::Id::new("source-touch-select"))
            .unwrap_or(false)
    }) {
        egui::scroll_area::ScrollSource::SCROLL_BAR | egui::scroll_area::ScrollSource::MOUSE_WHEEL
    } else {
        egui::scroll_area::ScrollSource::default()
    }
}

pub fn show(ui: &mut egui::Ui, file: &mut SourceFile, dark: bool) {
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::new("source-touch-select"), file.touch_select));
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::new("source-selection-path"), file.path.clone())
    });
    let document = egui::Id::new(("source-document", &file.path));
    ui.push_id(document, |ui| show_document(ui, file, dark));
}

fn latex_toolbar(ui: &mut egui::Ui, state: &mut LatexSourceState, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    let phone = crate::mobile::enabled(ui.ctx());
    egui::Panel::top("latex-controls")
        .frame(
            egui::Frame::new()
                .fill(chrome.surface)
                .inner_margin(egui::Margin::symmetric(14, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let height = if phone { 48.0 } else { 32.0 };
                let unavailable = crate::latex::unavailable_reason();
                if ui
                    .add_enabled(
                        unavailable.is_none() && !state.running && !state.blocked,
                        egui::Button::new("Compile PDF").min_size(vec2(112.0, height)),
                    )
                    .on_hover_text(
                        "Compile the saved LaTeX source locally; the source file stays unchanged",
                    )
                    .clicked()
                {
                    state.action = Some(LatexAction::Compile);
                }
                if state.running {
                    ui.spinner();
                    ui.label("Compiling…");
                    if ui
                        .add(egui::Button::new("Cancel").min_size(vec2(64.0, height)))
                        .clicked()
                    {
                        state.action = Some(LatexAction::Cancel);
                    }
                }
                if state.preview_ready
                    && ui
                        .add(egui::Button::new("Show PDF").min_size(vec2(94.0, height)))
                        .clicked()
                {
                    state.action = Some(LatexAction::Preview);
                }
                if state.preview_ready
                    && ui
                        .add(egui::Button::new("Save PDF").min_size(vec2(94.0, height)))
                        .on_hover_text(
                            "Save a copy of the compiled PDF; the LaTeX source stays unchanged",
                        )
                        .clicked()
                {
                    state.action = Some(LatexAction::SavePdf);
                }
                ui.label(
                    RichText::new(if let Some(reason) = unavailable.as_deref() {
                        reason
                    } else if state.blocked {
                        "Another LaTeX file is compiling."
                    } else if state.message.is_empty() {
                        "Save source changes, then compile to preview."
                    } else {
                        &state.message
                    })
                    .color(chrome.muted)
                    .size(12.0),
                );
            });
            if !state.log.is_empty() {
                egui::CollapsingHeader::new("Compiler output").show(ui, |ui| {
                    egui::ScrollArea::both()
                        .id_salt("latex-output")
                        .max_height(150.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(&state.log).monospace().size(11.5))
                                    .selectable(true),
                            );
                        });
                });
            }
        });
}

fn show_document(ui: &mut egui::Ui, file: &mut SourceFile, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    let (canvas, panel, rule) = (chrome.canvas, chrome.surface, chrome.line);
    let phone = crate::mobile::enabled(ui.ctx());
    if file.html_secondary && file.html_previewing() {
        if let Some(state) = &mut file.html {
            crate::html_presentation_ui::secondary_preview(ui, state);
        }
        return;
    }
    if file.html_presenting() {
        egui::Panel::top("html-presentation-controls")
            .exact_size(37.0)
            .frame(
                egui::Frame::new()
                    .fill(panel)
                    .inner_margin(egui::Margin::symmetric(10, 3)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(state) = &mut file.html {
                        crate::html_presentation_ui::controls(ui, state, &file.path, false);
                    }
                });
            });
    } else if !file.toolbar_in_tab {
        let compact = ui.available_width() < 610.0;
        egui::Panel::top("source-toolbar")
            .exact_size(if phone {
                60.0
            } else if compact {
                // Badge row, 32-point controls, row spacing and frame padding.
                // Keep the Find/Copy row fully inside the compact header.
                88.0
            } else {
                43.0
            })
            .frame(
                egui::Frame::new()
                    .fill(panel)
                    .inner_margin(egui::Margin::symmetric(14, 5))
                    .stroke(Stroke::new(1.0, rule)),
            )
            .show(ui, |ui| {
                if phone {
                    ui.horizontal(|ui| source_actions(ui, file, dark, ui.available_width()));
                    return;
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    source_details(ui, file, dark);
                    if !compact {
                        ui.add_space(12.0);
                        source_actions(ui, file, dark, 160.0);
                    }
                });
                if compact {
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        source_actions(ui, file, dark, 118.0);
                    });
                }
            });
    }

    if let Some(state) = &mut file.html
        && state.preview
    {
        crate::html_presentation_ui::canvas(ui, state, &file.path, dark);
        return;
    }

    if let Some(latex) = &mut file.latex {
        latex_toolbar(ui, latex, dark);
    }

    if file.query != file.last_query {
        file.last_query = file.query.clone();
        let query = file.query.trim().to_lowercase();
        if let Some(table) = file.table.as_mut() {
            table.filter(&query);
        } else if !query.is_empty() {
            file.render_markdown = false;
            if phone {
                file.render_svg = false;
            }
            file.jump_to_line = file
                .lines
                .iter()
                .position(|line| line.to_lowercase().contains(&query));
        }
    }
    let filename = Path::new(&file.path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Document");
    let has_outline = !file.symbols.is_empty();
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(canvas).inner_margin(if phone {
            egui::Margin::same(4)
        } else if has_outline {
            egui::Margin::symmetric(14, 12)
        } else {
            egui::Margin::symmetric(18, 10)
        }))
        .show(ui, |ui| {
            let mut style = Style::from_egui(ui.style().as_ref());
            style.main_surface_border_stroke = Stroke::NONE;
            style.tab_bar.bg_fill = panel;
            style.tab_bar.hline_color = rule;
            style.tab_bar.height = 32.0;
            style.tab.tab_body.bg_fill = canvas;
            style.tab.tab_body.inner_margin = egui::Margin::symmetric(8, 8);
            style.separator.color_idle = rule;
            style.separator.color_hovered = crate::Workspace::Reader.accent(dark);
            let mut viewer = SourceViewer {
                document_id: egui::Id::new(("source-document", &file.path)),
                lines: &file.lines,
                symbols: &file.symbols,
                query: &file.query,
                jump_to_line: &mut file.jump_to_line,
                filename,
                language: &file.language,
                dark,
            };
            if file.render_markdown {
                if let Some(flow) = &file.markdown {
                    markdown_preview(ui, flow, dark, &mut file.read_aloud_request);
                }
            } else if let Some(table) = &file.table {
                table_preview(ui, table, dark);
            } else if let Some(svg) = &file.svg {
                if phone {
                    if file.render_svg {
                        svg_preview(ui, svg, dark);
                    } else {
                        viewer.document(ui);
                    }
                } else {
                    ui.columns(2, |columns| {
                        viewer.document(&mut columns[0]);
                        svg_preview(&mut columns[1], svg, dark);
                    });
                }
            } else if has_outline && file.show_outline && phone {
                viewer.outline(ui);
                if viewer.jump_to_line.is_some() {
                    file.show_outline = false;
                }
            } else if has_outline && file.show_outline {
                DockArea::new(&mut file.dock)
                    .style(style)
                    .show_close_buttons(false)
                    .show_add_buttons(false)
                    .show_inside(ui, &mut viewer);
            } else {
                viewer.document(ui);
            }
        });
}

pub(crate) fn tab_toolbar(ui: &mut egui::Ui, file: &mut SourceFile, dark: bool) {
    if file.html_previewing() {
        if let Some(state) = &mut file.html {
            crate::html_presentation_ui::controls(ui, state, &file.path, file.html_secondary);
        }
        return;
    }
    if crate::mobile::enabled(ui.ctx()) {
        ui.horizontal(|ui| source_actions(ui, file, dark, ui.available_width()));
        return;
    }
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        vec2(width, 32.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            source_details(ui, file, dark);
            let action_width = if file.symbols.is_empty() {
                190.0
            } else {
                228.0
            } + if file.markdown.is_some() { 140.0 } else { 0.0 }
                + if file.html.is_some() { 120.0 } else { 0.0 };
            ui.add_space((ui.available_width() - action_width).max(8.0));
            source_actions(ui, file, dark, 144.0);
        },
    );
}

fn source_details(ui: &mut egui::Ui, file: &SourceFile, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    let count = file.table.as_ref().map_or_else(
        || format!("{} lines", file.line_count()),
        |table| format!("{} rows", table.rows.len()),
    );
    egui::Frame::new()
        .fill(if dark {
            Color32::from_rgb(31, 43, 49)
        } else {
            Color32::from_rgb(237, 245, 249)
        })
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.label(
                    RichText::new(&file.language)
                        .size(11.5)
                        .strong()
                        .color(crate::Workspace::Reader.accent(dark)),
                );
                ui.label(RichText::new(count).size(11.5).color(chrome.muted));
                ui.add(crate::icons::image("lock", 11.0, chrome.muted))
                    .on_hover_text("Read only");
            });
        });
}

fn markdown_preview(
    ui: &mut egui::Ui,
    flow: &Flow,
    dark: bool,
    read_aloud_request: &mut Option<String>,
) {
    let chrome = crate::ui_kit::chrome(dark);
    let accent = crate::Workspace::Reader.accent(dark);
    let phone = crate::mobile::enabled(ui.ctx());
    polymath_mobile_ui::apply_scroll_style(ui);
    if !ui.ctx().data(|data| {
        data.get_temp::<bool>(egui::Id::new("source-touch-select"))
            .unwrap_or(false)
    }) {
        polymath_mobile_ui::touch::reading_surface(ui, ui.available_rect_before_wrap());
    }
    egui::ScrollArea::vertical().scroll_source(source_scroll_input(ui))
        .id_salt("markdown-preview")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let width = ui.available_width().min(940.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                egui::Frame::new()
                    .fill(chrome.surface)
                    .stroke(Stroke::new(1.0, chrome.line))
                    .corner_radius(8)
                    .inner_margin(if phone { egui::Margin::symmetric(12, 16) } else { egui::Margin::symmetric(38, 32) })
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                        ui.set_width((width - if phone { 24.0 } else { 76.0 }).max(if phone { 1.0 } else { 220.0 }));
                        ui.spacing_mut().item_spacing.y = 7.0;
                        let mut ordered = [0usize; 9];
                        let mut index = 0;
                        while index < flow.blocks.len() {
                            if matches!(&flow.blocks[index], FBlock::Para(p) if p.kind == Kind::Code)
                            {
                                let mut code = Vec::new();
                                while let Some(FBlock::Para(p)) = flow.blocks.get(index) {
                                    if p.kind != Kind::Code {
                                        break;
                                    }
                                    code.push(p.text());
                                    index += 1;
                                }
                                egui::Frame::new()
                                    .fill(chrome.canvas)
                                    .stroke(Stroke::new(1.0, chrome.line))
                                    .corner_radius(6)
                                    .inner_margin(egui::Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(code.join("\n"))
                                                    .monospace()
                                                    .size(12.5)
                                                    .color(chrome.ink),
                                            )
                                            .selectable(true).sense(source_selection_sense(ui)),
                                        );
                                    });
                                ui.add_space(7.0);
                                continue;
                            }
                            match &flow.blocks[index] {
                                FBlock::Para(para) => {
                                    render_markdown_paragraph(
                                        ui, para, dark, accent, &mut ordered, read_aloud_request,
                                    )
                                }
                                FBlock::Table(table) => {
                                    egui::ScrollArea::horizontal().scroll_source(source_scroll_flags(ui))
                                        .id_salt(("markdown-table-scroll", index))
                                        .show(ui, |ui| {
                                            egui::Frame::new()
                                                .fill(chrome.canvas)
                                                .stroke(Stroke::new(1.0, chrome.line))
                                                .corner_radius(5)
                                                .inner_margin(egui::Margin::symmetric(12, 9))
                                                .show(ui, |ui| {
                                                    egui::Grid::new(("markdown-table", index))
                                                        .striped(true)
                                                        .spacing(vec2(20.0, 10.0))
                                                        .show(ui, |ui| {
                                                            for row in &table.rows {
                                                                for cell in row {
                                                                    let content = cell.text();
                                                                    let label = RichText::new(content)
                                                                        .size(13.0)
                                                                        .color(chrome.ink);
                                                                    ui.label(if cell.header {
                                                                        label.strong()
                                                                    } else {
                                                                        label
                                                                    });
                                                                }
                                                                ui.end_row();
                                                            }
                                                        });
                                                });
                                        });
                                    ui.add_space(10.0);
                                }
                            }
                            index += 1;
                        }
                        });
                    });
            });
        });
}

fn render_markdown_paragraph(
    ui: &mut egui::Ui,
    para: &Para,
    dark: bool,
    accent: Color32,
    ordered: &mut [usize; 9],
    read_aloud_request: &mut Option<String>,
) {
    let chrome = crate::ui_kit::chrome(dark);
    if para.kind == Kind::Rule {
        ui.add_space(7.0);
        ui.separator();
        ui.add_space(7.0);
        return;
    }
    let size = match para.kind {
        Kind::Heading(1) | Kind::Title => 27.0,
        Kind::Heading(2) => 22.0,
        Kind::Heading(3) => 18.0,
        Kind::Heading(_) => 15.0,
        _ => 13.5,
    };
    let is_heading = matches!(para.kind, Kind::Heading(_) | Kind::Title);
    let job = markdown_inline_job(
        para,
        size,
        chrome.ink,
        accent,
        is_heading,
        crate::home_fonts::ready(ui.ctx()),
    );
    if let Some(list) = para.list {
        let level = usize::from(list.level).min(8);
        if list.ordered {
            ordered[level] += 1;
        } else {
            ordered[level] = 0;
        }
        ordered[level + 1..].fill(0);
        ui.horizontal(|ui| {
            ui.add_space(level as f32 * 20.0);
            ui.add_sized(
                [27.0, 20.0],
                egui::Label::new(if list.ordered {
                    format!("{}.", ordered[level])
                } else {
                    "•".into()
                })
                .halign(Align::RIGHT),
            );
            read_aloud_paragraph_menu(
                ui.add(
                    egui::Label::new(job)
                        .selectable(true)
                        .sense(source_selection_sense(ui))
                        .wrap(),
                ),
                para,
                read_aloud_request,
            );
        });
    } else if para.kind == Kind::Quote {
        egui::Frame::new()
            .fill(chrome.canvas)
            .stroke(Stroke::new(1.0, chrome.line))
            .corner_radius(5)
            .inner_margin(egui::Margin::symmetric(12, 9))
            .show(ui, |ui| {
                read_aloud_paragraph_menu(
                    ui.add(
                        egui::Label::new(job)
                            .selectable(true)
                            .sense(source_selection_sense(ui))
                            .wrap(),
                    ),
                    para,
                    read_aloud_request,
                );
            });
        ui.add_space(5.0);
    } else {
        if is_heading {
            ui.add_space(
                para.kind
                    .eq(&Kind::Heading(1))
                    .then_some(11.0)
                    .unwrap_or(6.0),
            );
        }
        read_aloud_paragraph_menu(
            ui.add(
                egui::Label::new(job)
                    .selectable(true)
                    .sense(source_selection_sense(ui))
                    .wrap(),
            ),
            para,
            read_aloud_request,
        );
        ui.add_space(if is_heading { 9.0 } else { 4.0 });
    }
}

fn read_aloud_paragraph_menu(
    response: egui::Response,
    para: &Para,
    read_aloud_request: &mut Option<String>,
) {
    if cfg!(target_os = "android") || !crate::voice::narration_available_in_ui(&response.ctx) {
        return;
    }
    response.context_menu(|ui| {
        if ui.button("Read paragraph aloud").clicked() {
            *read_aloud_request = Some(para.text());
            ui.close();
        }
    });
}

fn markdown_speech_text(flow: &Flow) -> String {
    let mut text = String::new();
    for block in &flow.blocks {
        match block {
            FBlock::Para(para) if para.kind != Kind::Rule => {
                text.push_str(&para.text());
                text.push_str("\n\n");
            }
            FBlock::Table(table) => {
                for row in &table.rows {
                    text.push_str(
                        &row.iter()
                            .map(|cell| cell.text())
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                    text.push('\n');
                }
                text.push('\n');
            }
            _ => {}
        }
    }
    text.chars().take(50_000).collect()
}

fn markdown_inline_job(
    para: &Para,
    size: f32,
    ink: Color32,
    accent: Color32,
    heading: bool,
    fonts_ready: bool,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    for inline in &para.inlines {
        let (text, fmt) = match inline {
            Inline::Text(text, fmt) => (text.as_str(), Some(fmt)),
            Inline::Image(image) => (image.alt.as_str(), None),
            Inline::Figure(alt) => (alt.as_str(), None),
            Inline::Equation { linear, .. } => (linear.as_str(), None),
            Inline::Ruby { base, fmt, .. } => (base.as_str(), Some(fmt)),
            Inline::Field { result, fmt, .. } => (result.as_str(), Some(fmt)),
            Inline::Control { text, fmt, .. } => (text.as_str(), Some(fmt)),
            Inline::Anchor(_)
            | Inline::AnchorEnd(_)
            | Inline::FieldStart(_)
            | Inline::FieldEnd
            | Inline::Comment { .. }
            | Inline::CommentEnd(_)
            | Inline::Chart(_)
            | Inline::Note { .. }
            | Inline::Shape { .. }
            | Inline::Group { .. } => continue,
        };
        let mut style = TextFormat {
            font_id: if fmt.is_some_and(|fmt| fmt.code) {
                FontId::monospace(size * 0.94)
            } else {
                FontId::proportional(size)
            },
            color: if fmt.is_some_and(|fmt| fmt.link.is_some()) {
                accent
            } else {
                ink
            },
            ..Default::default()
        };
        if let Some(fmt) = fmt {
            style.italics = fmt.italic;
            if fmt.underline || fmt.link.is_some() {
                style.underline = Stroke::new(1.0, style.color);
            }
            if fmt.strike {
                style.strikethrough = Stroke::new(1.0, style.color);
            }
        }
        if (fmt.is_some_and(|fmt| fmt.bold) || heading)
            && !fmt.is_some_and(|fmt| fmt.code)
            && fonts_ready
        {
            style.font_id = crate::home_fonts::heading(size);
        }
        job.append(text, 0.0, style);
    }
    job
}

fn table_preview(ui: &mut egui::Ui, table: &DelimitedTable, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("TABLE PREVIEW")
                .size(11.0)
                .strong()
                .color(crate::Workspace::Reader.accent(dark)),
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "{} of {} rows · {} columns",
                table.visible_rows.len(),
                table.rows.len(),
                table.headers.len()
            ))
            .size(11.0)
            .color(chrome.muted),
        );
    });
    if !table.intro.is_empty() {
        ui.add_space(5.0);
        egui::Frame::new()
            .fill(chrome.surface)
            .stroke(Stroke::new(1.0, chrome.line))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for row in table.intro.iter().take(5) {
                        let summary = row
                            .iter()
                            .filter(|cell| !cell.trim().is_empty())
                            .map(String::as_str)
                            .collect::<Vec<_>>()
                            .join(" · ");
                        if !summary.is_empty() {
                            ui.label(RichText::new(summary).size(11.0).color(chrome.muted));
                        }
                    }
                });
            });
    }
    ui.add_space(10.0);
    if table.headers.is_empty() {
        ui.label(RichText::new("This table is empty.").color(chrome.muted));
        return;
    }
    let total_width: f32 = table.widths.iter().sum::<f32>() + table.widths.len() as f32 * 8.0;
    polymath_mobile_ui::apply_scroll_style(ui);
    if !ui.ctx().data(|data| {
        data.get_temp::<bool>(egui::Id::new("source-touch-select"))
            .unwrap_or(false)
    }) {
        polymath_mobile_ui::touch::reading_surface(ui, ui.available_rect_before_wrap());
    }
    egui::ScrollArea::horizontal()
        .scroll_source(source_scroll_input(ui))
        .id_salt("source-table-horizontal")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_width(total_width.max(ui.available_width()));
            let mut builder = TableBuilder::new(ui)
                .id_salt("source-table")
                .striped(true)
                .resizable(true)
                .auto_shrink([false, false])
                .cell_layout(Layout::left_to_right(Align::Center));
            for width in &table.widths {
                builder = builder.column(Column::initial(*width).at_least(92.0).at_most(520.0));
            }
            builder
                .header(34.0, |mut header| {
                    for label in &table.headers {
                        header.col(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(label).size(12.0).strong().color(chrome.ink),
                                )
                                .truncate(),
                            )
                            .on_hover_text(label);
                        });
                    }
                })
                .body(|body| {
                    body.rows(32.0, table.visible_rows.len(), |mut row| {
                        let record = &table.rows[table.visible_rows[row.index()]];
                        for col in 0..table.headers.len() {
                            row.col(|ui| {
                                let value = record.get(col).map(String::as_str).unwrap_or("");
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(value).size(12.0).color(chrome.ink),
                                    )
                                    .truncate()
                                    .selectable(true)
                                    .sense(source_selection_sense(ui)),
                                )
                                .on_hover_text(value);
                            });
                        }
                    });
                });
        });
}

fn svg_preview(ui: &mut egui::Ui, svg: &SvgPreview, dark: bool) {
    let phone = crate::mobile::enabled(ui.ctx());
    let chrome = crate::ui_kit::chrome(dark);
    ui.label(
        RichText::new("Preview")
            .size(13.0)
            .strong()
            .color(chrome.ink),
    );
    ui.add_space(8.0);
    let size = ui.available_size();
    egui::Frame::new()
        .fill(if dark {
            Color32::from_gray(36)
        } else {
            Color32::WHITE
        })
        .stroke(Stroke::new(1.0, chrome.line))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width((size.x - 24.0).max(if phone { 1.0 } else { 100.0 }));
            ui.set_min_height((size.y - 24.0).max(if phone { 1.0 } else { 180.0 }));
            let rect = ui.available_rect_before_wrap();
            let grid = Color32::from_gray(if dark { 48 } else { 237 });
            let step = 24.0;
            let mut x = rect.left();
            while x < rect.right() {
                ui.painter()
                    .vline(x, rect.top()..=rect.bottom(), Stroke::new(0.5, grid));
                x += step;
            }
            let mut y = rect.top();
            while y < rect.bottom() {
                ui.painter()
                    .hline(rect.left()..=rect.right(), y, Stroke::new(0.5, grid));
                y += step;
            }
            ui.centered_and_justified(|ui| {
                ui.add(
                    egui::Image::from_bytes(svg.uri.clone(), svg.bytes.clone())
                        .fit_to_exact_size(ui.available_size() * if phone { 1.0 } else { 0.88 })
                        .maintain_aspect_ratio(true)
                        .alt_text("Rendered SVG preview"),
                );
            });
        });
}

struct SourceViewer<'a> {
    document_id: egui::Id,
    lines: &'a [String],
    symbols: &'a [Symbol],
    query: &'a str,
    jump_to_line: &'a mut Option<usize>,
    filename: &'a str,
    language: &'a str,
    dark: bool,
}

impl TabViewer for SourceViewer<'_> {
    type Tab = SourcePane;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        self.document_id.with(*tab)
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        match tab {
            SourcePane::Document => self.filename.into(),
            SourcePane::Outline => "Outline".into(),
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        match tab {
            SourcePane::Document => self.document(ui),
            SourcePane::Outline => self.outline(ui),
        }
    }

    fn is_closeable(&self, _tab: &Self::Tab) -> bool {
        false
    }

    fn allowed_in_windows(&self, _tab: &mut Self::Tab) -> bool {
        false
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        [false, false]
    }
}

impl SourceViewer<'_> {
    fn document(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark;
        let muted = Color32::from_gray(if dark { 172 } else { 95 });
        let query = self.query.trim().to_lowercase();
        let phone = crate::mobile::enabled(ui.ctx());
        let row_height = if phone { 26.0 } else { 22.0 };
        let code_size = if phone { 14.0 } else { 12.5 };
        let code_theme = if dark {
            CodeTheme::dark(code_size)
        } else {
            CodeTheme::light(code_size)
        };
        // Keep the viewer lightweight. Related formats reuse the bundled
        // highlighter's string/comment rules without a grammar runtime.
        let language = match self.language {
            "C" | "H" | "CC" | "CPP" | "HPP" | "JS" | "JSX" | "MJS" | "CJS" | "TS" | "TSX"
            | "CSS" | "SCSS" | "HTML" | "SVG" | "XML" => "cpp",
            "JSON" | "YAML" | "YML" => "toml",
            "RS" => "rust",
            "PY" => "python",
            "TOML" => "toml",
            _ => "text",
        };
        let mut scroll = egui::ScrollArea::both()
            .scroll_source(source_scroll_input(ui))
            .id_salt((self.document_id, "source-lines"))
            .auto_shrink([false, false]);
        if let Some(index) = self.jump_to_line.take() {
            scroll = scroll.vertical_scroll_offset(index as f32 * row_height);
        }
        egui::Frame::new()
            .fill(if dark {
                Color32::from_gray(26)
            } else {
                Color32::WHITE
            })
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(ui.available_height());
                // show_rows uses the spacing at call time to calculate visible
                // indices. Keep it identical to the spacing used by each row.
                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                polymath_mobile_ui::apply_scroll_style(ui);
                if !ui.ctx().data(|data| {
                    data.get_temp::<bool>(egui::Id::new("source-touch-select"))
                        .unwrap_or(false)
                }) {
                    polymath_mobile_ui::touch::reading_surface(ui, ui.available_rect_before_wrap());
                }
                scroll.show_rows(ui, row_height, self.lines.len(), |ui, range| {
                    for index in range {
                        let line = &self.lines[index];
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [44.0, row_height],
                                egui::Label::new(
                                    RichText::new((index + 1).to_string())
                                        .font(FontId::monospace(11.0))
                                        .color(muted),
                                )
                                .halign(Align::RIGHT)
                                .selectable(false),
                            );
                            let mut highlighted = syntax_highlighting::highlight(
                                ui.ctx(),
                                ui.style(),
                                &code_theme,
                                line,
                                language,
                            );
                            if !query.is_empty() && !line.to_lowercase().contains(&query) {
                                for section in &mut highlighted.sections {
                                    section.format.color = muted;
                                }
                            }
                            ui.add(
                                egui::Label::new(highlighted)
                                    .selectable(true)
                                    .sense(source_selection_sense(ui))
                                    .wrap_mode(TextWrapMode::Extend),
                            );
                        });
                    }
                });
            });
    }

    fn outline(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark;
        let ink = Color32::from_gray(if dark { 237 } else { 27 });
        let muted = Color32::from_gray(if dark { 172 } else { 95 });
        ui.add_space(5.0);
        ui.label(
            RichText::new("Jump to a heading or definition")
                .size(11.0)
                .color(muted),
        );
        ui.add_space(10.0);
        let phone = crate::mobile::enabled(ui.ctx());
        polymath_mobile_ui::apply_scroll_style(ui);
        if !ui.ctx().data(|data| {
            data.get_temp::<bool>(egui::Id::new("source-touch-select"))
                .unwrap_or(false)
        }) {
            polymath_mobile_ui::touch::reading_surface(ui, ui.available_rect_before_wrap());
        }
        TableBuilder::new(ui)
            .id_salt((self.document_id, "source-outline"))
            .auto_shrink([false, false])
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(45.0))
            .column(Column::remainder().at_least(90.0))
            .body(|body| {
                body.rows(
                    if phone { 48.0 } else { 30.0 },
                    self.symbols.len(),
                    |mut row| {
                        let symbol = &self.symbols[row.index()];
                        row.col(|ui| {
                            ui.label(
                                RichText::new((symbol.line + 1).to_string())
                                    .font(FontId::monospace(10.5))
                                    .color(muted),
                            );
                        });
                        row.col(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(&symbol.label).size(11.5).color(ink),
                                    )
                                    .frame(false)
                                    .min_size(if phone {
                                        vec2(ui.available_width(), 48.0)
                                    } else {
                                        vec2(0.0, 0.0)
                                    })
                                    .truncate(),
                                )
                                .on_hover_text(format!("Go to line {}", symbol.line + 1))
                                .clicked()
                            {
                                *self.jump_to_line = Some(symbol.line);
                                ui.ctx().request_repaint();
                            }
                        });
                    },
                );
            });
    }
}

fn source_actions(ui: &mut egui::Ui, file: &mut SourceFile, dark: bool, search_width: f32) {
    let document = egui::Id::new(("source-actions", &file.path));
    ui.push_id(document, |ui| {
        source_action_controls(ui, file, dark, search_width)
    });
}

fn source_action_controls(ui: &mut egui::Ui, file: &mut SourceFile, dark: bool, search_width: f32) {
    let theme = crate::ui_kit::theme(dark, crate::Workspace::Reader);
    let chrome = crate::ui_kit::chrome(dark);
    if let Some(state) = &mut file.html {
        crate::html_presentation_ui::controls(ui, state, &file.path, file.html_secondary);
        if state.preview {
            return;
        }
    }
    let placeholder = if file.table.is_some() {
        "Filter rows"
    } else {
        "Find in file"
    };
    if crate::mobile::enabled(ui.ctx()) {
        let extra = usize::from(file.markdown.is_some())
            + usize::from(file.svg.is_some())
            + usize::from(!file.symbols.is_empty() && !file.render_markdown);
        let buttons = 1 + extra;
        let search = (ui.available_width()
            - buttons as f32 * (48.0 + ui.spacing().item_spacing.x)
            - if file.svg.is_some() { 32.0 } else { 0.0 })
        .max(1.0);
        ui.add_sized(
            [search, 48.0],
            egui::TextEdit::singleline(&mut file.query).hint_text(placeholder),
        );
        if file.markdown.is_some() {
            let label = if file.render_markdown {
                "View source"
            } else {
                "Preview Markdown"
            };
            let icon = if file.render_markdown {
                "code-xml"
            } else {
                "book-open"
            };
            let button = ui
                .add_sized(
                    [48.0, 48.0],
                    egui::Button::image(crate::icons::image(icon, 20.0, chrome.ink)),
                )
                .on_hover_text(label);
            button.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            if button.clicked() {
                file.render_markdown = !file.render_markdown;
            }
        }
        if file.svg.is_some() {
            let label = if file.render_svg { "Source" } else { "Preview" };
            if ui
                .add_sized([80.0, 48.0], egui::Button::new(label))
                .clicked()
            {
                file.render_svg = !file.render_svg;
            }
        }
        let copy = ui
            .add_sized(
                [48.0, 48.0],
                egui::Button::image(crate::icons::image("copy", 20.0, chrome.ink)),
            )
            .on_hover_text("Copy source");
        copy.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Copy source")
        });
        if copy.clicked() {
            ui.ctx().copy_text(file.text.clone());
        }
        if !file.symbols.is_empty() && !file.render_markdown {
            let label = if file.show_outline {
                "Hide outline"
            } else {
                "Show outline"
            };
            let outline = ui
                .add_sized(
                    [48.0, 48.0],
                    egui::Button::image(crate::icons::image("panel-right", 20.0, chrome.ink))
                        .selected(file.show_outline),
                )
                .on_hover_text(label);
            outline
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            if outline.clicked() {
                file.show_outline = !file.show_outline;
            }
        }
        return;
    }
    egui_shadcn::input_with_props(
        ui,
        &theme,
        egui_shadcn::InputProps::new("source-find", &mut file.query)
            .placeholder(placeholder)
            .width(search_width),
    );
    if file.markdown.is_some() {
        if !cfg!(target_os = "android")
            && crate::voice::narration_available_in_ui(ui.ctx())
            && ui
                .add(egui::Button::image_and_text(
                    crate::icons::image("book-open", 14.0, chrome.ink),
                    "Read aloud",
                ))
                .on_hover_text("Read the Markdown document aloud")
                .clicked()
        {
            file.read_aloud_request = file.markdown.as_ref().map(markdown_speech_text);
        }
        let label = if file.render_markdown {
            "View source"
        } else {
            "Preview Markdown"
        };
        let preview_toggle = ui.add(
            egui::Button::image(crate::icons::image(
                if file.render_markdown {
                    "code-xml"
                } else {
                    "book-open"
                },
                15.0,
                chrome.ink,
            ))
            .min_size(vec2(29.0, 29.0))
            .corner_radius(6),
        );
        preview_toggle
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        if preview_toggle.on_hover_text(label).clicked() {
            file.render_markdown = !file.render_markdown;
        }
    }
    let copy = ui.add(
        egui::Button::image(crate::icons::image("copy", 15.0, chrome.ink))
            .min_size(vec2(29.0, 29.0))
            .corner_radius(6),
    );
    copy.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Copy source"));
    if copy.on_hover_text("Copy source").clicked() {
        ui.ctx().copy_text(file.text.clone());
    }
    if !file.symbols.is_empty() && !file.render_markdown {
        let label = if file.show_outline {
            "Hide outline"
        } else {
            "Show outline"
        };
        let response = ui.add(
            egui::Button::image(crate::icons::image(
                "panel-right",
                15.0,
                if file.show_outline {
                    crate::Workspace::Reader.accent(dark)
                } else {
                    chrome.ink
                },
            ))
            .min_size(vec2(29.0, 29.0))
            .corner_radius(6),
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        if response.on_hover_text(label).clicked() {
            file.show_outline = !file.show_outline;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;

    #[cfg(target_os = "macos")]
    #[test]
    fn html_preview_is_explicit_and_returning_to_source_preserves_the_file() {
        use egui_kittest::kittest::Queryable;
        struct Fixture(SourceFile);
        impl eframe::App for Fixture {
            fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
                crate::html_presentation_ui::begin_frame(ui.ctx());
                show(ui, &mut self.0, false);
            }
        }
        let path = std::env::temp_dir().join(format!(
            "polymath-html-preview-ui-{}.html",
            std::process::id()
        ));
        let text = "<!doctype html><html><body><h1>Local preview fixture</h1><p>Readable content.</p><script>window.__importedScript = true;</script></body></html>";
        fs::write(&path, text).expect("write synthetic HTML fixture");
        let file = SourceFile::load(&path).expect("load HTML source");
        assert!(!file.html_previewing());
        assert!(
            file.html
                .as_ref()
                .expect("HTML controls")
                .document
                .is_none()
        );
        let mut harness = Harness::builder()
            .with_size(vec2(900.0, 650.0))
            .build_eframe(|_| Fixture(file));
        harness.run_steps(3);
        harness.get_by_label("Preview HTML").click();
        harness.run_steps(3);
        assert!(harness.state().0.html_previewing());
        let state = harness.state().0.html.as_ref().expect("HTML preview state");
        assert!(state.error.is_none(), "{:?}", state.error);
        assert_eq!(state.slide_count(), 1);
        assert!(harness.query_by_label("Present").is_some());
        let warning_count = state
            .document
            .as_ref()
            .expect("prepared document")
            .warnings()
            .len();
        assert!(warning_count > 0);
        harness.get_by_label("Present").click();
        harness.run_steps(3);
        assert!(harness.state().0.html_presenting());
        harness
            .get_by_label(&format!("Details · {warning_count}"))
            .click();
        harness.run_steps(3);
        assert!(harness.query_by_label("Preview details").is_some());
        harness.key_press(egui::Key::Escape);
        harness.run_steps(2);
        assert!(harness.query_by_label("Preview details").is_none());
        assert!(
            harness.state().0.html_presenting(),
            "Escape dismisses Details before ending the show"
        );
        harness.key_press(egui::Key::Escape);
        harness.run_steps(2);
        assert!(!harness.state().0.html_presenting());
        harness.get_by_label("Source").click();
        harness.run_steps(3);
        assert!(!harness.state().0.html_previewing());
        assert_eq!(harness.state().0.text, text);
        assert_eq!(fs::read_to_string(&path).expect("read original"), text);
        fs::remove_file(path).expect("remove synthetic fixture");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn secondary_html_preview_requests_primary_without_loading_a_hidden_view() {
        use egui_kittest::kittest::Queryable;
        struct Fixture(SourceFile);
        impl eframe::App for Fixture {
            fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
                show(ui, &mut self.0, false);
            }
        }
        let path = std::env::temp_dir().join(format!(
            "polymath-html-secondary-ui-{}.html",
            std::process::id()
        ));
        fs::write(&path, "<html><body>Secondary preview fixture</body></html>").expect("fixture");
        let mut source = SourceFile::load(&path).expect("source");
        source.html_secondary = true;
        let mut harness = Harness::builder()
            .with_size(vec2(520.0, 650.0))
            .build_eframe(|_| Fixture(source));
        harness.run_steps(3);
        harness.get_by_label("Preview HTML").click();
        harness.run_steps(3);
        let state = harness.state().0.html.as_ref().expect("HTML state");
        assert!(state.activate_in_primary);
        assert!(!state.preview);
        assert!(state.document.is_none());
        harness
            .state_mut()
            .0
            .html
            .as_mut()
            .expect("HTML state")
            .preview = true;
        harness.run_steps(3);
        assert!(harness.query_by_label("Open preview").is_some());
        assert!(harness.query_by_label("View source").is_some());
        fs::remove_file(path).expect("remove fixture");
    }

    #[test]
    fn mobile_markdown_toolbar_omits_unavailable_read_aloud() {
        use egui_kittest::kittest::Queryable;
        let path = std::env::temp_dir().join(format!(
            "polymath-markdown-mobile-speech-{}.md",
            std::process::id()
        ));
        fs::write(&path, "# Synthetic notes\n\nA test paragraph.").expect("fixture");
        let mut file = SourceFile::load(&path).expect("load fixture");
        fs::remove_file(path).expect("remove fixture");
        let mut harness = Harness::builder()
            .with_size(vec2(600.0, 160.0))
            .build_ui(|ui| {
                egui_extras::install_image_loaders(ui.ctx());
                ui.ctx()
                    .data_mut(|data| data.insert_temp(egui::Id::new("polymath.mobile"), true));
                source_actions(ui, &mut file, false, 144.0);
            });
        harness.run_steps(3);
        assert!(harness.query_by_label("Read aloud").is_none());
        assert!(harness.query_by_label("View source").is_some());
    }

    #[test]
    fn switching_source_documents_keeps_scroll_and_search_with_their_file() {
        use egui_kittest::kittest::Queryable;
        struct Fixture {
            files: [SourceFile; 2],
            current: usize,
        }
        impl eframe::App for Fixture {
            fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
                show(ui, &mut self.files[self.current], false);
            }
        }
        let base =
            std::env::temp_dir().join(format!("polymath-source-scroll-{}", std::process::id()));
        fs::create_dir_all(&base).expect("fixture directory");
        let markdown = base.join("first.md");
        let source = base.join("second.txt");
        fs::write(
            &markdown,
            format!(
                "# Notes\n{}Reading target marker\n",
                "Earlier line\n".repeat(90)
            ),
        )
        .expect("markdown fixture");
        fs::write(
            &source,
            format!(
                "Source opening line\n{}",
                "Another source line\n".repeat(120)
            ),
        )
        .expect("text fixture");
        let files = [
            SourceFile::load(&markdown).expect("markdown"),
            SourceFile::load(&source).expect("source"),
        ];
        fs::remove_dir_all(&base).expect("remove fixture");
        let mut harness = Harness::builder()
            .with_size(vec2(360.0, 520.0))
            .build_eframe(|_| Fixture { files, current: 0 });
        harness.state_mut().files[0].query = "Reading target marker".into();
        harness.run_steps(5);
        assert!(harness.query_by_label("Reading target marker").is_some());
        harness.state_mut().current = 1;
        harness.run_steps(4);
        assert!(
            harness.query_by_label("Source opening line").is_some(),
            "a fresh source file must not inherit the searched document's scroll"
        );
        assert!(harness.state().files[1].query.is_empty());
        harness.state_mut().current = 0;
        harness.run_steps(4);
        assert!(
            harness.query_by_label("Reading target marker").is_some(),
            "returning to the searched file restores its own position"
        );
        assert_eq!(harness.state().files[0].query, "Reading target marker");
    }

    struct MarkdownFixture(SourceFile);

    impl eframe::App for MarkdownFixture {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            show(ui, &mut self.0, false);
        }
    }

    #[test]
    fn markdown_opens_in_formatted_preview_with_source_available() {
        let path = std::env::temp_dir().join(format!(
            "polymath-markdown-preview-{}.md",
            std::process::id()
        ));
        fs::write(
            &path,
            "# Notes\n\n**Important** text.\n\n| Item | Status |\n| --- | --- |\n| One | Done |\n",
        )
        .expect("write markdown fixture");
        let mut file = SourceFile::load(&path).expect("load markdown");
        assert!(file.render_markdown);
        assert!(file.markdown.as_ref().is_some_and(|flow| {
            flow.blocks
                .iter()
                .any(|block| matches!(block, FBlock::Table(_)))
        }));
        file.render_markdown = false;
        assert_eq!(file.lines[0], "# Notes");
        fs::remove_file(path).expect("remove fixture");
    }

    #[test]
    fn narration_reads_rendered_markdown_and_plain_text_without_changing_sources() {
        for (extension, content, expected) in [
            (
                "md",
                "# Notes\n\nThis is **important**.",
                "This is important.",
            ),
            (
                "txt",
                "A plain passage.\nSecond line.",
                "A plain passage.\nSecond line.",
            ),
            ("svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"/>", ""),
        ] {
            let path = std::env::temp_dir().join(format!(
                "polymath-narration-source-{}.{}",
                std::process::id(),
                extension
            ));
            fs::write(&path, content).unwrap();
            let file = SourceFile::load(&path).unwrap();
            if expected.is_empty() {
                assert!(file.speech_text().is_none());
            } else {
                let speech = file.speech_text().unwrap();
                assert!(speech.contains(expected));
                assert!(!speech.contains("**"));
            }
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn markdown_read_aloud_uses_rendered_text() {
        let flow = wordcraft_formats::markdown::parse(
            "# Notes\n\nThis is **important**.\n\n| Item | Status |\n| --- | --- |\n| One | Done |\n",
        );
        let speech = markdown_speech_text(&flow);
        assert!(speech.contains("Notes"));
        assert!(speech.contains("This is important."));
        assert!(speech.contains("One, Done"));
        assert!(!speech.contains("**"));
        assert!(!speech.contains("---"));
    }

    #[test]
    fn markdown_preview_renders_blocks_as_a_page() {
        let path = std::env::temp_dir().join(format!(
            "polymath-markdown-render-{}.md",
            std::process::id()
        ));
        fs::write(
            &path,
            "# A heading\n\nA **bold** paragraph.\n\n- First\n- Second\n\n| Name | Value |\n| --- | --- |\n| A | B |\n",
        )
        .expect("write markdown fixture");
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_theme(egui::Theme::Light)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                crate::home_fonts::install(&cc.egui_ctx);
                MarkdownFixture(SourceFile::load(&path).expect("load markdown"))
            });
        harness.run_steps(4);
        assert!(harness.state().0.render_markdown);
        if std::env::var_os("POLYMATH_RENDER_MARKDOWN_TESTS").is_some() {
            let capture = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/native-qa/markdown-0610/preview.png");
            fs::create_dir_all(capture.parent().unwrap()).unwrap();
            harness.render().unwrap().save(capture).unwrap();
        }
        fs::remove_file(path).expect("remove fixture");
    }

    #[test]
    fn phone_markdown_table_preserves_document_selection_viewport() {
        use egui_kittest::kittest::Queryable;
        let path = std::env::temp_dir().join(format!(
            "polymath-markdown-selection-{}.md",
            std::process::id()
        ));
        fs::write(&path, "Opening paragraph before the table.\n\n| Name | Value |\n| --- | --- |\n| A | B |\n\nClosing paragraph after the table.\n").unwrap();
        let mut harness = Harness::builder()
            .with_size(vec2(360.0, 760.0))
            .build_eframe(|cc| {
                crate::home_fonts::install(&cc.egui_ctx);
                cc.egui_ctx
                    .data_mut(|data| data.insert_temp(egui::Id::new("polymath.mobile"), true));
                let mut file = SourceFile::load(&path).unwrap();
                file.touch_select = true;
                MarkdownFixture(file)
            });
        harness.run_steps(4);
        let (_, target) = harness
            .ctx
            .data(|data| {
                data.get_temp::<(String, egui::Rect)>(egui::Id::new("phone-selection-target"))
            })
            .expect("document selection viewport");
        for label in [
            "Opening paragraph before the table.",
            "Closing paragraph after the table.",
        ] {
            let paragraph = harness.get_by_label(label).rect();
            assert!(
                target.contains_rect(paragraph),
                "selection target {target:?} must include {label}: {paragraph:?}"
            );
        }
        assert!(harness.ctx.content_rect().contains_rect(target));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn reads_utf8_utf16_and_rejects_binary() {
        assert_eq!(
            decode_text(b"print('hello')\n"),
            Ok("print('hello')\n".into())
        );
        assert_eq!(decode_text(&[0xff, 0xfe, b'a', 0]), Ok("a".into()));
        assert!(decode_text(b"hello\0world").is_err());
        assert!(decode_text(&[0xff, 0xfe, b'a']).is_err());
    }

    #[test]
    fn outlines_markdown_and_code_without_treating_plain_text_as_code() {
        let lines = vec!["# Chapter".to_owned(), "pub fn read() {}".to_owned()];
        assert_eq!(collect_symbols(&lines, "MD").len(), 1);
        assert_eq!(collect_symbols(&lines, "RS").len(), 1);
        assert!(collect_symbols(&lines, "TXT").is_empty());
    }

    #[test]
    fn csv_preview_preserves_quoted_cells_and_finds_export_header() {
        let mut table = DelimitedTable::parse(
            "Campaign Export\nCampaign Name,example\nid,camera,location\n1,\"North, Gate\",A\n2,South,B\n",
            false,
        )
        .unwrap();
        assert_eq!(table.intro.len(), 2);
        assert_eq!(table.headers, ["id", "camera", "location"]);
        assert_eq!(table.rows[0][1], "North, Gate");
        assert!(table.widths.iter().all(|width| *width >= 108.0));
        table.filter("south");
        assert_eq!(table.visible_rows, [1]);
        table.filter("");
        assert_eq!(table.visible_rows, [0, 1]);
    }

    #[test]
    fn source_jump_accepts_last_line_and_rejects_out_of_range() {
        let path =
            std::env::temp_dir().join(format!("polymath-source-jump-{}.txt", std::process::id()));
        std::fs::write(&path, "first\nsecond\nlast").expect("write source fixture");
        let mut source = SourceFile::load(&path).expect("load source fixture");
        assert_eq!(source.go_to_line(3), Ok(()));
        assert_eq!(source.jump_to_line, Some(2));
        assert!(source.go_to_line(0).is_err());
        assert!(source.go_to_line(4).is_err());
        std::fs::remove_file(path).expect("remove source fixture");
    }
}
