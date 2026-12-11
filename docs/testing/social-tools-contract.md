# Social text utilities: contracts and evidence

Reviewed 11 December 2026. Four exact inventory IDs are candidates, not four
independent engines or accepted releases. `caption-formatter` and
`line-break-formatter` share the same observed formatting workflow.

## Reference research

Individually opened the public [Caption Formatter](https://jellykit.site/tools/caption-formatter/),
[Hashtag Formatter](https://jellykit.site/tools/hashtag-formatter/),
[Line Break Formatter](https://jellykit.site/tools/line-break-formatter/) and
[Thread Splitter](https://jellykit.site/tools/thread-splitter/) pages in a live
browser. Unlike the static page's “Loading tool” placeholder, the actual controls
loaded. Only rendered controls and synthetic text results were inspected; no
implementation was copied and no user documents or posts were submitted.

| Tool | Observed controls and behavior |
| --- | --- |
| Caption / Line Break | Four enabled toggles: protect blank lines, trim lines, collapse extra spaces, move hashtags to end. Dots or Blank line separator. Text-file input, formatted text, copy action and caption count. Both pages present the same controls/default sample. |
| Hashtag | CamelCase, lowercase or AsTyped; maximum 1–100, default 30; optional alphabetical sort. Phrases separated by line/comma become hashtags, duplicates removed. Input-file and copy actions. |
| Thread | X 280, Threads 500, Bluesky 300, Mastodon default 500, SMS 160. Numbering `1/n`, `(1/n)` or None; per-post text/count/copy and Copy all. Single-post output omits numbering. |

The reference updates live; Polymath uses explicit **Run tool** with selectable
results, Copy/Save and local import. Retaining that workflow is deliberate.
Reference branding must not appear in the application UI.

## Caption and line-break formatting

Both IDs accept text and return `.txt`. Keys `keep_blank_lines`, `trim_lines`,
`collapse_spaces`, `move_hashtags` each take `Yes` or `No`, default `Yes`.
`separator` takes `Dots` (default) or `Blank line`.

Normalize CRLF and CR to LF. Trim each line only when requested; collapse
horizontal whitespace only when requested. Collapse repeated blank lines to one.
Protect empty lines with U+2800 BRAILLE PATTERN BLANK when enabled; otherwise
retain ordinary empty LF lines. No claim is made that an external platform will
always preserve this marker.

When moving hashtags, extract standalone `#` followed by Unicode letters,
numbers, combining marks or underscore; punctuation may precede a hashtag.
Preserve protocol and recognized bare-URL fragments, and do not relocate
`#` attached to a preceding Unicode word character, `@` or another `#`.
Preserve first-occurrence spelling/order and deduplicate exactly,
case-sensitively. Remove matched spans and apply the selected cleanup again. Append hashtags separated by spaces. With a nonempty body, Dots inserts
`\n⠀\n.\n.\n.\n`; Blank line inserts `\n⠀\n` when protection is enabled and
`\n\n` otherwise. A hashtag-only input has no leading separator. Other Unicode
text, including decomposed accents and emoji, must not be normalized or split.

## Hashtag formatting

| Parameter | Values | Default |
| --- | --- | --- |
| `case` | `CamelCase`, `Lowercase`, `As typed` | `CamelCase` |
| `max_tags` | Integer 1–100 | 30 |
| `sort` | `Yes`, `No` | `No` |
| `format` | `Space separated`, `One per line` | `Space separated` |

Normalize NFC; split phrases on LF, comma or `#`. Within a phrase, punctuation
separates words; Unicode letters/numbers/marks and underscore remain. Join words
without spaces. CamelCase uppercases each word's first scalar and preserves its
remaining spelling; Lowercase lowercases the joined text; As typed retains its
case. Empty phrases disappear. Deduplicate by NFC Unicode-lowercase key, keeping
the first spelling. Optional sorting is deterministic lexicographic ordering of
formatted tags, not locale collation; apply maximum after sorting. Prefix each
with one `#`. Output has no trailing separator. No trending/recommendation claim.

## Thread splitting

| Parameter | Values | Default |
| --- | --- | --- |
| `platform` | `X`, `Threads`, `Bluesky`, `Mastodon`, `SMS`, `Custom` | `X` |
| `limit` | Integer 20–10,000, applied only to Custom | 280 |
| `numbering` | `1/n`, `(1/n)`, `None` | `1/n` |
| `format` | `JSON`, `Plain text` | `JSON` |

Normalize CRLF and CR to LF. X additionally normalizes NFC for its documented
counter; other modes retain Unicode spelling. Protect grapheme clusters and
recognized URL/remote-mention spans from splitting. Prefer the last whitespace
boundary that fits, including that whitespace in the body. Concatenating bodies
reconstructs the normalized input. Numbering is a space plus `i/n` or `(i/n)`;
it consumes the same budget as body text and is omitted for a single post.
Settle the total's digit width without truncation or oscillation. Empty input
produces zero posts; errors must not return partial posts.

| Mode | Budget and output `counting` label |
| --- | --- |
| X | 280; `X weighted characters`: NFC and v3 Unicode/emoji/URL weighting, not grapheme count. |
| Threads | 500; `Unicode grapheme clusters`, matching the observed reference composer. **Not Threads publishing-API validation.** |
| Bluesky | 300; `Unicode grapheme clusters`, matching the observed reference composer. No complete record/schema or byte-limit validation claim. |
| Mastodon | 500; `Mastodon characters`: graphemes after recognized HTTP(S) URL cost 23 and remote mentions charged as `@username`. Server-specific overrides are not discovered. |
| SMS | Whole-input GSM-7 detection: `GSM-7 septets`, limit 160, extensions cost two; otherwise `UTF-16 code units`, limit 70. One independently numbered message per part, not concatenated-SMS billing simulation. |
| Custom | Selected limit; `Unicode grapheme clusters`. |

JSON is `{count, limit, counting, posts}`. Posts have `index`, unnumbered `body`,
complete `text`, actual budget `count`, and informational `graphemes`. Plain text
joins complete posts with two LF characters; no trailing delimiter. Keep URLs
inert; there is no network lookup, shortening service or posting.

### Observed counts and deliberate differences

Live X probes displayed `Short post 👩‍💻 é` as **15/280** and the 48-character
URL `https://example.com/this-is-a-long-path?q=abcdef` followed by a space and
`👨‍👩‍👧‍👦` as **26/280**. Single-post output omitted numbering. These agree
with [X's published rules](https://docs.x.com/fundamentals/counting-characters).

For that URL-plus-family sample, live Threads, Bluesky and Mastodon respectively
displayed **50/500**, **50/300**, **50/500**. Polymath retains the observed
Threads/Bluesky grapheme composer behavior. The
[Threads API documentation](https://developers.facebook.com/documentation/threads/posts)
charges emoji by UTF-8 bytes; a copied post that fits this composer is therefore
**not guaranteed to fit that API**. This known difference must remain visible
in the tool explanation and must not be relabeled full publishing parity.

Polymath deliberately improves Mastodon's reference counter using the documented
[URL and mention concessions](https://docs.joinmastodon.org/user/posting/).
The [server length validator](https://raw.githubusercontent.com/mastodon/mastodon/main/app/validators/status_length_validator.rb)
confirms the leading `@` counts: `@alice@example.com` costs six. Independent
implementation uses an Apache-licensed entity API, not copied server code. Its
federated-handle parser documents ASCII host labels, while current Mastodon
also recognizes some Unicode hosts. Do not claim identical server parsing;
unrecognized handles must remain literal and must not receive unsafe partial
concessions.

The live SMS reference displayed the URL/family sample as **128/160** and `A😀`
as **5/160**, consistent with rescaled scalar counts. Polymath instead uses
actual encoding units: `A😀` costs three UTF-16 units out of 70. The
[GSM-7 table](https://www.twilio.com/docs/glossary/what-is-gsm-7-character-encoding)
and [message-length guidance](https://www.twilio.com/docs/glossary/what-sms-character-limit)
provide the encoding basis. Extension characters FF, `^`, `{`, `}`, `\\`, `[`,
`~`, `]`, `|` and `€` cost two septets. No smart encoding/transliteration,
national-shift-table or carrier-delivery guarantee is implied.

Caption protection-off was exercised: body blank lines remain ordinary two LF
characters; Dots still inserts its U+2800 separator. The helper fixtures retain
that behavior. CamelCase deterministically uppercases each word's first scalar;
this clarifies the reference's inconsistent single-word casing.

### Dependency and bounds gates

Use `twitter-text` 0.3.1 and explicit `twitter_text_config::config_v3()`, with
URL extraction and NFC. Do not substitute opt-in v4, which changes script weights.
Root's compatibility plan vendors only the 0.3.1 configuration crate, preserving
its source/license and documenting the sole manifest minimum adjustment for
already-cached serde_json 1.0.151. Config tests and an original-manifest checksum
are required; this document does not assert they have passed. No older emoji or
TLD tables are substituted to save build space.

Shared 1 MiB combined input/options and bounded output apply. Thread output is
limited to 1,000 parts. Unique hashtags and extracted thread URL/mention records are each capped at
10,000. A pathological grapheme or indivisible entity that cannot
fit must fail rather than be split or silently dropped.

## Parser work budget

Before invoking the pinned `twitter-text` Nom parser, the adapter charges the
sum of squared byte lengths of runs separated by ASCII space, tab, CR or LF,
against a **16,777,216-unit budget per parser-using operation**. Multiple calls
within one thread-unit pass share that budget, including uncached non-ASCII
cluster `parse(..., false)` calls. A 4,096-byte unbroken run consumes the entire
budget; larger or cumulatively expensive runs return an explicit error asking
for shorter runs or a smaller input. No partial result or truncated inventory
is returned. This is a conservative work estimate, not a total-RSS or timing cap.

The guard covers caption/line-break URL exclusion, X URL extraction and weighted
cluster parsing, and Mastodon URL/mention extraction. Calls that the dependency
would skip immediately (no URL marker or mention marker) do not consume fuel;
long plain ASCII text and non-parser Custom/SMS modes retain their ordinary
bounds. Disabling hashtag relocation avoids caption URL parsing entirely.

The dependency's `nom_parser::try_parse_entity` rescans a candidate's prefix and
suffix when searching for protocol-free domains. Long invalid dotted runs can
therefore cause quadratic work despite the 1 MiB byte limit; `parse(false)` also
uses this scanner before filtering entities. The adapter rejects pathological
work before those calls rather than relying on output/entity limits afterward.
Focused regressions cover exact budget edges, long ordinary spaced text,
caption aliases, X/Mastodon entry points and combining-cluster parsing.

## Independent fixtures and acceptance

`utilities-social-tools.json` contains 70 independently authored positive cases
(24 shared-cleanup, 13 hashtag and 33 thread), with 14 separate negative cases.
Expected body boundaries are explicit; counts derive from small hand-checkable
Unicode/URL/encoding examples rather than the new Rust implementation. The contract is frozen for validation; no test has been run by this fixture
author.
The two shared-cleanup IDs each have fixtures because both registry routes must
work; they are not presented as different algorithms.

Required tests include blank-line protection on/off, cleanup toggles, Unicode
hashtags/NFC, case deduplication, sort-before-limit, existing hashtags, empty
input, exact boundaries, emoji sequences, URLs, number-width transitions,
single-post suffix omission, source reconstruction, all platform budgets and
invalid inputs without partial output. Shared 1 MiB input/options and bounded
output apply; additional token/post limits must be recorded before acceptance.

UI checks must cover the actual option forms, complete selectable results,
per-post Copy and Copy all, lower-option scrolling, narrow/dark layouts and
native import/export. Core, headless GPU, running-app API, native interaction,
installer and audit evidence are separate gates. No counts are promoted here.

The caption relocation safeguard has a focused regression for both shared IDs.
The social module currently contains 19 unit tests; execution is pending at this
source-note update. The independent 70 positive/14 negative fixtures are unchanged.
