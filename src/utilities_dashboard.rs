//! Native tool library: browse operations without replacing their scratch work.
use super::*;
use egui::{Align2, FontId, Rect, Sense, Stroke, StrokeKind, WidgetInfo, WidgetType};

struct Group {
    name: &'static str,
    title: &'static str,
    detail: &'static str,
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
        detail: "Compare files, inspect sizes and bytes, and work with ZIP archives.",
        icon: "folder-open",
    },
    Group {
        name: "Text",
        title: "Text & writing",
        detail: "Clean up, compare, extract and reshape text.",
        icon: "type",
    },
    Group {
        name: "Data",
        title: "Structured data",
        detail: "Format JSON, work with tables and convert data.",
        icon: "rows-3",
    },
    Group {
        name: "Developer",
        title: "Code & web",
        detail: "Inspect URLs, networks, encodings and code.",
        icon: "code-xml",
    },
    Group {
        name: "Calculators",
        title: "Math & conversions",
        detail: "Calculate, convert units and work with dates.",
        icon: "ruler",
    },
    Group {
        name: "Design",
        title: "Design",
        detail: "Build palettes, CSS styles and type scales.",
        icon: "palette",
    },
    Group {
        name: "Images",
        title: "Icons & app assets",
        detail: "Create favicons, ICO files and image packages for apps.",
        icon: "image-plus",
    },
    Group {
        name: "Security",
        title: "Security & privacy",
        detail: "Generate passwords, inspect tokens and hash text.",
        icon: "shield-check",
    },
    Group {
        name: "Business",
        title: "Business & money",
        detail: "Work out prices, revenue and marketing metrics.",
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
                        let haystack = format!(
                            "{} {} {} {}",
                            tool.name, tool.id, tool.description, tool.category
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
        ui.spacing_mut().item_spacing.y = 2.0;
        egui::ScrollArea::vertical()
            .id_salt("tool-library-navigation")
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("TOOL LIBRARY")
                        .size(11.0)
                        .strong()
                        .color(colors.muted),
                );
                ui.add_space(8.0);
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
                    Some(self.preferences.favorites.len()),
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
                    Some(self.preferences.recent.len()),
                    browsing && self.selected.is_none() && self.recent_only,
                    dark,
                )
                .clicked()
                {
                    let _ = self.browse("");
                    self.recent_only = true;
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Categories")
                        .small()
                        .strong()
                        .color(colors.muted),
                );
                ui.add_space(8.0);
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
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                #[cfg(not(target_os = "android"))]
                if nav_row(
                    ui,
                    "Documents",
                    "file-text",
                    None,
                    self.business_documents_visible,
                    dark,
                )
                .clicked()
                {
                    self.open_business_documents();
                }
                ui.label(
                    RichText::new("Files & media")
                        .small()
                        .strong()
                        .color(colors.muted),
                );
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
                    if nav_row(ui, name, icon, None, false, dark).clicked() {
                        self.requested_workspace = Some(workspace);
                    }
                }
            });
    }

    pub(super) fn library_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        let narrow = mobile || ui.ctx().content_rect().width() < 720.0;
        egui::ScrollArea::vertical()
            .id_salt("utility-catalogue-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(if narrow { 16 } else { 4 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        // A single heading/search band gives the tools the useful work area.
                        // Stack it before search would become too narrow to type a task.
                        if !narrow && ui.available_width() >= 650.0 {
                            let search_width = (ui.available_width() * 0.54).min(520.0);
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width() - search_width - 20.0, 62.0),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| library_title(ui, dark),
                                );
                                ui.add_space(12.0);
                                ui.vertical(|ui| {
                                    ui.set_width(search_width);
                                    self.search_ui(ui, dark, mobile);
                                });
                            });
                        } else {
                            library_title(ui, dark);
                            ui.add_space(12.0);
                            self.search_ui(ui, dark, mobile);
                        }
                        let filtered = !self.query.trim().is_empty()
                            || !self.category.is_empty()
                            || self.favorites_only
                            || self.recent_only;
                        if narrow || filtered {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                // Desktop navigation already provides these two destinations.
                                if narrow {
                                    if filter_button(
                                        ui,
                                        "Favorites only",
                                        self.favorites_only,
                                        dark,
                                    )
                                    .clicked()
                                    {
                                        self.favorites_only = !self.favorites_only;
                                        if self.favorites_only {
                                            self.recent_only = false;
                                        }
                                    }
                                    if filter_button(ui, "Recent tools", self.recent_only, dark)
                                        .clicked()
                                    {
                                        self.recent_only = !self.recent_only;
                                        if self.recent_only {
                                            self.favorites_only = false;
                                        }
                                    }
                                }
                                if filtered
                                    && filter_button(ui, "Clear filters", false, dark).clicked()
                                {
                                    let _ = self.browse("");
                                }
                            });
                        }
                        let overview = self.query.trim().is_empty()
                            && self.category.is_empty()
                            && !self.favorites_only
                            && !self.recent_only;
                        // The overview already has large category targets. Keep the
                        // compact shortcuts for filtered lists, where they save a trip back.
                        if narrow && !overview {
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                for group in GROUPS.iter().filter(|group| available_tools().any(|tool| tool.category == group.name)) {
                                    if ui
                                        .add(
                                            egui::Button::new(group.navigation_label())
                                                .selected(self.category == group.name)
                                                .min_size(vec2(0.0, 44.0)),
                                        )
                                        .clicked()
                                    {
                                        let _ = self.browse(group.name);
                                    }
                                }
                            });
                        }
                        if let Some(notice) = &self.notice {
                            ui.add_space(8.0);
                            ui.colored_label(ui.visuals().error_fg_color, notice);
                        }
                        ui.add_space(if narrow { 16.0 } else { 20.0 });
                        #[cfg(not(target_os = "android"))]
                        if (self.category.is_empty() || self.category == "Business") && !self.favorites_only && !self.recent_only {
                            if self.query.trim().is_empty() {
                            if ui.add(egui::Button::image_and_text(
                                crate::icons::image("file-text", 20.0, Workspace::Utilities.accent(dark)),
                                "Business documents\nInvoices, quotes, receipts and shipping documents",
                            ).wrap().fill(colors.surface).stroke(Stroke::new(1.0, colors.line)).min_size(vec2(ui.available_width(), 64.0))).clicked() {
                                self.open_business_documents();
                            }
                            ui.add_space(16.0);
                            } else {
                                for kind in crate::business_documents::BusinessDocuments::search_matches(&self.query) {
                                    if ui.add(egui::Button::image_and_text(
                                        crate::icons::image("file-text", 20.0, Workspace::Utilities.accent(dark)),
                                        format!("{} · Business documents", kind.title()),
                                    ).wrap().fill(colors.surface).stroke(Stroke::new(1.0, colors.line)).min_size(vec2(ui.available_width(), 48.0))).clicked() {
                                        self.open_business_documents();
                                        self.business_documents.select(kind);
                                    }
                                }
                            }
                        }
                        if overview {
                            let drafts: Vec<_> = self
                                .sessions
                                .iter()
                                .filter_map(|(id, session)| {
                                    let tool = available_tool(id)?;
                                    (session.has_input_work(tool)
                                        || self.request_workspace_has_work(id)
                                        || self.file_workspace_has_work(id)
                                        || session.output.is_some()
                                        || session.error.is_some()
                                        || self.job.as_ref().is_some_and(|job| job.tool == *id))
                                    .then_some(tool)
                                })
                                .collect();
                            self.tool_section(ui, "Continue working", &drafts, dark);
                            let favorites: Vec<_> = self
                                .preferences
                                .favorites
                                .iter()
                                .filter_map(|id| available_tool(id))
                                .take(4)
                                .collect();
                            self.tool_section(ui, "Your favorites", &favorites, dark);
                            // Do not repeat the same entries in the adjacent continuation section.
                            let recent: Vec<_> = self
                                .preferences
                                .recent
                                .iter()
                                .filter_map(|id| available_tool(id))
                                .filter(|tool| {
                                    !drafts.iter().any(|draft| draft.id == tool.id)
                                        && !favorites.iter().any(|favorite| favorite.id == tool.id)
                                })
                                .take(4)
                                .collect();
                            self.tool_section(ui, "Recently used", &recent, dark);
                            ui.label(
                                RichText::new("Browse categories").font(library_heading(ui, 18.0)),
                            );
                            ui.add_space(12.0);
                            let columns = if ui.available_width() >= 960.0 {
                                3
                            } else if ui.available_width() >= 540.0 {
                                2
                            } else {
                                1
                            };
                            let groups: Vec<_> = GROUPS.iter()
                                .filter(|group| available_tools().any(|tool| tool.category == group.name))
                                .collect();
                            for chunk in groups.chunks(columns) {
                                ui.columns(columns, |uis| {
                                    let height = uis
                                        .iter()
                                        .zip(chunk.iter())
                                        .map(|(column, group)| {
                                            group_card_height(column, group, dark)
                                        })
                                        .fold(0.0, f32::max);
                                    for (column, group) in uis.iter_mut().zip(chunk.iter()) {
                                        self.group_ui(column, group, dark, height);
                                    }
                                });
                                ui.add_space(12.0);
                            }
                            if narrow {
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new("Work with files")
                                        .font(library_heading(ui, 18.0)),
                                );
                                ui.label(
                                    RichText::new("Open the workspace for your document or media.")
                                        .color(colors.muted),
                                );
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    for workspace in [
                                        Workspace::Tools,
                                        Workspace::Images,
                                        Workspace::Video,
                                        Workspace::Compress,
                                    ] {
                                        if ui
                                            .add(
                                                egui::Button::new(format!(
                                                    "Open {}",
                                                    if workspace == Workspace::Video && !cfg!(target_os = "android") { "Media tools" } else { workspace.label() }
                                                ))
                                                .min_size(vec2(0.0, 44.0)),
                                            )
                                            .clicked()
                                        {
                                            self.requested_workspace = Some(workspace);
                                        }
                                    }
                                });
                            }
                        } else {
                            let tools = self.filtered_tools();
                            #[cfg(not(target_os = "android"))]
                            if tools.is_empty()
                                && !self.query.trim().is_empty()
                                && (self.category.is_empty() || self.category == "Business")
                                && !self.favorites_only && !self.recent_only
                                && !crate::business_documents::BusinessDocuments::search_matches(&self.query).is_empty()
                            {
                                // The document workflow matches are already shown above.
                                return;
                            }
                            let title = if self.favorites_only {
                                "Favorites"
                            } else if self.recent_only {
                                "Recently used"
                            } else if self.category.is_empty() {
                                "Search results"
                            } else {
                                GROUPS
                                    .iter()
                                    .find(|group| group.name == self.category)
                                    .map_or(self.category.as_str(), |group| group.title)
                            };
                            ui.label(
                                RichText::new(format!("{title}  ·  {}", tools.len()))
                                    .font(library_heading(ui, 18.0)),
                            );
                            ui.add_space(12.0);
                            if tools.is_empty() {
                                ui.label(
                                    RichText::new("No tools found").font(library_heading(ui, 16.0)),
                                );
                                ui.label("Try another search or clear your filters.");
                                if self.favorites_only {
                                    ui.label(
                                        "Open a tool and choose Add favorite to keep it here.",
                                    );
                                }
                            }
                            if self.category.is_empty() && !self.recent_only {
                                // Keep category boundaries clear without wasting a full-width
                                // row on every individual tool in a wide directory.
                                let mut start = 0;
                                while start < tools.len() {
                                    let category = tools[start].category;
                                    let end = start
                                        + tools[start..]
                                            .iter()
                                            .take_while(|tool| tool.category == category)
                                            .count();
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(
                                            GROUPS
                                                .iter()
                                                .find(|group| group.name == category)
                                                .map_or(category, |group| group.title),
                                        )
                                        .font(library_medium(ui, 12.0))
                                        .color(colors.muted),
                                    );
                                    ui.add_space(6.0);
                                    self.tool_grid(ui, &tools[start..end], dark);
                                    start = end;
                                }
                            } else {
                                self.tool_grid(ui, &tools, dark);
                            }
                        }
                        ui.add_space(20.0);
                    });
            });
    }

    fn search_ui(&mut self, ui: &mut egui::Ui, dark: bool, mobile: bool) {
        let colors = ui_kit::chrome(dark);
        let label = ui.label(RichText::new("Search tools").font(library_medium(ui, 12.0)));
        let search = ui
            .add_sized(
                [ui.available_width(), if mobile { 48.0 } else { 40.0 }],
                egui::TextEdit::singleline(&mut self.query)
                    .id(egui::Id::unique("utility-library-search"))
                    .hint_text("Search by name, task or format")
                    .char_limit(200)
                    .font(FontId::proportional(13.0))
                    .background_color(colors.surface)
                    .margin(egui::Margin {
                        left: 36,
                        right: 12,
                        top: 10,
                        bottom: 10,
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
    ) {
        if tools.is_empty() {
            return;
        }
        ui.label(RichText::new(heading).font(library_heading(ui, 18.0)));
        ui.add_space(8.0);
        self.tool_grid(ui, tools, dark);
        ui.add_space(20.0);
    }

    fn tool_grid(&mut self, ui: &mut egui::Ui, tools: &[&'static Tool], dark: bool) {
        // Two readable cards beat a wall of long rows. A narrow library remains
        // one column; keyboard order follows the visual row order in both modes.
        let columns = if ui.available_width() >= 660.0 { 2 } else { 1 };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for pair in tools.chunks(columns) {
                ui.columns(columns, |uis| {
                    let layouts: Vec<_> = uis
                        .iter()
                        .zip(pair.iter())
                        .map(|(column, tool)| tool_card_layout(column, tool, dark))
                        .collect();
                    let row_height = layouts
                        .iter()
                        .map(|layout| layout.height)
                        .fold(0.0, f32::max);
                    for ((column, tool), layout) in uis.iter_mut().zip(pair.iter()).zip(layouts) {
                        if tool_row(column, tool, dark, layout, row_height).clicked() {
                            self.choose_from_library(tool.id);
                        }
                    }
                });
                ui.add_space(8.0);
            }
        });
    }

    fn group_ui(&mut self, ui: &mut egui::Ui, group: &Group, dark: bool, row_height: f32) {
        let colors = ui_kit::chrome(dark);
        let accent = Workspace::Utilities.accent(dark);
        let width = ui.available_width();
        let count = available_tools()
            .filter(|tool| tool.category == group.name)
            .count();
        let GroupCardLayout {
            title,
            detail,
            header_height,
            detail_y,
            height,
        } = group_card_layout(ui, group, dark);
        let count_label = ui.painter().layout_no_wrap(
            format!("{count} tools"),
            library_medium(ui, 11.0),
            colors.muted,
        );
        let title_y = 14.0 + (header_height - title.size().y) * 0.5;
        let height = height.max(row_height);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        response.widget_info(|| {
            WidgetInfo::labeled(
                WidgetType::Button,
                ui.is_enabled(),
                format!("Browse {}", group.name),
            )
        });
        let active = response.hovered() || response.is_pointer_button_down_on();
        ui.painter().rect_filled(
            rect,
            10,
            if response.is_pointer_button_down_on() {
                colors.hover.lerp_to_gamma(accent, 0.12)
            } else if active {
                colors.hover
            } else {
                colors.surface
            },
        );
        ui.painter().rect_stroke(
            rect,
            10,
            Stroke::new(1.0, if active { accent } else { colors.line }),
            StrokeKind::Inside,
        );
        let badge = Rect::from_min_size(
            rect.min + vec2(14.0, 14.0 + (header_height - 32.0) * 0.5),
            vec2(32.0, 32.0),
        );
        ui.painter().rect_filled(
            badge,
            7,
            accent.gamma_multiply(if dark { 0.14 } else { 0.08 }),
        );
        crate::icons::paint(ui, badge, group.icon, 18.0, accent);
        ui.painter()
            .galley(rect.min + vec2(56.0, title_y), title, colors.ink);
        ui.painter()
            .galley(rect.min + vec2(14.0, detail_y), detail, colors.muted);
        // Keep the registry count as quiet metadata. The full tile is the
        // destination; it does not need a second footer styled like a button.
        ui.painter().galley(
            egui::pos2(
                rect.left() + 14.0,
                rect.bottom() - 12.0 - count_label.size().y,
            ),
            count_label,
            colors.muted,
        );
        crate::icons::paint(
            ui,
            Rect::from_center_size(
                egui::pos2(rect.right() - 21.0, rect.top() + 14.0 + header_height * 0.5),
                vec2(14.0, 14.0),
            ),
            "chevron-right",
            14.0,
            accent,
        );
        focus_ring(ui, &response, dark);
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            let _ = self.browse(group.name);
        }
    }
}

