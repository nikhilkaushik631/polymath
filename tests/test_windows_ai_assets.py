"""Check the Windows AI cache with small synthetic publisher assets."""

import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile


SOURCE = Path(__file__).resolve().parents[1] / 'packaging/windows-ai-assets.py'
SPEC = importlib.util.spec_from_file_location('windows_ai_assets', SOURCE)
assert SPEC and SPEC.loader
assets = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = assets
SPEC.loader.exec_module(assets)


def pinned(content: bytes) -> assets.Asset:
    return assets.Asset('https://example.invalid', len(content), hashlib.sha256(content).hexdigest())


class WindowsAiAssetsTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(assets, 'curl', side_effect=AssertionError('network attempted')))

    def archive(self, path: Path, additions=()):
        path.parent.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(path, 'w') as bundle:
            bundle.writestr('runtime/llama-completion.exe', b'executable fixture')
            bundle.writestr('runtime/llama.dll', b'library fixture')
            bundle.writestr('runtime/llama-server.exe', b'not installed')
            for name, content in additions:
                bundle.writestr(name, content)

    def test_provision_and_verify_existing_cache_offline(self):
        directory = self.root / 'windows-ai'
        archive = self.root / 'windows-ai-downloads/runtime.zip'
        self.archive(archive)
        model = b'GGUF synthetic fixture'
        llama = b'mit fixture'
        qwen = b'apache fixture'
        for relative, content in {
            f'models/{assets.MODEL_NAME}': model,
            'licenses/llama-MIT.txt': llama,
            'licenses/Qwen-Apache-2.0.txt': qwen,
        }.items():
            target = directory / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content)

        with patch.multiple(assets, ARCHIVE=pinned(archive.read_bytes()), MODEL=pinned(model),
                            LLAMA_LICENSE=pinned(llama), QWEN_LICENSE=pinned(qwen)):
            assets.provision(directory, verify_only=False)
            assets.provision(directory, verify_only=True)
            manifest = json.loads((directory / 'manifest.json').read_text())
            self.assertIn('bin/llama-completion.exe', manifest['files'])
            self.assertNotIn('bin/llama-server.exe', manifest['files'])
            server = directory / 'bin/llama-server.exe'
            self.assertFalse(server.exists())
            server.write_bytes(b'unverified extra')
            with self.assertRaisesRegex(ValueError, 'Unexpected file'):
                assets.provision(directory, verify_only=True)
            server.unlink()
            (directory / 'bin/llama.dll').write_bytes(b'library fixturE')
            with self.assertRaisesRegex(ValueError, 'invalid extracted AI asset'):
                assets.provision(directory, verify_only=True)
            with self.assertRaisesRegex(ValueError, 'invalid AI asset'):
                assets.verify_or_fetch(directory / 'missing', assets.MODEL, True)

    def test_archive_rejects_traversal_and_case_insensitive_duplicates(self):
        for name, error in [('runtime/../escaped.dll', 'Unsafe'), ('LLAMA.DLL', 'duplicate')]:
            with self.subTest(member=name):
                path = self.root / 'fixture.zip'
                self.archive(path, [(name, b'fixture')])
                with zipfile.ZipFile(path) as bundle, self.assertRaisesRegex(ValueError, error):
                    assets.archive_files(bundle)


if __name__ == '__main__':
    unittest.main()
