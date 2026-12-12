# YAML, JSON and SQL source tools

Four source registrations add **YAML Formatter**, **YAML / JSON Converter**,
**SQL Formatter** and **SQL Minifier**. YAML tools belong to **Utilities → Data**;
SQL tools belong to **Utilities → Code & web** (the Developer registry group).
The core passed 319 unit tests and all 124 positive/27 rejection fixtures.
The app passed 46 UI tests, including all 267 registered forms, and review of
80 light/dark, desktop/narrow captures. The signed development candidate now
contains 267 Utilities and passed all 1,057 runtime cases. All four routes also
passed 24 distinct native Open/Copy/Save/cancel/reopen checks, using synthetic
files and seeded initial options. Interrupted harness runs remain recorded
separately. Delivered-release acceptance remains pending in the
[validation record](testing/structured-formatters-validation.json).
The accepted inventory baseline remains 202/548.

## YAML and JSON

Both YAML routes offer **Format YAML**, **YAML to JSON** and **JSON to YAML**.
Choose **2** or **4 spaces**. **Sort YAML keys** recursively sorts mappings when
producing YAML; it does not reorder JSON output. YAML and JSON input drafts are
kept separately in the native workspace.

This is **data formatting**, not preservation of the original YAML document.
Comments, anchor notation, quotation style and flow layout are discarded.
Aliases expand within checked limits; merge keys remain ordinary data.
JSON-compatible `true`, `false`, `null` and number spellings retain their types.
Other plain YAML values, including `yes`, `on`, dates and `.nan`/`.inf`, remain strings.
Numbers keep exact JSON spelling rather than passing through floating point.

A YAML stream can contain up to 128 documents. Converting one document produces
its JSON value; several documents produce an array of their values. Formatting
YAML retains document separation with `---`. Empty source produces empty output;
an explicit null document remains distinct from empty input. JSON input accepts
one complete JSON value. Duplicate decoded keys, non-string mapping keys, cyclic
aliases and unsupported tags reject with an error. Invalid JSON numeric values reject. The
standard `!!str` scalar tag is supported.

## SQL

Both SQL routes expose **Format** and **Minify**, **Upper / Lower / Preserve**
keyword case, indentation width **1–8**, tabs and compact operators. Indentation
controls apply to formatted layout. Select the dialect explicitly:

| Stable value | Display name |
| --- | --- |
| `sql` | Standard SQL |
| `postgresql` | PostgreSQL |
| `mysql` / `mariadb` | MySQL / MariaDB |
| `sqlite` | SQLite |
| `transactsql` | SQL Server (T-SQL) |
| `plsql` | Oracle PL/SQL |
| `bigquery` | BigQuery |
| `snowflake` | Snowflake |
| `redshift` | Amazon Redshift |
| `spark` | Spark SQL |
| `duckdb` | DuckDB |
| `trino` | Trino / Presto |

These are dialect-specific lexical policies, not complete server grammar
validation. Protected literal, identifier and meaningful-comment bytes are
retained. A second tokenization checks the result against the source before
returning it. Minification removes ordinary comments and optional layout while
keeping semantic hints and necessary token separators. Batch separators can
keep minified output multiline. SQL is never connected to a database or executed.

Basic Oracle and T-SQL procedural blocks receive actual structural indentation:
BEGIN/END, conditional branches, loops and common declarations. Arbitrary stored
program syntax is not promised. COPY FROM STDIN data, DELIMITER scripts, unsupported
client directives and unsupported lexical forms reject. Format also rejects
exception-handler layout and unsupported procedural structures rather than
returning a partial transformation. Keyword coverage is
conservative. MariaDB and Trino use explicit lexical adapters; server modes and
complete grammar coverage remain outside this contract.

## Files, results and limits

The native workflow uses **Open**, explicit Format/Convert/Minify actions,
**Copy result**, **Save result** and **Clear source**. Imports accept UTF-8 up to
**256 KiB**; output is bounded to **1 MiB**. Results are inert source text, never
rendered or executed. Copy and Save use the complete result without adding an
export newline; the on-screen preview is bounded to 16 KiB. Source or option
changes invalidate old exports. Replacement and clearing use confirmation;
cancelling a file picker retains the draft.

YAML additionally bounds collection depth to 128, parser events to 200,000,
expanded nodes to 100,000 and alias references to 10,000. SQL bounds nesting to
128 and tokens to 100,000. Its tokenizer materializes a bounded-input token list
before the token-count check; the layout time budget is not an end-to-end parser
deadline. Errors retain input and do not expose partial results.

The [shared catalogue](testing/utilities-structured-formatters.json) contains
124 independently authored positive cases and 27 rejection cases. These fixtures
and unit checks do not establish native file-picker, clipboard, accessibility,
mobile, Windows or delivered-DMG acceptance. Package collection includes the
locked YAML/SQL dependency license texts and SQLParser's Apache notice.

## Repeat the checks

Run from the app checkout, with one Cargo command at a time:

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline -p polymath-local-tools --test structured_formatters_catalogue
./packaging/verify.sh quick
python3 tests/packaging_license_manifest.py --output artifacts/license-refresh-check.json
python3 tests/utilities_catalogue_smoke.py --binary dist/Polymath.app/Contents/MacOS/Polymath
```

The license check uses disposable scratch storage and preserves existing receipt
paths. Choose a new output path for a repeat. The runtime check uses an existing
candidate and private test data. For real Open/Copy/Save/cancel/reopen checks,
run `tests/structured_formatters_native.py --binary <candidate> --only all`
only while the Mac is available for guarded mouse and keyboard input.
