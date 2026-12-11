# Media density narrow review

## Final review — run-eygsm435

**Verdict: no blocking narrow layout defect observed in the 154 captured states;
accepted with the polish and scope limits below.** This is a component visual
receipt, not a release, phone or actual-app acceptance result.

Capture root: `artifacts/media-density-component/run-eygsm435/captures`.
Reviewed on 11 December 2026 at 360×640, dark theme and 125% scale, across all
23 Media tools. All 154 earlier `run-bkht62z8` images were individually opened.
For this final delta, **56 changed images were individually reopened** with the
image viewer; **98 unchanged images reused those reviews only after exact
SHA-256 equality**. No montage or representative-image inference was used.
The full final ledger below records the method for every image.

### Final changes and findings

- Preview time and Update preview now belong to the Frame preview panel for all
  six video transforms. Narrow controls stack above the original/result images;
  image aspect ratios, labels and source/result distinctions remain readable.
  Settings and previews still require vertical scrolling at this width. The
  preview-target captures intentionally start at different scroll positions;
  a partially visible time field at the viewport edge is not a claim that the
  complete preview panel fits at once. Desktop reachability and busy disabling
  are tested separately by the focused component regression.
- The previously faint unchecked audio options now have visible outlines in
  Extract audio, Fade audio and the related converter/speed/tempo/pitch forms.
  This resolves the specific visual concern recorded in the historical review;
  it is not a measured contrast-compliance claim.
- The final changed dropdowns remain inside the viewport and have readable
  choices. Compact source actions, fixed Inspect/Save controls, output names,
  wrapped errors and all unchanged waveform/frame/color-picker states retain
  the reviewed layout. The long-name and busy-join captures match the earlier
  individually viewed files exactly.
- No new blocking overlap, horizontal overflow, lost fixed action or confusing
  output/source label was observed. The synthetic image colors are test fixtures,
  not evidence of runtime media quality or stale-preview behavior.

### Remaining nonblocking limits

Join uses a nested scrolling queue; later sources and reorder actions are not
all visible in its initial narrow view. Dropdown rows remain denser than primary
44-logical-point controls, and their blue selection differs from the coral form
accent. Small metadata/help text and the waveform heading near the right edge
remain polish candidates. Color pickers occupy most of the remaining height and
cover the footer while open, with Done available. No touch-target or WCAG pass
is claimed from these pixels.

This review does not cover a narrow light profile, physical phone, native file
picker, screen reader, actual playback, or physical keyboard/mouse/trackpad
interaction. Scroll-edge fades intentionally hide partly visible content.
Component behavioral checks, desktop captures and subsequent native checks have
separate receipts. All earlier findings are retained below as historical evidence.

### Final artifact binding

- Narrow manifest SHA-256: `e52290937fa9eeaf38a48fff2a100899d661394cc5b5b6c1e5e86a385c904418`.
- Component report SHA-256 at review: `de60c8545e2a5721c24fc6d88a9b37dbb687f67666d8875e90080bb6975b0753`.
- Component report status at review: `passed_pending_visual_review`; this receipt supplies the narrow visual verdict only.
- Narrow PNG bytes: 8,021,209; 154 images.

### Final image ledger

Paths are relative to the final capture root. “Exact prior hash” refers to the
individually opened preliminary image and its retained ledger below.

