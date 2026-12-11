# Media tools desktop visual review

## Initial rendered run

Run: `artifacts/media-tools-component/run-44ci5cz2/captures`.
All 38 desktop-light PNGs below were opened individually using `view_image`. Viewport 1100×780, 125% UI scale. These are actual GPU-rendered components with synthetic metadata, waveform peaks and a synthetic frame texture; they do not validate native dialogs, audible playback, real output contents, or an installed package.

**Initial verdict: corrections required; not final visual acceptance.**

- The library has clear grouped cards, readable descriptions and consistent columns. Icon wells showed red loader-error triangles because the fixture omitted SVG loaders. The host already installs loaders. The fixture also lacked the host Inter font registration, so this run does not establish production typography.
- Source selections and category/transition selections used default blue alongside the coral primary action. Scoped Media selection styling now uses a soft coral fill with readable text.
- Clock fields displayed minutes:seconds while labels said seconds. Labels now say `(mm:ss)` and tooltips clarify decimal-seconds input is also accepted.
- Desktop forms align settings and metadata in two columns. Control and result panels stay within their columns. Buttons retain full-sized targets; Save/Inspect remain visible above a short fixed footer in every state. Scrolling intentionally clips body content at viewport edges, not beneath active footer targets.
- Metadata rows inherited control-height spacing and expanded both tracks by default, pushing the frame and playback actions far down. Static rows are now compact and track details default collapsed, retaining access through disclosures.
- Waveforms have visible boundaries and selection edges, numeric range and an editing hint. The static hint now uses compact line spacing. Shared crossfade advice is now restricted to Join audio.
- Error banners are readable above the selected sources and leave source information and the save action accessible. Saved-result panels distinguish result basename and Open result. Initial WAV results used misleading synthetic MP4 metadata; fixtures now use audio-only PCM WAV details and joined duration, while muted results omit audio tracks. JSON reports intentionally describe the inspected source.
- Narrow-only Back/title wrapping was reported separately by QA and fixed by placing Back on its own row in compact layouts.

No popup-expanded captures were included in this run. Default controls, expanded Audio options, waveform/frame, result and error states were inspected. Final captures with corrected fixtures and layouts must be reviewed before acceptance.

## Initial capture ledger

SHA-256 hashes identify exactly the images visually inspected. No hash reuse was used for this initial review.

