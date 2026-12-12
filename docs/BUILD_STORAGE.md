# Build storage on this Mac

Last updated: 12 December 2026.

## Latest production SVG verification

A further idle-cache pass compressed **208 generated `.rlib`/`.rmeta` files**
without deleting entries or changing their bytes, modes or modification times.
Exact allocated savings were **652,075,008 bytes (622 MiB)**. Free space afterward
was **5,725,782,016 bytes (5.33 GiB)**; the larger observed free-space increase
includes changes in macOS swap and is not attributed to this compression.
The receipt is `artifacts/next-svg-tools/verification/cache-compression-result-production.json`.
A second pass compressed 18 completed test executables, preserving bytes and
valid signatures, saving 797,736,960 allocated bytes. Two subsequent idle generated
files saved another 77,582,336 bytes. Their compact [summary](testing/svg-workspaces-receipts/storage-summary.json) links the exact inventories.

The production SVG core, controller and small verification executables reuse the
shared target. No additional app bundle, DMG or APK was created. The app build started above 6 GiB but reached the 3 GiB running floor after
linking; its Cargo group was stopped. The signature-verified emitted executable
then passed all 1,298 runtime cases. Twenty-one enumerated, idle, completed test
executables were retired, reclaiming 629,374,976 allocated bytes; shared library
cache entries and the current SVG host test executable were kept. The final
runtime receipt recorded 4,892,282,880 free bytes (4.56 GiB). Full package and
root test linking require a new storage assessment; no interrupted build is
counted as successful. Installed apps, delivered packages,
source, documents, models and SSD contents are preserved.

## Earlier SVG verification: lossless cache compression

Two bounded compression passes preserved **991 distinct generated `.rlib`/`.rmeta`
files** in the shared Reader cache. They used verified `--hfsCompression --noclone`
copies, preserving exact content hashes, modes, modification times and cache
paths. Each enumerated file had no open handle before replacement. Both passes
stopped at their time limits; their completed compression operations passed.
**No cache entry was deleted.** Current sources, assets, models, candidate and
installed applications, delivered packages and SSD contents were preserved.

| Pass | Files | Measured allocated bytes saved | Free bytes afterward |
|---|---:|---:|---:|
| First | 592 | 1,101,422,592 | 6,119,174,144 |
| Second | 399 | 207,720,448 | 6,322,335,744 |
| Total | **991** | **1,309,143,040 (1.22 GiB)** | — |

The final recorded free space was **6,322,335,744 bytes (5.89 GiB)**. This remains
below both the **6 GiB heavy root-build starting threshold** and the **10 GiB
routine-development reserve**. It does not authorize another large build.
Recheck disk space and active cache users first; retain one compiler and the
3 GiB emergency running floor. These thresholds are guards, not hard quotas.

The observed free-space increase across the two passes was 1,299,496,960 bytes,
which differs from the exact allocated savings because macOS swap and other
filesystem activity also affect free space. Do not add the historical savings
below to a claim about current free space.

The [compact summary receipt](testing/svg-cache-compression-summary.json) records
both source-receipt and inventory hashes, recomputed savings, distinct-file count
and thresholds. Full inventories remain in
`artifacts/next-svg-tools/verification/cache-compression-result.json` and
`artifacts/next-svg-tools/verification/cache-compression-result-second.json`;
they are not duplicated in documentation. This is storage-preservation evidence,
not a successful build or test receipt.

## Historical request-tool validation

The HTTP workspace test link reached the 3 GiB emergency reserve and its owned
Cargo process group was stopped. The linker still completed a valid test
executable; signature and test-list checks passed. Focused checks use that exact
binary directly, avoiding another link. This is not a successful Cargo build
receipt. Disk measurements can continue falling briefly while a stopped process
releases resources, so the emergency threshold is not a hard filesystem quota.

Two obsolete 278-tool debug app copies were then retired after exact hash, owner,
inode and open-file checks. This recovered about **2.04 GiB** at measurement;
free space rose from 3,474,526,208 to 5,660,270,592 bytes. The signed 0.9.3
candidate, new test executable, shared dependencies, installed apps, delivered
DMG/APK and models were preserved. The receipt is
`artifacts/next-request-workspace/host-prototype/verification/old-debug-app-retirement.json`.
Do not recreate or delete these old copies based on the historical inventories
below. Recheck space before each new build; current validation runs retain a
3 GiB emergency guard and use one compiler at a time.

A second link also reached that reserve as macOS swap grew; its complete test
binary was verified and exercised directly. Rather than infer that older
dependency variants were unused, 128 generated `.rlib`/`.rmeta` files received
transparent APFS compression. Exact bytes, modes and modification times were
verified before replacement; no cache entry was removed. Allocated savings were
**1,476,382,720 bytes (1.38 GiB)**, leaving 4,984,041,472 bytes free at that
measurement. See
`artifacts/next-request-workspace/host-prototype/verification/enumerated-cache-compression.json`.

