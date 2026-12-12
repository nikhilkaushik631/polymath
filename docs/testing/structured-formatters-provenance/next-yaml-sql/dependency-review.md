# Fetched YAML/SQL dependency review

12 December 2026. Read-only inspection of actual downloaded crate sources and the
scratch Cargo lock. No compiler, downloads, dependency edits or production notice
collector changes were performed for this review. The parent owns prototype tests.

## Exact pins and storage

Scratch direct pins: `yaml-rust2 =0.13.2` with defaults disabled;
`sqlparser =0.64.0` with defaults disabled and `std`; `serde_json =1.0.151`
with `arbitrary_precision`. YAML encoding support is disabled because input is
already decoded UTF-8. SQL AST recursion protection is disabled; this decision
is suitable only while the implementation uses the tokenizer, not arbitrary AST
parsing. An AST validation addition requires a separate resource review.

The actual lock selects **hashlink 0.12.3**, rather than the 0.12.1 minimum in
planning notes. It selects hashbrown0.17.2 and foldhash0.2.0. Several common
serde/log/etc versions also differ from the production lock; do not copy the
scratch lock into production or accidentally upgrade unrelated dependencies.
The inventory compares exact name/version pairs, not compiled feature reachability.

All18 registry lock entries together occupy10,643,342 logical source bytes,
12,455,936 allocated source bytes and1,830,097 compressed archive bytes. These
include shared/preexisting crates and are not incremental installed-app or build
sizes. Main sources are358,312 bytes for YAML and2,878,794 bytes for SQL. No target
cache was measured or removed. All18 cached archives match registry checksums.

| Package | Version | License metadata | Source bytes | Already in production lock |
| --- | --- | --- | ---: | --- |
| arraydeque | 0.5.1 | MIT/Apache-2.0 | 103399 | no |
| foldhash | 0.2.0 | Zlib | 84897 | yes |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | 892352 | no |
| hashlink | 0.12.3 | MIT OR Apache-2.0 | 177613 | no |
| itoa | 1.0.19 | MIT OR Apache-2.0 | 51836 | no |
| log | 0.4.35 | MIT OR Apache-2.0 | 253554 | no |
| memchr | 2.8.4 | Unlicense OR MIT | 589946 | no |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | 270290 | yes |
| quote | 1.0.47 | MIT OR Apache-2.0 | 136867 | yes |
| serde | 1.0.230 | MIT OR Apache-2.0 | 558865 | no |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | 389510 | no |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | 333355 | no |
| serde_json | 1.0.151 | MIT OR Apache-2.0 | 750035 | yes |
| sqlparser | 0.64.0 | Apache-2.0 | 2878794 | no |
| syn | 3.0.10 | MIT OR Apache-2.0 | 2365971 | no |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 341607 | no |
| yaml-rust2 | 0.13.2 | MIT OR Apache-2.0 | 358312 | no |
| zmij | 1.0.23 | MIT | 106139 | yes |

The companion [JSON inventory](dependency-inventory.json) records each registry
checksum, manifest hash, source/archive size, license-file hash and lock dependency
list. Lock presence is not proof a proc macro or optional package is compiled.

## Required notice handling

- yaml-rust2 is MIT OR Apache-2.0; files are **MIT-LICENSE** and **Apache-LICENSE**.
  The MIT header credits Chen Yuheng (2015) and Ethiraric (2023). Collect the actual
  texts; a glob limited to LICENSE-* would miss them.
- sqlparser is Apache-2.0. Preserve **LICENSE.TXT and NOTICE.TXT**. The notice names
  Apache DataFusion sqlparser-rs and the Apache Software Foundation,2024–2026.
- arraydeque's old metadata spelling is `MIT/Apache-2.0`, while its shipped
  **LICENSE** contains MIT text credited to Andy Lok (2018). The MIT option has
  an available complete notice; do not invent a missing Apache text.
