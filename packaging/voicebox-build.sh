#!/bin/sh
# Build only the pinned local Voicebox server, leaving the working runtime intact.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
PYTHON_BIN=${POLYMATH_VOICEBOX_PYTHON:-"$HOME/.local/share/uv/python/cpython-3.12.12-macos-aarch64-none/bin/python3.12"}
[ -x "$PYTHON_BIN" ] || { echo "Python 3.12 is required; set POLYMATH_VOICEBOX_PYTHON to an existing interpreter." >&2; exit 1; }
umask 077
exec "$PYTHON_BIN" - "$ROOT" <<'PY'
import ast
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import uuid

root = Path(sys.argv[1]).resolve()
source = Path(os.environ.get('POLYMATH_VOICEBOX_SOURCE', root.parent / 'voicebox')).resolve()
expected = os.environ.get('POLYMATH_VOICEBOX_SOURCE_PIN', 'a24f8ad99e024c6668bd74a536d5f5a97ed301a0')
if sys.version_info[:2] != (3, 12):
    raise SystemExit('Use Python 3.12: upstream requires >=3.12,<3.13.')
if (platform.system(), platform.machine()) != ('Darwin', 'arm64'):
    raise SystemExit('This recipe packages the macOS ARM64 runtime only.')
commit = subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'HEAD'], text=True).strip()
if commit != expected:
    raise SystemExit(f'Voicebox source pin mismatch: expected {expected}, found {commit}')
def verify_local_patch(source, patch_path):
    reviewed_sha = 'b1ceaa45b3ed8ab15571a9f9484cff8e0de3be1eb78f11ec5534cb7ce6de8d9c'
    patch = patch_path.read_bytes()
    if hashlib.sha256(patch).hexdigest() != reviewed_sha:
        raise SystemExit('Voicebox local patch differs from the reviewed Polymath runtime integration patch.')
    if subprocess.run(['git', '-C', str(source), 'diff', '--cached', '--quiet']).returncode:
        raise SystemExit('Voicebox has staged changes; only the reviewed unstaged patch is allowed.')
    actual = subprocess.check_output([
        'git', '-C', str(source), '-c', 'color.ui=false', 'diff', '--binary',
        '--no-ext-diff', '--no-textconv', '--no-renames', '--unified=3',
        '--src-prefix=a/', '--dst-prefix=b/', 'HEAD',
    ])
    if actual != patch:
        raise SystemExit('Voicebox source must contain exactly packaging/voicebox-local-runtime.patch and no other tracked changes.')
    return reviewed_sha

patch_path = root / 'packaging/voicebox-local-runtime.patch'
patch_sha = verify_local_patch(source, patch_path)
backend = source / 'backend'
version = None
for node in ast.parse((backend / '__init__.py').read_text()).body:
    if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == '__version__' for t in node.targets):
        version = ast.literal_eval(node.value)
if not isinstance(version, str) or not version or any(c not in '0123456789.-abcdefghijklmnopqrstuvwxyz' for c in version):
    raise SystemExit('Cannot read a safe literal backend __version__.')
# Validate the install profile and any existing environment before writing a new
# attempt receipt. Neither a failed disk preflight nor a retry alters prior proof.
base_records = root / 'artifacts/voicebox-build' / commit / 'polymath-lean'
lock = Path(os.environ['POLYMATH_VOICEBOX_LOCK']).resolve() if os.environ.get('POLYMATH_VOICEBOX_LOCK') else base_records.parent / 'requirements.freeze.txt'
if not lock.is_file():
    raise SystemExit(f'Pinned dependency freeze is required for the host profile: {lock}')
