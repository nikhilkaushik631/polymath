# Iris Motion — shared instructions for Claude and Codex

For document or scene work with Claude and Codex, start with [Using Iris with coding agents](docs/USING_WITH_AGENTS.md). Use the documented application tools for authoring; change application code only when the task calls for it.

`AGENTS.md` is the shared source of project instructions. `CLAUDE.md` imports this file. Read [docs/AGENT_GUIDE.md](docs/AGENT_GUIDE.md), [README.md](README.md), and [PRODUCT.md](PRODUCT.md) before changing the app.

## Current product

Iris Motion is a local Three.js/Gaussian splat viewer based on Spark. It provides a procedural orbit study, local PLY/SPLAT/KSPLAT/SPZ import, camera controls, rotation playback, and PNG export. It currently has no timeline animation editor or native desktop bundle.

The owner's design direction is black, white, and neutral gray, with light and dark themes and original Iris icons. Preserve scene colors independently of interface colors. Respect keyboard access and reduced-motion preferences. Do not restore violet accents or upstream promotional branding.

## Working rules

- Start with the user's current request and `git status --short`. Preserve existing uncommitted work. Keep edits in this repository unless the task includes a sibling project.
- The local frontend is in `app/`; its build config is `vite.local.config.ts`. `npm start` and `npm run preview` bind to `127.0.0.1:5180` only.
- Keep the tracked `dist/` renderer and its embedded WebAssembly. The viewer imports that renderer through the `iris-motion` package export. Its output goes into `local-dist/`. Ordinary frontend work does not require rebuilding the Rust renderer.
- `src/` and `rust/` contain upstream renderer sources. Upstream examples and website scripts are reference/development material, outside the local viewer workflow. Do not run the inherited `clean` script as routine cleanup: it removes the renderer and dependencies.
- Normal use needs no internet. Keep the app's CSP, local file handling, and no-external-request behavior. Do not add CDN scripts/fonts, remote samples, telemetry, accounts, remote uploads, or public deployment.
- Preserve the 512 MB input limit, useful error states, previous scene on failed loading, async load cancellation checks, and disposal of replaced GPU resources.
- There is no app MCP/control server. Use local browser automation and the existing Playwright tests to inspect the viewer; do not invent server commands or register agent integrations.
- Keep `LICENSE`, `THIRD-PARTY-NOTICES.txt`, and bundled copies in `app/public/`. Original Spark/World Labs and dependency credits must remain accurate. New assets must be original or have a documented redistributable licence; never reuse removed publisher logos.
- Keep project instructions shared: edit this file and the agent guide, not a separate copy of rules in `CLAUDE.md`.
- Follow the requested task. Do not commit, push, publish, or change global Claude/Codex configuration automatically.

## Verification

Documentation-only work needs link/command checks and `git diff --check`, not a production build. For frontend changes, run `npm run typecheck:local`, `npm run build`, and `npm run test:local`. Inspect light/dark and compact-screen screenshots. The browser checks use installed Google Chrome; report missing prerequisites instead of claiming the tests passed.

Report changed files, checks actually run, and remaining limitations. The viewer build and tests do not prove that the upstream renderer/WASM source has been rebuilt or tested.
