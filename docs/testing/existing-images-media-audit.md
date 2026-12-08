# Existing Images, Design and Media integration audit

Source review: 2026-12-09. Scope: the **145 remaining IDs** in these three primary categories in [TOOLS_PROGRESS.md](../TOOLS_PROGRESS.md): Design 19, Images 86, Media 40. The 14 implemented Design utilities have a separate [executable fixture catalogue](utilities-numbers.json).

This is a source and navigation audit, not a runtime test receipt. No app, encoder, camera, microphone or build was run. “Foundation” means reusable code or an adjacent workflow; it does not establish the reference tool's full behavior or acceptance on any platform. The appendix accounts for every remaining ID without promoting existing capabilities to completed tools.

## Actual workspace placement and access

| User task | Current entry point and evidence | Integration implication |
| --- | --- | --- |
| View an image | Open a supported image through Files/Reader; the host routes ordinary opens to `ImageView`. Fit, zoom, fullscreen and **Edit image** are implemented in [image_view.rs](../../src/image_view.rs). Editing routes to the embedded Images engine in [main.rs](../../src/main.rs), `open_routed`. | Keep viewing in Reader and raster editing in Images. Add focused actions to the existing image context rather than generic text forms. |
| Edit/crop/export photos | **Edit image → Images**; right strip contains **Edit** and **Crop & Rotate (C)**. **Export** is on the Images top bar; selected-photo context menu also exposes Export. See [strip.rs](../../../lightcraft/crates/ui-egui/src/panels/strip.rs), [topbar.rs](../../../lightcraft/crates/ui-egui/src/panels/topbar.rs), [grid.rs](../../../lightcraft/crates/ui-egui/src/panels/grid.rs). | Reuse selection, preview, undo and export. A new direct tool still needs an explicit operation and options, especially for batch behavior. |
| Inspect photo metadata | Images **Info → All Metadata…**, also **Photo → Metadata → All Metadata…** in the engine menu model. [Info panel](../../../lightcraft/crates/ui-egui/src/panels/right/info.rs), [menu commands](../../../lightcraft/crates/ui-egui/src/menus/ui_commands.rs), [dialog](../../../lightcraft/crates/ui-egui/src/dialogs.rs). | Stronger than the ledger's generic photo-inspection description: a searchable, grouped EXIF/TIFF/GPS/XMP inspector already exists. Verify host/phone menu reachability and tag coverage rather than rebuilding it. |
| Create a contact sheet | Images menu model **File → Contact Sheet PDF…**; [dialog](../../../lightcraft/crates/ui-egui/src/dialogs.rs), [engine command](../../../lightcraft/crates/engine/src/cmd/export.rs) `export.contactSheet`. | PDF output is implemented. This does not cover raster contact-sheet export or edge-to-edge screenshot stitching. |
| Play audio/video | Open a media file in Reader. [media_view.rs](../../src/media_view.rs) provides playback controls, fit/fullscreen and speed presets; phone actions use **Playback options**. | Playback-speed changes do not create modified media files. Keep player controls distinct from export operations. |
| Edit media | Home **Video**, then **Add videos** or **Add audio**; timeline selection, **Properties**, **Split at playhead**, **Delete segment**, **Export video/audio**. [video_editor.rs](../../src/video_editor.rs). | There is **no dedicated Audio workspace** in [workspace.rs](../../src/workspace.rs). Current audio editing is inside Video; the ledger now uses Video/Reader rather than implying a separate Audio module. Standalone audio tools still need clearer placement/navigation. |
| Compress files | Home **Compress**, queue files and select a preset; [compress_view.rs](../../src/compress_view.rs), [compress_engine.rs](../../src/compress_engine.rs). | Preserve the queue/job/cancel/result flow. Add direct settings only where implemented and supported. |
| View SVG | Open `.svg` in Reader; [source_view.rs](../../src/source_view.rs) displays source and a rendered preview, side by side on wider layouts. | Existing rendering is not an SVG optimizer, structure inspector, editable vector canvas or PNG download workflow. |