struct GroupCardLayout {
    title: std::sync::Arc<egui::Galley>,
    detail: std::sync::Arc<egui::Galley>,
    header_height: f32,
    detail_y: f32,
    height: f32,
}

fn group_card_layout(ui: &egui::Ui, group: &Group, dark: bool) -> GroupCardLayout {
    let colors = ui_kit::chrome(dark);
    let title = ui.painter().layout(
        group.title.into(),
        library_heading(ui, 15.0),
        colors.ink,
        (ui.available_width() - 94.0).max(1.0),
    );
    let detail = ui.painter().layout(
        group.detail.into(),
        FontId::proportional(12.0),
        colors.muted,
        (ui.available_width() - 28.0).max(1.0),
    );
    let header_height = title.size().y.max(32.0);
    let detail_y = 14.0 + header_height + 6.0;
    let count_height = ui
        .painter()
        .layout_no_wrap("0 tools".into(), library_medium(ui, 11.0), colors.muted)
        .size()
        .y;
    let height = detail_y + detail.size().y + 6.0 + count_height + 12.0;
    GroupCardLayout {
        title,
        detail,
        header_height,
        detail_y,
        height,
    }
}

fn group_card_height(ui: &egui::Ui, group: &Group, dark: bool) -> f32 {
    group_card_layout(ui, group, dark).height
}

