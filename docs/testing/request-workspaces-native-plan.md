# Native request workspace acceptance plan

Status: **prepared; not executed**. The harness is
[`tests/request_workspaces_native.py`](../../tests/request_workspaces_native.py).
AST and `--help` validation establish preparation only. The root agent schedules
native execution after a signed candidate is available and the Mac is idle.
Neither these checks nor the harness implement a release acceptance claim.

## Scope and independent expectations

| Selectable scope | Actual native controls | Required observation |
|---|---|---|
| `http` | Initial HTTP Client selection, Import cURL, labelled command editor, Apply import, labelled Request URL editor, Send request, Copy body, Save raw body/cancel, second binary request, Copy Base64, Save raw body | Import creates no request. The owned server receives the exact synthetic route and marker header. JSON retains integer `9007199254740993`, original spaces, UTF-8 and CRLF. Binary output retains NUL, CRLF, `FF` and `80` bytes. Save cancellation preserves response metadata; successful new-file exports match literal expected bytes. |
| `converter` | cURL Converter selection, native command editing/import, Copy code | Complete default cURL source matches the independently authored option/formatting contract. No request reaches the server. Eight-target coverage remains a separate core/source-oracle gate. |
| `cancel` | Import slow URL, Send request, navigate to cURL Converter, Cancel request, return to HTTP Client, then import/send/copy a normal response | Slow route withholds headers until cancellation. Native route navigation sends nothing and cancellation remains available in the converter. Terminal class is `cancelled`, no response is published, and the owned socket closes. A subsequent request returns the exact independent JSON bytes. |

The initial route may be selected through `app.utilities.open` with only its ID.
Later navigation uses the native catalogue and search. API calls cannot supply a
draft, execute an operation, send a request, inject a response or choose a path.
`app.utilities.inspect` supplies only bounded request metadata: route, job flags,
response status/byte count/current flag, code target/current flag, and error flags
and safe class. Copies and saved files establish actual content correctness.

Expected payloads are literal bytes authored in the harness. JSON is never parsed
and re-serialized to generate a golden. Base64 is computed by Python's standard
library from the independent binary literal. The cURL source expectation is an
explicit list of independently selected options and the documented source layout;
it does not call Polymath's generator or read result text through the API.

## Execution boundaries

- Existing signed executable only; verify its signature and record SHA-256 before
  launch. No compiler, installer, downloaded dependency or global configuration.
- Maximum 300 seconds (240 seconds of actions plus a 60-second cleanup reserve), 64 MiB private artifacts, and at least 3 GiB free storage.
  Each run owns a private directory. Response files are a few dozen bytes.
- A single owned HTTP server thread binds `127.0.0.1:0`. Only three unpredictable,
  tokenized paths are accepted, with `X-Native: request-harness`, GET and no body.
  At most 16 valid requests are accepted. It never proxies, redirects or reads
  files. Only route names and bounded failures enter the receipt.
- Before every Send, the harness **natively writes and AX-verifies the exact
  loopback URL**. It never sends the initial public example URL. Import alone
  and converter actions must leave the server's request list unchanged.
- The slow handler observes socket closure and an owned stop event; it has a
  30-second ceiling. Shutdown stops and joins the server thread and closes its
  socket. No arbitrary long sleep or process-name kill.
- Reuse existing owned-process, foreground, stable window/control, labelled
  editor, and AppKit panel guards. One initial activation only; user focus
  changes or ambiguous controls stop the run without stealing focus back.
- Clipboard snapshots and restoration remain in RAM through the existing
  `ClipboardGuard`. No original clipboard content enters artifacts. Unrelated
  updates are preserved. Identical first updates cannot be attributed.
- Save uses recognized owned panels, verified private destination directories
  and the exact default `response.bin` name. Each destination is new. Unknown
  panels or warnings stop; no guessed clicks or overwrite acknowledgement.

## Scheduled commands

Run one scope at a time if earlier checks have already passed. These commands are
instructions for the root agent's scheduled native window, not evidence of runs:

```sh
python3 tests/request_workspaces_native.py --binary dist/Polymath.app/Contents/MacOS/polymath --only http
python3 tests/request_workspaces_native.py --binary dist/Polymath.app/Contents/MacOS/polymath --only converter
python3 tests/request_workspaces_native.py --binary dist/Polymath.app/Contents/MacOS/polymath --only cancel
```

Confirm the actual executable name/path in the built candidate before running.
Each report identifies attempted scopes and passed checks; a partial failed run
must remain failed even when individual checks passed. Preserve earlier receipts.

This focused native plan does not establish external HTTP service compatibility,
TLS success, DNS/proxy behavior, redirects, compression, header encoding, all
code targets, Android/Windows, real credentials, or full accessibility coverage.
Those require their separate existing core/host/UI gates or later acceptance.

The shared `tests/native_owned_viewport.py` setup positions the owned candidate at (80, 80), 1100 × 760, once before native input. It checks the exact window, foreground PID, geometry and containment in an active display; it never reactivates after a later focus change. This addresses the offscreen-window guard stop found during the separate file-workspace harness. Source-only geometry/help checks pass; native verification remains pending.
