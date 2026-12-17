# Complete the December upstream migration

Requested by the owner on 16 December 2026. **Status: Mac source/runtime delivered; security audit incomplete after a new safeguard rejection.**
The first 17 verified groups are a baseline, not completion of this goal.

## Resumed work — 17 December 2026

The owner explicitly resumed work after audit run6 stopped on an unexplained
`aborted before dispatch` tool error. The permitted read-only audit resumed,
then a new, explicit cybersecurity-safeguard rejection stopped the manager during
the second-wave coverage critic. The critic was stopped and no rejected task was
retried or rerouted. Eighteen proposals remain unvalidated; zero confirmed findings
is not a clean verdict. Final coverage review, independent validation and verification
remain unfinished. See [the current audit status](../testing/full-upstream-security-status.json).
Do not retry the archive/compression or
Mac MTP reviews previously rejected by the cybersecurity safeguard; report those
coverage gaps. An unexplained transient tool abort is distinct from a stated
policy rejection. The audit must not be described as complete or clean while
required coverage or validation remains missing.

The goal service still reports the earlier tools goal as paused and provides no
agent-side resume operation. The owner's instruction revokes the work pause;
this repository record tracks the task without claiming the service
status changed. The installed app and DMG are already 1.0.3/build83; older
in-progress build entries below are historical.

## Objective

Integrate every applicable change in the frozen [upstream targets](targets.json)
into the Mac egui Polymath app, including its native UI and dependencies. Verify
the resulting behavior, deliver the signed local app and DMG, and keep the source
repository updated. Android and GPUI delivery remain separate follow-up work.

The thread's goal service currently contains a paused, unfinished earlier goal.
It rejected creation of this goal and offers no agent-side resume operation.
This repository record is the active implementation plan; it does not claim the
service goal was created or resumed. Implementation continues while that UI state
is unresolved.

## Completion criteria

- Every incoming change has a disposition: integrated with evidence, superseded
  by an integrated change, or inapplicable with a concrete reason. Merges can
  contain conflict resolutions; do not discard them solely because they merge.
- Applicable features are reachable in Polymath's UI with working actions,
  keyboard/focus behavior, light/dark themes and appropriate narrow layouts.
- Local overlays remain intact: branding, local processing, user-selected tools,
  undo/document preservation, opt-in authenticated agent control, fullscreen exit,
  autoplay and the single installed app identity.
- Targeted behavioral tests and representative native save/reopen, rendering,
  input and format-compatibility checks pass. Code copied is not a completed item.
- Shared-framework compatibility is reconciled across all embedded editors before
  advancing source pins. Required dependency assets retain provenance/licenses.
- The final app and DMG match the verified source/binary receipts. Complete the
  required build checks and record the security review's actual coverage/limits.
- Updated source, integration snapshots, tests and documentation are pushed.
  Temporary builds are cleaned without deleting user data or reusable libraries.

## Execution

1. **Dependency route:** compare complete target engine/framework APIs and plan
   compatible source checkpoints; use isolated staging only after measuring size.
2. **Visible editor batches:** integrate coherent feature series and all their
   corrective follow-ups. Start with Reader delete confirmation and Writer review
   actions while the full framework compatibility map is prepared.
3. **Data/media/speech:** migrate format, calculation, rendering and voice changes
   with their dependency closure; rebuild frozen shipped runtimes where required.
4. **Shared runtime and translations:** complete UI/runtime API migration across
   all engines, preserving Polymath's host behavior and selected features.
5. **Acceptance and delivery:** complete cross-workspace checks, package, install,
   verify, publish source and remove superseded build artifacts.

Use parallel source work with disjoint ownership, but one Cargo process and
`CARGO_BUILD_JOBS=1`. Reuse `reader/target`; keep at least 8 GiB free before starting
a build. Measure storage before larger staging or dependency changes.

Upstream product promotion, automatic update/cloud flows, unrelated application
modules and rejected utility entries require explicit applicability decisions;
they are not silently reintroduced. A separate audit identified a Sheets spill
evaluation resource-review gap; trace its bounds as part of calculation migration.

