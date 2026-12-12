# Asset core licenses

Original core source uses MIT OR Apache-2.0; both license texts are included.
The placeholder font is the existing, unmodified sibling Reader asset
`reader/assets/fonts/Inter-SemiBold.ttf`, distributed under SIL OFL1.1. Its complete
notice is copied here as `OFL-Inter.txt`; no system font lookup occurs at runtime.
The compiled-in file SHA256 is
`78a843fade9d4612a5567302fb595b56976eb5fcebf4fea5a5912d638bafcde3`.

The optional WebP bridge calls the existing MIT OR Apache-2.0
`framework/craft-libs-legacy/crates/image-codecs` package directly. No codec source
is copied or patched. Root packaging must retain its transitive dependency notices,
as well as those for resvg/usvg/tiny-skia, svgtypes, ttf-parser, image and serde.
This crate does not replace the root license collector or claim package acceptance.
