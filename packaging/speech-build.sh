#!/bin/sh
# Build the migrated whisper.cpp CLI; reuse the existing multilingual model.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
SPEECH=${POLYMATH_SPEECH_ROOT:-"$ROOT/../speech-engine"}
BUILD=${POLYMATH_SPEECH_BUILD:-"$SPEECH/build"}
cmake -S "$SPEECH" -B "$BUILD" \
    -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
    -DGGML_METAL=OFF -DGGML_ACCELERATE=ON -DGGML_BLAS=ON \
    -DGGML_BLAS_VENDOR=Apple -DWHISPER_BUILD_TESTS=OFF \
    -DWHISPER_BUILD_EXAMPLES=ON
cmake --build "$BUILD" --target whisper-cli -j 1
shasum -a 256 "$BUILD/bin/whisper-cli"
