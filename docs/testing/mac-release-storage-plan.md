# Mac release storage feasibility

Read-only snapshot: **11 December 2026, 02:12 IST**. No deletion, build, app launch,
model download or SSD access occurred. This plan does not authorize cleanup or
claim a release. Mac DMG remains the delivery priority.

## Decision

**Do not start an unbounded cold release build at the observed 7.81 GiB free.**
Only **27,375,984 logical bytes (26.11 MiB)** are demonstrably obsolete in this
review. Removing those files would not solve the release-space shortage. Retain
the current app, current test executable and shared dependency cache. There are
no obsolete multi-gigabyte app/test executables established by this audit.

| Local generated storage | Observed allocated size |
| --- | ---: |
| `../../reader/target` | 11,750,785,024 bytes / 10.94 GiB |
| `target/debug/deps` | 10,372,423,680 bytes / 9.66 GiB |
| `target/debug/build` | 259,727,360 bytes |
| `target/debug/.fingerprint` | 53,063,680 bytes |
| `target/debug/incremental` | 0 bytes |
| `target/release` | Absent |
| Checkout `artifacts` | 489,590,784 bytes |
| Checkout `dist` | 482,443,264 bytes; current Android APK, empty `verify` |
| `../../installers` | 2,008,035,328 bytes; verified DMG and retained runtime inputs |

`du -sk` supplied allocated totals; logical file sizes below differ. Free space
was **8,384,987,136 bytes** via `shutil.disk_usage`; APFS/swap and concurrent
activity change it. Parent pipeline PID 99638 was absent at inspection. The
process scan found no Cargo/rustc/target executable then; that is a snapshot, not
permission to race a newly started job.

## Exact cleanup candidates — not removed

| File, relative to checkout | Logical bytes | Provenance |
| --- | ---: | --- |
| `../../reader/target/debug/deps/everyday_helpers_candidate-7d3e274fe2becd1c` | 2,484,496 | Old isolated/unregistered test target. Its source file no longer exists after registered catalogue integration. [Receipt](everyday-helpers-candidate-receipt.json) retains all 13 passing tests and the exact executable path. Keep the receipt, logs, fingerprints and dependencies. |
| `artifacts/upstream-migration/native-key-tests/egui-winit-tests` | 24,891,488 | Completed 28 November held-key test executable. [Result](../../artifacts/upstream-migration/native-key-tests/result.json) records 16 tests/exit 0; compile arguments and logs remain beside it. No release or current QA path uses this standalone historical test binary. |

Hashes, respectively:

```text
8de3626860ca798a8d30922d6c202cccade5dd53b132ccd4256f117f822fdf23
1f270e08438981132496dd6ee42b674fd78986975fedf94da544988700ad5c3c
```

`lsof -nP -- <exact absolute file>` returned exit 1 with empty stdout/stderr for
both (no reported handles). Before any later approved deletion: stop all cache
users; recheck path, file type, size, SHA-256 and inode; rerun exact-file lsof and
process checks; preserve receipts; delete only those two regular files. Their
inodes were 9020339 and 6968069, each with one link. APFS physical reclaimed bytes
need measurement; logical bytes are not a free-space guarantee.

## Current artifacts to preserve

The two application paths are the **current 236-tool build**, byte-identical:

- `../../reader/target/debug/polymath`
- `../../reader/target/debug/deps/polymath-2ba4f82ed15915e9`

Each is 1,064,723,248 bytes, SHA-256
`5f4faa18653072ab904c197295a4aaaf9c9f0ca6a99e0bfbfaa2d902c04249ce`.
They have distinct inodes; APFS clone sharing cannot be inferred from that fact.
Neither is an obsolete candidate. Current app tests are
`debug/deps/polymath_app-306aeaef3acc82e5`, 1,060,650,080 bytes, SHA-256
`8503303d43df42a77737eb33bd6b2e15f8bcbda1f70f1c9daaf83feeadf53ff2`.
All three had no reported lsof handles at inspection, but upcoming validation
requires them. Do not delete one merely because it is idle or duplicates bytes.

