# Sheets validation list resource review

Reviewed 2026-12-16. Static source inspection only; no Cargo commands, runtime probes, or Sheets source edits.

## Conclusion

The complete frozen Sheets target **does not fix validation enforcement materialization**. Both the current integration and frozen `0a7149122223aeceef92076189c9a6ab55c7f03b` call `list_items(original, sheet, at, dv).iter().any(...)` from `check_validation`. This evaluates and copies the entire source before testing even the first matching entry. General evaluator limits exist, so this is not literally infinite/unbounded evaluation, but it lacks the much smaller validation-search budget and any aggregate display-string byte budget.

Do not replace this with membership in the truncated dropdown list. The existing regression explicitly requires accepting a legitimate value beyond the search cutoff. Resource exhaustion must remain distinct from a proven nonmember.

## Exact source evidence

All paths below are relative to the Sheets checkout unless specified otherwise. Line numbers describe the current integration inspected before full-target migration.

| Path / symbol | Observation |
| --- | --- |
| `crates/engine/src/cmd/data/validation.rs:270`, `list_items` | Literal source: unescape/copy the entire source, split, trim, allocate a `String` for every nonempty entry. Formula source: ordinary `gridcraft_calc::evaluate`, then an entire `Vec<String>` of displayed nonempty array values. |
| Same file:294 | `LIST_SOURCE_BUDGET = 200_000`; output match cap is 10,000. These constants apply to search. |
| Same file:308, `list_search_source` | Formula sources call `evaluate_bounded`; reference results remain unread areas and are streamed by `walk_area`. Literal sources call the full `list_items` first and truncate afterwards: their allocations are not bounded by `budget`. |
| Same file:349, `walk_area` | Without intersecting spills, reads sparse stored cells. With spills, walks every coordinate in the used/spill intersection, counting visited cells. Collects intersecting spill ranges first. No aggregate bytes/output-text limit. |
| Same file:509/540, `check_validation` | Uses the original workbook for list membership, preserving the list shown before the typed edit. Builds the candidate workbook first when the cell value differs, even though list checking subsequently uses `original`. |
| `crates/calc/src/recalc.rs:821–864` | `evaluate` -> `evaluate_expr` -> `Evaluator::value` dereferences references. `evaluate_bounded` calls `eval` and retains references as `Bounded::Areas`; exhaustion has a distinct `Bounded::Exhausted` variant. |
| `crates/calc/src/eval.rs:27–50` | Reference array ceiling 16,000,000 cells; ordinary per-formula work ceiling 256,000,000 units; recursion limit 400. These constants are also present at frozen target. |
| Same file:370–413 | `area_value` checks array size and work before materialization; small/bounded ranges keep their full rectangular shape, including blanks. Larger/edge ranges trim to used extent. A sparse sheet with distant occupied cells can therefore still produce a large rectangular temporary. |
| `crates/calc/src/recalc/pass_host.rs:610` | `range_values` allocates `vec![Value::Empty; h * w]` first, then fills stored cells and spills. Sparse reads do not make the output array sparse. |
| `crates/formula/src/parser.rs:23` | Parser length limit is 8,192 characters; literal validation lists bypass this parser. |
| `crates/core/src/value.rs:505` | General text helpers cap individual cell strings at 32,767 UTF-16 units where applied. This is not a combined budget for thousands of displayed list entries. |
| `crates/xlsx/src/sheet_read/rules.rs:222–271` | Validation import copies formula text and ranges; list source text has no local small item/byte ceiling. Unquoted list formulas receive an equals prefix. |
| `crates/xlsx/src/package.rs:11–17` | General XLSX decompressed-part cap 512 MiB and package cap 1 GiB. These bound package loading, not repeated validation-list expansion or display-string allocations. |

### Spill behavior

`PassHost::spill_range` uses existing spill metadata for a clean workbook, or a newly computed spill during recalc; it checks blocking cells, merges and sheet edges. `Evaluator` turns a valid `A1#` into a reference area. Ordinary `evaluate` then dereferences that area into an array; bounded evaluation can return the area unread. Thus spill support is compatible with a streaming membership implementation and does not itself impose a validation-specific limit.

