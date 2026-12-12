# HTTP Client and cURL Converter

These two Developer workspaces are included in the **signed Mac development candidate 0.9.4, build 72**. All **1,260 data-only runtime cases across 280 tools and 30 catalogues** pass. Core, transport and focused app integration checks also pass. Native Send/Cancel/Copy/Save verification remains pending; the delivered DMG and Android APK are unchanged. The accepted release baseline remains **202/548**.

HTTP Client starts with the request editor. cURL Converter starts with import and code generation. Both use one transient request draft; switching routes does not send a request. Existing standalone snippet generators remain available and are not counted again.

## Request workflow

Choose GET, POST, PUT, PATCH, DELETE, HEAD or OPTIONS, enter one HTTP(S) URL, then edit enabled header rows and body mode: No body, JSON, Text or Form. Form is already encoded text, such as `name=Ada&role=reader`, not multipart file upload. JSON input stays byte-for-byte text: large integers, Unicode, whitespace and line endings are not reparsed through floating-point numbers. Explicitly empty bodies remain different from No body. GET/HEAD bodies reject rather than disappear silently.

Import cURL treats the command as data. It supports literal POSIX quoting, escaped line continuations, attached options, inline data/JSON/URL encoding, Basic credentials, repeated headers, redirect settings and timeouts. It never executes a shell or reads `@file`, stdin, netrc or curlrc. Unsupported flags, multiple URLs and shell expansion fail explicitly. A failed or cancelled import retains the existing draft. Native file uploads, proxy configuration, client certificates, multipart forms and arbitrary custom methods are outside this batch.

Only **Send**, or its documented focused shortcut, requests an endpoint. Import, code generation, opening the workspace, changing tabs and Copy do not send. **Cancel** stops the owned worker; results from an edited or cancelled request cannot become the current response. URL/body/header credentials remain transient unless the user explicitly copies or saves them.

## Code and response

Code targets: cURL, fetch, Axios, HTTPie, Python, Node.js, Go and PHP. Copy code preserves the complete generated source. Generated notes explain external-library limitations; code is never executed inside Polymath.

Fetch/Node/Axios/HTTPie reject duplicate or non-ASCII header values when exact native UTF-8 fields cannot be represented reliably. Python uses repeated UTF-8 byte headers but requires explicitly ASCII/percent-encoded URLs. Go suppresses its default User-Agent when requested and rejects repeated/intentionally empty User-Agent fields. Other supported headers and raw body bytes remain exact. Binary/NUL body source uses byte arrays/Base64 or literal octal-to-stdin source, not a body file read.

A completed response retains status, ordered repeated header values, exact unformatted **decoded entity bytes**, and separate encoded/decoded byte counts. Headers with non-UTF8 values retain their original bytes. Text previews are bounded and inert; response HTML and returned code do not run. Copy text is lossless only; binary responses use labelled Base64 or Save. Save preserves complete decoded response bytes, not the original compressed wire representation. A failed or over-budget transfer is not offered as a complete truncated response.

## Limits and transport policy

Request/model input is limited to 1 MiB, URLs 16 KiB, explicit headers 128 rows / 64 KiB and native generated text 4 MiB. The data-only automation envelope is 1 MiB input and 4 MiB serialized JSON output; escaping may reach the output bound earlier, producing an explicit error. These endpoint bounds are separate from the streaming large-file tools.

Native receive budget defaults to 16 MiB and can be set from 1–64 MiB. Encoded bytes across redirects and decoded entity bytes are checked separately. Preview is at most 256 KiB. Overall timeout defaults to 30 seconds, connect timeout 10 seconds; positive values up to 120 seconds are supported, with connect no longer than overall. Redirects are limited to 10.

The host uses verified TLS and HTTP/1.1, with no ambient proxy, cookie store, credential lookup or automatic retries. HTTPS-to-HTTP redirects and cross-origin body replay reject. Cross-origin redirects strip all supplied headers; a later return hop does not restore them. HEAD/204/304 preserve representation headers without trying to decode a nonexistent body. A redirect response without Location remains the final response. DNS, refused connections and TLS handshake failures currently share a truthful Connection failure; Cancel and timeout remain separate.

Transport framing headers are controlled by the host. Only identity, gzip and zlib-wrapped deflate entities are decoded; unsupported/stacked encodings, truncated data and decompression limits fail. The HTTP parser has a bounded 417,792-byte envelope; accepted response headers are capped at 64 KiB / 128 rows after parsing. This is not a total-process memory limit or a 64 KiB preparse-allocation claim.

## Verification boundary

Production tests passed 20 request-core tests, 353 local-tools tests and 22 host unit tests plus 11 owned synthetic integration tests across focused runs. The integration tests cover actual loopback header behavior, local untrusted TLS rejection and cancellation/timeout/drop cleanup of an owned child. These production test binaries do not prove trusted external TLS success or signed-app behavior. An isolated independent oracle passed 114 parser/source checks; it did not execute generated HTTP programs. PHP executable syntax checking was unavailable.

The runtime catalogue adds 54 positive data-only cases and 68 rejection records. Those positive cases passed in the signed-app runtime suite; native workflow checks remain pending. See [validation details](testing/request-workspaces-validation.json), [current contract refinements](testing/request-workspaces-contract.md), and the [unchanged research contract](testing/request-workspaces-research/contract.md).

The app passed 25 request component/controller tests and four integrated workflow tests. All 280 registered forms passed desktop and narrow checks before a request-only layout refinement; the final focused tests cover that refinement. Eight final default-form captures were reviewed in both themes and widths. These checks do not replace native Send, clipboard or file-panel verification.

The first signed 0.9.4 runtime attempt stopped after 1,208 successful cases: resetting the converter could queue default code generation on the next paint and race the next guarded API call. Clean/reset drafts now stay idle until edited or explicitly updated. Component and repeated HTTP → converter → HTTP regressions pass. Its failed development bundle was retired for storage. The corrected signed candidate passed all 1,260 cases; its executable SHA-256 is `802fab0d1dc79a6036eb1aef88bef8075c444ff75be5477fae715be930df5a4d`. The [compact signed-runtime receipt](testing/request-workspaces-receipts/signed-runtime.json) records the source-report hashes and counts. This data-only run does not establish native Send, trusted external TLS or signed transport-child behavior.

Six separate [signed transport-child checks](testing/request-workspaces-receipts/signed-worker.json) passed on that same executable: raw binary bytes, JSON number lexemes, gzip decoding, a redirect, HTTP 418 and rejection of an untrusted TLS certificate. All endpoints were owned loopback fixtures. This verifies direct signed-child execution; native GUI Send/Cancel/Copy/Save, parent-supervisor acceptance and trusted TLS success remain pending.
