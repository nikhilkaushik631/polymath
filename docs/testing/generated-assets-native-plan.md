# Generated image workspaces: prepared native checks

Status: **prepared only**. `tests/generated_assets_native.py --help` and Python AST checks are safe preparation; no native app, clipboard, picker, save, collision or decoding acceptance run has been performed by this preparation.

The harness requires a rebuilt, signed Mac candidate containing these three routes: `css-noise-generator`, `noise-texture-generator`, and `placeholder-image`. Run only after separate confirmation that the Mac is available. Use `--only css`, `background`, `placeholder`, or `collision` to keep each guarded run within five minutes and avoid repeating accepted scopes. `--only all` is available but shares the same total deadline; a timeout never counts as acceptance.

```sh
python3 tests/generated_assets_native.py --binary dist/Polymath.app/Contents/MacOS/Polymath --only placeholder
```

Resolve the actual candidate executable before running; the script verifies its code signature and records its SHA256. No build or download is performed.

## Scopes and independent expectations

| Scope | Actual native controls | Required evidence |
|---|---|---|
| CSS grain | Enter native image preview; edit `Base color`; expand `CSS source`; `Copy CSS` | Complete owned AX source is under16KiB and matches inspected byte length; color is `#123456`; decoded SVG has fixed seed0/stitching; RAM clipboard guard compares exact current source. |
| Background | Select Solid; edit32×16 and opaque `#123456`; `Save PNG` and `Save JPG` | Saved images independently reopened with Pillow,32×16; PNG RGB18/52/86 exact; JPEG each channel within3; alpha255. Save-panel cancellation first preserves metadata/draft and creates no file. |
| Placeholder | Edit32×16, one literal space, background`#1234`, Pattern None; choose PNG/JPG/WebP/SVG using Save format | PNG all pixels exact straight RGBA17/34/51/68. JPEG black matte RGB5/9/14 within3, alpha255. WebP RGB within5 and alpha68 exact. SVG namespace/dimensions and background RGB/opacity independently parsed. |
| Collision | Save PNG to one small, pre-created sentinel inside private exports; acknowledge only the recognized owned Replace dialog if AppKit shows it | Backend reports export error; sentinel bytes/hash unchanged. No arbitrary existing path can enter this branch. |

The exported SVG background is checked semantically, not by exact serialization. Output readback means opening the resulting file through independent Python decoders; it does **not** claim native Reader/Open-file acceptance. Raster fixtures use uniform backgrounds so glyph antialiasing and font availability cannot weaken alpha/color assertions. Background alpha composition is not conflated with the placeholder's exact straight-alpha contract.

## Guards and limits

- Reuses the existing foreground/PID/window and native Save-panel guards, one-time owned viewport setup, and RAM-only clipboard restoration. After initial activation, focus/ownership changes abort without bringing the app back to front.
- Initial empty route selection and bounded `assets` metadata inspection are the only API use beyond window setup. Later navigation, editor changes, native preview entry, Copy and Save are real controls. No generic API run, input injection or generated-result injection.
- Input labels and filenames come from current production controls: `Open image preview`, `Width (px)`, `Height (px)`, `Background`, `Text`, `None`, `Save format`, `Save image`, `Copy CSS`; generated files are `background-32x16.png` or `placeholder-32x16.<format>`.
- CSS source has no explicit AX source label in current code. The script requires one owned TextArea/TextField whose actual value starts with the known CSS declaration and includes SVG data; ambiguous/missing/truncated AX content stops safely. It never falls back to reading arbitrary clipboard data or OCR as expected source.
- Save paths stay in a private run folder. Standard `choose_path` verifies the exact default filename; it does not guess filename-field coordinates. Unknown alerts stop with bounded panel diagnostics.
- Maximum300seconds total,60seconds reserved for cleanup;3GiB free-space floor;64MiB artifacts; each tiny generated export at most2MiB. Candidate process, endpoint and clipboard guard are cleaned up only when owned.
- Real render/codec cancellation is not forced by timing a small image. This scope verifies Save-dialog cancellation; deterministic worker cancellation and large-codec limits remain separate tests.

A future receipt must identify attempted scopes, exact candidate hash, passed checks, failures and retained limitations. Do not mark native verification complete from this plan, AST/help checks, GPU screenshots or API-only runtime tests.