The target includes additional spill-anchor error handling; those changes do not alter `list_items` materialization.

## Relevant upstream history

- Baseline: `97f2754c1ddf4caddff865015563d7f342b34c52`.
- Frozen target: `0a7149122223aeceef92076189c9a6ab55c7f03b`.
- `f9af787c`, **Dropdown filter (#2119)**: original introduction of `LIST_SOURCE_BUDGET` (already in the baseline). Its separation between search and complete enforcement is intentional.
- `608eb5a256e73ee430c60778fe23aa315086784f`, **Resolve spilled ranges in data validation lists**: only incoming commit touching `validation.rs` in the baseline-to-target path. Adds spill-source recognition/display handling and regressions, not bounded enforcement.
- `df60ec33`, **calc: a spill reference passes on an error held by its anchor (#3952)**, with `9ef3ea38`, **restrict spill-reference error pass-through to formula anchors**: relevant spill correctness followup, not allocation enforcement.
- `5f5dda72`, **JSON workbooks: loaded ranges are ordered and on the sheet, damaged arrays are dropped (#2160)**: protects imported range/array shape and repairs hostile JSON. Does not reduce legitimate large-list evaluation to an interactive budget.
- `9aea8dc53ec31e8cdb621f05f81662e33ef48d58`, **Warn when XLSX or XLS import adjusts calculation limits**: diagnostics for changed imported calculation settings, not validation-list item bounds.

The frozen target's `list_items`, literal `list_search_source` branch, and enforcement call were inspected directly with `git show`, rather than inferred from commit titles.

## Recommended correctness-preserving change after target API migration

1. Add a dedicated membership path instead of constructing dropdown items for enforcement. Return a result such as `Member`, `NotMember`, or `Incomplete(reason)`; keep exhaustion separate from a validation mismatch. Resolve list sources with existing relative-reference and original-workbook semantics.
2. Literal lists: scan lazily, preserving quoted-list double-quote escaping, comma splitting, trimming, case-insensitive equality and omission of empty entries. Search should stop before allocating entries beyond its budget. Check input byte/work limits before cloning/unescaping a large imported source.
3. Reference lists: use a reference-preserving evaluator, then compare values incrementally with early exit. Walk stored cells and spill values without creating a rectangle or `Vec<String>`. Preserve row-major order for dropdown search and avoid duplicate/overlapping spill values. A sparse distant last-cell match should not require scanning every intervening empty coordinate.
4. Computed sources: use explicit formula work and allocation bounds; compare already-produced array values without collecting a second string vector. Large text-producing formulas also need an aggregate byte/work bound, since a cell-count cap alone does not bound string copies. This can require an evaluator API change; avoid pretending a post-evaluation `truncate` bounds allocation.
5. Keep search limits separate from enforcement completeness. For direct/reference/literal membership, streaming can accept legitimate entries beyond the 200,000 search prefix without a large allocation. If enforcement has to stop, surface an explicit inability to complete checking, preserve the existing cell/workbook and undo history, and let the user reduce the source. Do not report “not in list,” silently accept, or silently remove validation on incomplete work.
6. Skip creating the candidate-value workbook for `ValidationKind::List`, since list membership intentionally consults the original workbook. Other validation kinds still need the candidate value.
7. Add a cumulative byte cap to dropdown source/output, and expose truncation consistently to the existing UI. Keep on-demand services local and opt-in.

## Focused tests to add/run serially

Existing anchors:

- `validation_list_search_reads_a_huge_source_within_its_budget` checks truncation and explicitly checks valid membership after `LIST_SOURCE_BUDGET`; keep that assertion.
- `list_search_source_matches_list_items_within_budget` checks ranges, literals, computed names and spilled values; keep equivalence for small sources.
- `filter_list_items_keeps_order_and_cap` checks order and output cap.

Add behavioral regressions:

- Literal source far larger than requested search budget: a test hook/counter proves only the prefix is decoded/allocated; quoted double quotes, Unicode and empty entries retain existing behavior.
- Sparse full-column source with a valid value at the final row: membership succeeds without a dense allocation; a nonmember completes by examining stored values.
- Dense source past search budget: a valid tail entry succeeds; absent input is either proven absent or produces explicit incomplete checking, never a false membership conclusion.
- Spill-source membership, nonmember and blocked/error anchor cases, including source-without-equals imported rules and edited source size.
- Computed source exceeding formula work: explicit incomplete state, unchanged value/selection/document identity, and unchanged undo/redo stacks.
- A few very large displayed strings: byte cap stops output before copying the entire source, reports truncation, and does not equate truncated output with validation failure.
- The source includes the edited cell: compare against the pre-edit list, preserving the existing self-reference behavior.
- Small XLSX and JSON synthetic import fixtures carrying oversized literal rules and repaired ranges: no panic; resource policy and warning/error are explicit. Do not use real user workbooks.

No implementation was performed in this audit. The root agent coordinates full-target migration and serial verification.


## Implementation checkpoint — full-target source follow-up, 2026-12-16

This checkpoint supplements the dated static audit above; it does not replace its historical findings or claim a complete security/resource audit. The full frozen target is staged at `0a7149122223aeceef92076189c9a6ab55c7f03b` with explicit local adaptations. The changes below are source-reviewed and formatted; **their new Rust regressions have not yet been compiled or run** because the parent owns the serial Cargo queue.

### Already implemented local validation path

`crates/engine/src/cmd/data/validation.rs` now has a dedicated `list_contains` path. Single/reference lists retain unread areas through `evaluate_bounded`; membership visits sparse stored cells and spill values without a dense rectangle or second display-string vector. Stored cells take precedence over spill children, and a matching value stops traversal. Membership uses a separate 16,000,000-visit ceiling rather than the dropdown's 200,000-entry prefix, preserving legitimate tail entries. Formula budget exhaustion is explicit incomplete checking: `data.validate` returns `complete: false`, forces Stop, preserves workbook/selection/undo/redo, and `data.circleInvalid` does not falsely mark unchecked cells invalid. List checking bypasses the candidate-workbook clone. Literal search decodes only requested entries; small-source compatibility remains covered by the existing equivalence regression.

### Concrete defects repaired in this follow-up

- **Formula classification:** a leading `=` now always selects formula evaluation. Previously `=SORT(...)`, `=SEQUENCE(...)` and array-valued formula sources could be classified as literal text because only reference/name/spill ASTs were excluded by the literal heuristic. This bypassed the bounded evaluator and invalidated the intended exhausted-check behavior. Quoted and unprefixed literal-list behavior is preserved.
- **Dropdown text copies:** `LIST_SOURCE_BYTES` limits aggregate copied display text to **8 MiB**, independently of source-cell count. Literal, reference/spill, computed-array and scalar paths share a bounded collector. Text size is checked before cloning; quoted entries count decoded bytes and are never split; UTF-8 entries remain whole. A truncated dropdown remains distinct from membership. Intersecting spill metadata is reduced to one extent rather than collected into an unbounded temporary vector.
- **Generator output:** `functions::Ctx::spend_generated_cells` allows the evaluator to charge `SEQUENCE` and `RANDARRAY` result cells **before** collection/reservation or random-number generation. Standalone function callers retain their established dimension cap. `FnCtx` spends from the existing evaluator budget; exhaustion propagates as `Bounded::Exhausted`. Previously a few scalar arguments could generate a 16-million-cell array even under a tiny bounded work request.
- **Broadcast output:** arithmetic/comparison/concatenation binary paths (including the special root add/subtract path), `IF` and `TEXT` now charge their full broadcast shape before `zip2`/`zip3` allocate. Two small perpendicular arrays can otherwise multiply into a much larger temporary while only their small input work is counted. The existing global shape cap still yields `#NUM!`; work exhaustion yields `#CALC!`/explicit bounded exhaustion.

### Exact queued regression coverage

The existing `sheets-validation-resources` suite filter runs all of `cmd::data::validation::resource_tests::`, including:

- `literal_search_decodes_only_the_requested_prefix_with_quoted_semantics`
- `sparse_final_row_membership_never_materializes_a_column`
- `streaming_membership_keeps_spill_values_and_stored_cell_precedence`
- `exhausted_list_check_is_explicit_and_preserves_workbook_and_history`
- New `dropdown_text_budget_preserves_complete_utf8_and_quoted_entries`
- New `dropdown_text_budget_covers_reference_spill_computed_and_scalar_sources`
- New `generated_formula_lists_respect_work_before_building_their_output`

`tests/upstream_full_suite.py` additionally queues two calc-crate cases (outside the engine filter):

- `sheets-calc-generated-budget`: `tests::bounded_generated_arrays_charge_output_before_materialization`
- `sheets-calc-broadcast-budget`: `tests::bounded_broadcasts_charge_the_product_not_only_small_operands`

The tests use small dimensions/budgets, covering exhausted output versus sufficient-work success; none intentionally allocates a hostile large array. Retain the existing `validation_list_search_reads_a_huge_source_within_its_budget` tail-membership regression and `list_search_source_matches_list_items_within_budget` compatibility coverage. Rust formatting and Python suite AST checks pass; no Cargo execution was performed by this follow-up.

### Remaining boundaries and limitations

This is **not** a formula-wide memory/work audit. Normal calculation still permits up to 16 million array cells and 256 million work units with depth 400; on an 8 GB host those are substantial ceilings. The new generator/broadcast accounting does not cover every built-in's internal algorithm, lifting, text-production or transient allocation. Array concatenation's existing 512 MiB aggregate text cap remains much larger than an interactive dropdown budget; other text-producing functions do not share a universal evaluator byte account. The 8 MiB dropdown cap bounds copies after computed evaluation, not every intermediate generated while computing the source.

Literal membership scans without a dropdown prefix cutoff but still decodes a quoted entry into a temporary when double quotes occur; exceptionally large imported literal sources can require substantial scanning/temporary text. Sparse membership's visit count does not charge each compared text byte. Spill-search extent reduction avoids the temporary vector but still scans the workbook's spill-range metadata and can inspect blank coordinates inside the bounded intersection. Other validation kinds still evaluate against a candidate workbook and use ordinary evaluator limits. Existing general XLSX/package, parser and individual-cell string limits remain relevant but are not substitutes for a workbook-wide aggregate budget. No claim is made about all dependency, import, chart, DAX, macro, or optional Python execution boundaries.


### Runtime follow-up — formula normalization correction

The parent compiled and ran the seven engine resource regressions: five passed; the generated-formula and incomplete-check regressions failed. Their failure exposed a second classification step: `list_source` still stripped the explicit `=` before storing the rule, so the downstream literal detector lost formula intent. The staged correction now retains the marker (XLSX output already removes it and import restores it), and recognizes legacy unprefixed function/invoke/array/structured/parenthesized formula ASTs. The generated-formula regression additionally checks legacy normalized formulas and retention of ordinary comma-list literals. Formatting passes; the corrected resource regressions are queued for rerun. The initial five passes do not establish acceptance of this later change.

## Completed selected runtime checks, 16 December 2026

The later root-owned run passes all **seven validation-resource regressions**,
both calc generated-array/broadcast budget tests and all 40 data-compatibility
tests. This resolves the earlier runtime-pending and formula-classification
failure checkpoints above; those sections remain historical evidence. Across all
selected Sheets cases there are **61 passing executions / 59 distinct tests**:
standalone spill and large-source search each repeat within data compatibility.
The [verified engine receipt](../testing/full-upstream-engine-acceptance.json) contains exact names and case/log hashes.

These results validate the implemented sparse membership, explicit incomplete
checks, bounded dropdown bytes and generated/broadcast accounting. They do not
close the broader evaluator/text-allocation limitations described in this review.
The complete host run12 now passes 815 tests, with 0 failures and 38 ignored.
Scoped native results are recorded separately; broader native inspection and
optimized release remain separate gates. No new test or Cargo invocation was run for this doc update.
