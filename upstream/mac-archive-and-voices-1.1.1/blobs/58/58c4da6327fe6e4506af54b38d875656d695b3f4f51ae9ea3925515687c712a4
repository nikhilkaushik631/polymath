# Images font scope and native acceptance

Candidate source: **Polymath 1.0.3/build83, not yet delivered**. Source boundaries
and the scoped native glyph result below are separate evidence. The installed
1.0.2 app is unchanged.

## Baseline and target

LightCraft base `5973d956dfbb44ed96b83e53edcc04733f3f1ceb` already used an
optional `CRAFT_FONTS_DIR` build input and an embedded-only engine text renderer.
Target `8727e7f383e1c7ee51debc44be0cdf31654852b8` retains that contract and adds
on-demand native system-font fallback to its UI. The migration preserves these
applicable source changes; it does not add the optional font repository or claim
to resolve every baseline export limitation.

Paths below are relative to the reconstructed source workspace.

| Rendering path | Candidate source behavior | Acceptance boundary |
| --- | --- | --- |
| Images controls, translated labels and file names rendered by egui | `lightcraft/crates/ui-egui/src/app/frame.rs` installs `OnDemandFonts` with `SystemCandidates` for native, non-headless contexts. `polymath/Cargo.toml` also enables eframe `system_fonts`; native eframe installs an OS font provider by default. Workspace activation now uses the same native/headless installer as startup, restoring the Images on-demand loader after another editor replaces it. The craft loader also detects dropped registered faces. | Uses locally installed macOS CJK faces. Main4 post-switch filename captures passed direct Chinese/Japanese/Korean glyph review in both themes. Language preference labels, other strings/platforms and universal coverage remain unverified; generic Latin/Indic tests do not establish them. |
| Raster watermark previews and exported photos; Images slideshow text overlays | `lightcraft/crates/engine/src/text.rs` uses bundled Inter SemiBold plus `CRAFT_FONTS`. `export/watermark.rs` and `slide_overlay.rs` pass that embedded list directly; they do not consume egui/system-font providers. | The current generated `CRAFT_FONTS` list is empty. Unsupported CJK characters can draw missing-glyph boxes even when the corresponding UI text field displays real glyphs. This is a carried optional-build-input limitation. |
| Complex-script engine text | The engine explicitly documents no contextual shaping or bidi reordering for horizontal text, per-character Thai positioning, and exclusion of Arabic faces from this renderer. | Adding optional font bytes alone would not certify these scripts. No new shaping support is claimed. |

## Local font provenance and scope

Tracked LightCraft fonts are Inter Regular, Medium and SemiBold, attributed to
Rasmus Andersson / `rsms/inter` under SIL OFL 1.1 in
`lightcraft/assets/ATTRIBUTION.md` and `assets/fonts/OFL-Inter.txt`. The optional
craft-fonts attribution references commit
`b076417b5880bd4154bd22f00695b1d28c6bea83`; its CJK/font assets are not present in
this source bundle. The build script reads a local directory only. The migration
packaging does not supply `CRAFT_FONTS_DIR` or `CRAFT_FONTS_REQUIRED`.

Host Manrope and Literata assets do not feed the LightCraft engine renderer.
`polymath/src/home_fonts.rs` adds local Indic, mathematical and extended-Latin
fallbacks to egui, not a CJK engine font set. The reviewed Mac has installed
Hiragino Sans GB, STHeiti and Apple SD Gothic Neo faces; their presence is not a
portable bundle guarantee. System fonts are read locally, not copied into the
application. This review downloads no fonts and expands no dependency/source scope.

## Implemented activation fix and executed regression

The initial candidate rendered the CJK filename before switching, but native
review of `run-bp_7cqzi` found missing glyph boxes in both post-switch light/dark
tab and filmstrip captures. The host activation adapter called the embedded-only
font installer, unlike startup. It now calls `install_ui_fonts`, preserving the
existing native, headless and WASM branches.

`images-font-reactivation` passed its one exact headless regression in the
90.45-second guarded run recorded by `_review/engine-font-reactivation-2.receipt.json`.
The test replaces the context loader twice with another provider, activates
Images, and checks that missing CJK text consults Images' own candidate source
again. It uses no installed font files and does not certify rendered glyphs.
The first attempt failed compilation because the test named `fonts::Han` instead
of the defining `i18n::Han`; its log is retained, and no test ran in that attempt.
Per-case names and receipt/log hashes are in the
[engine acceptance receipt](../testing/full-upstream-engine-acceptance.json).
Native post-switch light/dark verification subsequently passed on main4, as
recorded below; this does not change the earlier failed captures.

## Focused native filename acceptance — passed on main4

The focused Images run `run-83qyadms` passed on development executable SHA-256
`921c01e780ef39fd18ba07932085d4c8df0257c017aaed3983a27a34243a048e`.
Root directly reviewed its two post-switch captures: Chinese, Japanese and
Korean glyphs are readable in the normally ellipsized tab and complete filmstrip
filename after Home → Reader → Images switching, with no missing-glyph boxes.
The route also passed light/dark scope readouts, fixed-frame crop movement,
undo/redo and original-PNG preservation assertions.

The [native acceptance receipt](../testing/full-upstream-native-acceptance.json)
records the report, build and `_review/native-main4-font-visual-review.json`
hashes, plus both screenshot hashes and the reviewer. This is a focused native
Images result using this Mac’s installed fonts, not a complete combined rerun,
physical-input test or signed-release acceptance. Earlier main3 glyph failures
remain recorded. No new font payload was bundled.

## Remaining glyph coverage and repeatable fixture

Use the candidate executable, isolated preferences/library and an owned neutral
PNG named `中文-日本語-한국어.png`. Keep the PNG source hash before/after. Do not
replace the installed app or open a personal photo library.

1. For additional, unverified preference-label coverage, open the PNG in
   **Images**, show its file-name label in the filmstrip/library,
   then open Images **Settings…** (`app.settings`). Inspect translated language
   names and the filename for real Chinese/Japanese/Korean glyphs at 125% in light
   and dark themes. Capture after fallback has settled, not just the first pass.
2. The filename-only version of this switching check passed on main4. When
   repeating or extending it, switch Images → Home → Reader → Images and record
   the candidate hash,
   OS/font availability, displayed strings and screenshots. Check that text has
   not become boxes and that the image/library selection is preserved.
3. Separately open the Images export dialog, choose a text watermark containing
   `中文 日本語 한국어`, and compare the text field with the raster preview. An
   optional export goes only to the owned fixture directory. Record this as the
   known embedded-font limitation if boxes appear; a readable input field is not
   evidence of readable exported text. Cancel and verify the source is untouched.

The engine test `slide_overlay::tests::cjk_text_uses_the_craft_fonts` returns early
without the optional fonts; watermark tests also skip font-dependent comparisons.
Those passing/skipped tests cannot substitute for either native UI glyph captures
or exported-glyph acceptance. The two filename captures have scoped native
review; raster watermark/export and translated preference-label checks remain
unperformed in this acceptance.