## Current layout: internal Mac storage

At the owner's request, development now uses this Mac's internal disk. The shared
Cargo target remains `../../reader/target` from the combined checkout, which is:

```text
/Users/nikhilkaushik/Projects/polymath/reader/target
```

It is now a real local directory. Only the disconnected SSD's dangling symlink
was removed; no SSD files were deleted or copied. That migration started a fresh
cache and its first validation rebuilt dependencies; subsequent work reuses it. Source code, documents, installed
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

## DMG staging: copy-on-write with a gated fallback

`packaging/build-dmg.sh` now stages regular files using Darwin's forced
copy-on-write clone API. The clone has independent metadata and shared data
blocks; changing it does not change the candidate. Symlinks are copied without
following targets, and the staged bundle must pass strict deep signature
verification before DMG creation. `cp -c` is deliberately not used because it
can silently fall back to a full copy.

The staging helper reserves **4.5 GiB**, plus the measured bundle payload for a
conservative DMG allowance, **128 MiB** overhead and **16 KiB per entry**. If
cloning is unsupported, it removes its partial stage and checks space again,
adding another full payload before invoking `ditto`. Insufficient space or other
I/O errors stop packaging. Source changes detected before fallback or after
copying reject the stage; keep the candidate frozen throughout. Owned cleanup
handles copied restrictive directory modes/ACLs without following symlinks.

The [staging receipt](testing/dmg-staging-receipt.json) records **12 passing tiny
synthetic tests**, including metadata, ACLs, resource forks, clone independence,
signature preservation, cleanup and disk-gate refusal. **No real Polymath DMG
was created or verified by these tests.** Free-space checks are not hard quotas;
cold release compilation, candidate creation, concurrent disk use and hdiutil
scratch still need monitoring. The [release storage plan](testing/mac-release-storage-plan.md)
separates those budgets. A read-only check at 02:26 IST on 11 December observed
9,383,075,840 bytes (8.74 GiB) free and no Cargo/rustc/shared-target process; this
remains below the routine 10 GiB reserve and is not a future-space guarantee.

## Historical validation cleanup

A second reviewed cleanup on 10 December removed **4,740,459,780 logical bytes**:
1,002 completed test-only libraries/metadata/executables, plus three libraries
used only by superseded pre-HTML-viewer app builds. The current native/check/Wry
dependency graph and candidate executable were preserved; its SHA-256 remained
`1ef39c2c9c77419966c460617b3456546337113dc944ecc73c5d3c9844ec5af4`.
All cache users were stopped; dependency closure, file identities and open-file
handles were checked immediately before removal. Receipts and test logs remain.
Free space rose from 6.26 GiB to **10.68 GiB** at that measurement. The receipt is
`artifacts/reviewed-test-cache-cleanup-2026-12-10.json`. Subsequent compilation and
macOS swap change available space; this is not a current free-space guarantee.
The following six-codec verification uses one build process and a 4 GiB emergency
stop guard; the normal 10 GiB pre-build reserve remains the target.

A follow-up review removed another **1,680,760,778 logical bytes** in 270
superseded pre-HTML-viewer libraries. This pass explicitly preserved both rebuilt
212-tool test dependency graphs as well as the current native/check/Wry graph,
avoiding repeated dependency rebuilds. Protected executable hashes stayed equal;
free space was **10.13 GiB** immediately afterward. Its receipt is
`artifacts/obsolete-pre-wry-cleanup-2026-12-10.json`.

A later cleanup removed only **four completed test executables**, totaling
**2,290,413,232 logical bytes (2.13 GiB)**. Their Reader results and host font-test
failure logs were archived before removal. Final hashes, file identities and
open-file checks passed; no Cargo build was running. Both native executable
paths and **all dependency caches** (`.rlib`, `.rmeta`, fingerprints and build
artifacts) were preserved. Free space rose from 6.25 GiB to **8.39 GiB** immediately
afterward; this is a point-in-time measurement below the normal 10 GiB reserve,
not permission for an unbounded rebuild. The
[four-executable cleanup receipt](../artifacts/reviewed-completed-test-executable-cleanup-2026-12-10.json)
records each removed file and both protected native hashes. Sources, assets,
models, installed apps/DMGs and the SSD were untouched.

A subsequent system-font migration cleanup removed **248 obsolete GUI `.rlib`/
`.rmeta` files**, totaling **2,928,636,467 logical bytes (2.73 GiB)**. Each depended
on the superseded `epaint` graph without `color_fonts` and was absent from the
current system-font test graph. The graph, file hashes/identities and open-file
handles were rechecked after Cargo stopped. Both native executables, the current
test executable, all 6,583 other dependency files and every fingerprint were
verified unchanged. Free space rose from **6,576,869,376 bytes (6.13 GiB)** to
**9,480,282,112 bytes (8.83 GiB)** immediately afterward; the measured increase was
2,903,412,736 bytes. APFS allocation and macOS swap can make this differ from the
logical bytes removed. The [obsolete GUI cache cleanup receipt](../artifacts/reviewed-obsolete-gui-cache-cleanup-2026-12-10.json)
records the exact files and retained artifacts. This measurement remains below
the normal 10 GiB reserve; subsequent builds must recheck available space.

