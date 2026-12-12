# YAML/SQL dependency decision — planning addendum

12 December2026. Read-only research; no dependency download/install, compilation, implementation or registration. This supplements [the hydrated capability inventory](next-yaml-sql-research.md). All reference controls remain in scope: YAML three operations,2/4 indentation, recursive key sorting and multiple documents; SQL Format/Minify,13 dialects, three keyword cases, width1–8, tabs, dense operators and file/copy/export actions.

## Recommended gate

Prototype **yaml-rust2's low-level events plus an original bounded data emitter**, and **sqlparser's raw source spans plus an original formatter/minifier**. These are preferred candidates, not approved dependencies or verified implementations. Do not adopt serde_yaml just because it is cached, or treat sqlformat's three dialect enums as thirteen-dialect support. Keep dependency acquisition, licenses and measured build/storage cost as a separate root-controlled step.

### YAML

Cached `serde_yaml0.9.34+deprecated` exposes `Deserializer::from_str`, iteration over documents, `Value::deserialize`, `Serializer::new`, `to_string` and `Value::apply_merge`. It has an internal128-level deserialization limit, but no public indentation-width setting was found in its serializer API. Its materialized numeric values and default scalar resolution do not establish the required JSON-schema/exact-number behavior. It loses comments/source style and is explicitly unmaintained. Source licenses: MIT OR Apache-2.0, with MIT `unsafe-libyaml0.2.11`. Applying merge keys would differ from observed reference behavior. These are reasons against building the new feature directly around it, not an allegation that every existing use is broken.

