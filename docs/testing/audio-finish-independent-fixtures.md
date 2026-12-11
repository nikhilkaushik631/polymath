# Audio finish: independent fixture checks

## Scope and status

The new oracle covers Reverse audio, Remove silence, and Noise generator using original local synthetic signals. It does not use reference audio, website code, assets, or UI, and does not claim reference algorithm parity. This document describes source-ready checks; execution and visual acceptance belong to a recorded parent-controlled run.

`tests/media_audio_finish_oracle.py --binary <component-test-binary> --output <new-evidence-directory>` submits **55 cases: 32 successful outputs and 23 expected errors** to the typed core exchange. It independently parses RIFF samples and headers and verifies results after the exchange. The default free-space reserve is 3 GiB; an explicitly authorized bounded component run may select `--reserve-gib 2`. Evidence is capped at 24 MiB. No audio playback is performed.

## Reverse and silence fixtures

- Asymmetric stereo integer ramps at 11025 Hz with odd frame counts, PCM16/PCM24, and exact binary Float32 values beyond ±1 verify frame reversal, channel order, full-duration preservation and exact double-reverse identity.
- Eight-channel, 192 kHz and 40-second fixtures exercise supported layouts/rates and tail-first 30-second previews. Preview samples must equal the first 30 seconds of the full processed output.
- Quiet runs immediately below, equal to and above the minimum length, leading/interior/trailing silence, 11025 Hz ceil-rounded padding, overlapping padding, one active channel and antiphase stereo verify retained frame order without gain or implicit fades.
- Adjacent representable Float32 values surrounding the −40 dBFS threshold leave exactly one active frame. The independent oracle finds quiet runs using maximum absolute channel amplitude, strict threshold comparison and declared ceil-rounded minimum/padding frame counts; expected samples come only from the original source.
- Silence metadata must match measured full output duration, removed duration and the actual number of removed regions. All-quiet inputs fail even below the minimum duration. NaN inputs, invalid parameters, missing streams, existing destinations, source aliases, pre-cancellation and cancellation during processing must fail without publication.

## Noise measurements

Nine eight-second signals cover White/Pink/Brown with seeds 0, 1 and `u64::MAX`. Independent original radix-two FFT analysis averages sixteen 8192-sample Hann periodograms. Mean power per frequency bin in octave bands from 125 to 4000 Hz is fitted against logarithmic frequency. Expected slopes are 0/−3/−6 dB per octave, respectively, within ±1 dB per octave. This tests a declared original acoustic contract rather than duplicating the production PRNG or filters.

Excluding 20 ms at each end, stationary RMS must be 0.16 ±0.04 at 100% volume, absolute DC mean below 0.04, and clipped fraction below 0.0001. WAV output must be 48 kHz mono PCM16 with exact duration and zero endpoints. Repeated seeds/settings reproduce identical files, different seeds differ, 10% volume is linear within two PCM16 steps, and a 30-second preview exactly matches the prefix of a 40-second full render. Invalid duration/volume, collision and cancellation are also checked.

## UI checks and captures

`src/media_tools_audio_finish_tests.rs` verifies atomic configuration, whole-track typed dispatch, exact unsigned 64-bit seed editing, invalid-seed action guards, source-free generator actions without autoplay, busy cancellation and bounded keyboard-dismissable menus. Tests use the host spacing and 125% scale.

The ignored test `media_tools::audio_finish_tests::media_audio_finish_layout_captures` writes **36 synthetic PNGs**: top, controls, result, error and busy for all three tools, plus three relevant menus, in desktop light and narrow dark profiles. Use `MEDIA_AUDIO_FINISH_CAPTURE_DIR` and optional `MEDIA_TOOL_CAPTURE_PROFILE`; receipts are `audio-finish-manifest-{profile}.json`. Each profile has 18 images. These are component states, not evidence of a packaged app, native file dialog, or audible playback.

## Integrity and limitations

Source and existing destination hashes must remain unchanged, failed jobs publish no output, and private staging directories must be retired. Statistical noise checks are finite-duration measurements, not a proof for every seed. No audibility, therapeutic effect or health claim is tested. Actual compilation, runtime results, capture review and package/native checks must be reported separately.
