# Audio finish narrow visual and output review

## Final UI-only review

**No blocking layout defect observed; accepted with the remaining polish limits recorded below.** Final source-matched UI run: `artifacts/audio-finish-component/run-86r8smo4`, reviewed 11 December 2026. Its **79 normal component tests passed** and 426 images rendered, including **213 narrow images**. Eight changed/new narrow images were individually opened; 205 others reused the first review only after exact SHA-256 equality. The first-run review and 212-image ledger below are retained as historical evidence; the final 213-image ledger is at the end.

The new `remove-silence-silence-settings` image visibly covers all three labeled sliders—quiet threshold, minimum quiet time and padding—with the fixed action row intact. The new keyboard regression edits each slider on desktop and narrow layouts, verifies its corresponding parameter changes, preserves other settings/sources, invalidates the saved result and starts no processing/playback job. The saved-result image now visibly reads “Removed 2.00 seconds across 3 pauses.” from actual result metadata, wrapping cleanly above duration. Both normal tests and the capture assert this summary is visible.

The first-run factual wording mismatch is resolved: the help now says quiet runs “meet the minimum.” Reverse audio now explicitly describes reversing the whole track, including silence. Changed controls, popup and busy/top states remain contained and readable; fixed Save and Cancel actions remain accessible in the captured viewport. All three precision choices remain visible within the popup.

The earlier unpictured minimum-duration limitation is resolved by the additional screenshot. Other caveats remain: source cards and longer forms require scrolling, helper text is small, noise result metadata is repetitive, and dropdown/form accent colors differ. This review does not establish physical pointer/touch behavior, audible playback, native host integration or package acceptance.

The final run is **UI-only**: it reran normal tests and captures but reused all 340 independent output cases and both 300-second generator benchmarks through **17 exact engine/exchange/oracle/configuration source hashes** plus dependency hashes in its report. The actual numerical audit below remains bound to the full run `run-567yk029`; no claim is made that those outputs were regenerated during the UI pass.

## First-run verdict and scope (historical)

**No blocking layout defect observed in the reviewed states; accepted with the limitations below.** Reviewed 11 December 2026 against `artifacts/audio-finish-component/run-567yk029`. This is component visual and independent numerical evidence, not native-app, audible, Android, DMG or package acceptance.

The narrow profile is 360×640, dark theme, 125% interface scale with host spacing inherited before local density overrides. All **18 new Audio finish captures and one changed library image were individually opened with the image viewer**. The other **193 historical images** exactly match SHA-256 hashes from the individually reviewed/reused ledger in `docs/testing/audio-lab-narrow-review.md`, final baseline `artifacts/audio-lab-component/run-d_nsijq6`. All 212 filenames and hashes appear below. No montage or representative-screen inference was used.

## Observations

- The library displays 33 local tasks, separate category filters and clear cards. The visible header, search, filters and first two cards fit the narrow window.
- Noise generation has no source chooser. Noise color, Advanced seed entry, volume and saved duration have distinct labels. The expanded seed input is legible and contained. Play and Save WAV remain visible in the fixed footer, including the scrolled settings and saved-result states.
- Reverse audio and Remove silence retain the filename, Add files, Open source and Remove as separate contained targets. Settings and results form distinct panels. Reverse duration stays unchanged in the displayed result; Remove silence shows the shorter output duration separately from the source duration.
- WAV precision and Noise color menus remain within the viewport; all three choices are visible and the footer remains visible. Selection contrast is clear. Existing automated tests cover popup bounds and Escape dismissal; these images alone do not establish pointer selection behavior.
- All three error notices wrap without overlap. Busy screens mute editing/source actions and retain Cancel task. No horizontal overflow or lost fixed action was observed in these captured states.

## Remaining polish and evidence limits

Source panels still occupy enough vertical space that lower settings require scrolling. The selected Remove silence top/precision snapshots do not show its Minimum quiet time control fully; complete behavior is not inferred from those pixels. Noise duration and expanded seed require the scrolled controls state. Scroll-edge fades clip content intentionally at the viewport boundaries.

Helper/footer copy is small; no WCAG, touch or physical-device accessibility certification is implied. Busy progress occupies more footer height, though cancellation remains visible. Noise saved results repeat duration/rate/channel metadata. Dropdown selection uses blue while forms use coral. These are nonblocking density/consistency follow-ups.

One factual help-text mismatch remains in this run: Remove silence says runs “longer than the minimum”, while the numerical contract includes runs **equal to** the minimum. This is queued for a wording-only correction to “at least the minimum”; the passing exact-boundary oracle verifies the intended processing behavior. No production source was changed during this review.

## Independent numerical audit

The actual `audio-finish-oracle/responses.json` contains **55 outcomes: 32 successful outputs and 23 expected errors**. The oracle status is `passed`, and its assertions ran beyond job status: exact sample/frame reversal and double identity, channel/rate/precision preservation, Float32 headroom, retained-frame silence cuts and metadata, strict adjacent-float threshold behavior, no implicit fades/gain, full-output preview prefixes, seed reproducibility and independent periodogram analysis all passed.

Across seeds 0, 1 and `u64::MAX`, measured noise slopes over 125–4000 Hz were White −0.042 to +0.103, Pink −3.089 to −3.000, and Brown −6.033 to −5.881 dB/octave. RMS ranged 0.15586–0.16238; largest absolute mean was 0.02263, and measured clipping fraction was zero. These finite synthetic measurements meet the declared tolerances; they are not a claim for every seed or a therapeutic effect.

All **15 original source hashes** were independently rechecked after the run and match. Every retained evidence-file hash in the oracle receipt also matches. Existing destination sentinels, failed-output absence and staging cleanup were checked by the passing oracle. Three pre-cancel cases returned at 0 ms; cancellation during reverse returned at 29 ms. Evidence listed by the oracle totals **19,511,786 bytes**, below its 24 MiB cap. Its explicit reserve was **3,221,225,472 bytes**; free space changed from 4,228,542,464 to 4,208,566,272 bytes and stayed above that reserve. The parent component runner retired its completed test executable without touching the dependency cache.

Oracle receipt SHA-256: `ef45f6d9c721898f7a914f96a492d4e8a69ae96b56cfa49643a422360540feeb`.

## First-run image ledger (historical)

Paths are relative to `artifacts/audio-finish-component/run-567yk029`. “Exact baseline reuse” means byte-for-byte SHA-256 equality with the same relative image path under `artifacts/audio-lab-component/run-d_nsijq6`; its prior review and limitations remain applicable.

