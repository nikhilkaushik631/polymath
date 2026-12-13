# Mac tools release plan

Status: **signed development app and DMG 0.9.6/build74 delivered,
14 December 2026**. The installed app is running and passed native UI/document
checks, signature verification and a normal-launch check with no TCP listener.
All 1,353 mounted installer files match. The [delivery receipt](../validation/macos-0.9.6.json)
records the final binary/DMG hashes and retained evidence. Old app/DMG copies,
test binaries and loose executables were removed; 7.645 GB was free at delivery.
Optimized-release, comprehensive UI and full security-audit gates remain open.

## Current selected scope

The [manual decisions](../tool-scope/README.md) replace the all-548 rollout:
341 rejected, 10 kept, 197 pending. Current source exposes 67 Utilities, 27 Image
tools, 21 Media tools, 15 PDF entries (13 runnable) and one business generator.
Four exact duplicate shortcuts are consolidated without changing manual choices
or removing shared algorithms. The original-module audit found no further complete
equivalent among the retained Utilities. The final signed 0.9.6 app passed
273 retained cases and 477 rejected routes (440 manual Utilities, eight consolidated
shortcuts and 29 Image/Media). Original Polymath cards, the Input/Result workbench
and compact navigation replace the earlier Utilities presentation. Categories
scroll independently, workspace links stay fixed and short-window menus are
bounded. Final checks passed six redesign Rust tests, three scope tests, nine
Python tests and native document workflows. Native capture produced 18 images,
11 independently reviewed, covering sidebar/menu widths, Escape and the JSON flow.

## Historical development evidence

The snapshots below predate manual selection. Their tool counts, pending statuses
and receipts describe those earlier builds, not the current delivered package.

The current corpus contains **33 catalogues and 1,308 positive cases**. Four [icon workspaces](../ICON_TOOLS.md) are source candidates under Utilities → Images; [their verification record](icon-tools-validation.json) separates production/isolated checks from full-app, native and release acceptance. The first combined catalogue run passed the preceding 1,298 cases before an icon protocol failure. The corrected private protocol passes 13 focused worker tests. The corrected 291-tool development build and strict signature verification pass, together with all 1,308 actual-app cases; native and release checks remain pending. Four [SVG workspaces](../SVG_WORKSPACES.md) are registered with scoped production checks; their app/runtime/release gates are recorded separately. The three
generated image workspaces pass production core/component tests and app compilation;
[their validation record](generated-assets-validation.json) distinguishes those
checks from full-app, native and release gates. The preceding signed 280-tool
development bundle passed all 1,260 runtime cases and was retired after confirming
it was idle, freeing space for the current full-app test. Installed egui and the
verified DMG remain intact. GPUI was already absent from Applications at this check.
That test link subsequently hit the storage guard without executing a test.
Lossless compression of generated cache libraries recovered space while preserving
their bytes, modes, timestamps and paths. Use **6 GiB free for a general full-app test/build link**; keep the existing
3 GiB runtime stop guard. The measured protocol-only cached relink used a
4.75 GiB start reserve after preserving the previous executable in a verified
compressed backup; it completed in 84 seconds and used 782 MB. The subsequent
focused test link reuses this graph with a 4 GiB start reserve and the same stop
floor. That test-build command stopped at the floor after linking; its valid
emitted executable subsequently passed 15focused tests and one 20-capture render
test. Retiring the test executable and 17 objects recovered 1.12 GB. This is scoped
test execution evidence, not a successful Cargo test-build receipt. These retries
do not lower the general full-build reserve. The guard
polls free space and can overshoot during fast linker allocation; it is not a disk quota.
The historical snapshots below retain their original counts and test scope.

The QR/barcode batch adds six source routes with eight QR modes and five barcode
formats; [contract](code-generators-contract.md). That historical fixture corpus had
26 sets, 933 positive cases and 263 IDs, including HTML/CSS formatting candidates.
The signed development app includes all 263 registered tools and passed all
933 runtime cases. Native file-panel and release checks remain pending. The prior bundle was retired to free
build space; its receipts and the installed/delivered apps are preserved.
Final package acceptance remains pending.

