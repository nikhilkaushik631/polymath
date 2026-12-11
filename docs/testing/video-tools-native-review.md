# Video tools native screenshot review

Reviewed 11 December 2026. Seven actual-app screenshots from
`artifacts/media-tools-native/run-gimjgv70` were opened individually with the image
viewer. This receipt covers those pixels only; it does not independently rerun
the native workflows, inspect hidden controls or establish mouse/keyboard, picker,
scrolling, screen-reader or physical playback acceptance. Five form captures are
light-theme top-of-page states; the library has both light and dark captures.

## Assessment

The visible titles, source filename, primary labels and fixed save actions are
readable and aligned. The library presents distinct tool cards with icons, concise
descriptions, search and category controls in both themes. No horizontal overflow,
overlapping visible labels or detached action buttons appeared in these seven
states. This is a scoped usable-layout observation, **not a fully refined UI pass**.

## Remaining design work

- **Medium: form density and comparison visibility.** In all five forms, the
  single-file source card occupies roughly 520 of the 1,800 screenshot pixels.
  Settings and preview start around y=1,090. The original frame is visible, while
  the processed frame or contact-sheet preview is below the initial viewport.
  The source row, metadata and Open/Remove actions should form a compact source
  summary so the actual task controls and comparison get more of the first screen.
- **Medium: fixed footer versus working area.** The footer keeps Inspect and Save
  visible, but its buttons plus repeated preservation text use substantial height.
  The captured scroll boundary cuts through the next setting/preview row: the
  frame-time entry in Frames, size slider in Compress and output-preview headings
  cannot be fully assessed at this position. This is clipped scroll content, not
  evidence that those controls are absent or inaccessible; scrolling was not
  exercised by this review. Compacting the footer would improve working space.
- **Low: library density.** The dashboard heading, description, search and filters
  consume about half the initial screen before the first card row. The cards are
  well separated, but tighter vertical spacing would expose more of the 23 tasks.
- **Low: accent consistency.** The host Media tools mode uses blue while category
  selection, source selection and save actions use coral. These are distinguishable
  but visually inconsistent across the same workflow.

The thumbnail sheet form now explicitly says that its contact preview represents
the chosen frames across the source; its separate original preview time is labeled
clearly. The actual contact preview is below this capture, so its composition is
not claimed as visually verified here. Tiny red/blue source frames are intentional
synthetic test media, not damaged thumbnails.

## Individually viewed image ledger

Paths below are relative to the native run directory. All seven PNGs are
2880×1800. Hashes bind this review to the exact images that were opened.

| File | SHA-256 |
|---|---|
| `smoke/video-resize-native.png` | `f606fe850882c5134c253d4d99aafdd2abc4eadb765a4e01a0c9f494e917e43b` |
| `smoke/video-speed-native.png` | `42e2d44eff486e96b6ea58e240d670d0a0531a69ca5a5da8d46e4019dba29c5d` |
| `smoke/video-compress-native.png` | `3d1fbd802967ca94e100e52e3feb6cc462770346f40cceae78c63e2ade2963db` |
| `smoke/video-frames-native.png` | `9f7bd82e6787284bb96e747ab39cbaf47a490cd07ed102ef56bdff7fc849355e` |
| `smoke/video-thumbnails-native.png` | `eb23746e40e5189f21a1946ba1ecf2cdb40c62e5a5c245351050ebfa2a161a3c` |
| `media-library-light.png` | `9073e96f8259f32705de1f87640d28cd90ce83e40c9235e9c446f5a3b1551e72` |
| `media-library-dark.png` | `7f1ada1b04d9b46c7828ff1744a8d606a17bc070ecbcf66ebbd374634febcb76` |


## Additional parent review

The parent individually viewed Crop, Rotate and Converter. Their headings,
source identity, visible first settings and original previews are readable and
aligned, with a persistent export action. The same tall source panel pushes the
processed preview below the initial viewport. These three observations complete
review of all eight native tool captures plus the two library themes; they do
not claim full visual refinement or physical input/file-picker acceptance.

| File | SHA-256 |
| --- | --- |
| `smoke/video-crop-native.png` | `8ac8f638b7b9981b0f64acf863f55a7fd4b8c07e73799f77d91277b0548b9762` |
| `smoke/video-rotate-native.png` | `00cc2b062d7f2ad417653245f91ef652b1d2ea94c9adb929df56184f60e8d4f7` |
| `smoke/video-converter-native.png` | `60f3c24b6380cf1e0e70098e3750a9326007752551db1505006ac810511a393d` |
