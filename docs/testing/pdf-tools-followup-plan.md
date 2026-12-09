# Planned PDF Tools follow-up batch

**Status: planned — source review only, 10 December 2026.** This document proposes
three bounded integrations. It records no implementation, test pass, package or
platform acceptance. The three inventory IDs remain **existing capability /
unverified** in the [tracker](../TOOLS_PROGRESS.md); its counts are unchanged.

First complete the current four-tool batch's
[validation gate](pdf-tools-batch-validation.md) against its
[acceptance plan](next-pdf-tools-batch.md). Do not replace that work with these
follow-ups or count a source mapping as delivery.

## Shared implementation boundary

Keep these workflows in the existing Reader/PDF Tools session, with its
permissions, undo, jobs and host file services. Use the current working document
state and explicit new-file exports. Keep processing local; no additional
runtime, network service or intermediate raster files are proposed.

Each integration needs a discoverable command, bounded inputs/output, clear
failure and cancellation behavior, focused engine/UI tests, saved-output
reopening and narrow light/dark review. Android provider/device acceptance and
Windows acceptance remain separate from Mac validation. Reuse the single shared
Cargo cache, run one build at a time and retain only small synthetic fixtures
and necessary receipts. Do not produce installers for each tool.

## 1. Metadata-only removal — `pdf-remove-metadata`

**Reuse:** [Remove Hidden Information UI](../../../reader/crates/ui-egui/src/tools/redact_ui.rs),
[`Edit::RemoveHidden`](../../../reader/crates/engine/src/edit.rs),
[edit dispatch](../../../reader/crates/engine/src/edit/run.rs) and
[`Hidden::Metadata` removal](../../../reader/crates/redact/src/sanitize.rs).

Add a dedicated preset selecting only `Hidden::Metadata`. Describe the exact
scope: PDF Info entries and XMP metadata, rather than every possible identifying
string inside a document. Preserve attachments, bookmarks, annotations, form
values and page content. Reuse permission/signature handling and removal-aware
save/recovery behavior; do not use the broad Sanitize action. Preview the scope
before applying and retain undo/redo. Existing metadata-removal tests in
[redact tests](../../../reader/crates/redact/src/tests.rs) are reusable foundations,
not evidence that the proposed workflow works.

**Acceptance to add/run:** synthetic Info/custom/XMP markers disappear from the
saved and reopened PDF, including obsolete revision bytes. Rendering and page
text remain unchanged; attachment bytes, forms and annotations remain intact.
Check cancel, undo/redo, permissions, signed-document behavior, no-metadata input
and a failed save. Keep the original file intact.

### Metadata source findings and implementation gate

The following is **source review, not delivered behavior**. The smallest UI
integration can reuse `Edit::RemoveHidden { which: vec![Hidden::Metadata] }`, but
its current semantics need these explicit decisions before implementation:

- **Scope:** [sanitize.rs](../../../reader/crates/redact/src/sanitize.rs)
  removes the trailer Info dictionary and owned `/Metadata` entries throughout
  the reachable graph, including image/font/form metadata. It distinguishes
  ownership dictionaries from resource name maps. The reported count combines
  Info entries and metadata owners; it is not a count of every XMP property or
  identifying string. Embedded attachment contents, visible author text and
  other hidden-information categories are outside this preset.
- **Extra cleanup:** `remove_counted` also calls `unlink_undrawn` and
  `unshare_unmarked` for a metadata-only selection. It can remove unused image
  resources and rewrite shared JBIG2 data; unsupported/malformed content can
  therefore fail removal. With no metadata but an unused image, the engine can
  return success with an empty removal count. Do not claim that only metadata
  objects change. Decide whether to retain and explain this existing cleanup or
  isolate metadata removal with equivalent safe full-rewrite behavior.
