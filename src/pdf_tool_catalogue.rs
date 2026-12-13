//! Task-oriented PDF dashboard metadata; source integration awaits runtime acceptance.
//!
//! A route opens existing Reader UI; it never applies an edit or writes a file.
//! Availability here means an entry point exists, not workflow/release acceptance.
//! The host must keep Reader's session/undo history, check its active document,
//! and leave permission checks and eventual edits/exports to Reader. Missing
//! routes cannot be converted into arbitrary command strings by a caller.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfToolGroup {
    Pages,
    Marks,
    Export,
    Inspect,
}

impl PdfToolGroup {
    pub const ALL: [Self; 4] = [Self::Pages, Self::Marks, Self::Export, Self::Inspect];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Pages => "Organize pages",
            Self::Marks => "Annotate & stamp",
            Self::Export => "Convert & export",
            Self::Inspect => "Inspect document",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentRequirement {
    /// Combine and create-images own their input pickers; do not replace an open PDF.
    None,
    ActivePdf,
}

/// Describes the eventual workflow, never an effect of selecting the dashboard row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfEffect {
    NewDocument,
    EditDocument,
    ExportFiles,
    /// Extraction can optionally remove pages; its source-edit option must remain explicit.
    ExportWithOptionalSourceEdit,
    Inspect,
    InspectWithEditableMetadata,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    /// Read-only report; no document-changing action is offered by this task.
    NotRequired,
    /// Reader's existing dialog/picker owns Apply, Save, Cancel and permission checks.
    ExistingDialog,
    /// Panel opens harmlessly; each edit/export is a separate deliberate interaction.
    ExplicitPanelAction,
    /// No safe task entry yet. Capture document ID/revision/scope before presenting Apply.
    MissingRevisionBoundDialog,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfDialog {
    Combine,
    Split,
    Extract,
    Rotate,
    PageNumbers,
    HeaderFooter,
    Bates,
    Watermark,
    CreateImages,
    ExportImages,
    ExportEmbeddedImages,
    ExportText,
    DocumentProperties,
}

impl PdfDialog {
    /// Exhaustive allowlist of UI-opening commands. Never add immediate edit commands here.
    pub const fn command(self) -> &'static str {
        match self {
            Self::Combine => "page.combine",
            Self::Split => "page.split",
            Self::Extract => "page.extract",
            Self::Rotate => "page.rotate_dialog",
            Self::PageNumbers => "edit.page_numbers",
            Self::HeaderFooter => "edit.header_footer",
            Self::Bates => "edit.bates",
            Self::Watermark => "edit.watermark",
            Self::CreateImages => "create.images",
            Self::ExportImages => "export.image",
            Self::ExportEmbeddedImages => "export.all_images",
            Self::ExportText => "export.text",
            Self::DocumentProperties => "file.properties",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfPanel {
    /// Use active DocView::open_organize(); page.organize toggles and may close it.
    Organize,
    /// Open Reader's commenting tool family, not comment.highlight (may act on selection).
    Annotate,
    /// side_panels::command(app, false, {"panel":"attachments","open":true}).
    Attachments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfGap {
    ConfirmDelete,
    ConfirmDuplicate,
    ConfirmReverse,
    ConfirmFlatten,
}

impl PdfGap {
    /// User-facing alternatives; implementation requirements remain in `reason`.
    pub const fn guidance(self) -> &'static str {
        match self {
            Self::ConfirmDelete => "Use All Reader tools → Organize pages to delete pages.",
            Self::ConfirmDuplicate => "Use All Reader tools → Organize pages to duplicate pages.",
            Self::ConfirmReverse => "Use All Reader tools → Organize pages to reverse pages.",
            Self::ConfirmFlatten => "Use All Reader tools → Prepare a form to flatten fields.",
        }
    }

    pub const fn reason(self) -> &'static str {
        match self {
            Self::ConfirmDelete => {
                "A page-range confirmation dialog is needed before deleting pages."
            }
            Self::ConfirmDuplicate => {
                "An insertion-position dialog is needed before duplicating pages."
            }
            Self::ConfirmReverse => "A scope confirmation dialog is needed before reversing pages.",
            Self::ConfirmFlatten => {
                "A confirmation dialog is needed before flattening interactive fields."
            }
        }
    }
}

/// Existing tabs, opened through Reader's normal Properties session first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfPropertiesTab {
    Fonts,
    Advanced,
    SpaceAudit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfToolRoute {
    Dialog(PdfDialog),
    Panel(PdfPanel),
    Properties(PdfPropertiesTab),
    NeedsImplementation(PdfGap),
}

#[derive(Clone, Copy, Debug)]
pub struct PdfTool {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub group: PdfToolGroup,
    pub route: PdfToolRoute,
    pub document: DocumentRequirement,
    pub effect: PdfEffect,
    pub confirmation: Confirmation,
    pub keywords: &'static str,
}

impl PdfTool {
    /// Informational gate only. Reader remains responsible for permission/read-only checks.
    pub fn disabled_reason(&self, has_active_pdf: bool) -> Option<&'static str> {
        if !polymath_local_tools::tool_scope::is_enabled(self.id) {
            return Some("This tool was removed by your tool selection.");
        }
        if let PdfToolRoute::NeedsImplementation(gap) = self.route {
            return Some(gap.guidance());
        }
        if self.document == DocumentRequirement::ActivePdf && !has_active_pdf {
            return Some("Open a PDF to use this tool.");
        }
        None
    }

