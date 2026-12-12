# Polymath asset attribution

## Developer reference data

The local Developer reference tools include IANA protocol registry facts under
CC0 and extension associations from the MIT-licensed `mime-db` dataset at commit
`ba120a7f71bc8ab7d5299e88c0049063239029a7`. Original explanatory text and examples
are maintained separately from those registries. The [source manifest](docs/testing/developer-reference-sources.json)
records retrieval URLs, versions, transformations and hashes. Candidate packages
include that provenance and the unmodified `LICENSE-mime-db` text. File signature
inspection uses the existing MIT OR Apache-2.0 `craft-sniff` engine; a recognized
signature does not validate or decode a complete file.

## Animation codec

The GIF tools use `craft-gif` from the local Storytold craft-libs checkout,
based on commit `0b8bbaf4c842da2d47de7b3fddd7170ba6115541`, under
MIT OR Apache-2.0. Polymath's streaming integration is preserved in the
verified [upstream source snapshot](upstream/README.md). The platform notice
collector includes the framework's licenses and the locked GIF encoder,
quantizer and LZW dependency licenses with their provenance and checksums.
Test images and animations are generated from original synthetic fixtures.

## Social text configuration

`vendor/twitter_text_config` contains the Apache-2.0 configuration crate 0.3.1
used by the local social-text tools. Its Rust source and four configuration files
are unchanged; the manifest lowers only the `serde_json` minimum to the existing
locked 1.0.151. [Upstream provenance](vendor/twitter_text_config/UPSTREAM.json)
records original hashes and the license source. The platform notice collector
includes its license and patch provenance in candidate packages.

## HTML presentation runtime

Reveal.js 6.0.2 is MIT licensed, copyright 2011–2026 Hakim El Hattab and
Reveal.js contributors. The unchanged JavaScript, stylesheet and full license
were supplied in `Folio-source-0.4.3-7ce2b9b.zip`. Original upstream:
https://github.com/hakimel/reveal.js. They support local slide layout/navigation;
Polymath's importer and native UI are separate original code. The archive's
sample decks, client media, branding and application runtime are not bundled.

| File | SHA-256 |
| --- | --- |
| assets/html-presentations/reveal-6.0.2/reveal.js | aa1bbbf2617b23a623b23612cb3c5bdb63de512e652bf20fcfa832b045d37844 |
| assets/html-presentations/reveal-6.0.2/reveal.css | 615ee850cbbb98a0f688b60ed37b21819a3f54c9f3e6f20e33e63693ab74a0c0 |
| assets/html-presentations/reveal-6.0.2/LICENSE | b2883e4b610bfa1b4d8fff84c4d4b825cc7d553cbd9fec4777c04068a2859dc0 |

Archive provenance and per-file sizes are recorded in the adjacent `SOURCE.json`.
The runtime license is included in packaged notices.

## Original artwork

The original assets below are contributor-original Polymath artwork, licensed under MIT OR Apache-2.0 (LICENSE-MIT and LICENSE-APACHE). SVG masters are the source; packaging/icons.sh produces PNG and ICNS. No upstream publisher artwork is reused.

