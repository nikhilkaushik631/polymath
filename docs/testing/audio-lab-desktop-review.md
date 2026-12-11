# Audio lab desktop review

## Final run: completed desktop review

**Final desktop component review passed with the documented limitations.** Final evidence is `artifacts/audio-lab-component/run-d_nsijq6`, desktop light, 1100 × 780 at 125% UI scale. All **194 desktop states** are covered: **9 changed images individually opened with `view_image`** and **185 exact SHA-256 matches** reused from the complete `run-e7ufp96_` review preserved below. The unchanged set includes all 154 existing-tool/library captures and 31 new-tool captures. The final set covers 30 tools and the library; this is not a claim to have reviewed the 194 narrow/dark images.

The visible DTMF text field now has a clear resting outline in top, controls, result, error and busy states. Busy styling still visibly disables the field. All five generator result panels now say “Generated locally · new WAV file”; the source-preservation claim has been removed from these source-free results. Their layout, Play/Save actions and output metadata remain bounded. No new blocking visual defect was found.

Normalize playback still requires a short scroll; the meter menu requires scrolling for its last two options; blue native menu selection remains a minor accent inconsistency. These unchanged limitations and the synthetic-fixture scope remain as recorded below. The final screenshot review does not establish actual speaker playback, native app acceptance or a release/DMG build.

The final component report is `passed_pending_visual_review`; its source hashes are recorded below. The coordinator reran the component suite and retained prior independent processing evidence through hash checks because this change affected only UI presentation. No independent media processing was rerun by this reviewer.

### Final source identity

| File | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `a721a31276a11bd7245f090214f3479837c5105886d08e7082388e82efda690f` |
| `tests/media_tools_component.py` | `fe4d2cfd7b6a5d73cc7945221c152edaa81d03a526eb0a9b67c4f5d3d99d08f1` |
| `tests/media_tools_smoke.py` | `952decd092e059372f1da22cef9e5059978c804c087b105ad5f8d6150b53cd69` |
| `tests/media_audio_oracle.py` | `e3508233ca0c16566d344b1eea3ad7accdc35c657f8532852c5210b5616768f6` |
| `tests/media_video_oracle.py` | `24c9c5a1ec0428030dce8a21442a9ff4a360e8968cb8927a073bb6b592b5d3b2` |
| `tests/media_audio_lab_oracle.py` | `4270c039478be9a448d3091ea15914b5fa4ed47b17d417a837832ac369194d33` |
| `tests/image_tools_component.py` | `bfce5ca892900167775ac85c979d48788c0c00a77ccedd6ea9e913470928710a` |
| `src/external_tools.rs` | `393ce8113df219b072db33bb18280db8757a3efc291545fd3c3c61717e735891` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/workspace.rs` | `da9c7a826a6281cbfe63724637e3b5e5894fe39ea440d900680f77a232daf715` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/icon_data.rs` | `408b77f2522660b510802c3bd3825dd0a00b2803c827f18e8bf80ffa0b97b75b` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `Cargo.toml` | `0046d7ec3f463b8fe6dbb13c1d1442da0f87101128940d52b5e74b299d32c47c` |
| `Cargo.lock` | `01a42d1bf67e58a24d345626f2bb4cf9aa9c18732c0adfec6a699938f2ceaa7e` |
| `src/media_tools.rs` | `855caf225383aa7d512c0b0a8ad8b9b2a988433a8cc5744075f23fdcc7ee3c49` |
| `src/media_tools_audio_lab.rs` | `2c29f0d339c026618fd442cbcee0c030a9c5e2a9dcd47aa73153cd7c7124dc39` |
| `src/media_tools_audio_lab_tests.rs` | `164841b4096359aec30ae9ebfde08bfb2154add42739731f9e0dab74d05fe0a0` |
| `src/media_tools_config.rs` | `6f0103d530dd2f728ac682a5c88a6598a459ff469b8863f176a64b1241e018ec` |
| `src/media_tools_core.rs` | `17959b1f76e2abc81b7387739182484873c032fb3ba428d89a876fca628a98a3` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `79f93998d60a7a4a9f3d0b8dfff1509b6d8ef9e80e126cd0a45fba8c61233ab4` |
| `src/media_tools_presentation.rs` | `7b769b7393c63669783bf915e1377e7db3898a6acc5178958d0e180960e3296b` |
| `src/media_tools_tests.rs` | `d7fc60ba2c39da1253b14bfd2c79d390ba304d69225470724ff36e39752a1965` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/analysis.rs` | `fb976ff1b6b6c3db45636234128bff27cd51b10aa91c99a8a048324062835437` |
| `src/media_tools_core/generate.rs` | `e8c8e0e76e4285545bb99e006e182103e04d8b1da5ebe266f58d0b098f7b15e3` |
| `src/media_tools_core/process.rs` | `d527517467619267f923cc9c4f38062ad32b29dddaa2ac2343762213b6cfbf30` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `7bb3f017810e3edc377fc0ada77c15e187129e2fbba44c3dcd362f84a261a3f3` |

### Final capture ledger

Paths are relative to `artifacts/audio-lab-component/run-d_nsijq6`. Exact reuse refers to the same relative path in `run-e7ufp96_`, whose full review and historical hashes are retained below. Every changed image was individually opened; no montage review was substituted.

| Capture | SHA-256 | Provenance |
|---|---|---|
| `captures/desktop-light-library.png` | `27b9df9a2decd6b1a8b0f3095455db59b2c418e71726aa5fe6b5b6272ba6ad44` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact e7ufp96_ hash |
| `captures/desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact e7ufp96_ hash |
| `captures/desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact e7ufp96_ hash |
| `captures/desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact e7ufp96_ hash |
| `captures/desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact e7ufp96_ hash |
| `captures/desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Exact e7ufp96_ hash |
| `captures/desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Exact e7ufp96_ hash |
| `captures/desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact e7ufp96_ hash |
| `captures/desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact e7ufp96_ hash |
| `captures/desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Exact e7ufp96_ hash |
| `captures/desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-top.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-controls.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-result.png` | `ad8090d1155fb6b84f76770c8259c3a2e1bbc020b85d52216bba742c2c62bd52` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-error.png` | `eec85193778be2846fdccd810f3c7b21cb0fbac62b7131d47c7e8b0184f3b7c4` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-busy.png` | `85647b7828f3c79cb91f92f2ca5e4c0bc7b457485ca9a43b749b4823153e8775` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-top.png` | `90f475f786217fc20469e5f6f9f6e081faf4a3c28b41365223f3d3a025c9f66d` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-controls.png` | `d8866543b081ee6ede14e31ec4c4902ba9425733566df19d065d576dba374ea6` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-result.png` | `fa15564390704fe80457efd3d61e08cd9acbe226f6f7eb1f56cccfb0d3ef215f` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-error.png` | `28232012c1fe06437311b2c9dfca90e3210b5a9f18ee2472981d394197e92ed9` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-busy.png` | `b3fa6b9c7edf9035c728147cbfdd128e1637bc3782f97788767417db935fdc4e` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-tone-generator-top.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-tone-generator-controls.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-tone-generator-result.png` | `e572b987fdb281294e238421dccaf819ddcc1d7d79dcf119e63a72b6cf0f3cfd` | Individually viewed final |
| `audio-lab-captures/desktop-light-tone-generator-error.png` | `b97dbffbfd6143cecad1a3a1da8ce820398efdca979010ff17d1886b66bc60ef` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-tone-generator-busy.png` | `f1257242893ab2f0628533ac65f9612a778f1373dca84c55aafe5d82cb4dc4fc` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-binaural-beats-top.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-binaural-beats-controls.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-binaural-beats-result.png` | `43b4e3f31ee4041be0c4221665910c8596fb49bcf8ad3fc1db5b0875134f50ee` | Individually viewed final |
| `audio-lab-captures/desktop-light-binaural-beats-error.png` | `5bc515567fdc47d65f1e156fb51a4cf7ff23e43a8a8a1d3f6d45092f1aacb954` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-binaural-beats-busy.png` | `b8c6be9fa6a8224b3ab11b037fe3610223c535c8f173ffbd2a15e0349dfcd454` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-dtmf-generator-top.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Individually viewed final |
| `audio-lab-captures/desktop-light-dtmf-generator-controls.png` | `bbca11133699c8570212831eda15cb64656cf97974ea12f7bf70126c3b5ef0b6` | Individually viewed final |
| `audio-lab-captures/desktop-light-dtmf-generator-result.png` | `5da7919250b7753dc158496031261a3ab1a7b5d707d13195c6027700c45ce617` | Individually viewed final |
| `audio-lab-captures/desktop-light-dtmf-generator-error.png` | `1e9289db07c5f2e38e4a28ff9f7aacee9bbdb8bfe50e72931ca0d54adc4ba7c4` | Individually viewed final |
| `audio-lab-captures/desktop-light-dtmf-generator-busy.png` | `39779c7c4317183f25395e3a7e87b4225d339d23ba745154790c14c4fe08049c` | Individually viewed final |
| `audio-lab-captures/desktop-light-frequency-sweep-top.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-frequency-sweep-controls.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-frequency-sweep-result.png` | `ed1239e05a8bbd54183b12d604b77e06fc2224bef1fbcbdd9507256f8e4b0423` | Individually viewed final |
| `audio-lab-captures/desktop-light-frequency-sweep-error.png` | `4b3537d8c89db8ae388444ff469c6f6814ff693765590f23a8e56c3283c4608e` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-frequency-sweep-busy.png` | `c096faeba2117a88c9434e67d73441283160433ef2b2e0ab34dee5d165acec6c` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-metronome-top.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-metronome-controls.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-metronome-result.png` | `11f605c7395011d33a4b30a7abbfea1d81f68ef9016de9316950667b0de51b62` | Individually viewed final |
| `audio-lab-captures/desktop-light-metronome-error.png` | `dd6079ae89fd8d38e46bebbe545cb126ec5eaea6c957a3c2adccbd69bc13d49b` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-metronome-busy.png` | `b703df95c51a00973cc4be090023d638890fee118170be7737505b4ae91f96e3` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-normalize-audio-precision-popup.png` | `18dd5e8854eb91fc8af84ffb8dc6429e9914491b8cb915198b6198f0091ff873` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-axis-popup.png` | `f5f100cf7781b45b18db3e73caab1e76468bf4ea2b5505a6326256d5e880ffb0` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-audio-spectrogram-quality-popup.png` | `50659c0697e0bbd0550efea209184185d9e555077a3e63804b8caa0120328df6` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-tone-generator-waveform-popup.png` | `c60089f11fa74728b65abf7e368e73e07e2c3ddd4326e8a4d8813d63a9af2ea3` | Exact e7ufp96_ hash |
| `audio-lab-captures/desktop-light-metronome-meter-popup.png` | `ad0578ac8f7f5816d38ef4aba55c00982504e3e7f586fd386b69954700e77404` | Exact e7ufp96_ hash |

