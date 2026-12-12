# Test entry points

The root package declares its Cargo test targets explicitly because this folder
also contains included test modules and command-line verification drivers.
`cargo check --locked --offline --lib --tests` checks the application test module
and these six integration harnesses; it does not execute them:

- `android_ime`
- `business_documents_component` (includes `business_documents_writer.rs`)
- `developer_references_component`
- `home_ui`
- `image_tools_component`
- `media_tools_component`

Run a selected harness with `cargo test --locked --offline --test NAME --
--test-threads=1`. App regressions use `./packaging/verify.sh test FULL_TEST_NAME`.
Preserve existing assertions: successful compilation alone is not passing layout,
rendering, behavior or installed-app validation. New Cargo integration harnesses
must receive an explicit `[[test]]` entry in the root manifest.

## Dedicated verification drivers

These are normal programs whose `main` takes explicit synthetic fixture arguments.
Cargo's default test harness would replace `main` and would not run the intended
verification. Their Python runners compile the correct driver and execute it,
recording dependencies, source hashes, output checks and resource limits.

```
python3 tests/media_large_component.py --plan
python3 tests/media_large_component.py
python3 tests/code_generators_decode.py --core-rlib /absolute/current/libpolymath_local_tools-HASH.rlib --decoder-dir /absolute/existing/test-decoder-directory
```

`media_large_component.rs` uses the runner's freshly compiled, explicit native
`craft_audio` feature set and media library; adding an unrelated application dev
dependency does not recreate that verification lane. It creates only bounded
owned synthetic fixtures, using locally available FFmpeg. `--plan` resolves its
existing dependency context without building or executing media checks.

`code_generators_exports.rs` is compiled by `code_generators_decode.py`; that runner
requires already-installed test-only ZXing-C++ 3.2.2 and Pillow, and independently
decodes the actual exports. No download or installation is implied by these
commands. `business_documents_writer.rs` is a submodule of the component harness,
not a second independent crate.

The existing `business_documents_component.py`, `developer_references_component.py`,
`image_tools_component.py` and `media_tools_component.py` runners remain available
for bounded cached-library checks and optional captures; their receipts describe
the narrower scope. Run only one compiler at a time with one Cargo job, the
shared Reader target cache and the documented disk reserve. Coordinate resource
heavy driver runs separately from app linking or native UI tests.
