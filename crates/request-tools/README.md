# Request tools

Pure Rust request validation, literal cURL import and eight original code generators for Polymath. This crate does not perform network, filesystem, process, clipboard or native dialog operations. `run_inline(id,input)` accepts bounded tagged JSON import/validate/generate operations only and returns complete JSON. Unknown operations including Send reject. Its writer checks the4MiB serialized-output limit before allocation/appending; escaping can make an otherwise valid native code result exceed the inline cap and reject explicitly. Importing or generating code cannot send a request. Native Send belongs to a separately authorized host transport.

Public API: `Request`, `Header`, `Body`, `Redirects`, `Error`, `Target`, `GeneratedCode`, `parse_curl`, `validate`, `generate`, `run_inline`, plus `model::body_bytes` and `model::effective_headers`. Secret-bearing request/header/generated-source structures deliberately omit Debug. Error messages do not echo source text; lexical errors may include UTF-8 byte spans.

Bodies retain exact bytes through canonical Base64, including NUL, CRLF, Unicode text and large JSON number lexemes. The supported cURL grammar and explicit unsupported options are recorded in [the frozen research contract](provenance/research-contract.md). Unsupported shell expressions or file references are never evaluated. Internal bare command-separator newlines reject; quoted newlines and escaped continuations remain literal. Explicitly empty bodies are distinct from no body.

The code targets are cURL, fetch, Axios, HTTPie, Python, Node.js, Go and PHP. Complete generated text and its notes must remain available to the user. Target-specific limitations are explicit rather than silently changing a request:

- Fetch, Node, Axios and HTTPie reject repeated or non-ASCII header values/names where the external target cannot guarantee separate native UTF-8 fields. Header names themselves are HTTP ASCII tokens.
- Python uses UTF-8 header bytes and repeated `putheader`; literal non-ASCII URLs reject until the user supplies percent-encoded path/query and ASCII host.
- Go retains repeated ordinary headers but rejects repeated/intentionally empty User-Agent fields; suppression of the default User-Agent is explicit.
- cURL/HTTPie represent non-UTF8/NUL bodies with literal octal printf-to-stdin source. Nothing is executed by the app; these generated pipelines are outside the single-command importer grammar.
- External runtimes have different timeout, redirect, compression and configuration behavior. Generated notes identify these limits. Native response budgets and cancellation guarantees do not automatically apply to copied programs.

Input/model bounds are1MiB, URL16KiB, explicit headers128rows/64KiB, generated text4MiB. Timeout range1–120000ms and connect≤overall; redirects≤10. No native response bytes enter this crate.

## Validation and provenance

Source was promoted from the isolated reviewed prototype with only crate documentation, test include-path, development example import and oracle fixture-path adaptations. The prototype passed15Rust tests and114independent parser/source checks. Those are historical prototype receipts, **not a production package build or native network acceptance**. `provenance/promotion.json` records source/destination hashes and unchanged independent fixture SHA. Original research observations and historical receipts remain separate from generated expectations.

`tests/fixtures/research-contract.json` is the unchanged independent fixture; `src/tests.rs` exercises frozen32positive imports,48rejections,12target/model cases and focused regressions. `tests/independent_source_oracle.py` parses generated literal source without executing it; optional sh/node/gofmt/PHP checks are syntax-only. PHP executable syntax checking was unavailable in the recorded run. Actual external client wire behavior remains a separate test layer.

The development-only `request-source-fixture` example reads bounded synthetic JSON from stdin and returns pure parser/generator results. It is not an installed binary, native Send endpoint or registry command. It intentionally contains no request-execution action. The parent workspace owns Cargo registration and builds; no private lockfile is shipped here.

`integration/request_workspaces.rs.proposal` mirrors the prepared, unregistered local-tools adapter. Five additional inline adapter/resource tests and11positive/8negative original literal fixtures are authored, awaiting the first production build. The actual native workspace and host transport are integrated separately. The existing four snippet-generator inventory IDs are not duplicated or recounted.
