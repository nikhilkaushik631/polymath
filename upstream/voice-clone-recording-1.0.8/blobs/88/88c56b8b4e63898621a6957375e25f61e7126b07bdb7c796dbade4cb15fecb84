# Full frozen-target migration assessment — 16 December 2026

Read-only source assessment. No builds, dependency downloads, checkout changes, or implementation were performed. This report is the sole written artifact. It is a concrete migration map, not a claim of compile compatibility or delivery.

## Recommended route

Advance complete engine/framework target trees in a source-only staging tree, then reapply the host integration as reviewed, narrowly scoped overlays. Do not manually cherry-pick thousands of historical commits. A complete target tree includes the final effects of fixes, reversions and merges; a separate applicability ledger should explain exclusions (standalone launch/install/update, cloud agents, other products), not call these commits missing implementations. Existing 17 backports are retained where their behavior is still present in final upstream source; redundant patch hunks should not be reapplied.

Blindly applying the present local diff is unsafe. All five engine HEADs are the inventory baselines; adaptations are uncommitted. Tracked local files also modified upstream: Reader 79/134, Writer 45/82, Sheets 43/85, Slides 59/99, Images 36/38. These counts exclude untracked files (which include integration modules and tests). Capture tracked binary patches AND untracked file content before any mutation. Do not reset these repositories.

Source advancement is the efficient route, but its reliability comes from three-way reconciliation plus tests, not from a clean patch application. Frozen targets are not a mutually tested dependency set.

## Source-only disk and layout

Exact `git ls-tree -rl TARGET` blob-byte totals rounded to MiB:

| Tree | MiB | Files |
| --- | ---: | ---: |
| Reader | 49.8 | 2059 |
| Writer | 40.0 | 1508 |
| Sheets | 20.5 | measured from tree |
| Slides | 11.0 | measured from tree |
| Images | 50.2 | 1708 |
| craft-libs | 137.2 | 10665 |
| egui | 11.6 | 954 |
| craft-i18n catalogs | 50.4 | 566 |

Total approximately 371 MiB, excluding filesystem allocation, host source, untracked overlays, winit and build outputs. Existing winit source is 4.0 MiB. Provision under 1 GiB for these source trees and modest overlays; this estimate does not cover compiler products. With 23 GiB free the source itself is not the blocker. A full rebuild's disk requirement is not established by this assessment.

Use `polymath/artifacts/full-upstream/{polymath,reader,writer,sheets,slides,lightcraft,framework/{craft-libs,egui,craft-i18n,winit}}`. Export tracked targets with `git archive` (no extra .git or target cache); record exported target hashes in a manifest. Copy the host's actual source overlay into staged polymath, preserving its Cargo.lock as a starting point. Do not symlink files that will be edited back into live repositories. Keep licenses/assets, not just Rust source. Add small overlay patches and file hashes to a review directory.

The staged host's `.cargo/config.toml` must set the existing cache by absolute path `/Users/nikhilkaushik/Projects/polymath/reader/target`; the existing relative `../../reader/target` would point at the wrong place after staging. Set CRAFT_I18N_DIR to the staged catalog tree. One Cargo process, CARGO_BUILD_JOBS=1, no second cache. Keep installed 1.0.2 intact until the candidate is validated.

## Dependency strata

* Host plus Reader/Writer/Sheets/Slides currently use craft-libs 0b8bbaf plus local adapters; Images uses `craft-libs-legacy` b2d2a1e with altered package versions. A full Images target port should remove that compatibility island only after adapting its new UI.
* Frozen craft-libs target 8bbef65 requires egui target 2bb73d8 and winit 60d49bec. These must be advanced as one foundation. `framework/winit` is source-only, not a Git repository; manifest currently records a517b38 plus Android IME adaptations. Locate the required target in the existing Cargo cache or retrieve its exact source in a subsequent authorized implementation step; this assessment did not fetch it.
* Engine framework pins differ: Reader 9888a58 (nightly 8945bdb); Writer 823197f; Sheets 842aedc/1f6c3a2; Slides c7f3ca3; Images b2d2a1e plus cbb530c and naming 5f82a81. Engine egui pins vary from baseline b977090 to f502528, dab3e05 and 07c2053. Normalize all required craft packages onto the one staged frozen craft-libs tree, and all egui crates through the host patch table. Cargo patch tables in dependency workspaces do not control the final host graph.
* Use package manifests, not assumptions that every crate is named for its directory, when producing local path substitutions. Preserve package aliases and features. Preserve root patches for rfd, arboard, bounded zip/requests where applicable, egui_dock, lopdf and vendored render crates.
* Catalog target 77115ea must be used with the framework and engine build scripts; Reader/Writer use CRAFT_I18N_DIR and CRAFT_I18N_REQUIRED. Test embedded catalogs rather than silently accepting English-only builds.
* Target craft-libs still mentions external acadrust, harfbuzz, vectorcraft and indd repositories. These are dependencies, not permission to implement their independent applications. Resolve only the host's selected dependency graph. Native Images now unconditionally requests `craft/automation-agents` in its ui-egui manifest; policy-gate/remove that feature and its associated UI, rather than allowing this to pull AI-agent behavior into normal launches.

