# Audio finishing desktop review

## Final desktop verdict

**Final desktop component review passed with the stated limitations.** Final evidence: `artifacts/audio-finish-component/run-86r8smo4`, desktop light, 1100 × 780 at 125% UI scale. All **213 desktop states** across 33 tools and the library are covered: **13 changed/new captures individually opened with `view_image`**, plus **200 exact SHA-256 matches** reused from the complete pre-polish review below. All 194 historical tool/library captures remain unchanged from `run-567yk029`; the new set contains 19 finishing/noise states. This covers the desktop half of 426 captures, not the separately reviewed narrow/dark profile.

The compact Remove silence rows now show threshold, minimum quiet time, padding, track and WAV precision above the desktop fold. Values remain legible and line up consistently. Playback still requires a short scroll; the controls capture shows it above the fixed Save WAV footer. The source-capacity help and lower metadata can also require scrolling, particularly after an error or saved result. The fixed primary action stays visible.

The minimum-duration help now includes equality (“meet the minimum”). Reverse explicitly includes silence. Remove silence's saved result visibly states “Removed 2.00 seconds across 3 pauses.” for the fixture's actual result tags; Reverse has no irrelevant removal summary. Menus remain bounded and busy controls remain disabled. No new blocking overflow, missing glyph, unreadable active control or obscured primary action was found. Noise and all earlier forms are exact hash matches to their reviewed versions.

The final component report passed pending visual review and carries inherited processing evidence checked by the runner. This receipt accepts the screenshot presentation only; it does not establish a native build, file-dialog integration, speaker playback or DMG release. Synthetic paths/results, the short-scroll limitation and native blue menu accents remain as documented below. No runtime or build was invoked by this reviewer.

### Final source hashes

