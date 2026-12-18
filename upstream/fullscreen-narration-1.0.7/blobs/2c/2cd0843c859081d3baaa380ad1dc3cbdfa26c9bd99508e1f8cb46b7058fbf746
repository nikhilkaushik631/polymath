#!/usr/bin/env python3
"""Offline exporter regression using only exact public frozen Reader Git blobs."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reader-objects', type=Path, required=True)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location('exporter', Path(__file__).with_name('export-upstream-stage.py'))
    exporter = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(exporter)
    revision = exporter.PUBLIC_FIXTURE_READER_REVISION
    fixtures = {}
    for path, (oid, sha256) in exporter.PUBLIC_SIGNING_FIXTURES.items():
        actual_oid = exporter.run('git', 'rev-parse', revision + ':' + path, cwd=args.reader_objects).decode().strip()
        data = exporter.run('git', 'cat-file', 'blob', actual_oid, cwd=args.reader_objects)
        assert actual_oid == oid and exporter.digest(data) == sha256, path
        fixtures[path] = data
    with tempfile.TemporaryDirectory(prefix='polymath-public-fixture-export-') as temporary:
        root = Path(temporary)
        objects = root / 'objects/demo'
        objects.mkdir(parents=True)
        exporter.run('git', 'init', '-q', str(objects))
        env = os.environ.copy()
        env.update(GIT_AUTHOR_NAME='Synthetic export test', GIT_AUTHOR_EMAIL='test@example.invalid',
                   GIT_COMMITTER_NAME='Synthetic export test', GIT_COMMITTER_EMAIL='test@example.invalid')
        (objects / 'README.md').write_text('Synthetic baseline for public fixture roundtrip.\n')
        exporter.run('git', 'add', 'README.md', cwd=objects)
        tree = exporter.run('git', 'write-tree', cwd=objects).decode().strip()
        base = exporter.run('git', 'commit-tree', tree, cwd=objects, env=env, data=b'synthetic fixture baseline\n').decode().strip()
        stage = root / 'stage'
        stage.mkdir()
        (stage / 'README.md').write_bytes((objects / 'README.md').read_bytes())
        for path, data in fixtures.items():
            p = stage / path
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(data)
            p.chmod(0o644)
        for path in ('private.p12', 'arbitrary.pfx', 'credentials.json', '.env.local',
                     'crates/sign/tests/data/not-public.p12'):
            (stage / path).write_bytes(b'SYNTHETIC_EXCLUDED_MARKER')
        bundle = root / 'bundle'
        bundle.mkdir()
        repo = exporter.export_repo('demo', stage, objects, base, bundle, 'demo')
        repo['url'] = 'https://example.invalid/synthetic-fixture.git'
        assert {row['path'] for row in repo['changes']} == set(fixtures)
        manifest = exporter.canonical(dict(schema=1, kind='polymath-frozen-stage', repositories=[repo]))
        (bundle / 'manifest.json').write_bytes(manifest)
        (bundle / 'manifest.sha256').write_text(exporter.digest(manifest) + '\n')
        rebuilt = root / 'rebuilt'
        exporter.verify(bundle, root / 'objects', destination=rebuilt)
        for path, data in fixtures.items():
            assert (rebuilt / 'demo' / path).read_bytes() == data
        assert not (rebuilt / 'demo/private.p12').exists()

        name = next(iter(fixtures))
        test_path = stage / name
        test_path.write_bytes(b'SYNTHETIC_NOT_THE_PUBLIC_FIXTURE')
        expect_rejection(lambda: exporter.scan(stage), 'differs from frozen upstream')
        test_path.write_bytes(fixtures[name])
        test_path.chmod(0o755)
        expect_rejection(lambda: exporter.scan(stage), 'differs from frozen upstream')
        test_path.unlink()
        test_path.symlink_to('chain.p12')
        expect_rejection(lambda: exporter.scan(stage), 'differs from frozen upstream')
        test_path.unlink()
        test_path.write_bytes(fixtures[name])
        test_path.chmod(0o644)
        entries = {path: ('100644', oid) for path, (oid, _) in exporter.PUBLIC_SIGNING_FIXTURES.items()}
        entries[name] = ('100644', '0' * 40)
        expect_rejection(lambda: exporter.check_public_fixture_entries(entries), 'exact frozen Git blob')
        expect_rejection(lambda: exporter.check_public_fixture_entries({}, required=True), 'missing')

        # A synthetic marker proves the existing credential detector is still active.
        marker = '-----BEGIN ' + 'OPENSSH ' + 'PRIVATE KEY-----'
        (stage / 'unrelated-secret.txt').write_text(marker + '\nSYNTHETIC_MARKER\n')
        secret_bundle = root / 'secret-bundle'
        secret_bundle.mkdir()
        expect_rejection(lambda: exporter.export_repo('demo', stage, objects, base, secret_bundle, 'demo'),
                         'Credential-like source requires review')
    print(json.dumps(dict(status='passed', publicFixtures=len(fixtures), provenanceRevision=revision,
                          checks=['frozen Git OID and SHA-256', 'seven-file export/reconstruction',
                                  'arbitrary signing identities and credential paths excluded',
                                  'changed bytes/executable mode/symlink rejected',
                                  'wrong Git blob/missing required fixtures rejected',
                                  'credential marker rejection preserved']), indent=2))


def expect_rejection(action, message):
    try:
        action()
    except ValueError as error:
        assert message in str(error), str(error)
    else:
        raise AssertionError('Expected rejection: ' + message)


if __name__ == '__main__':
    main()
