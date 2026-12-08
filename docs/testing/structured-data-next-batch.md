# Structured-data tools: source audit and next batch

Reviewed 9 December 2026 against the [548-ID tracker](../TOOLS_PROGRESS.md),
current Rust source, workspace lockfile and local parser cache. This is a
proposal: no dependencies were added, no tools implemented and no builds run.

## Remaining scope

Twelve IDs concern JSON, CSV, XML, YAML or SQL:

| IDs | Existing foundation | Recommended next step |
| --- | --- | --- |
| `json-viewer`, `json-studio` | Reader syntax preview; Utilities JSON validation, formatting, paths and transformations | Add a real bounded tree/selection workflow before counting either ID; another formatter alias is insufficient. |
| `csv-chart`, `csv-studio` | Sheets table/chart editing and Utilities CSV operations | Integrate with Sheets for visual tables, selection and chart/export workflows. |
| `mock-json`, `mock-csv` | Existing JSON/CSV writers and OS randomness | Small native generator batch with explicit schema, reproducible sequence mode and output budgets. |
| `xml-validator`, `xml-formatter` | Cached XML parsers already used elsewhere in the app | Small native XML batch with strict well-formedness, bounded parsing and conservative whitespace rules. |
| `yaml-formatter`, `yaml-json` | Cached YAML deserializer; no dedicated workflow | Defer until parser maintenance, duplicate-key/tag/alias rules and lossless number policy are resolved. |
| `sql-formatter`, `sql-minifier` | SQL INSERT/IN generators only; no cached SQL parser found | Defer dialect-sensitive rewriting until a parser/tokenizer is selected and tested. |

No TOML-specific ID exists in the current reference inventory. Reader highlighting
and cached TOML parsers do not add a completed inventory tool.

## Cached parser evidence

Versions below come from the local registry source and `Cargo.lock`, not a claim
about the latest published release or current advisory status.

| Parser | Available evidence | Integration implications |
| --- | --- | --- |
| `quick-xml` | Cached and locked: 0.38.4, 0.41.0, 0.42.0; app directly uses 0.38.4 | Reuse a workspace version after explicit local-tools dependency wiring. Event parsing alone is not complete XML namespace/document validation. Writer indentation uses heuristics; do not blindly reindent mixed content. |
| `roxmltree` | Cached and locked: 0.20.0, 0.21.2; app directly uses 0.20 | Suitable well-formedness/namespace checker. Set a node limit explicitly; the default is effectively unlimited. Disable DTDs and install no external entity resolver. |
| `serde_yaml` | Cached/locked 0.9.34+deprecated; its README states it is no longer maintained; depends on `unsafe-libyaml` | Do not choose it merely because it builds offline. Deserializer has a depth limit, but alias expansion and scalar conversion require separate bounded tests and a deliberate maintenance decision. |
| `toml`, `toml_edit` | Locked/cached 1.1.6+spec-1.1.0 and 0.25.15+spec-1.1.0; older 0.8.23/0.22.27 also cached | `toml_edit` offers syntax-preserving editing if a future TOML tool is explicitly scoped; JSON conversion must handle datetime and numeric differences. |
| SQL parser/formatter | No `sqlparser` or `sqlformat` lock entry or cached source found | Existing SQL string generation does not justify a formatter/minifier. |

Cache root: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.
Relevant XML implementation evidence is `roxmltree-0.21.2/src/parse.rs`
(`ParsingOptions`) and `quick-xml-0.42.0/src/writer.rs` (indentation heuristics).
The exact chosen workspace versions need their own API check before coding.

## Recommended four-tool batch

1. **XML Validator (`xml-validator`).** Return a concise validity/root/node report
   or line/column error. Accept UTF-8 XML 1.0 only, one document/root, no DTD or
   external entity resolution. Cap input at 1 MiB, nesting at 128 and nodes at
   20,000. Preflight nesting with events before building a tree. Explicitly reject
   every DOCTYPE, including empty forms (parser DTD settings can allow these).
   Test duplicate attributes, undeclared prefixes, mismatched tags, invalid
   references, multiple roots, legal comments/CDATA and a depth-limit boundary.
2. **XML Formatter (`xml-formatter`).** Use the same validation. Offer indentation
   2/4 spaces or tabs. Preserve comments, declaration, processing instructions,
   attribute values, entities and CDATA. Preserve mixed-content and inherited
   `xml:space="preserve"` subtrees byte-for-byte; only reindent eligible
   element-only layout. Document that layout whitespace changes there. Use a
   bounded writer and compare parsed content before/after; never implement this
   with regex or unconditionally enable writer indentation. Fixtures must include
   `<p>Hello <b>world</b>!</p>` and significant whitespace around inline nodes.
3. **Mock JSON Generator (`mock-json`).** Schema as an ordered array of field
   descriptors; unique nonempty names, explicit type/options and 1–1,000 rows.
   Start with sequence integers, literal strings/booleans/null and optional bounded
   random integers. Use checked arithmetic, exact integer serialization and
   synthetic data only. Reject unknown types/keys rather than inventing values.
   Bound fields (64), expanded strings and final output before generation.
4. **Mock CSV Generator (`mock-csv`).** Reuse the generator schema/row engine with
   CSV quoting and configurable comma/tab/semicolon delimiter. Require scalar
   fields, explicit null-cell representation and an optional spreadsheet-formula
   safety mode. Explain when that mode prefixes literal text. Preserve leading
   zeros and test quotes, commas, CRLF/newlines and dangerous spreadsheet prefixes.

The two generators can reuse current dependencies. The XML pair needs explicit
parser dependency wiring, preferably matching app versions already in the cache;
that has not been performed in this audit. Each tool needs shared positive
fixtures, negative/boundary tests and UI/platform acceptance before delivery.

## Why YAML and SQL come later

YAML-to-JSON must reject or explicitly represent non-string keys, duplicate keys,
custom tags, nonfinite numbers and integers outside the chosen exact range.
Aliases must be bounded before expansion, and multi-document streams require an
explicit policy. YAML formatting through a value tree discards comments and
quoting/style; it must not be described as source-preserving formatting.

SQL minification must preserve dialect-specific strings, quoted identifiers,
comments/hints, token boundaries and statement delimiters. Generic whitespace
replacement can turn `1 - -2` into a comment or alter dollar-quoted bodies. Require
an explicit dialect and lexer/parser-based token-equivalence fixtures; never
execute SQL as part of a formatting operation.
