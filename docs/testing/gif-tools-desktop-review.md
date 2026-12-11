# GIF tools final desktop visual review

## Final verdict and exact scope

**Desktop component review passed with the documented refinement limits.** Final evidence: `artifacts/gif-component/run-kij8r1lv`, desktop light, 1100 × 780 at 125% UI scale. All **243 desktop captures** across 36 Media tasks and the library are covered: **12 changed/new images individually opened with `view_image`**, **212 exact SHA-256 matches** reused from the complete audio-finishing desktop review, and **19 exact SHA-256 matches** reused from the focused Animation review retained below. The changed set comprises the library, seven Animation preview/result states and four new manual-size/color/end-time states. No nonidentical image was accepted by resemblance or inferred from another viewport.

The updated library states 36 local tasks and exposes a distinct Animation filter. Its visible cards, labels and icon treatments align and remain readable. Animation preview controls now use a separate scrubber/numeric row in this desktop card width; Play, current frame and the preview image stay inside the card. The four added states show manual canvas width/height, a bounded background-color popover with Done, explicit video end time and explicit output width. Their labels, values and fixed export actions remain readable and reachable. No new blocking overflow, clipping of active controls, missing glyph or obscured primary action was found in the reviewed states.

The earlier **maker queue density**, blue-versus-coral selection inconsistency, small explanatory text and tall metadata cards remain follow-ups. Scrolling is still necessary for some options and saved-result details. The new custom canvas controls add further height; this review does not call the UI fully refined. The color picker is bounded, though tall and visually heavier than the surrounding form. The focused review's previously uncaptured manual-size/color states are now covered; its synthetic PNG metadata and small 48 × 32 preview limitations remain.

This receipt validates component presentation only. The narrow/dark profile, actual host workflows, native file dialogs, physical keyboard/trackpad operation, screen readers, animation cadence, APK and packaged DMG are outside this visual receipt. Processing correctness is separate oracle evidence. The parent run report records `passed_pending_visual_review`; this reviewer ran no tests, codecs, app or build.

## Evidence binding

- Final component report SHA-256: `3a95297263788bfd7da82e4e62da30842249501dd8392bba6bb97cb4c21a332d`.
- Baseline review: `docs/testing/audio-finish-desktop-review.md`, SHA-256 `fad356aa1aa73fab3d30dcb196bb966d556722c8a097067112ebd32413836364`.
- Focused review before this update: SHA-256 `06536b586602f5591ff56508e2460087dce7058e19d85b707c57474e1d7837a2`; its original observations and 26-image ledger are retained below.

### Final source hashes from the component report

