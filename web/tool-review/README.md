# Polymath tool selector

A standalone browser dashboard for choosing which tools belong in Polymath.
All **548 names** from the frozen research inventory appear in **12 categories**.
This is a review board; a Keep decision does not imply implementation or install anything.

Open `index.html` directly in a browser, or run from this directory:

```sh
python3 -m http.server 8791 --bind 127.0.0.1
```

Visit `http://127.0.0.1:8791`. No dependencies, compilation, account, external
assets or network API are needed. Keep using the same browser and address to
retain its saved choices. Export JSON before clearing browser storage or moving
between `file://` and localhost; use Import choices to restore it.

- Rejected cards are hidden by default; choose Reject or All decisions to review them.
- Search names/categories, filter decisions, and sort the catalogue.
- Keep or Reject each tool; Reset returns it to review.
- Bulk choices apply to the matching filter after confirmation.
- Undo reverses the last change, including a bulk change.
- Export choices saves all decisions as JSON; CSV is available at the bottom.
- Every control supports keyboard focus. `/` focuses search outside text fields.
- Appearance switches between light and dark themes.

`catalogue.js` contains exact source IDs/names and category labels. Each tool has an original explanation of its intended function, not a claim of shipped
implementation. `all-tools.html` provides the complete readable reference list.
Regenerate or verify from the repository root:

```sh
python3 web/tool-review/generate_catalogue.py
python3 web/tool-review/generate_catalogue.py --check
node --check web/tool-review/app.js
```

Manual acceptance: mark two tools differently, reload, filter each decision,
undo a confirmed bulk action, cancel another, export/import JSON, and verify the
548-entry CSV. Review at desktop and 375px width in both themes. Stored decisions
are local to this browser; export a copy for handing the approved scope back to
the development workflow.

Browser verification passed 14 checks, including reload persistence, bulk cancel/undo,
548-row JSON/CSV round trips, the authoritative 341 Reject / 10 Keep / 197 Pending import, invalid imports, and desktop/mobile overflow in both
themes. See `validation.json`. `verify-browser.mjs` repeats these checks against a
local Chrome debugging port in a fresh isolated browser context, using Node built-ins.
No existing browser tabs or review choices are modified by that script.