| File | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `89ad35d59ff6907e69688fc10680365c29a6a988ee2719ceeab246c23b62595f` |
| `tests/media_tools_component.py` | `64d7d5b5cc7fad1c46f09d292a57fc1300c313e21c84658fdfa6712a7a2f2951` |
| `tests/media_tools_smoke.py` | `6e5cc3a4da4ccd3e61f030f4a7499eeb6f30b4ea983d0c4d79b87d7ecb64f6b1` |
| `tests/media_audio_oracle.py` | `05a8657cc64d221f51d8ae42d089a2cf2acef3bca3598df0ece73b1395d1b122` |
| `tests/media_video_oracle.py` | `a2c19b12f067f54adc0f0a81553e35d084f7a1a568ae5b686723accfcbea6b80` |
| `tests/media_audio_lab_oracle.py` | `5b12a33f4d02a73afd621a262caf1f21bba846b77804e51f0f71036b80809897` |
| `tests/media_audio_finish_oracle.py` | `41540e7cac787b9e3a8dcf454b76922386a9fc2e300a146ad4276ce41da9e318` |
| `tests/image_tools_component.py` | `bfce5ca892900167775ac85c979d48788c0c00a77ccedd6ea9e913470928710a` |
| `src/external_tools.rs` | `393ce8113df219b072db33bb18280db8757a3efc291545fd3c3c61717e735891` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/workspace.rs` | `da9c7a826a6281cbfe63724637e3b5e5894fe39ea440d900680f77a232daf715` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/icon_data.rs` | `408b77f2522660b510802c3bd3825dd0a00b2803c827f18e8bf80ffa0b97b75b` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `Cargo.toml` | `0046d7ec3f463b8fe6dbb13c1d1442da0f87101128940d52b5e74b299d32c47c` |
| `Cargo.lock` | `01a42d1bf67e58a24d345626f2bb4cf9aa9c18732c0adfec6a699938f2ceaa7e` |
| `src/media_tools.rs` | `97963c837b576d68191db9fec97464b71846df9c8b8d9dacd564128995a6751b` |
| `src/media_tools_audio_finish_tests.rs` | `607f2c3abcccdf30164ee8cb7e24f380f08187ada34ce7aa45d0623c0fac907f` |
| `src/media_tools_audio_lab.rs` | `49ea6b3034b62176e908d3e092681f96f315ba4c32067f03c0b01db1af29f572` |
| `src/media_tools_audio_lab_tests.rs` | `164841b4096359aec30ae9ebfde08bfb2154add42739731f9e0dab74d05fe0a0` |
| `src/media_tools_config.rs` | `6f0103d530dd2f728ac682a5c88a6598a459ff469b8863f176a64b1241e018ec` |
| `src/media_tools_core.rs` | `7b16851e6bf40316688929644579ef91787adb6fe50833d03494290eac74004e` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `c89fee74e035e8734bd8cb98e4dd9263fd64c715f6f33390f98bf879e3971e02` |
| `src/media_tools_presentation.rs` | `18286c2bccbe5ead789a0481dc076b0747b3e1a5aca19f3e6ec2a4e8efc496b6` |
| `src/media_tools_tests.rs` | `5c47348e0f4f8c22234a1e2b6fc84922850c911f0eeec31dd0f791f420cc9a74` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/analysis.rs` | `fb976ff1b6b6c3db45636234128bff27cd51b10aa91c99a8a048324062835437` |
| `src/media_tools_core/finish.rs` | `4669755540040d8b0fbcace9548974390c14c9c7b3e8afab3f22c2442598d987` |
| `src/media_tools_core/generate.rs` | `9b3b6ad644e4521d6399128b63aceadfaefc3c1723478c719d866fa3b35b70d7` |
| `src/media_tools_core/noise.rs` | `c28248e15bfe6582e947adbd77b16f3c65d390150732e930b528f51c63e403b6` |
| `src/media_tools_core/process.rs` | `d527517467619267f923cc9c4f38062ad32b29dddaa2ac2343762213b6cfbf30` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `7bb3f017810e3edc377fc0ada77c15e187129e2fbba44c3dcd362f84a261a3f3` |

### Final desktop capture ledger

Paths are relative to `artifacts/audio-finish-component/run-86r8smo4`. Exact reuse refers to the identically named relative path in `run-567yk029` and inherits the complete historical review retained below. Each changed or new image was opened individually.

| Capture | SHA-256 | Provenance |
|---|---|---|
| `captures/desktop-light-library.png` | `47efabfb81763c54c0ae7ee7548d75c091d7e802cf28e49a63218f2bcc2b4107` | Exact 567yk029 hash |
| `captures/desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact 567yk029 hash |
| `captures/desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact 567yk029 hash |
| `captures/desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact 567yk029 hash |
| `captures/desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact 567yk029 hash |
| `captures/desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact 567yk029 hash |
| `captures/desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact 567yk029 hash |
| `captures/desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact 567yk029 hash |
| `captures/desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact 567yk029 hash |
| `captures/desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact 567yk029 hash |
| `captures/desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact 567yk029 hash |
| `captures/desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact 567yk029 hash |
| `captures/desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Exact 567yk029 hash |
| `captures/desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact 567yk029 hash |
| `captures/desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact 567yk029 hash |
| `captures/desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact 567yk029 hash |
| `captures/desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact 567yk029 hash |
| `captures/desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Exact 567yk029 hash |
| `captures/desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Exact 567yk029 hash |
| `captures/desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Exact 567yk029 hash |
| `captures/desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Exact 567yk029 hash |
| `captures/desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Exact 567yk029 hash |
| `captures/desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Exact 567yk029 hash |
| `captures/desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact 567yk029 hash |
| `captures/desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact 567yk029 hash |
| `captures/desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Exact 567yk029 hash |
| `captures/desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact 567yk029 hash |
| `captures/desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact 567yk029 hash |
| `captures/desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Exact 567yk029 hash |
| `captures/desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Exact 567yk029 hash |
| `captures/desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact 567yk029 hash |
| `captures/desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Exact 567yk029 hash |
| `captures/desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Exact 567yk029 hash |
| `captures/desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact 567yk029 hash |
| `captures/desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact 567yk029 hash |
| `captures/desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Exact 567yk029 hash |
| `captures/desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-top.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-controls.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-result.png` | `ad8090d1155fb6b84f76770c8259c3a2e1bbc020b85d52216bba742c2c62bd52` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-error.png` | `eec85193778be2846fdccd810f3c7b21cb0fbac62b7131d47c7e8b0184f3b7c4` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-busy.png` | `85647b7828f3c79cb91f92f2ca5e4c0bc7b457485ca9a43b749b4823153e8775` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-top.png` | `90f475f786217fc20469e5f6f9f6e081faf4a3c28b41365223f3d3a025c9f66d` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-controls.png` | `d8866543b081ee6ede14e31ec4c4902ba9425733566df19d065d576dba374ea6` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-result.png` | `fa15564390704fe80457efd3d61e08cd9acbe226f6f7eb1f56cccfb0d3ef215f` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-error.png` | `28232012c1fe06437311b2c9dfca90e3210b5a9f18ee2472981d394197e92ed9` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-busy.png` | `b3fa6b9c7edf9035c728147cbfdd128e1637bc3782f97788767417db935fdc4e` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-top.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-controls.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-result.png` | `e572b987fdb281294e238421dccaf819ddcc1d7d79dcf119e63a72b6cf0f3cfd` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-error.png` | `b97dbffbfd6143cecad1a3a1da8ce820398efdca979010ff17d1886b66bc60ef` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-busy.png` | `f1257242893ab2f0628533ac65f9612a778f1373dca84c55aafe5d82cb4dc4fc` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-binaural-beats-top.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-binaural-beats-controls.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-binaural-beats-result.png` | `43b4e3f31ee4041be0c4221665910c8596fb49bcf8ad3fc1db5b0875134f50ee` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-binaural-beats-error.png` | `5bc515567fdc47d65f1e156fb51a4cf7ff23e43a8a8a1d3f6d45092f1aacb954` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-binaural-beats-busy.png` | `b8c6be9fa6a8224b3ab11b037fe3610223c535c8f173ffbd2a15e0349dfcd454` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-top.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-controls.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-result.png` | `5da7919250b7753dc158496031261a3ab1a7b5d707d13195c6027700c45ce617` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-error.png` | `1e9289db07c5f2e38e4a28ff9f7aacee9bbdb8bfe50e72931ca0d54adc4ba7c4` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-busy.png` | `39779c7c4317183f25395e3a7e87b4225d339d23ba745154790c14c4fe08049c` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-top.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-controls.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-result.png` | `ed1239e05a8bbd54183b12d604b77e06fc2224bef1fbcbdd9507256f8e4b0423` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-error.png` | `4b3537d8c89db8ae388444ff469c6f6814ff693765590f23a8e56c3283c4608e` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-busy.png` | `c096faeba2117a88c9434e67d73441283160433ef2b2e0ab34dee5d165acec6c` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-top.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-controls.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-result.png` | `11f605c7395011d33a4b30a7abbfea1d81f68ef9016de9316950667b0de51b62` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-error.png` | `dd6079ae89fd8d38e46bebbe545cb126ec5eaea6c957a3c2adccbd69bc13d49b` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-busy.png` | `b703df95c51a00973cc4be090023d638890fee118170be7737505b4ae91f96e3` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-normalize-audio-precision-popup.png` | `18dd5e8854eb91fc8af84ffb8dc6429e9914491b8cb915198b6198f0091ff873` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-axis-popup.png` | `f5f100cf7781b45b18db3e73caab1e76468bf4ea2b5505a6326256d5e880ffb0` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-quality-popup.png` | `50659c0697e0bbd0550efea209184185d9e555077a3e63804b8caa0120328df6` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-tone-generator-waveform-popup.png` | `c60089f11fa74728b65abf7e368e73e07e2c3ddd4326e8a4d8813d63a9af2ea3` | Exact 567yk029 hash |
| `audio-lab-captures/desktop-light-metronome-meter-popup.png` | `ad0578ac8f7f5816d38ef4aba55c00982504e3e7f586fd386b69954700e77404` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-reverse-audio-top.png` | `f211595ff9f40dd896c88c222b2dcdf96a0651ce2995b326f2a59de8c9978c5b` | Individually viewed final |
| `audio-finish-captures/desktop-light-reverse-audio-controls.png` | `f211595ff9f40dd896c88c222b2dcdf96a0651ce2995b326f2a59de8c9978c5b` | Individually viewed final |
| `audio-finish-captures/desktop-light-reverse-audio-result.png` | `11cee8e948d01d4c6651819d4911fe1dc20a66f6bf25939423a792d9746b28da` | Individually viewed final |
| `audio-finish-captures/desktop-light-reverse-audio-error.png` | `63119bdb37b1045205b9b38410f1011c0f26c1c0bddb9c0ca8e5be7ea29a1f09` | Individually viewed final |
| `audio-finish-captures/desktop-light-reverse-audio-busy.png` | `e239acea71e63f86dbc116d826e086d7f7add3155e22a3ebff7fc1ab7970a9fd` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-top.png` | `abe0dc57110b14d0f3713be200ac7db5583bee0aefe6f13f4aa608b0b1dbecc6` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-controls.png` | `cc5dfd242223dc4713a30d1b5deaef85da5d2cd33f915de49bc042ada60f1bc2` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-result.png` | `93991166ea49f91a795c7d15f9820cd39e224efa9416bda5bedc0122fc3465fb` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-error.png` | `55b4f0822598e0eb9d8e2f6d0f55e20ddc12f3bf0633ba4dc02a92301171d102` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-busy.png` | `f8ed2a5de07b6acbd3a6d7ed65e3b989987b6ea01eda9cbb9e313b3ee24aad6f` | Individually viewed final |
| `audio-finish-captures/desktop-light-noise-generator-top.png` | `536299914247caa22490a8cfb96b25e73dc79a545733748c1eada344f5827fd6` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-noise-generator-controls.png` | `98601afddd939da5da1708370b25e586e662a4f70ad5c0070ea6e7decf1744f6` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-noise-generator-result.png` | `1b33d0be863d87925acfa345ffbe600f6a87165d8e90e79c06f28e9b5e2a4ef4` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-noise-generator-error.png` | `2d5ee7e86134dcf0230fb9b5ce61a3823a2b0ebc58291da099ececd9a6bc9f09` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-noise-generator-busy.png` | `027362bab56e57703fc1e617fd8c09c23c119a13645b5fc4bfe3fafb7670169f` | Exact 567yk029 hash |
| `audio-finish-captures/desktop-light-remove-silence-silence-settings.png` | `2654bf3587424610829074d386db65c178842b4c2bc9191b09108121d6eb9e08` | Individually viewed final |
| `audio-finish-captures/desktop-light-reverse-audio-precision-popup.png` | `e5587e7736244571e2bb31ba9fe7a1d96fc740c80ac5a1885cb2cd8a3703bf78` | Individually viewed final |
| `audio-finish-captures/desktop-light-remove-silence-precision-popup.png` | `66f1d55a95426856b6ea41f5139f6eaae8a78c38b3b84ee748cecd484d7cda6f` | Individually viewed final |
| `audio-finish-captures/desktop-light-noise-generator-color-popup.png` | `4333121fb4b9603ba15fb9d879b93ca4389eb83c87e20e1909eea46c7c1dd807` | Exact 567yk029 hash |