| File | SHA-256 | Review method |
|---|---|---|
| `narrow-dark-library.png` | `0d0ad73e0e3836e0490584fddadcd4d101c775e4042c81dbae3537429628cc0d` | Exact prior hash |
| `narrow-dark-video-trim-top.png` | `5ad4cd5f4a7c8de2e452a604d0c574fbd41407b5e360f1adcdf233b99c69c653` | Exact prior hash |
| `narrow-dark-video-trim-controls.png` | `092d6061b64a402f000df8879abdcdfa94f6e04c4e0658575d274579fa27b0b2` | Exact prior hash |
| `narrow-dark-video-trim-waveform.png` | `ba5b670cd6b7cdba6ccdc5b8dc1a9a73a3b31388bee474db7b3296f673dbf4ab` | Exact prior hash |
| `narrow-dark-video-trim-result.png` | `7f9e6f74edc28332d652c79ad793de48e788987bc44a232fbe2f1de859feeef0` | Exact prior hash |
| `narrow-dark-video-trim-error.png` | `28f0b2aeb4b9792e00f88e5dfc8902be38a115f70721301c7e15125369bc4572` | Exact prior hash |
| `narrow-dark-mute-video-top.png` | `964c4c6ee8a57c847a071fc1fea830536ceb4a41cf9580d35ed8d05367a479a3` | Exact prior hash |
| `narrow-dark-mute-video-controls.png` | `95350ab74f6c5f0dafcfd20203a2c588a3b32fd810dd4ff940f9ec4aaa54eb51` | Exact prior hash |
| `narrow-dark-mute-video-result.png` | `5f3a0bbb59cb2a4b0607a9e946bd2880da494206201ca25496406403b3da5677` | Exact prior hash |
| `narrow-dark-mute-video-error.png` | `f93f2fa9eafa5003c4d37b61ca745fbeb3ddced2a76d35c092a9d8ee542da4a2` | Exact prior hash |
| `narrow-dark-extract-audio-top.png` | `9cc3cc423cd649ef7c18a8fb0dec646b7a12407f81964ae4875a1d5a73a9ebfc` | Exact prior hash |
| `narrow-dark-extract-audio-controls.png` | `3ac7ac2f1255be53ad11dceb7ea8d8467128ca4a9c6b8eb85f2c1d6e1451951e` | Opened final image |
| `narrow-dark-extract-audio-audio-options.png` | `af424d613dd69e919429ab281ace6367315045fa674007a46748727d3d2df58b` | Exact prior hash |
| `narrow-dark-extract-audio-waveform.png` | `4b4d457b849aa772a0a76e6199478683559ce3c9d95083d1b78ba7cc34e9ed38` | Exact prior hash |
| `narrow-dark-extract-audio-output-options.png` | `b88433ad5d24dd35b073feb1828dfa63b1ea730a4634ef76be4b6b67d9bc61ac` | Exact prior hash |
| `narrow-dark-extract-audio-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact prior hash |
| `narrow-dark-extract-audio-error.png` | `7df9ee050ab1a5c2a4d754ddb7dd8156f8a27210795ac24a7608a5fdebc035cb` | Exact prior hash |
| `narrow-dark-audio-trimmer-top.png` | `a8765689a1cfc4214255acff93532f5389992608aa097babf01ba03de452a023` | Exact prior hash |
| `narrow-dark-audio-trimmer-controls.png` | `da4af5232153ffd0726d7e85ebba3b06b1d3f7e9f4c59047523c0d1c61f05136` | Exact prior hash |
| `narrow-dark-audio-trimmer-audio-options.png` | `8492a70c2960bb4988a17206cc6a023ccbd5e9d391bd515542596fa0ae0cec81` | Exact prior hash |
| `narrow-dark-audio-trimmer-waveform.png` | `46be346f1dba90c32db7b65d5bf97a7486eb672c5b3bfc2e7206b2e6f7b7c112` | Exact prior hash |
| `narrow-dark-audio-trimmer-output-options.png` | `d7623f0545cc2f5eb7f426538454c936aaaf2db7396a92e16266d6623c634c48` | Exact prior hash |
| `narrow-dark-audio-trimmer-result.png` | `ecb06a762a411f70fa0fb5943d1dc8d7810d359468df5298a50dc28fca7720d6` | Exact prior hash |
| `narrow-dark-audio-trimmer-error.png` | `886e5427cdb9d210527799f8275e31b3176dc864ef29ec8cd7fd6c45b6bd209c` | Exact prior hash |
| `narrow-dark-audio-joiner-top.png` | `99c96a1e29be879cf03cd53566905f3ed5932906c243bbd55135ea52c65aa771` | Exact prior hash |
| `narrow-dark-audio-joiner-controls.png` | `7bfd0f9a7e2d73a8ec6c32248cc5f65072cccab7d0a8751aa2bda89f2189414a` | Exact prior hash |
| `narrow-dark-audio-joiner-audio-options.png` | `6df97e64a40fe85d6db593a2e95f4b8f2f912e314e6f5971f65cf7964fbc0978` | Exact prior hash |
| `narrow-dark-audio-joiner-output-options.png` | `aa251dcc09e59eb7f0f132511dda792cf1cc15e7a84f5bd4126eaed609815c00` | Exact prior hash |
| `narrow-dark-audio-joiner-result.png` | `6db36a8f6990a17267c270b0662fdfc8520a750ed0252cac9507f13888c85b8b` | Exact prior hash |
| `narrow-dark-audio-joiner-error.png` | `8a75ea77a422ae99ed91d2a9537966a82bebff95f218c67beeedd3dcda7c81a4` | Exact prior hash |
| `narrow-dark-audio-volume-top.png` | `fc8476d69c3c4199cee6554050ae14b5a2d4c1c2e1c78c9a75ba1cacbbaac80f` | Exact prior hash |
| `narrow-dark-audio-volume-controls.png` | `ed5b19edfaa6ab4193f404609ed010d72c8f494548c169df516c8121fa313ee7` | Exact prior hash |
| `narrow-dark-audio-volume-audio-options.png` | `b4039d48326f5eb00639c46c0d39268ef598eb211c0378813d375ca3357948c3` | Exact prior hash |
| `narrow-dark-audio-volume-waveform.png` | `535365c3d3730a65f6d4e68c39cfe29e58d8a0daeb62db73aec1a3b33858d55a` | Exact prior hash |
| `narrow-dark-audio-volume-output-options.png` | `137ea8f940086f1e1a3b2fc499c5f631dcf5044a0b591b1e23924f0cf63c8d5b` | Exact prior hash |
| `narrow-dark-audio-volume-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` | Exact prior hash |
| `narrow-dark-audio-volume-error.png` | `3db61e6f42e6da65ae0ac9c25d15a1b7232c7bc3bc6f4b5e9a0ed5252ea49480` | Exact prior hash |
| `narrow-dark-video-inspector-top.png` | `62c6ae5c7609341a4b91839efe3c5d8a82f475a1d7ce06865784a5a145a579e4` | Exact prior hash |
| `narrow-dark-video-inspector-controls.png` | `34edbd690d238ac9d800d6df8c58af6b32a68767541186aba9696d720d374c1d` | Exact prior hash |
| `narrow-dark-video-inspector-frame.png` | `7edc3dfc967e9fe8cc4728ebc1bcb381669447a8c6dfaebf24cf8cbc0faea5c8` | Exact prior hash |
| `narrow-dark-video-inspector-result.png` | `7c337831e24d17c07854440e2d25464f2680b84e1fea527945ae9219956027d7` | Exact prior hash |
| `narrow-dark-video-inspector-error.png` | `6dad2786a30a95cedd3da28e1cb890ec929c7ec72d32b48d9b808c9d2201e41f` | Exact prior hash |
| `narrow-dark-audio-fade-top.png` | `345cc0b7ea1d2543cf7b663e13fec79de9365e9cc3b6d774585e516f6bc9df1e` | Exact prior hash |
| `narrow-dark-audio-fade-controls.png` | `b32f999d64796d41b87f3f110e76f51563da588bfbc31295e73d4e232b1641df` | Opened final image |
| `narrow-dark-audio-fade-waveform.png` | `df4c7ecf8006b89ef6c341a710acfa0a68c749570e8e3f817f058840f7cdb47e` | Opened final image |
| `narrow-dark-audio-fade-output-options.png` | `e635311cdf778d790223a40f2f19e2656821b370a19e92b4e82d3f1ea9adae49` | Exact prior hash |
| `narrow-dark-audio-fade-result.png` | `88e9c352adf038b190e265de673b02650623da992edefdca6089b4cf01673e9e` | Exact prior hash |
| `narrow-dark-audio-fade-error.png` | `9fc3ebb98cc589a196f57585a4dda3032e2f2c0aa4e12b53a487e21e8a8bcd8f` | Exact prior hash |
| `narrow-dark-stereo-to-mono-top.png` | `90e43b26f0b5944fad8c587576450dc7d75c07b7c95ed4bc913902a9e8ca66af` | Exact prior hash |
| `narrow-dark-stereo-to-mono-controls.png` | `a652dfc7e6b00f929234221713664b4e973ca9c2a180ea2ae0fdfce858db052e` | Opened final image |
| `narrow-dark-stereo-to-mono-audio-options.png` | `3d632ec4c149e4ea7e4ad2b5d8af100147eceeb34cc2a40fdca1bf411ac3898f` | Exact prior hash |
| `narrow-dark-stereo-to-mono-output-options.png` | `ce08eb247ba6a7d763ebd2fc4e97dee38b27bdb4e84b6d56dd4e43dd9e3bcf22` | Opened final image |
| `narrow-dark-stereo-to-mono-result.png` | `29f1d931e4527ad0a71a3ad83939329799f9bc84d73a767eee2c31877bdd45b6` | Exact prior hash |
| `narrow-dark-stereo-to-mono-error.png` | `a056cea80ea6f9b5347cc99bf5df14b90657e4baef6654236fb4323aaee4d8cd` | Exact prior hash |
| `narrow-dark-audio-inspector-top.png` | `f8001b7cf7dc022b51aaeb02296b035d3c05ec50c8819d500e1d8ca86cea38e7` | Exact prior hash |
| `narrow-dark-audio-inspector-controls.png` | `39321a27062f7a0db1f89448b83821b092a2aac692d3db6774eb26c74f5eeb78` | Exact prior hash |
| `narrow-dark-audio-inspector-waveform.png` | `665d09c1bb5ebdb3a32715c93229955cb1f4fbade50b7cd1d05567d2d71fc283` | Exact prior hash |
| `narrow-dark-audio-inspector-result.png` | `e99bdefb58ed8675eba8628e3d8bff35f0751a348cb28104e5b9e97300b70b1e` | Exact prior hash |
| `narrow-dark-audio-inspector-error.png` | `9186eddf51b6f1502ee5d1b8ccffd65be4b7ad47ee3e518ce707b59615f85b34` | Exact prior hash |
| `narrow-dark-audio-waveform-top.png` | `c5acb51d3634b332e6a92c2b280f03e7814b7bd9608047cc6d24d3631e5b6fee` | Exact prior hash |
| `narrow-dark-audio-waveform-controls.png` | `00aea19d8f1cdd1ac8d11fc2065cb3518d13f358095d9e8bba0eb65dbbb3f34d` | Exact prior hash |
| `narrow-dark-audio-waveform-waveform.png` | `3c131fd598ee3db723f2c99a08ca251827030bf60efae2cb21d3d1d562b4cf59` | Exact prior hash |
| `narrow-dark-audio-waveform-result.png` | `00efb07152d2010aad17e42da1606d8de435002e70bd5fd45683fb77e8dae9c5` | Exact prior hash |
| `narrow-dark-audio-waveform-error.png` | `3567099092816992804d152070674d2dedf27ea9e4816098b6746be7f4d4b096` | Exact prior hash |
| `narrow-dark-audio-converter-top.png` | `924c9466dcab387fee5ec81df7b39e65894a24a4a031aed6138c58c577427bac` | Exact prior hash |
| `narrow-dark-audio-converter-controls.png` | `ca67a0fc847a7bb478cf6988bb4f10b76e5916a2ea30d5f95ca72b10ad29028f` | Opened final image |
| `narrow-dark-audio-converter-audio-options.png` | `81036ab9e80096e1b6fce8598788f7a6428e0a674b8ef2a65d95c407ea700c1d` | Exact prior hash |
| `narrow-dark-audio-converter-output-options.png` | `600b165cf0973ee6936f9d1e30f79e47a142a83b85f0f7a33e132c39fff41242` | Opened final image |
| `narrow-dark-audio-converter-result.png` | `04705bcc393f50bb3b498a547fde0e25b794fcb67b263c482da298c40c942c6d` | Exact prior hash |
| `narrow-dark-audio-converter-error.png` | `c67967155e1d22de527392b3f3cb67dca23bf14aa56c1bc70e3eb6f0883f397c` | Exact prior hash |
| `narrow-dark-audio-speed-top.png` | `3ea4d395cb1fde8f33822a3de24bd73752e4e18a620cdc8db328cf14d69cc1b2` | Exact prior hash |
| `narrow-dark-audio-speed-controls.png` | `e57f040c8e23df18b89b6875faa4d31273755796ec809d8cd7c1434793cc7982` | Opened final image |
| `narrow-dark-audio-speed-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact prior hash |
| `narrow-dark-audio-speed-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Opened final image |
| `narrow-dark-audio-speed-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact prior hash |
| `narrow-dark-audio-speed-error.png` | `b5598abc1cc0d34056273621384a5818702d912f7af6fc7eba5b84289d664f83` | Exact prior hash |
| `narrow-dark-audio-tempo-top.png` | `14a4fbc58d2e1c2935fb93070df98b2a897b0c6a5e7c9c4f9ce651a9b0ff5fd8` | Exact prior hash |
| `narrow-dark-audio-tempo-controls.png` | `faf7d08b6552af82811a1443e63c2f86e08b01c8326ec7858e18cf1e07c394af` | Opened final image |
| `narrow-dark-audio-tempo-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` | Exact prior hash |
| `narrow-dark-audio-tempo-output-options.png` | `41b585acae6c821364bcf82564c7df6a6417672b3ba5e692bac40e95761111a9` | Opened final image |
| `narrow-dark-audio-tempo-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` | Exact prior hash |
| `narrow-dark-audio-tempo-error.png` | `069be89dfd320f4a824beb9fb6172e522cfb48dfcc5abf094ba9d87c6908bb6c` | Exact prior hash |
| `narrow-dark-audio-pitch-top.png` | `70be7cfc046fbad2ace57631331a6f76ccc354937b9f47b3aab9b881530758df` | Exact prior hash |
| `narrow-dark-audio-pitch-controls.png` | `27c5aeb059a416a71f3da9a4a9ef67b6bb74184ad65550f70364f6c5a944ba9a` | Opened final image |
| `narrow-dark-audio-pitch-audio-options.png` | `878a54d366d571b174352cdbc905356470f4314157878b71d88063b2b375feb5` | Exact prior hash |
| `narrow-dark-audio-pitch-output-options.png` | `ac64543f7d81e4e9c13dd4328e316ca847bf537ff4242e63ac2f61fe739626b2` | Opened final image |
| `narrow-dark-audio-pitch-result.png` | `05488ae32be2ba389050720510ea0680fd86eb2553fb2a7d228ee09faff0d5d9` | Exact prior hash |
| `narrow-dark-audio-pitch-error.png` | `48e86970bbea533ef43a737f709343c1013d27e829d28c08abe401f2d35ec33b` | Exact prior hash |
| `narrow-dark-video-resize-top.png` | `215c056cad71723f612b93694154a682558a40b3d4b95b260e4c976d2aab4303` | Opened final image |
| `narrow-dark-video-resize-controls.png` | `e23efec2f3f963945dc3cdbbd942522432bdbfb7510a60a87d8f340813c2e6cb` | Opened final image |
| `narrow-dark-video-resize-more-video.png` | `1f7a3056693f5cb55aaa0e5603460e86ab7d31f8886550ddc879f41e6483f3c6` | Opened final image |
| `narrow-dark-video-resize-video-preview.png` | `b5006a4c7304c853d6457ac524f62c3c4f0db10027f578daefcd753d16101839` | Opened final image |
| `narrow-dark-video-resize-result.png` | `471f3e9851342c9610e4300bac24c908fb0d84bb42594dec12ccc80576a5bb7b` | Opened final image |
| `narrow-dark-video-resize-error.png` | `010912a89d982bee7c6b80cd8fe2d613b153617ddf548e6977552656f81528e8` | Opened final image |
| `narrow-dark-video-crop-top.png` | `6ad5166e5bfc967345050b9d89bb0c582615083198551adb472cc460f2cef12d` | Opened final image |
| `narrow-dark-video-crop-controls.png` | `8d039725637d43ae0fb69418c23db3a358fac1533630ed6f32376d565b2fabfc` | Opened final image |
| `narrow-dark-video-crop-more-video.png` | `8582f667294059b3aa860c3e846dd3e713d120af0618362214168e37610707b2` | Opened final image |
| `narrow-dark-video-crop-video-preview.png` | `6e54eaf8c046a9e2d69a65c99421893c9c3d92d056b7ccbd891f6a13a6e8a123` | Opened final image |
| `narrow-dark-video-crop-result.png` | `17948922b970051098ed4f370c5e137630e2bad91fa9f7651303f69155472f02` | Opened final image |
| `narrow-dark-video-crop-error.png` | `7a2257745d5fae4383bc941d8d5c804d7865b8dd04a84d0a89cc57d497aeee1a` | Opened final image |
| `narrow-dark-video-rotate-top.png` | `167b52c5a69a78f6074eee2882ceead0b46c603b5293a79c154e9377d4a7a342` | Opened final image |
| `narrow-dark-video-rotate-controls.png` | `dbe72ea700eb2f3319b7f95886a2f753058317c2ee98d52258480a5ed67645d7` | Opened final image |
| `narrow-dark-video-rotate-more-video.png` | `0a20588d03fdb92ea8b203468d3eb15c4733c452c2e3bcd1995adc168a279fd5` | Opened final image |
| `narrow-dark-video-rotate-video-preview.png` | `9eb802112ba47406c937a8bc71958b660f83000df278b9145601042f31cd2cf6` | Opened final image |
| `narrow-dark-video-rotate-result.png` | `ba7e804331fed48e2a0f5d71f0791eb1ccc15c00f549e2f0e05f735fe0786521` | Opened final image |
| `narrow-dark-video-rotate-error.png` | `135ef3387f4ae84b0634d449bcf3a000c77c15e981084d558733a2cf9752a7ac` | Opened final image |
| `narrow-dark-video-speed-top.png` | `c1dfc3b3ddf600d5f61cc8dbd50059073edd519a9ae9aa0f8a3a081a9473f20b` | Opened final image |
| `narrow-dark-video-speed-controls.png` | `2830fe076b1964c9b24b433d5d885ac9f9ee490c9397646e5bb93eace7fddcc2` | Opened final image |
| `narrow-dark-video-speed-more-video.png` | `bd10e7e68108a6e81d000a5c40eaf504cdb9f5eb2cb8f0bcced787cbb60d1f84` | Opened final image |
| `narrow-dark-video-speed-video-preview.png` | `2d1a2fa8d1be785914d5952d79fbb13c8eebdc808ea6165bf0523cd3e8abe626` | Opened final image |
| `narrow-dark-video-speed-result.png` | `60c8c5a0e4bec4dffc4bcd463a8854ae1866ac8ac17702eeaa9622d22fc37fbc` | Opened final image |
| `narrow-dark-video-speed-error.png` | `d3baa14a430292d014bee4890a10ab38a3a4b3e0aa5a5c55aa6d53fc8f1deaa3` | Opened final image |
| `narrow-dark-video-converter-top.png` | `c767f11133574675e6e4527296cc14fc6f4cb894acb92c3208297c925058c1ca` | Opened final image |
| `narrow-dark-video-converter-controls.png` | `e10d46feb71ec59760c764d5ebfc8267dceca13f1202d55dfd9fd25c3c500f13` | Opened final image |
| `narrow-dark-video-converter-more-video.png` | `de8bea456a5a716e6b88b43204d3573bdc69c41b84a55a0d8aaf19c3972a7ad5` | Opened final image |
| `narrow-dark-video-converter-video-preview.png` | `ba2ff7ba8f787355326c4fe8e5b669a78c3b4d7d552788886fea95f17f346895` | Opened final image |
| `narrow-dark-video-converter-result.png` | `703e16e65cbdc68272b7771a090b3634d632e685c6f098501032bf00485ca224` | Opened final image |
| `narrow-dark-video-converter-error.png` | `2376e6e96730635a0e785e72da3ce63fe70b6b503775e60365a4014371c1b08b` | Opened final image |
| `narrow-dark-video-compress-top.png` | `4082803552d82fb9850941e9654843de6ce69368ed2736843df88a2659592b96` | Opened final image |
| `narrow-dark-video-compress-controls.png` | `15bfe573b0aedb1a933f0d7f67ebe540741f6d754551647d1655d62270467e81` | Opened final image |
| `narrow-dark-video-compress-more-video.png` | `862f38af037f21df8b3599651e8bc36ce7e996fa7355a9637d56e4f3f44d1fa3` | Opened final image |
| `narrow-dark-video-compress-video-preview.png` | `09c4e2acf39850848e3d3d878c70025f7d7d6275843b90d931d77f762ae7e3b9` | Opened final image |
| `narrow-dark-video-compress-result.png` | `a43665ffbdd152491b0135d4cfdcf5851c2a27912287e2f43ef5f663d5760cc6` | Opened final image |
| `narrow-dark-video-compress-error.png` | `b2f55db3c7076e87277dd2699b79057ba11754a9d77933d52c0aca9d86df6fb5` | Opened final image |
| `narrow-dark-video-frames-top.png` | `e47dd0ce08cb2b1befeae43d95a5df8c04bc487b5480e65cbe6b7d27cfbc65db` | Exact prior hash |
| `narrow-dark-video-frames-controls.png` | `36a8ac0905bc5b4d01e790770bfedbeb5600badbf2bd25212cad77caab07652a` | Exact prior hash |
| `narrow-dark-video-frames-video-preview.png` | `f28d5ab6ef80f3f4649c233be8002cad3b4ad3733869f83161bb5ac858790c6f` | Exact prior hash |
| `narrow-dark-video-frames-result.png` | `91ad8b801b1d4abeec9bf03e5b154cf356b2ffc7b0408a14d22d85c34f3440ba` | Exact prior hash |
| `narrow-dark-video-frames-error.png` | `8528b9852c5ba908d418179fc53889ae7789ecf53abf57e9f227e26921f0218c` | Exact prior hash |
| `narrow-dark-video-thumbnails-top.png` | `56d39431086a20ebf12568bc698cb9fca941db26c53b47327c872d0318a419ef` | Exact prior hash |
| `narrow-dark-video-thumbnails-controls.png` | `a274331a2f3574a2b9579a6e0e489be9749ad597af1820942ab110050c97b309` | Exact prior hash |
| `narrow-dark-video-thumbnails-video-preview.png` | `6d6172d93383ff2b83f32b249e449a37b8e671db489fffdb1b1bf1583d985d5b` | Exact prior hash |
| `narrow-dark-video-thumbnails-result.png` | `ecd15aea2f7f77088466801e880f9ce9ad7b089ff50124b4e69832aa76aadee0` | Exact prior hash |
| `narrow-dark-video-thumbnails-error.png` | `265e92a43658e4715201aa04c9bb0f3bca665ec2cc7a23d419984f2c73b0b730` | Exact prior hash |
| `narrow-dark-extract-audio-track-popup.png` | `d21061cded31f83c49c565a8e0b454d000279272953e60649690b854e1134073` | Exact prior hash |
| `narrow-dark-extract-audio-format-popup.png` | `91c75c48c19f69099295f0b0672c367f8f808c2ef7d393d180bd8bb83aa18173` | Opened final image |
| `narrow-dark-audio-converter-rate-popup.png` | `4dc0118e5c9203bf8ee2912d90731c1eb7e04bdae95daf1d85d90adb61f92bec` | Exact prior hash |
| `narrow-dark-audio-converter-precision-popup.png` | `7669e299b5be99b9fc43548c7d4654fedef6f00935c91a3af746d4832d11d320` | Opened final image |
| `narrow-dark-stereo-to-mono-channels-popup.png` | `55e483e90ee3de293d29e1e7f18dd13e8dcd729c52922249da98b2ee0304405e` | Exact prior hash |
| `narrow-dark-audio-inspector-save-popup.png` | `fe96e79a075f6d84a524ecbd7662782c9ef85e3ea8ce34cb0514823f0be3931a` | Exact prior hash |
| `narrow-dark-video-crop-crop-popup.png` | `e28947575f9a7a716fbdf67e8d7193c4d2a70a3923d85449fad0369995d257fa` | Opened final image |
| `narrow-dark-video-rotate-rotation-popup.png` | `5577277aebd53784fe6cd6ce7383ee084c31487075259efe215e289cc24bde88` | Opened final image |
| `narrow-dark-video-converter-video-format-popup.png` | `a7df593c525ecbea281a41fdf7992594b0b011479b9b1da859dce91d10dc54d0` | Opened final image |
| `narrow-dark-video-compress-quality-popup.png` | `a781399463814df92d4ab1c051596902ca874d6ae168c410b0548f6e6a7a000a` | Opened final image |
| `narrow-dark-video-frames-mode-popup.png` | `cd4136350642287fd3f323b0eda6751661449a17630f19b5e72706b9465e9651` | Exact prior hash |
| `narrow-dark-video-thumbnails-image-format-popup.png` | `f9a1076fd67be83168fdc05c3ffe70db849c297ea0b0ffa8de2921d1d9625a76` | Exact prior hash |
| `narrow-dark-video-converter-fps-popup.png` | `b0e90ce5a8afefe35d668837ab7e0337212518b5e9bba7f7f3bcbae6c639f63e` | Opened final image |
| `narrow-dark-video-frames-many.png` | `9e5e0d88c5af0ed79b277eda6218388bf9c6ce17e66757ac38b12c96521e8825` | Exact prior hash |
| `narrow-dark-video-frames-png-selected.png` | `5b7013f2c03168d422a1e2d0b0411ceec6ae9b08494ea5242c7e9ff1db709504` | Exact prior hash |
| `narrow-dark-video-thumbnails-png-selected.png` | `2163d09fde31e8726360a29e3dcdf23328d6a22225a1ba95f3f141024da4246e` | Exact prior hash |
| `narrow-dark-audio-waveform-foreground-popup.png` | `d6e7e5b975ff790efc45fccc2cb439f62a3b94202455887c5fd250cdd484ee5e` | Exact prior hash |
| `narrow-dark-audio-waveform-background-popup.png` | `098e58aa1450733e57f09359473951cd418a7a4f48cd38d04190862aae2e3f2a` | Exact prior hash |
| `narrow-dark-single-source-density.png` | `05621edeca46ef399fe8a94b33f972b642e70973bb8a81c4cf06f05e6d4a926c` | Exact prior hash |
| `narrow-dark-join-busy-density.png` | `704c97adea9d61e0f0f8da541578168eef08a7f361d5dae2fdc7cd54bc14c715` | Exact prior hash |

