# Full frozen-target source scope

**Current supersession note:** the source comparisons and pending-status fields
below describe the dated audit, retained unchanged in
`full-target-source-dispositions.json`. Final export 3 and reconstruction now
pass; use [final source](../testing/full-upstream-source-acceptance.json),
[host](../testing/full-upstream-host-acceptance.json),
[engine](../testing/full-upstream-engine-acceptance.json),
[native](../testing/full-upstream-native-acceptance.json) and [GOAL](GOAL.md)
for current evidence. The 17 installed/19 total backport batches are historical,
not the whole-target ledger. Optimized release is running; no completed package,
installation or final security audit is claimed. This live note does not change
the frozen snapshot or historical JSON audit fields.

**All 21,840 incoming commit IDs are accounted for by the complete final-target ancestry route. This is source disposition, not 21,840 independently implemented or tested features.** At the audit checkpoint, the staged combined native host had passed `cargo check`; later validation is linked above. Installed Polymath is unchanged.

## Durable mapping and evidence

- [incoming.csv](incoming.csv) is the complete commit inventory; [targets.json](targets.json) is the frozen pin inventory.
- [full-target-source-dispositions.json](full-target-source-dispositions.json) binds their SHA-256 hashes, verifies all repository/commit pairs against exact `base..target` ancestry, and maps every row using one repository selector. It records target Git trees, source comparison counts, explicit modified/missing paths and runtime scope rules.
- The audit used one batched ancestry query and one target tree query per repository, plus streamed file hashing. It did not run Cargo, fetch dependencies, or create another checkout. Each present target path was compared using Git blob content and executable/symlink mode.
- The audit examined `artifacts/full-upstream/` before durable export and later test fixes. Its path comparisons are historical review evidence, not a substitute for the final export manifest linked above.

## Exact pins and ancestry coverage

