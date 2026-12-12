# Unregistered adapter proposal

Exact frozen inventory IDs: `http-client`, `curl-converter`; category Developer for both. Two native routes share one retained transient request workspace. Existing `curl-generator`, `fetch-generator`, `python-requests-generator`, and `httpie-generator` remain distinct existing entries and are not added again.

The proposed inline schema uses tagged JSON operations `import`, `validate`, `generate`; no `send`, shell execution, endpoint fetch, native file path, proxy credentials or destination authority. Both IDs can perform all three offline operations. Unknown fields/options reject. A raw cURL string lives only inside `command`, preventing accidental fallback from malformed JSON to executable semantics.

Examples:

```json
{"operation":"import","command":"curl --json '{\"n\":9007199254740993}' https://example.invalid/"}
```

```json
{"operation":"generate","target":"python","request":{"method":"POST","url":"https://example.invalid/","headers":[],"body":{"mode":"text","base64":"YWJj"},"redirects":{"follow":false,"max":5},"timeoutMs":30000,"connectTimeoutMs":10000,"compressed":false}}
```

Results remain explicit JSON: imported request; `valid:true`; or complete GeneratedCode including target/language/text/notes. Input envelope≤1MiB, output envelope≤4MiB; those serialization bounds supplement the core's decoded request/source bounds. No source truncation. Error formatting uses fixed class/message and optional numeric source spans only.

The `.rs.proposal` file mirrors the prepared local-tools adapter; neither it nor that adapter is registered in root dispatch yet. The actual pure `run_inline` API is now implemented in this crate. Serialization uses a capped writer and does not first allocate an unbounded output. Before enabling it, root must add the dependency/module, test genuine offline dispatch/rejections, update count ledgers and retain native Send as an independent authenticated UI action. No tool-completion count changes are justified by this proposal alone.
