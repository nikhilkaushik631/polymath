# Build storage on this Mac

Last updated: 17 December 2026.

## 17 December 2026: completed debug executable cleanup

While the optimized release continued, the coordinator removed only the two
completed main4 debug executables: `debug/polymath` and
`debug/deps/polymath-c9dfdc77d00419b8`. Both had verified SHA-256
`921c01e780ef39fd18ba07932085d4c8df0257c017aaed3983a27a34243a048e`;
build, focused native and visual-review evidence remains retained. Reusable
libraries, workers, source and release compilation were preserved.

The summed per-file allocation was **2,465,701,888 bytes**, but observed free space
rose by only **1,233,039,360 bytes (1.15 GiB)**, from 12,377,530,368 to
13,610,569,728 bytes. APFS clone extents can be shared, and concurrent release
writes also affect this delta; **2.3 GiB of free-space gain is not claimed**.
These are historical measurements, separate from all compression savings.
The [compact storage receipt](testing/full-upstream-cache-compression.json)
records exact paths and retained evidence hashes, plus cleanup receipt SHA-256
`2c1231b3235e23ec14c8d71505ef3d14aae30365a9a231b4490d81a57b150bf2`. This LIVE-only documentation update
performed no cache scan, compression, deletion, build or GUI action. STAGE remains
frozen; optimized release and delivery completion are not claimed.

## 16 December 2026: full upstream migration

Two successful library-compression pilots and thirteen bounded passes completed
**1,302 compression operations on 1,213 distinct recorded `.rlib`/`.rmeta`
paths**, saving **15,527,010,304 allocated bytes (14.46 GiB)** cumulatively. All recorded content SHA-256, size, mode, owner,
nanosecond modification time, path, noncompression-attribute and ACL checks
passed. Cache entries remain at their original paths and usable through APFS
transparent decompression. The compact [compression receipt](testing/full-upstream-cache-compression.json)
contains verified source-receipt/inventory hashes, per-file relative paths and
content hashes, and before/after allocation sizes. This documentation update
validated frozen receipts only; it did not rehash the cache during a build.

The first pilot stopped **before mutation** because this Mac's Python lacks
`os.listxattr`/`os.getxattr`. The helper was corrected to use native
`/usr/bin/xattr -s` and `-s -p -x`, then rerun with fresh receipts. Each successful
replacement used a verified `ditto --hfsCompression --noclone` temporary copy,
identity/open-handle checks and atomic replacement. No cache entry, source,
application, model, user file or SSD content was deleted by compression; no
build profile changed.

Before compression, the framework run passed **7 audio, 24 PDF and 2 canvas
tests**. The F6 recorder case was still compiling when the **8.25 GiB early-stop
guard** interrupted the build; it was **pending rerun** at that checkpoint, with no passing F6
verdict then. The later F6 rerun passed its one selected test. The watcher recorded a minimum of
**8.236 GiB**; after stop was requested, free space was
observed at **7.985 GiB**. A polling guard is not a quota: swap growth and process
teardown can continue after the stop. Three precisely identified, completed
passing test executables were then retired, reclaiming **166,817,792 allocated
bytes (159.1 MiB)**; reusable libraries, interrupted F6 artifacts
and validation receipts were retained.

The current migration uses an **8 GiB running/storage floor**, with temporary-copy
headroom checked above it. These are the December 16 controls, distinct from the
older thresholds documented below. The initial 502-operation compression summary recorded
**17,096,949,760 bytes (15.92 GiB)** free afterward;
that is a point-in-time observation, not current available space or a release
build allowance. Only per-file allocated-byte savings are attributed to
compression; swap/free-space deltas are not. Ongoing engine validation and the
required optimized release still need their own checks and storage assessment.

After all **61 selected engine groups passed (188 executions / 186 distinct
tests)**, eleven precisely identified completed engine test executables were
retired, reclaiming **2,282,221,568 allocated bytes (2.125 GiB)**. This is separate
from library compression and the earlier three-executable cleanup. Idle pass 6
then compressed 100 files, saving **1,251,205,120 allocated bytes (1.17 GiB)**;
its receipt recorded **16,064,389,120 free bytes (14.96 GiB)** afterward. The
compact receipt verifies all eight successful source receipts and their inventory
hashes and confirms no repeated path among the 602 recorded operations. These
are cumulative historical operation savings: subsequent builds may replace
compressed files, so they are not a claim that all 602 paths remain compressed
or that the space is still available. The new full-host run and native/release
acceptance remain separate gates. See the [selected engine acceptance receipt](testing/full-upstream-engine-acceptance.json).

