# Polymath Pocket voice adapter

Local CPU inference for the existing finalized Raphael reference. The public API
is `Engine::load(directory)` and `Engine::generate(text, &AtomicBool, callback)`;
the callback receives mono f32 PCM at 24,000 Hz and may block for playback
backpressure. Cancellation joins generation/decoder threads before returning.
The host must perform pitch-preserving 0.85× playback, audio-focus management and
lifecycle shutdown. Do not change sample rate to implement the pace.

The private asset directory must contain `model.safetensors`, `tokenizer.model`
and `voice.safetensors`. The last file is the existing exported transformer KV
state, not a generic raw speaker embedding. No model/reference data is checked
into this crate. No server, HTTP client, Hub download, Python, GPU feature, voice
catalog or audio-cloning encoder is included. No fallback voice is substituted.
Generation uses the original English18M config, temperature 0.3, EOS threshold
−1, one drifting decode step, 50-token chunks and the upstream seed42 default.

The CPU inference dependency is `ptts` commit
`7efa26973f81bba42cf2ace8da2c1eb9b605d54d` (MIT OR Apache-2.0), matching the
embedded source revision found in the installed native Pocket runtime. The
adapted official Pocket wrapper is pinned separately in `UPSTREAM.json` and its
MIT license is retained. That wrapper source is newer than the v3.3.0 Python tag;
no claim is made that the old binary is reproduced bit for bit. Changes are
limited to local paths, the English configuration, cached-state import,
SentencePiece-only tokenization and bounded streaming/error handling.

The model publisher currently identifies `kyutai/pocket-tts` as CC BY 4.0 with
gated acceptable-use terms. Host packaging owns cached-model attribution,
checksums and personal-reference handling; code licensing does not establish
permission for unrelated voices. No gated weights were downloaded here.

Android uses CPU F32 with no Accelerate/Metal/CUDA features. SentencePiece0.14
uses its static C++ implementation, so the NDK/CMake cross-build must be checked.
The crate has not yet been compiled or run on Android. Asset format/config tests,
synthetic streaming/cancellation and device playback are required before claiming
runtime availability or matching desktop speed/likeness.