| Source | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `01ee2fa848f29a9f5d91e4ed296b96fc762b6e6b9c94a3228e875eba81d6d6cc` |
| `tests/media_tools_component.py` | `85f395e8a6e8ef12623f638e1bae5b346194bf47f7d8c0b59e3df0cd6ebcf7c9` |
| `tests/media_tools_smoke.py` | `27bb33f06ca65a6bbab9a7cb3e98390df4347cd277ab7c49f638d375095c89b2` |
| `tests/media_audio_oracle.py` | `05a8657cc64d221f51d8ae42d089a2cf2acef3bca3598df0ece73b1395d1b122` |
| `tests/media_video_oracle.py` | `39dfdaf5dc52524467f32f55b70152961f5a08a7a9f986b3df7238d7a8bab278` |
| `tests/media_audio_lab_oracle.py` | `5b12a33f4d02a73afd621a262caf1f21bba846b77804e51f0f71036b80809897` |
| `tests/media_audio_finish_oracle.py` | `41540e7cac787b9e3a8dcf454b76922386a9fc2e300a146ad4276ce41da9e318` |
| `tests/media_gif_oracle.py` | `f1a6958a7fb8091774a8c03643d545ab8e9006bc8b9b25e0a393d55533041480` |
| `tests/image_tools_component.py` | `bfce5ca892900167775ac85c979d48788c0c00a77ccedd6ea9e913470928710a` |
| `src/external_tools.rs` | `393ce8113df219b072db33bb18280db8757a3efc291545fd3c3c61717e735891` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/workspace.rs` | `da9c7a826a6281cbfe63724637e3b5e5894fe39ea440d900680f77a232daf715` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/icon_data.rs` | `408b77f2522660b510802c3bd3825dd0a00b2803c827f18e8bf80ffa0b97b75b` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `Cargo.toml` | `eeac1abc9d63d5d38dc55652bbb225af522bca66fa3a93e8dfd7592526ed538b` |
| `Cargo.lock` | `e01e64189bad78694504e154d0e8cb8760d3178cd5fd9bc63772588825642963` |
| `src/media_tools.rs` | `fd247b8bf1ceaa467e4b173d333159d226b67b247cfce05ff7890f6a5ac6a11d` |
| `src/media_tools_animation.rs` | `92eb9ca89f02eef1015c56cf3e5e8c2d247245998b5289e6aea7397aa525cf6e` |
| `src/media_tools_animation_tests.rs` | `9aaa5bc7c99e6fe3a585cb061946c502e564835092e78a9a00da581d5ce3f186` |
| `src/media_tools_audio_finish_tests.rs` | `607f2c3abcccdf30164ee8cb7e24f380f08187ada34ce7aa45d0623c0fac907f` |
| `src/media_tools_audio_lab.rs` | `e5c74397c4a1a719c41a381335033ac0882a88343cd4d1167ffd9e57b82a17ab` |
| `src/media_tools_audio_lab_tests.rs` | `164841b4096359aec30ae9ebfde08bfb2154add42739731f9e0dab74d05fe0a0` |
| `src/media_tools_config.rs` | `7c4226a988b8f106796aa8ce1b59830b4a121e8bb5407361e9a0ef794cb7b064` |
| `src/media_tools_core.rs` | `d743890bc1783897c1030af71e332f72e0b504ca5c385552481a5c4b68a0e7cf` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `c89fee74e035e8734bd8cb98e4dd9263fd64c715f6f33390f98bf879e3971e02` |
| `src/media_tools_presentation.rs` | `7bc24ddd96b98b8fa146538fea073e231f0fcc016d395e0cd9a7c7a82677cba9` |
| `src/media_tools_tests.rs` | `7ff292ece91dd0c2f24591b974a2be22d38dff788dc91a97986700e141fd43d7` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/analysis.rs` | `fb976ff1b6b6c3db45636234128bff27cd51b10aa91c99a8a048324062835437` |
| `src/media_tools_core/animation.rs` | `1116b4d79ebe8fbc34d637759813848610f7251b5047d40a7b4e56271da7fa2d` |
| `src/media_tools_core/animation_gif.rs` | `d27ba03ee89c6be8c7d46a0a24a0031cba3f7c116d31a6f1eec32e83f7f372b2` |
| `src/media_tools_core/animation_images.rs` | `80af86fe3f4d112ebead302af6b6f716f58918fde9cf78f84e206e0a50a06ea6` |
| `src/media_tools_core/animation_video.rs` | `b14f2ee6f60c4946ac8709291eea2d5e39f45f6ac5404a058697fc805ba1d204` |
| `src/media_tools_core/finish.rs` | `4669755540040d8b0fbcace9548974390c14c9c7b3e8afab3f22c2442598d987` |
| `src/media_tools_core/generate.rs` | `9b3b6ad644e4521d6399128b63aceadfaefc3c1723478c719d866fa3b35b70d7` |
| `src/media_tools_core/noise.rs` | `c28248e15bfe6582e947adbd77b16f3c65d390150732e930b528f51c63e403b6` |
| `src/media_tools_core/process.rs` | `d527517467619267f923cc9c4f38062ad32b29dddaa2ac2343762213b6cfbf30` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `543bf752b1048f06dbec11d61401ff9cb3d54d2bb34fcc6d75ecca4e0f915dd3` |
| `../framework/craft-libs/Cargo.toml` | `d392efdc3ba12ebd7507762cd83b61ecf3e2b2cb27a4d388304df247c7f9f58e` |
| `../framework/craft-libs/crates/gif/Cargo.toml` | `584b53ffea14b956d7cca024c0ea99f48368495adf227a8cf6e7289223ca5fc2` |
| `../framework/craft-libs/crates/gif/src/frames.rs` | `539e0c1870ff1e98d3f7fb8f802fb42644d342ba61ed41b5294b8c6572284adb` |
| `../framework/craft-libs/crates/gif/src/lib.rs` | `1f90ba194cb82d7252e433d887b7fee091dfd1bb2396c4c225ac10fc51d23abb` |
| `../framework/craft-libs/crates/gif/src/tests.rs` | `9e3388e00271881498a48bae70e5de8497dcc247ab5b4c33426d2bd8d45dc4ea` |
| `../framework/craft-libs/crates/gif/src/write.rs` | `5bd85b7d3118945d792b3879e2ccc9420dbcb78c1dd6025dd004e6f73ee352a2` |

### Final desktop image ledger

Paths are relative to `artifacts/gif-component/run-kij8r1lv`. Exact matches inherit only the prior actual image review, not functional acceptance.

| Capture | SHA-256 | Review provenance |
|---|---|---|
| `captures/desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-library.png` | `c7796df55e6fcc42003c6fababf857d59897fde522fdabac4b9898fc645f985e` | Individually opened final image |
| `captures/desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact audio-finish 86r8smo4 |
| `captures/desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-axis-popup.png` | `f5f100cf7781b45b18db3e73caab1e76468bf4ea2b5505a6326256d5e880ffb0` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-busy.png` | `b3fa6b9c7edf9035c728147cbfdd128e1637bc3782f97788767417db935fdc4e` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-controls.png` | `d8866543b081ee6ede14e31ec4c4902ba9425733566df19d065d576dba374ea6` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-error.png` | `28232012c1fe06437311b2c9dfca90e3210b5a9f18ee2472981d394197e92ed9` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-quality-popup.png` | `50659c0697e0bbd0550efea209184185d9e555077a3e63804b8caa0120328df6` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-result.png` | `fa15564390704fe80457efd3d61e08cd9acbe226f6f7eb1f56cccfb0d3ef215f` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-audio-spectrogram-top.png` | `90f475f786217fc20469e5f6f9f6e081faf4a3c28b41365223f3d3a025c9f66d` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-binaural-beats-busy.png` | `b8c6be9fa6a8224b3ab11b037fe3610223c535c8f173ffbd2a15e0349dfcd454` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-binaural-beats-controls.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-binaural-beats-error.png` | `5bc515567fdc47d65f1e156fb51a4cf7ff23e43a8a8a1d3f6d45092f1aacb954` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-binaural-beats-result.png` | `43b4e3f31ee4041be0c4221665910c8596fb49bcf8ad3fc1db5b0875134f50ee` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-binaural-beats-top.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-dtmf-generator-busy.png` | `39779c7c4317183f25395e3a7e87b4225d339d23ba745154790c14c4fe08049c` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-dtmf-generator-controls.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-dtmf-generator-error.png` | `1e9289db07c5f2e38e4a28ff9f7aacee9bbdb8bfe50e72931ca0d54adc4ba7c4` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-dtmf-generator-result.png` | `5da7919250b7753dc158496031261a3ab1a7b5d707d13195c6027700c45ce617` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-dtmf-generator-top.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-frequency-sweep-busy.png` | `c096faeba2117a88c9434e67d73441283160433ef2b2e0ab34dee5d165acec6c` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-frequency-sweep-controls.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-frequency-sweep-error.png` | `4b3537d8c89db8ae388444ff469c6f6814ff693765590f23a8e56c3283c4608e` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-frequency-sweep-result.png` | `ed1239e05a8bbd54183b12d604b77e06fc2224bef1fbcbdd9507256f8e4b0423` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-frequency-sweep-top.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-busy.png` | `b703df95c51a00973cc4be090023d638890fee118170be7737505b4ae91f96e3` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-controls.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-error.png` | `dd6079ae89fd8d38e46bebbe545cb126ec5eaea6c957a3c2adccbd69bc13d49b` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-meter-popup.png` | `ad0578ac8f7f5816d38ef4aba55c00982504e3e7f586fd386b69954700e77404` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-result.png` | `11f605c7395011d33a4b30a7abbfea1d81f68ef9016de9316950667b0de51b62` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-metronome-top.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-busy.png` | `85647b7828f3c79cb91f92f2ca5e4c0bc7b457485ca9a43b749b4823153e8775` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-controls.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-error.png` | `eec85193778be2846fdccd810f3c7b21cb0fbac62b7131d47c7e8b0184f3b7c4` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-precision-popup.png` | `18dd5e8854eb91fc8af84ffb8dc6429e9914491b8cb915198b6198f0091ff873` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-result.png` | `ad8090d1155fb6b84f76770c8259c3a2e1bbc020b85d52216bba742c2c62bd52` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-normalize-audio-top.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-busy.png` | `f1257242893ab2f0628533ac65f9612a778f1373dca84c55aafe5d82cb4dc4fc` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-controls.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-error.png` | `b97dbffbfd6143cecad1a3a1da8ce820398efdca979010ff17d1886b66bc60ef` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-result.png` | `e572b987fdb281294e238421dccaf819ddcc1d7d79dcf119e63a72b6cf0f3cfd` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-top.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact audio-finish 86r8smo4 |
| `audio-lab-captures/desktop-light-tone-generator-waveform-popup.png` | `c60089f11fa74728b65abf7e368e73e07e2c3ddd4326e8a4d8813d63a9af2ea3` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-busy.png` | `027362bab56e57703fc1e617fd8c09c23c119a13645b5fc4bfe3fafb7670169f` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-color-popup.png` | `4333121fb4b9603ba15fb9d879b93ca4389eb83c87e20e1909eea46c7c1dd807` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-controls.png` | `98601afddd939da5da1708370b25e586e662a4f70ad5c0070ea6e7decf1744f6` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-error.png` | `2d5ee7e86134dcf0230fb9b5ce61a3823a2b0ebc58291da099ececd9a6bc9f09` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-result.png` | `1b33d0be863d87925acfa345ffbe600f6a87165d8e90e79c06f28e9b5e2a4ef4` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-noise-generator-top.png` | `536299914247caa22490a8cfb96b25e73dc79a545733748c1eada344f5827fd6` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-busy.png` | `f8ed2a5de07b6acbd3a6d7ed65e3b989987b6ea01eda9cbb9e313b3ee24aad6f` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-controls.png` | `cc5dfd242223dc4713a30d1b5deaef85da5d2cd33f915de49bc042ada60f1bc2` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-error.png` | `55b4f0822598e0eb9d8e2f6d0f55e20ddc12f3bf0633ba4dc02a92301171d102` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-precision-popup.png` | `66f1d55a95426856b6ea41f5139f6eaae8a78c38b3b84ee748cecd484d7cda6f` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-result.png` | `93991166ea49f91a795c7d15f9820cd39e224efa9416bda5bedc0122fc3465fb` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-silence-settings.png` | `2654bf3587424610829074d386db65c178842b4c2bc9191b09108121d6eb9e08` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-remove-silence-top.png` | `abe0dc57110b14d0f3713be200ac7db5583bee0aefe6f13f4aa608b0b1dbecc6` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-busy.png` | `e239acea71e63f86dbc116d826e086d7f7add3155e22a3ebff7fc1ab7970a9fd` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-controls.png` | `f211595ff9f40dd896c88c222b2dcdf96a0651ce2995b326f2a59de8c9978c5b` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-error.png` | `63119bdb37b1045205b9b38410f1011c0f26c1c0bddb9c0ca8e5be7ea29a1f09` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-precision-popup.png` | `e5587e7736244571e2bb31ba9fe7a1d96fc740c80ac5a1885cb2cd8a3703bf78` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-result.png` | `11cee8e948d01d4c6651819d4911fe1dc20a66f6bf25939423a792d9746b28da` | Exact audio-finish 86r8smo4 |
| `audio-finish-captures/desktop-light-reverse-audio-top.png` | `f211595ff9f40dd896c88c222b2dcdf96a0651ce2995b326f2a59de8c9978c5b` | Exact audio-finish 86r8smo4 |
| `animation-captures/desktop-light-gif-frames-all-zip.png` | `1066ecb195cdf8c9568850796056dca8ab967ab851ce3482f0857e1dd84ccfa1` | Individually opened final image |
| `animation-captures/desktop-light-gif-frames-busy.png` | `48decb0547018fa21e4c99c34875d00e5aa874723b6ce7d07df816a8329b2fd8` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-frames-controls.png` | `b1fd69e88029e67bc15a1ce064a782899672e7ea7ebfc8ee8c686f7484dfcf59` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-frames-error.png` | `c57b6c971a66b5d19c7ec3068ba3e8c9f4811b0208d5ae90fe3bbcea4bc2b30e` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-frames-mode-popup.png` | `178dc86f52d42900bf8c250cdb7ed649c7be7947dc219403f24862721de900a7` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-frames-preview.png` | `1269b3b199530fd570c6f7710daca2d8fe017d9af453f08a05b59b4341e90920` | Individually opened final image |
| `animation-captures/desktop-light-gif-frames-result.png` | `9bae18d56332cccb7c4263a40232c3bff6513aee1987d8a7bf23c37930711362` | Individually opened final image |
| `animation-captures/desktop-light-gif-frames-top.png` | `b1fd69e88029e67bc15a1ce064a782899672e7ea7ebfc8ee8c686f7484dfcf59` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-background-popup.png` | `7ca9b4c669dcd28a194d6f4509547c69e3dcafedb3c85a037f75aac9083407b4` | Individually opened final image |
| `animation-captures/desktop-light-gif-maker-media-busy.png` | `7e29ecdb258ea0df581678a9f7419b698d085caf5e55d7a608f027e1f7098c82` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-controls.png` | `3655947c63d36828b13e388b6b44c7846354159384dc2d29b78ce621e46b26a5` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-empty.png` | `bac0135cf74b963d1821d7e2105c884daff0861b56ae25d226be9396590bbccf` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-error.png` | `e422385f003bf31948ed2651bbfc3fbb2a9e3f5f371f6d902a8bd3bf59244787` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-loop-popup.png` | `86cce9ef5fe75ee6b7d409b24f234f46ed1c582757c4a7fa8b518ce3c24f0f9c` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-manual-canvas.png` | `78c66f3049f46a87ed83aa50ed6fd2c89e291c1af77303c2f5bbc80ef8d19c21` | Individually opened final image |
| `animation-captures/desktop-light-gif-maker-media-placement-popup.png` | `0b4001b89108b1b4bace5898ba171f7a228b5f5e116b36cd6d2b746b105f5964` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-preview.png` | `ba2bcc8aff27d4a1f165e740860fa54e67fa0168bec286e1f998086e28c215a2` | Individually opened final image |
| `animation-captures/desktop-light-gif-maker-media-quality-popup.png` | `1da0c4ed54fffc566ee618639d0e4acb1869dea07efc2b5b8d5bf5be52a6e9bb` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-gif-maker-media-result.png` | `565fdc64a25d3eedc659c02b3b9e75d64922eee16195e6ebb3b6b98d216bf5e5` | Individually opened final image |
| `animation-captures/desktop-light-gif-maker-media-top.png` | `d84080e2bc9f93f5d125056a2bbfa1bb865a85d8ea38f095cb89becd27f64509` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-busy.png` | `a51abf55bc50619196c8274bb747228e2788c9ac8b1654123ea477059bd8075b` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-controls.png` | `096e483009de2df969677465c1f0dbc482f1accd100b53a1a668bb64f5da30d1` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-error.png` | `75069e2fc590721dfdbd085cf9ee20e6e40657d77db9bc9269c40765a8fce2f7` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-explicit-end.png` | `ed8ada4b74474b616b2eeb31cac0232123d572bf19aefa54a3109eec8a40518a` | Individually opened final image |
| `animation-captures/desktop-light-video-to-gif-explicit-width.png` | `829e9ba9a930651dc4f90529b03c1a41367c9c4d91abca646c67e5a66857c4af` | Individually opened final image |
| `animation-captures/desktop-light-video-to-gif-loop-popup.png` | `4309a69cb57dc2ec62d01a6f641443427b51a0ff294443f2869b1cd9a5d62668` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-preview.png` | `4bc516e05f99c4f3efc8eab5e400175e8a000c2463f4e1eb873647c3644f2fda` | Individually opened final image |
| `animation-captures/desktop-light-video-to-gif-quality-popup.png` | `da68bfb5cf5f819b2cb19b16957206db963fdb7dd8b5122436cf7b7ba70abe45` | Exact focused 8ffoo4de |
| `animation-captures/desktop-light-video-to-gif-result.png` | `a09d3dd03a22502d30ca3a66d504e83ae193c3aed0c315cecd4ee8d69b3abe7e` | Individually opened final image |
| `animation-captures/desktop-light-video-to-gif-top.png` | `7f46e29320f7cb5708e11241a4aee6b55db4f66a74658ae763624fce3a8b9f00` | Exact focused 8ffoo4de |

---

## Historical focused review (before final preview-layout fix)

# GIF tools desktop visual review

Review date: 2026-12-11. Capture run: `artifacts/gif-focused/run-8ffoo4de/animation-captures`.

## Scope and verdict

All **26 desktop-light images were opened individually with `view_image`**. No montage or inferred visual pass was used. The component fixture renders the three new Animation forms at 125% scale with the host spacing: Extract GIF frames, Create an animated GIF, and Video to GIF. This review covers populated forms, controls, prepared previews, seeded results, errors, busy states, six open menus, an empty image queue and all-frames ZIP mode. It found **no blocking layout or legibility defect within these captured states**, with the density and consistency follow-ups below. This is a bounded component review, not a claim that the overall app UI is fully refined.

The focused run has no legacy captures. Changes to the prior desktop states from `artifacts/audio-finish-component/run-86r8smo4` have **not** been assessed in this receipt yet. Actual host screenshots and native workflows also remain separate evidence.

## Observations

- Settings and preview cards align in two columns. Main labels, numeric values and selected options remain readable; open menus remain within the viewport. Selected-frame and all-frames modes clearly change the fixed action to Save frame or Save frames ZIP.
- Prepared previews expose an explicit Play action, frame scrubber, current frame and stored timing. The extraction preview distinguishes short-delay display holds and preview repetition from saved timing/loop metadata. A still screenshot cannot verify animation cadence or playback behavior.
- The busy states visibly disable editing and queue actions while keeping Cancel task reachable. Error messages identify the occupied destination and the preservation of source files. The fixed Save action remains available in the scrolled control and result states.
- Fit versus Fill, Forever versus Once, and palette quality menus display distinct options without clipped text. Loop menus overlap part of the underlying footer Inspect action while open, but Save remains uncovered and all menu choices fit. Keyboard dismissal is covered by component tests, not inferred from these pictures.

## Remaining refinement and fixture limits

1. **Queue density:** the maker's three-entry source queue occupies roughly 340 display pixels. Delay, loop and quality require scrolling even on the desktop fixture. The third entry's action row is below the queue viewport initially. Controls are reachable in the captured scrolled states, but a more compact queue or clearer scroll affordance would improve scanning.
2. **Selection consistency:** open menus use a bright blue selected row while the workspace uses muted coral for selection and primary actions. This is readable but not a unified visual treatment.
3. **Information density:** metadata and explanatory text produce tall result cards and several small-text lines. The controls/result views remain readable, but the initial view does not expose every option at once. Some captures intentionally scroll headings or source rows off the top; those cut edges are scroll clipping, not overlapping content.
4. **Synthetic preview and metadata:** previews are deliberately tiny 48 × 32 solid-color textures, so they do not demonstrate larger photographic preview quality. The selected-PNG result fixture also contains synthetic duration and bit-rate metadata; this capture must not be cited as validation of real PNG metadata accuracy. Exported pixels, timing, ICC/EXIF handling and GIF composition belong to the independent numerical oracle.
5. This set does not capture custom manual canvas dimensions or the background color swatch popup. Configuration/event tests cover some behavior separately; there is no visual claim for unpictured states. No screen-reader, physical display, Android, packaged DMG or native file-picker review is implied.

## Exact viewed image ledger

Every entry below was individually opened in this review; no prior-image hash reuse was used.

| Filename | SHA-256 |
|---|---|
| `desktop-light-gif-frames-all-zip.png` | `87b0a4cde0023de83827a47903f3158e40c63e3c3d547d3bd4ab4552a8ccc154` |
| `desktop-light-gif-frames-busy.png` | `48decb0547018fa21e4c99c34875d00e5aa874723b6ce7d07df816a8329b2fd8` |
| `desktop-light-gif-frames-controls.png` | `b1fd69e88029e67bc15a1ce064a782899672e7ea7ebfc8ee8c686f7484dfcf59` |
| `desktop-light-gif-frames-error.png` | `c57b6c971a66b5d19c7ec3068ba3e8c9f4811b0208d5ae90fe3bbcea4bc2b30e` |
| `desktop-light-gif-frames-mode-popup.png` | `178dc86f52d42900bf8c250cdb7ed649c7be7947dc219403f24862721de900a7` |
| `desktop-light-gif-frames-preview.png` | `c6235ffc14ad070c35b5eea50ac53925cf346dc7ed9e1fd2f105d05ae9c152f1` |
| `desktop-light-gif-frames-result.png` | `c03fbd8bf02b8109bb4a56b0199a93948f2275efde4eafccdcf2a3fd0132a163` |
| `desktop-light-gif-frames-top.png` | `b1fd69e88029e67bc15a1ce064a782899672e7ea7ebfc8ee8c686f7484dfcf59` |
| `desktop-light-gif-maker-media-busy.png` | `7e29ecdb258ea0df581678a9f7419b698d085caf5e55d7a608f027e1f7098c82` |
| `desktop-light-gif-maker-media-controls.png` | `3655947c63d36828b13e388b6b44c7846354159384dc2d29b78ce621e46b26a5` |
| `desktop-light-gif-maker-media-empty.png` | `bac0135cf74b963d1821d7e2105c884daff0861b56ae25d226be9396590bbccf` |
| `desktop-light-gif-maker-media-error.png` | `e422385f003bf31948ed2651bbfc3fbb2a9e3f5f371f6d902a8bd3bf59244787` |
| `desktop-light-gif-maker-media-loop-popup.png` | `86cce9ef5fe75ee6b7d409b24f234f46ed1c582757c4a7fa8b518ce3c24f0f9c` |
| `desktop-light-gif-maker-media-placement-popup.png` | `0b4001b89108b1b4bace5898ba171f7a228b5f5e116b36cd6d2b746b105f5964` |
| `desktop-light-gif-maker-media-preview.png` | `1f767df1e5ef480001f92b7a3479a73fc8ce43c90ed269c8049e6d17323bf863` |
| `desktop-light-gif-maker-media-quality-popup.png` | `1da0c4ed54fffc566ee618639d0e4acb1869dea07efc2b5b8d5bf5be52a6e9bb` |
| `desktop-light-gif-maker-media-result.png` | `73a0be10efdf3ea66872b203894e748b14481debc2f858200360155d348d6e84` |
| `desktop-light-gif-maker-media-top.png` | `d84080e2bc9f93f5d125056a2bbfa1bb865a85d8ea38f095cb89becd27f64509` |
| `desktop-light-video-to-gif-busy.png` | `a51abf55bc50619196c8274bb747228e2788c9ac8b1654123ea477059bd8075b` |
| `desktop-light-video-to-gif-controls.png` | `096e483009de2df969677465c1f0dbc482f1accd100b53a1a668bb64f5da30d1` |
| `desktop-light-video-to-gif-error.png` | `75069e2fc590721dfdbd085cf9ee20e6e40657d77db9bc9269c40765a8fce2f7` |
| `desktop-light-video-to-gif-loop-popup.png` | `4309a69cb57dc2ec62d01a6f641443427b51a0ff294443f2869b1cd9a5d62668` |
| `desktop-light-video-to-gif-preview.png` | `f50235f6a3d2d9f4d5fa69a41e3c0c35fc9c3cc55b975aa27e9875f29b4ca582` |
| `desktop-light-video-to-gif-quality-popup.png` | `da68bfb5cf5f819b2cb19b16957206db963fdb7dd8b5122436cf7b7ba70abe45` |
| `desktop-light-video-to-gif-result.png` | `a3c7b0b99ade36a36811dc1ce65cac56958d929a53b3fb3c712a78ae05c12931` |
| `desktop-light-video-to-gif-top.png` | `7f46e29320f7cb5708e11241a4aee6b55db4f66a74658ae763624fce3a8b9f00` |

Manifest SHA-256: `e67b179cf6c0bf228392697b44153d775ef5531def3215849f9fee56a3ad6ec7`.