/// Task symbols make neighboring operations distinguishable without introducing
/// a separate accent palette or replacing their explicit names.
fn tool_icon(tool: &Tool) -> &'static str {
    let id = tool.id;
    if id.contains("url") || id.contains("link") || id.starts_with("utm-") {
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
            .font(library_heading(ui, 24.0))
            .color(colors.ink),
    );
    ui.label(
        RichText::new(format!(
            "{} tools · local processing; HTTP sends on request",
            available_tools().count()
        ))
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

fn nav_row(
    ui: &mut egui::Ui,
    label: &str,
    icon: &str,
    count: Option<usize>,
    selected: bool,
    dark: bool,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    // Desktop-only rail: give workspace shortcuts more room at 125% while
    // retaining a comfortably clickable full-width row and focus scrolling.
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), selected, label));
    let pressed = response.is_pointer_button_down_on();
    if selected || response.hovered() || response.has_focus() || pressed {
        ui.painter().rect_filled(
            rect,
            7,
            if selected {
                colors
                    .surface
                    .lerp_to_gamma(Workspace::Utilities.accent(dark), 0.10)
            } else {
                colors.hover
            },
        );
    }
    if selected || pressed {
        ui.painter().rect_stroke(
            rect,
            7,
            Stroke::new(
                1.0,
                Workspace::Utilities
                    .accent(dark)
                    .lerp_to_gamma(colors.surface, 0.50),
            ),
            StrokeKind::Inside,
        );
    }
    crate::icons::paint(
        ui,
        Rect::from_center_size(rect.left_center() + vec2(21.0, 0.0), vec2(18.0, 18.0)),
        icon,
        18.0,
        if selected {
            Workspace::Utilities.accent(dark)
        } else {
            colors.muted
        },
    );
    ui.painter().text(
        rect.left_center() + vec2(39.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        if selected {
            library_medium(ui, 13.0)
        } else {
            FontId::proportional(13.0)
        },
        colors.ink,
    );
    if let Some(count) = count {
        ui.painter().text(
            rect.right_center() - vec2(8.0, 0.0),
            Align2::RIGHT_CENTER,
            count,
            FontId::proportional(11.0),
            colors.muted,
        );
    }
    focus_ring(ui, &response, dark);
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
    height: f32,
}

