# Build the accepted full-source snapshot

`upstream/active.json` selects an accepted source bundle. It is a small tracked
receipt, created only after source and runtime acceptance. No selector is created
by bootstrap, verification, export, or these instructions. Until activation,
`bootstrap-upstreams.py` requires an explicit `--legacy` for the old sibling
manifest; ordinary verification of a checkout without a selector is unchanged.

The selector's schema is:

```json
{
  "schema": 1,
  "bundle": "upstream/december-candidate",
  "manifest_sha256": "<64 lowercase hexadecimal characters from manifest.sha256>"
}
```

The bundle path is relative to the delivery host. The SHA-256 must match the
actual manifest, not just its checksum sidecar. The complete delivery currently
contains **12 repositories: the host plus 11 engine/framework targets**. Motion
remains separate. Every repository has an exact Git commit, a credential-free
HTTPS origin, reviewed patches/blobs, and a full source inventory including Git
executable and symlink modes. Checksums provide integrity, not signatures.

After activation, from the delivery checkout:

```sh
python3 packaging/bootstrap-upstreams.py
./packaging/verify.sh quick
```

The default source workspace is a new external sibling `../polymath-current/`,
containing its own `polymath/` host and the frozen siblings. Bootstrap refuses an
existing destination. Use `--root /path/to/new-layout` to choose another location
or `--verify-only --root /path/to/existing-layout` to verify a previous result.
Verification compares actual file contents, additions, deletions and modes with
the complete bundle inventory; a previous receipt alone is never sufficient.

When no offline object locations are provided, initial bootstrap fetches only
exact HTTPS Git pins into new bare stores under
`artifacts/source-objects/<manifest-sha>/`. It does not clone branch heads or
alter existing sibling checkouts. The host base comes from the owner's main
repository history; its reviewed patch supplies the full migrated host. Network
fetches happen only when objects are missing during bootstrap/dispatch.
`--verify-only` is offline and reports missing objects.

To reuse existing exact objects without fetching:

```sh
python3 packaging/bootstrap-upstreams.py \
  --objects-root .. \
  --winit-objects artifacts/full-upstream/_review/winit-source.git
```

The object root has `polymath`, `reader`, etc., and `framework/…`. A supplied
object location is read-only: missing revisions cause failure rather than fetches
into an owner's checkout. `--winit-objects` accepts an existing bare repository.

For local acceptance, reuse the already verified stage and shared cache instead
of materializing another source tree:

```sh
POLYMATH_SOURCE_WORKSPACE="$PWD/artifacts/full-upstream" \
POLYMATH_SOURCE_OBJECTS="$(cd .. && pwd)" \
POLYMATH_SOURCE_WINIT_OBJECTS="$PWD/artifacts/full-upstream/_review/winit-source.git" \
./packaging/verify.sh quick
```

This reuse still verifies all actual source inventories and patch/object results
before dispatch. Any source edit after export is a hard failure requiring a new
reviewed bundle; the helper never repairs or overwrites a workspace. The delivery
host's `build-path.py` resolves `CARGO_TARGET_DIR`, respecting an explicit override.
Dispatch also sets `CARGO_BUILD_JOBS=1`, the materialized `CRAFT_I18N_DIR`, and
`POLYMATH_SOURCE_SNAPSHOT`, `POLYMATH_SOURCE_OBJECTS`, and
`POLYMATH_SOURCE_WINIT_OBJECTS` for the candidate's independent source gate.
`POLYMATH_ACTIVE_DISPATCH` prevents recursive dispatch. The reconstructed host has
no active selector and runs its normal verification flow. Invalid selection,
missing objects or source drift never fall back to old siblings.

The historical 13-sibling recipe remains available only explicitly:

```sh
python3 packaging/bootstrap-upstreams.py --legacy --root /path/to/legacy-layout
python3 packaging/bootstrap-upstreams.py --legacy --verify-only --root /path/to/legacy-layout
```

Private client settings, model weights, documents and build outputs remain outside
the source export. No runtime setup, model download, installation or activation
is part of bootstrap. Maintainers can run the temporary source-only checks with
`python3 packaging/test-active-upstream.py` and
`python3 packaging/export-upstream-stage.py self-test`; neither invokes Cargo or
the network. See [the export guide](export-upstream-stage.md) and
[the source gate](verify-source.md) for the separate acceptance checks.

## Direct builds and release provenance

