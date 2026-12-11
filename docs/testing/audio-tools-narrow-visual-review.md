# Audio tools narrow visual review

## Final scope and verdict

**Pass for the captured narrow-dark states.** Final evidence is
`artifacts/audio-tools-component/run-8s3bqwk0/captures/`, at 360×640 and 125% app
scale. Reviewed all 52 states for the eight new audio tools plus the seven original
Media tools' result cards: 24 final images opened individually with `view_image`,
35 reused only after exact SHA-256 equality with images individually opened in
`run-0ov1nlx3`. No inference from similar filenames or a contact sheet.

The set includes settings, output/audio options, waveforms, result/error states,
precision/rate/channel/export menus and both waveform color pickers. No
narrow-light images exist in these runs; their other profile is desktop-light,
outside this receipt. Images contain seeded synthetic UI state. They do not prove
runtime media output, native input/pickers, playback audibility or package delivery.

## Findings and resolutions

The initial 52-image review found misleading saved-PNG source metadata and a mono
fixture showing stereo output. Both are resolved in the final images:

- Waveform PNG and inspector JSON result cards identify the saved output type and
  separate the inspected file under **Source media**, avoiding a claim that a PNG
  has an MP4 container or the source's audio size.
- Mono conversion now shows one channel and a 1 MiB result, matching the estimate.
- Fade help is contextual; speed/tempo mention changed duration, other tasks refer
  to the selected range. Disabled range selection no longer refers to hidden time
  fields. The converter presents its sample-rate control first.

Fixed Inspect/Save actions remain visible, forms scroll within their viewport,
and all inspected menus fit without obscuring the persistent action row. Both
color popovers stay inside the window with a visible Done action. Timing and
precision labels distinguish speed, tempo, pitch and Float32 clearly.

Nonblocking polish: the waveform heading is close to the right edge; secondary
captions are small; host-blue dropdown selections differ from coral source
selections. Pickers occupy most of a narrow window but remain bounded. Scroll-edge
clipping in intermediate states is expected. No quantitative contrast audit or
unseen-state acceptance is claimed.

## Final image ledger

