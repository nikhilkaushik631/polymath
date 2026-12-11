# Video tools: narrow dark visual review

Final review: 11 December 2026. Scope: 56 individual 360×640 captures for the
eight new Video forms from
`artifacts/video-tools-component/run-ymz023o9/captures/manifest-narrow-dark.json`.
The preliminary review individually opened all 54 images in
`artifacts/video-tools-component/run-affsvrg1/captures`.
The final comparison reused only 30 exact SHA-256 matches; all 24 changed images
and both new PNG-selected images were opened individually. No montage or
representative-image inference was used.

These are component-rendered synthetic fixtures, not native mouse/keyboard,
actual media-output, accessibility-tree, performance or packaged-app evidence.
Blue/coral preview blocks are test fixtures and do not establish pixel fidelity.
This review does not change the accepted baseline of 202/548 tools.

## Final verdict

**No visible layout blocker remains in these 56 captures.** Titles,
descriptions, fields, source names and saved-result actions fit the narrow
width. The thumbnail title wraps cleanly. Aspect-ratio, rotation, codec,
frame-rate, quality, frame-mode and image-format menus fit the viewport.
Vertically cropped controls belong to the scroll area; the fixed action bar
stays separate and visible. Physical scrolling and keyboard operation need
separate runtime evidence.

The preliminary findings were checked against the fresh captures:

- **PNG action label resolved:** both `video-frames-png-selected` and
  `video-thumbnails-png-selected` display “Save image…”, not “Save waveform…”.
  JPEG Current/Sheet states also use “Save image…”. Many frames retains the
  generic copy action and explicitly explains that it saves a ZIP.
- **Unchecked control boundary resolved:** `video-rotate-controls` now shows
  an outline on both Flip controls. In the exact screenshot, pixel (39,331)
  is RGB(160,160,160), the adjacent background (38,331) is RGB(35,35,35), and
  the interior (41,331) is RGB(60,60,60). The outline has 6.01:1 contrast with
  the background and 4.22:1 with the fill, above the 3:1 non-text target.
  Expanded video forms show the same visible boundary on Remove audio and
  Trim video range. This is a measured control sample, not a whole-app
  accessibility certification.
- **Preview wording resolved:** Many and Sheet controls say “Original preview
  time (mm:ss)” and “Seek original preview”. The explanation states that
  export samples the full video evenly and the time only changes the original
  preview. Current-frame mode still correctly says “Frame time”.
- **Format casing resolved:** the closed converter field, open format menu,
  converter description and expanded shared settings consistently use `WebM`.
- **Minor consistency remains:** selected popup rows use blue, while Video
  primary actions/source selections use coral. The menus are legible and
  bounded; this is a visual consistency suggestion, not a usability blocker.

## Design guidance applied

The review preserves DESIGN.md's native product register: Inter, restrained dark
surfaces, coral Video actions, 125% scale, explicit controls and progressive
settings. `frontend-design` informed hierarchy and deliberate composition;
`ui-ux-pro-max` informed label, contrast and narrow-layout checks; `taste-design`
informed semantic consistency and non-overlap; `design-taste-frontend` supplied
an audit-first, identity-preserving lens; `impeccable` and its product register
informed clarity and state feedback; `shadcn` informed component/menu consistency.
Marketing typography, Stitch generation and React/Tailwind CLI instructions do
not apply to this existing Rust/egui review. No app source was edited.

## Final per-capture ledger

Every row fits without visible horizontal overflow, text/control overlap or
clipped popup. “Exact hash reused” means byte-identical to an individually
reviewed preliminary capture. All other rows were individually reopened for
this final review. Hashes identify final PNG bytes, not application-source
versions or media outputs.

