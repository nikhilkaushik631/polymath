//! Searchable task directory beside the existing Reader canvas and dialogs.
//! This module never edits a PDF or writes an export itself.
use crate::pdf_tool_catalogue::{self as catalogue, PdfPanel, PdfTool, PdfToolGroup, PdfToolRoute};
use crate::{Polymath, Workspace, ui_kit};
use eframe::App as _;
use egui::{RichText, Vec2};

pub(crate) struct PdfToolsDashboard {
    visible: bool,
    query: String,
    group: Option<PdfToolGroup>,
    #[cfg(test)]
    geometry: DirectoryGeometry,
}

#[cfg(test)]
#[derive(Default)]
struct DirectoryGeometry {
    clip: Option<egui::Rect>,
    first_card: Option<egui::Rect>,
    first_action: Option<egui::Rect>,
}

/// Give the first task room without taking over the document canvas.
fn narrow_directory_height(available: f32) -> f32 {
    let available = available.max(0.0);
    (available * 0.65).min(420.0)
}

impl Default for PdfToolsDashboard {
    fn default() -> Self {
        Self {
            visible: true,
            query: String::new(),
            group: None,
            #[cfg(test)]
            geometry: DirectoryGeometry::default(),
        }
    }
}

fn input_outline(ui: &egui::Ui, response: &egui::Response, dark: bool) {
    let color = if response.has_focus() {
        Workspace::Tools.accent(dark)
    } else if response.hovered() {
        ui_kit::chrome(dark).muted
    } else {
        ui_kit::chrome(dark).line
    };
    ui.painter().rect_stroke(
        response.rect,
        6,
        egui::Stroke::new(if response.has_focus() { 1.5 } else { 1.0 }, color),
        egui::StrokeKind::Inside,
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    OpenPdf,
    Task(&'static str),
    AllReaderTools,
}

impl PdfToolsDashboard {
    pub(super) fn browse(&mut self) {
        self.visible = true;
    }
    pub(super) fn hide(&mut self) {
        self.visible = false;
    }

    fn filtered(&self) -> impl Iterator<Item = &'static PdfTool> + '_ {
        catalogue::enabled().filter(|tool| {
            self.group.is_none_or(|group| tool.group == group) && tool.matches(&self.query)
        })
    }

    /// Resolve from the controlled catalogue and recheck at click time. No raw command input.
    fn select(&mut self, id: &str, has_pdf: bool) -> Result<PdfToolRoute, &'static str> {
        let tool = catalogue::find(id).ok_or("This PDF tool is not in the task directory.")?;
        if let Some(reason) = tool.disabled_reason(has_pdf) {
            return Err(reason);
        }
        self.visible = false;
        Ok(tool.route)
    }

    fn all_reader_tools(&mut self) {
        self.visible = false;
        // Retain query/group so returning to the directory resumes the user's search.
    }

    fn directory(
        &mut self,
        ui: &mut egui::Ui,
        has_pdf: bool,
        dark: bool,
        height: f32,
    ) -> Option<Action> {
        #[cfg(test)]
        {
            self.geometry = DirectoryGeometry::default();
        }
        let output = egui::ScrollArea::vertical()
            .id_salt("pdf-task-directory-scroll")
            .auto_shrink([false, false])
            .max_height(height.min(ui.available_height()).max(48.0))
            .show(ui, |ui| {
                self.directory_contents(ui, has_pdf, dark, height.is_finite())
            });
        #[cfg(test)]
        {
            self.geometry.clip = Some(output.inner_rect.intersect(ui.clip_rect()));
        }
        output.inner
    }

    fn directory_contents(
        &mut self,
        ui: &mut egui::Ui,
        has_pdf: bool,
        dark: bool,
        compact: bool,
    ) -> Option<Action> {
        let colors = ui_kit::chrome(dark);
        let theme = ui_kit::theme(dark, Workspace::Tools);
        let mut action = None;
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        ui.spacing_mut().interact_size.y = 34.0;
        if !compact {
            ui.label(
                RichText::new("PDF tools")
                    .size(19.0)
                    .strong()
                    .color(colors.ink),
            );
            ui.label(
                RichText::new("Choose a task for your document.")
                    .size(12.0)
                    .color(colors.muted),
            );
        }
        if !has_pdf {
            ui.label(
                RichText::new("Open a PDF to edit or export its pages.")
                    .size(12.0)
                    .color(colors.muted),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if egui_shadcn::Button::new("Open PDF")
                .variant(egui_shadcn::ButtonVariant::Outline)
                .size(egui_shadcn::ButtonSize::Default)
                .show(ui, &theme)
                .clicked()
            {
                action = Some(Action::OpenPdf);
            }
            if ui
                .add(
                    egui::Button::new("All Reader tools")
                        .min_size(Vec2::new(0.0, 34.0))
                        .wrap(),
                )
                .on_hover_text(
                    "Open the complete Reader catalogue, including tools outside this directory.",
                )
                .clicked()
            {
                action = Some(Action::AllReaderTools);
            }
        });
        let search_label = ui.label(RichText::new("Find a PDF tool").size(12.0).strong());
        let search = ui.add_sized(
            Vec2::new(ui.available_width(), 34.0),
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Search pages, marks, export…")
                .char_limit(256)
                .desired_width(f32::INFINITY),
        );
        input_outline(ui, &search, dark);
        search.labelled_by(search_label.id);
        let category_label = ui.label(RichText::new("Category").size(12.0).strong());
        let category = egui::ComboBox::from_id_salt("pdf-task-group")
            .selected_text(self.group.map_or("All tasks", PdfToolGroup::label))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.group, None, "All tasks");
                for group in PdfToolGroup::ALL {
                    ui.selectable_value(&mut self.group, Some(group), group.label());
                }
            })
            .response;
        input_outline(ui, &category, dark);
        category.labelled_by(category_label.id);
        ui.separator();
        let tools: Vec<_> = self.filtered().collect();
        ui.set_min_width(ui.available_width());
        if tools.is_empty() {
            ui.label("No matching PDF tools.");
            if ui.button("Clear search and filters").clicked() {
                self.query.clear();
                self.group = None;
            }
        }
        for group in PdfToolGroup::ALL {
            let group_tools: Vec<_> = tools.iter().filter(|tool| tool.group == group).collect();
            if group_tools.is_empty() {
                continue;
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(group.label())
                    .size(14.0)
                    .strong()
                    .color(colors.ink),
            );
            ui.add_space(2.0);
            for tool in group_tools {
                ui.push_id(tool.id, |ui| {
                    let card = egui::Frame::NONE
                        .fill(colors.canvas)
                        .stroke(egui::Stroke::new(1.0, colors.line))
                        .corner_radius(8)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            let disabled = tool.disabled_reason(has_pdf);
                            let response = ui.add_enabled(
                                disabled.is_none(),
                                egui::Button::new(RichText::new(tool.label).size(13.0).strong())
                                    .min_size(Vec2::new(ui.available_width(), 34.0))
                                    .wrap(),
                            );
                            #[cfg(test)]
                            if self.geometry.first_card.is_none() && disabled.is_none() {
                                self.geometry.first_action = Some(response.rect);
                            }
                            if response.gained_focus() {
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                            if response.clicked() {
                                action = Some(Action::Task(tool.id));
                            }
                            if let Some(reason) = disabled {
                                response.on_disabled_hover_text(reason);
                            }
                            ui.label(
                                RichText::new(tool.description)
                                    .size(11.5)
                                    .color(colors.muted),
                            );
                            if let PdfToolRoute::NeedsImplementation(gap) = tool.route {
                                ui.label(
                                    RichText::new(gap.guidance()).size(11.0).color(colors.muted),
                                );
                                let label = "Open All Reader tools";
                                let fallback = ui.add_enabled(
                                    true,
                                    egui::Button::new(label)
                                        .min_size(Vec2::new(ui.available_width(), 34.0))
                                        .wrap(),
                                );
                                #[cfg(test)]
                                if self.geometry.first_card.is_none() && fallback.enabled() {
                                    self.geometry.first_action = Some(fallback.rect);
                                }
                                if fallback.clicked() {
                                    action = Some(Action::AllReaderTools);
                                }
                            }
                        });
                    #[cfg(test)]
                    if self.geometry.first_card.is_none() {
                        self.geometry.first_card = Some(card.response.rect);
                    }
                    #[cfg(not(test))]
                    let _ = card;
                });
                ui.add_space(6.0);
            }
        }
        action
    }
}