The [identifier/time receipt](developer-ids-time-validation.json) records 266
core unit tests, nine focused UI tests, seven shared-state regressions, 52
reviewed visual states and all 820 runtime fixtures on the signed development
candidate. A pathological regex was stopped by the three-second worker deadline;
cleanup and a subsequent successful operation passed. Five native Nano ID
generation/copy/save/cancel/reopen checks passed. Regex Accessibility targeting
blocked the remaining native checks; release acceptance remains pending.

The [Developer workflow receipt](developer-workflows-validation.json) records
253 core unit and 34 integration tests, 12 final Developer UI tests, seven reset
regressions, 24 reviewed GPU states, all 695 runtime cases and 10 scoped native
checks on the signed development candidate. Gitignore saving and reopening were
verified in separate app sessions; earlier harness and focus-guard failures are
retained. The same final binary passed the large audio/video regression.
Installed apps, DMG delivery and the full release audit remain pending.

The [QR scanner candidate receipt](qr-scanner-validation.json) records all 620
passing runtime cases on the signed development bundle, native PNG import, exact
Copy, picker cancellation and blank-image history checks. Twenty final light/dark
component captures were reviewed. The same candidate passed the 513 MiB WAV and
5 GiB MP4 opening/seek/resume regression. A scoped source security review found no
confirmed boundary violation; physical-camera, full release audit and DMG checks
remain pending.

The preceding [Developer reference receipt](developer-references-validation.json) records
246 IDs and 553 passing runtime cases on the signed development app, 231 core
unit tests, 20 integration tests and 16 focused host tests. Four native
query/search/copy/save/reopen workflows passed; light/dark forms were reviewed.
These are scoped development checks, not final installer acceptance.

The earlier [Social and shared UI receipt](utilities-social-validation.json)
records 209 core unit tests, 15 integration tests and 86 host UI tests, including
242-form execution sweeps in desktop and narrow layouts. That snapshot contained
20 fixture sets, 513 positive cases and 242 IDs. GPU inspection found a collapsed
thread-post preview; the fix passed three focused checks and a reviewed 12-case
GPU rerun. The Mac debug candidate built successfully and passed all 513 runtime
fixtures, five native Social Run actions and a dashboard search/open/run/return
workflow. Four form and six dashboard Mac captures were reviewed. The Unicode
fixture preserves bytes/counts but displays joined emoji as separate monochrome
components. See the [dashboard review](utilities-242-dashboard-review.json).
These checks are bound to their recorded snapshots; final package acceptance
and the post-release-build security audit remain pending.

The [markup file-panel follow-up](utilities-markup-files-validation.json)
records eight substantive native import/cancel/export/reopen checks on the prior
238-tool binary. It retains the missing-emoji-glyph limitation under disabled
system fonts. It does not establish file-panel acceptance for the new binary.

The following earlier receipts are historical evidence, not current registry
counts or final release acceptance.

The [236-tool integration receipt](utilities-236-integration-receipt.json)
records **167 core unit tests, nine integration tests, 67 focused UI checks,
39 independent full-JSON goldens and eight new GPU form cases**, with quick
verification and a Mac debug build passed. The catalogue has 18 fixture sets,
403 cases and 236 unique IDs. Native export/reopen and package acceptance remain
pending. Earlier 212-, 219- and 232-tool receipts are historical evidence bound
to their recorded snapshots, not the current registry size.

The [Utilities workspace refinement](utilities-workspace-polish-receipt.json)
adds adaptive tool cards and consistent shared form chrome. The 71-test run
covers all 236 forms in desktop and narrow layouts; the final card-alignment
change has a separate six-test dashboard pass. The earlier Mac debug candidate
also passed all [403 host API fixtures](utilities-236-host-catalogue-receipt.json).
GPU and native-rendered screenshots are scoped evidence, not native input,
export-dialog or signed-package acceptance. Registry/acceptance counts are
unchanged.

