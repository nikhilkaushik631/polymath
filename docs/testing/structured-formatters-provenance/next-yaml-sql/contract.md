# YAML and SQL contract proposal

Draft, 12 December 2026. Independent original behavior proposal, not a registered
catalogue or accepted implementation. No production output was used to construct
expected values. See ../next-yaml-sql-research.md and ../next-yaml-sql-decision.md
for actual hydrated controls, observed defects, dependency gaps and sources.
All options below require agreement before integration; no feature is silently
removed to fit a dependency.

## YAML

Both yaml-formatter and yaml-json expose operation Format YAML / YAML to JSON /
JSON to YAML; route defaults are respectively Format YAML and YAML to JSON.
Indent2 or4 (default2), recursive sort_keys false/true (defaultfalse). Sorting
applies to YAML output; JSON preserves source order. Strings stay strings; use
YAML1.2 JSON-schema scalar resolution: true/false/null and JSON number grammar,
while yes/on/012/0x10/.inf/dates remain strings. Quoted/block scalars are strings;
!!str is accepted, unknown tags reject. Empty YAML documents resolve to null.

The output is data serialization, not source-preserving formatting. Comments,
anchor notation and flow style may be removed, and a visible notice explains this.
Acyclic aliases expand under a total-node/output budget; cycles reject. Merge
keys are ordinary << string keys, not implicit merges. All mapping keys must be
strings for this JSON-compatible workflow; a YAML numeric key rejects rather
than being coerced into a collision. Duplicate keys reject before map insertion.
Multiple YAML documents become a JSON array; one document stays a scalar/object/
array. YAML multi-document output separates documents with --- on its own line.
JSON arrays remain one YAML document, not multiple documents.

Canonical YAML output uses block collections, source mapping order unless sorted,
quoted ambiguous strings, and one finalLF for nonempty output. No leading--- is
required; only between documents. Original numeric lexical content is retained
when it follows JSON number grammar (including integer precision, exponent and
negative-zero spelling). No f64 pass-through. JSON output is pretty2/4, no added
finalLF. Empty input returns an empty file with0documents. A blank/explicit empty
YAML document produces null and counts as a document. The draft fixtures use
plain ASCII keys/strings matching `[A-Za-z_][A-Za-z0-9_]*` only when JSON-schema
resolution remains a string (so `true`, `false` and `null` are quoted). All other
strings use JSON double-quoted escaping with literal non-ASCII characters, not
ASCII transliteration. This applies equally to keys and values. Empty collections
use `[]` and `{}`. Block/folded input uses resolved text with the same canonical
string quoting predicate, preserving resolved newlines; original block style is
not retained. Thus a stripped one-word folded scalar can become plain text. These draft choices
are frozen independently before prototype acceptance, not inferred from its output.

## SQL

Both sql-formatter and sql-minifier expose mode Format/Minify (route default),
dialect IDs sql/postgresql/mysql/mariadb/sqlite/transactsql/plsql/bigquery/
snowflake/redshift/spark/duckdb/trino; keyword_case Upper/Lower/Preserve,
indent_width1..8 default2, tabsfalse, dense_operatorsfalse. All13 dialects must
have explicit tested policies. MariaDB and Trino currently need adapter work.
Formatting is lexical/layout work, not DB validation or execution.

In this proposal keyword case applies in both modes. Preserve identifiers,
parameters and literal bytes; rewrite actual keywords only. Format expands
SELECT lists and FROM/WHERE clauses with chosen indentation. Minify removes
ordinary comments and dispensable whitespace; it retains a separating space
where tokens would merge. Dense controls spacing around binary operators in both
modes, but never creates -- or /* or changes multi-character operator identity.
Minus/unary-minus boundaries remain separated even in dense mode. Commas omit
following spaces in Minify. No invented trailingLF; semicolons are retained.

Preserve optimizer/version/executable comments, dollar/q/raw/triple strings,
quoted identifiers, parameter spelling, newline-sensitive string concatenation,
line-oriented GO and slash terminators. Line comments need a real newline in
Format. A Minify result need not be a single line when newlines carry semantics.
Unsupported client/template grammar must reject clearly or remain unchanged with
a notice under a separately explicit policy; no regex fallback that reports
lossy success. Unknown keyword grammar must not rename identifiers.

The appended exact boundary cases include well-formed lexical streams that are
not executable SQL, such as separated `/ *`, `< >`, `: :` and `| |` operators.
They establish token preservation, not database syntax acceptance. Existing
compound operators remain compounds; removing comments must not merge number/
identifier or number/dot tokens. The minimal Oracle block's slash delimiter stays
on its own line with its trailing newline. Exact minimal protected cases are not
proof of full procedural grammar or all dialect conformance.

## Bounds and native behavior

Proposed common bounds:256KiB input UTF8,1MiB output,128 source/data nesting,
100000 nodes/tokens,128 YAML documents,10000 alias references and bounded total
expanded nodes (not just anchor depth). These are design budgets awaiting resource
validation. Invalid options, malformed lexical EOF, invalidUTF8, duplicate keys,
unsupported tags/dialects and budget excess reject atomically; no partial result.

Source/result native workspaces share original Polymath controls: Open, explicit
Run, Copy, Save, Clear with replacement confirmation. Editable input and current
result remain distinct; edits/errors disable stale export. Cancellation preserves
drafts. Copy and Save use identical complete output bytes and language-correct
extensions. Screenreader, keyboard/scroll,light/dark/narrow and real picker tests
are separate from core goldens. No network, rendered HTML, DB connection or SQL
execution is part of these tools.

## Fixture meaning and remaining gates

The fixtures separate exact output contracts, protected-span semantic checks,
rejection cases and resource plans. Literal expected text is authored here;
Python integer/JSON checks only validate our fixture construction. A protected-
span invariant supplements exact bytes, not a replacement for complete output.
No fixture is derived from a production formatter or reference output.

Before promoting: validate the frozen YAML quoting/block/chomping and exact-number
rules, aliases/sorting/multidoc schema; prove all13SQLdialect adapters,
keyword versus identifier classification, client-line boundaries and comments;
freeze precise diagnostics/budgets; then compile/test using root's one-build and
storage rules. Do not alter expected text just to match a chosen library.