## Current implementation checkpoint

The complete frozen source targets for the five editors, shared framework,
egui, winit, translations and speech runtimes are integrated in snapshot5.
The optimized 1.0.3/build83 app and DMG are delivered and verified. Original
sibling source checkouts remain intact. All 145 initial merge conflicts have
source resolutions. The complete host suite, selected engine checks, full release
gate and normal installed launch pass. Source security review made further progress
but stopped on a new safeguard rejection; unresolved areas remain explicit coverage
gaps. Verified source publication
accompanies this revision. Details below retain
the historical development attempts rather than treating them as current failures.

Reader delete confirmation and Writer bulk-comment actions passed 15 focused
tests in the existing integration. The staged combined app and its test targets
now pass offline Cargo compile checks. The complete formatting check also passes;
explicit vendor workspace boundaries prevent accidental ancestor-workspace use.
The first actual test build completed: 12 voice tests and 17 core/playback
regressions passed. Source fixes address the presenter lifecycle test and an
Images activation panic; a second full host test build compiled successfully.
That run exposed old tests expecting tools removed by the owner's saved selection,
a narrow Slides theme-field layout defect, missing LaTeX aliases in Settings,
and an insufficient default debug-test stack. Rejection assertions and responsive
fields were reconciled without restoring removed tools. The exact stack-failing
voice Settings test passes with the 16 MiB stack already used by upstream Images;
test runners now use that setting without changing normal app launches. The current full
host suite now passes; selected engine results and scoped native evidence are
recorded below.

The earlier complete host run (`_review/test-host-all-4.log`) executed 849 tests:
**803 passed, 8 failed and 38 were intentionally ignored**. It remains historical
evidence, not the current result. Rejected utility routes retain explicit
refusal/state-preservation assertions; enabled routes retain behavioral tests.

The subsequent historical host run (`_review/test-host-all-6.receipt.json` and matching
log) executed **852 tests: 812 passed, 2 failed and 38 ignored**, with **619.45
seconds** of test execution after a successful build. Seven of the previous eight
failures cleared. The only remaining failures were the short Slides theme-color
control height and Settings' missing `.ogv`/`.avi`/`.bik` format rows. The later
exact Settings format test passed (`_review/test-host-formats-7.json`). Focused
Slides theme runs 7 and 8 failed with a 48-point field clipped to a 47-point
visible/hit region. After the compact landscape dialog fix, exact theme run 9
passed its one test in 7.52 seconds (`_review/test-host-theme-9.receipt.json`).
Both failures then passed their focused checks. The intervening run 5 stopped at
lock preparation before compilation and has no test verdict.

