# Next YAML and SQL workspaces: independent research

Research date: 12 December 2026. Planning only: no tools registered, production files edited, packages installed, builds run or acceptance counts changed. The frozen inventory identifies four missing tools. Native workspaces must be original; reference layout, branding and implementation code are not a design or source template.

## Observed routes and controls

| Frozen ID | Hydrated public page | Initial operation |
|---|---|---|
| `yaml-formatter` | https://jellykit.site/tools/yaml-formatter/ | Format YAML |
| `yaml-json` | https://jellykit.site/tools/yaml-json/ | YAML → JSON |
| `sql-formatter` | https://jellykit.site/tools/sql-formatter/ | Format |
| `sql-minifier` | https://jellykit.site/tools/sql-minifier/ | Minify |

All pages were hydrated and interacted with in one owned isolated background page25. Browser-native form events used original small synthetic text. Copy and download methods were intercepted in that page; no OS clipboard, native dialog, download, SQL execution or user-file access occurred. Page25 was closed; pre-existing page11 was preserved. Each navigation logged a script404, but the editor and transformations hydrated and worked. SQL recomputation needed roughly450ms; initial120ms observations were stale and are not output conclusions.

## YAML capabilities

Both routes share **Format YAML / YAML → JSON / JSON → YAML**, indentation **2 / 4**, default2. **Sort keys** is unchecked by default, visible for YAML output, and sorts nested mappings recursively. It disappears for JSON output; observed JSON mapping order followed input even when sorting had previously been selected. Operation switches retain source, so switching to JSON input can correctly reveal a parse error until the input is changed. No schema selector, tabs, explicit Run, flow/block style, quote policy or comment-preservation control was observed.

Editable source and readonly result recompute live. Source labels follow YAML/JSON. Controls include Open file, Clear, Copy yaml/json and Download. A validity badge includes document count; invalid input shows a diagnostic, sometimes line/column, and clears/disables exports. Empty input asks for YAML and produces empty output. No explicit numeric input-size bound appears; marketing's device-memory claim is not a native implementation guarantee.

The file-input `accept` is empty. A synthetic `application/octet-stream` file named `synthetic.bin`, containing `flag: true\n`, imported correctly. This tests the DOM file-input path, not an OS picker. Copy exactly matched output. Downloads were `data.yaml` or `data.json`; YAML includes its serialized final LF, JSON does not. Blob MIME was not inspected. The source editor advertises paste/drop; actual drag-drop was not tested.

Observed semantics and failure cases:

- Multiple documents format with `---` separators; YAML→JSON returns an array of document values. A single scalar remains a scalar, not an array. Ordinary mappings/sequences and literal block strings work.
- The observed scalar behavior resembles the YAML JSON schema: `true`, `null`, `12`, `1.5` resolve to JSON values; `yes`, `on`, `012`, `0x10`, `.inf` and `2026-01-02` remain strings. Do not assume the cached Rust parser's default schema matches.
- Formatting removes comments and original quoting/flow style; anchors and aliases expand into ordinary values. The `<<` merge key remained a literal key, not an applied merge. `!!str 12` produced string `12`; unknown `!custom` rejected.
- Duplicate keys reject with location. Complex sequence mapping keys reject. Numeric key1 and quoted key`"1"` collide in the reference's object model and reject.
- Cyclic alias input rejected during JSON serialization. Alias-expansion/resource bounds were not stress-tested.
- **Do not reproduce precision loss:** `9007199254740993` became `9007199254740992`, from both YAML and JSON input.
- **Resolve rather than mimic empty-document semantics:** `---\n---\na: 1\n` became `["", {"a":1}]`; YAML empty documents should be handled under a documented schema, with a primary-spec fixture.

## SQL capabilities

Both routes expose **Format / Minify**, live source/result, Sample (visible on empty source), Open, Clear, Copy and Export, plus:

- Dialect default **Standard SQL**; thirteen options and exact observed IDs: Standard SQL=`sql`, PostgreSQL=`postgresql`, MySQL=`mysql`, MariaDB=`mariadb`, SQLite=`sqlite`, SQL Server (T-SQL)=`transactsql`, Oracle PL/SQL=`plsql`, BigQuery=`bigquery`, Snowflake=`snowflake`, Redshift=`redshift`, Spark SQL=`spark`, DuckDB=`duckdb`, Trino / Presto=`trino`.
- Keyword case **UPPER** default, **lower**, **Preserve**.
- Numeric indentation width default2, declared HTML min1/max8/step1; **Indent with tabs** defaultoff.
- **Dense operators (a=b)** defaultoff. All formatting options remain visible in Minify.
- Source/result display line numbers and highlighting. Result is readonly. Status reports Formatted/Minified and a character count; output length/status can lag temporarily during debounce.

