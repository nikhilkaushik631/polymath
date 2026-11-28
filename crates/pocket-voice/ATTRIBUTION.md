# Pocket inference code attribution

The adapted Pocket TTS wrapper is by Kyutai and its contributors, under the MIT
license in `LICENSE`. `UPSTREAM.json` records the exact source revision, fetched
file hashes and local adaptations.

`ptts` is pinned to `gabrieldemarmiesse/xn-ptts` revision
`7efa26973f81bba42cf2ace8da2c1eb9b605d54d`, under MIT OR Apache-2.0. Its exact
upstream notices are `LICENSE-ptts-MIT` and `LICENSE-ptts-APACHE`.

`xn` is pinned to crate version 0.2.11, archive SHA-256
`0f0498e2301d24e347fd391df00eda2d33b2529e9b32e1ba9ce215cfc5f1fd36`.
Its published `.cargo_vcs_info.json` identifies repository revision
`878928e6bc9e10686b3bcd5dd422ae81f54c24cb` in `LaurentMazare/xn`, path `xn-core`.
The published crate omits the root license files; `LICENSE-xn-MIT` and
`LICENSE-xn-APACHE` are copied from that exact repository revision.

`ATTRIBUTION-dependencies.json` records the notice source URLs and hashes.
The cached `sentencepiece` 0.14.0 Rust wrapper declares **MIT OR Apache-2.0**;
`sentencepiece-sys` 0.14.0 declares **Apache-2.0**. Neither package declares LGPL.
The wrapper's published crate omits its root license files, so the two
`LICENSE-sentencepiece-wrapper-*` notices come from the exact repository revision
identified by its `.cargo_vcs_info.json`:
`ff5626ae0058103e16244b35772d6bb1d655a6df`.

`LICENSE-sentencepiece-source` and the `esaxx`, `absl`, `protobuf-lite` and
`darts-clone` notices are copied directly from the cached static C++ source
package. Their original copyright and redistribution text is preserved. The
receipt records each package/version, original path and SHA-256, plus the
published Cargo metadata and its hash.

These files cover the identified inference code, not every transitive dependency
or the model/voice assets. Host packaging must also retain resolved dependency
notices and the separate Kyutai model/tokenizer attribution. The model is
identified by its publisher as CC BY 4.0; it is not licensed under these code
licenses. The personal Raphael reference is not part of the upstream source.