## Image foundations and concrete missing work

**Export/conversion/resize.** [Export options](../../../lightcraft/crates/engine/src/export/options.rs) define JPEG, PNG, TIFF, flat PSD, WebP, AVIF, JXL, original-plus-settings and DNG variants. Resize modes include long/short edge, width/height, bounding dimensions, megapixels and percentage, with “don't enlarge.” [Export UI](../../../lightcraft/crates/ui-egui/src/dialogs/export.rs) exposes sizing; [dialogs.rs](../../../lightcraft/crates/ui-egui/src/dialogs.rs) exposes metadata and watermark options. [Codecs](../../../lightcraft/crates/codecs/src/lib.rs) have separate format handling; [feature configuration](../../../lightcraft/crates/codecs/Cargo.toml) gates AVIF/JXL/HEIF capabilities. The export enum alone does not prove a particular input decoder is enabled in a shipped package.

Add operation-specific entry points and fixtures for conversion, resizing and batch jobs. Test alpha-to-JPEG flattening, orientation, color profiles, metadata policy, unsupported inputs and collision handling. An app-icon/favicon exporter additionally needs actual size manifests, icon containers and directory naming; resize support is insufficient. GIF decoding is not animated-GIF creation or frame-preserving conversion.

**Edits/effects.** [Develop commands](../../../lightcraft/crates/engine/src/cmd/develop.rs), [control definitions](../../../lightcraft/crates/develop/src/controls.rs) and the [Edit panel](../../../lightcraft/crates/ui-egui/src/panels/edit.rs) expose non-destructive crop and photographic adjustments, including grain, vignette and color controls. Reuse them for equivalent operations after comparing the exact parameter semantics. Gamma, arbitrary inversion, duotone, sepia, whole-image blur and named presets must not be marked equivalent solely because curves or color grading exist. Batch crop needs an explicit aspect/composition policy and consistent multi-selection behavior.

**Text/composition/privacy.** [Watermark renderer](../../../lightcraft/crates/engine/src/export/watermark.rs) is a text-overlay foundation, not a free-positioned caption/meme editor. [Print commands](../../../lightcraft/crates/engine/src/cmd/print.rs) offer page layout/borders, not standalone padded raster export. [Masks](../../../lightcraft/crates/engine/src/cmd/masks.rs) are editable photo operations; irreversible redaction, pixelation, transparent-background extraction and signature cleanup require dedicated rendering/export checks. Source preservation and undo must not leave concealed pixels recoverable in a purportedly redacted export.

**Metadata.** [photo.allMetadata](../../../lightcraft/crates/engine/src/cmd/query.rs) reads tag rows and XMP with sidecar precedence. Export `MetadataPolicy::None` intentionally retains an sRGB profile. Do not advertise complete byte-level metadata removal or lossless removal: verify EXIF/GPS/XMP absence in the saved result, and disclose re-encoding/profile behavior.

## Media foundations and platform limits

[video_pipeline.rs](../../src/video_pipeline.rs) uses `cfg(not(target_os = "android"))` desktop branches with local FFmpeg/ffprobe discovery. Earlier “Mac” descriptions in the ledger were imprecise and have been corrected: these are desktop paths, not intrinsically Mac-only APIs. Actual installed Windows binaries/codecs are unverified here.

Desktop exports are MP4 for video and M4A for audio-only timelines. Existing cuts, trim ranges, original-audio mute, extra tracks and gain are useful foundations for trim/join/volume/extract operations. They do not establish WAV bit-depth/sample-rate conversion, pitch-preserving tempo, fades, normalization, reverse or a general codec selector. Frame probes/thumbnails currently feed previews; add a user-facing bounded extraction range, interval, naming and output destination before counting frame-export tools.

