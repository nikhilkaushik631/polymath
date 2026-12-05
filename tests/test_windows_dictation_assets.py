"""Exercise the local Whisper model cache without downloading model weights."""

import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "windows_dictation_assets", ROOT / "packaging/windows-dictation-assets.py"
)
assert SPEC and SPEC.loader
speech = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(speech)


class WindowsDictationAssetsTests(unittest.TestCase):
    def setUp(self):
        self.directory = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.model = self.directory / "models" / speech.MODEL
        self.fixture = b"local model fixture"
        self.enterContext(patch.multiple(
            speech, MODEL_BYTES=len(self.fixture), MODEL_SHA256=hashlib.sha256(self.fixture).hexdigest()
        ))
        self.download = self.enterContext(patch.object(speech, "download"))

    def test_verified_cache_and_notices_need_no_download(self):
        self.download.side_effect = lambda target: target.write_bytes(self.fixture)
        speech.provision(self.directory, verify_only=False)
        self.download.assert_called_once()
        self.assertEqual(self.model.read_bytes(), self.fixture)
        self.download.reset_mock()
        speech.provision(self.directory, verify_only=False)
        speech.provision(self.directory, verify_only=True)
        self.download.assert_not_called()
        (self.directory / "licenses/Whisper-MIT.txt").write_bytes(b"changed license")
        with self.assertRaisesRegex(ValueError, "invalid Whisper notice"):
            speech.provision(self.directory, verify_only=True)
        self.download.assert_not_called()

    def test_wrong_download_leaves_the_prior_model_untouched(self):
        self.model.parent.mkdir()
        self.model.write_bytes(b"prior model")
        self.download.side_effect = lambda target: target.write_bytes(b"x" * len(self.fixture))
        with self.assertRaisesRegex(ValueError, "size or SHA-256 mismatch"):
            speech.provision(self.directory, verify_only=False)
        self.assertEqual(self.model.read_bytes(), b"prior model")
        self.assertEqual(list(self.model.parent.iterdir()), [self.model])
        self.download.reset_mock()
        with self.assertRaisesRegex(ValueError, "invalid Whisper model"):
            speech.provision(self.directory, verify_only=True)
        self.download.assert_not_called()


if __name__ == "__main__":
    unittest.main()