Native/test fingerprint JSON records 54/55 direct dependencies with different
profile hashes. The largest remaining libraries include current PDF UI (214 MB),
Writer UI (137 MB), UI patterns (114 MB) and imaging (105 MB). Size, age or a
second `.rlib` variant does not prove obsolescence. No dependency-closure cleanup
is established here; preserve every `.rlib`, `.rmeta`, build output and fingerprint.
The old 212-tool executable was already removed under its separate receipt.

Keep `dist/android/Polymath-arm64-debug.apk` (482,439,417 bytes), verified
`../../installers/Polymath.dmg` (912,484,544 bytes), all installed apps and runtime
inputs. They are current deliveries, not throwaway test outputs. Screenshots and
small logs are evidence; deleting all 478 MiB of artifacts would still not fund a
cold release and would destroy useful provenance. The 460 MiB `dist` contents
are entirely the current Android APK, not a pre-existing Mac bundle/resource baseline.

## Conditional completed-test retirement

**Subsequent action:** the coordinator completed this narrowly scoped retirement
at 02:27 IST, using a newer executable hash/size than this audit snapshot. The
[receipt](../../artifacts/completed-236-test-cleanup.json) records 1,060,689,504
bytes removed and free space of 10,197,295,104 bytes (9.50 GiB) afterward. All
libraries/metadata/fingerprints/current app were retained. The earlier
conditional discussion below is historical, not another cleanup instruction.


After the final 236-tool UI/GPU checks (including the pending wording fix), the
host test executable can become a **completed generated test artifact**. Retain
its exact fresh binary/source hashes and successful receipts; confirm no
Cargo/test/native process or lsof handle, then review deleting only that file.
At this snapshot it is 1,060,650,080 bytes (0.99 GiB), but a subsequent test build
can replace it: the recorded hash above is not authorization to remove a newer
file. It has one link, and no root-level `debug/polymath_app` twin was found.
Do not confuse the current `debug/deps/polymath-…` application copy with it.

This could bring the observed free space to about **8.8 GiB**, subject to APFS
allocation and other activity. Native checks use the retained application binary.
Repeating host tests afterward recreates the executable; avoid removing it before
the final test phase is actually complete. No such retirement occurred here.

Current `debug/deps` logical breakdown:

| Kind | Files | Bytes |
| --- | ---: | ---: |
| `.rlib` | 1,450 | 5,343,864,344 |
| `.rmeta` | 2,311 | 2,613,186,202 |
| Executables | 9 | 2,188,119,712 |
| `.dylib` | 76 | 181,043,840 |
| `.d` dependency files | 2,859 | 31,915,639 |

No standalone `.o` files were present in `deps`; object code is inside archives
and `debug/build`. These are not reclaim totals: different build/check/test
profiles use metadata and libraries. In particular, 2.43 GiB of `.rmeta` is not
proof of 2.43 GiB of obsolete data. Keep the current cache untouched without a
separate dependency-closure and in-use review.

## Release strategy and peak space

Use the same internal shared target, one Cargo job and the [verified 0.9.0
low-memory profile](../validation/macos-0.9.0.json):

```sh
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 \
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_DEBUG=0 \
POLYMATH_CODESIGN_IDENTITY=7CEF5B0E9D0256F5BE92C0EB2CC99BD6222FCF04 \
./packaging/verify.sh release
```

This is a future command, **not executed**. Changing profile flags mid-build can
create another dependency variant. Do not run release tests as well unless an
actual acceptance requirement needs their second executable. Existing debug
artifacts are not reusable as optimized release libraries.

