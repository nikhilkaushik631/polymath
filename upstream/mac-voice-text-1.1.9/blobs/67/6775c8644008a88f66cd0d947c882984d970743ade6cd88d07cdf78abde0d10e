#!/usr/bin/env python3
"""Verify this checkout, or an explicitly supplied frozen source snapshot, before build gates.

Uses only Python and Git. Never treats an enclosing checkout as this source tree.
"""
from __future__ import annotations

import argparse
import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True


def git(*args, cwd, env=None):
    clean = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    if env is not None:
        clean.update({k: v for k, v in env.items() if k.startswith('GIT_')})
    result = subprocess.run(['git', *args], cwd=cwd, env=clean, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        raise ValueError((result.stdout + result.stderr).decode(errors='replace').strip())
    return result.stdout


def exporter_at(path):
    spec = importlib.util.spec_from_file_location('polymath_snapshot', path)
    if spec is None or spec.loader is None:
        raise ValueError(f'Cannot load snapshot verifier: {path}')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def checkout(root):
    root = root.resolve()
    try:
        top = Path(git('rev-parse', '--show-toplevel', cwd=root).decode().strip()).resolve()
    except ValueError as error:
        raise ValueError('This source is not a Git checkout. Use POLYMATH_SOURCE_SNAPSHOT and its object repositories.') from error
    if top != root:
        raise ValueError(f'Refusing ancestor Git checkout {top}: candidate source is {root}. '
                         'Export the settled candidate, then set POLYMATH_SOURCE_SNAPSHOT and its object repositories.')
    # Include index changes as well as unstaged work. Do not rewrite vendor files.
    git('-c', 'core.whitespace=blank-at-eol,blank-at-eof,space-before-tab',
        'diff', '--no-ext-diff', '--no-textconv', '--check', 'HEAD', '--', cwd=root)
    untracked = git('ls-files', '--others', '--exclude-standard', '-z', cwd=root).split(b'\0')
    for name in filter(None, untracked):
        path = root / os.fsdecode(name)
        if path.is_file() or path.is_symlink():
            git('-c', 'core.whitespace=blank-at-eol,blank-at-eof,space-before-tab',
                'diff', '--no-index', '--no-ext-diff', '--no-textconv', '--check', '--', os.devnull, str(path), cwd=root)
    print(f'Checked this Git checkout and its untracked additions: {root}')


def snapshot(root, bundle, objects_root, winit_objects, exporter):
    root = root.resolve()
    manifest = exporter.load_bundle(bundle)
    repos = manifest['repositories']
    paths = [repo['path'] for repo in repos]
    if paths.count('polymath') != 1 or len(paths) != len(set(paths)):
        raise ValueError('Snapshot must contain exactly one host and no duplicate repository paths')
    source_root = root.parent
    if (source_root / "polymath").resolve() != root:
        raise ValueError("Candidate host must be the polymath repository in the snapshot sibling layout")
    # Verify candidate inventories before and after Git-object work, so neither a stale receipt nor
    # a concurrent edit can pass. Inventory includes executable/symlink modes and source additions.
    def check_source():
        for repo in repos:
            source = exporter.inside(source_root, repo['path'])
            if source.is_symlink() or not source.is_dir():
                raise ValueError(f'Missing or symlinked candidate repository: {repo["path"]}')
            entries = {name: (mode, exporter.blob_oid(data)) for name, (data, mode) in exporter.scan(source).items()}
            if exporter.inventory_sha(entries) != repo['source_inventory_sha256']:
                raise ValueError(f'Candidate source differs from the reviewed snapshot: {repo["path"]}')
    check_source()
    failures = []
    for repo in repos:
        objects = exporter.object_repo(repo, objects_root, winit_objects)
        if exporter.inventory_sha(exporter.tree(objects, repo['revision'])) != repo['baseline_inventory_sha256']:
            raise ValueError(f'Exact baseline object mismatch: {repo["path"]}')
        with exporter.isolated(objects) as (work, env):
            exporter.apply_index(bundle, repo, work, env)
            # Tree-to-tree diff does not consult indexed attributes when the worktree
            # is empty. Materialize only the verified result's attribute files, including
            # nested policies, so this gate matches a reconstructed checkout. No source
            # files or attributes from the enclosing live checkout are consulted.
            attributes = git('ls-files', '--stage', '-z', '--', ':(glob)**/.gitattributes', cwd=work, env=env)
            for entry in filter(None, attributes.split(b'\0')):
                metadata, name = entry.split(b'\t', 1)
                mode, oid, index_stage = metadata.split()
                # Git does not follow symlinked attributes. Read regular blobs directly,
                # avoiding checkout filters, executable hooks, and escaping symlinks.
                if mode == b'120000':
                    continue
                if mode not in (b'100644', b'100755') or index_stage != b'0':
                    raise ValueError(f'Invalid indexed attributes: {name!r}')
                destination = exporter.inside(work, os.fsdecode(name))
                if '.git' in destination.relative_to(work).parts or destination.is_symlink():
                    raise ValueError(f'Unsafe indexed attributes: {name!r}')
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(git('cat-file', 'blob', oid.decode('ascii'), cwd=work, env=env))
            try:
                # Compares the complete result tree, including added blobs, against the exact target.
                # Untouched upstream formatting is not reformatted or blamed on the adaptation.
                git('-c', 'core.whitespace=blank-at-eol,blank-at-eof,space-before-tab',
                    'diff', '--no-ext-diff', '--no-textconv', '--check', repo['revision'], repo['result_tree'], '--', cwd=work, env=env)
            except ValueError as error:
                failures.append(f'{repo["path"]}:\n{error}')
    check_source()
    if failures:
        raise ValueError('Changed-source whitespace failed:\n' + '\n'.join(failures))
    print(f'Verified {len(repos)} candidate source inventories, exact target patches/blobs, modes, and changed-source whitespace.')


def self_test(exporter):
    with tempfile.TemporaryDirectory(prefix='polymath-verify-source-') as tmp:
        area = Path(tmp)
        objects = area / 'objects/polymath'
        objects.mkdir(parents=True)
        exporter.run('git', 'init', '-q', str(objects))
        (objects / 'main.rs').write_text('fn main() {}\n')
        # A baseline defect is outside changed-line whitespace checks.
        (objects / 'legacy.txt').write_text('preexisting trailing space \n')
        exporter.run('git', 'add', '.', cwd=objects)
        env = os.environ.copy()
        env.update(GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                   GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
        tree = exporter.run('git', 'write-tree', cwd=objects).decode().strip()
        revision = exporter.run('git', 'commit-tree', tree, cwd=objects, env=env, data=b'fixture\n').decode().strip()
        exporter.run('git', 'update-ref', 'HEAD', revision, cwd=objects)
        checkout(objects)
        (objects / 'untracked.txt').write_text('untracked trailing space \n')
        try:
            checkout(objects)
        except ValueError as error:
            assert 'untracked.txt' in str(error)
        else:
            raise AssertionError('Untracked whitespace was accepted')
        (objects / 'untracked.txt').unlink()
        nested = objects / 'nested'
        nested.mkdir()
        try:
            checkout(nested)
        except ValueError as error:
            assert 'ancestor Git' in str(error)
        else:
            raise AssertionError('Ancestor checkout was accepted')
        source = area / 'candidate/polymath'
        source.mkdir(parents=True)
        (source / 'main.rs').write_text('fn main() { println!("fixture"); }\n')
        (source / 'legacy.txt').write_bytes((objects / 'legacy.txt').read_bytes())
        (source / 'new.txt').write_text('new source\n')
        def bundle_at(name):
            bundle = area / name
            bundle.mkdir()
            repo = exporter.export_repo('polymath', source, objects, revision, bundle, 'polymath')
            raw = exporter.canonical({'schema': 1, 'kind': 'polymath-frozen-stage', 'repositories': [repo]})
            (bundle / 'manifest.json').write_bytes(raw)
            (bundle / 'manifest.sha256').write_text(exporter.digest(raw) + '  manifest.json\n')
            return bundle
        patch_path = source / 'vendor/zip-bounded/POLYMATH.patch'
        patch_path.parent.mkdir(parents=True)
        patch_bytes = b'--- a/file.txt\n+++ b/file.txt\n@@ -1,3 +1,3 @@\n before\n \n-old\n+new\n'
        patch_path.write_bytes(patch_bytes)
        no_policy = bundle_at('patch-without-policy')
        try:
            snapshot(source, no_policy, area / 'objects', None, exporter)
        except ValueError as error:
            assert 'whitespace failed' in str(error) and 'POLYMATH.patch' in str(error)
        else:
            raise AssertionError('Patch context unexpectedly bypassed the global whitespace gate')
        (source / '.gitattributes').write_text('vendor/zip-bounded/POLYMATH.patch whitespace=-blank-at-eol\n')
        # A nested policy must also be taken from the result index, not the baseline.
        (source / 'vendor/.gitattributes').write_text('nested.patch whitespace=-blank-at-eol\n')
        (source / 'vendor/nested.patch').write_bytes(patch_bytes)
        clean = bundle_at('clean')
        snapshot(source, clean, area / 'objects', None, exporter)
        assert patch_path.read_bytes() == patch_bytes
        patch_path.write_bytes(patch_bytes + b' \tinvalid indentation\n')
        patch_indent = bundle_at('patch-bad-indent')
        try:
            snapshot(source, patch_indent, area / 'objects', None, exporter)
        except ValueError as error:
            assert 'whitespace failed' in str(error) and 'POLYMATH.patch' in str(error)
        else:
            raise AssertionError('Exact patch policy disabled unrelated whitespace checks')
        patch_path.write_bytes(patch_bytes)
        (source / 'new.txt').write_text('changed after snapshot\n')
        try:
            snapshot(source, clean, area / 'objects', None, exporter)
        except ValueError as error:
            assert 'differs from' in str(error)
        else:
            raise AssertionError('Source drift was accepted')
        (source / 'new.txt').write_text('new trailing space \n')
        dirty = bundle_at('dirty')
        try:
            snapshot(source, dirty, area / 'objects', None, exporter)
        except ValueError as error:
            assert 'whitespace failed' in str(error) and 'new.txt' in str(error)
        else:
            raise AssertionError('Added-file whitespace defect was accepted')
        (source / 'new.txt').write_text('clean addition\n')
        (source / 'main.rs').write_text('fn main() {} \n')
        modified = bundle_at('modified')
        try:
            snapshot(source, modified, area / 'objects', None, exporter)
        except ValueError as error:
            assert 'whitespace failed' in str(error) and 'main.rs' in str(error)
        else:
            raise AssertionError('Modified-line whitespace was accepted')
        print('Source-verifier synthetic tests passed: own Git/untracked, ancestor rejection, exact inventory, root/nested indexed patch attributes, retained indentation checks, drift, added/modified whitespace.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    root = args.root.resolve()
    bundle = os.environ.get('POLYMATH_SOURCE_SNAPSHOT')
    if args.self_test:
        self_test(exporter_at(Path(__file__).with_name('export-upstream-stage.py')))
    elif bundle:
        objects = os.environ.get('POLYMATH_SOURCE_OBJECTS')
        if not objects:
            parser.error('POLYMATH_SOURCE_SNAPSHOT requires POLYMATH_SOURCE_OBJECTS (local exact Git targets)')
        winit = os.environ.get('POLYMATH_SOURCE_WINIT_OBJECTS')
        snapshot(root, Path(bundle).resolve(), Path(objects).resolve(), Path(winit).resolve() if winit else None,
                 exporter_at(Path(__file__).with_name('export-upstream-stage.py')))
    else:
        checkout(root)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        if isinstance(error, subprocess.CalledProcessError):
            print(error.stderr.decode(errors='replace').strip(), file=sys.stderr)
        else:
            print(error, file=sys.stderr)
        sys.exit(1)
