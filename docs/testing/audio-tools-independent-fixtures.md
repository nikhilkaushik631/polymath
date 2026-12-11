# Independent audio fixture plan

Oracle: `tests/media_audio_oracle.py`. This document defines coverage; the
[validation receipt](audio-tools-validation.json) records the passing run and its
source hashes. The parent runner owns compilation and execution.

The oracle creates 12 small, original WAV sources: exact stereo DC, PCM24/Float32
versions, mono DC, a four-second 440 Hz tone, a four-second fade source, bounded
120-second 8 kHz preview source, clipping samples, unequal-channel statistics,
silence, overrange float samples and synthetic RIFF INFO tags. No user media or
reference implementation is used. Source SHA-256 hashes must remain unchanged.

The 52-job exchange includes 36 expected successes and 16 expected failures:

- Parse RIFF headers and all samples independently for PCM16, PCM24 and IEEE
  Float32. Check source-rate preservation, input decoding, integer clipping and
  float headroom without deriving expected values from the application.
- Verify 8/48/96 kHz conversion and mono averaging, stereo duplication, left/right
  extraction and swapping using distinct exact channel values.
- Separate speed, tempo and pitch by output duration, interpolated zero crossings
  and a DFT projection of the expected tone. Cover identity, parameter extremes
  and a half-semitone shift. Identity samples must remain exact. Windowed timing
  transforms have an explicit small tail-duration tolerance; this is not an audio
  quality or algorithm-equivalence claim.
- Check linear fades on transformed output time and a 30-second preview retaining
  the full 60-second transform/fade graph.
- Compare complete-stream peak and RMS to independent all-channel arithmetic;
  verify silent null metrics, positive overrange dBFS, bounded tags and precision.
- Independently decode exported PNGs to RGB, verifying requested dimensions,
  foreground/background colors and corner margins. No screenshot comparison or
  renderer-derived golden image is used.
- Reject invalid transforms, sample rates, channel routes, fades and PNG bounds;
  preserve collision sentinels/source aliases, cancel without publication and
  retire private staging directories.

Run only with a parent-approved actual-source component binary:

```sh
python3 -B tests/media_audio_oracle.py --binary /absolute/component-test \
  --output /absolute/new-evidence-directory
```

The evidence directory must be new. The lane retains the existing 3 GiB component
reserve, allows at most 96 MiB of evidence, bounds the exchange to 180 seconds,
and writes `audio-oracle-report.json` with tracebacks and artifact hashes. It does
not install tools, access a phone, launch the app, or claim native input, physical
sound quality, reference export-byte parity or packaged delivery acceptance.
