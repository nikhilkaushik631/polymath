# Text and Data utility overlap review

Reviewed 2026-12-13 against the existing native Writer, Reader and Sheets workflows and the 71 manually enabled Utilities. This is a source audit, not a new runtime acceptance result. The manual decisions in `user-choices.json` remain authoritative; consolidating a duplicate dashboard entry must not disable the original module or shared engine.

## Exact duplicates within Utilities

These four entries can be removed from the Utilities catalogue while their complete functions remain in the canonical tool:

| Retire entry | Canonical tool and parameters | Evidence |
| --- | --- | --- |
| `camel-case` | `case-converter`, `case: "camelCase"` | `crates/local-tools/src/text.rs:1088` routes both through the same `change_case(input, "camel-case")`; identical text result and errors. |
| `csv-formatter` | `csv-delimiter-converter`, set `output_delimiter` equal to `delimiter` | `crates/local-tools/src/data.rs:1388` selects the same output delimiter; no formatter-specific transformation exists. |
| `csv-to-tsv` | `csv-delimiter-converter`, `delimiter: "Comma"`, `output_delimiter: "Tab"` | `crates/local-tools/src/data.rs:1427` selects the same comma parser, then `:1389` the same tab writer. |
| `tsv-to-csv` | `csv-delimiter-converter`, `delimiter: "Tab"`, `output_delimiter: "Comma"` | `crates/local-tools/src/data.rs:1428` selects the same tab parser, then `:1390` the same comma writer. |

All CSV variants share `read_table`, validation, `transform_table`, and `write_table`, including quoting, multiline cells, limits, output extensions and LF normalization. The converter supports Comma, Tab, Semicolon and Pipe (`data.rs:9`). Preserve discoverability using the retired names as search aliases or explicit descriptions of the canonical tools.

The existing catalogue fixtures include one exact-output case for each of these six IDs (four retired plus two canonical). Inspection via `tests/utilities_catalogue_smoke.py::load_catalogues` validated their schemas: camel casing, CRLF normalization, delimiter quoting and embedded newlines. **These fixtures were inspected, not executed against a running binary in this audit.** Before delivery, replay each retired fixture through its canonical parameter mapping and compare both output text and extension; add all four delimiter identities, malformed tables and Unicode case input.

## Similar existing-module actions that are not complete duplicates

| Utilities retained | Existing action and evidence | Missing parity |
| --- | --- | --- |
| `case-converter` | Writer Home → Change Case, `../writer/crates/ui-egui/src/ribbon/home.rs:208`; `../writer/crates/engine/src/cmd/format.rs:120` | Writer offers sentence/lower/upper/title/toggle. Utilities additionally offers camel/Pascal/snake/kebab/constant/dot/path modes (`text.rs:25`). |
| `character-counter` | Writer Review → Word Count, `../writer/crates/ui-egui/src/dialogs/dialogs_view.rs:57`; command implementation `../writer/crates/engine/src/cmd/review/proofing.rs:3` | Utility separately reports graphemes, Unicode scalars, UTF-8 bytes and non-whitespace graphemes (`text.rs:1110`). Writer's document counts do not expose those metrics. |
| `bold-text-generator`, `bubble-text`, `cursive-text-generator` | Writer font styling | Utilities transform the actual Unicode characters (`text.rs:1069`, `text_extra.rs:323`), not document font attributes. Plain-text output survives copying without rich styling. |
| `duplicate-word-finder`, `repeated-phrase-finder`, `extract-emails`, `shuffle-lines`, `caption-formatter` | Writer search/proofing/captions; Reader text search | No equivalent command workflow found. Utilities provide frequency reports (`text.rs:1188`), extraction (`text.rs:809`), line permutation (`developer.rs:685`), and social-caption hashtag relocation/deduplication (`social.rs:271`). Writer figure captions are a different feature. |
| `json-formatter`, `yaml-formatter` | Reader source preview, `src/source_view.rs:732` | Reader is explicitly read-only; syntax highlighting is not formatting/normalization. |
| `csv-to-json`, `json-to-csv` | Sheets JSON import/export, `../sheets/crates/engine/src/io.rs:323` and `:538` | Sheets reads/writes its native workbook schema. Utilities converts arbitrary row-object JSON and delimited text, preserving string identifiers. |
| `csv-delimiter-converter` | Sheets Open/Save As and engine CSV/TSV serialization | Visible Save As types are only xlsx/csv/html/pdf (`../sheets/crates/ui-egui/src/backstage.rs:160`). The engine supports TSV but defaults to value parsing (`../sheets/crates/engine/src/io.rs:347`); no UI caller of `csvAsText` was found. This does not provide the converter's lossless four-delimiter workflow. |
| `csv-cleaner`, `csv-duplicates` | Sheets Data → Remove Duplicates, `../sheets/crates/engine/src/cmd/data.rs:80` | Cleaner also optionally trims cells and removes empty rows (`data.rs:199`). Duplicate Row Finder also returns all duplicate rows, repeated copies or unique-only rows (`data.rs:247`), rather than only deleting repeats. These two utility tools overlap in one mode but neither wholly replaces the other. |
| `csv-validator`, `csv-analyzer` | Reader table preview and Sheets import | Utilities validate quoting, row widths and headers, or report missing/distinct values and text lengths per column (`data.rs:179`, `:185`). Displaying/importing a table or manually writing formulas is not the same existing workflow. |

No complete Text/Data duplication with an existing document module was established. Keep original module actions available. No application code, builds, GUI sessions or user documents were changed during this review.
