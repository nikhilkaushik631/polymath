# Reconstruct the migration sources

For the accepted full-target delivery, follow [the active-source workflow](../packaging/active-upstream.md). Its selector redirects normal verification to the complete verified snapshot, including its host. The recipe below describes the historical sibling bundle and requires explicit `--legacy`.

This branch contains the current combined egui app and Android integration. `manifest.json` pins 13 sibling engine/framework checkouts; `patches/` preserves tracked integration changes and `overlays/` preserves added source and licensed assets. Every reconstructed tree and changed file has a checksum. Upstream history, build outputs, private documents and voice/model binaries are not copied here.

Use a separate workspace from the `egui-gpui-baseline` branch. From a fresh `main` clone named `polymath`, with Python 3.11+ and Git:

```sh
python3 packaging/bootstrap-upstreams.py --legacy
export CARGO_TARGET_DIR="$(cd .. && pwd)/reader/target"
export CARGO_BUILD_JOBS=1
```

Bootstrap fetches the pinned public repositories into sibling directories, applies the verified local changes, and leaves them unstaged. It refuses existing destinations rather than replacing local work. `--repo reader` selects one checkout; `--root /path/to/workspace` changes the sibling parent (the host must reside there for relative Cargo paths). No builds or model downloads run. Cargo's checked-in cache path reflects the original nested migration layout; keep the explicit `CARGO_TARGET_DIR` above when using a new layout. Read `docs/PLATFORM_BUILDS.md` before building.

To verify an already reconstructed workspace offline:

```sh
python3 packaging/bootstrap-upstreams.py --legacy --verify-only
```

For the original local non-Git `framework/winit` copy, also pass `--winit-objects /path/to/pinned/winit/git/checkout`; the manifest records its exact upstream commit and Android integration changes. Verification uses disposable Git indexes/object stores and does not alter sibling sources.

Android Raphael assets remain **private owner-provisioned inputs**. The owner must supply the approved model, tokenizer and saved voice using `POLYMATH_RAPHAEL_MODEL`, `POLYMATH_RAPHAEL_TOKENIZER` and `POLYMATH_RAPHAEL_VOICE`, then run `python3 packaging/android-voice-assets.py`. That script verifies the approved hashes and stages ignored assets. Public source alone cannot produce the private Raphael APK. The macOS DMG likewise requires the documented speech/Pocket/Voicebox runtime inputs and notices; see `runtime/README.md` for the pinned lean Voicebox dependency freeze. No keys, private embeddings or installer executables are published.

Maintainers can refresh a frozen migration source snapshot with `python3 upstream/snapshot-upstreams.py --variant migration --winit-objects /path/to/pinned/winit/git/checkout`. This changes only generated bundle files; review `verification.json` and the new manifest before committing. The baseline branch has its own engine pins and source bundle; its GPUI app is not claimed compatible with these migrated engines.
