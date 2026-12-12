# YAML and SQL formatter contract

These four source-candidate tools use the unchanged [independent catalogue](utilities-structured-formatters.json): 124 exact positive cases and 27 rejection cases. The [provenance manifest](structured-formatters-provenance.json) records the frozen bytes, original authorship and remaining validation gates. Registration and passing fixtures do not imply release acceptance or complete SQL dialect conformance.

## YAML data formatting and conversion

`yaml-formatter` defaults to **Format YAML**; `yaml-json` defaults to **YAML to JSON**. Both offer Format YAML, YAML to JSON and JSON to YAML, indentation of 2 or 4 spaces, and optional recursive key sorting. Sorting applies only to YAML output and never reorders arrays; JSON output preserves mapping order.

This is data serialization. A visible note discloses loss of comments, anchor notation, scalar style and flow layout. JSON-compatible scalar rules recognize lowercase `true`, `false`, `null` and exact JSON number grammar. Other plain values, including `yes`, `on`, `012`, dates and `.inf`, stay strings. Numeric spelling, large integers, exponents and negative zero remain exact without floating-point conversion. Quoted and block scalars are strings; `!!str` is supported. Other tags, duplicate decoded keys and nonstring mapping keys reject. Merge keys are ordinary string data. Acyclic aliases expand within checked budgets; cycles and aliases across documents reject.

Canonical YAML uses block collections, inline empty `[]`/`{}`, and one final LF for nonempty output. Plain strings are restricted to `[A-Za-z_][A-Za-z0-9_]*` when JSON-schema resolution remains a string; all others use JSON double-quoted escaping with literal Unicode. Resolved block/folded text follows this same rule. Multiple YAML documents are separated by `---`; conversion to JSON produces an array of documents. One document keeps its root type. JSON arrays remain one YAML document. JSON output has no added final LF. Exactly empty input returns an empty file and zero documents; an empty YAML document becomes null.

## SQL source formatting

`sql-formatter` defaults to **Format** and `sql-minifier` to **Minify**. Both expose these stable dialect IDs: `sql`, `postgresql`, `mysql`, `mariadb`, `sqlite`, `transactsql`, `plsql`, `bigquery`, `snowflake`, `redshift`, `spark`, `duckdb`, `trino`. Other controls are Upper/Lower/Preserve keyword case, indentation width 1–8 (default 2), tabs and compact operators.

Formatting is bounded lexical/layout work, not database validation or execution. Preserve identifiers, parameters, literals, protected comments and meaningful line boundaries. Minification removes ordinary comments and dispensable whitespace without merging tokens or changing operators. Keyword casing applies in both modes. The output need not be one line when line breaks carry semantics. No final LF is invented; existing required delimiter newlines remain.

Common Oracle and T-SQL block layouts are covered by the [procedural contract](structured-formatters-provenance/next-yaml-sql/procedural-scope.md). The thirteen procedural examples do not establish arbitrary stored-program grammar support. MySQL `DELIMITER` scripts and PostgreSQL `COPY FROM STDIN` data explicitly reject in both modes, without partial output. Unsupported grammar must not silently yield a lossy transformation.

## Bounds, native state and export

Input is limited to 256 KiB of UTF-8, output to 1 MiB and source/data nesting to 128. YAML additionally bounds source/expanded nodes at 100,000, events at 200,000, documents at 128 and alias references at 10,000. SQL bounds tokens at 100,000 and checks a layout time budget. Individual option values fit within 128 bytes. These source-tool limits are unrelated to streaming audio/video file limits.

Open and Save are explicit local file actions. Errors return no partial result. Source or option edits disable stale Copy/Save; cancellation preserves drafts. Notes stay outside output bytes. Copy and Save use the full result with `yaml`, `json` or `sql` extension, even when the editor shows a bounded preview. Core tests cannot establish keyboard accessibility, visual layout, picker behavior or packaged runtime success; those require separate native checks.

## Independent verification

The original [fixture generator](structured-formatters-provenance/next-yaml-sql/generate-fixtures.py), [frozen proposal](structured-formatters-provenance/next-yaml-sql/contract.md), research and SQLite oracle are archived unchanged. Their historical draft labels describe when they were authored, not current execution results. The SQLite receipt covers eight literal, table-free SELECT pairs only; it did not use production output and cannot prove other dialects.

To reproduce fixture authorship, copy the archived generator to a temporary directory and run it there; it writes `fixtures.json` beside itself. Its output must match the published SHA-256 `4d1c0e16e0c8d56d21325fb45d972d4ab5972cc1da86a0e750be0286fdf9f886`. Do not regenerate expectations from the application.

With the shared single-compiler slot available, run:

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline -p polymath-local-tools --test structured_formatters_catalogue --test catalogue_coverage --test everyday_helpers_catalogue
```

The harness checks exact text/extension/UTF-8 counts, all rejection cases, formatting stability, every YAML operation on both routes and both SQL modes across all thirteen dialects. Integration results must be recorded separately after execution.