- **Saved timestamp:** both save paths in
  [session/save.rs](../../../reader/crates/engine/src/session/save.rs) supply
  `SaveOptions.mod_date` when the clock is available.
  [`stamp_mod_date`](../../../framework/craft-libs/crates/pdf/src/cos/writer.rs)
  creates a new Info dictionary containing ModDate if removal deleted Info.
  The current engine removes original metadata, then records a new save time;
  it does **not** produce a metadata-free PDF. Either state this clearly in the
  preset or add a removal-specific save policy with undo/redo coverage. Do not
  disable timestamps globally. The normal UI save also runs document WillSave
  actions, so test that an action cannot silently restore the removed markers.
- **Revision and history behavior:** removal requests a full rewrite and new
  file identifier. The COS writer routes incremental save requests to full
  writing when that flag is set, eliminating obsolete revision bytes from the
  output. [Session editing](../../../reader/crates/engine/src/session/editing.rs)
  edits a cloned graph, commits only on success and retains undo/redo snapshots.
  It rejects a newly required rewrite of a digitally signed document.
  [Edit permission checks](../../../reader/crates/engine/src/edit/run.rs)
  require modification rights. This is not secure erasure of the original file,
  undo history or all recovery copies; the existing
  [recovery renewal](../../../reader/crates/ui-egui/src/persist/recovery.rs)
  replaces the current recovery snapshot after a successful removal.
- **Preset and save safety:**
  [`open_remove_hidden`](../../../reader/crates/ui-egui/src/tools/redact_ui.rs)
  preselects **every** category with findings. Merely redirecting a new command
  there would remove more than metadata. Use `hidden_info_of(&[Hidden::Metadata])`
  from [Document](../../../reader/crates/engine/src/document.rs), a metadata-only
  draft and dedicated title/scope text. The existing
  [dialog footer](../../../reader/crates/ui-egui/src/tools/redact_ui/dialogs.rs)
  says forms are flattened and must change for this preset. Bind confirmation
  to the originating document; test switching/closing a tab. The normal
  [save flow](../../../reader/crates/ui-egui/src/editing/save.rs) validates output
  before host writing and marks saved only afterward, but Save As can still
  select the source path. Enforce a distinct output for this planned workflow;
  picker cancellation or write failure must leave the source intact.

**Smallest proposed wiring:** add a dedicated modification-gated command such as
`protect.remove_metadata` in
[engine commands](../../../reader/crates/engine/src/commands.rs), dispatch it in
[UI commands](../../../reader/crates/ui-egui/src/commands.rs), and extend the
existing hidden draft/dialog files above with a metadata preset. Reuse session
permission, history and recovery handling. Changes to sanitization or save state
are conditional on the cleanup/timestamp contract chosen above; they are not
part of this source-only plan. Keep `pdf-remove-metadata` in the inventory and
make the new command discoverable in the existing PDF Tools workspace.

**Focused test preparation (not run):** existing foundation filters in package
`pdfcraft-redact` are `hidden_information_is_counted_and_removed`,
`metadata_of_an_image_is_removed`, `a_remove_hidden_copy_gets_a_new_identifier`
and `unlinking_alone_still_applies`. Run each with
`cargo test --offline -p pdfcraft-redact <filter>` in Reader, using the existing
shared target and one Cargo job. These low-level tests do not establish normal
session-save behavior. Add focused `pdfcraft-engine` tests for metadata-only
apply/undo/redo, normal save/reopen timestamp policy, original and obsolete
revision markers, signed/permission refusal, no-metadata behavior, and preserved
attachments/forms/annotations/rendered text. Add `pdfcraft-ui-egui` tests for
single-category defaults, correct scope text, cancel, stale-document rejection,
distinct-destination enforcement and failed-save recovery. Finally record one
bounded native 320×640 light/dark confirmation-and-export check with source and
output hashes. No installer or platform acceptance follows from these tests.

### Recommended implementation after review

Use a new snapshot export, not the generic hidden-information edit. Clone the
writable working COS graph after permission/signature checks. Factor the existing
owner-aware Info/XMP removal into a metadata-only helper that does not unlink
unused images or rewrite JBIG2 resources. Full-write that snapshot with
`SaveOptions.mod_date = None`, validate it, and atomically save to a distinct new
output. Do not execute WillSave actions, apply an edit, or mark the source saved;
its existing dirty state and undo/redo history remain unchanged.