The latest Utilities layout has a compact header/category rail, an active-category
indicator, resizable side-by-side completed results at content widths of at least
760 points, a fixed Run footer and reading-order Tab navigation. Ordinary
execution checks passed for all 236 forms in desktop/narrow layouts before the
Tab follow-up; the final ten layout regressions passed afterward. The app build
succeeded with SHA-256 `0b67f53681826336a8703c395eaaa0b2a9dd2a0910350a0f70c5264f34947185`.
That exact binary passed all [403 host cases across 236 IDs](utilities-layout-catalogue-receipt.json)
and [16 native Design render checks](utilities-layout-design-native-receipt.json)
on a diagnostic rerun: seven WebViews plus an egui palette per theme. The
[layout receipt](utilities-layout-validation.json) records scope and retained
failures. All eight [light](utilities-layout-design-light-review.json) and eight
[dark](utilities-layout-design-dark-review.json) screenshots were individually reviewed. The preceding same-binary
[blob-readiness timeout](utilities-layout-design-startup-timeout.json) remains
recorded with no proven cause. Native input, divider dragging, clipboard and
file-picker workflows remain unaccepted; this is not all-form visual acceptance. **202/548 accepted, 236 Utilities registrations and 27 image candidates**
remain unchanged, with no new DMG/APK delivery claim.

The latest [Properties/directory refinement](pdf-properties-directory-refinement-receipt.json)
passed **32 PDF tests with three capture tests ignored in the ordinary run**,
plus quick verification. Separate GPU review covers four directory captures
(GPU07) and four Properties captures (GPU03). Strict accessibility-tree checks
reach all 12 revision actions; headless wheel events and keyboard focus reveal
the last action. Opening an older revision preserves the source document.
The directory offers **19 safe routes and four guarded shortcuts** across 23
mapped tasks. Fonts, Advanced and Space Audit open the correct Properties tab
while retaining the unapplied draft. This is navigation coverage, not 23 new
completed tools. Narrow directory checks preserve a usable first card/action and
Reader canvas space; Android's existing PDF path is unchanged.

The earlier [Header/footer refinement](tool-window-refinement-receipt.json)
retains eight reviewed anchors represented by four unique images and focused-box
insertion, cancellation and resize tests. Watermark/Background now use wrapping
Acrobat-style page ranges. Its separate [verification receipt](pdf-watermark-layout-receipt.json)
records two passing behavioral tests and quick verification, with all four GPU
images of the actual Reader dialogs reviewed. These two checks are additional
to the earlier 32-test PDF suite across separate focused runs, not one 34-test
run. Native document workflows and new-package delivery
remain pending; **202 accepted / 38 candidate Utilities / 236 registered Utilities**
is unchanged.

For historical comparison, the [219-tool UI rerun](utilities-219-ui-receipt.json)
passed 36 tests including 438 form cases, and the [HTML suite](html-219-focused-receipt.json)
passed 25 focused tests including an actual End Show click. Earlier font failures
remain archived. Those checks do not establish native OS input, every option or
final-candidate acceptance. The historical [Design render receipt](utilities-design-render-receipt.json)
records **16 passing actual Mac render checks**: seven native WebView previews
and one egui palette per theme. All eight [light](utilities-design-light-render-review.json)
and eight [dark](utilities-design-dark-render-review.json) captures were reviewed:
visible content is readable, previews/footer remain bounded and the blob fits at
its correct aspect ratio. Lower long-demo states were not viewed. This evidence
is bound to binary `349998ffc69001c597329e628151cb354e2ab00e1899fc0e19b24784e12ad372`,
not the subsequent shared layout described above. Capture paths in the raw
receipt resolve under `artifacts/utilities-design-render/run-3m_zp0vn/`. Earlier
guarded input attempts remain incomplete; this render pass does not validate
clicks, keyboard, scrolling or pickers. Design input workflows and the
[HTML native checks](html-presentation-validation.md) still require acceptance
on the final release candidate. No new installer is available from this plan.

