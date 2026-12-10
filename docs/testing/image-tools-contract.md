# Image tools: contracts and verification gates

11 December 2026. **Source implementation in progress; no accepted-tool or delivery-count promotion.** This supplements the [workspace plan](next-workspace-tools-plan.md) with individual-page evidence and the proposed Mac job API. No new branding, remote processing, dependencies or external image assets are required.

## Reference scope

The original [548-ID inventory](../research/jellykit/catalogue.json) identifies the 22 IDs below. Eighteen individual public pages were readable on this review date; four converter pages failed twice. Their server-rendered descriptions are evidence, but the interactive forms remained “Loading tool”. Dynamic options, defaults and output behavior have **not** been exhaustively verified. A direct HTML request also returned HTTP 403. Do not call this complete reference parity. Current site category totals differ from the historical inventory and do not change its denominator.

| Exact ID / individual reference | Observed contract | Acceptance implication |
| --- | --- | --- |
| [image-convert](https://jellykit.site/tools/image-convert/) | One/many inputs; PNG/JPEG/WebP and conditional AVIF outputs; quality, optional resize, JPEG background, batch ZIP. | Three output formats, no resizing, single-only input or lossless-only WebP do not establish full parity. Broader GIF/SVG input support is also advertised. |
| [batch-convert](https://jellykit.site/tools/batch-convert/) | Many images into a chosen format. | Mixed dimensions, independent errors, safe naming and completed-output receipt required. |
| [jpg-to-png](https://jellykit.site/tools/jpg-to-png/) | Individual page unavailable; exact pair confirmed by saved inventory and converter links. | Verify JPEG→PNG; extra controls and batch behavior remain unconfirmed. |
| [jpg-to-webp](https://jellykit.site/tools/jpg-to-webp/) | Individual page unavailable; pair confirmed by inventory/links. | Verify actual WebP bytes; do not infer its complete option set. |
| [png-to-jpg](https://jellykit.site/tools/png-to-jpg/) | Individual page unavailable; pair confirmed by inventory/links. | Verify explicit alpha flattening and actual JPEG; remaining parity unconfirmed. |
| [png-to-webp](https://jellykit.site/tools/png-to-webp/) | One or multiple PNG inputs. | Single-only preset is incomplete; preserve supported alpha. |
| [webp-to-jpg](https://jellykit.site/tools/webp-to-jpg/) | Individual page unavailable; pair confirmed by inventory/links. | JPEG background and format tests required; remaining parity unconfirmed. |
| [webp-to-png](https://jellykit.site/tools/webp-to-png/) | One/many WebP inputs. | Multi-file and transparency cases required. |
| [bmp-to-png](https://jellykit.site/tools/bmp-to-png/) | One/many BMP inputs. | Test padded rows, bottom-up/top-down storage and malformed lengths. |
| [avif-to-jpg](https://jellykit.site/tools/avif-to-jpg/) | One/many AVIF inputs; browser decoder availability noted. | Actual candidate decode, orientation, alpha flattening and memory refusal required. |
| [avif-to-png](https://jellykit.site/tools/avif-to-png/) | One/many AVIF inputs. | Verify alpha, output dimensions and bounded decoding. |
| [image-resize](https://jellykit.site/tools/image-resize/) | Dimensions specified in pixels **or percent**; description includes one/many. | Fit/exact pixel boxes alone omit percent scaling; define rounding/upscaling rules. |
| [batch-resize](https://jellykit.site/tools/batch-resize/) | Many images resized together. | Compute dimensions per source; retain aspect ratio unless exact stretch is selected. |
| [image-crop](https://jellykit.site/tools/image-crop/) | Drag handles or choose aspect ratio. | Numeric rectangles alone are partial; keyboard coordinates should complement accessible crop handles. |
| [batch-crop](https://jellykit.site/tools/batch-crop/) | Per-image ratio crop, including square, 4:5 and 16:9. | Applying one absolute pixel rectangle to every file is not this operation. |
| [image-rotate](https://jellykit.site/tools/image-rotate/) | Rotate, flip and straighten. | Quarter turns alone omit straightening; document crop/expanded-canvas behavior. |
| [batch-rotate](https://jellykit.site/tools/batch-rotate/) | Rotate **or flip** many images. | Batch UI must expose both operations. |
| [image-flip](https://jellykit.site/tools/image-flip/) | Horizontal or vertical mirroring. | Verify asymmetric pixel positions and composition with EXIF orientation. |
| [image-watermark](https://jellykit.site/tools/image-watermark/) | Text watermark, one/many images. | Text is explicit; image/logo overlay is not established by the keyword “logo”. Exact positions, opacity and font options need further interactive inspection. |
| [image-metadata](https://jellykit.site/tools/image-metadata/) | EXIF, camera, GPS and dimensions. | Byte counts alone are insufficient. Show bounded actual tag values, distinguish absent/unreadable metadata, keep GPS local. |
| [image-dimensions](https://jellykit.site/tools/image-dimensions/) | Width, height, aspect ratio and megapixels. | Report stored and orientation-adjusted dimensions where different, with clear units. |
| [remove-metadata](https://jellykit.site/tools/remove-metadata/) | Remove location/camera/hidden metadata; multiple inputs accepted. | Verify encoded output independently; disclose re-encoding, profile policy and retained format-required fields. |

Unimplemented requirements stay visible as gaps until implemented and tested. Safe, explicitly documented resource limits are appropriate; they must not masquerade as feature equivalence. A Mac-native output folder can be useful alongside ZIP, but is not proof that a reference ZIP feature exists.

## Agreed adapter direction and safeguards

Core/UI coordination proposed `process_file(path, &Options, &AtomicBool) → Processed`: optional encoded bytes, output format/dimensions, ≤320-edge RGBA preview, metadata and warnings. One serial worker processes a queue of at most 64 files; input ≤32 MiB and decoded/output canvas ≤16 MP. Initial formats are PNG/JPEG/WebP/BMP/AVIF inputs and PNG/JPEG/WebP outputs; the table above identifies resulting gaps. Fixed pair presets validate sniffed source format, not filename extensions.

- Normalize EXIF orientation exactly once before crop/resize/rotate. AVIF already applies container transforms in the existing decoder and reports orientation 1. Do not apply its original embedded EXIF a second time.
- Retain straight alpha for PNG/WebP. Interpolation must use premultiplied color to prevent hidden RGB bleeding at transparent edges. JPEG must composite onto the chosen background before its encoder drops alpha. Explain the output conversion to 8-bit sRGB and metadata removal, including ICC; this is not lossless preservation of source precision or gamut.
- Inspection must never export. Metadata values are bounded, selectable, escaped text, without clickable external requests. Existing `lightcraft_meta::file_tag_rows`, `embedded` and EXIF readers provide fields; raw byte counts are supplementary.
- Read regular files through bounded descriptors; reject FIFO/device inputs without blocking. Hash source fixtures before/after. No output may replace a source, existing destination, symlink target or concurrently created destination. Use synced temporary output plus atomic no-clobber publication. Retry bounded suffixes **only** for collisions; propagate permission/disk errors.
- Cancellation prevents further files/publication after its defined checkpoint. Already published outputs remain listed; never imply batch rollback. Changing selection/options invalidates stale previews. Worker replies must be bound to the originating job/selection, and closing the workspace must not let a late reply alter a different session.
- Inspect-only previews and exports need the same pixel interpretation. Keep queue rows lightweight; drop large decoded/encoded buffers between files. Avoid thumbnails retaining entire source images.

### AVIF budget evidence

[Lightcraft AVIF decoding](../../../lightcraft/crates/codecs/src/avif_decode.rs) derives a picture-store allowance up to 4 GiB despite a 16 MP pixel limit. An additive bounded entry point is being implemented; default behavior for existing callers stays unchanged.

The shared [AVIF decoder](../../../framework/craft-libs/crates/image-codecs/src/codecs/avif_decode.rs) passes `max_alloc` into AV1 memory and shown-picture budgets before decode. The [AV1 decoder](../../../framework/craft-libs/crates/video/src/av1/decode/decoder.rs) checks the padded reference/current/in-flight picture store before allocation. This is meaningful protection, **not an aggregate RSS guarantee**: parse records retain a separate 1 GiB ceiling, and image canvases, transformed copies and Lightcraft floating-point buffers can coexist. Use a lower explicit AVIF pixel/buffer policy and serialize work. A tiny valid AVIF must pass with a reasonable limit and fail under a deliberately insufficient budget.

## Independent fixture and acceptance recipe

Keep generated fixtures below 8 MiB total; prefer a standard-library generator and ≤100 KiB of PNG/BMP synthetic inputs. Do not download sample photography or derive expected output from the implementation under test.

1. **Orientation:** six distinct cells `ABC / DEF`, 3×2 pixels, EXIF values 1–8. Expected layouts: `ABC/DEF`, `CBA/FED`, `FED/CBA`, `DEF/ABC`, `AD/BE/CF`, `DA/EB/FC`, `FC/EB/DA`, `CF/BE/AD`. Then apply one requested rotation or flip and check its separate composition. Saved outputs must not carry stale orientation.
2. **Alpha:** opaque red next to fully transparent blue; include intermediate alpha. Downsample/resize and check that visible edge color remains red, with no blue halo. Flatten over white and black with documented rounding; compare JPEG with a tolerance, not exact bytes. PNG/WebP lossless geometry checks use exact expected RGBA where no color conversion changes it.
3. **Metadata:** generated EXIF orientation, camera/artist, synthetic GPS 0,0, XMP and PNG comments. Inspector must expose actual values; removal must omit EXIF/XMP/text/location bytes and retain upright pixels. Do not confuse a zero coordinate with missing data.
4. **Geometry:** 3×2 and 2×5 sources; percent scaling and Fit/Exact results, center ratio crops with odd remainders, edge-touching crop, zero/oversized/out-of-bounds rejection. Compare BMP top-down and bottom-up fixtures with identical visual pixels.
5. **File jobs:** same basename in two directories, existing output, symlink output, destination appearing during publication, one corrupt middle input, cancellation before decode and before publish, permission failure, and changed selection during preview. Verify receipts, no partial staging files and unchanged source hashes.
6. **Codec pairs:** each pair ID needs its own successful source→target test and a wrong-source rejection. Use existing attributed tiny JPEG/WebP/AVIF fixtures or generated codec outputs with independent expected pixels; record provenance. Reject animated formats or clearly define frame behavior before any broader format claim.
7. **UI/package:** test actual 360×640/desktop dialogs at 125% in light/dark, transparent checkerboard, keyboard parameters, file order, errors, cancel, native Save/export and reopen. Inspect final bytes/pixels/tags independently. Source/core tests, GPU screenshots, native interaction and signed-DMG acceptance remain separate gates.

### Reproducible fixture generator

Run `python3 tests/image_tools_fixtures.py self-test`, then `python3 tests/image_tools_fixtures.py generate /absolute/fresh/directory --with-pillow`. The output directory must not exist. PNG/BMP/EXIF construction uses the standard library; the optional codecs use an already installed Pillow and fail explicitly if required encoders are missing. No installer or network operation is performed. Omitting `--with-pillow` explicitly records missing JPEG/WebP/AVIF cases.

On this Mac, four generator self-tests passed. `artifacts/image-tools-fixtures-02/manifest.json` records 21 fixtures totaling **3,518 payload bytes**, generated with installed Pillow 12.1.1. Its decoder independently confirmed all eight hand-derived orientation matrices, synthetic camera/GPS metadata and codec interior color samples. The manifest includes generator/file hashes, exact RGBA expectations and lossy tolerances. These checks validate fixture construction only; Polymath core/UI/export acceptance remains pending. The earlier `image-tools-fixtures-01` is a small prior construction receipt and has not been deleted.
