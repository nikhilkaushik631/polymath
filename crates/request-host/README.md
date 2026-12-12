# Native request host

Production host integrated into the Mac development candidate. Across focused production runs, 22 unit tests and 11 owned synthetic integration tests passed; focused application controller/workflow checks also passed. Six direct signed transport-child loopback checks also passed on Mac candidate 0.9.4 build 72. Native Send/Cancel and signed parent-supervisor acceptance remain pending. `verification/verified-source.json` in the original artifact directory retains exact source hashes, receipts and earlier failures. This crate does not independently register tools or authorize network requests.

## Host contract

- `PreparedSend::from_explicit_send(Request, receive_budget, Ticket)` validates a trusted native Send action. It is not deserializable and is not the pure inline API. The host must never call this from ordinary import/code generation/navigation or agent JSON.
- One retained `Service` spans both request routes. `start(prepared, owned_executable)` spawns a supervisor thread and one short-lived owned child. `cancel()` marks its shared flag. `poll(current_ticket)` returns Complete or Stale; stale revisions discard all result bytes. Drop requests cancellation without joining on the UI thread.
- The same executable must dispatch `--polymath-request-worker` before app startup, logger, bridge, settings or reopen. The feature-gated test worker binary does only that. Child args contain no URL/body/secret. Environment is cleared, working directory is `/`, stderr is null, and request/response travel over bounded inherited pipes.
- The parent supervises process launch, pipe I/O, exit, cancellation and the one overall deadline. It kills and reaps its exact retained child handle before joining pipe workers. No process-name lookup or unrelated signal. OS DNS threads remain inside the child and cannot survive its termination. This is lifecycle isolation, not an OS sandbox or a hard RSS cap.

## Protocol and result meaning

Input frame has magic/version, a checked 64-bit length and at most 1 MiB serialized JSON. This serialization ceiling is additional to the core's decoded-model bound; oversized Base64 model envelopes reject explicitly. Output has magic/version and at most 256 KiB metadata, followed by an exact declared binary body length, at most the selected 1–64 MiB limit. Extra/truncated data and mismatched tickets reject before publication. Body never passes through Base64 or lossy text in IPC.

`Response.body` is the complete decoded entity, unformatted. The UI may call this raw body only if it clearly distinguishes it from the encoded representation. `encodedBytes` counts final content-coded entity bytes after transfer framing; `receivedBytesTotal` also includes consumed followed-redirect bodies. Neither counts TLS/header/chunk-framing traffic. `decodedBytes` is the exact returned body length. Original response header values are Base64 encoded in metadata to preserve non-UTF8 bytes; names are normalized by the HTTP parser. `statusText` is the canonical status label, not the verbatim server reason phrase. Encoded response bytes are not retained for a second Save action by this host. HEAD/204/304 retain their original representation headers but report contentEncoding `not-applied`: they have no entity to decode, so an advertised unsupported coding alone is not an error.

The entire redirect chain shares its coded-body budget and parent deadline. Decoded entity output independently has the same selected limit. Oversize, truncated framing, gzip CRC/truncation, zlib trailing data, unknown/stacked encoding and protocol upgrade fail without a completed partial result. Gzip supports concatenated members; deflate is zlib-wrapped only. Buffers grow geometrically within byte limits. During decompression/IPC, multiple bounded buffers can coexist; no claim of a 64 MiB total-heap limit is made.

## Transport policy

Reqwest async with verified Rustls TLS; HTTP/1.1 only. No proxy, automatic referer, cookie store, automatic redirects, automatic retries or transparent content decode. Fresh client/connection per hop avoids pooled request retry. User-supplied duplicate fields use append. Transport owns framing. No netrc, curlrc, cookie database, keychain credentials or user configuration is consulted.

The approved stock Hyper parser envelope remains 417,792 bytes. The host accepts at most 128 response fields and 64 KiB normalized name/value/framing bytes after parsing. This is not a 64 KiB preparse allocation cap, nor preservation of exact response header casing/whitespace.

HTTPS→HTTP redirects are refused. Cross-origin body replay is refused. Bodyless cross-origin redirects discard every supplied header and suppression directive, with a fixed nonsecret note; ordinary transport defaults are reconstructed. A later return hop never restores stripped headers. Same-origin headers/body follow status rules: POST301/302 and non-HEAD303 become bodyless GET;307/308 preserve replayable bytes; other301/302 methods stay unchanged. Location syntax/length/URL policy is revalidated every hop. Multiple Location fields or too many actual redirects reject explicitly. A redirect status without Location is retained as the final status/headers/body, even with a zero-hop limit; no destination or redirect is invented.