1. Finish interleave engine, headless and UI regressions: physical order, reverse
   backs, unequal-count policies, invalid/bounded input, cancellation, unchanged
   sources and saved-output reopening. Review its light/dark native UI and actual
   file-picker/save behavior. Record fixtures, binary hashes and limitations.
2. Retain current source/core/UI evidence and the preceding 252-tool candidate receipt and historical build evidence, the scoped PDF refinement
   receipt and historical receipts/failures without changing their source scope.
   Complete Design input workflows and validate HTML source-first preview,
   embedded packages, saved edits, local assets, slide fit, document scrolling,
   fullscreen/Escape/End Show, overlay/tab transitions and unchanged inputs.
   The real-button End Show kittest passed; run the native harness using a
   unique enabled Accessibility match and recorded pre-click geometry. If that
   match is unavailable, only the guarded current egui control-rectangle path is
   permitted; padded screenshot/OCR coordinates remain forbidden. Refresh sibling
   source patches/overlays and verify reconstruction integrity.
   Synchronize `Cargo.toml`, `Cargo.lock`, `packaging/plist.py` and README to the
   planned version/build; run the host quick check. Preserve unrelated edits.
3. Build one signed candidate, run existing release checks and repeat focused
   new-tool checks against that exact candidate. Record any remaining acceptance
   gaps explicitly; do not promote a known failing workflow.
4. Perform the requested post-build security review with the final source and
   artifact identities. Keep incomplete coverage and runtime blockers visible.
5. Verify the DMG checksum, mount it read-only and check the mounted app's strict
   deep signature, version/build, executable and bundled-runtime hashes. Record
   the receipt before promoting to `../../installers/Polymath.dmg`. Keep one
   installer payload. Do not automatically replace Applications or rebuild APK.

## Build inputs and signing

Reuse the pinned inputs in `packaging/bundle.sh`: lean Voicebox and notices,
Pocket executable/license, Whisper CLI/model, offline Tectonic resources,
OCR models, and engine/font licenses. Inputs are present in the existing local
runtime/source locations; retain checksum validation and do not download models.
The USB helper's libmtp archive and library are cached. Reuse them rather than
rebuilding unrelated runtimes.

The [license-only collection](html-license-collection-receipt.json) records its
output directory and file hashes. It now passes the required Mac notice gate:
eleven objc2-family crates use verbatim upstream notices retrieved at their five
recorded source revisions. The collector verifies crate/version, checksum,
revision and notice hash. The upstream notices retain their linked license terms
and Apple SDK qualification; collection is not legal clearance. The separately
recorded non-Mac `r-efi` omission does not block Mac.

`Polymath Local Code Signing` is available at preflight. Require and record it
explicitly: the bundle script otherwise permits an ad-hoc fallback. Local signing
is not Apple notarization. After the preflight and focused checks, run from the
combined checkout with the low-memory profile used by the
[previous verified Mac package](../validation/macos-0.9.0.json):

```sh
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 \
CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_DEBUG=0 \
POLYMATH_CODESIGN_IDENTITY=7CEF5B0E9D0256F5BE92C0EB2CC99BD6222FCF04 \
./packaging/verify.sh release
```

This creates `dist/Polymath-verify.app` and `dist/verify/Polymath.dmg`. The script
runs voice-supervisor, general native, LaTeX, background/reopen and read-aloud HUD
checks, plus signature and DMG checksum checks. Mounted payload verification and
new-tool acceptance remain explicit additional gates. Recheck the signing
identity before use; its fingerprint above is the local preflight identity.

## Storage controls

For incremental Mac app or host-test builds, opt into the checked-in wrapper:

