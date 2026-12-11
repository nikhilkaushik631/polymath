# Developer workflow capability and verification contract

Observed 12 December 2026. Frozen inventory IDs: `git-commands`,
`gitignore-generator`, `cron-helper`, all Developer. These three workflows do
not increase the accepted **202/548** baseline until their own acceptance gates
pass. This document specifies behavior, not release evidence. Use original
Polymath controls and explanatory wording. The [source manifest](developer-workflow-sources.json)
records reference command syntax and configuration facts, without site code or
descriptions.

## Research scope

The existing inventory files establish missing dedicated workflows; they do not
record hydrated controls. Three isolated background browser pages were inspected
with synthetic inputs. Clipboard writes and download anchors were intercepted
in memory: no system clipboard, download, repository mutation or Git execution
occurred. A failed optional script request did not prevent the tools hydrating.
Generic page FAQ claims are not evidence of controls absent from the tool.

## Git command reference

The reference contains **38 commands**, grouped into Start, Everyday, Inspect,
Branches, Rewrite, Remote, Save work, Undo, Release and Advanced, plus All.
Each entry shows command syntax, category, an explanation and Copy. Five entries
also show concrete examples; their Copy buttons copy that example rather than
the placeholder syntax. The manifest lists the complete syntax/category/example
inventory. All 38 capabilities must remain available; a short Git cheatsheet is
not equivalent.

Search updates the list and visible matched/total count. It trims surrounding
space and uses a case-insensitive contiguous substring over command and
description. Category chips filter independently. Example text and category
names are not searchable in the observed reference: `feature/login` finds
nothing, while the Undo category contains six entries. A no-match query shows an
empty result message. Empty query restores the selected category. Native search
may additionally include examples/categories if documented as an extension.

Polymath should bundle original descriptions with stable entry IDs and preserve
all command families. Explicitly identify commands that discard changes, delete
untracked files or rewrite history. Display explanations as reference material;
never execute commands or inspect a repository. Copy should retain the displayed
command/example exactly. Complete JSON Save is a useful existing native
extension; no download control was observed in the reference command tool.

## Gitignore generator

All **20 template choices** are required: Node.js; Next.js; React (Vite / CRA);
Python; Go; Rust; Java / Gradle / Maven; .NET; Ruby / Rails; PHP / Composer;
Swift / Xcode; Android; Terraform; Docker; macOS; Windows; Linux; VS Code;
JetBrains IDEs; Vim / Emacs. No template search was observed. Initial selection
is Node.js, Next.js, macOS and VS Code, producing 33 rules. Each toggle updates
the preview, selected-template count and noncomment rule count.

The reference preserves template selection order, labels each section and removes
identical rules repeated across templates. Python then Node.js produces 31 rules,
with Python first. The native implementation deliberately retains all template
rules in order: global deduplication can change meaning around negated rules.
A custom-rules textarea appends a final custom section.
Custom duplicates and negation order are retained, even when a rule already
appeared in a template. CRLF becomes LF. Reference trimming removes leading
space from the first custom line; Polymath must preserve significant custom
whitespace instead. Empty selection/custom input is an empty file (the reference
emits a single LF). Count actual rules separately from comments/blank lines.
The native empty result is zero bytes: a valid empty-file preview, not a
missing-output error. This is an intentional pre-verification contract choice.