[Yaml-rust2](https://docs.rs/crate/yaml-rust2/latest)0.13.2 is a pure-Rust parser receiving basic maintenance with a stable API; new-feature work moved toward Saphyr. Its [manifest](https://raw.githubusercontent.com/Ethiraric/yaml-rust2/master/Cargo.toml) specifies MIT OR Apache-2.0, Rust1.85/edition2024, `arraydeque0.5.1`, `hashlink0.12.1` and optional `encoding_rs`. The package is not cached. UTF-8-only app imports can use `default-features=false`; do not add broader encoding support without an explicit contract.

Concrete [parser API](https://docs.rs/yaml-rust2/latest/yaml_rust2/parser/struct.Parser.html): `Parser::new_from_str(source)`, incremental `next_token()` yielding event/marker results, or `load(&mut receiver, true)` for multiple documents. Prefer incremental iteration for event/document/depth budgets. Keep nonstandard cross-document tag retention disabled. [Scalar events](https://docs.rs/yaml-rust2/latest/yaml_rust2/parser/enum.Event.html) retain scalar text, style, anchor ID and optional tag; alias events reference anchor IDs. This allows an original exact-decimal/schema resolver and bounded alias graph before expansion, instead of passing through floating point.

`YamlLoader::load_from_str` is convenient but materializes values before our independent duplicate/alias/numeric policies. The public [YamlEmitter](https://docs.rs/yaml-rust2/latest/yaml_rust2/emitter/struct.YamlEmitter.html) offers `new`, `dump`, `compact`, `multiline_strings`; no public2/4 indentation setter appears. Its [source](https://raw.githubusercontent.com/Ethiraric/yaml-rust2/master/src/emitter.rs) keeps `best_indent` private. Therefore use an original deterministic bounded emitter for the JSON-compatible graph, rather than postprocessing whitespace in serialized block scalars. Event APIs do not preserve comments: label this as data formatting/conversion, with a visible loss notice. Source-preserving YAML editing is a separate capability.

### SQL

Preferred candidate: [sqlparser0.64.0](https://docs.rs/sqlparser/latest/sqlparser/) under Apache-2.0; ship its LICENSE and NOTICE. It is not cached. The [manifest](https://raw.githubusercontent.com/apache/datafusion-sqlparser-rs/main/Cargo.toml) enables std+recursive-protection by default and depends on log plus optional recursive. For a tokenizer-only prototype, consider `default-features=false, features=["std"]`; this avoids the uncached recursive package but requires our explicit token/depth/time guards. If AST validation is later used, reassess recursion protection rather than silently disabling it.

Concrete [tokenizer API](https://docs.rs/sqlparser/latest/sqlparser/tokenizer/struct.Tokenizer.html): `Tokenizer::new(&dialect, source).with_unescape(false).tokenize_with_location()` returns `Result<Vec<TokenWithSpan>, TokenizerError>`. Its buffer-writing API can leave partial tokens on failure; discard them atomically. [TokenWithSpan](https://docs.rs/sqlparser/latest/sqlparser/tokenizer/struct.TokenWithSpan.html) has token and start/end location span. Convert positions to original UTF-8 byte slices with explicit Unicode/CRLF tests; never reconstruct literals via `Display` and assume byte identity. [Parser](https://docs.rs/sqlparser/latest/sqlparser/parser/struct.Parser.html) offers `new`, `with_recursion_limit`, `try_with_sql`, `parse_statements`; parser success is optional evidence, not required to normalize every valid dialect/client script through an AST.

Required mapping and gaps, based on the public [dialect catalogue](https://docs.rs/sqlparser/latest/sqlparser/dialect/index.html):

| Reference dialect | Candidate foundation | Required proof beyond dropdown presence |
|---|---|---|
| Standard SQL | AnsiDialect | Standard strings/quoted identifiers/operators |
| PostgreSQL | PostgreSqlDialect | Dollar quotes, E/U& strings, casts, placeholders, nested comments |
| MySQL | MySqlDialect | Backticks, escapes, # comments, executable/version/hint comments |
| MariaDB | MySqlDialect plus explicit adapter | MariaDB-specific comments/syntax; never label plain MySQL as complete MariaDB |
| SQLite | SQLiteDialect | Identifier quoting and bind parameters |
| SQL Server | MsSqlDialect | Brackets/@variables and line-oriented GO batches |
| Oracle PL/SQL | OracleDialect | qquotes, bind parameters, PL/SQL blocks and slash terminators |
| BigQuery | BigQueryDialect | Raw/bytes/triple strings and backtick paths |
| Snowflake | SnowflakeDialect | Dollar strings, stage paths, identifier constructs |
| Redshift | RedshiftSqlDialect | Redshift-specific lexical/keyword cases |
| Spark SQL | SparkSqlDialect | Backticks and Spark literals/hints |
| DuckDB | DuckDbDialect | Dollar strings and DuckDB clauses |
| Trino / Presto | No named built-in in observed list | Explicit custom Dialect/keyword policy plus tests; not a silent Generic fallback |

Lexer support alone does not prove complete grammar coverage. An original layout layer must recognize clause/CASE/CTE/block structure, preserve literal/identifier/placeholder spellings, retain executable comments and batch boundaries, and insert separators where removing comments could create `--`, `/*` or merge words. Dense mode must still retain required separators. Case conversion requires a reviewed keyword policy per dialect. Comments can contain meaningful hints; a one-line result is not always semantically possible. Unsupported constructs must have an explicit diagnostic/unchanged policy, not lossy success.

Alternative [sqlformat](https://docs.rs/sqlformat/latest/sqlformat/) is not sufficient by itself. The available [FormatOptions docs](https://docs.rs/sqlformat/latest/sqlformat/struct.FormatOptions.html) currently resolve to0.5.0 despite the crate index advertising0.5.1: `indent`, `uppercase:Option<bool>`, `lines_between_queries`, `inline`, max-inline controls, joins and dialect. `format(query,&QueryParams::None,&options)` avoids parameter substitution. Its dialect enum only exposes Generic/PostgreSql/SQLServer; no independent dense-operator flag or complete13-dialect minification contract is established. Release-pinned API/license inspection is needed before even an optional fallback.

## Storage and license impact

Read-only local measurements: serde_yaml source401,739 bytes; unsafe-libyaml460,345. Already cached: winnow1.0.4 (1,343,600), unicode_categories0.1.1 (408,948), stacker0.1.25 (59,539), psm0.1.32 (104,365). `arraydeque`, `hashlink`, `recursive`, yaml-rust2, sqlparser and sqlformat were absent from the source cache. Existing local-tools serde_json already enables arbitrary_precision; indexmap is cached.

Docs.rs package-source estimates: yaml-rust2 about358KB, sqlparser2.9MB, sqlformat226KB. These are published source sizes, **not** compressed downloads, installed bundle growth, peak compile memory or Cargo target size. Compiled artifacts may dominate; measure one root-controlled build with the existing storage reserve and do not generate documentation bundles. Transitive locks and notices need inspection after selecting versions. No estimate here justifies deleting existing caches or weakening the storage reserve.

## Independent fixture design and go/no-go

Before implementation, freeze original YAML literals across all operations/options, schema distinctions, scalar/array/multidoc, sorting, tagged strings, folds/chomping and exact numbers beyond2^53. Define empty documents as schema-correct null rather than copying reference empty-string behavior; reject duplicate/colliding/complex keys and cycles deliberately. Bound alias expansion before cloning. Use Python integer/decimal calculations and literal JSON expectations, not output from the Rust parser. The existing arbitrary_precision JSON layer must not lose map order or duplicate detection while converting.

For SQL, write at least one distinctive lexical fixture for **every row above**, plus mode/case/indent/tabs/dense matrices. Original exact bytes protect comments, strings, escapes, identifiers, placeholders, Unicode/CRLF, GO/slash separators and malformed EOF. Separately use tiny synthetic read-only SELECTs in Python stdlib in-memory SQLite for result equivalence, never user SQL and never as an Oracle/PostgreSQL oracle. Add token-equivalence and bounded malformed/depth/output tests; idempotence is secondary evidence.

Go only when the prototype preserves all protected-span cases, resolves MariaDB/Trino adapters and achieves YAML2/4 exact-number/document behavior. Otherwise explicitly keep the unsupported capabilities pending; do not silently reduce the thirteen dialects or mark four tools complete. No new runtime, browser-native action or acceptance evidence was produced by this addendum.