## Historical run-e7ufp96_ review and provenance


## Scope and verdict

**Desktop component review complete, with minor findings below.** The reviewed run is `artifacts/audio-lab-component/run-e7ufp96_`, desktop light, 1100 × 780 at 125% UI scale. Coverage is **194 desktop states**: all **40 new audio-lab captures individually opened with `view_image`**, the changed library individually opened, and **153 exact SHA-256 matches** reused from the final [Media density desktop review](media-density-desktop-review.md), `run-eygsm435`. No montage or filename-only review was substituted.

The new set covers Normalize, Spectrogram and five generators, each in top, controls, result, error and busy states, plus five opened menus. The existing set covers the previous 23 tools and their menus, previews and density states. This receipt covers one half of the run's 388 captures; narrow/dark review is separate.

The coordinator reported 66 focused tests, 45 baseline + 52 audio + 81 video + 107 audio-lab independent output jobs, and quick verification passed. Those are separate behavioral/output checks, not conclusions inferred from screenshots. No native application, DMG or device playback acceptance is asserted here.

Review criteria use the six applied design skills—frontend-design, ui-ux-pro-max, taste-design, design-taste-frontend, impeccable and shadcn—adapted to native egui: clear task hierarchy, controls before explanatory text, compact utility space, bounded popups and a visible primary action.

## Findings

- The library now presents 30 tasks with distinct cards and Video, Audio, Generate and Inspect filters. Icons, titles and summaries are legible; the new Generate filter fits with the existing categories. Only the library changed among the old 154 desktop captures.
- Generator forms correctly omit the file chooser. Frequency presets, waveform, stereo offset, keypad sequence, sweep endpoints and tempo/meter appear only where relevant. All five normal generator forms fit their controls and calculated summary above the fixed Play/Save WAV footer. The stereo form explicitly distinguishes left and right frequencies and two output channels.
- Saved generator results show WAV metadata and an Open result action. Duration and mono/stereo values match their synthetic fixtures; the DTMF duration derives from its sequence instead of showing an irrelevant duration field.
- Normalize keeps source actions, target peak, track and precision together; preserved rate/channels and duration remain readable. Original/result playback is below the initial fold and appears after a short scroll. This is a density limitation, not a blocked action.
- Spectrogram controls and Update spectrogram are clear. The result panel separates the image, source measurements and saved-image action. The captured image and 1500 Hz measurement are synthetic fixtures: they prove placement only, not FFT accuracy, axes, palette or analysis fidelity.
- Busy forms disable edits while keeping Cancel task visible. Error messages preserve the fixed action row; the taller stereo error form needs a small scroll to see its last help line. No blocking horizontal overflow, missing glyph, clipped primary action or unreadable active control was found.
- All five menus are within the viewport. Precision temporarily overlays part of the footer while open. The meter popup shows 2/4 through 5/4 initially; 6/4 and 7/4 need menu scrolling. This capture does not independently verify those offscreen options. Blue native menu selection remains a minor accent inconsistency with coral primary actions.

