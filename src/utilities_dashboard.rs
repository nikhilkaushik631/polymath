//! Native tool library: browse operations without replacing their scratch work.
use super::*;
use egui::{Align2, FontId, Rect, Sense, Stroke, StrokeKind, WidgetInfo, WidgetType};

struct Group {
    name: &'static str,
    title: &'static str,
    icon: &'static str,
}

impl Group {
    fn navigation_label(&self) -> &'static str {
        // The separate Images workspace launcher remains available below.
        if self.name == "Images" {
            "Image tools"
        } else {
            self.name
        }
    }
}

const GROUPS: &[Group] = &[
    Group {
        name: "Files",
        title: "Files & archives",
        icon: "folder-open",
    },
    Group {
        name: "Text",
        title: "Text & writing",
        icon: "type",
    },
    Group {
        name: "Data",
        title: "Structured data",
        icon: "rows-3",
    },
    Group {
        name: "Developer",
        title: "Code & web",
        icon: "code-xml",
    },
    Group {
        name: "Calculators",
        title: "Math & conversions",
        icon: "ruler",
    },
    Group {
        name: "Design",
        title: "Design",
        icon: "palette",
    },
    Group {
        name: "Images",
        title: "Icons & app assets",
        icon: "image-plus",
    },
    Group {
        name: "Security",
        title: "Security & privacy",
        icon: "shield-check",
    },
    Group {
        name: "Business",
        title: "Business & money",
        icon: "tag",
    },
];

impl Utilities {
    /// Navigation changes neither input nor job state and never evicts a draft.
    pub fn browse(&mut self, category: &str) -> Result<(), String> {
        if !category.is_empty() && !available_tools().any(|tool| tool.category == category) {
            return Err("Choose an existing tool category.".into());
        }
        self.back();
        self.category = category.into();
        self.query.clear();
        self.favorites_only = false;
        self.recent_only = false;
        self.notice = None;
        Ok(())
    }

    pub fn take_workspace_request(&mut self) -> Option<Workspace> {
        self.requested_workspace.take()
    }

    fn choose_from_library(&mut self, id: &'static str) {
        if let Err(error) = self.select(id) {
            self.notice = Some(error);
        }
    }

