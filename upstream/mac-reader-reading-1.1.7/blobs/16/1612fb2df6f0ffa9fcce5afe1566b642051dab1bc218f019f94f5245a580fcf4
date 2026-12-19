#!/usr/bin/env python3
"""Export, verify and reconstruct the frozen upstream candidate without changing source repos.

Standard library + Git only. No network, Cargo, checkout/reset, commits or model copies.
Run `self-test` first; run `export` only after staged source changes have settled.
"""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tarfile
import tempfile
from urllib.parse import urlsplit

HOST = Path(__file__).resolve().parents[1]
OMIT_DIRS = {'.git', 'target', 'dist', 'artifacts', 'node_modules', '__pycache__',
             '.cache', '.gradle', '.venv', 'venv', '.toolchains', '.codex', '.claude',
             '.pytest_cache', '.mypy_cache', '.swiftpm', 'DerivedData'}
OMIT_NAMES = {'.DS_Store', '.mcp.json', 'local.properties', 'credentials.json', 'token.json'}
MODEL_SUFFIXES = {'.gguf', '.ggml', '.onnx', '.safetensors', '.pt', '.pth',
                  '.ckpt', '.tflite', '.mlmodel', '.mlmodelc', '.mlpackage', '.nemo'}
SECRET = re.compile(rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}')
MAX_CHANGED_BYTES = 32 * 1024 * 1024
# Public, throw-away OpenSSL fixtures, never user signing identities. Their upstream
# README says they protect nothing and every password is "test". Preserve only the
# exact frozen bytes/mode at these exact paths, including during reconstruction.
PUBLIC_FIXTURE_READER_REVISION = '52ba155a1f29d9b241c1edd4cbdd86ec287a7c6e'
PUBLIC_SIGNING_FIXTURES = {
    'crates/sign/tests/data/chain-legacy.p12': ('6a11065ca02d01319c5780448477e72b90039974', 'd150a4bc532df3557e3ab6d3af3ddbeae813e553775195f09eaea9047ad7ed7a'),
    'crates/sign/tests/data/chain.p12': ('0cd7ab8c3b157902cc7c3f64e1e47ea3cf25c655', 'ee84857631866918d90e9352c071c91e17181e9a3235d147d0a4e54f26820a10'),
    'crates/sign/tests/data/ec-legacy.p12': ('caf621189289f3b31928f3c597dfd8598c977717', '47de17ef0f8fac5b02080d3e5a917cbdd6f6f8b1af43b3fb498f312800a1fd7a'),
    'crates/sign/tests/data/ec-p256.p12': ('a859c7eb215e20277d4b86d5844fa7ead28ca729', 'fbaad3e004e19d86f44d4446e99d885402ea865beb6d0c55bbf8dcb2719da1c0'),
    'crates/sign/tests/data/ec-p384.p12': ('14b5eb4bdfb6f6dd4d551c4737fa5fcb4d70c192', 'e50b2c9f59bca47525ae0c4d87000066e041341160e1189bb76c1cfb0816f0a5'),
    'crates/sign/tests/data/rsa-aes.p12': ('355e781276e1e3094a4760e3d2923611ebff59f8', '67b64bd68ae331b176747747edf550d8c48514d4190202711edd53bbacd56d29'),
    'crates/sign/tests/data/rsa-legacy.p12': ('32dc28d49e4abb3dce158be607cd20a08ed1a54a', 'b5350ec838e04b923de21f0c4e76b6072b9df15671c63e33a33973dcfabb1eb5'),
}


