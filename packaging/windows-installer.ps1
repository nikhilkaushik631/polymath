[CmdletBinding()]
param(
    [string] $PackageDirectory,
    [string] $OutputDirectory,
    [string] $PackageZip
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

if ($env:OS -ne 'Windows_NT' -or -not [Environment]::Is64BitProcess) {
    throw 'Run this script from 64-bit PowerShell on Windows.'
}
if ($PackageDirectory -and $PackageZip) { throw 'Specify only one package directory or package ZIP.' }

$root = Split-Path -Parent $PSScriptRoot
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $root 'dist\windows' }
if ($PackageZip) {
    $package = (Resolve-Path -LiteralPath $PackageZip).ProviderPath
    $inputType = 'zip'
} else {
    if (-not $PackageDirectory) { $PackageDirectory = Join-Path $root 'dist\windows\Polymath' }
    $package = (Resolve-Path -LiteralPath $PackageDirectory).ProviderPath
    $inputType = 'directory'
}

$compiler = Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    $iscc = Get-Command ISCC.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $iscc) { throw 'Inno Setup 6 was not found. Install it or add ISCC.exe to PATH.' }
    $compiler = $iscc.Source
}
$python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
if (-not [IO.Path]::IsPathRooted($OutputDirectory)) {
    $OutputDirectory = Join-Path (Get-Location).ProviderPath $OutputDirectory
}