    pub(super) fn filtered_tools(&self) -> Vec<&'static Tool> {
        let query = self.query.to_lowercase();
        let words: Vec<_> = query.split_whitespace().collect();
        let mut tools: Vec<_> = available_tools()
            .filter(|tool| {
                (self.category.is_empty() || self.category == tool.category)
                    && (!self.favorites_only
                        || self.preferences.favorites.iter().any(|id| id == tool.id))
                    && (!self.recent_only || self.preferences.recent.iter().any(|id| id == tool.id))
                    && {
                        let aliases = match tool.id {
                            "case-converter" => "camel case camel-case camelCase",
                            "csv-delimiter-converter" => "csv formatter csv-formatter csv to tsv csv-to-tsv tsv to csv tsv-to-csv",
                            _ => "",
                        };
                        let haystack = format!(
                            "{} {} {} {} {}",
                            tool.name, tool.id, tool.description, tool.category, aliases
                        )
                        .to_lowercase();
                        words.iter().all(|word| haystack.contains(word))
                    }
            })
            .collect();
        if self.recent_only {
            tools.sort_by_key(|tool| self.preferences.recent.iter().position(|id| id == tool.id));
        } else {
            tools.sort_by_key(|tool| (tool.category, tool.name));
        }
        tools
    }

    pub(super) fn navigation_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        let colors = ui_kit::chrome(dark);
        #[cfg(not(target_os = "android"))]
        let browsing = !self.business_documents_visible;
        #[cfg(target_os = "android")]
        let browsing = true;
        // Reserve module navigation independently of the category scroll. At
        // shorter heights the same routes remain in one keyboard-accessible menu.
        let compact_workspaces = ui.available_height() < 500.0;
        ui.spacing_mut().item_spacing.y = 2.0;
        navigation_heading(ui, "Library", dark);
        if nav_row(
            ui,
            "Overview",
            "layout-grid",
            None,
            browsing
                && self.selected.is_none()
                && self.category.is_empty()
                && !self.favorites_only
                && !self.recent_only,
            dark,
        )
        .clicked()
        {
            let _ = self.browse("");
        }
        if nav_row(
            ui,
            "Favorites",
            "star",
            Some(
                self.preferences
                    .favorites
                    .iter()
                    .filter(|id| available_tool(id).is_some())
                    .count(),
            ),
            browsing && self.selected.is_none() && self.favorites_only,
            dark,
        )
        .clicked()
        {
            let _ = self.browse("");
            self.favorites_only = true;
        }
        if nav_row(
            ui,
            "Recently used",
            "clock",
            Some(
                self.preferences
                    .recent
                    .iter()
                    .filter(|id| available_tool(id).is_some())
                    .count(),
            ),
            browsing && self.selected.is_none() && self.recent_only,
            dark,
        )
        .clicked()
        {
            let _ = self.browse("");
            self.recent_only = true;
        }
        ui.add_space(14.0);
        navigation_heading(ui, "Categories", dark);
        let workspace_rows = if cfg!(target_os = "android") {
            4.0
        } else {
            5.0
        };
        let footer_height = if compact_workspaces {
            70.0
        } else {
            workspace_rows * 32.0 + 38.0
        };
        egui::ScrollArea::vertical()
            .id_salt("tool-library-categories")
            .max_height((ui.available_height() - footer_height).max(30.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for group in GROUPS
                    .iter()
                    .filter(|group| available_tools().any(|tool| tool.category == group.name))
                {
                    let count = available_tools()
                        .filter(|tool| tool.category == group.name)
                        .count();
                    if nav_row(
                        ui,
                        group.navigation_label(),
                        group.icon,
                        Some(count),
                        browsing
                            && self
                                .selected
                                .and_then(available_tool)
                                .map_or(self.category == group.name, |tool| {
                                    tool.category == group.name
                                }),
                        dark,
                    )
                    .clicked()
                    {
                        let _ = self.browse(group.name);
                    }
                }
            });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        if compact_workspaces {
            // Native menu positions outside the clipped category scroll and
            // supports Escape, arrow keys and Tab without duplicate routes.
            ui.menu_button(
                RichText::new("Workspaces")
                    .font(library_medium(ui, 12.5))
                    .color(colors.ink),
                |ui| {
                    ui.set_width(190.0);
                    self.workspace_navigation_ui(ui, dark, true);
                },
            )
            .response
            .on_hover_text("Documents, PDF Tools, Images, Media tools and Compress");
        } else {
            navigation_heading(ui, "Workspaces", dark);
            self.workspace_navigation_ui(ui, dark, false);
        }
    }

    fn workspace_navigation_ui(&mut self, ui: &mut egui::Ui, dark: bool, in_menu: bool) {
        #[cfg(not(target_os = "android"))]
        if nav_row(
            ui,
            "Documents",
            "file-text",
            None,
            self.business_documents_visible,
            dark,
        )
        .on_hover_text("Create an invoice or open an existing business document")
        .clicked()
        {
            self.open_business_documents();
            if in_menu {
                ui.close();
            }
        }
        for (workspace, icon) in [
            (Workspace::Tools, "file-text"),
            (Workspace::Images, "image"),
            (Workspace::Video, "play"),
            (Workspace::Compress, "file-down"),
        ] {
            let name = if workspace == Workspace::Video && !cfg!(target_os = "android") {
                "Media tools"
            } else {
                workspace.label()
            };
            let response = nav_row(ui, name, icon, None, false, dark);
            let colors = ui_kit::chrome(dark);
            crate::icons::paint(
                ui,
                Rect::from_center_size(
                    response.rect.right_center() - vec2(11.0, 0.0),
                    vec2(12.0, 12.0),
                ),
                "arrow-up-right",
                12.0,
                colors.muted,
            );
            if response.clicked() {
                self.requested_workspace = Some(workspace);
                if in_menu {
                    ui.close();
                }
            }
        }
    }

    pub(super) fn library_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        let narrow = mobile || ui.ctx().content_rect().width() < 720.0;
        egui::ScrollArea::vertical()
            .id_salt("utility-catalogue-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(if narrow { 14 } else { 4 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if !narrow && ui.available_width() >= 650.0 {
                            let search_width = (ui.available_width() * 0.46).min(400.0);
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width() - search_width - 16.0, 50.0),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| library_title(ui, dark),
                                );
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.set_width(search_width);
                                    self.search_ui(ui, dark, mobile);
                                });
                            });
                        } else {
                            library_title(ui, dark);
                            ui.add_space(6.0);
                            self.search_ui(ui, dark, mobile);
                        }
                        if narrow {
                            ui.add_space(8.0);
                            self.compact_navigation_ui(ui, dark);
                        }
                        let filtered = !self.query.trim().is_empty()
                            || !self.category.is_empty()
                            || self.favorites_only
                            || self.recent_only;
                        if filtered {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                if !self.category.is_empty() {
                                    ui.label(RichText::new(&self.category).color(colors.muted));
                                }
                                if filter_button(ui, "Clear filters", false, dark).clicked() {
                                    let _ = self.browse("");
                                }
                            });
                        }
                        if let Some(notice) = &self.notice {
                            ui.add_space(8.0);
                            ui.colored_label(ui.visuals().error_fg_color, notice);
                        }
                        ui.add_space(14.0);
                        if !filtered {
                            // These are the user's actual kept, existing Utilities,
                            // not synthetic activity or inferred favorites.
                            let selected: Vec<_> = SELECTED_TOOLS.iter()
                                .filter_map(|id| available_tool(id)).collect();
                            self.tool_section(ui, "Selected tools", &selected, dark, false);
                            let mut shown: std::collections::BTreeSet<_> =
                                selected.iter().map(|tool| tool.id).collect();
                            let drafts: Vec<_> = self.sessions.iter()
                                .filter_map(|(id, session)| {
                                    let tool = available_tool(id)?;
                                    (!shown.contains(tool.id)
                                        && (session.has_input_work(tool)
                                            || self.request_workspace_has_work(id)
                                            || self.file_workspace_has_work(id)
                                            || session.output.is_some()
                                            || session.error.is_some()
                                            || self.job.as_ref().is_some_and(|job| job.tool == *id)))
                                    .then_some(tool)
                                }).collect();
                            self.tool_section(ui, "Continue working", &drafts, dark, false);
                            shown.extend(drafts.iter().map(|tool| tool.id));
                            for group in GROUPS {
                                let mut tools: Vec<_> = available_tools()
                                    .filter(|tool| tool.category == group.name && !shown.contains(tool.id))
                                    .collect();
                                tools.sort_by_key(|tool| tool.name);
                                let more = tools.len() < available_tools().filter(|tool| tool.category == group.name).count();
                                self.tool_section(ui, group.title, &tools, dark, more);
                            }
                        } else {
                            let tools = self.filtered_tools();
                            #[cfg(not(target_os = "android"))]
                            let documents = if !self.query.trim().is_empty()
                                && (self.category.is_empty() || self.category == "Business")
                                && !self.favorites_only && !self.recent_only
                            {
                                crate::business_documents::BusinessDocuments::search_matches(&self.query)
                            } else { Vec::new() };
                            #[cfg(not(target_os = "android"))]
                            let document_count = documents.len();
                            #[cfg(target_os = "android")]
                            let document_count = 0;
                            let title = if self.favorites_only {
                                "Favorites"
                            } else if self.recent_only {
                                "Recently used"
                            } else if self.category.is_empty() {
                                "Search results"
                            } else {
                                GROUPS.iter().find(|group| group.name == self.category)
                                    .map_or(self.category.as_str(), |group| group.title)
                            };
                            section_heading(ui, title, tools.len() + document_count, dark, false);
                            ui.add_space(8.0);
                            #[cfg(not(target_os = "android"))]
                            for kind in documents {
                                let response = ui.add(
                                    egui::Button::image_and_text(
                                        crate::icons::image("file-text", 18.0, colors.muted),
                                        RichText::new(format!("{} · Documents", kind.title()))
                                            .font(library_medium(ui, 13.0)),
                                    )
                                    .wrap()
                                    .fill(colors.surface)
                                    .stroke(Stroke::new(1.0, colors.line))
                                    .corner_radius(8)
                                    .min_size(vec2(ui.available_width(), 44.0)),
                                );
                                focus_ring(ui, &response, dark);
                                if response.clicked() {
                                    self.open_business_documents();
                                    self.business_documents.select(kind);
                                }
                            }
                            if tools.is_empty() && document_count == 0 {
                                ui.add_space(12.0);
                                let (heading, explanation) = if self.favorites_only && self.query.trim().is_empty() {
                                    ("No favorites yet", "Choose the star on a tool to keep it here.")
                                } else if self.recent_only && self.query.trim().is_empty() {
                                    ("No recently used tools", "Open a tool from the library and it will appear here.")
                                } else {
                                    ("No tools found", "Try a different name, task or format, or clear your filters.")
                                };
                                ui.label(RichText::new(heading).font(library_heading(ui, 15.0)));
                                ui.label(RichText::new(explanation).color(colors.muted));
                            } else if self.category.is_empty() && !self.recent_only {
                                let mut start = 0;
                                while start < tools.len() {
                                    let category = tools[start].category;
                                    let end = start + tools[start..].iter()
                                        .take_while(|tool| tool.category == category).count();
                                    let heading = GROUPS.iter().find(|group| group.name == category)
                                        .map_or(category, |group| group.title);
                                    self.tool_section(ui, heading, &tools[start..end], dark, false);
                                    start = end;
                                }
                            } else {
                                self.tool_grid(ui, &tools, dark);
                            }
                        }
                        ui.add_space(16.0);
                    });
            });
    }

    fn compact_navigation_ui(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.horizontal_wrapped(|ui| {
            let category_picker = egui::ComboBox::from_id_salt("utility-category-picker")
                .selected_text(if self.category.is_empty() {
                    "All categories"
                } else {
                    &self.category
                })
                .width(150.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.category.is_empty(), "All categories")
                        .clicked()
                    {
                        let _ = self.browse("");
                    }
                    for group in GROUPS
                        .iter()
                        .filter(|group| available_tools().any(|tool| tool.category == group.name))
                    {
                        if ui
                            .selectable_label(self.category == group.name, group.navigation_label())
                            .clicked()
                        {
                            let _ = self.browse(group.name);
                        }
                    }
                });
            category_picker.response.widget_info(|| {
                let mut info =
                    WidgetInfo::labeled(WidgetType::ComboBox, ui.is_enabled(), "Tool category");
                info.current_text_value = Some(if self.category.is_empty() {
                    "All categories".into()
                } else {
                    self.category.clone()
                });
                info
            });
            if filter_button(ui, "Favorites only", self.favorites_only, dark).clicked() {
                self.favorites_only = !self.favorites_only;
                self.recent_only = false;
            }
            if filter_button(ui, "Recent tools", self.recent_only, dark).clicked() {
                self.recent_only = !self.recent_only;
                self.favorites_only = false;
            }
        });
        ui.horizontal_wrapped(|ui| {
            #[cfg(not(target_os = "android"))]
            if filter_button(ui, "Documents", false, dark)
                .on_hover_text("Create an invoice or open an existing business document")
                .clicked()
            {
                self.open_business_documents();
            }
            ui.menu_button("Files & media", |ui| {
                for workspace in [
                    Workspace::Tools,
                    Workspace::Images,
                    Workspace::Video,
                    Workspace::Compress,
                ] {
                    let name = if workspace == Workspace::Video && !cfg!(target_os = "android") {
                        "Media tools"
                    } else {
                        workspace.label()
                    };
                    if ui.button(name).clicked() {
                        self.requested_workspace = Some(workspace);
                        ui.close();
                    }
                }
            });
        });
    }

    fn search_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        let label = ui.label(RichText::new("Search tools").font(library_medium(ui, 12.0)));
        let search = ui
            .add_sized(
                [ui.available_width(), if mobile { 44.0 } else { 34.0 }],
                egui::TextEdit::singleline(&mut self.query)
                    .id(egui::Id::unique("utility-library-search"))
                    .hint_text("Find a name, task or format")
                    .char_limit(200)
                    .font(FontId::proportional(13.0))
                    .background_color(colors.surface)
                    .margin(egui::Margin {
                        left: 36,
                        right: 12,
                        top: 7,
                        bottom: 7,
                    }),
            )
            .labelled_by(label.id);
        ui.painter().rect_stroke(
            search.rect,
            8,
            Stroke::new(
                1.0,
                if search.has_focus() {
                    Workspace::Utilities.accent(dark)
                } else {
                    colors.muted.lerp_to_gamma(colors.surface, 0.25)
                },
            ),
            StrokeKind::Inside,
        );
        crate::icons::paint(
            ui,
            Rect::from_center_size(
                search.rect.left_center() + vec2(19.0, 0.0),
                vec2(17.0, 17.0),
            ),
            "search",
            17.0,
            colors.muted,
        );
        focus_ring(ui, &search, dark);
        if std::mem::take(&mut self.focus_search) {
            search.request_focus();
        }
    }

    fn tool_section(
        &mut self,
        ui: &mut egui::Ui,
        heading: &str,
        tools: &[&'static Tool],
        dark: bool,
        more: bool,
    ) {
        if tools.is_empty() {
            return;
        }
        ui.push_id(heading, |ui| {
            section_heading(ui, heading, tools.len(), dark, more);
            ui.add_space(8.0);
            self.tool_grid(ui, tools, dark);
            ui.add_space(12.0);
        });
    }

    fn tool_grid(&mut self, ui: &mut egui::Ui, tools: &[&'static Tool], dark: bool) {
        let columns = tool_columns(ui.available_width());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for row in tools.chunks(columns) {
                ui.columns(columns, |uis| {
                    let layouts: Vec<_> = uis
                        .iter()
                        .zip(row.iter())
                        .map(|(column, tool)| tool_card_layout(column, tool, dark))
                        .collect();
                    let row_height = layouts
                        .iter()
                        .map(|layout| layout.height)
                        .fold(0.0, f32::max);
                    for ((column, tool), layout) in uis.iter_mut().zip(row.iter()).zip(layouts) {
                        let favorite = self.preferences.favorites.iter().any(|id| id == tool.id);
                        let action = tool_row(column, tool, favorite, dark, layout, row_height);
                        if action.favorite {
                            if favorite {
                                self.preferences.favorites.retain(|id| id != tool.id);
                            } else {
                                self.preferences.favorites.push(tool.id.into());
                            }
                            self.preferences_changed = true;
                        }
                        if action.open {
                            self.choose_from_library(tool.id);
                        }
                    }
                });
                ui.add_space(2.0);
            }
        });
    }
}

