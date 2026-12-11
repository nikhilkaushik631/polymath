# Media tools narrow layout review

## Scope and evidence

Reviewed all 40 `narrow-dark-*.png` images from `artifacts/media-tools-component/run-ew6m2b26/captures/`: opened all 37 changed/new images individually with `view_image` and reused three byte-identical images previously viewed in `run-tzo4e0jl`. These are actual GPU-rendered component captures at 360 × 640, dark theme and 125% app scale. They cover the library and all seven tools, including settings, saved-result/error states, expanded audio options, four waveforms, an inspector frame and two open dropdown menus.

Exact SHA-256 comparison confirmed reuse only for the library, Join audio options and Join audio result images. Every other final image was opened afresh. The ledger below records the method and current hash for every capture.

These captures seed synthetic UI state: frame/waveform data and report metadata are fixtures. This review assesses layout, not correctness of codec output, real waveform generation, file dialogs, live playback, mouse/keyboard interaction, host navigation or the packaged app. Independent decoded media tests and native checks cover separate acceptance lanes. Both format and track dropdowns are visually reviewed below; the component suite separately tests their bounds and Escape dismissal.

## Verdict: pass for the captured narrow states

All forms keep the fixed Inspect and Save actions inside the narrow viewport; settings and media details scroll beneath them. Source selections, section cards, error explanations and waveform selection handles are readable. No settings horizontally overflow in the reviewed states. Error cards explain recovery and source preservation without blocking the action row.

The initial findings are resolved:

- SVG task icons render correctly after the component fixture registered the same image loaders as the production host.
- Time labels now show `mm:ss`, consistent with the displayed values.
- Back navigation and titles occupy separate rows; the longer tool headings fit.
- Metadata rows and waveform helper text are more compact; track details are collapsed by default.
- Crossfade help appears only in Join audio.
- WAV result fixtures now show audio-only PCM metadata; mute results show video without an audio track. Inspector JSON correctly describes the inspected source rather than claiming the JSON is media.
- Coral source selections match the tool accent, and the production font is loaded in the fixture.
- Format and track dropdowns fit inside the narrow viewport, have readable choices, and do not cover the fixed export row.

## Nonblocking polish observations

- Source cards are now compact: one-file operations omit redundant Clear files and place Open source/Remove together. Longer forms still require scrolling, while export actions stay visible.
- Dropdown selected rows use the host blue selection color while source selections use coral. This is a minor visual-consistency caveat, not a legibility or geometry failure.
- The library's Inspect filter wraps onto a second row; it stays visible and separated from tool cards.
- Secondary captions remain small at this viewport; primary labels and action text are readable. This is visual inspection, not a quantitative contrast audit.
- A control partially clipped at a scroll viewport edge is expected in these intermediate scroll captures; it does not overlap the fixed action row. Native scrolling still requires its own acceptance check.

## Final image ledger

