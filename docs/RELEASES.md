# Version and build numbers

## Installed apps and installer storage

As of 2026-11-25, `/Applications/Polymath.app` contains egui 0.8.6 build 64
with shared header/tabs, Settings and presentation fixes, and `/Applications/Polymath GPUI.app` contains the GPUI
migration build. The earlier relocation of preview bundles on November 17
preserved their version numbers; the egui update on November 25 is a new release. The obsolete `../installers/Polymath.dmg` was removed on 2026-11-24 at the user’s request to reclaim storage. Keep one installed app per framework and remove
superseded development copies after the replacement has been verified.

## Versioning

Polymath uses `0.minor.patch` for local releases. The patch number runs from 0 through 9. After `0.n.9`, increment the middle number and reset the patch to 0: `0.5.9 → 0.6.0` and `0.6.9 → 0.7.0`. Each later build increments the patch again. Do not issue `0.n.10`.

Build numbers increase by one for each packaged release, independent of the display version. Keep the version in `Cargo.toml`, `Cargo.lock`, `packaging/plist.py`, and `README.md` aligned; keep `CFBundleVersion` in `packaging/plist.py` increasing. Record the installed version, build number, signed-app checks, and DMG hash in [Validation](VALIDATION.md).

For ordinary edits, use `./packaging/verify.sh quick`. It checks formatting and compiles incrementally with the shared Cargo cache. Use `./packaging/verify.sh test tests::full_test_name` for one exact app test; this avoids compiling unrelated integration suites. Use `./packaging/verify.sh visual` for a debug build and native UI smoke checks. Run `./packaging/verify.sh release` only for a release candidate; it builds the optimized app, signs a separate candidate, runs native and background checks, and verifies a candidate DMG. It never installs over `/Applications/Polymath.app`. Keep the Cargo cache between routine edits; `cargo clean` makes the next build start from scratch and is reserved for disk-pressure cleanup.

Version `0.6.10` build 48 was already installed before this rule was corrected. Its historical validation entry keeps that actual label. Versions `0.7.1` through `0.7.9` use builds 49 through 57, respectively.

Version `0.8.0` uses build 58 and adds isolated trained-voice model packs.

Version `0.8.1` uses build 59 and registers trained packs as standard Qwen profiles, preserving compatibility with the bundled engine API. Its native speech supervisor also prevents orphaned runtimes when the app quits during engine startup.

Version `0.8.2` uses build 60 and synchronizes Dock/Finder reopening with the renderer, wakes speech playback on completion, ignores duplicate active passage requests, and adds a floating read-aloud panel with measured waveform, preparation state and Stop.

Version `0.8.3` uses build 61 and adds an optional native Pocket voice for Reader and global read-aloud. Audio streams into a bounded native playback queue at 0.85× pace; Stop and owner exit terminate and reap its on-demand model process. The private voice embedding and gated weights remain outside the app bundle.

Version `0.8.4` uses build 62 and renames the optional Pocket voice to Raphael (Pocket Fast). Existing saved Pocket selections migrate automatically; built-in macOS Samantha is unchanged.

Version `0.8.5` uses build 63 and makes EPUB prose fill the reading pane with
small margins. Zoom reflows text within the pane; covers retain their fitted
layout. Mouse-wheel, trackpad and keyboard scrolling share the reading area.

Version `0.8.6` uses build 64 and fits one centered slide in Reader's presentation
fullscreen. It hides annotation tools and restores the reading layout and zoom
on exit. The separate Slides editor's Present action remains available. Settings gains a compact responsive modal, theme previews, keyboard-safe dismissal and reading controls ahead of the expandable custom-voice form. The shared header and opened-file tabs now use consistent spacing and controls across all desktop workspaces; Reader groups presentation/editing actions and puts file utilities beside its tabs. File tabs use a tinted active state, fixed Open action, overflow arrows and an all-files menu shared with the document editors.

## Migration candidate

The migration checkout targets `0.8.8`, macOS build `66` and Android version code `66`. These identify the candidate, not an installed release. Preserve the installed `0.8.6` record until candidate validation and installation are complete. See [migration packaging](MIGRATION_PACKAGING.md).

The candidate selects the locally built Voicebox 0.7.0 runtime from source pin
`a24f8ad99e024c6668bd74a536d5f5a97ed301a0`. Offline runtime checks passed for
profile metadata, synthetic sample preprocessing and chaptered audiobook exports;
no TTS weights were downloaded. The shared installer directory preserves the
runtime hash, dependency freeze and license inventory. This does not establish
installation or full application release validation.