## Minor follow-ups and limits

The DTMF sequence entry has a weak resting boundary on the white surface and reads more like plain text than the neighboring controls; an outlined input would improve discoverability. Generator result metadata inherits the generic “source not modified” caption although these tasks have no source file. Both were minor presentation findings. After completing this review, the coordinator authorized two scoped fixes: a resting DTMF input outline and a source-free generated-result caption. Those later edits are not represented by this run; their rendered acceptance is pending a fresh capture run. No source was edited while these screenshots were being reviewed.

The unchanged screens retain the earlier receipt's limitations, including the internally scrolling ordered Join queue and advanced options requiring scroll. Component captures use synthetic paths, reports and textures. They do not prove actual file dialogs, source permissions, speaker output, Reader transitions or packaged-app behavior. Actual processing correctness and cancellation are covered only by their separate test receipts. This review launched no application and played no audio.

## Captured source identity

Hashes below come from the completed component report. All report source hashes matched the working files when this receipt was written.

| File | SHA-256 |
|---|---|
| `tests/media_tools_component.rs` | `a721a31276a11bd7245f090214f3479837c5105886d08e7082388e82efda690f` |
| `tests/media_tools_component.py` | `3c01d53a6726a0d89c25bf06b4d1c192dcb97a533333f88990422233aa28bb14` |
| `tests/media_tools_smoke.py` | `952decd092e059372f1da22cef9e5059978c804c087b105ad5f8d6150b53cd69` |
| `tests/media_audio_oracle.py` | `e3508233ca0c16566d344b1eea3ad7accdc35c657f8532852c5210b5616768f6` |
| `tests/media_video_oracle.py` | `24c9c5a1ec0428030dce8a21442a9ff4a360e8968cb8927a073bb6b592b5d3b2` |
| `tests/media_audio_lab_oracle.py` | `4270c039478be9a448d3091ea15914b5fa4ed47b17d417a837832ac369194d33` |
| `tests/image_tools_component.py` | `bfce5ca892900167775ac85c979d48788c0c00a77ccedd6ea9e913470928710a` |
| `src/external_tools.rs` | `393ce8113df219b072db33bb18280db8757a3efc291545fd3c3c61717e735891` |
| `src/ui_kit.rs` | `a1e142e4861b76c50f0581f9d528694d2961c7391d61912eccb576b85547bb1f` |
| `src/workspace.rs` | `da9c7a826a6281cbfe63724637e3b5e5894fe39ea440d900680f77a232daf715` |
| `src/icons.rs` | `ed8eedbf709c390cfc94e7128324b4420f48cda9ea96c48b930fc1debf109f84` |
| `src/icon_data.rs` | `408b77f2522660b510802c3bd3825dd0a00b2803c827f18e8bf80ffa0b97b75b` |
| `src/home_fonts.rs` | `cc0d09a2e6f1b8d99df5b748762b6e4dc3db84cd95f5501e91a99f54136f2569` |
| `Cargo.toml` | `0046d7ec3f463b8fe6dbb13c1d1442da0f87101128940d52b5e74b299d32c47c` |
| `Cargo.lock` | `01a42d1bf67e58a24d345626f2bb4cf9aa9c18732c0adfec6a699938f2ceaa7e` |
| `src/media_tools.rs` | `855caf225383aa7d512c0b0a8ad8b9b2a988433a8cc5744075f23fdcc7ee3c49` |
| `src/media_tools_audio_lab.rs` | `4cd9c3e95520af52465462270a01b89462e71e909c3bc0e8013fc9ccfbcfca21` |
| `src/media_tools_audio_lab_tests.rs` | `164841b4096359aec30ae9ebfde08bfb2154add42739731f9e0dab74d05fe0a0` |
| `src/media_tools_config.rs` | `6f0103d530dd2f728ac682a5c88a6598a459ff469b8863f176a64b1241e018ec` |
| `src/media_tools_core.rs` | `17959b1f76e2abc81b7387739182484873c032fb3ba428d89a876fca628a98a3` |
| `src/media_tools_host.rs` | `8ce8e87b372b5a03cdaa1f881e98fcc4b253449e59837be4dc4a59e56eb37b8a` |
| `src/media_tools_playback.rs` | `79f93998d60a7a4a9f3d0b8dfff1509b6d8ef9e80e126cd0a45fba8c61233ab4` |
| `src/media_tools_presentation.rs` | `3efe4055f7437216dbf81c3c29dd0f472f942d4be40bdaa5a0bf72fa0bed1a6d` |
| `src/media_tools_tests.rs` | `d7fc60ba2c39da1253b14bfd2c79d390ba304d69225470724ff36e39752a1965` |
| `src/media_tools_video.rs` | `582b7b0eaffdf8392948a9445b4843b0421e1cac34d3ec26592305259af6cff6` |
| `src/media_tools_core/analysis.rs` | `fb976ff1b6b6c3db45636234128bff27cd51b10aa91c99a8a048324062835437` |
| `src/media_tools_core/generate.rs` | `e8c8e0e76e4285545bb99e006e182103e04d8b1da5ebe266f58d0b098f7b15e3` |
| `src/media_tools_core/process.rs` | `d527517467619267f923cc9c4f38062ad32b29dddaa2ac2343762213b6cfbf30` |
| `src/media_tools_core/tests.rs` | `cd92d34ad44944571eb517d21e207dd7dfd137d3be9060da1812da8009f8f417` |
| `src/media_tools_core/video.rs` | `7bb3f017810e3edc377fc0ada77c15e187129e2fbba44c3dcd362f84a261a3f3` |

## Final desktop capture ledger

Paths are relative to `artifacts/audio-lab-component/run-e7ufp96_`. “Exact prior hash” means the identically named PNG in `artifacts/media-density-component/run-eygsm435/captures` has exactly the same SHA-256 and inherits the documented prior visual review. Every “Individually viewed” row was opened as its own image in this review.

