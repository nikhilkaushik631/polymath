# Utilities integration security review

Date: 2026-12-09

## Scope and method

This is a focused source review of the Utilities integration, not a formal audit of the whole application. The initial integration review was independent of its implementation. The reviewer subsequently implemented the sensitive clipboard helper and macOS clipboard ordering fix; those changes received source reinspection, not independent verification by this reviewer.

Reviewed: [Utilities state and UI](../../src/utilities.rs), [automation](../../src/automation.rs), the Utilities changes in `main.rs`, `storage.rs`, `workspace.rs` and `mobile.rs`, [Android import/export handling](../../android/app/src/main/java/app/polymath/PolymathActivity.java), [sensitive copying](../../src/utilities_clipboard.rs), and the relevant [vendored macOS clipboard code](../../vendor/arboard/src/platform/osx.rs). The security-audit skill was used in guidance/source-review mode. The source review used no live endpoints or real credentials. A later implementation-team native check used an owned synthetic UUID to verify exact macOS pasteboard content and conceal metadata; its separate scope is recorded below.

## Findings and follow-up

| Original issue | Current source evidence | Status |
| --- | --- | --- |
| Generator tools lacked a reset action, retaining secret options and potentially exhausting eight protected sessions. | `tool_ui` renders **Reset tool** outside the primary-input condition. Explicit **Clear tool** confirmation recreates the session with defaults. | Resolved in source. |
| Copying security results could write plaintext into Polymath's persistent Mac clipboard history. | Security-category button copies and keyboard copy/cut output commands use the background sensitive-copy route. macOS installs the conceal marker before text and aborts on marker failure; Windows excludes history and cloud; Android attaches the sensitive flag before publishing its clip. | macOS synthetic native copy and conceal metadata verified; third-party behavior and other-platform runtime checks remain pending. |
| Android export staging could remain indefinitely after process death. | `onCreate` invokes `cleanupUtilityExports` before polling requests. Cleanup accepts generated hexadecimal directories, removes regular files without following symlinks, and never recurses. Normal completion also removes staging files. | Indefinite retention addressed in source; files can remain until the next launch after a crash or force-stop. |
| Parameters-only automation replaced an existing draft with an empty string. | `app.utilities.open/run` now uses `current_input()` when the input property is absent. An explicit empty string still replaces input. | Resolved in source. |
| Import silently replaced unsaved input and results. | Import checks `session.unsaved` and requires **Choose replacement file** confirmation. Cancelling the picker or rejecting input preserves existing work. | Resolved in source. |

Preferences serialize favorites and recent tool IDs, not input, parameters or results. Imports enforce the 1 MiB limit and UTF-8 validity. Session revisions reject stale asynchronous results. Automation remains an explicitly enabled, authenticated loopback service; its authorized inspection API intentionally returns result text.

An additional independent correctness review found that the arbitrary-precision
JSON parser can interpret a reserved member name as a numeric sentinel. Data
operations and JWT parsing now reject that decoded name before constructing
values, including nested and escaped forms. Regression fixtures also align
Flatten and Unflatten at 64 path segments. These are input-fidelity fixes; this
review did not establish a remote exploit or privilege boundary violation.

## Validation and remaining limits

The parent implementation agent reports **106 core unit tests and seven integration tests passed, covering 223 shared cases across 198 unique tool IDs**, along with successful **Java compilation**. These are reported validation results, not additional runs by this reviewer. At the earlier 171-tool milestone, the focused egui suite passed **14 tests with zero failures**; its local log `/tmp/polymath-utilities-ui-retry.log` was inspected for that result. The category control's accessible-name fix resolved the prior nine aborts without disabling accessibility checks. The retry used a QA-only `opt-level = 0` override for the Polymath package while reusing release dependencies.

The egui harness checks representative search/output and state preservation, bounded input, sensitive-copy routing and simulated narrow viewports. Its sensitive-copy calls bypass the OS under `cfg(test)`, and save completion is synthetic. Separately, the implementation team's [native receipt](../testing/utilities-native-receipt.json) passed on the 188-tool macOS mobile-preview build: the exact synthetic UUID reached the actual pasteboard with `org.nspasteboard.ConcealedType`. This verifies the application route and exclusion marker, not every clipboard manager's behavior. Representative light/dark phone-size captures and the percentile form were visually reviewed; all 188 forms were not inspected.

Core tests, scoped Clippy with `-D warnings` and quick checks passed at 198 tools. The ten newest forms now also pass scoped macOS native checks on the 198-tool candidate; the whole-host, clipboard and file-panel receipts described here remain tied to the earlier 188-tool candidate. Whole-host native routing, editing/save/reopen and document/Utilities close guards also passed. The native file-panel receipt now passes cancellation with draft preservation, actual UTF-8 import, exact export and reopening without changing the source. Android/Windows runtime and new package acceptance remain separate. See the [validation receipt](../testing/utilities-validation.md) for logs, dimensions and precise limits. These native results are reported implementation-team evidence, not a new independent audit by this reviewer.

Clipboard flags depend on platform and clipboard-manager cooperation. Android's sensitive flag masks supported system previews; it does not prohibit every keyboard or clipboard manager from retaining data. Other-platform fallback copying provides no history exclusion guarantee. Android export staging still uses app-private files; startup cleanup is not secure erasure. Explicit user exports and copies intentionally leave the in-memory session boundary. Before release, complete Utilities import/export, other-platform copy/paste and history checks, force-stop cleanup, keyboard navigation and physical-phone scrolling.

The XML pair rejects all DTD declarations, never resolves external resources, and bounds depth, syntax nodes, attributes and output expansion. Five XML unit tests passed, including malformed declaration/PI checks and preservation of mixed content. This focused source/core review does not extend the 188-tool native receipt to XML forms.