| File | SHA-256 |
|---|---|
| `desktop-light-audio-joiner-audio-options.png` | `354855cf1586e7ec73b54cc024c2c91d9396fd70262e11e80146af3099f45011` |
| `desktop-light-audio-joiner-controls.png` | `fe54e71be496e3b4dbdf3d67a5677e9a20bba88d0441c1934a3c4c92f7d6c618` |
| `desktop-light-audio-joiner-error.png` | `42bc9ebed98b3333ca33daf2f581fec34f2deb01ee7a1425a4bd8dbfe9d75612` |
| `desktop-light-audio-joiner-result.png` | `56796d56faf46b8a215b0a13f46c508d5cc3b2a62cb94ba09ce8d6460eca728d` |
| `desktop-light-audio-joiner-top.png` | `6313db28d81310fbdde869876a5d1539c8919acb470d24ba1005e86a19cf5067` |
| `desktop-light-audio-trimmer-audio-options.png` | `4462ab200a72d382d9dee7ccda32b21164b0705faac1039063e726e1d0634bee` |
| `desktop-light-audio-trimmer-controls.png` | `772d45f0cb31ee91f58b68ec3029111ba8e721d0b19c6414eae7fb41afffdadb` |
| `desktop-light-audio-trimmer-error.png` | `00301683529ee1e6a17beca35abf6d9e7b56ed1511f1a61cf32bdf717efd1729` |
| `desktop-light-audio-trimmer-result.png` | `5525776f91a695a05c0fb572ee75a8123ea6ea01b0c206b0c375265b6e34e12a` |
| `desktop-light-audio-trimmer-top.png` | `e7021faa5c7b5cb3b5b60cdd2bcb7935c67eecbc40be10994efcfddc98cd846c` |
| `desktop-light-audio-trimmer-waveform.png` | `6ca5b3cfdbfb4693671eadf5b7f47ac26afe42609b44fbc0ccc1fde467b41839` |
| `desktop-light-audio-volume-audio-options.png` | `27ba74e74de248533022dfc19db9cee6883fe825b1554f16bd52f64a470fe1e5` |
| `desktop-light-audio-volume-controls.png` | `90b8fb9a6cb49e82b553a5923cf25cbfe50a6d8a12d6f2f11ff9ace1b2831a2c` |
| `desktop-light-audio-volume-error.png` | `4eb666482e4472e99165da562d91ef46f7d4783c8d293ea37504cafb82108e25` |
| `desktop-light-audio-volume-result.png` | `f3dcb9d1eddedbd21b5d991643884b032e697f66318630f647e46f60b3af98c1` |
| `desktop-light-audio-volume-top.png` | `d36da95e75d3f08252dc811798ebc0cb035cb2bd5ee374aaf721a58494bf84f7` |
| `desktop-light-audio-volume-waveform.png` | `1eb3a4955d4d96ab0344db51a90621cbbbf8ff018e1614776211bc5af1612db9` |
| `desktop-light-extract-audio-audio-options.png` | `dc831661158d7ef38b84407508557d64c58f20ce032983fc8057adfe65797139` |
| `desktop-light-extract-audio-controls.png` | `0f0a942d6908e57c0ec472f216fd5c9b8e9417fe9bfd04ce8a4848db82094baf` |
| `desktop-light-extract-audio-error.png` | `4c083b45b1916a25b85a8ca1605130157c608b8d44e6ecc076e14a2c48d70817` |
| `desktop-light-extract-audio-result.png` | `f2aa702424b2f1e8766e5528ce3d3a6dec736dc307803ab16feedac69e07da78` |
| `desktop-light-extract-audio-top.png` | `ae3b69f66aba1df3d5fef5bfe7f69b1a2b40100b4aab9d1770a5dabc34fc2722` |
| `desktop-light-extract-audio-waveform.png` | `3909ad4d1009ecb2a76bce8d8aee40e51093097e8068745cab758adc5ebfa6ac` |
| `desktop-light-library.png` | `b3eba9006d608f17f4e9a7578568e265fb9b78f0f4255ae6bff6d662031b668d` |
| `desktop-light-mute-video-controls.png` | `635c73f470e33ca506e4fa41cef945e00e31ddfecd3a36504c94d1e18b058008` |
| `desktop-light-mute-video-error.png` | `e5c7ddf94d3b86d76abbf51b961e68e36dad35931fced4888f3a8bdef4861795` |
| `desktop-light-mute-video-result.png` | `d12bb1013ad8c753bd426f0c2423167485feab6b8adfe20c1eb304f472626b6b` |
| `desktop-light-mute-video-top.png` | `666fa79fbb0217b7b2308ea3d3637c8de030f346771afdafc41e1e63da47943b` |
| `desktop-light-video-inspector-controls.png` | `bbae683947724604935b840a8c160e995d2346e8f921e468d272e4d8e0bd6f35` |
| `desktop-light-video-inspector-error.png` | `498db865fa8e0750e58c24906abc596076e6b8ce165b285212f703b2e6ff7d83` |
| `desktop-light-video-inspector-frame.png` | `57ddd00b75ca70d3e1dc44d7505ea3fafe0ba21a26cc31d93727250e1132dda4` |
| `desktop-light-video-inspector-result.png` | `c53f04293c04f0194aa2afe0f4e714701f3d18e38249ed9832ab339468a270f8` |
| `desktop-light-video-inspector-top.png` | `aca9a6d446f73f0fe8eac5099d92a6a968069b5f412a40000bc61ff4bba29cc1` |
| `desktop-light-video-trim-controls.png` | `223113cb5c7e4968d7a506e5c7186b6f72388a18b683a169865bbe344e2bcfc3` |
| `desktop-light-video-trim-error.png` | `e656350d8d3f85e2485970564583b9898f2e3cc742f2dc2a4b11897a09c81a4e` |
| `desktop-light-video-trim-result.png` | `096c63ead1099abdfe4b5f18c8457abe0b13f41f45a027f7642c06eafa4e67cb` |
| `desktop-light-video-trim-top.png` | `4644dc19df2f171213db2d6fc06e52dbffc2782b313b7b7798a0e34844a73840` |
| `desktop-light-video-trim-waveform.png` | `2852ec0a438a3d9486b39560bbef62414e050218bd5bb42d18049f16da571a7c` |

