# Iris Writer — shared agent guide

For creating or editing documents with Claude or Codex, start with [Using Iris with coding agents](USING_WITH_AGENTS.md). Use document tools for authoring tasks; change application code only when the task asks for it.

Use this guide with [AGENTS.md](../AGENTS.md), whether working in Claude or Codex. Commands below run from this repository's root and assume macOS for application bundling. Do not change global agent configuration as part of repository setup.

## Workspace map

These are separate repositories under the same parent directory; run commands from the intended repository root. The parent folder is `Projects/polymath`; Reader is in `reader`. A missing sibling checkout does not block work in this repository.

| Folder | Application | Main implementation |
| --- | --- | --- |
| `polymath` | Polymath (combined application) | Shared native host, Home, file routing and agent bridge |
| `reader` | Reader | Rust PDF engine and egui desktop app |
| `writer` | Writer | Rust document engine and egui desktop app |
| `sheets` | Sheets | Rust spreadsheet engine and egui desktop app |
| `slides` | Slides | Rust presentation engine and egui desktop app |
| `motion` | Motion | TypeScript/Three.js local viewer using the Spark renderer |

## Identity and source map

- App package/binary: `iris-writer`; CLI: `iris-writer-cli`; macOS bundle: `dist/Iris Writer.app`; application ID: `local.iris.writer`.
- App source remains `apps/wordcraft/`; CLI source remains `apps/wordcraft-cli/`; UI library is `wordcraft-ui-egui` in `crates/ui-egui/`.
- Internal crate names, environment variables with upstream prefixes, resource URIs, and native file extensions remain for compatibility. Renamed executable commands do not imply those identifiers changed.
- Interface direction is in [PRODUCT.md](../PRODUCT.md) and [DESIGN.md](../DESIGN.md). Edit colors in `crates/ui-egui/src/theme.rs`; the original logo master is `assets/app-icon/iris-writer.svg`.
- Inspect `git status` first. The local rebrand includes existing uncommitted changes; preserve them and keep work inside the requested project.

Keep the engine independent of egui and native dialogs. UI changes use existing commands and `theme::Tokens`; use the layering table in `AGENTS.md`. Product and build code stay Rust.

## Build and launch

Rust 1.95.0 is pinned in `rust-toolchain.toml`. On this 8 GB Mac, use one native build at a time; reuse the release artifacts to avoid compiling a separate debug dependency tree.

```sh
CARGO_BUILD_JOBS=1 cargo build --locked --release -p iris-writer -p iris-writer-cli -p xtask
./target/release/iris-writer
```

After building, assemble and open the local macOS application:

```sh
CARGO_BUILD_JOBS=1 cargo run --locked --release -p xtask -- iris-bundle
open "dist/Iris Writer.app"
```

Rebundle after changing app code or packaged assets; an older app in `dist/` does not update when only `target/release/` changes. Local bundles are ad-hoc signed. Public release/web scaffolding is inherited source, outside the current local app workflow.

## Use the app headlessly

Prefer the CLI and engine commands for document checks. Start with `./target/release/iris-writer-cli --help`; inspect command schemas instead of guessing parameters. The following example creates synthetic output only under `target/agent-check/` (rerunning it replaces those generated files):

```sh
mkdir -p target/agent-check
./target/release/iris-writer-cli run --cmd 'text.insert={"text":"Iris Writer local check."}' --save target/agent-check/local.docx
./target/release/iris-writer-cli text target/agent-check/local.docx
./target/release/iris-writer-cli convert target/agent-check/local.docx target/agent-check/local.pdf
./target/release/iris-writer-cli render target/agent-check/local.docx target/agent-check/page.png
```

Read the saved document back and inspect the rendered image. Never use a user's original document as a disposable fixture. Optional stdio MCP is documented in [mcp.md](mcp.md); normal application use does not start or register it.

## Inspect the real UI

Start a dedicated test window:

