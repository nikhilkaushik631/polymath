# Reconstruct the egui/GPUI baseline sources

This branch preserves the original egui app and `gpui-app/` before the full upstream migration. Its eight sibling engine pins and integration changes are in `manifest.json`, `patches/` and `overlays/`. Use a separate workspace from `main`: the baseline GPUI integration is not claimed compatible with the migrated engines.

From a fresh `egui-gpui-baseline` clone named `polymath`, with Python 3.11+ and Git:

```sh
python3 packaging/bootstrap-upstreams.py
export CARGO_TARGET_DIR="$(cd .. && pwd)/reader/target"
export CARGO_BUILD_JOBS=1
```

Bootstrap fetches exact public upstream revisions into sibling directories, applies verified source patches/additions and leaves changes unstaged. It refuses existing destinations, never overwrites local work, and runs no builds or model downloads. Use `--repo reader` to select one checkout. Framework dependencies for this baseline remain pinned by the committed Cargo manifests/lockfiles; no modifications from local Cargo caches are required. Build instructions and toolchain requirements remain in the branch documentation.

```sh
python3 packaging/bootstrap-upstreams.py --verify-only
```

This verifies patch application against pinned local Git objects plus all recorded changed-file hashes without network or source mutations. `verification.json` records the source snapshot validation. Build caches, runtime executables, installer images, recordings, user documents, models and private voice assets are excluded. Packaged speech/voice features still require their separately documented local runtime inputs; this is source reconstruction, not a complete installer archive.

Maintainers may refresh a frozen baseline snapshot with `python3 upstream/snapshot-upstreams.py --variant egui-gpui-baseline`. Review its generated manifest, patches and overlays before committing. The separate `main` branch carries the current Android/migrated implementation and its own source reconstruction bundle.