| Image | Review method | SHA-256 |
|---|---|---|
| `narrow-dark-audio-joiner-audio-options.png` | Identical hash reuse | `59c9c156586db29bd7965c18d8560b67ffea8b9f9df0661563a750ce964a5976` |
| `narrow-dark-audio-joiner-controls.png` | Opened final image | `898f876aa34721e3ff99826c0165e142dcccf22e7a32402a315d4d9576a842e8` |
| `narrow-dark-audio-joiner-error.png` | Opened final image | `7616589a3eb224b3ceb0ee89723f77727c770b4bbd7129597e17beadc704898d` |
| `narrow-dark-audio-joiner-result.png` | Identical hash reuse | `133f67b65d27c667001d3a8610ddd85a6159f727f8b0a37b5d68a7e9f5916b64` |
| `narrow-dark-audio-joiner-top.png` | Opened final image | `c1efc69ceeab74eac7f13e58c290f48649ac7a0627c833b2b6b93b4f1c37f53a` |
| `narrow-dark-audio-trimmer-audio-options.png` | Opened final image | `60e556f0f2156ebc8df1f35b57a8befd5aa1395551c25ea9983458f74079716a` |
| `narrow-dark-audio-trimmer-controls.png` | Opened final image | `14cdb64b2143156a7a4772ed395c86219c05a77ee074ad8a903245698493dc7f` |
| `narrow-dark-audio-trimmer-error.png` | Opened final image | `2d57f91e57a94b10718c11311df66703e4c1da602ea73fc0a561350cee0f02bc` |
| `narrow-dark-audio-trimmer-result.png` | Opened final image | `2eeed75da460c4671a51b25e7366fa68a020fbcb5ce9840a8ad491e195ee7623` |
| `narrow-dark-audio-trimmer-top.png` | Opened final image | `3cb0c37e8ebb232f019927ad5349359337986826147c3f6dceb4f7cc141914d3` |
| `narrow-dark-audio-trimmer-waveform.png` | Opened final image | `f2838328f08380477a58aa45fb2a0650a0e2edda2b91798bda9c4b0b726a5407` |
| `narrow-dark-audio-volume-audio-options.png` | Opened final image | `0296c47982db2d8264db9a2f2e10c30130a3b73af91e2bc8bf709b2c0beef9c7` |
| `narrow-dark-audio-volume-controls.png` | Opened final image | `95c810e1091dc44d780dcbede2b4df486daa28e380ff26827632a31acb23a8db` |
| `narrow-dark-audio-volume-error.png` | Opened final image | `cec36c62d1868659f7432b9fb1389f964eb9d78afef6bee9dc9d8a9a185f006d` |
| `narrow-dark-audio-volume-result.png` | Opened final image | `66a4a11142980f97f1af201b413561edb772bb7872e75117cc17d1664e79aab1` |
| `narrow-dark-audio-volume-top.png` | Opened final image | `fc8bd963e804464123971c820cd0288ef971ad656244f55d6e5bb06c93004a1c` |
| `narrow-dark-audio-volume-waveform.png` | Opened final image | `fb56cc415e4547c7bfcef276aa8f8159012ca6a7866a13ca11500d1a400a58ef` |
| `narrow-dark-extract-audio-audio-options.png` | Opened final image | `ba4191b4cf069d4bd7d264fe85571dddac5c2cec1ab4fb7f87eb68a98d647c07` |
| `narrow-dark-extract-audio-controls.png` | Opened final image | `68dca9b490a3ae08a680a450c916fb11a57804ba34ae5d4027d0a535ed34055e` |
| `narrow-dark-extract-audio-error.png` | Opened final image | `329b6a806e37a9fadf8e5ca59bf6ce48f86aee15747ab26ec4958390d4236143` |
| `narrow-dark-extract-audio-format-popup.png` | Opened final image | `2afb7c28b94afbc135ec071dee1fdfa9ac532201b0eedcc4199aae9ca5624324` |
| `narrow-dark-extract-audio-result.png` | Opened final image | `8b79a8ec7cb84a2a20ed1188af95e7338a3f5a7e904ee2f734e32a19decfc04a` |
| `narrow-dark-extract-audio-top.png` | Opened final image | `12135e82d45f24f9620de7a3ce9a59e92e89812f164dcf23d11e3c5be9548169` |
| `narrow-dark-extract-audio-track-popup.png` | Opened final image | `7c260ebf07fa47ddc14b17317b483ece146181c79c1c831e89c2b1e25fbf4d62` |
| `narrow-dark-extract-audio-waveform.png` | Opened final image | `f1a191411083ac6f3517a72b5c018bd01791f9e93c24cebeb749ee7ef3ad3134` |
| `narrow-dark-library.png` | Identical hash reuse | `ae48dfad9d608edbb9831c22d538a29a4275af5d5de0f82ca1d60d98410f768c` |
| `narrow-dark-mute-video-controls.png` | Opened final image | `531f5af0f07359e61cced144a20eb0fbfd9c10984370d6bb28db8dd42aff6816` |
| `narrow-dark-mute-video-error.png` | Opened final image | `bf9bd9d36b91eac5f0e72488ef417667bb3ae881cb5cb7e9e1be04c38c483778` |
| `narrow-dark-mute-video-result.png` | Opened final image | `590ce35a9bef653d0ac45fe1609d561267adfb51af058d737dbfcc6a0e050a5b` |
| `narrow-dark-mute-video-top.png` | Opened final image | `8af48b919584143ffe25418a8b723808b5e4744df083ad1b1008cbd97809f27a` |
| `narrow-dark-video-inspector-controls.png` | Opened final image | `d20c609f21cc788e9a2b2cdb7c4fdd6a931f17275406d0117e9074226ae7c552` |
| `narrow-dark-video-inspector-error.png` | Opened final image | `86246d2f505aa47ddb982383c9c475635b9a9e7ae377650dadde242eb2176615` |
| `narrow-dark-video-inspector-frame.png` | Opened final image | `d65634f3a45e3746145ab75cf0179e38ac3e951e1c2f091ca063a49deed86cab` |
| `narrow-dark-video-inspector-result.png` | Opened final image | `08687957b42c483edfe49b14f4b768e929fe88023c4ecd210f683c848ec467ab` |
| `narrow-dark-video-inspector-top.png` | Opened final image | `858630b25c3fddbd31c182134c17a47db0e4e9da4d87bf1d649bdcec4271ea57` |
| `narrow-dark-video-trim-controls.png` | Opened final image | `a26b43b0c08ca858b27301fd09714b28157a5029ea6bc69d93505f7b982c68aa` |
| `narrow-dark-video-trim-error.png` | Opened final image | `cd757eacd42c5b04926d8c575bc3fcea84917e6e57f7f572a927e33cf00946c2` |
| `narrow-dark-video-trim-result.png` | Opened final image | `6a7b9628c145c37b6ff90502a84423998e8f5295691e3710711a10b1e5bf3b45` |
| `narrow-dark-video-trim-top.png` | Opened final image | `df53b935a52104e999d3b6dd85b075ed66521f0c6f7ffd4b40b8567288a9d329` |
| `narrow-dark-video-trim-waveform.png` | Opened final image | `58fd1603ed7f19d1cdde9cf8936b940cce2f68701a0fbc134e9a90489aa41557` |
