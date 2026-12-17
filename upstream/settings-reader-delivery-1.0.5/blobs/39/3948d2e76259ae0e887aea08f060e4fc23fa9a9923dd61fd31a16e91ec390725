# Isolated upstream crate tests

`packaging/test-upstream-crate.py` generates disposable manifests/lockfiles under the host's `artifacts/upstream-tests`. It symlinks the original source, test and asset directories, resolves inherited dependencies to their original paths, and uses the host's offline dependency patches and target cache. Production engine manifests and lockfiles are not changed.

An ordinary library can have a test dependency that refers back to that library, for example `deckcraft-pptx` → dev dependency `deckcraft-engine` → original `deckcraft-pptx`. The generated shadow and original then have different paths but the same name/version; Cargo cannot encode both unambiguously in a lockfile. For this case the helper changes only the shadow's version to a `polymath-tests` prerelease and selects it explicitly with `-p name@version`. Its library, unit tests, integration tests, examples, benches and feature definitions remain enabled exactly as declared or discovered. It does not convert an ordinary library to a library-free wrapper.

The detection follows path dependencies, including build and platform tables. It includes dev-dependencies only at the selected test root, since Cargo does not enable dependency packages' dev-dependencies. Direct self dev-dependencies remain redirected to the shadow, including their test-only features. Optional/platform edges are examined conservatively; this may identify a back edge even when a particular feature/target does not enable it. Registry/Git graphs are not fetched or recursively inspected by this source-only detection; offline metadata remains the authority for resolution.

Existing custom framework integration harnesses retain their separate behavior: the generated package is library-free and depends on the original library, preserving its type identity and the package name used by test registrations. The ordinary cyclic-library case instead retains two library package identities. Public types declared independently in those two library instances are distinct Rust types; shared dependencies such as the Slides model remain their original package identity. Tests exchanging a library-owned type across that boundary could still require a separately reviewed harness design. A passing metadata check proves resolution and target discovery, not compilation or behavioral success. `CARGO_PKG_VERSION` in the shadow reports its test-only version; version-sensitive tests must account for that explicitly. No production version, source dependency or test assertion is rewritten.

Repeated preparation preserves unchanged manifest contents/mtime and reuses the resolved disposable lock while its seed hash is unchanged. Ordinary libraries continue to seed from the host lock; custom framework harnesses continue to seed from their workspace lock. `CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`, default `RUST_MIN_STACK=16777216`, default `RUST_TEST_THREADS=1`, and the shared target directory remain in effect.

From the staged host, metadata-only checks (no compilation):

```sh
python3 packaging/test-upstream-crate.py ../slides/crates/pptx --metadata-only
python3 packaging/test-upstream-crate.py ../slides/crates/media --metadata-only
python3 packaging/test-upstream-crate.py ../lightcraft/crates/raw --metadata-only
```

December preflight: all 15 planned crates resolve offline. The PPTX shadow retains its library/unit target and four integration targets; Slides media retains its library and integration target; Images raw retains all eight discovered targets (library, three integration tests and four examples). Synthetic checks cover a real dependency back edge, ignored dependency-only dev edges, direct self dev-dependencies, platform build edges, and SemVer prerelease/build suffixes. Repeated preparation of all three crates preserves manifest/lock/seed bytes and mtimes. The previous twelve prepared package versions remain unchanged. Detailed receipts live in staged `_review/engine-test-metadata/`; the original failed PPTX metadata log is retained separately from the successful versioned run.

No engine compilation or test execution is claimed by this preflight.

## 16 December: explicit GPX engine mode

The added `images-gpx-tracklog-engine` case initially ran **zero tests**: offline
resolution of the selected engine root included its unused optional
`lightcraft-segment` dependency, which requires uncached Candle `=0.11.1`.
The five GPX UI tests had passed with that engine as a dependency. The earlier
15-crate preflight above did not include this additional engine-root case.

The staged helper now offers `--exclude-unselected-images-sam` for this one
case. It accepts only the actual sibling `lightcraft/crates/engine` and the exact
arguments `--no-default-features --lib tests::tracklog::`. It rejects feature
requests, `--all-features`, other test filters and other crates. It validates the
known SAM/default declarations and rejects explicit SAM/segment activation in
normal, dev, build and platform dependency tables, including renamed segment
dependencies. A changed host engine feature configuration also requires review.

Only this generated root manifest omits the optional `lightcraft-segment` edge
and keeps an empty, unselected `sam` feature for Rust cfg checking. Its separate
`artifacts/upstream-tests/lightcraft-engine-gpx-without-sam` directory avoids
changing the ordinary engine test workspace. All other resolved manifest values
remain unchanged. The original manifest, feature definitions, dependency
versions, sources, lockfile and all five `tests::tracklog::` assertions remain
intact; the source and tests are symlinked as usual. No ML dependency is fetched,
downgraded or enabled by this mode. Generated `test-isolation.json` records the
original manifest/test-source hashes and the coverage limitation.

From the staged host, with the serial build slot available:

```sh
python3 tests/upstream_full_suite.py images-gpx-tracklog-engine
```

The equivalent explicit helper invocation is:

```sh
python3 packaging/test-upstream-crate.py ../lightcraft/crates/engine \
  --exclude-unselected-images-sam -- \
  --no-default-features --lib tests::tracklog::
```

Source checks confirm the two intended manifest changes, 25 rejected dependency
activation cases and five rejected out-of-policy argument sets. Frozen review
records are `_review/gpx-sam-test-shadow-source-check.json` and its `-v2.json`
follow-up in the full-target staging root. **The scoped GPX engine run now passes
all five unchanged upstream tests**, as recorded with names and hashes in the
[verified engine receipt](../testing/full-upstream-engine-acceptance.json). This is neither a test waiver nor SAM/ML acceptance;
the separate owned native GPX route still requires candidate execution.
The helper and runner changes are staged; their live-source promotion is a
separate reviewed step.

## SAM baseline applicability

This exception is based on the actual incoming comparison, not merely the
current host feature selection. The source base is
`5973d956dfbb44ed96b83e53edcc04733f3f1ceb`; the frozen Images target is
`8727e7f383e1c7ee51debc44be0cdf31654852b8`.

At both revisions, `crates/engine/Cargo.toml` has optional `lightcraft-segment`
and `sam = ["dep:lightcraft-segment", "lightcraft-gpu/sam"]`; workspace Candle
core/nn already require `=0.11.1`. Standalone `apps/lightcraft/Cargo.toml` already
requests `lightcraft-engine` with `features = ["sam"]`, independently of its
`default = ["denoise"]` declaration. Those declarations are unchanged.
The complete `crates/segment` tree is identical, Git object
`0f53ff4f7209cfd175e8c92ece6af1dedde92c9e`; the GPU SAM implementation and shader
paths also have no base-to-target diff. Base `panels/masking.rs` already contains
Object, Describe, Subject and the model-setup flow.

Incoming SAM-adjacent changes remain included: model-dialog/masking controls use
the new framework widgets, the cancellation test owns bounded local mirror
sockets, and unavailable backends now hide the Object and Describe tiles through
`Segmenter::AVAILABLE`; Subject remains a separate tile. These are real incoming
changes, but SAM itself and the standalone/host feature difference predate this
migration. The GPX isolation policy neither removes nor certifies those features.
No SAM inference, model-download behavior or standalone SAM-enabled build is
claimed as validated here.