Android `validate_android_edits` explicitly requires video, limits cuts to 64 clips, and rejects titles, non-cut transitions, additional audio tracks, changed gain and misaligned original audio. Export writes MP4 through the Android platform bridge. It therefore does **not** provide audio-only export or desktop effect parity. [compress_engine.rs](../../src/compress_engine.rs) explicitly rejects Android audio/video compression; image/PDF branches are separate. A successful Rust build does not remove these limitations.

Microphone/dictation infrastructure in [voice.rs](../../src/voice.rs) is not an exportable voice recorder with recording controls. Camera/screen capture, tone/noise/metronome synthesis, waveform/spectrogram and audio DSP need dedicated implementations or separately verified integrations.

## Remaining Design work

[Slides shape commands](../../../slides/crates/engine/src/cmd/shape.rs), notably `shape.fill`, support gradients and patterns on slide shapes. They do not supply standalone downloadable background/pattern tools or CSS generators. [Writer font commands](../../../writer/crates/engine/src/cmd/font.rs) cover font addition/listing/removal and substitution; they are not font pairing or a general glyph/variable-axis inspector. Keep text/CSS-producing generators in Utilities, image/background generation in Images, and document-specific fill/font controls in their editors.

The existing `color-tools` implementation is named **Color values** and converts opaque HEX values; it is not a visual screen eyedropper. Existing gradients generate two-color CSS; they do not cover mesh gradients. Preserve these scope distinctions in user-facing progress claims.

## Acceptance recipes before marking IDs complete

1. **Raster:** use an opaque grid JPEG, transparent PNG, orientation-tagged image and synthetic EXIF/GPS fixture. Open through the real file route; apply the operation; export to a new path; reopen and verify dimensions/pixels/alpha/tags. Confirm original bytes are unchanged, cancellation leaves no published partial output, and unsupported formats report errors. Batch with distinct dimensions and duplicate basenames.
2. **Media:** use a short labeled color-bar clip with known tone/silence segments and a rotation-tagged clip. Trim/split/mute/export, reopen, verify duration, frame orientation and audio presence. Compare playback speed versus saved-file speed. Exercise desktop runtime absence and the Android rejection cases above.
3. **UI:** test 320/360/412-pixel portrait widths, short height, touch scrolling, parameter labels, file-provider import/export, cancellation/back and memory pressure. Confirm actions appear in the selected file's workspace and do not suggest unavailable phone features.
4. **Design:** compare actual output to explicit geometry/CSS expectations, export/reopen the artifact, test Unicode/text overflow and transparent backgrounds where applicable. A rendered preview alone does not prove downloadable output fidelity.

No recipe above was executed during this source audit. Link future test receipts per ID in the main ledger.

## Complete remaining-ID coverage

The groups below preserve the ledger's mapped-source relationships. A source group is a starting point for integration, not a claim that every listed operation is implemented. “No dedicated workflow established” means the scoped host/API review did not establish that tool; it is not proof that no reusable algorithm exists anywhere upstream.

### Design: 19 IDs

- [shape.rs](../../../slides/crates/engine/src/cmd/shape.rs) foundation: `background-generator`, `pattern-generator`.

- No dedicated workflow established: `color-blindness-simulator`, `css-blob-generator`, `css-button-generator`, `css-noise-generator`, `css-pattern-generator`, `font-pairing`, `glassmorphism-generator`, `mesh-gradient-generator`, `neo-brutalism-generator`, `neumorphism-generator`, `noise-texture-generator`, `palette-generator`, `svg-optimizer`, `svg-to-png`.

- [font.rs](../../../writer/crates/engine/src/cmd/font.rs) foundation: `font-inspector`.

- [source_view.rs](../../src/source_view.rs) foundation: `svg-inspector`, `svg-tools`.

### Images: 86 IDs

- [print.rs](../../../lightcraft/crates/engine/src/cmd/print.rs) foundation: `image-border`.

- [watermark.rs](../../../lightcraft/crates/engine/src/export/watermark.rs) foundation: `add-caption`, `add-text-to-image`, `meme-generator`.

