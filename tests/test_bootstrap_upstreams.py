"""Exercise pinned source reconstruction with local Git repositories."""
import copy
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


HOST = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    'bootstrap_upstreams', HOST / 'packaging/bootstrap-upstreams.py'
)
bootstrap = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bootstrap)


class BootstrapUpstreamsTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        config = self.root / 'gitconfig'
        config.write_text('[core]\n\tautocrlf = true\n\teol = crlf\n', encoding='utf-8')
        self.enterContext(patch.dict(os.environ, {
            'GIT_CONFIG_GLOBAL': str(config),
            'GIT_CONFIG_NOSYSTEM': '1',
        }))
        self.remote = self.root / 'remote'
        self.git('init', '--quiet', str(self.remote), cwd=self.root)
        self.git('config', 'user.name', 'Bootstrap Test')
        self.git('config', 'user.email', 'bootstrap-test@example.invalid')
        self.git('config', 'core.autocrlf', 'false')

    def git(self, *args, cwd=None):
        return bootstrap.run('git', *args, cwd=cwd or self.remote)

    def fixture(self):
        base_files = {
            '.gitattributes': b'* text=auto\n',
            'run.sh': b'echo before\n',
            'removed.txt': b'remove me\n',
            'unchanged.txt': b'keep LF in the worktree\n',
        }
        for name, content in base_files.items():
            (self.remote / name).write_bytes(content)
        self.git('add', '.')
        self.git('commit', '--quiet', '-m', 'Pinned base')

        updated = self.remote / 'run.sh'
        updated.write_bytes(b'echo after\n')
        self.git('add', 'run.sh')
        self.git('update-index', '--chmod=+x', 'run.sh')
        self.git('rm', '--quiet', 'removed.txt')
        bundle = self.root / 'bundle'
        bundle.mkdir()
        patch_file = bundle / 'engine.patch'
        patch_file.write_bytes(self.git('diff', '--cached', '--full-index', '--binary'))
        overlay = bundle / 'helper.sh'
        overlay.write_bytes(b'echo helper\n')
        overlay_entry = {'path': 'helper.sh', 'source': 'helper.sh',
                         'mode': '100755', 'sha256': bootstrap.digest(overlay)}
        repo = {
            'path': 'engine',
            'url': str(self.remote),
            'revision': self.git('rev-parse', 'HEAD').decode().strip(),
            'patch': {'path': 'engine.patch', 'sha256': bootstrap.digest(patch_file)},
            'overlay': [overlay_entry],
            'changes': [
                {'path': 'run.sh', 'state': 'modified', 'mode': '100755',
                 'sha256': bootstrap.digest(updated)},
                {'path': 'removed.txt', 'state': 'deleted'},
                {**overlay_entry, 'state': 'added'},
            ],
        }
        (self.remote / 'helper.sh').write_bytes(overlay.read_bytes())
        self.git('add', 'helper.sh')
        self.git('update-index', '--chmod=+x', 'helper.sh')
        repo['result_tree'] = self.git('write-tree').decode().strip()
        return bundle, repo

    def test_bundle_attributes_preserve_checkout_bytes_with_autocrlf(self):
        (self.remote / '.gitattributes').write_bytes((HOST / '.gitattributes').read_bytes())
        upstream = self.remote / 'upstream'
        upstream.mkdir()
        fixtures = {'source.patch': b'context\n', 'asset.txt': b'asset\r\n'}
        for name, content in fixtures.items():
            (upstream / name).write_bytes(content)
        self.git('add', '.')
        self.git('commit', '--quiet', '-m', 'Checksum bundle')
        clone = self.root / 'host-checkout'
        self.git('clone', '--quiet', str(self.remote), str(clone))
        self.assertEqual(self.git('config', 'core.autocrlf', cwd=clone), b'true\n')
        for name, content in fixtures.items():
            self.assertEqual((clone / 'upstream' / name).read_bytes(), content)

    def test_windows_checkout_preserves_contents_and_unstaged_patches(self):
        bundle, repo = self.fixture()
        source = self.root / repo['path']
        with patch.object(bootstrap, 'WINDOWS', True):
            bootstrap.validate_bundle(bundle, repo)
            bootstrap.create_checkout(bundle, repo, self.root)
            self.assertEqual(bootstrap.verify_patch(bundle, repo, source, source=source),
                             repo['result_tree'])
        self.assertEqual(self.git('config', '--local', 'core.autocrlf', cwd=source), b'false\n')
        self.assertEqual(self.git('config', '--local', 'core.eol', cwd=source), b'lf\n')
        self.assertEqual(self.git('config', '--local', 'core.longpaths', cwd=source), b'true\n')
        self.assertEqual(self.git('rev-parse', 'HEAD', cwd=source).decode().strip(), repo['revision'])
        self.git('diff', '--cached', '--quiet', cwd=source)
        self.assertEqual((source / 'run.sh').read_bytes(), b'echo after\n')
        self.assertEqual((source / 'helper.sh').read_bytes(), b'echo helper\n')
        self.assertEqual((source / 'unchanged.txt').read_bytes(), b'keep LF in the worktree\n')
        self.assertFalse((source / 'removed.txt').exists())

    def test_windows_verification_rejects_mode_tree_and_content_drift(self):
        bundle, repo = self.fixture()
        source = self.root / repo['path']
        with patch.object(bootstrap, 'WINDOWS', True):
            bootstrap.create_checkout(bundle, repo, self.root)
            wrong_mode = copy.deepcopy(repo)
            wrong_mode['changes'][0]['mode'] = '100644'
            with self.assertRaisesRegex(ValueError, 'Source mode drift'):
                bootstrap.verify_patch(bundle, wrong_mode, source, source=source)
            with self.assertRaisesRegex(ValueError, 'Reconstructed tree mismatch'):
                bootstrap.verify_patch(bundle, {**repo, 'result_tree': '0' * 40}, source, source=source)
            (source / 'helper.sh').write_bytes(b'echo helper\r\n')
            with self.assertRaisesRegex(ValueError, 'Source drift'):
                bootstrap.verify_patch(bundle, repo, source, source=source)
        (bundle / 'helper.sh').write_bytes(b'echo helper\r\n')
        with self.assertRaisesRegex(ValueError, 'Overlay checksum mismatch'):
            bootstrap.validate_bundle(bundle, repo)


if __name__ == '__main__':
    unittest.main()