| File | Author / source | License | SHA-256 | Use |
| --- | --- | --- | --- | --- |
| assets/icons/archive.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | 99173875d520f8ab740a92dc1cabc1cf6e4ce23d4a3a5c2d848090ebdb5379a1 | Archive entry and Reader tab symbol |
| assets/icons/compress.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | 979f72796d3b4075ba99e0df92d48943e9286b3684b8f8de7f3b83c80bd83677 | Compress workspace symbol |
| assets/icons/home.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 5b058e1f43effffebc882d71ed7f5e336f3edfbacf0721d18cf6476b9efbbba0 | Application / workspace icon |
| assets/icons/images.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | 3c0d1c667eec8b60297bae8b5645d9fd1532492bcb479d42313f434802397c27 | Images workspace symbol |
| assets/icons/music.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | e8cd19ceb89f877ab7459bf099940bdd1b20bce9f8d78b38215475736052548a | Music launch card symbol |
| assets/icons/polymath-1024.png | Original project contributors / local SVG | MIT OR Apache-2.0 | 1b9a3ee6df90bbc15f71615285aa083668f464c08c023b933b9402648d405464 | Application / workspace icon |
| assets/icons/polymath.icns | Original project contributors / local SVG | MIT OR Apache-2.0 | 708ff304a3d09d3510a766ec597482dbe440ab9c48bc669985169a5f74f11c35 | Application / workspace icon |
| assets/icons/polymath.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 6f27e55ced86bdfb2ab30d9fd0e81c6a5fd4afac1213369938a1798fd6b22b36 | Application / workspace icon |
| assets/icons/polymath-menubar.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 45708943d8972145918a59a02e17ea8e563ac27d6dbd00b79ea81d4948696fef | Menu bar icon master |
| assets/icons/polymath-menubar.png | Original project contributors / local SVG | MIT OR Apache-2.0 | fb316601c25c05d7f26bb7f271deca57df9c71a900e0f2b62855528fc006aacd | Menu bar icon image |
| assets/icons/reader.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 0489aca32556dc7a7468c044fbfe88089b57caffbb7a2c8f35866d94400df771 | Application / workspace icon |
| assets/icons/sheets.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | bfd1fec00b3d0e0a47e6dd7e2682a36c4a5fa1e43d66a359ae72157637e6843f | Application / workspace icon |
| assets/icons/slides.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 94914025362737dc151563b5a95cb3d68e3952b4c38e8260ad31f109e09d55f1 | Application / workspace icon |
| assets/icons/tools.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | 601fcefa55176de4fd04aae8d5803ed222b2c6a0e1198ad117751199989dcb54 | PDF Tools workspace symbol |
| assets/icons/video.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | e40203988c325425f21becd9a760c96eadfa2aad5aa8d37601f55cb5d0ce8ad2 | Video workspace symbol |
| assets/icons/whiteboard.svg | Polymath contributors / original local SVG | MIT OR Apache-2.0 | efaf4798b74aac5c5203b70fd2f0ddb47dbe0aa69171405c81ae929ba78617d1 | Whiteboard workspace symbol |
| assets/icons/writer.svg | Original project contributors / local SVG | MIT OR Apache-2.0 | 267c370e36f570548c521eb8cc770ebf5a0eda2e2e0259d4c35b589e945a5da1 | Application / workspace icon |

The document previews on Home are original geometric drawings in `src/home_art.rs`, also licensed under MIT OR Apache-2.0. They do not embed screenshots or artwork from another application.