impl Polymath {
    pub(super) fn pdf_tools_ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let has_pdf = self
            .reader
            .active_ids()
            .is_some_and(|(_, id)| self.reader.session.get(id).is_some());
        ui.horizontal_wrapped(|ui| {
            let label = if self.pdf_tools.visible {
                "Hide task directory"
            } else {
                "Browse PDF tools"
            };
            if ui
                .add(egui::Button::new(label).min_size(Vec2::new(0.0, 34.0)))
                .clicked()
            {
                self.pdf_tools.visible = !self.pdf_tools.visible;
            }
            if let Some((_, id)) = self.reader.active_ids()
                && let Some(document) = self.reader.session.get(id)
            {
                ui.add(egui::Label::new(RichText::new(&document.name).small()).truncate())
                    .on_hover_text(&document.name);
            }
        });
        let mut action = None;
        if self.pdf_tools.visible {
            self.reader.all_tools_full = false;
            // Reader remains mounted, including async input and hosted dialogs. Suppress only
            // the duplicate All Tools landing rail, not a current editing/annotation panel.
            if self.reader.left == pdfcraft_ui_egui::LeftPanel::AllTools {
                self.reader.set_left_open(false);
                self.reader.all_tools_expanded = false;
            }
            if ui.available_width() >= 640.0 {
                egui::Panel::left("polymath-pdf-task-directory")
                    .exact_size(212.0)
                    .resizable(false)
                    .frame(
                        egui::Frame::NONE
                            .fill(ui_kit::chrome(self.dark).surface)
                            .inner_margin(10),
                    )
                    .show_inside(ui, |ui| {
                        action = self
                            .pdf_tools
                            .directory(ui, has_pdf, self.dark, f32::INFINITY);
                    });
            } else {
                // Narrow layouts keep the document below an inline, bounded directory.
                // No floating popup obscures the page or Reader's confirmation dialog.
                let height = narrow_directory_height(ui.available_height());
                action = self.pdf_tools.directory(ui, has_pdf, self.dark, height);
                ui.separator();
            }
        }
        if let Some(action) = action {
            match action {
                Action::OpenPdf => self.reader.run_command(&ctx, "file.open"),
                Action::AllReaderTools => {
                    self.pdf_tools.all_reader_tools();
                    show_all_reader_tools(&mut self.reader);
                }
                Action::Task(id) => match self.pdf_tools.select(id, has_pdf) {
                    Ok(route) => {
                        if let Err(error) = open_route(&mut self.reader, &ctx, route) {
                            self.reader.notify(error);
                        }
                    }
                    Err(error) => self.reader.notify(error),
                },
            }
        }
        self.reader.ui(ui, frame);
        self.selected_text_speech(ui.ctx(), true);
    }
}

