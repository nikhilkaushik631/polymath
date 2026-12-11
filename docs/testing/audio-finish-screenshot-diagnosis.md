# Native screenshot focus diagnosis

Reviewed 11 December 2026. Existing signed binary only: `reader/target/debug/polymath`, SHA-256 `1145090b51aa49e0eb939e9e0442293bbc48e128bd3cbbc2dae4100012df235b`. No build, production edit, install, permission change, mouse/keyboard input or user file was involved. Sources were previously generated synthetic media. Both owned app process groups were stopped and private control endpoints removed.

## Finding

The available evidence supports **foreground/occlusion interference**, not a demonstrated Reader or Media renderer defect. A fresh Resize screen reproduced the bridge timeout before any Reader roundtrip. A separate guarded run kept the exact owned PID foreground and all four renderer screenshots succeeded in under 0.76 seconds. This does not establish that Reader caused earlier failures, nor does it substitute for the full native workflow suite.

## Evidence

`artifacts/media-tools-native/run-z7aco381` used owned PID 41678. Direct Resize, then WAV/PNG/MP4 Reader roundtrips each reached the bridge client's ten-second socket timeout while the app remained responsive. Native window capture succeeded in all four cases. The direct native image was individually viewed: the Media resize form, source card, options and fixed footer were visibly rendered, with no blocking overlay or blank application window.

A read-only foreground query during that run returned PID **45750**, identified by `ps` as Google Chrome, rather than owned PID 41678. Exact uninterrupted foreground state before each earlier screenshot was not sampled, so attribution is bounded. The existing native helper's checked-in source can activate an owned app if it is not frontmost; successful helper captures therefore are **not evidence that focus remained unchanged** during the preceding bridge attempt.

`artifacts/media-tools-native/focus-tl3bxl5e` used owned PID 41794. It activated that owned app once, then sampled the foreground PID immediately before and after each screenshot without reactivation. All samples were 41794:

| Stage | Bridge capture seconds |
|---|---:|
| Startup Video workspace | 0.703 |
| Empty Resize tool | 0.683 |
| Resize with synthetic source/probe | 0.709 |
| Resize after requesting thumbnail | 0.752 |

All four bridge images are 2880×1800. The thumbnail-stage capture was individually viewed: the form is correctly rendered in its processing state, disabled settings and Cancel task are visible. This capture is **not proof of a completed thumbnail preview**, since processing was still active at capture time. No Reader roundtrip was needed in this short guarded confirmation.

The first diagnostic folder recorded 1,315,408 bytes before its receipt, and the guarded folder recorded 2,946,463 bytes before its receipt. Combined retained diagnostics remain well below 32 MiB. Existing synthetic source files were only read; no new source fixtures were generated.

## Next validation boundary

Keep functional authenticated host checks separate from focus-sensitive screenshot checks. A visual lane should verify the owned PID immediately before capture and stop on focus loss rather than repeatedly taking focus. Full native acceptance and complete final-state visual review remain separate work for the parent runner.

## Bound artifacts

| File | SHA-256 |
|---|---|
| `artifacts/media-tools-native/run-z7aco381/diagnostic-report.json` | `458bfc7efaae5012a058a3183b8642ac21d4e5f5db57b2ee74404e9f9dbcdd21` |
| `artifacts/media-tools-native/run-z7aco381/direct-resize-native.png` | `8aa026d04aa16fa175fa1f6f5d13b3f4c8991b129e5256ae008fca2ee0efc419` |
| `artifacts/media-tools-native/focus-tl3bxl5e/report.json` | `08db0b1640842c1c86b0af9ccff30f1f56ba7e988d072e6c4f4c48862e4bf5d8` |
| `artifacts/media-tools-native/focus-tl3bxl5e/resize-thumbnail.png` | `6a38688be999848a02682fc86318f3cbf303ddad7c95724e175122f4a8190a3e` |
