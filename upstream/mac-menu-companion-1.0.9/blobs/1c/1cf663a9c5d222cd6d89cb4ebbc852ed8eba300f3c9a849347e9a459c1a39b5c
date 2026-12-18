# Polymath Slides upstream integrations — December 2026

These are focused adaptations onto Polymath's pinned Slides engine, preserving
its existing native UI, single-window presentation policy and local-only operation.
They do not move the checkout to the latest upstream framework.

| Upstream commit | Integrated behavior | Regression coverage |
| --- | --- | --- |
| `24074e4126ce2803c337318a7b447bd9cc2fbe65` | Shift-drag retains all selected movable pictures and constrains their movement; Shift-click deselects on release. Cancel preserves selection and one Undo restores a drag. | `shift_before_pointer_down_moves_both_selected_pictures`; `shift_click_deselects_on_release_and_cancel_keeps_the_selection` |
| `cf3aa057cd78d4733ff05956a93573c1653ad509` | Forward input during a slide transition first finishes that transition. Applied to keyboard, canvas click, wheel, desktop/phone toolbar Next and presenter Next. | `a_click_during_a_transition_only_finishes_it` |
| `9a978032757c7daf027a41c120355075a07d3ae1` | Cutting a transition starts its deferred automatic entrance and media clock immediately, retaining authored delay. On Click animations still wait. | `cutting_a_transition_starts_the_deferred_entrance_and_media_clock` |
| `1ccf0828b349b170f78e9f9d145484b59fb944af` | Find highlights the current matched word on the slide using theme tokens. It keeps search focus, does not enter editing, and clears stale highlights after query/document/slide changes or dialog dismissal. | `canvas::find::tests`; `dialogs::find::tests` |

Find uses Polymath's existing native dialog and canvas, with an accessible search
label and no new framework dependency. Like upstream, it deliberately omits exact
word highlights for notes, hidden/grouped shapes, warped/projected text and text
containing displayed fields whose stored character offsets are unreliable. Search
still finds those occurrences through its existing navigation/status behavior.

Seven focused Slides regressions passed in the combined-app validation run.
The signed 1.0.2/build82 candidate passed light/dark Find rendering, preserved the
document and both matches through PPTX save/reopen, and passed four native Escape
and End Show cases without minimizing or closing the app. A separate presenter
window still needs a second physical display for acceptance. See the host's
`docs/upstream-december/` receipts for exact scope and delivery status.