---

## Preliminary capture review — run-bkht62z8

All 154 narrow PNGs listed below were individually opened with the image viewer
on 11 December 2026. No montage, representative-image inference or hash reuse was
used. Profile: 360×640, dark theme, 125% scale, all 23 Media tools. The two targeted
density states additionally inherit the actual host's spacing before local layout
overrides. Capture root: `artifacts/media-density-component/run-bkht62z8/captures`.

**Historical status at this snapshot: final review pending a rerender.** This snapshot has no observed
blocking horizontal overflow or lost fixed action in the reviewed states. After
these images were reviewed, the six video transforms' Preview time and Update
preview controls were relocated. This receipt cannot approve that later source;
changed final captures must be opened individually. Unchanged images may reuse
this review only through exact SHA-256 matches.

## Observed improvements

- Single-source panels put filename, duration/size and all three file actions into
  a compact area. Add files, Open source and Remove fit within the narrow panel.
  The long-name density fixture truncates visually with an ellipsis; it does not
  widen the screen. Full-name accessibility and exact Open source callback are
  covered by separate component regressions, not inferred from these pixels.
- Inspect and task-specific Save actions remain fully visible in a fixed footer
  with a short source-preservation note. The busy join capture visibly disables
  file/navigation controls and replaces export with status and a visible Cancel.
