# Native file workspace acceptance plan

`tests/file_workspaces_native.py` has passed the Hash and Compare scopes against the signed candidate; [seven-check receipt](file-tools-receipts/native-hash-compare.json). Other scopes remain pending. It imports the existing owned-process, foreground, stable-control, English file-panel, RAM-only clipboard, and private control-bridge guards. No app launch, screenshot, clipboard change or native input was performed while preparing this harness. AST parsing and `--help` are the preparation checks.

Run only after a signed candidate exists and the user gives fresh idle-Mac availability. `--ack-idle` records that operator confirmation; it cannot supply permission by itself. The script verifies the existing executable's signature and SHA, launches only that owned candidate with a private loopback control endpoint, and stops on a focus/window-ownership change or unknown dialog. It does not build or change global settings. Before the first native event it uses the existing owned-window helper once to position a 1100 × 760 window at (80, 80), verifies the foreground PID and containment in an active display, and consumes initial activation. Later focus changes never trigger reactivation or resizing.

## Bounded subsets

Default `--only hash` limits an initial run. Choose individual scopes or a comma-separated subset after failures; do not rerun already accepted unrelated scopes. `--only all` means the eight automatic scopes and deliberately excludes interactive drop. Every run has a 60–600 second deadline, a 3 GiB free-space floor, and a 128 MiB artifact limit. Source fixtures use at most 2 MiB of allocated blocks. The one large source is sparse: logical length 536,870,944 bytes, with only its final 16 bytes written. No whole-file hashing, archive creation or full-dump export touches that sparse file.

| Scope | Native path and independent verification |
|---|---|
| `hash` | Cancel real Add files panel; choose `a.bin` containing literal `abc`; click Hash files; Copy SHA-256 equals the published `abc` digest; cancel Save without changing result identity; save exact GNU-style SHA256SUMS bytes. |
| `compare` | Independently choose `abc` and `abd`; native Compare; exact human report Copy; save JSON with size 3/3, one differing byte at offset 2, and independent SHA-256 values. |
| `size` | Native folder selection containing two files/8 bytes and one empty directory; Analyse; exact summary Copy; save logical-byte JSON; filter repeatedly after both Copy and Save without changing retained dataset ticket. |
| `folder` | Same independent fixture in the distinct Folder Inspector workspace, with actual Largest files selection and native filtering after exports. |
| `hex` | Native picker opens the sparse file above the previous 512 MiB threshold; edit exact offset `0x20000010`; click the actual Go button; bounded inspect reports 16-byte window; cancel dump Save; save exact one-row dump of `ABCDEFGHIJKLMNOP`. |
| `zip` | Choose two tiny files; real create panel, cancellation and successful save; Python's ZIP reader independently checks names, CRCs and bytes. Reusing the existing private output is explicitly confirmed only in the owned AppKit Replace dialog, then the application must reject replacement and preserve existing bytes. Create to a fresh destination recovers. Reopen ZIP natively, inspect two entries, cancel extraction, extract exact bytes to a new folder, and repack selected entries into a new ZIP. |
| `paste` | Install only `a.bin` as a Finder-compatible `public.file-url` pasteboard item; actual Paste files button; restore every previous item/type from RAM only if no unrelated update occurred; native hash verifies imported bytes. No Finder content is enumerated. |
| `retention` | Actual All utilities → Search tools → File Compare → File Hash navigation preserves selected count, result kind, row count and dataset ticket; exact digest Copy still works. |
| `drop` | Explicit `--interactive-drop` scope prints only its private `a.bin` path and waits up to 90 seconds for the user to drag that file into the owned app. Native Hash/Copy and SHA256SUMS verify bytes and filename. No API drop event and no automatic Finder/window interaction. |

Example after availability and candidate review:

```sh
python3 tests/file_workspaces_native.py \
  --binary dist/Polymath.app/Contents/MacOS/polymath \
  --only hash --timeout 600 --ack-idle
```

## Control and state boundaries

Only `app.utilities.open` (one initially empty selection per route), `app.utilities.inspect`, and the initial `app.window.show` are allowed API calls. Returning to a route uses actual dashboard controls. No API command computes, reads a local source, writes output, changes a native file draft or injects a drop.

Assertions use bounded `utilities.files` fields: selected count, result kind/count, immutable dataset ticket, filter status/count, exact decimal hex offset/window size, and publication metadata. No private paths, filenames, HMAC keys, file contents or unbounded arrays are requested through inspection. Exact result bytes come from explicit native Copy/Save, not generic automation output.

Save cancellation compares source/result identity rather than the transient operation generation. File pickers accept only paths below the new private run directory. The synthetic collision branch is the sole place that accepts a native Replace prompt; it targets a previously verified archive owned by that run and requires the application to refuse actual replacement. Unknown or non-unique dialogs abort before input.

The file-list clipboard helper snapshots all available data before mutation (32 items, 64 types/item, 16 MiB total), holds it in RAM, checks change counts, and restores only its own still-current write. An acknowledgement file contains only `restore`, never clipboard bytes; the subprocess also self-restores on its 30-second ceiling. Unrelated clipboard changes are left untouched and reported as failure. Prior data is never included in logs or receipts. Identical or adversarial concurrent updates remain subject to the underlying macOS pasteboard change-count limitations.

## Review notes and honest limits

- Hash and Compare native pickers, clipboard restoration, Save cancellation and exact output bytes passed. Folder panels, other AX editor labels and the AppKit collision sheet still require candidate verification; there are no guessed coordinates.
- Existing native input guards cannot safely automate a drag starting in Finder and ending in Polymath. The separate interactive drop scope preserves that boundary. A future automatic drag needs a dedicated test-owned drag source and a reviewed two-window input guard.
- A genuine display-filter worker failure has no safe deterministic public UI trigger. The harness clicks Retry filter only if a real failure occurs and marks recovery only after the expected rows return. Otherwise it does **not** claim native Retry coverage. `failed_filter_preserves_data_requires_retry_and_rejects_obsolete_errors` provides deterministic component coverage. No fake worker failure is injected through the API.
- The sparse test establishes accepted logical size and exact bounded navigation/export, not sustained physical gigabyte throughput. The sparse path is removed on completion; its allocation evidence stays in the report.
- ZIP output is independently parsed with Python's standard library without extracting it through Python. Only the app performs the extraction being tested. The fixture contains no encrypted, malformed or traversal entries; those retain separate core/host boundary tests.
- Each passing check and output SHA is recorded separately. A prepared harness, a successful import or a screenshot alone is never reported as full native acceptance.

## December 12 continuation

The first remaining-scope attempt (`run-caqd4_0o`) stopped after folder analysis reported an error; its pre-click screenshot did not capture the error text. A Size-only retry (`run-leowlrwn`) produced the correct eight bytes, two files and one empty folder, then the native guard rejected an offscreen pointer target. Neither run passed acceptance. The harness now captures operation errors and verifies an initial viewport wholly inside an active display. AST/help and pure geometry checks passed; the corrected native run remains pending.