| Capture | SHA-256 | Review provenance |
|---|---|---|
| `audio-lab-captures/desktop-light-normalize-audio-top.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Individually viewed |
| `audio-lab-captures/desktop-light-normalize-audio-controls.png` | `f166a2f7cd4b2e1ab1a4432f88c93e820f187694c4e30a37b2204acc234e4905` | Individually viewed |
| `audio-lab-captures/desktop-light-normalize-audio-result.png` | `ad8090d1155fb6b84f76770c8259c3a2e1bbc020b85d52216bba742c2c62bd52` | Individually viewed |
| `audio-lab-captures/desktop-light-normalize-audio-error.png` | `eec85193778be2846fdccd810f3c7b21cb0fbac62b7131d47c7e8b0184f3b7c4` | Individually viewed |
| `audio-lab-captures/desktop-light-normalize-audio-busy.png` | `85647b7828f3c79cb91f92f2ca5e4c0bc7b457485ca9a43b749b4823153e8775` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-top.png` | `90f475f786217fc20469e5f6f9f6e081faf4a3c28b41365223f3d3a025c9f66d` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-controls.png` | `d8866543b081ee6ede14e31ec4c4902ba9425733566df19d065d576dba374ea6` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-result.png` | `fa15564390704fe80457efd3d61e08cd9acbe226f6f7eb1f56cccfb0d3ef215f` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-error.png` | `28232012c1fe06437311b2c9dfca90e3210b5a9f18ee2472981d394197e92ed9` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-busy.png` | `b3fa6b9c7edf9035c728147cbfdd128e1637bc3782f97788767417db935fdc4e` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-top.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-controls.png` | `d35964bc387c541ddabbe71e4ad6a461a8363b383136fd1979e60252794e6654` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-result.png` | `bd74044f55fc10fe7840a36d27c8f7a83acc8a6557f57c67bf4b3dd41544a201` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-error.png` | `b97dbffbfd6143cecad1a3a1da8ce820398efdca979010ff17d1886b66bc60ef` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-busy.png` | `f1257242893ab2f0628533ac65f9612a778f1373dca84c55aafe5d82cb4dc4fc` | Individually viewed |
| `audio-lab-captures/desktop-light-binaural-beats-top.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Individually viewed |
| `audio-lab-captures/desktop-light-binaural-beats-controls.png` | `d4bafc3632d053f20ea592dc10b98c6e3669feec2953acd8a219106e85eb9525` | Individually viewed |
| `audio-lab-captures/desktop-light-binaural-beats-result.png` | `f1cb5d5ae84cf42fb14df5154a621a29fc09c3dff8df613ef9ff34ce0a1cf3cc` | Individually viewed |
| `audio-lab-captures/desktop-light-binaural-beats-error.png` | `5bc515567fdc47d65f1e156fb51a4cf7ff23e43a8a8a1d3f6d45092f1aacb954` | Individually viewed |
| `audio-lab-captures/desktop-light-binaural-beats-busy.png` | `b8c6be9fa6a8224b3ab11b037fe3610223c535c8f173ffbd2a15e0349dfcd454` | Individually viewed |
| `audio-lab-captures/desktop-light-dtmf-generator-top.png` | `037579c4a1010a6704815eb4088fbf4d7652c5a00b34cc5333a8465c656c3277` | Individually viewed |
| `audio-lab-captures/desktop-light-dtmf-generator-controls.png` | `037579c4a1010a6704815eb4088fbf4d7652c5a00b34cc5333a8465c656c3277` | Individually viewed |
| `audio-lab-captures/desktop-light-dtmf-generator-result.png` | `d5f5c7c6ef40b965aa333b83b08e9d99c9a1191dba5007b7068fde083e67614a` | Individually viewed |
| `audio-lab-captures/desktop-light-dtmf-generator-error.png` | `0e66d3476671fe743807811a068ee4c9728cb8606dc25b0864a0a10db5268304` | Individually viewed |
| `audio-lab-captures/desktop-light-dtmf-generator-busy.png` | `8c38ac9a3b91d90ffcb29e8cbb09a48d89a8951dfa93a1f14547273986ec7bb2` | Individually viewed |
| `audio-lab-captures/desktop-light-frequency-sweep-top.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Individually viewed |
| `audio-lab-captures/desktop-light-frequency-sweep-controls.png` | `0f67fa9975d683aa6e187069fb1b54b66856c37add8f99400c817c219bebf6a0` | Individually viewed |
| `audio-lab-captures/desktop-light-frequency-sweep-result.png` | `2ba8be68eb8d1b97ebe9564593e02ba121f694c908109eae11aafb62bd264bdc` | Individually viewed |
| `audio-lab-captures/desktop-light-frequency-sweep-error.png` | `4b3537d8c89db8ae388444ff469c6f6814ff693765590f23a8e56c3283c4608e` | Individually viewed |
| `audio-lab-captures/desktop-light-frequency-sweep-busy.png` | `c096faeba2117a88c9434e67d73441283160433ef2b2e0ab34dee5d165acec6c` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-top.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-controls.png` | `3d20467a3b5b3eebe4aba4dd01381e30cccfee4b6be3144728f8579296130709` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-result.png` | `246cf5a762523160390ca79ba1943d0dea778829628ea16ed4fc8a1048962c14` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-error.png` | `dd6079ae89fd8d38e46bebbe545cb126ec5eaea6c957a3c2adccbd69bc13d49b` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-busy.png` | `b703df95c51a00973cc4be090023d638890fee118170be7737505b4ae91f96e3` | Individually viewed |
| `audio-lab-captures/desktop-light-normalize-audio-precision-popup.png` | `18dd5e8854eb91fc8af84ffb8dc6429e9914491b8cb915198b6198f0091ff873` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-axis-popup.png` | `f5f100cf7781b45b18db3e73caab1e76468bf4ea2b5505a6326256d5e880ffb0` | Individually viewed |
| `audio-lab-captures/desktop-light-audio-spectrogram-quality-popup.png` | `50659c0697e0bbd0550efea209184185d9e555077a3e63804b8caa0120328df6` | Individually viewed |
| `audio-lab-captures/desktop-light-tone-generator-waveform-popup.png` | `c60089f11fa74728b65abf7e368e73e07e2c3ddd4326e8a4d8813d63a9af2ea3` | Individually viewed |
| `audio-lab-captures/desktop-light-metronome-meter-popup.png` | `ad0578ac8f7f5816d38ef4aba55c00982504e3e7f586fd386b69954700e77404` | Individually viewed |
| `captures/desktop-light-library.png` | `27b9df9a2decd6b1a8b0f3095455db59b2c418e71726aa5fe6b5b6272ba6ad44` | Individually viewed |
| `captures/desktop-light-video-trim-top.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact prior hash |
| `captures/desktop-light-video-trim-controls.png` | `2eb7299128571eecc2bd8b4e19c9aba0af501f084adaa6ef84001b9effcecb34` | Exact prior hash |
| `captures/desktop-light-video-trim-waveform.png` | `143450f5c8dcbce5ee16b3decceca1c3b2b2dcb2ba23af6f32dcb4c956fa118e` | Exact prior hash |
| `captures/desktop-light-video-trim-result.png` | `f11db408ff5c05ba25eb7531ae516957346a5743ca47c093c4c0c3e2dab34810` | Exact prior hash |
| `captures/desktop-light-video-trim-error.png` | `322771c249cc9d6fe718ee26168c5d78019d4622ce3f02c87b4e311a83070802` | Exact prior hash |
| `captures/desktop-light-mute-video-top.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact prior hash |
| `captures/desktop-light-mute-video-controls.png` | `2dd2fa7ec350dbaa446126a8dad41bf065f2fb2a3bf87a6f461b2543047e0879` | Exact prior hash |
| `captures/desktop-light-mute-video-result.png` | `0870fe9e1c659e777e2a9aab1f326f207b9b3d54207e178139ed079214c650d1` | Exact prior hash |
| `captures/desktop-light-mute-video-error.png` | `e6020ec0ee745819fe58761a57ab35a5eef2e12e470128ecb708be586f41cba2` | Exact prior hash |
| `captures/desktop-light-extract-audio-top.png` | `a24a0256f08bb5977a7b4ac3ee7ec91cad65cd01ad45ae834267763a5b74f011` | Exact prior hash |
| `captures/desktop-light-extract-audio-controls.png` | `cd371ca091d66a6e8cbcbd72e6bc10b620a52955db31f30f0c1e84d47af76132` | Exact prior hash |
| `captures/desktop-light-extract-audio-audio-options.png` | `f9eb68a395dcfe5ea4e5016bb1ea8f6f721e5a9bfa144c4e2332832f63a2e7d9` | Exact prior hash |
| `captures/desktop-light-extract-audio-waveform.png` | `efe0fc7813f109112f0d3be07cb556ee626d127c6016e44806b9cfb3225ecd1e` | Exact prior hash |
| `captures/desktop-light-extract-audio-output-options.png` | `608e29fa1b94733902c940ad729407d91fce2f109e0e2bb1dda03d9e212871e7` | Exact prior hash |
| `captures/desktop-light-extract-audio-result.png` | `c474e469b6a1ac1ab82e8a43ef294fd6eae69133b1bdf93a7aab4850c9c4395d` | Exact prior hash |
| `captures/desktop-light-extract-audio-error.png` | `32e3550583f295607adef3119fc3afd12b4220a13c71251af07d6e5ea4cacf9e` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-top.png` | `66f1d38344ae93c7d777f39a5e2a9e0fff5bc977f3123d10729672ab0181ebc5` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-controls.png` | `eb0958a0824ae397cc27785ef705eb2c6e43a459957d34f153df553d8a98c0b2` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-audio-options.png` | `33f356362e7fa940b61b9151992db719c7d6f7b37c4e07f7e9de4591e8ae00d9` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-waveform.png` | `7e9be22ffa79437d9ba65d4f29228f3a23f1bc30329644e6d05e756559076834` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-output-options.png` | `a1c440a4064dca8af578dbdd15ea87c58f9d0e44f39b298defc842a5b2bd54ab` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-result.png` | `2bf3d11a5c4d990fd7d6902aea80b120db35777fb20aff08acee11a1ca07bf46` | Exact prior hash |
| `captures/desktop-light-audio-trimmer-error.png` | `e8ae09b93439f0675b2613dd859e9cc16244fe981ff1e025c7903d5e6be329ca` | Exact prior hash |
| `captures/desktop-light-audio-joiner-top.png` | `d464d654b1541ff7f36a8d515352665ab6178c76399b58bacaaa8a77e4bbfb59` | Exact prior hash |
| `captures/desktop-light-audio-joiner-controls.png` | `7780178232c673f05e3b5c92b4ff78acbe122cad84cd981e852dc3ea23bfa4ff` | Exact prior hash |
| `captures/desktop-light-audio-joiner-audio-options.png` | `ebf4f6e37763cc80c29d6f61cb5bd25a40dc67f3d78231cc7fc07201882eb515` | Exact prior hash |
| `captures/desktop-light-audio-joiner-output-options.png` | `3048ec31b90f4909a95744fdc5cf05db965caebee64fbfb834689c2aad32ab48` | Exact prior hash |
| `captures/desktop-light-audio-joiner-result.png` | `7ac6edf3dd3e6377531e3ea97f632ec4cdea4bca9cb662ad325c039010b681fc` | Exact prior hash |
| `captures/desktop-light-audio-joiner-error.png` | `b215cdcd54c8d344b398749733b4d457471c9663fe2762e5b7c93ba8e1f49e50` | Exact prior hash |
| `captures/desktop-light-audio-volume-top.png` | `47827f40bbabef53b0f2b0523479070de333e2de98b9d4411f0881fb636a053b` | Exact prior hash |
| `captures/desktop-light-audio-volume-controls.png` | `7052ff748cc719a07cf590eebb66b882e7cb2052e99f27b431b63d4ab0682c58` | Exact prior hash |
| `captures/desktop-light-audio-volume-audio-options.png` | `8782f1cacc40f5d65f8ea3f01647bb7dbcd3fd183ba127353f4e12fa836c6b2e` | Exact prior hash |
| `captures/desktop-light-audio-volume-waveform.png` | `6f9e34b089b9cb9bb43ec6289dfa06e031a6fb4e969eaed987236146d6c00033` | Exact prior hash |
| `captures/desktop-light-audio-volume-output-options.png` | `89a7b2df3e2cbafbc60926cff187223a1ebf579fb9578f45e4c658e5d006ed33` | Exact prior hash |
| `captures/desktop-light-audio-volume-result.png` | `84743b81732dccdc681fced2684f152864b36d75c419dc61c2054c7224a52a11` | Exact prior hash |
| `captures/desktop-light-audio-volume-error.png` | `7cfa57b427c357cd80b076657b85c9815372c78e9bad47ebd192e5693d8d86f3` | Exact prior hash |
| `captures/desktop-light-video-inspector-top.png` | `44bec3b65af4fffae4ca0fedd5f5c7bebac3493469d7fe1e4d10796384d3e7d5` | Exact prior hash |
| `captures/desktop-light-video-inspector-controls.png` | `de7a0ad6cb0756964df3d4560353b32ad9abad391b8daa24f0f149ec585ff1e1` | Exact prior hash |
| `captures/desktop-light-video-inspector-frame.png` | `204258601438a678f6f8d7ef66362d7ae13406f3822739b0e54c49d856065017` | Exact prior hash |
| `captures/desktop-light-video-inspector-result.png` | `9a8e4a53816c6a1d76532fa0e9f2d54bbad12469663cd48bf1b24fc1a7ecd3d3` | Exact prior hash |
| `captures/desktop-light-video-inspector-error.png` | `4e4427bb039f4d93c27dbde8b03dd71d0d7227274e7f8acecb5c8fc72c167dc3` | Exact prior hash |
| `captures/desktop-light-audio-fade-top.png` | `8d1773308452f55d8a32614475cccdd8546b6f5bb63c85aa71771679de3bf496` | Exact prior hash |
| `captures/desktop-light-audio-fade-controls.png` | `d1acc5799610e35ba32bc78ec55693ae15d9e81648f32b704929b3866800abb8` | Exact prior hash |
| `captures/desktop-light-audio-fade-waveform.png` | `c37df9f1d301636eb75fe15c40c37a9801f43ef8b1cde34cf819d0bc4edfa03f` | Exact prior hash |
| `captures/desktop-light-audio-fade-output-options.png` | `c0c93504b03f9339eda4b7748d2bbee33921ae095b8d2641019516c6eda35a0e` | Exact prior hash |
| `captures/desktop-light-audio-fade-result.png` | `4e93fdd3d67eb559b5beebc8fefad099bda6a4ca3f41e02e5b58617eca38cc63` | Exact prior hash |
| `captures/desktop-light-audio-fade-error.png` | `8c2af01e618ab09b8058481ebe1cde1db02ed0d694b484e347fc63fc2425af56` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-top.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-controls.png` | `cea511ecb49a96f95302219131a60ca3510b3ad6240d8ce2ec548f4d9e83df71` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-audio-options.png` | `4c53feb9430b07292dead00d3bd896ecb3d9292834087f83cbe46e7269bb54e2` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-output-options.png` | `2f913e525a1c2bc665e96a562cc1171b2465933dfe411c3a9db9ab84fd9ac88a` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-result.png` | `5573a610eddfa07afbd3f2516bbd1d9b7d122a648485d80054fd5c5af19baacf` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-error.png` | `f60f466a7750dde141e47535e4f6cd8f50ff97659c50065904308388496f3684` | Exact prior hash |
| `captures/desktop-light-audio-inspector-top.png` | `21a5534cf5062eba6c09891e218e89f50166f1b635eb3907e1e225687c979f97` | Exact prior hash |
| `captures/desktop-light-audio-inspector-controls.png` | `ed6676b55e925bb6be6494cc19573d5357f54e55881c8a3c5518f4cfab4300b7` | Exact prior hash |
| `captures/desktop-light-audio-inspector-waveform.png` | `a73ab82ad18b9fa1e3f1a9206085bfc7124ce61df2827be95e2ab07fd24c98d8` | Exact prior hash |
| `captures/desktop-light-audio-inspector-result.png` | `df66bd43af319ab7d4972e3e9ca8661b27949a978bab6c8979cf149f5fb59072` | Exact prior hash |
| `captures/desktop-light-audio-inspector-error.png` | `991eccc3c55c96fa49471609333537a7ed8adaf692e6d0398df645914f913584` | Exact prior hash |
| `captures/desktop-light-audio-waveform-top.png` | `0a91ff053e6629fcf91b079ecdfc27b5a16580e1f9e2bbac3fb5da7ab91bc360` | Exact prior hash |
| `captures/desktop-light-audio-waveform-controls.png` | `c74208c62a7e1fd46589168ca5a666c9763a6d1ef60b3bea7e197d65e0ae4c57` | Exact prior hash |
| `captures/desktop-light-audio-waveform-waveform.png` | `fc63c3998c23a54feb38947edcc3572a494a69393cfc2b6b5fb678af1bec8fba` | Exact prior hash |
| `captures/desktop-light-audio-waveform-result.png` | `e7fb9fd9a3885d7f3997c7ceb5ed3d93b9e14dcb5e424259345e812793192363` | Exact prior hash |
| `captures/desktop-light-audio-waveform-error.png` | `0294cf448dd585a1af4a9e0f39d541374a434420cc27708b8d0db86c10973404` | Exact prior hash |
| `captures/desktop-light-audio-converter-top.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact prior hash |
| `captures/desktop-light-audio-converter-controls.png` | `575f6bf62bcf7f564fb0ad1142e8770deac8d8b09b9b9f74a34138f186a3f419` | Exact prior hash |
| `captures/desktop-light-audio-converter-audio-options.png` | `286d0aa0acd61314990d742f6905c65904958dccd9c7e9f4541e6a4b720f8fef` | Exact prior hash |
| `captures/desktop-light-audio-converter-output-options.png` | `4e5c5af82800d722c95be08f4d18b2db62d7055bf36cdd4dec5062e79eeb7684` | Exact prior hash |
| `captures/desktop-light-audio-converter-result.png` | `e11980947341b2f2a100d9eb302da060481670748b3fd070aa80f3ad7f21b310` | Exact prior hash |
| `captures/desktop-light-audio-converter-error.png` | `4de88df2448cadad17ccfb43d1c5f5cf8283693ea31e071fb7c38e5b46e7546c` | Exact prior hash |
| `captures/desktop-light-audio-speed-top.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact prior hash |
| `captures/desktop-light-audio-speed-controls.png` | `bf63819d7bf47d9f5dd351e376a52b7f12a53603e2d662e5a419993bb85d5601` | Exact prior hash |
| `captures/desktop-light-audio-speed-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact prior hash |
| `captures/desktop-light-audio-speed-output-options.png` | `5074ea83f5fd00f6dd18d16fe6929b6e8c4351efb8bc0b71462c9f83594b0383` | Exact prior hash |
| `captures/desktop-light-audio-speed-result.png` | `6a48b0fbc27da96cc0fb24e234a583f8a6122790186024ad37afd417d22dfe8c` | Exact prior hash |
| `captures/desktop-light-audio-speed-error.png` | `fafc6c2e66ff0e455d1ada05f0dfa7a85864f0195de970dd84a811ea3a9cc78d` | Exact prior hash |
| `captures/desktop-light-audio-tempo-top.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact prior hash |
| `captures/desktop-light-audio-tempo-controls.png` | `3d744a8affc1777e432499b678491e3a879e427f34181870628f917e813d59d3` | Exact prior hash |
| `captures/desktop-light-audio-tempo-audio-options.png` | `63d6e3e63ca8b49f0a01fe528fb8043c184afba79dfdfd0a222dd391e921a1e9` | Exact prior hash |
| `captures/desktop-light-audio-tempo-output-options.png` | `2d36e756dd8139ae090c83c4170c437e6198a7620c7312a6d224c9bbc2bbf4f4` | Exact prior hash |
| `captures/desktop-light-audio-tempo-result.png` | `9e64a79b1e8b2ed0f1f4038764f674e65c6543b63bfa56e218e944de6b914278` | Exact prior hash |
| `captures/desktop-light-audio-tempo-error.png` | `74e43effd4e72a98b1f1bef9df8c17fea12fa048fc7861230bfd42daba3fff99` | Exact prior hash |
| `captures/desktop-light-audio-pitch-top.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact prior hash |
| `captures/desktop-light-audio-pitch-controls.png` | `1c2d33ab9c2c2be9be9cdab31a806f65644a573213d8bfa6ed7f689b58a238a8` | Exact prior hash |
| `captures/desktop-light-audio-pitch-audio-options.png` | `4a9242463732c07c1dcc19ac238d58d3e0196a0c72277c1150bb051642a088ca` | Exact prior hash |
| `captures/desktop-light-audio-pitch-output-options.png` | `23f45c4d4a6dafc4f1868c4b275ed7e4bef63bc2440f8c47a5cd1a0e08c0176f` | Exact prior hash |
| `captures/desktop-light-audio-pitch-result.png` | `714ce486da532e8e188bf24aaca542f617e6843a73ef4328558933d8edad8153` | Exact prior hash |
| `captures/desktop-light-audio-pitch-error.png` | `8595fab24ba3d0600ca3dedc3db313ffe1bc164e37a6066b0223f4688391653a` | Exact prior hash |
| `captures/desktop-light-video-resize-top.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact prior hash |
| `captures/desktop-light-video-resize-controls.png` | `9e3b4f95ab30b040781b1c06a58dc3cd05c15acd3c30c7eb276fbdca49611bdb` | Exact prior hash |
| `captures/desktop-light-video-resize-more-video.png` | `8aab9dee5913a87a295e17c8bea7e8c91b3cc35507914ffcfb154431bd2393ee` | Exact prior hash |
| `captures/desktop-light-video-resize-video-preview.png` | `ddba60f6a66cfacfcb4d192424c5d5b39dd555e3763266ebf879d48bf2b79ff7` | Exact prior hash |
| `captures/desktop-light-video-resize-result.png` | `d468b5b0dce8772bc8466a86ffe9c88d43a483c9630b0dfd7a8d46dc1301a037` | Exact prior hash |
| `captures/desktop-light-video-resize-error.png` | `84e87833712048f44bb74e4592a3f07b4289c4e9d67257b1dcc3e5ccd5d25fb5` | Exact prior hash |
| `captures/desktop-light-video-crop-top.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact prior hash |
| `captures/desktop-light-video-crop-controls.png` | `506eefb4893a614a90b4461277f835cbd8f386da77e72bd340447cb276132288` | Exact prior hash |
| `captures/desktop-light-video-crop-more-video.png` | `0f637495a3b327be95cc67e74e4d63ab0c25ef0e208d029d198cbde26a1993ce` | Exact prior hash |
| `captures/desktop-light-video-crop-video-preview.png` | `034f40936517c0ca733c2fe5ec34b94ef0915788e4c7288acdb78153b263e2d9` | Exact prior hash |
| `captures/desktop-light-video-crop-result.png` | `43d2e8c580a1b6d3347af96a0a1f3326dd9149639f7f1f8fc5a29118a8e7c524` | Exact prior hash |
| `captures/desktop-light-video-crop-error.png` | `d8eb18adf5da2c0a12e04cf446038bc4c2fdecf505ac2a46fa7d7dcc6193d258` | Exact prior hash |
| `captures/desktop-light-video-rotate-top.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact prior hash |
| `captures/desktop-light-video-rotate-controls.png` | `1144f856a67ef65d3fbd9378e694be4796c3ce7918dee1c8a8ade00476b76187` | Exact prior hash |
| `captures/desktop-light-video-rotate-more-video.png` | `4938f05eb07977cb4838198f084d1180957f17ad33b98d659996ed84e39d575f` | Exact prior hash |
| `captures/desktop-light-video-rotate-video-preview.png` | `020d9ccf389b5709ad39216df71f35ef5f5d3a25f6a28a2d403a6a67a87d8794` | Exact prior hash |
| `captures/desktop-light-video-rotate-result.png` | `71ea396c939055791ccdbbc49fe733888876727a7a4ef04ea1cea94d9bd1fa01` | Exact prior hash |
| `captures/desktop-light-video-rotate-error.png` | `85c413d4e7beaa73454be1248b7574a94130c1a37e147a1a031304c007da8080` | Exact prior hash |
| `captures/desktop-light-video-speed-top.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact prior hash |
| `captures/desktop-light-video-speed-controls.png` | `8fe4eef6108acaffc174060b00f89704e829cf45d7b4dc23901485e6e9c53e99` | Exact prior hash |
| `captures/desktop-light-video-speed-more-video.png` | `3f07b98620296a20730be427edd56e8b252d891b7a8ac27e85476d71c9d77420` | Exact prior hash |
| `captures/desktop-light-video-speed-video-preview.png` | `5bb1c052c38b2e48a5129b2e00ba5cd282711f7ebfb0b3d82ee7f0cd686424ed` | Exact prior hash |
| `captures/desktop-light-video-speed-result.png` | `717fe35b17296799bc3ef1993a287f21cace01a94988460ab91d65dd1a8f50bc` | Exact prior hash |
| `captures/desktop-light-video-speed-error.png` | `13008252bcd27ff63b2af2cddee4541bed2ac47226d8e66081178b188cfe8cf6` | Exact prior hash |
| `captures/desktop-light-video-converter-top.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact prior hash |
| `captures/desktop-light-video-converter-controls.png` | `684d59c8d37b4cce7664cb1452e56d2762b99d8e2b28ec8208a04c8d50ff0683` | Exact prior hash |
| `captures/desktop-light-video-converter-more-video.png` | `af48e7a4cb2c8b1e69f2228f9c21b5aacd28a99dfdd44c2facbb9b8390ee25d7` | Exact prior hash |
| `captures/desktop-light-video-converter-video-preview.png` | `104a9a20a09109d0e11c3b8a2b8438b6f759a304f8aa4b7500819218c3680fbe` | Exact prior hash |
| `captures/desktop-light-video-converter-result.png` | `676f229ef094f2ef84f11f13fe87bdef1f9a26018819ddf75d9fb559ab537529` | Exact prior hash |
| `captures/desktop-light-video-converter-error.png` | `c976d95ad5032956540e1079e33576478898616637f0d3cbce1a57d5bb67c6ef` | Exact prior hash |
| `captures/desktop-light-video-compress-top.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact prior hash |
| `captures/desktop-light-video-compress-controls.png` | `17086507053806651721e940327373b5706939557bea1bbb5ebf58659863502b` | Exact prior hash |
| `captures/desktop-light-video-compress-more-video.png` | `77a98b30f1f0ae522c29784645d880ce80b7a7c0dc0bd09bfb92c708147874bb` | Exact prior hash |
| `captures/desktop-light-video-compress-video-preview.png` | `58f9ff647ab62f6d9b26fa219337b493adb7d55accc386eae75fb1f93fd814e7` | Exact prior hash |
| `captures/desktop-light-video-compress-result.png` | `9304469d4de48e344bce04f171433bc4c9b77c82fb26856d4753a74d6761bda7` | Exact prior hash |
| `captures/desktop-light-video-compress-error.png` | `adf6c979d7138f49c714aa6b11ae3b4b27517f759a36f03f067060161c80a655` | Exact prior hash |
| `captures/desktop-light-video-frames-top.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact prior hash |
| `captures/desktop-light-video-frames-controls.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact prior hash |
| `captures/desktop-light-video-frames-video-preview.png` | `0401761fc3526cc4130a100f2bd55d269533bf56081bf85f1d9a49d703d49e56` | Exact prior hash |
| `captures/desktop-light-video-frames-result.png` | `91100c4ebbd898a0ba63ad218e64d2fdea60f8a614f89862526d6dc19f256843` | Exact prior hash |
| `captures/desktop-light-video-frames-error.png` | `6a1467f724fa48af61a757d9a505fe7fcb72e8679e6195cf1965ccc1f6b1ec4f` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-top.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-controls.png` | `58f376b1431d9fdc34984d352d74c0ba23b85c8c106641b4ba1b12faa3c3d8fe` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-video-preview.png` | `c55fe104b8e942b7ddbd6013c40f06933267db4c2efaf48cafafce10e2c16046` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-result.png` | `1a6b62e968b9c29ac2483a0c4442b1e3372001414c19755852f90b3c14b371aa` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-error.png` | `d261df7a32f1b08a5f6eb0cbfcd582afc1598879dbea612897a71f674cf85909` | Exact prior hash |
| `captures/desktop-light-extract-audio-track-popup.png` | `25a470525506b85cca855b1b2e69120f1b5c1f26432571319da360783d178697` | Exact prior hash |
| `captures/desktop-light-extract-audio-format-popup.png` | `2d16aeda96a3aedaf2216918ed70ce463a35b11a1879f36ea3b3f37a3b7be6dc` | Exact prior hash |
| `captures/desktop-light-audio-converter-rate-popup.png` | `ad54118a18f0d442d9ea68704cb1b7f77292ec247bbd9200f22c87ed4ea11e32` | Exact prior hash |
| `captures/desktop-light-audio-converter-precision-popup.png` | `36c022d1675e73542f4fd5c24212e943b30c6449bc2cadb4e787a62313aa3ac8` | Exact prior hash |
| `captures/desktop-light-stereo-to-mono-channels-popup.png` | `b77f71168f1b7e92cd2f65f3cd73e021b66b5ab014bfc9b3ab522ca63e5f3af6` | Exact prior hash |
| `captures/desktop-light-audio-inspector-save-popup.png` | `38bfed90e9981928a625d9b9b361fd18dabe04715eec3979ce89e498481f8011` | Exact prior hash |
| `captures/desktop-light-video-crop-crop-popup.png` | `7b28640878f26fc9ec1e8aa91bdb137a9dbc59e946cb559dc6fd7abeb4e54e59` | Exact prior hash |
| `captures/desktop-light-video-rotate-rotation-popup.png` | `53e4c9b690d46c39307342dec43e85310a4d21436647588c89f93a002abf2def` | Exact prior hash |
| `captures/desktop-light-video-converter-video-format-popup.png` | `88f4ba3473d32b881a954c61afba1469b7f6a8903a377dadf9e2c1072215e581` | Exact prior hash |
| `captures/desktop-light-video-compress-quality-popup.png` | `ac8b1f0387b356d53f205ed74bea3c7b688c3ac2cd13076edbd0240532dfa749` | Exact prior hash |
| `captures/desktop-light-video-frames-mode-popup.png` | `369da21325121a94296edd38884849ff3cc06d1413b6f888a934551af277b264` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-image-format-popup.png` | `f7b4eb4f72639a1d5d8787dc4bdb8ea41ba102c2c339d8b2599c24cb1582dc4e` | Exact prior hash |
| `captures/desktop-light-video-converter-fps-popup.png` | `637564f20d5531fe3215545103223462f47eb04767a47e80bace67c988a828e3` | Exact prior hash |
| `captures/desktop-light-video-frames-many.png` | `29d37ac96213b08a4ba756864ad9b49da409e6c0c799eed56f9d94f675e70f03` | Exact prior hash |
| `captures/desktop-light-video-frames-png-selected.png` | `6caa908603e431bb40239f8c755361ced25bddd9d722ce573f90741592de7a4a` | Exact prior hash |
| `captures/desktop-light-video-thumbnails-png-selected.png` | `7ad695e057014e7cf9c633e203df2c614002d9142f9640a99582c954e503c712` | Exact prior hash |
| `captures/desktop-light-audio-waveform-foreground-popup.png` | `890afb38de481b8cad694b9128a49423416a9b7ff79962967a544af018e4b435` | Exact prior hash |
| `captures/desktop-light-audio-waveform-background-popup.png` | `ca836d383aab377f7745c80111193104b3acc94c74d89fb65efb2528c0340880` | Exact prior hash |
| `captures/desktop-light-single-source-density.png` | `dd84d2a8effaa74b4e1e2bab2a70a534c1b1c298e16c4757e52fd35f9f784088` | Exact prior hash |
| `captures/desktop-light-join-busy-density.png` | `b46be3f316397a2ecb70aed6a22dcc0738258b728383336708f8a1fa039ebcc0` | Exact prior hash |