fn show_all_reader_tools(reader: &mut pdfcraft_ui_egui::PdfCraftApp) {
    reader.all_tools_full = false;
    reader.left = pdfcraft_ui_egui::LeftPanel::AllTools;
    reader.set_left_open(true);
    reader.all_tools_expanded = true;
}

/// Existing Reader APIs own every eventual mutation, permission check and save.
fn open_route(
    reader: &mut pdfcraft_ui_egui::PdfCraftApp,
    ctx: &egui::Context,
    route: PdfToolRoute,
) -> Result<(), String> {
    match route {
        PdfToolRoute::Dialog(dialog) => {
            reader.run_command(ctx, dialog.command());
        }
        PdfToolRoute::Properties(tab) => {
            use craft::ui::{dialog::dialog_id, patterns::form_dialogs::HostedParamDialog};
            use pdfcraft_ui_egui::PropsTab;
            let (_, id) = reader
                .active_ids()
                .ok_or("Open a PDF to inspect its properties.")?;
            if reader.session.get(id).is_none() {
                return Err("The selected PDF is no longer open.".into());
            }
            // Open/reuse Reader's revision-bound Properties session; never build a parallel
            // document snapshot or discard an existing Properties draft. Font refresh and
            // live Space Audit measurement remain owned by Reader's properties_pass.
            reader.run_command(ctx, "file.properties");
            let dialog = reader
                .dialogs
                .get_mut_by_id::<HostedParamDialog>(dialog_id("file.properties"))
                .ok_or("Document properties could not be opened.")?;
            let tab = match tab {
                catalogue::PdfPropertiesTab::Fonts => PropsTab::Fonts,
                catalogue::PdfPropertiesTab::Advanced => PropsTab::Advanced,
                catalogue::PdfPropertiesTab::SpaceAudit => PropsTab::SpaceAudit,
            };
            dialog.set_tab(tab.index());
        }
        PdfToolRoute::Panel(PdfPanel::Organize) => {
            let (index, _) = reader
                .active_ids()
                .ok_or("Open a PDF to organize its pages.")?;
            let view = reader
                .views
                .get_mut(index)
                .ok_or("The selected PDF is no longer open.")?;
            view.open_organize();
            reader.all_tools_full = false;
            reader.left = pdfcraft_ui_egui::LeftPanel::Tool("organize");
            reader.set_left_open(true);
        }
        PdfToolRoute::Panel(PdfPanel::Annotate) => {
            let (index, _) = reader.active_ids().ok_or("Open a PDF to annotate it.")?;
            if let Some(view) = reader.views.get_mut(index) {
                view.organize = false;
            }
            reader.all_tools_full = false;
            reader.left = pdfcraft_ui_egui::LeftPanel::Tool("comment");
            reader.set_left_open(true);
            reader.all_tools_expanded = false;
        }
        PdfToolRoute::Panel(PdfPanel::Attachments) => {
            pdfcraft_ui_egui::side_panels::command(
                reader,
                false,
                &serde_json::json!({"panel":"attachments", "open":true}),
            )?;
            reader.all_tools_full = false;
        }
        PdfToolRoute::NeedsImplementation(gap) => return Err(gap.guidance().into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_document_refusal_keeps_directory_and_search_open() {
        let mut state = PdfToolsDashboard::default();
        state.query = "rotate".into();
        assert!(state.select("pdf-rotate", false).is_err());
        assert!(state.visible);
        assert_eq!(state.query, "rotate");
        assert!(state.select("pdf-delete-pages", true).is_err());
        assert!(state.select("page.delete", true).is_err());
    }

    #[test]
    fn rejected_task_cannot_be_opened_by_id_or_found_in_search() {
        let mut state = PdfToolsDashboard::default();
        state.query = "split".into();
        assert!(!state.filtered().any(|tool| tool.id == "pdf-split"));
        assert_eq!(
            state.select("pdf-split", true),
            Err("This tool was removed by your tool selection.")
        );
        assert!(state.visible);
    }

    #[test]
    fn grouped_search_and_return_from_original_catalogue_retain_context() {
        let mut state = PdfToolsDashboard::default();
        state.query = "images".into();
        state.group = Some(PdfToolGroup::Export);
        let ids: Vec<_> = state.filtered().map(|tool| tool.id).collect();
        assert_eq!(ids, vec!["images-to-pdf", "pdf-to-images", "pdf-images"]);
        state.all_reader_tools();
        assert!(!state.visible);
        state.visible = true;
        assert_eq!(
            state.filtered().map(|tool| tool.id).collect::<Vec<_>>(),
            ids
        );
    }

    #[test]
    fn safe_task_selection_opens_exact_route_and_closes_directory() {
        let mut state = PdfToolsDashboard::default();
        assert_eq!(
            state.select("pdf-rotate", true),
            Ok(PdfToolRoute::Dialog(catalogue::PdfDialog::Rotate))
        );
        assert!(!state.visible);
        assert_eq!(
            state.select("pdf-merge", false),
            Ok(PdfToolRoute::Dialog(catalogue::PdfDialog::Combine))
        );
        assert_eq!(
            state.select("pdf-attachments", true),
            Ok(PdfToolRoute::Panel(PdfPanel::Attachments))
        );
    }
    #[test]
    fn original_reader_catalogue_and_panels_preserve_document_identity_and_edits() {
        let ctx = egui::Context::default();
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new_in_host(&ctx, None);
        let bytes = reader
            .session
            .create_blank(200.0, 300.0, 1)
            .expect("synthetic PDF");
        let path = std::env::temp_dir()
            .join("polymath-dashboard-not-written.pdf")
            .to_string_lossy()
            .into_owned();
        reader
            .open_bytes(
                &ctx,
                "Dashboard fixture.pdf",
                Some(path.clone()),
                bytes.as_ref().clone(),
            )
            .expect("open in memory");
        let (_, id) = reader.active_ids().expect("active fixture");
        let before = reader.session.get(id).expect("document");
        let generation = before.edit_generation();
        let dirty = before.dirty;
        let views = reader.views.len();
        for panel in [
            PdfPanel::Organize,
            PdfPanel::Annotate,
            PdfPanel::Attachments,
        ] {
            reader.mode = pdfcraft_ui_egui::Mode::AllTools;
            reader.all_tools_full = true;
            open_route(&mut reader, &ctx, PdfToolRoute::Panel(panel)).expect("panel route");
            assert!(
                !reader.all_tools_full,
                "task panel must uncover the document canvas"
            );
        }
        show_all_reader_tools(&mut reader);
        assert_eq!(reader.left, pdfcraft_ui_egui::LeftPanel::AllTools);
        assert!(reader.left_open());
        assert!(reader.all_tools_expanded);
        assert_eq!(reader.active_ids().map(|(_, id)| id), Some(id));
        assert_eq!(reader.views.len(), views);
        let after = reader.session.get(id).expect("same document");
        assert_eq!(after.path.as_deref(), Some(path.as_str()));
        assert_eq!(after.edit_generation(), generation);
        assert_eq!(after.dirty, dirty);
    }

    #[test]
    fn inspection_routes_open_exact_tabs_without_changing_document_or_properties_draft() {
        use craft::ui::{dialog::dialog_id, patterns::form_dialogs::HostedParamDialog};
        use pdfcraft_ui_egui::PropsTab;
        let ctx = egui::Context::default();
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new_in_host(&ctx, None);
        let bytes = reader
            .session
            .create_blank(200.0, 300.0, 1)
            .expect("synthetic PDF");
        reader
            .open_bytes(&ctx, "Inspect fixture.pdf", None, bytes.as_ref().clone())
            .expect("open in memory");
        let (index, id) = reader.active_ids().expect("active document");
        let before = reader.session.get(id).expect("document");
        let original_bytes = before.bytes.clone();
        let generation = before.edit_generation();
        let dirty = before.dirty;
        let view = (
            reader.views[index].current(),
            reader.views[index].zoom(),
            reader.views[index].selected.items.clone(),
            reader.views[index].organize,
        );
        reader.run_command(&ctx, "file.properties");
        let properties = dialog_id("file.properties");
        reader
            .dialogs
            .set_json_field(
                &ctx,
                properties,
                "title",
                serde_json::json!("Unapplied title draft"),
            )
            .expect("edit Properties draft only");
        for (id_text, tab) in [
            ("pdf-fonts", PropsTab::Fonts),
            ("pdf-version", PropsTab::Advanced),
            ("pdf-size-analyzer", PropsTab::SpaceAudit),
        ] {
            let mut directory = PdfToolsDashboard::default();
            let route = directory.select(id_text, true).expect("safe route");
            open_route(&mut reader, &ctx, route).expect("open tab");
            let dialog = reader
                .dialogs
                .get_by_id::<HostedParamDialog>(properties)
                .expect("normal Properties session");
            assert_eq!(dialog.shown_tab(), tab.index());
            assert_eq!(dialog.fields().text("title"), Some("Unapplied title draft"));
            assert_eq!(reader.active_ids(), Some((index, id)));
            let after = reader.session.get(id).expect("same document");
            assert_eq!(after.bytes.as_slice(), original_bytes.as_slice());
            assert_eq!(after.edit_generation(), generation);
            assert_eq!(after.dirty, dirty);
            assert_eq!(
                (
                    reader.views[index].current(),
                    reader.views[index].zoom(),
                    reader.views[index].selected.items.clone(),
                    reader.views[index].organize
                ),
                view
            );
        }
    }

    #[test]
    fn inspection_routes_require_a_pdf_without_starting_file_intake() {
        use craft::ui::{dialog::dialog_id, patterns::form_dialogs::HostedParamDialog};
        let ctx = egui::Context::default();
        let mut reader = pdfcraft_ui_egui::PdfCraftApp::new_in_host(&ctx, None);
        for id in ["pdf-fonts", "pdf-version", "pdf-size-analyzer"] {
            let tool = catalogue::find(id).expect("inspection task");
            assert!(tool.disabled_reason(false).is_some());
            assert!(open_route(&mut reader, &ctx, tool.route).is_err());
            assert!(
                reader
                    .dialogs
                    .get_by_id::<HostedParamDialog>(dialog_id("file.properties"))
                    .is_none()
            );
            assert!(reader.active_ids().is_none());
            assert!(reader.views.is_empty());
        }
    }

    struct VisualFixture {
        dashboard: PdfToolsDashboard,
        dark: bool,
        narrow: bool,
        has_pdf: bool,
        reader_area: Option<egui::Rect>,
    }

    impl eframe::App for VisualFixture {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            ui.painter()
                .rect_filled(ui.max_rect(), 0.0, ui_kit::chrome(self.dark).canvas);
            ui.add(egui::Button::new("Hide task directory").min_size(Vec2::new(0.0, 34.0)))
                .on_hover_text("Synthetic layout fixture");
            if self.narrow {
                let height = narrow_directory_height(ui.available_height());
                self.dashboard
                    .directory(ui, self.has_pdf, self.dark, height);
                ui.separator();
            } else {
                egui::Panel::left("test-pdf-task-directory")
                    .exact_size(212.0)
                    .resizable(false)
                    .frame(
                        egui::Frame::NONE
                            .fill(ui_kit::chrome(self.dark).surface)
                            .inner_margin(10),
                    )
                    .show_inside(ui, |ui| {
                        self.dashboard
                            .directory(ui, self.has_pdf, self.dark, f32::INFINITY);
                    });
            }
            self.reader_area = Some(ui.available_rect_before_wrap());
            ui.painter().rect_filled(
                ui.available_rect_before_wrap(),
                0.0,
                ui_kit::chrome(self.dark).surface,
            );
            ui.label("Reader canvas — synthetic layout fixture");
        }
    }

    #[test]
    fn directory_search_and_category_have_accessible_names() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::Queryable;
        for narrow in [false, true] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(if narrow { 360.0 } else { 960.0 }, 640.0))
                .with_context_setup(crate::home_fonts::install)
                .build_eframe(move |_| VisualFixture {
                    dashboard: PdfToolsDashboard::default(),
                    dark: narrow,
                    narrow,
                    has_pdf: false,
                    reader_area: None,
                });
            harness.run_steps(3);
            harness.get_by_role_and_label(Role::TextInput, "Find a PDF tool");
            harness.get_by_role_and_label(Role::ComboBox, "Category");
        }
    }

    #[test]
    fn narrow_first_task_and_action_fit_while_reader_canvas_remains_visible() {
        for (group, has_pdf) in [(None, false), (Some(PdfToolGroup::Inspect), true)] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(360.0, 640.0))
                .with_context_setup(crate::home_fonts::install)
                .build_eframe(move |_| VisualFixture {
                    dashboard: PdfToolsDashboard {
                        group,
                        ..PdfToolsDashboard::default()
                    },
                    dark: true,
                    narrow: true,
                    has_pdf,
                    reader_area: None,
                });
            harness.ctx.set_zoom_factor(1.25);
            harness.run_steps(1);
            harness.set_size(egui::vec2(360.0, 640.0));
            harness.run_steps(4);
            let geometry = &harness.state().dashboard.geometry;
            let clip = geometry.clip.expect("actual scroll clip");
            let card = geometry.first_card.expect("first task card");
            let action = geometry
                .first_action
                .expect("first usable task or fallback");
            assert!(
                clip.expand(0.5).contains_rect(card),
                "first card {card:?} must fit actual directory clip {clip:?}"
            );
            assert!(
                clip.expand(0.5).contains_rect(action),
                "first action must be visible without scrolling"
            );
            let reader = harness.state().reader_area.expect("remaining canvas");
            assert!(
                reader.height() >= 160.0,
                "narrow directory must leave meaningful canvas height: {reader:?}"
            );
            assert!(
                reader.top() >= clip.bottom(),
                "directory must not overlap Reader canvas"
            );
        }
    }

    #[test]
    #[ignore = "Explicit bounded GPU capture; inspect PNGs before UI acceptance"]
    fn rendered_pdf_directory_desktop_light_and_narrow_dark() {
        use std::{
            path::{Path, PathBuf},
            time::{Duration, Instant},
        };
        fn hash(path: &Path) -> String {
            let output = std::process::Command::new("/usr/bin/shasum")
                .args(["-a", "256"])
                .arg(path)
                .output()
                .expect("local hash");
            assert!(output.status.success());
            let text = String::from_utf8(output.stdout).expect("hash text");
            let value = text.split_whitespace().next().expect("hash");
            assert_eq!(value.len(), 64);
            value.to_owned()
        }
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let out = std::env::var_os("POLYMATH_PDF_DASHBOARD_CAPTURE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("artifacts/pdf-tools-dashboard/gpu-review"));
        assert!(out.is_absolute(), "capture output must be absolute");
        std::fs::create_dir_all(out.parent().expect("parent")).expect("artifact parent");
        std::fs::create_dir(&out)
            .expect("new capture directory; do not overwrite earlier evidence");
        let started = Instant::now();
        let mut captures = Vec::new();
        let mut total_bytes = 0u64;
        for (profile, width, height, dark, narrow) in [
            ("desktop-light", 960.0, 760.0, false, false),
            ("narrow-dark", 360.0, 640.0, true, true),
        ] {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(width, height))
                .with_context_setup(|ctx| {
                    // The harness renders once inside build_eframe; install the
                    // app's licensed UI font before that initial layout.
                    crate::home_fonts::install(ctx);
                    egui_extras::install_image_loaders(ctx);
                })
                .build_eframe(move |_| VisualFixture {
                    dashboard: PdfToolsDashboard::default(),
                    dark,
                    narrow,
                    has_pdf: false,
                    reader_area: None,
                });
            egui_extras::install_image_loaders(&harness.ctx);
            crate::home_fonts::add_indic_system_fallbacks(&harness.ctx);
            harness.ctx.set_zoom_factor(1.25);
            harness.ctx.set_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            harness.run_steps(1);
            harness.set_size(egui::vec2(width, height));
            harness.set_render_cursor(false);
            for (view, group, has_pdf) in [
                ("no-document", None, false),
                ("inspect", Some(PdfToolGroup::Inspect), true),
            ] {
                assert!(started.elapsed() < Duration::from_secs(90));
                harness.state_mut().dashboard.group = group;
                harness.state_mut().has_pdf = has_pdf;
                harness.run_steps(4);
                let image = harness.render().expect("GPU capture");
                let path = out.join(format!("{profile}-{view}.png"));
                image.save(&path).expect("PNG");
                let bytes = std::fs::metadata(&path).expect("PNG metadata").len();
                total_bytes += bytes;
                assert!(
                    total_bytes <= 8 * 1024 * 1024,
                    "bounded four-capture budget"
                );
                let rect =
                    |rect: Option<egui::Rect>| rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]);
                let geometry = &harness.state().dashboard.geometry;
                captures.push(serde_json::json!({"profile":profile,"view":view,"path":path,"sha256":hash(&path),"bytes":bytes,"width":image.width(),"height":image.height(),"synthetic_has_pdf":has_pdf,
                    "directory_clip":rect(geometry.clip),"first_card":rect(geometry.first_card),"first_action":rect(geometry.first_action),"reader_placeholder":rect(harness.state().reader_area)}));
            }
        }
        let receipt = serde_json::json!({
            "scope":"Four GPU directory-only fixtures with themed canvas and synthetic document presence. Narrow sizing uses the production helper. The Reader area is a labeled placeholder; actual Reader rendering, dialogs, native interaction and exported files are not visually verified here.",
            "status":"rendered_pending_human_review","captures":captures,"total_png_bytes":total_bytes,
            "source_sha256":{"dashboard":hash(&root.join("src/pdf_tools_dashboard.rs")),"catalogue":hash(&root.join("src/pdf_tool_catalogue.rs"))}
        });
        std::fs::write(
            out.join("manifest.json"),
            serde_json::to_vec_pretty(&receipt).expect("receipt JSON"),
        )
        .expect("receipt");
    }
}