A later idle pass 7 completed **100 operations**, saving **1,232,461,824
allocated bytes (1.15 GiB)**. Two Sheets library paths had been rebuilt after
pass 1 and were compressed again, so the cumulative count is **702 operations on
700 distinct recorded paths**, not 702 unique files. Both repeated paths and
operation hashes are recorded explicitly in the compact receipt. Separately,
the superseded run-4 host test executable `polymath_app-279f832302038794` was
removed after its exact hash/size were recorded, reclaiming **1,236,602,880
allocated bytes (1.15 GiB)**; newer test binaries, reusable libraries and old
logs/receipts were retained. Pass 7 recorded **14,063,689,728 free bytes
(13.10 GiB)** afterward. None of these historical measurements states current
free space or authorizes a build; do not attribute swap changes to compression.

Idle pass 8 then completed **100 operations** in **43.26 seconds**, saving
**580,841,472 allocated bytes (553.9 MiB)**. At that checkpoint the aggregate covered **802
operations on 798 distinct recorded paths** across the two pilots and eight
passes; the receipt lists repeated paths explicitly. Its completion observation
was **16,636,788,736 free bytes (15.49 GiB)**, a historical measurement only.
Source receipt and inventory hashes and recorded content/metadata preservation
checks passed; this documentation update read no live cache files.

Idle passes 9 and 10 each completed **100 operations**, saving respectively
**819,675,136 allocated bytes (781.7 MiB)** and **371,585,024 allocated bytes
(354.4 MiB)**. Their frozen receipt SHA-256 values are
`cad8fc7c01208eb92121c2d6b0161e95d5d17c576d8a80831c18bbf783c0b7b2`
and `ed6906f3de6f9e1da1998bfbf7eb87757a49e441f6455163a89757ab2ba97381`.
The cumulative total is now **1,002 operations on 992 distinct recorded paths**;
recompression of rebuilt paths is recorded explicitly, not counted as new
unique files. Pass 10 observed **15,868,018,688 free bytes (14.78 GiB)** at
completion. This is historical free space, not cumulative savings, current
availability or authorization for an optimized build. No additional compression
pass is planned before the next build at this checkpoint.

A subsequent idle pass 11 completed **100 verified operations in 51.06 seconds**,
saving **1,926,426,624 allocated bytes (1.79 GiB)**. Its receipt SHA-256 is
`b17ccb66906b5eb78e29800b8d5bbd9a81314791130039119ee47636a18bc888` and inventory SHA-256 is
`429ec6eac242ca310e336975e18e2d21c4285652a0a00ad853995db73efd7800`. Recorded free space afterward was
**15,125,635,072 bytes (14.09 GiB)**; this is a point-in-time observation,
not current free space. The compact receipt now includes all **1,102 operations
on 1,017 distinct paths**, including repeated compression after rebuilds.
This update checked frozen receipt arithmetic and identities only; no cache scan,
additional compression, build or deletion was performed.

Idle pass 12 then completed **100 verified operations in 43.98 seconds**,
saving **340,361,216 allocated bytes (324.59 MiB)**. Receipt SHA-256:
`d25c1cfd7c78d170c3439163cbdbd62dc5ec0cb19e8841117dbd9801e8c99a0e`; inventory SHA-256:
`a8c84af2b49a12ed728e0a7e48de6cf2690bc48c0a5f7725514e67e715228c08`. It recorded
**15,447,957,504 free bytes (14.39 GiB)** afterward. The cumulative
receipt covers **1,202 operations on 1,117 distinct paths**. These
remain historical allocation measurements; this documentation update performed
no cache scan, additional compression or build.

