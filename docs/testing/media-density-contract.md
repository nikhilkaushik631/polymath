# Media tools density contract

## Evidence and cause

Read-only review, 11 December 2026, after `4f607d4`. Individually inspected the
two native library screenshots and all eight native Video forms listed below.
The native captures expose an inherited-spacing problem that default-egui
component renders understated. They are baseline evidence, not acceptance of
the proposed changes.

`src/main.rs` sets item spacing to `(10,10)` and button padding to `(12,8)`.
`media_tools_presentation.rs::show` inherits both and sets every control to
44 points. `sources_ui` then stacks a full-width 44-point filename button,
metadata and another 44-point action row for each source; its 14-point panel
padding and additional gaps compound the height. The entire source panel
precedes both Settings and Frame preview. In the native form captures, the
source panel spans approximately pixels 510–1034 and Settings begins at 1090
of 1800; most result previews start below the initial viewport. Library search,
filters and category headings likewise stack inherited gaps with explicit
8–18-point additions. Host mode buttons add another separate navigation row.

## Original Polymath targets

- Preserve 125% scale, existing fonts, neutral light/dark surfaces and coral
  Video emphasis. Scope spacing changes to Media; do not shrink the global UI.
- Use **36-point desktop controls** (45 display pixels at 125%), **44-point
  narrow controls**, approximately `(8,6)` item spacing, and 10–12-point panel
  padding/section gaps. These are local layout targets, not media-engine limits.
- Keep file identity, metadata and relevant actions in a compact source row;
  wrap long filenames/actions at narrow widths. Avoid a full-width decorative
  filename button followed by a separate toolbar when a row can do both.
- Single-source tasks emphasize the active file. Additional loaded sources
  remain selectable; do not discard or hide the queue to save space. Joins keep
  a visibly ordered queue with explicit Move up/Move down controls.
- Let title/search/filter controls share desktop rows where they fit. Keep
  narrow rows wrapped, labeled, keyboard reachable and vertically scrollable.
- Keep source/result previews individually labeled, proportionate and bounded.
  Empty space must not be removed by hiding necessary options or stale-state
  messages. Retain one visible fixed save/cancel footer with accurate task labels.

The six-skill native review applies hierarchy (`frontend-design`), usable target
sizes/contrast (`ui-ux-pro-max`), semantic layout (`taste-design`), deliberate
product density (`design-taste-frontend`), workflow clarity (`impeccable`) and
consistent component states (`shadcn`). Existing DESIGN.md and egui conventions
take precedence over website layouts, font swaps or React-specific instructions.

## Behavior that must survive

Keep existing handlers and guards rather than implementing parallel state:

1. A non-join source change updates `active`, resets `range_touched` and
   `stream_index`, recalculates the source duration and invalidates the result.
2. Join ordering is export ordering; numbered labels, endpoint-disabled reorder
   actions and selected-source tracking survive moves. Remove and Clear remain
   discoverable and respect busy state. Join saving requires at least two files.
3. Original previews require matching source paths; Result additionally requires
   the current `video_key`. Edits clear Result while a matching Original may stay.
   Many/Sheet original preview time must not imply changing export sampling.
4. `is_busy` includes processing and playback. Add/select/remove/clear/reorder,
   options and tool browsing remain guarded; Cancel/Stop stays reachable.
   Switching host modes keeps timeline/tool drafts separate and stops hidden
   playback. Do not reset or mutate the timeline to improve Media spacing.

## Acceptance scope and ownership

Root owns host modebar; UI agent owns Media presentation; QA owns regressions.
Compare fresh native captures at the same window size/125% scale with this
baseline. Settings and useful previews should move substantially upward while
retaining source identity, readable labels and fixed actions. No horizontal
clipping or popup/footer overlap at narrow width; checkbox boundaries retain
at least 3:1 contrast. Check both themes and scrolling independently.

Component fixtures must inject real host spacing `(10,10)` and padding `(12,8)`
before rendering, so the local override is tested. Cover multi-source selection,
join reorder/endpoints, busy guards and preview invalidation. Keep prior 304-state
coverage plus focused density states; passing screenshots alone cannot prove
mouse/keyboard operation, codec correctness or packaged delivery. No tests,
media commands, builds or application-source edits were performed for this review.

## Baseline image ledger

Paths are relative to `artifacts/media-tools-native/run-gimjgv70`.

| Individually inspected image | SHA-256 |
| --- | --- |
| `media-library-dark.png` | `7f1ada1b04d9b46c7828ff1744a8d606a17bc070ecbcf66ebbd374634febcb76` |
| `media-library-light.png` | `9073e96f8259f32705de1f87640d28cd90ce83e40c9235e9c446f5a3b1551e72` |
| `smoke/video-compress-native.png` | `3d1fbd802967ca94e100e52e3feb6cc462770346f40cceae78c63e2ade2963db` |
| `smoke/video-converter-native.png` | `60f3c24b6380cf1e0e70098e3750a9326007752551db1505006ac810511a393d` |
| `smoke/video-crop-native.png` | `8ac8f638b7b9981b0f64acf863f55a7fd4b8c07e73799f77d91277b0548b9762` |
| `smoke/video-frames-native.png` | `9f7bd82e6787284bb96e747ab39cbaf47a490cd07ed102ef56bdff7fc849355e` |
| `smoke/video-resize-native.png` | `f606fe850882c5134c253d4d99aafdd2abc4eadb765a4e01a0c9f494e917e43b` |
| `smoke/video-rotate-native.png` | `00cc2b062d7f2ad417653245f91ef652b1d2ea94c9adb929df56184f60e8d4f7` |
| `smoke/video-speed-native.png` | `42e2d44eff486e96b6ea58e240d670d0a0531a69ca5a5da8d46e4019dba29c5d` |
| `smoke/video-thumbnails-native.png` | `eb23746e40e5189f21a1946ba1ecf2cdb40c62e5a5c245351050ebfa2a161a3c` |
