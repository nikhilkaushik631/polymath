# Production SVG host integration

Promoted from the verified owned-worker prototype. Its prior gate passed 10
library tests, 4 verification-CLI tests, 2 actual-child tests, unchanged 84
semantic cases, and 19 hostile cases / 23 phases. Exact href and clipping failure
reproductions then returned their expected outcomes and pixels. Receipts are
retained in `docs/testing/svg-workspaces-prototype-validation.json`; production
core and host checks now pass. See `../../docs/testing/svg-workspaces-validation.json`
for current scope and pending native/release gates.

## API and authority

Crate `polymath-svg-host`, Rust import `polymath_svg_host`, core dependency alias
`svg-core` for sibling package `polymath-svg-tools`.

- `PreparedJob::from_explicit_update(ticket, route, source, options, preview_edge)`
  represents native Update.
- `PreparedJob::from_explicit_png_save(ticket, route, source, options, digest)`
  represents native PNG Save from an accepted exact snapshot.
- `ComputeRequest { route, source, options, preview_edge }` is a separate strict
  data-only request. Optional JSON parsing uses `ComputeRequest::from_json`,
  rejecting unknown/duplicate fields and encoded input beyond 8 MiB. Source is
  still at most 1 MiB, preview edge 1..1024; default preview edge is 128.
- `PreparedJob::from_data_only_compute(ticket, request)` and
  `compute_owned(ticket, request, host_executable, cancellation)` perform memory
  computation without native paths, clipboard, dialogs or draft mutation. The
  latter returns `Completion<Vec<u8>>` with at most 4 MiB preview RGBA.
- `PreparedJob::from_data_only_png(ticket, request, expected_svg_sha256)` enables
  an explicit data-only PNG computation from the same immutable prepare request.
  The caller must supply its own bounded memory writer to `run_owned`; this
  constructor grants no filesystem/publication authority. The app's lower API
  PNG/output limits are separate from the native streaming 80 MiB limit.
- `run_owned(job, host_executable, owned_writer, cancellation)` and
  `run_owned_observed` block only on a retained worker thread. Both return the
  writer only after complete protocol validation, child reaping and pipe joins.

The job token has no Deserialize. Native jobs use an owned StageFile writer;
failed/cancelled jobs drop it. Successful bytes still require the host's exact
current ticket and shared PublicationGate before atomic new-output publication.
SVG Copy/Save uses the exact accepted optimized string; no renderer is needed.

Every public supervisor entry uses one process-wide SVG-child permit, shared by
native and data-only callers. Queued requests poll cancellation every 5 ms and
have a separate 65-second queue deadline (`busy` on expiry). The permit remains
held through child termination and all pipe joins. It is not a fair queue; a
caller may need to retry after expiry. Host services must bound their own queued
jobs and keep busy true while waiting. No callback should recursively enter the
same supervisor. Execution metrics exclude queue time; pre-spawn/queued failures
have no child metrics. The RSS sampler is a separate bounded system process,
not a second SVG render worker.

## Dispatch and metadata

Call `serve(stdin.lock(), stdout.lock())` only on the exact
`--polymath-svg-worker-v1` dispatch before GUI, file reopening, logging or agent
server startup. The host picks its own executable. Production child arguments
carry no source/path/token; environment is cleared, cwd `/`, stderr null. No
shell or network transport is involved.

Metadata `inspection` is a strict typed `Inspection` DTO, with deny_unknown_fields
and a custom duplicate-rejecting bounded element-count map. It validates source
bytes <=1 MiB, optimized bytes <=4 MiB, original/optimized elements <=20,000,
positive counts summing exactly to optimized elements, <=128 element kinds,
<=64-byte names, <=100,000 path operations and <=768 KiB embedded raster bytes.
The parent additionally checks source-byte identity and actual returned SVG byte
length. `Inspection::into_core()` adapts accepted metadata to the existing typed
view; it does not parse or render SVG. Dimensions and diagnostics retain existing
protocol bounds. Do not replace this boundary with unchecked generic JSON.

Protocol is unchanged otherwise: 8 MiB encoded input, magic `PMSVG1` CRLF,
frame type u8 plus length u32 LE, metadata <=8 MiB, body chunks <=64 KiB,
terminal <=4 KiB. Preview straight RGBA is exactly width*height*4; PNG streams
<=80 MiB. Parent verifies ticket, scene hash, output hash/count, preview extent,
PNG signature/IHDR and successful child exit/EOF before returning success.
The signature check is not independent full PNG decoding.

## Deadlines and truthful limits

Prepare execution deadline is 20 seconds; PNG is 60 seconds, in addition to the
bounded queue wait. Parent cancellation kills/reaps its owned child before pipe
joins. macOS samples owned-child RSS every 250 ms using bounded fixed `/bin/ps`
with a 200 ms sampler deadline; threshold is 768 MiB. This is sampled monitoring,
not a hard RSS cap or an OS sandbox. Existing explicit loader prevention and
independent resource tests remain required. Other platforms return an explicit
unsupported monitoring error; no unverified in-process fallback is supplied.

Only known finite, nonblocking local staging writers or bounded memory writers
are supported. Arbitrary `Write` callbacks or stalled filesystem kernel writes
can delay pipe joins beyond the child deadline; do not promise an absolute
filesystem deadline. Normal application shutdown must cancel and drain all jobs.
Abrupt parent SIGKILL may orphan a child; no parent-death guarantee is claimed.

## Root-owned checks

No nested workspace or lock file is included. Add both crates to the root members
and dependencies, normalize the existing root lock offline without updating pins,
then run sequentially with one Cargo job and the shared target:

```
cargo test --offline -p polymath-svg-tools --lib
cargo test --offline -p polymath-svg-host --lib -- --test-threads=1
cargo test --offline -p polymath-svg-host --test owned_process -- --test-threads=1
cargo test --offline -p polymath-svg-host --bin polymath-svg-verify-host
cargo build --offline -p polymath-svg-host --bin polymath-svg-verify-host
```

New checks cover strict inspection metadata and early rejection before writes,
shared native/API serialization, queued cancellation/deadlines, data-only request
validation and actual child results. Keep the previous independent fixtures and
failure receipts unchanged. Controller/picker/save/native app gates remain
separate from package acceptance.

The development verification CLI retains the prototype JSONL schema: at most
128 jobs / 8 MiB per line, prepare or PNG operation, injected cancelAfterMs,
bounded captureLimitBytes 1..1 MiB (default 64 KiB), output counts/hash/prefix and
actual childReaped/pidGone/RSS metrics. It accepts no source or output paths.
The caller must close stdin and enforce its overall wall deadline; blocked idle
stdin is not a process deadline mechanism. Full prefix availability must be
checked before independent decoding. Partial failure output is never success.
