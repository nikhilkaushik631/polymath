#!/bin/sh
# Cross-build the egui desktop app on macOS with Homebrew mingw-w64.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
python3 "$ROOT/packaging/source-provenance.py" guard
command -v x86_64-w64-mingw32-gcc >/dev/null || { echo 'Install mingw-w64 first.' >&2; exit 1; }
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=$(python3 "$ROOT/packaging/build-path.py")
export CARGO_TARGET_DIR
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
# aws-lc ships Windows x64 assembly objects for builders without NASM. This
# keeps assembly enabled and applies only to this Windows cross-build process.
if ! command -v nasm >/dev/null 2>&1; then
    export AWS_LC_SYS_PREBUILT_NASM=1
fi
cargo build --locked --release --bin polymath --target x86_64-pc-windows-gnu
WINDOWS_OUTPUT="$ROOT/dist/windows"
mkdir -p "$WINDOWS_OUTPUT"
# Never package a previous staging folder: it may contain obsolete runtimes.
# Only this newly generated directory is removed, even when packaging fails.
WINDOWS_STAGE=$(mktemp -d "$WINDOWS_OUTPUT/.polymath-stage.XXXXXX")
trap 'rm -rf -- "$WINDOWS_STAGE"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
OUT="$WINDOWS_STAGE/Polymath"
mkdir -p "$OUT"
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/polymath.exe" "$OUT/Polymath.exe"
python3 packaging/platform-notices.py "$OUT/licenses" --target windows
cp docs/WINDOWS.md "$OUT/BUILD-NOTES.md"
# Bundle only imported MinGW runtime DLLs, including their own dependencies.
python3 - "$OUT" "$WINDOWS_OUTPUT" <<'PYCODE'
from pathlib import Path
import os, re, shutil, subprocess, sys, zipfile
root = Path(sys.argv[1])
destination = Path(sys.argv[2]) / 'Polymath-Windows-x64.zip'
runtimes = {'libwinpthread-1.dll', 'libgcc_s_seh-1.dll', 'libstdc++-6.dll'}
pending = [root / 'Polymath.exe']
imports = {}
while pending:
    binary = pending.pop()
    output = subprocess.check_output(['x86_64-w64-mingw32-objdump', '-p', str(binary)], text=True)
    names = re.findall(r'DLL Name:\s+(\S+)', output)
    imports[binary.name] = names
    for name in names:
        if name.lower() not in runtimes or (root / name).exists():
            continue
        candidate = Path(subprocess.check_output(['x86_64-w64-mingw32-gcc', '-print-file-name=' + name], text=True).strip())
        prefix = Path(subprocess.check_output(['brew', '--prefix', 'mingw-w64'], text=True).strip())
        if not candidate.is_file():
            candidate = next(iter(sorted((prefix / 'toolchain-x86_64').rglob(name))), None)
        if candidate is None or not candidate.is_file():
            raise SystemExit('Missing imported runtime: ' + name)
        shutil.copyfile(candidate, root / name)
        shutil.copyfile(prefix / 'COPYING', root / 'licenses/MinGW-COPYING')
        pending.append(root / name)
(root / 'DLL-IMPORTS.txt').write_text('\n'.join(f'{name}: {", ".join(dlls)}' for name, dlls in imports.items()) + '\n')
staged_zip = root.parent / destination.name
with zipfile.ZipFile(staged_zip, 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in sorted(root.rglob('*')):
        if path.is_file(): archive.write(path, path.relative_to(root.parent))
with zipfile.ZipFile(staged_zip) as archive:
    if archive.testzip() is not None:
        raise SystemExit('Windows archive checksum validation failed')
    for required in ('Polymath/Polymath.exe', 'Polymath/BUILD-NOTES.md', 'Polymath/DLL-IMPORTS.txt'):
        if archive.getinfo(required).file_size == 0:
            raise SystemExit('Empty required archive entry: ' + required)
# Same filesystem replacement keeps the prior deliverable intact on failure.
os.replace(staged_zip, destination)
PYCODE
shasum -a 256 dist/windows/Polymath-Windows-x64.zip