```sh
WORDCRAFT_NO_PREFS=1 ./target/release/iris-writer --control 17981 target/agent-check/local.docx
```

Writer requires a key on each JSON-line request. On this Mac the key file is `~/Library/Application Support/Iris Writer/control-key.local-17981`. Read it inside the request client without printing or logging it. `engine.execute` with `{"command":"ui.theme","params":{"value":"light"}}` or `"dark"` selects the theme; `ui.screenshot` takes an absolute `path`. The [control protocol](control-protocol.md) covers authentication and every method. A deliberately configured MCP bridge can read the key automatically with `iris-writer-cli mcp --connect 127.0.0.1:17981`.

Inspect the saved PNGs, including text on selected controls, primary buttons, and document surfaces. Close only the test window you started after checking it, saving any work first. Keep automation bound to loopback and opt-in; never expose it to the network. Do not capture unrelated windows or private documents.

## Checks and handoff

For documentation-only changes, check links, command names against manifests/CLI help, and `git diff --check`; no Rust rebuild is required. For native code changes:

```sh
cargo fmt --all --check
CARGO_BUILD_JOBS=1 cargo clippy --release -p iris-writer -p iris-writer-cli -p wordcraft-ui-egui -p xtask --no-deps -- -D warnings
```

Run the relevant tests in `wordcraft-ui-egui` and/or `wordcraft-engine` for changed behavior, rather than assuming a successful build proves the behavior. Set `CARGO_BUILD_JOBS=1` for test builds too. When changing dependencies, layering, or assets, run `cargo run --locked --release -p xtask -- layers` and `cargo run --locked --release -p xtask -- assets` after building the latest xtask. Before a requested commit, run the repository's full `cargo xtask ci` and report any blockers; a targeted native build is not a full workspace or wasm CI result.

Regenerate icons with `cargo run --locked --release -p xtask -- iris-icons`. Keep one attribution row per asset file in `ATTRIBUTION.md`; preserve the original licence and notice files.

Keep the user request, modified files, checks actually run, and remaining limitations clear in the handoff. Update relevant product/architecture/progress docs when behavior changes. The initial local rebrand was checked on macOS ARM64; do not claim Windows, Linux, wasm, or full upstream CI coverage from those checks. Do not commit, push, publish, or change another agent's configuration unless that work is requested.


## Local folders and DMG installers

The owner chooses folders inside the app. Reader uses Home → Pin folder; Writer uses File → Home or Open → Choose folder; Sheets uses the Home icon → Choose folder; Slides uses Home → Choose folder. The native macOS picker supplies the choice. Cancel changes nothing; Remove/Unpin stops listing without deleting any files. Normal macOS permission prompts remain enabled. No folder is preselected, and no Full Disk Access or security-setting changes are requested.

Folder listings refresh while their screen is visible, show supported regular files directly inside the chosen folders, and skip hidden files, subfolders, and symlinks. Listings use metadata; documents open only after a file is selected. Up to eight folders and 100 recent files per folder are shown, with directory scans capped at 20,000 entries. Preferences retain selected paths locally. If a folder becomes unreadable, choose it again through the native picker or remove it.

Writer, Sheets, and Slides expose `ui.folders.choose`, `ui.folders.list`, and `ui.folders.remove {path}` through their existing opt-in GUI control channel. Choosing opens the system picker; agents must let the owner answer it. A saved folder choice is not permission for an agent to inspect or alter unrelated files. Keep authoring tools scoped to the user's task.

After rebuilding and bundling the app, create its installer with:

```sh
./packaging/macos/build-dmg.sh
```

The optional first argument selects the output directory; the default is `dist/`. The DMG contains the signed application and an Applications link. Mount it and drag the app to Applications. The local app is ad-hoc signed, without Apple notarization; the packaging script never disables Gatekeeper or removes quarantine. Developer ID signing and notarization would be a separate release setup.