    /// All whitespace-separated tokens must match; bound user input before allocating.
    pub fn matches(&self, query: &str) -> bool {
        if query.len() > 256 {
            return false;
        }
        let haystack = format!(
            "{} {} {} {} {}",
            self.id,
            self.label,
            self.description,
            self.group.label(),
            self.keywords
        )
        .to_lowercase();
        query
            .split_whitespace()
            .all(|token| haystack.contains(&token.to_lowercase()))
    }
}

pub fn enabled() -> impl Iterator<Item = &'static PdfTool> {
    PDF_TOOLS
        .iter()
        .filter(|tool| polymath_local_tools::tool_scope::is_enabled(tool.id))
}

pub fn find(id: &str) -> Option<&'static PdfTool> {
    PDF_TOOLS.iter().find(|tool| tool.id == id)
}

macro_rules! tool {
    ($id:literal, $label:literal, $desc:literal, $group:ident, $route:expr, $doc:ident, $effect:ident, $confirm:ident, $keywords:literal) => {
        PdfTool {
            id: $id,
            label: $label,
            description: $desc,
            group: PdfToolGroup::$group,
            route: $route,
            document: DocumentRequirement::$doc,
            effect: PdfEffect::$effect,
            confirmation: Confirmation::$confirm,
            keywords: $keywords,
        }
    };
}

use PdfToolRoute::{Dialog, NeedsImplementation, Panel, Properties};