After activation, direct Cargo in the delivery checkout fails through its
standard-library build script: its sibling paths still describe the preserved
older checkout. Use `verify.sh` to dispatch to the accepted sources. Direct
bundle/DMG commands likewise refuse the activated delivery host. Gitless or
nested candidate packaging requires the snapshot and object-root environment;
it cannot quietly inherit the delivery checkout's Git identity.

The release flow records the source manifest, complete repository inventory IDs,
candidate Cargo version and SHA-256/size of the newly built executable immediately
after successful Cargo completion:

```sh
python3 packaging/source-provenance.py record \
  --binary "$CARGO_TARGET_DIR/release/polymath"
```

The helper runs the independent source gate before recording or verifying. A
replaced binary, changed source, or receipt for another snapshot fails packaging.
`bundle.sh` embeds `Contents/Resources/Polymath-source.json` before signing, then
writes an adjacent `.app.source.json` receipt with the signed executable hash.
`build-dmg.sh` requires that receipt and writes `.dmg.source.json` with the final
installer hash. Preserve these beside candidate release artifacts. Signing can
change Mach-O bytes, so pre-sign and post-sign hashes are distinct fields. These
are integrity records tied to the trusted build workflow, not independent proof
of compilation or a claim that the candidate is installed.

The source snapshot intentionally contains no model weights or prepared speech
runtimes. Before release, explicitly supply the reviewed runtime inputs; do not
rely on historical `../..` paths in a relocated host:

```sh
export POLYMATH_RUNTIME_ROOT=/path/to/reviewed/runtimes
export POLYMATH_SPEECH_CLI=/path/to/target-whisper-build/bin/whisper-cli
export POLYMATH_SPEECH_MODEL=/path/to/ggml-small-q5_1.bin
export POLYMATH_OCR_MODELS=/path/to/approved/reader-models
export POLYMATH_VOICEBOX_BINARY=/path/to/newly-validated/voicebox-server
export POLYMATH_VOICEBOX_LICENSES=/path/to/matching/voicebox-notices
export POLYMATH_VOICEBOX_SHA256=<reviewed-new-runtime-sha256>
./packaging/verify.sh release
```

Use the documented `speech-build.sh` and Voicebox preparation recipe against the
materialized exact targets, serially, before release. Existing model weights may
be referenced explicitly; never copy private client settings into the source
snapshot. Pocket and Tectonic can be selected with `POLYMATH_POCKET_BINARY` and
`POLYMATH_TECTONIC_RUNTIME`, or found under the explicitly supplied runtime root.
Explicit relative runtime overrides are resolved against the delivery host
before dispatch. A newly frozen Voicebox source does not prove an older packaged
Voicebox executable is acceptable: validate its new runtime and notices first.
The native Android Transfer helper also has a separately prepared libmtp cache
and system libusb dependency; a fresh source reconstruction does not contain its
built artifacts. No release or installed-version claim follows from source
reconstruction or receipt generation.

## Replacing a Mac installation

Before copying a verified candidate over `/Applications/Polymath.app`, run this from the delivery checkout:

```sh
python3 packaging/check-mac-upgrade.py
```

The default check is read-only. For a verified installation, use `python3 packaging/check-mac-upgrade.py --retire-standby`. This retires a single, detached, same-user legacy clipboard helper after checking its signed executable and identity twice. An attached helper, dictation process or open legacy main defers installation.

The check looks for processes using the executable files in an older app whose shortcuts helper lives directly under `Contents/MacOS`. It also checks rollback bundles left by the local delivery workflow. Exit 75 defers replacement until the user saves and chooses **Command+Q**, or **Quit Polymath** in the menu bar. Closing the old window with the red button parks its helper. Other nonzero exits mean the check could not complete.

Run the check again immediately before the swap. Keep the verified candidate available and the installed app in place while waiting. After replacement, repeat the check before reporting success. The nested helper introduced in build 93 has its own Launch Services identity and can follow the normal session-preserving update path. For a manual DMG upgrade from an older build, quit Polymath fully before dragging in the replacement.

Run `python3 packaging/test-mac-upgrade.py` on macOS to exercise legacy, rollback and nested helper cases with disposable native processes.

To verify Finder, the menu bar, and the Dock against a signed build, run the following in an interactive macOS session with recent apps visible in the Dock:

```sh
POLYMATH_TEST_APP=/Applications/Polymath.app python3 tests/release_reopen_smoke.py --dock
```

The check uses a disposable app copy with its own identity. It presses that copy’s Dock tile, checks that repeated opens keep one foreground window, and quits the fixture from its menu.