The latest complete host run, **run12**, passes **853 tests: 815 passed,
0 failed and 38 ignored**, with no filtered tests, in **620.00 seconds** of test
execution (**701.04 seconds** including the command's build phase). The
[compact host receipt](../testing/full-upstream-host-acceptance.json) verifies the
actual log hash, binary hash/size, three explicit worker paths and serial/offline
configuration. Earlier 803/8/38 and 812/2/38 runs remain historical. Ignored tests
are not passes; this library suite does not establish exhaustive feature,
security, native-input or release acceptance.

The current **67 selected engine/framework groups pass: 196 test executions
covering 194 distinct tests**. The [verified engine receipt](../testing/full-upstream-engine-acceptance.json) includes every case's
actual test names and JSON/log hashes. The earlier 61/188/186 checkpoint remains
historical: Reader adds one visible-confirmation test, while the Slides embedding
group expands from two tests to four. The subsequent 62/191/189 checkpoint is
also retained; four distinct pointer-ownership regressions now pass. Across all
old and new recorded runs, there are 68 group executions / 198 test executions /
194 distinct tests. Writer passes **19**, Reader **16**,
Sheets **61 executions / 59 distinct**, Slides **47**, Images **18**, and the
shared framework **35**. Distinct identities use source crate, test target and
logged name; only Sheets' standalone spill-list and large-source cases repeat
inside its 40-test data-compatibility filter. No other overlap was found.

Slides' 47 include **32 media tests**, now covering the H.264 high-depth/common
frame conversion and audio-free Bink adapter in addition to MJPEG/raw, Theora,
AVI, display geometry, retained-file sources and frame feeds. The other 15 cover
editing/Find/transition behavior, embedded guards, PPTX and Bink insertion refusal.
These selected tests do not certify all codecs or native playback.

Sheets' completed coverage includes spill 1, validation dialog 1, orientation 4,
margins 2, header paste 1, resource bounds 7, data compatibility 40, large-source
search 1, chart rotation 1, calc budgets 2 and embedded update guard 1. The
resource rerun verifies formula-marker preservation, legacy computed sources,
sparse membership, dropdown byte caps and generated/broadcast accounting; broader
evaluator/text-allocation audit limitations remain.

Images passes five original GPX UI and five original GPX engine tests, plus toast,
embedded command/activation and RAW white-balance checks. The engine GPX case
uses the explicitly restricted test-only SAM exclusion documented in
[engine-test isolation](ENGINE_TEST_ISOLATION.md). Its source assertions remain
unchanged; it does not establish SAM acceptance. The owned offline native GPX
load/fit/current-track/Auto-Tag/Undo route passes in the scoped combined main3
run, with unchanged source/cache evidence recorded in the native receipt. Framework audio 7,
PDF interpretation 24, canvas paste 2 and the rerun F6 recorder case 1 all pass.
The additional framework ownership test and three Images crop/cancellation tests
passed individually in the 359.64-second serial run. They cover independent
context/viewport/button owners, physical lost-release recovery, strict photo-pan
geometry, focus cancellation, preservation of a concurrent physical Secondary
button/other drag owner, and one Undo after leaving Images. The native failure
was traced to missing synthetic ownership in the control bridge; this does not
establish a physical mouse crop defect. The later scoped main3/main4 native routes pass strict crop and Undo/Redo
assertions; their app-injected input scope is recorded separately.
The subsequent font-reactivation case passes one headless test (90.45 seconds
for its guarded run). Images now restores the same native on-demand font loader
on workspace return as at startup. This checks provider lifecycle. Main4 subsequently passes direct light/dark
post-switch CJK filename review; the older failing captures remain historical.
This does not certify translated preferences or raster watermark/export text.
The earlier test-signature compile error is retained as a failed build attempt,
not a test failure or pass. Parent-owned full formatting also passes.

The [native acceptance receipt](../testing/full-upstream-native-acceptance.json)
records candidate-specific routes and capture reviews, including Images GPX,
fixed-frame crop and post-switch CJK, and Sheets Pareto. Engine tests, the
complete **815/0/38 host pass**, and these bounded native checks remain separate
evidence. At that checkpoint, optimized release, signing, DMG, final source delivery
and security acceptance were pending. Release4 subsequently completed functional
delivery; security review remains open. No exhaustive feature claim is made.

Voicebox's reviewed 232-pin dependency environment produced the frozen 0.7.1
lean runtime. Its API smoke checks, actual Lux and Qwen 0.6B inference, active
cancellation and unchanged model-cache checks passed. Synthetic old-profile
migration passed with unchanged profile IDs, text, audio and model cache; the
runtime was not yet promoted at that checkpoint. The current delivered runtime
is identified by the 1.0.3 release receipt.
The rebuilt target Whisper CLI transcribed the existing JFK fixture with the
approved multilingual model and rejected a missing input. No model download or
user speech was needed. Detailed runtime receipts are in the speech acceptance
records. Broader engine/native coverage and packaged-release acceptance remain
separate from these completed runtime and host checks.

`tests/upstream_full_suite.py` exercises engine regressions;
`tests/upstream_host_suite.py` runs 35 host regressions against one built
test executable. The extended native checks cover hosted dialogs, workspace
activation, document preservation, undo and fullscreen exit. These runners are
recorded with their exact executed scope; they do not certify every incoming
feature or the final packaged candidate.

Final source export 4 passed export, verification, complete reconstruction,
the reconstructed source gate and whole-workspace formatting. Its source-only
bundle contains **12 repositories and 24,784 inventoried files**, with manifest
SHA-256 `9508925a1e4f09042c5d6b8db7ab4eaf82c80d0832c3f0f79ddbf8b40a50deb0`.
The [source acceptance receipt](../testing/full-upstream-source-acceptance.json)
records exact pins, result trees, inventory hashes and all five successful steps.
Frozen STAGE source/docs remain unchanged; these later delivery records are LIVE-only.

The optimized build and signed bundle were completed before release attempt2.
That attempt passed the main native suite but failed the LaTeX Save-sheet check;
separate early slideshow checks also lost native windows. These are historical
attempts, superseded by the successful idle native recheck and complete release4
gate recorded below. The installed app and DMG are now **1.0.3/build83**.
Any future frozen-source change requires a new snapshot and verification.

## Evidence

[Incoming commits](incoming.csv) define the frozen input. [Batches](batches.json)
record integrated groups and evidence. [Current delivery](../validation/macos-1.0.3.json)
is the installed optimized Mac release. Subsequent batch records must distinguish source
implemented, tests passed, native UI verified, packaged and installed states.
Do not close this goal with applicable updates or required delivery work pending.

Release attempt 1 completed the optimized build and signed bundle, then stopped
at an Excel-template native test that inspected before background conversion
finished. A direct probe confirmed successful conversion. Snapshot 4 changes
only `tests/native_smoke.py`: exact-path, read-only, nonempty preview checks now
wait with a bounded timeout. Release attempt 2 reused the unchanged optimized
executable in 1.96 seconds; its later Save-sheet failure is recorded separately. At that historical checkpoint, security review, installation and publication
were pending; later delivery and audit status are recorded below.

The owner requested freeing build storage on 17 December. The inactive debug
cache and completed reconstruction copies were retired, increasing observed
free space by 16.8 GB to 30.2 GB. The optimized release cache, source snapshots,
reports, installed app and models remain. [Cleanup evidence](../testing/full-upstream-build-cleanup.json).

### Optimized native recheck while idle

The unchanged signed build83 now passes all five native slideshow cases
(Escape, End Show and native fullscreen exit) and the complete bundled LaTeX
workflow, including actual native Save sheets and reopened PDF content.
Receipts are linked in `docs/validation/macos-1.0.3.json`. Earlier intermittent
window failures remain historical evidence; they did not reproduce while the
owner left the Mac idle, which does not conclusively establish their cause.
This recheck preceded release3 against snapshot4. Snapshot5 and release4
subsequently completed functional acceptance, installation and publication.

### Security audit interruption

Audit run5 stopped after automatic cybersecurity-safeguard
rejections of the manager, archive/compression and Mac MTP review tasks. Its last
progress recorded 15 proposed leads needing independent validation, zero confirmed
findings, and incomplete critic/verifier phases. Zero confirmed is not a clean
audit verdict. No retry or workaround was attempted; the outstanding critic was
stopped. See `docs/testing/full-upstream-security-status.json`. This did not complete the requested security audit. The later run6 is resumed
as described at the top of this record, then stopped on a new explicit rejection;
prior rejected areas remain unreviewed.

### Delivered Mac release

The complete release4 gate passed against snapshot5. Its unsigned optimized
executable is unchanged by the two native-test corrections. The signed app and
mounted DMG inventories match, and 1.0.3/build83 is installed in the single
`/Applications/Polymath.app` location. Normal launch has one regular application
identity, one window and no TCP listener. Snapshot5 is selected by
`upstream/active.json` and the existing source workspace verifies offline.
Superseded/duplicate bundles and reconstruction copies were removed after acceptance.
See `docs/validation/macos-1.0.3.json`. The requested full security audit is still
incomplete; functional delivery does not close that criterion.