const SELECTED_TOOLS: &[&str] = &[
    "json-formatter",
    "http-client",
    "folder-inspector",
    "hex-viewer",
    "add-days",
];

fn tool_columns(width: f32) -> usize {
    if width >= 900.0 {
        3
    } else if width >= 560.0 {
        2
    } else {
        1
    }
}

fn section_heading(ui: &mut egui::Ui, title: &str, count: usize, dark: bool, more: bool) {
    let colors = ui_kit::chrome(dark);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(title)
                .font(library_heading(ui, 15.0))
                .color(colors.ink),
        );
        ui.label(
            RichText::new(if more {
                format!("{count} more")
            } else {
                count.to_string()
            })
            .font(library_medium(ui, 12.0))
            .color(colors.muted),
        );
    });
}

/// Task symbols make neighboring operations distinguishable without introducing
/// a separate accent palette or replacing their explicit names.
fn tool_icon(tool: &Tool) -> &'static str {
    let id = tool.id;
    if id == "http-client" {
        "globe"
    } else if id == "folder-inspector" {
        "folder-open"
    } else if id == "hex-viewer" {
        "file-code"
    } else if id == "add-days" {
        "clock"
    } else if id.contains("url") || id.contains("link") || id.starts_with("utm-") {
        "link"
    } else if id.contains("json") || id.contains("jwt") {
        "braces"
    } else if id.contains("time")
        || id.contains("date")
        || id.contains("clock")
        || id == "stopwatch"
        || id.contains("age-calculator")
    {
        "clock"
    } else if id.contains("password") || id.contains("encrypt") || id.contains("decrypt") {
        "file-lock-2"
    } else if id.contains("hash") || id.contains("count") {
        "hash"
    } else if id.contains("sort") || id.contains("reverse") {
        "arrow-up-down"
    } else if id.contains("convert") || id.contains("encode") || id.contains("decode") {
        "arrow-left-right"
    } else if id.contains("thread") || id.contains("list") {
        "list-ordered"
    } else if id.contains("extract") || id.contains("inspect") {
        "scan-text"
    } else {
        GROUPS
            .iter()
            .find(|group| group.name == tool.category)
            .map_or("wrench", |group| group.icon)
    }
}