pub static PDF_TOOLS: &[PdfTool] = &[
    tool!(
        "pdf-merge",
        "Merge PDFs",
        "Arrange input files and combine them into a new document.",
        Pages,
        Dialog(PdfDialog::Combine),
        None,
        NewDocument,
        ExistingDialog,
        "combine join files order"
    ),
    tool!(
        "pdf-split",
        "Split PDF",
        "Choose split rules and export the resulting documents.",
        Pages,
        Dialog(PdfDialog::Split),
        ActivePdf,
        ExportFiles,
        ExistingDialog,
        "separate ranges parts"
    ),
    tool!(
        "pdf-extract",
        "Extract pages",
        "Export a page subset; removing source pages is optional.",
        Pages,
        Dialog(PdfDialog::Extract),
        ActivePdf,
        ExportWithOptionalSourceEdit,
        ExistingDialog,
        "selection range subset copy"
    ),
    tool!(
        "pdf-delete-pages",
        "Delete pages",
        "Review the target pages before removing them.",
        Pages,
        NeedsImplementation(PdfGap::ConfirmDelete),
        ActivePdf,
        EditDocument,
        MissingRevisionBoundDialog,
        "remove range"
    ),
    tool!(
        "pdf-duplicate",
        "Duplicate pages",
        "Choose pages and the insertion position for their copies.",
        Pages,
        NeedsImplementation(PdfGap::ConfirmDuplicate),
        ActivePdf,
        EditDocument,
        MissingRevisionBoundDialog,
        "copy insert"
    ),
    tool!(
        "pdf-reorder",
        "Reorder pages",
        "Open the page grid to arrange pages.",
        Pages,
        Panel(PdfPanel::Organize),
        ActivePdf,
        EditDocument,
        ExplicitPanelAction,
        "organize sort move thumbnails"
    ),
    tool!(
        "pdf-reverse",
        "Reverse pages",
        "Confirm whether to reverse selected pages or the whole PDF.",
        Pages,
        NeedsImplementation(PdfGap::ConfirmReverse),
        ActivePdf,
        EditDocument,
        MissingRevisionBoundDialog,
        "order backwards selection"
    ),
    tool!(
        "pdf-rotate",
        "Rotate pages",
        "Choose range, direction and orientation filters.",
        Pages,
        Dialog(PdfDialog::Rotate),
        ActivePdf,
        EditDocument,
        ExistingDialog,
        "turn portrait landscape degrees"
    ),
    tool!(
        "pdf-page-numbers",
        "Page numbers",
        "Add visible page numbers with a starting value and position.",
        Marks,
        Dialog(PdfDialog::PageNumbers),
        ActivePdf,
        EditDocument,
        ExistingDialog,
        "pagination printed footer numbering"
    ),
    tool!(
        "pdf-header-footer",
        "Header and footer",
        "Add, update or remove text at page edges.",
        Marks,
        Dialog(PdfDialog::HeaderFooter),
        ActivePdf,
        EditDocument,
        ExistingDialog,
        "top bottom margins"
    ),
    tool!(
        "pdf-bates",
        "Bates numbering",
        "Configure sequential identifiers, prefix and digit width.",
        Marks,
        Dialog(PdfDialog::Bates),
        ActivePdf,
        EditDocument,
        ExistingDialog,
        "sequence stamp identifier"
    ),
    tool!(
        "pdf-watermark",
        "Watermark",
        "Configure a text or image mark and its appearance.",
        Marks,
        Dialog(PdfDialog::Watermark),
        ActivePdf,
        EditDocument,
        ExistingDialog,
        "overlay opacity rotation"
    ),
    tool!(
        "pdf-annotate",
        "Annotate PDF",
        "Open commenting tools to add notes and text highlights.",
        Marks,
        Panel(PdfPanel::Annotate),
        ActivePdf,
        EditDocument,
        ExplicitPanelAction,
        "comments sticky note highlight"
    ),
    tool!(
        "images-to-pdf",
        "Images to PDF",
        "Choose images and create a new PDF.",
        Export,
        Dialog(PdfDialog::CreateImages),
        None,
        NewDocument,
        ExistingDialog,
        "pictures photos convert create"
    ),
    tool!(
        "pdf-to-images",
        "PDF to images",
        "Render pages to PNG, JPEG, TIFF or WebP.",
        Export,
        Dialog(PdfDialog::ExportImages),
        ActivePdf,
        ExportFiles,
        ExistingDialog,
        "raster dpi resolution quality"
    ),
    tool!(
        "pdf-images",
        "Extract embedded images",
        "Save images contained in the PDF, rather than page screenshots.",
        Export,
        Dialog(PdfDialog::ExportEmbeddedImages),
        ActivePdf,
        ExportFiles,
        ExistingDialog,
        "original pictures assets"
    ),
    tool!(
        "pdf-to-text",
        "PDF to text",
        "Export existing text; scanned pages need OCR first.",
        Export,
        Dialog(PdfDialog::ExportText),
        ActivePdf,
        ExportFiles,
        ExistingDialog,
        "utf8 plain unicode extract"
    ),
    tool!(
        "pdf-attachments",
        "Attachments",
        "List embedded files and choose which ones to save.",
        Export,
        Panel(PdfPanel::Attachments),
        ActivePdf,
        ExportFiles,
        ExplicitPanelAction,
        "embedded files download extract"
    ),
    tool!(
        "pdf-flatten",
        "Flatten form fields",
        "Keep field appearances while removing interactive fields.",
        Export,
        NeedsImplementation(PdfGap::ConfirmFlatten),
        ActivePdf,
        EditDocument,
        MissingRevisionBoundDialog,
        "acroform forms static"
    ),
    tool!(
        "pdf-fonts",
        "Document fonts",
        "Inspect fonts, subsets and embedding information.",
        Inspect,
        Properties(PdfPropertiesTab::Fonts),
        ActivePdf,
        Inspect,
        NotRequired,
        "typefaces embedded properties"
    ),
    tool!(
        "pdf-inspector",
        "Document properties",
        "Inspect description and custom metadata; apply changes explicitly.",
        Inspect,
        Dialog(PdfDialog::DocumentProperties),
        ActivePdf,
        InspectWithEditableMetadata,
        ExistingDialog,
        "author title subject keywords metadata"
    ),
    tool!(
        "pdf-version",
        "PDF version",
        "Inspect document version information in Advanced properties.",
        Inspect,
        Properties(PdfPropertiesTab::Advanced),
        ActivePdf,
        InspectWithEditableMetadata,
        ExistingDialog,
        "header catalog advanced compatibility"
    ),
    tool!(
        "pdf-size-analyzer",
        "Space audit",
        "Inspect how document components contribute to PDF size.",
        Inspect,
        Properties(PdfPropertiesTab::SpaceAudit),
        ActivePdf,
        Inspect,
        NotRequired,
        "bytes percent storage compression size analyzer"
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn exactly_matches_the_reviewed_23_inventory_ids() {
        let plan = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/docs/testing/next-workspace-tools-plan.md"
        ))
        .expect("reviewed plan");
        let expected: BTreeSet<_> = plan
            .lines()
            .filter_map(|line| {
                line.strip_prefix("| `")
                    .and_then(|s| s.split_once('`'))
                    .map(|(id, _)| id)
            })
            .collect();
        let actual: BTreeSet<_> = PDF_TOOLS.iter().map(|tool| tool.id).collect();
        assert_eq!(actual.len(), PDF_TOOLS.len(), "duplicate task ID");
        assert_eq!(actual.len(), 23);
        assert_eq!(
            actual, expected,
            "do not add shortcut aliases or omit planned tasks"
        );
        let inventory: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/docs/research/jellykit/catalogue.json"
            ))
            .expect("inventory"),
        )
        .expect("inventory JSON");
        let ids: BTreeSet<_> = inventory["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .filter_map(|tool| tool["id"].as_str())
            .collect();
        assert!(actual.is_subset(&ids));
    }

    #[test]
    fn immediate_mutations_never_become_navigation_commands() {
        for id in [
            "pdf-delete-pages",
            "pdf-duplicate",
            "pdf-reverse",
            "pdf-flatten",
        ] {
            let tool = find(id).expect("task");
            assert!(matches!(tool.route, NeedsImplementation(_)));
            assert_eq!(tool.effect, PdfEffect::EditDocument);
            assert_eq!(tool.confirmation, Confirmation::MissingRevisionBoundDialog);
            assert!(tool.disabled_reason(true).is_some());
        }
        for tool in PDF_TOOLS {
            if let Dialog(dialog) = tool.route {
                assert!(
                    ![
                        "page.delete",
                        "page.duplicate",
                        "page.reverse",
                        "form.flatten",
                        "page.rotate",
                        "comment.highlight"
                    ]
                    .contains(&dialog.command())
                );
                assert_eq!(tool.confirmation, Confirmation::ExistingDialog);
            }
            if tool.effect == PdfEffect::EditDocument {
                assert_ne!(tool.confirmation, Confirmation::NotRequired);
                assert_eq!(tool.document, DocumentRequirement::ActivePdf);
            }
        }
    }

    #[test]
    fn precise_destinations_and_source_edit_disclosures_are_preserved() {
        assert_eq!(
            find("pdf-reorder").expect("reorder").route,
            Panel(PdfPanel::Organize)
        );
        assert_eq!(
            find("pdf-page-numbers").expect("numbers").route,
            Dialog(PdfDialog::PageNumbers)
        );
        assert_eq!(
            find("pdf-extract").expect("extract").effect,
            PdfEffect::ExportWithOptionalSourceEdit
        );
        assert_eq!(
            find("pdf-inspector").expect("properties").effect,
            PdfEffect::InspectWithEditableMetadata
        );
        for (id, tab) in [
            ("pdf-fonts", PdfPropertiesTab::Fonts),
            ("pdf-version", PdfPropertiesTab::Advanced),
            ("pdf-size-analyzer", PdfPropertiesTab::SpaceAudit),
        ] {
            let tool = find(id).expect("inspection");
            assert_eq!(
                tool.route,
                Properties(tab),
                "inspection task must name its exact tab"
            );
            assert!(tool.disabled_reason(false).is_some());
            assert_eq!(
                tool.disabled_reason(true).is_none(),
                polymath_local_tools::tool_scope::is_enabled(tool.id)
            );
        }
        assert_eq!(
            PDF_TOOLS
                .iter()
                .filter(|tool| tool.disabled_reason(true).is_none())
                .count(),
            13
        );
        assert_eq!(
            PDF_TOOLS
                .iter()
                .filter(|tool| matches!(tool.route, NeedsImplementation(_)))
                .count(),
            4
        );
        assert_ne!(
            find("pdf-to-images").expect("raster").route,
            find("pdf-images").expect("embedded").route
        );
    }

    #[test]
    fn empty_workspace_gates_documents_but_keeps_file_intake_available() {
        let available: BTreeSet<_> = PDF_TOOLS
            .iter()
            .filter(|tool| tool.disabled_reason(false).is_none())
            .map(|tool| tool.id)
            .collect();
        assert_eq!(available, BTreeSet::from(["pdf-merge", "images-to-pdf"]));
        assert!(
            find("pdf-rotate")
                .expect("rotate")
                .disabled_reason(true)
                .is_none()
        );
        assert!(find("page.delete").is_none());
    }

    #[test]
    fn rejected_pdf_tasks_are_hidden_and_direct_selection_is_disabled() {
        for id in [
            "pdf-split",
            "pdf-header-footer",
            "pdf-fonts",
            "pdf-inspector",
            "pdf-version",
            "pdf-size-analyzer",
            "pdf-reverse",
            "pdf-flatten",
        ] {
            assert!(!enabled().any(|tool| tool.id == id));
            assert_eq!(
                find(id).expect("mapped task").disabled_reason(true),
                Some("This tool was removed by your tool selection.")
            );
        }
        assert_eq!(enabled().count(), 15);
        assert!(enabled().any(|tool| tool.id == "pdf-merge"));
    }

    #[test]
    fn search_uses_all_tokens_and_has_a_fixed_input_bound() {
        assert!(
            find("pdf-to-images")
                .expect("images")
                .matches("EXPORT jpeg")
        );
        assert!(find("pdf-to-text").expect("text").matches("scanned OCR"));
        assert!(!find("pdf-to-text").expect("text").matches("text watermark"));
        assert!(PDF_TOOLS.iter().all(|tool| tool.matches(" \t")));
        assert!(!PDF_TOOLS[0].matches(&"x".repeat(257)));
        for group in PdfToolGroup::ALL {
            assert!(PDF_TOOLS.iter().any(|tool| tool.group == group));
        }
    }
}
