# Durable full-target candidate export

`export-upstream-stage.py` captures source from `artifacts/full-upstream` into a new,
reviewable bundle. It does not run Cargo, fetch, reset, commit, or change live/staged
source. Wait until all staged edits have settled before exporting.

```sh
python3 packaging/export-upstream-stage.py self-test
python3 packaging/export-upstream-stage.py export \
  --host-revision fa2ebd47a5a7d45cfb171f3b95da6e78b8c7d17f \
  --winit-objects artifacts/full-upstream/_review/winit-source.git
```

Default output: `upstream/december-candidate/`. An existing output is refused;
choose a new `--bundle` path for another snapshot. The real export must be run
explicitly after reconciliation is complete. Copy this exporter and this guide
into the staged host first if they should also appear in the reconstructed host.

Target selection merges `manifest.json` with `_review/speech-targets.manifest.json`
(or the same supplemental filename at stage root). Duplicate identical pins are
accepted; conflicting pins or an unpinned staged Voicebox/speech-engine tree fail.
Speech model weights and Core ML model containers are excluded, while conversion
scripts, download scripts, licenses and model documentation remain source inputs.
The exporter does not execute any model download or runtime setup script.

The bundle contains:

- Compact full-index patches against each exact frozen engine/framework commit.
- Added-file blobs addressed by SHA-256, with hashes, sizes and executable/symlink
  modes recorded in `manifest.json`.
- The host patch against its **committed** revision, including all staged host
  edits and additions. No matching dirty live host checkout is required.
- Baseline and result Git tree hashes and canonical source-inventory SHA-256
  hashes. `manifest.sha256` detects accidental manifest changes. These checksums
  provide integrity checks, not signatures or independent authenticity.

Only an isolated temporary Git index/object store is written. The exporter uses
existing Git objects through alternates, batches index changes and blob reads,
and creates no full comparison worktrees. It verifies every patch and resulting
tree before publishing the bundle and checks source drift again across all repos.
The manifest contains relative repository locations and exact object hashes;
there are no machine-specific absolute paths or generation timestamps in it.

Build outputs, caches, model weights and local client settings are omitted.
Source directories named `build` remain eligible because upstream uses them for
Rust build helpers. Licenses, attribution and source assets remain included.
Changed files over 32 MiB or matching credential signatures stop export for
review. This limited scan is not a security audit.

Signing identity files (`.p12`, `.pfx`, `.jks`, `.keystore`) remain excluded,
except seven exact **public synthetic Reader fixtures** under
`crates/sign/tests/data/`: `chain-legacy.p12`, `chain.p12`, `ec-legacy.p12`,
`ec-p256.p12`, `ec-p384.p12`, `rsa-aes.p12`, and `rsa-legacy.p12`. Their frozen
Reader commit is `52ba155a1f29d9b241c1edd4cbdd86ec287a7c6e`. That directory's
upstream README identifies them as throw-away OpenSSL test keys/certificates
that protect nothing, all with password `test`. Signing unit/integration tests
require them, including compile-time `include_bytes!` references.

The exporter pins each exact relative path, Git blob ID, SHA-256 and regular
nonexecutable mode. Different bytes, executable modes and symlinks at these
paths fail; no arbitrary signing identity is admitted. Verification also checks
the reconstructed Git entries, and requires all seven files for the frozen
Reader target. The following source-only regression reads only those exact
public Git objects, reconstructs them in a temporary fixture repository, and
checks that unrelated identity files/credential markers remain excluded or
rejected. It does not inspect local private signing identities or run Cargo:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 packaging/test-export-signing-fixtures.py \
  --reader-objects ../reader
```

## Verify and reconstruct offline

Keep Git repositories containing all manifest revisions available under a sibling
layout. The `--objects-root` directory contains `polymath`, `writer`, `sheets`,
`reader`, `slides`, `lightcraft`, `voicebox`, `speech-engine` and `framework/…`. Winit can be its separate bare
repository; no network is used and missing objects cause an error.

```sh
python3 packaging/export-upstream-stage.py verify \
  --bundle upstream/december-candidate \
  --objects-root .. \
  --winit-objects artifacts/full-upstream/_review/winit-source.git

python3 packaging/export-upstream-stage.py reconstruct \
  --bundle upstream/december-candidate \
  --objects-root .. \
  --winit-objects artifacts/full-upstream/_review/winit-source.git \
  --destination /path/to/new-candidate-layout
```

Reconstruction refuses an existing destination. It verifies patches in isolated
indexes, extracts exact pinned `git archive` trees (disabling export-ignore and
export-subst transformations), applies the patches and added blobs, and verifies
the resulting file inventory and modes. A failure leaves a partial **new** output
for diagnosis; live repositories and the source stage remain unchanged. Git
submodules are rejected rather than silently omitted.

Reconstruction needs host commit `fa2ebd47…` plus the exported patch/blobs, **not**
that commit plus today's uncommitted files. If `--host-revision` is omitted,
export resolves the object's repository `HEAD` and records the resulting exact
commit. Every changed source file is represented regardless of whether it was
committed, staged, or untracked in the live host.

The snapshot preserves source bytes exactly. The current staged host's
`.cargo/config.toml` includes machine-local cache/catalog paths, so a relocated
build should override those without modifying the verified snapshot:

```sh
CARGO_TARGET_DIR=/path/to/shared-cache \
CRAFT_I18N_DIR=/path/to/new-candidate-layout/framework/craft-i18n \
CARGO_BUILD_JOBS=1 cargo check --manifest-path /path/to/new-candidate-layout/polymath/Cargo.toml
```

No build acceptance, runtime validation, release or installation is implied by
successful source export/reconstruction.

The exporter now records validated, credential-free HTTPS origins alongside exact
commit pins. After acceptance, [active-source delivery](active-upstream.md) selects
the bundle and verifies the complete reconstructed layout before dispatching
builds. Export itself does not create `upstream/active.json` or activate a bundle.
