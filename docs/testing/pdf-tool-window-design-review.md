# PDF Tool Window Design Review

Source audit: 11 December 2026. Scope: the **19 direct entries** in the [23-task catalogue](../../src/pdf_tool_catalogue.rs), their existing Reader windows, and the shared form framework. Four destructive-operation shortcuts remain guarded; they are not counted as direct entries or newly completed tools. The accepted **202/548** baseline is unchanged.

## Design guidance applied

The six-skill review follows [DESIGN.md](../../DESIGN.md), retaining native egui components, restrained light/dark themes, 125% desktop scale and the 212-point directory rail:

- **frontend-design:** clear task hierarchy, purposeful grouping and legible labels.
- **ui-ux-pro-max:** named controls, keyboard access, visible focus and reachable scrolling content.
- **taste-design:** compact spacing and consistent action hierarchy without decorative clutter.
- **design-taste-frontend:** responsive composition, usable narrow layouts and explicit state feedback.
- **impeccable:** preserve the document workflow; distinguish navigation, editing and export actions.
- **shadcn:** reuse consistent native input/button/tab patterns; do not introduce a web framework.

These principles guide source inspection. They do not substitute for rendered or native-input verification.

## Direct-entry checklist

“No additional defect” means none established by this source audit, not complete visual acceptance.

| Entry | Source and layout mechanism | Source finding |
|---|---|---|
| Merge PDFs | [Combine workspace](../../../reader/crates/ui-egui/src/workflows/combine_ui/view.rs): scrolling toolbar and keyboard-enabled file table | No additional defect |
| Split PDF | [Page dialogs](../../../reader/crates/ui-egui/src/dialogs/page_dialogs.rs): shared form, stacked split options | No additional defect |
| Extract pages | Page dialogs: labelled fields, explicit optional source deletion | No additional defect |
| Reorder pages | [Organize panel](../../../reader/crates/ui-egui/src/panels/organize_panel.rs) and [grid](../../../reader/crates/ui-egui/src/canvas/organize.rs): labelled move actions | No additional defect |
| Rotate pages | Page dialogs: wrapping range controls and orientation filters | No additional defect |
| Page numbers | [Marks forms](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs): stacked position, format and start fields; shared preview/footer | No additional defect |
| Header and footer | Marks forms: six labelled boxes, one column below 500 points, wrapped insertion actions | Responsive fix has scoped rendered evidence below |
| Bates numbering | Marks forms via [command preset](../../../reader/crates/ui-egui/src/commands.rs): editable Bates token in Header/Footer | Shares repaired form; not separately visually accepted |
| Watermark | Marks forms: labelled text/file controls and shared preview | Acrobat-style wrapping verified by scoped behavioral tests and GPU review |
| Annotate PDF | [Tool panel](../../../reader/crates/ui-egui/src/panels/tools.rs): named sections and command rows | No additional defect |
| Images to PDF | [Create workflow](../../../reader/crates/ui-egui/src/workflows/create_ui.rs): shared dialog, conditional resolution controls | No additional defect |
| PDF to images | [Export workflow](../../../reader/crates/ui-egui/src/workflows/export_ui.rs): conditional format/quality controls | No additional defect |
| Extract embedded images | Export workflow: labelled filtering fields | No additional defect |
| PDF to text | Export workflow: shared range controls and export footer | No additional defect |
| Attachments | [Attachment panel](../../../reader/crates/ui-egui/src/panels/attachments.rs): named list actions and description dialog | No additional defect |
| Document fonts | [Properties](../../../reader/crates/ui-egui/src/dialogs/properties.rs): Fonts tab, labelled read-only rows | Scoped Properties/direct-tab checks passed; see evidence below |
| Document properties | Properties: Description tab and editable metadata draft | Scoped Properties/direct-tab checks passed; see evidence below |
| PDF version | Properties: Advanced tab, separate revision rows and wrapping actions | Scoped Properties/direct-tab checks passed; see evidence below |
| Space audit | Properties and [audit table](../../../reader/crates/ui-egui/src/workflows/optimize_ui.rs): labelled columns | Scoped Properties/direct-tab checks passed; see evidence below |

## Shared framework and remaining correction

Reader converts Properties through [PropertiesDialog::into_param_dialog](../../../framework/craft-libs/crates/ui-patterns/src/patterns/form_dialogs/properties.rs). The [shared parameter dialog](../../../framework/craft-libs/crates/ui-patterns/src/patterns/form_dialogs/dialog.rs) retains body scrolling when tabs are present; its footer remains separate. Direct Fonts, Advanced and Space Audit routes preserve the existing Properties draft. Properties row/revision handling and Security control wrapping passed the focused headless checks and scoped GPU review described below. Native OS-input and package acceptance remain pending.

The audit found Watermark and Background requesting `PageRangeChoices::Line`, which disabled inner wrapping and put the complete range controls in an unwrapped outer row in the [range component](../../../framework/craft-libs/crates/pages/src/ui/range.rs). Both forms now select responsive Acrobat-style controls in production source. The separate [Watermark/Background receipt](pdf-watermark-layout-receipt.json) records two passing behavioral tests, quick verification and four reviewed GPU images of the actual Reader dialogs in desktop light and narrow dark. These two checks follow the earlier 32-test PDF suite in a separate focused run; there was no single 34-test run. The images show the range controls and Subset fitting with the fixed confirmation footer. No executed pre-fix failure or rendered before/after comparison is claimed. Background is a shared-form follow-up outside the 19 direct entries.

## Evidence and limits

The [refinement receipt](tool-window-refinement-receipt.json) records **26 passing focused tests, two ignored GPU tests executed separately**, four reviewed directory captures, and eight Header/Footer capture anchors represented by four unique images. Directory captures use a labelled Reader placeholder, not a complete rendered document workspace. These earlier results cover their recorded source snapshot, not all 19 windows.

The subsequent [Properties/directory receipt](pdf-properties-directory-refinement-receipt.json) records **32 passing PDF tests, three capture tests ignored in the ordinary run, and quick verification passed**. Separate review inspected all four GPU07 directory images and four GPU03 Properties images. Strict accessibility-tree checks reach every one of 12 revision actions; actual headless wheel events and keyboard focus reveal the final action. Opening an older revision leaves the source bytes, title and clean state unchanged. Direct-tab tests retain the unapplied Properties draft and document/view state. The Properties captures cover revision and Security actions in desktop light and narrow dark, not every tab and option.

This audit performed no build, native input, or new screenshot capture. OS file pickers, long localized labels, every nested annotation option, native keyboard/mouse interaction, and packaged DMG behavior remain outside its evidence. No new release or acceptance-count promotion is claimed.