The final documented library pass 13 completed **100 verified operations in
42.66 seconds**, saving **424,996,864 allocated bytes**. Its receipt
SHA-256 is `0197ef93e2fc97bde4ee4ec637668d7d6b67ab9dbbf8c2362e23198db00d1290`;
inventory SHA-256 is `eb0f7f970cbc0f798647f3b29fe9ce6aec9d79136f8e5ebeb1f91e01ca121b49`.
It observed **20,250,685,440 free bytes (18.86 GiB)** afterward.
Only frozen receipt/inventory arithmetic and recorded preservation checks were
reviewed for this documentation update; no cache scan or build was performed.

Before pass 13, cleanup 3 removed exactly **three completed test executables**,
recovering **1,918,066,688 allocated bytes** separately from compression savings.
The host executable SHA-256
`755dc8d644b09af9d343453dd0cf0383de1279d51de96cd487b5193f2eb7aa58`
was recorded before deletion and is tied to the retained run-12 test receipt/log.
The Images font-reactivation and framework pointer-ownership test executables
were the other two files. App binaries, workers, reusable libraries, source and
evidence were retained. The compact receipt records all three exact paths,
hashes and test-evidence links.

A separate executable-compression pilot safely skipped its one candidate
because it found **no verified compression saving: zero files changed and zero
bytes saved**. It is not included in compression totals. Cleanup and free-space
observations are historical measurements, not guarantees for the release build.

Separately, root released the completed Reader/Slides regression executables
and retired two superseded media test executables, removing exactly four files
and **985,976,832 allocated bytes (940.3 MiB)**. The cleanup receipt SHA-256 is
`1e9d4c913d8b52505b68157e2ef1107dc69de14780fded2dc1d47c7f8af4d4ac`.
The compact receipt retains their exact relative paths, content hashes and
sizes. Current host executables, workers, reusable libraries, runtime binaries,
models and source were preserved. These cleanup bytes are separate from
compression savings; APFS allocation and concurrent swap changes mean neither
sum is a promise of physically available space. This documentation update
verified frozen receipts and inventories, without reading or modifying cache
files, running builds, or deleting anything.

The completed Voicebox build environment was then retired: **66,639 regular
files and three symlinks** under staged `voicebox/backend/venv`, totaling
**2,435,342,336 allocated bytes (2.268 GiB)**. The source receipt SHA-256 is
`5f4c0db8ebd97b4f44207f5beeb32d7fd87dfbebfcf8bf14bd5bb888c42d6661`;
the [compact retirement receipt](testing/voicebox-build-environment-retirement.json)
records counts and retained-input hashes without duplicating a large file list.
The frozen onefile runtime, source, exact 232-package freeze, exported notices,
base Python and user models/voices remain intact. Bundling uses the retained
runtime and notices directly; a future runtime rebuild must recreate its build
environment and may require dependency access. No offline rebuild is claimed.

The retirement receipt observed **17,939,394,560 free bytes (16.71 GiB)** afterward.
That is a historical measurement, separate from the **11.95 GiB cumulative
compression savings** above and not a current-free-space or optimized-release
allowance. No deletion or build was performed by this documentation update.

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

## User-requested cache cleanup — 17 December 2026

After the optimized executable was built, the owner explicitly requested freeing
the build files. The inactive `reader/target/debug` cache and three completed
source-reconstruction proof copies were removed after process/open-file checks.
Original and staged source, snapshots, reports, installed/candidate apps, models
and the optimized `reader/target/release` cache remain. Future debug checks will
rebuild their dependencies; this deliberately supersedes ordinary debug-cache
retention for this cleanup.

Observed free space rose from **13,450,883,072 to 30,219,161,600 bytes**: an increase
of **16,768,278,528 bytes** (16.8 GB / 15.6 GiB). APFS sharing and other processes
mean this is an observed change, not a sum of logical file sizes. See the
[cleanup receipt](testing/full-upstream-build-cleanup.json). Source gates and
reconstruction hashes remain recorded even though the generated proof copies
are retired.

### Final 1.0.3 delivery cleanup, 2026-12-17

After installed-app and mounted-DMG acceptance, removed only the verified
superseded app/DMG, duplicate candidate app/DMG and temporary snapshot5
reconstruction. Receipts and source snapshots remain. The optimized release
cache, user documents, models and voices remain. This cleanup freed
**3.70 GB** of observed disk space, leaving
**30.53 GB** at measurement. See
[exact paths and measurements](testing/full-upstream-release-cleanup.json).