```sh
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 \
RUSTC_WRAPPER="$PWD/packaging/host-rustc-wrapper.py" \
cargo test --locked --offline --lib scanner -- --nocapture
```

The wrapper changes only the Mac Polymath executable or app test executable:
strip symbols, use the active toolchain's LLD with one linker thread and no read
workers, and resolve the installed macOS SDK. It leaves dependency libraries and
other targets alone. Keep a separate 3 GiB disk reserve monitor; stripping does
not eliminate linker temporary files. The QR scanner pass recovered working
linked executables after unstripped builds reached the reserve, then returned to
the earlier stripped build recipe. Interrupted Cargo runs are recorded as such.

The identifier/time batch reclaimed about 3 GiB using APFS filesystem compression
of generated `.rlib`/`.rmeta` files. Every replacement retained its path, mode,
mtime and SHA-256 content; no cache entry was deleted. The local receipt is
`artifacts/developer-ids-time-verification/generated-cache-compression.json`.
Compression required a verified temporary copy and was performed with no compiler
running. Its measured saving is specific to this cache and filesystem.

The [11 December storage review](mac-release-storage-plan.md) found no release
cache and only small obsolete test artifacts; its recorded debug/cache sizes
are point-in-time measurements. A later check at 02:26 IST observed **8.74 GiB
free**, below the routine 10 GiB reserve. Cold optimized compilation remains
unmeasured and must have a separate bounded budget.

DMG staging now attempts independent copy-on-write clones and verifies the staged
signature. It reserves **4.5 GiB + bundle payload + 128 MiB + 16 KiB per entry**;
unsupported cloning requires an additional full-payload allowance before the
normal `ditto` fallback. Keep the source frozen; metadata-aware cleanup removes
only the owned stage. The [12-test synthetic receipt](dmg-staging-receipt.json)
verifies clone independence, metadata/signature preservation, source-change
rejection and fallback/cleanup gates. It does **not** validate a real Polymath DMG.
Do not assume clone savings on another filesystem, or treat the staging gate as
a quota covering the earlier build/bundle phases. Full-copy packaging can still
need approximately 3–4 GiB transiently, beyond the release cache and reserve.

Use the single internal `../../reader/target`, one Cargo process and one job.
Keep the [documented free-space reserve](../BUILD_STORAGE.md). After recording
focused-test receipts, remove only identified completed test outputs if needed.
If retaining both profiles would exhaust space, first stop all build/cache users,
preserve the accepted candidate and evidence, and review retiring generated
`target/debug` artifacts before creating the release tree. Keep the shared target
root, source, runtime inputs, installed apps, old verified installer and SSD data.
Measure again before compilation and packaging; do not silently fill the disk.

## Security-review boundaries

The available workflow is `security-audit`; this is not a Cloudflare-branded
skill. Its execution rule is: “If every control cannot be enforced, do not execute
target code: report the missing sandbox capability as a needs-validation blocker
and give a safe validation plan.” It requires OS-enforced network isolation,
allowlisted empty environment, scratch-only writes, read-only target/toolchain,
and CPU, memory, process, file-size, disk and wall-clock limits. Ordinary native
QA and the application's own LaTeX sandbox do not establish all these controls.

Prior audit run 3 stopped in phase 2 after a service flag; independent candidate
verification, coverage criticism and final verification were unfinished. Its
`INTERRUPTED.md` and `run-metadata.json` are under the local
`~/security-audit-skill/polymath/run-3/`. Run 2 metadata additionally names missing
verified read-only mounts, isolated networking, scratch-only writes and resource
limits. These historical snapshots are not clearance for current source.

No new audit is started by this plan. The final review must compare prior source
evidence, use the skill's complete reporting workflow and independently verify
claims. If required execution controls remain unavailable, keep source-grounded
runtime hypotheses as needing validation; do not execute audit fixtures without
them or label functional test results a security pass. State any incomplete run
and its exact blocker in the delivery record.
