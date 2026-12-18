#!/usr/bin/env python3
"""Select, reconstruct and verify the accepted source bundle before dispatching builds.

This helper never activates a bundle. No active selector means no active delivery.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HOST = Path(__file__).resolve().parents[1]
REPOSITORIES = {'polymath', 'reader', 'writer', 'sheets', 'slides', 'lightcraft',
                'voicebox', 'speech-engine', 'framework/craft-libs', 'framework/egui',
                'framework/craft-i18n', 'framework/winit'}


def exporter(host):
    spec = importlib.util.spec_from_file_location('source_exporter', host / 'packaging/export-upstream-stage.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def selection(host, source):
    selector = host / 'upstream/active.json'
    if not selector.is_file() or selector.is_symlink():
        raise ValueError('No accepted upstream/active.json. Activate only after acceptance, or explicitly use bootstrap --legacy.')
    active = json.loads(selector.read_text())
    if active.get('schema') != 1 or not re.fullmatch(r'[0-9a-f]{64}', active.get('manifest_sha256', '')):
        raise ValueError('Invalid active source selector')
    bundle = source.inside(host, active['bundle'])
    if bundle.is_symlink() or not bundle.resolve().is_relative_to(host.resolve()):
        raise ValueError('Active bundle must be a relative directory within the delivery host')
    if source.digest((bundle / 'manifest.json').read_bytes()) != active['manifest_sha256']:
        raise ValueError('Active manifest SHA-256 does not match the accepted selector')
    manifest = source.load_bundle(bundle)
    repos = manifest['repositories']
    paths = [r['path'] for r in repos]
    if len(paths) != len(REPOSITORIES) or set(paths) != REPOSITORIES:
        raise ValueError('Active snapshot must include the host and all 11 frozen engine/framework targets')
    for repo in repos:
        source.relative(repo['path'])
        if repo['object_location'] != repo['path'] or not re.fullmatch(r'[0-9a-f]{40}', repo['revision']):
            raise ValueError(f'Invalid exact object location or revision: {repo["path"]}')
        source.safe_https_url(repo['url'])
    return bundle.resolve(), manifest, active['manifest_sha256']


def workspace_path(host, explicit=None):
    value = explicit or os.environ.get('POLYMATH_SOURCE_WORKSPACE')
    # Never choose old siblings implicitly. Reuse of a source stage is explicit.
    return Path(value).expanduser().resolve() if value else host.parent / 'polymath-current'


def check_workspace(workspace, manifest, source):
    if not workspace.is_dir() or workspace.is_symlink():
        raise ValueError(f'Missing or symlinked source workspace: {workspace}')
    for repo in manifest['repositories']:
        path = source.inside(workspace, repo['path'])
        if path.is_symlink() or not path.is_dir():
            raise ValueError(f'Missing or symlinked source repository: {repo["path"]}')
        actual = {name: (mode, source.blob_oid(data)) for name, (data, mode) in source.scan(path).items()}
        if len(actual) != repo['source_files'] or source.inventory_sha(actual) != repo['source_inventory_sha256']:
            raise ValueError(f'Source inventory or executable/symlink mode drift: {repo["path"]}')
    if (workspace / 'polymath/upstream/active.json').exists():
        raise ValueError('Reconstructed host must not contain an active selector: recursive dispatch refused')


def object_paths(host, manifest, manifest_sha, source, objects_root=None, winit_objects=None, *, fetch=False):
    supplied = objects_root or os.environ.get('POLYMATH_SOURCE_OBJECTS')
    root = Path(supplied).expanduser().resolve() if supplied else host / 'artifacts/source-objects' / manifest_sha
    winit_value = winit_objects or os.environ.get('POLYMATH_SOURCE_WINIT_OBJECTS')
    winit = Path(winit_value).expanduser().resolve() if winit_value else root / 'framework/winit'
    env = {key: value for key, value in os.environ.items() if not key.startswith('GIT_')}
    # Restrict transport for fresh object stores; no URL rewrites or credentials are configured.
    env['GIT_TERMINAL_PROMPT'] = '0'
    for repo in manifest['repositories']:
        path = winit if repo['path'] == 'framework/winit' else root / repo['object_location']
        try:
            actual = source.run('git', 'rev-parse', '--verify', repo['revision'] + '^{commit}', cwd=path, env=env).decode().strip()
        except (OSError, subprocess.CalledProcessError):
            if supplied or (repo['path'] == 'framework/winit' and winit_value) or not fetch:
                raise ValueError(f'Missing exact offline objects: {repo["path"]} {repo["revision"]} in {path}') from None
            if path.exists():
                if not (path / 'HEAD').is_file() or not (path / 'objects').is_dir():
                    raise ValueError(f'Refusing non-bare object-cache path: {path}')
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                source.run('git', 'init', '--bare', '--quiet', str(path), env=env)
            url = source.safe_https_url(repo['url'])
            source.run('git', '-c', 'protocol.allow=never', '-c', 'protocol.https.allow=always',
                       'fetch', '--no-tags', '--depth=1', '--', url, repo['revision'], cwd=path, env=env)
            actual = source.run('git', 'rev-parse', '--verify', repo['revision'] + '^{commit}', cwd=path, env=env).decode().strip()
        if actual != repo['revision']:
            raise ValueError(f'Fetched object is not the exact target: {repo["path"]}')
    return root, winit


def prepare(host, workspace=None, objects_root=None, winit_objects=None, *, verify_only=False, reuse=False):
    source = exporter(host)
    bundle, manifest, sha = selection(host, source)
    workspace = workspace_path(host, workspace)
    if workspace.exists() or workspace.is_symlink():
        if not (verify_only or reuse):
            raise ValueError(f'Refusing existing workspace: {workspace}; use --verify-only to verify it')
        check_workspace(workspace, manifest, source)
    elif verify_only:
        raise ValueError(f'Verification requires an existing workspace: {workspace}')
    objects, winit = object_paths(host, manifest, sha, source, objects_root, winit_objects, fetch=not verify_only)
    source.verify(bundle, objects, winit, destination=None if workspace.exists() else workspace)
    check_workspace(workspace, manifest, source)
    return workspace, bundle, objects, winit, sha


def bootstrap(host, workspace=None, objects_root=None, winit_objects=None, verify_only=False):
    workspace, *_ = prepare(host, workspace, objects_root, winit_objects, verify_only=verify_only)
    print(f'{"Verified" if verify_only else "Prepared"} complete active source workspace: {workspace}')


def dispatch(host, arguments, workspace=None, objects_root=None, winit_objects=None):
    if os.environ.get('POLYMATH_ACTIVE_DISPATCH'):
        raise ValueError('Recursive active-source dispatch refused')
    workspace, bundle, objects, winit, sha = prepare(host, workspace, objects_root, winit_objects, reuse=True)
    env = os.environ.copy()
    env.update(POLYMATH_ACTIVE_DISPATCH=sha, POLYMATH_SOURCE_WORKSPACE=str(workspace),
               POLYMATH_SOURCE_SNAPSHOT=str(bundle), POLYMATH_SOURCE_OBJECTS=str(objects),
               POLYMATH_SOURCE_WINIT_OBJECTS=str(winit), CRAFT_I18N_DIR=str(workspace / 'framework/craft-i18n'),
               CARGO_BUILD_JOBS='1')
    # Explicit runtime inputs keep their caller-relative meaning when the build moves
    # into the reconstructed host. Never infer private/model inputs or an old Voicebox.
    for key in ('POLYMATH_RUNTIME_ROOT', 'POLYMATH_SPEECH_ROOT', 'POLYMATH_SPEECH_CLI',
                'POLYMATH_SPEECH_MODEL', 'POLYMATH_OCR_MODELS', 'POLYMATH_VOICEBOX_BINARY',
                'POLYMATH_VOICEBOX_LICENSES', 'POLYMATH_POCKET_BINARY', 'POLYMATH_TECTONIC_RUNTIME',
                'POLYMATH_BINARY', 'POLYMATH_BUNDLE_PATH', 'POLYMATH_APP_BUNDLE'):
        if env.get(key):
            path = Path(env[key]).expanduser()
            env[key] = os.path.abspath(path if path.is_absolute() else host / path)
    # Resolve cache against the delivery checkout, not the relocated candidate's historical config.
    env['CARGO_TARGET_DIR'] = subprocess.check_output([sys.executable, str(host / 'packaging/build-path.py')], cwd=host, env=env, text=True).strip()
    command = ['bash', str(workspace / 'polymath/packaging/verify.sh'), *arguments]
    print(f'Verified active source {sha}; dispatching to {workspace / "polymath"}', flush=True)
    return subprocess.run(command, cwd=workspace / 'polymath', env=env).returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['bootstrap', 'verify', 'dispatch'])
    parser.add_argument('--workspace', type=Path)
    parser.add_argument('--objects-root', type=Path)
    parser.add_argument('--winit-objects', type=Path)
    args, remaining = parser.parse_known_args()
    if remaining[:1] == ['--']:
        remaining = remaining[1:]
    if args.command != 'dispatch' and remaining:
        parser.error('Unexpected arguments: ' + ' '.join(remaining))
    if args.command == 'dispatch':
        return dispatch(HOST, remaining, args.workspace, args.objects_root, args.winit_objects)
    bootstrap(HOST, args.workspace, args.objects_root, args.winit_objects, args.command == 'verify')
    return 0


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.stderr.decode(errors='replace') if error.stderr else str(error)) from error
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(str(error)) from error
