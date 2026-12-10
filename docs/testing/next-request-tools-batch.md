# Local request and URL tools: six-tool source candidate

## Status and mapping

Prepared on 10 December 2026; registered as a **source candidate** on 11 December.
The [232-tool core receipt](utilities-232-core-receipt.json) records 156 unit and
seven integration tests passed, including all eleven request-tool tests.
Host/native and package acceptance remain pending; registration does not promote
the completed-tool count. The coordinator owns serialized Cargo checks.
These sources do not invoke network APIs, processes or file I/O.

All six exact IDs exist in the 548-item reference inventory and were absent from
the 219-tool registry when this batch was prepared:

| ID | Intended location | New operation |
| --- | --- | --- |
| `curl-generator` | Utilities → Developer | Generate a quoted POSIX-shell cURL request; HEAD uses `--head`, body uses literal `--data-raw`, URL globbing is disabled. |
| `fetch-generator` | Utilities → Developer | Generate JavaScript `fetch` code with method, headers and raw text body; requires an async/module context. |
| `axios-generator` | Utilities → Developer | Generate JavaScript module code importing Axios; explicit identity `transformRequest` preserves the supplied body as text. Axios must exist where the code is executed. |
| `httpie-generator` | Utilities → Developer | Generate a quoted POSIX-shell HTTPie request with explicit method, `--ignore-stdin` and literal `--raw` body. |
| `github-url-parser` | Utilities → Developer | Parse public GitHub profile/repository, issue, pull, commit, release-tag, tree/blob and raw-file URLs without contacting GitHub. |
| `url-cleaner` | Utilities → Developer | Remove tracking/custom query keys, all query data, fragments or credentials according to explicit options. |

The existing `url-parser`, query-string tools and `utm-cleaner` in
[`developer.rs`](../../crates/local-tools/src/developer.rs) provide related
inspection/encoding operations. They do not generate requests or parse GitHub
routes. `utm-cleaner` removes five standard campaign keys; this candidate also
covers `utm_*`, known click IDs and explicit custom keys. Retain both entry points
and their documented behavior rather than silently changing the existing tool.

Sources: [`request_tools.rs`](../../crates/local-tools/src/request_tools.rs).
Goldens: [`utilities-request-tools.json`](utilities-request-tools.json), 27 cases
across six unique IDs. Eleven focused tests passed in the recorded core run.
The [snippet checks](request-tools-snippet-receipt.json) validate seven shell
goldens with local argument-capture functions and six JavaScript goldens with
syntax checks and stubbed clients. These inspect fixture text, not executed Rust
generator output or real HTTP transport. Reproduce without installing tools:

```sh
python3 tests/request_tools_snippet_checks.py --output artifacts/request-tools-snippets.json
```

## Contracts

### Request generators