- [options.rs](../../../lightcraft/crates/engine/src/export/options.rs) foundation: `app-icon-generator`, `avif-to-jpg`, `avif-to-png`, `batch-convert`, `batch-resize`, `batch-rotate`, `bmp-to-png`, `image-convert`, `image-crop`, `image-dimensions`, `image-flip`, `image-resize`, `image-rotate`, `image-watermark`, `jpg-to-png`, `jpg-to-webp`, `png-to-jpg`, `png-to-webp`, `remove-metadata`, `webp-to-jpg`, `webp-to-png`.

- [compress_engine.rs](../../src/compress_engine.rs) foundation: `batch-compress`, `image-compress`, `image-optimizer`.

- [develop.rs](../../../lightcraft/crates/engine/src/cmd/develop.rs) foundation: `batch-crop`, `blur-image`, `colorize-image`, `duotone-generator`, `film-grain`, `gamma-correction`, `grayscale-image`, `hue-shift`, `image-effects`, `image-filters`, `invert-image`, `photo-editor`, `image-transform`, `sepia-filter`, `sharpen-image`, `vignette-effect`.

- No dedicated workflow established: `threshold-image`, `browser-mockup`, `circle-crop`, `image-color-blindness`, `color-extractor`, `edge-detection`, `emboss-image`, `favicon-generator`, `gif-maker`, `halftone-generator`, `image-split`, `image-to-ascii`, `image-to-base64`, `image-to-ico`, `laptop-mockup`, `text-favicon`, `macos-window-frame`, `image-palette`, `phone-mockup`, `photo-to-sketch`, `pixel-art-maker`, `placeholder-image`, `posterize-image`, `rounded-corners`, `screenshot-studio`, `solarize-image`, `sprite-sheet-generator`, `windows-window-frame`.

- [masks.rs](../../../lightcraft/crates/engine/src/cmd/masks.rs) foundation: `image-redact`, `green-screen-remover`, `image-pixelate`, `remove-background`, `remove-white-background`, `signature-extractor`.

- [contact_sheet.rs](../../../lightcraft/crates/engine/src/contact_sheet.rs) foundation: `contact-sheet`, `image-combine`, `screenshot-stitch-horizontal`, `screenshot-stitch-vertical`.

- [lib.rs](../../../lightcraft/crates/codecs/src/lib.rs) foundation: `gif-to-png`.

- [reader_tabs.rs](../../src/reader_tabs.rs) foundation: `image-compare`.

- [query.rs](../../../lightcraft/crates/engine/src/cmd/query.rs) foundation: `image-metadata`.

- [image_view.rs](../../src/image_view.rs) foundation: `image-viewer`.

### Media: 40 IDs

- [video_editor.rs](../../src/video_editor.rs) foundation: `audio-fade`, `audio-joiner`, `audio-trimmer`, `audio-volume`, `extract-audio`, `mute-video`, `video-resize`, `video-rotate`, `video-trim`, `video-converter`, `video-frames`, `video-thumbnails`.

- [media_view.rs](../../src/media_view.rs) foundation: `audio-inspector`, `audio-speed`, `video-speed`, `video-inspector`.

- No dedicated workflow established: `audio-spectrogram`, `binaural-beats`, `audio-tempo`, `video-crop`, `dtmf-generator`, `frequency-sweep`, `gif-frames`, `gif-maker-media`, `metronome`, `normalize-audio`, `audio-pitch`, `remove-silence`, `reverse-audio`, `screen-recorder`, `stereo-to-mono`, `tone-generator`, `video-to-gif`, `audio-waveform`, `webcam-photo`, `webcam-recorder`, `noise-generator`.

- [compress_engine.rs](../../src/compress_engine.rs) foundation: `audio-converter`, `video-compress`.

- [voice.rs](../../src/voice.rs) foundation: `voice-recorder`.
