# Polymath — shared instructions for Claude and Codex

This project combines Reader, Writer, Sheets, Slides, Images, a local Video timeline and Whiteboard in one native application. The sibling repositories supply the existing engines and editor UI libraries; Images comes from Lightcraft. Preserve those checkouts and all uncommitted work. Do not alter unrelated projects outside this workspace.

Voice input uses the bundled multilingual whisper.cpp CLI and model from sibling `speech-engine`; PDF narration uses installed macOS voices. Request microphone access through the normal macOS prompt. Speech and document text remain local. Keep the bundled model and executable licenses and checksums documented.

Read PRODUCT.md, DESIGN.md, README.md, and docs/USING_WITH_AGENTS.md before relevant work. CODEX.md is the Codex quick start; docs/README.md indexes guides for every workspace. Keep the application local, use neutral light/dark surfaces with restrained workspace accents as described in DESIGN.md, and preserve the 125% interface scale with narrow sidebars. Reader previews office and text files without editing the original; Markdown and plain text use Writer as a common editor, with a Save As format choice. Video opens in Reader first; explicit Edit video adds the source to a separate timeline. Video preview and export invoke locally installed FFmpeg only when requested; export writes a new MP4. Motion remains separate unless explicitly requested.

For native interface work, follow the parent workspace's six-skill design workflow. Use the existing egui 0.36 port in `vendor/egui-shadcn/` and shared controls in `src/ui_kit.rs` where they fit; translate applicable shadcn/ui patterns into native egui instead of adding React code to this app. Preserve the visual language in DESIGN.md.

Use one Cargo build at a time with CARGO_BUILD_JOBS=1 on this 8 GB Mac. The target cache is shared with Reader. No unsafe code or panic shortcuts in production. Preserve documents and undo histories when changing workspaces. Closing Polymath must guard unsaved work in every workspace. All automatic folder listings are limited to folders selected by the user through the system picker.

For ordinary changes, run `./packaging/verify.sh quick`; use its exact `test` mode for focused app regressions and `visual` only when UI rendering needs inspection. Run `release` for a signed candidate before updating Applications. Keep the shared Cargo target cache between routine edits so builds stay incremental; use `cargo clean` only when disk space requires it.

For every packaged release, follow `docs/RELEASES.md`: after `0.n.9`, use `0.(n+1).0`, never `0.n.10`; then increment the patch for subsequent builds. Keep Cargo, the app plist and README aligned, and increase the macOS build number.

Normal launches start no server. Agent control is explicitly enabled, authenticated, and bound to loopback. Never change global client configuration. Keep licenses and attribution from all five upstream projects. Original new artwork uses MIT OR Apache-2.0; no proprietary fonts or vendor logos. Keep the asset ledger accurate. Do not commit, push, or publish without a request.