## Corrected-font run review

All 38 desktop-light images in `artifacts/media-tools-component/run-tzo4e0jl/captures` were opened individually using `view_image`; none reused prior visual conclusions by hash. The fixture now uses the actual host Inter fonts and SVG image loaders. The card icons are proper task glyphs, category/source/transition selections share the Media coral accent, the clock labels match their displayed format, metadata is compact with accessible collapsed tracks, and the error/result hierarchy remains clear. WAV result fixtures now show WAV/PCM audio metadata and Join's 20-second output; muted results list only video. Full-sized footer controls stay within the viewport in every reviewed state.

No new desktop blocker was found in these 38 images. This is an intermediate review: the following source-panel compacting and four open-dropdown captures require the next rendered run. Popup behavior is not inferred from closed menus.

| File | SHA-256 |
|---|---|
| `desktop-light-audio-joiner-audio-options.png` | `85061e77bfce96800a665ca0951f469b8a59d9ecbac349f82605f23b8dfcba5e` |
| `desktop-light-audio-joiner-controls.png` | `eca9f120cafb05d101a9c3be5c2bdef30a75abcd076c46a9a7b1bb3b0ac7af97` |
| `desktop-light-audio-joiner-error.png` | `e54b68d3026f79cd9dc565dfb4e8d940a26a8238e5b7b36dd22b57a5038cbfa0` |
| `desktop-light-audio-joiner-result.png` | `61f48174ddeb3f8b4ea3fea20131e61a6736727ed68eb565cf734dbe407cd5d6` |
| `desktop-light-audio-joiner-top.png` | `2a44f7ba841e18c9ec67a6fea0efac6815129e826bdbdb4968ec16f59af144ff` |
| `desktop-light-audio-trimmer-audio-options.png` | `e95b9397fb50ff6359a011b95dcb87c1aa5c68aa3fbb67ce139500dff6a8ede8` |
| `desktop-light-audio-trimmer-controls.png` | `36cb035b77904d212ce4ad4282c9a2a12c39fc4047e5da08c091a4872dda9014` |
| `desktop-light-audio-trimmer-error.png` | `2325a26d4703c75d21d40ce209071f447842ed531b7dc9b93a5615a96b5841b8` |
| `desktop-light-audio-trimmer-result.png` | `d70078f9e3d9503e93423f643f9418250c0e612f2b772ea0422e6e79dec7cfdc` |
| `desktop-light-audio-trimmer-top.png` | `9626159d9e5922e60b4c6fce83b6c439b7ee7456901f896b779e4d908041dc37` |
| `desktop-light-audio-trimmer-waveform.png` | `7e3bd0a68b2b09fa084496524df5d52a924106fcdc3e9d772b526c964e8eea5b` |
| `desktop-light-audio-volume-audio-options.png` | `081027a9082f69c984e00b1bbecb284a5780116ea3d9eecd527ada05ecad03e5` |
| `desktop-light-audio-volume-controls.png` | `d5389b95adac12a8daea087ae75ba940ab79498f2b471bb3a787be1d44e36674` |
| `desktop-light-audio-volume-error.png` | `5eb5fada956358f7890eac881b570427ce6826063c3928de34730b25cba91ac3` |
| `desktop-light-audio-volume-result.png` | `b8e0d7136896b8b48d2b3171c462d50c5edd191fb4db0c7b308a0a603c0b5717` |
| `desktop-light-audio-volume-top.png` | `486aa497c506f96dfcc2f59db44db1c2c47a56a61c0db407a8dff6db7db6a3fc` |
| `desktop-light-audio-volume-waveform.png` | `96a2211e32b187c8ff4622fd9977d6e35b6671e4ec7311ff3852bcb143519ac2` |
| `desktop-light-extract-audio-audio-options.png` | `810b7389392e939df6a9789952b2008bb65224ae14ecf70e2d8f46302cc4c013` |
| `desktop-light-extract-audio-controls.png` | `bd03ff7ca5e3cdf1717978c8e0ab926321d581f234e55cc96dd2794af50565b3` |
| `desktop-light-extract-audio-error.png` | `e56f5f193b277afca86468ce70db13abea7b011585cd7a3f80868db765faf157` |
| `desktop-light-extract-audio-result.png` | `bbe95df9b7aca3c6922c77a10719e30192f5d0053d08313e71c2b6d03c4121c5` |
| `desktop-light-extract-audio-top.png` | `97013a1fbdb0f14cb2d591673f703676f3747c6c3fa55d0ddc7abc27bf6f1e94` |
| `desktop-light-extract-audio-waveform.png` | `dd8ad486db5137e38f54e6fa5d4d1b8a0cc60d597db686aa89b2007a1ef4b13b` |
| `desktop-light-library.png` | `c89b5da23c014eee581dc17c116e73838f369daf57cccf084fafdaba04edf822` |
| `desktop-light-mute-video-controls.png` | `dece8a309c4bdb0e0ddcf51510aba94f2612472d0f68901cf23c399c0ef874f2` |
| `desktop-light-mute-video-error.png` | `95eed63670f344edf441f4b92f6dff0b2f15dab6180e138135b3ee36f4696808` |
| `desktop-light-mute-video-result.png` | `3ee13fe171f8b7a8f4994b8c3b98a47610a69b671c995f0deb90b28fd0032cdf` |
| `desktop-light-mute-video-top.png` | `dece8a309c4bdb0e0ddcf51510aba94f2612472d0f68901cf23c399c0ef874f2` |
| `desktop-light-video-inspector-controls.png` | `26bf73bd47cbe718a3db31175377b4865d1f4c7bd3807d2aa8dda62f6d95be07` |
| `desktop-light-video-inspector-error.png` | `b6e37ff7d3aaaa79b0c061c7a7db2aa3e775dccd3d7a04258c10708af242a9b0` |
| `desktop-light-video-inspector-frame.png` | `8fe59fff8d175edc0f2b9b18e5997496117f6e3d4c20685de2b8fc506ee313fa` |
| `desktop-light-video-inspector-result.png` | `db09799b761f49a42aba749b4359bbc67a2c74d58fc2022ff06045b3c7895d17` |
| `desktop-light-video-inspector-top.png` | `76b61a99330ae840a1b17d014a0e5e7b95636027a47f049e41d30b68edac48dd` |
| `desktop-light-video-trim-controls.png` | `808729dd0ba20dd3ed1c74ff26328261b8ef5248276bc395ad51d4ccd7a4e36b` |
| `desktop-light-video-trim-error.png` | `2eec346b147569d98abdb1a2822529144ab6341b4f07a8ba4b1feb52ee92fe1c` |
| `desktop-light-video-trim-result.png` | `b20e0c0dd3364ea498f53b9971fff3dd2e83de15b422e504de5e0191bf70a30e` |
| `desktop-light-video-trim-top.png` | `64347469e66cce4256509ea6ada38a18f4d765d4a76ee981a67bf3bc8dd8b7b2` |
| `desktop-light-video-trim-waveform.png` | `5e3ab22473864ccb743860b70a09af5095f7b6c5d402fccd0793722a225fe872` |

