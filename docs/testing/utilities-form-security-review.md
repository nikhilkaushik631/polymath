# Utilities form security review — preliminary

Date: 2026-12-11. **Focused, read-only source review; not release clearance or the requested post-final-build audit.** No confirmed security-boundary violation was identified in the paths below. This result is limited to source inspection, not runtime verification or exhaustive coverage.

The security-audit skill was applied in focused guidance mode. No target code, native app, Cargo build, browser, network request or clipboard action was executed. The only new artifact is this requested note. Reviewed HEAD: `8c74847381a363b639dc9ea860d0e1ef18ac5634`; relevant working-tree files are modified/untracked, so the SHA-256 identities below define the reviewed source.

## Boundaries inspected

| Surface | Source evidence | Result of inspection |
|---|---|---|
| Request generators | `crates/local-tools/src/request_tools.rs:142`, `:207`, `:288`, `:302`, `:581`; `src/utilities.rs:558` | Run returns generated text through the pure core; no command/network execution is present in this path. URLs require HTTP(S), reject credentials/fragments for requests, and bound source length. Header names/values reject control-line injection and duplicate names. POSIX arguments use single-quote escaping; cURL uses `--data-raw`; HTTPie terminates options and rejects special file/body header prefixes. JS serialization escapes HTML delimiters and Unicode line separators. Declared methods/options and output size are checked. |
| Sensitive copying | `src/utilities.rs:973`, `:1045`, `:1356`; `src/utilities_clipboard.rs:7` | Security tools and all four request generators use the sensitive copy worker. Ordinary egui selection copy/cut commands are removed and routed through that handler too. On macOS the handler applies arboard history-exclusion metadata. Windows additionally excludes cloud copying; Android requests the sensitive flag. This review does not establish OS/clipboard-manager enforcement or imply clipboard expiry. |
| Imported input and edits | `src/utilities.rs:624`, `:1246`, `:1365`, `:1472` | Import starts from an explicit picker, checks regular-file type and size, rechecks the opened file type, reads at most 1 MiB plus one byte and requires UTF-8. Tool-specific aggregate limits are checked before replacing a session. Background completion is tied to tool ID and revision (`:582`). Source files are read, not rewritten by import. |
| Result reuse | `src/utilities_reuse.rs:8`; `src/utilities.rs:970` | Same-tool reuse is an explicit allowlist and separately checks input limits. Request code, decoder results and reports default to no reuse. It does not execute a result while rendering. |
| Generated Design content | `src/utilities_design_preview.rs:76`, `:309`; `src/html_presentation.rs:51` | Preview preparation recomputes an allowlisted generator and requires exact output equality. CSS is bounded and rejects markup, escapes, quoted resources and resource/expression constructs. The generated shell has bounded dimensions/content, a fresh random origin and script nonce, no file-backed assets, and a trusted fixed ready-controller only. |
| Native preview boundary | `src/html_presentation.rs:210`; `src/html_presentation_ui.rs:331`, `:639` | Response routes match the snapshot origin and exact paths; methods are GET/HEAD only. CSP prohibits network connections, images, frames, objects and workers in generated previews. Navigation is restricted to the exact document URL; new windows, permissions and downloads are denied. IPC requires that URL, is capped at 512 bytes, accepts only fixed event types and validates slide bounds. |

## Validation still required

Existing source regressions cover request quoting/bounds, sensitive-copy routing, stale background results, import cancellation, exact generated CSS and snapshot resource refusal. They were inspected but **not rerun** in this pass. Native Design lifecycle, WKWebView policy enforcement and platform clipboard flags need the controlled validation associated with the final candidate. No clipboard contents or user documents should be used for that check.

This scope does not cover dependency advisories, the whole HTML import/sanitizer pipeline, the authenticated automation service, other workspaces, Android/Windows binaries, installer contents or signing. The final-build audit remains pending. No severity is assigned because no confirmed finding was established.

## Reviewed source identities

- `crates/local-tools/src/request_tools.rs`: `571c82c634b7cf277ee537140cfcf887ba0b10457e6f59e7d680d89ef4c38be2`
- `src/utilities.rs`: `5ab6e2a72f23590e7ecb711e527aa9c10076f395b94b755ad2b2e887977b6189`
- `src/utilities_clipboard.rs`: `03ca161d2b973f1ec15fe2f93f47972b2f13a9cdb1ebce10efc590500293e838`
- `src/utilities_reuse.rs`: `4f1b3abb3892e0f4ff6b0f0979b7004bab58da35f62f690857b33944f5fc27e5`
- `src/utilities_design_preview.rs`: `eda995e5ead274d0e80ee6d10cf23f5ad80b7db1e45ff5a0d79cc3a2f49eca9a`
- `src/html_presentation.rs`: `49ce9edd102364767d0fd2c5057cf513038aa505c409c2b71f34d84c0e4e6a89`
- `src/html_presentation_ui.rs`: `c27f75fc29e223811e7be62dbcb32cf475b7fe5e33971ec0806521bf71df710b`
