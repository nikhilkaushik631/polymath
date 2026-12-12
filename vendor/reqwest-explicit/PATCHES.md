# Isolated explicit-default-header extension

Upstream reqwest0.13.5, MIT OR Apache-2.0, registry checksum and VCS revision are in PROVENANCE.json. All original source/license files are retained; Cargo.toml.upstream preserves the normalized published manifest and Cargo.toml.orig preserves the publisher manifest.

Only production behavior change: add opt-in ClientBuilder::clear_default_headers(), which clears the builder's default header map. It does not alter requests, redirects, TLS, parser buffers, decompression, timeouts, or upstream default behavior. One focused internal test covers opt-in behavior. Local package version0.13.5-polymath.1 distinguishes this path package from registry0.13.5.

The request host selects this fork with the reqwest_transport dependency alias; there is no global patch. Other app consumers remain independent. The host reconstructs explicitly supported transport defaults and uses the method to make `Accept:` suppression an absent header, rather than an empty value.

The approved stock HTTP/1 parser buffer remains417,792bytes. The host separately enforces64KiB/128row response acceptance. No smaller preparse allocation guarantee is added.

POLYMATH.patch is the exact diff against cached published source. The isolated host compiled offline and passed22 unit plus4 integration tests, including genuine Accept suppression over owned loopback. The fork-local internal test was not separately run. Production application integration remains pending. See artifacts/next-request-workspace/host-prototype/verification/verified-source.json.
