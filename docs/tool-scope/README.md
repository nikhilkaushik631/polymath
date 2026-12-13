# Selected tool scope

The [user decision snapshot](user-choices.json), exported on 13 December 2026,
is authoritative: **341 rejected, 10 kept, 197 pending** out of 548 inventory IDs.
It supersedes the earlier plan to implement every inventory tool. Do not change
this snapshot to record implementation progress or inferred duplicate decisions.

## Decision rules

- **Reject:** remove the dedicated tool entry from menus/search and refuse direct
  selection or execution. Do not implement or rebuild it.
- **Keep:** reuse an existing workflow where it meets the need; implement only
  verified gaps, with focused tests and an accessible entry point.
- **Pending:** no new implementation is authorized. Existing entries remain
  available until the user decides; pending does not mean approved or completed.

Shared engines, generic Reader/editor operations, file-format support and user
documents remain intact. Existing business draft files can still be opened and
edited with their undo history; rejected document generators cannot create new
drafts through their dedicated tool entry. PDF fullscreen remains available.

## Applied source scope

| Surface | Before | Removed entries | Remaining entries |
| --- | ---: | ---: | ---: |
| Utilities | 291 | 220 | 71 |
| Images tools | 41 | 14 | 27 |
| Media tools | 36 | 15 | 21 |
| PDF task directory | 23 | 8 | 15 (13 runnable) |
| Business document generators | 10 | 9 | 1 |

These are entry-point counts, not completed-feature or release counts. Two
remaining PDF entries still require confirmation workflows. The 341 rejected
inventory IDs also include tools without an existing dedicated entry.

## Ten retained tools

| Tool ID | Next action |
| --- | --- |
| `gif-maker` | Compare with existing `gif-maker-media`; reuse the images-to-GIF workflow if it meets the requested behavior. Alias parity remains unverified. |
| `photo-to-sketch` | Reuse the Images pencil-sketch effect; verify the retained entry and output. |
| `pdf-presentation` | Reuse Reader fullscreen and keyboard navigation. |
| `json-formatter` | Reuse the Utilities formatter. |
| `http-client` | Reuse the existing request workspace. |
| `javascript-playground` | A dedicated workflow is a gap; define execution and resource limits before implementation. |
| `file-inspector` | Existing format detection is partial; verify required content inspection before extending it. |
| `folder-inspector` | Reuse Folder Overview. |
| `hex-viewer` | Reuse the paged Hex Viewer. |
| `add-days` | Reuse the date arithmetic tool. |

## Verification status

The emitted Mac candidate passes 273 retained Utilities cases, 469 rejected-route
checks and 12 focused native component tests. Browser review passes 14 checks;
the scope predicate matches all 548 exported decisions. See
[current validation and limitations](VALIDATION.md).

The follow-up offline development build completed. The signed **0.9.5/build 73**
app and verified DMG are delivered; see the [delivery receipt](../validation/macos-0.9.5.json).
Optimized-release and comprehensive UI/security acceptance remain pending.
Historical interrupted-build receipts remain evidence for their recorded snapshots.
The old 202/548 baseline is not a target for this reduced selection.
