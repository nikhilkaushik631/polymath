# Iris Motion — shared agent guide

For document or scene work with Claude and Codex, start with [Using Iris with coding agents](USING_WITH_AGENTS.md). Use the documented application tools for authoring; change application code only when the task calls for it.

Use this guide with [AGENTS.md](../AGENTS.md) from Claude or Codex. Commands run from this repository's root. No global agent configuration is needed to work on the project.

## Workspace map

These are separate repositories under the same parent directory; run commands from the intended repository root. The parent folder is `Projects/polymath`; Reader is in `reader`. A missing sibling checkout does not block work in this repository.

| Folder | Application | Main implementation |
| --- | --- | --- |
| `reader` | Reader | Rust PDF engine and egui desktop app |
| `writer` | Writer | Rust document engine and egui desktop app |
| `sheets` | Sheets | Rust spreadsheet engine and egui desktop app |
| `slides` | Slides | Rust presentation engine and egui desktop app |
| `motion` | Motion | TypeScript/Three.js local viewer using the Spark renderer |

## Source map

| Path | Purpose |
| --- | --- |
| `app/index.html` | Local page, accessibility structure, and CSP |
| `app/main.ts` | Scene, local import, playback, camera, theme, image export |
| `app/style.css` | Black/white light and dark interface, responsive layout |
| `app/public/iris-motion.svg` | Original Iris Motion icon |
| `app/public/LICENSE`, `app/public/THIRD-PARTY-NOTICES.txt` | Notices copied into the local build |
| `vite.local.config.ts` | Loopback-only dev/preview servers; `local-dist/` output |
| `dist/` | Tracked upstream renderer and embedded WebAssembly used by the viewer |
| `src/`, `rust/` | Upstream renderer sources |
| `test/local/workspace.spec.ts` | Viewer acceptance checks |
| `playwright.config.ts` | Local browser test setup using installed Chrome |

## Setup and run

```sh
npm ci --ignore-scripts
npm start
```

Open `http://127.0.0.1:5180`. Dependency installation is a setup operation; file processing and normal app use stay local. `--ignore-scripts` avoids upstream renderer build hooks during viewer setup. Only run dependency installation when needed.

For a production preview:

```sh
npm run build
npm run preview
```

On macOS, `./"Launch Motion.command"` opens an existing local session or starts one. It installs missing dependencies and builds missing viewer output. After changing source, explicitly rebuild; the launcher does not refresh an already-existing `local-dist/`.

## Working on the UI

Use [PRODUCT.md](../PRODUCT.md) for the design direction. The UI uses black, white, and neutral grays in both themes; imported scene colors are independent. Preserve keyboard labels, reduced-motion behavior, responsive controls, and local notices. Prefer the original vector icon and code-generated scene assets.

The current app supports viewing, rotation playback, camera control, local file import, and PNG export. Treat a full animation/timeline editor as additional product scope. Do not add cloud storage or a public deployment while implementing local features.

## Verify changes

For documentation-only work, check links, script names against `package.json`, and `git diff --check`. For app changes:

```sh
npm run typecheck:local
npm run build
npm run test:local
```

The Playwright config starts or reuses the local preview at port 5180. Tests use installed Google Chrome. Ensure the reused server belongs to this project and serves the current build. Review `test-results/` screenshots; use synthetic fixtures rather than user files.

The tests cover light/dark persistence, play/pause, synthetic local splat import, PNG export, unsupported-file feedback, restoring the sample scene, credits, compact layout, and reduced motion. They also assert no external HTTP requests and no page errors. A viewer test result is not a renderer/WASM rebuild result.

Renderer development is separate: `npm run build:wasm` and `npm run build:renderer` are advanced upstream workflows with additional prerequisites. Do not delete or regenerate the checked-in renderer merely to change frontend styles.

## Handoff

Preserve existing work and licence notices. Report files changed, checks actually run, and known limits. Update this guide and `AGENTS.md` when workflows change; `CLAUDE.md` continues to load the shared rules. Leave commits, pushes, publication, and agent-client configuration changes to tasks that request them.