One absolute HTTP(S) URL, method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`,
`OPTIONS`), headers as a JSON object of strings, and an optional raw text body.
GET/HEAD bodies, URL credentials (including empty or slash-normalized userinfo) and URL fragments are rejected. Outer URL
whitespace is trimmed; interior whitespace, controls, backslashes and malformed
percent escapes are rejected. The URL parser canonicalizes the URL, including
host/path, default ports and literal Unicode/apostrophes in query text.
URL variables, file uploads, multipart/binary bodies, proxy settings,
cookie jars, retries and shell execution are outside this batch.

Headers are unique case-insensitively, with ASCII token names and ASCII values
(tab is permitted, line breaks/other controls are not). A conservative shared
subset rejects transport-controlled names such as Host, Content-Length, Cookie,
Origin, Referer, Accept-Encoding, Connection, `Proxy-*` and `Sec-*`; all rejected
names are explicit in the source. JavaScript object-special names `__proto__`,
`constructor` and `prototype` are also excluded from the common subset. Headers
are emitted in sorted order. Empty
cURL/HTTPie headers use semicolon syntax to send an empty value. HTTPie values
beginning `@` or `=` are rejected because its item grammar can treat them as file
references or body fields. Authorization may be supplied explicitly; output can
therefore contain sensitive text and is never sent, copied or saved implicitly.

Generated shell values are single-quoted, with embedded apostrophes escaped.
HTTPie uses one `--raw=<body>` argument and terminates options with `--` before
method, URL and header items, so leading hyphens remain literal data.
JavaScript strings use JSON escaping plus escaped `<`, `>`, `&`, U+2028 and
U+2029. NUL body characters are rejected. Snippets preserve raw body text and
leave each target client's ordinary transport/default-header policies intact;
browser CORS, automatic credentials and server behavior are not simulated or
verified. cURL/HTTPie/Axios are not downloaded or executed by Polymath.

### GitHub URLs

Accepts `github.com`, `www.github.com` and `raw.githubusercontent.com`, default
ports only. Profile/repository names are validated; lookalike hosts, enterprise
hosts, gists and global GitHub routes are rejected. Local parsing does not prove
that an account, repository, issue or file exists or is accessible. Repository
`.git` suffixes are normalized. Positive issue/pull numbers fit `u64`; commit
references are 7–64 hexadecimal characters. Query and fragment remain separate
JSON fields. Other repository subroutes retain their tail as
`other_repository_route`.

For tree/blob/raw URLs, `ref_and_path` retains the unresolved full tail. Branches
and tags may contain slashes, so the parser never invents a branch/path split.
Release tags are decoded; invalid UTF-8 components and control characters fail.

### URL Cleaner

Default: remove `utm_*` and known tracking keys case-insensitively; keep the
fragment and reject credentials. The additional exact keys are a comma-separated
list. Keys are compared after percent decoding and form-style plus-to-space
conversion. URL canonicalization happens first: `?q='` becomes `?q=%27`, and
`?q=café` becomes `?q=caf%C3%A9`. This does not preserve every original URL byte.
After canonicalization, unrelated query components retain their order, duplicate
keys, empty values and existing percent-escape spelling (`%2f` stays `%2f`).
Values are never decoded by the filtering step; invalid
UTF-8 in a key fails rather than being silently replaced. `Keep all` preserves
query keys except explicitly supplied additional removals; `Remove all` removes
the entire query. Fragment and credential removal are independent choices.

The known list is `gclid`, `dclid`, `fbclid`, `msclkid`, `mc_cid`, `mc_eid`,
`igshid`, `_ga`, `_gl`, `gbraid`, `wbraid`, `ttclid`, `twclid`, `yclid`. It does
not claim to identify every tracker. Removing URL data may alter routing or
invalidate signed URLs. No redirects, short-link expansion or network lookup.

## Bounds and integration

- URL: 16 KiB UTF-8; declared options: 64 KiB each; output: 512 KiB.
- Headers: at most 100, names at most 256 bytes, values at most 8 KiB.
- Custom removal list: 4 KiB; at most 100 keys, each at most 256 bytes.
- No new crate dependencies. Uses existing `url`, `serde` and `serde_json`.
- Outputs: `.sh` for command generators, `.js` for JavaScript generators,
  `.json` for GitHub inspection, `.txt` for cleaned URLs.
- Request multiline options explicitly accept 64 KiB through `option_editor_limit`.
  A host regression exercises real 64 KiB body paste and 65 KiB rejection;
  host validation remains a separate gate from the passing core suite.

Registration adds `mod request_tools`, its `TOOLS` and `run` dispatch. Keep its
catalogue in host/native fixture loaders. Preserve the passing focused/full core
receipts, then verify six real forms, option editing,
errors, keyboard access, narrow/light/dark layouts, and saved snippet reopening.
Do not execute generated snippets against external URLs for acceptance; fixtures
use `example.com` solely as text. Check hostile quotes/backticks/substitutions,
duplicate headers, invalid URLs, body/method combinations and boundary rejection.

### Combined Mac candidate checks — 11 December

The registered 232-tool candidate passed [45 UI tests / 464 form cases](utilities-232-ui-receipt.json), [364 host cases across all 232 tools](utilities-232-host-catalogue-receipt.json), and [quick verification plus the Mac debug build](utilities-232-host-build-receipt.json). These supersede earlier pending host-check notes above. Native button checks are in progress; no new installer or platform acceptance is claimed.
