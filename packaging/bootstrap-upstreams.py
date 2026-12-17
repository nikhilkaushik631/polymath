#!/usr/bin/env python3
"""Reconstruct pinned sibling sources; never overwrite an existing checkout."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import tempfile

WINDOWS = os.name == 'nt'


def run(*args: str, cwd: Path | None = None, env: dict | None = None, data: bytes | None = None) -> bytes:
    return subprocess.run(args, cwd=cwd, env=env, input=data, check=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def relative(value: str) -> Path:
    p = PurePosixPath(value)
    if p.is_absolute() or not p.parts or any(x in ('..', '.') for x in p.parts):
        raise ValueError(f'Unsafe relative path: {value!r}')
    return Path(*p.parts)


def checked(root: Path, value: str) -> Path:
    path = root / relative(value)
    if path.is_symlink() or not path.resolve().is_relative_to(root.resolve()):
        raise ValueError(f'Unsafe source path: {value!r}')
    return path


def validate_bundle(bundle: Path, repo: dict) -> None:
    patch = repo.get('patch')
    if patch and digest(checked(bundle, patch['path'])) != patch['sha256']:
        raise ValueError(f"Patch checksum mismatch: {repo['path']}")
    for entry in repo['overlay']:
        if digest(checked(bundle, entry['source'])) != entry['sha256']:
            raise ValueError(f"Overlay checksum mismatch: {entry['source']}")
    for entry in repo['changes']:
        relative(entry['path'])


def index_modes(work: Path, env: dict | None = None) -> dict[str, str]:
    modes = {}
    records = run('git', 'ls-files', '--stage', '-z', cwd=work, env=env)
    for record in records.split(b'\0'):
        if record:
            metadata, path = record.split(b'\t', 1)
            mode, _, stage = metadata.decode().split()
            if stage == '0':
                modes[path.decode()] = mode
    return modes


def verify_source(source: Path, repo: dict, modes: dict[str, str] | None = None) -> None:
    """Check changed build inputs without inspecting ignored models or user data."""
    for entry in repo['changes']:
        path = checked(source, entry['path'])
        if entry['state'] == 'deleted':
            if path.exists():
                raise ValueError(f"Expected deletion missing: {repo['path']}/{entry['path']}")
        else:
            if not path.is_file() or digest(path) != entry['sha256']:
                raise ValueError(f"Source drift: {repo['path']}/{entry['path']}")
            if modes is None:
                mode = '100755' if path.stat().st_mode & 0o111 else '100644'
            else:
                mode = modes.get(entry['path'])
            if mode != entry['mode']:
                raise ValueError(f"Source mode drift: {repo['path']}/{entry['path']}")


def stage_overlay(bundle: Path, repo: dict, work: Path, env: dict | None = None) -> None:
    for entry in repo['overlay']:
        content = checked(bundle, entry['source']).read_bytes()
        oid = run('git', 'hash-object', '-w', '--stdin', cwd=work, env=env, data=content).decode().strip()
        run('git', 'update-index', '--add', '--cacheinfo', entry['mode'], oid,
            entry['path'], cwd=work, env=env)


def verify_patch(bundle: Path, repo: dict, object_source: Path, *, source: Path | None = None) -> str:
    """Apply against pinned local objects in an isolated index/object store (no checkout)."""
    objects = run('git', 'rev-parse', '--path-format=absolute', '--git-path', 'objects', cwd=object_source).decode().strip()
    with tempfile.TemporaryDirectory(prefix='polymath-upstream-verify-') as tmp:
        work = Path(tmp)
        run('git', 'init', '--quiet', str(work))
        env = os.environ.copy()
        for key in ('GIT_INDEX_FILE', 'GIT_DIR', 'GIT_WORK_TREE', 'GIT_OBJECT_DIRECTORY'):
            env.pop(key, None)
        env['GIT_ALTERNATE_OBJECT_DIRECTORIES'] = objects
        run('git', 'read-tree', repo['revision'], cwd=work, env=env)
        if repo.get('patch'):
            patch = str(checked(bundle, repo['patch']['path']))
            run('git', 'apply', '--cached', '--check', '--binary', patch, cwd=work, env=env)
            run('git', 'apply', '--cached', '--binary', patch, cwd=work, env=env)
        stage_overlay(bundle, repo, work, env)
        tree = run('git', 'write-tree', cwd=work, env=env).decode().strip()
        if tree != repo['result_tree']:
            raise ValueError(f"Reconstructed tree mismatch: {repo['path']}")
        if source is not None:
            # Windows does not store Git's executable bit in working files. The
            # real index was reset to HEAD to leave the integration edits unstaged.
            verify_source(source, repo, index_modes(work, env) if WINDOWS else None)
        return tree


def create_checkout(bundle: Path, repo: dict, root: Path) -> None:
    destination = checked(root, repo['path'])
    if destination.exists():
        raise ValueError(f'Refusing existing path: {destination}. Use --verify-only to inspect it; choose an empty sibling layout to bootstrap.')
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.polymath-upstream-', dir=destination.parent) as tmp:
        work = Path(tmp) / 'checkout'
        # An upstream text attribute can still use the native EOL with autocrlf disabled.
        config = ['--config', 'core.autocrlf=false', '--config', 'core.eol=lf']
        if WINDOWS:
            config.extend(['--config', 'core.longpaths=true'])
        run('git', 'clone', '--no-checkout', '--filter=blob:none', *config,
            '--', repo['url'], str(work))
        run('git', 'checkout', '--detach', repo['revision'], cwd=work)
        if repo.get('patch'):
            patch = str(checked(bundle, repo['patch']['path']))
            run('git', 'apply', '--index', '--check', '--binary', patch, cwd=work)
            run('git', 'apply', '--index', '--binary', patch, cwd=work)
        for entry in repo['overlay']:
            target = checked(work, entry['path'])
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(checked(bundle, entry['source']), target)
            if not WINDOWS:
                target.chmod(0o755 if entry['mode'] == '100755' else 0o644)
        stage_overlay(bundle, repo, work)
        if run('git', 'write-tree', cwd=work).decode().strip() != repo['result_tree']:
            raise ValueError(f"Reconstructed tree mismatch: {repo['path']}")
        verify_source(work, repo, index_modes(work) if WINDOWS else None)
        # Keep reconstructed edits unstaged: the runtime recipe verifies an
        # exact unstaged patch and refuses a modified real index.
        run('git', 'reset', '--quiet', '--mixed', 'HEAD', cwd=work)
        work.rename(destination)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, help='New source workspace (active default: ../polymath-current; legacy: sibling parent)')
    parser.add_argument('--legacy', action='store_true', help='Explicitly use the older sibling manifest instead of active delivery')
    parser.add_argument('--objects-root', type=Path, help='Existing offline Git object repositories; active mode only')
    parser.add_argument('--verify-only', action='store_true', help='Offline: check bundled hashes, local patches and changed-source hashes; do not modify siblings')
    parser.add_argument('--winit-objects', type=Path, help='Existing Git checkout containing the pinned winit objects, if framework/winit is a non-Git source copy')
    parser.add_argument('--repo', action='append', help='Only this manifest repository path; repeat for more')
    args = parser.parse_args()
    host = Path(__file__).resolve().parents[1]
    if not args.legacy:
        if args.repo:
            parser.error('--repo requires --legacy; active delivery always verifies the complete source layout')
        spec = importlib.util.spec_from_file_location('active_upstream', host / 'packaging/active-upstream.py')
        active = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(active)
        active.bootstrap(host, args.root, args.objects_root, args.winit_objects, args.verify_only)
        return
    if args.objects_root:
        parser.error('--objects-root is for active delivery, not --legacy')
    root = (args.root or host.parent).resolve()
    bundle = host / 'upstream'
    manifest = json.loads((bundle / 'manifest.json').read_text())
    if manifest['schema'] != 1:
        raise ValueError('Unsupported upstream manifest schema')
    repos = [r for r in manifest['repositories'] if not args.repo or r['path'] in args.repo]
    if args.repo and set(args.repo) - {r['path'] for r in repos}:
        raise ValueError('Unknown --repo selection')
    # Check every bundle before any clone. No upstream push, build, or model download.
    for repo in repos:
        validate_bundle(bundle, repo)
    if not args.verify_only:
        for repo in repos:
            if checked(root, repo['path']).exists():
                raise ValueError(f"Existing checkout {repo['path']}; refusing to overwrite any sibling")
    for repo in repos:
        if args.verify_only:
            source = checked(root, repo['path'])
            objects = args.winit_objects if repo['path'] == 'framework/winit' and args.winit_objects else source
            if objects == source:
                actual = run('git', 'rev-parse', 'HEAD', cwd=objects).decode().strip()
                if actual != repo['revision']:
                    raise ValueError(f"Base revision drift: {repo['path']}")
            verify_patch(bundle, repo, objects, source=source)
            print(f"Verified {repo['path']}: pinned base, patch/overlay tree and changed-source hashes")
        else:
            create_checkout(bundle, repo, root)
            print(f"Prepared {repo['path']} at {repo['revision']}")


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        detail = error.stderr.decode(errors='replace') if isinstance(error, subprocess.CalledProcessError) and error.stderr else str(error)
        raise SystemExit(detail)