Input accepts `.sql,text/plain` in the file chooser; actual SQL import and drop remain untested. Exports are `query.sql` for Format and `query.min.sql` for Minify, with exact Copy result and no appended LF in observed examples. Empty or parse-failed Format output disables Copy/Export. Format reports lexical errors with line/column, e.g. an unfinished quoted string. Formatting is not database semantic validation. Sample provides a multi-clause SELECT with JOIN/GROUP/HAVING/ORDER/LIMIT; the sample's text need not be copied.

Format changes keyword case and indentation, supports tabs and dense operators, and retains ordinary comments in examples. Example independently supplied `select a,b from t where a=1;` became clause-aligned uppercase SQL; tabs plus dense changed indentation and `a=1` while preserving literals. The full thirteen dialects were observed as controls; only lexical spot-checks were performed, not broad dialect conformance.

**Minifier defects observed; explicitly exclude from native behavior:**

| Synthetic input | Observed unsafe outcome |
|---|---|
| `select a/* note */b from t;` | `select ab from t;` changes token identity |
| `select 1 - -2, a / * b from t;` | `select 1--2,a/*b from t;` invents comments |
| PostgreSQL `select $tag$a  b -- c$tag$, $1::int;` | Output truncated inside dollar-quoted string |
| MySQL optimizer hint and `/*!40101 SET @x=1 */` | Both executable/hint comment forms removed |
| T-SQL statements separated by newline `GO` | `GO` joined onto one line |
| Unfinished SQL string in Minify | Accepted unchanged rather than diagnosed |

Minify also left lower-case `select` unchanged while UPPER was selected and densified operators while Dense was off. Thus some displayed controls are ineffective in the reference's Minify path. The native contract should define their effects clearly; do not claim matching an ineffective option or shrink away options silently.

## Proposed native execution contracts (not yet approved)

Use two original shared native workbenches, reusing the current source/result shell, visible diagnostics, exact-byte Copy/Save, independent operation drafts where input language changes, and explicit Run. Keep controls compact and structured, with desktop split/narrow stacked editors. No embedded rendered page, SQL execution, connection settings or network processing. Use synthetic original samples. Source/option edits invalidate result/export; cancelled Open/Save and errors preserve drafts. Bounds should be explicit (suggest256KiB input/1MiB output, depth/node/document/alias expansion budgets) and checked before expensive expansion; final budgets require engineering validation.

YAML parameters: `operation=Format YAML|YAML to JSON|JSON to YAML`, `indent=2|4`, `sort_keys=false|true`. Return exact text and `yaml|json`, with separate validity/document count/loss notices. Choose and name a schema; reference-compatible JSON scalar resolution is feasible only if supported explicitly. Preserve arbitrary-precision JSON numbers through `serde_json`'s existing arbitrary_precision feature; never deserialize through f64 silently. Reject unrepresentable tags, non-string keys/collisions, nonfinite values, duplicate keys and alias cycles with clear diagnostics, or define faithful YAML-only handling separately. Multi-document JSON array shape is required. Formatting that removes comments/anchor notation must explain that it serializes data rather than source-preserving formatting. A source-preserving YAML path would be better but is wider scope than cached serde_yaml serialization. Sorting must not alter array order or mutate input; decide Unicode ordering and stable duplicate handling before goldens.

SQL parameters: `mode=Format|Minify`, thirteen dialect IDs above, `keyword_case=Upper|Lower|Preserve`, `indent_width=1..8`, `tabs=false|true`, `dense_operators=false|true`. Return exact SQL text plus extension`sql`, separate notes and diagnostics. A source-span dialect-aware lexer must preserve literal/identifier spelling and placeholder tokens, dollar/quasi/triple/escaped strings, executable/hint comments and statement/batch boundaries. Keyword rewriting must target actual keywords, not quoted identifiers or strings. Minify may remove only harmless ordinary comments and whitespace, with separators preventing token fusion. Retain required newlines around `GO`, SQL-client directives and line comments. No claims of arbitrary-dialect semantic equivalence from generic regex transformations or AST serialization. Unknown dialect syntax should return a useful unsupported diagnostic or stay byte-exact with an explicit limitation. Full dialect syntax coverage remains an acceptance checklist, not achieved by listing thirteen dropdown entries.

## Cached foundations and dependency decision

Local cache inspected read-only (`~/.cargo/registry/src`); no installations/downloaded packages/builds:

| Foundation | Cache/license | Implication |
|---|---|---|
| `serde_yaml 0.9.34+deprecated` | Cached; MIT OR Apache-2.0 | Upstream source explicitly says no longer maintained. Supports values/documents/tags and a recursion check; loses source comments/style. Uses unsafe-libyaml internally. Default scalar schema, aliases/expansion, custom indentation and exact numeric representation require proof. Its optional `apply_merge` is not reference semantics. |
| `unsafe-libyaml 0.2.11` | Cached; MIT | Transpiled libyaml; transitive unsafe code is a dependency review issue. Do not introduce new production unsafe wrappers. |
| `serde_json` | Cached; local-tools already enables `arbitrary_precision` | Suitable exact JSON number foundation; ordering behavior must be selected explicitly. `indexmap2.14.2` cached. |
| SQL formatter/parser | No `sqlformat`, `sqlparser`, tree-sitter SQL or alternate YAML parser found cached | Cannot claim a dependency-free complete thirteen-dialect solution exists. |
| Python oracle libraries | `yaml`, `ruamel`, `sqlparse` absent | Standard-library JSON/decimal and SQLite remain possible small independent oracles. |