| Capture filename | Review evidence | SHA-256 |
| --- | --- | --- |
| `narrow-dark-video-compress-controls.png` | Exact hash reused | `064679af44b660aba34b1bc2fb891be726e75705a8181e7551cb80be9e7e0296` |
| `narrow-dark-video-compress-error.png` | Exact hash reused | `564c971fa05670673c8a92d2f4a0e8794f234b1825acc99b27540630672fdc7b` |
| `narrow-dark-video-compress-more-video.png` | Opened individually (changed) | `92851c09f939d606f85b5892f1686f63a9f2f34c8685cbf76209ce782015564e` |
| `narrow-dark-video-compress-quality-popup.png` | Exact hash reused | `9027d08408117fe1a80cc41955a09656602e758f468b3b72c18a3205b24ea0cb` |
| `narrow-dark-video-compress-result.png` | Exact hash reused | `28d73ff6b20999af72fc18173295a9ace9e342351b56efc529bd914b5f3e20a0` |
| `narrow-dark-video-compress-top.png` | Exact hash reused | `130f3ea286cef81209ea55a9bfe15067535b1c369599079b433984ce7a92ee23` |
| `narrow-dark-video-compress-video-preview.png` | Exact hash reused | `83c4ab6d315a71d7888ce802d7c7f22e889ad876553976cb7823385bb24fff0a` |
| `narrow-dark-video-converter-controls.png` | Opened individually (changed) | `ae59546f760e35e63223c9b0bf52a17bfae351660fd5f1c203f65f74d857d200` |
| `narrow-dark-video-converter-error.png` | Exact hash reused | `2c74b2786e022aa9e648b456491c80ac3ea6525dbcbce02035f0ce966da88b1a` |
| `narrow-dark-video-converter-fps-popup.png` | Opened individually (changed) | `ac286f6695117b4b6fbdd58cfe3a2a71cf0f5745774e35b22d16f275ea7075e8` |
| `narrow-dark-video-converter-more-video.png` | Opened individually (changed) | `8aa0b175ea22eac9dcf7d10e3828be4d6a91a39f345d2017a005a5eb42c1c704` |
| `narrow-dark-video-converter-result.png` | Exact hash reused | `5cdc6fefaed94aae9a3ddcdde42352d820f1d17a15f7f3739e6f059cd88c7dd5` |
| `narrow-dark-video-converter-top.png` | Opened individually (changed) | `4fcf2ec395a82a2763982b826e40e92c0392c70560712ada67ea873a6404994c` |
| `narrow-dark-video-converter-video-format-popup.png` | Opened individually (changed) | `23da9bb1ca8fa9457df054ea6173b9f4e4e37dbdaf33b563662f2329d9d2ec61` |
| `narrow-dark-video-converter-video-preview.png` | Exact hash reused | `88e1b73008cd35dec3fcab2ee7fce79da2679cc3665d5d99d3bd1021327e8630` |
| `narrow-dark-video-crop-controls.png` | Exact hash reused | `22252b1b84e4c9d06c0580746ce5431bb69d4143317350db6fa75a54ab0c9ca0` |
| `narrow-dark-video-crop-crop-popup.png` | Exact hash reused | `f6a9c09f7790f3d92f5ab1162bcbd92848fa4368c4facb097621df8fd2934982` |
| `narrow-dark-video-crop-error.png` | Exact hash reused | `73396a43fda5c8b5f02ccb48e74c693911b7b984cdc3655d6f3e17190a58450e` |
| `narrow-dark-video-crop-more-video.png` | Opened individually (changed) | `ed3244027a417a0047e9ddbf4b54ce3e8b4b697a97c2879fcc23c93cf613dfdd` |
| `narrow-dark-video-crop-result.png` | Exact hash reused | `4739e9f46b659e28eba5a3501138a329f6d6e86aa810b34f6254045caef7eb35` |
| `narrow-dark-video-crop-top.png` | Exact hash reused | `1b2affcb582ec2290958d0044903986a3c43e3104dbc265deb899246b95ea15f` |
| `narrow-dark-video-crop-video-preview.png` | Exact hash reused | `c1ad848475817eea01e291584334cb498b83e51ae6171cebf52ac3654c4caff4` |
| `narrow-dark-video-frames-controls.png` | Opened individually (changed) | `7b353701812af1a5278e0a6ac235ccca60404df6adff13d116e4b45d3c3ce407` |
| `narrow-dark-video-frames-error.png` | Opened individually (changed) | `6b4719a9ac00bd9e10425f496d55ce8d0fb03c9633a616c645a156fd83054f8a` |
| `narrow-dark-video-frames-many.png` | Opened individually (changed) | `e0d440ce270ba031c39fc6d36575c18b5c1ae249db96cfe8caed38978c606aaf` |
| `narrow-dark-video-frames-mode-popup.png` | Opened individually (changed) | `964de11f6d99be6f676e073a0dfecf5c78f8b98ca1f722c5d40b03bf1d23cc90` |
| `narrow-dark-video-frames-png-selected.png` | Opened individually (new) | `2df36e8bc380513901d601910ac1ed67e57eefbaed46299b120f5f18dbd7aba2` |
| `narrow-dark-video-frames-result.png` | Opened individually (changed) | `0709fe422e75ab1f849352a02d60d462681bb3e20e8e719d566cd0c97ba37d74` |
| `narrow-dark-video-frames-top.png` | Opened individually (changed) | `2dc8188cd18070d7ac1f2205e7d5da97b1591bdfacf0d2b485c63fa1a6006123` |
| `narrow-dark-video-frames-video-preview.png` | Opened individually (changed) | `42e98d918f30595325af181e980f525c7c9476590361c6e9fc7c2b28ff2f7fa9` |
| `narrow-dark-video-resize-controls.png` | Exact hash reused | `e87ed1d535812d92d2182af3d276c592c95c780828dc960cc4c929c6cd32986f` |
| `narrow-dark-video-resize-error.png` | Exact hash reused | `f606d8f223561a41ee602ff275632a56b1f740f77f876c40eb56acae9a0610a5` |
| `narrow-dark-video-resize-more-video.png` | Opened individually (changed) | `ff845e6ad814f3c208b43282df38120d05ec2d895f8226aa61862762ffbbf056` |
| `narrow-dark-video-resize-result.png` | Exact hash reused | `2322194ee4fe25eef8931545d09c473677b8a1359e1af7924b44205491fc25ca` |
| `narrow-dark-video-resize-top.png` | Exact hash reused | `21f6b9d076375e7f7a926167ccf96932e0892c9486dfc8017cda301e4ebee4ff` |
| `narrow-dark-video-resize-video-preview.png` | Exact hash reused | `977db32a22758c3606789d0dcb66bab00bd5b4dccef0a2ac76bf31af9500c3cb` |
| `narrow-dark-video-rotate-controls.png` | Opened individually (changed) | `019c3972dc6b929256a8437135c41e65c9abcd1af2715846d1b13bcfe45cc58d` |
| `narrow-dark-video-rotate-error.png` | Exact hash reused | `eb50d87f99946f7f48a0edd93e4f12c9cbaff0e349cab6a8244c5acbebc45f0e` |
| `narrow-dark-video-rotate-more-video.png` | Opened individually (changed) | `0860009d154f0af9d04a49e7ec0711d57803294f9ab84ad1a67a1d6e1ce7a2ab` |
| `narrow-dark-video-rotate-result.png` | Exact hash reused | `5a668876edb12148ec25e45d1ee2fce48cf5960a234f4b5db3596f7f076d3809` |
| `narrow-dark-video-rotate-rotation-popup.png` | Exact hash reused | `49a7f50e7463986879920ca271fac61a542ddca8ca17fc55396e2325ca8bd171` |
| `narrow-dark-video-rotate-top.png` | Exact hash reused | `780df939e02a0e29332b59c68f1117cbcc2c1a742e0dbdf2a36a5f8b3ad94dec` |
| `narrow-dark-video-rotate-video-preview.png` | Exact hash reused | `27b403c885a8c7dfb0823a5a748d922099bf8c41869c7647d1e85caf88b499e9` |
| `narrow-dark-video-speed-controls.png` | Exact hash reused | `ae3e7dd15c9e1f22d1b6d25e22cd91ce3cb508166c3fadfa3f6677fc46f50754` |
| `narrow-dark-video-speed-error.png` | Exact hash reused | `980d8effbb17b54d533c31bafd9201b5a113891c7120f775144c5be2d2019bae` |
| `narrow-dark-video-speed-more-video.png` | Opened individually (changed) | `de6d25a0240d0ce28e953f716e8bf03408e7873ea0622226b509c182160d70e6` |
| `narrow-dark-video-speed-result.png` | Exact hash reused | `54843a7a2f9fa98053f744e0f4417051cfdaf9c829d50305e1f84e892f60a85f` |
| `narrow-dark-video-speed-top.png` | Exact hash reused | `e088ee0f5512fee390049e15098fefe58bc06ec3624a8a6fa5301aff1e1941b1` |
| `narrow-dark-video-speed-video-preview.png` | Exact hash reused | `34a5d5d6fae74912eed462bb2c6d9e61477db0ca882844ef1fc67fb52a9aa990` |
| `narrow-dark-video-thumbnails-controls.png` | Opened individually (changed) | `28f7c1dfb18bf56fd7d24ad51b3ef897cdefbc0fef3ba38eb71fe56f6f1fec0c` |
| `narrow-dark-video-thumbnails-error.png` | Opened individually (changed) | `e529e8a7f9d87cac340b41da3b93f4cfaaae834c7d128fa48172e5d6eea567c0` |
| `narrow-dark-video-thumbnails-image-format-popup.png` | Opened individually (changed) | `2c7a1781d23e66d2ffea1765d711fec9fc0832d551a425ccb35eb41afb5123cc` |
| `narrow-dark-video-thumbnails-png-selected.png` | Opened individually (new) | `34630b25ddcb37f7f7e565bec263ca35cb5832b39a1cc953bcb61d21002c6b21` |
| `narrow-dark-video-thumbnails-result.png` | Opened individually (changed) | `e3402dd031769efa6db6b1f5c496a227d349b3f1c0a87aa7d1724bfbc43ca724` |
| `narrow-dark-video-thumbnails-top.png` | Opened individually (changed) | `fcce2da938429a5cba401e23168ebf494a4431d12a5fa6a272afe8e023d58e8f` |
| `narrow-dark-video-thumbnails-video-preview.png` | Opened individually (changed) | `fd9865327bdc7f646368dc24bfc24691bfd09854bc4ec62cf8e9019e3a785b57` |