## Historical run-567yk029 review


## Reviewed run and scope

**Pre-polish desktop review complete.** Evidence is `artifacts/audio-finish-component/run-567yk029`, desktop light, 1100 × 780 at 125% UI scale. Coverage is **212 desktop states** across 33 tools and the library: **18 new finishing/noise captures plus the changed library individually opened with `view_image`**, and **193 exact SHA-256 matches** reused from the complete [Audio lab desktop review](audio-lab-desktop-review.md), final `run-d_nsijq6`. The ledger records every path and hash. No montage or filename-only review was substituted.

The coordinator reported 78 tests and 340 independent output checks passed. These are separate behavioral/processing evidence; this receipt evaluates screenshot presentation only. The other 212 narrow/dark captures are reviewed separately. This is not a native-app, speaker-playback or DMG acceptance receipt.

The six applied design skills inform native review: task-first hierarchy, clear elements, compact spacing, contextual controls, readable labels and bounded menus. No reference UI is copied.

## Findings and queued refinements

- The dashboard displays 33 tasks, with the same readable category row and distinct tool cards. The other 193 historical captures are byte-identical to the reviewed baseline.
- Reverse audio exposes track selection and WAV precision without hidden crop/fade controls. Normal source form, playback and Save WAV fit above the desktop fold. Result/error panels push playback into scrolling while the save action stays fixed.
- Remove silence exposes threshold, minimum quiet time and padding clearly, but three vertically stacked sliders push precision and playback below the initial fold. Its scrolled controls capture shows all settings and playback without overlap. Compact inline rows on the wide form could recover useful space while retaining the narrow stack.
- Noise has no source chooser. Noise color, volume and duration remain visible alongside its calculated sound summary. Advanced expands an outlined exact-integer Seed input; the expanded form still fits above the fixed Play/Save WAV footer. The generated result is accurately labeled as a new WAV.
- Busy forms disable source/options while leaving Cancel task visible. Error banners preserve the footer and actionable message. All three opened menus fit in the viewport; Remove silence's precision menu temporarily overlays part of the footer while open. Native blue menu selection remains a minor accent difference.
- No blocking horizontal overflow, missing glyph or clipped primary action was found. The known wording issues are visible: “longer than the minimum” should include equality, and Reverse's “last sound to its first” should explicitly include silence. Remove silence's result duration is visible, but removed duration/count are hidden in metadata rather than summarized. These three refinements are queued for a fresh UI-only capture run.