profile_file = root / 'packaging/voicebox_packaging_profile.py'
profile_namespace = {'__name__': 'voicebox_packaging_profile'}
exec(compile(profile_file.read_text(), str(profile_file), 'exec'), profile_namespace)
full_freeze = lock.read_text()
input_lock_sha = hashlib.sha256(full_freeze.encode()).hexdigest()
requirement_text, omitted = profile_namespace['install_profile'](full_freeze)
venv = backend / 'venv'
python = venv / 'bin/python'
reuse = False
reuse_receipt = None
reuse_probe_commands = []
frozen = None
probe_reason = 'No matching recorded Python 3.12 environment'
prior_receipts = sorted((base_records / 'attempts').glob('*/receipt.json'), reverse=True)
prior_receipts.append(base_records / 'receipt.json')
if python.is_file() and any(path.is_file() for path in prior_receipts):
    probe_env = dict(os.environ, PIP_NO_CACHE_DIR='1', PIP_DISABLE_PIP_VERSION_CHECK='1',
                     PYTHONDONTWRITEBYTECODE='1')
    try:
        command = [str(python), '-c', 'import sys; print(f"{sys.version_info.major}.{sys.version_info.minor}")']
        reuse_probe_commands.append(command)
        python_version = subprocess.check_output(command, env=probe_env, text=True, timeout=15).strip()
        if python_version == '3.12':
            command = [str(python), '-m', 'pip', 'freeze', '--all']
            reuse_probe_commands.append(command)
            frozen = subprocess.check_output(command, env=probe_env, text=True, timeout=60)
            for previous_path in prior_receipts:
                previous_freeze = previous_path.parent / 'requirements.freeze.txt'
                if not previous_path.is_file() or not previous_freeze.is_file():
                    continue
                try:
                    previous = json.loads(previous_path.read_text())
                    matches = profile_namespace['can_reuse_environment'](
                        python_version, frozen, previous_freeze.read_text(), previous,
                        requirement_text, commit, input_lock_sha)
                except (ValueError, OSError):
                    continue
                if matches:
                    reuse, reuse_receipt = True, previous_path
                    probe_reason = 'Python 3.12, exact freeze and recorded filtered install profile match'
                    break
    except (OSError, subprocess.SubprocessError) as error:
        probe_reason = f'Existing environment could not be verified: {type(error).__name__}'
minimum_gib = 6 if reuse else 12
for directory in (root, source):
    free = shutil.disk_usage(directory).free
    if free < minimum_gib * 1024**3:
        raise SystemExit(f'Voicebox source build needs at least {minimum_gib} GiB free ({probe_reason}); {directory} has {free / 1024**3:.2f} GiB. No build started.')

attempt = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ') + '-' + uuid.uuid4().hex[:8]
records = base_records / 'attempts' / attempt
records.mkdir(parents=True, exist_ok=False)
freeze = records / 'requirements.freeze.txt'
receipt_path = records / 'receipt.json'
receipt = {
    'source_commit': commit, 'source_version': version, 'source': str(source),
    'local_patch': str(patch_path), 'local_patch_sha256': patch_sha,
    'python': sys.version, 'interpreter': sys.executable,
    'started_at': datetime.now(timezone.utc).isoformat(),
    'status': 'running', 'commands': [], 'tts_model_download_policy': 'offline',
    'attempt': attempt, 'reused_environment': reuse,
    'reuse_source_receipt': str(reuse_receipt) if reuse_receipt else None,
    'reuse_verification': probe_reason, 'reuse_probe_commands': reuse_probe_commands,
    'minimum_free_gib': minimum_gib,
    'packaging_profile': 'polymath-tts-selected-engines',
    'free_bytes_at_start': shutil.disk_usage(source).free,
    'requirements_sha256': {},
}
for name in ('requirements.txt', 'requirements-nodeps.txt', 'requirements-mlx.txt', 'build_binary.py'):
    receipt['requirements_sha256'][name] = hashlib.sha256((backend / name).read_bytes()).hexdigest()


# Keep this profile separate from upstream's all-integrations build. Preserve
# the complete original dependency freeze and every prior runtime receipt.
receipt['packaging_inputs_sha256'] = {
    name: hashlib.sha256((root / 'packaging' / name).read_bytes()).hexdigest()
    for name in ('voicebox-runtime-entry.py', 'voicebox-polymath.spec',
                 'voicebox_packaging_profile.py', 'voicebox-local-runtime.patch',
                 'voicebox-build.sh')
}
receipt['excluded_modules'] = list(profile_namespace['EXCLUDED_MODULES'])


def save_receipt():
    temporary = receipt_path.with_suffix('.json.tmp')
    temporary.write_text(json.dumps(receipt, indent=2) + '\n')
    temporary.replace(receipt_path)

env = dict(os.environ, PIP_NO_CACHE_DIR='1', PIP_DISABLE_PIP_VERSION_CHECK='1',
           HF_HUB_OFFLINE='1', TRANSFORMERS_OFFLINE='1', HF_HUB_DISABLE_TELEMETRY='1',
           VOICEBOX_CLOUD_ENABLED='0', VOICEBOX_MCP_ENABLED='0', PYTHONDONTWRITEBYTECODE='1')