fn tool_card_layout(ui: &egui::Ui, tool: &Tool, dark: bool) -> ToolCardLayout {
    let colors = ui_kit::chrome(dark);
    let width = ui.available_width();
    let name = ui.painter().layout(
        tool.name.into(),
        library_heading(ui, 14.0),
        colors.ink,
        (width - 98.0).max(1.0),
    );
    let detail = ui.painter().layout(
        tool.description
            .split(". ")
            .next()
            .unwrap_or(tool.description)
            .into(),
        FontId::proportional(12.0),
        colors.muted,
        (width - 66.0).max(1.0),
    );
    let heading_height = name.size().y.max(28.0);
    let detail_y = 12.0 + heading_height + 6.0;
    let height = detail_y + detail.size().y + 12.0;
    ToolCardLayout {
        name,
        detail,
        heading_height,
        detail_y,
        height,
    }
}

fn tool_row(
    ui: &mut egui::Ui,
    tool: &Tool,
    dark: bool,
    layout: ToolCardLayout,
    row_height: f32,
) -> egui::Response {
    let colors = ui_kit::chrome(dark);
    let accent = Workspace::Utilities.accent(dark);
    let width = ui.available_width();
    let ToolCardLayout {
        name,
        detail,
        heading_height,
        detail_y,
        height,
    } = layout;
    // Use the actual wrapped galleys for both measurement and paint. Single
    // columns retain their natural height; pairs share the taller card's height.
    let height = height.max(row_height);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), tool.name));
    let active = response.hovered() || response.is_pointer_button_down_on();
    ui.painter().rect_filled(
        rect,
        9,
        if response.is_pointer_button_down_on() {
            colors.hover.lerp_to_gamma(accent, 0.12)
        } else if active {
            colors.hover
        } else {
            colors.surface
        },
    );
    ui.painter().rect_stroke(
        rect,
        9,
        Stroke::new(1.0, if active { accent } else { colors.line }),
        StrokeKind::Inside,
    );
    let icon = tool_icon(tool);
    let icon_rect = Rect::from_min_size(rect.min + vec2(14.0, 12.0), vec2(28.0, 28.0));
    ui.painter().rect_filled(
        icon_rect,
        7,
        accent.gamma_multiply(if dark { 0.14 } else { 0.08 }),
    );
    crate::icons::paint(ui, icon_rect, icon, 17.0, accent);
    ui.painter().galley(
        rect.min + vec2(52.0, 12.0 + (heading_height - name.size().y) * 0.5),
        name,
        colors.ink,
    );
    ui.painter()
        .galley(rect.min + vec2(52.0, detail_y), detail, colors.muted);
    let launch_rect =
        Rect::from_center_size(rect.right_top() + vec2(-25.0, 26.0), vec2(24.0, 24.0));
    ui.painter().rect_filled(
        launch_rect,
        6,
        if active { colors.surface } else { colors.hover },
    );
    crate::icons::paint(
        ui,
        launch_rect,
        "chevron-right",
        14.0,
        if active { accent } else { colors.muted },
    );
    focus_ring(ui, &response, dark);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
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