Copy and Download provide the same text. The reference download is named
`gitignore` despite its label; native Save must offer **`.gitignore`** and use the
normal destination picker. Never write into a repository automatically. Custom
lines are Git pattern text, not commands, and must not be interpreted as shell
input. Preserve escaped `#`/`!`, spaces and trailing backslashes; reject NUL and
oversized input explicitly. Unknown template IDs are errors, not silently
ignored choices. Review broad project rules such as generated binaries, vendored
dependencies and local environment files before saving. Ignoring a tracked file
does not remove it from Git. Pattern precedence and negation come from the
[Git manual](https://git-scm.com/docs/gitignore).

Template facts in the manifest are the capability checklist, not a requirement
to reproduce an arbitrary site's prose or source. Use original configuration
assemblies or appropriately attributed upstream templates. If upstream GitHub
templates are adopted, record exact paths/revisions and their
[CC0 notice](https://github.com/github/gitignore/blob/main/LICENSE).

## Cron helper

The reference has one expression input, field labels for five-field syntax, a
plain-language explanation, an expression Copy button, and up to **eight future
runs in the browser's local timezone**. It has no builder, timezone selector or
download control. Eight sample buttons replace the input:

`*/5 * * * *`, `0 * * * *`, `0 9 * * 1-5`, `30 2 * * 0`,
`0 0 1 * *`, `0 */6 * * *`, `15 14 1,15 * *`, `@daily`.

### Expression dialect

- Five fields are minute/hour/day-of-month/month/day-of-week; six fields prepend
  seconds. Five-field seconds are zero. No year field or shell-command tail.
- Ranges: seconds/minutes 0–59, hours 0–23, day 1–31, months 1–12, weekdays
  0–7 with both 0 and 7 denoting Sunday. Case-insensitive JAN–DEC and SUN–SAT.
- Support wildcards, comma lists, inclusive ascending ranges and positive steps.
  `5/15` expands from 5 through the field maximum; `1-3/2` means 1 and 3.
  Duplicate values and Sunday aliases produce one occurrence per instant.
- Case-insensitive macros: `@hourly`, `@daily`/`@midnight`, `@weekly`,
  `@monthly`, `@yearly`/`@annually`. `@reboot` has no calendar preview and is
  rejected. The reference also accepts `?` as wildcard in any field; if retained,
  explicitly call it an extension rather than POSIX syntax.
- Reject empty expressions/lists, zero or negative steps, malformed separators,
  out-of-range values, backwards/wrapping ranges, extra fields, unknown macros,
  and Quartz `L`, `W`, `#` syntax. `0 0 31 2 *` parses but has no possible date;
  show no matches within the search horizon, not a fabricated occurrence.
- With two restricted day fields, use **OR**. With only one restricted day field,
  that field controls matching. The selected reference-compatible policy
  treats a stepped wildcard such as `*/2` as restricted: odd month dates OR
  Mondays for `0 0 */2 * MON`. This differs from Cronie wildcard handling;
  name the dialect and disclose the difference. Do not claim a complete Cronie,
  Quartz, system-crontab or scheduler implementation.

### Time, bounds and deterministic output

The reference searches five years ahead and returns fewer than eight rows if
necessary (a yearly schedule showed five). Native scope extends this to an
explicit eight-calendar-year horizon and configurable 1–32 rows, default eight.
Output must disclose its horizon and incomplete result count. Search **strictly after** the supplied
reference instant; never return the same instant twice. Use calendar jumps or
bounded candidate dates, not second-by-second iteration over the horizon.
The cutoff is the reference zoned time plus eight calendar years, reported as
`searchEndsAt`. Jiff's compatible boundary resolution moves a nonexistent cutoff
forward through a gap and chooses the earlier instant for a repeated cutoff.
This boundary arithmetic is separate from occurrence matching, which skips gaps
and includes both fold instants within the cutoff.

Default the native form to the local IANA timezone and current reference time.
Explicit timezone and RFC3339 reference controls are useful native extensions
for repeatable checks. Core parameters are `timezone` (IANA, core default UTC),
required `start` (RFC3339), and `count` (1–32, default eight). The UI must supply
the actual local timezone and current start rather than silently relying on the
core UTC default.
Return ISO timestamps with offsets plus UTC instants so fall-back repetitions
remain distinguishable. Skip nonexistent spring-forward wall times and return
both real instants during a repeated fall-back time, in chronological order.
These calendar semantics follow the
[crontab documentation](https://man7.org/linux/man-pages/man5/crontab.5.html);
actual daemon-specific scheduling policies may differ.

No cron parser is cached. Cached Jiff 0.2.46 supplies civil dates, timezone
resolution and explicit ambiguity handling; cached `jiff-tzdb` 0.1.10 contains
IANA **2026f**. Bundle that database for offline named-zone availability and keep
its notices. Existing serde/serde_json collections are sufficient for the Git
tools. No Git subprocess, network template service or runtime download is needed.
Chosen bounds: expression 512 bytes, query 1 KiB, custom rules 64 KiB before CRLF normalization, output
within the shared 4 MiB ceiling, up to 32 preview rows and an eight-calendar-year
horizon. Final implementation bounds must be explicit in tests and user errors.

## Independent fixture and acceptance requirements

The [fixture catalogue](utilities-developer-workflows.json) currently contains
75 positive and 27 rejection cases. Its [independent generator](developer-workflow-goldens.py)
records provenance and performs no application or browser calls.

Literal command/template expectations must be authored before reading result
output. Derive calendar expectations using Python `datetime`, `calendar` and
`zoneinfo`, or manually checked dates; do not use the Rust implementation or the
reference page as an expected-value oracle. Preserve generation method and
timezone assumptions. Add positive cases for:

- Every Git category, all 38 entries, exact command/example Copy, trimmed/case
  query and empty results; unknown category and oversize query rejection.
- Each of 20 templates, defaults, selection ordering, retained duplicate rules,
  custom duplicates/negation, CRLF, escaped comment markers and significant
  spaces; invalid IDs/NUL/oversize input rejection.
- Every cron sample and macro, seconds, names, lists/ranges/steps, Sunday aliases,
  restricted-day OR, wildcard-step dialect, leap day, impossible date, strict
  reference boundary, exact eight-year cutoff, local offsets, spring gaps, fall
  folds and historical rollback across a calendar-date boundary; malformed
  syntax and unknown zones/reference timestamps must fail explicitly.

Native acceptance separately covers category/search controls, per-entry Copy,
template toggles/custom editing, `.gitignore` save/cancel and byte integrity,
cron sample buttons/expression Copy and timezone changes. Component screenshots,
core fixtures, host dispatch and native interactions are separate evidence.
These tools explain or generate text: none runs Git, edits existing repositories,
installs cron jobs, invokes a shell or schedules background work.