Add explicit graph-step/depth limits and cooperative cancellation. Test a painted
image and an unused resource image, shared JBIG2 data, a resource name literally
called `Metadata`, attachments/forms/comments, obsolete revision markers, and a
WillSave action that would recreate an author field. Compare decoded pixels,
text and preserved stream payloads; verify no new Info/ModDate is generated.
Refused paths, cancellation and write failures must leave the original untouched.
Full rewriting may change object numbers and encoding. Encrypted documents may
retain their encryption identifier; this tool promises Info/XMP removal, not
removal of every identifier or metadata inside attachments. The writable snapshot
also follows the existing password-field save policy; document that exception.
This recommendation supersedes the generic-edit reuse proposal above and still
requires implementation and tests.

## 2. Front/back scan interleaving — `pdf-interleave`

**Reuse:** [`Session::combine_grouped_reporting`](../../../reader/crates/engine/src/session/files.rs),
[Combine session and ordered parts](../../../reader/crates/ui-egui/src/workflows/combine_ui/session.rs),
[Combine file model](../../../reader/crates/ui-egui/src/workflows/combine_ui/files.rs)
and [existing Combine tests](../../../reader/crates/ui-egui/src/workflows/combine_ui/tests.rs).

Add a two-source preset with front/back roles, optional reverse-back ordering and
a preview of the resulting physical page order. Default to rejecting unequal
counts; offer an explicit append-remainder option instead of silently omitting
pages. Use grouped references so alternating page runs reuse each parsed source.
Set and test finite source-byte and page-run limits before constructing the plan;
do not copy each whole PDF once per output page. Produce a new unsaved document
and save it through the existing creation workflow. Preserve both sources.

**Acceptance to add/run:** A/C/E plus B/D/F produces A–F; reversing F/D/B produces
the same result. Test one-page inputs, empty selections, unequal counts under
each policy, invalid ranges, encrypted inputs, field-name conflicts and source
switches. Reopen the saved output and verify order, count, retained content and
unchanged source hashes. Cancellation/failure must not claim a completed output.

## 3. Region snapshot completion — `pdf-screenshot`

**Source-audit correction:** the [earlier audit](existing-pdf-files-audit.md)
understates the existing Save path. PNG region saving already exists in
[`save_snapshot_image`](../../../reader/crates/ui-egui/src/canvas/zoom_snap.rs).
That source uses `craft::atomic::atomic_write`; its `render_area` reads `doc.bytes`
with a mostly default render configuration. The proposed work completes and
hardens this partial workflow, rather than introducing PNG saving from scratch.

Reuse [snapshot selection and tile rendering](../../../reader/crates/ui-egui/src/canvas/zoom_snap.rs),
[the page tool's region result](../../../reader/crates/ui-egui/src/canvas/page_tools.rs),
[`ExportSource` and export bounds](../../../reader/crates/engine/src/export.rs),
and [queued host-service export](../../../reader/crates/ui-egui/src/workflows/export_ui.rs).
Add explicit DPI and effective-resolution feedback, render from the working
state with its display settings, and save through the host/provider service.
Move expensive rendering/encoding into a cancellable job with checked region
coordinates and a small raster cap before allocation. Preserve the clipboard
action while making Save independently usable.

**Acceptance to add/run:** a known rectangle at 72/150/300 DPI has the expected
dimensions and decoded pixels. Cover rotated/cropped pages, unsaved edits and
layer visibility; verify source hashes and dirty state remain unchanged. Reject
invalid/out-of-bounds rectangles and excessive allocations. Test cancellation,
declined/failed provider saves, stale cached snapshots and switching tabs while
the save picker is open. Reopen the exported PNG.

## Deferred scope and evidence

A persistent compact page counter is useful adjacent UI work, but is not an
additional newly delivered tool. Defer richer object-tree/color-space inspection,
automatic whitespace crop and general HTML rendering until their contracts and
resource bounds are specified.

Promote each planned integration only after recording exact fixture/options,
test commands and results, binary identity, exported-output facts and platform
limitations. No tests or runtime checks were performed for this follow-up plan.