On **11 December**, after the 219-tool and dashboard builds were verified, a
focused cleanup removed only the obsolete 212-tool executable:
`../../reader/target/debug/deps/polymath-2a713008da2c0661`.
It contained **1,063,781,616 logical bytes (0.99 GiB)** and had SHA-256
`260650b75af3b6df9ad5ec146a374d49166b0353f2707e93d84ebb2d89d224b1`.
Current native/test executables, all libraries, metadata, fingerprints, installed
apps, installers and source files were preserved. The
[old 212-tool executable cleanup receipt](../artifacts/reviewed-old-212-executable-cleanup-2026-12-11.json)
records free space rising from **7,084,199,936 bytes (6.60 GiB)** to
**8,148,123,648 bytes (7.59 GiB)**. This remains below the normal 10 GiB reserve;
recheck available space before another build and retain the current shared cache.

At **02:27 IST on 11 December**, the coordinator removed only the completed
236-tool host test executable `debug/deps/polymath_app-306aeaef3acc82e5` after
verifying five archived logs, its fresh hash, one link, zero open handles and no
Cargo/rustc processes. The [cleanup receipt](../artifacts/completed-236-test-cleanup.json)
records **1,060,689,504 logical bytes** removed, SHA-256
`7c804a81f1a347aa4fd4545b89833305a4bfc2f9bf9781a94c4e8290a666b16a`.
Measured free space rose from **9,136,398,336** to **10,197,295,104 bytes
(9.50 GiB)**; this is a point-in-time observation, still below the routine 10 GiB
reserve. All libraries, metadata, fingerprints, sources, apps and installers
were preserved, including the current native executable with SHA-256
`6b8173f39c3512b5a5457c79152e441feb952328cee379dc76f48e1840d29640`.
New UI changes require relinking that test target anyway; no general cache purge
was performed.

Later on 11 December, the Header/Footer and PDF directory checks exposed and
fixed narrow-window clipping. The final debug-app build then stopped at the
4.5 GiB reserve guard; that interrupted command is not a successful build.
After archiving the logs, source hashes and GPU captures, reviewed cleanups
retired the superseded before-fix test executable and temporary objects
(1,104,312,408 logical bytes), the completed after-fix test executable
(1,061,113,536 bytes), and the unpromoted app executable left by the interrupted
link (1,076,180,392 bytes). File identities and open handles were checked with
Cargo stopped. The prior debug app, dependency libraries, source, installed
apps and installers were preserved. The last measurement was **7.14 GiB free**;
macOS swap and later builds change this value. Details are in
`artifacts/reviewed-pdf-before-test-cleanup.json`,
`artifacts/refined-pdf-test-cleanup.json` and
`artifacts/interrupted-app-link-cleanup.json`; the
[UI refinement receipt](testing/tool-window-refinement-receipt.json) records
the passing tests and interrupted build separately.

### Earlier four-tool PDF cleanup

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

### Utilities workspace refinement, 11 December 2026

The presentation pass used one Cargo job and the existing shared cache. After
archiving each completed test run and verifying file identity/open handles,
only its approximately 1.06 GB standalone test executable was retired before
the next build. These were repeated builds, not an additive savings claim.
The final Mac debug build passed; the last measurement was about 6.7 GiB free.
No dependency libraries, installed apps, installers, documents, models or SSD
files were removed. See the [workspace receipt](testing/utilities-workspace-polish-receipt.json).

The final request-layout test executable (SHA-256 `134c1c52091c1704f2c940b26e27821181ebf9febdb8833a15c7f03232049b2a`, 1,119,102,496 bytes) was retired after its 24 request tests, three host tests and eight-capture gate completed. Exact identity/hash, ownership and no-open-handle checks are recorded in `artifacts/file-controller-verification/completed-layout-test-retirement.json`. Reusable libraries and the signed candidate were preserved. This recovered about 1.04 GiB before the app build; transient free-space figures are not a storage guarantee.

The first signed 0.9.4 candidate exposed a converter reset/repaint race at runtime case 1,209. Its failure receipts are retained. The superseded 0.9.3 and failed 0.9.4 development bundles were later removed after exact executable SHA/ownership/no-open-handle checks when the regression build reached the 3 GiB reserve; installed apps and delivered packages remain intact. `request-candidate-storage-retirement.json` records every removed bundle entry. Cargo was interrupted, but its signature-verified linked test executable subsequently passed 25 request tests, four host tests and eight scoped captures; it was then retired with a separate identity receipt. This is direct executable validation, not a successful Cargo test invocation.
