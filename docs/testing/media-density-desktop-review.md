# Media density desktop review

## Final scope and verdict

**Desktop component review complete, with the limitations below.** Final captures: `artifacts/media-density-component/run-eygsm435/captures`, desktop light, 1100 × 780 at 125% UI scale. All **154 desktop states across 23 tools and the library** are covered: **89 final images individually opened with `view_image`**, plus **65 exact SHA-256 matches** reused from the **119 preliminary images individually viewed** in `run-bkht62z8`. No montage or filename-only review was substituted. The final ledger identifies each reuse explicitly; the historical ledger preserves its provenance.

The final component runner passed 53 tests and generated 308 captures across both profiles. This receipt covers only the 154 desktop-light images; narrow/dark review is separate. Quick verification passed according to the coordinator. The native app rebuild stopped at disk reserves, so **native density acceptance remains pending**. This is not a packaged-app or DMG acceptance receipt.

Review criteria follow the six applied skills—frontend-design, ui-ux-pro-max, taste-design, design-taste-frontend, impeccable and shadcn—adapted to native egui: task-first hierarchy, restrained surfaces, consistent spacing, readable labels, accessible actions and responsive comparisons.

## Findings

- The single-source panel now places filename, metadata and Add files/Open source/Remove compactly. Settings begin near the upper third at this viewport. Full accessible filename and exact-path callbacks are covered by separate behavior tests; the screenshots confirm visible placement.
- All six video transforms place Preview time and Update preview at the top of the right preview panel. Original/result images sit side by side with aspect ratios preserved. Resize, speed, converter and compressor show the whole comparison and source disclosure above the footer; square crop/portrait rotation show the whole comparison, with Source media disclosure requiring a small scroll.
- Main transform controls remain visible alongside the preview. Advanced video/audio options and longer thumbnail forms still scroll. Current frame versus sampled Many/Sheet timing labels remain distinct; PNG uses Save image, while audio waveform export retains its own wording.
- The shared audio/video unchecked checkbox outline is now visible at rest. There is no missing icon or glyph in the reviewed set. Source and output metadata remain explicitly distinguished, including waveform PNG and inspector JSON results.
- The fixed save/inspect footer stays bounded across initial, scrolled, result, error and busy states. The protection note is concise and inline on desktop. Busy state retains Cancel task and visibly disables source actions.
- Dropdown options and titled color pickers remain inside the viewport. Color pickers overlay part of the footer temporarily, but their Done action stays visible. The native blue selected menu item differs from the coral workspace accent; this is a cosmetic consistency note.
- No new blocking overlap, horizontal overflow or unreadable control was found in this desktop set. Error banners increase scrolling as expected, while the fixed primary action remains available.

## Remaining limitations

The ordered Join queue retains numbering, selection and move actions, but the second row's action bottoms meet the existing internal queue viewport edge in top/busy captures and require internal scrolling. This remains a scroll-discoverability limitation. Inspect media's thumbnail sits after metadata and needs a short scroll. Audio playback controls and expanded options also require scrolling on longer forms. The review does not claim that every control fits simultaneously.

Fixtures contain synthetic metadata, waveform values and flat-color/contact-sheet textures. They verify layout, not real exported image fidelity, audio quality, process correctness, native-window integration, screen-reader operation or file-picker behavior. No compiler, app or media job was launched by this reviewer. No source was edited during final review.

## Final source provenance

Hashes below come from the final runner's `report.json` and were checked against the unchanged source at review time. The report contains the complete dependency/source ledger; host hash recording does not mean the component renderer exercised the host mode bar.