- Video/frame previews remain stacked at this width, retain aspect ratio and
  distinguish original, result and frame-output labels. Saved image/JSON reports
  identify source metadata separately from the saved result. No stale-preview
  claim is made for states not explicitly represented by a capture.
- All 13 dropdown captures and both color popovers remain within the viewport.
  Menus have readable choices; color pickers retain a visible Done action even
  when the popover fills most of the remaining height. Many/Sheet help explains
  that export samples the source while the time control changes original preview.
- Top, controls, waveform/frame, advanced options, error and saved-result states
  retain readable headings and labels. The sidebar/library cards remain distinct,
  and long tool names wrap rather than colliding with adjacent controls.

## Remaining polish and scope limits

- Audio unchecked checkboxes are still visually faint, particularly Use a time
  range and Mix to mono in `narrow-dark-audio-fade-controls.png` and
  `narrow-dark-extract-audio-controls.png`. Video checkboxes have clearer outlines.
  This is a contrast follow-up; no measured WCAG pass is claimed.
- Join retains a nested queue scroll area. In its initial top/busy states, the
  second source and lower reorder actions require scrolling. The ordering logic
  and busy protection have separate tests, but these pictures do not prove
  mouse/trackpad scrolling or make the queue fully glanceable.
- Dropdown choices are visibly denser than the 44-logical-point primary controls;
  these captures establish fit/readability, not equivalent touch-target sizing
  for menu rows. Blue menu selection also differs from coral form selection.