## Final desktop component verdict

**Pass for the reviewed desktop component layouts.** Final run: `artifacts/media-tools-component/run-ew6m2b26/captures`, 1100×780 at 125% scale, light theme, actual host Inter fonts and SVG loaders. Of 40 final desktop images, 39 changed/new images were individually opened with `view_image`. Only `desktop-light-library.png` was reused after confirming its SHA-256 is identical to the already individually reviewed `run-tzo4e0jl` image.

- Source panels retain Add files, selected filename, compact duration/size and full-size Open source/Remove actions. The redundant Clear files action is absent for one file; the ordered Join queue retains it. Queue rows scroll inside a bounded source panel, so the second row's controls can be clipped at that inner viewport boundary until scrolled. The main settings and footer remain available.
- Settings, metadata, results and errors stay aligned within their columns; no horizontal spill or controls intersecting the fixed footer was observed. Clock values, expanded audio options, volume, waveform edges/caption, saved-copy actions and inspector frame controls remain readable.
- The two added desktop menus (`extract-audio-track-popup` and `extract-audio-format-popup`) are compact, anchored to their fields and wholly inside the viewport. Track identity and channel count are legible; output choices distinguish WAV and M4A. The tested popup Area bounds and Escape state-preservation check passed in the root-controlled component run. Selected menu items retain egui's default blue rather than the workspace coral; this is a minor consistency note, not a readability or bounds failure.
- The seven-tool library is unchanged from the corrected-font run: distinct SVG task icons, two-column cards, search and category controls.

