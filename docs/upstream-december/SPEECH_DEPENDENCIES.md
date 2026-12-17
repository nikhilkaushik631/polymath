# Voicebox 0.7.1 dependency readiness

The exact frozen target and reviewed source adapters now pass `voicebox-build.sh --check`. The isolated dependency environment was prepared and verified, then retired after the frozen runtime passed acceptance; the exact 0.7.1 candidate passes frozen imports, isolated API/export smoke and real installed-model LuxTTS/Qwen0.6B generation/cancellation. No model files were downloaded. See `SPEECH_RUNTIME_VALIDATION.json` for hashes, measurements and remaining coverage limits. Existing installed runtime, user models and Raphael/Pocket remain unchanged.

The reviewed 232-distribution freeze is at staged host `packaging/voicebox-locks/052924ef494a5d22ac94c4a8c8b8a317c84ec7c6/requirements.freeze.txt` (SHA-256 `d3b0d38a936f422c7fa44060dcba8b59979c3d804a6f2748999d7c09882274ce`), with an adjacent exact-source/profile/requirements/build-constraints review receipt. It advances the previous proven lean freeze with only:

- Pillow 12.3.0 → 13.0.0, as required by target commit `2100e83`. The [official release](https://pypi.org/project/pillow/13.0.0/) and [release notes](https://pillow.readthedocs.io/en/stable/releasenotes/13.0.0.html) confirm its October 16, 2026 release and Python 3.12 support. No fabricated version or lowered source requirement.
- pip 25.0.1 → 26.0, for supported `PIP_BUILD_CONSTRAINT` handling.
- sounddevice 0.5.3, required exactly by mlx-audio 0.4.1.
- sentencepiece 0.2.3, required by mlx-lm 0.31.1. It has a compatible Apple Silicon CPython 3.12 wheel.

Every PyPI pin was inspected through version-specific official JSON, including Python requirements, compatible wheel names/sizes/digests and dependency metadata. The custom Piper 1.5.9 wheel is confirmed through its official GitHub release and downloaded SHA-256 (`16d3fb23cdd8712956b75e639fdaf9314177a690fb1049e082e092c30afb4b07`), rather than treating its expected PyPI 404 as absence. LinaCodec and LuxTTS remain pinned to their original exact Git commits; their source dependency/build manifests and full Git tree sizes were read. No branch head replaces those pins.

`packaging/voicebox-locks/052924ef494a5d22ac94c4a8c8b8a317c84ec7c6/` carries the portable metadata inventory and transitive audit with hashes verified by the review receipt. Raw version-specific JSON, central-directory measurements and downloaded inspection wheels/source archives remain optional review artifacts; they are not needed by a source export. Metadata audit reports no unresolved missing dependencies. The remaining exceptions are intentional and individually recorded in the review receipt:

| Package | Declared requirement | Retained override and evidence |
| --- | --- | --- |
| mlx-audio 0.4.1 | transformers ≥5; huggingface_hub ≥1 | Existing engine pin retains transformers 4.57.3 / huggingface_hub 0.36.2. Frozen target explicitly installs MLX packages with `--no-deps` and documents the transformers 4.57 compatibility path; cached-model and transformer adapters remain. Frozen imports and installed-model LuxTTS/Qwen0.6B inference now pass; other retained engines have no weight-based acceptance yet. |
| mlx-lm 0.31.1 | transformers ≥5 | Same existing exact engine pin, retained conversion imports and target compatibility path. |
| OmniVoice 0.2.1 | transformers ≥5.3 | Target explicitly vendors the needed Higgs Audio V2 tokenizer model and installs OmniVoice with `--no-deps`; existing `transformers5_compat` retained. |
| OmniVoice/Qwen demos and training | gradio, tensorboardX, webdataset | Wheel source inspection places these in demo, dataset, training and preparation modules. Those modules/distributions are excluded; selected inference imports remain. |

These are compatibility decisions, not proof of an ordinarily resolver-clean environment. A blanket `pip check` would still report the deliberate engine overrides. Import/inference acceptance now establishes the tested paths recorded in `SPEECH_RUNTIME_VALIDATION.json`; untested engines and host/migration acceptance remain explicit limits.

`packaging/voicebox-build-constraints.txt` freezes isolated build tooling: setuptools 80.10.2, wheel 0.45.1, uv-build 0.9.30, Cython 3.1.2, CMake 3.31.6, setuptools-scm 9.2.0, packaging 26.4 and NumPy 1.26.4. uv-build satisfies the two Git packages' explicit ≥0.9.6,<0.10 range. CMake stays on 3.31 for PyOpenJTalk's legacy CMake source. PyOpenJTalk compiled native C/C++ successfully in the authorized serial phase; all eight source/Git package wheels were prepared successfully. Package build scripts inspected here contain no ML model fetch. The recipe enforces offline model variables, separate empty model caches, one CMake job, no pip bytecode compilation, and an isolated build-temporary directory. Installing package distributions is separate from downloading model weights.

Measured compatible wheels expand to **1,752,002,947 bytes (1.632 GiB)**; compressed downloads total **501,524,712 bytes (478.3 MiB)**. Eight source/Git packages additionally require about 24.4 MB of source archives and 5.16 MB of Git target trees before build outputs. Pip/venv overhead and isolated native-build tooling are additional. Reserve approximately **3 GiB for dependency preparation** rather than treating compressed wheel sizes as the installed footprint. This exceeded the concurrent-install limit, so installation was performed only after the parent released the serial slot. The disk guard observed at least 12.012 GiB free throughout; its 10 GiB stop threshold did not trigger. Native runtime packaging needs further scratch beyond preparation; the existing recipe's conservative fresh/reuse disk preflight remains.

From the staged host directory, `--check` verifies preserved source/freeze inputs without preparing an environment. `--prepare` recreates the now-retired build environment and may require dependency downloads:

```sh
./packaging/voicebox-build.sh --check
./packaging/voicebox-build.sh --prepare
```

`--prepare` completed successfully on 2026-12-16: it verifies source/freeze/review, creates only staged `voicebox/backend/venv`, installs the reviewed exact pins, runs profile/source/attestation checks, and records `dependencies-prepared-runtime-not-built`. It does not invoke PyInstaller. That build environment has since been retired; after a future `--prepare`, the default recipe can reuse the newly verified environment:

```sh
./packaging/voicebox-build.sh
```

The default recipe performs PyInstaller and frozen import checks, still leaves the candidate `built-not-promoted`, and explicitly marks `runtime_verified=false`. Real isolated API/generation/cancellation/RSS checks against installed LuxTTS and Qwen0.6B now pass; the recorded synthetic old-to-new metadata migration also passed. Bundle promotion and host integration remain separate acceptance work. Do not launch either preparation or packaging while the parent's Cargo queue is active.

Source checks after preparation: six attestation/freeze/portable-export tests, five embedded policy/schema/metadata tests and all nine packaging profile checks pass, including the installed-library source audit. The profile schema now accepts Slovene `sl` consistently with OmniVoice and GenerationRequest; its focused regression rejects unsupported language codes. The native UI already gates language choices against both endpoint capabilities and schema. Source attestation was regenerated after this adapter fix.

The source-export regression copies only `packaging/voicebox*` sources and lock inputs into a temporary host with no `artifacts` directory, then verifies `--check` succeeds and creates no artifacts. Durable lock/evidence inputs total about 417 KiB. The legacy Git+patch mode continues to read its historical artifact freeze location; target mode defaults to packaging sources. Outputs and attempt receipts remain under artifacts.

The successful preparation receipt is `artifacts/voicebox-build/052924ef494a5d22ac94c4a8c8b8a317c84ec7c6/polymath-lean/attempts/20261216T125211.295630Z-e0a3b6e3/receipt.json`. It records `dependencies-prepared-runtime-not-built`, exact environment reuse, and no installer command on the final verification run. The initial installation succeeded but its receipt remained failed because the reviewed freeze had the same 232 pins in a different order than pip emitted. The corrected immutable input uses pip's canonical ordering; actual distribution names/versions and both Git direct URLs/commit IDs were independently verified before reusing the environment. No network reinstall was needed. That original failed attempt remains preserved.

PyInstaller work files now go under the attempt's `build-cache/pyinstaller-work`, outside the Voicebox source tree; the explicit spec is an input, not a generated source file. Runtime acceptance commands are in `SPEECH_ACCEPTANCE.md`.

The completed candidate build attempt is `20261216T130349.482235Z-a3485140`; its receipt and original build log remain intact after authorized removal of its regenerable cache/temp directories. The exact lock/review inputs, candidate binary and dependency notices remain; the disposable build venv was subsequently removed as recorded below. No native build or inference overlaps the parent Cargo queue.

The completed `voicebox/backend/venv` was retired on 2026-12-16 after fresh
identity, process and open-handle checks: **66,639 regular files and three
symlinks**, unlinked without following them, accounted for **2,435,342,336
allocated bytes (2.268 GiB)**. The frozen onefile executable does not use this
build environment; bundling copies the explicit retained runtime and exported
notices. Its SHA-256 remains
`0973eb032fa641232b21935992eec5985a3311c9d5ce686ac31eb8e68c711035`.
The shipping staged/reconstructed freeze still matches the hash above; all
source/pins, the 232-distribution/421-file notice collection, build/runtime
receipts, base Python, user models and voice data are retained.
See the [compact retirement receipt](../testing/voicebox-build-environment-retirement.json).
A future runtime rebuild must recreate the Python 3.12 environment from the
preserved pinned recipe and may need package/source access. No complete offline
wheelhouse or byte-identical rebuilt executable is claimed. Final bundle and
installed-app acceptance remain separate gates.
