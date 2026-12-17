#!/bin/bash
# Local validation tiers. Keep Cargo's shared target cache between ordinary edits.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
if [[ -e "$root/upstream/active.json" || -L "$root/upstream/active.json" ]]; then
    exec python3 "$root/packaging/active-upstream.py" dispatch -- "$@"
fi
export CARGO_BUILD_JOBS=1
CARGO_TARGET_DIR=$(python3 "$root/packaging/build-path.py")
export CARGO_TARGET_DIR

usage() {
    cat <<'EOF'
Usage: ./packaging/verify.sh lint|quick|test <full-test-name>|visual|release

  lint      Formatting and whitespace checks only.
  quick     Lint and an incremental offline cargo check.
  test      Lint and one exact app test, e.g. tests::reader_shortcut_uses_saved_key_and_releases_previous_key.
  visual    Debug build and native UI smoke checks.
  release   Optimized build, signed candidate app, native/background checks, and verified candidate DMG.

The release candidate stays in dist/Polymath-verify.app and dist/verify/Polymath.dmg.
This script never replaces the installed app. Do not run cargo clean between ordinary edits.
Set POLYMATH_TEST_PROFILE=release to reuse an already-built optimized test binary.
Gitless/reconstructed candidates require explicit POLYMATH_SOURCE_SNAPSHOT,
POLYMATH_SOURCE_OBJECTS and (for this snapshot) POLYMATH_SOURCE_WINIT_OBJECTS.
See packaging/verify-source.md. An enclosing Git checkout is never accepted.
EOF
}

lint() {
    local failed=0
    python3 "$root/packaging/verify-source.py" || failed=1
    cargo fmt --all -- --check || failed=1
    return "$failed"
}

case "${1:-quick}" in
    lint)
        [[ $# -eq 1 ]] || { usage >&2; exit 2; }
        lint
        ;;
    quick)
        [[ $# -le 1 ]] || { usage >&2; exit 2; }
        lint
        cargo check --locked --offline --bin polymath
        ;;
    test)
        [[ $# -eq 2 ]] || { usage >&2; exit 2; }
        lint
        test_profile_args=()
        case "${POLYMATH_TEST_PROFILE:-dev}" in
            dev) ;;
            release) test_profile_args+=(--release) ;;
            *) echo "POLYMATH_TEST_PROFILE must be dev or release." >&2; exit 2 ;;
        esac
        test_log=$(mktemp)
        trap 'rm -f "$test_log"' EXIT
        # Match the upstream debug UI test stack without changing app launches.
        RUST_MIN_STACK="${RUST_MIN_STACK:-16777216}" cargo test --locked --offline "${test_profile_args[@]}" --lib "$2" -- --exact --nocapture 2>&1 | tee "$test_log"
        if grep -q 'running 0 tests' "$test_log"; then
            echo "No app test matched '$2'. Use its fully qualified name." >&2
            exit 1
        fi
        ;;
    visual)
        [[ $# -eq 1 ]] || { usage >&2; exit 2; }
        lint
        cargo build --locked --offline
        POLYMATH_QA_BINARY="$CARGO_TARGET_DIR/debug/polymath" python3 tests/native_smoke.py
        ;;
    release)
        [[ $# -eq 1 ]] || { usage >&2; exit 2; }
        lint
        cargo build --locked --offline --release
        python3 "$root/packaging/source-provenance.py" record --binary "$CARGO_TARGET_DIR/release/polymath"
        candidate="$root/dist/Polymath-verify.app"
        # Never replace a candidate while its own executable/helpers are live.
        # This check does not signal or alter any installed Polymath process.
        python3 - "$candidate" <<'PY_CHECK_CANDIDATE'
from pathlib import Path
import subprocess, sys
macos = (Path(sys.argv[1]) / "Contents/MacOS").resolve()
for line in subprocess.check_output(["/bin/ps", "-ww", "-axo", "pid=,comm="], text=True).splitlines():
    fields = line.strip().split(None, 1)
    if len(fields) == 2 and Path(fields[1]).resolve().is_relative_to(macos):
        raise SystemExit(f"Candidate is still running (PID {fields[0]}); its bundle was preserved. Close that candidate before rebuilding it.")
PY_CHECK_CANDIDATE
        if [[ -e "$candidate" ]]; then
            rm -r -- "$candidate"
        fi
        POLYMATH_BINARY="$CARGO_TARGET_DIR/release/polymath" POLYMATH_BUNDLE_PATH="$candidate" ./packaging/bundle.sh
        POLYMATH_ICON_TEXT_HELPER="$candidate/Contents/MacOS/PolymathIconText" python3 tests/icon_text_smoke.py
        POLYMATH_VOICE_SUPERVISOR="$candidate/Contents/MacOS/PolymathVoicebox" python3 tests/voice_supervisor_smoke.py
        POLYMATH_QA_BINARY="$candidate/Contents/MacOS/Polymath" python3 tests/native_smoke.py
        POLYMATH_QA_BINARY="$candidate/Contents/MacOS/Polymath" python3 tests/latex_smoke.py
        POLYMATH_TEST_APP="$candidate" python3 tests/background_smoke.py
        POLYMATH_TEST_APP="$candidate" python3 tests/reopen_smoke.py
        POLYMATH_CLIPBOARD_HELPER="$candidate/Contents/MacOS/PolymathGlobalDictation" python3 tests/read_aloud_hud_smoke.py
        mkdir -p "$root/dist/verify"
        POLYMATH_APP_BUNDLE="$candidate" ./packaging/build-dmg.sh "$root/dist/verify"
        codesign --verify --strict --deep "$candidate"
        shasum -a 256 "$candidate/Contents/MacOS/Polymath" "$root/dist/verify/Polymath.dmg"
        ;;
    *)
        usage >&2
        exit 2
        ;;
esac