def run(*args, cwd=None, env=None, data=None):
    return subprocess.run(args, cwd=cwd, env=env, input=data, check=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout


def digest(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return (json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=True) + '\n').encode()


def relative(value):
    p = PurePosixPath(value)
    if p.is_absolute() or not p.parts or '..' in p.parts or str(p) != value or '\\' in value:
        raise ValueError(f'Unsafe relative path: {value!r}')
    return Path(*p.parts)


def inside(root, name):
    p = root / relative(name)
    # Parent symlinks must never redirect reads or writes outside the requested tree.
    if not p.parent.resolve().is_relative_to(root.resolve()):
        raise ValueError(f'Escaping parent: {name}')
    return p


def excluded(name):
    if name in PUBLIC_SIGNING_FIXTURES:
        return False  # scan/apply_index separately enforce exact public bytes and mode.
    p = PurePosixPath(name)
    generated_android = (
        'android/app/build', 'android/app/src/main/jniLibs',
        'android/app/src/main/assets/licenses', 'android/app/src/main/assets/raphael',
    )
    return (any(name == root or name.startswith(root + '/') for root in generated_android)
            or bool(set(p.parts) & OMIT_DIRS) or p.name in OMIT_NAMES or p.name.startswith('.env')
            or p.suffix.lower() in MODEL_SUFFIXES or p.suffix.lower() in {'.dmg', '.apk', '.aab', '.ipa', '.exe', '.dll', '.dylib', '.so', '.o', '.a'}
            or p.suffix.lower() in {'.class', '.jar', '.dex', '.aar', '.wasm', '.p12', '.pfx', '.jks', '.keystore'}
            or ('models' in p.parts and p.suffix.lower() in {'.bin', '.weights', '.model', '.tflite'})
            or any(part.endswith(('.app', '.mlpackage', '.mlmodelc')) for part in p.parts)
            or name == 'upstream/december-candidate' or name.startswith('upstream/december-candidate/'))


def payload(path):
    if path.is_symlink():
        return os.fsencode(os.readlink(path)), '120000'
    if not path.is_file():
        raise ValueError(f'Not a regular file: {path}')
    return path.read_bytes(), '100755' if path.stat().st_mode & 0o111 else '100644'


def scan(source):
    result = {}
    for parent, dirs, files in os.walk(source, followlinks=False):
        for name in list(dirs):
            p = Path(parent) / name
            rel = p.relative_to(source).as_posix()
            if excluded(rel):
                dirs.remove(name)
            elif p.is_symlink():
                dirs.remove(name)
                files.append(name)
        for name in files:
            p = Path(parent) / name
            rel = p.relative_to(source).as_posix()
            if not excluded(rel):
                data, mode = payload(p)
                if rel in PUBLIC_SIGNING_FIXTURES and (
                        mode != '100644' or digest(data) != PUBLIC_SIGNING_FIXTURES[rel][1]):
                    raise ValueError(f'Public signing fixture differs from frozen upstream: {rel}')
                result[rel] = data, mode
    return result


def check_public_fixture_entries(entries, required=False):
    for name, (oid, _) in PUBLIC_SIGNING_FIXTURES.items():
        if name not in entries and not required:
            continue
        if entries.get(name) != ('100644', oid):
            raise ValueError(f'Public signing fixture missing or not the exact frozen Git blob: {name}')


def tree(repo, revision, env=None):
    result = {}
    for record in run('git', 'ls-tree', '-rz', '--full-tree', revision, cwd=repo, env=env).split(b'\0'):
        if record:
            meta, name = record.split(b'\t', 1)
            mode, kind, oid = meta.decode().split()
            rel = os.fsdecode(name)
            relative(rel)
            if kind != 'blob':
                raise ValueError(f'Unsupported Git entry {kind}: {rel}; export submodule source explicitly')
            result[rel] = (mode, oid)
    return result


def blob_oid(data):
    return hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()


def inventory_sha(entries):
    return digest(canonical([[name, *entries[name]] for name in sorted(entries)]))


@contextmanager
def isolated(objects_repo):
    with tempfile.TemporaryDirectory(prefix='polymath-source-index-') as tmp:
        work = Path(tmp)
        env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
        run('git', 'init', '--quiet', str(work), env=env)
        objects = run('git', 'rev-parse', '--path-format=absolute', '--git-path', 'objects', cwd=objects_repo, env=env).decode().strip()
        env['GIT_ALTERNATE_OBJECT_DIRECTORIES'] = objects
        # Archive exact source, including upstream export-ignore files, without substitutions.
        (work / '.git/info/attributes').write_text('* -export-ignore -export-subst\n')
        yield work, env


def update_index(work, env, entries):
    data = b''.join(f'{mode} {oid}\t'.encode() + os.fsencode(name) + b'\0' for name, mode, oid in entries)
    if data:
        run('git', 'update-index', '-z', '--index-info', cwd=work, env=env, data=data)


def put_blob(bundle, data):
    sha = digest(data)
    rel = f'blobs/{sha[:2]}/{sha}'
    p = bundle / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    if not p.exists():
        p.write_bytes(data)
    return {'blob': rel, 'sha256': sha, 'bytes': len(data)}


def export_repo(name, source, objects, revision, bundle, object_location):
    if run('git', 'rev-parse', '--show-object-format', cwd=objects).strip() != b'sha1':
        raise ValueError('Only Git SHA-1 repositories are supported by this snapshot schema')
    revision = run('git', 'rev-parse', '--verify', revision + '^{commit}', cwd=objects).decode().strip()
    base = tree(objects, revision)
    current = scan(source)
    changes, updates, additions = [], [], []
    with isolated(objects) as (work, env):
        run('git', 'read-tree', revision, cwd=work, env=env)
        for name_in_repo in sorted(set(base) | set(current)):
            old = base.get(name_in_repo)
            now = current.get(name_in_repo)
            if now is None:
                if old:
                    updates.append((name_in_repo, '0', '0' * 40))
                    changes.append({'path': name_in_repo, 'state': 'deleted', 'omitted': excluded(name_in_repo)})
                continue
            data, mode = now
            oid = blob_oid(data)
            if old == (mode, oid):
                continue
            if len(data) > MAX_CHANGED_BYTES:
                raise ValueError(f'Changed source exceeds 32 MiB: {name}/{name_in_repo}')
            if SECRET.search(data):
                raise ValueError(f'Credential-like source requires review: {name}/{name_in_repo}')
            record = {'path': name_in_repo, 'state': 'modified' if old else 'added',
                      'mode': mode, 'sha256': digest(data), 'bytes': len(data)}
            written = run('git', 'hash-object', '-w', '--stdin', cwd=work, env=env, data=data).decode().strip()
            if written != oid:
                raise ValueError('Git blob hash mismatch')
            if old:
                updates.append((name_in_repo, mode, oid))
            else:
                record.update(put_blob(bundle, data))
                additions.append((name_in_repo, mode, oid))
            changes.append(record)
        update_index(work, env, updates)
        # Binary deletions need only their indexed original ID, not a copy of removed artwork.
        modified = [c['path'] for c in changes if c['state'] == 'modified']
        removed = [c['path'] for c in changes if c['state'] == 'deleted' and not c.get('omitted')]
        diff = ['git', 'diff', '--cached', '--full-index', '--no-ext-diff', '--no-textconv', '--no-renames']
        patch = b''
        if modified:
            patch += run(*diff, '--binary', revision, '--', *modified, cwd=work, env=env)
        if removed:
            patch += run(*diff, revision, '--', *removed, cwd=work, env=env)
        patch_name = 'patches/' + name.replace('/', '-') + '.patch'
        out = bundle / patch_name
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(patch)
        update_index(work, env, additions)
        result_tree = run('git', 'write-tree', cwd=work, env=env).decode().strip()
        expected = {n: (mode, blob_oid(data)) for n, (data, mode) in current.items()}
        check_public_fixture_entries(expected, name == 'reader' and revision == PUBLIC_FIXTURE_READER_REVISION)
        if tree(work, result_tree, env) != expected:
            raise ValueError(f'Snapshot differs from staged source: {name}')
        # Detect edits during export rather than publishing a mixed source snapshot.
        again = {n: (mode, blob_oid(data)) for n, (data, mode) in scan(source).items()}
        if again != expected:
            raise ValueError(f'Stage changed during export: {name}; wait for writers to finish')
    return {'path': name, 'object_location': object_location, 'revision': revision,
            'baseline_tree': run('git', 'rev-parse', revision + '^{tree}', cwd=objects).decode().strip(),
            'baseline_inventory_sha256': inventory_sha(base), 'result_tree': result_tree,
            'source_inventory_sha256': inventory_sha(expected), 'source_files': len(expected),
            'patch': {'path': patch_name, 'sha256': digest(patch), 'bytes': len(patch)}, 'changes': changes}


def read_checked(bundle, record, key):
    p = inside(bundle, record[key])
    if p.is_symlink():
        raise ValueError(f'Symlink in snapshot payload: {record[key]}')
    data = p.read_bytes()
    if len(data) != record['bytes'] or digest(data) != record['sha256']:
        raise ValueError(f'Corrupt snapshot payload: {record[key]}')
    return data


def apply_index(bundle, repo, work, env):
    run('git', 'read-tree', repo['revision'], cwd=work, env=env)
    patch = read_checked(bundle, repo['patch'], 'path')
    if patch:
        run('git', 'apply', '--cached', '--binary', '--whitespace=nowarn', '-', cwd=work, env=env, data=patch)
    omitted = [(c['path'], '0', '0' * 40) for c in repo['changes'] if c['state'] == 'deleted' and c.get('omitted')]
    update_index(work, env, omitted)
    added = []
    for change in repo['changes']:
        relative(change['path'])
        if change['state'] == 'added':
            data = read_checked(bundle, change, 'blob')
            oid = run('git', 'hash-object', '-w', '--stdin', cwd=work, env=env, data=data).decode().strip()
            added.append((change['path'], change['mode'], oid))
    update_index(work, env, added)
    result = run('git', 'write-tree', cwd=work, env=env).decode().strip()
    entries = tree(work, result, env)
    check_public_fixture_entries(entries, repo['path'] == 'reader' and repo['revision'] == PUBLIC_FIXTURE_READER_REVISION)
    if result != repo['result_tree'] or inventory_sha(entries) != repo['source_inventory_sha256']:
        raise ValueError(f'Reconstructed source tree mismatch: {repo["path"]}')
    # Check changed file SHA-256 values against the verified Git blobs in one batch process.
    records = [c for c in repo['changes'] if c['state'] != 'deleted']
    if records:
        oids = [entries[c['path']][1] for c in records]
        response = run('git', 'cat-file', '--batch', cwd=work, env=env, data=('\n'.join(oids) + '\n').encode())
        at = 0
        for c in records:
            end = response.index(b'\n', at)
            _, kind, size = response[at:end].split()
            at = end + 1
            data = response[at:at + int(size)]
            at += int(size) + 1
            if kind != b'blob' or digest(data) != c['sha256'] or len(data) != c['bytes'] or entries[c['path']][0] != c['mode']:
                raise ValueError(f'Changed-file verification failed: {c["path"]}')
    return result


def object_repo(repo, objects_root, winit_objects):
    if repo['path'] == 'framework/winit':
        if winit_objects is None:
            raise ValueError('--winit-objects is required (an existing repository containing the exact target)')
        return winit_objects
    return objects_root / relative(repo['object_location'])


def load_bundle(bundle):
    raw = (bundle / 'manifest.json').read_bytes()
    expected = (bundle / 'manifest.sha256').read_text().strip().split()[0]
    if digest(raw) != expected:
        raise ValueError('Manifest checksum mismatch')
    manifest = json.loads(raw)
    if manifest.get('schema') != 1 or manifest.get('kind') != 'polymath-frozen-stage':
        raise ValueError('Unsupported snapshot schema')
    return manifest


def verify(bundle, objects_root, winit_objects=None, destination=None):
    manifest = load_bundle(bundle)
    if destination is not None:
        if destination.exists():
            raise ValueError('Reconstruction destination must not exist')
        destination.mkdir(parents=True)
    for repo in manifest['repositories']:
        objects = object_repo(repo, objects_root, winit_objects)
        if inventory_sha(tree(objects, repo['revision'])) != repo['baseline_inventory_sha256']:
            raise ValueError(f'Baseline mismatch: {repo["path"]}')
        with isolated(objects) as (work, env):
            apply_index(bundle, repo, work, env)
            if destination is not None:
                dest = inside(destination, repo['path'])
                dest.mkdir(parents=True)
                # Start with the exact pinned archive, then apply the reviewed patch and additions.
                proc = subprocess.Popen(['git', 'archive', '--format=tar', repo['revision']], cwd=work, env=env, stdout=subprocess.PIPE)
                with tarfile.open(fileobj=proc.stdout, mode='r|') as archive:
                    for member in archive:
                        name = member.name.rstrip('/')
                        relative(name)
                        if not excluded(name):
                            archive.extract(member, dest, filter='data')
                if proc.wait():
                    raise ValueError('Git archive failed')
                patch = read_checked(bundle, repo['patch'], 'path')
                if patch:
                    # A destination beneath an unrelated checkout must not inherit its Git
                    # prefix/index. Bind filesystem application to our isolated repository
                    # and the new reconstruction root, while preserving its object environment.
                    apply_env = dict(env, GIT_DIR=str(work / '.git'), GIT_WORK_TREE=str(dest.resolve()))
                    run('git', 'apply', '--binary', '--whitespace=nowarn', '-', cwd=dest, env=apply_env, data=patch)
                for c in repo['changes']:
                    if c['state'] != 'added':
                        continue
                    out = inside(dest, c['path'])
                    if out.exists() or out.is_symlink():
                        raise ValueError(f'Addition already exists: {c["path"]}')
                    out.parent.mkdir(parents=True, exist_ok=True)
                    data = read_checked(bundle, c, 'blob')
                    if c['mode'] == '120000':
                        target = os.fsdecode(data)
                        if not (out.parent / target).resolve().is_relative_to(dest.resolve()):
                            raise ValueError(f'Escaping reconstructed symlink: {c["path"]}')
                        out.symlink_to(target)
                    else:
                        out.write_bytes(data)
                        out.chmod(0o755 if c['mode'] == '100755' else 0o644)
                actual = {n: (mode, blob_oid(data)) for n, (data, mode) in scan(dest).items()}
                if inventory_sha(actual) != repo['source_inventory_sha256']:
                    raise ValueError(f'Reconstructed files differ: {repo["path"]}')
        print(f'Verified {repo["path"]}: {repo["result_tree"]}', flush=True)


def selected_targets(stage):
    """Merge separately staged speech targets, rejecting inconsistent pins rather than omitting them."""
    pins = {}
    manifests = [stage / 'manifest.json', stage / '_review/speech-targets.manifest.json',
                 stage / 'speech-targets.manifest.json']
    for manifest in manifests:
        if not manifest.exists():
            continue
        for repo in json.loads(manifest.read_text())['repositories']:
            name, revision = repo['repository'], repo['target']
            relative(name)
            if not re.fullmatch(r'[0-9a-f]{40}', revision):
                raise ValueError(f'Expected exact target commit for {name}')
            if name in pins and pins[name] != revision:
                raise ValueError(f'Conflicting target pins for {name}')
            pins[name] = revision
    if not pins:
        raise ValueError('No frozen repositories found in the stage manifest')
    # A staged speech tree must never silently disappear when a supplemental manifest is missing.
    for name in ('voicebox', 'speech-engine'):
        if (stage / name).is_dir() and name not in pins:
            raise ValueError(f'Staged {name} has no exact target in a stage manifest')
    return list(pins.items())



def safe_https_url(url):
    parsed = urlsplit(url)
    if (parsed.scheme != 'https' or not parsed.hostname or parsed.username is not None
            or parsed.password is not None or parsed.query or parsed.fragment
            or not parsed.path or any(c.isspace() for c in url) or "\\" in url):
        raise ValueError(f'Expected credential-free HTTPS Git URL: {url!r}')
    return url


def source_url(name, objects_root):
    if name == 'framework/winit':
        return 'https://github.com/storytold/winit.git'
    if name == 'polymath':
        url = run('git', 'remote', 'get-url', 'origin', cwd=objects_root / 'polymath').decode().strip()
        # Normalize the owner's SSH clone origin for public, credential-free fetching.
        match = re.fullmatch(r'git@github\.com:([^:]+)', url)
        if match:
            url = 'https://github.com/' + match[1]
        return safe_https_url(url)
    pins = json.loads((HOST / 'docs/upstream-december/targets.json').read_text())['repositories']
    return safe_https_url(next(repo['url'] for repo in pins if repo['path'] == name))


def export(stage, objects_root, output, host_revision, winit_objects):
    if output.is_relative_to(stage):
        raise ValueError('Bundle output must be outside the staged source tree')
    if output.exists():
        raise ValueError('Output already exists; use a new reviewed destination, never overwrite a snapshot')
    selected = selected_targets(stage)
    selected.append(('polymath', host_revision))
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.candidate-export-', dir=output.parent) as tmp:
        bundle = Path(tmp) / 'bundle'
        bundle.mkdir()
        repos = []
        for name, revision in selected:
            source = inside(stage, name)
            objects = winit_objects if name == 'framework/winit' else objects_root / relative(name)
            if objects is None:
                raise ValueError('--winit-objects required')
            repos.append(export_repo(name, source, objects, revision, bundle, name))
            repos[-1]['url'] = source_url(name, objects_root)
            print(f'Captured {name}: {len(repos[-1]["changes"])} changes', flush=True)
        # Final cross-repository check: reject changes even after an earlier repo was captured.
        for repo in repos:
            current = {n: (mode, blob_oid(data)) for n, (data, mode) in scan(stage / repo['path']).items()}
            if inventory_sha(current) != repo['source_inventory_sha256']:
                raise ValueError(f'Stage changed before publication: {repo["path"]}')
        manifest = {'schema': 1, 'kind': 'polymath-frozen-stage', 'source_only': True,
                    'host_baseline': 'Committed host revision; patch includes staged uncommitted changes. No dirty host baseline is required.',
                    'excluded_directories': sorted(OMIT_DIRS), 'repositories': repos}
        raw = json.dumps(manifest, indent=2, sort_keys=True).encode() + b'\n'
        (bundle / 'manifest.json').write_bytes(raw)
        (bundle / 'manifest.sha256').write_text(digest(raw) + '  manifest.json\n')
        verify(bundle, objects_root, winit_objects)
        bundle.rename(output)
    print(f'Exported verified source bundle to {output}')


def self_test():
    with tempfile.TemporaryDirectory(prefix='polymath-export-test-') as tmp:
        root = Path(tmp)
        objects = root / 'objects/demo'
        objects.mkdir(parents=True)
        run('git', 'init', '-q', str(objects))
        (objects / 'hello.txt').write_text('before\n')
        (objects / 'gone.bin').write_bytes(b'\0old binary\xff')
        (objects / '.env.fixture').write_text('OMITTED_FIXTURE_MARKER\n')
        (objects / '.gitattributes').write_text('hello.txt export-ignore\n')
        run('git', 'add', '.', cwd=objects)
        env = os.environ.copy()
        env.update(GIT_AUTHOR_NAME='Snapshot fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                   GIT_COMMITTER_NAME='Snapshot fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
        # commit-tree creates only the synthetic test object, with no real repository mutation.
        oid = run('git', 'write-tree', cwd=objects).decode().strip()
        revision = run('git', 'commit-tree', oid, cwd=objects, env=env, data=b'synthetic fixture\n').decode().strip()
        manifests = root / 'manifest-fixture'
        (manifests / '_review').mkdir(parents=True)
        (manifests / 'manifest.json').write_text(json.dumps({'repositories': [{'repository': 'demo', 'target': revision}]}))
        extra = manifests / '_review/speech-targets.manifest.json'
        extra.write_text(json.dumps({'repositories': [{'repository': 'speech-engine', 'target': revision}]}))
        assert dict(selected_targets(manifests)) == {'demo': revision, 'speech-engine': revision}
        extra.write_text(json.dumps({'repositories': [{'repository': 'demo', 'target': '0' * 40}]}))
        try:
            selected_targets(manifests)
            raise AssertionError('Conflicting target accepted')
        except ValueError as error:
            assert 'Conflicting target pins' in str(error)
        for artifact in ['models/for-tests-ggml-base.bin', 'models/model.mlpackage/weights/data.bin',
                         'models/voice.safetensors', 'target/release/speech', 'cache/model.onnx']:
            assert excluded(artifact), artifact
        assert not excluded('models/download-ggml-model.sh')
        assert not excluded('models/README.md')
        stage = root / 'stage'
        shutil.copytree(objects, stage, ignore=shutil.ignore_patterns('.git'))
        (stage / 'hello.txt').write_text('after\n')
        (stage / 'hello.txt').chmod(0o755)
        (stage / 'gone.bin').unlink()
        (stage / 'added.bin').write_bytes(b'\0new binary\xfe')
        (stage / 'link').symlink_to('hello.txt')
        (stage / 'target').mkdir()
        (stage / 'target/ignored.rs').write_text('not source')
        bundle = root / 'bundle'
        bundle.mkdir()
        repo = export_repo('demo', stage, objects, revision, bundle, 'demo')
        repo['url'] = safe_https_url('https://example.invalid/fixture.git')
        for unsafe in ('http://example.invalid/a.git', 'https://user:secret@example.invalid/a.git', 'file:///tmp/repo'):
            try:
                safe_https_url(unsafe)
            except ValueError:
                pass
            else:
                raise AssertionError('Unsafe Git URL accepted')
        assert b'OMITTED_FIXTURE_MARKER' not in (bundle / repo['patch']['path']).read_bytes()
        raw = canonical({'schema': 1, 'kind': 'polymath-frozen-stage', 'repositories': [repo]})
        (bundle / 'manifest.json').write_bytes(raw)
        (bundle / 'manifest.sha256').write_text(digest(raw))
        verify(bundle, root / 'objects', destination=root / 'rebuilt')
        assert (root / 'rebuilt/demo/hello.txt').read_text() == 'after\n'
        assert (root / 'rebuilt/demo/link').is_symlink()
        assert not (root / 'rebuilt/demo/gone.bin').exists()
        # Regression: git apply otherwise discovers this enclosing checkout and can
        # silently skip every patch path because reconstruction is below its root.
        enclosing = root / 'unrelated-checkout'
        run('git', 'init', '--quiet', str(enclosing))
        (enclosing / 'hello.txt').write_text('unrelated owner work\n')
        run('git', 'add', 'hello.txt', cwd=enclosing)
        index_before = (enclosing / '.git/index').read_bytes()
        nested = enclosing / 'artifacts/reconstructed'
        verify(bundle, root / 'objects', destination=nested)
        assert (nested / 'demo/hello.txt').read_text() == 'after\n'
        assert (nested / 'demo/hello.txt').stat().st_mode & 0o111
        assert not (nested / 'demo/gone.bin').exists()
        assert (nested / 'demo/added.bin').read_bytes() == b'\0new binary\xfe'
        assert (nested / 'demo/link').is_symlink()
        assert (enclosing / 'hello.txt').read_text() == 'unrelated owner work\n'
        assert (enclosing / '.git/index').read_bytes() == index_before
        try:
            verify(bundle, root / 'objects', destination=root / 'rebuilt')
            raise AssertionError('Existing destination accepted')
        except ValueError as error:
            assert 'must not exist' in str(error)
        added = next(c for c in repo['changes'] if c['state'] == 'added')
        (bundle / added['blob']).write_bytes(b'corrupt')
        try:
            verify(bundle, root / 'objects')
            raise AssertionError('Corrupt blob accepted')
        except ValueError as error:
            assert 'Corrupt snapshot' in str(error)
    print('Synthetic roundtrip, nested-checkout isolation, modes, symlink, binary deletion, export-ignore, corruption and overwrite checks passed')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('command', choices=['export', 'verify', 'reconstruct', 'self-test'])
    p.add_argument('--stage', type=Path, default=HOST / 'artifacts/full-upstream')
    p.add_argument('--objects-root', type=Path, default=HOST.parent)
    p.add_argument('--bundle', type=Path, default=HOST / 'upstream/december-candidate')
    p.add_argument('--host-revision', default='HEAD', help='Resolved committed host baseline, recorded as exact hash')
    p.add_argument('--winit-objects', type=Path, help='Existing bare Git object repository containing frozen winit target')
    p.add_argument('--destination', type=Path, help='New sibling source layout; must not exist')
    args = p.parse_args()
    if args.command == 'self-test':
        self_test()
    elif args.command == 'export':
        export(args.stage.resolve(), args.objects_root.resolve(), args.bundle.resolve(), args.host_revision,
               args.winit_objects.resolve() if args.winit_objects else None)
    else:
        if args.command == 'reconstruct' and args.destination is None:
            p.error('reconstruct requires --destination')
        verify(args.bundle.resolve(), args.objects_root.resolve(),
               args.winit_objects.resolve() if args.winit_objects else None,
               args.destination.resolve() if args.command == 'reconstruct' else None)


if __name__ == '__main__':
    try:
        main()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.stderr.decode(errors='replace').strip()) from error
    except (ValueError, OSError) as error:
        raise SystemExit(str(error)) from error
