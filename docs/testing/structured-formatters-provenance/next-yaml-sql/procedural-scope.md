# Procedural SQL capability gate

12 December 2026. Hydrated public reference:
https://jellykit.site/tools/sql-formatter/ . The owned isolated background page26
was closed after inspection; pre-existing page11 remained. No OS focus actions,
clipboard access, downloads, user SQL or database execution occurred. The page
reported one script404 but its form hydrated and transformations worked.

The companion procedural-reference-observations.json records12 exact synthetic
input/output observations. Every case used UPPER, indent2, tabs=false and
dense=false. Source/dialect/mode changes used actual page form events, with650ms
settling for live recomputation. This is observed behavior, not its implementation.

## Observed capability and defects

Oracle BEGIN/END, IF/THEN/ELSIF/ELSE/END IF, LOOP/END LOOP, DECLARE and T-SQL
DECLARE/BEGIN/IF/ELSE/END all return Format results with enabled Copy/Export.
Formatting primarily uppercases keywords and adds statement/clause newlines;
the supplied blocks do not get useful nested indentation. Their Minify results
ignore stored UPPER and collapse Oracle's slash terminator onto the statement.

PostgreSQL COPY FROM STDIN with two synthetic rows and a backslash-dot terminator
rejects in Format, clears output and disables Copy/Export. Minify incorrectly
flattens the tabular data and terminator into SQL text. MySQL DELIMITER returns
a Format result but joins the closing directive into `END $$ DELIMITER;`.
Minify also joins directives onto one line. These are unsafe outcomes to avoid,
not features or expected output to reproduce.

## Original essential contract

Procedural Format must actually lay out common Oracle/T-SQL blocks; returning
unchanged with an unimplemented notice does not satisfy this scope. Original
goldens require:

- BEGIN and matching END at the same indentation; body one level deeper.
- Oracle IF condition THEN, ELSIF condition THEN and ELSE headers at the same
  level; branch bodies one level deeper; END IF aligns with IF.
- LOOP header and END LOOP aligned; body one level deeper.
- Oracle DECLARE as a section header, declarations one level deeper, and BEGIN
  returning to section-header depth. Types such as INTEGER are keyword-cased.
- T-SQL DECLARE remains a statement. IF condition and its BEGIN share depth;
  ELSE and the following BEGIN share that depth; their bodies are indented.
- Existing SELECT clause layout applies inside blocks. Keyword case and
  indent2/4/tab apply consistently. Preserve source literal and semantic-comment
  bytes; never rename identifiers because they resemble keywords.
- Minify retains existing token rules without structural line breaks, except
  semantic client boundaries. Oracle slash remains alone on its line, including
  the supplied trailing newline. No new final newline is invented elsewhere.

The thirteen added positives are original expected layouts, not copied reference
formatting. They cover five procedural structures in both modes and three format
options. They do not establish arbitrary stored-program grammar support.

COPY FROM STDIN data and MySQL DELIMITER scripts explicitly reject in both modes,
with no partial result. Four independent rejection cases establish that boundary.
The reference does not supply reliable preservation for these client formats.
Supporting them later requires a separate source-aware client-script contract;
do not silently pass through while claiming formatting or minification occurred.
All thirteen dialect controls remain required. This client-script boundary does
not remove ordinary SQL formatting for PostgreSQL or MySQL.

No fixtures were changed to match prototype output. Existing111 positives and
23 rejections remain unchanged. New totals and hashes are in manifest.json.