## First concrete framework API migration batch

Advance the complete egui + craft-libs source pair in staging; port the small existing framework overlays there; adapt callers below before a focused host compile.

1. `craft-libs/crates/ui-shell/src/shell/app_shell.rs` now requires a `Fn(&S) -> Option<u64>` revision closure in `title_bar`, `title_bar_if`, `title`, `top`, `bottom`, `start`, `end`, `status`, `options_bar`, and `page`. Reader target `crates/ui-egui/src/chrome.rs` STILL uses the old signatures. Add `|_| None` for always-live slots initially, between the existing visibility/Slot argument and paint closure. Preserve host title suppression, mobile embedded shell, Reader bottom navigation and host tool-workspace conditions. Never use a constant Some revision for dynamic content: that can replay stale UI.
2. Writer target `crates/ui-egui/src/app/frame.rs` already provides `title_bar_slot_version`, `screen_bar_slot_version`, `ribbon_slot_version` and `status_bar_slot_version`; keep these. Reconcile local `.title_bar_if(!host_file_tabs && !mobile, ...)` by adding the corresponding version function. Preserve focus/accessibility live updates and skip side effects in sizing passes. Its target `.page(..., |_| None, ...)` is already adapted.
3. Docking `crates/ui-panels/src/docking/mod.rs`: `SplitArea::new(label, layout, rules)` becomes `new(label, layout, rules, revision: u128)`; `pair(..., share:f32, rules)` becomes `pair(..., size:SplitSize, rules, revision:u128)`; `SplitAreaOutput::share()` becomes `pair_size() -> EditEvents<SplitSize>`. Wrap former fractions with `SplitSize::Ratio`; revision must cover every value read by FrameRules. Main present users are framework `ui-patterns/src/patterns/dock/area.rs` and `timeline/src/ui/panel.rs`, so advancing the complete framework includes their matching changes. Do not invent an engine SplitSize enum migration: the enum itself is unchanged.
4. Unsaved dialog is a real host-facing break. `UnsavedChangesDialog<'a>` is now the immediate widget; only `HostedUnsavedChangesDialog` implements StackDialog. Wrap construction with `HostedUnsavedChangesDialog::new(UnsavedChangesDialog::new(...).remaining(...))`, and change typed host `take`, `take_by_id`, `get_by_id`, `is_open` calls. Reader `editing/close.rs`, `frame_guard.rs`; Writer `app/files.rs`, `tests.rs`. Preserve existing CloseGuard state and document ids across asynchronous closes. Validate current and parked dirty documents plus cancel/discard/save failures.
5. New framework runtime uses egui `Context::set_pointer_move_gate`; AppSpec windowless path uses `eframe::NativeOptions::root_viewport_mode` and `RootViewportMode`. These do not exist in current baseline egui. Advancing craft-libs alone cannot compile. Preserve ordinary windowed Polymath root; windowless root is opt-in and not required merely because upstream has it.
6. Reconcile local egui-winit changes in `held_keys.rs`, `lib.rs`, `safe_area.rs`: macOS Escape/focus recovery, bounded optional tracing and Android safe area handling. Preserve source-only winit Android GameActivity IME hooks. Target additions such as viewport failure reporting and native tool windows need platform checks, particularly Slides presentation exits.
7. Reconcile local framework changes to pages view, paragraph-dialog bounds, Android platform appearance/clipboard/screen, shortcut input routing, thin scrollbars, footer layout and form dialogs. AAC/PDF backports already represented in target must be checked for equivalent final behavior instead of force-applied.

This is the first batch, not an exhaustive list of compile errors. Internal component/container memoization underwent a substantial refactor; retaining whole target crates avoids mixing their private contracts.

## Host integration anchors to port with each engine