Transport errors never stringify reqwest URLs. Stable timeout/connection/protocol/resource classes are used; Per the approved native contract refinement, DNS, refused connections and TLS handshake causes share a truthful Connection failure rather than unreliable text classification. TLS verification remains enabled; owned loopback fixtures, including the signed child, reject an untrusted certificate. Native UI must not claim finer error identification. Parent cancel and overall timeout remain distinct.

## Isolated reqwest extension

`../../vendor/reqwest-explicit` is cached upstream reqwest0.13.5 with local package version0.13.5-polymath.1. Dependency alias `reqwest_transport` selects it only for this request host. There is no global crates.io patch. The only behavioral addition is opt-in `ClientBuilder::clear_default_headers()`, necessary because upstream always inserts Accept:*/* and its default_headers API cannot remove it. The host clears client defaults then explicitly reconstructs allowed defaults, preserving the distinction between suppressed Accept and an intentionally empty Accept field.

Both original MIT/Apache licenses, published manifests, source and VCS metadata are retained. `PROVENANCE.json`, `POLYMATH.patch` and `PATCHES.md` contain exact upstream checksum/revision and file hashes. Existing consumers remain on their existing registry dependency. The parser cap, TLS and all upstream defaults are unchanged unless the new method is called. One fork-local test covers opt-in clearing; it has not run.

## Verification

The isolated host passed22 unit tests and4 integration tests. These cover bounded binary IPC, stale/cancelled result retirement, redirect policies, independent gzip/zlib payload vectors, suppressed versus empty Accept wire semantics, repeated request headers,302 without Location, parent hard timeout/cancel/Drop cleanup against an owned stuck process, service reuse, and rejection of a self-signed owned loopback TLS endpoint. The lifecycle tests observe the exact owned PID absent after completion; no unrelated process is signalled.

Focused production test command: `cargo test --offline -p polymath-request-host --features test-worker -- --test-threads=1`. The `test-worker` feature builds only the private test helper used by integration tests; normal consumers call `serve_child()` from their guarded pre-startup dispatch. All test traffic is localhost-only, with deliberately public synthetic certificate/key fixtures.

Still pending: trusted external TLS success, actual DNS/decode stall injection, broader memory observations, native Send/Cancel and Copy/Save, signed parent-supervisor acceptance and release validation. The production wire tests below cover specific redirect, receive-budget and proxy-isolation scenarios; they do not establish exhaustive transport acceptance. The signed app’s data-only catalogue pass does not exercise its transport child.

## Application shutdown integration

Normal app quit must call `Service::cancel()`, keep the service alive, and continue polling until `busy()` is false before exiting the process. Polling stays nonblocking; the terminal event arrives only after the owned child has been killed/reaped and its pipe threads joined. Do not start a replacement before this terminal state. `Drop` requests asynchronous cancellation and cleans up while the parent process remains alive; it is not a synchronous exit barrier. Abrupt parent termination (including SIGKILL) cannot provide this graceful drain guarantee and remains an explicit limitation. No process-global or unrelated process signals are used.

## Additional whole-wire gate

Seven production integration tests in `tests/wire_policy.rs` passed against owned loopback endpoints. They verify same-origin POST302/307 body semantics, cross-origin header stripping and body replay refusal, exact1MiB response boundary, binary/JSON byte identity, oversized and truncated responses, gzip CRC/truncation/inflate limits, cancellation after headers, and bypass of injected proxy environment. Together with the earlier production gate,22 unit tests and11 integration tests have passed across focused runs.

`artifacts/next-request-workspace/host-prototype/verification/transport-scenario-coverage.json` maps all14 frozen transport proposals to actual evidence and explicit remaining limits, without rewriting their original expectations. Dedicated DNS/connect stall and native UI export/quit acceptance remain pending.

## Signed transport child

Six direct checks passed against the signed 0.9.4 build 72 executable (`802fab0d1dc79a6036eb1aef88bef8075c444ff75be5477fae715be930df5a4d`): raw binary bytes, JSON number lexemes, gzip, redirect, HTTP 418 and untrusted TLS rejection. See the [compact receipt](../../docs/testing/request-workspaces-receipts/signed-worker.json), which pins the harness and original report hashes. These owned loopback checks made no external requests or native GUI inputs. Parent-supervisor cancellation, native Send/Copy/Save and trusted TLS success remain pending.
