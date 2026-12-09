# Build storage on this Mac

Last updated: 10 December 2026.

## Current layout: internal Mac storage

At the owner's request, development now uses this Mac's internal disk. The shared
Cargo target remains `../../reader/target` from the combined checkout, which is:

```text
/Users/nikhilkaushik/Projects/polymath/reader/target
```

It is now a real local directory. Only the disconnected SSD's dangling symlink
was removed; no SSD files were deleted or copied. This starts a fresh cache, so
the first validation rebuilds dependencies. Source code, documents, installed
applications and global Cargo settings were not moved or changed.

The combined checkout's `.cargo/config.toml` sets one build job and disables
extra debug symbols and incremental copies for development/test profiles. Reuse
this single cache for checks, tests and the native debug candidate. Avoid a
second release or Android cache until that build is needed. Keep at least 10 GiB
free during routine development; stop before starting another large build if
there is insufficient room. Delete only identified obsolete generated outputs.

From the combined checkout:

```sh
python3 packaging/build-path.py
df -h .
du -sh ../../reader/target
./packaging/verify.sh quick
```

Keep `CARGO_BUILD_JOBS=1` and run one Cargo process at a time. Keep the shared cache
between routine edits; do not run `cargo clean` or change cache paths while a
build, test, or candidate app is using it. Verification, Android and Windows
scripts propagate cache-location failures before invoking Cargo.

## Latest validation cleanup

The four-tool PDF validation used one local cache. Completed standalone test
executables and superseded debug candidates were removed after their hashes and
results were recorded. During final verification, free space briefly fell to
about 3.7 GiB; macOS was also using about 6 GiB of swap. No further builds were
started at that point.

A dependency-graph review then removed 1,151 test-only `.rlib`/`.rmeta` files
(3,988,573,844 logical bytes, about 3.7 GiB). These were reachable from completed
Reader tests but absent from every retained combined-app build/check graph;
all native dependency references resolved before deletion. The current candidate
and native dependency cache were preserved. Free space returned to about 9.5 GiB.
Future Reader test runs must rebuild those test variants. The local deletion plan
and its hash are recorded in the [PDF test receipt](testing/pdf-tools-batch-tests.json).
No SSD files, installed applications, documents or source files were removed.

## Previous SSD cache: retained, inactive

The disconnected SSD still contains:

```text
/Volumes/Nik's SSD/poly/Polymath Build Cache/PolymathBuildCache.sparsebundle
```

This is a growable APFS image on the ExFAT SSD, with a 100 GiB ceiling, not
preallocated usage. It previously held Rust build artifacts and Android native
build cache; its last measured usage was about 21 GiB. Migration receipts are
stored beside the cache as `migration-receipt.json` and
`debug-migration-receipt.json`. Its contents have not been inspected while the SSD
is disconnected. It is not needed for current builds or installed applications.

Do not automatically mount, merge, delete or switch back to that cache. If the
owner later asks to use it, first stop all cache users and review which cache
should remain authoritative. Do not keep two active build directories by accident.