| Source | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `50e9099338920058ef442fbaf9c0ae84746ce355716af4e88582d347749d5ecb` |
| `tests/media_tools_component.py` | `ebb2d5f8f469f3f95cabbf30102e8cb7f632a50f4fec4472f71e1b28071bae53` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `src/media_tools.rs` | `0304595ad64c628f3dfe7789114624d7da0da1b01c7a5c3fa88169065ce369cb` |
| `src/media_tools_config.rs` | `891b00e347af3fc6772d6b672f6d7e223ebe8ef50ee556b5d5b1823a608a614c` |
| `src/media_tools_core.rs` | `26d9a58f866138b5a685d010f04d41c2c0316d07c98ea42de92c434c3e5d86cf` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `11fe2761d285e9958e75fe4a8e5f4c1090a9e832d1fde7411cb2a03d8889a2ef` |
| `src/media_tools_presentation.rs` | `08c81042a3f74b86ee40c4723647c10d0128171c397e08c022dfc5e853fffa3a` |
| `src/media_tools_tests.rs` | `d30a5db88a57712a519517503417e2387364e0bca7b8450ff3e616d510f99119` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/process.rs` | `e1c360b4afd479e0f95036903a3d3c744a8421139b1726ceb0611ebd43899ef7` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `7bb3f017810e3edc377fc0ada77c15e187129e2fbba44c3dcd362f84a261a3f3` |

## Final screenshot ledger

Every file is relative to `artifacts/media-density-component/run-eygsm435/captures`. “Exact SHA reuse” means identical bytes to a previously individually viewed image in the historical ledger, not an inferred visual match.

| Filename | SHA-256 | Review provenance |
|---|---|---|
| `desktop-light-library.png` | `c6584716bc4ad646b0c8c00ff634e70fba7650001b9b8a092c329b2ab14bbec4` | Exact SHA reuse |
| `desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact SHA reuse |
| `desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact SHA reuse |
| `desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact SHA reuse |
| `desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact SHA reuse |
| `desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact SHA reuse |
| `desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact SHA reuse |
| `desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact SHA reuse |
| `desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact SHA reuse |
| `desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact SHA reuse |
| `desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Viewed final |
| `desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Viewed final |
| `desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact SHA reuse |
| `desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact SHA reuse |
| `desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact SHA reuse |
| `desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Viewed final |
| `desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Viewed final |
| `desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact SHA reuse |
| `desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact SHA reuse |
| `desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact SHA reuse |
| `desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact SHA reuse |
| `desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact SHA reuse |
| `desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact SHA reuse |
| `desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact SHA reuse |
| `desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact SHA reuse |
| `desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact SHA reuse |
| `desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact SHA reuse |
| `desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact SHA reuse |
| `desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact SHA reuse |
| `desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact SHA reuse |
| `desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Viewed final |
| `desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Viewed final |
| `desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact SHA reuse |
| `desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact SHA reuse |
| `desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact SHA reuse |
| `desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact SHA reuse |
| `desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Viewed final |
| `desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact SHA reuse |
| `desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact SHA reuse |
| `desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact SHA reuse |
| `desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact SHA reuse |
| `desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact SHA reuse |
| `desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Viewed final |
| `desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Viewed final |
| `desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Viewed final |
| `desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Viewed final |
| `desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Viewed final |
| `desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Viewed final |
| `desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact SHA reuse |
| `desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact SHA reuse |
| `desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact SHA reuse |
| `desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Viewed final |
| `desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact SHA reuse |
| `desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Viewed final |
| `desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact SHA reuse |
| `desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact SHA reuse |
| `desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact SHA reuse |
| `desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact SHA reuse |
| `desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact SHA reuse |
| `desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact SHA reuse |
| `desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact SHA reuse |
| `desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact SHA reuse |
| `desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact SHA reuse |
| `desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact SHA reuse |
| `desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact SHA reuse |
| `desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact SHA reuse |
| `desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact SHA reuse |
| `desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Viewed final |
| `desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact SHA reuse |
| `desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Viewed final |
| `desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Viewed final |
| `desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Viewed final |
| `desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact SHA reuse |
| `desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Viewed final |
| `desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Viewed final |
| `desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Viewed final |
| `desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Viewed final |
| `desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Viewed final |
| `desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact SHA reuse |
| `desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Viewed final |
| `desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Viewed final |
| `desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Viewed final |
| `desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Viewed final |
| `desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Viewed final |
| `desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact SHA reuse |
| `desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Viewed final |
| `desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Viewed final |
| `desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Viewed final |
| `desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Viewed final |
| `desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Viewed final |
| `desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Viewed final |
| `desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Viewed final |
| `desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Viewed final |
| `desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Viewed final |
| `desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Viewed final |
| `desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Viewed final |
| `desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Viewed final |
| `desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Viewed final |
| `desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Viewed final |
| `desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Viewed final |
| `desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Viewed final |
| `desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Viewed final |
| `desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Viewed final |
| `desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Viewed final |
| `desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Viewed final |
| `desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Viewed final |
| `desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Viewed final |
| `desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Viewed final |
| `desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Viewed final |
| `desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Viewed final |
| `desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Viewed final |
| `desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Viewed final |
| `desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Viewed final |
| `desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Viewed final |
| `desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Viewed final |
| `desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Viewed final |
| `desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Viewed final |
| `desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Viewed final |
| `desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Viewed final |
| `desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Viewed final |
| `desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Viewed final |
| `desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Viewed final |
| `desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Viewed final |
| `desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Viewed final |
| `desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Viewed final |
| `desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Viewed final |
| `desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Viewed final |
| `desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Viewed final |
| `desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Viewed final |
| `desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Viewed final |
| `desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Viewed final |
| `desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Viewed final |
| `desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Viewed final |
| `desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Viewed final |
| `desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact SHA reuse |
| `desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Viewed final |
| `desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact SHA reuse |
| `desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Viewed final |
| `desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact SHA reuse |
| `desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact SHA reuse |
| `desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Viewed final |
| `desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Viewed final |
| `desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Viewed final |
| `desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Viewed final |
| `desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact SHA reuse |
| `desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact SHA reuse |
| `desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Viewed final |
| `desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Viewed final |
| `desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Viewed final |
| `desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Viewed final |
| `desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact SHA reuse |
| `desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact SHA reuse |
| `desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Viewed final |
| `desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact SHA reuse |