No measured cold-release peak exists for this source. Budget approximately
**6–12 GiB for fresh optimized artifacts**, **3–4 GiB for packaging transients**
and at least **5 GiB headroom**: a conservative preflight target is **20–22 GiB
free**, not a guaranteed requirement. Measure continuously; stop well before the
reserve is exhausted. The routine documented reserve is 10 GiB, already above
the observed free space. Do not silently discard the debug cache or move to SSD
to meet this estimate. A separately reviewed dependency-retirement plan or more
available internal space may be required if both profiles must coexist.

A guarded exploratory compile could instead use the parent’s **≥6 GiB start /
<4.5 GiB stop** thresholds after completed-test retirement. About 4.3 GiB growth
would then be available from an 8.8 GiB starting point; whether optimized
compilation fits is unmeasured. The guard must terminate only its owned compiler
process group and preserve the partial release cache for inspection. A successful
compile does not establish space for packaging: remeasure and apply a separate
**4.5 GiB reserve + measured packaging peak** gate before bundle creation. Do not
continue automatically from a near-threshold compile into `verify.sh` bundling.

The [bundle script](../../packaging/bundle.sh) copies the executable plus roughly
0.74 GiB of known runtime/model inputs into one candidate; the previous optimized
main executable was 449 MB (current size unknown). Lean Voicebox is 491,204,352
bytes, Pocket 20,048,208, Tectonic binary/resources about 67 MB, Whisper model
about 190 MB, with OCR/notices/helpers additional. The six measured main runtime/model inputs total **771,373,108 bytes**;
OCR/notices/helpers add to that. Cached Whisper CLI, libmtp
archive/library and all listed runtime files exist; do not rebuild/download them.

**The initial duplicate-copy finding is now addressed in source:**
[build-dmg.sh](../../packaging/build-dmg.sh) uses [stage_dmg.py](../../packaging/stage_dmg.py)
to force-clone regular files, preserving independent metadata/ACLs and copying
symlinks without following their targets. The clone path avoids a second full
allocation of regular-file data. The staged bundle must pass strict deep signature
verification before hdiutil runs. No `dist/Polymath.app` duplicate is needed;
verification retains `dist/Polymath-verify.app` and `dist/verify/Polymath.dmg`.

The gate, after the candidate already exists, is **4.5 GiB + measured payload +
128 MiB + 16 KiB per entry**. Payload includes file data and attribute lengths.
An unsupported clone is cleaned up before a second gate adds another payload
for `ditto`. Other errors stop; no silent fallback. This reduces the typical
same-volume APFS staging peak, but does not prove a cold release fits in current
space. The earlier 3–4 GiB packaging estimate remains relevant to full-copy
fallback. Candidate construction and hdiutil scratch/concurrent use are separate
from the gate; monitor them too.

The [tracked receipt](dmg-staging-receipt.json) records **12 passing tiny synthetic
tests**: real clone independence, metadata/ACL/resource-fork/symlink preservation,
tiny signed-bundle verification, disk refusal, restrictive-directory cleanup and
source-change rejection. The candidate must remain frozen; snapshot checks are
not a sandbox against hostile concurrent ancestor swaps. **No actual Polymath
bundle or DMG has been staged/verified through this new path.** A read-only
02:26 IST check observed **9,383,075,840 bytes (8.74 GiB) free**, with no
Cargo/rustc/shared-target process. No existing files were deleted by this review.

A signed debug bundle is technically possible with `POLYMATH_BINARY`, but it is
larger and is not a substitute for the requested optimized release.

## Final gates

The local signing identity above was present (`security find-identity` reported
one valid identity). Require it explicitly; the bundle script's default permits
ad-hoc fallback. Local signing is not notarization. Recheck pinned runtime
checksums/notices before bundling. Finish current native acceptance before
packaging, then verify exact candidate, read-only mounted app, strict deep
signature and DMG hash. Promote by same-filesystem rename/link after verification
to avoid an extra installer copy; preserve the existing installer until success.
The post-build security audit remains a separate, incomplete gate. No new signed
candidate, DMG or clearance is claimed by this storage plan.