## Limits

Fixtures use synthetic source/result reports and paths. Screenshots do not prove real sound reversal, quiet-run timing, noise spectra, cancellation, permissions, file dialogs or audible playback. The independent output suite establishes its own scope separately. No application was launched or audio played by this reviewer. Previously documented scrolling limitations of the unchanged tools remain applicable. This review is specific to the source hashes below; subsequent polish needs new capture acceptance.

## Source identity

| File | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `89ad35d59ff6907e69688fc10680365c29a6a988ee2719ceeab246c23b62595f` |
| `tests/media_tools_component.py` | `4882ce4aa082a7d08b5e5bc069f319f698df9b06fc4611a1157fede7d7910afb` |
| `tests/media_tools_smoke.py` | `6e5cc3a4da4ccd3e61f030f4a7499eeb6f30b4ea983d0c4d79b87d7ecb64f6b1` |
| `tests/media_audio_oracle.py` | `05a8657cc64d221f51d8ae42d089a2cf2acef3bca3598df0ece73b1395d1b122` |
| `tests/media_video_oracle.py` | `a2c19b12f067f54adc0f0a81553e35d084f7a1a568ae5b686723accfcbea6b80` |
| `tests/media_audio_lab_oracle.py` | `5b12a33f4d02a73afd621a262caf1f21bba846b77804e51f0f71036b80809897` |
| `tests/media_audio_finish_oracle.py` | `41540e7cac787b9e3a8dcf454b76922386a9fc2e300a146ad4276ce41da9e318` |
| `tests/image_tools_component.py` | `bfce5ca892900167775ac85c979d48788c0c00a77ccedd6ea9e913470928710a` |
| `src/external_tools.rs` | `393ce8113df219b072db33bb18280db8757a3efc291545fd3c3c61717e735891` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/workspace.rs` | `da9c7a826a6281cbfe63724637e3b5e5894fe39ea440d900680f77a232daf715` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/icon_data.rs` | `408b77f2522660b510802c3bd3825dd0a00b2803c827f18e8bf80ffa0b97b75b` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `Cargo.toml` | `0046d7ec3f463b8fe6dbb13c1d1442da0f87101128940d52b5e74b299d32c47c` |
| `Cargo.lock` | `01a42d1bf67e58a24d345626f2bb4cf9aa9c18732c0adfec6a699938f2ceaa7e` |
| `src/media_tools.rs` | `97963c837b576d68191db9fec97464b71846df9c8b8d9dacd564128995a6751b` |
| `src/media_tools_audio_finish_tests.rs` | `21954894ec682cc1ad50ccb122e750bd3530d2924ae6786d7b31ae9adf9c6656` |
| `src/media_tools_audio_lab.rs` | `f3560255157143a401ece0df5545b5d8e5acbf064ce51a23d1ff98cf19efb3d3` |
| `src/media_tools_audio_lab_tests.rs` | `164841b4096359aec30ae9ebfde08bfb2154add42739731f9e0dab74d05fe0a0` |
| `src/media_tools_config.rs` | `6f0103d530dd2f728ac682a5c88a6598a459ff469b8863f176a64b1241e018ec` |
| `src/media_tools_core.rs` | `7b16851e6bf40316688929644579ef91787adb6fe50833d03494290eac74004e` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `c89fee74e035e8734bd8cb98e4dd9263fd64c715f6f33390f98bf879e3971e02` |
| `src/media_tools_presentation.rs` | `c627e348563d113f11bfbb7c42b8594153e1db793c53f82aafb17e56f699deca` |
| `src/media_tools_tests.rs` | `5c47348e0f4f8c22234a1e2b6fc84922850c911f0eeec31dd0f791f420cc9a74` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/analysis.rs` | `fb976ff1b6b6c3db45636234128bff27cd51b10aa91c99a8a048324062835437` |
| `src/media_tools_core/finish.rs` | `4669755540040d8b0fbcace9548974390c14c9c7b3e8afab3f22c2442598d987` |
| `src/media_tools_core/generate.rs` | `9b3b6ad644e4521d6399128b63aceadfaefc3c1723478c719d866fa3b35b70d7` |
| `src/media_tools_core/noise.rs` | `c28248e15bfe6582e947adbd77b16f3c65d390150732e930b528f51c63e403b6` |
| `src/media_tools_core/process.rs` | `d527517467619267f923cc9c4f38062ad32b29dddaa2ac2343762213b6cfbf30` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `7bb3f017810e3edc377fc0ada77c15e187129e2fbba44c3dcd362f84a261a3f3` |

## Capture ledger

Paths are relative to `artifacts/audio-finish-component/run-567yk029`. Exact reuse means the same relative path in `artifacts/audio-lab-component/run-d_nsijq6` has the same SHA-256 and inherits that completed visual review.

| Capture | SHA-256 | Provenance |
|---|---|---|
| `captures/desktop-light-library.png` | `47efabfb81763c54c0ae7ee7548d75c091d7e802cf28e49a63218f2bcc2b4107` | Individually viewed |
| `captures/desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact d_nsijq6 hash |
| `captures/desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact d_nsijq6 hash |
| `captures/desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact d_nsijq6 hash |
| `captures/desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact d_nsijq6 hash |
| `captures/desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact d_nsijq6 hash |
| `captures/desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Exact d_nsijq6 hash |
| `captures/desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Exact d_nsijq6 hash |
| `captures/desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact d_nsijq6 hash |
| `captures/desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact d_nsijq6 hash |
| `captures/desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Exact d_nsijq6 hash |
| `captures/desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-top.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-controls.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-result.png` | `ad8090d1155fb6b84f76770c8259c3a2e1bbc020b85d52216bba742c2c62bd52` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-error.png` | `eec85193778be2846fdccd810f3c7b21cb0fbac62b7131d47c7e8b0184f3b7c4` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-busy.png` | `85647b7828f3c79cb91f92f2ca5e4c0bc7b457485ca9a43b749b4823153e8775` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-top.png` | `90f475f786217fc20469e5f6f9f6e081faf4a3c28b41365223f3d3a025c9f66d` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-controls.png` | `d8866543b081ee6ede14e31ec4c4902ba9425733566df19d065d576dba374ea6` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-result.png` | `fa15564390704fe80457efd3d61e08cd9acbe226f6f7eb1f56cccfb0d3ef215f` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-error.png` | `28232012c1fe06437311b2c9dfca90e3210b5a9f18ee2472981d394197e92ed9` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-busy.png` | `b3fa6b9c7edf9035c728147cbfdd128e1637bc3782f97788767417db935fdc4e` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-top.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-controls.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-result.png` | `e572b987fdb281294e238421dccaf819ddcc1d7d79dcf119e63a72b6cf0f3cfd` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-error.png` | `b97dbffbfd6143cecad1a3a1da8ce820398efdca979010ff17d1886b66bc60ef` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-busy.png` | `f1257242893ab2f0628533ac65f9612a778f1373dca84c55aafe5d82cb4dc4fc` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-binaural-beats-top.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-binaural-beats-controls.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-binaural-beats-result.png` | `43b4e3f31ee4041be0c4221665910c8596fb49bcf8ad3fc1db5b0875134f50ee` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-binaural-beats-error.png` | `5bc515567fdc47d65f1e156fb51a4cf7ff23e43a8a8a1d3f6d45092f1aacb954` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-binaural-beats-busy.png` | `b8c6be9fa6a8224b3ab11b037fe3610223c535c8f173ffbd2a15e0349dfcd454` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-top.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-controls.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-result.png` | `5da7919250b7753dc158496031261a3ab1a7b5d707d13195c6027700c45ce617` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-error.png` | `1e9289db07c5f2e38e4a28ff9f7aacee9bbdb8bfe50e72931ca0d54adc4ba7c4` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-dtmf-generator-busy.png` | `39779c7c4317183f25395e3a7e87b4225d339d23ba745154790c14c4fe08049c` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-top.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-controls.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-result.png` | `ed1239e05a8bbd54183b12d604b77e06fc2224bef1fbcbdd9507256f8e4b0423` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-error.png` | `4b3537d8c89db8ae388444ff469c6f6814ff693765590f23a8e56c3283c4608e` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-frequency-sweep-busy.png` | `c096faeba2117a88c9434e67d73441283160433ef2b2e0ab34dee5d165acec6c` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-top.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-controls.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-result.png` | `11f605c7395011d33a4b30a7abbfea1d81f68ef9016de9316950667b0de51b62` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-error.png` | `dd6079ae89fd8d38e46bebbe545cb126ec5eaea6c957a3c2adccbd69bc13d49b` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-busy.png` | `b703df95c51a00973cc4be090023d638890fee118170be7737505b4ae91f96e3` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-normalize-audio-precision-popup.png` | `18dd5e8854eb91fc8af84ffb8dc6429e9914491b8cb915198b6198f0091ff873` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-axis-popup.png` | `f5f100cf7781b45b18db3e73caab1e76468bf4ea2b5505a6326256d5e880ffb0` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-quality-popup.png` | `50659c0697e0bbd0550efea209184185d9e555077a3e63804b8caa0120328df6` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-tone-generator-waveform-popup.png` | `c60089f11fa74728b65abf7e368e73e07e2c3ddd4326e8a4d8813d63a9af2ea3` | Exact d_nsijq6 hash |
| `audio-lab-captures/desktop-light-metronome-meter-popup.png` | `ad0578ac8f7f5816d38ef4aba55c00982504e3e7f586fd386b69954700e77404` | Exact d_nsijq6 hash |
| `audio-finish-captures/desktop-light-reverse-audio-top.png` | `bcd7dba99f65bc98341fb0bbca3bd99bc692254cb696129aa5fe23cb8b58732c` | Individually viewed |
| `audio-finish-captures/desktop-light-reverse-audio-controls.png` | `bcd7dba99f65bc98341fb0bbca3bd99bc692254cb696129aa5fe23cb8b58732c` | Individually viewed |
| `audio-finish-captures/desktop-light-reverse-audio-result.png` | `c25d6a5614752d71733a288e6a31b6479326ca1d338f2690febe86845150d7b0` | Individually viewed |
| `audio-finish-captures/desktop-light-reverse-audio-error.png` | `e4a99e5d42f306949d8fb179ae0dfb8132f0fdf357ae569b6730c70140739919` | Individually viewed |
| `audio-finish-captures/desktop-light-reverse-audio-busy.png` | `ee2a4c732b2c06c086dff9e1aa4998b4293e6f51f2f3c6c5469d68361333f49d` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-top.png` | `18c03734a420beba4743c450c5cb2cd065834fe546740821da749fd51f3ed7cb` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-controls.png` | `2bff7bb4303480829899aabc43fe35026caa81c1a836689dc4a45cca84edaa30` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-result.png` | `e4278895d60cb3d4989f43ff0055d5be741695e97dd4fedff8e6f25354a34cb2` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-error.png` | `632bebc62a1dff94735ec1d90e5a23030ed80c459024a11e63e872d352a66520` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-busy.png` | `393127905dab1906321a1b93190c8c2dea58d562b1682ef45d1527dca97db843` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-top.png` | `536299914247caa22490a8cfb96b25e73dc79a545733748c1eada344f5827fd6` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-controls.png` | `98601afddd939da5da1708370b25e586e662a4f70ad5c0070ea6e7decf1744f6` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-result.png` | `1b33d0be863d87925acfa345ffbe600f6a87165d8e90e79c06f28e9b5e2a4ef4` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-error.png` | `2d5ee7e86134dcf0230fb9b5ce61a3823a2b0ebc58291da099ececd9a6bc9f09` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-busy.png` | `027362bab56e57703fc1e617fd8c09c23c119a13645b5fc4bfe3fafb7670169f` | Individually viewed |
| `audio-finish-captures/desktop-light-reverse-audio-precision-popup.png` | `0c9b5c211820bcf339921e8ce657f421967dd850198fd27dea7c987a6e20429e` | Individually viewed |
| `audio-finish-captures/desktop-light-remove-silence-precision-popup.png` | `a434e501f2c3effe277307df7d82622f26a5def272eb9ead218d366012a07eab` | Individually viewed |
| `audio-finish-captures/desktop-light-noise-generator-color-popup.png` | `4333121fb4b9603ba15fb9d879b93ca4389eb83c87e20e1909eea46c7c1dd807` | Individually viewed |
