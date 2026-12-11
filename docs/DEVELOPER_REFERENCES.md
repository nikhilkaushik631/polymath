# Developer references

Open **Utilities → Developer**, then choose a reference tile. Enter a query,
choose filters and press **Search references**. Leave the query empty to browse.
These Mac development tools use bundled data; searches never make network requests.
The signed development app is `dist/Polymath.app` (0.9.3/build71).
The installed app, current DMG and APK are separate deliveries.

| Tool | What to try |
| --- | --- |
| ASCII Table | Search `line feed`, or choose **Hexadecimal** and enter `41`. Browse all 128 codes or filter Control, Letters, Symbols, Digits, Printable or Whitespace. |
| HTTP Status Codes | Search `404` or select **5xx**. The 64-entry IANA snapshot retains official unused, obsolete and temporary status labels. |
| HTTP Headers Reference | Search `Content-Type`, or filter by purpose, direction and registry status. Copy an example as a complete `Name: value` line. |
| MIME Type Lookup | Look up `.pdf`, choose **Filename** for `report.pdf`, or use **Content-Type** for `text/plain; charset=utf-8`. The local catalogue contains 2,757 types, including alternative extension associations. |

## Read, copy and export

Results show individual entries with a concise explanation and an explicit copy
action. **Details** exposes additional fields and their copy controls. Large
results have Previous/Next entries controls; the whole form remains scrollable.
Tab moves through controls and Enter activates a focused button. Long values wrap
within the available space in both light and dark themes.

**Entries / JSON** changes the view without changing the result. **Copy** and
**Save** export all matching rows, including rows on other pages. Snapshot dates
and source references travel with the JSON. Header examples are illustrative
syntax; nothing is sent to a server. Control characters have visible labels;
the primary ASCII copy action is limited to printable characters.

## Inspect a file's content type

In MIME Type Lookup, choose **Inspect a file** or drop one file onto the active
tool. A worker reads at most 64 KiB from a regular file. The result distinguishes
signature evidence, parsed text, text heuristics, empty inputs and unknown bytes.
Filename extension suggestions are shown separately; they never override bytes.
Replacing an unsaved result asks inline first. Cancelling keeps existing work.

A prefix match does not validate a complete file. A ZIP signature alone cannot
identify an EPUB or Word document. Text heuristics can be compatible with more
specific text formats; a reported difference is a hint to investigate, not proof
that the extension is wrong. The tool does not upload, edit or execute the file.

## Verification and data updates

The [behavior contract](testing/developer-reference-contract.md) distinguishes
observed reference features from original Polymath improvements. The
[source manifest](testing/developer-reference-sources.json) records IANA and
MIT mime-db provenance. Maintainers can verify retained facts and deterministic
offline normalization with `python3 -B tests/developer_references_data.py`.

Run `cargo test --locked --offline -p polymath-local-tools` for core and independent
catalogue checks. `tests/developer_references_component.py` checks the actual
native result component and bounded file reader using a current core library.
Captures require visual review; component checks alone do not establish native
file-picker, installed-app or release acceptance.

The [current validation receipt](testing/developer-references-validation.json) records
core checks, full-host tests, reviewed captures and candidate-specific native results,
including earlier failed attempts and remaining release gates.

All four native query/search/copy/save/reopen workflows passed on that candidate,
with eight final light/dark screenshots reviewed. All 553 catalogue cases passed
on the same binary. Native dropdown coverage and the MIME inspection picker remain
limited as recorded in the receipt; the release DMG is still pending.