# Pipe the script through stdin so arguments stay separate even on PowerShell 5.1.
$previous = $ErrorActionPreference
try {
    $ErrorActionPreference = 'Continue'
    @'
import ast
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import tomllib
import zipfile


MAX_FILES = 4096
MAX_BYTES = 16 * 1024**3
RESERVED = re.compile(r'^(CON|PRN|AUX|NUL|COM[1-9\u00b9\u00b2\u00b3]|LPT[1-9\u00b9\u00b2\u00b3])(?:\.|$)', re.I)
ROOT_FILES = {'polymath.exe', 'build-notes.md', 'dll-imports.txt', 'windows-runtime.json'}
HELPERS = {
    'polymathwindowsspeech.exe', 'polymathwindowsdictation.exe',
    'polymathwindowssandbox.exe', 'polymathwindowsai.exe', 'polymathwindowsactions.exe',
}
UNAVAILABLE_WINDOWS = {'neural-voices', 'audiobook'}


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def checked_parts(name):
    parts = name.split('/')
    if not parts or any(
        not part or part in ('.', '..') or part.endswith((' ', '.')) or RESERVED.match(part)
        or any(ord(character) < 32 or character in '<>:"\\|?*{}' for character in part)
        for part in parts
    ):
        raise ValueError(f'Unsafe package path: {name!r}')
    return parts


def register_path(name, seen):
    parts = checked_parts(name)
    key = name.casefold()
    if key in seen:
        raise ValueError(f'Duplicate Windows package path: {name}')
    seen.add(key)
    if len(seen) > MAX_FILES:
        raise ValueError('The package contains too many files.')
    return parts


def is_reparse(path):
    return bool(path.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def stage_directory(source, destination):
    if not source.is_dir() or is_reparse(source):
        raise ValueError(f'Package directory is missing or is a link: {source}')
    seen = set()
    total = 0
    pending = [source]
    while pending:
        for node in sorted(pending.pop().iterdir()):
            if is_reparse(node):
                raise ValueError(f'Links are not permitted in a Windows package: {node}')
            relative = node.relative_to(source).as_posix()
            parts = register_path(relative, seen)
            if node.is_dir():
                pending.append(node)
                continue
            target = destination.joinpath(*parts)
            total += node.stat().st_size
            if total > MAX_BYTES:
                raise ValueError('The package exceeds its uncompressed size limit.')
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(node, target)


def stage_zip(source, destination):
    if not source.is_file() or is_reparse(source):
        raise ValueError(f'Package ZIP is missing or is a link: {source}')
    seen = set()
    total = 0
    with zipfile.ZipFile(source) as archive:
        if len(archive.infolist()) > MAX_FILES:
            raise ValueError('The ZIP contains too many files or directories.')
        for info in archive.infolist():
            parts = checked_parts(info.filename.removesuffix('/'))
            if parts[0] != 'Polymath' or stat.S_ISLNK(info.external_attr >> 16):
                raise ValueError(f'Unsafe file in the Polymath ZIP: {info.filename}')
            if info.is_dir():
                continue
            target = destination.joinpath(*register_path('/'.join(parts[1:]), seen))
            total += info.file_size
            if total > MAX_BYTES:
                raise ValueError('The ZIP exceeds its uncompressed size limit.')
            target.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(info) as data, target.open('xb') as output:
                shutil.copyfileobj(data, output)


def inspect_pe(path):
    with path.open('rb') as stream:
        dos = stream.read(64)
        if len(dos) != 64 or dos[:2] != b'MZ':
            raise ValueError(f'Invalid Windows executable: {path.name}')
        offset = struct.unpack_from('<I', dos, 60)[0]
        if not 64 <= offset <= path.stat().st_size - 24:
            raise ValueError(f'Invalid PE offset: {path.name}')
        stream.seek(offset)
        pe = stream.read(24)
        if pe[:4] != b'PE\0\0':
            raise ValueError(f'Invalid PE signature: {path.name}')
        machine, optional_size, characteristics = struct.unpack_from('<H14xHH', pe, 4)
        if not characteristics & 2 or characteristics & 0x2000:
            raise ValueError(f'PE file is not an executable: {path.name}')
        optional = stream.read(optional_size)
        magic = struct.unpack_from('<H', optional)[0]
        directory_offset = {0x10b: 96, 0x20b: 112}.get(magic)
        if directory_offset is None or len(optional) < directory_offset:
            raise ValueError(f'Invalid PE optional header: {path.name}')
        count = struct.unpack_from('<I', optional, directory_offset - 4)[0]
        signed = count > 4 and len(optional) >= directory_offset + 40 and bool(
            struct.unpack_from('<II', optional, directory_offset + 32)[1]
        )
    return machine, magic, signed


def verify_payload(root):
    files = {}
    for path in sorted(root.rglob('*')):
        if path.is_file():
            name = path.relative_to(root).as_posix().casefold()
            files[name] = {'bytes': path.stat().st_size, 'sha256': digest(path)}
    for name in ('polymath.exe', 'windows-runtime.json', 'dll-imports.txt',
                 'licenses/polymath/license-mit', 'licenses/polymath/license-apache'):
        if not files.get(name, {}).get('bytes'):
            raise ValueError(f'Missing or empty package entry: {name}')
    if inspect_pe(root / 'Polymath.exe')[:2] != (0x8664, 0x20b):
        raise ValueError('Polymath.exe must be a native x64 Windows executable.')
    runtime = json.loads((root / 'WINDOWS-RUNTIME.json').read_text(encoding='utf-8-sig'))
    if not isinstance(runtime, dict) or runtime.get('schema') != 1 or not isinstance(runtime.get('files'), list):
        raise ValueError('Unexpected WINDOWS-RUNTIME.json format.')
    if runtime.get('packageComplete') is not True:
        raise ValueError('WINDOWS-RUNTIME.json must describe the final Windows package.')
    if runtime.get('coreOnly') is not False:
        raise ValueError('A core-only runtime package cannot be used for the installer.')
    unavailable = runtime.get('unavailableComponents')
    if (not isinstance(unavailable, list)
        or any(not isinstance(name, str) or name not in UNAVAILABLE_WINDOWS | {'local-ai'} for name in unavailable)
        or len(set(unavailable)) != len(unavailable)
        or not UNAVAILABLE_WINDOWS <= set(unavailable)):
        raise ValueError('Invalid Windows unavailable-components declaration.')
    inventory = set()
    for item in runtime['files']:
        if (not isinstance(item, dict) or not isinstance(item.get('path'), str)
            or not isinstance(item.get('sha256'), str) or type(item.get('bytes')) is not int):
            raise ValueError('Malformed Windows runtime inventory entry.')
        name = '/'.join(checked_parts(item['path'])).casefold()
        expected = {'bytes': item['bytes'], 'sha256': item['sha256'].lower()}
        if name == 'windows-runtime.json' or name in inventory or files.get(name) != expected:
            raise ValueError(f'Windows runtime inventory mismatch: {item["path"]}')
        inventory.add(name)
    unrecorded = set(files) - inventory - {'windows-runtime.json'}
    if unrecorded:
        raise ValueError(f'Windows runtime inventory is missing package file: {min(unrecorded)}')
    imports = (root / 'DLL-IMPORTS.txt').read_text(encoding='utf-8-sig')
    importers = {line.partition(':')[0].strip().casefold() for line in imports.splitlines() if ':' in line}
    if 'polymath.exe' not in importers:
        raise ValueError('DLL-IMPORTS.txt is missing the Polymath.exe import record.')
    if any('polymathwindowsclipboard' in name for name in files):
        raise ValueError('Windows packages use the system clipboard and must omit PolymathWindowsClipboard.')
    for name in files:
        root_item = '/' not in name
        is_config = name.endswith('.config') and name.removesuffix('.config') in HELPERS
        is_import = root_item and name.endswith('.dll') and name in importers
        if name in ROOT_FILES or name.startswith('licenses/') or is_config or is_import:
            continue
        runtime_location = name in HELPERS or name.startswith(('models/', 'speech/', 'latex/', 'ai/'))
        if not runtime_location:
            raise ValueError(f'Unexpected or unverified package file: {name}')
    features = feature_status({name for name in inventory if files[name]['bytes'] > 0})
    if any(value != 'included' for name, value in features.items() if name != 'ai'):
        raise ValueError('The package lacks a verified narration, dictation, OCR or LaTeX component.')
    if (features['ai'] == 'unavailable') != ('local-ai' in unavailable):
        raise ValueError('Local AI files do not match the runtime availability declaration.')
    features.update(neural_voices='unavailable', audiobook='unavailable')
    return files, features, runtime


def feature_status(inventory):
    required = {
        'global_actions': {'polymathwindowsactions.exe', 'polymathwindowsspeech.exe'},
        'read_aloud': {'polymathwindowsspeech.exe'},
        'dictation': {'polymathwindowsspeech.exe', 'speech/whisper-cli.exe', 'speech/models/ggml-small-q5_1.bin'},
        'global_dictation': {'polymathwindowsdictation.exe', 'polymathwindowsspeech.exe', 'speech/whisper-cli.exe', 'speech/models/ggml-small-q5_1.bin'},
        'ocr': {'models/text-detection.onnx', 'models/text-recognition.onnx'},
        'latex': {'polymathwindowssandbox.exe', 'latex/tectonic.exe', 'latex/resources.zip'},
        'ai': {'polymathwindowsai.exe', 'ai/bin/llama-completion.exe', 'ai/models/qwen3-1.7b-q4_k_m.gguf'},
    }
    return {name: 'included' if paths <= inventory else 'unavailable' for name, paths in required.items()}


def bundle_build_number(plist, version):
    module = ast.parse(plist.read_text(encoding='utf-8'), filename=str(plist))
    manifests = [statement.value for statement in module.body
                 if isinstance(statement, ast.Assign)
                 and any(isinstance(target, ast.Name) and target.id == 'p' for target in statement.targets)]
    if len(manifests) != 1 or not isinstance(manifests[0], ast.Dict):
        raise ValueError('Expected one bundle manifest dictionary in packaging/plist.py.')
    metadata = {}
    for key, value in zip(manifests[0].keys, manifests[0].values):
        if isinstance(key, ast.Constant) and key.value in ('CFBundleShortVersionString', 'CFBundleVersion'):
            if key.value in metadata or not isinstance(value, ast.Constant) or not isinstance(value.value, str):
                raise ValueError(f'Expected one string literal for {key.value} in packaging/plist.py.')
            metadata[key.value] = value.value
    if metadata.get('CFBundleShortVersionString') != version:
        raise ValueError('CFBundleShortVersionString in packaging/plist.py must match Cargo.toml.')
    build_number = metadata.get('CFBundleVersion', '')
    if not re.fullmatch(r'[0-9]{1,5}', build_number) or int(build_number) > 65535:
        raise ValueError('CFBundleVersion in packaging/plist.py must be a whole number from 0 to 65535.')
    return int(build_number)


def build(package, input_type, output, checkout, compiler):
    with (checkout / 'Cargo.toml').open('rb') as cargo:
        version = tomllib.load(cargo)['package']['version']
    if not re.fullmatch(r'\d+\.\d+\.\d+', version):
        raise ValueError(f'Unsupported Windows installer version: {version}')
    build_number = bundle_build_number(checkout / 'packaging/plist.py', version)
    output = output.resolve()
    if input_type == 'directory' and output.is_relative_to(package.resolve()):
        raise ValueError('Choose an installer output directory outside the package folder.')
    output.mkdir(parents=True, exist_ok=True)
    archive_hash = digest(package) if input_type == 'zip' and package.is_file() else None
    basename = f'Polymath-Setup-{version}-x64'
    with tempfile.TemporaryDirectory(prefix='.installer-stage-', dir=output) as temporary:
        stage = Path(temporary).resolve()
        if not stage.is_relative_to(output):
            raise ValueError('Installer staging is outside the requested output directory.')
        payload = stage / 'payload'
        if input_type == 'zip':
            stage_zip(package, payload)
            if digest(package) != archive_hash:
                raise ValueError('The input ZIP changed while staging the installer.')
        else:
            stage_directory(package, payload)
        files, features, runtime = verify_payload(payload)
        license_info = stage / 'SETUP-LICENSE.txt'
        texts = [(checkout / name).read_text(encoding='utf-8') for name in ('LICENSE-MIT', 'LICENSE-APACHE')]
        license_info.write_text('Polymath is licensed under either of the following licenses, at your option.\n\n'
                                + '\n\n'.join(texts), encoding='utf-8-sig')
        result = subprocess.run([
            str(compiler), '/Qp', f'/DAppVersion={version}', f'/DAppBuild={build_number}', f'/DPackageDirectory={payload}',
            f'/DOutputDirectory={stage}', f'/DSetupLicense={license_info}',
            str(checkout / 'packaging/Polymath.iss'),
        ])
        if result.returncode:
            raise SystemExit(result.returncode)
        installer = stage / (basename + '.exe')
        _, _, signed = inspect_pe(installer)
        if signed:
            raise ValueError('The unsigned installer pipeline unexpectedly produced a certificate table.')
        receipt = {
            'schema': 1, 'version': version, 'build_number': build_number, 'payload_architecture': 'x64',
            'authenticode': 'unsigned', 'package_input': input_type,
            'package_zip_sha256': archive_hash, 'package_files': len(files),
            'package_inventory_sha256': hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest(),
            'polymath_sha256': files['polymath.exe']['sha256'], 'core_only': runtime.get('coreOnly'),
            'features': features, 'unavailable_components': runtime.get('unavailableComponents', []),
            'installer': {'file': installer.name, 'bytes': installer.stat().st_size, 'sha256': digest(installer)},
        }
        staged_receipt = stage / (basename + '.json')
        staged_receipt.write_text(json.dumps(receipt, indent=2) + '\n', encoding='utf-8')
        os.replace(installer, output / installer.name)
        os.replace(staged_receipt, output / staged_receipt.name)
    print(f'Installer: {output / installer.name}')
    print(f'Receipt: {output / staged_receipt.name}')
    print(f'SHA256: {receipt["installer"]["sha256"]}')


package, input_type, output, checkout, compiler = sys.argv[1:]
try:
    build(Path(package), input_type, Path(output), Path(checkout), Path(compiler))
except (KeyError, ValueError, OSError, SyntaxError, struct.error, zipfile.BadZipFile) as error:
    raise SystemExit(str(error)) from error
'@ | & $python - $package $inputType $OutputDirectory $root $compiler 2>&1 | ForEach-Object { $_.ToString() }
    $nativeCode = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $previous
}
if ($nativeCode -ne 0) { exit $nativeCode }