fn library_title(ui: &mut egui::Ui, dark: bool) {
    let colors = ui_kit::chrome(dark);
    ui.label(
        RichText::new("Tool library")
            .font(library_heading(ui, 22.0))
            .color(colors.ink),
    );
    ui.label(
        RichText::new(format!("{} tools", available_tools().count()))
            .size(12.0)
            .color(colors.muted),
    );
}

fn library_heading(ui: &egui::Ui, size: f32) -> FontId {
    if crate::home_fonts::ready(ui.ctx()) {
        crate::home_fonts::heading(size)
    } else {
        FontId::proportional(size)
    }
}

fn library_medium(ui: &egui::Ui, size: f32) -> FontId {
    if crate::home_fonts::ready(ui.ctx()) {
        crate::home_fonts::medium(size)
    } else {
        FontId::proportional(size)
    }
}

fn navigation_heading(ui: &mut egui::Ui, label: &str, dark: bool) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(label)
            .font(library_medium(ui, 11.0))
            .color(ui_kit::chrome(dark).muted),
    );
    ui.add_space(5.0);
}

fn nav_row(
    ui: &mut egui::Ui,
    label: &str,
    icon: &str,
    count: Option<usize>,
    selected: bool,
    dark: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Utilities.accent(dark);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), selected, label));
    let pressed = response.is_pointer_button_down_on();
    if selected || response.hovered() || response.has_focus() || pressed {
        ui.painter().rect_filled(
            rect,
            5,
            if selected {
                colors.surface.lerp_to_gamma(accent, 0.10)
            } else {
                colors.hover
            },
        );
    }
    if selected {
        ui.painter().rect_filled(
            Rect::from_min_max(
                rect.left_top() + vec2(0.0, 7.0),
                rect.left_bottom() + vec2(3.0, -7.0),
            ),
            1,
            accent,
        );
    }
    crate::icons::paint(
        ui,
        Rect::from_center_size(rect.left_center() + vec2(18.0, 0.0), vec2(16.0, 16.0)),
        icon,
        16.0,
        if selected { accent } else { colors.muted },
    );
    ui.painter().text(
        rect.left_center() + vec2(33.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        if selected {
            library_medium(ui, 12.0)
        } else {
            FontId::proportional(12.0)
        },
        colors.ink,
    );
    if let Some(count) = count {
        let badge = Rect::from_center_size(rect.right_center() - vec2(17.0, 0.0), vec2(24.0, 18.0));
        ui.painter().rect_filled(
            badge,
            4,
            if selected {
                colors.surface.lerp_to_gamma(accent, 0.15)
            } else {
                colors.canvas
            },
        );
        ui.painter().text(
            badge.center(),
            Align2::CENTER_CENTER,
            count,
            FontId::proportional(10.5),
            if selected { accent } else { colors.muted },
        );
    }
    focus_ring(ui, &response, dark);
    if response.gained_focus() {
        response.scroll_to_me(Some(egui::Align::Center));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn filter_button(ui: &mut egui::Ui, label: &str, selected: bool, dark: bool) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let response = ui.add(
        egui::Button::new(RichText::new(label).color(colors.ink))
            .selected(selected)
            .corner_radius(7)
            .fill(if selected {
                colors.hover
            } else {
                colors.surface
            })
            .stroke(Stroke::new(
                1.0,
                if selected {
                    Workspace::Utilities.accent(dark)
                } else {
                    colors.muted.lerp_to_gamma(colors.surface, 0.25)
                },
            ))
            .min_size(vec2(0.0, 44.0)),
    );
    focus_ring(ui, &response, dark);
    response
}

struct ToolCardLayout {
    name: std::sync::Arc<egui::Galley>,
    detail: std::sync::Arc<egui::Galley>,
    heading_height: f32,
    detail_y: f32,
    favorite_size: f32,
    height: f32,
}

fn tool_summary(tool: &Tool) -> &str {
    match tool.id {
        "json-formatter" => "Format JSON with readable indentation and exact numbers.",
        "http-client" => "Send an HTTP request and inspect its response.",
        "folder-inspector" => "Inspect a chosen folder's files and sizes.",
        "hex-viewer" => "Read a file's bytes in hexadecimal and text.",
        "add-days" => "Move a date forward or backward by days.",
        _ => tool
            .description
            .split(". ")
            .next()
            .unwrap_or(tool.description),
    }
}

fn tool_card_layout(ui: &egui::Ui, tool: &Tool, dark: bool) -> ToolCardLayout {
    let colors = ui_kit::chrome(dark);
    let width = ui.available_width();
    let favorite_size = if ui.ctx().content_rect().width() < 720.0 {
        44.0
    } else {
        34.0
    };
    // The action rail is separate from the launch target. Wrapped text is
    // measured inside that target, so it never runs beneath the favorite star.
    let launch_width = width - favorite_size - 8.0;
    let name = ui.painter().layout(
        tool.name.into(),
        library_heading(ui, 14.0),
        colors.ink,
        (launch_width - 52.0).max(1.0),
    );
    let detail = ui.painter().layout(
        tool_summary(tool).into(),
        FontId::proportional(12.5),
        colors.muted,
        (launch_width - 24.0).max(1.0),
    );
    let heading_height = name.size().y.max(24.0);
    let detail_y = 12.0 + heading_height + 7.0;
    let height = (detail_y + detail.size().y + 14.0).max(favorite_size + 16.0);
    ToolCardLayout {
        name,
        detail,
        heading_height,
        detail_y,
        favorite_size,
        height,
    }
}

struct ToolCardAction {
    open: bool,
    favorite: bool,
}

fn tool_row(
    ui: &mut egui::Ui,
    tool: &Tool,
    favorite: bool,
    dark: bool,
    layout: ToolCardLayout,
    row_height: f32,
) -> ToolCardAction {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Utilities.accent(dark);
    let ToolCardLayout {
        name,
        detail,
        heading_height,
        detail_y,
        favorite_size,
        height,
    } = layout;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), height.max(row_height)));
    let launch_rect = Rect::from_min_max(rect.min, rect.max - vec2(favorite_size + 8.0, 0.0));
    let favorite_rect = Rect::from_min_size(
        egui::pos2(launch_rect.right(), rect.top() + 7.0),
        vec2(favorite_size, favorite_size),
    );
    // Disjoint sibling targets keep starring separate from launching. Extend
    // the launch hit area below the star without adding a second focus stop or
    // accessible button; its response is unioned into the named launch action.
    let response = ui.interact(
        launch_rect,
        ui.make_persistent_id(("launch-tool", tool.id)),
        Sense::click(),
    );
    let rail_response = ui.interact(
        Rect::from_min_max(
            egui::pos2(launch_rect.right(), favorite_rect.bottom()),
            rect.max,
        ),
        ui.make_persistent_id(("launch-tool-rail", tool.id)),
        Sense::CLICK,
    );
    let response = response.union(rail_response);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), tool.name));
    let favorite_response = ui.interact(
        favorite_rect,
        ui.make_persistent_id(("favorite-tool", tool.id)),
        Sense::click(),
    );
    let favorite_label = if favorite {
        format!("Remove {} from favorites", tool.name)
    } else {
        format!("Add {} to favorites", tool.name)
    };
    favorite_response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Button,
            ui.is_enabled(),
            favorite,
            &favorite_label,
        )
    });
    let active = response.hovered() || response.is_pointer_button_down_on();
    ui.painter().rect_filled(
        rect,
        9,
        if response.is_pointer_button_down_on() {
            colors.hover.lerp_to_gamma(accent, 0.08)
        } else if active {
            colors.hover
        } else {
            colors.surface
        },
    );
    ui.painter().rect_stroke(
        rect,
        9,
        Stroke::new(
            1.0,
            if active {
                colors.muted.lerp_to_gamma(accent, 0.45)
            } else {
                colors.line
            },
        ),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_size(
        rect.min + vec2(12.0, 12.0 + (heading_height - 24.0) * 0.5),
        vec2(24.0, 24.0),
    );
    crate::icons::paint(
        ui,
        icon_rect,
        tool_icon(tool),
        19.0,
        if active { accent } else { colors.muted },
    );
    ui.painter().galley(
        rect.min + vec2(44.0, 12.0 + (heading_height - name.size().y) * 0.5),
        name,
        colors.ink,
    );
    ui.painter()
        .galley(rect.min + vec2(12.0, detail_y), detail, colors.muted);
    if favorite || favorite_response.hovered() || favorite_response.has_focus() {
        ui.painter().rect_filled(
            favorite_rect.shrink(2.0),
            7,
            if favorite {
                colors.surface.lerp_to_gamma(accent, 0.10)
            } else {
                colors.hover
            },
        );
    }
    crate::icons::paint(
        ui,
        favorite_rect,
        "star",
        17.0,
        if favorite { accent } else { colors.muted },
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            8,
            Stroke::new(2.0, accent),
            StrokeKind::Inside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(Some(egui::Align::Center));
    }
    focus_ring(ui, &favorite_response, dark);
    let open = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tool.description)
        .clicked();
    let favorite = favorite_response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(favorite_label)
        .clicked();
    ToolCardAction { open, favorite }
}

fn focus_ring(ui: &egui::Ui, response: &egui::Response, dark: bool) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            7,
            Stroke::new(2.0, Workspace::Utilities.accent(dark)),
            StrokeKind::Inside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(Some(egui::Align::Center));
    }
}
