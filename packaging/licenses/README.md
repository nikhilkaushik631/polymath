# Upstream license notices

Some published objc2 crates omit their repository's `LICENSE.md`. The copies in
`objc2/<revision>/` preserve that notice verbatim at each crate's recorded
`.cargo_vcs_info.json` revision. `objc2/provenance.json` records the official URL,
retrieval time, byte length and SHA256. Only 6,695 bytes of license text were
retrieved; no source archive, runtime or model was downloaded.

`system-font-fallbacks.json` maps each exact crate version and locked checksum to
its source revision and notice hash. `copy_licenses.py` checks those values before
packaging and never downloads missing notices. A version or provenance mismatch
must be reviewed, not accepted by copying another version's notice.

These upstream notices link standard license terms and discuss Apple SDKs. They
are preserved without adding copyright statements. Notice collection is not a
legal-compliance determination. The optional non-Mac `r-efi` omission is recorded
in the collection receipt and does not block the Mac notice check.

The icon/SVG collector recognizes the complete MIT terms, copyright notices and
author lists in `r-efi` 5.3.0 and 6.0.0's upstream `AUTHORS` files. The pins in
`icon-dependencies/r-efi-*/provenance.json` record their exact version, registry
checksum, source revision, byte count and SHA256. Each cached file was compared
with its registry archive, whose SHA256 matches `Cargo.lock`; collection retains
the full file verbatim. This corrects two filename-based omissions without
substituting license text.

`simd_helpers` 0.1.0 still lacks full license text at its pinned source revision.
Its complete upstream tree was rechecked and matches the recorded provenance;
only its MIT declaration is supplied. The icon collector continues reporting
this gap and `macPackagingComplete: false`.
