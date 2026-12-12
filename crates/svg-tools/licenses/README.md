# Font and dependency notices

Original SVG implementation is MIT OR Apache-2.0. Both license texts are included.
Raster text uses the unmodified sibling Reader Inter SemiBold font, under the
included SIL OFL 1.1 notice. The embedded font SHA-256 is
`78a843fade9d4612a5567302fb595b56976eb5fcebf4fea5a5912d638bafcde3`.
Its build path is `reader/assets/fonts/Inter-SemiBold.ttf`; no system font lookup
or font download is performed. The root package collector must preserve the
existing notices for quick-xml, roxmltree, cssparser, simplecss, svgtypes,
resvg/usvg/tiny-skia, ttf-parser, image, serde/serde_json, base64 and their exact
locked dependency closure. No dependency source is copied or patched here.
