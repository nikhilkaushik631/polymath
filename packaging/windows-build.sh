#!/bin/sh
# Cross-build the egui desktop app on macOS with Homebrew mingw-w64.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
command -v x86_64-w64-mingw32-gcc >/dev/null || { echo 'Install mingw-w64 first.' >&2; exit 1; }
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="$ROOT/artifacts/platform-build"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
cargo build --locked --release --bin polymath --target x86_64-pc-windows-gnu
OUT="$ROOT/dist/windows/Polymath"
mkdir -p "$OUT"
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/polymath.exe" "$OUT/Polymath.exe"
python3 packaging/platform-notices.py "$OUT/licenses"
cp docs/WINDOWS.md "$OUT/BUILD-NOTES.md"
# Bundle only imported MinGW runtime DLLs, including their own dependencies.
python3 - "$OUT" <<'PYCODE'
from pathlib import Path
import re, shutil, subprocess, sys, zipfile
root = Path(sys.argv[1])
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
with zipfile.ZipFile(root.parent / 'Polymath-Windows-x64.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in sorted(root.rglob('*')):
        if path.is_file(): archive.write(path, path.relative_to(root.parent))
PYCODE
shasum -a 256 dist/windows/Polymath-Windows-x64.zip
