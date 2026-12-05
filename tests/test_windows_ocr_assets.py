"""Exercise OCR asset verification without network access."""

import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("windows_ocr_assets", ROOT / "packaging/windows-ocr-assets.py")
assert SPEC and SPEC.loader
ocr = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ocr)


class WindowsOcrAssetsTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory())) / "models"
        self.content = b"model fixture"
        self.asset = ocr.Asset("model.onnx", "https://example.invalid/model",
                               hashlib.sha256(self.content).hexdigest(), 64)
        self.target = self.root / self.asset.name
        self.content_to_download = self.content
        self.run_download = self.enterContext(patch.object(ocr.subprocess, "run", side_effect=self.write_download))
        self.enterContext(patch.object(ocr, "ASSETS", (self.asset,)))

    def write_download(self, command, *, check, timeout):
        self.assertTrue(check)
        self.assertEqual(timeout, ocr.TIMEOUT + 5)
        self.assertEqual(command[command.index("--max-filesize") + 1], str(self.asset.max_bytes))
        self.assertEqual(command[-1], self.asset.url)
        Path(command[command.index("--output") + 1]).write_bytes(self.content_to_download)

    def test_fresh_assets_are_verified_and_reused_offline(self):
        ocr.provision(self.root, verify_only=False)
        self.assertEqual(self.target.read_bytes(), self.content)
        self.assertEqual((self.root / "ATTRIBUTION.txt").read_bytes(), ocr.ATTRIBUTION)
        self.run_download.assert_called_once()
        self.run_download.reset_mock()
        ocr.provision(self.root, verify_only=False)
        ocr.provision(self.root, verify_only=True)
        self.run_download.assert_not_called()

    def test_offline_verification_rejects_a_corrupt_model_or_notice(self):
        self.root.mkdir()
        self.target.write_bytes(b"invalid model")
        with self.assertRaisesRegex(ValueError, "Missing or invalid OCR asset"):
            ocr.provision(self.root, verify_only=True)
        self.target.write_bytes(self.content)
        with self.assertRaisesRegex(ValueError, "Missing or invalid OCR attribution"):
            ocr.provision(self.root, verify_only=True)
        self.run_download.assert_not_called()

    def test_invalid_download_preserves_previous_cache_and_cleans_staging(self):
        self.root.mkdir()
        self.target.write_bytes(b"previous cache")
        for download, error in ((b"wrong content", "SHA-256 mismatch"), (b"x" * 65, "size limit")):
            with self.subTest(error=error):
                self.content_to_download = download
                with self.assertRaisesRegex(ValueError, error):
                    ocr.provision(self.root, verify_only=False)
                self.assertEqual(self.target.read_bytes(), b"previous cache")
                self.assertEqual(list(self.root.iterdir()), [self.target])
        self.content_to_download = self.content
        ocr.provision(self.root, verify_only=False)
        ocr.provision(self.root, verify_only=True)


if __name__ == "__main__":
    unittest.main()
