#!/usr/bin/env python3
"""Explicitly provision or verify the pinned offline Windows text model."""

import argparse
import base64
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import stat
import subprocess
import tempfile
import urllib.request
import zipfile


ROOT = Path(__file__).resolve().parents[1]
DEFAULT = ROOT / '.toolchains/windows-ai'
LLAMA_COMMIT = 'a274a3948fa5c917d54a3f28fe8af74bca513688'
QWEN_REVISION = '70d244cc86ccca08cf5af4e1e306ecf908b1ad5e'
MODEL_REVISION = 'daeb8e2d528a760970442092f6bf1e55c3b659eb'
MODEL_NAME = 'Qwen3-1.7B-Q4_K_M.gguf'
MODEL_URL = f'https://huggingface.co/ggml-org/Qwen3-1.7B-GGUF/resolve/{MODEL_REVISION}/{MODEL_NAME}'
ARCHIVE_URL = 'https://github.com/ggml-org/llama.cpp/releases/download/b12992/llama-b12992-bin-win-cpu-x64.zip'


@dataclass(frozen=True)
class Asset:
    url: str
    size: int
    sha256: str


ARCHIVE = Asset(ARCHIVE_URL, 25_599_639, 'e190171986f3e623706d8b0dd50f1c77941cab9bf6ce8d9706bdfeb7d66db454')
MODEL = Asset(MODEL_URL, 1_282_439_264, 'd2387ca2dbfee2ffabce7120d3770dadca0b293052bc2f0e138fdc940d9bc7b5')
LLAMA_LICENSE = Asset(
    f'https://raw.githubusercontent.com/ggml-org/llama.cpp/{LLAMA_COMMIT}/LICENSE',
    1_078, '94f29bbed6a22c35b992c5c6ebf0e7c92f13b836b90f36f461c9cf2f0f1d010d',
)
QWEN_LICENSE = Asset(
    f'https://huggingface.co/Qwen/Qwen3-1.7B/resolve/{QWEN_REVISION}/LICENSE',
    11_343, '832dd9e00a68dd83b3c3fb9f5588dad7dcf337a0db50f7d9483f310cd292e92e',
)
ATTRIBUTION = f'''Polymath uses llama.cpp b12992 (commit {LLAMA_COMMIT}) under the MIT License.
Runtime archive: {ARCHIVE_URL}

Qwen3-1.7B is copyright Qwen's contributors and licensed under Apache-2.0.
Original: https://huggingface.co/Qwen/Qwen3-1.7B/tree/{QWEN_REVISION}
This model uses the ggml-org Q4_K_M quantization, distributed unmodified.
Model: {MODEL_URL}
'''.encode('utf-8')


def matches(path: Path, size: int, digest: str) -> bool:
    if path.is_symlink() or not path.is_file() or path.stat().st_size != size:
        return False
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest() == digest


def curl(destination: Path, url: str, size: int, *, accept: str | None = None) -> None:
    args = [
        'curl.exe', '--fail', '--location', '--silent', '--show-error', '--proto', '=https',
        '--proto-redir', '=https', '--connect-timeout', '20', '--max-time', '600',
        '--max-filesize', str(size), '--output', str(destination),
    ]
    if accept:
        args += ['--header', f'Accept: {accept}']
    subprocess.run([*args, url], check=True, timeout=605)


def license_from_github(destination: Path) -> None:
    url = f'https://api.github.com/repos/ggml-org/llama.cpp/contents/LICENSE?ref={LLAMA_COMMIT}'
    request = urllib.request.Request(url, headers={'User-Agent': 'Polymath-build'})
    with urllib.request.urlopen(request, timeout=20) as response:
        payload = json.loads(response.read(16 * 1024 + 1))
    destination.write_bytes(base64.b64decode(payload['content']))


def verify_or_fetch(target: Path, asset: Asset, verify_only: bool) -> None:
    if matches(target, asset.size, asset.sha256):
        return
    if verify_only:
        raise ValueError(f'Missing or invalid AI asset: {target}')
    target.parent.mkdir(parents=True, exist_ok=True)
    print(f'Fetching {target.name} ({asset.size:,} bytes)', flush=True)
    with tempfile.TemporaryDirectory(prefix='.ai-download-', dir=target.parent) as folder:
        staged = Path(folder) / target.name
        try:
            curl(staged, asset.url, asset.size)
            if not matches(staged, asset.size, asset.sha256):
                raise ValueError('The publisher asset did not match its SHA-256 pin.')
        except (ValueError, subprocess.SubprocessError):
            if asset == ARCHIVE:
                curl(staged, 'https://api.github.com/repos/ggml-org/llama.cpp/releases/assets/833048438?polymath=b12992',
                     asset.size, accept='application/octet-stream')
            elif asset == MODEL:
                curl(staged, f'{asset.url}?download=true', asset.size)
            elif asset == LLAMA_LICENSE:
                license_from_github(staged)
            else:
                raise
        if not matches(staged, asset.size, asset.sha256):
            raise ValueError(f'SHA-256 mismatch for {target.name}; expected {asset.sha256}')
        os.replace(staged, target)