Public options examined, **not installed**:

- [sqlformat0.5.1 docs](https://docs.rs/sqlformat/latest/sqlformat/): formatter with indentation/case controls. [Dialect enum](https://docs.rs/sqlformat/latest/sqlformat/enum.Dialect.html) has only Generic/PostgreSql/SQLServer, so it is not full thirteen-dialect parity. It optionally substitutes query parameters—disable that for a formatter. Local `winnow1.0.4` and `unicode_categories0.1.1` exist. [Upstream Cargo metadata](https://raw.githubusercontent.com/shssoichiro/sqlformat-rs/master/Cargo.toml) reports MIT OR Apache-2.0, edition2024/MSRV1.86, but that fetched branch still says0.5.0; verify the selected release's own manifest/licenses before adoption.
- [sqlparser0.64.0](https://docs.rs/sqlparser/latest/sqlparser/) offers lexer/parser/source spans and more [dialects](https://docs.rs/sqlparser/latest/sqlparser/dialect/index.html). [Manifest](https://raw.githubusercontent.com/apache/datafusion-sqlparser-rs/main/Cargo.toml) is Apache-2.0 with LICENSE/NOTICE, std+recursive-protection default; `recursive` is not cached. Dialect list includes Oracle/Spark etc but no distinct MariaDB or Trino type. Exact mappings/extensions need tests. AST printing removes comments/normalizes spelling, so use spans/tokens rather than blindly round-trip its AST. New dependency/compile footprint should be approved within existing build/storage discipline.

Recommendation: YAML can be scoped around reviewed cached parsing plus an explicit exact-number/schema layer, but simple serde_yaml→serde_json conversion is insufficient. SQL should have a dependency/prototype gate before implementation promises: compare tokenized spans across all thirteen dialects and preservation examples first. Neither unavailable dependency should be fetched merely for this research handoff.

## Independent goldens and acceptance plan

1. YAML exact literals for all three operations × two routes,2/4 indentation, sortoff/on nested mappings, mixed sequences, root scalar/null/empty input, multi-doc output and document counts. Inspect loss notices separately from output.
2. Schema cases distinguish `yes/on/012/0x10/.inf/date` from JSON booleans/null/numbers; explicitly tagged strings; folded/literal scalars with chomping and Unicode. Decide empty-doc null and integer-key policy from [YAML1.2.2](https://yaml.org/spec/1.2.2/) before writing expected outputs. No copying of reference precision loss.
3. Numbers around2^53, signed64 limits, long decimal exponents and negative zero; independent Python integer/decimal/JSON string reasoning, not implementation-generated expected text. Duplicate/complex/colliding keys, unknown tags, malformed indentation, alias cycle/expansion, depth/node/document limits and invalid UTF-8 imports reject atomically.
4. SQL exact original examples for all thirteen dialects, Format/Minify, case choices, width1/2/4/8, tabs/dense and multiple statements. Include CASE/CTE/window/JOIN/group/having/DDL as layout cases; use original tiny inputs.
5. Preserve every dialect-specific string/identifier/placeholder, nested comments, `$tag$`, Oracle qquotes, MySQL version comments/hints, T-SQL GO lines, BigQuery raw/triple strings, Snowflake stage/identifier constructs, numeric literals and comment-adjacent token separators. Compare protected spans independently; check idempotence only as a secondary property.
6. Run a strictly synthetic read-only SELECT subset against Python stdlib in-memory SQLite for before/after equivalence. Never run user SQL or treat SQLite as a PostgreSQL/Oracle oracle. Other dialect tests need primary lexical specifications and independent token checks, not reference output blessed as truth. [PostgreSQL lexical rules](https://www.postgresql.org/docs/current/sql-syntax-lexical.html) and [MySQL comments](https://dev.mysql.com/doc/refman/8.4/en/comments.html) support the identified protections.
7. Native actions: edit source/options, run, exact Copy with RAM clipboard restoration, Open/Save cancel preserving state, save/reopen byte integrity; light/dark/narrow visual and keyboard/scroll checks. Expensive malformed/depth tests require time/memory bounds. Finish with signed runtime fixtures before any accepted-baseline change.

Unresolved: complete dialect grammar coverage; YAML schema/empty-doc and collision policy; unknown-tag/alias preservation vs serialization; exact comment-removal option for SQL; how Format handles dialect-specific client commands; numeric/line-end preservation; SQL importer/drop/export MIME; accessibility/mobile controls and large inputs. These are explicit next-contract decisions, not hidden implementation omissions. Current markup fixtures and global docs/counts were not modified by this research.
