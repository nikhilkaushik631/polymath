# Bounded inline file-tool requests

`run_inline(tool_id, json_text) -> Result<serde_json::Value, Error>` is an automation interface, separate from native selected-file operations. It never opens a path, publishes a file, starts a server or executes decoded content. Native file sizes are not subject to these inline limits.

Registry integration: `polymath_local_tools::run(tool_id, json_text, &Parameters::new())` uses this contract and returns compact JSON with extension `json`. All six routes belong to Files. No external parameters are accepted. The typed direct entry is also re-exported as `polymath_local_tools::file_run_inline`. These are source-candidate registrations; native and release verification remain separate.

All requests carry a lowercase `operation` tag. Structs reject unknown and duplicate fields. Input JSON is at most 1 MiB; decoded UTF-8/Base64 data is at most 768 KiB in aggregate; complete serialized JSON output is at most 1 MiB. ZIP selected expanded bytes also count toward the decoded aggregate, in addition to archive bytes. Errors return no partial report or output. Byte counts and offsets supplied as strings are unsigned decimal, with checked u64 arithmetic. Base64 must be canonical padded standard Base64 without whitespace.

| Route | Operations | Required fields and options |
|---|---|---|
| `file-hash` | `hash` | `source:{kind:"text",text:"..."}` or `{kind:"bytes",base64:"..."}`; optional UTF-8 `key` for text-only HMAC; `encoding:"Hex"` or `"Base64"` (default Hex), `uppercase:false`; optional `verify:{algorithm:"SHA-256",expected:"..."}`. All four SHA256/384/512/SHA1 digests are returned. |
| `file-compare` | `compare` | `leftBase64`, `rightBase64`; returns exact comparison/count/offset/context and both SHA256 hashes. |
| `file-size-analyzer`, `folder-inspector` | `summarize` | `entries:[{path:"display/label",size:"123",mime:"text/plain"}]`; MIME is optional. Paths are labels only and are never read. Totals remain exact decimal strings. |
| `hex-viewer` | `window` | `bytesBase64`; `offset:"0"`, `length:1024`, `rowBytes:16` defaults. Length at most 64 KiB; widths 8/16/32. Returns bounded bytes and display rows. |
| `hex-viewer` | `search` | `bytesBase64`, `query`; `mode:"Auto"`/`"Hex"`/`"Text"`, `start:"0"`, `limit:1000` defaults. Returns overlapping offsets and continuation. |
| `hex-viewer` | `inspect` | `bytesBase64`, `offset:"0"`; returns only numeric widths available at that byte, preserving int64 as a string. |
| `hex-viewer` | `dump` | `bytesBase64`; `start:"0"`, optional `length` decimal string (remaining data by default), `rowBytes:16`. Returns exact text without final LF, subject to the inline output budget. |
| `zip-create` | `create` | `entries:[{path:"a.txt",bytesBase64:"YWJj"},{path:"folder/",directory:true}]`; `level:6` defaults, allowed 0/1/6/9. Returns complete `archiveBase64`, `extension:"zip"`, entry count. Directory entries cannot have content. |
| `zip-create` | `list` | `archiveBase64`; returns entry metadata and unavailable reasons for unsupported/encrypted/unsafe entries. Malformed archives are errors. |
| `zip-create` | `extract` | `archiveBase64`, explicit `indices`, explicit `expandedBudget` decimal string at most 786432. Returns selected files as Base64 and directories as metadata; no filesystem writes. Duplicate/unavailable entries or exceeded budgets fail before any result is returned. |
| `zip-create` | `repack` | Same explicit selection/budget as extract, optional `level:6`; returns a new ZIP containing only selected safe entries. |

This is a new Polymath automation contract, not a representation of reference website controls. The native UI uses retained handles and streaming exports directly, supports full/range hex exports beyond the inline result limit, and obtains permission through native pickers. The public adapter does not expose synthetic fixture-only branches such as expected-digest injection or arbitrary filename checksum construction.

The synthetic `file-tools-probe` accepts an optional `api:"inline"` selector solely for the verification harness. Its legacy fixture projection remains separate and retains unchanged independent fixture expectations.

Validation: the isolated prototype passed all 29 Rust tests, 37 independent inline API checks, 88 original/boundary checks and eight separately guarded parser cases. The promoted production crate has equivalent implementation with dependency alias/module/test-path changes; its workspace build and native acceptance remain pending. See [file-tools-validation.json](file-tools-validation.json).