- hashlink and hashbrown carry MIT/Apache notices; **foldhash is Zlib** with its
  own LICENSE. These are actual transitive dependencies, not covered by YAML's
  two notices alone.
- All18 locked packages have local license text. The162,359 summed notice bytes
  include every inventoried license file and are not a minimal final bundle.
  Production collector requirements and packaged-notice verification remain pending.

## Actual low-level APIs and implications

### YAML

`Parser::new_from_str(&str)` and fallible `next_token()` expose `(Event, Marker)`.
Scalar events retain style, anchor ID and optional tag; sequence/mapping start/end
and Alias events allow an original bounded arena without high-level schema
coercion or recursive subtree cloning. `keep_tags` defaults false, correctly
restricting tag directives to the following document.

Important distinction: `Parser::load(receiver, multi)` clears its internal anchor
map per document and recursively loads nodes; repeated `next_token()` does not
perform that same load-loop anchor reset. The prototype uses its own document-local
anchor map, clears it on DocumentStart and must reject alias IDs from earlier
documents. Add a cross-document alias rejection probe before accepting this path.
The source supports incremental events but does not itself supply the proposed
application depth/node/expanded-byte limits. Bound input before parser creation,
check event depth and document/node budgets during consumption, and evaluate the
alias graph under aggregate expansion budgets before emission.

YAML's event API owns each scalar string before the application receives it; the
256KiB input bound is still needed even with event-by-event accounting. Exact JSON
number schema, duplicate string keys, unsupported tags, cycles and canonical
2/4-space emission remain application responsibilities. The prototype's original
emitter avoids the library emitter's private indentation setting. A successful
parse does not establish the independent schema/number/output contracts.

### SQL

`Tokenizer::new(&dialect, input).with_unescape(false).tokenize_with_location()`
returns a complete `Vec<TokenWithSpan>`. Its `Location` is line/column, so original
UTF-8 span slicing requires explicit Unicode and CRLF mapping verification.
The `_into_buf` variant retains successful partial tokens on error; discard them
atomically. The mapper callback cannot return an early error. Therefore a token
cap checked after this method limits accepted output, not initial allocation;
256KiB source is currently the only pre-tokenization byte bound. Test peak memory
for punctuation/whitespace-heavy sources before making a strong resource claim.

MySQL executable/version comments are a critical exception to ordinary span
behavior: tokenizer.rs `tokenize_comment_hints` strips `!` and version digits,
retokenizes the body and assigns spans relative to the comment start. That is
unsuitable for source-preserving output without an adapter. Preserve exact raw
`/*!...*/` wrappers; do not weaken golden expectations or serialize expanded body
tokens as replacement source. Optimizer hints and ordinary comments need separate
classification. The prototype's uncovered-span guard rejected this transformation;
the UI agent has now added a MySQL lexical adapter disabling only that expansion,
with parent-owned rerun pending at this review. This is not yet a verified fix.

COPY FROM STDIN also emits payload/delimiter tokens out of ordinary source order.
A contiguous-span renderer must handle that syntax explicitly or report its
unsupported status, never silently lose payload bytes. Procedural/client blocks,
GO/slash boundaries, PostgreSQL newline string concatenation and meaningful
operator separation still require complete source-aware checks.

The release includes named Generic/PostgreSQL/MySQL/SQLite/MsSql/Oracle/BigQuery/
Snowflake/Redshift/Spark/DuckDB dialects. No MariaDB or Trino named implementations
exist: aliasing them to another dialect is an explicit adapter hypothesis, not
full support. Test the complete13-reference-dialect scope before acceptance.

## Review outcome

The fetched APIs support the proposed prototypes with the qualifications above.
The MySQL raw-comment case is a real implementation gate, not a bad fixture.
Canonical YAML mismatches for yes/on and folded spaced text are resolved by the
already-frozen original plain-string predicate, not by changing expected output.
No dependency choice or passing prototype promotes any tool to the accepted
202/548 baseline or current application registry.