The shared UI uses a local egui 0.36 compatibility port of [egui-shadcn 0.5.0](https://github.com/FerrisMind/shadcn-rs) by FerrisMind, MIT licensed. Its source is in `vendor/egui-shadcn`, its notice is `vendor/egui-shadcn/LICENSE-MIT`, and the bundle copies that notice to `Contents/Resources/licenses/egui-shadcn`. Polymath's changes are limited to egui API compatibility and local palette integration.

The macOS close path uses [craft-quit](https://github.com/storytold/craft-libs/tree/a01382de4f5415b5a7a9133093be47c9488c1b6b/crates/quit) by Storytold contributors, MIT OR Apache-2.0 licensed. Its license texts are in `assets/licenses/craft-quit` and copied into the application bundle.

Embedded editor fonts, icons and technical data retain the attribution ledgers and notices in ../reader, ../writer, ../sheets, ../slides and ../lightcraft. The bundle copies these ledgers and their license directories into Contents/Resources/licenses. Lightcraft's ArtCraft trademark artwork is not embedded in Polymath. The UI libraries embed their permitted fonts and icons locally.

## Local speech

The migration candidate uses the standalone server from [Voicebox 0.6.1](https://github.com/jamiepine/voicebox/releases/tag/v0.6.1), MIT licensed. The official ARM64 app archive SHA-256 is `f07d628072c9772f6d686cefa9038a694b774f4ea29ca9b420d673d548314be6`; its `Voicebox.app/Contents/MacOS/voicebox-server` SHA-256 is `59ae5830bae38dd1e6faf60ad2797bdeac4c04d741533436279a171a1ca85b3c`. Only that executable was extracted into the shared installers directory; the temporary archive was removed. The source worktree contains newer 0.7 changes and is not the source version of this release binary. The installed 0.8.6 app still uses Voicebox 0.5.0 (runtime SHA-256 `c8e7fd28b0177ad2c0bd9feb8de5f5415f73fbf3588afedd0f03a0621263967a`). Voicebox's MIT license and responsible-use document are bundled. The `PolymathVoicebox` supervisor owns the runtime process group; it starts only on demand on loopback, with model weights outside the bundle.

The optional local [Qwen3-TTS 0.6B MLX model](https://huggingface.co/mlx-community/Qwen3-TTS-12Hz-0.6B-Base-bf16) is Apache-2.0 licensed and downloaded into the user's model cache, not bundled in the installer. The verified `model.safetensors` SHA-256 is `d7c7ed3e3464e3e59de0f955b3755891fa8319ff061c3f0307fe2e1343bc122d`.

The migration candidate's dictation uses [whisper.cpp](https://github.com/ggml-org/whisper.cpp) at commit `79b11911d9d38c4be2fc7dc8b4efeff3324c090f`, MIT licensed. The statically linked CLI was built with Apple Accelerate and Metal disabled using `packaging/speech-build.sh`; its SHA-256 is `4db680497b7f8fd3c701579fab11c3094653d5cedaabf4b7e32702307765eb35`. Only macOS system/Accelerate libraries remain dynamically linked. It is copied into the candidate as `PolymathWhisper`, with the source MIT license in `Contents/Resources/licenses/whisper/LICENSE`. The installed 0.8.6 app retains the earlier `0c7be696371069e0baa2515ed7aa08d5a5473aa6` build (SHA-256 `d6473db6989998dd39d030718e24312f4ffff562a11e2b0d268b6a96b076d9d3`).

The bundled multilingual `ggml-small-q5_1.bin` is a converted [OpenAI Whisper](https://github.com/openai/whisper) model from [ggerganov/whisper.cpp on Hugging Face](https://huggingface.co/ggerganov/whisper.cpp), MIT licensed. SHA-1 `6fe57ddcfdd1c6b07cdcc73aaf620810ce5fc771` matches the publisher's model card; SHA-256 is `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb`. OpenAI's license is kept in `assets/licenses/Whisper-MIT.txt` and copied into the app. No model download or speech network request occurs at runtime.

`packaging/PolymathRecorder.swift` is a Polymath-authored microphone adapter, licensed MIT OR Apache-2.0. It requests ordinary macOS microphone permission and records a temporary 16 kHz mono WAV while Dictate is active. Reader's extracted PDF text is passed to the installed `/usr/bin/say` voice chosen by the user; the narration text file is deleted after playback or Stop.

## Inter interface font and Lucide controls

Phone playback and narration use `play.svg` and `headphones.svg`, copied unchanged
from the pinned framework's Lucide Static 1.63.0 assets. Their ISC/MIT notices are
retained in `assets/icons/LICENSE-lucide.txt` and packaged with platform notices.

| File | SHA-256 |
| --- | --- |
| assets/icons/lucide/play.svg | 1682fc1b9485ea76673e88988a7d08d563d12fcdab662d43dbe1cc5ef2c4b299 |
| assets/icons/lucide/headphones.svg | dfa62365292d9e8295b36f6f415c37244e137fef53613ec3f3b27f4b2c1fecf2 |

Home embeds Inter Regular, Medium and Semibold from `../reader/assets/fonts`, licensed under SIL OFL-1.1 by the Inter Project Authors (including Rasmus Andersson), source https://github.com/rsms/inter. The license is `../reader/assets/fonts/OFL-Inter.txt` and is copied into the bundle. The theme controls use the vendored Lucide `sun` and `moon` SVGs; the library uses `clock`, `folder`, `folder-plus` and `search`. These retain the Lucide/Feather ISC and MIT notices in `../reader/assets/icons/LICENSE-lucide.txt`. Source, version and individual hashes are recorded in `../reader/ATTRIBUTION.toml`, included in every bundle. All assets load locally.

## Previous Manrope interface font

Copyright 2018 The Manrope Project Authors. Source: Google Fonts, commit `66928797f271fed5ee428544e7229685e2d90127`, [upstream font directory](https://github.com/google/fonts/tree/66928797f271fed5ee428544e7229685e2d90127/ofl/manrope). Licensed under SIL OFL-1.1; see `assets/fonts/OFL-Manrope.txt`. The static weights are instances of the upstream variable font, produced by FontTools 4.66.1 using `packaging/home-fonts.py`. Fonts are embedded locally and no download happens at runtime.

| File | SHA-256 | Use |
| --- | --- | --- |
| assets/fonts/Manrope-Variable.ttf | 3ae11c49db0455a3cc33e37d380f20fdb8c7f8b41dc07625c177e3d87a9d6ae6 | Source font for reproducible instances |
| assets/fonts/Manrope-Regular.ttf | e9e1400397ddf980ac722fa3963cbc649be0607c20800e183b20812eb9d27692 | Previous Home font; retained source, no longer embedded by Home |
| assets/fonts/Manrope-Medium.ttf | f45d1fec9ad5bb21d11e66d03f1e0db2a74f2b5ec68261fa7fbe0fcad587c86b | Previous Home font; retained source, no longer embedded by Home |
| assets/fonts/Manrope-SemiBold.ttf | bd145da72692c9d0416a1330b6f47e5056b272ee66f4261b3f73b7e9a0326dd2 | Previous Home font; retained source, no longer embedded by Home |
| assets/fonts/OFL-Manrope.txt | d6a309fcfb963d329a93baf9df66fa5f3c23a4be2b5f67edf24d6cafecde12ac | Font license |

## Pocket TTS native speech runtime

The optional fast read-aloud path uses Kyutai's MIT-licensed Pocket TTS native
macOS ARM64 executable, version 3.3.0 from upstream release v4.0.1:
https://github.com/kyutai-labs/pocket-tts/releases/tag/v4.0.1.
Original executable SHA-256 before local signing:
`447d95181e133b3fda268d248126041722cf1bdf767093f44f2a0d047ab192be`.
The upstream LICENSE is bundled under `Resources/licenses/pocket-tts/`.
The cloning weights and the owner's permitted reference embedding are downloaded
or prepared privately; neither is distributed inside the app or installer.

## Android USB file access

The Polymath-authored `packaging/PolymathAndroid.c` worker and `assets/icons/android-files.svg` use MIT OR Apache-2.0. The worker dynamically links [libmtp](https://github.com/libmtp/libmtp) 1.1.23 and [libusb](https://libusb.info/), both LGPL-2.1-or-later. `packaging/android-helper.sh` verifies the libmtp source archive SHA-256 `74a2b6e8cb4a0304e95b995496ea3ac644c29371649b892b856e22f12a0bdeed`, builds locally, and packages replaceable dynamic libraries plus both COPYING notices. The libmtp source archive is available at https://downloads.sourceforge.net/project/libmtp/libmtp/1.1.23/libmtp-1.1.23.tar.gz; libusb source releases are at https://github.com/libusb/libusb/releases. The helper uses the locally installed libusb development library at build time; it makes no runtime downloads. It is independent of Google’s Android File Transfer application.

## Android platform adapters

`vendor/rfd` is based on rfd 0.17.2 (MIT), and `vendor/arboard` on arboard 3.6.1 (MIT OR Apache-2.0). Their upstream license files remain alongside the source. Polymath adds Android-only document-picker, message-dialog and text/HTML clipboard adapters; desktop backends retain upstream behavior. The Android Activity, private request bridge and mobile controls are Polymath-authored, MIT OR Apache-2.0. AndroidX GameActivity 4.4.0, Core 1.16.0 and AppCompat 1.7.1 use Apache-2.0. Android's launcher image is an unchanged copy of the original `assets/icons/polymath-1024.png`; no new third-party artwork is used. `packaging/platform-notices.py` collects project and embedded-font notices into platform packages.

- `assets/icons/lucide/*.svg`: Lucide contributors, retained from the existing Reader icon set; ISC (`assets/icons/lucide/LICENSE-lucide.txt`).

## EPUB book typography

`assets/fonts/literata/` contains Literata regular and italic variable fonts from
[Google Fonts](https://github.com/google/fonts/tree/main/ofl/literata), licensed
under the SIL Open Font License 1.1 (`OFL.txt` alongside the fonts). Literata is
used for EPUB book text; application controls retain the existing interface font.

## Tectonic LaTeX runtime

The macOS LaTeX workflow bundles the official Tectonic 0.17.0 Apple ARM64
executable from [the upstream release](https://github.com/tectonic-typesetting/tectonic/releases/tag/tectonic%400.17.0).
The downloaded archive SHA-256 is
`a3f1cac7c5678f01661a92212f58480ae3b0634115d880dbc59e2953ded45667`.
Tectonic's MIT notice, its release Cargo lockfile, LaTeX Project Public License
and TeX Live copying conditions are retained under `Resources/licenses/tectonic`.
The engine incorporates upstream components with their respective licenses;
Tectonic's MIT license does not replace those component licenses.

`packaging/latex-runtime.py` creates an offline resource ZIP from unmodified
support files fetched from Tectonic's default v33 bundle. Original file headers
retain their copyright/license notices. `RESOURCE-MANIFEST.json` records each
selected filename/hash and the upstream bundle digest. The bundled subset covers
the documented starter packages rather than all of TeX Live. A runtime manifest
records the compiler and ZIP hashes before local code signing. The compiler runs
with `--untrusted --only-cached` and an explicit local ZIP; compilation does not
fetch packages or upload source documents.

### Native HTML viewer dependencies

The macOS preview embeds the system WKWebView through Wry 0.58.2 (MIT OR
Apache-2.0). The original HTML adapter uses the workspace's `craft-html` parser
and unmodified cssparser 0.38.0 (MPL-2.0), with cssparser-macros 0.7.1 (MPL-2.0),
dtoa 1.0.11 (MIT OR Apache-2.0), dtoa-short 0.3.5 (MPL-2.0), and cookie 0.18.3
(MIT OR Apache-2.0). Packaging retains their supplied license files under
`licenses/bundled-dependencies/`. Exact resolved source URLs/checksums remain in
Cargo.lock; these published crates are available from crates.io under the same
package names and versions. No private source deck, seed asset, Folio desktop
shell or Folio client-specific executable script is included.

### Native QR and barcode encoders

The offline generators use qrcodegen 1.8.0 by Project Nayuki (MIT) and
barcoders 2.0.0 by Andrew Buntine and the barcoders Developers (MIT OR Apache-2.0), with optional renderer dependencies
disabled. Exact crate checksums are pinned in Cargo.lock. The original Polymath
forms, payload handling and SVG export adapter use these encoders; packaging
copies their notices under `licenses/code-encoders/` with a checksum manifest.


### Local QR scanning

QR scanning uses a local fork of quircs 0.10.3 (preserved ISC-form license; upstream Cargo metadata says MIT), derived from Daniel Beer's
quirc and Friedel Ziegelmayer's Rust port. `vendor/quircs/UPSTREAM.json` records
the original crate checksum and source hashes; `PATCHES.md` describes the ECI,
malformed-data and safe-indexing changes. Packaging retains its license and
provenance under `licenses/quircs/`. Text decoding uses the existing encoding_rs
0.8.42 dependency (Apache-2.0 OR MIT OR BSD-3-Clause); image decoding reuses the
existing image and Lightcraft codec dependencies. Independent test images are
original synthetic fixtures generated with ZXing-C++ 3.2.2; that test encoder is
not bundled in Polymath. The camera helper is original Polymath code using macOS
AVFoundation and keeps transient frames local.

### Offline calendar previews

Cron previews use Jiff 0.2.46 and jiff-tzdb 0.1.10 by Andrew Gallant and
contributors (Unlicense OR MIT). The latter bundles IANA time-zone data version
2026f; named-zone resolution reads that bundled data. The host discovers its
local zone through the existing iana-time-zone 0.1.65 dependency (MIT OR
Apache-2.0). Packaging preserves Jiff's COPYING, UNLICENSE and LICENSE-MIT
files under `licenses/bundled-dependencies/`. The cron parser, native controls,
Git command explanations and Gitignore template assemblies are original
Polymath code; command syntax and template capabilities are documented facts.

### Native HTML/CSS source formatting

The source-only formatter uses unmodified cssparser 0.38.0 (MPL-2.0), html5ever
0.40.1 (MIT OR Apache-2.0), and dom_query 0.30.0 (MIT). HTML5 tree context selects
tokenizer states; output retains original source spans instead of serializing
the DOM. The Polymath adapter and workbench are original code. Packaging retains
these dependencies’ license files under `licenses/bundled-dependencies/`; exact
versions and registry checksums remain in Cargo.lock.

The formatter's locked transitive dependency notices, including the Servo
selectors 0.41.0 (MPL-2.0) and servo_arc 0.5.0 (MIT OR Apache-2.0) crates,
are recorded in `licenses/markup-dependencies.json`. The published selectors
archive omits the full MPL text. Packaging therefore reuses the canonical MPL
2.0 text supplied by cached cssparser, explicitly recording that provenance
alongside selectors' original source notice, crate checksum, and pinned upstream
source revision. This fallback is not represented as a selectors-supplied file.

## File workspaces and bounded ZIP reader

`crates/local-file-tools` is Polymath-authored Rust code under MIT OR Apache-2.0.
Its `zip_bounded` dependency selects only `vendor/zip-bounded`, version
`3.0.0-polymath.1`, derived from zip 3.0.0 (MIT, upstream revision
`8c01cb7fec6c4f696f8306f1942044dcf1a8f5b2`). The original MIT license,
upstream manifests, provenance, and exact patch remain in that directory and
are included in packaged notices. Existing registry ZIP dependencies are not
replaced by this fork.

`packaging/copy_licenses.py` collects the exact locked file-tool dependency
closure, including its SHA/HMAC, archive, rustix, zeroize, and entropy libraries.
The generated `licenses/file-workspace-dependencies.json` distinguishes registry
checksums from local source provenance and records copied notice hashes.
Optional and platform-only lock branches are listed conservatively. The cached
r-efi 6.0.0 crate omits license texts; that UEFI-only branch is explicitly recorded
as a missing notice and is not represented as part of the Mac binary.

## Generated asset tools

`crates/asset-tools` and `src/utilities_assets*` are original Polymath Rust code,
MIT OR Apache-2.0. Placeholder text is outlined from the existing bundled Inter
Semibold asset; the exact SIL OFL notice is also retained in
`crates/asset-tools/licenses/OFL-Inter.txt`. SVG rasterization uses the existing
resvg/tiny-skia stack, PNG/JPEG use image, and WebP uses the cached craft-image-codecs
implementation directly with owned pixels. No reference-site code, artwork or
branding is bundled. `crates/asset-tools/PROMOTION.json` records the independent
fixture and source provenance at promotion.

## Icon workspaces

`crates/icon-tools`, `crates/icon-host`, `src/utilities_icons*` and the
`PolymathIconText.swift` helper are original Polymath code under MIT OR Apache-2.0.
They reuse the existing image, SVG, ZIP and Lightcraft codec dependencies.
CoreText renders installed macOS fonts; no Apple font files are copied into
Polymath. The independently authored test images contain synthetic pixels and
text, not reference-site artwork.

`packaging/icon-notices.py` collects the locked icon/SVG dependency notices and
records exact provenance for supplemental profiling and zune license files.
Its manifest reports known missing full license texts explicitly: both `r-efi`
versions are UEFI-only branches; `simd_helpers` supplies an MIT declaration but
no full license text at the pinned revision. That declaration is retained as a
declaration, not relabeled as a license. Successful notice collection does not
claim that this upstream omission is resolved.