# Keep build-time model/cache writes isolated from user voices and model storage.
env['HF_HOME'] = str(records / 'offline-model-cache')
env['VOICEBOX_MODELS_DIR'] = str(records / 'offline-model-cache')
env['HF_HUB_CACHE'] = str(records / 'offline-model-cache/hub')
env['TRANSFORMERS_CACHE'] = str(records / 'offline-model-cache/transformers')
env['TORCH_HOME'] = str(records / 'offline-model-cache/torch')
env['XDG_CACHE_HOME'] = str(records / 'build-cache')
env['PYINSTALLER_CONFIG_DIR'] = str(records / 'build-cache/pyinstaller')
env['POLYMATH_VOICEBOX_SOURCE'] = str(source)

def run(*command):
    command = [str(part) for part in command]
    receipt['commands'].append(command)
    save_receipt()
    print(shlex.join(command), flush=True)
    with (records / 'build.log').open('a') as log:
        log.write('\n$ ' + shlex.join(command) + '\n')
        log.flush()
        subprocess.run(command, cwd=source, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)

save_receipt()
try:
    if not venv.exists():
        run(sys.executable, '-m', 'venv', venv)
    if not python.is_file():
        raise RuntimeError('Existing backend/venv is incomplete; it was preserved.')
    receipt['input_lock_sha256'] = input_lock_sha
    install_requirements = records / 'requirements.install.txt'
    install_requirements.write_text(requirement_text)
    receipt['install_profile_sha256'] = hashlib.sha256(requirement_text.encode()).hexdigest()
    receipt['omitted_distributions'] = omitted
    receipt['retained_engines'] = sorted(profile_namespace['RETAINED_ENGINES'])
    if not reuse:
        run(python, '-c', 'import sys; assert sys.version_info[:2] == (3, 12), "Existing venv must use Python 3.12"')
        run(python, '-m', 'pip', '--version')
        # Preserve the reviewed dependency overrides; do not silently remove extras
        # from an existing environment. A mismatch below stops before packaging.
        run(python, '-m', 'pip', 'install', '--no-cache-dir', '--no-deps',
            '--find-links', 'https://k2-fsa.github.io/icefall/piper_phonemize.html',
            '-r', install_requirements)
        command = [str(python), '-m', 'pip', 'freeze', '--all']
        receipt['commands'].append(command)
        frozen = subprocess.check_output(command, cwd=source, env=env, text=True)
    freeze.write_text(frozen)
    receipt['dependency_freeze'] = str(freeze)
    receipt['dependency_freeze_sha256'] = hashlib.sha256(frozen.encode()).hexdigest()
    if frozen != requirement_text:
        raise RuntimeError('Installed dependency freeze differs from the filtered profile; environment preserved, no packaging started.')
    # Host-owned spec: no Tauri copy, MCP shim, or unused demo/ASR/LLM routes.
    run(python, '-m', 'PyInstaller', '--noconfirm', '--clean',
        '--distpath', backend / 'dist', '--workpath', backend / 'build/polymath-lean',
        root / 'packaging/voicebox-polymath.spec')
    binary = backend / 'dist/voicebox-server'
    if not binary.is_file():
        raise RuntimeError('PyInstaller completed without producing voicebox-server.')
    command = [str(binary), '--version']
    receipt['commands'].append(command)
    binary_version = subprocess.check_output(command, cwd=source, env=env, text=True, timeout=120).strip()
    if binary_version != f'voicebox-server {version}':
        raise RuntimeError(f'Packaged version mismatch: {binary_version!r}')
    with binary.open('rb') as stream:
        receipt['binary_sha256'] = hashlib.file_digest(stream, 'sha256').hexdigest()
    receipt['binary'] = str(binary)
    receipt['binary_bytes'] = binary.stat().st_size
    receipt['binary_version'] = binary_version
    receipt['model_cache_files'] = [str(path.relative_to(records)) for path in (records / 'offline-model-cache').rglob('*') if path.is_file()]
    receipt['status'] = 'built-not-promoted'
    print(f'Built {binary}; provenance: {receipt_path}. Keep the working runtime until isolated API checks pass.')
except BaseException as error:
    receipt['status'] = 'failed'
    receipt['error'] = str(error)
    raise
finally:
    receipt['finished_at'] = datetime.now(timezone.utc).isoformat()
    save_receipt()
PY