| Image | SHA-256 | Review method |
|---|---|---|
| `captures/narrow-dark-audio-converter-audio-options.png` | `81036ab9e80096e1b6fce8598788f7a6428e0a674b8ef2a65d95c407ea700c1d` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-controls.png` | `ca67a0fc847a7bb478cf6988bb4f10b76e5916a2ea30d5f95ca72b10ad29028f` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-error.png` | `c67967155e1d22de527392b3f3cb67dca23bf14aa56c1bc70e3eb6f0883f397c` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-output-options.png` | `600b165cf0973ee6936f9d1e30f79e47a142a83b85f0f7a33e132c39fff41242` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-precision-popup.png` | `7669e299b5be99b9fc43548c7d4654fedef6f00935c91a3af746d4832d11d320` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-rate-popup.png` | `4dc0118e5c9203bf8ee2912d90731c1eb7e04bdae95daf1d85d90adb61f92bec` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-result.png` | `04705bcc393f50bb3b498a547fde0e25b794fcb67b263c482da298c40c942c6d` | Exact baseline reuse |
| `captures/narrow-dark-audio-converter-top.png` | `924c9466dcab387fee5ec81df7b39e65894a24a4a031aed6138c58c577427bac` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-controls.png` | `b32f999d64796d41b87f3f110e76f51563da588bfbc31295e73d4e232b1641df` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-error.png` | `9fc3ebb98cc589a196f57585a4dda3032e2f2c0aa4e12b53a487e21e8a8bcd8f` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-output-options.png` | `e635311cdf778d790223a40f2f19e2656821b370a19e92b4e82d3f1ea9adae49` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-result.png` | `88e9c352adf038b190e265de673b02650623da992edefdca6089b4cf01673e9e` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-top.png` | `345cc0b7ea1d2543cf7b663e13fec79de9365e9cc3b6d774585e516f6bc9df1e` | Exact baseline reuse |
| `captures/narrow-dark-audio-fade-waveform.png` | `df4c7ecf8006b89ef6c341a710acfa0a68c749570e8e3f817f058840f7cdb47e` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-controls.png` | `39321a27062f7a0db1f89448b83821b092a2aac692d3db6774eb26c74f5eeb78` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-error.png` | `9186eddf51b6f1502ee5d1b8ccffd65be4b7ad47ee3e518ce707b59615f85b34` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-result.png` | `e99bdefb58ed8675eba8628e3d8bff35f0751a348cb28104e5b9e97300b70b1e` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-save-popup.png` | `fe96e79a075f6d84a524ecbd7662782c9ef85e3ea8ce34cb0514823f0be3931a` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-top.png` | `f8001b7cf7dc022b51aaeb02296b035d3c05ec50c8819d500e1d8ca86cea38e7` | Exact baseline reuse |
| `captures/narrow-dark-audio-inspector-waveform.png` | `665d09c1bb5ebdb3a32715c93229955cb1f4fbade50b7cd1d05567d2d71fc283` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-audio-options.png` | `6df97e64a40fe85d6db593a2e95f4b8f2f912e314e6f5971f65cf7964fbc0978` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-controls.png` | `7bfd0f9a7e2d73a8ec6c32248cc5f65072cccab7d0a8751aa2bda89f2189414a` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-error.png` | `8a75ea77a422ae99ed91d2a9537966a82bebff95f218c67beeedd3dcda7c81a4` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-output-options.png` | `aa251dcc09e59eb7f0f132511dda792cf1cc15e7a84f5bd4126eaed609815c00` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-result.png` | `6db36a8f6990a17267c270b0662fdfc8520a750ed0252cac9507f13888c85b8b` | Exact baseline reuse |
| `captures/narrow-dark-audio-joiner-top.png` | `99c96a1e29be879cf03cd53566905f3ed5932906c243bbd55135ea52c65aa771` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-audio-options.png` | `878a54d366d571b174352cdbc905356470f4314157878b71d88063b2b375feb5` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-controls.png` | `27c5aeb059a416a71f3da9a4a9ef67b6bb74184ad65550f70364f6c5a944ba9a` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-error.png` | `48e86970bbea533ef43a737f709343c1013d27e829d28c08abe401f2d35ec33b` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-output-options.png` | `ac64543f7d81e4e9c13dd4328e316ca847bf537ff4242e63ac2f61fe739626b2` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-result.png` | `05488ae32be2ba389050720510ea0680fd86eb2553fb2a7d228ee09faff0d5d9` | Exact baseline reuse |
| `captures/narrow-dark-audio-pitch-top.png` | `70be7cfc046fbad2ace57631331a6f76ccc354937b9f47b3aab9b881530758df` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-controls.png` | `e57f040c8e23df18b89b6875faa4d31273755796ec809d8cd7c1434793cc7982` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-error.png` | `b5598abc1cc0d34056273621384a5818702d912f7af6fc7eba5b84289d664f83` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact baseline reuse |
| `captures/narrow-dark-audio-speed-top.png` | `3ea4d395cb1fde8f33822a3de24bd73752e4e18a620cdc8db328cf14d69cc1b2` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-controls.png` | `faf7d08b6552af82811a1443e63c2f86e08b01c8326ec7858e18cf1e07c394af` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-error.png` | `069be89dfd320f4a824beb9fb6172e522cfb48dfcc5abf094ba9d87c6908bb6c` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact baseline reuse |
| `captures/narrow-dark-audio-tempo-top.png` | `14a4fbc58d2e1c2935fb93070df98b2a897b0c6a5e7c9c4f9ce651a9b0ff5fd8` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-audio-options.png` | `8492a70c2960bb4988a17206cc6a023ccbd5e9d391bd515542596fa0ae0cec81` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-controls.png` | `da4af5232153ffd0726d7e85ebba3b06b1d3f7e9f4c59047523c0d1c61f05136` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-error.png` | `886e5427cdb9d210527799f8275e31b3176dc864ef29ec8cd7fd6c45b6bd209c` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-output-options.png` | `d7623f0545cc2f5eb7f426538454c936aaaf2db7396a92e16266d6623c634c48` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-result.png` | `ecb06a762a411f70fa0fb5943d1dc8d7810d359468df5298a50dc28fca7720d6` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-top.png` | `a8765689a1cfc4214255acff93532f5389992608aa097babf01ba03de452a023` | Exact baseline reuse |
| `captures/narrow-dark-audio-trimmer-waveform.png` | `46be346f1dba90c32db7b65d5bf97a7486eb672c5b3bfc2e7206b2e6f7b7c112` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-audio-options.png` | `b4039d48326f5eb00639c46c0d39268ef598eb211c0378813d375ca3357948c3` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-controls.png` | `ed5b19edfaa6ab4193f404609ed010d72c8f494548c169df516c8121fa313ee7` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-error.png` | `3db61e6f42e6da65ae0ac9c25d15a1b7232c7bc3bc6f4b5e9a0ed5252ea49480` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-output-options.png` | `137ea8f940086f1e1a3b2fc499c5f631dcf5044a0b591b1e23924f0cf63c8d5b` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-top.png` | `fc8476d69c3c4199cee6554050ae14b5a2d4c1c2e1c78c9a75ba1cacbbaac80f` | Exact baseline reuse |
| `captures/narrow-dark-audio-volume-waveform.png` | `535365c3d3730a65f6d4e68c39cfe29e58d8a0daeb62db73aec1a3b33858d55a` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-background-popup.png` | `098e58aa1450733e57f09359473951cd418a7a4f48cd38d04190862aae2e3f2a` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-controls.png` | `00aea19d8f1cdd1ac8d11fc2065cb3518d13f358095d9e8bba0eb65dbbb3f34d` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-error.png` | `3567099092816992804d152070674d2dedf27ea9e4816098b6746be7f4d4b096` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-foreground-popup.png` | `d6e7e5b975ff790efc45fccc2cb439f62a3b94202455887c5fd250cdd484ee5e` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-result.png` | `00efb07152d2010aad17e42da1606d8de435002e70bd5fd45683fb77e8dae9c5` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-top.png` | `c5acb51d3634b332e6a92c2b280f03e7814b7bd9608047cc6d24d3631e5b6fee` | Exact baseline reuse |
| `captures/narrow-dark-audio-waveform-waveform.png` | `3c131fd598ee3db723f2c99a08ca251827030bf60efae2cb21d3d1d562b4cf59` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-audio-options.png` | `af424d613dd69e919429ab281ace6367315045fa674007a46748727d3d2df58b` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-controls.png` | `3ac7ac2f1255be53ad11dceb7ea8d8467128ca4a9c6b8eb85f2c1d6e1451951e` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-error.png` | `7df9ee050ab1a5c2a4d754ddb7dd8156f8a27210795ac24a7608a5fdebc035cb` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-format-popup.png` | `91c75c48c19f69099295f0b0672c367f8f808c2ef7d393d180bd8bb83aa18173` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-output-options.png` | `b88433ad5d24dd35b073feb1828dfa63b1ea730a4634ef76be4b6b67d9bc61ac` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-top.png` | `9cc3cc423cd649ef7c18a8fb0dec646b7a12407f81964ae4875a1d5a73a9ebfc` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-track-popup.png` | `d21061cded31f83c49c565a8e0b454d000279272953e60649690b854e1134073` | Exact baseline reuse |
| `captures/narrow-dark-extract-audio-waveform.png` | `4b4d457b849aa772a0a76e6199478683559ce3c9d95083d1b78ba7cc34e9ed38` | Exact baseline reuse |
| `captures/narrow-dark-join-busy-density.png` | `704c97adea9d61e0f0f8da541578168eef08a7f361d5dae2fdc7cd54bc14c715` | Exact baseline reuse |
| `captures/narrow-dark-library.png` | `1c97a1934104504d12b94156ea6588b830595cea0554d23050f64ddf4eaaff6a` | Individually viewed |
| `captures/narrow-dark-mute-video-controls.png` | `95350ab74f6c5f0dafcfd20203a2c588a3b32fd810dd4ff940f9ec4aaa54eb51` | Exact baseline reuse |
| `captures/narrow-dark-mute-video-error.png` | `f93f2fa9eafa5003c4d37b61ca745fbeb3ddced2a76d35c092a9d8ee542da4a2` | Exact baseline reuse |
| `captures/narrow-dark-mute-video-result.png` | `5f3a0bbb59cb2a4b0607a9e946bd2880da494206201ca25496406403b3da5677` | Exact baseline reuse |
| `captures/narrow-dark-mute-video-top.png` | `964c4c6ee8a57c847a071fc1fea830536ceb4a41cf9580d35ed8d05367a479a3` | Exact baseline reuse |
| `captures/narrow-dark-single-source-density.png` | `05621edeca46ef399fe8a94b33f972b642e70973bb8a81c4cf06f05e6d4a926c` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-audio-options.png` | `3d632ec4c149e4ea7e4ad2b5d8af100147eceeb34cc2a40fdca1bf411ac3898f` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-channels-popup.png` | `55e483e90ee3de293d29e1e7f18dd13e8dcd729c52922249da98b2ee0304405e` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-controls.png` | `a652dfc7e6b00f929234221713664b4e973ca9c2a180ea2ae0fdfce858db052e` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-error.png` | `a056cea80ea6f9b5347cc99bf5df14b90657e4baef6654236fb4323aaee4d8cd` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-output-options.png` | `ce08eb247ba6a7d763ebd2fc4e97dee38b27bdb4e84b6d56dd4e43dd9e3bcf22` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-result.png` | `29f1d931e4527ad0a71a3ad83939329799f9bc84d73a767eee2c31877bdd45b6` | Exact baseline reuse |
| `captures/narrow-dark-stereo-to-mono-top.png` | `90e43b26f0b5944fad8c587576450dc7d75c07b7c95ed4bc913902a9e8ca66af` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-controls.png` | `15bfe573b0aedb1a933f0d7f67ebe540741f6d754551647d1655d62270467e81` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-error.png` | `b2f55db3c7076e87277dd2699b79057ba11754a9d77933d52c0aca9d86df6fb5` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-more-video.png` | `862f38af037f21df8b3599651e8bc36ce7e996fa7355a9637d56e4f3f44d1fa3` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-quality-popup.png` | `a781399463814df92d4ab1c051596902ca874d6ae168c410b0548f6e6a7a000a` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-result.png` | `a43665ffbdd152491b0135d4cfdcf5851c2a27912287e2f43ef5f663d5760cc6` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-top.png` | `4082803552d82fb9850941e9654843de6ce69368ed2736843df88a2659592b96` | Exact baseline reuse |
| `captures/narrow-dark-video-compress-video-preview.png` | `09c4e2acf39850848e3d3d878c70025f7d7d6275843b90d931d77f762ae7e3b9` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-controls.png` | `e10d46feb71ec59760c764d5ebfc8267dceca13f1202d55dfd9fd25c3c500f13` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-error.png` | `2376e6e96730635a0e785e72da3ce63fe70b6b503775e60365a4014371c1b08b` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-fps-popup.png` | `b0e90ce5a8afefe35d668837ab7e0337212518b5e9bba7f7f3bcbae6c639f63e` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-more-video.png` | `de8bea456a5a716e6b88b43204d3573bdc69c41b84a55a0d8aaf19c3972a7ad5` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-result.png` | `703e16e65cbdc68272b7771a090b3634d632e685c6f098501032bf00485ca224` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-top.png` | `c767f11133574675e6e4527296cc14fc6f4cb894acb92c3208297c925058c1ca` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-video-format-popup.png` | `a7df593c525ecbea281a41fdf7992594b0b011479b9b1da859dce91d10dc54d0` | Exact baseline reuse |
| `captures/narrow-dark-video-converter-video-preview.png` | `ba2ff7ba8f787355326c4fe8e5b669a78c3b4d7d552788886fea95f17f346895` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-controls.png` | `8d039725637d43ae0fb69418c23db3a358fac1533630ed6f32376d565b2fabfc` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-crop-popup.png` | `e28947575f9a7a716fbdf67e8d7193c4d2a70a3923d85449fad0369995d257fa` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-error.png` | `7a2257745d5fae4383bc941d8d5c804d7865b8dd04a84d0a89cc57d497aeee1a` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-more-video.png` | `8582f667294059b3aa860c3e846dd3e713d120af0618362214168e37610707b2` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-result.png` | `17948922b970051098ed4f370c5e137630e2bad91fa9f7651303f69155472f02` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-top.png` | `6ad5166e5bfc967345050b9d89bb0c582615083198551adb472cc460f2cef12d` | Exact baseline reuse |
| `captures/narrow-dark-video-crop-video-preview.png` | `6e54eaf8c046a9e2d69a65c99421893c9c3d92d056b7ccbd891f6a13a6e8a123` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-controls.png` | `36a8ac0905bc5b4d01e790770bfedbeb5600badbf2bd25212cad77caab07652a` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-error.png` | `8528b9852c5ba908d418179fc53889ae7789ecf53abf57e9f227e26921f0218c` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-many.png` | `9e5e0d88c5af0ed79b277eda6218388bf9c6ce17e66757ac38b12c96521e8825` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-mode-popup.png` | `cd4136350642287fd3f323b0eda6751661449a17630f19b5e72706b9465e9651` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-png-selected.png` | `5b7013f2c03168d422a1e2d0b0411ceec6ae9b08494ea5242c7e9ff1db709504` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-result.png` | `91ad8b801b1d4abeec9bf03e5b154cf356b2ffc7b0408a14d22d85c34f3440ba` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-top.png` | `e47dd0ce08cb2b1befeae43d95a5df8c04bc487b5480e65cbe6b7d27cfbc65db` | Exact baseline reuse |
| `captures/narrow-dark-video-frames-video-preview.png` | `f28d5ab6ef80f3f4649c233be8002cad3b4ad3733869f83161bb5ac858790c6f` | Exact baseline reuse |
| `captures/narrow-dark-video-inspector-controls.png` | `34edbd690d238ac9d800d6df8c58af6b32a68767541186aba9696d720d374c1d` | Exact baseline reuse |
| `captures/narrow-dark-video-inspector-error.png` | `6dad2786a30a95cedd3da28e1cb890ec929c7ec72d32b48d9b808c9d2201e41f` | Exact baseline reuse |
| `captures/narrow-dark-video-inspector-frame.png` | `7edc3dfc967e9fe8cc4728ebc1bcb381669447a8c6dfaebf24cf8cbc0faea5c8` | Exact baseline reuse |
| `captures/narrow-dark-video-inspector-result.png` | `7c337831e24d17c07854440e2d25464f2680b84e1fea527945ae9219956027d7` | Exact baseline reuse |
| `captures/narrow-dark-video-inspector-top.png` | `62c6ae5c7609341a4b91839efe3c5d8a82f475a1d7ce06865784a5a145a579e4` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-controls.png` | `e23efec2f3f963945dc3cdbbd942522432bdbfb7510a60a87d8f340813c2e6cb` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-error.png` | `010912a89d982bee7c6b80cd8fe2d613b153617ddf548e6977552656f81528e8` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-more-video.png` | `1f7a3056693f5cb55aaa0e5603460e86ab7d31f8886550ddc879f41e6483f3c6` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-result.png` | `471f3e9851342c9610e4300bac24c908fb0d84bb42594dec12ccc80576a5bb7b` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-top.png` | `215c056cad71723f612b93694154a682558a40b3d4b95b260e4c976d2aab4303` | Exact baseline reuse |
| `captures/narrow-dark-video-resize-video-preview.png` | `b5006a4c7304c853d6457ac524f62c3c4f0db10027f578daefcd753d16101839` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-controls.png` | `dbe72ea700eb2f3319b7f95886a2f753058317c2ee98d52258480a5ed67645d7` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-error.png` | `135ef3387f4ae84b0634d449bcf3a000c77c15e981084d558733a2cf9752a7ac` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-more-video.png` | `0a20588d03fdb92ea8b203468d3eb15c4733c452c2e3bcd1995adc168a279fd5` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-result.png` | `ba7e804331fed48e2a0f5d71f0791eb1ccc15c00f549e2f0e05f735fe0786521` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-rotation-popup.png` | `5577277aebd53784fe6cd6ce7383ee084c31487075259efe215e289cc24bde88` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-top.png` | `167b52c5a69a78f6074eee2882ceead0b46c603b5293a79c154e9377d4a7a342` | Exact baseline reuse |
| `captures/narrow-dark-video-rotate-video-preview.png` | `9eb802112ba47406c937a8bc71958b660f83000df278b9145601042f31cd2cf6` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-controls.png` | `2830fe076b1964c9b24b433d5d885ac9f9ee490c9397646e5bb93eace7fddcc2` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-error.png` | `d3baa14a430292d014bee4890a10ab38a3a4b3e0aa5a5c55aa6d53fc8f1deaa3` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-more-video.png` | `bd10e7e68108a6e81d000a5c40eaf504cdb9f5eb2cb8f0bcced787cbb60d1f84` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-result.png` | `60c8c5a0e4bec4dffc4bcd463a8854ae1866ac8ac17702eeaa9622d22fc37fbc` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-top.png` | `c1dfc3b3ddf600d5f61cc8dbd50059073edd519a9ae9aa0f8a3a081a9473f20b` | Exact baseline reuse |
| `captures/narrow-dark-video-speed-video-preview.png` | `2d1a2fa8d1be785914d5952d79fbb13c8eebdc808ea6165bf0523cd3e8abe626` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-controls.png` | `a274331a2f3574a2b9579a6e0e489be9749ad597af1820942ab110050c97b309` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-error.png` | `265e92a43658e4715201aa04c9bb0f3bca665ec2cc7a23d419984f2c73b0b730` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-image-format-popup.png` | `f9a1076fd67be83168fdc05c3ffe70db849c297ea0b0ffa8de2921d1d9625a76` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-png-selected.png` | `2163d09fde31e8726360a29e3dcdf23328d6a22225a1ba95f3f141024da4246e` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-result.png` | `ecd15aea2f7f77088466801e880f9ce9ad7b089ff50124b4e69832aa76aadee0` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-top.png` | `56d39431086a20ebf12568bc698cb9fca941db26c53b47327c872d0318a419ef` | Exact baseline reuse |
| `captures/narrow-dark-video-thumbnails-video-preview.png` | `6d6172d93383ff2b83f32b249e449a37b8e671db489fffdb1b1bf1583d985d5b` | Exact baseline reuse |
| `captures/narrow-dark-video-trim-controls.png` | `092d6061b64a402f000df8879abdcdfa94f6e04c4e0658575d274579fa27b0b2` | Exact baseline reuse |
| `captures/narrow-dark-video-trim-error.png` | `28f0b2aeb4b9792e00f88e5dfc8902be38a115f70721301c7e15125369bc4572` | Exact baseline reuse |
| `captures/narrow-dark-video-trim-result.png` | `7f9e6f74edc28332d652c79ad793de48e788987bc44a232fbe2f1de859feeef0` | Exact baseline reuse |
| `captures/narrow-dark-video-trim-top.png` | `5ad4cd5f4a7c8de2e452a604d0c574fbd41407b5e360f1adcdf233b99c69c653` | Exact baseline reuse |
| `captures/narrow-dark-video-trim-waveform.png` | `ba5b670cd6b7cdba6ccdc5b8dc1a9a73a3b31388bee474db7b3296f673dbf4ab` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-axis-popup.png` | `263a58ed6697ae986c72853723d34fca817a20e16152ed9665d98007ad08168c` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-busy.png` | `f7cca8ec3f94f9ef7afdab805ee00d71e7296f1bd3a63354f873497b93ecf653` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-controls.png` | `cd28cf3dfc33d222a9ecfb99d47b2713c90c4d47bcdb9ca221cf60e6e581b460` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-error.png` | `563217540b042eea238bc6854b8d9d1fa6d2d66becb55b6f0487624e4a941e67` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-quality-popup.png` | `4fc458b5224673ddf9602b1561fd16ca35179b8ff3b9fe13205d4d872596f578` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-result.png` | `1dde3d3470f8f37f8f5dc3ea6586bc03069401074ae1a4c4cb3c144e5478a7a0` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-top.png` | `451ec353d8a144ae1927cc8b2d67081269697941fbff14262ab1176e84707128` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-busy.png` | `a2028a9d8d27cb1bac865103487af1b48a83874a2b3a3c006e6081fe3de2f52c` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-controls.png` | `4811e5692488c0f0dbfa729ed33cf0e1116aeac22d91730eb7dd96c0e8d34562` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-error.png` | `400c8b1fc885c2ec3261574c6064b1c52d388e0884ec35a3aedf8dd3c38d57b3` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-result.png` | `bbae048ed57f746261e66f8819dcf24d4143bac51c980e778dbf36136648deb9` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-top.png` | `8cf2b1ddb2b9f9de7abeb9b38d9ce5eb69e7a4e2d1dd246f941cfffaaebac35d` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-busy.png` | `a5d338cdb17771f68885d6f97121e3804fe4cf846c069a43054593bbdeec3b82` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-controls.png` | `ccc3a9145a3f008f1e73c6dce6c8bd871458814001f1c37a3613ee8829eec0e2` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-error.png` | `75bd397b6faa9269dca2d304340770b291cad4fb2e2c66fb52de694a03d67bbe` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-result.png` | `e09694f58cf98b2c77fd71c4e65c008024c4b2fe98138fdb01fae609dcecd5e8` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-top.png` | `abd2ae18eb9d96c66cb734c77a5701c14ddad267e7cd436343ffd40c4a00164b` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-busy.png` | `a7e3c972c649949fa04d331b01af1a28666267ad83ecf87426f0cc2151c8152b` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-controls.png` | `6c56404e06866fade999f0365bb96c8825b080c7eea69b29d609a77dad4f032f` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-error.png` | `bd25d2466e5195711c4009c6a0ffacc52505622230cb79570ed970d9b91ea928` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-result.png` | `2c64fcde83ddeada4d5df54ab06ec96808e04eaba96b50aef0b0b11a53b0d3ab` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-top.png` | `401a2d114b35c9177b74ac533f1e65b7187e06b04f75f21135f5dbd24b9d3451` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-busy.png` | `4d63bcd23dc187381331d3b5394acaa89dda3d560cb178a9d598dc4e845f5f65` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-controls.png` | `e230f1651b5ebcc522647cdd9aca9005cf72490a1d188443ad6a5608721d281b` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-error.png` | `2e934ceb2d40ed40279c2e932349f965eaddc3690a5534963eb5f8d969159e62` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-meter-popup.png` | `e006961549d18fdfdd0411a3b789c8677ea3670a14dc36f5797f31f82b959dde` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-result.png` | `0ceea214a8a5e0bab9d7070b27c12914e9c111f246eb0f5bb6ac8e7d8a15b068` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-metronome-top.png` | `d7125588fdd584eba6c6b9a06ca857e5bbe0c65f8cd810480e563e8028d9f213` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-busy.png` | `290a15146ebf01316b30a1cac136802145a20be4eaf70e2af8cc0408706fee2f` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-controls.png` | `b8135d8c5c45834a4327c429646003e053c3bd6c290e29d998e06305aca25897` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-error.png` | `c02f31bc1fa67b141ea8ee1a6cbbbed741e2ef4007d1ff09cd6433f0fad6ebcc` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-precision-popup.png` | `e1149d1cedc744404aeeb269b2743a4195cac54981b143c74f85d008e95a069e` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-result.png` | `9c071438e200e5f705448be6ea505d48b593ca95716aea71b2070499ea2e5522` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-top.png` | `97d9421504c6224401b02a6de7f80e41c42214406dacf9ba0ca3865315f06728` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-busy.png` | `2ae5aa3723a95f09b4f25ffc7029e0d1f22c5e4a99ed8e3b8a8b1fa40a050de3` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-controls.png` | `caabbc6a2f0e61e060cd4058aff6380c6fe1a9e5783c20b1961862fb78fdc067` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-error.png` | `8f7fb5d3a1868f8ac24ca183df015ad1d62f2bc840e9c66f127a49d5540d67ff` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-result.png` | `f0d62822b28185ab7225d642d0f6f30bfd8d8f2a1fb4eea3e611aadb54d3b83c` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-top.png` | `c94607fc7443aa82802c1b71ec365d4a333d6275a1e98b2b94cf1657406d73d2` | Exact baseline reuse |
| `audio-lab-captures/narrow-dark-tone-generator-waveform-popup.png` | `5b72416831eb9c4b5a14d2c1ab17c0d65ce83fbd96a76e9d118e21c8306b4434` | Exact baseline reuse |
| `audio-finish-captures/narrow-dark-noise-generator-busy.png` | `342ebae6b53f1743a3265e4e195ebda526673d28611953869ab2df42af416424` | Individually viewed |
| `audio-finish-captures/narrow-dark-noise-generator-color-popup.png` | `935bfd984210014948cc0306fd105b67b1ef20d2e3fbf30cfbb310309c9e5059` | Individually viewed |
| `audio-finish-captures/narrow-dark-noise-generator-controls.png` | `54e535c86c63579436022ceb7ff6390a62519bd91012a5f006f3bf4662d90480` | Individually viewed |
| `audio-finish-captures/narrow-dark-noise-generator-error.png` | `4250187a53c480fd33e1fb850824c7082ba066b83d8585bc3298c19fcdc8432d` | Individually viewed |
| `audio-finish-captures/narrow-dark-noise-generator-result.png` | `fb0cc0b5edc6b023be9a5a306b3d39e3c8f28065da86d5c2b7522628f8bd13c6` | Individually viewed |
| `audio-finish-captures/narrow-dark-noise-generator-top.png` | `5ba097396f018cce2eabc4527d9a96b197dfd7711fb00334427fe40ef5b87c20` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-busy.png` | `a3f6ee854dea5bbbcbe866608e290d781af5e9288db7d5da548737378d0d4f1d` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-controls.png` | `442efe56bde3145a1c9c01acca5a3b7bd78b9273cff0740a38946867c4b68b18` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-error.png` | `744cd509a1d0713ae2be6426d274348c40bc3a91e2d6aa7b21478cc2a37f4a80` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-precision-popup.png` | `0968413f2c1efb2800391cce223af6307ee2bc258e2fc020a660064fd117a898` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-result.png` | `77a033f1ef505180d28b690044edaf9e6f3d15cd525db09a6bcd0e5ca140bd2e` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-top.png` | `904cbd80726fe53055271cd023deb37044bb312c98a7a5b7001e8c9ca21bf003` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-busy.png` | `dc5ee24b93e51a668631dd345a0ba3f33461ed6e68b58f4499401a2ec8c78d5a` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-controls.png` | `d2b0c971d60587460661ce7e5a989f51249d31c72d21ed0e06066841b8e386f9` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-error.png` | `02508fd388770bb39cd6a23d20f4659f689f2f370d017da4d387b71a264ea304` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-precision-popup.png` | `34098f8390eb4dc2c0fa66571d60a871001eec0b2d36268dee2e9215db936b8a` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-result.png` | `0d923c6f7b6e368977f99ebc0725fedb18d6d02a4344ffe192083e956f4133af` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-top.png` | `13ff9c266c4e1f66a3b1764888023da45a779531e52d01f644be058840ed7e8f` | Individually viewed |

## Final image ledger

Paths below are relative to `artifacts/audio-finish-component/run-86r8smo4`. Reuse means exact equality with the same relative filename under the fully reviewed first run `artifacts/audio-finish-component/run-567yk029`. Changed/new images were individually reopened.

| Image | SHA-256 | Review method |
|---|---|---|
| `captures/narrow-dark-audio-converter-audio-options.png` | `81036ab9e80096e1b6fce8598788f7a6428e0a674b8ef2a65d95c407ea700c1d` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-controls.png` | `ca67a0fc847a7bb478cf6988bb4f10b76e5916a2ea30d5f95ca72b10ad29028f` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-error.png` | `c67967155e1d22de527392b3f3cb67dca23bf14aa56c1bc70e3eb6f0883f397c` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-output-options.png` | `600b165cf0973ee6936f9d1e30f79e47a142a83b85f0f7a33e132c39fff41242` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-precision-popup.png` | `7669e299b5be99b9fc43548c7d4654fedef6f00935c91a3af746d4832d11d320` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-rate-popup.png` | `4dc0118e5c9203bf8ee2912d90731c1eb7e04bdae95daf1d85d90adb61f92bec` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-result.png` | `04705bcc393f50bb3b498a547fde0e25b794fcb67b263c482da298c40c942c6d` | Exact first-run reuse |
| `captures/narrow-dark-audio-converter-top.png` | `924c9466dcab387fee5ec81df7b39e65894a24a4a031aed6138c58c577427bac` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-controls.png` | `b32f999d64796d41b87f3f110e76f51563da588bfbc31295e73d4e232b1641df` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-error.png` | `9fc3ebb98cc589a196f57585a4dda3032e2f2c0aa4e12b53a487e21e8a8bcd8f` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-output-options.png` | `e635311cdf778d790223a40f2f19e2656821b370a19e92b4e82d3f1ea9adae49` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-result.png` | `88e9c352adf038b190e265de673b02650623da992edefdca6089b4cf01673e9e` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-top.png` | `345cc0b7ea1d2543cf7b663e13fec79de9365e9cc3b6d774585e516f6bc9df1e` | Exact first-run reuse |
| `captures/narrow-dark-audio-fade-waveform.png` | `df4c7ecf8006b89ef6c341a710acfa0a68c749570e8e3f817f058840f7cdb47e` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-controls.png` | `39321a27062f7a0db1f89448b83821b092a2aac692d3db6774eb26c74f5eeb78` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-error.png` | `9186eddf51b6f1502ee5d1b8ccffd65be4b7ad47ee3e518ce707b59615f85b34` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-result.png` | `e99bdefb58ed8675eba8628e3d8bff35f0751a348cb28104e5b9e97300b70b1e` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-save-popup.png` | `fe96e79a075f6d84a524ecbd7662782c9ef85e3ea8ce34cb0514823f0be3931a` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-top.png` | `f8001b7cf7dc022b51aaeb02296b035d3c05ec50c8819d500e1d8ca86cea38e7` | Exact first-run reuse |
| `captures/narrow-dark-audio-inspector-waveform.png` | `665d09c1bb5ebdb3a32715c93229955cb1f4fbade50b7cd1d05567d2d71fc283` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-audio-options.png` | `6df97e64a40fe85d6db593a2e95f4b8f2f912e314e6f5971f65cf7964fbc0978` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-controls.png` | `7bfd0f9a7e2d73a8ec6c32248cc5f65072cccab7d0a8751aa2bda89f2189414a` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-error.png` | `8a75ea77a422ae99ed91d2a9537966a82bebff95f218c67beeedd3dcda7c81a4` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-output-options.png` | `aa251dcc09e59eb7f0f132511dda792cf1cc15e7a84f5bd4126eaed609815c00` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-result.png` | `6db36a8f6990a17267c270b0662fdfc8520a750ed0252cac9507f13888c85b8b` | Exact first-run reuse |
| `captures/narrow-dark-audio-joiner-top.png` | `99c96a1e29be879cf03cd53566905f3ed5932906c243bbd55135ea52c65aa771` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-audio-options.png` | `878a54d366d571b174352cdbc905356470f4314157878b71d88063b2b375feb5` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-controls.png` | `27c5aeb059a416a71f3da9a4a9ef67b6bb74184ad65550f70364f6c5a944ba9a` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-error.png` | `48e86970bbea533ef43a737f709343c1013d27e829d28c08abe401f2d35ec33b` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-output-options.png` | `ac64543f7d81e4e9c13dd4328e316ca847bf537ff4242e63ac2f61fe739626b2` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-result.png` | `05488ae32be2ba389050720510ea0680fd86eb2553fb2a7d228ee09faff0d5d9` | Exact first-run reuse |
| `captures/narrow-dark-audio-pitch-top.png` | `70be7cfc046fbad2ace57631331a6f76ccc354937b9f47b3aab9b881530758df` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-controls.png` | `e57f040c8e23df18b89b6875faa4d31273755796ec809d8cd7c1434793cc7982` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-error.png` | `b5598abc1cc0d34056273621384a5818702d912f7af6fc7eba5b84289d664f83` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact first-run reuse |
| `captures/narrow-dark-audio-speed-top.png` | `3ea4d395cb1fde8f33822a3de24bd73752e4e18a620cdc8db328cf14d69cc1b2` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-controls.png` | `faf7d08b6552af82811a1443e63c2f86e08b01c8326ec7858e18cf1e07c394af` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-error.png` | `069be89dfd320f4a824beb9fb6172e522cfb48dfcc5abf094ba9d87c6908bb6c` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact first-run reuse |
| `captures/narrow-dark-audio-tempo-top.png` | `14a4fbc58d2e1c2935fb93070df98b2a897b0c6a5e7c9c4f9ce651a9b0ff5fd8` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-audio-options.png` | `8492a70c2960bb4988a17206cc6a023ccbd5e9d391bd515542596fa0ae0cec81` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-controls.png` | `da4af5232153ffd0726d7e85ebba3b06b1d3f7e9f4c59047523c0d1c61f05136` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-error.png` | `886e5427cdb9d210527799f8275e31b3176dc864ef29ec8cd7fd6c45b6bd209c` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-output-options.png` | `d7623f0545cc2f5eb7f426538454c936aaaf2db7396a92e16266d6623c634c48` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-result.png` | `ecb06a762a411f70fa0fb5943d1dc8d7810d359468df5298a50dc28fca7720d6` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-top.png` | `a8765689a1cfc4214255acff93532f5389992608aa097babf01ba03de452a023` | Exact first-run reuse |
| `captures/narrow-dark-audio-trimmer-waveform.png` | `46be346f1dba90c32db7b65d5bf97a7486eb672c5b3bfc2e7206b2e6f7b7c112` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-audio-options.png` | `b4039d48326f5eb00639c46c0d39268ef598eb211c0378813d375ca3357948c3` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-controls.png` | `ed5b19edfaa6ab4193f404609ed010d72c8f494548c169df516c8121fa313ee7` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-error.png` | `3db61e6f42e6da65ae0ac9c25d15a1b7232c7bc3bc6f4b5e9a0ed5252ea49480` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-output-options.png` | `137ea8f940086f1e1a3b2fc499c5f631dcf5044a0b591b1e23924f0cf63c8d5b` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-top.png` | `fc8476d69c3c4199cee6554050ae14b5a2d4c1c2e1c78c9a75ba1cacbbaac80f` | Exact first-run reuse |
| `captures/narrow-dark-audio-volume-waveform.png` | `535365c3d3730a65f6d4e68c39cfe29e58d8a0daeb62db73aec1a3b33858d55a` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-background-popup.png` | `098e58aa1450733e57f09359473951cd418a7a4f48cd38d04190862aae2e3f2a` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-controls.png` | `00aea19d8f1cdd1ac8d11fc2065cb3518d13f358095d9e8bba0eb65dbbb3f34d` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-error.png` | `3567099092816992804d152070674d2dedf27ea9e4816098b6746be7f4d4b096` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-foreground-popup.png` | `d6e7e5b975ff790efc45fccc2cb439f62a3b94202455887c5fd250cdd484ee5e` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-result.png` | `00efb07152d2010aad17e42da1606d8de435002e70bd5fd45683fb77e8dae9c5` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-top.png` | `c5acb51d3634b332e6a92c2b280f03e7814b7bd9608047cc6d24d3631e5b6fee` | Exact first-run reuse |
| `captures/narrow-dark-audio-waveform-waveform.png` | `3c131fd598ee3db723f2c99a08ca251827030bf60efae2cb21d3d1d562b4cf59` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-audio-options.png` | `af424d613dd69e919429ab281ace6367315045fa674007a46748727d3d2df58b` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-controls.png` | `3ac7ac2f1255be53ad11dceb7ea8d8467128ca4a9c6b8eb85f2c1d6e1451951e` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-error.png` | `7df9ee050ab1a5c2a4d754ddb7dd8156f8a27210795ac24a7608a5fdebc035cb` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-format-popup.png` | `91c75c48c19f69099295f0b0672c367f8f808c2ef7d393d180bd8bb83aa18173` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-output-options.png` | `b88433ad5d24dd35b073feb1828dfa63b1ea730a4634ef76be4b6b67d9bc61ac` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-top.png` | `9cc3cc423cd649ef7c18a8fb0dec646b7a12407f81964ae4875a1d5a73a9ebfc` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-track-popup.png` | `d21061cded31f83c49c565a8e0b454d000279272953e60649690b854e1134073` | Exact first-run reuse |
| `captures/narrow-dark-extract-audio-waveform.png` | `4b4d457b849aa772a0a76e6199478683559ce3c9d95083d1b78ba7cc34e9ed38` | Exact first-run reuse |
| `captures/narrow-dark-join-busy-density.png` | `704c97adea9d61e0f0f8da541578168eef08a7f361d5dae2fdc7cd54bc14c715` | Exact first-run reuse |
| `captures/narrow-dark-library.png` | `1c97a1934104504d12b94156ea6588b830595cea0554d23050f64ddf4eaaff6a` | Exact first-run reuse |
| `captures/narrow-dark-mute-video-controls.png` | `95350ab74f6c5f0dafcfd20203a2c588a3b32fd810dd4ff940f9ec4aaa54eb51` | Exact first-run reuse |
| `captures/narrow-dark-mute-video-error.png` | `f93f2fa9eafa5003c4d37b61ca745fbeb3ddced2a76d35c092a9d8ee542da4a2` | Exact first-run reuse |
| `captures/narrow-dark-mute-video-result.png` | `5f3a0bbb59cb2a4b0607a9e946bd2880da494206201ca25496406403b3da5677` | Exact first-run reuse |
| `captures/narrow-dark-mute-video-top.png` | `964c4c6ee8a57c847a071fc1fea830536ceb4a41cf9580d35ed8d05367a479a3` | Exact first-run reuse |
| `captures/narrow-dark-single-source-density.png` | `05621edeca46ef399fe8a94b33f972b642e70973bb8a81c4cf06f05e6d4a926c` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-audio-options.png` | `3d632ec4c149e4ea7e4ad2b5d8af100147eceeb34cc2a40fdca1bf411ac3898f` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-channels-popup.png` | `55e483e90ee3de293d29e1e7f18dd13e8dcd729c52922249da98b2ee0304405e` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-controls.png` | `a652dfc7e6b00f929234221713664b4e973ca9c2a180ea2ae0fdfce858db052e` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-error.png` | `a056cea80ea6f9b5347cc99bf5df14b90657e4baef6654236fb4323aaee4d8cd` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-output-options.png` | `ce08eb247ba6a7d763ebd2fc4e97dee38b27bdb4e84b6d56dd4e43dd9e3bcf22` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-result.png` | `29f1d931e4527ad0a71a3ad83939329799f9bc84d73a767eee2c31877bdd45b6` | Exact first-run reuse |
| `captures/narrow-dark-stereo-to-mono-top.png` | `90e43b26f0b5944fad8c587576450dc7d75c07b7c95ed4bc913902a9e8ca66af` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-controls.png` | `15bfe573b0aedb1a933f0d7f67ebe540741f6d754551647d1655d62270467e81` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-error.png` | `b2f55db3c7076e87277dd2699b79057ba11754a9d77933d52c0aca9d86df6fb5` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-more-video.png` | `862f38af037f21df8b3599651e8bc36ce7e996fa7355a9637d56e4f3f44d1fa3` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-quality-popup.png` | `a781399463814df92d4ab1c051596902ca874d6ae168c410b0548f6e6a7a000a` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-result.png` | `a43665ffbdd152491b0135d4cfdcf5851c2a27912287e2f43ef5f663d5760cc6` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-top.png` | `4082803552d82fb9850941e9654843de6ce69368ed2736843df88a2659592b96` | Exact first-run reuse |
| `captures/narrow-dark-video-compress-video-preview.png` | `09c4e2acf39850848e3d3d878c70025f7d7d6275843b90d931d77f762ae7e3b9` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-controls.png` | `e10d46feb71ec59760c764d5ebfc8267dceca13f1202d55dfd9fd25c3c500f13` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-error.png` | `2376e6e96730635a0e785e72da3ce63fe70b6b503775e60365a4014371c1b08b` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-fps-popup.png` | `b0e90ce5a8afefe35d668837ab7e0337212518b5e9bba7f7f3bcbae6c639f63e` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-more-video.png` | `de8bea456a5a716e6b88b43204d3573bdc69c41b84a55a0d8aaf19c3972a7ad5` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-result.png` | `703e16e65cbdc68272b7771a090b3634d632e685c6f098501032bf00485ca224` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-top.png` | `c767f11133574675e6e4527296cc14fc6f4cb894acb92c3208297c925058c1ca` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-video-format-popup.png` | `a7df593c525ecbea281a41fdf7992594b0b011479b9b1da859dce91d10dc54d0` | Exact first-run reuse |
| `captures/narrow-dark-video-converter-video-preview.png` | `ba2ff7ba8f787355326c4fe8e5b669a78c3b4d7d552788886fea95f17f346895` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-controls.png` | `8d039725637d43ae0fb69418c23db3a358fac1533630ed6f32376d565b2fabfc` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-crop-popup.png` | `e28947575f9a7a716fbdf67e8d7193c4d2a70a3923d85449fad0369995d257fa` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-error.png` | `7a2257745d5fae4383bc941d8d5c804d7865b8dd04a84d0a89cc57d497aeee1a` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-more-video.png` | `8582f667294059b3aa860c3e846dd3e713d120af0618362214168e37610707b2` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-result.png` | `17948922b970051098ed4f370c5e137630e2bad91fa9f7651303f69155472f02` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-top.png` | `6ad5166e5bfc967345050b9d89bb0c582615083198551adb472cc460f2cef12d` | Exact first-run reuse |
| `captures/narrow-dark-video-crop-video-preview.png` | `6e54eaf8c046a9e2d69a65c99421893c9c3d92d056b7ccbd891f6a13a6e8a123` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-controls.png` | `36a8ac0905bc5b4d01e790770bfedbeb5600badbf2bd25212cad77caab07652a` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-error.png` | `8528b9852c5ba908d418179fc53889ae7789ecf53abf57e9f227e26921f0218c` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-many.png` | `9e5e0d88c5af0ed79b277eda6218388bf9c6ce17e66757ac38b12c96521e8825` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-mode-popup.png` | `cd4136350642287fd3f323b0eda6751661449a17630f19b5e72706b9465e9651` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-png-selected.png` | `5b7013f2c03168d422a1e2d0b0411ceec6ae9b08494ea5242c7e9ff1db709504` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-result.png` | `91ad8b801b1d4abeec9bf03e5b154cf356b2ffc7b0408a14d22d85c34f3440ba` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-top.png` | `e47dd0ce08cb2b1befeae43d95a5df8c04bc487b5480e65cbe6b7d27cfbc65db` | Exact first-run reuse |
| `captures/narrow-dark-video-frames-video-preview.png` | `f28d5ab6ef80f3f4649c233be8002cad3b4ad3733869f83161bb5ac858790c6f` | Exact first-run reuse |
| `captures/narrow-dark-video-inspector-controls.png` | `34edbd690d238ac9d800d6df8c58af6b32a68767541186aba9696d720d374c1d` | Exact first-run reuse |
| `captures/narrow-dark-video-inspector-error.png` | `6dad2786a30a95cedd3da28e1cb890ec929c7ec72d32b48d9b808c9d2201e41f` | Exact first-run reuse |
| `captures/narrow-dark-video-inspector-frame.png` | `7edc3dfc967e9fe8cc4728ebc1bcb381669447a8c6dfaebf24cf8cbc0faea5c8` | Exact first-run reuse |
| `captures/narrow-dark-video-inspector-result.png` | `7c337831e24d17c07854440e2d25464f2680b84e1fea527945ae9219956027d7` | Exact first-run reuse |
| `captures/narrow-dark-video-inspector-top.png` | `62c6ae5c7609341a4b91839efe3c5d8a82f475a1d7ce06865784a5a145a579e4` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-controls.png` | `e23efec2f3f963945dc3cdbbd942522432bdbfb7510a60a87d8f340813c2e6cb` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-error.png` | `010912a89d982bee7c6b80cd8fe2d613b153617ddf548e6977552656f81528e8` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-more-video.png` | `1f7a3056693f5cb55aaa0e5603460e86ab7d31f8886550ddc879f41e6483f3c6` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-result.png` | `471f3e9851342c9610e4300bac24c908fb0d84bb42594dec12ccc80576a5bb7b` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-top.png` | `215c056cad71723f612b93694154a682558a40b3d4b95b260e4c976d2aab4303` | Exact first-run reuse |
| `captures/narrow-dark-video-resize-video-preview.png` | `b5006a4c7304c853d6457ac524f62c3c4f0db10027f578daefcd753d16101839` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-controls.png` | `dbe72ea700eb2f3319b7f95886a2f753058317c2ee98d52258480a5ed67645d7` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-error.png` | `135ef3387f4ae84b0634d449bcf3a000c77c15e981084d558733a2cf9752a7ac` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-more-video.png` | `0a20588d03fdb92ea8b203468d3eb15c4733c452c2e3bcd1995adc168a279fd5` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-result.png` | `ba7e804331fed48e2a0f5d71f0791eb1ccc15c00f549e2f0e05f735fe0786521` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-rotation-popup.png` | `5577277aebd53784fe6cd6ce7383ee084c31487075259efe215e289cc24bde88` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-top.png` | `167b52c5a69a78f6074eee2882ceead0b46c603b5293a79c154e9377d4a7a342` | Exact first-run reuse |
| `captures/narrow-dark-video-rotate-video-preview.png` | `9eb802112ba47406c937a8bc71958b660f83000df278b9145601042f31cd2cf6` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-controls.png` | `2830fe076b1964c9b24b433d5d885ac9f9ee490c9397646e5bb93eace7fddcc2` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-error.png` | `d3baa14a430292d014bee4890a10ab38a3a4b3e0aa5a5c55aa6d53fc8f1deaa3` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-more-video.png` | `bd10e7e68108a6e81d000a5c40eaf504cdb9f5eb2cb8f0bcced787cbb60d1f84` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-result.png` | `60c8c5a0e4bec4dffc4bcd463a8854ae1866ac8ac17702eeaa9622d22fc37fbc` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-top.png` | `c1dfc3b3ddf600d5f61cc8dbd50059073edd519a9ae9aa0f8a3a081a9473f20b` | Exact first-run reuse |
| `captures/narrow-dark-video-speed-video-preview.png` | `2d1a2fa8d1be785914d5952d79fbb13c8eebdc808ea6165bf0523cd3e8abe626` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-controls.png` | `a274331a2f3574a2b9579a6e0e489be9749ad597af1820942ab110050c97b309` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-error.png` | `265e92a43658e4715201aa04c9bb0f3bca665ec2cc7a23d419984f2c73b0b730` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-image-format-popup.png` | `f9a1076fd67be83168fdc05c3ffe70db849c297ea0b0ffa8de2921d1d9625a76` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-png-selected.png` | `2163d09fde31e8726360a29e3dcdf23328d6a22225a1ba95f3f141024da4246e` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-result.png` | `ecd15aea2f7f77088466801e880f9ce9ad7b089ff50124b4e69832aa76aadee0` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-top.png` | `56d39431086a20ebf12568bc698cb9fca941db26c53b47327c872d0318a419ef` | Exact first-run reuse |
| `captures/narrow-dark-video-thumbnails-video-preview.png` | `6d6172d93383ff2b83f32b249e449a37b8e671db489fffdb1b1bf1583d985d5b` | Exact first-run reuse |
| `captures/narrow-dark-video-trim-controls.png` | `092d6061b64a402f000df8879abdcdfa94f6e04c4e0658575d274579fa27b0b2` | Exact first-run reuse |
| `captures/narrow-dark-video-trim-error.png` | `28f0b2aeb4b9792e00f88e5dfc8902be38a115f70721301c7e15125369bc4572` | Exact first-run reuse |
| `captures/narrow-dark-video-trim-result.png` | `7f9e6f74edc28332d652c79ad793de48e788987bc44a232fbe2f1de859feeef0` | Exact first-run reuse |
| `captures/narrow-dark-video-trim-top.png` | `5ad4cd5f4a7c8de2e452a604d0c574fbd41407b5e360f1adcdf233b99c69c653` | Exact first-run reuse |
| `captures/narrow-dark-video-trim-waveform.png` | `ba5b670cd6b7cdba6ccdc5b8dc1a9a73a3b31388bee474db7b3296f673dbf4ab` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-axis-popup.png` | `263a58ed6697ae986c72853723d34fca817a20e16152ed9665d98007ad08168c` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-busy.png` | `f7cca8ec3f94f9ef7afdab805ee00d71e7296f1bd3a63354f873497b93ecf653` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-controls.png` | `cd28cf3dfc33d222a9ecfb99d47b2713c90c4d47bcdb9ca221cf60e6e581b460` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-error.png` | `563217540b042eea238bc6854b8d9d1fa6d2d66becb55b6f0487624e4a941e67` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-quality-popup.png` | `4fc458b5224673ddf9602b1561fd16ca35179b8ff3b9fe13205d4d872596f578` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-result.png` | `1dde3d3470f8f37f8f5dc3ea6586bc03069401074ae1a4c4cb3c144e5478a7a0` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-audio-spectrogram-top.png` | `451ec353d8a144ae1927cc8b2d67081269697941fbff14262ab1176e84707128` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-busy.png` | `a2028a9d8d27cb1bac865103487af1b48a83874a2b3a3c006e6081fe3de2f52c` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-controls.png` | `4811e5692488c0f0dbfa729ed33cf0e1116aeac22d91730eb7dd96c0e8d34562` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-error.png` | `400c8b1fc885c2ec3261574c6064b1c52d388e0884ec35a3aedf8dd3c38d57b3` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-result.png` | `bbae048ed57f746261e66f8819dcf24d4143bac51c980e778dbf36136648deb9` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-binaural-beats-top.png` | `8cf2b1ddb2b9f9de7abeb9b38d9ce5eb69e7a4e2d1dd246f941cfffaaebac35d` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-busy.png` | `a5d338cdb17771f68885d6f97121e3804fe4cf846c069a43054593bbdeec3b82` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-controls.png` | `ccc3a9145a3f008f1e73c6dce6c8bd871458814001f1c37a3613ee8829eec0e2` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-error.png` | `75bd397b6faa9269dca2d304340770b291cad4fb2e2c66fb52de694a03d67bbe` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-result.png` | `e09694f58cf98b2c77fd71c4e65c008024c4b2fe98138fdb01fae609dcecd5e8` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-dtmf-generator-top.png` | `abd2ae18eb9d96c66cb734c77a5701c14ddad267e7cd436343ffd40c4a00164b` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-busy.png` | `a7e3c972c649949fa04d331b01af1a28666267ad83ecf87426f0cc2151c8152b` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-controls.png` | `6c56404e06866fade999f0365bb96c8825b080c7eea69b29d609a77dad4f032f` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-error.png` | `bd25d2466e5195711c4009c6a0ffacc52505622230cb79570ed970d9b91ea928` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-result.png` | `2c64fcde83ddeada4d5df54ab06ec96808e04eaba96b50aef0b0b11a53b0d3ab` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-frequency-sweep-top.png` | `401a2d114b35c9177b74ac533f1e65b7187e06b04f75f21135f5dbd24b9d3451` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-busy.png` | `4d63bcd23dc187381331d3b5394acaa89dda3d560cb178a9d598dc4e845f5f65` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-controls.png` | `e230f1651b5ebcc522647cdd9aca9005cf72490a1d188443ad6a5608721d281b` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-error.png` | `2e934ceb2d40ed40279c2e932349f965eaddc3690a5534963eb5f8d969159e62` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-meter-popup.png` | `e006961549d18fdfdd0411a3b789c8677ea3670a14dc36f5797f31f82b959dde` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-result.png` | `0ceea214a8a5e0bab9d7070b27c12914e9c111f246eb0f5bb6ac8e7d8a15b068` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-metronome-top.png` | `d7125588fdd584eba6c6b9a06ca857e5bbe0c65f8cd810480e563e8028d9f213` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-busy.png` | `290a15146ebf01316b30a1cac136802145a20be4eaf70e2af8cc0408706fee2f` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-controls.png` | `b8135d8c5c45834a4327c429646003e053c3bd6c290e29d998e06305aca25897` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-error.png` | `c02f31bc1fa67b141ea8ee1a6cbbbed741e2ef4007d1ff09cd6433f0fad6ebcc` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-precision-popup.png` | `e1149d1cedc744404aeeb269b2743a4195cac54981b143c74f85d008e95a069e` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-result.png` | `9c071438e200e5f705448be6ea505d48b593ca95716aea71b2070499ea2e5522` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-normalize-audio-top.png` | `97d9421504c6224401b02a6de7f80e41c42214406dacf9ba0ca3865315f06728` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-busy.png` | `2ae5aa3723a95f09b4f25ffc7029e0d1f22c5e4a99ed8e3b8a8b1fa40a050de3` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-controls.png` | `caabbc6a2f0e61e060cd4058aff6380c6fe1a9e5783c20b1961862fb78fdc067` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-error.png` | `8f7fb5d3a1868f8ac24ca183df015ad1d62f2bc840e9c66f127a49d5540d67ff` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-result.png` | `f0d62822b28185ab7225d642d0f6f30bfd8d8f2a1fb4eea3e611aadb54d3b83c` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-top.png` | `c94607fc7443aa82802c1b71ec365d4a333d6275a1e98b2b94cf1657406d73d2` | Exact first-run reuse |
| `audio-lab-captures/narrow-dark-tone-generator-waveform-popup.png` | `5b72416831eb9c4b5a14d2c1ab17c0d65ce83fbd96a76e9d118e21c8306b4434` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-busy.png` | `342ebae6b53f1743a3265e4e195ebda526673d28611953869ab2df42af416424` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-color-popup.png` | `935bfd984210014948cc0306fd105b67b1ef20d2e3fbf30cfbb310309c9e5059` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-controls.png` | `54e535c86c63579436022ceb7ff6390a62519bd91012a5f006f3bf4662d90480` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-error.png` | `4250187a53c480fd33e1fb850824c7082ba066b83d8585bc3298c19fcdc8432d` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-result.png` | `fb0cc0b5edc6b023be9a5a306b3d39e3c8f28065da86d5c2b7522628f8bd13c6` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-noise-generator-top.png` | `5ba097396f018cce2eabc4527d9a96b197dfd7711fb00334427fe40ef5b87c20` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-remove-silence-busy.png` | `a3f6ee854dea5bbbcbe866608e290d781af5e9288db7d5da548737378d0d4f1d` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-remove-silence-controls.png` | `8f92cf4153dd389d103f432b920ec69217be436d22b2fbe1c648cc74d6604fc5` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-error.png` | `744cd509a1d0713ae2be6426d274348c40bc3a91e2d6aa7b21478cc2a37f4a80` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-remove-silence-precision-popup.png` | `fd3bfbb42e123bc9b5e9b757d35d5474529674221792f8a8750355539213a3d2` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-result.png` | `2bca0386e9a4299cc36f4eb0dfc0c7f4de0817bab12673a2c251d7111992f664` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-silence-settings.png` | `35112e6fc00f2657f717eff322bf94b75eafd34f6110a4adb5d1515e96d28d74` | Individually viewed |
| `audio-finish-captures/narrow-dark-remove-silence-top.png` | `904cbd80726fe53055271cd023deb37044bb312c98a7a5b7001e8c9ca21bf003` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-reverse-audio-busy.png` | `0b3805f19dde4a2441bc436d1ff17fe0bcd778ab284fcf1b9345bd1413561dfd` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-controls.png` | `24227fe88a0f4368b43995b56c9831888ec44ef8f19d010d305531e5a029bc22` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-error.png` | `02508fd388770bb39cd6a23d20f4659f689f2f370d017da4d387b71a264ea304` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-reverse-audio-precision-popup.png` | `597bc1363526a4423a8b54d7e749cd970231e2ae08d3381a7f742466526be899` | Individually viewed |
| `audio-finish-captures/narrow-dark-reverse-audio-result.png` | `0d923c6f7b6e368977f99ebc0725fedb18d6d02a4344ffe192083e956f4133af` | Exact first-run reuse |
| `audio-finish-captures/narrow-dark-reverse-audio-top.png` | `f38a23fc4997125c79323981570fdb50517b75904c5a9f3e3aba1534ac7ed6a8` | Individually viewed |