- Small metadata, footer notes and waveform help are readable in the captures but
  remain secondary-text accessibility review candidates. The waveform title fits
  close to the right edge. Color pickers cover the footer while open, with Done
  available; dismissal behavior is verified separately.
- Scroll-area top/bottom fades intentionally clip partially visible content in
  controls/result states. This is not evidence that every control is visible at
  once. No light narrow profile, real phone, native picker, screen reader, actual
  playback or physical keyboard/mouse/trackpad acceptance was exercised here.

## Individually viewed preliminary image ledger

Paths are relative to the capture root above. Every row is an actual opened image.

| File | SHA-256 |
|---|---|
| `narrow-dark-library.png` | `0d0ad73e0e3836e0490584fddadcd4d101c775e4042c81dbae3537429628cc0d` |
| `narrow-dark-video-trim-top.png` | `5ad4cd5f4a7c8de2e452a604d0c574fbd41407b5e360f1adcdf233b99c69c653` |
| `narrow-dark-video-trim-controls.png` | `092d6061b64a402f000df8879abdcdfa94f6e04c4e0658575d274579fa27b0b2` |
| `narrow-dark-video-trim-waveform.png` | `ba5b670cd6b7cdba6ccdc5b8dc1a9a73a3b31388bee474db7b3296f673dbf4ab` |
| `narrow-dark-video-trim-result.png` | `7f9e6f74edc28332d652c79ad793de48e788987bc44a232fbe2f1de859feeef0` |
| `narrow-dark-video-trim-error.png` | `28f0b2aeb4b9792e00f88e5dfc8902be38a115f70721301c7e15125369bc4572` |
| `narrow-dark-mute-video-top.png` | `964c4c6ee8a57c847a071fc1fea830536ceb4a41cf9580d35ed8d05367a479a3` |
| `narrow-dark-mute-video-controls.png` | `95350ab74f6c5f0dafcfd20203a2c588a3b32fd810dd4ff940f9ec4aaa54eb51` |
| `narrow-dark-mute-video-result.png` | `5f3a0bbb59cb2a4b0607a9e946bd2880da494206201ca25496406403b3da5677` |
| `narrow-dark-mute-video-error.png` | `f93f2fa9eafa5003c4d37b61ca745fbeb3ddced2a76d35c092a9d8ee542da4a2` |
| `narrow-dark-extract-audio-top.png` | `9cc3cc423cd649ef7c18a8fb0dec646b7a12407f81964ae4875a1d5a73a9ebfc` |
| `narrow-dark-extract-audio-controls.png` | `5283ff1755ceab449ecb0bde14ca44ca3e66e1053161d3185fec68856083cc89` |
| `narrow-dark-extract-audio-audio-options.png` | `af424d613dd69e919429ab281ace6367315045fa674007a46748727d3d2df58b` |
| `narrow-dark-extract-audio-waveform.png` | `4b4d457b849aa772a0a76e6199478683559ce3c9d95083d1b78ba7cc34e9ed38` |
| `narrow-dark-extract-audio-output-options.png` | `b88433ad5d24dd35b073feb1828dfa63b1ea730a4634ef76be4b6b67d9bc61ac` |
| `narrow-dark-extract-audio-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` |
| `narrow-dark-extract-audio-error.png` | `7df9ee050ab1a5c2a4d754ddb7dd8156f8a27210795ac24a7608a5fdebc035cb` |
| `narrow-dark-audio-trimmer-top.png` | `a8765689a1cfc4214255acff93532f5389992608aa097babf01ba03de452a023` |
| `narrow-dark-audio-trimmer-controls.png` | `da4af5232153ffd0726d7e85ebba3b06b1d3f7e9f4c59047523c0d1c61f05136` |
| `narrow-dark-audio-trimmer-audio-options.png` | `8492a70c2960bb4988a17206cc6a023ccbd5e9d391bd515542596fa0ae0cec81` |
| `narrow-dark-audio-trimmer-waveform.png` | `46be346f1dba90c32db7b65d5bf97a7486eb672c5b3bfc2e7206b2e6f7b7c112` |
| `narrow-dark-audio-trimmer-output-options.png` | `d7623f0545cc2f5eb7f426538454c936aaaf2db7396a92e16266d6623c634c48` |
| `narrow-dark-audio-trimmer-result.png` | `ecb06a762a411f70fa0fb5943d1dc8d7810d359468df5298a50dc28fca7720d6` |
| `narrow-dark-audio-trimmer-error.png` | `886e5427cdb9d210527799f8275e31b3176dc864ef29ec8cd7fd6c45b6bd209c` |
| `narrow-dark-audio-joiner-top.png` | `99c96a1e29be879cf03cd53566905f3ed5932906c243bbd55135ea52c65aa771` |
| `narrow-dark-audio-joiner-controls.png` | `7bfd0f9a7e2d73a8ec6c32248cc5f65072cccab7d0a8751aa2bda89f2189414a` |
| `narrow-dark-audio-joiner-audio-options.png` | `6df97e64a40fe85d6db593a2e95f4b8f2f912e314e6f5971f65cf7964fbc0978` |
| `narrow-dark-audio-joiner-output-options.png` | `aa251dcc09e59eb7f0f132511dda792cf1cc15e7a84f5bd4126eaed609815c00` |
| `narrow-dark-audio-joiner-result.png` | `6db36a8f6990a17267c270b0662fdfc8520a750ed0252cac9507f13888c85b8b` |
| `narrow-dark-audio-joiner-error.png` | `8a75ea77a422ae99ed91d2a9537966a82bebff95f218c67beeedd3dcda7c81a4` |
| `narrow-dark-audio-volume-top.png` | `fc8476d69c3c4199cee6554050ae14b5a2d4c1c2e1c78c9a75ba1cacbbaac80f` |
| `narrow-dark-audio-volume-controls.png` | `ed5b19edfaa6ab4193f404609ed010d72c8f494548c169df516c8121fa313ee7` |
| `narrow-dark-audio-volume-audio-options.png` | `b4039d48326f5eb00639c46c0d39268ef598eb211c0378813d375ca3357948c3` |
| `narrow-dark-audio-volume-waveform.png` | `535365c3d3730a65f6d4e68c39cfe29e58d8a0daeb62db73aec1a3b33858d55a` |
| `narrow-dark-audio-volume-output-options.png` | `137ea8f940086f1e1a3b2fc499c5f631dcf5044a0b591b1e23924f0cf63c8d5b` |
| `narrow-dark-audio-volume-result.png` | `e40946b00dd258b295235b16e6a55bdf011fa491af9efcd9a97202e9debc495a` |
| `narrow-dark-audio-volume-error.png` | `3db61e6f42e6da65ae0ac9c25d15a1b7232c7bc3bc6f4b5e9a0ed5252ea49480` |
| `narrow-dark-video-inspector-top.png` | `62c6ae5c7609341a4b91839efe3c5d8a82f475a1d7ce06865784a5a145a579e4` |
| `narrow-dark-video-inspector-controls.png` | `34edbd690d238ac9d800d6df8c58af6b32a68767541186aba9696d720d374c1d` |
| `narrow-dark-video-inspector-frame.png` | `7edc3dfc967e9fe8cc4728ebc1bcb381669447a8c6dfaebf24cf8cbc0faea5c8` |
| `narrow-dark-video-inspector-result.png` | `7c337831e24d17c07854440e2d25464f2680b84e1fea527945ae9219956027d7` |
| `narrow-dark-video-inspector-error.png` | `6dad2786a30a95cedd3da28e1cb890ec929c7ec72d32b48d9b808c9d2201e41f` |
| `narrow-dark-audio-fade-top.png` | `345cc0b7ea1d2543cf7b663e13fec79de9365e9cc3b6d774585e516f6bc9df1e` |
| `narrow-dark-audio-fade-controls.png` | `f1bae2401a42468c0f36ad66d872e9a9bcebf0143a62c260f0b42938b73f722e` |
| `narrow-dark-audio-fade-waveform.png` | `74271825e64cf942a4bd73b3ed8eb15fda6ca8d1d017c6b28907956501bc5fde` |
| `narrow-dark-audio-fade-output-options.png` | `e635311cdf778d790223a40f2f19e2656821b370a19e92b4e82d3f1ea9adae49` |
| `narrow-dark-audio-fade-result.png` | `88e9c352adf038b190e265de673b02650623da992edefdca6089b4cf01673e9e` |
| `narrow-dark-audio-fade-error.png` | `9fc3ebb98cc589a196f57585a4dda3032e2f2c0aa4e12b53a487e21e8a8bcd8f` |
| `narrow-dark-stereo-to-mono-top.png` | `90e43b26f0b5944fad8c587576450dc7d75c07b7c95ed4bc913902a9e8ca66af` |
| `narrow-dark-stereo-to-mono-controls.png` | `01fed66f1324404fbad8d6240d286532e3a79433bd5a823c44c5309ee553220b` |
| `narrow-dark-stereo-to-mono-audio-options.png` | `3d632ec4c149e4ea7e4ad2b5d8af100147eceeb34cc2a40fdca1bf411ac3898f` |
| `narrow-dark-stereo-to-mono-output-options.png` | `d9e839ea502ab712f2e1bf27d47b57641121998c53e5f14cf3f6ccd119277c90` |
| `narrow-dark-stereo-to-mono-result.png` | `29f1d931e4527ad0a71a3ad83939329799f9bc84d73a767eee2c31877bdd45b6` |
| `narrow-dark-stereo-to-mono-error.png` | `a056cea80ea6f9b5347cc99bf5df14b90657e4baef6654236fb4323aaee4d8cd` |
| `narrow-dark-audio-inspector-top.png` | `f8001b7cf7dc022b51aaeb02296b035d3c05ec50c8819d500e1d8ca86cea38e7` |
| `narrow-dark-audio-inspector-controls.png` | `39321a27062f7a0db1f89448b83821b092a2aac692d3db6774eb26c74f5eeb78` |
| `narrow-dark-audio-inspector-waveform.png` | `665d09c1bb5ebdb3a32715c93229955cb1f4fbade50b7cd1d05567d2d71fc283` |
| `narrow-dark-audio-inspector-result.png` | `e99bdefb58ed8675eba8628e3d8bff35f0751a348cb28104e5b9e97300b70b1e` |
| `narrow-dark-audio-inspector-error.png` | `9186eddf51b6f1502ee5d1b8ccffd65be4b7ad47ee3e518ce707b59615f85b34` |
| `narrow-dark-audio-waveform-top.png` | `c5acb51d3634b332e6a92c2b280f03e7814b7bd9608047cc6d24d3631e5b6fee` |
| `narrow-dark-audio-waveform-controls.png` | `00aea19d8f1cdd1ac8d11fc2065cb3518d13f358095d9e8bba0eb65dbbb3f34d` |
| `narrow-dark-audio-waveform-waveform.png` | `3c131fd598ee3db723f2c99a08ca251827030bf60efae2cb21d3d1d562b4cf59` |
| `narrow-dark-audio-waveform-result.png` | `00efb07152d2010aad17e42da1606d8de435002e70bd5fd45683fb77e8dae9c5` |
| `narrow-dark-audio-waveform-error.png` | `3567099092816992804d152070674d2dedf27ea9e4816098b6746be7f4d4b096` |
| `narrow-dark-audio-converter-top.png` | `924c9466dcab387fee5ec81df7b39e65894a24a4a031aed6138c58c577427bac` |
| `narrow-dark-audio-converter-controls.png` | `1fc75ef8e58044e40f5b15a4932ffaa56a44224714c2eab0ea702e92725a1d85` |
| `narrow-dark-audio-converter-audio-options.png` | `81036ab9e80096e1b6fce8598788f7a6428e0a674b8ef2a65d95c407ea700c1d` |
| `narrow-dark-audio-converter-output-options.png` | `37873ef9ffb4e14c013ce78cc6a9eb1eca8b950212708b1b9de69bd43f99686e` |
| `narrow-dark-audio-converter-result.png` | `04705bcc393f50bb3b498a547fde0e25b794fcb67b263c482da298c40c942c6d` |
| `narrow-dark-audio-converter-error.png` | `c67967155e1d22de527392b3f3cb67dca23bf14aa56c1bc70e3eb6f0883f397c` |
| `narrow-dark-audio-speed-top.png` | `3ea4d395cb1fde8f33822a3de24bd73752e4e18a620cdc8db328cf14d69cc1b2` |
| `narrow-dark-audio-speed-controls.png` | `c8754ffa6b2b80c53a70e89f2f2b72a8cbf340fa9730f7c2b6e36845ebc25bcd` |
| `narrow-dark-audio-speed-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` |
| `narrow-dark-audio-speed-output-options.png` | `6c70f4e96125f179e6e179ba2ae66451b7386fe68d290d5746bdd0b200a593f2` |
| `narrow-dark-audio-speed-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` |
| `narrow-dark-audio-speed-error.png` | `b5598abc1cc0d34056273621384a5818702d912f7af6fc7eba5b84289d664f83` |
| `narrow-dark-audio-tempo-top.png` | `14a4fbc58d2e1c2935fb93070df98b2a897b0c6a5e7c9c4f9ce651a9b0ff5fd8` |
| `narrow-dark-audio-tempo-controls.png` | `a9793857499bdfec6a89cb9b46a8008415f31c94d269d256f04a6d4850c37f9e` |
| `narrow-dark-audio-tempo-audio-options.png` | `b4165ec43d23f2e2019d020615a2f5721b9743881f4aa8bdcb3609a56356c172` |
| `narrow-dark-audio-tempo-output-options.png` | `6c70f4e96125f179e6e179ba2ae66451b7386fe68d290d5746bdd0b200a593f2` |
| `narrow-dark-audio-tempo-result.png` | `ee1ff523ba802af809faa07e99f11b17a08badd328d90f882820d365373075a8` |
| `narrow-dark-audio-tempo-error.png` | `069be89dfd320f4a824beb9fb6172e522cfb48dfcc5abf094ba9d87c6908bb6c` |
| `narrow-dark-audio-pitch-top.png` | `70be7cfc046fbad2ace57631331a6f76ccc354937b9f47b3aab9b881530758df` |
| `narrow-dark-audio-pitch-controls.png` | `055e066c2436a710ab195195e687659fdb5b4d80b2d20510248a4a51d3d6a3f9` |
| `narrow-dark-audio-pitch-audio-options.png` | `878a54d366d571b174352cdbc905356470f4314157878b71d88063b2b375feb5` |
| `narrow-dark-audio-pitch-output-options.png` | `4bf625ac87e0d15361a61963ede6cc834452e39e7e723d2484bb4dd3ef0c4162` |
| `narrow-dark-audio-pitch-result.png` | `05488ae32be2ba389050720510ea0680fd86eb2553fb2a7d228ee09faff0d5d9` |
| `narrow-dark-audio-pitch-error.png` | `48e86970bbea533ef43a737f709343c1013d27e829d28c08abe401f2d35ec33b` |
| `narrow-dark-video-resize-top.png` | `232fd7bdbc60acae6b37bac2ca1c12ccfe4cf0e05ca57ad1fe4e47f2536ea83f` |
| `narrow-dark-video-resize-controls.png` | `9465e3b263b6380b40bf81f06d797d751fa2da39ee3bc0d76a8434cd3b4d5a42` |
| `narrow-dark-video-resize-more-video.png` | `1171d6a8941af92eb40825d5f331107c90c9caf630f3d665bd6f6b9f182201ef` |
| `narrow-dark-video-resize-video-preview.png` | `4e8018a8e05b32ffeab8cf56cbd65f08077884d12196cf3f719cb2f8e6d418ae` |
| `narrow-dark-video-resize-result.png` | `e0313252ef1d7fc490915b58cdce338c04e1a604d493f3b7066f24272e5d8047` |
| `narrow-dark-video-resize-error.png` | `e96270073bad4372f793d24c3f2570e61eb7fab244065d6c97fbd3f46da4c05f` |
| `narrow-dark-video-crop-top.png` | `fa3587513c5d548f8d02b963cfc1f2ec7e37a06ebd8a09ae4550db4ef3394bd9` |
| `narrow-dark-video-crop-controls.png` | `75adf51a681cc8945806d97b45245876e8a0ad6eee6832a113cec4148245a6b9` |
| `narrow-dark-video-crop-more-video.png` | `b89133359cd69e62f36456d127237d7c4e678553c6ec8f904c58353262b536b2` |
| `narrow-dark-video-crop-video-preview.png` | `f11a93a5d98ee2c82140b8d06840874f5533dd663ca26dc0e7f26bce4aba134c` |
| `narrow-dark-video-crop-result.png` | `5f85eea549c1fee07195ae98015a00943de983a23441f38557aabeb653c59cfb` |
| `narrow-dark-video-crop-error.png` | `8f16dce7d9acf4c8fcdfe00df8fa98a0d4829d4ec1720b1261aa053135b31fe9` |
| `narrow-dark-video-rotate-top.png` | `3f7c15dc983efbd476ffd0de5d1daca3a471edf4f9c5abdb7b5cd64806d56d91` |
| `narrow-dark-video-rotate-controls.png` | `0d62d62aa3c22a2aebf3119f6a255c99a8103d1a8d1c3a5ff8ab347832986bfa` |
| `narrow-dark-video-rotate-more-video.png` | `8531bb1fea0fa8268830fd9b1cf8399e78d2ad1782ae15d5449230075c5cc9da` |
| `narrow-dark-video-rotate-video-preview.png` | `681667b0baae1e4dc3e0c903e08882d9b0b51bcf9bcc6b611bce22ae23da6a95` |
| `narrow-dark-video-rotate-result.png` | `71a32941ca3225453d0c82dec1fd37931379624f04a60ad01d6969b3415911d4` |
| `narrow-dark-video-rotate-error.png` | `32e2fab43ecd832afef05ed6caa0d6902d5de34428dc69be571962c2f21d39ab` |
| `narrow-dark-video-speed-top.png` | `0c0de56bb994ae1fe4ece3d237bb6799056b98ccbfede0a0f009886246140f5a` |
| `narrow-dark-video-speed-controls.png` | `46a5f159f75a04873e022f1a4bc242654a62f5edd120a80bfb5c6f2241719b87` |
| `narrow-dark-video-speed-more-video.png` | `95304459f861e4d78574304079d4c7b912c65e60341058931ffd5fe44993e34e` |
| `narrow-dark-video-speed-video-preview.png` | `ecf79bae8b99353fe49d41b91eb4e3c8145df0f04fe094eb1ac9780614987bb0` |
| `narrow-dark-video-speed-result.png` | `fa2ff7057419d562dc656ec7bb4fc8e64bc98bd20239f1e9ec6d962b79995d9b` |
| `narrow-dark-video-speed-error.png` | `3dbde944de2904aefeed92ed06338a37ac5fcbec2e16647f66ffb01f6fd341e7` |
| `narrow-dark-video-converter-top.png` | `b385b55242d7db4b93fa16ce43e23dd28151d3a89a4e9e7a4fae35d300ccd0c9` |
| `narrow-dark-video-converter-controls.png` | `89d57ecbc06a10893a47466d06fbf6b4a18515614db36f5fb0d5be834cf8247d` |
| `narrow-dark-video-converter-more-video.png` | `493247658a0daed3a880af27677acbbec512320e96d9a84da362cf5ad8fa4ccb` |
| `narrow-dark-video-converter-video-preview.png` | `677c218d9f242c4862c3daed85b14962327e88c403c18601d70ca590f2d9042d` |
| `narrow-dark-video-converter-result.png` | `ee1281c9f023af25a83118fccf7c4252247eeec449f08d3500d0f0dde6cc9de4` |
| `narrow-dark-video-converter-error.png` | `fd8399463742bbc6a25198fd17197c1192e00b58bf31d1ea482c666a53cdadb1` |
| `narrow-dark-video-compress-top.png` | `361afc1667fe3fb1ac7740ea777339e1f4ed30d7dc5ee027cef286f2ce45e3c9` |
| `narrow-dark-video-compress-controls.png` | `078d1f08f65df6c54eff8d0023ba2a5857f65da63c55a9fddf700b08597e58f8` |
| `narrow-dark-video-compress-more-video.png` | `79ecc9b00249912e1c8b79217961432d1e2520497233a63ea170042568aba7f9` |
| `narrow-dark-video-compress-video-preview.png` | `8f732aaa73533639176faac0833569d234b642e4d26bb58cd5e1d1a4d001060d` |
| `narrow-dark-video-compress-result.png` | `56523e04117bdf10e816256eab06efd0fd66648cbcfe758e0196424b8b2c2b20` |
| `narrow-dark-video-compress-error.png` | `44ffc208f75d2cbf19aa0a2231ada0ccd4e8ec153891d47d5a5adbf4ea8669c9` |
| `narrow-dark-video-frames-top.png` | `e47dd0ce08cb2b1befeae43d95a5df8c04bc487b5480e65cbe6b7d27cfbc65db` |
| `narrow-dark-video-frames-controls.png` | `36a8ac0905bc5b4d01e790770bfedbeb5600badbf2bd25212cad77caab07652a` |
| `narrow-dark-video-frames-video-preview.png` | `f28d5ab6ef80f3f4649c233be8002cad3b4ad3733869f83161bb5ac858790c6f` |
| `narrow-dark-video-frames-result.png` | `91ad8b801b1d4abeec9bf03e5b154cf356b2ffc7b0408a14d22d85c34f3440ba` |
| `narrow-dark-video-frames-error.png` | `8528b9852c5ba908d418179fc53889ae7789ecf53abf57e9f227e26921f0218c` |
| `narrow-dark-video-thumbnails-top.png` | `56d39431086a20ebf12568bc698cb9fca941db26c53b47327c872d0318a419ef` |
| `narrow-dark-video-thumbnails-controls.png` | `a274331a2f3574a2b9579a6e0e489be9749ad597af1820942ab110050c97b309` |
| `narrow-dark-video-thumbnails-video-preview.png` | `6d6172d93383ff2b83f32b249e449a37b8e671db489fffdb1b1bf1583d985d5b` |
| `narrow-dark-video-thumbnails-result.png` | `ecd15aea2f7f77088466801e880f9ce9ad7b089ff50124b4e69832aa76aadee0` |
| `narrow-dark-video-thumbnails-error.png` | `265e92a43658e4715201aa04c9bb0f3bca665ec2cc7a23d419984f2c73b0b730` |
| `narrow-dark-extract-audio-track-popup.png` | `d21061cded31f83c49c565a8e0b454d000279272953e60649690b854e1134073` |
| `narrow-dark-extract-audio-format-popup.png` | `bbd754346a6ef314b06819fbe9efbff486c617dc35206fa88456d838b38484ce` |
| `narrow-dark-audio-converter-rate-popup.png` | `4dc0118e5c9203bf8ee2912d90731c1eb7e04bdae95daf1d85d90adb61f92bec` |
| `narrow-dark-audio-converter-precision-popup.png` | `a52f98cdaeccbab830b8520d086bf685f0d8920d163bfce791abea0fa79f9f46` |
| `narrow-dark-stereo-to-mono-channels-popup.png` | `55e483e90ee3de293d29e1e7f18dd13e8dcd729c52922249da98b2ee0304405e` |
| `narrow-dark-audio-inspector-save-popup.png` | `fe96e79a075f6d84a524ecbd7662782c9ef85e3ea8ce34cb0514823f0be3931a` |
| `narrow-dark-video-crop-crop-popup.png` | `729b6a3316f3ca6bbdea0411930e6bba2ca81a9d0b13af94cd4b09f596eadb5d` |
| `narrow-dark-video-rotate-rotation-popup.png` | `012819a2358a716e23abb0bd9481b5ff0e06e80271923b2b6f9e2536a43e091e` |
| `narrow-dark-video-converter-video-format-popup.png` | `24f2309a248128257fbd52075489a22567641b9bd34faa35dcf5daddb7c9d3a0` |
| `narrow-dark-video-compress-quality-popup.png` | `cec601e8baa22bf22bf44056fe359bf68238d73db7ca3bd9bd208b60cab0f69c` |
| `narrow-dark-video-frames-mode-popup.png` | `cd4136350642287fd3f323b0eda6751661449a17630f19b5e72706b9465e9651` |
| `narrow-dark-video-thumbnails-image-format-popup.png` | `f9a1076fd67be83168fdc05c3ffe70db849c297ea0b0ffa8de2921d1d9625a76` |
| `narrow-dark-video-converter-fps-popup.png` | `71f4a9cbf22f11ca42a701949695a34842c6deb9e499ef47c828eb0e62212fbb` |
| `narrow-dark-video-frames-many.png` | `9e5e0d88c5af0ed79b277eda6218388bf9c6ce17e66757ac38b12c96521e8825` |
| `narrow-dark-video-frames-png-selected.png` | `5b7013f2c03168d422a1e2d0b0411ceec6ae9b08494ea5242c7e9ff1db709504` |
| `narrow-dark-video-thumbnails-png-selected.png` | `2163d09fde31e8726360a29e3dcdf23328d6a22225a1ba95f3f141024da4246e` |
| `narrow-dark-audio-waveform-foreground-popup.png` | `d6e7e5b975ff790efc45fccc2cb439f62a3b94202455887c5fd250cdd484ee5e` |
| `narrow-dark-audio-waveform-background-popup.png` | `098e58aa1450733e57f09359473951cd418a7a4f48cd38d04190862aae2e3f2a` |
| `narrow-dark-single-source-density.png` | `05621edeca46ef399fe8a94b33f972b642e70973bb8a81c4cf06f05e6d4a926c` |
| `narrow-dark-join-busy-density.png` | `704c97adea9d61e0f0f8da541578168eef08a7f361d5dae2fdc7cd54bc14c715` |

Manifest SHA-256: `11489e1c2269ab1113a74db731749b1b2c22f8ea0fcfc813f2870e2ba294b460`.