def archive_files(archive: zipfile.ZipFile) -> dict[Path, zipfile.ZipInfo]:
    entries = {}
    seen = set()
    total = 0
    for item in archive.infolist():
        posix = PurePosixPath(item.filename)
        if item.is_dir():
            continue
        if posix.is_absolute() or '..' in posix.parts or '\\' in item.filename or ':' in item.filename:
            raise ValueError(f'Unsafe runtime archive member: {item.filename}')
        if stat.S_ISLNK(item.external_attr >> 16):
            raise ValueError(f'Symlink in runtime archive: {item.filename}')
        name = posix.name.lower()
        if name == 'llama-completion.exe' or name.endswith('.dll'):
            target = Path('bin') / posix.name
        elif name.startswith(('license', 'notice', 'copying')):
            target = Path('licenses') / f'llama-b12992-{posix.name}'
        else:
            continue
        if posix.name.rstrip(' .') != posix.name or any(character in posix.name for character in '<>"|?*'):
            raise ValueError(f'Invalid Windows runtime filename: {posix.name}')
        identity = target.as_posix().casefold()
        total += item.file_size
        if identity in seen or total > 256 * 1024**2:
            raise ValueError('The pinned archive has duplicate or oversized runtime entries.')
        seen.add(identity)
        entries[target] = item
    if Path('bin/llama-completion.exe') not in entries or not any(path.suffix == '.dll' for path in entries):
        raise ValueError('The pinned archive lacks the local completion executable or its DLLs.')
    return entries


def install_archive(archive_path: Path, directory: Path, verify_only: bool) -> dict:
    inventory = {}
    with zipfile.ZipFile(archive_path) as archive:
        for relative, item in archive_files(archive).items():
            with archive.open(item) as entry:
                digest = hashlib.file_digest(entry, 'sha256').hexdigest()
            inventory[relative.as_posix()] = {'bytes': item.file_size, 'sha256': digest}
            target = directory / relative
            if matches(target, item.file_size, digest):
                continue
            if verify_only:
                raise ValueError(f'Missing or invalid extracted AI asset: {target}')
            target.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(prefix='.ai-extract-', dir=target.parent) as folder:
                staged = Path(folder) / target.name
                with archive.open(item) as entry, staged.open('xb') as output:
                    shutil.copyfileobj(entry, output)
                if not matches(staged, item.file_size, digest):
                    raise ValueError(f'Runtime extraction failed: {target.name}')
                os.replace(staged, target)
    return inventory


def publish_bytes(target: Path, content: bytes, verify_only: bool) -> None:
    digest = hashlib.sha256(content).hexdigest()
    if matches(target, len(content), digest):
        return
    if verify_only:
        raise ValueError(f'Missing or invalid AI cache record: {target}')
    with tempfile.TemporaryDirectory(prefix='.ai-record-', dir=target.parent) as folder:
        staged = Path(folder) / target.name
        staged.write_bytes(content)
        os.replace(staged, target)


def provision(directory: Path, verify_only: bool) -> None:
    archive = directory.with_name(f'{directory.name}-downloads') / 'runtime.zip'
    verify_or_fetch(archive, ARCHIVE, verify_only)
    inventory = install_archive(archive, directory, verify_only)
    for relative, asset in {
        f'models/{MODEL_NAME}': MODEL,
        'licenses/llama-MIT.txt': LLAMA_LICENSE,
        'licenses/Qwen-Apache-2.0.txt': QWEN_LICENSE,
    }.items():
        verify_or_fetch(directory / relative, asset, verify_only)
        inventory[relative] = {'bytes': asset.size, 'sha256': asset.sha256}
    notice = 'licenses/ATTRIBUTION.txt'
    publish_bytes(directory / notice, ATTRIBUTION, verify_only)
    inventory[notice] = {'bytes': len(ATTRIBUTION), 'sha256': hashlib.sha256(ATTRIBUTION).hexdigest()}
    for subdirectory in ('bin', 'models', 'licenses'):
        for path in (directory / subdirectory).rglob('*'):
            if path.is_symlink() or (not path.is_dir() and path.relative_to(directory).as_posix() not in inventory):
                raise ValueError(f'Unexpected file in the AI package cache: {path}')
    manifest = {
        'runtime': {'tag': 'b12992', 'commit': LLAMA_COMMIT, 'archive_sha256': ARCHIVE.sha256},
        'model': {'revision': MODEL_REVISION, 'filename': MODEL_NAME, 'license': 'Apache-2.0'},
        'files': inventory,
    }
    publish_bytes(directory / 'manifest.json', (json.dumps(manifest, indent=2, sort_keys=True) + '\n').encode(), verify_only)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory', type=Path, default=DEFAULT)
    parser.add_argument('--verify-only', action='store_true', help='verify the existing cache without network access')
    args = parser.parse_args()
    directory = args.directory.resolve()
    try:
        provision(directory, args.verify_only)
    except (ValueError, OSError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        raise SystemExit(str(error)) from error
    print(f'Windows AI runtime and model verified: {directory}')


if __name__ == '__main__':
    main()
