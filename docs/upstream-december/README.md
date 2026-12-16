# December upstream integration

Started 16 December 2026. This is an incremental integration of the source fetched
on 14 December, including applicable UI changes. **The complete upgrade is not
finished.** Polymath 1.0.2/build82 is installed locally with the first 17 verified
feature groups. The [delivery receipt](../validation/macos-1.0.2.json) records
the app identity, normal launch, validation limits and unchanged platform packages.

**Current focused verification:** 17 integrated feature groups; 23 cases / 51
tests passed. The signed 1.0.2/build82 candidate builds successfully. See
[test results](test-results.json), [four native UI cases](native-results.json),
[audio/video playback](media-results.json), and [four Escape/End Show cases](slideshow-results.json).
Images light/dark captures are in [screenshots](screenshots/images.json).
UI evidence covers Slides Find and Sheets Page Setup at the normal 125% scale,
plus headless Images layering/divider checks. This is not exhaustive UI coverage.

## Scope and evidence

- [targets.json](targets.json) freezes the exact baseline and target revisions.
- [incoming.csv](incoming.csv) lists every incoming commit, including merges.
- [counts.json](counts.json) separates merge counts from other commits.
- [batches.json](batches.json) records reviewed changes and their validation.

The eight engine repositories contain 7,522 incoming commits, including 2,744
merges. Shared craft-libs, egui and language data have a separate dependency
backlog. A commit count is not a feature count. Anything without a completed
batch entry remains pending review/integration; generating this inventory does
not mean its contents have been implemented.

Reproduce the inventory without network access or checkout changes:

```sh
python3 packaging/inventory-upstream-incoming.py
```

## Integration order

1. Document correctness, data preservation and interaction regressions.
2. Menus, dialogs and visual feedback, adapted to Polymath's existing components.
3. Import/export, media, image and speech improvements with targeted fixtures.
4. Shared-framework API changes and their dependent editor changes, reconciled
   together before advancing source pins.
5. Combined native checks, signed candidate, installation and source publication.

Preserve local-only processing, opt-in authenticated control, existing branding,
the current tool selection, document undo, and the user's files. Upstream cloud,
promotional and standalone update flows require a documented scope decision;
they are not automatically restored as part of an engine upgrade. Motion stays
separate and has no incoming commits in this snapshot.

## Acceptance

Each batch must identify its upstream commits, any prerequisite/adaptation,
behavioral tests and UI evidence where applicable. Source ported, tests passed,
candidate built and installed are separate states. Keep one Cargo process at a
time and reuse the shared Reader target cache. Do not download speech models or
create another full cache just to validate a source change.

The older October upstream status and November migration notes describe earlier
work; they do not establish completion of this December backlog.

This batch also includes PDF text-clip stream isolation and Writer
clipboard-race handling, with their shared-framework prerequisites listed in
`batches.json`. Their runtime acceptance is tracked separately.

## Trying the visible changes

| Workspace | Check |
| --- | --- |
| Reader | Open Organize, rotate a page and switch documents; thumbnails should follow the current document. Close Keyboard Shortcuts without closing the file. |
| Writer | Paste text after using a clipboard manager; the pasted text should match the dispatched paste event. Deeply nested native documents should reopen. |
| Sheets | Right-click a row/column header for Paste Special. In Page Setup, change orientation, save as XLSX and reopen. Validation lists can reference a spill source such as `=F6#`. |
| Slides | Find text to see the current word highlighted; closing Find clears the highlight without editing text. Shift-drag selected pictures together. During a transition, Next finishes that transition first. |
| Images | Export and other dialogs remain above transient toast messages. The filmstrip divider follows the selected theme. |

The shared AAC and PDF changes improve decoding/rendering without adding controls.
The exact synthetic fixtures, commands and results are recorded in each batch.

The [scoped source security review](SECURITY_REVIEW.md) found no confirmed findings
in this batch. Its deferred areas, broader exclusions and runtime limits remain
explicit; this is not full-application security acceptance.

## Reviewed next batches

| Area | Source changes | Work still required |
| --- | --- | --- |
| Qwen clone correctness | Voicebox `194ffa2`, `f571d02` | Fail instead of silently substituting another voice; test failed-generator cleanup; rebuild the pinned lean runtime and verify offline profile compatibility. |
| Qwen memory errors | Voicebox `7484f3e`, `04bb14c` | Give engine-specific memory guidance through the host error UI; preserve error privacy. |
| Whisper memory failure | whisper.cpp `9f255e3` | Backport allocation-failure cleanup, exercise failure paths, rebuild the static CLI and transcribe with the existing model. |
| Shared docking/runtime | craft-libs / egui frozen targets | Reconcile revised split-size, revision and window APIs across editor embeddings, including existing Escape recovery and Android input. |
| Broader video decoding | craft-libs frozen target | Integrate decoder/conversion/track dependencies and subsequent fixes together; verify additional pixel formats before claiming support. |

These entries are reviewed but not implemented by the first batch. The Voicebox
source checkout is not the executable shipped in the app: packaging uses a frozen,
hash-verified lean runtime. Source edits alone cannot establish delivery. Fast
Raphael Pocket uses a separate pinned Rust runtime and retains its current voice
and pacing settings.

## Reproducing focused checks

Run `python3 tests/upstream_december_suite.py` from the active host checkout.
Pass one or more case IDs to resume selected checks. The runner uses one Cargo
process, offline resolution, the shared Reader cache, and an 8 GiB free-space
floor. Individual results and logs go under `artifacts/upstream-december-tests/`.
The helper creates disposable manifests and symlinks under `artifacts/`; it does
not rewrite sibling workspace manifests or their lockfiles.

For native checks, set `POLYMATH_QA_BINARY` to the reviewed candidate executable
and run `python3 tests/upstream_december_native.py`. It launches one owned
candidate with disposable state and authenticated loopback control. The tests
use app-injected clicks and renderer captures, not physical keyboard acceptance.
Captures include an accessibility-tree result or an explicit unsupported marker.

Optional Images captures: set `POLYMATH_UPSTREAM_SCREENSHOTS` to an absolute
artifact directory and run the `images-toast-layer` case. Both themes are checked.

The general `verify.sh quick` and `verify.sh release` gates currently stop on pre-existing formatting in
unchanged `framework/craft-libs-legacy/vendor/hayro-jbig2` sources. Host formatting
and changed-file formatting are checked separately; this does not count as a
passed complete release gate. No broad vendor reformat is included in this batch.