| Repository | Base | Frozen target | Incoming / merges |
| --- | --- | --- | ---: |
| `reader` | `c34c6c5a0bd86d466f9f814c14b4cfdaa55cd7e2` | `52ba155a1f29d9b241c1edd4cbdd86ec287a7c6e` | 1,035 / 392 |
| `writer` | `72ca96a27c795d6289775f6c12954c2cdbd62908` | `6098dbd252fc007f304f9e645cdd38c92eb6434e` | 2,862 / 1,264 |
| `sheets` | `97f2754c1ddf4caddff865015563d7f342b34c52` | `0a7149122223aeceef92076189c9a6ab55c7f03b` | 580 / 207 |
| `slides` | `62b8306b698c32e449de443e35c8223c6b579365` | `d989c4616d13f48e693c22ba17d4c3a63fc51cd2` | 851 / 282 |
| `lightcraft` | `5973d956dfbb44ed96b83e53edcc04733f3f1ceb` | `8727e7f383e1c7ee51debc44be0cdf31654852b8` | 1,753 / 599 |
| `motion` | `2697021c2ee567508a76f10f704ee329706060d3` | `2697021c2ee567508a76f10f704ee329706060d3` | 0 / 0 |
| `voicebox` | `a24f8ad99e024c6668bd74a536d5f5a97ed301a0` | `052924ef494a5d22ac94c4a8c8b8a317c84ec7c6` | 317 / 0 |
| `speech-engine` | `79b11911d9d38c4be2fc7dc8b4efeff3324c090f` | `c331e9ca30b539cb5104150cabd654b6d6cd011c` | 124 / 0 |
| `framework/craft-libs` | `0b8bbaf4c842da2d47de7b3fddd7170ba6115541` | `8bbef65a9dd2114669cfa029c0c9354c21dc3152` | 13,068 / 5,650 |
| `framework/egui` | `b9770908e0f304896f9658d239a7b29cf8af1564` | `2bb73d8a200c75634e547460124e6ed1b280547f` | 111 / 40 |
| `framework/craft-i18n` | `61df539ee3ceb687eb88055e10bf6e8fb9c38e87` | `77115ea683cd5139d01c4596d59420fe5ee24745` | 1,139 / 344 |
| `framework/winit` | `a517b3846ee8457d84ee4975110bfda6797c44dc` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` | 0 / 0 |

`framework/winit` is an additional exact runtime prerequisite; it was not part of the original 21,840-row inventory, so its table count is zero rather than an invented audited range. Its required target source is now present. Motion has no incoming delta and remains a separate app; it was not staged.

For each CSV row, select the map entry with exactly the same repository and require its commit in the recorded ancestor set. Every set was checked for missing/extra entries and duplicate repository/commit pairs. A merge row represents ancestry and integration history; it is not an extra independent feature. A reverted or superseded change contributes only whatever remains in the frozen final tree. Deleted files stay deleted unless a documented local addition is deliberately retained. Replaying every historical patch would incorrectly restore reversions and abandoned implementations.

## Source coverage at audit time

“Identical” means target blob and mode match. “Overlay” means the target path exists with different bytes or mode; it can contain host adapters, preserved local functionality, policy changes, dependency rewrites, or compiler fixes. Neither category proves compilation of every file, runtime reachability or UI correctness. Counts exclude local-only additions; the map separately lists known preserved additions and flags the complete extra-file manifest as pending export.

| Repository | Target paths | Present | Identical | Overlay | Explicitly absent |
| --- | ---: | ---: | ---: | ---: | ---: |
| `reader` | 2,059 | 2,038 | 1,907 | 131 | 21 |
| `writer` | 1,508 | 1,479 | 1,429 | 50 | 29 |
| `sheets` | 1,031 | 1,004 | 955 | 49 | 27 |
| `slides` | 732 | 705 | 647 | 58 | 27 |
| `lightcraft` | 1,708 | 1,708 | 1,652 | 56 | 0 |
| `motion` | 230 | — | — | — | Separate, unchanged |
| `voicebox` | 844 | 844 | 837 | 7 | 0 |
| `speech-engine` | 2,340 | 2,328 | 2,328 | 0 | 12 |
| `framework/craft-libs` | 10,665 | 10,665 | 10,632 | 33 | 0 |
| `framework/egui` | 954 | 954 | 950 | 4 | 0 |
| `framework/craft-i18n` | 566 | 566 | 565 | 1 | 0 |
| `framework/winit` | 267 | 267 | 265 | 2 | 0 |

Every missing staged target path has an explicit disposition: **104 previously removed upstream branding/documentation assets** across Reader, Writer, Sheets and Slides, and **12 speech-engine test-model binaries** excluded from source-only materialization. Their exact paths and target blob IDs are in the map. The asset absences match the preserved local deletion records; the model absences match `_review/speech-targets.manifest.json`. No missing target source path remains unexplained by those records at this audit. Whole runtime environments, caches, user documents and model downloads are not source exports.

The map lists every modified target path with target/candidate Git blob IDs and modes. This is an exact exception inventory, not a claim that all semantic conflicts were resolved perfectly. Detailed reconciliation evidence remains in `artifacts/full-upstream/_review/{repository}/resolution.json`, preservation `files.json`/conflict snapshots, framework resolution notes and speech coverage maps. Old materialization manifests describe their creation-time state; their “needs reconciliation” status does not override the later successful compile log, and that compile log does not prove all nonselected source builds.

## Applicable runtime scope and deliberate boundaries

| Scope | Disposition | Acceptance still required |
| --- | --- | --- |
| Reader, Writer, Sheets, Slides, Images native library trees and selected shared framework crates | Complete target trees staged, with local host adapters reconciled. Existing format/media/editor additions retained. Canonical craft-libs/egui/catalog/winit sources supply the combined dependency graph. | Focused document/undo/save/import/export tests, new and existing native controls, workspace switches, light/dark at 125%, narrow sidebars. |
| Standalone desktop/CLI/web hosts, examples, server executables and platform packaging | Source retained except explicit asset/model exceptions. Their startup and deployment are not activated merely because source was advanced. Shared useful document operations remain available through the native host and opt-in bridge. | Separate testing if a standalone executable/platform is later selected. |
| Automatic updates/nightly launchers/installation, agent discovery and cloud bootstrap | Embedded runtime gates preserve ordinary local server-free launches. Agent-related types/features can remain compiled without activating standalone startup. | Normal-launch listener/process audit; independently verify explicitly enabled authenticated loopback control. |
| Voicebox target | Full source plus lean Polymath profile: selected local TTS routes/factories; no new setup/STT/LLM/cloud/dubbing startup. Generation requires installed models; profile/model-size and capability metadata adapters are included. | Reviewed target dependency freeze, isolated runtime build, inference/cancellation/memory/native voice controls. Existing old freeze fails the target Pillow requirement. |
| speech-engine target | Final whisper source and allocation-safety fixes present; test-model binary exclusions do not remove model-management source/scripts. | Build and validate the selected bundled runtime; model/data replacement is not implied by source presence. |
| Other OS/web implementations and unrelated apps represented inside shared source | Retained where present; not all linked into the Mac app. Existing mobile adaptations are preserved. Motion remains separate and unchanged. | Platform-specific tests before claiming support. |
| Local policies, branding, privacy and assets | Current AGENTS/local policies, original artwork, attribution and existing file-access boundaries take precedence over upstream standalone defaults. Recorded deletions remain. | Inspect rendered native candidate for branding/theme regressions and selected-folder behavior; asset source preservation alone is insufficient. |

Examples of substantive local overlays include Reader bottom navigation and deletion identity/undo safety; Writer parked-document and unsaved-state handling; Sheets embedded state/formula adapters; Slides single-screen presenter guard and native fullscreen observation; Images embedded lifecycle/agent gates; shared macOS Escape and Android input handling; AAC/Opus/file-backed media playback; and opt-in voice/control integration. Exact paths are in the machine-readable map, and behavior-specific acceptance is delegated to the checklists below.

## Verification state and remaining gates

- **Passed:** the selected staged combined host `cargo check`, recorded in `artifacts/full-upstream/_review/check-all-4.log`; its digest is pinned in the map. This establishes type compatibility for that selected graph, not all standalone targets or tests.
- **In progress at this audit:** parent-owned serial test compilation/execution. Do not upgrade this status from a test source existing or a test binary compiling; record actual command, exit status, test count and result in the final validation report.
- **Speech source/policy checks:** see [SPEECH_ACCEPTANCE.md](SPEECH_ACCEPTANCE.md) for actual focused Python/attestation results and unresolved runtime prerequisites; Rust host compile does not validate Python inference.
- **UI acceptance:** [READER_SLIDES_ACCEPTANCE.md](READER_SLIDES_ACCEPTANCE.md), [WRITER_SHEETS_ACCEPTANCE.md](WRITER_SHEETS_ACCEPTANCE.md), and [SHEETS_VALIDATION_REVIEW.md](SHEETS_VALIDATION_REVIEW.md) distinguish source changes, reachable commands, tests and outstanding native checks. Existing screenshots from previous backports are not proof of the complete target candidate.
- **Before delivery:** final source export/manifest, targeted regressions and native captures, no-server/opt-in bridge checks, selected speech runtime validation, signed candidate and release gates. No app replacement, commit, push or publication follows from this source ledger.

Audit timestamp: `2026-12-16T12:24:00.892239+00:00`. Inventory SHA-256: `751fb1d41906492a6aaa194148d77db517cd4d702215ef960a129c035dc3097b`.