## Historical preliminary ledger

The following 119 images were individually opened from `artifacts/media-density-component/run-bkht62z8/captures` before the final preview-control and checkbox refinements. Only the 65 exact matches identified above are reused for final coverage.

| Filename | SHA-256 |
|---|---|
| `desktop-light-library.png` | `c6584716bc4ad646b0c8c00ff634e70fba7650001b9b8a092c329b2ab14bbec4` |
| `desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` |
| `desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` |
| `desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` |
| `desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` |
| `desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` |
| `desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` |
| `desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` |
| `desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` |
| `desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` |
| `desktop-light-extract-audio-top.png` | `be00a483a7aca06e9bbaf1ba42fbd7a8f4467828ec31e875ab00a151c24d3a04` |
| `desktop-light-extract-audio-controls.png` | `3ad2eeb69bc8bff5989b966054499cddf3955400cb9dfd343e63d40d84986f02` |
| `desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` |
| `desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` |
| `desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` |
| `desktop-light-extract-audio-result.png` | `5ffa6da37b1c9239ed6d0cba1fbf71e3460b95be3c1d0044cf5cbe67022576e4` |
| `desktop-light-extract-audio-error.png` | `d4757a14ebc00aa0d5ddbd3a498c477dc782db79a5d84c295b3ee7b1cef580a1` |
| `desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` |
| `desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` |
| `desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` |
| `desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` |
| `desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` |
| `desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` |
| `desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` |
| `desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` |
| `desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` |
| `desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` |
| `desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` |
| `desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` |
| `desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` |
| `desktop-light-audio-volume-top.png` | `27e99e725702471a6489e408c6439891b3a3405fea615bb1d0d917898fe3a7ea` |
| `desktop-light-audio-volume-controls.png` | `e3c499e02b697383ce451ed296d7168670491bbe182bfda66130e916d8049101` |
| `desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` |
| `desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` |
| `desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` |
| `desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` |
| `desktop-light-audio-volume-error.png` | `a10358f870de88a95e6582069bd7e741ad726b13effe42e1734f392928319c5f` |
| `desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` |
| `desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` |
| `desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` |
| `desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` |
| `desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` |
| `desktop-light-audio-fade-top.png` | `b31dedd5453b5f36402e5b2967c2b9f8572f580be2e1c40e3d626c9fea159b17` |
| `desktop-light-audio-fade-controls.png` | `17a35be15ed12a6fa1fdbf90c31a7e22062cbb4489c1bc45ec2ff28ca947b3fa` |
| `desktop-light-audio-fade-waveform.png` | `19f46d50c31ca0a46c73c0699982fa0eded349c9680ee3c4f11c1cd1f5e48205` |
| `desktop-light-audio-fade-output-options.png` | `d6169ba06998f299a74b8404c7fcc2ae6b409324783f110af3ea24e080f6f912` |
| `desktop-light-audio-fade-result.png` | `299fc32b530f08ed723d00b061624964160bb5906a0940297a095ab1d531fa75` |
| `desktop-light-audio-fade-error.png` | `d3657f53cec3ea6811f9d4915b8118ad1d54da85acf45a52ac4433422c9e99fe` |
| `desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` |
| `desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` |
| `desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` |
| `desktop-light-stereo-to-mono-output-options.png` | `da19bc2b7ae4d9a453f6d2dd5c271a42acf1aee11043aec75c1873be9c1c62e7` |
| `desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` |
| `desktop-light-stereo-to-mono-error.png` | `e798475e680cb6aad0b565480ba91082c937c8489fea8eb47b43f879199ccb38` |
| `desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` |
| `desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` |
| `desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` |
| `desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` |
| `desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` |
| `desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` |
| `desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` |
| `desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` |
| `desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` |
| `desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` |
| `desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` |
| `desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` |
| `desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` |
| `desktop-light-audio-converter-output-options.png` | `125156cef517cde2ea1c587cd8f03098da7116c3a00a1eba34d7a5a9043b1c11` |
| `desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` |
| `desktop-light-audio-converter-error.png` | `7c890a1b254fd34f6b018ef82e0dfa7b8a1d7ec14b48e33f7ecbb3d9176a9fe1` |
| `desktop-light-audio-speed-top.png` | `ae94e854816ceb59d646ba7b87deaf62e48fc9926f929a6e50d64eb8e766585d` |
| `desktop-light-audio-speed-controls.png` | `ae94e854816ceb59d646ba7b87deaf62e48fc9926f929a6e50d64eb8e766585d` |
| `desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` |
| `desktop-light-audio-speed-output-options.png` | `042ab6713ed1b1679e77e7bbff537c186fa853d209983ab664de6b7ac68878d5` |
| `desktop-light-audio-speed-result.png` | `9c2e075d632de7d2fe4ebde0dd9f08401d04a2b1eaef41f8ae3e1fca831ba2fd` |
| `desktop-light-audio-speed-error.png` | `6536e6156d306b29c06352df39564ba1e1bb09c827b8fad8d775dc4d08c5b756` |
| `desktop-light-audio-tempo-top.png` | `25582e2d2c857b6b828baebab96b51315b1cf3a7de085b80ea8ce4778928bebe` |
| `desktop-light-audio-tempo-controls.png` | `25582e2d2c857b6b828baebab96b51315b1cf3a7de085b80ea8ce4778928bebe` |
| `desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` |
| `desktop-light-audio-tempo-output-options.png` | `7f5e27eab07e548cf677175ed0bb12f2a1fc859d5a1b4a489d8821eef4ccd78e` |
| `desktop-light-audio-tempo-result.png` | `0c003c83c8251bafc59c6d9e6faec9d254125c9c81ba213db78420b3dd8ee001` |
| `desktop-light-audio-tempo-error.png` | `6094f46505958ee7d8fe56f77f4c1f46b496960bab610b85733520095c77d929` |
| `desktop-light-audio-pitch-top.png` | `d981a6fa4086727da6f78583ec6f8cccdd9b2f14cdab2cb09f63d2e960f0f550` |
| `desktop-light-audio-pitch-controls.png` | `d981a6fa4086727da6f78583ec6f8cccdd9b2f14cdab2cb09f63d2e960f0f550` |
| `desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` |
| `desktop-light-audio-pitch-output-options.png` | `c582ceae6a77999616bc096ae85b60da1f6c38dccabfaf0cf5d75d208a64bcff` |
| `desktop-light-audio-pitch-result.png` | `b6c728b87e3ac62b8b328c85aa55dcc39a8dd3c3b22d2c5609eb2d11751c9c36` |
| `desktop-light-audio-pitch-error.png` | `ad50e421ad746247925bd286c5a30a3c81c5dec51c89e24f3c46e22b6000a169` |
| `desktop-light-video-resize-top.png` | `5227d74a46d04fc3c56b497cbc0884671014856c1d347d3347b71b9f4516f47b` |
| `desktop-light-video-resize-controls.png` | `5227d74a46d04fc3c56b497cbc0884671014856c1d347d3347b71b9f4516f47b` |
| `desktop-light-video-resize-more-video.png` | `ea09044ec8724d4423a8ba6c5ec347803196742439c39942684255efa547a1aa` |
| `desktop-light-video-resize-video-preview.png` | `50ac83599ffbd09ace0b7b3b87837bd42e16356c4c51d4385f6ff7f82ced1505` |
| `desktop-light-video-resize-result.png` | `f785cf34922f1b9352227eb48e95ce60356657a78a281f118ca39ca35b1920e0` |
| `desktop-light-video-resize-error.png` | `bcbdb51230cc233d0e3a55840f249aa0a71a6c72d8350e7e9b4651e8456e27ce` |
| `desktop-light-video-frames-top.png` | `4965c7c66692145a41b5057752020d071039d271822e9ec768afd7d2242f880c` |
| `desktop-light-video-frames-controls.png` | `4965c7c66692145a41b5057752020d071039d271822e9ec768afd7d2242f880c` |
| `desktop-light-video-frames-video-preview.png` | `4965c7c66692145a41b5057752020d071039d271822e9ec768afd7d2242f880c` |
| `desktop-light-video-frames-result.png` | `f5e5dcdeb04dc60a67fc58fe49c62868d27accd29345eaf2a6dcddc38d3e24ba` |
| `desktop-light-video-frames-error.png` | `0d1493c2385318dfed0ca6f1eae093a110fb4c75e063ccf11445c85587c5624e` |
| `desktop-light-video-thumbnails-top.png` | `69a439fe1d307a47a2ec8b11bae129cb26582c5e0577ace6c0c1ad7c728aa744` |
| `desktop-light-video-thumbnails-controls.png` | `69a439fe1d307a47a2ec8b11bae129cb26582c5e0577ace6c0c1ad7c728aa744` |
| `desktop-light-video-thumbnails-video-preview.png` | `b0ec11f557a71ed4ade38ee4108f74ef66de65c43c8b077748ea0c7da5e8574e` |
| `desktop-light-video-thumbnails-result.png` | `ac175b9c0337da99d6302a9c92c69426305284da1aca447a9d8b331f7e042320` |
| `desktop-light-video-thumbnails-error.png` | `45278e099d03cf6a461b39db004ecfe9c0f71c79144c6b33a05c748cccc23b94` |
| `desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` |
| `desktop-light-extract-audio-format-popup.png` | `d75a89570de47f73e14be7bda417c8deca1b197a2900e1440340be81b3eb752c` |
| `desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` |
| `desktop-light-audio-converter-precision-popup.png` | `269d5efc102d8ccfc457c3a28fb2aecbfcdaf0c11506162cf4e6fe23586fcb2f` |
| `desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` |
| `desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` |
| `desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` |
| `desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` |
| `desktop-light-video-frames-many.png` | `a0603f7618bac60315622728cb581af24a92af2ae6537bae94937b6654442426` |
| `desktop-light-video-frames-png-selected.png` | `0dda1a20496737ae5cd08316693d5bda3fe8792b6fe4eae49ca6c97dc640d669` |
| `desktop-light-video-thumbnails-png-selected.png` | `10adebb2c7e5a3a3abae6ed322b7d758ad39b99f69ab3abd3603575085149dac` |
| `desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` |
| `desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` |
| `desktop-light-single-source-density.png` | `cbd6bec0fa05d63bbac075ad370e458e1cd107f682f489de6c1661602b7d61e3` |
| `desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` |
