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
| Utilities | 291 | 220 rejected + 4 consolidated | 67 |
| Images tools | 41 | 14 | 27 |
| Media tools | 36 | 15 | 21 |
| PDF task directory | 23 | 8 | 15 (13 runnable) |
| Business document generators | 10 | 9 | 1 |

Four duplicate Utilities are consolidated into existing Case Converter and CSV
Delimiter Converter workflows. The [separate manifest](utility-consolidation.json)
records the mappings; the original manual-choice snapshot is unchanged. Search
aliases and saved favorites/recent entries point to the existing tools. Audits of
the original modules found no further complete equivalent among the retained
Utilities; partial overlap is not sufficient to retire a workflow.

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

The signed **0.9.6/build74** app passed 273 cases across 67 retained Utilities and
477 rejected-route checks, plus focused native UI/document checks. The installed
app verified with no TCP listener. Earlier scope verification includes 12 focused
component tests, 14 browser checks and exact matching of all 548 decisions. See
[current validation and limitations](VALIDATION.md).

The final native sidebar and **0.9.6/build74** app/DMG were verified and delivered
on **14 December 2026**. Categories scroll independently, workspace links stay
fixed and short-window menus are bounded. All 1,353 mounted files match the
installed app; see the [delivery receipt](../validation/macos-0.9.6.json).
Optimized-release, comprehensive UI and full security acceptance remain pending.
Historical interrupted-build receipts remain evidence for their recorded snapshots.
The old 202/548 baseline is not a target for this reduced selection.