Root-reported final run results: 21 normal component tests passed, 45 independent engine jobs passed, and 80 GPU captures were generated across the two profiles. This document's verdict covers only the 40 desktop component images. Narrow review is separate. Synthetic media metadata/peaks/frame textures remain explicit fixtures; visual acceptance does not establish native picker behavior, actual audio-device playback, package signing, an installed DMG, or real-file output correctness.

### Final exact-image ledger

| File | Review method | SHA-256 |
|---|---|---|
| `desktop-light-audio-joiner-audio-options.png` | Opened individually | `e4f0de3e7efa55b79a44fa5d5c95126a06beafe2520ec073b4334e9010be51a8` |
| `desktop-light-audio-joiner-controls.png` | Opened individually | `8d934b445d50d25603d68257e8fd40196fb4ff795eee436934511cdc13a39d4f` |
| `desktop-light-audio-joiner-error.png` | Opened individually | `ec29bdbc34fc9268f2fcdd4688c5d1db34d41aabebca97a386854a1778bb6485` |
| `desktop-light-audio-joiner-result.png` | Opened individually | `0ede260ce4b9035ff0d74c2fc705a72eb07c041dee4ead2b60b0060fef6d77e7` |
| `desktop-light-audio-joiner-top.png` | Opened individually | `8bf4bc4289bff68b26d7f646437a176769ae37ab20e19bab6f353e819e27b910` |
| `desktop-light-audio-trimmer-audio-options.png` | Opened individually | `20b51c9b4ef830bd32c926e1a03b67a99b482c219ed2a8f2f30ff710ecb69b8a` |
| `desktop-light-audio-trimmer-controls.png` | Opened individually | `bcc2a634b61a20dd1290f1a9b13374a335e86395eb3b80a409ee6aba5eb5d928` |
| `desktop-light-audio-trimmer-error.png` | Opened individually | `dacac5f853c56c215317fc9ed820de7ce44644de16813f45e3c4473a181d4d6f` |
| `desktop-light-audio-trimmer-result.png` | Opened individually | `265249804072fa6cc0d5a22d34a31db7872d57997ee8ef55707b70f2bd53975f` |
| `desktop-light-audio-trimmer-top.png` | Opened individually | `07a1c39c89ddee400626e84fea04aba40ccf723385d7080a56bb9e9038278af3` |
| `desktop-light-audio-trimmer-waveform.png` | Opened individually | `6bede49da689a3f6be7cbefb054c10d98bc960705cd9d4b2053df59d590c952d` |
| `desktop-light-audio-volume-audio-options.png` | Opened individually | `559ea5e6609aaee73af2f80901ffd4d01e23e9e9ddb4bc176d8a48c4f12cb383` |
| `desktop-light-audio-volume-controls.png` | Opened individually | `766979b8e6f8805e50a473588776b46ad04165bac93ab23ec6393df1bc67e239` |
| `desktop-light-audio-volume-error.png` | Opened individually | `ebbc5575af0124b8668f576b50ff429288118ed679feb8e472923be7824f11cb` |
| `desktop-light-audio-volume-result.png` | Opened individually | `da1465ed0f91032b3bb129a3656654cc23aeaf8a8524dab122bd51f257dca36a` |
| `desktop-light-audio-volume-top.png` | Opened individually | `72d077caa18ae0644e3244df6b4e96d8936e10250d981ed4fb71e9db1573c213` |
| `desktop-light-audio-volume-waveform.png` | Opened individually | `17e7f5fc668093ffc2f295707cd666b9bc7011692dc17b3623c99266acccec57` |
| `desktop-light-extract-audio-audio-options.png` | Opened individually | `b976f5356ecc2a65a309997de2a90deb852376c85e351ab5224d0deb646e370c` |
| `desktop-light-extract-audio-controls.png` | Opened individually | `0166b144216600da6698a437c6bf78699d3b028163396321f36a2945cab734f5` |
| `desktop-light-extract-audio-error.png` | Opened individually | `21c0edb1be03e22080470b7897451fd740bf3b50f676e7be0477b670997b6351` |
| `desktop-light-extract-audio-format-popup.png` | Opened individually | `6bccb5095223e04f40a864d964f743e3b581c19208cff5a2434cc0cb2157a740` |
| `desktop-light-extract-audio-result.png` | Opened individually | `b55b8a97dddac36b793307c7c7d8ed97cce5d1f2326773d08dccea41cda7053f` |
| `desktop-light-extract-audio-top.png` | Opened individually | `a154c90d5dbbedbfc12d86e132793f335e03c59f44fc9c6057b1282efc9bd420` |
| `desktop-light-extract-audio-track-popup.png` | Opened individually | `5e948f6f36e5e5499705d6452dace4ca2da28d58628d44dcdd81e87e05d594af` |
| `desktop-light-extract-audio-waveform.png` | Opened individually | `7bbf61e0f9e301fbaefffbbf5a92b2c45e9a907792ca411efc8dc2a9084dc762` |
| `desktop-light-library.png` | SHA-identical reuse from run-tzo4e0jl | `c89b5da23c014eee581dc17c116e73838f369daf57cccf084fafdaba04edf822` |
| `desktop-light-mute-video-controls.png` | Opened individually | `629ddf25117ef05f6266cb72e2f75750cd74d1aad5d261aa1822cd2b72f0f0f4` |
| `desktop-light-mute-video-error.png` | Opened individually | `4511a33bc011354c5a19ac4ec961df43a0ebcddf7c04262cf45a68aa13e5e767` |
| `desktop-light-mute-video-result.png` | Opened individually | `f04a79a4bc7ae17ebbcab26957daae8262031b6a519643008d5276266c3e79fd` |
| `desktop-light-mute-video-top.png` | Opened individually | `e6a106e001725efd42e91e94b804086c5661420e80d8a937e7249374b67030df` |
| `desktop-light-video-inspector-controls.png` | Opened individually | `09ec2b473125f0f0249217f3d81ee7abcb937ccf55942f5de93d576deb44f861` |
| `desktop-light-video-inspector-error.png` | Opened individually | `2f7f3ac741998993702a742f10ba59e4e8f3ec658e132c1d0c9734f013660a65` |
| `desktop-light-video-inspector-frame.png` | Opened individually | `067e739b96ae05bfc07bd63df4403fb8a16e96e4d8c7636ba6c90e0b24ce8d90` |
| `desktop-light-video-inspector-result.png` | Opened individually | `60231a09bc80a659e2facc353cf87b095651ef1f30c10ca23e710b2d944a4c51` |
| `desktop-light-video-inspector-top.png` | Opened individually | `06d5b9fc947bfe4724fdfaa3bb11f0b1e22ec1ef7c8ade1af094e221fd257d6d` |
| `desktop-light-video-trim-controls.png` | Opened individually | `2021c4f1e42f512f3ce91b8450022884c5cad51ca0174e675f503c1ad154fd57` |
| `desktop-light-video-trim-error.png` | Opened individually | `ff4ed090d192b6f0cfd6b9946dc46f85b9923246dba64a8b470bdae7797f3e77` |
| `desktop-light-video-trim-result.png` | Opened individually | `44cb9e8575626f5581be492c9c1ceb560176a7a81cf02a7b639cb0b1f8463ed0` |
| `desktop-light-video-trim-top.png` | Opened individually | `8b6a8d7834779c204470a23a7c984bb7c40a8cd21b61ffbdd12b652ef68d41c5` |
| `desktop-light-video-trim-waveform.png` | Opened individually | `f3fc90b14e93368493fbf8c147c057f4fe18b4f2d8b75da062c04af71c9d119a` |