Reader: `PdfCraftApp::new_in_host`, `activate_in_host`, `open_pending`, `poll_open_in_host`, `persist`, `restore`; host_tabs, host_read_only, host_tools_workspace, host_frame_input, host_external_links; full-screen observation/recovery; read-only Slides preview and selected-folder behavior. Current adaptation spans app, chrome, canvas, side panels, control and files, so do not retain the old full chrome file over new upstream UI.

Writer: `use_host_file_tabs`, `document_unsaved_in_host`, `has_unsaved_documents_in_host`, `close_document_in_host`, `activate_in_host`; host_file_tabs and host_external_links; 125% scale and current/parked document drafts. Preserve target slot memoization and new dialog-host lifetime semantics.

Sheets/Slides: `activate_in_host`, public `frame_input`, embedded_host and host_external_links. Slides additionally has `notes_visible`/`set_notes_visible` and host presentation control. Retain the previous Escape/End Show tests while integrating target canvas and presentation behavior.

Images: largest relative merge risk (36 of 38 tracked local modifications overlap upstream). Target UI switches from legacy craft-ui to craft facade and introduces agents, startup tour/version dialogs, GPU warm-up and more background work. Port embedded_host activation, theme/scale, host dialog ownership and `forward_host_escape`; gate `updates_ui::tick` in `app/frame.rs`, startup promotions/tours and agent settings/links for embedded operation. Folder watchers must remain restricted to explicitly chosen folders; new device/background scanning requires policy review. Keep actual image editing, codecs, catalog and native UI improvements rather than excluding the entire UI because standalone chrome changed.

## Verification and honest scope

After source and dependency reconciliation: one offline host check first (new dependency misses recorded explicitly), then targeted save/undo/close, engine import/export fixtures, existing 17-feature tests, playback and presentation regressions. Re-run the four native cases plus workspace switching and light/dark captures at 125%, narrow sidebars, mobile IME where applicable. Do not let whole upstream workspace defaults trigger model downloads, agent installs, network lookup or unrelated product builds.

A source-only staged candidate is not an installed upgrade. Full acceptance also requires new UI inventory, opt-in bridge/no-server normal-launch checks, signed candidate and release gates. Existing known vendor formatting failures remain distinct from successful focused checks. Source tree totals and signatures above are directly inspected; untested cross-crate behavioral compatibility and build space remain open.

## Cache result and exact materialization safeguards

Winit prerequisite was checked without fetching: `/Users/nikhilkaushik/.cargo/git/db/winit-0b02aa607dc0343f` does NOT contain object `60d49bec0ab21a0f085dd0f89587771d42fdeda4`. Its only observed checkout is `.../checkouts/winit-0b02aa607dc0343f/a517b38` at a517b3846ee8457d84ee4975110bfda6797c44dc. Therefore a wholly offline full framework transition is presently blocked on obtaining this exact upstream prerequisite (or deliberately implementing equivalent winit APIs, which is less efficient and needs independent validation). Do not silently keep a517b38 and claim target runtime integration.

Before materialization, enumerate each repository with `git status --porcelain=v1 -z`, `git diff --binary HEAD`, `git diff --cached --binary`, and `git ls-files --others --exclude-standard -z`. Save original file content and symlink targets for every tracked modification/deletion and every untracked source file to a dedicated preservation directory; record SHA-256 hashes and file modes. Preserve untracked large artifacts in place rather than copying caches/models; record their paths and do not delete or alter them. Include ignored source overlays when referenced by a manifest. The live repositories are left untouched throughout.

Materialize each frozen target with `git -C LIVE archive --format=tar TARGET` extracted into a NEW empty staged destination (one operation at a time). No checkout/reset, no fresh Git clone, no hardlinks to mutable original files. A dry-run three-way merge uses BASE=the frozen baseline blob, OURS=the current local file, THEIRS=target blob; binary conflicts and upstream-deleted paths are explicit decisions. For files changing host embedding, review and port hunks semantically instead of accepting a text merge as evidence. Keep target-side engine behavior and port only required host adapters, platform fixes, privacy restrictions and existing supported additions. Untracked local integration modules are copied only after their dependency links are reconciled.

The first COMPLETE implementation unit is framework egui2bb73d8 + craft-libs8bbef65 + catalogs77115ea + winit60d49be, plus caller adaptations for slot revisions and hosted save dialogs and the existing platform overrides. It is not an independently shippable feature backport. Its completion criterion is a compiled staged combined host using one canonical shared framework; later full-engine advancement must remain the stated goal. Prefer staging complete five-engine targets immediately and resolving the combined graph, since Writer's target already supplies revision-aware shell consumers and Images target removes the old UI dependency. Use compiler errors to finish reconciliation only after the policy gates and local adapters above are in place.