| Image | Review method | SHA-256 |
|---|---|---|
| `narrow-dark-audio-converter-audio-options.png` | Opened final image | `32776c7e0b1481ca5ce98662202953b37e84b705b81b610f25a8e64ddc3e79d6` |
| `narrow-dark-audio-converter-controls.png` | Opened final image | `62eeb37260666a091799916ec7bd0a59481376a9d4693d06d844acb5f920c0fb` |
| `narrow-dark-audio-converter-error.png` | Exact hash reuse from individually viewed initial run | `460b7194b5082a3c4604dfdfca0ae31872a58cae47d166d41b5e0beded255891` |
| `narrow-dark-audio-converter-output-options.png` | Opened final image | `2818c05d8c5c240eaf9a8a156b78b29eb505705551f213ce6dbd34c6cc7d45bf` |
| `narrow-dark-audio-converter-precision-popup.png` | Opened final image | `bec7539ec02ece4c54a43c8bb8c7fa96920353d9bf092a468cfb1b91187d888b` |
| `narrow-dark-audio-converter-rate-popup.png` | Opened final image | `440143726d4ee91298ece496a4a45e1a6324216f096a47b73e5fe7a0e7c0c348` |
| `narrow-dark-audio-converter-result.png` | Exact hash reuse from individually viewed initial run | `dd2523a0c36248363bf325d20966d3a593acf0bd83ed6cb8b4b9f05ab81319ed` |
| `narrow-dark-audio-converter-top.png` | Opened final image | `90cd74df07dc8a98d2df4a4b4b907645112cab562b268f51454b1fe569f9c7c5` |
| `narrow-dark-audio-fade-controls.png` | Exact hash reuse from individually viewed initial run | `58e4ade880656c32705390f21a7f4701b4cc2e80cfc3861296c336d9a9696d0f` |
| `narrow-dark-audio-fade-error.png` | Exact hash reuse from individually viewed initial run | `2dc3b3259d374061fa1c28e3d46ece9f6d7f67af7064eac4ea9945ef625d679b` |
| `narrow-dark-audio-fade-output-options.png` | Opened final image | `4e6b97481272695844ed49d62b3697afb5428d23342719126c74a69f72d44f09` |
| `narrow-dark-audio-fade-result.png` | Exact hash reuse from individually viewed initial run | `b6c9b14ed75801add3b4db5ebb3e6c137e0ac9c73e8444bc440312af9de48e42` |
| `narrow-dark-audio-fade-top.png` | Exact hash reuse from individually viewed initial run | `78f601866b7ebc9c19ed9e2f42988057062d0697867a7638ad1b2ec320eac622` |
| `narrow-dark-audio-fade-waveform.png` | Opened final image | `e2070b5b2a48c8fe9f71308af0d4b85e7451aed8b31325b4c8767517c526d756` |
| `narrow-dark-audio-inspector-controls.png` | Exact hash reuse from individually viewed initial run | `5841782663d42f8881fe884c8d6028e32e05345d5c8b167cca8e8fd6a9de31a2` |
| `narrow-dark-audio-inspector-error.png` | Exact hash reuse from individually viewed initial run | `c266b5c33b786fd309a6acd1c82654519a12493ceb2b62d7743cd78b4e9c8b3b` |
| `narrow-dark-audio-inspector-result.png` | Opened final image | `839953dc603377d6d958506aa650c6bb4a842cb06d3a576bfbcd7f668298f761` |
| `narrow-dark-audio-inspector-save-popup.png` | Exact hash reuse from individually viewed initial run | `6285bc93567e37448a8728708cb3120dbe8a28bd6792343f682d80bb562a8526` |
| `narrow-dark-audio-inspector-top.png` | Exact hash reuse from individually viewed initial run | `5971a545c20360b2b9f6e13809eed44a111f9a7846eb1b0265cade888660d63d` |
| `narrow-dark-audio-inspector-waveform.png` | Opened final image | `4eda934cdbd7fdaa9bb71574ba165112af0796a25236123b0eff25c3c1495ef8` |
| `narrow-dark-audio-joiner-result.png` | Opened final image | `eb5ab9da534320675c2872663bb1a7009d6dfc609963a69ad25c407935fb6eb2` |
| `narrow-dark-audio-pitch-audio-options.png` | Opened final image | `35490628458fa1db2a2520d7c6737f4b4ee76d81120ca86293ac024fe3cd8064` |
| `narrow-dark-audio-pitch-controls.png` | Exact hash reuse from individually viewed initial run | `aa708770cd7fe0740f21536e84bc1586fbd0ad2584965170e4bbd7d15776eea7` |
| `narrow-dark-audio-pitch-error.png` | Exact hash reuse from individually viewed initial run | `e480620cd64e28092852adf87c8ccdc5aad3e24897fefa8c2973ca05b605f448` |
| `narrow-dark-audio-pitch-output-options.png` | Exact hash reuse from individually viewed initial run | `cc97e7a0c57eed857be48dd6bafa051e058ad430732f7780e981ef69c1907ea7` |
| `narrow-dark-audio-pitch-result.png` | Exact hash reuse from individually viewed initial run | `317a9605ed844239bc6bbf6de2e0975673f294f67623d8197f6d6318152c20fa` |
| `narrow-dark-audio-pitch-top.png` | Exact hash reuse from individually viewed initial run | `11ed85717cf30977f865f668a5fe48ef65904b90db37a344634f79d33de86c2a` |
| `narrow-dark-audio-speed-audio-options.png` | Opened final image | `eff68967ff0cfd401797df3dbb3af32e50dc1b4ca67d9833df7830b2f38a1c71` |
| `narrow-dark-audio-speed-controls.png` | Exact hash reuse from individually viewed initial run | `0727f9b9bc5310e75b95c161011d407974786d13dd41c647eb787318cdb713c9` |
| `narrow-dark-audio-speed-error.png` | Exact hash reuse from individually viewed initial run | `086378b0c1c8e51107c99f4de4dc760cf4bc0d859b3743f0a8edb830fcaa2eb3` |
| `narrow-dark-audio-speed-output-options.png` | Exact hash reuse from individually viewed initial run | `861a5fa6c85fc0d6ba724b7bd0c293667a6f06309a37042a54b199af3344e8a4` |
| `narrow-dark-audio-speed-result.png` | Exact hash reuse from individually viewed initial run | `9af90240fe9f62faf7f6dbe5eddf4d2fe48ef50427d0a69bd65da2d222ea57c5` |
| `narrow-dark-audio-speed-top.png` | Exact hash reuse from individually viewed initial run | `8e7dccc79eed9d68fc7e2b0d6641ed64266a5a205f343cd58887752165ae21c2` |
| `narrow-dark-audio-tempo-audio-options.png` | Opened final image | `eff68967ff0cfd401797df3dbb3af32e50dc1b4ca67d9833df7830b2f38a1c71` |
| `narrow-dark-audio-tempo-controls.png` | Exact hash reuse from individually viewed initial run | `2851968fb061ed757067b9af5e6830736fa8d47f9aea96bcedf31e8e89cea1a4` |
| `narrow-dark-audio-tempo-error.png` | Exact hash reuse from individually viewed initial run | `6d14070c41dda9f58695dc1aab82429f07bea6778b61b81c1fd32d5ed82af384` |
| `narrow-dark-audio-tempo-output-options.png` | Exact hash reuse from individually viewed initial run | `861a5fa6c85fc0d6ba724b7bd0c293667a6f06309a37042a54b199af3344e8a4` |
| `narrow-dark-audio-tempo-result.png` | Exact hash reuse from individually viewed initial run | `9af90240fe9f62faf7f6dbe5eddf4d2fe48ef50427d0a69bd65da2d222ea57c5` |
| `narrow-dark-audio-tempo-top.png` | Exact hash reuse from individually viewed initial run | `38e44a7d39612f3b3d04c0c80661b20ae7f27ec6c7cb3570fd163675a927ffd2` |
| `narrow-dark-audio-trimmer-result.png` | Opened final image | `7069d8b2e5a5d782324f51c3620dd74a3f759100d2f806b3a1a2b427ae2ab44c` |
| `narrow-dark-audio-volume-result.png` | Opened final image | `04b52b88e89a00ceb1a465bf476e874c22e36b8bd198c977dc39e57ac3e9da08` |
| `narrow-dark-audio-waveform-background-popup.png` | Exact hash reuse from individually viewed initial run | `a097f6bcb95a123e125f3a3b3f9a3dde790a193ef74056684935d72bd5cd3687` |
| `narrow-dark-audio-waveform-controls.png` | Exact hash reuse from individually viewed initial run | `14a79eb7000d10ad3eca9a8a45f1679d64096f5769ad62e8cbf4600fbcfc34f0` |
| `narrow-dark-audio-waveform-error.png` | Exact hash reuse from individually viewed initial run | `a62c9dd64c58f220a3d67eb7c570cd12e5d5823642366d10aef2194075c36924` |
| `narrow-dark-audio-waveform-foreground-popup.png` | Exact hash reuse from individually viewed initial run | `de5ddf5ed91bf4c42e93060441a38545e42569e6f8f8020e79477b60c8e99191` |
| `narrow-dark-audio-waveform-result.png` | Opened final image | `6f469a2ee631f20242027022d42c53096a3e74d29639e6bfa05b6df9c060490e` |
| `narrow-dark-audio-waveform-top.png` | Exact hash reuse from individually viewed initial run | `d02de7e07de58af0dee91c643b49aeb0b9c0b55c268c752c67ee7c3d7fdad60a` |
| `narrow-dark-audio-waveform-waveform.png` | Opened final image | `88ad9ac49afd7a38ee8ae1211f89cf297b7854dea99c0d2376e68473c7e9e0b5` |
| `narrow-dark-extract-audio-result.png` | Opened final image | `6189b35b8125f020d93428a68eaa72c990322916769d4d86dff57894a3dc3ff5` |
| `narrow-dark-mute-video-result.png` | Opened final image | `590ce35a9bef653d0ac45fe1609d561267adfb51af058d737dbfcc6a0e050a5b` |
| `narrow-dark-stereo-to-mono-audio-options.png` | Opened final image | `75c0a3920da7c4ca91f83f99192654d4a134b79083e68bad04cf228fdc5266e1` |
| `narrow-dark-stereo-to-mono-channels-popup.png` | Exact hash reuse from individually viewed initial run | `15d9438d62880eb7462e1e6c15a21210944dd825cd52188648a314054a7443e0` |
| `narrow-dark-stereo-to-mono-controls.png` | Exact hash reuse from individually viewed initial run | `b91d2e17c483f412f54755d6c11cf6451ed4ef562e4bb250d1ba2eb6a0c49ceb` |
| `narrow-dark-stereo-to-mono-error.png` | Exact hash reuse from individually viewed initial run | `d6bed804cdda44c165ea7f74238ca7458e123e7f935188e3ce3c7ef68eca392f` |
| `narrow-dark-stereo-to-mono-output-options.png` | Exact hash reuse from individually viewed initial run | `21088bd0447b47b7210ca485d71077da3220bce1f492f35095d570e269fa2aa3` |
| `narrow-dark-stereo-to-mono-result.png` | Opened final image | `6ad171da5e276da3b3f889323ae41dac55e1849623611ccbec86ee388680fbba` |
| `narrow-dark-stereo-to-mono-top.png` | Exact hash reuse from individually viewed initial run | `f598f083f9a5b2b564ef308f9ba0e159bcac3af81fb9d2c9bdc64fbfa32da6dd` |
| `narrow-dark-video-inspector-result.png` | Opened final image | `6c97317c0c729252e64117c4c624eec4b834a910fccb577769420288b0756a92` |
| `narrow-dark-video-trim-result.png` | Opened final image | `cb9538c46297b1aa435d916537c818ba81f13022934e1a1f063906d969bbeab6` |
