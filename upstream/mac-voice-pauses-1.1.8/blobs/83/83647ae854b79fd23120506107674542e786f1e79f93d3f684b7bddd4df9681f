#!/usr/bin/env python3
"""Bind a built binary and a signed bundle to the verified source snapshot.

Receipts are integrity records, not signatures or independent proof of compilation.
Run record immediately after the successful Cargo build in the verified workspace.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

HOST = Path(__file__).resolve().parents[1]


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def load_exporter(host):
    spec = importlib.util.spec_from_file_location('source_exporter', host / 'packaging/export-upstream-stage.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def snapshot(host):
    if (host / 'upstream/active.json').exists() or (host / 'upstream/active.json').is_symlink():
        raise ValueError('This delivery checkout selects active sources. Run ./packaging/verify.sh release instead of packaging old sibling sources.')
    bundle = os.environ.get('POLYMATH_SOURCE_SNAPSHOT')
    if not bundle:
        try:
            own = subprocess.check_output(['git', 'rev-parse', '--show-toplevel'], cwd=host, stderr=subprocess.DEVNULL, text=True).strip()
        except subprocess.CalledProcessError:
            own = ''
        if not own or Path(own).resolve() != host.resolve():
            raise ValueError('Reconstructed or nested source packaging requires POLYMATH_SOURCE_SNAPSHOT and its exact object roots. Use the active-source workflow.')
        return None
    bundle = Path(bundle).expanduser().resolve()
    objects = os.environ.get('POLYMATH_SOURCE_OBJECTS')
    if not objects:
        raise ValueError('Snapshot provenance requires POLYMATH_SOURCE_OBJECTS')
    spec = importlib.util.spec_from_file_location('verify_source', host / 'packaging/verify-source.py')
    gate = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gate)
    exporter = load_exporter(host)
    winit = os.environ.get('POLYMATH_SOURCE_WINIT_OBJECTS')
    gate.snapshot(host, bundle, Path(objects).expanduser().resolve(), Path(winit).expanduser().resolve() if winit else None, exporter)
    manifest = exporter.load_bundle(bundle)
    return {
        'snapshot_manifest_sha256': sha(bundle / 'manifest.json'),
        'cargo_package_version': tomllib.loads((host / 'Cargo.toml').read_text())['package']['version'],
        'source_inventories': [
            {'path': repo['path'], 'revision': repo['revision'], 'result_tree': repo['result_tree'],
             'source_inventory_sha256': repo['source_inventory_sha256']}
            for repo in manifest['repositories']
        ],
    }


def receipt_path(binary):
    return binary.with_name(binary.name + '.source.json')


def atomic_json(path, value):
    if path.is_symlink():
        raise ValueError(f'Refusing symlinked provenance receipt: {path}')
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode='w', dir=path.parent, prefix='.' + path.name + '.', delete=False) as stream:
        temporary = Path(stream.name)
        try:
            json.dump(value, stream, indent=2, sort_keys=True)
            stream.write('\n')
            stream.flush()
            os.fsync(stream.fileno())
        except BaseException:
            temporary.unlink(missing_ok=True)
            raise
    try:
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def binary_data(binary):
    if binary.is_symlink() or not binary.is_file():
        raise ValueError(f'Expected regular built binary: {binary}')
    return {'binary_sha256': sha(binary), 'binary_bytes': binary.stat().st_size}


def record(host, binary):
    source = snapshot(host)
    if source is None:
        # Historical own-Git builds keep their existing workflow; never mint a snapshot claim.
        print('No source snapshot selected; no snapshot provenance receipt written.')
        return
    data = {'schema': 1, 'kind': 'polymath-source-binary', **source, **binary_data(binary)}
    atomic_json(receipt_path(binary), data)
    print(f'Recorded verified snapshot/binary integrity: {receipt_path(binary)}')


def verified_binary(host, binary):
    source = snapshot(host)
    if source is None:
        return None
    receipt = receipt_path(binary)
    if receipt.is_symlink():
        raise ValueError('Symlinked binary receipt refused')
    data = json.loads(receipt.read_text())
    expected = {'schema': 1, 'kind': 'polymath-source-binary', **source, **binary_data(binary)}
    if data != expected:
        raise ValueError('Binary provenance is stale or belongs to another source snapshot. Rebuild, then record immediately after successful Cargo completion.')
    return data


def include(host, binary, app):
    data = verified_binary(host, binary)
    if data is not None:
        atomic_json(app / 'Contents/Resources/Polymath-source.json', data)


def seal(host, binary, app):
    data = verified_binary(host, binary)
    if data is None:
        return
    embedded = json.loads((app / 'Contents/Resources/Polymath-source.json').read_text())
    if embedded != data:
        raise ValueError('Signed application source provenance differs from its verified input binary')
    # Signing can change Mach-O bytes. Keep the signed executable digest outside the
    # sealed app, linked to the source receipt already covered by the app signature.
    sealed = {'schema': 1, 'kind': 'polymath-signed-source', 'source': data,
              'signed_executable_sha256': sha(app / 'Contents/MacOS/Polymath')}
    atomic_json(app.with_name(app.name + '.source.json'), sealed)


def verify_app(host, app):
    source = snapshot(host)
    if source is None:
        return
    embedded = json.loads((app / 'Contents/Resources/Polymath-source.json').read_text())
    sealed_path = app.with_name(app.name + '.source.json')
    if sealed_path.is_symlink():
        raise ValueError('Symlinked application receipt refused')
    sealed = json.loads(sealed_path.read_text())
    if (embedded.get('schema') != 1 or embedded.get('kind') != 'polymath-source-binary'
            or any(embedded.get(key) != value for key, value in source.items())
            or sealed != {'schema': 1, 'kind': 'polymath-signed-source', 'source': embedded,
                          'signed_executable_sha256': sha(app / 'Contents/MacOS/Polymath')}):
        raise ValueError('Application provenance is stale or differs from the accepted source snapshot')
    print('Verified signed application/source integrity receipt.')



def seal_dmg(host, app, dmg):
    if snapshot(host) is None:
        return
    verify_app(host, app)
    application = json.loads(app.with_name(app.name + '.source.json').read_text())
    atomic_json(dmg.with_name(dmg.name + '.source.json'),
                {'schema': 1, 'kind': 'polymath-installer-source', 'application': application,
                 'dmg_sha256': sha(dmg), 'dmg_bytes': dmg.stat().st_size})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['guard', 'record', 'verify', 'include', 'seal', 'verify-app', 'seal-dmg'])
    parser.add_argument('--binary', type=Path)
    parser.add_argument('--app', type=Path)
    parser.add_argument('--dmg', type=Path)
    args = parser.parse_args()
    if args.command in ('record', 'verify', 'include', 'seal') and args.binary is None:
        parser.error('--binary is required')
    if args.command in ('include', 'seal', 'verify-app', 'seal-dmg') and args.app is None:
        parser.error('--app is required')
    if args.command == 'seal-dmg' and args.dmg is None:
        parser.error('--dmg is required')
    if args.command == 'guard':
        snapshot(HOST)
    elif args.command == 'record':
        record(HOST, args.binary)
    elif args.command == 'verify':
        verified_binary(HOST, args.binary)
    elif args.command == 'include':
        include(HOST, args.binary, args.app)
    elif args.command == 'seal':
        seal(HOST, args.binary, args.app)
    elif args.command == 'verify-app':
        verify_app(HOST, args.app)
    else:
        seal_dmg(HOST, args.app, args.dmg)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(str(error)) from error
