# Current request-workspace contract refinements

The immutable research contract, sources, observations, original generator and raw fixtures are retained under `request-workspaces-research/`. Their historical proposed status is preserved. The original fixture SHA is `8a9edd1b97a8ecc0de7f65536e4cfcbf19d15269b3607c9b6a5e54fc980d1d55` and the copied original generator reproduces those bytes exactly. No expected value was changed to fit implementation.

Current approved clarifications and source corrections:

- Request includes `compressed:bool`, default false, making the already specified --compressed behavior explicit in the model.
- The offline registry API is tagged JSON import/validate/generate only. No Send operation or endpoint authority is exposed. Input≤ 1 MiB; serialization writes through a capped writer≤ 4 MiB total JSON. Native generated text remains≤ 4 MiB.
- Headers retain UTF-8 model bytes and duplicate ordering. Python emits byte-valued UTF-8 headers. Fetch/Node/Axios/HTTPie reject non-ASCII values or duplicate names that cannot be represented reliably. Python non-ASCII URLs require explicit encoding; Go special User-Agent rewrite cases reject or explicitly suppress defaults. These are visible unsupported-projection errors, not silent conversion.
- Supported valueless short bundles include I/G. Bare internal LF/CRLF command separators reject, while quoted newlines and backslash continuations remain exact. Lexical diagnostics expose optional UTF-8 byte spans without source text; nonlexical errors may omit spans.
- Native cross-origin redirects strip **all** supplied headers and suppression directives, refuse body replay and deny HTTPS downgrade. This supersedes the original transport proposal that retained X-Note; its historical fixture is unchanged and is not counted as a passing current-policy oracle.
- Native DNS/refused/TLS causes share Connection failure. The original proposed distinct TLS classification remains historical; invalid certificates still reject, proven with an owned self-signed loopback endpoint. No insecure retry.
- Bodyless HEAD/204/304 responses keep original headers and use contentEncoding `not-applied`; unsupported representation coding is not decoded. A3xx without Location is a completed final response, including with zero redirect hops allowed.
- Encoded byte counts mean content-coded entity bytes after transfer framing; they exclude TLS/chunk/header traffic. Returned raw/unformatted body means complete decoded entity bytes. Original encoded body is not retained as an additional Save buffer.
- External generated clients have documented timeout/redirect/configuration differences. Source projection tests are not target-runtime equivalence tests. The native host maintains its own bounded/cancellable policy.

Independent runtime derivation:32 frozen imports are wrapped in operation:import and their pointer expectations receive a `/request` prefix;48 original rejection commands keep their expected classes. Eight source-generation cases retain literal body expectations and target metadata. Original extra cases cover validation, short bundles, compression, UTF-8 header projection, Go suppression and binary/NUL bodies. Source markers in the generic runtime catalogue supplement the 114-case independent AST/source oracle; they do not replace wire tests.

Registration counts are source counts only: 280 utilities, with the historical 202/548 accepted baseline unchanged. A candidate build and runtime/native receipts are required before promoting this batch's acceptance status.
