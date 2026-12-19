#!/usr/bin/env python3
"""Synthetic active-source checks. Uses temporary Git objects; never Cargo or network."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import tempfile
from unittest.mock import patch

HOST = Path(__file__).resolve().parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace('-', '_'), HOST / 'packaging' / (name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def refuses(action, text):
    try:
        action()
    except ValueError as error:
        assert text in str(error), str(error)
    else:
        raise AssertionError('Expected refusal: ' + text)


def main():
    active, source = load('active-upstream'), load('export-upstream-stage')
    provenance = load('source-provenance')
    with tempfile.TemporaryDirectory(prefix='polymath-active-source-test-') as tmp:
        root = Path(tmp).resolve()
        host = root / 'delivery'
        (host / 'packaging').mkdir(parents=True)
        shutil.copyfile(HOST / 'packaging/export-upstream-stage.py', host / 'packaging/export-upstream-stage.py')
        (host / 'packaging/build-path.py').write_text('print(' + repr(str(root / 'shared-cache')) + ')\n')
        refuses(lambda: active.selection(host, source), 'No accepted')
        objects = root / 'objects'
        original = root / 'original'
        original.mkdir()
        source.run('git', 'init', '-q', str(original))
        (original / 'hello.txt').write_text('original\n')
        source.run('git', 'add', '.', cwd=original)
        env = os.environ.copy()
        env.update(GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                   GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
        tree = source.run('git', 'write-tree', cwd=original).decode().strip()
        revision = source.run('git', 'commit-tree', tree, cwd=original, env=env, data=b'synthetic\n').decode().strip()
        stage = root / 'stage'
        bundle = host / 'upstream/december-candidate'
        bundle.mkdir(parents=True)
        repos = []
        for name in sorted(active.REPOSITORIES):
            obj = objects / name
            obj.parent.mkdir(parents=True, exist_ok=True)
            obj.symlink_to(original, target_is_directory=True)
            path = stage / name
            path.mkdir(parents=True)
            (path / 'hello.txt').write_text('reviewed\n')
            (path / 'hello.txt').chmod(0o755)
            if name == 'polymath':
                (path / 'Cargo.toml').write_text('[package]\nname = "polymath"\nversion = "1.0.3"\n')
                (path / 'packaging').mkdir()
                for helper in ('verify-source.py', 'export-upstream-stage.py'):
                    shutil.copyfile(HOST / 'packaging' / helper, path / 'packaging' / helper)
                (path / 'packaging/verify.sh').write_text('''#!/bin/bash
set -eu
[[ "$1" == lint ]]
[[ "$CARGO_BUILD_JOBS" == 1 ]]
[[ "$CRAFT_I18N_DIR" == "$POLYMATH_SOURCE_WORKSPACE/framework/craft-i18n" ]]
[[ -d "$POLYMATH_SOURCE_OBJECTS" ]]
[[ -d "$POLYMATH_SOURCE_WINIT_OBJECTS" ]]
[[ -f "$POLYMATH_SOURCE_SNAPSHOT/manifest.json" ]]
[[ -n "$POLYMATH_ACTIVE_DISPATCH" ]]
printf '%s' "$CARGO_TARGET_DIR" > "$POLYMATH_SOURCE_WORKSPACE/dispatch-receipt"
''')
            repo = source.export_repo(name, path, original, revision, bundle, name)
            repo['url'] = 'https://example.invalid/' + name.replace('/', '-') + '.git'
            repos.append(repo)
        raw = source.canonical({'schema': 1, 'kind': 'polymath-frozen-stage', 'repositories': repos})
        (bundle / 'manifest.json').write_bytes(raw)
        (bundle / 'manifest.sha256').write_text(source.digest(raw))
        selector = host / 'upstream/active.json'
        selected = {'schema': 1, 'bundle': 'upstream/december-candidate', 'manifest_sha256': source.digest(raw)}
        selector.write_text(json.dumps(selected))
        active.selection(host, source)
        for helper in ('source-provenance.py', 'bundle.sh', 'build-dmg.sh'):
            shutil.copyfile(HOST / 'packaging' / helper, host / 'packaging' / helper)
        for command in ('bundle.sh', 'build-dmg.sh'):
            blocked = active.subprocess.run(['sh', str(host / 'packaging' / command)], cwd=host,
                                            capture_output=True, text=True, env={'PATH': os.environ['PATH']})
            assert blocked.returncode != 0 and 'delivery checkout selects active sources' in blocked.stderr, blocked.stderr
        assert not (host / 'dist').exists(), 'blocked packaging must not create output'
        selector.write_text(json.dumps({**selected, 'manifest_sha256': '0' * 64}))
        refuses(lambda: active.selection(host, source), 'does not match')
        selector.write_text(json.dumps(selected))
        dest = root / 'reconstructed'
        active.bootstrap(host, dest, objects)
        refuses(lambda: active.bootstrap(host, dest, objects), 'Refusing existing workspace')
        active.bootstrap(host, dest, objects, verify_only=True)
        changed = dest / 'reader/hello.txt'
        changed.write_text('drift\n')
        refuses(lambda: active.prepare(host, dest, objects, verify_only=True), 'drift')
        changed.write_text('reviewed\n')
        changed.chmod(0o644)
        refuses(lambda: active.prepare(host, dest, objects, verify_only=True), 'mode drift')
        changed.chmod(0o755)
        extra = dest / 'reader/unreviewed.rs'
        extra.write_text('extra\n')
        refuses(lambda: active.prepare(host, dest, objects, verify_only=True), 'drift')
        extra.unlink()
        with patch.dict(os.environ, {'POLYMATH_SOURCE_WORKSPACE': str(dest)}, clear=True):
            assert active.workspace_path(host) == dest
            assert active.dispatch(host, ['lint'], objects_root=objects) == 0
        assert (dest / 'dispatch-receipt').read_text() == str(root / 'shared-cache')
        with patch.dict(os.environ, {'POLYMATH_ACTIVE_DISPATCH': 'fixture'}):
            refuses(lambda: active.dispatch(host, ['lint']), 'Recursive')
        binary = root / 'compiled-fixture'
        binary.write_bytes(b'synthetic compiled executable')
        app = root / 'fixture.app'
        (app / 'Contents/MacOS').mkdir(parents=True)
        (app / 'Contents/MacOS/Polymath').write_bytes(b'synthetic signed executable')
        with patch.dict(os.environ, {'POLYMATH_SOURCE_SNAPSHOT': str(bundle),
                                    'POLYMATH_SOURCE_OBJECTS': str(objects),
                                    'POLYMATH_SOURCE_WINIT_OBJECTS': str(objects / 'framework/winit')}, clear=True):
            provenance.record(dest / 'polymath', binary)
            assert json.loads(provenance.receipt_path(binary).read_text())['cargo_package_version'] == '1.0.3'
            provenance.verified_binary(dest / 'polymath', binary)
            provenance.include(dest / 'polymath', binary, app)
            provenance.seal(dest / 'polymath', binary, app)
            provenance.verify_app(dest / 'polymath', app)
            dmg = root / 'fixture.dmg'
            dmg.write_bytes(b'synthetic installer')
            provenance.seal_dmg(dest / 'polymath', app, dmg)
            assert json.loads((root / 'fixture.dmg.source.json').read_text())['dmg_sha256'] == provenance.sha(dmg)
            binary.write_bytes(b'stale executable')
            refuses(lambda: provenance.verified_binary(dest / 'polymath', binary), 'stale')
            binary.write_bytes(b'synthetic compiled executable')
            changed.write_text('source changed after compilation\n')
            refuses(lambda: provenance.verified_binary(dest / 'polymath', binary), 'differs')
            changed.write_text('reviewed\n')
            (app / 'Contents/MacOS/Polymath').write_bytes(b'replaced signed executable')
            refuses(lambda: provenance.verify_app(dest / 'polymath', app), 'stale')
            refuses(lambda: provenance.snapshot(host), 'delivery checkout selects active')
        with patch.dict(os.environ, {}, clear=True):
            refuses(lambda: provenance.snapshot(dest / 'polymath'), 'requires POLYMATH_SOURCE_SNAPSHOT')
        nested = dest / 'polymath/upstream/active.json'
        nested.parent.mkdir()
        nested.write_text('{}')
        refuses(lambda: active.check_workspace(dest, {'repositories': repos}, source), 'drift')
        nested.unlink()
        with patch.dict(os.environ, {}, clear=True):
            assert active.workspace_path(host) == root / 'polymath-current'
            refuses(lambda: active.object_paths(host, {'repositories': repos}, 'fixture', source,
                                                root / 'missing', fetch=False), 'Missing exact offline objects')
    print('Active selector, full roundtrip, overwrite, content/mode/addition drift, environment, recursion and source/binary/bundle provenance checks passed; no Cargo/network.')


if __name__ == '__main__':
    main()
