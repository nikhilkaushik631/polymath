# Verification for checkouts and reconstructed source

`verify.sh` keeps the formatting, locked/offline Cargo, exact-test, native smoke,
background, signing and DMG gates. Its source gate now checks the actual source
root before these build operations. Both source and formatting failures are
reported by `lint`; either failure prevents subsequent build/test/release work.

In a Git checkout, the Git top-level must be exactly the host root. The check
covers changes relative to HEAD (index and worktree) and nonignored untracked
files. An enclosing checkout is refused, even if `git diff --check` there would
succeed. No source files are rewritten.

For a Gitless candidate or reconstructed sibling layout, first finish edits and
export a new reviewed bundle using `export-upstream-stage.py`. The preliminary
staging `manifest.json` is not sufficient: use the durable bundle with
`kind: polymath-frozen-stage`, `manifest.sha256`, patches and added-file blobs.
Source changes after export deliberately invalidate this gate.

```sh
POLYMATH_SOURCE_SNAPSHOT=/path/to/reviewed/december-candidate \
POLYMATH_SOURCE_OBJECTS=/path/to/local-git-repositories \
POLYMATH_SOURCE_WINIT_OBJECTS=/path/to/winit-source.git \
./packaging/verify.sh lint
```

The object root uses sibling paths `polymath`, `writer`, `sheets`, `reader`,
`slides`, `lightcraft`, `voicebox`, `speech-engine` and `framework/...`. Each
repository must contain the exact frozen revision named by the bundle; dirty
worktrees in those object repositories are not used. Winit may be a bare object
repository. This check performs no fetch, build or checkout.

The verifier checks the bundle checksum, exact baseline Git inventories,
reconstructed patch/blob result trees, changed-file SHA-256/modes, and the actual
candidate source inventories across all repositories before and after checking.
It uses isolated temporary Git indexes. `git diff --check` compares each exact
baseline against its complete result tree, including added blobs; untouched
upstream whitespace is not presented as an adaptation error. Generated outputs,
models and caches use the same exclusions as the exporter. The existing
`cargo fmt --all -- --check` remains required and may separately expose existing
formatting problems in path dependencies; the verifier never blanket-formats
vendored source or silently skips that gate.

Run these source-only tests without Cargo:

```sh
python3 packaging/verify-source.py --self-test
python3 packaging/export-upstream-stage.py self-test
bash -n packaging/verify.sh
```

Synthetic tests exercise exact-root checkout handling, untracked additions,
ancestor rejection, source drift, and whitespace defects in added and modified
files. A matching source snapshot is an integrity check, not an independent
signature or proof that builds, runtime smoke tests or release checks passed.
